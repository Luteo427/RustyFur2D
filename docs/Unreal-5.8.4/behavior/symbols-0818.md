# Записи 817001–818000

[По модулям](README.md) · [Предыдущий том](symbols-0817.md) · [Следующий том](symbols-0819.md)

<a id="sym-817001"></a>

## WrapUV

Plugins/TextureGraph/Shaders/TiledFetch_Combined.ush, строка 28 · function

```
float2 WrapUV(float2 uv,float2 repeatAfter)
```

AST · строки 28–31

```
30 Возвращает (uv%repeatAfter + repeatAfter)%repeatAfter
```

<a id="sym-817002"></a>

## ClampUV

Plugins/TextureGraph/Shaders/TiledFetch_Combined.ush, строка 33 · function

```
float2 ClampUV(float2 uv,float2 min,float2 max)
```

Возвращает результат clamp с аргументами uv, min, max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает clamp(uv, min, max)
```

<a id="sym-817003"></a>

## inRange

Plugins/TextureGraph/Shaders/TiledFetch_Combined.ush, строка 38 · function

```
bool inRange(int low,int high,int x)
```

AST · строки 38–41

```
40 Возвращает ((x-high)*(x-low) <= 0)
```

<a id="sym-817004"></a>

## SampleBlob

Plugins/TextureGraph/Shaders/TiledFetch_Combined.ush, строка 44 · function

```
float4 SampleBlob(in Texture2DArray CombinedBlobSRV,in float2 layer_uv)
```

AST · строки 44–76

```
46 Объявляет — float4 blob;
47 Объявляет — float rows = TileInfo_TileCountX;
48 Объявляет — float cols = TileInfo_TileCountY;
49 Объявляет — float totalTiles = rows * cols;
51 Объявляет — float tileX = TileInfo_TileX;
52 Объявляет — float tileY = TileInfo_TileY;
54 Объявляет — int index = 0;
55 Объявляет — float2 rowCol = float2(rows, cols);
56 Цикл — for (int x = 0; x < rows; x++)
58   Цикл — for (int y = 0; y < cols; y++)
61     Объявляет — float2 tileUV = layer_uv - float2(x, y) + float2(tileX, tileY);
63     Ветка препроцессора — #if CLAMP
64       Записывает в tileUV значение ClampUV(tileUV, float2(-1 * x, -1 * y), float2(rows - x, cols - y))
65       Записывает в tileUV значение WrapUV(tileUV, float2(rows,cols))
66       Ветка препроцессора — #elif WRAP
67         Записывает в tileUV значение WrapUV(tileUV, float2(rows,cols))
70     Обновляет blob операцией += с CombinedBlobSRV.Sample(SamplerStates_NoBorder, float3(tileUV, index++))
75 Возвращает blob
```

<a id="sym-817005"></a>

## wrap_uv

Plugins/TextureGraph/Shaders/TiledFetch_Combined.ush, строка 79 · function

```
float2 wrap_uv(float2 uv)
```

AST · строки 79–82

```
81 Возвращает uv - floor(uv)
```

<a id="sym-817006"></a>

## SampleLayerRaster

Plugins/TextureGraph/Shaders/TiledFetch_Combined.ush, строка 84 · function

```
float4 SampleLayerRaster(in Texture2DArray CombinedBlobSRV,in float2 layer_uv)
```

AST · строки 84–97

```
87 Записывает в layer_uv значение wrap_uv(layer_uv)
90 Объявляет — float4 tile_uv_id = TileInfo_fromLayerToTile(layer_uv);
93 Объявляет — float tile_index = (tile_uv_id.z * TileInfo_TileCountX) + tile_uv_id.w;
96 Возвращает CombinedBlobSRV.Sample(SamplerStates_NoBorder, float3(tile_uv_id.xy, tile_index))
```

<a id="sym-817007"></a>

## Transform_Rotate

Plugins/TextureGraph/Shaders/Transform.ush, строка 10 · function

```
float2 Transform_Rotate(float2 InCoord,float2 Rotation)
```

AST · строки 10–13

```
12 Возвращает float2(dot(InCoord, Rotation), dot(InCoord, float2(-Rotation.y, Rotation.x)))
```

<a id="sym-817008"></a>

## Transform_PivotRotate

Plugins/TextureGraph/Shaders/Transform.ush, строка 15 · function

```
float2 Transform_PivotRotate(float2 InCoord,float2 Pivot,float2 Rotation)
```

AST · строки 15–22

```
17 Обновляет InCoord операцией -= с Pivot
18 Записывает в InCoord значение Transform_Rotate(InCoord, Rotation)
19 Обновляет InCoord операцией += с Pivot
21 Возвращает InCoord
```

<a id="sym-817009"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/TextureGraph/Shaders/Utils/Histogram_comp.usf, строка 82 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-817010"></a>

## tex2Dlod_UVMask

Plugins/TextureGraph/Shaders/Utils/MinMaxDownsample.usf, строка 23 · function

```
float2 tex2Dlod_UVMask(Texture2D tex,Texture2D uvMask,float2 uv)
```

AST · строки 23–38

```
25 Ветка препроцессора — #if CHECK_UVMASK
26   Объявляет — const float inf = 3.402823466e+38F;
27   Объявляет — float4 s = Texture2DSample(tex, SamplerStates_Linear_Clamp, uv);
28   Объявляет — float mask = Texture2DSample(uvMask, SamplerStates_Linear_Clamp, uv).r;
33   Возвращает mask > 0 ? s.rr : float2(+inf, -inf)
34   Ветка препроцессора — #else
36     Возвращает Texture2DSampleLevel(tex, SamplerStates_NoBorder, uv, 0).rr
```

<a id="sym-817011"></a>

## CalcMinMaxWithUVMask

Plugins/TextureGraph/Shaders/Utils/MinMaxDownsample.usf, строка 40 · function

```
float2 CalcMinMaxWithUVMask(Texture2D tex,float2 uv,float2 pixelSize)
```

AST · строки 40–51

```
42 Объявляет — float2 s1 = tex2Dlod_UVMask(tex, WorldUVMask, uv + float2(-1.0, 1.0) * pixelSize).r;
43 Объявляет — float2 s2 = tex2Dlod_UVMask(tex, WorldUVMask, uv + float2(1.0, 1.0) * pixelSize).r;
44 Объявляет — float2 s3 = tex2Dlod_UVMask(tex, WorldUVMask, uv + float2(-1.0, -1.0) * pixelSize).r;
45 Объявляет — float2 s4 = tex2Dlod_UVMask(tex, WorldUVMask, uv + float2(1.0, -1.0) * pixelSize).r;
47 Объявляет — float r = min(min(s1.r, s2.r), min(s3.r, s4.r));
48 Объявляет — float g = max(max(s1.g, s2.g), max(s3.g, s4.g));
50 Возвращает float2(r, g)
```

<a id="sym-817012"></a>

## CalcMinMax

Plugins/TextureGraph/Shaders/Utils/MinMaxDownsample.usf, строка 53 · function

```
float2 CalcMinMax(Texture2D tex,float2 uv,float2 pixelSize)
```

AST · строки 53–64

```
55 Объявляет — float2 s1 = Texture2DSampleLevel(tex, SamplerStates_NoBorder, uv + float2(-1.0, 1.0) * pixelSize, 0).rg;
56 Объявляет — float2 s2 = Texture2DSampleLevel(tex, SamplerStates_NoBorder, uv + float2(1.0, 1.0) * pixelSize, 0).rg;
57 Объявляет — float2 s3 = Texture2DSampleLevel(tex, SamplerStates_NoBorder, uv + float2(-1.0, -1.0) * pixelSize, 0).rg;
58 Объявляет — float2 s4 = Texture2DSampleLevel(tex, SamplerStates_NoBorder, uv + float2(1.0, -1.0) * pixelSize, 0).rg;
60 Объявляет — float r = min(min(s1.r, s2.r), min(s3.r, s4.r));
61 Объявляет — float g = max(max(s1.g, s2.g), max(s3.g, s4.g));
63 Возвращает float2(r, g)
```

<a id="sym-817013"></a>

## fetch4At

Plugins/TextureGraph/Shaders/Utils/MinMaxDownsample_comp.usf, строка 25 · function

```
float4 fetch4At(int2 tile_pos)
```

AST · строки 25–40

```
27 Объявляет — uint2 halfTileSize = TilingDimensions.xy >> 1;
28 Объявляет — uint2 tile = min(tile_pos / halfTileSize, TilingDimensions.zw - 1);
30 Обновляет tile_pos операцией -= с tile * halfTileSize
32 Обновляет tile_pos операцией *= с 2
34 Объявляет — int tileIdx = tile.x * 2 + tile.y;
35 Если (tileIdx == 1)
35   Возвращает Fetch4(SourceTiles_1)
36 Если (tileIdx == 2)
36   Возвращает Fetch4(SourceTiles_2)
37 Если (tileIdx == 3)
37   Возвращает Fetch4(SourceTiles_3)
39 Возвращает Fetch4(SourceTiles_0)
```

<a id="sym-817014"></a>

## fetch4XYAt

Plugins/TextureGraph/Shaders/Utils/MinMaxDownsample_comp.usf, строка 48 · function

```
float4x2 fetch4XYAt(int2 tile_pos)
```

AST · строки 48–63

```
50 Объявляет — uint2 halfTileSize = TilingDimensions.xy >> 1;
51 Объявляет — uint2 tile = min(tile_pos / halfTileSize, TilingDimensions.zw - 1);
53 Обновляет tile_pos операцией -= с tile * halfTileSize
55 Обновляет tile_pos операцией *= с 2
57 Объявляет — int tileIdx = tile.x * 2 + tile.y;
58 Если (tileIdx == 1)
58   Возвращает Fetch4XY(SourceTiles_1)
59 Если (tileIdx == 2)
59   Возвращает Fetch4XY(SourceTiles_2)
60 Если (tileIdx == 3)
60   Возвращает Fetch4XY(SourceTiles_3)
62 Возвращает Fetch4XY(SourceTiles_0)
```

<a id="sym-817015"></a>

## fetch4XYZWAt

Plugins/TextureGraph/Shaders/Utils/MipMapDownsample_comp.usf, строка 15 · function

```
float4x4 fetch4XYZWAt(int2 tile_pos)
```

AST · строки 15–19

```
17 Обновляет tile_pos операцией *= с 2
18 Возвращает Fetch4XYZW(SourceTiles)
```

<a id="sym-817016"></a>

## UTG_AsyncExportTask::UTG_AsyncExportTask

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncExportTask.cpp, строка 14 · function

```
UTG_AsyncExportTask::UTG_AsyncExportTask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-817017"></a>

## UTG_AsyncExportTask::TG_AsyncExportTask

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncExportTask.cpp, строка 19 · function

```
UTG_AsyncExportTask * UTG_AsyncExportTask::TG_AsyncExportTask(UTextureGraphBase * InTextureGraph,const bool OverwriteTextures,const bool bSave,const bool bExportAll,const bool bDisableCache)
```

AST · строки 19–52

```
21 Объявляет — UTG_AsyncExportTask* Task = NewObject<UTG_AsyncExportTask>();
22 Вызывает Task->SetFlags(RF_Standalone)
23 Записывает в Task->bOverwriteTextures значение OverwriteTextures
24 Записывает в Task->bSave значение bSave
25 Записывает в Task->bExportAll значение bExportAll
27 Если (InTextureGraph != nullptr)
32   Объявляет — Blobber* BlobberObj = TextureGraphEngine::GetBlobber();
34   Если (BlobberObj == nullptr)
36     Вызывает UE_LOGF(LogTextureGraph, Warning, "TG_AsyncExportTask::TextureGraph engine is not initialised, cannot export")
37     Возвращает Task
40   Записывает в Task->bBlobberCachingState значение BlobberObj->IsCacheEnabled()
41   Если (bDisableCache)
42     Вызывает TextureGraphEngine::GetBlobber()->SetEnableCache(false)
44   Записывает в Task->OriginalTextureGraphPtr значение InTextureGraph
45   Записывает в Task->TextureGraphPtr значение Cast<UTextureGraphBase>(StaticDuplicateObject(Task->OriginalTextureGraphPtr, GetTransientPackage(), NAME_None, RF_Standalone))
46   Вызывает Task->TextureGraphPtr->Initialize()
47   Вызывает FTG_HelperFunctions::InitTargets(Task->TextureGraphPtr)
48   Вызывает Task->RegisterWithTGAsyncTaskManger()
51 Возвращает Task
```

<a id="sym-817018"></a>

## UTG_AsyncExportTask::ActivateBlocking

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncExportTask.cpp, строка 54 · function

```
const TArray<UTextureRenderTarget2D * > & UTG_AsyncExportTask::ActivateBlocking(JobBatchPtr Batch)
```

Границы Ctags · строки 54–82

```
56 Если (!IsValid(TextureGraphPtr))
58   Вызывает UE_LOGF(LogTextureGraph, Warning, "TG_AsyncExportTask::Cannot export Texture Graph not selected")
59   Возвращает OutputRts
61 Записывает в TargetExportSettings значение FExportSettings()
62 Вызывает TargetExportSettings.OnDone.BindUFunction(this, "OnExportDone")
64 Если (!Batch)
65   Записывает в Batch значение FTG_HelperFunctions::InitExportBatch(TextureGraphPtr, "", "", TargetExportSettings, false, bOverwriteTextures, bExportAll, bSave)
67 Вызывает Super::ActivateBlocking(Batch)
69 Объявляет — bool bExportDone = false;
70 Вызывает TextureExporter::ExportAsUAsset(TextureGraphPtr, MakeShared<FExportSettings>(TargetExportSettings), "").then([&bExportDone]() { bExportDone = true; })
75 Цикл с условием — while (!bExportDone)
77   Вызывает TextureGraphEngine::GetInstance()->Update(0)
78   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
81 Возвращает OutputRts
```

<a id="sym-817019"></a>

## UTG_AsyncExportTask::ActivateBlocking::__anonaa6265c60102

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncExportTask.cpp, строка 71 · function

```
UTG_AsyncExportTask::ActivateBlocking::__anonaa6265c60102()
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [&bExportDone]
72 Записывает в bExportDone значение true
```

<a id="sym-817020"></a>

## UTG_AsyncExportTask::Activate

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncExportTask.cpp, строка 84 · function

```
void UTG_AsyncExportTask::Activate()
```

AST · строки 84–100

```
87 Вызывает Super::Activate()
88 Вызывает UE_LOGF(LogTextureGraph, Log, "TG_AsyncExportTask:: Activate")
90 Если (!IsValid(TextureGraphPtr))
92   Вызывает UE_LOGF(LogTextureGraph, Warning, "TG_AsyncExportTask::Cannot export Texture Graph not selected")
93   Завершает вызов без значения
96 Записывает в TargetExportSettings значение FExportSettings()
97 Вызывает TargetExportSettings.OnDone.BindUFunction(this, "OnExportDone")
99 Вызывает FTG_HelperFunctions::ExportAsync(TextureGraphPtr, "", "", TargetExportSettings, false, bOverwriteTextures, bExportAll, bSave)
```

<a id="sym-817021"></a>

## UTG_AsyncExportTask::OnExportDone

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncExportTask.cpp, строка 102 · function

```
void UTG_AsyncExportTask::OnExportDone()
```

AST · строки 102–118

```
104 Вызывает TargetExportSettings.ExportPreset.clear()
105 Вызывает TargetExportSettings.OnDone.Unbind()
107 Если (OnDone.IsBound())
108   Вызывает OnDone.Broadcast()
110 Вызывает TextureGraphPtr->FlushInvalidations()
111 Вызывает ClearFlags(RF_Standalone)
112 Вызывает SetReadyToDestroy()
114 Если (Blobber* BlobberObj = TextureGraphEngine::GetBlobber())
116   Вызывает BlobberObj->SetEnableCache(bBlobberCachingState)
```

<a id="sym-817022"></a>

## UTG_AsyncExportTask::FinishDestroy

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncExportTask.cpp, строка 120 · function

```
void UTG_AsyncExportTask::FinishDestroy()
```

AST · строки 120–130

```
122 Если (TextureGraphPtr != nullptr)
124   Вызывает TextureGraphPtr->GetSettings()->FreeTargets()
125   Вызывает TextureGraphPtr->ClearFlags(RF_Standalone)
126   Записывает в TextureGraphPtr значение nullptr
127   Записывает в OriginalTextureGraphPtr значение nullptr
129 Вызывает Super::FinishDestroy()
```

<a id="sym-817023"></a>

## UTG_AsyncRenderTaskBase::UTG_AsyncRenderTaskBase

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 19 · function

```
UTG_AsyncRenderTaskBase::UTG_AsyncRenderTaskBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–22

```
20 Инициализирует — : Super(ObjectInitializer)
21 Пустое тело функции.
```

<a id="sym-817024"></a>

## UTG_AsyncRenderTaskBase::PrepareActivate

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 24 · function

```
JobBatchPtr UTG_AsyncRenderTaskBase::PrepareActivate(JobBatchPtr Batch,bool bIsAsync)
```

AST · строки 24–55

```
26 Вызывает UE_LOGF(LogTextureGraph, Verbose, "UTG_AsyncRenderTaskBase::PrepareActivate")
28 Если (TextureGraphPtr == nullptr)
30   Вызывает UE_LOGF(LogTextureGraph, Warning, "UTG_AsyncRenderTaskBase::Cannot render Texture Graph not selected")
31   Возвращает nullptr
34 Вызывает OutputBlobs.Empty()
35 Вызывает OutputRts.Empty()
36 Вызывает TextureGraphPtr->FlushInvalidations()
38 Если (!Batch)
39   Записывает в Batch значение FTG_HelperFunctions::InitRenderBatch(TextureGraphPtr, nullptr)
41 Вызывает Batch->SetAsync(bIsAsync)
42 Вызывает Batch->SetNoCache(true)
44 Объявляет — bool bIsDisableIdle = TextureGraphEngine::GetScheduler()->IsDisableIdle();
45 Вызывает TextureGraphEngine::GetScheduler()->SetDisableIdle(true)
47 Вызывает Batch->OnDone([=](JobBatch*) mutable { TextureGraphEngine::GetScheduler()->SetDisableIdle(bIsDisableIdle); })
52 Вызывает TextureGraphEngine::GetScheduler()->AddBatch(Batch)
54 Возвращает Batch
```

<a id="sym-817025"></a>

## UTG_AsyncRenderTaskBase::PrepareActivate::__anon8e32d9240102

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 48 · function

```
UTG_AsyncRenderTaskBase::PrepareActivate::__anon8e32d9240102(JobBatch*)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [=]
49 Вызывает TextureGraphEngine::GetScheduler()->SetDisableIdle(bIsDisableIdle)
```

<a id="sym-817026"></a>

## UTG_AsyncRenderTaskBase::ActivateBlocking

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 57 · function

```
const TArray<UTextureRenderTarget2D * > & UTG_AsyncRenderTaskBase::ActivateBlocking(JobBatchPtr Batch)
```

Границы Ctags · строки 57–85

```
59 Вызывает UE_LOGF(LogTextureGraph, Verbose, "UTG_AsyncRenderTaskBase::ActivateBlocking")
61 Записывает в Batch значение PrepareActivate(Batch, false)
63 Если (!Batch)
64   Возвращает OutputRts
66 Цикл с условием — while (!Batch->IsFinished())
68   Вызывает TextureGraphEngine::GetInstance()->Update(0)
69   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
72 Вызывает GatherAllOutputBlobs()
73 Вызывает FinalizeAllOutputBlobs()
75 Записывает в bRenderComplete значение false
76 Вызывает GetRenderTextures()
78 Цикл с условием — while (!bRenderComplete)
80   Вызывает TextureGraphEngine::GetInstance()->Update(0)
81   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
84 Возвращает OutputRts
```

<a id="sym-817027"></a>

## UTG_AsyncRenderTaskBase::GatherAllOutputBlobs

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 87 · function

```
void UTG_AsyncRenderTaskBase::GatherAllOutputBlobs()
```

AST · строки 87–101

```
89 Вызывает TextureGraphPtr->Graph()->ForEachNodes([this](const UTG_Node* node, uint32 index) { if (node && node->GetExpression()->IsA(UTG_Expression_Output::StaticClass())) { auto outputs = FTG_HelperFunctions::GetTexturedOutputs(node); if (outputs.Num() > 0) { OutputBlobs.Add(outputs[0]); } } })
```

<a id="sym-817028"></a>

## UTG_AsyncRenderTaskBase::GatherAllOutputBlobs::__anon8e32d9240202

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 90 · function

```
UTG_AsyncRenderTaskBase::GatherAllOutputBlobs::__anon8e32d9240202(const UTG_Node* node, uint32 index)
```

Лямбда AST · строки 90–100

```
89 Захват лямбды — [this]
91 Если (node && node->GetExpression()->IsA(UTG_Expression_Output::StaticClass()))
93   Объявляет — auto outputs = FTG_HelperFunctions::GetTexturedOutputs(node);
95   Если (outputs.Num() > 0)
97     Вызывает OutputBlobs.Add(outputs[0])
```

<a id="sym-817029"></a>

## UTG_AsyncRenderTaskBase::FinalizeAllOutputBlobs

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 103 · function

```
AsyncBool UTG_AsyncRenderTaskBase::FinalizeAllOutputBlobs()
```

AST · строки 103–116

```
105 Объявляет — std::vector<AsyncBlobResultPtr> promises;
106 Перебор — for (const auto& Blob : OutputBlobs)
108   Объявляет — auto TiledOutput = std::static_pointer_cast<TiledBlob>(Blob);
109   Вызывает promises.push_back(TiledOutput->OnFinalise())
112 Возвращает cti::when_all(promises.begin(), promises.end()).then([=](std::vector<const Blob*> results) mutable { return true; })
```

<a id="sym-817030"></a>

## UTG_AsyncRenderTaskBase::FinalizeAllOutputBlobs::__anon8e32d9240302

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 113 · function

```
UTG_AsyncRenderTaskBase::FinalizeAllOutputBlobs::__anon8e32d9240302(std::vector<const Blob*> results)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [=]
114 Возвращает true
```

<a id="sym-817031"></a>

## UTG_AsyncRenderTaskBase::GatherAllRenderTargets

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 118 · function

```
void UTG_AsyncRenderTaskBase::GatherAllRenderTargets()
```

AST · строки 118–135

```
120 Перебор — for (const auto& Blob : OutputBlobs)
122   Объявляет — auto TiledOutput = std::static_pointer_cast<TiledBlob>(Blob);
123   Объявляет — auto FXBuffer = std::static_pointer_cast<DeviceBuffer_FX>(TiledOutput->GetBufferRef().GetPtr());
124   Объявляет — auto Rt = FXBuffer->GetTexture()->GetRenderTarget();
125   Вызывает OutputRts.Add(Rt)
128 Записывает в bRenderComplete значение true
130 Вызывает UE_LOGF(LogTextureGraph, Verbose, "UTG_AsyncRenderTaskBase:: OnDone : bShouldDestroyOnRenderComplete %i", bShouldDestroyOnRenderComplete ? 1 : 0)
131 Если (bShouldDestroyOnRenderComplete)
133   Вызывает SetReadyToDestroy()
```

<a id="sym-817032"></a>

## UTG_AsyncRenderTaskBase::GetRenderTextures

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 137 · function

```
AsyncBool UTG_AsyncRenderTaskBase::GetRenderTextures()
```

AST · строки 137–151

```
139 Объявляет — std::vector<AsyncBufferResultPtr> promises;
140 Перебор — for (const auto& Blob : OutputBlobs)
142   Объявляет — auto TiledOutput = std::static_pointer_cast<TiledBlob>(Blob);
143   Вызывает promises.push_back(TiledOutput->CombineTiles(false, false))
146 Возвращает cti::when_all(promises.begin(), promises.end()).then([this](std::vector<BufferResultPtr> results) mutable { GatherAllRenderTargets(); return true; })
```

<a id="sym-817033"></a>

## UTG_AsyncRenderTaskBase::GetRenderTextures::__anon8e32d9240402

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 147 · function

```
UTG_AsyncRenderTaskBase::GetRenderTextures::__anon8e32d9240402(std::vector<BufferResultPtr> results)
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [this]
148 Вызывает GatherAllRenderTargets()
149 Возвращает true
```

<a id="sym-817034"></a>

## UTG_AsyncRenderTaskBase::OnWorldCleanup

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 153 · function

```
void UTG_AsyncRenderTaskBase::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool CleanupResources)
```

AST · строки 153–165

```
155 Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
156 Записывает в bShouldDestroyOnRenderComplete значение true
159 Если (bRenderComplete)
161   Вызывает SetReadyToDestroy()
164 Вызывает UE_LOGF(LogTextureGraph, Verbose, "UTG_AsyncRenderTaskBase:: OnWorldCleanup")
```

<a id="sym-817035"></a>

## UTG_AsyncRenderTaskBase::SetReadyToDestroy

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 167 · function

```
void UTG_AsyncRenderTaskBase::SetReadyToDestroy()
```

AST · строки 167–174

```
169 Вызывает UE_LOGF(LogTextureGraph, Verbose, "UTG_AsyncRenderTaskBase:: SetReadyToDestroy")
170 Вызывает TextureGraphPtr->FlushInvalidations()
171 Вызывает FlushRenderingCommands()
172 Вызывает ClearFlags(RF_Standalone)
173 Вызывает UTG_AsyncTask::SetReadyToDestroy()
```

<a id="sym-817036"></a>

## UTG_AsyncRenderTaskBase::FinishDestroy

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 176 · function

```
void UTG_AsyncRenderTaskBase::FinishDestroy()
```

AST · строки 176–187

```
178 Вызывает UE_LOGF(LogTextureGraph, Verbose, "UTG_AsyncRenderTaskBase:: FinishDestroy")
179 Если (TextureGraphPtr != nullptr)
181   Вызывает TextureGraphPtr->GetSettings()->FreeTargets()
182   Вызывает TextureGraphPtr->ClearFlags(RF_Standalone)
183   Записывает в TextureGraphPtr значение nullptr
184   Записывает в OriginalTextureGraphPtr значение nullptr
186 Вызывает Super::FinishDestroy()
```

<a id="sym-817037"></a>

## UTG_AsyncRenderTask::UTG_AsyncRenderTask

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 190 · function

```
UTG_AsyncRenderTask::UTG_AsyncRenderTask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 190–193

```
191 Инициализирует — : Super(ObjectInitializer)
192 Пустое тело функции.
```

<a id="sym-817038"></a>

## UTG_AsyncRenderTask::TG_AsyncRenderTask

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 195 · function

```
UTG_AsyncRenderTask * UTG_AsyncRenderTask::TG_AsyncRenderTask(UTextureGraphBase * InTextureGraph)
```

AST · строки 195–211

```
197 Объявляет — UTG_AsyncRenderTask* Task = NewObject<UTG_AsyncRenderTask>();
198 Вызывает Task->SetFlags(RF_Standalone)
200 Если (InTextureGraph != nullptr)
202   Записывает в Task->OriginalTextureGraphPtr значение InTextureGraph
203   Записывает в Task->TextureGraphPtr значение Cast<UTextureGraphBase>(StaticDuplicateObject(Task->OriginalTextureGraphPtr, GetTransientPackage(), NAME_None, RF_Standalone))
204   Вызывает Task->TextureGraphPtr->Initialize()
205   Вызывает FTG_HelperFunctions::InitTargets(Task->TextureGraphPtr)
206   Вызывает Task->RegisterWithTGAsyncTaskManger()
207   Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(Task, &UTG_AsyncRenderTask::OnWorldCleanup)
210 Возвращает Task
```

<a id="sym-817039"></a>

## UTG_AsyncRenderTask::Activate

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 214 · function

```
void UTG_AsyncRenderTask::Activate()
```

AST · строки 214–240

```
217 Вызывает Super::Activate()
218 Вызывает UE_LOGF(LogTextureGraph, Verbose, "UTG_AsyncRenderTask::Activate")
220 Объявляет — JobBatchPtr Batch = PrepareActivate(nullptr, true);
222 Если (!Batch)
223   Завершает вызов без значения
225 Вызывает FTG_HelperFunctions::RenderAsync(TextureGraphPtr) .then([this](bool bRenderResult) mutable { GatherAllOutputBlobs(); return FinalizeAllOutputBlobs(); }) .then([this](bool bFinalized) { return GetRenderTextures(); }) .then([this](bool bRtResult) { OnDone.Broadcast(OutputRts); return bRtResult; })
```

<a id="sym-817040"></a>

## UTG_AsyncRenderTask::Activate::__anon8e32d9240502

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 227 · function

```
UTG_AsyncRenderTask::Activate::__anon8e32d9240502(bool bRenderResult)
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — [this]
228 Вызывает GatherAllOutputBlobs()
229 Возвращает FinalizeAllOutputBlobs()
```

<a id="sym-817041"></a>

## UTG_AsyncRenderTask::Activate::__anon8e32d9240602

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 232 · function

```
UTG_AsyncRenderTask::Activate::__anon8e32d9240602(bool bFinalized)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [this]
233 Возвращает GetRenderTextures()
```

<a id="sym-817042"></a>

## UTG_AsyncRenderTask::Activate::__anon8e32d9240702

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncRenderTask.cpp, строка 236 · function

```
UTG_AsyncRenderTask::Activate::__anon8e32d9240702(bool bRtResult)
```

Лямбда AST · строки 236–239

```
235 Захват лямбды — [this]
237 Вызывает OnDone.Broadcast(OutputRts)
238 Возвращает bRtResult
```

<a id="sym-817043"></a>

## UTG_AsyncTask::UTG_AsyncTask

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncTask.cpp, строка 11 · function

```
UTG_AsyncTask::UTG_AsyncTask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-817044"></a>

## UTG_AsyncTask::RegisterWithTGAsyncTaskManger

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncTask.cpp, строка 16 · function

```
void UTG_AsyncTask::RegisterWithTGAsyncTaskManger()
```

AST · строки 16–19

```
18 Вызывает FTG_AsyncTaskManager::GetInstance().RegisterTask(this)
```

<a id="sym-817045"></a>

## UTG_AsyncTask::SetReadyToDestroy

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncTask.cpp, строка 21 · function

```
void UTG_AsyncTask::SetReadyToDestroy()
```

AST · строки 21–25

```
23 Вызывает UBlueprintAsyncActionBase::SetReadyToDestroy()
24 Вызывает FTG_AsyncTaskManager::GetInstance().UnRegisterTask(this)
```

<a id="sym-817046"></a>

## UTG_AsyncTask::Activate

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_AsyncTask.cpp, строка 27 · function

```
void UTG_AsyncTask::Activate()
```

Передаёт управление TextureGraphEngine::SetRunEngine без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает TextureGraphEngine::SetRunEngine()
```

<a id="sym-817047"></a>

## GetParamPin

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 28 · function

```
UTG_Pin * GetParamPin(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName)
```

AST · строки 28–39

```
30 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
32   Если (InTextureGraph)
34     Возвращает InTextureGraph->Graph()->FindParamPin(ParameterName)
38 Возвращает nullptr
```

<a id="sym-817048"></a>

## GetParamExpression

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 42 · function

```
T_Expr * GetParamExpression(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName)
```

AST · строки 42–51

```
44 Объявляет — UTG_Pin* PinParam = GetParamPin(WorldContextObject, InTextureGraph, ParameterName);
45 Если (PinParam)
47   Возвращает Cast<T_Expr>(PinParam->GetNodePtr()->GetExpression())
50 Возвращает nullptr
```

<a id="sym-817049"></a>

## SetParameterValue_Generic

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 54 · function

```
void SetParameterValue_Generic(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,T_Expr_Value ParameterValue,FString FunctionName)
```

AST · строки 54–65

```
56 Объявляет — UTG_Pin* PinParam = GetParamPin(WorldContextObject, InTextureGraph, ParameterName);
57 Если (PinParam)
59   Вызывает PinParam->SetValue(ParameterValue)
61 Иначе
63   Вызывает UTG_BlueprintFunctionLibrary::AddParamWarning(ParameterName, InTextureGraph, FunctionName)
```

<a id="sym-817050"></a>

## GetParameterValue_Generic

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 68 · function

```
T_Expr_Value GetParameterValue_Generic(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,FString FunctionName,T_Expr_Value & OutValue)
```

AST · строки 68–82

```
70 Объявляет — UTG_Pin* PinParam = GetParamPin(WorldContextObject, InTextureGraph, ParameterName);
72 Если (PinParam)
74   Вызывает PinParam->GetValue(OutValue)
76 Иначе
78   Вызывает UTG_BlueprintFunctionLibrary::AddParamWarning(ParameterName, InTextureGraph, FunctionName)
81 Возвращает OutValue
```

<a id="sym-817051"></a>

## UTG_BlueprintFunctionLibrary::SetTextureParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 85 · function

```
void UTG_BlueprintFunctionLibrary::SetTextureParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,UTexture * ParameterValue)
```

AST с фрагментами · строки 85–112

```
87 Объявляет — UTG_Expression_Texture* ExpressionPtr = GetParamExpression<UTG_Expression_Texture>(WorldContextObject, InTextureGraph, ParameterName);
88 Объявляет — UTextureRenderTarget2D* RenderTarget2D = Cast<UTextureRenderTarget2D>(ParameterValue);
90 Если (ExpressionPtr && ExpressionPtr->CanHandleAsset(ParameterValue))
92   Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(ParameterValue);
93   Если (Texture2D)
95     Объявляет — UTexture2D* DupTexture = (UTexture2D*)StaticDuplicateObject(ParameterValue, GetTransientPackage(), NAME_None, RF_Transient, UTexture2D::StaticClass());
96     Вызывает ExpressionPtr->SetAsset(DupTexture)
100 Ветка препроцессора — #if WITH_EDITOR
101   Вложенное определение — else if (ExpressionPtr && RenderTarget2D)
108 Операция — else { AddParamWarning(ParameterName, InTextureGraph, "SetTextureParameterValue"); }
```

<a id="sym-817052"></a>

## UTG_BlueprintFunctionLibrary::GetTextureParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 114 · function

```
UTexture * UTG_BlueprintFunctionLibrary::GetTextureParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName)
```

AST · строки 114–128

```
116 Объявляет — UTG_Expression_Texture* ExpressionPtr = GetParamExpression<UTG_Expression_Texture>(WorldContextObject, InTextureGraph, ParameterName);
118 Если (ExpressionPtr)
120   Возвращает ExpressionPtr->Source
122 Иначе
124   Вызывает AddParamWarning(ParameterName, InTextureGraph, "SetTextureParameterValue")
127 Возвращает nullptr
```

<a id="sym-817053"></a>

## UTG_BlueprintFunctionLibrary::SetScalarParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 130 · function

```
void UTG_BlueprintFunctionLibrary::SetScalarParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,float ParameterValue)
```

AST · строки 130–133

```
132 Вызывает SetParameterValue_Generic<UTG_Expression_Scalar, float>(WorldContextObject, InTextureGraph, ParameterName, ParameterValue, "SetScalarParameterValue")
```

<a id="sym-817054"></a>

## UTG_BlueprintFunctionLibrary::GetScalarParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 135 · function

```
float UTG_BlueprintFunctionLibrary::GetScalarParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName)
```

AST · строки 135–139

```
137 Объявляет — float ParameterValue = 0.0f;
138 Возвращает GetParameterValue_Generic<float>(WorldContextObject, InTextureGraph, ParameterName, "GetScalarParameterValue", ParameterValue)
```

<a id="sym-817055"></a>

## UTG_BlueprintFunctionLibrary::SetVectorParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 141 · function

```
void UTG_BlueprintFunctionLibrary::SetVectorParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,FVector4f ParameterValue)
```

AST · строки 141–144

```
143 Вызывает SetParameterValue_Generic<UTG_Expression_Vector, FVector4f>(WorldContextObject, InTextureGraph, ParameterName, ParameterValue, "SetVectorParameterValue")
```

<a id="sym-817056"></a>

## UTG_BlueprintFunctionLibrary::GetVectorParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 146 · function

```
FVector4f UTG_BlueprintFunctionLibrary::GetVectorParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName)
```

AST · строки 146–150

```
148 Объявляет — FVector4f ParameterValue = FVector4f::Zero();
149 Возвращает GetParameterValue_Generic<FVector4f>(WorldContextObject, InTextureGraph, ParameterName, "GetVectorParameterValue", ParameterValue)
```

<a id="sym-817057"></a>

## UTG_BlueprintFunctionLibrary::SetColorParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 152 · function

```
void UTG_BlueprintFunctionLibrary::SetColorParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,FLinearColor ParameterValue)
```

AST · строки 152–155

```
154 Вызывает SetParameterValue_Generic<UTG_Expression_Color, FLinearColor>(WorldContextObject, InTextureGraph, ParameterName, ParameterValue, "SetColorParameterValue")
```

<a id="sym-817058"></a>

## UTG_BlueprintFunctionLibrary::GetColorParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 157 · function

```
FLinearColor UTG_BlueprintFunctionLibrary::GetColorParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName)
```

AST · строки 157–161

```
159 Объявляет — FLinearColor ParameterValue = FLinearColor::Black;
160 Возвращает GetParameterValue_Generic<FLinearColor>(WorldContextObject, InTextureGraph, ParameterName, "GetColorParameterValue", ParameterValue)
```

<a id="sym-817059"></a>

## UTG_BlueprintFunctionLibrary::SetBoolParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 163 · function

```
void UTG_BlueprintFunctionLibrary::SetBoolParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,bool bParameterValue)
```

AST · строки 163–166

```
165 Вызывает SetParameterValue_Generic<UTG_Expression_Bool, bool>(WorldContextObject, InTextureGraph, ParameterName, bParameterValue, "SetBoolParameterValue")
```

<a id="sym-817060"></a>

## UTG_BlueprintFunctionLibrary::GetBoolParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 168 · function

```
bool UTG_BlueprintFunctionLibrary::GetBoolParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName)
```

AST · строки 168–172

```
170 Объявляет — bool bParameterValue = false;
171 Возвращает GetParameterValue_Generic<bool>(WorldContextObject, InTextureGraph, ParameterName, "GetBoolParameterValue", bParameterValue)
```

<a id="sym-817061"></a>

## UTG_BlueprintFunctionLibrary::SetStringParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 174 · function

```
void UTG_BlueprintFunctionLibrary::SetStringParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,FString ParameterValue)
```

AST · строки 174–177

```
176 Вызывает SetParameterValue_Generic<UTG_Expression_String, FString>(WorldContextObject, InTextureGraph, ParameterName, ParameterValue, "SetStringParameterValue")
```

<a id="sym-817062"></a>

## UTG_BlueprintFunctionLibrary::GetStringParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 179 · function

```
FString UTG_BlueprintFunctionLibrary::GetStringParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName)
```

AST · строки 179–183

```
181 Объявляет — FString ParameterValue;
182 Возвращает GetParameterValue_Generic<FString>(WorldContextObject, InTextureGraph, ParameterName, "GetStringParameterValue", ParameterValue)
```

<a id="sym-817063"></a>

## UTG_BlueprintFunctionLibrary::SetSettingsParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 185 · function

```
void UTG_BlueprintFunctionLibrary::SetSettingsParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,int Width,int Height,FName FileName,FName Path,ETG_TextureFormat Format,ETG_TexturePresetType TextureType,TextureGroup LODTextureGroup,TextureCompressionSettings Compression,bool SRGB)
```

AST · строки 185–240

```
189 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
191   Объявляет — bool bFoundParameter = false;
192   Объявляет — bool bSizeError = false;
193   Объявляет — bool bPathError = false;
194   Объявляет — bool bNameError = false;
196   Объявляет — const FString FunctionName = "SetSettingsParameterValue";
198   Если (Path.ToString().IsEmpty() || Path == "None")
200     Записывает в bPathError значение true
202   Если (FileName.ToString().IsEmpty() || FileName == "None")
204     Записывает в bNameError значение true
208   Если (InTextureGraph && !bSizeError && !bPathError && !bNameError)
210     Объявляет — auto PinParam = InTextureGraph->Graph()->FindParamPin(ParameterName);
211     Если (PinParam)
213       Объявляет — auto ExpressionPtr = Cast<UTG_Expression_OutputSettings>(PinParam->GetNodePtr()->GetExpression());
214       Если (ExpressionPtr)
216         Объявляет — FTG_OutputSettings ParameterValue;
217         Вызывает ParameterValue.Set(Width, Height, FileName, Path, Format, TextureType, Compression, LODTextureGroup, SRGB)
218         Записывает в ExpressionPtr->Settings значение ParameterValue
219         Записывает в PinParam->EditSelfVar()->EditAs<FTG_OutputSettings>() значение ParameterValue
220         Записывает в bFoundParameter значение true
224     Если (!bFoundParameter)
226       Вызывает AddParamWarning(ParameterName, InTextureGraph, FunctionName)
230   Если (bPathError)
232     Вызывает AddError(InTextureGraph, FunctionName, "Invalid path try to set a valid path , path connot be empty or none")
235   Если (bNameError)
237     Вызывает AddError(InTextureGraph, FunctionName, "Invalid file name , file name cannot be empty or None")
```

<a id="sym-817064"></a>

## UTG_BlueprintFunctionLibrary::GetSettingsParameterValue

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 242 · function

```
FTG_OutputSettings UTG_BlueprintFunctionLibrary::GetSettingsParameterValue(UObject * WorldContextObject,UTextureGraph * InTextureGraph,FName ParameterName,int & Width,int & Height)
```

AST · строки 242–268

```
244 Объявляет — FTG_OutputSettings ParameterValue;
246 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
248   Объявляет — auto bFoundParameter = false;
249   Если (InTextureGraph)
251     Объявляет — auto PinParam = InTextureGraph->Graph()->FindParamPin(ParameterName);
252     Если (PinParam)
254       Записывает в ParameterValue значение PinParam->GetSelfVar()->GetAs<FTG_OutputSettings>()
255       Записывает в Width значение (int)ParameterValue.Width
256       Записывает в Height значение (int)ParameterValue.Height
257       Записывает в bFoundParameter значение true
261   Если (!bFoundParameter)
263     Вызывает AddParamWarning(ParameterName, InTextureGraph, "GetSettingsParameterValue")
267 Возвращает ParameterValue
```

<a id="sym-817065"></a>

## UTG_BlueprintFunctionLibrary::RenderTextureGraph

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 270 · function

```
const TArray<UTextureRenderTarget2D * > & UTG_BlueprintFunctionLibrary::RenderTextureGraph(UObject * WorldContextObject,UTextureGraphBase * InTextureGraph)
```

Границы Ctags · строки 270–274

```
272 Объявляет — UTG_AsyncRenderTask* Task = UTG_AsyncRenderTask::TG_AsyncRenderTask(InTextureGraph);
273 Возвращает Task->ActivateBlocking(nullptr)
```

<a id="sym-817066"></a>

## UTG_BlueprintFunctionLibrary::ExportTextureGraph

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 276 · function

```
void UTG_BlueprintFunctionLibrary::ExportTextureGraph(UObject * WorldContextObject,UTextureGraphBase * InTextureGraph,bool bOverwriteTextures,bool bSave,bool bExportAll)
```

AST · строки 276–283

```
278 Если (InTextureGraph != nullptr)
280   Объявляет — UTG_AsyncExportTask* Task = UTG_AsyncExportTask::TG_AsyncExportTask(InTextureGraph, bOverwriteTextures, bSave, bExportAll);
281   Вызывает Task->ActivateBlocking(nullptr)
```

<a id="sym-817067"></a>

## UTG_BlueprintFunctionLibrary::AddParamWarning

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 285 · function

```
void UTG_BlueprintFunctionLibrary::AddParamWarning(FName ParamName,UObject * ObjectPtr,FString FunctionName)
```

AST · строки 285–293

```
287 Объявляет — FFormatNamedArguments Arguments;
288 Вызывает Arguments.Add(TEXT("ParamName"), FText::FromName(ParamName))
289 Вызывает FMessageLog("PIE").Warning() ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("{FunctionName}", "{FunctionName} called on"), FText::FromString(FunctionName)))) ->AddToken(FUObjectToken::Create(ObjectPtr)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("WithInvalidParam", "with invalid ParameterName '{ParamName}'. This is likely due to a Blueprint error."), Arguments)))
```

<a id="sym-817068"></a>

## UTG_BlueprintFunctionLibrary::AddError

Plugins/TextureGraph/Source/TextureGraph/Private/Blueprint/TG_BlueprintFunctionLibrary.cpp, строка 295 · function

```
void UTG_BlueprintFunctionLibrary::AddError(UObject * ObjectPtr,FString FunctionName,FString Error)
```

AST · строки 295–301

```
297 Вызывает FMessageLog("PIE").Error() ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("{FunctionName}", "{FunctionName} called on"), FText::FromString(FunctionName)))) ->AddToken(FUObjectToken::Create(ObjectPtr)) ->AddToken(FTextToken::Create(FText::FromString(Error)))
```

<a id="sym-817069"></a>

## UTG_Expression_NormalFromHeightMap::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Adjustment/TG_Expression_NormalFromHeightMap.cpp, строка 8 · function

```
void UTG_Expression_NormalFromHeightMap::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 8–27

```
10 Вызывает Super::Evaluate(InContext)
12 Если (!Input)
14   Записывает в Output значение FTG_Texture::GetBlack()
15   Завершает вызов без значения
18 Объявляет — auto DesiredDesc = Output.Descriptor;
21 Если (Output.Descriptor.TextureFormat == ETG_TextureFormat::Auto)
23   Записывает в DesiredDesc.TextureFormat значение ETG_TextureFormat::BGRA8
26 Записывает в Output значение T_Conversions::CreateNormalFromHeightMap(InContext->Cycle, Input, Offset, Strength, InContext->TargetId, DesiredDesc)
```

<a id="sym-817070"></a>

## UTG_Expression_NormalFromHeightMap::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Adjustment/TG_Expression_NormalFromHeightMap.cpp, строка 29 · function

```
bool UTG_Expression_NormalFromHeightMap::Validate(MixUpdateCyclePtr Cycle)
```

AST · строки 29–39

```
31 Если (Output.Descriptor.TextureFormat != ETG_TextureFormat::Auto && TextureHelper::GetNumChannelsFromTGTextureFormat(Output.Descriptor.TextureFormat) < 3)
33   Объявляет — UMixInterface* ParentMix = Cast<UMixInterface>(GetOutermostObject());
34   Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::NODE_WARNING);
36   Вызывает TextureGraphEngine::GetErrorReporter(ParentMix)->ReportWarning(ErrorType, FString::Printf(TEXT("Output requires minimum 3 channels to display normal correctly")), GetParentNode())
38 Возвращает Super::Validate(Cycle)
```

<a id="sym-817071"></a>

## UTG_Expression_Array4::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Arrays/TG_Expression_Array.cpp, строка 11 · function

```
void UTG_Expression_Array4::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 11–41

```
13 Вызывает Super::Evaluate(InContext)
15 Вызывает Output.SetNum(4)
22 Если (Input1)
23   Вызывает Output.Set(0, Input1)
24 Иначе
25   Вызывает Output.Set(0, FTG_Texture::GetBlack())
27 Если (Input2)
28   Вызывает Output.Set(1, Input2)
29 Иначе
30   Вызывает Output.Set(1, FTG_Texture::GetBlack())
32 Если (Input3)
33   Вызывает Output.Set(2, Input3)
34 Иначе
35   Вызывает Output.Set(2, FTG_Texture::GetBlack())
37 Если (Input4)
38   Вызывает Output.Set(3, Input4)
39 Иначе
40   Вызывает Output.Set(3, FTG_Texture::GetBlack())
```

<a id="sym-817072"></a>

## UTG_Expression_ArrayGrid::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Arrays/TG_Expression_ArrayGrid.cpp, строка 12 · function

```
void UTG_Expression_ArrayGrid::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 12–83

```
14 Вызывает Super::Evaluate(InContext)
16 Объявляет — TArray<TiledBlobPtr> Inputs;
17 Вызывает Inputs.Reserve(Input.Num())
21 Цикл — for (int Index = 0; Index < Input.Num(); Index++)
23   Объявляет — FTG_Variant& InputItem = Input.Get(Index);
24   Если (InputItem.IsTexture())
26     Объявляет — FTG_Texture InputTexture = InputItem.GetTexture();
27     Вызывает Inputs.Add(InputTexture)
32 Если (Inputs.IsEmpty())
34   Записывает в Output значение FTG_Texture::GetBlack()
35   Завершает вызов без значения
38 Объявляет — int32 OutRows = 0;
39 Объявляет — int32 OutCols = 0;
40 Если (Rows <= 0 && Columns <= 0)
42   Объявляет — int32 Count = FMath::CeilToInt(FMath::Sqrt((float)Inputs.Num()));
43   Записывает в OutRows значение OutCols = Count
45 Иначе
45   Если (Rows <= 0 && Columns > 0)
47     Записывает в OutCols значение std::min<int32>(Columns, Inputs.Num())
48     Записывает в OutRows значение std::ceil((float)Inputs.Num() / (float)OutCols)
50   Иначе
50     Если (Rows > 0 && Columns <= 0)
52       Записывает в OutRows значение std::min<int32>(Rows, Inputs.Num())
53       Записывает в OutCols значение std::ceil((float)Inputs.Num() / (float)OutRows)
55     Иначе
57       Записывает в OutRows значение Rows
58       Записывает в OutCols значение Columns
62 Записывает в OutRows значение std::max(OutRows, 1)
63 Записывает в OutCols значение std::max(OutCols, 1)
65 Если (OutRows * OutCols > Inputs.Num())
67   Объявляет — FTextureGraphErrorReporter* ErrorReporter = TextureGraphEngine::GetErrorReporter(InContext->Cycle->GetMix());
68   Если (ErrorReporter)
70     Вызывает ErrorReporter->ReportWarning((int32)ETextureGraphErrorType::NODE_WARNING, FString::Printf(TEXT("Number of rows and columns for the tiling do not match the number of inputs. Grid: %d x %d [Max Inputs: %d]. Padding with transparent images (background color will blend through)."), OutRows, OutCols, Inputs.Num()), GetParentNode())
74   Объявляет — int32 NumDesiredEntires = OutRows * OutCols;
75   Цикл — for (int32 Index = Inputs.Num(); Index < NumDesiredEntires; Index++)
77     Вызывает Inputs.Add(TextureHelper::GetTransparent())
81 Объявляет — BufferDescriptor DesiredDesc = Output.Descriptor;
82 Записывает в Output значение T_ArrayGrid::Create(InContext->Cycle, DesiredDesc, Inputs, OutRows, OutCols, BackgroundColor)
```

<a id="sym-817073"></a>

## UTG_Expression_ArrayConcat::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Arrays/TG_Expression_ArrayOps.cpp, строка 14 · function

```
void UTG_Expression_ArrayConcat::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 14–46

```
16 Вызывает Super::Evaluate(InContext)
18 Объявляет — uint32 Input1Count = (uint32)Input1.Num();
19 Объявляет — uint32 Input2Count = (uint32)Input2.Num();
20 Объявляет — uint32 MaxCount = Input1Count + Input2Count;
21 Вызывает Output.SetNum(MaxCount)
23 Объявляет — uint32 ActualStartIndex = StartIndex >= 0 ? StartIndex : 0;
25 Если (ActualStartIndex >= MaxCount || ActualStartIndex >= Input1Count)
27   Объявляет — FTextureGraphErrorReporter* ErrorReporter = TextureGraphEngine::GetErrorReporter(InContext->Cycle->GetMix());
29   Если (ErrorReporter)
31     Вызывает ErrorReporter->ReportWarning((int32)ETextureGraphErrorType::NODE_WARNING, FString::Printf(TEXT("Invalid starting index for Input-1 in the output array specified: %d [Input-1 Size: %d | Output Size: %d]."), StartIndex, Input1Count, MaxCount), GetParentNode())
35   Записывает в ActualStartIndex значение 0
38 Цикл — for (uint32 i = 0; i < Input2Count && i < ActualStartIndex; i++)
39   Вызывает Output.Set(i, Input2.GetArray()[i])
41 Цикл — for (uint32 i = 0; i < Input1Count; i++)
42   Вызывает Output.Set(i + ActualStartIndex, Input1.GetArray()[i])
44 Цикл — for (uint32 i = ActualStartIndex; i < Input2Count; i++)
45   Вызывает Output.Set(i + Input1Count, Input2.GetArray()[i])
```

<a id="sym-817074"></a>

## UTG_Expression_ArraySplit::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Arrays/TG_Expression_ArrayOps.cpp, строка 51 · function

```
void UTG_Expression_ArraySplit::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 51–102

```
53 Вызывает Super::Evaluate(InContext)
55 Если (Input.GetArray().IsEmpty())
57   Вызывает Sliced.SetNum(1)
58   Вызывает Spliced.SetNum(1)
59   Вызывает Sliced.Set(0, FTG_Texture::GetBlack())
60   Вызывает Spliced.Set(0, FTG_Texture::GetBlack())
61   Завершает вызов без значения
64 Если (EndIndex < 0 || EndIndex < StartIndex)
65   Записывает в EndIndex значение Input.Num()
66 Если (StartIndex < 0)
67   Записывает в StartIndex значение 0
69 Вызывает check(StartIndex <= EndIndex)
71 Объявляет — int32 InputCount = Input.Num();
72 Объявляет — int32 SlicedCount = std::min(EndIndex - StartIndex, InputCount - 1);
73 Объявляет — int32 SplicedCount = std::max(StartIndex + (InputCount - EndIndex), 0);
75 Если (SlicedCount > 0)
77   Вызывает Sliced.SetNum(SlicedCount)
78   Цикл — for (int i = 0; i < SlicedCount; i++)
79     Вызывает Sliced.Set(i, Input.GetArray()[StartIndex + i])
81 Иначе
83   Вызывает Sliced.SetNum(1)
84   Вызывает Sliced.Set(0, FTG_Texture::GetBlack())
87 Если (SplicedCount > 0)
89   Вызывает Spliced.SetNum(SplicedCount)
91   Цикл — for (int i = 0; i < StartIndex; i++)
92     Вызывает Spliced.Set(i, Input.GetArray()[i])
94   Цикл — for (int i = EndIndex; i < Input.Num(); i++)
95     Вызывает Spliced.Set(i - EndIndex + StartIndex, Input.GetArray()[i])
97 Иначе
99   Вызывает Spliced.SetNum(1)
100   Вызывает Spliced.Set(0, FTG_Texture::GetBlack())
```

<a id="sym-817075"></a>

## UTG_Expression_ChannelCombiner::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Channel/TG_Expression_ChannelCombiner.cpp, строка 10 · function

```
void UTG_Expression_ChannelCombiner::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 10–62

```
12 Вызывает Super::Evaluate(InContext)
14 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_ChannelCombiner>(TEXT("T_ChannelCombiner"));
16 Вызывает check(RenderMaterial)
17 Объявляет — TiledBlobPtr Source = nullptr;
19 Если (!Red)
20   Записывает в Red значение FTG_Texture::GetBlack()
21 Иначе
22   Записывает в Source значение Red
24 Если (!Green)
25   Записывает в Green значение FTG_Texture::GetBlack()
26 Иначе
26   Если (!Source)
27     Записывает в Source значение Green
29 Если (!Blue)
30   Записывает в Blue значение FTG_Texture::GetBlack()
31 Иначе
31   Если (!Source)
32     Записывает в Source значение Blue
34 Если (!Alpha)
35   Записывает в Alpha значение FTG_Texture::GetWhite()
36 Иначе
36   Если (!Source)
37     Записывает в Source значение Alpha
40 Если (!Source)
42   Записывает в Output значение TextureHelper::GetBlack()
43   Завершает вызов без значения
46 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
48 Вызывает RenderJob ->AddArg(ARG_BLOB(Red, "SourceRed")) ->AddArg(ARG_BLOB(Green, "SourceGreen")) ->AddArg(ARG_BLOB(Blue, "SourceBlue")) ->AddArg(ARG_BLOB(Alpha, "SourceAlpha"))
55 Объявляет — const FString Name = TEXT("ChannelCombiner");
57 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
58 Записывает в Desc.ItemsPerPoint значение 4
60 Записывает в Output значение RenderJob->InitResult(Name, &Desc)
61 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
```

<a id="sym-817076"></a>

## GenericEvaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Channel/TG_Expression_ChannelSplitter.cpp, строка 13 · function

```
void GenericEvaluate(FTG_EvaluationContext * InContext,FString ChannelName,FTG_Texture & Input,FTG_Texture & Output)
```

AST · строки 13–40

```
15 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_PixelShaderType>(TEXT("T_ChannelSplitter_") + ChannelName);
17 Вызывает check(RenderMaterial)
19 Если (!Input)
21   Записывает в Output значение FTG_Texture::GetBlack()
22   Завершает вызов без значения
25 Объявляет — FTG_Texture Default = FTG_Texture::GetWhite();
26 Объявляет — TiledBlobRef Source = InContext->Inputs.GetVar("Input")->GetAsWithDefault<FTG_Texture>(Default).RasterBlob;
28 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
30 Вызывает RenderJob ->AddArg(ARG_BLOB(Source, "SourceTexture"))
34 Объявляет — const FString Name = TEXT("ChannelSplitter_") + ChannelName;
36 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
38 Записывает в Output значение RenderJob->InitResult(Name, &Desc)
39 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
```

<a id="sym-817077"></a>

## UTG_Expression_ChannelSplitter::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Channel/TG_Expression_ChannelSplitter.cpp, строка 42 · function

```
void UTG_Expression_ChannelSplitter::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 42–59

```
44 Вызывает Super::Evaluate(InContext)
46 Если (!Input)
48   Записывает в Red значение FTG_Texture::GetBlack()
49   Записывает в Green значение FTG_Texture::GetBlack()
50   Записывает в Blue значение FTG_Texture::GetBlack()
51   Записывает в Alpha значение FTG_Texture::GetBlack()
52   Завершает вызов без значения
55 Вызывает GenericEvaluate<FSH_ChannelSplitter_Red>(InContext, TEXT("Red"), Input, Red)
56 Вызывает GenericEvaluate<FSH_ChannelSplitter_Green>(InContext, TEXT("Green"), Input, Green)
57 Вызывает GenericEvaluate<FSH_ChannelSplitter_Blue>(InContext, TEXT("Blue"), Input, Blue)
58 Вызывает GenericEvaluate<FSH_ChannelSplitter_Alpha>(InContext, TEXT("Alpha"), Input, Alpha)
```

<a id="sym-817078"></a>

## UTG_Expression_ChannelSwizzle::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Channel/TG_Expression_ChannelSwizzle.cpp, строка 10 · function

```
void UTG_Expression_ChannelSwizzle::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 10–44

```
12 Вызывает Super::Evaluate(InContext)
14 Если (!Input)
16   Записывает в Output значение FTG_Texture::GetBlack()
17   Завершает вызов без значения
20 Объявляет — FTG_Texture Default = FTG_Texture::GetBlack();
21 Объявляет — TiledBlobRef Source = InContext->Inputs.GetVar("Input")->GetAsWithDefault<FTG_Texture>(Default).RasterBlob;
23 Объявляет — FSH_ChannelSwizzle::FPermutationDomain PermutationVector;
24 Вызывает PermutationVector.Set<FVar_SwizzleDstChannelRed>((int32)RedChannel)
25 Вызывает PermutationVector.Set<FVar_SwizzleDstChannelGreen>((int32)GreenChannel)
26 Вызывает PermutationVector.Set<FVar_SwizzleDstChannelBlue>((int32)BlueChannel)
27 Вызывает PermutationVector.Set<FVar_SwizzleDstChannelAlpha>((int32)AlphaChannel)
29 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_ChannelSwizzle>(TEXT("T_ChannelSwizzle"), PermutationVector);
30 Вызывает check(RenderMaterial)
32 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
33 Вызывает RenderJob ->AddArg(ARG_BLOB(Source, "SourceTexture")) ->AddArg(WithUnbounded(ARG_INT((int32)RedChannel, "RedChannel"))) ->AddArg(WithUnbounded(ARG_INT((int32)GreenChannel, "GreenChannel"))) ->AddArg(WithUnbounded(ARG_INT((int32)BlueChannel, "BlueChannel"))) ->AddArg(WithUnbounded(ARG_INT((int32)AlphaChannel, "AlphaChannel")))
41 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
42 Записывает в Output значение RenderJob->InitResult("ChannelSwizzle", &Desc)
43 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
```

<a id="sym-817079"></a>

## ColorTemperatureRGB

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_ColorCorrection.cpp, строка 12 · function

```
FLinearColor ColorTemperatureRGB(float Temperature)
```

AST · строки 12–33

```
14 Объявляет — static const int NumElements = 3;
15 Объявляет — static const float CoolConv[NumElements][NumElements] = { { 0.0f, -2902.1955373783176f, -8257.7997278925690f }, { 0.0f, 1669.5803561666639f, 2575.2827530017594f }, { 1.0f, 1.3302673723350029f, 1.8993753891711275f } };
21 Объявляет — static const float WarmConv[NumElements][NumElements] = { { 1745.0425298314172f, 1216.6168361476490f, -8257.7997278925690f }, { -2666.3474220535695f, -2173.1012343082230f, 2575.2827530017594f }, { 0.55995389139931482f, 0.70381203140554553f, 1.8993753891711275f } };
27 Объявляет — const auto Mat = (Temperature <= 6500.0f) ? CoolConv : WarmConv;
28 Объявляет — float V0 = FMath::Clamp(Mat[0][0] / (Temperature + Mat[1][0]) + Mat[2][0], 0.0f, 1.0f);
29 Объявляет — float V1 = FMath::Clamp(Mat[0][1] / (Temperature + Mat[1][1]) + Mat[2][1], 0.0f, 1.0f);
30 Объявляет — float V2 = FMath::Clamp(Mat[0][2] / (Temperature + Mat[1][2]) + Mat[2][2], 0.0f, 1.0f);
32 Возвращает FLinearColor(V0, V1, V2, 0.0f)
```

<a id="sym-817080"></a>

## UTG_Expression_ColorCorrection::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_ColorCorrection.cpp, строка 35 · function

```
void UTG_Expression_ColorCorrection::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 35–68

```
37 Вызывает Super::Evaluate(InContext)
39 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_ColorCorrection>(TEXT("T_ColorCorrection"));
41 Вызывает check(RenderMaterial)
43 Если (!Input)
45   Записывает в Output значение FTG_Texture::GetBlack()
46   Завершает вызов без значения
49 Объявляет — FLinearColor TemperatureRGB = ColorTemperatureRGB(FMath::Clamp(Temperature, 1000.0f, 20000.0f));
51 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
53 Вызывает RenderJob ->AddArg(ARG_BLOB(Input, "Input")) ->AddArg(ARG_FLOAT(Brightness, "Brightness")) ->AddArg(ARG_FLOAT(Contrast, "Contrast")) ->AddArg(ARG_FLOAT(Gamma, "Gamma")) ->AddArg(ARG_FLOAT(Saturation, "Saturation")) ->AddArg(ARG_LINEAR_COLOR(TemperatureRGB, "TemperatureRGB")) ->AddArg(ARG_FLOAT(TemperatureStrength, "TemperatureStrength")) ->AddArg(ARG_FLOAT(TemperatureBrightnessNormalization, "TemperatureBrightnessNormalization"))
64 Объявляет — const FString Name = TEXT("ColorCorrection");
65 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
66 Записывает в Output значение RenderJob->InitResult(Name, &Desc)
67 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
```

<a id="sym-817081"></a>

## UTG_Expression_Grayscale::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_Grayscale.cpp, строка 10 · function

```
void UTG_Expression_Grayscale::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 10–34

```
12 Вызывает Super::Evaluate(InContext)
14 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Grayscale>(TEXT("T_Grayscale"));
16 Вызывает check(RenderMaterial)
18 Если (!Input)
20   Записывает в Output значение FTG_Texture::GetBlack()
21   Завершает вызов без значения
24 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
26 Вызывает RenderJob ->AddArg(ARG_BLOB(Input, "SourceTexture"))
30 Объявляет — const FString Name = TEXT("Grayscale");
31 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
32 Записывает в Output значение RenderJob->InitResult(Name, &Desc)
33 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
```

<a id="sym-817082"></a>

## UTG_Expression_RGB2HSV::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_HSV.cpp, строка 14 · function

```
FTG_Texture UTG_Expression_RGB2HSV::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 14–38

```
16 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_RGB2HSV>(TEXT("T_RGB2HSV"));
18 Вызывает check(RenderMaterial)
20 Если (!Input)
22   Возвращает FTG_Texture::GetBlack()
25 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
27 Вызывает RenderJob ->AddArg(ARG_BLOB(Input.GetTexture(InContext), "Input"))
31 Объявляет — const FString Name = TEXT("RGB2HSV");
32 Объявляет — BufferDescriptor Desc = Output.EditTexture().GetBufferDescriptor();
34 Объявляет — TiledBlobPtr OutputResult = RenderJob->InitResult(Name, &Desc);
35 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
37 Возвращает OutputResult
```

<a id="sym-817083"></a>

## UTG_Expression_RGB2HSV::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_HSV.cpp, строка 40 · function

```
FVector4f UTG_Expression_RGB2HSV::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const ValuePtr,size_t Count)
```

AST · строки 40–46

```
42 Вызывает check(ValuePtr && Count == 1)
43 Объявляет — const FVector4f& C = ValuePtr[0];
44 Объявляет — FLinearColor Result = ColorUtil::RGB2HSV(FLinearColor(C.X, C.Y, C.Z, 1.0f));
45 Возвращает FVector4f(Result.R, Result.G, Result.B, 1.0f)
```

<a id="sym-817084"></a>

## UTG_Expression_HSV2RGB::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_HSV.cpp, строка 51 · function

```
FTG_Texture UTG_Expression_HSV2RGB::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 51–74

```
53 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_HSV2RGB>(TEXT("T_HSV2RGB"));
55 Вызывает check(RenderMaterial)
57 Если (!Input)
59   Возвращает FTG_Texture::GetBlack()
62 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
64 Вызывает RenderJob ->AddArg(ARG_BLOB(Input.GetTexture(InContext), "Input"))
68 Объявляет — const FString Name = TEXT("HSV2RGB");
69 Объявляет — BufferDescriptor Desc = Output.EditTexture().GetBufferDescriptor();
70 Объявляет — TiledBlobPtr OutputResult = RenderJob->InitResult(Name, &Desc);
71 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
73 Возвращает OutputResult
```

<a id="sym-817085"></a>

## UTG_Expression_HSV2RGB::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_HSV.cpp, строка 76 · function

```
FVector4f UTG_Expression_HSV2RGB::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const ValuePtr,size_t Count)
```

AST · строки 76–82

```
78 Вызывает check(ValuePtr && Count == 1)
79 Объявляет — const FVector4f& C = ValuePtr[0];
80 Объявляет — FLinearColor Result = ColorUtil::HSV2RGB(FLinearColor(C.X, C.Y, C.Z, 1.0f));
81 Возвращает FVector4f(Result.R, Result.G, Result.B, 1.0f)
```

<a id="sym-817086"></a>

## UTG_Expression_HSV::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_HSV.cpp, строка 87 · function

```
FTG_Texture UTG_Expression_HSV::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 87–114

```
89 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_HSV>(TEXT("T_HSV"));
91 Вызывает check(RenderMaterial)
93 Если (!Input)
95   Возвращает FTG_Texture::GetBlack()
98 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
100 Вызывает RenderJob ->AddArg(ARG_BLOB(Input.GetTexture(InContext), "Input")) ->AddArg(ARG_FLOAT(Hue, "Hue")) ->AddArg(ARG_FLOAT(Saturation, "Saturation")) ->AddArg(ARG_FLOAT(Value, "Value"))
107 Объявляет — const FString Name = TEXT("HSV");
108 Объявляет — BufferDescriptor Desc = Output.EditTexture().GetBufferDescriptor();
110 Объявляет — TiledBlobPtr OutputResult = RenderJob->InitResult(Name, &Desc);
111 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
113 Возвращает OutputResult
```

<a id="sym-817087"></a>

## UTG_Expression_HSV::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_HSV.cpp, строка 116 · function

```
FVector4f UTG_Expression_HSV::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const ValuePtr,size_t Count)
```

AST · строки 116–122

```
118 Вызывает check(ValuePtr && Count == 1)
119 Объявляет — const FVector4f& C = ValuePtr[0];
120 Объявляет — FLinearColor Result = ColorUtil::HSVTweak(FLinearColor(C.X, C.Y, C.Z, 1.0f), Hue, Saturation, Value);
121 Возвращает FVector4f(Result.R, Result.G, Result.B, 1.0f)
```

<a id="sym-817088"></a>

## UTG_Expression_Premult::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Color/TG_Expression_Premult.cpp, строка 11 · function

```
void UTG_Expression_Premult::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 11–34

```
13 Вызывает Super::Evaluate(InContext)
15 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Premult>(TEXT("T_Premult"));
17 Вызывает check(RenderMaterial)
19 Если (!Input)
21   Записывает в Output значение FTG_Texture::GetBlack()
22   Завершает вызов без значения
25 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
26 Вызывает RenderJob ->AddArg(ARG_BLOB(Input, "Input"))
30 Объявляет — const FString Name = TEXT("Premult");
31 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
32 Записывает в Output значение RenderJob->InitResult(Name, &Desc)
33 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
```

<a id="sym-817089"></a>

## FTG_PinConnectionChange::StoreChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/CommandChange/TG_PinConnectionChange.cpp, строка 9 · function

```
void FTG_PinConnectionChange::StoreChange(UTG_Graph * InGraph,UTG_Node & NodeFrom,FTG_Name & PinFromName)
```

AST · строки 9–18

```
11 Ветка препроцессора — #if WITH_EDITOR
12   Если (!GIsTransacting && GUndo)
14     Объявляет — TUniquePtr<FTG_PinConnectionChange> Change = MakeUnique<FTG_PinConnectionChange>(InGraph, NodeFrom, PinFromName);
15     Вызывает GUndo->StoreUndo(InGraph, MoveTemp(Change))
```

<a id="sym-817090"></a>

## FTG_PinConnectionChange::FTG_PinConnectionChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/CommandChange/TG_PinConnectionChange.cpp, строка 20 · function

```
FTG_PinConnectionChange::FTG_PinConnectionChange(UTG_Graph * InGraph,UTG_Node & NodeTo,FTG_Name & PinToName)
```

AST · строки 20–25

```
21 Инициализирует — : FCommandChange() , Graph(InGraph)
24 Записывает в PinTo значение NodeTo.GetPin(PinToName)
```

<a id="sym-817091"></a>

## FTG_PinConnectionChange::Revert

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/CommandChange/TG_PinConnectionChange.cpp, строка 27 · function

```
void FTG_PinConnectionChange::Revert(UObject * Object)
```

AST · строки 27–34

```
29 Вызывает check(PinTo)
32 Если (!PinTo->IsConnected())
33   Вызывает PinTo->GetNodePtr()->OnPinConnectionUndo(PinTo->GetId())
```

<a id="sym-817092"></a>

## FTG_PinConnectionBreakChange::StoreChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/CommandChange/TG_PinConnectionChange.cpp, строка 38 · function

```
void FTG_PinConnectionBreakChange::StoreChange(UTG_Graph * InGraph,UTG_Node & NodeFrom,FTG_Name & PinFromName)
```

AST · строки 38–47

```
40 Ветка препроцессора — #if WITH_EDITOR
41   Если (!GIsTransacting && GUndo)
43     Объявляет — TUniquePtr<FTG_PinConnectionBreakChange> Change = MakeUnique<FTG_PinConnectionBreakChange>(InGraph, NodeFrom, PinFromName);
44     Вызывает GUndo->StoreUndo(InGraph, MoveTemp(Change))
```

<a id="sym-817093"></a>

## FTG_PinConnectionBreakChange::FTG_PinConnectionBreakChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/CommandChange/TG_PinConnectionChange.cpp, строка 49 · function

```
FTG_PinConnectionBreakChange::FTG_PinConnectionBreakChange(UTG_Graph * InGraph,UTG_Node & NodeTo,FTG_Name & PinToName)
```

AST · строки 49–54

```
50 Инициализирует — : FCommandChange() , Graph(InGraph)
53 Записывает в PinTo значение NodeTo.GetPin(PinToName)
```

<a id="sym-817094"></a>

## FTG_PinConnectionBreakChange::Apply

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/CommandChange/TG_PinConnectionChange.cpp, строка 56 · function

```
void FTG_PinConnectionBreakChange::Apply(UObject * Object)
```

AST · строки 56–71

```
58 Вызывает check(PinTo)
61 Перебор — for (auto OtherPinId : PinTo->GetEdges())
63   Объявляет — auto OtherPin = Graph->GetPin(OtherPinId);
64   Если (OtherPin)
66     Вызывает OtherPin->GetNodePtr()->OnPinConnectionUndo(OtherPin->GetId())
70 Вызывает PinTo->GetNodePtr()->OnPinConnectionUndo(PinTo->GetId())
```

<a id="sym-817095"></a>

## UTG_Expression_Blur::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Blur.cpp, строка 9 · function

```
bool UTG_Expression_Blur::CanEditChange(const FProperty * InProperty) const
```

AST · строки 9–38

```
11 Объявляет — bool bEditCondition = Super::CanEditChange(InProperty);
14 Если (!bEditCondition || this->GetClass() != InProperty->GetOwnerClass())
16   Возвращает bEditCondition
19 Объявляет — const FName PropertyName = InProperty->GetFName();
23 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Blur, Radius))
25   Записывает в bEditCondition значение BlurType == EBlurType::Gaussian || BlurType == EBlurType::Radial
27 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Blur, Angle))
29   Записывает в bEditCondition значение BlurType == EBlurType::Directional
31 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Blur, Strength))
33   Записывает в bEditCondition значение BlurType == EBlurType::Directional || BlurType == EBlurType::Radial
37 Возвращает bEditCondition
```

<a id="sym-817096"></a>

## UTG_Expression_Blur::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Blur.cpp, строка 40 · function

```
void UTG_Expression_Blur::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 40–64

```
42 Вызывает Super::Evaluate(InContext)
44 Если (Input)
46   Если (BlurType == EBlurType::Gaussian)
48     Записывает в Output значение T_Blur::CreateGaussian(InContext->Cycle, Output.GetBufferDescriptor(), Input, Radius, InContext->TargetId)
50   Иначе
50     Если (BlurType == EBlurType::Radial)
52       Записывает в Output значение T_Blur::CreateRadial(InContext->Cycle, Output.GetBufferDescriptor(), Input, Radius, Strength, InContext->TargetId)
54     Иначе
54       Если (BlurType == EBlurType::Directional)
56         Записывает в Output значение T_Blur::CreateDirectional(InContext->Cycle, Output.GetBufferDescriptor(), Input, Angle, Strength, InContext->TargetId)
59 Иначе
61   Записывает в Output значение TextureHelper::GetBlack()
```

<a id="sym-817097"></a>

## UTG_Expression_Brightness::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Brightness.cpp, строка 10 · function

```
void UTG_Expression_Brightness::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 10–25

```
12 Вызывает Super::Evaluate(InContext)
14 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Brightness>(TEXT("T_Brightness"));
16 Вызывает check(RenderMaterial)
18 Если (!Input)
20   Записывает в Output значение FTG_Texture::GetBlack()
21   Завершает вызов без значения
24 Записывает в Output значение T_Brightness::Create(InContext->Cycle, Output.GetBufferDescriptor(), Input, Brightness, Contrast, InContext->TargetId)
```

<a id="sym-817098"></a>

## UTG_Expression_EdgeDetect::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_EdgeDetect.cpp, строка 8 · function

```
void UTG_Expression_EdgeDetect::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 8–19

```
10 Вызывает Super::Evaluate(InContext)
12 Если (!Input)
14   Записывает в Output значение FTG_Texture::GetBlack()
15   Завершает вызов без значения
18 Записывает в Output значение T_Filter::CreateEdgeDetect(InContext->Cycle, Output.GetBufferDescriptor(), Input, Thickness, InContext->TargetId)
```

<a id="sym-817099"></a>

## UTG_Expression_ErodeDilate::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_ErodeDilate.cpp, строка 12 · function

```
void UTG_Expression_ErodeDilate::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 12–57

```
14 Вызывает Super::Evaluate(InContext)
16 Если (!Input)
18   Записывает в Output значение FTG_Texture::GetBlack()
19   Завершает вызов без значения
22 Если (Size == 0)
24   Записывает в Output значение Input
25   Завершает вызов без значения
28 Объявляет — FSH_ErodeDilate::FPermutationDomain PermutationVector;
29 Вызывает PermutationVector.Set<FVar_ErodeDilate_Type>((int32)Type)
30 Вызывает PermutationVector.Set<FVar_ErodeDilate_Kernel>((int32)Kernel)
31 Объявляет — bool bIsSingleChannel = Input->GetDescriptor().ItemsPerPoint == 1;
32 Вызывает PermutationVector.Set<FVar_ErodeDilate_IsSingleChannel>(bIsSingleChannel)
34 Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_ErodeDilate>(TEXT("T_ErodeDilate"), PermutationVector);
35 Вызывает check(RenderMaterial)
38 Объявляет — TiledBlobPtr CombinedBlob = T_CombineTiledBlob::Create(InContext->Cycle, Input->GetDescriptor(), InContext->TargetId, Input);
39 Объявляет — BufferDescriptor Desc = BufferDescriptor::Combine(Output.Descriptor, Input->GetDescriptor());
41 Объявляет — FTileInfo TileInfo;
42 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
43 Вызывает RenderJob ->AddArg(ARG_TILEINFO(TileInfo, "TileInfo")) ->AddArg(ARG_BLOB(CombinedBlob, "Input")) ->AddArg(ARG_INT(Size, "Size")) ->AddArg(WithUnbounded(ARG_INT((int)Type, "Type"))) ->AddArg(WithUnbounded(ARG_INT((int)Kernel, "Kernel")))
51 Объявляет — const FString Name = FString::Printf(TEXT("T_ErodeDilate"));
53 Объявляет — TiledBlobPtr Result = RenderJob->InitResult(Name, &Desc);
54 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
56 Записывает в Output значение Result
```

<a id="sym-817100"></a>

## FTG_LevelsSettings_VarPropertySerialize

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 10 · function

```
void FTG_LevelsSettings_VarPropertySerialize(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 10–13

```
12 Вызывает FTG_Var::FGeneric_Struct_Serializer< FTG_LevelsSettings>(Info)
```

<a id="sym-817101"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 15 · function

```
FString TG_Var_LogValue(FTG_LevelsSettings & Value)
```

AST · строки 15–19

```
17 Объявляет — FString LogMessage = Value.ToString();
18 Возвращает LogMessage
```

<a id="sym-817102"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 21 · function

```
void TG_Var_SetValueFromString(FTG_LevelsSettings & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817103"></a>

## FTG_LevelsSettings::SetHigh

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 26 · function

```
bool FTG_LevelsSettings::SetHigh(float InValue)
```

AST · строки 26–36

```
28 Объявляет — float NewValue = std::min(1.f, std::max(InValue, Low));
29 Если (NewValue != High)
31   Объявляет — float CurveExponent = EvalMidExponent();
32   Записывает в High значение NewValue
33   Возвращает SetMidFromMidExponent(CurveExponent)
35 Возвращает false
```

<a id="sym-817104"></a>

## FTG_LevelsSettings::SetLow

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 38 · function

```
bool FTG_LevelsSettings::SetLow(float InValue)
```

AST · строки 38–48

```
40 Объявляет — float NewValue = std::max(0.f, std::min(InValue, High));
41 Если (NewValue != Low)
43   Объявляет — float CurveExponent = EvalMidExponent();
44   Записывает в Low значение NewValue
45   Возвращает SetMidFromMidExponent(CurveExponent)
47 Возвращает false
```

<a id="sym-817105"></a>

## FTG_LevelsSettings::SetMid

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 50 · function

```
bool FTG_LevelsSettings::SetMid(float InValue)
```

AST · строки 50–59

```
52 Объявляет — float NewValue = std::max(Low, std::min(InValue, High));
53 Если (NewValue != Mid)
55   Записывает в Mid значение NewValue
56   Возвращает true
58 Возвращает false
```

<a id="sym-817106"></a>

## FTG_LevelsSettings::EvalRange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 61 · function

```
float FTG_LevelsSettings::EvalRange(float Val) const
```

AST · строки 61–64

```
63 Возвращает std::max(0.f, std::min((Val - Low)/(High - Low), 1.f))
```

<a id="sym-817107"></a>

## FTG_LevelsSettings::EvalRangeInv

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 65 · function

```
float FTG_LevelsSettings::EvalRangeInv(float Val) const
```

AST · строки 65–68

```
67 Возвращает Val * (High - Low) + Low
```

<a id="sym-817108"></a>

## FTG_LevelsSettings::EvalMidExponent

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 70 · function

```
float FTG_LevelsSettings::EvalMidExponent() const
```

AST · строки 70–78

```
74 Объявляет — float MidRanged = EvalRange(Mid);
75 Записывает в MidRanged значение std::max(0.001f, std::min(9.999f, MidRanged))
77 Возвращает log(0.5) / log(MidRanged)
```

<a id="sym-817109"></a>

## FTG_LevelsSettings::SetMidFromMidExponent

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 80 · function

```
bool FTG_LevelsSettings::SetMidFromMidExponent(float InExponent)
```

AST · строки 80–92

```
84 Объявляет — float NewValue = EvalRangeInv(pow(0.5, 1.0/InExponent));
86 Если (NewValue != Mid)
88   Записывает в Mid значение NewValue
89   Возвращает true
91 Возвращает false
```

<a id="sym-817110"></a>

## UTG_Expression_Levels::PostLoad

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 95 · function

```
void UTG_Expression_Levels::PostLoad()
```

AST · строки 95–103

```
97 Вызывает Super::PostLoad()
100 Записывает в Levels.Low значение (LowValue)
101 Записывает в Levels.High значение (HighValue)
102 Записывает в Levels.Mid значение (MidValue)
```

<a id="sym-817111"></a>

## UTG_Expression_Levels::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 107 · function

```
void UTG_Expression_Levels::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 107–137

```
111 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, LowValue))
113   Вызывает SetLowValue(LowValue)
116 Иначе
116   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, HighValue))
118     Вызывает SetHighValue(HighValue)
121   Иначе
121     Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, MidValue))
123       Вызывает SetMidValue(MidValue)
126     Иначе
126       Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, OutLowValue))
128         Вызывает SetOutLowValue(OutLowValue)
131       Иначе
131         Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, OutHighValue))
133           Вызывает SetOutHighValue(OutHighValue)
136 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-817112"></a>

## UTG_Expression_Levels::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 139 · function

```
bool UTG_Expression_Levels::CanEditChange(const FProperty * InProperty) const
```

AST · строки 139–169

```
141 Объявляет — bool bEditCondition = Super::CanEditChange(InProperty);
143 Если (!bEditCondition || this->GetClass() != InProperty->GetOwnerClass())
145   Возвращает bEditCondition
148 Объявляет — const FName PropertyName = InProperty->GetFName();
151 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, LowValue))
153   Записывает в bEditCondition значение (!IsAutoLevel())
155 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, MidValue))
157   Записывает в bEditCondition значение (!IsAutoLevel())
159 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, HighValue))
161   Записывает в bEditCondition значение (!IsAutoLevel())
163 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, MidAutoLevels))
165   Записывает в bEditCondition значение (IsAutoLevel())
168 Возвращает bEditCondition
```

<a id="sym-817113"></a>

## UTG_Expression_Levels::SetLowValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 173 · function

```
void UTG_Expression_Levels::SetLowValue(float InValue)
```

AST · строки 173–185

```
175 Если (Levels.SetLow(InValue))
177   Записывает в LowValue значение Levels.Low
178   Записывает в MidValue значение Levels.Mid
179   Вызывает FeedbackPinValue(GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, MidValue), MidValue)
181 Иначе
183   Записывает в LowValue значение Levels.Low
```

<a id="sym-817114"></a>

## UTG_Expression_Levels::SetMidValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 187 · function

```
void UTG_Expression_Levels::SetMidValue(float InValue)
```

AST · строки 187–191

```
189 Вызывает Levels.SetMid(InValue)
190 Записывает в MidValue значение Levels.Mid
```

<a id="sym-817115"></a>

## UTG_Expression_Levels::SetHighValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 193 · function

```
void UTG_Expression_Levels::SetHighValue(float InValue)
```

AST · строки 193–205

```
195 Если (Levels.SetHigh(InValue))
197   Записывает в MidValue значение Levels.Mid
198   Записывает в HighValue значение Levels.High
199   Вызывает FeedbackPinValue(GET_MEMBER_NAME_CHECKED(UTG_Expression_Levels, MidValue), MidValue)
201 Иначе
203   Записывает в HighValue значение Levels.High
```

<a id="sym-817116"></a>

## UTG_Expression_Levels::SetOutLowValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 208 · function

```
void UTG_Expression_Levels::SetOutLowValue(float InValue)
```

AST · строки 208–211

```
210 Записывает в OutLowValue значение FMath::Clamp(InValue, 0, OutHighValue)
```

<a id="sym-817117"></a>

## UTG_Expression_Levels::SetOutHighValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 213 · function

```
void UTG_Expression_Levels::SetOutHighValue(float InValue)
```

AST · строки 213–216

```
215 Записывает в OutHighValue значение FMath::Clamp(OutHighValue, OutLowValue, 1.0f)
```

<a id="sym-817118"></a>

## UTG_Expression_Levels::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 218 · function

```
void UTG_Expression_Levels::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 218–242

```
220 Вызывает Super::Evaluate(InContext)
222 Если (!Input)
224   Записывает в Output значение FTG_Texture::GetBlack()
225   Завершает вызов без значения
228 Записывает в LevelsControl значение MakeShared<FLevels>()
230 Выбор ветви — switch (LevelsExpressionType)
232   Ветка ELevelsExpressionType::LowMidHigh
233     Вызывает LevelsControl->InitFromLowMidHigh(LowValue, MidValue, HighValue, OutLowValue, OutHighValue)
234     Выходит из ближайшего цикла или switch — break;
235   Ветка ELevelsExpressionType::AutoLowHigh
236     Вызывает LevelsControl->InitFromAutoLevels(MidAutoLevels)
237     Выходит из ближайшего цикла или switch — break;
240 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
241 Записывает в Output значение T_Levels::Create(InContext->Cycle, Desc, Input.RasterBlob, LevelsControl, InContext->TargetId)
```

<a id="sym-817119"></a>

## UTG_Expression_HistogramScan::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 247 · function

```
void UTG_Expression_HistogramScan::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 247–274

```
249 Вызывает Super::Evaluate(InContext)
251 Если (!Input)
253   Записывает в Output значение FTG_Texture::GetBlack()
254   Завершает вызов без значения
257 Если (Position < 0.00001f)
259   Записывает в Output значение FTG_Texture::GetBlack()
260   Завершает вызов без значения
262 Иначе
262   Если (Position >= 0.99999f)
264     Записывает в Output значение FTG_Texture::GetWhite()
265     Завершает вызов без значения
268 Записывает в LevelsControl значение MakeShared<FLevels>()
269 Вызывает LevelsControl->InitFromHistogramScan(Position, Contrast)
272 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
273 Записывает в Output значение T_Levels::Create(InContext->Cycle, Desc, Input.RasterBlob, LevelsControl, InContext->TargetId)
```

<a id="sym-817120"></a>

## UTG_Expression_HistogramRange::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Levels.cpp, строка 279 · function

```
void UTG_Expression_HistogramRange::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 279–294

```
281 Вызывает Super::Evaluate(InContext)
283 Если (!Input)
285   Записывает в Output значение FTG_Texture::GetBlack()
286   Завершает вызов без значения
289 Записывает в LevelsControl значение MakeShared<FLevels>()
290 Вызывает LevelsControl->InitFromHistogramRange(Position, Range)
292 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
293 Записывает в Output значение T_Levels::Create(InContext->Cycle, Desc, Input.RasterBlob, LevelsControl, InContext->TargetId)
```

<a id="sym-817121"></a>

## UTG_Expression_Threshold::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Threshold.cpp, строка 11 · function

```
void UTG_Expression_Threshold::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 11–38

```
13 Вызывает Super::Evaluate(InContext)
15 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Threshold>(TEXT("T_Threshold"));
17 Вызывает check(RenderMaterial)
19 Если (!Input)
21   Записывает в Output значение FTG_Texture::GetBlack()
22   Завершает вызов без значения
26 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
28 Вызывает RenderJob ->AddArg(ARG_BLOB(Input, "Input")) ->AddArg(ARG_FLOAT(Threshold, "Threshold"))
33 Объявляет — const FString Name = TEXT("Threshold");
34 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
36 Записывает в Output значение RenderJob->InitResult(Name, &Desc)
37 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
```

<a id="sym-817122"></a>

## UTG_Expression_Warp::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Warp.cpp, строка 7 · function

```
void UTG_Expression_Warp::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 7–37

```
9 Вызывает Super::Evaluate(InContext)
11 Если (!Input)
13   Записывает в Output значение FTG_Texture::GetBlack()
14   Завершает вызов без значения
18 Если (!Mask)
19   Записывает в Mask значение FTG_Texture::GetWhite()
21 Если (Type == EWarp::Directional)
23   Записывает в Output значение T_Filter::CreateDirectionalWarp(InContext->Cycle, Output.GetBufferDescriptor(), Input, Mask, Intensity, (Angle * PI) / 180.0f, InContext->TargetId)
25 Иначе
25   Если (Type == EWarp::Normal)
27     Записывает в Output значение T_Filter::CreateNormalWarp(InContext->Cycle, Output.GetBufferDescriptor(), Input, Mask, Intensity, InContext->TargetId)
29   Иначе
29     Если (Type == EWarp::Sine)
31       Записывает в Output значение T_Filter::CreateSineWarp(InContext->Cycle, Output.GetBufferDescriptor(), Input, Mask, Intensity, PhaseU, PhaseV, InContext->TargetId)
33     Иначе
35       Записывает в Output значение FTG_Texture::GetBlack()
```

<a id="sym-817123"></a>

## UTG_Expression_Warp::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/FIlter/TG_Expression_Warp.cpp, строка 40 · function

```
bool UTG_Expression_Warp::CanEditChange(const FProperty * InProperty) const
```

AST · строки 40–61

```
42 Объявляет — bool bEditCondition = Super::CanEditChange(InProperty);
44 Объявляет — const FName PropertyName = InProperty->GetFName();
46 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Warp, Angle))
48   Записывает в bEditCondition значение Type == EWarp::Directional
50 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Warp, PhaseU))
52   Записывает в bEditCondition значение Type == EWarp::Sine
54 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Warp, PhaseV))
56   Записывает в bEditCondition значение Type == EWarp::Sine
60 Возвращает bEditCondition
```

<a id="sym-817124"></a>

## UTG_Expression_Bool::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Bool.cpp, строка 9 · function

```
void UTG_Expression_Bool::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 9–16

```
11 Вызывает Super::Evaluate(InContext)
15 Записывает в ValueOut значение Bool
```

<a id="sym-817125"></a>

## UTG_Expression_Bool::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Bool.cpp, строка 18 · function

```
void UTG_Expression_Bool::SetTitleName(FName NewName)
```

AST · строки 18–21

```
20 Вызывает GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Bool, Bool))->SetAliasName(NewName)
```

<a id="sym-817126"></a>

## UTG_Expression_Bool::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Bool.cpp, строка 23 · function

```
FName UTG_Expression_Bool::GetTitleName() const
```

AST · строки 23–26

```
25 Возвращает GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Bool, Bool))->GetAliasName()
```

<a id="sym-817127"></a>

## UTG_Expression_Color::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Color.cpp, строка 7 · function

```
void UTG_Expression_Color::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 7–12

```
9 Вызывает Super::Evaluate(InContext)
11 Записывает в ValueOut значение Color
```

<a id="sym-817128"></a>

## UTG_Expression_Color::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Color.cpp, строка 14 · function

```
void UTG_Expression_Color::SetTitleName(FName NewName)
```

AST · строки 14–17

```
16 Вызывает GetParentNode()->GetInputPin("Color")->SetAliasName(NewName)
```

<a id="sym-817129"></a>

## UTG_Expression_Color::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Color.cpp, строка 19 · function

```
FName UTG_Expression_Color::GetTitleName() const
```

AST · строки 19–22

```
21 Возвращает GetParentNode()->GetInputPin("Color")->GetAliasName()
```

<a id="sym-817130"></a>

## UTG_Expression_Graph::NotifyGraphChanged

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 15 · function

```
void UTG_Expression_Graph::NotifyGraphChanged()
```

AST · строки 15–21

```
17 Вызывает UE_LOGF(LogTextureGraph, Log, "Graph Expression Reset Signature.")
20 Вызывает NotifySignatureChanged()
```

<a id="sym-817131"></a>

## UTG_Expression_Graph::BuildSignatureDynamically

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 23 · function

```
FTG_SignaturePtr UTG_Expression_Graph::BuildSignatureDynamically() const
```

AST · строки 23–45

```
26 Объявляет — FTG_Signature::FInit SignatureInit = GetSignatureInitArgsFromClass();
29 Если (GetGraph())
32   Объявляет — FTG_Arguments GraphArgs;
33   Вызывает GetGraph()->AppendParamsSignature(GraphArgs, InParamIds, OutParamIds)
35   Перебор — for (auto& Arg : GraphArgs)
37     Если (Arg.IsInput() || Arg.IsSetting())
39       Вызывает Arg.SetPersistentSelfVar()
41     Вызывает SignatureInit.Arguments.Add(Arg)
44 Возвращает MakeShared<FTG_Signature>(SignatureInit)
```

<a id="sym-817132"></a>

## UTG_Expression_Graph::SetupAndEvaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 47 · function

```
void UTG_Expression_Graph::SetupAndEvaluate(FTG_EvaluationContext * InContext)
```

AST · строки 47–55

```
50 Если (InContext->bDoLog)
52   Вызывает LogEvaluation(InContext)
54 Вызывает Evaluate(InContext)
```

<a id="sym-817133"></a>

## UTG_Expression_TextureGraph::UTG_Expression_TextureGraph

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 57 · function

```
UTG_Expression_TextureGraph::UTG_Expression_TextureGraph()
```

AST · строки 57–63

```
59 Ветка препроцессора — #if WITH_EDITOR
61   Записывает в PreSaveHandle значение FCoreUObjectDelegates::OnObjectPreSave.AddUObject(this, &UTG_Expression_TextureGraph::OnTextureGraphPreSave)
```

<a id="sym-817134"></a>

## UTG_Expression_TextureGraph::~UTG_Expression_TextureGraph

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 65 · function

```
UTG_Expression_TextureGraph::~UTG_Expression_TextureGraph()
```

AST · строки 65–70

```
67 Ветка препроцессора — #if WITH_EDITOR
68   Вызывает FCoreUObjectDelegates::OnObjectPreSave.Remove(PreSaveHandle)
```

<a id="sym-817135"></a>

## UTG_Expression_Graph::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 72 · function

```
void UTG_Expression_Graph::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 72–92

```
74 Объявляет — auto Graph = GetGraph();
76 Если (Graph)
78   Операция — InContext->GraphDepth++
79   Если (Graph->Validate(InContext->Cycle))
81     Вызывает Graph->Evaluate(InContext)
83   Иначе
85     Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::SUBGRAPH_INTERNAL_ERROR);
86     Объявляет — const FString ErrorMsg = FString::Format(TEXT("Internal error in {0} node."), {GetTitleName().ToString()} );
87     Вызывает TextureGraphEngine::GetErrorReporter(InContext->Cycle->GetMix())->ReportError(ErrorType, ErrorMsg, GetParentNode())
90   Операция — InContext->GraphDepth--
```

<a id="sym-817136"></a>

## UTG_Expression_TextureGraph::PreEditChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 100 · function

```
void UTG_Expression_TextureGraph::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 100–131

```
103 Если (PropertyAboutToChange->GetName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_TextureGraph, TextureGraph))
105   Объявляет — bool bShouldMarkAsDirty;
106   Если (GIsTransacting)
109     Записывает в bShouldMarkAsDirty значение false
111   Иначе
111     Если (PropertyAboutToChange && PropertyAboutToChange->HasAnyPropertyFlags(CPF_SkipSerialization))
114       Записывает в bShouldMarkAsDirty значение false
116     Иначе
118       Записывает в PreEditTextureGraph значение TextureGraph
121       Записывает в bShouldMarkAsDirty значение false
124   Вызывает Modify(bShouldMarkAsDirty)
127 Иначе
129   Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-817137"></a>

## UTG_Expression_TextureGraph::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 134 · function

```
void UTG_Expression_TextureGraph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 134–158

```
137 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_TextureGraph, TextureGraph))
142   Объявляет — bool IsValidTextureGraph = CheckDependencies(TextureGraph);
143   Объявляет — UTextureGraph* PreEditTextureGraphPtr = PreEditTextureGraph.Get();
144   Вызывает PreEditTextureGraph.Reset()
145   Если (!IsValidTextureGraph)
149     Записывает в TextureGraph значение PreEditTextureGraphPtr
151   Иначе
153     Вызывает SetTextureGraphInternal(TextureGraph)
157 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-817138"></a>

## UTG_Expression_TextureGraph::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 160 · function

```
void UTG_Expression_TextureGraph::PostEditUndo()
```

AST · строки 160–168

```
164 Вызывает DynSignature.Reset()
165 Вызывает GetSignature()
167 Вызывает Super::PostEditUndo()
```

<a id="sym-817139"></a>

## UTG_Expression_TextureGraph::OnTextureGraphPreSave

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 171 · function

```
void UTG_Expression_TextureGraph::OnTextureGraphPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST с фрагментами · строки 171–226

```
174 Объявляет — UTextureGraph* GraphBeingSaved = Cast<UTextureGraph>(Object);
175 Объявляет — UTextureGraph* ParentGraph = GetTypedOuter<UTextureGraph>();
179 Если (GraphBeingSaved && TextureGraph && ParentGraph && GraphBeingSaved != ParentGraph )
184   Объявляет — bool bSameGraphs = GraphBeingSaved->GetOuter() == TextureGraph->GetOuter();
185   Если (bSameGraphs || ParentGraph->IsDependentOn(GraphBeingSaved))
188     Если (!bSameGraphs && ParentGraph->HasCyclicDependency())
190       Если (TextureGraphEngine::GetErrorReporter(ParentGraph) != nullptr)
192         Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::RECURSIVE_CALL);
194         Вызывает TextureGraphEngine::GetErrorReporter(ParentGraph)->ReportError(ErrorType, FString::Printf(TEXT("Can not use graph as a cyclic dependency is detected")))
196       Вызывает Modify()
198       Записывает в TextureGraph значение nullptr
199       Записывает в RuntimeGraph значение nullptr
200       Ветка препроцессора — #if WITH_EDITOR
202         Объявляет — const auto SourcePin = GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_TextureGraph, TextureGraph));
204         Вызывает check(SourcePin)
206         Если (SourcePin)
208           Объявляет — FProperty* Property = SourcePin->GetExpressionProperty();
209           Вызывает NotifyExpressionChanged(FPropertyChangedEvent(Property))
213     Иначе
216       Записывает в RuntimeGraph значение DuplicateObject(TextureGraph->Graph(), this)
217       Ветка препроцессора — #ifdef UE_BUILD_DEBUG
218         Записывает в RuntimeGraph->IsRuntime значение 2
223     Вызывает NotifyGraphChanged()
```

<a id="sym-817140"></a>

## UTG_Expression_TextureGraph::Initialize

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 227 · function

```
void UTG_Expression_TextureGraph::Initialize()
```

AST · строки 227–237

```
229 Если (TextureGraph && !RuntimeGraph)
231   Записывает в RuntimeGraph значение DuplicateObject(TextureGraph->Graph(), this)
232   Ветка препроцессора — #ifdef UE_BUILD_DEBUG
233     Записывает в RuntimeGraph->IsRuntime значение 2
```

<a id="sym-817141"></a>

## UTG_Expression_TextureGraph::CheckDependencies

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 240 · function

```
bool UTG_Expression_TextureGraph::CheckDependencies(const UTextureGraph * InTextureGraph) const
```

AST · строки 240–269

```
242 Если (InTextureGraph == nullptr)
243   Возвращает true
246 Объявляет — UTextureGraph* ParentGraph = CastChecked<UTextureGraph>(GetOutermostObject());
247 Объявляет — const UPackage* Package = this->GetPackage();
248 Объявляет — const UPackage* SecondPackage = InTextureGraph->GetPackage();
249 Объявляет — const bool bIsTransientPackage = Package->HasAnyFlags(RF_Transient) || Package == GetTransientPackage();
251 Если (ParentGraph == InTextureGraph || (Package == SecondPackage && !bIsTransientPackage))
254   Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::UNSUPPORTED_TYPE);
256   Вызывает TextureGraphEngine::GetErrorReporter(ParentGraph)->ReportError(ErrorType, FString::Printf(TEXT("Can not assign graph to itself")))
257   Возвращает false
260 Если (InTextureGraph->IsDependentOn(ParentGraph))
262   Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::RECURSIVE_CALL);
264   Вызывает TextureGraphEngine::GetErrorReporter(ParentGraph)->ReportError(ErrorType, FString::Printf(TEXT("Can not use graph as a cyclic dependency is detected")))
265   Возвращает false
268 Возвращает true
```

<a id="sym-817142"></a>

## UTG_Expression_TextureGraph::SetTextureGraphInternal

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 271 · function

```
void UTG_Expression_TextureGraph::SetTextureGraphInternal(UTextureGraph * InTextureGraph)
```

AST · строки 271–300

```
275 Объявляет — bool IsValidTextureGraph = CheckDependencies(InTextureGraph);
277 Если (!IsValidTextureGraph)
279   Завершает вызов без значения
282 Вызывает Modify()
283 Если (!InTextureGraph)
285   Записывает в TextureGraph значение nullptr
286   Записывает в RuntimeGraph значение nullptr
288 Иначе
291   Записывает в TextureGraph значение InTextureGraph
292   Записывает в RuntimeGraph значение DuplicateObject(TextureGraph->Graph(), this)
293   Ветка препроцессора — #ifdef UE_BUILD_DEBUG
294     Записывает в RuntimeGraph->IsRuntime значение 2
299 Вызывает NotifyGraphChanged()
```

<a id="sym-817143"></a>

## UTG_Expression_TextureGraph::SetTextureGraph

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 302 · function

```
void UTG_Expression_TextureGraph::SetTextureGraph(UTextureGraph * InTextureGraph)
```

AST · строки 302–315

```
309 Если (InTextureGraph == TextureGraph)
311   Завершает вызов без значения
314 Вызывает SetTextureGraphInternal(InTextureGraph)
```

<a id="sym-817144"></a>

## UTG_Expression_TextureGraph::GetGraph

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 317 · function

```
UTG_Graph * UTG_Expression_TextureGraph::GetGraph() const
```

AST · строки 317–320

```
319 Возвращает RuntimeGraph
```

<a id="sym-817145"></a>

## UTG_Expression_TextureGraph::CopyVarGeneric

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 322 · function

```
void UTG_Expression_TextureGraph::CopyVarGeneric(const FTG_Argument & Arg,FTG_Var * InVar,bool CopyVarToArg)
```

AST · строки 322–342

```
325 Если (GetGraph())
327   Объявляет — auto InnerParamId = GetGraph()->FindParamPinId(Arg.GetName());
328   Если (InnerParamId.IsValid())
330     Объявляет — auto InnerVar = GetGraph()->GetVar(InnerParamId);
332     Если (CopyVarToArg)
334       Вызывает InVar->CopyTo(InnerVar)
336     Иначе
338       Вызывает InVar->CopyFrom(InnerVar)
```

<a id="sym-817146"></a>

## UTG_Expression_TextureGraph::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 345 · function

```
void UTG_Expression_TextureGraph::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 345–353

```
347 Если (TextureGraph)
349   Вызывает InContext->Cycle->PushMix(TextureGraph)
350   Вызывает Super::Evaluate(InContext)
351   Вызывает InContext->Cycle->PopMix()
```

<a id="sym-817147"></a>

## UTG_Expression_TextureGraph::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 355 · function

```
bool UTG_Expression_TextureGraph::Validate(MixUpdateCyclePtr Cycle)
```

AST · строки 355–371

```
358 Объявляет — UTextureGraph* ParentGraph = Cast<UTextureGraph>(GetOutermostObject());
360 Если ((TextureGraph && Cycle->ContainsMix(TextureGraph)) || (ParentGraph && ParentGraph->HasCyclicDependency()))
363   Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::RECURSIVE_CALL);
365   Объявляет — const FString ErrorMsg = FString::Format(TEXT("Recursive Texture Graph call found in '{0}' asset."), {TextureGraph->GetName()} );
366   Вызывает TextureGraphEngine::GetErrorReporter(Cycle->GetMix())->ReportError(ErrorType, ErrorMsg, GetParentNode())
367   Возвращает false
370 Возвращает true
```

<a id="sym-817148"></a>

## UTG_Expression_TextureGraph::CanHandleAsset

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 373 · function

```
bool UTG_Expression_TextureGraph::CanHandleAsset(UObject * Asset)
```

AST · строки 373–378

```
375 Объявляет — const UTextureGraph* TSTextureGraph = Cast<UTextureGraph>(Asset);
377 Возвращает TSTextureGraph != nullptr && this->GetPackage() != Asset->GetPackage()
```

<a id="sym-817149"></a>

## UTG_Expression_TextureGraph::SetAsset

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Graph.cpp, строка 380 · function

```
void UTG_Expression_TextureGraph::SetAsset(UObject * Asset)
```

AST · строки 380–386

```
382 Если (UTextureGraph* TSAsset = Cast<UTextureGraph>(Asset); TSAsset != nullptr)
384   Вызывает SetTextureGraphInternal(TSAsset)
```

<a id="sym-817150"></a>

## UTG_Expression_InputParam::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_InputParam.cpp, строка 9 · function

```
void UTG_Expression_InputParam::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 9–19

```
12 Если (PropertyChangedEvent.GetPropertyName() == FName(TEXT("IsConstant")))
14   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "InputParam  Expression Parameter/Constant PostEditChangeProperty.")
15   Вызывает NotifySignatureChanged()
18 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-817151"></a>

## UTG_Expression_InputParam::BuildInputParameterSignature

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_InputParam.cpp, строка 22 · function

```
FTG_SignaturePtr UTG_Expression_InputParam::BuildInputParameterSignature() const
```

AST · строки 22–26

```
24 Объявляет — FTG_Signature::FInit SignatureInit = GetSignatureInitArgsFromClass();
25 Возвращает MakeShared<FTG_Signature>(SignatureInit)
```

<a id="sym-817152"></a>

## UTG_Expression_InputParam::BuildInputConstantSignature

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_InputParam.cpp, строка 28 · function

```
FTG_SignaturePtr UTG_Expression_InputParam::BuildInputConstantSignature() const
```

AST · строки 28–40

```
30 Объявляет — FTG_Signature::FInit SignatureInit = GetSignatureInitArgsFromClass();
31 Перебор — for (auto& Arg : SignatureInit.Arguments)
33   Если (Arg.IsInput() && Arg.IsParam())
35     Записывает в Arg.ArgumentType значение Arg.ArgumentType.Unparamed()
36     Вызывает Arg.ArgumentType.SetNotConnectable()
39 Возвращает MakeShared<FTG_Signature>(SignatureInit)
```

<a id="sym-817153"></a>

## UTG_Expression_InputParam::SetbIsConstant

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_InputParam.cpp, строка 42 · function

```
void UTG_Expression_InputParam::SetbIsConstant(bool InIsConstant)
```

AST · строки 42–50

```
44 Если (bIsConstant != InIsConstant)
46   Вызывает Modify()
47   Записывает в bIsConstant значение InIsConstant
48   Вызывает NotifySignatureChanged()
```

<a id="sym-817154"></a>

## UTG_Expression_InputParam::ToggleIsConstant

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_InputParam.cpp, строка 52 · function

```
void UTG_Expression_InputParam::ToggleIsConstant()
```

AST · строки 52–63

```
54 Вызывает Modify()
55 Если (bIsConstant)
57   Записывает в bIsConstant значение false
59 Иначе
60   Записывает в bIsConstant значение true
62 Вызывает NotifySignatureChanged()
```

<a id="sym-817155"></a>

## UTG_Expression_Material::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 10 · function

```
void UTG_Expression_Material::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 10–28

```
13 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_Material, InputMaterial) || PropertyChangedEvent.GetPropertyName() == TEXT("AssetPath"))
16   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "Material Expression PostEditChangeProperty.")
17   Вызывает SetMaterialInternal(InputMaterial.GetMaterial())
18   Вызывает FeedbackPinValue(GET_MEMBER_NAME_CHECKED(UTG_Expression_Material, RenderedAttribute), RenderedAttribute)
21 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_Material, RenderedAttribute))
23   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "Material Expression PostEditChangeProperty.")
24   Вызывает SetRenderedAttribute(RenderedAttribute)
27 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-817156"></a>

## UTG_Expression_Material::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 30 · function

```
void UTG_Expression_Material::PostEditUndo()
```

AST · строки 30–39

```
34 Вызывает DynSignature.Reset()
35 Вызывает GetSignature()
36 Вызывает FeedbackPinValue(GET_MEMBER_NAME_CHECKED(UTG_Expression_Material, RenderedAttribute), RenderedAttribute)
38 Вызывает Super::PostEditUndo()
```

<a id="sym-817157"></a>

## UTG_Expression_Material::OnReferencedObjectPreSave

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 41 · function

```
void UTG_Expression_Material::OnReferencedObjectPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST · строки 41–57

```
44 Объявляет — UTG_Node* ParentNode = GetParentNode();
45 Если (ParentNode == nullptr || !ParentNode->GetId().IsValid())
46   Завершает вызов без значения
49 Объявляет — UMaterialInterface* MaterialBeingSaved = Cast<UMaterialInterface>(Object);
50 Объявляет — UMaterialInterface* ReferencedMaterial = InputMaterial.GetMaterial();
53 Если (MaterialBeingSaved && ReferencedMaterial && (MaterialBeingSaved == ReferencedMaterial))
55   Вызывает SetMaterialInternal(MaterialBeingSaved)
```

<a id="sym-817158"></a>

## UTG_Expression_Material::UTG_Expression_Material

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 61 · function

```
UTG_Expression_Material::UTG_Expression_Material()
```

AST · строки 61–67

```
63 Ветка препроцессора — #if WITH_EDITOR
65   Записывает в PreSaveHandle значение FCoreUObjectDelegates::OnObjectPreSave.AddUObject(this, &UTG_Expression_Material::OnReferencedObjectPreSave)
```

<a id="sym-817159"></a>

## UTG_Expression_Material::~UTG_Expression_Material

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 68 · function

```
UTG_Expression_Material::~UTG_Expression_Material()
```

AST · строки 68–73

```
70 Ветка препроцессора — #if WITH_EDITOR
71   Вызывает FCoreUObjectDelegates::OnObjectPreSave.Remove(PreSaveHandle)
```

<a id="sym-817160"></a>

## UTG_Expression_Material::PostLoad

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 75 · function

```
void UTG_Expression_Material::PostLoad()
```

AST с фрагментами · строки 75–91

```
77 Вызывает Super::PostLoad()
81 Ветка препроцессора — #if WITH_EDITORONLY_DATA
82   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
89   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-817161"></a>

## UTG_Expression_Material::Initialize

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 93 · function

```
void UTG_Expression_Material::Initialize()
```

AST · строки 93–105

```
96 Если (InputMaterial.IsValid() && InputMaterial.GetMaterial() != nullptr)
98   Записывает в MaterialCopy значение DuplicateObject(InputMaterial.GetMaterial(), this)
99   Вызывает MaterialCopy->ClearFlags(RF_Standalone | RF_Public)
100   Вызывает MaterialCopy->SetFlags(RF_Transient)
103 Вызывает Super::Initialize()
104 Вызывает SetRenderedAttribute(RenderedAttribute)
```

<a id="sym-817162"></a>

## UTG_Expression_Material::SetMaterialInternal

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 107 · function

```
void UTG_Expression_Material::SetMaterialInternal(UMaterialInterface * InMaterial)
```

AST · строки 107–123

```
109 Если (!InMaterial)
111   Записывает в MaterialCopy значение nullptr
113 Иначе
113   Если (InMaterial->IsA<UMaterial>() || InMaterial->IsA<UMaterialInstance>())
115     Записывает в MaterialCopy значение DuplicateObject(InMaterial, this)
116     Вызывает MaterialCopy->ClearFlags(RF_Standalone | RF_Public)
117     Вызывает MaterialCopy->SetFlags(RF_Transient)
120 Вызывает Super::SetMaterialInternal(MaterialCopy)
122 Вызывает SetRenderedAttribute(RenderedAttribute)
```

<a id="sym-817163"></a>

## UTG_Expression_Material::SetInputMaterial

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 125 · function

```
void UTG_Expression_Material::SetInputMaterial(const FTG_Material & InParamMaterial)
```

AST · строки 125–141

```
132 Если (InputMaterial == InParamMaterial)
135   Если ((!InputMaterial.IsValid()) || (InputMaterial.IsValid() && MaterialCopy && MaterialPermutations.IsValid()))
136     Завершает вызов без значения
139 Записывает в InputMaterial значение InParamMaterial
140 Вызывает SetMaterialInternal(InputMaterial.GetMaterial())
```

<a id="sym-817164"></a>

## UTG_Expression_Material::SetRenderedAttribute

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 143 · function

```
void UTG_Expression_Material::SetRenderedAttribute(FName InRenderedAttribute)
```

AST · строки 143–162

```
145 Если (GetAvailableMaterialAttributeNames().Num())
147   Объявляет — int32 RenderAttributeIndex = GetAvailableMaterialAttributeNames().Find(InRenderedAttribute);
148   Если (RenderAttributeIndex == INDEX_NONE)
150     Записывает в RenderedAttribute значение GetAvailableMaterialAttributeNames()[0]
152   Иначе
154     Записывает в RenderedAttribute значение InRenderedAttribute
157 Иначе
159   Записывает в RenderedAttribute значение TEXT("None")
```

<a id="sym-817165"></a>

## UTG_Expression_Material::CanHandleAsset

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 164 · function

```
bool UTG_Expression_Material::CanHandleAsset(UObject * Asset)
```

AST · строки 164–169

```
166 Объявляет — const UMaterialInterface* Mat = Cast<UMaterialInterface>(Asset);
168 Возвращает Mat !=nullptr
```

<a id="sym-817166"></a>

## UTG_Expression_Material::SetAsset

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 171 · function

```
void UTG_Expression_Material::SetAsset(UObject * Asset)
```

AST с фрагментами · строки 171–187

```
173 Если (UMaterialInterface* MaterialAsset = Cast<UMaterialInterface>(Asset); MaterialAsset != nullptr)
175   Вызывает InputMaterial.SetMaterial(MaterialAsset)
176   Ветка препроцессора — #if WITH_EDITOR
178     Объявляет — const auto SourcePin = GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Material, InputMaterial));
179     Вызывает check(SourcePin)
180     Если (SourcePin)
182       Объявляет — FProperty* Property = SourcePin->GetExpressionProperty();
183       Вызывает PropertyChangeTriggered(Property, EPropertyChangeType::ValueSet)
```

<a id="sym-817167"></a>

## UTG_Expression_Material::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 189 · function

```
void UTG_Expression_Material::SetTitleName(FName NewName)
```

AST · строки 189–199

```
191 Если (UTG_Node* ParentNode = GetParentNode())
193   Если (UTG_Pin* InputMaterialPin = ParentNode->GetInputPin("InputMaterial"))
195     Вызывает InputMaterialPin->SetAliasName(NewName)
196     Записывает в TitleName значение InputMaterialPin->GetAliasName()
```

<a id="sym-817168"></a>

## UTG_Expression_Material::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 201 · function

```
FName UTG_Expression_Material::GetTitleName() const
```

AST · строки 201–204

```
203 Возвращает TitleName
```

<a id="sym-817169"></a>

## UTG_Expression_Material::GetRenderAttributeOptions

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 206 · function

```
TArray<FName> UTG_Expression_Material::GetRenderAttributeOptions() const
```

Возвращает результат GetAvailableMaterialAttributeNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает GetAvailableMaterialAttributeNames()
```

<a id="sym-817170"></a>

## UTG_Expression_Material::GetRenderedAttributeId

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Material.cpp, строка 211 · function

```
EDrawMaterialAttributeTarget UTG_Expression_Material::GetRenderedAttributeId()
```

AST · строки 211–229

```
213 Если (GetAvailableMaterialAttributeNames().Num())
215   Объявляет — int32 RenderAttributeIndex = GetAvailableMaterialAttributeNames().Find(RenderedAttribute);
216   Если (RenderAttributeIndex == INDEX_NONE)
218     Возвращает GetAvailableMaterialAttributeIds()[0]
220   Иначе
222     Возвращает GetAvailableMaterialAttributeIds()[RenderAttributeIndex]
225 Иначе
227   Возвращает EDrawMaterialAttributeTarget::Emissive
```

<a id="sym-817171"></a>

## UTG_Expression_MaterialFunction::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 39 · function

```
void UTG_Expression_MaterialFunction::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 39–49

```
42 Если (PropertyChangedEvent.GetPropertyName() == FName(TEXT("MaterialFunction")) && !(PropertyChangedEvent.ChangeType == EPropertyChangeType::Unspecified))
44   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "Material Function Expression PostEditChangeProperty.")
45   Вызывает SetMaterialFunctionInternal(MaterialFunction)
48 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-817172"></a>

## UTG_Expression_MaterialFunction::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 51 · function

```
void UTG_Expression_MaterialFunction::PostEditUndo()
```

AST · строки 51–59

```
55 Вызывает DynSignature.Reset()
56 Вызывает GetSignature()
58 Вызывает Super::PostEditUndo()
```

<a id="sym-817173"></a>

## UTG_Expression_MaterialFunction::Initialize

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 62 · function

```
void UTG_Expression_MaterialFunction::Initialize()
```

AST · строки 62–70

```
64 Если (MaterialFunction && !ReferenceMaterial)
66   Записывает в ReferenceMaterial значение CreateMaterialReference()
69 Вызывает Super::Initialize()
```

<a id="sym-817174"></a>

## UTG_Expression_MaterialFunction::SetMaterialFunctionInternal

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 72 · function

```
void UTG_Expression_MaterialFunction::SetMaterialFunctionInternal(UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 72–92

```
74 Если (!InMaterialFunction)
76   Записывает в MaterialFunction значение nullptr
77   Записывает в ReferenceMaterial значение nullptr
79 Иначе
79   Если (InMaterialFunction->IsA<UMaterialFunction>())
82     Записывает в MaterialFunction значение InMaterialFunction
83     Записывает в ReferenceMaterial значение CreateMaterialReference()
85   Иначе
87     Записывает в MaterialFunction значение InMaterialFunction
88     Записывает в ReferenceMaterial значение nullptr
91 Вызывает SetMaterialInternal(ReferenceMaterial)
```

<a id="sym-817175"></a>

## UTG_Expression_MaterialFunction::SetMaterialFunction

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 94 · function

```
void UTG_Expression_MaterialFunction::SetMaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

AST · строки 94–109

```
101 Если (InMaterialFunction == MaterialFunction)
104   Если ((!MaterialFunction) || (MaterialFunction && MaterialPermutations.IsValid()))
105     Завершает вызов без значения
108 Вызывает SetMaterialFunctionInternal(InMaterialFunction)
```

<a id="sym-817176"></a>

## UTG_Expression_MaterialFunction::CanHandleAsset

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 111 · function

```
bool UTG_Expression_MaterialFunction::CanHandleAsset(UObject * Asset)
```

AST · строки 111–116

```
113 Объявляет — const UMaterialInterface* Mat = Cast<UMaterialInterface>(Asset);
115 Возвращает Mat !=nullptr
```

<a id="sym-817177"></a>

## UTG_Expression_MaterialFunction::SetAsset

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 118 · function

```
void UTG_Expression_MaterialFunction::SetAsset(UObject * Asset)
```

AST с фрагментами · строки 118–137

```
120 Объявляет — UMaterialFunctionInterface* MaterialFunctionAsset = Cast<UMaterialFunctionInterface>(Asset);
121 Если (MaterialFunctionAsset != nullptr)
123   Вызывает SetMaterialFunction(MaterialFunctionAsset)
124   Ветка препроцессора — #if WITH_EDITOR
126     Объявляет — const auto SourcePin = GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_MaterialFunction, MaterialFunction));
128     Вызывает check(SourcePin)
130     Если (SourcePin)
132       Объявляет — auto Property = SourcePin->GetExpressionProperty();
133       Вызывает PropertyChangeTriggered(Property, EPropertyChangeType::ValueSet)
```

<a id="sym-817178"></a>

## UTG_Expression_MaterialFunction::CanRenameTitle

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 141 · function

```
bool UTG_Expression_MaterialFunction::CanRenameTitle() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–150

```
149 Возвращает false
```

<a id="sym-817179"></a>

## CreateMaterialExpression

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 153 · function

```
MaterialExpressionType * CreateMaterialExpression(UMaterialInterface * InMaterial,FName ParamName=FName ())
```

AST · строки 153–191

```
156 Ветка препроцессора — #if WITH_EDITOR
157   Объявляет — MaterialExpressionType* Expression = NewObject<MaterialExpressionType>(InMaterial);
159   Если (!ParamName.IsNone())
161     Вызывает Expression->SetParameterName(ParamName)
164   Объявляет — UMaterial* AsMaterial = Cast<UMaterial>(InMaterial);
165   Если (AsMaterial)
167     Вызывает AsMaterial->GetExpressionCollection().AddExpression(Expression)
168     Записывает в Expression->Material значение AsMaterial
172   Вызывает Expression->UpdateMaterialExpressionGuid(true, true)
175   Вызывает Expression->UpdateParameterGuid(true, true)
176   Если (Expression->HasAParameterName())
178     Вызывает Expression->ValidateParameterName(false)
180   Если (AsMaterial)
182     Вызывает AsMaterial->AddExpressionParameter(Expression, AsMaterial->EditorParameters)
185   Вызывает Expression->MarkPackageDirty()
187   Возвращает Expression
188   Ветка препроцессора — #else
189     Возвращает nullptr
```

<a id="sym-817180"></a>

## SaveRuntimeMaterialAsAsset

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 193 · function

```
void SaveRuntimeMaterialAsAsset(UMaterial * InMaterial,const FString & FileName=TEXT ("SaveRuntimeMat"),const FString & PackagePath=TEXT ("/Game/Temp/"))
```

AST · строки 193–235

```
195 Объявляет — FString PackageName = PackagePath + FileName;
198 Объявляет — UPackage* Package = CreatePackage(*PackageName);
201 Вызывает Package->FullyLoad()
202 Вызывает Package->AddToRoot()
204 Объявляет — UObject* ObjectToSave = DuplicateObject(InMaterial, Package);
207 Вызывает ObjectToSave->SetFlags(RF_Standalone | RF_Public)
212 Объявляет — FSavePackageArgs SaveArgs;
216 Записывает в SaveArgs.TopLevelFlags значение RF_Public | RF_Standalone
217 Записывает в SaveArgs.SaveFlags значение SAVE_NoError
218 Записывает в SaveArgs.bForceByteSwapping значение true
219 Записывает в SaveArgs.bWarnOfLongFilename значение true
223 Объявляет — FString PackageFileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
225 Объявляет — const bool bSucceeded = UPackage::SavePackage(Package, ObjectToSave, *PackageFileName, SaveArgs);
227 Если (!bSucceeded)
229   Вызывает UE_LOGF(LogTemp, Error, "Package '%ls' wasn't saved!", *PackageFileName)
231 Иначе
233   Вызывает UE_LOGF(LogTemp, Warning, "Package '%ls' was successfully saved", *PackageFileName)
```

<a id="sym-817181"></a>

## UTG_Expression_MaterialFunction::CreateMaterialReference

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_MaterialFunction.cpp, строка 237 · function

```
UMaterialInterface * UTG_Expression_MaterialFunction::CreateMaterialReference()
```

AST · строки 237–454

```
239 Ветка препроцессора — #if WITH_EDITOR
241   Объявляет — UMaterial* RefMaterial = NewObject<UMaterial>((UObject*)GetTransientPackage());
242   Записывает в RefMaterial->MaterialDomain значение EMaterialDomain::MD_Surface
243   Записывает в RefMaterial->bAllowFrontLayerTranslucency значение false
245   Объявляет — UMaterialEditorOnlyData* EditorOnly = RefMaterial->GetEditorOnlyData();
246   Объявляет — FExpressionInput* OutputDestination = &EditorOnly->EmissiveColor;
250   Ветка препроцессора — #if (0)
252     Объявляет — UMaterialExpressionMultiply* Mul = CreateMaterialExpression<UMaterialExpressionMultiply>(RefMaterial);
253     Вызывает OutputDestination->Connect(0, Mul)
254     Записывает в OutputDestination значение &Mul->A
257     Объявляет — UMaterialExpressionVectorParameter* ExpParam = CreateMaterialExpression<UMaterialExpressionVectorParameter>(RefMaterial, TEXT("Debug"));
258     Записывает в ExpParam->DefaultValue значение FLinearColor(0, 0, 1, 1)
259     Вызывает Mul->B.Connect(0, ExpParam)
264   Объявляет — UMaterialExpressionMaterialFunctionCall* ExpMFC = CreateMaterialExpression<UMaterialExpressionMaterialFunctionCall>(RefMaterial);
265   Вызывает ExpMFC->SetMaterialFunction(MaterialFunction)
266   Вызывает ExpMFC->UpdateFromFunctionResource()
267   Вызывает RefMaterial->AddExpressionParameter(ExpMFC, RefMaterial->EditorParameters)
270   Объявляет — TArray<struct FFunctionExpressionInput> FunctionInputs;
271   Объявляет — TArray<struct FFunctionExpressionOutput> FunctionOutputs;
272   Вызывает MaterialFunction->GetInputsAndOutputs(FunctionInputs, FunctionOutputs)
273   Вызывает UE_LOGF(LogTextureGraph, Log, "Function <%ls>\n", *MaterialFunction->GetName())
276   Цикл — for (int i = 0; i < FunctionInputs.Num(); ++i)
278     Объявляет — bool SupportedInput = true;
279     Объявляет — TObjectPtr<UMaterialExpressionFunctionInput> ExpInput = FunctionInputs[i].ExpressionInput;
280     Если (ExpInput)
282       Объявляет — auto Name = ExpInput->InputName;
283       Объявляет — auto InputName = FName(Name.ToString() + TEXT("_param"));
284       Объявляет — auto InputType = ExpInput->GetInputValueType(0);
285       Объявляет — FString TypeName;
286       Выбор ветви — switch (InputType)
288         Ветка MCT_Float
289           Записывает в TypeName значение TEXT("MCT_Float")
291           Объявляет — UMaterialExpressionScalarParameter* ExpParam = CreateMaterialExpression<UMaterialExpressionScalarParameter>(RefMaterial, InputName);
292           Записывает в ExpParam->DefaultValue значение ExpInput->PreviewValue.X
293           Вызывает ExpMFC->GetInput(i)->Connect(0, ExpParam)
295           Выходит из ближайшего цикла или switch — break;
296         Ветка MCT_Float2
297           Записывает в TypeName значение TEXT("MCT_Float2")
299           Если ((Name != TEXT("Coordinates")) && (Name != TEXT("UVs")))
301             Объявляет — UMaterialExpressionVectorParameter* ExpParam = CreateMaterialExpression<UMaterialExpressionVectorParameter>(RefMaterial, InputName);
302             Записывает в ExpParam->DefaultValue значение ExpInput->PreviewValue
303             Вызывает ExpMFC->GetInput(i)->Connect(0, ExpParam)
306           Выходит из ближайшего цикла или switch — break;
307         Ветка MCT_Float3
308           Записывает в TypeName значение TEXT("MCT_Float3")
310           Объявляет — UMaterialExpressionVectorParameter* ExpParam = CreateMaterialExpression<UMaterialExpressionVectorParameter>(RefMaterial, InputName);
311           Записывает в ExpParam->DefaultValue значение ExpInput->PreviewValue
312           Вызывает ExpMFC->GetInput(i)->Connect(0, ExpParam)
314           Выходит из ближайшего цикла или switch — break;
315         Ветка MCT_Float4
316           Записывает в TypeName значение TEXT("MCT_Float4")
318           Объявляет — UMaterialExpressionVectorParameter* ExpParam = CreateMaterialExpression<UMaterialExpressionVectorParameter>(RefMaterial, InputName);
319           Записывает в ExpParam->DefaultValue значение ExpInput->PreviewValue
320           Вызывает ExpMFC->GetInput(i)->Connect(0, ExpParam)
322           Выходит из ближайшего цикла или switch — break;
323         Ветка MCT_Texture2D
324           Записывает в TypeName значение TEXT("MCT_Texture2D")
326           Объявляет — UMaterialExpressionTextureObjectParameter* ExpParam = CreateMaterialExpression<UMaterialExpressionTextureObjectParameter>(RefMaterial, InputName);
327           Вызывает ExpMFC->GetInput(i)->Connect(0, ExpParam)
329           Выходит из ближайшего цикла или switch — break;
330         Ветка MCT_TextureCube
331           Записывает в TypeName значение TEXT("MCT_TextureCube")
332           Записывает в SupportedInput значение false
333           Выходит из ближайшего цикла или switch — break;
334         Ветка MCT_Texture2DArray
335           Записывает в TypeName значение TEXT("MCT_Texture2DArray")
336           Записывает в SupportedInput значение false
337           Выходит из ближайшего цикла или switch — break;
338         Ветка MCT_TextureExternal
339           Записывает в TypeName значение TEXT("MCT_TextureExternal")
340           Записывает в SupportedInput значение false
341           Выходит из ближайшего цикла или switch — break;
342         Ветка MCT_VolumeTexture
343           Записывает в TypeName значение TEXT("MCT_VolumeTexture")
344           Записывает в SupportedInput значение false
345           Выходит из ближайшего цикла или switch — break;
346         Ветка MCT_StaticBool
347           Записывает в TypeName значение TEXT("MCT_StaticBool")
348           Записывает в SupportedInput значение false
349           Выходит из ближайшего цикла или switch — break;
350         Ветка MCT_Bool
351           Записывает в TypeName значение TEXT("MCT_Bool")
352           Записывает в SupportedInput значение false
353           Выходит из ближайшего цикла или switch — break;
354         Ветка MCT_MaterialAttributes
355           Записывает в TypeName значение TEXT("MCT_MaterialAttributes")
356           Записывает в SupportedInput значение false
357           Выходит из ближайшего цикла или switch — break;
358         Ветка MCT_Substrate
359           Записывает в TypeName значение TEXT("MCT_Substrate")
360           Записывает в SupportedInput значение false
361           Выходит из ближайшего цикла или switch — break;
362         Ветка default
363           Записывает в TypeName значение TEXT("MCT_Unknown")
364           Записывает в SupportedInput значение false
367       Если (SupportedInput)
369         Вызывает UE_LOGF(LogTextureGraph, Log, "    Input <%ls> type <%ls>", *InputName.ToString(), *TypeName)
371       Иначе
373         Вызывает UE_LOGF(LogTextureGraph, Log, "    Input <%ls> type <%ls> #### NOT SUPPORTED ####\n", *InputName.ToString(), *TypeName)
379   Цикл — for (int i = 0; i < FunctionOutputs.Num(); ++i)
381     Объявляет — TObjectPtr<UMaterialExpressionFunctionOutput> ExpOutput = FunctionOutputs[i].ExpressionOutput;
382     Если (ExpOutput)
384       Объявляет — auto Name = ExpOutput->OutputName;
385       Объявляет — uint32 Type = ExpOutput->GetOutputValueType(0);
387       Объявляет — FString TypeName;
388       Выбор ветви — switch (Type)
390         Ветка MCT_Float
391           Записывает в TypeName значение TEXT("MCT_Float")
392           Вызывает OutputDestination->Connect(0, ExpMFC)
393           Выходит из ближайшего цикла или switch — break;
394         Ветка MCT_Float2
395           Записывает в TypeName значение TEXT("MCT_Float2")
396           Вызывает OutputDestination->Connect(0, ExpMFC)
397           Выходит из ближайшего цикла или switch — break;
398         Ветка MCT_Float3
399           Записывает в TypeName значение TEXT("MCT_Float3")
400           Вызывает OutputDestination->Connect(0, ExpMFC)
401           Выходит из ближайшего цикла или switch — break;
402         Ветка MCT_Float4
403           Записывает в TypeName значение TEXT("MCT_Float4")
404           Вызывает OutputDestination->Connect(0, ExpMFC)
405           Выходит из ближайшего цикла или switch — break;
406         Ветка MCT_Texture2D
407           Записывает в TypeName значение TEXT("MCT_Texture2D")
408           Выходит из ближайшего цикла или switch — break;
409         Ветка MCT_TextureCube
410           Записывает в TypeName значение TEXT("MCT_TextureCube")
411           Выходит из ближайшего цикла или switch — break;
412         Ветка MCT_Texture2DArray
413           Записывает в TypeName значение TEXT("MCT_Texture2DArray")
414           Выходит из ближайшего цикла или switch — break;
415         Ветка MCT_TextureExternal
416           Записывает в TypeName значение TEXT("MCT_TextureExternal")
417           Выходит из ближайшего цикла или switch — break;
418         Ветка MCT_VolumeTexture
419           Записывает в TypeName значение TEXT("MCT_VolumeTexture")
420           Выходит из ближайшего цикла или switch — break;
421         Ветка MCT_StaticBool
422           Записывает в TypeName значение TEXT("MCT_StaticBool")
423           Выходит из ближайшего цикла или switch — break;
424         Ветка MCT_Bool
425           Записывает в TypeName значение TEXT("MCT_Bool")
426           Выходит из ближайшего цикла или switch — break;
427         Ветка MCT_MaterialAttributes
428           Записывает в TypeName значение TEXT("MCT_MaterialAttributes")
429           Выходит из ближайшего цикла или switch — break;
430         Ветка MCT_Substrate
431           Записывает в TypeName значение TEXT("MCT_Substrate")
432           Выходит из ближайшего цикла или switch — break;
433         Ветка default
434           Записывает в TypeName значение TEXT("MCT_Unknown")
437       Вызывает UE_LOGF(LogTextureGraph, Log, "    Output <%ls> type <%ls>\n", *Name.ToString(), *TypeName)
441   Вызывает ExpMFC->UpdateFromFunctionResource()
444   Вызывает RefMaterial->PreEditChange(NULL)
445   Вызывает RefMaterial->PostEditChange()
450   Возвращает RefMaterial
451   Ветка препроцессора — #else
452     Возвращает nullptr
```

<a id="sym-817182"></a>

## UTG_Expression_OutputSettings::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_OutputSettings.cpp, строка 11 · function

```
void UTG_Expression_OutputSettings::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 11–64

```
13 Вызывает Super::Evaluate(InContext)
15 Объявляет — auto SettingsPin = GetParentNode()->GetPin("Settings");
16 Объявляет — auto InputPin = GetParentNode()->GetPin("Input");
18 Если (InputPin->IsConnected() && SettingsPin)
20   Если (Settings.BaseName.ToString() == "None" || PreviousInput.BaseName == Settings.BaseName)
22     Записывает в Settings.BaseName значение Input.BaseName
24   Если (Settings.FolderPath.ToString() == "None" || PreviousInput.FolderPath == Settings.FolderPath)
26     Записывает в Settings.FolderPath значение Input.FolderPath
28   Если (Settings.Height == EResolution::Auto || PreviousInput.Height == Settings.Height)
30     Записывает в Settings.Height значение Input.Height
32   Если (Settings.Width == EResolution::Auto || PreviousInput.Width == Settings.Width)
34     Записывает в Settings.Width значение Input.Width
36   Если (Settings.TextureFormat < Input.TextureFormat || PreviousInput.TextureFormat == Settings.TextureFormat)
38     Записывает в Settings.TextureFormat значение Input.TextureFormat
40   Если (Settings.LODGroup < Input.LODGroup || PreviousInput.LODGroup == Settings.LODGroup)
42     Записывает в Settings.LODGroup значение Input.LODGroup
44   Если (Settings.Compression < Input.Compression || PreviousInput.Compression == Settings.Compression)
46     Записывает в Settings.Compression значение Input.Compression
48   Если (Settings.bSRGB < Input.bSRGB || PreviousInput.bSRGB == Settings.bSRGB)
50     Записывает в Settings.bSRGB значение Input.bSRGB
52   Если (Settings.TexturePresetType < Input.TexturePresetType || PreviousInput.TexturePresetType == Settings.TexturePresetType)
54     Записывает в Settings.TexturePresetType значение Input.TexturePresetType
57   Записывает в SettingsPin->EditSelfVar()->EditAs<FTG_OutputSettings>() значение Settings
59   Записывает в Output значение Settings
61 Иначе
61   Записывает в Output значение Settings
63 Записывает в PreviousInput значение Input
```

<a id="sym-817183"></a>

## UTG_Expression_OutputSettings::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_OutputSettings.cpp, строка 66 · function

```
bool UTG_Expression_OutputSettings::Validate(MixUpdateCyclePtr Cycle)
```

AST · строки 66–80

```
68 Объявляет — FString Errors;
70 Объявляет — const UTG_Pin* OutputSettingsPin = GetParentNode()->GetPin("Settings");
72 Если (!OutputSettingsPin->IsConnected() && !Settings.Validate(Errors))
74   Объявляет — UMixInterface* ParentMix = Cast<UMixInterface>(GetOutermostObject());
75   Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::NODE_WARNING);
76   Вызывает TextureGraphEngine::GetErrorReporter(ParentMix)->ReportWarning(ErrorType, Errors, GetParentNode())
79 Возвращает Super::Validate(Cycle)
```

<a id="sym-817184"></a>

## UTG_Expression_OutputSettings::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_OutputSettings.cpp, строка 81 · function

```
void UTG_Expression_OutputSettings::SetTitleName(FName NewName)
```

AST · строки 81–84

```
83 Вызывает GetParentNode()->GetPin("Settings")->SetAliasName(NewName)
```

<a id="sym-817185"></a>

## UTG_Expression_OutputSettings::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_OutputSettings.cpp, строка 86 · function

```
FName UTG_Expression_OutputSettings::GetTitleName() const
```

AST · строки 86–89

```
88 Возвращает GetParentNode()->GetPin("Settings")->GetAliasName()
```

<a id="sym-817186"></a>

## UTG_Expression_Scalar::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Scalar.cpp, строка 8 · function

```
void UTG_Expression_Scalar::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 8–15

```
10 Вызывает Super::Evaluate(InContext)
14 Записывает в ValueOut значение Scalar
```

<a id="sym-817187"></a>

## UTG_Expression_Scalar::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Scalar.cpp, строка 17 · function

```
void UTG_Expression_Scalar::SetTitleName(FName NewName)
```

AST · строки 17–20

```
19 Вызывает GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Scalar, Scalar))->SetAliasName(NewName)
```

<a id="sym-817188"></a>

## UTG_Expression_Scalar::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Scalar.cpp, строка 22 · function

```
FName UTG_Expression_Scalar::GetTitleName() const
```

AST · строки 22–25

```
24 Возвращает GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Scalar, Scalar))->GetAliasName()
```

<a id="sym-817189"></a>

## UTG_Expression_String::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_String.cpp, строка 8 · function

```
void UTG_Expression_String::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 8–15

```
10 Вызывает Super::Evaluate(InContext)
14 Записывает в ValueOut значение String
```

<a id="sym-817190"></a>

## UTG_Expression_String::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_String.cpp, строка 17 · function

```
void UTG_Expression_String::SetTitleName(FName NewName)
```

AST · строки 17–20

```
19 Вызывает GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_String, String))->SetAliasName(NewName)
```

<a id="sym-817191"></a>

## UTG_Expression_String::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_String.cpp, строка 22 · function

```
FName UTG_Expression_String::GetTitleName() const
```

AST · строки 22–25

```
24 Возвращает GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_String, String))->GetAliasName()
```

<a id="sym-817192"></a>

## UTG_Expression_Texture::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 11 · function

```
void UTG_Expression_Texture::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 11–41

```
13 Вызывает Super::Evaluate(InContext)
15 Если (Texture && Texture.RasterBlob)
17   Записывает в Output значение Texture
19 Иначе
19   Если (Source)
21     Объявляет — const FString Path = Source->GetPathName();
23     Если (!Output || OutputPath != Path)
25       Объявляет — UStaticImageResource* StaticImageResource = UStaticImageResource::CreateNew<UStaticImageResource>();
26       Вызывает StaticImageResource->SetAssetUUID(Path)
31       Объявляет — auto DesiredDesc = Output.GetBufferDescriptor();
32       Записывает в DesiredDesc.bIsSRGB значение Source->SRGB
33       Записывает в Output значение StaticImageResource->GetBlob(InContext->Cycle, &DesiredDesc, 0)
34       Записывает в OutputPath значение Path
37   Иначе
39     Записывает в Output значение FTG_Texture::GetBlack()
```

<a id="sym-817193"></a>

## UTG_Expression_Texture::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 43 · function

```
bool UTG_Expression_Texture::Validate(MixUpdateCyclePtr Cycle)
```

AST · строки 43–60

```
45 Объявляет — UMixInterface* ParentMix = Cast<UMixInterface>(GetOutermostObject());
48 Если (Source && !CanHandleAsset(Source))
50   Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::UNSUPPORTED_TYPE);
52   Объявляет — UClass* Type = Source->GetClass();
53   Объявляет — FString TypeName = Source->VirtualTextureStreaming ? "Virtual Texture" : Type->GetName();
55   Вызывает TextureGraphEngine::GetErrorReporter(ParentMix)->ReportError(ErrorType, FString::Printf(TEXT("%s not supported at the moment"), *TypeName), GetParentNode())
56   Возвращает false
59 Возвращает true
```

<a id="sym-817194"></a>

## UTG_Expression_Texture::SetSource

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 63 · function

```
void UTG_Expression_Texture::SetSource(UTexture * InSource)
```

AST · строки 63–72

```
65 Объявляет — bool bHasChanged = Source != InSource;
66 Записывает в Source значение InSource
68 Если (bHasChanged)
70   Вызывает SetSourceInternal()
```

<a id="sym-817195"></a>

## UTG_Expression_Texture::SetSourceInternal

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 74 · function

```
void UTG_Expression_Texture::SetSourceInternal()
```

AST с фрагментами · строки 74–106

```
76 Объявляет — FString PrevTexturePath = Texture.TexturePath;
77 Если (Source)
79   Записывает в Texture.TexturePath значение Source->GetPathName()
81 Иначе
83   Записывает в Texture.TexturePath значение ""
86 Объявляет — const auto SourcePin = GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Source));
87 Вызывает check(SourcePin)
88 Если (SourcePin)
90   Объявляет — FProperty* Property = SourcePin->GetExpressionProperty();
91   Вызывает NotifyExpressionChanged(FPropertyChangedEvent(Property))
95 Если (PrevTexturePath != Texture.TexturePath)
98   Объявляет — const auto TexturePin = GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Texture));
99   Вызывает check(TexturePin)
100   Если (TexturePin)
102     Объявляет — FProperty* Property = TexturePin->GetExpressionProperty();
103     Вызывает NotifyExpressionChanged(FPropertyChangedEvent(Property))
```

<a id="sym-817196"></a>

## UTG_Expression_Texture::SetTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 108 · function

```
void UTG_Expression_Texture::SetTexture(const FTG_Texture & InTexture)
```

AST · строки 108–117

```
110 Объявляет — bool bHasChanged = Texture != InTexture;
111 Записывает в Texture значение InTexture
113 Если (bHasChanged)
115   Вызывает SetTextureInternal()
```

<a id="sym-817197"></a>

## UTG_Expression_Texture::SetTextureInternal

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 119 · function

```
void UTG_Expression_Texture::SetTextureInternal()
```

AST · строки 119–127

```
121 Объявляет — bool bTextureHasPath = !Texture.TexturePath.IsEmpty();
122 Если (bTextureHasPath)
124   Объявляет — FSoftObjectPath ObjectPath(Texture.TexturePath);
125   Вызывает SetSource(Cast<UTexture>(ObjectPath.TryLoad()))
```

<a id="sym-817198"></a>

## UTG_Expression_Texture::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 129 · function

```
void UTG_Expression_Texture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 129–142

```
132 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Source))
134   Вызывает SetSourceInternal()
136 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Texture))
138   Вызывает SetTextureInternal()
141 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-817199"></a>

## UTG_Expression_Texture::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 145 · function

```
void UTG_Expression_Texture::SetTitleName(FName NewName)
```

AST · строки 145–148

```
147 Вызывает GetParentNode()->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Texture))->SetAliasName(NewName)
```

<a id="sym-817200"></a>

## UTG_Expression_Texture::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 150 · function

```
FName UTG_Expression_Texture::GetTitleName() const
```

AST · строки 150–153

```
152 Возвращает GetParentNode()->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Texture))->GetAliasName()
```

<a id="sym-817201"></a>

## UTG_Expression_Texture::SetAsset

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 155 · function

```
void UTG_Expression_Texture::SetAsset(UObject * Asset)
```

AST · строки 155–176

```
157 Если (CanHandleAsset(Asset))
159   Вызывает Modify()
161   Записывает в Source значение Cast<UTexture>(Asset)
163   Ветка препроцессора — #if WITH_EDITOR
165     Объявляет — const auto SourcePin = GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Texture, Source));
167     Вызывает check(SourcePin)
169     Если (SourcePin)
171       Объявляет — auto Property = SourcePin->GetExpressionProperty();
172       Вызывает PropertyChangeTriggered(Property, EPropertyChangeType::ValueSet)
```

<a id="sym-817202"></a>

## UTG_Expression_Texture::CanHandleAsset

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Texture.cpp, строка 178 · function

```
bool UTG_Expression_Texture::CanHandleAsset(UObject * Asset)
```

AST · строки 178–181

```
180 Возвращает TextureHelper::CanSupportTexture(Cast<UTexture>(Asset))
```

<a id="sym-817203"></a>

## UTG_Expression_TextureDescriptor::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_TextureDescriptor.cpp, строка 7 · function

```
void UTG_Expression_TextureDescriptor::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 7–42

```
9 Вызывает Super::Evaluate(InContext)
11 Объявляет — FTextureGraphErrorReporter* ErrorReporter = TextureGraphEngine::GetErrorReporter(InContext->Cycle->GetMix());
12 Объявляет — static const int32 MinResolution = 8;
13 Объявляет — static const int32 MaxResolution = (int32)EResolution::Resolution8192;
14 Объявляет — static const int32 Auto = (int32)EResolution::Auto;
16 Если (Width < MinResolution || Width > MaxResolution)
18   Если (ErrorReporter)
20     Вызывает ErrorReporter->ReportWarning((int32)ETextureGraphErrorType::NODE_WARNING, FString::Printf(TEXT("Invalid width specified: %d (Range: %d - %d). Using Auto instead."), Width, MinResolution, MaxResolution))
23   Записывает в Width значение Auto
26 Если (Height < MinResolution || Height > MaxResolution)
28   Если (ErrorReporter)
30     Вызывает ErrorReporter->ReportWarning((int32)ETextureGraphErrorType::NODE_WARNING, FString::Printf(TEXT("Invalid height specified: %d (Range: %d - %d). Using Auto instead."), Height, MinResolution, MaxResolution))
33   Записывает в Height значение Auto
38 Записывает в Output.Width значение (EResolution)Width
39 Записывает в Output.Height значение (EResolution)Height
40 Записывает в Output.bIsSRGB значение bIsSRGB
41 Записывает в Output.TextureFormat значение Format
```

<a id="sym-817204"></a>

## UTG_Expression_TexturePath::BuildInputConstantSignature

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_TexturePath.cpp, строка 14 · function

```
FTG_SignaturePtr UTG_Expression_TexturePath::BuildInputConstantSignature() const
```

AST · строки 14–25

```
16 Объявляет — FTG_Signature::FInit SignatureInit = GetSignatureInitArgsFromClass();
17 Перебор — for (auto& Arg : SignatureInit.Arguments)
19   Если (Arg.IsInput() && Arg.IsParam())
21     Записывает в Arg.ArgumentType значение Arg.ArgumentType.Unparamed()
24 Возвращает MakeShared<FTG_Signature>(SignatureInit)
```

<a id="sym-817205"></a>

## UTG_Expression_TexturePath::ValidateInputPath

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_TexturePath.cpp, строка 27 · function

```
bool UTG_Expression_TexturePath::ValidateInputPath(FString & ValidatedPath) const
```

AST · строки 27–60

```
30 Если (Path.IsEmpty())
32   Возвращает true
36 Объявляет — FString LocalPath = Path.TrimQuotes();
37 Объявляет — FPackagePath PackagePath;
38 Объявляет — FString PathExt = FPaths::GetExtension(Path);
41 Если (FPackagePath::TryFromMountedName(LocalPath, PackagePath))
43   Записывает в LocalPath значение PackagePath.GetLocalFullPath()
44   Объявляет — FString LocalPathExt = FPaths::GetExtension(LocalPath);
46   Если (LocalPathExt != PathExt)
48     Записывает в LocalPath значение FPaths::ChangeExtension(LocalPath, PathExt)
50   Записывает в ValidatedPath значение FPaths::ConvertRelativePathToFull(LocalPath)
51   Возвращает true
53 Иначе
53   Если (FPaths::FileExists(LocalPath) || FPaths::DirectoryExists(LocalPath) || FPaths::DirectoryExists(Path))
55     Записывает в ValidatedPath значение FPaths::ConvertRelativePathToFull(LocalPath)
56     Возвращает true
59 Возвращает false
```

<a id="sym-817206"></a>

## UTG_Expression_TexturePath::LoadStaticImage

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_TexturePath.cpp, строка 62 · function

```
TiledBlobPtr UTG_Expression_TexturePath::LoadStaticImage(FTG_EvaluationContext * InContext,const FString & LocalPath,BufferDescriptor * DesiredDesc)
```

AST · строки 62–69

```
64 Объявляет — UStaticImageResource* StaticImageResource = UStaticImageResource::CreateNew<UStaticImageResource>();
65 Вызывает StaticImageResource->SetAssetUUID(LocalPath)
66 Вызывает StaticImageResource->SetIsFileSystem(true)
68 Возвращает StaticImageResource->GetBlob(InContext->Cycle, DesiredDesc, 0)
```

<a id="sym-817207"></a>

## UTG_Expression_TexturePath::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_TexturePath.cpp, строка 71 · function

```
void UTG_Expression_TexturePath::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 71–150

```
73 Вызывает Super::Evaluate(InContext)
75 Объявляет — FString LocalPath;
76 Объявляет — bool bValidation = ValidateInputPath(LocalPath);
80 Объявляет — bool bOutputIsValid = (Output.Num() > 0) && Output.Get(0).GetTexture().RasterBlob && Output.Get(0).GetTexture().RasterBlob->IsValid();
84 Объявляет — bool bPathChanged = (LocalPath != OutputPath);
85 Объявляет — bool bNeedsReload = bPathChanged || !bOutputIsValid;
87 Если (bNeedsReload)
89   Если (!Path.IsEmpty() && bValidation)
91     Вызывает FPaths::MakePlatformFilename(LocalPath)
92     Если (FPaths::FileExists(LocalPath))
94       Вызывает Output.SetNum(1)
95       Объявляет — FTG_Texture Item = LoadStaticImage(InContext, LocalPath, nullptr);
96       Вызывает Output.Set(0, Item)
97       Записывает в OutputPath значение LocalPath
99     Иначе
99       Если (FPaths::DirectoryExists(LocalPath))
101         Объявляет — FFileManagerGeneric FileManager;
102         Объявляет — TArray<FString> Files;
103         Вызывает FileManager.FindFiles(Files, *LocalPath)
105         Если (!Files.IsEmpty())
107           Вызывает Output.SetNum(Files.Num())
110           Цикл — for (int32 Index = 0; Index < Files.Num(); Index++)
112             Объявляет — const FString& File = Files[Index];
113             Объявляет — FString Filename = FPaths::Combine(LocalPath, File);
114             Объявляет — FTG_Texture Item = LoadStaticImage(InContext, Filename, nullptr);
115             Вызывает Output.Set(Index, Item)
118         Иначе
121           Вызывает Output.SetNum(1)
122           Вызывает Output.Set(0, FTG_Texture::GetBlack())
125       Иначе
128         Вызывает Output.SetNum(1)
129         Вызывает Output.Set(0, FTG_Texture::GetBlack())
132   Иначе
135     Вызывает Output.SetNum(1)
136     Вызывает Output.Set(0, FTG_Texture::GetBlack())
140   Записывает в OutputPath значение LocalPath
144 Объявляет — UTG_Pin* PathPin = GetParentNode()->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_TexturePath, Path));
146 Если (PathPin->IsConnected() && !bValidation)
148   Вызывает ReportError(InContext->Cycle)
```

<a id="sym-817208"></a>

## UTG_Expression_TexturePath::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_TexturePath.cpp, строка 152 · function

```
bool UTG_Expression_TexturePath::Validate(MixUpdateCyclePtr Cycle)
```

AST · строки 152–164

```
154 Объявляет — FString LocalPath;
155 Объявляет — UTG_Pin* PathPin = GetParentNode()->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_TexturePath, Path));
157 Если (!PathPin->IsConnected() && !ValidateInputPath(LocalPath))
159   Вызывает ReportError(Cycle)
160   Возвращает true
163 Возвращает true
```

<a id="sym-817209"></a>

## UTG_Expression_TexturePath::ReportError

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_TexturePath.cpp, строка 166 · function

```
void UTG_Expression_TexturePath::ReportError(MixUpdateCyclePtr Cycle)
```

AST · строки 166–170

```
168 Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::NODE_WARNING);
169 Вызывает TextureGraphEngine::GetErrorReporter(Cycle->GetMix())->ReportWarning(ErrorType, FString::Printf(TEXT("Input Path <%s> is not a valid local path"), *Path), GetParentNode())
```

<a id="sym-817210"></a>

## UTG_Expression_TexturePath::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_TexturePath.cpp, строка 172 · function

```
void UTG_Expression_TexturePath::SetTitleName(FName NewName)
```

AST · строки 172–175

```
174 Вызывает GetParentNode()->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_TexturePath, Path))->SetAliasName(NewName)
```

<a id="sym-817211"></a>

## UTG_Expression_TexturePath::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_TexturePath.cpp, строка 177 · function

```
FName UTG_Expression_TexturePath::GetTitleName() const
```

AST · строки 177–180

```
179 Возвращает GetParentNode()->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_TexturePath, Path))->GetAliasName()
```

<a id="sym-817212"></a>

## UTG_Expression_Vector::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Vector.cpp, строка 7 · function

```
void UTG_Expression_Vector::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 7–14

```
9 Вызывает Super::Evaluate(InContext)
13 Записывает в ValueOut значение Vector
```

<a id="sym-817213"></a>

## UTG_Expression_Vector::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Vector.cpp, строка 16 · function

```
void UTG_Expression_Vector::SetTitleName(FName NewName)
```

AST · строки 16–19

```
18 Вызывает GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Vector, Vector))->SetAliasName(NewName)
```

<a id="sym-817214"></a>

## UTG_Expression_Vector::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Input/TG_Expression_Vector.cpp, строка 21 · function

```
FName UTG_Expression_Vector::GetTitleName() const
```

AST · строки 21–24

```
23 Возвращает GetParentNode()->GetInputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Vector, Vector))->GetAliasName()
```

<a id="sym-817215"></a>

## UTG_Expression_Blend::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Blend.cpp, строка 8 · function

```
void UTG_Expression_Blend::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 8–40

```
10 Вызывает Super::Evaluate(InContext)
12 Если (!Mask)
15   Если (TextureGraphEngine::IsTestMode())
17     Записывает в Mask значение FTG_Texture::GetWhite()
19   Иначе
21     Записывает в Mask значение FTG_Texture::GetWhiteMask()
25 Если (!Background || !Foreground)
27   Записывает в Output значение FTG_Texture::GetBlack()
28   Завершает вызов без значения
31 Объявляет — T_Blend::FBlendSettings BlendSettings;
32 Записывает в BlendSettings.ForegroundTexture значение Foreground
33 Записывает в BlendSettings.BackgroundTexture значение Background
34 Записывает в BlendSettings.Mask значение Mask
35 Записывает в BlendSettings.Opacity значение Opacity
36 Записывает в BlendSettings.bIgnoreAlpha значение bIgnoreAlpha
37 Записывает в BlendSettings.bClamp значение bClamp
39 Записывает в Output значение T_Blend::Create(InContext->Cycle, Output.GetBufferDescriptor(), InContext->TargetId, BlendMode, &BlendSettings)
```

<a id="sym-817216"></a>

## UTG_Expression_Clamp::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Clamp.cpp, строка 10 · function

```
float UTG_Expression_Clamp::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 10–14

```
12 Вызывает check(ValuePtr && Count == 3)
13 Возвращает std::clamp<float>(ValuePtr[0], ValuePtr[1], ValuePtr[2])
```

<a id="sym-817217"></a>

## UTG_Expression_Clamp::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Clamp.cpp, строка 16 · function

```
FTG_Texture UTG_Expression_Clamp::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 16–23

```
18 Если (!Input.IsTexture() || !Input.GetTexture())
19   Возвращает FTG_Texture::GetBlack()
21 Возвращает T_Clamp::CreateClamp(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), Input.GetTexture(InContext), MinValue.GetTexture(InContext, FTG_Texture::GetBlack()), MaxValue.GetTexture(InContext, FTG_Texture::GetWhite()), InContext->TargetId)
```

<a id="sym-817218"></a>

## SmoothStep

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Clamp.cpp, строка 25 · function

```
float SmoothStep(float Min,float Max,float X)
```

AST · строки 25–31

```
28 Записывает в X значение std::clamp((X - Min) / (Max - Min), 0.0f, 1.0f)
30 Возвращает X * X * (3 - 2 * X)
```

<a id="sym-817219"></a>

## UTG_Expression_SmoothStep::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Clamp.cpp, строка 33 · function

```
float UTG_Expression_SmoothStep::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 33–37

```
35 Вызывает check(ValuePtr && Count == 3)
36 Возвращает SmoothStep(ValuePtr[1], ValuePtr[2], ValuePtr[0])
```

<a id="sym-817220"></a>

## UTG_Expression_SmoothStep::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Clamp.cpp, строка 39 · function

```
FTG_Texture UTG_Expression_SmoothStep::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 39–46

```
41 Если (!Input.IsTexture() || !Input.GetTexture())
42   Возвращает FTG_Texture::GetBlack()
44 Возвращает T_Clamp::CreateSmoothStep(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), Input.GetTexture(InContext), Min.GetTexture(InContext, FTG_Texture::GetBlack()), Max.GetTexture(InContext, FTG_Texture::GetWhite()), InContext->TargetId)
```

<a id="sym-817221"></a>

## UTG_Expression_Min::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Clamp.cpp, строка 49 · function

```
float UTG_Expression_Min::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 49–53

```
51 Вызывает check(ValuePtr && Count == 2)
52 Возвращает std::min(ValuePtr[0], ValuePtr[1])
```

<a id="sym-817222"></a>

## UTG_Expression_Min::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Clamp.cpp, строка 55 · function

```
FTG_Texture UTG_Expression_Min::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 55–58

```
57 Возвращает T_Clamp::CreateMin(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), Input1.GetTexture(InContext), Input2.GetTexture(InContext), InContext->TargetId)
```

<a id="sym-817223"></a>

## UTG_Expression_Max::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Clamp.cpp, строка 61 · function

```
float UTG_Expression_Max::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 61–65

```
63 Вызывает check(ValuePtr && Count == 2)
64 Возвращает std::max(ValuePtr[0], ValuePtr[1])
```

<a id="sym-817224"></a>

## UTG_Expression_Max::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Clamp.cpp, строка 67 · function

```
FTG_Texture UTG_Expression_Max::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 67–70

```
69 Возвращает T_Clamp::CreateMax(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), Input1.GetTexture(InContext), Input2.GetTexture(InContext), InContext->TargetId)
```

<a id="sym-817225"></a>

## CmpGT

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_IfThenElse.cpp, строка 10 · function

```
bool CmpGT(float LHS,float RHS)
```

Результат определяет оператор > для левого операнда LHS и правого операнда RHS.

AST · строки 10–10

```
10 Возвращает LHS > RHS
```

<a id="sym-817226"></a>

## CmpGTE

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_IfThenElse.cpp, строка 11 · function

```
bool CmpGTE(float LHS,float RHS)
```

Результат определяет оператор >= для левого операнда LHS и правого операнда RHS.

AST · строки 11–11

```
11 Возвращает LHS >= RHS
```

<a id="sym-817227"></a>

## CmpLT

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_IfThenElse.cpp, строка 12 · function

```
bool CmpLT(float LHS,float RHS)
```

Результат определяет оператор < для левого операнда LHS и правого операнда RHS.

AST · строки 12–12

```
12 Возвращает LHS < RHS
```

<a id="sym-817228"></a>

## CmpLTE

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_IfThenElse.cpp, строка 13 · function

```
bool CmpLTE(float LHS,float RHS)
```

Результат определяет оператор <= для левого операнда LHS и правого операнда RHS.

AST · строки 13–13

```
13 Возвращает LHS <= RHS
```

<a id="sym-817229"></a>

## CmpEQ

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_IfThenElse.cpp, строка 14 · function

```
bool CmpEQ(float LHS,float RHS)
```

AST · строки 14–14

```
14 Возвращает std::abs(LHS - RHS) <= std::numeric_limits<float>::epsilon()
```

<a id="sym-817230"></a>

## CmpNEQ

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_IfThenElse.cpp, строка 15 · function

```
bool CmpNEQ(float LHS,float RHS)
```

AST · строки 15–15

```
15 Возвращает std::abs(LHS - RHS) > std::numeric_limits<float>::epsilon()
```

<a id="sym-817231"></a>

## UTG_Expression_IfThenElse::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_IfThenElse.cpp, строка 19 · function

```
float UTG_Expression_IfThenElse::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

AST · строки 19–24

```
21 Вызывает check(Value && Count == 4)
22 Вызывает check(Operator >= EIfThenElseOperator:: GT && Operator <= EIfThenElseOperator::NEQ)
23 Возвращает CmpFunctions[(int32)Operator](Value[0], Value[1]) ? Value[2] : Value[3]
```

<a id="sym-817232"></a>

## UTG_Expression_IfThenElse::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_IfThenElse.cpp, строка 26 · function

```
FVector4f UTG_Expression_IfThenElse::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const Value,size_t Count)
```

AST · строки 26–54

```
28 Вызывает check(Value && Count == 4)
29 Вызывает check(Operator >= EIfThenElseOperator:: GT && Operator <= EIfThenElseOperator::NEQ)
31 Объявляет — auto Func = CmpFunctions[(int32)Operator];
33 Если (ComparisonType == EIfThenElseType::IndividualComponent)
36   Возвращает Super::EvaluateVector_WithValue(InContext, Value, Count)
38 Иначе
38   Если (ComparisonType == EIfThenElseType::AllComponents)
40     Объявляет — const float* LHSPtr = reinterpret_cast<const float*>(Value + 0);
41     Объявляет — const float* RHSPtr = reinterpret_cast<const float*>(Value + 1);
42     Объявляет — bool DidPass = true;
44     Цикл — for (int32 I = 0; I < 4 && DidPass; I++)
45       Обновляет DidPass операцией &= с Func(LHSPtr[I], RHSPtr[I])
47     Возвращает DidPass ? Value[2] : Value[3]
50 Объявляет — float LHSGray = 0.299 * Value[0].X + 0.587 * Value[0].Y + 0.114 * Value[0].Z;
51 Объявляет — float RHSGray = 0.299 * Value[1].X + 0.587 * Value[1].Y + 0.114 * Value[1].Z;
53 Возвращает Func(LHSGray, RHSGray) ? Value[2] : Value[3]
```

<a id="sym-817233"></a>

## UTG_Expression_IfThenElse::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_IfThenElse.cpp, строка 56 · function

```
FTG_Texture UTG_Expression_IfThenElse::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 56–60

```
58 Возвращает T_Maths_TwoInputs::CreateIfThenElse(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), InContext->TargetId, LHS.GetTexture(InContext), RHS.GetTexture(InContext), Then.GetTexture(InContext), Else.GetTexture(InContext), Operator, ComparisonType)
```

<a id="sym-817234"></a>

## UTG_Expression_Invert::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Invert.cpp, строка 10 · function

```
void UTG_Expression_Invert::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 10–24

```
12 Вызывает Super::Evaluate(InContext)
14 Если (!Input)
16   Записывает в Output значение FTG_Texture::GetBlack()
17   Завершает вызов без значения
20 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_Invert>(TEXT("T_Invert"));
21 Вызывает check(RenderMaterial)
23 Записывает в Output значение T_Invert::Create(InContext->Cycle, Output.GetBufferDescriptor(), Input, MaxValue, InContext->TargetId, IncludeAlpha, Clamp)
```

<a id="sym-817235"></a>

## UTG_Expression_Trigonometry::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 14 · function

```
float UTG_Expression_Trigonometry::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 14–21

```
16 Вызывает check(ValuePtr && Count == 1)
17 Вызывает check(Function >= ETrigFunction::Sin && Function <= ETrigFunction::ATan)
19 Объявляет — auto CurrentFunction = TrigFunctions[(int32)Function];
20 Возвращает CurrentFunction(ValuePtr[0])
```

<a id="sym-817236"></a>

## UTG_Expression_Trigonometry::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 23 · function

```
FTG_Texture UTG_Expression_Trigonometry::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 23–27

```
25 Возвращает T_Maths_OneInput::CreateTrigonometry(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), InContext->TargetId, Angle.GetTexture(InContext).RasterBlob, Function)
```

<a id="sym-817237"></a>

## TG_Square

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 43 · function

```
float TG_Square(float Value)
```

AST · строки 43–43

```
43 Возвращает Value * Value
```

<a id="sym-817238"></a>

## TG_Cube

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 44 · function

```
float TG_Cube(float Value)
```

AST · строки 44–44

```
44 Возвращает Value * Value * Value
```

<a id="sym-817239"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 46 · prototype

```
IMPL_SINGLE_ARG_EXPR(Abs,std::abs)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817240"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 47 · prototype

```
IMPL_SINGLE_ARG_EXPR(Sqrt,std::sqrt)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817241"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 48 · prototype

```
IMPL_SINGLE_ARG_EXPR(Square,TG_Square)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817242"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 49 · prototype

```
IMPL_SINGLE_ARG_EXPR(Cube,TG_Cube)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817243"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 50 · prototype

```
IMPL_SINGLE_ARG_EXPR(Cbrt,std::cbrt)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817244"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 51 · prototype

```
IMPL_SINGLE_ARG_EXPR(Exp,std::exp)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817245"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 52 · prototype

```
IMPL_SINGLE_ARG_EXPR(Log2,std::log2)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817246"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 53 · prototype

```
IMPL_SINGLE_ARG_EXPR(Log10,std::log10)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817247"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 54 · prototype

```
IMPL_SINGLE_ARG_EXPR(Log,std::log)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817248"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 55 · prototype

```
IMPL_SINGLE_ARG_EXPR(Floor,std::floor)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817249"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 56 · prototype

```
IMPL_SINGLE_ARG_EXPR(Ceil,std::ceil)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817250"></a>

## IMPL_SINGLE_ARG_EXPR

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_OneInput.cpp, строка 57 · prototype

```
IMPL_SINGLE_ARG_EXPR(Round,std::round)
```

[Одноимённые определения макроса](macros.md#macro-685)

<a id="sym-817251"></a>

## UTG_Expression_MAD::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_ThreeInputs.cpp, строка 13 · function

```
float UTG_Expression_MAD::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 13–17

```
15 Вызывает check(ValuePtr && Count == 3)
16 Возвращает (ValuePtr[0] * ValuePtr[1]) + ValuePtr[2]
```

<a id="sym-817252"></a>

## UTG_Expression_MAD::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_ThreeInputs.cpp, строка 19 · function

```
FTG_Texture UTG_Expression_MAD::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 19–23

```
21 Возвращает T_Maths_ThreeInputs::CreateMad(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), InContext->TargetId, Input1.GetTexture(InContext), Input2.GetTexture(InContext), Input3.GetTexture(InContext))
```

<a id="sym-817253"></a>

## UTG_Expression_Lerp::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_ThreeInputs.cpp, строка 28 · function

```
float UTG_Expression_Lerp::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

AST · строки 28–32

```
30 Вызывает check(Value && Count == 3)
31 Возвращает FMath::Lerp(Value[0], Value[1], Value[2])
```

<a id="sym-817254"></a>

## UTG_Expression_Lerp::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_ThreeInputs.cpp, строка 34 · function

```
FTG_Texture UTG_Expression_Lerp::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 34–38

```
36 Возвращает T_Maths_ThreeInputs::CreateLerp(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), InContext->TargetId, Input1.GetTexture(InContext), Input2.GetTexture(InContext), LerpValue.GetTexture(InContext))
```

<a id="sym-817255"></a>

## GenericMathOp

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 13 · function

```
TiledBlobPtr GenericMathOp(FTG_EvaluationContext * InContext,MathOpFunc Func,BufferDescriptor DesiredOutputDesc,const FTG_Texture & Operand1,const FTG_Texture & Operand2)
```

Возвращает результат Func с аргументами InContext->Cycle, DesiredOutputDesc, InContext->TargetId, Operand1.RasterBlob, Operand2.RasterBlob. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Func(InContext->Cycle, DesiredOutputDesc, InContext->TargetId, Operand1.RasterBlob, Operand2.RasterBlob)
```

<a id="sym-817256"></a>

## UTG_Expression_Multiply::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 19 · function

```
float UTG_Expression_Multiply::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 19–23

```
21 Вызывает check(ValuePtr && Count == 2)
22 Возвращает ValuePtr[0] * ValuePtr[1]
```

<a id="sym-817257"></a>

## UTG_Expression_Multiply::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 25 · function

```
FTG_Texture UTG_Expression_Multiply::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 25–28

```
27 Возвращает GenericMathOp(InContext, T_Maths_TwoInputs::CreateMultiply, Output.EditTexture().GetBufferDescriptor(), Input1.GetTexture(InContext), Input2.GetTexture(InContext))
```

<a id="sym-817258"></a>

## UTG_Expression_Divide::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 31 · function

```
float UTG_Expression_Divide::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 31–37

```
33 Вызывает check(ValuePtr && Count == 2)
34 Если (std::abs(ValuePtr[1]) < std::numeric_limits<float>::epsilon())
35   Возвращает 0
36 Возвращает ValuePtr[0] / ValuePtr[1]
```

<a id="sym-817259"></a>

## UTG_Expression_Divide::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 39 · function

```
FTG_Texture UTG_Expression_Divide::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 39–42

```
41 Возвращает GenericMathOp(InContext, T_Maths_TwoInputs::CreateDivide, Output.EditTexture().GetBufferDescriptor(), Input1.GetTexture(InContext), Input2.GetTexture(InContext))
```

<a id="sym-817260"></a>

## UTG_Expression_Add::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 45 · function

```
float UTG_Expression_Add::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 45–49

```
47 Вызывает check(ValuePtr && Count == 2)
48 Возвращает ValuePtr[0] + ValuePtr[1]
```

<a id="sym-817261"></a>

## UTG_Expression_Add::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 51 · function

```
FTG_Texture UTG_Expression_Add::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 51–54

```
53 Возвращает GenericMathOp(InContext, T_Maths_TwoInputs::CreateAdd, Output.EditTexture().GetBufferDescriptor(), Input1.GetTexture(InContext), Input2.GetTexture(InContext))
```

<a id="sym-817262"></a>

## UTG_Expression_Subtract::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 57 · function

```
float UTG_Expression_Subtract::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 57–61

```
59 Вызывает check(ValuePtr && Count == 2)
60 Возвращает ValuePtr[0] - ValuePtr[1]
```

<a id="sym-817263"></a>

## UTG_Expression_Subtract::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 63 · function

```
FTG_Texture UTG_Expression_Subtract::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 63–66

```
65 Возвращает GenericMathOp(InContext, T_Maths_TwoInputs::CreateSubtract, Output.EditTexture().GetBufferDescriptor(), Input1.GetTexture(InContext), Input2.GetTexture(InContext))
```

<a id="sym-817264"></a>

## UTG_Expression_Dot::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 71 · function

```
float UTG_Expression_Dot::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 71–74

```
73 Возвращает ValuePtr[0] * ValuePtr[1]
```

<a id="sym-817265"></a>

## UTG_Expression_Dot::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 76 · function

```
FVector4f UTG_Expression_Dot::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const Value,size_t Count)
```

AST · строки 76–81

```
78 Вызывает check(Value && Count == 2)
79 Объявляет — float Result = FVector3f::DotProduct(Value[0], Value[1]);
80 Возвращает FVector4f{ Result, Result, Result, 1 }
```

<a id="sym-817266"></a>

## UTG_Expression_Dot::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 83 · function

```
FTG_Texture UTG_Expression_Dot::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 83–87

```
85 Объявляет — auto Desc = Output.EditTexture().GetBufferDescriptor();
86 Возвращает T_Maths_TwoInputs::CreateDot(InContext->Cycle, Desc, InContext->TargetId, Input1.GetTexture(InContext), Input2.GetTexture(InContext))
```

<a id="sym-817267"></a>

## UTG_Expression_Dot::EvalExpressionCommonOutputVariantType

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 89 · function

```
FTG_Variant::EType UTG_Expression_Dot::EvalExpressionCommonOutputVariantType() const
```

AST · строки 89–105

```
92 Объявляет — auto DefaultCommonType = GetCommonInputVariantType();
93 Выбор ветви — switch (DefaultCommonType)
95   Ветка FTG_Variant::EType::Scalar
96   Ветка FTG_Variant::EType::Color
97   Ветка FTG_Variant::EType::Vector
98     Возвращает FTG_Variant::EType::Scalar
99   Ветка FTG_Variant::EType::Texture
100     Возвращает FTG_Variant::EType::Texture
101   Ветка FTG_Variant::EType::Invalid
102   Ветка default
103     Возвращает FTG_Variant::EType::Invalid
```

<a id="sym-817268"></a>

## UTG_Expression_Dot::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 108 · function

```
void UTG_Expression_Dot::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 108–139

```
110 Вызывает UTG_Expression::Evaluate(InContext)
113 Выбор ветви — switch (GetCommonInputVariantType())
115   Ветка FTG_Variant::EType::Scalar
116     Записывает в Output.EditScalar() значение EvaluateScalar(InContext)
117     Выходит из ближайшего цикла или switch — break;
118   Ветка FTG_Variant::EType::Color
120     Записывает в Output.EditScalar() значение EvaluateColor(InContext).R
121     Выходит из ближайшего цикла или switch — break;
123   Ветка FTG_Variant::EType::Vector
125     Записывает в Output.EditScalar() значение EvaluateVector(InContext).X
126     Выходит из ближайшего цикла или switch — break;
128   Ветка FTG_Variant::EType::Texture
130     Записывает в Output.EditTexture() значение EvaluateTexture(InContext).RasterBlob
131     Выходит из ближайшего цикла или switch — break;
133   Ветка default
135     Записывает в Output.EditScalar() значение 0.0f
136     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817269"></a>

## UTG_Expression_Cross::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 144 · function

```
float UTG_Expression_Cross::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 144–147

```
146 Возвращает 0
```

<a id="sym-817270"></a>

## UTG_Expression_Cross::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 149 · function

```
FVector4f UTG_Expression_Cross::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const Value,size_t Count)
```

AST · строки 149–153

```
151 Вызывает check(Value && Count == 2)
152 Возвращает FVector3f::CrossProduct(Value[0], Value[1])
```

<a id="sym-817271"></a>

## UTG_Expression_Cross::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 155 · function

```
FTG_Texture UTG_Expression_Cross::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 155–158

```
157 Возвращает T_Maths_TwoInputs::CreateCross(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), InContext->TargetId, Input1.GetTexture(InContext), Input2.GetTexture(InContext))
```

<a id="sym-817272"></a>

## UTG_Expression_Step::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 163 · function

```
float UTG_Expression_Step::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 163–169

```
165 Вызывает check(ValuePtr && Count == 2)
166 Объявляет — float Y = ValuePtr[0];
167 Объявляет — float X = ValuePtr[1];
168 Возвращает MathUtils::Step(Y, X)
```

<a id="sym-817273"></a>

## UTG_Expression_Step::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 171 · function

```
FTG_Texture UTG_Expression_Step::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 171–174

```
173 Возвращает T_Maths_TwoInputs::CreateStep(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), InContext->TargetId, Input1.GetTexture(InContext), Input2.GetTexture(InContext))
```

<a id="sym-817274"></a>

## UTG_Expression_Pow::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 179 · function

```
float UTG_Expression_Pow::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 179–183

```
181 Вызывает check(ValuePtr && Count == 2)
182 Возвращает std::powf(ValuePtr[0], ValuePtr[1])
```

<a id="sym-817275"></a>

## UTG_Expression_Pow::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Maths/TG_Expression_Maths_TwoInputs.cpp, строка 185 · function

```
FTG_Texture UTG_Expression_Pow::EvaluateTexture(FTG_EvaluationContext * InContext)
```

AST · строки 185–189

```
187 Возвращает T_Maths_TwoInputs::CreatePow(InContext->Cycle, Output.EditTexture().GetBufferDescriptor(), InContext->TargetId, Base.GetTexture(InContext), Exponent.GetTexture(InContext))
```

<a id="sym-817276"></a>

## UTG_Expression_Output::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Output/TG_Expression_Output.cpp, строка 14 · function

```
void UTG_Expression_Output::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 14–100

```
16 Вызывает Super::Evaluate(InContext)
31 Если (Source)
34   Если (Source.IsTexture())
36     Вызывает UpdateBufferDescriptorValues()
38     Объявляет — BufferDescriptor OutputDesc = Output.EditTexture().GetBufferDescriptor();
39     Объявляет — const BufferDescriptor& InputDesc = Source.GetTexture()->GetDescriptor();
42     Если (OutputDesc != InputDesc)
44       Объявляет — RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterialOfType_FX<Fx_FullScreenCopy>(TEXT("OutputCopy"));
46       Вызывает check(RenderMaterial)
48       Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
50       Объявляет — int32 Format = (int32)OutputDesc.Format;
52       Вызывает RenderJob ->AddArg(ARG_BLOB(Source.GetTexture().RasterBlob, "SourceTexture")) ->AddArg(WithUnbounded(ARG_INT(OutputDesc.ItemsPerPoint, "ItemsPerPoint"))) ->AddArg(WithUnbounded(ARG_INT(Format, "Format"))) ->AddArg(WithUnbounded(ARG_BOOL(OutputDesc.bIsSRGB, "sRGB")))
59       Объявляет — const FString Name = TEXT("Output");
60       Записывает в OutputDesc.Name значение Name
62       Записывает в Output.EditTexture() значение RenderJob->InitResult(Name, &OutputDesc)
63       Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
65     Иначе
67       Записывает в Output значение Source
70   Иначе
72     Записывает в Output значение Source
75 Иначе
78   Записывает в Output.EditScalar() значение 0.0f
83 Если (InContext->GraphDepth == 0)
85   Если (Output.IsTexture() && Output.GetTexture())
87     Вызывает InContext->Cycle->GetTarget(0)->GetLastRender().SetTexture(GetTitleName(), Output.GetTexture().RasterBlob)
89   Иначе
89     Если (Output.IsColor())
91       Объявляет — BufferDescriptor DesiredDesc = T_FlatColorTexture::GetFlatColorDesc("OutputFlat");
92       Объявляет — auto OutputFlatTexture = Source.GetTexture(InContext, FTG_Texture::GetBlack(), &DesiredDesc);
93       Вызывает InContext->Cycle->GetTarget(0)->GetLastRender().SetTexture(GetTitleName(), OutputFlatTexture.RasterBlob)
95     Иначе
97       Вызывает InContext->Cycle->GetTarget(0)->GetLastRender().SetTexture(GetTitleName(), FTG_Texture::GetBlack())
```

<a id="sym-817277"></a>

## UTG_Expression_Output::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Output/TG_Expression_Output.cpp, строка 102 · function

```
bool UTG_Expression_Output::Validate(MixUpdateCyclePtr Cycle)
```

AST · строки 102–116

```
104 Объявляет — FString Errors;
106 Объявляет — const UTG_Pin* OutputSettingsPin = GetParentNode()->GetPin("OutputSettings");
108 Если (!OutputSettingsPin->IsConnected() && !OutputSettings.Validate(Errors))
110   Объявляет — UMixInterface* ParentMix = Cast<UMixInterface>(GetOutermostObject());
111   Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::NODE_WARNING);
112   Вызывает TextureGraphEngine::GetErrorReporter(ParentMix)->ReportWarning(ErrorType, Errors, GetParentNode())
115 Возвращает Super::Validate(Cycle)
```

<a id="sym-817278"></a>

## UTG_Expression_Output::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Output/TG_Expression_Output.cpp, строка 118 · function

```
void UTG_Expression_Output::SetTitleName(FName NewName)
```

AST · строки 118–122

```
120 Вызывает GetParentNode()->GetOutputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, Output))->SetAliasName(NewName)
121 Записывает в OutputSettings.OutputName значение GetParentNode()->GetOutputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, Output))->GetAliasName()
```

<a id="sym-817279"></a>

## UTG_Expression_Output::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Output/TG_Expression_Output.cpp, строка 124 · function

```
FName UTG_Expression_Output::GetTitleName() const
```

AST · строки 124–127

```
126 Возвращает GetParentNode()->GetOutputPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, Output))->GetAliasName()
```

<a id="sym-817280"></a>

## UTG_Expression_Output::UpdateBufferDescriptorValues

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Output/TG_Expression_Output.cpp, строка 129 · function

```
void UTG_Expression_Output::UpdateBufferDescriptorValues()
```

AST · строки 129–137

```
131 Объявляет — FTG_Texture& OutputTexture = Output.EditTexture();
133 Записывает в OutputTexture.Descriptor.Width значение OutputSettings.Width
134 Записывает в OutputTexture.Descriptor.Height значение OutputSettings.Height
135 Записывает в OutputTexture.Descriptor.TextureFormat значение OutputSettings.TextureFormat
136 Записывает в OutputTexture.Descriptor.bIsSRGB значение OutputSettings.bSRGB
```

<a id="sym-817281"></a>

## UTG_Expression_Output::InitializeOutputSettings

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Output/TG_Expression_Output.cpp, строка 139 · function

```
void UTG_Expression_Output::InitializeOutputSettings()
```

AST · строки 139–146

```
141 Вызывает SetTitleName(GetDefaultName())
142 Вызывает OutputSettings.Initialize(GetParentNode()->GetGraph()->GetPathName(),GetTitleName())
144 Объявляет — UTG_Pin* Settings = GetParentNode()->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, OutputSettings));
145 Вызывает Settings->FromString(OutputSettings.ToString())
```

<a id="sym-817282"></a>

## UTG_Expression_Output::SetShouldExport

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Output/TG_Expression_Output.cpp, строка 148 · function

```
void UTG_Expression_Output::SetShouldExport(bool InShouldExport)
```

AST · строки 148–154

```
150 Записывает в OutputSettings.bShouldExport значение InShouldExport
152 Объявляет — UTG_Pin* Settings = GetParentNode()->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, OutputSettings));
153 Вызывает Settings->FromString(OutputSettings.ToString())
```

<a id="sym-817283"></a>

## UTG_Expression_Gradient::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Procedural/TG_Expression_Gradient.cpp, строка 9 · function

```
void UTG_Expression_Gradient::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 9–34

```
11 Вызывает Super::Evaluate(InContext)
13 Объявляет — BufferDescriptor Desc = T_Gradient::InitOutputDesc( Output.GetBufferDescriptor());
15 Объявляет — int32 CurrentRotation = 0;
17 Если (Type == EGradientType::GT_Linear_1)
18   Записывает в CurrentRotation значение (int32)Rotation
19 Иначе
19   Если (Type == EGradientType::GT_Linear_2)
20     Записывает в CurrentRotation значение (int32)RotationLimited
22 Объявляет — T_Gradient::Params params = { .Type = Type, .Interpolation = Interpolation, .Rotation = CurrentRotation, .Center = Center, .Radius = Radius, .Point1 = Point1, .Point2 = Point2 };
33 Записывает в Output значение T_Gradient::Create(InContext->Cycle, Desc, params, InContext->TargetId)
```

<a id="sym-817284"></a>

## UTG_Expression_Gradient::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Procedural/TG_Expression_Gradient.cpp, строка 37 · function

```
bool UTG_Expression_Gradient::CanEditChange(const FProperty * InProperty) const
```

AST · строки 37–69

```
39 Объявляет — bool bEditCondition = Super::CanEditChange(InProperty);
41 Объявляет — const FName PropertyName = InProperty->GetFName();
44 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Gradient, Rotation))
46   Записывает в bEditCondition значение Type == EGradientType::GT_Linear_1
48 Иначе
48   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Gradient, RotationLimited))
50     Записывает в bEditCondition значение Type == EGradientType::GT_Linear_2
52   Иначе
52     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Gradient, Interpolation))
54       Записывает в bEditCondition значение (int32)Type <= (int32)EGradientType::GT_Linear_2
56     Иначе
56       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Gradient, Center) || PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Gradient, Radius))
59         Записывает в bEditCondition значение Type == EGradientType::GT_Radial
61       Иначе
61         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Gradient, Point1) || PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Gradient, Point2))
64           Записывает в bEditCondition значение (Type == EGradientType::GT_Axial_1 || Type == EGradientType::GT_Axial_2)
68 Возвращает bEditCondition
```

<a id="sym-817285"></a>

## UTG_Expression_Noise::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Procedural/TG_Expression_Noise.cpp, строка 10 · function

```
void UTG_Expression_Noise::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 10–61

```
12 Вызывает Super::Evaluate(InContext)
14 Объявляет — FSH_NoiseMask::FPermutationDomain PermutationVector;
15 Вызывает PermutationVector.Set<FVar_NoiseType>(NoiseType)
17 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_NoiseMask>(TEXT("T_NoiseMask"), PermutationVector);
18 Вызывает check(RenderMaterial)
20 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
21 Объявляет — FTileInfo TileInfo;
23 Вызывает RenderJob ->AddArg(ARG_FLOAT(Seed, "Seed")) ->AddArg(ARG_FLOAT(Amplitude, "Amplitude")) ->AddArg(ARG_FLOAT(Frequency, "Frequency")) ->AddArg(ARG_INT(Octaves, "Octaves")) ->AddArg(ARG_FLOAT(Lacunarity, "Lacunarity")) ->AddArg(ARG_FLOAT(Persistence, "Persistance")) ->AddArg(ARG_FLOAT(0, "Invert")) ->AddArg(ARG_INT(static_cast<int32>(NoiseType), "NoiseType")) /// Adding the noise type arg to hash the RenderJob result ->AddArg(std::make_shared<JobArg_TileInfo>(TileInfo, "TileInfo")) /// Enable the tileinfo parameters ->AddArg(std::make_shared<JobArg_ForceTiling>())
36 Объявляет — const FString Name = TEXT("Noise");
38 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
41 Если (Desc.Format == BufferFormat::Auto)
42   Записывает в Desc.Format значение BufferFormat::Byte
43 Если (Desc.ItemsPerPoint == 0)
44   Записывает в Desc.ItemsPerPoint значение 4
46 Записывает в Desc.DefaultValue значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
48 Если (Desc.Width <= 0)
50   Записывает в Desc.Width значение DefaultSize
53 Если (Desc.Height <= 0)
55   Записывает в Desc.Height значение DefaultSize
58 Записывает в Output значение RenderJob->InitResult(Name, &Desc)
60 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
```

<a id="sym-817286"></a>

## UTG_Expression_Pattern::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Procedural/TG_Expression_Pattern.cpp, строка 11 · function

```
void UTG_Expression_Pattern::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 11–83

```
13 Вызывает Super::Evaluate(InContext)
15 Объявляет — FSH_PatternMask::FPermutationDomain PermutationVector;
16 Вызывает PermutationVector.Set<FVar_PatternType>(PatternType)
18 Объявляет — const RenderMaterial_FXPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_FX<VSH_Simple, FSH_PatternMask>(TEXT("T_PatternMask"), PermutationVector);
19 Вызывает check(RenderMaterial)
21 Объявляет — JobUPtr RenderJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(RenderMaterial));
22 Объявляет — FTileInfo TileInfo;
24 Вызывает RenderJob ->AddArg(ARG_VECTOR2(Placement.Repeat(), "Repeat")) ->AddArg(ARG_VECTOR2(Placement.Spacing(), "Spacing")) ->AddArg(ARG_VECTOR2(Placement.OffsetValue(), "Offset")) ->AddArg(ARG_FLOAT(false, "Invert")) ->AddArg(ARG_INT(PatternType, "PatternType")) /// Adding the pattern type arg to hash the job result ->AddArg(ARG_FLOAT(Bevel.Bevel, "Bevel")) ->AddArg(ARG_FLOAT(Bevel.BevelCurve, "BevelCurve")) //->AddArg(ARG_FLOAT(0.0f, "JS_Start")) ->AddArg(ARG_FLOAT(Jitter.SizeAmount, "JS_Amount")) ->AddArg(ARG_FLOAT(Jitter.SizeThreshold, "JS_Threshold")) ->AddArg(ARG_INT(Jitter.SizeSeed, "JS_Seed")) ->AddArg(ARG_FLOAT(Jitter.BrightnessAmount, "JB_Amount")) ->AddArg(ARG_FLOAT(Jitter.BrightnessThreshold, "JB_Threshold")) ->AddArg(ARG_INT(Jitter.BrightnessSeed, "JB_Seed")) ->AddArg(ARG_VECTOR2(Jitter.Tilt(), "JT_Amount")) //(pmask->TiltJitterAmount() / 720.0f) + 0.5f slider value ->AddArg(ARG_FLOAT(1 - Jitter.TiltThreshold, "JT_Threshold")) ->AddArg(ARG_INT(Jitter.TiltSeed, "JT_Seed")) ->AddArg(ARG_VECTOR2(Jitter.Angle(), "JA_Amount")) ->AddArg(ARG_INT(Jitter.AngleSeed, "JA_Seed")) ->AddArg(ARG_FLOAT(Cutout.CutoffThreshold, "CO_Threshold")) ->AddArg(ARG_INT(Cutout.CutoffSeed, "CO_Seed")) ->AddArg(ARG_VECTOR2(GradientDirection.Value(), "GradientDir")) ->AddArg(std::make_shared<JobArg_TileInfo>(TileInfo, "TileInfo")) /// Enable the tileinfo parameters ->AddArg(std::make_shared<JobArg_ForceTiling>())
59 Объявляет — const FString Name = FString::Printf(TEXT("[%s].[%d].[%llu] Pattern"), *GetDefaultName().ToString(), InContext->TargetId, InContext->Cycle->GetBatch()->GetBatchId());
61 Объявляет — BufferDescriptor Desc = Output.GetBufferDescriptor();
63 Если (Desc.Format == BufferFormat::Auto)
64   Записывает в Desc.Format значение BufferFormat::Byte
65 Если (Desc.ItemsPerPoint == 0)
66   Записывает в Desc.ItemsPerPoint значение 4
68 Записывает в Desc.DefaultValue значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
70 Если (Desc.Width <= 0)
72   Записывает в Desc.Width значение DefaultSize
75 Если (Desc.Height <= 0)
77   Записывает в Desc.Height значение DefaultSize
80 Записывает в Output значение RenderJob->InitResult(Name, &Desc)
82 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(RenderJob))
```

<a id="sym-817287"></a>

## UTG_Expression_Shape::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Procedural/TG_Expression_Shape.cpp, строка 9 · function

```
void UTG_Expression_Shape::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 9–36

```
11 Вызывает Super::Evaluate(InContext)
13 Объявляет — FTG_TextureDescriptor DesiredDescriptor = Output.Descriptor;
16 Если (DesiredDescriptor.TextureFormat == ETG_TextureFormat::Auto)
18   Записывает в DesiredDescriptor.TextureFormat значение ETG_TextureFormat::BGRA8
21 Объявляет — T_ShapeMask::FParams Params{ .Rotation = Orientation * (PI / 180.0f), .Size = { Width, Height }, .Rounding = Rounding, .BevelWidth = BevelWidth, .BevelCurve = BevelCurve, .BlendSDF = ShowSDF };
30 Объявляет — int ShapeTypeInt = (int) ShapeType;
31 Объявляет — EShapeMaskType ShaderShapeType = (EShapeMaskType)ShapeTypeInt;
32 Если (ShapeType == EShapeType::Polygon)
33   Записывает в ShaderShapeType значение (EShapeMaskType)PolygonNumSides
35 Записывает в Output значение T_ShapeMask::Create(InContext->Cycle, DesiredDescriptor, ShaderShapeType, Params, InContext->TargetId)
```

<a id="sym-817288"></a>

## UTG_Expression_Shape::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Procedural/TG_Expression_Shape.cpp, строка 38 · function

```
bool UTG_Expression_Shape::CanEditChange(const FProperty * InProperty) const
```

AST · строки 38–73

```
40 Объявляет — bool bEditCondition = Super::CanEditChange(InProperty);
46 Если (!bEditCondition && (this->GetClass() != InProperty->GetOwnerClass()))
48   Возвращает bEditCondition
51 Объявляет — const FName PropertyName = InProperty->GetFName();
54 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Shape, PolygonNumSides))
56   Записывает в bEditCondition значение ShapeType == EShapeType::Polygon
58 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Shape, Height))
60   Записывает в bEditCondition значение ShapeType == EShapeType::Rectangle || (ShapeType==EShapeType::Ellipse)
62 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Shape, Orientation))
64   Записывает в bEditCondition значение ShapeType != EShapeType::Circle
66 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_Shape, Rounding))
68   Записывает в bEditCondition значение ShapeType != EShapeType::Circle
72 Возвращает bEditCondition
```

<a id="sym-817289"></a>

## UTG_Expression_Transform::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Procedural/TG_Expression_Transform.cpp, строка 8 · function

```
void UTG_Expression_Transform::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 8–51

```
10 Вызывает Super::Evaluate(InContext)
13 Объявляет — auto DesiredDescriptor = Output.Descriptor;
14 Объявляет — FVector2f Spacing = {0, 0};
16 Объявляет — FVector2f OutCoverage = Coverage;
17 Объявляет — FVector2f OutOffset = Offset;
20 Объявляет — float ShowDebugGridValue = ShowDebugGrid;
21 Если (InContext->Cycle->GetDetails().bExporting)
23   Записывает в ShowDebugGridValue значение 0.0f
26 Объявляет — T_Transform::TransformParameter XformParam{ .Coverage = OutCoverage, .Translation = OutOffset, .Pivot = Pivot, .RotationXY = Rotation * (PI / 180.0f), .Scale = Repeat };
34 Объявляет — T_Transform::CellParameter CellParam{ .Zoom = Zoom * 0.01f, .StretchToFit = StretchToFit, .Spacing = Spacing, .Stagger = {(StaggerOffset * StaggerHorizontally), (StaggerOffset * (1 - StaggerHorizontally))}, .Stride = Stride, };
42 Объявляет — T_Transform::ColorParameter ColorParam{ .FillColor = FillColor, .WrapFilterMode = WrapMode, .MirrorX = MirrorX, .MirrorY = MirrorY, .ShowDebugGrid = ShowDebugGridValue };
50 Записывает в Output значение T_Transform::Create(InContext->Cycle, DesiredDescriptor, Input, XformParam, CellParam, ColorParam, InContext->TargetId)
```

<a id="sym-817290"></a>

## UTG_Expression::Serialize

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 21 · function

```
void UTG_Expression::Serialize(FArchive & Ar)
```

AST · строки 21–32

```
23 Если (Ar.IsSaving())
24   Записывает в InstanceExpressionClassVersion значение GetExpressionClassVersion()
25 Вызывает Super::Serialize(Ar)
28 Если (Ar.IsLoading() && (InstanceExpressionClassVersion < this->GetExpressionClassVersion()))
30   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "Detected an expression in a previous version")
```

<a id="sym-817291"></a>

## UTG_Expression::GetParentNode

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 35 · function

```
UTG_Node * UTG_Expression::GetParentNode() const
```

AST · строки 35–38

```
37 Возвращает Cast<UTG_Node>(GetOuter())
```

<a id="sym-817292"></a>

## UTG_Expression::NotifyExpressionChanged

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 40 · function

```
void UTG_Expression::NotifyExpressionChanged(const FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 40–45

```
42 Объявляет — UTG_Node* ParentNode = GetParentNode();
43 Если (ParentNode)
44   Вызывает ParentNode->OnExpressionChangedWithoutVar(PropertyChangedEvent)
```

<a id="sym-817293"></a>

## UTG_Expression::NotifySignatureChanged

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 46 · function

```
void UTG_Expression::NotifySignatureChanged() const
```

AST · строки 46–51

```
48 Объявляет — UTG_Node* ParentNode = GetParentNode();
49 Если (ParentNode)
50   Вызывает ParentNode->OnSignatureChanged()
```

<a id="sym-817294"></a>

## UTG_Expression::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 53 · function

```
FTG_Name UTG_Expression::GetDefaultName() const
```

AST · строки 53–57

```
55 Объявляет — const auto Signature = GetSignature();
56 Возвращает Signature ? Signature->GetName() : FTG_Name()
```

<a id="sym-817295"></a>

## UTG_Expression::GetSignatureInitArgsFromClass

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 59 · function

```
FTG_Signature::FInit UTG_Expression::GetSignatureInitArgsFromClass() const
```

AST · строки 59–128

```
61 Объявляет — auto ExpressionName = GetClass()->GetName();
62 Вызывает ExpressionName.Split(TEXT("TG_Expression_"), nullptr, &ExpressionName)
64 Объявляет — FTG_Signature::FInit SignatureInit{ FName(*ExpressionName) };
66 Цикл — for (TFieldIterator<FProperty> Prop(GetClass()); Prop; ++Prop)
67   Объявляет — FName PropName = FName(Prop->GetNameCPP());
68   Объявляет — FName PropTypeName = FName(Prop->GetCPPType());
69   Объявляет — bool bIsNotConnectable = false;
71   Ветка препроцессора — #if WITH_EDITORONLY_DATA
72     Объявляет — auto PropertyTGType = Prop->GetMetaData(TEXT("TGType"));
73     Записывает в bIsNotConnectable значение Prop->HasMetaData(TEXT("TGPinNotConnectable"))
74     Объявляет — bool bIsEnum = false;
75     Ветка препроцессора — #else
76       Объявляет — FString PropertyTGType;
77       Объявляет — bool bIsEnum = false;
82   Объявляет — FByteProperty* ByteProperty = CastField<FByteProperty>(*Prop);
83   Обновляет bIsNotConnectable операцией |= с (ByteProperty != nullptr)
84   Объявляет — FEnumProperty* EnumProperty = CastField<FEnumProperty>(*Prop);
85   Записывает в bIsEnum значение (EnumProperty != nullptr)
86   Объявляет — FNameProperty* NameProperty = CastField<FNameProperty>(*Prop);
87   Обновляет bIsNotConnectable операцией |= с (NameProperty != nullptr)
89   Объявляет — uint8 Flags = bIsNotConnectable ? static_cast<uint8>(ETG_Access::NotConnectableFlag) : 0;
90   Обновляет Flags операцией |= с bIsEnum ? AccessToUint8(EnumFlag) : 0
92   Если (PropertyTGType.Compare(TEXT("TG_InputParam")) == 0)
95     Вызывает SignatureInit.Arguments.Add(FTG_Argument{ PropName, PropTypeName, { ETG_Access::InParam, Flags} })
97   Иначе
97     Если (PropertyTGType.Compare(TEXT("TG_OutputParam")) == 0)
100       Вызывает SignatureInit.Arguments.Add(FTG_Argument{ PropName, PropTypeName, { ETG_Access::OutParam, Flags } })
102     Иначе
102       Если (PropertyTGType.Compare(TEXT("TG_Input")) == 0)
105         Вызывает SignatureInit.Arguments.Add(FTG_Argument{ PropName, PropTypeName, { ETG_Access::In, Flags } })
107       Иначе
107         Если (PropertyTGType.Compare(TEXT("TG_Output")) == 0)
110           Вызывает SignatureInit.Arguments.Add(FTG_Argument{ PropName, PropTypeName, { ETG_Access::Out, Flags } })
112         Иначе
112           Если (PropertyTGType.Compare(TEXT("TG_Setting")) == 0)
115             Вызывает SignatureInit.Arguments.Add(FTG_Argument{ PropName, PropTypeName, { ETG_Access::InSetting, Flags } })
117           Иначе
117             Если (PropertyTGType.Compare(TEXT("TG_Private")) == 0)
120               Вызывает SignatureInit.Arguments.Add(FTG_Argument{ PropName, PropTypeName, { ETG_Access::Private, Flags } })
122             Иначе
127 Возвращает SignatureInit
```

<a id="sym-817296"></a>

## UTG_Expression::BuildSignatureFromClass

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 130 · function

```
FTG_SignaturePtr UTG_Expression::BuildSignatureFromClass() const
```

AST · строки 130–135

```
132 Объявляет — FTG_Signature::FInit SignatureInit = GetSignatureInitArgsFromClass();
134 Возвращает MakeShared<FTG_Signature>(SignatureInit)
```

<a id="sym-817297"></a>

## UTG_Expression::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 138 · function

```
void UTG_Expression::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 138–145

```
140 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
142 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "Expression PostEditChangeProperty. ChangeType: %d", (int32)PropertyChangedEvent.ChangeType)
144 Вызывает NotifyExpressionChanged(PropertyChangedEvent)
```

<a id="sym-817298"></a>

## UTG_Expression::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 147 · function

```
bool UTG_Expression::CanEditChange(const FProperty * InProperty) const
```

AST · строки 147–170

```
149 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
150 Если (bIsEditable && InProperty != nullptr)
153   Объявляет — UTG_Node* ParentNode = GetParentNode();
154   Объявляет — UTG_Pin* Pin = ParentNode->GetPin(InProperty->GetFName());
155   Если (Pin != nullptr)
158     Записывает в bIsEditable значение !(Pin->IsConnected() && (Pin->IsInput() || Pin->IsSetting()))
161   Объявляет — const FName PropertyName = InProperty->GetFName();
163   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression, BaseOutputSettings))
165     Записывает в bIsEditable значение ShouldShowSettings()
169 Возвращает bIsEditable
```

<a id="sym-817299"></a>

## UTG_Expression::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 172 · function

```
void UTG_Expression::PostEditUndo()
```

AST · строки 172–177

```
174 Вызывает GetParentNode()->OnPostUndo()
176 Вызывает UObject::PostEditUndo()
```

<a id="sym-817300"></a>

## UTG_Expression::PropertyChangeTriggered

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 179 · function

```
void UTG_Expression::PropertyChangeTriggered(FProperty * Property,EPropertyChangeType::Type ChangeType)
```

AST · строки 179–183

```
181 Объявляет — FPropertyChangedEvent Event(Property, ChangeType);
182 Вызывает PostEditChangeProperty(Event)
```

<a id="sym-817301"></a>

## UTG_Expression::CanRenameTitle

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 187 · function

```
bool UTG_Expression::CanRenameTitle() const
```

AST · строки 187–192

```
189 Объявляет — const FName Category = GetCategory();
191 Возвращает Category == TG_Category::Input || Category == TG_Category::Output
```

<a id="sym-817302"></a>

## UTG_Expression::ValidateGenerateConformer

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 194 · function

```
void UTG_Expression::ValidateGenerateConformer(UTG_Pin * InPin)
```

AST · строки 194–282

```
196 Объявляет — FProperty* Property = InPin->GetExpressionProperty();
198 Если (Property)
200   Ветка препроцессора — #if WITH_EDITOR
202     Если (Property->HasMetaData("ClampMin") || Property->HasMetaData("ClampMax"))
205       Объявляет — FFieldClass* PropertyClass = Property->GetClass();
207       Если (PropertyClass == FFloatProperty::StaticClass())
209         Объявляет — float ClampMin = FCString::Atof(*Property->GetMetaData(TEXT("ClampMin")));
210         Объявляет — float ClampMax = FCString::Atof(*Property->GetMetaData(TEXT("ClampMax")));
212         Записывает в InPin->ConformerFunctor значение ([this, ClampMin, ClampMax] (FTG_Evaluation::VarConformerInfo& Info) { float InitValue = Info.InVar->GetAs<float>(); float Val = InitValue; Val = (FMath::Max<float>(ClampMin, Val)); Val = (FMath::Min<float>(ClampMax, Val)); // keep the OutVar always updated to the value so Pin Default Values can pick that up and show in Node Info.OutVar->EditAs<float>() = Val; return !FMath::IsNearlyEqual(Val, InitValue); })
225       Иначе
225         Если (PropertyClass == FDoubleProperty::StaticClass())
227           Объявляет — double ClampMin = FCString::Atod(*Property->GetMetaData(TEXT("ClampMin")));
228           Объявляет — double ClampMax = FCString::Atod(*Property->GetMetaData(TEXT("ClampMax")));
230           Записывает в InPin->ConformerFunctor значение ([this, ClampMin, ClampMax] (FTG_Evaluation::VarConformerInfo& Info) { double InitValue = Info.InVar->GetAs<double>(); double Val = InitValue; Val = (FMath::Max<double>(ClampMin, Val)); Val = (FMath::Min<double>(ClampMax, Val)); // keep the OutVar always updated to the value so Pin Default Values can pick that up and show in Node Info.OutVar->EditAs<double>() = Val; return !FMath::IsNearlyEqual(Val, InitValue); })
243         Иначе
243           Если (PropertyClass == FIntProperty::StaticClass())
245             Объявляет — int32 ClampMin = FCString::Atoi(*Property->GetMetaData(TEXT("ClampMin")));
246             Объявляет — int32 ClampMax = FCString::Atoi(*Property->GetMetaData(TEXT("ClampMax")));
248             Записывает в InPin->ConformerFunctor значение ([this, ClampMin, ClampMax] (FTG_Evaluation::VarConformerInfo& Info) { int32 InitValue = Info.InVar->GetAs<int32>(); int32 Val = InitValue; Val = (FMath::Max<int32>(ClampMin, Val)); Val = (FMath::Min<int32>(ClampMax, Val)); // keep the OutVar always updated to the value so Pin Default Values can pick that up and show in Node Info.OutVar->EditAs<int32>() = Val; return Val != InitValue; })
261           Иначе
261             Если (PropertyClass == FUInt32Property::StaticClass())
263               Объявляет — int32 ClampMin = FCString::Atoi(*Property->GetMetaData(TEXT("ClampMin")));
264               Объявляет — int32 ClampMax = FCString::Atoi(*Property->GetMetaData(TEXT("ClampMax")));
266               Записывает в InPin->ConformerFunctor значение ([this, ClampMin, ClampMax] (FTG_Evaluation::VarConformerInfo& Info) { int32 IntValue = Info.InVar->GetAs<int32>(); int32 Val = IntValue; Val = (FMath::Max<int32>(ClampMin, Val)); Val = (FMath::Min<int32>(ClampMax, Val)); uint32 Value = (uint32)FMath::Max(Val, 0); // keep the OutVar always updated to the value so Pin Default Values can pick that up and show in Node Info.OutVar->EditAs<int32>() = Value; return Value != (uint32)IntValue; })
```

<a id="sym-817303"></a>

## UTG_Expression::ValidateGenerateConformer::__anona4c61d110102

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 213 · function

```
UTG_Expression::ValidateGenerateConformer::__anona4c61d110102(FTG_Evaluation::VarConformerInfo& Info)
```

Лямбда AST · строки 213–223

```
212 Захват лямбды — [this, ClampMin, ClampMax]
214 Объявляет — float InitValue = Info.InVar->GetAs<float>();
215 Объявляет — float Val = InitValue;
216 Записывает в Val значение (FMath::Max<float>(ClampMin, Val))
217 Записывает в Val значение (FMath::Min<float>(ClampMax, Val))
220 Записывает в Info.OutVar->EditAs<float>() значение Val
222 Возвращает !FMath::IsNearlyEqual(Val, InitValue)
```

<a id="sym-817304"></a>

## UTG_Expression::ValidateGenerateConformer::__anona4c61d110202

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 231 · function

```
UTG_Expression::ValidateGenerateConformer::__anona4c61d110202(FTG_Evaluation::VarConformerInfo& Info)
```

Лямбда AST · строки 231–241

```
230 Захват лямбды — [this, ClampMin, ClampMax]
232 Объявляет — double InitValue = Info.InVar->GetAs<double>();
233 Объявляет — double Val = InitValue;
234 Записывает в Val значение (FMath::Max<double>(ClampMin, Val))
235 Записывает в Val значение (FMath::Min<double>(ClampMax, Val))
238 Записывает в Info.OutVar->EditAs<double>() значение Val
240 Возвращает !FMath::IsNearlyEqual(Val, InitValue)
```

<a id="sym-817305"></a>

## UTG_Expression::ValidateGenerateConformer::__anona4c61d110302

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 249 · function

```
UTG_Expression::ValidateGenerateConformer::__anona4c61d110302(FTG_Evaluation::VarConformerInfo& Info)
```

Лямбда AST · строки 249–259

```
248 Захват лямбды — [this, ClampMin, ClampMax]
250 Объявляет — int32 InitValue = Info.InVar->GetAs<int32>();
251 Объявляет — int32 Val = InitValue;
252 Записывает в Val значение (FMath::Max<int32>(ClampMin, Val))
253 Записывает в Val значение (FMath::Min<int32>(ClampMax, Val))
256 Записывает в Info.OutVar->EditAs<int32>() значение Val
258 Возвращает Val != InitValue
```

<a id="sym-817306"></a>

## UTG_Expression::ValidateGenerateConformer::__anona4c61d110402

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 267 · function

```
UTG_Expression::ValidateGenerateConformer::__anona4c61d110402(FTG_Evaluation::VarConformerInfo& Info)
```

Лямбда AST · строки 267–277

```
266 Захват лямбды — [this, ClampMin, ClampMax]
268 Объявляет — int32 IntValue = Info.InVar->GetAs<int32>();
269 Объявляет — int32 Val = IntValue;
270 Записывает в Val значение (FMath::Max<int32>(ClampMin, Val))
271 Записывает в Val значение (FMath::Min<int32>(ClampMax, Val))
272 Объявляет — uint32 Value = (uint32)FMath::Max(Val, 0);
274 Записывает в Info.OutVar->EditAs<int32>() значение Value
276 Возвращает Value != (uint32)IntValue
```

<a id="sym-817307"></a>

## UTG_Expression::SetupAndEvaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 284 · function

```
void UTG_Expression::SetupAndEvaluate(FTG_EvaluationContext * InContext)
```

AST · строки 284–326

```
287 Перебор — for(auto& InputVar : InContext->Inputs.VarArguments)
289   Вызывает InputVar.Value.Var.CopyTo(this, InputVar.Value.Argument)
293 Перебор — for (auto& OutputVar : InContext->Outputs.VarArguments)
295   Если (OutputVar.Value.Argument.IsVariant())
297     Объявляет — FTG_Variant& Variant = OutputVar.Value.Var->GetAs<FTG_Variant>();
298     Если (Variant.IsTexture())
300       Объявляет — FTG_Texture& Texture = Variant.GetTexture();
301       Записывает в Texture.Descriptor значение BaseOutputSettings
304   Иначе
304     Если (OutputVar.Value.Argument.IsTexture())
306       Объявляет — FTG_Texture& Texture = OutputVar.Value.Var->GetAs<FTG_Texture>();
307       Записывает в Texture.Descriptor значение BaseOutputSettings
309   Вызывает OutputVar.Value.Var->CopyTo(this, OutputVar.Value.Argument)
313 Если (InContext->bDoLog)
315   Вызывает LogEvaluation(InContext)
319 Вызывает Evaluate(InContext)
322 Перебор — for (auto& OutputVar : InContext->Outputs.VarArguments)
324   Вызывает OutputVar.Value.Var->CopyFrom(this, OutputVar.Value.Argument)
```

<a id="sym-817308"></a>

## UTG_Expression::CopyVarToExpressionArgument

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 328 · function

```
void UTG_Expression::CopyVarToExpressionArgument(const FTG_Argument & Arg,FTG_Var * InVar)
```

AST · строки 328–334

```
330 Если (InVar->CopyGeneric(this, Arg, true))
331   Завершает вызов без значения
333 Вызывает CopyVarGeneric(Arg, InVar, true)
```

<a id="sym-817309"></a>

## UTG_Expression::CopyVarFromExpressionArgument

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 336 · function

```
void UTG_Expression::CopyVarFromExpressionArgument(const FTG_Argument & Arg,FTG_Var * InVar)
```

AST · строки 336–342

```
338 Если (InVar->CopyGeneric(this, Arg, false))
339   Завершает вызов без значения
341 Вызывает CopyVarGeneric(Arg, InVar, false)
```

<a id="sym-817310"></a>

## UTG_Expression::LogEvaluation

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 344 · function

```
void UTG_Expression::LogEvaluation(FTG_EvaluationContext * InContext)
```

AST · строки 344–354

```
346 Объявляет — TArray<FTG_Id> InVarIds;
347 Перебор — for (auto& VarMapEntry : InContext->Inputs.VarArguments)
348   Вызывает InVarIds.Emplace(VarMapEntry.Value.Var.GetId())
349 Объявляет — TArray<FTG_Id> OutVarIds;
350 Перебор — for (auto& VarMapEntry : InContext->Outputs.VarArguments)
351   Вызывает OutVarIds.Emplace(VarMapEntry.Value.Var->GetId())
353 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "%-*ls %ls", UTG_Graph::LogHeaderWidth, *GetDefaultName().ToString(), *UTG_Graph::LogCall(InVarIds, OutVarIds))
```

<a id="sym-817311"></a>

## UTG_Expression::EvalExpressionCommonInputVariantType

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 357 · function

```
FTG_Variant::EType UTG_Expression::EvalExpressionCommonInputVariantType() const
```

AST · строки 357–387

```
359 Объявляет — FTG_Variant::EType Type = FTG_Variant::EType::Invalid;
360 Объявляет — const UTG_Node* ParentNode = GetParentNode();
361 Перебор — for (auto Pin : ParentNode->Pins)
363   Если (Pin->IsInput() && Pin->IsArgVariant())
365     Если (Pin->IsConnected())
368       Объявляет — UTG_Pin* OtherPin = ParentNode->GetGraph()->GetPin(Pin->GetVarId());
370       Если (OtherPin)
372         Объявляет — FTG_Variant::EType OtherType = FTG_Variant::GetTypeFromName(OtherPin->GetArgumentCPPTypeName());
373         Записывает в Type значение FTG_Variant::WhichCommonType(Type, OtherType)
375       Иначе
376         Возвращает FTG_Variant::EType::Invalid
386 Возвращает Type
```

<a id="sym-817312"></a>

## UTG_Expression::EvalExpressionCommonOutputVariantType

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression.cpp, строка 390 · function

```
FTG_Variant::EType UTG_Expression::EvalExpressionCommonOutputVariantType() const
```

Возвращает результат GetCommonInputVariantType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает GetCommonInputVariantType()
```

<a id="sym-817313"></a>

## UTG_Expression_MaterialBase::ConvertEMaterialPropertyToEDrawMaterialAttributeTarget

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 23 · function

```
EDrawMaterialAttributeTarget UTG_Expression_MaterialBase::ConvertEMaterialPropertyToEDrawMaterialAttributeTarget(EMaterialProperty InMaterialProperty)
```

AST · строки 23–76

```
25 Выбор ветви — switch (InMaterialProperty)
27   Ветка MP_EmissiveColor
28     Возвращает EDrawMaterialAttributeTarget::Emissive
29   Ветка MP_Opacity
30     Возвращает EDrawMaterialAttributeTarget::Opacity
31   Ветка MP_OpacityMask
32     Возвращает EDrawMaterialAttributeTarget::OpacityMask
33   Ветка MP_BaseColor
34     Возвращает EDrawMaterialAttributeTarget::BaseColor
35   Ветка MP_Metallic
36     Возвращает EDrawMaterialAttributeTarget::Metallic
37   Ветка MP_Specular
38     Возвращает EDrawMaterialAttributeTarget::Specular
39   Ветка MP_Roughness
40     Возвращает EDrawMaterialAttributeTarget::Roughness
41   Ветка MP_Anisotropy
42     Возвращает EDrawMaterialAttributeTarget::Anisotropy
43   Ветка MP_Normal
44     Возвращает EDrawMaterialAttributeTarget::Normal
45   Ветка MP_Tangent
46     Возвращает EDrawMaterialAttributeTarget::Tangent
48   Ветка MP_DiffuseColor
49   Ветка MP_SpecularColor
50   Ветка MP_WorldPositionOffset
51   Ветка MP_WorldDisplacement_DEPRECATED
52   Ветка MP_TessellationMultiplier_DEPRECATED
53   Ветка MP_SubsurfaceColor
54   Ветка MP_AmbientOcclusion
55   Ветка MP_Refraction
56   Ветка MP_CustomData0
57   Ветка MP_CustomData1
58   Ветка MP_CustomizedUVs0
59   Ветка MP_CustomizedUVs1
60   Ветка MP_CustomizedUVs2
61   Ветка MP_CustomizedUVs3
62   Ветка MP_CustomizedUVs4
63   Ветка MP_CustomizedUVs5
64   Ветка MP_CustomizedUVs6
65   Ветка MP_CustomizedUVs7
66   Ветка MP_PixelDepthOffset
67   Ветка MP_ShadingModel
68   Ветка MP_FrontMaterial
69   Ветка MP_SurfaceThickness
70   Ветка MP_Displacement
71   Ветка MP_MaterialAttributes
72   Ветка MP_CustomOutput
73   Ветка default
74     Возвращает EDrawMaterialAttributeTarget::Count
```

<a id="sym-817314"></a>

## UTG_Expression_MaterialBase::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 79 · function

```
bool UTG_Expression_MaterialBase::Validate(MixUpdateCyclePtr Cycle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–82

```
81 Возвращает true
```

<a id="sym-817315"></a>

## UTG_Expression_MaterialBase::SetMaterialInternal

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 84 · function

```
void UTG_Expression_MaterialBase::SetMaterialInternal(UMaterialInterface * InMaterial)
```

AST · строки 84–101

```
87 Если (!InMaterial)
89   Записывает в MaterialPermutations значение FMaterialInstanceStaticSwitchPermutationMap()
91 Иначе
93   Записывает в MaterialPermutations значение FMaterialInstanceStaticSwitchPermutationMap::Create(GetMaterial())
97 Вызывает GenerateMaterialAttributeOptions()
100 Вызывает NotifySignatureChanged()
```

<a id="sym-817316"></a>

## UTG_Expression_MaterialBase::GenerateMaterialAttributeOptions

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 103 · function

```
void UTG_Expression_MaterialBase::GenerateMaterialAttributeOptions()
```

AST · строки 103–144

```
106 Вызывает AvailableMaterialAttributeIds.Empty()
107 Вызывает AvailableMaterialAttributeNames.Empty()
109 Объявляет — static const FName AttribNames[static_cast<uint8>(EDrawMaterialAttributeTarget::Count)] = { TEXT("Base Color"), TEXT("Metallic"), TEXT("Specular"), TEXT("Roughness"), TEXT("Anisotropy"), TEXT("Emissive Color"), TEXT("Opacity"), TEXT("Opacity Mask"), TEXT("Normal"), TEXT("Tangent") };
122 Если (GetMaterial())
124   Объявляет — UMaterial* RefMaterial = GetMaterial()->GetMaterial();
125   Цикл — for (int i = MP_EmissiveColor; i < MP_MAX; ++i)
127     Объявляет — EMaterialProperty MP = EMaterialProperty(i);
128     Если (RefMaterial->IsPropertyConnected(MP))
130       Если (MP == MP_DiffuseColor && !RefMaterial->IsPropertyConnected(MP_BaseColor))
132         Записывает в MP значение MP_BaseColor
134       Объявляет — EDrawMaterialAttributeTarget Attribute = ConvertEMaterialPropertyToEDrawMaterialAttributeTarget(MP);
135       Если (Attribute != EDrawMaterialAttributeTarget::Count)
137         Вызывает AvailableMaterialAttributeIds.Add(Attribute)
138         Объявляет — FName AttributeName = AttribNames[static_cast<uint8>(Attribute)];
139         Вызывает AvailableMaterialAttributeNames.Add(AttributeName)
```

<a id="sym-817317"></a>

## UTG_Expression_MaterialBase::Initialize

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 146 · function

```
void UTG_Expression_MaterialBase::Initialize()
```

AST · строки 146–153

```
148 Если (GetMaterial() && !MaterialPermutations.IsValid())
150   Записывает в MaterialPermutations значение FMaterialInstanceStaticSwitchPermutationMap::Create(GetMaterial())
152 Вызывает GenerateMaterialAttributeOptions()
```

<a id="sym-817318"></a>

## UTG_Expression_MaterialBase::GetEvaluationMaterialInstanceConstant

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 155 · function

```
UMaterialInstanceConstant * UTG_Expression_MaterialBase::GetEvaluationMaterialInstanceConstant(FTG_EvaluationContext * InContext)
```

AST · строки 155–178

```
157 Объявляет — TArray<FStaticSwitchParameter> EvaluationCombination;
159 Объявляет — int32 ArgIndex = 0;
160 Перебор — for (auto& ArgToMatParam : ArgToMatParams)
162   Если (ArgToMatParam.MatType == EMaterialParameterType::StaticSwitch)
164     Объявляет — FStaticSwitchParameter StaticSwitchParameter(FMaterialParameterInfo(ArgToMatParam.MatParamName), ArgToMatParam.Value.AsStaticSwitch(), false, ArgToMatParam.MatParamGuid);
166     Объявляет — FTG_Var* Var = InContext->Inputs.GetVar(ArgToMatParam.ArgName);
167     Если (Var && !Var->IsEmpty())
169       Объявляет — auto ParamValue = Var->EditAs<bool>();
170       Записывает в StaticSwitchParameter.Value значение ParamValue
171       Записывает в StaticSwitchParameter.bOverride значение true
173     Вызывает EvaluationCombination.Add(StaticSwitchParameter)
177 Возвращает MaterialPermutations.GetMaterialInstance(EvaluationCombination)
```

<a id="sym-817319"></a>

## UTG_Expression_MaterialBase::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 180 · function

```
void UTG_Expression_MaterialBase::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 180–231

```
182 Вызывает Super::Evaluate(InContext)
186 Записывает в TiledMode значение true
188 Записывает в Output значение TextureHelper::GetBlack()
189 Если (GetMaterial())
191   Объявляет — UTG_Node* Node = GetParentNode();
194   Объявляет — FString AssetName = GetMaterial()->GetName();
195   Объявляет — UMaterialInstanceConstant* MIC = GetEvaluationMaterialInstanceConstant(InContext);
197   Цикл — for (int32 i = 0; i < AvailableMaterialAttributeIds.Num(); ++i)
199     Объявляет — bool IsDefaultOutput = GetRenderedAttributeId() == AvailableMaterialAttributeIds[i];
200     Если (IsDefaultOutput || Node->GetPin(MatAttributesOutputArgNames[i])->IsConnected())
202       Объявляет — const auto RenderMaterial = std::make_shared<RenderMaterial_BP>(AssetName, MIC, GetNumVirtualTextureWarmupFrames());
203       Объявляет — TiledBlobPtr Result = TextureHelper::GetBlack();
204       Записывает в Result значение CreateRenderMaterialJob(InContext, RenderMaterial, Output.GetBufferDescriptor(), AvailableMaterialAttributeIds[i])
205       Записывает в Outputs[i] значение Result
207       Если (IsDefaultOutput)
209         Записывает в Output значение Result
213       Объявляет — FTG_Var* OutVar = InContext->Outputs.GetVar(MatAttributesOutputArgNames[i]);
214       Если (OutVar)
216         Записывает в OutVar->EditAs<FTG_Texture>() значение Result
219     Иначе
222       Объявляет — FTG_Var* OutVar = InContext->Outputs.GetVar(MatAttributesOutputArgNames[i]);
223       Если (OutVar)
225         Записывает в OutVar->EditAs<FTG_Texture>() значение TextureHelper::GetBlack()
```

<a id="sym-817320"></a>

## UTG_Expression_MaterialBase::CreateRenderMaterialJob

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 233 · function

```
TiledBlobPtr UTG_Expression_MaterialBase::CreateRenderMaterialJob(FTG_EvaluationContext * InContext,const FString & InName,const FString & InMaterialPath,const BufferDescriptor & InDescriptor,EDrawMaterialAttributeTarget InDrawMaterialAttributeTarget)
```

AST · строки 233–237

```
235 Объявляет — const RenderMaterial_BPPtr RenderMaterial = TextureGraphEngine::GetMaterialManager()->CreateMaterial_BP(InName, InMaterialPath, GetNumVirtualTextureWarmupFrames());
236 Возвращает CreateRenderMaterialJob(InContext, RenderMaterial, InDescriptor, InDrawMaterialAttributeTarget)
```

<a id="sym-817321"></a>

## UTG_Expression_MaterialBase::CreateRenderMaterialJob

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 239 · function

```
TiledBlobPtr UTG_Expression_MaterialBase::CreateRenderMaterialJob(FTG_EvaluationContext * InContext,const RenderMaterial_BPPtr & InRenderMaterial,const BufferDescriptor & InDescriptor,EDrawMaterialAttributeTarget InDrawMaterialAttributeTarget)
```

AST · строки 239–313

```
242 Записывает в TiledMode значение true
244 Вызывает check(InRenderMaterial)
245 Вызывает InRenderMaterial->Instance()->EnsureIsComplete()
246 Вызывает InRenderMaterial->Instance()->SetForceMipLevelsToBeResident(true, true, -1)
248 Объявляет — TArray<UTexture*> ReferencedTextures;
250 Вызывает InRenderMaterial->Instance()->GetUsedTextures(ReferencedTextures, GetCurrentMaterialQualityLevelChecked())
252 Цикл — for (int32 i = 0; i < ReferencedTextures.Num(); ++i)
254   Объявляет — UTexture* ReferencedTexture = Cast<UTexture>(ReferencedTextures[i]);
256   Если (ReferencedTexture)
258     Вызывает ReferencedTexture->SetForceMipLevelsToBeResident(30)
259     Вызывает ReferencedTexture->WaitForStreaming()
261     Ветка препроцессора — #if WITH_EDITOR
262       Объявляет — const bool IsCompiling = FTextureCompilingManager::Get().IsCompilingTexture(ReferencedTexture);
263       Вызывает checkSlow(!IsCompiling)
268 Объявляет — JobUPtr MaterialJob = std::make_unique<Job>(InContext->Cycle->GetMix(), InContext->TargetId, std::static_pointer_cast<BlobTransform>(InRenderMaterial), GetParentNode());
270 Объявляет — FLinearColor PSControl;
271 Записывает в PSControl.R значение (int32)InDrawMaterialAttributeTarget
272 Записывает в PSControl.G значение (int32)EDrawMaterialAttributeTarget::Count
273 Записывает в PSControl.B значение 0.0
274 Записывает в PSControl.A значение 0.0
276 Объявляет — FTileInfo tileInfo;
278 Вызывает MaterialJob->AddArg(ARG_STRING(InRenderMaterial->GetMaterial()->GetPathName(), "Material"))
279 Вызывает MaterialJob->AddArg(ARG_VECTOR(PSControl, "PSControl"))
280 Вызывает MaterialJob->AddArg(std::make_shared<JobArg_TileInfo>(tileInfo, "TileInfo"))
281 Вызывает MaterialJob->AddArg(std::make_shared<JobArg_ForceTiling>())
282 Вызывает MaterialJob->AddArg(ARG_INT(GetNumVirtualTextureWarmupFrames(), "NumVirtualTextureWarmupFrames"))
284 Объявляет — BufferDescriptor Desc = InDescriptor;
286 Если (Desc.IsAuto())
287   Записывает в Desc.Format значение BufferFormat::Byte
289 Если (Desc.ItemsPerPoint <= 0)
290   Записывает в Desc.ItemsPerPoint значение 4
292 Записывает в Desc.DefaultValue значение FLinearColor::Black
294 Вызывает LinkMaterialParameters(InContext, MaterialJob, GetMaterial(), Desc)
296 Объявляет — const TiledBlob_PromisePtr MaterialResult = std::static_pointer_cast<TiledBlob_Promise>(MaterialJob->InitResult(InRenderMaterial->GetName(), &Desc));
297 Вызывает MaterialJob->AddArg(WithUnbounded(ARG_BOOL(TiledMode, "TiledMode")))
298 Вызывает MaterialJob->SetTiled(TiledMode)
301 Вызывает InContext->Cycle->AddJob(InContext->TargetId, std::move(MaterialJob))
303 Если (TiledMode)
305   Возвращает MaterialResult
307 Иначе
309   Вызывает MaterialResult->MakeSingleBlob()
310   Возвращает T_SplitToTiles::Create(InContext->Cycle, InContext->TargetId, MaterialResult)
```

<a id="sym-817322"></a>

## UTG_Expression_MaterialBase::LinkMaterialParameters

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 315 · function

```
void UTG_Expression_MaterialBase::LinkMaterialParameters(FTG_EvaluationContext * InContext,JobUPtr & InMaterialJob,const UMaterialInterface * InMaterial,BufferDescriptor InDescriptor)
```

AST · строки 315–392

```
317 Если (InMaterialJob)
319   Объявляет — int32 ArgIndex = 0;
320   Перебор — for (auto& ArgToMatParam : ArgToMatParams)
322     Объявляет — FTG_Var* Var = InContext->Inputs.GetVar(ArgToMatParam.ArgName);
323     Если (Var && !Var->IsEmpty())
325       Выбор ветви — switch (ArgToMatParam.MatType)
327         Ветка EMaterialParameterType::Scalar
329           Объявляет — const FTG_Argument* VarArgument = InContext->Inputs.GetVarArgument(ArgToMatParam.ArgName);
330           Объявляет — FName CPPType = VarArgument->GetCPPTypeName();
331           Объявляет — float ParamValue;
332           Если (CPPType == TEXT("int32"))
334             Записывает в ParamValue значение Var->GetAs<int32>()
336           Иначе
336             Если (CPPType == TEXT("uint32"))
338               Записывает в ParamValue значение Var->GetAs<uint32>()
340             Иначе
342               Записывает в ParamValue значение Var->GetAs<float>()
345           Вызывает InMaterialJob->AddArg(ARG_FLOAT(ParamValue, TCHAR_TO_UTF8(*ArgToMatParam.MatParamName.ToString())))
347           Выходит из ближайшего цикла или switch — break;
348         Ветка EMaterialParameterType::Vector
350           Объявляет — auto ParamValue = Var->EditAs<FLinearColor>();
351           Вызывает InMaterialJob->AddArg(ARG_VECTOR(ParamValue, TCHAR_TO_UTF8(*ArgToMatParam.MatParamName.ToString())))
353           Выходит из ближайшего цикла или switch — break;
354         Ветка EMaterialParameterType::DoubleVector
361           Выходит из ближайшего цикла или switch — break;
362         Ветка EMaterialParameterType::Texture
364           Объявляет — FTG_Texture& ParamValue = Var->EditAs<FTG_Texture>();
368           Если (ParamValue.RasterBlob)
370             Объявляет — auto CombinedBlob = T_CombineTiledBlob::Create(InContext->Cycle, ParamValue.GetBufferDescriptor(), 0, ParamValue.RasterBlob);
372             Объявляет — auto ArgBlob = ARG_BLOB(CombinedBlob, TCHAR_TO_UTF8(*ArgToMatParam.MatParamName.ToString()));
374             Вызывает ArgBlob->SetHandleTiles(TiledMode)
376             Вызывает InMaterialJob->AddArg(ArgBlob)
379           Выходит из ближайшего цикла или switch — break;
380         Ветка EMaterialParameterType::StaticSwitch
383           Выходит из ближайшего цикла или switch — break;
384         Ветка default
385           Выходит из ближайшего цикла или switch — break;
389     Операция — ArgIndex++
```

<a id="sym-817323"></a>

## UTG_Expression_MaterialBase::CPPTypeNameFromMaterialParamType

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 394 · function

```
FName UTG_Expression_MaterialBase::CPPTypeNameFromMaterialParamType(EMaterialParameterType InMatType)
```

AST · строки 394–411

```
396 Выбор ветви — switch (InMatType)
398   Ветка EMaterialParameterType::Scalar
399     Возвращает TEXT("float")
400   Ветка EMaterialParameterType::Vector
401     Возвращает TEXT("FLinearColor")
402   Ветка EMaterialParameterType::DoubleVector
403     Возвращает TEXT("FVector4")
404   Ветка EMaterialParameterType::Texture
405     Возвращает TEXT("FTG_Texture")
406   Ветка EMaterialParameterType::StaticSwitch
407     Возвращает TEXT("bool")
408   Ветка default
409     Возвращает FName()
```

<a id="sym-817324"></a>

## UTG_Expression_MaterialBase::AddSignatureParam

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 413 · function

```
void UTG_Expression_MaterialBase::AddSignatureParam(const TArray<FMaterialParameterInfo> & OutParameterInfo,const TArray<FGuid> & OutGuids,EMaterialParameterType MatParamType,FTG_Signature::FInit & SignatureInit) const
```

AST · строки 413–453

```
416 Цикл — for (int i = 0; i < OutParameterInfo.Num(); ++i)
418   Объявляет — const FMaterialParameterInfo& MatParam = OutParameterInfo[i];
419   Объявляет — const FGuid& Guid = OutGuids[i];
421   Объявляет — TMap<FName, FString> MetaDataMap;
422   Ветка препроцессора — #if WITH_EDITOR
423     Если (MatParamType == EMaterialParameterType::Scalar)
426       Объявляет — float MinValue, MaxValue;
427       Если (GetMaterial()->GetScalarParameterSliderMinMax(MatParam.Name, MinValue, MaxValue))
429         Вызывает MetaDataMap.Add("MinValue", FString::SanitizeFloat(MinValue))
430         Вызывает MetaDataMap.Add("MaxValue", FString::SanitizeFloat(MaxValue))
437   Объявляет — TArray<FName> ArgNames = TG_MakeArrayOfArgumentNames(SignatureInit.Arguments);
438   Объявляет — FName ArgName = TG_MakeNameUniqueInCollection(MatParam.Name, ArgNames);
441   Объявляет — FTG_Argument Arg{ ArgName, CPPTypeNameFromMaterialParamType(MatParamType), {ETG_Access::In}, MetaDataMap};
443   Вызывает Arg.SetPersistentSelfVar()
444   Вызывает SignatureInit.Arguments.Add(Arg)
447   Объявляет — FMaterialParameterMetadata MatParamMetadata;
448   Вызывает GetMaterial()->GetParameterValue(MatParamType, MatParam, MatParamMetadata)
451   Вызывает ArgToMatParams.Add({ ArgName, MatParam.Name, Guid, MatParamType, MatParamMetadata.Value})
```

<a id="sym-817325"></a>

## UTG_Expression_MaterialBase::BuildSignatureDynamically

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 455 · function

```
FTG_SignaturePtr UTG_Expression_MaterialBase::BuildSignatureDynamically() const
```

AST · строки 455–515

```
457 Объявляет — FTG_Signature::FInit SignatureInit = GetSignatureInitArgsFromClass();
461 Вызывает ArgToMatParams.Empty()
464 Если (GetMaterial())
466   Объявляет — TArray<FMaterialParameterInfo> OutParameterInfo;
467   Объявляет — TArray<FGuid> OutParameterIds;
469   Вызывает GetMaterial()->GetAllScalarParameterInfo(OutParameterInfo, OutParameterIds)
470   Вызывает AddSignatureParam(OutParameterInfo, OutParameterIds, EMaterialParameterType::Scalar, SignatureInit)
472   Вызывает GetMaterial()->GetAllVectorParameterInfo(OutParameterInfo, OutParameterIds)
473   Вызывает AddSignatureParam(OutParameterInfo, OutParameterIds, EMaterialParameterType::Vector, SignatureInit)
480   Вызывает GetMaterial()->GetAllTextureParameterInfo(OutParameterInfo, OutParameterIds)
481   Вызывает AddSignatureParam(OutParameterInfo, OutParameterIds, EMaterialParameterType::Texture, SignatureInit)
483   Ветка препроцессора — #if WITH_EDITORONLY_DATA
484     Вызывает GetMaterial()->GetAllStaticSwitchParameterInfo(OutParameterInfo, OutParameterIds)
485     Вызывает AddSignatureParam(OutParameterInfo, OutParameterIds, EMaterialParameterType::StaticSwitch, SignatureInit)
492   Объявляет — TArray<FName> ArgNames = TG_MakeArrayOfArgumentNames(SignatureInit.Arguments);
493   Вызывает MatAttributesOutputArgNames.Empty()
495   Вызывает Outputs.Empty(AvailableMaterialAttributeNames.Num())
496   Цикл — for (int32 Index = 0; Index < AvailableMaterialAttributeNames.Num(); ++Index)
498     Объявляет — FName ArgName = TG_MakeNameUniqueInCollection(AvailableMaterialAttributeNames[Index], ArgNames);
499     Вызывает ArgNames.Add(ArgName)
500     Вызывает MatAttributesOutputArgNames.Add(ArgName)
502     Объявляет — TMap<FName, FString> MetaDataMap;
503     Вызывает MetaDataMap.Add(TEXT("Alias"), AvailableMaterialAttributeNames[Index].ToString())
506     Объявляет — FTG_Argument Arg{ ArgName, TEXT("FTG_Texture"), {ETG_Access::Out}, MetaDataMap };
508     Вызывает SignatureInit.Arguments.Add(Arg)
510     Вызывает Outputs.Add(FTG_Texture())
514 Возвращает MakeShared<FTG_Signature>(SignatureInit)
```

<a id="sym-817326"></a>

## UTG_Expression_MaterialBase::CopyVarGeneric

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_MaterialBase.cpp, строка 518 · function

```
void UTG_Expression_MaterialBase::CopyVarGeneric(const FTG_Argument & Arg,FTG_Var * InVar,bool CopyVarToArg)
```

AST · строки 518–575

```
520 Объявляет — FArgToMaterialParamInfo* ArgToMatParam = ArgToMatParams.FindByKey(Arg.Name);
521 Если (ArgToMatParam)
523   Выбор ветви — switch (ArgToMatParam->MatType)
525     Ветка EMaterialParameterType::Scalar
527       Если (CopyVarToArg)
529         Записывает в ArgToMatParam->Value значение FMaterialParameterValue(InVar->GetAs<float>())
531       Иначе
533         Записывает в InVar->EditAs<float>() значение ArgToMatParam->Value.AsScalar()
536       Выходит из ближайшего цикла или switch — break;
537     Ветка EMaterialParameterType::Vector
539       Если (CopyVarToArg)
541         Записывает в ArgToMatParam->Value значение FMaterialParameterValue(InVar->GetAs<FLinearColor>())
543       Иначе
545         Записывает в InVar->EditAs<FLinearColor>() значение ArgToMatParam->Value.AsLinearColor()
548       Выходит из ближайшего цикла или switch — break;
549     Ветка EMaterialParameterType::DoubleVector
553       Выходит из ближайшего цикла или switch — break;
554     Ветка EMaterialParameterType::Texture
558       Выходит из ближайшего цикла или switch — break;
559     Ветка EMaterialParameterType::StaticSwitch
561       Если (CopyVarToArg)
563         Записывает в ArgToMatParam->Value значение FMaterialParameterValue(InVar->GetAs<bool>())
565       Иначе
567         Записывает в InVar->EditAs<bool>() значение ArgToMatParam->Value.AsStaticSwitch()
570       Выходит из ближайшего цикла или switch — break;
571     Ветка default
572       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817327"></a>

## UTG_Expression_Variant::EvaluateScalar

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_Variant.cpp, строка 9 · function

```
float UTG_Expression_Variant::EvaluateScalar(FTG_EvaluationContext * InContext)
```

AST · строки 9–27

```
11 Объявляет — std::vector<FTG_Variant> Args = GetEvaluateArgs();
13 Если (!Args.empty())
15   Объявляет — std::vector<float> ArgsFloat(Args.size());
17   Цикл — for (size_t ArgIndex = 0; ArgIndex < Args.size(); ArgIndex++)
19     Объявляет — FTG_Variant& Arg = Args[ArgIndex];
20     Записывает в ArgsFloat[ArgIndex] значение Arg.GetScalar()
23   Возвращает EvaluateScalar_WithValue(InContext, (float*)&ArgsFloat[0], ArgsFloat.size())
26 Возвращает EvaluateScalar_WithValue(InContext, nullptr, 0)
```

<a id="sym-817328"></a>

## UTG_Expression_Variant::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_Variant.cpp, строка 29 · function

```
FVector4f UTG_Expression_Variant::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const InputVector,size_t Count)
```

AST · строки 29–65

```
31 Вызывает check(InputVector)
34 Если (Count == 1)
36   Возвращает FVector4f{ EvaluateScalar_WithValue(InContext, reinterpret_cast<const float* const>(&InputVector->X), 1), EvaluateScalar_WithValue(InContext, reinterpret_cast<const float* const>(&InputVector->Y), 1), EvaluateScalar_WithValue(InContext, reinterpret_cast<const float* const>(&InputVector->Z), 1), EvaluateScalar_WithValue(InContext, reinterpret_cast<const float* const>(&InputVector->W), 1) }
46 Объявляет — const float* const InputVectorPtr = reinterpret_cast<const float* const>(InputVector);
47 Объявляет — FVector4f OutputVector;
48 Объявляет — float* OutputVectorPtr = reinterpret_cast<float*>(&OutputVector);
49 Объявляет — static const size_t MaxComponents = 4;
52 Цикл — for (size_t ComponentIndex = 0; ComponentIndex < MaxComponents; ComponentIndex++)
54   Объявляет — std::vector<float> ScalarInput(Count);
55   Цикл — for (size_t InputIndex = 0; InputIndex < Count; InputIndex++)
57     Записывает в ScalarInput[InputIndex] значение (float)(*(InputVectorPtr + InputIndex * MaxComponents + ComponentIndex))
60   Объявляет — float ComponentValue = EvaluateScalar_WithValue(InContext, (float*)(&ScalarInput[0]), Count);
61   Записывает в OutputVectorPtr[ComponentIndex] значение ComponentValue
64 Возвращает OutputVector
```

<a id="sym-817329"></a>

## UTG_Expression_Variant::EvaluateVector

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_Variant.cpp, строка 67 · function

```
FVector4f UTG_Expression_Variant::EvaluateVector(FTG_EvaluationContext * InContext)
```

AST · строки 67–85

```
69 Объявляет — std::vector<FTG_Variant> Args = GetEvaluateArgs();
71 Если (!Args.empty())
73   Объявляет — std::vector<FVector4f> ArgsVector(Args.size());
75   Цикл — for (size_t ArgIndex = 0; ArgIndex < Args.size(); ArgIndex++)
77     Объявляет — FTG_Variant& Arg = Args[ArgIndex];
78     Записывает в ArgsVector[ArgIndex] значение Arg.GetVector()
81   Возвращает EvaluateVector_WithValue(InContext, (FVector4f*)&ArgsVector[0], ArgsVector.size())
84 Возвращает EvaluateVector_WithValue(InContext, nullptr, 0)
```

<a id="sym-817330"></a>

## UTG_Expression_Variant::EvaluateColor

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_Variant.cpp, строка 87 · function

```
FLinearColor UTG_Expression_Variant::EvaluateColor(FTG_EvaluationContext * InContext)
```

AST · строки 87–92

```
90 Объявляет — FVector4f Vec = EvaluateVector(InContext);
91 Возвращает FLinearColor((float)Vec.X, (float)Vec.Y, (float)Vec.Z, (float)Vec.W)
```

<a id="sym-817331"></a>

## UTG_Expression_Variant::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/TG_Expression_Variant.cpp, строка 94 · function

```
void UTG_Expression_Variant::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 94–127

```
96 Вызывает Super::Evaluate(InContext)
98 Объявляет — FTG_Variant::EType VariantType = GetCommonInputVariantType();
100 Выбор ветви — switch (VariantType)
102   Ветка FTG_Variant::EType::Scalar
103     Записывает в Output.EditScalar() значение EvaluateScalar(InContext)
104     Выходит из ближайшего цикла или switch — break;
105   Ветка FTG_Variant::EType::Color
107     Записывает в Output.EditColor() значение EvaluateColor(InContext)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка FTG_Variant::EType::Vector
112     Записывает в Output.EditVector() значение EvaluateVector(InContext)
113     Выходит из ближайшего цикла или switch — break;
115   Ветка FTG_Variant::EType::Texture
117     Записывает в Output.EditTexture().Descriptor значение BaseOutputSettings
118     Записывает в Output.EditTexture() значение EvaluateTexture(InContext).RasterBlob
119     Выходит из ближайшего цикла или switch — break;
121   Ветка default
123     Записывает в Output.EditScalar() значение 0.0f
124     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817332"></a>

## UTG_Expression_MaterialID::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Utilities/TG_Expression_MaterialID.cpp, строка 11 · function

```
void UTG_Expression_MaterialID::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 11–36

```
13 Вызывает Super::Evaluate(InContext)
15 Если (MaterialIDMap)
17   Вызывает T_ExtractMaterialIds::Create(InContext->Cycle, MaterialIDMap, MaterialIDInfoCollection, MaterialIDMaskInfos, ActiveColorsCount, InContext->TargetId)
19   Если (ActiveColorsCount > 0)
22     Записывает в Output значение T_MaterialIDMask::Create(InContext->Cycle, MaterialIDMap, ActiveColors, ActiveColorsCount, Output.GetBufferDescriptor(), InContext->TargetId)
24   Иначе
26     Записывает в Output значение TextureHelper::GetBlack()
29 Иначе
31   Записывает в Output значение TextureHelper::GetBlack()
32   Вызывает MaterialIDInfoCollection.Infos.Empty()
33   Вызывает MaterialIDMaskInfos.Empty()
34   Записывает в ActiveColorsCount значение 0
```

<a id="sym-817333"></a>

## UTG_Expression_MaterialID::Initialize

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Utilities/TG_Expression_MaterialID.cpp, строка 38 · function

```
void UTG_Expression_MaterialID::Initialize()
```

Передаёт управление UpdateActiveColors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает UpdateActiveColors()
```

<a id="sym-817334"></a>

## UTG_Expression_MaterialID::UpdateActiveColors

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Utilities/TG_Expression_MaterialID.cpp, строка 43 · function

```
void UTG_Expression_MaterialID::UpdateActiveColors()
```

AST · строки 43–71

```
45 Вызывает Modify()
47 Вызывает ActiveColors.Empty()
49 Вызывает ActiveColors.SetNum(128)
51 Перебор — for(FLinearColor& Color : ActiveColors)
53   Записывает в Color значение FLinearColor::Black
56 Записывает в ActiveColorsCount значение 0
58 Перебор — for(const FMaterialIDMaskInfo MaskInfo : MaterialIDMaskInfos)
60   Если (MaskInfo.bIsEnabled)
62     Объявляет — FLinearColor FoundColor = FLinearColor::Black;
64     Если (MaterialIDInfoCollection.GetColor(MaskInfo.MaterialIdReferenceId, FoundColor))
66       Записывает в ActiveColors[ActiveColorsCount] значение FoundColor
67       Операция — ActiveColorsCount++
```

<a id="sym-817335"></a>

## UTG_Expression_MaterialID::SetMaterialIdMask

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Utilities/TG_Expression_MaterialID.cpp, строка 73 · function

```
void UTG_Expression_MaterialID::SetMaterialIdMask(int32 Id,bool bEnable)
```

AST · строки 73–92

```
75 Если (Id >= 0 && Id < MaterialIDMaskInfos.Num())
77   Записывает в MaterialIDMaskInfos[Id].bIsEnabled значение bEnable
80 Ветка препроцессора — #if WITH_EDITOR
82   Объявляет — const auto SourcePin = GetParentNode()->GetPin("MaterialIDMaskInfos");
84   Вызывает check(SourcePin)
86   Если (SourcePin)
88     Объявляет — auto Property = SourcePin->GetExpressionProperty();
89     Вызывает PropertyChangeTriggered(Property, EPropertyChangeType::ValueSet)
```

<a id="sym-817336"></a>

## UTG_Expression_MaterialID::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Utilities/TG_Expression_MaterialID.cpp, строка 95 · function

```
void UTG_Expression_MaterialID::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 95–105

```
97 Объявляет — const FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != NULL) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
99 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UTG_Expression_MaterialID, MaterialIDMaskInfos))
101   Вызывает UpdateActiveColors()
104 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-817337"></a>

## UTG_Expression_Utils_MakeVector4::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Utilities/TG_Expression_Utils.cpp, строка 61 · function

```
void UTG_Expression_Utils_MakeVector4::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 61–64

```
63 Записывает в Output значение FVector4f(X, Y, Z, W)
```

<a id="sym-817338"></a>

## UTG_Expression_Utils_Resize::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/Expressions/Utilities/TG_Expression_Utils.cpp, строка 67 · function

```
void UTG_Expression_Utils_Resize::Evaluate(FTG_EvaluationContext * InContext)
```

AST · строки 67–84

```
69 Если (!Input)
71   Записывает в Output значение FTG_Texture::GetBlack()
72   Завершает вызов без значения
75 Объявляет — CombineSettings Settings { .bFixed = false, .bMaintainAspectRatio = bMaintainAspectRatio, .BackgroundColor = BackgroundColor };
82 Объявляет — TiledBlobPtr CombinedResult = T_CombineTiledBlob::Create(InContext->Cycle, Output.Descriptor, InContext->TargetId, Input, nullptr, &Settings);
83 Записывает в Output значение T_SplitToTiles::Create(InContext->Cycle, InContext->TargetId, CombinedResult)
```

<a id="sym-817339"></a>

## UTG_Graph::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 17 · function

```
void UTG_Graph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление UE_LOGF с аргументами LogTextureGraph, VeryVerbose, "UTG_Graph::PostEditChangeProperty.". Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "UTG_Graph::PostEditChangeProperty.")
```

<a id="sym-817340"></a>

## UTG_Graph::Modify

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 22 · function

```
bool UTG_Graph::Modify(bool bAlwaysMarkDirty)
```

AST · строки 22–30

```
26 Записывает в bIsGraphTraversalDirty значение true
27 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "UTG_Graph::Modify: Graph Modified.")
29 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-817341"></a>

## UTG_Graph::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 33 · function

```
void UTG_Graph::PostEditUndo()
```

AST · строки 33–37

```
35 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "UTG_Graph::PostEditUndo.")
36 Вызывает UObject::PostEditUndo()
```

<a id="sym-817342"></a>

## UTG_Graph::Reset

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 40 · function

```
void UTG_Graph::Reset()
```

AST · строки 40–47

```
42 Вызывает Nodes.Empty()
43 Вызывает Params.Empty()
46 Записывает в bIsGraphTraversalDirty значение true
```

<a id="sym-817343"></a>

## UTG_Graph::Construct

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 49 · function

```
void UTG_Graph::Construct(FString InName)
```

AST · строки 49–54

```
51 Записывает в Name значение InName
52 Вызывает Reset()
```

<a id="sym-817344"></a>

## UTG_Graph::Serialize

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 56 · function

```
void UTG_Graph::Serialize(FArchive & Ar)
```

AST · строки 56–66

```
58 Вызывает Super::Serialize(Ar)
59 Вызывает Ar.UsingCustomVersion(FTG_CustomVersion::GUID)
61 Объявляет — int32 Version = Ar.CustomVer(FTG_CustomVersion::GUID);
63 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "  %ls Graph: %ls", (Ar.IsSaving() ? TEXT("Saved") : TEXT("Loaded")), *Name)
```

<a id="sym-817345"></a>

## UTG_Graph::PostLoad

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 68 · function

```
void UTG_Graph::PostLoad()
```

AST · строки 68–128

```
70 Вызывает Super::PostLoad()
72 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "  PostLoad Graph: %ls", *Name)
77 Вызывает SetFlags(RF_Transactional)
79 Объявляет — TArray<uint32> NodeRequiringRemap;
81 Цикл — for (uint32 i = 0; i < (uint32)Nodes.Num(); ++i)
83   Объявляет — auto Node = Nodes[i];
84   Если (Node)
86     Вызывает Node->Initialize(FTG_Id(i))
89     Объявляет — bool PinsMatchSignature = Node->CheckPinSignatureAgainstExpression();
90     Если (!PinsMatchSignature)
92       Вызывает NodeRequiringRemap.Add(i)
93       Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "Node %ls serialized signature is different from expression", *Node->GetId().ToString())
94       Вызывает Node->WarningStack.Add(FName(FString::Printf(TEXT("Node %s serialized signature is different from expression's signature, pins are regenerated"), *Node->GetId().ToString())))
97     Объявляет — int16 j = 0;
98     Перебор — for (auto Pin : Node->Pins)
100       Объявляет — FTG_Id PinId(i, j);
102       Вызывает Pin->InitSelfVar()
105       Вызывает Node->ValidateGenerateConformer(Pin)
108       Если (Pin->IsParam())
109         Вызывает Params.Emplace(Pin->GetAliasName(), Pin->GetId())
111       Операция — ++j
117 Если (!NodeRequiringRemap.IsEmpty())
119   Вызывает Modify()
120   Перебор — for (auto NodeIdx : NodeRequiringRemap)
122     Объявляет — auto Node = Nodes[NodeIdx];
124     Вызывает Node->Signature.Reset()
125     Вызывает RegenerateNode(Node)
```

<a id="sym-817346"></a>

## UTG_Graph::PreSave

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 130 · function

```
void UTG_Graph::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 130–134

```
132 Вызывает Super::PreSave(SaveContext)
133 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "  PreSave Graph: %ls", *Name)
```

<a id="sym-817347"></a>

## UTG_Graph::SetupNode

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 137 · function

```
void UTG_Graph::SetupNode(UTG_Node * Node)
```

AST · строки 137–153

```
141 Вызывает Modify()
144 Вызывает Node->Initialize(FTG_Id(Nodes.Num()))
147 Вызывает AllocateNodePins(Node)
150 Вызывает Nodes.Emplace(Node)
152 Вызывает OnNodeAdded(Node)
```

<a id="sym-817348"></a>

## UTG_Graph::RegenerateNode

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 156 · function

```
void UTG_Graph::RegenerateNode(UTG_Node * InNode)
```

AST · строки 156–291

```
160 Вызывает InNode->Modify()
161 Вызывает Modify()
163 Объявляет — FTG_SignaturePtr OldSignature = InNode->Signature;
165 Если (!OldSignature)
166   Записывает в OldSignature значение MakeShared<FTG_Signature>(FTG_Signature::FInit{ "", InNode->GetPinArguments()})
168 Объявляет — FTG_SignaturePtr NewSignature = InNode->GetExpression()->GetSignature();
171 Объявляет — FTG_Indices NewIdxToOld = FTG_Signature::GenerateMappingArgIdxTable((*OldSignature), (*NewSignature));
175 Объявляет — TArray<FName> EditedAliasNames;
176 Цикл — for (int32 i = 0; i < InNode->Pins.Num(); ++i)
178   Объявляет — FName EditedAlias = InNode->Pins[i]->HasAliasName() ? InNode->Pins[i]->GetAliasName() : NAME_None;
179   Вызывает EditedAliasNames.Add(EditedAlias)
184 Объявляет — FTG_Index InNodeIdx = InNode->GetId().NodeIdx();
185 Объявляет — TArray<TObjectPtr<UTG_Pin>> NewPinArray;
187 Цикл — for (int32 i = 0; i < NewIdxToOld.Num(); ++i)
189   Объявляет — FTG_Index OldIdx = NewIdxToOld[i];
191   Если ((OldIdx != FTG_Id::INVALID_INDEX) && (OldIdx < InNode->Pins.Num()))
194     Объявляет — TObjectPtr<UTG_Pin> ReusedPin = InNode->Pins[OldIdx];
197     Если (ReusedPin->IsParam())
198       Вызывает Params.Remove(ReusedPin->GetAliasName())
201     Вызывает ReusedPin->ResetSelfVarDefault()
204     Если (ReusedPin && (i != OldIdx))
207       Объявляет — FTG_Id NewId(InNode->GetId().NodeIdx(), i);
208       Вызывает ReusedPin->RemapId(NewId)
209       Вызывает ReusedPin->InitSelfVar()
210       Перебор — for (FTG_Id Edge : ReusedPin->GetEdges())
212         Вызывает GetPin(Edge)->RemapEdgeId(FTG_Id(InNodeIdx, OldIdx), NewId)
217     Записывает в InNode->Pins[OldIdx] значение nullptr
218     Вызывает NewPinArray.Add(ReusedPin)
220   Иначе
222     Вызывает NewPinArray.Add(nullptr)
227 Цикл — for (int32 i = 0; i < InNode->Pins.Num(); ++i)
230   Объявляет — UTG_Pin* Pin = InNode->Pins[i].Get();
232   Если (Pin && IsValidPin(Pin->GetId()))
234     Вызывает KillPin(Pin->GetId())
239 Вызывает InNode->Pins.Empty()
242 Вызывает InNode->Initialize(InNode->GetId())
245 Записывает в InNode->Pins значение NewPinArray
247 Объявляет — bool bHasVariant = false;
248 Цикл — for (int32 i = 0; i < InNode->Pins.Num(); ++i)
251   Если (!InNode->Pins[i])
253     Объявляет — auto& Arg = NewSignature->GetArgument(i);
254     Вызывает AllocatePin(InNode, Arg, i)
256     Если (i >= 0 && i < EditedAliasNames.Num())
259       Объявляет — FName EditedAlias = EditedAliasNames[i];
260       Если (!EditedAlias.IsNone())
262         Вызывает InNode->Pins[i]->SetAliasName(EditedAlias)
267   Иначе
269     Объявляет — auto Pin = InNode->Pins[i];
270     Вызывает Pin->Modify()
271     Записывает в Pin->Argument.ArgumentType значение NewSignature->GetArgument(i).ArgumentType
274     Если (Pin->IsParam())
276       Вызывает Params.Emplace(Pin->GetAliasName(), Pin->GetId())
279   Обновляет bHasVariant операцией |= с InNode->Pins[i]->IsArgVariant()
283 Если (bHasVariant)
285   Вызывает InNode->GetExpression()->ResetCommonInputVariantType()
290 Вызывает InNode->GetExpression()->SetTitleName(InNode->GetExpression()->GetTitleName())
```

<a id="sym-817349"></a>

## UTG_Graph::AllocateNodePins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 293 · function

```
void UTG_Graph::AllocateNodePins(UTG_Node * Node)
```

AST · строки 293–302

```
296 Перебор — for (auto& Arg : Node->GetSignature().GetInArguments())
297   Вызывает AllocatePin(Node, Arg)
298 Перебор — for (auto& Arg : Node->GetSignature().GetOutArguments())
299   Вызывает AllocatePin(Node, Arg)
300 Перебор — for (auto& Arg : Node->GetSignature().GetPrivateArguments())
301   Вызывает AllocatePin(Node, Arg)
```

<a id="sym-817350"></a>

## UTG_Graph::KillNodePins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 304 · function

```
void UTG_Graph::KillNodePins(UTG_Node * InNode)
```

AST · строки 304–311

```
307 Перебор — for (auto pin : InNode->Pins)
308   Вызывает KillPin(pin->GetId())
310 Вызывает InNode->Pins.Empty()
```

<a id="sym-817351"></a>

## UTG_Graph::AllocatePin

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 314 · function

```
FTG_Id UTG_Graph::AllocatePin(UTG_Node * Node,const FTG_Argument & Arg,int32 InPinIdx)
```

AST · строки 314–345

```
316 Вызывает check(Node)
317 Объявляет — int32 PinIdx = (InPinIdx < 0 ? Node->Pins.Num() : InPinIdx);
319 Объявляет — FTG_Id PinId(Node->GetId().NodeIdx(), (int16)PinIdx);
321 Объявляет — UTG_Pin* NewPin = NewObject<UTG_Pin>(Node, UTG_Pin::StaticClass(), NAME_None, RF_Transactional);
322 Вызывает NewPin->Construct(PinId, Arg)
324 Если (InPinIdx < 0)
325   Вызывает Node->Pins.Emplace(NewPin)
326 Иначе
327   Записывает в Node->Pins[PinIdx] значение NewPin
332 Записывает в NewPin->AliasName значение Node->ValidateGeneratePinAliasName(NewPin->AliasName, PinId)
335 Вызывает Node->ValidateGenerateConformer(NewPin)
338 Если (Arg.IsParam())
340   Объявляет — FName ParamName = Node->Pins[PinId.PinIdx()]->GetAliasName();
341   Вызывает Params.Emplace(ParamName, PinId)
344 Возвращает PinId
```

<a id="sym-817352"></a>

## UTG_Graph::KillPin

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 348 · function

```
void UTG_Graph::KillPin(FTG_Id InPinId)
```

AST · строки 348–373

```
350 Объявляет — auto Pin = GetPin(InPinId);
351 Вызывает check(Pin)
352 Если (!Pin)
353   Завершает вызов без значения
355 Вызывает Pin->Modify()
358 Перебор — for (auto OtherPinId : Pin->GetEdges())
360   Объявляет — auto OtherPin = GetPin(OtherPinId);
361   Если (OtherPin)
363     Вызывает OtherPin->RemoveEdge(InPinId)
368 Если (Pin->IsParam())
371   Вызывает Params.Remove(Pin->GetAliasName())
```

<a id="sym-817353"></a>

## UTG_Graph::RemoveNode

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 375 · function

```
void UTG_Graph::RemoveNode(UTG_Node * InNode)
```

AST · строки 375–393

```
377 Вызывает check(InNode)
378 Если (!InNode)
379   Завершает вызов без значения
381 Объявляет — auto Title = InNode->GetNodeName();
382 Вызывает Modify()
383 Вызывает InNode->Modify()
386 Вызывает KillNodePins(InNode)
390 Записывает в Nodes[InNode->GetId().NodeIdx()] значение nullptr
392 Вызывает OnNodeRemoved(InNode, Title)
```

<a id="sym-817354"></a>

## UTG_Graph::AddPostPasteNode

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 396 · function

```
void UTG_Graph::AddPostPasteNode(UTG_Node * Node)
```

Передаёт управление SetupNode с аргументами Node. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает SetupNode(Node)
```

<a id="sym-817355"></a>

## UTG_Graph::CreateExpressionNode

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 402 · function

```
UTG_Node * UTG_Graph::CreateExpressionNode(const UClass * ExpressionClass)
```

AST · строки 402–410

```
404 Объявляет — UTG_Node* NewNode = NewObject<UTG_Node>(this, UTG_Node::StaticClass(), NAME_None, RF_Transactional);
405 Объявляет — UTG_Expression* NewExpression = NewObject<UTG_Expression>(NewNode, ExpressionClass, NAME_None, RF_Transactional);
406 Вызывает NewNode->Construct(NewExpression)
407 Вызывает SetupNode(NewNode)
409 Возвращает NewNode
```

<a id="sym-817356"></a>

## UTG_Graph::CreateExpressionNode

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 412 · function

```
UTG_Node * UTG_Graph::CreateExpressionNode(UTG_Expression * NewExpression)
```

AST · строки 412–420

```
414 Объявляет — UTG_Node* NewNode = NewObject<UTG_Node>(this, UTG_Node::StaticClass(), NAME_None, RF_Transactional);
415 Вызывает NewExpression->Rename(nullptr, NewNode, RF_Transactional)
416 Вызывает NewNode->Construct(NewExpression)
417 Вызывает SetupNode(NewNode)
419 Возвращает NewNode
```

<a id="sym-817357"></a>

## UTG_Graph::Connect

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 422 · function

```
bool UTG_Graph::Connect(UTG_Node & NodeFrom,FTG_Name & PinFromName,UTG_Node & NodeTo,FTG_Name & PinToName)
```

AST · строки 422–476

```
424 Объявляет — auto PinFrom = NodeFrom.GetOutputPin(PinFromName);
425 Если (PinFrom == nullptr)
427   Возвращает false
430 Объявляет — auto PinTo = NodeTo.GetInputPin(PinToName);
431 Если (PinTo == nullptr)
433   Возвращает false
437 Объявляет — FName InputVarConverterKey;
438 Если (ConnectionCausesLoop(PinFrom, PinTo) || !ArePinsCompatible(PinFrom, PinTo, InputVarConverterKey))
440   Возвращает false
445 Вызывает Modify()
448 Объявляет — FTG_Id PrevEdgePinId;
449 Если (!PinTo->GetEdges().IsEmpty())
452   Записывает в PrevEdgePinId значение PinTo->GetEdges()[0]
455   Вызывает PinTo->RemoveEdge(PrevEdgePinId)
456   Объявляет — auto OtherPin = GetPin(PrevEdgePinId);
457   Если (OtherPin)
459     Вызывает OtherPin->RemoveEdge(PinTo->GetId())
464 Вызывает PinTo->AddEdge(PinFrom->GetId())
465 Вызывает PinFrom->AddEdge(PinTo->GetId())
468 Вызывает PinTo->InstallInputVarConverterKey(InputVarConverterKey)
471 Вызывает PinTo->GetNodePtr()->OnPinConnectionChanged(PinTo->GetId(), PrevEdgePinId, PinFrom->GetId())
473 Вызывает NotifyGraphChanged()
475 Возвращает true
```

<a id="sym-817358"></a>

## UTG_Graph::CollectOutputSettings

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 478 · function

```
void UTG_Graph::CollectOutputSettings(TMap<FTG_Id,FTG_OutputSettings> & OutExportSettingsMap) const
```

AST · строки 478–493

```
480 Вызывает ForEachNodes([&](const UTG_Node* Node, uint32 Index) { if (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(Node->GetExpression())) { UTG_Pin* SettingsPin = Node->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, OutputSettings)); // skip connected pins as they will be exposed as Input Parameters if (!SettingsPin->IsConnected()) { OutExportSettingsMap.Add(Node->Id, OutputExpression->OutputSettings); } } })
```

<a id="sym-817359"></a>

## UTG_Graph::CollectOutputSettings::__anona9d57c210102

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 481 · function

```
UTG_Graph::CollectOutputSettings::__anona9d57c210102(const UTG_Node* Node, uint32 Index)
```

Лямбда AST · строки 481–492

```
480 Захват лямбды — [&]
482 Если (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(Node->GetExpression()))
484   Объявляет — UTG_Pin* SettingsPin = Node->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, OutputSettings));
487   Если (!SettingsPin->IsConnected())
489     Вызывает OutExportSettingsMap.Add(Node->Id, OutputExpression->OutputSettings)
```

<a id="sym-817360"></a>

## UTG_Graph::SetOutputSettings

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 495 · function

```
void UTG_Graph::SetOutputSettings(const TMap<FTG_Id,FTG_OutputSettings> & OutputSettingsMap)
```

AST · строки 495–510

```
497 Вызывает ForEachNodes([&](const UTG_Node* Node, uint32 Index) { if (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(Node->GetExpression())) { const FTG_OutputSettings* OutputSettingsToSet = OutputSettingsMap.Find(Node->Id); if (OutputSettingsToSet) { OutputExpression->OutputSettings = *OutputSettingsToSet; UTG_Pin* SettingsPin = Node->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, OutputSettings)); SettingsPin->FromString(OutputSettingsToSet->ToString()); } } })
```

<a id="sym-817361"></a>

## UTG_Graph::SetOutputSettings::__anona9d57c210202

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 498 · function

```
UTG_Graph::SetOutputSettings::__anona9d57c210202(const UTG_Node* Node, uint32 Index)
```

Лямбда AST · строки 498–509

```
497 Захват лямбды — [&]
499 Если (UTG_Expression_Output* OutputExpression = dynamic_cast<UTG_Expression_Output*>(Node->GetExpression()))
501   Объявляет — const FTG_OutputSettings* OutputSettingsToSet = OutputSettingsMap.Find(Node->Id);
502   Если (OutputSettingsToSet)
504     Записывает в OutputExpression->OutputSettings значение *OutputSettingsToSet
505     Объявляет — UTG_Pin* SettingsPin = Node->GetPin(GET_MEMBER_NAME_CHECKED(UTG_Expression_Output, OutputSettings));
506     Вызывает SettingsPin->FromString(OutputSettingsToSet->ToString())
```

<a id="sym-817362"></a>

## UTG_Graph::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 513 · function

```
bool UTG_Graph::Validate(MixUpdateCyclePtr Cycle)
```

AST · строки 513–524

```
516 Объявляет — bool IsValid = true;
518 Вызывает Traverse([&](UTG_Node* n, int32_t i, int32_t l) { IsValid &= n->Validate(Cycle); })
523 Возвращает IsValid
```

<a id="sym-817363"></a>

## UTG_Graph::Validate::__anona9d57c210302

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 519 · function

```
UTG_Graph::Validate::__anona9d57c210302(UTG_Node* n, int32_t i, int32_t l)
```

Лямбда AST · строки 519–521

```
518 Захват лямбды — [&]
520 Обновляет IsValid операцией &= с n->Validate(Cycle)
```

<a id="sym-817364"></a>

## UTG_Graph::ConnectionCausesLoop

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 526 · function

```
bool UTG_Graph::ConnectionCausesLoop(const UTG_Pin * PinFrom,const UTG_Pin * PinTo)
```

AST · строки 526–548

```
528 Если (PinFrom && PinTo)
530   Объявляет — auto NodeFrom = PinFrom->GetNodePtr();
531   Объявляет — auto NodeTo = PinTo->GetNodePtr();
532   Если (NodeFrom != NodeTo)
534     Если (NodeFrom->GetGraph() == NodeTo->GetGraph())
537       Объявляет — auto SourceNodeIds = NodeFrom->GetGraph()->GatherAllSourceNodes(NodeFrom);
540       Если (SourceNodeIds.Find(NodeTo->GetId()) != INDEX_NONE)
542         Возвращает true
547 Возвращает false
```

<a id="sym-817365"></a>

## UTG_Graph::ArePinsCompatible

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 550 · function

```
bool UTG_Graph::ArePinsCompatible(const UTG_Pin * PinFrom,const UTG_Pin * PinTo,FName & ConverterKey)
```

AST · строки 550–567

```
552 Если (PinFrom && PinTo)
554   Объявляет — UTG_Node* NodeFrom = PinFrom->GetNodePtr();
555   Объявляет — UTG_Node* NodeTo = PinTo->GetNodePtr();
558   Если (NodeFrom != NodeTo && !(PinFrom->IsArgArray() && Cast<UTG_Expression_Output>(NodeTo->GetExpression())))
560     Если (NodeFrom->GetGraph() == NodeTo->GetGraph())
562       Возвращает FTG_Evaluation::AreArgumentsCompatible(PinFrom->GetArgument(), PinTo->GetArgument(), ConverterKey)
566 Возвращает false
```

<a id="sym-817366"></a>

## UTG_Graph::RemovePinEdges

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 569 · function

```
void UTG_Graph::RemovePinEdges(UTG_Node & InNode,FTG_Name & InPinName)
```

AST · строки 569–606

```
571 Объявляет — auto Pin = InNode.GetPin(InPinName);
572 Если (Pin == nullptr || !Pin->IsConnected())
575   Завершает вызов без значения
580 Вызывает Modify()
582 Если (Pin->IsOutput())
585   Перебор — for (auto OtherPinId : Pin->GetEdges())
587     Объявляет — auto OtherPin = GetPin(OtherPinId);
588     Если (OtherPin)
590       Вызывает OtherPin->RemoveEdge(Pin->GetId())
591       Вызывает OtherPin->GetNodePtr()->OnPinConnectionChanged(OtherPinId, Pin->GetId(), FTG_Id())
594   Вызывает Pin->RemoveAllEdges()
596 Иначе
598   Объявляет — auto OtherPin = GetPin(Pin->GetEdges()[0]);
599   Вызывает Pin->RemoveEdge(OtherPin->GetId())
600   Вызывает OtherPin->RemoveEdge(Pin->GetId())
602   Вызывает Pin->GetNodePtr()->OnPinConnectionChanged(Pin->GetId(), OtherPin->GetId(), FTG_Id())
605 Вызывает NotifyGraphChanged()
```

<a id="sym-817367"></a>

## UTG_Graph::RemoveEdge

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 608 · function

```
void UTG_Graph::RemoveEdge(UTG_Node & NodeFrom,FTG_Name & PinFromName,UTG_Node & NodeTo,FTG_Name & PinToName)
```

AST · строки 608–636

```
610 Объявляет — auto PinFrom = NodeFrom.GetOutputPin(PinFromName);
611 Если (PinFrom == nullptr || !PinFrom->IsConnected())
614   Завершает вызов без значения
617 Объявляет — auto PinTo = NodeTo.GetInputPin(PinToName);
618 Если (PinTo == nullptr || !PinTo->IsConnected())
621   Завершает вызов без значения
626 Вызывает Modify()
628 Вызывает PinTo->RemoveEdge(PinFrom->GetId())
629 Вызывает PinFrom->RemoveEdge(PinTo->GetId())
632 Вызывает PinTo->GetNodePtr()->OnPinConnectionChanged(PinTo->GetId(), PinFrom->GetId(), FTG_Id())
635 Вызывает NotifyGraphChanged()
```

<a id="sym-817368"></a>

## UTG_Graph::AppendParamsSignature

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 639 · function

```
void UTG_Graph::AppendParamsSignature(FTG_Arguments & InOutArguments,TArray<FTG_Id> & InParams,TArray<FTG_Id> & OutParams) const
```

AST · строки 639–663

```
642 Перебор — for (auto PinId : Params)
644   Объявляет — const UTG_Pin* ParamPin = GetPin(PinId.Value);
647   Если (!ParamPin->IsNotConnectable())
649     Объявляет — FTG_Argument Argument = { ParamPin->GetAliasName(), // Use the alias name to export the param as the graph interface ParamPin->GetArgumentCPPTypeName(), // Same CPP type name ParamPin->GetArgumentType().Unparamed() // Remove the param tag since it is no longer a param };
655     Вызывает InOutArguments.Emplace(Argument)
657     Если (ParamPin->IsInput())
658       Вызывает InParams.Emplace(PinId.Value)
659     Иначе
660       Вызывает OutParams.Emplace(PinId.Value)
```

<a id="sym-817369"></a>

## UTG_Graph::NotifyGraphChanged

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 665 · function

```
void UTG_Graph::NotifyGraphChanged(UTG_Node * InNode,bool bIsTweaking)
```

AST · строки 665–671

```
667 Ветка препроцессора — #if WITH_EDITOR
669   Вызывает OnGraphChangedDelegate.Broadcast(this, InNode, bIsTweaking)
```

<a id="sym-817370"></a>

## UTG_Graph::OnNodeAdded

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 673 · function

```
void UTG_Graph::OnNodeAdded(UTG_Node * InNode)
```

AST · строки 673–680

```
675 Ветка препроцессора — #if WITH_EDITOR
676   Если (OnTGNodeAddedDelegate.IsBound())
677     Вызывает OnTGNodeAddedDelegate.Broadcast(InNode)
679 Вызывает NotifyGraphChanged(InNode)
```

<a id="sym-817371"></a>

## UTG_Graph::OnNodeRemoved

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 682 · function

```
void UTG_Graph::OnNodeRemoved(UTG_Node * InNode,FName Title)
```

AST · строки 682–689

```
684 Ветка препроцессора — #if WITH_EDITOR
685   Если (OnTGNodeRemovedDelegate.IsBound())
686     Вызывает OnTGNodeRemovedDelegate.Broadcast(InNode, Title)
688 Вызывает NotifyGraphChanged(InNode)
```

<a id="sym-817372"></a>

## UTG_Graph::OnNodeRenamed

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 691 · function

```
void UTG_Graph::OnNodeRenamed(UTG_Node * InNode,FName OldName)
```

AST · строки 691–697

```
693 Ветка препроцессора — #if WITH_EDITOR
694   Если (OnTGNodeRenamedDelegate.IsBound())
695     Вызывает OnTGNodeRenamedDelegate.Broadcast(InNode, OldName)
```

<a id="sym-817373"></a>

## UTG_Graph::RenameParam

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 699 · function

```
bool UTG_Graph::RenameParam(FName OldName,FName NewName)
```

AST · строки 699–712

```
701 Если (Params.Contains(OldName) && !Params.Contains(NewName))
703   Объявляет — auto id = Params[OldName];
705   Вызывает Params.Remove(OldName)
706   Вызывает Params.Add(NewName, id)
708   Возвращает true
711 Возвращает false
```

<a id="sym-817374"></a>

## UTG_Graph::OnNodeChanged

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 714 · function

```
void UTG_Graph::OnNodeChanged(UTG_Node * InNode,bool bIsTweaking)
```

AST с фрагментами · строки 714–718

```
716 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "UTG_Graph::Node Changed")
717 Вызывает NotifyGraphChanged(InNode, bIsTweaking)
```

<a id="sym-817375"></a>

## UTG_Graph::OnNodeSignatureChanged

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 720 · function

```
void UTG_Graph::OnNodeSignatureChanged(UTG_Node * InNode)
```

AST · строки 720–732

```
722 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "UTG_Graph::Node Recreate")
724 Вызывает RegenerateNode(InNode)
726 Ветка препроцессора — #if WITH_EDITOR
728   Вызывает OnNodeSignatureChangedDelegate.Broadcast(InNode)
731 Вызывает NotifyGraphChanged(InNode)
```

<a id="sym-817376"></a>

## UTG_Graph::OnNodePinChanged

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 734 · function

```
void UTG_Graph::OnNodePinChanged(FTG_Id InPinId,UTG_Node * InNode)
```

Текст тела в диапазоне Ctags · строки 734–742

```
736 Строка реализации — UE_LOGF(LogTextureGraph, VeryVerbose, "UTG_Graph::Pin Changed")
```

<a id="sym-817377"></a>

## UTG_Graph::NotifyNodePostEvaluate

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 745 · function

```
void UTG_Graph::NotifyNodePostEvaluate(UTG_Node * InNode,const FTG_EvaluationContext * InContext)
```

AST · строки 745–751

```
747 Ветка препроцессора — #if WITH_EDITOR
749   Вызывает OnNodePostEvaluateDelegate.Broadcast(InNode, InContext)
```

<a id="sym-817378"></a>

## UTG_Graph::GetParamName

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 753 · function

```
FName UTG_Graph::GetParamName(const FTG_Id & InParamId) const
```

AST · строки 753–764

```
755 Объявляет — const UTG_Pin* Pin = GetPin(InParamId);
756 Если (Pin)
758   Если (Pin->IsParam())
760     Возвращает Pin->GetAliasName()
763 Возвращает FName()
```

<a id="sym-817379"></a>

## UTG_Graph::GetInputParamIds

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 766 · function

```
FTG_Ids UTG_Graph::GetInputParamIds() const
```

AST · строки 766–776

```
768 Объявляет — FTG_Ids Ids;
769 Вызывает ForEachParams([&](const UTG_Pin* Pin, uint32 Index) { if (Pin->IsInput()) { Ids.Add(Pin->GetId()); } })
775 Возвращает Ids
```

<a id="sym-817380"></a>

## UTG_Graph::GetInputParamIds::__anona9d57c210402

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 769 · function

```
UTG_Graph::GetInputParamIds::__anona9d57c210402(const UTG_Pin* Pin, uint32 Index)
```

Лямбда AST · строки 769–774

```
769 Захват лямбды — [&]
770 Если (Pin->IsInput())
772   Вызывает Ids.Add(Pin->GetId())
```

<a id="sym-817381"></a>

## UTG_Graph::GetOutputParamIds

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 777 · function

```
FTG_Ids UTG_Graph::GetOutputParamIds() const
```

AST · строки 777–787

```
779 Объявляет — FTG_Ids Ids;
780 Вызывает ForEachParams([&](const UTG_Pin* Pin, uint32 Index) { if (Pin->IsOutput()) { Ids.Add(Pin->GetId()); } })
786 Возвращает Ids
```

<a id="sym-817382"></a>

## UTG_Graph::GetOutputParamIds::__anona9d57c210502

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 780 · function

```
UTG_Graph::GetOutputParamIds::__anona9d57c210502(const UTG_Pin* Pin, uint32 Index)
```

Лямбда AST · строки 780–785

```
780 Захват лямбды — [&]
781 Если (Pin->IsOutput())
783   Вызывает Ids.Add(Pin->GetId())
```

<a id="sym-817383"></a>

## UTG_Graph::ForEachNodes

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 789 · function

```
void UTG_Graph::ForEachNodes(std::function<void (const UTG_Node *,uint32)> visitor) const
```

AST · строки 789–796

```
791 Цикл — for (uint32 i = 0; i < (uint32)Nodes.Num(); ++i)
793   Если (Nodes[i])
794     Вызывает visitor(Nodes[i], i)
```

<a id="sym-817384"></a>

## UTG_Graph::ForEachPins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 798 · function

```
void UTG_Graph::ForEachPins(std::function<void (const UTG_Pin *,uint32,uint32)> visitor) const
```

AST · строки 798–809

```
801 Вызывает ForEachNodes([&](const UTG_Node* Node, uint32 N) { for (uint32 i = 0; i < (uint32)Node->Pins.Num(); ++i) { if (Node->Pins[i]->IsValid()) visitor(Node->Pins[i], i, N); } })
```

<a id="sym-817385"></a>

## UTG_Graph::ForEachPins::__anona9d57c210602

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 802 · function

```
UTG_Graph::ForEachPins::__anona9d57c210602(const UTG_Node* Node, uint32 N)
```

Лямбда AST · строки 802–808

```
801 Захват лямбды — [&]
803 Цикл — for (uint32 i = 0; i < (uint32)Node->Pins.Num(); ++i)
805   Если (Node->Pins[i]->IsValid())
806     Вызывает visitor(Node->Pins[i], i, N)
```

<a id="sym-817386"></a>

## UTG_Graph::ForEachVars

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 811 · function

```
void UTG_Graph::ForEachVars(std::function<void (const FTG_Var *,uint32,uint32)> visitor) const
```

AST · строки 811–819

```
814 Вызывает ForEachPins([&](const UTG_Pin* Pin, uint32 I, uint32 N) { if (Pin->IsValidSelfVar()) visitor(Pin->GetSelfVar(), I, N); })
```

<a id="sym-817387"></a>

## UTG_Graph::ForEachVars::__anona9d57c210702

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 815 · function

```
UTG_Graph::ForEachVars::__anona9d57c210702(const UTG_Pin* Pin, uint32 I, uint32 N)
```

Лямбда AST · строки 815–818

```
814 Захват лямбды — [&]
816 Если (Pin->IsValidSelfVar())
817   Вызывает visitor(Pin->GetSelfVar(), I, N)
```

<a id="sym-817388"></a>

## UTG_Graph::ForEachParams

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 821 · function

```
void UTG_Graph::ForEachParams(std::function<void (const UTG_Pin *,uint32)> visitor) const
```

AST · строки 821–831

```
823 Объявляет — uint32 i = 0;
824 Перебор — for (auto Param : Params)
826   Объявляет — const UTG_Pin* ParamPin = GetPin(Param.Value);
827   Если (ParamPin)
828     Вызывает visitor(ParamPin, i)
829   Операция — ++i
```

<a id="sym-817389"></a>

## UTG_Graph::ForEachEdges

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 833 · function

```
void UTG_Graph::ForEachEdges(std::function<void (const UTG_Pin *,const UTG_Pin *)> visitor) const
```

AST · строки 833–858

```
836 Вызывает ForEachPins( [&](const UTG_Pin* APin, uint32 pinIdx, uint32 nodeIdx) { bool APinIsOutputAkaSource = APin->IsOutput(); FTG_Id APinId = APin->GetId(); for (auto BPinId : APin->GetEdges()) { if (APinId < BPinId) { const UTG_Pin* BPin = GetPin(BPinId); if (BPin) { if (APinIsOutputAkaSource) visitor(APin, BPin); else visitor(BPin, APin); } } } } )
```

<a id="sym-817390"></a>

## UTG_Graph::ForEachEdges::__anona9d57c210802

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 838 · function

```
UTG_Graph::ForEachEdges::__anona9d57c210802(const UTG_Pin* APin, uint32 pinIdx, uint32 nodeIdx)
```

Лямбда AST · строки 838–856

```
837 Захват лямбды — [&]
839 Объявляет — bool APinIsOutputAkaSource = APin->IsOutput();
840 Объявляет — FTG_Id APinId = APin->GetId();
841 Перебор — for (auto BPinId : APin->GetEdges())
843   Если (APinId < BPinId)
845     Объявляет — const UTG_Pin* BPin = GetPin(BPinId);
847     Если (BPin)
849       Если (APinIsOutputAkaSource)
850         Вызывает visitor(APin, BPin)
851       Иначе
852         Вызывает visitor(BPin, APin)
```

<a id="sym-817391"></a>

## UTG_Graph::ForEachOutputSettings

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 860 · function

```
void UTG_Graph::ForEachOutputSettings(std::function<void (const FTG_OutputSettings &)> visitor)
```

AST · строки 860–870

```
862 Вызывает ForEachNodes([visitor](const UTG_Node* Node, uint32 Index) { UTG_Expression_Output* TargetExpression = Cast<UTG_Expression_Output>(Node->GetExpression()); if (TargetExpression) { visitor(TargetExpression->OutputSettings); } })
```

<a id="sym-817392"></a>

## UTG_Graph::ForEachOutputSettings::__anona9d57c210902

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 863 · function

```
UTG_Graph::ForEachOutputSettings::__anona9d57c210902(const UTG_Node* Node, uint32 Index)
```

Лямбда AST · строки 863–869

```
862 Захват лямбды — [visitor]
864 Объявляет — UTG_Expression_Output* TargetExpression = Cast<UTG_Expression_Output>(Node->GetExpression());
865 Если (TargetExpression)
867   Вызывает visitor(TargetExpression->OutputSettings)
```

<a id="sym-817393"></a>

## UTG_Graph::GetOutputParamTextures

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 872 · function

```
int UTG_Graph::GetOutputParamTextures(TArray<FName> & OutNames,FTG_Ids & OutPinIds) const
```

AST · строки 872–887

```
874 Объявляет — int NumFounds = 0;
875 Вызывает ForEachParams([&](const UTG_Pin* Pin, uint32 Index) { if (Pin->IsOutput()) { if (Pin->IsArgTexture()) { OutNames.Add(Pin->GetAliasName()); OutPinIds.Add(Pin->GetId()); NumFounds++; } } })
886 Возвращает NumFounds
```

<a id="sym-817394"></a>

## UTG_Graph::GetOutputParamTextures::__anona9d57c210a02

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 875 · function

```
UTG_Graph::GetOutputParamTextures::__anona9d57c210a02(const UTG_Pin* Pin, uint32 Index)
```

Лямбда AST · строки 875–885

```
875 Захват лямбды — [&]
876 Если (Pin->IsOutput())
878   Если (Pin->IsArgTexture())
880     Вызывает OutNames.Add(Pin->GetAliasName())
881     Вызывает OutPinIds.Add(Pin->GetId())
882     Операция — NumFounds++
```

<a id="sym-817395"></a>

## UTG_Graph::GetOutputParamValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 889 · function

```
bool UTG_Graph::GetOutputParamValue(const FName & ParamName,FTG_Variant & OutVariant) const
```

AST · строки 889–898

```
891 Объявляет — auto ParamPin = FindParamPin(ParamName);
892 Если (ParamPin && ParamPin->IsOutput())
894   Возвращает ParamPin->GetValue(OutVariant)
897 Возвращает false
```

<a id="sym-817396"></a>

## UTG_Graph::GetAllOutputParamValues

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 900 · function

```
int UTG_Graph::GetAllOutputParamValues(TArray<FTG_Variant> & OutVariants,TArray<FName> * OutNames) const
```

AST · строки 900–926

```
902 Объявляет — int NumFounds = 0;
903 Вызывает ForEachParams([&](const UTG_Pin* Pin, uint32 Index) { if (Pin->IsOutput()) { if (Pin->IsArgVariant()) { // For each valid output param variant, grab the result variant if valid // and the name if container provided FTG_Variant OutVariant; if (Pin->GetValue(OutVariant)) { OutVariants.Add(OutVariant); if (OutNames) OutNames->Add(Pin->GetAliasName()); NumFounds++; } else { UE_LOGF(LogTextureGraph, VeryVerbose, "Output %ls variant failed to access", *(Pin->GetAliasName().ToString())); } } } })
925 Возвращает NumFounds
```

<a id="sym-817397"></a>

## UTG_Graph::GetAllOutputParamValues::__anona9d57c210b02

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 903 · function

```
UTG_Graph::GetAllOutputParamValues::__anona9d57c210b02(const UTG_Pin* Pin, uint32 Index)
```

Лямбда AST · строки 903–924

```
903 Захват лямбды — [&]
904 Если (Pin->IsOutput())
906   Если (Pin->IsArgVariant())
910     Объявляет — FTG_Variant OutVariant;
911     Если (Pin->GetValue(OutVariant))
913       Вызывает OutVariants.Add(OutVariant)
914       Если (OutNames)
915         Вызывает OutNames->Add(Pin->GetAliasName())
916       Операция — NumFounds++
918     Иначе
920       Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "Output %ls variant failed to access", *(Pin->GetAliasName().ToString()))
```

<a id="sym-817398"></a>

## UTG_Graph::GetInputParamsVarMap

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 928 · function

```
FTG_VarMap UTG_Graph::GetInputParamsVarMap()
```

AST · строки 928–945

```
930 Объявляет — FTG_VarMap Map;
931 Перебор — for (auto Param : Params)
933   Объявляет — UTG_Pin* ParamPin = GetPin(Param.Value);
934   Если (ParamPin)
936     Если (ParamPin->IsInput())
938       Объявляет — const auto VarId = ParamPin->GetVarId();
939       Объявляет — FTG_Var* Var = GetVar(VarId);
940       Вызывает Map.VarArguments.Add(ParamPin->GetAliasName(), { *Var, ParamPin->GetArgument() })
943 Операция — ;
944 Возвращает Map
```

<a id="sym-817399"></a>

## UTG_Graph::SetInputParamsFromVarMap

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 947 · function

```
void UTG_Graph::SetInputParamsFromVarMap(FTG_VarMap InMap)
```

AST · строки 947–968

```
949 Объявляет — auto InputIds = GetInputParamIds();
950 Перебор — for (auto InputId : InputIds)
952   Объявляет — UTG_Pin* Pin = Cast<UTG_Pin>(GetPin(InputId));
953   Объявляет — FTG_Var* VarToCopy = InMap.GetVar(Pin->GetAliasName());
954   Объявляет — const FTG_Argument* VarArgument = InMap.GetVarArgument(Pin->GetAliasName());
956   Если (VarToCopy)
958     Объявляет — const auto VarId = Pin->GetVarId();
959     Объявляет — FTG_Var* Var = GetVar(VarId);
960     Вызывает Var->CopyFrom(VarToCopy)
962     Объявляет — UTG_Expression* OwnerExpression = Pin->GetNodePtr()->GetExpression();
964     Вызывает OwnerExpression->CopyVarToExpressionArgument(*VarArgument, Var)
966 Операция — ;
```

<a id="sym-817400"></a>

## UTG_Graph::GatherSourceNodes

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 970 · function

```
FTG_Ids UTG_Graph::GatherSourceNodes(const UTG_Node * InNode) const
```

AST · строки 970–1008

```
972 Объявляет — FTG_Ids SourceNodes;
974 Если (InNode)
976   Объявляет — bool AllInConnected = true;
977   Объявляет — bool AllInDisconnected = true;
978   Объявляет — auto InPinIds = InNode->GetInputPinIds();
980   Перебор — for (auto InPinId : InPinIds) // Over all the Input pins, find the node feeding them
982     Если (InPinId.PinIdx() < InNode->Pins.Num())
984       Объявляет — const UTG_Pin* Pin = InNode->Pins[InPinId.PinIdx()];
985       Если (Pin->GetEdges().IsEmpty())
987         Записывает в AllInConnected значение false
989       Иначе
991         Записывает в AllInDisconnected значение false
992         Объявляет — auto EdgePinId = Pin->GetEdges()[0];
993         Объявляет — const UTG_Pin* SourcePin = GetPin(EdgePinId);
995         Если (SourcePin)
997           Вызывает check(SourcePin)
1000           Если (SourceNodes.Find(SourcePin->GetNodeId()) == INDEX_NONE)
1001             Вызывает SourceNodes.Emplace(SourcePin->GetNodeId())
1007 Возвращает SourceNodes
```

<a id="sym-817401"></a>

## UTG_Graph::GatherAllSourceNodes

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1010 · function

```
FTG_Ids UTG_Graph::GatherAllSourceNodes(const UTG_Node * Node) const
```

AST · строки 1010–1041

```
1012 Объявляет — FTG_Ids AllSourceNodes;
1014 Объявляет — FTG_Ids PassNodes[2];
1015 Объявляет — int32 PassIdx = 0;
1016 Объявляет — int32 NextPassIdx = 1;
1017 Вызывает PassNodes[PassIdx].Add(Node->GetId())
1019 Цикл с условием — while (!PassNodes[PassIdx].IsEmpty())
1021   Перебор — for (auto NodeId : PassNodes[PassIdx])
1023     Объявляет — FTG_Ids ThisNodeSourceNodes = GatherSourceNodes(GetNode(NodeId));
1024     Перебор — for (auto InputNodeID : ThisNodeSourceNodes)
1027       Если (PassNodes[NextPassIdx].Find(InputNodeID) == INDEX_NONE)
1028         Вызывает PassNodes[NextPassIdx].Emplace(InputNodeID)
1031       Вызывает AllSourceNodes.Emplace(InputNodeID)
1035   Вызывает PassNodes[PassIdx].Empty()
1036   Записывает в PassIdx значение NextPassIdx
1037   Записывает в NextPassIdx значение (NextPassIdx + 1) % 2
1040 Возвращает AllSourceNodes
```

<a id="sym-817402"></a>

## UTG_Graph::GatherOuterNodes

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1043 · function

```
void UTG_Graph::GatherOuterNodes(const TArray<FTG_Ids> & sourceNodesPerNode,TSet<FTG_Id> & nodeReservoirA,TSet<FTG_Id> & nodeReservoirB) const
```

AST · строки 1043–1062

```
1047 Перебор — for (auto a : nodeReservoirA)
1049   Перебор — for (auto b : sourceNodesPerNode[a.NodeIdx()])
1051     Вызывает nodeReservoirB.Add(b)
1056 Перебор — for (auto b : nodeReservoirB)
1058   Вызывает nodeReservoirA.Remove(b)
```

<a id="sym-817403"></a>

## UTG_Graph::EvalInOutPins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1064 · function

```
void UTG_Graph::EvalInOutPins() const
```

AST · строки 1064–1085

```
1066 Вызывает Traversal.InPins.Empty()
1067 Вызывает Traversal.OutPins.Empty()
1070 Вызывает ForEachPins([&](const UTG_Pin* Pin, uint32 I, uint32 Node) { if (Pin->IsValid() && Pin->IsConnected()) { auto a = Pin->GetArgument().GetType().GetAccess(); if (a == ETG_Access::In) { Traversal.InPins.Push(Pin->GetId()); } else if (a == ETG_Access::Out) { Traversal.OutPins.Push(Pin->GetId()); } } })
```

<a id="sym-817404"></a>

## UTG_Graph::EvalInOutPins::__anona9d57c210c02

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1071 · function

```
UTG_Graph::EvalInOutPins::__anona9d57c210c02(const UTG_Pin* Pin, uint32 I, uint32 Node)
```

Лямбда AST · строки 1071–1084

```
1070 Захват лямбды — [&]
1072 Если (Pin->IsValid() && Pin->IsConnected())
1074   Объявляет — auto a = Pin->GetArgument().GetType().GetAccess();
1075   Если (a == ETG_Access::In)
1077     Вызывает Traversal.InPins.Push(Pin->GetId())
1079   Иначе
1079     Если (a == ETG_Access::Out)
1081       Вызывает Traversal.OutPins.Push(Pin->GetId())
```

<a id="sym-817405"></a>

## UTG_Graph::EvalTraverseOrder

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1087 · function

```
void UTG_Graph::EvalTraverseOrder() const
```

AST · строки 1087–1140

```
1089 Вызывает Traversal.TraverseOrder.Empty()
1090 Записывает в Traversal.InNodesCount значение 0
1091 Записывает в Traversal.OutNodesCount значение 0
1092 Записывает в Traversal.NodeWavesCount значение 0
1095 Объявляет — TSet<FTG_Id> nodeReservoirs[2];
1096 Перебор — for (auto& Node : Nodes)
1098   Если (Node)
1099     Вызывает nodeReservoirs[0].Add(Node->GetId())
1105 Объявляет — TArray<FTG_Ids> sourceNodesArray;
1106 Перебор — for (auto& Node : Nodes)
1108   Вызывает sourceNodesArray.Emplace(GatherSourceNodes(Node))
1114 Объявляет — auto pass = 0;
1115 Объявляет — auto reservoirIndex = pass % 2;
1116 Цикл с условием — while (nodeReservoirs[reservoirIndex].Num())
1118   Вызывает GatherOuterNodes(sourceNodesArray, nodeReservoirs[reservoirIndex], nodeReservoirs[(pass + 1) % 2])
1119   Если (nodeReservoirs[reservoirIndex].IsEmpty())
1120     Выходит из ближайшего цикла или switch — break;
1123   Перебор — for (auto n : nodeReservoirs[reservoirIndex])
1124     Вызывает Traversal.TraverseOrder.Push(n)
1127   Записывает в Traversal.InNodesCount значение nodeReservoirs[reservoirIndex].Num()
1130   Если (pass == 0)
1131     Записывает в Traversal.OutNodesCount значение Traversal.InNodesCount
1134   Вызывает nodeReservoirs[reservoirIndex].Empty()
1135   Операция — ++pass
1136   Записывает в reservoirIndex значение pass % 2
1138 Записывает в Traversal.NodeWavesCount значение pass
1139 Вызывает Algo::Reverse(Traversal.TraverseOrder)
```

<a id="sym-817406"></a>

## UTG_Graph::SetExtraEditorNodes

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1142 · function

```
void UTG_Graph::SetExtraEditorNodes(const TArray<TObjectPtr<const UObject>> & InNodes)
```

AST · строки 1142–1150

```
1144 Вызывает ExtraEditorNodes.Empty()
1146 Перебор — for (const UObject* Node : InNodes)
1148   Вызывает ExtraEditorNodes.Add(DuplicateObject(Node, this))
```

<a id="sym-817407"></a>

## UTG_Graph::GetTraversal

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1152 · function

```
const FTG_GraphTraversal & UTG_Graph::GetTraversal() const
```

Границы Ctags · строки 1152–1163

```
1154 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "UTG_Graph::GetTraversal: Dirty = %ls", bIsGraphTraversalDirty ? TEXT("true") : TEXT("false"))
1156 Если (bIsGraphTraversalDirty)
1158   Вызывает EvalInOutPins()
1159   Вызывает EvalTraverseOrder()
1160   Записывает в bIsGraphTraversalDirty значение false
1162 Возвращает Traversal
```

<a id="sym-817408"></a>

## UTG_Graph::Traverse

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1165 · function

```
void UTG_Graph::Traverse(NodeVisitorFunction visitor,int32 graph_depth) const
```

AST · строки 1165–1175

```
1167 Вызывает GetTraversal()
1169 Объявляет — int32_t i = 0;
1170 Перебор — for (auto ni : Traversal.TraverseOrder)
1172   Вызывает visitor(Nodes[ni.NodeIdx()], i, graph_depth)
1173   Операция — ++i
```

<a id="sym-817409"></a>

## UTG_Graph::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1177 · function

```
void UTG_Graph::Evaluate(FTG_EvaluationContext * InContext)
```

Передаёт управление FTG_Evaluation::EvaluateGraph с аргументами this, InContext. Сам вызов записан как отдельная инструкция.

AST · строки 1177–1180

```
1179 Вызывает FTG_Evaluation::EvaluateGraph(this, InContext)
```

<a id="sym-817410"></a>

## UTG_Graph::Log

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1185 · function

```
void UTG_Graph::Log() const
```

AST · строки 1185–1203

```
1187 Объявляет — FString LogMessage;
1188 Объявляет — FString Tab = "   ";
1190 Обновляет LogMessage операцией += с TEXT("**** Graph State ****") + NewLine
1191 Обновляет LogMessage операцией += с LogNodes(Tab)
1192 Обновляет LogMessage операцией += с LogVars(Tab)
1193 Обновляет LogMessage операцией += с LogParams(Tab)
1194 Обновляет LogMessage операцией += с LogTraversal(Tab)
1195 Обновляет LogMessage операцией += с TEXT("**** *********** ****") + NewLine
1197 Объявляет — TArray<FString> Lines;
1198 Вызывает LogMessage.ParseIntoArray(Lines, TEXT("\n"))
1199 Перебор — for (const FString& Line : Lines)
1201   Вызывает UE_LOGF(LogTextureGraph, Display, "%ls", *Line)
```

<a id="sym-817411"></a>

## UTG_Graph::LogNodes

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1205 · function

```
FString UTG_Graph::LogNodes(FString InTab) const
```

AST · строки 1205–1220

```
1207 Объявляет — FString Tab = InTab + "    ";
1208 Объявляет — FString PinTab = Tab + "    ";
1209 Объявляет — FString LogMessage;
1210 Обновляет LogMessage операцией += с Tab + TEXT("**** Nodes ") + NewLine
1211 Вызывает ForEachNodes([&](const UTG_Node* n, int32_t i) { FString token = n->LogPins(PinTab); LogMessage += Tab + FString::Printf(TEXT("%-*s"), LogHeaderWidth, *n->LogHead()) + NewLine; LogMessage += token; })
1217 Обновляет LogMessage операцией += с Tab + TEXT("****") + NewLine
1219 Возвращает LogMessage
```

<a id="sym-817412"></a>

## UTG_Graph::LogNodes::__anona9d57c210d02

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1212 · function

```
UTG_Graph::LogNodes::__anona9d57c210d02(const UTG_Node* n, int32_t i)
```

Лямбда AST · строки 1212–1216

```
1211 Захват лямбды — [&]
1213 Объявляет — FString token = n->LogPins(PinTab);
1214 Обновляет LogMessage операцией += с Tab + FString::Printf(TEXT("%-*s"), LogHeaderWidth, *n->LogHead()) + NewLine
1215 Обновляет LogMessage операцией += с token
```

<a id="sym-817413"></a>

## UTG_Graph::LogParams

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1222 · function

```
FString UTG_Graph::LogParams(FString InTab) const
```

AST · строки 1222–1245

```
1224 Объявляет — FString Tab = InTab + "    ";
1225 Объявляет — FString ParamTab = InTab + "    " + "    ";
1226 Объявляет — FString LogMessage;
1227 Обновляет LogMessage операцией += с Tab + TEXT("**** Params ") + NewLine
1228 Перебор — for (auto Param : Params)
1230   Объявляет — const UTG_Pin* Pin = GetPin(Param.Value);
1231   Если (!Pin || !Pin->IsValid())
1233     Обновляет LogMessage операцией += с FString::Printf( TEXT("Invalid param <%s> referencing pin%s"), *Param.Key.ToString(), *Param.Value.ToString()) + NewLine
1236   Иначе
1238     Объявляет — FString token = Pin->Log(ParamTab);
1239     Обновляет LogMessage операцией += с FString::Printf(TEXT("%s"), *token) + NewLine
1242 Обновляет LogMessage операцией += с Tab + TEXT("****") + NewLine
1244 Возвращает LogMessage
```

<a id="sym-817414"></a>

## UTG_Graph::LogVars

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1247 · function

```
FString UTG_Graph::LogVars(FString InTab) const
```

AST · строки 1247–1261

```
1249 Объявляет — FString Tab = InTab + "    ";
1251 Объявляет — FString LogMessage;
1252 Обновляет LogMessage операцией += с Tab + TEXT("**** Vars ") + NewLine
1253 Вызывает ForEachVars([&](const FTG_Var* v, int32 i, int32 n) { FString token = v->LogValue(); LogMessage += Tab + FString::Printf(TEXT("%-*s-> %s"), LogHeaderWidth, *v->LogHead(), *token) + NewLine; })
1258 Обновляет LogMessage операцией += с Tab + TEXT("****") + NewLine
1260 Возвращает LogMessage
```

<a id="sym-817415"></a>

## UTG_Graph::LogVars::__anona9d57c210e02

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1254 · function

```
UTG_Graph::LogVars::__anona9d57c210e02(const FTG_Var* v, int32 i, int32 n)
```

Лямбда AST · строки 1254–1257

```
1253 Захват лямбды — [&]
1255 Объявляет — FString token = v->LogValue();
1256 Обновляет LogMessage операцией += с Tab + FString::Printf(TEXT("%-*s-> %s"), LogHeaderWidth, *v->LogHead(), *token) + NewLine
```

<a id="sym-817416"></a>

## UTG_Graph::LogTraversal

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1263 · function

```
FString UTG_Graph::LogTraversal(FString InTab) const
```

AST · строки 1263–1278

```
1265 Объявляет — FString Tab = InTab + "    ";
1267 Объявляет — FString LogMessage;
1268 Обновляет LogMessage операцией += с Tab + TEXT("**** Traversal ") + NewLine
1269 Вызывает Traverse([&](UTG_Node* n, int32_t i, int32_t l) { LogMessage += Tab + FString::Printf(TEXT("%-*s%s"), LogHeaderWidth, *n->LogHead(), *LogCall(n->GetInputVarIds(), n->GetOutputVarIds())) + NewLine; })
1275 Обновляет LogMessage операцией += с Tab + TEXT("****") + NewLine
1277 Возвращает LogMessage
```

<a id="sym-817417"></a>

## UTG_Graph::LogTraversal::__anona9d57c210f02

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1270 · function

```
UTG_Graph::LogTraversal::__anona9d57c210f02(UTG_Node* n, int32_t i, int32_t l)
```

Лямбда AST · строки 1270–1273

```
1269 Захват лямбды — [&]
1271 Обновляет LogMessage операцией += с Tab + FString::Printf(TEXT("%-*s%s"), LogHeaderWidth, *n->LogHead(), *LogCall(n->GetInputVarIds(), n->GetOutputVarIds())) + NewLine
```

<a id="sym-817418"></a>

## UTG_Graph::LogCall

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Graph.cpp, строка 1280 · function

```
FString UTG_Graph::LogCall(const TArray<FTG_Id> & Inputs,const TArray<FTG_Id> & Outputs,int32 InputLogWidth)
```

AST · строки 1280–1301

```
1282 Объявляет — FString InputsToken = TEXT("(");
1283 Объявляет — bool first = true;
1284 Перебор — for (auto inId : Inputs)
1286   Обновляет InputsToken операцией += с FString::Printf(TEXT("%sv%s"), (first ? TEXT("") : TEXT(", ")), *inId.ToString())
1287   Записывает в first значение false
1289 Обновляет InputsToken операцией += с TEXT(")")
1291 Объявляет — FString OutputsToken = TEXT("[");
1292 Записывает в first значение true
1293 Перебор — for (auto outId : Outputs)
1295   Обновляет OutputsToken операцией += с FString::Printf(TEXT("%sv%s"), (first ? TEXT("") : TEXT(", ")), *outId.ToString())
1296   Записывает в first значение false
1298 Обновляет OutputsToken операцией += с TEXT("]")
1300 Возвращает FString::Printf(TEXT("%*s -> %s"), InputLogWidth, *InputsToken, *OutputsToken)
```

<a id="sym-817419"></a>

## FTG_Evaluation::FilterArrayInputs

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 13 · function

```
int FTG_Evaluation::FilterArrayInputs(FTG_EvaluationContext * InContext,const TArray<TObjectPtr<UTG_Pin>> & InPins,TArray<TObjectPtr<UTG_Pin>> & ArrayInputs,TArray<TObjectPtr<UTG_Pin>> & NonArrayPins)
```

AST · строки 13–38

```
16 Объявляет — int MaxCount = -1;
17 Перебор — for (const TObjectPtr<UTG_Pin>& InPin : InPins)
19   Объявляет — FTG_Argument Arg = InPin->GetArgument();
21   Объявляет — const auto VarId = InPin->GetVarId();
22   Объявляет — FTG_Var* Var = InContext->Graph->GetVar(VarId);
24   Если (Var)
27     Если (Arg.IsInput() && !Arg.IsArray() && Var->IsArray())
29       Вызывает ArrayInputs.Add(InPin)
30       Записывает в MaxCount значение FMath::Max<int>(MaxCount, Var->GetAs<FTG_VariantArray>().Num())
32     Иначе
33       Вызывает NonArrayPins.Add(InPin)
37 Возвращает MaxCount
```

<a id="sym-817420"></a>

## FTG_Evaluation::TransferVarToPin

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 40 · function

```
void FTG_Evaluation::TransferVarToPin(UTG_Pin * InPin,FTG_EvaluationContext * Context,int Index)
```

AST · строки 40–132

```
42 Объявляет — FTG_Argument Arg = InPin->GetArgument();
44 Объявляет — const auto VarId = InPin->GetVarId();
45 Объявляет — FTG_Var* Var = Context->Graph->GetVar(VarId);
47 Если (!Var)
48   Завершает вызов без значения
50 Вызывает check(Var)
52 Если (Arg.IsInput())
54   Объявляет — bool bNeedsConversion = InPin->ConnectionNeedsConversion();
55   Объявляет — FName VarConverterKey = InPin->GetInputVarConverterKey();
56   Объявляет — FTG_Var* OutVar = InPin->EditConvertedVar();
57   Объявляет — bool bIsEnum = InPin->GetArgument().ArgumentType.IsEnum();
60   Если (Var->IsArray() && !InPin->EditSelfVar()->IsArray())
64     Записывает в VarConverterKey значение MakeConvertKey("FTG_VariantArray", Arg.CPPTypeName)
66     Если (!bNeedsConversion)
69       Записывает в OutVar значение InPin->EditSelfVar()
70       Записывает в bNeedsConversion значение true
74   Если (bNeedsConversion)
76     Объявляет — FTG_Evaluation::VarConverter* Converter = FTG_Evaluation::DefaultConverters.Find(VarConverterKey);
79     Если ((*Converter))
81       Объявляет — FTG_Evaluation::VarConverterInfo Info { .InVar = Var, .OutVar = OutVar, .Index = Index, .Context = Context };
89       Вызывает (*Converter)(Info)
93       Записывает в Var значение Info.OutVar
97   Если (InPin->IsArgVariant() && !InPin->IsConnected())
99     Объявляет — auto VariantType = Context->CurrentNode->GetExpressionCommonInputVariantType();
100     Вызывает Var->EditAs<FTG_Variant>().ResetTypeAs(VariantType)
103   Если (InPin->NeedsConformance())
105     Объявляет — FTG_Evaluation::VarConformerInfo Info { .InVar = Var, .OutVar = InPin->EditSelfVar(), .Index = Index, .Context = Context };
113     Объявляет — bool bResult = (InPin->ConformerFunctor)(Info);
114     Если (bResult)
118       Записывает в Var значение Info.OutVar
122   Вызывает Context->Inputs.VarArguments.Add(Arg.GetName(), { *Var, Arg })
124 Иначе
124   Если (Arg.IsOutput())
128     Если (Var->IsArray())
129       Вызывает Var->Reset()
130     Вызывает Context->Outputs.VarArguments.Add(Arg.GetName(), { Var, Arg })
```

<a id="sym-817421"></a>

## FloatToInt_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 134 · function

```
void FloatToInt_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 134–138

```
136 Объявляет — auto Input = Info.InVar->GetAs<float>();
137 Записывает в Info.OutVar->EditAs<int>() значение Input
```

<a id="sym-817422"></a>

## FloatToUInt_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 140 · function

```
void FloatToUInt_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 140–147

```
142 Объявляет — float Input = Info.InVar->GetAs<float>();
143 Объявляет — uint32 Output = 0;
144 Если (Input > 0)
145   Записывает в Output значение (uint32)Input
146 Записывает в Info.OutVar->EditAs<uint32>() значение Output
```

<a id="sym-817423"></a>

## FloatToFLinearColor_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 149 · function

```
void FloatToFLinearColor_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 149–153

```
151 Объявляет — auto Input = Info.InVar->GetAs<float>();
152 Записывает в Info.OutVar->EditAs<FLinearColor>() значение FLinearColor(Input, Input, Input)
```

<a id="sym-817424"></a>

## FloatToFVector4f_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 155 · function

```
void FloatToFVector4f_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 155–159

```
157 Объявляет — auto Input = Info.InVar->GetAs<float>();
158 Записывает в Info.OutVar->EditAs<FVector4f>() значение FLinearColor(Input, Input, Input)
```

<a id="sym-817425"></a>

## FloatToFVector2f_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 161 · function

```
void FloatToFVector2f_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 161–165

```
163 Объявляет — auto Input = Info.InVar->GetAs<float>();
164 Записывает в Info.OutVar->EditAs<FVector2f>() значение FVector2f(Input, Input)
```

<a id="sym-817426"></a>

## FLinearColorToFVector4f_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 167 · function

```
void FLinearColorToFVector4f_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 167–171

```
169 Объявляет — auto Input = Info.InVar->GetAs<FLinearColor>();
170 Записывает в Info.OutVar->EditAs<FVector4f>() значение Input
```

<a id="sym-817427"></a>

## FVector4fToFLinearColor_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 172 · function

```
void FVector4fToFLinearColor_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 172–176

```
174 Объявляет — auto Input = Info.InVar->GetAs<FVector4f>();
175 Записывает в Info.OutVar->EditAs<FLinearColor>() значение Input
```

<a id="sym-817428"></a>

## FLinearColorToFVector2f_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 178 · function

```
void FLinearColorToFVector2f_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 178–182

```
180 Объявляет — auto Input = Info.InVar->GetAs<FLinearColor>();
181 Записывает в Info.OutVar->EditAs<FVector2f>() значение FVector2f(Input.R, Input.G)
```

<a id="sym-817429"></a>

## FVector4fToFVector2f_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 183 · function

```
void FVector4fToFVector2f_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 183–187

```
185 Объявляет — auto Input = Info.InVar->GetAs<FVector4f>();
186 Записывает в Info.OutVar->EditAs<FVector2f>() значение FVector2f(Input)
```

<a id="sym-817430"></a>

## GetFlatColorDesc

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 196 · function

```
BufferDescriptor GetFlatColorDesc(ETG_VariantType InVariantType)
```

AST · строки 196–212

```
198 Выбор ветви — switch (InVariantType)
200   Ветка ETG_VariantType::Scalar
201     Возвращает T_FlatColorTexture::GetFlatColorDesc(FTG_Evaluation::GFloatToTextureAutoConv_Name, BufferFormat::Half)
203   Ветка ETG_VariantType::Color
204     Возвращает T_FlatColorTexture::GetFlatColorDesc(FTG_Evaluation::GColorToTextureAutoConv_Name, BufferFormat::Byte)
206   Ветка ETG_VariantType::Vector
207     Возвращает T_FlatColorTexture::GetFlatColorDesc(FTG_Evaluation::GVectorToTextureAutoConv_Name, BufferFormat::Half)
209   Ветка default
210     Возвращает BufferDescriptor()
```

<a id="sym-817431"></a>

## FloatToFTG_Texture_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 215 · function

```
void FloatToFTG_Texture_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 215–221

```
217 Объявляет — auto Input = Info.InVar->GetAs<float>();
218 Объявляет — auto& Output = Info.OutVar->EditAs<FTG_Texture>();
219 Объявляет — BufferDescriptor Desc = GetFlatColorDesc(ETG_VariantType::Scalar);
220 Записывает в Output значение T_FlatColorTexture::Create(Info.Context->Cycle, Desc, FLinearColor(Input, Input, Input), Info.Context->TargetId)
```

<a id="sym-817432"></a>

## FLinearColorToFTG_Texture_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 223 · function

```
void FLinearColorToFTG_Texture_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 223–229

```
225 Объявляет — auto Input = Info.InVar->GetAs<FLinearColor>();
226 Объявляет — auto& Output = Info.OutVar->EditAs<FTG_Texture>();
227 Объявляет — BufferDescriptor Desc = GetFlatColorDesc(ETG_VariantType::Color);
228 Записывает в Output значение T_FlatColorTexture::Create(Info.Context->Cycle, Desc, Input, Info.Context->TargetId)
```

<a id="sym-817433"></a>

## FVector4fToFTG_Texture_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 231 · function

```
void FVector4fToFTG_Texture_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 231–237

```
233 Объявляет — auto Input = Info.InVar->GetAs<FVector4f>();
234 Объявляет — auto& Output = Info.OutVar->EditAs<FTG_Texture>();
235 Объявляет — BufferDescriptor Desc = GetFlatColorDesc(ETG_VariantType::Vector);
236 Записывает в Output значение T_FlatColorTexture::Create(Info.Context->Cycle, Desc, FLinearColor(Input.X, Input.Y, Input.Z, Input.W), Info.Context->TargetId)
```

<a id="sym-817434"></a>

## FloatToFTG_Variant_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 240 · function

```
void FloatToFTG_Variant_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 240–267

```
242 Объявляет — auto Input = Info.InVar->GetAs<float>();
243 Объявляет — auto& Output = Info.OutVar->EditAs<FTG_Variant>();
245 Объявляет — FTG_Variant::EType VariantType = Info.Context->CurrentNode->GetExpressionCommonInputVariantType();
247 Выбор ветви — switch (VariantType)
249   Ветка FTG_Variant::EType::Scalar
250     Вызывает Output.Data.Set<float>(Input)
251     Выходит из ближайшего цикла или switch — break;
252   Ветка FTG_Variant::EType::Color
253     Вызывает Output.Data.Set<FLinearColor>(FLinearColor((float)Input, (float)Input, (float)Input))
254     Выходит из ближайшего цикла или switch — break;
255   Ветка FTG_Variant::EType::Vector
256     Вызывает Output.Data.Set<FVector4f>(FVector4f((float)Input))
257     Выходит из ближайшего цикла или switch — break;
258   Ветка FTG_Variant::EType::Texture
259     Объявляет — BufferDescriptor Desc = GetFlatColorDesc(ETG_VariantType::Scalar);
260     Объявляет — auto texture = FTG_Texture( T_FlatColorTexture::Create(Info.Context->Cycle, Desc, FLinearColor((float)Input, (float)Input, (float)Input), Info.Context->TargetId));
264     Вызывает Output.Data.Set<FTG_Texture>(texture)
265     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817435"></a>

## FLinearColorToFTG_Variant_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 269 · function

```
void FLinearColorToFTG_Variant_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 269–294

```
271 Объявляет — auto Input = Info.InVar->GetAs<FLinearColor>();
272 Объявляет — auto& Output = Info.OutVar->EditAs<FTG_Variant>();
274 Объявляет — FTG_Variant::EType VariantType = Info.Context->CurrentNode->GetExpressionCommonInputVariantType();
276 Выбор ветви — switch (VariantType)
278   Ветка FTG_Variant::EType::Scalar
279   Ветка FTG_Variant::EType::Color
280     Вызывает Output.Data.Set<FLinearColor>(Input)
281     Выходит из ближайшего цикла или switch — break;
282   Ветка FTG_Variant::EType::Vector
283     Вызывает Output.Data.Set<FVector4f>(FVector4f(Input.R, Input.G, Input.B, Input.A))
284     Выходит из ближайшего цикла или switch — break;
285   Ветка FTG_Variant::EType::Texture
286     Объявляет — BufferDescriptor Desc = GetFlatColorDesc(ETG_VariantType::Color);
287     Объявляет — auto texture = FTG_Texture( T_FlatColorTexture::Create(Info.Context->Cycle, Desc, Input, Info.Context->TargetId));
291     Вызывает Output.Data.Set<FTG_Texture>(texture)
292     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817436"></a>

## FVector4fToFTG_Variant_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 296 · function

```
void FVector4fToFTG_Variant_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 296–321

```
298 Объявляет — auto Input = Info.InVar->GetAs<FVector4f>();
299 Объявляет — auto& Output = Info.OutVar->EditAs<FTG_Variant>();
301 Объявляет — FTG_Variant::EType VariantType = Info.Context->CurrentNode->GetExpressionCommonInputVariantType();
303 Выбор ветви — switch (VariantType)
305   Ветка FTG_Variant::EType::Scalar
306   Ветка FTG_Variant::EType::Color
307   Ветка FTG_Variant::EType::Vector
308     Вызывает Output.Data.Set<FVector4f>(Input)
309     Выходит из ближайшего цикла или switch — break;
310   Ветка FTG_Variant::EType::Texture
311     Объявляет — BufferDescriptor Desc = GetFlatColorDesc(ETG_VariantType::Vector);
312     Объявляет — auto texture = FTG_Texture( T_FlatColorTexture::Create(Info.Context->Cycle, Desc, FLinearColor(Input.X, Input.Y, Input.Z, Input.W), Info.Context->TargetId));
316     Вызывает Output.Data.Set<FTG_Texture>(texture)
317     Выходит из ближайшего цикла или switch — break;
320 Вызывает Output.Data.Set<FVector4f>(Input)
```

<a id="sym-817437"></a>

## FTG_TextureToFTG_Variant_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 323 · function

```
void FTG_TextureToFTG_Variant_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 323–337

```
325 Объявляет — FTG_Texture Input = FTG_Texture::GetBlack();
327 Если (Info.InVar->IsArray())
329   Объявляет — FTG_VariantArray VarArray = Info.InVar->GetAs<FTG_VariantArray>();
330   Вызывает check(Info.Index >= 0 && Info.Index < VarArray.Num())
331   Записывает в Input значение VarArray.Get(Info.Index).GetTexture()
333 Иначе
334   Записывает в Input значение Info.InVar->GetAs<FTG_Texture>()
335 Объявляет — FTG_Variant& Output = Info.OutVar->EditAs<FTG_Variant>();
336 Вызывает Output.Data.Set<FTG_Texture>(Input)
```

<a id="sym-817438"></a>

## FTG_VariantToFloat_Converter_Internal

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 339 · function

```
void FTG_VariantToFloat_Converter_Internal(float & Output,const FTG_Variant & Input)
```

AST · строки 339–357

```
341 Объявляет — FTG_Variant::EType SourceType = Input.GetType();
343 Выбор ветви — switch (SourceType)
345   Ветка FTG_Variant::EType::Texture
346     Завершает вызов без значения
347   Ветка FTG_Variant::EType::Scalar
348     Записывает в Output значение Input.Data.Get<float>()
349     Выходит из ближайшего цикла или switch — break;
350   Ветка FTG_Variant::EType::Color
351     Записывает в Output значение Input.Data.Get<FLinearColor>().R
352     Выходит из ближайшего цикла или switch — break;
353   Ветка FTG_Variant::EType::Vector
354     Записывает в Output значение Input.Data.Get<FVector4f>().X
355     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817439"></a>

## FTG_VariantToFloat_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 359 · function

```
void FTG_VariantToFloat_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 359–364

```
361 Объявляет — auto Input = Info.InVar->GetAs<FTG_Variant>();
362 Объявляет — auto& Output = Info.OutVar->EditAs<float>();
363 Вызывает FTG_VariantToFloat_Converter_Internal(Output, Input)
```

<a id="sym-817440"></a>

## FTG_VariantToFLinearColor_Converter_Internal

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 366 · function

```
void FTG_VariantToFLinearColor_Converter_Internal(FLinearColor & Output,const FTG_Variant & Input)
```

AST · строки 366–384

```
368 Объявляет — FTG_Variant::EType SourceType = Input.GetType();
370 Выбор ветви — switch (SourceType)
372   Ветка FTG_Variant::EType::Texture
373     Завершает вызов без значения
374   Ветка FTG_Variant::EType::Scalar
375     Записывает в Output значение FLinearColor((float)Input.Data.Get<float>(), (float)Input.Data.Get<float>(), (float)Input.Data.Get<float>())
376     Выходит из ближайшего цикла или switch — break;
377   Ветка FTG_Variant::EType::Color
378     Записывает в Output значение Input.Data.Get<FLinearColor>()
379     Выходит из ближайшего цикла или switch — break;
380   Ветка FTG_Variant::EType::Vector
381     Записывает в Output значение FLinearColor(Input.Data.Get<FVector4f>().X, Input.Data.Get<FVector4f>().Y, Input.Data.Get<FVector4f>().Z, Input.Data.Get<FVector4f>().W)
382     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817441"></a>

## FTG_VariantToFLinearColor_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 386 · function

```
void FTG_VariantToFLinearColor_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 386–391

```
388 Объявляет — auto Input = Info.InVar->GetAs<FTG_Variant>();
389 Объявляет — auto& Output = Info.OutVar->EditAs<FLinearColor>();
390 Вызывает FTG_VariantToFLinearColor_Converter_Internal(Output, Input)
```

<a id="sym-817442"></a>

## FTG_VariantToFVector4f_Converter_Internal

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 393 · function

```
void FTG_VariantToFVector4f_Converter_Internal(FVector4f & Output,const FTG_Variant & Input)
```

AST · строки 393–411

```
395 Объявляет — FTG_Variant::EType SourceType = Input.GetType();
397 Выбор ветви — switch (SourceType)
399   Ветка FTG_Variant::EType::Texture
400     Завершает вызов без значения
401   Ветка FTG_Variant::EType::Scalar
402     Записывает в Output значение FVector4f((float)Input.Data.Get<float>())
403     Выходит из ближайшего цикла или switch — break;
404   Ветка FTG_Variant::EType::Color
405     Записывает в Output значение FVector4f(Input.Data.Get<FLinearColor>().R, Input.Data.Get<FLinearColor>().G, Input.Data.Get<FLinearColor>().B, Input.Data.Get<FLinearColor>().A)
406     Выходит из ближайшего цикла или switch — break;
407   Ветка FTG_Variant::EType::Vector
408     Записывает в Output значение Input.Data.Get<FVector4f>()
409     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817443"></a>

## FTG_VariantToFVector4f_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 413 · function

```
void FTG_VariantToFVector4f_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 413–418

```
415 Объявляет — auto Input = Info.InVar->GetAs<FTG_Variant>();
416 Объявляет — auto& Output = Info.OutVar->EditAs<FVector4f>();
417 Вызывает FTG_VariantToFVector4f_Converter_Internal(Output, Input)
```

<a id="sym-817444"></a>

## FTG_VariantToFVector2f_Converter_Internal

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 420 · function

```
void FTG_VariantToFVector2f_Converter_Internal(FVector2f & Output,const FTG_Variant & Input)
```

AST · строки 420–438

```
422 Объявляет — FTG_Variant::EType SourceType = Input.GetType();
424 Выбор ветви — switch (SourceType)
426   Ветка FTG_Variant::EType::Texture
427     Завершает вызов без значения
428   Ветка FTG_Variant::EType::Scalar
429     Записывает в Output значение FVector2f((float)Input.Data.Get<float>())
430     Выходит из ближайшего цикла или switch — break;
431   Ветка FTG_Variant::EType::Color
432     Записывает в Output значение FVector2f(Input.Data.Get<FLinearColor>().R, Input.Data.Get<FLinearColor>().G)
433     Выходит из ближайшего цикла или switch — break;
434   Ветка FTG_Variant::EType::Vector
435     Записывает в Output значение FVector2f(Input.Data.Get<FVector4f>())
436     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817445"></a>

## FTG_VariantToFTG_VariantArray_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 440 · function

```
void FTG_VariantToFTG_VariantArray_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 440–462

```
442 Объявляет — FTG_VariantArray& Output = Info.OutVar->EditAs<FTG_VariantArray>();
444 Если (!Info.InVar->IsArray())
446   Объявляет — FTG_Variant& Input = Info.InVar->GetAs<FTG_Variant>();
447   Объявляет — int32 Index = 0;
448   Если (Info.Index >= 0)
450     Записывает в Index значение Info.Index
453   Если (Output.Num() <= Index)
454     Вызывает Output.SetNum(Index + 1)
456   Вызывает Output.Set(Index, Input)
458 Иначе
460   Записывает в Output значение Info.InVar->GetAs<FTG_VariantArray>()
```

<a id="sym-817446"></a>

## FTG_TextureToFTG_VariantArray_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 464 · function

```
void FTG_TextureToFTG_VariantArray_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 464–486

```
466 Объявляет — FTG_VariantArray& Output = Info.OutVar->EditAs<FTG_VariantArray>();
468 Если (!Info.InVar->IsArray())
470   Объявляет — FTG_Texture InTexture = Info.InVar->GetAs<FTG_Texture>();
471   Объявляет — int32 Index = 0;
472   Если (Info.Index >= 0)
474     Записывает в Index значение Info.Index
477   Если (Output.Num() <= Index)
478     Вызывает Output.SetNum(Index + 1)
480   Вызывает Output.Set(Index, InTexture)
482 Иначе
484   Записывает в Output значение Info.InVar->GetAs<FTG_VariantArray>()
```

<a id="sym-817447"></a>

## FTG_VariantToFVector2f_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 488 · function

```
void FTG_VariantToFVector2f_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 488–493

```
490 Объявляет — auto Input = Info.InVar->GetAs<FTG_Variant>();
491 Объявляет — auto& Output = Info.OutVar->EditAs<FVector2f>();
492 Вызывает FTG_VariantToFVector2f_Converter_Internal(Output, Input)
```

<a id="sym-817448"></a>

## FTG_VariantToFTG_Texture_Converter_Internal

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 495 · function

```
void FTG_VariantToFTG_Texture_Converter_Internal(FTG_Texture & Output,const FTG_Variant & Input,FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 495–518

```
497 Объявляет — FTG_Variant::EType SourceType = Input.GetType();
499 Объявляет — FLinearColor Color = FLinearColor::Black;
501 Выбор ветви — switch (SourceType)
503   Ветка FTG_Variant::EType::Texture
504     Записывает в Output значение Input.Data.Get<FTG_Texture>()
505     Завершает вызов без значения
506   Ветка FTG_Variant::EType::Scalar
507     Записывает в Color значение FLinearColor((float)Input.Data.Get<float>(), (float)Input.Data.Get<float>(), (float)Input.Data.Get<float>())
508     Выходит из ближайшего цикла или switch — break;
509   Ветка FTG_Variant::EType::Color
510     Записывает в Color значение Input.Data.Get<FLinearColor>()
511     Выходит из ближайшего цикла или switch — break;
512   Ветка FTG_Variant::EType::Vector
513     Записывает в Color значение FLinearColor(Input.Data.Get<FVector4f>().X, Input.Data.Get<FVector4f>().Y, Input.Data.Get<FVector4f>().Z, Input.Data.Get<FVector4f>().W)
514     Выходит из ближайшего цикла или switch — break;
516 Объявляет — BufferDescriptor Desc = GetFlatColorDesc(SourceType);
517 Записывает в Output значение T_FlatColorTexture::Create(Info.Context->Cycle, Desc, Color, Info.Context->TargetId)
```

<a id="sym-817449"></a>

## FTG_VariantToFTG_Texture_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 520 · function

```
void FTG_VariantToFTG_Texture_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 520–525

```
522 Объявляет — auto Input = Info.InVar->GetAs<FTG_Variant>();
523 Объявляет — auto& Output = Info.OutVar->EditAs<FTG_Texture>();
524 Вызывает FTG_VariantToFTG_Texture_Converter_Internal(Output, Input, Info)
```

<a id="sym-817450"></a>

## FTG_VariantArrayToFTG_Variant_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 527 · function

```
void FTG_VariantArrayToFTG_Variant_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 527–534

```
529 Объявляет — const FTG_VariantArray& InputArray = Info.InVar->GetAs<FTG_VariantArray>();
530 Вызывает check(Info.Index >= 0 && Info.Index < InputArray.Num())
531 Объявляет — const FTG_Variant& Input = InputArray.GetArray()[Info.Index];
532 Объявляет — FTG_Variant& Output = Info.OutVar->EditAs<FTG_Variant>();
533 Записывает в Output значение Input
```

<a id="sym-817451"></a>

## FTG_VariantArrayToFTG_Texture_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 536 · function

```
void FTG_VariantArrayToFTG_Texture_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 536–544

```
538 Объявляет — const FTG_VariantArray& InputArray = Info.InVar->GetAs<FTG_VariantArray>();
539 Вызывает check(Info.Index >= 0 && Info.Index < InputArray.Num())
540 Объявляет — const FTG_Variant& Input = InputArray.GetArray()[Info.Index];
542 Объявляет — FTG_Texture& Output = Info.OutVar->EditAs<FTG_Texture>();
543 Вызывает FTG_VariantToFTG_Texture_Converter_Internal(Output, Input, Info)
```

<a id="sym-817452"></a>

## FloatToEnum_Converter

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 546 · function

```
void FloatToEnum_Converter(FTG_Evaluation::VarConverterInfo & Info)
```

AST · строки 546–550

```
548 Объявляет — auto Input = Info.InVar->GetAs<float>();
549 Записывает в Info.OutVar->EditAs<int32>() значение (int32)Input
```

<a id="sym-817453"></a>

## FTG_Evaluation::MakeConvertKey

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 619 · function

```
FName FTG_Evaluation::MakeConvertKey(FName From,FName To)
```

AST · строки 619–622

```
621 Возвращает FName(From.ToString() + TEXT("To") + To.ToString())
```

<a id="sym-817454"></a>

## FTG_Evaluation::MakeConvertKey

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 624 · function

```
FName FTG_Evaluation::MakeConvertKey(const FTG_Argument & ArgFrom,const FTG_Argument & ArgTo)
```

AST · строки 624–630

```
626 Если (!ArgTo.ArgumentType.IsEnum())
627   Возвращает MakeConvertKey(ArgFrom.GetCPPTypeName(), ArgTo.GetCPPTypeName())
629 Возвращает FName(ArgFrom.GetCPPTypeName().ToString() + TEXT("ToEnum"))
```

<a id="sym-817455"></a>

## FTG_Evaluation::AreArgumentsCompatible

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 632 · function

```
bool FTG_Evaluation::AreArgumentsCompatible(const FTG_Argument & ArgFrom,const FTG_Argument & ArgTo,FName & ConverterKey)
```

AST · строки 632–650

```
634 Записывает в ConverterKey значение FName()
635 Объявляет — auto AT = ArgFrom.GetCPPTypeName();
636 Объявляет — auto BT = ArgTo.GetCPPTypeName();
638 Если (AT == BT)
639   Возвращает true
641 Объявляет — FName FromToName = MakeConvertKey(ArgFrom, ArgTo);
642 Объявляет — auto Found = DefaultConverters.Find(FromToName);
643 Если (Found)
645   Записывает в ConverterKey значение FromToName
646   Возвращает true
649 Возвращает false
```

<a id="sym-817456"></a>

## FTG_Evaluation::EvaluateGraph

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 652 · function

```
void FTG_Evaluation::EvaluateGraph(UTG_Graph * InGraph,FTG_EvaluationContext * InContext)
```

AST · строки 652–706

```
655 Объявляет — FTG_EvaluationContext EvalContext;
656 Записывает в EvalContext.Cycle значение InContext->Cycle
657 Записывает в EvalContext.Graph значение InGraph
658 Записывает в EvalContext.GraphDepth значение InContext->GraphDepth
662 Перебор — for (auto V : InContext->Inputs.VarArguments)
664   Объявляет — auto ParamId = InGraph->FindParamPinId(V.Key);
665   Если (ParamId.IsValid())
667     Объявляет — auto TheVar = InGraph->GetVar(ParamId);
668     Если (TheVar)
670       Вызывает V.Value.Var.CopyTo(TheVar)
672       Вызывает EvalContext.ConnectedInputParamIds.Add(ParamId)
677 Перебор — for (auto V : InContext->Outputs.VarArguments)
679   Объявляет — auto ParamId = InGraph->FindParamPinId(V.Key);
680   Если (ParamId.IsValid())
682     Вызывает EvalContext.ConnectedOutputParamIds.Add(ParamId)
687 Объявляет — auto ExpressionEvalContext = &EvalContext;
688 Вызывает InGraph->Traverse([&, ExpressionEvalContext](UTG_Node* n, int32_t i, int32_t l) { FTG_Evaluation::EvaluateNode(n, ExpressionEvalContext); })
694 Перебор — for (auto V : InContext->Outputs.VarArguments)
696   Объявляет — auto ParamId = InGraph->FindParamPinId(V.Key);
697   Если (ParamId.IsValid())
699     Объявляет — auto TheVar = InGraph->GetVar(ParamId);
700     Если (TheVar)
702       Вызывает V.Value.Var->ShareData(*TheVar)
```

<a id="sym-817457"></a>

## FTG_Evaluation::EvaluateGraph::__anonbb3206f90102

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 689 · function

```
FTG_Evaluation::EvaluateGraph::__anonbb3206f90102(UTG_Node* n, int32_t i, int32_t l)
```

Лямбда AST · строки 689–691

```
688 Захват лямбды — [&, ExpressionEvalContext]
690 Вызывает FTG_Evaluation::EvaluateNode(n, ExpressionEvalContext)
```

<a id="sym-817458"></a>

## FTG_Evaluation::EvaluateNodeArray

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 708 · function

```
void FTG_Evaluation::EvaluateNodeArray(UTG_Node * InNode,const TArray<TObjectPtr<UTG_Pin>> & ArrayInputs,const TArray<TObjectPtr<UTG_Pin>> & NonArrayPins,int MaxCount,FTG_EvaluationContext * InContext)
```

AST · строки 708–828

```
711 Вызывает check(!ArrayInputs.IsEmpty())
712 Вызывает check(MaxCount > 0)
715 Объявляет — TMap<FName, FTG_VariantArray> ArrayOutputs;
720 Перебор — for (UTG_Pin* Pin : NonArrayPins)
722   Объявляет — FTG_Argument Arg = Pin->GetArgument();
723   Объявляет — const auto VarId = Pin->GetVarId();
724   Объявляет — FTG_Var* Var = InContext->Graph->GetVar(VarId);
726   Если (Arg.IsOutput())
728     Объявляет — FTG_VariantArray ArrayOutput;
729     Если (Var->IsArray())
730       Записывает в ArrayOutput значение Var->GetAs<FTG_VariantArray>()
731     Вызывает ArrayOutput.SetNum(MaxCount)
732     Вызывает ArrayOutputs.Add(Arg.GetName(), std::move(ArrayOutput))
735   Вызывает FTG_Evaluation::TransferVarToPin(Pin, InContext, -1)
738 Цикл — for (int VarIndex = 0; VarIndex < MaxCount; VarIndex++)
740   Объявляет — FTG_Variant::EType CommonVariantType = FTG_Variant::EType::Invalid;
743   Цикл — for (int ArrayIndex = 0; ArrayIndex < ArrayInputs.Num(); ArrayIndex++)
745     Объявляет — UTG_Pin* ArrayPin = ArrayInputs[ArrayIndex];
746     Объявляет — FTG_Var* Var = InContext->Graph->GetVar(ArrayPin->GetVarId());
747     Вызывает check(Var && Var->IsArray())
748     Объявляет — const FTG_VariantArray& VarArray = Var->GetAs<FTG_VariantArray>();
754     Объявляет — int VarArrayIndex = FMath::Min(VarIndex, VarArray.Num() - 1);
756     Если (VarIndex >= VarArray.Num() && VarArray.Num() > 1)
758       Объявляет — FString ErrorMsg = FString::Printf(TEXT("Input array mismatch. Array input %s has total number of %d items but the maximum input array length for the node is: %d"), *ArrayPin->GetArgumentName().ToString(), VarArray.Num(), MaxCount);
760       Вызывает TextureGraphEngine::GetErrorReporter(InContext->Cycle->GetMix()) ->ReportWarning((int32)ETextureGraphErrorType::INPUT_ARRAY_WARNING, ErrorMsg, InNode)
764     Объявляет — const FTG_Variant& Variant = VarArray.GetArray()[VarArrayIndex];
765     Если (Variant.GetType() > CommonVariantType)
766       Записывает в CommonVariantType значение Variant.GetType()
768     Вызывает FTG_Evaluation::TransferVarToPin(ArrayPin, InContext, VarArrayIndex)
772   Объявляет — UTG_Expression* Expression = InNode->GetExpression();
773   Вызывает Expression->ResetCommonInputVariantType(CommonVariantType)
776   Вызывает Expression->SetupAndEvaluate(InContext)
778   Перебор — for (auto& OutputVar : InContext->Outputs.VarArguments)
780     Объявляет — FTG_VariantArray* ArrayOutput = ArrayOutputs.Find(OutputVar.Key);
781     Вызывает check(ArrayOutput && ArrayOutput->Num() > VarIndex)
783     Объявляет — FString FromType = OutputVar.Value.Argument.GetCPPTypeName().ToString();
784     Объявляет — FString ToType = TEXT("FTG_Variant");
787     Если (FromType.Find(ToType) != 0)
789       Объявляет — FName FromToName = MakeConvertKey(FName(*FromType), FName(*ToType));
790       Объявляет — VarConverter* Converter = DefaultConverters.Find(FromToName);
791       Вызывает check(Converter)
793       Объявляет — FTG_Var VariantVar;
794       Объявляет — FTG_Variant Variant;
795       Вызывает VariantVar.SetAs<FTG_Variant>(Variant)
797       Объявляет — FTG_Evaluation::VarConverterInfo Info;
798       Записывает в Info.Context значение InContext
799       Записывает в Info.InVar значение OutputVar.Value.Var
800       Записывает в Info.OutVar значение &VariantVar
801       Записывает в Info.Index значение -1
803       Вызывает (*Converter)(Info)
806       Вызывает ArrayOutput->Set(VarIndex, VariantVar.GetAs<FTG_Variant>())
808     Иначе
808       Если (FromType == TEXT("FTG_VariantArray"))
810         Вызывает ArrayOutput->CopyFrom(OutputVar.Value.Var->GetAs<FTG_VariantArray>())
812       Иначе
814         Вызывает ArrayOutput->Set(VarIndex, OutputVar.Value.Var->GetAs<FTG_Variant>())
821 Перебор — for (auto& OutputVar : InContext->Outputs.VarArguments)
823   Объявляет — FTG_VariantArray* ArrayOutput = ArrayOutputs.Find(OutputVar.Key);
824   Вызывает OutputVar.Value.Var->ResetAs<FTG_VariantArray>()
825   Вызывает OutputVar.Value.Var->SetAs<FTG_VariantArray>(*ArrayOutput)
826   Вызывает OutputVar.Value.Var->SetArray()
```

<a id="sym-817459"></a>

## FTG_Evaluation::EvaluateNode

Plugins/TextureGraph/Source/TextureGraph/Private/TG_GraphEvaluation.cpp, строка 830 · function

```
void FTG_Evaluation::EvaluateNode(UTG_Node * InNode,FTG_EvaluationContext * InContext)
```

AST · строки 830–865

```
832 Объявляет — const auto Expression = InNode->GetExpression();
833 Если (Expression)
835   Записывает в InContext->CurrentNode значение InNode
838   Вызывает InContext->Inputs.Empty()
839   Вызывает InContext->Outputs.Empty()
841   Объявляет — TArray<TObjectPtr<UTG_Pin>> ArrayInputs, NonArrayPins;
842   Объявляет — int MaxCount = FilterArrayInputs(InContext, InNode->Pins, ArrayInputs, NonArrayPins);
844   Если (ArrayInputs.IsEmpty())
847     Перебор — for (UTG_Pin* Pin : InNode->Pins)
849       Вызывает FTG_Evaluation::TransferVarToPin(Pin, InContext, -1)
853     Вызывает Expression->SetupAndEvaluate(InContext)
855   Иначе
857     Вызывает EvaluateNodeArray(InNode, ArrayInputs, NonArrayPins, MaxCount, InContext)
861   Вызывает InNode->GetGraph()->NotifyNodePostEvaluate(InNode, InContext)
863   Записывает в InContext->CurrentNode значение nullptr
```

<a id="sym-817460"></a>

## TG_HashName

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Hash.cpp, строка 6 · function

```
FTG_Hash TG_HashName(FTG_Name & Name)
```

AST · строки 6–9

```
8 Возвращает FTextLocalizationResource::HashString(Name.ToString())
```

<a id="sym-817461"></a>

## TG_Hash

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Hash.cpp, строка 11 · function

```
FTG_Hash TG_Hash(FTG_Hash H)
```

AST · строки 11–14

```
13 Возвращает std::hash<FTG_Hash>{}(H)
```

<a id="sym-817462"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Hash.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-817463"></a>

## TG_MakeNameUniqueInCollection

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Hash.cpp, строка 21 · function

```
FName TG_MakeNameUniqueInCollection(FName CandidateName,const TArray<FName> & Collection,FName RecursionPreFix,int32 RecursionCount)
```

AST · строки 21–38

```
23 Объявляет — FName Tested = CandidateName;
24 Если (RecursionCount > 0)
26   Записывает в Tested значение FName(CandidateName.ToString() + RecursionPreFix.ToString() + FString::FromInt(RecursionCount))
28 Объявляет — auto Found = Collection.Find(Tested);
29 Если (Found == INDEX_NONE)
31   Возвращает Tested
33 Иначе
35   Операция — ++RecursionCount
36   Возвращает TG_MakeNameUniqueInCollection(CandidateName, Collection, RecursionPreFix, RecursionCount)
```

<a id="sym-817464"></a>

## FTG_HelperFunctions::GetTexturedOutputs

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 17 · function

```
TArray<BlobPtr> FTG_HelperFunctions::GetTexturedOutputs(const UTG_Node * Node,FTG_EvaluationContext * TextureConversionContext)
```

AST · строки 17–63

```
20 Объявляет — TArray<BlobPtr> Outputs;
22 Если (Node)
24   Объявляет — auto OutPinIds = Node->GetOutputPinIds();
25   Перебор — for (auto Id : OutPinIds)
29     Объявляет — auto Pin = Node->GetGraph()->GetPin(Id);
30     Объявляет — FTG_Texture Texture;
31     Вызывает Pin->GetValue(Texture)
33     Если (Texture && Texture.RasterBlob)
35       Вызывает Outputs.Add(Texture.RasterBlob)
38     Иначе
38       Если (TextureConversionContext != nullptr)
40         Объявляет — UTG_Expression_Output* OutputExpression = Cast<UTG_Expression_Output>(Node->GetExpression());
42         Если (OutputExpression)
44           Объявляет — BufferDescriptor DesiredDesc = OutputExpression->Output.EditTexture().GetBufferDescriptor();
45           Если (DesiredDesc.Width == 0 || DesiredDesc.Height == 0)
47             Объявляет — FTG_OutputSettings& OutputSetting = OutputExpression->OutputSettings;
49             Записывает в DesiredDesc значение T_FlatColorTexture::GetFlatColorDesc("Output")
50             Записывает в DesiredDesc.Width значение (uint32)OutputSetting.Width
51             Записывает в DesiredDesc.Height значение (uint32)OutputSetting.Height
55           Объявляет — auto ConvertedTexture = OutputExpression->Source.GetTexture(TextureConversionContext, FTG_Texture::GetBlack(), &DesiredDesc);
56           Вызывает Outputs.Add(ConvertedTexture.RasterBlob)
62 Возвращает Outputs
```

<a id="sym-817465"></a>

## FTG_HelperFunctions::EnsureOutputIsTexture

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 65 · function

```
void FTG_HelperFunctions::EnsureOutputIsTexture(MixUpdateCyclePtr Cycle,UTG_Node * Node)
```

AST · строки 65–94

```
67 Вызывает check(Cycle)
69 Объявляет — TMap<UTG_Pin*, FTG_Texture*> Textures;
71 Если (Node)
73   Объявляет — auto OutPinIds = Node->GetOutputPinIds();
74   Перебор — for (auto Id : OutPinIds)
76     Объявляет — auto Pin = Node->GetGraph()->GetPin(Id);
77     Объявляет — auto TypeName = Pin->GetArgument().GetCPPTypeName().ToString();
79     Если (TypeName.Contains("FTG_Variant"))
81       Объявляет — auto Var = Node->GetGraph()->GetVar(Id);
82       Если (Var != nullptr)
84         Объявляет — FTG_Variant Variant = Var->EditAs<FTG_Variant>();
85         Объявляет — FTG_EvaluationContext EvaluationContext;
86         Записывает в EvaluationContext.Cycle значение Cycle
89         Записывает в Variant.EditTexture() значение Variant.GetTexture(&EvaluationContext)
```

<a id="sym-817466"></a>

## FTG_HelperFunctions::InitExportBatch

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 96 · function

```
JobBatchPtr FTG_HelperFunctions::InitExportBatch(UTextureGraphBase * InTextureGraph,FString ExportPath,FString AssetName,FExportSettings & TargetExportSettings,bool OverrideExportPath,bool OverwriteTextures,bool ExportAllOutputs,bool bSave)
```

AST · строки 96–197

```
99 Объявляет — FString ErrorMessage = "";
100 Объявляет — bool AnyValidExport = false;
101 Вызывает TargetExportSettings.Reset()
103 Объявляет — FInvalidationDetails Details;
104 Вызывает Details.All()
105 Записывает в Details.Mix значение InTextureGraph
106 Записывает в Details.bExporting значение true
107 Объявляет — auto Batch = JobBatch::Create(Details);
109 Объявляет — MixUpdateCyclePtr Cycle = Batch->GetCycle();
110 Вызывает InTextureGraph->Update(Cycle)
112 Вызывает InTextureGraph->Graph()->ForEachNodes([=,&TargetExportSettings, &ErrorMessage , &AnyValidExport](const UTG_Node* Node, uint32 Index) { UTG_Expression_Output* TargetExpression = Cast<UTG_Expression_Output>(Node->GetExpression()); if (TargetExpression) { FTG_OutputSettings& OutputSettings = TargetExpression->OutputSettings; if (TargetExpression->GetShouldExport() || ExportAllOutputs) { FTG_EvaluationContext EvaluationContext; EvaluationContext.Cycle = Batch->GetCycle(); auto ExportBlobs = FTG_HelperFunctions::GetTexturedOutputs(Node, &EvaluationContext); FString Path = OutputSettings.FolderPath.ToString(); if (OverrideExportPath) { Path = ExportPath; } FString FileName = AssetName.IsEmpty() ? OutputSettings.GetFullOutputName() : AssetName; FString PathErrors; bool IsPathValid = TextureExporter::IsFilePathValid(FName(*FileName), FName(*Path), PathErrors); bool IsPackageValid = TextureExporter::IsPackageNameValid(Path, FileName); bool HasOutputs = ExportBlobs.Num() > 0; if (HasOutputs && IsPathValid && IsPackageValid) { TiledBlobPtr Output = std::static_pointer_cast<TiledBlob>(ExportBlobs[0]);//Dealing with one output per Node for now FExportMapSettings MapSettings = TextureExporter::GetExportSettingsForTarget(TargetExportSettings, std::static_pointer_cast<TiledBlob>(Output), *FileName); MapSettings.Name = FName(*FileName); MapSettings.Path = Path; MapSettings.UseOverridePath = OverrideExportPath; MapSettings.OverwriteTextures = OverwriteTextures; MapSettings.LODGroup = OutputSettings.LODGroup; MapSettings.Compression = OutputSettings.Compression; MapSettings.IsSRGB = OutputSettings.bSRGB; MapSettings.Width = (int32)OutputSettings.Width; MapSettings.Height = (int32)OutputSettings.Height; MapSettings.bSave = bSave; TargetExportSettings.ExportPreset.push_back(std::pair<FName, FExportMapSettings>{ MapSettings.Name, MapSettings }); AnyValidExport = true; } else { //Log Error to Error System if (!HasOutputs) { ErrorMessage += FString::Format(TEXT("Texture Export Error : No valid output found for OutputSetting {0}"), { OutputSettings.OutputName.ToString() }); ErrorMessage += "\n"; } if (!IsPathValid) { ErrorMessage += FString::Format(TEXT("Texture Export Error : {0} OutputSettings Node: {1}"), { PathErrors, OutputSettings.OutputName.ToString() }); ErrorMessage += "\n"; } if (!IsPackageValid) { FString Error = "Invalid Package name"; ErrorMessage += FString::Format(TEXT("Texture Export Error : {0} OutputSettings Node: {1}"), { Error, OutputSettings.OutputName.ToString() }); ErrorMessage += "\n"; } } } } })
181 Если (!ErrorMessage.IsEmpty())
183   Записывает в ErrorMessage значение ErrorMessage.LeftChop(1)
184   Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::UNSUPPORTED_TYPE);
185   Вызывает TextureGraphEngine::GetErrorReporter(InTextureGraph)->ReportError(ErrorType, ErrorMessage, nullptr)
187   Вызывает FMessageLog("PIE").Error() ->AddToken(FTextToken::Create(FText::FromString(ErrorMessage)))
190   Если (!AnyValidExport)
192     Возвращает nullptr
196 Возвращает Batch
```

<a id="sym-817467"></a>

## FTG_HelperFunctions::InitExportBatch::__anon2234f5080102

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 113 · function

```
FTG_HelperFunctions::InitExportBatch::__anon2234f5080102(const UTG_Node* Node, uint32 Index)
```

Лямбда AST · строки 113–179

```
112 Захват лямбды — [=,&TargetExportSettings, &ErrorMessage , &AnyValidExport]
114 Объявляет — UTG_Expression_Output* TargetExpression = Cast<UTG_Expression_Output>(Node->GetExpression());
115 Если (TargetExpression)
117   Объявляет — FTG_OutputSettings& OutputSettings = TargetExpression->OutputSettings;
119   Если (TargetExpression->GetShouldExport() || ExportAllOutputs)
121     Объявляет — FTG_EvaluationContext EvaluationContext;
122     Записывает в EvaluationContext.Cycle значение Batch->GetCycle()
124     Объявляет — auto ExportBlobs = FTG_HelperFunctions::GetTexturedOutputs(Node, &EvaluationContext);
126     Объявляет — FString Path = OutputSettings.FolderPath.ToString();
127     Если (OverrideExportPath)
129       Записывает в Path значение ExportPath
132     Объявляет — FString FileName = AssetName.IsEmpty() ? OutputSettings.GetFullOutputName() : AssetName;
134     Объявляет — FString PathErrors;
135     Объявляет — bool IsPathValid = TextureExporter::IsFilePathValid(FName(*FileName), FName(*Path), PathErrors);
136     Объявляет — bool IsPackageValid = TextureExporter::IsPackageNameValid(Path, FileName);
138     Объявляет — bool HasOutputs = ExportBlobs.Num() > 0;
140     Если (HasOutputs && IsPathValid && IsPackageValid)
142       Объявляет — TiledBlobPtr Output = std::static_pointer_cast<TiledBlob>(ExportBlobs[0]);
143       Объявляет — FExportMapSettings MapSettings = TextureExporter::GetExportSettingsForTarget(TargetExportSettings, std::static_pointer_cast<TiledBlob>(Output), *FileName);
144       Записывает в MapSettings.Name значение FName(*FileName)
145       Записывает в MapSettings.Path значение Path
146       Записывает в MapSettings.UseOverridePath значение OverrideExportPath
147       Записывает в MapSettings.OverwriteTextures значение OverwriteTextures
148       Записывает в MapSettings.LODGroup значение OutputSettings.LODGroup
149       Записывает в MapSettings.Compression значение OutputSettings.Compression
150       Записывает в MapSettings.IsSRGB значение OutputSettings.bSRGB
151       Записывает в MapSettings.Width значение (int32)OutputSettings.Width
152       Записывает в MapSettings.Height значение (int32)OutputSettings.Height
153       Записывает в MapSettings.bSave значение bSave
154       Вызывает TargetExportSettings.ExportPreset.push_back(std::pair<FName, FExportMapSettings>{ MapSettings.Name, MapSettings })
155       Записывает в AnyValidExport значение true
157     Иначе
160       Если (!HasOutputs)
162         Обновляет ErrorMessage операцией += с FString::Format(TEXT("Texture Export Error : No valid output found for OutputSetting {0}"), { OutputSettings.OutputName.ToString() })
163         Обновляет ErrorMessage операцией += с "\n"
165       Если (!IsPathValid)
167         Обновляет ErrorMessage операцией += с FString::Format(TEXT("Texture Export Error : {0} OutputSettings Node: {1}"), { PathErrors, OutputSettings.OutputName.ToString() })
168         Обновляет ErrorMessage операцией += с "\n"
170       Если (!IsPackageValid)
172         Объявляет — FString Error = "Invalid Package name";
173         Обновляет ErrorMessage операцией += с FString::Format(TEXT("Texture Export Error : {0} OutputSettings Node: {1}"), { Error, OutputSettings.OutputName.ToString() })
174         Обновляет ErrorMessage операцией += с "\n"
```

<a id="sym-817468"></a>

## FTG_HelperFunctions::ExportAsync

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 199 · function

```
AsyncInt FTG_HelperFunctions::ExportAsync(UTextureGraphBase * InTextureGraph,FString ExportPath,FString AssetName,FExportSettings & TargetExportSettings,bool OverrideExportPath,bool OverwriteTextures,bool ExportAllOutputs,bool bSave)
```

AST · строки 199–236

```
203 Объявляет — TSharedRef<FExportSettings> SessionSettings = MakeShared<FExportSettings>(TargetExportSettings);
205 Объявляет — JobBatchPtr Batch = InitExportBatch(InTextureGraph, ExportPath, AssetName, *SessionSettings, OverrideExportPath, OverwriteTextures, ExportAllOutputs, bSave);
207 Если (!Batch)
210   Вызывает Util::OnGameThread([Sess = SessionSettings]() { Sess->OnDone.ExecuteIfBound(); })
211   Возвращает cti::make_ready_continuable<int32>(0)
214 Возвращает RenderAsync(InTextureGraph, Batch) .then([InTextureGraph, SessionSettings, ExportPath](auto result) mutable { return TextureExporter::ExportAsUAsset(InTextureGraph, SessionSettings, ExportPath); }) .then([InTextureGraph, SessionSettings](int32 NumExports) mutable { if (IsValid(InTextureGraph)) { InTextureGraph->InvalidateAll(); } // Add analytics tag if (FEngineAnalytics::IsAvailable()) { TArray<FAnalyticsEventAttribute> Attributes; Attributes.Add(FAnalyticsEventAttribute(TEXT("NumExports"), NumExports)); // Send Analytics event FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.TextureGraph.Export"), Attributes); } return NumExports; })
```

<a id="sym-817469"></a>

## FTG_HelperFunctions::ExportAsync::__anon2234f5080202

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 210 · function

```
FTG_HelperFunctions::ExportAsync::__anon2234f5080202()
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [Sess = SessionSettings]
210 Вызывает Sess->OnDone.ExecuteIfBound()
```

<a id="sym-817470"></a>

## FTG_HelperFunctions::ExportAsync::__anon2234f5080302

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 216 · function

```
FTG_HelperFunctions::ExportAsync::__anon2234f5080302(auto result)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [InTextureGraph, SessionSettings, ExportPath]
217 Возвращает TextureExporter::ExportAsUAsset(InTextureGraph, SessionSettings, ExportPath)
```

<a id="sym-817471"></a>

## FTG_HelperFunctions::ExportAsync::__anon2234f5080402

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 220 · function

```
FTG_HelperFunctions::ExportAsync::__anon2234f5080402(int32 NumExports)
```

Лямбда AST · строки 220–235

```
219 Захват лямбды — [InTextureGraph, SessionSettings]
221 Если (IsValid(InTextureGraph))
223   Вызывает InTextureGraph->InvalidateAll()
227 Если (FEngineAnalytics::IsAvailable())
229   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
230   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("NumExports"), NumExports))
232   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.TextureGraph.Export"), Attributes)
234 Возвращает NumExports
```

<a id="sym-817472"></a>

## FTG_HelperFunctions::InitTargets

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 238 · function

```
void FTG_HelperFunctions::InitTargets(UTextureGraphBase * InTextureGraph)
```

AST · строки 238–263

```
240 Вызывает TextureGraphEngine::RegisterErrorReporter(InTextureGraph, std::make_shared<FTextureGraphErrorReporter>())
243 Объявляет — int num = 1;
244 Объявляет — UMixSettings* Settings = InTextureGraph->GetSettings();
245 Вызывает Settings->FreeTargets()
246 Вызывает Settings->InitTargets(num)
249 Цикл — for (size_t i = 0; i < num; i++)
251   Объявляет — TargetTextureSetPtr target = std::make_unique<TargetTextureSet>( (int32)i, TEXT(""), nullptr, InTextureGraph->Width(), InTextureGraph->Height() );
259   Вызывает target->Init()
261   Вызывает Settings->SetTarget(i, target)
```

<a id="sym-817473"></a>

## FTG_HelperFunctions::InitRenderBatch

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 265 · function

```
JobBatchPtr FTG_HelperFunctions::InitRenderBatch(UTextureGraphBase * InTextureGraph,JobBatchPtr ExistingBatch)
```

AST · строки 265–287

```
268 Объявляет — JobBatchPtr NewBatch = nullptr;
269 Объявляет — JobBatchPtr Batch = ExistingBatch;
271 Если (!ExistingBatch)
273   Объявляет — FInvalidationDetails Details;
274   Вызывает Details.All()
275   Записывает в Details.Mix значение InTextureGraph
277   Записывает в NewBatch значение JobBatch::Create(Details)
278   Объявляет — MixUpdateCyclePtr Cycle = NewBatch->GetCycle();
281   Вызывает InTextureGraph->Update(Cycle)
283   Записывает в Batch значение NewBatch
286 Возвращает Batch
```

<a id="sym-817474"></a>

## FTG_HelperFunctions::RenderAsync

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 289 · function

```
AsyncBool FTG_HelperFunctions::RenderAsync(UTextureGraphBase * InTextureGraph,JobBatchPtr ExistingBatch)
```

AST с фрагментами · строки 289–374

```
291 Объявляет — JobBatchPtr Batch = InitRenderBatch(InTextureGraph, ExistingBatch);
293 Если (!Batch)
295   Возвращает cti::make_ready_continuable(true)
298 Объявляет — std::atomic_bool* IsMixRendered = new std::atomic_bool(false);
299 Объявляет — std::mutex* mutex = new std::mutex();
304 Вызывает Util::OnBackgroundThread([=]() { { /// Lock the mutex so that the Batch->OnDone callback doesn't get executed past the /// *IsMixRendered = true atomic flag set std::unique_lock<std::mutex> lock(*mutex); /// Lock the engine if (TextureGraphEngine::IsTestMode()) TextureGraphEngine::Lock(); /// We must get out of the loop if the engine is being destroyed. This can happen /// when an test has offended the time limit for the test. Can result in tests exiting /// and calling TextureGraphEngine::Destroy even though this loop might still be running. /// We need a safe passage out of this. while (!*IsMixRendered && !TextureGraphEngine::IsDestroying()) { Util::OnGameThread([]() { if (!TextureGraphEngine::IsDestroying()) TextureGraphEngine::Update(0); }); std::this_thread::sleep_for(std::chrono::milliseconds(10)); } /// Unlock it if (TextureGraphEngine::IsTestMode()) TextureGraphEngine::Unlock(); } })
336 Возвращает cti::make_continuable<bool>([=](auto&& promise) mutable { Batch->OnDone([=, FWD_PROMISE(promise)](JobBatch*) mutable { /// We need to do this on the background thread because we can potentially have a deadlock /// where this thread blocks on the mutex wait and the TextureGraphEngine::Update above is waiting /// for Util::OnGameThread update. This situation cannot be allowed to happen Util::OnBackgroundThread([=, FWD_PROMISE(promise)]() mutable { /// Set the atomic so that the loop above with TextureGraphEngine::Update can exit /// and release the mutex that we're going to acquire below *IsMixRendered = true; { std::unique_lock<std::mutex> lock(*mutex); delete IsMixRendered; IsMixRendered = nullptr; } delete mutex; mutex = nullptr; Util::OnGameThread([=, FWD_PROMISE(promise)]() mutable { promise.set_value(true); }); }); }); if (Batch) { Util::OnGameThread([=]() { TextureGraphEngine::GetScheduler()->AddBatch(Batch); }); } })
```

<a id="sym-817475"></a>

## FTG_HelperFunctions::RenderAsync::__anon2234f5080502

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 305 · function

```
FTG_HelperFunctions::RenderAsync::__anon2234f5080502()
```

Лямбда AST · строки 305–334

```
304 Захват лямбды — [=]
309 Объявляет — std::unique_lock<std::mutex> lock(*mutex);
312 Если (TextureGraphEngine::IsTestMode())
313   Вызывает TextureGraphEngine::Lock()
319 Цикл с условием — while (!*IsMixRendered && !TextureGraphEngine::IsDestroying())
321   Вызывает Util::OnGameThread([]() { if (!TextureGraphEngine::IsDestroying()) TextureGraphEngine::Update(0); })
327   Вызывает std::this_thread::sleep_for(std::chrono::milliseconds(10))
331 Если (TextureGraphEngine::IsTestMode())
332   Вызывает TextureGraphEngine::Unlock()
```

<a id="sym-817476"></a>

## FTG_HelperFunctions::RenderAsync::__anon2234f5080502::__anon2234f5080602

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 322 · function

```
FTG_HelperFunctions::RenderAsync::__anon2234f5080502::__anon2234f5080602()
```

Лямбда AST · строки 322–325

```
321 Захват лямбды — []
323 Если (!TextureGraphEngine::IsDestroying())
324   Вызывает TextureGraphEngine::Update(0)
```

<a id="sym-817477"></a>

## FTG_HelperFunctions::RenderAsync::__anon2234f5080702

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 337 · function

```
FTG_HelperFunctions::RenderAsync::__anon2234f5080702(auto&& promise)
```

Лямбда AST с фрагментами · строки 337–373

```
336 Захват лямбды — [=]
338 Вызывает Batch->OnDone([=, FWD_PROMISE(promise)](JobBatch*) mutable { /// We need to do this on the background thread because we can potentially have a deadlock /// where this thread blocks on the mutex wait and the TextureGraphEngine::Update above is waiting /// for Util::OnGameThread update. This situation cannot be allowed to happen Util::OnBackgroundThread([=, FWD_PROMISE(promise)]() mutable { /// Set the atomic so that the loop above with TextureGraphEngine::Update can exit /// and release the mutex that we're going to acquire below *IsMixRendered = true; { std::unique_lock<std::mutex> lock(*mutex); delete IsMixRendered; IsMixRendered = nullptr; } delete mutex; mutex = nullptr; Util::OnGameThread([=, FWD_PROMISE(promise)]() mutable { promise.set_value(true); }); }); })
366 Если (Batch)
368   Вызывает Util::OnGameThread([=]() { TextureGraphEngine::GetScheduler()->AddBatch(Batch); })
```

<a id="sym-817478"></a>

## FTG_HelperFunctions::RenderAsync::__anon2234f5080702::__anon2234f5080802

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 339 · function

```
FTG_HelperFunctions::RenderAsync::__anon2234f5080702::__anon2234f5080802(JobBatch*)
```

Лямбда AST с фрагментами · строки 339–364

```
338 Захват лямбды — [=, FWD_PROMISE
343 Вызывает Util::OnBackgroundThread([=, FWD_PROMISE(promise)]() mutable { /// Set the atomic so that the loop above with TextureGraphEngine::Update can exit /// and release the mutex that we're going to acquire below *IsMixRendered = true; { std::unique_lock<std::mutex> lock(*mutex); delete IsMixRendered; IsMixRendered = nullptr; } delete mutex; mutex = nullptr; Util::OnGameThread([=, FWD_PROMISE(promise)]() mutable { promise.set_value(true); }); })
```

<a id="sym-817479"></a>

## FTG_HelperFunctions::RenderAsync::__anon2234f5080702::__anon2234f5080802::__anon2234f5080902

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 344 · function

```
FTG_HelperFunctions::RenderAsync::__anon2234f5080702::__anon2234f5080802::__anon2234f5080902()
```

Лямбда AST с фрагментами · строки 344–363

```
343 Захват лямбды — [=, FWD_PROMISE
347 Записывает в *IsMixRendered значение true
350 Объявляет — std::unique_lock<std::mutex> lock(*mutex);
352 Операция — delete IsMixRendered
353 Записывает в IsMixRendered значение nullptr
356 Операция — delete mutex
357 Записывает в mutex значение nullptr
359 Вызывает Util::OnGameThread([=, FWD_PROMISE(promise)]() mutable { promise.set_value(true); })
```

<a id="sym-817480"></a>

## FTG_HelperFunctions::RenderAsync::__anon2234f5080702::__anon2234f5080802::__anon2234f5080902::__anon2234f5080a02

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 360 · function

```
FTG_HelperFunctions::RenderAsync::__anon2234f5080702::__anon2234f5080802::__anon2234f5080902::__anon2234f5080a02()
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [=, FWD_PROMISE
361 Вызывает promise.set_value(true)
```

<a id="sym-817481"></a>

## FTG_HelperFunctions::RenderAsync::__anon2234f5080702::__anon2234f5080b02

Plugins/TextureGraph/Source/TextureGraph/Private/TG_HelperFunctions.cpp, строка 369 · function

```
FTG_HelperFunctions::RenderAsync::__anon2234f5080702::__anon2234f5080b02()
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [=]
370 Вызывает TextureGraphEngine::GetScheduler()->AddBatch(Batch)
```

<a id="sym-817482"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Material.cpp, строка 10 · function

```
FString TG_Var_LogValue(FTG_Material & Value)
```

AST · строки 10–13

```
12 Возвращает FString::Printf(TEXT("FTG_Material %s"), (*Value.AssetPath.ToString()))
```

<a id="sym-817483"></a>

## FTG_Material::IsValid

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Material.cpp, строка 15 · function

```
bool FTG_Material::IsValid() const
```

Возвращает результат AssetPath.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает AssetPath.IsValid()
```

<a id="sym-817484"></a>

## FTG_Material::GetMaterial

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Material.cpp, строка 20 · function

```
UMaterialInterface * FTG_Material::GetMaterial() const
```

AST · строки 20–23

```
22 Возвращает Cast<UMaterialInterface>(AssetPath.TryLoad())
```

<a id="sym-817485"></a>

## FTG_Material::SetMaterial

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Material.cpp, строка 25 · function

```
void FTG_Material::SetMaterial(UMaterialInterface * InMaterial)
```

AST · строки 25–35

```
27 Если (InMaterial)
29   Записывает в AssetPath значение FSoftObjectPath(InMaterial)
31 Иначе
33   Вызывает AssetPath.Reset()
```

<a id="sym-817486"></a>

## FTG_Material::ResetTexturePath

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Material.cpp, строка 37 · function

```
void FTG_Material::ResetTexturePath()
```

Передаёт управление AssetPath.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает AssetPath.Reset()
```

<a id="sym-817487"></a>

## operator <<

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Material.cpp, строка 42 · function

```
FArchive & operator <<(FArchive & Ar,FTG_Material & T)
```

Границы Ctags · строки 42–49

```
44 Вызывает Ar.UsingCustomVersion(FTG_CustomVersion::GUID)
46 Операция — Ar << T.AssetPath
48 Возвращает Ar
```

<a id="sym-817488"></a>

## FTG_Material::Serialize

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Material.cpp, строка 51 · function

```
bool FTG_Material::Serialize(FArchive & Ar)
```

AST · строки 51–55

```
53 Операция — Ar << *this
54 Возвращает true
```

<a id="sym-817489"></a>

## UTG_Node::GetGraph

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 11 · function

```
UTG_Graph * UTG_Node::GetGraph() const
```

AST · строки 11–11

```
11 Возвращает Cast<UTG_Graph>(GetOuter())
```

<a id="sym-817490"></a>

## UTG_Node::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 13 · function

```
bool UTG_Node::Validate(MixUpdateCyclePtr Cycle)
```

AST · строки 13–29

```
16 Если (!WarningStack.IsEmpty())
18   Объявляет — UMixInterface* ParentMix = Cast<UMixInterface>(GetOutermostObject());
19   Перебор — for (auto Warning : WarningStack)
21     Объявляет — auto ErrorType = static_cast<int32>(ETextureGraphErrorType::NODE_WARNING);
22     Объявляет — FTextureGraphErrorReport Report = TextureGraphEngine::GetErrorReporter(ParentMix)->ReportWarning(ErrorType, Warning.ToString(), this);
27 Возвращает Expression->Validate(Cycle)
```

<a id="sym-817491"></a>

## UTG_Node::GetNodeName

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 31 · function

```
FTG_Name UTG_Node::GetNodeName() const
```

AST · строки 31–34

```
33 Возвращает GetExpression()->GetTitleName()
```

<a id="sym-817492"></a>

## UTG_Node::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 37 · function

```
void UTG_Node::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление UE_LOGF с аргументами LogTextureGraph, VeryVerbose, "UTG_Node::PostEditChangeProperty.". Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "UTG_Node::PostEditChangeProperty.")
```

<a id="sym-817493"></a>

## UTG_Node::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 42 · function

```
void UTG_Node::PostEditUndo()
```

AST · строки 42–47

```
44 Вызывает OnPostUndo()
46 Вызывает UObject::PostEditUndo()
```

<a id="sym-817494"></a>

## UTG_Node::OnPostUndo

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 49 · function

```
void UTG_Node::OnPostUndo()
```

AST · строки 49–67

```
51 Если (IsValidChecked(this))
55   Перебор — for (const auto& Pin : Pins)
58     Если (!(Pin->IsInput() && Pin->IsArgTexture() && Expression && Expression->IgnoreInputTextureOnUndo()))
60       Объявляет — auto Arg = Pin->GetArgument();
61       Вызывает Pin->EditSelfVar()->CopyFrom(GetExpression(), Arg)
65   Записывает в Signature значение GetExpression()->GetSignature()
```

<a id="sym-817495"></a>

## UTG_Node::GetPinAliasNames

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 70 · function

```
TArray<FName> UTG_Node::GetPinAliasNames(uint8 InAccessFilter) const
```

AST · строки 70–81

```
72 Объявляет — TArray<FName> Names;
74 Перебор — for (auto Pin : Pins)
76   Если (Pin && Pin->Argument.ArgumentType.MatchAccessFilter(InAccessFilter))
77     Вызывает Names.Add(Pin->GetAliasName())
80 Возвращает Names
```

<a id="sym-817496"></a>

## UTG_Node::ValidateGeneratePinAliasName

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 84 · function

```
FName UTG_Node::ValidateGeneratePinAliasName(FName CandidateName,const FTG_Id & PinId) const
```

AST · строки 84–126

```
87 Объявляет — const UTG_Pin* TestedPin = Pins[PinId.PinIdx()];
88 Объявляет — uint8 Filter = 0;
89 Если (TestedPin->IsOutput())
91   Записывает в Filter значение AccessToUint8(OutputBitMask)
96 Объявляет — TArray<FName> Names = GetPinAliasNames(Filter);
98 Вызывает Names.Remove(CandidateName)
102 Если (TestedPin->IsParam())
104   Объявляет — TArray<FName> ParamNames = GetGraph()->GetParamNames();
105   Перебор — for (auto Param : ParamNames)
107     Если (PinId != GetGraph()->FindParamPinId(Param))
109       Вызывает Names.Add(Param)
114 Объявляет — auto CheckedName = TG_MakeNameUniqueInCollection(CandidateName, Names);
115 Если (CheckedName == CandidateName)
119   Возвращает CandidateName
121 Иначе
124   Возвращает CheckedName
```

<a id="sym-817497"></a>

## UTG_Node::ValidateGenerateConformer

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 128 · function

```
void UTG_Node::ValidateGenerateConformer(UTG_Pin * InPin)
```

AST · строки 128–131

```
130 Вызывает GetExpression()->ValidateGenerateConformer(InPin)
```

<a id="sym-817498"></a>

## UTG_Node::GetSignature

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 133 · function

```
const FTG_Signature & UTG_Node::GetSignature() const
```

Границы Ctags · строки 133–136

```
135 Возвращает (Signature ? *Signature : *(Expression->GetSignature()))
```

<a id="sym-817499"></a>

## UTG_Node::NotifyGraphOfNodeChange

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 139 · function

```
void UTG_Node::NotifyGraphOfNodeChange(bool bIsTweaking)
```

AST · строки 139–144

```
142 Если (GetGraph())
143   Вызывает GetGraph()->OnNodeChanged(this, bIsTweaking)
```

<a id="sym-817500"></a>

## UTG_Node::OnExpressionChangedWithoutVar

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 146 · function

```
void UTG_Node::OnExpressionChangedWithoutVar(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 146–169

```
148 Вызывает UE_LOGF(LogTextureGraph, Verbose, "UTG_Node::PropertyChangedEvent ChangeType: %d", PropertyChangedEvent.ChangeType)
150 Если (PropertyChangedEvent.Property)
154   Объявляет — FTG_Id PinId = GetPinId(PropertyChangedEvent.GetMemberPropertyName());
156   Если (PinId.IsValid())
158     Объявляет — auto ModifiedPin = GetPin(PinId);
160     Если (ModifiedPin)
162       Объявляет — auto Arg = ModifiedPin->GetArgument();
163       Вызывает ModifiedPin->EditSelfVar()->CopyFrom(GetExpression(), Arg)
168 Вызывает NotifyGraphOfNodeChange(PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
```

<a id="sym-817501"></a>

## UTG_Node::OnSignatureChanged

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 171 · function

```
void UTG_Node::OnSignatureChanged()
```

AST · строки 171–174

```
173 Вызывает GetGraph()->OnNodeSignatureChanged(this)
```

<a id="sym-817502"></a>

## UTG_Node::OnPinRenamed

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 176 · function

```
void UTG_Node::OnPinRenamed(FTG_Id InPinId,FName OldName)
```

AST · строки 176–189

```
178 Вызывает GetGraph()->OnNodePinChanged(InPinId,this)
180 Объявляет — UTG_Pin* Pin = GetPin(InPinId);
185 Если (Pin->IsParam())
187   Вызывает GetGraph()->OnNodeRenamed(this, OldName)
```

<a id="sym-817503"></a>

## UTG_Node::OnPinConnectionChanged

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 191 · function

```
void UTG_Node::OnPinConnectionChanged(FTG_Id InPinId,FTG_Id OldPinId,FTG_Id NewPinId)
```

AST · строки 191–211

```
193 Объявляет — UTG_Pin* ThePin = GetPin(InPinId);
194 Объявляет — UTG_Pin* OldPin = GetPin(OldPinId);
195 Объявляет — UTG_Pin* NewPin = GetPin(NewPinId);
197 Если (ThePin->IsArgVariant())
199   Вызывает GetExpression()->NotifyCommonInputVariantTypeChanged()
202 Если (!ThePin->IsConnected())
204   Если (ThePin->IsArgTexture())
207     Записывает в ThePin->EditSelfVar()->EditAs<FTG_Texture>() значение nullptr
208     Вызывает GetExpression()->CopyVarToExpressionArgument(ThePin->GetArgument(), ThePin->EditSelfVar())
```

<a id="sym-817504"></a>

## UTG_Node::OnPinConnectionUndo

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 213 · function

```
void UTG_Node::OnPinConnectionUndo(FTG_Id InPinId)
```

AST · строки 213–231

```
215 Объявляет — UTG_Pin* PinTo = GetPin(InPinId);
217 Если (PinTo)
220   Если (PinTo->IsArgVariant())
222     Вызывает GetExpression()->NotifyCommonInputVariantTypeChanged(FTG_Variant::EType::Scalar)
224   Иначе
224     Если (PinTo->IsArgTexture())
227       Записывает в PinTo->EditSelfVar()->EditAs<FTG_Texture>() значение nullptr
228       Вызывает GetExpression()->CopyVarToExpressionArgument(PinTo->GetArgument(), PinTo->EditSelfVar())
```

<a id="sym-817505"></a>

## UTG_Node::Construct

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 234 · function

```
void UTG_Node::Construct(UTG_Expression * InExpression)
```

Выполняет присваивание Expression из InExpression. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в Expression значение InExpression
```

<a id="sym-817506"></a>

## UTG_Node::Serialize

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 239 · function

```
void UTG_Node::Serialize(FArchive & Ar)
```

AST · строки 239–284

```
241 Вызывает Super::Serialize(Ar)
242 Вызывает Ar.UsingCustomVersion(FTG_CustomVersion::GUID)
244 Если (!Expression)
246   Вызывает UE_LOGF(LogTextureGraph, Verbose, "    %ls Node: NUll Expression???", (Ar.IsSaving() ? TEXT("Saved") : TEXT("Loaded")))
248   Записывает в Expression значение NewObject<UTG_Expression_Null>(this, UTG_Expression_Null::StaticClass(), NAME_None, RF_Transactional)
251 Объявляет — int32 Version = Ar.CustomVer(FTG_CustomVersion::GUID);
254 Если (Version < FTG_CustomVersion::TGExpressionAddedBaseOutputSettings)
256   Объявляет — TArray<FTG_Texture> Textures;
257   Вызывает GetAllOutputValues(Textures, nullptr)
259   Если (!Textures.IsEmpty())
261     Записывает в Expression->BaseOutputSettings значение Textures[0].Descriptor
263   Иначе
265     Объявляет — TArray<FTG_Variant> Variants;
266     Вызывает GetAllOutputValues(Variants, nullptr)
269     Цикл — for (int32 Index = 0; Index < Variants.Num(); Index++)
271       Если (Variants[Index].IsTexture())
273         Объявляет — FTG_Texture Texture = Variants[Index].GetTexture();
274         Записывает в Expression->BaseOutputSettings значение Texture.Descriptor
275         Выходит из ближайшего цикла или switch — break;
281 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "    %ls Node: %ls", (Ar.IsSaving() ? TEXT("Saved") : TEXT("Loaded")), *GetId().ToString())
```

<a id="sym-817507"></a>

## UTG_Node::Initialize

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 286 · function

```
void UTG_Node::Initialize(FTG_Id InId)
```

AST · строки 286–298

```
288 Вызывает check(GetGraph())
289 Записывает в Id значение InId
290 Вызывает check(Expression)
291 Вызывает check(Expression->GetOuter() == this)
295 Вызывает Expression->Initialize()
297 Записывает в Signature значение Expression->GetSignature()
```

<a id="sym-817508"></a>

## UTG_Node::ForEachInputPins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 300 · function

```
int32 UTG_Node::ForEachInputPins(std::function<void (const UTG_Pin *,uint32)> visitor) const
```

AST · строки 300–308

```
302 Объявляет — int32 Num = GetSignature().GetInArguments().Num();
303 Цикл — for (int32 i = 0; i < Num; ++i)
305   Вызывает visitor(Pins[i], i)
307 Возвращает Num
```

<a id="sym-817509"></a>

## UTG_Node::ForEachOutputPins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 310 · function

```
int32 UTG_Node::ForEachOutputPins(std::function<void (const UTG_Pin *,uint32)> visitor) const
```

AST · строки 310–320

```
312 Объявляет — int32 Offset = GetSignature().GetInArguments().Num();
313 Объявляет — int32 Num = GetSignature().GetOutArguments().Num();
314 Цикл — for (int32 i = 0; i < Num; ++i)
316   Если (i + Offset < Pins.Num())
317     Вызывает visitor(Pins[i + Offset], i)
319 Возвращает Num
```

<a id="sym-817510"></a>

## UTG_Node::GetInputPins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 322 · function

```
int UTG_Node::GetInputPins(TArray<const UTG_Pin * > & OutPins) const
```

AST · строки 322–328

```
324 Возвращает ForEachInputPins([&](const UTG_Pin* OutPin, uint32 Index) { OutPins.Add(OutPin); })
```

<a id="sym-817511"></a>

## UTG_Node::GetInputPins::__anon3543e6f50102

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 324 · function

```
UTG_Node::GetInputPins::__anon3543e6f50102(const UTG_Pin* OutPin, uint32 Index)
```

Лямбда AST · строки 324–326

```
324 Захват лямбды — [&]
325 Вызывает OutPins.Add(OutPin)
```

<a id="sym-817512"></a>

## UTG_Node::GetOutputPins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 330 · function

```
int UTG_Node::GetOutputPins(TArray<const UTG_Pin * > & OutPins) const
```

AST · строки 330–335

```
332 Возвращает ForEachOutputPins([&](const UTG_Pin* OutPin, uint32 Index) { OutPins.Add(OutPin); })
```

<a id="sym-817513"></a>

## UTG_Node::GetOutputPins::__anon3543e6f50202

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 332 · function

```
UTG_Node::GetOutputPins::__anon3543e6f50202(const UTG_Pin* OutPin, uint32 Index)
```

Лямбда AST · строки 332–334

```
332 Захват лямбды — [&]
333 Вызывает OutPins.Add(OutPin)
```

<a id="sym-817514"></a>

## UTG_Node::GetInputPins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 337 · function

```
int UTG_Node::GetInputPins(TArray<UTG_Pin * > & OutPins) const
```

AST · строки 337–343

```
339 Возвращает ForEachInputPins([&](const UTG_Pin* OutPin, uint32 Index) { OutPins.Add(const_cast<UTG_Pin*>(OutPin)); })
```

<a id="sym-817515"></a>

## UTG_Node::GetInputPins::__anon3543e6f50302

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 339 · function

```
UTG_Node::GetInputPins::__anon3543e6f50302(const UTG_Pin* OutPin, uint32 Index)
```

Лямбда AST · строки 339–341

```
339 Захват лямбды — [&]
340 Вызывает OutPins.Add(const_cast<UTG_Pin*>(OutPin))
```

<a id="sym-817516"></a>

## UTG_Node::GetOutputPins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 345 · function

```
int UTG_Node::GetOutputPins(TArray<UTG_Pin * > & OutPins) const
```

AST · строки 345–350

```
347 Возвращает ForEachOutputPins([&](const UTG_Pin* OutPin, uint32 Index) { OutPins.Add(const_cast<UTG_Pin*>(OutPin)); })
```

<a id="sym-817517"></a>

## UTG_Node::GetOutputPins::__anon3543e6f50402

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 347 · function

```
UTG_Node::GetOutputPins::__anon3543e6f50402(const UTG_Pin* OutPin, uint32 Index)
```

Лямбда AST · строки 347–349

```
347 Захват лямбды — [&]
348 Вызывает OutPins.Add(const_cast<UTG_Pin*>(OutPin))
```

<a id="sym-817518"></a>

## UTG_Node::GetPinId

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 352 · function

```
FTG_Id UTG_Node::GetPinId(FName Name) const
```

AST · строки 352–363

```
354 Объявляет — FTG_Index i = 0;
355 Перебор — for (const auto& it : Pins)
357   Если (it->GetArgumentName().Compare(Name) == 0)
358     Возвращает FTG_Id(GetId().NodeIdx(), i)
359   Операция — ++i
362 Возвращает FTG_Id()
```

<a id="sym-817519"></a>

## UTG_Node::GetInputPinIdAt

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 366 · function

```
FTG_Id UTG_Node::GetInputPinIdAt(FTG_Index inIndex) const
```

AST · строки 366–371

```
368 Если (inIndex >= 0 && inIndex < GetSignature().GetInArguments().Num())
369   Возвращает FTG_Id(GetId().NodeIdx(), inIndex)
370 Возвращает FTG_Id()
```

<a id="sym-817520"></a>

## UTG_Node::GetOutputPinIdAt

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 372 · function

```
FTG_Id UTG_Node::GetOutputPinIdAt(FTG_Index outIndex) const
```

AST · строки 372–377

```
374 Если (outIndex >= 0 && outIndex < GetSignature().GetOutArguments().Num())
375   Возвращает FTG_Id(GetId().NodeIdx(), outIndex + GetSignature().GetInArguments().Num())
376 Возвращает FTG_Id()
```

<a id="sym-817521"></a>

## UTG_Node::GetPrivatePinIdAt

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 378 · function

```
FTG_Id UTG_Node::GetPrivatePinIdAt(FTG_Index privateIndex) const
```

AST · строки 378–383

```
380 Если (privateIndex >= 0 && privateIndex < GetSignature().GetPrivateArguments().Num())
381   Возвращает FTG_Id(GetId().NodeIdx(), privateIndex + GetSignature().GetInArguments().Num() + GetSignature().GetOutArguments().Num())
382 Возвращает FTG_Id()
```

<a id="sym-817522"></a>

## MakeIdArray

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 385 · function

```
TArray<FTG_Id> MakeIdArray(int32 NodeIdx,int32 Num,int32 IdxOffset)
```

AST · строки 385–394

```
387 Объявляет — FTG_Ids Ids;
388 Вызывает Ids.Reserve(Num)
389 Цикл — for (FTG_Index i = 0; i < Num; ++i)
391   Вызывает Ids.Add(FTG_Id(NodeIdx, i + IdxOffset))
393 Возвращает Ids
```

<a id="sym-817523"></a>

## UTG_Node::GetInputPinIds

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 396 · function

```
TArray<FTG_Id> UTG_Node::GetInputPinIds() const
```

AST · строки 396–399

```
398 Возвращает MakeIdArray(GetId().NodeIdx(), GetSignature().GetInArguments().Num(), 0)
```

<a id="sym-817524"></a>

## UTG_Node::GetOutputPinIds

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 400 · function

```
TArray<FTG_Id> UTG_Node::GetOutputPinIds() const
```

AST · строки 400–404

```
402 Объявляет — int32 IdxOffset = GetSignature().GetInArguments().Num();
403 Возвращает MakeIdArray(GetId().NodeIdx(), GetSignature().GetOutArguments().Num(), IdxOffset)
```

<a id="sym-817525"></a>

## UTG_Node::GetPrivatePinIds

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 405 · function

```
TArray<FTG_Id> UTG_Node::GetPrivatePinIds() const
```

AST · строки 405–409

```
407 Объявляет — int32 IdxOffset = GetSignature().GetInArguments().Num() + GetSignature().GetOutArguments().Num();
408 Возвращает MakeIdArray(GetId().NodeIdx(), GetSignature().GetPrivateArguments().Num(), IdxOffset)
```

<a id="sym-817526"></a>

## UTG_Node::GetInputPinID

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 411 · function

```
FTG_Id UTG_Node::GetInputPinID(FTG_Name & Name) const
```

AST · строки 411–415

```
413 Объявляет — FTG_Index i = GetSignature().FindInputArgument(Name);
414 Возвращает (i == FTG_Id::INVALID_INDEX ? FTG_Id::INVALID : GetInputPinIdAt(i))
```

<a id="sym-817527"></a>

## UTG_Node::GetOutputPinID

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 416 · function

```
FTG_Id UTG_Node::GetOutputPinID(FTG_Name & Name) const
```

AST · строки 416–420

```
418 Объявляет — FTG_Index i = GetSignature().FindOutputArgument(Name);
419 Возвращает (i == FTG_Id::INVALID_INDEX ? FTG_Id::INVALID : GetOutputPinIdAt(i))
```

<a id="sym-817528"></a>

## UTG_Node::GetPrivatePinID

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 421 · function

```
FTG_Id UTG_Node::GetPrivatePinID(FTG_Name & Name) const
```

AST · строки 421–425

```
423 Объявляет — FTG_Index i = GetSignature().FindPrivateArgument(Name);
424 Возвращает (i == FTG_Id::INVALID_INDEX ? FTG_Id::INVALID : GetPrivatePinIdAt(i))
```

<a id="sym-817529"></a>

## UTG_Node::GetPin

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 427 · function

```
UTG_Pin * UTG_Node::GetPin(FName Name) const
```

AST · строки 427–430

```
429 Возвращает GetPin(GetPinId(Name))
```

<a id="sym-817530"></a>

## UTG_Node::GetInputPin

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 432 · function

```
UTG_Pin * UTG_Node::GetInputPin(FTG_Name & name) const
```

AST · строки 432–435

```
434 Возвращает GetGraph()->GetPin(GetInputPinID(name))
```

<a id="sym-817531"></a>

## UTG_Node::GetOutputPin

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 436 · function

```
UTG_Pin * UTG_Node::GetOutputPin(FTG_Name & name) const
```

AST · строки 436–439

```
438 Возвращает GetGraph()->GetPin(GetOutputPinID(name))
```

<a id="sym-817532"></a>

## UTG_Node::GetPrivatePin

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 440 · function

```
UTG_Pin * UTG_Node::GetPrivatePin(FTG_Name & name) const
```

AST · строки 440–443

```
442 Возвращает GetGraph()->GetPin(GetPrivatePinID(name))
```

<a id="sym-817533"></a>

## UTG_Node::GetInputPinAt

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 445 · function

```
UTG_Pin * UTG_Node::GetInputPinAt(FTG_Index inIndex) const
```

AST · строки 445–448

```
447 Возвращает GetGraph()->GetPin(GetInputPinIdAt(inIndex))
```

<a id="sym-817534"></a>

## UTG_Node::GetOutputPinAt

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 449 · function

```
UTG_Pin * UTG_Node::GetOutputPinAt(FTG_Index outIndex) const
```

AST · строки 449–452

```
451 Возвращает GetGraph()->GetPin(GetOutputPinIdAt(outIndex))
```

<a id="sym-817535"></a>

## UTG_Node::GetPrivatePinAt

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 453 · function

```
UTG_Pin * UTG_Node::GetPrivatePinAt(FTG_Index privateIndex) const
```

AST · строки 453–456

```
455 Возвращает GetGraph()->GetPin(GetPrivatePinIdAt(privateIndex))
```

<a id="sym-817536"></a>

## UTG_Node::GetPin

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 458 · function

```
UTG_Pin * UTG_Node::GetPin(FTG_Id pinID) const
```

AST · строки 458–461

```
460 Возвращает GetGraph()->GetPin(pinID)
```

<a id="sym-817537"></a>

## UTG_Node::GetInputVarIds

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 463 · function

```
TArray<FTG_Id> UTG_Node::GetInputVarIds() const
```

AST · строки 463–470

```
465 Объявляет — TArray<FTG_Id> VarIds;
466 Объявляет — auto InPinIds = GetInputPinIds();
467 Перебор — for (auto PinId : InPinIds)
468   Вызывает VarIds.Emplace(GetGraph()->GetPin(PinId)->GetVarId())
469 Возвращает VarIds
```

<a id="sym-817538"></a>

## UTG_Node::GetOutputVarIds

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 472 · function

```
TArray<FTG_Id> UTG_Node::GetOutputVarIds() const
```

AST · строки 472–479

```
474 Объявляет — TArray<FTG_Id> VarIds;
475 Объявляет — auto OutPinIds = GetOutputPinIds();
476 Перебор — for (auto PinId : OutPinIds)
477   Вызывает VarIds.Emplace(GetGraph()->GetPin(PinId)->GetVarId())
478 Возвращает VarIds
```

<a id="sym-817539"></a>

## UTG_Node::LogHead

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 481 · function

```
FString UTG_Node::LogHead() const
```

AST · строки 481–484

```
483 Возвращает FString::Printf(TEXT("n%s<%s>"), *Id.ToString(), *GetNodeName().ToString())
```

<a id="sym-817540"></a>

## UTG_Node::LogPins

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 486 · function

```
FString UTG_Node::LogPins(FString Tab) const
```

AST · строки 486–508

```
488 Объявляет — FString LogMessage;
489 Объявляет — auto InPinIds = GetInputPinIds();
490 Перебор — for (auto i : InPinIds)
492   Объявляет — auto p = GetGraph()->GetPin(i);
493   Обновляет LogMessage операцией += с p->Log(Tab)
495 Объявляет — auto OutPinIds = GetOutputPinIds();
496 Перебор — for (auto o : OutPinIds)
498   Объявляет — auto p = GetGraph()->GetPin(o);
499   Обновляет LogMessage операцией += с p->Log(Tab)
501 Объявляет — auto PrivateFieldPinIds = GetPrivatePinIds();
502 Перебор — for (auto f : PrivateFieldPinIds)
504   Объявляет — auto p = GetGraph()->GetPin(f);
505   Обновляет LogMessage операцией += с p->Log(Tab)
507 Возвращает LogMessage
```

<a id="sym-817541"></a>

## UTG_Node::GetPinArguments

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 510 · function

```
FTG_Arguments UTG_Node::GetPinArguments() const
```

AST · строки 510–520

```
512 Объявляет — FTG_Arguments Arguments;
514 Перебор — for (auto Pin : Pins)
516   Вызывает Arguments.Add(Pin->Argument)
519 Возвращает Arguments
```

<a id="sym-817542"></a>

## UTG_Node::CheckPinSignatureAgainstExpression

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 522 · function

```
bool UTG_Node::CheckPinSignatureAgainstExpression() const
```

AST · строки 522–528

```
524 Объявляет — FTG_Arguments ExpArguments = GetSignature().GetArguments();
525 Объявляет — FTG_Arguments PinArguments = GetPinArguments();
527 Возвращает ExpArguments == PinArguments
```

<a id="sym-817543"></a>

## UTG_Node::GetExpressionCommonInputVariantType

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 530 · function

```
FTG_Variant::EType UTG_Node::GetExpressionCommonInputVariantType() const
```

AST · строки 530–533

```
532 Возвращает GetExpression()->GetCommonInputVariantType()
```

<a id="sym-817544"></a>

## UTG_Node::GetAllOutputValues

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 535 · function

```
int UTG_Node::GetAllOutputValues(TArray<FTG_Variant> & OutVariants,TArray<FName> * OutNames) const
```

AST · строки 535–576

```
537 Объявляет — int NumFounds = 0;
538 Перебор — for (auto Pin : Pins)
540   Если (Pin->IsOutput())
544     Если (!Pin->IsArgArray())
546       Объявляет — FTG_Variant OutVariant;
547       Если (Pin->GetValue(OutVariant))
549         Вызывает OutVariants.Add(OutVariant)
550         Если (OutNames)
551           Вызывает OutNames->Add(Pin->GetAliasName())
552         Операция — NumFounds++
554       Иначе
556         Вызывает UE_LOGF(LogTextureGraph, Warning, "Output %ls failed to collect as variant", *(Pin->GetAliasName().ToString()))
559     Иначе
561       Объявляет — FTG_VariantArray VarArray;
562       Вызывает Pin->GetValue(VarArray)
564       Цикл — for (int Index = 0; Index < VarArray.Num(); Index++)
566         Вызывает OutVariants.Add(VarArray.GetArray()[Index])
567         Если (OutNames)
568           Вызывает OutNames->Add(Pin->GetAliasName())
569         Операция — NumFounds++
575 Возвращает NumFounds
```

<a id="sym-817545"></a>

## UTG_Node::GetAllOutputValues

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Node.cpp, строка 579 · function

```
int UTG_Node::GetAllOutputValues(TArray<FTG_Texture> & OutTextures,TArray<FName> * OutNames) const
```

AST · строки 579–604

```
581 Объявляет — int NumFounds = 0;
582 Перебор — for (auto Pin : Pins)
584   Если (Pin->IsOutput() && Pin->IsArgTexture())
588     Объявляет — FTG_Texture OutTexture;
589     Если (Pin->GetValue(OutTexture))
591       Вызывает OutTextures.Add(OutTexture)
592       Если (OutNames)
593         Вызывает OutNames->Add(Pin->GetAliasName())
594       Операция — NumFounds++
596     Иначе
598       Вызывает UE_LOGF(LogTextureGraph, Log, "Output %ls failed to collect as Texture", *(Pin->GetAliasName().ToString()))
603 Возвращает NumFounds
```

<a id="sym-817546"></a>

## FTG_OutputSettings::Set

Plugins/TextureGraph/Source/TextureGraph/Private/TG_OutputSettings.cpp, строка 12 · function

```
void FTG_OutputSettings::Set(int InWidth,int InHeight,FName Name,FName Path,ETG_TextureFormat Format,ETG_TexturePresetType InTextureType,TextureCompressionSettings InCompression,TextureGroup InLodGroup,bool InbSRGB)
```

AST · строки 12–32

```
15 Записывает в BaseName значение Name
16 Записывает в FolderPath значение Path
17 Записывает в Width значение (EResolution)InWidth
18 Записывает в Height значение (EResolution)InHeight
19 Записывает в TextureFormat значение Format
20 Записывает в TexturePresetType значение InTextureType
22 Если (TexturePresetType != ETG_TexturePresetType::None)
24   Вызывает OnSetTexturePresetType(TexturePresetType)
26 Иначе
28   Записывает в Compression значение InCompression
29   Записывает в LODGroup значение InLodGroup
30   Записывает в bSRGB значение InbSRGB
```

<a id="sym-817547"></a>

## FTG_OutputSettings::OnSetTexturePresetType

Plugins/TextureGraph/Source/TextureGraph/Private/TG_OutputSettings.cpp, строка 34 · function

```
void FTG_OutputSettings::OnSetTexturePresetType(ETG_TexturePresetType Type)
```

AST · строки 34–76

```
36 Выбор ветви — switch (Type)
38   Ветка ETG_TexturePresetType::None
39     Записывает в LODGroup значение TextureGroup::TEXTUREGROUP_World
40     Записывает в Compression значение TextureCompressionSettings::TC_Default
41     Записывает в bSRGB значение true
42     Выходит из ближайшего цикла или switch — break;
43   Ветка ETG_TexturePresetType::Diffuse
44   Ветка ETG_TexturePresetType::Emissive
45     Записывает в LODGroup значение TextureGroup::TEXTUREGROUP_Character
46     Записывает в Compression значение TextureCompressionSettings::TC_Default
47     Записывает в bSRGB значение true
48     Выходит из ближайшего цикла или switch — break;
49   Ветка ETG_TexturePresetType::FX
50     Записывает в LODGroup значение TextureGroup::TEXTUREGROUP_Character
51     Записывает в Compression значение TextureCompressionSettings::TC_Masks
52     Записывает в bSRGB значение false
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ETG_TexturePresetType::Normal
55     Записывает в LODGroup значение TextureGroup::TEXTUREGROUP_CharacterNormalMap
56     Записывает в Compression значение TextureCompressionSettings::TC_Normalmap
57     Записывает в bSRGB значение false
58     Выходит из ближайшего цикла или switch — break;
59   Ветка ETG_TexturePresetType::MaskComp
60   Ветка ETG_TexturePresetType::Specular
61     Записывает в LODGroup значение TextureGroup::TEXTUREGROUP_CharacterSpecular
62     Записывает в Compression значение TextureCompressionSettings::TC_Masks
63     Записывает в bSRGB значение false
64     Выходит из ближайшего цикла или switch — break;
65   Ветка ETG_TexturePresetType::Tangent
66     Записывает в LODGroup значение TextureGroup::TEXTUREGROUP_CharacterSpecular
67     Записывает в Compression значение TextureCompressionSettings::TC_Default
68     Записывает в bSRGB значение false
69     Выходит из ближайшего цикла или switch — break;
70   Ветка default
71     Записывает в LODGroup значение TextureGroup::TEXTUREGROUP_World
72     Записывает в Compression значение TextureCompressionSettings::TC_Default
73     Записывает в bSRGB значение true
74     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817548"></a>

## FTG_OutputSettings::Validate

Plugins/TextureGraph/Source/TextureGraph/Private/TG_OutputSettings.cpp, строка 78 · function

```
bool FTG_OutputSettings::Validate(FString & OutErrors) const
```

Возвращает результат TextureExporter::IsFilePathValid с аргументами BaseName, FolderPath, OutErrors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает TextureExporter::IsFilePathValid(BaseName, FolderPath, OutErrors)
```

<a id="sym-817549"></a>

## FTG_OutputSettings::Initialize

Plugins/TextureGraph/Source/TextureGraph/Private/TG_OutputSettings.cpp, строка 83 · function

```
void FTG_OutputSettings::Initialize(FString PathName,FName InName)
```

AST · строки 83–92

```
85 Записывает в OutputName значение InName
86 Записывает в BaseName значение InName
87 Объявляет — FString AssetPath = PathName;
88 Объявляет — FString DefaultDirectory = FPaths::GetPath(AssetPath);
90 Записывает в FolderPath значение FName(DefaultDirectory)
91 Записывает в TextureFormat значение ETG_TextureFormat::BGRA8
```

<a id="sym-817550"></a>

## operator <<

Plugins/TextureGraph/Source/TextureGraph/Private/TG_OutputSettings.cpp, строка 94 · function

```
FArchive & operator <<(FArchive & Ar,FTG_OutputSettings & T)
```

Границы Ctags · строки 94–107

```
96 Операция — Ar << T.BaseName
97 Операция — Ar << T.OutputName
98 Операция — Ar << T.FolderPath
99 Операция — Ar << T.Width
100 Операция — Ar << T.Height
101 Операция — Ar << T.TextureFormat
102 Операция — Ar << T.TexturePresetType
103 Операция — Ar << T.LODGroup
104 Операция — Ar << T.Compression
105 Операция — Ar << T.bSRGB
106 Возвращает Ar
```

<a id="sym-817551"></a>

## UTG_Pin::GetNodePtr

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 12 · function

```
UTG_Node * UTG_Pin::GetNodePtr() const
```

AST · строки 12–12

```
12 Возвращает Cast<UTG_Node>(GetOuter())
```

<a id="sym-817552"></a>

## UTG_Pin::Serialize

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 14 · function

```
void UTG_Pin::Serialize(FArchive & Ar)
```

AST · строки 14–26

```
16 Вызывает Super::Serialize(Ar)
17 Вызывает Ar.UsingCustomVersion(FTG_CustomVersion::GUID)
20 Вызывает SelfVar.Serialize(Ar, GetId(), GetArgument())
22 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "      %ls Pin: %ls : %ls", (Ar.IsSaving() ? TEXT("Saved") : TEXT("Loaded")), *GetId().ToString(), *GetArgumentName().ToString())
```

<a id="sym-817553"></a>

## UTG_Pin::Construct

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 28 · function

```
void UTG_Pin::Construct(FTG_Id InId,const FTG_Argument & InArgument)
```

AST · строки 28–44

```
30 Записывает в Id значение InId
31 Записывает в Argument значение InArgument
33 Объявляет — const FString* DefaultAliasName = InArgument.MetaDataMap.Find(TEXT("Alias"));
34 Если (DefaultAliasName)
36   Записывает в AliasName значение FName(*DefaultAliasName)
38 Иначе
40   Записывает в AliasName значение Argument.GetName()
43 Вызывает InitSelfVar()
```

<a id="sym-817554"></a>

## UTG_Pin::InitSelfVar

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 46 · function

```
void UTG_Pin::InitSelfVar()
```

AST · строки 46–86

```
48 Записывает в SelfVar.PinId значение Id
51 Если (IsInput())
54   Объявляет — FTG_Argument Arg = GetArgument();
55   Если (Arg.IsPersistentSelfVar())
57     Если (SelfVar.IsEmpty())
59       Вызывает SelfVar.CopyFrom(GetNodePtr()->GetExpression(), Arg)
61     Иначе
63       Вызывает SelfVar.CopyTo(GetNodePtr()->GetExpression(), Arg)
66   Иначе
68     Вызывает SelfVar.CopyFrom(GetNodePtr()->GetExpression(), Arg)
73 Если (IsOutput())
75   Объявляет — FTG_Argument Arg = GetArgument();
76   Если (Arg.IsTexture())
78     Вызывает SelfVar.CopyFrom(GetNodePtr()->GetExpression(), Arg)
82 Если (ConnectionNeedsConversion())
84   Записывает в ConvertedVar.PinId значение Id
```

<a id="sym-817555"></a>

## UTG_Pin::ResetSelfVarDefault

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 88 · function

```
void UTG_Pin::ResetSelfVarDefault()
```

AST · строки 88–105

```
90 Записывает в SelfVar.PinId значение Id
92 Если (IsInput())
94   Объявляет — FTG_Argument Arg = GetArgument();
95   Вызывает SelfVar.CopyFrom(GetNodePtr()->GetExpression(), Arg)
97 Если (IsOutput())
99   Объявляет — FTG_Argument Arg = GetArgument();
100   Если (Arg.IsTexture())
102     Вызывает SelfVar.CopyFrom(GetNodePtr()->GetExpression(), Arg)
```

<a id="sym-817556"></a>

## UTG_Pin::RemapId

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 107 · function

```
void UTG_Pin::RemapId(FTG_Id InId)
```

AST · строки 107–115

```
109 Вызывает Modify()
110 Записывает в Id значение InId
111 Если (!IsPrivate())
113   Записывает в SelfVar.PinId значение InId
```

<a id="sym-817557"></a>

## UTG_Pin::RemapEdgeId

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 117 · function

```
void UTG_Pin::RemapEdgeId(FTG_Id OldId,FTG_Id NewId)
```

AST · строки 117–128

```
119 Вызывает Modify()
120 Цикл — for (int i = 0; i < Edges.Num(); ++i)
122   Если (Edges[i] == OldId)
124     Записывает в Edges[i] значение NewId
125     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817558"></a>

## UTG_Pin::RemoveAllEdges

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 130 · function

```
void UTG_Pin::RemoveAllEdges()
```

AST · строки 130–135

```
132 Вызывает Modify()
133 Вызывает Edges.Empty()
134 Вызывает RemoveInputVarConverterKey()
```

<a id="sym-817559"></a>

## UTG_Pin::RemoveEdge

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 136 · function

```
void UTG_Pin::RemoveEdge(FTG_Id EdgeId)
```

AST · строки 136–148

```
138 Вызывает Modify()
139 Цикл — for (int i = 0; i < Edges.Num(); ++i)
141   Если (Edges[i] == EdgeId)
143     Вызывает Edges.RemoveAt(i)
144     Выходит из ближайшего цикла или switch — break;
147 Вызывает RemoveInputVarConverterKey()
```

<a id="sym-817560"></a>

## UTG_Pin::AddEdge

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 149 · function

```
void UTG_Pin::AddEdge(FTG_Id EdgeId)
```

AST · строки 149–153

```
151 Вызывает Modify()
152 Вызывает Edges.Emplace(EdgeId)
```

<a id="sym-817561"></a>

## UTG_Pin::InstallInputVarConverterKey

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 156 · function

```
void UTG_Pin::InstallInputVarConverterKey(FName ConverterKey)
```

AST · строки 156–164

```
158 Вызывает assert(InputVarConverterKey.IsNone())
159 Если (!ConverterKey.IsNone())
161   Записывает в InputVarConverterKey значение ConverterKey
162   Записывает в ConvertedVar.PinId значение GetId()
```

<a id="sym-817562"></a>

## UTG_Pin::RemoveInputVarConverterKey

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 165 · function

```
void UTG_Pin::RemoveInputVarConverterKey()
```

AST · строки 165–173

```
167 Если (!InputVarConverterKey.IsNone())
169   Записывает в InputVarConverterKey значение FName()
170   Записывает в ConvertedVar.PinId значение FTG_Id::INVALID
171   Записывает в ConvertedVar.Concept значение nullptr
```

<a id="sym-817563"></a>

## UTG_Pin::Hash

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 175 · function

```
FTG_Hash UTG_Pin::Hash(const UTG_Pin & Pin)
```

AST · строки 175–181

```
177 Объявляет — auto v = TG_HashName(Pin.GetArgumentName());
178 Обновляет v операцией += с Pin.Id.IndexRaw()
179 Обновляет v операцией += с Pin.GetNodeId().IndexRaw()
180 Возвращает TG_Hash(v)
```

<a id="sym-817564"></a>

## UTG_Pin::GetNodeId

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 183 · function

```
FTG_Id UTG_Pin::GetNodeId() const
```

AST · строки 183–186

```
185 Возвращает (GetNodePtr() ? GetNodePtr()->GetId() : FTG_Id::INVALID)
```

<a id="sym-817565"></a>

## UTG_Pin::SetAliasName

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 188 · function

```
void UTG_Pin::SetAliasName(FName InAliasName)
```

AST · строки 188–211

```
191 Если (InAliasName == AliasName)
192   Завершает вызов без значения
194 Объявляет — FName CheckedName = GetNodePtr()->ValidateGeneratePinAliasName(InAliasName, GetId());
196 Вызывает Modify()
198 Объявляет — FName OldAliasName = AliasName;
201 Записывает в AliasName значение CheckedName
204 Если (IsParam())
206   Вызывает GetNodePtr()->GetGraph()->RenameParam(OldAliasName, AliasName)
210 Вызывает GetNodePtr()->OnPinRenamed(Id, OldAliasName)
```

<a id="sym-817566"></a>

## UTG_Pin::NotifyPinSelfVarChanged

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 212 · function

```
void UTG_Pin::NotifyPinSelfVarChanged(bool bIsTweaking)
```

AST · строки 212–230

```
218 Если ((IsInput() && !IsConnected()) || (IsOutput()))
220   Если (!IsArgTextureArray())
221     Вызывает EditSelfVar()->CopyTo(GetNodePtr()->GetExpression(), Argument)
224 Ветка препроцессора — #if WITH_EDITOR
225   Объявляет — UTG_Node* TGNode = this->GetNodePtr();
226   Вызывает check (TGNode != nullptr)
227   Вызывает GetNodePtr()->NotifyGraphOfNodeChange(bIsTweaking)
```

<a id="sym-817567"></a>

## UTG_Pin::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 233 · function

```
void UTG_Pin::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 233–243

```
235 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
236 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
238 Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UTG_Pin, AliasName)))
241   Вызывает SetAliasName(AliasName)
```

<a id="sym-817568"></a>

## UTG_Pin::Modify

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 245 · function

```
bool UTG_Pin::Modify(bool bAlwaysMarkDirty)
```

AST · строки 245–250

```
248 Вызывает GetNodePtr()->GetExpression()->Modify()
249 Возвращает Super::Modify(bAlwaysMarkDirty)
```

<a id="sym-817569"></a>

## UTG_Pin::GetExpressionProperty

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 253 · function

```
FProperty * UTG_Pin::GetExpressionProperty() const
```

AST · строки 253–257

```
255 Объявляет — FProperty* Property = GetNodePtr()->GetExpression()->GetClass()->FindPropertyByName(GetArgumentName());
256 Возвращает Property
```

<a id="sym-817570"></a>

## UTG_Pin::GetEvaluatedVarValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 260 · function

```
FString UTG_Pin::GetEvaluatedVarValue() const
```

AST · строки 260–304

```
263 Объявляет — const FTG_Var* CurrentVar = GetSelfVar();
264 Если (IsInput() && IsConnected())
266   Если (ConnectionNeedsConversion())
268     Записывает в CurrentVar значение &ConvertedVar
270   Иначе
272     Записывает в CurrentVar значение GetNodePtr()->GetGraph()->GetVar(Edges[0])
276 Если (!CurrentVar)
277   Возвращает FString()
279 Объявляет — FString CurrentValue = CurrentVar->LogValue();
283 Объявляет — FProperty* Property = GetExpressionProperty();
284 Объявляет — FByteProperty* ByteProperty = CastField<FByteProperty>(Property);
285 Если (ByteProperty)
287   Объявляет — UEnum* Enum = ByteProperty->GetIntPropertyEnum();
288   Если (Enum)
290     Записывает в CurrentValue значение Enum->GetNameStringByIndex(FCString::Atoi(*CurrentValue))
293 Объявляет — FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property);
294 Если (EnumProperty)
296   Объявляет — UEnum* Enum = EnumProperty->GetEnum();
297   Если (Enum)
299     Записывает в CurrentValue значение Enum->GetNameStringByIndex(FCString::Atoi(*CurrentValue))
303 Возвращает CurrentValue
```

<a id="sym-817571"></a>

## UTG_Pin::FromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 306 · function

```
void UTG_Pin::FromString(const FString & InValueStr,bool bIsTweaking)
```

AST · строки 306–333

```
308 Вызывает Modify()
311 Объявляет — FString DefaultValue = InValueStr;
315 Объявляет — FProperty* Property = GetExpressionProperty();
316 Если (Property)
318   Объявляет — FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property);
319   Объявляет — FByteProperty* ByteProperty = CastField<FByteProperty>(Property);
320   Если (ByteProperty && ByteProperty->Enum)
322     Записывает в DefaultValue значение FString::FromInt(ByteProperty->Enum->GetValueByNameString(DefaultValue))
324   Иначе
324     Если (EnumProperty && EnumProperty->GetEnum())
326       Записывает в DefaultValue значение FString::FromInt(EnumProperty->GetEnum()->GetValueByNameString(DefaultValue))
330 Вызывает EditSelfVar()->SetValueFromStr(DefaultValue)
332 Вызывает NotifyPinSelfVarChanged(bIsTweaking)
```

<a id="sym-817572"></a>

## UTG_Pin::LogHead

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 335 · function

```
FString UTG_Pin::LogHead() const
```

AST · строки 335–341

```
337 Возвращает FString::Printf(TEXT("%s.%s"), *Id.ToString(), *(HasAliasName() ? GetAliasName().ToString() + TEXT("->") + GetArgumentName().ToString() : GetArgumentName().ToString()) )
```

<a id="sym-817573"></a>

## UTG_Pin::LogTooltip

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 343 · function

```
FString UTG_Pin::LogTooltip() const
```

AST · строки 343–358

```
345 Объявляет — FString ExprTooltip = TEXT("");
347 Ветка препроцессора — #if WITH_EDITOR
348   Объявляет — const FProperty* Prop = GetExpressionProperty();
350   Если (Prop)
351     Записывает в ExprTooltip значение *Prop->GetToolTipText().ToString()
354 Возвращает FString::Printf(TEXT("%s : %s - %s"), *GetAliasName().ToString(), *GetArgumentCPPTypeName().ToString(), *ExprTooltip)
```

<a id="sym-817574"></a>

## UTG_Pin::Log

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 361 · function

```
FString UTG_Pin::Log(FString Tab) const
```

AST · строки 361–401

```
363 Объявляет — FString LogMessage;
365 Объявляет — FProperty* Property = GetExpressionProperty();
366 Объявляет — FString PropertyName = TEXT("");
367 Если (Property)
368   Записывает в PropertyName значение Property->GetClass()->GetName()
370 Обновляет LogMessage операцией += с Tab + FString::Printf(TEXT("%-*s%*s : %-*s %-*s"), UTG_Graph::LogHeaderWidth, *LogHead(), UTG_Graph::LogHeaderWidth / 2, *GetArgumentType().ToString(), UTG_Graph::LogHeaderWidth, *GetArgumentCPPTypeName().ToString(), UTG_Graph::LogHeaderWidth, *PropertyName)
376 Объявляет — FString ConnectionMessage;
377 Если (IsConnected())
379   Обновляет ConnectionMessage операцией += с (IsInput() || IsSetting() ? TEXT(" <- [") : TEXT(" -> ["))
381   Объявляет — bool first = true;
382   Перебор — for (auto sourcePinId : GetEdges())
384     Объявляет — auto OtherPin = GetNodePtr()->GetGraph()->GetPin(sourcePinId);
385     Вызывает check(OtherPin)
386     Обновляет ConnectionMessage операцией += с FString::Printf(TEXT("%s%s"), (first ? TEXT("") : TEXT(", ")), *OtherPin->LogHead())
387     Записывает в first значение false
389   Обновляет ConnectionMessage операцией += с TEXT("]")
391   Если (ConnectionNeedsConversion())
393     Обновляет ConnectionMessage операцией += с FString::Printf(TEXT(" >> %s >> v%s"), *GetInputVarConverterKey().ToString(), *GetSelfVarId().ToString())
396 Обновляет LogMessage операцией += с FString::Printf(TEXT("%-*s"), UTG_Graph::LogHeaderWidth, *ConnectionMessage)
398 Обновляет LogMessage операцией += с TEXT("\r\n")
400 Возвращает LogMessage
```

<a id="sym-817575"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 404 · function

```
bool UTG_Pin::GetValue(float & OutValue) const
```

AST · строки 404–433

```
406 Если (IsArgScalar())
408   Если (IsArgVariant())
412     Записывает в OutValue значение GetSelfVar()->GetAs<FTG_Variant>().EditScalar()
414   Иначе
416     Объявляет — FName CPPType = GetArgumentCPPTypeName();
417     Если (CPPType == TEXT("int32"))
419       Записывает в OutValue значение GetSelfVar()->GetAs<int32>()
421     Иначе
421       Если (CPPType == TEXT("uint32"))
423         Записывает в OutValue значение GetSelfVar()->GetAs<uint32>()
425       Иначе
427         Записывает в OutValue значение GetSelfVar()->GetAs<float>()
430   Возвращает true
432 Возвращает false
```

<a id="sym-817576"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 435 · function

```
bool UTG_Pin::GetValue(bool & OutValue) const
```

AST · строки 435–443

```
437 Если (IsArgBool())
439   Записывает в OutValue значение GetSelfVar()->GetAs<bool>()
440   Возвращает true
442 Возвращает false
```

<a id="sym-817577"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 445 · function

```
bool UTG_Pin::GetValue(FString & OutValue) const
```

AST · строки 445–453

```
447 Если (IsArgString())
449   Записывает в OutValue значение GetSelfVar()->GetAs<FString>()
450   Возвращает true
452 Возвращает false
```

<a id="sym-817578"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 455 · function

```
bool UTG_Pin::GetValue(FLinearColor & OutValue) const
```

AST · строки 455–488

```
457 Если (IsArgColor())
459   Если (IsArgVariant())
463     Записывает в OutValue значение GetSelfVar()->GetAs<FTG_Variant>().EditColor()
465   Иначе
467     Записывает в OutValue значение GetSelfVar()->GetAs<FLinearColor>()
469   Возвращает true
471 Иначе
471   Если (IsArgVector())
473     Если (IsArgVariant())
477       Объявляет — FVector4f VecValue = GetSelfVar()->GetAs<FTG_Variant>().EditVector();
478       Записывает в OutValue значение *(reinterpret_cast<FLinearColor*>(&VecValue))
480     Иначе
482       Объявляет — FVector4f VecValue = GetSelfVar()->GetAs<FVector4f>();
483       Записывает в OutValue значение *(reinterpret_cast<FLinearColor*>(&VecValue))
485     Возвращает true
487 Возвращает false
```

<a id="sym-817579"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 491 · function

```
bool UTG_Pin::GetValue(FVector4f & OutValue) const
```

AST · строки 491–524

```
493 Если (IsArgColor())
495   Если (IsArgVariant())
499     Объявляет — FLinearColor ColValue = GetSelfVar()->GetAs<FTG_Variant>().EditColor();
500     Записывает в OutValue значение *(reinterpret_cast<FVector4f*>(&ColValue))
502   Иначе
504     Объявляет — FLinearColor ColValue = GetSelfVar()->GetAs<FLinearColor>();
505     Записывает в OutValue значение *(reinterpret_cast<FVector4f*>(&ColValue))
507   Возвращает true
509 Иначе
509   Если (IsArgVector())
511     Если (IsArgVariant())
515       Записывает в OutValue значение GetSelfVar()->GetAs<FTG_Variant>().EditVector()
517     Иначе
519       Записывает в OutValue значение GetSelfVar()->GetAs<FVector4f>()
521     Возвращает true
523 Возвращает false
```

<a id="sym-817580"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 526 · function

```
bool UTG_Pin::GetValue(FTG_Texture & OutValue) const
```

AST · строки 526–549

```
528 Если (IsArgArray())
530   Объявляет — FTG_VariantArray& VarArray = GetSelfVar()->GetAs<FTG_VariantArray>();
531   Записывает в OutValue значение VarArray.GetViewTexture()
532   Возвращает true
534 Иначе
534   Если (IsArgTexture())
536     Если (IsArgVariant())
540       Записывает в OutValue значение GetSelfVar()->GetAs<FTG_Variant>().EditTexture()
542     Иначе
544       Записывает в OutValue значение GetSelfVar()->GetAs<FTG_Texture>()
546     Возвращает true
548 Возвращает false
```

<a id="sym-817581"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 551 · function

```
bool UTG_Pin::GetValue(FTG_VariantArray & OutValue) const
```

AST · строки 551–559

```
553 Если (IsArgArray())
555   Записывает в OutValue значение GetSelfVar()->GetAs<FTG_VariantArray>()
556   Возвращает true
558 Возвращает false
```

<a id="sym-817582"></a>

## UTG_Pin::GetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 564 · function

```
bool UTG_Pin::GetValue(FTG_Variant & OutValue) const
```

AST · строки 564–589

```
566 Если (IsArgVariant())
568   Вызывает check(!IsArgArray())
569   Записывает в OutValue значение GetSelfVar()->GetAs<FTG_Variant>()
570   Возвращает true
573 Если (GetValue(OutValue.EditScalar()))
574   Возвращает true
576 Если (IsArgColor())
578   Возвращает GetValue(OutValue.EditColor())
580 Иначе
580   Если (IsArgVector())
582     Возвращает GetValue(OutValue.EditVector())
585 Если (GetValue(OutValue.EditTexture()))
586   Возвращает true
588 Возвращает false
```

<a id="sym-817583"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 591 · function

```
bool UTG_Pin::SetValue(const float * Value,size_t Count)
```

AST · строки 591–603

```
593 Если (Count == 1)
594   Возвращает SetValue(*Value)
595 Иначе
595   Если (Count == 4)
597     Если (IsArgColor() || IsArgVector())
598       Возвращает SetValue(*reinterpret_cast<const FLinearColor*>(Value))
601 Вызывает check(false)
602 Возвращает false
```

<a id="sym-817584"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 605 · function

```
bool UTG_Pin::SetValue(const FTG_TextureDescriptor & Value)
```

AST · строки 605–611

```
607 Вызывает Modify(true)
608 Записывает в EditSelfVar()->EditAs<FTG_TextureDescriptor>() значение Value
609 Вызывает NotifyPinSelfVarChanged()
610 Возвращает true
```

<a id="sym-817585"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 613 · function

```
bool UTG_Pin::SetValue(float Value)
```

AST · строки 613–644

```
615 Если (IsArgScalar())
617   Вызывает Modify()
619   Если (IsArgVariant())
621     Записывает в EditSelfVar()->EditAs<FTG_Variant>().EditScalar() значение Value
623   Иначе
625     Объявляет — FName CPPType = GetArgumentCPPTypeName();
626     Если (CPPType == TEXT("int32"))
628       Записывает в EditSelfVar()->EditAs<int32>() значение (int32)Value
630     Иначе
630       Если (CPPType == TEXT("uint32"))
632         Записывает в EditSelfVar()->EditAs<uint32>() значение (uint32)Value
634       Иначе
636         Записывает в EditSelfVar()->EditAs<float>() значение Value
640   Вызывает NotifyPinSelfVarChanged()
641   Возвращает true
643 Возвращает false
```

<a id="sym-817586"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 646 · function

```
bool UTG_Pin::SetValue(bool bValue)
```

AST · строки 646–657

```
648 Если (IsArgBool())
650   Вызывает Modify()
651   Записывает в EditSelfVar()->EditAs<bool>() значение bValue
652   Вызывает NotifyPinSelfVarChanged()
654   Возвращает true
656 Возвращает false
```

<a id="sym-817587"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 659 · function

```
bool UTG_Pin::SetValue(FString Value)
```

AST · строки 659–670

```
661 Если (IsArgString())
663   Вызывает Modify()
664   Записывает в EditSelfVar()->EditAs<FString>() значение Value
665   Вызывает NotifyPinSelfVarChanged()
667   Возвращает true
669 Возвращает false
```

<a id="sym-817588"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 672 · function

```
bool UTG_Pin::SetValue(const FLinearColor & Value)
```

AST · строки 672–707

```
674 Если (IsArgColor())
676   Вызывает Modify()
678   Если (IsArgVariant())
680     Записывает в EditSelfVar()->EditAs<FTG_Variant>().EditColor() значение Value
682   Иначе
684     Записывает в EditSelfVar()->EditAs<FLinearColor>() значение Value
687   Вызывает NotifyPinSelfVarChanged()
688   Возвращает true
690 Иначе
690   Если (IsArgVector())
692     Вызывает Modify()
694     Если (IsArgVariant())
696       Записывает в EditSelfVar()->EditAs<FTG_Variant>().EditVector() значение Value
698     Иначе
700       Записывает в EditSelfVar()->EditAs<FVector4f>() значение Value
703     Вызывает NotifyPinSelfVarChanged()
704     Возвращает true
706 Возвращает false
```

<a id="sym-817589"></a>

## UTG_Pin::SetValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Pin.cpp, строка 710 · function

```
bool UTG_Pin::SetValue(const FVector4f & Value)
```

AST · строки 710–745

```
712 Если (IsArgColor())
714   Вызывает Modify()
716   Если (IsArgVariant())
718     Записывает в EditSelfVar()->EditAs<FTG_Variant>().EditColor() значение Value
720   Иначе
722     Записывает в EditSelfVar()->EditAs<FLinearColor>() значение Value
725   Вызывает NotifyPinSelfVarChanged()
726   Возвращает true
728 Иначе
728   Если (IsArgVector())
730     Вызывает Modify()
732     Если (IsArgVariant())
734       Записывает в EditSelfVar()->EditAs<FTG_Variant>().EditVector() значение Value
736     Иначе
738       Записывает в EditSelfVar()->EditAs<FVector4f>() значение Value
741     Вызывает NotifyPinSelfVarChanged()
742     Возвращает true
744 Возвращает false
```

<a id="sym-817590"></a>

## FTG_Argument::IsScalar

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 13 · function

```
bool FTG_Argument::IsScalar() const
```

AST · строки 13–16

```
15 Возвращает (CPPTypeName == TEXT("float")) || (CPPTypeName == TEXT("int32")) || (CPPTypeName == TEXT("uint32")) || CPPTypeName == FTG_Variant::GetArgNameFromType(ETG_VariantType::Scalar)
```

<a id="sym-817591"></a>

## FTG_Argument::IsBool

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 18 · function

```
bool FTG_Argument::IsBool() const
```

AST · строки 18–21

```
20 Возвращает CPPTypeName == TEXT("bool")
```

<a id="sym-817592"></a>

## FTG_Argument::IsString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 23 · function

```
bool FTG_Argument::IsString() const
```

AST · строки 23–27

```
25 Возвращает CPPTypeName == TEXT("FString") || CPPTypeName == TEXT("FText")
```

<a id="sym-817593"></a>

## FTG_Argument::IsColor

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 29 · function

```
bool FTG_Argument::IsColor() const
```

AST · строки 29–32

```
31 Возвращает CPPTypeName == TEXT("FLinearColor") || CPPTypeName == FTG_Variant::GetArgNameFromType(ETG_VariantType::Color)
```

<a id="sym-817594"></a>

## FTG_Argument::IsVector

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 34 · function

```
bool FTG_Argument::IsVector() const
```

AST · строки 34–37

```
36 Возвращает (CPPTypeName == TEXT("FVector4f")) || CPPTypeName == FTG_Variant::GetArgNameFromType(ETG_VariantType::Vector)
```

<a id="sym-817595"></a>

## FTG_Argument::IsTexture

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 39 · function

```
bool FTG_Argument::IsTexture() const
```

AST · строки 39–42

```
41 Возвращает CPPTypeName == TEXT("FTG_Texture") || CPPTypeName == FTG_Variant::GetArgNameFromType(ETG_VariantType::Texture)
```

<a id="sym-817596"></a>

## FTG_Argument::IsArray

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 44 · function

```
bool FTG_Argument::IsArray() const
```

AST · строки 44–47

```
46 Возвращает CPPTypeName == TEXT("FTG_VariantArray")
```

<a id="sym-817597"></a>

## FTG_Argument::IsVariant

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 48 · function

```
bool FTG_Argument::IsVariant() const
```

AST · строки 48–60

```
50 Если (CPPTypeName == TEXT("FTG_Variant"))
51   Возвращает true
53 Перебор — for (auto VariantType : TEnumRange<ETG_VariantType>())
55   Если (CPPTypeName == FTG_Variant::GetArgNameFromType(VariantType))
56     Возвращает true
59 Возвращает false
```

<a id="sym-817598"></a>

## FTG_Argument::IsObject

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 62 · function

```
bool FTG_Argument::IsObject(UClass * InClass) const
```

AST · строки 62–70

```
64 Объявляет — UClass* Result = StaticLoadClass(UObject::StaticClass(), nullptr, *CPPTypeName.ToString(), nullptr, LOAD_None, nullptr);
65 Если (Result)
67   Возвращает Result->IsChildOf(InClass)
69 Возвращает false
```

<a id="sym-817599"></a>

## FTG_Argument::GetMetaData

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 72 · function

```
bool FTG_Argument::GetMetaData(const FName KeyToFind,FString & OutValue)
```

AST · строки 72–84

```
74 Записывает в OutValue значение ""
76 Если (MetaDataMap.Contains(KeyToFind))
78   Записывает в OutValue значение MetaDataMap[KeyToFind]
80   Возвращает true
83 Возвращает false
```

<a id="sym-817600"></a>

## FTG_Argument::Hash

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 86 · function

```
FTG_Hash FTG_Argument::Hash(const FTG_Argument & Argument)
```

AST · строки 86–91

```
88 Объявляет — FTG_Hash v = TG_HashName(Argument.Name);
89 Обновляет v операцией += с static_cast<uint8>(Argument.ArgumentType.Flags)
90 Возвращает TG_Hash(v)
```

<a id="sym-817601"></a>

## TG_MakeArrayOfArgumentNames

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 93 · function

```
TArray<FName> TG_MakeArrayOfArgumentNames(const FTG_Arguments & InArguments)
```

AST · строки 93–102

```
95 Объявляет — TArray<FName> Names;
96 Вызывает Names.Empty(InArguments.Num())
97 Перебор — for (auto& Arg : InArguments)
99   Вызывает Names.Add(Arg.Name)
101 Возвращает Names
```

<a id="sym-817602"></a>

## FTG_ArgumentSet::Hash

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 104 · function

```
FTG_Hash FTG_ArgumentSet::Hash(const FTG_ArgumentSet & Set)
```

AST · строки 104–112

```
106 Объявляет — FTG_Hash v = 0;
107 Перебор — for (const auto& it : Set.Arguments)
109   Обновляет v операцией += с it.Hash()
111 Возвращает TG_Hash(v)
```

<a id="sym-817603"></a>

## FTG_ArgumentSet::FindName

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 114 · function

```
FTG_Index FTG_ArgumentSet::FindName(FTG_Name & Name) const
```

AST · строки 114–124

```
116 Объявляет — FTG_Index i = 0;
117 Перебор — for (const auto& it : Arguments)
119   Если (it.GetName().Compare(Name) == 0)
120     Возвращает i
121   Операция — ++i
123 Возвращает FTG_Id::INVALID_INDEX
```

<a id="sym-817604"></a>

## FTG_ArgumentSet::FindHash

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 126 · function

```
FTG_Index FTG_ArgumentSet::FindHash(FTG_Hash Hash) const
```

AST · строки 126–136

```
128 Объявляет — FTG_Index i = 0;
129 Перебор — for (const auto& it : Arguments)
131   Если (it.Hash() == Hash)
132     Возвращает i
133   Операция — ++i
135 Возвращает FTG_Id::INVALID_INDEX
```

<a id="sym-817605"></a>

## FTG_Signature::FTG_Signature

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 138 · function

```
FTG_Signature::FTG_Signature(const FInit & Init)
```

AST · строки 138–172

```
138 Инициализирует — : Name(Init.Name)
141 Перебор — for (auto& Argument : Init.Arguments)
143   Выбор ветви — switch (Argument.GetType().GetAccess())
145     Ветка ETG_Access::In
146     Ветка ETG_Access::InSetting
147       Вызывает InArgs.Arguments.Add(Argument)
148       Выходит из ближайшего цикла или switch — break;
150     Ветка ETG_Access::Out
151     Ветка ETG_Access::OutSetting
152       Вызывает OutArgs.Arguments.Add(Argument)
153       Выходит из ближайшего цикла или switch — break;
155     Ветка ETG_Access::InParam
156     Ветка ETG_Access::InParamSetting
157       Вызывает InArgs.Arguments.Add(Argument)
158       Записывает в bIsParam значение true
159       Выходит из ближайшего цикла или switch — break;
161     Ветка ETG_Access::OutParam
162     Ветка ETG_Access::OutParamSetting
163       Вызывает OutArgs.Arguments.Add(Argument)
164       Записывает в bIsParam значение true
165       Выходит из ближайшего цикла или switch — break;
167     Ветка ETG_Access::Private
168       Вызывает PrivateArgs.Arguments.Add(Argument)
169       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-817606"></a>

## FTG_Signature::Hash

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 174 · function

```
FTG_Hash FTG_Signature::Hash(const FTG_Signature & Type)
```

AST · строки 174–180

```
176 Объявляет — FTG_Hash v = TG_HashName(Type.Name);
177 Обновляет v операцией += с Type.InArgs.Hash()
178 Обновляет v операцией += с Type.OutArgs.Hash()
179 Возвращает TG_Hash(v)
```

<a id="sym-817607"></a>

## FTG_Signature::GetArgument

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 182 · function

```
const FTG_Argument & FTG_Signature::GetArgument(int32 ArgIdx)
```

Границы Ctags · строки 182–199

```
184 Если (ArgIdx >= 0)
186   Если (ArgIdx < InArgs.Arguments.Num())
187     Возвращает InArgs.Arguments[ArgIdx]
188   Обновляет ArgIdx операцией -= с InArgs.Arguments.Num()
190   Если (ArgIdx < OutArgs.Arguments.Num())
191     Возвращает OutArgs.Arguments[ArgIdx]
192   Обновляет ArgIdx операцией -= с OutArgs.Arguments.Num()
194   Если (ArgIdx < PrivateArgs.Arguments.Num())
195     Возвращает PrivateArgs.Arguments[ArgIdx]
198 Возвращает FTG_Argument::Invalid
```

<a id="sym-817608"></a>

## FTG_Signature::FindArgumentIndexFromHash

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 201 · function

```
FTG_Signature::IndexAccess FTG_Signature::FindArgumentIndexFromHash(FTG_Hash Hash) const
```

AST · строки 201–216

```
203 Объявляет — FTG_Index i = InArgs.FindHash(Hash);
204 Если (i != FTG_Id::INVALID_INDEX)
205   Возвращает { i, ETG_Access::In }
207 Записывает в i значение OutArgs.FindHash(Hash)
208 Если (i != FTG_Id::INVALID_INDEX)
209   Возвращает { i, ETG_Access::Out }
211 Записывает в i значение PrivateArgs.FindHash(Hash)
212 Если (i != FTG_Id::INVALID_INDEX)
213   Возвращает { i, ETG_Access::Private }
215 Возвращает IndexAccess()
```

<a id="sym-817609"></a>

## FTG_Signature::FindArgumentFromHash

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 218 · function

```
const FTG_Argument & FTG_Signature::FindArgumentFromHash(FTG_Hash Hash) const
```

Границы Ctags · строки 218–242

```
220 Объявляет — IndexAccess i = FindArgumentIndexFromHash(Hash);
221 Если (i.Index != FTG_Id::INVALID_INDEX)
223   Выбор ветви — switch (i.Access)
225     Ветка ETG_Access::In
226     Ветка ETG_Access::InParam
227     Ветка ETG_Access::InSetting
228     Ветка ETG_Access::InParamSetting
229       Возвращает InArgs.Get(i.Index)
231     Ветка ETG_Access::Out
232     Ветка ETG_Access::OutParam
233     Ветка ETG_Access::OutSetting
234     Ветка ETG_Access::OutParamSetting
235       Возвращает OutArgs.Get(i.Index)
237     Ветка ETG_Access::Private
238       Возвращает PrivateArgs.Get(i.Index)
241 Возвращает FTG_Argument::Invalid
```

<a id="sym-817610"></a>

## FTG_Signature::FindArgumentIndexFromName

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 244 · function

```
FTG_Signature::IndexAccess FTG_Signature::FindArgumentIndexFromName(FTG_Name & InName) const
```

AST · строки 244–259

```
246 Объявляет — FTG_Index i = InArgs.FindName(InName);
247 Если (i != FTG_Id::INVALID_INDEX)
248   Возвращает { i, ETG_Access::In }
250 Записывает в i значение OutArgs.FindName(InName)
251 Если (i != FTG_Id::INVALID_INDEX)
252   Возвращает { i, ETG_Access::Out }
254 Записывает в i значение PrivateArgs.FindName(InName)
255 Если (i != FTG_Id::INVALID_INDEX)
256   Возвращает { i, ETG_Access::Private }
258 Возвращает IndexAccess()
```

<a id="sym-817611"></a>

## FTG_Signature::FindArgumentFromName

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 261 · function

```
const FTG_Argument & FTG_Signature::FindArgumentFromName(FTG_Name & InName) const
```

Границы Ctags · строки 261–285

```
263 Объявляет — IndexAccess i = FindArgumentIndexFromName(InName);
264 Если (i.Index != FTG_Id::INVALID_INDEX)
266   Выбор ветви — switch (i.Access)
268     Ветка ETG_Access::In
269     Ветка ETG_Access::InParam
270     Ветка ETG_Access::InSetting
271     Ветка ETG_Access::InParamSetting
272       Возвращает InArgs.Get(i.Index)
274     Ветка ETG_Access::Out
275     Ветка ETG_Access::OutParam
276     Ветка ETG_Access::OutSetting
277     Ветка ETG_Access::OutParamSetting
278       Возвращает OutArgs.Get(i.Index)
280     Ветка ETG_Access::Private
281       Возвращает PrivateArgs.Get(i.Index)
284 Возвращает FTG_Argument::Invalid
```

<a id="sym-817612"></a>

## FTG_Signature::GenerateMappingArgIdxTable

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Signature.cpp, строка 289 · function

```
FTG_Indices FTG_Signature::GenerateMappingArgIdxTable(const FTG_Signature & FromSignature,const FTG_Signature & ToSignature)
```

AST · строки 289–336

```
291 Объявляет — FTG_Indices NewIdxToOld;
292 Объявляет — FTG_Index OldArgIdxOffset = 0;
294 Перебор — for (const FTG_Argument& NewArg : ToSignature.GetInArguments())
296   Объявляет — FTG_Index OldArgIdx = FromSignature.FindInputArgument(NewArg.Name);
298   Если (OldArgIdx != FTG_Id::INVALID_INDEX)
301     Если (FromSignature.GetInArguments()[OldArgIdx].CPPTypeName != NewArg.CPPTypeName)
302       Записывает в OldArgIdx значение FTG_Id::INVALID_INDEX
304   Вызывает NewIdxToOld.Add((OldArgIdx != FTG_Id::INVALID_INDEX ? OldArgIdx + OldArgIdxOffset : FTG_Id::INVALID_INDEX))
306 Обновляет OldArgIdxOffset операцией += с FromSignature.InArgs.Arguments.Num()
308 Перебор — for (const FTG_Argument& NewArg : ToSignature.GetOutArguments())
310   Объявляет — FTG_Index OldArgIdx = FromSignature.FindOutputArgument(NewArg.Name);
312   Если (OldArgIdx != FTG_Id::INVALID_INDEX)
315     Если (FromSignature.GetOutArguments()[OldArgIdx].CPPTypeName != NewArg.CPPTypeName)
316       Записывает в OldArgIdx значение FTG_Id::INVALID_INDEX
318   Вызывает NewIdxToOld.Add((OldArgIdx != FTG_Id::INVALID_INDEX ? OldArgIdx + OldArgIdxOffset : FTG_Id::INVALID_INDEX))
320 Обновляет OldArgIdxOffset операцией += с FromSignature.OutArgs.Arguments.Num()
322 Перебор — for (const FTG_Argument& NewArg : ToSignature.GetPrivateArguments())
324   Объявляет — FTG_Index OldArgIdx = FromSignature.FindPrivateArgument(NewArg.Name);
326   Если (OldArgIdx != FTG_Id::INVALID_INDEX)
329     Если (FromSignature.GetPrivateArguments()[OldArgIdx].CPPTypeName != NewArg.CPPTypeName)
330       Записывает в OldArgIdx значение FTG_Id::INVALID_INDEX
332   Вызывает NewIdxToOld.Add((OldArgIdx != FTG_Id::INVALID_INDEX ? OldArgIdx + OldArgIdxOffset : FTG_Id::INVALID_INDEX))
335 Возвращает NewIdxToOld
```

<a id="sym-817613"></a>

## operator <<

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Texture.cpp, строка 11 · function

```
FArchive & operator <<(FArchive & Ar,FTG_TextureDescriptor & D)
```

Границы Ctags · строки 11–30

```
13 Объявляет — int32 Version = Ar.CustomVer(FTG_CustomVersion::GUID);
14 Операция — Ar << D.Width
15 Операция — Ar << D.Height
16 Операция — Ar << D.TextureFormat
18 Если (Ar.IsLoading())
21   Если (Version < FTG_CustomVersion::TGTextureDescAdded_bSRGB)
22     Записывает в D.bIsSRGB значение false
23   Иначе
24     Операция — Ar << D.bIsSRGB
26 Иначе
27   Операция — Ar << D.bIsSRGB
29 Возвращает Ar
```

<a id="sym-817614"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Texture.cpp, строка 32 · function

```
FString TG_Var_LogValue(FTG_Texture & Value)
```

AST · строки 32–39

```
34 Если (!Value.RasterBlob)
35   Возвращает TEXT("FTG_Texture nullptr")
37 Возвращает FString::Printf(TEXT("FTG_Texture [%s] %dx%d"), *Value.RasterBlob->DisplayName(), Value.RasterBlob->GetWidth(), Value.RasterBlob->GetHeight())
```

<a id="sym-817615"></a>

## FTG_Texture::operator ==

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Texture.cpp, строка 41 · function

```
bool FTG_Texture::operator ==(const FTG_Texture & RHS) const
```

AST · строки 41–45

```
43 Возвращает (this->RasterBlob == RHS.RasterBlob && this->TexturePath == RHS.TexturePath)
```

<a id="sym-817616"></a>

## FTG_Texture::ResetTexturePath

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Texture.cpp, строка 47 · function

```
void FTG_Texture::ResetTexturePath()
```

Передаёт управление TexturePath.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает TexturePath.Empty()
```

<a id="sym-817617"></a>

## operator <<

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Texture.cpp, строка 52 · function

```
FArchive & operator <<(FArchive & Ar,FTG_Texture & T)
```

Границы Ctags · строки 52–64

```
54 Вызывает Ar.UsingCustomVersion(FTG_CustomVersion::GUID)
55 Объявляет — int32 Version = Ar.CustomVer(FTG_CustomVersion::GUID);
57 Если (Ar.IsSaving() || (Ar.IsLoading() && Version >= FTG_CustomVersion::TGTextureAddedTexturePath))
60   Операция — Ar << T.TexturePath
62 Операция — Ar << T.Descriptor
63 Возвращает Ar
```

<a id="sym-817618"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 19 · function

```
FString TG_Var_LogValue(uint8 & Value)
```

AST · строки 19–23

```
21 Объявляет — FString LogMessage = FString::FromInt(Value);
22 Возвращает LogMessage
```

<a id="sym-817619"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 25 · function

```
FString TG_Var_LogValue(bool & Value)
```

AST · строки 25–29

```
27 Объявляет — FString LogMessage = (Value ? TEXT("true") : TEXT("false"));
28 Возвращает LogMessage
```

<a id="sym-817620"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 31 · function

```
FString TG_Var_LogValue(int & Value)
```

AST · строки 31–35

```
33 Объявляет — FString LogMessage = FString::FromInt(Value);
34 Возвращает LogMessage
```

<a id="sym-817621"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 37 · function

```
FString TG_Var_LogValue(float & Value)
```

AST · строки 37–41

```
39 Объявляет — FString LogMessage = FString::SanitizeFloat(Value);
40 Возвращает LogMessage
```

<a id="sym-817622"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 43 · function

```
FString TG_Var_LogValue(FName & Value)
```

AST · строки 43–47

```
45 Объявляет — FString LogMessage = Value.ToString();
46 Возвращает LogMessage
```

<a id="sym-817623"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 48 · function

```
FString TG_Var_LogValue(FString & Value)
```

AST · строки 48–51

```
50 Возвращает Value
```

<a id="sym-817624"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 52 · function

```
FString TG_Var_LogValue(FLinearColor & Value)
```

AST · строки 52–56

```
54 Объявляет — FString LogMessage = Value.ToString();
55 Возвращает LogMessage
```

<a id="sym-817625"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 57 · function

```
FString TG_Var_LogValue(FVector4f & Value)
```

AST · строки 57–62

```
60 Объявляет — FString LogMessage = FString::Printf(TEXT("%3.3f,%3.3f,%3.3f,%3.3f"), Value.X, Value.Y, Value.Z, Value.W);
61 Возвращает LogMessage
```

<a id="sym-817626"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 63 · function

```
FString TG_Var_LogValue(FVector2f & Value)
```

AST · строки 63–67

```
65 Объявляет — FString LogMessage = Value.ToString();
66 Возвращает LogMessage
```

<a id="sym-817627"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 68 · function

```
FString TG_Var_LogValue(TObjectPtr<UObject> & Value)
```

AST · строки 68–77

```
70 Если (Value.Get())
72   Объявляет — auto Name = Value->GetClass()->GetName();
73   Возвращает FString::Printf(TEXT("%s [%s]"), *Name, *Value->GetName())
75 Иначе
76   Возвращает TEXT("nullptr")
```

<a id="sym-817628"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 79 · function

```
FString TG_Var_LogValue(FTG_OutputSettings & Value)
```

AST · строки 79–83

```
81 Объявляет — FString LogMessage = Value.ToString();
82 Возвращает LogMessage
```

<a id="sym-817629"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 85 · function

```
FString TG_Var_LogValue(FTG_TextureDescriptor & Value)
```

AST · строки 85–89

```
87 Объявляет — FString LogMessage = Value.ToString();
88 Возвращает LogMessage
```

<a id="sym-817630"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 91 · function

```
FString TG_Var_LogValue(FPatternMaskPlacement_TS & Value)
```

AST · строки 91–95

```
93 Объявляет — FString LogMessage = Value.ToString();
94 Возвращает LogMessage
```

<a id="sym-817631"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 97 · function

```
FString TG_Var_LogValue(FPatternMaskJitter_TS & Value)
```

AST · строки 97–101

```
99 Объявляет — FString LogMessage = Value.ToString();
100 Возвращает LogMessage
```

<a id="sym-817632"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 103 · function

```
FString TG_Var_LogValue(FPatternMaskBevel_TS & Value)
```

AST · строки 103–107

```
105 Объявляет — FString LogMessage = Value.ToString();
106 Возвращает LogMessage
```

<a id="sym-817633"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 109 · function

```
FString TG_Var_LogValue(FPatternMaskCutout_TS & Value)
```

AST · строки 109–113

```
111 Объявляет — FString LogMessage = Value.ToString();
112 Возвращает LogMessage
```

<a id="sym-817634"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 115 · function

```
FString TG_Var_LogValue(FGradientDir_TS & Value)
```

AST · строки 115–119

```
117 Объявляет — FString LogMessage = Value.ToString();
118 Возвращает LogMessage
```

<a id="sym-817635"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 121 · function

```
void TG_Var_SetValueFromString(int & Value,const FString & StrVal)
```

AST · строки 121–124

```
123 Записывает в Value значение FCString::Atoi(*StrVal)
```

<a id="sym-817636"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 125 · function

```
void TG_Var_SetValueFromString(bool & Value,const FString & StrVal)
```

AST · строки 125–128

```
127 Записывает в Value значение FCString::ToBool(*StrVal)
```

<a id="sym-817637"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 130 · function

```
void TG_Var_SetValueFromString(float & Value,const FString & StrVal)
```

AST · строки 130–133

```
132 Записывает в Value значение FCString::Atof(*StrVal)
```

<a id="sym-817638"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 134 · function

```
void TG_Var_SetValueFromString(uint8 & Value,const FString & StrVal)
```

AST · строки 134–137

```
136 Записывает в Value значение static_cast<uint8>(FCString::Atoi(*StrVal))
```

<a id="sym-817639"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 138 · function

```
void TG_Var_SetValueFromString(FName & Value,const FString & StrVal)
```

AST · строки 138–141

```
140 Записывает в Value значение FName(StrVal)
```

<a id="sym-817640"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 142 · function

```
void TG_Var_SetValueFromString(FString & Value,const FString & StrVal)
```

Выполняет присваивание Value из StrVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в Value значение StrVal
```

<a id="sym-817641"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 146 · function

```
void TG_Var_SetValueFromString(FLinearColor & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817642"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 150 · function

```
void TG_Var_SetValueFromString(FVector4f & Value,const FString & StrVal)
```

AST · строки 150–162

```
152 Объявляет — TArray<FString> StringArray;
153 Вызывает StrVal.ParseIntoArray(StringArray, TEXT(","), true)
156 Вызывает check(StringArray.Num() == 4)
158 Записывает в Value.X значение FCString::Atof(*StringArray[0])
159 Записывает в Value.Y значение FCString::Atof(*StringArray[1])
160 Записывает в Value.Z значение FCString::Atof(*StringArray[2])
161 Записывает в Value.W значение FCString::Atof(*StringArray[3])
```

<a id="sym-817643"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 163 · function

```
void TG_Var_SetValueFromString(FVector2f & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817644"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 167 · function

```
void TG_Var_SetValueFromString(TObjectPtr<UObject> & Value,const FString & StrVal)
```

AST · строки 167–171

```
169 Объявляет — FSoftObjectPath objRef(StrVal);
170 Записывает в Value значение Cast<UObject>(objRef.TryLoad())
```

<a id="sym-817645"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 174 · function

```
void TG_Var_SetValueFromString(FTG_OutputSettings & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817646"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 179 · function

```
void TG_Var_SetValueFromString(FTG_TextureDescriptor & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817647"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 184 · function

```
void TG_Var_SetValueFromString(FTG_Material & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817648"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 189 · function

```
void TG_Var_SetValueFromString(FPatternMaskPlacement_TS & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817649"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 194 · function

```
void TG_Var_SetValueFromString(FPatternMaskJitter_TS & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817650"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 199 · function

```
void TG_Var_SetValueFromString(FPatternMaskBevel_TS & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817651"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 204 · function

```
void TG_Var_SetValueFromString(FPatternMaskCutout_TS & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817652"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 209 · function

```
void TG_Var_SetValueFromString(FGradientDir_TS & Value,const FString & StrVal)
```

Передаёт управление Value.InitFromString с аргументами StrVal. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает Value.InitFromString(StrVal)
```

<a id="sym-817653"></a>

## FTG_Var::LogHead

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 215 · function

```
FString FTG_Var::LogHead() const
```

AST · строки 215–218

```
217 Возвращает FString::Printf(TEXT("v%s"), *GetId().ToString())
```

<a id="sym-817654"></a>

## Generic_Simple_Serializer

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 225 · function

```
void Generic_Simple_Serializer(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 225–239

```
227 Объявляет — FProperty* Property = Info.Owner->GetClass()->FindPropertyByName(Info.Arg.GetName());
229 Объявляет — const T_PropertyType* TProperty = CastField<T_PropertyType>(Property);
230 Объявляет — const T_ValueType VarValue = Info.Var->GetAs<T_ValueType>();
232 Если (Info.CopyVarToProperty)
235   Вызывает TProperty->SetValue_InContainer(Info.Owner, VarValue)
237 Иначе
238   Записывает в Info.Var->EditAs<T_ValueType>() значение TProperty->GetPropertyValue(TProperty->template ContainerPtrToValuePtr<T_ValueType>(Info.Owner, Info.ClampedIndex()))
```

<a id="sym-817655"></a>

## Generic_Struct_Serializer

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 242 · function

```
void Generic_Struct_Serializer(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 242–270

```
244 Объявляет — FProperty* Property = Info.Owner->GetClass()->FindPropertyByName(Info.Arg.GetName());
247 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
248 Объявляет — T_ValueType* PropertyValue = StructProperty->ContainerPtrToValuePtr<T_ValueType>(Info.Owner, Info.ClampedIndex());
250 Если (Info.CopyVarToProperty)
252   Если (!Info.Var->IsEmpty() && Info.Var->IsValid())
254     Объявляет — T_ValueType* VarValue = &Info.Var->GetAs<T_ValueType>();
255     Вызывает StructProperty->SetValue_InContainer(Info.Owner, VarValue)
257   Иначе
259     Объявляет — T_ValueType* DefaultValue = StructProperty->ContainerPtrToValuePtrForDefaults<T_ValueType>(StructProperty->Struct, Info.Owner, Info.ClampedIndex());
260     Если (DefaultValue)
262       Вызывает StructProperty->SetValue_InContainer(Info.Owner, DefaultValue)
266 Иначе
268   Записывает в Info.Var->EditAs<T_ValueType>() значение *PropertyValue
```

<a id="sym-817656"></a>

## FTG_Var::FTG_Var

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 272 · function

```
FTG_Var::FTG_Var()
```

AST · строки 272–274

```
273 Пустое тело функции.
```

<a id="sym-817657"></a>

## FTG_Var::FTG_Var

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 276 · function

```
FTG_Var::FTG_Var(FTG_Id InPinUuid)
```

AST · строки 276–279

```
277 Инициализирует — : PinId(InPinUuid)
278 Пустое тело функции.
```

<a id="sym-817658"></a>

## FTG_Var::FTG_Var

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 281 · function

```
FTG_Var::FTG_Var(const FTG_Var & InVar)
```

AST · строки 281–285

```
282 Инициализирует — : PinId(InVar.PinId) , Concept(InVar.Concept)
284 Пустое тело функции.
```

<a id="sym-817659"></a>

## VarPropertySerializer_FTG_Texture

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 287 · function

```
void VarPropertySerializer_FTG_Texture(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 287–290

```
289 Вызывает Generic_Struct_Serializer<FTG_Texture>(Info)
```

<a id="sym-817660"></a>

## VarPropertySerializer_FTG_Material

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 292 · function

```
void VarPropertySerializer_FTG_Material(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 292–295

```
294 Вызывает Generic_Struct_Serializer<FTG_Material>(Info)
```

<a id="sym-817661"></a>

## VarPropertySerializer_FTG_VariantArray

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 297 · function

```
void VarPropertySerializer_FTG_VariantArray(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 297–304

```
300 Вызывает Generic_Struct_Serializer<FTG_VariantArray>(Info)
302 Если (!Info.CopyVarToProperty)
303   Вызывает Info.Var->SetArray()
```

<a id="sym-817662"></a>

## VarPropertySerializer_FVector4f

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 306 · function

```
void VarPropertySerializer_FVector4f(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 306–309

```
308 Вызывает Generic_Struct_Serializer<FVector4f>(Info)
```

<a id="sym-817663"></a>

## VarPropertySerializer_FVector2f

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 311 · function

```
void VarPropertySerializer_FVector2f(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 311–314

```
313 Вызывает Generic_Struct_Serializer<FVector2f>(Info)
```

<a id="sym-817664"></a>

## VarPropertySerializer_FLinearColor

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 316 · function

```
void VarPropertySerializer_FLinearColor(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 316–319

```
318 Вызывает Generic_Struct_Serializer<FLinearColor>(Info)
```

<a id="sym-817665"></a>

## VarPropertySerializer_int32

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 321 · function

```
void VarPropertySerializer_int32(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 321–324

```
323 Вызывает Generic_Simple_Serializer<FIntProperty, int32>(Info)
```

<a id="sym-817666"></a>

## VarPropertySerializer_uint32

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 326 · function

```
void VarPropertySerializer_uint32(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 326–329

```
328 Вызывает Generic_Simple_Serializer<FUInt32Property, int32>(Info)
```

<a id="sym-817667"></a>

## VarPropertySerializer_float

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 331 · function

```
void VarPropertySerializer_float(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 331–334

```
333 Вызывает Generic_Simple_Serializer<FFloatProperty, float>(Info)
```

<a id="sym-817668"></a>

## VarPropertySerializer_bool

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 336 · function

```
void VarPropertySerializer_bool(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 336–351

```
339 Объявляет — FProperty* Property = Info.Owner->GetClass()->FindPropertyByName(Info.Arg.GetName());
341 Объявляет — const FBoolProperty* TProperty = CastField<FBoolProperty>(Property);
342 Объявляет — const bool VarValue = Info.Var->GetAs<bool>();
344 Если (Info.CopyVarToProperty)
346   Вызывает TProperty->SetPropertyValue(TProperty->template ContainerPtrToValuePtr<bool>(Info.Owner, Info.ClampedIndex()), VarValue)
349 Иначе
350   Записывает в Info.Var->EditAs<bool>() значение TProperty->GetPropertyValue(TProperty->template ContainerPtrToValuePtr<bool>(Info.Owner, Info.ClampedIndex()))
```

<a id="sym-817669"></a>

## VarPropertySerializer_FName

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 353 · function

```
void VarPropertySerializer_FName(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 353–356

```
355 Вызывает Generic_Simple_Serializer<FNameProperty, FName>(Info)
```

<a id="sym-817670"></a>

## VarPropertySerializer_FString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 358 · function

```
void VarPropertySerializer_FString(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 358–361

```
360 Вызывает Generic_Simple_Serializer<FStrProperty, FString>(Info)
```

<a id="sym-817671"></a>

## VarPropertySerializer_UObjectPtr

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 363 · function

```
void VarPropertySerializer_UObjectPtr(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 363–366

```
365 Вызывает Generic_Struct_Serializer<FTG_Texture>(Info)
```

<a id="sym-817672"></a>

## VarPropertySerializer_FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 368 · function

```
void VarPropertySerializer_FTG_Variant(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 368–401

```
370 Объявляет — FProperty* Property = Info.Owner->GetClass()->FindPropertyByName(Info.Arg.GetName());
371 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
372 Объявляет — FTG_Variant* PropertyValue = StructProperty->ContainerPtrToValuePtr<FTG_Variant>(Info.Owner, Info.ClampedIndex());
374 Если (Info.CopyVarToProperty)
376   Если (!Info.Var->IsEmpty() && Info.Var->IsValid())
378     Если (!Info.Var->IsArray())
379       Записывает в *PropertyValue значение Info.Var->GetAs<FTG_Variant>()
380     Иначе
382       Объявляет — const FTG_VariantArray& VarArray = Info.Var->GetAs<FTG_VariantArray>();
383       Объявляет — int Index = Info.ClampedIndex();
384       Вызывает check(Index < VarArray.Num())
385       Записывает в *PropertyValue значение VarArray.GetArray()[Index]
389 Иначе
391   Если (!Info.Var->IsArray())
392     Вызывает Info.Var->SetAs<FTG_Variant>(*PropertyValue)
393   Иначе
395     Объявляет — FTG_VariantArray& VarArray = Info.Var->GetAs<FTG_VariantArray>();
396     Объявляет — int Index = Info.ClampedIndex();
397     Вызывает check(Index < VarArray.Num())
398     Вызывает VarArray.Set(Index, *PropertyValue)
```

<a id="sym-817673"></a>

## VarPropertySerializer_ObjectProperty

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 403 · function

```
void VarPropertySerializer_ObjectProperty(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 403–429

```
405 Объявляет — FProperty* Property = Info.Owner->GetClass()->FindPropertyByName(Info.Arg.GetName());
407 Объявляет — FObjectProperty* ObjectPtrProperty = CastField<FObjectProperty>(Property);
408 Если (ObjectPtrProperty)
410   Если (Info.CopyVarToProperty)
412     Объявляет — TObjectPtr<UObject> ObjectPtr = Info.Var->GetAs<TObjectPtr<UObject>>();
413     Вызывает ObjectPtrProperty->SetObjectPropertyValue_InContainer(Info.Owner, ObjectPtr.Get(), Info.ClampedIndex())
416     Если (Property->HasSetter())
418       Записывает в Info.Var->EditAs<TObjectPtr<UObject>>() значение ObjectPtrProperty->GetObjectPropertyValue_InContainer(Info.Owner, Info.ClampedIndex())
421   Иначе
423     Записывает в Info.Var->EditAs<TObjectPtr<UObject>>() значение ObjectPtrProperty->GetObjectPropertyValue_InContainer(Info.Owner, Info.ClampedIndex())
```

<a id="sym-817674"></a>

## VarPropertySerializer_StructProperty

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 431 · function

```
void VarPropertySerializer_StructProperty(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 431–452

```
433 Объявляет — FProperty* Property = Info.Owner->GetClass()->FindPropertyByName(Info.Arg.GetName());
435 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
437 Объявляет — const FName TypeName = FName(StructProperty->Struct->GetStructCPPName());
439 Объявляет — const auto WriterIt = FTG_Var::DefaultPropertySerializers.Find(TypeName);
440 Если (!WriterIt)
443   Вызывает UE_LOGF(LogTextureGraph, Warning, "Fails serialize Var %ls - Property %ls FPClass %ls CPPType %ls", *Info.Var->LogHead(), *Info.Arg.GetName().ToString(), *TypeName.ToString(), *Info.Arg.CPPTypeName.ToString())
448   Завершает вызов без значения
451 Вызывает (*WriterIt)(Info)
```

<a id="sym-817675"></a>

## VarPropertySerializer_ByteProperty

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 455 · function

```
void VarPropertySerializer_ByteProperty(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 455–473

```
457 Объявляет — FProperty* Property = Info.Owner->GetClass()->FindPropertyByName(Info.Arg.GetName());
459 Объявляет — const FByteProperty* ByteProperty = CastField<FByteProperty>(Property);
461 Объявляет — uint8 PropValue = ByteProperty->GetPropertyValue_InContainer(Info.Owner);
463 Объявляет — const uint8 VarValue = Info.Var->GetAs<uint8>();
465 Если (Info.CopyVarToProperty)
467   Вызывает ByteProperty->SetPropertyValue_InContainer(Info.Owner, VarValue, 0)
469 Иначе
471   Записывает в Info.Var->EditAs<uint8>() значение PropValue
```

<a id="sym-817676"></a>

## VarPropertySerializer_EnumProperty

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 475 · function

```
void VarPropertySerializer_EnumProperty(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 475–495

```
477 Объявляет — FProperty* Property = Info.Owner->GetClass()->FindPropertyByName(Info.Arg.GetName());
479 Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property);
481 Объявляет — uint32 PropValue = 0;
482 Вызывает EnumProperty->GetValue_InContainer(Info.Owner, &PropValue)
483 Объявляет — auto enumVal = EnumProperty->GetEnum();
485 Объявляет — const int32 VarValue = Info.Var->GetAs<int32>();
487 Если (Info.CopyVarToProperty)
489   Вызывает EnumProperty->SetValue_InContainer(Info.Owner, &VarValue)
491 Иначе
493   Записывает в Info.Var->EditAs<int32>() значение PropValue
```

<a id="sym-817677"></a>

## VarPropertySerializer_FTG_OutputSettings

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 497 · function

```
void VarPropertySerializer_FTG_OutputSettings(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 497–500

```
499 Вызывает Generic_Struct_Serializer<FTG_OutputSettings>(Info)
```

<a id="sym-817678"></a>

## VarPropertySerializer_FTG_TextureDescriptor

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 502 · function

```
void VarPropertySerializer_FTG_TextureDescriptor(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 502–505

```
504 Вызывает Generic_Struct_Serializer<FTG_TextureDescriptor>(Info)
```

<a id="sym-817679"></a>

## VarPropertySerializer_FGradientDir_TS

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 507 · function

```
void VarPropertySerializer_FGradientDir_TS(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 507–510

```
509 Вызывает Generic_Struct_Serializer<FGradientDir_TS>(Info)
```

<a id="sym-817680"></a>

## VarPropertySerializer_FPatternMaskCutout_TS

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 511 · function

```
void VarPropertySerializer_FPatternMaskCutout_TS(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 511–514

```
513 Вызывает Generic_Struct_Serializer<FPatternMaskCutout_TS>(Info)
```

<a id="sym-817681"></a>

## VarPropertySerializer_FPatternMaskBevel_TS

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 515 · function

```
void VarPropertySerializer_FPatternMaskBevel_TS(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 515–518

```
517 Вызывает Generic_Struct_Serializer<FPatternMaskBevel_TS>(Info)
```

<a id="sym-817682"></a>

## VarPropertySerializer_FPatternMaskJitter_TS

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 519 · function

```
void VarPropertySerializer_FPatternMaskJitter_TS(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 519–522

```
521 Вызывает Generic_Struct_Serializer<FPatternMaskJitter_TS>(Info)
```

<a id="sym-817683"></a>

## VarPropertySerializer_FPatternMaskPlacement_TS

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 523 · function

```
void VarPropertySerializer_FPatternMaskPlacement_TS(FTG_Var::VarPropertySerialInfo & Info)
```

AST · строки 523–526

```
525 Вызывает Generic_Struct_Serializer<FPatternMaskPlacement_TS>(Info)
```

<a id="sym-817684"></a>

## FTG_Var::RegisterDefaultSerializers

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 559 · function

```
void FTG_Var::RegisterDefaultSerializers()
```

AST · строки 559–561

```
560 Пустое тело функции.
```

<a id="sym-817685"></a>

## FTG_Var::RegisterVarPropertySerializer

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 563 · function

```
void FTG_Var::RegisterVarPropertySerializer(FName CPPTypeName,FTG_Var::VarPropertySerializer Serializer)
```

Передаёт управление DefaultPropertySerializers.Add с аргументами CPPTypeName, Serializer. Сам вызов записан как отдельная инструкция.

AST · строки 563–566

```
565 Вызывает DefaultPropertySerializers.Add(CPPTypeName, Serializer)
```

<a id="sym-817686"></a>

## FTG_Var::UnregisterVarPropertySerializer

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 567 · function

```
void FTG_Var::UnregisterVarPropertySerializer(FName CPPTypeName)
```

Передаёт управление DefaultPropertySerializers.Remove с аргументами CPPTypeName. Сам вызов записан как отдельная инструкция.

AST · строки 567–570

```
569 Вызывает DefaultPropertySerializers.Remove(CPPTypeName)
```

<a id="sym-817687"></a>

## FTG_Var::CopyGeneric

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 573 · function

```
bool FTG_Var::CopyGeneric(UTG_Expression * Owner,const FTG_Argument & Arg,bool CopyVarToProperty,int Index)
```

AST · строки 573–617

```
575 Объявляет — FProperty* Property = Owner->GetClass()->FindPropertyByName(Arg.GetName());
576 Если (Property)
578   Объявляет — const FFieldClass* PropertyClass = Property->GetClass();
579   Вызывает check(PropertyClass)
580   Объявляет — FName PropertyClassName = PropertyClass->GetFName();
582   Объявляет — auto SerializerIt = FTG_Var::DefaultPropertySerializers.Find(PropertyClassName);
585   Если (!SerializerIt)
588     Объявляет — FName ArgTypeName = FName(Property->GetCPPType());
589     Записывает в SerializerIt значение FTG_Var::DefaultPropertySerializers.Find(ArgTypeName)
591     Если (!SerializerIt)
593       Вызывает UE_LOGF(LogTextureGraph, Warning, "Fails serialize Var %ls - Property %ls FPClass %ls CPPType %ls", *LogHead(), *Arg.GetName().ToString(), *PropertyClassName.ToString(), *ArgTypeName.ToString())
598       Возвращает false
602   Объявляет — VarPropertySerialInfo Info = { this, Owner, Arg, Index, CopyVarToProperty };
610   Вызывает (*SerializerIt)(Info)
612   Возвращает true
616 Возвращает false
```

<a id="sym-817688"></a>

## FTG_Var::CopyTo

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 619 · function

```
void FTG_Var::CopyTo(UTG_Expression * Owner,FTG_Argument & Arg,int Index)
```

Передаёт управление Owner->CopyVarToExpressionArgument с аргументами Arg, this. Сам вызов записан как отдельная инструкция.

AST · строки 619–622

```
621 Вызывает Owner->CopyVarToExpressionArgument(Arg, this)
```

<a id="sym-817689"></a>

## FTG_Var::CopyFrom

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 624 · function

```
void FTG_Var::CopyFrom(UTG_Expression * Owner,FTG_Argument & Arg,int Index)
```

Передаёт управление Owner->CopyVarFromExpressionArgument с аргументами Arg, this. Сам вызов записан как отдельная инструкция.

AST · строки 624–627

```
626 Вызывает Owner->CopyVarFromExpressionArgument(Arg, this)
```

<a id="sym-817690"></a>

## FTG_Var::CopyTo

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 629 · function

```
void FTG_Var::CopyTo(FTG_Var * InVar)
```

AST · строки 629–635

```
631 Если (Concept.IsValid() && InVar)
633   Записывает в InVar->Concept значение Concept->Clone()
```

<a id="sym-817691"></a>

## FTG_Var::CopyFrom

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 637 · function

```
void FTG_Var::CopyFrom(FTG_Var * InVar)
```

AST · строки 637–643

```
639 Если (InVar && InVar->Concept)
641   Вызывает InVar->CopyTo(this)
```

<a id="sym-817692"></a>

## Generic_Simple_ArSerializer

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 650 · function

```
void Generic_Simple_ArSerializer(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 650–663

```
652 Если (Info.Var->IsEmpty())
654   Вызывает Info.Var->ResetAs<T_ValueType>()
656 Если (Info.Ar.IsSaving())
657   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "        Save Var %ls: %ls", *Info.Var->GetId().ToString(), *Info.Var->LogValue())
658 Объявляет — T_ValueType& Value = Info.Var->EditAs<T_ValueType>();
659 Операция — Info.Ar << Value
660 Если (Info.Ar.IsLoading())
661   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "        Loaded Var %ls: %ls", *Info.Var->GetId().ToString(), *Info.Var->LogValue())
```

<a id="sym-817693"></a>

## VarArchiveSerializer_FTG_Texture

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 665 · function

```
void VarArchiveSerializer_FTG_Texture(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 665–698

```
667 Вызывает Info.Ar.UsingCustomVersion(FTG_CustomVersion::GUID)
668 Если (Info.Var->IsEmpty())
670   Вызывает Info.Var->ResetAs<FTG_Texture>()
672 Объявляет — FTG_Texture& Texture = Info.Var->EditAs<FTG_Texture>();
674 Если (Info.Ar.IsSaving())
676   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "        Save Var %ls: %ls", *Info.Var->GetId().ToString(), *Info.Var->LogValue())
678   Объявляет — FSoftObjectPath AssetPath = FSoftObjectPath(Texture.TexturePath);
679   Вызывает AssetPath.SerializePath(Info.Ar)
682 Если (Info.Ar.IsLoading())
684   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "        Loaded Var %ls: %ls", *Info.Var->GetId().ToString(), *Info.Var->LogValue())
685   Объявляет — int32 Version = Info.Ar.CustomVer(FTG_CustomVersion::GUID);
686   Если (Version < FTG_CustomVersion::TGTextureAddedTexturePath)
688     Записывает в Texture.TexturePath значение FString()
690   Иначе
693     Объявляет — FSoftObjectPath AssetPath;
694     Вызывает AssetPath.SerializePath(Info.Ar)
695     Записывает в Texture.TexturePath значение AssetPath.GetAssetPathString()
```

<a id="sym-817694"></a>

## VarArchiveSerializer_FTG_VariantArray

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 700 · function

```
void VarArchiveSerializer_FTG_VariantArray(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 700–703

```
701 Пустое тело функции.
```

<a id="sym-817695"></a>

## VarArchiveSerializer_FVector4f

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 705 · function

```
void VarArchiveSerializer_FVector4f(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 705–708

```
707 Вызывает Generic_Simple_ArSerializer<FVector4f>(Info)
```

<a id="sym-817696"></a>

## VarArchiveSerializer_FVector2f

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 709 · function

```
void VarArchiveSerializer_FVector2f(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 709–712

```
711 Вызывает Generic_Simple_ArSerializer<FVector2f>(Info)
```

<a id="sym-817697"></a>

## VarArchiveSerializer_FLinearColor

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 713 · function

```
void VarArchiveSerializer_FLinearColor(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 713–716

```
715 Вызывает Generic_Simple_ArSerializer<FLinearColor>(Info)
```

<a id="sym-817698"></a>

## VarArchiveSerializer_int32

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 718 · function

```
void VarArchiveSerializer_int32(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 718–721

```
720 Вызывает Generic_Simple_ArSerializer<int32>(Info)
```

<a id="sym-817699"></a>

## VarArchiveSerializer_uint32

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 723 · function

```
void VarArchiveSerializer_uint32(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 723–726

```
725 Вызывает Generic_Simple_ArSerializer<int32>(Info)
```

<a id="sym-817700"></a>

## VarArchiveSerializer_float

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 728 · function

```
void VarArchiveSerializer_float(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 728–731

```
730 Вызывает Generic_Simple_ArSerializer<float>(Info)
```

<a id="sym-817701"></a>

## VarArchiveSerializer_bool

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 732 · function

```
void VarArchiveSerializer_bool(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 732–735

```
734 Вызывает Generic_Simple_ArSerializer<bool>(Info)
```

<a id="sym-817702"></a>

## VarArchiveSerializer_UTexture

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 736 · function

```
void VarArchiveSerializer_UTexture(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 736–775

```
739 Если (Info.Var->IsEmpty())
741   Вызывает Info.Var->ResetAs<TObjectPtr<UTexture>>()
743 Объявляет — TObjectPtr<UTexture>& Texture = Info.Var->EditAs<TObjectPtr<UTexture>>();
745 Если (Info.Ar.IsSaving())
747   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "        Save Var %ls: %ls", *Info.Var->GetId().ToString(), *Info.Var->LogValue())
749   Объявляет — FSoftObjectPath AssetPath = Texture != nullptr ? FSoftObjectPath(Texture.Get()) : FSoftObjectPath();
750   Вызывает AssetPath.SerializePath(Info.Ar)
756 Если (Info.Ar.IsLoading())
758   Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "        Loaded Var %ls: %ls", *Info.Var->GetId().ToString(), *Info.Var->LogValue())
760   Объявляет — FSoftObjectPath AssetPath;
761   Вызывает AssetPath.SerializePath(Info.Ar)
764   Если (!AssetPath.IsNull())
767     Записывает в Texture значение Cast<UTexture>(AssetPath.TryLoad())
769   Иначе
771     Записывает в Texture значение nullptr
```

<a id="sym-817703"></a>

## VarArchiveSerializer_FTG_OutputSettings

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 776 · function

```
void VarArchiveSerializer_FTG_OutputSettings(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 776–779

```
778 Вызывает Generic_Simple_ArSerializer<FTG_OutputSettings>(Info)
```

<a id="sym-817704"></a>

## VarArchiveSerializer_FTG_TextureDescriptor

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 781 · function

```
void VarArchiveSerializer_FTG_TextureDescriptor(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 781–784

```
783 Вызывает Generic_Simple_ArSerializer<FTG_TextureDescriptor>(Info)
```

<a id="sym-817705"></a>

## VarArchiveSerializer_FTG_Material

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 785 · function

```
void VarArchiveSerializer_FTG_Material(FTG_Var::VarArchiveSerialInfo & Info)
```

AST · строки 785–788

```
787 Вызывает Generic_Simple_ArSerializer<FTG_Material>(Info)
```

<a id="sym-817706"></a>

## FTG_Var::Serialize

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Var.cpp, строка 810 · function

```
void FTG_Var::Serialize(FArchive & Ar,FTG_Id InPinId,const FTG_Argument & InArgument)
```

AST · строки 810–836

```
813 Если (InArgument.IsPrivate())
814   Завершает вызов без значения
817 Если (!PinId.IsValid())
818   Записывает в PinId значение InPinId
819 Вызывает assert(PinId == InPinId)
821 Если (InArgument.IsPersistentSelfVar())
823   Объявляет — auto SerializerIt = FTG_Var::DefaultArchiveSerializers.Find(InArgument.GetCPPTypeName());
824   Если (SerializerIt)
826     Объявляет — VarArchiveSerialInfo Info{ .Var = this, .Ar = Ar };
829     Вызывает (*SerializerIt)(Info)
831   Иначе
833     Вызывает UE_LOGF(LogTextureGraph, Warning, "serialize Var %ls: NOT FOUND for %ls", *LogHead(), *InArgument.GetCPPTypeName().ToString())
```

<a id="sym-817707"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 11 · function

```
FTG_Variant::FTG_Variant()
```

AST · строки 11–14

```
13 Записывает в EditScalar() значение 0.0f
```

<a id="sym-817708"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 16 · function

```
FTG_Variant::FTG_Variant(const FTG_Variant & RHS)
```

AST · строки 16–19

```
16 Инициализирует — : Data(RHS.Data)
18 Пустое тело функции.
```

<a id="sym-817709"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 21 · function

```
FTG_Variant::FTG_Variant(float RHS)
```

AST · строки 21–24

```
23 Записывает в EditScalar() значение RHS
```

<a id="sym-817710"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 26 · function

```
FTG_Variant::FTG_Variant(FVector4f RHS)
```

AST · строки 26–29

```
28 Записывает в EditVector() значение RHS
```

<a id="sym-817711"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 31 · function

```
FTG_Variant::FTG_Variant(FLinearColor RHS)
```

AST · строки 31–34

```
33 Записывает в EditColor() значение RHS
```

<a id="sym-817712"></a>

## FTG_Variant::FTG_Variant

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 36 · function

```
FTG_Variant::FTG_Variant(FTG_Texture RHS)
```

AST · строки 36–39

```
38 Записывает в EditTexture() значение RHS
```

<a id="sym-817713"></a>

## FTG_Variant::Serialize

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 41 · function

```
bool FTG_Variant::Serialize(FArchive & Ar)
```

AST · строки 41–46

```
43 Операция — Ar << *this
44 Вызывает UE_LOGF(LogTextureGraph, VeryVerbose, "FTG_Variant::Serialize")
45 Возвращает true
```

<a id="sym-817714"></a>

## FTG_Variant::ResetTypeAs

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 49 · function

```
bool FTG_Variant::ResetTypeAs(EType InType)
```

AST · строки 49–71

```
51 Если (InType != GetType())
53   Выбор ветви — switch (InType)
55     Ветка EType::Scalar
56       Вызывает Data.Set<float>(0)
57       Выходит из ближайшего цикла или switch — break;
58     Ветка EType::Color
59       Вызывает Data.Set<FLinearColor>(FLinearColor())
60       Выходит из ближайшего цикла или switch — break;
61     Ветка EType::Vector
62       Вызывает Data.Set<FVector4f>(FVector4f{})
63       Выходит из ближайшего цикла или switch — break;
64     Ветка EType::Texture
65       Вызывает Data.Set<FTG_Texture>(FTG_Texture())
66       Выходит из ближайшего цикла или switch — break;
68   Возвращает true
70 Возвращает false
```

<a id="sym-817715"></a>

## FTG_Variant::GetScalar

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 73 · function

```
const float & FTG_Variant::GetScalar() const
```

Границы Ctags · строки 73–77

```
75 Вызывает check(IsScalar())
76 Возвращает Data.Get<float>()
```

<a id="sym-817716"></a>

## FTG_Variant::EditScalar

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 79 · function

```
float & FTG_Variant::EditScalar()
```

Границы Ctags · строки 79–83

```
81 Вызывает ResetTypeAs(EType::Scalar)
82 Возвращает Data.Get<float>()
```

<a id="sym-817717"></a>

## FTG_Variant::GetColor

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 85 · function

```
const FLinearColor & FTG_Variant::GetColor() const
```

Границы Ctags · строки 85–89

```
87 Вызывает check(IsColor())
88 Возвращает Data.Get<FLinearColor>()
```

<a id="sym-817718"></a>

## FTG_Variant::GetColor

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 91 · function

```
FLinearColor FTG_Variant::GetColor(FLinearColor Default)
```

AST · строки 91–108

```
93 Если (IsColor())
94   Возвращает Data.Get<FLinearColor>()
95 Иначе
95   Если (IsVector())
97     Объявляет — FVector4f Vec = Data.Get<FVector4f>();
98     Возвращает FLinearColor((float)Vec.X, (float)Vec.Y, (float)Vec.Z, (float)Vec.W)
100   Иначе
100     Если (IsScalar())
102       Объявляет — float Value = Data.Get<float>();
103       Возвращает FLinearColor(Value, Value, Value, Value)
107 Возвращает Default
```

<a id="sym-817719"></a>

## FTG_Variant::GetVector

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 110 · function

```
FVector4f FTG_Variant::GetVector(FVector4f Default)
```

AST · строки 110–128

```
112 Если (IsVector())
113   Возвращает Data.Get<FVector4f>()
114 Иначе
114   Если (IsColor())
116     Объявляет — FLinearColor Color = Data.Get<FLinearColor>();
117     Объявляет — FVector4f Vec = FVector4f{ Color.R, Color.G, Color.B, Color.A };
118     Возвращает Vec
120   Иначе
120     Если (IsScalar())
122       Объявляет — float Value = Data.Get<float>();
123       Возвращает FVector4f{ Value, Value, Value, Value }
127 Возвращает Default
```

<a id="sym-817720"></a>

## FTG_Variant::GetTexture

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 130 · function

```
FTG_Texture FTG_Variant::GetTexture(FTG_EvaluationContext * InContext,FTG_Texture Default,const BufferDescriptor * DesiredDesc)
```

AST · строки 130–198

```
133 Если (IsTexture())
136   Объявляет — FTG_Texture Texture = Data.Get<FTG_Texture>();
137   Если (!Texture)
138     Возвращает Default
139   Возвращает Texture
142 Объявляет — FLinearColor Color = FLinearColor::Black;
143 Объявляет — FString Name;
144 Объявляет — BufferFormat TexelFormat = BufferFormat::Byte;
146 Если (IsColor())
148   Записывает в Name значение FTG_Evaluation::GColorToTextureAutoConv_Name
149   Записывает в Color значение Data.Get<FLinearColor>()
150   Записывает в TexelFormat значение BufferFormat::Byte
152 Иначе
152   Если (IsVector())
154     Записывает в Name значение FTG_Evaluation::GColorToTextureAutoConv_Name
155     Объявляет — FVector4f Vec = Data.Get<FVector4f>();
156     Записывает в Color значение FLinearColor((float)Vec.X, (float)Vec.Y, (float)Vec.Z, (float)Vec.W)
157     Записывает в TexelFormat значение BufferFormat::Half
159   Иначе
159     Если (IsScalar())
161       Записывает в Name значение FTG_Evaluation::GFloatToTextureAutoConv_Name
162       Объявляет — float Value = Data.Get<float>();
163       Записывает в Color значение FLinearColor(Value, Value, Value, Value)
164       Записывает в TexelFormat значение BufferFormat::Half
166     Иначе
169       Вызывает check(false)
174 Если (!DesiredDesc || (DesiredDesc->Width <= 1 && DesiredDesc->Height <= 1))
176   Если (ColorUtil::IsColorBlack(Color))
177     Возвращает FTG_Texture::GetBlack()
178   Иначе
178     Если (ColorUtil::IsColorWhite(Color))
179       Возвращает FTG_Texture::GetWhite()
180     Иначе
180       Если (ColorUtil::IsColorGray(Color))
181         Возвращает FTG_Texture::GetGray()
182       Иначе
182         Если (ColorUtil::IsColorRed(Color))
183           Возвращает FTG_Texture::GetRed()
184         Иначе
184           Если (ColorUtil::IsColorGreen(Color))
185             Возвращает FTG_Texture::GetGreen()
186           Иначе
186             Если (ColorUtil::IsColorBlue(Color))
187               Возвращает FTG_Texture::GetBlue()
188             Иначе
188               Если (ColorUtil::IsColorYellow(Color))
189                 Возвращает FTG_Texture::GetYellow()
190               Иначе
190                 Если (ColorUtil::IsColorMagenta(Color))
191                   Возвращает FTG_Texture::GetMagenta()
194 Объявляет — BufferDescriptor Desc = !DesiredDesc ? T_FlatColorTexture::GetFlatColorDesc(Name, TexelFormat) : *DesiredDesc;
195 Объявляет — TiledBlobPtr Output = T_FlatColorTexture::Create(InContext->Cycle, Desc, Color, InContext->TargetId);
197 Возвращает Output
```

<a id="sym-817721"></a>

## FTG_Variant::EditColor

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 200 · function

```
FLinearColor & FTG_Variant::EditColor()
```

Границы Ctags · строки 200–204

```
202 Вызывает ResetTypeAs(EType::Color)
203 Возвращает Data.Get<FLinearColor>()
```

<a id="sym-817722"></a>

## FTG_Variant::GetVector

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 206 · function

```
const FVector4f & FTG_Variant::GetVector() const
```

Границы Ctags · строки 206–210

```
208 Вызывает check(IsVector())
209 Возвращает Data.Get<FVector4f>()
```

<a id="sym-817723"></a>

## FTG_Variant::EditVector

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 211 · function

```
FVector4f & FTG_Variant::EditVector()
```

Границы Ctags · строки 211–215

```
213 Вызывает ResetTypeAs(EType::Vector)
214 Возвращает Data.Get<FVector4f>()
```

<a id="sym-817724"></a>

## FTG_Variant::GetTexture

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 217 · function

```
const FTG_Texture & FTG_Variant::GetTexture() const
```

Границы Ctags · строки 217–221

```
219 Вызывает check(IsTexture())
220 Возвращает Data.Get<FTG_Texture>()
```

<a id="sym-817725"></a>

## FTG_Variant::GetTexture

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 223 · function

```
FTG_Texture & FTG_Variant::GetTexture()
```

Границы Ctags · строки 223–227

```
225 Вызывает check(IsTexture())
226 Возвращает Data.Get<FTG_Texture>()
```

<a id="sym-817726"></a>

## FTG_Variant::EditTexture

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 229 · function

```
FTG_Texture & FTG_Variant::EditTexture()
```

Границы Ctags · строки 229–233

```
231 Вызывает ResetTypeAs(EType::Texture)
232 Возвращает Data.Get<FTG_Texture>()
```

<a id="sym-817727"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 235 · function

```
FTG_Variant & FTG_Variant::operator =(const FTG_Variant & RHS)
```

Границы Ctags · строки 235–239

```
237 Записывает в Data значение RHS.Data
238 Возвращает *this
```

<a id="sym-817728"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 241 · function

```
FTG_Variant & FTG_Variant::operator =(const float RHS)
```

Границы Ctags · строки 241–245

```
243 Записывает в EditScalar() значение RHS
244 Возвращает *this
```

<a id="sym-817729"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 247 · function

```
FTG_Variant & FTG_Variant::operator =(const FVector4f RHS)
```

Границы Ctags · строки 247–251

```
249 Записывает в EditVector() значение RHS
250 Возвращает *this
```

<a id="sym-817730"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 253 · function

```
FTG_Variant & FTG_Variant::operator =(const FLinearColor RHS)
```

Границы Ctags · строки 253–257

```
255 Записывает в EditColor() значение RHS
256 Возвращает *this
```

<a id="sym-817731"></a>

## FTG_Variant::operator =

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 259 · function

```
FTG_Variant & FTG_Variant::operator =(const FTG_Texture RHS)
```

Границы Ctags · строки 259–263

```
261 Записывает в EditTexture() значение RHS
262 Возвращает *this
```

<a id="sym-817732"></a>

## FTG_Variant::operator ==

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 265 · function

```
bool FTG_Variant::operator ==(const FTG_Variant & RHS) const
```

AST · строки 265–283

```
267 Если (GetType() == RHS.GetType())
269   Выбор ветви — switch(GetType())
271     Ветка default
272     Ветка EType::Scalar
273       Возвращает Data.Get<float>() == RHS.Data.Get<float>()
274     Ветка EType::Color
275       Возвращает Data.Get<FLinearColor>() == RHS.Data.Get<FLinearColor>()
276     Ветка EType::Vector
277       Возвращает Data.Get<FVector4f>() == RHS.Data.Get<FVector4f>()
278     Ветка EType::Texture
279       Возвращает Data.Get<FTG_Texture>() == RHS.Data.Get<FTG_Texture>()
282 Возвращает false
```

<a id="sym-817733"></a>

## FTG_Variant::operator bool

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 285 · function

```
FTG_Variant::operator bool() const
```

Границы Ctags · строки 285–292

```
287 Если (IsScalar())
288   Возвращает !!GetScalar()
289 Иначе
289   Если (IsTexture())
290     Возвращает (bool)GetTexture()
291 Возвращает true
```

<a id="sym-817734"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 294 · function

```
FString TG_Var_LogValue(FTG_Variant & Value)
```

AST · строки 294–311

```
296 Объявляет — auto Type = Value.GetType();
297 Объявляет — FString TypeName = FTG_Variant::GetNameFromType(Type).ToString();
298 Выбор ветви — switch (Type)
300   Ветка FTG_Variant::EType::Scalar
301     Возвращает FString::Printf(TEXT("%s %f"), *TypeName, Value.GetScalar())
302   Ветка FTG_Variant::EType::Color
303     Возвращает FString::Printf(TEXT("%s %s"), *TypeName, *Value.Data.Get<FLinearColor>().ToString())
304   Ветка FTG_Variant::EType::Vector
305     Возвращает FString::Printf(TEXT("%s %s"), *TypeName, *Value.Data.Get<FVector4f>().ToString())
306   Ветка FTG_Variant::EType::Texture
307     Возвращает FString::Printf(TEXT("%s"), *TypeName)
308   Ветка default
309     Возвращает FString::Printf(TEXT("%s"), *TypeName)
```

<a id="sym-817735"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 315 · function

```
void TG_Var_SetValueFromString(FTG_Variant & Value,const FString & StrVal)
```

AST · строки 315–318

```
316 Пустое тело функции.
```

<a id="sym-817736"></a>

## FTG_VariantArray::SetNum

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 321 · function

```
void FTG_VariantArray::SetNum(int Count)
```

AST · строки 321–331

```
323 Объявляет — int CurrentCount = Array.Num();
324 Вызывает Array.SetNum(Count)
327 Цикл — for (int Index = CurrentCount; Index < Count; Index++)
329   Записывает в Array[Index] значение FTG_Texture::GetBlack()
```

<a id="sym-817737"></a>

## FTG_VariantArray::Set

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 333 · function

```
void FTG_VariantArray::Set(int Index,const FTG_Variant & Var)
```

AST · строки 333–337

```
335 Вызывает check(Index >= 0 && Index < Array.Num())
336 Записывает в Array[Index] значение Var
```

<a id="sym-817738"></a>

## FTG_VariantArray::Set

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 339 · function

```
void FTG_VariantArray::Set(int Index,const FTG_Texture & Tex)
```

AST · строки 339–343

```
341 Вызывает check(Index >= 0 && Index < Array.Num())
342 Записывает в Array[Index].EditTexture() значение Tex
```

<a id="sym-817739"></a>

## FTG_VariantArray::CopyFrom

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 345 · function

```
void FTG_VariantArray::CopyFrom(const FTG_VariantArray & RHS)
```

AST · строки 345–348

```
347 Записывает в Array значение RHS.GetArray()
```

<a id="sym-817740"></a>

## FTG_VariantArray::SetViewIndex

Plugins/TextureGraph/Source/TextureGraph/Private/TG_Variant.cpp, строка 350 · function

```
void FTG_VariantArray::SetViewIndex(int Index)
```

AST · строки 350–354

```
352 Вызывает check(Index >= 0 && Index < Array.Num())
353 Записывает в ViewIndex значение Index
```

<a id="sym-817741"></a>

## UTextureGraphInstance::Construct

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 29 · function

```
void UTextureGraphInstance::Construct(FString InName)
```

AST · строки 29–41

```
31 Вызывает Super::Construct(InName)
32 Записывает в RuntimeGraph значение NewObject<UTG_Graph>(GetTransientPackage(), NAME_None,RF_Transactional)
33 Вызывает RuntimeGraph->Construct(InName)
35 Объявляет — const UTG_Node* OutputNode = RuntimeGraph->CreateExpressionNode(UTG_Expression_Output::StaticClass());
37 Объявляет — UTG_Expression_Output* OutputExpression = Cast<UTG_Expression_Output>(OutputNode->GetExpression());
38 Вызывает OutputExpression->InitializeOutputSettings()
40 Вызывает Settings->GetViewportSettings().InitDefaultSettings(OutputNode->GetNodeName())
```

<a id="sym-817742"></a>

## UTextureGraphInstance::CopyParamsToRuntimeGraph

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 43 · function

```
void UTextureGraphInstance::CopyParamsToRuntimeGraph()
```

AST · строки 43–55

```
45 Вызывает RuntimeGraph->SetInputParamsFromVarMap(InputParams)
47 Если (!OutputSettingsMap.IsEmpty())
49   Вызывает RuntimeGraph->SetOutputSettings(OutputSettingsMap)
51 Иначе
53   Вызывает UpdateOutputSettingsFromGraph()
```

<a id="sym-817743"></a>

## UTextureGraphInstance::SetParent

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 57 · function

```
void UTextureGraphInstance::SetParent(const TObjectPtr<UTextureGraphBase> & Parent)
```

AST · строки 57–84

```
59 Записывает в this->ParentTextureGraph значение Parent
60 Если (Parent == nullptr)
62   Вызывает Construct("")
63   Вызывает InputParams.Empty()
65 Иначе
67   Записывает в RuntimeGraph значение DuplicateObject(Parent->Graph(), GetTransientPackage())
68   Записывает в Settings значение DuplicateObject(Parent->GetSettings(), this)
71   Если (Parent.IsA<UTextureGraphInstance>())
73     Записывает в InputParams значение Cast<UTextureGraphInstance>(Parent)->InputParams
74     Записывает в OutputSettingsMap значение Cast<UTextureGraphInstance>(Parent)->OutputSettingsMap
76   Иначе
78     Записывает в InputParams значение Graph()->GetInputParamsVarMap()
81     Вызывает UpdateOutputSettingsFromGraph()
```

<a id="sym-817744"></a>

## UTextureGraphInstance::PreSave

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 86 · function

```
void UTextureGraphInstance::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 86–93

```
88 Вызывает Super::PreSave(SaveContext)
91 Записывает в InputParams значение Graph()->GetInputParamsVarMap()
92 Вызывает UpdateOutputSettingsFromGraph()
```

<a id="sym-817745"></a>

## UTextureGraphInstance::CheckOutputSettingsMatch

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 95 · function

```
bool UTextureGraphInstance::CheckOutputSettingsMatch(const TObjectPtr<UTextureGraphBase> & Parent) const
```

AST · строки 95–111

```
97 Если (OutputSettingsMap.IsEmpty())
98   Возвращает false
100 Объявляет — FTG_Ids OutputIds = Parent->Graph()->GetOutputParamIds();
102 Если (OutputIds.Num() != OutputSettingsMap.Num())
103   Возвращает false
105 Объявляет — bool returnValue = true;
106 Перебор — for(FTG_Id OutputId : OutputIds)
108   Обновляет returnValue операцией &= с OutputSettingsMap.Contains(OutputId)
110 Возвращает returnValue
```

<a id="sym-817746"></a>

## UTextureGraphInstance::UpdateOutputSettingsFromGraph

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 112 · function

```
void UTextureGraphInstance::UpdateOutputSettingsFromGraph()
```

AST · строки 112–117

```
114 Вызывает OutputSettingsMap.Reset()
115 Вызывает Graph()->CollectOutputSettings(OutputSettingsMap)
```

<a id="sym-817747"></a>

## UTextureGraphInstance::Graph

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 119 · function

```
UTG_Graph * UTextureGraphInstance::Graph()
```

AST · строки 119–126

```
121 Если (!RuntimeGraph && ParentTextureGraph)
123   Записывает в RuntimeGraph значение DuplicateObject(ParentTextureGraph->Graph(), GetTransientPackage())
125 Возвращает RuntimeGraph.Get()
```

<a id="sym-817748"></a>

## UTextureGraphInstance::Initialize

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 128 · function

```
void UTextureGraphInstance::Initialize()
```

AST · строки 128–135

```
130 Если (ParentTextureGraph)
132   Записывает в RuntimeGraph значение DuplicateObject(ParentTextureGraph->Graph(), GetTransientPackage())
133   Вызывает CopyParamsToRuntimeGraph()
```

<a id="sym-817749"></a>

## UTextureGraph::CheckRecursiveDependency

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 141 · function

```
bool UTextureGraph::CheckRecursiveDependency(const UTextureGraph * InTextureGraph) const
```

AST · строки 141–155

```
143 Объявляет — TArray<UTextureGraph*> DependentGraphs;
144 Вызывает GatherAllDependentGraphs(DependentGraphs)
147 Возвращает DependentGraphs.ContainsByPredicate([&InTextureGraph](const UTextureGraph* CurrentTextureGraph) { const UPackage* Package = CurrentTextureGraph->GetPackage(); const UPackage* SecondPackage = InTextureGraph->GetPackage(); const bool bIsTransientPackage = Package->HasAnyFlags(RF_Transient) || Package == GetTransientPackage(); return CurrentTextureGraph->GetOutermostObject() == InTextureGraph->GetOutermostObject() || (Package == SecondPackage && !bIsTransientPackage); })
```

<a id="sym-817750"></a>

## UTextureGraph::CheckRecursiveDependency::__anon96775d380102

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 148 · function

```
UTextureGraph::CheckRecursiveDependency::__anon96775d380102(const UTextureGraph* CurrentTextureGraph)
```

Лямбда AST · строки 148–154

```
147 Захват лямбды — [&InTextureGraph]
149 Объявляет — const UPackage* Package = CurrentTextureGraph->GetPackage();
150 Объявляет — const UPackage* SecondPackage = InTextureGraph->GetPackage();
151 Объявляет — const bool bIsTransientPackage = Package->HasAnyFlags(RF_Transient) || Package == GetTransientPackage();
152 Возвращает CurrentTextureGraph->GetOutermostObject() == InTextureGraph->GetOutermostObject() || (Package == SecondPackage && !bIsTransientPackage)
```

<a id="sym-817751"></a>

## UTextureGraph::Construct

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 157 · function

```
void UTextureGraph::Construct(FString InName)
```

AST · строки 157–169

```
159 Вызывает Super::Construct(InName)
160 Записывает в TextureGraph значение NewObject<UTG_Graph>(this, NAME_None,RF_Transactional)
161 Вызывает TextureGraph->Construct(InName)
163 Объявляет — const UTG_Node* OutputNode = TextureGraph->CreateExpressionNode(UTG_Expression_Output::StaticClass());
165 Объявляет — UTG_Expression_Output* OutputExpression = Cast<UTG_Expression_Output>(OutputNode->GetExpression());
166 Вызывает OutputExpression->InitializeOutputSettings()
168 Вызывает Settings->GetViewportSettings().InitDefaultSettings(OutputNode->GetNodeName())
```

<a id="sym-817752"></a>

## UTextureGraph::HasCyclicDependency

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 171 · function

```
bool UTextureGraph::HasCyclicDependency() const
```

Возвращает результат CheckRecursiveDependency с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает CheckRecursiveDependency(this)
```

<a id="sym-817753"></a>

## UTextureGraph::GatherAllDependentGraphs

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 176 · function

```
void UTextureGraph::GatherAllDependentGraphs(TArray<UTextureGraph * > & DependentGraphs) const
```

AST · строки 176–199

```
178 Вызывает Graph()->ForEachNodes( [&](const UTG_Node* Node, uint32 Index) { if (Node) { if (UTG_Expression_TextureGraph* TextureGraphExpr = Cast<UTG_Expression_TextureGraph>(Node->GetExpression())) { const auto OriginalAssetForGraphInExpression = TextureGraphExpr->TextureGraph; if (OriginalAssetForGraphInExpression != nullptr) { // save it in the list if(!DependentGraphs.Contains(OriginalAssetForGraphInExpression)) DependentGraphs.Add(OriginalAssetForGraphInExpression); // recursively gather graphs for all GraphExpressions encountered OriginalAssetForGraphInExpression->GatherAllDependentGraphs(DependentGraphs); } } } })
```

<a id="sym-817754"></a>

## UTextureGraph::GatherAllDependentGraphs::__anon96775d380202

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 180 · function

```
UTextureGraph::GatherAllDependentGraphs::__anon96775d380202(const UTG_Node* Node, uint32 Index)
```

Лямбда AST · строки 180–198

```
179 Захват лямбды — [&]
181 Если (Node)
183   Если (UTG_Expression_TextureGraph* TextureGraphExpr = Cast<UTG_Expression_TextureGraph>(Node->GetExpression()))
185     Объявляет — const auto OriginalAssetForGraphInExpression = TextureGraphExpr->TextureGraph;
187     Если (OriginalAssetForGraphInExpression != nullptr)
190       Если (!DependentGraphs.Contains(OriginalAssetForGraphInExpression))
191         Вызывает DependentGraphs.Add(OriginalAssetForGraphInExpression)
194       Вызывает OriginalAssetForGraphInExpression->GatherAllDependentGraphs(DependentGraphs)
```

<a id="sym-817755"></a>

## UTextureGraph::IsDependentOn

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 200 · function

```
bool UTextureGraph::IsDependentOn(const UTextureGraph * InTextureGraph) const
```

AST · строки 200–218

```
205 Если (this->GetOutermostObject() == InTextureGraph->GetOutermostObject())
207   Возвращает true
211 Если (CheckRecursiveDependency(InTextureGraph))
213   Возвращает true
217 Возвращает false
```

<a id="sym-817756"></a>

## UTextureGraphBase::Construct

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 224 · function

```
void UTextureGraphBase::Construct(FString InName)
```

AST · строки 224–231

```
227 Вызывает TextureGraphEngine::SetRunEngine()
229 Записывает в Settings значение NewObject<UMixSettings>(this)
230 Записывает в bInvalidateTextures значение false
```

<a id="sym-817757"></a>

## UTextureGraphBase::Serialize

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 234 · function

```
void UTextureGraphBase::Serialize(FArchive & Ar)
```

AST · строки 234–245

```
236 Вызывает Super::Serialize(Ar)
237 Вызывает Ar.UsingCustomVersion(FTG_CustomVersion::GUID)
239 Объявляет — int32 Version = Ar.CustomVer(FTG_CustomVersion::GUID);
241 Вызывает UE_LOGF(LogTextureGraph, Verbose, "%ls TextureGraph: %ls >>>> %ls", (Ar.IsSaving() ? TEXT("Saved") : TEXT("Loaded")), *GetName(), *FString::FromInt(Version))
```

<a id="sym-817758"></a>

## UTextureGraphBase::PostLoad

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 247 · function

```
void UTextureGraphBase::PostLoad()
```

AST · строки 247–274

```
250 Вызывает TextureGraphEngine::SetRunEngine()
252 Вызывает Super::PostLoad()
253 Записывает в bInvalidateTextures значение false
256 Если (!Settings)
258   Записывает в Settings значение NewObject<UMixSettings>(this)
262 Если (!Settings->GetViewportSettings().Material)
264   Объявляет — FTG_Ids OutputIds = Graph()->GetOutputParamIds();
265   Если (!OutputIds.IsEmpty())
267     Вызывает Settings->GetViewportSettings().InitDefaultSettings(Graph()->GetNode(OutputIds[0])->GetNodeName())
269   Иначе
271     Вызывает Settings->GetViewportSettings().InitDefaultSettings("Output")
```

<a id="sym-817759"></a>

## UTextureGraphBase::PreSave

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 276 · function

```
void UTextureGraphBase::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 276–280

```
278 Вызывает Super::PreSave(SaveContext)
279 Вызывает UE_LOGF(LogTextureGraph, Verbose, "PreSave Script: %ls", *GetName())
```

<a id="sym-817760"></a>

## UTextureGraphBase::Update

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 282 · function

```
void UTextureGraphBase::Update(MixUpdateCyclePtr InCycle)
```

AST · строки 282–314

```
285 Объявляет — SceneTargetUpdatePtr Target = std::make_shared<MixTargetUpdate>(InCycle->GetMix(), 0);
286 Вызывает InCycle->AddTarget(Target)
288 Вызывает T_InvalidateTiles::Create(InCycle, 0)
291 Объявляет — FTG_EvaluationContext EvaluationContext;
292 Записывает в EvaluationContext.Cycle значение InCycle
294 Вызывает EvaluationContext.Cycle->PushMix(this)
295 Если (Graph()->Validate(InCycle))
296   Вызывает Graph()->Evaluate(&EvaluationContext)
310 Вызывает EvaluationContext.Cycle->PopMix()
313 Вызывает T_UpdateTargets::Create(InCycle, 0, true)
```

<a id="sym-817761"></a>

## UTextureGraphBase::PostMeshLoad

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 316 · function

```
void UTextureGraphBase::PostMeshLoad()
```

AST · строки 316–320

```
318 Объявляет — FModelInvalidateInfo InvalidateInfo;
319 Вызывает Invalidate(InvalidateInfo)
```

<a id="sym-817762"></a>

## UTextureGraphBase::FlushInvalidations

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 322 · function

```
void UTextureGraphBase::FlushInvalidations()
```

AST · строки 322–325

```
324 Вызывает TextureGraphEngine::GetMixManager()->FlushMix(this)
```

<a id="sym-817763"></a>

## UTextureGraphBase::TriggerUpdate

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 327 · function

```
void UTextureGraphBase::TriggerUpdate(bool Tweaking)
```

AST · строки 327–336

```
329 Объявляет — FModelInvalidateInfo InvalidateInfo;
331 Вызывает InvalidateInfo.Details.All()
332 Записывает в InvalidateInfo.Details.bTweaking значение Tweaking
333 Записывает в InvalidateInfo.Details.Mix значение this
335 Вызывает TextureGraphEngine::GetMixManager()->InvalidateMix(this, InvalidateInfo.Details)
```

<a id="sym-817764"></a>

## UTextureGraphBase::InvalidateAll

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 338 · function

```
void UTextureGraphBase::InvalidateAll()
```

AST · строки 338–346

```
340 Объявляет — FInvalidationDetails Details = FInvalidationDetails().All();
341 Записывает в Details.Mix значение this
343 Записывает в InvalidationFrameId значение TextureGraphEngine::GetFrameId()
345 Вызывает TextureGraphEngine::GetMixManager()->InvalidateMix(this, Details)
```

<a id="sym-817765"></a>

## UTextureGraphBase::UpdateGlobalTGSettings

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 348 · function

```
void UTextureGraphBase::UpdateGlobalTGSettings()
```

AST · строки 348–358

```
350 Вызывает check(GetSettings())
351 Вызывает GetSettings()->SetWidth(GetMaxWidth())
352 Вызывает GetSettings()->SetHeight(GetMaxHeight())
354 Объявляет — int32 Channels = GetMaxBufferChannels();
355 Объявляет — BufferFormat Format = GetMaxBufferFormat();
356 Объявляет — const ETG_TextureFormat TextureFormat = TextureHelper::GetTGTextureFormatFromChannelsAndFormat(Channels, Format);
357 Вызывает GetSettings()->SetTextureFormat(TextureFormat)
```

<a id="sym-817766"></a>

## UTextureGraphBase::GetMaxWidth

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 360 · function

```
EResolution UTextureGraphBase::GetMaxWidth()
```

AST · строки 360–369

```
362 Объявляет — EResolution MaxWidth = EResolution::Auto;
363 Вызывает Graph()->ForEachOutputSettings( [MaxWidth](const FTG_OutputSettings& OutSettings) mutable { EResolution ItemWidth = OutSettings.Width; MaxWidth = static_cast<EResolution>(FMath::Max(static_cast<int32>(MaxWidth), static_cast<int32>(ItemWidth))); })
368 Возвращает MaxWidth
```

<a id="sym-817767"></a>

## UTextureGraphBase::GetMaxWidth::__anon96775d380302

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 364 · function

```
UTextureGraphBase::GetMaxWidth::__anon96775d380302(const FTG_OutputSettings& OutSettings)
```

Лямбда AST · строки 364–367

```
363 Захват лямбды — [MaxWidth]
365 Объявляет — EResolution ItemWidth = OutSettings.Width;
366 Записывает в MaxWidth значение static_cast<EResolution>(FMath::Max(static_cast<int32>(MaxWidth), static_cast<int32>(ItemWidth)))
```

<a id="sym-817768"></a>

## UTextureGraphBase::GetMaxHeight

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 371 · function

```
EResolution UTextureGraphBase::GetMaxHeight()
```

AST · строки 371–380

```
373 Объявляет — EResolution MaxHeight = EResolution::Auto;
374 Вызывает Graph()->ForEachOutputSettings( [MaxHeight](const FTG_OutputSettings& OutSettings) mutable { EResolution ItemHeight = OutSettings.Height; MaxHeight = static_cast<EResolution>(FMath::Max(static_cast<int32>(MaxHeight), static_cast<int32>(ItemHeight))); })
379 Возвращает MaxHeight
```

<a id="sym-817769"></a>

## UTextureGraphBase::GetMaxHeight::__anon96775d380402

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 375 · function

```
UTextureGraphBase::GetMaxHeight::__anon96775d380402(const FTG_OutputSettings& OutSettings)
```

Лямбда AST · строки 375–378

```
374 Захват лямбды — [MaxHeight]
376 Объявляет — EResolution ItemHeight = OutSettings.Height;
377 Записывает в MaxHeight значение static_cast<EResolution>(FMath::Max(static_cast<int32>(MaxHeight), static_cast<int32>(ItemHeight)))
```

<a id="sym-817770"></a>

## UTextureGraphBase::GetMaxBufferChannels

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 382 · function

```
int32 UTextureGraphBase::GetMaxBufferChannels()
```

AST · строки 382–393

```
384 Объявляет — uint32 MaxBufferChannels = 0;
385 Вызывает Graph()->ForEachOutputSettings( [MaxBufferChannels](const FTG_OutputSettings& OutSettings) mutable { uint32 Channels = 0; BufferFormat Format = BufferFormat::Auto; TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat(OutSettings.TextureFormat, Format, Channels); MaxBufferChannels = FMath::Max(MaxBufferChannels, Channels); })
392 Возвращает MaxBufferChannels
```

<a id="sym-817771"></a>

## UTextureGraphBase::GetMaxBufferChannels::__anon96775d380502

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 386 · function

```
UTextureGraphBase::GetMaxBufferChannels::__anon96775d380502(const FTG_OutputSettings& OutSettings)
```

Лямбда AST · строки 386–391

```
385 Захват лямбды — [MaxBufferChannels]
387 Объявляет — uint32 Channels = 0;
388 Объявляет — BufferFormat Format = BufferFormat::Auto;
389 Вызывает TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat(OutSettings.TextureFormat, Format, Channels)
390 Записывает в MaxBufferChannels значение FMath::Max(MaxBufferChannels, Channels)
```

<a id="sym-817772"></a>

## UTextureGraphBase::GetMaxBufferFormat

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 395 · function

```
BufferFormat UTextureGraphBase::GetMaxBufferFormat()
```

AST · строки 395–406

```
397 Объявляет — BufferFormat MaxBufferFormat = BufferFormat::Auto;
398 Вызывает Graph()->ForEachOutputSettings( [MaxBufferFormat](const FTG_OutputSettings& OutSettings) mutable { uint32 Channels = 0; BufferFormat Format = BufferFormat::Auto; TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat(OutSettings.TextureFormat, Format, Channels); MaxBufferFormat = static_cast<BufferFormat>(FMath::Max(static_cast<int32>(MaxBufferFormat), static_cast<int32>(Format))); })
405 Возвращает MaxBufferFormat
```

<a id="sym-817773"></a>

## UTextureGraphBase::GetMaxBufferFormat::__anon96775d380602

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 399 · function

```
UTextureGraphBase::GetMaxBufferFormat::__anon96775d380602(const FTG_OutputSettings& OutSettings)
```

Лямбда AST · строки 399–404

```
398 Захват лямбды — [MaxBufferFormat]
400 Объявляет — uint32 Channels = 0;
401 Объявляет — BufferFormat Format = BufferFormat::Auto;
402 Вызывает TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat(OutSettings.TextureFormat, Format, Channels)
403 Записывает в MaxBufferFormat значение static_cast<BufferFormat>(FMath::Max(static_cast<int32>(MaxBufferFormat), static_cast<int32>(Format)))
```

<a id="sym-817774"></a>

## UTextureGraphBase::Log

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraph.cpp, строка 408 · function

```
void UTextureGraphBase::Log() const
```

AST · строки 408–411

```
410 Вызывает Graph()->Log()
```

<a id="sym-817775"></a>

## FTextureGraphModule::StartupModule

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraphModule.cpp, строка 9 · function

```
void FTextureGraphModule::StartupModule()
```

AST · строки 9–14

```
13 Вызывает FTG_Var::RegisterVarPropertySerializer(TEXT("FTG_LevelsSettings"), FTG_LevelsSettings_VarPropertySerialize)
```

<a id="sym-817776"></a>

## FTextureGraphModule::ShutdownModule

Plugins/TextureGraph/Source/TextureGraph/Private/TextureGraphModule.cpp, строка 16 · function

```
void FTextureGraphModule::ShutdownModule()
```

AST · строки 16–23

```
21 Вызывает FTG_Var::UnregisterVarPropertySerializer(TEXT("FTG_LevelsSettings"))
```

<a id="sym-817777"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncExportTask.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FTSExportTaskDelegate)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FTSExportTaskDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-817778"></a>

## UTG_AsyncExportTask::TG_AsyncExportTask

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncExportTask.h, строка 27 · prototype

```
UE_API UTG_AsyncExportTask * UTG_AsyncExportTask::TG_AsyncExportTask(UTextureGraphBase * TextureGraph,const bool OverwriteTextures,const bool bSave,const bool bExportAll,const bool bDisableCache=false)
```

[Разбор связанной реализации](symbols-0818.md#sym-817017)

<a id="sym-817779"></a>

## UTG_AsyncExportTask::Activate

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncExportTask.h, строка 29 · prototype

```
UE_API void UTG_AsyncExportTask::Activate()
```

[Разбор связанной реализации](symbols-0818.md#sym-817020)

<a id="sym-817780"></a>

## UTG_AsyncExportTask::ActivateBlocking

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncExportTask.h, строка 30 · prototype

```
UE_API const TArray<UTextureRenderTarget2D * > & UTG_AsyncExportTask::ActivateBlocking(JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0818.md#sym-817018)

<a id="sym-817781"></a>

## UTG_AsyncExportTask::FinishDestroy

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncExportTask.h, строка 32 · prototype

```
UE_API void UTG_AsyncExportTask::FinishDestroy()
```

[Разбор связанной реализации](symbols-0818.md#sym-817022)

<a id="sym-817782"></a>

## UTG_AsyncExportTask::OnExportDone

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncExportTask.h, строка 41 · prototype

```
UE_API void UTG_AsyncExportTask::OnExportDone()
```

[Разбор связанной реализации](symbols-0818.md#sym-817021)

<a id="sym-817783"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTSRenderTaskDelegate,const TArray<UTextureRenderTarget2D * > &,OutputRts)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FTSRenderTaskDelegate,const TArray<UTextureRenderTarget2D * > &,OutputRts). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-817784"></a>

## UTG_AsyncRenderTaskBase::ActivateBlocking

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 27 · prototype

```
UE_API const TArray<UTextureRenderTarget2D * > & UTG_AsyncRenderTaskBase::ActivateBlocking(JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0818.md#sym-817026)

<a id="sym-817785"></a>

## UTG_AsyncRenderTaskBase::FinishDestroy

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 28 · prototype

```
UE_API void UTG_AsyncRenderTaskBase::FinishDestroy()
```

[Разбор связанной реализации](symbols-0818.md#sym-817036)

<a id="sym-817786"></a>

## UTG_AsyncRenderTaskBase::SetReadyToDestroy

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 29 · prototype

```
UE_API void UTG_AsyncRenderTaskBase::SetReadyToDestroy()
```

[Разбор связанной реализации](symbols-0818.md#sym-817035)

<a id="sym-817787"></a>

## UTG_AsyncRenderTaskBase::OnWorldCleanup

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 31 · prototype

```
UE_API void UTG_AsyncRenderTaskBase::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool CleanupResources)
```

[Разбор связанной реализации](symbols-0818.md#sym-817034)

<a id="sym-817788"></a>

## UTG_AsyncRenderTaskBase::FinalizeAllOutputBlobs

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 34 · prototype

```
UE_API AsyncBool UTG_AsyncRenderTaskBase::FinalizeAllOutputBlobs()
```

[Разбор связанной реализации](symbols-0818.md#sym-817029)

<a id="sym-817789"></a>

## UTG_AsyncRenderTaskBase::PrepareActivate

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 35 · prototype

```
UE_API JobBatchPtr UTG_AsyncRenderTaskBase::PrepareActivate(JobBatchPtr Batch,bool bIsAsync)
```

[Разбор связанной реализации](symbols-0818.md#sym-817024)

<a id="sym-817790"></a>

## UTG_AsyncRenderTaskBase::GatherAllOutputBlobs

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 36 · prototype

```
UE_API void UTG_AsyncRenderTaskBase::GatherAllOutputBlobs()
```

[Разбор связанной реализации](symbols-0818.md#sym-817027)

<a id="sym-817791"></a>

## UTG_AsyncRenderTaskBase::GatherAllRenderTargets

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 37 · prototype

```
UE_API void UTG_AsyncRenderTaskBase::GatherAllRenderTargets()
```

[Разбор связанной реализации](symbols-0818.md#sym-817031)

<a id="sym-817792"></a>

## UTG_AsyncRenderTaskBase::GetRenderTextures

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 38 · prototype

```
UE_API AsyncBool UTG_AsyncRenderTaskBase::GetRenderTextures()
```

[Разбор связанной реализации](symbols-0818.md#sym-817032)

<a id="sym-817793"></a>

## UTG_AsyncRenderTask::TG_AsyncRenderTask

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 56 · prototype

```
UE_API UTG_AsyncRenderTask * UTG_AsyncRenderTask::TG_AsyncRenderTask(UTextureGraphBase * InTextureGraph)
```

[Разбор связанной реализации](symbols-0818.md#sym-817038)

<a id="sym-817794"></a>

## UTG_AsyncRenderTask::Activate

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncRenderTask.h, строка 58 · prototype

```
UE_API void UTG_AsyncRenderTask::Activate()
```

[Разбор связанной реализации](symbols-0818.md#sym-817039)

<a id="sym-817795"></a>

## UTG_AsyncTask::Activate

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncTask.h, строка 23 · prototype

```
UE_API void UTG_AsyncTask::Activate()
```

[Разбор связанной реализации](symbols-0818.md#sym-817046)

<a id="sym-817796"></a>

## UTG_AsyncTask::RegisterWithTGAsyncTaskManger

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncTask.h, строка 29 · prototype

```
UE_API void UTG_AsyncTask::RegisterWithTGAsyncTaskManger()
```

[Разбор связанной реализации](symbols-0818.md#sym-817044)

Комментарий исходника

```
Call to register this task with a AsyncTaskManager, it will not be destroyed until SetReadyToDestroy is called
This allows having an action stay alive until SetReadyToDestroy is manually called, allowing it to be used inside loops or if the calling BP goes away
```

<a id="sym-817797"></a>

## UTG_AsyncTask::SetReadyToDestroy

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncTask.h, строка 32 · prototype

```
UE_API void UTG_AsyncTask::SetReadyToDestroy()
```

[Разбор связанной реализации](symbols-0818.md#sym-817045)

Комментарий исходника

```
Call when the action is completely done, this makes the action free to delete, and will unregister it with the game instance and AsyncTaskManager
```

<a id="sym-817798"></a>

## FTG_AsyncTaskManager::FTG_AsyncTaskManager

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncTaskManager.h, строка 16 · function

```
FTG_AsyncTaskManager::FTG_AsyncTaskManager()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-817799"></a>

## FTG_AsyncTaskManager::GetInstance

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncTaskManager.h, строка 19 · function

```
FTG_AsyncTaskManager & FTG_AsyncTaskManager::GetInstance()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FTG_AsyncTaskManager Instance;
22 Возвращает Instance
```

<a id="sym-817800"></a>

## FTG_AsyncTaskManager::RegisterTask

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncTaskManager.h, строка 25 · function

```
void FTG_AsyncTaskManager::RegisterTask(UTG_AsyncTask * Task)
```

AST · строки 25–35

```
27 Если (!Tasks.Contains(Task))
29   Вызывает Tasks.Add(Task)
31 Иначе
33   Вызывает UE_LOGF(LogTextureGraph, Log, "FTG_AsyncTaskManager::RegisterTask: Task Already added RegisterTask function should only be called once for each task")
```

<a id="sym-817801"></a>

## FTG_AsyncTaskManager::UnRegisterTask

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_AsyncTaskManager.h, строка 37 · function

```
void FTG_AsyncTaskManager::UnRegisterTask(UTG_AsyncTask * Task)
```

AST · строки 37–47

```
39 Если (Tasks.Contains(Task))
41   Вызывает Tasks.Remove(Task)
43 Иначе
45   Вызывает UE_LOGF(LogTextureGraph, Log, "FTG_AsyncTaskManager::UnRegisterTask: Task not registerd with FTG_AsyncTaskManager consider calling RegisterTask")
```

<a id="sym-817802"></a>

## UTG_BlueprintFunctionLibrary::SetTextureParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 27 · prototype

```
void UTG_BlueprintFunctionLibrary::SetTextureParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName,UTexture * ParameterValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817051)

Комментарий исходника

```
Sets a Texture parameter value on the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817803"></a>

## UTG_BlueprintFunctionLibrary::GetTextureParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 31 · prototype

```
UTexture * UTG_BlueprintFunctionLibrary::GetTextureParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817052)

Комментарий исходника

```
Gets a texture parameter value from the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817804"></a>

## UTG_BlueprintFunctionLibrary::SetScalarParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 35 · prototype

```
void UTG_BlueprintFunctionLibrary::SetScalarParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName,float ParameterValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817053)

Комментарий исходника

```
Sets a scalar parameter value on the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817805"></a>

## UTG_BlueprintFunctionLibrary::GetScalarParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 39 · prototype

```
float UTG_BlueprintFunctionLibrary::GetScalarParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817054)

Комментарий исходника

```
Gets a scalar parameter value from the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817806"></a>

## UTG_BlueprintFunctionLibrary::SetBoolParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 43 · prototype

```
void UTG_BlueprintFunctionLibrary::SetBoolParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName,bool ParameterValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817059)

Комментарий исходника

```
Sets a boolean parameter value on the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817807"></a>

## UTG_BlueprintFunctionLibrary::GetBoolParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 47 · prototype

```
bool UTG_BlueprintFunctionLibrary::GetBoolParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817060)

Комментарий исходника

```
Gets a string parameter value from the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817808"></a>

## UTG_BlueprintFunctionLibrary::SetStringParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 51 · prototype

```
void UTG_BlueprintFunctionLibrary::SetStringParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName,FString ParameterValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817061)

Комментарий исходника

```
Sets a string parameter value on the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817809"></a>

## UTG_BlueprintFunctionLibrary::GetStringParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 55 · prototype

```
FString UTG_BlueprintFunctionLibrary::GetStringParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817062)

Комментарий исходника

```
Gets a String parameter value from the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817810"></a>

## UTG_BlueprintFunctionLibrary::SetVectorParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 59 · prototype

```
void UTG_BlueprintFunctionLibrary::SetVectorParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName,FVector4f ParameterValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817055)

Комментарий исходника

```
Sets a Vector parameter value on the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817811"></a>

## UTG_BlueprintFunctionLibrary::GetVectorParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 63 · prototype

```
FVector4f UTG_BlueprintFunctionLibrary::GetVectorParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817056)

Комментарий исходника

```
Gets a Vector parameter value from the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817812"></a>

## UTG_BlueprintFunctionLibrary::SetColorParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 67 · prototype

```
void UTG_BlueprintFunctionLibrary::SetColorParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName,FLinearColor ParameterValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817057)

Комментарий исходника

```
Sets a color parameter value on the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817813"></a>

## UTG_BlueprintFunctionLibrary::GetColorParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 71 · prototype

```
FLinearColor UTG_BlueprintFunctionLibrary::GetColorParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817058)

Комментарий исходника

```
Gets a color parameter value from the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817814"></a>

## UTG_BlueprintFunctionLibrary::SetSettingsParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 75 · prototype

```
void UTG_BlueprintFunctionLibrary::SetSettingsParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName,int Width,int Height,FName FileName="None",FName Path="None",ETG_TextureFormat Format=ETG_TextureFormat::BGRA8,ETG_TexturePresetType TextureType=ETG_TexturePresetType::None,TextureGroup LODTextureGroup=TextureGroup::TEXTUREGROUP_World,TextureCompressionSettings Compression=TextureCompressionSettings::TC_Default,bool SRGB=false)
```

[Разбор связанной реализации](symbols-0818.md#sym-817063)

Комментарий исходника

```
Sets a FTG_OutputSettings parameter value on the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817815"></a>

## UTG_BlueprintFunctionLibrary::GetSettingsParameterValue

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 81 · prototype

```
FTG_OutputSettings UTG_BlueprintFunctionLibrary::GetSettingsParameterValue(UObject * WorldContextObject,UTextureGraph * TextureGraph,FName ParameterName,int & Width,int & Height)
```

[Разбор связанной реализации](symbols-0818.md#sym-817064)

Комментарий исходника

```
Gets a FTG_OutputSettings parameter value from the TextureGraph instance. Logs if ParameterName is invalid.
```

<a id="sym-817816"></a>

## UTG_BlueprintFunctionLibrary::RenderTextureGraph

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 85 · prototype

```
const TArray<UTextureRenderTarget2D * > & UTG_BlueprintFunctionLibrary::RenderTextureGraph(UObject * WorldContextObject,UTextureGraphBase * InTextureGraph)
```

[Разбор связанной реализации](symbols-0818.md#sym-817065)

Комментарий исходника

```
Render the texture graph and return an array of texture render targets.
```

<a id="sym-817817"></a>

## UTG_BlueprintFunctionLibrary::ExportTextureGraph

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 89 · prototype

```
void UTG_BlueprintFunctionLibrary::ExportTextureGraph(UObject * WorldContextObject,UTextureGraphBase * InTextureGraph,bool bOverwriteTextures=true,bool bSave=false,bool bExportAll=false)
```

[Разбор связанной реализации](symbols-0818.md#sym-817066)

Комментарий исходника

```
Export texture graph.
```

<a id="sym-817818"></a>

## UTG_BlueprintFunctionLibrary::AddParamWarning

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 91 · prototype

```
void UTG_BlueprintFunctionLibrary::AddParamWarning(FName ParamName,UObject * ObjectPtr,FString FunctionName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817067)

<a id="sym-817819"></a>

## UTG_BlueprintFunctionLibrary::AddError

Plugins/TextureGraph/Source/TextureGraph/Public/Blueprint/TG_BlueprintFunctionLibrary.h, строка 92 · prototype

```
void UTG_BlueprintFunctionLibrary::AddError(UObject * ObjectPtr,FString FunctionName,FString Error)
```

[Разбор связанной реализации](symbols-0818.md#sym-817068)

<a id="sym-817820"></a>

## UTG_Expression_NormalFromHeightMap::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Adjustment/TG_Expression_NormalFromHeightMap.h, строка 20 · prototype

```
UTG_Expression_NormalFromHeightMap::TG_DECLARE_EXPRESSION(TG_Category::Adjustment)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817821"></a>

## UTG_Expression_NormalFromHeightMap::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Adjustment/TG_Expression_NormalFromHeightMap.h, строка 21 · prototype

```
UE_API void UTG_Expression_NormalFromHeightMap::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817069)

<a id="sym-817822"></a>

## UTG_Expression_NormalFromHeightMap::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Adjustment/TG_Expression_NormalFromHeightMap.h, строка 22 · prototype

```
UE_API bool UTG_Expression_NormalFromHeightMap::Validate(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817070)

<a id="sym-817823"></a>

## UTG_Expression_NormalFromHeightMap::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Adjustment/TG_Expression_NormalFromHeightMap.h, строка 40 · function

```
FTG_Name UTG_Expression_NormalFromHeightMap::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "NormalFromHeightMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TEXT("NormalFromHeightMap")
```

<a id="sym-817824"></a>

## UTG_Expression_NormalFromHeightMap::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Adjustment/TG_Expression_NormalFromHeightMap.h, строка 41 · function

```
FText UTG_Expression_NormalFromHeightMap::GetTooltipText() const
```

AST · строки 41–41

```
41 Возвращает FText::FromString(TEXT("Converts the input into normal."))
```

<a id="sym-817825"></a>

## UTG_Expression_Array4::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_Array.h, строка 18 · prototype

```
UTG_Expression_Array4::TG_DECLARE_EXPRESSION(TG_Category::Arrays)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817826"></a>

## UTG_Expression_Array4::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_Array.h, строка 19 · prototype

```
UE_API void UTG_Expression_Array4::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817071)

<a id="sym-817827"></a>

## UTG_Expression_Array4::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_Array.h, строка 41 · function

```
FTG_Name UTG_Expression_Array4::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Array4". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("Array4")
```

<a id="sym-817828"></a>

## UTG_Expression_Array4::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_Array.h, строка 42 · function

```
FText UTG_Expression_Array4::GetTooltipText() const
```

AST · строки 42–42

```
42 Возвращает FText::FromString(TEXT("Combines 4 inputs of any type and constructs an array out of it."))
```

<a id="sym-817829"></a>

## UTG_Expression_ArrayGrid::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayGrid.h, строка 18 · prototype

```
UTG_Expression_ArrayGrid::TG_DECLARE_EXPRESSION(TG_Category::Arrays)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817830"></a>

## UTG_Expression_ArrayGrid::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayGrid.h, строка 19 · prototype

```
UE_API void UTG_Expression_ArrayGrid::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817072)

<a id="sym-817831"></a>

## UTG_Expression_ArrayGrid::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayGrid.h, строка 41 · function

```
FTG_Name UTG_Expression_ArrayGrid::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "ArrayGrid". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("ArrayGrid")
```

<a id="sym-817832"></a>

## UTG_Expression_ArrayGrid::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayGrid.h, строка 42 · function

```
FText UTG_Expression_ArrayGrid::GetTooltipText() const
```

AST · строки 42–42

```
42 Возвращает FText::FromString(TEXT("Arranges an input texture array into an MxN sized grid."))
```

<a id="sym-817833"></a>

## UTG_Expression_ArrayConcat::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayOps.h, строка 21 · prototype

```
UTG_Expression_ArrayConcat::TG_DECLARE_EXPRESSION(TG_Category::Arrays)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817834"></a>

## UTG_Expression_ArrayConcat::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayOps.h, строка 22 · prototype

```
UE_API void UTG_Expression_ArrayConcat::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817073)

<a id="sym-817835"></a>

## UTG_Expression_ArrayConcat::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayOps.h, строка 40 · function

```
FTG_Name UTG_Expression_ArrayConcat::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Concatenate Array". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TEXT("Concatenate Array")
```

<a id="sym-817836"></a>

## UTG_Expression_ArrayConcat::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayOps.h, строка 41 · function

```
FText UTG_Expression_ArrayConcat::GetTooltipText() const
```

AST · строки 41–41

```
41 Возвращает FText::FromString(TEXT("Combines two arrays into a single one."))
```

<a id="sym-817837"></a>

## UTG_Expression_ArraySplit::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayOps.h, строка 53 · prototype

```
UTG_Expression_ArraySplit::TG_DECLARE_EXPRESSION(TG_Category::Arrays)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817838"></a>

## UTG_Expression_ArraySplit::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayOps.h, строка 54 · prototype

```
UE_API void UTG_Expression_ArraySplit::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817074)

<a id="sym-817839"></a>

## UTG_Expression_ArraySplit::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayOps.h, строка 80 · function

```
FTG_Name UTG_Expression_ArraySplit::GetDefaultName() const
```

AST · строки 80–80

```
80 Возвращает TEXT("Modify Array (Slice/Splice)")
```

<a id="sym-817840"></a>

## UTG_Expression_ArraySplit::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Arrays/TG_Expression_ArrayOps.h, строка 81 · function

```
FText UTG_Expression_ArraySplit::GetTooltipText() const
```

AST · строки 81–81

```
81 Возвращает FText::FromString(TEXT("Slice a portion of an input array and put that as the output of this array. Alternatively splice an array and remove some elements from the input array"))
```

<a id="sym-817841"></a>

## UTG_Expression_ChannelCombiner::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelCombiner.h, строка 20 · prototype

```
UTG_Expression_ChannelCombiner::TG_DECLARE_EXPRESSION(TG_Category::Channel)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817842"></a>

## UTG_Expression_ChannelCombiner::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelCombiner.h, строка 21 · prototype

```
UE_API void UTG_Expression_ChannelCombiner::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817075)

<a id="sym-817843"></a>

## UTG_Expression_ChannelCombiner::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelCombiner.h, строка 43 · function

```
FTG_Name UTG_Expression_ChannelCombiner::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "CombineChannels". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает TEXT("CombineChannels")
```

<a id="sym-817844"></a>

## UTG_Expression_ChannelCombiner::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelCombiner.h, строка 44 · function

```
FText UTG_Expression_ChannelCombiner::GetTooltipText() const
```

AST · строки 44–44

```
44 Возвращает FText::FromString(TEXT("Combines individual R, G, B, A channels into an RGBA image."))
```

<a id="sym-817845"></a>

## UTG_Expression_ChannelSplitter::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelSplitter.h, строка 20 · prototype

```
UTG_Expression_ChannelSplitter::TG_DECLARE_EXPRESSION(TG_Category::Channel)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817846"></a>

## UTG_Expression_ChannelSplitter::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelSplitter.h, строка 21 · prototype

```
UE_API void UTG_Expression_ChannelSplitter::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817077)

<a id="sym-817847"></a>

## UTG_Expression_ChannelSplitter::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelSplitter.h, строка 43 · function

```
FTG_Name UTG_Expression_ChannelSplitter::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "SplitChannels". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает TEXT("SplitChannels")
```

<a id="sym-817848"></a>

## UTG_Expression_ChannelSplitter::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelSplitter.h, строка 44 · function

```
FText UTG_Expression_ChannelSplitter::GetTooltipText() const
```

AST · строки 44–44

```
44 Возвращает FText::FromString(TEXT("Splits an RGBA image into individual R, G, B, A channels."))
```

<a id="sym-817849"></a>

## UTG_Expression_ChannelSwizzle::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelSwizzle.h, строка 21 · prototype

```
UTG_Expression_ChannelSwizzle::TG_DECLARE_EXPRESSION(TG_Category::Channel)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817850"></a>

## UTG_Expression_ChannelSwizzle::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelSwizzle.h, строка 22 · prototype

```
UE_API void UTG_Expression_ChannelSwizzle::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817078)

<a id="sym-817851"></a>

## UTG_Expression_ChannelSwizzle::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelSwizzle.h, строка 49 · function

```
FTG_Name UTG_Expression_ChannelSwizzle::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Swizzle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("Swizzle")
```

<a id="sym-817852"></a>

## UTG_Expression_ChannelSwizzle::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Channel/TG_Expression_ChannelSwizzle.h, строка 50 · function

```
FText UTG_Expression_ChannelSwizzle::GetTooltipText() const
```

AST · строки 50–50

```
50 Возвращает FText::FromString(TEXT("Performs a swizzle operation."))
```

<a id="sym-817853"></a>

## UTG_Expression_ColorCorrection::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_ColorCorrection.h, строка 19 · prototype

```
UTG_Expression_ColorCorrection::TG_DECLARE_EXPRESSION(TG_Category::Adjustment)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817854"></a>

## UTG_Expression_ColorCorrection::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_ColorCorrection.h, строка 20 · prototype

```
UE_API void UTG_Expression_ColorCorrection::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817080)

<a id="sym-817855"></a>

## UTG_Expression_ColorCorrection::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_ColorCorrection.h, строка 58 · function

```
FTG_Name UTG_Expression_ColorCorrection::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Color Correction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает TEXT("Color Correction")
```

<a id="sym-817856"></a>

## UTG_Expression_ColorCorrection::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_ColorCorrection.h, строка 59 · function

```
FText UTG_Expression_ColorCorrection::GetTooltipText() const
```

AST · строки 59–59

```
59 Возвращает FText::FromString(TEXT("Provides color tweaking and correction options."))
```

<a id="sym-817857"></a>

## UTG_Expression_Grayscale::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_Grayscale.h, строка 20 · prototype

```
UTG_Expression_Grayscale::TG_DECLARE_EXPRESSION(TG_Category::Adjustment)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817858"></a>

## UTG_Expression_Grayscale::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_Grayscale.h, строка 21 · prototype

```
UE_API void UTG_Expression_Grayscale::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817081)

<a id="sym-817859"></a>

## UTG_Expression_Grayscale::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_Grayscale.h, строка 31 · function

```
FTG_Name UTG_Expression_Grayscale::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "ConvertToGrayscale". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("ConvertToGrayscale")
```

<a id="sym-817860"></a>

## UTG_Expression_Grayscale::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_Grayscale.h, строка 32 · function

```
FText UTG_Expression_Grayscale::GetTooltipText() const
```

AST · строки 32–32

```
32 Возвращает FText::FromString(TEXT("Converts the input into grayscale."))
```

<a id="sym-817861"></a>

## UTG_Expression_RGB2HSV::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 24 · function

```
FTG_Name UTG_Expression_RGB2HSV::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "RGBtoHSV". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("RGBtoHSV")
```

<a id="sym-817862"></a>

## UTG_Expression_RGB2HSV::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 25 · function

```
FText UTG_Expression_RGB2HSV::GetTooltipText() const
```

AST · строки 25–25

```
25 Возвращает FText::FromString(TEXT("Interprets the input as RGB and converts it to HSV."))
```

<a id="sym-817863"></a>

## UTG_Expression_RGB2HSV::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 26 · function

```
FName UTG_Expression_RGB2HSV::GetCategory() const
```

AST · строки 26–26

```
26 Возвращает TG_Category::Adjustment
```

<a id="sym-817864"></a>

## UTG_Expression_RGB2HSV::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 30 · function

```
float UTG_Expression_RGB2HSV::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

AST · строки 30–30

```
30 Возвращает 0.0f
```

<a id="sym-817865"></a>

## UTG_Expression_RGB2HSV::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 31 · prototype

```
UE_API FVector4f UTG_Expression_RGB2HSV::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817083)

<a id="sym-817866"></a>

## UTG_Expression_RGB2HSV::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 32 · prototype

```
UE_API FTG_Texture UTG_Expression_RGB2HSV::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817082)

<a id="sym-817867"></a>

## UTG_Expression_HSV2RGB::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 44 · function

```
FTG_Name UTG_Expression_HSV2RGB::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "HSVtoRGB". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает TEXT("HSVtoRGB")
```

<a id="sym-817868"></a>

## UTG_Expression_HSV2RGB::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 45 · function

```
FText UTG_Expression_HSV2RGB::GetTooltipText() const
```

AST · строки 45–45

```
45 Возвращает FText::FromString(TEXT("Interprets the input as HSV and converts it to RGB."))
```

<a id="sym-817869"></a>

## UTG_Expression_HSV2RGB::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 46 · function

```
FName UTG_Expression_HSV2RGB::GetCategory() const
```

AST · строки 46–46

```
46 Возвращает TG_Category::Adjustment
```

<a id="sym-817870"></a>

## UTG_Expression_HSV2RGB::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 50 · function

```
float UTG_Expression_HSV2RGB::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const Value,size_t Count)
```

AST · строки 50–50

```
50 Возвращает 0.0f
```

<a id="sym-817871"></a>

## UTG_Expression_HSV2RGB::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 51 · prototype

```
UE_API FVector4f UTG_Expression_HSV2RGB::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const Value,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817085)

<a id="sym-817872"></a>

## UTG_Expression_HSV2RGB::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 52 · prototype

```
UE_API FTG_Texture UTG_Expression_HSV2RGB::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817084)

<a id="sym-817873"></a>

## UTG_Expression_HSV::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 77 · function

```
FText UTG_Expression_HSV::GetTooltipText() const
```

AST · строки 77–77

```
77 Возвращает FText::FromString(TEXT("Converts Hue, Saturation and Value inputs to an RGB Image."))
```

<a id="sym-817874"></a>

## UTG_Expression_HSV::GetCategory

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 78 · function

```
FName UTG_Expression_HSV::GetCategory() const
```

AST · строки 78–78

```
78 Возвращает TG_Category::Adjustment
```

<a id="sym-817875"></a>

## UTG_Expression_HSV::EvaluateScalar_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 82 · function

```
float UTG_Expression_HSV::EvaluateScalar_WithValue(FTG_EvaluationContext * InContext,const float * const ValuePtr,size_t Count)
```

AST · строки 82–82

```
82 Возвращает 0.0f
```

<a id="sym-817876"></a>

## UTG_Expression_HSV::EvaluateVector_WithValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 83 · prototype

```
UE_API FVector4f UTG_Expression_HSV::EvaluateVector_WithValue(FTG_EvaluationContext * InContext,const FVector4f * const ValuePtr,size_t Count)
```

[Разбор связанной реализации](symbols-0818.md#sym-817087)

<a id="sym-817877"></a>

## UTG_Expression_HSV::EvaluateTexture

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_HSV.h, строка 84 · prototype

```
UE_API FTG_Texture UTG_Expression_HSV::EvaluateTexture(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817086)

<a id="sym-817878"></a>

## UTG_Expression_Premult::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_Premult.h, строка 21 · prototype

```
UTG_Expression_Premult::TG_DECLARE_EXPRESSION(TG_Category::Adjustment)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817879"></a>

## UTG_Expression_Premult::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_Premult.h, строка 22 · prototype

```
UE_API void UTG_Expression_Premult::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817088)

<a id="sym-817880"></a>

## UTG_Expression_Premult::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_Premult.h, строка 32 · function

```
FTG_Name UTG_Expression_Premult::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Premultiply Alpha". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("Premultiply Alpha")
```

<a id="sym-817881"></a>

## UTG_Expression_Premult::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Color/TG_Expression_Premult.h, строка 33 · function

```
FText UTG_Expression_Premult::GetTooltipText() const
```

AST · строки 33–33

```
33 Возвращает FText::FromString(TEXT("Premultiply alpha with the RGB color values at each pixel. The alpha remains unchanged."))
```

<a id="sym-817882"></a>

## FTG_PinConnectionChange::StoreChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 21 · prototype

```
UE_API void FTG_PinConnectionChange::StoreChange(UTG_Graph * InGraph,UTG_Node & NodeFrom,FTG_Name & PinFromName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817089)

<a id="sym-817883"></a>

## FTG_PinConnectionChange::FTG_PinConnectionChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 22 · prototype

```
UE_API FTG_PinConnectionChange::FTG_PinConnectionChange(UTG_Graph * InGraph,UTG_Node & NodeFrom,FTG_Name & PinFromName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817090)

<a id="sym-817884"></a>

## FTG_PinConnectionChange::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 24 · function

```
FString FTG_PinConnectionChange::ToString() const
```

AST · строки 24–27

```
26 Возвращает FString(TEXT("Pin Connection"))
```

<a id="sym-817885"></a>

## FTG_PinConnectionChange::Apply

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 29 · function

```
void FTG_PinConnectionChange::Apply(UObject * Object)
```

Границы Ctags · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-817886"></a>

## FTG_PinConnectionChange::Revert

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 30 · prototype

```
UE_API void FTG_PinConnectionChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0818.md#sym-817091)

<a id="sym-817887"></a>

## FTG_PinConnectionBreakChange::StoreChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 43 · prototype

```
UE_API void FTG_PinConnectionBreakChange::StoreChange(UTG_Graph * InGraph,UTG_Node & NodeFrom,FTG_Name & PinFromName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817092)

<a id="sym-817888"></a>

## FTG_PinConnectionBreakChange::FTG_PinConnectionBreakChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 44 · prototype

```
UE_API FTG_PinConnectionBreakChange::FTG_PinConnectionBreakChange(UTG_Graph * InGraph,UTG_Node & NodeFrom,FTG_Name & PinFromName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817093)

<a id="sym-817889"></a>

## FTG_PinConnectionBreakChange::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 46 · function

```
FString FTG_PinConnectionBreakChange::ToString() const
```

AST · строки 46–49

```
48 Возвращает FString(TEXT("Pin Connection Break"))
```

<a id="sym-817890"></a>

## FTG_PinConnectionBreakChange::Apply

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 51 · prototype

```
UE_API void FTG_PinConnectionBreakChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0818.md#sym-817094)

<a id="sym-817891"></a>

## FTG_PinConnectionBreakChange::Revert

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/CommandChange/TG_PinConnectionChange.h, строка 52 · function

```
void FTG_PinConnectionBreakChange::Revert(UObject * Object)
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-817892"></a>

## UTG_Expression_Blur::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Blur.h, строка 26 · prototype

```
UTG_Expression_Blur::TG_DECLARE_EXPRESSION(TG_Category::Filter)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817893"></a>

## UTG_Expression_Blur::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Blur.h, строка 30 · prototype

```
UE_API bool UTG_Expression_Blur::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817095)

Комментарий исходника

```
Used to implement EditCondition logic for both Node UI and Details View
```

<a id="sym-817894"></a>

## UTG_Expression_Blur::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Blur.h, строка 57 · function

```
FText UTG_Expression_Blur::GetTooltipText() const
```

AST · строки 57–57

```
57 Возвращает FText::FromString(TEXT("Applies a blur filter with a given strength."))
```

<a id="sym-817895"></a>

## UTG_Expression_Blur::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Blur.h, строка 58 · prototype

```
UE_API void UTG_Expression_Blur::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817096)

<a id="sym-817896"></a>

## UTG_Expression_Brightness::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Brightness.h, строка 24 · prototype

```
UTG_Expression_Brightness::TG_DECLARE_EXPRESSION(TG_Category::Adjustment)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817897"></a>

## UTG_Expression_Brightness::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Brightness.h, строка 25 · prototype

```
UE_API void UTG_Expression_Brightness::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817097)

<a id="sym-817898"></a>

## UTG_Expression_Brightness::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Brightness.h, строка 42 · function

```
FTG_Name UTG_Expression_Brightness::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "BrightnessContrast". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("BrightnessContrast")
```

<a id="sym-817899"></a>

## UTG_Expression_Brightness::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Brightness.h, строка 43 · function

```
FText UTG_Expression_Brightness::GetTooltipText() const
```

AST · строки 43–43

```
43 Возвращает FText::FromString(TEXT("Changes the brightness and contrast of the input."))
```

<a id="sym-817900"></a>

## UTG_Expression_EdgeDetect::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_EdgeDetect.h, строка 18 · prototype

```
UTG_Expression_EdgeDetect::TG_DECLARE_EXPRESSION(TG_Category::Filter)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817901"></a>

## UTG_Expression_EdgeDetect::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_EdgeDetect.h, строка 32 · function

```
FText UTG_Expression_EdgeDetect::GetTooltipText() const
```

AST · строки 32–32

```
32 Возвращает FText::FromString(TEXT("Detects edges (areas of sharp color change) from the input."))
```

<a id="sym-817902"></a>

## UTG_Expression_EdgeDetect::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_EdgeDetect.h, строка 33 · prototype

```
UE_API void UTG_Expression_EdgeDetect::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817098)

<a id="sym-817903"></a>

## UTG_Expression_ErodeDilate::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_ErodeDilate.h, строка 45 · prototype

```
UTG_Expression_ErodeDilate::TG_DECLARE_EXPRESSION(TG_Category::Filter)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817904"></a>

## UTG_Expression_ErodeDilate::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_ErodeDilate.h, строка 46 · prototype

```
UE_API void UTG_Expression_ErodeDilate::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817099)

<a id="sym-817905"></a>

## UTG_Expression_ErodeDilate::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_ErodeDilate.h, строка 76 · function

```
FTG_Name UTG_Expression_ErodeDilate::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Erode/Dilate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает TEXT("Erode/Dilate")
```

<a id="sym-817906"></a>

## UTG_Expression_ErodeDilate::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_ErodeDilate.h, строка 77 · function

```
FText UTG_Expression_ErodeDilate::GetTooltipText() const
```

AST · строки 77–77

```
77 Возвращает FText::FromString(TEXT("Erode or dilate a particular image."))
```

<a id="sym-817907"></a>

## FTG_LevelsSettings::GENERATED_USTRUCT_BODY

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 28 · prototype

```
FTG_LevelsSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-817908"></a>

## FTG_LevelsSettings::SetLow

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 43 · prototype

```
UE_API bool FTG_LevelsSettings::SetLow(float InValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817104)

<a id="sym-817909"></a>

## FTG_LevelsSettings::SetMid

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 44 · prototype

```
UE_API bool FTG_LevelsSettings::SetMid(float InValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817105)

<a id="sym-817910"></a>

## FTG_LevelsSettings::SetHigh

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 45 · prototype

```
UE_API bool FTG_LevelsSettings::SetHigh(float InValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817103)

<a id="sym-817911"></a>

## FTG_LevelsSettings::EvalRange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 48 · prototype

```
UE_API float FTG_LevelsSettings::EvalRange(float Val) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817106)

Комментарий исходника

```
Eval Low-High range mapping on value
```

<a id="sym-817912"></a>

## FTG_LevelsSettings::EvalRangeInv

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 50 · prototype

```
UE_API float FTG_LevelsSettings::EvalRangeInv(float Val) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817107)

Комментарий исходника

```
Eval reverse Low-High range mapping on value
```

<a id="sym-817913"></a>

## FTG_LevelsSettings::EvalMidExponent

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 53 · prototype

```
UE_API float FTG_LevelsSettings::EvalMidExponent() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817108)

Комментарий исходника

```
Evaluate the MidExponent of the power curve applying the midpoint filter
```

<a id="sym-817914"></a>

## FTG_LevelsSettings::SetMidFromMidExponent

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 54 · prototype

```
UE_API bool FTG_LevelsSettings::SetMidFromMidExponent(float InExponent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817109)

<a id="sym-817915"></a>

## FTG_LevelsSettings::InitFromString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 56 · function

```
void FTG_LevelsSettings::InitFromString(const FString & StrVal)
```

AST · строки 56–59

```
58 Вызывает FTG_LevelsSettings::StaticStruct()->ImportText(*StrVal, this, /*OwnerObject*/nullptr, 0, nullptr, FTG_LevelsSettings::StaticStruct()->GetName(), /*bAllowNativeOverride*/true)
```

<a id="sym-817916"></a>

## FTG_LevelsSettings::ToString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 61 · function

```
FString FTG_LevelsSettings::ToString() const
```

AST · строки 61–66

```
63 Объявляет — FString ExportString;
64 Вызывает FTG_LevelsSettings::StaticStruct()->ExportText(ExportString, this, this, /*OwnerObject*/nullptr, /*PortFlags*/0, /*ExportRootScope*/nullptr)
65 Возвращает ExportString
```

<a id="sym-817917"></a>

## FTG_LevelsSettings_VarPropertySerialize

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 71 · prototype

```
void FTG_LevelsSettings_VarPropertySerialize(FTG_Var::VarPropertySerialInfo &)
```

[Разбор связанной реализации](symbols-0818.md#sym-817100)

<a id="sym-817918"></a>

## TG_Var_LogValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 72 · prototype

```
FString TG_Var_LogValue(FTG_LevelsSettings & Value)
```

[Разбор связанной реализации](symbols-0818.md#sym-817101)

<a id="sym-817919"></a>

## TG_Var_SetValueFromString

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 73 · prototype

```
void TG_Var_SetValueFromString(FTG_LevelsSettings & Value,const FString & StrVal)
```

[Разбор связанной реализации](symbols-0818.md#sym-817102)

<a id="sym-817920"></a>

## UTG_Expression_Levels::PostLoad

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 85 · prototype

```
UE_API void UTG_Expression_Levels::PostLoad()
```

[Разбор связанной реализации](symbols-0818.md#sym-817110)

<a id="sym-817921"></a>

## UTG_Expression_Levels::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 87 · prototype

```
UE_API void UTG_Expression_Levels::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817111)

<a id="sym-817922"></a>

## UTG_Expression_Levels::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 90 · prototype

```
UE_API bool UTG_Expression_Levels::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817112)

Комментарий исходника

```
Used to implement EditCondition logic for both Node UI and Details View
```

<a id="sym-817923"></a>

## UTG_Expression_Levels::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 95 · prototype

```
UTG_Expression_Levels::TG_DECLARE_EXPRESSION(TG_Category::Adjustment)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817924"></a>

## UTG_Expression_Levels::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 96 · prototype

```
UE_API void UTG_Expression_Levels::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817118)

<a id="sym-817925"></a>

## UTG_Expression_Levels::SetLowValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 108 · prototype

```
UE_API void UTG_Expression_Levels::SetLowValue(float InValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817113)

<a id="sym-817926"></a>

## UTG_Expression_Levels::SetMidValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 114 · prototype

```
UE_API void UTG_Expression_Levels::SetMidValue(float InValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817114)

<a id="sym-817927"></a>

## UTG_Expression_Levels::SetHighValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 119 · prototype

```
UE_API void UTG_Expression_Levels::SetHighValue(float InValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817115)

<a id="sym-817928"></a>

## UTG_Expression_Levels::SetOutLowValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 124 · prototype

```
UE_API void UTG_Expression_Levels::SetOutLowValue(float InValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817116)

<a id="sym-817929"></a>

## UTG_Expression_Levels::SetOutHighValue

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 129 · prototype

```
UE_API void UTG_Expression_Levels::SetOutHighValue(float InValue)
```

[Разбор связанной реализации](symbols-0818.md#sym-817117)

<a id="sym-817930"></a>

## UTG_Expression_Levels::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 140 · function

```
FText UTG_Expression_Levels::GetTooltipText() const
```

AST · строки 140–140

```
140 Возвращает FText::FromString(TEXT("Remaps shadows and highlights of the input. Any values less or equal to Low are mapped to black, any values, greater or equal to High are mapped to white, and any values inbetween have Gamma applied as an exponent."))
```

<a id="sym-817931"></a>

## UTG_Expression_Levels::IsAutoLevel

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 142 · function

```
bool UTG_Expression_Levels::IsAutoLevel() const
```

Результат определяет оператор == для левого операнда LevelsExpressionType и правого операнда ELevelsExpressionType::AutoLowHigh.

AST · строки 142–142

```
142 Возвращает LevelsExpressionType == ELevelsExpressionType::AutoLowHigh
```

<a id="sym-817932"></a>

## UTG_Expression_HistogramScan::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 157 · prototype

```
UTG_Expression_HistogramScan::TG_DECLARE_EXPRESSION(TG_Category::Adjustment)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817933"></a>

## UTG_Expression_HistogramScan::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 158 · prototype

```
UE_API void UTG_Expression_HistogramScan::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817119)

<a id="sym-817934"></a>

## UTG_Expression_HistogramScan::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 176 · function

```
FText UTG_Expression_HistogramScan::GetTooltipText() const
```

AST · строки 176–176

```
176 Возвращает FText::FromString(TEXT("Lets you drive the contrast and position of the histogram. Input must be a grayscale image."))
```

<a id="sym-817935"></a>

## UTG_Expression_HistogramRange::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 192 · prototype

```
UTG_Expression_HistogramRange::TG_DECLARE_EXPRESSION(TG_Category::Adjustment)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817936"></a>

## UTG_Expression_HistogramRange::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 193 · prototype

```
UE_API void UTG_Expression_HistogramRange::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817120)

<a id="sym-817937"></a>

## UTG_Expression_HistogramRange::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Levels.h, строка 211 · function

```
FText UTG_Expression_HistogramRange::GetTooltipText() const
```

AST · строки 211–211

```
211 Возвращает FText::FromString(TEXT("Reduce and/or move the range of a grayscale input. Can be used to remap grayscale images."))
```

<a id="sym-817938"></a>

## UTG_Expression_Threshold::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Threshold.h, строка 20 · prototype

```
UTG_Expression_Threshold::TG_DECLARE_EXPRESSION(TG_Category::Adjustment)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817939"></a>

## UTG_Expression_Threshold::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Threshold.h, строка 21 · prototype

```
UE_API void UTG_Expression_Threshold::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817121)

<a id="sym-817940"></a>

## UTG_Expression_Threshold::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Threshold.h, строка 35 · function

```
FText UTG_Expression_Threshold::GetTooltipText() const
```

AST · строки 35–35

```
35 Возвращает FText::FromString(TEXT("Apply a threshold filter to the input image, output is white if the luminance of the pixel is greater or equal of the threshold, black otherwise"))
```

<a id="sym-817941"></a>

## UTG_Expression_Warp::TG_DECLARE_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Warp.h, строка 22 · prototype

```
UTG_Expression_Warp::TG_DECLARE_EXPRESSION(TG_Category::Filter)
```

[Одноимённые определения макроса](macros.md#macro-1870)

<a id="sym-817942"></a>

## UTG_Expression_Warp::CanEditChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Warp.h, строка 59 · prototype

```
UE_API bool UTG_Expression_Warp::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817123)

Комментарий исходника

```
Used to implement EditCondition logic for both Node UI and Details View
```

<a id="sym-817943"></a>

## UTG_Expression_Warp::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Warp.h, строка 62 · function

```
FText UTG_Expression_Warp::GetTooltipText() const
```

AST · строки 62–62

```
62 Возвращает FText::FromString(TEXT("Evalute different kinds of warp depending on the Mask and Intensity settings."))
```

<a id="sym-817944"></a>

## UTG_Expression_Warp::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Filter/TG_Expression_Warp.h, строка 63 · prototype

```
UE_API void UTG_Expression_Warp::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817122)

<a id="sym-817945"></a>

## UTG_Expression_Bool::TG_DECLARE_INPUT_PARAM_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Bool.h, строка 15 · prototype

```
UTG_Expression_Bool::TG_DECLARE_INPUT_PARAM_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1871)

<a id="sym-817946"></a>

## UTG_Expression_Bool::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Bool.h, строка 19 · prototype

```
UE_API void UTG_Expression_Bool::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817124)

<a id="sym-817947"></a>

## UTG_Expression_Bool::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Bool.h, строка 28 · function

```
FTG_Name UTG_Expression_Bool::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Bool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("Bool")
```

<a id="sym-817948"></a>

## UTG_Expression_Bool::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Bool.h, строка 29 · prototype

```
UE_API void UTG_Expression_Bool::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817125)

<a id="sym-817949"></a>

## UTG_Expression_Bool::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Bool.h, строка 30 · prototype

```
UE_API FName UTG_Expression_Bool::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817126)

<a id="sym-817950"></a>

## UTG_Expression_Bool::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Bool.h, строка 31 · function

```
FText UTG_Expression_Bool::GetTooltipText() const
```

AST · строки 31–31

```
31 Возвращает FText::FromString(TEXT("Makes a boolean input parameter. It is automatically exposed as a graph parameter."))
```

<a id="sym-817951"></a>

## UTG_Expression_Color::TG_DECLARE_INPUT_PARAM_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Color.h, строка 17 · prototype

```
UTG_Expression_Color::TG_DECLARE_INPUT_PARAM_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1871)

<a id="sym-817952"></a>

## UTG_Expression_Color::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Color.h, строка 21 · prototype

```
UE_API void UTG_Expression_Color::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817127)

<a id="sym-817953"></a>

## UTG_Expression_Color::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Color.h, строка 32 · prototype

```
UE_API void UTG_Expression_Color::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817128)

<a id="sym-817954"></a>

## UTG_Expression_Color::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Color.h, строка 33 · prototype

```
UE_API FName UTG_Expression_Color::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817129)

<a id="sym-817955"></a>

## UTG_Expression_Color::GetDefaultName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Color.h, строка 34 · function

```
FTG_Name UTG_Expression_Color::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Color". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("Color")
```

<a id="sym-817956"></a>

## UTG_Expression_Color::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Color.h, строка 36 · function

```
FText UTG_Expression_Color::GetTooltipText() const
```

AST · строки 36–36

```
36 Возвращает FText::FromString(TEXT("Makes an RGBA color available. It is automatically exposed as a graph input parameter."))
```

<a id="sym-817957"></a>

## UTG_Expression_Graph::TG_DECLARE_DYNAMIC_EXPRESSION

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 24 · prototype

```
UTG_Expression_Graph::TG_DECLARE_DYNAMIC_EXPRESSION(TG_Category::Input)
```

[Одноимённые определения макроса](macros.md#macro-1869)

<a id="sym-817958"></a>

## UTG_Expression_Graph::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 25 · prototype

```
UE_API void UTG_Expression_Graph::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817135)

<a id="sym-817959"></a>

## UTG_Expression_Graph::GetGraph

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 32 · function

```
UTG_Graph * UTG_Expression_Graph::GetGraph() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-817960"></a>

## UTG_Expression_Graph::NotifyGraphChanged

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 33 · prototype

```
UE_API void UTG_Expression_Graph::NotifyGraphChanged()
```

[Разбор связанной реализации](symbols-0818.md#sym-817130)

<a id="sym-817961"></a>

## UTG_Expression_Graph::SetupAndEvaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 35 · prototype

```
UE_API void UTG_Expression_Graph::SetupAndEvaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817132)

<a id="sym-817962"></a>

## UTG_Expression_TextureGraph::UTG_Expression_TextureGraph

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 48 · prototype

```
UE_API UTG_Expression_TextureGraph::UTG_Expression_TextureGraph()
```

[Разбор связанной реализации](symbols-0818.md#sym-817133)

<a id="sym-817963"></a>

## UTG_Expression_TextureGraph::~UTG_Expression_TextureGraph

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 49 · prototype

```
UE_API UTG_Expression_TextureGraph::~UTG_Expression_TextureGraph()
```

[Разбор связанной реализации](symbols-0818.md#sym-817134)

<a id="sym-817964"></a>

## UTG_Expression_TextureGraph::PreEditChange

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 57 · prototype

```
UE_API void UTG_Expression_TextureGraph::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0818.md#sym-817136)

<a id="sym-817965"></a>

## UTG_Expression_TextureGraph::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 58 · prototype

```
UE_API void UTG_Expression_TextureGraph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817137)

<a id="sym-817966"></a>

## UTG_Expression_TextureGraph::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 59 · prototype

```
UE_API void UTG_Expression_TextureGraph::PostEditUndo()
```

[Разбор связанной реализации](symbols-0818.md#sym-817138)

<a id="sym-817967"></a>

## UTG_Expression_TextureGraph::Evaluate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 62 · prototype

```
UE_API void UTG_Expression_TextureGraph::Evaluate(FTG_EvaluationContext * InContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817146)

<a id="sym-817968"></a>

## UTG_Expression_TextureGraph::Validate

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 63 · prototype

```
UE_API bool UTG_Expression_TextureGraph::Validate(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0818.md#sym-817147)

<a id="sym-817969"></a>

## UTG_Expression_TextureGraph::SetTextureGraph

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 68 · prototype

```
UE_API void UTG_Expression_TextureGraph::SetTextureGraph(UTextureGraph * InTextureGraph)
```

[Разбор связанной реализации](symbols-0818.md#sym-817143)

<a id="sym-817970"></a>

## UTG_Expression_TextureGraph::CanHandleAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 70 · prototype

```
UE_API bool UTG_Expression_TextureGraph::CanHandleAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0818.md#sym-817148)

<a id="sym-817971"></a>

## UTG_Expression_TextureGraph::SetAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 71 · prototype

```
UE_API void UTG_Expression_TextureGraph::SetAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0818.md#sym-817149)

<a id="sym-817972"></a>

## UTG_Expression_TextureGraph::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 74 · prototype

```
UE_API void UTG_Expression_TextureGraph::Initialize()
```

[Разбор связанной реализации](symbols-0818.md#sym-817140)

<a id="sym-817973"></a>

## UTG_Expression_TextureGraph::CopyVarGeneric

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 75 · prototype

```
UE_API void UTG_Expression_TextureGraph::CopyVarGeneric(const FTG_Argument & Arg,FTG_Var * InVar,bool CopyVarToArg)
```

[Разбор связанной реализации](symbols-0818.md#sym-817145)

<a id="sym-817974"></a>

## UTG_Expression_TextureGraph::GetGraph

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 77 · prototype

```
UE_API UTG_Graph * UTG_Expression_TextureGraph::GetGraph() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817144)

<a id="sym-817975"></a>

## UTG_Expression_TextureGraph::OnTextureGraphPreSave

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 79 · prototype

```
UE_API void UTG_Expression_TextureGraph::OnTextureGraphPreSave(UObject * Object,FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0818.md#sym-817139)

<a id="sym-817976"></a>

## UTG_Expression_TextureGraph::CheckDependencies

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 86 · prototype

```
UE_API bool UTG_Expression_TextureGraph::CheckDependencies(const UTextureGraph * InTextureGraph) const
```

[Разбор связанной реализации](symbols-0818.md#sym-817141)

<a id="sym-817977"></a>

## UTG_Expression_TextureGraph::SetTextureGraphInternal

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 87 · prototype

```
UE_API void UTG_Expression_TextureGraph::SetTextureGraphInternal(UTextureGraph * InTextureGraph)
```

[Разбор связанной реализации](symbols-0818.md#sym-817142)

<a id="sym-817978"></a>

## UTG_Expression_TextureGraph::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Graph.h, строка 91 · function

```
FText UTG_Expression_TextureGraph::GetTooltipText() const
```

AST · строки 91–91

```
91 Возвращает FText::FromString(TEXT("Encapsulates another graph as a node with the graph's input and output parameters exposed as the node input and output pins."))
```

<a id="sym-817979"></a>

## UTG_Expression_InputParam::BuildInputParameterSignature

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_InputParam.h, строка 20 · prototype

```
UE_API FTG_SignaturePtr UTG_Expression_InputParam::BuildInputParameterSignature() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817151)

Комментарий исходника

```
these 2 methods need to be implemented to provide concrete signatures for derived InputParam expression classes
```

<a id="sym-817980"></a>

## UTG_Expression_InputParam::BuildInputConstantSignature

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_InputParam.h, строка 21 · prototype

```
UE_API FTG_SignaturePtr UTG_Expression_InputParam::BuildInputConstantSignature() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817152)

<a id="sym-817981"></a>

## UTG_Expression_InputParam::ShouldShowSettings

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_InputParam.h, строка 22 · function

```
bool UTG_Expression_InputParam::ShouldShowSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-817982"></a>

## UTG_Expression_InputParam::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_InputParam.h, строка 26 · prototype

```
UE_API void UTG_Expression_InputParam::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817150)

<a id="sym-817983"></a>

## UTG_Expression_InputParam::SetbIsConstant

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_InputParam.h, строка 32 · prototype

```
UE_API void UTG_Expression_InputParam::SetbIsConstant(bool InIsConstant)
```

[Разбор связанной реализации](symbols-0818.md#sym-817153)

<a id="sym-817984"></a>

## UTG_Expression_InputParam::ToggleIsConstant

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_InputParam.h, строка 33 · prototype

```
UE_API void UTG_Expression_InputParam::ToggleIsConstant()
```

[Разбор связанной реализации](symbols-0818.md#sym-817154)

<a id="sym-817985"></a>

## UTG_Expression_Material::UTG_Expression_Material

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 24 · prototype

```
UE_API UTG_Expression_Material::UTG_Expression_Material()
```

[Разбор связанной реализации](symbols-0818.md#sym-817158)

<a id="sym-817986"></a>

## UTG_Expression_Material::~UTG_Expression_Material

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 25 · prototype

```
UE_API UTG_Expression_Material::~UTG_Expression_Material()
```

[Разбор связанной реализации](symbols-0818.md#sym-817159)

<a id="sym-817987"></a>

## UTG_Expression_Material::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 27 · prototype

```
UE_API void UTG_Expression_Material::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0818.md#sym-817155)

<a id="sym-817988"></a>

## UTG_Expression_Material::PostEditUndo

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 28 · prototype

```
UE_API void UTG_Expression_Material::PostEditUndo()
```

[Разбор связанной реализации](symbols-0818.md#sym-817156)

<a id="sym-817989"></a>

## UTG_Expression_Material::PostLoad

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 31 · prototype

```
UE_API void UTG_Expression_Material::PostLoad()
```

[Разбор связанной реализации](symbols-0818.md#sym-817160)

<a id="sym-817990"></a>

## UTG_Expression_Material::SetInputMaterial

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 42 · prototype

```
UE_API void UTG_Expression_Material::SetInputMaterial(const FTG_Material & InMaterial)
```

[Разбор связанной реализации](symbols-0818.md#sym-817163)

<a id="sym-817991"></a>

## UTG_Expression_Material::SetRenderedAttribute

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 47 · prototype

```
UE_API void UTG_Expression_Material::SetRenderedAttribute(FName InRenderedAttribute)
```

[Разбор связанной реализации](symbols-0818.md#sym-817164)

<a id="sym-817992"></a>

## UTG_Expression_Material::GetRenderAttributeOptions

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 51 · prototype

```
UE_API TArray<FName> UTG_Expression_Material::GetRenderAttributeOptions() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817169)

Комментарий исходника

```
THe list of Rendered attribute options available
```

<a id="sym-817993"></a>

## UTG_Expression_Material::GetNumVirtualTextureWarmupFrames

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 57 · function

```
int32 UTG_Expression_Material::GetNumVirtualTextureWarmupFrames() const
```

AST · строки 57–57

```
57 Возвращает NumWarmupFrames
```

<a id="sym-817994"></a>

## UTG_Expression_Material::CanHandleAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 59 · prototype

```
UE_API bool UTG_Expression_Material::CanHandleAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0818.md#sym-817165)

<a id="sym-817995"></a>

## UTG_Expression_Material::SetAsset

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 60 · prototype

```
UE_API void UTG_Expression_Material::SetAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0818.md#sym-817166)

<a id="sym-817996"></a>

## UTG_Expression_Material::GetTooltipText

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 61 · function

```
FText UTG_Expression_Material::GetTooltipText() const
```

AST · строки 61–61

```
61 Возвращает FText::FromString(TEXT("Renders a material into a quad and makes it available. It is automatically exposed as a graph input parameter."))
```

<a id="sym-817997"></a>

## UTG_Expression_Material::SetMaterialInternal

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 70 · prototype

```
UE_API void UTG_Expression_Material::SetMaterialInternal(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0818.md#sym-817162)

Комментарий исходника

```
As the "Material" or the "InputMaterial" properties change
we update the current active "MaterialCopy" and pass on internally as the active "GetMaterial()"
```

<a id="sym-817998"></a>

## UTG_Expression_Material::Initialize

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 77 · prototype

```
UE_API void UTG_Expression_Material::Initialize()
```

[Разбор связанной реализации](symbols-0818.md#sym-817161)

<a id="sym-817999"></a>

## UTG_Expression_Material::SetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 81 · prototype

```
UE_API void UTG_Expression_Material::SetTitleName(FName NewName)
```

[Разбор связанной реализации](symbols-0818.md#sym-817167)

<a id="sym-818000"></a>

## UTG_Expression_Material::GetTitleName

Plugins/TextureGraph/Source/TextureGraph/Public/Expressions/Input/TG_Expression_Material.h, строка 82 · prototype

```
UE_API FName UTG_Expression_Material::GetTitleName() const
```

[Разбор связанной реализации](symbols-0818.md#sym-817168)

