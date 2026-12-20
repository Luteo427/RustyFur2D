# Записи 1541001–1542000

[По модулям](README.md) · [Предыдущий том](symbols-1541.md) · [Следующий том](symbols-1543.md)

<a id="sym-1541001"></a>

## THierarchicalSpatialHashGrid::CalcBlockWorldPosition

Source/Runtime/Renderer/Private/SceneCulling/HierarchicalSpatialHashGrid.h, строка 432 · function

```
FVector3d THierarchicalSpatialHashGrid::CalcBlockWorldPosition(const FLocation64 & BlockLoc) const
```

Возвращает результат RenderingSpatialHash::CalcWorldPosition с аргументами BlockLoc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает RenderingSpatialHash::CalcWorldPosition(BlockLoc)
```

<a id="sym-1541002"></a>

## THierarchicalSpatialHashGrid::CalcBlockWorldPosition

Source/Runtime/Renderer/Private/SceneCulling/HierarchicalSpatialHashGrid.h, строка 440 · function

```
FVector3d THierarchicalSpatialHashGrid::CalcBlockWorldPosition(const FBlockLoc & BlockLoc) const
```

Возвращает результат BlockLoc.GetWorldPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает BlockLoc.GetWorldPosition()
```

<a id="sym-1541003"></a>

## THierarchicalSpatialHashGrid::GetFirstLevel

Source/Runtime/Renderer/Private/SceneCulling/HierarchicalSpatialHashGrid.h, строка 445 · function

```
int32 THierarchicalSpatialHashGrid::GetFirstLevel() const
```

AST · строки 445–445

```
445 Возвращает FirstLevel
```

<a id="sym-1541004"></a>

## THierarchicalSpatialHashGrid::FHasher::GetKeyHash

Source/Runtime/Renderer/Private/SceneCulling/HierarchicalSpatialHashGrid.h, строка 455 · function

```
uint32 THierarchicalSpatialHashGrid::FHasher::GetKeyHash(const FBlockLoc & Key)
```

Возвращает результат Key.GetHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает Key.GetHash()
```

<a id="sym-1541005"></a>

## THierarchicalSpatialHashGrid::GetBlockById

Source/Runtime/Renderer/Private/SceneCulling/HierarchicalSpatialHashGrid.h, строка 468 · function

```
FCellBlock & THierarchicalSpatialHashGrid::GetBlockById(const FBlockId & BlockId)
```

Границы Ctags · строки 468–468

```
468 Возвращает HashMap.GetByElementId(BlockId).Value
```

<a id="sym-1541006"></a>

## THierarchicalSpatialHashGrid::GetBlockById

Source/Runtime/Renderer/Private/SceneCulling/HierarchicalSpatialHashGrid.h, строка 469 · function

```
const FCellBlock & THierarchicalSpatialHashGrid::GetBlockById(const FBlockId & BlockId) const
```

Границы Ctags · строки 469–469

```
469 Возвращает HashMap.GetByElementId(BlockId).Value
```

<a id="sym-1541007"></a>

## THierarchicalSpatialHashGrid::GetBlockLocById

Source/Runtime/Renderer/Private/SceneCulling/HierarchicalSpatialHashGrid.h, строка 471 · function

```
FBlockLoc THierarchicalSpatialHashGrid::GetBlockLocById(const FBlockId & BlockId) const
```

AST · строки 471–471

```
471 Возвращает HashMap.GetByElementId(BlockId).Key
```

<a id="sym-1541008"></a>

## THierarchicalSpatialHashGrid::GetHashMap

Source/Runtime/Renderer/Private/SceneCulling/HierarchicalSpatialHashGrid.h, строка 473 · function

```
const FSpatialHashMap & THierarchicalSpatialHashGrid::GetHashMap() const
```

Границы Ctags · строки 473–473

```
473 Возвращает HashMap
```

<a id="sym-1541009"></a>

## THierarchicalSpatialHashGrid::GetHashMap

Source/Runtime/Renderer/Private/SceneCulling/HierarchicalSpatialHashGrid.h, строка 474 · function

```
FSpatialHashMap & THierarchicalSpatialHashGrid::GetHashMap()
```

Границы Ctags · строки 474–474

```
474 Возвращает HashMap
```

<a id="sym-1541010"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 105 · prototype

```
CSV_DEFINE_CATEGORY(SceneCulling,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1541011"></a>

## LLM_DEFINE_TAG

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 111 · prototype

```
LLM_DEFINE_TAG(SceneCulling,NAME_None,NAME_None,GET_STATFNAME (STAT_SceneCullingLLM),GET_STATFNAME (STAT_SceneCullingLLM))
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1541012"></a>

## __anon421078a00102

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 177 · function

```
__anon421078a00102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1541013"></a>

## FLoggerGlobalScopeHelper::FLoggerGlobalScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 219 · function

```
FLoggerGlobalScopeHelper::FLoggerGlobalScopeHelper(FSceneCullingBuilder * InBuilderForLogging)
```

AST · строки 219–222

```
219 Инициализирует — : BuilderForLogging(InBuilderForLogging)
221 Записывает в GBuilderForLogging значение BuilderForLogging
```

<a id="sym-1541014"></a>

## FLoggerGlobalScopeHelper::~FLoggerGlobalScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 224 · function

```
FLoggerGlobalScopeHelper::~FLoggerGlobalScopeHelper()
```

AST · строки 224–228

```
226 Вызывает check(GBuilderForLogging == BuilderForLogging)
227 Записывает в GBuilderForLogging значение nullptr
```

<a id="sym-1541015"></a>

## FIHLoggerScopeHelper::FIHLoggerScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 240 · prototype

```
FIHLoggerScopeHelper::FIHLoggerScopeHelper()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541146)

<a id="sym-1541016"></a>

## FIHLoggerScopeHelper::~FIHLoggerScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 241 · prototype

```
FIHLoggerScopeHelper::~FIHLoggerScopeHelper()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541147)

<a id="sym-1541017"></a>

## FIHLoggerListScopeHelper::FIHLoggerListScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 245 · prototype

```
FIHLoggerListScopeHelper::FIHLoggerListScopeHelper(const FString & InListName)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541148)

<a id="sym-1541018"></a>

## FIHLoggerListScopeHelper::~FIHLoggerListScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 247 · prototype

```
FIHLoggerListScopeHelper::~FIHLoggerListScopeHelper()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541149)

<a id="sym-1541019"></a>

## FIHLoggerListScopeHelper::Add

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 249 · function

```
void FIHLoggerListScopeHelper::Add(const FString & Item)
```

AST · строки 249–256

```
251 Если (bEnabled)
253   Вызывает LogStr.Appendf(TEXT("%s%s"), bFirst ? TEXT("") : TEXT(", "), *Item)
255 Записывает в bFirst значение false
```

<a id="sym-1541020"></a>

## IMPLEMENT_SCENE_EXTENSION

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 280 · prototype

```
IMPLEMENT_SCENE_EXTENSION(FSceneCulling)
```

[Одноимённые определения макроса](macros.md#macro-665)

<a id="sym-1541021"></a>

## UseSceneCulling

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 285 · function

```
bool UseSceneCulling(EShaderPlatform ShaderPlatform)
```

Возвращает результат UseNanite с аргументами ShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает UseNanite(ShaderPlatform)
```

<a id="sym-1541022"></a>

## UseHierarchicalCPUCulling

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 290 · function

```
bool UseHierarchicalCPUCulling()
```

AST · строки 290–293

```
292 Возвращает CVarSceneCullingHierarchicalCPUCulling.GetValueOnAnyThread() && CVarSceneCullingHierarchicalCPUCullingProjectEnabled.GetValueOnAnyThread()
```

<a id="sym-1541023"></a>

## FSceneCulling::ShouldCreateExtension

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 295 · function

```
bool FSceneCulling::ShouldCreateExtension(FScene & Scene)
```

AST · строки 295–299

```
298 Возвращает CVarSceneCullingHierarchicalCPUCullingProjectEnabled.GetValueOnAnyThread() || DoesPlatformSupportNanite(GetFeatureLevelShaderPlatform(Scene.GetFeatureLevel()))
```

<a id="sym-1541024"></a>

## EUpdateFrequencyCategory::ToString

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 313 · function

```
const TCHAR * EUpdateFrequencyCategory::ToString(EType Category)
```

AST · строки 313–321

```
315 Объявляет — const TCHAR* Strs[Num] = { TEXT("Static"), TEXT("Dynamic"), };
320 Возвращает Strs[Category]
```

<a id="sym-1541025"></a>

## FSceneCulling::FPrimitiveState::ToString

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 334 · function

```
const FString & FSceneCulling::FPrimitiveState::ToString() const
```

Границы Ctags · строки 334–361

```
336 Объявляет — static FString Result;
337 Записывает в Result значение TEXT("{ ")
338 Выбор ветви — switch(State)
340   Ветка Unknown
341     Вызывает Result.Append(TEXT("Unknown"))
342     Выходит из ближайшего цикла или switch — break;
343   Ветка SingleCell
344     Вызывает Result.Append(TEXT("SingleCell"))
345     Выходит из ближайшего цикла или switch — break;
346   Ветка Precomputed
347     Вызывает Result.Append(TEXT("Precomputed"))
348     Выходит из ближайшего цикла или switch — break;
349   Ветка Dynamic
350     Вызывает Result.Append(TEXT("Dynamic"))
351     Выходит из ближайшего цикла или switch — break;
352   Ветка Cached
353     Вызывает Result.Append(TEXT("Cached"))
354     Выходит из ближайшего цикла или switch — break;
355   Ветка UnCullable
356     Вызывает Result.Append(TEXT("UnCullable"))
357     Выходит из ближайшего цикла или switch — break;
358 Операция — ;
359 Вызывает Result.Appendf(TEXT(", InstanceDataOffset %d, NumInstances %d, bDynamic %d, Payload %d }"), InstanceDataOffset, NumInstances, bDynamic, Payload)
360 Возвращает Result
```

<a id="sym-1541026"></a>

## operator ==

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 363 · function

```
bool operator ==(const FInstanceSceneDataBuffers::FCompressedSpatialHashItem A,const FInstanceSceneDataBuffers::FCompressedSpatialHashItem B)
```

AST · строки 363–366

```
365 Возвращает A.Location == B.Location && A.NumInstances == B.NumInstances
```

<a id="sym-1541027"></a>

## FSpatialHashNullDebugDrawer::OnBlockBegin

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 372 · function

```
void FSpatialHashNullDebugDrawer::OnBlockBegin(RenderingSpatialHash::FLocation64 BlockLoc)
```

AST · строки 372–372

```
372 Пустое тело функции.
```

<a id="sym-1541028"></a>

## FSpatialHashNullDebugDrawer::DrawCell

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 373 · function

```
void FSpatialHashNullDebugDrawer::DrawCell(bool bShouldDraw,bool bHighlight,const FVector3d & CellCenter,const FVector3d & CellBoundsExtent)
```

AST · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-1541029"></a>

## FSpatialHashNullDebugDrawer::DrawBlock

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 374 · function

```
void FSpatialHashNullDebugDrawer::DrawBlock(bool bHighlight,const FBox & BlockBounds)
```

AST · строки 374–374

```
374 Пустое тело функции.
```

<a id="sym-1541030"></a>

## FSpatialHashDebugDrawer::OnBlockBegin

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 386 · function

```
void FSpatialHashDebugDrawer::OnBlockBegin(RenderingSpatialHash::FLocation64 BlockLoc)
```

AST · строки 386–390

```
388 Записывает в LevelColor значение FLinearColor::MakeRandomSeededColor(BlockLoc.Level)
389 Записывает в CellLevelColor значение FLinearColor::MakeRandomSeededColor(BlockLoc.Level - FSceneCulling::FSpatialHash::CellBlockDimLog2)
```

<a id="sym-1541031"></a>

## FSpatialHashDebugDrawer::DrawCell

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 391 · function

```
void FSpatialHashDebugDrawer::DrawCell(bool bShouldDraw,bool bHighlight,const FVector3d & CellCenter,const FVector3d & CellBoundsExtent)
```

AST · строки 391–403

```
393 Если (bDebugDrawCells)
395   Если (bShouldDraw)
397     Если (bDebugDrawCells)
399       Вызывает DrawWireBox(DebugPDI, FBox3d(CellCenter - CellBoundsExtent, CellCenter + CellBoundsExtent), CellLevelColor * (bHighlight ? 1.0f : 0.2f), SDPG_World)
```

<a id="sym-1541032"></a>

## FSpatialHashDebugDrawer::DrawBlock

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 405 · function

```
void FSpatialHashDebugDrawer::DrawBlock(bool bHighlight,const FBox & BlockBounds)
```

AST · строки 405–411

```
407 Если (bDebugDrawBlocks)
409   Вызывает DrawWireBox(DebugPDI, BlockBounds, LevelColor * (bHighlight ? 1.0f : 0.2f), SDPG_World)
```

<a id="sym-1541033"></a>

## PackCellHeader

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 416 · function

```
SC_FORCEINLINE FPackedCellHeader PackCellHeader(const FCellHeader & CellHeader)
```

AST · строки 416–433

```
418 Вызывает check(CellHeader.bIsValid)
419 Вызывает check(CellHeader.ItemChunksOffset < (1u << INSTANCE_HIERARCHY_CELL_HEADER_OFFSET_BITS))
420 Вызывает check(CellHeader.NumStaticChunks < (1u << INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS))
422 Вызывает check(CellHeader.NumDynamicChunks < ((1u << INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS) - 1u))
424 Объявляет — FPackedCellHeader Packed;
426 Объявляет — uint32 NumDynamicChunks = CellHeader.bIsValid ? (CellHeader.NumDynamicChunks + 1u) : 0u;
427 Объявляет — uint64& Bits = reinterpret_cast<uint64&>(Packed);
428 Записывает в Bits значение (uint64(CellHeader.ItemChunksOffset) << (2u * INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS)) | (uint64(CellHeader.NumStaticChunks) << INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS) | uint64(NumDynamicChunks)
432 Возвращает Packed
```

<a id="sym-1541034"></a>

## ToBlockLocal

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 435 · function

```
SC_FORCEINLINE FSceneCulling::FLocation8 ToBlockLocal(const FSceneCulling::FLocation64 & ItemLoc,const FSceneCulling::FBlockLoc & BlockLoc)
```

Границы Ctags · строки 435–451

```
437 Вызывает checkSlow(FSceneCulling::FSpatialHash::CellBlockDimLog2 == BlockLoc.GetLevel() - ItemLoc.Level)
439 Объявляет — FInt64Vector3 BlockMin = FInt64Vector3(BlockLoc.GetCoord()) << FSceneCulling::FSpatialHash::CellBlockDimLog2;
442 Объявляет — FSceneCulling::FLocation8 LocalLoc;
443 Записывает в LocalLoc.Coord значение FInt8Vector3(ItemLoc.Coord - BlockMin)
444 Записывает в LocalLoc.Level значение ItemLoc.Level
446 Вызывает checkSlow(LocalLoc.Coord.X >= 0 && LocalLoc.Coord.X < FSceneCulling::FSpatialHash::CellBlockDim)
447 Вызывает checkSlow(LocalLoc.Coord.Y >= 0 && LocalLoc.Coord.Y < FSceneCulling::FSpatialHash::CellBlockDim)
448 Вызывает checkSlow(LocalLoc.Coord.Z >= 0 && LocalLoc.Coord.Z < FSceneCulling::FSpatialHash::CellBlockDim)
450 Возвращает LocalLoc
```

<a id="sym-1541035"></a>

## ToLevelRelative

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 453 · function

```
FInt64Vector3 ToLevelRelative(const FInt64Vector3 & Coord,int32 LevelDelta)
```

AST · строки 453–464

```
455 Если (LevelDelta > 0)
457   Возвращает Coord >> LevelDelta
459 Иначе
459   Если (LevelDelta < 0)
461     Возвращает Coord << -LevelDelta
463 Возвращает Coord
```

<a id="sym-1541036"></a>

## ToLevelRelative

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 466 · function

```
FSceneCulling::FLocation64 ToLevelRelative(const FSceneCulling::FLocation64 & Loc,int32 LevelDelta)
```

AST · строки 466–476

```
468 Если (LevelDelta == 0)
470   Возвращает Loc
472 Объявляет — FSceneCulling::FLocation64 ResLoc = Loc;
473 Обновляет ResLoc.Level операцией += с LevelDelta
474 Записывает в ResLoc.Coord значение ToLevelRelative(Loc.Coord, LevelDelta)
475 Возвращает ResLoc
```

<a id="sym-1541037"></a>

## ToLevelRelative

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 480 · function

```
FInt64Vector3 ToLevelRelative(const FInt64Vector3 & Coord)
```

AST · строки 480–491

```
482 Если (LevelDelta > 0)
484   Возвращает Coord >> LevelDelta
486 Иначе
486   Если (LevelDelta < 0)
488     Возвращает Coord << -LevelDelta
490 Возвращает Coord
```

<a id="sym-1541038"></a>

## ToLevelRelative

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 494 · function

```
FSceneCulling::FLocation64 ToLevelRelative(const FSceneCulling::FLocation64 & Loc)
```

AST · строки 494–504

```
496 Если (LevelDelta == 0)
498   Возвращает Loc
500 Объявляет — FSceneCulling::FLocation64 ResLoc = Loc;
501 Обновляет ResLoc.Level операцией += с LevelDelta
502 Записывает в ResLoc.Coord значение ToLevelRelative<LevelDelta>(Loc.Coord)
503 Возвращает ResLoc
```

<a id="sym-1541039"></a>

## ToLevelRelative

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 506 · function

```
FSceneCulling::FFootprint64 ToLevelRelative(const FSceneCulling::FFootprint64 & Footprint,int32 LevelDelta)
```

AST · строки 506–513

```
508 Объявляет — FSceneCulling::FFootprint64 Result;
509 Записывает в Result.Min значение ToLevelRelative(Footprint.Min, LevelDelta)
510 Записывает в Result.Max значение ToLevelRelative(Footprint.Max, LevelDelta)
511 Записывает в Result.Level значение Footprint.Level + LevelDelta
512 Возвращает Result
```

<a id="sym-1541040"></a>

## ClampToMinLevel

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 518 · function

```
FSceneCulling::FLocation64 ClampToMinLevel(const FSceneCulling::FLocation64 & Loc,int32 MinLevel)
```

AST · строки 518–525

```
520 Если (Loc.Level < MinLevel)
522   Возвращает RenderingSpatialHash::ToLevel(Loc, MinLevel)
524 Возвращает Loc
```

<a id="sym-1541041"></a>

## FSceneCulling::IsSmallCullingVolume

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 618 · function

```
bool FSceneCulling::IsSmallCullingVolume(const FCullingVolume & CullingVolume) const
```

AST · строки 618–631

```
620 Если (CullingVolume.Sphere.W > 0.0f)
622   Объявляет — const float Level0CellSize = SpatialHash.GetCellSize(SpatialHash.GetFirstLevel());
623   Объявляет — FFootprint64 LightFootprint = SpatialHash.CalcFootprintSphere(SpatialHash.GetFirstLevel(), CullingVolume.Sphere.Center, CullingVolume.Sphere.W + (Level0CellSize * 0.5f));
625   Если ((LightFootprint.Max - LightFootprint.Min).GetMax() <= int64(SmallFootprintCellSideThreshold))
627     Возвращает true
630 Возвращает false
```

<a id="sym-1541042"></a>

## FSceneCulling::Empty

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 633 · function

```
void FSceneCulling::Empty()
```

AST · строки 633–665

```
635 Вызывает LLM_SCOPE_BYTAG(SceneCulling)
637 Вызывает SpatialHash.Empty()
638 Вызывает PackedCellChunkData.Empty()
639 Вызывает CellChunkIdAllocator.Empty()
640 Вызывает PackedCellData.Empty()
641 Вызывает FreeChunks.Empty()
642 Вызывает CellHeaders.Empty()
643 Вызывает CellOccupancyMask.Empty()
644 Вызывает BlockLevelOccupancyMask.Empty()
646 Вызывает CellBlockData.Empty()
647 Вызывает UnCullablePrimitives.Empty()
649 Записывает в UncullableItemChunksOffset значение INDEX_NONE
650 Записывает в UncullableNumItemChunks значение 0
652 Вызывает PrimitiveStates.Empty()
653 Вызывает CellIndexCache.Empty()
654 Записывает в TotalCellIndexCacheItems значение 0
655 Записывает в NumStaticInstances значение 0
656 Записывает в NumDynamicInstances значение 0
658 Вызывает CellHeadersBuffer.Empty()
659 Вызывает ItemChunksBuffer.Empty()
660 Вызывает InstanceIdsBuffer.Empty()
661 Вызывает CellBlockDataBuffer.Empty()
662 Вызывает ExplicitChunkBoundsBuffer.Empty()
663 Вызывает ExplicitChunkCellIdsBuffer.Empty()
664 Вызывает UsedChunkIdMaskBuffer.SafeRelease()
```

<a id="sym-1541043"></a>

## FComputeExplicitChunkBounds_CS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 669 · prototype

```
FComputeExplicitChunkBounds_CS::DECLARE_GLOBAL_SHADER(FComputeExplicitChunkBounds_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1541044"></a>

## FComputeExplicitChunkBounds_CS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 670 · prototype

```
FComputeExplicitChunkBounds_CS::SHADER_USE_PARAMETER_STRUCT(FComputeExplicitChunkBounds_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1541045"></a>

## FComputeExplicitChunkBounds_CS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 674 · function

```
bool FComputeExplicitChunkBounds_CS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат DoesPlatformSupportNanite с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает DoesPlatformSupportNanite(Parameters.Platform)
```

<a id="sym-1541046"></a>

## FComputeExplicitChunkBounds_CS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 679 · function

```
void FComputeExplicitChunkBounds_CS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 679–686

```
681 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
683 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
684 Вызывает OutEnvironment.SetDefine(TEXT("USE_GLOBAL_GPU_SCENE_DATA"), 1)
685 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_PER_GROUP"), NumThreadsPerGroup)
```

<a id="sym-1541047"></a>

## TransformBounds

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 710 · function

```
SC_FORCEINLINE FVector4d TransformBounds(VectorRegister4f VecOrigin,VectorRegister4f VecExtent,const FRenderTransform & LocalToPrimitiveRelative,VectorRegister4Double PrimitiveToWorldTranslationVec)
```

AST · строки 710–742

```
713 Объявляет — VectorRegister4f NewOrigin;
714 Объявляет — VectorRegister4f NewExtent;
717 Объявляет — const VectorRegister4Float ARow = VectorLoadFloat3(&LocalToPrimitiveRelative.TransformRows[0]);
718 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(VecOrigin, 0), ARow, VectorLoadFloat3(&LocalToPrimitiveRelative.Origin))
719 Записывает в NewExtent значение VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 0), ARow))
723 Объявляет — const VectorRegister4Float ARow = VectorLoadFloat3(&LocalToPrimitiveRelative.TransformRows[1]);
724 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(VecOrigin, 1), ARow, NewOrigin)
725 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 1), ARow)))
729 Объявляет — const VectorRegister4Float ARow = VectorLoadFloat3(&LocalToPrimitiveRelative.TransformRows[2]);
730 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(VecOrigin, 2), ARow, NewOrigin)
731 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 2), ARow)))
735 Объявляет — float Radius = FMath::Sqrt(VectorDot3Scalar(NewExtent, NewExtent));
736 Объявляет — const VectorRegister4Double VecCenterOffset = VectorAdd(PrimitiveToWorldTranslationVec, NewOrigin);
738 Объявляет — FVector4d Result;
739 Вызывает VectorStoreAligned(VecCenterOffset, &Result)
740 Записывает в Result.W значение Radius
741 Возвращает Result
```

<a id="sym-1541048"></a>

## FBoundsTransformerBase::FBoundsTransformerBase

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 746 · function

```
SC_FORCEINLINE FBoundsTransformerBase::FBoundsTransformerBase(const FInstanceSceneDataBuffers & InInstanceSceneDataBuffers)
```

Границы Ctags · строки 746–763

```
750 Записывает в PrimitiveToWorldTranslationVec значение VectorLoadFloat3(&InstanceSceneDataBuffers.GetPrimitiveWorldSpaceOffset())
753 Объявляет — FInstanceSceneDataBuffers::FReadView InstanceDataView = InstanceSceneDataBuffers.GetReadView();
754 Если (InstanceDataView.InstanceToPrimitiveRelative.IsEmpty())
757   Записывает в InstanceToPrimitiveRelativeArray значение TConstArrayView<FRenderTransform>(&FRenderTransform::Identity, 1)
759 Иначе
761   Записывает в InstanceToPrimitiveRelativeArray значение InstanceDataView.InstanceToPrimitiveRelative
```

<a id="sym-1541049"></a>

## FBoundsTransformerBase::GetInstanceToPrimitiveRelative

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 766 · function

```
SC_FORCEINLINE FRenderTransform FBoundsTransformerBase::GetInstanceToPrimitiveRelative(int32 InstanceIndex)
```

AST · строки 766–769

```
768 Возвращает InstanceToPrimitiveRelativeArray[FMath::Min(InstanceToPrimitiveRelativeArray.Num() - 1, InstanceIndex)]
```

<a id="sym-1541050"></a>

## FBoundsTransformerUniqueBounds::FBoundsTransformerUniqueBounds

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 778 · function

```
SC_FORCEINLINE FBoundsTransformerUniqueBounds::FBoundsTransformerUniqueBounds(const FInstanceSceneDataBuffers & InInstanceSceneDataBuffers)
```

Границы Ctags · строки 778–781

```
780 Пустое тело функции.
```

<a id="sym-1541051"></a>

## FBoundsTransformerUniqueBounds::TransformBounds

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 783 · function

```
SC_FORCEINLINE FVector4d FBoundsTransformerUniqueBounds::TransformBounds(int32 InstanceIndex)
```

AST · строки 783–795

```
785 Объявляет — const FRenderBounds InstanceBounds = InstanceSceneDataBuffers.GetInstanceLocalBounds(InstanceIndex);
787 Объявляет — FRenderTransform InstanceToPrimitiveRelative = GetInstanceToPrimitiveRelative(InstanceIndex);
788 Объявляет — const VectorRegister4f VecMin = VectorLoadFloat3(&InstanceBounds.Min);
789 Объявляет — const VectorRegister4f VecMax = VectorLoadFloat3(&InstanceBounds.Max);
790 Объявляет — const VectorRegister4f Half = VectorSetFloat1(0.5f);
791 Объявляет — const VectorRegister4f VecOrigin = VectorMultiply(VectorAdd(VecMax, VecMin), Half);
792 Объявляет — const VectorRegister4f VecExtent = VectorMultiply(VectorSubtract(VecMax, VecMin), Half);
794 Возвращает ::TransformBounds(VecOrigin, VecExtent, InstanceToPrimitiveRelative, PrimitiveToWorldTranslationVec)
```

<a id="sym-1541052"></a>

## FBoundsTransformerSharedBounds::FBoundsTransformerSharedBounds

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 800 · function

```
SC_FORCEINLINE FBoundsTransformerSharedBounds::FBoundsTransformerSharedBounds(const FInstanceSceneDataBuffers & InInstanceSceneDataBuffers)
```

Границы Ctags · строки 800–810

```
804 Объявляет — const FRenderBounds InstanceBounds = InstanceSceneDataBuffers.GetInstanceLocalBounds(0);
805 Объявляет — const VectorRegister4f VecMin = VectorLoadFloat3(&InstanceBounds.Min);
806 Объявляет — const VectorRegister4f VecMax = VectorLoadFloat3(&InstanceBounds.Max);
807 Объявляет — const VectorRegister4f Half = VectorSetFloat1(0.5f);
808 Записывает в VecOrigin значение VectorMultiply(VectorAdd(VecMax, VecMin), Half)
809 Записывает в VecExtent значение VectorMultiply(VectorSubtract(VecMax, VecMin), Half)
```

<a id="sym-1541053"></a>

## FBoundsTransformerSharedBounds::TransformBounds

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 812 · function

```
SC_FORCEINLINE FVector4d FBoundsTransformerSharedBounds::TransformBounds(int32 InstanceIndex)
```

AST · строки 812–816

```
814 Объявляет — FRenderTransform InstanceToPrimitiveRelative = GetInstanceToPrimitiveRelative(InstanceIndex);
815 Возвращает ::TransformBounds(VecOrigin, VecExtent, InstanceToPrimitiveRelative, PrimitiveToWorldTranslationVec)
```

<a id="sym-1541054"></a>

## FHashLocationComputerFromBounds::FHashLocationComputerFromBounds

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 825 · function

```
SC_FORCEINLINE FHashLocationComputerFromBounds::FHashLocationComputerFromBounds(const FInstanceSceneDataBuffers & InInstanceSceneDataBuffers,FSceneCulling::FSpatialHash & InSpatialHash)
```

Границы Ctags · строки 825–829

```
828 Пустое тело функции.
```

<a id="sym-1541055"></a>

## FHashLocationComputerFromBounds::CalcLoc

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 831 · function

```
SC_FORCEINLINE FSceneCulling::FLocation64 FHashLocationComputerFromBounds::CalcLoc(int32 InstanceIndex)
```

Границы Ctags · строки 831–835

```
833 Объявляет — FVector4d InstanceWorldBound = BoundsTransformer.TransformBounds(InstanceIndex);
834 Возвращает SpatialHash.CalcLevelAndLocation(InstanceWorldBound)
```

<a id="sym-1541056"></a>

## FSceneCullingBuilder::IsTempCell

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 868 · function

```
bool FSceneCullingBuilder::IsTempCell(int32 CellIndex)
```

AST · строки 868–871

```
870 Возвращает TempCellMask.IsValidIndex(CellIndex) && TempCellMask[CellIndex]
```

<a id="sym-1541057"></a>

## FSceneCullingBuilder::FSceneCullingBuilder

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 887 · function

```
FSceneCullingBuilder::FSceneCullingBuilder(FSceneCulling & InSceneCulling,bool bAnySceneUpdatesExpected)
```

AST · строки 887–914

```
888 Инициализирует — : SceneCulling(InSceneCulling) , SpatialHash(InSceneCulling.SpatialHash) , SpatialHashMap(InSceneCulling.SpatialHash.GetHashMap())
893 Вызывает RemovedInstanceFlags.SetNum(SceneCulling.Scene.GPUScene.GetNumInstances(), false)
897 Вызывает SceneCulling.PrimitiveStates.SetNum(SceneCulling.Scene.GetMaxPersistentPrimitiveIndex())
899 Записывает в bUsePrecomputed значение CVarSceneCullingPrecomputed.GetValueOnAnyThread() != 0
901 Если (CVarTreatDynamicInstancedAsUncullable.GetValueOnRenderThread() != 0)
904   Записывает в DynamicInstancedPrimitiveState значение FPrimitiveState::UnCullable
907 Ветка препроцессора — #if SC_ENABLE_DETAILED_LOGGING
908   Записывает в bIsLoggingEnabled значение CVarSceneCullingLogBuild.GetValueOnRenderThread() != 0 && bAnySceneUpdatesExpected || CVarSceneCullingLogBuild.GetValueOnRenderThread() > 1
909   Вызывает SceneTag.Appendf(TEXT("[%s]"), SceneCulling.Scene.IsEditorScene() ? TEXT("EditorScene") : TEXT(""))
910   Вызывает SceneTag.Append(SceneCulling.Scene.GetFullWorldName())
911   Вызывает AddLog(FString("Log-Scope-Begin - ") + SceneTag)
912   Вызывает LogIndent(1)
```

<a id="sym-1541058"></a>

## FSceneCullingBuilder::ReallocateChunkRange

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 919 · function

```
SC_FORCEINLINE uint32 FSceneCullingBuilder::ReallocateChunkRange(uint32 NewNumItemChunks,uint32 PrevItemChunksOffset,uint32 PrevNumItemChunks)
```

AST · строки 919–940

```
921 Объявляет — uint32 ItemChunksOffset = PrevItemChunksOffset;
923 Если (ItemChunksOffset != INDEX_NONE && PrevNumItemChunks != NewNumItemChunks)
925   Вызывает BUILDER_LOG("Free Chunk Range: [%d,%d)", PrevItemChunksOffset, PrevItemChunksOffset + PrevNumItemChunks)
926   Вызывает SceneCulling.CellChunkIdAllocator.Free(PrevItemChunksOffset, PrevNumItemChunks)
927   Вызывает SceneCulling.UsedChunkIdMask.SetRange(PrevItemChunksOffset, PrevNumItemChunks, false)
928   Записывает в ItemChunksOffset значение INDEX_NONE
932 Если (NewNumItemChunks != 0 && ItemChunksOffset == INDEX_NONE)
934   Записывает в ItemChunksOffset значение SceneCulling.CellChunkIdAllocator.Allocate(NewNumItemChunks)
935   Вызывает SceneCulling.UsedChunkIdMask.PadToNum(ItemChunksOffset + NewNumItemChunks, false)
936   Вызывает SceneCulling.UsedChunkIdMask.SetRange(ItemChunksOffset, NewNumItemChunks, true)
937   Вызывает BUILDER_LOG("Allocate Chunk Range: [%d,%d)", ItemChunksOffset, ItemChunksOffset + NewNumItemChunks)
939 Возвращает ItemChunksOffset
```

<a id="sym-1541059"></a>

## FSceneCullingBuilder::FChunkBuilder::IsCurrentChunkEmpty

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 948 · function

```
SC_FORCEINLINE bool FSceneCullingBuilder::FChunkBuilder::IsCurrentChunkEmpty() const
```

Результат определяет оператор == для левого операнда CurrentChunkId и правого операнда INDEX_NONE.

AST · строки 948–951

```
950 Возвращает CurrentChunkId == INDEX_NONE
```

<a id="sym-1541060"></a>

## FSceneCullingBuilder::FChunkBuilder::EmitCurrentChunkIfFull

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 953 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FChunkBuilder::EmitCurrentChunkIfFull()
```

AST · строки 953–960

```
955 Если (CurrentChunkId != INDEX_NONE && CurrentChunkCount >= MaxChunkSize)
957   Вызывает PackedChunkIds.Add(uint32(CurrentChunkId) | (uint32(CurrentChunkCount) << INSTANCE_HIERARCHY_ITEM_CHUNK_COUNT_SHIFT))
958   Записывает в CurrentChunkId значение INDEX_NONE
```

<a id="sym-1541061"></a>

## FSceneCullingBuilder::FChunkBuilder::EmitCurrentChunk

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 962 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FChunkBuilder::EmitCurrentChunk()
```

AST · строки 962–969

```
964 Если (CurrentChunkId != INDEX_NONE)
966   Вызывает PackedChunkIds.Add(uint32(CurrentChunkId) | (uint32(CurrentChunkCount) << INSTANCE_HIERARCHY_ITEM_CHUNK_COUNT_SHIFT))
968 Записывает в CurrentChunkId значение INDEX_NONE
```

<a id="sym-1541062"></a>

## FSceneCullingBuilder::FChunkBuilder::AddCompressedChunk

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 971 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FChunkBuilder::AddCompressedChunk(FSceneCullingBuilder & Builder,uint32 StartInstanceId)
```

AST · строки 971–978

```
973 Обновляет Builder.TotalCellChunkDataCount операцией += с 1
975 Вызывает PackedChunkIds.Add(uint32(StartInstanceId) | INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_FLAG)
```

<a id="sym-1541063"></a>

## FSceneCullingBuilder::FChunkBuilder::Add

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 980 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FChunkBuilder::Add(FSceneCullingBuilder & Builder,uint32 InstanceId)
```

AST · строки 980–994

```
982 Объявляет — TArray<uint32>& PackedCellData = Builder.SceneCulling.PackedCellData;
983 Если (CurrentChunkCount >= MaxChunkSize)
985   Вызывает EmitCurrentChunk()
987   Записывает в CurrentChunkId значение Builder.AllocateChunk()
988   Записывает в CurrentChunkCount значение 0
989   Обновляет Builder.TotalCellChunkDataCount операцией += с 1
992 Объявляет — int32 ItemOffset = CurrentChunkId * MaxChunkSize + CurrentChunkCount++;
993 Записывает в PackedCellData[ItemOffset] значение InstanceId
```

<a id="sym-1541064"></a>

## FSceneCullingBuilder::FChunkBuilder::AddRange

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 996 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FChunkBuilder::AddRange(FSceneCullingBuilder & Builder,int32 InInstanceIdOffset,int32 InInstanceIdCount)
```

AST · строки 996–1015

```
999 Объявляет — int32 InstanceIdOffset = InInstanceIdOffset;
1000 Объявляет — int32 InstanceIdCount = InInstanceIdCount;
1001 Цикл с условием — while (InstanceIdCount >= MaxChunkSize)
1003   Вызывает UPDATE_BUILDER_STAT(Builder, CompRangeCount, 1)
1005   Вызывает AddCompressedChunk(Builder, InstanceIdOffset)
1006   Обновляет InstanceIdOffset операцией += с MaxChunkSize
1007   Обновляет InstanceIdCount операцией -= с MaxChunkSize
1011 Цикл — for (int32 InstanceId = InstanceIdOffset; InstanceId < InstanceIdOffset + InstanceIdCount; ++InstanceId)
1013   Вызывает Add(Builder, InstanceId)
```

<a id="sym-1541065"></a>

## FSceneCullingBuilder::FChunkBuilder::AddExistingChunk

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1017 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FChunkBuilder::AddExistingChunk(FSceneCullingBuilder & Builder,uint32 PackedChunkDesc)
```

AST · строки 1017–1022

```
1019 Обновляет Builder.TotalCellChunkDataCount операцией += с 1
1021 Вызывает PackedChunkIds.Add(PackedChunkDesc)
```

<a id="sym-1541066"></a>

## FSceneCullingBuilder::FChunkBuilder::OutputChunkIds

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1024 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FChunkBuilder::OutputChunkIds(FSceneCullingBuilder & Builder,uint32 ItemChunksOffset)
```

AST · строки 1024–1039

```
1026 Вызывает BUILDER_LOG("OutputChunkIds Num: %u -> %d", PackedChunkIds.Num(), ItemChunksOffset)
1027 Объявляет — int32 NumIds = PackedChunkIds.Num();
1029 Цикл — for (uint32 Index = 0; Index < uint32(NumIds); ++Index)
1031   Объявляет — uint32 ChunkIndex = ItemChunksOffset + Index;
1032   Объявляет — uint32 ChunkData = PackedChunkIds[Index];
1033   Записывает в Builder.SceneCulling.PackedCellChunkData[ChunkIndex] значение ChunkData
1035   Вызывает Builder.ItemChunkUploader.Add(ChunkData, ChunkIndex)
1036   Вызывает BUILDER_LOG("ItemChunkUploader %u -> %d", ChunkData, ChunkIndex)
```

<a id="sym-1541067"></a>

## FSceneCullingBuilder::FChunkBuilder::IsEmpty

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1041 · function

```
SC_FORCEINLINE bool FSceneCullingBuilder::FChunkBuilder::IsEmpty() const
```

Возвращает результат PackedChunkIds.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1041

```
1041 Возвращает PackedChunkIds.IsEmpty()
```

<a id="sym-1541068"></a>

## FSceneCullingBuilder::FChunkBuilder::FinalizeChunks

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1044 · function

```
SC_FORCEINLINE int32 FSceneCullingBuilder::FChunkBuilder::FinalizeChunks(FSceneCullingBuilder & Builder,int32 StartChunkOffset,int32 EndChunkOffset,int32 & NumToRemove)
```

AST с фрагментами · строки 1044–1181

```
1047 Объявляет — int32 ChunkOffset = StartChunkOffset;
1049 Цикл — for (; ChunkOffset < EndChunkOffset && NumToRemove > 0; ++ChunkOffset)
1051   Объявляет — uint32 PackedChunkData = Builder.SceneCulling.PackedCellChunkData[ChunkOffset];
1053   Объявляет — const bool bIsCompressed = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_FLAG) != 0u;
1054   Объявляет — const uint32 NumItems = bIsCompressed ? 64u : PackedChunkData >> INSTANCE_HIERARCHY_ITEM_CHUNK_COUNT_SHIFT;
1055   Объявляет — const bool bIsFullChunk = NumItems == 64u;
1058   Если (bIsCompressed)
1060     Объявляет — uint32 FirstInstanceDataOffset = PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_PAYLOAD_MASK;
1061     Если (!Builder.IsMarkedForRemove(FirstInstanceDataOffset))
1063       Вызывает BUILDER_LOG("Chunk-Retained (FirstInstanceDataOffset: %d)", FirstInstanceDataOffset)
1064       Вызывает AddExistingChunk(Builder, PackedChunkData)
1066     Иначе
1068       Вызывает BUILDER_LOG("Chunk-Removed (FirstInstanceDataOffset: %d)", FirstInstanceDataOffset)
1069       Обновляет NumToRemove операцией -= с 64
1073   Иначе
1075     Объявляет — uint32 ChunkId = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_ID_MASK);
1076     Объявляет — uint32 ItemDataOffset = ChunkId * INSTANCE_HIERARCHY_MAX_CHUNK_SIZE;
1078     Вызывает UPDATE_BUILDER_STAT(Builder, VisitedIdCount, NumItems)
1081     Объявляет — uint64 DeletionMask = 0ull;
1085     Объявляет — const uint32* RESTRICT ChunkDataPtr = Builder.SceneCulling.LockChunkCellData(ChunkId, 1);
1088     Вызывает BUILDER_LOG_LIST("ScanChunk[ID:%d](%d):", ChunkId, NumItems)
1089     Цикл — for (uint32 ItemIndex = 0u; ItemIndex < NumItems; ++ItemIndex)
1091       Объявляет — uint32 InstanceId = ChunkDataPtr[ItemIndex];
1092       Если (Builder.IsMarkedForRemove(InstanceId))
1094         Вызывает BUILDER_LOG_LIST_APPEND("RM:%d", InstanceId)
1096         Обновляет DeletionMask операцией |= с 1ull << ItemIndex
1097         Обновляет NumToRemove операцией -= с 1
1099       Иначе
1101         Вызывает BUILDER_LOG_LIST_APPEND("KP:%d", InstanceId)
1107     Если (DeletionMask == 0ull && bIsFullChunk)
1109       Вызывает AddExistingChunk(Builder, PackedChunkData)
1111     Иначе
1114       Объявляет — uint64 RetainedMask = (~DeletionMask) & ((~0ull) >> (64u - NumItems));
1115       Вызывает BUILDER_LOG_LIST("Retained(%d):", FMath::CountBits64(RetainedMask))
1118       Цикл с условием — while (RetainedMask != 0ull)
1120         Объявляет — uint32 ItemIndex = FMath::CountTrailingZeros64(RetainedMask);
1121         Обновляет RetainedMask операцией &= с RetainedMask - 1ull
1122         Объявляет — uint32 InstanceId = ChunkDataPtr[ItemIndex];
1123         Вызывает BUILDER_LOG_LIST_APPEND("K: %d", InstanceId)
1124         Вызывает UPDATE_BUILDER_STAT(Builder, CopiedIdCount, 1)
1125         Вызывает Add(Builder, InstanceId)
1129       Вызывает Builder.SceneCulling.FreeChunk(ChunkId)
1132     Вызывает Builder.SceneCulling.UnLockChunkCellData(ChunkId)
1137 Если (ChunkOffset < EndChunkOffset)
1140   Объявляет — int32 LastChunkIndex = EndChunkOffset - 1;
1141   Объявляет — uint32 PackedChunkData = Builder.SceneCulling.PackedCellChunkData[LastChunkIndex];
1142   Объявляет — const bool bIsLastCompressed = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_FLAG) != 0u;
1143   Объявляет — const uint32 LastNumItems = bIsLastCompressed ? 64u : PackedChunkData >> INSTANCE_HIERARCHY_ITEM_CHUNK_COUNT_SHIFT;
1146   Вызывает EmitCurrentChunkIfFull()
1149   Объявляет — bool bBulkCopyLast = LastNumItems == 64u || IsCurrentChunkEmpty();
1150   Объявляет — int32 NumToBulkCopy = (EndChunkOffset - ChunkOffset) - (bBulkCopyLast ? 0 : 1);
1151   Если (NumToBulkCopy > 0)
1153     Вызывает PackedChunkIds.Append(TConstArrayView<uint32>(&Builder.SceneCulling.PackedCellChunkData[ChunkOffset], NumToBulkCopy))
1156   Если (!bBulkCopyLast)
1158     Вызывает UPDATE_BUILDER_STAT(Builder, VisitedIdCount, LastNumItems)
1160     Объявляет — uint32 ChunkId = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_ID_MASK);
1161     Объявляет — uint32 ItemDataOffset = ChunkId * INSTANCE_HIERARCHY_MAX_CHUNK_SIZE;
1164     Цикл — for (uint32 ItemIndex = 0u; ItemIndex < LastNumItems; ++ItemIndex)
1166       Вызывает UPDATE_BUILDER_STAT(Builder, CopiedIdCount, 1)
1168       Объявляет — uint32 InstanceId = Builder.SceneCulling.PackedCellData[ItemDataOffset + ItemIndex];
1169       Вызывает Add(Builder, InstanceId)
1173     Вызывает Builder.SceneCulling.FreeChunk(ChunkId)
1178 Вызывает EmitCurrentChunk()
1180 Возвращает PackedChunkIds.Num()
```

<a id="sym-1541069"></a>

## FSceneCullingBuilder::FTempCell::GetRemovedInstanceCount

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1200 · function

```
SC_FORCEINLINE int32 FSceneCullingBuilder::FTempCell::GetRemovedInstanceCount() const
```

AST · строки 1200–1203

```
1202 Возвращает RemovedInstanceCount[EUpdateFrequencyCategory::Static] + RemovedInstanceCount[EUpdateFrequencyCategory::Dynamic]
```

<a id="sym-1541070"></a>

## FSceneCullingBuilder::FTempCell::FinalizeChunks

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1205 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FTempCell::FinalizeChunks(FSceneCullingBuilder & Builder)
```

AST · строки 1205–1252

```
1208 Вызывает BUILDER_LOG_SCOPE("FinalizeChunks(Index: %d RemovedInstanceCount %d):", CellOffset, RemovedInstanceCount)
1209 Ветка препроцессора — #if OLA_TODO
1211   Если (RemovedInstanceCount == TotalCellInstances)
1213     Вызывает ClearCell()
1217 Объявляет — const int32 PrevNumItemChunks = IsValidCell(PrevCellHeader) ? PrevCellHeader.NumItemChunks : 0;
1218 Объявляет — const int32 PrevNumStaticItemChunks = IsValidCell(PrevCellHeader) ? PrevCellHeader.NumStaticChunks : 0;
1219 Объявляет — const int32 PrevItemChunksOffset = IsValidCell(PrevCellHeader) ? PrevCellHeader.ItemChunksOffset : INDEX_NONE;
1221 Объявляет — int32 TotalItemChunks = 0;
1224 Объявляет — int32 NumToRemove = RemovedInstanceCount[EUpdateFrequencyCategory::Dynamic];
1225 Обновляет TotalItemChunks операцией += с Builders[EUpdateFrequencyCategory::Dynamic].FinalizeChunks(Builder, PrevItemChunksOffset + PrevNumStaticItemChunks, PrevItemChunksOffset + PrevNumItemChunks, NumToRemove)
1226 Вызывает check(NumToRemove == 0)
1231 Объявляет — int32 NumToRemove = RemovedInstanceCount[EUpdateFrequencyCategory::Static];
1232 Обновляет TotalItemChunks операцией += с Builders[EUpdateFrequencyCategory::Static].FinalizeChunks(Builder, PrevItemChunksOffset, PrevItemChunksOffset + PrevNumStaticItemChunks, NumToRemove)
1233 Вызывает check(NumToRemove == 0)
1237 Объявляет — int32 BlockId = Builder.SceneCulling.CellIndexToBlockId(CellOffset);
1238 Объявляет — FSpatialHash::FCellBlock& Block = Builder.SpatialHashMap.GetByElementId(BlockId).Value;
1241 Обновляет Block.NumItemChunks операцией += с TotalItemChunks - PrevNumItemChunks
1242 Вызывает check(Block.NumItemChunks >= 0)
1244 Записывает в ItemChunksOffset значение Builder.ReallocateChunkRange(TotalItemChunks, PrevItemChunksOffset, PrevNumItemChunks)
1247 Если (PrevItemChunksOffset != ItemChunksOffset)
1249   Записывает в bAnyChange[EUpdateFrequencyCategory::Static] значение true
1250   Записывает в bAnyChange[EUpdateFrequencyCategory::Dynamic] значение true
```

<a id="sym-1541071"></a>

## FSceneCullingBuilder::FTempCell::IsEmpty

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1257 · function

```
SC_FORCEINLINE bool FSceneCullingBuilder::FTempCell::IsEmpty() const
```

AST · строки 1257–1260

```
1259 Возвращает Builders[EUpdateFrequencyCategory::Static].IsEmpty() && Builders[EUpdateFrequencyCategory::Dynamic].IsEmpty()
```

<a id="sym-1541072"></a>

## FSceneCullingBuilder::FTempCell::GetTotalItemChunks

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1262 · function

```
SC_FORCEINLINE int32 FSceneCullingBuilder::FTempCell::GetTotalItemChunks() const
```

AST · строки 1262–1265

```
1264 Возвращает Builders[EUpdateFrequencyCategory::Static].PackedChunkIds.Num() + Builders[EUpdateFrequencyCategory::Dynamic].PackedChunkIds.Num()
```

<a id="sym-1541073"></a>

## FSceneCullingBuilder::FTempCell::GetNumItemChunks

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1267 · function

```
SC_FORCEINLINE uint32 FSceneCullingBuilder::FTempCell::GetNumItemChunks(EUpdateFrequencyCategory::EType UpdateFrequencyCategory) const
```

AST · строки 1267–1270

```
1269 Возвращает uint32(Builders[UpdateFrequencyCategory].PackedChunkIds.Num())
```

<a id="sym-1541074"></a>

## FSceneCullingBuilder::FTempCell::OutputChunkIds

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1272 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FTempCell::OutputChunkIds(FSceneCullingBuilder & Builder)
```

AST · строки 1272–1276

```
1274 Вызывает Builders[EUpdateFrequencyCategory::Static].OutputChunkIds(Builder, ItemChunksOffset)
1275 Вызывает Builders[EUpdateFrequencyCategory::Dynamic].OutputChunkIds(Builder, ItemChunksOffset + Builders[EUpdateFrequencyCategory::Static].PackedChunkIds.Num())
```

<a id="sym-1541075"></a>

## FSceneCullingBuilder::FindOrAddBlock

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1279 · function

```
SC_FORCEINLINE FHashElementId FSceneCullingBuilder::FindOrAddBlock(const FBlockLoc & BlockLoc)
```

AST · строки 1279–1289

```
1281 Объявляет — bool bAlreadyInMap = false;
1282 Объявляет — FHashElementId BlockId = SpatialHashMap.FindOrAddId(BlockLoc, FSpatialHash::FCellBlock{}, bAlreadyInMap);
1283 Если (!bAlreadyInMap)
1285   Вызывает BUILDER_LOG("Allocated Block %d", BlockId.GetIndex())
1288 Возвращает BlockId
```

<a id="sym-1541076"></a>

## FSceneCullingBuilder::ToBlock

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1292 · function

```
SC_FORCEINLINE FBlockLoc FSceneCullingBuilder::ToBlock(const FSceneCulling::FLocation64 & Loc)
```

AST · строки 1292–1295

```
1294 Возвращает FBlockLoc(RenderingSpatialHash::TLocation<int64>(ToLevelRelative<CellBlockDimLog2>(Loc.Coord), Loc.Level + CellBlockDimLog2))
```

<a id="sym-1541077"></a>

## FSceneCullingBuilder::GetOrAddTempCell

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1297 · function

```
SC_FORCEINLINE FTempCell & FSceneCullingBuilder::GetOrAddTempCell(const FSceneCulling::FLocation64 & InstanceCellLoc)
```

Границы Ctags · строки 1297–1339

```
1300 Объявляет — FBlockLoc BlockLoc = ToBlock(InstanceCellLoc);
1306 Объявляет — FHashElementId BlockId = FindOrAddBlock(BlockLoc);
1307 Объявляет — FSpatialHash::FCellBlock& Block = SpatialHashMap.GetByElementId(BlockId).Value;
1309 Если (Block.GridOffset == INDEX_NONE)
1313   Объявляет — int32 StartIndex = BlockId.GetIndex() * CellBlockSize;
1314   Записывает в Block.GridOffset значение StartIndex
1317   Объявляет — int32 NewMinSize = FMath::Max(StartIndex + CellBlockSize, SceneCulling.CellHeaders.Num());
1318   Вызывает SceneCulling.CellHeaders.SetNumUninitialized(NewMinSize, EAllowShrinking::No)
1320   Цикл — for (int32 Index = 0; Index < CellBlockSize; ++Index)
1322     Записывает в SceneCulling.CellHeaders[StartIndex + Index] значение InvalidPackedCell
1325   Вызывает SceneCulling.CellOccupancyMask.SetNum(NewMinSize, false)
1326   Если (ExplicitBoundsMode == EExplicitBoundsUpdateMode::Incremental)
1328     Вызывает DirtyCellBoundsMaskStatic.SetNum(NewMinSize, false)
1329     Вызывает DirtyCellBoundsMaskDynamic.SetNum(NewMinSize, false)
1331   Вызывает BUILDER_LOG("Alloc Cells [%d, %d], Block %d", StartIndex, StartIndex + CellBlockSize, BlockId.GetIndex())
1334 Объявляет — const FSceneCulling::FLocation8 LocalCellLoc = ToBlockLocal(InstanceCellLoc, BlockLoc);
1335 Объявляет — const int32 CellOffset = Block.GetCellGridOffset(LocalCellLoc.Coord);
1336 Обновляет Block.CoarseCellMask операцией |= с FSpatialHash::FCellBlock::CalcCellMask(LocalCellLoc.Coord)
1338 Возвращает GetOrAddTempCell(CellOffset)
```

<a id="sym-1541078"></a>

## FSceneCullingBuilder::GetOrAddTempCell

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1341 · function

```
SC_FORCEINLINE FTempCell & FSceneCullingBuilder::GetOrAddTempCell(int32 CellIndex)
```

Границы Ctags · строки 1341–1371

```
1343 Объявляет — FPackedCellHeader CellHeader = SceneCulling.CellHeaders[CellIndex];
1345 Если (!IsTempCell(CellIndex))
1348   Вызывает TempCellMask.PadToNum(SceneCulling.CellHeaders.Num(), false)
1349   Записывает в TempCellMask[CellIndex] значение true
1351   Объявляет — int32 TempCellIndex = TempCells.AddDefaulted();
1352   Вызывает BUILDER_LOG("Alloc Temp Cell %d / %d", CellIndex, TempCellIndex)
1354   Объявляет — FTempCell& TempCell = TempCells[TempCellIndex];
1356   Записывает в TempCell.CellOffset значение CellIndex
1357   Записывает в TempCell.PrevCellHeader значение UnpackCellHeader(CellHeader)
1359   Вызывает LogCell(TempCell.PrevCellHeader)
1362   Записывает в CellHeader.Packed0 значение TempCellIndex
1363   Записывает в CellHeader.Packed1 значение TempCellMarker
1365   Записывает в SceneCulling.CellHeaders[CellIndex] значение CellHeader
1367   Возвращает TempCell
1369 Вызывает check(CellHeader.Packed1 == TempCellMarker)
1370 Возвращает TempCells[CellHeader.Packed0]
```

<a id="sym-1541079"></a>

## FSceneCullingBuilder::AddRange

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1373 · function

```
SC_FORCEINLINE int32 FSceneCullingBuilder::AddRange(const FSceneCulling::FLocation64 & InstanceCellLoc,int32 InInstanceIdOffset,int32 InInstanceIdCount,EUpdateFrequencyCategory::EType UpdateFrequencyCategory)
```

AST · строки 1373–1393

```
1375 Вызывает UPDATE_BUILDER_STAT(*this, RangeCount, 1)
1377 Объявляет — FTempCell& TempCell = GetOrAddTempCell(InstanceCellLoc);
1379 Вызывает TempCell.Builders[UpdateFrequencyCategory].AddRange(*this, InInstanceIdOffset, InInstanceIdCount)
1380 Записывает в TempCell.bAnyChange[UpdateFrequencyCategory] значение true
1382 Ветка препроцессора — #if SC_ENABLE_DETAILED_BUILDER_STATS
1383   Если (UpdateFrequencyCategory == EUpdateFrequencyCategory::Dynamic )
1385     Обновляет SceneCulling.NumDynamicInstances операцией += с InInstanceIdCount
1387   Иначе
1389     Обновляет SceneCulling.NumStaticInstances операцией += с InInstanceIdCount
1392 Возвращает TempCell.CellOffset
```

<a id="sym-1541080"></a>

## FSceneCullingBuilder::AddToCell

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1395 · function

```
SC_FORCEINLINE int32 FSceneCullingBuilder::AddToCell(const FSceneCulling::FLocation64 & InstanceCellLoc,int32 InstanceId,EUpdateFrequencyCategory::EType UpdateFrequencyCategory)
```

AST · строки 1395–1411

```
1397 Ветка препроцессора — #if SC_ENABLE_DETAILED_BUILDER_STATS
1398   Если (UpdateFrequencyCategory == EUpdateFrequencyCategory::Dynamic )
1400     Обновляет SceneCulling.NumDynamicInstances операцией += с 1
1402   Иначе
1404     Обновляет SceneCulling.NumStaticInstances операцией += с 1
1407 Объявляет — FTempCell& TempCell = GetOrAddTempCell(InstanceCellLoc);
1408 Вызывает TempCell.Builders[UpdateFrequencyCategory].Add(*this, uint32(InstanceId))
1409 Записывает в TempCell.bAnyChange[UpdateFrequencyCategory] значение true
1410 Возвращает TempCell.CellOffset
```

<a id="sym-1541081"></a>

## FSceneCullingBuilder::ClampCellLoc

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1414 · function

```
SC_FORCEINLINE FSceneCulling::FLocation64 FSceneCullingBuilder::ClampCellLoc(const FSceneCulling::FLocation64 & InLoc)
```

Границы Ctags · строки 1414–1417

```
1416 Возвращает FSceneCulling::FLocation64(ClampDim(InLoc.Coord, -FSceneCulling::FBlockTraits::MaxCellCoord, FSceneCulling::FBlockTraits::MaxCellCoord), InLoc.Level)
```

<a id="sym-1541082"></a>

## FSceneCullingBuilder::BuildInstanceRange

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1420 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::BuildInstanceRange(int32 InstanceDataOffset,int32 NumInstances,HashLocationComputerType HashLocationComputer,FSceneCulling::FCellIndexCacheEntry & CellIndexCacheEntry)
```

AST · строки 1420–1467

```
1422 Вызывает BUILDER_LOG_LIST("BuildInstanceRange(%d, %d):", InstanceDataOffset, NumInstances)
1424 Объявляет — constexpr bool bCompressRLE = UpdateFrequencyCategory != EUpdateFrequencyCategory::Dynamic;
1425 Записывает в CellIndexCacheEntry.bSingleInstanceOnly значение !bCompressRLE
1427 Объявляет — FSceneCulling::FLocation64 PrevInstanceCellLoc;
1428 Объявляет — int32 SameInstanceLocRunCount = 0;
1429 Объявляет — int32 StartRunInstanceInstanceId = -1;
1431 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
1433   Объявляет — const int32 InstanceId = InstanceDataOffset + InstanceIndex;
1435   Объявляет — FSceneCulling::FLocation64 InstanceCellLoc = ClampCellLoc(HashLocationComputer.CalcLoc(InstanceIndex));
1437   Объявляет — bool bSameLoc = bCompressRLE && SameInstanceLocRunCount > 0 && PrevInstanceCellLoc == InstanceCellLoc;
1439   Если (bSameLoc)
1441     Операция — ++SameInstanceLocRunCount
1443   Иначе
1446     Если (SameInstanceLocRunCount > 0)
1448       Объявляет — int32 CellIndex = AddRange(PrevInstanceCellLoc, StartRunInstanceInstanceId, SameInstanceLocRunCount, UpdateFrequencyCategory);
1449       Вызывает CellIndexCacheEntry.Add(CellIndex, SameInstanceLocRunCount)
1450       Вызывает BUILDER_LOG_LIST_APPEND("(%d, Id: %d : %d)", CellIndex, StartRunInstanceInstanceId, SameInstanceLocRunCount)
1454     Записывает в PrevInstanceCellLoc значение InstanceCellLoc
1455     Записывает в SameInstanceLocRunCount значение 1
1456     Записывает в StartRunInstanceInstanceId значение InstanceId
1461 Если (SameInstanceLocRunCount > 0)
1463   Объявляет — int32 CellIndex = AddRange(PrevInstanceCellLoc, StartRunInstanceInstanceId, SameInstanceLocRunCount, UpdateFrequencyCategory);
1464   Вызывает CellIndexCacheEntry.Add(CellIndex, SameInstanceLocRunCount)
1465   Вызывает BUILDER_LOG_LIST_APPEND("(%d, Id: %d : %d)", CellIndex, StartRunInstanceInstanceId, SameInstanceLocRunCount)
```

<a id="sym-1541083"></a>

## FSceneCullingBuilder::GetBlockId

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1469 · function

```
SC_FORCEINLINE FHashElementId FSceneCullingBuilder::GetBlockId(const FBlockLoc & BlockLoc)
```

AST · строки 1469–1474

```
1471 Объявляет — FHashElementId BlockId = SpatialHashMap.FindId(BlockLoc);
1472 Вызывает check(BlockId.IsValid())
1473 Возвращает BlockId
```

<a id="sym-1541084"></a>

## FSceneCullingBuilder::GetCellIndex

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1476 · function

```
SC_FORCEINLINE int32 FSceneCullingBuilder::GetCellIndex(const FSceneCulling::FLocation64 & CellLoc)
```

AST · строки 1476–1494

```
1478 Если (CachedCellIdIndex == INDEX_NONE || !(CachedCellLoc == CellLoc))
1481   Объявляет — FBlockLoc BlockLoc = ToBlock(CellLoc);
1483   Объявляет — FHashElementId BlockId = GetBlockId(BlockLoc);
1484   Объявляет — FSpatialHash::FCellBlock& Block = SpatialHashMap.GetByElementId(BlockId).Value;
1486   Объявляет — const FSceneCulling::FLocation8 LocalCellLoc = ToBlockLocal(CellLoc, BlockLoc);
1487   Объявляет — int32 CellIndex = Block.GetCellGridOffset(LocalCellLoc.Coord);
1489   Записывает в CachedCellIdIndex значение CellIndex
1490   Записывает в CachedCellLoc значение CellLoc
1493 Возвращает CachedCellIdIndex
```

<a id="sym-1541085"></a>

## FSceneCullingBuilder::FinalizeTempCellsAndUncullable

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1496 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::FinalizeTempCellsAndUncullable()
```

AST · строки 1496–1603

```
1498 Вызывает SCOPED_NAMED_EVENT(BuildHierarchy_FinalizeGrid, FColor::Emerald)
1499 Вызывает BUILDER_LOG_SCOPE("FinalizeTempCells: %d", TempCells.Num())
1502 Вызывает SCOPED_NAMED_EVENT(BuildHierarchy_Consolidate, FColor::Emerald)
1503 Вызывает SceneCulling.CellChunkIdAllocator.Consolidate()
1507 Вызывает CellHeaderUploader.Reserve(TempCells.Num())
1510 Вызывает SCOPED_NAMED_EVENT(BuildHierarchy_FinalizeChunks, FColor::Emerald)
1512 Перебор — for (FTempCell& TempCell : TempCells)
1514   Обновляет TotalRemovedInstances операцией += с TempCell.GetRemovedInstanceCount()
1515   Вызывает TempCell.FinalizeChunks(*this)
1520 Вызывает SCOPED_NAMED_EVENT(BuildHierarchy_FreeUncullable, FColor::Emerald)
1522 Цикл — for (int32 Index = 0; Index < SceneCulling.UncullableNumItemChunks; ++Index)
1524   Вызывает check(SceneCulling.UncullableItemChunksOffset != INDEX_NONE)
1525   Объявляет — uint32 PackedChunkData = SceneCulling.PackedCellChunkData[SceneCulling.UncullableItemChunksOffset + Index];
1526   Объявляет — const bool bIsCompressed = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_FLAG) != 0u;
1527   Если (!bIsCompressed)
1529     Объявляет — uint32 ChunkId = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_ID_MASK);
1530     Вызывает SceneCulling.FreeChunk(ChunkId)
1536 Вызывает SCOPED_NAMED_EVENT(BuildHierarchy_ChunkBuilder, FColor::Emerald)
1538 Объявляет — FChunkBuilder ChunkBuilder;
1539 Перебор — for (FPersistentPrimitiveIndex PersistentPrimitiveIndex : SceneCulling.UnCullablePrimitives)
1541   Объявляет — const FSceneCulling::FPrimitiveState &PrimitiveState = SceneCulling.PrimitiveStates[PersistentPrimitiveIndex.Index];
1542   Вызывает check(PrimitiveState.State == FPrimitiveState::UnCullable)
1543   Если (PrimitiveState.InstanceDataOffset != INDEX_NONE && PrimitiveState.NumInstances > 0)
1545     Вызывает ChunkBuilder.AddRange(*this, PrimitiveState.InstanceDataOffset, PrimitiveState.NumInstances)
1548 Вызывает ChunkBuilder.EmitCurrentChunk()
1549 Записывает в SceneCulling.UncullableItemChunksOffset значение ReallocateChunkRange(ChunkBuilder.PackedChunkIds.Num(), SceneCulling.UncullableItemChunksOffset, SceneCulling.UncullableNumItemChunks)
1550 Записывает в SceneCulling.UncullableNumItemChunks значение ChunkBuilder.PackedChunkIds.Num()
1552 Вызывает SceneCulling.PackedCellChunkData.SetNum(SceneCulling.CellChunkIdAllocator.GetMaxSize())
1554 Если (!ChunkBuilder.IsEmpty())
1556   Вызывает ChunkBuilder.OutputChunkIds(*this, SceneCulling.UncullableItemChunksOffset)
1560 Вызывает SCOPED_NAMED_EVENT(BuildHierarchy_OutputChunkIds, FColor::Emerald)
1563 Вызывает DirtyBlocks.SetNum(SpatialHash.GetMaxNumBlocks(), false)
1564 Записывает в NumDirtyBlocks значение 0
1565 Перебор — for (FTempCell& TempCell : TempCells)
1567   Вызывает BUILDER_LOG_SCOPE("OutputChunkIds")
1568   Объявляет — FPackedCellHeader& OutPackedCellHeader = SceneCulling.CellHeaders[TempCell.CellOffset];
1569   Вызывает check(IsTempCell(TempCell.CellOffset))
1570   Вызывает check(OutPackedCellHeader.Packed1 == TempCellMarker)
1572   Записывает в DirtyBlocks[SceneCulling.CellIndexToBlockId(TempCell.CellOffset)] значение true
1573   Операция — ++NumDirtyBlocks
1574   Если (TempCell.IsEmpty())
1576     Вызывает BUILDER_LOG("Mark Empty Cell: %d", TempCell.CellOffset)
1577     Записывает в SceneCulling.CellOccupancyMask[TempCell.CellOffset] значение false
1578     Записывает в OutPackedCellHeader значение InvalidPackedCell
1580   Иначе
1582     Записывает в SceneCulling.CellOccupancyMask[TempCell.CellOffset] значение true
1584     Объявляет — FCellHeader CellHeader;
1585     Записывает в CellHeader.bIsValid значение true
1586     Записывает в CellHeader.ItemChunksOffset значение TempCell.ItemChunksOffset
1587     Записывает в CellHeader.NumStaticChunks значение TempCell.GetNumItemChunks(EUpdateFrequencyCategory::Static)
1588     Записывает в CellHeader.NumDynamicChunks значение TempCell.GetNumItemChunks(EUpdateFrequencyCategory::Dynamic)
1589     Записывает в CellHeader.NumItemChunks значение CellHeader.NumDynamicChunks + CellHeader.NumStaticChunks
1590     Записывает в OutPackedCellHeader значение PackCellHeader(CellHeader)
1593     Вызывает TempCell.OutputChunkIds(*this)
1595     Вызывает MarkCellBoundsDirty(TempCell.CellOffset, TempCell.bAnyChange[EUpdateFrequencyCategory::Static], TempCell.bAnyChange[EUpdateFrequencyCategory::Dynamic])
1597   Вызывает LogCell(UnpackCellHeader(OutPackedCellHeader))
1598   Вызывает CellHeaderUploader.Add(OutPackedCellHeader, TempCell.CellOffset)
1599   Вызывает BUILDER_LOG("CellHeaderUploader { %u, %u, %u } -> %d", UnpackCellHeader(OutPackedCellHeader).ItemChunksOffset, UnpackCellHeader(OutPackedCellHeader).NumItemChunks, UnpackCellHeader(OutPackedCellHeader).NumDynamicChunks, TempCell.CellOffset)
1602 Вызывает TempCells.Empty()
```

<a id="sym-1541086"></a>

## FSceneCullingBuilder::AllocateCacheEntry

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1605 · function

```
int32 FSceneCullingBuilder::AllocateCacheEntry()
```

AST · строки 1605–1611

```
1607 Объявляет — int32 CacheIndex = SceneCulling.CellIndexCache.EmplaceAtLowestFreeIndex(LowestFreeCacheIndex);
1608 Вызывает check(SceneCulling.CellIndexCache.IsValidIndex(CacheIndex))
1609 Вызывает BUILDER_LOG("AllocateCacheEntry %d", CacheIndex)
1610 Возвращает CacheIndex
```

<a id="sym-1541087"></a>

## FSceneCullingBuilder::FreeCacheEntry

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1613 · function

```
void FSceneCullingBuilder::FreeCacheEntry(int32 CacheIndex)
```

AST · строки 1613–1620

```
1615 Вызывает BUILDER_LOG("FreeCacheEntry %d", CacheIndex)
1616 Вызывает check(SceneCulling.CellIndexCache.IsValidIndex(CacheIndex))
1617 Обновляет SceneCulling.TotalCellIndexCacheItems операцией -= с SceneCulling.CellIndexCache[CacheIndex].Items.Num()
1618 Вызывает SceneCulling.CellIndexCache.RemoveAt(CacheIndex)
1619 Записывает в LowestFreeCacheIndex значение 0
```

<a id="sym-1541088"></a>

## FSceneCullingBuilder::GetCacheEntry

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1622 · function

```
FCellIndexCacheEntry & FSceneCullingBuilder::GetCacheEntry(int32 CacheIndex)
```

Границы Ctags · строки 1622–1626

```
1624 Вызывает check(SceneCulling.CellIndexCache.IsValidIndex(CacheIndex))
1625 Возвращает SceneCulling.CellIndexCache[CacheIndex]
```

<a id="sym-1541089"></a>

## FSceneCullingBuilder::LogCell

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1628 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::LogCell(const FCellHeader & CellHeader)
```

AST · строки 1628–1662

```
1630 Ветка препроцессора — #if SC_ENABLE_DETAILED_LOGGING
1631   Вызывает BUILDER_LOG_LIST("CellData[%d, %d]:", CellHeader.NumItemChunks, CellHeader.NumStaticChunks)
1632   Если (IsValidCell(CellHeader))
1634     Цикл — for (uint32 ChunkOffset = CellHeader.ItemChunksOffset; ChunkOffset < CellHeader.ItemChunksOffset + CellHeader.NumItemChunks; ++ChunkOffset)
1636       Объявляет — uint32 PackedChunkData = SceneCulling.PackedCellChunkData[ChunkOffset];
1637       Объявляет — const bool bIsCompressed = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_FLAG) != 0u;
1638       Объявляет — const uint32 NumItems = bIsCompressed ? 64u : PackedChunkData >> INSTANCE_HIERARCHY_ITEM_CHUNK_COUNT_SHIFT;
1639       Объявляет — const bool bIsFullChunk = NumItems == 64u;
1641       Если (bIsCompressed)
1643         Объявляет — uint32 FirstInstanceDataOffset = PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_PAYLOAD_MASK;
1644         Вызывает BUILDER_LOG_LIST_APPEND("CMP: %d", FirstInstanceDataOffset)
1646       Иначе
1648         Объявляет — uint32 ChunkId = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_ID_MASK);
1649         Объявляет — uint32 ItemDataOffset = ChunkId * INSTANCE_HIERARCHY_MAX_CHUNK_SIZE;
1651         Вызывает BUILDER_LOG_LIST_APPEND("CNK: %d { ", ChunkId)
1652         Цикл — for (uint32 ItemIndex = 0u; ItemIndex < NumItems; ++ItemIndex)
1654           Объявляет — uint32 InstanceId = SceneCulling.PackedCellData[ItemDataOffset + ItemIndex];
1655           Вызывает BUILDER_LOG_LIST_APPEND("Id:%d", InstanceId)
1657         Вызывает BUILDER_LOG_LIST_APPEND("}")
```

<a id="sym-1541090"></a>

## FSceneCullingBuilder::AllocateChunk

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1664 · function

```
uint32 FSceneCullingBuilder::AllocateChunk()
```

AST · строки 1664–1676

```
1666 Объявляет — uint32 ChunkId = SceneCulling.AllocateChunk();
1668 Вызывает BUILDER_LOG("AllocateChunk (ChunkId: %d)", ChunkId)
1670 Вызывает DirtyChunks.SetNum(FMath::Max(DirtyChunks.Num(), int32(ChunkId) + 1), false)
1673 Записывает в DirtyChunks[ChunkId] значение true
1675 Возвращает ChunkId
```

<a id="sym-1541091"></a>

## FSceneCullingBuilder::FreeChunk

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1678 · function

```
void FSceneCullingBuilder::FreeChunk(uint32 ChunkId)
```

AST · строки 1678–1683

```
1680 Вызывает BUILDER_LOG("FreeChunk (ChunkId: %d)", ChunkId)
1682 Вызывает SceneCulling.FreeChunk(ChunkId)
```

<a id="sym-1541092"></a>

## FSceneCullingBuilder::ComputePrimitiveState

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1685 · function

```
SC_FORCEINLINE FPrimitiveState FSceneCullingBuilder::ComputePrimitiveState(const FPrimitiveBounds & Bounds,FPrimitiveSceneInfo * PrimitiveSceneInfo,int32 NumInstances,int32 InstanceDataOffset,FPrimitiveSceneProxy * SceneProxy,FInstanceDataFlags InstanceDataFlags,const FPrimitiveState & PrevState)
```

AST · строки 1685–1717

```
1687 Объявляет — FPrimitiveState NewState;
1688 Записывает в NewState.bDynamic значение PrevState.bDynamic || SceneProxy->IsOftenMoving()
1689 Записывает в NewState.NumInstances значение NumInstances
1690 Записывает в NewState.InstanceDataOffset значение InstanceDataOffset
1692 Если (SceneCulling.IsUncullable(Bounds, PrimitiveSceneInfo))
1694   Записывает в NewState.State значение FPrimitiveState::UnCullable
1696 Иначе
1696   Если (InstanceDataOffset != INDEX_NONE)
1698     Если (NumInstances == 1 || SceneProxy->IsInstanceDataGPUOnly())
1700       Записывает в NewState.State значение FPrimitiveState::SingleCell
1702     Иначе
1704       Если (InstanceDataFlags.bHasCompressedSpatialHash && bUsePrecomputed)
1706         Записывает в NewState.State значение FPrimitiveState::Precomputed
1708       Иначе
1710         Записывает в NewState.State значение NewState.bDynamic ? DynamicInstancedPrimitiveState : FPrimitiveState::Cached
1714 Вызывает check(NewState.NumInstances > 0 || NewState.State == FPrimitiveState::Unknown || NewState.State == FPrimitiveState::UnCullable)
1716 Возвращает NewState
```

<a id="sym-1541093"></a>

## FSceneCullingBuilder::AddCachedOrDynamic

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1721 · function

```
SC_FORCEINLINE int32 FSceneCullingBuilder::AddCachedOrDynamic(const FInstanceSceneDataBuffers * InstanceSceneDataBuffers,int32 CacheIndex,const bool bHasPerInstanceLocalBounds,int32 InstanceDataOffset,int32 NumInstances)
```

AST · строки 1721–1751

```
1723 Вызывает check(InstanceSceneDataBuffers != nullptr)
1725 Объявляет — FCellIndexCacheEntry &CellIndexCacheEntry = GetCacheEntry(CacheIndex);
1726 Вызывает check(CellIndexCacheEntry.Items.IsEmpty())
1728 Если (bHasPerInstanceLocalBounds)
1730   Объявляет — FHashLocationComputerFromBounds<FBoundsTransformerUniqueBounds> HashLocationComputer(*InstanceSceneDataBuffers, SpatialHash);
1731   Вызывает BuildInstanceRange<UpdateFrequencyCategory>(InstanceDataOffset, NumInstances, HashLocationComputer, CellIndexCacheEntry)
1733 Иначе
1735   Объявляет — FHashLocationComputerFromBounds<FBoundsTransformerSharedBounds> HashLocationComputer(*InstanceSceneDataBuffers, SpatialHash);
1736   Вызывает BuildInstanceRange<UpdateFrequencyCategory>(InstanceDataOffset, NumInstances, HashLocationComputer, CellIndexCacheEntry)
1739 Ветка препроцессора — #if SC_ENABLE_DETAILED_LOGGING
1740   Вызывает BUILDER_LOG_LIST("CellIndexCacheEntry(%d):", CellIndexCacheEntry.Items.Num())
1741   Цикл — for (int32 ItemIndex = 0; ItemIndex < CellIndexCacheEntry.Items.Num(); ++ItemIndex)
1743     Объявляет — FCellIndexCacheEntry::FItem Item = CellIndexCacheEntry.LoadAndStepItem(ItemIndex);
1744     Вызывает BUILDER_LOG_LIST_APPEND("(%d, %d)", Item.CellIndex, Item.NumInstances)
1748 Обновляет SceneCulling.TotalCellIndexCacheItems операцией += с CellIndexCacheEntry.Items.Num()
1750 Возвращает CacheIndex
```

<a id="sym-1541094"></a>

## FSceneCullingBuilder::GetInstanceSceneDataBuffers

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1754 · function

```
SC_FORCEINLINE const FInstanceSceneDataBuffers * FSceneCullingBuilder::GetInstanceSceneDataBuffers(FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

Границы Ctags · строки 1754–1758

```
1756 Вызывает SC_SCOPED_NAMED_EVENT_DETAIL(SceneCulling_GetInstanceSceneDataBuffers, FColor::Emerald)
1757 Возвращает PrimitiveSceneInfo->GetInstanceSceneDataBuffers()
```

<a id="sym-1541095"></a>

## FSceneCullingBuilder::ProcessPrecomputed

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1761 · function

```
void FSceneCullingBuilder::ProcessPrecomputed(const TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> & Hashes,int32 InstanceDataOffset,int32 MinLevel,HashCallbackFuncType HashCallbackFunc)
```

AST · строки 1761–1789

```
1764 Вызывает check(!Hashes.IsEmpty())
1765 Объявляет — int32 InstanceDataOffsetCurrent = InstanceDataOffset;
1766 Объявляет — int32 NumInstances = 0;
1767 Объявляет — RenderingSpatialHash::FLocation64 CurrentLoc = ClampToMinLevel(Hashes[0].Location, MinLevel);
1769 Перебор — for (const FInstanceSceneDataBuffers::FCompressedSpatialHashItem& Item : Hashes)
1771   Объявляет — RenderingSpatialHash::FLocation64 HML = ClampToMinLevel(Item.Location, MinLevel);
1773   Если (HML != CurrentLoc)
1775     Вызывает HashCallbackFunc(CurrentLoc, InstanceDataOffsetCurrent, NumInstances)
1777     Записывает в CurrentLoc значение HML
1778     Обновляет InstanceDataOffsetCurrent операцией += с NumInstances
1779     Записывает в NumInstances значение 0
1782   Обновляет NumInstances операцией += с Item.NumInstances
1785 Если (NumInstances != 0)
1787   Вызывает HashCallbackFunc(CurrentLoc, InstanceDataOffsetCurrent, NumInstances)
```

<a id="sym-1541096"></a>

## FSceneCullingBuilder::AddPrecomputed

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1791 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::AddPrecomputed(FPrimitiveState & NewPrimitiveState,FPersistentPrimitiveIndex PersistentPrimitiveId,int32 InstanceDataOffset,TSharedPtr<FInstanceSceneDataImmutable,ESPMode::ThreadSafe> && InstanceSceneDataImmutable)
```

AST · строки 1791–1804

```
1793 Вызывает BUILDER_LOG_LIST("Add AddPrecomputed")
1794 Объявляет — const TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem>& Hashes = InstanceSceneDataImmutable->GetCompressedInstanceSpatialHashes();
1795 Вызывает ProcessPrecomputed(Hashes, InstanceDataOffset, SceneCulling.SpatialHash.GetFirstLevel(), [&](const RenderingSpatialHash::FLocation64& CurrentLoc, int32 InstanceDataOffsetCurrent, int32 NumInstances) { int32 CellIndex = AddRange(CurrentLoc, InstanceDataOffsetCurrent, NumInstances, EUpdateFrequencyCategory::Static); BUILDER_LOG_LIST_APPEND("(%d, %d, %d)", CellIndex, InstanceDataOffsetCurrent, NumInstances); })
1803 Записывает в NewPrimitiveState.InstanceSceneDataImmutable значение MoveTemp(InstanceSceneDataImmutable)
```

<a id="sym-1541097"></a>

## FSceneCullingBuilder::AddPrecomputed::__anon421078a00202

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1797 · function

```
FSceneCullingBuilder::AddPrecomputed::__anon421078a00202(const RenderingSpatialHash::FLocation64& CurrentLoc, int32 InstanceDataOffsetCurrent, int32 NumInstances)
```

Лямбда AST · строки 1797–1800

```
1796 Захват лямбды — [&]
1798 Объявляет — int32 CellIndex = AddRange(CurrentLoc, InstanceDataOffsetCurrent, NumInstances, EUpdateFrequencyCategory::Static);
1799 Вызывает BUILDER_LOG_LIST_APPEND("(%d, %d, %d)", CellIndex, InstanceDataOffsetCurrent, NumInstances)
```

<a id="sym-1541098"></a>

## FSceneCullingBuilder::AddInstances

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1806 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::AddInstances(FPersistentPrimitiveIndex PersistentId,FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

AST · строки 1806–1880

```
1808 Объявляет — FScene &Scene = SceneCulling.Scene;
1809 Объявляет — TArray<FPrimitiveState> &PrimitiveStates = SceneCulling.PrimitiveStates;
1810 Объявляет — const FPrimitiveState &PrevPrimitiveState = PrimitiveStates[PersistentId.Index];
1811 Вызывает BUILDER_LOG_SCOPE("AddInstances: %d %s", PersistentId.Index, *PrevPrimitiveState.ToString())
1813 Объявляет — int32 PrimitiveIndex = Scene.GetPrimitiveIndex(PersistentId);
1814 Вызывает check(PrimitiveIndex != INDEX_NONE)
1816 Объявляет — const int32 NumInstances = PrimitiveSceneInfo->GetNumInstanceSceneDataEntries();
1817 Объявляет — const int32 InstanceDataOffset = PrimitiveSceneInfo->GetInstanceSceneDataOffset();
1819 Обновляет TotalAddedInstances операцией += с NumInstances
1822 Если (NumInstances == 0)
1824   Вызывает check(PrevPrimitiveState.State == FPrimitiveState::Unknown)
1825   Завершает вызов без значения
1827 Вызывает check(InstanceDataOffset >= 0)
1828 Объявляет — FPrimitiveSceneProxy* SceneProxy = PrimitiveSceneInfo->Proxy;
1829 Объявляет — const FInstanceSceneDataBuffers *InstanceSceneDataBuffers = GetInstanceSceneDataBuffers(PrimitiveSceneInfo);
1830 Вызывает check((NumInstances == 1 && InstanceSceneDataBuffers == nullptr) || (InstanceSceneDataBuffers != nullptr && InstanceSceneDataBuffers->GetNumInstances() == NumInstances))
1831 Объявляет — FInstanceDataFlags InstanceDataFlags = InstanceSceneDataBuffers ? InstanceSceneDataBuffers->GetFlags() : FInstanceDataFlags();
1834 Объявляет — const FPrimitiveBounds& Bounds = Scene.PrimitiveBounds[PrimitiveIndex];
1835 Объявляет — FPrimitiveState NewPrimitiveState = ComputePrimitiveState(Bounds, PrimitiveSceneInfo, NumInstances, InstanceDataOffset, SceneProxy, InstanceDataFlags, PrevPrimitiveState);
1837 Выбор ветви — switch(NewPrimitiveState.State)
1839   Ветка FPrimitiveState::SingleCell
1841     Объявляет — FSceneCulling::FLocation64 PrimitiveCellLoc = SpatialHash.CalcLevelAndLocation(Bounds.BoxSphereBounds);
1842     Объявляет — int32 CellIndex = AddRange(PrimitiveCellLoc, InstanceDataOffset, NumInstances, NewPrimitiveState.bDynamic ? EUpdateFrequencyCategory::Dynamic : EUpdateFrequencyCategory::Static);
1843     Записывает в NewPrimitiveState.Payload значение CellIndex
1845     Выходит из ближайшего цикла или switch — break;
1846   Ветка FPrimitiveState::Precomputed
1848     Вызывает check(InstanceSceneDataBuffers)
1849     Вызывает SC_SCOPED_NAMED_EVENT_DETAIL(SceneCulling_Post_AddInstances_Precomputed, FColor::Emerald)
1850     Объявляет — TSharedPtr<FInstanceSceneDataImmutable, ESPMode::ThreadSafe> InstanceSceneDataImmutable = InstanceSceneDataBuffers->GetImmutable();
1851     Вызывает AddPrecomputed(NewPrimitiveState, PersistentId, InstanceDataOffset, MoveTemp(InstanceSceneDataImmutable))
1853     Выходит из ближайшего цикла или switch — break;
1854   Ветка FPrimitiveState::UnCullable
1856     Вызывает SceneCulling.UnCullablePrimitives.Add(PersistentId)
1858     Выходит из ближайшего цикла или switch — break;
1859   Ветка FPrimitiveState::Dynamic
1861     Вызывает check(InstanceSceneDataBuffers)
1863     Вызывает SC_SCOPED_NAMED_EVENT_DETAIL(SceneCulling_Post_AddInstances_Dynamic, FColor::Emerald)
1864     Записывает в NewPrimitiveState.Payload значение AddCachedOrDynamic<EUpdateFrequencyCategory::Dynamic>(InstanceSceneDataBuffers, AllocateCacheEntry(), InstanceDataFlags.bHasPerInstanceLocalBounds, InstanceDataOffset, NumInstances)
1866     Выходит из ближайшего цикла или switch — break;
1867   Ветка FPrimitiveState::Cached
1869     Вызывает check(InstanceSceneDataBuffers)
1871     Вызывает SC_SCOPED_NAMED_EVENT_DETAIL(SceneCulling_Post_AddInstances_Cached, FColor::Emerald)
1872     Записывает в NewPrimitiveState.Payload значение AddCachedOrDynamic<EUpdateFrequencyCategory::Static>(InstanceSceneDataBuffers, AllocateCacheEntry(), InstanceDataFlags.bHasPerInstanceLocalBounds, InstanceDataOffset, NumInstances)
1874     Выходит из ближайшего цикла или switch — break;
1875 Операция — ;
1877 Вызывает check(NewPrimitiveState.NumInstances > 0 || NewPrimitiveState.State == FPrimitiveState::Unknown || NewPrimitiveState.State == FPrimitiveState::UnCullable)
1878 Записывает в PrimitiveStates[PersistentId.Index] значение NewPrimitiveState
1879 Вызывает BUILDER_LOG("PrimitiveState-end: %s", *NewPrimitiveState.ToString())
```

<a id="sym-1541099"></a>

## FSceneCullingBuilder::MarkCellForRemove

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1882 · function

```
void FSceneCullingBuilder::MarkCellForRemove(int32 CellIndex,int32 NumInstances,EUpdateFrequencyCategory::EType UpdateFrequencyCategory)
```

AST · строки 1882–1902

```
1884 Вызывает BUILDER_LOG("MarkCellForRemove: %d, %d, %s", CellIndex, NumInstances, ToString(UpdateFrequencyCategory))
1885 Объявляет — FTempCell &TempCell = GetOrAddTempCell(CellIndex);
1887 Вызывает check(IsValidCell(TempCell.PrevCellHeader))
1889 Обновляет TempCell.RemovedInstanceCount[UpdateFrequencyCategory] операцией += с NumInstances
1890 Записывает в TempCell.bAnyChange[UpdateFrequencyCategory] значение true
1892 Ветка препроцессора — #if SC_ENABLE_DETAILED_BUILDER_STATS
1893   Если (UpdateFrequencyCategory == EUpdateFrequencyCategory::Dynamic )
1895     Обновляет SceneCulling.NumDynamicInstances операцией -= с NumInstances
1897   Иначе
1899     Обновляет SceneCulling.NumStaticInstances операцией -= с NumInstances
```

<a id="sym-1541100"></a>

## FSceneCullingBuilder::MarkForRemove

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1904 · function

```
void FSceneCullingBuilder::MarkForRemove(int32 CellIndex,int32 InstanceDataOffset,int32 NumInstances,EUpdateFrequencyCategory::EType UpdateFrequencyCategory)
```

AST · строки 1904–1909

```
1906 Вызывает BUILDER_LOG("MarkForRemove: %d, %d, %d, %s", CellIndex, InstanceDataOffset, NumInstances, ToString(UpdateFrequencyCategory))
1907 Вызывает RemovedInstanceFlags.SetRange(InstanceDataOffset, NumInstances, true)
1908 Вызывает MarkCellForRemove(CellIndex, NumInstances, UpdateFrequencyCategory)
```

<a id="sym-1541101"></a>

## FSceneCullingBuilder::MarkCellBoundsDirty

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1911 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::MarkCellBoundsDirty(int32 CellIndex,bool bStaticChanged,bool bDynamicChanged)
```

AST · строки 1911–1922

```
1913 Если (ExplicitBoundsMode == EExplicitBoundsUpdateMode::Incremental)
1915   Если (!(DirtyCellBoundsMaskStatic[CellIndex] || DirtyCellBoundsMaskDynamic[CellIndex]))
1917     Вызывает DirtyCellBoundsIndices.Add(CellIndex)
1919   Записывает в DirtyCellBoundsMaskStatic[CellIndex] значение bStaticChanged
1920   Записывает в DirtyCellBoundsMaskDynamic[CellIndex] значение bDynamicChanged
```

<a id="sym-1541102"></a>

## FSceneCullingBuilder::MarkCellBoundsDirty

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1924 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::MarkCellBoundsDirty(int32 CellIndex,EUpdateFrequencyCategory::EType UpdateFrequencyCategory)
```

Передаёт управление MarkCellBoundsDirty с аргументами CellIndex, UpdateFrequencyCategory == EUpdateFrequencyCategory::Static, UpdateFrequencyCategory == EUpdateFrequencyCategory::Dynamic. Сам вызов записан как отдельная инструкция.

AST · строки 1924–1927

```
1926 Вызывает MarkCellBoundsDirty(CellIndex, UpdateFrequencyCategory == EUpdateFrequencyCategory::Static, UpdateFrequencyCategory == EUpdateFrequencyCategory::Dynamic)
```

<a id="sym-1541103"></a>

## FSceneCullingBuilder::RemovePrecomputed

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1929 · function

```
void FSceneCullingBuilder::RemovePrecomputed(FSceneCulling::FPrimitiveState & PrimitiveState,FPersistentPrimitiveIndex PersistentPrimitiveId)
```

AST · строки 1929–1942

```
1931 Вызывает BUILDER_LOG("FPrimitiveState::Precomputed")
1932 Вызывает check(PrimitiveState.InstanceSceneDataImmutable)
1934 Вызывает BUILDER_LOG_LIST("RemovePrecomputed")
1935 Вызывает ProcessPrecomputed(PrimitiveState.InstanceSceneDataImmutable->GetCompressedInstanceSpatialHashes(), 0/*unused*/, SceneCulling.SpatialHash.GetFirstLevel(), [&](const RenderingSpatialHash::FLocation64& CurrentLoc, int32 /*InstanceDataOffsetCurrent*/, int32 NumInstances) { int32 CellIndex = GetCellIndex(CurrentLoc); BUILDER_LOG_LIST_APPEND("(%d, %d)", CellIndex, NumInstances); MarkCellForRemove(CellIndex, NumInstances, EUpdateFrequencyCategory::Static); })
```

<a id="sym-1541104"></a>

## FSceneCullingBuilder::RemovePrecomputed::__anon421078a00302

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1937 · function

```
FSceneCullingBuilder::RemovePrecomputed::__anon421078a00302(const RenderingSpatialHash::FLocation64& CurrentLoc, int32 , int32 NumInstances)
```

Лямбда AST · строки 1937–1941

```
1936 Захват лямбды — [&]
1938 Объявляет — int32 CellIndex = GetCellIndex(CurrentLoc);
1939 Вызывает BUILDER_LOG_LIST_APPEND("(%d, %d)", CellIndex, NumInstances)
1940 Вызывает MarkCellForRemove(CellIndex, NumInstances, EUpdateFrequencyCategory::Static)
```

<a id="sym-1541105"></a>

## FSceneCullingBuilder::MarkInstancesForRemoval

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 1944 · function

```
void FSceneCullingBuilder::MarkInstancesForRemoval(FPersistentPrimitiveIndex PersistentPrimitiveIndex,FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

AST · строки 1944–2002

```
1947 Объявляет — FSceneCulling::FPrimitiveState PrimitiveState = MoveTemp(SceneCulling.PrimitiveStates[PersistentPrimitiveIndex.Index]);
1948 Записывает в SceneCulling.PrimitiveStates[PersistentPrimitiveIndex.Index] значение FPrimitiveState()
1949 Вызывает BUILDER_LOG_SCOPE("MarkInstancesForRemoval: %d %s", PersistentPrimitiveIndex.Index, *PrimitiveState.ToString())
1950 Вызывает check(PrimitiveState.NumInstances > 0 || PrimitiveState.State == FPrimitiveState::Unknown || PrimitiveState.State == FPrimitiveState::UnCullable)
1953 Если (PrimitiveState.State == FPrimitiveState::Unknown)
1955   Завершает вызов без значения
1958 Если (PrimitiveState.State == FPrimitiveState::UnCullable)
1961   Вызывает SceneCulling.UnCullablePrimitives.Remove(PersistentPrimitiveIndex)
1962   Завершает вызов без значения
1965 Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_RemovedInstanceCount, PrimitiveState.NumInstances)
1969 Вызывает RemovedInstanceFlags.SetRange(PrimitiveState.InstanceDataOffset, PrimitiveState.NumInstances, true)
1970 Вызывает BUILDER_LOG("RemovedInstanceFlags: %d, %d", PrimitiveState.InstanceDataOffset, PrimitiveState.NumInstances)
1973 Если (PrimitiveState.State == FPrimitiveState::SingleCell)
1975   Объявляет — int32 CellIndex = PrimitiveState.Payload;
1976   Вызывает MarkCellForRemove(CellIndex, PrimitiveState.NumInstances, PrimitiveState.bDynamic ? EUpdateFrequencyCategory::Dynamic : EUpdateFrequencyCategory::Static)
1978 Иначе
1978   Если (PrimitiveState.State == FPrimitiveState::Precomputed)
1980     Вызывает RemovePrecomputed(PrimitiveState, PersistentPrimitiveIndex)
1982   Иначе
1982     Если (PrimitiveState.State == FPrimitiveState::Cached || PrimitiveState.State == FPrimitiveState::Dynamic)
1984       Объявляет — int32 CacheIndex = PrimitiveState.Payload;
1985       Объявляет — const FCellIndexCacheEntry &CellIndexCacheEntry = GetCacheEntry(CacheIndex);
1987       Вызывает BUILDER_LOG_LIST("MarkForRemove(%d):", CellIndexCacheEntry.Items.Num())
1988       Цикл — for (int32 ItemIndex = 0; ItemIndex < CellIndexCacheEntry.Items.Num(); ++ItemIndex)
1990         Объявляет — FCellIndexCacheEntry::FItem Item = CellIndexCacheEntry.LoadAndStepItem(ItemIndex);
1991         Вызывает BUILDER_LOG_LIST_APPEND("(%d, %d)", Item.CellIndex, Item.NumInstances)
1992         Вызывает MarkCellForRemove(Item.CellIndex, Item.NumInstances, (PrimitiveState.State == FPrimitiveState::Dynamic) ? EUpdateFrequencyCategory::Dynamic : EUpdateFrequencyCategory::Static)
1995       Вызывает FreeCacheEntry(CacheIndex)
1997     Иначе
1999       Вызывает check(false)
2001 Вызывает BUILDER_LOG("PrimitiveState-end: %s", *PrimitiveState.ToString())
```

<a id="sym-1541106"></a>

## FSceneCullingBuilder::UpdateProcessDynamicInstances

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2005 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::UpdateProcessDynamicInstances(HashLocationComputerType & HashLocationComputer,int32 InstanceDataOffset,int32 NumInstances,int32 PrevNumInstances,FSceneCulling::FCellIndexCacheEntry & CellIndexCacheEntry)
```

AST · строки 2005–2033

```
2007 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
2009   Объявляет — const int32 InstanceId = InstanceDataOffset + InstanceIndex;
2010   Объявляет — FSceneCulling::FLocation64 InstanceCellLoc = ClampCellLoc(HashLocationComputer.CalcLoc(InstanceIndex));
2012   Объявляет — bool bNeedAdd = InstanceIndex >= PrevNumInstances;
2013   Если (!bNeedAdd)
2015     Объявляет — int32 PrevCellIndex = CellIndexCacheEntry.LoadAndStepItem(InstanceIndex).CellIndex;
2016     Объявляет — FSceneCulling::FLocation64 PrevCellLoc = SceneCulling.GetCellLoc(PrevCellIndex);
2017     Если (PrevCellLoc != InstanceCellLoc)
2019       Вызывает MarkForRemove(PrevCellIndex, InstanceId, 1, EUpdateFrequencyCategory::Dynamic)
2020       Записывает в bNeedAdd значение true
2022     Иначе
2024       Вызывает MarkCellBoundsDirty(PrevCellIndex, EUpdateFrequencyCategory::Dynamic)
2027   Если (bNeedAdd)
2029     Объявляет — int32 CellIndex = AddToCell(InstanceCellLoc, InstanceId, EUpdateFrequencyCategory::Dynamic);
2030     Вызывает CellIndexCacheEntry.Set(InstanceIndex, CellIndex)
```

<a id="sym-1541107"></a>

## FSceneCullingBuilder::UpdateInstances

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2037 · function

```
SC_FORCEINLINE void FSceneCullingBuilder::UpdateInstances(FPersistentPrimitiveIndex PersistentPrimitiveIndex,FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

AST · строки 2037–2242

```
2039 Объявляет — FSceneCulling::FPrimitiveState PrevPrimitiveState = SceneCulling.PrimitiveStates[PersistentPrimitiveIndex.Index];
2040 Вызывает BUILDER_LOG_SCOPE("UpdateInstances: %d [%s]", PersistentPrimitiveIndex.Index, *PrevPrimitiveState.ToString())
2041 Вызывает check(PrevPrimitiveState.NumInstances > 0 || PrevPrimitiveState.State == FPrimitiveState::Unknown || PrevPrimitiveState.State == FPrimitiveState::UnCullable)
2043 Объявляет — const int32 InstanceDataOffset = PrimitiveSceneInfo->GetInstanceSceneDataOffset();
2044 Объявляет — const int32 NumInstances = PrimitiveSceneInfo->GetNumInstanceSceneDataEntries();
2046 Обновляет TotalUpdatedInstances операцией += с NumInstances
2049 Если (PrevPrimitiveState.State == FPrimitiveState::UnCullable)
2051   Записывает в PrevPrimitiveState.InstanceDataOffset значение InstanceDataOffset
2052   Записывает в PrevPrimitiveState.NumInstances значение NumInstances
2053   Записывает в SceneCulling.PrimitiveStates[PersistentPrimitiveIndex.Index] значение PrevPrimitiveState
2054   Завершает вызов без значения
2057 Объявляет — int32 PrimitiveIndex = PrimitiveSceneInfo->GetIndex();
2058 Объявляет — const FPrimitiveBounds& Bounds = SceneCulling.Scene.PrimitiveBounds[PrimitiveIndex];
2059 Объявляет — FPrimitiveSceneProxy* SceneProxy = PrimitiveSceneInfo->Proxy;
2060 Объявляет — const FInstanceSceneDataBuffers *InstanceSceneDataBuffers = GetInstanceSceneDataBuffers(PrimitiveSceneInfo);
2061 Вызывает check((NumInstances == 1 && InstanceSceneDataBuffers == nullptr) || (InstanceSceneDataBuffers != nullptr && InstanceSceneDataBuffers->GetNumInstances() == NumInstances))
2062 Объявляет — const FInstanceDataFlags InstanceDataFlags = InstanceSceneDataBuffers ? InstanceSceneDataBuffers->GetFlags() : FInstanceDataFlags();
2064 Объявляет — FPrimitiveState NewPrimitiveState = ComputePrimitiveState(Bounds, PrimitiveSceneInfo, NumInstances, InstanceDataOffset, SceneProxy, InstanceDataFlags, PrevPrimitiveState);
2065 Объявляет — const bool bStateChanged = NewPrimitiveState.State != PrevPrimitiveState.State;
2066 Объявляет — const bool bInstanceDataOffsetChanged = PrevPrimitiveState.InstanceDataOffset != NewPrimitiveState.InstanceDataOffset;
2067 Объявляет — const bool bInstanceCountChanged = PrevPrimitiveState.NumInstances != NewPrimitiveState.NumInstances;
2069 Объявляет — const FMatrix& PrimitiveToWorld = SceneCulling.Scene.PrimitiveTransforms[PrimitiveIndex];
2071 Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_UpdatedInstanceCount, NumInstances)
2074 Объявляет — bool bNeedsAdd = PrevPrimitiveState.State == FPrimitiveState::Unknown && bStateChanged;
2077 Если (PrevPrimitiveState.State == FPrimitiveState::SingleCell)
2079   Вызывает SC_SCOPED_NAMED_EVENT_DETAIL(SceneCulling_Post_UpdateInstances_SingleCell, FColor::Blue)
2081   Объявляет — int32 PrevCellIndex = PrevPrimitiveState.Payload;
2083   Если (bStateChanged)
2085     Вызывает MarkForRemove(PrevCellIndex, PrevPrimitiveState.InstanceDataOffset, PrevPrimitiveState.NumInstances, PrevPrimitiveState.bDynamic ? EUpdateFrequencyCategory::Dynamic : EUpdateFrequencyCategory::Static)
2086     Записывает в bNeedsAdd значение true
2088   Иначе
2091     Объявляет — FSpatialHash::FLocation64 PrimitiveCellLoc = SpatialHash.CalcLevelAndLocation(Bounds.BoxSphereBounds);
2092     Объявляет — FSpatialHash::FLocation64 PrevCellLoc = SceneCulling.GetCellLoc(PrevCellIndex);
2095     Если (bInstanceCountChanged || bInstanceDataOffsetChanged || PrevPrimitiveState.bDynamic != NewPrimitiveState.bDynamic || PrevCellLoc != PrimitiveCellLoc)
2098       Вызывает MarkForRemove(PrevCellIndex, PrevPrimitiveState.InstanceDataOffset, PrevPrimitiveState.NumInstances, PrevPrimitiveState.bDynamic ? EUpdateFrequencyCategory::Dynamic : EUpdateFrequencyCategory::Static)
2101       Объявляет — int32 CellIndex = AddRange(PrimitiveCellLoc, NewPrimitiveState.InstanceDataOffset, NewPrimitiveState.NumInstances, NewPrimitiveState.bDynamic ? EUpdateFrequencyCategory::Dynamic : EUpdateFrequencyCategory::Static);
2102       Записывает в NewPrimitiveState.Payload значение CellIndex
2104     Иначе
2107       Записывает в NewPrimitiveState.Payload значение PrevCellIndex
2108       Вызывает MarkCellBoundsDirty(PrevCellIndex, PrevPrimitiveState.bDynamic ? EUpdateFrequencyCategory::Dynamic : EUpdateFrequencyCategory::Static)
2112 Иначе
2112   Если (NewPrimitiveState.State == FPrimitiveState::Dynamic && !bStateChanged && !bInstanceDataOffsetChanged)
2114     Вызывает SC_SCOPED_NAMED_EVENT_DETAIL(SceneCulling_Post_UpdateInstances_DynamicUpdate, FColor::Red)
2115     Вызывает check(InstanceSceneDataBuffers != nullptr)
2116     Вызывает check(PrevPrimitiveState.bDynamic)
2120     Объявляет — FCellIndexCacheEntry &CellIndexCacheEntry = GetCacheEntry(PrevPrimitiveState.Payload);
2122     Записывает в NewPrimitiveState.Payload значение PrevPrimitiveState.Payload
2123     Вызывает check(CellIndexCacheEntry.bSingleInstanceOnly)
2125     Цикл — for (int32 ItemIndex = NumInstances; ItemIndex < CellIndexCacheEntry.Items.Num(); ++ItemIndex)
2127       Объявляет — FCellIndexCacheEntry::FItem Item = CellIndexCacheEntry.LoadAndStepItem(ItemIndex);
2128       Вызывает check(Item.NumInstances == 1)
2130       Вызывает MarkForRemove(Item.CellIndex, PrevPrimitiveState.InstanceDataOffset + ItemIndex, 1, EUpdateFrequencyCategory::Dynamic)
2133     Обновляет SceneCulling.TotalCellIndexCacheItems операцией -= с CellIndexCacheEntry.Items.Num()
2135     Вызывает CellIndexCacheEntry.Items.SetNumZeroed(NumInstances, EAllowShrinking::No)
2136     Обновляет SceneCulling.TotalCellIndexCacheItems операцией += с CellIndexCacheEntry.Items.Num()
2137     Если (InstanceDataFlags.bHasPerInstanceLocalBounds)
2139       Объявляет — FHashLocationComputerFromBounds<FBoundsTransformerUniqueBounds> HashLocationComputer(*InstanceSceneDataBuffers, SpatialHash);
2140       Вызывает UpdateProcessDynamicInstances(HashLocationComputer, InstanceDataOffset, NumInstances, PrevPrimitiveState.NumInstances, CellIndexCacheEntry)
2142     Иначе
2144       Объявляет — FHashLocationComputerFromBounds<FBoundsTransformerSharedBounds> HashLocationComputer(*InstanceSceneDataBuffers, SpatialHash);
2145       Вызывает UpdateProcessDynamicInstances(HashLocationComputer, InstanceDataOffset, NumInstances, PrevPrimitiveState.NumInstances, CellIndexCacheEntry)
2148   Иначе
2148     Если (PrevPrimitiveState.State == FPrimitiveState::Precomputed)
2150       Вызывает SC_SCOPED_NAMED_EVENT_DETAIL(SceneCulling_Post_UpdateInstances_Precomputed, FColor::Emerald)
2151       Вызывает BUILDER_LOG("FPrimitiveState::Precomputed")
2153       Вызывает RemovedInstanceFlags.SetRange(PrevPrimitiveState.InstanceDataOffset, PrevPrimitiveState.NumInstances, true)
2154       Вызывает BUILDER_LOG("RemovedInstanceFlags: %d, %d", PrevPrimitiveState.InstanceDataOffset, PrevPrimitiveState.NumInstances)
2156       Вызывает RemovePrecomputed(PrevPrimitiveState, PersistentPrimitiveIndex)
2158       Записывает в bNeedsAdd значение true
2161     Иначе
2161       Если (PrevPrimitiveState.State != FPrimitiveState::Unknown)
2163         Вызывает SC_SCOPED_NAMED_EVENT_DETAIL_TCHAR(PrevPrimitiveState.State == FPrimitiveState::Cached ? TEXT("SceneCulling_Post_UpdateInstances_ReAddCached") : (InstanceDataOffset != PrevPrimitiveState.InstanceDataOffset ? TEXT("SceneCulling_Post_UpdateInstances_Dynamic_Offset") : TEXT("SceneCulling_Post_UpdateInstances_Dynamic_Other")), FColor::Emerald)
2165         Вызывает check(PrevPrimitiveState.State == FPrimitiveState::Cached || (PrevPrimitiveState.State == FPrimitiveState::Dynamic && (InstanceDataOffset != PrevPrimitiveState.InstanceDataOffset || bStateChanged)))
2166         Объявляет — FCellIndexCacheEntry &CellIndexCacheEntry = GetCacheEntry(PrevPrimitiveState.Payload);
2168         Вызывает RemovedInstanceFlags.SetRange(PrevPrimitiveState.InstanceDataOffset, PrevPrimitiveState.NumInstances, true)
2169         Вызывает BUILDER_LOG("RemovedInstanceFlags: %d, %d", PrevPrimitiveState.InstanceDataOffset, PrevPrimitiveState.NumInstances)
2170         Цикл — for (int32 ItemIndex = 0; ItemIndex < CellIndexCacheEntry.Items.Num(); ++ItemIndex)
2172           Объявляет — FCellIndexCacheEntry::FItem Item = CellIndexCacheEntry.LoadAndStepItem(ItemIndex);
2173           Вызывает MarkCellForRemove(Item.CellIndex, Item.NumInstances, PrevPrimitiveState.bDynamic ? EUpdateFrequencyCategory::Dynamic : EUpdateFrequencyCategory::Static)
2177         Обновляет SceneCulling.TotalCellIndexCacheItems операцией -= с CellIndexCacheEntry.Items.Num()
2180         Если (NewPrimitiveState.IsCachedState())
2182           Вызывает CellIndexCacheEntry.Reset()
2184         Иначе
2187           Вызывает FreeCacheEntry(PrevPrimitiveState.Payload)
2190         Записывает в bNeedsAdd значение true
2194 Если (bNeedsAdd)
2196   Вызывает SC_SCOPED_NAMED_EVENT_DETAIL(SceneCulling_Post_UpdateInstances_ReAdd, FColor::Emerald)
2198   Выбор ветви — switch(NewPrimitiveState.State)
2200     Ветка FPrimitiveState::Unknown
2201       Выходит из ближайшего цикла или switch — break;
2202     Ветка FPrimitiveState::SingleCell
2204       Объявляет — FSceneCulling::FLocation64 PrimitiveCellLoc = SpatialHash.CalcLevelAndLocation(Bounds.BoxSphereBounds);
2205       Объявляет — int32 CellIndex = AddRange(PrimitiveCellLoc, InstanceDataOffset, NumInstances, NewPrimitiveState.bDynamic ? EUpdateFrequencyCategory::Dynamic : EUpdateFrequencyCategory::Static);
2206       Записывает в NewPrimitiveState.Payload значение CellIndex
2208       Выходит из ближайшего цикла или switch — break;
2209     Ветка FPrimitiveState::Precomputed
2211       Вызывает check(InstanceSceneDataBuffers)
2212       Вызывает SC_SCOPED_NAMED_EVENT_DETAIL(SceneCulling_Post_AddInstances_Precomputed, FColor::Emerald)
2213       Объявляет — TSharedPtr<FInstanceSceneDataImmutable, ESPMode::ThreadSafe> InstanceSceneDataImmutable = InstanceSceneDataBuffers->GetImmutable();
2214       Вызывает AddPrecomputed(NewPrimitiveState, PersistentPrimitiveIndex, InstanceDataOffset, MoveTemp(InstanceSceneDataImmutable))
2216       Выходит из ближайшего цикла или switch — break;
2217     Ветка FPrimitiveState::UnCullable
2219       Вызывает SceneCulling.UnCullablePrimitives.Add(PersistentPrimitiveIndex)
2221       Выходит из ближайшего цикла или switch — break;
2222     Ветка FPrimitiveState::Dynamic
2224       Вызывает check(NewPrimitiveState.IsCachedState())
2225       Записывает в NewPrimitiveState.Payload значение AddCachedOrDynamic<EUpdateFrequencyCategory::Dynamic>(InstanceSceneDataBuffers, PrevPrimitiveState.IsCachedState() ? PrevPrimitiveState.Payload : AllocateCacheEntry(), InstanceDataFlags.bHasPerInstanceLocalBounds, InstanceDataOffset, NumInstances)
2227       Выходит из ближайшего цикла или switch — break;
2228     Ветка FPrimitiveState::Cached
2230       Вызывает check(NewPrimitiveState.IsCachedState())
2231       Записывает в NewPrimitiveState.Payload значение AddCachedOrDynamic<EUpdateFrequencyCategory::Static>(InstanceSceneDataBuffers, PrevPrimitiveState.IsCachedState() ? PrevPrimitiveState.Payload : AllocateCacheEntry(), InstanceDataFlags.bHasPerInstanceLocalBounds, InstanceDataOffset, NumInstances)
2233       Выходит из ближайшего цикла или switch — break;
2234   Операция — ;
2237 Вызывает check(NewPrimitiveState.NumInstances > 0 || NewPrimitiveState.State == FPrimitiveState::Unknown || NewPrimitiveState.State == FPrimitiveState::UnCullable)
2239 Вызывает BUILDER_LOG("PrimitiveState-end: %s", *NewPrimitiveState.ToString())
2241 Записывает в SceneCulling.PrimitiveStates[PersistentPrimitiveIndex.Index] значение MoveTemp(NewPrimitiveState)
```

<a id="sym-1541108"></a>

## FSceneCullingBuilder::IsMarkedForRemove

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2244 · function

```
bool FSceneCullingBuilder::IsMarkedForRemove(uint32 InstanceId)
```

Возвращает результат индексирования RemovedInstanceFlags значением InstanceId. Проверка допустимости индекса внутри оператора [] зависит от типа RemovedInstanceFlags.

AST · строки 2244–2247

```
2246 Возвращает RemovedInstanceFlags[InstanceId]
```

<a id="sym-1541109"></a>

## FSceneCullingBuilder::PublishStats

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2249 · function

```
void FSceneCullingBuilder::PublishStats()
```

AST · строки 2249–2263

```
2251 Ветка препроцессора — #if SC_ENABLE_DETAILED_BUILDER_STATS
2252   Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_RangeCount, Stats.RangeCount)
2253   Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_CompRangeCount, Stats.CompRangeCount)
2254   Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_CopiedIdCount, Stats.CopiedIdCount)
2255   Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_VisitedIdCount, Stats.VisitedIdCount)
2256   Записывает в Stats значение FStats()
2258 Вызывает CSV_CUSTOM_STAT(SceneCulling, NumUpdatedInstances, TotalUpdatedInstances, ECsvCustomStatOp::Accumulate)
2259 Вызывает CSV_CUSTOM_STAT(SceneCulling, NumAddedInstances, TotalAddedInstances, ECsvCustomStatOp::Accumulate)
2260 Вызывает CSV_CUSTOM_STAT(SceneCulling, NumRemovedInstances, TotalRemovedInstances, ECsvCustomStatOp::Accumulate)
2262 Вызывает SceneCulling.PublishStats()
```

<a id="sym-1541110"></a>

## FSceneCullingBuilder::UploadToGPU

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2265 · function

```
void FSceneCullingBuilder::UploadToGPU(FRDGBuilder & GraphBuilder)
```

AST с фрагментами · строки 2265–2392

```
2268 Если (!UseSceneCulling(SceneCulling.Scene.GetShaderPlatform()))
2270   Завершает вызов без значения
2273 Вызывает BUILDER_LOG("UploadToGPU %d", ItemChunkUploader.GetNumScatters())
2275 Объявляет — bool bValidToCapture = CellHeaderUploader.GetNumScatters() > 0;
2276 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2277   Объявляет — RenderCaptureInterface::FScopedCapture RenderCapture(bValidToCapture && GCaptureNextSceneCullingUpdate-- == 0, GraphBuilder, TEXT("SceneCulling.UploadToGPU"));
2279   Записывает в GCaptureNextSceneCullingUpdate значение FMath::Max(-1, GCaptureNextSceneCullingUpdate)
2282 Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_UploadedChunks, ItemChunkUploader.GetNumScatters())
2283 Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_UploadedCells, CellHeaderUploader.GetNumScatters())
2284 Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_UploadedItems, ItemChunkDataUploader.GetNumScatters())
2285 Вызывает INC_DWORD_STAT_BY(STAT_SceneCulling_UploadedBlocks, BlockDataUploader.GetNumScatters())
2287 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
2290 Объявляет — FRDGBuffer* CellBlockDataRDG = BlockDataUploader.ResizeAndUploadTo(GraphBuilder, SceneCulling.CellBlockDataBuffer, SceneCulling.CellBlockData.Num());
2291 Объявляет — FBufferScatterUploader::FScatterInfo UpdatedCellScatterInfo;
2292 Объявляет — FRDGBuffer* CellHeadersRDG = CellHeaderUploader.ResizeAndUploadTo(GraphBuilder, SceneCulling.CellHeadersBuffer, SceneCulling.CellHeaders.Num(), UpdatedCellScatterInfo);
2293 Объявляет — FRDGBuffer* InstanceIdsRDG = ItemChunkDataUploader.ResizeAndUploadTo(GraphBuilder, SceneCulling.InstanceIdsBuffer, SceneCulling.PackedCellData.Num());
2294 Объявляет — FRDGBuffer* ItemChunksRDG = ItemChunkUploader.ResizeAndUploadTo(GraphBuilder, SceneCulling.ItemChunksBuffer, SceneCulling.PackedCellChunkData.Num());
2297 Объявляет — FRDGBufferRef UsedChunkIdMaskRDG = CreateStructuredBuffer( GraphBuilder, TEXT("SceneCulling.UsedChunkIdMask"), sizeof(uint32), FMath::Max(1, FMath::DivideAndRoundUp(SceneCulling.UsedChunkIdMask.Num(), 32)), SceneCulling.UsedChunkIdMask.GetData(), FMath::DivideAndRoundUp(SceneCulling.UsedChunkIdMask.Num(), 8) // Size in bytes of initial data );
2305 Записывает в SceneCulling.UsedChunkIdMaskBuffer значение GraphBuilder.ConvertToExternalBuffer(UsedChunkIdMaskRDG)
2308 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "SceneCulling_ComputeExplicitChunkBounds")
2309 Вызывает check(ExplicitBoundsMode != EExplicitBoundsUpdateMode::Disabled)
2311 Объявляет — FRDGBuffer* ExplicitChunkBoundsBufferRDG = nullptr;
2313 Записывает в ExplicitChunkBoundsBufferRDG значение SceneCulling.ExplicitChunkBoundsBuffer.ResizeBufferIfNeeded(GraphBuilder, SceneCulling.CellChunkIdAllocator.GetMaxSize())
2314 Объявляет — FRDGBuffer* ExplicitChunkCellIdsRDG = SceneCulling.ExplicitChunkCellIdsBuffer.ResizeBufferIfNeeded(GraphBuilder, SceneCulling.CellChunkIdAllocator.GetMaxSize());
2316 Если (!DirtyChunkBoundsData.IsEmpty())
2318   Объявляет — FComputeExplicitChunkBounds_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FComputeExplicitChunkBounds_CS::FParameters>();
2319   Записывает в PassParameters->GPUSceneParameters значение SceneCulling.Scene.GPUScene.GetShaderParameters(GraphBuilder)
2320   Записывает в PassParameters->NumCellsPerBlockLog2 значение FSpatialHash::NumCellsPerBlockLog2
2321   Записывает в PassParameters->CellBlockDimLog2 значение FSpatialHash::CellBlockDimLog2
2322   Записывает в PassParameters->LocalCellCoordMask значение (1U << FSpatialHash::CellBlockDimLog2) - 1U
2323   Записывает в PassParameters->FirstLevel значение SceneCulling.SpatialHash.GetFirstLevel()
2324   Записывает в PassParameters->InstanceHierarchyCellBlockData значение GraphBuilder.CreateSRV(CellBlockDataRDG)
2325   Записывает в PassParameters->InstanceHierarchyCellHeaders значение GraphBuilder.CreateSRV(CellHeadersRDG)
2326   Записывает в PassParameters->InstanceIds значение GraphBuilder.CreateSRV(InstanceIdsRDG)
2327   Записывает в PassParameters->InstanceHierarchyItemChunks значение GraphBuilder.CreateSRV(ItemChunksRDG)
2328   Объявляет — int32 DirtyChunkCount = DirtyChunkBoundsData.Num();
2330   Записывает в PassParameters->DirtyChunkBoundsData значение GraphBuilder.CreateSRV(CreateStructuredBuffer(GraphBuilder, TEXT("SceneCulling.DirtyChunkBoundsData"), MoveTemp(DirtyChunkBoundsData)))
2331   Записывает в PassParameters->DirtyChunkCount значение DirtyChunkCount
2332   Записывает в PassParameters->OutExplicitChunkBoundsBuffer значение GraphBuilder.CreateUAV(ExplicitChunkBoundsBufferRDG)
2333   Записывает в PassParameters->OutExplicitChunkCellIdsBuffer значение GraphBuilder.CreateUAV(ExplicitChunkCellIdsRDG)
2335   Объявляет — auto ComputeShader = GetGlobalShaderMap(SceneCulling.Scene.GetShaderPlatform())->GetShader<FComputeExplicitChunkBounds_CS>();
2337   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ComputeExplicitChunkBounds"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(DirtyChunkCount) )
2348 Ветка препроцессора — #if SC_ENABLE_GPU_DATA_VALIDATION
2349   Если (CVarValidateGPUData.GetValueOnRenderThread() != 0)
2351     Вызывает SceneCulling.CellBlockDataBuffer.ValidateGPUData(GraphBuilder, TConstArrayView<FCellBlockData>(SceneCulling.CellBlockData), [this](int32 Index, const FCellBlockData& HostValue, const FCellBlockData &GPUValue) { check(GPUValue.LevelCellSize == HostValue.LevelCellSize); check(GPUValue.WorldPos.GetVector3d() == HostValue.WorldPos.GetVector3d()); check(GPUValue.Pad == HostValue.Pad); check(GPUValue.Pad == 0xDeafBead); })
2360     Объявляет — TBitArray<> FreeChunkBits(false, SceneCulling.PackedCellData.Num() / INSTANCE_HIERARCHY_MAX_CHUNK_SIZE);
2361     Перебор — for (int32 ChunkId : SceneCulling.FreeChunks)
2363       Записывает в FreeChunkBits[ChunkId] значение true
2365     Вызывает SceneCulling.InstanceIdsBuffer.ValidateGPUData(GraphBuilder, TConstArrayView<const uint32>(SceneCulling.PackedCellData), [this, FreeChunkBits = MoveTemp(FreeChunkBits)](int32 Index, int32 HostValue, int32 GPUValue) { if (!ensure(GPUValue == HostValue || FreeChunkBits[Index / INSTANCE_HIERARCHY_MAX_CHUNK_SIZE])) { UE_LOGF(LogTemp, Error, "PackedCellData[%d] != InstanceIdsBuffer[%d], %d, %d", Index, Index, HostValue, GPUValue); } })
2374     Вызывает SceneCulling.CellHeadersBuffer.ValidateGPUData(GraphBuilder, TConstArrayView<FPackedCellHeader>(SceneCulling.CellHeaders), [this](int32 Index, const FPackedCellHeader &HostValue, const FPackedCellHeader &GPUValue) { // We don't upload unreferenced cells, so they can be just garbage on the GPU. // In the future (if we start doing GPU-side traversal that might need to change). if (IsValidCell(HostValue)) { check(GPUValue.Packed0 == HostValue.Packed0); check(GPUValue.Packed1 == HostValue.Packed1); } })
2385     Вызывает SceneCulling.ItemChunksBuffer.ValidateGPUData(GraphBuilder, TConstArrayView<const uint32>(SceneCulling.PackedCellChunkData), [this](int32 Index, int32 HostValue, int32 GPUValue) { check(GPUValue == HostValue); })
```

<a id="sym-1541111"></a>

## FSceneCullingBuilder::UploadToGPU::__anon421078a00402

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2353 · function

```
FSceneCullingBuilder::UploadToGPU::__anon421078a00402(int32 Index, const FCellBlockData& HostValue, const FCellBlockData &GPUValue)
```

Лямбда AST · строки 2353–2358

```
2352 Захват лямбды — [this]
2354 Вызывает check(GPUValue.LevelCellSize == HostValue.LevelCellSize)
2355 Вызывает check(GPUValue.WorldPos.GetVector3d() == HostValue.WorldPos.GetVector3d())
2356 Вызывает check(GPUValue.Pad == HostValue.Pad)
2357 Вызывает check(GPUValue.Pad == 0xDeafBead)
```

<a id="sym-1541112"></a>

## FSceneCullingBuilder::UploadToGPU::__anon421078a00502

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2367 · function

```
FSceneCullingBuilder::UploadToGPU::__anon421078a00502(int32 Index, int32 HostValue, int32 GPUValue)
```

Лямбда AST · строки 2367–2373

```
2366 Захват лямбды — [this, FreeChunkBits = MoveTemp(FreeChunkBits)]
2368 Если (!ensure(GPUValue == HostValue || FreeChunkBits[Index / INSTANCE_HIERARCHY_MAX_CHUNK_SIZE]))
2370   Вызывает UE_LOGF(LogTemp, Error, "PackedCellData[%d] != InstanceIdsBuffer[%d], %d, %d", Index, Index, HostValue, GPUValue)
```

<a id="sym-1541113"></a>

## FSceneCullingBuilder::UploadToGPU::__anon421078a00602

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2376 · function

```
FSceneCullingBuilder::UploadToGPU::__anon421078a00602(int32 Index, const FPackedCellHeader &HostValue, const FPackedCellHeader &GPUValue)
```

Лямбда AST · строки 2376–2384

```
2375 Захват лямбды — [this]
2379 Если (IsValidCell(HostValue))
2381   Вызывает check(GPUValue.Packed0 == HostValue.Packed0)
2382   Вызывает check(GPUValue.Packed1 == HostValue.Packed1)
```

<a id="sym-1541114"></a>

## FSceneCullingBuilder::UploadToGPU::__anon421078a00702

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2387 · function

```
FSceneCullingBuilder::UploadToGPU::__anon421078a00702(int32 Index, int32 HostValue, int32 GPUValue)
```

Лямбда AST · строки 2387–2389

```
2386 Захват лямбды — [this]
2388 Вызывает check(GPUValue == HostValue)
```

<a id="sym-1541115"></a>

## FSceneCullingBuilder::ProcessPreSceneUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2394 · function

```
void FSceneCullingBuilder::ProcessPreSceneUpdate(const FScenePreUpdateChangeSet & ScenePreUpdateData)
```

AST · строки 2394–2418

```
2398 Объявляет — bool bFullUpload = SceneCulling.bForceFullExplictBoundsBuild || !SceneCulling.ExplicitChunkBoundsBuffer.GetPooledBuffer().IsValid();
2401 Записывает в ExplicitBoundsMode значение bFullUpload ? EExplicitBoundsUpdateMode::Full : EExplicitBoundsUpdateMode::Incremental
2404 Если (ExplicitBoundsMode == EExplicitBoundsUpdateMode::Incremental)
2406   Вызывает DirtyCellBoundsMaskStatic.Init(false, SceneCulling.CellHeaders.Num())
2407   Вызывает DirtyCellBoundsMaskDynamic.Init(false, SceneCulling.CellHeaders.Num())
2410 Вызывает DirtyCellBoundsIndices.Reset(SceneCulling.CellHeaders.Num())
2411 Вызывает DirtyChunkBoundsData.Reset(SceneCulling.CellChunkIdAllocator.GetMaxSize())
2414 Цикл — for (int32 Index = 0; Index < ScenePreUpdateData.RemovedPrimitiveIds.Num(); ++Index)
2416   Вызывает MarkInstancesForRemoval(ScenePreUpdateData.RemovedPrimitiveIds[Index], ScenePreUpdateData.RemovedPrimitiveSceneInfos[Index])
```

<a id="sym-1541116"></a>

## FSceneCullingBuilder::ProcessPostSceneUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2420 · function

```
void FSceneCullingBuilder::ProcessPostSceneUpdate(const FScenePostUpdateChangeSet & ScenePostUpdateData)
```

AST · строки 2420–2566

```
2422 Вызывает LLM_SCOPE_BYTAG(SceneCulling)
2423 Вызывает SCOPED_NAMED_EVENT(SceneCulling_Update_Post, FColor::Emerald)
2424 Вызывает SCOPE_CYCLE_COUNTER(STAT_SceneCulling_Update_Post)
2425 Вызывает CSV_SCOPED_TIMING_STAT(SceneCulling, PostSceneUpdate)
2427 Вызывает BUILDER_LOG_SCOPE("ProcessPostSceneUpdate: %d/%d", ScenePostUpdateData.PrimitiveUpdates.NumCommands(), ScenePostUpdateData.AddedPrimitiveIds.Num())
2429 Вызывает SceneCulling.PrimitiveStates.SetNum(SceneCulling.Scene.GetMaxPersistentPrimitiveIndex(), EAllowShrinking::No)
2432 Вызывает SCOPED_NAMED_EVENT(SceneCulling_Post_UpdateInstances, FColor::Emerald)
2434 Вызывает ScenePostUpdateData.PrimitiveUpdates.ForEachUpdateCommand(ESceneUpdateCommandFilter::AddedUpdated, EPrimitiveUpdateDirtyFlags::AllCulling, [&](const FPrimitiveUpdateCommand& Cmd) { if (Cmd.IsAdd()) { AddInstances(Cmd.GetPersistentId(), Cmd.GetSceneInfo()); } else { UpdateInstances(Cmd.GetPersistentId(), Cmd.GetSceneInfo()); } })
2446 Вызывает FinalizeTempCellsAndUncullable()
2449 Вызывает ItemChunkDataUploader.Reserve(DirtyChunks.CountSetBits())
2450 Цикл — for (TConstSetBitIterator<SceneRenderingAllocator> BitIt(DirtyChunks); BitIt; ++BitIt)
2452   Объявляет — uint32 ChunkId = BitIt.GetIndex();
2455   Вызывает ItemChunkDataUploader.Add(TConstArrayView<uint32>(&SceneCulling.PackedCellData[ChunkId * INSTANCE_HIERARCHY_MAX_CHUNK_SIZE], INSTANCE_HIERARCHY_MAX_CHUNK_SIZE), ChunkId)
2456   Вызывает BUILDER_LOG("ItemChunkDataUploader %u -> %d", ChunkId, ChunkId)
2459 Вызывает BlockDataUploader.Reserve(NumDirtyBlocks)
2460 Вызывает SceneCulling.CellBlockData.SetNum(SpatialHashMap.GetMaxIndex())
2461 Цикл — for (TConstSetBitIterator<SceneRenderingAllocator> BitIt(DirtyBlocks); BitIt; ++BitIt)
2463   Объявляет — int32 BlockIndex = BitIt.GetIndex();
2464   Объявляет — const auto& BlockItem = SpatialHashMap.GetByElementId(BlockIndex);
2466   Объявляет — const FSpatialHash::FCellBlock& Block = BlockItem.Value;
2468   Объявляет — FCellBlockData BlockData;
2469   Записывает в BlockData.Pad значение 0xDeafBead
2471   Если (Block.NumItemChunks == 0)
2473     Ветка препроцессора — #if DO_CHECK
2474       Объявляет — int32 BitRangeEnd = Block.GridOffset + FSpatialHash::CellBlockSize;
2477       Цикл — for (int32 CellIndex = Block.GridOffset; CellIndex < Block.GridOffset + FSpatialHash::CellBlockSize; ++CellIndex)
2479         Вызывает check(!SceneCulling.CellOccupancyMask[CellIndex])
2480         Вызывает check(!IsValidCell(SceneCulling.CellHeaders[CellIndex]))
2483     Вызывает SpatialHashMap.RemoveByElementId(BlockIndex)
2484     Записывает в BlockData.WorldPos значение FDFVector3{}
2485     Записывает в BlockData.LevelCellSize значение 0.0f
2487   Иначе
2489     Объявляет — FSceneCulling::FBlockLoc BlockLoc = BlockItem.Key;
2490     Объявляет — FVector3d BlockWorldPos = SpatialHash.CalcBlockWorldPosition(BlockLoc);
2492     Записывает в BlockData.WorldPos значение FDFVector3{ BlockWorldPos }
2493     Записывает в BlockData.LevelCellSize значение SpatialHash.GetCellSize(BlockLoc.GetLevel() - FSpatialHash::CellBlockDimLog2)
2496   Если (SceneCulling.CellBlockData.IsValidIndex(BlockIndex))
2498     Записывает в SceneCulling.CellBlockData[BlockIndex] значение BlockData
2499     Вызывает BlockDataUploader.Add(BlockData, BlockIndex)
2500     Вызывает BUILDER_LOG("BlockDataUploader {%0.0f, %0.0f, %0.0f, %0.0f} -> %d", BlockData.WorldPos.GetVector3d().X, BlockData.WorldPos.GetVector3d().Y, BlockData.WorldPos.GetVector3d().Z, BlockData.LevelCellSize, BlockIndex)
2502   Иначе
2504     Вызывает BUILDER_LOG("Invalid block index no upload or update: %d", BlockIndex)
2509 Вызывает SceneCulling.BlockLevelOccupancyMask.Init(false, FSpatialHash::kMaxLevel)
2510 Перебор — for (const auto &Item : SpatialHashMap)
2512   Записывает в SceneCulling.BlockLevelOccupancyMask[Item.Key.GetLevel()] значение true
2517 Если (ExplicitBoundsMode == EExplicitBoundsUpdateMode::Full)
2519   Вызывает check(DirtyCellBoundsIndices.IsEmpty())
2520   Цикл — for (int32 Index = 0; Index < SceneCulling.CellHeaders.Num(); ++Index)
2522     Если (IsValidCell(SceneCulling.CellHeaders[Index]))
2524       Вызывает DirtyCellBoundsIndices.Add(Index)
2531 Если (!DirtyCellBoundsIndices.IsEmpty())
2533   Перебор — for (int32& CellIndex : DirtyCellBoundsIndices)
2535     Объявляет — bool bStaticDirty = ExplicitBoundsMode == EExplicitBoundsUpdateMode::Full || DirtyCellBoundsMaskStatic[CellIndex];
2537     Объявляет — FCellHeader CellHeader = UnpackCellHeader(SceneCulling.CellHeaders[CellIndex]);
2538     Вызывает check(IsValidCell(CellHeader))
2539     Объявляет — uint32 StartIndex = 0u;
2542     Если (!bStaticDirty)
2544       Обновляет StartIndex операцией += с CellHeader.NumStaticChunks
2547     Цикл — for (uint32 ChunkIndex = StartIndex; ChunkIndex < CellHeader.NumItemChunks; ++ChunkIndex)
2549       Вызывает DirtyChunkBoundsData.Add(FIntVector2(CellIndex, CellHeader.ItemChunksOffset + ChunkIndex))
2553     Записывает в CellIndex значение (CellIndex << 1u) | (bStaticDirty ? 1 : 0)
2561 Вызывает DirtyChunks.Empty()
2562 Вызывает DirtyBlocks.Empty()
2563 Вызывает RemovedInstanceFlags.Empty()
2564 Вызывает DirtyCellBoundsMaskDynamic.Empty()
2565 Вызывает DirtyCellBoundsMaskStatic.Empty()
```

<a id="sym-1541117"></a>

## FSceneCullingBuilder::ProcessPostSceneUpdate::__anon421078a00802

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2435 · function

```
FSceneCullingBuilder::ProcessPostSceneUpdate::__anon421078a00802(const FPrimitiveUpdateCommand& Cmd)
```

Лямбда AST · строки 2435–2444

```
2434 Захват лямбды — [&]
2436 Если (Cmd.IsAdd())
2438   Вызывает AddInstances(Cmd.GetPersistentId(), Cmd.GetSceneInfo())
2440 Иначе
2442   Вызывает UpdateInstances(Cmd.GetPersistentId(), Cmd.GetSceneInfo())
```

<a id="sym-1541118"></a>

## FSceneCullingBuilder::LogIndent

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2614 · function

```
void FSceneCullingBuilder::LogIndent(int IndentDelta)
```

AST · строки 2614–2617

```
2616 Обновляет LogStrIndent операцией += с IndentDelta
```

<a id="sym-1541119"></a>

## FSceneCullingBuilder::AddLog

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2618 · function

```
void FSceneCullingBuilder::AddLog(const FString & Item)
```

AST · строки 2618–2625

```
2620 Если (bIsLoggingEnabled)
2622   Объявляет — FString Indent = FString::ChrN(LogStrIndent, TEXT(' '));
2623   Вызывает UE_LOGF(LogTemp, Log, "%ls%ls", *Indent, *Item)
```

<a id="sym-1541120"></a>

## FSceneCullingBuilder::EndLogging

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2626 · function

```
void FSceneCullingBuilder::EndLogging()
```

AST · строки 2626–2634

```
2628 Если (bIsLoggingEnabled)
2630   Вызывает LogIndent(-1)
2631   Вызывает AddLog(TEXT("Log-Scope-End"))
2633 Записывает в LogStrIndent значение 0
```

<a id="sym-1541121"></a>

## operator <

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2639 · function

```
bool operator <(const RenderingSpatialHash::TLocation<T> & Lhs,const RenderingSpatialHash::TLocation<T> & Rhs)
```

AST · строки 2639–2655

```
2641 Если (Lhs.Level != Rhs.Level)
2643   Возвращает (Lhs.Level < Rhs.Level)
2645 Если (Lhs.Coord.X != Rhs.Coord.X)
2647   Возвращает Lhs.Coord.X < Rhs.Coord.X
2649 Если (Lhs.Coord.Y != Rhs.Coord.Y)
2651   Возвращает Lhs.Coord.Y < Rhs.Coord.Y
2654 Возвращает Lhs.Coord.Z < Rhs.Coord.Z
```

<a id="sym-1541122"></a>

## FSceneCulling::PublishStats

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2657 · function

```
void FSceneCulling::PublishStats()
```

AST · строки 2657–2679

```
2659 Вызывает SET_DWORD_STAT(STAT_SceneCulling_BlockCount, CellBlockData.Num())
2660 Вызывает SET_DWORD_STAT(STAT_SceneCulling_CellCount, CellHeaders.Num())
2661 Объявляет — int32 NumChunks = CellChunkIdAllocator.GetSparselyAllocatedSize();
2662 Вызывает SET_DWORD_STAT(STAT_SceneCulling_ItemChunkCount, NumChunks)
2663 Объявляет — int32 NumExplicitChunks = PackedCellData.Num() / INSTANCE_HIERARCHY_MAX_CHUNK_SIZE - FreeChunks.Num();
2664 Вызывает SET_DWORD_STAT(STAT_SceneCulling_ExplicitChunkCount, NumExplicitChunks)
2665 Вызывает SET_DWORD_STAT(STAT_SceneCulling_CompressedChunkCount, NumChunks - NumExplicitChunks)
2666 Вызывает SET_DWORD_STAT(STAT_SceneCulling_ItemBufferSize, PackedCellData.Num())
2667 Объявляет — float ChunkOccupancy = float(Scene.GPUScene.GetInstanceSceneDataAllocator().GetSparselyAllocatedSize()) / float(NumChunks * INSTANCE_HIERARCHY_MAX_CHUNK_SIZE);
2668 Вызывает SET_FLOAT_STAT(STAT_SceneCulling_ChunkOccupancy, ChunkOccupancy)
2669 Вызывает SET_DWORD_STAT(STAT_SceneCulling_SceneInstanceCount, Scene.GPUScene.GetInstanceSceneDataAllocator().GetSparselyAllocatedSize())
2671 Вызывает SET_DWORD_STAT(STAT_SceneCulling_IdCacheSize, TotalCellIndexCacheItems)
2673 Ветка препроцессора — #if SC_ENABLE_DETAILED_BUILDER_STATS
2674   Вызывает SET_DWORD_STAT(STAT_SceneCulling_NumStaticInstances, NumStaticInstances)
2675   Вызывает SET_DWORD_STAT(STAT_SceneCulling_NumDynamicInstances, NumDynamicInstances)
2676   Вызывает CSV_CUSTOM_STAT(SceneCulling, NumStaticInstances, NumStaticInstances, ECsvCustomStatOp::Accumulate)
2677   Вызывает CSV_CUSTOM_STAT(SceneCulling, NumDynamicInstances, NumDynamicInstances, ECsvCustomStatOp::Accumulate)
```

<a id="sym-1541123"></a>

## FSceneCulling::FSceneCulling

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2681 · function

```
FSceneCulling::FSceneCulling(FScene & InScene)
```

AST · строки 2681–2693

```
2682 Инициализирует — : ISceneExtension(InScene) , bIsEnabled(UseSceneCulling(Scene.GetShaderPlatform())) , bHierarchicalCPUCullingEnabled(UseHierarchicalCPUCulling()) , SpatialHash( CVarSceneCullingMinCellSize.GetValueOnAnyThread(), CVarSceneCullingMaxCellSize.GetValueOnAnyThread()) , CellHeadersBuffer(16, TEXT("SceneCulling.CellHeaders")) , ItemChunksBuffer(16, TEXT("SceneCulling.ItemChunks")) , InstanceIdsBuffer(16, TEXT("SceneCulling.Items")) , CellBlockDataBuffer(16, TEXT("SceneCulling.CellBlockData")) , ExplicitChunkBoundsBuffer(16, TEXT("SceneCulling.ExplicitChunkBounds")) , ExplicitChunkCellIdsBuffer(16, TEXT("SceneCulling.ExplicitChunkBounds"))
2692 Пустое тело функции.
```

<a id="sym-1541124"></a>

## FSceneCulling::CreateUpdater

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2695 · function

```
ISceneExtensionUpdater * FSceneCulling::CreateUpdater()
```

AST · строки 2695–2698

```
2697 Возвращает new FUpdater(*this)
```

<a id="sym-1541125"></a>

## FSceneCulling::CreateRenderer

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2700 · function

```
ISceneExtensionRenderer * FSceneCulling::CreateRenderer(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags)
```

AST · строки 2700–2703

```
2702 Возвращает new FSceneCullingRenderer(InSceneRenderer, *this)
```

<a id="sym-1541126"></a>

## FSceneCulling::FUpdater::~FUpdater

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2705 · function

```
FSceneCulling::FUpdater::~FUpdater()
```

Границы Ctags · строки 2705–2707

```
2706 Пустое тело функции.
```

<a id="sym-1541127"></a>

## FSceneCulling::BeginUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2709 · function

```
bool FSceneCulling::BeginUpdate(FRDGBuilder & GraphBuilder,bool bAnySceneUpdatesExpected)
```

AST · строки 2709–2740

```
2711 Вызывает check(!ActiveUpdaterImplementation.IsValid())
2713 Ветка препроцессора — #if (!(UE_BUILD_SHIPPING || UE_BUILD_TEST))
2714   Если (bIsEnabled && !UseNanite(Scene.GetShaderPlatform()))
2716     Объявляет — FString ShaderPlatformString = LexToString(Scene.GetShaderPlatform());
2717     Объявляет — FString SceneWorldNameString = Scene.GetFullWorldName();
2718     Вызывает UE_LOGF(LogRenderer, Log, "SceneCulling instance hierarchy is disabled as UseNanite(%ls) returned false, for scene: '%ls'.", *ShaderPlatformString, *SceneWorldNameString)
2722 Записывает в bIsEnabled значение UseSceneCulling(Scene.GetShaderPlatform())
2724 Записывает в bForceFullExplictBoundsBuild значение CVarSceneCullingUseForceRebuildExplicitChunkBounds.GetValueOnRenderThread()
2726 Записывает в SmallFootprintCellSideThreshold значение CVarSmallFootprintSideThreshold.GetValueOnRenderThread()
2727 Записывает в bUseAsyncUpdate значение CVarSceneCullingAsyncUpdate.GetValueOnRenderThread() != 0
2728 Записывает в bUseAsyncQuery значение CVarSceneCullingAsyncQuery.GetValueOnRenderThread() != 0
2730 Если (bIsEnabled)
2732   Записывает в ActiveUpdaterImplementation значение MakePimpl<FSceneCullingBuilder>(*this, bAnySceneUpdatesExpected)
2734 Иначе
2736   Вызывает Empty()
2739 Возвращает bIsEnabled
```

<a id="sym-1541128"></a>

## FSceneCulling::FUpdater::PreSceneUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2742 · function

```
void FSceneCulling::FUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

Границы Ctags с фрагментами · строки 2742–2794

```
2744 Вызывает LLM_SCOPE_BYTAG(SceneCulling)
2746 Вызывает SceneCulling.FinalizeUpdateAndClear(GraphBuilder, false)
2748 Если (SceneCulling.bHierarchicalCPUCullingEnabled)
2751   Объявляет — bool bWasAnyRemoved = false;
2752   Перебор — for (FPersistentPrimitiveIndex Id : ChangeSet.RemovedPrimitiveIds)
2754     Записывает в bWasAnyRemoved значение SceneCulling.CPUCullingInfos.Remove(Id) || bWasAnyRemoved
2757   Если (bWasAnyRemoved)
2760     Записывает в SceneCulling.MaxHashGroupVisibilityWord значение -1
2761     Записывает в SceneCulling.MaxHashGroupLODOffset значение -1
2766 Объявляет — bool bAnySceneUpdatesQueued = true;
2768 Если (SceneCulling.BeginUpdate(GraphBuilder, bAnySceneUpdatesQueued))
2770   Вызывает SC_DETAILED_LOGGING_SCOPE(SceneCulling.ActiveUpdaterImplementation.Get())
2774   Ветка препроцессора — #if SC_ALLOW_ASYNC_TASKS
2775     Записывает в PreUpdateTaskHandle значение GraphBuilder.AddSetupTask([this, ChangeSet]() #endif { SCOPED_NAMED_EVENT(SceneCulling_Update, FColor::Emerald); SCOPE_CYCLE_COUNTER(STAT_SceneCulling_Update_Pre); BUILDER_LOG_SCOPE("OnPreSceneUpdate: %d", ChangeSet.RemovedPrimitiveIds.Num()); CSV_SCOPED_TIMING_STAT(SceneCulling, PreSceneUpdate); #if DO_CHECK check(DebugTaskCounter++ == 0); #endif SceneCulling.ActiveUpdaterImplementation->ProcessPreSceneUpdate(ChangeSet); #if DO_CHECK check(--DebugTaskCounter == 0); #endif } #if SC_ALLOW_ASYNC_TASKS , SceneCulling.bUseAsyncUpdate)
```

<a id="sym-1541129"></a>

## FSceneCulling::FUpdater::PreSceneUpdate::__anon421078a00902

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2777 · function

```
FSceneCulling::FUpdater::PreSceneUpdate::__anon421078a00902()
```

Лямбда AST · строки 2777–2789

```
2775 Захват лямбды — [this, ChangeSet]
2778 Вызывает SCOPED_NAMED_EVENT(SceneCulling_Update, FColor::Emerald)
2779 Вызывает SCOPE_CYCLE_COUNTER(STAT_SceneCulling_Update_Pre)
2780 Вызывает BUILDER_LOG_SCOPE("OnPreSceneUpdate: %d", ChangeSet.RemovedPrimitiveIds.Num())
2781 Вызывает CSV_SCOPED_TIMING_STAT(SceneCulling, PreSceneUpdate)
2782 Ветка препроцессора — #if DO_CHECK
2783   Вызывает check(DebugTaskCounter++ == 0)
2785 Вызывает SceneCulling.ActiveUpdaterImplementation->ProcessPreSceneUpdate(ChangeSet)
2786 Ветка препроцессора — #if DO_CHECK
2787   Вызывает check(--DebugTaskCounter == 0)
```

<a id="sym-1541130"></a>

## FSceneCulling::FUpdater::PostSceneUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2796 · function

```
void FSceneCulling::FUpdater::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

Границы Ctags с фрагментами · строки 2796–2924

```
2798 Вызывает LLM_SCOPE_BYTAG(SceneCulling)
2800 Объявляет — auto AddOrUpdateHierarchicalCPUCUlling = [&](FPersistentPrimitiveIndex PersistentPrimitiveId, FPrimitiveSceneInfo* PrimitiveSceneInfo) -> bool { if (PrimitiveSceneInfo->GetInstanceDataHeader().Flags.bHasCompressedSpatialHash && PrimitiveSceneInfo->GpuLodInstanceRadius > 0.0f && !PrimitiveSceneInfo->Proxy->IsNaniteMesh()) { // Note: this causes stall, can we move precomputed ref to Header? if (const FInstanceSceneDataBuffers* InstanceSceneDataBuffers = PrimitiveSceneInfo->GetInstanceSceneDataBuffers()) { if (TSharedPtr<FInstanceSceneDataImmutable, ESPMode::ThreadSafe> InstanceSceneDataImmutable = InstanceSceneDataBuffers->GetImmutable()) { const TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem>& Hashes = InstanceSceneDataImmutable->GetCompressedInstanceSpatialHashes(); FPrimitiveCullingInfo* PrimitiveCullingInfo = SceneCulling.CPUCullingInfos.FindOrAdd(PersistentPrimitiveId, FPrimitiveCullingInfo{}); // Maintain reference to avoid keep Hashes alive PrimitiveCullingInfo->InstanceSceneDataImmutable = MoveTemp(InstanceSceneDataImmutable); PrimitiveCullingInfo->NumItems = Hashes.Num(); PrimitiveCullingInfo->HashGroupVisibilityOffset = -1; PrimitiveCullingInfo->PersistentPrimitiveId = PersistentPrimitiveId; PrimitiveCullingInfo->Items = PrimitiveCullingInfo->InstanceSceneDataImmutable->GetCompressedInstanceSpatialHashes(); FVector2f MinMaxDrawDistance; if (PrimitiveSceneInfo->Proxy->GetInstanceDrawDistanceMinMax(MinMaxDrawDistance)) { PrimitiveCullingInfo->MaxInstanceDrawDistance = MinMaxDrawDistance.Y; } SceneCulling.MaxHashGroupVisibilityWord = -1; SceneCulling.MaxHashGroupLODOffset = -1; return true; } } } return false; };
2836 Объявляет — bool bNewHierarchicalCPUCullingEnabled = UseHierarchicalCPUCulling();
2837 Если (bNewHierarchicalCPUCullingEnabled && !SceneCulling.bHierarchicalCPUCullingEnabled)
2840   Вызывает check(SceneCulling.MaxHashGroupVisibilityWord == -1)
2841   Вызывает check(SceneCulling.MaxHashGroupLODOffset == -1)
2842   Вызывает check(SceneCulling.CPUCullingInfos.Num() == 0)
2844   Перебор — for (FPrimitiveSceneInfo* PrimitiveSceneInfo : SceneCulling.Scene.Primitives)
2846     Вызывает AddOrUpdateHierarchicalCPUCUlling(PrimitiveSceneInfo->GetPersistentIndex(), PrimitiveSceneInfo)
2848   Записывает в SceneCulling.bHierarchicalCPUCullingEnabled значение true
2850 Иначе
2850   Если (!bNewHierarchicalCPUCullingEnabled && SceneCulling.bHierarchicalCPUCullingEnabled)
2853     Записывает в SceneCulling.MaxHashGroupVisibilityWord значение -1
2854     Записывает в SceneCulling.MaxHashGroupLODOffset значение -1
2855     Вызывает SceneCulling.CPUCullingInfos.Empty()
2856     Записывает в SceneCulling.bHierarchicalCPUCullingEnabled значение false
2858   Иначе
2858     Если (SceneCulling.bHierarchicalCPUCullingEnabled)
2861       Вызывает ChangeSet.PrimitiveUpdates.ForEachUpdateCommand(ESceneUpdateCommandFilter::AddedUpdated, EPrimitiveUpdateDirtyFlags::All, [&](const FPrimitiveUpdateCommand& Cmd) { FPersistentPrimitiveIndex PersistentPrimitiveId = Cmd.GetPersistentId(); FPrimitiveSceneInfo* PrimitiveSceneInfo = Cmd.GetSceneInfo(); bool bWasAddedOrUpdated = false; if (!PrimitiveSceneInfo->Proxy->IsNaniteMesh()) { bWasAddedOrUpdated = AddOrUpdateHierarchicalCPUCUlling(PersistentPrimitiveId, PrimitiveSceneInfo); // It was an update, but it no longer is a valid (e.g., spatial hashes were removed) if (!bWasAddedOrUpdated && !Cmd.IsAdd()) { SceneCulling.CPUCullingInfos.Remove(PersistentPrimitiveId); } } // Make sure we're not leaving any that are not supposed to have an entry in the map check(bWasAddedOrUpdated || !SceneCulling.CPUCullingInfos.Find(PersistentPrimitiveId)); })
2882 Если (SceneCulling.bHierarchicalCPUCullingEnabled)
2885   Если (SceneCulling.MaxHashGroupVisibilityWord < 0)
2887     Объявляет — uint32 Offset = 0u;
2888     Объявляет — uint32 LODOffset = 0u;
2889     Перебор — for (auto& CPUCullingInfoItem : SceneCulling.CPUCullingInfos)
2891       Объявляет — FPrimitiveCullingInfo& PrimitiveCullingInfo = CPUCullingInfoItem.Value;
2892       Записывает в PrimitiveCullingInfo.HashGroupVisibilityOffset значение Offset
2893       Записывает в PrimitiveCullingInfo.HashGroupLODOffset значение LODOffset
2894       Обновляет Offset операцией += с PrimitiveCullingInfo.GetNumWords()
2895       Обновляет LODOffset операцией += с PrimitiveCullingInfo.NumItems
2897     Записывает в SceneCulling.MaxHashGroupVisibilityWord значение Offset
2898     Записывает в SceneCulling.MaxHashGroupLODOffset значение LODOffset
2902 Если (!SceneCulling.ActiveUpdaterImplementation.IsValid())
2904   Завершает вызов без значения
2906 Вызывает SC_DETAILED_LOGGING_SCOPE(SceneCulling.ActiveUpdaterImplementation.Get())
2908 Ветка препроцессора — #if SC_ALLOW_ASYNC_TASKS
2909   Вызывает check(SceneCulling.PostUpdateTaskHandle.IsCompleted())
2910   Записывает в SceneCulling.PostUpdateTaskHandle значение GraphBuilder.AddSetupTask([this, ChangeSet]() #endif { #if DO_CHECK check(DebugTaskCounter++ == 0); #endif SceneCulling.ActiveUpdaterImplementation->ProcessPostSceneUpdate(ChangeSet); #if DO_CHECK check(--DebugTaskCounter == 0); #endif } #if SC_ALLOW_ASYNC_TASKS , nullptr, TArray<UE::Tasks::FTask>{ PreUpdateTaskHandle }, UE::Tasks::ETaskPriority::Normal, SceneCulling.bUseAsyncUpdate)
```

<a id="sym-1541131"></a>

## FSceneCulling::FUpdater::PostSceneUpdate::__anon421078a00a02

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2801 · function

```
bool FSceneCulling::FUpdater::PostSceneUpdate::__anon421078a00a02(FPersistentPrimitiveIndex PersistentPrimitiveId, FPrimitiveSceneInfo* PrimitiveSceneInfo)
```

Лямбда AST · строки 2801–2833

```
2800 Захват лямбды — [&]
2802 Если (PrimitiveSceneInfo->GetInstanceDataHeader().Flags.bHasCompressedSpatialHash && PrimitiveSceneInfo->GpuLodInstanceRadius > 0.0f && !PrimitiveSceneInfo->Proxy->IsNaniteMesh())
2805   Если (const FInstanceSceneDataBuffers* InstanceSceneDataBuffers = PrimitiveSceneInfo->GetInstanceSceneDataBuffers())
2807     Если (TSharedPtr<FInstanceSceneDataImmutable, ESPMode::ThreadSafe> InstanceSceneDataImmutable = InstanceSceneDataBuffers->GetImmutable())
2809       Объявляет — const TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem>& Hashes = InstanceSceneDataImmutable->GetCompressedInstanceSpatialHashes();
2810       Объявляет — FPrimitiveCullingInfo* PrimitiveCullingInfo = SceneCulling.CPUCullingInfos.FindOrAdd(PersistentPrimitiveId, FPrimitiveCullingInfo{});
2813       Записывает в PrimitiveCullingInfo->InstanceSceneDataImmutable значение MoveTemp(InstanceSceneDataImmutable)
2814       Записывает в PrimitiveCullingInfo->NumItems значение Hashes.Num()
2815       Записывает в PrimitiveCullingInfo->HashGroupVisibilityOffset значение -1
2816       Записывает в PrimitiveCullingInfo->PersistentPrimitiveId значение PersistentPrimitiveId
2817       Записывает в PrimitiveCullingInfo->Items значение PrimitiveCullingInfo->InstanceSceneDataImmutable->GetCompressedInstanceSpatialHashes()
2819       Объявляет — FVector2f MinMaxDrawDistance;
2820       Если (PrimitiveSceneInfo->Proxy->GetInstanceDrawDistanceMinMax(MinMaxDrawDistance))
2822         Записывает в PrimitiveCullingInfo->MaxInstanceDrawDistance значение MinMaxDrawDistance.Y
2825       Записывает в SceneCulling.MaxHashGroupVisibilityWord значение -1
2826       Записывает в SceneCulling.MaxHashGroupLODOffset значение -1
2828       Возвращает true
2832 Возвращает false
```

<a id="sym-1541132"></a>

## FSceneCulling::FUpdater::PostSceneUpdate::__anon421078a00b02

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2862 · function

```
FSceneCulling::FUpdater::PostSceneUpdate::__anon421078a00b02(const FPrimitiveUpdateCommand& Cmd)
```

Лямбда AST · строки 2862–2877

```
2861 Захват лямбды — [&]
2863 Объявляет — FPersistentPrimitiveIndex PersistentPrimitiveId = Cmd.GetPersistentId();
2864 Объявляет — FPrimitiveSceneInfo* PrimitiveSceneInfo = Cmd.GetSceneInfo();
2865 Объявляет — bool bWasAddedOrUpdated = false;
2866 Если (!PrimitiveSceneInfo->Proxy->IsNaniteMesh())
2868   Записывает в bWasAddedOrUpdated значение AddOrUpdateHierarchicalCPUCUlling(PersistentPrimitiveId, PrimitiveSceneInfo)
2870   Если (!bWasAddedOrUpdated && !Cmd.IsAdd())
2872     Вызывает SceneCulling.CPUCullingInfos.Remove(PersistentPrimitiveId)
2876 Вызывает check(bWasAddedOrUpdated || !SceneCulling.CPUCullingInfos.Find(PersistentPrimitiveId))
```

<a id="sym-1541133"></a>

## FSceneCulling::FUpdater::PostSceneUpdate::__anon421078a00c02

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2912 · function

```
FSceneCulling::FUpdater::PostSceneUpdate::__anon421078a00c02()
```

Лямбда AST · строки 2912–2920

```
2910 Захват лямбды — [this, ChangeSet]
2913 Ветка препроцессора — #if DO_CHECK
2914   Вызывает check(DebugTaskCounter++ == 0)
2916 Вызывает SceneCulling.ActiveUpdaterImplementation->ProcessPostSceneUpdate(ChangeSet)
2917 Ветка препроцессора — #if DO_CHECK
2918   Вызывает check(--DebugTaskCounter == 0)
```

<a id="sym-1541134"></a>

## FSceneCulling::FUpdater::PostSceneUpdate::__anon421078a00d02

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2922 · function

```
FSceneCulling::FUpdater::PostSceneUpdate::__anon421078a00d02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1541134)

<a id="sym-1541135"></a>

## FSceneCulling::FinalizeUpdateAndClear

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2926 · function

```
void FSceneCulling::FinalizeUpdateAndClear(FRDGBuilder & GraphBuilder,bool bPublishStats)
```

AST · строки 2926–2954

```
2928 Вызывает LLM_SCOPE_BYTAG(SceneCulling)
2931 Вызывает check(ActiveUpdaterImplementation.IsValid() || PostUpdateTaskHandle.IsCompleted())
2933 Если (ActiveUpdaterImplementation.IsValid())
2935   Вызывает SC_DETAILED_LOGGING_SCOPE(ActiveUpdaterImplementation.Get())
2936   Вызывает SCOPED_NAMED_EVENT(SceneCulling_Update_FinalizeAndClear, FColor::Emerald)
2937   Вызывает SCOPE_CYCLE_COUNTER(STAT_SceneCulling_Update_FinalizeAndClear)
2940   Вызывает PostUpdateTaskHandle.Wait()
2942   Вызывает ActiveUpdaterImplementation->UploadToGPU(GraphBuilder)
2944   Если (bPublishStats)
2946     Вызывает ActiveUpdaterImplementation->PublishStats()
2949   Ветка препроцессора — #if SC_ENABLE_DETAILED_LOGGING
2950     Вызывает ActiveUpdaterImplementation->EndLogging()
2952   Вызывает ActiveUpdaterImplementation.Reset()
```

<a id="sym-1541136"></a>

## FSceneCulling::EndUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2956 · function

```
void FSceneCulling::EndUpdate(FRDGBuilder & GraphBuilder,bool bPublishStats)
```

AST · строки 2956–2965

```
2958 Если (bIsEnabled)
2960   Вызывает FinalizeUpdateAndClear(GraphBuilder, bPublishStats)
2961   Ветка препроцессора — #if DO_CHECK
2962     Вызывает ValidateAllInstanceAllocations()
```

<a id="sym-1541137"></a>

## FSceneCulling::ValidateAllInstanceAllocations

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 2967 · function

```
void FSceneCulling::ValidateAllInstanceAllocations()
```

AST · строки 2967–3013

```
2969 Ветка препроцессора — #if DO_CHECK
2970   Если (CVarValidateAllInstanceAllocations.GetValueOnRenderThread() != 0)
2972     Цикл — for (TConstSetBitIterator<> BitIt(CellOccupancyMask); BitIt; ++BitIt)
2974       Объявляет — uint32 CellId = uint32(BitIt.GetIndex());
2975       Объявляет — FCellHeader CellHeader = UnpackCellHeader(CellHeaders[CellId]);
2976       Вызывает check(IsValidCell(CellHeader))
2978       Цикл — for (uint32 ChunkIndex = 0; ChunkIndex < CellHeader.NumItemChunks; ++ChunkIndex)
2980         Объявляет — uint32 PackedChunkData = PackedCellChunkData[CellHeader.ItemChunksOffset + ChunkIndex];
2981         Объявляет — const bool bIsCompressed = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_FLAG) != 0u;
2982         Объявляет — const uint32 NumItems = bIsCompressed ? 64u : PackedChunkData >> INSTANCE_HIERARCHY_ITEM_CHUNK_COUNT_SHIFT;
2983         Объявляет — const bool bIsFullChunk = NumItems == 64u;
2986         Если (bIsCompressed)
2988           Объявляет — uint32 InstanceDataOffset = PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_COMPRESSED_PAYLOAD_MASK;
2989           Цикл — for (uint32 ItemIndex = 0u; ItemIndex < 64u; ++ItemIndex)
2991             Объявляет — uint32 InstanceId = InstanceDataOffset + ItemIndex;
2992             Вызывает check(!Scene.GPUScene.GetInstanceSceneDataAllocator().IsFree(InstanceId))
2995         Иначе
2997           Объявляет — uint32 ChunkId = (PackedChunkData & INSTANCE_HIERARCHY_ITEM_CHUNK_ID_MASK);
2998           Объявляет — uint32 ItemDataOffset = ChunkId * INSTANCE_HIERARCHY_MAX_CHUNK_SIZE;
3001           Объявляет — uint64 DeletionMask = 0ull;
3003           Цикл — for (uint32 ItemIndex = 0u; ItemIndex < NumItems; ++ItemIndex)
3005             Объявляет — uint32 InstanceId = PackedCellData[ItemDataOffset + ItemIndex];
3006             Вызывает check(!Scene.GPUScene.GetInstanceSceneDataAllocator().IsFree(InstanceId))
```

<a id="sym-1541138"></a>

## FSceneCulling::GetUpdateTaskHandle

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3015 · function

```
UE::Tasks::FTask FSceneCulling::GetUpdateTaskHandle() const
```

AST · строки 3015–3018

```
3017 Возвращает ActiveUpdaterImplementation.IsValid() ? PostUpdateTaskHandle : UE::Tasks::FTask()
```

<a id="sym-1541139"></a>

## FSceneCulling::AllocateChunk

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3020 · function

```
uint32 FSceneCulling::AllocateChunk()
```

AST · строки 3020–3031

```
3022 Если (!FreeChunks.IsEmpty())
3024   Возвращает FreeChunks.Pop(EAllowShrinking::No)
3027 Вызывает check(!bPackedCellDataLocked)
3028 Объявляет — uint32 NewChunkId = PackedCellData.Num() / uint32(INSTANCE_HIERARCHY_MAX_CHUNK_SIZE);
3029 Вызывает PackedCellData.SetNumUninitialized(PackedCellData.Num() + int32(INSTANCE_HIERARCHY_MAX_CHUNK_SIZE), EAllowShrinking::No)
3030 Возвращает NewChunkId
```

<a id="sym-1541140"></a>

## FSceneCulling::FreeChunk

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3033 · function

```
void FSceneCulling::FreeChunk(uint32 ChunkId)
```

Передаёт управление FreeChunks.Add с аргументами ChunkId. Сам вызов записан как отдельная инструкция.

AST · строки 3033–3036

```
3035 Вызывает FreeChunks.Add(ChunkId)
```

<a id="sym-1541141"></a>

## FSceneCulling::CellIndexToBlockId

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3038 · function

```
int32 FSceneCulling::CellIndexToBlockId(int32 CellIndex)
```

AST · строки 3038–3041

```
3040 Возвращает CellIndex / FSpatialHash::CellBlockSize
```

<a id="sym-1541142"></a>

## FSceneCulling::LockChunkCellData

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3043 · function

```
uint32 * FSceneCulling::LockChunkCellData(uint32 ChunkId,int32 NumSlackChunksNeeded)
```

AST · строки 3043–3060

```
3045 Вызывает check(!bPackedCellDataLocked)
3047 Объявляет — int32 NumNewNeeded = NumSlackChunksNeeded - FreeChunks.Num();
3048 Если (NumNewNeeded > 0)
3050   Объявляет — uint32 NewChunkId = PackedCellData.Num() / uint32(INSTANCE_HIERARCHY_MAX_CHUNK_SIZE);
3051   Цикл — for (int32 Index = 0; Index < NumNewNeeded; ++Index)
3053     Вызывает FreeChunks.Add(NewChunkId + uint32(Index))
3055   Вызывает PackedCellData.SetNumUninitialized(PackedCellData.Num() + NumNewNeeded * int32(INSTANCE_HIERARCHY_MAX_CHUNK_SIZE))
3058 Записывает в bPackedCellDataLocked значение true
3059 Возвращает &PackedCellData[ChunkId * INSTANCE_HIERARCHY_MAX_CHUNK_SIZE]
```

<a id="sym-1541143"></a>

## FSceneCulling::UnLockChunkCellData

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3062 · function

```
void FSceneCulling::UnLockChunkCellData(uint32 ChunkId)
```

AST · строки 3062–3066

```
3064 Вызывает check(bPackedCellDataLocked)
3065 Записывает в bPackedCellDataLocked значение false
```

<a id="sym-1541144"></a>

## FSceneCulling::GetCellLoc

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3068 · function

```
FSceneCulling::FLocation64 FSceneCulling::GetCellLoc(int32 CellIndex)
```

AST · строки 3068–3084

```
3070 Объявляет — FLocation64 Result;
3071 Записывает в Result.Level значение INT32_MIN
3072 Если (CellHeaders.IsValidIndex(CellIndex) && IsValidCell(CellHeaders[CellIndex]))
3074   Объявляет — int32 BlockId = CellIndexToBlockId(CellIndex);
3075   Объявляет — FBlockLoc BlockLoc = SpatialHash.GetBlockLocById(BlockId);
3076   Записывает в Result.Coord значение FInt64Vector3(BlockLoc.GetCoord()) << FSpatialHash::CellBlockDimLog2
3077   Записывает в Result.Level значение BlockLoc.GetLevel() - FSpatialHash::CellBlockDimLog2
3079   Обновляет Result.Coord.X операцией += с CellIndex & FSpatialHash::LocalCellCoordMask
3080   Обновляет Result.Coord.Y операцией += с (CellIndex >> FSpatialHash::CellBlockDimLog2) & FSpatialHash::LocalCellCoordMask
3081   Обновляет Result.Coord.Z операцией += с (CellIndex >> (2u * FSpatialHash::CellBlockDimLog2)) & FSpatialHash::LocalCellCoordMask
3083 Возвращает Result
```

<a id="sym-1541145"></a>

## FSceneCulling::IsUncullable

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3086 · function

```
SC_FORCEINLINE bool FSceneCulling::IsUncullable(const FPrimitiveBounds & Bounds,FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

AST · строки 3086–3091

```
3089 Возвращает Bounds.BoxSphereBounds.SphereRadius * 2.0 >= SpatialHash.GetLastLevelCellSize() || Bounds.BoxSphereBounds.Origin.SquaredLength() >= FMath::Square(SpatialHash.GetMaxCullingDistance() - Bounds.BoxSphereBounds.SphereRadius)
```

<a id="sym-1541146"></a>

## FIHLoggerScopeHelper::FIHLoggerScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3096 · function

```
FIHLoggerScopeHelper::FIHLoggerScopeHelper()
```

AST · строки 3096–3102

```
3098 Если (GBuilderForLogging != nullptr)
3100   Вызывает GBuilderForLogging->LogIndent(1)
```

<a id="sym-1541147"></a>

## FIHLoggerScopeHelper::~FIHLoggerScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3104 · function

```
FIHLoggerScopeHelper::~FIHLoggerScopeHelper()
```

AST · строки 3104–3110

```
3106 Если (GBuilderForLogging != nullptr)
3108   Вызывает GBuilderForLogging->LogIndent(-1)
```

<a id="sym-1541148"></a>

## FIHLoggerListScopeHelper::FIHLoggerListScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3112 · function

```
FIHLoggerListScopeHelper::FIHLoggerListScopeHelper(const FString & InListName)
```

AST · строки 3112–3120

```
3113 Инициализирует — : bEnabled(GBuilderForLogging != nullptr) , LogStr(InListName)
3116 Если (bEnabled)
3118   Вызывает LogStr.Append(TEXT(": "))
```

<a id="sym-1541149"></a>

## FIHLoggerListScopeHelper::~FIHLoggerListScopeHelper

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.cpp, строка 3122 · function

```
FIHLoggerListScopeHelper::~FIHLoggerListScopeHelper()
```

AST · строки 3122–3128

```
3124 Если (bEnabled)
3126   Вызывает GBuilderForLogging->AddLog(LogStr)
```

<a id="sym-1541150"></a>

## FCullingVolume::FCullingVolume

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 29 · prototype

```
FCullingVolume::FCullingVolume()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541151"></a>

## FCullingVolume::FCullingVolume

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 30 · function

```
FCullingVolume::FCullingVolume(const FConvexVolume & InConvexVolume)
```

AST · строки 30–33

```
31 Инициализирует — : ConvexVolume(InConvexVolume)
32 Пустое тело функции.
```

<a id="sym-1541152"></a>

## FCullingVolume::IntersectBox

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 41 · function

```
bool FCullingVolume::IntersectBox(const FVector & Origin,const FVector & BoxExtent) const
```

AST · строки 41–48

```
43 Если (ConvexVolume.Planes.IsEmpty())
45   Возвращает FMath::SphereAABBIntersection(Sphere, FBox(Origin - BoxExtent, Origin + BoxExtent))
47 Возвращает ConvexVolume.IntersectBox(Origin + WorldToVolumeTranslation, BoxExtent)
```

<a id="sym-1541153"></a>

## FSceneCulling::FSceneCulling

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 61 · prototype

```
FSceneCulling::FSceneCulling(FScene & InScene)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541123)

<a id="sym-1541154"></a>

## FSceneCulling::FUpdater::DECLARE_SCENE_EXTENSION_UPDATER

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 69 · prototype

```
FSceneCulling::FUpdater::DECLARE_SCENE_EXTENSION_UPDATER(FUpdater,FSceneCulling)
```

[Одноимённые определения макроса](macros.md#macro-362)

<a id="sym-1541155"></a>

## FSceneCulling::FUpdater::FUpdater

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 72 · function

```
FSceneCulling::FUpdater::FUpdater(FSceneCulling & InSceneCulling)
```

AST · строки 72–72

```
72 Инициализирует — : SceneCulling(InSceneCulling)
72 Пустое тело функции.
```

<a id="sym-1541156"></a>

## FSceneCulling::FUpdater::PreSceneUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 74 · prototype

```
void FSceneCulling::FUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541128)

<a id="sym-1541157"></a>

## FSceneCulling::FUpdater::PostSceneUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 75 · prototype

```
void FSceneCulling::FUpdater::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541130)

<a id="sym-1541158"></a>

## FSceneCulling::FUpdater::~FUpdater

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 77 · prototype

```
FSceneCulling::FUpdater::~FUpdater()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541126)

<a id="sym-1541159"></a>

## FSceneCulling::ShouldCreateExtension

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 92 · prototype

```
bool FSceneCulling::ShouldCreateExtension(FScene & Scene)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541023)

Комментарий исходника

```
ISceneExtension API
```

<a id="sym-1541160"></a>

## FSceneCulling::CreateUpdater

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 93 · prototype

```
ISceneExtensionUpdater * FSceneCulling::CreateUpdater()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541124)

<a id="sym-1541161"></a>

## FSceneCulling::CreateRenderer

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 94 · prototype

```
ISceneExtensionRenderer * FSceneCulling::CreateRenderer(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541125)

<a id="sym-1541162"></a>

## FSceneCulling::EndUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 102 · prototype

```
void FSceneCulling::EndUpdate(FRDGBuilder & GraphBuilder,bool bPublishStats)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541136)

Комментарий исходника

```
Finalize update of hierarchy, should be done as late as possible, also performs update of RDG resources. 
May be called multiple times, the first call does the work.
```

<a id="sym-1541163"></a>

## FSceneCulling::GetUpdateTaskHandle

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 104 · prototype

```
UE::Tasks::FTask FSceneCulling::GetUpdateTaskHandle() const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541138)

<a id="sym-1541164"></a>

## FSceneCulling::IsEnabled

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 106 · function

```
bool FSceneCulling::IsEnabled() const
```

AST · строки 106–106

```
106 Возвращает bIsEnabled
```

<a id="sym-1541165"></a>

## FSceneCulling::PublishStats

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 108 · prototype

```
void FSceneCulling::PublishStats()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541122)

<a id="sym-1541166"></a>

## FSceneCulling::TestSphere

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 115 · prototype

```
void FSceneCulling::TestSphere(const FSphere & Sphere,ResultConsumerType & ResultConsumer) const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541200)

<a id="sym-1541167"></a>

## FSceneCulling::FBlockLocAligned::FBlockLocAligned

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 119 · function

```
FSceneCulling::FBlockLocAligned::FBlockLocAligned()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1541168"></a>

## FSceneCulling::FBlockLocAligned::FBlockLocAligned

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 121 · function

```
FSceneCulling::FBlockLocAligned::FBlockLocAligned(const RenderingSpatialHash::TLocation<int64> & InLoc)
```

Границы Ctags · строки 121–124

```
123 Пустое тело функции.
```

<a id="sym-1541169"></a>

## FSceneCulling::FBlockLocAligned::operator ==

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 126 · function

```
bool FSceneCulling::FBlockLocAligned::operator ==(const FBlockLocAligned & BlockLocAligned) const
```

Результат определяет оператор == для левого операнда Data и правого операнда BlockLocAligned.Data.

AST · строки 126–129

```
128 Возвращает Data == BlockLocAligned.Data
```

<a id="sym-1541170"></a>

## FSceneCulling::FBlockLocAligned::operator =

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 131 · function

```
void FSceneCulling::FBlockLocAligned::operator =(const FBlockLocAligned & BlockLocAligned)
```

Выполняет присваивание Data из BlockLocAligned.Data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в Data значение BlockLocAligned.Data
```

<a id="sym-1541171"></a>

## FSceneCulling::FBlockLocAligned::GetLevel

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 135 · function

```
int32 FSceneCulling::FBlockLocAligned::GetLevel() const
```

AST · строки 135–135

```
135 Возвращает Data.W
```

<a id="sym-1541172"></a>

## FSceneCulling::FBlockLocAligned::GetCoord

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 137 · function

```
FIntVector3 FSceneCulling::FBlockLocAligned::GetCoord() const
```

Возвращает результат FIntVector3 с аргументами Data.X, Data.Y, Data.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает FIntVector3(Data.X, Data.Y, Data.Z)
```

<a id="sym-1541173"></a>

## FSceneCulling::FBlockLocAligned::GetWorldPosition

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 139 · function

```
FVector3d FSceneCulling::FBlockLocAligned::GetWorldPosition() const
```

AST · строки 139–143

```
141 Объявляет — double LevelSize = RenderingSpatialHash::GetCellSize(Data.W);
142 Возвращает FVector3d(GetCoord()) * LevelSize
```

<a id="sym-1541174"></a>

## FSceneCulling::FBlockLocAligned::GetHash

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 145 · function

```
uint32 FSceneCulling::FBlockLocAligned::GetHash() const
```

AST · строки 145–151

```
147 Операция — using UIntType = std::make_unsigned_t<FIntVector4::IntType>;
150 Возвращает uint32((UIntType)Data.X * 1150168907 + (UIntType)Data.Y * 1235029793 + (UIntType)Data.Z * 1282581571 + (UIntType)Data.W * 1264559321)
```

<a id="sym-1541175"></a>

## FSceneCulling::FPrimitiveCullingInfo::GetNumWords

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 198 · function

```
uint32 FSceneCulling::FPrimitiveCullingInfo::GetNumWords() const
```

AST · строки 198–198

```
198 Возвращает FMath::DivideAndRoundUp(NumItems, uint32(NumBitsPerDWORD))
```

<a id="sym-1541176"></a>

## FSceneCulling::GetCullingInfo

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 204 · function

```
FPrimitiveCullingInfo * FSceneCulling::GetCullingInfo(FPersistentPrimitiveIndex PersistentPrimitiveIndex)
```

Возвращает результат CPUCullingInfos.Find с аргументами PersistentPrimitiveIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает CPUCullingInfos.Find(PersistentPrimitiveIndex)
```

<a id="sym-1541177"></a>

## FSceneCulling::GetMaxHashGroupVisibilityOffset

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 211 · function

```
int32 FSceneCulling::GetMaxHashGroupVisibilityOffset() const
```

AST · строки 211–211

```
211 Возвращает MaxHashGroupVisibilityWord * NumBitsPerDWORD
```

<a id="sym-1541178"></a>

## FSceneCulling::GetMaxHashGroupLODOffset

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 214 · function

```
int32 FSceneCulling::GetMaxHashGroupLODOffset() const
```

AST · строки 214–214

```
214 Возвращает MaxHashGroupLODOffset
```

<a id="sym-1541179"></a>

## FSceneCulling::IsSmallCullingVolume

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 216 · prototype

```
bool FSceneCulling::IsSmallCullingVolume(const FCullingVolume & CullingVolume) const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541041)

<a id="sym-1541180"></a>

## FSceneCulling::FinalizeUpdateAndClear

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 218 · prototype

```
void FSceneCulling::FinalizeUpdateAndClear(FRDGBuilder & GraphBuilder,bool bPublishStats)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541135)

<a id="sym-1541181"></a>

## FSceneCulling::BeginUpdate

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 223 · prototype

```
bool FSceneCulling::BeginUpdate(FRDGBuilder & GraphBuilder,bool bAnySceneUpdatesExpected)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541127)

Комментарий исходника

```
Set up update driver that can collect change sets and initiate async update. The updater (internals) has RDG scope.
```

<a id="sym-1541182"></a>

## FSceneCulling::ValidateAllInstanceAllocations

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 225 · prototype

```
void FSceneCulling::ValidateAllInstanceAllocations()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541137)

<a id="sym-1541183"></a>

## FSceneCulling::Empty

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 227 · prototype

```
void FSceneCulling::Empty()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541042)

<a id="sym-1541184"></a>

## FSceneCulling::FCellIndexCacheEntry::Add

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 244 · function

```
void FSceneCulling::FCellIndexCacheEntry::Add(int32 CellIndex,int32 NumInstances)
```

AST · строки 244–260

```
246 Вызывает check(uint32(CellIndex) < CellIndexMax)
247 Вызывает check(!bSingleInstanceOnly || NumInstances == 1)
249 Если (NumInstances > 1)
252   Вызывает Items.Add(CellIndex)
253   Вызывает Items.Add(NumInstances)
255 Иначе
258   Вызывает Items.Add(uint32(CellIndex) | SingleInstanceMask)
```

<a id="sym-1541185"></a>

## FSceneCulling::FCellIndexCacheEntry::Set

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 265 · function

```
void FSceneCulling::FCellIndexCacheEntry::Set(int32 Index,int32 CellIndex)
```

AST · строки 265–271

```
267 Вызывает check(bSingleInstanceOnly)
268 Вызывает check(uint32(CellIndex) < CellIndexMax)
270 Записывает в Items[Index] значение uint32(CellIndex) | SingleInstanceMask
```

<a id="sym-1541186"></a>

## FSceneCulling::FCellIndexCacheEntry::Reset

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 273 · function

```
void FSceneCulling::FCellIndexCacheEntry::Reset()
```

Передаёт управление Items.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает Items.Reset()
```

<a id="sym-1541187"></a>

## FSceneCulling::FCellIndexCacheEntry::LoadAndStepItem

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 282 · function

```
FItem FSceneCulling::FCellIndexCacheEntry::LoadAndStepItem(int32 & InOutItemIndex) const
```

AST · строки 282–293

```
284 Объявляет — FItem Result;
285 Объявляет — uint32 PackedCellIndex = Items[InOutItemIndex];
286 Записывает в Result.CellIndex значение int32(PackedCellIndex & FCellIndexCacheEntry::CellIndexMask)
287 Записывает в Result.NumInstances значение 1
288 Если ((PackedCellIndex & FCellIndexCacheEntry::SingleInstanceMask) == 0u)
290   Записывает в Result.NumInstances значение int32(Items[++InOutItemIndex])
292 Возвращает Result
```

<a id="sym-1541188"></a>

## FSceneCulling::FPrimitiveState::FPrimitiveState

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 306 · function

```
FSceneCulling::FPrimitiveState::FPrimitiveState()
```

AST · строки 306–313

```
307 Инициализирует — : InstanceDataOffset(-1) , NumInstances(0) , State(Unknown) , bDynamic(false) , Payload(InvalidPayload)
312 Пустое тело функции.
```

<a id="sym-1541189"></a>

## FSceneCulling::FPrimitiveState::IsCachedState

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 325 · function

```
bool FSceneCulling::FPrimitiveState::IsCachedState() const
```

AST · строки 325–325

```
325 Возвращает State == Cached || State == Dynamic
```

<a id="sym-1541190"></a>

## FSceneCulling::FPrimitiveState::ToString

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 335 · prototype

```
const FString & FSceneCulling::FPrimitiveState::ToString() const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541025)

<a id="sym-1541191"></a>

## FSceneCulling::AllocateChunk

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 383 · prototype

```
uint32 FSceneCulling::AllocateChunk()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541139)

<a id="sym-1541192"></a>

## FSceneCulling::FreeChunk

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 384 · prototype

```
void FSceneCulling::FreeChunk(uint32 ChunkId)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541140)

<a id="sym-1541193"></a>

## FSceneCulling::LockChunkCellData

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 385 · prototype

```
uint32 * FSceneCulling::LockChunkCellData(uint32 ChunkId,int32 NumSlackChunksNeeded)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541142)

<a id="sym-1541194"></a>

## FSceneCulling::UnLockChunkCellData

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 386 · prototype

```
void FSceneCulling::UnLockChunkCellData(uint32 ChunkId)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541143)

<a id="sym-1541195"></a>

## FSceneCulling::CellIndexToBlockId

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 387 · prototype

```
int32 FSceneCulling::CellIndexToBlockId(int32 CellIndex)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541141)

<a id="sym-1541196"></a>

## FSceneCulling::GetCellLoc

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 388 · prototype

```
FLocation64 FSceneCulling::GetCellLoc(int32 CellIndex)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541144)

<a id="sym-1541197"></a>

## FSceneCulling::IsUncullable

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.h, строка 389 · prototype

```
bool FSceneCulling::IsUncullable(const FPrimitiveBounds & Bounds,FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1541198"></a>

## ClampDim

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.inl, строка 9 · function

```
UE::Math::TIntVector3<ScalarType> ClampDim(const UE::Math::TIntVector3<ScalarType> & Vec,ScalarType MinValueInc,ScalarType MaxValueInc)
```

AST · строки 9–15

```
11 Возвращает UE::Math::TIntVector3<ScalarType>( FMath::Clamp(Vec.X, MinValueInc, MaxValueInc), FMath::Clamp(Vec.Y, MinValueInc, MaxValueInc), FMath::Clamp(Vec.Z, MinValueInc, MaxValueInc))
```

<a id="sym-1541199"></a>

## ToBlockLocal

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.inl, строка 17 · function

```
FSceneCulling::FFootprint8 ToBlockLocal(const FSceneCulling::FFootprint64 & ObjFootprint,const FSceneCulling::FLocation64 & BlockLoc)
```

AST · строки 17–33

```
19 Объявляет — FInt64Vector3 BlockMin = BlockLoc.Coord * FSceneCulling::FSpatialHash::CellBlockDim;
20 Объявляет — FInt64Vector3 BlockMax = BlockMin + FInt64Vector3(FSceneCulling::FSpatialHash::CellBlockDim - 1);
22 Объявляет — FInt64Vector3 BlockLocalMin = ClampDim(ObjFootprint.Min - BlockMin, 0ll, FSceneCulling::FSpatialHash::CellBlockDim - 1ll);
23 Объявляет — FInt64Vector3 BlockLocalMax = ClampDim(ObjFootprint.Max - BlockMin, 0ll, FSceneCulling::FSpatialHash::CellBlockDim - 1ll);
25 Операция — using FInt8Vector3 = UE::Math::TIntVector3<int8>;
27 Объявляет — FSceneCulling::FFootprint8 LocalFp = { FInt8Vector3(BlockLocalMin), FInt8Vector3(BlockLocalMax), ObjFootprint.Level };
32 Возвращает LocalFp
```

<a id="sym-1541200"></a>

## FSceneCulling::TestSphere

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.inl, строка 36 · function

```
void FSceneCulling::TestSphere(const FSphere & Sphere,ResultConsumerType & ResultConsumer) const
```

AST · строки 36–115

```
38 Объявляет — const FSpatialHash::FSpatialHashMap &GlobalSpatialHash = SpatialHash.GetHashMap();
42 Цикл — for (TConstSetBitIterator<> BitIt(BlockLevelOccupancyMask); BitIt; ++BitIt)
44   Объявляет — int32 BlockLevel = BitIt.GetIndex();
45   Объявляет — int32 Level = BlockLevel - FSpatialHash::CellBlockDimLog2;
47   Объявляет — const float LevelCellSize = SpatialHash.GetCellSize(Level);
54   Объявляет — FFootprint64 LightFootprint = SpatialHash.CalcFootprintSphere(Level, Sphere.Center, Sphere.W + (LevelCellSize * 0.5f));
56   Объявляет — FFootprint64 BlockFootprint = SpatialHash.CalcCellBlockFootprint(LightFootprint);
57   Вызывает check(BlockFootprint.Level == BlockLevel)
58   Объявляет — const float BlockSize = SpatialHash.GetCellSize(BlockFootprint.Level);
61   Вызывает BlockFootprint.ForEach([&](const FLocation64& BlockLoc) { // TODO[Opt]: Add cache for block ID lookups? The hash lookup is somewhat costly and we hit it quite a bit due to the loose footprint. // Could be a 3d grid/level (or not?) with modulo and use the BlockLoc as key. Getting very similar to just using a cheaper hash... FSpatialHash::FBlockId BlockId = GlobalSpatialHash.FindId(FBlockLoc(BlockLoc)); if (BlockId.IsValid()) { const FSpatialHash::FCellBlock& Block = GlobalSpatialHash.GetByElementId(BlockId).Value; FVector3d BlockWorldPos = FVector3d(BlockLoc.Coord) * double(BlockSize); // relative query offset, float precision. // This is probably not important on PC, but on GPU the block world pos can be precomputed on host and this gets us out of large precision work // Expand by 1/2 cell size for loose FSphere3f BlockLocalSphere(FVector3f(Sphere.Center - BlockWorldPos), float(Sphere.W) + (LevelCellSize * 0.5f)); FFootprint8 LightFootprintInBlock = ToBlockLocal(LightFootprint, BlockLoc); // Calc block mask // TODO[Opt]: We can make a table of this and potentially save a bit of work here uint64 LightCellMask = FSpatialHash::FCellBlock::BuildFootPrintMask(LightFootprintInBlock); if ((Block.CoarseCellMask & LightCellMask) != 0ULL) { LightFootprintInBlock.ForEach([&](const FLocation8& CellSubLoc) { if ((Block.CoarseCellMask & FSpatialHash::FCellBlock::CalcCellMask(CellSubLoc.Coord)) != 0ULL) { // optionally test the cell bounds against the query // 1. Make local bounding box (we could do a global one but this is more GPU friendly) // Note: not expanded because the query is: FBox3f Box; Box.Min = FVector3f(CellSubLoc.Coord) * LevelCellSize; Box.Max = Box.Min + LevelCellSize; bool bIntersects = true; if (bTestCellVsQueryBounds) { if (!FMath::SphereAABBIntersection(BlockLocalSphere, Box)) { bIntersects = false; } } if (bIntersects) { uint32 CellId = Block.GetCellGridOffset(CellSubLoc.Coord); ResultConsumer.OnCellOverlap(CellId); } } }); } } })
```

<a id="sym-1541201"></a>

## FSceneCulling::TestSphere::__anon421091e00102

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.inl, строка 62 · function

```
FSceneCulling::TestSphere::__anon421091e00102(const FLocation64& BlockLoc)
```

Лямбда AST · строки 62–113

```
61 Захват лямбды — [&]
65 Объявляет — FSpatialHash::FBlockId BlockId = GlobalSpatialHash.FindId(FBlockLoc(BlockLoc));
66 Если (BlockId.IsValid())
68   Объявляет — const FSpatialHash::FCellBlock& Block = GlobalSpatialHash.GetByElementId(BlockId).Value;
69   Объявляет — FVector3d BlockWorldPos = FVector3d(BlockLoc.Coord) * double(BlockSize);
74   Объявляет — FSphere3f BlockLocalSphere(FVector3f(Sphere.Center - BlockWorldPos), float(Sphere.W) + (LevelCellSize * 0.5f));
76   Объявляет — FFootprint8 LightFootprintInBlock = ToBlockLocal(LightFootprint, BlockLoc);
80   Объявляет — uint64 LightCellMask = FSpatialHash::FCellBlock::BuildFootPrintMask(LightFootprintInBlock);
82   Если ((Block.CoarseCellMask & LightCellMask) != 0ULL)
84     Вызывает LightFootprintInBlock.ForEach([&](const FLocation8& CellSubLoc) { if ((Block.CoarseCellMask & FSpatialHash::FCellBlock::CalcCellMask(CellSubLoc.Coord)) != 0ULL) { // optionally test the cell bounds against the query // 1. Make local bounding box (we could do a global one but this is more GPU friendly) // Note: not expanded because the query is: FBox3f Box; Box.Min = FVector3f(CellSubLoc.Coord) * LevelCellSize; Box.Max = Box.Min + LevelCellSize; bool bIntersects = true; if (bTestCellVsQueryBounds) { if (!FMath::SphereAABBIntersection(BlockLocalSphere, Box)) { bIntersects = false; } } if (bIntersects) { uint32 CellId = Block.GetCellGridOffset(CellSubLoc.Coord); ResultConsumer.OnCellOverlap(CellId); } } })
```

<a id="sym-1541202"></a>

## FSceneCulling::TestSphere::__anon421091e00102::__anon421091e00202

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.inl, строка 85 · function

```
FSceneCulling::TestSphere::__anon421091e00102::__anon421091e00202(const FLocation8& CellSubLoc)
```

Лямбда AST · строки 85–110

```
84 Захват лямбды — [&]
86 Если ((Block.CoarseCellMask & FSpatialHash::FCellBlock::CalcCellMask(CellSubLoc.Coord)) != 0ULL)
91   Объявляет — FBox3f Box;
92   Записывает в Box.Min значение FVector3f(CellSubLoc.Coord) * LevelCellSize
93   Записывает в Box.Max значение Box.Min + LevelCellSize
95   Объявляет — bool bIntersects = true;
97   Если (bTestCellVsQueryBounds)
99     Если (!FMath::SphereAABBIntersection(BlockLocalSphere, Box))
101       Записывает в bIntersects значение false
104   Если (bIntersects)
106     Объявляет — uint32 CellId = Block.GetCellGridOffset(CellSubLoc.Coord);
107     Вызывает ResultConsumer.OnCellOverlap(CellId)
```

<a id="sym-1541203"></a>

## IsValidCell

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.inl, строка 117 · function

```
bool IsValidCell(const FCellHeader & CellHeader)
```

AST · строки 117–120

```
119 Возвращает CellHeader.bIsValid
```

<a id="sym-1541204"></a>

## IsValidCell

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.inl, строка 122 · function

```
bool IsValidCell(const FPackedCellHeader & CellHeader)
```

Результат определяет оператор != для левого операнда CellHeader.Packed0 и правого операнда 0u.

AST · строки 122–126

```
125 Возвращает CellHeader.Packed0 != 0u
```

<a id="sym-1541205"></a>

## UnpackCellHeader

Source/Runtime/Renderer/Private/SceneCulling/SceneCulling.inl, строка 128 · function

```
FCellHeader UnpackCellHeader(const FPackedCellHeader & Packed)
```

AST · строки 128–142

```
130 Объявляет — const uint64& Bits = reinterpret_cast<const uint64&>(Packed);
131 Объявляет — FCellHeader CellHeader;
132 Записывает в CellHeader.ItemChunksOffset значение uint32(Bits >> (2u * INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS)) & ((1u << INSTANCE_HIERARCHY_CELL_HEADER_OFFSET_BITS) - 1u)
133 Записывает в CellHeader.NumStaticChunks значение uint32(Bits >> INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS) & ((1u << INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS) - 1u)
134 Записывает в CellHeader.NumDynamicChunks значение uint32(Bits) & ((1u << INSTANCE_HIERARCHY_CELL_HEADER_COUNT_BITS) - 1u)
135 Записывает в CellHeader.bIsValid значение CellHeader.NumDynamicChunks != 0u
136 Если (CellHeader.bIsValid)
138   Обновляет CellHeader.NumDynamicChunks операцией -= с 1u
140 Записывает в CellHeader.NumItemChunks значение CellHeader.NumDynamicChunks + CellHeader.NumStaticChunks
141 Возвращает CellHeader
```

<a id="sym-1541206"></a>

## FSceneCullingRenderer::PreVisibilityTasks

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 36 · function

```
void FSceneCullingRenderer::PreVisibilityTasks(FRDGBuilder & GraphBuilder)
```

AST · строки 36–67

```
38 Записывает в bIsHierarchicalCPUCullingActive значение SceneCulling.bHierarchicalCPUCullingEnabled && SceneCulling.GetMaxHashGroupLODOffset() > 0
39 Записывает в bUseExplicitBounds значение CVarUseExplicitBoundsForCulling.GetValueOnRenderThread()
42 Если (bIsHierarchicalCPUCullingActive)
44   Объявляет — FSceneRendererBase& SceneRenderer = GetSceneRenderer();
46   Вызывает PrimaryCullingQueries.Reserve(SceneRenderer.Views.Num())
47   Перебор — for (const FViewInfo& View : SceneRenderer.Views)
49     Вызывает PrimaryCullingQueries.Add(CreateHierarchicalCullingQuery(FCullingVolume(View.GetCullingFrustum())))
53   Объявляет — FScene& Scene = SceneCulling.Scene;
54   Вызывает PrimitivesWithHierachicalCullingInfoMap.SetNum(Scene.Primitives.Num(), false)
56   Перебор — for (const auto& InfoItem : SceneCulling.CPUCullingInfos)
58     Объявляет — FPersistentPrimitiveIndex PersistentPrimitiveIndex = InfoItem.Key;
60     Объявляет — int32 Index = Scene.GetPrimitiveIndex(PersistentPrimitiveIndex);
61     Если (Scene.Primitives.IsValidIndex(Index) && !InfoItem.Value.Items.IsEmpty())
63       Записывает в PrimitivesWithHierachicalCullingInfoMap[Index] значение true
```

<a id="sym-1541207"></a>

## FSceneCullingRenderer::GetShaderParameters

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 69 · function

```
FInstanceHierarchyParameters & FSceneCullingRenderer::GetShaderParameters(FRDGBuilder & GraphBuilder)
```

Границы Ctags · строки 69–109

```
72 Вызывает SceneCulling.EndUpdate(GraphBuilder, true)
75 Если (CellHeadersRDG == nullptr)
77   Записывает в CellBlockDataRDG значение SceneCulling.CellBlockDataBuffer.Register(GraphBuilder)
78   Записывает в CellHeadersRDG значение SceneCulling.CellHeadersBuffer.Register(GraphBuilder)
79   Записывает в ItemChunksRDG значение SceneCulling.ItemChunksBuffer.Register(GraphBuilder)
80   Записывает в InstanceIdsRDG значение SceneCulling.InstanceIdsBuffer.Register(GraphBuilder)
81   Записывает в UsedChunkIdMaskRDG значение GraphBuilder.RegisterExternalBuffer(SceneCulling.UsedChunkIdMaskBuffer)
82   Записывает в ExplicitChunkBoundsRDG значение SceneCulling.ExplicitChunkBoundsBuffer.Register(GraphBuilder)
83   Записывает в ExplicitChunkCellIdsRDG значение SceneCulling.ExplicitChunkCellIdsBuffer.Register(GraphBuilder)
85   Ветка препроцессора — #if 0
87     Записывает в CellBlockDataRDG значение CreateStructuredBuffer(GraphBuilder, TEXT("SceneCulling.BlockData"), SceneCulling.CellBlockData)
88     Записывает в CellHeadersRDG значение CreateStructuredBuffer(GraphBuilder, TEXT("SceneCulling.CellHeaders"), SceneCulling.CellHeaders)
89     Записывает в ItemChunksRDG значение CreateStructuredBuffer(GraphBuilder, TEXT("SceneCulling.ItemChunks"), SceneCulling.PackedCellChunkData)
90     Записывает в InstanceIdsRDG значение CreateStructuredBuffer(GraphBuilder, TEXT("SceneCulling.Items"), SceneCulling.PackedCellData)
93   Записывает в ShaderParameters.NumCellsPerBlockLog2 значение FSpatialHash::NumCellsPerBlockLog2
94   Записывает в ShaderParameters.CellBlockDimLog2 значение FSpatialHash::CellBlockDimLog2
95   Записывает в ShaderParameters.LocalCellCoordMask значение (1U << FSpatialHash::CellBlockDimLog2) - 1U
96   Записывает в ShaderParameters.FirstLevel значение SceneCulling.SpatialHash.GetFirstLevel()
97   Записывает в ShaderParameters.bCullChunkViewDistance значение CvarSceneCullingCullChunkViewDistance.GetValueOnRenderThread()
98   Записывает в ShaderParameters.InstanceHierarchyCellBlockData значение GraphBuilder.CreateSRV(CellBlockDataRDG)
99   Записывает в ShaderParameters.InstanceHierarchyCellHeaders значение GraphBuilder.CreateSRV(CellHeadersRDG)
100   Записывает в ShaderParameters.InstanceIds значение GraphBuilder.CreateSRV(InstanceIdsRDG)
101   Записывает в ShaderParameters.UsedChunkIdMask значение GraphBuilder.CreateSRV(UsedChunkIdMaskRDG)
102   Записывает в ShaderParameters.InstanceHierarchyItemChunks значение GraphBuilder.CreateSRV(ItemChunksRDG)
103   Записывает в ShaderParameters.ExplicitChunkBounds значение GraphBuilder.CreateSRV(ExplicitChunkBoundsRDG)
104   Записывает в ShaderParameters.ExplicitChunkCellIds значение GraphBuilder.CreateSRV(ExplicitChunkCellIdsRDG)
105   Записывает в ShaderParameters.NumAllocatedChunks значение SceneCulling.CellChunkIdAllocator.GetMaxSize()
108 Возвращает ShaderParameters
```

<a id="sym-1541208"></a>

## FSceneCullingRenderer::CullInstances

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 111 · function

```
FSceneInstanceCullingQuery * FSceneCullingRenderer::CullInstances(FRDGBuilder & GraphBuilder,const TConstArrayView<FConvexVolume> & ViewCullVolumes)
```

AST · строки 111–133

```
113 Вызывает SCOPED_NAMED_EVENT(FSceneCullingRenderer_CullInstances, FColor::Emerald)
115 Если (SceneCulling.IsEnabled())
117   Объявляет — FSceneInstanceCullingQuery* Query = GraphBuilder.AllocObject<FSceneInstanceCullingQuery>(*this);
119   Цикл — for (int32 Index = 0; Index < ViewCullVolumes.Num(); ++Index)
121     Объявляет — FCullingVolume CullingVolume;
123     Записывает в CullingVolume.WorldToVolumeTranslation значение FVector3d::ZeroVector
124     Записывает в CullingVolume.ConvexVolume значение ViewCullVolumes[Index]
125     Вызывает Query->Add(Index, 1, CullingVolume)
128   Вызывает Query->Dispatch(GraphBuilder)
130   Возвращает Query
132 Возвращает nullptr
```

<a id="sym-1541209"></a>

## FSceneCullingDebugRender_CS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 138 · prototype

```
FSceneCullingDebugRender_CS::DECLARE_GLOBAL_SHADER(FSceneCullingDebugRender_CS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1541210"></a>

## FSceneCullingDebugRender_CS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 139 · prototype

```
FSceneCullingDebugRender_CS::SHADER_USE_PARAMETER_STRUCT(FSceneCullingDebugRender_CS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1541211"></a>

## FSceneCullingDebugRender_CS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 143 · function

```
bool FSceneCullingDebugRender_CS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат DoesPlatformSupportNanite с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает DoesPlatformSupportNanite(Parameters.Platform)
```

<a id="sym-1541212"></a>

## FSceneCullingDebugRender_CS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 148 · function

```
void FSceneCullingDebugRender_CS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 148–154

```
150 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
152 Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), 1)
153 Вызывает OutEnvironment.SetDefine(TEXT("NUM_THREADS_PER_GROUP"), NumThreadsPerGroup)
```

<a id="sym-1541213"></a>

## FSceneCullingRenderer::DebugRender

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 170 · function

```
void FSceneCullingRenderer::DebugRender(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views)
```

AST · строки 170–232

```
172 Ветка препроцессора — #if !UE_BUILD_SHIPPING
173   Объявляет — int32 MaxCellCount = SceneCulling.CellHeaders.Num();
175   Объявляет — int32 DebugMode = CVarSceneCullingDebugRenderMode.GetValueOnRenderThread();
176   Если (DebugMode != 0 && MaxCellCount > 0)
179     Вызывает ShaderPrint::SetEnabled(true)
182     Вызывает ShaderPrint::RequestSpaceForLines(MaxCellCount * 12 * Views.Num())
186     Объявляет — TBitArray<> ValidCellsMask(false, MaxCellCount);
187     Цикл — for (int32 Index = 0; Index < MaxCellCount; ++Index)
189       Записывает в ValidCellsMask[Index] значение IsValidCell(SceneCulling.CellHeaders[Index])
191     Объявляет — FRDGBuffer* ValidCellsMaskRdg = CreateStructuredBuffer(GraphBuilder, TEXT("SceneCulling.Debug.ValidCellsMaskRdg"), TConstArrayView<uint32>(ValidCellsMask.GetData(), FBitSet::CalculateNumWords(ValidCellsMask.Num())));
193     Перебор — for (auto &View : Views)
195       Если (ShaderPrint::IsEnabled(View.ShaderPrintData))
197         Объявляет — FRDGBufferRef DrawCellInfoCounterRDG = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(4, 1), TEXT("SceneCulling.Debug.DrawCellInfoCounter"));
198         Объявляет — FRDGBufferUAVRef DrawCellInfoCounterUAV = GraphBuilder.CreateUAV(DrawCellInfoCounterRDG);
199         Вызывает AddClearUAVPass(GraphBuilder, DrawCellInfoCounterUAV, 0u)
201         Объявляет — FSceneCullingDebugRender_CS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSceneCullingDebugRender_CS::FParameters>();
202         Вызывает ShaderPrint::SetParameters(GraphBuilder, PassParameters->ShaderPrintUniformBuffer)
203         Записывает в PassParameters->InstanceHierarchyParameters значение GetShaderParameters(GraphBuilder)
204         Записывает в PassParameters->MaxCells значение MaxCellCount
205         Записывает в PassParameters->ValidCellsMask значение GraphBuilder.CreateSRV(ValidCellsMaskRdg)
206         Записывает в PassParameters->DebugMode значение DebugMode
207         Объявляет — FVector PickingRayStart(ForceInit);
208         Объявляет — FVector PickingRayDir(ForceInit);
209         Объявляет — FIntPoint CursorPos = View.CursorPos;
210         Если (CursorPos.GetMin() < 0)
212           Записывает в CursorPos значение View.ViewRect.Size() / 2
214         Вызывает View.DeprojectFVector2D(CursorPos, PickingRayStart, PickingRayDir)
215         Записывает в PassParameters->PickingRayStart значение FVector3f(PickingRayStart)
216         Записывает в PassParameters->PickingRayEnd значение FVector3f(PickingRayStart + PickingRayDir * WORLD_MAX)
217         Записывает в PassParameters->RWDrawCellInfoCounter значение DrawCellInfoCounterUAV
219         Объявляет — auto ComputeShader = View.ShaderMap->GetShader<FSceneCullingDebugRender_CS>();
221         Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("SceneCullingDebugRender"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCountWrapped(MaxCellCount, FSceneCullingDebugRender_CS::NumThreadsPerGroup) )
```

<a id="sym-1541214"></a>

## FSceneCullingRenderer::CreateInstanceQuery

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 234 · function

```
FSceneInstanceCullingQuery * FSceneCullingRenderer::CreateInstanceQuery(FRDGBuilder & GraphBuilder)
```

AST · строки 234–244

```
236 Вызывает SCOPED_NAMED_EVENT(FSceneCullingRenderer_CullInstances, FColor::Emerald)
238 Если (SceneCulling.IsEnabled())
240   Объявляет — FSceneInstanceCullingQuery* Query = GraphBuilder.AllocObject<FSceneInstanceCullingQuery>(*this);
241   Возвращает Query
243 Возвращает nullptr
```

<a id="sym-1541215"></a>

## FSceneInstanceCullingQuery::AddViewDrawGroup

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 246 · function

```
int32 FSceneInstanceCullingQuery::AddViewDrawGroup(uint32 FirstPrimaryView,uint32 NumPrimaryViews)
```

AST · строки 246–260

```
248 Вызывает check(!CullingResult)
249 Вызывает check(!AsyncTaskHandle.IsValid())
251 Если (SceneCullingRenderer.IsEnabled())
253   Объявляет — FViewDrawGroup ViewDrawGroup;
254   Записывает в ViewDrawGroup.FirstView значение FirstPrimaryView
255   Записывает в ViewDrawGroup.NumViews значение NumPrimaryViews
256   Объявляет — int32 ViewGroupId = ViewDrawGroups.Add(ViewDrawGroup);
257   Возвращает ViewGroupId
259 Возвращает INDEX_NONE
```

<a id="sym-1541216"></a>

## FSceneInstanceCullingQuery::Add

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 262 · function

```
void FSceneInstanceCullingQuery::Add(uint32 FirstPrimaryView,uint32 NumPrimaryViews,const FCullingVolume & CullingVolume)
```

AST · строки 262–274

```
264 Вызывает check(!CullingResult)
265 Вызывает check(!AsyncTaskHandle.IsValid())
267 Если (SceneCullingRenderer.IsEnabled())
269   Объявляет — FCullingJob Job;
270   Записывает в Job.CullingVolume значение CullingVolume
271   Записывает в Job.ViewGroupId значение AddViewDrawGroup(FirstPrimaryView, NumPrimaryViews)
272   Вызывает CullingJobs.Add(Job)
```

<a id="sym-1541217"></a>

## FSceneInstanceCullingQuery::Dispatch

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 276 · function

```
void FSceneInstanceCullingQuery::Dispatch(FRDGBuilder & GraphBuilder,bool bInAllowAsync)
```

AST · строки 276–300

```
278 Вызывает check(!CullingResult)
279 Вызывает check(!AsyncTaskHandle.IsValid())
281 Объявляет — const bool bAllowAsync = SceneCullingRenderer.SceneCulling.bUseAsyncUpdate && bInAllowAsync;
283 Если (!CullingJobs.IsEmpty())
286   Объявляет — UE::Tasks::FTask UpdateTaskHandle = SceneCullingRenderer.SceneCulling.GetUpdateTaskHandle();
287   Если (!bAllowAsync && UpdateTaskHandle.IsValid())
289     Вызывает UpdateTaskHandle.Wait()
292   Записывает в CullingResult значение GraphBuilder.AllocObject<FSceneInstanceCullResult>()
294   Записывает в AsyncTaskHandle значение GraphBuilder.AddSetupTask([this]() { ComputeResult(); }, nullptr, TArray<UE::Tasks::FTask>{ UpdateTaskHandle }, UE::Tasks::ETaskPriority::High, bAllowAsync)
```

<a id="sym-1541218"></a>

## FSceneInstanceCullingQuery::Dispatch::__anon55021f970102

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 295 · function

```
FSceneInstanceCullingQuery::Dispatch::__anon55021f970102()
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [this]
296 Вызывает ComputeResult()
```

<a id="sym-1541219"></a>

## FSceneInstanceCullingQuery::Dispatch::__anon55021f970202

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 298 · function

```
FSceneInstanceCullingQuery::Dispatch::__anon55021f970202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1541219)

<a id="sym-1541220"></a>

## FSceneInstanceCullingQuery::GetResult

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 302 · function

```
FSceneInstanceCullResult * FSceneInstanceCullingQuery::GetResult()
```

AST · строки 302–312

```
304 Вызывает SCOPED_NAMED_EVENT(FSceneInstanceCullingQuery_GetResult, FColor::Emerald)
306 Если (AsyncTaskHandle.IsValid())
308   Вызывает AsyncTaskHandle.Wait()
311 Возвращает CullingResult
```

<a id="sym-1541221"></a>

## FSceneInstanceCullingQuery::ComputeResult

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 314 · function

```
void FSceneInstanceCullingQuery::ComputeResult()
```

AST · строки 314–363

```
316 Вызывает SCOPED_NAMED_EVENT(FSceneInstanceCullingQuery_ComputeResult, FColor::Emerald)
318 Объявляет — const FSceneCulling& SceneCulling = SceneCullingRenderer.SceneCulling;
320 Перебор — for (const FCullingJob& CullingJob : CullingJobs)
322   Если (SceneCulling.IsSmallCullingVolume(CullingJob.CullingVolume))
324     Операция — struct FResultConsumer { FSceneInstanceCullResult* CullingResult; uint32 ViewGroupId; const TArray<FPackedCellHeader>& CellHeaders; void OnCellOverlap(uint32 CellId) { FCellHeader CellHeader = UnpackCellHeader(CellHeaders[CellId]); if (IsValidCell(CellHeader)) { CullingResult->CellChunkDraws.Add(FCellChunkDraw{ CellHeader.ItemChunksOffset, ViewGroupId }, CellHeader.NumItemChunks); } } }
340     Объявляет — FResultConsumer ResultConsumer { CullingResult, CullingJob.ViewGroupId, SceneCulling.CellHeaders };
342     Вызывает SceneCulling.TestSphere(CullingJob.CullingVolume.Sphere, ResultConsumer)
344   Иначе
347     Вызывает CullingResult->ChunkCullViewGroupIds.Add(CullingJob.ViewGroupId)
352 Вызывает CullingResult->CellChunkDraws.FinalizeBatches()
353 Записывает в CullingResult->NumAllocatedChunks значение SceneCulling.CellChunkIdAllocator.GetMaxSize()
355 Записывает в CullingResult->MaxOccludedChunkDraws значение SceneCulling.CellChunkIdAllocator.GetSparselyAllocatedSize() * CullingResult->ChunkCullViewGroupIds.Num() + CullingResult->CellChunkDraws.GetTotalChildren()
357 Записывает в CullingResult->UncullableNumItemChunks значение SceneCullingRenderer.SceneCulling.UncullableNumItemChunks
359 Обновляет CullingResult->NumInstanceGroups операцией += с CullingResult->MaxOccludedChunkDraws + CullingResult->UncullableNumItemChunks * CullingJobs.Num()
361 Записывает в CullingResult->UncullableItemChunksOffset значение SceneCullingRenderer.SceneCulling.UncullableItemChunksOffset
362 Записывает в CullingResult->SceneCullingRenderer значение &SceneCullingRenderer
```

<a id="sym-1541222"></a>

## FSceneInstanceCullingQuery::ComputeResult::FResultConsumer::OnCellOverlap

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 330 · function

```
void FSceneInstanceCullingQuery::ComputeResult::FResultConsumer::OnCellOverlap(uint32 CellId)
```

AST · строки 330–337

```
332 Объявляет — FCellHeader CellHeader = UnpackCellHeader(CellHeaders[CellId]);
333 Если (IsValidCell(CellHeader))
335   Вызывает CullingResult->CellChunkDraws.Add(FCellChunkDraw{ CellHeader.ItemChunksOffset, ViewGroupId }, CellHeader.NumItemChunks)
```

<a id="sym-1541223"></a>

## FSceneInstanceCullingQuery::FSceneInstanceCullingQuery

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 365 · function

```
FSceneInstanceCullingQuery::FSceneInstanceCullingQuery(FSceneCullingRenderer & InSceneCullingRenderer)
```

AST · строки 365–368

```
366 Инициализирует — : SceneCullingRenderer(InSceneCullingRenderer)
367 Пустое тело функции.
```

<a id="sym-1541224"></a>

## FSceneCullingRendererHierarchicalCullingQuery::ComputeCulling

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 370 · function

```
TOptional<FLODMask> FSceneCullingRendererHierarchicalCullingQuery::ComputeCulling(int32 ScenePrimitiveIndex,const FBoxSphereBounds & PrimitiveBounds,const FSceneView & View,int32 ForcedLODLevel,const FDesiredLODLevel & DesiredLODLevel,float LODScale)
```

AST · строки 370–472

```
372 Объявляет — const FScene& Scene = SceneCullingRenderer.SceneCulling.Scene;
373 Вызывает check(Scene.Primitives.IsValidIndex(ScenePrimitiveIndex))
374 Если (!SceneCullingRenderer.PrimitivesWithHierachicalCullingInfoMap[ScenePrimitiveIndex])
376   Возвращает TOptional<FLODMask>{}
380 Объявляет — const FSceneView& LODView = GetLODView(View);
382 Объявляет — const FMatrix& ProjMatrix = LODView.ViewMatrices.GetViewToClip();
383 Объявляет — const float ScreenMultipleForLOD = FMath::Max(ProjMatrix.M[0][0], ProjMatrix.M[1][1]) / LODScale;
384 Объявляет — const FVector ViewOriginForLOD = LODView.ViewMatrices.GetViewOrigin();
386 Объявляет — const FPrimitiveSceneInfo* PrimitiveSceneInfo = Scene.Primitives[ScenePrimitiveIndex];
387 Объявляет — const float InstanceSphereRadius = PrimitiveSceneInfo->GpuLodInstanceRadius;
390 Вызывает check(InstanceSphereRadius > 0.0f)
393 Объявляет — const FSceneCulling::FPrimitiveCullingInfo* CullingInfoPtr = GetCullingInfo(PrimitiveSceneInfo->GetPersistentIndex());
394 Вызывает check(CullingInfoPtr != nullptr)
395 Объявляет — const FSceneCulling::FPrimitiveCullingInfo& CullingInfo = *CullingInfoPtr;
396 Вызывает check(!CullingInfo.Items.IsEmpty())
398 Объявляет — bool bHasMinMaxDist = CullingInfo.MaxInstanceDrawDistance >= 0.0f;
400 Объявляет — const float MaxDrawDistSquared = bHasMinMaxDist ? FMath::Square(CullingInfo.MaxInstanceDrawDistance * GetCachedScalabilityCVars().ViewDistanceScale) : std::numeric_limits<float>::max();
402 Объявляет — const bool bUseExplicit = SceneCullingRenderer.bUseExplicitBounds && CullingInfo.Items[0].ExplicitBounds.Min.X < CullingInfo.Items[0].ExplicitBounds.Max.X;
403 Объявляет — float NearDist = std::numeric_limits<float>::max();
404 Объявляет — float FarDist = 0.0f;
405 Цикл — for (int32 ItemIndex = 0; ItemIndex < CullingInfo.Items.Num(); ++ItemIndex)
407   Объявляет — const auto& Item = CullingInfo.Items[ItemIndex];
409   Объявляет — FVector3d CullCenter = FSceneCulling::FSpatialHash::CalcCellCenter(Item.Location);
410   Объявляет — FVector3d CullExtent;
411   Объявляет — float CullBaseRadius;
413   Если (bUseExplicit && Item.ExplicitBounds.Min.X < Item.ExplicitBounds.Max.X)
416     Обновляет CullCenter операцией += с FVector3d(Item.ExplicitBounds.GetCenter())
417     Записывает в CullExtent значение FVector3d(Item.ExplicitBounds.GetExtent())
418     Записывает в CullBaseRadius значение Item.ExplicitBounds.GetExtent().Length()
420   Иначе
424     Объявляет — const float CellSize = float(FSceneCulling::FSpatialHash::GetCellSize(Item.Location.Level - 1));
425     Записывает в CullExtent значение FVector(CellSize + InstanceSphereRadius)
426     Записывает в CullBaseRadius значение CellSize * UE_SQRT_3
430   Объявляет — float MinDistanceSquared = FMath::Max(1.0f, ComputeSquaredDistanceFromBoxToPoint(CullCenter - CullExtent, CullCenter + CullExtent, ViewOriginForLOD));
432   Объявляет — bool bWithinMaxDrawDistance = MinDistanceSquared <= MaxDrawDistSquared;
433   Если (bWithinMaxDrawDistance && CullingVolume.IntersectBox(CullCenter, CullExtent))
435     Записывает в HashGroupVisibilityMask[CullingInfo.HashGroupVisibilityOffset * NumBitsPerDWORD + ItemIndex] значение true
438     Объявляет — float MinDistance = FMath::Sqrt(MinDistanceSquared);
439     Объявляет — float MaxDistance = MinDistance + CullBaseRadius * 2.0f;
441     Объявляет — FVector2f Footprint = FVector2f( ScreenMultipleForLOD * InstanceSphereRadius / MaxDistance, ScreenMultipleForLOD * InstanceSphereRadius / MinDistance);
445     Записывает в HashGroupMinMaxFootprints[CullingInfo.HashGroupLODOffset + ItemIndex] значение Footprint
447     Записывает в NearDist значение FMath::Min(NearDist, MinDistance)
448     Записывает в FarDist значение FMath::Max(FarDist, MaxDistance)
453 Если (FarDist <= 0.0f)
455   Возвращает FLODMask()
460 Объявляет — const FVector ToPrimNorm = (PrimitiveBounds.Origin - ViewOriginForLOD).GetSafeNormal(UE_SMALL_NUMBER, /*return arbitrary direction since it is only used to compute a distance in the end. */ FVector(0.0, 0.0, 1.0));
461 Объявляет — const FVector VirtualNearOrigin = ViewOriginForLOD + ToPrimNorm * NearDist;
462 Объявляет — const FVector VirtualFarOrigin = ViewOriginForLOD + ToPrimNorm * FarDist;
465 Объявляет — float MeshScreenSizeSquared = 0.0f;
466 Объявляет — const FLODMask MinLod = ComputeLODForMeshes(PrimitiveSceneInfo->StaticMeshRelevances, View, VirtualNearOrigin, InstanceSphereRadius, ForcedLODLevel, MeshScreenSizeSquared, DesiredLODLevel.LOD, LODScale);
467 Объявляет — const FLODMask MaxLod = ComputeLODForMeshes(PrimitiveSceneInfo->StaticMeshRelevances, View, VirtualFarOrigin, InstanceSphereRadius, ForcedLODLevel, MeshScreenSizeSquared, DesiredLODLevel.LOD, LODScale);
468 Объявляет — FLODMask Result;
469 Вызывает Result.SetLODRange(MinLod.LODIndex0, MaxLod.LODIndex0)
471 Возвращает Result
```

<a id="sym-1541225"></a>

## FSceneCullingRenderer::CreateHierarchicalCullingQuery

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 474 · function

```
FSceneCullingRendererHierarchicalCullingQuery * FSceneCullingRenderer::CreateHierarchicalCullingQuery(const FCullingVolume & InCullingVolume)
```

AST · строки 474–485

```
476 Если (UseHierarchicalCPUCulling())
478   Вызывает check(SceneCulling.GetMaxHashGroupVisibilityOffset() > 0)
479   Возвращает GetSceneRenderer().Allocator.Create<FSceneCullingRendererHierarchicalCullingQuery>( InCullingVolume, *this )
484 Возвращает nullptr
```

<a id="sym-1541226"></a>

## FSceneCullingRendererHierarchicalCullingQuery::FSceneCullingRendererHierarchicalCullingQuery

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 487 · function

```
FSceneCullingRendererHierarchicalCullingQuery::FSceneCullingRendererHierarchicalCullingQuery(const FCullingVolume & InCullingVolume,FSceneCullingRenderer & InSceneCullingRenderer)
```

AST · строки 487–493

```
488 Инициализирует — : CullingVolume(InCullingVolume) , SceneCullingRenderer(InSceneCullingRenderer) , HashGroupVisibilityMask(false, SceneCullingRenderer.SceneCulling.GetMaxHashGroupVisibilityOffset())
492 Вызывает HashGroupMinMaxFootprints.SetNum(SceneCullingRenderer.SceneCulling.GetMaxHashGroupLODOffset())
```

<a id="sym-1541227"></a>

## FSceneCullingRendererHierarchicalCullingQuery::GetCullingInfo

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.cpp, строка 495 · function

```
const FSceneCulling::FPrimitiveCullingInfo * FSceneCullingRendererHierarchicalCullingQuery::GetCullingInfo(FPersistentPrimitiveIndex PersistentPrimitiveIndex)
```

Возвращает результат SceneCullingRenderer.SceneCulling.GetCullingInfo с аргументами PersistentPrimitiveIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает SceneCullingRenderer.SceneCulling.GetCullingInfo(PersistentPrimitiveIndex)
```

<a id="sym-1541228"></a>

## FSceneCullingRenderer::DECLARE_SCENE_EXTENSION_RENDERER

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 38 · prototype

```
FSceneCullingRenderer::DECLARE_SCENE_EXTENSION_RENDERER(FSceneCullingRenderer,FSceneCulling)
```

[Одноимённые определения макроса](macros.md#macro-361)

<a id="sym-1541229"></a>

## FSceneCullingRenderer::FSceneCullingRenderer

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 43 · function

```
FSceneCullingRenderer::FSceneCullingRenderer(FSceneRendererBase & InSceneRenderer,FSceneCulling & InSceneCulling)
```

AST · строки 43–43

```
43 Инициализирует — : ISceneExtensionRenderer(InSceneRenderer), SceneCulling(InSceneCulling)
43 Пустое тело функции.
```

<a id="sym-1541230"></a>

## FSceneCullingRenderer::PreVisibilityTasks

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 46 · prototype

```
void FSceneCullingRenderer::PreVisibilityTasks(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541206)

Комментарий исходника

```
~ Begin ISceneExtensionRenderer Interface.
```

<a id="sym-1541231"></a>

## FSceneCullingRenderer::IsEnabled

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 49 · function

```
bool FSceneCullingRenderer::IsEnabled() const
```

Возвращает результат SceneCulling.IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает SceneCulling.IsEnabled()
```

<a id="sym-1541232"></a>

## FSceneCullingRenderer::GetShaderParameters

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 54 · prototype

```
FInstanceHierarchyParameters & FSceneCullingRenderer::GetShaderParameters(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541207)

Комментарий исходника

```
Getting the shader parameters forces a sync wrt the hierarchy update, since we need to resize the GPU buffers at this point.
```

<a id="sym-1541233"></a>

## FSceneCullingRenderer::CullInstances

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 60 · prototype

```
FSceneInstanceCullingQuery * FSceneCullingRenderer::CullInstances(FRDGBuilder & GraphBuilder,const TConstArrayView<FConvexVolume> & ViewCullVolumes)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541208)

Комментарий исходника

```
Create and dispatch a culling query for a set of views that has a 1:1 mapping from culling volume to view index
May run async.
```

<a id="sym-1541234"></a>

## FSceneCullingRenderer::CullInstances

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 61 · function

```
FSceneInstanceCullingQuery * FSceneCullingRenderer::CullInstances(FRDGBuilder & GraphBuilder,const FConvexVolume & ViewCullVolume)
```

AST · строки 61–61

```
61 Возвращает CullInstances(GraphBuilder, TConstArrayView<FConvexVolume>(&ViewCullVolume, 1))
```

<a id="sym-1541235"></a>

## FSceneCullingRenderer::CreateInstanceQuery

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 66 · prototype

```
FSceneInstanceCullingQuery * FSceneCullingRenderer::CreateInstanceQuery(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541214)

Комментарий исходника

```
Create a query that is not immediately dispatched, such that jobs can be added first.
```

<a id="sym-1541236"></a>

## FSceneCullingRenderer::DebugRender

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 70 · prototype

```
void FSceneCullingRenderer::DebugRender(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541213)

<a id="sym-1541237"></a>

## FSceneCullingRenderer::UseHierarchicalCPUCulling

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 75 · function

```
bool FSceneCullingRenderer::UseHierarchicalCPUCulling() const
```

AST · строки 75–75

```
75 Возвращает bIsHierarchicalCPUCullingActive
```

<a id="sym-1541238"></a>

## FSceneCullingRenderer::CreateHierarchicalCullingQuery

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 81 · prototype

```
FSceneCullingRendererHierarchicalCullingQuery * FSceneCullingRenderer::CreateHierarchicalCullingQuery(const FCullingVolume & InCullingVolume)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541225)

Комментарий исходника

```
Create a query for hierarchical CPU instance culling with a lifetime managed by FSceneRenderer::Allocator.
Safe to call from multiple threads.
```

<a id="sym-1541239"></a>

## FSceneCullingRenderer::GetPrimaryViewHierarchicalCullingQuery

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 86 · function

```
FSceneCullingRendererHierarchicalCullingQuery * FSceneCullingRenderer::GetPrimaryViewHierarchicalCullingQuery(int32 ViewIndex)
```

AST · строки 86–93

```
88 Если (PrimaryCullingQueries.IsValidIndex(ViewIndex))
90   Возвращает PrimaryCullingQueries[ViewIndex]
92 Возвращает nullptr
```

<a id="sym-1541240"></a>

## FSceneInstanceCullingQuery::FSceneInstanceCullingQuery

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 120 · prototype

```
FSceneInstanceCullingQuery::FSceneInstanceCullingQuery(FSceneCullingRenderer & InSceneCullingRenderer)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541223)

<a id="sym-1541241"></a>

## FSceneInstanceCullingQuery::AddViewDrawGroup

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 125 · prototype

```
int32 FSceneInstanceCullingQuery::AddViewDrawGroup(uint32 FirstPrimaryView,uint32 NumPrimaryViews)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541215)

Комментарий исходника

```
Add a view-group without culling job to the query. The return value is the index of the view-group.
```

<a id="sym-1541242"></a>

## FSceneInstanceCullingQuery::Add

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 130 · prototype

```
void FSceneInstanceCullingQuery::Add(uint32 FirstPrimaryView,uint32 NumPrimaryViews,const FCullingVolume & CullingVolume)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541216)

Комментарий исходника

```
Add a job for a view-group to the query.
```

<a id="sym-1541243"></a>

## FSceneInstanceCullingQuery::Dispatch

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 135 · prototype

```
void FSceneInstanceCullingQuery::Dispatch(FRDGBuilder & GraphBuilder,bool bAllowAsync=true)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541217)

Комментарий исходника

```
Run culling job.
```

<a id="sym-1541244"></a>

## FSceneInstanceCullingQuery::GetResult

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 138 · prototype

```
FSceneInstanceCullResult * FSceneInstanceCullingQuery::GetResult()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541220)

Комментарий исходника

```
Get GPU stuffs, TBD
```

<a id="sym-1541245"></a>

## FSceneInstanceCullingQuery::GetResultAsync

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 146 · function

```
FSceneInstanceCullResult * FSceneInstanceCullingQuery::GetResultAsync() const
```

AST · строки 146–146

```
146 Возвращает CullingResult
```

<a id="sym-1541246"></a>

## FSceneInstanceCullingQuery::IsAsync

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 152 · function

```
bool FSceneInstanceCullingQuery::IsAsync() const
```

AST · строки 152–152

```
152 Возвращает AsyncTaskHandle.IsValid() && !AsyncTaskHandle.IsCompleted()
```

<a id="sym-1541247"></a>

## FSceneInstanceCullingQuery::GetAsyncTaskHandle

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 157 · function

```
UE::Tasks::FTask FSceneInstanceCullingQuery::GetAsyncTaskHandle() const
```

AST · строки 157–157

```
157 Возвращает AsyncTaskHandle
```

<a id="sym-1541248"></a>

## FSceneInstanceCullingQuery::GetSceneCullingRenderer

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 159 · function

```
FSceneCullingRenderer & FSceneInstanceCullingQuery::GetSceneCullingRenderer()
```

Границы Ctags · строки 159–159

```
159 Возвращает SceneCullingRenderer
```

<a id="sym-1541249"></a>

## FSceneInstanceCullingQuery::GetViewDrawGroups

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 161 · function

```
TConstArrayView<FViewDrawGroup> FSceneInstanceCullingQuery::GetViewDrawGroups() const
```

AST · строки 161–164

```
163 Возвращает ViewDrawGroups
```

<a id="sym-1541250"></a>

## FSceneInstanceCullingQuery::ComputeResult

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 167 · prototype

```
void FSceneInstanceCullingQuery::ComputeResult()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541221)

<a id="sym-1541251"></a>

## FSceneCullingRendererHierarchicalCullingQuery::FSceneCullingRendererHierarchicalCullingQuery

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 216 · prototype

```
FSceneCullingRendererHierarchicalCullingQuery::FSceneCullingRendererHierarchicalCullingQuery(const FCullingVolume & InCullingVolume,FSceneCullingRenderer & InSceneCullingRenderer)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541226)

<a id="sym-1541252"></a>

## FSceneCullingRendererHierarchicalCullingQuery::HasCullingInfo

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 223 · function

```
bool FSceneCullingRendererHierarchicalCullingQuery::HasCullingInfo(int32 ScenePrimitiveIndex) const
```

Возвращает результат индексирования SceneCullingRenderer.PrimitivesWithHierachicalCullingInfoMap значением ScenePrimitiveIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SceneCullingRenderer.PrimitivesWithHierachicalCullingInfoMap.

AST · строки 223–223

```
223 Возвращает SceneCullingRenderer.PrimitivesWithHierachicalCullingInfoMap[ScenePrimitiveIndex]
```

<a id="sym-1541253"></a>

## FSceneCullingRendererHierarchicalCullingQuery::GetCullingInfo

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 228 · prototype

```
const FSceneCulling::FPrimitiveCullingInfo * FSceneCullingRendererHierarchicalCullingQuery::GetCullingInfo(FPersistentPrimitiveIndex PersistentPrimitiveIndex)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541227)

<a id="sym-1541254"></a>

## FSceneCullingRendererHierarchicalCullingQuery::IsVisible

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 230 · function

```
bool FSceneCullingRendererHierarchicalCullingQuery::IsVisible(const FSceneCulling::FPrimitiveCullingInfo & PrimitiveCullingInfo,int32 SubIndex) const
```

AST · строки 230–233

```
232 Возвращает HashGroupVisibilityMask[PrimitiveCullingInfo.HashGroupVisibilityOffset * NumBitsPerDWORD + SubIndex]
```

<a id="sym-1541255"></a>

## FSceneCullingRendererHierarchicalCullingQuery::IsLODVisible

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 235 · function

```
bool FSceneCullingRendererHierarchicalCullingQuery::IsLODVisible(const FSceneCulling::FPrimitiveCullingInfo & PrimitiveCullingInfo,int32 SubIndex,const FVector2f & InCurrentLODRange)
```

AST · строки 235–239

```
237 Объявляет — const FVector2f& GroupMinMaxFootprint = HashGroupMinMaxFootprints[PrimitiveCullingInfo.HashGroupLODOffset + SubIndex];
238 Возвращает GroupMinMaxFootprint.X <= InCurrentLODRange.Y && GroupMinMaxFootprint.Y >= InCurrentLODRange.X
```

<a id="sym-1541256"></a>

## FSceneCullingRendererHierarchicalCullingQuery::ComputeCulling

Source/Runtime/Renderer/Private/SceneCulling/SceneCullingRenderer.h, строка 249 · prototype

```
TOptional<FLODMask> FSceneCullingRendererHierarchicalCullingQuery::ComputeCulling(int32 ScenePrimitiveIndex,const FBoxSphereBounds & PrimitiveBounds,const FSceneView & View,int32 ForcedLODLevel,const FDesiredLODLevel & DesiredLODLevel,float LODScale)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541224)

Комментарий исходника

```
Runs per-cell culling via ComputeCulling, then derives a tight LOD range from the union of
visible-cell footprints rather than the conservative full primitive bounds.
Returns empty if there is no per-cell culling data (caller should fall back to standard LOD path).
Returns a set-but-invalid FLODMask if all cells are culled (suppresses all draw calls).
Returns a set valid FLODMask with the tight LOD range otherwise.
Thread safe in the case that no two threads call with the same primitive.
```

<a id="sym-1541257"></a>

## FSceneExtensionRegistry::InitRegistry

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 11 · function

```
void FSceneExtensionRegistry::InitRegistry()
```

AST · строки 11–17

```
13 Если (!GlobalRegistry)
15   Записывает в GlobalRegistry значение new FSceneExtensionRegistry
```

<a id="sym-1541258"></a>

## FSceneExtensionRegistry::Register

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 19 · function

```
void FSceneExtensionRegistry::Register(ISceneExtensionFactory & Factory)
```

AST · строки 19–23

```
21 Записывает в Factory.ExtensionID значение Factories.Num()
22 Вызывает Factories.Add(&Factory)
```

<a id="sym-1541259"></a>

## FSceneExtensionRegistry::CreateExtensions

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 25 · function

```
TSparseArray<ISceneExtension * > FSceneExtensionRegistry::CreateExtensions(FScene & Scene)
```

AST · строки 25–42

```
27 Объявляет — TSparseArray<ISceneExtension*> Extensions;
28 Вызывает Extensions.Empty(Factories.Num())
30 Объявляет — int32 ExtensionID = 0;
31 Перебор — for (auto* Factory : Factories)
33   Вызывает checkSlow(Factory->GetExtensionID() == ExtensionID)
34   Если (auto Extension = Factory->CreateInstance(Scene))
36     Вызывает Extensions.EmplaceAt(ExtensionID, Extension)
38   Операция — ++ExtensionID
41 Возвращает Extensions
```

<a id="sym-1541260"></a>

## FSceneExtensions::Init

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 45 · function

```
void FSceneExtensions::Init(FScene & Scene)
```

AST · строки 45–52

```
47 Записывает в Extensions значение FSceneExtensionRegistry::Get().CreateExtensions(Scene)
48 Перебор — for (auto Extension : Extensions)
50   Вызывает Extension->InitExtension(Scene)
```

<a id="sym-1541261"></a>

## FSceneExtensions::Reset

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 54 · function

```
void FSceneExtensions::Reset()
```

AST · строки 54–61

```
56 Перебор — for (auto Extension : Extensions)
58   Операция — delete Extension
60 Вызывает Extensions.Reset()
```

<a id="sym-1541262"></a>

## FSceneExtensions::CreateUpdaters

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 63 · function

```
void FSceneExtensions::CreateUpdaters(FUpdaterList & OutUpdaters)
```

AST · строки 63–75

```
65 Вызывает OutUpdaters.Empty(Extensions.Num())
66 Цикл — for (auto It = Extensions.CreateIterator(); It; ++It)
68   Объявляет — const int32 Index = It.GetIndex();
69   Вызывает check(Index <= FSceneExtensionRegistry::Get().GetMaxRegistrationID())
70   Если (auto Updater = Extensions[Index]->CreateUpdater())
72     Вызывает OutUpdaters.EmplaceAt(Index, Updater)
```

<a id="sym-1541263"></a>

## FSceneExtensions::CreateRenderers

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 77 · function

```
void FSceneExtensions::CreateRenderers(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags,FRendererList & OutRenderers)
```

AST · строки 77–89

```
79 Вызывает OutRenderers.Empty(Extensions.Num())
80 Цикл — for (auto It = Extensions.CreateIterator(); It; ++It)
82   Объявляет — const int32 Index = It.GetIndex();
83   Вызывает check(Index <= FSceneExtensionRegistry::Get().GetMaxRegistrationID())
84   Если (auto Renderer = Extensions[Index]->CreateRenderer(InSceneRenderer, EngineShowFlags))
86     Вызывает OutRenderers.EmplaceAt(Index, Renderer)
```

<a id="sym-1541264"></a>

## FSceneExtensionsUpdaters::Begin

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 92 · function

```
void FSceneExtensionsUpdaters::Begin(FScene & InScene)
```

AST · строки 92–102

```
94 Вызывает checkf(!IsUpdating(), TEXT("Detected FSceneExtensionsUpdater Begin() without matching End()"))
96 Записывает в Scene значение &InScene
97 Вызывает Scene->SceneExtensions.CreateUpdaters(Updaters)
98 Перебор — for (auto Updater : Updaters)
100   Вызывает Updater->Begin(InScene)
```

<a id="sym-1541265"></a>

## FSceneExtensionsUpdaters::End

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 104 · function

```
void FSceneExtensionsUpdaters::End()
```

AST · строки 104–113

```
106 Перебор — for (auto Updater : Updaters)
108   Вызывает Updater->End()
109   Операция — delete Updater
111 Вызывает Updaters.Reset()
112 Записывает в Scene значение nullptr
```

<a id="sym-1541266"></a>

## FSceneExtensionsRenderers::Begin

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 116 · function

```
void FSceneExtensionsRenderers::Begin(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags,bool bInValidateCallbacks)
```

AST · строки 116–130

```
118 Записывает в bValidateCallbacks значение false
119 Вызывает ValidateAdvanceCallbackStage(ECallbackStage::Begin)
120 Вызывает checkf(!IsRendering(), TEXT("Detected FSceneExtensionsRenderer Begin() without matching End()"))
122 Записывает в SceneRenderer значение &InSceneRenderer
123 Вызывает check(SceneRenderer->Scene != nullptr)
125 Вызывает SceneRenderer->Scene->SceneExtensions.CreateRenderers(InSceneRenderer, EngineShowFlags, Renderers)
126 Перебор — for (auto Renderer : Renderers)
128   Вызывает Renderer->Begin(&InSceneRenderer)
```

<a id="sym-1541267"></a>

## FSceneExtensionsRenderers::End

Source/Runtime/Renderer/Private/SceneExtensions.cpp, строка 132 · function

```
void FSceneExtensionsRenderers::End()
```

AST · строки 132–142

```
134 Вызывает ValidateAdvanceCallbackStage(ECallbackStage::End)
135 Перебор — for (auto Renderer : Renderers)
137   Вызывает Renderer->End()
138   Операция — delete Renderer
140 Вызывает Renderers.Reset()
141 Записывает в SceneRenderer значение nullptr
```

<a id="sym-1541268"></a>

## ISceneExtension::ShouldCreateExtension

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 27 · function

```
bool ISceneExtension::ShouldCreateExtension(FScene & Scene)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-1541269"></a>

## ISceneExtension::ISceneExtension

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 29 · function

```
ISceneExtension::ISceneExtension(FScene & InScene)
```

AST · строки 29–29

```
29 Инициализирует — : Scene(InScene)
29 Пустое тело функции.
```

<a id="sym-1541270"></a>

## ISceneExtension::~ISceneExtension

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 30 · prototype

```
ISceneExtension::~ISceneExtension()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541271"></a>

## ISceneExtension::InitExtension

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 35 · function

```
void ISceneExtension::InitExtension(FScene & InScene)
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1541272"></a>

## ISceneExtension::CreateUpdater

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 36 · function

```
ISceneExtensionUpdater * ISceneExtension::CreateUpdater()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-1541273"></a>

## ISceneExtension::CreateRenderer

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 37 · function

```
ISceneExtensionRenderer * ISceneExtension::CreateRenderer(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-1541274"></a>

## ISceneExtensionUpdater::~ISceneExtensionUpdater

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 47 · prototype

```
ISceneExtensionUpdater::~ISceneExtensionUpdater()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541275"></a>

## ISceneExtensionUpdater::Begin

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 49 · function

```
void ISceneExtensionUpdater::Begin(FScene & InScene)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1541276"></a>

## ISceneExtensionUpdater::End

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 50 · function

```
void ISceneExtensionUpdater::End()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1541277"></a>

## ISceneExtensionUpdater::PostLightsUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 55 · function

```
void ISceneExtensionUpdater::PostLightsUpdate(FRDGBuilder & GraphBuilder,const FLightSceneChangeSet & LightSceneChangeSet)
```

Границы Ctags · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1541278"></a>

## ISceneExtensionUpdater::PreLightsUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 56 · function

```
void ISceneExtensionUpdater::PreLightsUpdate(FRDGBuilder & GraphBuilder,const FLightSceneChangeSet & LightSceneChangeSet)
```

Границы Ctags · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1541279"></a>

## ISceneExtensionUpdater::PreSceneUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 61 · function

```
void ISceneExtensionUpdater::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1541280"></a>

## ISceneExtensionUpdater::PostSceneUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 63 · function

```
void ISceneExtensionUpdater::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1541281"></a>

## ISceneExtensionUpdater::PostGPUSceneUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 64 · function

```
void ISceneExtensionUpdater::PostGPUSceneUpdate(FRDGBuilder & GraphBuilder)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1541282"></a>

## ISceneExtensionRenderer::ISceneExtensionRenderer

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 71 · function

```
ISceneExtensionRenderer::ISceneExtensionRenderer(FSceneRendererBase & InSceneRenderer)
```

AST · строки 71–71

```
71 Инициализирует — : SceneRendererInternal(InSceneRenderer)
71 Пустое тело функции.
```

<a id="sym-1541283"></a>

## ISceneExtensionRenderer::~ISceneExtensionRenderer

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 72 · prototype

```
ISceneExtensionRenderer::~ISceneExtensionRenderer()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541284"></a>

## ISceneExtensionRenderer::Begin

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 74 · function

```
void ISceneExtensionRenderer::Begin(FSceneRendererBase * InRenderer)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1541285"></a>

## ISceneExtensionRenderer::End

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 75 · function

```
void ISceneExtensionRenderer::End()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1541286"></a>

## ISceneExtensionRenderer::PreVisibilityTasks

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 83 · function

```
void ISceneExtensionRenderer::PreVisibilityTasks(FRDGBuilder & GraphBuilder)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1541287"></a>

## ISceneExtensionRenderer::PreInitViews

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 88 · function

```
void ISceneExtensionRenderer::PreInitViews(FRDGBuilder & GraphBuilder)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1541288"></a>

## ISceneExtensionRenderer::UpdateViewData

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 94 · function

```
void ISceneExtensionRenderer::UpdateViewData(FRDGBuilder & GraphBuilder,const FRendererViewDataManager & ViewDataManager)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1541289"></a>

## ISceneExtensionRenderer::UpdateSceneUniformBuffer

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 97 · function

```
void ISceneExtensionRenderer::UpdateSceneUniformBuffer(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniforms)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1541290"></a>

## ISceneExtensionRenderer::PreRender

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 102 · function

```
void ISceneExtensionRenderer::PreRender(FRDGBuilder & GraphBuilder)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1541291"></a>

## ISceneExtensionRenderer::PostRender

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 107 · function

```
void ISceneExtensionRenderer::PostRender(FRDGBuilder & GraphBuilder)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1541292"></a>

## ISceneExtensionRenderer::GetSceneRenderer

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 110 · function

```
FSceneRendererBase & ISceneExtensionRenderer::GetSceneRenderer()
```

Границы Ctags · строки 110–110

```
110 Возвращает SceneRendererInternal
```

<a id="sym-1541293"></a>

## ISceneExtensionFactory::~ISceneExtensionFactory

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 122 · prototype

```
ISceneExtensionFactory::~ISceneExtensionFactory()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541294"></a>

## ISceneExtensionFactory::CreateInstance

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 123 · prototype

```
ISceneExtension * ISceneExtensionFactory::CreateInstance(FScene & Scene)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1541295"></a>

## ISceneExtensionFactory::GetExtensionID

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 125 · function

```
const int32 ISceneExtensionFactory::GetExtensionID() const
```

AST · строки 125–125

```
125 Возвращает ExtensionID
```

<a id="sym-1541296"></a>

## FSceneExtensionRegistry::Get

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 135 · function

```
FSceneExtensionRegistry & FSceneExtensionRegistry::Get()
```

Границы Ctags · строки 135–139

```
137 Вызывает InitRegistry()
138 Возвращает *GlobalRegistry
```

<a id="sym-1541297"></a>

## FSceneExtensionRegistry::GetMaxRegistrationID

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 141 · function

```
int32 FSceneExtensionRegistry::GetMaxRegistrationID() const
```

AST · строки 141–141

```
141 Возвращает Factories.Num() - 1
```

<a id="sym-1541298"></a>

## FSceneExtensionRegistry::Register

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 142 · prototype

```
void FSceneExtensionRegistry::Register(ISceneExtensionFactory & Factory)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541258)

<a id="sym-1541299"></a>

## FSceneExtensionRegistry::CreateExtensions

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 143 · prototype

```
TSparseArray<ISceneExtension * > FSceneExtensionRegistry::CreateExtensions(FScene & Scene)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541259)

<a id="sym-1541300"></a>

## FSceneExtensionRegistry::InitRegistry

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 146 · prototype

```
void FSceneExtensionRegistry::InitRegistry()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541257)

<a id="sym-1541301"></a>

## FSceneExtensions::~FSceneExtensions

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 160 · function

```
FSceneExtensions::~FSceneExtensions()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает Reset()
```

<a id="sym-1541302"></a>

## FSceneExtensions::Init

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 162 · prototype

```
void FSceneExtensions::Init(FScene & Scene)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541260)

<a id="sym-1541303"></a>

## FSceneExtensions::Reset

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 163 · prototype

```
void FSceneExtensions::Reset()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541261)

<a id="sym-1541304"></a>

## FSceneExtensions::CreateUpdaters

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 164 · prototype

```
void FSceneExtensions::CreateUpdaters(FUpdaterList & OutUpdaters)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541262)

<a id="sym-1541305"></a>

## FSceneExtensions::CreateRenderers

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 165 · prototype

```
void FSceneExtensions::CreateRenderers(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags,FRendererList & OutRenderers)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541263)

<a id="sym-1541306"></a>

## FSceneExtensions::GetExtensionPtr

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 168 · function

```
TDerivedExtension * FSceneExtensions::GetExtensionPtr()
```

AST · строки 168–176

```
170 Объявляет — const int32 Index = TDerivedExtension::GetExtensionID();
171 Если (Extensions.IsValidIndex(Index))
173   Возвращает static_cast<TDerivedExtension*>(Extensions[Index])
175 Возвращает nullptr
```

<a id="sym-1541307"></a>

## FSceneExtensions::GetExtensionPtr

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 179 · function

```
const TDerivedExtension * FSceneExtensions::GetExtensionPtr() const
```

AST · строки 179–182

```
181 Возвращает const_cast<FSceneExtensions*>(this)->GetExtensionPtr<TDerivedExtension>()
```

<a id="sym-1541308"></a>

## FSceneExtensions::GetExtension

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 185 · function

```
TDerivedExtension & FSceneExtensions::GetExtension()
```

Границы Ctags · строки 185–190

```
187 Объявляет — TDerivedExtension* Extension = this->GetExtensionPtr<TDerivedExtension>();
188 Вызывает check(Extension != nullptr)
189 Возвращает *Extension
```

<a id="sym-1541309"></a>

## FSceneExtensions::GetExtension

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 193 · function

```
const TDerivedExtension & FSceneExtensions::GetExtension() const
```

Границы Ctags · строки 193–196

```
195 Возвращает const_cast<FSceneExtensions*>(this)->GetExtension<TDerivedExtension>()
```

<a id="sym-1541310"></a>

## FSceneExtensions::ForEachExtension

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 199 · function

```
void FSceneExtensions::ForEachExtension(const TFunc & F)
```

AST · строки 199–205

```
201 Перебор — for(auto Ext : Extensions)
203   Вызывает F(Ext)
```

<a id="sym-1541311"></a>

## FSceneExtensionsUpdaters::FSceneExtensionsUpdaters

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 217 · function

```
FSceneExtensionsUpdaters::FSceneExtensionsUpdaters()
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1541312"></a>

## FSceneExtensionsUpdaters::FSceneExtensionsUpdaters

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 218 · function

```
FSceneExtensionsUpdaters::FSceneExtensionsUpdaters(FScene & InScene)
```

Передаёт управление Begin с аргументами InScene. Сам вызов записан как отдельная инструкция.

AST · строки 218–218

```
218 Вызывает Begin(InScene)
```

<a id="sym-1541313"></a>

## FSceneExtensionsUpdaters::~FSceneExtensionsUpdaters

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 219 · function

```
FSceneExtensionsUpdaters::~FSceneExtensionsUpdaters()
```

Передаёт управление End без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 219–219

```
219 Вызывает End()
```

<a id="sym-1541314"></a>

## FSceneExtensionsUpdaters::Begin

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 221 · prototype

```
void FSceneExtensionsUpdaters::Begin(FScene & InScene)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541264)

<a id="sym-1541315"></a>

## FSceneExtensionsUpdaters::End

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 222 · prototype

```
void FSceneExtensionsUpdaters::End()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541265)

<a id="sym-1541316"></a>

## FSceneExtensionsUpdaters::IsUpdating

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 223 · function

```
bool FSceneExtensionsUpdaters::IsUpdating() const
```

Результат определяет оператор != для левого операнда Scene и правого операнда nullptr.

AST · строки 223–223

```
223 Возвращает Scene != nullptr
```

<a id="sym-1541317"></a>

## FSceneExtensionsUpdaters::GetUpdaterPtr

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 226 · function

```
TUpdater * FSceneExtensionsUpdaters::GetUpdaterPtr()
```

AST · строки 226–230

```
228 Объявляет — const int32 Index = TUpdater::FExtension::GetExtensionID();
229 Возвращает Updaters.IsValidIndex(Index) ? static_cast<TUpdater*>(Updaters[Index]) : nullptr
```

<a id="sym-1541318"></a>

## FSceneExtensionsUpdaters::GetUpdaterPtr

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 232 · function

```
const TUpdater * FSceneExtensionsUpdaters::GetUpdaterPtr() const
```

AST · строки 232–232

```
232 Возвращает const_cast<FSceneExtensionsUpdaters*>(this)->GetUpdaterPtr<TUpdater>()
```

<a id="sym-1541319"></a>

## FSceneExtensionsUpdaters::GetUpdater

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 234 · function

```
TUpdater & FSceneExtensionsUpdaters::GetUpdater()
```

Границы Ctags · строки 234–239

```
236 Объявляет — auto Updater = GetUpdaterPtr<TUpdater>();
237 Вызывает check(Updater != nullptr)
238 Возвращает *Updater
```

<a id="sym-1541320"></a>

## FSceneExtensionsUpdaters::GetUpdater

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 241 · function

```
const TUpdater & FSceneExtensionsUpdaters::GetUpdater() const
```

Границы Ctags · строки 241–241

```
241 Возвращает const_cast<FSceneExtensionsUpdaters*>(this)->GetUpdater<TUpdater>()
```

<a id="sym-1541321"></a>

## FSceneExtensionsUpdaters::PreLightsUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 244 · function

```
void FSceneExtensionsUpdaters::PreLightsUpdate(FRDGBuilder & GraphBuilder,const FLightSceneChangeSet & LightSceneChangeSet)
```

AST · строки 244–247

```
246 Перебор — for (auto Updater : Updaters)
246   Вызывает Updater->PreLightsUpdate(GraphBuilder, LightSceneChangeSet)
```

<a id="sym-1541322"></a>

## FSceneExtensionsUpdaters::PostLightsUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 249 · function

```
void FSceneExtensionsUpdaters::PostLightsUpdate(FRDGBuilder & GraphBuilder,const FLightSceneChangeSet & LightSceneChangeSet)
```

AST · строки 249–252

```
251 Перебор — for (auto Updater : Updaters)
251   Вызывает Updater->PostLightsUpdate(GraphBuilder, LightSceneChangeSet)
```

<a id="sym-1541323"></a>

## FSceneExtensionsUpdaters::PreSceneUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 254 · function

```
void FSceneExtensionsUpdaters::PreSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePreUpdateChangeSet & ChangeSet)
```

AST · строки 254–257

```
256 Перебор — for (auto Updater : Updaters)
256   Вызывает Updater->PreSceneUpdate(GraphBuilder, ChangeSet)
```

<a id="sym-1541324"></a>

## FSceneExtensionsUpdaters::PostSceneUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 259 · function

```
void FSceneExtensionsUpdaters::PostSceneUpdate(FRDGBuilder & GraphBuilder,const FScenePostUpdateChangeSet & ChangeSet)
```

AST · строки 259–262

```
261 Перебор — for (auto Updater : Updaters)
261   Вызывает Updater->PostSceneUpdate(GraphBuilder, ChangeSet)
```

<a id="sym-1541325"></a>

## FSceneExtensionsUpdaters::PostGPUSceneUpdate

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 264 · function

```
void FSceneExtensionsUpdaters::PostGPUSceneUpdate(FRDGBuilder & GraphBuilder)
```

AST · строки 264–267

```
266 Перебор — for (auto Updater : Updaters)
266   Вызывает Updater->PostGPUSceneUpdate(GraphBuilder)
```

<a id="sym-1541326"></a>

## FSceneExtensionsRenderers::FSceneExtensionsRenderers

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 280 · function

```
FSceneExtensionsRenderers::FSceneExtensionsRenderers()
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1541327"></a>

## FSceneExtensionsRenderers::~FSceneExtensionsRenderers

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 281 · function

```
FSceneExtensionsRenderers::~FSceneExtensionsRenderers()
```

Передаёт управление End без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–281

```
281 Вызывает End()
```

<a id="sym-1541328"></a>

## FSceneExtensionsRenderers::Begin

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 283 · prototype

```
void FSceneExtensionsRenderers::Begin(FSceneRendererBase & InSceneRenderer,const FEngineShowFlags & EngineShowFlags,bool bInValidateCallbacks)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541266)

<a id="sym-1541329"></a>

## FSceneExtensionsRenderers::End

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 284 · prototype

```
void FSceneExtensionsRenderers::End()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541267)

<a id="sym-1541330"></a>

## FSceneExtensionsRenderers::IsRendering

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 285 · function

```
bool FSceneExtensionsRenderers::IsRendering() const
```

Результат определяет оператор != для левого операнда SceneRenderer и правого операнда nullptr.

AST · строки 285–285

```
285 Возвращает SceneRenderer != nullptr
```

<a id="sym-1541331"></a>

## FSceneExtensionsRenderers::GetRendererPtr

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 288 · function

```
TRenderer * FSceneExtensionsRenderers::GetRendererPtr()
```

AST · строки 288–292

```
290 Объявляет — const int32 Index = TRenderer::FExtension::GetExtensionID();
291 Возвращает Renderers.IsValidIndex(Index) ? static_cast<TRenderer*>(Renderers[Index]) : nullptr
```

<a id="sym-1541332"></a>

## FSceneExtensionsRenderers::GetRendererPtr

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 294 · function

```
const TRenderer * FSceneExtensionsRenderers::GetRendererPtr() const
```

AST · строки 294–294

```
294 Возвращает const_cast<FSceneExtensionsRenderers*>(this)->GetRendererPtr<TRenderer>()
```

<a id="sym-1541333"></a>

## FSceneExtensionsRenderers::GetRenderer

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 296 · function

```
TRenderer & FSceneExtensionsRenderers::GetRenderer()
```

Границы Ctags · строки 296–301

```
298 Объявляет — auto Renderer = GetRendererPtr<TRenderer>();
299 Вызывает check(Renderer != nullptr)
300 Возвращает *Renderer
```

<a id="sym-1541334"></a>

## FSceneExtensionsRenderers::GetRenderer

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 303 · function

```
const TRenderer & FSceneExtensionsRenderers::GetRenderer() const
```

Границы Ctags · строки 303–303

```
303 Возвращает const_cast<FSceneExtensionsRenderers*>(this)->GetRenderer<TRenderer>()
```

<a id="sym-1541335"></a>

## FSceneExtensionsRenderers::PreVisibilityTasks

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 309 · function

```
void FSceneExtensionsRenderers::PreVisibilityTasks(FRDGBuilder & GraphBuilder)
```

AST · строки 309–313

```
311 Вызывает ValidateAdvanceCallbackStage(ECallbackStage::PreVisibilityTasks)
312 Перебор — for (auto Renderer : Renderers)
312   Вызывает Renderer->PreVisibilityTasks(GraphBuilder)
```

<a id="sym-1541336"></a>

## FSceneExtensionsRenderers::PreInitViews

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 318 · function

```
void FSceneExtensionsRenderers::PreInitViews(FRDGBuilder & GraphBuilder)
```

AST · строки 318–322

```
320 Вызывает ValidateAdvanceCallbackStage(ECallbackStage::PreInitViews)
321 Перебор — for (auto Renderer : Renderers)
321   Вызывает Renderer->PreInitViews(GraphBuilder)
```

<a id="sym-1541337"></a>

## FSceneExtensionsRenderers::UpdateViewData

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 324 · function

```
void FSceneExtensionsRenderers::UpdateViewData(FRDGBuilder & GraphBuilder,const FRendererViewDataManager & ViewDataManager)
```

AST · строки 324–331

```
326 Вызывает ValidateAdvanceCallbackStage(ECallbackStage::UpdateViewData)
327 Перебор — for (auto Renderer : Renderers)
329   Вызывает Renderer->UpdateViewData(GraphBuilder, ViewDataManager)
```

<a id="sym-1541338"></a>

## FSceneExtensionsRenderers::UpdateSceneUniformBuffer

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 333 · function

```
void FSceneExtensionsRenderers::UpdateSceneUniformBuffer(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniforms)
```

AST · строки 333–337

```
335 Вызывает ValidateAdvanceCallbackStage(ECallbackStage::UpdateSceneUniformBuffer)
336 Перебор — for (auto Renderer : Renderers)
336   Вызывает Renderer->UpdateSceneUniformBuffer(GraphBuilder, SceneUniforms)
```

<a id="sym-1541339"></a>

## FSceneExtensionsRenderers::PreRender

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 339 · function

```
void FSceneExtensionsRenderers::PreRender(FRDGBuilder & GraphBuilder)
```

AST · строки 339–343

```
341 Вызывает ValidateAdvanceCallbackStage(ECallbackStage::PreRender)
342 Перебор — for (auto Renderer : Renderers)
342   Вызывает Renderer->PreRender(GraphBuilder)
```

<a id="sym-1541340"></a>

## FSceneExtensionsRenderers::PostRender

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 345 · function

```
void FSceneExtensionsRenderers::PostRender(FRDGBuilder & GraphBuilder)
```

AST · строки 345–349

```
347 Вызывает ValidateAdvanceCallbackStage(ECallbackStage::PostRender)
348 Перебор — for (auto Renderer : Renderers)
348   Вызывает Renderer->PostRender(GraphBuilder)
```

<a id="sym-1541341"></a>

## FSceneExtensionsRenderers::ValidateAdvanceCallbackStage

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 369 · function

```
void FSceneExtensionsRenderers::ValidateAdvanceCallbackStage(ECallbackStage InCallbackStage)
```

AST · строки 369–374

```
371 Вызывает check(!bValidateCallbacks || InCallbackStage == CurrentCallbackStage)
373 Записывает в CurrentCallbackStage значение static_cast<ECallbackStage>(static_cast<int32>(InCallbackStage) + 1)
```

<a id="sym-1541342"></a>

## TSceneExtensionRegistration::TSceneExtensionRegistration

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 385 · function

```
TSceneExtensionRegistration::TSceneExtensionRegistration()
```

AST · строки 385–388

```
387 Вызывает FSceneExtensionRegistry::Get().Register(*this)
```

<a id="sym-1541343"></a>

## TSceneExtensionRegistration::~TSceneExtensionRegistration

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 390 · prototype

```
TSceneExtensionRegistration::~TSceneExtensionRegistration()
```

Явное объявление · строки 390–390

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541344"></a>

## TSceneExtensionRegistration::CreateInstance

Source/Runtime/Renderer/Private/SceneExtensions.h, строка 392 · function

```
ISceneExtension * TSceneExtensionRegistration::CreateInstance(FScene & Scene)
```

AST · строки 392–399

```
394 Если (!TDerivedExtension::ShouldCreateExtension(Scene))
396   Возвращает nullptr
398 Возвращает new TDerivedExtension(Scene)
```

<a id="sym-1541345"></a>

## RequiresEditorPermutations

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 89 · function

```
bool RequiresEditorPermutations(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 89–94

```
91 Объявляет — const bool bSupportEditor = EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData);
92 Объявляет — const bool bSupportCookedEditor = IsPCPlatform(Parameters.Platform) && !IsMobilePlatform(Parameters.Platform);
93 Возвращает bSupportEditor || bSupportCookedEditor
```

<a id="sym-1541346"></a>

## FHitProxyShaderElementData::FHitProxyShaderElementData

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 99 · function

```
FHitProxyShaderElementData::FHitProxyShaderElementData(FHitProxyId InBatchHitProxyId,bool bInEditorSelectionPass=false)
```

AST · строки 99–103

```
100 Инициализирует — : BatchHitProxyId(InBatchHitProxyId) , bEditorSelectionPass(bInEditorSelectionPass)
102 Пустое тело функции.
```

<a id="sym-1541347"></a>

## FHitProxyVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 114 · prototype

```
FHitProxyVS::DECLARE_SHADER_TYPE(FHitProxyVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1541348"></a>

## FHitProxyVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 117 · function

```
bool FHitProxyVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 117–127

```
121 Возвращает RequiresEditorPermutations(Parameters) // and only compile for the default material or materials that are masked. && (Parameters.MaterialParameters.bIsSpecialEngineMaterial || !Parameters.MaterialParameters.bWritesEveryPixel || Parameters.MaterialParameters.bMaterialMayModifyMeshPosition || Parameters.MaterialParameters.bIsTwoSided)
```

<a id="sym-1541349"></a>

## FHitProxyVS::GetShaderBindings

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 129 · function

```
void FHitProxyVS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FMeshMaterialShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings)
```

AST · строки 129–151

```
138 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
140 Ветка препроцессора — #if WITH_EDITOR
141   Объявляет — const FColorVertexBuffer* HitProxyIdBuffer = PrimitiveSceneProxy ? PrimitiveSceneProxy->GetCustomHitProxyIdBuffer() : nullptr;
142   Если (HitProxyIdBuffer)
144     Вызывает ShaderBindings.Add(VertexFetch_HitProxyIdBuffer, HitProxyIdBuffer->GetColorComponentsSRV())
146   Иначе
148     Вызывает ShaderBindings.Add(VertexFetch_HitProxyIdBuffer, GNullColorVertexBuffer.VertexBufferSRV)
```

<a id="sym-1541350"></a>

## FHitProxyVS::FHitProxyVS

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 154 · function

```
FHitProxyVS::FHitProxyVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 154–158

```
154 Инициализирует — : FMeshMaterialShader(Initializer)
157 Вызывает VertexFetch_HitProxyIdBuffer.Bind(Initializer.ParameterMap, TEXT("VertexFetch_HitProxyIdBuffer"), SPF_Optional)
```

<a id="sym-1541351"></a>

## FHitProxyVS::FHitProxyVS

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 159 · function

```
FHitProxyVS::FHitProxyVS()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1541352"></a>

## FHitProxyPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 171 · prototype

```
FHitProxyPS::DECLARE_SHADER_TYPE(FHitProxyPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1541353"></a>

## FHitProxyPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 174 · function

```
bool FHitProxyPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 174–184

```
177 Возвращает RequiresEditorPermutations(Parameters) // and only compile for default materials or materials that are masked. && (Parameters.MaterialParameters.bIsSpecialEngineMaterial || !Parameters.MaterialParameters.bWritesEveryPixel || Parameters.MaterialParameters.bMaterialMayModifyMeshPosition || Parameters.MaterialParameters.bIsTwoSided) && !Parameters.VertexFactoryType->SupportsNaniteRendering()
```

<a id="sym-1541354"></a>

## FHitProxyPS::FHitProxyPS

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 186 · function

```
FHitProxyPS::FHitProxyPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 186–191

```
186 Инициализирует — : FMeshMaterialShader(Initializer)
189 Вызывает HitProxyId.Bind(Initializer.ParameterMap,TEXT("HitProxyId"), SPF_Optional)
190 Вызывает WriteInstanceHitProxyId.Bind(Initializer.ParameterMap, TEXT("WriteInstanceHitProxyId"), SPF_Optional)
```

<a id="sym-1541355"></a>

## FHitProxyPS::FHitProxyPS

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 193 · function

```
FHitProxyPS::FHitProxyPS()
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-1541356"></a>

## FHitProxyPS::GetShaderBindings

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 195 · function

```
void FHitProxyPS::GetShaderBindings(const FScene * Scene,ERHIFeatureLevel::Type FeatureLevel,const FPrimitiveSceneProxy * PrimitiveSceneProxy,const FMaterialRenderProxy & MaterialRenderProxy,const FMaterial & Material,const FHitProxyShaderElementData & ShaderElementData,FMeshDrawSingleShaderBindings & ShaderBindings) const
```

AST с фрагментами · строки 195–234

```
204 Вызывает FMeshMaterialShader::GetShaderBindings(Scene, FeatureLevel, PrimitiveSceneProxy, MaterialRenderProxy, Material, ShaderElementData, ShaderBindings)
206 Объявляет — FHitProxyId hitProxyId = ShaderElementData.BatchHitProxyId;
209 Если (!ShaderElementData.bEditorSelectionPass)
211   Ветка препроцессора — #if WITH_EDITOR
212     Если (PrimitiveSceneProxy && PrimitiveSceneProxy->GetCustomHitProxyIdBuffer())
214       Записывает в hitProxyId значение FColor(0)
216     Фрагмент с неоднозначным синтаксисом — else
218   Если (PrimitiveSceneProxy && ShaderElementData.BatchHitProxyId == FHitProxyId())
220     Записывает в hitProxyId значение PrimitiveSceneProxy->GetPrimitiveSceneInfo()->DefaultDynamicHitProxyId
224   Если (PrimitiveSceneProxy && PrimitiveSceneProxy->HasPerInstanceHitProxies())
226     Записывает в hitProxyId значение FColor(0)
230 Вызывает ShaderBindings.Add(HitProxyId, hitProxyId.GetColor().ReinterpretAsLinear())
233 Вызывает ShaderBindings.Add(WriteInstanceHitProxyId, ShaderElementData.bEditorSelectionPass ? 0.0f : 1.0f)
```

<a id="sym-1541357"></a>

## InitHitProxyRender

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 245 · function

```
void InitHitProxyRender(FRDGBuilder & GraphBuilder,FSceneRenderer * SceneRenderer,FRDGTextureRef & OutHitProxyTexture,FRDGTextureRef & OutHitProxyDepthTexture)
```

AST · строки 245–288

```
247 Объявляет — auto& ViewFamily = SceneRenderer->ViewFamily;
248 Объявляет — auto FeatureLevel = ViewFamily.Scene->GetFeatureLevel();
251 Если (UseVirtualTexturing(ViewFamily.Scene->GetShaderPlatform()))
253   Объявляет — FVirtualTextureUpdateSettings Settings;
254   Вызывает Settings.EnablePageRequests(false)
256   Вызывает FVirtualTextureSystem::Get().Update(GraphBuilder, FeatureLevel, nullptr, Settings)
257   Вызывает FMaterialCacheTagProvider::Get().Update(GraphBuilder)
261 Вызывает GSystemTextures.InitializeTextures(GraphBuilder.RHICmdList, FeatureLevel)
262 Вызывает FRDGSystemTextures::Create(GraphBuilder)
264 Объявляет — const FSceneTexturesConfig& SceneTexturesConfig = ViewFamily.SceneTexturesConfig;
266 Вызывает FMinimalSceneTextures::InitializeViewFamily(GraphBuilder, SceneRenderer->ViewFamily)
267 Объявляет — const FMinimalSceneTextures& SceneTextures = ViewFamily.GetSceneTextures();
271 Объявляет — FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(SceneTexturesConfig.Extent, PF_B8G8R8A8, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource));
272 Записывает в OutHitProxyTexture значение GraphBuilder.CreateTexture(Desc, TEXT("HitProxy"))
275 Объявляет — const EShaderPlatform CurrentShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
276 Объявляет — FRDGTextureDesc DepthDesc = SceneTextures.Depth.Target->Desc;
278 Если (DepthDesc.NumSamples > 1)
280   Записывает в DepthDesc.NumSamples значение 1
281   Записывает в OutHitProxyDepthTexture значение GraphBuilder.CreateTexture(DepthDesc, TEXT("NoMSAASceneDepthZ"))
283 Иначе
285   Записывает в OutHitProxyDepthTexture значение SceneTextures.Depth.Target
```

<a id="sym-1541358"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 291 · function

```
FHitProxyPassParameters, SHADER_PARAMETER_STRUCT_INCLUDE(FViewShaderParameters,View)
```

Границы Ctags · строки 291–317

```
299 Вызывает AddSimpleMeshPass(GraphBuilder, PassParameters, Scene, View, &InstanceCullingManager, RDG_EVENT_NAME("HitProxy::MeshElementsPass"), View.ViewRect, [&View, Scene, DrawRenderState, &MeshElements](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( Scene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (const FMeshBatch& MeshBatch : MeshElements) { PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } } )
```

<a id="sym-1541359"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE::__anona9fceaec0102

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 301 · function

```
SHADER_PARAMETER_STRUCT_INCLUDE::__anona9fceaec0102(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 301–315

```
300 Захват лямбды — [&View, Scene, DrawRenderState, &MeshElements]
302 Объявляет — FHitProxyMeshProcessor PassMeshProcessor( Scene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext);
309 Объявляет — const uint64 DefaultBatchElementMask = ~0ull;
311 Перебор — for (const FMeshBatch& MeshBatch : MeshElements)
313   Вызывает PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr)
```

<a id="sym-1541360"></a>

## FHitProxyCopyPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 322 · prototype

```
FHitProxyCopyPS::DECLARE_GLOBAL_SHADER(FHitProxyCopyPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1541361"></a>

## FHitProxyCopyPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 323 · prototype

```
FHitProxyCopyPS::SHADER_USE_PARAMETER_STRUCT(FHitProxyCopyPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1541362"></a>

## DoRenderHitProxies

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 341 · function

```
void DoRenderHitProxies(FRDGBuilder & GraphBuilder,const FSceneRenderer * SceneRenderer,FRDGTextureRef HitProxyTexture,FRDGTextureRef HitProxyDepthTexture,const TArray<Nanite::FRasterResults,TInlineAllocator<2>> & NaniteRasterResults,FInstanceCullingManager & InstanceCullingManager)
```

AST · строки 341–611

```
349 Вызывает SceneRenderer->Scene->AddGPUSkinCacheAsyncComputeWait(GraphBuilder)
351 Объявляет — auto& ViewFamily = SceneRenderer->ViewFamily;
352 Объявляет — auto& Views = SceneRenderer->Views;
353 Объявляет — const auto FeatureLevel = SceneRenderer->FeatureLevel;
354 Объявляет — const FIntPoint HitProxyTextureExtent = HitProxyTexture->Desc.Extent;
357 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
358 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(HitProxyTexture, ERenderTargetLoadAction::EClear)
359 Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(HitProxyDepthTexture, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::EClear, FExclusiveDepthStencil::DepthWrite_StencilWrite)
361 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("HitProxies::Clear"), PassParameters, ERDGPassFlags::Raster, [&Views, HitProxyTextureExtent](FRDGAsyncTask, FRHICommandList& RHICmdList) { // Clear color for each view. for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++) { const FViewInfo& View = Views[ViewIndex]; RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f); DrawClearQuad(RHICmdList, true, FLinearColor::White, false, 0, false, 0, HitProxyTextureExtent, FIntRect()); // Clear the depth buffer for each DPG. DrawClearQuad(RHICmdList, false, FLinearColor(), true, 0.f, true, 0, HitProxyTextureExtent, FIntRect()); } })
380 Если (NaniteRasterResults.Num() == Views.Num())
382   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
384     Вызывает Nanite::DrawHitProxies(GraphBuilder, *SceneRenderer->Scene, Views[ViewIndex], NaniteRasterResults[ViewIndex], HitProxyTexture, HitProxyDepthTexture)
389 Перебор — for (const FViewInfo& View : Views)
391   Если (View.HairStrandsMeshElements.Num() > 0)
393     Вызывает HairStrands::DrawHitProxies(GraphBuilder, *SceneRenderer->Scene, View, InstanceCullingManager, HitProxyTexture, HitProxyDepthTexture)
397 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
399   Объявляет — FViewInfo& View = const_cast<FViewInfo&>(Views[ViewIndex]);
400   Объявляет — FScene* LocalScene = SceneRenderer->Scene;
401   Вызывает View.BeginRenderView()
403   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FHitProxyPassParameters>();
404   Записывает в PassParameters->View значение View.GetShaderParameters()
407   Если (View.bAllowTranslucentPrimitivesInHitProxy)
409     Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::HitProxy])
411       Вызывает Pass->BuildRenderingCommands(GraphBuilder, LocalScene->GPUScene, PassParameters->InstanceCullingDrawParams)
414   Иначе
414     Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::HitProxyOpaqueOnly])
416       Вызывает Pass->BuildRenderingCommands(GraphBuilder, LocalScene->GPUScene, PassParameters->InstanceCullingDrawParams)
420   Если (!PassParameters->InstanceCullingDrawParams.Scene)
422     Вызывает InstanceCullingManager.SetDummyCullingParams(GraphBuilder, PassParameters->InstanceCullingDrawParams)
425   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(HitProxyTexture, ERenderTargetLoadAction::ELoad)
426   Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(HitProxyDepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthWrite_StencilWrite)
427   Записывает в PassParameters->SceneTextures значение CreateSceneTextureShaderParameters(GraphBuilder, View, ESceneTextureSetupMode::None)
429   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("HitProxies::Render"), PassParameters, ERDGPassFlags::Raster, [SceneRenderer, &View, LocalScene, FeatureLevel, PassParameters](FRHICommandList& RHICmdList) { FMeshPassProcessorRenderState DrawRenderState; // Set the device viewport for the view. RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f); // Depth tests + writes, no alpha blending. DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI()); DrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI()); const bool bHitTesting = true; // Adjust the visibility map for this view if (View.bAllowTranslucentPrimitivesInHitProxy) { if (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::HitProxy]) { Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams); } } else if (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::HitProxyOpaqueOnly]) { Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams); } DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.DynamicEditorMeshElements.Num(); MeshIndex++) { const FMeshBatchAndRelevance& MeshBatchAndRelevance = View.DynamicEditorMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(*MeshBatchAndRelevance.Mesh, DefaultBatchElementMask, MeshBatchAndRelevance.PrimitiveSceneProxy); } }); View.SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::All, SDPG_World); View.SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::All, SDPG_Foreground); View.EditorSimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::All, SDPG_World); View.EditorSimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::All, SDPG_Foreground); DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.ViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.ViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } }); DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } }); // Draw the view's batched simple elements(lines, sprites, etc). View.BatchedViewElements.Draw(RHICmdList, DrawRenderState, FeatureLevel, View, true); // Some elements should never be occluded (e.g. gizmos). // So we render those twice, first to overwrite potentially nearer objects, // then again to allows proper occlusion within those elements. DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI()); DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } }); View.TopBatchedViewElements.Draw(RHICmdList, DrawRenderState, FeatureLevel, View, true); DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI()); DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } }); View.TopBatchedViewElements.Draw(RHICmdList, DrawRenderState, FeatureLevel, View, true); })
577 Объявляет — FRDGTextureRef ViewFamilyTexture = TryCreateViewFamilyTexture(GraphBuilder, ViewFamily);
578 Вызывает check(ViewFamilyTexture)
581 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
583   Объявляет — const FViewInfo& View = Views[ViewIndex];
585   Объявляет — FHitProxyCopyPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FHitProxyCopyPS::FParameters>();
586   Записывает в PassParameters->PassSvPositionToViewportUV значение FScreenTransform::SvPositionToViewportUV(View.UnscaledViewRect)
587   Записывает в PassParameters->ViewportUVToHitProxyPixelPos значение FScreenTransform::ChangeTextureBasisFromTo( FScreenPassTextureViewport(HitProxyTexture, View.ViewRect), FScreenTransform::ETextureBasis::ViewportUV, FScreenTransform::ETextureBasis::TexelPosition)
589   Записывает в PassParameters->HitProxyPixelPosMin значение View.ViewRect.Min
590   Записывает в PassParameters->HitProxyPixelPosMax значение View.ViewRect.Max - 1
592   Записывает в PassParameters->UndistortingDisplacementTexture значение GSystemTextures.GetBlackDummy(GraphBuilder)
593   Записывает в PassParameters->UndistortingDisplacementSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
594   Если (View.LensDistortionLUT.IsEnabled())
596     Записывает в PassParameters->UndistortingDisplacementTexture значение View.LensDistortionLUT.UndistortingDisplacementTexture
598   Записывает в PassParameters->HitProxyTexture значение HitProxyTexture
599   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(ViewFamilyTexture, ERenderTargetLoadAction::ELoad)
601   Объявляет — TShaderMapRef<FHitProxyCopyPS> PixelShader(View.ShaderMap);
603   Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, View.ShaderMap, RDG_EVENT_NAME("HitProxyCopy %dx%d", View.UnscaledViewRect.Width(), View.UnscaledViewRect.Height()), PixelShader, PassParameters, View.UnscaledViewRect)
```

<a id="sym-1541363"></a>

## DoRenderHitProxies::__anona9fceaec0202

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 366 · function

```
DoRenderHitProxies::__anona9fceaec0202(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 366–376

```
365 Захват лямбды — [&Views, HitProxyTextureExtent]
368 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
370   Объявляет — const FViewInfo& View = Views[ViewIndex];
371   Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f)
372   Вызывает DrawClearQuad(RHICmdList, true, FLinearColor::White, false, 0, false, 0, HitProxyTextureExtent, FIntRect())
374   Вызывает DrawClearQuad(RHICmdList, false, FLinearColor(), true, 0.f, true, 0, HitProxyTextureExtent, FIntRect())
```

<a id="sym-1541364"></a>

## DoRenderHitProxies::__anona9fceaec0302

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 434 · function

```
DoRenderHitProxies::__anona9fceaec0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 434–574

```
433 Захват лямбды — [SceneRenderer, &View, LocalScene, FeatureLevel, PassParameters]
435 Объявляет — FMeshPassProcessorRenderState DrawRenderState;
438 Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f)
441 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI())
442 Вызывает DrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
444 Объявляет — const bool bHitTesting = true;
447 Если (View.bAllowTranslucentPrimitivesInHitProxy)
449   Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::HitProxy])
451     Вызывает Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams)
454 Иначе
454   Если (auto* Pass = View.ParallelMeshDrawCommandPasses[EMeshPass::HitProxyOpaqueOnly])
456     Вызывает Pass->Draw(RHICmdList, &PassParameters->InstanceCullingDrawParams)
459 Вызывает DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.DynamicEditorMeshElements.Num(); MeshIndex++) { const FMeshBatchAndRelevance& MeshBatchAndRelevance = View.DynamicEditorMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(*MeshBatchAndRelevance.Mesh, DefaultBatchElementMask, MeshBatchAndRelevance.PrimitiveSceneProxy); } })
478 Вызывает View.SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::All, SDPG_World)
479 Вызывает View.SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::All, SDPG_Foreground)
481 Вызывает View.EditorSimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::All, SDPG_World)
482 Вызывает View.EditorSimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::All, SDPG_Foreground)
484 Вызывает DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.ViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.ViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } })
503 Вызывает DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } })
524 Вызывает View.BatchedViewElements.Draw(RHICmdList, DrawRenderState, FeatureLevel, View, true)
529 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
531 Вызывает DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } })
550 Вызывает View.TopBatchedViewElements.Draw(RHICmdList, DrawRenderState, FeatureLevel, View, true)
552 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI())
554 Вызывает DrawDynamicMeshPass(View, RHICmdList, [&View, &DrawRenderState, LocalScene](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext); const uint64 DefaultBatchElementMask = ~0ull; for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++) { const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex]; PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr); } })
573 Вызывает View.TopBatchedViewElements.Draw(RHICmdList, DrawRenderState, FeatureLevel, View, true)
```

<a id="sym-1541365"></a>

## DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0402

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 461 · function

```
DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0402(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 461–476

```
460 Захват лямбды — [&View, &DrawRenderState, LocalScene]
462 Объявляет — FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext);
469 Объявляет — const uint64 DefaultBatchElementMask = ~0ull;
471 Цикл — for (int32 MeshIndex = 0; MeshIndex < View.DynamicEditorMeshElements.Num(); MeshIndex++)
473   Объявляет — const FMeshBatchAndRelevance& MeshBatchAndRelevance = View.DynamicEditorMeshElements[MeshIndex];
474   Вызывает PassMeshProcessor.AddMeshBatch(*MeshBatchAndRelevance.Mesh, DefaultBatchElementMask, MeshBatchAndRelevance.PrimitiveSceneProxy)
```

<a id="sym-1541366"></a>

## DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0502

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 486 · function

```
DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0502(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 486–501

```
485 Захват лямбды — [&View, &DrawRenderState, LocalScene]
487 Объявляет — FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext);
494 Объявляет — const uint64 DefaultBatchElementMask = ~0ull;
496 Цикл — for (int32 MeshIndex = 0; MeshIndex < View.ViewMeshElements.Num(); MeshIndex++)
498   Объявляет — const FMeshBatch& MeshBatch = View.ViewMeshElements[MeshIndex];
499   Вызывает PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr)
```

<a id="sym-1541367"></a>

## DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0602

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 505 · function

```
DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0602(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 505–520

```
504 Захват лямбды — [&View, &DrawRenderState, LocalScene]
506 Объявляет — FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext);
513 Объявляет — const uint64 DefaultBatchElementMask = ~0ull;
515 Цикл — for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++)
517   Объявляет — const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex];
518   Вызывает PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr)
```

<a id="sym-1541368"></a>

## DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0702

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 533 · function

```
DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0702(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 533–548

```
532 Захват лямбды — [&View, &DrawRenderState, LocalScene]
534 Объявляет — FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext);
541 Объявляет — const uint64 DefaultBatchElementMask = ~0ull;
543 Цикл — for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++)
545   Объявляет — const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex];
546   Вызывает PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr)
```

<a id="sym-1541369"></a>

## DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0802

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 556 · function

```
DoRenderHitProxies::__anona9fceaec0302::__anona9fceaec0802(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 556–571

```
555 Захват лямбды — [&View, &DrawRenderState, LocalScene]
557 Объявляет — FHitProxyMeshProcessor PassMeshProcessor( LocalScene, &View, View.bAllowTranslucentPrimitivesInHitProxy, DrawRenderState, DynamicMeshPassContext);
564 Объявляет — const uint64 DefaultBatchElementMask = ~0ull;
566 Цикл — for (int32 MeshIndex = 0; MeshIndex < View.TopViewMeshElements.Num(); MeshIndex++)
568   Объявляет — const FMeshBatch& MeshBatch = View.TopViewMeshElements[MeshIndex];
569   Вызывает PassMeshProcessor.AddMeshBatch(MeshBatch, DefaultBatchElementMask, nullptr)
```

<a id="sym-1541370"></a>

## FMobileSceneRenderer::RenderHitProxies

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 614 · function

```
void FMobileSceneRenderer::RenderHitProxies(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs * SceneUpdateInputs)
```

AST · строки 614–683

```
616 Объявляет — IVisibilityTaskData* VisibilityTaskData = OnRenderBegin(GraphBuilder, SceneUpdateInputs);
618 Вызывает GPU_MESSAGE_SCOPE(GraphBuilder)
620 Объявляет — FGPUSceneScopeBeginEndHelper GPUSceneScopeBeginEndHelper(GraphBuilder, Scene->GPUScene, GPUSceneDynamicContext);
622 Ветка препроцессора — #if WITH_EDITOR
623   Объявляет — FSceneTexturesConfig& SceneTexturesConfig = GetActiveSceneTexturesConfig();
624   Объявляет — FRDGTextureRef HitProxyTexture = nullptr;
625   Объявляет — FRDGTextureRef HitProxyDepthTexture = nullptr;
626   Вызывает InitHitProxyRender(GraphBuilder, this, HitProxyTexture, HitProxyDepthTexture)
628   Вызывает GetSceneExtensionsRenderers().PreInitViews(GraphBuilder)
630   Объявляет — FRendererViewDataManager& ViewDataManager = *GraphBuilder.AllocObject<FRendererViewDataManager>(GraphBuilder, *Scene, GetSceneUniforms(), AllViews);
631   Объявляет — FInstanceCullingManager& InstanceCullingManager = *GraphBuilder.AllocObject<FInstanceCullingManager>(GraphBuilder, *Scene, GetSceneUniforms(), ViewDataManager);
633   Объявляет — FInitViewTaskDatas InitViewTaskDatas(VisibilityTaskData);
636   Вызывает InitViews(GraphBuilder, SceneTexturesConfig, InstanceCullingManager, nullptr, InitViewTaskDatas)
640   Если (FXSystem && Views.IsValidIndex(0))
642     Объявляет — FGPUSortManager* GPUSortManager = FXSystem->GetGPUSortManager();
643     Вызывает FXSystem->PreRender(GraphBuilder, GetSceneViews(), GetSceneUniforms(), false)
644     Если (GPUSortManager)
646       Вызывает GPUSortManager->OnPreRender(GraphBuilder)
650     Вызывает FXSystem->PostRenderOpaque(GraphBuilder, GetSceneViews(), GetSceneUniforms(), false /*bAllowGPUParticleUpdate*/)
651     Если (GPUSortManager)
653       Вызывает GPUSortManager->OnPostRenderOpaque(GraphBuilder)
658   Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, UpdateGPUScene)
660   Цикл — for (int32 ViewIndex = 0; ViewIndex < AllViews.Num(); ViewIndex++)
662     Объявляет — FViewInfo& View = *AllViews[ViewIndex];
663     Вызывает Scene->GPUScene.UploadDynamicPrimitiveShaderDataForView(GraphBuilder, View)
664     Вызывает Scene->GPUScene.DebugRender(GraphBuilder, GetSceneUniforms(), View)
668   Вызывает GetSceneExtensionsRenderers().UpdateViewData(GraphBuilder, ViewDataManager)
669   Вызывает GetSceneExtensionsRenderers().UpdateSceneUniformBuffer(GraphBuilder, GetSceneUniforms())
671   Вызывает GetSceneExtensionsRenderers().PreRender(GraphBuilder)
672   Вызывает GEngine->GetPreRenderDelegateEx().Broadcast(GraphBuilder)
674   Объявляет — TArray<Nanite::FRasterResults, TInlineAllocator<2>> NaniteRasterResults;
675   Вызывает ::DoRenderHitProxies(GraphBuilder, this, HitProxyTexture, HitProxyDepthTexture, NaniteRasterResults, InstanceCullingManager)
677   Вызывает GEngine->GetPostRenderDelegateEx().Broadcast(GraphBuilder)
678   Вызывает GetSceneExtensionsRenderers().PostRender(GraphBuilder)
682 Вызывает OnRenderFinish(GraphBuilder, nullptr)
```

<a id="sym-1541371"></a>

## FDeferredShadingSceneRenderer::RenderHitProxies

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 685 · function

```
void FDeferredShadingSceneRenderer::RenderHitProxies(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs * SceneUpdateInputs)
```

AST · строки 685–836

```
687 Объявляет — const bool bNaniteEnabled = UseNanite(ShaderPlatform);
689 Объявляет — IVisibilityTaskData* VisibilityTaskData = OnRenderBegin(GraphBuilder, SceneUpdateInputs);
691 Вызывает CommitFinalPipelineState()
693 Вызывает GPU_MESSAGE_SCOPE(GraphBuilder)
695 Объявляет — FGPUSceneScopeBeginEndHelper GPUSceneScopeBeginEndHelper(GraphBuilder, Scene->GPUScene, GPUSceneDynamicContext);
698 Ветка препроцессора — #if WITH_EDITOR
699   Объявляет — FSceneTexturesConfig& SceneTexturesConfig = GetActiveSceneTexturesConfig();
700   Объявляет — FRDGTextureRef HitProxyTexture = nullptr;
701   Объявляет — FRDGTextureRef HitProxyDepthTexture = nullptr;
703   Вызывает InitHitProxyRender(GraphBuilder, this, HitProxyTexture, HitProxyDepthTexture)
705   Объявляет — const FIntPoint HitProxyTextureSize = HitProxyDepthTexture->Desc.Extent;
707   Вызывает GetSceneExtensionsRenderers().PreInitViews(GraphBuilder)
709   Объявляет — FRendererViewDataManager& ViewDataManager = *GraphBuilder.AllocObject<FRendererViewDataManager>(GraphBuilder, *Scene, GetSceneUniforms(), AllViews);
710   Объявляет — FInstanceCullingManager& InstanceCullingManager = *GraphBuilder.AllocObject<FInstanceCullingManager>(GraphBuilder, *Scene, GetSceneUniforms(), ViewDataManager);
713   Объявляет — FLumenSceneFrameTemporaries LumenFrameTemporaries(Views);
714   Объявляет — FInitViewTaskDatas InitViewTaskDatas(VisibilityTaskData);
715   Объявляет — FRDGExternalAccessQueue ExternalAccessQueue;
716   Вызывает BeginInitViews(GraphBuilder, SceneTexturesConfig, InstanceCullingManager, ExternalAccessQueue, InitViewTaskDatas)
718   Объявляет — extern TSet<IPersistentViewUniformBufferExtension*> PersistentViewUniformBufferExtensions;
720   Перебор — for (IPersistentViewUniformBufferExtension* Extension : PersistentViewUniformBufferExtensions)
722     Вызывает Extension->BeginFrame()
724     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
727       Вызывает Extension->PrepareView(&Views[ViewIndex])
731   Вызывает ShaderPrint::BeginViews(GraphBuilder, Views)
733   Вызывает InitViewTaskDatas.VisibilityTaskData->FinishGatherDynamicMeshElements(FExclusiveDepthStencil::DepthWrite_StencilWrite, InstanceCullingManager, nullptr)
735   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
737     Вызывает Scene->GPUScene.UploadDynamicPrimitiveShaderDataForView(GraphBuilder, Views[ViewIndex])
739   Вызывает ViewDataManager.InitInstanceState(GraphBuilder)
741   Вызывает EndInitViews(GraphBuilder, LumenFrameTemporaries, InstanceCullingManager, InitViewTaskDatas)
743   Вызывает GetSceneExtensionsRenderers().UpdateViewData(GraphBuilder, ViewDataManager)
745   Вызывает GetSceneExtensionsRenderers().UpdateSceneUniformBuffer(GraphBuilder, GetSceneUniforms())
747   Вызывает ExternalAccessQueue.Submit(GraphBuilder)
749   Если (bNaniteEnabled)
751     Вызывает Nanite::GGlobalResources.Update(GraphBuilder)
752     Вызывает Nanite::GStreamingManager.BeginAsyncUpdate(GraphBuilder)
753     Вызывает Nanite::GStreamingManager.EndAsyncUpdate(GraphBuilder)
756   Вызывает GetSceneExtensionsRenderers().PreRender(GraphBuilder)
757   Вызывает GEngine->GetPreRenderDelegateEx().Broadcast(GraphBuilder)
761   Если (FXSystem && Views.IsValidIndex(0))
763     Объявляет — FGPUSortManager* GPUSortManager = FXSystem->GetGPUSortManager();
764     Вызывает FXSystem->PreRender(GraphBuilder, GetSceneViews(), GetSceneUniforms(), false)
765     Если (GPUSortManager)
767       Вызывает GPUSortManager->OnPreRender(GraphBuilder)
771     Вызывает FXSystem->PostRenderOpaque(GraphBuilder, GetSceneViews(), GetSceneUniforms(), false /*bAllowGPUParticleUpdate*/)
772     Если (GPUSortManager)
774       Вызывает GPUSortManager->OnPostRenderOpaque(GraphBuilder)
778   Объявляет — TArray<Nanite::FRasterResults, TInlineAllocator<2>> NaniteRasterResults;
779   Если (bNaniteEnabled)
781     Вызывает NaniteRasterResults.AddDefaulted(Views.Num())
783     Объявляет — Nanite::FSharedContext SharedContext{};
784     Записывает в SharedContext.FeatureLevel значение Scene->GetFeatureLevel()
785     Записывает в SharedContext.ShaderMap значение GetGlobalShaderMap(SharedContext.FeatureLevel)
786     Записывает в SharedContext.Pipeline значение Nanite::ERasterPipeline::HitProxy
788     Объявляет — FIntRect HitProxyTextureRect(0, 0, HitProxyTextureSize.X, HitProxyTextureSize.Y);
790     Объявляет — const Nanite::FRasterContextInitParams RasterInitParams { .TextureSize = HitProxyTextureSize, .TextureRect = HitProxyTextureRect };
791     Объявляет — Nanite::FRasterContext RasterContext = Nanite::InitRasterContext(GraphBuilder, SharedContext, ViewFamily, RasterInitParams);
793     Объявляет — Nanite::FConfiguration CullingConfig = {0};
795     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
797       Объявляет — const FViewInfo& View = Views[ViewIndex];
798       Вызывает CullingConfig.SetViewFlags(View)
800       Объявляет — auto NaniteRenderer = Nanite::IRenderer::Create( GraphBuilder, *Scene, View, GetSceneUniforms(), SharedContext, RasterContext, CullingConfig, FIntRect(), nullptr );
812       Объявляет — Nanite::FPackedView PackedView = Nanite::CreatePackedViewFromViewInfo(View, HitProxyTextureSize, NANITE_VIEW_FLAG_HZBTEST | NANITE_VIEW_FLAG_NEAR_CLIP);
813       Вызывает NaniteRenderer->DrawGeometry( Scene->NaniteRasterPipelines[ENaniteMeshPass::BasePass], NaniteRasterResults[ViewIndex].VisibilityQuery, *Nanite::FPackedViewArray::Create(GraphBuilder, PackedView) )
818       Вызывает NaniteRenderer->ExtractResults( NaniteRasterResults[ViewIndex] )
822   Вызывает ::DoRenderHitProxies(GraphBuilder, this, HitProxyTexture, HitProxyDepthTexture, NaniteRasterResults, InstanceCullingManager)
824   Если (NaniteBasePassVisibility.Visibility)
826     Вызывает NaniteBasePassVisibility.Visibility->FinishVisibilityFrame()
829   Вызывает ShaderPrint::EndViews(Views)
831   Вызывает GEngine->GetPostRenderDelegateEx().Broadcast(GraphBuilder)
832   Вызывает GetSceneExtensionsRenderers().PostRender(GraphBuilder)
835 Вызывает OnRenderFinish(GraphBuilder, nullptr)
```

<a id="sym-1541372"></a>

## FHitProxyMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 840 · function

```
bool FHitProxyMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

AST · строки 840–885

```
842 Объявляет — const bool bIsTranslucent = IsTranslucentBlendMode(*Material);
843 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
844 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(*Material, OverrideSettings);
845 Объявляет — const ERasterizerCullMode MeshCullMode = ComputeMeshCullMode(*Material, OverrideSettings);
847 Если (Material->WritesEveryPixel() && !Material->IsTwoSided() && !Material->MaterialModifiesMeshPosition_RenderThread())
850   Записывает в MaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
851   Вызывает check(MaterialRenderProxy)
852   Записывает в Material значение MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel)
855 Вызывает check(Material && MaterialRenderProxy)
857 Объявляет — bool bAddTranslucentPrimitive = bAllowTranslucentPrimitivesInHitProxy;
860 Если (!bAddTranslucentPrimitive)
862   Объявляет — FHitProxyId HitProxyId = MeshBatch.BatchHitProxyId;
865   Если (MeshBatch.BatchHitProxyId == FHitProxyId() && PrimitiveSceneProxy)
867     Если (const FPrimitiveSceneInfo* PrimitiveSceneInfo = PrimitiveSceneProxy->GetPrimitiveSceneInfo())
869       Записывает в HitProxyId значение PrimitiveSceneInfo->DefaultDynamicHitProxyId
873   Если (const HHitProxy* HitProxy = GetHitProxyById(HitProxyId))
875     Записывает в bAddTranslucentPrimitive значение HitProxy->AlwaysAllowsTranslucentPrimitives()
879 Объявляет — bool bResult = true;
880 Если (bAddTranslucentPrimitive || !bIsTranslucent)
882   Записывает в bResult значение Process(MeshBatch, BatchElementMask, StaticMeshId, PrimitiveSceneProxy, *MaterialRenderProxy, *Material, MeshFillMode, MeshCullMode)
884 Возвращает bResult
```

<a id="sym-1541373"></a>

## FHitProxyMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 887 · function

```
void FHitProxyMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 887–911

```
889 Если (MeshBatch.BatchHitProxyId == FHitProxyId::InvisibleHitProxyId)
891   Завершает вызов без значения
894 Если (MeshBatch.bUseForMaterial && MeshBatch.bSelectable && Scene->RequiresHitProxies() && (!PrimitiveSceneProxy || PrimitiveSceneProxy->IsSelectable()))
896   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
897   Цикл с условием — while (MaterialRenderProxy)
899     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
900     Если (Material && Material->GetRenderingThreadShaderMap())
902       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, MaterialRenderProxy, Material))
904         Выходит из ближайшего цикла или switch — break;
908     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1541374"></a>

## GetHitProxyPassShaders

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 913 · function

```
bool GetHitProxyPassShaders(const FMaterial & Material,FVertexFactoryType * VertexFactoryType,ERHIFeatureLevel::Type FeatureLevel,TShaderRef<FHitProxyVS> & VertexShader,TShaderRef<FHitProxyPS> & PixelShader)
```

AST · строки 913–934

```
920 Объявляет — FMaterialShaderTypes ShaderTypes;
922 Вызывает ShaderTypes.AddShaderType<FHitProxyVS>()
923 Вызывает ShaderTypes.AddShaderType<FHitProxyPS>()
925 Объявляет — FMaterialShaders Shaders;
926 Если (!Material.TryGetShaders(ShaderTypes, VertexFactoryType, Shaders))
928   Возвращает false
931 Вызывает Shaders.TryGetVertexShader(VertexShader)
932 Вызывает Shaders.TryGetPixelShader(PixelShader)
933 Возвращает true
```

<a id="sym-1541375"></a>

## FHitProxyMeshProcessor::Process

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 936 · function

```
bool FHitProxyMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

AST · строки 936–982

```
946 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
948 Объявляет — TMeshProcessorShaders< FHitProxyVS, FHitProxyPS> HitProxyPassShaders;
952 Если (!GetHitProxyPassShaders( MaterialResource, VertexFactory->GetType(), FeatureLevel, HitProxyPassShaders.VertexShader, HitProxyPassShaders.PixelShader))
959   Возвращает false
962 Объявляет — FHitProxyShaderElementData ShaderElementData(MeshBatch.BatchHitProxyId);
963 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
965 Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(HitProxyPassShaders.VertexShader, HitProxyPassShaders.PixelShader);
967 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, PassDrawRenderState, HitProxyPassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
981 Возвращает true
```

<a id="sym-1541376"></a>

## FHitProxyMeshProcessor::FHitProxyMeshProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 984 · function

```
FHitProxyMeshProcessor::FHitProxyMeshProcessor(const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,bool InbAllowTranslucentPrimitivesInHitProxy,const FMeshPassProcessorRenderState & InRenderState,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 984–989

```
985 Инициализирует — : FMeshPassProcessor(EMeshPass::HitProxy, Scene, Scene->GetFeatureLevel(), InViewIfDynamicMeshCommand, InDrawListContext) , PassDrawRenderState(InRenderState) , bAllowTranslucentPrimitivesInHitProxy(InbAllowTranslucentPrimitivesInHitProxy)
988 Пустое тело функции.
```

<a id="sym-1541377"></a>

## CreateHitProxyPassProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 991 · function

```
FMeshPassProcessor * CreateHitProxyPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 991–997

```
993 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
994 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI())
995 Вызывает PassDrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
996 Возвращает new FHitProxyMeshProcessor(Scene, InViewIfDynamicMeshCommand, true, PassDrawRenderState, InDrawListContext)
```

<a id="sym-1541378"></a>

## CreateHitProxyOpaqueOnlyPassProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 999 · function

```
FMeshPassProcessor * CreateHitProxyOpaqueOnlyPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 999–1005

```
1001 Объявляет — FMeshPassProcessorRenderState PassDrawRenderState;
1002 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI())
1003 Вызывает PassDrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
1004 Возвращает new FHitProxyMeshProcessor(Scene, InViewIfDynamicMeshCommand, false, PassDrawRenderState, InDrawListContext)
```

<a id="sym-1541379"></a>

## FEditorSelectionMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1012 · function

```
bool FEditorSelectionMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

AST · строки 1012–1029

```
1014 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
1015 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(*Material, OverrideSettings);
1016 Объявляет — const ERasterizerCullMode MeshCullMode = CM_None;
1018 Если (Material->WritesEveryPixel() && !Material->IsTwoSided() && !Material->MaterialModifiesMeshPosition_RenderThread())
1021   Записывает в MaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
1022   Вызывает check(MaterialRenderProxy)
1023   Записывает в Material значение MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel)
1026 Вызывает check(Material && MaterialRenderProxy)
1028 Возвращает Process(MeshBatch, BatchElementMask, StaticMeshId, PrimitiveSceneProxy, *MaterialRenderProxy, *Material, MeshFillMode, MeshCullMode)
```

<a id="sym-1541380"></a>

## FEditorSelectionMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1031 · function

```
void FEditorSelectionMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 1031–1058

```
1033 Если (!PrimitiveSceneProxy)
1035   Завершает вызов без значения
1037 Объявляет — const bool bWantsEditorEffects = PrimitiveSceneProxy->WantsEditorEffects();
1038 Объявляет — const bool bWantsOutlineForSelection = PrimitiveSceneProxy->WantsSelectionOutline() && (PrimitiveSceneProxy->IsSelected() || PrimitiveSceneProxy->IsHovered());
1039 Если (MeshBatch.bUseForMaterial && MeshBatch.bUseSelectionOutline && (bWantsEditorEffects || bWantsOutlineForSelection))
1043   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
1044   Цикл с условием — while (MaterialRenderProxy)
1046     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
1047     Если (Material && Material->GetRenderingThreadShaderMap())
1049       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, MaterialRenderProxy, Material))
1051         Выходит из ближайшего цикла или switch — break;
1055     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1541381"></a>

## FEditorSelectionMeshProcessor::Process

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1060 · function

```
bool FEditorSelectionMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

AST · строки 1060–1110

```
1070 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
1072 Объявляет — TMeshProcessorShaders< FHitProxyVS, FHitProxyPS> HitProxyPassShaders;
1076 Если (!GetHitProxyPassShaders( MaterialResource, VertexFactory->GetType(), FeatureLevel, HitProxyPassShaders.VertexShader, HitProxyPassShaders.PixelShader))
1083   Возвращает false
1086 Объявляет — const int32 StencilRef = GetStencilValue(ViewIfDynamicMeshCommand, PrimitiveSceneProxy);
1087 Вызывает PassDrawRenderState.SetStencilRef(StencilRef)
1089 Объявляет — const FHitProxyId OverlayColor = PrimitiveSceneProxy->GetOverlayColor();
1090 Объявляет — FHitProxyShaderElementData ShaderElementData(OverlayColor, /*bEditorSelectionPass =*/ true);
1091 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
1093 Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(HitProxyPassShaders.VertexShader, HitProxyPassShaders.PixelShader);
1095 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, PassDrawRenderState, HitProxyPassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
1109 Возвращает true
```

<a id="sym-1541382"></a>

## FEditorSelectionMeshProcessor::GetStencilValue

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1112 · function

```
int32 FEditorSelectionMeshProcessor::GetStencilValue(const FSceneView * View,const FPrimitiveSceneProxy * PrimitiveSceneProxy)
```

AST · строки 1112–1188

```
1114 Объявляет — const bool bActorSelectionColorIsSubdued = View->bHasSelectedComponents;
1116 Объявляет — const int32* ExistingStencilValue = PrimitiveSceneProxy->IsIndividuallySelected() ? ProxyToStencilIndex.Find(PrimitiveSceneProxy) : ActorNameToStencilIndex.Find(PrimitiveSceneProxy->GetOwnerName());
1118 Объявляет — static constexpr int BitsAvailable = 8;
1119 Объявляет — static constexpr int ColorBits = 3;
1120 Объявляет — static constexpr int UniqueIdBits = BitsAvailable - ColorBits;
1121 Объявляет — static constexpr int MaxColor = (1 << ColorBits);
1122 Объявляет — static constexpr int MaxUniqueId = (1 << UniqueIdBits);
1128 Объявляет — static constexpr int SelectionOutlineColorIndex = 0;
1129 Объявляет — static constexpr int SubduedSelectionOutlineColorIndex = 1;
1130 Объявляет — static constexpr int PreselectionOutlineColorIndex = SubduedSelectionOutlineColorIndex;
1132 Объявляет — auto EncodeSelectionStencilValue = [](int32 ColorIndex, int32 UniqueId) -> int32 { uint8 Bits = 0; const int ColorShiftDistance = BitsAvailable - ColorBits; const uint8 ColorMask = (0xFFu >> ColorShiftDistance) << ColorShiftDistance; const uint8 UniqueIdMask = 0xFF >> (BitsAvailable - UniqueIdBits); Bits |= ((ColorIndex % MaxColor) << ColorShiftDistance) & ColorMask; // Allow all colors except one to use the full range of unreserved values if (ColorIndex == 0) { Bits |= (UniqueId % (MaxUniqueId - EEditorSelectionStencilValues::COUNT) + EEditorSelectionStencilValues::COUNT) & UniqueIdMask; } else { Bits |= (UniqueId % MaxUniqueId) & UniqueIdMask; } return Bits; };
1151 Объявляет — int32 StencilValue = EEditorSelectionStencilValues::NotSelected;
1153 Если (PrimitiveSceneProxy->GetOwnerName() == NAME_BSP)
1155   Записывает в StencilValue значение EEditorSelectionStencilValues::BSP
1157 Иначе
1157   Если (ExistingStencilValue != nullptr)
1159     Записывает в StencilValue значение *ExistingStencilValue
1161   Иначе
1161     Если (PrimitiveSceneProxy->IsIndividuallySelected())
1163       Объявляет — const int Color = 0;
1164       Объявляет — const int UniqueId = ProxyToStencilIndex.Num();
1165       Записывает в StencilValue значение EncodeSelectionStencilValue(Color, UniqueId)
1166       Вызывает ProxyToStencilIndex.Add(PrimitiveSceneProxy, StencilValue)
1168     Иначе
1168       Если (PrimitiveSceneProxy->IsParentSelected())
1170         Объявляет — int Color = PrimitiveSceneProxy->GetSelectionOutlineColorIndex();
1171         Если (bActorSelectionColorIsSubdued && (Color == SelectionOutlineColorIndex))
1173           Записывает в Color значение SubduedSelectionOutlineColorIndex
1175         Объявляет — const int UniqueId = ActorNameToStencilIndex.Num();
1177         Записывает в StencilValue значение EncodeSelectionStencilValue(Color, UniqueId)
1178         Вызывает ActorNameToStencilIndex.Add(PrimitiveSceneProxy->GetOwnerName(), StencilValue)
1180       Иначе
1180         Если (PrimitiveSceneProxy->IsHovered())
1182           Объявляет — const int UniqueId = ActorNameToStencilIndex.Num();
1183           Записывает в StencilValue значение EncodeSelectionStencilValue(PreselectionOutlineColorIndex, UniqueId)
1184           Вызывает ActorNameToStencilIndex.Add(PrimitiveSceneProxy->GetOwnerName(), StencilValue)
1187 Возвращает StencilValue
```

<a id="sym-1541383"></a>

## FEditorSelectionMeshProcessor::GetStencilValue::__anona9fceaec0902

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1133 · function

```
int32 FEditorSelectionMeshProcessor::GetStencilValue::__anona9fceaec0902(int32 ColorIndex, int32 UniqueId)
```

Лямбда AST · строки 1133–1149

```
1132 Захват лямбды — []
1134 Объявляет — uint8 Bits = 0;
1135 Объявляет — const int ColorShiftDistance = BitsAvailable - ColorBits;
1136 Объявляет — const uint8 ColorMask = (0xFFu >> ColorShiftDistance) << ColorShiftDistance;
1137 Объявляет — const uint8 UniqueIdMask = 0xFF >> (BitsAvailable - UniqueIdBits);
1138 Обновляет Bits операцией |= с ((ColorIndex % MaxColor) << ColorShiftDistance) & ColorMask
1140 Если (ColorIndex == 0)
1142   Обновляет Bits операцией |= с (UniqueId % (MaxUniqueId - EEditorSelectionStencilValues::COUNT) + EEditorSelectionStencilValues::COUNT) & UniqueIdMask
1144 Иначе
1146   Обновляет Bits операцией |= с (UniqueId % MaxUniqueId) & UniqueIdMask
1148 Возвращает Bits
```

<a id="sym-1541384"></a>

## FEditorSelectionMeshProcessor::FEditorSelectionMeshProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1190 · function

```
FEditorSelectionMeshProcessor::FEditorSelectionMeshProcessor(const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 1190–1199

```
1191 Инициализирует — : FMeshPassProcessor(EMeshPass::EditorSelection, Scene, Scene->GetFeatureLevel(), InViewIfDynamicMeshCommand, InDrawListContext)
1193 Вызывает checkf(InViewIfDynamicMeshCommand, TEXT("Editor selection mesh process required dynamic mesh command mode."))
1195 Вызывает ActorNameToStencilIndex.Add(NAME_BSP, EEditorSelectionStencilValues::BSP)
1197 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual, true, CF_Always, SO_Keep, SO_Keep, SO_Replace>::GetRHI())
1198 Вызывает PassDrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
```

<a id="sym-1541385"></a>

## CreateEditorSelectionPassProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1201 · function

```
FMeshPassProcessor * CreateEditorSelectionPassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 1201–1204

```
1203 Возвращает new FEditorSelectionMeshProcessor(Scene, InViewIfDynamicMeshCommand, InDrawListContext)
```

<a id="sym-1541386"></a>

## FEditorLevelInstanceMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1209 · function

```
void FEditorLevelInstanceMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId)
```

AST · строки 1209–1230

```
1211 Если (MeshBatch.bUseForMaterial && PrimitiveSceneProxy && PrimitiveSceneProxy->IsEditingLevelInstanceChild())
1215   Объявляет — const FMaterialRenderProxy* MaterialRenderProxy = MeshBatch.MaterialRenderProxy;
1216   Цикл с условием — while (MaterialRenderProxy)
1218     Объявляет — const FMaterial* Material = MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel);
1219     Если (Material && Material->GetRenderingThreadShaderMap())
1221       Если (TryAddMeshBatch(MeshBatch, BatchElementMask, PrimitiveSceneProxy, StaticMeshId, MaterialRenderProxy, Material))
1223         Выходит из ближайшего цикла или switch — break;
1227     Записывает в MaterialRenderProxy значение MaterialRenderProxy->GetFallback(FeatureLevel)
```

<a id="sym-1541387"></a>

## FEditorLevelInstanceMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1232 · function

```
bool FEditorLevelInstanceMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

AST · строки 1232–1256

```
1241 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
1242 Объявляет — const ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(*Material, OverrideSettings);
1243 Объявляет — const ERasterizerCullMode MeshCullMode = CM_None;
1245 Если (Material->WritesEveryPixel() && !Material->IsTwoSided() && !Material->MaterialModifiesMeshPosition_RenderThread())
1248   Записывает в MaterialRenderProxy значение UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
1249   Вызывает check(MaterialRenderProxy)
1250   Записывает в Material значение MaterialRenderProxy->GetMaterialNoFallback(FeatureLevel)
1253 Вызывает check(Material && MaterialRenderProxy)
1255 Возвращает Process(MeshBatch, BatchElementMask, StaticMeshId, PrimitiveSceneProxy, *MaterialRenderProxy, *Material, MeshFillMode, MeshCullMode)
```

<a id="sym-1541388"></a>

## FEditorLevelInstanceMeshProcessor::Process

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1258 · function

```
bool FEditorLevelInstanceMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

AST · строки 1258–1309

```
1268 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
1270 Объявляет — TMeshProcessorShaders< FHitProxyVS, FHitProxyPS> HitProxyPassShaders;
1274 Если (!GetHitProxyPassShaders( MaterialResource, VertexFactory->GetType(), FeatureLevel, HitProxyPassShaders.VertexShader, HitProxyPassShaders.PixelShader ))
1282   Возвращает false
1285 Объявляет — const int32 StencilRef = GetStencilValue(ViewIfDynamicMeshCommand, PrimitiveSceneProxy);
1286 Вызывает PassDrawRenderState.SetStencilRef(StencilRef)
1288 Объявляет — FHitProxyId DummyId;
1289 Объявляет — FHitProxyShaderElementData ShaderElementData(DummyId);
1290 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
1292 Объявляет — const FMeshDrawCommandSortKey SortKey = CalculateMeshStaticSortKey(HitProxyPassShaders.VertexShader, HitProxyPassShaders.PixelShader);
1294 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, PassDrawRenderState, HitProxyPassShaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
1308 Возвращает true
```

<a id="sym-1541389"></a>

## FEditorLevelInstanceMeshProcessor::GetStencilValue

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1311 · function

```
int32 FEditorLevelInstanceMeshProcessor::GetStencilValue(const FSceneView * View,const FPrimitiveSceneProxy * PrimitiveSceneProxy)
```

AST · строки 1311–1314

```
1313 Возвращает PrimitiveSceneProxy->IsEditingLevelInstanceChild() ? EEditorSelectionStencilValues::VisualizeLevelInstances : EEditorSelectionStencilValues::NotSelected
```

<a id="sym-1541390"></a>

## FEditorLevelInstanceMeshProcessor::FEditorLevelInstanceMeshProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1316 · function

```
FEditorLevelInstanceMeshProcessor::FEditorLevelInstanceMeshProcessor(const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 1316–1323

```
1317 Инициализирует — : FMeshPassProcessor(EMeshPass::EditorLevelInstance, Scene, Scene->GetFeatureLevel(), InViewIfDynamicMeshCommand, InDrawListContext)
1319 Вызывает checkf(InViewIfDynamicMeshCommand, TEXT("Editor selection mesh process required dynamic mesh command mode."))
1321 Вызывает PassDrawRenderState.SetDepthStencilState(TStaticDepthStencilState<true, CF_DepthNearOrEqual, true, CF_Always, SO_Keep, SO_Keep, SO_Replace>::GetRHI())
1322 Вызывает PassDrawRenderState.SetBlendState(TStaticBlendStateWriteMask<CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI())
```

<a id="sym-1541391"></a>

## CreateEditorLevelInstancePassProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.cpp, строка 1325 · function

```
FMeshPassProcessor * CreateEditorLevelInstancePassProcessor(ERHIFeatureLevel::Type FeatureLevel,const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 1325–1328

```
1327 Возвращает new FEditorLevelInstanceMeshProcessor(Scene, InViewIfDynamicMeshCommand, InDrawListContext)
```

<a id="sym-1541392"></a>

## FHitProxyMeshProcessor::FHitProxyMeshProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 24 · prototype

```
FHitProxyMeshProcessor::FHitProxyMeshProcessor(const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,bool InbAllowTranslucentPrimitivesInHitProxy,const FMeshPassProcessorRenderState & InRenderState,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541376)

<a id="sym-1541393"></a>

## FHitProxyMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 26 · prototype

```
void FHitProxyMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541373)

<a id="sym-1541394"></a>

## FHitProxyMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 32 · prototype

```
bool FHitProxyMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541372)

<a id="sym-1541395"></a>

## FHitProxyMeshProcessor::Process

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 34 · prototype

```
bool FHitProxyMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541375)

<a id="sym-1541396"></a>

## FEditorSelectionMeshProcessor::FEditorSelectionMeshProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 52 · prototype

```
FEditorSelectionMeshProcessor::FEditorSelectionMeshProcessor(const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541384)

<a id="sym-1541397"></a>

## FEditorSelectionMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 54 · prototype

```
void FEditorSelectionMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541380)

<a id="sym-1541398"></a>

## FEditorSelectionMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 59 · prototype

```
bool FEditorSelectionMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541379)

<a id="sym-1541399"></a>

## FEditorSelectionMeshProcessor::Process

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 61 · prototype

```
bool FEditorSelectionMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541381)

<a id="sym-1541400"></a>

## FEditorSelectionMeshProcessor::GetStencilValue

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 71 · prototype

```
int32 FEditorSelectionMeshProcessor::GetStencilValue(const FSceneView * View,const FPrimitiveSceneProxy * PrimitiveSceneProxy)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541382)

<a id="sym-1541401"></a>

## FEditorLevelInstanceMeshProcessor::FEditorLevelInstanceMeshProcessor

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 82 · prototype

```
FEditorLevelInstanceMeshProcessor::FEditorLevelInstanceMeshProcessor(const FScene * Scene,const FSceneView * InViewIfDynamicMeshCommand,FMeshPassDrawListContext * InDrawListContext)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541390)

<a id="sym-1541402"></a>

## FEditorLevelInstanceMeshProcessor::AddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 84 · prototype

```
void FEditorLevelInstanceMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541386)

<a id="sym-1541403"></a>

## FEditorLevelInstanceMeshProcessor::TryAddMeshBatch

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 89 · prototype

```
bool FEditorLevelInstanceMeshProcessor::TryAddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId,const FMaterialRenderProxy * MaterialRenderProxy,const FMaterial * Material)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541387)

<a id="sym-1541404"></a>

## FEditorLevelInstanceMeshProcessor::Process

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 91 · prototype

```
bool FEditorLevelInstanceMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource,ERasterizerFillMode MeshFillMode,ERasterizerCullMode MeshCullMode)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541388)

<a id="sym-1541405"></a>

## FEditorLevelInstanceMeshProcessor::GetStencilValue

Source/Runtime/Renderer/Private/SceneHitProxyRendering.h, строка 101 · prototype

```
int32 FEditorLevelInstanceMeshProcessor::GetStencilValue(const FSceneView * View,const FPrimitiveSceneProxy * PrimitiveSceneProxy)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541389)

<a id="sym-1541406"></a>

## UseDownsampledOcclusionQueries

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 96 · function

```
bool UseDownsampledOcclusionQueries()
```

Результат определяет оператор != для левого операнда GDownsampledOcclusionQueries и правого операнда 0.

AST · строки 96–99

```
98 Возвращает GDownsampledOcclusionQueries != 0
```

<a id="sym-1541407"></a>

## DEFINE_GPU_STAT

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 101 · prototype

```
DEFINE_GPU_STAT(HZB)
```

[Одноимённые определения макроса](macros.md#macro-406)

<a id="sym-1541408"></a>

## DECLARE_GPU_DRAWCALL_STAT

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 102 · prototype

```
DECLARE_GPU_DRAWCALL_STAT(BeginOcclusionTests)
```

[Одноимённые определения макроса](macros.md#macro-316)

<a id="sym-1541409"></a>

## FOcclusionQueryHelpers::GetNumBufferedFrames

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 107 · function

```
int32 FOcclusionQueryHelpers::GetNumBufferedFrames(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 107–133

```
109 Объявляет — int32 NumGPUS = 1;
111 Объявляет — static const auto NumBufferedQueriesVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.NumBufferedOcclusionQueries"));
112 Объявляет — EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[FeatureLevel];
114 Объявляет — int32 NumExtraMobileFrames = 0;
115 Если ((FeatureLevel <= ERHIFeatureLevel::ES3_1 || IsVulkanMobileSM5Platform(ShaderPlatform) || IsMetalMobileSM5Platform(ShaderPlatform)) && CVarMobileEnableOcclusionExtraFrame.GetValueOnAnyThread())
117   Операция — NumExtraMobileFrames++
119   Объявляет — bool bNeedsAnotherExtraMobileFrame = IsVulkanPlatform(ShaderPlatform) || IsMetalPlatform(ShaderPlatform) || IsOpenGLPlatform(ShaderPlatform);
120   Записывает в bNeedsAnotherExtraMobileFrame значение bNeedsAnotherExtraMobileFrame || IsVulkanMobileSM5Platform(ShaderPlatform) || IsMetalMobileSM5Platform(ShaderPlatform)
121   Записывает в bNeedsAnotherExtraMobileFrame значение bNeedsAnotherExtraMobileFrame || FDataDrivenShaderPlatformInfo::GetNeedsExtraMobileFrames(ShaderPlatform)
122   Записывает в bNeedsAnotherExtraMobileFrame значение bNeedsAnotherExtraMobileFrame && IsRunningRHIInSeparateThread()
124   Если (bNeedsAnotherExtraMobileFrame)
128     Операция — NumExtraMobileFrames++
132 Возвращает FMath::Clamp<int32>(NumExtraMobileFrames + NumBufferedQueriesVar->GetValueOnAnyThread() * NumGPUS, 1, (int32)FOcclusionQueryHelpers::MaxBufferedOcclusionFrames)
```

<a id="sym-1541410"></a>

## FSceneViewState::ResolvePrecomputedVisibilityData

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 148 · function

```
const uint8 * FSceneViewState::ResolvePrecomputedVisibilityData(FViewInfo & View,const FScene * InScene)
```

AST · строки 148–260

```
150 Объявляет — const uint8* PrecomputedVisibilityData = NULL;
151 Если (InScene->PrecomputedVisibilityHandler && GAllowPrecomputedVisibility && View.Family->EngineShowFlags.PrecomputedVisibility)
153   Объявляет — const FPrecomputedVisibilityHandler& Handler = *InScene->PrecomputedVisibilityHandler;
154   Объявляет — FViewElementPDI VisibilityCellsPDI(&View, nullptr, nullptr);
157   Если ((GShowPrecomputedVisibilityCells || View.Family->EngineShowFlags.PrecomputedVisibilityCells) && !GShowRelevantPrecomputedVisibilityCells)
159     Цикл — for (int32 BucketIndex = 0; BucketIndex < Handler.PrecomputedVisibilityCellBuckets.Num(); BucketIndex++)
161       Цикл — for (int32 CellIndex = 0; CellIndex < Handler.PrecomputedVisibilityCellBuckets[BucketIndex].Cells.Num(); CellIndex++)
163         Объявляет — const FPrecomputedVisibilityCell& CurrentCell = Handler.PrecomputedVisibilityCellBuckets[BucketIndex].Cells[CellIndex];
165         Объявляет — const FBox CellBounds(CurrentCell.Min, CurrentCell.Min + FVector(Handler.PrecomputedVisibilityCellSizeXY, Handler.PrecomputedVisibilityCellSizeXY, Handler.PrecomputedVisibilityCellSizeZ));
166         Если (View.GetCullingFrustum().IntersectBox(CellBounds.GetCenter(), CellBounds.GetExtent()))
168           Вызывает DrawWireBox(&VisibilityCellsPDI, CellBounds, FColor(50, 50, 255), SDPG_World)
175   Объявляет — FVector ViewOrigin = View.CullingOrigin;
176   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
177     Если (const FViewMatrices* FrozenViewMatrices = GetFrozenViewMatrices())
180       Записывает в ViewOrigin значение FrozenViewMatrices->GetViewOrigin()
186   Объявляет — const float FloatOffsetX = (ViewOrigin.X - Handler.PrecomputedVisibilityCellBucketOriginXY.X) / Handler.PrecomputedVisibilityCellSizeXY;
188   Объявляет — const int32 BucketIndexX = FMath::Abs((FMath::TruncToInt(FloatOffsetX) - (FloatOffsetX < 0.0f ? 1 : 0)) / Handler.PrecomputedVisibilityCellBucketSizeXY % Handler.PrecomputedVisibilityNumCellBuckets);
189   Объявляет — const float FloatOffsetY = (ViewOrigin.Y -Handler.PrecomputedVisibilityCellBucketOriginXY.Y) / Handler.PrecomputedVisibilityCellSizeXY;
190   Объявляет — const int32 BucketIndexY = FMath::Abs((FMath::TruncToInt(FloatOffsetY) - (FloatOffsetY < 0.0f ? 1 : 0)) / Handler.PrecomputedVisibilityCellBucketSizeXY % Handler.PrecomputedVisibilityNumCellBuckets);
191   Объявляет — const int32 PrecomputedVisibilityBucketIndex = BucketIndexY * Handler.PrecomputedVisibilityCellBucketSizeXY + BucketIndexX;
193   Вызывает check(PrecomputedVisibilityBucketIndex < Handler.PrecomputedVisibilityCellBuckets.Num())
194   Объявляет — const FPrecomputedVisibilityBucket& CurrentBucket = Handler.PrecomputedVisibilityCellBuckets[PrecomputedVisibilityBucketIndex];
195   Цикл — for (int32 CellIndex = 0; CellIndex < CurrentBucket.Cells.Num(); CellIndex++)
197     Объявляет — const FPrecomputedVisibilityCell& CurrentCell = CurrentBucket.Cells[CellIndex];
199     Объявляет — const FBox CellBounds(CurrentCell.Min, CurrentCell.Min + FVector(Handler.PrecomputedVisibilityCellSizeXY, Handler.PrecomputedVisibilityCellSizeXY, Handler.PrecomputedVisibilityCellSizeZ));
201     Если (CellBounds.IsInside(ViewOrigin))
204       Если (CachedVisibilityChunk && CachedVisibilityHandlerId == InScene->PrecomputedVisibilityHandler->GetId() && CachedVisibilityBucketIndex == PrecomputedVisibilityBucketIndex && CachedVisibilityChunkIndex == CurrentCell.ChunkIndex)
209         Вызывает checkSlow(CachedVisibilityChunk->Num() >= CurrentCell.DataOffset + CurrentBucket.CellDataSize)
210         Записывает в PrecomputedVisibilityData значение &(*CachedVisibilityChunk)[CurrentCell.DataOffset]
212       Иначе
214         Объявляет — const FCompressedVisibilityChunk& CompressedChunk = Handler.PrecomputedVisibilityCellBuckets[PrecomputedVisibilityBucketIndex].CellDataChunks[CurrentCell.ChunkIndex];
215         Записывает в CachedVisibilityBucketIndex значение PrecomputedVisibilityBucketIndex
216         Записывает в CachedVisibilityChunkIndex значение CurrentCell.ChunkIndex
217         Записывает в CachedVisibilityHandlerId значение InScene->PrecomputedVisibilityHandler->GetId()
219         Если (CompressedChunk.bCompressed)
222           Вызывает DecompressedVisibilityChunk.Reset()
223           Вызывает DecompressedVisibilityChunk.AddUninitialized(CompressedChunk.UncompressedSize)
224           Вызывает verify(FCompression::UncompressMemory( NAME_Zlib, DecompressedVisibilityChunk.GetData(), CompressedChunk.UncompressedSize, CompressedChunk.Data.GetData(), CompressedChunk.Data.Num()))
230           Записывает в CachedVisibilityChunk значение &DecompressedVisibilityChunk
232         Иначе
234           Записывает в CachedVisibilityChunk значение &CompressedChunk.Data
237         Вызывает checkSlow(CachedVisibilityChunk->Num() >= CurrentCell.DataOffset + CurrentBucket.CellDataSize)
239         Записывает в PrecomputedVisibilityData значение &(*CachedVisibilityChunk)[CurrentCell.DataOffset]
242       Если (GShowRelevantPrecomputedVisibilityCells)
245         Вызывает DrawWireBox(&VisibilityCellsPDI, CellBounds, FColor(50, 255, 50), SDPG_Foreground)
247       Иначе
249         Выходит из ближайшего цикла или switch — break;
252     Иначе
252       Если (GShowRelevantPrecomputedVisibilityCells)
255         Вызывает DrawWireBox(&VisibilityCellsPDI, CellBounds, FColor(50, 50, 255), SDPG_World)
259 Возвращает PrecomputedVisibilityData
```

<a id="sym-1541411"></a>

## FSceneViewState::TrimOcclusionHistory

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 262 · function

```
void FSceneViewState::TrimOcclusionHistory(float CurrentTime,float MinHistoryTime,float MinQueryTime,int32 FrameNumber)
```

AST · строки 262–281

```
265 Если (FrameNumber % 6 == 0)
267   Объявляет — int32 NumBufferedFrames = FOcclusionQueryHelpers::GetNumBufferedFrames(GetFeatureLevel());
269   Цикл — for(TSet<FPrimitiveOcclusionHistory,FPrimitiveOcclusionHistoryKeyFuncs>::TIterator PrimitiveIt(Occlusion.PrimitiveOcclusionHistorySet); PrimitiveIt; ++PrimitiveIt )
275     Если (PrimitiveIt->LastConsideredTime < MinHistoryTime || PrimitiveIt->LastConsideredTime > CurrentTime)
277       Вызывает PrimitiveIt.RemoveCurrent()
```

<a id="sym-1541412"></a>

## FSceneViewState::IsShadowOccluded

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 283 · function

```
bool FSceneViewState::IsShadowOccluded(FSceneViewState::FProjectedShadowKey ShadowKey,int32 NumBufferedFrames) const
```

AST · строки 283–306

```
287 Объявляет — const uint32 QueryIndex = FOcclusionQueryHelpers::GetQueryLookupIndex(PendingPrevFrameNumber, NumBufferedFrames);
288 Объявляет — const FSceneViewState::ShadowKeyOcclusionQueryMap& ShadowOcclusionQueryMap = ShadowOcclusionQueryMaps[QueryIndex];
289 Объявляет — const FRHIPooledRenderQuery* Query = ShadowOcclusionQueryMap.Find(ShadowKey);
292 Объявляет — uint64 NumSamples = 0;
293 Объявляет — const bool bWaitOnQuery = true;
295 Если (Query && RHIGetRenderQueryResult(Query->GetQuery(), NumSamples, bWaitOnQuery))
298   Возвращает NumSamples == 0
300 Иначе
304   Возвращает false
```

<a id="sym-1541413"></a>

## FSceneViewState::Destroy

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 308 · function

```
void FSceneViewState::Destroy()
```

AST · строки 308–325

```
310 Если (SplitScreenDebugViewState != nullptr)
312   Вызывает SplitScreenDebugViewState->Destroy()
313   Записывает в SplitScreenDebugViewState значение nullptr
316 Объявляет — FSceneViewState* self = this;
317 Вызывает ENQUEUE_RENDER_COMMAND(FSceneViewState_Destroy)( [self](FRHICommandListImmediate& RHICmdList) { // Release the occlusion query data. self->ReleaseResource(); // Defer deletion of the view state until the rendering thread is done with it. delete self; })
```

<a id="sym-1541414"></a>

## FSceneViewState::Destroy::__anoncb7cdb960102

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 319 · function

```
FSceneViewState::Destroy::__anoncb7cdb960102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 319–324

```
318 Захват лямбды — [self]
321 Вызывает self->ReleaseResource()
323 Операция — delete self
```

<a id="sym-1541415"></a>

## FSceneViewState::GetSizeBytes

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 327 · function

```
SIZE_T FSceneViewState::GetSizeBytes() const
```

AST · строки 327–339

```
329 Объявляет — uint32 ShadowOcclusionQuerySize = ShadowOcclusionQueryMaps.GetAllocatedSize();
330 Цикл — for (int32 i = 0; i < ShadowOcclusionQueryMaps.Num(); ++i)
332   Обновляет ShadowOcclusionQuerySize операцией += с ShadowOcclusionQueryMaps[i].GetAllocatedSize()
335 Возвращает sizeof(*this) + ShadowOcclusionQuerySize + PrimitiveFadingStates.GetAllocatedSize() + Occlusion.PrimitiveOcclusionHistorySet.GetAllocatedSize()
```

<a id="sym-1541416"></a>

## FOcclusionQueryIndexBuffer::InitRHI

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 344 · function

```
void FOcclusionQueryIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 344–367

```
346 Объявляет — const uint32 MaxBatchedPrimitives = FOcclusionQueryBatcher::OccludedPrimitiveQueryBatchSize;
347 Объявляет — const uint32 Stride = sizeof(uint16);
348 Объявляет — const uint32 SizeInBytes = MaxBatchedPrimitives * NUM_CUBE_VERTICES * Stride;
350 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateIndex(TEXT("FOcclusionQueryIndexBuffer"), SizeInBytes, Stride) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
356 Объявляет — TRHIBufferInitializer<uint16> Indices = RHICmdList.CreateBufferInitializer(CreateDesc);
358 Цикл — for (uint32 PrimitiveIndex = 0; PrimitiveIndex < MaxBatchedPrimitives; PrimitiveIndex++)
360   Цикл — for(int32 Index = 0;Index < NUM_CUBE_VERTICES;Index++)
362     Записывает в Indices[PrimitiveIndex * NUM_CUBE_VERTICES + Index] значение PrimitiveIndex * 8 + GCubeIndices[Index]
366 Записывает в IndexBufferRHI значение Indices.Finalize()
```

<a id="sym-1541417"></a>

## FFrameBasedOcclusionQueryPool::AllocateQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 371 · function

```
FRHIRenderQuery * FFrameBasedOcclusionQueryPool::AllocateQuery()
```

AST · строки 371–410

```
373 Объявляет — FFrameOcclusionQueries& CurrentFrame = FrameQueries[CurrentFrameIndex];
376 Если (CurrentFrame.FirstFreeIndex < CurrentFrame.Queries.Num())
378   Возвращает CurrentFrame.Queries[CurrentFrame.FirstFreeIndex++]
382 Цикл — for (uint32 Index = 0; Index < UE_ARRAY_COUNT(FrameQueries); ++Index)
384   Если (Index != CurrentFrameIndex)
386     Объявляет — FFrameOcclusionQueries& OtherFrame = FrameQueries[Index];
387     Цикл с условием — while (OtherFrame.FirstFreeIndex < OtherFrame.Queries.Num())
389       Вызывает CurrentFrame.Queries.Add(OtherFrame.Queries.Pop(EAllowShrinking::No))
392     Если (CurrentFrame.FirstFreeIndex < CurrentFrame.Queries.Num())
394       Возвращает CurrentFrame.Queries[CurrentFrame.FirstFreeIndex++]
400 Объявляет — FRenderQueryRHIRef NewQuery = RHICreateRenderQuery(RQT_Occlusion);
401 Если (NewQuery)
403   Вызывает CurrentFrame.Queries.Add(MoveTemp(NewQuery))
404   Возвращает CurrentFrame.Queries[CurrentFrame.FirstFreeIndex++]
406 Иначе
408   Возвращает nullptr
```

<a id="sym-1541418"></a>

## FFrameBasedOcclusionQueryPool::AdvanceFrame

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 412 · function

```
void FFrameBasedOcclusionQueryPool::AdvanceFrame(uint32 InOcclusionFrameCounter,uint32 InNumBufferedFrames,bool bStereoRoundRobin)
```

AST · строки 412–456

```
414 Если (InOcclusionFrameCounter == OcclusionFrameCounter)
416   Завершает вызов без значения
419 Записывает в OcclusionFrameCounter значение InOcclusionFrameCounter
421 Если (bStereoRoundRobin)
423   Обновляет InNumBufferedFrames операцией *= с 2
426 Если (InNumBufferedFrames != NumBufferedFrames)
428   Объявляет — FFrameOcclusionQueries TmpFrameQueries[FOcclusionQueryHelpers::MaxBufferedOcclusionFrames * 2];
430   Цикл — for (uint32 Index = 0; Index < NumBufferedFrames; ++Index)
432     Объявляет — FFrameOcclusionQueries& Frame = FrameQueries[Index];
433     Объявляет — const uint32 NewIndex = FOcclusionQueryHelpers::GetQueryIssueIndex(Frame.OcclusionFrameCounter, InNumBufferedFrames);
434     Объявляет — FFrameOcclusionQueries& NewFrame = TmpFrameQueries[NewIndex];
436     Если (Frame.OcclusionFrameCounter > NewFrame.OcclusionFrameCounter)
438       Вызывает Frame.Queries.Append(MoveTemp(NewFrame.Queries))
439       Вызывает Swap(Frame, NewFrame)
441     Иначе
443       Вызывает NewFrame.Queries.Append(MoveTemp(Frame.Queries))
447   Вызывает Swap(FrameQueries, TmpFrameQueries)
448   Записывает в NumBufferedFrames значение InNumBufferedFrames
451 Записывает в CurrentFrameIndex значение FOcclusionQueryHelpers::GetQueryIssueIndex(OcclusionFrameCounter, NumBufferedFrames)
452 Вызывает check(CurrentFrameIndex < FOcclusionQueryHelpers::MaxBufferedOcclusionFrames * 2)
454 Записывает в FrameQueries[CurrentFrameIndex].FirstFreeIndex значение 0
455 Записывает в FrameQueries[CurrentFrameIndex].OcclusionFrameCounter значение OcclusionFrameCounter
```

<a id="sym-1541419"></a>

## FOcclusionQueryBatcher::FOcclusionQueryBatcher

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 458 · function

```
FOcclusionQueryBatcher::FOcclusionQueryBatcher(class FSceneViewState * ViewState,uint32 InMaxBatchedPrimitives,uint32 InNumInstances)
```

AST · строки 458–464

```
459 Инициализирует — : CurrentBatchOcclusionQuery(NULL) , MaxBatchedPrimitives(InMaxBatchedPrimitives) , NumBatchedPrimitives(0) , OcclusionQueryPool(ViewState ? &ViewState->PrimitiveOcclusionQueryPool : NULL) , NumInstances(InNumInstances)
464 Пустое тело функции.
```

<a id="sym-1541420"></a>

## FOcclusionQueryBatcher::~FOcclusionQueryBatcher

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 466 · function

```
FOcclusionQueryBatcher::~FOcclusionQueryBatcher()
```

AST · строки 466–469

```
468 Вызывает check(!BatchOcclusionQueries.Num())
```

<a id="sym-1541421"></a>

## FOcclusionQueryBatcher::Flush

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 471 · function

```
void FOcclusionQueryBatcher::Flush(FRHICommandList & RHICmdList)
```

AST · строки 471–506

```
473 Если (BatchOcclusionQueries.Num())
476   Объявляет — FRHIBuffer* IndexBufferRHI = GOcclusionQueryIndexBuffer.IndexBufferRHI;
479   Цикл — for(int32 BatchIndex = 0, NumBatches = BatchOcclusionQueries.Num();BatchIndex < NumBatches;BatchIndex++)
481     Объявляет — FOcclusionBatch& Batch = BatchOcclusionQueries[BatchIndex];
482     Объявляет — FRHIRenderQuery* BatchOcclusionQuery = Batch.Query;
483     Объявляет — FRHIBuffer* VertexBufferRHI = Batch.VertexAllocation.VertexBuffer->VertexBufferRHI;
484     Объявляет — uint32 VertexBufferOffset = Batch.VertexAllocation.VertexOffset;
485     Объявляет — const int32 NumPrimitivesThisBatch = (BatchIndex != (NumBatches-1)) ? MaxBatchedPrimitives : NumBatchedPrimitives;
487     Вызывает RHICmdList.BeginRenderQuery(BatchOcclusionQuery)
488     Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, VertexBufferOffset)
489     Вызывает RHICmdList.DrawIndexedPrimitive( IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 8 * NumPrimitivesThisBatch, /*StartIndex=*/ 0, /*NumPrimitives=*/ 12 * NumPrimitivesThisBatch, /*NumInstances=*/ NumInstances )
498     Вызывает RHICmdList.EndRenderQuery(BatchOcclusionQuery)
500   Вызывает INC_DWORD_STAT_BY(STAT_OcclusionQueries,BatchOcclusionQueries.Num())
503   Вызывает BatchOcclusionQueries.Empty(BatchOcclusionQueries.Num())
504   Записывает в CurrentBatchOcclusionQuery значение NULL
```

<a id="sym-1541422"></a>

## FOcclusionQueryBatcher::BatchPrimitive

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 508 · function

```
FRHIRenderQuery * FOcclusionQueryBatcher::BatchPrimitive(const FVector & BoundsOrigin,const FVector & BoundsBoxExtent,FGlobalDynamicVertexBuffer & DynamicVertexBuffer)
```

AST с фрагментами · строки 508–540

```
511 Если (CurrentBatchOcclusionQuery == NULL || NumBatchedPrimitives >= MaxBatchedPrimitives)
513   Вызывает check(OcclusionQueryPool)
514   Записывает в CurrentBatchOcclusionQuery значение new(BatchOcclusionQueries) FOcclusionBatch
515   Записывает в CurrentBatchOcclusionQuery->Query значение OcclusionQueryPool->AllocateQuery()
516   Записывает в CurrentBatchOcclusionQuery->VertexAllocation значение DynamicVertexBuffer.Allocate(MaxBatchedPrimitives * 8 * sizeof(FVector3f))
517   Вызывает check(CurrentBatchOcclusionQuery->VertexAllocation.IsValid())
518   Записывает в NumBatchedPrimitives значение 0
522 Объявляет — const FVector3f PrimitiveBoxMin = FVector3f(BoundsOrigin - BoundsBoxExtent);
523 Объявляет — const FVector3f PrimitiveBoxMax = FVector3f(BoundsOrigin + BoundsBoxExtent);
524 Объявляет — float* RESTRICT Vertices = (float*)CurrentBatchOcclusionQuery->VertexAllocation.Buffer;
525 Записывает в Vertices[ 0] значение PrimitiveBoxMin.X
525 Записывает в Vertices[ 1] значение PrimitiveBoxMin.Y
525 Записывает в Vertices[ 2] значение PrimitiveBoxMin.Z
526 Записывает в Vertices[ 3] значение PrimitiveBoxMin.X
526 Записывает в Vertices[ 4] значение PrimitiveBoxMin.Y
526 Записывает в Vertices[ 5] значение PrimitiveBoxMax.Z
527 Записывает в Vertices[ 6] значение PrimitiveBoxMin.X
527 Записывает в Vertices[ 7] значение PrimitiveBoxMax.Y
527 Записывает в Vertices[ 8] значение PrimitiveBoxMin.Z
528 Записывает в Vertices[ 9] значение PrimitiveBoxMin.X
528 Записывает в Vertices[10] значение PrimitiveBoxMax.Y
528 Записывает в Vertices[11] значение PrimitiveBoxMax.Z
529 Записывает в Vertices[12] значение PrimitiveBoxMax.X
529 Записывает в Vertices[13] значение PrimitiveBoxMin.Y
529 Записывает в Vertices[14] значение PrimitiveBoxMin.Z
530 Записывает в Vertices[15] значение PrimitiveBoxMax.X
530 Записывает в Vertices[16] значение PrimitiveBoxMin.Y
530 Записывает в Vertices[17] значение PrimitiveBoxMax.Z
531 Записывает в Vertices[18] значение PrimitiveBoxMax.X
531 Записывает в Vertices[19] значение PrimitiveBoxMax.Y
531 Записывает в Vertices[20] значение PrimitiveBoxMin.Z
532 Записывает в Vertices[21] значение PrimitiveBoxMax.X
532 Записывает в Vertices[22] значение PrimitiveBoxMax.Y
532 Записывает в Vertices[23] значение PrimitiveBoxMax.Z
535 Обновляет Vertices операцией += с 24
536 Записывает в CurrentBatchOcclusionQuery->VertexAllocation.Buffer значение (uint8*)Vertices
537 Операция — NumBatchedPrimitives++
539 Возвращает CurrentBatchOcclusionQuery->Query
```

<a id="sym-1541423"></a>

## AllocateProjectedShadowOcclusionQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 549 · function

```
bool AllocateProjectedShadowOcclusionQuery(FViewInfo & View,const FProjectedShadowInfo & ProjectedShadowInfo,int32 NumBufferedFrames,EShadowOcclusionQueryIntersectionMode IntersectionMode,FRHIRenderQuery * & ShadowOcclusionQuery)
```

AST · строки 549–607

```
556 Объявляет — bool bIssueQuery = true;
558 Если (IntersectionMode == SOQ_LightInfluenceSphere)
560   Объявляет — FLightSceneProxy& LightProxy = *(ProjectedShadowInfo.GetLightSceneInfo().Proxy);
563   Объявляет — FVector4f StencilingSpherePosAndScale(ForceInit);
564   Вызывает StencilingGeometry::GStencilSphereVertexBuffer.CalcTransform(StencilingSpherePosAndScale, LightProxy.GetBoundingSphere(), View.ViewMatrices.GetPreViewTranslation())
566   Объявляет — const bool bCameraInsideLightGeometry = // Calculate overlap of the conservative sphere that will be rendered vs the camera origin, adding 2xNearClippingDistance of slack to avoid clipping issues FMath::Square(StencilingSpherePosAndScale.W + View.NearClippingDistance * 2.0f) >= StencilingSpherePosAndScale.SizeSquared3() // Always draw backfaces in ortho //@todo - accurate ortho camera / light intersection || !View.IsPerspectiveProjection();
573   Записывает в bIssueQuery значение !bCameraInsideLightGeometry
575 Иначе
575   Если (IntersectionMode == SOQ_NearPlaneVsShadowFrustum)
579     Объявляет — const FVector4f PreShadowToPreViewTranslation(FVector3f(View.ViewMatrices.GetPreViewTranslation() - ProjectedShadowInfo.PreShadowTranslation),0);
583     Объявляет — const bool bIntersectsNearClippingPlane = ProjectedShadowInfo.ReceiverInnerFrustum.IntersectSphere( View.ViewMatrices.GetViewOrigin() + ProjectedShadowInfo.PreShadowTranslation, View.NearClippingDistance * FMath::Sqrt(3.0f) );
588     Записывает в bIssueQuery значение !bIntersectsNearClippingPlane
591 Если (bIssueQuery)
593   Объявляет — FSceneViewState* ViewState = (FSceneViewState*)View.State;
596   Объявляет — FSceneViewState::FProjectedShadowKey Key(ProjectedShadowInfo);
597   Объявляет — const uint32 QueryIndex = FOcclusionQueryHelpers::GetQueryIssueIndex(ViewState->PendingPrevFrameNumber, NumBufferedFrames);
598   Объявляет — FSceneViewState::ShadowKeyOcclusionQueryMap& ShadowOcclusionQueryMap = ViewState->ShadowOcclusionQueryMaps[QueryIndex];
600   Вызывает checkSlow(ShadowOcclusionQueryMap.Find(Key) == NULL)
601   Объявляет — FRHIPooledRenderQuery PooledShadowOcclusionQuery = ViewState->OcclusionQueryPool->AllocateQuery();
602   Записывает в ShadowOcclusionQuery значение PooledShadowOcclusionQuery.GetQuery()
603   Вызывает ShadowOcclusionQueryMap.Add(Key, MoveTemp(PooledShadowOcclusionQuery))
606 Возвращает bIssueQuery
```

<a id="sym-1541424"></a>

## ExecutePointLightShadowOcclusionQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 609 · function

```
void ExecutePointLightShadowOcclusionQuery(FRHICommandList & RHICmdList,FViewInfo & View,const FProjectedShadowInfo & ProjectedShadowInfo,const TShaderRef<FOcclusionQueryVS> & VertexShader,FRHIRenderQuery * ShadowOcclusionQuery)
```

AST · строки 609–624

```
611 Объявляет — FLightSceneProxy& LightProxy = *(ProjectedShadowInfo.GetLightSceneInfo().Proxy);
614 Объявляет — FSphere LightBounds = LightProxy.GetBoundingSphere();
616 Вызывает RHICmdList.BeginRenderQuery(ShadowOcclusionQuery)
619 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, View, LightBounds)
621 Вызывает StencilingGeometry::DrawVectorSphere(RHICmdList)
623 Вызывает RHICmdList.EndRenderQuery(ShadowOcclusionQuery)
```

<a id="sym-1541425"></a>

## PrepareDirectionalLightShadowOcclusionQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 626 · function

```
void PrepareDirectionalLightShadowOcclusionQuery(uint32 & BaseVertexIndex,TRHIBufferInitializer<FVector3f> & DestinationBuffer,const FViewInfo & View,const FProjectedShadowInfo & ProjectedShadowInfo)
```

AST · строки 626–659

```
628 Объявляет — const FViewMatrices& ViewMatrices = View.GetShadowViewMatrices();
630 Объявляет — const FMatrix& ViewMatrix = ViewMatrices.GetWorldToView();
631 Объявляет — const FMatrix& ProjectionMatrix = ViewMatrices.GetViewToClip();
632 Объявляет — const FVector CameraDirection = ViewMatrix.GetColumn(2);
633 Объявляет — const float SplitNear = ProjectedShadowInfo.CascadeSettings.SplitNear;
635 Объявляет — float AspectRatio = ProjectionMatrix.M[1][1] / ProjectionMatrix.M[0][0];
636 Объявляет — float HalfFOV = ViewMatrices.IsPerspectiveProjection() ? FMath::Atan(1.0f / ProjectionMatrix.M[0][0]) : PI / 4.0f;
639 Объявляет — const float StartHorizontalLength = SplitNear * FMath::Tan(HalfFOV);
640 Объявляет — const FVector StartCameraRightOffset = ViewMatrix.GetColumn(0) * StartHorizontalLength;
641 Объявляет — const float StartVerticalLength = StartHorizontalLength / AspectRatio;
642 Объявляет — const FVector StartCameraUpOffset = ViewMatrix.GetColumn(1) * StartVerticalLength;
644 Объявляет — FVector3f Verts[4] = { FVector3f(CameraDirection * SplitNear + StartCameraRightOffset + StartCameraUpOffset), FVector3f(CameraDirection * SplitNear + StartCameraRightOffset - StartCameraUpOffset), FVector3f(CameraDirection * SplitNear - StartCameraRightOffset - StartCameraUpOffset), FVector3f(CameraDirection * SplitNear - StartCameraRightOffset + StartCameraUpOffset) };
652 Записывает в DestinationBuffer[BaseVertexIndex + 0] значение Verts[0]
653 Записывает в DestinationBuffer[BaseVertexIndex + 1] значение Verts[3]
654 Записывает в DestinationBuffer[BaseVertexIndex + 2] значение Verts[2]
655 Записывает в DestinationBuffer[BaseVertexIndex + 3] значение Verts[0]
656 Записывает в DestinationBuffer[BaseVertexIndex + 4] значение Verts[2]
657 Записывает в DestinationBuffer[BaseVertexIndex + 5] значение Verts[1]
658 Обновляет BaseVertexIndex операцией += с 6
```

<a id="sym-1541426"></a>

## ExecuteDirectionalLightShadowOcclusionQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 661 · function

```
void ExecuteDirectionalLightShadowOcclusionQuery(FRHICommandList & RHICmdList,uint32 & BaseVertexIndex,FRHIRenderQuery * ShadowOcclusionQuery)
```

AST · строки 661–669

```
663 Вызывает RHICmdList.BeginRenderQuery(ShadowOcclusionQuery)
665 Вызывает RHICmdList.DrawPrimitive(BaseVertexIndex, 2, 1)
666 Обновляет BaseVertexIndex операцией += с 6
668 Вызывает RHICmdList.EndRenderQuery(ShadowOcclusionQuery)
```

<a id="sym-1541427"></a>

## PrepareProjectedShadowOcclusionQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 671 · function

```
void PrepareProjectedShadowOcclusionQuery(uint32 & BaseVertexIndex,TRHIBufferInitializer<FVector3f> & DestinationBuffer,const FViewInfo & View,const FProjectedShadowInfo & ProjectedShadowInfo)
```

AST · строки 671–700

```
675 Объявляет — const FVector4f PreShadowToPreViewTranslation(FVector3f(View.ViewMatrices.GetPreViewTranslation() - ProjectedShadowInfo.PreShadowTranslation), 0);
678 Цикл — for (uint32 Z = 0; Z < 2; Z++)
680   Цикл — for (uint32 Y = 0; Y < 2; Y++)
682     Цикл — for (uint32 X = 0; X < 2; X++)
684       Объявляет — const FVector4f UnprojectedVertex = ProjectedShadowInfo.InvReceiverInnerMatrix.TransformFVector4( FVector4f( (X ? -1.0f : 1.0f), (Y ? -1.0f : 1.0f), (Z ? 0.0f : 1.0f), 1.0f) );
691       Объявляет — const FVector3f ProjectedVertex = UnprojectedVertex / UnprojectedVertex.W + PreShadowToPreViewTranslation;
692       Объявляет — const uint16 CubeVertexIndex = GetCubeVertexIndex(X, Y, Z);
694       Вызывает DestinationBuffer.WriteValueAtIndex(BaseVertexIndex + CubeVertexIndex, ProjectedVertex)
699 Обновляет BaseVertexIndex операцией += с 8
```

<a id="sym-1541428"></a>

## ExecuteProjectedShadowOcclusionQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 702 · function

```
void ExecuteProjectedShadowOcclusionQuery(FRHICommandList & RHICmdList,uint32 & BaseVertexIndex,FRHIRenderQuery * ShadowOcclusionQuery)
```

AST · строки 702–711

```
705 Вызывает RHICmdList.BeginRenderQuery(ShadowOcclusionQuery)
707 Вызывает RHICmdList.DrawIndexedPrimitive(GCubeIndexBuffer.IndexBufferRHI, BaseVertexIndex, 0, 8, 0, 12, 1)
708 Обновляет BaseVertexIndex операцией += с 8
710 Вызывает RHICmdList.EndRenderQuery(ShadowOcclusionQuery)
```

<a id="sym-1541429"></a>

## AllocatePlanarReflectionOcclusionQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 713 · function

```
bool AllocatePlanarReflectionOcclusionQuery(const FViewInfo & View,const FPlanarReflectionSceneProxy * SceneProxy,int32 NumBufferedFrames,FRHIRenderQuery * & OcclusionQuery)
```

AST · строки 713–758

```
715 Объявляет — FSceneViewState* ViewState = (FSceneViewState*)View.State;
717 Объявляет — bool bAllowBoundsTest = false;
719 Если (View.GetCullingFrustum().IntersectBox(SceneProxy->WorldBounds.GetCenter(), SceneProxy->WorldBounds.GetExtent()))
721   Объявляет — const FBoxSphereBounds OcclusionBounds(SceneProxy->WorldBounds);
723   Если (View.bHasNearClippingPlane)
725     Записывает в bAllowBoundsTest значение View.NearClippingPlane.PlaneDot(OcclusionBounds.Origin) < -(FVector::BoxPushOut(View.NearClippingPlane, OcclusionBounds.BoxExtent))
729   Иначе
729     Если (!View.IsPerspectiveProjection())
732       Записывает в bAllowBoundsTest значение View.WorldToScreen(OcclusionBounds.Origin).Z - View.ViewMatrices.GetViewToClip().M[2][2] * OcclusionBounds.SphereRadius < 1
734     Иначе
736       Записывает в bAllowBoundsTest значение OcclusionBounds.SphereRadius < HALF_WORLD_MAX
740 Объявляет — uint32 OcclusionFrameCounter = ViewState->OcclusionFrameCounter;
741 Объявляет — FIndividualOcclusionHistory& OcclusionHistory = ViewState->PlanarReflectionOcclusionHistories.FindOrAdd(SceneProxy->PlanarReflectionId);
742 Вызывает OcclusionHistory.ReleaseQuery(OcclusionFrameCounter, NumBufferedFrames)
744 Если (bAllowBoundsTest)
747   Объявляет — FRHIPooledRenderQuery PooledOcclusionQuery = ViewState->OcclusionQueryPool->AllocateQuery();
748   Записывает в OcclusionQuery значение PooledOcclusionQuery.GetQuery()
750   Вызывает OcclusionHistory.SetCurrentQuery(OcclusionFrameCounter, MoveTemp(PooledOcclusionQuery), NumBufferedFrames)
752 Иначе
754   Вызывает OcclusionHistory.SetCurrentQuery(OcclusionFrameCounter, FRHIPooledRenderQuery(), NumBufferedFrames)
757 Возвращает bAllowBoundsTest
```

<a id="sym-1541430"></a>

## PreparePlanarReflectionOcclusionQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 760 · function

```
void PreparePlanarReflectionOcclusionQuery(uint32 & BaseVertexIndex,TRHIBufferInitializer<FVector3f> & DestinationBuffer,const FViewInfo & View,const FPlanarReflectionSceneProxy * SceneProxy)
```

AST · строки 760–775

```
762 Объявляет — const FVector3f PrimitiveBoxMin = FVector3f(SceneProxy->WorldBounds.Min + View.ViewMatrices.GetPreViewTranslation());
763 Объявляет — const FVector3f PrimitiveBoxMax = FVector3f(SceneProxy->WorldBounds.Max + View.ViewMatrices.GetPreViewTranslation());
765 Вызывает DestinationBuffer.WriteValueAtIndex(BaseVertexIndex + 0, FVector3f(PrimitiveBoxMin.X, PrimitiveBoxMin.Y, PrimitiveBoxMin.Z))
766 Вызывает DestinationBuffer.WriteValueAtIndex(BaseVertexIndex + 1, FVector3f(PrimitiveBoxMin.X, PrimitiveBoxMin.Y, PrimitiveBoxMax.Z))
767 Вызывает DestinationBuffer.WriteValueAtIndex(BaseVertexIndex + 2, FVector3f(PrimitiveBoxMin.X, PrimitiveBoxMax.Y, PrimitiveBoxMin.Z))
768 Вызывает DestinationBuffer.WriteValueAtIndex(BaseVertexIndex + 3, FVector3f(PrimitiveBoxMin.X, PrimitiveBoxMax.Y, PrimitiveBoxMax.Z))
769 Вызывает DestinationBuffer.WriteValueAtIndex(BaseVertexIndex + 4, FVector3f(PrimitiveBoxMax.X, PrimitiveBoxMin.Y, PrimitiveBoxMin.Z))
770 Вызывает DestinationBuffer.WriteValueAtIndex(BaseVertexIndex + 5, FVector3f(PrimitiveBoxMax.X, PrimitiveBoxMin.Y, PrimitiveBoxMax.Z))
771 Вызывает DestinationBuffer.WriteValueAtIndex(BaseVertexIndex + 6, FVector3f(PrimitiveBoxMax.X, PrimitiveBoxMax.Y, PrimitiveBoxMin.Z))
772 Вызывает DestinationBuffer.WriteValueAtIndex(BaseVertexIndex + 7, FVector3f(PrimitiveBoxMax.X, PrimitiveBoxMax.Y, PrimitiveBoxMax.Z))
774 Обновляет BaseVertexIndex операцией += с 8
```

<a id="sym-1541431"></a>

## ExecutePlanarReflectionOcclusionQuery

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 777 · function

```
void ExecutePlanarReflectionOcclusionQuery(FRHICommandList & RHICmdList,uint32 & BaseVertexIndex,FRHIRenderQuery * OcclusionQuery)
```

AST · строки 777–786

```
780 Вызывает RHICmdList.BeginRenderQuery(OcclusionQuery)
782 Вызывает RHICmdList.DrawIndexedPrimitive(GCubeIndexBuffer.IndexBufferRHI, BaseVertexIndex, 0, 8, 0, 12, 1)
783 Обновляет BaseVertexIndex операцией += с 8
785 Вызывает RHICmdList.EndRenderQuery(OcclusionQuery)
```

<a id="sym-1541432"></a>

## FHZBOcclusionTester::FHZBOcclusionTester

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 788 · function

```
FHZBOcclusionTester::FHZBOcclusionTester()
```

AST · строки 788–793

```
789 Инициализирует — : ResultsBuffer(nullptr) , ResultsBufferRowPitch(0)
792 Вызывает SetInvalidFrameNumber()
```

<a id="sym-1541433"></a>

## FHZBOcclusionTester::IsValidFrame

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 795 · function

```
bool FHZBOcclusionTester::IsValidFrame(uint32 FrameNumber) const
```

AST · строки 795–798

```
797 Возвращает (FrameNumber & FrameNumberMask) == ValidFrameNumber
```

<a id="sym-1541434"></a>

## FHZBOcclusionTester::SetValidFrameNumber

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 800 · function

```
void FHZBOcclusionTester::SetValidFrameNumber(uint32 FrameNumber)
```

AST · строки 800–805

```
802 Записывает в ValidFrameNumber значение FrameNumber & FrameNumberMask
804 Вызывает checkSlow(!IsInvalidFrame())
```

<a id="sym-1541435"></a>

## FHZBOcclusionTester::IsInvalidFrame

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 807 · function

```
bool FHZBOcclusionTester::IsInvalidFrame() const
```

Результат определяет оператор == для левого операнда ValidFrameNumber и правого операнда InvalidFrameNumber.

AST · строки 807–810

```
809 Возвращает ValidFrameNumber == InvalidFrameNumber
```

<a id="sym-1541436"></a>

## FHZBOcclusionTester::SetInvalidFrameNumber

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 812 · function

```
void FHZBOcclusionTester::SetInvalidFrameNumber()
```

AST · строки 812–818

```
815 Записывает в ValidFrameNumber значение InvalidFrameNumber
817 Вызывает checkSlow(IsInvalidFrame())
```

<a id="sym-1541437"></a>

## FHZBOcclusionTester::InitRHI

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 820 · function

```
void FHZBOcclusionTester::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 820–826

```
822 Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5)
824   Вызывает ResultsReadback.Reset(new FRHIGPUTextureReadback(TEXT("HZBGPUReadback")))
```

<a id="sym-1541438"></a>

## FHZBOcclusionTester::ReleaseRHI

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 828 · function

```
void FHZBOcclusionTester::ReleaseRHI()
```

AST · строки 828–834

```
830 Если (GetFeatureLevel() >= ERHIFeatureLevel::SM5)
832   Вызывает ResultsReadback.Reset()
```

<a id="sym-1541439"></a>

## FHZBOcclusionTester::AddBounds

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 836 · function

```
uint32 FHZBOcclusionTester::AddBounds(const FVector & BoundsCenter,const FVector & BoundsExtent)
```

AST · строки 836–843

```
838 Объявляет — uint32 Index = Primitives.AddUninitialized();
839 Вызывает check( Index < SizeX * SizeY )
840 Записывает в Primitives[ Index ].Center значение BoundsCenter
841 Записывает в Primitives[ Index ].Extent значение BoundsExtent
842 Возвращает Index
```

<a id="sym-1541440"></a>

## FHZBOcclusionTester::MapResults

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 845 · function

```
void FHZBOcclusionTester::MapResults(FRHICommandListImmediate & RHICmdList)
```

AST · строки 845–874

```
847 Вызывает check( !ResultsBuffer )
849 Если (!IsInvalidFrame() )
852   Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUQuery);
854   Вызывает SCOPED_GPU_MASK(RHICmdList, ResultsReadback->GetLastCopyGPUMask())
856   Объявляет — int32 ResultBufferHeight = 0;
857   Записывает в ResultsBufferRowPitch значение 0
858   Записывает в ResultsBuffer значение reinterpret_cast<const uint8*>(ResultsReadback->Lock(ResultsBufferRowPitch, &ResultBufferHeight))
859   Если (ResultsBuffer)
861     Вызывает check(ResultsBufferRowPitch >= SizeX)
862     Вызывает check(ResultBufferHeight >= SizeY)
868 Если ( ResultsBuffer == nullptr )
870   Объявляет — static uint8 FirstFrameBuffer[] = { 255 };
871   Записывает в ResultsBuffer значение FirstFrameBuffer
872   Вызывает SetInvalidFrameNumber()
```

<a id="sym-1541441"></a>

## FHZBOcclusionTester::UnmapResults

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 876 · function

```
void FHZBOcclusionTester::UnmapResults(FRHICommandListImmediate & RHICmdList)
```

AST · строки 876–885

```
878 Вызывает check( ResultsBuffer )
879 Если (!IsInvalidFrame())
881   Вызывает SCOPED_GPU_MASK(RHICmdList, ResultsReadback->GetLastCopyGPUMask())
882   Вызывает ResultsReadback->Unlock()
884 Записывает в ResultsBuffer значение nullptr
```

<a id="sym-1541442"></a>

## FHZBOcclusionTester::IsVisible

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 887 · function

```
bool FHZBOcclusionTester::IsVisible(uint32 Index) const
```

AST · строки 887–918

```
889 Вызывает checkSlow( ResultsBuffer )
890 Вызывает checkSlow( Index < SizeX * SizeY )
894 Ветка препроцессора — #if 0
895   Возвращает ResultsBuffer[ 4 * Index ] != 0
896   Ветка препроцессора — #elif 0
897     Объявляет — uint32 x = FMath::ReverseMortonCode2( Index >> 0 );
898     Объявляет — uint32 y = FMath::ReverseMortonCode2( Index >> 1 );
899     Объявляет — uint32 m = x + y * SizeX;
900     Возвращает ResultsBuffer[ 4 * m ] != 0
901     Ветка препроцессора — #else
904       Объявляет — const uint32 BlockSize = 8;
905       Объявляет — const uint32 SizeInBlocksX = SizeX / BlockSize;
906       Объявляет — const uint32 SizeInBlocksY = SizeY / BlockSize;
908       Объявляет — const int32 BlockIndex = Index / (BlockSize * BlockSize);
909       Объявляет — const int32 BlockX = BlockIndex % SizeInBlocksX;
910       Объявляет — const int32 BlockY = BlockIndex / SizeInBlocksY;
912       Объявляет — const int32 b = Index % (BlockSize * BlockSize);
913       Объявляет — const int32 x = BlockX * BlockSize + b % BlockSize;
914       Объявляет — const int32 y = BlockY * BlockSize + b / BlockSize;
916       Возвращает ResultsBuffer[ 4 * (x + y * ResultsBufferRowPitch) ] != 0
```

<a id="sym-1541443"></a>

## FHZBTestPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 923 · prototype

```
FHZBTestPS::DECLARE_GLOBAL_SHADER(FHZBTestPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1541444"></a>

## FHZBTestPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 924 · function

```
FHZBTestPS::SHADER_USE_PARAMETER_STRUCT(FHZBTestPS,FGlobalShader)
```

Возвращает результат IsFeatureLevelSupported с аргументами Parameters.Platform, ERHIFeatureLevel::SM5. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 924–941

```
940 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5)
```

<a id="sym-1541445"></a>

## RDG_TEXTURE_ACCESS

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 947 · function

```
FHZBOcclusionUpdateTexturesParameters, RDG_TEXTURE_ACCESS(BoundsCenterTexture,ERHIAccess::CopyDest)
```

Границы Ctags · строки 947–1063

```
953 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "SubmitHZB")
955 Объявляет — FSceneViewState* ViewState = (FSceneViewState*)View.State;
956 Если ( !ViewState )
958   Завершает вызов без значения
961 Объявляет — FRDGTextureRef BoundsCenterTexture = nullptr;
962 Объявляет — FRDGTextureRef BoundsExtentTexture = nullptr;
965 Объявляет — const FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(FIntPoint(SizeX, SizeY), PF_A32B32G32R32F, FClearValueBinding::None, TexCreate_RenderTargetable | TexCreate_ShaderResource));
966 Записывает в BoundsCenterTexture значение GraphBuilder.CreateTexture(Desc, TEXT("HZBBoundsCenter"))
967 Записывает в BoundsExtentTexture значение GraphBuilder.CreateTexture(Desc, TEXT("HZBBoundsExtent"))
970 Объявляет — FRDGTextureRef ResultsTextureGPU = nullptr;
972 Объявляет — const FRDGTextureDesc Desc(FRDGTextureDesc::Create2D(FIntPoint(SizeX, SizeY), PF_B8G8R8A8, FClearValueBinding::None, TexCreate_ShaderResource | TexCreate_RenderTargetable));
973 Записывает в ResultsTextureGPU значение GraphBuilder.CreateTexture(Desc, TEXT("HZBResultsGPU"))
977 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FHZBOcclusionUpdateTexturesParameters>();
978 Записывает в PassParameters->BoundsCenterTexture значение BoundsCenterTexture
979 Записывает в PassParameters->BoundsExtentTexture значение BoundsExtentTexture
981 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("UpdateTextures"), PassParameters, ERDGPassFlags::Copy, [Primitives = MoveTemp(Primitives), BoundsCenterTexture, BoundsExtentTexture](FRHICommandListImmediate& RHICmdList) { // Update in blocks to avoid large update const uint32 BlockSize = 8; const uint32 SizeInBlocksX = SizeX / BlockSize; const uint32 SizeInBlocksY = SizeY / BlockSize; const uint32 BlockStride = BlockSize * 4 * sizeof(float); float CenterBuffer[BlockSize * BlockSize][4]; float ExtentBuffer[BlockSize * BlockSize][4]; const uint32 NumPrimitives = Primitives.Num(); for (uint32 i = 0; i < NumPrimitives; i += BlockSize * BlockSize) { const uint32 BlockEnd = FMath::Min(BlockSize * BlockSize, NumPrimitives - i); for (uint32 b = 0; b < BlockEnd; b++) { const FOcclusionPrimitive& Primitive = Primitives[i + b]; CenterBuffer[b][0] = Primitive.Center.X; CenterBuffer[b][1] = Primitive.Center.Y; CenterBuffer[b][2] = Primitive.Center.Z; CenterBuffer[b][3] = 0.0f; ExtentBuffer[b][0] = Primitive.Extent.X; ExtentBuffer[b][1] = Primitive.Extent.Y; ExtentBuffer[b][2] = Primitive.Extent.Z; ExtentBuffer[b][3] = 1.0f; } // Clear rest of block if (BlockEnd < BlockSize * BlockSize) { FMemory::Memset((float*)CenterBuffer + BlockEnd * 4, 0, sizeof(CenterBuffer) - BlockEnd * 4 * sizeof(float)); FMemory::Memset((float*)ExtentBuffer + BlockEnd * 4, 0, sizeof(ExtentBuffer) - BlockEnd * 4 * sizeof(float)); } const int32 BlockIndex = i / (BlockSize * BlockSize); const int32 BlockX = BlockIndex % SizeInBlocksX; const int32 BlockY = BlockIndex / SizeInBlocksY; FUpdateTextureRegion2D Region(BlockX * BlockSize, BlockY * BlockSize, 0, 0, BlockSize, BlockSize); RHICmdList.UpdateTexture2D((FRHITexture*)BoundsCenterTexture->GetRHI(), 0, Region, BlockStride, (uint8*)CenterBuffer); RHICmdList.UpdateTexture2D((FRHITexture*)BoundsExtentTexture->GetRHI(), 0, Region, BlockStride, (uint8*)ExtentBuffer); } })
1035 Объявляет — FHZBTestPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FHZBTestPS::FParameters>();
1036 Записывает в PassParameters->View значение View.ViewUniformBuffer
1037 Записывает в PassParameters->BoundsCenterTexture значение BoundsCenterTexture
1038 Записывает в PassParameters->BoundsExtentTexture значение BoundsExtentTexture
1039 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(ResultsTextureGPU, ERenderTargetLoadAction::ENoAction)
1040 Записывает в PassParameters->HZBParameters значение GetHZBParameters(GraphBuilder, View, EHZBType::FurthestHZB)
1042 Записывает в PassParameters->BoundsCenterSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1043 Записывает в PassParameters->BoundsExtentSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1045 Записывает в PassParameters->InvTestTargetSize значение FVector2f(1.0f / float(SizeX), 1.0f / float(SizeY))
1047 Объявляет — TShaderMapRef< FHZBTestPS > PixelShader(View.ShaderMap);
1049 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, View.ShaderMap, RDG_EVENT_NAME("TestHZB"), PixelShader, PassParameters, FIntRect(0, 0, SizeX, SizeY), TStaticBlendState<>::GetRHI(), TStaticRasterizerState<>::GetRHI(), TStaticDepthStencilState<false, CF_Always>::GetRHI())
1062 Вызывает AddEnqueueCopyPass(GraphBuilder, ResultsReadback.Get(), ResultsTextureGPU)
```

<a id="sym-1541446"></a>

## RDG_TEXTURE_ACCESS::__anoncb7cdb960202

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 986 · function

```
RDG_TEXTURE_ACCESS::__anoncb7cdb960202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 986–1030

```
985 Захват лямбды — [Primitives = MoveTemp(Primitives), BoundsCenterTexture, BoundsExtentTexture]
988 Объявляет — const uint32 BlockSize = 8;
989 Объявляет — const uint32 SizeInBlocksX = SizeX / BlockSize;
990 Объявляет — const uint32 SizeInBlocksY = SizeY / BlockSize;
991 Объявляет — const uint32 BlockStride = BlockSize * 4 * sizeof(float);
993 Объявляет — float CenterBuffer[BlockSize * BlockSize][4];
994 Объявляет — float ExtentBuffer[BlockSize * BlockSize][4];
996 Объявляет — const uint32 NumPrimitives = Primitives.Num();
997 Цикл — for (uint32 i = 0; i < NumPrimitives; i += BlockSize * BlockSize)
999   Объявляет — const uint32 BlockEnd = FMath::Min(BlockSize * BlockSize, NumPrimitives - i);
1000   Цикл — for (uint32 b = 0; b < BlockEnd; b++)
1002     Объявляет — const FOcclusionPrimitive& Primitive = Primitives[i + b];
1004     Записывает в CenterBuffer[b][0] значение Primitive.Center.X
1005     Записывает в CenterBuffer[b][1] значение Primitive.Center.Y
1006     Записывает в CenterBuffer[b][2] значение Primitive.Center.Z
1007     Записывает в CenterBuffer[b][3] значение 0.0f
1009     Записывает в ExtentBuffer[b][0] значение Primitive.Extent.X
1010     Записывает в ExtentBuffer[b][1] значение Primitive.Extent.Y
1011     Записывает в ExtentBuffer[b][2] значение Primitive.Extent.Z
1012     Записывает в ExtentBuffer[b][3] значение 1.0f
1016   Если (BlockEnd < BlockSize * BlockSize)
1018     Вызывает FMemory::Memset((float*)CenterBuffer + BlockEnd * 4, 0, sizeof(CenterBuffer) - BlockEnd * 4 * sizeof(float))
1019     Вызывает FMemory::Memset((float*)ExtentBuffer + BlockEnd * 4, 0, sizeof(ExtentBuffer) - BlockEnd * 4 * sizeof(float))
1022   Объявляет — const int32 BlockIndex = i / (BlockSize * BlockSize);
1023   Объявляет — const int32 BlockX = BlockIndex % SizeInBlocksX;
1024   Объявляет — const int32 BlockY = BlockIndex / SizeInBlocksY;
1026   Объявляет — FUpdateTextureRegion2D Region(BlockX * BlockSize, BlockY * BlockSize, 0, 0, BlockSize, BlockSize);
1027   Вызывает RHICmdList.UpdateTexture2D((FRHITexture*)BoundsCenterTexture->GetRHI(), 0, Region, BlockStride, (uint8*)CenterBuffer)
1028   Вызывает RHICmdList.UpdateTexture2D((FRHITexture*)BoundsExtentTexture->GetRHI(), 0, Region, BlockStride, (uint8*)ExtentBuffer)
```

<a id="sym-1541447"></a>

## TrimAllOcclusionHistory

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1065 · function

```
void TrimAllOcclusionHistory(TArrayView<FViewInfo> Views)
```

AST · строки 1065–1075

```
1067 Перебор — for (const FViewInfo& View : Views)
1069   Если (View.Family && View.ViewState)
1071     Объявляет — const double RealTimeSeconds = View.Family->Time.GetRealTimeSeconds();
1072     Вызывает View.ViewState->TrimOcclusionHistory(RealTimeSeconds, RealTimeSeconds - GEngine->PrimitiveProbablyVisibleTime, RealTimeSeconds, View.ViewState->OcclusionFrameCounter)
```

<a id="sym-1541448"></a>

## AllocateOcclusionTests

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1077 · function

```
void AllocateOcclusionTests(const FScene * Scene,FViewOcclusionQueriesPerView & QueriesPerView,TArrayView<FViewInfo> Views,const FVisibleLightInfoArray & VisibleLightInfos)
```

AST · строки 1077–1230

```
1079 Вызывает SCOPED_NAMED_EVENT(FSceneRenderer_AllocateOcclusionTests, FColor::Emerald)
1081 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = Scene->GetFeatureLevel();
1082 Объявляет — const int32 NumBufferedFrames = FOcclusionQueryHelpers::GetNumBufferedFrames(FeatureLevel);
1084 Объявляет — bool bBatchedQueries = false;
1086 Вызывает QueriesPerView.AddDefaulted(Views.Num())
1089 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1092   Объявляет — FViewInfo& View = Views[ViewIndex];
1093   Если (View.bIsSinglePassStereo && IStereoRendering::IsASecondaryPass(View.StereoPass))
1095     Переходит к следующей итерации — continue;
1098   Объявляет — FViewOcclusionQueries& ViewQuery = QueriesPerView[ViewIndex];
1099   Объявляет — FSceneViewState* ViewState = (FSceneViewState*)View.State;
1100   Объявляет — const FSceneViewFamily& ViewFamily = *View.Family;
1102   Если (ViewState && !View.bDisableQuerySubmissions)
1105     Объявляет — const uint32 QueryIndex = FOcclusionQueryHelpers::GetQueryIssueIndex(ViewState->PendingPrevFrameNumber, NumBufferedFrames);
1106     Объявляет — FSceneViewState::ShadowKeyOcclusionQueryMap& ShadowOcclusionQueryMap = ViewState->ShadowOcclusionQueryMaps[QueryIndex];
1109     Вызывает ViewState->TrimOcclusionHistory(ViewFamily.Time.GetRealTimeSeconds(), ViewFamily.Time.GetRealTimeSeconds() - GEngine->PrimitiveProbablyVisibleTime, ViewFamily.Time.GetRealTimeSeconds(), ViewState->OcclusionFrameCounter)
1112     Вызывает ShadowOcclusionQueryMap.Reset()
1114     Если (FeatureLevel > ERHIFeatureLevel::ES3_1)
1116       Цикл — for (auto LightIt = Scene->Lights.CreateConstIterator(); LightIt; ++LightIt)
1118         Объявляет — const FVisibleLightInfo& VisibleLightInfo = VisibleLightInfos[LightIt.GetIndex()];
1120         Цикл — for (int32 ShadowIndex = 0; ShadowIndex < VisibleLightInfo.AllProjectedShadows.Num(); ShadowIndex++)
1122           Объявляет — const FProjectedShadowInfo& ProjectedShadowInfo = *VisibleLightInfo.AllProjectedShadows[ShadowIndex];
1124           Если (ProjectedShadowInfo.DependentView && ProjectedShadowInfo.DependentView != &View)
1126             Переходит к следующей итерации — continue;
1129           Если (!IsShadowCacheModeOcclusionQueryable(ProjectedShadowInfo.CacheMode))
1132             Переходит к следующей итерации — continue;
1135           Если (ProjectedShadowInfo.HasVirtualShadowMap())
1138             Переходит к следующей итерации — continue;
1140           Если (ProjectedShadowInfo.IsWholeScenePointLightShadow())
1142             Объявляет — FRHIRenderQuery* ShadowOcclusionQuery;
1143             Если (AllocateProjectedShadowOcclusionQuery(View, ProjectedShadowInfo, NumBufferedFrames, SOQ_LightInfluenceSphere, ShadowOcclusionQuery))
1145               Вызывает ViewQuery.LocalLightQueryInfos.Add(&ProjectedShadowInfo)
1146               Вызывает ViewQuery.LocalLightQueries.Add(ShadowOcclusionQuery)
1147               Вызывает checkSlow(ViewQuery.LocalLightQueryInfos.Num() == ViewQuery.LocalLightQueries.Num())
1148               Записывает в bBatchedQueries значение true
1151           Иначе
1151             Если (ProjectedShadowInfo.IsWholeSceneDirectionalShadow())
1154               Если (GOcclusionCullCascadedShadowMaps && ProjectedShadowInfo.CascadeSettings.ShadowSplitIndex > 0)
1156                 Объявляет — FRHIRenderQuery* ShadowOcclusionQuery;
1157                 Если (AllocateProjectedShadowOcclusionQuery(View, ProjectedShadowInfo, NumBufferedFrames, SOQ_None, ShadowOcclusionQuery))
1159                   Вызывает ViewQuery.CSMQueryInfos.Add(&ProjectedShadowInfo)
1160                   Вызывает ViewQuery.CSMQueries.Add(ShadowOcclusionQuery)
1161                   Вызывает checkSlow(ViewQuery.CSMQueryInfos.Num() == ViewQuery.CSMQueries.Num())
1162                   Записывает в bBatchedQueries значение true
1166             Иначе
1166               Если ( // Don't query preshadows, since they are culled if their subject is occluded.
							!ProjectedShadowInfo.bPreShadow
							// Don't query if any subjects are visible because the shadow frustum will be definitely unoccluded && !ProjectedShadowInfo.SubjectsVisible(View))
1172                 Объявляет — FRHIRenderQuery* ShadowOcclusionQuery;
1173                 Если (AllocateProjectedShadowOcclusionQuery(View, ProjectedShadowInfo, NumBufferedFrames, SOQ_NearPlaneVsShadowFrustum, ShadowOcclusionQuery))
1175                   Вызывает ViewQuery.ShadowQueryInfos.Add(&ProjectedShadowInfo)
1176                   Вызывает ViewQuery.ShadowQueries.Add(ShadowOcclusionQuery)
1177                   Вызывает checkSlow(ViewQuery.ShadowQueryInfos.Num() == ViewQuery.ShadowQueries.Num())
1178                   Записывает в bBatchedQueries значение true
1184         Цикл — for (int32 ShadowIndex = 0; ShadowIndex < VisibleLightInfo.OccludedPerObjectShadows.Num(); ShadowIndex++)
1186           Объявляет — const FProjectedShadowInfo& ProjectedShadowInfo = *VisibleLightInfo.OccludedPerObjectShadows[ShadowIndex];
1187           Объявляет — FRHIRenderQuery* ShadowOcclusionQuery;
1188           Если (AllocateProjectedShadowOcclusionQuery(View, ProjectedShadowInfo, NumBufferedFrames, SOQ_NearPlaneVsShadowFrustum, ShadowOcclusionQuery))
1190             Вызывает ViewQuery.ShadowQueryInfos.Add(&ProjectedShadowInfo)
1191             Вызывает ViewQuery.ShadowQueries.Add(ShadowOcclusionQuery)
1192             Вызывает checkSlow(ViewQuery.ShadowQueryInfos.Num() == ViewQuery.ShadowQueries.Num())
1193             Записывает в bBatchedQueries значение true
1199     Если (FeatureLevel > ERHIFeatureLevel::ES3_1 && !View.bIsPlanarReflection && !View.bIsSceneCapture && !View.bIsReflectionCapture)
1205       Объявляет — const int32 NumReflectionBufferedFrames = NumBufferedFrames + 1;
1207       Цикл — for (int32 ReflectionIndex = 0; ReflectionIndex < Scene->PlanarReflections.Num(); ReflectionIndex++)
1209         Объявляет — FPlanarReflectionSceneProxy* SceneProxy = Scene->PlanarReflections[ReflectionIndex];
1210         Объявляет — FRHIRenderQuery* ShadowOcclusionQuery;
1211         Если (AllocatePlanarReflectionOcclusionQuery(View, SceneProxy, NumReflectionBufferedFrames, ShadowOcclusionQuery))
1213           Вызывает ViewQuery.ReflectionQueryInfos.Add(SceneProxy)
1214           Вызывает ViewQuery.ReflectionQueries.Add(ShadowOcclusionQuery)
1215           Вызывает checkSlow(ViewQuery.ReflectionQueryInfos.Num() == ViewQuery.ReflectionQueries.Num())
1216           Записывает в bBatchedQueries значение true
1221     Обновляет bBatchedQueries операцией |= с (View.IndividualOcclusionQueries.HasBatches() || View.GroupedOcclusionQueries.HasBatches() || ViewQuery.bFlushQueries)
1226 Если (!bBatchedQueries)
1228   Вызывает QueriesPerView.Empty()
```

<a id="sym-1541449"></a>

## BeginOcclusionTests

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1232 · function

```
void BeginOcclusionTests(FRHICommandList & RHICmdList,FViewInfo & View,const FViewOcclusionQueries & ViewQuery,ERHIFeatureLevel::Type FeatureLevel,uint32 DownsampleFactor,FGraphicsPipelineStateInitializer * InGraphicsPSOInit=nullptr)
```

AST · строки 1232–1412

```
1240 Вызывает check(RHICmdList.IsInsideRenderPass())
1242 Вызывает SCOPE_CYCLE_COUNTER(STAT_BeginOcclusionTestsTime)
1243 Вызывает SCOPED_DRAW_EVENT(RHICmdList, BeginOcclusionTests)
1245 Объявляет — FSceneViewState* ViewState = (FSceneViewState*)View.State;
1246 Вызывает SCOPED_GPU_MASK(RHICmdList, View.GPUMask)
1248 Объявляет — FGraphicsPipelineStateInitializer StackGraphicsPSOInit;
1249 Если (InGraphicsPSOInit == nullptr)
1251   Вызывает RHICmdList.ApplyCachedRenderTargets(StackGraphicsPSOInit)
1252   Записывает в StackGraphicsPSOInit.PrimitiveType значение PT_TriangleList
1253   Записывает в StackGraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
1255   Записывает в StackGraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
1256   Записывает в StackGraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector3()
1258 Объявляет — FGraphicsPipelineStateInitializer& GraphicsPSOInit = (InGraphicsPSOInit != nullptr) ? *InGraphicsPSOInit : StackGraphicsPSOInit;
1262 Записывает в GraphicsPSOInit.RasterizerState значение View.bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI()
1265 Если (View.IsInstancedStereo())
1267   Объявляет — const FIntRect ViewRect = GetDownscaledRect(View.ViewRect, DownsampleFactor);
1268   Объявляет — const FIntRect SecondaryViewRect = GetDownscaledRect(View.GetInstancedView()->ViewRect, DownsampleFactor);
1269   Вызывает RHICmdList.SetStereoViewport( ViewRect.Min.X, SecondaryViewRect.Min.X, ViewRect.Min.Y, SecondaryViewRect.Min.Y, 0.0f, ViewRect.Max.X, SecondaryViewRect.Max.X, ViewRect.Max.Y, SecondaryViewRect.Max.Y, 1.0f)
1280 Иначе
1282   Объявляет — const FIntRect ViewRect = GetDownscaledRect(View.ViewRect, DownsampleFactor);
1283   Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
1287 Объявляет — TShaderMapRef<FOcclusionQueryVS> VertexShader(View.ShaderMap);
1288 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1290 Если (View.Family->EngineShowFlags.OcclusionMeshes)
1292   Объявляет — TShaderMapRef<FOcclusionQueryPS> PixelShader(View.ShaderMap);
1293   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1294   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<CW_RGBA>::GetRHI()
1297 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1299 Если (FeatureLevel > ERHIFeatureLevel::ES3_1)
1301   Вызывает SCOPED_DRAW_EVENT(RHICmdList, ShadowFrustumQueries)
1302   Цикл — for (int i = 0; i < ViewQuery.LocalLightQueries.Num(); i++)
1304     Вызывает ExecutePointLightShadowOcclusionQuery(RHICmdList, View, *ViewQuery.LocalLightQueryInfos[i], VertexShader, ViewQuery.LocalLightQueries[i])
1308 Объявляет — uint32 NumVertices = ViewQuery.CSMQueries.Num() * 6 // Plane + ViewQuery.ShadowQueries.Num() * 8 // Cube + ViewQuery.ReflectionQueries.Num() * 8;
1312 Если (NumVertices > 0)
1314   Объявляет — uint32 BaseVertexOffset = 0;
1316   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector3f>(TEXT("ViewOcclusionTests"), NumVertices) .AddUsage(EBufferUsageFlags::Volatile) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionInitializer();
1322   Объявляет — TRHIBufferInitializer<FVector3f> Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
1325   Перебор — for (FProjectedShadowInfo const* Query : ViewQuery.CSMQueryInfos)
1327     Вызывает PrepareDirectionalLightShadowOcclusionQuery(BaseVertexOffset, Initializer, View, *Query)
1328     Вызывает checkSlow(BaseVertexOffset <= NumVertices)
1331   Перебор — for (FProjectedShadowInfo const* Query : ViewQuery.ShadowQueryInfos)
1333     Вызывает PrepareProjectedShadowOcclusionQuery(BaseVertexOffset, Initializer, View, *Query)
1334     Вызывает checkSlow(BaseVertexOffset <= NumVertices)
1337   Перебор — for (FPlanarReflectionSceneProxy const* Query : ViewQuery.ReflectionQueryInfos)
1339     Вызывает PreparePlanarReflectionOcclusionQuery(BaseVertexOffset, Initializer, View, Query)
1340     Вызывает checkSlow(BaseVertexOffset <= NumVertices)
1344   Объявляет — FBufferRHIRef VertexBufferRHI = Initializer.Finalize();
1347   Вызывает SCOPED_DRAW_EVENT(RHICmdList, ShadowFrustumQueries)
1348   Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, View)
1349   Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
1350   Записывает в BaseVertexOffset значение 0
1352   Перебор — for (FRHIRenderQuery* const& Query : ViewQuery.CSMQueries)
1354     Вызывает ExecuteDirectionalLightShadowOcclusionQuery(RHICmdList, BaseVertexOffset, Query)
1355     Вызывает checkSlow(BaseVertexOffset <= NumVertices)
1358   Перебор — for (FRHIRenderQuery* const& Query : ViewQuery.ShadowQueries)
1360     Вызывает ExecuteProjectedShadowOcclusionQuery(RHICmdList, BaseVertexOffset, Query)
1361     Вызывает checkSlow(BaseVertexOffset <= NumVertices)
1365   Если (FeatureLevel > ERHIFeatureLevel::ES3_1)
1367     Вызывает SCOPED_DRAW_EVENT(RHICmdList, PlanarReflectionQueries)
1368     Перебор — for (FRHIRenderQuery* const& Query : ViewQuery.ReflectionQueries)
1370       Вызывает ExecutePlanarReflectionOcclusionQuery(RHICmdList, BaseVertexOffset, Query)
1371       Вызывает check(BaseVertexOffset <= NumVertices)
1375   Вызывает VertexBufferRHI.SafeRelease()
1378 Если (ViewQuery.bFlushQueries)
1380   Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, View)
1382   Если (GOcclusionQueryDispatchOrder == 0)
1385     Вызывает SCOPED_DRAW_EVENT(RHICmdList, GroupedQueries)
1386     Вызывает View.GroupedOcclusionQueries.Flush(RHICmdList)
1389     Вызывает SCOPED_DRAW_EVENT(RHICmdList, IndividualQueries)
1390     Вызывает View.IndividualOcclusionQueries.Flush(RHICmdList)
1393   Иначе
1396     Вызывает SCOPED_DRAW_EVENT(RHICmdList, IndividualQueries)
1397     Вызывает View.IndividualOcclusionQueries.Flush(RHICmdList)
1400     Вызывает SCOPED_DRAW_EVENT(RHICmdList, GroupedQueries)
1401     Вызывает View.GroupedOcclusionQueries.Flush(RHICmdList)
1405   Если (FeatureLevel == ERHIFeatureLevel::ES3_1 && View.ViewState && View.ViewState->OcclusionFeedback.IsInitialized())
1408     Вызывает SCOPED_DRAW_EVENT(RHICmdList, IndividualQueries)
1409     Вызывает View.ViewState->OcclusionFeedback.SubmitOcclusionDraws(RHICmdList, View)
```

<a id="sym-1541450"></a>

## BeginOcclusionTests

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1414 · function

```
void BeginOcclusionTests(FRHICommandList & RHICmdList,TArrayView<FViewInfo> Views,ERHIFeatureLevel::Type FeatureLevel,const FViewOcclusionQueriesPerView & QueriesPerView,uint32 DownsampleFactor)
```

AST · строки 1414–1449

```
1421 Вызывает check(RHICmdList.IsInsideRenderPass())
1422 Вызывает check(QueriesPerView.Num() == Views.Num())
1424 Вызывает SCOPE_CYCLE_COUNTER(STAT_BeginOcclusionTestsTime)
1425 Вызывает SCOPED_DRAW_EVENT(RHICmdList, BeginOcclusionTests)
1427 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1428 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
1429 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
1430 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
1432 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
1433 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector3()
1435 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1438   Объявляет — FViewInfo& View = Views[ViewIndex];
1439   Если (View.bIsSinglePassStereo && IStereoRendering::IsASecondaryPass(View.StereoPass))
1441     Переходит к следующей итерации — continue;
1444   Вызывает SCOPED_DRAW_EVENTF(RHICmdList, ViewOcclusionTests, TEXT("ViewOcclusionTests %d"), ViewIndex)
1445   Объявляет — const FViewOcclusionQueries& ViewQuery = QueriesPerView[ViewIndex];
1447   Вызывает BeginOcclusionTests(RHICmdList, View, ViewQuery, FeatureLevel, DownsampleFactor, &GraphicsPSOInit)
```

<a id="sym-1541451"></a>

## FDeferredShadingSceneRenderer::RenderOcclusion

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1451 · function

```
void FDeferredShadingSceneRenderer::RenderOcclusion(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures,bool bIsOcclusionTesting,const FBuildHZBAsyncComputeParams * BuildHZBAsyncComputeParams,Froxel::FRenderer & FroxelRenderer)
```

AST с фрагментами · строки 1451–1554

```
1458 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDeferredShadingSceneRenderer::RenderOcclusion)
1460 Если (bIsOcclusionTesting)
1462   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, HZB, "HZB")
1464   Объявляет — uint32 DownsampleFactor = 1;
1465   Объявляет — FRDGTextureRef SceneDepthTexture = SceneTextures.Depth.Target;
1466   Объявляет — FRDGTextureRef OcclusionDepthTexture = SceneDepthTexture;
1470   Если (UseDownsampledOcclusionQueries())
1472     Записывает в DownsampleFactor значение SceneTextures.Config.SmallDepthDownsampleFactor
1473     Записывает в OcclusionDepthTexture значение SceneTextures.SmallDepth
1475     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
1477       Объявляет — const FViewInfo& View = Views[ViewIndex];
1478       Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
1480       Объявляет — const FScreenPassTexture SceneDepth(SceneDepthTexture, View.ViewRect);
1481       Объявляет — const FScreenPassRenderTarget SmallDepth(SceneTextures.SmallDepth, GetDownscaledRect(View.ViewRect, DownsampleFactor), GetLoadActionIfProduced(OcclusionDepthTexture, ERenderTargetLoadAction::ENoAction));
1482       Вызывает AddDownsampleDepthPass(GraphBuilder, View, SceneDepth, SmallDepth, EDownsampleDepthFilter::Max)
1486   Объявляет — auto& QueriesPerView = *GraphBuilder.AllocObject<FViewOcclusionQueriesPerView>();
1487   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
1489   Вызывает GraphBuilder.AddSetupTask([this, PassParameters, &QueriesPerView] { // Issue occlusion queries. This is done after the downsampled depth buffer is created so that it can be used for issuing queries. AllocateOcclusionTests(Scene, QueriesPerView, Views, VisibleLightInfos); int32 NumQueriesForBatch = 0; { for (int32 ViewIndex = 0; ViewIndex < QueriesPerView.Num(); ViewIndex++) { const FViewOcclusionQueries& ViewQuery = QueriesPerView[ViewIndex]; NumQueriesForBatch += ViewQuery.LocalLightQueries.Num(); NumQueriesForBatch += ViewQuery.CSMQueries.Num(); NumQueriesForBatch += ViewQuery.ShadowQueries.Num(); NumQueriesForBatch += ViewQuery.ReflectionQueries.Num(); FViewInfo& View = Views[ViewIndex]; FSceneViewState* ViewState = (FSceneViewState*)View.State; #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) if (!ViewState->bIsFrozen) #endif { NumQueriesForBatch += View.IndividualOcclusionQueries.GetNumBatchOcclusionQueries(); NumQueriesForBatch += View.GroupedOcclusionQueries.GetNumBatchOcclusionQueries(); } } } PassParameters->RenderTargets.NumOcclusionQueries = NumQueriesForBatch; })
1520   Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(OcclusionDepthTexture, ERenderTargetLoadAction::ELoad, ERenderTargetLoadAction::ELoad, FExclusiveDepthStencil::DepthRead_StencilWrite)
1522   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, BeginOcclusionTests, "BeginOcclusionTests")
1524   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BeginOcclusionTests"), PassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [this, &QueriesPerView, DownsampleFactor](FRDGAsyncTask, FRHICommandList& RHICmdList) { if (!QueriesPerView.IsEmpty()) { BeginOcclusionTests(RHICmdList, Views, FeatureLevel, QueriesPerView, DownsampleFactor); QueriesPerView.Empty(); } })
1537 Иначе
1540   Вызывает TrimAllOcclusionHistory(Views)
1543 Объявляет — const bool bUseHzbOcclusion = RenderHzb(GraphBuilder, SceneTextures.Depth.Resolve, BuildHZBAsyncComputeParams, FroxelRenderer);
1545 Если (bIsOcclusionTesting)
1547   Вызывает FenceOcclusionTests(GraphBuilder)
1550 Если (bUseHzbOcclusion || bIsOcclusionTesting)
1552   Вызывает GraphBuilder.AddDispatchHint()
```

<a id="sym-1541452"></a>

## FDeferredShadingSceneRenderer::RenderOcclusion::__anoncb7cdb960302

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1490 · function

```
FDeferredShadingSceneRenderer::RenderOcclusion::__anoncb7cdb960302
```

Лямбда AST с фрагментами · строки 1490–1518

```
1489 Захват лямбды — [this, PassParameters, &QueriesPerView]
1492 Вызывает AllocateOcclusionTests(Scene, QueriesPerView, Views, VisibleLightInfos)
1494 Объявляет — int32 NumQueriesForBatch = 0;
1497 Цикл — for (int32 ViewIndex = 0; ViewIndex < QueriesPerView.Num(); ViewIndex++)
1499   Объявляет — const FViewOcclusionQueries& ViewQuery = QueriesPerView[ViewIndex];
1500   Обновляет NumQueriesForBatch операцией += с ViewQuery.LocalLightQueries.Num()
1501   Обновляет NumQueriesForBatch операцией += с ViewQuery.CSMQueries.Num()
1502   Обновляет NumQueriesForBatch операцией += с ViewQuery.ShadowQueries.Num()
1503   Обновляет NumQueriesForBatch операцией += с ViewQuery.ReflectionQueries.Num()
1505   Объявляет — FViewInfo& View = Views[ViewIndex];
1506   Объявляет — FSceneViewState* ViewState = (FSceneViewState*)View.State;
1507   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1508     Если (!ViewState->bIsFrozen)
1508       Операция — 
1511   Обновляет NumQueriesForBatch операцией += с View.IndividualOcclusionQueries.GetNumBatchOcclusionQueries()
1512   Обновляет NumQueriesForBatch операцией += с View.GroupedOcclusionQueries.GetNumBatchOcclusionQueries()
1517 Записывает в PassParameters->RenderTargets.NumOcclusionQueries значение NumQueriesForBatch
```

<a id="sym-1541453"></a>

## FDeferredShadingSceneRenderer::RenderOcclusion::__anoncb7cdb960402

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1529 · function

```
FDeferredShadingSceneRenderer::RenderOcclusion::__anoncb7cdb960402(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1529–1535

```
1528 Захват лямбды — [this, &QueriesPerView, DownsampleFactor]
1530 Если (!QueriesPerView.IsEmpty())
1532   Вызывает BeginOcclusionTests(RHICmdList, Views, FeatureLevel, QueriesPerView, DownsampleFactor)
1533   Вызывает QueriesPerView.Empty()
```

<a id="sym-1541454"></a>

## FMobileSceneRenderer::RenderOcclusion

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1556 · function

```
void FMobileSceneRenderer::RenderOcclusion(FRHICommandList & RHICmdList,FViewInfo & View,const FViewOcclusionQueries & ViewOcclusionQueries)
```

AST · строки 1556–1560

```
1558 Вызывает SCOPED_NAMED_EVENT(FMobileSceneRenderer_BeginOcclusionTests, FColor::Emerald)
1559 Вызывает BeginOcclusionTests(RHICmdList, View, ViewOcclusionQueries, View.GetFeatureLevel(), 1.0f)
```

<a id="sym-1541455"></a>

## GetViewStateUniqueID

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1565 · function

```
uint32 GetViewStateUniqueID(const FSceneRenderer * SceneRenderer)
```

AST · строки 1565–1568

```
1567 Возвращает SceneRenderer->Views.Num() && SceneRenderer->Views[0].ViewState ? SceneRenderer->Views[0].ViewState->UniqueID : 0
```

<a id="sym-1541456"></a>

## FSceneRenderer::FenceOcclusionTests

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1570 · function

```
void FSceneRenderer::FenceOcclusionTests(FRDGBuilder & GraphBuilder)
```

AST · строки 1570–1595

```
1572 Если (DoOcclusionQueries() && IsRunningRHIInSeparateThread())
1574   Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("FenceOcclusionTests"), [this](FRDGAsyncTask, FRHICommandList& RHICmdList) { SCOPE_CYCLE_COUNTER(STAT_OcclusionSubmittedFence_Dispatch); // We implement a queue of buffered fences, so we can avoid waiting on queries for another view family that's rendering
			// in the same frame.  Here we push a new fence into the queue of buffered fences. We assume that the queue isn't full, // since WaitOcclusionTests (called earlier in the frame) will always pop at least one fence if the queue is full. check(OcclusionSubmittedFence[FOcclusionQueryHelpers::MaxBufferedOcclusionFrames - 1].Fence == nullptr); for (int32 Dest = FOcclusionQueryHelpers::MaxBufferedOcclusionFrames - 1; Dest >= 1; Dest--) { CA_SUPPRESS(6385); OcclusionSubmittedFence[Dest] = OcclusionSubmittedFence[Dest - 1]; } OcclusionSubmittedFence[0].Fence = RHICmdList.RHIThreadFence(); OcclusionSubmittedFence[0].ViewStateUniqueID = GetViewStateUniqueID(this); })
1593   Вызывает GraphBuilder.AddDispatchHint()
```

<a id="sym-1541457"></a>

## FSceneRenderer::FenceOcclusionTests::__anoncb7cdb960502

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1575 · function

```
FSceneRenderer::FenceOcclusionTests::__anoncb7cdb960502(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 1575–1591

```
1574 Захват лямбды — [this]
1576 Вызывает SCOPE_CYCLE_COUNTER(STAT_OcclusionSubmittedFence_Dispatch)
1581 Вызывает check(OcclusionSubmittedFence[FOcclusionQueryHelpers::MaxBufferedOcclusionFrames - 1].Fence == nullptr)
1583 Цикл — for (int32 Dest = FOcclusionQueryHelpers::MaxBufferedOcclusionFrames - 1; Dest >= 1; Dest--)
1585   Вызывает CA_SUPPRESS(6385)
1586   Записывает в OcclusionSubmittedFence[Dest] значение OcclusionSubmittedFence[Dest - 1]
1589 Записывает в OcclusionSubmittedFence[0].Fence значение RHICmdList.RHIThreadFence()
1590 Записывает в OcclusionSubmittedFence[0].ViewStateUniqueID значение GetViewStateUniqueID(this)
```

<a id="sym-1541458"></a>

## FSceneRenderer::WaitOcclusionTests

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1597 · function

```
void FSceneRenderer::WaitOcclusionTests(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1597–1650

```
1599 Если (IsRunningRHIInSeparateThread())
1601   Вызывает SCOPE_CYCLE_COUNTER(STAT_OcclusionSubmittedFence_Wait)
1604   Вызывает FRDGBuilder::WaitForAsyncExecuteTask()
1607   Объявляет — const uint32 ViewStateUniqueID = GetViewStateUniqueID(this);
1609   Объявляет — int32 ViewStateFenceCount = 0;
1610   Цикл — for (int32 FenceIndex = 0; FenceIndex < FOcclusionQueryHelpers::MaxBufferedOcclusionFrames && OcclusionSubmittedFence[FenceIndex].Fence; FenceIndex++)
1612     Если (OcclusionSubmittedFence[FenceIndex].Fence && (OcclusionSubmittedFence[FenceIndex].ViewStateUniqueID == ViewStateUniqueID))
1614       Операция — ViewStateFenceCount++
1619   Объявляет — const int32 FencesAllowedInQueue = FOcclusionQueryHelpers::GetNumBufferedFrames(FeatureLevel) - 1;
1620   Вызывает check(FencesAllowedInQueue >= 0)
1625   Объявляет — int32 FenceToWaitOn = FOcclusionQueryHelpers::MaxBufferedOcclusionFrames - 1;
1626   Тело цикла — do
1629     Вызывает check(FenceToWaitOn >= 0)
1632     Если (OcclusionSubmittedFence[FenceToWaitOn].Fence)
1635       Если (OcclusionSubmittedFence[FenceToWaitOn].ViewStateUniqueID == ViewStateUniqueID)
1637         Операция — ViewStateFenceCount--
1641       Вызывает FRHICommandListExecutor::WaitOnRHIThreadFence(OcclusionSubmittedFence[FenceToWaitOn].Fence)
1642       Записывает в OcclusionSubmittedFence[FenceToWaitOn].Fence значение nullptr
1643       Записывает в OcclusionSubmittedFence[FenceToWaitOn].ViewStateUniqueID значение 0
1646     Операция — FenceToWaitOn--
1626   Условие продолжения — (ViewStateFenceCount > FencesAllowedInQueue)
```

<a id="sym-1541459"></a>

## FOcclusionFeedback::FOcclusionFeedback

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1652 · function

```
FOcclusionFeedback::FOcclusionFeedback()
```

AST · строки 1652–1658

```
1653 Инициализирует — : FRenderResource() , CurrentBufferIndex(0) , ResultsOcclusionFrameCounter(0)
1657 Записывает в OcclusionVertexDeclarationRHI значение nullptr
```

<a id="sym-1541460"></a>

## FOcclusionFeedback::~FOcclusionFeedback

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1660 · function

```
FOcclusionFeedback::~FOcclusionFeedback()
```

AST · строки 1660–1662

```
1661 Пустое тело функции.
```

<a id="sym-1541461"></a>

## FOcclusionFeedback::InitRHI

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1664 · function

```
void FOcclusionFeedback::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 1664–1678

```
1666 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(OcclusionBuffers); ++i)
1668   Записывает в OcclusionBuffers[i].ReadbackBuffer значение new FRHIGPUBufferReadback(TEXT("FeedbackOcclusionBuffer.Readback"))
1672 Объявляет — FVertexDeclarationElementList Elements;
1673 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float4, 0, sizeof(FVector4f)*1, false))
1674 Вызывает Elements.Add(FVertexElement(1, 0, VET_Float4, 1, sizeof(FVector4f)*2, true))
1675 Вызывает Elements.Add(FVertexElement(1, sizeof(FVector4f), VET_Float4, 2, sizeof(FVector4f)*2, true))
1676 Записывает в OcclusionVertexDeclarationRHI значение PipelineStateCache::GetOrCreateVertexDeclaration(Elements)
```

<a id="sym-1541462"></a>

## FOcclusionFeedback::ReleaseRHI

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1679 · function

```
void FOcclusionFeedback::ReleaseRHI()
```

AST · строки 1679–1693

```
1681 Вызывает BatchOcclusionQueries.Empty()
1683 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(OcclusionBuffers); ++i)
1685   Операция — delete OcclusionBuffers[i].ReadbackBuffer
1686   Записывает в OcclusionBuffers[i].ReadbackBuffer значение nullptr
1687   Вызывает OcclusionBuffers[i].BatchedPrimitives.Empty()
1689 Записывает в CurrentBufferIndex значение 0
1690 Вызывает OcclusionVertexDeclarationRHI.SafeRelease()
1691 Записывает в GPUFeedbackBuffer значение nullptr
1692 Вызывает LatestOcclusionResults.Empty()
```

<a id="sym-1541463"></a>

## FOcclusionFeedback::BeginOcclusionScope

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1695 · function

```
void FOcclusionFeedback::BeginOcclusionScope(FRDGBuilder & GraphBuilder)
```

AST · строки 1695–1706

```
1697 Вызывает check(GPUFeedbackBuffer == nullptr)
1699 Объявляет — FOcclusionBuffer& OcclusionBuffer = OcclusionBuffers[CurrentBufferIndex];
1700 Объявляет — uint32 NumPrimitives = FMath::Max(1, OcclusionBuffer.BatchedPrimitives.Num());
1702 Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateStructuredDesc(sizeof(uint32), NumPrimitives);
1703 Обновляет Desc.Usage операцией |= с EBufferUsageFlags::SourceCopy
1704 Записывает в GPUFeedbackBuffer значение GraphBuilder.CreateBuffer(Desc, TEXT("FeedbackOcclusionBuffer"))
1705 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(GPUFeedbackBuffer), 0u)
```

<a id="sym-1541464"></a>

## FOcclusionFeedback::EndOcclusionScope

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1708 · function

```
void FOcclusionFeedback::EndOcclusionScope(FRDGBuilder & GraphBuilder)
```

AST · строки 1708–1717

```
1710 Объявляет — FOcclusionBuffer& OcclusionBuffer = OcclusionBuffers[CurrentBufferIndex];
1712 Объявляет — FRHIGPUBufferReadback* ReadbackBuffer = OcclusionBuffer.ReadbackBuffer;
1713 Вызывает check(ReadbackBuffer)
1714 Объявляет — uint32 ReadbackBytes = OcclusionBuffer.BatchedPrimitives.Num() * sizeof(uint32);
1715 Вызывает AddEnqueueCopyPass(GraphBuilder, ReadbackBuffer, GPUFeedbackBuffer, ReadbackBytes)
1716 Записывает в GPUFeedbackBuffer значение nullptr
```

<a id="sym-1541465"></a>

## FOcclusionFeedback::AdvanceFrame

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1719 · function

```
void FOcclusionFeedback::AdvanceFrame(uint32 InOcclusionFrameCounter)
```

AST · строки 1719–1727

```
1721 Объявляет — constexpr uint32 NumBuffers = UE_ARRAY_COUNT(OcclusionBuffers);
1722 Записывает в CurrentBufferIndex значение (CurrentBufferIndex + 1u) % NumBuffers
1724 Объявляет — FOcclusionBuffer& OcclusionBuffer = OcclusionBuffers[CurrentBufferIndex];
1725 Вызывает OcclusionBuffer.BatchedPrimitives.Empty()
1726 Записывает в OcclusionBuffer.OcclusionFrameCounter значение InOcclusionFrameCounter
```

<a id="sym-1541466"></a>

## FOcclusionFeedback::ReadbackResults

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1729 · function

```
void FOcclusionFeedback::ReadbackResults(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1729–1801

```
1731 Объявляет — constexpr uint32 NumBuffers = UE_ARRAY_COUNT(OcclusionBuffers);
1732 Объявляет — TArray<uint32, TInlineAllocator<NumBuffers>> ReadyBuffers;
1735 Цикл — for (uint32 Index = 1u; Index <= NumBuffers; ++Index)
1737   Объявляет — uint32 ReadbackBufferIndex = (CurrentBufferIndex + Index) % NumBuffers;
1738   Объявляет — FOcclusionBuffer& OcclusionBuffer = OcclusionBuffers[ReadbackBufferIndex];
1740   Если (OcclusionBuffer.BatchedPrimitives.Num() == 0)
1743     Выходит из ближайшего цикла или switch — break;
1746   Если (OcclusionBuffer.OcclusionFrameCounter <= ResultsOcclusionFrameCounter)
1749     Переходит к следующей итерации — continue;
1752   Если (!OcclusionBuffer.ReadbackBuffer->IsReady())
1754     Выходит из ближайшего цикла или switch — break;
1757   Вызывает ReadyBuffers.Add(ReadbackBufferIndex)
1760 Объявляет — bool bReady = (ReadyBuffers.Num() != 0);
1761 Если (!bReady)
1763   Объявляет — uint32 TailBufferIndex = (CurrentBufferIndex + 1u) % NumBuffers;
1764   Объявляет — FOcclusionBuffer& TailOcclusionBuffer = OcclusionBuffers[TailBufferIndex];
1767   Если (TailOcclusionBuffer.BatchedPrimitives.Num() > 0 && ResultsOcclusionFrameCounter < TailOcclusionBuffer.OcclusionFrameCounter)
1771     Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUQuery);
1772     Вызывает TailOcclusionBuffer.ReadbackBuffer->Wait(RHICmdList, FRHIGPUMask::All())
1773     Записывает в bReady значение true
1775     Вызывает ReadyBuffers.Add(TailBufferIndex)
1779 Если (bReady)
1781   Объявляет — uint32 ReadbackBufferIndex = ReadyBuffers.Last();
1782   Объявляет — FOcclusionBuffer& OcclusionBuffer = OcclusionBuffers[ReadbackBufferIndex];
1784   Записывает в ResultsOcclusionFrameCounter значение OcclusionBuffer.OcclusionFrameCounter
1785   Вызывает LatestOcclusionResults.Reset()
1787   Объявляет — uint32 NumPrimitives = OcclusionBuffer.BatchedPrimitives.Num();
1788   Объявляет — uint32 NumBytes = NumPrimitives * sizeof(uint32);
1789   Объявляет — uint32* Results = (uint32*)OcclusionBuffer.ReadbackBuffer->Lock(NumBytes);
1791   Цикл — for (uint32 i = 0; i < NumPrimitives; ++i)
1793     Если (Results[i] == 0u)
1795       Вызывает LatestOcclusionResults.Add(OcclusionBuffer.BatchedPrimitives[i])
1799   Вызывает OcclusionBuffer.ReadbackBuffer->Unlock()
```

<a id="sym-1541467"></a>

## FOcclusionFeedback::AddPrimitive

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1803 · function

```
void FOcclusionFeedback::AddPrimitive(const FPrimitiveOcclusionHistoryKey & PrimitiveKey,const FVector & BoundsOrigin,const FVector & BoundsBoxExtent,FGlobalDynamicVertexBuffer & DynamicVertexBuffer)
```

AST с фрагментами · строки 1803–1833

```
1805 Объявляет — constexpr uint32 MaxBatchedPrimitives = 512;
1806 Объявляет — constexpr uint32 PrimitiveStride = sizeof(FVector4f) * 2u;
1808 Если (BatchOcclusionQueries.Num() == 0 || BatchOcclusionQueries.Last().NumBatchedPrimitives >= MaxBatchedPrimitives)
1811   Объявляет — FOcclusionBatch OcclusionBatch;
1812   Записывает в OcclusionBatch.NumBatchedPrimitives значение 0u
1813   Записывает в OcclusionBatch.VertexAllocation значение DynamicVertexBuffer.Allocate(MaxBatchedPrimitives * PrimitiveStride)
1814   Вызывает check(OcclusionBatch.VertexAllocation.IsValid())
1815   Вызывает BatchOcclusionQueries.Add(OcclusionBatch)
1818 Объявляет — FOcclusionBatch& OcclusionBatch = BatchOcclusionQueries.Last();
1821 Объявляет — FVector3f BoundsOrigin3f = FVector3f(BoundsOrigin);
1822 Объявляет — FVector3f BoundsBoxExtent3f = FVector3f(BoundsBoxExtent);
1824 Операция — FVector4f* RESTRICT PrimitiveData = (FVector4f*)OcclusionBatch.VertexAllocation.Buffer
1825 Записывает в PrimitiveData[0] значение FVector4f(BoundsOrigin3f, 0.f)
1826 Записывает в PrimitiveData[1] значение FVector4f(BoundsBoxExtent3f, 0.f)
1828 Обновляет OcclusionBatch.VertexAllocation.Buffer операцией += с PrimitiveStride
1829 Операция — OcclusionBatch.NumBatchedPrimitives++
1831 Объявляет — FOcclusionBuffer& OcclusionBuffer = OcclusionBuffers[CurrentBufferIndex];
1832 Вызывает OcclusionBuffer.BatchedPrimitives.Add(PrimitiveKey)
```

<a id="sym-1541468"></a>

## FOcclusionFeedbackVS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1837 · prototype

```
FOcclusionFeedbackVS::DECLARE_GLOBAL_SHADER(FOcclusionFeedbackVS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1541469"></a>

## FOcclusionFeedbackVS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1838 · prototype

```
FOcclusionFeedbackVS::SHADER_USE_PARAMETER_STRUCT(FOcclusionFeedbackVS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1541470"></a>

## FOcclusionFeedbackVS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1841 · function

```
bool FOcclusionFeedbackVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsMobilePlatform с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1841–1844

```
1843 Возвращает IsMobilePlatform(Parameters.Platform)
```

<a id="sym-1541471"></a>

## FOcclusionFeedbackPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1855 · prototype

```
FOcclusionFeedbackPS::DECLARE_GLOBAL_SHADER(FOcclusionFeedbackPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1541472"></a>

## FOcclusionFeedbackPS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1856 · prototype

```
FOcclusionFeedbackPS::SHADER_USE_PARAMETER_STRUCT(FOcclusionFeedbackPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1541473"></a>

## FOcclusionFeedbackPS::ShouldCompilePermutation

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1859 · function

```
bool FOcclusionFeedbackPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат IsMobilePlatform с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1859–1862

```
1861 Возвращает IsMobilePlatform(Parameters.Platform)
```

<a id="sym-1541474"></a>

## FOcclusionFeedback::SubmitOcclusionDraws

Source/Runtime/Renderer/Private/SceneOcclusion.cpp, строка 1885 · function

```
void FOcclusionFeedback::SubmitOcclusionDraws(FRHICommandList & RHICmdList,FViewInfo & View)
```

AST · строки 1885–1975

```
1887 Если (BatchOcclusionQueries.Num() == 0)
1889   Завершает вызов без значения
1892 Объявляет — FRHIBuffer* CubeIndexBuffer = GetUnitCubeIndexBuffer();
1893 Объявляет — FRHIBuffer* CubeVertexBuffer = GetUnitCubeVertexBuffer();
1895 Объявляет — const FIntRect ViewRect = View.ViewRect;
1896 Вызывает RHICmdList.SetViewport(ViewRect.Min.X, ViewRect.Min.Y, 0.0f, ViewRect.Max.X, ViewRect.Max.Y, 1.0f)
1898 Объявляет — TShaderMapRef<FOcclusionFeedbackVS> VertexShader(View.ShaderMap);
1900 Объявляет — FOcclusionFeedbackPS::FPermutationDomain PsPermutationVector;
1901 Вызывает PsPermutationVector.Set<FOcclusionFeedbackPS::FPixelDiscard>(GOcclusionFeeback_Blending == 2)
1902 Объявляет — TShaderMapRef<FOcclusionFeedbackPS> PixelShader(View.ShaderMap, PsPermutationVector);
1904 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
1905 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
1906 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
1908 Если (GOcclusionFeeback_Blending == 1)
1910   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState< CW_ALPHA, BO_Add, BF_One, BF_One, BO_Add, BF_Zero, BF_One, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_NONE, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero>::GetRHI()
1920 Иначе
1922   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
1926 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
1927 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение OcclusionVertexDeclarationRHI
1928 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
1929 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
1931 Записывает в GraphicsPSOInit.RasterizerState значение View.bReverseCulling ? TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI() : TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI()
1932 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
1934 Вызывает RHICmdList.SetStreamSource(0, CubeVertexBuffer, 0)
1936 Объявляет — uint32 PrimitiveStartIndex = 0u;
1938 Цикл — for (int32 BatchIndex = 0, NumBatches = BatchOcclusionQueries.Num(); BatchIndex < NumBatches; BatchIndex++)
1940   Объявляет — FOcclusionBatch& Batch = BatchOcclusionQueries[BatchIndex];
1942   Объявляет — FOcclusionFeedbackVS::FParameters VSParams;
1943   Записывает в VSParams.View значение View.GetShaderParameters()
1944   Записывает в VSParams.StartIndex значение PrimitiveStartIndex
1946   Объявляет — FRHIBuffer* PrimitiveBufferRHI = Batch.VertexAllocation.VertexBuffer->VertexBufferRHI;
1947   Объявляет — uint32 VertexBufferOffset = Batch.VertexAllocation.VertexOffset;
1948   Вызывает RHICmdList.SetStreamSource(1, PrimitiveBufferRHI, VertexBufferOffset)
1952   Объявляет — const uint32 InstanceCount = View.bIsInstancedStereoEnabled ? 2 : 1;
1953   Цикл — for (uint32 InstancedViewIndex = 0; InstancedViewIndex < InstanceCount; ++InstancedViewIndex)
1955     Записывает в VSParams.InstancedViewIndex значение InstancedViewIndex
1956     Вызывает SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), VSParams)
1958     Вызывает RHICmdList.DrawIndexedPrimitive( CubeIndexBuffer, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 8, /*StartIndex=*/ 0, /*NumPrimitives=*/ 12, /*NumInstances=*/ Batch.NumBatchedPrimitives )
1969   Обновляет PrimitiveStartIndex операцией += с Batch.NumBatchedPrimitives
1971 Вызывает INC_DWORD_STAT_BY(STAT_OcclusionQueries,BatchOcclusionQueries.Num())
1974 Вызывает BatchOcclusionQueries.Empty(BatchOcclusionQueries.Num())
```

<a id="sym-1541475"></a>

## AllocateOcclusionTests

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 42 · prototype

```
void AllocateOcclusionTests(const FScene * Scene,FViewOcclusionQueriesPerView & QueriesPerView,TArrayView<class FViewInfo> Views,const FVisibleLightInfoArray & VisibleLightInfos)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541448)

<a id="sym-1541476"></a>

## FOcclusionQueryVS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 49 · prototype

```
FOcclusionQueryVS::DECLARE_SHADER_TYPE(FOcclusionQueryVS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1541477"></a>

## FOcclusionQueryVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 51 · function

```
void FOcclusionQueryVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 51–59

```
53 Объявляет — static auto* MobileUseHWsRGBEncodingCVAR = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.UseHWsRGBEncoding"));
54 Объявляет — const bool bMobileUseHWsRGBEncoding = (MobileUseHWsRGBEncodingCVAR && MobileUseHWsRGBEncodingCVAR->GetValueOnAnyThread() == 1);
56 Вызывает FGlobalShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
57 Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_GAMMA_SPACE"), IsMobileHDR() == false && !bMobileUseHWsRGBEncoding)
58 Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_MOBILE_HDR"), IsMobileHDR() == true)
```

<a id="sym-1541478"></a>

## FOcclusionQueryVS::FOcclusionQueryVS

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 61 · function

```
FOcclusionQueryVS::FOcclusionQueryVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 61–65

```
61 Инициализирует — : FGlobalShader(Initializer)
64 Вызывает StencilingGeometryParameters.Bind(Initializer.ParameterMap, TEXT("StencilingGeometryPosAndScale"))
```

<a id="sym-1541479"></a>

## FOcclusionQueryVS::FOcclusionQueryVS

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 67 · function

```
FOcclusionQueryVS::FOcclusionQueryVS()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1541480"></a>

## FOcclusionQueryVS::SetParameters

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 69 · function

```
void FOcclusionQueryVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FViewInfo & View,const FSphere & BoundingSphere)
```

AST · строки 69–86

```
71 Объявляет — FVector4f StencilingSpherePosAndScale[2];
72 Вызывает StencilingGeometry::GStencilSphereVertexBuffer.CalcTransform(StencilingSpherePosAndScale[0], BoundingSphere, View.ViewMatrices.GetPreViewTranslation())
73 Если (View.bShouldBindInstancedViewUB)
75   Если (const FViewInfo* InstancedView = View.GetInstancedView())
77     Вызывает StencilingGeometry::GStencilSphereVertexBuffer.CalcTransform(StencilingSpherePosAndScale[1], BoundingSphere, InstancedView->ViewMatrices.GetPreViewTranslation())
79   Иначе
81     Записывает в StencilingSpherePosAndScale[1] значение StencilingSpherePosAndScale[0]
85 Вызывает SetParametersInternal(BatchedParameters, View, StencilingSpherePosAndScale)
```

<a id="sym-1541481"></a>

## FOcclusionQueryVS::SetParameters

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 88 · function

```
void FOcclusionQueryVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FViewInfo & View)
```

AST · строки 88–103

```
91 Объявляет — FVector4f InstancedOffsetScale[2] = { FVector4f(0, 0, 0, 1), FVector4f(0, 0, 0, 1) };
92 Если (View.bShouldBindInstancedViewUB)
97   Если (const FViewInfo* InstancedView = View.GetInstancedView())
99     Записывает в InstancedOffsetScale[1] значение FVector4f(FVector3f(InstancedView->ViewMatrices.GetPreViewTranslation() - View.ViewMatrices.GetPreViewTranslation()), 1.0f)
102 Вызывает SetParametersInternal(BatchedParameters, View, InstancedOffsetScale)
```

<a id="sym-1541482"></a>

## FOcclusionQueryVS::SetParametersInternal

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 106 · function

```
void FOcclusionQueryVS::SetParametersInternal(FRHIBatchedShaderParameters & BatchedParameters,const FViewInfo & View,const FVector4f StencilingSpherePosAndScale[2])
```

AST · строки 106–123

```
109 Если (!IsMobilePlatform(View.GetShaderPlatform()))
111   Вызывает FGlobalShader::SetParameters<FViewUniformShaderParameters>(BatchedParameters, View.ViewUniformBuffer)
114 Если (!View.bShouldBindInstancedViewUB)
116   Вызывает SetShaderValue(BatchedParameters, StencilingGeometryParameters, StencilingSpherePosAndScale[0])
118 Иначе
120   Вызывает FGlobalShader::SetParameters<FInstancedViewUniformShaderParameters>(BatchedParameters, View.GetInstancedViewUniformBuffer())
121   Вызывает SetShaderValueArray(BatchedParameters, StencilingGeometryParameters, StencilingSpherePosAndScale, 2)
```

<a id="sym-1541483"></a>

## FOcclusionQueryPS::DECLARE_SHADER_TYPE

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 134 · prototype

```
FOcclusionQueryPS::DECLARE_SHADER_TYPE(FOcclusionQueryPS,Global)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-1541484"></a>

## FOcclusionQueryPS::FOcclusionQueryPS

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 136 · function

```
FOcclusionQueryPS::FOcclusionQueryPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 136–137

```
136 Инициализирует — : FGlobalShader(Initializer)
137 Пустое тело функции.
```

<a id="sym-1541485"></a>

## FOcclusionQueryPS::FOcclusionQueryPS

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 138 · function

```
FOcclusionQueryPS::FOcclusionQueryPS()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1541486"></a>

## UseDownsampledOcclusionQueries

Source/Runtime/Renderer/Private/SceneOcclusion.h, строка 142 · prototype

```
bool UseDownsampledOcclusionQueries()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541406)

Комментарий исходника

```
Returns whether occlusion queries should be downsampled.
```

<a id="sym-1541487"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/ScenePrimitiveUpdates.h, строка 37 · prototype

```
ENUM_CLASS_FLAGS(EPrimitiveUpdateDirtyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1541488"></a>

## TSingleValuePrimitiveUpdatePayload::TSingleValuePrimitiveUpdatePayload

Source/Runtime/Renderer/Private/ScenePrimitiveUpdates.h, строка 90 · function

```
TSingleValuePrimitiveUpdatePayload::TSingleValuePrimitiveUpdatePayload(const InPayloadDataType & InValue)
```

AST · строки 90–90

```
90 Инициализирует — : Value(InValue)
90 Пустое тело функции.
```

<a id="sym-1541489"></a>

## FReflectionEnvironmentCubemapArray::FReflectionEnvironmentCubemapArray

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 245 · function

```
FReflectionEnvironmentCubemapArray::FReflectionEnvironmentCubemapArray(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 245–250

```
246 Инициализирует — : FRenderResource(InFeatureLevel) , MaxCubemaps(0) , NumReservedCubemaps(0) , CubemapSize(0)
250 Пустое тело функции.
```

<a id="sym-1541490"></a>

## FReflectionEnvironmentCubemapArray::InitRHI

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 252 · prototype

```
void FReflectionEnvironmentCubemapArray::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540022)

<a id="sym-1541491"></a>

## FReflectionEnvironmentCubemapArray::ReleaseRHI

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 253 · prototype

```
void FReflectionEnvironmentCubemapArray::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540024)

<a id="sym-1541492"></a>

## FReflectionEnvironmentCubemapArray::UpdateMaxCubemaps

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 261 · prototype

```
void FReflectionEnvironmentCubemapArray::UpdateMaxCubemaps(uint32 InMaxCubemaps,uint32 InNumReserved,int32 CubemapSize)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540049)

Комментарий исходника

```
Updates the maximum number of cubemaps that this array is allocated for.
This reallocates the resource but does not copy over the old contents.
InMaxCubemaps is the total slice count (regular + reserved); InNumReserved is the count of slots reserved
at the tail for runtime-reflection-capture refresh blends (see r.ReflectionCapture.Runtime.RefreshBlendSlots).
```

<a id="sym-1541493"></a>

## FReflectionEnvironmentCubemapArray::ResizeCubemapArrayGPU

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 269 · prototype

```
void FReflectionEnvironmentCubemapArray::ResizeCubemapArrayGPU(uint32 InMaxCubemaps,uint32 InNumReserved,int32 CubemapSize,const TArray<int32> & IndexRemapping,const TArray<int32> & ReservedTailRemapping)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540048)

Комментарий исходника

```
Updates the maximum number of cubemaps that this array is allocated for.
This reallocates the resource and copies over the old contents, preserving indices.
IndexRemapping is keyed by regular slot index 0..OldMaxRegularCubemaps, while ReservedTailRemapping is keyed by reserved
slot index 0..OldNumReservedCubemaps, or -1 if an element is discarded due to shrink of the number reserved.
```

<a id="sym-1541494"></a>

## FReflectionEnvironmentCubemapArray::GetMaxCubemaps

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 271 · function

```
int32 FReflectionEnvironmentCubemapArray::GetMaxCubemaps() const
```

AST · строки 271–271

```
271 Возвращает MaxCubemaps
```

<a id="sym-1541495"></a>

## FReflectionEnvironmentCubemapArray::GetMaxRegularCubemaps

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 272 · function

```
int32 FReflectionEnvironmentCubemapArray::GetMaxRegularCubemaps() const
```

AST · строки 272–272

```
272 Возвращает (int32)MaxCubemaps - (int32)NumReservedCubemaps
```

<a id="sym-1541496"></a>

## FReflectionEnvironmentCubemapArray::GetNumReservedCubemaps

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 273 · function

```
int32 FReflectionEnvironmentCubemapArray::GetNumReservedCubemaps() const
```

AST · строки 273–273

```
273 Возвращает (int32)NumReservedCubemaps
```

<a id="sym-1541497"></a>

## FReflectionEnvironmentCubemapArray::GetCubemapSize

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 274 · function

```
int32 FReflectionEnvironmentCubemapArray::GetCubemapSize() const
```

AST · строки 274–274

```
274 Возвращает CubemapSize
```

<a id="sym-1541498"></a>

## FReflectionEnvironmentCubemapArray::IsValid

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 275 · function

```
bool FReflectionEnvironmentCubemapArray::IsValid() const
```

Возвращает результат IsValidRef с аргументами ReflectionEnvs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает IsValidRef(ReflectionEnvs)
```

<a id="sym-1541499"></a>

## FReflectionEnvironmentCubemapArray::GetRenderTarget

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 276 · function

```
const TRefCountPtr<IPooledRenderTarget> & FReflectionEnvironmentCubemapArray::GetRenderTarget() const
```

Границы Ctags · строки 276–276

```
276 Возвращает ReflectionEnvs
```

<a id="sym-1541500"></a>

## FReflectionEnvironmentCubemapArray::Reset

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 277 · prototype

```
void FReflectionEnvironmentCubemapArray::Reset()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540050)

<a id="sym-1541501"></a>

## FReflectionEnvironmentCubemapArray::ReleaseCubeArray

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 290 · prototype

```
void FReflectionEnvironmentCubemapArray::ReleaseCubeArray()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540023)

<a id="sym-1541502"></a>

## FCaptureComponentSceneState::FCaptureComponentSceneState

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 318 · function

```
FCaptureComponentSceneState::FCaptureComponentSceneState(int32 InCubemapIndex)
```

AST · строки 318–325

```
318 Инициализирует — : CubemapIndex(InCubemapIndex), AverageBrightness(0.0f), bRenderedForShading(false), FadeStartValue(1.0f), FadeTargetValue(1.0f), FadeStartTime(0.0)
325 Пустое тело функции.
```

<a id="sym-1541503"></a>

## FCaptureComponentSceneState::ComputeCurrentFade

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 328 · prototype

```
float FCaptureComponentSceneState::ComputeCurrentFade(double Now,float Duration) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540025)

Комментарий исходника

```
Compute the current fade value for the supplied time and fade duration.  Matches UReflectionCaptureComponent::ComputeCurrentRuntimeCaptureFade.
```

<a id="sym-1541504"></a>

## FCaptureComponentSceneState::operator ==

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 330 · function

```
bool FCaptureComponentSceneState::operator ==(const FCaptureComponentSceneState & Other) const
```

Результат определяет оператор == для левого операнда CubemapIndex и правого операнда Other.CubemapIndex.

AST · строки 330–333

```
332 Возвращает CubemapIndex == Other.CubemapIndex
```

<a id="sym-1541505"></a>

## FReflectionCaptureSortKey::operator <

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 342 · function

```
bool FReflectionCaptureSortKey::operator <(const FReflectionCaptureSortKey & Other) const
```

AST · строки 342–352

```
344 Если (Radius != Other.Radius)
346   Возвращает Radius < Other.Radius
348 Иначе
350   Возвращает Guid < Other.Guid
```

<a id="sym-1541506"></a>

## FReflectionCaptureSortKey::operator !=

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 354 · function

```
bool FReflectionCaptureSortKey::operator !=(const FReflectionCaptureSortKey & Other) const
```

AST · строки 354–357

```
356 Возвращает Guid != Other.Guid || Radius != Other.Radius
```

<a id="sym-1541507"></a>

## FReflectionCaptureCache::Find

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 389 · prototype

```
const FCaptureComponentSceneState * FReflectionCaptureCache::Find(const FGuid & MapBuildDataId) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540026)

<a id="sym-1541508"></a>

## FReflectionCaptureCache::Find

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 390 · prototype

```
FCaptureComponentSceneState * FReflectionCaptureCache::Find(const FGuid & MapBuildDataId)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540027)

<a id="sym-1541509"></a>

## FReflectionCaptureCache::Find

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 392 · prototype

```
const FCaptureComponentSceneState * FReflectionCaptureCache::Find(const UReflectionCaptureComponent * Component) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540028)

<a id="sym-1541510"></a>

## FReflectionCaptureCache::Find

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 393 · prototype

```
FCaptureComponentSceneState * FReflectionCaptureCache::Find(const UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540029)

<a id="sym-1541511"></a>

## FReflectionCaptureCache::FindChecked

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 394 · prototype

```
const FCaptureComponentSceneState & FReflectionCaptureCache::FindChecked(const UReflectionCaptureComponent * Component) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540030)

<a id="sym-1541512"></a>

## FReflectionCaptureCache::FindChecked

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 395 · prototype

```
FCaptureComponentSceneState & FReflectionCaptureCache::FindChecked(const UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540031)

<a id="sym-1541513"></a>

## FReflectionCaptureCache::Add

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 397 · prototype

```
FCaptureComponentSceneState & FReflectionCaptureCache::Add(const UReflectionCaptureComponent * Component,const FCaptureComponentSceneState & Value)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540032)

<a id="sym-1541514"></a>

## FReflectionCaptureCache::AddReference

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 398 · prototype

```
FCaptureComponentSceneState * FReflectionCaptureCache::AddReference(const UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540033)

<a id="sym-1541515"></a>

## FReflectionCaptureCache::Remove

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 399 · prototype

```
bool FReflectionCaptureCache::Remove(const UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540038)

<a id="sym-1541516"></a>

## FReflectionCaptureCache::Prune

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 400 · prototype

```
int32 FReflectionCaptureCache::Prune(const TSet<FGuid> KeysToKeep,TArray<int32> & ReleasedIndices)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540037)

<a id="sym-1541517"></a>

## FReflectionCaptureCache::GetKeys

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 402 · prototype

```
int32 FReflectionCaptureCache::GetKeys(TArray<FGuid> & OutKeys) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540034)

<a id="sym-1541518"></a>

## FReflectionCaptureCache::GetKeys

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 403 · prototype

```
int32 FReflectionCaptureCache::GetKeys(TSet<FGuid> & OutKeys) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540035)

<a id="sym-1541519"></a>

## FReflectionCaptureCache::Empty

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 405 · prototype

```
void FReflectionCaptureCache::Empty()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540036)

<a id="sym-1541520"></a>

## FReflectionCaptureCache::RemapRegisteredComponentMapBuildDataId

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 409 · prototype

```
bool FReflectionCaptureCache::RemapRegisteredComponentMapBuildDataId(const UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540040)

<a id="sym-1541521"></a>

## FReflectionCaptureCache::RegisterComponentMapBuildDataId

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 410 · prototype

```
void FReflectionCaptureCache::RegisterComponentMapBuildDataId(const UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540039)

<a id="sym-1541522"></a>

## FReflectionCaptureCache::UnregisterComponentMapBuildDataId

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 411 · prototype

```
void FReflectionCaptureCache::UnregisterComponentMapBuildDataId(const UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540041)

<a id="sym-1541523"></a>

## FReflectionEnvironmentSceneData::FReflectionEnvironmentSceneData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 552 · function

```
FReflectionEnvironmentSceneData::FReflectionEnvironmentSceneData(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 552–566

```
552 Инициализирует — : bRegisteredReflectionCapturesHasChanged(true), bSkylightHasChanged(false), AllocatedReflectionCaptureStateHasChanged(false), CubemapArray(InFeatureLevel), MaxAllocatedReflectionCubemapsGameThread(0), ReflectionCaptureSizeGameThread(0), DesiredReflectionCaptureSizeGameThread(0), RuntimeCaptureTimesliceComponent(nullptr), RuntimeCaptureTimesliceFaceCount_GT(0), RuntimeCaptureTimesliceFaceCount_RT(0), RuntimeFastRenderLastCameraLocation(FVector::ZeroVector), bRuntimeFastRenderHasLastCameraLocation(false), bRuntimeFastRenderPendingLevelLoad(true)
566 Пустое тело функции.
```

<a id="sym-1541524"></a>

## FReflectionEnvironmentSceneData::SetGameThreadTrackingData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 569 · prototype

```
void FReflectionEnvironmentSceneData::SetGameThreadTrackingData(int32 MaxAllocatedCubemaps,int32 CaptureSize,int32 DesiredCaptureSize)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540042)

Комментарий исходника

```
Set Data necessary to determine if GPU resources will need future updates
```

<a id="sym-1541525"></a>

## FReflectionEnvironmentSceneData::DoesAllocatedDataNeedUpdate

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 572 · prototype

```
bool FReflectionEnvironmentSceneData::DoesAllocatedDataNeedUpdate(int32 DesiredMaxCubemaps,int32 DesiredCaptureSize) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540043)

Комментарий исходника

```
Do the resources on the GPU match our desired state?  If not, reallocation will be necessary.
```

<a id="sym-1541526"></a>

## FReflectionEnvironmentSceneData::ResizeCubemapArrayGPU

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 574 · prototype

```
void FReflectionEnvironmentSceneData::ResizeCubemapArrayGPU(uint32 InMaxCubemaps,uint32 InNumReserved,int32 InCubemapSize)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540044)

<a id="sym-1541527"></a>

## FReflectionEnvironmentSceneData::Reset

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 577 · prototype

```
void FReflectionEnvironmentSceneData::Reset(FScene * Scene)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540045)

Комментарий исходника

```
Resets the structure to empty, useful if you want to shrink the allocation.
```

<a id="sym-1541528"></a>

## FReflectionEnvironmentSceneData::SetRegisteredReflectionCapturesHasChanged

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 580 · prototype

```
void FReflectionEnvironmentSceneData::SetRegisteredReflectionCapturesHasChanged()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540047)

Комментарий исходника

```
Mark reflection captures as changed, also initializing PreChangeSortOrder.
```

<a id="sym-1541529"></a>

## FVolumetricLightmapSceneData::FVolumetricLightmapSceneData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 610 · function

```
FVolumetricLightmapSceneData::FVolumetricLightmapSceneData(FScene * InScene)
```

AST · строки 610–614

```
611 Инициализирует — : Scene(InScene)
613 Записывает в GlobalVolumetricLightmap.Data значение &GlobalVolumetricLightmapData
```

<a id="sym-1541530"></a>

## FVolumetricLightmapSceneData::HasData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 616 · prototype

```
bool FVolumetricLightmapSceneData::HasData() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540576)

<a id="sym-1541531"></a>

## FVolumetricLightmapSceneData::AddLevelVolume

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 618 · prototype

```
void FVolumetricLightmapSceneData::AddLevelVolume(FRHICommandListImmediate & RHICmdList,const class FPrecomputedVolumetricLightmap * InVolume,EShadingPath ShadingPath,bool bIsPersistentLevel)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540573)

<a id="sym-1541532"></a>

## FVolumetricLightmapSceneData::RemoveLevelVolume

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 619 · prototype

```
void FVolumetricLightmapSceneData::RemoveLevelVolume(FRHICommandListImmediate & RHICmdList,const class FPrecomputedVolumetricLightmap * InVolume)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540574)

<a id="sym-1541533"></a>

## FVolumetricLightmapSceneData::GetLevelVolumetricLightmap

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 621 · prototype

```
const FPrecomputedVolumetricLightmap * FVolumetricLightmapSceneData::GetLevelVolumetricLightmap() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540575)

<a id="sym-1541534"></a>

## FPrimitiveAndInstance::FPrimitiveAndInstance

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 636 · function

```
FPrimitiveAndInstance::FPrimitiveAndInstance(const FMatrix & InLocalToWorld,const FBox & InWorldBounds,FPrimitiveSceneInfo * InPrimitive,int32 InInstanceIndex)
```

AST · строки 636–641

```
637 Инициализирует — : Primitive(InPrimitive) , InstanceIndex(InInstanceIndex)
640 Вызывает SetTransformAndBounds(InLocalToWorld, InWorldBounds)
```

<a id="sym-1541535"></a>

## FPrimitiveAndInstance::SetTransformAndBounds

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 652 · function

```
void FPrimitiveAndInstance::SetTransformAndBounds(const FMatrix & InLocalToWorld,const FBox & InWorldBounds)
```

AST · строки 652–660

```
654 Записывает в TransformRows[0] значение FVector3f((float)InLocalToWorld.M[0][0], (float)InLocalToWorld.M[0][1], (float)InLocalToWorld.M[0][2])
655 Записывает в TransformRows[1] значение FVector3f((float)InLocalToWorld.M[1][0], (float)InLocalToWorld.M[1][1], (float)InLocalToWorld.M[1][2])
656 Записывает в TransformRows[2] значение FVector3f((float)InLocalToWorld.M[2][0], (float)InLocalToWorld.M[2][1], (float)InLocalToWorld.M[2][2])
657 Записывает в Origin значение FVector(InLocalToWorld.M[3][0], InLocalToWorld.M[3][1], InLocalToWorld.M[3][2])
659 Записывает в WorldBoundsRelativeToOrigin значение InWorldBounds.ShiftBy(-Origin)
```

<a id="sym-1541536"></a>

## FPrimitiveAndInstance::GetLocalToWorld

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 662 · function

```
FMatrix FPrimitiveAndInstance::GetLocalToWorld() const
```

AST · строки 662–682

```
664 Объявляет — FMatrix Matrix;
665 Записывает в Matrix.M[0][0] значение TransformRows[0].X
666 Записывает в Matrix.M[0][1] значение TransformRows[0].Y
667 Записывает в Matrix.M[0][2] значение TransformRows[0].Z
668 Записывает в Matrix.M[0][3] значение 0.0f
669 Записывает в Matrix.M[1][0] значение TransformRows[1].X
670 Записывает в Matrix.M[1][1] значение TransformRows[1].Y
671 Записывает в Matrix.M[1][2] значение TransformRows[1].Z
672 Записывает в Matrix.M[1][3] значение 0.0f
673 Записывает в Matrix.M[2][0] значение TransformRows[2].X
674 Записывает в Matrix.M[2][1] значение TransformRows[2].Y
675 Записывает в Matrix.M[2][2] значение TransformRows[2].Z
676 Записывает в Matrix.M[2][3] значение 0.0f
677 Записывает в Matrix.M[3][0] значение Origin.X
678 Записывает в Matrix.M[3][1] значение Origin.Y
679 Записывает в Matrix.M[3][2] значение Origin.Z
680 Записывает в Matrix.M[3][3] значение 1.0f
681 Возвращает Matrix
```

<a id="sym-1541537"></a>

## FPrimitiveAndInstance::GetWorldBounds

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 684 · function

```
FBox FPrimitiveAndInstance::GetWorldBounds() const
```

AST · строки 684–688

```
686 Объявляет — FBox WorldBoundsRelativeToOriginDoublePrecision = WorldBoundsRelativeToOrigin.ToBox();
687 Возвращает WorldBoundsRelativeToOriginDoublePrecision.ShiftBy(Origin)
```

<a id="sym-1541538"></a>

## FPrimitiveRemoveInfo::FPrimitiveRemoveInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 694 · function

```
FPrimitiveRemoveInfo::FPrimitiveRemoveInfo(const FPrimitiveSceneInfo * InPrimitive)
```

AST · строки 694–701

```
695 Инициализирует — : Primitive(InPrimitive) , bOftenMoving(InPrimitive->Proxy->IsOftenMoving()) , DistanceFieldInstanceIndices(Primitive->DistanceFieldInstanceIndices)
699 Объявляет — float SelfShadowBias;
700 Вызывает InPrimitive->Proxy->GetDistanceFieldAtlasData(DistanceFieldData, SelfShadowBias)
```

<a id="sym-1541539"></a>

## FHeightFieldPrimitiveRemoveInfo::FHeightFieldPrimitiveRemoveInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 719 · function

```
FHeightFieldPrimitiveRemoveInfo::FHeightFieldPrimitiveRemoveInfo(const FPrimitiveSceneInfo * InPrimitive)
```

AST · строки 719–724

```
720 Инициализирует — : FPrimitiveRemoveInfo(InPrimitive)
722 Объявляет — const FBoxSphereBounds Bounds = InPrimitive->Proxy->GetBounds();
723 Записывает в WorldBounds значение Bounds.GetBox()
```

<a id="sym-1541540"></a>

## FDistanceFieldAssetMipId::FDistanceFieldAssetMipId

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 734 · function

```
FDistanceFieldAssetMipId::FDistanceFieldAssetMipId(FSetElementId InAssetId,int32 InReversedMipIndex=0)
```

AST · строки 734–737

```
734 Инициализирует — : AssetId(InAssetId), ReversedMipIndex(InReversedMipIndex)
737 Пустое тело функции.
```

<a id="sym-1541541"></a>

## FDistanceFieldAssetMipRelocation::FDistanceFieldAssetMipRelocation

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 747 · function

```
FDistanceFieldAssetMipRelocation::FDistanceFieldAssetMipRelocation(FIntVector InIndirectionDimensions,FIntVector InSrcPosition,FIntVector InDstPosition)
```

AST · строки 747–751

```
747 Инициализирует — : IndirectionDimensions(InIndirectionDimensions), SrcPosition(InSrcPosition), DstPosition(InDstPosition)
751 Пустое тело функции.
```

<a id="sym-1541542"></a>

## FDistanceFieldAssetMipState::FDistanceFieldAssetMipState

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 763 · function

```
FDistanceFieldAssetMipState::FDistanceFieldAssetMipState()
```

AST · строки 763–767

```
763 Инициализирует — : IndirectionDimensions(FIntVector(0, 0, 0)), IndirectionTableOffset(-1), NumBricks(0)
767 Пустое тело функции.
```

<a id="sym-1541543"></a>

## FDistanceFieldAssetState::FDistanceFieldAssetState

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 780 · function

```
FDistanceFieldAssetState::FDistanceFieldAssetState()
```

AST · строки 780–784

```
780 Инициализирует — : BuiltData(nullptr), RefCount(0), WantedNumMips(0)
784 Пустое тело функции.
```

<a id="sym-1541544"></a>

## TFDistanceFieldAssetStateFuncs::GetSetKey

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 794 · function

```
KeyInitType TFDistanceFieldAssetStateFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 794–797

```
796 Возвращает Element.BuiltData
```

<a id="sym-1541545"></a>

## TFDistanceFieldAssetStateFuncs::Matches

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 798 · function

```
bool TFDistanceFieldAssetStateFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 798–801

```
800 Возвращает A == B
```

<a id="sym-1541546"></a>

## TFDistanceFieldAssetStateFuncs::GetKeyHash

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 802 · function

```
uint32 TFDistanceFieldAssetStateFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат PointerHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–805

```
804 Возвращает PointerHash(Key)
```

<a id="sym-1541547"></a>

## FDistanceFieldBlockAllocator::Allocate

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 811 · prototype

```
void FDistanceFieldBlockAllocator::Allocate(int32 NumBlocks,TArray<int32,TInlineAllocator<4>> & OutBlocks)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529148)

<a id="sym-1541548"></a>

## FDistanceFieldBlockAllocator::Free

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 813 · prototype

```
void FDistanceFieldBlockAllocator::Free(const TArray<int32,TInlineAllocator<4>> & ElementRange)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529149)

<a id="sym-1541549"></a>

## FDistanceFieldBlockAllocator::GetMaxSize

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 815 · function

```
int32 FDistanceFieldBlockAllocator::GetMaxSize() const
```

AST · строки 815–818

```
817 Возвращает MaxNumBlocks
```

<a id="sym-1541550"></a>

## FDistanceFieldBlockAllocator::GetAllocatedSize

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 820 · function

```
int32 FDistanceFieldBlockAllocator::GetAllocatedSize() const
```

AST · строки 820–823

```
822 Возвращает MaxNumBlocks - FreeBlocks.Num()
```

<a id="sym-1541551"></a>

## FDistanceFieldSceneData::FDistanceFieldSceneData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 837 · prototype

```
FDistanceFieldSceneData::FDistanceFieldSceneData(FDistanceFieldSceneData &&)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529153)

<a id="sym-1541552"></a>

## FDistanceFieldSceneData::FDistanceFieldSceneData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 838 · prototype

```
FDistanceFieldSceneData::FDistanceFieldSceneData(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529154)

<a id="sym-1541553"></a>

## FDistanceFieldSceneData::~FDistanceFieldSceneData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 839 · prototype

```
FDistanceFieldSceneData::~FDistanceFieldSceneData()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529155)

<a id="sym-1541554"></a>

## FDistanceFieldSceneData::AddPrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 841 · prototype

```
void FDistanceFieldSceneData::AddPrimitive(FPrimitiveSceneInfo * InPrimitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540427)

<a id="sym-1541555"></a>

## FDistanceFieldSceneData::UpdatePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 842 · prototype

```
void FDistanceFieldSceneData::UpdatePrimitive(FPrimitiveSceneInfo * InPrimitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540428)

<a id="sym-1541556"></a>

## FDistanceFieldSceneData::RemovePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 843 · prototype

```
void FDistanceFieldSceneData::RemovePrimitive(FPrimitiveSceneInfo * InPrimitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540429)

<a id="sym-1541557"></a>

## FDistanceFieldSceneData::Release

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 844 · prototype

```
void FDistanceFieldSceneData::Release()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540430)

<a id="sym-1541558"></a>

## FDistanceFieldSceneData::VerifyIntegrity

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 845 · prototype

```
void FDistanceFieldSceneData::VerifyIntegrity()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540431)

<a id="sym-1541559"></a>

## FDistanceFieldSceneData::ListMeshDistanceFields

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 846 · prototype

```
void FDistanceFieldSceneData::ListMeshDistanceFields(bool bDumpAssetStats) const
```

[Разбор связанной реализации](symbols-1530.md#sym-1529173)

<a id="sym-1541560"></a>

## FDistanceFieldSceneData::UpdateDistanceFieldObjectBuffers

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 848 · prototype

```
void FDistanceFieldSceneData::UpdateDistanceFieldObjectBuffers(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,FScene * Scene,TArray<FDistanceFieldAssetMipId> & DistanceFieldAssetAdds,TArray<FSetElementId> & DistanceFieldAssetRemoves)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529041)

<a id="sym-1541561"></a>

## FDistanceFieldSceneData::UpdateDistanceFieldAtlas

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 855 · prototype

```
void FDistanceFieldSceneData::UpdateDistanceFieldAtlas(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,const FSceneRenderUpdateInputs & SceneUpdateInputs,TArray<FDistanceFieldAssetMipId> & DistanceFieldAssetAdds,TArray<FSetElementId> & DistanceFieldAssetRemoves)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529171)

<a id="sym-1541562"></a>

## FDistanceFieldSceneData::HasPendingUploads

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 862 · function

```
bool FDistanceFieldSceneData::HasPendingUploads() const
```

AST · строки 862–865

```
864 Возвращает IndicesToUpdateInObjectBuffers.Num() > 0
```

<a id="sym-1541563"></a>

## FDistanceFieldSceneData::HasPendingOperations

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 867 · function

```
bool FDistanceFieldSceneData::HasPendingOperations() const
```

AST · строки 867–870

```
869 Возвращает PendingAddOperations.Num() > 0 || PendingUpdateOperations.Num() > 0 || PendingRemoveOperations.Num() > 0
```

<a id="sym-1541564"></a>

## FDistanceFieldSceneData::HasPendingHeightFieldOperations

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 872 · function

```
bool FDistanceFieldSceneData::HasPendingHeightFieldOperations() const
```

AST · строки 872–875

```
874 Возвращает PendingHeightFieldAddOps.Num() > 0 || PendingHeightFieldRemoveOps.Num() > 0
```

<a id="sym-1541565"></a>

## FDistanceFieldSceneData::HasPendingRemovePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 877 · function

```
bool FDistanceFieldSceneData::HasPendingRemovePrimitive(const FPrimitiveSceneInfo * Primitive) const
```

AST · строки 877–888

```
879 Цикл — for (int32 RemoveIndex = 0; RemoveIndex < PendingRemoveOperations.Num(); ++RemoveIndex)
881   Если (PendingRemoveOperations[RemoveIndex].Primitive == Primitive)
883     Возвращает true
887 Возвращает false
```

<a id="sym-1541566"></a>

## FDistanceFieldSceneData::HasPendingStreaming

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 890 · function

```
bool FDistanceFieldSceneData::HasPendingStreaming() const
```

AST · строки 890–893

```
892 Возвращает bHasPendingStreaming
```

<a id="sym-1541567"></a>

## FDistanceFieldSceneData::CanUse16BitObjectIndices

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 895 · function

```
bool FDistanceFieldSceneData::CanUse16BitObjectIndices() const
```

AST · строки 895–898

```
897 Возвращает bCanUse16BitObjectIndices && (NumObjectsInBuffer < (1 << 16))
```

<a id="sym-1541568"></a>

## FDistanceFieldSceneData::GetCurrentObjectBuffers

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 900 · function

```
const FDistanceFieldObjectBuffers * FDistanceFieldSceneData::GetCurrentObjectBuffers() const
```

AST · строки 900–903

```
902 Возвращает ObjectBuffers
```

<a id="sym-1541569"></a>

## FDistanceFieldSceneData::GetHeightFieldObjectBuffers

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 905 · function

```
const FDistanceFieldObjectBuffers * FDistanceFieldSceneData::GetHeightFieldObjectBuffers() const
```

AST · строки 905–908

```
907 Возвращает HeightFieldObjectBuffers
```

<a id="sym-1541570"></a>

## FDistanceFieldSceneData::ProcessStreamingRequestsFromGPU

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 972 · prototype

```
void FDistanceFieldSceneData::ProcessStreamingRequestsFromGPU(TArray<FDistanceFieldReadRequest> & NewReadRequests,TArray<FDistanceFieldAssetMipId> & AssetDataUploads)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529158)

<a id="sym-1541571"></a>

## FDistanceFieldSceneData::ProcessReadRequests

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 976 · prototype

```
void FDistanceFieldSceneData::ProcessReadRequests(TArray<FDistanceFieldAssetMipId> & AssetDataUploads,TArray<FDistanceFieldAssetMipId> & DistanceFieldAssetMipAdds,TArray<FDistanceFieldReadRequest> & ReadRequestsToUpload,TArray<FDistanceFieldReadRequest> & ReadRequestsToCleanUp)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529159)

<a id="sym-1541572"></a>

## FDistanceFieldSceneData::ResizeBrickAtlasIfNeeded

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 982 · prototype

```
FRDGTexture * FDistanceFieldSceneData::ResizeBrickAtlasIfNeeded(FRDGBuilder & GraphBuilder,FGlobalShaderMap * GlobalShaderMap)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529160)

<a id="sym-1541573"></a>

## FDistanceFieldSceneData::ResizeIndirectionAtlasIfNeeded

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 984 · prototype

```
bool FDistanceFieldSceneData::ResizeIndirectionAtlasIfNeeded(FRDGBuilder & GraphBuilder,FGlobalShaderMap * GlobalShaderMap,FRDGTexture * & OutTexture)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529162)

<a id="sym-1541574"></a>

## FDistanceFieldSceneData::DefragmentIndirectionAtlas

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 986 · prototype

```
void FDistanceFieldSceneData::DefragmentIndirectionAtlas(FIntVector MinSize,TArray<FDistanceFieldAssetMipRelocation> & Relocations)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529163)

<a id="sym-1541575"></a>

## FDistanceFieldSceneData::UploadAssetData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 988 · prototype

```
void FDistanceFieldSceneData::UploadAssetData(FRDGBuilder & GraphBuilder,const TArray<FDistanceFieldAssetMipId> & AssetDataUploads,FRDGBuffer * AssetDataBufferRDG)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529169)

<a id="sym-1541576"></a>

## FDistanceFieldSceneData::UploadAllAssetData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 990 · prototype

```
void FDistanceFieldSceneData::UploadAllAssetData(FRDGBuilder & GraphBuilder,FRDGBuffer * AssetDataBufferRDG)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529170)

<a id="sym-1541577"></a>

## FDistanceFieldSceneData::AsyncUpdate

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 992 · prototype

```
void FDistanceFieldSceneData::AsyncUpdate(FRHICommandListBase & RHICmdList,FDistanceFieldAsyncUpdateParameters & UpdateParameters)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529156)

<a id="sym-1541578"></a>

## FDistanceFieldSceneData::GenerateStreamingRequests

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 994 · prototype

```
void FDistanceFieldSceneData::GenerateStreamingRequests(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs & SceneUpdateInputs)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529165)

<a id="sym-1541579"></a>

## UpdateGlobalDistanceFieldViewOrigin

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1003 · prototype

```
void UpdateGlobalDistanceFieldViewOrigin(const FSceneRenderUpdateInputs & SceneUpdateInputs)
```

[Разбор связанной реализации](symbols-1531.md#sym-1530001)

Комментарий исходника

```
Updates the global distance field view origin for all scene renderers.
Must be called before PrepareDistanceFieldScene(...).
```

<a id="sym-1541580"></a>

## PrepareDistanceFieldScene

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1009 · prototype

```
void PrepareDistanceFieldScene(FRDGBuilder & GraphBuilder,FRDGExternalAccessQueue & ExternalAccessQueue,const FSceneRenderUpdateInputs & SceneUpdateInputs)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529045)

Комментарий исходника

```
Prepares the distance field scene for all scene renderers.
Must be called after UpdateGlobalDistanceFieldViewOrigin(...).
```

<a id="sym-1541581"></a>

## FIndirectLightingCacheBlock::FIndirectLightingCacheBlock

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1016 · function

```
FIndirectLightingCacheBlock::FIndirectLightingCacheBlock()
```

AST · строки 1016–1022

```
1016 Инициализирует — : MinTexel(FIntVector(0, 0, 0)), TexelSize(0), Min(FVector(0, 0, 0)), Size(FVector(0, 0, 0)), bHasEverBeenUpdated(false)
1022 Пустое тело функции.
```

<a id="sym-1541582"></a>

## FBlockUpdateInfo::FBlockUpdateInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1036 · function

```
FBlockUpdateInfo::FBlockUpdateInfo(const FIndirectLightingCacheBlock & InBlock,FIndirectLightingCacheAllocation * InAllocation)
```

AST · строки 1036–1039

```
1036 Инициализирует — : Block(InBlock), Allocation(InAllocation)
1039 Пустое тело функции.
```

<a id="sym-1541583"></a>

## FAttachmentGroupSceneInfo::FAttachmentGroupSceneInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1056 · function

```
FAttachmentGroupSceneInfo::FAttachmentGroupSceneInfo()
```

AST · строки 1056–1058

```
1056 Инициализирует — : ParentSceneInfo(nullptr)
1058 Пустое тело функции.
```

<a id="sym-1541584"></a>

## FIndirectLightingCache::FIndirectLightingCache

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1078 · prototype

```
FIndirectLightingCache::FIndirectLightingCache(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531919)

Комментарий исходника

```
true for the editor case where we want a better preview for object that have no valid lightmaps
```

<a id="sym-1541585"></a>

## FIndirectLightingCache::InitRHI

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1081 · prototype

```
void FIndirectLightingCache::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531920)

Комментарий исходника

```
FRenderResource interface
```

<a id="sym-1541586"></a>

## FIndirectLightingCache::ReleaseRHI

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1082 · prototype

```
void FIndirectLightingCache::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1532.md#sym-1531921)

<a id="sym-1541587"></a>

## FIndirectLightingCache::AllocatePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1085 · prototype

```
FIndirectLightingCacheAllocation * FIndirectLightingCache::AllocatePrimitive(const FPrimitiveSceneInfo * PrimitiveSceneInfo,bool bUnbuiltPreview)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531929)

Комментарий исходника

```
Allocates a block in the volume texture atlas for a primitive.
```

<a id="sym-1541588"></a>

## FIndirectLightingCache::ReleasePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1088 · prototype

```
void FIndirectLightingCache::ReleasePrimitive(FPrimitiveComponentId PrimitiveId)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531931)

Комментарий исходника

```
Releases the indirect lighting allocation for the given primitive.
```

<a id="sym-1541589"></a>

## FIndirectLightingCache::FindPrimitiveAllocation

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1090 · prototype

```
FIndirectLightingCacheAllocation * FIndirectLightingCache::FindPrimitiveAllocation(FPrimitiveComponentId PrimitiveId) const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531932)

<a id="sym-1541590"></a>

## FIndirectLightingCache::UpdateCache

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1093 · prototype

```
void FIndirectLightingCache::UpdateCache(FRHICommandListBase & RHICmdList,FScene * Scene,FSceneRenderer & Renderer,bool bAllowUnbuiltPreview)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531940)

Комментарий исходника

```
Updates indirect lighting in the cache based on visibility synchronously.
```

<a id="sym-1541591"></a>

## FIndirectLightingCache::StartUpdateCachePrimitivesTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1096 · prototype

```
void FIndirectLightingCache::StartUpdateCachePrimitivesTask(FScene * Scene,FSceneRenderer & Renderer,bool bAllowUnbuiltPreview,FILCUpdatePrimTaskData & OutTaskData)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531938)

Комментарий исходника

```
Starts a task to update the cache primitives.  Results and task ref returned in the FILCUpdatePrimTaskData structure
```

<a id="sym-1541592"></a>

## FIndirectLightingCache::FinalizeCacheUpdates

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1099 · prototype

```
void FIndirectLightingCache::FinalizeCacheUpdates(FRHICommandListBase & RHICmdList,FScene * Scene,FSceneRenderer & Renderer,FILCUpdatePrimTaskData & TaskData)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531939)

Комментарий исходника

```
Wait on a previously started task and complete any block updates and debug draw
```

<a id="sym-1541593"></a>

## FIndirectLightingCache::SetLightingCacheDirty

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1102 · prototype

```
void FIndirectLightingCache::SetLightingCacheDirty(FScene * Scene,const FPrecomputedLightVolume * Volume)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531949)

Комментарий исходника

```
Force all primitive allocations to be re-interpolated.
```

<a id="sym-1541594"></a>

## FIndirectLightingCache::GetTexture0

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1105 · function

```
FRHITexture * FIndirectLightingCache::GetTexture0()
```

Возвращает результат Texture0->GetRHI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1105–1105

```
1105 Возвращает Texture0->GetRHI()
```

<a id="sym-1541595"></a>

## FIndirectLightingCache::GetTexture1

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1106 · function

```
FRHITexture * FIndirectLightingCache::GetTexture1()
```

Возвращает результат Texture1->GetRHI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1106

```
1106 Возвращает Texture1->GetRHI()
```

<a id="sym-1541596"></a>

## FIndirectLightingCache::GetTexture2

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1107 · function

```
FRHITexture * FIndirectLightingCache::GetTexture2()
```

Возвращает результат Texture2->GetRHI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1107

```
1107 Возвращает Texture2->GetRHI()
```

<a id="sym-1541597"></a>

## FIndirectLightingCache::IndirectLightingAllowed

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1111 · prototype

```
bool FIndirectLightingCache::IndirectLightingAllowed(FScene * Scene,FSceneRenderer & Renderer) const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531941)

Комментарий исходника

```
Internal helper to determine if indirect lighting is enabled at all
```

<a id="sym-1541598"></a>

## FIndirectLightingCache::ProcessPrimitiveUpdate

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1113 · prototype

```
void FIndirectLightingCache::ProcessPrimitiveUpdate(FScene * Scene,FViewInfo & View,int32 PrimitiveIndex,bool bAllowUnbuiltPreview,bool bAllowVolumeSample,TMap<FIntVector,FBlockUpdateInfo> & OutBlocksToUpdate,TArray<FIndirectLightingCacheAllocation * > & OutTransitionsOverTimeToUpdate,TArray<FPrimitiveSceneInfo * > & OutPrimitivesToUpdateStaticMeshes)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531942)

<a id="sym-1541599"></a>

## FIndirectLightingCache::UpdateCachePrimitivesInternal

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1116 · prototype

```
void FIndirectLightingCache::UpdateCachePrimitivesInternal(FScene * Scene,FSceneRenderer & Renderer,bool bAllowUnbuiltPreview,TMap<FIntVector,FBlockUpdateInfo> & OutBlocksToUpdate,TArray<FIndirectLightingCacheAllocation * > & OutTransitionsOverTimeToUpdate,TArray<FPrimitiveSceneInfo * > & OutPrimitivesToUpdateStaticMeshes)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531943)

Комментарий исходника

```
Internal helper to perform the work of updating the cache primitives.  Can be done on any thread as a task
```

<a id="sym-1541600"></a>

## FIndirectLightingCache::FinalizeUpdateInternal_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1119 · prototype

```
void FIndirectLightingCache::FinalizeUpdateInternal_RenderThread(FRHICommandListBase & RHICmdList,FScene * Scene,FSceneRenderer & Renderer,TMap<FIntVector,FBlockUpdateInfo> & BlocksToUpdate,const TArray<FIndirectLightingCacheAllocation * > & TransitionsOverTimeToUpdate,TArray<FPrimitiveSceneInfo * > & PrimitivesToUpdateStaticMeshes)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531944)

Комментарий исходника

```
Internal helper to perform blockupdates and transition updates on the results of UpdateCachePrimitivesInternal.  Must be on render thread.
```

<a id="sym-1541601"></a>

## FIndirectLightingCache::UpdateCacheAllocation

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1122 · prototype

```
bool FIndirectLightingCache::UpdateCacheAllocation(const FBoxSphereBounds & Bounds,int32 BlockSize,bool bPointSample,bool bUnbuiltPreview,FIndirectLightingCacheAllocation * & Allocation,TMap<FIntVector,FBlockUpdateInfo> & BlocksToUpdate,TArray<FIndirectLightingCacheAllocation * > & TransitionsOverTimeToUpdate)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531945)

Комментарий исходника

```
Internal helper which adds an entry to the update lists for this allocation, if needed (due to movement, etc). Returns true if the allocation was updated or will be udpated
```

<a id="sym-1541602"></a>

## FIndirectLightingCache::UpdateCachePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1135 · prototype

```
void FIndirectLightingCache::UpdateCachePrimitive(const TMap<FPrimitiveComponentId,FAttachmentGroupSceneInfo> & AttachmentGroups,FPrimitiveSceneInfo * PrimitiveSceneInfo,bool bAllowUnbuiltPreview,bool bAllowVolumeSample,TMap<FIntVector,FBlockUpdateInfo> & BlocksToUpdate,TArray<FIndirectLightingCacheAllocation * > & TransitionsOverTimeToUpdate,TArray<FPrimitiveSceneInfo * > & PrimitivesToUpdateStaticMeshes)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531946)

Комментарий исходника

```
Creates a new allocation if needed, caches the result in PrimitiveSceneInfo->IndirectLightingCacheAllocation, 
And adds an entry to the update lists when an update is needed.
```

<a id="sym-1541603"></a>

## FIndirectLightingCache::UpdateBlocks

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1145 · prototype

```
void FIndirectLightingCache::UpdateBlocks(FRHICommandListBase & RHICmdList,FScene * Scene,FViewInfo * DebugDrawingView,TMap<FIntVector,FBlockUpdateInfo> & BlocksToUpdate)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531947)

Комментарий исходника

```
Updates the contents of the volume texture blocks in BlocksToUpdate.
```

<a id="sym-1541604"></a>

## FIndirectLightingCache::UpdateTransitionsOverTime

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1148 · prototype

```
void FIndirectLightingCache::UpdateTransitionsOverTime(const TArray<FIndirectLightingCacheAllocation * > & TransitionsOverTimeToUpdate,float DeltaWorldTime) const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531948)

Комментарий исходника

```
Updates any outstanding transitions with a new delta time.
```

<a id="sym-1541605"></a>

## FIndirectLightingCache::CreateAllocation

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1151 · prototype

```
FIndirectLightingCacheAllocation * FIndirectLightingCache::CreateAllocation(int32 BlockSize,const FBoxSphereBounds & Bounds,bool bPointSample,bool bUnbuiltPreview)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531930)

Комментарий исходника

```
Creates an allocation to be used outside the indirect lighting cache and a block to be used internally.
```

<a id="sym-1541606"></a>

## FIndirectLightingCache::FindBlock

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1154 · prototype

```
FIndirectLightingCacheBlock & FIndirectLightingCache::FindBlock(FIntVector TexelMin)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531923)

Комментарий исходника

```
Block accessors.
```

<a id="sym-1541607"></a>

## FIndirectLightingCache::FindBlock

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1155 · prototype

```
const FIndirectLightingCacheBlock & FIndirectLightingCache::FindBlock(FIntVector TexelMin) const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531924)

<a id="sym-1541608"></a>

## FIndirectLightingCache::DeallocateBlock

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1158 · prototype

```
void FIndirectLightingCache::DeallocateBlock(FIntVector Min,int32 Size)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531925)

Комментарий исходника

```
Block operations.
```

<a id="sym-1541609"></a>

## FIndirectLightingCache::AllocateBlock

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1159 · prototype

```
bool FIndirectLightingCache::AllocateBlock(int32 Size,FIntVector & OutMin)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531926)

<a id="sym-1541610"></a>

## FIndirectLightingCache::UpdateBlock

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1165 · prototype

```
void FIndirectLightingCache::UpdateBlock(FRHICommandListBase & RHICmdList,FScene * Scene,FViewInfo * DebugDrawingView,FBlockUpdateInfo & Block)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531950)

Комментарий исходника

```
Updates an allocation block in the cache, by re-interpolating values and uploading to the cache volume texture.
@param DebugDrawingView can be 0
```

<a id="sym-1541611"></a>

## FIndirectLightingCache::InterpolatePoint

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1168 · prototype

```
void FIndirectLightingCache::InterpolatePoint(FScene * Scene,const FIndirectLightingCacheBlock & Block,float & OutDirectionalShadowing,FSHVectorRGB3 & OutIncidentRadiance,FVector & OutSkyBentNormal)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531952)

Комментарий исходника

```
Interpolates a single SH sample from all levels.
```

<a id="sym-1541612"></a>

## FIndirectLightingCache::InterpolateBlock

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1176 · prototype

```
void FIndirectLightingCache::InterpolateBlock(FScene * Scene,const FIndirectLightingCacheBlock & Block,TArray<float> & AccumulatedWeight,TArray<FSHVectorRGB2> & AccumulatedIncidentRadiance)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531953)

Комментарий исходника

```
Interpolates SH samples for a block from all levels.
```

<a id="sym-1541613"></a>

## FIndirectLightingCache::EncodeBlock

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1186 · prototype

```
void FIndirectLightingCache::EncodeBlock(FViewInfo * DebugDrawingView,const FIndirectLightingCacheBlock & Block,const TArray<float> & AccumulatedWeight,const TArray<FSHVectorRGB2> & AccumulatedIncidentRadiance,TArray<FFloat16Color> & Texture0Data,TArray<FFloat16Color> & Texture1Data,TArray<FFloat16Color> & Texture2Data)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531954)

Комментарий исходника

```
Normalizes, adjusts for SH ringing, and encodes SH samples into a texture format.
@param DebugDrawingView can be 0
```

<a id="sym-1541614"></a>

## FIndirectLightingCache::CalculateBlockPositionAndSize

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1197 · prototype

```
void FIndirectLightingCache::CalculateBlockPositionAndSize(const FBoxSphereBounds & Bounds,int32 TexelSize,FVector & OutMin,FVector & OutSize) const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531927)

Комментарий исходника

```
Helper that calculates an effective world position min and size given a bounds.
```

<a id="sym-1541615"></a>

## FIndirectLightingCache::CalculateBlockScaleAndAdd

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1200 · prototype

```
void FIndirectLightingCache::CalculateBlockScaleAndAdd(FIntVector InTexelMin,int32 AllocationTexelSize,FVector InMin,FVector InSize,FVector & OutScale,FVector & OutAdd,FVector & OutMinUV,FVector & OutMaxUV) const
```

[Разбор связанной реализации](symbols-1532.md#sym-1531928)

Комментарий исходника

```
Helper that calculates a scale and add to convert world space position into volume texture UVs for a given block.
```

<a id="sym-1541616"></a>

## FSceneVelocityData::StartFrame

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1297 · prototype

```
void FSceneVelocityData::StartFrame(FScene * Scene)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540598)

Комментарий исходника

```
Must be called once per frame, even when there are multiple EndDrawingViewports.
```

<a id="sym-1541617"></a>

## FSceneVelocityData::GetComponentPreviousLocalToWorld

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1302 · function

```
bool FSceneVelocityData::GetComponentPreviousLocalToWorld(FPrimitiveComponentId PrimitiveComponentId,FMatrix & OutPreviousLocalToWorld) const
```

AST · строки 1302–1315

```
1304 Объявляет — const FComponentVelocityData* VelocityData = ComponentData.Find(PrimitiveComponentId);
1306 Если (VelocityData && VelocityData->PrimitiveSceneInfo)
1308   Вызывает check(VelocityData->bPreviousLocalToWorldValid)
1309   Записывает в VelocityData->LastFrameUsed значение InternalFrameIndex
1310   Записывает в OutPreviousLocalToWorld значение VelocityData->PreviousLocalToWorld
1311   Возвращает true
1314 Возвращает false
```

<a id="sym-1541618"></a>

## FSceneVelocityData::GetComponentPreviousLocalToWorld

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1321 · function

```
const FMatrix * RESTRICT FSceneVelocityData::GetComponentPreviousLocalToWorld(FPrimitiveComponentId PrimitiveComponentId) const
```

AST · строки 1321–1333

```
1323 Объявляет — const FComponentVelocityData* VelocityData = ComponentData.Find(PrimitiveComponentId);
1325 Если (VelocityData && VelocityData->PrimitiveSceneInfo)
1327   Вызывает check(VelocityData->bPreviousLocalToWorldValid)
1328   Записывает в VelocityData->LastFrameUsed значение InternalFrameIndex
1329   Возвращает &VelocityData->PreviousLocalToWorld
1332 Возвращает nullptr
```

<a id="sym-1541619"></a>

## FSceneVelocityData::UpdateTransform

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1338 · function

```
void FSceneVelocityData::UpdateTransform(FPrimitiveSceneInfo * PrimitiveSceneInfo,const FMatrix & LocalToWorld,const FMatrix & PreviousLocalToWorld)
```

AST · строки 1338–1354

```
1340 Вызывает check(PrimitiveSceneInfo->Proxy->HasDynamicTransform())
1342 Объявляет — FComponentVelocityData& VelocityData = ComponentData.FindOrAdd(PrimitiveSceneInfo->PrimitiveComponentId);
1343 Записывает в VelocityData.LocalToWorld значение LocalToWorld
1344 Записывает в VelocityData.LastFrameUsed значение InternalFrameIndex
1345 Записывает в VelocityData.LastFrameUpdated значение InternalFrameIndex
1346 Записывает в VelocityData.PrimitiveSceneInfo значение PrimitiveSceneInfo
1349 Если (!VelocityData.bPreviousLocalToWorldValid)
1351   Записывает в VelocityData.PreviousLocalToWorld значение PreviousLocalToWorld
1352   Записывает в VelocityData.bPreviousLocalToWorldValid значение true
```

<a id="sym-1541620"></a>

## FSceneVelocityData::RemoveFromScene

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1356 · function

```
void FSceneVelocityData::RemoveFromScene(FPrimitiveComponentId PrimitiveComponentId,bool bImmediate)
```

AST · строки 1356–1371

```
1358 Если (bImmediate)
1360   Вызывает ComponentData.Remove(PrimitiveComponentId)
1362 Иначе
1364   Объявляет — FComponentVelocityData* VelocityData = ComponentData.Find(PrimitiveComponentId);
1366   Если (VelocityData)
1368     Записывает в VelocityData->PrimitiveSceneInfo значение nullptr
```

<a id="sym-1541621"></a>

## FSceneVelocityData::OverridePreviousTransform

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1376 · function

```
void FSceneVelocityData::OverridePreviousTransform(FPrimitiveComponentId PrimitiveComponentId,const FMatrix & PreviousLocalToWorld)
```

AST · строки 1376–1384

```
1378 Объявляет — FComponentVelocityData* VelocityData = ComponentData.Find(PrimitiveComponentId);
1379 Если (VelocityData)
1381   Записывает в VelocityData->PreviousLocalToWorld значение PreviousLocalToWorld
1382   Записывает в VelocityData->bPreviousLocalToWorldValid значение true
```

<a id="sym-1541622"></a>

## FSceneVelocityData::ApplyOffset

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1386 · function

```
void FSceneVelocityData::ApplyOffset(FVector Offset)
```

AST · строки 1386–1394

```
1388 Цикл — for (TMap<FPrimitiveComponentId, FComponentVelocityData>::TIterator It(ComponentData); It; ++It)
1390   Объявляет — FComponentVelocityData& VelocityData = It.Value();
1391   Вызывает VelocityData.LocalToWorld.SetOrigin(VelocityData.LocalToWorld.GetOrigin() + Offset)
1392   Вызывает VelocityData.PreviousLocalToWorld.SetOrigin(VelocityData.PreviousLocalToWorld.GetOrigin() + Offset)
```

<a id="sym-1541623"></a>

## FLODSceneTree::FLODSceneTree

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1405 · function

```
FLODSceneTree::FLODSceneTree(FScene * InScene)
```

AST · строки 1405–1408

```
1406 Инициализирует — : Scene(InScene)
1407 Пустое тело функции.
```

<a id="sym-1541624"></a>

## FLODSceneTree::FLODSceneNode::FLODSceneNode

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1419 · function

```
FLODSceneTree::FLODSceneNode::FLODSceneNode()
```

AST · строки 1419–1422

```
1420 Инициализирует — : SceneInfo(nullptr)
1421 Пустое тело функции.
```

<a id="sym-1541625"></a>

## FLODSceneTree::FLODSceneNode::AddChild

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1424 · function

```
void FLODSceneTree::FLODSceneNode::AddChild(FPrimitiveSceneInfo * NewChild)
```

AST · строки 1424–1430

```
1426 Если (NewChild)
1428   Вызывает ChildrenSceneInfos.AddUnique(NewChild)
```

<a id="sym-1541626"></a>

## FLODSceneTree::FLODSceneNode::RemoveChild

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1432 · function

```
void FLODSceneTree::FLODSceneNode::RemoveChild(FPrimitiveSceneInfo * ChildToDelete)
```

AST · строки 1432–1438

```
1434 Если (ChildToDelete)
1436   Вызывает ChildrenSceneInfos.Remove(ChildToDelete)
```

<a id="sym-1541627"></a>

## FLODSceneTree::AddChildNode

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1441 · prototype

```
void FLODSceneTree::AddChildNode(FPrimitiveComponentId ParentId,FPrimitiveSceneInfo * ChildSceneInfo)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543115)

<a id="sym-1541628"></a>

## FLODSceneTree::RemoveChildNode

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1442 · prototype

```
void FLODSceneTree::RemoveChildNode(FPrimitiveComponentId ParentId,FPrimitiveSceneInfo * ChildSceneInfo)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543116)

<a id="sym-1541629"></a>

## FLODSceneTree::UpdateNodeSceneInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1444 · prototype

```
void FLODSceneTree::UpdateNodeSceneInfo(FPrimitiveComponentId NodeId,FPrimitiveSceneInfo * SceneInfo)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543117)

<a id="sym-1541630"></a>

## FLODSceneTree::UpdateVisibilityStates

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1445 · prototype

```
void FLODSceneTree::UpdateVisibilityStates(FViewInfo & View,UE::Tasks::FTaskEvent & FlushCachedShadowsTaskEvent)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543119)

<a id="sym-1541631"></a>

## FLODSceneTree::ClearVisibilityState

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1447 · prototype

```
void FLODSceneTree::ClearVisibilityState(FViewInfo & View)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543118)

<a id="sym-1541632"></a>

## FLODSceneTree::IsActive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1449 · function

```
bool FLODSceneTree::IsActive() const
```

AST · строки 1449–1449

```
1449 Возвращает (SceneNodes.Num() > 0)
```

<a id="sym-1541633"></a>

## FLODSceneTree::ApplyNodeFadingToChildren

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1460 · prototype

```
void FLODSceneTree::ApplyNodeFadingToChildren(FSceneViewState * ViewState,FLODSceneNode & Node,FHLODSceneNodeVisibilityState & NodeVisibility,const bool bIsFading,const bool bIsFadingOut)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543121)

Комментарий исходника

```
Recursive state updates
```

<a id="sym-1541634"></a>

## FLODSceneTree::HideNodeChildren

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1461 · prototype

```
void FLODSceneTree::HideNodeChildren(FSceneViewState * ViewState,FLODSceneNode & Node)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543122)

<a id="sym-1541635"></a>

## FPixelInspectorData::FPixelInspectorData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1468 · prototype

```
FPixelInspectorData::FPixelInspectorData()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540423)

<a id="sym-1541636"></a>

## FPixelInspectorData::InitializeBuffers

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1470 · prototype

```
void FPixelInspectorData::InitializeBuffers(FRenderTarget * BufferFinalColor,FRenderTarget * BufferSceneColor,FRenderTarget * BufferDepth,FRenderTarget * BufferHDR,FRenderTarget * BufferA,FRenderTarget * BufferBCDEF,int32 bufferIndex)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540424)

<a id="sym-1541637"></a>

## FPixelInspectorData::AddPixelInspectorRequest

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1472 · prototype

```
bool FPixelInspectorData::AddPixelInspectorRequest(FPixelInspectorRequest * PixelInspectorRequest)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540425)

<a id="sym-1541638"></a>

## FPersistentUniformBuffers::FPersistentUniformBuffers

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1504 · prototype

```
FPersistentUniformBuffers::FPersistentUniformBuffers()
```

Явное объявление · строки 1504–1504

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541639"></a>

## FPersistentUniformBuffers::Initialize

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1506 · prototype

```
void FPersistentUniformBuffers::Initialize()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540456)

<a id="sym-1541640"></a>

## FPersistentUniformBuffers::Clear

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1507 · prototype

```
void FPersistentUniformBuffers::Clear()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540455)

<a id="sym-1541641"></a>

## operator ==

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1528 · function

```
bool operator ==(const FLumenSceneDataKey & A,const FLumenSceneDataKey & B)
```

AST · строки 1528–1531

```
1530 Возвращает A.ViewUniqueId == B.ViewUniqueId && A.GPUIndex == B.GPUIndex
```

<a id="sym-1541642"></a>

## GetTypeHash

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1533 · function

```
uint32 GetTypeHash(const FLumenSceneDataKey & Key)
```

AST · строки 1533–1536

```
1535 Возвращает HashCombine(GetTypeHash(Key.ViewUniqueId), GetTypeHash(Key.GPUIndex))
```

<a id="sym-1541643"></a>

## FLumenSceneDataIterator::FLumenSceneDataIterator

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1544 · prototype

```
FLumenSceneDataIterator::FLumenSceneDataIterator(const FScene * InScene)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533621)

<a id="sym-1541644"></a>

## FLumenSceneDataIterator::operator ++

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1545 · prototype

```
FLumenSceneDataIterator & FLumenSceneDataIterator::operator ++()
```

[Разбор связанной реализации](symbols-1534.md#sym-1533622)

<a id="sym-1541645"></a>

## FLumenSceneDataIterator::operator bool

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1547 · function

```
FLumenSceneDataIterator::operator bool() const
```

Результат определяет оператор != для левого операнда LumenSceneData и правого операнда nullptr.

Границы Ctags · строки 1547–1547

```
1547 Возвращает LumenSceneData != nullptr
```

<a id="sym-1541646"></a>

## FLumenSceneDataIterator::operator !

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1548 · function

```
bool FLumenSceneDataIterator::operator !() const
```

Результат определяет оператор == для левого операнда LumenSceneData и правого операнда nullptr.

AST · строки 1548–1548

```
1548 Возвращает LumenSceneData == nullptr
```

<a id="sym-1541647"></a>

## FLumenSceneDataIterator::operator ->

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1549 · function

```
FLumenSceneData * FLumenSceneDataIterator::operator ->() const
```

AST · строки 1549–1549

```
1549 Возвращает LumenSceneData
```

<a id="sym-1541648"></a>

## FLumenSceneDataIterator::operator *

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1550 · function

```
FLumenSceneData & FLumenSceneDataIterator::operator *() const
```

Границы Ctags · строки 1550–1550

```
1550 Возвращает *LumenSceneData
```

<a id="sym-1541649"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1566 · prototype

```
ENUM_CLASS_FLAGS(ELightDirtyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1541650"></a>

## FScene::GetMaxPersistentViewId

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1646 · function

```
int32 FScene::GetMaxPersistentViewId() const
```

Возвращает результат PersistentViewStateUniqueIDs.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1646–1646

```
1646 Возвращает PersistentViewStateUniqueIDs.GetMaxIndex()
```

<a id="sym-1541651"></a>

## FScene::RefreshCachedRayTracingData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1656 · prototype

```
void FScene::RefreshCachedRayTracingData()
```

[Разбор связанной реализации](symbols-1540.md#sym-1539112)

Комментарий исходника

```
Force a refresh of all cached ray tracing data in the scene (when path tracing mode changes or coarse mesh streaming for example).
```

<a id="sym-1541652"></a>

## FScene::ReleaseUnusedPersistentSBTs

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1659 · prototype

```
void FScene::ReleaseUnusedPersistentSBTs()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540648)

Комментарий исходника

```
Release unused persistent ray tracing SBTs at end of frame
```

<a id="sym-1541653"></a>

## FScene::FPrimitiveSceneProxyType::FPrimitiveSceneProxyType

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1767 · prototype

```
FScene::FPrimitiveSceneProxyType::FPrimitiveSceneProxyType(const FPrimitiveSceneProxy * PrimitiveSceneProxy)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540420)

<a id="sym-1541654"></a>

## FScene::FPrimitiveSceneProxyType::operator ==

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1768 · prototype

```
bool FScene::FPrimitiveSceneProxyType::operator ==(const FPrimitiveSceneProxyType &) const
```

Явное объявление · строки 1768–1768

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541655"></a>

## FScene::FTypeOffsetTableEntry::FTypeOffsetTableEntry

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1776 · function

```
FScene::FTypeOffsetTableEntry::FTypeOffsetTableEntry(const FPrimitiveSceneProxyType & InPrimitiveSceneProxyType,uint32 InOffset)
```

AST · строки 1776–1776

```
1776 Инициализирует — : PrimitiveSceneProxyType(InPrimitiveSceneProxyType), Offset(InOffset)
1776 Пустое тело функции.
```

<a id="sym-1541656"></a>

## FScene::CanSampleSkyLightRealTimeCaptureData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1846 · prototype

```
bool FScene::CanSampleSkyLightRealTimeCaptureData() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540689)

Комментарий исходника

```
Return true if the real time sky light captured data is ready to be sampled
```

<a id="sym-1541657"></a>

## FScene::FRayTracingPersistentSBTState::FTrackedSBT::Reset

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 1961 · function

```
void FScene::FRayTracingPersistentSBTState::FTrackedSBT::Reset()
```

AST · строки 1961–1966

```
1963 Записывает в ID значение INDEX_NONE
1964 Записывает в bUsedThisFrame значение false
1965 Записывает в LastValidPipelineState значение nullptr
```

<a id="sym-1541658"></a>

## FScene::FScene

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2114 · prototype

```
FScene::FScene(UWorld * InWorld,bool bInRequiresHitProxies,bool bInIsEditorScene,bool bCreateFXSystem,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540458)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1541659"></a>

## FScene::~FScene

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2116 · prototype

```
FScene::~FScene()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540460)

<a id="sym-1541660"></a>

## FScene::GetFullWorldName

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2118 · function

```
FString FScene::GetFullWorldName() const
```

AST · строки 2118–2118

```
2118 Возвращает FullWorldName
```

<a id="sym-1541661"></a>

## FScene::ProcessViewChanges

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2140 · prototype

```
FViewSceneChangeSet * FScene::ProcessViewChanges(FRDGBuilder & GraphBuilder,TConstArrayView<FViewInfo * > AllViews)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540690)

Комментарий исходника

```
Determines added & removed view states based on the rendered views passed in & the RemovedViews.
```

<a id="sym-1541662"></a>

## FScene::Update

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2142 · prototype

```
void FScene::Update(FRDGBuilder & GraphBuilder,const FUpdateParameters & Parameters)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540694)

<a id="sym-1541663"></a>

## FScene::AddPrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2145 · prototype

```
void FScene::AddPrimitive(UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540463)

Комментарий исходника

```
FSceneInterface interface.
```

<a id="sym-1541664"></a>

## FScene::RemovePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2146 · prototype

```
void FScene::RemovePrimitive(UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540502)

<a id="sym-1541665"></a>

## FScene::ReleasePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2147 · prototype

```
void FScene::ReleasePrimitive(UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540510)

<a id="sym-1541666"></a>

## FScene::BatchAddPrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2148 · prototype

```
void FScene::BatchAddPrimitives(TArrayView<UPrimitiveComponent * > InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540469)

<a id="sym-1541667"></a>

## FScene::BatchRemovePrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2149 · prototype

```
void FScene::BatchRemovePrimitives(TArrayView<UPrimitiveComponent * > InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540506)

<a id="sym-1541668"></a>

## FScene::BatchReleasePrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2150 · prototype

```
void FScene::BatchReleasePrimitives(TArrayView<UPrimitiveComponent * > InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540514)

<a id="sym-1541669"></a>

## FScene::UpdateAllPrimitiveSceneInfos

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2151 · prototype

```
void FScene::UpdateAllPrimitiveSceneInfos(FRDGBuilder & GraphBuilder,EUpdateAllPrimitiveSceneInfosAsyncOps AsyncOps=EUpdateAllPrimitiveSceneInfosAsyncOps::None)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540688)

<a id="sym-1541670"></a>

## FScene::UpdatePrimitiveTransform

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2152 · prototype

```
void FScene::UpdatePrimitiveTransform(UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540475)

<a id="sym-1541671"></a>

## FScene::UpdatePrimitiveInstances

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2153 · prototype

```
void FScene::UpdatePrimitiveInstances(UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540485)

<a id="sym-1541672"></a>

## FScene::UpdatePrimitiveInstancesFromCompute

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2154 · prototype

```
void FScene::UpdatePrimitiveInstancesFromCompute(FPrimitiveSceneDesc * Primitive,FGPUSceneWriteDelegate && DataWriterGPU)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540486)

<a id="sym-1541673"></a>

## FScene::UpdatePrimitiveOcclusionBoundsSlack

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2155 · prototype

```
void FScene::UpdatePrimitiveOcclusionBoundsSlack(UPrimitiveComponent * Primitive,float NewSlack)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540482)

<a id="sym-1541674"></a>

## FScene::UpdatePrimitiveDrawDistance

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2156 · prototype

```
void FScene::UpdatePrimitiveDrawDistance(UPrimitiveComponent * Primitive,float MinDrawDistance,float MaxDrawDistance,float VirtualTextureMaxDrawDistance)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540483)

<a id="sym-1541675"></a>

## FScene::UpdateInstanceCullDistance

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2157 · prototype

```
void FScene::UpdateInstanceCullDistance(UPrimitiveComponent * Primitive,float StartCullDistance,float EndCullDistance)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540484)

<a id="sym-1541676"></a>

## FScene::UpdatePrimitiveAttachment

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2158 · prototype

```
void FScene::UpdatePrimitiveAttachment(UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540493)

<a id="sym-1541677"></a>

## FScene::UpdateCustomPrimitiveData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2159 · prototype

```
void FScene::UpdateCustomPrimitiveData(UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540494)

<a id="sym-1541678"></a>

## FScene::UpdatePrimitiveDistanceFieldSceneData_GameThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2160 · prototype

```
void FScene::UpdatePrimitiveDistanceFieldSceneData_GameThread(UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540497)

<a id="sym-1541679"></a>

## FScene::GetPrimitiveSceneInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2161 · prototype

```
FPrimitiveSceneInfo * FScene::GetPrimitiveSceneInfo(int32 PrimitiveIndex) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540498)

<a id="sym-1541680"></a>

## FScene::GetPrimitiveSceneInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2162 · prototype

```
FPrimitiveSceneInfo * FScene::GetPrimitiveSceneInfo(FPrimitiveComponentId PrimitiveId) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540499)

<a id="sym-1541681"></a>

## FScene::GetPrimitiveSceneInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2163 · prototype

```
FPrimitiveSceneInfo * FScene::GetPrimitiveSceneInfo(const FPersistentPrimitiveIndex & PersistentPrimitiveIndex) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540500)

<a id="sym-1541682"></a>

## FScene::GetPreviousLocalToWorld

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2164 · prototype

```
bool FScene::GetPreviousLocalToWorld(const FPrimitiveSceneInfo * PrimitiveSceneInfo,FMatrix & OutPreviousLocalToWorld) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540597)

<a id="sym-1541683"></a>

## FScene::AddLight

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2165 · prototype

```
void FScene::AddLight(ULightComponent * Light)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540518)

<a id="sym-1541684"></a>

## FScene::RemoveLight

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2166 · prototype

```
void FScene::RemoveLight(ULightComponent * Light)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540612)

<a id="sym-1541685"></a>

## FScene::AddInvisibleLight

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2167 · prototype

```
void FScene::AddInvisibleLight(ULightComponent * Light)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540521)

<a id="sym-1541686"></a>

## FScene::BatchAddLights

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2168 · prototype

```
void FScene::BatchAddLights(TArrayView<FLightSceneDesc> InLights)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540519)

<a id="sym-1541687"></a>

## FScene::BatchAddInvisibleLights

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2169 · prototype

```
void FScene::BatchAddInvisibleLights(TArrayView<FLightSceneDesc> InLights)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540522)

<a id="sym-1541688"></a>

## FScene::BatchRemoveLights

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2170 · prototype

```
void FScene::BatchRemoveLights(TArrayView<FLightSceneDesc> InLights)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540613)

<a id="sym-1541689"></a>

## FScene::SetSkyLight

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2171 · prototype

```
void FScene::SetSkyLight(FSkyLightSceneProxy * Light)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540524)

<a id="sym-1541690"></a>

## FScene::DisableSkyLight

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2172 · prototype

```
void FScene::DisableSkyLight(FSkyLightSceneProxy * Light)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540526)

<a id="sym-1541691"></a>

## FScene::HasSkyLightRequiringLightingBuild

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2173 · prototype

```
bool FScene::HasSkyLightRequiringLightingBuild() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540528)

<a id="sym-1541692"></a>

## FScene::HasAtmosphereLightRequiringLightingBuild

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2174 · prototype

```
bool FScene::HasAtmosphereLightRequiringLightingBuild() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540529)

<a id="sym-1541693"></a>

## FScene::AddDecal

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2175 · prototype

```
void FScene::AddDecal(UDecalComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540537)

<a id="sym-1541694"></a>

## FScene::RemoveDecal

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2176 · prototype

```
void FScene::RemoveDecal(UDecalComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540539)

<a id="sym-1541695"></a>

## FScene::UpdateDecalTransform

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2177 · prototype

```
void FScene::UpdateDecalTransform(UDecalComponent * Decal)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540541)

<a id="sym-1541696"></a>

## FScene::UpdateDecalFadeOutTime

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2178 · prototype

```
void FScene::UpdateDecalFadeOutTime(UDecalComponent * Decal)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540543)

<a id="sym-1541697"></a>

## FScene::UpdateDecalFadeInTime

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2179 · prototype

```
void FScene::UpdateDecalFadeInTime(UDecalComponent * Decal)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540545)

<a id="sym-1541698"></a>

## FScene::BatchUpdateDecals

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2180 · prototype

```
void FScene::BatchUpdateDecals(TArray<FDeferredDecalUpdateParams> && UpdateParams)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540547)

<a id="sym-1541699"></a>

## FScene::AddReflectionCapture

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2181 · prototype

```
void FScene::AddReflectionCapture(UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540560)

<a id="sym-1541700"></a>

## FScene::RemoveReflectionCapture

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2182 · prototype

```
void FScene::RemoveReflectionCapture(UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540561)

<a id="sym-1541701"></a>

## FScene::ShouldCacheReflectionCaptures

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2183 · function

```
bool FScene::ShouldCacheReflectionCaptures() const
```

AST · строки 2183–2183

```
2183 Возвращает GetShadingPath() == EShadingPath::Mobile || IsForwardShadingEnabled(GetShaderPlatform())
```

<a id="sym-1541702"></a>

## FScene::CreateReflectionCaptureProxy

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2184 · prototype

```
void FScene::CreateReflectionCaptureProxy(UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540556)

<a id="sym-1541703"></a>

## FScene::DestroyReflectionCaptureProxy

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2185 · prototype

```
void FScene::DestroyReflectionCaptureProxy(UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540558)

<a id="sym-1541704"></a>

## FScene::GetReflectionCaptureData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2186 · prototype

```
void FScene::GetReflectionCaptureData(UReflectionCaptureComponent * Component,class FReflectionCaptureData & OutCaptureData)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540121)

<a id="sym-1541705"></a>

## FScene::UpdateReflectionCaptureTransform

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2187 · prototype

```
void FScene::UpdateReflectionCaptureTransform(UReflectionCaptureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540562)

<a id="sym-1541706"></a>

## FScene::ReleaseReflectionCubemap

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2188 · prototype

```
void FScene::ReleaseReflectionCubemap(UReflectionCaptureComponent * CaptureComponent)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540564)

<a id="sym-1541707"></a>

## FScene::AddPlanarReflection

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2189 · prototype

```
void FScene::AddPlanarReflection(class UPlanarReflectionComponent * Component)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537580)

<a id="sym-1541708"></a>

## FScene::RemovePlanarReflection

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2190 · prototype

```
void FScene::RemovePlanarReflection(UPlanarReflectionComponent * Component)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537582)

<a id="sym-1541709"></a>

## FScene::UpdatePlanarReflectionTransform

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2191 · prototype

```
void FScene::UpdatePlanarReflectionTransform(UPlanarReflectionComponent * Component)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537584)

<a id="sym-1541710"></a>

## FScene::UpdateSceneCaptureContents

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2192 · prototype

```
void FScene::UpdateSceneCaptureContents(class USceneCaptureComponent2D * CaptureComponent,ISceneRenderBuilder & SceneRenderBuilder)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540895)

<a id="sym-1541711"></a>

## FScene::UpdateSceneCaptureContents

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2193 · prototype

```
void FScene::UpdateSceneCaptureContents(class USceneCaptureComponentCube * CaptureComponent,ISceneRenderBuilder & SceneRenderBuilder)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540898)

<a id="sym-1541712"></a>

## FScene::UpdatePlanarReflectionContents

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2194 · prototype

```
void FScene::UpdatePlanarReflectionContents(UPlanarReflectionComponent * CaptureComponent,FSceneRenderer & MainSceneRenderer,ISceneRenderBuilder & SceneRenderBuilder)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537576)

<a id="sym-1541713"></a>

## FScene::AllocateReflectionCaptures

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2195 · prototype

```
void FScene::AllocateReflectionCaptures(const TArray<UReflectionCaptureComponent * > & NewCaptures,const TCHAR * CaptureReason,bool bVerifyOnlyCapturing,bool bCapturingForMobile,bool bInsideTick)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540104)

<a id="sym-1541714"></a>

## FScene::ResetReflectionCaptures

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2196 · prototype

```
void FScene::ResetReflectionCaptures(bool bOnlyIfOOM)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540119)

<a id="sym-1541715"></a>

## FScene::UpdateSkyCaptureContents

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2197 · prototype

```
void FScene::UpdateSkyCaptureContents(const USkyLightComponent * CaptureComponent,bool bCaptureEmissiveOnly,UTextureCube * SourceCubemap,FTexture * OutProcessedTexture,float & OutAverageBrightness,FSHVectorRGB3 & OutIrradianceEnvironmentMap,TArray<FFloat16Color> * OutRadianceMap,FLinearColor * SpecifiedCubemapColorScale)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540146)

<a id="sym-1541716"></a>

## FScene::AllocateAndCaptureFrameSkyEnvMap

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2198 · prototype

```
void FScene::AllocateAndCaptureFrameSkyEnvMap(FRDGBuilder & GraphBuilder,FSceneRenderer & SceneRenderer,FViewInfo & MainView,bool bShouldRenderSkyAtmosphere,bool bShouldRenderVolumetricCloud,FInstanceCullingManager & InstanceCullingManager,FRDGExternalAccessQueue & ExternalAccessQueue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1541717"></a>

## FScene::ValidateSkyLightRealTimeCapture

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2199 · prototype

```
void FScene::ValidateSkyLightRealTimeCapture(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureRef SceneColorTexture)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540198)

<a id="sym-1541718"></a>

## FScene::ProcessAndRenderIlluminanceMeter

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2200 · prototype

```
void FScene::ProcessAndRenderIlluminanceMeter(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> Views,FRDGTextureRef SceneColorTexture)
```

[Разбор связанной реализации](symbols-1532.md#sym-1531868)

<a id="sym-1541719"></a>

## FScene::AddPrecomputedLightVolume

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2201 · prototype

```
void FScene::AddPrecomputedLightVolume(const class FPrecomputedLightVolume * Volume)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540569)

<a id="sym-1541720"></a>

## FScene::RemovePrecomputedLightVolume

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2202 · prototype

```
void FScene::RemovePrecomputedLightVolume(const class FPrecomputedLightVolume * Volume)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540571)

<a id="sym-1541721"></a>

## FScene::HasPrecomputedVolumetricLightmap_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2203 · prototype

```
bool FScene::HasPrecomputedVolumetricLightmap_RenderThread() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540577)

<a id="sym-1541722"></a>

## FScene::AddPrecomputedVolumetricLightmap

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2204 · prototype

```
void FScene::AddPrecomputedVolumetricLightmap(const class FPrecomputedVolumetricLightmap * Volume,bool bIsPersistentLevel)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540578)

<a id="sym-1541723"></a>

## FScene::RemovePrecomputedVolumetricLightmap

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2205 · prototype

```
void FScene::RemovePrecomputedVolumetricLightmap(const class FPrecomputedVolumetricLightmap * Volume)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540580)

<a id="sym-1541724"></a>

## FScene::AddRuntimeVirtualTexture

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2206 · prototype

```
void FScene::AddRuntimeVirtualTexture(class URuntimeVirtualTextureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540583)

<a id="sym-1541725"></a>

## FScene::RemoveRuntimeVirtualTexture

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2207 · prototype

```
void FScene::RemoveRuntimeVirtualTexture(class URuntimeVirtualTextureComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540586)

<a id="sym-1541726"></a>

## FScene::GetRuntimeVirtualTextureHidePrimitiveMask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2208 · prototype

```
void FScene::GetRuntimeVirtualTextureHidePrimitiveMask(uint8 & bHideMaskEditor,uint8 & bHideMaskGame) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540588)

<a id="sym-1541727"></a>

## FScene::InvalidateRuntimeVirtualTexture

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2209 · prototype

```
void FScene::InvalidateRuntimeVirtualTexture(class URuntimeVirtualTextureComponent * Component,FBoxSphereBounds const & WorldBounds,EVTInvalidatePriority InvalidatePriority)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540589)

<a id="sym-1541728"></a>

## FScene::RequestPreloadRuntimeVirtualTexture

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2210 · prototype

```
void FScene::RequestPreloadRuntimeVirtualTexture(class URuntimeVirtualTextureComponent * Component,FBoxSphereBounds const & WorldBounds,int32 Level)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540592)

<a id="sym-1541729"></a>

## FScene::InvalidatePathTracedOutput

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2211 · prototype

```
void FScene::InvalidatePathTracedOutput(PathTracing::EInvalidateReason InvalidateReason=PathTracing::EInvalidateReason::Uncategorized)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540594)

<a id="sym-1541730"></a>

## FScene::InvalidateLumenSurfaceCache_GameThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2212 · prototype

```
void FScene::InvalidateLumenSurfaceCache_GameThread(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540595)

<a id="sym-1541731"></a>

## FScene::GetPrimitiveUniformShaderParameters_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2213 · prototype

```
void FScene::GetPrimitiveUniformShaderParameters_RenderThread(const FPrimitiveSceneInfo * PrimitiveSceneInfo,bool & bHasPrecomputedVolumetricLightmap,FMatrix & PreviousLocalToWorld,int32 & SingleCaptureIndex,bool & bOutputVelocity) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540599)

<a id="sym-1541732"></a>

## FScene::BuildPrimitiveUniformShaderParameters_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2214 · prototype

```
void FScene::BuildPrimitiveUniformShaderParameters_RenderThread(const FPrimitiveSceneInfo * PrimitiveSceneInfo,FPrimitiveUniformShaderParametersBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540600)

<a id="sym-1541733"></a>

## FScene::UpdateLightTransform

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2215 · prototype

```
void FScene::UpdateLightTransform(ULightComponent * Light)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540607)

<a id="sym-1541734"></a>

## FScene::UpdateLightColorAndBrightness

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2216 · prototype

```
void FScene::UpdateLightColorAndBrightness(ULightComponent * Light)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540608)

<a id="sym-1541735"></a>

## FScene::UpdateLightProxy

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2217 · prototype

```
void FScene::UpdateLightProxy(ULightComponent * Light,TFunction<void (FLightSceneProxy *)> && Func)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540609)

<a id="sym-1541736"></a>

## FScene::AddExponentialHeightFog

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2218 · prototype

```
void FScene::AddExponentialHeightFog(uint64 Id,const FExponentialHeightFogDynamicState & State)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540615)

<a id="sym-1541737"></a>

## FScene::RemoveExponentialHeightFog

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2219 · prototype

```
void FScene::RemoveExponentialHeightFog(uint64 Id)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540617)

<a id="sym-1541738"></a>

## FScene::HasAnyExponentialHeightFog

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2220 · prototype

```
bool FScene::HasAnyExponentialHeightFog() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540619)

<a id="sym-1541739"></a>

## FScene::AddHairStrands

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2222 · prototype

```
void FScene::AddHairStrands(FHairStrandsInstance * Proxy)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540549)

<a id="sym-1541740"></a>

## FScene::RemoveHairStrands

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2223 · prototype

```
void FScene::RemoveHairStrands(FHairStrandsInstance * Proxy)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540550)

<a id="sym-1541741"></a>

## FScene::GetLightIESAtlasSlot

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2225 · prototype

```
void FScene::GetLightIESAtlasSlot(const FLightSceneProxy * Proxy,FLightRenderParameters * Out)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540554)

<a id="sym-1541742"></a>

## FScene::GetRectLightAtlasSlot

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2226 · prototype

```
void FScene::GetRectLightAtlasSlot(const FRectLightSceneProxy * Proxy,FLightRenderParameters * Out)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540555)

<a id="sym-1541743"></a>

## FScene::AddLocalFogVolume

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2228 · prototype

```
void FScene::AddLocalFogVolume(class FLocalFogVolumeSceneProxy * FogProxy)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532779)

<a id="sym-1541744"></a>

## FScene::RemoveLocalFogVolume

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2229 · prototype

```
void FScene::RemoveLocalFogVolume(class FLocalFogVolumeSceneProxy * FogProxy)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532781)

<a id="sym-1541745"></a>

## FScene::HasAnyLocalFogVolume

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2230 · prototype

```
bool FScene::HasAnyLocalFogVolume() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532783)

<a id="sym-1541746"></a>

## FScene::AddSkyAtmosphere

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2232 · prototype

```
void FScene::AddSkyAtmosphere(FSkyAtmosphereSceneProxy * SkyAtmosphereSceneProxy,bool bStaticLightingBuilt)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544824)

<a id="sym-1541747"></a>

## FScene::RemoveSkyAtmosphere

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2233 · prototype

```
void FScene::RemoveSkyAtmosphere(FSkyAtmosphereSceneProxy * SkyAtmosphereSceneProxy)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544826)

<a id="sym-1541748"></a>

## FScene::GetSkyAtmosphereSceneInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2234 · function

```
FSkyAtmosphereRenderSceneInfo * FScene::GetSkyAtmosphereSceneInfo()
```

AST · строки 2234–2234

```
2234 Возвращает SkyAtmosphere
```

<a id="sym-1541749"></a>

## FScene::GetSkyAtmosphereSceneInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2235 · function

```
const FSkyAtmosphereRenderSceneInfo * FScene::GetSkyAtmosphereSceneInfo() const
```

AST · строки 2235–2235

```
2235 Возвращает SkyAtmosphere
```

<a id="sym-1541750"></a>

## FScene::GetCachedTransmittanceAndMultiScatteringLUTsVersion

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2237 · function

```
uint32 FScene::GetCachedTransmittanceAndMultiScatteringLUTsVersion() const
```

AST · строки 2237–2240

```
2239 Возвращает CachedTransmittanceAndMultiScatteringLUTsVersion
```

<a id="sym-1541751"></a>

## FScene::SetCachedTransmittanceAndMultiScatteringLUTsVersion

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2241 · function

```
void FScene::SetCachedTransmittanceAndMultiScatteringLUTsVersion(uint32 NewTransmittanceAndMultiScatteringLUTsVersion)
```

Выполняет присваивание CachedTransmittanceAndMultiScatteringLUTsVersion из NewTransmittanceAndMultiScatteringLUTsVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2241–2244

```
2243 Записывает в CachedTransmittanceAndMultiScatteringLUTsVersion значение NewTransmittanceAndMultiScatteringLUTsVersion
```

<a id="sym-1541752"></a>

## FScene::AddSparseVolumeTextureViewer

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2246 · prototype

```
void FScene::AddSparseVolumeTextureViewer(FSparseVolumeTextureViewerSceneProxy * SVTV)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544981)

<a id="sym-1541753"></a>

## FScene::RemoveSparseVolumeTextureViewer

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2247 · prototype

```
void FScene::RemoveSparseVolumeTextureViewer(FSparseVolumeTextureViewerSceneProxy * SVTV)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544983)

<a id="sym-1541754"></a>

## FScene::GetAnimBankTransformProvider

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2249 · prototype

```
IAnimBankTransformProvider * FScene::GetAnimBankTransformProvider()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540551)

<a id="sym-1541755"></a>

## FScene::GetAnimRuntimeTransformProvider

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2250 · prototype

```
IAnimRuntimeTransformProvider * FScene::GetAnimRuntimeTransformProvider()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540552)

<a id="sym-1541756"></a>

## FScene::GetAnimSequenceTransformProvider

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2251 · prototype

```
IAnimSequenceTransformProvider * FScene::GetAnimSequenceTransformProvider()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540553)

<a id="sym-1541757"></a>

## FScene::SetPhysicsField

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2253 · prototype

```
void FScene::SetPhysicsField(class FPhysicsFieldSceneProxy * PhysicsFieldSceneProxy)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540531)

<a id="sym-1541758"></a>

## FScene::ResetPhysicsField

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2254 · prototype

```
void FScene::ResetPhysicsField()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540534)

<a id="sym-1541759"></a>

## FScene::ShowPhysicsField

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2255 · prototype

```
void FScene::ShowPhysicsField()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540533)

<a id="sym-1541760"></a>

## FScene::UpdatePhysicsField

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2256 · prototype

```
void FScene::UpdatePhysicsField(FRDGBuilder & GraphBuilder,FViewInfo & View)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540536)

<a id="sym-1541761"></a>

## FScene::AddVolumetricCloud

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2258 · prototype

```
void FScene::AddVolumetricCloud(FVolumetricCloudSceneProxy * VolumetricCloudSceneProxy)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547749)

<a id="sym-1541762"></a>

## FScene::RemoveVolumetricCloud

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2259 · prototype

```
void FScene::RemoveVolumetricCloud(FVolumetricCloudSceneProxy * VolumetricCloudSceneProxy)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547751)

<a id="sym-1541763"></a>

## FScene::GetVolumetricCloudSceneInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2260 · function

```
FVolumetricCloudRenderSceneInfo * FScene::GetVolumetricCloudSceneInfo()
```

AST · строки 2260–2260

```
2260 Возвращает VolumetricCloud
```

<a id="sym-1541764"></a>

## FScene::GetVolumetricCloudSceneInfo

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2261 · function

```
const FVolumetricCloudRenderSceneInfo * FScene::GetVolumetricCloudSceneInfo() const
```

AST · строки 2261–2261

```
2261 Возвращает VolumetricCloud
```

<a id="sym-1541765"></a>

## FScene::AddWindSource

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2263 · prototype

```
void FScene::AddWindSource(UWindDirectionalSourceComponent * WindComponent)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540620)

<a id="sym-1541766"></a>

## FScene::RemoveWindSource

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2264 · prototype

```
void FScene::RemoveWindSource(UWindDirectionalSourceComponent * WindComponent)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540622)

<a id="sym-1541767"></a>

## FScene::UpdateWindSource

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2265 · prototype

```
void FScene::UpdateWindSource(UWindDirectionalSourceComponent * WindComponent)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540624)

<a id="sym-1541768"></a>

## FScene::GetWindSources_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2266 · prototype

```
const TArray<FWindSourceSceneProxy * > & FScene::GetWindSources_RenderThread() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540627)

<a id="sym-1541769"></a>

## FScene::GetWindParameters

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2267 · prototype

```
void FScene::GetWindParameters(const FVector & Position,FVector & OutDirection,float & OutSpeed,float & OutMinGustAmt,float & OutMaxGustAmt) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540628)

<a id="sym-1541770"></a>

## FScene::GetWindParameters_GameThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2268 · prototype

```
void FScene::GetWindParameters_GameThread(const FVector & Position,FVector & OutDirection,float & OutSpeed,float & OutMinGustAmt,float & OutMaxGustAmt) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540629)

<a id="sym-1541771"></a>

## FScene::GetDirectionalWindParameters

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2269 · prototype

```
void FScene::GetDirectionalWindParameters(FVector & OutDirection,float & OutSpeed,float & OutMinGustAmt,float & OutMaxGustAmt) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540630)

<a id="sym-1541772"></a>

## FScene::AddSpeedTreeWind

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2270 · prototype

```
void FScene::AddSpeedTreeWind(FVertexFactory * VertexFactory,const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540631)

<a id="sym-1541773"></a>

## FScene::RemoveSpeedTreeWind_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2271 · prototype

```
void FScene::RemoveSpeedTreeWind_RenderThread(FVertexFactory * VertexFactory,const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540633)

<a id="sym-1541774"></a>

## FScene::UpdateSpeedTreeWind

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2272 · prototype

```
void FScene::UpdateSpeedTreeWind(double CurrentTime)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540634)

<a id="sym-1541775"></a>

## FScene::GetSpeedTreeUniformBuffer

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2273 · prototype

```
FRHIUniformBuffer * FScene::GetSpeedTreeUniformBuffer(const FVertexFactory * VertexFactory) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540636)

<a id="sym-1541776"></a>

## FScene::DumpUnbuiltLightInteractions

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2274 · prototype

```
void FScene::DumpUnbuiltLightInteractions(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540658)

<a id="sym-1541777"></a>

## FScene::UpdateParameterCollections

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2275 · prototype

```
void FScene::UpdateParameterCollections(const TArray<FMaterialParameterCollectionInstanceResource * > & InParameterCollections)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540438)

<a id="sym-1541778"></a>

## FScene::RequestGPUSceneUpdate

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2277 · prototype

```
bool FScene::RequestGPUSceneUpdate(FPrimitiveSceneInfo & PrimitiveSceneInfo,EPrimitiveDirtyState PrimitiveDirtyState)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540440)

<a id="sym-1541779"></a>

## FScene::RequestUniformBufferUpdate

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2278 · prototype

```
bool FScene::RequestUniformBufferUpdate(FPrimitiveSceneInfo & PrimitiveSceneInfo)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540441)

<a id="sym-1541780"></a>

## FScene::RefreshNaniteRasterBins

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2280 · prototype

```
void FScene::RefreshNaniteRasterBins(FPrimitiveSceneInfo & PrimitiveSceneInfo)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540442)

<a id="sym-1541781"></a>

## FScene::ReloadNaniteFixedFunctionBins

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2281 · prototype

```
void FScene::ReloadNaniteFixedFunctionBins()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540443)

<a id="sym-1541782"></a>

## FScene::GetVirtualShadowMapCache

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2283 · prototype

```
FVirtualShadowMapArrayCacheManager * FScene::GetVirtualShadowMapCache()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540829)

<a id="sym-1541783"></a>

## FScene::FindLumenSceneData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2285 · prototype

```
FLumenSceneData * FScene::FindLumenSceneData(uint32 ViewKey,uint32 GPUIndex) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540436)

<a id="sym-1541784"></a>

## FScene::GetShareOriginViewKey

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2286 · prototype

```
uint32 FScene::GetShareOriginViewKey(const FSceneViewState & View)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540437)

<a id="sym-1541785"></a>

## FScene::GetLumenSceneData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2287 · function

```
FLumenSceneData * FScene::GetLumenSceneData(const FViewInfo & View) const
```

AST · строки 2287–2297

```
2289 Если (View.ViewLumenSceneData)
2291   Возвращает View.ViewLumenSceneData
2293 Иначе
2295   Возвращает FindLumenSceneData(View.ViewState ? GetShareOriginViewKey(*View.ViewState) : 0, View.GPUMask.GetFirstIndex())
```

<a id="sym-1541786"></a>

## FScene::GetLumenSceneData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2298 · function

```
FLumenSceneData * FScene::GetLumenSceneData(const FSceneView & View) const
```

AST · строки 2298–2309

```
2301 Если (View.bIsViewInfo)
2303   Возвращает GetLumenSceneData((const FViewInfo&)View)
2305 Иначе
2307   Возвращает FindLumenSceneData(View.State ? GetShareOriginViewKey(*(const FSceneViewState*)View.State) : 0, View.GPUMask.GetFirstIndex())
```

<a id="sym-1541787"></a>

## FScene::AddPrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2311 · prototype

```
void FScene::AddPrimitive(FPrimitiveSceneDesc * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540464)

<a id="sym-1541788"></a>

## FScene::RemovePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2312 · prototype

```
void FScene::RemovePrimitive(FPrimitiveSceneDesc * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540503)

<a id="sym-1541789"></a>

## FScene::ReleasePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2313 · prototype

```
void FScene::ReleasePrimitive(FPrimitiveSceneDesc * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540511)

<a id="sym-1541790"></a>

## FScene::UpdatePrimitiveTransform

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2314 · prototype

```
void FScene::UpdatePrimitiveTransform(FPrimitiveSceneDesc * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540476)

<a id="sym-1541791"></a>

## FScene::BatchAddPrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2316 · prototype

```
void FScene::BatchAddPrimitives(TArrayView<FPrimitiveSceneDesc * > InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540470)

<a id="sym-1541792"></a>

## FScene::BatchRemovePrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2317 · prototype

```
void FScene::BatchRemovePrimitives(TArrayView<FPrimitiveSceneDesc * > InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540507)

<a id="sym-1541793"></a>

## FScene::BatchReleasePrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2318 · prototype

```
void FScene::BatchReleasePrimitives(TArrayView<FPrimitiveSceneDesc * > InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540515)

<a id="sym-1541794"></a>

## FScene::BatchRemovePrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2320 · prototype

```
void FScene::BatchRemovePrimitives(TArray<FPrimitiveSceneProxy * > && InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540508)

<a id="sym-1541795"></a>

## FScene::UpdateCustomPrimitiveData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2322 · prototype

```
void FScene::UpdateCustomPrimitiveData(FPrimitiveSceneDesc * Primitive,const FCustomPrimitiveData & CustomPrimitiveData)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540495)

<a id="sym-1541796"></a>

## FScene::UpdatePrimitiveInstances

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2324 · prototype

```
void FScene::UpdatePrimitiveInstances(FPrimitiveSceneDesc * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540489)

<a id="sym-1541797"></a>

## FScene::HasSkyAtmosphere

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2326 · function

```
bool FScene::HasSkyAtmosphere() const
```

AST · строки 2326–2329

```
2328 Возвращает (SkyAtmosphere != nullptr)
```

<a id="sym-1541798"></a>

## FScene::HasVolumetricCloud

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2330 · function

```
bool FScene::HasVolumetricCloud() const
```

AST · строки 2330–2333

```
2332 Возвращает (VolumetricCloud != nullptr)
```

<a id="sym-1541799"></a>

## FScene::IsSecondAtmosphereLightEnabled

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2335 · function

```
bool FScene::IsSecondAtmosphereLightEnabled()
```

AST · строки 2335–2340

```
2339 Возвращает AtmosphereLights[1] != nullptr
```

<a id="sym-1541800"></a>

## FScene::IsSecondAtmosphereLightEnabledForCloud

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2342 · function

```
bool FScene::IsSecondAtmosphereLightEnabledForCloud()
```

AST · строки 2342–2360

```
2344 Если (IsSecondAtmosphereLightEnabled())
2347   Объявляет — FLightSceneInfo* AtmosphericLight1Info = AtmosphereLights[1];
2348   Объявляет — FLightSceneProxy* AtmosphericLight1 = AtmosphericLight1Info ? AtmosphericLight1Info->Proxy : nullptr;
2349   Если (AtmosphericLight1)
2351     Объявляет — FLinearColor ColorScale = AtmosphericLight1->GetCloudScatteredLuminanceScale();
2352     Если (ColorScale.R <= 0.0f && ColorScale.G <= 0.0f && ColorScale.B <= 0.0f)
2354       Возвращает false
2356     Возвращает true
2359 Возвращает false
```

<a id="sym-1541801"></a>

## FScene::ResetAtmosphereLightsProperties

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2363 · prototype

```
void FScene::ResetAtmosphereLightsProperties()
```

[Разбор связанной реализации](symbols-1545.md#sym-1544828)

Комментарий исходника

```
Reset all the light to default state "not being affected by atmosphere". Should only be called from render side.
```

<a id="sym-1541802"></a>

## FScene::GetRelevantLights

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2371 · prototype

```
void FScene::GetRelevantLights(UPrimitiveComponent * Primitive,TArray<const ULightComponent * > * RelevantLights) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540640)

Комментарий исходника

```
Retrieves the lights interacting with the passed in primitive and adds them to the out array.

@param	Primitive				Primitive to retrieve interacting lights for
@param	RelevantLights	[out]	Array of lights interacting with primitive
```

<a id="sym-1541803"></a>

## FScene::GetRelevantLightCount

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2374 · prototype

```
int32 FScene::GetRelevantLightCount(UPrimitiveComponent * Primitive) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540642)

Комментарий исходника

```
Retrieves the number of lights interacting with the passed in primitive.
```

<a id="sym-1541804"></a>

## FScene::SetPrecomputedVisibility

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2377 · prototype

```
void FScene::SetPrecomputedVisibility(const FPrecomputedVisibilityHandler * InPrecomputedVisibilityHandler)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540644)

Комментарий исходника

```
Sets the precomputed visibility handler for the scene, or NULL to clear the current one.
```

<a id="sym-1541805"></a>

## FScene::UpdateCachedRenderStates

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2380 · prototype

```
void FScene::UpdateCachedRenderStates(FPrimitiveSceneProxy * SceneProxy)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540646)

Комментарий исходника

```
Update render states that possibly cached inside renderer, like mesh draw commands. More lightweight than re-registering the scene proxy.
```

<a id="sym-1541806"></a>

## FScene::UpdatePrimitiveSelectedState_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2383 · prototype

```
void FScene::UpdatePrimitiveSelectedState_RenderThread(const FPrimitiveSceneInfo * PrimitiveSceneInfo,bool bIsSelected)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540491)

Комментарий исходника

```
Updates PrimitivesSelected array for this PrimitiveSceneInfo
```

<a id="sym-1541807"></a>

## FScene::UpdatePrimitiveVelocityState_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2384 · prototype

```
void FScene::UpdatePrimitiveVelocityState_RenderThread(FPrimitiveSceneInfo * PrimitiveSceneInfo,bool bIsBeingMoved)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540673)

<a id="sym-1541808"></a>

## FScene::UpdateEarlyZPassMode

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2386 · prototype

```
void FScene::UpdateEarlyZPassMode()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540655)

<a id="sym-1541809"></a>

## FScene::Release

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2388 · prototype

```
void FScene::Release()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540652)

<a id="sym-1541810"></a>

## FScene::GetWorld

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2389 · function

```
UWorld * FScene::GetWorld() const
```

AST · строки 2389–2389

```
2389 Возвращает World
```

<a id="sym-1541811"></a>

## FScene::FindClosestReflectionCapture

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2392 · prototype

```
const FReflectionCaptureProxy * FScene::FindClosestReflectionCapture(FVector Position) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540566)

Комментарий исходника

```
Finds the closest reflection capture to a point in space, accounting influence radius
```

<a id="sym-1541812"></a>

## FScene::FindClosestPlanarReflection

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2394 · prototype

```
const class FPlanarReflectionSceneProxy * FScene::FindClosestPlanarReflection(const FBoxSphereBounds & Bounds) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540567)

<a id="sym-1541813"></a>

## FScene::GetForwardPassGlobalPlanarReflection

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2396 · prototype

```
const class FPlanarReflectionSceneProxy * FScene::GetForwardPassGlobalPlanarReflection() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540568)

<a id="sym-1541814"></a>

## FScene::GetDefaultBasePassDepthStencilAccess

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2401 · prototype

```
FExclusiveDepthStencil::Type FScene::GetDefaultBasePassDepthStencilAccess(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540656)

Комментарий исходника

```
Get the default base pass depth stencil access
```

<a id="sym-1541815"></a>

## FScene::GetEarlyZPassMode

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2406 · prototype

```
void FScene::GetEarlyZPassMode(ERHIFeatureLevel::Type InFeatureLevel,EDepthDrawingMode & OutZPassMode,bool & bOutEarlyZPassMovable)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540657)

Комментарий исходника

```
Get the default base pass depth stencil access
```

<a id="sym-1541816"></a>

## FScene::RequiresHitProxies

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2411 · prototype

```
bool FScene::RequiresHitProxies() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540651)

Комментарий исходника

```
@return		true if hit proxies should be rendered in this scene.
```

<a id="sym-1541817"></a>

## FScene::GetSizeBytes

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2413 · prototype

```
SIZE_T FScene::GetSizeBytes() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540444)

<a id="sym-1541818"></a>

## FScene::GetRenderScene

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2418 · function

```
FScene * FScene::GetRenderScene()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2418–2418

```
2418 Возвращает this
```

<a id="sym-1541819"></a>

## FScene::GetRenderScene

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2419 · function

```
const FScene * FScene::GetRenderScene() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2419–2419

```
2419 Возвращает this
```

<a id="sym-1541820"></a>

## FScene::OnWorldCleanup

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2421 · prototype

```
void FScene::OnWorldCleanup()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540445)

<a id="sym-1541821"></a>

## FScene::UpdateSceneSettings

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2424 · prototype

```
void FScene::UpdateSceneSettings(AWorldSettings * WorldSettings)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540432)

<a id="sym-1541822"></a>

## FScene::GetGPUSkinCache

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2426 · function

```
class:FGPUSkinCache * FScene::GetGPUSkinCache()
```

AST · строки 2426–2429

```
2428 Возвращает GPUSkinCache
```

<a id="sym-1541823"></a>

## FScene::GetSkeletalMeshUpdater

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2431 · function

```
class:FSkeletalMeshUpdater * FScene::GetSkeletalMeshUpdater()
```

AST · строки 2431–2434

```
2433 Возвращает SkeletalMeshUpdater
```

<a id="sym-1541824"></a>

## FScene::GetComputeTaskWorkers

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2436 · function

```
void FScene::GetComputeTaskWorkers(TArray<class IComputeTaskWorker * > & OutWorkers) const
```

Выполняет присваивание OutWorkers из ComputeTaskWorkers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2436–2439

```
2438 Записывает в OutWorkers значение ComputeTaskWorkers
```

<a id="sym-1541825"></a>

## FScene::UpdateCachedRayTracingState

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2442 · prototype

```
void FScene::UpdateCachedRayTracingState(class FPrimitiveSceneProxy * SceneProxy,EPrimitiveDirtyRayTracingState PrimitiveDirtyState)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540647)

<a id="sym-1541826"></a>

## FScene::GetRayTracingDynamicGeometryUpdateManager

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2445 · function

```
FRayTracingDynamicGeometryUpdateManager * FScene::GetRayTracingDynamicGeometryUpdateManager()
```

AST · строки 2445–2448

```
2447 Возвращает RayTracingDynamicGeometryUpdateManager
```

<a id="sym-1541827"></a>

## FScene::SetFXSystem

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2454 · prototype

```
void FScene::SetFXSystem(class FFXSystemInterface * InFXSystem)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540434)

Комментарий исходника

```
Sets the FX system associated with the scene.
```

<a id="sym-1541828"></a>

## FScene::GetFXSystem

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2459 · prototype

```
class:FFXSystemInterface * FScene::GetFXSystem()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540435)

Комментарий исходника

```
Get the FX system associated with the scene.
```

<a id="sym-1541829"></a>

## FScene::Export

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2466 · prototype

```
void FScene::Export(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540659)

Комментарий исходника

```
Exports the scene.

@param	Ar		The Archive used for exporting.
```

<a id="sym-1541830"></a>

## FScene::GetParameterCollectionBuffer

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2468 · function

```
FRHIUniformBuffer * FScene::GetParameterCollectionBuffer(const FGuid & InId) const
```

AST · строки 2468–2478

```
2470 Объявляет — const FUniformBufferRHIRef* ExistingUniformBuffer = ParameterCollections.Find(InId);
2472 Если (ExistingUniformBuffer)
2474   Возвращает *ExistingUniformBuffer
2477 Возвращает nullptr
```

<a id="sym-1541831"></a>

## FScene::ApplyWorldOffset

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2480 · prototype

```
void FScene::ApplyWorldOffset(const FVector & InOffset)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540660)

<a id="sym-1541832"></a>

## FScene::OnLevelAddedToWorld

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2482 · prototype

```
void FScene::OnLevelAddedToWorld(const FName & InLevelName,UWorld * InWorld,bool bIsLightingScenario)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540663)

<a id="sym-1541833"></a>

## FScene::OnLevelRemovedFromWorld

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2483 · prototype

```
void FScene::OnLevelRemovedFromWorld(const FName & LevelRemovedName,UWorld * InWorld,bool bIsLightingScenario)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540665)

<a id="sym-1541834"></a>

## FScene::HasAnyLights

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2485 · function

```
bool FScene::HasAnyLights() const
```

AST · строки 2485–2489

```
2487 Вызывает check(IsInGameThread())
2488 Возвращает NumVisibleLights_AnyThread > 0 || NumEnabledSkylights_GameThread > 0
```

<a id="sym-1541835"></a>

## FScene::IsEditorScene

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2491 · function

```
bool FScene::IsEditorScene() const
```

AST · строки 2491–2491

```
2491 Возвращает bIsEditorScene
```

<a id="sym-1541836"></a>

## FScene::ShouldRenderSkylightInBasePass

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2493 · prototype

```
bool FScene::ShouldRenderSkylightInBasePass(bool bIsTranslucent) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540710)

<a id="sym-1541837"></a>

## FScene::GetPrimitiveSceneProxies

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2495 · function

```
TConstArrayView<FPrimitiveSceneProxy * > FScene::GetPrimitiveSceneProxies() const
```

AST · строки 2495–2498

```
2497 Возвращает PrimitiveSceneProxies
```

<a id="sym-1541838"></a>

## FScene::GetScenePrimitiveComponentIds

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2500 · function

```
TConstArrayView<FPrimitiveComponentId> FScene::GetScenePrimitiveComponentIds() const
```

AST · строки 2500–2503

```
2502 Возвращает PrimitiveComponentIds
```

<a id="sym-1541839"></a>

## FScene::FlushDirtyRuntimeVirtualTextures

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2506 · prototype

```
void FScene::FlushDirtyRuntimeVirtualTextures()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540591)

Комментарий исходника

```
Flush any dirty runtime virtual texture pages
```

<a id="sym-1541840"></a>

## FScene::InitializePixelInspector

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2509 · prototype

```
bool FScene::InitializePixelInspector(FRenderTarget * BufferFinalColor,FRenderTarget * BufferSceneColor,FRenderTarget * BufferDepth,FRenderTarget * BufferHDR,FRenderTarget * BufferA,FRenderTarget * BufferBCDEF,int32 BufferIndex)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540669)

<a id="sym-1541841"></a>

## FScene::AddPixelInspectorRequest

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2511 · prototype

```
bool FScene::AddPixelInspectorRequest(FPixelInspectorRequest * PixelInspectorRequest)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540670)

<a id="sym-1541842"></a>

## FScene::StartFrame

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2514 · function

```
void FScene::StartFrame()
```

Передаёт управление VelocityData.StartFrame с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 2514–2517

```
2516 Вызывает VelocityData.StartFrame(this)
```

<a id="sym-1541843"></a>

## FScene::EndFrame

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2519 · prototype

```
void FScene::EndFrame(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540650)

<a id="sym-1541844"></a>

## FScene::GetFrameNumber

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2525 · prototype

```
uint32 FScene::GetFrameNumber() const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540824)

Комментарий исходника

```
Returns the current "FrameNumber" where frame corresponds to how many times FRendererModule::BeginRenderingViewFamilies has been called.
Thread safe, and returns a different copy for game/render thread. GetFrameNumberRenderThread can only be called from the render thread.
```

<a id="sym-1541845"></a>

## FScene::GetFrameNumberRenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2526 · function

```
uint32 FScene::GetFrameNumberRenderThread() const
```

AST · строки 2526–2526

```
2526 Возвращает SceneFrameNumberRenderThread
```

<a id="sym-1541846"></a>

## FScene::IncrementFrameNumber

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2528 · prototype

```
void FScene::IncrementFrameNumber()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540825)

<a id="sym-1541847"></a>

## FScene::DumpMeshDrawCommandMemoryStats

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2530 · prototype

```
void FScene::DumpMeshDrawCommandMemoryStats()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540449)

<a id="sym-1541848"></a>

## FScene::GetMaxPersistentPrimitiveIndex

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2536 · function

```
int32 FScene::GetMaxPersistentPrimitiveIndex() const
```

Возвращает результат PersistentPrimitiveIdAllocator.GetMaxSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2536–2536

```
2536 Возвращает PersistentPrimitiveIdAllocator.GetMaxSize()
```

<a id="sym-1541849"></a>

## FScene::GetPrimitiveIndex

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2538 · function

```
int32 FScene::GetPrimitiveIndex(const FPersistentPrimitiveIndex & PersistentPrimitiveIndex) const
```

AST · строки 2538–2545

```
2540 Если (PersistentPrimitiveIndex.IsValid() && PersistentPrimitiveIndex.Index < PersistentPrimitiveIdToIndexMap.Num())
2542   Возвращает PersistentPrimitiveIdToIndexMap[PersistentPrimitiveIndex.Index]
2544 Возвращает INDEX_NONE
```

<a id="sym-1541850"></a>

## FScene::GetForceNoPrecomputedLighting

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2547 · function

```
bool FScene::GetForceNoPrecomputedLighting() const
```

AST · строки 2547–2550

```
2549 Возвращает bForceNoPrecomputedLighting
```

<a id="sym-1541851"></a>

## FScene::GetLumenSceneDataIterator

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2552 · function

```
FLumenSceneDataIterator FScene::GetLumenSceneDataIterator() const
```

Возвращает результат FLumenSceneDataIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2552–2555

```
2554 Возвращает FLumenSceneDataIterator(this)
```

<a id="sym-1541852"></a>

## FScene::WaitForCreateLightPrimitiveInteractionsTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2557 · function

```
void FScene::WaitForCreateLightPrimitiveInteractionsTask()
```

AST · строки 2557–2561

```
2559 Вызывает CSV_SCOPED_SET_WAIT_STAT(LightPrimitiveInteractions)
2560 Вызывает CreateLightPrimitiveInteractionsTask.Wait()
```

<a id="sym-1541853"></a>

## FScene::GetCreateLightPrimitiveInteractionsTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2563 · function

```
const UE::Tasks::FTask & FScene::GetCreateLightPrimitiveInteractionsTask() const
```

Границы Ctags · строки 2563–2566

```
2565 Возвращает CreateLightPrimitiveInteractionsTask
```

<a id="sym-1541854"></a>

## FScene::GetGPUSkinUpdateTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2568 · function

```
const UE::Tasks::FTask & FScene::GetGPUSkinUpdateTask() const
```

Границы Ctags · строки 2568–2571

```
2570 Возвращает GPUSkinUpdateTask
```

<a id="sym-1541855"></a>

## FScene::GetGPUSkinCacheTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2573 · function

```
const UE::Tasks::FTask & FScene::GetGPUSkinCacheTask() const
```

Границы Ctags · строки 2573–2576

```
2575 Возвращает GPUSkinCacheTask
```

<a id="sym-1541856"></a>

## FScene::AddGPUSkinCacheAsyncComputeWait

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2578 · prototype

```
void FScene::AddGPUSkinCacheAsyncComputeWait(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540711)

<a id="sym-1541857"></a>

## FScene::WaitForCacheMeshDrawCommandsTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2580 · function

```
void FScene::WaitForCacheMeshDrawCommandsTask()
```

AST · строки 2580–2584

```
2582 Вызывает CSV_SCOPED_SET_WAIT_STAT(CacheMeshDrawCommands)
2583 Вызывает CacheMeshDrawCommandsTask.Wait()
```

<a id="sym-1541858"></a>

## FScene::GetCacheMeshDrawCommandsTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2586 · function

```
const UE::Tasks::FTask & FScene::GetCacheMeshDrawCommandsTask() const
```

Границы Ctags · строки 2586–2589

```
2588 Возвращает CacheMeshDrawCommandsTask
```

<a id="sym-1541859"></a>

## FScene::WaitForCacheNaniteMaterialBinsTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2591 · function

```
void FScene::WaitForCacheNaniteMaterialBinsTask()
```

AST · строки 2591–2595

```
2593 Вызывает CSV_SCOPED_SET_WAIT_STAT(CacheNaniteMaterialBins)
2594 Вызывает CacheNaniteMaterialBinsTask.Wait()
```

<a id="sym-1541860"></a>

## FScene::GetCacheNaniteMaterialBinsTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2597 · function

```
const UE::Tasks::FTask & FScene::GetCacheNaniteMaterialBinsTask() const
```

Границы Ctags · строки 2597–2600

```
2599 Возвращает CacheNaniteMaterialBinsTask
```

<a id="sym-1541861"></a>

## FScene::WaitForCacheRayTracingPrimitivesTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2603 · function

```
void FScene::WaitForCacheRayTracingPrimitivesTask()
```

AST · строки 2603–2607

```
2605 Вызывает CSV_SCOPED_SET_WAIT_STAT(CacheRayTracingPrimitives)
2606 Вызывает CacheRayTracingPrimitivesTask.Wait()
```

<a id="sym-1541862"></a>

## FScene::GetCacheRayTracingPrimitivesTask

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2609 · function

```
const UE::Tasks::FTask & FScene::GetCacheRayTracingPrimitivesTask()
```

Границы Ctags · строки 2609–2612

```
2611 Возвращает CacheRayTracingPrimitivesTask
```

<a id="sym-1541863"></a>

## FScene::LumenAddPrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2615 · prototype

```
void FScene::LumenAddPrimitive(FPrimitiveSceneInfo * InPrimitive)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533617)

<a id="sym-1541864"></a>

## FScene::LumenUpdatePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2616 · prototype

```
void FScene::LumenUpdatePrimitive(FPrimitiveSceneInfo * InPrimitive)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533618)

<a id="sym-1541865"></a>

## FScene::LumenInvalidateSurfaceCacheForPrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2617 · prototype

```
void FScene::LumenInvalidateSurfaceCacheForPrimitive(FPrimitiveSceneInfo * InPrimitive)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533619)

<a id="sym-1541866"></a>

## FScene::LumenRemovePrimitive

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2618 · prototype

```
void FScene::LumenRemovePrimitive(FPrimitiveSceneInfo * InPrimitive,int32 PrimitiveIndex)
```

[Разбор связанной реализации](symbols-1534.md#sym-1533620)

<a id="sym-1541867"></a>

## FScene::DebugRender

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2621 · prototype

```
void FScene::DebugRender(TArrayView<FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540827)

<a id="sym-1541868"></a>

## FScene::GetExtensionPtr

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2625 · function

```
TExtension * FScene::GetExtensionPtr()
```

AST · строки 2625–2625

```
2625 Возвращает SceneExtensions.GetExtensionPtr<TExtension>()
```

<a id="sym-1541869"></a>

## FScene::GetExtensionPtr

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2627 · function

```
const TExtension * FScene::GetExtensionPtr() const
```

AST · строки 2627–2627

```
2627 Возвращает SceneExtensions.GetExtensionPtr<TExtension>()
```

<a id="sym-1541870"></a>

## FScene::GetExtension

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2629 · function

```
TExtension & FScene::GetExtension()
```

Границы Ctags · строки 2629–2629

```
2629 Возвращает SceneExtensions.GetExtension<TExtension>()
```

<a id="sym-1541871"></a>

## FScene::GetExtension

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2631 · function

```
const TExtension & FScene::GetExtension() const
```

Границы Ctags · строки 2631–2631

```
2631 Возвращает SceneExtensions.GetExtension<TExtension>()
```

<a id="sym-1541872"></a>

## FScene::AddCustomRenderPass

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2633 · prototype

```
bool FScene::AddCustomRenderPass(const FSceneViewFamily * ViewFamily,const FCustomRenderPassRendererInput & CustomRenderPassInput)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540828)

<a id="sym-1541873"></a>

## FScene::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2641 · prototype

```
FScene::DECLARE_MULTICAST_DELEGATE_TwoParams(FSceneLightSceneInfoUpdateDelegate,FRDGBuilder &,const FLightSceneChangeSet &)
```

Явное объявление · строки 2641–2641

```
Объявляет многоадресный делегат. Аргументы объявления — (FSceneLightSceneInfoUpdateDelegate,FRDGBuilder &,const FLightSceneChangeSet &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1541874"></a>

## FScene::GetMobileDirectionalLightForView

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2656 · prototype

```
FLightSceneInfo * FScene::GetMobileDirectionalLightForView(int32 ChannelIdx,const FViewInfo & View) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540637)

Комментарий исходника

```
Returns the mobile directional light in the given channel index, if enabled for the given view
```

<a id="sym-1541875"></a>

## FScene::GetRelevantLights_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2664 · prototype

```
void FScene::GetRelevantLights_RenderThread(const FPrimitiveSceneProxy * PrimitiveSceneProxy,TArray<const FLightSceneProxy * > & OutRelevantLights) const
```

[Разбор связанной реализации](symbols-1541.md#sym-1540638)

Комментарий исходника

```
Retrieves the lights interacting with the passed in primitive and adds them to the out array.
Render thread version of function.
@param	PrimitiveSceneProxy		Proxy of Primitive to retrieve interacting lights for
@param	RelevantLights	[out]	Array of lights interacting with primitive
```

<a id="sym-1541876"></a>

## FScene::UpdatePrimitiveTransform_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2667 · prototype

```
void FScene::UpdatePrimitiveTransform_RenderThread(FPrimitiveSceneProxy * PrimitiveSceneProxy,const FBoxSphereBounds & WorldBounds,const FBoxSphereBounds & LocalBounds,const FMatrix & LocalToWorld,const FVector & OwnerPosition,const TOptional<FTransform> & PreviousTransform)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540472)

Комментарий исходника

```
Updates a primitive's transform, called on the rendering thread.
```

<a id="sym-1541877"></a>

## FScene::RequiresDebugMaterials

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2670 · function

```
bool FScene::RequiresDebugMaterials() const
```

Результат определяет оператор != для левого операнда PersistentViewStateDebugFlags и правого операнда 0.

AST · строки 2670–2670

```
2670 Возвращает PersistentViewStateDebugFlags != 0
```

<a id="sym-1541878"></a>

## FScene::UpdatePrimitivesIsDrawn_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2673 · prototype

```
void FScene::UpdatePrimitivesIsDrawn_RenderThread(TArrayView<FPrimitiveSceneProxy * > PrimitiveSceneProxies,bool bIsDrawn)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540488)

Комментарий исходника

```
Update the DrawnInGame and the DrawnInEditor flags on the provided scene proxies
```

<a id="sym-1541879"></a>

## FScene::SwapMobileReflectionCaptureCachedShadowState

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2676 · prototype

```
void FScene::SwapMobileReflectionCaptureCachedShadowState()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540830)

Комментарий исходника

```
Swaps cached shadow state for a timesliced runtime reflection capture, to avoid artifacts if the shadow is moving during the timeslice.
```

<a id="sym-1541880"></a>

## FScene::BatchAddPrimitivesInternal

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2682 · prototype

```
void FScene::BatchAddPrimitivesInternal(TArrayView<T * > InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540466)

<a id="sym-1541881"></a>

## FScene::BatchRemovePrimitivesInternal

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2685 · prototype

```
void FScene::BatchRemovePrimitivesInternal(TArrayView<T * > InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540504)

<a id="sym-1541882"></a>

## FScene::BatchReleasePrimitivesInternal

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2688 · prototype

```
void FScene::BatchReleasePrimitivesInternal(TArrayView<T * > InPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540512)

<a id="sym-1541883"></a>

## FScene::UpdatePrimitiveTransformInternal

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2691 · prototype

```
void FScene::UpdatePrimitiveTransformInternal(T * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540477)

<a id="sym-1541884"></a>

## FScene::CreatePrimitiveTransformUpdater

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2693 · prototype

```
IPrimitiveTransformUpdater * FScene::CreatePrimitiveTransformUpdater(int32 MaxPrimitives)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540479)

<a id="sym-1541885"></a>

## FScene::UpdatePrimitiveTransforms

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2694 · prototype

```
void FScene::UpdatePrimitiveTransforms(IPrimitiveTransformUpdater * PrimitiveTransformUpdater)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540480)

<a id="sym-1541886"></a>

## FScene::RemoveViewLumenSceneData_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2696 · prototype

```
void FScene::RemoveViewLumenSceneData_RenderThread(FSceneViewStateInterface * ViewState)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540421)

<a id="sym-1541887"></a>

## FScene::RemoveViewState_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2697 · prototype

```
void FScene::RemoveViewState_RenderThread(FSceneViewStateInterface *)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540422)

<a id="sym-1541888"></a>

## FScene::CheckPrimitiveArrays

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2702 · prototype

```
void FScene::CheckPrimitiveArrays(int MaxTypeOffsetIndex=-1)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540446)

Комментарий исходника

```
Ensures the packed primitive arrays contain the same number of elements.
```

<a id="sym-1541889"></a>

## FScene::AddPrimitiveSceneInfo_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2708 · prototype

```
void FScene::AddPrimitiveSceneInfo_RenderThread(FPrimitiveSceneInfo * PrimitiveSceneInfo,const TOptional<FTransform> & PreviousTransform)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540453)

Комментарий исходника

```
Adds a primitive to the scene.  Called in the rendering thread by AddPrimitive.
@param PrimitiveSceneInfo - The primitive being added.
```

<a id="sym-1541890"></a>

## FScene::RemovePrimitiveSceneInfo_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2714 · prototype

```
void FScene::RemovePrimitiveSceneInfo_RenderThread(FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540501)

Комментарий исходника

```
Removes a primitive from the scene.  Called in the rendering thread by RemovePrimitive.
@param PrimitiveSceneInfo - The primitive being removed.
```

<a id="sym-1541891"></a>

## FScene::UpdatePrimitiveOcclusionBoundsSlack_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2717 · prototype

```
void FScene::UpdatePrimitiveOcclusionBoundsSlack_RenderThread(const FPrimitiveSceneProxy * PrimitiveSceneProxy,float NewSlack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1541892"></a>

## FScene::UpdateCustomPrimitiveData

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2719 · prototype

```
void FScene::UpdateCustomPrimitiveData(FPrimitiveSceneProxy * SceneProxy,const FCustomPrimitiveData & CustomPrimitiveData)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540496)

<a id="sym-1541893"></a>

## FScene::UpdatePrimitiveLightingAttachmentRoot

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2722 · prototype

```
void FScene::UpdatePrimitiveLightingAttachmentRoot(UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540492)

Комментарий исходника

```
Updates a single primitive's lighting attachment root.
```

<a id="sym-1541894"></a>

## FScene::AssignAvailableShadowMapChannelForLight

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2724 · prototype

```
void FScene::AssignAvailableShadowMapChannelForLight(FLightSceneInfo * LightSceneInfo)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540516)

<a id="sym-1541895"></a>

## FScene::AddLightSceneInfo_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2730 · prototype

```
void FScene::AddLightSceneInfo_RenderThread(FLightSceneInfo * LightSceneInfo)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540517)

Комментарий исходника

```
Adds a light to the scene.  Called in the rendering thread by AddLight.
@param LightSceneInfo - The light being added.
```

<a id="sym-1541896"></a>

## FScene::AddOrRemoveDecal_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2737 · prototype

```
void FScene::AddOrRemoveDecal_RenderThread(FDeferredDecalProxy * Component,bool bAdd)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540530)

Комментарий исходника

```
Adds a decal to the scene.  Called in the rendering thread by AddDecal or RemoveDecal.
@param Component - The object that should being added or removed.
@param bAdd true:add, FASLE:remove
```

<a id="sym-1541897"></a>

## FScene::RemoveLightSceneInfo_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2743 · prototype

```
void FScene::RemoveLightSceneInfo_RenderThread(FLightSceneInfo * LightSceneInfo)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540611)

Комментарий исходника

```
Removes a light from the scene.  Called in the rendering thread by RemoveLight.
@param LightSceneInfo - The light being removed.
```

<a id="sym-1541898"></a>

## FScene::UpdateLightTransform_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2745 · prototype

```
void FScene::UpdateLightTransform_RenderThread(FLightSceneId LightId,FLightSceneInfo * LightSceneInfo,const struct FUpdateLightTransformParameters & Parameters)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540602)

<a id="sym-1541899"></a>

## FScene::CaptureOrUploadReflectionCapture

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2751 · prototype

```
void FScene::CaptureOrUploadReflectionCapture(UReflectionCaptureComponent * CaptureComponent,int32 ReflectionCaptureSize,bool bVerifyOnlyCapturing,bool bCapturingForMobile,bool bInsideTick)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540136)

Комментарий исходника

```
Updates the contents of the given reflection capture by rendering the scene. 
This must be called on the game thread.
```

<a id="sym-1541900"></a>

## FScene::UpdateAllReflectionCaptures

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2754 · prototype

```
void FScene::UpdateAllReflectionCaptures(const TCHAR * CaptureReason,int32 ReflectionCaptureSize,bool bVerifyOnlyCapturing,bool bCapturingForMobile,bool bInsideTick)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540117)

Комментарий исходника

```
Updates the contents of all reflection captures in the scene.  Must be called from the game thread.
```

<a id="sym-1541901"></a>

## FScene::ApplyWorldOffset_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2762 · prototype

```
void FScene::ApplyWorldOffset_RenderThread(FRHICommandListBase & RHICmdList,const FVector & InOffset)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540662)

Комментарий исходника

```
Shifts scene data by provided delta
Called on world origin changes

@param	InOffset	Delta to shift scene by
```

<a id="sym-1541902"></a>

## FScene::ProcessAtmosphereLightRemoval_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2764 · prototype

```
void FScene::ProcessAtmosphereLightRemoval_RenderThread(FLightSceneInfo * LightSceneInfo)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540668)

<a id="sym-1541903"></a>

## FScene::ProcessAtmosphereLightAddition_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2765 · prototype

```
void FScene::ProcessAtmosphereLightAddition_RenderThread(FLightSceneInfo * LightSceneInfo)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540667)

<a id="sym-1541904"></a>

## FScene::UpdateLights

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2770 · prototype

```
void FScene::UpdateLights(FRDGBuilder & GraphBuilder,FSceneExtensionsUpdaters & SceneExtensionsUpdaters)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540678)

Комментарий исходника

```
Process all scene updates for lights.
```

<a id="sym-1541905"></a>

## FScene::UpdatePrimitiveInternal

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2774 · prototype

```
void FScene::UpdatePrimitiveInternal(FPrimitiveSceneProxy * SceneProxy,UpdatePayloadType && InUpdatePayload)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540473)

<a id="sym-1541906"></a>

## FScene::UpdateLightInternal

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2777 · prototype

```
void FScene::UpdateLightInternal(FLightSceneProxy * LightSceneProxy,UpdatePayloadType && InUpdatePayload)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540605)

<a id="sym-1541907"></a>

## FScene::UpdateLightInternal_RenderThread

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2780 · prototype

```
void FScene::UpdateLightInternal_RenderThread(FLightSceneProxy * LightSceneProxy,UpdatePayloadType && InUpdatePayload)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540604)

<a id="sym-1541908"></a>

## FScene::UpdateRayTracingGroupBounds_AddPrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2784 · prototype

```
void FScene::UpdateRayTracingGroupBounds_AddPrimitives(const TArray<FPrimitiveSceneInfo *,SceneRenderingAllocator> & PrimitiveSceneInfos)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540674)

<a id="sym-1541909"></a>

## FScene::UpdateRayTracingGroupBounds_RemovePrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2785 · prototype

```
void FScene::UpdateRayTracingGroupBounds_RemovePrimitives(const TArray<FPrimitiveSceneInfo *,SceneRenderingAllocator> & PrimitiveSceneInfos)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540676)

<a id="sym-1541910"></a>

## FScene::UpdateRayTracingGroupBounds_UpdatePrimitives

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2787 · prototype

```
void FScene::UpdateRayTracingGroupBounds_UpdatePrimitives(const RangeType & UpdatedTransforms)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540677)

<a id="sym-1541911"></a>

## FScene::UpdatePrimitiveInstances

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2790 · prototype

```
void FScene::UpdatePrimitiveInstances(FUpdateInstanceCommand & UpdateParams)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540490)

<a id="sym-1541912"></a>

## FScene::ProcessLevelCommands

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2807 · prototype

```
void FScene::ProcessLevelCommands(FLevelCommand::EOp OpToProcess)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540692)

Комментарий исходника

```
Helper function to process level commands during scene update, only process command with the given EOp.
```

<a id="sym-1541913"></a>

## ShouldIncludeDomainInMeshPass

Source/Runtime/Renderer/Private/ScenePrivate.h, строка 2849 · function

```
bool ShouldIncludeDomainInMeshPass(EMaterialDomain Domain)
```

Результат определяет оператор != для левого операнда Domain и правого операнда MD_Volume.

AST · строки 2849–2854

```
2853 Возвращает Domain != MD_Volume
```

<a id="sym-1541914"></a>

## FLightSceneId::FLightSceneId

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 24 · prototype

```
FLightSceneId::FLightSceneId()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541915"></a>

## FLightSceneId::FLightSceneId

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 25 · function

```
FLightSceneId::FLightSceneId(int32 InIndex)
```

AST · строки 25–25

```
25 Инициализирует — : Index(InIndex)
25 Пустое тело функции.
```

<a id="sym-1541916"></a>

## FLightSceneId::IsValid

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 27 · function

```
bool FLightSceneId::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 27–27

```
27 Возвращает Index != INDEX_NONE
```

<a id="sym-1541917"></a>

## GetTypeHash

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 29 · function

```
uint32 GetTypeHash(FLightSceneId Id)
```

Возвращает результат GetTypeHash с аргументами Id.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает GetTypeHash(Id.Index)
```

<a id="sym-1541918"></a>

## FLightSceneId::operator ==

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 34 · prototype

```
bool FLightSceneId::operator ==(const FLightSceneId & B) const
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1541919"></a>

## FLightSceneId::GetIndex

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 36 · function

```
int32 FLightSceneId::GetIndex() const
```

AST · строки 36–36

```
36 Возвращает Index
```

<a id="sym-1541920"></a>

## TScenePrimitiveArray::TScenePrimitiveArray

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 51 · prototype

```
TScenePrimitiveArray::TScenePrimitiveArray()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1541921"></a>

## TScenePrimitiveArray::Add

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 53 · function

```
T & TScenePrimitiveArray::Add(const T & Element)
```

Границы Ctags · строки 53–56

```
55 Возвращает *(new (&AddUninitialized()) T(Element))
```

<a id="sym-1541922"></a>

## TScenePrimitiveArray::AddUninitialized

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 58 · function

```
T & TScenePrimitiveArray::AddUninitialized()
```

Границы Ctags · строки 58–71

```
60 Если (NumElements % NumElementsPerChunk == 0)
62   Объявляет — ChunkType* Chunk = new ChunkType;
63   Вызывает Chunk->Reserve(NumElementsPerChunk)
64   Вызывает Chunks.Emplace(Chunk)
67 Операция — NumElements++
68 Объявляет — ChunkType& Chunk = *Chunks.Last();
69 Вызывает Chunk.AddUninitialized()
70 Возвращает Chunk.Last()
```

<a id="sym-1541923"></a>

## TScenePrimitiveArray::Remove

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 73 · function

```
void TScenePrimitiveArray::Remove(uint32 Count,EAllowShrinking AllowShrinking)
```

AST · строки 73–89

```
75 Вызывает check(Count <= NumElements)
76 Объявляет — const uint32 NumElementsNew = NumElements - Count;
77 Цикл с условием — while (NumElements != NumElementsNew)
79   Операция — --NumElements
81   Объявляет — ChunkType& Chunk = *Chunks.Last();
82   Вызывает Chunk.Pop(EAllowShrinking::No)
84   Если (Chunk.IsEmpty())
86     Вызывает Chunks.Pop(EAllowShrinking::No)
```

<a id="sym-1541924"></a>

## TScenePrimitiveArray::Reserve

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 91 · function

```
void TScenePrimitiveArray::Reserve(int32 Count)
```

AST · строки 91–94

```
93 Вызывает Chunks.Reserve(NumChunks(Count))
```

<a id="sym-1541925"></a>

## TScenePrimitiveArray::Get

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 96 · function

```
T & TScenePrimitiveArray::Get(int32 ElementIndex)
```

Границы Ctags · строки 96–101

```
98 Объявляет — const uint32 ChunkIndex = ElementIndex / NumElementsPerChunk;
99 Объявляет — const uint32 ChunkElementIndex = ElementIndex % NumElementsPerChunk;
100 Возвращает (*Chunks[ChunkIndex])[ChunkElementIndex]
```

<a id="sym-1541926"></a>

## TScenePrimitiveArray::Get

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 103 · function

```
const T & TScenePrimitiveArray::Get(int32 ElementIndex) const
```

Границы Ctags · строки 103–108

```
105 Объявляет — const uint32 ChunkIndex = ElementIndex / NumElementsPerChunk;
106 Объявляет — const uint32 ChunkElementIndex = ElementIndex % NumElementsPerChunk;
107 Возвращает (*Chunks[ChunkIndex])[ChunkElementIndex]
```

<a id="sym-1541927"></a>

## TScenePrimitiveArray::operator [] 

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 110 · function

```
T & TScenePrimitiveArray::operator [] (int32 Index)
```

Возвращает результат Get с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–110

```
110 Возвращает Get(Index)
```

<a id="sym-1541928"></a>

## TScenePrimitiveArray::operator [] 

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 111 · function

```
const T & TScenePrimitiveArray::operator [] (int32 Index) const
```

Возвращает результат Get с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–111

```
111 Возвращает Get(Index)
```

<a id="sym-1541929"></a>

## TScenePrimitiveArray::IsValidIndex

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 113 · function

```
bool TScenePrimitiveArray::IsValidIndex(int32 Index) const
```

AST · строки 113–113

```
113 Возвращает static_cast<uint32>(Index) < NumElements
```

<a id="sym-1541930"></a>

## TScenePrimitiveArray::Num

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 115 · function

```
int32 TScenePrimitiveArray::Num() const
```

AST · строки 115–115

```
115 Возвращает NumElements
```

<a id="sym-1541931"></a>

## TScenePrimitiveArray::NumChunks

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 118 · function

```
uint32 TScenePrimitiveArray::NumChunks(uint32 NumElements)
```

AST · строки 118–121

```
120 Возвращает (NumElements + NumElementsPerChunk - 1u) / NumElementsPerChunk
```

<a id="sym-1541932"></a>

## TIdBasedBitArray::PadToId

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 145 · function

```
void TIdBasedBitArray::PadToId(FIndex Index,bool bPadValue=false)
```

AST · строки 145–148

```
147 Вызывает Super::PadToNum(Index.GetIndex() + 1, bPadValue)
```

<a id="sym-1541933"></a>

## TIdBasedBitArray::operator []

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 150 · function

```
UE_FORCEINLINE_HINT FBitReference TIdBasedBitArray::operator [](FIndex Index)
```

AST · строки 150–153

```
152 Возвращает Super::operator[](Index.GetIndex())
```

<a id="sym-1541934"></a>

## TIdBasedBitArray::operator []

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 154 · function

```
UE_FORCEINLINE_HINT const FConstBitReference TIdBasedBitArray::operator [](FIndex Index) const
```

AST · строки 154–157

```
156 Возвращает Super::operator[](Index.GetIndex())
```

<a id="sym-1541935"></a>

## TIdBasedBitArray::IsValidIndex

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 159 · function

```
bool TIdBasedBitArray::IsValidIndex(FIndex Index) const
```

AST · строки 159–159

```
159 Возвращает Super::IsValidIndex(Index.GetIndex())
```

<a id="sym-1541936"></a>

## TIdBasedBitArray::CountSetBits

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 161 · function

```
int32 TIdBasedBitArray::CountSetBits(FIndex FromIndex=FIndex{ 0 },FIndex ToIndex=FIndex{ INDEX_NONE } ) const
```

AST · строки 161–164

```
163 Возвращает Super::CountSetBits(FromIndex.GetIndex(), ToIndex.GetIndex())
```

<a id="sym-1541937"></a>

## TIdBasedSetBitIterator::GetIndex

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 174 · function

```
FIndex TIdBasedSetBitIterator::GetIndex() const
```

AST · строки 174–177

```
176 Возвращает FIndex { TConstSetBitIterator<Allocator>::GetIndex() }
```

<a id="sym-1541938"></a>

## TIdBasedSetBitIterator::TIdBasedSetBitIterator

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 179 · function

```
TIdBasedSetBitIterator::TIdBasedSetBitIterator(const TIdBasedBitArray<IndexType,Allocator> & InArray UE_LIFETIMEBOUND,FIndex StartIndex)
```

AST · строки 179–182

```
180 Инициализирует — : TConstSetBitIterator<Allocator>(InArray, StartIndex.GetIndex())
181 Пустое тело функции.
```

<a id="sym-1541939"></a>

## TIdBasedSetBitIterator::TIdBasedSetBitIterator

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 184 · function

```
TIdBasedSetBitIterator::TIdBasedSetBitIterator(const TIdBasedBitArray<IndexType,Allocator> & InArray UE_LIFETIMEBOUND)
```

AST · строки 184–187

```
185 Инициализирует — : TConstSetBitIterator<Allocator>(InArray, 0)
186 Пустое тело функции.
```

<a id="sym-1541940"></a>

## TIdBasedArray::operator []

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 198 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ItemType & TIdBasedArray::operator [](FIndex Index)
```

Границы Ctags · строки 198–202

```
200 Вызывает check(Index.IsValid())
201 Возвращает TArray<ItemType, Allocator>::operator[](Index.GetIndex())
```

<a id="sym-1541941"></a>

## TIdBasedArray::operator []

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 206 · function

```
UE_REWRITE const ItemType & TIdBasedArray::operator [](FIndex Index) const
```

Границы Ctags · строки 206–209

```
208 Возвращает (*const_cast<TIdBasedArray*>(this))[Index]
```

<a id="sym-1541942"></a>

## TIdBasedArray::IsValidIndex

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 211 · function

```
bool TIdBasedArray::IsValidIndex(FIndex Index) const
```

AST · строки 211–214

```
213 Возвращает Index.IsValid() && TArray<ItemType, Allocator>::IsValidIndex(Index.GetIndex())
```

<a id="sym-1541943"></a>

## TIdBasedSparseArray::operator []

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 233 · function

```
UE_NODEBUG UE_FORCEINLINE_HINT ItemType & TIdBasedSparseArray::operator [](FIndex Index)
```

Границы Ctags · строки 233–237

```
235 Вызывает check(IsValidIndex(Index))
236 Возвращает Super::operator[](Index.GetIndex())
```

<a id="sym-1541944"></a>

## TIdBasedSparseArray::operator []

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 241 · function

```
UE_REWRITE const ItemType & TIdBasedSparseArray::operator [](FIndex Index) const
```

Границы Ctags · строки 241–244

```
243 Возвращает (*const_cast<TIdBasedSparseArray*>(this))[Index]
```

<a id="sym-1541945"></a>

## TIdBasedSparseArray::IsValidIndex

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 246 · function

```
bool TIdBasedSparseArray::IsValidIndex(FIndex Index) const
```

AST · строки 246–249

```
248 Возвращает Index.IsValid() && Super::IsValidIndex(Index.GetIndex())
```

<a id="sym-1541946"></a>

## TIdBasedSparseArray::RemoveAt

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 251 · function

```
void TIdBasedSparseArray::RemoveAt(FIndex Index)
```

AST · строки 251–255

```
253 Вызывает check(IsValidIndex(Index))
254 Вызывает Super::RemoveAt(Index.GetIndex())
```

<a id="sym-1541947"></a>

## TIdBasedSparseArray::Add

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 257 · function

```
FIndex TIdBasedSparseArray::Add(const ItemType & Item)
```

AST · строки 257–260

```
259 Возвращает FIndex { Super::Add(Item) }
```

<a id="sym-1541948"></a>

## TIdBasedSparseArray::EmplaceAt

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 262 · function

```
void TIdBasedSparseArray::EmplaceAt(FIndex Index,ItemType && Item)
```

AST · строки 262–267

```
264 Вызывает check(Index.IsValid())
265 Вызывает check(!Super::IsValidIndex(Index.GetIndex()))
266 Вызывает Super::EmplaceAt(Index.GetIndex(), MoveTemp(Item))
```

<a id="sym-1541949"></a>

## TIdBasedSparseArray::FConstIterator::GetIndex

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 273 · function

```
FIndex TIdBasedSparseArray::FConstIterator::GetIndex() const
```

AST · строки 273–276

```
275 Возвращает FIndex { Super::TConstIterator::GetIndex() }
```

<a id="sym-1541950"></a>

## TIdBasedSparseArray::CreateConstIterator

Source/Runtime/Renderer/Private/ScenePrivateBase.h, строка 279 · function

```
FConstIterator TIdBasedSparseArray::CreateConstIterator() const
```

Возвращает результат FConstIterator с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает FConstIterator(*this)
```

<a id="sym-1541951"></a>

## IsSplitScreenDebugEnabled

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 77 · function

```
bool IsSplitScreenDebugEnabled(TConstArrayView<const FSceneViewFamily * > ViewFamilies)
```

AST · строки 77–80

```
79 Возвращает CVarSplitScreenDebugEnable.GetValueOnGameThread() > 0 && ViewFamilies.Num() == 1 && ViewFamilies[0]->bSplitScreenDebugAllowed && ViewFamilies[0]->Views.Num() == 1
```

<a id="sym-1541952"></a>

## CreateSplitScreenDebugViewFamilies

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 82 · function

```
void CreateSplitScreenDebugViewFamilies(const FSceneViewFamily & InFamily,TConstArrayView<FSceneViewFamily * > & OutFamilies,TArray<FSceneViewFamily *,TFixedAllocator<2>> & OutFamiliesStorage)
```

AST · строки 82–283

```
85 Объявляет — int32 NumFamilies;
86 Объявляет — int32 NumViewsPerFamily;
87 Если (CVarSplitScreenDebugMultiViewFamily.GetValueOnGameThread())
89   Записывает в NumFamilies значение 2
90   Записывает в NumViewsPerFamily значение 1
92 Иначе
94   Записывает в NumFamilies значение 1
95   Записывает в NumViewsPerFamily значение 2
98 Объявляет — TArray<FSceneViewFamily*, TFixedAllocator<2>> Families;
99 Объявляет — TArray<const FSceneView**, TFixedAllocator<2>> ViewPointers;
100 Объявляет — TArray<FSceneViewFamily*, TFixedAllocator<2>> ViewParents;
102 Цикл — for (int32 FamilyIndex = 0; FamilyIndex < NumFamilies; FamilyIndex++)
104   Объявляет — FSceneViewFamily* Family = new FSceneViewFamily(InFamily);
106   Вызывает Families.Add(Family)
107   Вызывает Family->SetScreenPercentageInterface_Unchecked(InFamily.GetScreenPercentageInterface()->Fork_GameThread(InFamily))
108   Вызывает Family->Views.SetNumZeroed(NumViewsPerFamily)
110   Цикл — for (int32 ViewIndex = 0; ViewIndex < NumViewsPerFamily; ViewIndex++)
112     Вызывает ViewPointers.Add(&Family->Views[ViewIndex])
113     Вызывает ViewParents.Add(Family)
117 Объявляет — FIntRect OriginalViewRect = InFamily.Views[0]->SceneViewInitOptions.ViewRect;
119 Объявляет — int32 SplitVertical = CVarSplitScreenDebugVertical.GetValueOnGameThread();
120 Объявляет — float FOVZoom = CVarSplitScreenDebugFOVZoom.GetValueOnGameThread();
121 Объявляет — float FOVScaleX = FOVZoom;
122 Объявляет — float FOVScaleY = FOVZoom;
124 Объявляет — float Letterbox = FMath::Clamp(CVarSplitScreenDebugLetterbox.GetValueOnGameThread(), 0.0f, 50.0f);
125 Объявляет — int32 LetterboxPixels;
127 Если (SplitVertical)
130   Обновляет FOVScaleX операцией *= с 0.5f
133   Записывает в LetterboxPixels значение FMath::CeilToInt((Letterbox / 100.0f) * OriginalViewRect.Size().X * 0.125f) * 8
134   Записывает в FOVScaleX значение FOVScaleX * OriginalViewRect.Size().X / (OriginalViewRect.Size().X - LetterboxPixels)
136 Иначе
139   Обновляет FOVScaleY операцией *= с 0.5f
142   Записывает в LetterboxPixels значение FMath::CeilToInt((Letterbox / 100.0f) * OriginalViewRect.Size().Y * 0.125f) * 8
143   Записывает в FOVScaleY значение FOVScaleY * OriginalViewRect.Size().Y / (OriginalViewRect.Size().Y - LetterboxPixels)
146 Цикл — for (int32 ViewIndex = 0; ViewIndex < 2; ViewIndex++)
148   Объявляет — FSceneViewInitOptions InitOptions = InFamily.Views[0]->SceneViewInitOptions;
151   Обновляет InitOptions.ProjectionMatrix операцией *= с FMatrix(FVector(FOVScaleX, 0.0, 0.0), FVector(0.0, FOVScaleY, 0.0), FVector(0.0, 0.0, 1.0), FVector(0.0, 0.0, 0.0))
154   Объявляет — double Rotate = ViewIndex == 0 ? CVarSplitScreenDebugRotate0.GetValueOnGameThread() : CVarSplitScreenDebugRotate1.GetValueOnGameThread();
155   Если (Rotate)
157     Если (FMath::Abs(Rotate) <= 1.0)
163       Объявляет — double FOV = FMath::RadiansToDegrees(FMath::Atan(1.0 / InitOptions.ProjectionMatrix.M[0][0]) * 2.0);
164       Обновляет Rotate операцией *= с FOV
166       Записывает в InitOptions.ViewRotationMatrix значение InitOptions.ViewRotationMatrix * UE::Math::TRotationMatrix<double>::Make(FRotator(Rotate, 0.0, 0.0))
168     Иначе
171       Объявляет — FMatrix YawRotation = UE::Math::TRotationMatrix<double>::Make(FRotator(0.0, Rotate, 0.0));
172       Записывает в InitOptions.ViewRotationMatrix значение YawRotation * InitOptions.ViewRotationMatrix
174       Ветка препроцессора — #if !WITH_STATE_STREAM // TODO: Fix. ViewActor does not exist on render side
176         Если (CVarSplitScreenDebugOrbit.GetValueOnGameThread() && InitOptions.ViewActor)
178           Объявляет — FVector TargetTranslation = InitOptions.ViewActor->GetTransform().GetTranslation();
179           Записывает в InitOptions.ViewOrigin значение YawRotation.GetTransposed().TransformVector(InitOptions.ViewOrigin - TargetTranslation) + TargetTranslation
180           Записывает в InitOptions.ViewLocation значение InitOptions.ViewOrigin
186     Записывает в InitOptions.ViewRotation значение InitOptions.ViewRotationMatrix.Rotator()
190   Объявляет — FIntRect ViewRect = OriginalViewRect;
191   Если (SplitVertical)
193     Если (ViewIndex == 0)
195       Записывает в ViewRect.Max.Y значение (ViewRect.Min.Y + ViewRect.Max.Y) / 2
197     Иначе
199       Записывает в ViewRect.Min.Y значение (ViewRect.Min.Y + ViewRect.Max.Y) / 2
201     Обновляет ViewRect.Min.X операцией += с LetterboxPixels / 2
202     Обновляет ViewRect.Max.X операцией -= с LetterboxPixels / 2
204   Иначе
206     Если (ViewIndex == 0)
208       Записывает в ViewRect.Max.X значение (ViewRect.Min.X + ViewRect.Max.X) / 2
210     Иначе
212       Записывает в ViewRect.Min.X значение (ViewRect.Min.X + ViewRect.Max.X) / 2
214     Обновляет ViewRect.Min.Y операцией += с LetterboxPixels / 2
215     Обновляет ViewRect.Max.Y операцией -= с LetterboxPixels / 2
218   Вызывает InitOptions.SetViewRectangle(ViewRect)
221   Записывает в InitOptions.ViewFamily значение ViewParents[ViewIndex]
224   Если (ViewIndex == 1)
226     Объявляет — FSceneViewState* SourceViewState = InFamily.Views[0]->State->GetConcreteViewState();
228     Если (SourceViewState->SplitScreenDebugViewState == nullptr)
230       Записывает в SourceViewState->SplitScreenDebugViewState значение new FSceneViewState(InFamily.GetFeatureLevel(), nullptr)
233     Объявляет — FSceneViewState* SecondViewState = SourceViewState->SplitScreenDebugViewState;
236     Записывает в SecondViewState->SequencerState значение SourceViewState->SequencerState
239     Если (CVarSplitScreenDebugLumenScene.GetValueOnGameThread())
241       Вызывает SecondViewState->AddLumenSceneData(ViewParents[ViewIndex]->Scene, 1.0f)
243     Иначе
245       Вызывает SecondViewState->RemoveLumenSceneData(ViewParents[ViewIndex]->Scene)
248     Записывает в InitOptions.SceneViewStateInterface значение SecondViewState
251   Объявляет — FSceneView* View = new FSceneView(InitOptions);
252   Записывает в View->PrimaryViewIndex значение NumViewsPerFamily == 1 ? 0 : ViewIndex
253   Записывает в View->FinalPostProcessSettings значение InFamily.Views[0]->FinalPostProcessSettings
255   Записывает в *ViewPointers[ViewIndex] значение View
258   Если (NumFamilies > 1 && ViewIndex == 1)
260     Объявляет — FSceneViewFamily* Family = ViewParents[ViewIndex];
263     Записывает в Family->bAdditionalViewFamily значение true
265     Если (GNumExplicitGPUsForRendering > 1)
268       Записывает в Family->bMultiGPUForkAndJoin значение true
271       Записывает в View->bOverrideGPUMask значение true
272       Записывает в View->GPUMask значение FRHIGPUMask::FromIndex(ViewIndex)
278 Перебор — for (FSceneViewFamily* Family : Families)
280   Вызывает OutFamiliesStorage.Add(Family)
282 Записывает в OutFamilies значение OutFamiliesStorage
```

<a id="sym-1541953"></a>

## DestroySplitScreenDebugViewFamilies

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 285 · function

```
void DestroySplitScreenDebugViewFamilies(TConstArrayView<const FSceneViewFamily * > ViewFamilies)
```

AST · строки 285–295

```
287 Перебор — for (const FSceneViewFamily* Family : ViewFamilies)
289   Цикл — for (int32 ViewIndex = 0; ViewIndex < Family->Views.Num(); ViewIndex++)
291     Операция — delete Family->Views[ViewIndex]
293   Операция — delete Family
```

<a id="sym-1541954"></a>

## GetSceneRenderCleanUpMode

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 317 · function

```
ESceneRenderCleanUpMode GetSceneRenderCleanUpMode()
```

AST · строки 317–324

```
319 Если (IsRunningRHIInSeparateThread() && GSceneRenderCleanUpMode == 1)
321   Возвращает ESceneRenderCleanUpMode::Async
323 Возвращает ESceneRenderCleanUpMode::Immediate
```

<a id="sym-1541955"></a>

## FSceneRenderProcessor::FGroupNode::FGroupNode

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 335 · function

```
FSceneRenderProcessor::FGroupNode::FGroupNode(FString && InName,ESceneRenderGroupFlags InFlags)
```

AST · строки 335–338

```
336 Инициализирует — : Name(Forward<FString&&>(InName)) , Flags(InFlags)
338 Пустое тело функции.
```

<a id="sym-1541956"></a>

## FSceneRenderProcessor::FRenderNode::FRenderNode

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 347 · function

```
FSceneRenderProcessor::FRenderNode::FRenderNode(FSceneRenderer * InRenderer,FString && InName,FSceneRenderFunction && InFunction,FGroupNode * InGroup)
```

AST · строки 347–352

```
348 Инициализирует — : Renderer(InRenderer) , Name(Forward<FString&&>(InName)) , Function(Forward<FSceneRenderFunction&&>(InFunction)) , Group(InGroup)
352 Пустое тело функции.
```

<a id="sym-1541957"></a>

## FSceneRenderProcessor::FOp::Render

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 370 · function

```
FOp FSceneRenderProcessor::FOp::Render(FRenderNode * Data)
```

AST · строки 370–377

```
372 Вызывает check(Data)
373 Объявляет — FOp Op;
374 Записывает в Op.Type значение EType::Render
375 Записывает в Op.Data_Render значение Data
376 Возвращает Op
```

<a id="sym-1541958"></a>

## FSceneRenderProcessor::FOp::FunctionCall

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 379 · function

```
FOp FSceneRenderProcessor::FOp::FunctionCall(TUniqueFunction<void ()> * Data)
```

AST · строки 379–386

```
381 Вызывает check(Data)
382 Объявляет — FOp Op;
383 Записывает в Op.Type значение EType::FunctionCall
384 Записывает в Op.Data_FunctionCall значение Data
385 Возвращает Op
```

<a id="sym-1541959"></a>

## FSceneRenderProcessor::FOp::BeginGroup

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 388 · function

```
FOp FSceneRenderProcessor::FOp::BeginGroup(FGroupNode * Data)
```

AST · строки 388–395

```
390 Вызывает check(Data)
391 Объявляет — FOp Op;
392 Записывает в Op.Type значение EType::BeginGroup
393 Записывает в Op.Data_Group значение Data
394 Возвращает Op
```

<a id="sym-1541960"></a>

## FSceneRenderProcessor::FOp::EndGroup

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 397 · function

```
FOp FSceneRenderProcessor::FOp::EndGroup(FGroupNode * Data)
```

AST · строки 397–404

```
399 Вызывает check(Data)
400 Объявляет — FOp Op;
401 Записывает в Op.Type значение EType::EndGroup
402 Записывает в Op.Data_Group значение Data
403 Возвращает Op
```

<a id="sym-1541961"></a>

## FSceneRenderProcessor::FGroupEvent::Begin

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 425 · function

```
void FSceneRenderProcessor::FGroupEvent::Begin(FGroupNode * Group,FRHICommandList & RHICmdList,FGroupEventLocation Location)
```

AST · строки 425–442

```
427 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
428   Если (Group && IsLocationActive(Location))
431     Если (!Group->Name.IsEmpty())
433       Вызывает Event.Emplace(RHICmdList, RHI_BREADCRUMB_DESC_FORWARD_VALUES(TEXT("SceneRenderGroup"), TEXT("%s"), RHI_GPU_STAT_ARGS_NONE)(Group->Name))
436     Иначе
436       Если (!Group->RenderNodes.IsEmpty() && Group->RenderNodes.GetHead() != Group->RenderNodes.GetTail())
438         Вызывает Event.Emplace(RHICmdList, RHI_BREADCRUMB_DESC_FORWARD_VALUES(TEXT("SceneRenderGroup"), nullptr, RHI_GPU_STAT_ARGS_NONE)())
```

<a id="sym-1541962"></a>

## FSceneRenderProcessor::FGroupEvent::End

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 444 · function

```
void FSceneRenderProcessor::FGroupEvent::End(FRHICommandList & RHICmdList,FGroupEventLocation Location)
```

AST · строки 444–453

```
446 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
447   Если (IsLocationActive(Location) && Event)
449     Вызывает Event->End(RHICmdList)
450     Вызывает Event.Reset()
```

<a id="sym-1541963"></a>

## FSceneRenderProcessor::FGroupEvent::IsLocationActive

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 457 · function

```
bool FSceneRenderProcessor::FGroupEvent::IsLocationActive(FGroupEventLocation Location) const
```

AST · строки 457–464

```
461 Объявляет — const bool bRenderCommandsChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(RenderCommandsChannel);
462 Объявляет — const bool bGroupCommandLocation = Location == FGroupEventLocation::SceneRenderCommand;
463 Возвращает (bRenderCommandsChannelEnabled == bGroupCommandLocation)
```

<a id="sym-1541964"></a>

## FSceneRenderProcessor::FSceneRenderProcessor

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 471 · function

```
FSceneRenderProcessor::FSceneRenderProcessor(FScene * InScene)
```

AST · строки 471–473

```
472 Инициализирует — : Scene(InScene)
473 Пустое тело функции.
```

<a id="sym-1541965"></a>

## FSceneRenderProcessor::CreateSceneRenderers

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 475 · function

```
TArray<FSceneRenderer *,FConcurrentLinearArrayAllocator> FSceneRenderProcessor::CreateSceneRenderers(TConstArrayView<FSceneViewFamily * > ViewFamilies,FHitProxyConsumer * HitProxyConsumer,bool bAllowSplitScreenDebug) const
```

AST · строки 475–558

```
480 Если (!ViewFamilies.Num())
482   Возвращает {}
485 Ветка препроцессора — #if !UE_BUILD_SHIPPING
486   Объявляет — bool bSplitScreenDebug = false;
487   Объявляет — TArray<FSceneViewFamily*, TFixedAllocator<2>> DebugViewFamilyStorage;
488   Если (bAllowSplitScreenDebug && IsSplitScreenDebugEnabled(ViewFamilies))
490     Вызывает CreateSplitScreenDebugViewFamilies(*ViewFamilies[0], ViewFamilies, DebugViewFamilyStorage)
491     Записывает в bSplitScreenDebug значение true
495 Объявляет — const FSceneInterface* SceneInterface = ViewFamilies[0]->Scene;
496 Вызывает check(SceneInterface)
497 Вызывает check(SceneInterface->GetRenderScene() == Scene)
499 Объявляет — const EShadingPath ShadingPath = GetFeatureLevelShadingPath(SceneInterface->GetFeatureLevel());
501 Объявляет — TArray<FSceneRenderer*, FConcurrentLinearArrayAllocator> OutRenderers;
502 Вызывает OutRenderers.Reserve(ViewFamilies.Num())
504 Перебор — for (FSceneViewFamily* ViewFamily : ViewFamilies)
506   Вызывает check(ViewFamily)
507   Вызывает check(ViewFamily->Scene == SceneInterface)
509   Перебор — for (auto& ViewExtension : ViewFamily->ViewExtensions)
511     Вызывает ViewExtension->BeginRenderViewFamily(*ViewFamily)
514   Если (ShadingPath == EShadingPath::Deferred)
516     Вызывает OutRenderers.Add(new FDeferredShadingSceneRenderer(ViewFamily, HitProxyConsumer))
518   Иначе
520     Вызывает check(ShadingPath == EShadingPath::Mobile)
521     Вызывает OutRenderers.Add(new FMobileSceneRenderer(ViewFamily, HitProxyConsumer))
524   Перебор — for (auto& ViewExtension : ViewFamily->ViewExtensions)
526     Вызывает ViewExtension->PostCreateSceneRenderer(*ViewFamily, OutRenderers.Last())
533 Объявляет — FFXSystemInterface* FXSystem = nullptr;
534 Если (Scene && Scene->FXSystem && !Scene->FXSystem->IsPendingKill())
536   Записывает в FXSystem значение Scene->FXSystem
539 Перебор — for (FSceneRenderer* Renderer : OutRenderers)
541   Записывает в Renderer->Link.Head значение OutRenderers[0]
542   Записывает в Renderer->FXSystem значение FXSystem
545 Цикл — for (int32 Index = 1; Index < OutRenderers.Num(); ++Index)
547   Записывает в OutRenderers[Index - 1]->Link.Next значение OutRenderers[Index]
550 Ветка препроцессора — #if !UE_BUILD_SHIPPING
551   Если (bSplitScreenDebug)
553     Вызывает DestroySplitScreenDebugViewFamilies(ViewFamilies)
557 Возвращает OutRenderers
```

<a id="sym-1541966"></a>

## FSceneRenderProcessor::AddCommand

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 560 · function

```
void FSceneRenderProcessor::AddCommand(TUniqueFunction<void ()> && Function)
```

AST · строки 560–563

```
562 Вызывает Ops.Emplace(FOp::FunctionCall(Allocator.Create<TUniqueFunction<void()>>(MoveTemp(Function))))
```

<a id="sym-1541967"></a>

## FSceneRenderProcessor::AddRenderer

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 565 · function

```
void FSceneRenderProcessor::AddRenderer(FSceneRenderer * Renderer,FString && Name,FSceneRenderFunction && Function)
```

AST с фрагментами · строки 565–607

```
567 Вызывает check(Renderer)
568 Вызывает check(Renderer->Scene == Scene)
569 Вызывает check(Renderer->ViewFamily.Views.Num() > 0)
570 Вызывает check(Renderer->ViewFamily.Views[0])
571 Вызывает checkf(IsCompatible(Renderer->ViewFamily.EngineShowFlags), TEXT("Renderer contains show flags that are not compatible with other renderers that were previously added. ") TEXT("Use IsCompatible(...) to check if the show flags are compatible"))
575 Если (Renderers.IsEmpty())
577   Обновляет CommonShowFlags операцией |= с Renderer->ViewFamily.EngineShowFlags.HitProxies ? ESceneRenderCommonShowFlags::HitProxies : ESceneRenderCommonShowFlags::None
578   Обновляет CommonShowFlags операцией |= с Renderer->ViewFamily.EngineShowFlags.PathTracing ? ESceneRenderCommonShowFlags::PathTracing : ESceneRenderCommonShowFlags::None
581 Объявляет — FGroupNode* TailGroup = GroupNodes.GetTail();
583 Объявляет — FRenderNode* RenderNode = Allocator.Create<FRenderNode>( Renderer, Forward<FString&&>(Name), Forward<FSceneRenderFunction&&>(Function), TailGroup);
589 Если (TailGroup)
591   Вызывает TailGroup->RenderNodes.AddTail(RenderNode)
594 Вызывает Ops.Emplace(FOp::Render(RenderNode))
595 Вызывает Renderers.Emplace(Renderer)
597 Если (Renderer->ViewFamily.EngineShowFlags.Rendering)
599   Вызывает ActiveRenderers.Emplace(Renderer)
600   Вызывает ActiveViewFamilies.Emplace(&Renderer->ViewFamily)
601   Вызывает ActiveViews.Reserve(ActiveViews.Num() + Renderer->Views.Num())
602   Перебор — for (FViewInfo& View : Renderer->Views)
604     Вызывает ActiveViews.Emplace(&View)
```

<a id="sym-1541968"></a>

## FSceneRenderProcessor::BeginGroup

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 609 · function

```
void FSceneRenderProcessor::BeginGroup(FString && Name,ESceneRenderGroupFlags Flags)
```

AST · строки 609–616

```
611 Вызывает checkf(!bInsideGroup, TEXT("SceneRenderBuilderGroup scope %s is being nested with the group %s. Groups do not currently support nesting."), *GroupNodes.GetTail()->Name, *Name)
612 Объявляет — FGroupNode* Group = Allocator.Create<FGroupNode>(Forward<FString&&>(Name), Flags);
613 Вызывает GroupNodes.AddTail(Group)
614 Вызывает Ops.Emplace(FOp::BeginGroup(Group))
615 Записывает в bInsideGroup значение true
```

<a id="sym-1541969"></a>

## FSceneRenderProcessor::EndGroup

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 618 · function

```
void FSceneRenderProcessor::EndGroup()
```

AST · строки 618–623

```
620 Вызывает checkf(bInsideGroup, TEXT("EndGroup called without a matching BeginGroup"))
621 Вызывает Ops.Emplace(FOp::EndGroup(GroupNodes.GetTail()))
622 Записывает в bInsideGroup значение false
```

<a id="sym-1541970"></a>

## FSceneRenderProcessor::Execute

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 625 · prototype

```
void FSceneRenderProcessor::Execute()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541980)

<a id="sym-1541971"></a>

## FSceneRenderProcessor::GetAllocator

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 627 · function

```
FConcurrentLinearBulkObjectAllocator & FSceneRenderProcessor::GetAllocator()
```

Границы Ctags · строки 627–630

```
629 Возвращает Allocator
```

<a id="sym-1541972"></a>

## FSceneRenderProcessor::IsCompatible

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 632 · function

```
bool FSceneRenderProcessor::IsCompatible(const FEngineShowFlags & EngineShowFlags)
```

AST · строки 632–641

```
634 Если (Renderers.IsEmpty())
636   Возвращает true
639 Возвращает EnumHasAnyFlags(CommonShowFlags, ESceneRenderCommonShowFlags::HitProxies) == EngineShowFlags.HitProxies && EnumHasAnyFlags(CommonShowFlags, ESceneRenderCommonShowFlags::PathTracing) == EngineShowFlags.PathTracing
```

<a id="sym-1541973"></a>

## FSceneRenderProcessor::WaitForAsyncCleanupTask

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 643 · function

```
void FSceneRenderProcessor::WaitForAsyncCleanupTask()
```

AST · строки 643–651

```
645 Вызывает check(IsInRenderingThread())
646 Если (AsyncTasks.Cleanup)
648   Вызывает AsyncTasks.Cleanup->Wait()
649   Записывает в AsyncTasks.Cleanup значение {}
```

<a id="sym-1541974"></a>

## FSceneRenderProcessor::WaitForAsyncDeleteTask

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 653 · function

```
void FSceneRenderProcessor::WaitForAsyncDeleteTask()
```

AST · строки 653–661

```
655 Вызывает check(IsInRenderingThread())
656 Если (AsyncTasks.Delete)
658   Вызывает AsyncTasks.Delete->Wait()
659   Записывает в AsyncTasks значение {}
```

<a id="sym-1541975"></a>

## FSceneRenderProcessor::GetAsyncCleanupTask

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 663 · function

```
const FGraphEventRef & FSceneRenderProcessor::GetAsyncCleanupTask()
```

Границы Ctags · строки 663–666

```
665 Возвращает AsyncTasks.Cleanup
```

<a id="sym-1541976"></a>

## FSceneRenderProcessor::Cleanup

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 677 · prototype

```
void FSceneRenderProcessor::Cleanup(FRHICommandListImmediate & RHICmdList,FSceneRenderer * SceneRenderer)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541978)

<a id="sym-1541977"></a>

## CleanupSceneRenderer

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 703 · function

```
void CleanupSceneRenderer(FSceneRenderer * Renderer)
```

AST · строки 703–718

```
705 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CleanupSceneRenderer)
707 Перебор — for (auto* Pass : Renderer->DispatchedShadowDepthPasses)
709   Вызывает Pass->Cleanup()
712 Перебор — for (FViewInfo* View : Renderer->AllViews)
714   Вызывает View->Cleanup()
717 Вызывает ViewSnapshotCache::Destroy()
```

<a id="sym-1541978"></a>

## FSceneRenderProcessor::Cleanup

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 720 · function

```
void FSceneRenderProcessor::Cleanup(FRHICommandListImmediate & RHICmdList,FSceneRenderer * Renderer)
```

AST · строки 720–758

```
722 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Cleanup)
725 Вызывает FUniformExpressionCacheAsyncUpdateScope::WaitForTask()
727 Объявляет — const ESceneRenderCleanUpMode SceneRenderCleanUpMode = GetSceneRenderCleanUpMode();
729 Если (SceneRenderCleanUpMode == ESceneRenderCleanUpMode::Async)
731   Вызывает Renderer->GPUSceneDynamicContext.Release()
734   Если (AsyncTasks.Cleanup)
736     Вызывает AsyncTasks.Cleanup->Wait(ENamedThreads::GetRenderThread_Local())
739   Вызывает ViewSnapshotCache::Deallocate()
741   Записывает в AsyncTasks.Cleanup значение FFunctionGraphTask::CreateAndDispatchWhenReady([Renderer] { CleanupSceneRenderer(Renderer); }, TStatId(), &GRHICommandList.WaitOutstandingTasks)
747 Иначе
749   Вызывает WaitForAsyncDeleteTask()
750   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::WaitForOutstandingTasksOnly)
751   Вызывает ViewSnapshotCache::Deallocate()
752   Вызывает CleanupSceneRenderer(Renderer)
755 Вызывает GlobalDynamicBuffer::GarbageCollect()
756 Вызывает GPrimitiveIdVertexBufferPool.DiscardAll()
757 Вызывает FGraphicsMinimalPipelineStateId::ResetLocalPipelineIdTableSize()
```

<a id="sym-1541979"></a>

## FSceneRenderProcessor::Cleanup::__anon6f645cce0302

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 742 · function

```
FSceneRenderProcessor::Cleanup::__anon6f645cce0302
```

Лямбда AST · строки 742–745

```
741 Захват лямбды — [Renderer]
743 Вызывает CleanupSceneRenderer(Renderer)
```

<a id="sym-1541980"></a>

## FSceneRenderProcessor::Execute

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 760 · function

```
void FSceneRenderProcessor::Execute()
```

AST с фрагментами · строки 760–952

```
762 Вызывает checkf(!bInsideGroup, TEXT("FSceneRenderBuilder::Execute called within scene render group scope %s. You must end the scope first."), *GroupNodes.GetTail()->Name)
764 Ветка препроцессора — #if WITH_GPUDEBUGCRASH
765   Если (GRHIGlobals.TriggerGPUCrash != ERequestedGPUCrash::None)
767     Вызывает ENQUEUE_RENDER_COMMAND(ScheduleGPUDebugCrash)([] (FRHICommandListImmediate& RHICmdList) { TRACE_CPUPROFILER_EVENT_SCOPE(TriggerGPUCrash); FRDGBuilder GraphBuilder(RHICmdList); ScheduleGPUDebugCrash(GraphBuilder); GraphBuilder.Execute(); })
777 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
778 Объявляет — FUniformExpressionCacheAsyncUpdateScope AsyncUpdateScope;
779 Объявляет — TOptional<UE::RenderCore::DumpGPU::FDumpScope> GpuDumpScope;
780 Объявляет — TOptional<RenderCaptureInterface::FScopedCapture> GpuCaptureScope;
782 Перебор — for (FOp Op : Ops)
784   Выбор ветви — switch (Op.Type)
786     Ветка FOp::EType::BeginGroup
788       Объявляет — FGroupNode* Group = Op.Data_Group;
790       Если (EnumHasAnyFlags(Group->Flags, ESceneRenderGroupFlags::GpuCapture))
792         Вызывает GpuCaptureScope.Emplace(true, *Group->Name)
795       Если (EnumHasAnyFlags(Group->Flags, ESceneRenderGroupFlags::GpuDump))
797         Вызывает GpuDumpScope.Emplace()
800       Вызывает ENQUEUE_RENDER_COMMAND(SceneRenderBuilder_BeginGroup)([this, Group] (FRHICommandListImmediate& RHICmdList) { RenderState.Group = Group; RenderState.GroupEvent.Begin(Group, RHICmdList, FGroupEventLocation::GroupCommand); RenderState.FullPath += Group->Name; })
807       Выходит из ближайшего цикла или switch — break;
808     Ветка FOp::EType::EndGroup
810       Вызывает ENQUEUE_RENDER_COMMAND(SceneRenderBuilder_EndGroup)([this](FRHICommandListImmediate& RHICmdList) mutable { RenderState.GroupEvent.End(RHICmdList, FGroupEventLocation::GroupCommand); RenderState.Group = nullptr; RenderState.FullPath.Reset(); })
817       Вызывает GpuCaptureScope.Reset()
818       Вызывает GpuDumpScope.Reset()
820       Выходит из ближайшего цикла или switch — break;
821     Ветка FOp::EType::FunctionCall
823       Вызывает (*Op.Data_FunctionCall)()
825       Выходит из ближайшего цикла или switch — break;
826     Ветка FOp::EType::Render
828       Объявляет — FRenderNode& RenderNode = *Op.Data_Render;
830       Вызывает ENQUEUE_RENDER_COMMAND(SceneRenderBuilder_Render)([this, &RenderNode] (FRHICommandListImmediate& RHICmdList) { LLM_SCOPE(ELLMTag::SceneRender); RenderState.GroupEvent.Begin(RenderState.Group, RHICmdList, FGroupEventLocation::SceneRenderCommand); ON_SCOPE_EXIT { RenderState.GroupEvent.End(RHICmdList, FGroupEventLocation::SceneRenderCommand); }; RHI_BREADCRUMB_EVENT_CONDITIONAL_F(RHICmdList, !RenderNode.Name.IsEmpty(), "SceneRender", "SceneRender - %s", RenderNode.Name); RHI_BREADCRUMB_EVENT_CONDITIONAL(RHICmdList, RenderNode.Name.IsEmpty(), "SceneRender"); FSceneRenderer& Renderer = *RenderNode.Renderer; FDeferredUpdateResource::UpdateResources(RHICmdList); if (!RenderNode.Name.IsEmpty()) { RenderState.FullPath += TEXT("/"); RenderState.FullPath += RenderNode.Name; } const bool bFirstRenderer = !ActiveRenderers.IsEmpty() && RenderNode.Renderer == ActiveRenderers[0]; const bool bLastRenderer = !ActiveRenderers.IsEmpty() && RenderNode.Renderer == ActiveRenderers.Last(); TOptional<FSceneRenderUpdateInputs> SceneUpdateInputs; if (Renderer.ViewFamily.EngineShowFlags.Rendering && !RenderState.bSceneUpdateConsumed) { SceneUpdateInputs.Emplace(); SceneUpdateInputs->Scene = Scene; SceneUpdateInputs->FXSystem = Scene->FXSystem; SceneUpdateInputs->FeatureLevel = Scene->GetFeatureLevel(); SceneUpdateInputs->ShaderPlatform = Scene->GetShaderPlatform(); SceneUpdateInputs->GlobalShaderMap = GetGlobalShaderMap(SceneUpdateInputs->ShaderPlatform); SceneUpdateInputs->Renderers = ActiveRenderers; SceneUpdateInputs->ViewFamilies = ActiveViewFamilies; SceneUpdateInputs->Views = ActiveViews; SceneUpdateInputs->CommonShowFlags = CommonShowFlags; } const FSceneRenderFunctionInputs FunctionInputs(&Renderer, SceneUpdateInputs ? &SceneUpdateInputs.GetValue() : nullptr, *RenderNode.Name, *RenderState.FullPath); FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("%s", FunctionInputs.FullPath), ERDGBuilderFlags::Parallel, Scene->GetShaderPlatform()); FSceneRendererBase::SetActiveInstance(GraphBuilder, &Renderer); #if WITH_MGPU if (Renderer.ViewFamily.bForceCopyCrossGPU) { GraphBuilder.EnableForceCopyCrossGPU(); } #endif if (!Renderer.ViewFamily.EngineShowFlags.HitProxies) { VISUALIZE_TEXTURE_BEGIN_VIEW(Scene->GetFeatureLevel(), Renderer.Views[0].GetViewKey(), FunctionInputs.FullPath, Renderer.Views[0].bIsSceneCapture, Renderer.Views[0].bIsReflectionCapture); } bool bRenderCalled = false; if (Renderer.ViewFamily.EngineShowFlags.Rendering) { bRenderCalled = RenderNode.Function(GraphBuilder, FunctionInputs); } if (SceneUpdateInputs) { RenderState.bSceneUpdateConsumed |= bRenderCalled; } if (!Renderer.ViewFamily.EngineShowFlags.HitProxies) { VISUALIZE_TEXTURE_END_VIEW(); } if (!RenderNode.Name.IsEmpty()) { RenderState.FullPath.LeftChopInline(RenderNode.Name.Len() + 1, EAllowShrinking::No); } // The final graph builder is responsible for flushing resources. if (RenderNode.Renderer == Renderers.Last()) { GraphBuilder.SetFlushResourcesRHI(); } GraphBuilder.Execute(); Cleanup(RHICmdList, &Renderer); })
921       Выходит из ближайшего цикла или switch — break;
925 Вызывает ENQUEUE_RENDER_COMMAND(SceneRenderBuilder_End)([this](FRHICommandListImmediate& RHICmdList) mutable { const auto DeleteLambda = [this] { TRACE_CPUPROFILER_EVENT_SCOPE(FSceneRenderProcessor::DeleteSceneRenderers); for (FSceneRenderer* Renderer : Renderers) { delete Renderer; } delete this; }; if (GetSceneRenderCleanUpMode() == ESceneRenderCleanUpMode::Async) { FGraphEventArray Prereqs; Prereqs.Add(AsyncTasks.Cleanup); Prereqs.Add(AsyncTasks.Delete); AsyncTasks.Delete = FFunctionGraphTask::CreateAndDispatchWhenReady(DeleteLambda, TStatId(), &Prereqs); } else { DeleteLambda(); } })
```

<a id="sym-1541981"></a>

## FSceneRenderProcessor::Execute::__anon6f645cce0402

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 768 · function

```
FSceneRenderProcessor::Execute::__anon6f645cce0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 768–773

```
767 Захват лямбды — []
769 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TriggerGPUCrash)
770 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
771 Вызывает ScheduleGPUDebugCrash(GraphBuilder)
772 Вызывает GraphBuilder.Execute()
```

<a id="sym-1541982"></a>

## FSceneRenderProcessor::Execute::__anon6f645cce0502

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 801 · function

```
FSceneRenderProcessor::Execute::__anon6f645cce0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 801–805

```
800 Захват лямбды — [this, Group]
802 Записывает в RenderState.Group значение Group
803 Вызывает RenderState.GroupEvent.Begin(Group, RHICmdList, FGroupEventLocation::GroupCommand)
804 Обновляет RenderState.FullPath операцией += с Group->Name
```

<a id="sym-1541983"></a>

## FSceneRenderProcessor::Execute::__anon6f645cce0602

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 811 · function

```
FSceneRenderProcessor::Execute::__anon6f645cce0602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 811–815

```
810 Захват лямбды — [this]
812 Вызывает RenderState.GroupEvent.End(RHICmdList, FGroupEventLocation::GroupCommand)
813 Записывает в RenderState.Group значение nullptr
814 Вызывает RenderState.FullPath.Reset()
```

<a id="sym-1541984"></a>

## FSceneRenderProcessor::Execute::__anon6f645cce0702

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 831 · function

```
FSceneRenderProcessor::Execute::__anon6f645cce0702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 831–919

```
830 Захват лямбды — [this, &RenderNode]
832 Вызывает LLM_SCOPE(ELLMTag::SceneRender)
833 Вызывает RenderState.GroupEvent.Begin(RenderState.Group, RHICmdList, FGroupEventLocation::SceneRenderCommand)
835 Операция — ON_SCOPE_EXIT { RenderState.GroupEvent.End(RHICmdList, FGroupEventLocation::SceneRenderCommand); }
840 Вызывает RHI_BREADCRUMB_EVENT_CONDITIONAL_F(RHICmdList, !RenderNode.Name.IsEmpty(), "SceneRender", "SceneRender - %s", RenderNode.Name)
841 Вызывает RHI_BREADCRUMB_EVENT_CONDITIONAL(RHICmdList, RenderNode.Name.IsEmpty(), "SceneRender")
843 Объявляет — FSceneRenderer& Renderer = *RenderNode.Renderer;
844 Вызывает FDeferredUpdateResource::UpdateResources(RHICmdList)
846 Если (!RenderNode.Name.IsEmpty())
848   Обновляет RenderState.FullPath операцией += с TEXT("/")
849   Обновляет RenderState.FullPath операцией += с RenderNode.Name
852 Объявляет — const bool bFirstRenderer = !ActiveRenderers.IsEmpty() && RenderNode.Renderer == ActiveRenderers[0];
853 Объявляет — const bool bLastRenderer = !ActiveRenderers.IsEmpty() && RenderNode.Renderer == ActiveRenderers.Last();
855 Объявляет — TOptional<FSceneRenderUpdateInputs> SceneUpdateInputs;
857 Если (Renderer.ViewFamily.EngineShowFlags.Rendering && !RenderState.bSceneUpdateConsumed)
859   Вызывает SceneUpdateInputs.Emplace()
860   Записывает в SceneUpdateInputs->Scene значение Scene
861   Записывает в SceneUpdateInputs->FXSystem значение Scene->FXSystem
862   Записывает в SceneUpdateInputs->FeatureLevel значение Scene->GetFeatureLevel()
863   Записывает в SceneUpdateInputs->ShaderPlatform значение Scene->GetShaderPlatform()
864   Записывает в SceneUpdateInputs->GlobalShaderMap значение GetGlobalShaderMap(SceneUpdateInputs->ShaderPlatform)
865   Записывает в SceneUpdateInputs->Renderers значение ActiveRenderers
866   Записывает в SceneUpdateInputs->ViewFamilies значение ActiveViewFamilies
867   Записывает в SceneUpdateInputs->Views значение ActiveViews
868   Записывает в SceneUpdateInputs->CommonShowFlags значение CommonShowFlags
871 Объявляет — const FSceneRenderFunctionInputs FunctionInputs(&Renderer, SceneUpdateInputs ? &SceneUpdateInputs.GetValue() : nullptr, *RenderNode.Name, *RenderState.FullPath);
873 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("%s", FunctionInputs.FullPath), ERDGBuilderFlags::Parallel, Scene->GetShaderPlatform());
874 Вызывает FSceneRendererBase::SetActiveInstance(GraphBuilder, &Renderer)
876 Ветка препроцессора — #if WITH_MGPU
877   Если (Renderer.ViewFamily.bForceCopyCrossGPU)
879     Вызывает GraphBuilder.EnableForceCopyCrossGPU()
883 Если (!Renderer.ViewFamily.EngineShowFlags.HitProxies)
885   Вызывает VISUALIZE_TEXTURE_BEGIN_VIEW(Scene->GetFeatureLevel(), Renderer.Views[0].GetViewKey(), FunctionInputs.FullPath, Renderer.Views[0].bIsSceneCapture, Renderer.Views[0].bIsReflectionCapture)
888 Объявляет — bool bRenderCalled = false;
890 Если (Renderer.ViewFamily.EngineShowFlags.Rendering)
892   Записывает в bRenderCalled значение RenderNode.Function(GraphBuilder, FunctionInputs)
895 Если (SceneUpdateInputs)
897   Обновляет RenderState.bSceneUpdateConsumed операцией |= с bRenderCalled
900 Если (!Renderer.ViewFamily.EngineShowFlags.HitProxies)
902   Вызывает VISUALIZE_TEXTURE_END_VIEW()
905 Если (!RenderNode.Name.IsEmpty())
907   Вызывает RenderState.FullPath.LeftChopInline(RenderNode.Name.Len() + 1, EAllowShrinking::No)
911 Если (RenderNode.Renderer == Renderers.Last())
913   Вызывает GraphBuilder.SetFlushResourcesRHI()
916 Вызывает GraphBuilder.Execute()
918 Вызывает Cleanup(RHICmdList, &Renderer)
```

<a id="sym-1541985"></a>

## FSceneRenderProcessor::Execute::__anon6f645cce0802

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 926 · function

```
FSceneRenderProcessor::Execute::__anon6f645cce0802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 926–949

```
925 Захват лямбды — [this]
927 Объявляет — const auto DeleteLambda = [this] { TRACE_CPUPROFILER_EVENT_SCOPE(FSceneRenderProcessor::DeleteSceneRenderers); for (FSceneRenderer* Renderer : Renderers) { delete Renderer; } delete this; };
937 Если (GetSceneRenderCleanUpMode() == ESceneRenderCleanUpMode::Async)
939   Объявляет — FGraphEventArray Prereqs;
940   Вызывает Prereqs.Add(AsyncTasks.Cleanup)
941   Вызывает Prereqs.Add(AsyncTasks.Delete)
943   Записывает в AsyncTasks.Delete значение FFunctionGraphTask::CreateAndDispatchWhenReady(DeleteLambda, TStatId(), &Prereqs)
945 Иначе
947   Вызывает DeleteLambda()
```

<a id="sym-1541986"></a>

## FSceneRenderProcessor::Execute::__anon6f645cce0802::__anon6f645cce0902

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 928 · function

```
FSceneRenderProcessor::Execute::__anon6f645cce0802::__anon6f645cce0902
```

Лямбда AST · строки 928–935

```
927 Захват лямбды — [this]
929 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneRenderProcessor::DeleteSceneRenderers)
930 Перебор — for (FSceneRenderer* Renderer : Renderers)
932   Операция — delete Renderer
934 Операция — delete this
```

<a id="sym-1541987"></a>

## FSceneRenderBuilder::CreateSceneRenderers

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 963 · function

```
TArray<FSceneRenderer *,FConcurrentLinearArrayAllocator> FSceneRenderBuilder::CreateSceneRenderers(TConstArrayView<FSceneViewFamily * > ViewFamilies,FHitProxyConsumer * HitProxyConsumer,bool bAllowSplitScreenDebug)
```

AST · строки 963–976

```
968 Вызывает LazyInit()
969 Объявляет — TArray<FSceneRenderer*, FConcurrentLinearArrayAllocator> Renderers = Processor->CreateSceneRenderers(ViewFamilies, HitProxyConsumer, bAllowSplitScreenDebug);
971 Ветка препроцессора — #if DO_CHECK
972   Вызывает PersistentState->RenderersToAdd.Append(Renderers)
975 Возвращает Renderers
```

<a id="sym-1541988"></a>

## FSceneRenderBuilder::CreateSceneRenderer

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 978 · function

```
FSceneRenderer * FSceneRenderBuilder::CreateSceneRenderer(FSceneViewFamily * ViewFamily)
```

AST · строки 978–982

```
980 Объявляет — const bool bAllowSplitScreenDebug = false;
981 Возвращает CreateSceneRenderers(MakeArrayView({ ViewFamily }), nullptr, bAllowSplitScreenDebug)[0]
```

<a id="sym-1541989"></a>

## FSceneRenderBuilder::CreateLinkedSceneRenderers

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 984 · function

```
TArray<FSceneRenderer *,FConcurrentLinearArrayAllocator> FSceneRenderBuilder::CreateLinkedSceneRenderers(TConstArrayView<FSceneViewFamily * > ViewFamilies,FHitProxyConsumer * HitProxyConsumer)
```

AST · строки 984–990

```
988 Объявляет — const bool bAllowSplitScreenDebug = true;
989 Возвращает CreateSceneRenderers(ViewFamilies, HitProxyConsumer, bAllowSplitScreenDebug)
```

<a id="sym-1541990"></a>

## FSceneRenderBuilder::FSceneRenderBuilder

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 992 · function

```
FSceneRenderBuilder::FSceneRenderBuilder(FSceneInterface * InScene)
```

AST · строки 992–995

```
993 Инициализирует — : Scene(InScene->GetRenderScene()) , PersistentState(new FPersistentState)
995 Пустое тело функции.
```

<a id="sym-1541991"></a>

## FSceneRenderBuilder::~FSceneRenderBuilder

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 997 · function

```
FSceneRenderBuilder::~FSceneRenderBuilder()
```

AST · строки 997–1017

```
999 Если (PersistentState)
1001   Ветка препроцессора — #if DO_CHECK
1002     Вызывает checkf(PersistentState->RenderersToAdd.IsEmpty(), TEXT("FSceneRenderBuilder::Execute called but %d renderers were not added."), PersistentState->RenderersToAdd.Num())
1004   Операция — delete PersistentState
1005   Записывает в PersistentState значение nullptr
1008 Если (Processor)
1010   Ветка препроцессора — #if !USE_NULL_RHI
1011     Вызывает checkf(false, TEXT("SceneRenderBuilder is being destructed without having called Execute."))
1014   Операция — delete Processor
1015   Записывает в Processor значение nullptr
```

<a id="sym-1541992"></a>

## FSceneRenderBuilder::LazyInit

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1019 · function

```
void FSceneRenderBuilder::LazyInit()
```

AST · строки 1019–1025

```
1021 Если (!Processor)
1023   Записывает в Processor значение new FSceneRenderProcessor(Scene)
```

<a id="sym-1541993"></a>

## FSceneRenderBuilder::AddCommand

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1027 · function

```
void FSceneRenderBuilder::AddCommand(TUniqueFunction<void ()> && Function)
```

AST · строки 1027–1033

```
1029 Ветка препроцессора — #if !USE_NULL_RHI
1030   Вызывает LazyInit()
1031   Вызывает Processor->AddCommand(MoveTemp(Function))
```

<a id="sym-1541994"></a>

## FSceneRenderBuilder::AddRenderer

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1035 · function

```
void FSceneRenderBuilder::AddRenderer(FSceneRenderer * Renderer,FString && Name,FSceneRenderFunction && Function)
```

AST · строки 1035–1056

```
1037 Ветка препроцессора — #if !USE_NULL_RHI
1038   Вызывает LazyInit()
1040   Ветка препроцессора — #if DO_CHECK
1041     Объявляет — bool bFoundRenderer = false;
1042     Цикл — for (int32 Index = 0; Index < PersistentState->RenderersToAdd.Num(); ++Index)
1044       Если (PersistentState->RenderersToAdd[Index] == Renderer)
1046         Вызывает PersistentState->RenderersToAdd.RemoveAtSwap(Index, EAllowShrinking::No)
1047         Записывает в bFoundRenderer значение true
1048         Выходит из ближайшего цикла или switch — break;
1051     Вызывает checkf(bFoundRenderer, TEXT("Renderer being added was not created with this scene render builder or is being added twice."))
1054   Вызывает Processor->AddRenderer(Renderer, Forward<FString&&>(Name), MoveTemp(Function))
```

<a id="sym-1541995"></a>

## FSceneRenderBuilder::BeginGroup

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1058 · function

```
void FSceneRenderBuilder::BeginGroup(FString && Name,ESceneRenderGroupFlags Flags)
```

AST · строки 1058–1070

```
1060 Ветка препроцессора — #if !USE_NULL_RHI
1062   Если (EnumHasAnyFlags(Flags, ESceneRenderGroupFlags::GpuCapture) || !(WITH_ENGINE && WITH_DUMPGPU) || FRDGBuilder::IsDumpingFrame())
1064     Вызывает EnumRemoveFlags(Flags, ESceneRenderGroupFlags::GpuDump)
1067   Вызывает LazyInit()
1068   Вызывает Processor->BeginGroup(Forward<FString&&>(Name), Flags)
```

<a id="sym-1541996"></a>

## FSceneRenderBuilder::EndGroup

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1072 · function

```
void FSceneRenderBuilder::EndGroup()
```

AST · строки 1072–1078

```
1074 Ветка препроцессора — #if !USE_NULL_RHI
1075   Вызывает checkf(Processor, TEXT("EndGroup called on an empty scene render builder."))
1076   Вызывает Processor->EndGroup()
```

<a id="sym-1541997"></a>

## FSceneRenderBuilder::Execute

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1080 · function

```
void FSceneRenderBuilder::Execute()
```

AST · строки 1080–1089

```
1082 Ветка препроцессора — #if !USE_NULL_RHI
1083   Если (Processor)
1085     Вызывает Processor->Execute()
1086     Записывает в Processor значение nullptr
```

<a id="sym-1541998"></a>

## FSceneRenderBuilder::GetAllocator

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1091 · function

```
FConcurrentLinearBulkObjectAllocator & FSceneRenderBuilder::GetAllocator()
```

Границы Ctags · строки 1091–1095

```
1093 Вызывает LazyInit()
1094 Возвращает Processor->GetAllocator()
```

<a id="sym-1541999"></a>

## FSceneRenderBuilder::IsCompatible

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1097 · function

```
bool FSceneRenderBuilder::IsCompatible(const FEngineShowFlags & EngineShowFlags) const
```

AST · строки 1097–1104

```
1099 Если (Processor)
1101   Возвращает Processor->IsCompatible(EngineShowFlags)
1103 Возвращает true
```

<a id="sym-1542000"></a>

## FSceneRenderBuilder::WaitForAsyncDeleteTask

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1106 · function

```
void FSceneRenderBuilder::WaitForAsyncDeleteTask()
```

Передаёт управление FSceneRenderProcessor::WaitForAsyncDeleteTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1106–1109

```
1108 Вызывает FSceneRenderProcessor::WaitForAsyncDeleteTask()
```

