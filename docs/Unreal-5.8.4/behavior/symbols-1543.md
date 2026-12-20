# Записи 1542001–1543000

[По модулям](README.md) · [Предыдущий том](symbols-1542.md) · [Следующий том](symbols-1544.md)

<a id="sym-1542001"></a>

## FSceneRenderBuilder::WaitForAsyncCleanupTask

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1111 · function

```
void FSceneRenderBuilder::WaitForAsyncCleanupTask()
```

Передаёт управление FSceneRenderProcessor::WaitForAsyncCleanupTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1111–1114

```
1113 Вызывает FSceneRenderProcessor::WaitForAsyncCleanupTask()
```

<a id="sym-1542002"></a>

## FSceneRenderBuilder::GetAsyncCleanupTask

Source/Runtime/Renderer/Private/SceneRenderBuilder.cpp, строка 1116 · function

```
const FGraphEventRef & FSceneRenderBuilder::GetAsyncCleanupTask()
```

Возвращает результат FSceneRenderProcessor::GetAsyncCleanupTask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1116–1119

```
1118 Возвращает FSceneRenderProcessor::GetAsyncCleanupTask()
```

<a id="sym-1542003"></a>

## FSceneRenderBuilder::FSceneRenderBuilder

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 15 · prototype

```
FSceneRenderBuilder::FSceneRenderBuilder(FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541990)

<a id="sym-1542004"></a>

## FSceneRenderBuilder::FSceneRenderBuilder

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 16 · prototype

```
FSceneRenderBuilder::FSceneRenderBuilder(const FSceneRenderBuilder &)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1542005"></a>

## FSceneRenderBuilder::operator =

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 17 · prototype

```
FSceneRenderBuilder & FSceneRenderBuilder::operator =(const FSceneRenderBuilder &)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1542006"></a>

## FSceneRenderBuilder::FSceneRenderBuilder

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 19 · function

```
FSceneRenderBuilder::FSceneRenderBuilder(FSceneRenderBuilder && RHS)
```

AST · строки 19–22

```
21 Записывает в *this значение MoveTemp(RHS)
```

<a id="sym-1542007"></a>

## FSceneRenderBuilder::operator =

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 24 · function

```
FSceneRenderBuilder & FSceneRenderBuilder::operator =(FSceneRenderBuilder && RHS)
```

Границы Ctags · строки 24–33

```
27 Записывает в Scene значение RHS.Scene
28 Записывает в Processor значение RHS.Processor
29 Записывает в PersistentState значение RHS.PersistentState
30 Записывает в RHS.Processor значение nullptr
31 Записывает в RHS.PersistentState значение nullptr
32 Возвращает *this
```

<a id="sym-1542008"></a>

## FSceneRenderBuilder::CreateSceneRenderer

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 40 · prototype

```
FSceneRenderer * FSceneRenderBuilder::CreateSceneRenderer(FSceneViewFamily * ViewFamily)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541988)

<a id="sym-1542009"></a>

## FSceneRenderBuilder::CreateLinkedSceneRenderers

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 41 · prototype

```
TArray<FSceneRenderer *,FConcurrentLinearArrayAllocator> FSceneRenderBuilder::CreateLinkedSceneRenderers(TConstArrayView<FSceneViewFamily * > ViewFamilies,FHitProxyConsumer * HitProxyConsumer)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541989)

<a id="sym-1542010"></a>

## FSceneRenderBuilder::AddCommand

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 44 · prototype

```
void FSceneRenderBuilder::AddCommand(TUniqueFunction<void ()> && Function)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541993)

<a id="sym-1542011"></a>

## FSceneRenderBuilder::AddRenderer

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 45 · prototype

```
void FSceneRenderBuilder::AddRenderer(FSceneRenderer * Renderer,FString && Name,FSceneRenderFunction && Function)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541994)

<a id="sym-1542012"></a>

## FSceneRenderBuilder::IsCompatible

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 47 · prototype

```
bool FSceneRenderBuilder::IsCompatible(const FEngineShowFlags & EngineShowFlags) const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541999)

<a id="sym-1542013"></a>

## FSceneRenderBuilder::Execute

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 48 · prototype

```
void FSceneRenderBuilder::Execute()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541997)

<a id="sym-1542014"></a>

## FSceneRenderBuilder::GetAllocator

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 49 · prototype

```
FConcurrentLinearBulkObjectAllocator & FSceneRenderBuilder::GetAllocator()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541998)

<a id="sym-1542015"></a>

## FSceneRenderBuilder::FlushIfIncompatible

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 53 · function

```
void FSceneRenderBuilder::FlushIfIncompatible(const FEngineShowFlags & EngineShowFlags)
```

AST · строки 53–59

```
55 Если (!IsCompatible(EngineShowFlags))
57   Вызывает Execute()
```

<a id="sym-1542016"></a>

## FSceneRenderBuilder::WaitForAsyncCleanupTask

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 61 · prototype

```
void FSceneRenderBuilder::WaitForAsyncCleanupTask()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542001)

<a id="sym-1542017"></a>

## FSceneRenderBuilder::WaitForAsyncDeleteTask

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 62 · prototype

```
void FSceneRenderBuilder::WaitForAsyncDeleteTask()
```

[Разбор связанной реализации](symbols-1542.md#sym-1542000)

<a id="sym-1542018"></a>

## FSceneRenderBuilder::GetAsyncCleanupTask

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 64 · prototype

```
const FGraphEventRef & FSceneRenderBuilder::GetAsyncCleanupTask()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542002)

<a id="sym-1542019"></a>

## FSceneRenderBuilder::LazyInit

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 67 · prototype

```
void FSceneRenderBuilder::LazyInit()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541992)

<a id="sym-1542020"></a>

## FSceneRenderBuilder::BeginGroup

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 68 · prototype

```
void FSceneRenderBuilder::BeginGroup(FString && Name,ESceneRenderGroupFlags Flags)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541995)

<a id="sym-1542021"></a>

## FSceneRenderBuilder::EndGroup

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 69 · prototype

```
void FSceneRenderBuilder::EndGroup()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541996)

<a id="sym-1542022"></a>

## FSceneRenderBuilder::CreateSceneRenderers

Source/Runtime/Renderer/Private/SceneRenderBuilder.h, строка 71 · prototype

```
TArray<FSceneRenderer *,FConcurrentLinearArrayAllocator> FSceneRenderBuilder::CreateSceneRenderers(TConstArrayView<FSceneViewFamily * > ViewFamilies,FHitProxyConsumer * HitProxyConsumer,bool bAllowSplitScreenDebug)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541987)

<a id="sym-1542023"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 245 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneCapture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1542024"></a>

## UseCachedMeshDrawCommands

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 282 · function

```
bool UseCachedMeshDrawCommands()
```

AST · строки 282–285

```
284 Возвращает CVarCachedMeshDrawCommands.GetValueOnRenderThread() > 0
```

<a id="sym-1542025"></a>

## UseCachedMeshDrawCommands_AnyThread

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 287 · function

```
bool UseCachedMeshDrawCommands_AnyThread()
```

AST · строки 287–290

```
289 Возвращает CVarCachedMeshDrawCommands.GetValueOnAnyThread() > 0
```

<a id="sym-1542026"></a>

## IsDynamicInstancingEnabled

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 305 · function

```
bool IsDynamicInstancingEnabled(ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 305–309

```
307 Возвращает CVarMeshDrawCommandsDynamicInstancing.GetValueOnRenderThread() > 0 && UseGPUScene(GShaderPlatformForFeatureLevel[FeatureLevel])
```

<a id="sym-1542027"></a>

## GetMaxNumReflectionCaptures

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 312 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 GetMaxNumReflectionCaptures(EShaderPlatform ShaderPlatform)
```

AST · строки 312–315

```
314 Возвращает IsMobilePlatform(ShaderPlatform) ? GMobileMaxNumReflectionCaptures : GMaxNumReflectionCaptures
```

<a id="sym-1542028"></a>

## CleanupOcclusionSubmittedFence

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 606 · function

```
void CleanupOcclusionSubmittedFence()
```

AST · строки 606–612

```
608 Перебор — for (FOcclusionSubmittedFenceState& FenceState : FSceneRenderer::OcclusionSubmittedFence)
610   Записывает в FenceState.Fence значение nullptr
```

<a id="sym-1542029"></a>

## GetTranslucencyLightingVolumeDim

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 614 · prototype

```
int32 GetTranslucencyLightingVolumeDim()
```

Реализация для этой записи пока не установлена.

<a id="sym-1542030"></a>

## GetSubstrateEnabledUseRoughRefraction

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 615 · prototype

```
bool GetSubstrateEnabledUseRoughRefraction()
```

Реализация для этой записи пока не установлена.

<a id="sym-1542031"></a>

## FVisibleLightInfo::FindVirtualShadowMapShadowClipmapForView

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 678 · function

```
TSharedPtr<FVirtualShadowMapClipmap> FVisibleLightInfo::FindVirtualShadowMapShadowClipmapForView(const FViewInfo * View) const
```

AST · строки 678–696

```
680 Перебор — for (const auto& Clipmap : VirtualShadowMapClipmaps)
682   Если (Clipmap->GetDependentView() == View)
684     Возвращает Clipmap
690 Если (!IStereoRendering::IsAPrimaryView(*View) && VirtualShadowMapClipmaps.Num() > 0)
692   Возвращает VirtualShadowMapClipmaps[0]
695 Возвращает TSharedPtr<FVirtualShadowMapClipmap>()
```

<a id="sym-1542032"></a>

## FVisibleLightInfo::GetVirtualShadowMapId

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 698 · function

```
int32 FVisibleLightInfo::GetVirtualShadowMapId(const FViewInfo * View) const
```

AST · строки 698–722

```
700 Если (VirtualShadowMapClipmaps.Num())
702   Объявляет — TSharedPtr<FVirtualShadowMapClipmap> Clipmap = FindVirtualShadowMapShadowClipmapForView(View);
703   Возвращает Clipmap.IsValid() ? Clipmap->GetVirtualShadowMapId() : INDEX_NONE
705 Иначе
709   Цикл — for (int32 ShadowIndex = 0; ShadowIndex < AllProjectedShadows.Num(); ShadowIndex++)
711     Объявляет — const FProjectedShadowInfo* ProjectedShadowInfo = AllProjectedShadows[ShadowIndex];
712     Если (ProjectedShadowInfo->VirtualShadowMapPerLightCacheEntry.IsValid())
715       Вызывает check(ProjectedShadowInfo->VirtualShadowMapPerLightCacheEntry->GetVirtualShadowMapId() >= 0)
716       Возвращает ProjectedShadowInfo->VirtualShadowMapPerLightCacheEntry->GetVirtualShadowMapId()
720   Возвращает INDEX_NONE
```

<a id="sym-1542033"></a>

## FVisibleLightInfo::ContainsOnlyVirtualShadowMaps

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 724 · function

```
bool FVisibleLightInfo::ContainsOnlyVirtualShadowMaps() const
```

AST · строки 724–736

```
726 Цикл — for (int32 ShadowIndex=0; ShadowIndex < AllProjectedShadows.Num(); ++ShadowIndex)
729   Объявляет — const FProjectedShadowInfo* ProjectedShadowInfo = AllProjectedShadows[ShadowIndex];
730   Если (ProjectedShadowInfo->bAllocated && !ProjectedShadowInfo->HasVirtualShadowMap())
732     Возвращает false
735 Возвращает true
```

<a id="sym-1542034"></a>

## __anon7f4b3a850111::FScreenPercentageHellDriver::FScreenPercentageHellDriver

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 750 · function

```
__anon7f4b3a850111::FScreenPercentageHellDriver::FScreenPercentageHellDriver(const FSceneViewFamily & InViewFamily)
```

AST · строки 750–762

```
751 Инициализирует — : ViewFamily(InViewFamily)
753 Если (InViewFamily.GetTemporalUpscalerInterface())
755   Записывает в MinResolutionFraction значение InViewFamily.GetTemporalUpscalerInterface()->GetMinUpsampleResolutionFraction()
756   Записывает в MaxResolutionFraction значение InViewFamily.GetTemporalUpscalerInterface()->GetMaxUpsampleResolutionFraction()
759 Вызывает check(MinResolutionFraction <= MaxResolutionFraction)
760 Вызывает check(MinResolutionFraction > 0.0f)
761 Вызывает check(MaxResolutionFraction > 0.0f)
```

<a id="sym-1542035"></a>

## __anon7f4b3a850111::FScreenPercentageHellDriver::GetResolutionFractionsUpperBound

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 764 · function

```
DynamicRenderScaling::TMap<float> __anon7f4b3a850111::FScreenPercentageHellDriver::GetResolutionFractionsUpperBound() const
```

AST · строки 764–772

```
766 Объявляет — DynamicRenderScaling::TMap<float> ResolutionFractions;
767 Если (ViewFamily.EngineShowFlags.ScreenPercentage)
769   Записывает в ResolutionFractions[GDynamicPrimaryResolutionFraction] значение MaxResolutionFraction
771 Возвращает ResolutionFractions
```

<a id="sym-1542036"></a>

## __anon7f4b3a850111::FScreenPercentageHellDriver::Fork_GameThread

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 774 · function

```
ISceneViewFamilyScreenPercentage * __anon7f4b3a850111::FScreenPercentageHellDriver::Fork_GameThread(const class FSceneViewFamily & ForkedViewFamily) const
```

AST · строки 774–785

```
776 Вызывает check(IsInGameThread())
778 Если (ForkedViewFamily.Views[0]->State)
780   Возвращает new FScreenPercentageHellDriver(ForkedViewFamily)
783 Возвращает new FLegacyScreenPercentageDriver( ForkedViewFamily, /* GlobalResolutionFraction = */ MaxResolutionFraction)
```

<a id="sym-1542037"></a>

## __anon7f4b3a850111::FScreenPercentageHellDriver::GetResolutionFractions_RenderThread

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 787 · function

```
DynamicRenderScaling::TMap<float> __anon7f4b3a850111::FScreenPercentageHellDriver::GetResolutionFractions_RenderThread() const
```

AST · строки 787–806

```
789 Вызывает check(IsInParallelRenderingThread())
791 Объявляет — uint32 FrameId = 0;
793 Объявляет — const FSceneViewState* ViewState = static_cast<const FSceneViewState*>(ViewFamily.Views[0]->State);
794 Если (ViewState)
796   Записывает в FrameId значение ViewState->GetFrameIndex(8)
799 Объявляет — DynamicRenderScaling::TMap<float> ResolutionFractions;
800 Если (ViewFamily.EngineShowFlags.ScreenPercentage)
802   Записывает в ResolutionFractions[GDynamicPrimaryResolutionFraction] значение FrameId == 0 ? MaxResolutionFraction : FMath::Lerp(MinResolutionFraction, MaxResolutionFraction, 0.5f + 0.5f * FMath::Cos((FrameId + 0.25) * PI / 8))
805 Возвращает ResolutionFractions
```

<a id="sym-1542038"></a>

## FFastVramConfig::FFastVramConfig

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 818 · function

```
FFastVramConfig::FFastVramConfig()
```

Передаёт управление FMemory::Memset с аргументами *this, 0. Сам вызов записан как отдельная инструкция.

AST · строки 818–821

```
820 Вызывает FMemory::Memset(*this, 0)
```

<a id="sym-1542039"></a>

## FFastVramConfig::Update

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 823 · function

```
void FFastVramConfig::Update()
```

AST · строки 823–880

```
825 Записывает в bDirty значение false
826 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_GBufferA, GBufferA)
827 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_GBufferB, GBufferB)
828 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_GBufferC, GBufferC)
829 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_GBufferD, GBufferD)
830 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_GBufferE, GBufferE)
831 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_GBufferF, GBufferF)
832 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_GBufferVelocity, GBufferVelocity)
833 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_HZB, HZB)
834 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_SceneDepth, SceneDepth)
835 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_SceneColor, SceneColor)
836 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_Bloom, Bloom)
837 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_BokehDOF, BokehDOF)
838 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_CircleDOF, CircleDOF)
839 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_CombineLUTs, CombineLUTs)
840 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_Downsample, Downsample)
841 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_EyeAdaptation, EyeAdaptation)
842 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_Histogram, Histogram)
843 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_HistogramReduce, HistogramReduce)
844 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_VelocityFlat, VelocityFlat)
845 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_VelocityMax, VelocityMax)
846 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_MotionBlur, MotionBlur)
847 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_Tonemap, Tonemap)
848 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_Upscale, Upscale)
849 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DistanceFieldNormal, DistanceFieldNormal)
850 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DistanceFieldAOHistory, DistanceFieldAOHistory)
851 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DistanceFieldAODownsampledBentNormal, DistanceFieldAODownsampledBentNormal)
852 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DistanceFieldAOBentNormal, DistanceFieldAOBentNormal)
853 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DistanceFieldIrradiance, DistanceFieldIrradiance)
854 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DistanceFieldShadows, DistanceFieldShadows)
855 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_Distortion, Distortion)
856 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_ScreenSpaceShadowMask, ScreenSpaceShadowMask)
857 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_VolumetricFog, VolumetricFog)
858 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_SeparateTranslucency, SeparateTranslucency)
859 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_SeparateTranslucencyModulate, SeparateTranslucencyModulate)
860 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_ScreenSpaceAO, ScreenSpaceAO)
861 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_SSR, SSR)
862 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DBufferA, DBufferA)
863 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DBufferB, DBufferB)
864 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DBufferC, DBufferC)
865 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DBufferMask, DBufferMask)
866 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DOFSetup, DOFSetup)
867 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DOFReduce, DOFReduce)
868 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_DOFPostfilter, DOFPostfilter)
869 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_CustomDepth, CustomDepth)
870 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_ShadowPointLight, ShadowPointLight)
871 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_ShadowPerObject, ShadowPerObject)
872 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_ShadowCSM, ShadowCSM)
873 Обновляет bDirty операцией |= с UpdateTextureFlagFromCVar(CVarFastVRam_PostProcessMaterial, PostProcessMaterial)
875 Обновляет bDirty операцией |= с UpdateBufferFlagFromCVar(CVarFastVRam_DistanceFieldCulledObjectBuffers, DistanceFieldCulledObjectBuffers)
876 Обновляет bDirty операцией |= с UpdateBufferFlagFromCVar(CVarFastVRam_DistanceFieldTileIntersectionResources, DistanceFieldTileIntersectionResources)
877 Обновляет bDirty операцией |= с UpdateBufferFlagFromCVar(CVarFastVRam_DistanceFieldAOScreenGridResources, DistanceFieldAOScreenGridResources)
878 Обновляет bDirty операцией |= с UpdateBufferFlagFromCVar(CVarFastVRam_ForwardLightingCullingResources, ForwardLightingCullingResources)
879 Обновляет bDirty операцией |= с UpdateBufferFlagFromCVar(CVarFastVRam_GlobalDistanceFieldCullGridBuffers, GlobalDistanceFieldCullGridBuffers)
```

<a id="sym-1542040"></a>

## FFastVramConfig::UpdateTextureFlagFromCVar

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 882 · function

```
bool FFastVramConfig::UpdateTextureFlagFromCVar(TAutoConsoleVariable<int32> & CVar,ETextureCreateFlags & InOutValue)
```

AST · строки 882–896

```
884 Объявляет — ETextureCreateFlags OldValue = InOutValue;
885 Объявляет — int32 CVarValue = CVar.GetValueOnRenderThread();
886 Записывает в InOutValue значение TexCreate_None
887 Если (CVarValue == 1)
889   Записывает в InOutValue значение TexCreate_FastVRAM
891 Иначе
891   Если (CVarValue == 2)
893     Записывает в InOutValue значение TexCreate_FastVRAM | TexCreate_FastVRAMPartialAlloc
895 Возвращает OldValue != InOutValue
```

<a id="sym-1542041"></a>

## FFastVramConfig::UpdateBufferFlagFromCVar

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 898 · function

```
bool FFastVramConfig::UpdateBufferFlagFromCVar(TAutoConsoleVariable<int32> & CVar,EBufferUsageFlags & InOutValue)
```

AST · строки 898–903

```
900 Объявляет — EBufferUsageFlags OldValue = InOutValue;
901 Записывает в InOutValue значение CVar.GetValueOnRenderThread() ? ( BUF_FastVRAM ) : BUF_None
902 Возвращает OldValue != InOutValue
```

<a id="sym-1542042"></a>

## FRDGParallelCommandListSet::SetStateOnCommandList

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 909 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FRDGParallelCommandListSet::SetStateOnCommandList(FRHICommandList & RHICmdList)
```

AST · строки 909–917

```
911 Вызывает FParallelCommandListSet::SetStateOnCommandList(RHICmdList)
912 Вызывает Bindings.SetOnCommandList(RHICmdList)
913 Если (bHasRenderPasses)
915   Вызывает FSceneRenderer::SetStereoViewport(RHICmdList, View, ViewportScale)
```

<a id="sym-1542043"></a>

## FParallelCommandListSet::FParallelCommandListSet

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 919 · function

```
FParallelCommandListSet::FParallelCommandListSet(const FRDGPass * InPass,const FViewInfo & InView,FRHICommandListImmediate & InParentCmdList,bool bInHasRenderPasses)
```

AST · строки 919–929

```
920 Инициализирует — : Pass(InPass) , View(InView) , ParentCmdList(InParentCmdList) , NumAlloc(0) , bHasRenderPasses(bInHasRenderPasses)
926 Записывает в Width значение CVarRHICmdWidth.GetValueOnRenderThread()
927 Записывает в MinDrawsPerCommandList значение CVarRHICmdMinDrawsPerParallelCmdList.GetValueOnRenderThread()
928 Вызывает QueuedCommandLists.Reserve(Width * 8)
```

<a id="sym-1542044"></a>

## FParallelCommandListSet::AllocCommandList

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 931 · function

```
FRHICommandList * FParallelCommandListSet::AllocCommandList()
```

AST · строки 931–935

```
933 Операция — NumAlloc++
934 Возвращает new FRHICommandList(ParentCmdList.GetGPUMask())
```

<a id="sym-1542045"></a>

## FParallelCommandListSet::Dispatch

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 937 · function

```
void FParallelCommandListSet::Dispatch(bool)
```

AST · строки 937–950

```
939 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FParallelCommandListSet_Dispatch)
940 Вызывает check(QueuedCommandLists.Num() == NumAlloc)
945 Вызывает check(ParentCmdList.IsOutsideRenderPass())
947 Обновляет NumAlloc операцией -= с QueuedCommandLists.Num()
948 Вызывает ParentCmdList.QueueAsyncCommandListSubmit(QueuedCommandLists)
949 Вызывает QueuedCommandLists.Reset()
```

<a id="sym-1542046"></a>

## FParallelCommandListSet::~FParallelCommandListSet

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 952 · function

```
FParallelCommandListSet::~FParallelCommandListSet()
```

AST · строки 952–956

```
954 Вызывает checkf(QueuedCommandLists.Num() == 0, TEXT("Derived class of FParallelCommandListSet did not call Dispatch in virtual destructor"))
955 Вызывает checkf(NumAlloc == 0, TEXT("Derived class of FParallelCommandListSet did not call Dispatch in virtual destructor"))
```

<a id="sym-1542047"></a>

## FParallelCommandListSet::NewParallelCommandList

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 958 · function

```
FRHICommandList * FParallelCommandListSet::NewParallelCommandList()
```

AST · строки 958–967

```
960 Объявляет — FRHICommandList* Result = AllocCommandList();
963 Вызывает Result->SwitchPipeline(ERHIPipeline::Graphics)
965 Вызывает SetStateOnCommandList(*Result)
966 Возвращает Result
```

<a id="sym-1542048"></a>

## FParallelCommandListSet::AddParallelCommandList

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 969 · function

```
void FParallelCommandListSet::AddParallelCommandList(FRHICommandList * CmdList)
```

Передаёт управление QueuedCommandLists.Emplace с аргументами CmdList. Сам вызов записан как отдельная инструкция.

AST · строки 969–972

```
971 Вызывает QueuedCommandLists.Emplace(CmdList)
```

<a id="sym-1542049"></a>

## IsHMDHiddenAreaMaskActive

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 976 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool IsHMDHiddenAreaMaskActive()
```

AST · строки 976–988

```
979 Объявляет — static const auto* const HiddenAreaMaskCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("vr.HiddenAreaMask"));
981 Возвращает HiddenAreaMaskCVar != nullptr && // Any thread is used due to FViewInfo initialization. HiddenAreaMaskCVar->GetValueOnAnyThread() == 1 && GEngine && GEngine->XRSystem.IsValid() && GEngine->XRSystem->GetHMDDevice() && GEngine->XRSystem->GetHMDDevice()->HasVisibleAreaMesh()
```

<a id="sym-1542050"></a>

## FViewInfo::FViewInfo

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 997 · function

```
FViewInfo::FViewInfo(const FSceneViewInitOptions & InitOptions)
```

AST · строки 997–1004

```
998 Инициализирует — : FSceneView(InitOptions) , IndividualOcclusionQueries((FSceneViewState*)InitOptions.SceneViewStateInterface, 1, bIsInstancedStereoEnabled ? 2 : 1) , GroupedOcclusionQueries((FSceneViewState*)InitOptions.SceneViewStateInterface, FOcclusionQueryBatcher::OccludedPrimitiveQueryBatchSize, bIsInstancedStereoEnabled ? 2 : 1) , CustomVisibilityQuery(nullptr)
1003 Вызывает Init()
```

<a id="sym-1542051"></a>

## FViewInfo::FViewInfo

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1010 · function

```
FViewInfo::FViewInfo(const FSceneView * InView)
```

AST · строки 1010–1017

```
1011 Инициализирует — : FSceneView(*InView) , IndividualOcclusionQueries((FSceneViewState*)InView->State,1, bIsInstancedStereoEnabled ? 2 : 1) , GroupedOcclusionQueries((FSceneViewState*)InView->State,FOcclusionQueryBatcher::OccludedPrimitiveQueryBatchSize, bIsInstancedStereoEnabled ? 2 : 1) , CustomVisibilityQuery(nullptr)
1016 Вызывает Init()
```

<a id="sym-1542052"></a>

## FViewInfo::Init

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1019 · function

```
void FViewInfo::Init()
```

AST · строки 1019–1167

```
1021 Записывает в ViewRect значение FIntRect(0, 0, 0, 0)
1023 Записывает в CachedViewUniformShaderParameters значение nullptr
1024 Записывает в bHasNoVisiblePrimitive значение false
1025 Записывает в bHasTranslucentViewMeshElements значение 0
1026 Записывает в bPrevTransformsReset значение false
1027 Записывает в bIgnoreExistingQueries значение false
1028 Записывает в bDisableQuerySubmissions значение false
1029 Записывает в bDisableDistanceBasedFadeTransitions значение false
1030 Записывает в ShadingModelMaskInView значение 0
1031 Записывает в bSceneHasSkyMaterial значение 0
1032 Записывает в bHasSingleLayerWaterMaterial значение 0
1033 Записывает в AutoBeforeDOFTranslucencyBoundary значение 0.0f
1034 Записывает в bUsesSecondStageDepthPass значение 0
1035 Записывает в bSceneCaptureMainViewJitter значение 0
1037 Записывает в NumVisibleStaticMeshElements значение 0
1038 Записывает в PrecomputedVisibilityData значение 0
1040 Записывает в bIsViewInfo значение true
1042 Записывает в bStatePrevViewInfoIsReadOnly значение true
1043 Записывает в bUsesGlobalDistanceField значение false
1044 Записывает в bUsesLightingChannels значение false
1045 Записывает в bTranslucentSurfaceLighting значение false
1046 Записывает в bFogOnlyOnRenderedOpaque значение false
1048 Записывает в ExponentialFogParameters значение FVector4f(0,1,1,0)
1049 Записывает в ExponentialFogParameters2 значение FVector4f(0, 1, 0, 0)
1050 Записывает в ExponentialFogColor значение FVector3f::ZeroVector
1051 Записывает в FogMaxOpacity значение 1
1052 Записывает в ExponentialFogParameters3 значение FVector4f(0, 0, 0, 0)
1053 Записывает в SinCosInscatteringColorCubemapRotation значение FVector2f::ZeroVector
1054 Записывает в FogEndDistance значение 0.0f
1055 Записывает в FogInscatteringColorCubemap значение nullptr
1056 Записывает в FogInscatteringTextureParameters значение FVector::ZeroVector
1057 Записывает в VolumetricFogStartDistance значение false
1058 Записывает в VolumetricFogStartDistance значение 0.0f
1059 Записывает в VolumetricFogNearFadeInDistanceInv значение 100000000.0f
1060 Записывает в VolumetricFogAlbedo значение FVector3f::Zero()
1061 Записывает в VolumetricFogPhaseG значение 0.0f
1063 Записывает в SkyAtmosphereCameraAerialPerspectiveVolume значение nullptr
1064 Записывает в SkyAtmosphereCameraAerialPerspectiveVolumeMieOnly значение nullptr
1065 Записывает в SkyAtmosphereCameraAerialPerspectiveVolumeRayOnly значение nullptr
1066 Записывает в SkyAtmosphereUniformShaderParameters значение nullptr
1068 Записывает в bUseDirectionalInscattering значение false
1069 Записывает в DirectionalInscatteringExponent значение 0
1070 Записывает в DirectionalInscatteringStartDistance значение 0
1071 Записывает в InscatteringLightDirection значение FVector(0)
1072 Записывает в DirectionalInscatteringColor значение FLinearColor(ForceInit)
1074 Цикл — for (int32 CascadeIndex = 0; CascadeIndex < TVC_MAX; CascadeIndex++)
1076   Записывает в TranslucencyLightingVolumeMin[CascadeIndex] значение FVector(0)
1077   Записывает в TranslucencyVolumeVoxelSize[CascadeIndex] значение 0
1078   Записывает в TranslucencyLightingVolumeSize[CascadeIndex] значение FVector(0)
1081 Объявляет — const bool bCubeShareCascades = bIsSceneCaptureCube && IsSceneCaptureCubeShareCascadesEnabled(GetShaderPlatform());
1085 Объявляет — const int32 MaxMobileShadowCascadeCount = MAX_MOBILE_SHADOWCASCADES / (bCubeShareCascades ? 1 : FMath::Max(Family->Views.Num(), 1));
1086 Объявляет — const int32 MaxShadowCascadeCountUpperBound = GetFeatureLevel() >= ERHIFeatureLevel::SM5 ? 10 : MaxMobileShadowCascadeCount;
1088 Записывает в MaxShadowCascades значение FMath::Clamp<int32>(CVarMaxShadowCascades.GetValueOnAnyThread(), 0, MaxShadowCascadeCountUpperBound)
1090 Записывает в ShaderMap значение GetGlobalShaderMap(FeatureLevel)
1092 Записывает в ViewState значение (FSceneViewState*)State
1093 Записывает в bHMDHiddenAreaMaskActive значение IsHMDHiddenAreaMaskActive()
1094 Записывает в bUseComputePasses значение IsPostProcessingWithComputeEnabled(FeatureLevel)
1095 Записывает в bHasCustomDepthPrimitives значение false
1096 Записывает в bHasDistortionPrimitives значение false
1097 Записывает в bAllowStencilDither значение false
1098 Записывает в bCustomDepthStencilValid значение false
1099 Записывает в bUsesCustomDepth значение false
1100 Записывает в bUsesCustomStencil значение false
1101 Записывает в bUsesMotionVectorWorldOffset значение false
1102 Записывает в bSLWUsesMotionVectorWorldOffset значение false
1107 Объявляет — const static float Max10BitsFloat = 64512.0f;
1108 Записывает в MaterialMaxEmissiveValue значение Max10BitsFloat * 0.5f
1110 Записывает в NumBoxReflectionCaptures значение 0
1111 Записывает в NumSphereReflectionCaptures значение 0
1112 Записывает в FurthestReflectionCaptureDistance значение 0
1114 Записывает в TemporalSourceView значение nullptr
1115 Записывает в TemporalJitterSequenceLength значение 1
1116 Записывает в TemporalJitterIndex значение 0
1117 Записывает в TemporalJitterPixels значение FVector2D::ZeroVector
1119 Записывает в PreExposure значение 1.0f
1122 Если (IsInGameThread())
1124   Объявляет — const UTextureLODSettings* TextureLODSettings = UDeviceProfileManager::Get().GetActiveProfile()->GetTextureLODSettings();
1125   Записывает в WorldTextureGroupSamplerFilter значение (ESamplerFilter)TextureLODSettings->GetSamplerFilter(TEXTUREGROUP_World)
1126   Записывает в TerrainWeightmapTextureGroupSamplerFilter значение (ESamplerFilter)TextureLODSettings->GetSamplerFilter(TEXTUREGROUP_Terrain_Weightmap)
1127   Записывает в WorldTextureGroupMaxAnisotropy значение TextureLODSettings->GetTextureLODGroup(TEXTUREGROUP_World).MaxAniso
1128   Записывает в bIsValidTextureGroupSamplerFilters значение true
1130 Иначе
1132   Записывает в bIsValidTextureGroupSamplerFilters значение false
1135 Записывает в PrimitiveSceneDataTextureOverrideRHI значение nullptr
1137 Записывает в DitherFadeInUniformBuffer значение nullptr
1138 Записывает в DitherFadeOutUniformBuffer значение nullptr
1140 Цикл — for (int32 PassIndex = 0; PassIndex < EMeshPass::Num; ++PassIndex)
1142   Записывает в NumVisibleDynamicMeshElements[PassIndex] значение 0
1145 Записывает в NumVisibleDynamicPrimitives значение 0
1146 Записывает в NumVisibleDynamicEditorPrimitives значение 0
1148 Вызывает SubstrateViewData.Reset()
1150 Записывает в LocalFogVolumeViewData значение FLocalFogVolumeViewData()
1152 Записывает в SceneRendererPrimaryViewId значение INDEX_NONE
1155 Записывает в ViewLumenSceneData значение nullptr
1157 Записывает в VolumetricCloudSkyAO значение nullptr
1158 Цикл — for (int LightIndex = 0; LightIndex < NUM_ATMOSPHERE_LIGHTS; ++LightIndex)
1160   Записывает в VolumetricCloudShadowRenderTarget[LightIndex] значение nullptr
1161   Записывает в VolumetricCloudShadowExtractedRenderTarget[LightIndex] значение nullptr
1162   Если (ViewState != nullptr)
1164     Вызывает ViewState->VolumetricCloudShadowRenderTarget[LightIndex].Reset()
```

<a id="sym-1542053"></a>

## FViewInfo::CreateMeshPass

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1169 · function

```
FParallelMeshDrawCommandPass * FViewInfo::CreateMeshPass(EMeshPass::Type MeshPass)
```

AST · строки 1169–1173

```
1171 Вызывает check(!ParallelMeshDrawCommandPasses[MeshPass])
1172 Возвращает ParallelMeshDrawCommandPasses[MeshPass] = Allocator.Create<FParallelMeshDrawCommandPass>()
```

<a id="sym-1542054"></a>

## FViewInfo::Cleanup

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1175 · function

```
void FViewInfo::Cleanup()
```

AST · строки 1175–1184

```
1177 Цикл — for (int32 MeshDrawIndex = 0; MeshDrawIndex < EMeshPass::Num; MeshDrawIndex++)
1179   Если (auto* Pass = ParallelMeshDrawCommandPasses[MeshDrawIndex])
1181     Вызывает Pass->Cleanup()
```

<a id="sym-1542055"></a>

## FViewInfo::~FViewInfo

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1186 · function

```
FViewInfo::~FViewInfo()
```

AST · строки 1186–1199

```
1188 Цикл — for(int32 ResourceIndex = 0;ResourceIndex < DynamicResources.Num();ResourceIndex++)
1190   Вызывает DynamicResources[ResourceIndex]->ReleasePrimitiveResource()
1192 Если (CustomVisibilityQuery)
1194   Вызывает CustomVisibilityQuery->Release()
1198 Вызывает TranslucentSelfShadowUniformBufferMap.Empty()
```

<a id="sym-1542056"></a>

## FViewInfo::HasRayTracingScene

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1202 · function

```
bool FViewInfo::HasRayTracingScene() const
```

AST · строки 1202–1211

```
1204 Вызывает check(Family)
1205 Объявляет — FScene* Scene = Family->Scene ? Family->Scene->GetRenderScene() : nullptr;
1206 Если (Scene)
1208   Возвращает Scene->RayTracingScene.IsCreated()
1210 Возвращает false
```

<a id="sym-1542057"></a>

## FViewInfo::GetRayTracingSceneChecked

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1213 · function

```
FRHIRayTracingScene * FViewInfo::GetRayTracingSceneChecked(ERayTracingSceneLayer Layer) const
```

AST · строки 1213–1226

```
1215 Вызывает check(Family)
1216 Если (Family->Scene)
1218   Если (FScene* Scene = Family->Scene->GetRenderScene())
1220     Объявляет — FRHIRayTracingScene* Result = Scene->RayTracingScene.GetRHIRayTracingScene(Layer, GetRayTracingSceneViewHandle());
1221     Вызывает checkf(Result, TEXT("Ray tracing scene is expected to be created at this point."))
1222     Возвращает Result
1225 Возвращает nullptr
```

<a id="sym-1542058"></a>

## FViewInfo::GetRayTracingSceneLayerViewChecked

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1228 · function

```
FRDGBufferSRVRef FViewInfo::GetRayTracingSceneLayerViewChecked(ERayTracingSceneLayer Layer) const
```

AST · строки 1228–1241

```
1230 Объявляет — FRDGBufferSRVRef Result = nullptr;
1231 Вызывает check(Family)
1232 Если (Family->Scene)
1234   Если (FScene* Scene = Family->Scene->GetRenderScene())
1236     Записывает в Result значение Scene->RayTracingScene.GetLayerView(Layer, GetRayTracingSceneViewHandle())
1239 Вызывает checkf(Result, TEXT("Ray tracing scene SRV is expected to be created at this point."))
1240 Возвращает Result
```

<a id="sym-1542059"></a>

## FViewInfo::GetRayTracingInstanceHitCountUAV

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1243 · function

```
FRDGBufferUAVRef FViewInfo::GetRayTracingInstanceHitCountUAV(FRDGBuilder & GraphBuilder) const
```

AST · строки 1243–1254

```
1245 Вызывает check(Family)
1246 Если (Family->Scene)
1248   Если (FScene* Scene = Family->Scene->GetRenderScene())
1250     Возвращает Scene->RayTracingScene.GetInstanceHitCountBufferUAV(ERayTracingSceneLayer::Base, GetRayTracingSceneViewHandle())
1253 Возвращает nullptr
```

<a id="sym-1542060"></a>

## FViewInfo::GetRayTracingSceneViewHandle

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1256 · function

```
const FRayTracingScene::FViewHandle & FViewInfo::GetRayTracingSceneViewHandle() const
```

Границы Ctags · строки 1256–1264

```
1258 Если (UNLIKELY(IStereoRendering::IsStereoEyePass(StereoPass) && IStereoRendering::IsASecondaryPass(StereoPass)))
1260   Возвращает GetPrimaryView()->RayTracingSceneViewHandle
1263 Возвращает RayTracingSceneViewHandle
```

<a id="sym-1542061"></a>

## FViewInfo::VerifyMembersChecks

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1269 · function

```
bool FViewInfo::VerifyMembersChecks() const
```

AST · строки 1269–1276

```
1271 Вызывает FSceneView::VerifyMembersChecks()
1273 Вызывает check(ViewState == State)
1275 Возвращает true
```

<a id="sym-1542062"></a>

## UpdateNoiseTextureParameters

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1279 · function

```
void UpdateNoiseTextureParameters(FViewUniformShaderParameters & ViewUniformShaderParameters)
```

AST · строки 1279–1303

```
1281 Если (GSystemTextures.PerlinNoiseGradient.GetReference())
1283   Записывает в ViewUniformShaderParameters.PerlinNoiseGradientTexture значение GSystemTextures.PerlinNoiseGradient->GetRHI()
1284   Вызывает SetBlack2DIfNull(ViewUniformShaderParameters.PerlinNoiseGradientTexture)
1286 Вызывает check(ViewUniformShaderParameters.PerlinNoiseGradientTexture)
1287 Записывает в ViewUniformShaderParameters.PerlinNoiseGradientTextureSampler значение TStaticSamplerState<SF_Point, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1289 Если (GSystemTextures.PerlinNoise3D.GetReference())
1291   Записывает в ViewUniformShaderParameters.PerlinNoise3DTexture значение GSystemTextures.PerlinNoise3D->GetRHI()
1292   Вызывает SetBlack3DIfNull(ViewUniformShaderParameters.PerlinNoise3DTexture)
1294 Вызывает check(ViewUniformShaderParameters.PerlinNoise3DTexture)
1295 Записывает в ViewUniformShaderParameters.PerlinNoise3DTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1297 Если (GSystemTextures.SobolSampling.GetReference())
1299   Записывает в ViewUniformShaderParameters.SobolSamplingTexture значение GSystemTextures.SobolSampling->GetRHI()
1300   Вызывает SetBlack2DIfNull(ViewUniformShaderParameters.SobolSamplingTexture)
1302 Вызывает check(ViewUniformShaderParameters.SobolSamplingTexture)
```

<a id="sym-1542063"></a>

## SetupPrecomputedVolumetricLightmapUniformBufferParameters

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1305 · function

```
void SetupPrecomputedVolumetricLightmapUniformBufferParameters(const FScene * Scene,FEngineShowFlags EngineShowFlags,FViewUniformShaderParameters & ViewUniformShaderParameters)
```

AST с фрагментами · строки 1305–1360

```
1307 Если (Scene && Scene->VolumetricLightmapSceneData.HasData() && EngineShowFlags.VolumetricLightmap)
1309   Объявляет — const FPrecomputedVolumetricLightmapData* VolumetricLightmapData = Scene->VolumetricLightmapSceneData.GetLevelVolumetricLightmap()->Data;
1311   Объявляет — FVector BrickDimensions;
1312   Объявляет — const FVolumetricLightmapBasicBrickDataLayers* BrickData = nullptr;
1314   Ветка препроцессора — #if WITH_EDITOR
1315     Если (FStaticLightingSystemInterface::GetPrecomputedVolumetricLightmap(Scene->GetWorld()))
1317       Записывает в BrickDimensions значение FVector(VolumetricLightmapData->BrickDataDimensions)
1318       Записывает в BrickData значение &VolumetricLightmapData->BrickData
1320     Фрагмент с неоднозначным синтаксисом — else
1323   Записывает в BrickDimensions значение FVector(GVolumetricLightmapBrickAtlas.TextureSet.BrickDataDimensions)
1324   Записывает в BrickData значение &GVolumetricLightmapBrickAtlas.TextureSet
1327   Записывает в ViewUniformShaderParameters.VolumetricLightmapIndirectionTexture значение OrBlack3DUintIfNull(VolumetricLightmapData->IndirectionTexture.Texture)
1328   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickAmbientVector значение OrBlack3DIfNull(BrickData->AmbientVector.Texture)
1329   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickSHCoefficients0 значение OrBlack3DIfNull(BrickData->SHCoefficients[0].Texture)
1330   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickSHCoefficients1 значение OrBlack3DIfNull(BrickData->SHCoefficients[1].Texture)
1331   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickSHCoefficients2 значение OrBlack3DIfNull(BrickData->SHCoefficients[2].Texture)
1332   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickSHCoefficients3 значение OrBlack3DIfNull(BrickData->SHCoefficients[3].Texture)
1333   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickSHCoefficients4 значение OrBlack3DIfNull(BrickData->SHCoefficients[4].Texture)
1334   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickSHCoefficients5 значение OrBlack3DIfNull(BrickData->SHCoefficients[5].Texture)
1335   Записывает в ViewUniformShaderParameters.SkyBentNormalBrickTexture значение OrBlack3DIfNull(BrickData->SkyBentNormal.Texture)
1336   Записывает в ViewUniformShaderParameters.DirectionalLightShadowingBrickTexture значение OrBlack3DIfNull(BrickData->DirectionalLightShadowing.Texture)
1338   Объявляет — const FBox VolumeBounds = VolumetricLightmapData->GetBounds();
1339   Объявляет — const FVector VolumeSize = VolumeBounds.GetSize();
1340   Объявляет — const FVector InvVolumeSize = VolumeSize.Reciprocal();
1342   Объявляет — const FVector InvBrickDimensions = BrickDimensions.Reciprocal();
1344   Записывает в ViewUniformShaderParameters.VolumetricLightmapWorldToUVScale значение (FVector3f)InvVolumeSize
1345   Записывает в ViewUniformShaderParameters.VolumetricLightmapWorldToUVAdd значение FVector3f(-VolumeBounds.Min * InvVolumeSize)
1346   Записывает в ViewUniformShaderParameters.VolumetricLightmapIndirectionTextureSize значение FVector3f(VolumetricLightmapData->IndirectionTextureDimensions)
1347   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickSize значение VolumetricLightmapData->BrickSize
1348   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickTexelSize значение (FVector3f)InvBrickDimensions
1350 Иначе
1354   Записывает в ViewUniformShaderParameters.VolumetricLightmapWorldToUVScale значение FVector3f::ZeroVector
1355   Записывает в ViewUniformShaderParameters.VolumetricLightmapWorldToUVAdd значение FVector3f::ZeroVector
1356   Записывает в ViewUniformShaderParameters.VolumetricLightmapIndirectionTextureSize значение FVector3f::ZeroVector
1357   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickSize значение 0
1358   Записывает в ViewUniformShaderParameters.VolumetricLightmapBrickTexelSize значение FVector3f::ZeroVector
```

<a id="sym-1542064"></a>

## SetupPhysicsFieldUniformBufferParameters

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1362 · function

```
void SetupPhysicsFieldUniformBufferParameters(const FScene * Scene,FEngineShowFlags EngineShowFlags,FViewUniformShaderParameters & ViewUniformShaderParameters)
```

AST · строки 1362–1421

```
1364 Если (Scene && Scene->PhysicsField && Scene->PhysicsField->FieldResource)
1366   Объявляет — FPhysicsFieldResource* FieldResource = Scene->PhysicsField->FieldResource;
1367   Если (FieldResource->FieldInfos.bBuildClipmap)
1369     Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapBuffer значение FieldResource->ClipmapBuffer.SRV.GetReference()
1370     Записывает в ViewUniformShaderParameters.PhysicsFieldNodesParams значение FieldResource->NodesParams.SRV.GetReference()
1371     Записывает в ViewUniformShaderParameters.PhysicsFieldNodesOffsets значение FieldResource->NodesOffsets.SRV.GetReference()
1372     Записывает в ViewUniformShaderParameters.PhysicsFieldTargetsOffsets значение FieldResource->TargetsOffsets.SRV.GetReference()
1374   Иначе
1376     Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapBuffer значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1377     Записывает в ViewUniformShaderParameters.PhysicsFieldNodesParams значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1378     Записывает в ViewUniformShaderParameters.PhysicsFieldNodesOffsets значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1379     Записывает в ViewUniformShaderParameters.PhysicsFieldTargetsOffsets значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1381   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapCenter значение (FVector3f)FieldResource->FieldInfos.ClipmapCenter
1382   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapDistance значение FieldResource->FieldInfos.ClipmapDistance
1383   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapResolution значение FieldResource->FieldInfos.ClipmapResolution
1384   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapExponent значение FieldResource->FieldInfos.ClipmapExponent
1385   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapCount значение FieldResource->FieldInfos.ClipmapCount
1386   Записывает в ViewUniformShaderParameters.PhysicsFieldTargetCount значение FieldResource->FieldInfos.TargetCount
1388   Объявляет — const TArray<EFieldPhysicsType> VectorTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Vector);
1389   Объявляет — const TArray<EFieldPhysicsType> ScalarTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Scalar);
1390   Объявляет — const TArray<EFieldPhysicsType> IntegerTypes = GetFieldTargetTypes(EFieldOutputType::Field_Output_Integer);
1392   Цикл — for (int32 Index = 0; Index < MAX_PHYSICS_FIELD_TARGETS; ++Index)
1394     Записывает в ViewUniformShaderParameters.PhysicsFieldTargets[Index].X значение FieldResource->FieldInfos.VectorTargets[Index]
1395     Записывает в ViewUniformShaderParameters.PhysicsFieldTargets[Index].Y значение FieldResource->FieldInfos.ScalarTargets[Index]
1396     Записывает в ViewUniformShaderParameters.PhysicsFieldTargets[Index].Z значение FieldResource->FieldInfos.IntegerTargets[Index]
1397     Записывает в ViewUniformShaderParameters.PhysicsFieldTargets[Index].W значение 0
1399     Записывает в ViewUniformShaderParameters.PhysicsFieldTargetMappings[Index].X значение Index < VectorTypes.Num() ? VectorTypes[Index] : 0
1400     Записывает в ViewUniformShaderParameters.PhysicsFieldTargetMappings[Index].Y значение Index < ScalarTypes.Num() ? ScalarTypes[Index] : 0
1401     Записывает в ViewUniformShaderParameters.PhysicsFieldTargetMappings[Index].Z значение Index < IntegerTypes.Num() ? IntegerTypes[Index] : 0
1402     Записывает в ViewUniformShaderParameters.PhysicsFieldTargetMappings[Index].W значение 0
1405 Иначе
1407   Объявляет — TStaticArray<UE::Core::TAlignedElement<FIntVector4, 16>, MAX_PHYSICS_FIELD_TARGETS> EmptyTargets = {};
1408   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapBuffer значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1409   Записывает в ViewUniformShaderParameters.PhysicsFieldNodesParams значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1410   Записывает в ViewUniformShaderParameters.PhysicsFieldNodesOffsets значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1411   Записывает в ViewUniformShaderParameters.PhysicsFieldTargetsOffsets значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
1412   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapCenter значение FVector3f::ZeroVector
1413   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapDistance значение 1.0
1414   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapResolution значение 2
1415   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapExponent значение 1
1416   Записывает в ViewUniformShaderParameters.PhysicsFieldClipmapCount значение 1
1417   Записывает в ViewUniformShaderParameters.PhysicsFieldTargetCount значение 0
1418   Записывает в ViewUniformShaderParameters.PhysicsFieldTargets значение EmptyTargets
1419   Записывает в ViewUniformShaderParameters.PhysicsFieldTargetMappings значение EmptyTargets
```

<a id="sym-1542065"></a>

## FViewInfo::GetSecondaryViewRectSize

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1423 · function

```
FIntPoint FViewInfo::GetSecondaryViewRectSize() const
```

AST · строки 1423–1428

```
1425 Возвращает FIntPoint( FMath::CeilToInt(UnscaledViewRect.Width() * Family->SecondaryViewFraction * SceneViewInitOptions.OverscanResolutionFraction), FMath::CeilToInt(UnscaledViewRect.Height() * Family->SecondaryViewFraction * SceneViewInitOptions.OverscanResolutionFraction))
```

<a id="sym-1542066"></a>

## FViewInfo::GetSecondaryViewCropRect

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1430 · function

```
FIntRect FViewInfo::GetSecondaryViewCropRect() const
```

AST · строки 1430–1451

```
1432 Объявляет — const FIntPoint SecondaryVewRectSize = GetSecondaryViewRectSize();
1435 Объявляет — const FVector4f CropFrac = FVector4f( FMath::Clamp(SceneViewInitOptions.AsymmetricCropFraction.X * SceneViewInitOptions.CropFraction, 0.0f, 1.0f), FMath::Clamp(SceneViewInitOptions.AsymmetricCropFraction.Y * SceneViewInitOptions.CropFraction, 0.0f, 1.0f), FMath::Clamp(SceneViewInitOptions.AsymmetricCropFraction.Z * SceneViewInitOptions.CropFraction, 0.0f, 1.0f), FMath::Clamp(SceneViewInitOptions.AsymmetricCropFraction.W * SceneViewInitOptions.CropFraction, 0.0f, 1.0f));
1441 Объявляет — FIntRect CropRect;
1442 Записывает в CropRect.Min значение FIntPoint( FMath::FloorToInt(0.5f * (1.0f - CropFrac.X) * SecondaryVewRectSize.X), FMath::FloorToInt(0.5f * (1.0f - CropFrac.Z) * SecondaryVewRectSize.Y))
1446 Записывает в CropRect.Max значение FIntPoint( FMath::CeilToInt(0.5f * (1.0f + CropFrac.Y) * SecondaryVewRectSize.X), FMath::CeilToInt(0.5f * (1.0f + CropFrac.W) * SecondaryVewRectSize.Y))
1450 Возвращает CropRect
```

<a id="sym-1542067"></a>

## FViewInfo::SetupUniformBufferParameters

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1454 · function

```
void FViewInfo::SetupUniformBufferParameters(const FViewMatrices & InViewMatrices,const FViewMatrices & InPrevViewMatrices,FBox * OutTranslucentCascadeBoundsArray,int32 NumTranslucentCascades,FViewUniformShaderParameters & ViewUniformShaderParameters) const
```

AST с фрагментами · строки 1454–2395

```
1461 Вызывает check(Family)
1463 Объявляет — const FSceneTexturesConfig& SceneTexturesConfig = GetSceneTexturesConfig();
1468 Объявляет — const FIntRect EffectiveViewRect = GetMultiViewCount() > 1 ? FIntRect(0, 0, ViewRect.Width(), ViewRect.Height()) : ViewRect;
1471 Объявляет — FIntPoint EffectiveBufferSize = SceneTexturesConfig.Extent;
1472 Записывает в EffectiveBufferSize.X значение FMath::Max(EffectiveBufferSize.X, 1)
1473 Записывает в EffectiveBufferSize.Y значение FMath::Max(EffectiveBufferSize.Y, 1)
1476 Вызывает SetupCommonViewUniformBufferParameters( ViewUniformShaderParameters, EffectiveBufferSize, SceneTexturesConfig.NumSamples, EffectiveViewRect, InViewMatrices, InPrevViewMatrices )
1485 Объявляет — const bool bCheckerboardSubsurfaceRendering = IsSubsurfaceCheckerboardFormat(SceneTexturesConfig.ColorFormat, *this);
1486 Записывает в ViewUniformShaderParameters.bCheckerboardSubsurfaceProfileRendering значение bCheckerboardSubsurfaceRendering ? 1.0f : 0.0f
1488 Записывает в ViewUniformShaderParameters.IndirectLightingCacheShowFlag значение Family->EngineShowFlags.IndirectLightingCache
1490 Объявляет — FScene* Scene = nullptr;
1492 Если (Family->Scene)
1494   Записывает в Scene значение Family->Scene->GetRenderScene()
1497 Объявляет — ERHIFeatureLevel::Type RHIFeatureLevel = Scene == nullptr ? GMaxRHIFeatureLevel : Scene->GetFeatureLevel();
1498 Объявляет — EShaderPlatform ShaderPlatform = GShaderPlatformForFeatureLevel[RHIFeatureLevel];
1500 Объявляет — const FVector DefaultSunDirection(0.0f, 0.0f, 1.0f);
1501 Объявляет — auto ClearAtmosphereLightData = [&](uint32 Index) { check(Index < NUM_ATMOSPHERE_LIGHTS); ViewUniformShaderParameters.AtmosphereLightDiscCosHalfApexAngle_PPTrans[Index] = FVector4f(1.0f, 0.0f, 0.0f, 0.0f); ViewUniformShaderParameters.AtmosphereLightDiscLuminance[Index] = FLinearColor::Black; ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[Index] = FLinearColor::Black; ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[Index].A = 0.0f; ViewUniformShaderParameters.AtmosphereLightIlluminanceOuterSpace[Index] = FLinearColor::Black; // We must set a default atmospheric light0 direction because this is use for instance by the height fog directional lobe. And we do not want to add an in shader test for that. ViewUniformShaderParameters.AtmosphereLightDirection[Index] = FVector3f(Index == 0 && Scene && Scene->SimpleDirectionalLight && Scene->SimpleDirectionalLight->Proxy ? -Scene->SimpleDirectionalLight->Proxy->GetDirection() : DefaultSunDirection); };
1514 Если (Scene)
1516   Если (Scene->SimpleDirectionalLight)
1518     Записывает в ViewUniformShaderParameters.DirectionalLightColor значение Scene->SimpleDirectionalLight->Proxy->GetAtmosphereTransmittanceTowardSun() * Scene->SimpleDirectionalLight->Proxy->GetColor() / PI
1519     Записывает в ViewUniformShaderParameters.DirectionalLightDirection значение -(FVector3f)Scene->SimpleDirectionalLight->Proxy->GetDirection()
1521   Иначе
1523     Записывает в ViewUniformShaderParameters.DirectionalLightColor значение FLinearColor::Black
1524     Записывает в ViewUniformShaderParameters.DirectionalLightDirection значение FVector3f::ZeroVector
1527   Ветка препроцессора — #if RHI_RAYTRACING
1528     Объявляет — const FRayTracingScene::FViewHandle& LocalRayTracingSceneViewHandle = GetRayTracingSceneViewHandle();
1529     Объявляет — const FDFVector3& RayTracingScenePreViewTranslation = LocalRayTracingSceneViewHandle.IsValid() ? Scene->RayTracingScene.GetPreViewTranslation(LocalRayTracingSceneViewHandle) : FDFVector3{};
1530     Записывает в ViewUniformShaderParameters.TLASPreViewTranslationHigh значение RayTracingScenePreViewTranslation.High
1531     Записывает в ViewUniformShaderParameters.TLASPreViewTranslationLow значение RayTracingScenePreViewTranslation.Low
1535   Объявляет — FLightSceneInfo* SunLight = Scene->AtmosphereLights[0];
1536   Объявляет — const float SunLightDiskHalfApexAngleRadian = SunLight ? SunLight->Proxy->GetSunLightHalfApexAngleRadian() : FLightSceneProxy::GetSunOnEarthHalfApexAngleRadian();
1537   Объявляет — const float UsePerPixelAtmosphereTransmittance = 0.0f;
1539   Записывает в ViewUniformShaderParameters.AtmosphereLightDiscCosHalfApexAngle_PPTrans[0] значение FVector4f(FMath::Cos(SunLightDiskHalfApexAngleRadian), UsePerPixelAtmosphereTransmittance, 0.0f, 0.0f)
1541   Записывает в ViewUniformShaderParameters.AtmosphereLightDiscLuminance[0] значение SunLight ? SunLight->Proxy->GetOuterSpaceLuminance() : FLinearColor::Black
1542   Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[0] значение SunLight ? SunLight->Proxy->GetColor() : FLinearColor::Black
1543   Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[0].A значение 0.0f
1544   Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOuterSpace[0] значение ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[0]
1545   Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOuterSpace[0].A значение 0.0f
1546   Записывает в ViewUniformShaderParameters.AtmosphereLightDirection[0] значение FVector3f(SunLight ? -SunLight->Proxy->GetDirection() : DefaultSunDirection)
1549   Цикл — for (uint8 Index = 1; Index < NUM_ATMOSPHERE_LIGHTS; ++Index)
1551     Вызывает ClearAtmosphereLightData(Index)
1555 Записывает в ViewUniformShaderParameters.BufferToSceneTextureScale значение FVector2f(1.0f, 1.0f)
1557 Объявляет — FRHITexture* TransmittanceLutTextureFound = nullptr;
1558 Объявляет — FRHITexture* SkyViewLutTextureFound = nullptr;
1559 Объявляет — FRHITexture* CameraAerialPerspectiveVolumeFound = nullptr;
1560 Объявляет — FRHITexture* CameraAerialPerspectiveVolumeMieOnlyFound = nullptr;
1561 Объявляет — FRHITexture* CameraAerialPerspectiveVolumeRayOnlyFound = nullptr;
1562 Объявляет — FRHIShaderResourceView* DistantSkyLightLutBufferSRVFound = nullptr;
1563 Объявляет — FRHIShaderResourceView* MobileDistantSkyLightLutBufferSRVFound = nullptr;
1564 Если (ShouldRenderSkyAtmosphere(Scene, Family->EngineShowFlags))
1566   Записывает в ViewUniformShaderParameters.SkyAtmospherePresentInScene значение 1.0f
1568   Объявляет — FSkyAtmosphereRenderSceneInfo* SkyAtmosphere = Scene->SkyAtmosphere;
1569   Объявляет — const FSkyAtmosphereSceneProxy& SkyAtmosphereSceneProxy = SkyAtmosphere->GetSkyAtmosphereSceneProxy();
1574   Объявляет — const TRefCountPtr<IPooledRenderTarget>& PooledTransmittanceLutTexture = SkyAtmosphere->GetTransmittanceLutTexture();
1575   Если (PooledTransmittanceLutTexture.IsValid())
1577     Записывает в TransmittanceLutTextureFound значение PooledTransmittanceLutTexture->GetRHI()
1580   Записывает в DistantSkyLightLutBufferSRVFound значение SkyAtmosphere->GetDistantSkyLightLutBufferSRV()
1581   Записывает в MobileDistantSkyLightLutBufferSRVFound значение SkyAtmosphere->GetMobileDistantSkyLightLutBufferSRV()
1583   Если (this->SkyAtmosphereCameraAerialPerspectiveVolume.IsValid())
1585     Записывает в CameraAerialPerspectiveVolumeFound значение this->SkyAtmosphereCameraAerialPerspectiveVolume->GetRHI()
1587   Если (this->SkyAtmosphereCameraAerialPerspectiveVolumeMieOnly.IsValid())
1589     Записывает в CameraAerialPerspectiveVolumeMieOnlyFound значение this->SkyAtmosphereCameraAerialPerspectiveVolumeMieOnly->GetRHI()
1591   Если (this->SkyAtmosphereCameraAerialPerspectiveVolumeRayOnly.IsValid())
1593     Записывает в CameraAerialPerspectiveVolumeRayOnlyFound значение this->SkyAtmosphereCameraAerialPerspectiveVolumeRayOnly->GetRHI()
1596   Объявляет — float SkyViewLutWidth = 1.0f;
1597   Объявляет — float SkyViewLutHeight = 1.0f;
1598   Если (this->SkyAtmosphereViewLutTexture.IsValid())
1600     Записывает в SkyViewLutTextureFound значение this->SkyAtmosphereViewLutTexture->GetRHI()
1601     Записывает в SkyViewLutWidth значение float(this->SkyAtmosphereViewLutTexture->GetDesc().GetSize().X)
1602     Записывает в SkyViewLutHeight значение float(this->SkyAtmosphereViewLutTexture->GetDesc().GetSize().Y)
1604   Записывает в ViewUniformShaderParameters.SkyViewLutSizeAndInvSize значение FVector4f(SkyViewLutWidth, SkyViewLutHeight, 1.0f / SkyViewLutWidth, 1.0f / SkyViewLutHeight)
1608   Объявляет — const FAtmosphereSetup& AtmosphereSetup = SkyAtmosphereSceneProxy.GetAtmosphereSetup();
1609   Записывает в ViewUniformShaderParameters.SkyAtmosphereBottomRadiusKm значение AtmosphereSetup.BottomRadiusKm
1610   Записывает в ViewUniformShaderParameters.SkyAtmosphereTopRadiusKm значение AtmosphereSetup.TopRadiusKm
1612   Объявляет — FSkyAtmosphereViewSharedUniformShaderParameters OutParameters;
1613   Вызывает SetupSkyAtmosphereViewSharedUniformShaderParameters(*this, SkyAtmosphereSceneProxy, OutParameters)
1614   Записывает в ViewUniformShaderParameters.SkyAtmosphereAerialPerspectiveStartDepthKm значение OutParameters.AerialPerspectiveStartDepthKm
1615   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeSizeAndInvSize значение OutParameters.CameraAerialPerspectiveVolumeSizeAndInvSize
1616   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolution значение OutParameters.CameraAerialPerspectiveVolumeDepthResolution
1617   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolutionInv значение OutParameters.CameraAerialPerspectiveVolumeDepthResolutionInv
1618   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKm значение OutParameters.CameraAerialPerspectiveVolumeDepthSliceLengthKm
1619   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKmInv значение OutParameters.CameraAerialPerspectiveVolumeDepthSliceLengthKmInv
1620   Записывает в ViewUniformShaderParameters.SkyAtmosphereApplyCameraAerialPerspectiveVolume значение OutParameters.ApplyCameraAerialPerspectiveVolume
1621   Записывает в ViewUniformShaderParameters.SkyAtmosphereSkyLuminanceFactor значение SkyAtmosphereSceneProxy.GetSkyLuminanceFactor()
1622   Записывает в ViewUniformShaderParameters.SkyAtmosphereHeightFogContribution значение SkyAtmosphereSceneProxy.GetHeightFogContribution()
1625   Цикл — for (uint8 Index = 0; Index < NUM_ATMOSPHERE_LIGHTS; ++Index)
1627     Объявляет — FLightSceneInfo* Light = Scene->AtmosphereLights[Index];
1628     Если (Light)
1630       Объявляет — const float UsePerPixelAtmosphereTransmittance = Light->Proxy->GetUsePerPixelAtmosphereTransmittance() ? 1.0f : 0.0f;
1631       Записывает в ViewUniformShaderParameters.AtmosphereLightDiscCosHalfApexAngle_PPTrans[Index] значение FVector4f(FMath::Cos(Light->Proxy->GetSunLightHalfApexAngleRadian()), UsePerPixelAtmosphereTransmittance, 0.0f, 0.0f)
1632       Записывает в ViewUniformShaderParameters.AtmosphereLightDiscLuminance[Index] значение Light->Proxy->GetOuterSpaceLuminance()
1633       Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[Index] значение Light->Proxy->GetSunIlluminanceOnGroundPostTransmittance()
1634       Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[Index].A значение 1.0f
1635       Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOuterSpace[Index] значение Light->Proxy->GetOuterSpaceIlluminance()
1636       Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOuterSpace[Index].A значение 1.0f
1637       Записывает в ViewUniformShaderParameters.AtmosphereLightDirection[Index] значение FVector3f(SkyAtmosphereSceneProxy.GetAtmosphereLightDirection(Index, -Light->Proxy->GetDirection()))
1639     Иначе
1641       Вызывает ClearAtmosphereLightData(Index)
1646   Объявляет — FVector3f SkyCameraTranslatedWorldOrigin;
1647   Объявляет — FMatrix44f SkyViewLutReferential;
1648   Объявляет — FVector4f TempSkyPlanetData;
1649   Вызывает AtmosphereSetup.ComputeViewData( InViewMatrices.GetViewOrigin(), InViewMatrices.GetPreViewTranslation(), ViewUniformShaderParameters.ViewForward, ViewUniformShaderParameters.ViewRight, SkyCameraTranslatedWorldOrigin, TempSkyPlanetData, SkyViewLutReferential)
1653   Записывает в ViewUniformShaderParameters.SkyPlanetTranslatedWorldCenterAndViewHeight значение FVector4f(TempSkyPlanetData)
1654   Записывает в ViewUniformShaderParameters.SkyCameraTranslatedWorldOrigin значение SkyCameraTranslatedWorldOrigin
1655   Записывает в ViewUniformShaderParameters.SkyViewLutReferential значение SkyViewLutReferential
1657 Иначе
1659   Записывает в ViewUniformShaderParameters.SkyAtmospherePresentInScene значение 0.0f
1660   Записывает в ViewUniformShaderParameters.SkyAtmosphereHeightFogContribution значение 0.0f
1661   Записывает в ViewUniformShaderParameters.SkyViewLutSizeAndInvSize значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
1662   Записывает в ViewUniformShaderParameters.SkyAtmosphereBottomRadiusKm значение 1.0f
1663   Записывает в ViewUniformShaderParameters.SkyAtmosphereTopRadiusKm значение 1.0f
1664   Записывает в ViewUniformShaderParameters.SkyAtmosphereSkyLuminanceFactor значение FLinearColor::White
1665   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeSizeAndInvSize значение FVector4f(1.0f, 1.0f, 1.0f, 1.0f)
1666   Записывает в ViewUniformShaderParameters.SkyAtmosphereAerialPerspectiveStartDepthKm значение 1.0f
1667   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolution значение 1.0f
1668   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolutionInv значение 1.0f
1669   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKm значение 1.0f
1670   Записывает в ViewUniformShaderParameters.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKmInv значение 1.0f
1671   Записывает в ViewUniformShaderParameters.SkyAtmosphereApplyCameraAerialPerspectiveVolume значение 0.0f
1672   Записывает в ViewUniformShaderParameters.SkyCameraTranslatedWorldOrigin значение ViewUniformShaderParameters.TranslatedWorldCameraOrigin
1673   Записывает в ViewUniformShaderParameters.SkyPlanetTranslatedWorldCenterAndViewHeight значение FVector4f(ForceInitToZero)
1674   Записывает в ViewUniformShaderParameters.SkyViewLutReferential значение FMatrix44f::Identity
1676   Если (Scene)
1680     Цикл — for (uint8 Index = 0; Index < NUM_ATMOSPHERE_LIGHTS; ++Index)
1682       Объявляет — FLightSceneInfo* Light = Scene->AtmosphereLights[Index];
1683       Если (Light)
1685         Записывает в ViewUniformShaderParameters.AtmosphereLightDiscCosHalfApexAngle_PPTrans[Index] значение FVector4f(1.0f, 0.0f, 0.0f, 0.0f)
1686         Записывает в ViewUniformShaderParameters.AtmosphereLightDiscLuminance[Index] значение FLinearColor::Black
1687         Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[Index] значение Light->Proxy->GetColor()
1688         Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[Index].A значение 0.0f
1689         Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOuterSpace[Index] значение Light->Proxy->GetColor()
1690         Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOuterSpace[0].A значение 0.0f
1691         Записывает в ViewUniformShaderParameters.AtmosphereLightDirection[Index] значение FVector3f(-Light->Proxy->GetDirection())
1693       Иначе
1695         Вызывает ClearAtmosphereLightData(Index)
1699   Иначе
1699     Если (!Scene)
1701       Цикл — for (uint8 Index = 0; Index < NUM_ATMOSPHERE_LIGHTS; ++Index)
1703         Вызывает ClearAtmosphereLightData(Index)
1708 Записывает в ViewUniformShaderParameters.TransmittanceLutTexture значение OrWhite2DIfNull(TransmittanceLutTextureFound)
1709 Записывает в ViewUniformShaderParameters.TransmittanceLutTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1710 Если (DistantSkyLightLutBufferSRVFound != nullptr)
1712   Записывает в ViewUniformShaderParameters.DistantSkyLightLutBufferSRV значение DistantSkyLightLutBufferSRVFound
1714 Иначе
1716   Записывает в ViewUniformShaderParameters.DistantSkyLightLutBufferSRV значение GBlackFloat4StructuredBufferWithSRV->ShaderResourceViewRHI.GetReference()
1718 Если (MobileDistantSkyLightLutBufferSRVFound != nullptr)
1720   Записывает в ViewUniformShaderParameters.MobileDistantSkyLightLutBufferSRV значение MobileDistantSkyLightLutBufferSRVFound
1722 Иначе
1724   Записывает в ViewUniformShaderParameters.MobileDistantSkyLightLutBufferSRV значение GBlackFloat4VertexBufferWithSRV->ShaderResourceViewRHI.GetReference()
1726 Записывает в ViewUniformShaderParameters.SkyViewLutTexture значение OrBlack2DIfNull(SkyViewLutTextureFound)
1727 Записывает в ViewUniformShaderParameters.SkyViewLutTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1728 Записывает в ViewUniformShaderParameters.CameraAerialPerspectiveVolume значение OrBlack3DAlpha1IfNull(CameraAerialPerspectiveVolumeFound)
1729 Записывает в ViewUniformShaderParameters.CameraAerialPerspectiveVolumeMieOnly значение OrBlack3DAlpha1IfNull(CameraAerialPerspectiveVolumeMieOnlyFound)
1730 Записывает в ViewUniformShaderParameters.CameraAerialPerspectiveVolumeRayOnly значение OrBlack3DAlpha1IfNull(CameraAerialPerspectiveVolumeRayOnlyFound)
1731 Записывает в ViewUniformShaderParameters.CameraAerialPerspectiveVolumeSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1732 Записывает в ViewUniformShaderParameters.CameraAerialPerspectiveVolumeMieOnlySampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1733 Записывает в ViewUniformShaderParameters.CameraAerialPerspectiveVolumeRayOnlySampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1735 Записывает в ViewUniformShaderParameters.AtmosphereTransmittanceTexture значение OrBlack2DIfNull(AtmosphereTransmittanceTexture)
1736 Записывает в ViewUniformShaderParameters.AtmosphereIrradianceTexture значение OrBlack2DIfNull(AtmosphereIrradianceTexture)
1737 Записывает в ViewUniformShaderParameters.AtmosphereInscatterTexture значение OrBlack3DIfNull(AtmosphereInscatterTexture)
1739 Записывает в ViewUniformShaderParameters.AtmosphereTransmittanceTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1740 Записывает в ViewUniformShaderParameters.AtmosphereIrradianceTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1741 Записывает в ViewUniformShaderParameters.AtmosphereInscatterTextureSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
1744 Записывает в ViewUniformShaderParameters.EnvironmentComponentsFlags значение FIntVector4(EForceInit::ForceInitToZero)
1745 Если (Scene)
1747   Объявляет — int32 Flags = 0;
1748   Если (ShouldRenderSkyAtmosphere(Scene, Family->EngineShowFlags))
1750     Объявляет — FSkyAtmosphereRenderSceneInfo* SkyAtmosphere = Scene->SkyAtmosphere;
1751     Объявляет — const FSkyAtmosphereSceneProxy& SkyAtmosphereSceneProxy = SkyAtmosphere->GetSkyAtmosphereSceneProxy();
1753     Обновляет Flags операцией |= с (SkyAtmosphereSceneProxy.IsHoldout() && Family->EngineShowFlags.AllowPrimitiveAlphaHoldout) ? ENVCOMP_FLAG_SKYATMOSPHERE_HOLDOUT : 0
1754     Обновляет Flags операцией |= с SkyAtmosphereSceneProxy.IsRenderedInMainPass() ? ENVCOMP_FLAG_SKYATMOSPHERE_RENDERINMAIN : 0
1757   Если (ShouldRenderVolumetricCloud(Scene, Family->EngineShowFlags))
1759     Объявляет — FVolumetricCloudRenderSceneInfo* VolumetricCloud = Scene->VolumetricCloud;
1760     Объявляет — const FVolumetricCloudSceneProxy& VolumetricCloudSceneProxy = VolumetricCloud->GetVolumetricCloudSceneProxy();
1762     Обновляет Flags операцией |= с (VolumetricCloudSceneProxy.bHoldout && Family->EngineShowFlags.AllowPrimitiveAlphaHoldout) ? ENVCOMP_FLAG_VOLUMETRICCLOUD_HOLDOUT : 0
1763     Обновляет Flags операцией |= с VolumetricCloudSceneProxy.bRenderInMainPass ? ENVCOMP_FLAG_VOLUMETRICCLOUD_RENDERINMAIN : 0
1766   Если (Scene->ExponentialFogs.Num() > 0)
1768     Объявляет — FExponentialHeightFogSceneInfo& Fog = Scene->ExponentialFogs[0];
1770     Обновляет Flags операцией |= с (Fog.bHoldout && Family->EngineShowFlags.AllowPrimitiveAlphaHoldout) ? ENVCOMP_FLAG_EXPONENTIALFOG_HOLDOUT : 0
1771     Обновляет Flags операцией |= с Fog.bRenderInMainPass ? ENVCOMP_FLAG_EXPONENTIALFOG_RENDERINMAIN : 0
1774   Записывает в ViewUniformShaderParameters.EnvironmentComponentsFlags.X значение Flags
1777 Записывает в ViewUniformShaderParameters.MaterialMaxEmissiveValue значение MaterialMaxEmissiveValue
1778 Записывает в ViewUniformShaderParameters.PostVolumeUserFlags значение FinalPostProcessSettings.UserFlags
1781 Вызывает UpdateNoiseTextureParameters(ViewUniformShaderParameters)
1783 Вызывает SetupDefaultGlobalDistanceFieldUniformBufferParameters(ViewUniformShaderParameters)
1785 Объявляет — int32 VolumetricFogViewGridPixelSize;
1786 Объявляет — int32 VolumetricFogResourceGridPixelSize;
1787 Объявляет — const FIntVector VolumetricFogResourceGridSize = GetVolumetricFogResourceGridSize(*this, VolumetricFogResourceGridPixelSize);
1788 Объявляет — const FIntVector VolumetricFogViewGridSize = GetVolumetricFogViewGridSize(*this, VolumetricFogViewGridPixelSize);
1789 Объявляет — const FVector2f ViewRectSize = FVector2f(ViewRect.Size());
1791 Вызывает SetupVolumetricFogUniformBufferParameters(ViewUniformShaderParameters)
1792 Записывает в ViewUniformShaderParameters.VolumetricFogViewGridUVToPrevViewRectUV значение FVector2f::One()
1793 Записывает в ViewUniformShaderParameters.VolumetricFogPrevViewGridRectUVToResourceUV значение FVector2f::One()
1794 Записывает в ViewUniformShaderParameters.VolumetricFogPrevUVMax значение FVector2f::One()
1795 Записывает в ViewUniformShaderParameters.VolumetricFogPrevUVMaxForTemporalBlend значение FVector2f::One()
1796 Записывает в ViewUniformShaderParameters.VolumetricFogPrevResourceGridSize значение FVector3f(VolumetricFogResourceGridSize)
1797 Если (ViewState)
1800   Объявляет — FVector2f LightScatteringViewGridUVToViewRectVolumeUV = ViewRectSize / (FVector2f(VolumetricFogViewGridSize.X, VolumetricFogViewGridSize.Y) * VolumetricFogViewGridPixelSize);
1804   Записывает в ViewUniformShaderParameters.VolumetricFogViewGridUVToPrevViewRectUV значение ViewState->PrevLightScatteringViewGridUVToViewRectVolumeUV / LightScatteringViewGridUVToViewRectVolumeUV
1806   Записывает в ViewUniformShaderParameters.VolumetricFogPrevViewGridRectUVToResourceUV значение ViewState->VolumetricFogPrevViewGridRectUVToResourceUV
1807   Записывает в ViewUniformShaderParameters.VolumetricFogPrevUVMax значение ViewState->VolumetricFogPrevUVMax
1808   Записывает в ViewUniformShaderParameters.VolumetricFogPrevUVMaxForTemporalBlend значение ViewState->VolumetricFogPrevUVMaxForTemporalBlend
1809   Записывает в ViewUniformShaderParameters.VolumetricFogPrevResourceGridSize значение FVector3f(ViewState->VolumetricFogPrevResourceGridSize)
1811 Записывает в ViewUniformShaderParameters.VolumetricFogScreenToResourceUV значение FVector2f(VolumetricFogViewGridSize.X, VolumetricFogViewGridSize.Y) / FVector2f(VolumetricFogResourceGridSize.X, VolumetricFogResourceGridSize.Y)
1812 Записывает в ViewUniformShaderParameters.VolumetricFogUVMax значение GetFroxelGridUVMaxForSampling(ViewRectSize, VolumetricFogResourceGridSize, VolumetricFogResourceGridPixelSize)
1814 Вызывает SetupPrecomputedVolumetricLightmapUniformBufferParameters(Scene, Family->EngineShowFlags, ViewUniformShaderParameters)
1816 Вызывает SetupPhysicsFieldUniformBufferParameters(Scene, Family->EngineShowFlags, ViewUniformShaderParameters)
1819 Объявляет — float FinalMaterialTextureMipBias;
1821 Объявляет — const float GlobalMipBias = UTexture2D::GetGlobalMipMapLODBias();
1823 Записывает в FinalMaterialTextureMipBias значение GlobalMipBias
1825 Если (bIsValidTextureGroupSamplerFilters && !FMath::IsNearlyZero(MaterialTextureMipBias))
1827   Записывает в ViewUniformShaderParameters.MaterialTextureMipBias значение MaterialTextureMipBias
1828   Записывает в ViewUniformShaderParameters.MaterialTextureDerivativeMultiply значение FMath::Pow(2.0f, MaterialTextureMipBias)
1830   Обновляет FinalMaterialTextureMipBias операцией += с MaterialTextureMipBias
1834 Объявляет — static FCriticalSection CS;
1835 Объявляет — FScopeLock Lock(&CS);
1837 Объявляет — FSamplerStateRHIRef WrappedSampler = nullptr;
1838 Объявляет — FSamplerStateRHIRef ClampedSampler = nullptr;
1840 Если (FMath::Abs(FinalMaterialTextureMipBias - GlobalMipBias) < KINDA_SMALL_NUMBER)
1842   Записывает в WrappedSampler значение Wrap_WorldGroupSettings->SamplerStateRHI
1843   Записывает в ClampedSampler значение Clamp_WorldGroupSettings->SamplerStateRHI
1845 Иначе
1845   Если (ViewState && FMath::Abs(ViewState->MaterialTextureCachedMipBias - FinalMaterialTextureMipBias) < KINDA_SMALL_NUMBER)
1847     Записывает в WrappedSampler значение ViewState->MaterialTextureBilinearWrapedSamplerCache
1848     Записывает в ClampedSampler значение ViewState->MaterialTextureBilinearClampedSamplerCache
1850   Иначе
1852     Вызывает check(bIsValidTextureGroupSamplerFilters)
1854     Записывает в WrappedSampler значение RHICreateSamplerState(FSamplerStateInitializerRHI(WorldTextureGroupSamplerFilter, AM_Wrap, AM_Wrap, AM_Wrap, FinalMaterialTextureMipBias, WorldTextureGroupMaxAnisotropy))
1855     Записывает в ClampedSampler значение RHICreateSamplerState(FSamplerStateInitializerRHI(WorldTextureGroupSamplerFilter, AM_Clamp, AM_Clamp, AM_Clamp, FinalMaterialTextureMipBias, WorldTextureGroupMaxAnisotropy))
1859 Вызывает check(WrappedSampler.IsValid())
1860 Вызывает check(ClampedSampler.IsValid())
1862 Записывает в ViewUniformShaderParameters.MaterialTextureBilinearWrapedSampler значение WrappedSampler
1863 Записывает в ViewUniformShaderParameters.MaterialTextureBilinearClampedSampler значение ClampedSampler
1866 Если (ViewState && ViewState->MaterialTextureBilinearWrapedSamplerCache != WrappedSampler)
1868   Записывает в ViewState->MaterialTextureCachedMipBias значение FinalMaterialTextureMipBias
1869   Записывает в ViewState->MaterialTextureBilinearWrapedSamplerCache значение WrappedSampler
1870   Записывает в ViewState->MaterialTextureBilinearClampedSamplerCache значение ClampedSampler
1875 Объявляет — FSamplerStateRHIRef WeightmapSampler = nullptr;
1876 Если (ViewState && FMath::Abs(ViewState->LandscapeCachedMipBias - FinalMaterialTextureMipBias) < KINDA_SMALL_NUMBER)
1879   Записывает в WeightmapSampler значение ViewState->LandscapeWeightmapSamplerCache
1881 Иначе
1884   Объявляет — ESamplerFilter Filter = bIsValidTextureGroupSamplerFilters ? TerrainWeightmapTextureGroupSamplerFilter : SF_AnisotropicPoint;
1885   Записывает в WeightmapSampler значение RHICreateSamplerState(FSamplerStateInitializerRHI(Filter, AM_Clamp, AM_Clamp, AM_Clamp, FinalMaterialTextureMipBias))
1887 Вызывает check(WeightmapSampler.IsValid())
1888 Записывает в ViewUniformShaderParameters.LandscapeWeightmapSampler значение WeightmapSampler
1890 Если (ViewState)
1892   Записывает в ViewState->LandscapeCachedMipBias значение FinalMaterialTextureMipBias
1893   Записывает в ViewState->LandscapeWeightmapSamplerCache значение WeightmapSampler
1899 Вызывает ensureMsgf(TemporalJitterSequenceLength == 1 || IsTemporalAccumulationBasedMethod(AntiAliasingMethod) || (CustomRenderPass && FSceneCaptureCustomRenderPassUserData::Get(CustomRenderPass).bMainViewResolution), TEXT("TemporalJitterSequenceLength = %i is invalid"), TemporalJitterSequenceLength)
1901 Вызывает ensureMsgf(TemporalJitterIndex >= 0 && TemporalJitterIndex < TemporalJitterSequenceLength, TEXT("TemporalJitterIndex = %i is invalid (TemporalJitterSequenceLength = %i)"), TemporalJitterIndex, TemporalJitterSequenceLength)
1903 Записывает в ViewUniformShaderParameters.TemporalAAParams значение FVector4f( TemporalJitterIndex, TemporalJitterSequenceLength, TemporalJitterPixels.X, TemporalJitterPixels.Y)
1911 Объявляет — float ResolutionFraction = float(ViewRect.Width()) / float(UnscaledViewRect.Width());
1916 Если (PrimaryScreenPercentageMethod != EPrimaryScreenPercentageMethod::TemporalUpscale && ResolutionFraction < 1.0f)
1919   Записывает в ResolutionFraction значение 1.0f
1922 Записывает в ViewUniformShaderParameters.ResolutionFractionAndInv.X значение ResolutionFraction
1923 Записывает в ViewUniformShaderParameters.ResolutionFractionAndInv.Y значение 1.0f / ResolutionFraction
1926 Объявляет — uint32 FrameIndex = 0;
1927 Объявляет — uint32 OutputFrameIndex = 0;
1928 Если (ViewState)
1930   Записывает в FrameIndex значение ViewState->GetFrameIndex()
1931   Записывает в OutputFrameIndex значение ViewState->GetOutputFrameIndex()
1935 Записывает в ViewUniformShaderParameters.StateFrameIndexMod8 значение FrameIndex % 8
1936 Записывает в ViewUniformShaderParameters.StateFrameIndex значение FrameIndex
1937 Записывает в ViewUniformShaderParameters.StateOutputFrameIndex значение OutputFrameIndex
1941 Объявляет — const FViewInfo* PrimaryView = GetPrimaryView();
1942 Вызывает PrimaryView->CalcTranslucencyLightingVolumeBounds(OutTranslucentCascadeBoundsArray, NumTranslucentCascades)
1944 Объявляет — const int32 TranslucencyLightingVolumeDim = GetTranslucencyLightingVolumeDim();
1945 Цикл — for (int32 CascadeIndex = 0; CascadeIndex < NumTranslucentCascades; CascadeIndex++)
1947   Объявляет — const float VolumeVoxelSize = (OutTranslucentCascadeBoundsArray[CascadeIndex].Max.X - OutTranslucentCascadeBoundsArray[CascadeIndex].Min.X) / TranslucencyLightingVolumeDim;
1948   Объявляет — const FVector VolumeWorldMin = OutTranslucentCascadeBoundsArray[CascadeIndex].Min;
1949   Объявляет — const FVector3f VolumeSize = FVector3f(OutTranslucentCascadeBoundsArray[CascadeIndex].Max - VolumeWorldMin);
1950   Объявляет — const FVector3f VolumeTranslatedWorldMin = FVector3f(VolumeWorldMin + PrimaryView->ViewMatrices.GetPreViewTranslation());
1952   Записывает в ViewUniformShaderParameters.TranslucencyLightingVolumeMin[CascadeIndex] значение FVector4f(VolumeTranslatedWorldMin, 1.0f / TranslucencyLightingVolumeDim)
1953   Записывает в ViewUniformShaderParameters.TranslucencyLightingVolumeInvSize[CascadeIndex] значение FVector4f(FVector3f(1.0f) / VolumeSize, VolumeVoxelSize)
1957 Записывает в ViewUniformShaderParameters.PreExposure значение PreExposure
1958 Записывает в ViewUniformShaderParameters.OneOverPreExposure значение 1.f / PreExposure
1960 Записывает в ViewUniformShaderParameters.DepthOfFieldFocalDistance значение FinalPostProcessSettings.DepthOfFieldFocalDistance
1961 Записывает в ViewUniformShaderParameters.DepthOfFieldSensorWidth значение FinalPostProcessSettings.DepthOfFieldSensorWidth
1962 Записывает в ViewUniformShaderParameters.DepthOfFieldFocalRegion значение FinalPostProcessSettings.DepthOfFieldFocalRegion
1964 Записывает в ViewUniformShaderParameters.DepthOfFieldNearTransitionRegion значение FMath::Max(0.01f, FinalPostProcessSettings.DepthOfFieldNearTransitionRegion)
1966 Записывает в ViewUniformShaderParameters.DepthOfFieldFarTransitionRegion значение FMath::Max(0.01f, FinalPostProcessSettings.DepthOfFieldFarTransitionRegion)
1967 Записывает в ViewUniformShaderParameters.DepthOfFieldScale значение FinalPostProcessSettings.DepthOfFieldScale
1968 Записывает в ViewUniformShaderParameters.DepthOfFieldFocalLength значение 50.0f
1972 Записывает в ViewUniformShaderParameters.bSubsurfacePostprocessEnabled значение IsSubsurfaceEnabled(Family->EngineShowFlags) ? 1.0f : 0.0f
1976 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.SSS.SubSurfaceColorAsTansmittanceAtDistance"));
1977 Объявляет — const float SSSDistanceInMeters = CVar ? FMath::Clamp(CVar->GetValueOnRenderThread(), 0.05f, 1.0f) : 0.15f;
1978 Записывает в ViewUniformShaderParameters.SubSurfaceColorAsTransmittanceAtDistanceInMeters значение SSSDistanceInMeters
1983 Объявляет — FRHITexture* Texture = SubsurfaceProfile::GetSubsurfaceProfileTextureWithFallback();
1984 Объявляет — FIntVector TextureSize = Texture->GetSizeXYZ();
1985 Записывает в ViewUniformShaderParameters.SSProfilesTextureSizeAndInvSize значение FVector4f(TextureSize.X, TextureSize.Y, 1.0f / TextureSize.X, 1.0f / TextureSize.Y)
1986 Записывает в ViewUniformShaderParameters.SSProfilesTexture значение Texture
1987 Записывает в ViewUniformShaderParameters.SSProfilesSampler значение TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1988 Записывает в ViewUniformShaderParameters.SSProfilesTransmissionSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
1993 Объявляет — FRHITexture* Texture = SubsurfaceProfile::GetSSProfilesPreIntegratedTextureWithFallback();
1994 Объявляет — FIntVector TextureSize = Texture->GetSizeXYZ();
1995 Записывает в ViewUniformShaderParameters.SSProfilesPreIntegratedTextureSizeAndInvSize значение FVector4f(TextureSize.X, TextureSize.Y, 1.0f / TextureSize.X, 1.0f / TextureSize.Y)
1996 Записывает в ViewUniformShaderParameters.SSProfilesPreIntegratedTexture значение Texture
1997 Записывает в ViewUniformShaderParameters.SSProfilesPreIntegratedSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2003 Объявляет — FRHITexture* Texture = SpecularProfile::GetSpecularProfileTextureAtlasWithFallback();
2004 Объявляет — FIntVector TextureSize = Texture->GetSizeXYZ();
2005 Записывает в ViewUniformShaderParameters.SpecularProfileTextureSizeAndInvSize значение FVector4f(TextureSize.X, TextureSize.Y, 1.0f / TextureSize.X, 1.0f / TextureSize.Y)
2006 Записывает в ViewUniformShaderParameters.SpecularProfileTexture значение Texture
2007 Записывает в ViewUniformShaderParameters.SpecularProfileSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2012 Объявляет — FRHITexture* Texture = ToonProfile::GetToonProfileTextureAtlasWithFallback();
2013 Объявляет — FIntVector TextureSize = Texture->GetSizeXYZ();
2014 Записывает в ViewUniformShaderParameters.ToonProfileTextureSizeAndInvSize значение FVector4f(TextureSize.X, TextureSize.Y, 1.0f / TextureSize.X, 1.0f / TextureSize.Y)
2017 Объявляет — const float ToonProfileDitherPatternFullResolution = ViewUniformShaderParameters.ToonProfileTextureSizeAndInvSize.X;
2018 Объявляет — const float ToonProfileDitherPatternBakeResolution = ToonProfileDitherPatternFullResolution - 2.0f;
2019 Объявляет — const float ToonProfileDitherPatternBakeResolutionInv = 1.0f / ToonProfileDitherPatternBakeResolution;
2020 Записывает в ViewUniformShaderParameters.ToonProfileDitherPatternSizeAndInvSize значение FVector2f(ToonProfileDitherPatternBakeResolution, ToonProfileDitherPatternBakeResolutionInv)
2022 Записывает в ViewUniformShaderParameters.ToonProfileTexture значение Texture
2023 Записывает в ViewUniformShaderParameters.ToonProfileSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2028 Объявляет — float Value = 1.0f;
2029 Объявляет — float Value2 = 1.0f;
2032 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2033   Записывает в Value значение CVarGeneralPurposeTweak.GetValueOnRenderThread()
2034   Записывает в Value2 значение CVarGeneralPurposeTweak2.GetValueOnRenderThread()
2037 Записывает в ViewUniformShaderParameters.GeneralPurposeTweak значение Value
2038 Записывает в ViewUniformShaderParameters.GeneralPurposeTweak2 значение Value2
2041 Записывает в ViewUniformShaderParameters.DemosaicVposOffset значение 0.0f
2043 Записывает в ViewUniformShaderParameters.DemosaicVposOffset значение CVarDemosaicVposOffset.GetValueOnRenderThread()
2046 Записывает в ViewUniformShaderParameters.DecalDepthBias значение CVarDecalDepthBias.GetValueOnRenderThread() * InViewMatrices.GetPerProjectionDepthThicknessScale()
2048 Записывает в ViewUniformShaderParameters.IndirectLightingColorScale значение FVector3f(FinalPostProcessSettings.IndirectLightingColor.R * FinalPostProcessSettings.IndirectLightingIntensity, FinalPostProcessSettings.IndirectLightingColor.G * FinalPostProcessSettings.IndirectLightingIntensity, FinalPostProcessSettings.IndirectLightingColor.B * FinalPostProcessSettings.IndirectLightingIntensity)
2052 Записывает в ViewUniformShaderParameters.PrecomputedIndirectLightingColorScale значение ViewUniformShaderParameters.IndirectLightingColorScale
2056 Если (ShouldRenderLumenDiffuseGI(Scene, *this))
2058   Записывает в ViewUniformShaderParameters.PrecomputedIndirectLightingColorScale значение FVector3f::ZeroVector
2061 Записывает в ViewUniformShaderParameters.PrecomputedIndirectSpecularColorScale значение ViewUniformShaderParameters.IndirectLightingColorScale
2065 Если (ShouldRenderLumenReflections(*this, false, false, /* bIncludeStandalone */ false))
2067   Записывает в ViewUniformShaderParameters.PrecomputedIndirectSpecularColorScale значение FVector3f::ZeroVector
2070 Записывает в ViewUniformShaderParameters.NormalCurvatureToRoughnessScaleBias.X значение FMath::Clamp(CVarNormalCurvatureToRoughnessScale.GetValueOnAnyThread(), 0.0f, 2.0f)
2071 Записывает в ViewUniformShaderParameters.NormalCurvatureToRoughnessScaleBias.Y значение FMath::Clamp(CVarNormalCurvatureToRoughnessBias.GetValueOnAnyThread(), -1.0f, 1.0f)
2072 Записывает в ViewUniformShaderParameters.NormalCurvatureToRoughnessScaleBias.Z значение FMath::Clamp(CVarNormalCurvatureToRoughnessExponent.GetValueOnAnyThread(), .05f, 20.0f)
2074 Записывает в ViewUniformShaderParameters.RenderingReflectionCaptureMask значение bIsReflectionCapture ? 1.0f : 0.0f
2075 Записывает в ViewUniformShaderParameters.RealTimeReflectionCapture значение 0.0f
2076 Записывает в ViewUniformShaderParameters.RealTimeReflectionCapturePreExposure значение EyeAdaptation::GetCachedLightingPreExposure()
2078 Записывает в ViewUniformShaderParameters.bPrimitiveAlphaHoldoutEnabled значение IsPrimitiveAlphaHoldoutEnabled(*this)
2080 Записывает в ViewUniformShaderParameters.AmbientCubemapTint значение FinalPostProcessSettings.AmbientCubemapTint
2081 Записывает в ViewUniformShaderParameters.AmbientCubemapIntensity значение FinalPostProcessSettings.AmbientCubemapIntensity
2083 Записывает в ViewUniformShaderParameters.CircleDOFParams значение DiaphragmDOF::CircleDofHalfCoc(*this)
2085 Записывает в ViewUniformShaderParameters.SceneColorTextureFormatQuantizationError значение ComputePixelFormatQuantizationError(SceneTexturesConfig.ColorFormat)
2087 Если (Scene && Scene->SkyLight)
2089   Объявляет — FSkyLightSceneProxy* SkyLight = Scene->SkyLight;
2091   Объявляет — float SkyPreExposureInv = 1.0f;
2092   Если (SkyLight->bRealTimeCaptureEnabled)
2094     Записывает в SkyPreExposureInv значение 1.0f / EyeAdaptation::GetCachedLightingPreExposure()
2101   Записывает в ViewUniformShaderParameters.SkyLightColor значение Family->EngineShowFlags.SkyLighting ? SkyLight->GetEffectiveLightColor() * SkyPreExposureInv * SkylightScale : FLinearColor::Black
2103   Объявляет — bool bApplyPrecomputedBentNormalShadowing = SkyLight->bCastShadows && SkyLight->bWantsStaticShadowing;
2107   Записывает в ViewUniformShaderParameters.SkyLightApplyPrecomputedBentNormalShadowingFlag значение bApplyPrecomputedBentNormalShadowing ? 1.0f : 0.0f
2108   Записывает в ViewUniformShaderParameters.SkyLightAffectReflectionFlag значение SkyLight->bAffectReflection ? 1.0f : 0.0f
2109   Записывает в ViewUniformShaderParameters.SkyLightAffectGlobalIlluminationFlag значение SkyLight->bAffectGlobalIllumination ? 1.0f : 0.0f
2110   Записывает в ViewUniformShaderParameters.SkyLightVolumetricScatteringIntensity значение SkyLight->VolumetricScatteringIntensity
2112 Иначе
2114   Записывает в ViewUniformShaderParameters.SkyLightColor значение FLinearColor::Black
2115   Записывает в ViewUniformShaderParameters.SkyLightApplyPrecomputedBentNormalShadowingFlag значение 0.0f
2116   Записывает в ViewUniformShaderParameters.SkyLightAffectReflectionFlag значение 0.0f
2117   Записывает в ViewUniformShaderParameters.SkyLightAffectGlobalIlluminationFlag значение 0.0f
2118   Записывает в ViewUniformShaderParameters.SkyLightVolumetricScatteringIntensity значение 0.0f
2121 Если (RHIFeatureLevel == ERHIFeatureLevel::ES3_1)
2124   Операция — static_assert(sizeof(ViewUniformShaderParameters.MobileSkyIrradianceEnvironmentMap) == sizeof(FVector4f) * SKY_IRRADIANCE_ENVIRONMENT_MAP_VEC4_COUNT, "unexpected sizeof ViewUniformShaderParameters.MobileSkyIrradianceEnvironmentMap");
2126   Объявляет — const bool bSetupSkyIrradiance = Scene && Scene->SkyLight // Skylights with static lighting already had their diffuse contribution baked into lightmaps && (!Scene->SkyLight->bHasStaticLighting || !IsStaticLightingAllowed()) && Family->EngineShowFlags.SkyLighting;
2132   Объявляет — const bool bMobileRealTimeSkyLightCapture = Scene && Scene->CanSampleSkyLightRealTimeCaptureData() && Family->EngineShowFlags.SkyLighting;
2134   Если (bMobileRealTimeSkyLightCapture)
2136     Вызывает FMemory::Memcpy((void*)&ViewUniformShaderParameters.MobileSkyIrradianceEnvironmentMap, (void*)&Scene->MobileSkyLightRealTimeCaptureIrradianceEnvironmentMap, sizeof(Scene->MobileSkyLightRealTimeCaptureIrradianceEnvironmentMap))
2138   Иначе
2138     Если (bSetupSkyIrradiance)
2140       Объявляет — const FSHVectorRGB3& SkyIrradiance = Scene->SkyLight->IrradianceEnvironmentMap;
2141       Вызывает SetupSkyIrradianceEnvironmentMapConstantsFromSkyIrradiance((FVector4f*)&ViewUniformShaderParameters.MobileSkyIrradianceEnvironmentMap, SkyIrradiance)
2142       Записывает в ViewUniformShaderParameters.MobileSkyIrradianceEnvironmentMap[7].X значение Scene->SkyLight->AverageBrightness
2144     Иначе
2146       Вызывает FMemory::Memzero((FVector4f*)&ViewUniformShaderParameters.MobileSkyIrradianceEnvironmentMap, sizeof(FVector4f) * SKY_IRRADIANCE_ENVIRONMENT_MAP_VEC4_COUNT)
2149 Иначе
2151   Если (Scene && Scene->SkyIrradianceEnvironmentMap)
2153     Записывает в ViewUniformShaderParameters.SkyIrradianceEnvironmentMap значение Scene->SkyIrradianceEnvironmentMap->GetSRV()
2155   Иначе
2157     Записывает в ViewUniformShaderParameters.SkyIrradianceEnvironmentMap значение GIdentityPrimitiveBuffer.SkyIrradianceEnvironmentMapSRV
2160 Записывает в ViewUniformShaderParameters.MobilePreviewMode значение (GIsEditor && (RHIFeatureLevel == ERHIFeatureLevel::ES3_1) && GMaxRHIFeatureLevel > ERHIFeatureLevel::ES3_1) ? 1.0f : 0.0f
2166 Если ((IStereoRendering::IsStereoEyePass(StereoPass)) && (Family->Views.Num() > 1))
2168   Вызывает check(Family->Views.Num() >= 2)
2172   Объявляет — const float StereoViewportWidth = float( static_cast<const FViewInfo*>(Family->Views[1])->ViewRect.Max.X - static_cast<const FViewInfo*>(Family->Views[0])->ViewRect.Min.X);
2175   Объявляет — const float EyePaddingSize = float( static_cast<const FViewInfo*>(Family->Views[1])->ViewRect.Min.X - static_cast<const FViewInfo*>(Family->Views[0])->ViewRect.Max.X);
2179   Записывает в ViewUniformShaderParameters.HMDEyePaddingOffset значение (StereoViewportWidth - EyePaddingSize) / StereoViewportWidth
2181 Иначе
2183   Записывает в ViewUniformShaderParameters.HMDEyePaddingOffset значение 1.0f
2186 Записывает в ViewUniformShaderParameters.ReflectionCubemapMaxMip значение FMath::FloorLog2(UReflectionCaptureComponent::GetReflectionCaptureSize())
2188 Записывает в ViewUniformShaderParameters.ShowDecalsMask значение Family->EngineShowFlags.Decals ? 1.0f : 0.0f
2190 Объявляет — extern int32 GDistanceFieldAOSpecularOcclusionMode;
2191 Записывает в ViewUniformShaderParameters.DistanceFieldAOSpecularOcclusionMode значение GDistanceFieldAOSpecularOcclusionMode
2193 Записывает в ViewUniformShaderParameters.IndirectCapsuleSelfShadowingIntensity значение Scene ? Scene->DynamicIndirectShadowsSelfShadowingIntensity : 1.0f
2195 Объявляет — extern FVector GetReflectionEnvironmentRoughnessMixingScaleBiasAndLargestWeight();
2196 Записывает в ViewUniformShaderParameters.ReflectionEnvironmentRoughnessMixingScaleBiasAndLargestWeight значение (FVector3f)GetReflectionEnvironmentRoughnessMixingScaleBiasAndLargestWeight()
2198 Записывает в ViewUniformShaderParameters.StereoPassIndex значение StereoViewIndex != INDEX_NONE ? StereoViewIndex : 0
2201 Объявляет — auto XRCamera = GEngine->XRSystem ? GEngine->XRSystem->GetXRCamera() : nullptr;
2202 Объявляет — TArray<FVector2D> CameraUVs;
2203 Если (XRCamera.IsValid() && XRCamera->GetPassthroughCameraUVs_RenderThread(CameraUVs) && CameraUVs.Num() == 4)
2205   Записывает в ViewUniformShaderParameters.XRPassthroughCameraUVs[0] значение FVector4f(FVector2f(CameraUVs[0]), FVector2f(CameraUVs[1]))
2206   Записывает в ViewUniformShaderParameters.XRPassthroughCameraUVs[1] значение FVector4f(FVector2f(CameraUVs[2]), FVector2f(CameraUVs[3]))
2208 Иначе
2210   Записывает в ViewUniformShaderParameters.XRPassthroughCameraUVs[0] значение FVector4f(0, 0, 0, 1)
2211   Записывает в ViewUniformShaderParameters.XRPassthroughCameraUVs[1] значение FVector4f(1, 0, 1, 1)
2215 Если (DrawDynamicFlags & EDrawDynamicFlags::FarShadowCascade)
2217   Объявляет — extern ENGINE_API int32 GFarShadowStaticMeshLODBias;
2218   Записывает в ViewUniformShaderParameters.FarShadowStaticMeshLODBias значение GFarShadowStaticMeshLODBias
2220 Иначе
2222   Записывает в ViewUniformShaderParameters.FarShadowStaticMeshLODBias значение 0
2225 Если (GEngine->PreIntegratedSkinBRDFTexture)
2227   Объявляет — const FTextureResource* TextureResource = GEngine->PreIntegratedSkinBRDFTexture->GetResource();
2228   Если (TextureResource)
2230     Записывает в ViewUniformShaderParameters.PreIntegratedBRDF значение TextureResource->TextureRHI
2234 Объявляет — const uint32 VirtualTextureFrameIndex = ViewState ? ViewState->GetFrameIndex() : Family->FrameNumber;
2235 Объявляет — const uint32 VirtualTextureFeedbackTileSize = Family->VirtualTextureFeedbackFactor;
2236 Объявляет — VirtualTexture::FFeedbackShaderParams Params;
2237 Вызывает VirtualTexture::GetFeedbackShaderParams(VirtualTextureFrameIndex, VirtualTextureFeedbackTileSize, Params)
2238 Вызывает VirtualTexture::UpdateViewUniformShaderParameters(Params, ViewUniformShaderParameters)
2240 Записывает в ViewUniformShaderParameters.GlobalVirtualTextureMipBias значение FVirtualTextureSystem::Get().GetGlobalMipBias()
2243 Если (GSystemTextures.GGXLTCMat.IsValid() && GSystemTextures.GGXLTCAmp.IsValid())
2245   Записывает в ViewUniformShaderParameters.GGXLTCMatTexture значение GSystemTextures.GGXLTCMat->GetRHI()
2246   Записывает в ViewUniformShaderParameters.GGXLTCAmpTexture значение GSystemTextures.GGXLTCAmp->GetRHI()
2248 Если (GSystemTextures.SheenLTC.IsValid())
2250   Записывает в ViewUniformShaderParameters.SheenLTCTexture значение GSystemTextures.SheenLTC->GetRHI()
2252 Записывает в ViewUniformShaderParameters.GGXLTCMatTexture значение OrBlack2DIfNull(ViewUniformShaderParameters.GGXLTCMatTexture)
2253 Записывает в ViewUniformShaderParameters.GGXLTCAmpTexture значение OrBlack2DIfNull(ViewUniformShaderParameters.GGXLTCAmpTexture)
2254 Записывает в ViewUniformShaderParameters.SheenLTCTexture значение OrBlack2DIfNull(ViewUniformShaderParameters.SheenLTCTexture)
2255 Записывает в ViewUniformShaderParameters.GGXLTCMatSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2256 Записывает в ViewUniformShaderParameters.GGXLTCAmpSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2257 Записывает в ViewUniformShaderParameters.SheenLTCSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2261 Объявляет — FRHITexture* AtlasTexture = RectLightAtlas::GetAtlasTexture();
2262 Если (!AtlasTexture && GSystemTextures.BlackDummy.IsValid())
2264   Записывает в AtlasTexture значение GSystemTextures.BlackDummy->GetRHI()
2267 Если (AtlasTexture)
2269   Объявляет — const FIntVector AtlasSize = AtlasTexture->GetSizeXYZ();
2270   Записывает в ViewUniformShaderParameters.RectLightAtlasTexture значение AtlasTexture
2271   Записывает в ViewUniformShaderParameters.RectLightAtlasSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2272   Записывает в ViewUniformShaderParameters.RectLightAtlasMaxMipLevel значение AtlasTexture->GetNumMips() - 1
2273   Записывает в ViewUniformShaderParameters.RectLightAtlasSizeAndInvSize значение FVector4f(AtlasSize.X, AtlasSize.Y, 1.0f / AtlasSize.X, 1.0f / AtlasSize.Y)
2275 Записывает в ViewUniformShaderParameters.RectLightAtlasTexture значение OrBlack2DIfNull(ViewUniformShaderParameters.RectLightAtlasTexture)
2280 Объявляет — FRHITexture* AtlasTexture = IESAtlas::GetAtlasTexture();
2281 Если (!AtlasTexture && GSystemTextures.BlackArrayDummy.IsValid())
2283   Записывает в AtlasTexture значение GSystemTextures.BlackArrayDummy->GetRHI()
2286 Если (AtlasTexture)
2288   Объявляет — const FIntVector AtlasSize = AtlasTexture->GetSizeXYZ();
2289   Записывает в ViewUniformShaderParameters.IESAtlasTexture значение AtlasTexture
2290   Записывает в ViewUniformShaderParameters.IESAtlasSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2291   Записывает в ViewUniformShaderParameters.IESAtlasSizeAndInvSize значение FVector4f(AtlasSize.X, AtlasSize.Y, 1.0f / AtlasSize.X, 1.0f / AtlasSize.Y)
2293 Записывает в ViewUniformShaderParameters.IESAtlasTexture значение OrBlack2DArrayIfNull(ViewUniformShaderParameters.IESAtlasTexture)
2297 Вызывает SetUpViewHairRenderInfo(*this, ViewUniformShaderParameters.HairRenderInfo, ViewUniformShaderParameters.HairRenderInfoBits, ViewUniformShaderParameters.HairComponents)
2298 Записывает в ViewUniformShaderParameters.HairScatteringLUTTexture значение nullptr
2299 Если (GSystemTextures.HairLUT0.IsValid() && GSystemTextures.HairLUT0->GetRHI())
2301   Записывает в ViewUniformShaderParameters.HairScatteringLUTTexture значение GSystemTextures.HairLUT0->GetRHI()
2303 Записывает в ViewUniformShaderParameters.HairScatteringLUTTexture значение OrBlack3DIfNull(ViewUniformShaderParameters.HairScatteringLUTTexture)
2304 Записывает в ViewUniformShaderParameters.HairScatteringLUTSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2308 Объявляет — const FShadingEnergyConservationData ShadingEnergyConservationData = ShadingEnergyConservation::GetData(*this);
2309 Записывает в ViewUniformShaderParameters.bShadingEnergyConservation значение ShadingEnergyConservationData.bEnergyConservation ? 1u : 0u
2310 Записывает в ViewUniformShaderParameters.bShadingEnergyPreservation значение ShadingEnergyConservationData.bEnergyPreservation ? 1u : 0u
2311 Записывает в ViewUniformShaderParameters.ShadingEnergyGGXSpecTexture значение ShadingEnergyConservationData.GGXSpecEnergyTexture ? ShadingEnergyConservationData.GGXSpecEnergyTexture->GetRHI() : nullptr
2312 Записывает в ViewUniformShaderParameters.ShadingEnergyGGXMaxSpecTexture значение ShadingEnergyConservationData.GGXMaxSpecEnergyTexture ? ShadingEnergyConservationData.GGXMaxSpecEnergyTexture->GetRHI() : nullptr
2313 Записывает в ViewUniformShaderParameters.ShadingEnergyGGXGlassTexture значение ShadingEnergyConservationData.GGXGlassEnergyTexture ?ShadingEnergyConservationData.GGXGlassEnergyTexture->GetRHI() : nullptr
2314 Записывает в ViewUniformShaderParameters.ShadingEnergyClothSpecTexture значение ShadingEnergyConservationData.ClothEnergyTexture ? ShadingEnergyConservationData.ClothEnergyTexture->GetRHI() : nullptr
2315 Записывает в ViewUniformShaderParameters.ShadingEnergyDiffuseTexture значение ShadingEnergyConservationData.DiffuseEnergyTexture ? ShadingEnergyConservationData.DiffuseEnergyTexture->GetRHI() : nullptr
2317 Записывает в ViewUniformShaderParameters.ShadingEnergyGGXSpecTexture значение OrBlack2DIfNull(ViewUniformShaderParameters.ShadingEnergyGGXSpecTexture)
2318 Записывает в ViewUniformShaderParameters.ShadingEnergyGGXMaxSpecTexture значение OrBlack2DIfNull(ViewUniformShaderParameters.ShadingEnergyGGXMaxSpecTexture)
2319 Записывает в ViewUniformShaderParameters.ShadingEnergyGGXGlassTexture значение OrBlack3DIfNull(ViewUniformShaderParameters.ShadingEnergyGGXGlassTexture)
2320 Записывает в ViewUniformShaderParameters.ShadingEnergyClothSpecTexture значение OrBlack2DIfNull(ViewUniformShaderParameters.ShadingEnergyClothSpecTexture)
2321 Записывает в ViewUniformShaderParameters.ShadingEnergyDiffuseTexture значение OrBlack2DIfNull(ViewUniformShaderParameters.ShadingEnergyDiffuseTexture)
2322 Записывает в ViewUniformShaderParameters.ShadingEnergySampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2325 Записывает в ViewUniformShaderParameters.GlintSampler значение TStaticSamplerState<SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2327 Объявляет — const FGlintShadingLUTsStateData GlintData = FGlintShadingLUTsStateData::GetParameters(*this);
2328 Записывает в ViewUniformShaderParameters.GlintTexture значение GlintData.RHIGlintShadingLUTs
2329 Записывает в ViewUniformShaderParameters.GlintLUTParameters0 значение FVector4f( GlintData.Dictionary_Alpha, *reinterpret_cast<const float*>(&GlintData.Dictionary_N), *reinterpret_cast<const float*>(&GlintData.Dictionary_NLevels), Substrate::GlintLevelBias())
2334 Записывает в ViewUniformShaderParameters.GlintLUTParameters1 значение FVector4f( Substrate::GlintLevelMin(), 0.0f, 0.0f, 0.0f)
2338 Записывает в ViewUniformShaderParameters.GlintTexture значение OrBlack2DArrayIfNull(ViewUniformShaderParameters.GlintTexture)
2340 Записывает в ViewUniformShaderParameters.SimpleVolumeTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2341 Записывает в ViewUniformShaderParameters.SimpleVolumeEnvTextureSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
2343 Если (GEngine->SimpleVolumeTexture)
2345   Объявляет — const FTextureResource* SimpleVolumeTextureResources = GEngine->SimpleVolumeTexture->GetResource();
2346   Если (SimpleVolumeTextureResources)
2348     Записывает в ViewUniformShaderParameters.SimpleVolumeTexture значение SimpleVolumeTextureResources->TextureRHI->GetTexture3D()
2351 Записывает в ViewUniformShaderParameters.SimpleVolumeTexture значение OrBlack3DIfNull(ViewUniformShaderParameters.SimpleVolumeTexture)
2353 Если (GEngine->SimpleVolumeEnvTexture)
2355   Объявляет — const FTextureResource* SimpleVolumeEnvTextureResources = GEngine->SimpleVolumeEnvTexture->GetResource();
2356   Если (SimpleVolumeEnvTextureResources)
2358     Записывает в ViewUniformShaderParameters.SimpleVolumeEnvTexture значение SimpleVolumeEnvTextureResources->TextureRHI->GetTexture3D()
2361 Записывает в ViewUniformShaderParameters.SimpleVolumeEnvTexture значение OrBlack3DIfNull(ViewUniformShaderParameters.SimpleVolumeEnvTexture)
2364 Если (WaterDataBuffer.IsValid() && WaterIndirectionBuffer.IsValid())
2366   Записывает в ViewUniformShaderParameters.WaterIndirection значение WaterIndirectionBuffer.GetReference()
2367   Записывает в ViewUniformShaderParameters.WaterData значение WaterDataBuffer.GetReference()
2369 Иначе
2371   Записывает в ViewUniformShaderParameters.WaterIndirection значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
2372   Записывает в ViewUniformShaderParameters.WaterData значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
2374 Записывает в ViewUniformShaderParameters.WaterInfoTextureViewIndex значение WaterInfoTextureViewIndex
2376 Если (LandscapePerComponentDataBuffer.IsValid() && LandscapeIndirectionBuffer.IsValid())
2378   Записывает в ViewUniformShaderParameters.LandscapeIndirection значение LandscapeIndirectionBuffer.GetReference()
2379   Записывает в ViewUniformShaderParameters.LandscapePerComponentData значение LandscapePerComponentDataBuffer.GetReference()
2381 Иначе
2383   Записывает в ViewUniformShaderParameters.LandscapeIndirection значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
2384   Записывает в ViewUniformShaderParameters.LandscapePerComponentData значение GWhiteVertexBufferWithSRV->ShaderResourceViewRHI
2387 Записывает в ViewUniformShaderParameters.GPUSceneViewId значение SceneRendererPrimaryViewId
2390 Объявляет — FBlueNoiseParameters BlueNoiseParam = GetBlueNoiseParametersForView();
2391 Записывает в ViewUniformShaderParameters.BlueNoiseScalarTexture значение BlueNoiseParam.ScalarTexture
2392 Записывает в ViewUniformShaderParameters.BlueNoiseDimensions значение BlueNoiseParam.Dimensions
2393 Записывает в ViewUniformShaderParameters.BlueNoiseModuloMasks значение BlueNoiseParam.ModuloMasks
```

<a id="sym-1542068"></a>

## FViewInfo::SetupUniformBufferParameters::__anon7f4b3a850202

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 1502 · function

```
FViewInfo::SetupUniformBufferParameters::__anon7f4b3a850202(uint32 Index)
```

Лямбда AST · строки 1502–1512

```
1501 Захват лямбды — [&]
1503 Вызывает check(Index < NUM_ATMOSPHERE_LIGHTS)
1504 Записывает в ViewUniformShaderParameters.AtmosphereLightDiscCosHalfApexAngle_PPTrans[Index] значение FVector4f(1.0f, 0.0f, 0.0f, 0.0f)
1505 Записывает в ViewUniformShaderParameters.AtmosphereLightDiscLuminance[Index] значение FLinearColor::Black
1506 Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[Index] значение FLinearColor::Black
1507 Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOnGroundPostTransmittance[Index].A значение 0.0f
1508 Записывает в ViewUniformShaderParameters.AtmosphereLightIlluminanceOuterSpace[Index] значение FLinearColor::Black
1511 Записывает в ViewUniformShaderParameters.AtmosphereLightDirection[Index] значение FVector3f(Index == 0 && Scene && Scene->SimpleDirectionalLight && Scene->SimpleDirectionalLight->Proxy ? -Scene->SimpleDirectionalLight->Proxy->GetDirection() : DefaultSunDirection)
```

<a id="sym-1542069"></a>

## FViewInfo::InitRHIResources

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2397 · function

```
void FViewInfo::InitRHIResources(uint32 OverrideNumMSAASamples)
```

AST · строки 2397–2428

```
2399 Объявляет — FBox VolumeBounds[TVC_MAX];
2401 Вызывает check(IsInRenderingThread())
2403 Если (!CachedViewUniformShaderParameters)
2405   Записывает в CachedViewUniformShaderParameters значение MakeUnique<FViewUniformShaderParameters>()
2408 Вызывает SetupUniformBufferParameters( VolumeBounds, TVC_MAX, *CachedViewUniformShaderParameters)
2413 Если (OverrideNumMSAASamples > 0)
2415   Записывает в CachedViewUniformShaderParameters->NumSceneColorMSAASamples значение OverrideNumMSAASamples
2418 Вызывает CreateViewUniformBuffers(*CachedViewUniformShaderParameters)
2420 Объявляет — const int32 TranslucencyLightingVolumeDim = GetTranslucencyLightingVolumeDim();
2422 Цикл — for (int32 CascadeIndex = 0; CascadeIndex < TVC_MAX; CascadeIndex++)
2424   Записывает в TranslucencyLightingVolumeMin[CascadeIndex] значение VolumeBounds[CascadeIndex].Min
2425   Записывает в TranslucencyVolumeVoxelSize[CascadeIndex] значение (VolumeBounds[CascadeIndex].Max.X - VolumeBounds[CascadeIndex].Min.X) / TranslucencyLightingVolumeDim
2426   Записывает в TranslucencyLightingVolumeSize[CascadeIndex] значение VolumeBounds[CascadeIndex].Max - VolumeBounds[CascadeIndex].Min
```

<a id="sym-1542070"></a>

## FViewInfo::CreateViewUniformBuffers

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2430 · function

```
void FViewInfo::CreateViewUniformBuffers(const FViewUniformShaderParameters & Params)
```

AST · строки 2430–2453

```
2432 Записывает в ViewUniformBuffer значение TUniformBufferRef<FViewUniformShaderParameters>::CreateUniformBufferImmediate(Params, UniformBuffer_SingleFrame)
2433 Если (bShouldBindInstancedViewUB)
2435   Объявляет — FInstancedViewUniformShaderParameters LocalInstancedViewUniformShaderParameters;
2437   Вызывает InstancedViewParametersUtils::CopyIntoInstancedViewParameters(LocalInstancedViewUniformShaderParameters, Params, 0)
2439   Если (const FViewInfo* InstancedView = GetInstancedView())
2442     Вызывает checkf(InstancedView->CachedViewUniformShaderParameters.IsValid(), TEXT("Instanced view should have had its RHI resources initialized first. Check InitViews order."))
2443     Вызывает InstancedViewParametersUtils::CopyIntoInstancedViewParameters(LocalInstancedViewUniformShaderParameters, *InstancedView->CachedViewUniformShaderParameters, 1)
2445   Иначе
2448     Вызывает InstancedViewParametersUtils::CopyIntoInstancedViewParameters(LocalInstancedViewUniformShaderParameters, Params, 1)
2451   Записывает в InstancedViewUniformBuffer значение TUniformBufferRef<FInstancedViewUniformShaderParameters>::CreateUniformBufferImmediate(LocalInstancedViewUniformShaderParameters, UniformBuffer_SingleFrame)
```

<a id="sym-1542071"></a>

## FViewInfo::GetFamilyViewRect

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2457 · function

```
FIntRect FViewInfo::GetFamilyViewRect() const
```

AST · строки 2457–2470

```
2459 Если (IsInstancedStereo())
2461   Возвращает ViewRectWithSecondaryViews
2464 Объявляет — FIntRect FamilyRect = {};
2465 Цикл — for (uint64 ViewIdx = 0, NumViews = (uint64)Family->Views.Num(); ViewIdx < NumViews; ++ViewIdx)
2467   Вызывает FamilyRect.Union(static_cast<const FViewInfo*>(Family->Views[ViewIdx])->ViewRect)
2469 Возвращает FamilyRect
```

<a id="sym-1542072"></a>

## FViewInfo::GetUnscaledFamilyViewRect

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2472 · function

```
FIntRect FViewInfo::GetUnscaledFamilyViewRect() const
```

AST · строки 2472–2489

```
2474 Объявляет — FIntRect FamilyRect = {};
2475 Цикл — for (uint64 ViewIdx = 0, NumViews = (uint64)Family->Views.Num(); ViewIdx < NumViews; ++ViewIdx)
2477   Вызывает FamilyRect.Union(static_cast<const FViewInfo*>(Family->Views[ViewIdx])->UnscaledViewRect)
2479   Если (IsInstancedStereo())
2481     Перебор — for (const FSceneView* SecondaryView : GetSecondaryViews())
2483       Объявляет — const FViewInfo& InstancedView = static_cast<const FViewInfo&>(*SecondaryView);
2484       Вызывает FamilyRect.Union(InstancedView.UnscaledViewRect)
2488 Возвращает FamilyRect
```

<a id="sym-1542073"></a>

## FViewInfo::BeginRenderView

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2491 · function

```
void FViewInfo::BeginRenderView() const
```

AST · строки 2491–2500

```
2493 Объявляет — const bool bShouldWaitForPersistentViewUniformBufferExtensionsJobs = true;
2496 Перебор — for (IPersistentViewUniformBufferExtension* Extension : PersistentViewUniformBufferExtensions)
2498   Вызывает Extension->BeginRenderView(this, bShouldWaitForPersistentViewUniformBufferExtensionsJobs)
```

<a id="sym-1542074"></a>

## FViewInfo::GetShaderParameters

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2502 · function

```
FViewShaderParameters FViewInfo::GetShaderParameters() const
```

AST · строки 2502–2510

```
2504 Объявляет — FViewShaderParameters Parameters;
2505 Записывает в Parameters.View значение ViewUniformBuffer
2506 Записывает в Parameters.InstancedView значение InstancedViewUniformBuffer
2508 Вызывает checkf(InstancedViewUniformBuffer.IsValid() || !bShouldBindInstancedViewUB, TEXT("A view that is a part of the stereo pair has bogus state for InstancedView."))
2509 Возвращает Parameters
```

<a id="sym-1542075"></a>

## FViewInfo::GetPrimaryView

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2512 · function

```
const FViewInfo * FViewInfo::GetPrimaryView() const
```

AST · строки 2512–2522

```
2515 Если (Family && Family->Views.IsValidIndex(PrimaryViewIndex))
2517   Объявляет — const FSceneView* PrimaryView = Family->Views[PrimaryViewIndex];
2518   Вызывает check(PrimaryView->bIsViewInfo)
2519   Возвращает static_cast<const FViewInfo*>(PrimaryView)
2521 Возвращает this
```

<a id="sym-1542076"></a>

## GetNullMobileDirectionalLightShaderParameters

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2524 · prototype

```
TUniformBufferRef<FMobileDirectionalLightShaderParameters> & GetNullMobileDirectionalLightShaderParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1542077"></a>

## FViewInfo::CreateSnapshot

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2526 · function

```
FViewInfo * FViewInfo::CreateSnapshot(EViewSnapshotType Type) const
```

Возвращает результат ViewSnapshotCache::Create с аргументами this, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2526–2529

```
2528 Возвращает ViewSnapshotCache::Create(this, Type)
```

<a id="sym-1542078"></a>

## FViewInfo::GetDynamicMeshElementRange

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2531 · function

```
FInt32Range FViewInfo::GetDynamicMeshElementRange(uint32 PrimitiveIndex) const
```

AST · строки 2531–2545

```
2534 Если (PrimitiveVisibilityMap[PrimitiveIndex])
2536   Объявляет — const FPrimitiveViewRelevance& ViewRelevance = PrimitiveViewRelevanceMap[PrimitiveIndex];
2537   Если (ViewRelevance.bDynamicRelevance)
2540     Возвращает FInt32Range(DynamicMeshElementRanges[PrimitiveIndex].X, DynamicMeshElementRanges[PrimitiveIndex].Y)
2544 Возвращает FInt32Range::Empty()
```

<a id="sym-1542079"></a>

## FViewInfo::GetVolumetricCloudTexture

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2547 · function

```
FRDGTextureRef FViewInfo::GetVolumetricCloudTexture(FRDGBuilder & GraphBuilder) const
```

AST · строки 2547–2554

```
2549 Если (State)
2551   Возвращает State->GetVolumetricCloudTexture(GraphBuilder)
2553 Возвращает nullptr
```

<a id="sym-1542080"></a>

## FViewInfo::GetEyeAdaptationViewState

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2556 · function

```
FSceneViewState * FViewInfo::GetEyeAdaptationViewState() const
```

AST · строки 2556–2559

```
2558 Возвращает static_cast<FSceneViewState*>(EyeAdaptationViewState)
```

<a id="sym-1542081"></a>

## FViewInfo::GetEyeAdaptationBuffer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2561 · function

```
FRDGPooledBuffer * FViewInfo::GetEyeAdaptationBuffer(FRDGBuilder & GraphBuilder) const
```

AST · строки 2561–2568

```
2563 Если (FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState())
2565   Возвращает EffectiveViewState->GetCurrentEyeAdaptationBuffer(GraphBuilder)
2567 Возвращает nullptr
```

<a id="sym-1542082"></a>

## FViewInfo::SwapEyeAdaptationBuffers

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2570 · function

```
void FViewInfo::SwapEyeAdaptationBuffers() const
```

AST · строки 2570–2576

```
2572 Если (FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState())
2574   Вызывает EffectiveViewState->SwapEyeAdaptationBuffers()
```

<a id="sym-1542083"></a>

## FViewInfo::UpdateEyeAdaptationLastExposureFromBuffer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2578 · function

```
void FViewInfo::UpdateEyeAdaptationLastExposureFromBuffer() const
```

AST · строки 2578–2584

```
2580 Если (FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState())
2582   Вызывает EffectiveViewState->UpdateEyeAdaptationLastExposureFromBuffer()
```

<a id="sym-1542084"></a>

## FViewInfo::EnqueueEyeAdaptationExposureBufferReadback

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2586 · function

```
void FViewInfo::EnqueueEyeAdaptationExposureBufferReadback(FRDGBuilder & GraphBuilder) const
```

AST · строки 2586–2592

```
2588 Если (FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState())
2590   Вызывает EffectiveViewState->EnqueueEyeAdaptationExposureBufferReadback(GraphBuilder)
```

<a id="sym-1542085"></a>

## FViewInfo::ShouldUpdateEyeAdaptationBuffer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2594 · function

```
bool FViewInfo::ShouldUpdateEyeAdaptationBuffer() const
```

AST · строки 2594–2607

```
2597 Вызывает check(EyeAdaptationViewState)
2600 Если (EyeAdaptationViewState == reinterpret_cast<const FSceneViewStateInterface*>(ViewState))
2602   Возвращает true
2606 Возвращает EyeAdaptationViewState->HasValidEyeAdaptationBuffer() == false
```

<a id="sym-1542086"></a>

## FViewInfo::GetLastEyeAdaptationExposure

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2609 · function

```
float FViewInfo::GetLastEyeAdaptationExposure() const
```

AST · строки 2609–2616

```
2611 Если (const FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState())
2613   Возвращает EffectiveViewState->GetLastEyeAdaptationExposure()
2615 Возвращает 0.0f
```

<a id="sym-1542087"></a>

## FViewInfo::GetLastAverageLocalExposure

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2618 · function

```
float FViewInfo::GetLastAverageLocalExposure() const
```

AST · строки 2618–2625

```
2620 Если (const FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState())
2622   Возвращает EffectiveViewState->GetLastAverageLocalExposure()
2624 Возвращает 1.0f
```

<a id="sym-1542088"></a>

## FViewInfo::GetLastAverageSceneLuminance

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2627 · function

```
float FViewInfo::GetLastAverageSceneLuminance() const
```

AST · строки 2627–2634

```
2629 Если (const FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState())
2631   Возвращает EffectiveViewState->GetLastAverageSceneLuminance()
2633 Возвращает 0.0f
```

<a id="sym-1542089"></a>

## FViewInfo::SetValidTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2636 · function

```
void FViewInfo::SetValidTonemappingLUT() const
```

AST · строки 2636–2642

```
2638 Если (FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState())
2640   Вызывает EffectiveViewState->SetValidTonemappingLUT()
```

<a id="sym-1542090"></a>

## FViewInfo::GetTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2644 · function

```
IPooledRenderTarget * FViewInfo::GetTonemappingLUT() const
```

AST · строки 2644–2652

```
2646 Объявляет — FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState();
2647 Если (EffectiveViewState && EffectiveViewState->HasValidTonemappingLUT())
2649   Возвращает EffectiveViewState->GetTonemappingLUT()
2651 Возвращает nullptr
```

<a id="sym-1542091"></a>

## FViewInfo::GetTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2654 · function

```
IPooledRenderTarget * FViewInfo::GetTonemappingLUT(FRHICommandList & RHICmdList,const int32 LUTSize,const bool bNeedFloatOutput) const
```

AST · строки 2654–2662

```
2656 Объявляет — FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState();
2657 Если (EffectiveViewState)
2659   Возвращает EffectiveViewState->GetTonemappingLUT(RHICmdList, LUTSize, bNeedFloatOutput)
2661 Возвращает nullptr
```

<a id="sym-1542092"></a>

## FViewInfo::GetInnerTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2664 · function

```
IPooledRenderTarget * FViewInfo::GetInnerTonemappingLUT(FRHICommandList & RHICmdList,const int32 LUTSize,const bool bNeedFloatOutput) const
```

AST · строки 2664–2672

```
2666 Объявляет — FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState();
2667 Если (EffectiveViewState)
2669   Возвращает EffectiveViewState->GetInnerTonemappingLUT(RHICmdList, LUTSize, bNeedFloatOutput)
2671 Возвращает nullptr
```

<a id="sym-1542093"></a>

## FViewInfo::ClearInnerTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2674 · function

```
void FViewInfo::ClearInnerTonemappingLUT() const
```

AST · строки 2674–2681

```
2676 Объявляет — FSceneViewState* EffectiveViewState = GetEyeAdaptationViewState();
2677 Если (EffectiveViewState)
2679   Вызывает EffectiveViewState->ClearInnerTonemappingLUT()
```

<a id="sym-1542094"></a>

## FViewInfo::RequiresDebugMaterials

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2683 · function

```
bool FViewInfo::RequiresDebugMaterials() const
```

AST · строки 2683–2690

```
2686 Объявляет — static const bool bCanUseDebugMaterials = ShouldCompileODSCOnlyShaders();
2688 Возвращает bCanUseDebugMaterials && (Family != nullptr && Family->EngineShowFlags.VisualizeVirtualTexture)
```

<a id="sym-1542095"></a>

## FDisplayInternalsData::Setup

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2692 · function

```
void FDisplayInternalsData::Setup(UWorld * World)
```

AST с фрагментами · строки 2692–2708

```
2694 Записывает в DisplayInternalsCVarValue значение 0
2696 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2697   Записывает в DisplayInternalsCVarValue значение CVarDisplayInternals.GetValueOnGameThread()
2699   Если (IsValid())
2701     Ветка препроцессора — #if WITH_AUTOMATION_TESTS
2703       Объявляет — extern ENGINE_API uint32 GStreamAllResourcesStillInFlight;
2704       Записывает в NumPendingStreamingRequests значение GStreamAllResourcesStillInFlight
```

<a id="sym-1542096"></a>

## FSortedShadowMaps::Release

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2710 · function

```
void FSortedShadowMaps::Release()
```

AST · строки 2710–2723

```
2712 Цикл — for (int32 AtlasIndex = 0; AtlasIndex < ShadowMapAtlases.Num(); AtlasIndex++)
2714   Вызывает ShadowMapAtlases[AtlasIndex].RenderTargets.Release()
2717 Цикл — for (int32 AtlasIndex = 0; AtlasIndex < ShadowMapCubemaps.Num(); AtlasIndex++)
2719   Вызывает ShadowMapCubemaps[AtlasIndex].RenderTargets.Release()
2722 Вызывает PreshadowCache.RenderTargets.Release()
```

<a id="sym-1542097"></a>

## PreparePostProcessSettingTextureForRenderer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2725 · function

```
bool PreparePostProcessSettingTextureForRenderer(const FViewInfo & View,UTexture2D * Texture2D,const TCHAR * TextureUsageName)
```

AST с фрагментами · строки 2725–2775

```
2727 Вызывает check(IsInGameThread())
2729 Объявляет — bool bIsValid = Texture2D != nullptr;
2731 Если (bIsValid)
2733   Объявляет — const int32 CinematicTextureGroups = 0;
2734   Объявляет — const float Seconds = 5.0f;
2735   Вызывает Texture2D->SetForceMipLevelsToBeResident(Seconds, CinematicTextureGroups)
2738 Объявляет — const uint32 FramesPerWarning = 15;
2740 Если (bIsValid && (Texture2D->IsFullyStreamedIn() == false || Texture2D->HasPendingInitOrStreaming()))
2742   Если ((View.Family->FrameNumber % FramesPerWarning) == 0)
2744     Вызывает UE_LOGF(LogRenderer, Warning, "The %ls texture is not streamed in.", TextureUsageName)
2747   Записывает в bIsValid значение false
2750 Если (bIsValid && Texture2D->bHasStreamingUpdatePending == true)
2752   Если ((View.Family->FrameNumber % FramesPerWarning) == 0)
2754     Вызывает UE_LOGF(LogRenderer, Warning, "The %ls texture has pending update.", TextureUsageName)
2757   Записывает в bIsValid значение false
2760 Ветка препроцессора — #if WITH_EDITOR
2761   Если (bIsValid && Texture2D->IsDefaultTexture())
2763     Если (bIsValid && (!Texture2D->GetResource() || Texture2D->GetResource()->IsProxy()))
2763       Операция — 
2766 Если ((View.Family->FrameNumber % FramesPerWarning) == 0)
2768   Вызывает UE_LOGF(LogRenderer, Warning, "The %ls texture is still using the default texture proxy.", TextureUsageName)
2771 Записывает в bIsValid значение false
2774 Возвращает bIsValid
```

<a id="sym-1542098"></a>

## CheckPointer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2778 · function

```
T * CheckPointer(T * Ptr)
```

AST · строки 2778–2782

```
2780 Вызывает check(Ptr != nullptr)
2781 Возвращает Ptr
```

<a id="sym-1542099"></a>

## FViewFamilyInfo::FViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2784 · function

```
FViewFamilyInfo::FViewFamilyInfo(const FSceneViewFamily & InViewFamily)
```

AST · строки 2784–2791

```
2785 Инициализирует — : FSceneViewFamily(InViewFamily)
2787 Записывает в bIsViewFamilyInfo значение true
2789 Записывает в SceneTextures значение new FSceneTextures
2790 Записывает в SceneTextures->Owner значение this
```

<a id="sym-1542100"></a>

## FViewFamilyInfo::FViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2795 · function

```
FViewFamilyInfo::FViewFamilyInfo(const FSceneViewFamily::ConstructionValues & CVS,const FViewFamilyInfo & MainViewFamily)
```

AST · строки 2795–2801

```
2796 Инициализирует — : FSceneViewFamily(CVS)
2798 Записывает в bIsViewFamilyInfo значение true
2800 Записывает в SceneTextures значение MainViewFamily.SceneTextures
```

<a id="sym-1542101"></a>

## FViewFamilyInfo::~FViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2803 · function

```
FViewFamilyInfo::~FViewFamilyInfo()
```

AST · строки 2803–2809

```
2805 Если (SceneTextures && SceneTextures->Owner == this)
2807   Операция — delete SceneTextures
```

<a id="sym-1542102"></a>

## FSceneRenderer::FCustomRenderPassInfo::FCustomRenderPassInfo

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2811 · function

```
FSceneRenderer::FCustomRenderPassInfo::FCustomRenderPassInfo(const FSceneViewFamily::ConstructionValues & CVS)
```

Границы Ctags · строки 2811–2814

```
2813 Пустое тело функции.
```

<a id="sym-1542103"></a>

## FSceneRenderer::FCustomRenderPassInfo::FCustomRenderPassInfo

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2816 · function

```
FSceneRenderer::FCustomRenderPassInfo::FCustomRenderPassInfo(const FSceneViewFamily::ConstructionValues & CVS,const FViewFamilyInfo & MainViewFamily)
```

Границы Ctags · строки 2816–2819

```
2818 Пустое тело функции.
```

<a id="sym-1542104"></a>

## RDG_REGISTER_BLACKBOARD_STRUCT

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2834 · prototype

```
RDG_REGISTER_BLACKBOARD_STRUCT(FSceneUniformBufferBlackboardStruct)
```

[Одноимённые определения макроса](macros.md#macro-1714)

<a id="sym-1542105"></a>

## FSceneRendererBase::SetActiveInstance

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2836 · function

```
void FSceneRendererBase::SetActiveInstance(FRDGBuilder & GraphBuilder,FSceneRendererBase * SceneRenderer)
```

AST · строки 2836–2839

```
2838 Записывает в GraphBuilder.Blackboard.GetOrCreate<FSceneUniformBufferBlackboardStruct>().SceneRenderer значение SceneRenderer
```

<a id="sym-1542106"></a>

## FSceneRendererBase::GetActiveInstance

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2841 · function

```
FSceneRendererBase * FSceneRendererBase::GetActiveInstance(FRDGBuilder & GraphBuilder)
```

AST · строки 2841–2848

```
2843 Если (const FSceneUniformBufferBlackboardStruct* Struct = GraphBuilder.Blackboard.Get<FSceneUniformBufferBlackboardStruct>())
2845   Возвращает Struct->SceneRenderer
2847 Возвращает nullptr
```

<a id="sym-1542107"></a>

## FSceneRendererBase::GetHZBViewRect

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2850 · function

```
FIntRect FSceneRendererBase::GetHZBViewRect(const FViewInfo & View)
```

AST · строки 2850–2853

```
2852 Возвращает CVarHZBUseUpperBoundViewRect.GetValueOnRenderThread() != 0 ? View.UpperBoundViewRect : View.ViewRect
```

<a id="sym-1542108"></a>

## FSceneRenderer::FSceneRenderer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 2855 · function

```
FSceneRenderer::FSceneRenderer(const FSceneViewFamily * InViewFamily,FHitProxyConsumer * HitProxyConsumer)
```

AST · строки 2855–3342

```
2856 Инициализирует — : FSceneRendererBase(*CheckPointer(CheckPointer(CheckPointer(InViewFamily)->Scene)->GetRenderScene())) , DepthPass(GetDepthPassInfo(Scene)) , ViewFamily(*InViewFamily) , VirtualShadowMapArray(*Scene) , bHasRequestedToggleFreeze(false) , bUsedPrecomputedVisibility(false) , bGPUMasksComputed(false) , FamilySize(0, 0) , GPUSceneDynamicContext(CheckPointer(Scene)->GPUScene) , bShadowDepthRenderCompleted(false)
2867 Вызывает check(Scene != nullptr)
2869 Вызывает check(IsInGameThread())
2871 Вызывает ViewFamily.SetSceneRenderer(this)
2874 Объявляет — bool bAnyViewIsLocked = false;
2875 Вызывает Views.Empty(InViewFamily->Views.Num())
2876 Цикл — for (int32 ViewIndex = 0;ViewIndex < InViewFamily->Views.Num();ViewIndex++)
2878   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
2879     Цикл — for (int32 ViewIndex2 = 0;ViewIndex2 < InViewFamily->Views.Num();ViewIndex2++)
2881       Если (ViewIndex != ViewIndex2 && InViewFamily->Views[ViewIndex]->State != nullptr)
2884         Вызывает check(InViewFamily->Views[ViewIndex]->State != InViewFamily->Views[ViewIndex2]->State)
2890   Объявляет — FViewInfo* ViewInfo = &Views.Emplace_GetRef(InViewFamily->Views[ViewIndex]);
2891   Записывает в ViewFamily.Views[ViewIndex] значение ViewInfo
2892   Записывает в ViewInfo->Family значение &ViewFamily
2893   Обновляет bAnyViewIsLocked операцией |= с ViewInfo->bIsLocked
2896   Записывает в ViewInfo->DynamicPrimitiveCollector значение FGPUScenePrimitiveCollector(&GPUSceneDynamicContext)
2897   Записывает в ViewInfo->RayTracingDynamicPrimitiveCollector значение FGPUScenePrimitiveCollector(&GPUSceneDynamicContext)
2899   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2900     Если (float ViewRollAngle = CVarTestViewRollAngle.GetValueOnGameThread())
2902       Объявляет — FViewMatrices& CurrentMatrices = ViewInfo->ViewMatrices;
2904       Объявляет — FRotator Rotate(/* InPitch = */ 0.0, /* InYaw = */ ViewRollAngle, /* Roll = */ 0.0);
2905       Объявляет — FMatrix Rotation = FRotationMatrix::Make(Rotate);
2907       Объявляет — FViewMatrices::FMinimalInitializer NewMatrices;
2908       Записывает в NewMatrices.ViewRotationMatrix значение CurrentMatrices.GetWorldToView().RemoveTranslation() * Rotation
2909       Записывает в NewMatrices.ProjectionMatrix значение CurrentMatrices.GetViewToClip()
2910       Записывает в NewMatrices.ViewOrigin значение CurrentMatrices.GetViewOrigin()
2911       Записывает в NewMatrices.ConstrainedViewRect значение ViewInfo->CameraConstrainedViewRect
2912       Записывает в NewMatrices.CameraToViewTarget значение CurrentMatrices.GetCameraToViewTarget()
2914       Записывает в CurrentMatrices значение FViewMatrices(NewMatrices)
2918   Вызывает check(ViewInfo->ViewRect.Area() == 0)
2920   Ветка препроцессора — #if WITH_EDITOR
2922     Записывает в ViewInfo->bAllowTranslucentPrimitivesInHitProxy значение GEngine->AllowSelectTranslucent() || // User preference enabled? !ViewInfo->IsPerspectiveProjection()
2928   Если (ViewInfo->Drawer)
2930     Объявляет — FViewElementPDI ViewElementPDI(ViewInfo, HitProxyConsumer, &ViewInfo->DynamicPrimitiveCollector);
2931     Вызывает ViewInfo->Drawer->Draw(ViewInfo, &ViewElementPDI)
2934   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2935     Если (CVarTestCameraCut.GetValueOnGameThread())
2937       Записывает в ViewInfo->bCameraCut значение true
2941   Ветка препроцессора — #if WITH_DUMPGPU
2942     Если (UE::RenderCore::DumpGPU::ShouldCameraCut())
2944       Записывает в ViewInfo->bCameraCut значение true
2948   Объявляет — const bool LoadVector2BlueNoiseTexture = ShouldRenderLumenDiffuseGI(Scene, *ViewInfo) || ShouldRenderLumenReflections(*ViewInfo) || ShouldRenderVolumetricCloudWithBlueNoise_GameThread(Scene, *ViewInfo) || UseVirtualShadowMaps(Scene->GetShaderPlatform(), Scene->GetFeatureLevel()) || Substrate::IsGlintEnabled(ViewInfo->GetShaderPlatform()) || IsHairStrandsSupported(EHairStrandsShaderType::Strands, ViewInfo->GetShaderPlatform()) || IsTranslucencyLightingVolumeUsingBlueNoise() || GetSubstrateEnabledUseRoughRefraction();
2957   Вызывает GEngine->LoadBlueNoiseTexture(LoadVector2BlueNoiseTexture)
2958   Вызывает GEngine->LoadHairLUTTextures()
2960   Если (Substrate::IsGlintEnabled(ViewInfo->GetShaderPlatform()))
2962     Вызывает GEngine->LoadGlintTextures()
2965   Если (Substrate::IsSubstrateEnabled())
2967     Вызывает GEngine->LoadSimpleVolumeTextures()
2970   Если (InViewFamily->Views[ViewIndex]->AntiAliasingMethod == AAM_SMAA)
2972     Вызывает GEngine->LoadSMAATextures()
2976   Если (ViewInfo->FinalPostProcessSettings.BloomMethod == EBloomMethod::BM_FFT && ViewInfo->ViewState != nullptr)
2978     Объявляет — UTexture2D* BloomConvolutionTexture = ViewInfo->FinalPostProcessSettings.BloomConvolutionTexture;
2979     Если (BloomConvolutionTexture == nullptr)
2981       Вызывает GEngine->LoadDefaultBloomTexture()
2983       Записывает в BloomConvolutionTexture значение GEngine->DefaultBloomKernelTexture
2986     Объявляет — bool bIsValid = PreparePostProcessSettingTextureForRenderer(*ViewInfo, BloomConvolutionTexture, TEXT("convolution bloom"));
2988     Если (bIsValid)
2990       Объявляет — const FTextureResource* TextureResource = BloomConvolutionTexture->GetResource();
2991       Если (TextureResource)
2993         Записывает в ViewInfo->FFTBloomKernelTexture значение TextureResource->GetTexture2DResource()
2994         Записывает в ViewInfo->FinalPostProcessSettings.BloomConvolutionTexture значение BloomConvolutionTexture
2996       Иначе
2998         Записывает в ViewInfo->FinalPostProcessSettings.BloomConvolutionTexture значение nullptr
3004   Если (ViewInfo->FinalPostProcessSettings.FilmGrainIntensity > 0.0f && ViewFamily.EngineShowFlags.Grain && CVarFilmGrain.GetValueOnGameThread() != 0 && SupportsFilmGrain(ViewFamily.GetShaderPlatform()))
3009     Объявляет — UTexture2D* FilmGrainTexture = ViewInfo->FinalPostProcessSettings.FilmGrainTexture;
3010     Если (FilmGrainTexture == nullptr)
3012       Вызывает GEngine->LoadDefaultFilmGrainTexture()
3013       Записывает в FilmGrainTexture значение GEngine->DefaultFilmGrainTexture
3016     Объявляет — bool bIsValid = PreparePostProcessSettingTextureForRenderer(*ViewInfo, FilmGrainTexture, TEXT("film grain"));
3018     Если (bIsValid)
3020       Объявляет — const FTextureResource* TextureResource = FilmGrainTexture->GetResource();
3021       Если (TextureResource)
3023         Записывает в ViewInfo->FilmGrainTexture значение TextureResource->GetTexture2DResource()
3028   Если (CVarTranslucencyAutoBeforeDOF.GetValueOnGameThread() >= 0.0f && DiaphragmDOF::IsEnabled(*ViewInfo))
3030     Записывает в ViewInfo->AutoBeforeDOFTranslucencyBoundary значение ViewInfo->FinalPostProcessSettings.DepthOfFieldFocalDistance / FMath::Clamp(1.0f - CVarTranslucencyAutoBeforeDOF.GetValueOnGameThread(), 0.01f, 1.0f)
3035 Вызывает checkf(!(ViewFamily.EngineShowFlags.ScreenPercentage && !ViewFamily.SupportsScreenPercentage()), TEXT("Screen percentage is not supported, but show flag was incorectly set to true."))
3038 Если (GetRendererOutput() == ERendererOutput::DepthPrepassOnly)
3040   Вызывает ViewFamily.EngineShowFlags.SetDisableOcclusionQueries(true)
3046 Вызывает check(InViewFamily->ScreenPercentageInterface)
3047 Записывает в ViewFamily.ScreenPercentageInterface значение nullptr
3048 Вызывает ViewFamily.SetScreenPercentageInterface(InViewFamily->ScreenPercentageInterface->Fork_GameThread(ViewFamily))
3051 Если (ViewFamily.TemporalUpscalerInterface)
3053   Записывает в ViewFamily.TemporalUpscalerInterface значение nullptr
3054   Вызывает ViewFamily.SetTemporalUpscalerInterface(InViewFamily->TemporalUpscalerInterface->Fork_GameThread(ViewFamily))
3056   Если (ViewFamily.EngineShowFlags.TemporalAA)
3058     Перебор — for (FViewInfo& View : Views)
3060       Записывает в View.AntiAliasingMethod значение AAM_TemporalAA
3061       Записывает в View.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::TemporalUpscale
3062       Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
3063         Вызывает check(View.VerifyMembersChecks())
3069 Если (ViewFamily.MegaFiltersInterface)
3071   Записывает в ViewFamily.MegaFiltersInterface значение nullptr
3072   Вызывает ViewFamily.SetMegaFiltersInterface(InViewFamily->MegaFiltersInterface->Fork_GameThread(ViewFamily))
3075 Если (ViewFamily.PrimarySpatialUpscalerInterface)
3077   Записывает в ViewFamily.PrimarySpatialUpscalerInterface значение nullptr
3078   Вызывает ViewFamily.SetPrimarySpatialUpscalerInterface(InViewFamily->PrimarySpatialUpscalerInterface->Fork_GameThread(ViewFamily))
3081 Если (ViewFamily.SecondarySpatialUpscalerInterface)
3083   Записывает в ViewFamily.SecondarySpatialUpscalerInterface значение nullptr
3084   Вызывает ViewFamily.SetSecondarySpatialUpscalerInterface(InViewFamily->SecondarySpatialUpscalerInterface->Fork_GameThread(ViewFamily))
3088 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3090   Если (int32 OverrideId = CVarTestScreenPercentageInterface.GetValueOnGameThread())
3092     Вызывает check(ViewFamily.ScreenPercentageInterface)
3095     Если (OverrideId == 1 && ViewFamily.Views[0]->State)
3097       Операция — delete ViewFamily.ScreenPercentageInterface
3098       Записывает в ViewFamily.ScreenPercentageInterface значение nullptr
3099       Записывает в ViewFamily.EngineShowFlags.ScreenPercentage значение true
3100       Вызывает ViewFamily.SetScreenPercentageInterface(new FScreenPercentageHellDriver(ViewFamily))
3105   Если (CVarTestSecondaryUpscaleOverride.GetValueOnGameThread() > 0 && !ViewFamily.Views[0]->bIsReflectionCapture)
3107     Записывает в ViewFamily.SecondaryViewFraction значение 1.0 / float(CVarTestSecondaryUpscaleOverride.GetValueOnGameThread())
3108     Записывает в ViewFamily.SecondaryScreenPercentageMethod значение ESecondaryScreenPercentageMethod::NearestSpatialUpscale
3114 Если (bAnyViewIsLocked)
3116   Записывает в ViewFamily.Time значение FGameTime::CreateDilated(0.0, ViewFamily.Time.GetDeltaRealTimeSeconds(), 0.0, ViewFamily.Time.GetDeltaWorldTimeSeconds())
3120 Если (ensure(InViewFamily->RenderTarget))
3123   Если (const_cast<FRenderTarget*>(InViewFamily->RenderTarget)->HasToggleFreezeCommand())
3125     Записывает в bHasRequestedToggleFreeze значение true
3130 Если (GCustomCullingImpl)
3132   Цикл — for(int32 ViewIndex = 0;ViewIndex < Views.Num();ViewIndex++)
3134     Объявляет — FViewInfo& ViewInfo = Views[ViewIndex];
3135     Записывает в ViewInfo.CustomVisibilityQuery значение GCustomCullingImpl->CreateQuery(ViewInfo)
3140 Вызывает CustomRenderPassInfos.Empty(Scene->CustomRenderPassRendererInputs.Num())
3143 Объявляет — FCustomRenderPassInfo* CustomRenderPassInfoNoMSAA = nullptr;
3145 Объявляет — int32 NumAdditionalViews = 0;
3146 Объявляет — int32 IncrementIfNotRemoved = 1;
3147 Цикл — for (int32 i = 0; i < Scene->CustomRenderPassRendererInputs.Num(); i+=IncrementIfNotRemoved)
3149   Объявляет — const FScene::FCustomRenderPassRendererInput& PassInput = Scene->CustomRenderPassRendererInputs[i];
3150   Объявляет — FCustomRenderPassBase* CustomRenderPass = PassInput.CustomRenderPass;
3151   Вызывает check(CustomRenderPass)
3153   Объявляет — const FSceneCaptureCustomRenderPassUserData& SceneCaptureUserData = FSceneCaptureCustomRenderPassUserData::Get(CustomRenderPass);
3155   Если (SceneCaptureUserData.bMainViewFamily && !ViewFamily.bIsMainViewFamily)
3158     Записывает в IncrementIfNotRemoved значение 1
3159     Переходит к следующей итерации — continue;
3161   Иначе
3163     Записывает в IncrementIfNotRemoved значение 0
3169   Объявляет — FSceneViewFamily::ConstructionValues FamilyCVS(ViewFamily.RenderTarget, Scene, PassInput.bUseMainViewFamilyShowFlags ? ViewFamily.EngineShowFlags : PassInput.EngineShowFlags);
3171   Если (PassInput.bUseMainViewFamilyShowFlags)
3174     Вызывает FamilyCVS.EngineShowFlags.DisableFeaturesForUnlit()
3180   Вызывает FamilyCVS.EngineShowFlags.SetTranslucency(CustomRenderPass->IsTranslucentIncluded())
3184   Объявляет — FCustomRenderPassInfo* CustomRenderPassInfo;
3185   Если (SceneCaptureUserData.bExcludeFromSceneTextureExtents)
3188     Записывает в CustomRenderPassInfo значение &CustomRenderPassInfos.Emplace_GetRef(FamilyCVS)
3190   Иначе
3190     Если (GetDefaultMSAACount(Scene->GetFeatureLevel(), GDynamicRHI->RHIGetPlatformTextureMaxSampleCount()) > 1)
3196       Если (!CustomRenderPassInfoNoMSAA)
3198         Записывает в CustomRenderPassInfo значение &CustomRenderPassInfos.Emplace_GetRef(FamilyCVS)
3199         Записывает в CustomRenderPassInfoNoMSAA значение CustomRenderPassInfo
3201       Иначе
3203         Записывает в CustomRenderPassInfo значение &CustomRenderPassInfos.Emplace_GetRef(FamilyCVS, CustomRenderPassInfoNoMSAA->ViewFamily)
3206     Иначе
3209       Записывает в CustomRenderPassInfo значение &CustomRenderPassInfos.Emplace_GetRef(FamilyCVS, ViewFamily)
3212   Записывает в CustomRenderPassInfo->CustomRenderPass значение CustomRenderPass
3213   Записывает в CustomRenderPassInfo->ViewFamily.Time значение ViewFamily.Time
3214   Записывает в CustomRenderPassInfo->ViewFamily.FrameNumber значение ViewFamily.FrameNumber
3215   Записывает в CustomRenderPassInfo->ViewFamily.FrameCounter значение ViewFamily.FrameCounter
3216   Вызывает CustomRenderPassInfo->ViewFamily.SetSceneRenderer(this)
3217   Записывает в CustomRenderPassInfo->ViewFamily.bIsSceneTextureSizedCapture значение SceneCaptureUserData.bMainViewResolution
3219   Объявляет — FSceneViewInitOptions ViewInitOptions;
3220   Записывает в ViewInitOptions.SceneViewStateInterface значение PassInput.ViewStateInterface
3221   Вызывает ViewInitOptions.SetViewRectangle(FIntRect(0, 0, CustomRenderPass->GetRenderTargetSize().X, CustomRenderPass->GetRenderTargetSize().Y))
3222   Записывает в ViewInitOptions.ViewOrigin значение PassInput.ViewLocation
3223   Записывает в ViewInitOptions.ViewRotationMatrix значение PassInput.ViewRotationMatrix
3224   Записывает в ViewInitOptions.ProjectionMatrix значение PassInput.ProjectionMatrix
3225   Записывает в ViewInitOptions.bIsSceneCapture значение PassInput.bIsSceneCapture
3226   Записывает в ViewInitOptions.ViewFamily значение &CustomRenderPassInfo->ViewFamily
3227   Записывает в ViewInitOptions.ViewActor значение PassInput.ViewActor
3228   Записывает в ViewInitOptions.ShowOnlyPrimitives значение PassInput.ShowOnlyPrimitives
3229   Записывает в ViewInitOptions.HiddenPrimitives значение PassInput.HiddenPrimitives
3230   Записывает в ViewInitOptions.bExcludeFromSceneTextureExtents значение SceneCaptureUserData.bExcludeFromSceneTextureExtents
3232   Объявляет — FSceneView NewView(ViewInitOptions);
3233   Объявляет — FViewInfo* ViewInfo = &CustomRenderPassInfo->Views.Emplace_GetRef(&NewView);
3234   Вызывает CustomRenderPassInfo->ViewFamily.Views.Add(ViewInfo)
3236   Если (PassInput.bOverridesPostVolumeUserFlags)
3238     Записывает в ViewInfo->FinalPostProcessSettings.UserFlags значение PassInput.PostVolumeUserFlags
3240   Иначе
3243     Записывает в ViewInfo->FinalPostProcessSettings.UserFlags значение Views[0].FinalPostProcessSettings.UserFlags
3247   Записывает в ViewInfo->DynamicPrimitiveCollector значение FGPUScenePrimitiveCollector(&GPUSceneDynamicContext)
3248   Записывает в ViewInfo->bDisableQuerySubmissions значение true
3249   Записывает в ViewInfo->bIgnoreExistingQueries значение true
3250   Записывает в ViewInfo->CustomRenderPass значение CustomRenderPass
3251   Записывает в ViewInfo->ViewRect значение ViewInfo->UnscaledViewRect
3252   Записывает в ViewInfo->ViewRectWithSecondaryViews значение ViewInfo->UnscaledViewRect
3253   Вызывает CustomRenderPass->Views.Add(ViewInfo)
3255   Операция — NumAdditionalViews++
3257   Вызывает Scene->CustomRenderPassRendererInputs.RemoveAt(i, EAllowShrinking::No)
3260 Вызывает AllViews.Empty(Views.Num() + NumAdditionalViews)
3261 Цикл — for (int32 i = 0; i < Views.Num(); ++i)
3263   Вызывает AllViews.Add(&Views[i])
3265 Перебор — for (FCustomRenderPassInfo& PassInfo : CustomRenderPassInfos)
3267   Перебор — for (FViewInfo& View : PassInfo.Views)
3269     Вызывает AllViews.Add(&View)
3274 Цикл — for (int32 i = 0; i < AllViews.Num(); ++i)
3276   Записывает в AllViews[i]->SceneRendererPrimaryViewId значение i
3279 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3281   Объявляет — TSet<FSceneViewStateInterface*> UniqueViewStates;
3282   Перебор — for (FViewInfo* View : AllViews)
3284     Если (View->State != nullptr)
3286       Вызывает checkf(!UniqueViewStates.Contains(View->State), TEXT("2 views sharing a view state is currently forbidden, please make sure each FViewInfo is using a separate FSceneViewStateInterface or none at all"))
3287       Вызывает UniqueViewStates.Add(View->State)
3295 Объявляет — bool SeparateTranslucencyEnabled = ViewFamily.EngineShowFlags.PostProcessing // Used for reflection captures. && !ViewFamily.UseDebugViewPS() && ViewFamily.EngineShowFlags.SeparateTranslucency;
3299 Объявляет — const bool bIsMobile = ViewFamily.GetFeatureLevel() == ERHIFeatureLevel::ES3_1;
3300 Если (bIsMobile)
3302   Объявляет — const bool bMobileMSAA = GetDefaultMSAACount(ERHIFeatureLevel::ES3_1) > 1;
3303   Обновляет SeparateTranslucencyEnabled операцией &= с (IsMobileHDR() && !bMobileMSAA)
3306 Записывает в ViewFamily.bAllowTranslucencyAfterDOF значение SeparateTranslucencyEnabled && CVarAllowTranslucencyAfterDOF.GetValueOnAnyThread() != 0
3308 Если (!ViewFamily.bAllowTranslucencyAfterDOF && !bIsMobile && CVarTSRForceSeparateTranslucency.GetValueOnAnyThread() != 0)
3310   Перебор — for (FViewInfo* View : AllViews)
3314     Если (View->AntiAliasingMethod == AAM_TSR && View->Family->EngineShowFlags.PostProcessing)
3316       Записывает в ViewFamily.bAllowTranslucencyAfterDOF значение true
3317       Выходит из ближайшего цикла или switch — break;
3324 Объявляет — uint32 MSAASampleCount = GetDefaultMSAACount(ViewFamily.GetFeatureLevel());
3325 Записывает в ViewFamily.bAllowStandardTranslucencySeparated значение SeparateTranslucencyEnabled && MSAASampleCount == 1 && !bIsMobile && CVarTranslucencyStandardSeparated.GetValueOnAnyThread() != 0
3328 Вызывает check(!ViewFamily.AllViews.Num())
3329 Вызывает ViewFamily.AllViews.Append(AllViews)
3332 Перебор — for (FCustomRenderPassInfo& PassInfo : CustomRenderPassInfos)
3334   Записывает в PassInfo.ViewFamily.AllViews значение ViewFamily.AllViews
3337 Записывает в FeatureLevel значение Scene->GetFeatureLevel()
3338 Записывает в ShaderPlatform значение Scene->GetShaderPlatform()
3340 Записывает в bDumpMeshDrawCommandInstancingStats значение !!GDumpInstancingStats
3341 Записывает в GDumpInstancingStats значение 0
```

<a id="sym-1542109"></a>

## FSceneRenderer::ApplyResolutionFraction

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3345 · function

```
FIntPoint FSceneRenderer::ApplyResolutionFraction(const FIntPoint & UnscaledViewSize,float ResolutionFraction)
```

AST · строки 3345–3356

```
3347 Объявляет — FIntPoint ViewSize;
3350 Записывает в ViewSize.X значение FMath::CeilToInt(UnscaledViewSize.X * ResolutionFraction)
3351 Записывает в ViewSize.Y значение FMath::CeilToInt(UnscaledViewSize.Y * ResolutionFraction)
3353 Вызывает check(ViewSize.GetMin() > 0)
3355 Возвращает ViewSize
```

<a id="sym-1542110"></a>

## FSceneRenderer::QuantizeViewRectMin

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3359 · function

```
FIntPoint FSceneRenderer::QuantizeViewRectMin(const FIntPoint & ViewRectMin)
```

AST · строки 3359–3365

```
3361 Объявляет — FIntPoint Out;
3363 Вызывает QuantizeSceneBufferSize(ViewRectMin, Out, 8)
3364 Возвращает Out
```

<a id="sym-1542111"></a>

## FSceneRenderer::GetDesiredInternalBufferSize

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3368 · function

```
FIntPoint FSceneRenderer::GetDesiredInternalBufferSize(const FSceneViewFamily & ViewFamily)
```

AST · строки 3368–3485

```
3372 Если (ViewFamily.Views[0]->CustomRenderPass)
3374   Объявляет — FIntPoint FamilySizeUpperBound(0, 0);
3375   Перебор — for (const FSceneView* View : ViewFamily.Views)
3377     Записывает в FamilySizeUpperBound.X значение FMath::Max(FamilySizeUpperBound.X, View->UnscaledViewRect.Max.X)
3378     Записывает в FamilySizeUpperBound.Y значение FMath::Max(FamilySizeUpperBound.Y, View->UnscaledViewRect.Max.Y)
3381   Объявляет — FIntPoint DesiredBufferSize;
3382   Вызывает QuantizeSceneBufferSize(FamilySizeUpperBound, DesiredBufferSize)
3383   Возвращает DesiredBufferSize
3390 Если (!ViewFamily.SupportsScreenPercentage())
3392   Объявляет — FIntPoint FamilySizeUpperBound(0, 0);
3394   Перебор — for (const FSceneView* View : ViewFamily.AllViews)
3397     Если (View->CustomRenderPass && View->bExcludeFromSceneTextureExtents)
3399       Переходит к следующей итерации — continue;
3402     Записывает в FamilySizeUpperBound.X значение FMath::Max(FamilySizeUpperBound.X, View->UnscaledViewRect.Max.X)
3403     Записывает в FamilySizeUpperBound.Y значение FMath::Max(FamilySizeUpperBound.Y, View->UnscaledViewRect.Max.Y)
3406   Объявляет — FIntPoint DesiredBufferSize;
3407   Вызывает QuantizeSceneBufferSize(FamilySizeUpperBound, DesiredBufferSize)
3408   Возвращает DesiredBufferSize
3412 Объявляет — float ResolutionFractionUpperBound = 1.f;
3413 Если (ISceneViewFamilyScreenPercentage const* ScreenPercentageInterface = ViewFamily.GetScreenPercentageInterface())
3415   Объявляет — DynamicRenderScaling::TMap<float> DynamicResolutionUpperBounds = ScreenPercentageInterface->GetResolutionFractionsUpperBound();
3416   Объявляет — const float PrimaryResolutionFractionUpperBound = DynamicResolutionUpperBounds[GDynamicPrimaryResolutionFraction];
3417   Записывает в ResolutionFractionUpperBound значение PrimaryResolutionFractionUpperBound * ViewFamily.SecondaryViewFraction
3420 Если (ViewFamily.Views[0]->bIsViewInfo)
3422   Объявляет — const FViewInfo& View = static_cast<const FViewInfo&>(*ViewFamily.Views[0]);
3423   Если (View.LensDistortionLUT.IsEnabled())
3425     Объявляет — float AffectScreenPercentage = CVarLensDistortionAffectScreenPercentage.GetValueOnRenderThread();
3426     Обновляет ResolutionFractionUpperBound операцией *= с FMath::Lerp(1.0, View.LensDistortionLUT.ResolutionFraction, AffectScreenPercentage)
3430 Объявляет — FIntPoint FamilySizeUpperBound(0, 0);
3434 Объявляет — float MaxOverscanResolutionFraction = 1.0f;
3435 Перебор — for (const FSceneView* View : ViewFamily.AllViews)
3438   Если (View->CustomRenderPass && View->bExcludeFromSceneTextureExtents)
3440     Переходит к следующей итерации — continue;
3443   Записывает в MaxOverscanResolutionFraction значение FMath::Max(MaxOverscanResolutionFraction, View->SceneViewInitOptions.OverscanResolutionFraction)
3446 Обновляет ResolutionFractionUpperBound операцией *= с MaxOverscanResolutionFraction
3448 Перебор — for (const FSceneView* View : ViewFamily.AllViews)
3451   Если (View->CustomRenderPass && View->bExcludeFromSceneTextureExtents)
3453     Переходит к следующей итерации — continue;
3457   Объявляет — const float AdjustedResolutionFractionUpperBounds = View->CustomRenderPass ? 1.0f : (View->SceneViewInitOptions.OverridePrimaryResolutionFraction > 0.0 ? (View->SceneViewInitOptions.OverridePrimaryResolutionFraction * ViewFamily.SecondaryViewFraction) : ResolutionFractionUpperBound);
3459   Объявляет — FIntPoint ViewSize = ApplyResolutionFraction(View->UnconstrainedViewRect.Size(), AdjustedResolutionFractionUpperBounds);
3460   Объявляет — FIntPoint ViewRectMin = QuantizeViewRectMin(FIntPoint( FMath::CeilToInt(View->UnconstrainedViewRect.Min.X * AdjustedResolutionFractionUpperBounds), FMath::CeilToInt(View->UnconstrainedViewRect.Min.Y * AdjustedResolutionFractionUpperBounds)));
3464   Записывает в FamilySizeUpperBound.X значение FMath::Max(FamilySizeUpperBound.X, ViewRectMin.X + ViewSize.X)
3465   Записывает в FamilySizeUpperBound.Y значение FMath::Max(FamilySizeUpperBound.Y, ViewRectMin.Y + ViewSize.Y)
3468 Вызывает check(FamilySizeUpperBound.GetMin() > 0)
3470 Объявляет — FIntPoint DesiredBufferSize;
3471 Вызывает QuantizeSceneBufferSize(FamilySizeUpperBound, DesiredBufferSize)
3473 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3476   Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Test.ViewRectOffset"));
3477   Если (CVar->GetValueOnAnyThread() > 0)
3479     Обновляет DesiredBufferSize операцией *= с 2
3484 Возвращает DesiredBufferSize
```

<a id="sym-1542112"></a>

## FSceneRenderer::GetRendererOutput

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3487 · function

```
FSceneRenderer::ERendererOutput FSceneRenderer::GetRendererOutput() const
```

AST · строки 3487–3501

```
3489 Если (!Views[0].bIsSceneCapture)
3491   Возвращает ERendererOutput::FinalSceneColor
3493 Если (ViewFamily.SceneCaptureSource == ESceneCaptureSource::SCS_SceneDepth || ViewFamily.SceneCaptureSource == ESceneCaptureSource::SCS_DeviceDepth)
3495   Если (GSceneCaptureDepthPrepassOptimization)
3497     Возвращает ERendererOutput::DepthPrepassOnly
3500 Возвращает ERendererOutput::FinalSceneColor
```

<a id="sym-1542113"></a>

## FSceneRenderer::PrepareViewRectsForRendering

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3503 · function

```
void FSceneRenderer::PrepareViewRectsForRendering()
```

AST с фрагментами · строки 3503–3780

```
3505 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrepareViewRectsForRendering)
3508 Если (ViewFamily.SupportsScreenPercentage())
3510   Объявляет — IDynamicResolutionState* DynamicResolutionState = GEngine->GetDynamicResolutionState();
3511   Если (DynamicResolutionState)
3513     Вызывает DynamicResolutionState->SetTemporalUpscaler(ViewFamily.GetTemporalUpscalerInterface())
3519 Вызывает check(ViewFamily.ScreenPercentageInterface)
3520 Записывает в DynamicResolutionUpperBounds значение ViewFamily.ScreenPercentageInterface->GetResolutionFractionsUpperBound()
3521 Записывает в DynamicResolutionFractions значение ViewFamily.ScreenPercentageInterface->GetResolutionFractions_RenderThread()
3525 Перебор — for (FViewInfo& View : Views)
3528   Вызывает check(View.ViewRect.Area() == 0)
3532   Объявляет — const bool bWillApplyTemporalAA = (IsPostProcessingEnabled(View) || View.bIsPlanarReflection || View.bSceneCaptureMainViewJitter)
3533   Ветка препроцессора — #if RHI_RAYTRACING
3535     Фрагмент с неоднозначным синтаксисом — && (!ViewFamily.EngineShowFlags.PathTracing || PathTracing::NeedsAntiAliasing(View))
3537   Операция — ;
3539   Если (!bWillApplyTemporalAA && !(View.PrimaryScreenPercentageMethod == EPrimaryScreenPercentageMethod::RawOutput))
3542     Записывает в View.AntiAliasingMethod значение AAM_None
3543     Записывает в View.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::SpatialUpscale
3552 Если (!ViewFamily.SupportsScreenPercentage())
3554   Записывает в DynamicResolutionFractions[GDynamicPrimaryResolutionFraction] значение 1.0f
3557   Перебор — for (FViewInfo& View : Views)
3559     Записывает в View.ViewRect значение View.UpperBoundViewRect = View.UnscaledViewRect
3562   Вызывает ComputeFamilySize()
3564   Завершает вызов без значения
3567 Объявляет — const float PrimaryResolutionFraction = DynamicResolutionFractions[GDynamicPrimaryResolutionFraction];
3568 Объявляет — const float PrimaryMaxResolutionFraction = DynamicResolutionUpperBounds[GDynamicPrimaryResolutionFraction];
3572 Если (!ViewFamily.EngineShowFlags.ScreenPercentage)
3574   Вызывает checkf(PrimaryResolutionFraction == 1.0f, TEXT("It is illegal to set ResolutionFraction != 1 if screen percentage show flag is disabled."))
3578 Вызывает checkf(PrimaryResolutionFraction <= DynamicResolutionUpperBounds[GDynamicPrimaryResolutionFraction], TEXT("ISceneViewFamilyScreenPercentage::GetPrimaryResolutionFractionUpperBound() should not lie to the renderer."))
3581 Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
3582   Вызывает check(ISceneViewFamilyScreenPercentage::IsValidResolutionFraction(PrimaryResolutionFraction))
3586 Объявляет — float LensDistortionResolutionFraction = 1.0f;
3587 Если (Views[0].LensDistortionLUT.IsEnabled())
3589   Объявляет — float AffectScreenPercentage = CVarLensDistortionAffectScreenPercentage.GetValueOnRenderThread();
3590   Записывает в LensDistortionResolutionFraction значение FMath::Lerp(1.0, Views[0].LensDistortionLUT.ResolutionFraction, AffectScreenPercentage)
3595 Объявляет — float MaxOverscanResolutionFraction = 1.0f;
3596 Перебор — for (const FSceneView* View : ViewFamily.AllViews)
3598   Записывает в MaxOverscanResolutionFraction значение FMath::Max(MaxOverscanResolutionFraction, View->SceneViewInitOptions.OverscanResolutionFraction)
3602 Объявляет — const float ResolutionFraction = PrimaryResolutionFraction * ViewFamily.SecondaryViewFraction * LensDistortionResolutionFraction;
3603 Объявляет — const float ResolutionMaxFraction = PrimaryMaxResolutionFraction * ViewFamily.SecondaryViewFraction * LensDistortionResolutionFraction;
3606 Цикл — for (int32 i = 0; i < Views.Num(); i++)
3608   Объявляет — FViewInfo& View = Views[i];
3610   Объявляет — auto InitViewRect = [&View, &MaxOverscanResolutionFraction, ViewFamilySecondaryViewFraction = ViewFamily.SecondaryViewFraction](float PositionResFraction, float SizeResFraction) { auto GetViewResFraction = [&](float Fraction) { return View.SceneViewInitOptions.OverridePrimaryResolutionFraction > 0.0 ? (View.SceneViewInitOptions.OverridePrimaryResolutionFraction * ViewFamilySecondaryViewFraction) : Fraction; }; const float ViewPositionFraction = GetViewResFraction(PositionResFraction); const float ViewSizeFraction = GetViewResFraction(SizeResFraction); FIntPoint ViewSize = ApplyResolutionFraction(View.UnscaledViewRect.Size(), ViewSizeFraction * View.SceneViewInitOptions.OverscanResolutionFraction); FIntPoint ViewRectMin = QuantizeViewRectMin(FIntPoint( FMath::CeilToInt(View.UnscaledViewRect.Min.X * ViewPositionFraction * MaxOverscanResolutionFraction), FMath::CeilToInt(View.UnscaledViewRect.Min.Y * ViewPositionFraction * MaxOverscanResolutionFraction))); // Use the bottom-left view rect if requested, instead of top-left if (CVarViewRectUseScreenBottom.GetValueOnRenderThread()) { ViewRectMin.Y = FMath::CeilToInt(View.UnscaledViewRect.Max.Y * ViewFamilySecondaryViewFraction) - ViewSize.Y; } return FIntRect(ViewRectMin, ViewRectMin + ViewSize); };
3634   Если (Views.Num() > 1)
3637     Записывает в View.ViewRect значение InitViewRect(ResolutionMaxFraction, ResolutionFraction)
3638     Записывает в View.UpperBoundViewRect значение InitViewRect(ResolutionMaxFraction, ResolutionMaxFraction)
3640   Иначе
3642     Записывает в View.ViewRect значение InitViewRect(ResolutionFraction, ResolutionFraction)
3643     Записывает в View.UpperBoundViewRect значение InitViewRect(ResolutionMaxFraction, ResolutionMaxFraction)
3646   Ветка препроцессора — #if !UE_BUILD_SHIPPING
3649     Выбор ветви — switch (CVarTestPrimaryScreenPercentageMethodOverride.GetValueOnRenderThread())
3651       Ветка 1
3651         Записывает в View.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::SpatialUpscale
3651         Выходит из ближайшего цикла или switch — break;
3652       Ветка 2
3652         Записывает в View.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::TemporalUpscale
3652         Выходит из ближайшего цикла или switch — break;
3653       Ветка 3
3653         Записывает в View.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::RawOutput
3653         Выходит из ближайшего цикла или switch — break;
3661   Если (View.PrimaryScreenPercentageMethod == EPrimaryScreenPercentageMethod::TemporalUpscale && (!IsTemporalAccumulationBasedMethod(View.AntiAliasingMethod) || ViewFamily.EngineShowFlags.VisualizeBuffer || ViewFamily.EngineShowFlags.VisualizeSSS))
3666     Записывает в View.PrimaryScreenPercentageMethod значение EPrimaryScreenPercentageMethod::SpatialUpscale
3670   Вызывает check(View.ViewRect.Area() != 0)
3671   Вызывает check(View.UpperBoundViewRect.Area() != 0)
3672   Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
3673     Вызывает check(View.VerifyMembersChecks())
3676   Если (!ViewFamily.EngineShowFlags.HitProxies)
3678     Объявляет — FIntPoint SecondaryViewRect = View.GetSecondaryViewRectSize();
3680     Объявляет — const float ViewResolutionFraction = View.SceneViewInitOptions.OverridePrimaryResolutionFraction > 0.0 ? (View.SceneViewInitOptions.OverridePrimaryResolutionFraction * ViewFamily.SecondaryViewFraction) : ResolutionFraction;
3681     Вызывает GPixelRenderCounters.AddViewStatistics(ViewResolutionFraction, View.ViewRect.Size(), SecondaryViewRect.X * SecondaryViewRect.Y)
3688 Объявляет — FIntPoint TopLeftShift = Views[0].ViewRect.Min;
3689 Цикл — for (int32 i = 1; i < Views.Num(); i++)
3691   Записывает в TopLeftShift.X значение FMath::Min(TopLeftShift.X, Views[i].ViewRect.Min.X)
3692   Записывает в TopLeftShift.Y значение FMath::Min(TopLeftShift.Y, Views[i].ViewRect.Min.Y)
3694 Цикл — for (int32 i = 0; i < Views.Num(); i++)
3696   Обновляет Views[i].ViewRect операцией -= с TopLeftShift
3697   Обновляет Views[i].UpperBoundViewRect операцией -= с TopLeftShift
3701 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3703   Объявляет — int32 ViewRectOffset = CVarTestInternalViewRectOffset.GetValueOnRenderThread();
3705   Если (Views.Num() == 1 && ViewRectOffset > 0)
3707     Объявляет — FViewInfo& View = Views[0];
3709     Если (!View.bIsSceneCapture && !View.bIsReflectionCapture)
3711       Объявляет — FIntPoint DesiredBufferSize = GetDesiredInternalBufferSize(ViewFamily);
3712       Объявляет — FIntPoint Offset = (DesiredBufferSize - View.ViewRect.Size()) / 2;
3713       Объявляет — FIntPoint NewViewRectMin(0, 0);
3715       Выбор ветви — switch (ViewRectOffset)
3718         Ветка 1
3718           Записывает в NewViewRectMin значение Offset
3718           Выходит из ближайшего цикла или switch — break;
3721         Ветка 2
3721           Выходит из ближайшего цикла или switch — break;
3724         Ветка 3
3724           Записывает в NewViewRectMin значение FIntPoint(2 * Offset.X, 0)
3724           Выходит из ближайшего цикла или switch — break;
3727         Ветка 4
3727           Записывает в NewViewRectMin значение FIntPoint(0, 2 * Offset.Y)
3727           Выходит из ближайшего цикла или switch — break;
3730         Ветка 5
3730           Записывает в NewViewRectMin значение FIntPoint(2 * Offset.X, 2 * Offset.Y)
3730           Выходит из ближайшего цикла или switch — break;
3733       Объявляет — const FIntPoint NewOffset = QuantizeViewRectMin(NewViewRectMin) - View.ViewRect.Min;
3735       Обновляет View.ViewRect операцией += с NewOffset
3736       Обновляет View.UpperBoundViewRect операцией += с NewOffset
3738       Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
3739         Вызывает check(View.VerifyMembersChecks())
3746 Вызывает ComputeFamilySize()
3748 Перебор — for (FCustomRenderPassInfo& PassInfo : CustomRenderPassInfos)
3750   Перебор — for (FViewInfo& View : PassInfo.Views)
3752     Объявляет — const FSceneCaptureCustomRenderPassUserData& SceneCaptureUserData = FSceneCaptureCustomRenderPassUserData::Get(PassInfo.CustomRenderPass);
3754     Если (SceneCaptureUserData.bMainViewResolution)
3756       Если (SceneCaptureUserData.bIgnoreScreenPercentage)
3758         Объявляет — const FIntRect SourceViewRect = FIntRect(FInt32Point::ZeroValue, Views[0].UnscaledViewRect.Size());
3760         Записывает в View.ViewRect значение GetDownscaledViewRect(SourceViewRect, Views[0].GetUnscaledFamilyViewRect().Size(), SceneCaptureUserData.SceneTextureDivisor)
3762       Иначе
3764         Записывает в View.ViewRect значение GetDownscaledViewRect(Views[0].ViewRect, Views[0].GetFamilyViewRect().Max, SceneCaptureUserData.SceneTextureDivisor)
3767         Если (SceneCaptureUserData.bMainViewCamera && SceneCaptureUserData.SceneTextureDivisor == FIntPoint(1,1))
3769           Записывает в View.TemporalSourceView значение &Views[0]
3772       Записывает в View.UpperBoundViewRect значение View.UnconstrainedViewRect = View.ViewRect
3774     Иначе
3776       Записывает в View.UpperBoundViewRect значение View.ViewRect = View.UnscaledViewRect
```

<a id="sym-1542114"></a>

## FSceneRenderer::PrepareViewRectsForRendering::__anon7f4b3a850302

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3611 · function

```
FSceneRenderer::PrepareViewRectsForRendering::__anon7f4b3a850302(float PositionResFraction, float SizeResFraction)
```

Лямбда AST · строки 3611–3632

```
3610 Захват лямбды — [&View, &MaxOverscanResolutionFraction, ViewFamilySecondaryViewFraction = ViewFamily.SecondaryViewFraction]
3612 Объявляет — auto GetViewResFraction = [&](float Fraction) { return View.SceneViewInitOptions.OverridePrimaryResolutionFraction > 0.0 ? (View.SceneViewInitOptions.OverridePrimaryResolutionFraction * ViewFamilySecondaryViewFraction) : Fraction; };
3617 Объявляет — const float ViewPositionFraction = GetViewResFraction(PositionResFraction);
3618 Объявляет — const float ViewSizeFraction = GetViewResFraction(SizeResFraction);
3620 Объявляет — FIntPoint ViewSize = ApplyResolutionFraction(View.UnscaledViewRect.Size(), ViewSizeFraction * View.SceneViewInitOptions.OverscanResolutionFraction);
3621 Объявляет — FIntPoint ViewRectMin = QuantizeViewRectMin(FIntPoint( FMath::CeilToInt(View.UnscaledViewRect.Min.X * ViewPositionFraction * MaxOverscanResolutionFraction), FMath::CeilToInt(View.UnscaledViewRect.Min.Y * ViewPositionFraction * MaxOverscanResolutionFraction)));
3626 Если (CVarViewRectUseScreenBottom.GetValueOnRenderThread())
3628   Записывает в ViewRectMin.Y значение FMath::CeilToInt(View.UnscaledViewRect.Max.Y * ViewFamilySecondaryViewFraction) - ViewSize.Y
3631 Возвращает FIntRect(ViewRectMin, ViewRectMin + ViewSize)
```

<a id="sym-1542115"></a>

## FSceneRenderer::PrepareViewRectsForRendering::__anon7f4b3a850302::__anon7f4b3a850402

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3613 · function

```
FSceneRenderer::PrepareViewRectsForRendering::__anon7f4b3a850302::__anon7f4b3a850402(float Fraction)
```

Лямбда AST · строки 3613–3615

```
3612 Захват лямбды — [&]
3614 Возвращает View.SceneViewInitOptions.OverridePrimaryResolutionFraction > 0.0 ? (View.SceneViewInitOptions.OverridePrimaryResolutionFraction * ViewFamilySecondaryViewFraction) : Fraction
```

<a id="sym-1542116"></a>

## FSceneRenderer::ComputeGPUMasks

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3783 · function

```
void FSceneRenderer::ComputeGPUMasks(FRHICommandListImmediate * RHICmdList)
```

AST · строки 3783–3858

```
3785 Если (bGPUMasksComputed)
3787   Завершает вызов без значения
3790 Записывает в RenderTargetGPUMask значение FRHIGPUMask::GPU0()
3797 Если ((GNumExplicitGPUsForRendering > 1) && ViewFamily.RenderTarget && Views[0].bIsSceneCapture)
3799   Вызывает check(RHICmdList)
3800   Записывает в RenderTargetGPUMask значение ViewFamily.RenderTarget->GetGPUMask(*RHICmdList)
3805 Если (GNumExplicitGPUsForRendering > 1 && CVarEnableMultiGPUForkAndJoin.GetValueOnAnyThread() != 0)
3810   Объявляет — FRHIGPUMask::FIterator GPUIterator(RenderTargetGPUMask);
3811   Перебор — for (FViewInfo& ViewInfo : Views)
3814     Если (ViewInfo.ShouldRenderView())
3817       Если (ViewInfo.bIsReflectionCapture)
3819         Записывает в ViewInfo.GPUMask значение FRHIGPUMask::All()
3821       Иначе
3823         Если (!ViewInfo.bOverrideGPUMask)
3825           Записывает в ViewInfo.GPUMask значение FRHIGPUMask::FromIndex(*GPUIterator)
3828         Обновляет ViewFamily.bMultiGPUForkAndJoin операцией |= с (ViewInfo.GPUMask != RenderTargetGPUMask)
3831         Операция — ++GPUIterator
3832         Если (!GPUIterator)
3834           Записывает в GPUIterator значение FRHIGPUMask::FIterator(RenderTargetGPUMask)
3840 Иначе
3842   Перебор — for (FViewInfo& ViewInfo : Views)
3844     Если (ViewInfo.ShouldRenderView())
3846       Записывает в ViewInfo.GPUMask значение RenderTargetGPUMask
3851 Записывает в AllViewsGPUMask значение Views[0].GPUMask
3852 Цикл — for (int32 ViewIndex = 1; ViewIndex < Views.Num(); ++ViewIndex)
3854   Обновляет AllViewsGPUMask операцией |= с Views[ViewIndex].GPUMask
3857 Записывает в bGPUMasksComputed значение true
```

<a id="sym-1542117"></a>

## FCrossGPUTransfer::FCrossGPUTransfer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3872 · function

```
FCrossGPUTransfer::FCrossGPUTransfer(const FIntRect & InTransferRect,uint32 InSrcGPUIndex,uint32 InDestGPUIndex)
```

AST · строки 3872–3876

```
3873 Инициализирует — : TransferRect(InTransferRect), SrcGPUIndex(InSrcGPUIndex), DestGPUIndex(InDestGPUIndex), DelayedFence(nullptr)
3874 Пустое тело функции.
```

<a id="sym-1542118"></a>

## GetCrossGPUTransfers

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3891 · function

```
void GetCrossGPUTransfers(FSceneRenderer * SceneRenderer,TArray<FCrossGPUTransfer> & OutTransfers,TArrayView<FViewInfo> InViews,const FIntPoint RenderTargetSize,FRHIGPUMask RenderTargetGPUMask)
```

AST · строки 3891–3932

```
3893 Вызывает check(SceneRenderer->bGPUMasksComputed)
3895 Цикл — for (int32 ViewIndex = 0; ViewIndex < InViews.Num(); ++ViewIndex)
3897   Объявляет — const FViewInfo& ViewInfo = InViews[ViewIndex];
3898   Если (ViewInfo.bAllowCrossGPUTransfer && ViewInfo.GPUMask != RenderTargetGPUMask)
3901     Объявляет — const FIntRect TransferRect(ViewInfo.UnscaledViewRect.Min.ComponentMin(RenderTargetSize), ViewInfo.UnscaledViewRect.Max.ComponentMin(RenderTargetSize));
3902     Если (TransferRect.Width() > 0 && TransferRect.Height() > 0)
3904       Перебор — for (uint32 RenderTargetGPUIndex : RenderTargetGPUMask)
3906         Если (!ViewInfo.GPUMask.Contains(RenderTargetGPUIndex))
3908           Вызывает OutTransfers.Add(FCrossGPUTransfer(TransferRect, ViewInfo.GPUMask.GetFirstIndex(), RenderTargetGPUIndex))
3912           Вызывает SceneRenderer->EnumerateLinkedViewFamilies([&] (const FSceneViewFamily& ViewFamily) { if (&ViewFamily == &SceneRenderer->ViewFamily) { // Exit if we found the current view family return false; } else if (ViewFamily.RenderTarget == SceneRenderer->ViewFamily.RenderTarget) { // We found another view family writing to the same target, set the TransferRect OutTransfers.Last().TransferRect = ViewInfo.UnscaledViewRect; return false; } return true; })
```

<a id="sym-1542119"></a>

## GetCrossGPUTransfers::__anon7f4b3a850502

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3913 · function

```
GetCrossGPUTransfers::__anon7f4b3a850502(const FSceneViewFamily& ViewFamily)
```

Лямбда AST · строки 3913–3926

```
3912 Захват лямбды — [&]
3914 Если (&ViewFamily == &SceneRenderer->ViewFamily)
3917   Возвращает false
3919 Иначе
3919   Если (ViewFamily.RenderTarget == SceneRenderer->ViewFamily.RenderTarget)
3922     Записывает в OutTransfers.Last().TransferRect значение ViewInfo.UnscaledViewRect
3923     Возвращает false
3925 Возвращает true
```

<a id="sym-1542120"></a>

## FSceneRenderer::PreallocateCrossGPUFences

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3935 · function

```
void FSceneRenderer::PreallocateCrossGPUFences(TConstArrayView<FSceneRenderer * > SceneRenderers)
```

AST · строки 3935–3989

```
3937 Ветка препроцессора — #if WITH_MGPU
3938   Если (SceneRenderers.Num() > 1 && GNumExplicitGPUsForRendering > 1)
3940     Объявляет — int32 CrossGPUOption = CVarCrossGPUTransferOption.GetValueOnAnyThread();
3941     Если (CrossGPUOption == 1)
3944       Объявляет — TArray<FCrossGPUTransferFence*>& LastRendererFencesWait = SceneRenderers.Last()->CrossGPUTransferFencesWait;
3946       Вызывает check(LastRendererFencesWait.IsEmpty())
3949       Цикл — for (int32 RendererIndex = 0; RendererIndex < SceneRenderers.Num() - 1; RendererIndex++)
3951         Объявляет — FSceneRenderer* SceneRenderer = SceneRenderers[RendererIndex];
3953         Вызывает check(SceneRenderer->CrossGPUTransferFencesDefer.IsEmpty())
3955         Вызывает SceneRenderer->ComputeGPUMasks(nullptr)
3957         Если (SceneRenderer->ViewFamily.bMultiGPUForkAndJoin)
3960           Если (SceneRenderer->AllViewsGPUMask.HasSingleIndex())
3962             Объявляет — TArray<FCrossGPUTransfer> Transfers;
3963             Вызывает GetCrossGPUTransfers(SceneRenderer, Transfers, SceneRenderer->Views, SceneRenderer->ViewFamily.RenderTarget->GetSizeXY(), SceneRenderer->RenderTargetGPUMask)
3965             Вызывает SceneRenderer->CrossGPUTransferFencesDefer.SetNumUninitialized(Transfers.Num())
3967             Цикл — for (int32 TransferIndex = 0; TransferIndex < Transfers.Num(); TransferIndex++)
3969               Объявляет — FCrossGPUTransferFence* FenceData = RHICreateCrossGPUTransferFence();
3971               Записывает в SceneRenderer->CrossGPUTransferFencesDefer[TransferIndex] значение FenceData
3972               Вызывает LastRendererFencesWait.Add(FenceData)
3978     Иначе
3978       Если (CrossGPUOption == 2)
3980         Объявляет — TRefCountPtr<FCrossGPUTransfersDeferred> TransfersDeferred = new FCrossGPUTransfersDeferred;
3981         Перебор — for (FSceneRenderer* SceneRenderer : SceneRenderers)
3984           Записывает в SceneRenderer->CrossGPUTransferDeferred значение TransfersDeferred
```

<a id="sym-1542121"></a>

## FSceneRenderer::DoCrossGPUTransfers

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 3991 · function

```
void FSceneRenderer::DoCrossGPUTransfers(FRDGBuilder & GraphBuilder,FRDGTextureRef RenderTargetTexture,TArrayView<FViewInfo> InViews,bool bCrossGPUTransferFencesDefer,FRHIGPUMask InRenderTargetGPUMask,class FCrossGPUTransfersDeferred * TransfersDeferred)
```

AST · строки 3991–4054

```
3993 Ветка препроцессора — #if WITH_MGPU
3995   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
3996   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, CrossGPUTransfers, "CrossGPUTransfers")
4000   Объявляет — TArray<FCrossGPUTransfer> Transfers;
4001   Вызывает GetCrossGPUTransfers(this, Transfers, InViews, RenderTargetTexture->Desc.Extent, InRenderTargetGPUMask)
4003   Если (TransfersDeferred)
4006     Если (Transfers.Num() > 0)
4008       Вызывает TransfersDeferred->Targets.Add({ ViewFamily.RenderTarget, MoveTemp(Transfers) })
4011   Иначе
4011     Если (Transfers.Num() > 0)
4013       Если (bCrossGPUTransferFencesDefer)
4017         Вызывает AddReadbackTexturePass(GraphBuilder, RDG_EVENT_NAME("CrossGPUTransfers"), RenderTargetTexture, [this, RenderTargetTexture, LocalTransfers = MoveTemp(Transfers), PostTransferFences = MoveTemp(CrossGPUTransferFencesDefer)](FRHICommandListImmediate& RHICmdList) { TArray<FTransferResourceParams> TransferParams; for (const FCrossGPUTransfer& Transfer : LocalTransfers) { TransferParams.Add(FTransferResourceParams(RenderTargetTexture->GetRHI(), Transfer.SrcGPUIndex, Transfer.DestGPUIndex, false, false)); TransferParams.Last().SetRect(Transfer.TransferRect); } // Transition resources on destination GPU and signal when transition has finished TArray<FCrossGPUTransferFence*> PreTransferFences; RHIGenerateCrossGPUPreTransferFences(TransferParams, PreTransferFences); RHICmdList.CrossGPUTransferSignal(TransferParams, PreTransferFences); // Then do the actual transfer RHICmdList.CrossGPUTransfer(TransferParams, PreTransferFences, PostTransferFences); })
4036       Иначе
4039         Вызывает AddReadbackTexturePass(GraphBuilder, RDG_EVENT_NAME("CrossGPUTransfers"), RenderTargetTexture, [this, RenderTargetTexture, LocalTransfers = MoveTemp(Transfers)](FRHICommandListImmediate& RHICmdList) { TArray<FTransferResourceParams> TransferParams; for (const FCrossGPUTransfer& Transfer : LocalTransfers) { TransferParams.Add(FTransferResourceParams(RenderTargetTexture->GetRHI(), Transfer.SrcGPUIndex, Transfer.DestGPUIndex, true, false)); TransferParams.Last().SetRect(Transfer.TransferRect); } RHICmdList.TransferResources(TransferParams); })
```

<a id="sym-1542122"></a>

## FSceneRenderer::DoCrossGPUTransfers::__anon7f4b3a850602

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4019 · function

```
FSceneRenderer::DoCrossGPUTransfers::__anon7f4b3a850602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4019–4034

```
4018 Захват лямбды — [this, RenderTargetTexture, LocalTransfers = MoveTemp(Transfers), PostTransferFences = MoveTemp(CrossGPUTransferFencesDefer)]
4020 Объявляет — TArray<FTransferResourceParams> TransferParams;
4021 Перебор — for (const FCrossGPUTransfer& Transfer : LocalTransfers)
4023   Вызывает TransferParams.Add(FTransferResourceParams(RenderTargetTexture->GetRHI(), Transfer.SrcGPUIndex, Transfer.DestGPUIndex, false, false))
4024   Вызывает TransferParams.Last().SetRect(Transfer.TransferRect)
4028 Объявляет — TArray<FCrossGPUTransferFence*> PreTransferFences;
4029 Вызывает RHIGenerateCrossGPUPreTransferFences(TransferParams, PreTransferFences)
4030 Вызывает RHICmdList.CrossGPUTransferSignal(TransferParams, PreTransferFences)
4033 Вызывает RHICmdList.CrossGPUTransfer(TransferParams, PreTransferFences, PostTransferFences)
```

<a id="sym-1542123"></a>

## FSceneRenderer::DoCrossGPUTransfers::__anon7f4b3a850702

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4041 · function

```
FSceneRenderer::DoCrossGPUTransfers::__anon7f4b3a850702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 4041–4050

```
4040 Захват лямбды — [this, RenderTargetTexture, LocalTransfers = MoveTemp(Transfers)]
4042 Объявляет — TArray<FTransferResourceParams> TransferParams;
4043 Перебор — for (const FCrossGPUTransfer& Transfer : LocalTransfers)
4045   Вызывает TransferParams.Add(FTransferResourceParams(RenderTargetTexture->GetRHI(), Transfer.SrcGPUIndex, Transfer.DestGPUIndex, true, false))
4046   Вызывает TransferParams.Last().SetRect(Transfer.TransferRect)
4049 Вызывает RHICmdList.TransferResources(TransferParams)
```

<a id="sym-1542124"></a>

## RDG_TEXTURE_ACCESS_ARRAY

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4058 · function

```
FFlushCrossGPUTransfersParameters, RDG_TEXTURE_ACCESS_ARRAY(Textures)
```

Границы Ctags · строки 4058–4106

```
4064 Ветка препроцессора — #if WITH_MGPU
4065   Если (CrossGPUTransferDeferred)
4068     Если (CrossGPUTransferDeferred->GetRefCount() == 1 && CrossGPUTransferDeferred->Targets.Num())
4070       Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FFlushCrossGPUTransfersParameters>();
4071       Вызывает PassParameters->Textures.Reserve(CrossGPUTransferDeferred->Targets.Num())
4074       Перебор — for (FCrossGPUTarget& Target : CrossGPUTransferDeferred->Targets)
4076         Объявляет — FRHITexture* TextureRHI = Target.RenderTarget->GetRenderTargetTexture();
4077         Вызывает check(TextureRHI)
4078         Вызывает PassParameters->Textures.Emplace(RegisterExternalTexture(GraphBuilder, TextureRHI, TEXT("CrossGPUTexture")), ERHIAccess::CopySrc)
4081       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("CrossGPUTransfers"), PassParameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [LocalTransfers = CrossGPUTransferDeferred, PassParameters](FRHICommandList& RHICmdList) { TArray<FTransferResourceParams> TransferParams; for (int32 TargetIndex = 0; TargetIndex < LocalTransfers->Targets.Num(); TargetIndex++) { const FCrossGPUTarget& Target = LocalTransfers->Targets[TargetIndex]; for (const FCrossGPUTransfer& Transfer : Target.Transfers) { TransferParams.Add(FTransferResourceParams(PassParameters->Textures[TargetIndex].GetTexture()->GetRHI(), Transfer.SrcGPUIndex, Transfer.DestGPUIndex, true, true)); TransferParams.Last().SetRect(Transfer.TransferRect); } } RHICmdList.TransferResources(TransferParams); })
4103     Записывает в CrossGPUTransferDeferred значение nullptr
```

<a id="sym-1542125"></a>

## RDG_TEXTURE_ACCESS_ARRAY::__anon7f4b3a850802

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4086 · function

```
RDG_TEXTURE_ACCESS_ARRAY::__anon7f4b3a850802(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 4086–4099

```
4085 Захват лямбды — [LocalTransfers = CrossGPUTransferDeferred, PassParameters]
4087 Объявляет — TArray<FTransferResourceParams> TransferParams;
4088 Цикл — for (int32 TargetIndex = 0; TargetIndex < LocalTransfers->Targets.Num(); TargetIndex++)
4090   Объявляет — const FCrossGPUTarget& Target = LocalTransfers->Targets[TargetIndex];
4091   Перебор — for (const FCrossGPUTransfer& Transfer : Target.Transfers)
4093     Вызывает TransferParams.Add(FTransferResourceParams(PassParameters->Textures[TargetIndex].GetTexture()->GetRHI(), Transfer.SrcGPUIndex, Transfer.DestGPUIndex, true, true))
4094     Вызывает TransferParams.Last().SetRect(Transfer.TransferRect)
4098 Вызывает RHICmdList.TransferResources(TransferParams)
```

<a id="sym-1542126"></a>

## FSceneRenderer::FlushCrossGPUFences

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4108 · function

```
void FSceneRenderer::FlushCrossGPUFences(FRDGBuilder & GraphBuilder)
```

AST · строки 4108–4122

```
4110 Ветка препроцессора — #if WITH_MGPU
4111   Если (CrossGPUTransferFencesWait.Num() > 0)
4113     Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, CrossGPUSync, "CrossGPUSync")
4115     Вызывает AddPass(GraphBuilder, RDG_EVENT_NAME("CrossGPUTransferSync"), [LocalFenceDatas = MoveTemp(CrossGPUTransferFencesWait)](FRDGAsyncTask, FRHICommandList& RHICmdList) { RHICmdList.CrossGPUTransferWait(LocalFenceDatas); })
```

<a id="sym-1542127"></a>

## FSceneRenderer::FlushCrossGPUFences::__anon7f4b3a850902

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4117 · function

```
FSceneRenderer::FlushCrossGPUFences::__anon7f4b3a850902(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 4117–4119

```
4116 Захват лямбды — [LocalFenceDatas = MoveTemp(CrossGPUTransferFencesWait)]
4118 Вызывает RHICmdList.CrossGPUTransferWait(LocalFenceDatas)
```

<a id="sym-1542128"></a>

## FSceneRenderer::ComputeFamilySize

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4125 · function

```
void FSceneRenderer::ComputeFamilySize()
```

AST · строки 4125–4182

```
4127 Вызывает check(FamilySize.X == 0)
4128 Вызывает check(IsInParallelRenderingThread())
4131 Объявляет — bool bInitializedExtents = false;
4132 Объявляет — float MaxFamilyX = 0;
4133 Объявляет — float MaxFamilyY = 0;
4135 Перебор — for (FViewInfo& View : Views)
4137   Объявляет — float FinalViewMaxX = (float)View.ViewRect.Max.X;
4138   Объявляет — float FinalViewMaxY = (float)View.ViewRect.Max.Y;
4141   Объявляет — const float XScale = FinalViewMaxX / (float)View.UnscaledViewRect.Max.X;
4142   Объявляет — const float YScale = FinalViewMaxY / (float)View.UnscaledViewRect.Max.Y;
4144   Если (!bInitializedExtents)
4149     Записывает в MaxFamilyX значение View.UnconstrainedViewRect.Max.X * XScale
4150     Записывает в MaxFamilyY значение View.UnconstrainedViewRect.Max.Y * YScale
4151     Записывает в bInitializedExtents значение true
4153   Иначе
4155     Записывает в MaxFamilyX значение FMath::Max(MaxFamilyX, View.UnconstrainedViewRect.Max.X * XScale)
4156     Записывает в MaxFamilyY значение FMath::Max(MaxFamilyY, View.UnconstrainedViewRect.Max.Y * YScale)
4161   Записывает в MaxFamilyX значение FMath::Max(MaxFamilyX, FinalViewMaxX)
4162   Записывает в MaxFamilyY значение FMath::Max(MaxFamilyY, FinalViewMaxY)
4164   Записывает в View.ViewRectWithSecondaryViews значение View.ViewRect
4165   Если (View.IsInstancedStereo())
4167     Перебор — for (const FSceneView* SecondaryView : View.GetSecondaryViews())
4169       Объявляет — const FViewInfo& InstancedView = static_cast<const FViewInfo&>(*SecondaryView);
4170       Вызывает View.ViewRectWithSecondaryViews.Union(InstancedView.ViewRect)
4177 Записывает в FamilySize.X значение FMath::TruncToInt(MaxFamilyX)
4178 Записывает в FamilySize.Y значение FMath::TruncToInt(MaxFamilyY)
4180 Вызывает check(FamilySize.X != 0)
4181 Вызывает check(bInitializedExtents)
```

<a id="sym-1542129"></a>

## FSceneRenderer::~FSceneRenderer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4184 · function

```
FSceneRenderer::~FSceneRenderer()
```

AST · строки 4184–4196

```
4187 Вызывает SortedShadowsForShadowDepthPass.Release()
4189 Перебор — for (FCustomRenderPassInfo& Info : CustomRenderPassInfos)
4191   Если (Info.CustomRenderPass)
4193     Операция — delete Info.CustomRenderPass
```

<a id="sym-1542130"></a>

## FSceneRenderer::OnRenderBegin

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4198 · function

```
IVisibilityTaskData * FSceneRenderer::OnRenderBegin(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs * SceneUpdateInputs)
```

AST · строки 4198–4404

```
4200 Вызывает check(!FDeferredUpdateResource::IsUpdateNeeded())
4203 Вызывает FVirtualTextureSystem::Get().CallPendingCallbacks()
4204 Вызывает FMaterialCacheTagProvider::Get().CallPendingCallbacks()
4207 Вызывает OIT::OnRenderBegin(Scene->OITSceneData)
4209 Объявляет — const bool bIsMobilePlatform = IsMobilePlatform(ShaderPlatform);
4211 Объявляет — EUpdateAllPrimitiveSceneInfosAsyncOps AsyncOps = EUpdateAllPrimitiveSceneInfosAsyncOps::None;
4213 Если (GAsyncCreateLightPrimitiveInteractions > 0)
4215   Обновляет AsyncOps операцией |= с EUpdateAllPrimitiveSceneInfosAsyncOps::CreateLightPrimitiveInteractions
4218 Если (GAsyncCacheMeshDrawCommands > 0)
4220   Обновляет AsyncOps операцией |= с EUpdateAllPrimitiveSceneInfosAsyncOps::CacheMeshDrawCommands
4223 Если (GAsyncCacheMaterialUniformExpressions > 0 && !bIsMobilePlatform)
4225   Обновляет AsyncOps операцией |= с EUpdateAllPrimitiveSceneInfosAsyncOps::CacheMaterialUniformExpressions
4228 Объявляет — IVisibilityTaskData* VisibilityTaskData = nullptr;
4230 Объявляет — FScene::FUpdateParameters SceneUpdateParameters;
4231 Записывает в SceneUpdateParameters.AsyncOps значение AsyncOps
4233 Объявляет — UE::Tasks::FTaskEvent GPUSceneUpdateTaskPrerequisites{ UE_SOURCE_LOCATION };
4234 Записывает в SceneUpdateParameters.GPUSceneUpdateTaskPrerequisites значение GPUSceneUpdateTaskPrerequisites
4236 Объявляет — UE::Tasks::FTask PrepareSceneTexturesConfigTask;
4238 Если (SceneUpdateInputs)
4240   Записывает в PrepareSceneTexturesConfigTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [SceneUpdateInputs] { TRACE_CPUPROFILER_EVENT_SCOPE(PrepareViewRects); FTaskTagScope TagScope(ETaskTag::EParallelRenderingThread); for (FSceneRenderer* Renderer : SceneUpdateInputs->Renderers) { Renderer->PrepareViewRectsForRendering(); InitializeSceneTexturesConfig(Renderer->ViewFamily.SceneTexturesConfig, Renderer->ViewFamily); const FSceneTexturesConfig& SceneTexturesConfig = Renderer->GetActiveSceneTexturesConfig(); // Custom render passes have their own view family structure, so they can have separate EngineShowFlags, so the SceneTexturesConfig // needs to be copied. The FSceneTextures structure itself is pointer shared, and doesn't need to be copied.
				for (FCustomRenderPassInfo& CustomRenderPass : Renderer->CustomRenderPassInfos)
				{
					// If this is excluded from scene texture extents, it computes its own scene texture config, rather than copying.
					if (CustomRenderPass.ViewFamily.Views[0]->bExcludeFromSceneTextureExtents)
					{
						InitializeSceneTexturesConfig(CustomRenderPass.ViewFamily.SceneTexturesConfig, CustomRenderPass.ViewFamily);
					}
					else
					{
						CustomRenderPass.ViewFamily.SceneTexturesConfig = Renderer->ViewFamily.SceneTexturesConfig;
					}

					// Custom Render Passes don't support MSAA. If MSAA is enabled, the first Custom Render Pass will allocate a separate non-MSAA // FSceneTextures, initialized using this config (see logic in the FSceneRenderer constructor that fills in CustomRenderPassInfos). CustomRenderPass.ViewFamily.SceneTexturesConfig.NumSamples = 1; CustomRenderPass.ViewFamily.SceneTexturesConfig.EditorPrimitiveNumSamples = 1; } } }, UE::Tasks::ETaskPriority::Normal, bIsMobilePlatform ? UE::Tasks::EExtendedTaskPriority::Inline : UE::Tasks::EExtendedTaskPriority::None)
4276 Записывает в SceneUpdateParameters.Callbacks.PostStaticMeshUpdate значение [&] (const UE::Tasks::FTask& StaticMeshUpdateTask) { PrepareSceneTexturesConfigTask.Wait(); #if RHI_RAYTRACING if (SceneUpdateInputs) { RayTracing::OnRenderBegin(*SceneUpdateInputs); for (FSceneRenderer* Renderer : SceneUpdateInputs->Renderers) { Renderer->InitializeRayTracingFlags_RenderThread(); } } #endif if (!ViewFamily.ViewExtensions.IsEmpty()) { RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, PreRender); SCOPE_CYCLE_COUNTER(STAT_FDeferredShadingSceneRenderer_ViewExtensionPreRenderView); for (auto& ViewExtension : ViewFamily.ViewExtensions) { ViewExtension->PreRenderViewFamily_RenderThread(GraphBuilder, ViewFamily); for (FViewInfo* View : AllViews) { ViewExtension->PreRenderView_RenderThread(GraphBuilder, *View); } } } if (SceneUpdateInputs) { for (FSceneRenderer* Renderer : SceneUpdateInputs->Renderers) { const FSceneTexturesConfig& SceneTexturesConfig = Renderer->GetActiveSceneTexturesConfig(); Renderer->PrepareViewStateForVisibility(SceneTexturesConfig); } } // This must be done after ViewExtension->PreRenderView_RenderThread performs any updates to the camera position PrepareViewStatePrevFrameViewInfo(); if (ViewFamily.EngineShowFlags.LensDistortion && FPaniniProjectionConfig::IsEnabledByCVars()) { const FPaniniProjectionConfig PaniniProjection = FPaniniProjectionConfig::ReadCVars(); for (FViewInfo& View : Views) { if (View.ViewMatrices.IsPerspectiveProjection()) { View.LensDistortionLUT = PaniniProjection.GenerateLUTPasses(GraphBuilder, View); } } } // Run Groom LOD selection prior to visibility for selecting appropriate LOD & geometry type if (IsGroomEnabled()) { if (Views.Num() > 0 && !ViewFamily.EngineShowFlags.HitProxies) { FHairStrandsBookmarkParameters Parameters; CreateHairStrandsBookmarkParameters(Scene, Views, AllViews, Parameters, false/*bComputeVisibleInstances*/); if (Parameters.HasInstances()) { // 1. Select appropriate LOD & geometry type RunHairStrandsBookmark(GraphBuilder, EHairStrandsBookmark::ProcessLODSelection, Parameters); } } } // Notify the atmosphere system to update lights that are needed for this scene and all its renders. SkyAtmosphereOnRenderBegin(*Scene, ViewFamily.EngineShowFlags); // Lighting is skipped when running ERendererOutput::DepthPrepassOnly if (GetRendererOutput() == ERendererOutput::FinalSceneColor) { LightFunctionAtlas::OnRenderBegin(LightFunctionAtlas, *Scene, Views, ViewFamily); } // Notify the volumetric fog system that we start a new frame, deal with its state, etc. VolumetricFogOnRenderBegin(*Scene, Views); // Allow scene extensions to set up data that may be needed in the visibility task processing. GetSceneExtensionsRenderers().PreVisibilityTasks(GraphBuilder); VisibilityTaskData = LaunchVisibilityTasks(GraphBuilder.RHICmdList, *this, StaticMeshUpdateTask); if (GraphBuilder.IsParallelSetupEnabled()) { GPUSceneUpdateTaskPrerequisites.AddPrerequisites(VisibilityTaskData->GetComputeRelevanceTask()); } GPUSceneUpdateTaskPrerequisites.Trigger(); }
4372 Если (SceneUpdateInputs)
4377   Записывает в SceneUpdateParameters.ViewUpdateChangeSet значение Scene->ProcessViewChanges(GraphBuilder, SceneUpdateInputs->Views)
4378   Вызывает Scene->Update(GraphBuilder, SceneUpdateParameters)
4380 Иначе
4382   Вызывает SceneUpdateParameters.Callbacks.PostStaticMeshUpdate(UE::Tasks::FTask{})
4385 Вызывает FSceneTexturesConfig::Set(GetActiveSceneTexturesConfig())
4388 Если (GEngine->StereoRenderingDevice.IsValid() && ViewFamily.EngineShowFlags.StereoRendering)
4390   Перебор — for (const FViewInfo& View : Views)
4393     Объявляет — const FIntRect OutputViewRect = (View.PrimaryScreenPercentageMethod == EPrimaryScreenPercentageMethod::RawOutput) ? View.ViewRect : View.UnscaledViewRect;
4396     Если (IStereoRendering::IsStereoEyePass(View.StereoPass))
4398       Вызывает GEngine->StereoRenderingDevice->SetFinalViewRect(GraphBuilder.RHICmdList, View.StereoViewIndex, OutputViewRect)
4403 Возвращает VisibilityTaskData
```

<a id="sym-1542131"></a>

## FSceneRenderer::OnRenderBegin::__anon7f4b3a850a02

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4241 · function

```
FSceneRenderer::OnRenderBegin::__anon7f4b3a850a02
```

Лямбда AST · строки 4241–4273

```
4240 Захват лямбды — [SceneUpdateInputs]
4242 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrepareViewRects)
4243 Объявляет — FTaskTagScope TagScope(ETaskTag::EParallelRenderingThread);
4245 Перебор — for (FSceneRenderer* Renderer : SceneUpdateInputs->Renderers)
4247   Вызывает Renderer->PrepareViewRectsForRendering()
4249   Вызывает InitializeSceneTexturesConfig(Renderer->ViewFamily.SceneTexturesConfig, Renderer->ViewFamily)
4250   Объявляет — const FSceneTexturesConfig& SceneTexturesConfig = Renderer->GetActiveSceneTexturesConfig();
4254   Перебор — for (FCustomRenderPassInfo& CustomRenderPass : Renderer->CustomRenderPassInfos)
4257     Если (CustomRenderPass.ViewFamily.Views[0]->bExcludeFromSceneTextureExtents)
4259       Вызывает InitializeSceneTexturesConfig(CustomRenderPass.ViewFamily.SceneTexturesConfig, CustomRenderPass.ViewFamily)
4261     Иначе
4263       Записывает в CustomRenderPass.ViewFamily.SceneTexturesConfig значение Renderer->ViewFamily.SceneTexturesConfig
4268     Записывает в CustomRenderPass.ViewFamily.SceneTexturesConfig.NumSamples значение 1
4269     Записывает в CustomRenderPass.ViewFamily.SceneTexturesConfig.EditorPrimitiveNumSamples значение 1
```

<a id="sym-1542132"></a>

## FSceneRenderer::OnRenderBegin::__anon7f4b3a850b02

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4277 · function

```
FSceneRenderer::OnRenderBegin::__anon7f4b3a850b02(const UE::Tasks::FTask& StaticMeshUpdateTask)
```

Лямбда AST · строки 4277–4370

```
4276 Захват лямбды — [&]
4278 Вызывает PrepareSceneTexturesConfigTask.Wait()
4280 Ветка препроцессора — #if RHI_RAYTRACING
4281   Если (SceneUpdateInputs)
4283     Вызывает RayTracing::OnRenderBegin(*SceneUpdateInputs)
4285     Перебор — for (FSceneRenderer* Renderer : SceneUpdateInputs->Renderers)
4287       Вызывает Renderer->InitializeRayTracingFlags_RenderThread()
4292 Если (!ViewFamily.ViewExtensions.IsEmpty())
4294   Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, PreRender)
4295   Вызывает SCOPE_CYCLE_COUNTER(STAT_FDeferredShadingSceneRenderer_ViewExtensionPreRenderView)
4297   Перебор — for (auto& ViewExtension : ViewFamily.ViewExtensions)
4299     Вызывает ViewExtension->PreRenderViewFamily_RenderThread(GraphBuilder, ViewFamily)
4301     Перебор — for (FViewInfo* View : AllViews)
4303       Вызывает ViewExtension->PreRenderView_RenderThread(GraphBuilder, *View)
4308 Если (SceneUpdateInputs)
4310   Перебор — for (FSceneRenderer* Renderer : SceneUpdateInputs->Renderers)
4312     Объявляет — const FSceneTexturesConfig& SceneTexturesConfig = Renderer->GetActiveSceneTexturesConfig();
4313     Вызывает Renderer->PrepareViewStateForVisibility(SceneTexturesConfig)
4318 Вызывает PrepareViewStatePrevFrameViewInfo()
4320 Если (ViewFamily.EngineShowFlags.LensDistortion && FPaniniProjectionConfig::IsEnabledByCVars())
4322   Объявляет — const FPaniniProjectionConfig PaniniProjection = FPaniniProjectionConfig::ReadCVars();
4324   Перебор — for (FViewInfo& View : Views)
4326     Если (View.ViewMatrices.IsPerspectiveProjection())
4328       Записывает в View.LensDistortionLUT значение PaniniProjection.GenerateLUTPasses(GraphBuilder, View)
4334 Если (IsGroomEnabled())
4336   Если (Views.Num() > 0 && !ViewFamily.EngineShowFlags.HitProxies)
4338     Объявляет — FHairStrandsBookmarkParameters Parameters;
4339     Вызывает CreateHairStrandsBookmarkParameters(Scene, Views, AllViews, Parameters, false/*bComputeVisibleInstances*/)
4340     Если (Parameters.HasInstances())
4343       Вызывает RunHairStrandsBookmark(GraphBuilder, EHairStrandsBookmark::ProcessLODSelection, Parameters)
4349 Вызывает SkyAtmosphereOnRenderBegin(*Scene, ViewFamily.EngineShowFlags)
4352 Если (GetRendererOutput() == ERendererOutput::FinalSceneColor)
4354   Вызывает LightFunctionAtlas::OnRenderBegin(LightFunctionAtlas, *Scene, Views, ViewFamily)
4358 Вызывает VolumetricFogOnRenderBegin(*Scene, Views)
4361 Вызывает GetSceneExtensionsRenderers().PreVisibilityTasks(GraphBuilder)
4363 Записывает в VisibilityTaskData значение LaunchVisibilityTasks(GraphBuilder.RHICmdList, *this, StaticMeshUpdateTask)
4365 Если (GraphBuilder.IsParallelSetupEnabled())
4367   Вызывает GPUSceneUpdateTaskPrerequisites.AddPrerequisites(VisibilityTaskData->GetComputeRelevanceTask())
4369 Вызывает GPUSceneUpdateTaskPrerequisites.Trigger()
```

<a id="sym-1542133"></a>

## SetupDebugViewModes

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4406 · function

```
void SetupDebugViewModes(TConstArrayView<FSceneRenderer * > Renderers)
```

AST · строки 4406–4433

```
4408 Ветка препроцессора — #if WITH_DEBUG_VIEW_MODES
4409   Вызывает check(!Renderers.IsEmpty())
4410   Объявляет — FScene* Scene = Renderers[0]->Scene;
4412   Если (AllowDebugViewShaderMode(DVSM_VisualizeGPUSkinCache, Scene->GetShaderPlatform(), Scene->GetFeatureLevel()))
4414     Объявляет — bool UpdatedGPUSkinCacheVisualization = false;
4416     Перебор — for (FSceneRenderer* Renderer : Renderers)
4418       Объявляет — FViewInfo& View = Renderer->Views[0];
4419       Объявляет — FGPUSkinCacheVisualizationData& VisualizationData = GetGPUSkinCacheVisualizationData();
4423       Если (UpdatedGPUSkinCacheVisualization || VisualizationData.Update(View.CurrentGPUSkinCacheVisualizationMode) || Renderer->ViewFamily.EngineShowFlags.VisualizeGPUSkinCache)
4426         Вызывает Renderer->ViewFamily.EngineShowFlags.SetVisualizeGPUSkinCache(true)
4427         Вызывает Renderer->ViewFamily.SetDebugViewShaderMode(DVSM_VisualizeGPUSkinCache)
4428         Записывает в UpdatedGPUSkinCacheVisualization значение true
```

<a id="sym-1542134"></a>

## FSceneRenderer::OnRenderFinish

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4438 · function

```
void FSceneRenderer::OnRenderFinish(FRDGBuilder & GraphBuilder,FRDGTextureRef ViewFamilyTexture)
```

AST с фрагментами · строки 4438–5008

```
4440 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "RenderFinish")
4442 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
4443   Если (ViewFamilyTexture)
4445     Объявляет — bool bShowPrecomputedVisibilityWarning = false;
4446     Объявляет — static const auto* CVarPrecomputedVisibilityWarning = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.PrecomputedVisibilityWarning"));
4447     Если (CVarPrecomputedVisibilityWarning && CVarPrecomputedVisibilityWarning->GetValueOnRenderThread() == 1)
4449       Записывает в bShowPrecomputedVisibilityWarning значение !bUsedPrecomputedVisibility
4452     Объявляет — bool bShowDemotedLocalMemoryWarning = false;
4453     Объявляет — static const auto* CVarDemotedLocalMemoryWarning = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DemotedLocalMemoryWarning"));
4454     Если (CVarDemotedLocalMemoryWarning && CVarDemotedLocalMemoryWarning->GetValueOnRenderThread() == 1)
4456       Записывает в bShowDemotedLocalMemoryWarning значение GDemotedLocalMemorySize > 0
4459     Объявляет — bool bShowGlobalClipPlaneWarning = false;
4461     Если (Scene->PlanarReflections.Num() > 0)
4463       Объявляет — static const auto* CVarClipPlane = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.AllowGlobalClipPlane"));
4465       Если (CVarClipPlane && CVarClipPlane->GetValueOnRenderThread() == 0)
4467         Записывает в bShowGlobalClipPlaneWarning значение true
4471     Объявляет — FGPUSkinCache* SkinCache = Scene->GetGPUSkinCache();
4473     Объявляет — const bool bMeshDistanceFieldEnabled = DoesProjectSupportDistanceFields();
4474     Объявляет — extern bool UseDistanceFieldAO();
4475     Объявляет — const bool bShowDFAODisabledWarning = !UseDistanceFieldAO() && (ViewFamily.EngineShowFlags.VisualizeDistanceFieldAO);
4476     Объявляет — const bool bShowDFDisabledWarning = !bMeshDistanceFieldEnabled && (ViewFamily.EngineShowFlags.VisualizeMeshDistanceFields || ViewFamily.EngineShowFlags.VisualizeGlobalDistanceField || ViewFamily.EngineShowFlags.VisualizeDistanceFieldAO);
4478     Объявляет — const bool bShowNoSkyAtmosphereComponentWarning = !Scene->HasSkyAtmosphere() && ViewFamily.EngineShowFlags.VisualizeSkyAtmosphere;
4480     Объявляет — const bool bMobile = (FeatureLevel <= ERHIFeatureLevel::ES3_1);
4481     Объявляет — const bool bStationarySkylight = Scene->SkyLight && Scene->SkyLight->bWantsStaticShadowing;
4482     Объявляет — bool bShowSkylightWarning = bStationarySkylight && !FReadOnlyCVARCache::EnableStationarySkylight();
4483     Если (bMobile)
4486       Записывает в bShowSkylightWarning значение IsStaticLightingAllowed() && !FReadOnlyCVARCache::EnableStationarySkylight() && (bStationarySkylight || (Scene->SkyLight && Scene->SkyLight->IsMovable()))
4489     Объявляет — const bool bRealTimeSkyCaptureButNothingToCapture = Scene->SkyLight && Scene->SkyLight->bRealTimeCaptureEnabled && (!Scene->HasSkyAtmosphere() && !Scene->HasVolumetricCloud() && (Views.Num() > 0 && !Views[0].bSceneHasSkyMaterial));
4492     Объявляет — const bool bShowPointLightWarning = !IsMobilePlatform(ShaderPlatform) ? bUsedPointLightWholeSceneShadow && !FReadOnlyCVARCache::EnablePointLightShadows(ShaderPlatform) : false;
4493     Объявляет — const bool bShowShadowedLightOverflowWarning = Scene->OverflowingDynamicShadowedLights.Num() > 0;
4495     Объявляет — const bool bLocalFogVolumeInSceneButProjectDisabled = Scene->HasAnyLocalFogVolume() && !ProjectSupportsLocalFogVolumes();
4497     Объявляет — const bool bLumenHasWarnings = Lumen::WriteWarnings(Scene, ViewFamily.EngineShowFlags, Views, /*FScreenMessageWriter*/ nullptr);
4499     Объявляет — bool bNaniteEnabledButDisabledInProject = false;
4500     Объявляет — bool bLocalExposureEnabledOnAnyView = false;
4502     Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
4504       Объявляет — FViewInfo& View = Views[ViewIndex];
4506       Записывает в bNaniteEnabledButDisabledInProject значение bNaniteEnabledButDisabledInProject || (WouldRenderNanite(Scene, View, /*bCheckForAtomicSupport*/ false, /*bCheckForProjectSetting*/ false) && !WouldRenderNanite(Scene, View, /*bCheckForAtomicSupport*/ false, /*bCheckForProjectSetting*/ true))
4508       Если (IsPostProcessingEnabled(View) && (!FMath::IsNearlyEqual(View.FinalPostProcessSettings.LocalExposureHighlightContrastScale, 1.0f) || !FMath::IsNearlyEqual(View.FinalPostProcessSettings.LocalExposureShadowContrastScale, 1.0f) || View.FinalPostProcessSettings.LocalExposureShadowContrastCurve || View.FinalPostProcessSettings.LocalExposureHighlightContrastCurve || !FMath::IsNearlyEqual(View.FinalPostProcessSettings.LocalExposureDetailStrength, 1.0f)))
4515         Записывает в bLocalExposureEnabledOnAnyView значение true
4519     Объявляет — const bool bShowLocalExposureDisabledWarning = ViewFamily.EngineShowFlags.VisualizeLocalExposure && !bLocalExposureEnabledOnAnyView;
4521     Объявляет — const int32 NaniteShowError = CVarNaniteShowUnsupportedError.GetValueOnRenderThread();
4526     Объявляет — static const auto NaniteProxyRenderModeVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Nanite.ProxyRenderMode"));
4527     Объявляет — const int32 NaniteProxyRenderMode = (NaniteProxyRenderModeVar != nullptr) ? (NaniteProxyRenderModeVar->GetInt() != 0) : 0;
4532     Объявляет — bool bNaniteEnabledButNoAtomics = false;
4534     Объявляет — bool bNaniteCheckError = (NaniteShowError == 1 && NaniteProxyRenderMode != 0) || (NaniteShowError == 2);
4535     Если (bNaniteCheckError && !NaniteAtomicsSupported())
4538       Объявляет — const bool bCheckForAtomicSupport = false;
4540       Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
4542         Объявляет — FViewInfo& View = Views[ViewIndex];
4543         Обновляет bNaniteEnabledButNoAtomics операцией |= с ::ShouldRenderNanite(Scene, View, bCheckForAtomicSupport)
4547     Объявляет — bool bNaniteDisabledButNoFallbackMeshes = !UseNanite(Scene->GetShaderPlatform()) && !AreNaniteFallbackMeshesEnabledForPlatform(Scene->GetShaderPlatform());
4549     Объявляет — static const auto ContactShadowNonCastingIntensityCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ContactShadows.NonShadowCastingIntensity"));
4550     Объявляет — const bool bContactShadowIntensityCvarUsed = ContactShadowNonCastingIntensityCVar && ContactShadowNonCastingIntensityCVar->GetFloat() != 0.0f;
4553     Объявляет — const bool bShowMobileLowQualityLightmapWarning = bMobile && !FReadOnlyCVARCache::EnableLowQualityLightmaps() && IsStaticLightingAllowed();
4554     Объявляет — const bool bShowMobileDynamicCSMWarning = bMobile && Scene->NumMobileStaticAndCSMLights_RenderThread > 0 && !(FReadOnlyCVARCache::MobileEnableStaticAndCSMShadowReceivers() && FReadOnlyCVARCache::MobileAllowDistanceFieldShadows());
4555     Объявляет — const bool bMobileMissingSkyMaterial = (bMobile && Scene->HasSkyAtmosphere() && (Views.Num() > 0 && !Views[0].bSceneHasSkyMaterial));
4557     Объявляет — const bool bSingleLayerWaterWarning = ShouldRenderSingleLayerWaterSkippedRenderEditorNotification(Views);
4559     Объявляет — const bool bLightFunctionAtlasOutOfSlotWarning = LightFunctionAtlas.IsLightFunctionAtlasEnabled() ? LightFunctionAtlas.IsOutOfSlots() : false;
4561     Объявляет — bool bShowWaitingSkylight = false;
4562     Объявляет — bool bExpenssiveSkyLightRealTimeCaptureWithCloud = false;
4563     Ветка препроцессора — #if WITH_EDITOR
4564       Объявляет — FSkyLightSceneProxy* SkyLight = Scene->SkyLight;
4565       Если (SkyLight && !SkyLight->bRealTimeCaptureEnabled)
4567         Записывает в bShowWaitingSkylight значение SkyLight->bCubemapSkyLightWaitingForCubeMapTexture || SkyLight->bCaptureSkyLightWaitingForShaders || SkyLight->bCaptureSkyLightWaitingForMeshesOrTextures
4570       Если (SkyLight && SkyLight->bRealTimeCaptureEnabled && SkyLight->CaptureCubeMapResolution >= 512 && Scene->HasVolumetricCloud())
4572         Объявляет — static const auto* CVarSkyCloudCubeFacePerFrame = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SkyLight.RealTimeReflectionCapture.TimeSlice.SkyCloudCubeFacePerFrame"));
4573         Объявляет — static const auto* CVarDisableExpenssiveCaptureMessage = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SkyLight.RealTimeReflectionCapture.DisableExpenssiveCaptureMessage"));
4575         Записывает в bExpenssiveSkyLightRealTimeCaptureWithCloud значение CVarSkyCloudCubeFacePerFrame && CVarSkyCloudCubeFacePerFrame->GetValueOnRenderThread() == 6 && CVarDisableExpenssiveCaptureMessage && CVarDisableExpenssiveCaptureMessage->GetValueOnRenderThread() <= 0
4581     Объявляет — FFXSystemInterface* FXInterface = Scene->GetFXSystem();
4582     Объявляет — const bool bFxDebugDraw = FXInterface && FXInterface->ShouldDebugDraw_RenderThread();
4584     Объявляет — const bool bHasDelegateWarnings = OnGetOnScreenMessages.IsBound();
4586     Объявляет — const bool bAnyWarning = bShowPrecomputedVisibilityWarning || bShowDemotedLocalMemoryWarning || bShowGlobalClipPlaneWarning || bShowSkylightWarning || bShowPointLightWarning || bShowDFAODisabledWarning || bShowShadowedLightOverflowWarning || bShowMobileDynamicCSMWarning || bShowMobileLowQualityLightmapWarning || bMobileMissingSkyMaterial || bSingleLayerWaterWarning || bLightFunctionAtlasOutOfSlotWarning || bShowDFDisabledWarning || bShowNoSkyAtmosphereComponentWarning || bFxDebugDraw || bLumenHasWarnings || bNaniteEnabledButNoAtomics || bNaniteEnabledButDisabledInProject || bNaniteDisabledButNoFallbackMeshes || bRealTimeSkyCaptureButNothingToCapture || bShowWaitingSkylight || bExpenssiveSkyLightRealTimeCaptureWithCloud || bShowLocalExposureDisabledWarning || bHasDelegateWarnings || bContactShadowIntensityCvarUsed || bLocalFogVolumeInSceneButProjectDisabled ;
4594     Цикл — for(int32 ViewIndex = 0;ViewIndex < Views.Num();ViewIndex++)
4596       Объявляет — FViewInfo& View = Views[ViewIndex];
4597       Если (!View.bIsReflectionCapture && !View.bIsSceneCapture )
4599         Объявляет — const FScreenPassRenderTarget Output(ViewFamilyTexture, View.UnconstrainedViewRect, ERenderTargetLoadAction::ELoad);
4602         Объявляет — FSceneViewState* ViewState = (FSceneViewState*)View.State;
4603         Объявляет — bool bIsFrozen = ViewState && (ViewState->bIsFrozen);
4604         Объявляет — bool bLocked = View.bIsLocked;
4605         Объявляет — const bool bStereoView = IStereoRendering::IsStereoEyeView(View);
4606         Объявляет — const bool bGPUSkinCacheVisualzationMode = SkinCache && ViewFamily.EngineShowFlags.VisualizeGPUSkinCache && View.CurrentGPUSkinCacheVisualizationMode != NAME_None;
4607         Объявляет — const bool bMegaLightsHasWarning = MegaLights::HasWarning(View);
4608         Объявляет — const bool bEyeAdaptationHasWarning = EyeAdaptation::WriteWarnings(Scene, View, /*Writer*/ nullptr);
4611         Объявляет — bool bShowAmbientCubemapMipGenSettingsWarning = false;
4613         Ветка препроцессора — #if WITH_EDITORONLY_DATA
4614           Перебор — for (FFinalPostProcessSettings::FCubemapEntry ContributingCubemap : View.FinalPostProcessSettings.ContributingCubemaps)
4617             Если (ContributingCubemap.AmbientCubemap && ContributingCubemap.AmbientCubemap->MipGenSettings != TMGS_FromTextureGroup && ContributingCubemap.AmbientCubemap->MipGenSettings != TMGS_Angular)
4621               Записывает в bShowAmbientCubemapMipGenSettingsWarning значение true
4622               Выходит из ближайшего цикла или switch — break;
4626         Объявляет — const bool bViewHasWarnings = bAnyWarning || bIsFrozen || bLocked || bStereoView || bShowAmbientCubemapMipGenSettingsWarning || bGPUSkinCacheVisualzationMode || bMegaLightsHasWarning || bEyeAdaptationHasWarning;
4635         Если ((GAreScreenMessagesEnabled && !GEngine->bSuppressMapWarnings) && bViewHasWarnings)
4637           Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
4639           Объявляет — const bool bPrimaryStereoView = IStereoRendering::IsAPrimaryView(View);
4640           Объявляет — const bool bIsInstancedStereo = View.IsInstancedStereo();
4641           Объявляет — const bool bIsMobileMultiViewEnabled = View.UsesMobileMultiViewShaders();
4643           Вызывает AddDrawCanvasPass(GraphBuilder, {}, View, Output, [this, &View, SkinCache, bGPUSkinCacheVisualzationMode, ViewState, bLocked, bShowPrecomputedVisibilityWarning, bShowDemotedLocalMemoryWarning, bShowGlobalClipPlaneWarning, bShowDFAODisabledWarning, bShowDFDisabledWarning, bIsFrozen, bShowSkylightWarning, bShowPointLightWarning, bShowShadowedLightOverflowWarning, bShowMobileLowQualityLightmapWarning, bShowMobileDynamicCSMWarning, bMobileMissingSkyMaterial, bSingleLayerWaterWarning, bLightFunctionAtlasOutOfSlotWarning, bShowNoSkyAtmosphereComponentWarning, bFxDebugDraw, FXInterface, bShowLocalExposureDisabledWarning, bNaniteEnabledButNoAtomics, bNaniteEnabledButDisabledInProject, bNaniteDisabledButNoFallbackMeshes, bRealTimeSkyCaptureButNothingToCapture, bShowWaitingSkylight, bShowAmbientCubemapMipGenSettingsWarning, bLocalFogVolumeInSceneButProjectDisabled, bLumenHasWarnings, bMegaLightsHasWarning, bEyeAdaptationHasWarning, bStereoView, bPrimaryStereoView, bIsInstancedStereo, bIsMobileMultiViewEnabled, bContactShadowIntensityCvarUsed, bExpenssiveSkyLightRealTimeCaptureWithCloud] (FCanvas& Canvas) { // so it can get the screen size FScreenMessageWriter Writer(Canvas, 130); if (bIsFrozen) { static const FText StateText = NSLOCTEXT("SceneRendering", "RenderingFrozen", "Rendering frozen..."); Writer.DrawLine(StateText, 10, FLinearColor(0.8f, 1.0f, 0.2f, 1.0f)); } if (bShowPrecomputedVisibilityWarning) { static const FText Message = NSLOCTEXT("Renderer", "NoPrecomputedVisibility", "NO PRECOMPUTED VISIBILITY"); Writer.DrawLine(Message); } if (bShowGlobalClipPlaneWarning) { static const FText Message = NSLOCTEXT("Renderer", "NoGlobalClipPlane", "PLANAR REFLECTION REQUIRES GLOBAL CLIP PLANE PROJECT SETTING ENABLED TO WORK PROPERLY"); Writer.DrawLine(Message); } if (bShowDFAODisabledWarning) { static const FText Message = NSLOCTEXT("Renderer", "DFAODisabled", "Distance Field AO is disabled through scalability"); Writer.DrawLine(Message); } if (bShowDFDisabledWarning) { static const FText Message = NSLOCTEXT("Renderer", "DFDisabled", "Mesh distance fields generation is disabled by project settings, cannot visualize DFAO, mesh or global distance field."); Writer.DrawLine(Message); } if (bShowNoSkyAtmosphereComponentWarning) { static const FText Message = NSLOCTEXT("Renderer", "SkyAtmosphere", "There is no SkyAtmosphere component to visualize."); Writer.DrawLine(Message); } if (bShowSkylightWarning) { static const FText Message = NSLOCTEXT("Renderer", "SkylightNotSuppported", "PROJECT DOES NOT SUPPORT STATIONARY SKYLIGHT: "); Writer.DrawLine(Message); } if (bExpenssiveSkyLightRealTimeCaptureWithCloud) { // This can happen because cloud in the real time capture are rendered at the face capture resolution static const FText Message = NSLOCTEXT("Renderer", "SkylightResolutionTooHigh", "The sky light resolution is too high for 6 faces captured per frame with volumetric cloud tracing (done at face resolution).\n\
																							It could take a long time and cause a GPU TDR or crash on older GPUs.\n\
																							Please reduce the sky light resolution to less than 512 or the r.SkyLight.RealTimeReflectionCapture.TimeSlice.SkyCloudCubeFacePerFrame to less than 6.\n\
																							You may use r.SkyLight.RealTimeReflectionCapture.DisableExpenssiveCaptureMessage 1 to disable that message."); Writer.DrawLine(Message); } if (bRealTimeSkyCaptureButNothingToCapture) { static const FText Message = NSLOCTEXT("Renderer", "SkylightRequiresSkyAtmosphere", "A sky light with real-time capture enable is in the scene. It requires at least a SkyAtmosphere component, A volumetricCloud component or a mesh with a material tagged as IsSky. Otherwise it will be black"); Writer.DrawLine(Message); } if (bShowPointLightWarning) { static const FText Message = NSLOCTEXT("Renderer", "PointLight", "A shadow casting point light is present but the project does not support whole scene point light shadows"); Writer.DrawLine(Message); } if (bShowShadowedLightOverflowWarning) { static const FText Message = NSLOCTEXT("Renderer", "ShadowedLightOverflow", "TOO MANY OVERLAPPING SHADOWED MOVABLE LIGHTS, SHADOW CASTING DISABLED: "); Writer.DrawLine(Message); for (const FString& LightName : Scene->OverflowingDynamicShadowedLights) { Writer.DrawLine(FText::FromString(LightName)); } } if (bShowMobileLowQualityLightmapWarning) { static const FText Message = NSLOCTEXT("Renderer", "MobileLQLightmap", "MOBILE PROJECTS SUPPORTING STATIC LIGHTING MUST HAVE LQ LIGHTMAPS ENABLED"); Writer.DrawLine(Message); } if (bShowMobileDynamicCSMWarning) { static const FText Message = (!FReadOnlyCVARCache::MobileEnableStaticAndCSMShadowReceivers()) ? NSLOCTEXT("Renderer", "MobileDynamicCSM", "PROJECT HAS MOBILE CSM SHADOWS FROM STATIONARY DIRECTIONAL LIGHTS DISABLED") : NSLOCTEXT("Renderer", "MobileDynamicCSMDistFieldShadows", "MOBILE CSM+STATIC REQUIRES DISTANCE FIELD SHADOWS ENABLED FOR PROJECT"); Writer.DrawLine(Message); } if (bMobileMissingSkyMaterial) { static const FText Message = NSLOCTEXT("Renderer", "MobileMissingSkyMaterial", "On mobile the SkyAtmosphere component needs a mesh with a material tagged as IsSky and using the SkyAtmosphere nodes to visualize the Atmosphere."); Writer.DrawLine(Message); } if (bGPUSkinCacheVisualzationMode) { SkinCache->DrawVisualizationInfoText(View.CurrentGPUSkinCacheVisualizationMode, Writer); } if (bShowLocalExposureDisabledWarning) { static const FText Message = NSLOCTEXT("Renderer", "LocalExposureDisabled", "Local Exposure is disabled."); Writer.DrawLine(Message); } if (bLocked) { static const FText Message = NSLOCTEXT("Renderer", "ViewLocked", "VIEW LOCKED"); Writer.DrawLine(Message, 10, FLinearColor(0.8f, 1.0f, 0.2f, 1.0f)); } if (bSingleLayerWaterWarning) { static const FText Message = NSLOCTEXT("Renderer", "SingleLayerWater", "r.Water.SingleLayer rendering is disabled with a view containing mesh(es) using water material. Meshes are not visible."); Writer.DrawLine(Message); } if (bLightFunctionAtlasOutOfSlotWarning) { Writer.DrawLine(FText::FromString(LightFunctionAtlas.GetOutOfSlotWarningMessage())); } if (bLumenHasWarnings) { Lumen::WriteWarnings(Scene, ViewFamily.EngineShowFlags, Views, &Writer); } if (bMegaLightsHasWarning) { MegaLights::WriteWarnings(View, Writer); } if (bEyeAdaptationHasWarning) { EyeAdaptation::WriteWarnings(Scene, View, &Writer); } if (bNaniteEnabledButNoAtomics) { FString NaniteError = "Nanite is used in the scene but not supported by your graphics hardware and/or driver. Meshes will not render using Nanite."; Writer.DrawLine(FText::FromString(NaniteError)); } if (bNaniteEnabledButDisabledInProject) { static const FText Message = NSLOCTEXT("Renderer", "NaniteDisabledForProject", "Nanite is enabled but cannot render, because the project has Nanite disabled in an ini (r.Nanite.ProjectEnabled = 0)"); Writer.DrawLine(Message); } if (bNaniteDisabledButNoFallbackMeshes) { static const FText Message = NSLOCTEXT("Renderer", "NaniteDisabledButNoFallbackMeshes", "Nanite is disabled but fallback meshes were stripped during cooking for this platform due to project settings. Meshes might not render correctly."); Writer.DrawLine(Message); } if (bShowDemotedLocalMemoryWarning) { FString String = FString::Printf(TEXT("Video memory has been exhausted (%.3f MB over budget). Expect extremely poor performance."), float(GDemotedLocalMemorySize) / 1048576.0f); Writer.DrawLine(FText::FromString(String)); } if (bShowAmbientCubemapMipGenSettingsWarning) { static const FText Message = NSLOCTEXT("Renderer", "AmbientCubemapMipGenSettings", "Ambient cubemaps should use 'Angular' Mip Gen Settings."); Writer.DrawLine(Message); } if (bContactShadowIntensityCvarUsed) { static const FText Message = NSLOCTEXT("Renderer", "ContactShadowsIntensityCvar", "r.ContactShadows.NonShadowCastingIntensity is set but ignored. Use setting on the Light Component instead."); Writer.DrawLine(Message); } if (bLocalFogVolumeInSceneButProjectDisabled) { static const FText Message = NSLOCTEXT("Renderer", "LocalFogVolumeDisabled", "There are Local Fog Volumes in the scene, but your project does not support rendering them. This can be enabled from the project settings panel (r.SupportLocalFogVolumes)."); Writer.DrawLine(Message); } #if !UE_BUILD_SHIPPING if (bStereoView) { const TCHAR* SecondaryOrInstanced = bIsInstancedStereo || bIsMobileMultiViewEnabled ? TEXT("Instanced") : TEXT("Secondary"); FString ViewIdString = FString::Printf(TEXT("StereoView: %s"), bPrimaryStereoView ? TEXT("Primary") : SecondaryOrInstanced); Writer.DrawLine(FText::FromString(ViewIdString)); // Display information (in the primary view only) about the particular method used if (bPrimaryStereoView) { const TCHAR* Technique = TEXT("Splitscreen-like"); if (bIsInstancedStereo) { Technique = TEXT("Instanced-Stereo"); } else if (bIsMobileMultiViewEnabled) { Technique = TEXT("Multi-view (mobile)"); } FString TechniqueString = FString::Printf(TEXT("Stereo rendering method: %s"), Technique); Writer.DrawLine(FText::FromString(TechniqueString)); } } #endif #if WITH_EDITOR FSkyLightSceneProxy* SkyLight = Scene->SkyLight; if (bShowWaitingSkylight && SkyLight) { const FLinearColor OrangeColor = FColor::Orange; FString String = "Sky Light waiting on "; bool bAddComma = false; if (SkyLight->bCubemapSkyLightWaitingForCubeMapTexture) { String += TEXT("CubeMap"); bAddComma = true; } if (SkyLight->bCaptureSkyLightWaitingForShaders) { String += bAddComma ? TEXT(", ") : TEXT(""); String += TEXT("Shaders"); bAddComma = true; } if (SkyLight->bCaptureSkyLightWaitingForMeshesOrTextures) { String += bAddComma ? TEXT(", ") : TEXT(""); String += TEXT("Meshes, Textures"); } String += TEXT(" for final capture."); Writer.DrawLine(FText::FromString(String), 10, OrangeColor); } #endif OnGetOnScreenMessages.Broadcast(Writer); })
4883           Если (bFxDebugDraw)
4885             Вызывает FXInterface->DrawDebug_RenderThread(GraphBuilder, (const FSceneView&)View, Output)
4895 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
4897   Объявляет — const FViewInfo& View = Views[ViewIndex];
4898   Вызывает INC_DWORD_STAT_BY(STAT_VisibleStaticMeshElements, View.NumVisibleStaticMeshElements)
4899   Вызывает INC_DWORD_STAT_BY(STAT_VisibleDynamicPrimitives, View.NumVisibleDynamicPrimitives)
4901   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
4903     Объявляет — FSceneViewState* ViewState = (FSceneViewState*)View.State;
4904     Если (ViewState)
4907       Если (ViewState->bIsFreezing)
4909         Записывает в ViewState->bIsFreezing значение false
4910         Записывает в ViewState->bIsFrozen значение true
4911         Записывает в ViewState->bIsFrozenViewMatricesCached значение true
4912         Записывает в ViewState->CachedViewMatrices значение View.ViewMatrices
4916       Если (bHasRequestedToggleFreeze)
4919         Записывает в ViewState->bIsFreezing значение !ViewState->bIsFrozen
4920         Записывает в ViewState->bIsFrozen значение false
4921         Записывает в ViewState->bIsFrozenViewMatricesCached значение false
4922         Вызывает ViewState->FrozenPrimitives.Empty()
4928 Ветка препроцессора — #if SUPPORTS_VISUALIZE_TEXTURE
4930   Записывает в bHasRequestedToggleFreeze значение false
4932   Если (ViewFamily.EngineShowFlags.OnScreenDebug && ViewFamilyTexture)
4934     Цикл — for(int32 ViewIndex = 0;ViewIndex < Views.Num();ViewIndex++)
4936       Объявляет — const FViewInfo& View = Views[ViewIndex];
4938       Если (!View.IsPerspectiveProjection())
4940         Переходит к следующей итерации — continue;
4943       Объявляет — const FScreenPassRenderTarget Output(ViewFamilyTexture, View.UnconstrainedViewRect, ERenderTargetLoadAction::ELoad);
4945       Вызывает FVisualizeTexturePresent::PresentContent(GraphBuilder, View, Output)
4951 Вызывает SCOPE_CYCLE_COUNTER(STAT_FDeferredShadingSceneRenderer_ViewExtensionPostRenderView)
4952 Цикл — for(int32 ViewExt = 0; ViewExt < ViewFamily.ViewExtensions.Num(); ++ViewExt)
4954   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "ViewFamilyExtension(%d)", ViewExt)
4955   Объявляет — ISceneViewExtension& ViewExtension = *ViewFamily.ViewExtensions[ViewExt];
4956   Вызывает ViewExtension.PostRenderViewFamily_RenderThread(GraphBuilder, ViewFamily)
4958   Цикл — for(int32 ViewIndex = 0; ViewIndex < ViewFamily.Views.Num(); ++ViewIndex)
4960     Вызывает RDG_EVENT_SCOPE(GraphBuilder, "ViewExtension(%d)", ViewIndex)
4961     Вызывает ViewExtension.PostRenderView_RenderThread(GraphBuilder, Views[ViewIndex])
4966 Вызывает GraphBuilder.AddPostExecuteCallback([this] { if (GDumpMeshDrawCommandMemoryStats) { GDumpMeshDrawCommandMemoryStats = 0; Scene->DumpMeshDrawCommandMemoryStats(); } })
4975 Ветка препроцессора — #if RHI_RAYTRACING
4976   Вызывает GraphBuilder.AddPostExecuteCallback([this] { Scene->RayTracingScene.Reset();; })
4983 Объявляет — FGraphEventArray TasksToWait;
4985 Перебор — for (FParallelMeshDrawCommandPass* DispatchedShadowDepthPass : DispatchedShadowDepthPasses)
4987   Если (FGraphEventRef Event = DispatchedShadowDepthPass->AcquireTaskEvent())
4989     Вызывает TasksToWait.Emplace(MoveTemp(Event))
4993 Перебор — for (const FViewInfo* View : AllViews)
4995   Перебор — for (FParallelMeshDrawCommandPass* Pass : View->ParallelMeshDrawCommandPasses)
4997     Если (Pass)
4999       Если (FGraphEventRef Event = Pass->AcquireTaskEvent())
5001         Вызывает TasksToWait.Emplace(MoveTemp(Event))
5007 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(TasksToWait, ENamedThreads::GetRenderThread_Local())
```

<a id="sym-1542135"></a>

## FSceneRenderer::OnRenderFinish::__anon7f4b3a850c02

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4653 · function

```
FSceneRenderer::OnRenderFinish::__anon7f4b3a850c02(FCanvas& Canvas)
```

Лямбда AST с фрагментами · строки 4653–4882

```
4644 Захват лямбды — [this, &View, SkinCache, bGPUSkinCacheVisualzationMode, ViewState, bLocked, bShowPrecomputedVisibilityWarning, bShowDemotedLocalMemoryWarning, bShowGlobalClipPlaneWarning, bShowDFAODisabledWarning, bShowDFDisabledWarning, bIsFrozen, bShowSkylightWarning, bShowPointLightWarning, bShowShadowedLightOverflowWarning, bShowMobileLowQualityLightmapWarning, bShowMobileDynamicCSMWarning, bMobileMissingSkyMaterial, bSingleLayerWaterWarning, bLightFunctionAtlasOutOfSlotWarning, bShowNoSkyAtmosphereComponentWarning, bFxDebugDraw, FXInterface, bShowLocalExposureDisabledWarning, bNaniteEnabledButNoAtomics, bNaniteEnabledButDisabledInProject, bNaniteDisabledButNoFallbackMeshes, bRealTimeSkyCaptureButNothingToCapture, bShowWaitingSkylight, bShowAmbientCubemapMipGenSettingsWarning, bLocalFogVolumeInSceneButProjectDisabled, bLumenHasWarnings, bMegaLightsHasWarning, bEyeAdaptationHasWarning, bStereoView, bPrimaryStereoView, bIsInstancedStereo, bIsMobileMultiViewEnabled, bContactShadowIntensityCvarUsed, bExpenssiveSkyLightRealTimeCaptureWithCloud]
4655 Объявляет — FScreenMessageWriter Writer(Canvas, 130);
4657 Если (bIsFrozen)
4659   Объявляет — static const FText StateText = NSLOCTEXT("SceneRendering", "RenderingFrozen", "Rendering frozen...");
4660   Вызывает Writer.DrawLine(StateText, 10, FLinearColor(0.8f, 1.0f, 0.2f, 1.0f))
4662 Если (bShowPrecomputedVisibilityWarning)
4664   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "NoPrecomputedVisibility", "NO PRECOMPUTED VISIBILITY");
4665   Вызывает Writer.DrawLine(Message)
4667 Если (bShowGlobalClipPlaneWarning)
4669   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "NoGlobalClipPlane", "PLANAR REFLECTION REQUIRES GLOBAL CLIP PLANE PROJECT SETTING ENABLED TO WORK PROPERLY");
4670   Вызывает Writer.DrawLine(Message)
4672 Если (bShowDFAODisabledWarning)
4674   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "DFAODisabled", "Distance Field AO is disabled through scalability");
4675   Вызывает Writer.DrawLine(Message)
4677 Если (bShowDFDisabledWarning)
4679   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "DFDisabled", "Mesh distance fields generation is disabled by project settings, cannot visualize DFAO, mesh or global distance field.");
4680   Вызывает Writer.DrawLine(Message)
4683 Если (bShowNoSkyAtmosphereComponentWarning)
4685   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "SkyAtmosphere", "There is no SkyAtmosphere component to visualize.");
4686   Вызывает Writer.DrawLine(Message)
4688 Если (bShowSkylightWarning)
4690   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "SkylightNotSuppported", "PROJECT DOES NOT SUPPORT STATIONARY SKYLIGHT: ");
4691   Вызывает Writer.DrawLine(Message)
4693 Если (bExpenssiveSkyLightRealTimeCaptureWithCloud)
4696   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "SkylightResolutionTooHigh", "The sky light resolution is too high for 6 faces captured per frame with volumetric cloud tracing (done at face resolution).\n\
																							It could take a long time and cause a GPU TDR or crash on older GPUs.\n\
																							Please reduce the sky light resolution to less than 512 or the r.SkyLight.RealTimeReflectionCapture.TimeSlice.SkyCloudCubeFacePerFrame to less than 6.\n\
																							You may use r.SkyLight.RealTimeReflectionCapture.DisableExpenssiveCaptureMessage 1 to disable that message.");
4700   Вызывает Writer.DrawLine(Message)
4702 Если (bRealTimeSkyCaptureButNothingToCapture)
4704   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "SkylightRequiresSkyAtmosphere", "A sky light with real-time capture enable is in the scene. It requires at least a SkyAtmosphere component, A volumetricCloud component or a mesh with a material tagged as IsSky. Otherwise it will be black");
4705   Вызывает Writer.DrawLine(Message)
4707 Если (bShowPointLightWarning)
4709   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "PointLight", "A shadow casting point light is present but the project does not support whole scene point light shadows");
4710   Вызывает Writer.DrawLine(Message)
4712 Если (bShowShadowedLightOverflowWarning)
4714   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "ShadowedLightOverflow", "TOO MANY OVERLAPPING SHADOWED MOVABLE LIGHTS, SHADOW CASTING DISABLED: ");
4715   Вызывает Writer.DrawLine(Message)
4717   Перебор — for (const FString& LightName : Scene->OverflowingDynamicShadowedLights)
4719     Вызывает Writer.DrawLine(FText::FromString(LightName))
4722 Если (bShowMobileLowQualityLightmapWarning)
4724   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "MobileLQLightmap", "MOBILE PROJECTS SUPPORTING STATIC LIGHTING MUST HAVE LQ LIGHTMAPS ENABLED");
4725   Вызывает Writer.DrawLine(Message)
4727 Если (bShowMobileDynamicCSMWarning)
4729   Объявляет — static const FText Message = (!FReadOnlyCVARCache::MobileEnableStaticAndCSMShadowReceivers()) ? NSLOCTEXT("Renderer", "MobileDynamicCSM", "PROJECT HAS MOBILE CSM SHADOWS FROM STATIONARY DIRECTIONAL LIGHTS DISABLED") : NSLOCTEXT("Renderer", "MobileDynamicCSMDistFieldShadows", "MOBILE CSM+STATIC REQUIRES DISTANCE FIELD SHADOWS ENABLED FOR PROJECT");
4732   Вызывает Writer.DrawLine(Message)
4735 Если (bMobileMissingSkyMaterial)
4737   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "MobileMissingSkyMaterial", "On mobile the SkyAtmosphere component needs a mesh with a material tagged as IsSky and using the SkyAtmosphere nodes to visualize the Atmosphere.");
4738   Вызывает Writer.DrawLine(Message)
4741 Если (bGPUSkinCacheVisualzationMode)
4743   Вызывает SkinCache->DrawVisualizationInfoText(View.CurrentGPUSkinCacheVisualizationMode, Writer)
4746 Если (bShowLocalExposureDisabledWarning)
4748   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "LocalExposureDisabled", "Local Exposure is disabled.");
4749   Вызывает Writer.DrawLine(Message)
4752 Если (bLocked)
4754   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "ViewLocked", "VIEW LOCKED");
4755   Вызывает Writer.DrawLine(Message, 10, FLinearColor(0.8f, 1.0f, 0.2f, 1.0f))
4758 Если (bSingleLayerWaterWarning)
4760   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "SingleLayerWater", "r.Water.SingleLayer rendering is disabled with a view containing mesh(es) using water material. Meshes are not visible.");
4761   Вызывает Writer.DrawLine(Message)
4764 Если (bLightFunctionAtlasOutOfSlotWarning)
4766   Вызывает Writer.DrawLine(FText::FromString(LightFunctionAtlas.GetOutOfSlotWarningMessage()))
4769 Если (bLumenHasWarnings)
4771   Вызывает Lumen::WriteWarnings(Scene, ViewFamily.EngineShowFlags, Views, &Writer)
4774 Если (bMegaLightsHasWarning)
4776   Вызывает MegaLights::WriteWarnings(View, Writer)
4779 Если (bEyeAdaptationHasWarning)
4781   Вызывает EyeAdaptation::WriteWarnings(Scene, View, &Writer)
4784 Если (bNaniteEnabledButNoAtomics)
4786   Объявляет — FString NaniteError = "Nanite is used in the scene but not supported by your graphics hardware and/or driver. Meshes will not render using Nanite.";
4787   Вызывает Writer.DrawLine(FText::FromString(NaniteError))
4790 Если (bNaniteEnabledButDisabledInProject)
4792   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "NaniteDisabledForProject", "Nanite is enabled but cannot render, because the project has Nanite disabled in an ini (r.Nanite.ProjectEnabled = 0)");
4793   Вызывает Writer.DrawLine(Message)
4796 Если (bNaniteDisabledButNoFallbackMeshes)
4798   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "NaniteDisabledButNoFallbackMeshes", "Nanite is disabled but fallback meshes were stripped during cooking for this platform due to project settings. Meshes might not render correctly.");
4799   Вызывает Writer.DrawLine(Message)
4802 Если (bShowDemotedLocalMemoryWarning)
4804   Объявляет — FString String = FString::Printf(TEXT("Video memory has been exhausted (%.3f MB over budget). Expect extremely poor performance."), float(GDemotedLocalMemorySize) / 1048576.0f);
4805   Вызывает Writer.DrawLine(FText::FromString(String))
4808 Если (bShowAmbientCubemapMipGenSettingsWarning)
4810   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "AmbientCubemapMipGenSettings", "Ambient cubemaps should use 'Angular' Mip Gen Settings.");
4811   Вызывает Writer.DrawLine(Message)
4814 Если (bContactShadowIntensityCvarUsed)
4816   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "ContactShadowsIntensityCvar", "r.ContactShadows.NonShadowCastingIntensity is set but ignored. Use setting on the Light Component instead.");
4817   Вызывает Writer.DrawLine(Message)
4820 Если (bLocalFogVolumeInSceneButProjectDisabled)
4822   Объявляет — static const FText Message = NSLOCTEXT("Renderer", "LocalFogVolumeDisabled", "There are Local Fog Volumes in the scene, but your project does not support rendering them. This can be enabled from the project settings panel (r.SupportLocalFogVolumes).");
4823   Вызывает Writer.DrawLine(Message)
4826 Ветка препроцессора — #if !UE_BUILD_SHIPPING
4827   Если (bStereoView)
4829     Объявляет — const TCHAR* SecondaryOrInstanced = bIsInstancedStereo || bIsMobileMultiViewEnabled ? TEXT("Instanced") : TEXT("Secondary");
4830     Объявляет — FString ViewIdString = FString::Printf(TEXT("StereoView: %s"), bPrimaryStereoView ? TEXT("Primary") : SecondaryOrInstanced);
4831     Вызывает Writer.DrawLine(FText::FromString(ViewIdString))
4834     Если (bPrimaryStereoView)
4836       Объявляет — const TCHAR* Technique = TEXT("Splitscreen-like");
4838       Если (bIsInstancedStereo)
4840         Записывает в Technique значение TEXT("Instanced-Stereo")
4842       Иначе
4842         Если (bIsMobileMultiViewEnabled)
4844           Записывает в Technique значение TEXT("Multi-view (mobile)")
4847       Объявляет — FString TechniqueString = FString::Printf(TEXT("Stereo rendering method: %s"), Technique);
4848       Вызывает Writer.DrawLine(FText::FromString(TechniqueString))
4853 Ветка препроцессора — #if WITH_EDITOR
4854   Объявляет — FSkyLightSceneProxy* SkyLight = Scene->SkyLight;
4855   Если (bShowWaitingSkylight && SkyLight)
4857     Объявляет — const FLinearColor OrangeColor = FColor::Orange;
4859     Объявляет — FString String = "Sky Light waiting on ";
4860     Объявляет — bool bAddComma = false;
4861     Если (SkyLight->bCubemapSkyLightWaitingForCubeMapTexture)
4863       Обновляет String операцией += с TEXT("CubeMap")
4864       Записывает в bAddComma значение true
4866     Если (SkyLight->bCaptureSkyLightWaitingForShaders)
4868       Обновляет String операцией += с bAddComma ? TEXT(", ") : TEXT("")
4869       Обновляет String операцией += с TEXT("Shaders")
4870       Записывает в bAddComma значение true
4872     Если (SkyLight->bCaptureSkyLightWaitingForMeshesOrTextures)
4874       Обновляет String операцией += с bAddComma ? TEXT(", ") : TEXT("")
4875       Обновляет String операцией += с TEXT("Meshes, Textures")
4877     Обновляет String операцией += с TEXT(" for final capture.")
4878     Вызывает Writer.DrawLine(FText::FromString(String), 10, OrangeColor)
4881 Вызывает OnGetOnScreenMessages.Broadcast(Writer)
```

<a id="sym-1542136"></a>

## FSceneRenderer::OnRenderFinish::__anon7f4b3a850d02

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4967 · function

```
FSceneRenderer::OnRenderFinish::__anon7f4b3a850d02
```

Лямбда AST · строки 4967–4973

```
4966 Захват лямбды — [this]
4968 Если (GDumpMeshDrawCommandMemoryStats)
4970   Записывает в GDumpMeshDrawCommandMemoryStats значение 0
4971   Вызывает Scene->DumpMeshDrawCommandMemoryStats()
```

<a id="sym-1542137"></a>

## FSceneRenderer::OnRenderFinish::__anon7f4b3a850e02

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 4977 · function

```
FSceneRenderer::OnRenderFinish::__anon7f4b3a850e02
```

Лямбда AST · строки 4977–4979

```
4976 Захват лямбды — [this]
4978 Вызывает Scene->RayTracingScene.Reset()
4978 Операция — ;
```

<a id="sym-1542138"></a>

## FSceneRenderer::SetupMeshPass

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5010 · function

```
void FSceneRenderer::SetupMeshPass(FViewInfo & View,FExclusiveDepthStencil::Type BasePassDepthStencilAccess,FViewCommands & ViewCommands,FInstanceCullingManager & InstanceCullingManager)
```

AST · строки 5010–5103

```
5012 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneRenderer::SetupMeshPass)
5014 Объявляет — const EShadingPath ShadingPath = GetFeatureLevelShadingPath(Scene->GetFeatureLevel());
5015 Объявляет — FSceneCullingRenderer* SceneCullingRenderer = GetSceneExtensionsRenderers().GetRendererPtr<FSceneCullingRenderer>();
5017 Цикл — for (int32 PassIndex = 0; PassIndex < EMeshPass::Num; PassIndex++)
5019   Объявляет — const EMeshPass::Type PassType = (EMeshPass::Type)PassIndex;
5021   Если ((FPassProcessorManager::GetPassFlags(ShadingPath, PassType) & EMeshPassFlags::MainView) != EMeshPassFlags::None)
5024     Если (ShadingPath == EShadingPath::Mobile && (PassType == EMeshPass::BasePass || PassType == EMeshPass::MobileBasePassCSM))
5026       Переходит к следующей итерации — continue;
5029     Если (ViewFamily.UseDebugViewPS() && ShadingPath == EShadingPath::Deferred)
5031       Выбор ветви — switch (PassType)
5033         Ветка EMeshPass::DepthPass
5034         Ветка EMeshPass::CustomDepth
5035         Ветка EMeshPass::DebugViewMode
5036         Ветка препроцессора — #if WITH_EDITOR
5037           Ветка EMeshPass::HitProxy
5038           Ветка EMeshPass::HitProxyOpaqueOnly
5039           Ветка EMeshPass::EditorSelection
5040           Ветка EMeshPass::EditorLevelInstance
5042         Выходит из ближайшего цикла или switch — break;
5043         Ветка default
5044           Переходит к следующей итерации — continue;
5048     Если (ViewCommands.MeshCommands[PassIndex].IsEmpty() && View.NumVisibleDynamicMeshElements[PassType] == 0 && ViewCommands.NumDynamicMeshCommandBuildRequestElements[PassType] == 0)
5050       Переходит к следующей итерации — continue;
5053     Объявляет — FMeshPassProcessor* MeshPassProcessor = FPassProcessorManager::CreateMeshPassProcessor(ShadingPath, PassType, Scene->GetFeatureLevel(), Scene, &View, nullptr);
5055     Объявляет — FParallelMeshDrawCommandPass& Pass = *View.CreateMeshPass(PassType);
5057     Если (ShouldDumpMeshDrawCommandInstancingStats())
5059       Вызывает Pass.SetDumpInstancingStats(GetMeshPassName(PassType))
5062     Объявляет — TArray<int32, TInlineAllocator<2> > ViewIds;
5063     Вызывает ViewIds.Add(View.SceneRendererPrimaryViewId)
5065     Объявляет — const bool bIsMainViewPass = (FPassProcessorManager::GetPassFlags(ShadingPath, PassType) & EMeshPassFlags::MainView) != EMeshPassFlags::None;
5067     Объявляет — EInstanceCullingMode InstanceCullingMode = bIsMainViewPass && View.IsInstancedStereo() ? EInstanceCullingMode::Stereo : EInstanceCullingMode::Normal;
5068     Если (InstanceCullingMode == EInstanceCullingMode::Stereo)
5070       Вызывает check(View.GetInstancedView() != nullptr)
5071       Вызывает ViewIds.Add(View.GetInstancedView()->SceneRendererPrimaryViewId)
5074     Объявляет — EInstanceCullingFlags CullingFlags = EInstanceCullingFlags::None;
5076     Ветка препроцессора — #if WITH_EDITOR
5077       Если (PassType == EMeshPass::EditorSelection)
5079         Обновляет CullingFlags операцией |= с EInstanceCullingFlags::DrawOnlySelected
5084     Объявляет — const bool bAllowInstanceOcclusionCulling = PassType != EMeshPass::CustomDepth;
5086     Объявляет — FSceneCullingRendererHierarchicalCullingQuery* HierarchicalCullingQuery = SceneCullingRenderer ? SceneCullingRenderer->GetPrimaryViewHierarchicalCullingQuery(View.SceneRendererPrimaryViewId) : nullptr;
5087     Вызывает Pass.DispatchPassSetup( Scene, View, FInstanceCullingContext(GetMeshPassName(PassType), ShaderPlatform, &InstanceCullingManager, ViewIds, bAllowInstanceOcclusionCulling ? View.PrevViewInfo.HZB : nullptr, InstanceCullingMode, CullingFlags, EBatchProcessingMode::UnCulled, HierarchicalCullingQuery), PassType, BasePassDepthStencilAccess, MeshPassProcessor, View.DynamicMeshElements, &View.DynamicMeshElementsPassRelevance, View.NumVisibleDynamicMeshElements[PassType], ViewCommands.DynamicMeshCommandBuildRequests[PassType], ViewCommands.DynamicMeshCommandBuildFlags[PassType], ViewCommands.NumDynamicMeshCommandBuildRequestElements[PassType], ViewCommands.MeshCommands[PassIndex])
```

<a id="sym-1542139"></a>

## FSceneRenderer::ShouldCompositeEditorPrimitives

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5105 · function

```
bool FSceneRenderer::ShouldCompositeEditorPrimitives(const FViewInfo & View)
```

AST · строки 5105–5136

```
5107 Объявляет — const FEngineShowFlags& ShowFlags = View.Family->EngineShowFlags;
5108 Если ((ShowFlags.VisualizeHDR && !ShowFlags.Wireframe) || // VisualizeHDR is skipped with in Wireframe mode. ShowFlags.VisualizeSkyLightIlluminance || ShowFlags.VisualizePostProcessStack || View.Family->UseDebugViewPS())
5113   Возвращает false
5116 Если (ShowFlags.Wireframe || ShowFlags.MeshEdges)
5119   Возвращает true
5121 Иначе
5121   Если (ShowFlags.CompositeEditorPrimitives)
5124     Если (View.ViewMeshElements.Num() || View.TopViewMeshElements.Num() || View.BatchedViewElements.HasPrimsToDraw() || View.TopBatchedViewElements.HasPrimsToDraw() || View.NumVisibleDynamicEditorPrimitives > 0 || IsMobileColorsRGB())
5131       Возвращает true
5135 Возвращает false
```

<a id="sym-1542140"></a>

## FSceneRenderer::UpdatePrimitiveIndirectLightingCacheBuffers

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5138 · function

```
void FSceneRenderer::UpdatePrimitiveIndirectLightingCacheBuffers(FRHICommandListBase & RHICmdList)
```

AST · строки 5138–5181

```
5141 Объявляет — FSceneBitArray UpdatedPrimitiveMap;
5142 Вызывает UpdatedPrimitiveMap.Init(false, Scene->Primitives.Num())
5144 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
5146   Объявляет — FViewInfo& View = Views[ViewIndex];
5148   Цикл — for (int32 Index = 0; Index < View.DirtyIndirectLightingCacheBufferPrimitives.Num(); ++Index)
5150     Объявляет — FPrimitiveSceneInfo* PrimitiveSceneInfo = View.DirtyIndirectLightingCacheBufferPrimitives[Index];
5152     Объявляет — FBitReference bInserted = UpdatedPrimitiveMap[PrimitiveSceneInfo->GetIndex()];
5153     Если (!bInserted)
5155       Вызывает PrimitiveSceneInfo->UpdateIndirectLightingCacheBuffer(RHICmdList)
5156       Записывает в bInserted значение true
5158     Иначе
5161       Записывает в View.DirtyIndirectLightingCacheBufferPrimitives[Index] значение nullptr
5166 Объявляет — const uint32 CurrentSceneFrameNumber = Scene->GetFrameNumber();
5169 Если (CurrentSceneFrameNumber % 10 == 0)
5171   Цикл — for (TMap<FVector, FVolumetricLightmapInterpolation>::TIterator It(Scene->VolumetricLightmapSceneData.CPUInterpolationCache); It; ++It)
5173     Объявляет — FVolumetricLightmapInterpolation& Interpolation = It.Value();
5175     Если (Interpolation.LastUsedSceneFrameNumber < CurrentSceneFrameNumber - 100)
5177       Вызывает It.RemoveCurrent()
```

<a id="sym-1542141"></a>

## GetSceneUniformBufferRef

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5187 · function

```
TRDGUniformBufferRef<FSceneUniformParameters> GetSceneUniformBufferRef(FRDGBuilder & GraphBuilder,const FSceneView & View)
```

AST · строки 5187–5191

```
5189 Объявляет — ISceneRenderer* SceneRender = View.Family ? View.Family->GetSceneRenderer() : nullptr;
5190 Возвращает SceneRender ? SceneRender->GetSceneUniformBufferRef(GraphBuilder) : nullptr
```

<a id="sym-1542142"></a>

## FSceneRenderer::GetShadowInvalidatingInstancesInterface

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5193 · function

```
UE::Renderer::Private::IShadowInvalidatingInstances * FSceneRenderer::GetShadowInvalidatingInstancesInterface(const FSceneView * SceneView)
```

AST · строки 5193–5201

```
5195 Вызывает checkf(IsInRenderingThread(), TEXT("Accessing the ShadowInvalidatingInstancesInterface should only be allowed from the rendering thread!"))
5196 Если (FShadowSceneRenderer* ShadowSceneRenderer = GetSceneExtensionsRenderers().GetRendererPtr<FShadowSceneRenderer>())
5198   Возвращает ShadowSceneRenderer->GetInvalidatingInstancesInterface(SceneView)
5200 Возвращает nullptr
```

<a id="sym-1542143"></a>

## ResetAndShrinkModifiedBounds

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5203 · function

```
void ResetAndShrinkModifiedBounds(TArray<FBox> & Bounds)
```

AST · строки 5203–5213

```
5205 Объявляет — const int32 MaxAllocatedSize = FMath::RoundUpToPowerOfTwo(FMath::Max<uint32>(DistanceField::MinPrimitiveModifiedBoundsAllocation, Bounds.Num()));
5207 Если (Bounds.Max() > MaxAllocatedSize)
5209   Вызывает Bounds.Empty(MaxAllocatedSize)
5212 Вызывает Bounds.Reset()
```

<a id="sym-1542144"></a>

## RenderViewFamily_RenderThread

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5215 · function

```
void RenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneRenderer * Renderer,const FSceneRenderUpdateInputs * SceneUpdateInputs)
```

AST · строки 5215–5233

```
5217 Объявляет — FSceneViewFamily& ViewFamily = Renderer->ViewFamily;
5219 Вызывает LLM_SCOPE(ELLMTag::SceneRender)
5220 Вызывает SCOPE_CYCLE_COUNTER(STAT_TotalSceneRenderingTime)
5221 Вызывает SCOPED_NAMED_EVENT_TCHAR_CONDITIONAL(*ViewFamily.ProfileDescription, FColor::Red, !ViewFamily.ProfileDescription.IsEmpty())
5223 Если (ViewFamily.EngineShowFlags.HitProxies)
5225   Вызывает Renderer->RenderHitProxies(GraphBuilder, SceneUpdateInputs)
5227 Иначе
5229   Вызывает Renderer->Render(GraphBuilder, SceneUpdateInputs)
5232 Вызывает Renderer->FlushCrossGPUFences(GraphBuilder)
```

<a id="sym-1542145"></a>

## CleanupViewFamilies_RenderThread

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5235 · function

```
void CleanupViewFamilies_RenderThread(FRHICommandListImmediate & RHICmdList,TConstArrayView<FSceneRenderer * > SceneRenderers)
```

AST · строки 5235–5323

```
5237 Вызывает LLM_SCOPE(ELLMTag::SceneRender)
5239 Объявляет — FScene* Scene = SceneRenderers[0]->Scene;
5241 Ветка препроцессора — #if MESH_DRAW_COMMAND_STATS
5242   Если (FMeshDrawCommandStatsManager* Instance = FMeshDrawCommandStatsManager::Get())
5244     Вызывает Instance->QueueCustomDrawIndirectArgsReadback(RHICmdList)
5249 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(PostRenderCleanUp)
5251 Если (IsHairStrandsEnabled(EHairStrandsShaderType::All, Scene->GetShaderPlatform()) && (SceneRenderers[0]->AllViews.Num() > 0))
5253   Объявляет — FHairStrandsBookmarkParameters Parameters;
5254   Вызывает CreateHairStrandsBookmarkParameters(Scene, SceneRenderers[0]->Views, SceneRenderers[0]->AllViews, Parameters, false /*bComputeVisibleInstances*/)
5255   Если (Parameters.HasInstances())
5257     Вызывает RunHairStrandsBookmark(EHairStrandsBookmark::ProcessEndOfFrame, Parameters)
5262 Цикл — for (int32 CacheType = 0; CacheType < UE_ARRAY_COUNT(Scene->DistanceFieldSceneData.PrimitiveModifiedBounds); CacheType++)
5264   Вызывает ResetAndShrinkModifiedBounds(Scene->DistanceFieldSceneData.PrimitiveModifiedBounds[CacheType])
5268 Объявляет — extern TSet<IPersistentViewUniformBufferExtension*> PersistentViewUniformBufferExtensions;
5270 Перебор — for (IPersistentViewUniformBufferExtension* Extension : PersistentViewUniformBufferExtensions)
5272   Вызывает Extension->EndFrame()
5276 Ветка препроцессора — #if RHI_RAYTRACING
5277   Вызывает Scene->RayTracingScene.EndFrame()
5278   Вызывает Scene->RayTracingSBT.EndFrame()
5279   Вызывает Nanite::GRayTracingManager.EndFrame()
5283 Вызывает SET_MEMORY_STAT(STAT_RenderingSceneMemory, Scene->GetSizeBytes())
5285 Объявляет — SIZE_T ViewStateMemory = 0;
5286 Перебор — for (FSceneRenderer* SceneRenderer : SceneRenderers)
5288   Перебор — for (FViewInfo& View : SceneRenderer->Views)
5290     Ветка препроцессора — #if WITH_EDITOR
5291       Если (View.ViewportFeedback)
5293         Вызывает View.ViewportFeedback->EndFrameRenderThread()
5298     Если (View.ViewState)
5300       Записывает в View.ViewState->PrevFrameViewInfo.bUsesGlobalDistanceField значение View.bUsesGlobalDistanceField
5302       Ветка препроцессора — #if STATS
5303         Обновляет ViewStateMemory операцией += с View.ViewState->GetSizeBytes()
5308 Вызывает SET_MEMORY_STAT(STAT_ViewStateMemory, ViewStateMemory)
5309 Вызывает SET_MEMORY_STAT(STAT_LightInteractionMemory, FLightPrimitiveInteraction::GetMemoryPoolSize())
5311 Ветка препроцессора — #if STATS
5312   Если (FPlatformProperties::SupportsWindowedMode() == false)
5315     Вызывает SET_CYCLE_COUNTER(STAT_TotalGPUFrameTime, RHIGetGPUFrameCycles())
5319 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5321   Вызывает FRendererOnScreenNotification::Get().Broadcast()
```

<a id="sym-1542146"></a>

## OnChangeCVarRequiringRecreateRenderState

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5325 · function

```
void OnChangeCVarRequiringRecreateRenderState(IConsoleVariable * Var)
```

AST · строки 5325–5329

```
5328 Объявляет — FGlobalComponentRecreateRenderStateContext Context;
```

<a id="sym-1542147"></a>

## FRendererModule::FRendererModule

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5331 · function

```
FRendererModule::FRendererModule()
```

AST · строки 5331–5340

```
5333 Объявляет — static auto EarlyZPassVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.EarlyZPass"));
5334 Вызывает EarlyZPassVar->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(&OnChangeCVarRequiringRecreateRenderState))
5336 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5337   Объявляет — void InitDebugViewModeInterface();
5338   Вызывает InitDebugViewModeInterface()
```

<a id="sym-1542148"></a>

## FRendererModule::CreateAndInitSingleView

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5342 · function

```
void FRendererModule::CreateAndInitSingleView(FRHICommandListImmediate & RHICmdList,class FSceneViewFamily * ViewFamily,const struct FSceneViewInitOptions * ViewInitOptions)
```

AST · строки 5342–5350

```
5345 Объявляет — FViewInfo* NewView = new FViewInfo(*ViewInitOptions);
5346 Вызывает ViewFamily->Views.Add(NewView)
5347 Объявляет — FViewInfo* View = (FViewInfo*)ViewFamily->Views[0];
5348 Записывает в View->ViewRect значение View->UnscaledViewRect
5349 Вызывает View->InitRHIResources()
```

<a id="sym-1542149"></a>

## FRendererModule::BeginRenderingViewFamily

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5354 · function

```
void FRendererModule::BeginRenderingViewFamily(FCanvas * Canvas,FSceneViewFamily * ViewFamily)
```

AST · строки 5354–5357

```
5356 Вызывает BeginRenderingViewFamilies(Canvas, MakeArrayView({ ViewFamily }))
```

<a id="sym-1542150"></a>

## FRendererModule::BeginRenderingViewFamilies

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5359 · function

```
void FRendererModule::BeginRenderingViewFamilies(FCanvas * Canvas,TConstArrayView<FSceneViewFamily * > ViewFamilies)
```

AST · строки 5359–5546

```
5361 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BeginRenderingViewFamily)
5362 Вызывает check(Canvas)
5363 Перебор — for (FSceneViewFamily* ViewFamily : ViewFamilies)
5365   Вызывает check(ViewFamily)
5366   Вызывает check(ViewFamily->Scene == ViewFamilies[0]->Scene)
5369 Объявляет — UWorld* World = nullptr;
5371 Объявляет — FScene* const Scene = ViewFamilies[0]->Scene ? ViewFamilies[0]->Scene->GetRenderScene() : nullptr;
5372 Если (Scene)
5374   Записывает в World значение Scene->GetWorld()
5375   Если (World)
5377     Вызывает UE::Stats::FThreadIdleStats::BeginCriticalPath()
5380     Вызывает World->SendAllEndOfFrameUpdates()
5382     Вызывает UE::Stats::FThreadIdleStats::EndCriticalPath()
5384     Вызывает GetNaniteVisualizationData().Pick(World)
5386     Ветка препроцессора — #if WITH_STATE_STREAM
5387       Вызывает ENQUEUE_RENDER_COMMAND(UpdateStateStream)([StateStreamManager = static_cast<FStateStreamManagerImpl*>(World->GetStateStreamManager()), RealTimeSeconds = World->RealTimeSeconds] (FRHICommandListImmediate&) { StateStreamManager->Render_Update(RealTimeSeconds); StateStreamManager->Render_GarbageCollect(true); })
5396 Вызывает ENQUEUE_RENDER_COMMAND(SetRtWaitCriticalPath)( [](FRHICommandList& RHICmdList) { // Rendering is up and running now, so waits are considered part of the RT critical path UE::Stats::FThreadIdleStats::BeginCriticalPath(); })
5403 Объявляет — FUniformExpressionCacheAsyncUpdateScope AsyncUpdateScope;
5405 Вызывает ENQUEUE_RENDER_COMMAND(UpdateFastVRamConfig)( [](FRHICommandList& RHICmdList) { GFastVRamConfig.Update(); })
5411 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
5414 Вызывает Canvas->Flush_GameThread()
5416 Если (Scene)
5419   Если (ViewFamilies[0]->bIsFirstViewInMultipleViewFamily)
5421     Вызывает Scene->IncrementFrameNumber()
5423   Перебор — for (FSceneViewFamily* ViewFamily : ViewFamilies)
5425     Записывает в ViewFamily->FrameNumber значение Scene->GetFrameNumber()
5428 Иначе
5431   Перебор — for (FSceneViewFamily* ViewFamily : ViewFamilies)
5433     Записывает в ViewFamily->FrameNumber значение GFrameNumber
5438 Объявляет — const uint32 StreamingViewCount = IStreamingManager::Get().GetNumViews();
5439 Перебор — for (FSceneViewFamily* ViewFamily : ViewFamilies)
5441   Вызывает ViewFamily->StreamingViewOrigins.Empty(StreamingViewCount)
5442   Цикл — for (uint32 StreamingViewIndex = 0; StreamingViewIndex < StreamingViewCount; ++StreamingViewIndex)
5444     Вызывает ViewFamily->StreamingViewOrigins.Add(IStreamingManager::Get().GetViewInformation(StreamingViewIndex).ViewOrigin)
5448 Перебор — for (FSceneViewFamily* ViewFamily : ViewFamilies)
5450   Записывает в ViewFamily->FrameCounter значение GFrameCounter
5452   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5454     Объявляет — extern TSharedRef<ISceneViewExtension, ESPMode::ThreadSafe> GetRendererViewExtension();
5456     Вызывает ViewFamily->ViewExtensions.Add(GetRendererViewExtension())
5461   Вызывает check(ViewFamily->GetTemporalUpscalerInterface() == nullptr)
5462   Вызывает check(ViewFamily->GetPrimarySpatialUpscalerInterface() == nullptr)
5463   Вызывает check(ViewFamily->GetSecondarySpatialUpscalerInterface() == nullptr)
5464   Вызывает checkf(!(ViewFamily->GetTemporalUpscalerInterface() != nullptr && ViewFamily->GetPrimarySpatialUpscalerInterface() != nullptr), TEXT("Conflict setting up a third party primary spatial upscaler or temporal upscaler."))
5468 Если (Scene)
5471   Если (World)
5475     Вызывает World->SetMapNeedsLightingFullyRebuilt(Scene->NumUncachedStaticLightingInteractions, Scene->NumUnbuiltReflectionCaptures)
5478   Ветка препроцессора — #if CSV_PROFILER && !CSV_PROFILER_MINIMAL
5479     Вызывает ENQUEUE_RENDER_COMMAND(SetDrawSceneCommand_StartDelay)([DrawSceneEnqueue = FPlatformTime::Cycles64()] (FRHICommandListImmediate&) { const uint64 SceneRenderStart = FPlatformTime::Cycles64(); const float StartDelayMillisec = FPlatformTime::ToMilliseconds64(SceneRenderStart - DrawSceneEnqueue); CSV_CUSTOM_STAT_GLOBAL(DrawSceneCommand_StartDelay, StartDelayMillisec, ECsvCustomStatOp::Set); })
5487   Объявляет — FSceneRenderBuilder SceneRenderBuilder(Scene);
5490   Объявляет — bool bShowHitProxies = (Canvas->GetHitProxyConsumer() != nullptr);
5491   Если (!bShowHitProxies)
5493     Вызывает SceneCaptureUpdateDeferredCapturesInternal(Scene, ViewFamilies, SceneRenderBuilder)
5496   Объявляет — TArray<FSceneRenderer*, FConcurrentLinearArrayAllocator> SceneRenderers = SceneRenderBuilder.CreateLinkedSceneRenderers(ViewFamilies, Canvas->GetHitProxyConsumer());
5497   Вызывает SetupDebugViewModes(SceneRenderers)
5499   Если (!bShowHitProxies)
5501     Цикл — for (int32 ReflectionIndex = 0; ReflectionIndex < Scene->PlanarReflections_GameThread.Num(); ReflectionIndex++)
5503       Объявляет — UPlanarReflectionComponent* ReflectionComponent = Scene->PlanarReflections_GameThread[ReflectionIndex];
5504       Перебор — for (FSceneRenderer* SceneRenderer : SceneRenderers)
5506         Если (HasRayTracedOverlay(SceneRenderer->ViewFamily))
5508           Переходит к следующей итерации — continue;
5510         Вызывает Scene->UpdatePlanarReflectionContents(ReflectionComponent, *SceneRenderer, SceneRenderBuilder)
5515   Вызывает FSceneRenderer::PreallocateCrossGPUFences(SceneRenderers)
5518   Вызывает SceneRenderBuilder.FlushIfIncompatible(ViewFamilies[0]->EngineShowFlags)
5520   Перебор — for (FSceneRenderer* SceneRenderer : SceneRenderers)
5522     Вызывает SceneRenderer->ViewFamily.DisplayInternalsData.Setup(World)
5524     Вызывает SceneRenderBuilder.AddRenderer(SceneRenderer, bShowHitProxies ? TEXT("HitProxies") : TEXT("ViewFamilies"), [] (FRDGBuilder& GraphBuilder, const FSceneRenderFunctionInputs& Inputs) { RenderViewFamily_RenderThread(GraphBuilder, Inputs.Renderer, Inputs.SceneUpdateInputs); return true; })
5532   Вызывает SceneRenderBuilder.AddRenderCommand([SceneRenderers = MoveTemp(SceneRenderers)](FRHICommandListImmediate& RHICmdList) { CleanupViewFamilies_RenderThread(RHICmdList, SceneRenderers); })
5537   Вызывает SceneRenderBuilder.Execute()
5541   Если (GRenderThreadPollingOn)
5543     Вызывает FTaskGraphInterface::Get().WakeNamedThread(ENamedThreads::GetRenderThread())
```

<a id="sym-1542151"></a>

## FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a850f02

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5388 · function

```
FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a850f02(FRHICommandListImmediate&)
```

Лямбда AST · строки 5388–5391

```
5387 Захват лямбды — [StateStreamManager = static_cast<FStateStreamManagerImpl*>(World->GetStateStreamManager()), RealTimeSeconds = World->RealTimeSeconds]
5389 Вызывает StateStreamManager->Render_Update(RealTimeSeconds)
5390 Вызывает StateStreamManager->Render_GarbageCollect(true)
```

<a id="sym-1542152"></a>

## FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851002

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5398 · function

```
FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851002(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 5398–5401

```
5397 Захват лямбды — []
5400 Вызывает UE::Stats::FThreadIdleStats::BeginCriticalPath()
```

<a id="sym-1542153"></a>

## FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851102

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5407 · function

```
FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 5407–5409

```
5406 Захват лямбды — []
5408 Вызывает GFastVRamConfig.Update()
```

<a id="sym-1542154"></a>

## FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851202

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5480 · function

```
FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851202(FRHICommandListImmediate&)
```

Лямбда AST · строки 5480–5484

```
5479 Захват лямбды — [DrawSceneEnqueue = FPlatformTime::Cycles64()]
5481 Объявляет — const uint64 SceneRenderStart = FPlatformTime::Cycles64();
5482 Объявляет — const float StartDelayMillisec = FPlatformTime::ToMilliseconds64(SceneRenderStart - DrawSceneEnqueue);
5483 Вызывает CSV_CUSTOM_STAT_GLOBAL(DrawSceneCommand_StartDelay, StartDelayMillisec, ECsvCustomStatOp::Set)
```

<a id="sym-1542155"></a>

## FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851302

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5526 · function

```
FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851302(FRDGBuilder& GraphBuilder, const FSceneRenderFunctionInputs& Inputs)
```

Лямбда AST · строки 5526–5529

```
5525 Захват лямбды — []
5527 Вызывает RenderViewFamily_RenderThread(GraphBuilder, Inputs.Renderer, Inputs.SceneUpdateInputs)
5528 Возвращает true
```

<a id="sym-1542156"></a>

## FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851402

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5533 · function

```
FRendererModule::BeginRenderingViewFamilies::__anon7f4b3a851402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5533–5535

```
5532 Захват лямбды — [SceneRenderers = MoveTemp(SceneRenderers)]
5534 Вызывает CleanupViewFamilies_RenderThread(RHICmdList, SceneRenderers)
```

<a id="sym-1542157"></a>

## FRendererModule::PostRenderAllViewports

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5548 · function

```
void FRendererModule::PostRenderAllViewports()
```

AST · строки 5548–5563

```
5552 Операция — ++GFrameNumber
5554 Ветка препроцессора — #if RHI_RAYTRACING
5555   Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
5557   Вызывает ENQUEUE_RENDER_COMMAND(PostRenderAllViewports_RenderThread)( [](FRHICommandListImmediate& RHICmdList) { GRayTracingGeometryManager->Tick(RHICmdList); })
```

<a id="sym-1542158"></a>

## FRendererModule::PostRenderAllViewports::__anon7f4b3a851502

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5559 · function

```
FRendererModule::PostRenderAllViewports::__anon7f4b3a851502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5559–5561

```
5558 Захват лямбды — []
5560 Вызывает GRayTracingGeometryManager->Tick(RHICmdList)
```

<a id="sym-1542159"></a>

## FRendererModule::PerFrameCleanupIfSkipRenderer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5565 · function

```
void FRendererModule::PerFrameCleanupIfSkipRenderer()
```

AST · строки 5565–5578

```
5567 Объявляет — UE::RenderCommandPipe::FSyncScope SyncScope;
5570 Вызывает ENQUEUE_RENDER_COMMAND(CmdPerFrameCleanupIfSkipRenderer)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources); PipelineStateCache::FlushResources(); FSceneRenderBuilder::WaitForAsyncDeleteTask(); GPrimitiveIdVertexBufferPool.DiscardAll(); })
```

<a id="sym-1542160"></a>

## FRendererModule::PerFrameCleanupIfSkipRenderer::__anon7f4b3a851602

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5572 · function

```
FRendererModule::PerFrameCleanupIfSkipRenderer::__anon7f4b3a851602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5572–5577

```
5571 Захват лямбды — []
5573 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
5574 Вызывает PipelineStateCache::FlushResources()
5575 Вызывает FSceneRenderBuilder::WaitForAsyncDeleteTask()
5576 Вызывает GPrimitiveIdVertexBufferPool.DiscardAll()
```

<a id="sym-1542161"></a>

## FRendererModule::UpdateMapNeedsLightingFullyRebuiltState

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5580 · function

```
void FRendererModule::UpdateMapNeedsLightingFullyRebuiltState(UWorld * World)
```

AST · строки 5580–5583

```
5582 Вызывает World->SetMapNeedsLightingFullyRebuilt(World->Scene->GetRenderScene()->NumUncachedStaticLightingInteractions, World->Scene->GetRenderScene()->NumUnbuiltReflectionCaptures)
```

<a id="sym-1542162"></a>

## FRendererModule::DrawRectangle

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5585 · function

```
void FRendererModule::DrawRectangle(FRHICommandList & RHICmdList,float X,float Y,float SizeX,float SizeY,float U,float V,float SizeU,float SizeV,FIntPoint TargetSize,FIntPoint TextureSize,const TShaderRef<FShader> & VertexShader,EDrawRectangleFlags Flags)
```

AST · строки 5585–5602

```
5601 Вызывает ::DrawRectangle( RHICmdList, X, Y, SizeX, SizeY, U, V, SizeU, SizeV, TargetSize, TextureSize, VertexShader, Flags )
```

<a id="sym-1542163"></a>

## FRendererModule::RegisterPostOpaqueRenderDelegate

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5604 · function

```
FDelegateHandle FRendererModule::RegisterPostOpaqueRenderDelegate(const FPostOpaqueRenderDelegate & InPostOpaqueRenderDelegate)
```

Возвращает результат PostOpaqueRenderDelegate.Add с аргументами InPostOpaqueRenderDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5604–5607

```
5606 Возвращает PostOpaqueRenderDelegate.Add(InPostOpaqueRenderDelegate)
```

<a id="sym-1542164"></a>

## FRendererModule::RemovePostOpaqueRenderDelegate

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5609 · function

```
void FRendererModule::RemovePostOpaqueRenderDelegate(FDelegateHandle InPostOpaqueRenderDelegate)
```

Передаёт управление PostOpaqueRenderDelegate.Remove с аргументами InPostOpaqueRenderDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 5609–5612

```
5611 Вызывает PostOpaqueRenderDelegate.Remove(InPostOpaqueRenderDelegate)
```

<a id="sym-1542165"></a>

## FRendererModule::RegisterOverlayRenderDelegate

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5614 · function

```
FDelegateHandle FRendererModule::RegisterOverlayRenderDelegate(const FPostOpaqueRenderDelegate & InOverlayRenderDelegate)
```

Возвращает результат OverlayRenderDelegate.Add с аргументами InOverlayRenderDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5614–5617

```
5616 Возвращает OverlayRenderDelegate.Add(InOverlayRenderDelegate)
```

<a id="sym-1542166"></a>

## FRendererModule::RemoveOverlayRenderDelegate

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5619 · function

```
void FRendererModule::RemoveOverlayRenderDelegate(FDelegateHandle InOverlayRenderDelegate)
```

Передаёт управление OverlayRenderDelegate.Remove с аргументами InOverlayRenderDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 5619–5622

```
5621 Вызывает OverlayRenderDelegate.Remove(InOverlayRenderDelegate)
```

<a id="sym-1542167"></a>

## FRendererModule::RenderPostOpaqueExtensions

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5624 · function

```
void FRendererModule::RenderPostOpaqueExtensions(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,const FSceneTextures & SceneTextures)
```

AST · строки 5624–5661

```
5629 Если (PostOpaqueRenderDelegate.IsBound())
5631   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "PostOpaqueExtensions")
5633   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
5635     Объявляет — const FViewInfo& View = Views[ViewIndex];
5636     Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
5637     Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
5639     Вызывает check(IsInRenderingThread())
5640     Объявляет — FPostOpaqueRenderParameters RenderParameters;
5641     Записывает в RenderParameters.ViewMatrix значение View.ViewMatrices.GetWorldToView()
5642     Записывает в RenderParameters.ProjMatrix значение View.ViewMatrices.GetViewToClip()
5643     Записывает в RenderParameters.ColorTexture значение SceneTextures.Color.Target
5644     Записывает в RenderParameters.DepthTexture значение SceneTextures.Depth.Target
5645     Записывает в RenderParameters.NormalTexture значение SceneTextures.GBufferA
5646     Записывает в RenderParameters.VelocityTexture значение SceneTextures.Velocity
5647     Записывает в RenderParameters.SmallDepthTexture значение SceneTextures.SmallDepth
5648     Записывает в RenderParameters.ViewUniformBuffer значение View.ViewUniformBuffer
5649     Записывает в RenderParameters.SceneTexturesUniformParams значение SceneTextures.UniformBuffer
5650     Записывает в RenderParameters.MobileSceneTexturesUniformParams значение SceneTextures.MobileUniformBuffer
5651     Записывает в RenderParameters.GlobalDistanceFieldParams значение &View.GlobalDistanceFieldInfo.ParameterData
5653     Записывает в RenderParameters.ViewportRect значение View.ViewRect
5654     Записывает в RenderParameters.GraphBuilder значение &GraphBuilder
5656     Записывает в RenderParameters.Uid значение (void*)(&View)
5657     Записывает в RenderParameters.View значение &View
5658     Вызывает PostOpaqueRenderDelegate.Broadcast(RenderParameters)
```

<a id="sym-1542168"></a>

## FRendererModule::RenderOverlayExtensions

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5663 · function

```
void FRendererModule::RenderOverlayExtensions(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,const FSceneTextures & SceneTextures)
```

AST · строки 5663–5693

```
5668 Если (OverlayRenderDelegate.IsBound())
5670   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "OverlayExtensions")
5672   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ++ViewIndex)
5674     Объявляет — const FViewInfo& View = Views[ViewIndex];
5675     Вызывает RDG_EVENT_SCOPE_CONDITIONAL(GraphBuilder, Views.Num() > 1, "View%d", ViewIndex)
5676     Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
5678     Объявляет — FPostOpaqueRenderParameters RenderParameters;
5679     Записывает в RenderParameters.ViewMatrix значение View.ViewMatrices.GetWorldToView()
5680     Записывает в RenderParameters.ProjMatrix значение View.ViewMatrices.GetViewToClip()
5681     Записывает в RenderParameters.ColorTexture значение SceneTextures.Color.Target
5682     Записывает в RenderParameters.DepthTexture значение SceneTextures.Depth.Target
5683     Записывает в RenderParameters.SmallDepthTexture значение SceneTextures.SmallDepth
5685     Записывает в RenderParameters.ViewportRect значение View.ViewRect
5686     Записывает в RenderParameters.GraphBuilder значение &GraphBuilder
5688     Записывает в RenderParameters.Uid значение (void*)(&View)
5689     Записывает в RenderParameters.View значение &View
5690     Вызывает OverlayRenderDelegate.Broadcast(RenderParameters)
```

<a id="sym-1542169"></a>

## FRendererModule::RenderPostResolvedSceneColorExtension

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5695 · function

```
void FRendererModule::RenderPostResolvedSceneColorExtension(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

AST · строки 5695–5701

```
5697 Если (PostResolvedSceneColorCallbacks.IsBound())
5699   Вызывает PostResolvedSceneColorCallbacks.Broadcast(GraphBuilder, SceneTextures)
```

<a id="sym-1542170"></a>

## FScenePrimitiveRenderingContext::FScenePrimitiveRenderingContext

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5706 · function

```
FScenePrimitiveRenderingContext::FScenePrimitiveRenderingContext(FRDGBuilder & InGraphBuilder,FScene & Scene,FSceneViewFamily * InViewFamily=nullptr,EBeginScenePrimitiveRenderingFlags BeginScenePrimitiveRenderingFlags=EBeginScenePrimitiveRenderingFlags::All)
```

AST · строки 5706–5730

```
5706 Инициализирует — : GraphBuilder(InGraphBuilder), GPUScene(Scene.GPUScene), GPUSceneDynamicContext(GPUScene), ViewFamily(InViewFamily)
5712 Записывает в Renderer.Scene значение &Scene
5713 Вызывает Renderer.InitSceneExtensionsRenderers(ViewFamily ? ViewFamily->EngineShowFlags : FEngineShowFlags(ESFIM_Game))
5714 Если (ViewFamily)
5716   Вызывает ViewFamily->SetSceneRenderer(&Renderer)
5719 Если (EnumHasAllFlags(BeginScenePrimitiveRenderingFlags, EBeginScenePrimitiveRenderingFlags::UpdateScenePrimitives))
5721   Вызывает Scene.UpdateAllPrimitiveSceneInfos(GraphBuilder)
5724 Вызывает GPUScene.BeginRender(GraphBuilder, GPUSceneDynamicContext)
5726 Вызывает GPUScene.FillSceneUniformBuffer(GraphBuilder, Renderer.GetSceneUniforms())
5727 Вызывает Renderer.GetSceneExtensionsRenderers().UpdateSceneUniformBuffer(GraphBuilder, Renderer.GetSceneUniforms())
5729 Вызывает FSceneRendererBase::SetActiveInstance(GraphBuilder, &Renderer)
```

<a id="sym-1542171"></a>

## FScenePrimitiveRenderingContext::~FScenePrimitiveRenderingContext

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5732 · function

```
FScenePrimitiveRenderingContext::~FScenePrimitiveRenderingContext()
```

AST · строки 5732–5740

```
5734 Вызывает FSceneRendererBase::SetActiveInstance(GraphBuilder, nullptr)
5735 Вызывает GPUScene.EndRender()
5736 Если (ViewFamily)
5738   Вызывает ViewFamily->SetSceneRenderer(nullptr)
```

<a id="sym-1542172"></a>

## FScenePrimitiveRenderingContext::GetSceneRenderer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5742 · function

```
ISceneRenderer * FScenePrimitiveRenderingContext::GetSceneRenderer()
```

Применяет унарный оператор & к Renderer и возвращает результат.

AST · строки 5742–5745

```
5744 Возвращает &Renderer
```

<a id="sym-1542173"></a>

## FRendererModule::BeginScenePrimitiveRendering

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5755 · function

```
IScenePrimitiveRenderingContext * FRendererModule::BeginScenePrimitiveRendering(FRDGBuilder & GraphBuilder,FSceneViewFamily * ViewFamily,EBeginScenePrimitiveRenderingFlags BeginScenePrimitiveRenderingFlags)
```

AST · строки 5755–5765

```
5757 Вызывает check(ViewFamily)
5758 Вызывает check(ViewFamily->Scene)
5759 Объявляет — FScene* Scene = ViewFamily->Scene->GetRenderScene();
5760 Вызывает check(Scene)
5762 Объявляет — FScenePrimitiveRenderingContext* ScenePrimitiveRenderingContext = new FScenePrimitiveRenderingContext(GraphBuilder, *Scene, ViewFamily, BeginScenePrimitiveRenderingFlags);
5764 Возвращает ScenePrimitiveRenderingContext
```

<a id="sym-1542174"></a>

## FRendererModule::BeginScenePrimitiveRendering

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5767 · function

```
IScenePrimitiveRenderingContext * FRendererModule::BeginScenePrimitiveRendering(FRDGBuilder & GraphBuilder,FSceneInterface & InScene,EBeginScenePrimitiveRenderingFlags BeginScenePrimitiveRenderingFlags)
```

AST · строки 5767–5775

```
5769 Объявляет — FScene* Scene = InScene.GetRenderScene();
5770 Вызывает check(Scene)
5772 Объявляет — FScenePrimitiveRenderingContext* ScenePrimitiveRenderingContext = new FScenePrimitiveRenderingContext(GraphBuilder, *Scene, nullptr, BeginScenePrimitiveRenderingFlags);
5774 Возвращает ScenePrimitiveRenderingContext
```

<a id="sym-1542175"></a>

## FRendererModule::GetMaterialCacheTagProvider

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5777 · function

```
IMaterialCacheTagProvider * FRendererModule::GetMaterialCacheTagProvider()
```

AST · строки 5777–5780

```
5779 Возвращает &FMaterialCacheTagProvider::Get()
```

<a id="sym-1542176"></a>

## FRendererModule::GetMaterialCacheVirtualTextureAllocator

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5782 · function

```
IMaterialCacheVirtualTextureAllocator * FRendererModule::GetMaterialCacheVirtualTextureAllocator()
```

AST · строки 5782–5785

```
5784 Возвращает &FMaterialCacheVirtualTextureAllocator::Get()
```

<a id="sym-1542177"></a>

## FRendererModule::AllocateVirtualTexture

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5787 · function

```
IAllocatedVirtualTexture * FRendererModule::AllocateVirtualTexture(FRHICommandListBase & RHICmdList,const FAllocatedVTDescription & Desc)
```

AST · строки 5787–5790

```
5789 Возвращает FVirtualTextureSystem::Get().AllocateVirtualTexture(RHICmdList, Desc)
```

<a id="sym-1542178"></a>

## FRendererModule::DestroyVirtualTexture

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5792 · function

```
void FRendererModule::DestroyVirtualTexture(IAllocatedVirtualTexture * AllocatedVT)
```

AST · строки 5792–5795

```
5794 Вызывает FVirtualTextureSystem::Get().DestroyVirtualTexture(AllocatedVT)
```

<a id="sym-1542179"></a>

## FRendererModule::AllocateAdaptiveVirtualTexture

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5797 · function

```
IAdaptiveVirtualTexture * FRendererModule::AllocateAdaptiveVirtualTexture(FRHICommandListBase & RHICmdList,const FAdaptiveVTDescription & AdaptiveVTDesc,const FAllocatedVTDescription & AllocatedVTDesc)
```

AST · строки 5797–5800

```
5799 Возвращает FVirtualTextureSystem::Get().AllocateAdaptiveVirtualTexture(RHICmdList, AdaptiveVTDesc, AllocatedVTDesc)
```

<a id="sym-1542180"></a>

## FRendererModule::DestroyAdaptiveVirtualTexture

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5802 · function

```
void FRendererModule::DestroyAdaptiveVirtualTexture(IAdaptiveVirtualTexture * AdaptiveVT)
```

AST · строки 5802–5805

```
5804 Вызывает FVirtualTextureSystem::Get().DestroyAdaptiveVirtualTexture(AdaptiveVT)
```

<a id="sym-1542181"></a>

## FRendererModule::RegisterVirtualTextureProducer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5807 · function

```
FVirtualTextureProducerHandle FRendererModule::RegisterVirtualTextureProducer(FRHICommandListBase & RHICmdList,const FVTProducerDescription & Desc,IVirtualTexture * Producer)
```

AST · строки 5807–5810

```
5809 Возвращает FVirtualTextureSystem::Get().RegisterProducer(RHICmdList, Desc, Producer)
```

<a id="sym-1542182"></a>

## FRendererModule::ReleaseVirtualTextureProducer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5812 · function

```
void FRendererModule::ReleaseVirtualTextureProducer(const FVirtualTextureProducerHandle & Handle)
```

AST · строки 5812–5815

```
5814 Вызывает FVirtualTextureSystem::Get().ReleaseProducer(Handle)
```

<a id="sym-1542183"></a>

## FRendererModule::ReleaseVirtualTexturePendingResources

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5817 · function

```
void FRendererModule::ReleaseVirtualTexturePendingResources()
```

AST · строки 5817–5820

```
5819 Вызывает FVirtualTextureSystem::Get().ReleasePendingResources()
```

<a id="sym-1542184"></a>

## FRendererModule::AddVirtualTextureProducerDestroyedCallback

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5822 · function

```
void FRendererModule::AddVirtualTextureProducerDestroyedCallback(const FVirtualTextureProducerHandle & Handle,FVTProducerDestroyedFunction * Function,void * Baton)
```

AST · строки 5822–5825

```
5824 Вызывает FVirtualTextureSystem::Get().AddProducerDestroyedCallback(Handle, Function, Baton)
```

<a id="sym-1542185"></a>

## FRendererModule::RemoveAllVirtualTextureProducerDestroyedCallbacks

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5827 · function

```
uint32 FRendererModule::RemoveAllVirtualTextureProducerDestroyedCallbacks(const void * Baton)
```

AST · строки 5827–5830

```
5829 Возвращает FVirtualTextureSystem::Get().RemoveAllProducerDestroyedCallbacks(Baton)
```

<a id="sym-1542186"></a>

## FRendererModule::RequestVirtualTextureTiles

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5832 · function

```
void FRendererModule::RequestVirtualTextureTiles(const FVector2D & InScreenSpaceSize,int32 InMipLevel)
```

AST · строки 5832–5835

```
5834 Вызывает FVirtualTextureSystem::Get().RequestTiles(InScreenSpaceSize, InMipLevel)
```

<a id="sym-1542187"></a>

## FRendererModule::RequestVirtualTextureTiles

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5837 · function

```
void FRendererModule::RequestVirtualTextureTiles(const FMaterialRenderProxy * InMaterialRenderProxy,const FVector2D & InScreenSpaceSize,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 5837–5840

```
5839 Вызывает FVirtualTextureSystem::Get().RequestTiles(InMaterialRenderProxy, InScreenSpaceSize, InFeatureLevel)
```

<a id="sym-1542188"></a>

## FRendererModule::RequestVirtualTextureTiles

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5842 · function

```
void FRendererModule::RequestVirtualTextureTiles(IAllocatedVirtualTexture * AllocatedVT,const FVector2D & InScreenSpaceSize,const FVector2D & InViewportPosition,const FVector2D & InViewportSize,const FVector2D & InUV0,const FVector2D & InUV1,int32 InMipLevel)
```

AST · строки 5842–5845

```
5844 Вызывает FVirtualTextureSystem::Get().RequestTiles(AllocatedVT, InScreenSpaceSize, InViewportPosition, InViewportSize, InUV0, InUV1, InMipLevel)
```

<a id="sym-1542189"></a>

## FRendererModule::FindProducer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5847 · function

```
IVirtualTexture * FRendererModule::FindProducer(const FVirtualTextureProducerHandle & Handle)
```

AST · строки 5847–5855

```
5849 Если (FVirtualTextureProducer* Producer = FVirtualTextureSystem::Get().FindProducer(Handle))
5851   Возвращает Producer->GetVirtualTexture()
5854 Возвращает nullptr
```

<a id="sym-1542190"></a>

## FRendererModule::LoadPendingVirtualTextureTiles

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5857 · function

```
void FRendererModule::LoadPendingVirtualTextureTiles(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 5857–5862

```
5859 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
5860 Вызывает FVirtualTextureSystem::Get().LoadPendingTiles(GraphBuilder, FeatureLevel)
5861 Вызывает GraphBuilder.Execute()
```

<a id="sym-1542191"></a>

## FRendererModule::LockVirtualTextureTiles

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5864 · function

```
void FRendererModule::LockVirtualTextureTiles(FVirtualTextureProducerHandle ProducerHandle,int32 InMipLevel)
```

AST · строки 5864–5867

```
5866 Вызывает FVirtualTextureSystem::Get().SetMipLevelToLock(ProducerHandle, InMipLevel)
```

<a id="sym-1542192"></a>

## FRendererModule::SetVirtualTextureRequestRecordBuffer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5869 · function

```
void FRendererModule::SetVirtualTextureRequestRecordBuffer(uint64 Handle)
```

AST · строки 5869–5874

```
5871 Ветка препроцессора — #if WITH_EDITOR
5872   Вызывает FVirtualTextureSystem::Get().SetRequestRecordBuffer(Handle)
```

<a id="sym-1542193"></a>

## FRendererModule::GetVirtualTextureRequestRecordBuffer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5876 · function

```
uint64 FRendererModule::GetVirtualTextureRequestRecordBuffer(TMap<uint64,uint32> & OutRequestData)
```

AST · строки 5876–5883

```
5878 Ветка препроцессора — #if WITH_EDITOR
5879   Возвращает FVirtualTextureSystem::Get().GetRequestRecordBuffer(OutRequestData)
5880   Ветка препроцессора — #else
5881     Возвращает (uint64)-1
```

<a id="sym-1542194"></a>

## FRendererModule::PackVirtualTextureRequestsToStream

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5885 · function

```
void FRendererModule::PackVirtualTextureRequestsToStream(TMap<uint64,uint32> const & InPageRequests,TArray<uint32> & OutRequestStream)
```

AST · строки 5885–5892

```
5887 Ветка препроцессора — #if WITH_EDITOR
5888   Вызывает FVirtualTextureSystem::PackRequestsToStream(InPageRequests, OutRequestStream)
5889   Ветка препроцессора — #else
5890     Вызывает OutRequestStream.Reset()
```

<a id="sym-1542195"></a>

## FRendererModule::RequestVirtualTextureTiles

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5894 · function

```
void FRendererModule::RequestVirtualTextureTiles(TArray<uint32> && InRequestStream,FIntPoint const & InCaptureResolution)
```

AST · строки 5894–5897

```
5896 Вызывает FVirtualTextureSystem::Get().RequestRecordedTiles(MoveTemp(InRequestStream), InCaptureResolution)
```

<a id="sym-1542196"></a>

## FRendererModule::FlushVirtualTextureCache

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5899 · function

```
void FRendererModule::FlushVirtualTextureCache()
```

AST · строки 5899–5902

```
5901 Вызывает FVirtualTextureSystem::Get().FlushCache()
```

<a id="sym-1542197"></a>

## FRendererModule::FlushVirtualTextureCache

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5904 · function

```
void FRendererModule::FlushVirtualTextureCache(IAllocatedVirtualTexture * AllocatedVT,const FVector2f & InUV0,const FVector2f & InUV1)
```

AST · строки 5904–5923

```
5906 Если (AllocatedVT != nullptr)
5908   Объявляет — const uint32 NumLayers = AllocatedVT->GetNumTextureLayers();
5909   Объявляет — const uint32 SpaceID = AllocatedVT->GetSpaceID();
5910   Объявляет — const uint32 Width = AllocatedVT->GetBlockWidthInTiles() * AllocatedVT->GetVirtualTileSize();
5911   Объявляет — const uint32 Height = AllocatedVT->GetBlockHeightInTiles() * AllocatedVT->GetVirtualTileSize();
5912   Объявляет — const FIntPoint Texel0 = FIntPoint(FMath::FloorToInt32(InUV0.X * Width), FMath::FloorToInt32(InUV0.Y * Height));
5913   Объявляет — const FIntPoint Texel1 = FIntPoint(FMath::CeilToInt32(InUV1.X * Width), FMath::CeilToInt32(InUV1.Y * Height));
5914   Объявляет — const FIntRect TextureRect(Texel0, Texel1);
5915   Объявляет — const uint32 MaxLevel = AllocatedVT->GetMaxLevel();
5916   Объявляет — const uint32 MaxAgeToKeepMapped = VirtualTextureScalability::GetKeepDirtyPageMappedFrameThreshold();
5918   Цикл — for (uint32 LayerIndex = 0; LayerIndex < NumLayers; ++LayerIndex)
5920     Вызывает FVirtualTextureSystem::Get().FlushCache(AllocatedVT->GetProducerHandle(LayerIndex), SpaceID, TextureRect, MaxLevel, MaxAgeToKeepMapped, EVTInvalidatePriority::Normal)
```

<a id="sym-1542198"></a>

## FRendererModule::SyncVirtualTextureUpdates

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5925 · function

```
void FRendererModule::SyncVirtualTextureUpdates(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 5925–5932

```
5927 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
5928 Объявляет — FVirtualTextureUpdateSettings Settings;
5929 Вызывает Settings.EnableThrottling(false)
5930 Вызывает FVirtualTextureSystem::Get().Update(GraphBuilder, FeatureLevel, nullptr, Settings)
5931 Вызывает GraphBuilder.Execute()
```

<a id="sym-1542199"></a>

## FRendererModule::GetNaniteRequestRecordBuffer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5934 · function

```
uint64 FRendererModule::GetNaniteRequestRecordBuffer(TMap<uint64,uint32> & OutPageRequests)
```

AST · строки 5934–5941

```
5936 Ветка препроцессора — #if WITH_EDITOR
5937   Возвращает Nanite::GStreamingManager.GetRequestRecordBuffer(OutPageRequests)
5938   Ветка препроцессора — #else
5939     Возвращает (uint64)-1
```

<a id="sym-1542200"></a>

## FRendererModule::SetNaniteRequestRecordBuffer

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5943 · function

```
void FRendererModule::SetNaniteRequestRecordBuffer(uint64 Handle)
```

AST · строки 5943–5948

```
5945 Ветка препроцессора — #if WITH_EDITOR
5946   Вызывает Nanite::GStreamingManager.SetRequestRecordBuffer(Handle)
```

<a id="sym-1542201"></a>

## FRendererModule::PackNaniteRequestsToStream

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5950 · function

```
void FRendererModule::PackNaniteRequestsToStream(TMap<uint64,uint32> const & InPageRequests,TArray<uint32> & OutRequestStream)
```

AST · строки 5950–5957

```
5952 Ветка препроцессора — #if WITH_EDITOR
5953   Вызывает Nanite::FStreamingManager::PackRequestsToStream(InPageRequests, OutRequestStream)
5954   Ветка препроцессора — #else
5955     Вызывает OutRequestStream.Reset()
```

<a id="sym-1542202"></a>

## FRendererModule::RequestNanitePages

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5959 · function

```
void FRendererModule::RequestNanitePages(TArray<uint32> && InRequestStream)
```

AST · строки 5959–5962

```
5961 Вызывает Nanite::GStreamingManager.RequestNanitePages(MoveTemp(InRequestStream))
```

<a id="sym-1542203"></a>

## FRendererModule::PrefetchNaniteResource

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5964 · function

```
void FRendererModule::PrefetchNaniteResource(const Nanite::FResources * Resource,uint32 NumFramesUntilRender)
```

Передаёт управление Nanite::GStreamingManager.PrefetchResource с аргументами Resource, NumFramesUntilRender. Сам вызов записан как отдельная инструкция.

AST · строки 5964–5967

```
5966 Вызывает Nanite::GStreamingManager.PrefetchResource(Resource, NumFramesUntilRender)
```

<a id="sym-1542204"></a>

## FRendererModule::GetPreviousViewMatrices

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5969 · function

```
const FViewMatrices & FRendererModule::GetPreviousViewMatrices(const FSceneView & View)
```

Границы Ctags · строки 5969–5976

```
5971 Если (ensure(View.bIsViewInfo))
5973   Возвращает static_cast<const FViewInfo&>(View).PrevViewInfo.ViewMatrices
5975 Возвращает View.ViewMatrices
```

<a id="sym-1542205"></a>

## FRendererModule::GetGlobalDistanceFieldParameterData

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5978 · function

```
const FGlobalDistanceFieldParameterData * FRendererModule::GetGlobalDistanceFieldParameterData(const FSceneView & View)
```

AST · строки 5978–5985

```
5980 Если (ensure(View.bIsViewInfo))
5982   Возвращает &static_cast<const FViewInfo&>(View).GlobalDistanceFieldInfo.ParameterData
5984 Возвращает nullptr
```

<a id="sym-1542206"></a>

## FRendererModule::RequestStaticMeshUpdate

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5987 · function

```
void FRendererModule::RequestStaticMeshUpdate(FPrimitiveSceneInfo * Info)
```

AST · строки 5987–5993

```
5989 Если (Info)
5991   Вызывает Info->RequestStaticMeshUpdate()
```

<a id="sym-1542207"></a>

## FRendererModule::AddMeshBatchToGPUScene

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 5995 · function

```
void FRendererModule::AddMeshBatchToGPUScene(FGPUScenePrimitiveCollector * Collector,FMeshBatch & MeshBatch)
```

AST · строки 5995–6010

```
5997 Перебор — for (FMeshBatchElement& Element : MeshBatch.Elements)
5999   Если (const TUniformBuffer<FPrimitiveUniformShaderParameters>* PrimitiveUniformBufferResource = Element.PrimitiveUniformBufferResource)
6001     Записывает в Element.PrimitiveIdMode значение PrimID_DynamicPrimitiveShaderData
6002     Вызывает Collector->Add( Element.DynamicPrimitiveData, *reinterpret_cast<const FPrimitiveUniformShaderParameters*>(PrimitiveUniformBufferResource->GetContents()), Element.NumInstances, Element.DynamicPrimitiveIndex, Element.DynamicPrimitiveInstanceSceneDataOffset)
```

<a id="sym-1542208"></a>

## FConsoleVariableAutoCompleteVisitor::OnConsoleVariable

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6019 · function

```
void FConsoleVariableAutoCompleteVisitor::OnConsoleVariable(const TCHAR * Name,IConsoleObject * CObj,uint32 * Crc)
```

AST · строки 6019–6031

```
6021 Объявляет — IConsoleVariable* CVar = CObj->AsVariable();
6022 Если (CVar)
6024   Если (CObj->TestFlags(ECVF_Scalability) || CObj->TestFlags(ECVF_ScalabilityGroup))
6027     Объявляет — float Value = CVar->GetFloat();
6028     Записывает в *Crc значение FCrc::MemCrc32(&Value, sizeof(Value), *Crc)
```

<a id="sym-1542209"></a>

## ComputeScalabilityCVarHash

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6033 · function

```
uint32 ComputeScalabilityCVarHash()
```

AST · строки 6033–6040

```
6035 Объявляет — uint32 Ret = 0;
6037 Вызывает IConsoleManager::Get().ForEachConsoleObjectThatStartsWith(FConsoleObjectVisitor::CreateStatic(&FConsoleVariableAutoCompleteVisitor::OnConsoleVariable, &Ret))
6039 Возвращает Ret
```

<a id="sym-1542210"></a>

## DisplayInternals

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6042 · function

```
void DisplayInternals(FRDGBuilder & GraphBuilder,FViewInfo & InView)
```

AST с фрагментами · строки 6042–6147

```
6044 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
6045   Объявляет — auto Family = InView.Family;
6047   Если (Family->EngineShowFlags.OnScreenDebug && Family->DisplayInternalsData.IsValid())
6049     Объявляет — FRDGTextureRef OutputTexture = GraphBuilder.FindExternalTexture(Family->RenderTarget->GetRenderTargetTexture());
6050     Объявляет — FScreenPassRenderTarget Output = FScreenPassRenderTarget::CreateViewFamilyOutput(OutputTexture, InView);
6051     Вызывает AddDrawCanvasPass(GraphBuilder, RDG_EVENT_NAME("DisplayInternals"), InView, Output, [Family, &InView](FCanvas& Canvas) { // could be 0 auto State = InView.ViewState; Canvas.SetRenderTargetRect(FIntRect(0, 0, Family->RenderTarget->GetSizeXY().X, Family->RenderTarget->GetSizeXY().Y)); FRHIRenderPassInfo RenderPassInfo(Family->RenderTarget->GetRenderTargetTexture(), ERenderTargetActions::Load_Store); // further down to not intersect with "LIGHTING NEEDS TO BE REBUILT" FVector2D Pos(30, 140); const int32 FontSizeY = 14; // dark background const uint32 BackgroundHeight = 30; Canvas.DrawTile(Pos.X - 4, Pos.Y - 4, 500 + 8, FontSizeY * BackgroundHeight + 8, 0, 0, 1, 1, FLinearColor(0,0,0,0.6f), 0, true); UFont* Font = GEngine->GetSmallFont(); FCanvasTextItem SmallTextItem( Pos, FText::GetEmpty(), GEngine->GetSmallFont(), FLinearColor::White ); SmallTextItem.SetColor(FLinearColor::White); SmallTextItem.Text = FText::FromString(FString::Printf(TEXT("r.DisplayInternals = %d"), Family->DisplayInternalsData.DisplayInternalsCVarValue)); Canvas.DrawItem(SmallTextItem, Pos); SmallTextItem.SetColor(FLinearColor::Gray); Pos.Y += 2 * FontSizeY; FViewInfo& ViewInfo = (FViewInfo&)InView; #define CANVAS_HEADER(txt) \ { \ SmallTextItem.SetColor(FLinearColor::Gray); \ SmallTextItem.Text = FText::FromString(txt); \ Canvas.DrawItem(SmallTextItem, Pos); \ Pos.Y += FontSizeY; \ } #define CANVAS_LINE(bHighlight, txt, ... ) \ { \ SmallTextItem.SetColor(bHighlight ? FLinearColor::Red : FLinearColor::Gray); \ SmallTextItem.Text = FText::FromString(FString::Printf(txt, __VA_ARGS__)); \ Canvas.DrawItem(SmallTextItem, Pos); \ Pos.Y += FontSizeY; \ } CANVAS_HEADER(TEXT("command line options:")) { bool bHighlight = !(FApp::UseFixedTimeStep() && FApp::bUseFixedSeed); CANVAS_LINE(bHighlight, TEXT("  -UseFixedTimeStep: %u"), FApp::UseFixedTimeStep()) CANVAS_LINE(bHighlight, TEXT("  -FixedSeed: %u"), FApp::bUseFixedSeed) CANVAS_LINE(false, TEXT("  -gABC= (changelist): %d"), GetChangeListNumberForPerfTesting()) } CANVAS_HEADER(TEXT("Global:")) CANVAS_LINE(false, TEXT("  FrameNumberRT: %u"), GFrameNumberRenderThread) CANVAS_LINE(false, TEXT("  Scalability CVar Hash: %x (use console command \"Scalability\")"), ComputeScalabilityCVarHash()) //not really useful as it is non deterministic and should not be used for rendering features: CANVAS_LINE(false, TEXT("  FrameNumberRT: %u"), GFrameNumberRenderThread) CANVAS_LINE(false, TEXT("  FrameCounter: %llu"), (uint64)GFrameCounter) CANVAS_LINE(false, TEXT("  rand()/SRand: %x/%x"), FMath::Rand(), FMath::GetRandSeed()) { bool bHighlight = Family->DisplayInternalsData.NumPendingStreamingRequests != 0; CANVAS_LINE(bHighlight, TEXT("  FStreamAllResourcesLatentCommand: %d"), bHighlight) } { static auto* Var = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Streaming.FramesForFullUpdate")); int32 Value = Var->GetValueOnRenderThread(); bool bHighlight = Value != 0; CANVAS_LINE(bHighlight, TEXT("  r.Streaming.FramesForFullUpdate: %u%s"), Value, bHighlight ? TEXT(" (should be 0)") : TEXT("")); } if(State) { CANVAS_HEADER(TEXT("State:")) CANVAS_LINE(false, TEXT("  TemporalAASample: %u"), State->GetCurrentTemporalAASampleIndex()) CANVAS_LINE(false, TEXT("  FrameIndexMod8: %u"), State->GetFrameIndex(8)) CANVAS_LINE(false, TEXT("  LODTransition: %.2f"), State->GetTemporalLODTransition()) } CANVAS_HEADER(TEXT("Family:")) CANVAS_LINE(false, TEXT("  Time (Real/World/DeltaWorld): %.2f/%.2f/%.2f"), Family->Time.GetRealTimeSeconds(), Family->Time.GetWorldTimeSeconds(), Family->Time.GetDeltaWorldTimeSeconds()) CANVAS_LINE(false, TEXT("  FrameNumber: %u"), Family->FrameNumber) CANVAS_LINE(false, TEXT("  ExposureSettings: %s"), *Family->ExposureSettings.ToString()) CANVAS_HEADER(TEXT("View:")) CANVAS_LINE(false, TEXT("  TemporalJitter: %.2f/%.2f"), ViewInfo.TemporalJitterPixels.X, ViewInfo.TemporalJitterPixels.Y) CANVAS_LINE(false, TEXT("  ViewProjectionMatrix Hash: %x"), InView.ViewMatrices.GetWorldToClip().ComputeHash()) CANVAS_LINE(false, TEXT("  ViewLocation: %s"), *InView.ViewLocation.ToString()) CANVAS_LINE(false, TEXT("  ViewRotation: %s"), *InView.ViewRotation.ToString()) CANVAS_LINE(false, TEXT("  ViewRect: %s"), *ViewInfo.ViewRect.ToString()) CANVAS_LINE(false, TEXT("  DynMeshElements/TranslPrim: %d/%d"), ViewInfo.DynamicMeshElements.Num(), ViewInfo.TranslucentPrimCount.NumPrims()) #undef CANVAS_LINE #undef CANVAS_HEADER })
```

<a id="sym-1542211"></a>

## DisplayInternals::__anon7f4b3a851702

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6052 · function

```
DisplayInternals::__anon7f4b3a851702(FCanvas& Canvas)
```

Лямбда AST с фрагментами · строки 6052–6143

```
6051 Захват лямбды — [Family, &InView]
6054 Объявляет — auto State = InView.ViewState;
6056 Вызывает Canvas.SetRenderTargetRect(FIntRect(0, 0, Family->RenderTarget->GetSizeXY().X, Family->RenderTarget->GetSizeXY().Y))
6059 Объявляет — FRHIRenderPassInfo RenderPassInfo(Family->RenderTarget->GetRenderTargetTexture(), ERenderTargetActions::Load_Store);
6062 Объявляет — FVector2D Pos(30, 140);
6063 Объявляет — const int32 FontSizeY = 14;
6066 Объявляет — const uint32 BackgroundHeight = 30;
6067 Вызывает Canvas.DrawTile(Pos.X - 4, Pos.Y - 4, 500 + 8, FontSizeY * BackgroundHeight + 8, 0, 0, 1, 1, FLinearColor(0,0,0,0.6f), 0, true)
6069 Объявляет — UFont* Font = GEngine->GetSmallFont();
6070 Объявляет — FCanvasTextItem SmallTextItem( Pos, FText::GetEmpty(), GEngine->GetSmallFont(), FLinearColor::White );
6072 Вызывает SmallTextItem.SetColor(FLinearColor::White)
6073 Записывает в SmallTextItem.Text значение FText::FromString(FString::Printf(TEXT("r.DisplayInternals = %d"), Family->DisplayInternalsData.DisplayInternalsCVarValue))
6074 Вызывает Canvas.DrawItem(SmallTextItem, Pos)
6075 Вызывает SmallTextItem.SetColor(FLinearColor::Gray)
6076 Обновляет Pos.Y операцией += с 2 * FontSizeY
6078 Объявляет — FViewInfo& ViewInfo = (FViewInfo&)InView;
6079 Операция — #define CANVAS_HEADER(txt) \ { \ SmallTextItem.SetColor(FLinearColor::Gray); \ SmallTextItem.Text = FText::FromString(txt); \ Canvas.DrawItem(SmallTextItem, Pos); \ Pos.Y += FontSizeY; \ }
6086 Операция — #define CANVAS_LINE(bHighlight, txt, ... ) \ { \ SmallTextItem.SetColor(bHighlight ? FLinearColor::Red : FLinearColor::Gray); \ SmallTextItem.Text = FText::FromString(FString::Printf(txt, __VA_ARGS__)); \ Canvas.DrawItem(SmallTextItem, Pos); \ Pos.Y += FontSizeY; \ }
6094 Вызывает CANVAS_HEADER(TEXT("command line options:"))
6096 Объявляет — bool bHighlight = !(FApp::UseFixedTimeStep() && FApp::bUseFixedSeed);
6097 Вызывает CANVAS_LINE(bHighlight, TEXT("  -UseFixedTimeStep: %u"), FApp::UseFixedTimeStep())
6098 Вызывает CANVAS_LINE(bHighlight, TEXT("  -FixedSeed: %u"), FApp::bUseFixedSeed)
6099 Вызывает CANVAS_LINE(false, TEXT("  -gABC= (changelist): %d"), GetChangeListNumberForPerfTesting())
6102 Вызывает CANVAS_HEADER(TEXT("Global:"))
6103 Вызывает CANVAS_LINE(false, TEXT("  FrameNumberRT: %u"), GFrameNumberRenderThread)
6104 Вызывает CANVAS_LINE(false, TEXT("  Scalability CVar Hash: %x (use console command \"Scalability\")"), ComputeScalabilityCVarHash())
6106 Вызывает CANVAS_LINE(false, TEXT("  FrameCounter: %llu"), (uint64)GFrameCounter)
6107 Вызывает CANVAS_LINE(false, TEXT("  rand()/SRand: %x/%x"), FMath::Rand(), FMath::GetRandSeed())
6109 Объявляет — bool bHighlight = Family->DisplayInternalsData.NumPendingStreamingRequests != 0;
6110 Вызывает CANVAS_LINE(bHighlight, TEXT("  FStreamAllResourcesLatentCommand: %d"), bHighlight)
6113 Объявляет — static auto* Var = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Streaming.FramesForFullUpdate"));
6114 Объявляет — int32 Value = Var->GetValueOnRenderThread();
6115 Объявляет — bool bHighlight = Value != 0;
6116 Вызывает CANVAS_LINE(bHighlight, TEXT("  r.Streaming.FramesForFullUpdate: %u%s"), Value, bHighlight ? TEXT(" (should be 0)") : TEXT(""))
6119 Если (State)
6121   Вызывает CANVAS_HEADER(TEXT("State:"))
6122   Вызывает CANVAS_LINE(false, TEXT("  TemporalAASample: %u"), State->GetCurrentTemporalAASampleIndex())
6123   Вызывает CANVAS_LINE(false, TEXT("  FrameIndexMod8: %u"), State->GetFrameIndex(8))
6124   Вызывает CANVAS_LINE(false, TEXT("  LODTransition: %.2f"), State->GetTemporalLODTransition())
6127 Вызывает CANVAS_HEADER(TEXT("Family:"))
6128 Вызывает CANVAS_LINE(false, TEXT("  Time (Real/World/DeltaWorld): %.2f/%.2f/%.2f"), Family->Time.GetRealTimeSeconds(), Family->Time.GetWorldTimeSeconds(), Family->Time.GetDeltaWorldTimeSeconds())
6129 Вызывает CANVAS_LINE(false, TEXT("  FrameNumber: %u"), Family->FrameNumber)
6130 Вызывает CANVAS_LINE(false, TEXT("  ExposureSettings: %s"), *Family->ExposureSettings.ToString())
6132 Вызывает CANVAS_HEADER(TEXT("View:"))
6133 Вызывает CANVAS_LINE(false, TEXT("  TemporalJitter: %.2f/%.2f"), ViewInfo.TemporalJitterPixels.X, ViewInfo.TemporalJitterPixels.Y)
6134 Вызывает CANVAS_LINE(false, TEXT("  ViewProjectionMatrix Hash: %x"), InView.ViewMatrices.GetWorldToClip().ComputeHash())
6135 Вызывает CANVAS_LINE(false, TEXT("  ViewLocation: %s"), *InView.ViewLocation.ToString())
6136 Вызывает CANVAS_LINE(false, TEXT("  ViewRotation: %s"), *InView.ViewRotation.ToString())
6137 Вызывает CANVAS_LINE(false, TEXT("  ViewRect: %s"), *ViewInfo.ViewRect.ToString())
6139 Вызывает CANVAS_LINE(false, TEXT("  DynMeshElements/TranslPrim: %d/%d"), ViewInfo.DynamicMeshElements.Num(), ViewInfo.TranslucentPrimCount.NumPrims())
6141 Операция — #undef CANVAS_LINE
6142 Операция — #undef CANVAS_HEADER
```

<a id="sym-1542212"></a>

## GetRendererViewExtension

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6149 · function

```
TSharedRef<ISceneViewExtension,ESPMode::ThreadSafe> GetRendererViewExtension()
```

AST · строки 6149–6163

```
6151 Операция — class FRendererViewExtension : public ISceneViewExtension { public: virtual ~FRendererViewExtension() = default; virtual void PostRenderView_RenderThread(FRDGBuilder& GraphBuilder, FSceneView& InView) { FViewInfo& View = static_cast<FViewInfo&>(InView); DisplayInternals(GraphBuilder, View); } }
6161 Объявляет — TSharedRef<FRendererViewExtension, ESPMode::ThreadSafe> ref(new FRendererViewExtension);
6162 Возвращает StaticCastSharedRef<ISceneViewExtension>(ref)
```

<a id="sym-1542213"></a>

## GetRendererViewExtension::FRendererViewExtension::~FRendererViewExtension

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6154 · prototype

```
GetRendererViewExtension::FRendererViewExtension::~FRendererViewExtension()
```

Явное объявление · строки 6154–6154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1542214"></a>

## GetRendererViewExtension::FRendererViewExtension::PostRenderView_RenderThread

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6155 · function

```
void GetRendererViewExtension::FRendererViewExtension::PostRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 6155–6159

```
6157 Объявляет — FViewInfo& View = static_cast<FViewInfo&>(InView);
6158 Вызывает DisplayInternals(GraphBuilder, View)
```

<a id="sym-1542215"></a>

## FSceneRenderer::SetStereoViewport

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6167 · function

```
void FSceneRenderer::SetStereoViewport(FRHICommandList & RHICmdList,const FViewInfo & View,float ViewportScale)
```

AST · строки 6167–6187

```
6169 Если (View.IsInstancedStereo() && IStereoRendering::IsAPrimaryView(View))
6171   Объявляет — const FViewInfo& LeftView = View;
6172   Объявляет — const uint32 LeftMinX = LeftView.ViewRect.Min.X * ViewportScale;
6173   Объявляет — const uint32 LeftMaxX = LeftView.ViewRect.Max.X * ViewportScale;
6174   Объявляет — const uint32 LeftMaxY = LeftView.ViewRect.Max.Y * ViewportScale;
6176   Объявляет — const FViewInfo& RightView = static_cast<const FViewInfo&>(*View.GetInstancedView());
6177   Объявляет — const uint32 RightMinX = RightView.ViewRect.Min.X * ViewportScale;
6178   Объявляет — const uint32 RightMaxX = RightView.ViewRect.Max.X * ViewportScale;
6179   Объявляет — const uint32 RightMaxY = RightView.ViewRect.Max.Y * ViewportScale;
6181   Вызывает RHICmdList.SetStereoViewport(LeftMinX, RightMinX, 0, 0, 0.0f, LeftMaxX, RightMaxX, LeftMaxY, RightMaxY, 1.0f)
6183 Иначе
6185   Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X * ViewportScale, View.ViewRect.Min.Y * ViewportScale, 0.0f, View.ViewRect.Max.X * ViewportScale, View.ViewRect.Max.Y * ViewportScale, 1.0f)
```

<a id="sym-1542216"></a>

## FDummySceneColorResolveBuffer::InitRHI

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6196 · function

```
void FDummySceneColorResolveBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 6196–6205

```
6198 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector4f>(TEXT("FDummySceneColorResolveBuffer"), 3) .AddUsage(EBufferUsageFlags::Static) .SetInitialState(ERHIAccess::VertexOrIndexBuffer) .SetInitActionZeroData();
6204 Записывает в VertexBufferRHI значение RHICmdList.CreateBuffer(CreateDesc)
```

<a id="sym-1542217"></a>

## __anon7f4b3a851811::TSetColorResolveShader

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6219 · function

```
void __anon7f4b3a851811::TSetColorResolveShader(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,const FViewInfo & View,bool bArrayResolve,FRHITexture * SceneColorTargetableRHI)
```

AST · строки 6219–6227

```
6221 Объявляет — TShaderMapRef<ShaderType> ShaderRef(View.ShaderMap);
6222 Объявляет — FRHIPixelShader* Shader = ShaderRef.GetPixelShader();
6223 Вызывает check(Shader)
6224 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение Shader
6225 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
6226 Вызывает SetShaderParametersLegacyPS(RHICmdList, ShaderRef, SceneColorTargetableRHI)
```

<a id="sym-1542218"></a>

## __anon7f4b3a851811::TChooseColorResolveShader

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6230 · function

```
void __anon7f4b3a851811::TChooseColorResolveShader(FRHICommandList & RHICmdList,FGraphicsPipelineStateInitializer & GraphicsPSOInit,const FViewInfo & View,bool bArrayResolve,FRHITexture * SceneColorTargetableRHI)
```

AST · строки 6230–6240

```
6232 Если (UNLIKELY(bArrayResolve))
6234   Вызывает TSetColorResolveShader<ShaderArrayType>(RHICmdList, GraphicsPSOInit, View, bArrayResolve, SceneColorTargetableRHI)
6236 Иначе
6238   Вызывает TSetColorResolveShader<ShaderType>(RHICmdList, GraphicsPSOInit, View, bArrayResolve, SceneColorTargetableRHI)
```

<a id="sym-1542219"></a>

## __anon7f4b3a851811::GetTypedVS

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6243 · function

```
FRHIVertexShader * __anon7f4b3a851811::GetTypedVS(const FViewInfo & View)
```

AST · строки 6243–6247

```
6245 Объявляет — TShaderMapRef<ShaderType> ShaderRef(View.ShaderMap);
6246 Возвращает ShaderRef.GetVertexShader()
```

<a id="sym-1542220"></a>

## AddResolveSceneColorPass

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6250 · function

```
void AddResolveSceneColorPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureMSAA SceneColor)
```

AST · строки 6250–6386

```
6252 Вызывает check(SceneColor.IsValid())
6254 Объявляет — const uint32 NumSamples = SceneColor.Target->Desc.NumSamples;
6255 Объявляет — const EShaderPlatform CurrentShaderPlatform = GetFeatureLevelShaderPlatform(View.FeatureLevel);
6257 Если (NumSamples == 1 || !SceneColor.IsSeparate() || EnumHasAnyFlags(SceneColor.Target->Desc.Flags, TexCreate_Memoryless))
6260   Завершает вызов без значения
6263 Объявляет — FRDGTextureSRVRef SceneColorFMask = nullptr;
6265 Если (GRHISupportsExplicitFMask)
6267   Записывает в SceneColorFMask значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMetaData(SceneColor.Target, ERDGTextureMetaDataAccess::FMask))
6270 Объявляет — FResolveSceneColorParameters* PassParameters = GraphBuilder.AllocParameters<FResolveSceneColorParameters>();
6271 Записывает в PassParameters->SceneColor значение SceneColor.Target
6272 Записывает в PassParameters->SceneColorFMask значение SceneColorFMask
6273 Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(SceneColor.Resolve, SceneColor.Resolve->HasBeenProduced() ? ERenderTargetLoadAction::ELoad : ERenderTargetLoadAction::ENoAction)
6275 Объявляет — FRDGTextureRef SceneColorTargetable = SceneColor.Target;
6277 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ResolveSceneColor"), PassParameters, ERDGPassFlags::Raster, [&View, SceneColorTargetable, SceneColorFMask, NumSamples](FRDGAsyncTask, FRHICommandList& RHICmdList) { FRHITexture* SceneColorTargetableRHI = SceneColorTargetable->GetRHI(); SceneColorTargetable->MarkResourceAsUsed(); FRHIShaderResourceView* SceneColorFMaskRHI = nullptr; if (SceneColorFMask) { SceneColorFMask->MarkResourceAsUsed(); SceneColorFMaskRHI = SceneColorFMask->GetRHI(); } FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI(); const FIntPoint SceneColorExtent = SceneColorTargetable->Desc.Extent; // Resolve views individually. In the case of adaptive resolution, the view family will be much larger than the views individually. RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, SceneColorExtent.X, SceneColorExtent.Y, 1.0f); RHICmdList.SetScissorRect(true, View.ViewRectWithSecondaryViews.Min.X, View.ViewRectWithSecondaryViews.Min.Y, View.ViewRectWithSecondaryViews.Max.X, View.ViewRectWithSecondaryViews.Max.Y); int32 ResolveWidth = CVarWideCustomResolve.GetValueOnRenderThread(); if (NumSamples <= 1) { ResolveWidth = 0; } if (ResolveWidth != 0) { ResolveFilterWide(RHICmdList, GraphicsPSOInit, View.FeatureLevel, SceneColorTargetableRHI, SceneColorFMaskRHI, FIntPoint(0, 0), NumSamples, ResolveWidth, GResolveDummyVertexBuffer.VertexBufferRHI); } else { bool bArrayResolve = SceneColorTargetableRHI->GetDesc().IsTextureArray(); GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GetVertexDeclarationFVector4(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = bArrayResolve ? GetTypedVS<FHdrCustomResolveArrayVS>(View) : GetTypedVS<FHdrCustomResolveVS>(View); GraphicsPSOInit.PrimitiveType = PT_TriangleList; if (SceneColorFMaskRHI) { checkf(!bArrayResolve, TEXT("Array MSAA resolve is not supported for the FMask path")); if (NumSamples == 2) { TShaderMapRef<FHdrCustomResolveFMask2xPS> PixelShader(View.ShaderMap); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyPS(RHICmdList, PixelShader, SceneColorTargetableRHI, SceneColorFMaskRHI); } else if (NumSamples == 4) { TShaderMapRef<FHdrCustomResolveFMask4xPS> PixelShader(View.ShaderMap); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyPS(RHICmdList, PixelShader, SceneColorTargetableRHI, SceneColorFMaskRHI); } else if (NumSamples == 8) { TShaderMapRef<FHdrCustomResolveFMask8xPS> PixelShader(View.ShaderMap); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyPS(RHICmdList, PixelShader, SceneColorTargetableRHI, SceneColorFMaskRHI); } else { // Everything other than 2,4,8 samples is not implemented. checkNoEntry(); } } else { if (NumSamples == 2) { TChooseColorResolveShader<FHdrCustomResolve2xPS, FHdrCustomResolveArray2xPS>(RHICmdList, GraphicsPSOInit, View, bArrayResolve, SceneColorTargetableRHI); } else if (NumSamples == 4) { TChooseColorResolveShader<FHdrCustomResolve4xPS, FHdrCustomResolveArray4xPS>(RHICmdList, GraphicsPSOInit, View, bArrayResolve, SceneColorTargetableRHI); } else if (NumSamples == 8) { TChooseColorResolveShader<FHdrCustomResolve8xPS, FHdrCustomResolveArray8xPS>(RHICmdList, GraphicsPSOInit, View, bArrayResolve, SceneColorTargetableRHI); } else { // Everything other than 2,4,8 samples is not implemented. checkNoEntry(); } } RHICmdList.SetStreamSource(0, GResolveDummyVertexBuffer.VertexBufferRHI, 0); RHICmdList.DrawPrimitive(0, 1, 1); } RHICmdList.SetScissorRect(false, 0, 0, 0, 0); })
```

<a id="sym-1542221"></a>

## AddResolveSceneColorPass::__anon7f4b3a851902

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6282 · function

```
AddResolveSceneColorPass::__anon7f4b3a851902(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 6282–6385

```
6281 Захват лямбды — [&View, SceneColorTargetable, SceneColorFMask, NumSamples]
6283 Объявляет — FRHITexture* SceneColorTargetableRHI = SceneColorTargetable->GetRHI();
6284 Вызывает SceneColorTargetable->MarkResourceAsUsed()
6286 Объявляет — FRHIShaderResourceView* SceneColorFMaskRHI = nullptr;
6287 Если (SceneColorFMask)
6289   Вызывает SceneColorFMask->MarkResourceAsUsed()
6290   Записывает в SceneColorFMaskRHI значение SceneColorFMask->GetRHI()
6293 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
6294 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
6296 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
6297 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
6298 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
6300 Объявляет — const FIntPoint SceneColorExtent = SceneColorTargetable->Desc.Extent;
6303 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, SceneColorExtent.X, SceneColorExtent.Y, 1.0f)
6304 Вызывает RHICmdList.SetScissorRect(true, View.ViewRectWithSecondaryViews.Min.X, View.ViewRectWithSecondaryViews.Min.Y, View.ViewRectWithSecondaryViews.Max.X, View.ViewRectWithSecondaryViews.Max.Y)
6306 Объявляет — int32 ResolveWidth = CVarWideCustomResolve.GetValueOnRenderThread();
6308 Если (NumSamples <= 1)
6310   Записывает в ResolveWidth значение 0
6313 Если (ResolveWidth != 0)
6315   Вызывает ResolveFilterWide(RHICmdList, GraphicsPSOInit, View.FeatureLevel, SceneColorTargetableRHI, SceneColorFMaskRHI, FIntPoint(0, 0), NumSamples, ResolveWidth, GResolveDummyVertexBuffer.VertexBufferRHI)
6317 Иначе
6319   Объявляет — bool bArrayResolve = SceneColorTargetableRHI->GetDesc().IsTextureArray();
6321   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GetVertexDeclarationFVector4()
6322   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение bArrayResolve ? GetTypedVS<FHdrCustomResolveArrayVS>(View) : GetTypedVS<FHdrCustomResolveVS>(View)
6323   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
6325   Если (SceneColorFMaskRHI)
6327     Вызывает checkf(!bArrayResolve, TEXT("Array MSAA resolve is not supported for the FMask path"))
6329     Если (NumSamples == 2)
6331       Объявляет — TShaderMapRef<FHdrCustomResolveFMask2xPS> PixelShader(View.ShaderMap);
6332       Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
6334       Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
6335       Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, SceneColorTargetableRHI, SceneColorFMaskRHI)
6337     Иначе
6337       Если (NumSamples == 4)
6339         Объявляет — TShaderMapRef<FHdrCustomResolveFMask4xPS> PixelShader(View.ShaderMap);
6340         Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
6342         Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
6343         Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, SceneColorTargetableRHI, SceneColorFMaskRHI)
6345       Иначе
6345         Если (NumSamples == 8)
6347           Объявляет — TShaderMapRef<FHdrCustomResolveFMask8xPS> PixelShader(View.ShaderMap);
6348           Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
6350           Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
6351           Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, SceneColorTargetableRHI, SceneColorFMaskRHI)
6353         Иначе
6356           Вызывает checkNoEntry()
6359   Иначе
6361     Если (NumSamples == 2)
6363       Вызывает TChooseColorResolveShader<FHdrCustomResolve2xPS, FHdrCustomResolveArray2xPS>(RHICmdList, GraphicsPSOInit, View, bArrayResolve, SceneColorTargetableRHI)
6365     Иначе
6365       Если (NumSamples == 4)
6367         Вызывает TChooseColorResolveShader<FHdrCustomResolve4xPS, FHdrCustomResolveArray4xPS>(RHICmdList, GraphicsPSOInit, View, bArrayResolve, SceneColorTargetableRHI)
6369       Иначе
6369         Если (NumSamples == 8)
6371           Вызывает TChooseColorResolveShader<FHdrCustomResolve8xPS, FHdrCustomResolveArray8xPS>(RHICmdList, GraphicsPSOInit, View, bArrayResolve, SceneColorTargetableRHI)
6373         Иначе
6376           Вызывает checkNoEntry()
6380   Вызывает RHICmdList.SetStreamSource(0, GResolveDummyVertexBuffer.VertexBufferRHI, 0)
6381   Вызывает RHICmdList.DrawPrimitive(0, 1, 1)
6384 Вызывает RHICmdList.SetScissorRect(false, 0, 0, 0, 0)
```

<a id="sym-1542222"></a>

## AddResolveSceneColorPass

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6388 · function

```
void AddResolveSceneColorPass(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureMSAA SceneColor)
```

AST · строки 6388–6398

```
6390 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
6392   Объявляет — const FViewInfo& View = Views[ViewIndex];
6393   Если (View.ShouldRenderView())
6395     Вызывает AddResolveSceneColorPass(GraphBuilder, View, SceneColor)
```

<a id="sym-1542223"></a>

## __anon7f4b3a851a11::GetDepthResolveShader

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6408 · function

```
FRHIPixelShader * __anon7f4b3a851a11::GetDepthResolveShader(const FViewInfo & View,FShaderResourceParameter & UnresolvedSurfaceParameter)
```

AST · строки 6408–6413

```
6410 Объявляет — TShaderMapRef<ShaderType> ShaderRef(View.ShaderMap);
6411 Записывает в UnresolvedSurfaceParameter значение ShaderRef->UnresolvedSurface
6412 Возвращает ShaderRef.GetPixelShader()
```

<a id="sym-1542224"></a>

## __anon7f4b3a851a11::GetDepthResolveVS

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6416 · function

```
FRHIVertexShader * __anon7f4b3a851a11::GetDepthResolveVS(const FViewInfo & View,TShaderRef<FResolveVS> & OutShaderMapRef)
```

AST · строки 6416–6421

```
6418 Объявляет — TShaderMapRef<ShaderType> ShaderRef(View.ShaderMap);
6419 Записывает в OutShaderMapRef значение ShaderRef
6420 Возвращает ShaderRef.GetVertexShader()
```

<a id="sym-1542225"></a>

## AddResolveSceneDepthPass

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6424 · function

```
void AddResolveSceneDepthPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureMSAA SceneDepth)
```

AST · строки 6424–6524

```
6426 Вызывает check(SceneDepth.IsValid())
6428 Объявляет — const uint32 NumSamples = SceneDepth.Target->Desc.NumSamples;
6429 Объявляет — const EShaderPlatform CurrentShaderPlatform = GetFeatureLevelShaderPlatform(View.FeatureLevel);
6431 Если (NumSamples == 1 || !SceneDepth.IsSeparate() || EnumHasAnyFlags(SceneDepth.Target->Desc.Flags, TexCreate_Memoryless))
6434   Завершает вызов без значения
6437 Объявляет — FResolveRect ResolveRect(View.ViewRectWithSecondaryViews);
6438 Объявляет — const FIntPoint DepthExtent = SceneDepth.Resolve->Desc.Extent;
6440 Объявляет — FResolveSceneDepthParameters* PassParameters = GraphBuilder.AllocParameters<FResolveSceneDepthParameters>();
6441 Записывает в PassParameters->SceneDepth значение SceneDepth.Target
6442 Записывает в PassParameters->RenderTargets.DepthStencil значение FDepthStencilBinding(SceneDepth.Resolve, ERenderTargetLoadAction::ENoAction, ERenderTargetLoadAction::ENoAction, FExclusiveDepthStencil::DepthWrite_StencilWrite)
6444 Объявляет — FRDGTextureRef SourceTexture = SceneDepth.Target;
6446 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ResolveSceneDepth"), PassParameters, ERDGPassFlags::Raster, [&View, SourceTexture, NumSamples, DepthExtent, ResolveRect](FRDGAsyncTask, FRHICommandList& RHICmdList) { FRHITexture* SourceTextureRHI = SourceTexture->GetRHI(); SourceTexture->MarkResourceAsUsed(); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<true, CF_Always, true, CF_Always, SO_Zero, SO_Zero, SO_Zero, true, CF_Always, SO_Zero, SO_Zero, SO_Zero>::GetRHI(); RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, DepthExtent.X, DepthExtent.Y, 1.0f); bool bArrayResolve = SourceTextureRHI->GetDesc().IsTextureArray(); ensureMsgf(!bArrayResolve || (RHISupportsVertexShaderLayer(View.GetShaderPlatform()) && GRHISupportsArrayIndexFromAnyShader), TEXT("Resolving scene depth array requires support for outputting SV_RenderTargetArrayIndex from any shader.")); /** Chooses one of many ResolvePS variants */ auto ChoosePixelShader = [](const FViewInfo& View, bool bIsArrayResolve, int32 NumSamples, FShaderResourceParameter& UnresolvedSurfaceParameter) -> FRHIPixelShader* { if (LIKELY(!bIsArrayResolve)) { switch (NumSamples) { case 2: return GetDepthResolveShader<FResolveDepth2XPS>(View, UnresolvedSurfaceParameter); case 4: return GetDepthResolveShader<FResolveDepth4XPS>(View, UnresolvedSurfaceParameter); case 8: return GetDepthResolveShader<FResolveDepth8XPS>(View, UnresolvedSurfaceParameter); default: ensureMsgf(false, TEXT("Unsupported depth resolve for samples: %i.  Dynamic loop method isn't supported on all platforms.  Please add specific case."), NumSamples); return GetDepthResolveShader<FResolveDepthPS>(View, UnresolvedSurfaceParameter); } } else { switch (NumSamples) { case 2: return GetDepthResolveShader<FResolveDepthArray2XPS>(View, UnresolvedSurfaceParameter); case 4: return GetDepthResolveShader<FResolveDepthArray4XPS>(View, UnresolvedSurfaceParameter); case 8: return GetDepthResolveShader<FResolveDepthArray8XPS>(View, UnresolvedSurfaceParameter); default: ensureMsgf(false, TEXT("Unsupported depth resolve for samples: %i (texture array case).  Dynamic loop method isn't supported on all platforms.  Please add specific case."), NumSamples); return GetDepthResolveShader<FResolveDepthPS>(View, UnresolvedSurfaceParameter); } } // unreachable }; FShaderResourceParameter UnresolvedSurfaceParameter; FRHIPixelShader* ResolvePixelShader = ChoosePixelShader(View, bArrayResolve, NumSamples, UnresolvedSurfaceParameter); TShaderRef<FResolveVS> ResolveVertexShader; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI; GraphicsPSOInit.BoundShaderState.VertexShaderRHI = bArrayResolve ? GetDepthResolveVS<FResolveArrayVS>(View, ResolveVertexShader) : GetDepthResolveVS<FResolveVS>(View, ResolveVertexShader); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = ResolvePixelShader; GraphicsPSOInit.PrimitiveType = PT_TriangleStrip; SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); RHICmdList.SetBlendFactor(FLinearColor::White); FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters(); SetTextureParameter(BatchedParameters, UnresolvedSurfaceParameter, SourceTextureRHI); RHICmdList.SetBatchedShaderParameters(ResolvePixelShader, BatchedParameters); SetShaderParametersLegacyVS(RHICmdList, ResolveVertexShader, ResolveRect, ResolveRect, DepthExtent.X, DepthExtent.Y); RHICmdList.SetStreamSource(0, nullptr, 0); RHICmdList.DrawPrimitive(0, 2, bArrayResolve ? 2 : 1); })
```

<a id="sym-1542226"></a>

## AddResolveSceneDepthPass::__anon7f4b3a851b02

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6451 · function

```
AddResolveSceneDepthPass::__anon7f4b3a851b02(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 6451–6523

```
6450 Захват лямбды — [&View, SourceTexture, NumSamples, DepthExtent, ResolveRect]
6452 Объявляет — FRHITexture* SourceTextureRHI = SourceTexture->GetRHI();
6453 Вызывает SourceTexture->MarkResourceAsUsed()
6455 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
6456 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
6457 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
6458 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<FM_Solid, CM_None>::GetRHI()
6459 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<true, CF_Always, true, CF_Always, SO_Zero, SO_Zero, SO_Zero, true, CF_Always, SO_Zero, SO_Zero, SO_Zero>::GetRHI()
6461 Вызывает RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, DepthExtent.X, DepthExtent.Y, 1.0f)
6463 Объявляет — bool bArrayResolve = SourceTextureRHI->GetDesc().IsTextureArray();
6464 Вызывает ensureMsgf(!bArrayResolve || (RHISupportsVertexShaderLayer(View.GetShaderPlatform()) && GRHISupportsArrayIndexFromAnyShader), TEXT("Resolving scene depth array requires support for outputting SV_RenderTargetArrayIndex from any shader."))
6468 Объявляет — auto ChoosePixelShader = [](const FViewInfo& View, bool bIsArrayResolve, int32 NumSamples, FShaderResourceParameter& UnresolvedSurfaceParameter) -> FRHIPixelShader* { if (LIKELY(!bIsArrayResolve)) { switch (NumSamples) { case 2: return GetDepthResolveShader<FResolveDepth2XPS>(View, UnresolvedSurfaceParameter); case 4: return GetDepthResolveShader<FResolveDepth4XPS>(View, UnresolvedSurfaceParameter); case 8: return GetDepthResolveShader<FResolveDepth8XPS>(View, UnresolvedSurfaceParameter); default: ensureMsgf(false, TEXT("Unsupported depth resolve for samples: %i.  Dynamic loop method isn't supported on all platforms.  Please add specific case."), NumSamples); return GetDepthResolveShader<FResolveDepthPS>(View, UnresolvedSurfaceParameter); } } else { switch (NumSamples) { case 2: return GetDepthResolveShader<FResolveDepthArray2XPS>(View, UnresolvedSurfaceParameter); case 4: return GetDepthResolveShader<FResolveDepthArray4XPS>(View, UnresolvedSurfaceParameter); case 8: return GetDepthResolveShader<FResolveDepthArray8XPS>(View, UnresolvedSurfaceParameter); default: ensureMsgf(false, TEXT("Unsupported depth resolve for samples: %i (texture array case).  Dynamic loop method isn't supported on all platforms.  Please add specific case."), NumSamples); return GetDepthResolveShader<FResolveDepthPS>(View, UnresolvedSurfaceParameter); } } // unreachable };
6503 Объявляет — FShaderResourceParameter UnresolvedSurfaceParameter;
6504 Объявляет — FRHIPixelShader* ResolvePixelShader = ChoosePixelShader(View, bArrayResolve, NumSamples, UnresolvedSurfaceParameter);
6506 Объявляет — TShaderRef<FResolveVS> ResolveVertexShader;
6507 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GEmptyVertexDeclaration.VertexDeclarationRHI
6508 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение bArrayResolve ? GetDepthResolveVS<FResolveArrayVS>(View, ResolveVertexShader) : GetDepthResolveVS<FResolveVS>(View, ResolveVertexShader)
6509 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ResolvePixelShader
6510 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
6512 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
6513 Вызывает RHICmdList.SetBlendFactor(FLinearColor::White)
6515 Объявляет — FRHIBatchedShaderParameters& BatchedParameters = RHICmdList.GetScratchShaderParameters();
6516 Вызывает SetTextureParameter(BatchedParameters, UnresolvedSurfaceParameter, SourceTextureRHI)
6517 Вызывает RHICmdList.SetBatchedShaderParameters(ResolvePixelShader, BatchedParameters)
6519 Вызывает SetShaderParametersLegacyVS(RHICmdList, ResolveVertexShader, ResolveRect, ResolveRect, DepthExtent.X, DepthExtent.Y)
6521 Вызывает RHICmdList.SetStreamSource(0, nullptr, 0)
6522 Вызывает RHICmdList.DrawPrimitive(0, 2, bArrayResolve ? 2 : 1)
```

<a id="sym-1542227"></a>

## AddResolveSceneDepthPass::__anon7f4b3a851b02::__anon7f4b3a851c02

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6469 · function

```
FRHIPixelShader * AddResolveSceneDepthPass::__anon7f4b3a851b02::__anon7f4b3a851c02(const FViewInfo& View, bool bIsArrayResolve, int32 NumSamples, FShaderResourceParameter& UnresolvedSurfaceParameter)
```

Лямбда AST · строки 6469–6501

```
6468 Захват лямбды — []
6470 Если (LIKELY(!bIsArrayResolve))
6472   Выбор ветви — switch (NumSamples)
6474     Ветка 2
6475       Возвращает GetDepthResolveShader<FResolveDepth2XPS>(View, UnresolvedSurfaceParameter)
6476     Ветка 4
6477       Возвращает GetDepthResolveShader<FResolveDepth4XPS>(View, UnresolvedSurfaceParameter)
6478     Ветка 8
6479       Возвращает GetDepthResolveShader<FResolveDepth8XPS>(View, UnresolvedSurfaceParameter)
6480     Ветка default
6481       Вызывает ensureMsgf(false, TEXT("Unsupported depth resolve for samples: %i.  Dynamic loop method isn't supported on all platforms.  Please add specific case."), NumSamples)
6482       Возвращает GetDepthResolveShader<FResolveDepthPS>(View, UnresolvedSurfaceParameter)
6485 Иначе
6487   Выбор ветви — switch (NumSamples)
6489     Ветка 2
6490       Возвращает GetDepthResolveShader<FResolveDepthArray2XPS>(View, UnresolvedSurfaceParameter)
6491     Ветка 4
6492       Возвращает GetDepthResolveShader<FResolveDepthArray4XPS>(View, UnresolvedSurfaceParameter)
6493     Ветка 8
6494       Возвращает GetDepthResolveShader<FResolveDepthArray8XPS>(View, UnresolvedSurfaceParameter)
6495     Ветка default
6496       Вызывает ensureMsgf(false, TEXT("Unsupported depth resolve for samples: %i (texture array case).  Dynamic loop method isn't supported on all platforms.  Please add specific case."), NumSamples)
6497       Возвращает GetDepthResolveShader<FResolveDepthPS>(View, UnresolvedSurfaceParameter)
```

<a id="sym-1542228"></a>

## AddResolveSceneDepthPass

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6526 · function

```
void AddResolveSceneDepthPass(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureMSAA SceneDepth)
```

AST · строки 6526–6536

```
6528 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
6530   Объявляет — const FViewInfo& View = Views[ViewIndex];
6531   Если (View.ShouldRenderView())
6533     Вызывает AddResolveSceneDepthPass(GraphBuilder, View, SceneDepth)
```

<a id="sym-1542229"></a>

## VirtualTextureFeedbackBegin

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6538 · function

```
void VirtualTextureFeedbackBegin(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FIntPoint SceneTextureExtent)
```

AST · строки 6538–6545

```
6540 Объявляет — const uint32 FeedbackTileSize = Views.Num() > 0 ? Views[0].Family->VirtualTextureFeedbackFactor : 0;
6541 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = Views.Num() > 0 ? Views[0].GetFeatureLevel() : GMaxRHIFeatureLevel;
6542 Объявляет — static const bool bCanUseDebugMaterials = ShouldCompileODSCOnlyShaders();
6543 Объявляет — const bool bExtendFeedbackForDebug = Views.Num() > 0 ? Views[0].Family->EngineShowFlags.VisualizeVirtualTexture && bCanUseDebugMaterials : false;
6544 Вызывает VirtualTexture::BeginFeedback(GraphBuilder, SceneTextureExtent, FeedbackTileSize, bExtendFeedbackForDebug, FeatureLevel)
```

<a id="sym-1542230"></a>

## CreateHalfResolutionDepthCheckerboardMinMax

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6553 · function

```
FRDGTextureRef CreateHalfResolutionDepthCheckerboardMinMax(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureRef SceneDepthTexture)
```

AST · строки 6553–6573

```
6555 Объявляет — const uint32 DownscaleFactor = 2;
6556 Объявляет — const FIntPoint SmallDepthExtent = GetDownscaledExtent(SceneDepthTexture->Desc.Extent, DownscaleFactor);
6558 Объявляет — const ETextureCreateFlags NoFastClearFlags = (CVarHalfResDepthNoFastClear.GetValueOnAnyThread() != 0) ? TexCreate_NoFastClear : TexCreate_None;
6560 Объявляет — const FRDGTextureDesc SmallDepthDesc = FRDGTextureDesc::Create2D(SmallDepthExtent, PF_DepthStencil, FClearValueBinding::None, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource | NoFastClearFlags);
6561 Объявляет — FRDGTextureRef SmallDepthTexture = GraphBuilder.CreateTexture(SmallDepthDesc, TEXT("HalfResolutionDepthCheckerboardMinMax"));
6563 Перебор — for (const FViewInfo& View : Views)
6565   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
6567   Объявляет — const FScreenPassTexture SceneDepth(SceneDepthTexture, View.ViewRect);
6568   Объявляет — const FScreenPassRenderTarget SmallDepth(SmallDepthTexture, GetDownscaledRect(View.ViewRect, DownscaleFactor), View.DecayLoadAction(ERenderTargetLoadAction::ENoAction));
6569   Вызывает AddDownsampleDepthPass(GraphBuilder, View, SceneDepth, SmallDepth, EDownsampleDepthFilter::Checkerboard)
6572 Возвращает SmallDepthTexture
```

<a id="sym-1542231"></a>

## CreateQuarterResolutionDepthMinAndMax

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6575 · function

```
FRDGTextureRef CreateQuarterResolutionDepthMinAndMax(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureRef InputDepthTexture)
```

AST · строки 6575–6592

```
6577 Объявляет — const FIntPoint SmallDepthExtent = GetDownscaledExtent(InputDepthTexture->Desc.Extent, 2);
6578 Объявляет — const ETextureCreateFlags NoFastClearFlags = (CVarHalfResDepthNoFastClear.GetValueOnAnyThread() != 0) ? TexCreate_NoFastClear : TexCreate_None;
6579 Объявляет — const FRDGTextureDesc SmallTextureDesc = FRDGTextureDesc::Create2D(SmallDepthExtent, PF_G16R16F, FClearValueBinding::None, TexCreate_RenderTargetable | TexCreate_ShaderResource | NoFastClearFlags);
6580 Объявляет — FRDGTextureRef SmallTexture = GraphBuilder.CreateTexture(SmallTextureDesc, TEXT("HalfResolutionDepthMinAndMax"));
6582 Перебор — for (const FViewInfo& View : Views)
6584   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
6586   Объявляет — const FScreenPassTexture InputDepth(InputDepthTexture, GetDownscaledRect(View.ViewRect, 2));
6587   Объявляет — const FScreenPassRenderTarget SmallTextureRT(SmallTexture, GetDownscaledRect(InputDepth.ViewRect, 2), View.DecayLoadAction(ERenderTargetLoadAction::ENoAction));
6588   Вызывает AddDownsampleDepthPass(GraphBuilder, View, InputDepth, SmallTextureRT, EDownsampleDepthFilter::MinAndMaxDepth)
6591 Возвращает SmallTexture
```

<a id="sym-1542232"></a>

## CreateQuarterResolutionDepthMinAndMaxFromDepthTexture

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6594 · function

```
void CreateQuarterResolutionDepthMinAndMaxFromDepthTexture(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureRef DepthTexture,FRDGTextureRef & OutHalfResMinMax,FRDGTextureRef & OutQuarterResMinMax)
```

AST · строки 6594–6625

```
6596 Объявляет — const uint32 DownscaleFactor = 2;
6597 Объявляет — const ETextureCreateFlags NoFastClearFlags = (CVarHalfResDepthNoFastClear.GetValueOnAnyThread() != 0) ? TexCreate_NoFastClear : TexCreate_None;
6599 Объявляет — const FIntPoint HalfResMinMaxDepthExtent = GetDownscaledExtent(DepthTexture->Desc.Extent, DownscaleFactor);
6600 Объявляет — const FIntPoint QuarterResMinMaxDepthExtent = GetDownscaledExtent(HalfResMinMaxDepthExtent, DownscaleFactor);
6602 Объявляет — const FRDGTextureDesc HalfMinMaxDepthDesc = FRDGTextureDesc::Create2D(HalfResMinMaxDepthExtent, PF_G16R16F, FClearValueBinding::None, TexCreate_RenderTargetable | TexCreate_ShaderResource | NoFastClearFlags);
6603 Объявляет — const FRDGTextureDesc QuarterMinMaxDepthDesc= FRDGTextureDesc::Create2D(QuarterResMinMaxDepthExtent, PF_G16R16F, FClearValueBinding::None, TexCreate_RenderTargetable | TexCreate_ShaderResource | NoFastClearFlags);
6605 Записывает в OutHalfResMinMax значение GraphBuilder.CreateTexture(HalfMinMaxDepthDesc, TEXT("HalfResMinMaxDepthTexture"))
6606 Записывает в OutQuarterResMinMax значение GraphBuilder.CreateTexture(QuarterMinMaxDepthDesc, TEXT("QuarterResMinMaxDepthTexture"))
6608 Перебор — for (const FViewInfo& View : Views)
6610   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
6612   Объявляет — const FScreenPassTexture DepthPassTexture(DepthTexture, View.ViewRect);
6613   Объявляет — const FScreenPassRenderTarget HalfResDepthTexture(OutHalfResMinMax, GetDownscaledRect(View.ViewRect, DownscaleFactor), View.DecayLoadAction(ERenderTargetLoadAction::ENoAction));
6614   Вызывает AddDownsampleDepthPass(GraphBuilder, View, DepthPassTexture, HalfResDepthTexture, EDownsampleDepthFilter::MinAndMaxDepth)
6617 Перебор — for (const FViewInfo& View : Views)
6619   Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, View.GPUMask)
6621   Объявляет — const FScreenPassTexture HalfResDepthPassTexture(OutHalfResMinMax, GetDownscaledRect(View.ViewRect, DownscaleFactor));
6622   Объявляет — const FScreenPassRenderTarget QuarterResDepthTexture(OutQuarterResMinMax, GetDownscaledRect(GetDownscaledRect(View.ViewRect, DownscaleFactor), DownscaleFactor), View.DecayLoadAction(ERenderTargetLoadAction::ENoAction));
6623   Вызывает AddDownsampleDepthPass(GraphBuilder, View, HalfResDepthPassTexture, QuarterResDepthTexture, EDownsampleDepthFilter::MinAndMaxDepthFromMinAndMaxDepth)
```

<a id="sym-1542233"></a>

## IsDeferredPrimitiveAlphaHoldoutSupported

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6627 · function

```
bool IsDeferredPrimitiveAlphaHoldoutSupported()
```

Возвращает результат CVarPrimitiveAlphaHoldoutSupport.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6627–6631

```
6630 Возвращает CVarPrimitiveAlphaHoldoutSupport.GetValueOnRenderThread()
```

<a id="sym-1542234"></a>

## IsPrimitiveAlphaHoldoutEnabled

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6633 · function

```
bool IsPrimitiveAlphaHoldoutEnabled(const FViewInfo & View)
```

AST · строки 6633–6643

```
6636 Объявляет — const bool bSupportPrimitiveAlphaHoldout = View.Family->EngineShowFlags.PathTracing ? true : CVarPrimitiveAlphaHoldoutSupport.GetValueOnRenderThread();
6638 Возвращает bSupportPrimitiveAlphaHoldout && (GetFeatureLevelShadingPath(View.GetFeatureLevel()) != EShadingPath::Mobile) && IsPostProcessingWithAlphaChannelSupported() && View.Family->EngineShowFlags.AllowPrimitiveAlphaHoldout && !View.bIsReflectionCapture
```

<a id="sym-1542235"></a>

## IsPrimitiveAlphaHoldoutEnabledForAnyView

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6645 · function

```
bool IsPrimitiveAlphaHoldoutEnabledForAnyView(TArrayView<const FViewInfo> Views)
```

AST · строки 6645–6656

```
6647 Перебор — for (const FViewInfo& View : Views)
6649   Если (IsPrimitiveAlphaHoldoutEnabled(View))
6651     Возвращает true
6655 Возвращает false
```

<a id="sym-1542236"></a>

## SceneCaptureRequiresAlphaChannel

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6658 · function

```
bool SceneCaptureRequiresAlphaChannel(const FSceneView & View)
```

AST · строки 6658–6683

```
6661 Если (View.bIsPlanarReflection)
6663   Возвращает true
6666 Если (View.bIsSceneCapture)
6669   Если (View.CustomRenderPass)
6671     Возвращает View.CustomRenderPass->GetRenderOutput() != FCustomRenderPassBase::ERenderOutput::SceneDepth && View.CustomRenderPass->GetRenderOutput() != FCustomRenderPassBase::ERenderOutput::DeviceDepth && View.CustomRenderPass->GetRenderOutput() != FCustomRenderPassBase::ERenderOutput::SceneColorNoAlpha
6675   Иначе
6675     Если (View.Family)
6677       Возвращает View.Family->SceneCaptureSource != SCS_SceneDepth && View.Family->SceneCaptureSource != SCS_DeviceDepth && View.Family->SceneCaptureSource != SCS_SceneColorHDRNoAlpha
6682 Возвращает false
```

<a id="sym-1542237"></a>

## DoMaterialAndPrimitiveModifyMeshPosition

Source/Runtime/Renderer/Private/SceneRendering.cpp, строка 6685 · function

```
bool DoMaterialAndPrimitiveModifyMeshPosition(const FMaterial & Material,const FPrimitiveSceneProxy * PrimitiveSceneProxy)
```

AST · строки 6685–6694

```
6687 Объявляет — const bool bMaterialModifiesMeshPosition = Material.MaterialModifiesMeshPosition_RenderThread();
6688 Объявляет — const bool bPrimitiveAllowsWPOEvaluation = !ShouldOptimizedWPOAffectNonNaniteShaderSelection() || (PrimitiveSceneProxy && PrimitiveSceneProxy->EvaluateWorldPositionOffset());
6689 Объявляет — const bool bIsFirstPerson = PrimitiveSceneProxy && PrimitiveSceneProxy->IsFirstPerson();
6693 Возвращает (bMaterialModifiesMeshPosition && bPrimitiveAllowsWPOEvaluation) || bIsFirstPerson
```

<a id="sym-1542238"></a>

## FPersistentViewId::IsValid

Source/Runtime/Renderer/Private/SceneRendering.h, строка 187 · function

```
bool FPersistentViewId::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 187–187

```
187 Возвращает Index != INDEX_NONE
```

<a id="sym-1542239"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Renderer/Private/SceneRendering.h, строка 191 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSceneCapture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1542240"></a>

## ShouldUseStereoLumenOptimizations

Source/Runtime/Renderer/Private/SceneRendering.h, строка 198 · prototype

```
bool ShouldUseStereoLumenOptimizations()
```

Реализация для этой записи пока не установлена.

<a id="sym-1542241"></a>

## FMobileCSMVisibilityInfo::FMobileCSMVisibilityInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 221 · function

```
FMobileCSMVisibilityInfo::FMobileCSMVisibilityInfo()
```

AST · строки 221–222

```
221 Инициализирует — : bMobileDynamicCSMInUse(false), bAlwaysUseCSM(false)
222 Пустое тело функции.
```

<a id="sym-1542242"></a>

## FMobileCSMSubjectPrimitives::AddSubjectPrimitive

Source/Runtime/Renderer/Private/SceneRendering.h, строка 230 · function

```
void FMobileCSMSubjectPrimitives::AddSubjectPrimitive(const FPrimitiveSceneInfo * PrimitiveSceneInfo,int32 PrimitiveId)
```

AST · строки 230–239

```
232 Вызывает checkSlow(PrimitiveSceneInfo->GetIndex() == PrimitiveId)
233 Объявляет — const int32 PrimitiveIndex = PrimitiveSceneInfo->GetIndex();
234 Если (!ShadowSubjectPrimitivesEncountered[PrimitiveId])
236   Вызывает ShadowSubjectPrimitives.Add(PrimitiveSceneInfo)
237   Записывает в ShadowSubjectPrimitivesEncountered[PrimitiveId] значение true
```

<a id="sym-1542243"></a>

## FMobileCSMSubjectPrimitives::GetShadowSubjectPrimitives

Source/Runtime/Renderer/Private/SceneRendering.h, строка 242 · function

```
const TArray<const FPrimitiveSceneInfo *,SceneRenderingAllocator> & FMobileCSMSubjectPrimitives::GetShadowSubjectPrimitives() const
```

Границы Ctags · строки 242–245

```
244 Возвращает ShadowSubjectPrimitives
```

<a id="sym-1542244"></a>

## FMobileCSMSubjectPrimitives::InitShadowSubjectPrimitives

Source/Runtime/Renderer/Private/SceneRendering.h, строка 249 · function

```
void FMobileCSMSubjectPrimitives::InitShadowSubjectPrimitives(int32 PrimitiveCount)
```

Передаёт управление ShadowSubjectPrimitivesEncountered.Init с аргументами false, PrimitiveCount. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает ShadowSubjectPrimitivesEncountered.Init(false, PrimitiveCount)
```

<a id="sym-1542245"></a>

## FVisibleLightViewInfo::FVisibleLightViewInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 280 · function

```
FVisibleLightViewInfo::FVisibleLightViewInfo()
```

AST · строки 280–283

```
281 Инициализирует — : bInViewFrustum(false) , bInDrawRange(false)
283 Пустое тело функции.
```

<a id="sym-1542246"></a>

## FVisibleLightInfo::ContainsOnlyVirtualShadowMaps

Source/Runtime/Renderer/Private/SceneRendering.h, строка 309 · prototype

```
bool FVisibleLightInfo::ContainsOnlyVirtualShadowMaps() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542033)

Комментарий исходника

```
Returns true if the light has only virtual shadow maps (or no shadows at all), i.e. no conventional shadow maps that are allocated
```

<a id="sym-1542247"></a>

## FVisibleLightInfo::FindVirtualShadowMapShadowClipmapForView

Source/Runtime/Renderer/Private/SceneRendering.h, строка 311 · prototype

```
TSharedPtr<FVirtualShadowMapClipmap> FVisibleLightInfo::FindVirtualShadowMapShadowClipmapForView(const FViewInfo * View) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542031)

<a id="sym-1542248"></a>

## FVisibleLightInfo::GetVirtualShadowMapId

Source/Runtime/Renderer/Private/SceneRendering.h, строка 318 · prototype

```
int32 FVisibleLightInfo::GetVirtualShadowMapId(const FViewInfo * View) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542032)

Комментарий исходника

```
Prefer this to direct access of the VirtualShadowMapId member when a view is known.
For directional lights this will attempt to find a clipmap associated with the given view,
while the VirtualShadowMapId variable will simply be an arbitrary one of them if multiple exist.
```

<a id="sym-1542249"></a>

## FTranslucenyPrimCount::FTranslucenyPrimCount

Source/Runtime/Renderer/Private/SceneRendering.h, строка 330 · function

```
FTranslucenyPrimCount::FTranslucenyPrimCount()
```

AST · строки 330–337

```
332 Цикл — for(uint32 i = 0; i < ETranslucencyPass::TPT_MAX; ++i)
334   Записывает в Count[i] значение 0
335   Записывает в UseSceneColorCopyPerPass[i] значение false
```

<a id="sym-1542250"></a>

## FTranslucenyPrimCount::Append

Source/Runtime/Renderer/Private/SceneRendering.h, строка 340 · function

```
void FTranslucenyPrimCount::Append(const FTranslucenyPrimCount & InSrc)
```

AST · строки 340–347

```
342 Цикл — for(uint32 i = 0; i < ETranslucencyPass::TPT_MAX; ++i)
344   Обновляет Count[i] операцией += с InSrc.Count[i]
345   Обновляет UseSceneColorCopyPerPass[i] операцией |= с InSrc.UseSceneColorCopyPerPass[i]
```

<a id="sym-1542251"></a>

## FTranslucenyPrimCount::Add

Source/Runtime/Renderer/Private/SceneRendering.h, строка 350 · function

```
void FTranslucenyPrimCount::Add(ETranslucencyPass::Type InPass,bool bUseSceneColorCopy)
```

AST · строки 350–354

```
352 Операция — ++Count[InPass]
353 Обновляет UseSceneColorCopyPerPass[InPass] операцией |= с bUseSceneColorCopy
```

<a id="sym-1542252"></a>

## FTranslucenyPrimCount::Num

Source/Runtime/Renderer/Private/SceneRendering.h, строка 356 · function

```
int32 FTranslucenyPrimCount::Num(ETranslucencyPass::Type InPass) const
```

Возвращает результат индексирования Count значением InPass. Проверка допустимости индекса внутри оператора [] зависит от типа Count.

AST · строки 356–359

```
358 Возвращает Count[InPass]
```

<a id="sym-1542253"></a>

## FTranslucenyPrimCount::NumPrims

Source/Runtime/Renderer/Private/SceneRendering.h, строка 361 · function

```
int32 FTranslucenyPrimCount::NumPrims() const
```

AST · строки 361–369

```
363 Объявляет — int32 NumTotal = 0;
364 Цикл — for (uint32 PassIndex = 0; PassIndex < ETranslucencyPass::TPT_MAX; ++PassIndex)
366   Обновляет NumTotal операцией += с Count[PassIndex]
368 Возвращает NumTotal
```

<a id="sym-1542254"></a>

## FTranslucenyPrimCount::UseSceneColorCopy

Source/Runtime/Renderer/Private/SceneRendering.h, строка 371 · function

```
bool FTranslucenyPrimCount::UseSceneColorCopy(ETranslucencyPass::Type InPass) const
```

Возвращает результат индексирования UseSceneColorCopyPerPass значением InPass. Проверка допустимости индекса внутри оператора [] зависит от типа UseSceneColorCopyPerPass.

AST · строки 371–374

```
373 Возвращает UseSceneColorCopyPerPass[InPass]
```

<a id="sym-1542255"></a>

## FFrameBasedOcclusionQueryPool::FFrameBasedOcclusionQueryPool

Source/Runtime/Renderer/Private/SceneRendering.h, строка 388 · prototype

```
FFrameBasedOcclusionQueryPool::FFrameBasedOcclusionQueryPool()
```

Явное объявление · строки 388–388

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1542256"></a>

## FFrameBasedOcclusionQueryPool::AllocateQuery

Source/Runtime/Renderer/Private/SceneRendering.h, строка 390 · prototype

```
FRHIRenderQuery * FFrameBasedOcclusionQueryPool::AllocateQuery()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541417)

<a id="sym-1542257"></a>

## FFrameBasedOcclusionQueryPool::AdvanceFrame

Source/Runtime/Renderer/Private/SceneRendering.h, строка 393 · prototype

```
void FFrameBasedOcclusionQueryPool::AdvanceFrame(uint32 InOcclusionFrameCounter,uint32 InNumBufferedFrames,bool bStereoRoundRobin)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541418)

Комментарий исходника

```
Recycle queries that are (OcclusionFrameCounter - NumBufferedFrames) old or older
```

<a id="sym-1542258"></a>

## FFrameBasedOcclusionQueryPool::FFrameOcclusionQueries::FFrameOcclusionQueries

Source/Runtime/Renderer/Private/SceneRendering.h, строка 402 · function

```
FFrameBasedOcclusionQueryPool::FFrameOcclusionQueries::FFrameOcclusionQueries()
```

AST · строки 402–405

```
403 Инициализирует — : FirstFreeIndex(0) , OcclusionFrameCounter(0)
405 Пустое тело функции.
```

<a id="sym-1542259"></a>

## FOcclusionQueryBatcher::FOcclusionQueryBatcher

Source/Runtime/Renderer/Private/SceneRendering.h, строка 425 · prototype

```
FOcclusionQueryBatcher::FOcclusionQueryBatcher(class FSceneViewState * ViewState,uint32 InMaxBatchedPrimitives,uint32 InNumInstances)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541419)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1542260"></a>

## FOcclusionQueryBatcher::~FOcclusionQueryBatcher

Source/Runtime/Renderer/Private/SceneRendering.h, строка 428 · prototype

```
FOcclusionQueryBatcher::~FOcclusionQueryBatcher()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541420)

Комментарий исходника

```
Destructor.
```

<a id="sym-1542261"></a>

## FOcclusionQueryBatcher::HasBatches

Source/Runtime/Renderer/Private/SceneRendering.h, строка 431 · function

```
bool FOcclusionQueryBatcher::HasBatches(void) const
```

AST · строки 431–431

```
431 Возвращает (NumBatchedPrimitives > 0)
```

<a id="sym-1542262"></a>

## FOcclusionQueryBatcher::Flush

Source/Runtime/Renderer/Private/SceneRendering.h, строка 434 · prototype

```
void FOcclusionQueryBatcher::Flush(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541421)

Комментарий исходника

```
Renders the current batch and resets the batch state.
```

<a id="sym-1542263"></a>

## FOcclusionQueryBatcher::BatchPrimitive

Source/Runtime/Renderer/Private/SceneRendering.h, строка 440 · prototype

```
FRHIRenderQuery * FOcclusionQueryBatcher::BatchPrimitive(const FVector & BoundsOrigin,const FVector & BoundsBoxExtent,FGlobalDynamicVertexBuffer & DynamicVertexBuffer)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541422)

Комментарий исходника

```
Batches a primitive's occlusion query for rendering.
@param Bounds - The primitive's bounds.
```

<a id="sym-1542264"></a>

## FOcclusionQueryBatcher::GetNumBatchOcclusionQueries

Source/Runtime/Renderer/Private/SceneRendering.h, строка 441 · function

```
int32 FOcclusionQueryBatcher::GetNumBatchOcclusionQueries() const
```

Возвращает результат BatchOcclusionQueries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает BatchOcclusionQueries.Num()
```

<a id="sym-1542265"></a>

## FHZBOcclusionTester::FHZBOcclusionTester

Source/Runtime/Renderer/Private/SceneRendering.h, строка 476 · prototype

```
FHZBOcclusionTester::FHZBOcclusionTester()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541432)

<a id="sym-1542266"></a>

## FHZBOcclusionTester::~FHZBOcclusionTester

Source/Runtime/Renderer/Private/SceneRendering.h, строка 477 · prototype

```
FHZBOcclusionTester::~FHZBOcclusionTester()
```

Явное объявление · строки 477–477

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1542267"></a>

## FHZBOcclusionTester::InitRHI

Source/Runtime/Renderer/Private/SceneRendering.h, строка 480 · prototype

```
void FHZBOcclusionTester::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541437)

Комментарий исходника

```
FRenderResource interface
```

<a id="sym-1542268"></a>

## FHZBOcclusionTester::ReleaseRHI

Source/Runtime/Renderer/Private/SceneRendering.h, строка 481 · prototype

```
void FHZBOcclusionTester::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541438)

<a id="sym-1542269"></a>

## FHZBOcclusionTester::GetNum

Source/Runtime/Renderer/Private/SceneRendering.h, строка 483 · function

```
uint32 FHZBOcclusionTester::GetNum() const
```

Возвращает результат Primitives.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–483

```
483 Возвращает Primitives.Num()
```

<a id="sym-1542270"></a>

## FHZBOcclusionTester::AddBounds

Source/Runtime/Renderer/Private/SceneRendering.h, строка 485 · prototype

```
uint32 FHZBOcclusionTester::AddBounds(const FVector & BoundsOrigin,const FVector & BoundsExtent)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541439)

<a id="sym-1542271"></a>

## FHZBOcclusionTester::Submit

Source/Runtime/Renderer/Private/SceneRendering.h, строка 486 · prototype

```
void FHZBOcclusionTester::Submit(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

Реализация для этой записи пока не установлена.

<a id="sym-1542272"></a>

## FHZBOcclusionTester::MapResults

Source/Runtime/Renderer/Private/SceneRendering.h, строка 488 · prototype

```
void FHZBOcclusionTester::MapResults(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541440)

<a id="sym-1542273"></a>

## FHZBOcclusionTester::UnmapResults

Source/Runtime/Renderer/Private/SceneRendering.h, строка 489 · prototype

```
void FHZBOcclusionTester::UnmapResults(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541441)

<a id="sym-1542274"></a>

## FHZBOcclusionTester::IsVisible

Source/Runtime/Renderer/Private/SceneRendering.h, строка 490 · prototype

```
bool FHZBOcclusionTester::IsVisible(uint32 Index) const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541442)

<a id="sym-1542275"></a>

## FHZBOcclusionTester::IsValidFrame

Source/Runtime/Renderer/Private/SceneRendering.h, строка 492 · prototype

```
bool FHZBOcclusionTester::IsValidFrame(uint32 FrameNumber) const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541433)

<a id="sym-1542276"></a>

## FHZBOcclusionTester::SetValidFrameNumber

Source/Runtime/Renderer/Private/SceneRendering.h, строка 494 · prototype

```
void FHZBOcclusionTester::SetValidFrameNumber(uint32 FrameNumber)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541434)

<a id="sym-1542277"></a>

## FHZBOcclusionTester::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneRendering.h, строка 496 · prototype

```
uint64 FHZBOcclusionTester::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542830)

<a id="sym-1542278"></a>

## FHZBOcclusionTester::IsInvalidFrame

Source/Runtime/Renderer/Private/SceneRendering.h, строка 510 · prototype

```
bool FHZBOcclusionTester::IsInvalidFrame() const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541435)

<a id="sym-1542279"></a>

## FHZBOcclusionTester::SetInvalidFrameNumber

Source/Runtime/Renderer/Private/SceneRendering.h, строка 513 · prototype

```
void FHZBOcclusionTester::SetInvalidFrameNumber()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541436)

Комментарий исходника

```
set ValidFrameNumber to a number that cannot be set by SetValidFrameNumber so IsValidFrame will return false for any frame number
```

<a id="sym-1542280"></a>

## FParallelCommandListBindings::FParallelCommandListBindings

Source/Runtime/Renderer/Private/SceneRendering.h, строка 525 · function

```
FParallelCommandListBindings::FParallelCommandListBindings(ParameterStructType * ParameterStruct)
```

AST · строки 525–533

```
526 Инициализирует — : StaticUniformBuffers(GetStaticUniformBuffers(ParameterStruct)) , bHasRenderPassInfo(HasRenderPassInfo(ParameterStruct))
529 Если (bHasRenderPassInfo)
531   Записывает в RenderPassInfo значение GetRenderPassInfo(ParameterStruct)
```

<a id="sym-1542281"></a>

## FParallelCommandListBindings::SetOnCommandList

Source/Runtime/Renderer/Private/SceneRendering.h, строка 535 · function

```
void FParallelCommandListBindings::SetOnCommandList(FRHICommandList & RHICmdList) const
```

AST · строки 535–543

```
537 Если (bHasRenderPassInfo)
539   Вызывает RHICmdList.BeginRenderPass(RenderPassInfo, TEXT("Parallel"))
542 Вызывает RHICmdList.SetStaticUniformBuffers(StaticUniformBuffers)
```

<a id="sym-1542282"></a>

## FParallelCommandListSet::Dispatch

Source/Runtime/Renderer/Private/SceneRendering.h, строка 566 · prototype

```
void FParallelCommandListSet::Dispatch(bool bHighPriority=false)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542045)

Комментарий исходника

```
this must be called by deriving classes virtual destructor because it calls the virtual SetStateOnCommandList.
C++ will not do dynamic dispatch of virtual calls from destructors so we can't call it in the base class.
```

<a id="sym-1542283"></a>

## FParallelCommandListSet::AllocCommandList

Source/Runtime/Renderer/Private/SceneRendering.h, строка 567 · prototype

```
FRHICommandList * FParallelCommandListSet::AllocCommandList()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542044)

<a id="sym-1542284"></a>

## FParallelCommandListSet::FParallelCommandListSet

Source/Runtime/Renderer/Private/SceneRendering.h, строка 571 · prototype

```
FParallelCommandListSet::FParallelCommandListSet(const FRDGPass * InPass,const FViewInfo & InView,FRHICommandListImmediate & InParentCmdList,bool bHasRenderPasses=true)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542043)

<a id="sym-1542285"></a>

## FParallelCommandListSet::FParallelCommandListSet

Source/Runtime/Renderer/Private/SceneRendering.h, строка 573 · function

```
FParallelCommandListSet::FParallelCommandListSet(const FRDGPass * InPass,TStatId InExecuteStat,const FViewInfo & InView,FRHICommandListImmediate & InParentCmdList,bool bHasRenderPasses=true)
```

AST · строки 573–575

```
574 Инициализирует — : FParallelCommandListSet(InPass, InView, InParentCmdList, bHasRenderPasses)
575 Пустое тело функции.
```

<a id="sym-1542286"></a>

## FParallelCommandListSet::~FParallelCommandListSet

Source/Runtime/Renderer/Private/SceneRendering.h, строка 577 · prototype

```
FParallelCommandListSet::~FParallelCommandListSet()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542046)

<a id="sym-1542287"></a>

## FParallelCommandListSet::NumParallelCommandLists

Source/Runtime/Renderer/Private/SceneRendering.h, строка 579 · function

```
int32 FParallelCommandListSet::NumParallelCommandLists() const
```

Возвращает результат QueuedCommandLists.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает QueuedCommandLists.Num()
```

<a id="sym-1542288"></a>

## FParallelCommandListSet::NewParallelCommandList

Source/Runtime/Renderer/Private/SceneRendering.h, строка 584 · prototype

```
FRHICommandList * FParallelCommandListSet::NewParallelCommandList()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542047)

<a id="sym-1542289"></a>

## FParallelCommandListSet::GetPrereqs

Source/Runtime/Renderer/Private/SceneRendering.h, строка 586 · function

```
FGraphEventArray * FParallelCommandListSet::GetPrereqs()
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 586–589

```
588 Возвращает nullptr
```

<a id="sym-1542290"></a>

## FParallelCommandListSet::AddParallelCommandList

Source/Runtime/Renderer/Private/SceneRendering.h, строка 591 · prototype

```
void FParallelCommandListSet::AddParallelCommandList(FRHICommandList * CmdList)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542048)

<a id="sym-1542291"></a>

## FParallelCommandListSet::SetStateOnCommandList

Source/Runtime/Renderer/Private/SceneRendering.h, строка 593 · function

```
void FParallelCommandListSet::SetStateOnCommandList(FRHICommandList & CmdList)
```

AST · строки 593–593

```
593 Пустое тело функции.
```

<a id="sym-1542292"></a>

## FRDGParallelCommandListSet::FRDGParallelCommandListSet

Source/Runtime/Renderer/Private/SceneRendering.h, строка 599 · function

```
FRDGParallelCommandListSet::FRDGParallelCommandListSet(const FRDGPass * InPass,FRHICommandListImmediate & InParentCmdList,const FViewInfo & InView,const FParallelCommandListBindings & InBindings,float InViewportScale=1.0f)
```

AST · строки 599–608

```
605 Инициализирует — : FParallelCommandListSet(InPass, InView, InParentCmdList, InBindings.bHasRenderPassInfo) , Bindings(InBindings) , ViewportScale(InViewportScale)
608 Пустое тело функции.
```

<a id="sym-1542293"></a>

## FRDGParallelCommandListSet::FRDGParallelCommandListSet

Source/Runtime/Renderer/Private/SceneRendering.h, строка 610 · function

```
FRDGParallelCommandListSet::FRDGParallelCommandListSet(const FRDGPass * InPass,FRHICommandListImmediate & InParentCmdList,TStatId InStatId,const FViewInfo & InView,const FParallelCommandListBindings & InBindings,float InViewportScale=1.0f)
```

AST · строки 610–612

```
611 Инициализирует — : FRDGParallelCommandListSet(InPass, InParentCmdList, InView, InBindings, InViewportScale)
612 Пустое тело функции.
```

<a id="sym-1542294"></a>

## FRDGParallelCommandListSet::~FRDGParallelCommandListSet

Source/Runtime/Renderer/Private/SceneRendering.h, строка 614 · function

```
FRDGParallelCommandListSet::~FRDGParallelCommandListSet()
```

Передаёт управление Dispatch с аргументами bHighPriority. Сам вызов записан как отдельная инструкция.

AST · строки 614–617

```
616 Вызывает Dispatch(bHighPriority)
```

<a id="sym-1542295"></a>

## FRDGParallelCommandListSet::SetStateOnCommandList

Source/Runtime/Renderer/Private/SceneRendering.h, строка 619 · prototype

```
void FRDGParallelCommandListSet::SetStateOnCommandList(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542042)

<a id="sym-1542296"></a>

## FRDGParallelCommandListSet::SetHighPriority

Source/Runtime/Renderer/Private/SceneRendering.h, строка 621 · function

```
void FRDGParallelCommandListSet::SetHighPriority()
```

Выполняет присваивание bHighPriority из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 621–624

```
623 Записывает в bHighPriority значение true
```

<a id="sym-1542297"></a>

## FVolumeUpdateRegion::FVolumeUpdateRegion

Source/Runtime/Renderer/Private/SceneRendering.h, строка 645 · function

```
FVolumeUpdateRegion::FVolumeUpdateRegion()
```

AST · строки 645–647

```
645 Инициализирует — : UpdateType(VUT_All)
647 Пустое тело функции.
```

<a id="sym-1542298"></a>

## FClipmapUpdateBounds::FClipmapUpdateBounds

Source/Runtime/Renderer/Private/SceneRendering.h, строка 661 · function

```
FClipmapUpdateBounds::FClipmapUpdateBounds()
```

AST · строки 661–666

```
662 Инициализирует — : Center(0.0f, 0.0f, 0.0f) , bExpandByInfluenceRadius(false) , Extent(0.0f, 0.0f, 0.0f)
665 Пустое тело функции.
```

<a id="sym-1542299"></a>

## FClipmapUpdateBounds::FClipmapUpdateBounds

Source/Runtime/Renderer/Private/SceneRendering.h, строка 668 · function

```
FClipmapUpdateBounds::FClipmapUpdateBounds(const FVector & InCenter,const FVector & InExtent,bool bInExpandByInfluenceRadius)
```

AST · строки 668–673

```
669 Инициализирует — : Center(InCenter) , bExpandByInfluenceRadius(bInExpandByInfluenceRadius) , Extent(InExtent)
672 Пустое тело функции.
```

<a id="sym-1542300"></a>

## FGlobalDistanceFieldInfo::UpdateParameterData

Source/Runtime/Renderer/Private/SceneRendering.h, строка 723 · prototype

```
void FGlobalDistanceFieldInfo::UpdateParameterData(float MaxOcclusionDistance,bool bLumenEnabled,float LumenSceneViewDistance,FVector PreViewTranslation)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529995)

<a id="sym-1542301"></a>

## SHADER_PARAMETER

Source/Runtime/Renderer/Private/SceneRendering.h, строка 729 · prototype

```
FForwardLightUniformParameters, SHADER_PARAMETER(uint32,NumLocalLights)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1542302"></a>

## CreateDummyForwardDirLightShadowUniformBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 782 · prototype

```
TRDGUniformBufferRef<FForwardDirectionalLightShadowMapParameters> CreateDummyForwardDirLightShadowUniformBuffer(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532248)

<a id="sym-1542303"></a>

## SetDummyForwardLightUniformBufferOnViews

Source/Runtime/Renderer/Private/SceneRendering.h, строка 783 · prototype

```
void SetDummyForwardLightUniformBufferOnViews(FRDGBuilder & GraphBuilder,EShaderPlatform ShaderPlatform,TArray<FViewInfo> & Views)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532249)

<a id="sym-1542304"></a>

## FForwardLightingViewResources::SetUniformBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 788 · function

```
void FForwardLightingViewResources::SetUniformBuffer(TRDGUniformBufferRef<FForwardLightUniformParameters> UniformBuffer)
```

AST · строки 788–793

```
790 Вызывает check(UniformBuffer)
791 Записывает в ForwardLightUniformBuffer значение UniformBuffer
792 Записывает в ForwardLightUniformParameters значение UniformBuffer->GetContents()
```

<a id="sym-1542305"></a>

## FForwardLightingViewResources::SetShadowUniformBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 795 · function

```
void FForwardLightingViewResources::SetShadowUniformBuffer(TRDGUniformBufferRef<FForwardDirectionalLightShadowMapParameters> UniformBuffer)
```

AST · строки 795–800

```
797 Вызывает check(UniformBuffer)
798 Записывает в ForwardDirLightShadowUniformBuffer значение UniformBuffer
799 Записывает в ForwardDirLightShadowParameters значение UniformBuffer->GetContents()
```

<a id="sym-1542306"></a>

## SHADER_PARAMETER

Source/Runtime/Renderer/Private/SceneRendering.h, строка 824 · prototype

```
FVolumetricFogGlobalData, SHADER_PARAMETER(FIntVector,ViewGridSizeInt)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1542307"></a>

## FVolumetricFogViewResources::FVolumetricFogViewResources

Source/Runtime/Renderer/Private/SceneRendering.h, строка 860 · function

```
FVolumetricFogViewResources::FVolumetricFogViewResources()
```

AST · строки 860–861

```
861 Пустое тело функции.
```

<a id="sym-1542308"></a>

## FVolumetricFogViewResources::Release

Source/Runtime/Renderer/Private/SceneRendering.h, строка 863 · function

```
void FVolumetricFogViewResources::Release()
```

Выполняет присваивание IntegratedLightScatteringTexture из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 863–866

```
865 Записывает в IntegratedLightScatteringTexture значение nullptr
```

<a id="sym-1542309"></a>

## FVolumetricMeshBatch::FVolumetricMeshBatch

Source/Runtime/Renderer/Private/SceneRendering.h, строка 874 · function

```
FVolumetricMeshBatch::FVolumetricMeshBatch(const FMeshBatch * M,const FPrimitiveSceneProxy * P)
```

AST · строки 874–877

```
875 Инициализирует — : Mesh(M) , Proxy(P)
877 Пустое тело функции.
```

<a id="sym-1542310"></a>

## FVolumetricMeshBatch::operator ==

Source/Runtime/Renderer/Private/SceneRendering.h, строка 879 · function

```
bool FVolumetricMeshBatch::operator ==(const FVolumetricMeshBatch & rhs) const
```

AST · строки 879–882

```
881 Возвращает (Mesh->MeshIdInPrimitive == rhs.Mesh->MeshIdInPrimitive) && (Proxy == rhs.Proxy)
```

<a id="sym-1542311"></a>

## END_GLOBAL_SHADER_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/SceneRendering.h, строка 920 · prototype

```
END_GLOBAL_SHADER_PARAMETER_STRUCT()
```

Реализация для этой записи пока не установлена.

<a id="sym-1542312"></a>

## END_GLOBAL_SHADER_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/SceneRendering.h, строка 937 · prototype

```
END_GLOBAL_SHADER_PARAMETER_STRUCT()
```

Реализация для этой записи пока не установлена.

<a id="sym-1542313"></a>

## FTemporalAAHistory::SafeRelease

Source/Runtime/Renderer/Private/SceneRendering.h, строка 962 · function

```
void FTemporalAAHistory::SafeRelease()
```

AST · строки 962–965

```
964 Записывает в *this значение FTemporalAAHistory()
```

<a id="sym-1542314"></a>

## FTemporalAAHistory::IsValid

Source/Runtime/Renderer/Private/SceneRendering.h, строка 967 · function

```
bool FTemporalAAHistory::IsValid() const
```

AST · строки 967–970

```
969 Возвращает RT[0].IsValid()
```

<a id="sym-1542315"></a>

## FTemporalAAHistory::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneRendering.h, строка 972 · prototype

```
uint64 FTemporalAAHistory::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542833)

<a id="sym-1542316"></a>

## FTSRHistory::SafeRelease

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1007 · function

```
void FTSRHistory::SafeRelease()
```

AST · строки 1007–1010

```
1009 Записывает в *this значение FTSRHistory()
```

<a id="sym-1542317"></a>

## FTSRHistory::IsValid

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1012 · function

```
bool FTSRHistory::IsValid() const
```

Возвращает результат MetadataArray.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1012–1015

```
1014 Возвращает MetadataArray.IsValid()
```

<a id="sym-1542318"></a>

## FTSRHistory::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1017 · prototype

```
uint64 FTSRHistory::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542834)

<a id="sym-1542319"></a>

## FScreenSpaceDenoiserHistory::SafeRelease

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1036 · function

```
void FScreenSpaceDenoiserHistory::SafeRelease()
```

AST · строки 1036–1041

```
1038 Цикл — for (int32 i = 0; i < RTCount; i++)
1039   Вызывает RT[i].SafeRelease()
1040 Вызывает TileClassification.SafeRelease()
```

<a id="sym-1542320"></a>

## FScreenSpaceDenoiserHistory::IsValid

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1043 · function

```
bool FScreenSpaceDenoiserHistory::IsValid() const
```

AST · строки 1043–1046

```
1045 Возвращает RT[0].IsValid()
```

<a id="sym-1542321"></a>

## FScreenSpaceDenoiserHistory::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1048 · prototype

```
uint64 FScreenSpaceDenoiserHistory::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542835)

<a id="sym-1542322"></a>

## FGTAOTAAHistory::SafeRelease

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1066 · function

```
void FGTAOTAAHistory::SafeRelease()
```

Передаёт управление RT.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1066–1069

```
1068 Вызывает RT.SafeRelease()
```

<a id="sym-1542323"></a>

## FGTAOTAAHistory::IsValid

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1071 · function

```
bool FGTAOTAAHistory::IsValid() const
```

Возвращает результат RT.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1071–1074

```
1073 Возвращает RT.IsValid()
```

<a id="sym-1542324"></a>

## FPreviousViewInfo::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1203 · prototype

```
uint64 FPreviousViewInfo::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542836)

<a id="sym-1542325"></a>

## FRayTracingCullingParameters::Init

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1232 · prototype

```
void FRayTracingCullingParameters::Init(FViewInfo & View)
```

[Разбор связанной реализации](symbols-1540.md#sym-1539497)

<a id="sym-1542326"></a>

## FViewInfo::CreateMeshPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1407 · prototype

```
FParallelMeshDrawCommandPass * FViewInfo::CreateMeshPass(EMeshPass::Type MeshPass)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542053)

<a id="sym-1542327"></a>

## FViewInfo::GetLumenTranslucencyGIVolume

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1639 · function

```
const FLumenTranslucencyGIVolume & FViewInfo::GetLumenTranslucencyGIVolume() const
```

Границы Ctags · строки 1639–1647

```
1641 Если (UNLIKELY(bIsInstancedStereoEnabled && ShouldUseStereoLumenOptimizations() && IStereoRendering::IsASecondaryPass(StereoPass)))
1643   Возвращает GetPrimaryView()->LumenTranslucencyGIVolume
1646 Возвращает LumenTranslucencyGIVolume
```

<a id="sym-1542328"></a>

## FViewInfo::GetOwnLumenTranslucencyGIVolume

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1649 · function

```
FLumenTranslucencyGIVolume & FViewInfo::GetOwnLumenTranslucencyGIVolume()
```

Границы Ctags · строки 1649–1652

```
1651 Возвращает LumenTranslucencyGIVolume
```

<a id="sym-1542329"></a>

## FViewInfo::GetMegaLightsVolume

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1654 · function

```
const FMegaLightsVolume & FViewInfo::GetMegaLightsVolume() const
```

Границы Ctags · строки 1654–1657

```
1656 Возвращает MegaLightsVolume
```

<a id="sym-1542330"></a>

## FViewInfo::GetOwnMegaLightsVolume

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1659 · function

```
FMegaLightsVolume & FViewInfo::GetOwnMegaLightsVolume()
```

Границы Ctags · строки 1659–1662

```
1661 Возвращает MegaLightsVolume
```

<a id="sym-1542331"></a>

## FViewInfo::HasRayTracingScene

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1671 · prototype

```
bool FViewInfo::HasRayTracingScene() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542056)

<a id="sym-1542332"></a>

## FViewInfo::GetRayTracingSceneChecked

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1672 · prototype

```
FRHIRayTracingScene * FViewInfo::GetRayTracingSceneChecked(ERayTracingSceneLayer Layer) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542057)

<a id="sym-1542333"></a>

## FViewInfo::GetRayTracingSceneLayerViewChecked

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1673 · prototype

```
FRDGBufferSRVRef FViewInfo::GetRayTracingSceneLayerViewChecked(ERayTracingSceneLayer Layer) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542058)

<a id="sym-1542334"></a>

## FViewInfo::GetRayTracingInstanceHitCountUAV

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1675 · prototype

```
FRDGBufferUAVRef FViewInfo::GetRayTracingInstanceHitCountUAV(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542059)

<a id="sym-1542335"></a>

## FViewInfo::GetRayTracingSceneViewHandle

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1677 · prototype

```
const FRayTracingScene::FViewHandle & FViewInfo::GetRayTracingSceneViewHandle() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542060)

<a id="sym-1542336"></a>

## FViewInfo::SetRayTracingSceneViewHandle

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1679 · function

```
void FViewInfo::SetRayTracingSceneViewHandle(const FRayTracingScene::FViewHandle & InHandle)
```

AST · строки 1679–1683

```
1681 Вызывает checkf(!IStereoRendering::IsStereoEyePass(StereoPass) || !IStereoRendering::IsASecondaryPass(StereoPass), TEXT("Stereo views should share a single ray tracing scene view."))
1682 Записывает в RayTracingSceneViewHandle значение InHandle
```

<a id="sym-1542337"></a>

## FViewInfo::GetInlineRayTracingBindingDataBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1685 · function

```
FRDGBufferRef FViewInfo::GetInlineRayTracingBindingDataBuffer() const
```

AST · строки 1685–1688

```
1687 Возвращает InlineRayTracingBindingDataBuffer
```

<a id="sym-1542338"></a>

## FViewInfo::FViewInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1747 · prototype

```
FViewInfo::FViewInfo(const FSceneViewInitOptions & InitOptions)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542050)

Комментарий исходника

```
Initialization constructor. Passes all parameters to FSceneView constructor
```

<a id="sym-1542339"></a>

## FViewInfo::FViewInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1753 · prototype

```
FViewInfo::FViewInfo(const FSceneView * InView)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542051)

Комментарий исходника

```
Initialization constructor. 
@param InView - copy to init with
```

<a id="sym-1542340"></a>

## FViewInfo::~FViewInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1758 · prototype

```
FViewInfo::~FViewInfo()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542055)

Комментарий исходника

```
Destructor.
```

<a id="sym-1542341"></a>

## FViewInfo::VerifyMembersChecks

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1762 · prototype

```
bool FViewInfo::VerifyMembersChecks() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542061)

Комментарий исходника

```
Verifies all the assertions made on members.
```

<a id="sym-1542342"></a>

## FViewInfo::GetSecondaryViewRectSize

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1766 · prototype

```
FIntPoint FViewInfo::GetSecondaryViewRectSize() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542065)

Комментарий исходника

```
Returns the size of view rect after primary upscale ( == only with secondary screen percentage).
```

<a id="sym-1542343"></a>

## FViewInfo::GetSecondaryViewCropRect

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1769 · prototype

```
FIntRect FViewInfo::GetSecondaryViewCropRect() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542066)

Комментарий исходника

```
Returns the rectangle to crop to during the secondary upscale
```

<a id="sym-1542344"></a>

## FViewInfo::RequiresSecondaryUpscale

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1772 · function

```
bool FViewInfo::RequiresSecondaryUpscale() const
```

AST · строки 1772–1775

```
1774 Возвращает UnscaledViewRect.Size() != GetSecondaryViewRectSize() || GetSecondaryViewCropRect().Size() != GetSecondaryViewRectSize()
```

<a id="sym-1542345"></a>

## FViewInfo::UpdatePreExposure

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1778 · prototype

```
void FViewInfo::UpdatePreExposure()
```

[Разбор связанной реализации](symbols-1539.md#sym-1538033)

Комментарий исходника

```
Compute the pre-exposure of internal renderer resources.
```

<a id="sym-1542346"></a>

## FViewInfo::SetupUniformBufferParameters

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1781 · prototype

```
void FViewInfo::SetupUniformBufferParameters(const FViewMatrices & InViewMatrices,const FViewMatrices & InPrevViewMatrices,FBox * OutTranslucentCascadeBoundsArray,int32 NumTranslucentCascades,FViewUniformShaderParameters & ViewUniformShaderParameters) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542067)

Комментарий исходника

```
Creates ViewUniformShaderParameters given a set of view transforms.
```

<a id="sym-1542347"></a>

## FViewInfo::SetupUniformBufferParameters

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1789 · function

```
void FViewInfo::SetupUniformBufferParameters(FBox * OutTranslucentCascadeBoundsArray,int32 NumTranslucentCascades,FViewUniformShaderParameters & ViewUniformShaderParameters) const
```

Передаёт управление SetupUniformBufferParameters с аргументами  ViewMatrices, PrevViewInfo.ViewMatrices, OutTranslucentCascadeBoundsArray, NumTranslucentCascades, ViewUniformShaderParameters. Сам вызов записан как отдельная инструкция.

AST · строки 1789–1800

```
1794 Вызывает SetupUniformBufferParameters( ViewMatrices, PrevViewInfo.ViewMatrices, OutTranslucentCascadeBoundsArray, NumTranslucentCascades, ViewUniformShaderParameters)
```

<a id="sym-1542348"></a>

## FViewInfo::SetupDefaultGlobalDistanceFieldUniformBufferParameters

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1802 · prototype

```
void FViewInfo::SetupDefaultGlobalDistanceFieldUniformBufferParameters(FViewUniformShaderParameters & ViewUniformShaderParameters) const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530005)

<a id="sym-1542349"></a>

## FViewInfo::SetupGlobalDistanceFieldUniformBufferParameters

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1803 · prototype

```
void FViewInfo::SetupGlobalDistanceFieldUniformBufferParameters(FViewUniformShaderParameters & ViewUniformShaderParameters) const
```

[Разбор связанной реализации](symbols-1531.md#sym-1530006)

<a id="sym-1542350"></a>

## FViewInfo::SetupVolumetricFogUniformBufferParameters

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1804 · prototype

```
void FViewInfo::SetupVolumetricFogUniformBufferParameters(FViewUniformShaderParameters & ViewUniformShaderParameters) const
```

[Разбор связанной реализации](symbols-1548.md#sym-1547935)

<a id="sym-1542351"></a>

## FViewInfo::InitRHIResources

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1807 · prototype

```
void FViewInfo::InitRHIResources(uint32 OverrideNumMSAASamples=0)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542069)

Комментарий исходника

```
Initializes the RHI resources used by this view. OverrideNumMSAASamples can optionally override NumSceneColorMSAASamples (needed for editor views)
```

<a id="sym-1542352"></a>

## FViewInfo::CreateViewUniformBuffers

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1810 · prototype

```
void FViewInfo::CreateViewUniformBuffers(const FViewUniformShaderParameters & Params)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542070)

Комментарий исходника

```
Creates both ViewUniformBuffer and InstancedViewUniformBuffer (if needed).
```

<a id="sym-1542353"></a>

## FViewInfo::IsDistanceCulled

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1813 · prototype

```
bool FViewInfo::IsDistanceCulled(float DistanceSquared,float MinDrawDistance,float InMaxDrawDistance,const FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542997)

Комментарий исходника

```
Determines distance culling and fades if the state changes
```

<a id="sym-1542354"></a>

## FViewInfo::IsDistanceCulled_AnyThread

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1815 · prototype

```
bool FViewInfo::IsDistanceCulled_AnyThread(float DistanceSquared,float MinDrawDistance,float InMaxDrawDistance,const FPrimitiveSceneInfo * PrimitiveSceneInfo,bool & bOutMayBeFading,bool & bOutFadingIn) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542998)

<a id="sym-1542355"></a>

## FViewInfo::UpdatePrimitiveFadingState

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1818 · prototype

```
bool FViewInfo::UpdatePrimitiveFadingState(const FPrimitiveSceneInfo * PrimitiveSceneInfo,bool bFadingIn)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543014)

Комментарий исходника

```
@return - whether this primitive has completely faded out
```

<a id="sym-1542356"></a>

## FViewInfo::GetEyeAdaptationBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1822 · prototype

```
FRDGPooledBuffer * FViewInfo::GetEyeAdaptationBuffer(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542081)

<a id="sym-1542357"></a>

## FViewInfo::GetLastEyeAdaptationExposure

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1825 · prototype

```
float FViewInfo::GetLastEyeAdaptationExposure() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542086)

Комментарий исходника

```
Get the last valid exposure value for eye adaptation.
```

<a id="sym-1542358"></a>

## FViewInfo::GetLastAverageLocalExposure

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1828 · prototype

```
float FViewInfo::GetLastAverageLocalExposure() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542087)

Комментарий исходника

```
Get the last valid average local exposure value.
```

<a id="sym-1542359"></a>

## FViewInfo::GetLastAverageSceneLuminance

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1831 · prototype

```
float FViewInfo::GetLastAverageSceneLuminance() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542088)

Комментарий исходника

```
Get the last valid average scene luminance for eye adaptation (exposure compensation curve).
```

<a id="sym-1542360"></a>

## FViewInfo::SwapEyeAdaptationBuffers

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1834 · prototype

```
void FViewInfo::SwapEyeAdaptationBuffers() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542082)

Комментарий исходника

```
Swap the order of the two eye adaptation targets in the double buffer system
```

<a id="sym-1542361"></a>

## FViewInfo::UpdateEyeAdaptationLastExposureFromBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1837 · prototype

```
void FViewInfo::UpdateEyeAdaptationLastExposureFromBuffer() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542083)

Комментарий исходника

```
Update Last Exposure with the most recent available value
```

<a id="sym-1542362"></a>

## FViewInfo::EnqueueEyeAdaptationExposureBufferReadback

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1840 · prototype

```
void FViewInfo::EnqueueEyeAdaptationExposureBufferReadback(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542084)

Комментарий исходника

```
Enqueue a pass to readback current exposure
```

<a id="sym-1542363"></a>

## FViewInfo::ShouldUpdateEyeAdaptationBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1843 · prototype

```
bool FViewInfo::ShouldUpdateEyeAdaptationBuffer() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542085)

Комментарий исходника

```
Returns whether the current view should update the eye adaptation state
```

<a id="sym-1542364"></a>

## FViewInfo::SetValidTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1846 · prototype

```
void FViewInfo::SetValidTonemappingLUT() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542089)

Комментарий исходника

```
Informs sceneinfo that tonemapping LUT has queued commands to compute it at least once
```

<a id="sym-1542365"></a>

## FViewInfo::GetTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1850 · prototype

```
IPooledRenderTarget * FViewInfo::GetTonemappingLUT() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542090)

Комментарий исходника

```
Gets the tonemapping LUT texture, previously computed by the CombineLUTS post process,
for stereo rendering, this will force the post-processing to use the same texture for both eyes
```

<a id="sym-1542366"></a>

## FViewInfo::GetTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1854 · prototype

```
IPooledRenderTarget * FViewInfo::GetTonemappingLUT(FRHICommandList & RHICmdList,const int32 LUTSize,const bool bNeedFloatOutput) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542091)

Комментарий исходника

```
Gets the rendertarget that will be populated by CombineLUTS post process 
for stereo rendering, this will force the post-processing to use the same render target for both eyes
```

<a id="sym-1542367"></a>

## FViewInfo::GetInnerTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1857 · prototype

```
IPooledRenderTarget * FViewInfo::GetInnerTonemappingLUT(FRHICommandList & RHICmdList,const int32 LUTSize,const bool bNeedFloatOutput) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542092)

Комментарий исходника

```
Gets the other rendertarget that will be populated by CombineLUTS post process
```

<a id="sym-1542368"></a>

## FViewInfo::ClearInnerTonemappingLUT

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1859 · prototype

```
void FViewInfo::ClearInnerTonemappingLUT() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542093)

<a id="sym-1542369"></a>

## FViewInfo::IsFirstInFamily

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1861 · function

```
bool FViewInfo::IsFirstInFamily() const
```

AST · строки 1861–1864

```
1863 Возвращает Family->Views[0] == this
```

<a id="sym-1542370"></a>

## FViewInfo::IsLastInFamily

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1866 · function

```
bool FViewInfo::IsLastInFamily() const
```

AST · строки 1866–1869

```
1868 Возвращает Family->Views.Last() == this
```

<a id="sym-1542371"></a>

## FViewInfo::DecayLoadAction

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1871 · function

```
ERenderTargetLoadAction FViewInfo::DecayLoadAction(ERenderTargetLoadAction RequestedLoadAction) const
```

AST · строки 1871–1874

```
1873 Возвращает IsFirstInFamily() || Family->bMultiGPUForkAndJoin ? RequestedLoadAction : ERenderTargetLoadAction::ELoad
```

<a id="sym-1542372"></a>

## FViewInfo::ShouldRenderView

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1877 · function

```
bool FViewInfo::ShouldRenderView() const
```

AST · строки 1877–1895

```
1879 Если (bHasNoVisiblePrimitive)
1881   Возвращает false
1883 Иначе
1883   Если (!bIsSinglePassStereo)
1885     Возвращает true
1887   Иначе
1887     Если (bIsSinglePassStereo && !IStereoRendering::IsASecondaryPass(StereoPass))
1889       Возвращает true
1891     Иначе
1893       Возвращает false
```

<a id="sym-1542373"></a>

## FViewInfo::GetFamilyViewRect

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1898 · prototype

```
FIntRect FViewInfo::GetFamilyViewRect() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542071)

Комментарий исходника

```
Returns view rect for all views in the family (usable for atlased views only). Normally a union of their view rects
```

<a id="sym-1542374"></a>

## FViewInfo::GetUnscaledFamilyViewRect

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1901 · prototype

```
FIntRect FViewInfo::GetUnscaledFamilyViewRect() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542072)

Комментарий исходника

```
Similar to above, but returns the unscaled rect, ignoring dynamic resolution scaling
```

<a id="sym-1542375"></a>

## FViewInfo::BeginRenderView

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1904 · prototype

```
void FViewInfo::BeginRenderView() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542073)

Комментарий исходника

```
Prepares the view shader parameters for rendering and calls the persistent uniform buffer hooks.
```

<a id="sym-1542376"></a>

## FViewInfo::GetShaderParameters

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1907 · prototype

```
FViewShaderParameters FViewInfo::GetShaderParameters() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542074)

Комментарий исходника

```
Returns the set of view uniform buffers representing this view.
```

<a id="sym-1542377"></a>

## FViewInfo::GetPrimaryView

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1910 · prototype

```
const FViewInfo * FViewInfo::GetPrimaryView() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542075)

Комментарий исходника

```
Returns the primary view associated with the input view, or null if none exists.
```

<a id="sym-1542378"></a>

## FViewInfo::GetInstancedView

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1913 · function

```
const FViewInfo * FViewInfo::GetInstancedView() const
```

AST · строки 1913–1913

```
1913 Возвращает static_cast<const FViewInfo*>(GetInstancedSceneView())
```

<a id="sym-1542379"></a>

## FViewInfo::CreateSnapshot

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1916 · prototype

```
FViewInfo * FViewInfo::CreateSnapshot(EViewSnapshotType Type=EViewSnapshotType::Main) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542077)

Комментарий исходника

```
Create a snapshot of this view info on the scene allocator.
```

<a id="sym-1542380"></a>

## FViewInfo::Cleanup

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1918 · prototype

```
void FViewInfo::Cleanup()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542054)

<a id="sym-1542381"></a>

## FViewInfo::GetDynamicMeshElementRange

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1922 · prototype

```
FInt32Range FViewInfo::GetDynamicMeshElementRange(uint32 PrimitiveIndex) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542078)

Комментарий исходника

```
Get the range in DynamicMeshElements[] for a given PrimitiveIndex
@return range (start is inclusive, end is exclusive)
```

<a id="sym-1542382"></a>

## FViewInfo::GetSceneTexturesConfig

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1925 · prototype

```
const FSceneTexturesConfig & FViewInfo::GetSceneTexturesConfig() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542637)

Комментарий исходника

```
Get scene textures or config from the view family associated with this view
```

<a id="sym-1542383"></a>

## FViewInfo::GetSceneTextures

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1926 · prototype

```
const FSceneTextures & FViewInfo::GetSceneTextures() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542638)

<a id="sym-1542384"></a>

## FViewInfo::GetSceneTexturesChecked

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1927 · prototype

```
const FSceneTextures * FViewInfo::GetSceneTexturesChecked() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542639)

<a id="sym-1542385"></a>

## FViewInfo::GetSceneUniforms

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1929 · prototype

```
FSceneUniformBuffer & FViewInfo::GetSceneUniforms() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542640)

<a id="sym-1542386"></a>

## FViewInfo::GetVolumetricCloudTexture

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1931 · prototype

```
FRDGTextureRef FViewInfo::GetVolumetricCloudTexture(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542079)

<a id="sym-1542387"></a>

## FViewInfo::RequiresDebugMaterials

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1934 · prototype

```
bool FViewInfo::RequiresDebugMaterials() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542094)

Комментарий исходника

```
Return true if this view requires the use of debug material permutations.
```

<a id="sym-1542388"></a>

## FViewInfo::GetEyeAdaptationViewState

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1950 · prototype

```
FSceneViewState * FViewInfo::GetEyeAdaptationViewState() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542080)

<a id="sym-1542389"></a>

## FViewInfo::Init

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1953 · prototype

```
void FViewInfo::Init()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542052)

Комментарий исходника

```
Initialization that is common to the constructors.
```

<a id="sym-1542390"></a>

## FViewInfo::CalcTranslucencyLightingVolumeBounds

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1956 · prototype

```
void FViewInfo::CalcTranslucencyLightingVolumeBounds(FBox * InOutCascadeBoundsArray,int32 NumCascades) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545715)

Комментарий исходника

```
Calculates bounding boxes for the translucency lighting volume cascades.
```

<a id="sym-1542391"></a>

## FShadowMapRenderTargetsRefCounted::IsValid

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1973 · function

```
bool FShadowMapRenderTargetsRefCounted::IsValid() const
```

AST · строки 1973–1983

```
1975 Если (DepthTarget)
1977   Возвращает true
1979 Иначе
1981   Возвращает ColorTargets.Num() > 0
```

<a id="sym-1542392"></a>

## FShadowMapRenderTargetsRefCounted::GetSize

Source/Runtime/Renderer/Private/SceneRendering.h, строка 1985 · function

```
FIntPoint FShadowMapRenderTargetsRefCounted::GetSize() const
```

AST · строки 1985–2000

```
1987 Объявляет — const FPooledRenderTargetDesc* Desc = NULL;
1989 Если (DepthTarget)
1991   Записывает в Desc значение &DepthTarget->GetDesc()
1993 Иначе
1995   Вызывает check(ColorTargets.Num() > 0)
1996   Записывает в Desc значение &ColorTargets[0]->GetDesc()
1999 Возвращает Desc->Extent
```

<a id="sym-1542393"></a>

## FShadowMapRenderTargetsRefCounted::ComputeMemorySize

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2002 · function

```
int64 FShadowMapRenderTargetsRefCounted::ComputeMemorySize() const
```

AST · строки 2002–2017

```
2004 Объявляет — int64 MemorySize = 0;
2006 Цикл — for (int32 i = 0; i < ColorTargets.Num(); i++)
2008   Обновляет MemorySize операцией += с ColorTargets[i]->ComputeMemorySize()
2011 Если (DepthTarget)
2013   Обновляет MemorySize операцией += с DepthTarget->ComputeMemorySize()
2016 Возвращает MemorySize
```

<a id="sym-1542394"></a>

## FShadowMapRenderTargetsRefCounted::Release

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2019 · function

```
void FShadowMapRenderTargetsRefCounted::Release()
```

AST · строки 2019–2029

```
2021 Цикл — for (int32 i = 0; i < ColorTargets.Num(); i++)
2023   Записывает в ColorTargets[i] значение NULL
2026 Вызывает ColorTargets.Empty()
2028 Записывает в DepthTarget значение NULL
```

<a id="sym-1542395"></a>

## FSortedShadowMaps::Release

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2053 · prototype

```
void FSortedShadowMaps::Release()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542096)

<a id="sym-1542396"></a>

## FSortedShadowMaps::ComputeMemorySize

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2055 · function

```
int64 FSortedShadowMaps::ComputeMemorySize() const
```

AST · строки 2055–2077

```
2057 Объявляет — int64 MemorySize = 0;
2059 Цикл — for (int i = 0; i < ShadowMapAtlases.Num(); i++)
2061   Обновляет MemorySize операцией += с ShadowMapAtlases[i].RenderTargets.ComputeMemorySize()
2064 Цикл — for (int i = 0; i < ShadowMapCubemaps.Num(); i++)
2066   Обновляет MemorySize операцией += с ShadowMapCubemaps[i].RenderTargets.ComputeMemorySize()
2069 Обновляет MemorySize операцией += с PreshadowCache.RenderTargets.ComputeMemorySize()
2071 Цикл — for (int i = 0; i < TranslucencyShadowMapAtlases.Num(); i++)
2073   Обновляет MemorySize операцией += с TranslucencyShadowMapAtlases[i].RenderTargets.ComputeMemorySize()
2076 Возвращает MemorySize
```

<a id="sym-1542397"></a>

## FSortedShadowMaps::IsEmpty

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2079 · function

```
bool FSortedShadowMaps::IsEmpty() const
```

AST · строки 2079–2083

```
2081 Возвращает ShadowMapAtlases.IsEmpty() && ShadowMapCubemaps.IsEmpty() && PreshadowCache.Shadows.IsEmpty() && TranslucencyShadowMapAtlases.IsEmpty() && VirtualShadowMapShadows.IsEmpty() && CompleteShadowMapAtlases.IsEmpty()
```

<a id="sym-1542398"></a>

## FViewFamilyInfo::FViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2098 · prototype

```
FViewFamilyInfo::FViewFamilyInfo(const FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542099)

<a id="sym-1542399"></a>

## FViewFamilyInfo::FViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2099 · prototype

```
FViewFamilyInfo::FViewFamilyInfo(const FSceneViewFamily::ConstructionValues & CVS,const FViewFamilyInfo & MainViewFamily)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542100)

<a id="sym-1542400"></a>

## FViewFamilyInfo::~FViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2100 · prototype

```
FViewFamilyInfo::~FViewFamilyInfo()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542101)

<a id="sym-1542401"></a>

## FViewFamilyInfo::GetSceneTextures

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2108 · function

```
FSceneTextures & FViewFamilyInfo::GetSceneTextures()
```

Границы Ctags · строки 2108–2112

```
2110 Вызывает checkf(bIsViewFamilyInfo && SceneTextures->bIsSceneTexturesInitialized, TEXT("FSceneTextures was not initialized. Call FSceneTextures::InitializeViewFamily() first."))
2111 Возвращает *SceneTextures
```

<a id="sym-1542402"></a>

## FViewFamilyInfo::GetSceneTextures

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2114 · function

```
const FSceneTextures & FViewFamilyInfo::GetSceneTextures() const
```

Границы Ctags · строки 2114–2118

```
2116 Вызывает checkf(bIsViewFamilyInfo && SceneTextures->bIsSceneTexturesInitialized, TEXT("FSceneTextures was not initialized. Call FSceneTextures::InitializeViewFamily() first."))
2117 Возвращает *SceneTextures
```

<a id="sym-1542403"></a>

## FViewFamilyInfo::GetSceneTexturesChecked

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2120 · function

```
FSceneTextures * FViewFamilyInfo::GetSceneTexturesChecked()
```

AST · строки 2120–2123

```
2122 Возвращает bIsViewFamilyInfo && SceneTextures->bIsSceneTexturesInitialized ? SceneTextures : nullptr
```

<a id="sym-1542404"></a>

## FViewFamilyInfo::GetSceneTexturesChecked

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2125 · function

```
const FSceneTextures * FViewFamilyInfo::GetSceneTexturesChecked() const
```

AST · строки 2125–2128

```
2127 Возвращает bIsViewFamilyInfo && SceneTextures->bIsSceneTexturesInitialized ? SceneTextures : nullptr
```

<a id="sym-1542405"></a>

## FViewFamilyInfo::IsSceneTexturesOwner

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2130 · function

```
bool FViewFamilyInfo::IsSceneTexturesOwner() const
```

AST · строки 2130–2133

```
2132 Возвращает bIsViewFamilyInfo && SceneTextures->Owner == this
```

<a id="sym-1542406"></a>

## FSceneRendererBase::FSceneRendererBase

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2162 · function

```
FSceneRendererBase::FSceneRendererBase()
```

AST · строки 2162–2162

```
2162 Пустое тело функции.
```

<a id="sym-1542407"></a>

## FSceneRendererBase::FSceneRendererBase

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2163 · function

```
FSceneRendererBase::FSceneRendererBase(FScene & InScene)
```

AST · строки 2163–2163

```
2163 Инициализирует — : Scene(&InScene)
2163 Пустое тело функции.
```

<a id="sym-1542408"></a>

## FSceneRendererBase::SetActiveInstance

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2166 · prototype

```
void FSceneRendererBase::SetActiveInstance(FRDGBuilder & GraphBuilder,FSceneRendererBase * SceneRenderer)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542105)

Комментарий исходника

```
Helper functions to retrieve the currently active scene renderer from the GraphBuilder instance.
```

<a id="sym-1542409"></a>

## FSceneRendererBase::GetActiveInstance

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2167 · prototype

```
FSceneRendererBase * FSceneRendererBase::GetActiveInstance(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542106)

<a id="sym-1542410"></a>

## FSceneRendererBase::GetScene

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2170 · function

```
FScene * FSceneRendererBase::GetScene()
```

AST · строки 2170–2170

```
2170 Возвращает Scene
```

<a id="sym-1542411"></a>

## FSceneRendererBase::GetSceneUniforms

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2171 · function

```
const FSceneUniformBuffer & FSceneRendererBase::GetSceneUniforms() const
```

Границы Ctags · строки 2171–2171

```
2171 Возвращает SceneUniforms
```

<a id="sym-1542412"></a>

## FSceneRendererBase::GetSceneUniforms

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2172 · function

```
FSceneUniformBuffer & FSceneRendererBase::GetSceneUniforms()
```

Границы Ctags · строки 2172–2172

```
2172 Возвращает SceneUniforms
```

<a id="sym-1542413"></a>

## FSceneRendererBase::GetSceneUniformBufferRef

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2174 · function

```
TRDGUniformBufferRef<FSceneUniformParameters> FSceneRendererBase::GetSceneUniformBufferRef(FRDGBuilder & GraphBuilder)
```

AST · строки 2174–2177

```
2176 Возвращает GetSceneUniforms().GetBuffer(GraphBuilder)
```

<a id="sym-1542414"></a>

## FSceneRendererBase::InitSceneExtensionsRenderers

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2179 · function

```
void FSceneRendererBase::InitSceneExtensionsRenderers(const FEngineShowFlags & EngineShowFlags,bool bValidateCallbacks=false)
```

Передаёт управление SceneExtensionsRenderers.Begin с аргументами *this, EngineShowFlags, bValidateCallbacks. Сам вызов записан как отдельная инструкция.

AST · строки 2179–2182

```
2181 Вызывает SceneExtensionsRenderers.Begin(*this, EngineShowFlags, bValidateCallbacks)
```

<a id="sym-1542415"></a>

## FSceneRendererBase::GetSceneExtensionsRenderers

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2183 · function

```
FSceneExtensionsRenderers & FSceneRendererBase::GetSceneExtensionsRenderers()
```

Границы Ctags · строки 2183–2183

```
2183 Возвращает SceneExtensionsRenderers
```

<a id="sym-1542416"></a>

## FSceneRendererBase::GetSceneExtensionsRenderers

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2184 · function

```
const FSceneExtensionsRenderers & FSceneRendererBase::GetSceneExtensionsRenderers() const
```

Границы Ctags · строки 2184–2184

```
2184 Возвращает SceneExtensionsRenderers
```

<a id="sym-1542417"></a>

## FSceneRendererBase::GetViewFamily

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2193 · function

```
FViewFamilyInfo * FSceneRendererBase::GetViewFamily()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2193–2193

```
2193 Возвращает nullptr
```

<a id="sym-1542418"></a>

## FSceneRendererBase::GetDeferredShadingSceneRenderer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2201 · function

```
FDeferredShadingSceneRenderer * FSceneRendererBase::GetDeferredShadingSceneRenderer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2201–2201

```
2201 Возвращает nullptr
```

<a id="sym-1542419"></a>

## FSceneRendererBase::GetHZBViewRect

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2206 · prototype

```
FIntRect FSceneRendererBase::GetHZBViewRect(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542107)

Комментарий исходника

```
Utility function to retrieve from a View the appropriate ViewRect used to create an HZB
```

<a id="sym-1542420"></a>

## FSceneRenderer::FCustomRenderPassInfo::FCustomRenderPassInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2230 · prototype

```
FSceneRenderer::FCustomRenderPassInfo::FCustomRenderPassInfo(const FSceneViewFamily::ConstructionValues & CVS)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542102)

<a id="sym-1542421"></a>

## FSceneRenderer::FCustomRenderPassInfo::FCustomRenderPassInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2231 · prototype

```
FSceneRenderer::FCustomRenderPassInfo::FCustomRenderPassInfo(const FSceneViewFamily::ConstructionValues & CVS,const FViewFamilyInfo & MainViewFamily)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542103)

<a id="sym-1542422"></a>

## FSceneRenderer::IsHeadLink

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2256 · function

```
bool FSceneRenderer::IsHeadLink() const
```

Результат определяет оператор == для левого операнда Link.Head и правого операнда this.

AST · строки 2256–2256

```
2256 Возвращает Link.Head == this
```

<a id="sym-1542423"></a>

## FSceneRenderer::EnumerateLinkedViews

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2259 · function

```
void FSceneRenderer::EnumerateLinkedViews(LambdaType && Lambda,const FSceneView * ViewToSkip=nullptr)
```

AST · строки 2259–2274

```
2261 Цикл — for (FSceneRenderer* Renderer = Link.Head; Renderer; Renderer = Renderer->Link.Next)
2263   Перебор — for (FViewInfo& View : Renderer->Views)
2265     Если (ViewToSkip != &View)
2267       Если (!Lambda(View))
2269         Завершает вызов без значения
```

<a id="sym-1542424"></a>

## FSceneRenderer::EnumerateLinkedViewFamilies

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2277 · function

```
void FSceneRenderer::EnumerateLinkedViewFamilies(LambdaType && Lambda,const FSceneViewFamily * ViewFamilyToSkip=nullptr)
```

AST · строки 2277–2289

```
2279 Цикл — for (FSceneRenderer* Renderer = Link.Head; Renderer; Renderer = Renderer->Link.Next)
2281   Если (ViewFamilyToSkip != &Renderer->ViewFamily)
2283     Если (!Lambda(Renderer->ViewFamily))
2285       Завершает вызов без значения
```

<a id="sym-1542425"></a>

## FSceneRenderer::FSceneRenderer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2330 · prototype

```
FSceneRenderer::FSceneRenderer(const FSceneViewFamily * InViewFamily,FHitProxyConsumer * HitProxyConsumer)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542108)

<a id="sym-1542426"></a>

## FSceneRenderer::~FSceneRenderer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2331 · prototype

```
FSceneRenderer::~FSceneRenderer()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542129)

<a id="sym-1542427"></a>

## FSceneRenderer::GetShadowInvalidatingInstancesInterface

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2334 · prototype

```
UE::Renderer::Private::IShadowInvalidatingInstances * FSceneRenderer::GetShadowInvalidatingInstancesInterface(const FSceneView * SceneView)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542142)

Комментарий исходника

```
ISceneRenderer interface
```

<a id="sym-1542428"></a>

## FSceneRenderer::GetViewFamily

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2337 · function

```
FViewFamilyInfo * FSceneRenderer::GetViewFamily()
```

Применяет унарный оператор & к ViewFamily и возвращает результат.

AST · строки 2337–2337

```
2337 Возвращает &ViewFamily
```

<a id="sym-1542429"></a>

## FSceneRenderer::Render

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2340 · prototype

```
void FSceneRenderer::Render(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs * SceneUpdateInputs)
```

Явное объявление · строки 2340–2340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1542430"></a>

## FSceneRenderer::RenderHitProxies

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2341 · function

```
void FSceneRenderer::RenderHitProxies(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs * SceneUpdateInputs)
```

AST · строки 2341–2341

```
2341 Пустое тело функции.
```

<a id="sym-1542431"></a>

## FSceneRenderer::ShouldRenderVelocities

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2342 · function

```
bool FSceneRenderer::ShouldRenderVelocities() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2342–2342

```
2342 Возвращает false
```

<a id="sym-1542432"></a>

## FSceneRenderer::ShouldRenderPrePass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2343 · function

```
bool FSceneRenderer::ShouldRenderPrePass() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2343–2343

```
2343 Возвращает false
```

<a id="sym-1542433"></a>

## FSceneRenderer::ShouldRenderNanite

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2344 · function

```
bool FSceneRenderer::ShouldRenderNanite() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2344–2344

```
2344 Возвращает false
```

<a id="sym-1542434"></a>

## FSceneRenderer::AllowSimpleLights

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2345 · prototype

```
bool FSceneRenderer::AllowSimpleLights() const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532573)

<a id="sym-1542435"></a>

## FSceneRenderer::PrepareViewRectsForRendering

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2348 · prototype

```
void FSceneRenderer::PrepareViewRectsForRendering()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542113)

Комментарий исходника

```
Setups FViewInfo::ViewRect according to ViewFamilly's ScreenPercentageInterface.
```

<a id="sym-1542436"></a>

## FSceneRenderer::ComputeGPUMasks

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2356 · prototype

```
void FSceneRenderer::ComputeGPUMasks(FRHICommandListImmediate * RHICmdList)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542116)

Комментарий исходника

```
Assigns the view GPU masks and initializes RenderTargetGPUMask.  RHICmdList is only required if alternate frame rendering
is active, and must be called in the render thread in that case, otherwise it can be called earlier.  Computing the masks
early is used to optimize handling of cross GPU fences (see PreallocateCrossGPUFences).
```

<a id="sym-1542437"></a>

## FSceneRenderer::PreallocateCrossGPUFences

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2360 · prototype

```
void FSceneRenderer::PreallocateCrossGPUFences(TConstArrayView<FSceneRenderer * > SceneRenderers)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542120)

Комментарий исходника

```
Logic to update render targets across all GPUs
```

<a id="sym-1542438"></a>

## FSceneRenderer::DoCrossGPUTransfers

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2361 · prototype

```
void FSceneRenderer::DoCrossGPUTransfers(FRDGBuilder & GraphBuilder,FRDGTextureRef ViewFamilyTexture,TArrayView<FViewInfo> InViews,bool bCrossGPUTransferFencesDefer,FRHIGPUMask RenderTargetGPUMask,class FCrossGPUTransfersDeferred * TransfersDeferred)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542121)

<a id="sym-1542439"></a>

## FSceneRenderer::FlushCrossGPUTransfers

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2362 · prototype

```
void FSceneRenderer::FlushCrossGPUTransfers(FRDGBuilder & GraphBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1542440"></a>

## FSceneRenderer::FlushCrossGPUFences

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2363 · prototype

```
void FSceneRenderer::FlushCrossGPUFences(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542126)

<a id="sym-1542441"></a>

## FSceneRenderer::DoOcclusionQueries

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2365 · prototype

```
bool FSceneRenderer::DoOcclusionQueries() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542995)

<a id="sym-1542442"></a>

## FSceneRenderer::FenceOcclusionTests

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2367 · prototype

```
void FSceneRenderer::FenceOcclusionTests(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541456)

<a id="sym-1542443"></a>

## FSceneRenderer::WaitOcclusionTests

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2368 · prototype

```
void FSceneRenderer::WaitOcclusionTests(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541458)

<a id="sym-1542444"></a>

## FSceneRenderer::ShouldDumpMeshDrawCommandInstancingStats

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2373 · function

```
bool FSceneRenderer::ShouldDumpMeshDrawCommandInstancingStats() const
```

AST · строки 2373–2373

```
2373 Возвращает bDumpMeshDrawCommandInstancingStats
```

<a id="sym-1542445"></a>

## FSceneRenderer::ShouldCompositeEditorPrimitives

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2385 · prototype

```
bool FSceneRenderer::ShouldCompositeEditorPrimitives(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542139)

Комментарий исходника

```
Whether or not to composite editor objects onto the scene as a post processing step

@param View The view to test against

@return true if compositing is needed
```

<a id="sym-1542446"></a>

## FSceneRenderer::ApplyResolutionFraction

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2388 · prototype

```
FIntPoint FSceneRenderer::ApplyResolutionFraction(const FIntPoint & UnscaledViewSize,float ResolutionFraction)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542109)

Комментарий исходника

```
Apply the ResolutionFraction on ViewSize, taking into account renderer's requirements.
```

<a id="sym-1542447"></a>

## FSceneRenderer::QuantizeViewRectMin

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2391 · prototype

```
FIntPoint FSceneRenderer::QuantizeViewRectMin(const FIntPoint & ViewRectMin)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542110)

Комментарий исходника

```
Quantize the ViewRect.Min according to various renderer's downscale requirements.
```

<a id="sym-1542448"></a>

## FSceneRenderer::GetDesiredInternalBufferSize

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2396 · prototype

```
FIntPoint FSceneRenderer::GetDesiredInternalBufferSize(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542111)

Комментарий исходника

```
Get the desired buffer size from the view family's ResolutionFraction upperbound.
Can be called on game thread or render thread.
```

<a id="sym-1542449"></a>

## FSceneRenderer::ForkScreenPercentageInterface

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2399 · function

```
ISceneViewFamilyScreenPercentage * FSceneRenderer::ForkScreenPercentageInterface(const ISceneViewFamilyScreenPercentage * ScreenPercentageInterface,FSceneViewFamily & ForkedViewFamily)
```

Возвращает результат ScreenPercentageInterface->Fork_GameThread с аргументами ForkedViewFamily. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2399–2403

```
2402 Возвращает ScreenPercentageInterface->Fork_GameThread(ForkedViewFamily)
```

<a id="sym-1542450"></a>

## FSceneRenderer::GetRefractionQuality

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2405 · prototype

```
int32 FSceneRenderer::GetRefractionQuality(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529188)

<a id="sym-1542451"></a>

## FSceneRenderer::RenderSkyAtmosphereInternal

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2408 · prototype

```
void FSceneRenderer::RenderSkyAtmosphereInternal(FRDGBuilder & GraphBuilder,const FSceneTextureShaderParameters & SceneTextures,FSkyAtmosphereRenderContext & SkyRenderContext)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544880)

Комментарий исходника

```
Common function to render a sky using shared LUT resources from any view point (if not using the SkyView and AerialPerspective textures).
```

<a id="sym-1542452"></a>

## FSceneRenderer::RenderVolumetricCloudsInternal

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2414 · prototype

```
void FSceneRenderer::RenderVolumetricCloudsInternal(FRDGBuilder & GraphBuilder,FCloudRenderContext & CloudRC,FInstanceCullingManager & InstanceCullingManager,const FIntPoint & CloudViewportSize)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547829)

Комментарий исходника

```
Common function to render a cloud layer using shared LUT resources.
```

<a id="sym-1542453"></a>

## FSceneRenderer::SetStereoViewport

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2417 · prototype

```
void FSceneRenderer::SetStereoViewport(FRHICommandList & RHICmdList,const FViewInfo & View,float ViewportScale=1.0f)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542215)

Комментарий исходника

```
Sets the stereo-compatible RHI viewport. If the view doesn't requires stereo rendering, the standard viewport is set.
```

<a id="sym-1542454"></a>

## FSceneRenderer::GetGPUSceneDynamicContext

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2419 · function

```
FGPUSceneDynamicContext & FSceneRenderer::GetGPUSceneDynamicContext()
```

Границы Ctags · строки 2419–2419

```
2419 Возвращает GPUSceneDynamicContext
```

<a id="sym-1542455"></a>

## FSceneRenderer::VoxelizeFogVolumePrimitives

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2421 · prototype

```
void FSceneRenderer::VoxelizeFogVolumePrimitives(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FVolumetricFogIntegrationParameterData & IntegrationData,FIntVector VolumetricFogGridSize,FVector GridZParams,float VolumetricFogDistance,bool bVoxelizeEmissive)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1770](symbols-1548.md#sym-1547938)

<a id="sym-1542456"></a>

## FSceneRenderer::RenderLightFunctionForVolumetricFog

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2430 · prototype

```
void FSceneRenderer::RenderLightFunctionForVolumetricFog(FRDGBuilder & GraphBuilder,FViewInfo & View,const FSceneTextures & SceneTextures,FIntVector VolumetricFogGridSize,float VolumetricFogMaxDistance,FLightSceneInfo * DirectionalLightSceneInfo,FMatrix44f & OutLightFunctionTranslatedWorldToShadow,FRDGTexture * & OutLightFunctionTexture)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1685](symbols-1548.md#sym-1547938)

<a id="sym-1542457"></a>

## FSceneRenderer::RenderLocalLightsForVolumetricFog

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2440 · prototype

```
void FSceneRenderer::RenderLocalLightsForVolumetricFog(FRDGBuilder & GraphBuilder,FViewInfo & View,int32 ViewIndex,bool bUseTemporalReprojection,const struct FVolumetricFogIntegrationParameterData & IntegrationData,const FExponentialHeightFogSceneInfo & FogInfo,FIntVector VolumetricFogGridSize,FVector GridZParams,const FRDGTextureDesc & VolumeDesc,FRDGTextureRef ConservativeDepthTexture,TConstArrayView<const FLightSceneInfo * > LightsToInject,TConstArrayView<const FLightSceneInfo * > RayTracedLightsToInject,FRDGTexture * & OutLocalShadowedLightScattering)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547913)

<a id="sym-1542458"></a>

## FSceneRenderer::RenderCapsuleShadowsForMovableSkylight

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2455 · prototype

```
void FSceneRenderer::RenderCapsuleShadowsForMovableSkylight(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureRef & BentNormalOutput) const
```

[Разбор связанной реализации](symbols-1529.md#sym-1528032)

Комментарий исходника

```
Renders capsule shadows for movable skylights, using the cone of visibility (bent normal) from DFAO.
```

<a id="sym-1542459"></a>

## FSceneRenderer::RenderDistanceFieldAOScreenGrid

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2461 · prototype

```
void FSceneRenderer::RenderDistanceFieldAOScreenGrid(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures,const FViewInfo & View,const FDistanceFieldCulledObjectBufferParameters & CulledObjectBufferParameters,FRDGBufferRef ObjectTilesIndirectArguments,const FTileIntersectionParameters & TileIntersectionParameters,const FDistanceFieldAOParameters & Parameters,FRDGTextureRef DistanceFieldNormal,FRDGTextureRef & OutDynamicBentNormalAO)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529066)

Комментарий исходника

```
Render Ambient Occlusion using mesh distance fields on a screen based grid.
```

<a id="sym-1542460"></a>

## FSceneRenderer::RenderDistanceFieldLighting

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2473 · prototype

```
void FSceneRenderer::RenderDistanceFieldLighting(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures,const class FDistanceFieldAOParameters & Parameters,TArray<FRDGTextureRef> & OutDynamicBentNormalAOTextures,bool bModulateToSceneColor,bool bVisualizeAmbientOcclusion,bool bModulateToScreenSpaceAO=false)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528936)

Комментарий исходника

```
Render Ambient Occlusion using mesh distance fields and the surface cache, which supports dynamic rigid meshes.
```

<a id="sym-1542461"></a>

## FSceneRenderer::SetupVolumetricFog

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2482 · prototype

```
void FSceneRenderer::SetupVolumetricFog()
```

[Разбор связанной реализации](symbols-1548.md#sym-1547937)

<a id="sym-1542462"></a>

## FSceneRenderer::ShouldRenderVolumetricFog

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2484 · prototype

```
bool FSceneRenderer::ShouldRenderVolumetricFog() const
```

[Разбор связанной реализации](symbols-1548.md#sym-1547936)

<a id="sym-1542463"></a>

## FSceneRenderer::ComputeVolumetricFog

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2485 · prototype

```
void FSceneRenderer::ComputeVolumetricFog(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547938)

<a id="sym-1542464"></a>

## FSceneRenderer::IsLumenEnabled

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2487 · function

```
bool FSceneRenderer::IsLumenEnabled(const FViewInfo & View) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2487–2487

```
2487 Возвращает false
```

<a id="sym-1542465"></a>

## FSceneRenderer::IsLumenGIEnabled

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2488 · function

```
bool FSceneRenderer::IsLumenGIEnabled(const FViewInfo & View) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2488–2488

```
2488 Возвращает false
```

<a id="sym-1542466"></a>

## FSceneRenderer::AnyViewHasGIMethodSupportingDFAO

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2489 · function

```
bool FSceneRenderer::AnyViewHasGIMethodSupportingDFAO() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2489–2489

```
2489 Возвращает true
```

<a id="sym-1542467"></a>

## FSceneRenderer::GetLightNameForDrawEvent

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2492 · prototype

```
void FSceneRenderer::GetLightNameForDrawEvent(const FLightSceneProxy * LightProxy,FString & LightNameWithLevel)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532570)

Комментарий исходника

```
Gets a readable light name for use with a draw event.
```

<a id="sym-1542468"></a>

## FSceneRenderer::GetActiveSceneTextures

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2494 · function

```
FSceneTextures & FSceneRenderer::GetActiveSceneTextures()
```

Возвращает результат ViewFamily.GetSceneTextures без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2494–2494

```
2494 Возвращает ViewFamily.GetSceneTextures()
```

<a id="sym-1542469"></a>

## FSceneRenderer::GetActiveSceneTexturesConfig

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2495 · function

```
FSceneTexturesConfig & FSceneRenderer::GetActiveSceneTexturesConfig()
```

Границы Ctags · строки 2495–2495

```
2495 Возвращает ViewFamily.SceneTexturesConfig
```

<a id="sym-1542470"></a>

## FSceneRenderer::GetActiveSceneTextures

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2497 · function

```
const FSceneTextures & FSceneRenderer::GetActiveSceneTextures() const
```

Возвращает результат ViewFamily.GetSceneTextures без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2497–2497

```
2497 Возвращает ViewFamily.GetSceneTextures()
```

<a id="sym-1542471"></a>

## FSceneRenderer::GetActiveSceneTexturesConfig

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2498 · function

```
const FSceneTexturesConfig & FSceneRenderer::GetActiveSceneTexturesConfig() const
```

Границы Ctags · строки 2498–2498

```
2498 Возвращает ViewFamily.SceneTexturesConfig
```

<a id="sym-1542472"></a>

## FSceneRenderer::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2500 · prototype

```
FSceneRenderer::DECLARE_MULTICAST_DELEGATE_OneParam(FSceneOnScreenMessagesDelegate,FScreenMessageWriter &)
```

Явное объявление · строки 2500–2500

```
Объявляет многоадресный делегат. Аргументы объявления — (FSceneOnScreenMessagesDelegate,FScreenMessageWriter &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1542473"></a>

## FSceneRenderer::GetSceneViews

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2503 · function

```
TConstStridedView<FSceneView> FSceneRenderer::GetSceneViews() const
```

AST · строки 2503–2503

```
2503 Возвращает MakeStridedViewOfBase<const FSceneView>(MakeArrayView(Views))
```

<a id="sym-1542474"></a>

## FSceneRenderer::IsRenderingStereo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2509 · function

```
bool FSceneRenderer::IsRenderingStereo() const
```

AST · строки 2509–2512

```
2511 Возвращает Views.Num() == 2 && IStereoRendering::IsASecondaryView(Views[1])
```

<a id="sym-1542475"></a>

## FSceneRenderer::IsShadowCached

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2534 · prototype

```
bool FSceneRenderer::IsShadowCached(FProjectedShadowInfo * ProjectedShadowInfo) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543706)

<a id="sym-1542476"></a>

## FSceneRenderer::GetGPUMaskForShadow

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2535 · prototype

```
FRHIGPUMask FSceneRenderer::GetGPUMaskForShadow(FProjectedShadowInfo * ProjectedShadowInfo) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543707)

<a id="sym-1542477"></a>

## FSceneRenderer::GetRendererOutput

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2551 · prototype

```
ERendererOutput FSceneRenderer::GetRendererOutput() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542112)

<a id="sym-1542478"></a>

## FSceneRenderer::BeginInitDynamicShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2553 · prototype

```
FDynamicShadowsTaskData * FSceneRenderer::BeginInitDynamicShadows(FRDGBuilder & GraphBuilder,bool bRunningEarly,IVisibilityTaskData * VisibilityTaskData,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544144)

<a id="sym-1542479"></a>

## FSceneRenderer::FinishInitDynamicShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2554 · prototype

```
void FSceneRenderer::FinishInitDynamicShadows(FRDGBuilder & GraphBuilder,FDynamicShadowsTaskData * TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544145)

<a id="sym-1542480"></a>

## FSceneRenderer::FinishDynamicShadowMeshPassSetup

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2555 · prototype

```
void FSceneRenderer::FinishDynamicShadowMeshPassSetup(FRDGBuilder & GraphBuilder,FDynamicShadowsTaskData * TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544146)

<a id="sym-1542481"></a>

## FSceneRenderer::InitDynamicShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2556 · prototype

```
FDynamicShadowsTaskData * FSceneRenderer::InitDynamicShadows(FRDGBuilder & GraphBuilder,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544147)

<a id="sym-1542482"></a>

## FSceneRenderer::CreateDynamicShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2558 · prototype

```
void FSceneRenderer::CreateDynamicShadows(FDynamicShadowsTaskData & TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544138)

<a id="sym-1542483"></a>

## FSceneRenderer::FilterDynamicShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2559 · prototype

```
void FSceneRenderer::FilterDynamicShadows(FDynamicShadowsTaskData & TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544141)

<a id="sym-1542484"></a>

## FSceneRenderer::SetupMeshPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2562 · prototype

```
void FSceneRenderer::SetupMeshPass(FViewInfo & View,FExclusiveDepthStencil::Type BasePassDepthStencilAccess,FViewCommands & ViewCommands,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542138)

<a id="sym-1542485"></a>

## FSceneRenderer::RenderShadowProjections

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2564 · prototype

```
void FSceneRenderer::RenderShadowProjections(FRDGBuilder & GraphBuilder,FRDGTextureRef OutputTexture,const FMinimalSceneTextures & SceneTextures,const FLightSceneProxy * LightSceneProxy,TArrayView<const FProjectedShadowInfo * const> Shadows,bool bSubPixelShadow,bool bProjectingForForwardShading)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543790)

<a id="sym-1542486"></a>

## FSceneRenderer::RenderShadowProjections

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2574 · prototype

```
void FSceneRenderer::RenderShadowProjections(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,FRDGTextureRef ScreenShadowMaskTexture,FRDGTextureRef ScreenShadowMaskSubPixelTexture,const FLightSceneInfo * LightSceneInfo,bool bProjectingForForwardShading)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543791)

<a id="sym-1542487"></a>

## FSceneRenderer::BeginAsyncDistanceFieldShadowProjections

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2582 · prototype

```
void FSceneRenderer::BeginAsyncDistanceFieldShadowProjections(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,const FDynamicShadowsTaskData * TaskData) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543793)

<a id="sym-1542488"></a>

## FSceneRenderer::GetCachedPreshadow

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2588 · prototype

```
TRefCountPtr<FProjectedShadowInfo> FSceneRenderer::GetCachedPreshadow(const FLightPrimitiveInteraction * InParentInteraction,const FProjectedShadowInitializer & Initializer,const FBoxSphereBounds & Bounds,uint32 InResolutionX)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544069)

Комментарий исходника

```
Finds a matching cached preshadow, if one exists.
```

<a id="sym-1542489"></a>

## FSceneRenderer::CreatePerObjectProjectedShadow

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2595 · prototype

```
void FSceneRenderer::CreatePerObjectProjectedShadow(FDynamicShadowsTaskData & TaskData,FLightPrimitiveInteraction * Interaction,bool bCreateTranslucentObjectShadow,bool bCreateInsetObjectShadow,const TArray<FProjectedShadowInfo *,SceneRenderingAllocator> & ViewDependentWholeSceneShadows,TArray<FProjectedShadowInfo *,SceneRenderingAllocator> & OutPreShadows)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544075)

Комментарий исходника

```
Creates a per object projected shadow for the given interaction.
```

<a id="sym-1542490"></a>

## FSceneRenderer::SetupInteractionShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2604 · prototype

```
void FSceneRenderer::SetupInteractionShadows(FDynamicShadowsTaskData & TaskData,FLightPrimitiveInteraction * Interaction,FVisibleLightInfo & VisibleLightInfo,bool bStaticSceneOnly,const TArray<FProjectedShadowInfo *,SceneRenderingAllocator> & ViewDependentWholeSceneShadows,TArray<FProjectedShadowInfo *,SceneRenderingAllocator> & PreShadows)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544073)

Комментарий исходника

```
Creates shadows for the given interaction.
```

<a id="sym-1542491"></a>

## FSceneRenderer::AddViewDependentWholeSceneShadowsForView

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2613 · prototype

```
void FSceneRenderer::AddViewDependentWholeSceneShadowsForView(TArray<FProjectedShadowInfo *,SceneRenderingAllocator> & ShadowInfos,TArray<FProjectedShadowInfo *,SceneRenderingAllocator> & ShadowInfosThatNeedCulling,FVisibleLightInfo & VisibleLightInfo,FLightSceneInfo & LightSceneInfo,int64 CachedShadowMapsSize,uint32 & NumCSMCachesUpdatedThisFrame)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544125)

Комментарий исходника

```
Generates FProjectedShadowInfos for all wholesceneshadows on the given light.
```

<a id="sym-1542492"></a>

## FSceneRenderer::AllocateShadowDepthTargets

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2621 · prototype

```
void FSceneRenderer::AllocateShadowDepthTargets(FDynamicShadowsTaskData & TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544126)

<a id="sym-1542493"></a>

## FSceneRenderer::AllocateAtlasedShadowDepthTargets

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2623 · prototype

```
void FSceneRenderer::AllocateAtlasedShadowDepthTargets(FRHICommandListBase & RHICmdList,TConstArrayView<FProjectedShadowInfo * > Shadows,TArray<FSortedShadowMapAtlas,SceneRenderingAllocator> & OutAtlases)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544129)

<a id="sym-1542494"></a>

## FSceneRenderer::AllocateCachedShadowDepthTargets

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2625 · prototype

```
void FSceneRenderer::AllocateCachedShadowDepthTargets(FRHICommandListBase & RHICmdList,TConstArrayView<FProjectedShadowInfo * > CachedShadows)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544133)

<a id="sym-1542495"></a>

## FSceneRenderer::AllocateCSMDepthTargets

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2627 · prototype

```
void FSceneRenderer::AllocateCSMDepthTargets(FRHICommandListBase & RHICmdList,TConstArrayView<FProjectedShadowInfo * > WholeSceneDirectionalShadows,TArray<FSortedShadowMapAtlas,SceneRenderingAllocator> & OutAtlases)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544134)

<a id="sym-1542496"></a>

## FSceneRenderer::AllocateOnePassPointLightDepthTargets

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2629 · prototype

```
void FSceneRenderer::AllocateOnePassPointLightDepthTargets(FRHICommandListBase & RHICmdList,TConstArrayView<FProjectedShadowInfo * > WholeScenePointShadows)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544135)

<a id="sym-1542497"></a>

## FSceneRenderer::AllocateTranslucentShadowDepthTargets

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2631 · prototype

```
void FSceneRenderer::AllocateTranslucentShadowDepthTargets(FRHICommandListBase & RHICmdList,TConstArrayView<FProjectedShadowInfo * > TranslucentShadows)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544137)

<a id="sym-1542498"></a>

## FSceneRenderer::AllocateMobileCSMAndSpotLightShadowDepthTargets

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2633 · prototype

```
void FSceneRenderer::AllocateMobileCSMAndSpotLightShadowDepthTargets(FRHICommandListBase & RHICmdList,TConstArrayView<FProjectedShadowInfo * > MobileCSMAndSpotLightShadows)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544148)

<a id="sym-1542499"></a>

## FSceneRenderer::CheckForProjectedShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2641 · prototype

```
bool FSceneRenderer::CheckForProjectedShadows(const FLightSceneInfo * LightSceneInfo) const
```

[Разбор связанной реализации](symbols-1544.md#sym-1543789)

Комментарий исходника

```
Used by RenderLights to figure out if projected shadows need to be rendered to the attenuation buffer.
Or to render a given shadowdepth map for forward rendering.

@param LightSceneInfo Represents the current light
@return true if anything needs to be rendered
```

<a id="sym-1542500"></a>

## FSceneRenderer::BeginGatherShadowPrimitives

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2644 · prototype

```
void FSceneRenderer::BeginGatherShadowPrimitives(FDynamicShadowsTaskData * TaskData,IVisibilityTaskData * VisibilityTaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544116)

Комментарий исходника

```
Gathers the list of primitives used to draw various shadow types
```

<a id="sym-1542501"></a>

## FSceneRenderer::FinishGatherShadowPrimitives

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2645 · prototype

```
void FSceneRenderer::FinishGatherShadowPrimitives(FDynamicShadowsTaskData * TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544121)

<a id="sym-1542502"></a>

## FSceneRenderer::RenderShadowDepthMaps

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2647 · prototype

```
void FSceneRenderer::RenderShadowDepthMaps(FRDGBuilder & GraphBuilder,FDynamicShadowsTaskData * DynamicShadowsTaskData,FInstanceCullingManager & InstanceCullingManager,FRDGExternalAccessQueue & ExternalAccessQueue)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543718)

<a id="sym-1542503"></a>

## FSceneRenderer::RenderShadowDepthMapAtlases

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2649 · prototype

```
void FSceneRenderer::RenderShadowDepthMapAtlases(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543715)

<a id="sym-1542504"></a>

## FSceneRenderer::CreateWholeSceneProjectedShadow

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2655 · prototype

```
void FSceneRenderer::CreateWholeSceneProjectedShadow(FDynamicShadowsTaskData & TaskData,FLightSceneInfo * LightSceneInfo,int64 CachedShadowMapsSize,uint32 & NumPointShadowCachesUpdatedThisFrame,uint32 & NumSpotShadowCachesUpdatedThisFrame)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544090)

Комментарий исходника

```
Creates a projected shadow for all primitives affected by a light.
@param LightSceneInfo - The light to create a shadow for.
```

<a id="sym-1542505"></a>

## FSceneRenderer::UpdatePreshadowCache

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2658 · prototype

```
void FSceneRenderer::UpdatePreshadowCache()
```

[Разбор связанной реализации](symbols-1545.md#sym-1544071)

Комментарий исходника

```
Updates the preshadow cache, allocating new preshadows that can fit and evicting old ones.
```

<a id="sym-1542506"></a>

## FSceneRenderer::GatherSimpleLights

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2661 · prototype

```
void FSceneRenderer::GatherSimpleLights(const FSceneViewFamily & ViewFamily,const TArray<FViewInfo> & Views,FSimpleLightArray & SimpleLights)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532569)

Комментарий исходника

```
Gathers simple lights from visible primtives in the passed in views.
```

<a id="sym-1542507"></a>

## FSceneRenderer::InitProjectedShadowVisibility

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2664 · prototype

```
void FSceneRenderer::InitProjectedShadowVisibility(FDynamicShadowsTaskData & TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544092)

Комментарий исходника

```
Calculates projected shadow visibility.
```

<a id="sym-1542508"></a>

## FSceneRenderer::DrawDebugShadowFrustum

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2667 · prototype

```
void FSceneRenderer::DrawDebugShadowFrustum(FViewInfo & View,FProjectedShadowInfo & ProjectedShadowInfo)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544093)

Комментарий исходника

```
Adds a debug shadow frustum to the views primitive draw interface.
```

<a id="sym-1542509"></a>

## FSceneRenderer::GatherShadowDynamicMeshElements

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2670 · prototype

```
void FSceneRenderer::GatherShadowDynamicMeshElements(FDynamicShadowsTaskData & TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544094)

Комментарий исходника

```
Gathers dynamic mesh elements for all shadows.
```

<a id="sym-1542510"></a>

## FSceneRenderer::RenderCapsuleDirectShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2673 · prototype

```
bool FSceneRenderer::RenderCapsuleDirectShadows(FRDGBuilder & GraphBuilder,const FLightSceneInfo & LightSceneInfo,FRDGTextureRef ScreenShadowMaskTexture,TArrayView<const FProjectedShadowInfo * const> CapsuleShadows,bool bProjectingForForwardShading) const
```

[Разбор связанной реализации](symbols-1529.md#sym-1528025)

Комментарий исходника

```
Renders capsule shadows for all per-object shadows using it for the given light.
```

<a id="sym-1542511"></a>

## FSceneRenderer::PreVisibilityFrameSetup

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2681 · prototype

```
void FSceneRenderer::PreVisibilityFrameSetup(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543100)

Комментарий исходника

```
Performs once per frame setup prior to visibility determination.
```

<a id="sym-1542512"></a>

## FSceneRenderer::GatherReflectionCaptureLightMeshElements

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2683 · prototype

```
void FSceneRenderer::GatherReflectionCaptureLightMeshElements()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543107)

<a id="sym-1542513"></a>

## FSceneRenderer::PostVisibilityFrameSetup

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2686 · prototype

```
void FSceneRenderer::PostVisibilityFrameSetup(FILCUpdatePrimTaskData * & OutILCTaskData)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543108)

Комментарий исходника

```
Performs once per frame setup after to visibility determination.
```

<a id="sym-1542514"></a>

## FSceneRenderer::InitFogConstants

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2689 · prototype

```
void FSceneRenderer::InitFogConstants()
```

[Разбор связанной реализации](symbols-1530.md#sym-1529493)

Комментарий исходника

```
Initialized the fog constants for each view.
```

<a id="sym-1542515"></a>

## FSceneRenderer::ShouldRenderTranslucency

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2692 · prototype

```
bool FSceneRenderer::ShouldRenderTranslucency() const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545898)

Комментарий исходника

```
Returns whether there are translucent primitives to be rendered.
```

<a id="sym-1542516"></a>

## FSceneRenderer::ShouldRenderTranslucency

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2693 · prototype

```
bool FSceneRenderer::ShouldRenderTranslucency(ETranslucencyPass::Type TranslucencyPass,TArrayView<FViewInfo> InViews)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545899)

<a id="sym-1542517"></a>

## FSceneRenderer::OnRenderBegin

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2696 · prototype

```
IVisibilityTaskData * FSceneRenderer::OnRenderBegin(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs * SceneUpdateInputs)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542130)

Комментарий исходника

```
Called at the begin / finish of the scene render.
```

<a id="sym-1542518"></a>

## FSceneRenderer::OnRenderFinish

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2697 · prototype

```
void FSceneRenderer::OnRenderFinish(FRDGBuilder & GraphBuilder,FRDGTextureRef ViewFamilyTexture)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542134)

<a id="sym-1542519"></a>

## FSceneRenderer::RenderCustomDepthPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2699 · prototype

```
bool FSceneRenderer::RenderCustomDepthPass(FRDGBuilder & GraphBuilder,FCustomDepthTextures & CustomDepthTextures,const FSceneTextureShaderParameters & SceneTextures,TConstArrayView<Nanite::FRasterResults> PrimaryNaniteRasterResults,TConstArrayView<Nanite::FPackedView> PrimaryNaniteViews)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528286)

<a id="sym-1542520"></a>

## FSceneRenderer::UpdatePrimitiveIndirectLightingCacheBuffers

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2706 · prototype

```
void FSceneRenderer::UpdatePrimitiveIndirectLightingCacheBuffers(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542140)

<a id="sym-1542521"></a>

## FSceneRenderer::RenderPlanarReflection

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2708 · prototype

```
void FSceneRenderer::RenderPlanarReflection(class FPlanarReflectionSceneProxy * ReflectionSceneProxy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1542522"></a>

## FSceneRenderer::InitSkyAtmosphereForViews

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2711 · prototype

```
void FSceneRenderer::InitSkyAtmosphereForViews(FRHICommandListImmediate & RHICmdList,FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544868)

Комментарий исходника

```
Initialise sky atmosphere resources.
```

<a id="sym-1542523"></a>

## FSceneRenderer::RenderSkyAtmosphereLookUpTables

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2714 · prototype

```
void FSceneRenderer::RenderSkyAtmosphereLookUpTables(FRDGBuilder & GraphBuilder,class FSkyAtmospherePendingRDGResources & PendingRDGResources,FDynamicShadowsTaskData * FilterDynamicShadowTaskData=nullptr)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544877)

Комментарий исходника

```
Render the sky atmosphere look up table needed for this frame.
```

<a id="sym-1542524"></a>

## FSceneRenderer::RenderSkyAtmosphere

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2717 · prototype

```
void FSceneRenderer::RenderSkyAtmosphere(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544882)

Комментарий исходника

```
Render the sky atmosphere over the scene.
```

<a id="sym-1542525"></a>

## FSceneRenderer::InitVolumetricCloudsForViews

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2720 · prototype

```
void FSceneRenderer::InitVolumetricCloudsForViews(FRDGBuilder & GraphBuilder,bool bShouldRenderVolumetricCloud,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547815)

Комментарий исходника

```
Initialise volumetric cloud resources.
```

<a id="sym-1542526"></a>

## FSceneRenderer::RenderVolumetricCloud

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2723 · prototype

```
bool FSceneRenderer::RenderVolumetricCloud(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures,bool bSkipVolumetricRenderTarget,bool bSkipPerPixelTracing,FRDGTextureRef HalfResolutionDepthCheckerboardMinMaxTexture,FRDGTextureRef QuarterResolutionDepthMinMaxTexture,bool bAsyncCompute,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547836)

Комментарий исходника

```
Render volumetric cloud.
```

<a id="sym-1542527"></a>

## FSceneRenderer::RenderSkyAtmosphereEditorNotifications

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2734 · prototype

```
void FSceneRenderer::RenderSkyAtmosphereEditorNotifications(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> InViews,FRDGTextureRef SceneColorTexture) const
```

[Разбор связанной реализации](symbols-1545.md#sym-1544885)

Комментарий исходника

```
Render notification to artist when a sky material is used but it might comtains the camera (and then the sky/background would look black).
```

<a id="sym-1542528"></a>

## FSceneRenderer::ShouldRenderSkyAtmosphereEditorNotifications

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2737 · prototype

```
bool FSceneRenderer::ShouldRenderSkyAtmosphereEditorNotifications(TArrayView<FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544884)

Комментарий исходника

```
We should render on screen notification only if any of the scene contains a mesh using a sky material.
```

<a id="sym-1542529"></a>

## FSceneRenderer::GatherAndSortLights

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2743 · prototype

```
void FSceneRenderer::GatherAndSortLights(FSortedLightSetSceneInfo & OutSortedLights,bool bShadowedLightsInClustered=false)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532576)

Комментарий исходника

```
Rounds up lights and sorts them according to what type of renderer supports them. The result is stored in OutSortedLights 
NOTE: Also extracts the SimpleLights AND adds them to the sorted range (first sub-range).
```

<a id="sym-1542530"></a>

## FSceneRenderer::UpdateLightFunctionAtlasTaskFunction

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2748 · prototype

```
void FSceneRenderer::UpdateLightFunctionAtlasTaskFunction()
```

[Разбор связанной реализации](symbols-1533.md#sym-1532575)

Комментарий исходника

```
Register all lights with the light function atlas and updates it.
```

<a id="sym-1542531"></a>

## FSceneRenderer::ComputeLightGrid

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2756 · prototype

```
FComputeLightGridOutput FSceneRenderer::ComputeLightGrid(FRDGBuilder & GraphBuilder,bool bCullLightsToGrid,const FSortedLightSetSceneInfo & SortedLightSet,FComputeLightGridArray<FForwardLightUniformParameters * > & PerViewForwardLightUniformParameters,FComputeLightGridArray<FForwardDirectionalLightShadowMapParameters * > & PerViewForwardDirLightShadowParameters)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532286)

<a id="sym-1542532"></a>

## FSceneRenderer::PrepareForwardLightData

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2761 · prototype

```
FComputeLightGridOutput FSceneRenderer::PrepareForwardLightData(FRDGBuilder & GraphBuilder,bool bCullLightsToGrid,const FSortedLightSetSceneInfo & SortedLightSet)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532289)

Комментарий исходника

```
Prepare ForwardLightingResources for the Views (including building light grids)
```

<a id="sym-1542533"></a>

## FSceneRenderer::CheckForLightFunction

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2769 · prototype

```
bool FSceneRenderer::CheckForLightFunction(const FLightSceneInfo * LightSceneInfo) const
```

[Разбор связанной реализации](symbols-1533.md#sym-1532229)

Комментарий исходника

```
Used by RenderLights to figure out if light functions need to be rendered to the attenuation buffer.

@param LightSceneInfo Represents the current light
@return true if anything got rendered
```

<a id="sym-1542534"></a>

## FSceneRenderer::SetupSceneReflectionCaptureBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2771 · prototype

```
void FSceneRenderer::SetupSceneReflectionCaptureBuffer(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543113)

<a id="sym-1542535"></a>

## FSceneRenderer::RenderVelocities

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2773 · prototype

```
void FSceneRenderer::RenderVelocities(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> InViews,const FSceneTextures & SceneTextures,EVelocityPass VelocityPass,bool bForceVelocity,bool bBindRenderTarget=true)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547037)

<a id="sym-1542536"></a>

## FSceneRenderer::RenderVelocities

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2781 · prototype

```
void FSceneRenderer::RenderVelocities(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> InViews,const FSceneTextures & SceneTextures,EVelocityPass VelocityPass,bool bForceVelocity,bool bBindRenderTarget,FRDGTextureRef TargetVelocity,FRDGTextureRef TargetDepth)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547034)

<a id="sym-1542537"></a>

## FSceneRenderer::RenderMeshDistanceFieldVisualization

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2791 · prototype

```
void FSceneRenderer::RenderMeshDistanceFieldVisualization(FRDGBuilder & GraphBuilder,const FMinimalSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1530.md#sym-1529183)

<a id="sym-1542538"></a>

## FSceneRenderer::CreateSplitScreenDebugViewFamilies

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2794 · prototype

```
void FSceneRenderer::CreateSplitScreenDebugViewFamilies(const FSceneViewFamily & InFamily,TArray<const FSceneViewFamily * > & OutViewFamilies,TArray<const FSceneViewFamily *,TFixedAllocator<2>> & OutFamiliesStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1542539"></a>

## FSceneRenderer::DestroySplitScreenDebugViewFamilies

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2795 · prototype

```
void FSceneRenderer::DestroySplitScreenDebugViewFamilies(TConstArrayView<const FSceneViewFamily * > ViewFamilies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1542540"></a>

## FSceneRenderer::CheckShadowDepthRenderCompleted

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2801 · function

```
void FSceneRenderer::CheckShadowDepthRenderCompleted() const
```

AST · строки 2801–2804

```
2803 Вызывает checkf(bShadowDepthRenderCompleted, TEXT("Shadow depth rendering was not done before shadow projections, this will cause severe shadow artifacts and indicates an engine bug (pass ordering)"))
```

<a id="sym-1542541"></a>

## FSceneRenderer::ComputeLightVisibility

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2806 · prototype

```
void FSceneRenderer::ComputeLightVisibility()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543106)

<a id="sym-1542542"></a>

## FSceneRenderer::ComputeMegaLightsLightPowerDelta

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2808 · prototype

```
void FSceneRenderer::ComputeMegaLightsLightPowerDelta(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535176)

<a id="sym-1542543"></a>

## FSceneRenderer::ComputeFamilySize

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2811 · prototype

```
void FSceneRenderer::ComputeFamilySize()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542128)

<a id="sym-1542544"></a>

## FSceneRenderer::PrepareViewStateForVisibility

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2815 · prototype

```
void FSceneRenderer::PrepareViewStateForVisibility(const FSceneTexturesConfig & SceneTexturesConfig)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543102)

<a id="sym-1542545"></a>

## FSceneRenderer::PrepareViewStatePrevFrameViewInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2816 · prototype

```
void FSceneRenderer::PrepareViewStatePrevFrameViewInfo()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543103)

<a id="sym-1542546"></a>

## FSceneRenderer::InitializeRayTracingFlags_RenderThread

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2821 · function

```
void FSceneRenderer::InitializeRayTracingFlags_RenderThread()
```

AST · строки 2821–2821

```
2821 Пустое тело функции.
```

<a id="sym-1542547"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2836 · prototype

```
ENUM_CLASS_FLAGS(ESceneRenderCommonShowFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1542548"></a>

## FSceneRenderUpdateInputs::GetAsSceneViews

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2843 · function

```
TConstArrayView<const FSceneView * > FSceneRenderUpdateInputs::GetAsSceneViews() const
```

AST · строки 2843–2846

```
2845 Возвращает MakeArrayView(reinterpret_cast<const FSceneView* const*>(Views.GetData()), Views.Num())
```

<a id="sym-1542549"></a>

## FSceneRenderUpdateInputs::GetAsSceneViewFamilies

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2848 · function

```
TConstArrayView<const FSceneViewFamily * > FSceneRenderUpdateInputs::GetAsSceneViewFamilies() const
```

AST · строки 2848–2851

```
2850 Возвращает MakeArrayView(reinterpret_cast<const FSceneViewFamily* const*>(ViewFamilies.GetData()), ViewFamilies.Num())
```

<a id="sym-1542550"></a>

## FSceneRenderUpdateInputs::HasAnyShowFlags

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2854 · function

```
bool FSceneRenderUpdateInputs::HasAnyShowFlags(LambdaType && Lambda) const
```

AST · строки 2854–2864

```
2856 Перебор — for (FViewFamilyInfo* Family : ViewFamilies)
2858   Если (Lambda(Family->EngineShowFlags))
2860     Возвращает true
2863 Возвращает false
```

<a id="sym-1542551"></a>

## FSceneRenderUpdateInputs::ForEachView

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2867 · function

```
void FSceneRenderUpdateInputs::ForEachView(LambdaType && Lambda) const
```

AST · строки 2867–2879

```
2869 Перебор — for (FSceneRenderer* Renderer : Renderers)
2871   Перебор — for (FViewInfo& View : Renderer->Views)
2873     Если (!Lambda(Renderer, View))
2875       Завершает вызов без значения
```

<a id="sym-1542552"></a>

## LaunchSceneRenderTask

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2893 · function

```
UE::Tasks::FTask LaunchSceneRenderTask(const TCHAR * DebugName,LambdaType && Lambda,PrerequisiteTaskCollectionType && Prerequisites,bool bExecuteInParallelCondition=true,UE::Tasks::ETaskPriority TaskPriority=UE::Tasks::ETaskPriority::High)
```

AST · строки 2893–2906

```
2895 Объявляет — const bool bExecuteInParallel = bExecuteInParallelCondition && FApp::ShouldUseThreadingForPerformance() && GIsThreadedRendering;
2897 Возвращает UE::Tasks::Launch(DebugName, [Lambda = Forward<LambdaType&&>(Lambda)] () mutable { FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); Lambda(); }, Forward<PrerequisiteTaskCollectionType&&>(Prerequisites), TaskPriority, bExecuteInParallel ? UE::Tasks::EExtendedTaskPriority::None : UE::Tasks::EExtendedTaskPriority::Inline )
```

<a id="sym-1542553"></a>

## LaunchSceneRenderTask::__anon82d1fe6a0702

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2898 · function

```
LaunchSceneRenderTask::__anon82d1fe6a0702()
```

Лямбда AST · строки 2898–2901

```
2897 Захват лямбды — [Lambda = Forward<LambdaType&&>(Lambda)]
2899 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
2900 Вызывает Lambda()
```

<a id="sym-1542554"></a>

## LaunchSceneRenderTask

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2909 · function

```
UE::Tasks::FTask LaunchSceneRenderTask(const TCHAR * DebugName,LambdaType && Lambda,bool bExecuteInParallelCondition=true,UE::Tasks::ETaskPriority TaskPriority=UE::Tasks::ETaskPriority::High)
```

AST · строки 2909–2921

```
2911 Объявляет — const bool bExecuteInParallel = bExecuteInParallelCondition && FApp::ShouldUseThreadingForPerformance() && GIsThreadedRendering;
2913 Возвращает UE::Tasks::Launch(DebugName, [Lambda = Forward<LambdaType&&>(Lambda)] () mutable { FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); Lambda(); }, TaskPriority, bExecuteInParallel ? UE::Tasks::EExtendedTaskPriority::None : UE::Tasks::EExtendedTaskPriority::Inline )
```

<a id="sym-1542555"></a>

## LaunchSceneRenderTask::__anon82d1fe6a0802

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2914 · function

```
LaunchSceneRenderTask::__anon82d1fe6a0802()
```

Лямбда AST · строки 2914–2917

```
2913 Захват лямбды — [Lambda = Forward<LambdaType&&>(Lambda)]
2915 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
2916 Вызывает Lambda()
```

<a id="sym-1542556"></a>

## LaunchSceneRenderTask

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2924 · function

```
UE::Tasks::TTask<ReturnType> LaunchSceneRenderTask(const TCHAR * DebugName,LambdaType && Lambda,PrerequisiteTaskCollectionType && Prerequisites,bool bExecuteInParallelCondition=true,UE::Tasks::ETaskPriority TaskPriority=UE::Tasks::ETaskPriority::High)
```

AST · строки 2924–2937

```
2926 Объявляет — const bool bExecuteInParallel = bExecuteInParallelCondition && FApp::ShouldUseThreadingForPerformance() && GIsThreadedRendering;
2928 Возвращает UE::Tasks::Launch(DebugName, [Lambda = Forward<LambdaType&&>(Lambda)] () mutable { FTaskTagScope Scope(ETaskTag::EParallelRenderingThread); return Lambda(); }, Forward<PrerequisiteTaskCollectionType&&>(Prerequisites), TaskPriority, bExecuteInParallel ? UE::Tasks::EExtendedTaskPriority::None : UE::Tasks::EExtendedTaskPriority::Inline )
```

<a id="sym-1542557"></a>

## LaunchSceneRenderTask::__anon82d1fe6a0902

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2929 · function

```
LaunchSceneRenderTask::__anon82d1fe6a0902()
```

Лямбда AST · строки 2929–2932

```
2928 Захват лямбды — [Lambda = Forward<LambdaType&&>(Lambda)]
2930 Объявляет — FTaskTagScope Scope(ETaskTag::EParallelRenderingThread);
2931 Возвращает Lambda()
```

<a id="sym-1542558"></a>

## CreateCompatibilityGraphEvent

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2941 · function

```
FGraphEventRef CreateCompatibilityGraphEvent(PrerequisiteTaskCollectionType && Prerequisites)
```

AST · строки 2941–2950

```
2943 Объявляет — FGraphEventRef GraphEvent = FGraphEvent::CreateGraphEvent();
2944 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [GraphEvent] { GraphEvent->DispatchSubsequents(); }, Prerequisites, UE::Tasks::ETaskPriority::High, UE::Tasks::EExtendedTaskPriority::Inline)
2949 Возвращает GraphEvent
```

<a id="sym-1542559"></a>

## CreateCompatibilityGraphEvent::__anon82d1fe6a0a02

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2945 · function

```
CreateCompatibilityGraphEvent::__anon82d1fe6a0a02
```

Лямбда AST · строки 2945–2948

```
2944 Захват лямбды — [GraphEvent]
2946 Вызывает GraphEvent->DispatchSubsequents()
```

<a id="sym-1542560"></a>

## FMobileSceneRenderer::FMobileSceneRenderer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2961 · prototype

```
FMobileSceneRenderer::FMobileSceneRenderer(const FSceneViewFamily * InViewFamily,FHitProxyConsumer * HitProxyConsumer)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535880)

<a id="sym-1542561"></a>

## FMobileSceneRenderer::Render

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2965 · prototype

```
void FMobileSceneRenderer::Render(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs * SceneUpdateInputs)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535897)

<a id="sym-1542562"></a>

## FMobileSceneRenderer::RenderHitProxies

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2967 · prototype

```
void FMobileSceneRenderer::RenderHitProxies(FRDGBuilder & GraphBuilder,const FSceneRenderUpdateInputs * SceneUpdateInputs)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541370)

<a id="sym-1542563"></a>

## FMobileSceneRenderer::ShouldRenderVelocities

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2969 · prototype

```
bool FMobileSceneRenderer::ShouldRenderVelocities() const
```

[Разбор связанной реализации](symbols-1548.md#sym-1547029)

<a id="sym-1542564"></a>

## FMobileSceneRenderer::ShouldRenderPrePass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2971 · prototype

```
bool FMobileSceneRenderer::ShouldRenderPrePass() const
```

[Разбор связанной реализации](symbols-1529.md#sym-1528850)

<a id="sym-1542565"></a>

## FMobileSceneRenderer::AllowSimpleLights

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2973 · prototype

```
bool FMobileSceneRenderer::AllowSimpleLights() const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535954)

<a id="sym-1542566"></a>

## FMobileSceneRenderer::RequiresMultiPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2976 · prototype

```
bool FMobileSceneRenderer::RequiresMultiPass(int32 NumMSAASamples,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535942)

Комментарий исходника

```
Whether platform requires multiple render-passes for SceneColor rendering
```

<a id="sym-1542567"></a>

## FMobileSceneRenderer::ShouldRenderCustomDepth

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2979 · prototype

```
bool FMobileSceneRenderer::ShouldRenderCustomDepth(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535941)

Комментарий исходника

```
Check if custom depth pass should be rendered with current view info
```

<a id="sym-1542568"></a>

## FMobileSceneRenderer::InitDynamicShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2983 · prototype

```
FDynamicShadowsTaskData * FMobileSceneRenderer::InitDynamicShadows(FRDGBuilder & GraphBuilder,FInstanceCullingManager & FInstanceCullingManager)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544159)

Комментарий исходника

```
Finds the visible dynamic shadows for each view.
```

<a id="sym-1542569"></a>

## FMobileSceneRenderer::PrepareViewVisibilityLists

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2985 · prototype

```
void FMobileSceneRenderer::PrepareViewVisibilityLists()
```

[Разбор связанной реализации](symbols-1536.md#sym-1535884)

<a id="sym-1542570"></a>

## FMobileSceneRenderer::BuildCSMVisibilityState

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2988 · prototype

```
void FMobileSceneRenderer::BuildCSMVisibilityState(FLightSceneInfo * LightSceneInfo)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544161)

Комментарий исходника

```
Build visibility lists on CSM receivers and non-csm receivers.
```

<a id="sym-1542571"></a>

## FMobileSceneRenderer::FInitViewTaskDatas::FInitViewTaskDatas

Source/Runtime/Renderer/Private/SceneRendering.h, строка 2992 · function

```
FMobileSceneRenderer::FInitViewTaskDatas::FInitViewTaskDatas(IVisibilityTaskData * InVisibilityTaskData)
```

AST · строки 2992–2994

```
2993 Инициализирует — : VisibilityTaskData(InVisibilityTaskData)
2994 Пустое тело функции.
```

<a id="sym-1542572"></a>

## FMobileSceneRenderer::InitViews

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3000 · prototype

```
void FMobileSceneRenderer::InitViews(FRDGBuilder & GraphBuilder,FSceneTexturesConfig & SceneTexturesConfig,FInstanceCullingManager & InstanceCullingManager,FVirtualTextureUpdater * VirtualTextureUpdater,FInitViewTaskDatas & TaskDatas)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535886)

<a id="sym-1542573"></a>

## FMobileSceneRenderer::RenderPrePass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3007 · prototype

```
void FMobileSceneRenderer::RenderPrePass(FRHICommandList & RHICmdList,const FViewInfo & View,const FInstanceCullingDrawParams * InstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1529.md#sym-1528851)

<a id="sym-1542574"></a>

## FMobileSceneRenderer::RenderMaskedPrePass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3008 · prototype

```
void FMobileSceneRenderer::RenderMaskedPrePass(FRHICommandList & RHICmdList,const FViewInfo & View,const FInstanceCullingDrawParams * DepthPassInstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535892)

<a id="sym-1542575"></a>

## FMobileSceneRenderer::RenderFullDepthPrepass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3009 · prototype

```
void FMobileSceneRenderer::RenderFullDepthPrepass(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> InViews,FSceneTextures & SceneTextures,FInstanceCullingManager & InstanceCullingManager,bool bIsSceneCaptureRenderPass=false)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535889)

<a id="sym-1542576"></a>

## FMobileSceneRenderer::RenderVelocityPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3011 · prototype

```
void FMobileSceneRenderer::RenderVelocityPass(FRHICommandList & RHICmdList,const FViewInfo & View,const FInstanceCullingDrawParams * InstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547039)

<a id="sym-1542577"></a>

## FMobileSceneRenderer::RenderCustomRenderPassBasePass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3013 · prototype

```
void FMobileSceneRenderer::RenderCustomRenderPassBasePass(FRDGBuilder & GraphBuilder,TArrayView<FViewInfo> InViews,FRDGTextureRef ViewFamilyTexture,FSceneTextures & SceneTextures,FMobileBasePassTextures & BasePassTextures,FInstanceCullingManager & InstanceCullingManager,bool bIncludeTranslucent)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535893)

<a id="sym-1542578"></a>

## FMobileSceneRenderer::RenderMobileBasePass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3016 · prototype

```
void FMobileSceneRenderer::RenderMobileBasePass(FRHICommandList & RHICmdList,const FViewInfo & View,const FInstanceCullingDrawParams * InstanceCullingDrawParams,const FInstanceCullingDrawParams * SkyPassInstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535688)

Комментарий исходника

```
Renders the opaque base pass for mobile.
```

<a id="sym-1542579"></a>

## FMobileSceneRenderer::PostRenderBasePass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3018 · prototype

```
void FMobileSceneRenderer::PostRenderBasePass(FRHICommandList & RHICmdList,FViewInfo & View)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535939)

<a id="sym-1542580"></a>

## FMobileSceneRenderer::RenderMobileEditorPrimitives

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3020 · prototype

```
void FMobileSceneRenderer::RenderMobileEditorPrimitives(FRHICommandList & RHICmdList,const FViewInfo & View,const FMeshPassProcessorRenderState & DrawRenderState,const FInstanceCullingDrawParams * InstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535689)

<a id="sym-1542581"></a>

## FMobileSceneRenderer::RenderMobileDebugPrimitives

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3024 · prototype

```
void FMobileSceneRenderer::RenderMobileDebugPrimitives(FRHICommandList & RHICmdList,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535692)

Комментарий исходника

```
Render debug primitives in the base pass, for MobileHDR=false
```

<a id="sym-1542582"></a>

## FMobileSceneRenderer::RenderMobileDebugViewMode

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3028 · prototype

```
void FMobileSceneRenderer::RenderMobileDebugViewMode(FRDGBuilder & GraphBuilder,FViewInfo & View,FSceneTextures & SceneTextures,FInstanceCullingManager & InstanceCullingManager,const class FMobileRenderPassParameters & BasePassParameters)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535937)

Комментарий исходника

```
Renders the debug view pass for mobile in its own render pass
```

<a id="sym-1542583"></a>

## FMobileSceneRenderer::RenderModulatedShadowProjections

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3036 · prototype

```
void FMobileSceneRenderer::RenderModulatedShadowProjections(FRHICommandList & RHICmdList,int32 ViewIndex,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543796)

Комментарий исходника

```
Render modulated shadow projections in to the scene, loops over any unrendered shadows until all are processed.
```

<a id="sym-1542584"></a>

## FMobileSceneRenderer::RenderOcclusion

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3039 · prototype

```
void FMobileSceneRenderer::RenderOcclusion(FRHICommandList & RHICmdList,FViewInfo & View,const struct FViewOcclusionQueries & ViewOcclusionQueries)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541454)

Комментарий исходника

```
Issues occlusion queries
```

<a id="sym-1542585"></a>

## FMobileSceneRenderer::ShouldRenderHZB

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3041 · prototype

```
bool FMobileSceneRenderer::ShouldRenderHZB(TArrayView<FViewInfo> InViews)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535951)

<a id="sym-1542586"></a>

## FMobileSceneRenderer::RenderHZB

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3045 · prototype

```
void FMobileSceneRenderer::RenderHZB(FRHICommandListImmediate & RHICmdList,const TRefCountPtr<IPooledRenderTarget> & SceneDepthZ)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535952)

Комментарий исходника

```
Generate HZB
```

<a id="sym-1542587"></a>

## FMobileSceneRenderer::RenderHZB

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3046 · prototype

```
void FMobileSceneRenderer::RenderHZB(FRDGBuilder & GraphBuilder,FRDGTextureRef SceneDepthTexture)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535953)

<a id="sym-1542588"></a>

## FMobileSceneRenderer::ComputeNumOcclusionQueriesToBatch

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3049 · prototype

```
int32 FMobileSceneRenderer::ComputeNumOcclusionQueriesToBatch() const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535940)

Комментарий исходника

```
Computes how many queries will be issued this frame
```

<a id="sym-1542589"></a>

## FMobileSceneRenderer::GetRelevantDeferredDecals

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3053 · prototype

```
TConstArrayView<const FVisibleDecal * > FMobileSceneRenderer::GetRelevantDeferredDecals(int32 DecalViewOffset,int32 ViewIndex,EDecalRenderStage DecalRenderStage)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535759)

Комментарий исходника

```
Renders decals.
```

<a id="sym-1542590"></a>

## FMobileSceneRenderer::RenderDecals

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3054 · prototype

```
void FMobileSceneRenderer::RenderDecals(FRHICommandList & RHICmdList,FViewInfo & View,const FDecalViewInfo & DecalViewInfo,const FInstanceCullingDrawParams * InstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535760)

<a id="sym-1542591"></a>

## FMobileSceneRenderer::RenderDeferredDecalsMobile

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3055 · prototype

```
void FMobileSceneRenderer::RenderDeferredDecalsMobile(FRHICommandList & RHICmdList,const FViewInfo & View,const FDecalViewInfo & DecalViewInfo)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535761)

<a id="sym-1542592"></a>

## FMobileSceneRenderer::RenderDBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3056 · prototype

```
void FMobileSceneRenderer::RenderDBuffer(FRDGBuilder & GraphBuilder,TArray<FViewInfo> & InViews,FSceneTextures & SceneTextures,FDBufferTextures & DBufferTextures,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535762)

<a id="sym-1542593"></a>

## FMobileSceneRenderer::GetDecalViewOffset

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3059 · prototype

```
int32 FMobileSceneRenderer::GetDecalViewOffset(TConstArrayView<FViewInfo> InViews) const
```

[Разбор связанной реализации](symbols-1536.md#sym-1535758)

Комментарий исходника

```
Utility to fetch DecalViewOffset to pass to decal related rendering functions
```

<a id="sym-1542594"></a>

## FMobileSceneRenderer::RenderFog

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3062 · prototype

```
void FMobileSceneRenderer::RenderFog(FRHICommandList & RHICmdList,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535846)

Комментарий исходника

```
Renders the atmospheric and height fog
```

<a id="sym-1542595"></a>

## FMobileSceneRenderer::RenderTranslucency

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3065 · prototype

```
void FMobileSceneRenderer::RenderTranslucency(FRHICommandList & RHICmdList,const FViewInfo & View,TArrayView<FViewInfo> FamilyViewInfos,ETranslucencyPass::Type InStandardTranslucencyPass,EMeshPass::Type InStandardTranslucencyMeshPass,const FInstanceCullingDrawParams * InTranslucencyInstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535971)

Комментарий исходника

```
Renders the base pass for translucency.
```

<a id="sym-1542596"></a>

## FMobileSceneRenderer::PreTonemapMSAA

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3068 · prototype

```
void FMobileSceneRenderer::PreTonemapMSAA(FRHICommandList & RHICmdList,const FMinimalSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535950)

Комментарий исходника

```
On chip pre-tonemap before scene color MSAA resolve (iOS only)
```

<a id="sym-1542597"></a>

## FMobileSceneRenderer::SetupMobileBasePassAfterShadowInit

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3070 · prototype

```
void FMobileSceneRenderer::SetupMobileBasePassAfterShadowInit(FExclusiveDepthStencil::Type BasePassDepthStencilAccess,TArrayView<FViewCommands> ViewCommandsPerView,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535885)

<a id="sym-1542598"></a>

## FMobileSceneRenderer::UpdateDirectionalLightUniformBuffers

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3072 · prototype

```
void FMobileSceneRenderer::UpdateDirectionalLightUniformBuffers(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535943)

<a id="sym-1542599"></a>

## FMobileSceneRenderer::UpdateSkyReflectionUniformBuffer

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3073 · prototype

```
void FMobileSceneRenderer::UpdateSkyReflectionUniformBuffer(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535945)

<a id="sym-1542600"></a>

## FMobileSceneRenderer::RenderForward

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3075 · prototype

```
void FMobileSceneRenderer::RenderForward(FRDGBuilder & GraphBuilder,FRDGTextureRef ViewFamilyTexture,FSceneTextures & SceneTextures,FMobileBasePassTextures & BasePassTextures,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535902)

<a id="sym-1542601"></a>

## FMobileSceneRenderer::RenderForwardSinglePass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3076 · prototype

```
void FMobileSceneRenderer::RenderForwardSinglePass(FRDGBuilder & GraphBuilder,class FMobileRenderPassParameters * PassParameters,struct FRenderViewContext & ViewContext,FSceneTextures & SceneTextures,FInstanceCullingManager & InstanceCullingManager,struct FViewOcclusionQueries * ViewOcclusionQueries)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535903)

<a id="sym-1542602"></a>

## FMobileSceneRenderer::RenderForwardMultiPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3077 · prototype

```
void FMobileSceneRenderer::RenderForwardMultiPass(FRDGBuilder & GraphBuilder,class FMobileRenderPassParameters * PassParameters,struct FRenderViewContext & ViewContext,FSceneTextures & SceneTextures,FInstanceCullingManager & InstanceCullingManager,struct FViewOcclusionQueries * ViewOcclusionQueries)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535906)

<a id="sym-1542603"></a>

## FMobileSceneRenderer::RenderDeferredSinglePass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3079 · prototype

```
void FMobileSceneRenderer::RenderDeferredSinglePass(FRDGBuilder & GraphBuilder,FSceneTextures & SceneTextures,const FSortedLightSetSceneInfo & SortedLightSet,FMobileBasePassTextures & BasePassTextures,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535923)

<a id="sym-1542604"></a>

## FMobileSceneRenderer::RenderDeferredMultiPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3080 · prototype

```
void FMobileSceneRenderer::RenderDeferredMultiPass(FRDGBuilder & GraphBuilder,FSceneTextures & SceneTextures,const FSortedLightSetSceneInfo & SortedLightSet,FMobileBasePassTextures & BasePassTextures,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535928)

<a id="sym-1542605"></a>

## FMobileSceneRenderer::RenderDeferredMultiPassDecals

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3081 · prototype

```
void FMobileSceneRenderer::RenderDeferredMultiPassDecals(FRDGBuilder & GraphBuilder,FViewInfo & View,int32 DecalViewOffset,uint32 ViewIndex,FSceneTextures & SceneTextures,FInstanceCullingManager & InstanceCullingManager)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535925)

<a id="sym-1542606"></a>

## FMobileSceneRenderer::RenderDistortion

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3083 · prototype

```
void FMobileSceneRenderer::RenderDistortion(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureRef SceneColorTexture,FRDGTextureRef SceneDepthTexture)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535828)

<a id="sym-1542607"></a>

## FMobileSceneRenderer::RenderStereoMotionVectors

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3088 · prototype

```
void FMobileSceneRenderer::RenderStereoMotionVectors(FRDGBuilder & GraphBuilder,FViewInfo & View,const FSceneTextures & SceneTextures,FInstanceCullingManager & InstanceCullingManager)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2142](symbols-1536.md#sym-1535902)

<a id="sym-1542608"></a>

## FMobileSceneRenderer::HasStereoMotionVectorRenderTargets

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3089 · prototype

```
bool FMobileSceneRenderer::HasStereoMotionVectorRenderTargets(const FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535900)

<a id="sym-1542609"></a>

## FMobileSceneRenderer::RenderAmbientOcclusion

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3091 · prototype

```
FRDGTextureRef FMobileSceneRenderer::RenderAmbientOcclusion(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537817)

<a id="sym-1542610"></a>

## FMobileSceneRenderer::ClearMobileScreenSpaceShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3093 · prototype

```
void FMobileSceneRenderer::ClearMobileScreenSpaceShadows(FRDGBuilder & GraphBuilder,const FViewInfo & View,const FLightSceneProxy * LightSceneProxy,FRDGTextureRef ScreenShadowMaskTexture)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543797)

<a id="sym-1542611"></a>

## FMobileSceneRenderer::RenderMobileScreenSpaceShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3094 · prototype

```
void FMobileSceneRenderer::RenderMobileScreenSpaceShadows(FRDGBuilder & GraphBuilder,FIntPoint Extent,FRDGTextureRef ScreenShadowMaskTexture)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543799)

<a id="sym-1542612"></a>

## FMobileSceneRenderer::RenderMobileShadowProjections

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3095 · prototype

```
FRDGTextureRef FMobileSceneRenderer::RenderMobileShadowProjections(FRDGBuilder & GraphBuilder,FIntPoint Extent,bool bIsMobileMultiView)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543800)

<a id="sym-1542613"></a>

## FMobileSceneRenderer::InitRenderTargetBindings_Deferred

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3097 · prototype

```
FRenderTargetBindingSlots FMobileSceneRenderer::InitRenderTargetBindings_Deferred(FSceneTextures & SceneTextures,FColorTargets & ColorTargets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1542614"></a>

## FMobileSceneRenderer::InitRenderTargetBindings_Forward

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3098 · prototype

```
FRenderTargetBindingSlots FMobileSceneRenderer::InitRenderTargetBindings_Forward(FRDGTextureRef ViewFamilyTexture,FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535901)

<a id="sym-1542615"></a>

## FMobileSceneRenderer::GetColorTargets_Deferred

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3099 · prototype

```
FColorTargets FMobileSceneRenderer::GetColorTargets_Deferred(FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1536.md#sym-1535921)

<a id="sym-1542616"></a>

## FMobileSceneRenderer::GatherShadowPointLights

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3101 · prototype

```
void FMobileSceneRenderer::GatherShadowPointLights(const FViewInfo & View,const FSortedLightSetSceneInfo & SortedLightSet,TArray<int32,TInlineAllocator<8>> & OutShadowPointLightIndexes)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544172)

<a id="sym-1542617"></a>

## UpdateNoiseTextureParameters

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3135 · prototype

```
void UpdateNoiseTextureParameters(FViewUniformShaderParameters & ViewUniformShaderParameters)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542062)

Комментарий исходника

```
The noise textures need to be set in Slate too.
```

<a id="sym-1542618"></a>

## FFastVramConfig::FFastVramConfig

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3139 · prototype

```
FFastVramConfig::FFastVramConfig()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542038)

<a id="sym-1542619"></a>

## FFastVramConfig::Update

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3140 · prototype

```
void FFastVramConfig::Update()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542039)

<a id="sym-1542620"></a>

## FFastVramConfig::OnCVarUpdated

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3141 · prototype

```
void FFastVramConfig::OnCVarUpdated()
```

Реализация для этой записи пока не установлена.

<a id="sym-1542621"></a>

## FFastVramConfig::OnSceneRenderTargetsAllocated

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3142 · prototype

```
void FFastVramConfig::OnSceneRenderTargetsAllocated()
```

Реализация для этой записи пока не установлена.

<a id="sym-1542622"></a>

## FFastVramConfig::UpdateTextureFlagFromCVar

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3204 · prototype

```
bool FFastVramConfig::UpdateTextureFlagFromCVar(TAutoConsoleVariable<int32> & CVar,ETextureCreateFlags & InOutValue)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542040)

<a id="sym-1542623"></a>

## FFastVramConfig::UpdateBufferFlagFromCVar

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3205 · prototype

```
bool FFastVramConfig::UpdateBufferFlagFromCVar(TAutoConsoleVariable<int32> & CVar,EBufferUsageFlags & InOutValue)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542041)

<a id="sym-1542624"></a>

## GetProjectedDistanceFieldShadows

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3211 · prototype

```
TConstArrayView<FProjectedShadowInfo * > GetProjectedDistanceFieldShadows(const FDynamicShadowsTaskData * TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544035)

Комментарий исходника

```
Returns the array of shadows with distance fields. Call only after finishing shadow initialization.
```

<a id="sym-1542625"></a>

## BeginShadowGatherDynamicMeshElements

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3214 · prototype

```
void BeginShadowGatherDynamicMeshElements(FDynamicShadowsTaskData * TaskData)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544034)

Комментарий исходника

```
Triggers shadow gather dynamic mesh elements task graph to start processing.
```

<a id="sym-1542626"></a>

## UseCachedMeshDrawCommands

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3216 · prototype

```
bool UseCachedMeshDrawCommands()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542024)

<a id="sym-1542627"></a>

## UseCachedMeshDrawCommands_AnyThread

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3217 · prototype

```
bool UseCachedMeshDrawCommands_AnyThread()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542025)

<a id="sym-1542628"></a>

## IsDynamicInstancingEnabled

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3218 · prototype

```
bool IsDynamicInstancingEnabled(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542026)

<a id="sym-1542629"></a>

## AddResolveSceneColorPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3226 · prototype

```
void AddResolveSceneColorPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureMSAA SceneColor)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542220)

Комментарий исходника

```
Resolves the view rect of scene color or depth using either a custom resolve or hardware resolve.
```

<a id="sym-1542630"></a>

## AddResolveSceneDepthPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3227 · prototype

```
void AddResolveSceneDepthPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureMSAA SceneDepth)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542225)

<a id="sym-1542631"></a>

## AddResolveSceneColorPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3230 · prototype

```
void AddResolveSceneColorPass(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureMSAA SceneColor)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542222)

Комментарий исходника

```
Resolves all views for scene color / depth.
```

<a id="sym-1542632"></a>

## AddResolveSceneDepthPass

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3231 · prototype

```
void AddResolveSceneDepthPass(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureMSAA SceneDepth)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542228)

<a id="sym-1542633"></a>

## VirtualTextureFeedbackBegin

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3234 · prototype

```
void VirtualTextureFeedbackBegin(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FIntPoint SceneTextureExtent)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542229)

Комментарий исходника

```
Prepares virtual textures for feedback updates.
```

<a id="sym-1542634"></a>

## CreateHalfResolutionDepthCheckerboardMinMax

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3237 · prototype

```
FRDGTextureRef CreateHalfResolutionDepthCheckerboardMinMax(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureRef SceneDepth)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542230)

Комментарий исходника

```
Creates a half resolution checkerboard min / max depth buffer from the input full resolution depth buffer.
```

<a id="sym-1542635"></a>

## CreateQuarterResolutionDepthMinAndMax

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3240 · prototype

```
FRDGTextureRef CreateQuarterResolutionDepthMinAndMax(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureRef DepthTexture)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542231)

Комментарий исходника

```
Creates a half resolution depth buffer storing the min and max depth for each 2x2 pixel quad of a half resolution buffer.
```

<a id="sym-1542636"></a>

## CreateQuarterResolutionDepthMinAndMaxFromDepthTexture

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3243 · prototype

```
void CreateQuarterResolutionDepthMinAndMaxFromDepthTexture(FRDGBuilder & GraphBuilder,TArrayView<const FViewInfo> Views,FRDGTextureRef DepthTexture,FRDGTextureRef & OutHalfResMinMax,FRDGTextureRef & OutQuarterResMinMax)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542232)

Комментарий исходника

```
Creates a quarter resolution depth buffer storing the min and max depth for each 4x4 pixel quad of the depth buffer.
```

<a id="sym-1542637"></a>

## FViewInfo::GetSceneTexturesConfig

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3245 · function

```
const FSceneTexturesConfig & FViewInfo::GetSceneTexturesConfig() const
```

Границы Ctags · строки 3245–3249

```
3248 Возвращает Family->bIsViewFamilyInfo ? ((const FViewFamilyInfo*)Family)->SceneTexturesConfig : FSceneTexturesConfig::Get()
```

<a id="sym-1542638"></a>

## FViewInfo::GetSceneTextures

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3251 · function

```
const FSceneTextures & FViewInfo::GetSceneTextures() const
```

Границы Ctags · строки 3251–3254

```
3253 Возвращает ((FViewFamilyInfo*)Family)->GetSceneTextures()
```

<a id="sym-1542639"></a>

## FViewInfo::GetSceneTexturesChecked

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3256 · function

```
const FSceneTextures * FViewInfo::GetSceneTexturesChecked() const
```

AST · строки 3256–3259

```
3258 Возвращает ((FViewFamilyInfo*)Family)->GetSceneTexturesChecked()
```

<a id="sym-1542640"></a>

## FViewInfo::GetSceneUniforms

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3261 · function

```
FSceneUniformBuffer & FViewInfo::GetSceneUniforms() const
```

Границы Ctags · строки 3261–3264

```
3263 Возвращает Family->GetSceneRenderer()->GetSceneUniforms()
```

<a id="sym-1542641"></a>

## GetViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3272 · function

```
FViewFamilyInfo & GetViewFamilyInfo(const TArray<FViewInfo> & Views)
```

Границы Ctags · строки 3272–3276

```
3274 Вызывает check(Views.Num() == 1 || Views[0].Family == Views.Last().Family)
3275 Возвращает *(FViewFamilyInfo*)Views[0].Family
```

<a id="sym-1542642"></a>

## GetViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3278 · function

```
const FViewFamilyInfo & GetViewFamilyInfo(const TArray<const FViewInfo> & Views)
```

Границы Ctags · строки 3278–3282

```
3280 Вызывает check(Views.Num() == 1 || Views[0].Family == Views.Last().Family)
3281 Возвращает *(const FViewFamilyInfo*)Views[0].Family
```

<a id="sym-1542643"></a>

## GetViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3284 · function

```
FViewFamilyInfo & GetViewFamilyInfo(const TArrayView<FViewInfo> & Views)
```

Границы Ctags · строки 3284–3288

```
3286 Вызывает check(Views.Num() == 1 || Views[0].Family == Views.Last().Family)
3287 Возвращает *(FViewFamilyInfo*)Views[0].Family
```

<a id="sym-1542644"></a>

## GetViewFamilyInfo

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3290 · function

```
const FViewFamilyInfo & GetViewFamilyInfo(const TArrayView<const FViewInfo> & Views)
```

Границы Ctags · строки 3290–3294

```
3292 Вызывает check(Views.Num() == 1 || Views[0].Family == Views.Last().Family)
3293 Возвращает *(const FViewFamilyInfo*)Views[0].Family
```

<a id="sym-1542645"></a>

## IsDeferredPrimitiveAlphaHoldoutSupported

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3297 · prototype

```
bool IsDeferredPrimitiveAlphaHoldoutSupported()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542233)

Комментарий исходника

```
Checks whether deferred primitive alpha holdout is supported in shaders.
```

<a id="sym-1542646"></a>

## IsPrimitiveAlphaHoldoutEnabled

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3300 · prototype

```
bool IsPrimitiveAlphaHoldoutEnabled(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542234)

Комментарий исходника

```
Checks whether primitive alpha holdout is enabled.
```

<a id="sym-1542647"></a>

## IsPrimitiveAlphaHoldoutEnabledForAnyView

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3303 · prototype

```
bool IsPrimitiveAlphaHoldoutEnabledForAnyView(TArrayView<const FViewInfo> Views)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542235)

Комментарий исходника

```
Checks whether primitive alpha holdout is enabled for any view.
```

<a id="sym-1542648"></a>

## SceneCaptureRequiresAlphaChannel

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3305 · prototype

```
bool SceneCaptureRequiresAlphaChannel(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542236)

<a id="sym-1542649"></a>

## DoMaterialAndPrimitiveModifyMeshPosition

Source/Runtime/Renderer/Private/SceneRendering.h, строка 3308 · prototype

```
bool DoMaterialAndPrimitiveModifyMeshPosition(const FMaterial & Material,const FPrimitiveSceneProxy * PrimitiveSceneProxy)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542237)

Комментарий исходника

```
Checks whether the material and scene proxy combination will modify the mesh position. Useful for determining whether the material can be substituted with a default material for depth rendering etc.
```

<a id="sym-1542650"></a>

## AddSimpleElementCollectorPass

Source/Runtime/Renderer/Private/SceneRenderingUtils.h, строка 10 · function

```
void AddSimpleElementCollectorPass(const FSimpleElementCollector & SimpleElementCollector,FRDGBuilder & GraphBuilder,PassParametersType * PassParameters,const FViewInfo & View,const FMeshPassProcessorRenderState & DrawRenderState)
```

AST · строки 10–24

```
12 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("EditorPrimitives"), PassParameters, ERDGPassFlags::Raster, [&View, &SimpleElementCollector, DrawRenderState](FRHICommandListImmediate& RHICmdList) { FSceneRenderer::SetStereoViewport(RHICmdList, View, 1.0f); SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::OpaqueAndMasked, SDPG_World, View.GetStereoPassInstanceFactor()); SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::OpaqueAndMasked, SDPG_Foreground, View.GetStereoPassInstanceFactor()); } )
```

<a id="sym-1542651"></a>

## AddSimpleElementCollectorPass::__anon40c9eefb0102

Source/Runtime/Renderer/Private/SceneRenderingUtils.h, строка 17 · function

```
AddSimpleElementCollectorPass::__anon40c9eefb0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 17–22

```
16 Захват лямбды — [&View, &SimpleElementCollector, DrawRenderState]
18 Вызывает FSceneRenderer::SetStereoViewport(RHICmdList, View, 1.0f)
20 Вызывает SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::OpaqueAndMasked, SDPG_World, View.GetStereoPassInstanceFactor())
21 Вызывает SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::OpaqueAndMasked, SDPG_Foreground, View.GetStereoPassInstanceFactor())
```

<a id="sym-1542652"></a>

## AddSimpleElementCollectorPass

Source/Runtime/Renderer/Private/SceneRenderingUtils.h, строка 27 · function

```
void AddSimpleElementCollectorPass(const FSimpleElementCollector & SimpleElementCollector,FRDGBuilder & GraphBuilder,PassParametersType * PassParameters,const FViewInfo & View,const FMeshPassProcessorRenderState & DrawRenderState,ESceneDepthPriorityGroup SceneDepthPriorityGroup)
```

AST · строки 27–40

```
29 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("EditorPrimitives"), PassParameters, ERDGPassFlags::Raster, [&View, &SimpleElementCollector, DrawRenderState, SceneDepthPriorityGroup](FRHICommandListImmediate& RHICmdList) { FSceneRenderer::SetStereoViewport(RHICmdList, View, 1.0f); SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::OpaqueAndMasked, SceneDepthPriorityGroup, View.GetStereoPassInstanceFactor()); } )
```

<a id="sym-1542653"></a>

## AddSimpleElementCollectorPass::__anon40c9eefb0202

Source/Runtime/Renderer/Private/SceneRenderingUtils.h, строка 34 · function

```
AddSimpleElementCollectorPass::__anon40c9eefb0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 34–38

```
33 Захват лямбды — [&View, &SimpleElementCollector, DrawRenderState, SceneDepthPriorityGroup]
35 Вызывает FSceneRenderer::SetStereoViewport(RHICmdList, View, 1.0f)
37 Вызывает SimpleElementCollector.DrawBatchedElements(RHICmdList, DrawRenderState, View, EBlendModeFilter::OpaqueAndMasked, SceneDepthPriorityGroup, View.GetStereoPassInstanceFactor())
```

<a id="sym-1542654"></a>

## AddBatchedElementsPass

Source/Runtime/Renderer/Private/SceneRenderingUtils.h, строка 43 · function

```
void AddBatchedElementsPass(const FBatchedElements & BatchedElements,FRDGBuilder & GraphBuilder,PassParametersType * PassParameters,const FViewInfo & View,const FMeshPassProcessorRenderState & DrawRenderState)
```

AST · строки 43–57

```
45 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("BatchedElements"), PassParameters, ERDGPassFlags::Raster, [&View, &BatchedElements, DrawRenderState](FRHICommandListImmediate& RHICmdList) { RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f); // Draw the view's batched simple elements(lines, sprites, etc). BatchedElements.Draw(RHICmdList, DrawRenderState, View.FeatureLevel, View, false); } )
```

<a id="sym-1542655"></a>

## AddBatchedElementsPass::__anon40c9eefb0302

Source/Runtime/Renderer/Private/SceneRenderingUtils.h, строка 50 · function

```
AddBatchedElementsPass::__anon40c9eefb0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — [&View, &BatchedElements, DrawRenderState]
51 Вызывает RHICmdList.SetViewport(View.ViewRect.Min.X, View.ViewRect.Min.Y, 0.0f, View.ViewRect.Max.X, View.ViewRect.Max.Y, 1.0f)
54 Вызывает BatchedElements.Draw(RHICmdList, DrawRenderState, View.FeatureLevel, View, false)
```

<a id="sym-1542656"></a>

## UE::Renderer::SceneCapture::Private::ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/SceneRenderingUtils.h, строка 69 · prototype

```
UE::Renderer::SceneCapture::Private::ENUM_CLASS_FLAGS(ESetupViewFamilyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1542657"></a>

## UE::Renderer::SceneCapture::Private::ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/SceneRenderingUtils.h, строка 80 · prototype

```
UE::Renderer::SceneCapture::Private::ENUM_CLASS_FLAGS(ESceneRendererCreationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1542658"></a>

## GetSceneTextureParameters

Source/Runtime/Renderer/Private/SceneTextureParameters.cpp, строка 8 · function

```
FSceneTextureParameters GetSceneTextureParameters(FRDGBuilder & GraphBuilder,const FViewInfo & View)
```

AST · строки 8–11

```
10 Возвращает GetSceneTextureParameters(GraphBuilder, View.GetSceneTextures())
```

<a id="sym-1542659"></a>

## GetSceneTextureParameters

Source/Runtime/Renderer/Private/SceneTextureParameters.cpp, строка 13 · function

```
FSceneTextureParameters GetSceneTextureParameters(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

AST · строки 13–35

```
15 Объявляет — const auto& SystemTextures = FRDGSystemTextures::Get(GraphBuilder);
17 Объявляет — FSceneTextureParameters Parameters;
20 Записывает в Parameters.SceneDepthTexture значение SceneTextures.Depth.Resolve
21 Записывает в Parameters.SceneStencilTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateWithPixelFormat(Parameters.SceneDepthTexture, PF_X24_G8))
25 Записывает в Parameters.GBufferVelocityTexture значение GetIfProduced(SceneTextures.Velocity)
26 Записывает в Parameters.GBufferATexture значение GetIfProduced(SceneTextures.GBufferA)
27 Записывает в Parameters.GBufferBTexture значение GetIfProduced(SceneTextures.GBufferB)
28 Записывает в Parameters.GBufferCTexture значение GetIfProduced(SceneTextures.GBufferC)
29 Записывает в Parameters.GBufferDTexture значение GetIfProduced(SceneTextures.GBufferD)
30 Записывает в Parameters.GBufferETexture значение GetIfProduced(SceneTextures.GBufferE)
31 Записывает в Parameters.GBufferFTexture значение GetIfProduced(SceneTextures.GBufferF, SystemTextures.MidGrey)
32 Записывает в Parameters.GBufferSGGXTexture значение GetIfProduced(SceneTextures.GBufferSGGX)
34 Возвращает Parameters
```

<a id="sym-1542660"></a>

## GetSceneTextureParameters

Source/Runtime/Renderer/Private/SceneTextureParameters.cpp, строка 37 · function

```
FSceneTextureParameters GetSceneTextureParameters(FRDGBuilder & GraphBuilder,TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTextureUniformBuffer)
```

AST · строки 37–54

```
39 Объявляет — FSceneTextureParameters Parameters;
40 Записывает в Parameters.SceneDepthTexture значение (*SceneTextureUniformBuffer)->SceneDepthTexture
41 Если (Parameters.SceneDepthTexture)
43   Записывает в Parameters.SceneStencilTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateWithPixelFormat(Parameters.SceneDepthTexture, PF_X24_G8))
45 Записывает в Parameters.GBufferATexture значение (*SceneTextureUniformBuffer)->GBufferATexture
46 Записывает в Parameters.GBufferBTexture значение (*SceneTextureUniformBuffer)->GBufferBTexture
47 Записывает в Parameters.GBufferCTexture значение (*SceneTextureUniformBuffer)->GBufferCTexture
48 Записывает в Parameters.GBufferDTexture значение (*SceneTextureUniformBuffer)->GBufferDTexture
49 Записывает в Parameters.GBufferETexture значение (*SceneTextureUniformBuffer)->GBufferETexture
50 Записывает в Parameters.GBufferFTexture значение (*SceneTextureUniformBuffer)->GBufferFTexture
51 Записывает в Parameters.GBufferVelocityTexture значение (*SceneTextureUniformBuffer)->GBufferVelocityTexture
52 Записывает в Parameters.GBufferSGGXTexture значение (*SceneTextureUniformBuffer)->GBufferSGGXTexture
53 Возвращает Parameters
```

<a id="sym-1542661"></a>

## GetSceneLightingChannelParameters

Source/Runtime/Renderer/Private/SceneTextureParameters.cpp, строка 56 · function

```
FSceneLightingChannelParameters GetSceneLightingChannelParameters(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureRef LightingChannelsTexture)
```

AST · строки 56–75

```
58 Объявляет — FSceneLightingChannelParameters Parameters;
63 Если (LightingChannelsTexture && View.bUsesLightingChannels)
65   Записывает в Parameters.SceneLightingChannels значение LightingChannelsTexture
66   Записывает в Parameters.bSceneLightingChannelsValid значение true
68 Иначе
70   Записывает в Parameters.SceneLightingChannels значение GSystemTextures.GetZeroUIntDummy(GraphBuilder)
71   Записывает в Parameters.bSceneLightingChannelsValid значение false
74 Возвращает Parameters
```

<a id="sym-1542662"></a>

## GetEyeAdaptationBuffer

Source/Runtime/Renderer/Private/SceneTextureParameters.cpp, строка 77 · function

```
FRDGBufferRef GetEyeAdaptationBuffer(FRDGBuilder & GraphBuilder,const FSceneView & View)
```

AST · строки 77–87

```
79 Если (View.HasValidEyeAdaptationBuffer())
81   Возвращает GraphBuilder.RegisterExternalBuffer(View.GetEyeAdaptationBuffer(), ERDGBufferFlags::MultiFrame)
83 Иначе
85   Возвращает GSystemTextures.GetDefaultStructuredBuffer(GraphBuilder, sizeof(FVector4f), FVector4f::One())
```

<a id="sym-1542663"></a>

## SHADER_PARAMETER_RDG_TEXTURE

Source/Runtime/Renderer/Private/SceneTextureParameters.h, строка 11 · prototype

```
FSceneTextureParameters, SHADER_PARAMETER_RDG_TEXTURE(Texture2D,SceneDepthTexture)
```

[Одноимённые определения макроса](macros.md#macro-1782)

<a id="sym-1542664"></a>

## GetSceneTextureParameters

Source/Runtime/Renderer/Private/SceneTextureParameters.h, строка 27 · prototype

```
FSceneTextureParameters GetSceneTextureParameters(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542659)

Комментарий исходника

```
Constructs scene texture parameters from the scene texture blackboard struct.
```

<a id="sym-1542665"></a>

## GetSceneTextureParameters

Source/Runtime/Renderer/Private/SceneTextureParameters.h, строка 30 · prototype

```
FSceneTextureParameters GetSceneTextureParameters(FRDGBuilder & GraphBuilder,TRDGUniformBufferRef<FSceneTextureUniformParameters> SceneTextureUniformBuffer)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542660)

Комментарий исходника

```
Constructs scene texture parameters from the scene texture uniform buffer. Useful if you prefer to use loose parameters.
```

<a id="sym-1542666"></a>

## SHADER_PARAMETER

Source/Runtime/Renderer/Private/SceneTextureParameters.h, строка 35 · prototype

```
FSceneLightingChannelParameters, SHADER_PARAMETER(uint32,bSceneLightingChannelsValid)
```

[Одноимённые определения макроса](macros.md#macro-1779)

Комментарий исходника

```
SceneLightingChannels needs to be accessed with SceneLightingChannels.Load(), so a shader accessing
needs to know when it not valid since SceneLightingChannels could end up being a dummy system texture.
```

<a id="sym-1542667"></a>

## GetEyeAdaptationBuffer

Source/Runtime/Renderer/Private/SceneTextureParameters.h, строка 43 · prototype

```
FRDGBufferRef GetEyeAdaptationBuffer(FRDGBuilder & GraphBuilder,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542662)

Комментарий исходника

```
Returns a render graph buffer resource reference onto the eye adaptation or fallback.
```

<a id="sym-1542668"></a>

## FHZBBuildPS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 40 · prototype

```
FHZBBuildPS::DECLARE_GLOBAL_SHADER(FHZBBuildPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1542669"></a>

## FHZBBuildPS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 47 · function

```
FParameters, FHZBBuildPS::SHADER_PARAMETER_STRUCT_INCLUDE(FSharedHZBParameters,Shared)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 47–55

```
54 Возвращает true
```

<a id="sym-1542670"></a>

## FHZBBuildPS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 57 · function

```
void FHZBBuildPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.SetRenderTargetOutputFormat с аргументами 0, PF_R32_FLOAT. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает OutEnvironment.SetRenderTargetOutputFormat(0, PF_R32_FLOAT)
```

<a id="sym-1542671"></a>

## FHZBBuildCS::DECLARE_GLOBAL_SHADER

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 65 · prototype

```
FHZBBuildCS::DECLARE_GLOBAL_SHADER(FHZBBuildCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-1542672"></a>

## FHZBBuildCS::SHADER_USE_PARAMETER_STRUCT

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 66 · prototype

```
FHZBBuildCS::SHADER_USE_PARAMETER_STRUCT(FHZBBuildCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-1542673"></a>

## FHZBBuildCS::SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 78 · function

```
FParameters, FHZBBuildCS::SHADER_PARAMETER_STRUCT_INCLUDE(FSharedHZBParameters,Shared)
```

Границы Ctags · строки 78–100

```
86 Объявляет — FPermutationDomain PermutationVector(Parameters.PermutationId);
89 Если (PermutationVector.Get<FDimFroxels>() && !DoesPlatformSupportVirtualShadowMaps(Parameters.Platform))
91   Возвращает false
94 Если (!PermutationVector.Get<FDimFurthest>() && !PermutationVector.Get<FDimClosest>())
96   Возвращает false
99 Возвращает true
```

<a id="sym-1542674"></a>

## HZBBuildUseCompute

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 106 · function

```
bool HZBBuildUseCompute(EShaderPlatform ShaderPlatform)
```

AST · строки 106–109

```
108 Возвращает CVarHZBBuildUseCompute.GetValueOnRenderThread() == 1
```

<a id="sym-1542675"></a>

## BuildHZB

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 111 · function

```
void BuildHZB(FRDGBuilder & GraphBuilder,FRDGTextureRef SceneDepth,FRDGTextureRef VisBufferTexture,const FIntRect ViewRect,ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform,const TCHAR * ClosestHZBName,FRDGTextureRef * OutClosestHZBTexture,const TCHAR * FurthestHZBName,FRDGTextureRef * OutFurthestHZBTexture,EPixelFormat Format,const FBuildHZBAsyncComputeParams * AsyncComputeParams,const Froxel::FViewData * OutFroxelViewData,FExtraParameters ExtraParameters)
```

AST с фрагментами · строки 111–370

```
127 Вызывает RDG_EVENT_SCOPE(GraphBuilder, "BuildHZB")
128 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BuildHZB)
130 Объявляет — uint32 SizeShift = 1u;
131 Если (ExtraParameters.bLevel0Unscaled)
133   Записывает в SizeShift значение 0u
136 Объявляет — FIntPoint HZBSize;
137 Записывает в HZBSize.X значение FMath::Max( FPlatformMath::RoundUpToPowerOfTwo( ViewRect.Width() ) >> SizeShift, 1u )
138 Записывает в HZBSize.Y значение FMath::Max( FPlatformMath::RoundUpToPowerOfTwo( ViewRect.Height() ) >> SizeShift, 1u )
140 Объявляет — int32 NumMips = FMath::Max(FMath::FloorToInt(FMath::Log2(FMath::Max<float>(HZBSize.X, HZBSize.Y))), 1);
142 Объявляет — bool bReduceClosestDepth = OutClosestHZBTexture != nullptr;
144 Объявляет — bool bUseCompute = bReduceClosestDepth || (VisBufferTexture != nullptr) || HZBBuildUseCompute(ShaderPlatform);
146 Объявляет — FRDGTextureDesc HZBDesc = FRDGTextureDesc::Create2D( HZBSize, Format, FClearValueBinding::None, TexCreate_ShaderResource | (bUseCompute ? TexCreate_UAV : TexCreate_RenderTargetable), NumMips);
151 Обновляет HZBDesc.Flags операцией |= с GFastVRamConfig.HZB
156 Объявляет — FRDGTextureRef FurthestHZBTexture = GraphBuilder.CreateTexture(HZBDesc, FurthestHZBName);
158 Объявляет — FRDGTextureRef ClosestHZBTexture = nullptr;
159 Если (bReduceClosestDepth)
161   Записывает в ClosestHZBTexture значение GraphBuilder.CreateTexture(HZBDesc, ClosestHZBName)
164 Объявляет — int32 MaxMipBatchSize = bUseCompute ? FHZBBuildCS::kMaxMipBatchSize : 1;
167 Объявляет — int32 MaxMipBatchSizeFirstPass = MaxMipBatchSize;
170 Если (bUseCompute && bReduceClosestDepth && OutFroxelViewData != nullptr && GRHIGlobals.MaxSimultaneousUAVs < 10)
173   Записывает в MaxMipBatchSizeFirstPass значение 3
176 Объявляет — auto ReduceMips = [&]( FRDGTextureSRVRef ParentTextureMip, FIntPoint SrcSize, int32 MipBatchSize, int32 StartDestMip, FVector4f DispatchThreadIdToBufferUV, FVector2D InputViewportMaxBound, FIntVector4 PixelViewPortMinMax, bool bOutputClosest, bool bOutputFurthest, bool bProduceFroxelData, bool bLevel0Copy) { FSharedHZBParameters ShaderParameters; ShaderParameters.InvSize = FVector2f(1.0f / SrcSize.X, 1.0f / SrcSize.Y); ShaderParameters.InputViewportMaxBound = FVector2f(InputViewportMaxBound); // LWC_TODO: Precision loss ShaderParameters.DispatchThreadIdToBufferUV = DispatchThreadIdToBufferUV; ShaderParameters.PixelViewPortMinMax = PixelViewPortMinMax; ShaderParameters.VisBufferTexture = VisBufferTexture; ShaderParameters.ParentTextureMip = ParentTextureMip; ShaderParameters.ParentTextureMipSampler = TStaticSamplerState<SF_Point>::GetRHI(); ShaderParameters.SceneDepthBias = ExtraParameters.SceneDepthBias; ShaderParameters.InvDeviceZToWorldZTransform = ExtraParameters.InvDeviceZToWorldZTransform; FIntPoint DstSize = FIntPoint::DivideAndRoundUp(HZBSize, 1 << StartDestMip); if (bUseCompute) { int32 EndDestMip = FMath::Min(StartDestMip + MipBatchSize, NumMips); FHZBBuildCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FHZBBuildCS::FParameters>(); PassParameters->Shared = ShaderParameters; for (int32 DestMip = StartDestMip; DestMip < EndDestMip; DestMip++) { if (bOutputFurthest) { PassParameters->FurthestHZBOutput[DestMip - StartDestMip] = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(FurthestHZBTexture, DestMip)); } if (bOutputClosest) { PassParameters->ClosestHZBOutput[DestMip - StartDestMip] = GraphBuilder.CreateUAV(FRDGTextureUAVDesc(ClosestHZBTexture, DestMip)); } } int32 VisBufferFormat = 0; if( VisBufferTexture && StartDestMip == 0 ) { const int32 VisBufferFormatR32G32 = 1; const int32 VisBufferFormatR32 = 2; const int32 VisBufferFormatR64 = 3; const int32 VisBufferFormatR32Copy = 4; if (VisBufferTexture->Desc.Format == PF_R32_UINT) { VisBufferFormat = bLevel0Copy ? VisBufferFormatR32Copy : VisBufferFormatR32; } else if (VisBufferTexture->Desc.Format == PF_R64_UINT) { // Vulkan uses a single UlongType that can't be viewed as a R32G32 VisBufferFormat = VisBufferFormatR64; } else { VisBufferFormat = VisBufferFormatR32G32; } } if (bProduceFroxelData) { PassParameters->FroxelBuilder = OutFroxelViewData->GetBuilderParameters(GraphBuilder); } FHZBBuildCS::FPermutationDomain PermutationVector; PermutationVector.Set<FHZBBuildCS::FDimMipLevelCount>(EndDestMip - StartDestMip); PermutationVector.Set<FHZBBuildCS::FDimFurthest>(bOutputFurthest); PermutationVector.Set<FHZBBuildCS::FDimClosest>(bOutputClosest); PermutationVector.Set<FHZBBuildCS::FDimFroxels>(bProduceFroxelData); PermutationVector.Set<FHZBBuildCS::FDimVisBufferFormat>(VisBufferFormat); const bool bAsyncCompute = AsyncComputeParams != nullptr; const ERDGPassFlags PassFlags = bAsyncCompute ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute; TShaderMapRef<FHZBBuildCS> ComputeShader(GetGlobalShaderMap(FeatureLevel), PermutationVector); FRDGPassRef ReduceHZBPass = FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ReduceHZB(mips=[%d;%d]%s%s%s) %dx%d", StartDestMip, EndDestMip - 1, bOutputClosest ? TEXT(" Closest") : TEXT(""), bOutputFurthest ? TEXT(" Furthest") : TEXT(""), bProduceFroxelData ? TEXT(" Froxels") : TEXT(""), DstSize.X, DstSize.Y), PassFlags, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DstSize, 8)); if (AsyncComputeParams && AsyncComputeParams->Prerequisite) { GraphBuilder.AddPassDependency(AsyncComputeParams->Prerequisite, ReduceHZBPass); } } else { check(!bProduceFroxelData); check(bOutputFurthest); check(!bOutputClosest); FHZBBuildPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FHZBBuildPS::FParameters>(); PassParameters->Shared = ShaderParameters; PassParameters->SourceMipIndex = GRHISupportsTextureViews ? 0 : FMath::Max(0, StartDestMip - 1); PassParameters->RenderTargets[0] = FRenderTargetBinding(FurthestHZBTexture, ERenderTargetLoadAction::ENoAction, StartDestMip); FHZBBuildPS::FPermutationDomain PermutationVector; // Use fallback with sampling specific HZB mip index if RHI does not support texture views (OpenGL) PermutationVector.Set<FHZBBuildPS::FDimUseMipIndex>(GRHISupportsTextureViews ? false : true); FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(FeatureLevel); TShaderMapRef<FHZBBuildPS> PixelShader(GlobalShaderMap, PermutationVector); FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("DownsampleHZB(mip=%d) %dx%d", StartDestMip, DstSize.X, DstSize.Y), PixelShader, PassParameters, FIntRect(0, 0, DstSize.X, DstSize.Y)); } };
305 Объявляет — FRDGTextureSRVRef ParentTextureMip = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(SceneDepth));
306 Объявляет — FIntPoint SrcSize = (VisBufferTexture && !ExtraParameters.bLevel0Unscaled) ? VisBufferTexture->Desc.Extent : ParentTextureMip->Desc.Texture->Desc.Extent;
308 Объявляет — FVector4f DispatchThreadIdToBufferUV;
309 Записывает в DispatchThreadIdToBufferUV.X значение 2.0f / float(SrcSize.X)
310 Записывает в DispatchThreadIdToBufferUV.Y значение 2.0f / float(SrcSize.Y)
311 Записывает в DispatchThreadIdToBufferUV.Z значение ViewRect.Min.X / float(SrcSize.X)
312 Записывает в DispatchThreadIdToBufferUV.W значение ViewRect.Min.Y / float(SrcSize.Y)
314 Объявляет — FVector2D InputViewportMaxBound = FVector2D( float(ViewRect.Max.X - 0.5f) / float(SrcSize.X), float(ViewRect.Max.Y - 0.5f) / float(SrcSize.Y));
317 Объявляет — FIntVector4 PixelViewPortMinMax = FIntVector4( ViewRect.Min.X, ViewRect.Min.Y, ViewRect.Max.X - 1, ViewRect.Max.Y - 1);
321 Вызывает ReduceMips( ParentTextureMip, SrcSize, MaxMipBatchSizeFirstPass, /* StartDestMip = */ 0, DispatchThreadIdToBufferUV, InputViewportMaxBound, PixelViewPortMinMax, /* bOutputClosest = */ bReduceClosestDepth, /* bOutputFurthest = */ true, OutFroxelViewData != nullptr, ExtraParameters.bLevel0Unscaled)
331 Цикл — for (int32 StartDestMip = MaxMipBatchSizeFirstPass; StartDestMip < NumMips; StartDestMip += MaxMipBatchSize)
333   Объявляет — FIntPoint SrcSize = FIntPoint::DivideAndRoundUp(HZBSize, 1 << int32(StartDestMip - 1));
335   Объявляет — FVector4f DispatchThreadIdToBufferUV;
336   Записывает в DispatchThreadIdToBufferUV.X значение 2.0f / float(SrcSize.X)
337   Записывает в DispatchThreadIdToBufferUV.Y значение 2.0f / float(SrcSize.Y)
338   Записывает в DispatchThreadIdToBufferUV.Z значение 0.0f
339   Записывает в DispatchThreadIdToBufferUV.W значение 0.0f
341   Объявляет — FVector2D InputViewportMaxBound(1.0f, 1.0f);
342   Объявляет — FIntVector4 PixelViewPortMinMax = FIntVector4(0, 0, SrcSize.X - 1, SrcSize.Y - 1);
345   Объявляет — FRDGTextureSRVRef ParentTextureMip = GraphBuilder.CreateSRV(GRHISupportsTextureViews ? FRDGTextureSRVDesc::CreateForMipLevel(FurthestHZBTexture, StartDestMip - 1) : FRDGTextureSRVDesc::Create(FurthestHZBTexture));
346   Вызывает ReduceMips(ParentTextureMip, SrcSize, MaxMipBatchSize, StartDestMip, DispatchThreadIdToBufferUV, InputViewportMaxBound, PixelViewPortMinMax, /* bOutputClosest = */ false, /* bOutputFurthest = */ true, false, false)
352   Если (bReduceClosestDepth)
354     Вызывает check(ClosestHZBTexture)
355     Объявляет — FRDGTextureSRVRef ParentTextureMip = GraphBuilder.CreateSRV(GRHISupportsTextureViews ? FRDGTextureSRVDesc::CreateForMipLevel(ClosestHZBTexture, StartDestMip - 1) : FRDGTextureSRVDesc::Create(ClosestHZBTexture));
356     Вызывает ReduceMips(ParentTextureMip, SrcSize, MaxMipBatchSize, StartDestMip, DispatchThreadIdToBufferUV, InputViewportMaxBound, PixelViewPortMinMax, /* bOutputClosest = */ true, /* bOutputFurthest = */ false, false, false)
363 Вызывает check(OutFurthestHZBTexture)
364 Записывает в *OutFurthestHZBTexture значение FurthestHZBTexture
366 Если (OutClosestHZBTexture)
368   Записывает в *OutClosestHZBTexture значение ClosestHZBTexture
```

<a id="sym-1542676"></a>

## BuildHZB::__anone4e2f0780102

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 184 · function

```
BuildHZB::__anone4e2f0780102( FRDGTextureSRVRef ParentTextureMip, FIntPoint SrcSize, int32 MipBatchSize, int32 StartDestMip, FVector4f DispatchThreadIdToBufferUV, FVector2D InputViewportMaxBound, FIntVector4 PixelViewPortMinMax, bool bOutputClosest, bool bOutputFurthest, bool bProduceFroxelData, bool bLevel0Copy)
```

Лямбда AST · строки 184–301

```
176 Захват лямбды — [&]
186 Объявляет — FSharedHZBParameters ShaderParameters;
187 Записывает в ShaderParameters.InvSize значение FVector2f(1.0f / SrcSize.X, 1.0f / SrcSize.Y)
188 Записывает в ShaderParameters.InputViewportMaxBound значение FVector2f(InputViewportMaxBound)
189 Записывает в ShaderParameters.DispatchThreadIdToBufferUV значение DispatchThreadIdToBufferUV
190 Записывает в ShaderParameters.PixelViewPortMinMax значение PixelViewPortMinMax
191 Записывает в ShaderParameters.VisBufferTexture значение VisBufferTexture
192 Записывает в ShaderParameters.ParentTextureMip значение ParentTextureMip
193 Записывает в ShaderParameters.ParentTextureMipSampler значение TStaticSamplerState<SF_Point>::GetRHI()
194 Записывает в ShaderParameters.SceneDepthBias значение ExtraParameters.SceneDepthBias
195 Записывает в ShaderParameters.InvDeviceZToWorldZTransform значение ExtraParameters.InvDeviceZToWorldZTransform
197 Объявляет — FIntPoint DstSize = FIntPoint::DivideAndRoundUp(HZBSize, 1 << StartDestMip);
199 Если (bUseCompute)
201   Объявляет — int32 EndDestMip = FMath::Min(StartDestMip + MipBatchSize, NumMips);
203   Объявляет — FHZBBuildCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FHZBBuildCS::FParameters>();
204   Записывает в PassParameters->Shared значение ShaderParameters
206   Цикл — for (int32 DestMip = StartDestMip; DestMip < EndDestMip; DestMip++)
208     Если (bOutputFurthest)
210       Записывает в PassParameters->FurthestHZBOutput[DestMip - StartDestMip] значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(FurthestHZBTexture, DestMip))
212     Если (bOutputClosest)
214       Записывает в PassParameters->ClosestHZBOutput[DestMip - StartDestMip] значение GraphBuilder.CreateUAV(FRDGTextureUAVDesc(ClosestHZBTexture, DestMip))
218   Объявляет — int32 VisBufferFormat = 0;
219   Если ( VisBufferTexture && StartDestMip == 0 )
221     Объявляет — const int32 VisBufferFormatR32G32 = 1;
222     Объявляет — const int32 VisBufferFormatR32 = 2;
223     Объявляет — const int32 VisBufferFormatR64 = 3;
224     Объявляет — const int32 VisBufferFormatR32Copy = 4;
226     Если (VisBufferTexture->Desc.Format == PF_R32_UINT)
228       Записывает в VisBufferFormat значение bLevel0Copy ? VisBufferFormatR32Copy : VisBufferFormatR32
230     Иначе
230       Если (VisBufferTexture->Desc.Format == PF_R64_UINT)
233         Записывает в VisBufferFormat значение VisBufferFormatR64
235       Иначе
237         Записывает в VisBufferFormat значение VisBufferFormatR32G32
241   Если (bProduceFroxelData)
243     Записывает в PassParameters->FroxelBuilder значение OutFroxelViewData->GetBuilderParameters(GraphBuilder)
246   Объявляет — FHZBBuildCS::FPermutationDomain PermutationVector;
247   Вызывает PermutationVector.Set<FHZBBuildCS::FDimMipLevelCount>(EndDestMip - StartDestMip)
248   Вызывает PermutationVector.Set<FHZBBuildCS::FDimFurthest>(bOutputFurthest)
249   Вызывает PermutationVector.Set<FHZBBuildCS::FDimClosest>(bOutputClosest)
250   Вызывает PermutationVector.Set<FHZBBuildCS::FDimFroxels>(bProduceFroxelData)
251   Вызывает PermutationVector.Set<FHZBBuildCS::FDimVisBufferFormat>(VisBufferFormat)
253   Объявляет — const bool bAsyncCompute = AsyncComputeParams != nullptr;
254   Объявляет — const ERDGPassFlags PassFlags = bAsyncCompute ? ERDGPassFlags::AsyncCompute : ERDGPassFlags::Compute;
256   Объявляет — TShaderMapRef<FHZBBuildCS> ComputeShader(GetGlobalShaderMap(FeatureLevel), PermutationVector);
257   Объявляет — FRDGPassRef ReduceHZBPass = FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ReduceHZB(mips=[%d;%d]%s%s%s) %dx%d", StartDestMip, EndDestMip - 1, bOutputClosest ? TEXT(" Closest") : TEXT(""), bOutputFurthest ? TEXT(" Furthest") : TEXT(""), bProduceFroxelData ? TEXT(" Froxels") : TEXT(""), DstSize.X, DstSize.Y), PassFlags, ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(DstSize, 8));
270   Если (AsyncComputeParams && AsyncComputeParams->Prerequisite)
272     Вызывает GraphBuilder.AddPassDependency(AsyncComputeParams->Prerequisite, ReduceHZBPass)
275 Иначе
277   Вызывает check(!bProduceFroxelData)
278   Вызывает check(bOutputFurthest)
279   Вызывает check(!bOutputClosest)
281   Объявляет — FHZBBuildPS::FParameters* PassParameters = GraphBuilder.AllocParameters<FHZBBuildPS::FParameters>();
282   Записывает в PassParameters->Shared значение ShaderParameters
283   Записывает в PassParameters->SourceMipIndex значение GRHISupportsTextureViews ? 0 : FMath::Max(0, StartDestMip - 1)
284   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(FurthestHZBTexture, ERenderTargetLoadAction::ENoAction, StartDestMip)
286   Объявляет — FHZBBuildPS::FPermutationDomain PermutationVector;
288   Вызывает PermutationVector.Set<FHZBBuildPS::FDimUseMipIndex>(GRHISupportsTextureViews ? false : true)
290   Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(FeatureLevel);
291   Объявляет — TShaderMapRef<FHZBBuildPS> PixelShader(GlobalShaderMap, PermutationVector);
293   Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("DownsampleHZB(mip=%d) %dx%d", StartDestMip, DstSize.X, DstSize.Y), PixelShader, PassParameters, FIntRect(0, 0, DstSize.X, DstSize.Y))
```

<a id="sym-1542677"></a>

## BuildHZBFurthest

Source/Runtime/Renderer/Private/SceneTextureReductions.cpp, строка 372 · function

```
void BuildHZBFurthest(FRDGBuilder & GraphBuilder,FRDGTextureRef SceneDepth,FRDGTextureRef VisBufferTexture,const FIntRect ViewRect,ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform,const TCHAR * FurthestHZBName,FRDGTextureRef * OutFurthestHZBTexture,EPixelFormat Format,const FBuildHZBAsyncComputeParams * AsyncComputeParams,FExtraParameters ExtraParameters)
```

AST · строки 372–401

```
386 Вызывает BuildHZB( GraphBuilder, SceneDepth, VisBufferTexture, ViewRect, FeatureLevel, ShaderPlatform, TEXT("HZBClosest"), nullptr, FurthestHZBName, OutFurthestHZBTexture, Format, AsyncComputeParams, nullptr, ExtraParameters)
```

<a id="sym-1542678"></a>

## BuildHZB

Source/Runtime/Renderer/Private/SceneTextureReductions.h, строка 29 · prototype

```
void BuildHZB(FRDGBuilder & GraphBuilder,FRDGTextureRef SceneDepth,FRDGTextureRef VisBufferTexture,const FIntRect ViewRect,ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform,const TCHAR * ClosestHZBName,FRDGTextureRef * OutClosestHZBTexture,const TCHAR * FurthestHZBName,FRDGTextureRef * OutFurthestHZBTexture,EPixelFormat Format=BuildHZBDefaultPixelFormat,const FBuildHZBAsyncComputeParams * AsyncComputeParams=nullptr,const Froxel::FViewData * OutFroxelData=nullptr,FExtraParameters ExtraParameters={})
```

[Разбор связанной реализации](symbols-1543.md#sym-1542675)

<a id="sym-1542679"></a>

## BuildHZBFurthest

Source/Runtime/Renderer/Private/SceneTextureReductions.h, строка 47 · prototype

```
void BuildHZBFurthest(FRDGBuilder & GraphBuilder,FRDGTextureRef SceneDepth,FRDGTextureRef VisBufferTexture,const FIntRect ViewRect,ERHIFeatureLevel::Type FeatureLevel,EShaderPlatform ShaderPlatform,const TCHAR * FurthestHZBName,FRDGTextureRef * OutFurthestHZBTexture,EPixelFormat Format=BuildHZBDefaultPixelFormat,const FBuildHZBAsyncComputeParams * AsyncComputeParams=nullptr,FExtraParameters ExtraParameters={})
```

[Разбор связанной реализации](symbols-1543.md#sym-1542677)

Комментарий исходника

```
Build only the furthest HZB
```

<a id="sym-1542680"></a>

## RDG_REGISTER_BLACKBOARD_STRUCT

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 82 · prototype

```
RDG_REGISTER_BLACKBOARD_STRUCT(FSceneTextures)
```

[Одноимённые определения макроса](macros.md#macro-1714)

<a id="sym-1542681"></a>

## FSceneTextures::GetGBufferFFormatAndCreateFlags

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 84 · function

```
EPixelFormat FSceneTextures::GetGBufferFFormatAndCreateFlags(ETextureCreateFlags & OutCreateFlags)
```

AST · строки 84–102

```
86 Объявляет — const int32 GBufferFormat = CVarGBufferFormat.GetValueOnAnyThread();
87 Объявляет — const bool bHighPrecisionGBuffers = (GBufferFormat >= EGBufferFormat::Force16BitsPerChannel);
88 Объявляет — const bool bEnforce8BitPerChannel = (GBufferFormat == EGBufferFormat::Force8BitsPerChannel);
89 Объявляет — EPixelFormat NormalGBufferFormat = bHighPrecisionGBuffers ? PF_FloatRGBA : PF_B8G8R8A8;
91 Если (bEnforce8BitPerChannel)
93   Записывает в NormalGBufferFormat значение PF_B8G8R8A8
95 Иначе
95   Если (GBufferFormat == EGBufferFormat::HighPrecisionNormals)
97     Записывает в NormalGBufferFormat значение PF_FloatRGBA
100 Записывает в OutCreateFlags значение TexCreate_RenderTargetable | TexCreate_ShaderResource | GFastVRamConfig.GBufferF
101 Возвращает NormalGBufferFormat
```

<a id="sym-1542682"></a>

## FindStereoRenderTargetManager

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 104 · function

```
IStereoRenderTargetManager * FindStereoRenderTargetManager()
```

AST · строки 104–112

```
106 Если (!GEngine->StereoRenderingDevice.IsValid() || !GEngine->StereoRenderingDevice->IsStereoEnabled())
108   Возвращает nullptr
111 Возвращает GEngine->StereoRenderingDevice->GetRenderTargetManager()
```

<a id="sym-1542683"></a>

## FindStereoDepthTexture

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 114 · function

```
TRefCountPtr<FRHITexture> FindStereoDepthTexture(uint32 bSupportsXRDepth,FIntPoint TextureExtent,ETextureCreateFlags RequestedCreateFlags,uint8 NumSamples)
```

AST · строки 114–126

```
116 Если (bSupportsXRDepth == 1)
118   Если (IStereoRenderTargetManager* StereoRenderTargetManager = FindStereoRenderTargetManager())
120     Объявляет — TRefCountPtr<FRHITexture> DepthTex, SRTex;
121     Вызывает StereoRenderTargetManager->AllocateDepthTexture(0, TextureExtent.X, TextureExtent.Y, PF_DepthStencil, 1, RequestedCreateFlags, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource | TexCreate_InputAttachmentRead, DepthTex, SRTex, NumSamples)
122     Возвращает MoveTemp(SRTex)
125 Возвращает nullptr
```

<a id="sym-1542684"></a>

## FindStereoMotionVectorTexture

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 128 · function

```
bool FindStereoMotionVectorTexture(FIntPoint & OutVelocityTextureSize,FTextureRHIRef & OutVelocityTexture,FTextureRHIRef & OutVelocityDepthTexture)
```

AST · строки 128–145

```
130 Если (IStereoRenderTargetManager* StereoRenderTargetManager = FindStereoRenderTargetManager())
132   Если (StereoRenderTargetManager->GetRecommendedMotionVectorTextureSize(OutVelocityTextureSize))
134     Если (StereoRenderTargetManager->GetMotionVectorTexture(0, OutVelocityTextureSize, PF_FloatRGBA, 1, TexCreate_RenderTargetable | TexCreate_ResolveTargetable | TexCreate_ShaderResource | TexCreate_InputAttachmentRead, OutVelocityTexture))
136       Вызывает StereoRenderTargetManager->GetMotionVectorDepthTexture(0, OutVelocityTextureSize, PF_DepthStencil, 1, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource | TexCreate_InputAttachmentRead, OutVelocityDepthTexture)
137       Возвращает true
142 Записывает в OutVelocityTexture значение nullptr
143 Записывает в OutVelocityDepthTexture значение nullptr
144 Возвращает false
```

<a id="sym-1542685"></a>

## FSceneTextureExtentState::Get

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 151 · function

```
FSceneTextureExtentState & FSceneTextureExtentState::Get()
```

Границы Ctags · строки 151–155

```
153 Объявляет — static FSceneTextureExtentState Instance;
154 Возвращает Instance
```

<a id="sym-1542686"></a>

## FSceneTextureExtentState::Compute

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 157 · function

```
FIntPoint FSceneTextureExtentState::Compute(const FSceneViewFamily & ViewFamily)
```

AST · строки 157–364

```
159 Операция — enum ESizingMethods { RequestedSize, ScreenRes, Grow, VisibleSizingMethodsCount }
160 Объявляет — ESizingMethods SceneTargetsSizingMethod = Grow;
162 Объявляет — bool bIsSceneCapture = false;
163 Объявляет — bool bIsReflectionCapture = false;
164 Объявляет — bool bIsVRScene = false;
166 Объявляет — bool bExcludeFromHistoryUpdate = false;
170 Если (ViewFamily.Views[0]->CustomRenderPass)
172   Перебор — for (const FSceneView* View : ViewFamily.Views)
174     Обновляет bIsSceneCapture операцией |= с View->bIsSceneCapture
175     Обновляет bIsReflectionCapture операцией |= с View->bIsReflectionCapture
176     Обновляет bExcludeFromHistoryUpdate операцией |= с View->bExcludeFromSceneTextureExtents
179 Иначе
181   Перебор — for (const FSceneView* View : ViewFamily.AllViews)
184     Если (View->CustomRenderPass && View->bExcludeFromSceneTextureExtents)
186       Переходит к следующей итерации — continue;
189     Обновляет bIsSceneCapture операцией |= с View->bIsSceneCapture
190     Обновляет bIsReflectionCapture операцией |= с View->bIsReflectionCapture
191     Обновляет bIsVRScene операцией |= с (IStereoRendering::IsStereoEyeView(*View) && GEngine->XRSystem.IsValid())
192     Обновляет bExcludeFromHistoryUpdate операцией |= с View->bExcludeFromSceneTextureExtents
196 Объявляет — FIntPoint DesiredExtent = FIntPoint::ZeroValue;
197 Объявляет — FIntPoint DesiredFamilyExtent = FSceneRenderer::GetDesiredInternalBufferSize(ViewFamily);
200 Объявляет — bool bUseResizeMethodCVar = true;
202 Если (CVarSceneTargetsResizeMethodForceOverride.GetValueOnRenderThread() != 1)
204   Если (!FPlatformProperties::SupportsWindowedMode() || bIsVRScene)
206     Если (bIsVRScene)
208       Если (!bIsSceneCapture && !bIsReflectionCapture)
212         Если (DesiredFamilyExtent.X != LastStereoExtent.X || DesiredFamilyExtent.Y != LastStereoExtent.Y)
214           Записывает в LastStereoExtent значение DesiredFamilyExtent
215           Вызывает UE_LOGF(LogRenderer, Warning, "Resizing VR buffer to %d by %d", DesiredFamilyExtent.X, DesiredFamilyExtent.Y)
217         Записывает в SceneTargetsSizingMethod значение RequestedSize
219       Иначе
223         Если (DesiredFamilyExtent.X > LastStereoExtent.X || DesiredFamilyExtent.Y > LastStereoExtent.Y)
225           Если (LastStereoExtent.X > 0 && bIsSceneCapture)
227             Объявляет — static bool DisplayedCaptureSizeWarning = false;
228             Если (!DisplayedCaptureSizeWarning)
230               Записывает в DisplayedCaptureSizeWarning значение true
231               Вызывает UE_LOGF(LogRenderer, Warning, "Scene capture of %d by %d is larger than the current VR target. If this is deliberate for a capture that is being done for multiple frames, consider the performance and memory implications. " "To disable this warning and ensure optimal behavior with this path, set r.SceneRenderTargetResizeMethod to 2, and r.SceneRenderTargetResizeMethodForceOverride to 1.", DesiredFamilyExtent.X, DesiredFamilyExtent.Y)
237           Записывает в SceneTargetsSizingMethod значение RequestedSize
239         Иначе
241           Записывает в SceneTargetsSizingMethod значение Grow
245     Иначе
248       Записывает в SceneTargetsSizingMethod значение RequestedSize
250     Записывает в bUseResizeMethodCVar значение false
252   Иначе
252     Если (GIsEditor)
255       Записывает в SceneTargetsSizingMethod значение Grow
256       Записывает в bUseResizeMethodCVar значение false
260 Если (bUseResizeMethodCVar)
265   Записывает в SceneTargetsSizingMethod значение (ESizingMethods)FMath::Clamp(CVarSceneTargetsResizeMethod.GetValueOnRenderThread(), 0, (int32)VisibleSizingMethodsCount - 1)
269 Выбор ветви — switch (SceneTargetsSizingMethod)
271   Ветка RequestedSize
272     Записывает в DesiredExtent значение DesiredFamilyExtent
273     Выходит из ближайшего цикла или switch — break;
275   Ветка ScreenRes
276     Записывает в DesiredExtent значение FIntPoint(GSystemResolution.ResX, GSystemResolution.ResY)
277     Выходит из ближайшего цикла или switch — break;
279   Ветка Grow
280     Записывает в DesiredExtent значение FIntPoint( FMath::Max((int32)LastExtent.X, DesiredFamilyExtent.X), FMath::Max((int32)LastExtent.Y, DesiredFamilyExtent.Y))
283     Выходит из ближайшего цикла или switch — break;
285   Ветка default
286     Вызывает checkNoEntry()
289 Объявляет — const uint32 FrameNumber = ViewFamily.FrameNumber;
290 Если (ThisFrameNumber != FrameNumber)
292   Записывает в ThisFrameNumber значение FrameNumber
293   Если (++DesiredExtentIndex == ExtentHistoryCount)
295     Обновляет DesiredExtentIndex операцией -= с ExtentHistoryCount
298   Записывает в LargestDesiredExtents[DesiredExtentIndex] значение FIntPoint::ZeroValue
299   Записывает в HistoryFlags[DesiredExtentIndex] значение ERenderTargetHistory::None
303 Объявляет — FIntPoint& LargestDesiredExtentThisFrame = LargestDesiredExtents[DesiredExtentIndex];
304 Объявляет — bool bIsHighResScreenshot = GIsHighResScreenshot;
306 Если (!bExcludeFromHistoryUpdate)
308   Записывает в LargestDesiredExtentThisFrame значение LargestDesiredExtentThisFrame.ComponentMax(DesiredExtent)
309   Вызывает UpdateHistoryFlags(HistoryFlags[DesiredExtentIndex], bIsSceneCapture, bIsReflectionCapture, bIsHighResScreenshot)
314 Объявляет — bool bAllowDelayResize = !GIsHighResScreenshot && !bIsVRScene;
320 Если (bAllowDelayResize && !bIsReflectionCapture && !bExcludeFromHistoryUpdate && !AnyCaptureRenderedRecently<ExtentHistoryCount>(ERenderTargetHistory::MaskAll))
322   Объявляет — const bool bAspectRatioChanged = !LastExtent.Y || !FMath::IsNearlyEqual( (float)LastExtent.X / LastExtent.Y, (float)DesiredExtent.X / DesiredExtent.Y);
328   Если (bAspectRatioChanged)
330     Записывает в bAllowDelayResize значение false
336     Цикл — for (int32 i = 0; i < ExtentHistoryCount; ++i)
338       Записывает в LargestDesiredExtents[i] значение FIntPoint::ZeroValue
339       Записывает в HistoryFlags[i] значение ERenderTargetHistory::None
343 Объявляет — const bool bAnyHighresScreenshotRecently = AnyCaptureRenderedRecently<ExtentHistoryCount>(ERenderTargetHistory::HighresScreenshot);
344 Если (bAnyHighresScreenshotRecently != GIsHighResScreenshot)
346   Записывает в bAllowDelayResize значение false
349 Если (bAllowDelayResize)
351   Цикл — for (int32 i = 0; i < ExtentHistoryCount; ++i)
353     Записывает в DesiredExtent значение DesiredExtent.ComponentMax(LargestDesiredExtents[i])
357 Вызывает check(DesiredExtent.X > 0 && DesiredExtent.Y > 0)
358 Вызывает QuantizeSceneBufferSize(DesiredExtent, DesiredExtent)
359 Если (!bExcludeFromHistoryUpdate)
361   Записывает в LastExtent значение DesiredExtent
363 Возвращает DesiredExtent
```

<a id="sym-1542687"></a>

## FSceneTextureExtentState::ResetHistory

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 366 · function

```
void FSceneTextureExtentState::ResetHistory()
```

AST · строки 366–370

```
368 Записывает в LastStereoExtent значение FIntPoint(0, 0)
369 Записывает в LastExtent значение FIntPoint(0, 0)
```

<a id="sym-1542688"></a>

## FSceneTextureExtentState::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 381 · prototype

```
FSceneTextureExtentState::FRIEND_ENUM_CLASS_FLAGS(ERenderTargetHistory)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1542689"></a>

## FSceneTextureExtentState::UpdateHistoryFlags

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 383 · function

```
void FSceneTextureExtentState::UpdateHistoryFlags(ERenderTargetHistory & Flags,bool bIsSceneCapture,bool bIsReflectionCapture,bool bIsHighResScreenShot)
```

AST · строки 383–388

```
385 Обновляет Flags операцией |= с bIsSceneCapture ? ERenderTargetHistory::SceneCapture : ERenderTargetHistory::None
386 Обновляет Flags операцией |= с bIsReflectionCapture ? ERenderTargetHistory::ReflectionCapture : ERenderTargetHistory::None
387 Обновляет Flags операцией |= с bIsHighResScreenShot ? ERenderTargetHistory::HighresScreenshot : ERenderTargetHistory::None
```

<a id="sym-1542690"></a>

## FSceneTextureExtentState::AnyCaptureRenderedRecently

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 391 · function

```
bool FSceneTextureExtentState::AnyCaptureRenderedRecently(ERenderTargetHistory Mask) const
```

AST · строки 391–399

```
393 Объявляет — ERenderTargetHistory Result = ERenderTargetHistory::None;
394 Цикл — for (uint32 EntryIndex = 0; EntryIndex < EntryCount; ++EntryIndex)
396   Обновляет Result операцией |= с HistoryFlags[EntryIndex] & Mask
398 Возвращает Result != ERenderTargetHistory::None
```

<a id="sym-1542691"></a>

## FSceneTextureExtentState::FSceneTextureExtentState

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 401 · function

```
FSceneTextureExtentState::FSceneTextureExtentState()
```

AST · строки 401–405

```
403 Вызывает FMemory::Memset(LargestDesiredExtents, 0)
404 Вызывает FMemory::Memset(HistoryFlags, 0, sizeof(HistoryFlags))
```

<a id="sym-1542692"></a>

## ResetSceneTextureExtentHistory

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 420 · function

```
void ResetSceneTextureExtentHistory()
```

AST · строки 420–423

```
422 Вызывает FSceneTextureExtentState::Get().ResetHistory()
```

<a id="sym-1542693"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 425 · prototype

```
ENUM_CLASS_FLAGS(FSceneTextureExtentState::ERenderTargetHistory)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1542694"></a>

## InitializeSceneTexturesConfig

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 427 · function

```
void InitializeSceneTexturesConfig(FSceneTexturesConfig & Config,const FSceneViewFamily & ViewFamily,FIntPoint ExtentOverride)
```

AST · строки 427–474

```
429 Объявляет — FIntPoint Extent;
430 Если (ExtentOverride.X > 0)
432   Ветка препроцессора — #if DO_CHECK
433     Перебор — for (const FSceneView* View : ViewFamily.Views)
435       Вызывает check(View->UnscaledViewRect.Max.X <= ExtentOverride.X && View->UnscaledViewRect.Max.Y <= ExtentOverride.Y)
438   Записывает в Extent значение ExtentOverride
440 Иначе
442   Записывает в Extent значение FSceneTextureExtentState::Get().Compute(ViewFamily)
444 Объявляет — EShadingPath ShadingPath = GetFeatureLevelShadingPath(ViewFamily.GetFeatureLevel());
446 Объявляет — bool bRequiresAlphaChannel = ShadingPath == EShadingPath::Mobile ? IsMobilePropagateAlphaEnabled(ViewFamily.GetShaderPlatform()) : IsPostProcessingWithAlphaChannelSupported();
447 Объявляет — int32 NumberOfViewsWithMultiviewEnabled = 0;
449 Перебор — for (const FSceneView* View : ViewFamily.AllViews)
451   Обновляет bRequiresAlphaChannel операцией |= с SceneCaptureRequiresAlphaChannel(*View)
452   Обновляет NumberOfViewsWithMultiviewEnabled операцией += с View->bIsMobileMultiViewEnabled ? 1 : 0
455 Вызывает ensureMsgf(NumberOfViewsWithMultiviewEnabled == 0 || NumberOfViewsWithMultiviewEnabled == ViewFamily.AllViews.Num(), TEXT("Either all or no views in a view family should have multiview enabled. Mixing views with enabled and disabled is not allowed."))
458 Объявляет — const bool bAllViewsHaveMultiviewEnabled = NumberOfViewsWithMultiviewEnabled == ViewFamily.AllViews.Num();
460 Объявляет — const bool bNeedsStereoAlloc = ViewFamily.AllViews.ContainsByPredicate([](const FSceneView* View) { return (IStereoRendering::IsStereoEyeView(*View) && (FindStereoRenderTargetManager() != nullptr)); });
465 Объявляет — FSceneTexturesConfigInitSettings SceneTexturesConfigInitSettings;
466 Записывает в SceneTexturesConfigInitSettings.FeatureLevel значение ViewFamily.GetFeatureLevel()
467 Записывает в SceneTexturesConfigInitSettings.Extent значение Extent
468 Записывает в SceneTexturesConfigInitSettings.bRequireMultiView значение ViewFamily.bRequireMultiView && bAllViewsHaveMultiviewEnabled
469 Записывает в SceneTexturesConfigInitSettings.bRequiresAlphaChannel значение bRequiresAlphaChannel
470 Записывает в SceneTexturesConfigInitSettings.bSupportsXRTargetManagerDepthAlloc значение bNeedsStereoAlloc ? 1 : 0
471 Записывает в SceneTexturesConfigInitSettings.ExtraSceneColorCreateFlags значение GFastVRamConfig.SceneColor
472 Записывает в SceneTexturesConfigInitSettings.ExtraSceneDepthCreateFlags значение GFastVRamConfig.SceneDepth
473 Вызывает Config.Init(SceneTexturesConfigInitSettings)
```

<a id="sym-1542695"></a>

## InitializeSceneTexturesConfig::__anon6a2e092b0102

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 461 · function

```
InitializeSceneTexturesConfig::__anon6a2e092b0102(const FSceneView* View)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — []
462 Возвращает (IStereoRendering::IsStereoEyeView(*View) && (FindStereoRenderTargetManager() != nullptr))
```

<a id="sym-1542696"></a>

## UseMSAAStereoDepthTextureDirectly

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 476 · function

```
bool UseMSAAStereoDepthTextureDirectly()
```

AST · строки 476–480

```
478 Объявляет — static int Mode = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.XRMSAAMode"))->GetValueOnAnyThread();
479 Возвращает Mode == 2
```

<a id="sym-1542697"></a>

## FMinimalSceneTextures::InitializeViewFamily

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 482 · function

```
void FMinimalSceneTextures::InitializeViewFamily(FRDGBuilder & GraphBuilder,FViewFamilyInfo & ViewFamily)
```

AST · строки 482–546

```
484 Вызывает checkf(ViewFamily.SceneTextures->Owner == &ViewFamily, TEXT("Scene Textures should only be initialized by their owning view family -- possible duplicate initialization"))
486 Объявляет — const FSceneTexturesConfig& Config = ViewFamily.SceneTexturesConfig;
487 Объявляет — FSceneTextures& SceneTextures = *ViewFamily.SceneTextures;
489 Вызывает checkf(Config.IsValid(), TEXT("Attempted to create scene textures with an empty config."))
491 Записывает в SceneTextures.Config значение Config
496 Объявляет — FTextureRHIRef StereoDepthRHI;
497 Объявляет — bool bUseDepthTextureDirectly = Config.NumSamples == 1 || UseMSAAStereoDepthTextureDirectly();
498 Если (bUseDepthTextureDirectly && (StereoDepthRHI = FindStereoDepthTexture(Config.bSupportsXRTargetManagerDepthAlloc, Config.Extent, ETextureCreateFlags::None, Config.NumSamples)) != nullptr)
501   Записывает в SceneTextures.Depth значение RegisterExternalTexture(GraphBuilder, StereoDepthRHI, TEXT("SceneDepthZ"))
502   Записывает в SceneTextures.Stencil значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateWithPixelFormat(SceneTextures.Depth.Target, PF_X24_G8))
504 Иначе
506   Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(SceneTextures.Config.Extent, PF_DepthStencil, Config.DepthClearValue, Config.DepthCreateFlags, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
507   Записывает в Desc.NumSamples значение Config.NumSamples
508   Вызывает Desc.AliasableFormats.Add(PF_X24_G8)
510   Записывает в SceneTextures.Depth значение GraphBuilder.CreateTexture(Desc, TEXT("SceneDepthZ"))
512   Если (Desc.NumSamples > 1)
514     Записывает в Desc.NumSamples значение 1
516     Если ((StereoDepthRHI = FindStereoDepthTexture(Config.bSupportsXRTargetManagerDepthAlloc, Config.Extent, ETextureCreateFlags::DepthStencilResolveTarget, Desc.NumSamples)) != nullptr)
518       Вызывает ensureMsgf(Desc.ArraySize == StereoDepthRHI->GetDesc().ArraySize, TEXT("Resolve texture does not agree in dimensionality with Target (Resolve.ArraySize=%d, Target.ArraySize=%d)"), Desc.ArraySize, StereoDepthRHI->GetDesc().ArraySize)
520       Записывает в SceneTextures.Depth.Resolve значение RegisterExternalTexture(GraphBuilder, StereoDepthRHI, TEXT("SceneDepthZ"))
522     Иначе
522       Если (Config.bKeepDepthContent)
524         Записывает в SceneTextures.Depth.Resolve значение GraphBuilder.CreateTexture(Desc, TEXT("SceneDepthZ"))
528   Записывает в SceneTextures.Stencil значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateWithPixelFormat(SceneTextures.Depth.Target, PF_X24_G8))
533 Объявляет — const bool bIsMobilePlatform = Config.ShadingPath == EShadingPath::Mobile;
534 Объявляет — const ETextureCreateFlags sRGBFlag = (bIsMobilePlatform && IsMobileColorsRGB()) ? TexCreate_SRGB : TexCreate_None;
537 Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Config.Extent, Config.ColorFormat, Config.ColorClearValue, Config.ColorCreateFlags, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
538 Записывает в Desc.NumSamples значение Config.NumSamples
539 Записывает в SceneTextures.Color значение CreateTextureMSAA(GraphBuilder, Desc, TEXT("SceneColorMS"), TEXT("SceneColor"), GFastVRamConfig.SceneColor | sRGBFlag)
543 Записывает в SceneTextures.CustomDepth значение FCustomDepthTextures::Create(GraphBuilder, Config.Extent, Config.ShaderPlatform, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers)
545 Записывает в SceneTextures.bIsSceneTexturesInitialized значение true
```

<a id="sym-1542698"></a>

## FMinimalSceneTextures::GetSceneTextureShaderParameters

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 548 · function

```
FSceneTextureShaderParameters FMinimalSceneTextures::GetSceneTextureShaderParameters(ERHIFeatureLevel::Type FeatureLevel) const
```

AST · строки 548–560

```
550 Объявляет — FSceneTextureShaderParameters OutSceneTextureShaderParameters;
551 Если (FeatureLevel >= ERHIFeatureLevel::SM5)
553   Записывает в OutSceneTextureShaderParameters.SceneTextures значение UniformBuffer
555 Иначе
557   Записывает в OutSceneTextureShaderParameters.MobileSceneTextures значение MobileUniformBuffer
559 Возвращает OutSceneTextureShaderParameters
```

<a id="sym-1542699"></a>

## GetUserSceneTextureTileRect

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 567 · function

```
FIntRect GetUserSceneTextureTileRect(const FViewInfo & View,FIntPoint Divisor)
```

AST · строки 567–571

```
569 Объявляет — const FIntPoint TileSize = View.UnconstrainedViewRect.Size();
570 Возвращает GetDownscaledViewRect(FIntRect(FIntPoint::ZeroValue, TileSize), TileSize, Divisor)
```

<a id="sym-1542700"></a>

## FMinimalSceneTextures::FindOrAddUserSceneTexture

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 573 · function

```
FRDGTextureRef FMinimalSceneTextures::FindOrAddUserSceneTexture(FRDGBuilder & GraphBuilder,int32 ViewIndex,FName Name,FIntPoint ResolutionDivisor,bool & bOutFirstRender,const UMaterialInterface * MaterialInterface,const FIntRect & OutputRect) const
```

AST · строки 573–658

```
575 Вызывает check(ResolutionDivisor.X >= 1 && ResolutionDivisor.Y >= 1)
577 Объявляет — bool bFound = false;
579 Объявляет — TArray<FTransientUserSceneTexture>* TransientTextures = UserSceneTextures.Find(Name);
580 Если (TransientTextures)
582   Если ((*TransientTextures)[0].ResolutionDivisor == ResolutionDivisor)
584     Записывает в bFound значение true
587   Цикл — for (int32 TextureIndex = 1; TextureIndex < TransientTextures->Num(); ++TextureIndex)
589     Если ((*TransientTextures)[TextureIndex].ResolutionDivisor == ResolutionDivisor)
592       Вызывает TransientTextures->Swap(0, TextureIndex)
593       Записывает в bFound значение true
594       Выходит из ближайшего цикла или switch — break;
598 Иначе
600   Записывает в TransientTextures значение &UserSceneTextures.Add(Name)
603 Если (!bFound)
606   Объявляет — FTransientUserSceneTexture TransientUserTexture;
607   Записывает в TransientUserTexture.ResolutionDivisor значение ResolutionDivisor
608   Записывает в TransientUserTexture.AllocationOrder значение TransientTextures->Num()
609   Записывает в TransientUserTexture.bUsed значение false
610   Записывает в TransientUserTexture.ViewMask значение 0
612   Объявляет — FIntPoint Extent = OutputRect.Size();
614   Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Extent, Config.ColorFormat, Config.ColorClearValue, Config.ColorCreateFlags, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
616   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
619     Объявляет — FString DebugName = TransientUserTexture.AllocationOrder == 0 ? FString::Printf(TEXT("UST.%s"), *Name.ToString()) : FString::Printf(TEXT("UST.%s[%d]"), *Name.ToString(), TransientUserTexture.AllocationOrder);
622     Объявляет — TCHAR* HeapDebugName = new TCHAR[DebugName.Len() + 1];
623     Вызывает FCString::Strncpy(HeapDebugName, *DebugName, DebugName.Len() + 1)
625     Записывает в TransientUserTexture.Texture значение GraphBuilder.CreateTexture(Desc, HeapDebugName)
626     Вызывает TransientUserTexture.Texture->SetDebugNameIsHeapAllocated()
627     Ветка препроцессора — #else
628       Записывает в TransientUserTexture.Texture значение GraphBuilder.CreateTexture(Desc, TEXT("TransientUserTexture"))
631   Вызывает TransientTextures->Add(TransientUserTexture)
634   Если (TransientTextures->Num() > 1)
636     Вызывает TransientTextures->Swap(0, TransientTextures->Num() - 1)
640 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
641   Вызывает UserSceneTextureEvents.Add({ EUserSceneTextureEvent::Output, Name, (*TransientTextures)[0].AllocationOrder, (uint16)ViewIndex, MaterialInterface, OutputRect.Size() })
647 Если (ViewIndex > 31)
649   Записывает в bOutFirstRender значение true
651 Иначе
653   Записывает в bOutFirstRender значение ((*TransientTextures)[0].ViewMask & (1u << ViewIndex)) == 0
654   Обновляет (*TransientTextures)[0].ViewMask операцией |= с (1u << ViewIndex)
657 Возвращает (*TransientTextures)[0].Texture
```

<a id="sym-1542701"></a>

## FMinimalSceneTextures::GetUserSceneTexture

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 660 · function

```
FScreenPassTextureSlice FMinimalSceneTextures::GetUserSceneTexture(FRDGBuilder & GraphBuilder,const FViewInfo & View,int32 ViewIndex,FName Name,const UMaterialInterface * MaterialInterface) const
```

AST · строки 660–699

```
662 Объявляет — TArray<FTransientUserSceneTexture>* TransientTextures = UserSceneTextures.Find(Name);
663 Если (TransientTextures)
665   Объявляет — const FIntRect TileRect = GetUserSceneTextureTileRect(View, (*TransientTextures)[0].ResolutionDivisor);
667   Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
668     Объявляет — static bool bPrintWarning = true;
669     Если (TileRect.Size() != (*TransientTextures)[0].Texture->Desc.Extent && bPrintWarning)
671       Вызывает UE_LOGF(LogRenderer, Warning, "UserSceneTexture is shared across views of differing resolution (view %dx%d vs texture %dx%d); rendering artifacts may result.", TileRect.Width(), TileRect.Height(), (*TransientTextures)[0].Texture->Desc.Extent.X, (*TransientTextures)[0].Texture->Desc.Extent.Y)
676       Записывает в bPrintWarning значение false
680   Объявляет — FScreenPassTextureSlice TransientTextureSlice( GraphBuilder.CreateSRV(FRDGTextureSRVDesc((*TransientTextures)[0].Texture)), TileRect);
684   Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
685     Записывает в (*TransientTextures)[0].bUsed значение true
686     Вызывает UserSceneTextureEvents.Add({ EUserSceneTextureEvent::FoundInput, Name, (*TransientTextures)[0].AllocationOrder, (uint16)ViewIndex, MaterialInterface })
689   Возвращает TransientTextureSlice
691 Иначе
693   Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
694     Вызывает UserSceneTextureEvents.Add({ EUserSceneTextureEvent::MissingInput, Name, 0, (uint16)ViewIndex, MaterialInterface })
697   Возвращает FScreenPassTextureSlice()
```

<a id="sym-1542702"></a>

## FMinimalSceneTextures::GetUserSceneTextureDivisor

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 701 · function

```
FIntPoint FMinimalSceneTextures::GetUserSceneTextureDivisor(FName Name) const
```

AST · строки 701–712

```
703 Объявляет — TArray<FTransientUserSceneTexture>* TransientTextures = UserSceneTextures.Find(Name);
704 Если (TransientTextures)
706   Возвращает (*TransientTextures)[0].ResolutionDivisor
708 Иначе
710   Возвращает FIntPoint(1, 1)
```

<a id="sym-1542703"></a>

## FMinimalSceneTextures::FindUserSceneTextureByEvent

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 715 · function

```
const FTransientUserSceneTexture * FMinimalSceneTextures::FindUserSceneTextureByEvent(const FUserSceneTextureEventData & Event) const
```

AST · строки 715–732

```
717 Объявляет — const TArray<FTransientUserSceneTexture>* TransientTextures = UserSceneTextures.Find(Event.Name);
718 Если (!TransientTextures)
720   Возвращает nullptr
723 Перебор — for (const FTransientUserSceneTexture& TransientTexture : *TransientTextures)
725   Если (TransientTexture.AllocationOrder == Event.AllocationOrder)
727     Возвращает &TransientTexture
731 Возвращает nullptr
```

<a id="sym-1542704"></a>

## FSceneTextures::InitializeViewFamily

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 735 · function

```
void FSceneTextures::InitializeViewFamily(FRDGBuilder & GraphBuilder,FViewFamilyInfo & ViewFamily,FIntPoint FamilySize)
```

AST · строки 735–902

```
737 Объявляет — const FSceneTexturesConfig& Config = ViewFamily.SceneTexturesConfig;
738 Объявляет — FSceneTextures& SceneTextures = *ViewFamily.SceneTextures;
740 Вызывает FMinimalSceneTextures::InitializeViewFamily(GraphBuilder, ViewFamily)
742 Если (Config.ShadingPath == EShadingPath::Deferred)
745   Записывает в SceneTextures.ScreenSpaceAO значение CreateScreenSpaceAOTexture(GraphBuilder, ViewFamily.GetFeatureLevel(), Config.Extent)
748   Объявляет — const FIntPoint SmallDepthExtent = GetDownscaledExtent(Config.Extent, Config.SmallDepthDownsampleFactor);
749   Объявляет — const FRDGTextureDesc SmallDepthDesc(FRDGTextureDesc::Create2D(SmallDepthExtent, PF_DepthStencil, FClearValueBinding::None, TexCreate_DepthStencilTargetable | TexCreate_ShaderResource));
750   Записывает в SceneTextures.SmallDepth значение GraphBuilder.CreateTexture(SmallDepthDesc, TEXT("SmallDepthZ"))
754 Записывает в SceneTextures.Velocity значение GraphBuilder.CreateTexture(FVelocityRendering::GetRenderTargetDesc(Config.ShaderPlatform, Config.Extent, Config.bRequireMultiView), TEXT("SceneVelocity"))
756 Если (Config.bIsUsingGBuffers)
758   Объявляет — ETextureCreateFlags FlagsToAdd = TexCreate_None;
759   Объявляет — const FGBufferBindings& Bindings = Config.GBufferBindings[GBL_Default];
761   Если (Bindings.GBufferA.Index >= 0)
763     Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Config.Extent, Bindings.GBufferA.Format, FClearValueBinding::Transparent, Bindings.GBufferA.Flags | FlagsToAdd | GFastVRamConfig.GBufferA, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
764     Записывает в SceneTextures.GBufferA значение GraphBuilder.CreateTexture(Desc, TEXT("GBufferA"))
767   Если (Bindings.GBufferB.Index >= 0)
769     Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Config.Extent, Bindings.GBufferB.Format, FClearValueBinding::Transparent, Bindings.GBufferB.Flags | FlagsToAdd | GFastVRamConfig.GBufferB, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
770     Записывает в SceneTextures.GBufferB значение GraphBuilder.CreateTexture(Desc, TEXT("GBufferB"))
773   Если (Bindings.GBufferC.Index >= 0)
775     Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Config.Extent, Bindings.GBufferC.Format, FClearValueBinding::Transparent, Bindings.GBufferC.Flags | FlagsToAdd | GFastVRamConfig.GBufferC, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
776     Записывает в SceneTextures.GBufferC значение GraphBuilder.CreateTexture(Desc, TEXT("GBufferC"))
779   Если (Bindings.GBufferD.Index >= 0)
781     Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Config.Extent, Bindings.GBufferD.Format, FClearValueBinding::Transparent, Bindings.GBufferD.Flags | FlagsToAdd | GFastVRamConfig.GBufferD, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
782     Записывает в SceneTextures.GBufferD значение GraphBuilder.CreateTexture(Desc, TEXT("GBufferD"))
785   Если (Bindings.GBufferE.Index >= 0)
787     Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Config.Extent, Bindings.GBufferE.Format, FClearValueBinding::Transparent, Bindings.GBufferE.Flags | FlagsToAdd | GFastVRamConfig.GBufferE, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
788     Записывает в SceneTextures.GBufferE значение GraphBuilder.CreateTexture(Desc, TEXT("GBufferE"))
792   Если (Config.ShadingPath == EShadingPath::Deferred)
794     Объявляет — ETextureCreateFlags GBufferFCreateFlags;
795     Объявляет — EPixelFormat GBufferFPixelFormat = GetGBufferFFormatAndCreateFlags(GBufferFCreateFlags);
796     Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Config.Extent, GBufferFPixelFormat, FClearValueBinding({ 0.5f, 0.5f, 0.5f, 0.5f }), GBufferFCreateFlags | FlagsToAdd, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
797     Записывает в SceneTextures.GBufferF значение GraphBuilder.CreateTexture(Desc, TEXT("GBufferF"))
801 Если (Config.bRequiresDepthAux)
803   Объявляет — const float FarDepth = 0.f;
804   Объявляет — const FLinearColor FarDepthColor(FarDepth, FarDepth, FarDepth, FarDepth);
805   Объявляет — ETextureCreateFlags MemorylessFlag = TexCreate_None;
806   Если (IsMobileDeferredShadingEnabled(Config.ShaderPlatform) || (Config.NumSamples > 1 && Config.bMemorylessMSAA))
809     Ветка препроцессора — #if !PLATFORM_MAC
810       Записывает в MemorylessFlag значение TexCreate_Memoryless
814   Объявляет — EPixelFormat DepthAuxFormat = Config.bPreciseDepthAux ? PF_R32_FLOAT : PF_R16F;
815   Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Config.Extent, DepthAuxFormat, FClearValueBinding(FarDepthColor), TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_InputAttachmentRead | MemorylessFlag, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
816   Записывает в Desc.NumSamples значение Config.NumSamples
817   Записывает в SceneTextures.DepthAux значение CreateTextureMSAA(GraphBuilder, Desc, TEXT("SceneDepthAuxMS"), TEXT("SceneDepthAux"))
820 Если (ViewFamily.EngineShowFlags.StereoMotionVectors && PlatformSupportsOpenXRMotionVectors(ViewFamily.GetShaderPlatform()))
822   Объявляет — FTextureRHIRef StereoMotionVectorRHI, StereoMotionVectorDepthRHI;
823   Объявляет — FIntPoint StereoMotionVectorSize;
824   Если (FindStereoMotionVectorTexture(StereoMotionVectorSize, StereoMotionVectorRHI, StereoMotionVectorDepthRHI))
826     Записывает в SceneTextures.StereoMotionVectors значение RegisterExternalTexture(GraphBuilder, StereoMotionVectorRHI, TEXT("ExternalStereoMotionVectors"))
827     Если (StereoMotionVectorDepthRHI)
829       Записывает в SceneTextures.StereoMotionVectorDepth значение RegisterExternalTexture(GraphBuilder, StereoMotionVectorDepthRHI, TEXT("ExternalStereoMotionVectorDepth"))
834 Если (Config.ShadingPath == EShadingPath::Deferred && UseSeparatedSubsurfaceDiffuse(Config.ShaderPlatform))
837   Объявляет — FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(Config.Extent, PF_R16F, FClearValueBinding::Black, TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_UAV);
838   Записывает в SceneTextures.SeparatedSubsurfaceDiffuse значение GraphBuilder.CreateTexture(Desc, TEXT("SeparatedSubsurfaceDiffuse"))
841 Ветка препроцессора — #if WITH_EDITOR
843   Объявляет — const FRDGTextureDesc ColorDesc(FRDGTextureDesc::Create2D(Config.Extent, PF_B8G8R8A8, FClearValueBinding::Transparent, TexCreate_ShaderResource | TexCreate_RenderTargetable, 1, Config.EditorPrimitiveNumSamples));
844   Записывает в SceneTextures.EditorPrimitiveColor значение GraphBuilder.CreateTexture(ColorDesc, TEXT("Editor.PrimitivesColor"))
846   Объявляет — FRDGTextureDesc DepthDesc(FRDGTextureDesc::Create2D(Config.Extent, PF_DepthStencil, FClearValueBinding::DepthFar, TexCreate_ShaderResource | TexCreate_DepthStencilTargetable | TexCreate_InputAttachmentRead, 1, Config.EditorPrimitiveNumSamples));
847   Вызывает DepthDesc.AliasableFormats.Add(PF_X24_G8)
848   Записывает в SceneTextures.EditorPrimitiveDepth значение GraphBuilder.CreateTexture(DepthDesc, TEXT("Editor.PrimitivesDepth"))
852 Записывает в SceneTextures.DBufferTextures значение MakePimpl<FDBufferTextures, EPimplPtrMode::DeepCopy>()
853 Записывает в SceneTextures.SubstrateSceneData значение MakePimpl<FSubstrateSceneData, EPimplPtrMode::DeepCopy>()
855 Ветка препроцессора — #if NANITE_USE_ANALYTIC_SGGX
856   Если (DoesPlatformSupportNanite(Config.ShaderPlatform))
858     Объявляет — ETextureCreateFlags FlagsToAdd = TexCreate_None;
859     Объявляет — const FGBufferBindings& Bindings = Config.GBufferBindings[GBL_Default];
861     Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::CreateRenderTargetTextureDesc(Config.Extent, PF_A2B10G10R10, FClearValueBinding::Black, Bindings.GBufferA.Flags | FlagsToAdd | GFastVRamConfig.GBufferA, Config.bRequireMultiView, Config.MobileMultiViewRenderTargetNumLayers);
862     Записывает в SceneTextures.GBufferSGGX значение GraphBuilder.CreateTexture(Desc, TEXT("GBufferSGGX"))
866 Ветка препроцессора — #if WITH_DEBUG_VIEW_MODES
868   Объявляет — FIntPoint DebugAuxTextureExtent { 1, 1 };
869   Объявляет — EPixelFormat DebugAuxTextureFormat = PF_R32_UINT;
871   Объявляет — EDebugViewShaderMode DebugViewMode = ViewFamily.GetDebugViewShaderMode();
872   Если (DebugViewMode == DVSM_QuadComplexity || DebugViewMode == DVSM_ShaderComplexityContainedQuadOverhead)
874     Записывает в DebugAuxTextureExtent.X значение 2 * FMath::Max<uint32>((Config.Extent.X + 1) / 2, 1)
875     Записывает в DebugAuxTextureExtent.Y значение FMath::Max<uint32>((Config.Extent.Y + 1) / 2, 1)
877   Иначе
877     Если (DebugViewMode == DVSM_ShadowCasters)
879       Записывает в DebugAuxTextureExtent значение Config.Extent
882   Объявляет — const FRDGTextureDesc DebugAuxTextureDesc(FRDGTextureDesc::Create2D(DebugAuxTextureExtent, DebugAuxTextureFormat, FClearValueBinding::None, TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_UAV));
883   Записывает в SceneTextures.DebugAux значение GraphBuilder.CreateTexture(DebugAuxTextureDesc, TEXT("DebugAuxTexture"))
887 Ветка препроцессора — #if SUPPORTS_VISUALIZE_TEXTURE
890   Если (GVisualizeTexture.IsRequestedView() && ViewFamily.Views[0] == ViewFamily.AllViews[0])
892     Объявляет — TArray<FIntRect> FamilyViewRects;
893     Вызывает FamilyViewRects.SetNumUninitialized(ViewFamily.Views.Num())
894     Цикл — for (int32 ViewIndex = 0; ViewIndex < ViewFamily.Views.Num(); ViewIndex++)
896       Записывает в FamilyViewRects[ViewIndex] значение ViewFamily.Views[ViewIndex]->UnconstrainedViewRect
899     Вызывает GVisualizeTexture.SetSceneTextures(SceneTextures.EnumerateSceneTextures(), FamilySize, FamilyViewRects)
```

<a id="sym-1542705"></a>

## FSceneTextures::GetGBufferRenderTargets

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 904 · function

```
uint32 FSceneTextures::GetGBufferRenderTargets(TArrayView<FTextureRenderTargetBinding> RenderTargets,EGBufferLayout Layout) const
```

AST · строки 904–956

```
908 Объявляет — uint32 RenderTargetCount = 0;
911 Записывает в RenderTargets[RenderTargetCount++] значение FTextureRenderTargetBinding(Color.Target)
913 Если (Config.bIsUsingGBuffers)
915   Операция — struct FGBufferEntry { FGBufferEntry(const TCHAR* InName, FRDGTextureRef InTexture, int32 InIndex) : Name(InName) , Texture(InTexture) , Index(InIndex) {} const TCHAR* Name; FRDGTextureRef Texture; int32 Index; }
928   Объявляет — const FGBufferBindings& Bindings = Config.GBufferBindings[Layout];
929   Объявляет — const FGBufferEntry GBufferEntries[] = { { TEXT("GBufferA"), GBufferA, Bindings.GBufferA.Index }, { TEXT("GBufferB"), GBufferB, Bindings.GBufferB.Index }, { TEXT("GBufferC"), GBufferC, Bindings.GBufferC.Index }, { TEXT("GBufferD"), GBufferD, Bindings.GBufferD.Index }, { TEXT("GBufferE"), GBufferE, Bindings.GBufferE.Index }, { TEXT("Velocity"), Velocity, Bindings.GBufferVelocity.Index } };
939   Перебор — for (const FGBufferEntry& Entry : GBufferEntries)
941     Вызывает checkf(Entry.Index <= 0 || Entry.Texture != nullptr, TEXT("Texture '%s' was requested by FGBufferInfo, but it is null."), Entry.Name)
942     Если (Entry.Index > 0)
944       Записывает в RenderTargets[Entry.Index] значение FTextureRenderTargetBinding(Entry.Texture)
945       Записывает в RenderTargetCount значение FMath::Max(RenderTargetCount, uint32(Entry.Index + 1))
950 Иначе
950   Если (IsUsingBasePassVelocity(Config.ShaderPlatform))
952     Записывает в RenderTargets[RenderTargetCount++] значение FTextureRenderTargetBinding(Velocity)
955 Возвращает RenderTargetCount
```

<a id="sym-1542706"></a>

## FSceneTextures::GetGBufferRenderTargets::FGBufferEntry::FGBufferEntry

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 917 · function

```
FSceneTextures::GetGBufferRenderTargets::FGBufferEntry::FGBufferEntry(const TCHAR * InName,FRDGTextureRef InTexture,int32 InIndex)
```

AST · строки 917–921

```
918 Инициализирует — : Name(InName) , Texture(InTexture) , Index(InIndex)
921 Пустое тело функции.
```

<a id="sym-1542707"></a>

## FSceneTextures::GetGBufferRenderTargets

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 958 · function

```
uint32 FSceneTextures::GetGBufferRenderTargets(ERenderTargetLoadAction LoadAction,FRenderTargetBindingSlots & RenderTargetBindingSlots,EGBufferLayout Layout) const
```

AST · строки 958–970

```
963 Объявляет — TStaticArray<FTextureRenderTargetBinding, MaxSimultaneousRenderTargets> RenderTargets;
964 Объявляет — const uint32 RenderTargetCount = GetGBufferRenderTargets(RenderTargets, Layout);
965 Цикл — for (uint32 Index = 0; Index < RenderTargetCount; ++Index)
967   Записывает в RenderTargetBindingSlots[Index] значение FRenderTargetBinding(RenderTargets[Index].Texture, LoadAction)
969 Возвращает RenderTargetCount
```

<a id="sym-1542708"></a>

## AddTextureIfNonNull

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 972 · function

```
void AddTextureIfNonNull(FRDGTextureRef Texture,TArray<FRDGTextureRef> & OutTextures)
```

AST · строки 972–978

```
974 Если (Texture)
976   Вызывает OutTextures.Add(Texture)
```

<a id="sym-1542709"></a>

## AddTextureIfNonNull

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 980 · function

```
void AddTextureIfNonNull(const FRDGTextureMSAA & Texture,TArray<FRDGTextureRef> & OutTextures)
```

AST · строки 980–986

```
982 Если (Texture.Target)
984   Вызывает OutTextures.Add(Texture.Target)
```

<a id="sym-1542710"></a>

## FSceneTextures::EnumerateSceneTextures

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 988 · function

```
TArray<FRDGTextureRef> FSceneTextures::EnumerateSceneTextures() const
```

AST · строки 988–1016

```
990 Объявляет — TArray<FRDGTextureRef> Results;
991 Вызывает Results.Reserve(21)
993 Вызывает AddTextureIfNonNull(Color, Results)
994 Вызывает AddTextureIfNonNull(Depth, Results)
995 Вызывает AddTextureIfNonNull(PartialDepth, Results)
996 Вызывает AddTextureIfNonNull(CustomDepth.Depth, Results)
997 Вызывает AddTextureIfNonNull(SmallDepth, Results)
998 Вызывает AddTextureIfNonNull(GBufferA, Results)
999 Вызывает AddTextureIfNonNull(GBufferB, Results)
1000 Вызывает AddTextureIfNonNull(GBufferC, Results)
1001 Вызывает AddTextureIfNonNull(GBufferD, Results)
1002 Вызывает AddTextureIfNonNull(GBufferE, Results)
1003 Вызывает AddTextureIfNonNull(GBufferF, Results)
1004 Вызывает AddTextureIfNonNull(DitheredHalfResDepth, Results)
1005 Вызывает AddTextureIfNonNull(GBufferSGGX, Results)
1006 Вызывает AddTextureIfNonNull(DepthAux, Results)
1007 Вызывает AddTextureIfNonNull(Velocity, Results)
1008 Вызывает AddTextureIfNonNull(ScreenSpaceAO, Results)
1009 Вызывает AddTextureIfNonNull(DebugAux, Results)
1010 Ветка препроцессора — #if WITH_EDITOR
1011   Вызывает AddTextureIfNonNull(EditorPrimitiveColor, Results)
1012   Вызывает AddTextureIfNonNull(EditorPrimitiveDepth, Results)
1015 Возвращает Results
```

<a id="sym-1542711"></a>

## FSceneTextureExtracts::GetDepthTexture

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1018 · function

```
FRHITexture * FSceneTextureExtracts::GetDepthTexture() const
```

AST · строки 1018–1021

```
1020 Возвращает Depth ? Depth->GetRHI() : nullptr
```

<a id="sym-1542712"></a>

## FSceneTextureExtracts::QueueExtractions

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1023 · function

```
void FSceneTextureExtracts::QueueExtractions(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

AST · строки 1023–1072

```
1026 Вызывает Release()
1028 Объявляет — ESceneTextureSetupMode SetupMode = ESceneTextureSetupMode::None;
1030 Объявляет — const auto ExtractIfProduced = [&](FRDGTextureRef Texture, TRefCountPtr<IPooledRenderTarget>& OutTarget) { if (HasBeenProduced(Texture) && !EnumHasAnyFlags(Texture->Desc.Flags, TexCreate_Memoryless)) { GraphBuilder.QueueTextureExtraction(Texture, &OutTarget, ERDGResourceExtractionFlags::AllowTransient); } };
1038 Если (EnumHasAnyFlags(SceneTextures.Config.Extracts, ESceneTextureExtracts::Depth))
1040   Обновляет SetupMode операцией |= с ESceneTextureSetupMode::SceneDepth
1041   Вызывает ExtractIfProduced(SceneTextures.Depth.Resolve, Depth)
1042   Вызывает ExtractIfProduced(SceneTextures.PartialDepth.Resolve, PartialDepth)
1045 Если (EnumHasAnyFlags(SceneTextures.Config.Extracts, ESceneTextureExtracts::CustomDepth))
1047   Обновляет SetupMode операцией |= с ESceneTextureSetupMode::CustomDepth
1048   Вызывает ExtractIfProduced(SceneTextures.CustomDepth.Depth, CustomDepth)
1054 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FSceneTextureShaderParameters>();
1055 Записывает в *PassParameters значение CreateSceneTextureShaderParameters(GraphBuilder, &SceneTextures, SceneTextures.Config.FeatureLevel, SetupMode)
1058 Объявляет — const ERDGPassFlags PassFlags = ERDGPassFlags::Raster | ERDGPassFlags::SkipRenderPass | ERDGPassFlags::Compute | ERDGPassFlags::NeverCull;
1060 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("ExtractUniformBuffer"), PassParameters, PassFlags, [this, PassParameters, ShadingPath = SceneTextures.Config.ShadingPath](FRHICommandList&) { if (ShadingPath == EShadingPath::Deferred) { UniformBuffer = PassParameters->SceneTextures->GetRHIRef(); } else { MobileUniformBuffer = PassParameters->MobileSceneTextures->GetRHIRef(); } })
```

<a id="sym-1542713"></a>

## FSceneTextureExtracts::QueueExtractions::__anon6a2e092b0202

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1031 · function

```
FSceneTextureExtracts::QueueExtractions::__anon6a2e092b0202(FRDGTextureRef Texture, TRefCountPtr<IPooledRenderTarget>& OutTarget)
```

Лямбда AST · строки 1031–1036

```
1030 Захват лямбды — [&]
1032 Если (HasBeenProduced(Texture) && !EnumHasAnyFlags(Texture->Desc.Flags, TexCreate_Memoryless))
1034   Вызывает GraphBuilder.QueueTextureExtraction(Texture, &OutTarget, ERDGResourceExtractionFlags::AllowTransient)
```

<a id="sym-1542714"></a>

## FSceneTextureExtracts::QueueExtractions::__anon6a2e092b0302

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1062 · function

```
FSceneTextureExtracts::QueueExtractions::__anon6a2e092b0302(FRHICommandList&)
```

Лямбда AST · строки 1062–1071

```
1061 Захват лямбды — [this, PassParameters, ShadingPath = SceneTextures.Config.ShadingPath]
1063 Если (ShadingPath == EShadingPath::Deferred)
1065   Записывает в UniformBuffer значение PassParameters->SceneTextures->GetRHIRef()
1067 Иначе
1069   Записывает в MobileUniformBuffer значение PassParameters->MobileSceneTextures->GetRHIRef()
```

<a id="sym-1542715"></a>

## FSceneTextureExtracts::Release

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1074 · function

```
void FSceneTextureExtracts::Release()
```

AST · строки 1074–1080

```
1076 Записывает в Depth значение {}
1077 Записывает в CustomDepth значение {}
1078 Записывает в UniformBuffer значение {}
1079 Записывает в MobileUniformBuffer значение {}
```

<a id="sym-1542716"></a>

## GetSceneTextureExtracts

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1084 · function

```
const FSceneTextureExtracts & GetSceneTextureExtracts()
```

Границы Ctags · строки 1084–1087

```
1086 Возвращает GSceneTextureExtracts
```

<a id="sym-1542717"></a>

## QueueSceneTextureExtractions

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1089 · function

```
void QueueSceneTextureExtractions(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

Возвращает результат GSceneTextureExtracts.QueueExtractions с аргументами GraphBuilder, SceneTextures. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1092

```
1091 Возвращает GSceneTextureExtracts.QueueExtractions(GraphBuilder, SceneTextures)
```

<a id="sym-1542718"></a>

## GetSceneTexture

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1094 · function

```
FRDGTextureRef GetSceneTexture(const FSceneTextures & SceneTextures,ESceneTexture InSceneTexture)
```

AST · строки 1094–1115

```
1096 Выбор ветви — switch (InSceneTexture)
1098   Ветка ESceneTexture::Color
1098     Возвращает SceneTextures.Color.Resolve
1099   Ветка ESceneTexture::Depth
1099     Возвращает SceneTextures.Depth.Resolve
1100   Ветка ESceneTexture::SmallDepth
1100     Возвращает SceneTextures.SmallDepth
1101   Ветка ESceneTexture::Velocity
1101     Возвращает SceneTextures.Velocity
1102   Ветка ESceneTexture::GBufferA
1102     Возвращает SceneTextures.GBufferA
1103   Ветка ESceneTexture::GBufferB
1103     Возвращает SceneTextures.GBufferB
1104   Ветка ESceneTexture::GBufferC
1104     Возвращает SceneTextures.GBufferC
1105   Ветка ESceneTexture::GBufferD
1105     Возвращает SceneTextures.GBufferD
1106   Ветка ESceneTexture::GBufferE
1106     Возвращает SceneTextures.GBufferE
1107   Ветка ESceneTexture::GBufferF
1107     Возвращает SceneTextures.GBufferF
1108   Ветка ESceneTexture::GBufferSGGX
1108     Возвращает SceneTextures.GBufferSGGX
1109   Ветка ESceneTexture::SSAO
1109     Возвращает SceneTextures.ScreenSpaceAO
1110   Ветка ESceneTexture::CustomDepth
1110     Возвращает SceneTextures.CustomDepth.Depth
1111   Ветка default
1112     Вызывает checkNoEntry()
1113     Возвращает nullptr
```

<a id="sym-1542719"></a>

## SetupSceneTextureUniformParameters

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1117 · function

```
void SetupSceneTextureUniformParameters(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,ERHIFeatureLevel::Type FeatureLevel,ESceneTextureSetupMode SetupMode,FSceneTextureUniformParameters & SceneTextureParameters)
```

AST · строки 1117–1216

```
1124 Объявляет — const FRDGSystemTextures& SystemTextures = FRDGSystemTextures::Get(GraphBuilder);
1126 Записывает в SceneTextureParameters.PointClampSampler значение TStaticSamplerState<SF_Point>::GetRHI()
1127 Записывает в SceneTextureParameters.SceneColorTexture значение SystemTextures.Black
1128 Записывает в SceneTextureParameters.SceneDepthTexture значение SystemTextures.DepthDummy
1129 Записывает в SceneTextureParameters.ScenePartialDepthTexture значение SystemTextures.DepthDummy
1130 Записывает в SceneTextureParameters.GBufferATexture значение SystemTextures.Black
1131 Записывает в SceneTextureParameters.GBufferBTexture значение SystemTextures.Black
1132 Записывает в SceneTextureParameters.GBufferCTexture значение SystemTextures.Black
1133 Записывает в SceneTextureParameters.GBufferDTexture значение SystemTextures.Black
1134 Записывает в SceneTextureParameters.GBufferETexture значение SystemTextures.Black
1135 Записывает в SceneTextureParameters.GBufferFTexture значение SystemTextures.MidGrey
1136 Записывает в SceneTextureParameters.GBufferVelocityTexture значение SystemTextures.Black
1137 Записывает в SceneTextureParameters.GBufferSGGXTexture значение SystemTextures.Black
1138 Записывает в SceneTextureParameters.ScreenSpaceAOTexture значение GetScreenSpaceAOFallback(SystemTextures)
1139 Записывает в SceneTextureParameters.CustomDepthTexture значение SystemTextures.DepthDummy
1140 Записывает в SceneTextureParameters.CustomStencilTexture значение SystemTextures.StencilDummySRV
1142 Если (SceneTextures)
1144   Объявляет — const EShaderPlatform ShaderPlatform = SceneTextures->Config.ShaderPlatform;
1146   Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::SceneColor))
1148     Записывает в SceneTextureParameters.SceneColorTexture значение SceneTextures->Color.Resolve
1151   Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::SceneDepth))
1153     Записывает в SceneTextureParameters.SceneDepthTexture значение SceneTextures->Depth.Resolve
1154     Записывает в SceneTextureParameters.ScenePartialDepthTexture значение SceneTextures->PartialDepth.Resolve
1157   Если (IsUsingGBuffers(ShaderPlatform))
1159     Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::GBufferA) && HasBeenProduced(SceneTextures->GBufferA))
1161       Записывает в SceneTextureParameters.GBufferATexture значение SceneTextures->GBufferA
1164     Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::GBufferB) && HasBeenProduced(SceneTextures->GBufferB))
1166       Записывает в SceneTextureParameters.GBufferBTexture значение SceneTextures->GBufferB
1169     Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::GBufferC) && HasBeenProduced(SceneTextures->GBufferC))
1171       Записывает в SceneTextureParameters.GBufferCTexture значение SceneTextures->GBufferC
1174     Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::GBufferD) && HasBeenProduced(SceneTextures->GBufferD))
1176       Записывает в SceneTextureParameters.GBufferDTexture значение SceneTextures->GBufferD
1179     Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::GBufferE) && HasBeenProduced(SceneTextures->GBufferE))
1181       Записывает в SceneTextureParameters.GBufferETexture значение SceneTextures->GBufferE
1184     Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::GBufferF) && HasBeenProduced(SceneTextures->GBufferF))
1186       Записывает в SceneTextureParameters.GBufferFTexture значение SceneTextures->GBufferF
1190   Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::SceneVelocity) && HasBeenProduced(SceneTextures->Velocity))
1192     Записывает в SceneTextureParameters.GBufferVelocityTexture значение SceneTextures->Velocity
1195   Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::SSAO) && HasBeenProduced(SceneTextures->ScreenSpaceAO))
1197     Записывает в SceneTextureParameters.ScreenSpaceAOTexture значение SceneTextures->ScreenSpaceAO
1200   Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::SGGX) && HasBeenProduced(SceneTextures->GBufferSGGX))
1202     Записывает в SceneTextureParameters.GBufferSGGXTexture значение SceneTextures->GBufferSGGX
1205   Если (EnumHasAnyFlags(SetupMode, ESceneTextureSetupMode::CustomDepth))
1207     Объявляет — const FCustomDepthTextures& CustomDepthTextures = SceneTextures->CustomDepth;
1209     Если (HasBeenProduced(CustomDepthTextures.Depth))
1211       Записывает в SceneTextureParameters.CustomDepthTexture значение CustomDepthTextures.Depth
1212       Записывает в SceneTextureParameters.CustomStencilTexture значение CustomDepthTextures.Stencil
```

<a id="sym-1542720"></a>

## CreateSceneTextureUniformBuffer

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1218 · function

```
TRDGUniformBufferRef<FSceneTextureUniformParameters> CreateSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,ERHIFeatureLevel::Type FeatureLevel,ESceneTextureSetupMode SetupMode)
```

AST · строки 1218–1227

```
1224 Объявляет — FSceneTextureUniformParameters* SceneTexturesParameters = GraphBuilder.AllocParameters<FSceneTextureUniformParameters>();
1225 Вызывает SetupSceneTextureUniformParameters(GraphBuilder, SceneTextures, FeatureLevel, SetupMode, *SceneTexturesParameters)
1226 Возвращает GraphBuilder.CreateUniformBuffer(SceneTexturesParameters)
```

<a id="sym-1542721"></a>

## CreateSceneTextureUniformBuffer

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1229 · function

```
TRDGUniformBufferRef<FSceneTextureUniformParameters> CreateSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneView & View,ESceneTextureSetupMode SetupMode)
```

AST · строки 1229–1240

```
1234 Если (View.bIsViewInfo)
1236   Возвращает CreateSceneTextureUniformBuffer(GraphBuilder, ((const FViewInfo&)View).GetSceneTexturesChecked(), View.GetFeatureLevel(), SetupMode)
1239 Возвращает nullptr
```

<a id="sym-1542722"></a>

## Translate

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1242 · function

```
EMobileSceneTextureSetupMode Translate(ESceneTextureSetupMode InSetupMode)
```

AST · строки 1242–1254

```
1244 Объявляет — EMobileSceneTextureSetupMode OutSetupMode = EMobileSceneTextureSetupMode::None;
1245 Если (EnumHasAnyFlags(InSetupMode, ESceneTextureSetupMode::GBuffers))
1247   Обновляет OutSetupMode операцией |= с EMobileSceneTextureSetupMode::SceneColor
1249 Если (EnumHasAnyFlags(InSetupMode, ESceneTextureSetupMode::CustomDepth))
1251   Обновляет OutSetupMode операцией |= с EMobileSceneTextureSetupMode::CustomDepth
1253 Возвращает OutSetupMode
```

<a id="sym-1542723"></a>

## SetupMobileSceneTextureUniformParameters

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1256 · function

```
void SetupMobileSceneTextureUniformParameters(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,EMobileSceneTextureSetupMode SetupMode,FMobileSceneTextureUniformParameters & SceneTextureParameters)
```

AST · строки 1256–1372

```
1262 Объявляет — const FRDGSystemTextures& SystemTextures = FRDGSystemTextures::Get(GraphBuilder);
1264 Записывает в SceneTextureParameters.SceneColorTexture значение SystemTextures.Black
1265 Записывает в SceneTextureParameters.SceneColorTextureSampler значение TStaticSamplerState<>::GetRHI()
1266 Записывает в SceneTextureParameters.SceneDepthTexture значение SystemTextures.DepthDummy
1267 Записывает в SceneTextureParameters.SceneDepthTextureArray значение GSystemTextures.GetDefaultTexture(GraphBuilder, ETextureDimension::Texture2DArray, EPixelFormat::PF_B8G8R8A8, FClearValueBinding::Black)
1268 Записывает в SceneTextureParameters.SceneDepthTextureSampler значение TStaticSamplerState<>::GetRHI()
1269 Записывает в SceneTextureParameters.ScenePartialDepthTexture значение SystemTextures.DepthDummy
1270 Записывает в SceneTextureParameters.ScenePartialDepthTextureSampler значение TStaticSamplerState<>::GetRHI()
1272 Записывает в SceneTextureParameters.CustomDepthTexture значение SystemTextures.Black
1273 Записывает в SceneTextureParameters.CustomDepthTextureArray значение GSystemTextures.GetDefaultTexture(GraphBuilder, ETextureDimension::Texture2DArray, PF_DepthStencil, FClearValueBinding::Black)
1274 Записывает в SceneTextureParameters.CustomDepthTextureSampler значение TStaticSamplerState<>::GetRHI()
1275 Записывает в SceneTextureParameters.CustomStencilTexture значение SystemTextures.StencilDummySRV
1276 Записывает в SceneTextureParameters.CustomStencilTextureArray значение SystemTextures.StencilDummySRV
1277 Записывает в SceneTextureParameters.SceneVelocityTexture значение SystemTextures.Black
1278 Записывает в SceneTextureParameters.SceneVelocityTextureSampler значение TStaticSamplerState<>::GetRHI()
1279 Записывает в SceneTextureParameters.GBufferATexture значение SystemTextures.Black
1280 Записывает в SceneTextureParameters.GBufferBTexture значение SystemTextures.Black
1281 Записывает в SceneTextureParameters.GBufferCTexture значение SystemTextures.Black
1282 Записывает в SceneTextureParameters.GBufferDTexture значение SystemTextures.Black
1284 Записывает в SceneTextureParameters.SceneDepthAuxTexture значение SystemTextures.Black
1285 Записывает в SceneTextureParameters.SceneDepthAuxTextureArray значение GSystemTextures.GetDefaultTexture(GraphBuilder, ETextureDimension::Texture2DArray, EPixelFormat::PF_B8G8R8A8, FClearValueBinding::Black)
1286 Записывает в SceneTextureParameters.LocalLightTextureA значение SystemTextures.Black
1287 Записывает в SceneTextureParameters.LocalLightTextureB значение SystemTextures.Black
1288 Записывает в SceneTextureParameters.GBufferATextureSampler значение TStaticSamplerState<>::GetRHI()
1289 Записывает в SceneTextureParameters.GBufferBTextureSampler значение TStaticSamplerState<>::GetRHI()
1290 Записывает в SceneTextureParameters.GBufferCTextureSampler значение TStaticSamplerState<>::GetRHI()
1291 Записывает в SceneTextureParameters.GBufferDTextureSampler значение TStaticSamplerState<>::GetRHI()
1292 Записывает в SceneTextureParameters.SceneDepthAuxTextureSampler значение TStaticSamplerState<>::GetRHI()
1294 Если (SceneTextures)
1296   Если (EnumHasAnyFlags(SetupMode, EMobileSceneTextureSetupMode::SceneColor) && HasBeenProduced(SceneTextures->Color.Resolve))
1298     Записывает в SceneTextureParameters.SceneColorTexture значение SceneTextures->Color.Resolve
1301   Если (EnumHasAnyFlags(SetupMode, EMobileSceneTextureSetupMode::SceneDepth) && HasBeenProduced(SceneTextures->Depth.Resolve) && !EnumHasAnyFlags(SceneTextures->Depth.Resolve->Desc.Flags, TexCreate_Memoryless))
1305     Записывает в SceneTextureParameters.SceneDepthTexture значение SceneTextures->Depth.Resolve
1306     Записывает в SceneTextureParameters.SceneDepthTextureArray значение SceneTextures->Depth.Resolve
1309   Если (EnumHasAnyFlags(SetupMode, EMobileSceneTextureSetupMode::SceneDepth) && HasBeenProduced(SceneTextures->PartialDepth.Resolve) && !EnumHasAnyFlags(SceneTextures->PartialDepth.Resolve->Desc.Flags, TexCreate_Memoryless))
1313     Записывает в SceneTextureParameters.ScenePartialDepthTexture значение SceneTextures->PartialDepth.Resolve
1316   Если (SceneTextures->Config.bIsUsingGBuffers)
1318     Если (HasBeenProduced(SceneTextures->GBufferA) && !EnumHasAnyFlags(SceneTextures->GBufferA->Desc.Flags, TexCreate_Memoryless))
1321       Записывает в SceneTextureParameters.GBufferATexture значение SceneTextures->GBufferA
1324     Если (HasBeenProduced(SceneTextures->GBufferB) && !EnumHasAnyFlags(SceneTextures->GBufferB->Desc.Flags, TexCreate_Memoryless))
1327       Записывает в SceneTextureParameters.GBufferBTexture значение SceneTextures->GBufferB
1330     Если (HasBeenProduced(SceneTextures->GBufferC) && !EnumHasAnyFlags(SceneTextures->GBufferC->Desc.Flags, TexCreate_Memoryless))
1333       Записывает в SceneTextureParameters.GBufferCTexture значение SceneTextures->GBufferC
1336     Если (HasBeenProduced(SceneTextures->GBufferD) && !EnumHasAnyFlags(SceneTextures->GBufferD->Desc.Flags, TexCreate_Memoryless))
1339       Записывает в SceneTextureParameters.GBufferDTexture значение SceneTextures->GBufferD
1343   Если (EnumHasAnyFlags(SetupMode, EMobileSceneTextureSetupMode::SceneDepthAux))
1345     Если (HasBeenProduced(SceneTextures->DepthAux.Resolve) && !EnumHasAnyFlags(SceneTextures->DepthAux.Resolve->Desc.Flags, TexCreate_Memoryless))
1348       Записывает в SceneTextureParameters.SceneDepthAuxTexture значение SceneTextures->DepthAux.Resolve
1349       Записывает в SceneTextureParameters.SceneDepthAuxTextureArray значение SceneTextures->DepthAux.Resolve
1353   Если (EnumHasAnyFlags(SetupMode, EMobileSceneTextureSetupMode::CustomDepth))
1355     Объявляет — const FCustomDepthTextures& CustomDepthTextures = SceneTextures->CustomDepth;
1357     Объявляет — bool bCustomDepthProduced = HasBeenProduced(CustomDepthTextures.Depth);
1358     Записывает в SceneTextureParameters.CustomDepthTexture значение bCustomDepthProduced ? CustomDepthTextures.Depth : SystemTextures.DepthDummy
1359     Записывает в SceneTextureParameters.CustomDepthTextureArray значение bCustomDepthProduced ? CustomDepthTextures.Depth : SystemTextures.DepthDummy
1360     Записывает в SceneTextureParameters.CustomStencilTexture значение bCustomDepthProduced ? CustomDepthTextures.Stencil : SystemTextures.StencilDummySRV
1361     Записывает в SceneTextureParameters.CustomStencilTextureArray значение bCustomDepthProduced ? CustomDepthTextures.Stencil : SystemTextures.StencilDummySRV
1364   Если (EnumHasAnyFlags(SetupMode, EMobileSceneTextureSetupMode::SceneVelocity))
1366     Если (HasBeenProduced(SceneTextures->Velocity))
1368       Записывает в SceneTextureParameters.SceneVelocityTexture значение SceneTextures->Velocity
```

<a id="sym-1542724"></a>

## CreateMobileSceneTextureUniformBuffer

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1374 · function

```
TRDGUniformBufferRef<FMobileSceneTextureUniformParameters> CreateMobileSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,EMobileSceneTextureSetupMode SetupMode)
```

AST · строки 1374–1382

```
1379 Объявляет — FMobileSceneTextureUniformParameters* SceneTexturesParameters = GraphBuilder.AllocParameters<FMobileSceneTextureUniformParameters>();
1380 Вызывает SetupMobileSceneTextureUniformParameters(GraphBuilder, SceneTextures, SetupMode, *SceneTexturesParameters)
1381 Возвращает GraphBuilder.CreateUniformBuffer(SceneTexturesParameters)
```

<a id="sym-1542725"></a>

## CreateMobileSceneTextureUniformBuffer

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1384 · function

```
TRDGUniformBufferRef<FMobileSceneTextureUniformParameters> CreateMobileSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneView & View,EMobileSceneTextureSetupMode SetupMode)
```

AST · строки 1384–1392

```
1386 Если (View.bIsViewInfo)
1388   Возвращает CreateMobileSceneTextureUniformBuffer(GraphBuilder, ((const FViewInfo&)View).GetSceneTexturesChecked(), SetupMode)
1391 Возвращает nullptr
```

<a id="sym-1542726"></a>

## CreateSceneTextureShaderParameters

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1394 · function

```
FSceneTextureShaderParameters CreateSceneTextureShaderParameters(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,ERHIFeatureLevel::Type FeatureLevel,ESceneTextureSetupMode SetupMode)
```

AST · строки 1394–1410

```
1400 Объявляет — FSceneTextureShaderParameters Parameters;
1401 Если (GetFeatureLevelShadingPath(FeatureLevel) == EShadingPath::Deferred)
1403   Записывает в Parameters.SceneTextures значение CreateSceneTextureUniformBuffer(GraphBuilder, SceneTextures, FeatureLevel, SetupMode)
1405 Иначе
1405   Если (GetFeatureLevelShadingPath(FeatureLevel) == EShadingPath::Mobile)
1407     Записывает в Parameters.MobileSceneTextures значение CreateMobileSceneTextureUniformBuffer(GraphBuilder, SceneTextures, Translate(SetupMode))
1409 Возвращает Parameters
```

<a id="sym-1542727"></a>

## CreateSceneTextureShaderParameters

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1412 · function

```
FSceneTextureShaderParameters CreateSceneTextureShaderParameters(FRDGBuilder & GraphBuilder,const FSceneView & View,ESceneTextureSetupMode SetupMode)
```

AST · строки 1412–1424

```
1414 Объявляет — FSceneTextureShaderParameters Parameters;
1415 Если (GetFeatureLevelShadingPath(View.FeatureLevel) == EShadingPath::Deferred)
1417   Записывает в Parameters.SceneTextures значение CreateSceneTextureUniformBuffer(GraphBuilder, View, SetupMode)
1419 Иначе
1419   Если (GetFeatureLevelShadingPath(View.FeatureLevel) == EShadingPath::Mobile)
1421     Записывает в Parameters.MobileSceneTextures значение CreateMobileSceneTextureUniformBuffer(GraphBuilder, View, Translate(SetupMode))
1423 Возвращает Parameters
```

<a id="sym-1542728"></a>

## GetSceneTextureShaderParameters

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1426 · function

```
FSceneTextureShaderParameters GetSceneTextureShaderParameters(const FSceneView & View)
```

AST · строки 1426–1431

```
1428 Вызывает check(View.bIsViewInfo)
1429 Объявляет — const FMinimalSceneTextures& SceneTextures = static_cast<const FViewInfo&>(View).GetSceneTextures();
1430 Возвращает SceneTextures.GetSceneTextureShaderParameters(View.GetFeatureLevel())
```

<a id="sym-1542729"></a>

## GetSceneTextureUnformBuffer

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1433 · function

```
TRDGUniformBufferRef<FSceneTextureUniformParameters> GetSceneTextureUnformBuffer(const FSceneView & View)
```

AST · строки 1433–1441

```
1435 Если (const FSceneTextures* SceneTextures = static_cast<const FViewFamilyInfo*>(View.Family)->GetSceneTexturesChecked())
1437   Возвращает SceneTextures->UniformBuffer
1440 Возвращает TRDGUniformBufferRef<FSceneTextureUniformParameters>{}
```

<a id="sym-1542730"></a>

## IsSceneTexturesValid

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1443 · function

```
bool IsSceneTexturesValid()
```

AST · строки 1443–1446

```
1445 Возвращает FSceneTexturesConfig::Get().IsValid()
```

<a id="sym-1542731"></a>

## GetSceneTextureExtent

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1448 · function

```
FIntPoint GetSceneTextureExtent()
```

AST · строки 1448–1451

```
1450 Возвращает FSceneTexturesConfig::Get().Extent
```

<a id="sym-1542732"></a>

## GetSceneTextureExtentFromView

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1453 · function

```
FIntPoint GetSceneTextureExtentFromView(const FViewInfo & View)
```

AST · строки 1453–1456

```
1455 Возвращает View.GetSceneTexturesConfig().Extent
```

<a id="sym-1542733"></a>

## GetSceneTextureFeatureLevel

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1458 · function

```
ERHIFeatureLevel::Type GetSceneTextureFeatureLevel()
```

AST · строки 1458–1461

```
1460 Возвращает FSceneTexturesConfig::Get().FeatureLevel
```

<a id="sym-1542734"></a>

## CreateSystemTextures

Source/Runtime/Renderer/Private/SceneTextures.cpp, строка 1463 · function

```
void CreateSystemTextures(FRDGBuilder & GraphBuilder)
```

Передаёт управление FRDGSystemTextures::Create с аргументами GraphBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 1463–1466

```
1465 Вызывает FRDGSystemTextures::Create(GraphBuilder)
```

<a id="sym-1542735"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 16 · prototype

```
ENUM_CLASS_FLAGS(ESceneUpdateCommandFilter)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1542736"></a>

## TSceneUpdateCommandQueue::FUpdateCommand::FUpdateCommand

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 52 · function

```
TSceneUpdateCommandQueue::FUpdateCommand::FUpdateCommand(FSceneInfo * InSceneInfo,FSceneInfoPersistentId InPersistentId)
```

AST · строки 52–52

```
52 Инициализирует — : SceneInfo(InSceneInfo), PersistentId(InPersistentId)
52 Пустое тело функции.
```

<a id="sym-1542737"></a>

## TSceneUpdateCommandQueue::FUpdateCommand::GetPayloadOffset

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 55 · function

```
int32 TSceneUpdateCommandQueue::FUpdateCommand::GetPayloadOffset() const
```

AST · строки 55–64

```
57 Если (PayloadType::IdBit & PayloadMask)
59   Объявляет — int32 Index = FPlatformMath::CountBits64(PayloadMask& PayloadType::ExclusiveIdMask);
61   Возвращает PayloadDataSlots[Index]
63 Возвращает INDEX_NONE
```

<a id="sym-1542738"></a>

## TSceneUpdateCommandQueue::FUpdateCommand::SetOrAddPayloadOffset

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 67 · function

```
void TSceneUpdateCommandQueue::FUpdateCommand::SetOrAddPayloadOffset(int32 PayloadOffset,EDirtyFlags InDirtyFlags)
```

AST · строки 67–82

```
69 Обновляет DirtyFlags операцией |= с InDirtyFlags
71 Объявляет — int32 Index = FPlatformMath::CountBits64(PayloadMask& PayloadType::ExclusiveIdMask);
73 Если (PayloadType::IdBit& PayloadMask)
75   Записывает в PayloadDataSlots[Index] значение PayloadOffset
77 Иначе
79   Обновляет PayloadMask операцией |= с PayloadType::IdBit
80   Вызывает PayloadDataSlots.Insert(PayloadOffset, Index)
```

<a id="sym-1542739"></a>

## TSceneUpdateCommandQueue::FUpdateCommand::GetSceneInfo

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 84 · function

```
FSceneInfo * TSceneUpdateCommandQueue::FUpdateCommand::GetSceneInfo() const
```

AST · строки 84–84

```
84 Возвращает SceneInfo
```

<a id="sym-1542740"></a>

## TSceneUpdateCommandQueue::FUpdateCommand::GetPersistentId

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 85 · function

```
FSceneInfoPersistentId TSceneUpdateCommandQueue::FUpdateCommand::GetPersistentId() const
```

AST · строки 85–85

```
85 Возвращает PersistentId
```

<a id="sym-1542741"></a>

## TSceneUpdateCommandQueue::FUpdateCommand::IsDelete

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 86 · function

```
bool TSceneUpdateCommandQueue::FUpdateCommand::IsDelete() const
```

AST · строки 86–86

```
86 Возвращает bDeleted
```

<a id="sym-1542742"></a>

## TSceneUpdateCommandQueue::FUpdateCommand::IsAdd

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 87 · function

```
bool TSceneUpdateCommandQueue::FUpdateCommand::IsAdd() const
```

AST · строки 87–87

```
87 Возвращает bAdded
```

<a id="sym-1542743"></a>

## TSceneUpdateCommandQueue::FUpdateCommand::SetPersistentId

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 90 · function

```
void TSceneUpdateCommandQueue::FUpdateCommand::SetPersistentId(FSceneInfoPersistentId InId)
```

AST · строки 90–94

```
92 Вызывает check(bAdded)
93 Записывает в PersistentId значение InId
```

<a id="sym-1542744"></a>

## TSceneUpdateCommandQueue::TSceneUpdateCommandQueue

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 108 · function

```
TSceneUpdateCommandQueue::TSceneUpdateCommandQueue()
```

AST · строки 108–111

```
109 Инициализирует — : PayloadArrays(InPlace)
110 Пустое тело функции.
```

<a id="sym-1542745"></a>

## TSceneUpdateCommandQueue::TSceneUpdateCommandQueue

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 114 · prototype

```
TSceneUpdateCommandQueue::TSceneUpdateCommandQueue(const TSceneUpdateCommandQueue &)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1542746"></a>

## TSceneUpdateCommandQueue::TSceneUpdateCommandQueue

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 115 · function

```
TSceneUpdateCommandQueue::TSceneUpdateCommandQueue(TSceneUpdateCommandQueue && Other)
```

AST · строки 115–123

```
116 Инициализирует — : PayloadArrays(MoveTemp(Other.PayloadArrays)) , Commands(MoveTemp(Other.Commands))
119 Ветка препроцессора — #if DO_CHECK
120   Вызывает check(Other.RaceGuard == 0)
122 Вызывает Other.CommandSlots.Empty()
```

<a id="sym-1542747"></a>

## TSceneUpdateCommandQueue::~TSceneUpdateCommandQueue

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 125 · function

```
TSceneUpdateCommandQueue::~TSceneUpdateCommandQueue()
```

AST · строки 125–130

```
127 Ветка препроцессора — #if DO_CHECK
128   Вызывает check(RaceGuard == 0)
```

<a id="sym-1542748"></a>

## TSceneUpdateCommandQueue::IsEmpty

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 132 · function

```
bool TSceneUpdateCommandQueue::IsEmpty() const
```

Возвращает результат Commands.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает Commands.IsEmpty()
```

<a id="sym-1542749"></a>

## TSceneUpdateCommandQueue::NumCommands

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 134 · function

```
int32 TSceneUpdateCommandQueue::NumCommands() const
```

Возвращает результат Commands.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает Commands.Num()
```

<a id="sym-1542750"></a>

## TSceneUpdateCommandQueue::HasCommand

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 136 · function

```
bool TSceneUpdateCommandQueue::HasCommand(FSceneInfo * SceneInfo) const
```

AST · строки 136–139

```
138 Возвращает CommandSlots.Find(SceneInfo) != nullptr
```

<a id="sym-1542751"></a>

## TSceneUpdateCommandQueue::FindCommand

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 141 · function

```
const FUpdateCommand * TSceneUpdateCommandQueue::FindCommand(FSceneInfo * SceneInfo) const
```

AST · строки 141–149

```
143 Объявляет — Experimental::FHashElementId Id = CommandSlots.FindId(SceneInfo);
144 Если (Id.IsValid())
146   Возвращает &Commands[Id.GetIndex()]
148 Возвращает nullptr
```

<a id="sym-1542752"></a>

## TSceneUpdateCommandQueue::EnqueueDelete

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 155 · function

```
void TSceneUpdateCommandQueue::EnqueueDelete(FSceneInfo * SceneInfo)
```

AST · строки 155–166

```
157 Ветка препроцессора — #if DO_CHECK
158   Вызывает check(RaceGuard == 0)
161 Объявляет — int32 CommandSlot = GetOrAddCommandSlot(SceneInfo);
162 Объявляет — FUpdateCommand& Command = Commands[CommandSlot];
164 Записывает в Command.bDeleted значение true
```

<a id="sym-1542753"></a>

## TSceneUpdateCommandQueue::EnqueueAdd

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 171 · function

```
void TSceneUpdateCommandQueue::EnqueueAdd(FSceneInfo * SceneInfo)
```

AST · строки 171–186

```
173 Ветка препроцессора — #if DO_CHECK
174   Вызывает check(RaceGuard == 0)
178 Вызывает check(CommandSlots.Find(SceneInfo) == nullptr)
180 Объявляет — int32 CommandSlot = GetOrAddCommandSlot(SceneInfo);
181 Объявляет — FUpdateCommand& Command = Commands[CommandSlot];
183 Вызывает check(!Command.bAdded)
184 Вызывает check(!Command.bDeleted)
185 Записывает в Command.bAdded значение true
```

<a id="sym-1542754"></a>

## TSceneUpdateCommandQueue::Enqueue

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 192 · function

```
void TSceneUpdateCommandQueue::Enqueue(FSceneInfo * SceneInfo,PayloadType && Payload)
```

AST · строки 192–222

```
194 Ветка препроцессора — #if DO_CHECK
195   Вызывает check(RaceGuard == 0)
198 Объявляет — int32 CommandSlot = GetOrAddCommandSlot(SceneInfo);
199 Объявляет — FUpdateCommand& Command = Commands[CommandSlot];
201 Если (PayloadArrays[int32(PayloadType::Id)] == nullptr)
203   Записывает в PayloadArrays[int32(PayloadType::Id)] значение MakeUnique<TPayloadArray<PayloadType>>()
205 Объявляет — TPayloadArray<PayloadType>* Payloads = GetPayloadArray<PayloadType>();
206 Вызывает check(Payloads != nullptr)
207 Объявляет — int32 PrevPayloadOffset = Command.template GetPayloadOffset<PayloadType>();
210 Если (PrevPayloadOffset != INDEX_NONE)
212   Вызывает check(Payloads->CommandSlots[PrevPayloadOffset] == CommandSlot)
213   Записывает в Payloads->PayloadData[PrevPayloadOffset] значение MoveTemp(Payload)
215 Иначе
217   Объявляет — int32 PayloadOffset = Payloads->CommandSlots.Num();
218   Вызывает Commands[CommandSlot].template SetOrAddPayloadOffset<PayloadType>(PayloadOffset, Payload.GetDirtyFlags())
219   Вызывает Payloads->CommandSlots.Emplace(CommandSlot)
220   Вызывает Payloads->PayloadData.Emplace(MoveTemp(Payload))
```

<a id="sym-1542755"></a>

## TSceneUpdateCommandQueue::GetPayloadPtr

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 228 · function

```
PayloadType * TSceneUpdateCommandQueue::GetPayloadPtr(const FUpdateCommand & Command)
```

AST · строки 228–248

```
230 Если (PayloadArrays[int32(PayloadType::Id)] == nullptr)
232   Возвращает nullptr
235 Объявляет — TPayloadArray<PayloadType>* Payloads = GetPayloadArray<PayloadType>();
236 Вызывает check(Payloads != nullptr)
237 Объявляет — int32 PayloadOffset = Command.template GetPayloadOffset<PayloadType>();
240 Если (PayloadOffset != INDEX_NONE)
243   Вызывает check(Payloads->CommandSlots[PayloadOffset] != INDEX_NONE)
244   Вызывает check(&Commands[Payloads->CommandSlots[PayloadOffset]] == &Command)
245   Возвращает &Payloads->PayloadData[PayloadOffset]
247 Возвращает nullptr
```

<a id="sym-1542756"></a>

## TSceneUpdateCommandQueue::Reset

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 253 · function

```
void TSceneUpdateCommandQueue::Reset()
```

AST · строки 253–268

```
255 Ветка препроцессора — #if DO_CHECK
256   Вызывает check(RaceGuard == 0)
259 Вызывает CommandSlots.Empty()
260 Вызывает Commands.Reset()
261 Перебор — for (const auto& PayloadArray : PayloadArrays)
263   Если (PayloadArray != nullptr)
265     Вызывает PayloadArray->Reset()
```

<a id="sym-1542757"></a>

## TSceneUpdateCommandQueue::ForEachCommand

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 273 · function

```
void TSceneUpdateCommandQueue::ForEachCommand(ESceneUpdateCommandFilter CommandFilter,CallbackFuncType CallbackFunc)
```

AST · строки 273–282

```
275 Перебор — for (FUpdateCommand& Command : Commands)
277   Если (IsFilterIncludingCommand(Command, CommandFilter))
279     Вызывает CallbackFunc(Command)
```

<a id="sym-1542758"></a>

## TSceneUpdateCommandQueue::ForEachCommand

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 285 · function

```
void TSceneUpdateCommandQueue::ForEachCommand(CallbackFuncType CallbackFunc)
```

Возвращает результат ForEachCommand с аргументами ESceneUpdateCommandFilter::All, CallbackFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает ForEachCommand(ESceneUpdateCommandFilter::All, CallbackFunc)
```

<a id="sym-1542759"></a>

## TSceneUpdateCommandQueue::ForEachUpdateCommand

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 296 · function

```
void TSceneUpdateCommandQueue::ForEachUpdateCommand(ESceneUpdateCommandFilter CommandFilter,uint64 UpdatePayloadMask,CallbackFuncType CallbackFunc) const
```

AST · строки 296–311

```
298 Перебор — for (const FUpdateCommand& Command : Commands)
300   Если (!IsFilterIncludingCommand(Command, CommandFilter))
302     Переходит к следующей итерации — continue;
306   Если (Command.bAdded || Command.bDeleted || (UpdatePayloadMask& Command.PayloadMask) != 0)
308     Вызывает CallbackFunc(Command)
```

<a id="sym-1542760"></a>

## TSceneUpdateCommandQueue::ForEachUpdateCommand

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 319 · function

```
void TSceneUpdateCommandQueue::ForEachUpdateCommand(ESceneUpdateCommandFilter CommandFilter,EDirtyFlags DirtyFlags,CallbackFuncType CallbackFunc) const
```

AST · строки 319–333

```
321 Перебор — for (const FUpdateCommand& Command : Commands)
323   Если (!IsFilterIncludingCommand(Command, CommandFilter))
325     Переходит к следующей итерации — continue;
328   Если (Command.bAdded || Command.bDeleted || EnumHasAnyFlags(Command.DirtyFlags, DirtyFlags))
330     Вызывает CallbackFunc(Command)
```

<a id="sym-1542761"></a>

## TSceneUpdateCommandQueue::TConstPayloadIterator::TConstPayloadIterator

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 349 · function

```
TSceneUpdateCommandQueue::TConstPayloadIterator::TConstPayloadIterator(const TPayloadArray<PayloadType> * InPayloads,const TArray<FUpdateCommand,FAllocator> & InCommands,int32 InIndex=0)
```

AST · строки 349–355

```
350 Инициализирует — : Payloads(InPayloads) , Commands(InCommands) , Index(InIndex)
354 Вызывает SkipDeleted()
```

<a id="sym-1542762"></a>

## TSceneUpdateCommandQueue::TConstPayloadIterator::SkipDeleted

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 357 · function

```
void TSceneUpdateCommandQueue::TConstPayloadIterator::SkipDeleted()
```

AST · строки 357–363

```
359 Цикл с условием — while (Payloads && Index < Payloads->CommandSlots.Num() && Commands[Payloads->CommandSlots[Index]].bDeleted)
361   Операция — ++Index
```

<a id="sym-1542763"></a>

## TSceneUpdateCommandQueue::TConstPayloadIterator::operator ++

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 365 · function

```
void TSceneUpdateCommandQueue::TConstPayloadIterator::operator ++()
```

AST · строки 365–369

```
367 Операция — ++Index
368 Вызывает SkipDeleted()
```

<a id="sym-1542764"></a>

## TSceneUpdateCommandQueue::TConstPayloadIterator::operator *

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 371 · function

```
FItem TSceneUpdateCommandQueue::TConstPayloadIterator::operator *() const
```

AST · строки 371–377

```
373 Вызывает check(Payloads && Index < Payloads->CommandSlots.Num())
374 Объявляет — const FUpdateCommand& Command = Commands[Payloads->CommandSlots[Index]];
375 Вызывает check(!Command.bDeleted)
376 Возвращает { Payloads->PayloadData[Index], Command.SceneInfo }
```

<a id="sym-1542765"></a>

## TSceneUpdateCommandQueue::TConstPayloadIterator::operator !=

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 379 · function

```
bool TSceneUpdateCommandQueue::TConstPayloadIterator::operator !=(const TConstPayloadIterator & It) const
```

AST · строки 379–383

```
381 Вызывает check(Payloads == It.Payloads)
382 Возвращает Index != It.Index
```

<a id="sym-1542766"></a>

## TSceneUpdateCommandQueue::TConstPayloadIterator::operator bool

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 385 · function

```
TSceneUpdateCommandQueue::TConstPayloadIterator::operator bool() const
```

Границы Ctags · строки 385–385

```
385 Возвращает Payloads!= nullptr && Index < Payloads->CommandSlots.Num()
```

<a id="sym-1542767"></a>

## TSceneUpdateCommandQueue::GetIterator

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 397 · function

```
TConstPayloadIterator<PayloadType> TSceneUpdateCommandQueue::GetIterator() const
```

AST · строки 397–401

```
399 Объявляет — const TPayloadArray<PayloadType>* Payloads = GetPayloadArray<PayloadType>();
400 Возвращает TConstPayloadIterator<PayloadType>(Payloads, Commands, 0)
```

<a id="sym-1542768"></a>

## TSceneUpdateCommandQueue::GetNumItems

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 407 · function

```
int32 TSceneUpdateCommandQueue::GetNumItems() const
```

AST · строки 407–411

```
409 Объявляет — const TPayloadArray<PayloadType>* Payloads = GetPayloadArray<PayloadType>();
410 Возвращает Payloads != nullptr ? Payloads->PayloadData.Num() : 0
```

<a id="sym-1542769"></a>

## TSceneUpdateCommandQueue::TPayloadRangeView::TPayloadRangeView

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 416 · function

```
TSceneUpdateCommandQueue::TPayloadRangeView::TPayloadRangeView(TSceneUpdateCommandQueue & InUpdateBuffer,int32 InNumItems)
```

AST · строки 416–423

```
417 Инициализирует — : UpdateBuffer(InUpdateBuffer) , NumItems(InNumItems)
420 Ветка препроцессора — #if DO_CHECK
421   Вызывает UpdateBuffer.BeginReadAccess()
```

<a id="sym-1542770"></a>

## TSceneUpdateCommandQueue::TPayloadRangeView::~TPayloadRangeView

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 424 · function

```
TSceneUpdateCommandQueue::TPayloadRangeView::~TPayloadRangeView()
```

AST · строки 424–429

```
426 Ветка препроцессора — #if DO_CHECK
427   Вызывает UpdateBuffer.EndReadAccess()
```

<a id="sym-1542771"></a>

## TSceneUpdateCommandQueue::TPayloadRangeView::begin

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 431 · function

```
TConstPayloadIterator<PayloadType> TSceneUpdateCommandQueue::TPayloadRangeView::begin() const
```

AST · строки 431–431

```
431 Возвращает UpdateBuffer.GetIterator<PayloadType>()
```

<a id="sym-1542772"></a>

## TSceneUpdateCommandQueue::TPayloadRangeView::end

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 432 · function

```
TConstPayloadIterator<PayloadType> TSceneUpdateCommandQueue::TPayloadRangeView::end() const
```

AST · строки 432–432

```
432 Возвращает UpdateBuffer.GetEndIterator<PayloadType>()
```

<a id="sym-1542773"></a>

## TSceneUpdateCommandQueue::TPayloadRangeView::Num

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 434 · function

```
int32 TSceneUpdateCommandQueue::TPayloadRangeView::Num() const
```

AST · строки 434–434

```
434 Возвращает NumItems
```

<a id="sym-1542774"></a>

## TSceneUpdateCommandQueue::TPayloadRangeView::IsEmpty

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 436 · function

```
bool TSceneUpdateCommandQueue::TPayloadRangeView::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumItems и правого операнда 0.

AST · строки 436–436

```
436 Возвращает NumItems == 0
```

<a id="sym-1542775"></a>

## TSceneUpdateCommandQueue::GetRangeView

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 449 · function

```
TPayloadRangeView<PayloadType> TSceneUpdateCommandQueue::GetRangeView()
```

AST · строки 449–452

```
451 Возвращает TPayloadRangeView<PayloadType>(*this, GetNumItems<PayloadType>())
```

<a id="sym-1542776"></a>

## TSceneUpdateCommandQueue::TPayloadBase::GetDirtyFlags

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 468 · function

```
EDirtyFlags TSceneUpdateCommandQueue::TPayloadBase::GetDirtyFlags() const
```

AST · строки 468–468

```
468 Возвращает DirtyFlags
```

<a id="sym-1542777"></a>

## TSceneUpdateCommandQueue::BeginReadAccess

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 472 · function

```
void TSceneUpdateCommandQueue::BeginReadAccess()
```

AST · строки 472–475

```
474 Операция — ++RaceGuard
```

<a id="sym-1542778"></a>

## TSceneUpdateCommandQueue::EndReadAccess

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 477 · function

```
void TSceneUpdateCommandQueue::EndReadAccess()
```

AST · строки 477–480

```
479 Операция — --RaceGuard
```

<a id="sym-1542779"></a>

## TSceneUpdateCommandQueue::FReadAccessScope::FReadAccessScope

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 484 · function

```
TSceneUpdateCommandQueue::FReadAccessScope::FReadAccessScope(TSceneUpdateCommandQueue & InUpdateQueue)
```

AST · строки 484–488

```
484 Инициализирует — : UpdateQueue(InUpdateQueue)
487 Вызывает UpdateQueue.BeginReadAccess()
```

<a id="sym-1542780"></a>

## TSceneUpdateCommandQueue::FReadAccessScope::~FReadAccessScope

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 489 · function

```
TSceneUpdateCommandQueue::FReadAccessScope::~FReadAccessScope()
```

Передаёт управление UpdateQueue.EndReadAccess без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает UpdateQueue.EndReadAccess()
```

<a id="sym-1542781"></a>

## TSceneUpdateCommandQueue::GetEndIterator

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 503 · function

```
TConstPayloadIterator<PayloadType> TSceneUpdateCommandQueue::GetEndIterator() const
```

AST · строки 503–507

```
505 Объявляет — const TPayloadArray<PayloadType>* Payloads = GetPayloadArray<PayloadType>();
506 Возвращает TConstPayloadIterator<PayloadType>(Payloads, Commands, Payloads != nullptr ? Payloads->PayloadData.Num() : 0)
```

<a id="sym-1542782"></a>

## TSceneUpdateCommandQueue::FBasePayloadArray::FBasePayloadArray

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 511 · function

```
TSceneUpdateCommandQueue::FBasePayloadArray::FBasePayloadArray(int32 InPayloadByteSize)
```

AST · строки 511–511

```
511 Инициализирует — : PayloadByteSize(InPayloadByteSize)
511 Пустое тело функции.
```

<a id="sym-1542783"></a>

## TSceneUpdateCommandQueue::FBasePayloadArray::~FBasePayloadArray

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 512 · prototype

```
TSceneUpdateCommandQueue::FBasePayloadArray::~FBasePayloadArray()
```

Явное объявление · строки 512–512

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1542784"></a>

## TSceneUpdateCommandQueue::FBasePayloadArray::Reset

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 513 · prototype

```
void TSceneUpdateCommandQueue::FBasePayloadArray::Reset()
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1542785"></a>

## TSceneUpdateCommandQueue::TPayloadArray::TPayloadArray

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 524 · function

```
TSceneUpdateCommandQueue::TPayloadArray::TPayloadArray()
```

AST · строки 524–524

```
524 Инициализирует — : FBasePayloadArray(sizeof(PayloadType))
524 Пустое тело функции.
```

<a id="sym-1542786"></a>

## TSceneUpdateCommandQueue::TPayloadArray::Reset

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 526 · function

```
void TSceneUpdateCommandQueue::TPayloadArray::Reset()
```

AST · строки 526–530

```
528 Вызывает PayloadData.Reset()
529 Вызывает CommandSlots.Reset()
```

<a id="sym-1542787"></a>

## TSceneUpdateCommandQueue::GetOrAddCommandSlot

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 533 · function

```
int32 TSceneUpdateCommandQueue::GetOrAddCommandSlot(FSceneInfo * SceneInfo)
```

AST · строки 533–547

```
535 Объявляет — bool bWasAlreadyInSet = false;
536 Объявляет — Experimental::FHashElementId Id = CommandSlots.FindOrAddId(SceneInfo, bWasAlreadyInSet);
537 Объявляет — int32 CommandSlot = Id.GetIndex();
538 Если (!bWasAlreadyInSet)
542   Вызывает check(CommandSlot == Commands.Num())
543   Вызывает Commands.Emplace(SceneInfo, SceneInfo->GetPersistentIndex())
545 Вызывает check(Commands.IsValidIndex(CommandSlot))
546 Возвращает CommandSlot
```

<a id="sym-1542788"></a>

## TSceneUpdateCommandQueue::IsFilterIncludingCommand

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 549 · function

```
bool TSceneUpdateCommandQueue::IsFilterIncludingCommand(const FUpdateCommand & Command,ESceneUpdateCommandFilter CommandFilter) const
```

AST · строки 549–561

```
551 Если (Command.bDeleted)
553   Возвращает EnumHasAnyFlags(CommandFilter, ESceneUpdateCommandFilter::Deleted)
556 Если (Command.bAdded)
558   Возвращает EnumHasAnyFlags(CommandFilter, ESceneUpdateCommandFilter::Added)
560 Возвращает EnumHasAnyFlags(CommandFilter, ESceneUpdateCommandFilter::Updated)
```

<a id="sym-1542789"></a>

## TSceneUpdateCommandQueue::GetPayloadArray

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 564 · function

```
TPayloadArray<PayloadType> * TSceneUpdateCommandQueue::GetPayloadArray()
```

AST · строки 564–568

```
566 Вызывает check(PayloadArrays[int32(PayloadType::Id)] == nullptr || PayloadArrays[int32(PayloadType::Id)]->PayloadByteSize == sizeof(PayloadType))
567 Возвращает static_cast<TPayloadArray<PayloadType>*>(PayloadArrays[int32(PayloadType::Id)].Get())
```

<a id="sym-1542790"></a>

## TSceneUpdateCommandQueue::GetPayloadArray

Source/Runtime/Renderer/Private/SceneUpdateCommandQueue.h, строка 570 · function

```
const TPayloadArray<PayloadType> * TSceneUpdateCommandQueue::GetPayloadArray() const
```

AST · строки 570–573

```
572 Возвращает const_cast<TSceneUpdateCommandQueue*>(this)->GetPayloadArray<PayloadType>()
```

<a id="sym-1542791"></a>

## FOcclusionQueryHelpers::GetNumBufferedFrames

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 33 · prototype

```
int32 FOcclusionQueryHelpers::GetNumBufferedFrames(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541409)

Комментарий исходника

```
get the system-wide number of frames of buffered occlusion queries.
```

<a id="sym-1542792"></a>

## FOcclusionQueryHelpers::GetQueryLookupIndex

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 36 · function

```
uint32 FOcclusionQueryHelpers::GetQueryLookupIndex(int32 CurrentFrame,int32 NumBufferedFrames)
```

AST · строки 36–43

```
41 Объявляет — const uint32 QueryIndex = CurrentFrame % NumBufferedFrames;
42 Возвращает QueryIndex
```

<a id="sym-1542793"></a>

## FOcclusionQueryHelpers::GetQueryIssueIndex

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 46 · function

```
uint32 FOcclusionQueryHelpers::GetQueryIssueIndex(int32 CurrentFrame,int32 NumBufferedFrames)
```

AST · строки 46–53

```
51 Объявляет — const uint32 QueryIndex = CurrentFrame % NumBufferedFrames;
52 Возвращает QueryIndex
```

<a id="sym-1542794"></a>

## FPrimitiveOcclusionHistory::ScanOldestNonStaleQueryIndex

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 111 · function

```
int32 FPrimitiveOcclusionHistory::ScanOldestNonStaleQueryIndex(uint32 FrameNumber,int32 NumBufferedFrames,int32 LagTolerance) const
```

AST · строки 111–127

```
113 Объявляет — uint32 OldestFrame = UINT32_MAX;
114 Объявляет — int32 OldestQueryIndex = -1;
115 Цикл — for (int Index = 0; Index < NumBufferedFrames; ++Index)
117   Объявляет — const uint32 ThisFrameNumber = PendingOcclusionQueryFrames[Index];
118   Объявляет — const int32 LaggedFrames = FrameNumber - ThisFrameNumber;
120   Если (PendingOcclusionQuery[Index] && LaggedFrames <= LagTolerance && ThisFrameNumber < OldestFrame)
122     Записывает в OldestFrame значение ThisFrameNumber
123     Записывает в OldestQueryIndex значение Index
126 Возвращает OldestQueryIndex
```

<a id="sym-1542795"></a>

## FPrimitiveOcclusionHistory::FPrimitiveOcclusionHistory

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 131 · function

```
FPrimitiveOcclusionHistory::FPrimitiveOcclusionHistory(FPrimitiveComponentId InPrimitiveId,int32 SubQuery)
```

AST · строки 131–151

```
132 Инициализирует — : PrimitiveId(InPrimitiveId) , LastTestFrameNumber(~0u) , LastConsideredFrameNumber(~0u) , HZBTestIndex(0) , LastProvenVisibleTime(0.0f) , LastConsideredTime(0.0f) , LastPixelsPercentage(0.0f) , CustomIndex(SubQuery) , BecameEligibleForQueryCooldown(0) , WasOccludedLastFrame(false) , OcclusionStateWasDefiniteLastFrame(false) , bNeedsScanOnRead(false)
145 Цикл — for (int32 Index = 0; Index < FOcclusionQueryHelpers::MaxBufferedOcclusionFrames; Index++)
147   Записывает в PendingOcclusionQuery[Index] значение nullptr
148   Записывает в PendingOcclusionQueryFrames[Index] значение 0
149   Записывает в bGroupedQuery[Index] значение false
```

<a id="sym-1542796"></a>

## FPrimitiveOcclusionHistory::FPrimitiveOcclusionHistory

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 153 · function

```
FPrimitiveOcclusionHistory::FPrimitiveOcclusionHistory()
```

AST · строки 153–172

```
154 Инициализирует — : LastTestFrameNumber(~0u) , LastConsideredFrameNumber(~0u) , HZBTestIndex(0) , LastProvenVisibleTime(0.0f) , LastConsideredTime(0.0f) , LastPixelsPercentage(0.0f) , CustomIndex(0) , BecameEligibleForQueryCooldown(0) , WasOccludedLastFrame(false) , OcclusionStateWasDefiniteLastFrame(false) , bNeedsScanOnRead(false)
166 Цикл — for (int32 Index = 0; Index < FOcclusionQueryHelpers::MaxBufferedOcclusionFrames; Index++)
168   Записывает в PendingOcclusionQuery[Index] значение nullptr
169   Записывает в PendingOcclusionQueryFrames[Index] значение 0
170   Записывает в bGroupedQuery[Index] значение false
```

<a id="sym-1542797"></a>

## FPrimitiveOcclusionHistory::GetQueryForReading

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 174 · function

```
FRHIRenderQuery * FPrimitiveOcclusionHistory::GetQueryForReading(uint32 FrameNumber,int32 NumBufferedFrames,int32 LagTolerance,bool & bOutGrouped) const
```

AST · строки 174–187

```
176 Объявляет — const int32 OldestQueryIndex = bNeedsScanOnRead ? ScanOldestNonStaleQueryIndex(FrameNumber, NumBufferedFrames, LagTolerance) : FOcclusionQueryHelpers::GetQueryLookupIndex(FrameNumber, NumBufferedFrames);
178 Объявляет — const int32 LaggedFrames = FrameNumber - PendingOcclusionQueryFrames[OldestQueryIndex];
180 Если (OldestQueryIndex == -1 || !PendingOcclusionQuery[OldestQueryIndex] || LaggedFrames > LagTolerance)
182   Записывает в bOutGrouped значение false
183   Возвращает nullptr
185 Записывает в bOutGrouped значение bGroupedQuery[OldestQueryIndex]
186 Возвращает PendingOcclusionQuery[OldestQueryIndex]
```

<a id="sym-1542798"></a>

## FPrimitiveOcclusionHistory::SetCurrentQuery

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 189 · function

```
void FPrimitiveOcclusionHistory::SetCurrentQuery(uint32 FrameNumber,FRHIRenderQuery * NewQuery,int32 NumBufferedFrames,bool bGrouped,bool bNeedsScan)
```

AST · строки 189–198

```
192 Объявляет — const uint32 QueryIndex = FOcclusionQueryHelpers::GetQueryIssueIndex(FrameNumber, NumBufferedFrames);
193 Записывает в PendingOcclusionQuery[QueryIndex] значение NewQuery
194 Записывает в PendingOcclusionQueryFrames[QueryIndex] значение FrameNumber
195 Записывает в bGroupedQuery[QueryIndex] значение bGrouped
197 Записывает в bNeedsScanOnRead значение bNeedsScan
```

<a id="sym-1542799"></a>

## FPrimitiveOcclusionHistory::LastQuerySubmitFrame

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 200 · function

```
uint32 FPrimitiveOcclusionHistory::LastQuerySubmitFrame() const
```

AST · строки 200–213

```
202 Объявляет — uint32 Result = 0;
204 Цикл — for (int32 Index = 0; Index < FOcclusionQueryHelpers::MaxBufferedOcclusionFrames; Index++)
206   Если (!bGroupedQuery[Index])
208     Записывает в Result значение FMath::Max(Result, PendingOcclusionQueryFrames[Index])
212 Возвращает Result
```

<a id="sym-1542800"></a>

## FPrimitiveOcclusionHistoryKey::FPrimitiveOcclusionHistoryKey

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 221 · function

```
FPrimitiveOcclusionHistoryKey::FPrimitiveOcclusionHistoryKey(const FPrimitiveOcclusionHistory & Element)
```

AST · строки 221–225

```
222 Инициализирует — : PrimitiveId(Element.PrimitiveId) , CustomIndex(Element.CustomIndex)
224 Пустое тело функции.
```

<a id="sym-1542801"></a>

## FPrimitiveOcclusionHistoryKey::FPrimitiveOcclusionHistoryKey

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 226 · function

```
FPrimitiveOcclusionHistoryKey::FPrimitiveOcclusionHistoryKey(FPrimitiveComponentId InPrimitiveId,int32 InCustomIndex)
```

AST · строки 226–230

```
227 Инициализирует — : PrimitiveId(InPrimitiveId) , CustomIndex(InCustomIndex)
229 Пустое тело функции.
```

<a id="sym-1542802"></a>

## GetTypeHash

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 233 · function

```
uint32 GetTypeHash(const FPrimitiveOcclusionHistoryKey & Key)
```

AST · строки 233–236

```
235 Возвращает GetTypeHash(Key.PrimitiveId.PrimIDValue) ^ (GetTypeHash(Key.CustomIndex) >> 20)
```

<a id="sym-1542803"></a>

## operator ==

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 238 · function

```
bool operator ==(const FPrimitiveOcclusionHistoryKey & A,const FPrimitiveOcclusionHistoryKey & B)
```

AST · строки 238–241

```
240 Возвращает A.PrimitiveId == B.PrimitiveId && A.CustomIndex == B.CustomIndex
```

<a id="sym-1542804"></a>

## FPrimitiveOcclusionHistoryKeyFuncs::GetSetKey

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 248 · function

```
KeyInitType FPrimitiveOcclusionHistoryKeyFuncs::GetSetKey(const FPrimitiveOcclusionHistory & Element)
```

Возвращает результат FPrimitiveOcclusionHistoryKey с аргументами Element. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает FPrimitiveOcclusionHistoryKey(Element)
```

<a id="sym-1542805"></a>

## FPrimitiveOcclusionHistoryKeyFuncs::Matches

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 253 · function

```
bool FPrimitiveOcclusionHistoryKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 253–256

```
255 Возвращает A == B
```

<a id="sym-1542806"></a>

## FPrimitiveOcclusionHistoryKeyFuncs::GetKeyHash

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 258 · function

```
uint32 FPrimitiveOcclusionHistoryKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает GetTypeHash(Key)
```

<a id="sym-1542807"></a>

## FIndividualOcclusionHistory::ReleaseStaleQueries

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 271 · function

```
void FIndividualOcclusionHistory::ReleaseStaleQueries(uint32 FrameNumber,int32 NumBufferedFrames)
```

AST · строки 271–285

```
273 Цикл — for (uint32 DeltaFrame = NumBufferedFrames; DeltaFrame > 0; DeltaFrame--)
275   Если (FrameNumber >= (DeltaFrame - 1))
277     Объявляет — uint32 TestFrame = FrameNumber - (DeltaFrame - 1);
278     Объявляет — const uint32 QueryIndex = FOcclusionQueryHelpers::GetQueryLookupIndex(TestFrame, NumBufferedFrames);
279     Если (PendingOcclusionQueryFrames[QueryIndex] != TestFrame)
281       Вызывает PendingOcclusionQuery[QueryIndex].ReleaseQuery()
```

<a id="sym-1542808"></a>

## FIndividualOcclusionHistory::ReleaseQuery

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 286 · function

```
void FIndividualOcclusionHistory::ReleaseQuery(uint32 FrameNumber,int32 NumBufferedFrames)
```

AST · строки 286–290

```
288 Объявляет — const uint32 QueryIndex = FOcclusionQueryHelpers::GetQueryLookupIndex(FrameNumber, NumBufferedFrames);
289 Вызывает PendingOcclusionQuery[QueryIndex].ReleaseQuery()
```

<a id="sym-1542809"></a>

## FIndividualOcclusionHistory::GetPastQuery

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 292 · function

```
FRHIRenderQuery * FIndividualOcclusionHistory::GetPastQuery(uint32 FrameNumber,int32 NumBufferedFrames)
```

AST · строки 292–301

```
295 Объявляет — const uint32 QueryIndex = FOcclusionQueryHelpers::GetQueryLookupIndex(FrameNumber, NumBufferedFrames);
296 Если (PendingOcclusionQuery[QueryIndex].GetQuery() && PendingOcclusionQueryFrames[QueryIndex] == FrameNumber - uint32(NumBufferedFrames))
298   Возвращает PendingOcclusionQuery[QueryIndex].GetQuery()
300 Возвращает nullptr
```

<a id="sym-1542810"></a>

## FIndividualOcclusionHistory::SetCurrentQuery

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 303 · function

```
void FIndividualOcclusionHistory::SetCurrentQuery(uint32 FrameNumber,FRHIPooledRenderQuery && NewQuery,int32 NumBufferedFrames)
```

AST · строки 303–309

```
306 Объявляет — const uint32 QueryIndex = FOcclusionQueryHelpers::GetQueryIssueIndex(FrameNumber, NumBufferedFrames);
307 Записывает в PendingOcclusionQuery[QueryIndex] значение MoveTemp(NewQuery)
308 Записывает в PendingOcclusionQueryFrames[QueryIndex] значение FrameNumber
```

<a id="sym-1542811"></a>

## FOcclusionFeedback::FOcclusionFeedback

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 315 · prototype

```
FOcclusionFeedback::FOcclusionFeedback()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541459)

<a id="sym-1542812"></a>

## FOcclusionFeedback::~FOcclusionFeedback

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 316 · prototype

```
FOcclusionFeedback::~FOcclusionFeedback()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541460)

<a id="sym-1542813"></a>

## FOcclusionFeedback::InitRHI

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 319 · prototype

```
void FOcclusionFeedback::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541461)

Комментарий исходника

```
FRenderResource interface
```

<a id="sym-1542814"></a>

## FOcclusionFeedback::ReleaseRHI

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 320 · prototype

```
void FOcclusionFeedback::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541462)

<a id="sym-1542815"></a>

## FOcclusionFeedback::AddPrimitive

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 322 · prototype

```
void FOcclusionFeedback::AddPrimitive(const FPrimitiveOcclusionHistoryKey & PrimitiveKey,const FVector & BoundsOrigin,const FVector & BoundsBoxExtent,FGlobalDynamicVertexBuffer & DynamicVertexBuffer)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541467)

<a id="sym-1542816"></a>

## FOcclusionFeedback::BeginOcclusionScope

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 324 · prototype

```
void FOcclusionFeedback::BeginOcclusionScope(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541463)

<a id="sym-1542817"></a>

## FOcclusionFeedback::EndOcclusionScope

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 325 · prototype

```
void FOcclusionFeedback::EndOcclusionScope(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541464)

<a id="sym-1542818"></a>

## FOcclusionFeedback::SubmitOcclusionDraws

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 328 · prototype

```
void FOcclusionFeedback::SubmitOcclusionDraws(FRHICommandList & RHICmdList,FViewInfo & View)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541474)

Комментарий исходника

```
Renders the current batch and resets the batch state.
```

<a id="sym-1542819"></a>

## FOcclusionFeedback::ReadbackResults

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 330 · prototype

```
void FOcclusionFeedback::ReadbackResults(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541466)

<a id="sym-1542820"></a>

## FOcclusionFeedback::AdvanceFrame

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 331 · prototype

```
void FOcclusionFeedback::AdvanceFrame(uint32 OcclusionFrameCounter)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541465)

<a id="sym-1542821"></a>

## FOcclusionFeedback::GetGPUFeedbackBuffer

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 333 · function

```
FRDGBuffer * FOcclusionFeedback::GetGPUFeedbackBuffer() const
```

AST · строки 333–336

```
335 Возвращает GPUFeedbackBuffer
```

<a id="sym-1542822"></a>

## FOcclusionFeedback::IsOccluded

Source/Runtime/Renderer/Private/SceneViewOcclusionHistory.h, строка 338 · function

```
bool FOcclusionFeedback::IsOccluded(const FPrimitiveOcclusionHistoryKey & PrimitiveKey) const
```

Возвращает результат LatestOcclusionResults.Contains с аргументами PrimitiveKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает LatestOcclusionResults.Contains(PrimitiveKey)
```

<a id="sym-1542823"></a>

## GetTextureGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 22 · function

```
uint64 GetTextureGPUSizeBytes(const FTextureRHIRef & Target,bool bLogSizes)
```

AST · строки 22–30

```
24 Объявляет — uint64 Size = Target.IsValid() ? Target->GetDesc().CalcMemorySizeEstimate() : 0;
25 Если (bLogSizes && Size)
27   Вызывает UE_LOGF(LogRenderer, Log, "LogSizes\tTexture\t0x%p\t%ls\t%llu", Target.GetReference(), *Target->GetName().ToString(), Size)
29 Возвращает Size
```

<a id="sym-1542824"></a>

## GetRenderTargetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 32 · function

```
uint64 GetRenderTargetGPUSizeBytes(const TRefCountPtr<IPooledRenderTarget> & Target,bool bLogSizes)
```

AST · строки 32–40

```
34 Объявляет — uint64 Size = Target.IsValid() ? Target->ComputeMemorySize() : 0;
35 Если (bLogSizes && Size)
37   Вызывает UE_LOGF(LogRenderer, Log, "LogSizes\tRenderTarget\t0x%p\t%ls\t%llu", Target.GetReference(), Target->GetDesc().DebugName, Size)
39 Возвращает Size
```

<a id="sym-1542825"></a>

## GetBufferGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 42 · function

```
uint64 GetBufferGPUSizeBytes(const TRefCountPtr<FRDGPooledBuffer> & Buffer,bool bLogSizes)
```

AST · строки 42–51

```
44 Объявляет — uint64 Size = Buffer.IsValid() ? Buffer->GetSize() : 0;
45 Если (bLogSizes && Size)
47   Объявляет — const TCHAR* Name = Buffer->GetName();
48   Вызывает UE_LOGF(LogRenderer, Log, "LogSizes\tBuffer\t0x%p\t%ls\t%llu", Buffer.GetReference(), Name ? Name : TEXT("UNKNOWN"), Size)
50 Возвращает Size
```

<a id="sym-1542826"></a>

## GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 53 · function

```
uint64 GetGPUSizeBytes(const TRefCountPtr<IPooledRenderTarget> & Target,bool bLogSizes)
```

AST · строки 53–61

```
55 Объявляет — uint64 Size = Target.IsValid() ? Target->ComputeMemorySize() : 0;
56 Если (bLogSizes && Size)
58   Вызывает UE_LOGF(LogRenderer, Log, "LogSizes\tRenderTarget\t0x%p\t%ls\t%llu", Target.GetReference(), Target->GetDesc().DebugName, Size)
60 Возвращает Size
```

<a id="sym-1542827"></a>

## GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 63 · function

```
uint64 GetGPUSizeBytes(const TRefCountPtr<FRDGPooledBuffer> & Buffer,bool bLogSizes)
```

AST · строки 63–72

```
65 Объявляет — uint64 Size = Buffer.IsValid() ? Buffer->GetSize() : 0;
66 Если (bLogSizes && Size)
68   Объявляет — const TCHAR* Name = Buffer->GetName();
69   Вызывает UE_LOGF(LogRenderer, Log, "LogSizes\tBuffer\t0x%p\t%ls\t%llu", Buffer.GetReference(), Name ? Name : TEXT("UNKNOWN"), Size)
71 Возвращает Size
```

<a id="sym-1542828"></a>

## GetTextureReadbackGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 74 · function

```
uint64 GetTextureReadbackGPUSizeBytes(const FRHIGPUTextureReadback * TextureReadback,bool bLogSizes)
```

AST · строки 74–82

```
76 Объявляет — uint64 Size = TextureReadback ? TextureReadback->GetGPUSizeBytes() : 0;
77 Если (bLogSizes && Size)
79   Вызывает UE_LOGF(LogRenderer, Log, "LogSizes\tTextureReadback\t0x%p\t%ls\t%llu", TextureReadback, *TextureReadback->GetName().ToString(), Size)
81 Возвращает Size
```

<a id="sym-1542829"></a>

## GetBufferReadbackGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 84 · function

```
uint64 GetBufferReadbackGPUSizeBytes(const FRHIGPUBufferReadback * BufferReadback,bool bLogSizes)
```

AST · строки 84–92

```
86 Объявляет — uint64 Size = BufferReadback ? BufferReadback->GetGPUSizeBytes() : 0;
87 Если (bLogSizes && Size)
89   Вызывает UE_LOGF(LogRenderer, Log, "LogSizes\tBufferReadback\t%p\t%ls\t%llu", BufferReadback, *BufferReadback->GetName().ToString(), Size)
91 Возвращает Size
```

<a id="sym-1542830"></a>

## FHZBOcclusionTester::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 94 · function

```
uint64 FHZBOcclusionTester::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 94–97

```
96 Возвращает ResultsReadback.IsValid() ? GetTextureReadbackGPUSizeBytes(ResultsReadback.Get(), bLogSizes) : 0
```

<a id="sym-1542831"></a>

## FPersistentSkyAtmosphereData::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 99 · function

```
uint64 FPersistentSkyAtmosphereData::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 99–109

```
101 Объявляет — uint64 TotalSize = 0;
102 Цикл — for (int32 VolumeIndex = 0; VolumeIndex < UE_ARRAY_COUNT(CameraAerialPerspectiveVolumes); VolumeIndex++)
104   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(CameraAerialPerspectiveVolumes[VolumeIndex], bLogSizes)
105   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(CameraAerialPerspectiveVolumesMieOnly[VolumeIndex], bLogSizes)
106   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(CameraAerialPerspectiveVolumesRayOnly[VolumeIndex], bLogSizes)
108 Возвращает TotalSize
```

<a id="sym-1542832"></a>

## FSceneViewState::FEyeAdaptationManager::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 111 · function

```
uint64 FSceneViewState::FEyeAdaptationManager::GetGPUSizeBytes(bool bLogSizes) const
```

Границы Ctags · строки 111–123

```
113 Объявляет — uint64 TotalSize = 0;
114 Цикл — for (int32 BufferIndex = 0; BufferIndex < UE_ARRAY_COUNT(ExposureBufferData); BufferIndex++)
116   Обновляет TotalSize операцией += с GetBufferGPUSizeBytes(ExposureBufferData[BufferIndex], bLogSizes)
118 Перебор — for (FRHIGPUBufferReadback* ReadbackBuffer : ExposureReadbackBuffers)
120   Обновляет TotalSize операцией += с GetBufferReadbackGPUSizeBytes(ReadbackBuffer, bLogSizes)
122 Возвращает TotalSize
```

<a id="sym-1542833"></a>

## FTemporalAAHistory::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 125 · function

```
uint64 FTemporalAAHistory::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 125–133

```
127 Объявляет — uint64 TotalSize = 0;
128 Цикл — for (int32 TargetIndex = 0; TargetIndex < kRenderTargetCount; TargetIndex++)
130   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(RT[TargetIndex], bLogSizes)
132 Возвращает TotalSize
```

<a id="sym-1542834"></a>

## FTSRHistory::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 135 · function

```
uint64 FTSRHistory::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 135–157

```
137 Объявляет — uint64 TotalSize = GetRenderTargetGPUSizeBytes(ColorArray, bLogSizes) + GetRenderTargetGPUSizeBytes(MetadataArray, bLogSizes) + GetRenderTargetGPUSizeBytes(GuideArray, bLogSizes) + GetRenderTargetGPUSizeBytes(MoireArray, bLogSizes);
143 Если (CoverageArray.IsValid())
145   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(CoverageArray, bLogSizes)
148 Перебор — for (const TRefCountPtr <IPooledRenderTarget>& Texture : DistortingDisplacementTextures)
150   Если (Texture.IsValid())
152     Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(Texture, bLogSizes)
156 Возвращает TotalSize
```

<a id="sym-1542835"></a>

## FScreenSpaceDenoiserHistory::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 159 · function

```
uint64 FScreenSpaceDenoiserHistory::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 159–168

```
161 Объявляет — uint64 TotalSize = 0;
162 Цикл — for (int32 TargetIndex = 0; TargetIndex < RTCount; TargetIndex++)
164   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(RT[TargetIndex], bLogSizes)
166 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(TileClassification, bLogSizes)
167 Возвращает TotalSize
```

<a id="sym-1542836"></a>

## FPreviousViewInfo::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 170 · function

```
uint64 FPreviousViewInfo::GetGPUSizeBytes(bool bLogSizes) const
```

AST с фрагментами · строки 170–235

```
172 Объявляет — uint64 TotalSize = GetRenderTargetGPUSizeBytes(DepthBuffer, bLogSizes) + GetRenderTargetGPUSizeBytes(GBufferA, bLogSizes) + GetRenderTargetGPUSizeBytes(GBufferB, bLogSizes) + GetRenderTargetGPUSizeBytes(GBufferC, bLogSizes) + GetRenderTargetGPUSizeBytes(HZB, bLogSizes) + GetRenderTargetGPUSizeBytes(NaniteHZB, bLogSizes) + GetRenderTargetGPUSizeBytes(DistortingDisplacementTexture, bLogSizes) + GetRenderTargetGPUSizeBytes(CompressedDepthViewNormal, bLogSizes) + GetRenderTargetGPUSizeBytes(CompressedOpaqueDepth, bLogSizes) + GetRenderTargetGPUSizeBytes(CompressedOpaqueShadingModel, bLogSizes) + GetRenderTargetGPUSizeBytes(ScreenSpaceRayTracingInput, bLogSizes) + TemporalAAHistory.GetGPUSizeBytes(bLogSizes) + TSRHistory.GetGPUSizeBytes(bLogSizes) + GetRenderTargetGPUSizeBytes(HalfResTemporalAAHistory, bLogSizes) + DOFSetupHistory.GetGPUSizeBytes(bLogSizes) + SSRHistory.GetGPUSizeBytes(bLogSizes) + WaterSSRHistory.GetGPUSizeBytes(bLogSizes) + RoughRefractionHistory.GetGPUSizeBytes(bLogSizes) + FSSSHistory.GetGPUSizeBytes(bLogSizes) + HairHistory.GetGPUSizeBytes(bLogSizes) + #if UE_ENABLE_DEBUG_DRAWING CompositePrimitiveDepthHistory.GetGPUSizeBytes(bLogSizes) + #endif CustomSSRInput.GetGPUSizeBytes(bLogSizes) + ReflectionsHistory.GetGPUSizeBytes(bLogSizes) + WaterReflectionsHistory.GetGPUSizeBytes(bLogSizes) + AmbientOcclusionHistory.GetGPUSizeBytes(bLogSizes) + GetRenderTargetGPUSizeBytes(GTAOHistory.RT, bLogSizes) + DiffuseIndirectHistory.GetGPUSizeBytes(bLogSizes) + SkyLightHistory.GetGPUSizeBytes(bLogSizes) + ReflectedSkyLightHistory.GetGPUSizeBytes(bLogSizes) + PolychromaticPenumbraHarmonicsHistory.GetGPUSizeBytes(bLogSizes) + GetRenderTargetGPUSizeBytes(MobileBloomSetup_EyeAdaptation, bLogSizes) + GetRenderTargetGPUSizeBytes(VisualizeMotionVectors, bLogSizes);
208 Перебор — for (const TPair<FLightComponentId, TSharedPtr<FScreenSpaceDenoiserHistory>>& ShadowHistoryIt : ShadowHistories)
210   Если (ShadowHistoryIt.Value.IsValid())
212     Обновляет TotalSize операцией += с ShadowHistoryIt.Value->GetGPUSizeBytes(bLogSizes)
216 Если (ThirdPartyTemporalUpscalerHistory)
218   Обновляет TotalSize операцией += с ThirdPartyTemporalUpscalerHistory->GetGPUSizeBytes()
219   Если (bLogSizes)
221     Вызывает UE_LOGF(LogRenderer, Log, "LogSizes\tThirdPartyTemporalUpscaler\t%ls\t%llu", ThirdPartyTemporalUpscalerHistory->GetDebugName(), ThirdPartyTemporalUpscalerHistory->GetGPUSizeBytes())
225 Если (MegaFiltersHistory)
227   Обновляет TotalSize операцией += с MegaFiltersHistory->GetGPUSizeBytes()
228   Если (bLogSizes)
230     Вызывает UE_LOGF(LogRenderer, Log, "LogSizes\tMegaFiltersHistory\t%ls\t%llu", MegaFiltersHistory->GetDebugName(), MegaFiltersHistory->GetGPUSizeBytes())
234 Возвращает TotalSize
```

<a id="sym-1542837"></a>

## FScreenProbeGatherTemporalState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 238 · function

```
uint64 FScreenProbeGatherTemporalState::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 238–248

```
240 Возвращает GetRenderTargetGPUSizeBytes(DiffuseIndirectHistoryRT, bLogSizes) + GetRenderTargetGPUSizeBytes(RoughSpecularIndirectHistoryRT, bLogSizes) + GetRenderTargetGPUSizeBytes(FastUpdateMode_NumFramesAccumulatedHistoryRT, bLogSizes) + GetRenderTargetGPUSizeBytes(HistoryScreenProbeSceneDepth, bLogSizes) + GetRenderTargetGPUSizeBytes(HistoryScreenProbeTranslatedWorldPosition, bLogSizes) + GetRenderTargetGPUSizeBytes(ProbeHistoryScreenProbeRadiance, bLogSizes) + GetRenderTargetGPUSizeBytes(ImportanceSamplingHistoryScreenProbeRadiance, bLogSizes)
```

<a id="sym-1542838"></a>

## FReflectionTemporalState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 250 · function

```
uint64 FReflectionTemporalState::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 250–255

```
252 Возвращает GetRenderTargetGPUSizeBytes(SpecularAndSecondMomentHistory, bLogSizes) + GetRenderTargetGPUSizeBytes(NumFramesAccumulatedHistory, bLogSizes)
```

<a id="sym-1542839"></a>

## FRadianceCacheState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 257 · function

```
uint64 FRadianceCacheState::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 257–276

```
259 Возвращает GetRenderTargetGPUSizeBytes(RadianceProbeIndirectionTexture, bLogSizes) + GetRenderTargetGPUSizeBytes(RadianceProbeAtlasTexture, bLogSizes) + GetRenderTargetGPUSizeBytes(SkyVisibilityProbeAtlasTexture, bLogSizes) + GetRenderTargetGPUSizeBytes(FinalRadianceAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(FinalSkyVisibilityAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(FinalIrradianceAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(ProbeOcclusionAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(DepthProbeAtlasTexture, bLogSizes) + GetBufferGPUSizeBytes(ProbeAllocator, bLogSizes) + GetBufferGPUSizeBytes(ProbeFreeListAllocator, bLogSizes) + GetBufferGPUSizeBytes(ProbeFreeList, bLogSizes) + GetBufferGPUSizeBytes(ProbeLastUsedFrame, bLogSizes) + GetBufferGPUSizeBytes(ProbeLastTracedFrame, bLogSizes) + GetBufferGPUSizeBytes(ProbeWorldOffset, bLogSizes) + GetBufferGPUSizeBytes(ProbeInterpolationMisses, bLogSizes) + GetBufferGPUSizeBytes(ProbeAdaptiveIndices, bLogSizes)
```

<a id="sym-1542840"></a>

## FLumenViewState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 278 · function

```
uint64 FLumenViewState::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 278–289

```
280 Возвращает ScreenProbeGatherState.GetGPUSizeBytes(bLogSizes) + ReflectionState.GetGPUSizeBytes(bLogSizes) + TranslucentReflectionState.GetGPUSizeBytes(bLogSizes) + WaterReflectionState.GetGPUSizeBytes(bLogSizes) + GetRenderTargetGPUSizeBytes(TranslucencyVolume0, bLogSizes) + GetRenderTargetGPUSizeBytes(TranslucencyVolume1, bLogSizes) + RadianceCacheState.GetGPUSizeBytes(bLogSizes) + TranslucencyVolumeRadianceCacheState.GetGPUSizeBytes(bLogSizes)
```

<a id="sym-1542841"></a>

## FLumenSurfaceCacheFeedback::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 292 · function

```
uint64 FLumenSurfaceCacheFeedback::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 292–300

```
294 Объявляет — uint64 TotalSize = 0;
295 Перебор — for (const FRHIGPUBufferReadback* ReadbackBuffer : ReadbackBuffers)
297   Обновляет TotalSize операцией += с GetBufferReadbackGPUSizeBytes(ReadbackBuffer, bLogSizes)
299 Возвращает TotalSize
```

<a id="sym-1542842"></a>

## FLumenSceneData::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 302 · function

```
uint64 FLumenSceneData::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 302–335

```
304 Возвращает GetBufferGPUSizeBytes(CardBuffer, bLogSizes) + CardUploadBuffer.GetNumBytes() + GetBufferGPUSizeBytes(MeshCardsBuffer, bLogSizes) + MeshCardsUploadBuffer.GetNumBytes() + GetBufferGPUSizeBytes(HeightfieldBuffer, bLogSizes) + HeightfieldUploadBuffer.GetNumBytes() + GetBufferGPUSizeBytes(SceneInstanceIndexToMeshCardsIndexBuffer, bLogSizes) + SceneInstanceIndexToMeshCardsIndexUploadBuffer.GetNumBytes() + GetBufferGPUSizeBytes(CardPageBuffer, bLogSizes) + CardPageUploadBuffer.GetNumBytes() + GetBufferGPUSizeBytes(CardPageLastUsedBuffer, bLogSizes) + GetBufferGPUSizeBytes(CardPageHighResLastUsedBuffer, bLogSizes) + GetRenderTargetGPUSizeBytes(AlbedoAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(NormalAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(EmissiveAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(DepthAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(DirectLightingAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(DiffuseLightingAndSecondMomentHistoryAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(NumFramesAccumulatedHistoryAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(IndirectLightingAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(RadiosityNumFramesAccumulatedAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(FinalLightingAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(RadiosityTraceRadianceAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(RadiosityTraceHitDistanceAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(RadiosityProbeSHRedAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(RadiosityProbeSHGreenAtlas, bLogSizes) + GetRenderTargetGPUSizeBytes(RadiosityProbeSHBlueAtlas, bLogSizes) + SurfaceCacheFeedback.GetGPUSizeBytes(bLogSizes) + GetBufferGPUSizeBytes(PageTableBuffer, bLogSizes) + PageTableUploadBuffer.GetNumBytes()
```

<a id="sym-1542843"></a>

## FMegaLightsViewState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 337 · function

```
uint64 FMegaLightsViewState::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 337–345

```
339 Объявляет — uint64 Out = 0;
340 Обновляет Out операцией += с GBuffer.GetGPUSizeBytes(bLogSizes)
341 Обновляет Out операцией += с HairStrands.GetGPUSizeBytes(bLogSizes)
342 Обновляет Out операцией += с FrontLayerTranslucency.GetGPUSizeBytes(bLogSizes)
343 Обновляет Out операцией += с GetBufferGPUSizeBytes(PrevLightPower, bLogSizes)
344 Возвращает Out
```

<a id="sym-1542844"></a>

## FMegaLightsViewState::FResources::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 347 · function

```
uint64 FMegaLightsViewState::FResources::GetGPUSizeBytes(bool bLogSizes) const
```

Границы Ctags · строки 347–364

```
349 Возвращает GetRenderTargetGPUSizeBytes(DiffuseLightingHistory, bLogSizes) + GetRenderTargetGPUSizeBytes(SpecularLightingHistory, bLogSizes) + GetRenderTargetGPUSizeBytes(LightingMomentsHistory, bLogSizes) + GetRenderTargetGPUSizeBytes(NumFramesAccumulatedHistory, bLogSizes) + GetBufferGPUSizeBytes(VisibleLightHashHistory, bLogSizes) + GetBufferGPUSizeBytes(HiddenLightHashHistory, bLogSizes) + GetBufferGPUSizeBytes(VolumeVisibleLightHashHistory, bLogSizes) + GetBufferGPUSizeBytes(VolumeHiddenLightHashHistory, bLogSizes) + GetBufferGPUSizeBytes(TranslucencyVolume0VisibleLightHashHistory, bLogSizes) + GetBufferGPUSizeBytes(TranslucencyVolume1VisibleLightHashHistory, bLogSizes) + GetBufferGPUSizeBytes(TranslucencyVolume0HiddenLightHashHistory, bLogSizes) + GetBufferGPUSizeBytes(TranslucencyVolume1HiddenLightHashHistory, bLogSizes) + GetBufferGPUSizeBytes(FrozenLightData, bLogSizes) + GetBufferGPUSizeBytes(GeneralPurposeState, bLogSizes)
```

<a id="sym-1542845"></a>

## FStochasticLightingViewState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 366 · function

```
uint64 FStochasticLightingViewState::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 366–374

```
368 Возвращает GetRenderTargetGPUSizeBytes(SceneDepthHistory, bLogSizes) + GetRenderTargetGPUSizeBytes(SceneNormalHistory, bLogSizes) + GetRenderTargetGPUSizeBytes(SceneClosureHistory, bLogSizes) + GetRenderTargetGPUSizeBytes(FrontLayerTranslucencyDepthHistory, bLogSizes) + GetRenderTargetGPUSizeBytes(FrontLayerTranslucencyNormalHistory, bLogSizes)
```

<a id="sym-1542846"></a>

## FTranslucencyLightingViewState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 376 · function

```
uint64 FTranslucencyLightingViewState::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 376–390

```
378 Объявляет — uint64 TotalSize = 0;
380 Цикл — for (int32 Index = 0; Index < TVC_MAX; Index++)
382   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(HistoryAmbient[Index], bLogSizes)
383   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(HistoryDirectional[Index], bLogSizes)
385   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(HistoryMark[Index], bLogSizes)
386   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(HistorySpecularDirection[Index], bLogSizes)
389 Возвращает TotalSize
```

<a id="sym-1542847"></a>

## FPersistentGlobalDistanceFieldData::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 392 · function

```
uint64 FPersistentGlobalDistanceFieldData::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 392–407

```
394 Объявляет — uint64 TotalSize = GetBufferGPUSizeBytes(PageFreeListAllocatorBuffer, bLogSizes) + GetBufferGPUSizeBytes(PageFreeListBuffer, bLogSizes) + GetRenderTargetGPUSizeBytes(PageAtlasTexture, bLogSizes) + GetRenderTargetGPUSizeBytes(CoverageAtlasTexture, bLogSizes) + GetRenderTargetGPUSizeBytes(PageTableCombinedTexture, bLogSizes) + GetRenderTargetGPUSizeBytes(MipTexture, bLogSizes);
402 Цикл — for (int32 GDFIndex = 0; GDFIndex < UE_ARRAY_COUNT(PageTableLayerTextures); GDFIndex++)
404   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(PageTableLayerTextures[GDFIndex], bLogSizes)
406 Возвращает TotalSize
```

<a id="sym-1542848"></a>

## FVolumetricRenderTargetViewStateData::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 409 · function

```
uint64 FVolumetricRenderTargetViewStateData::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 409–420

```
411 Объявляет — uint64 TotalSize = 0;
412 Цикл — for (uint32 TargetIndex = 0; TargetIndex < kRenderTargetCount; TargetIndex++)
414   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(VolumetricReconstructRT[TargetIndex], bLogSizes)
415   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(VolumetricReconstructRTDepth[TargetIndex], bLogSizes)
417 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(VolumetricTracingRT, bLogSizes)
418 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(VolumetricTracingRTDepth, bLogSizes)
419 Возвращает TotalSize
```

<a id="sym-1542849"></a>

## FTemporalRenderTargetState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 422 · function

```
uint64 FTemporalRenderTargetState::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 422–430

```
424 Объявляет — uint64 TotalSize = 0;
425 Цикл — for (int32 TargetIndex = 0; TargetIndex < UE_ARRAY_COUNT(RenderTargets); TargetIndex++)
427   Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(RenderTargets[TargetIndex], bLogSizes)
429 Возвращает TotalSize
```

<a id="sym-1542850"></a>

## FGlintShadingLUTsStateData::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 432 · function

```
uint64 FGlintShadingLUTsStateData::GetGPUSizeBytes(bool bLogSizes) const
```

Возвращает результат GetTextureGPUSizeBytes с аргументами RHIGlintShadingLUTs, bLogSizes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает GetTextureGPUSizeBytes(RHIGlintShadingLUTs, bLogSizes)
```

<a id="sym-1542851"></a>

## FVirtualShadowMapArrayFrameData::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 437 · function

```
uint64 FVirtualShadowMapArrayFrameData::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 437–445

```
439 Возвращает ::GetGPUSizeBytes(PageTable, bLogSizes) + ::GetGPUSizeBytes(PageFlags, bLogSizes) + ::GetGPUSizeBytes(ProjectionData, bLogSizes) + ::GetGPUSizeBytes(UncachedPageRectBounds, bLogSizes) + ::GetGPUSizeBytes(AllocatedPageRectBounds, bLogSizes)
```

<a id="sym-1542852"></a>

## FVirtualShadowMapArrayCacheManager::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 447 · function

```
uint64 FVirtualShadowMapArrayCacheManager::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 447–456

```
449 Объявляет — uint64 TotalSize = PrevBuffers.GetGPUSizeBytes(bLogSizes);
450 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(PhysicalPagePool, bLogSizes)
451 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(HZBPhysicalPagePoolArray, bLogSizes)
452 Обновляет TotalSize операцией += с GetBufferGPUSizeBytes(PhysicalPageMetaData, bLogSizes)
453 Обновляет TotalSize операцией += с GetBufferGPUSizeBytes(AccumulatedStatsBuffer, bLogSizes)
454 Обновляет TotalSize операцией += с GetBufferReadbackGPUSizeBytes(GPUBufferReadback, bLogSizes)
455 Возвращает TotalSize
```

<a id="sym-1542853"></a>

## FSceneViewState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 458 · function

```
uint64 FSceneViewState::GetGPUSizeBytes(bool bLogSizes) const
```

AST · строки 458–523

```
460 Объявляет — uint64 TotalSize = 0;
470 Обновляет TotalSize операцией += с HZBOcclusionTests.GetGPUSizeBytes(bLogSizes)
471 Обновляет TotalSize операцией += с PersistentSkyAtmosphereData.GetGPUSizeBytes(bLogSizes)
472 Обновляет TotalSize операцией += с EyeAdaptationManager.GetGPUSizeBytes(bLogSizes)
473 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(CombinedLUTRenderTarget, bLogSizes)
474 Обновляет TotalSize операцией += с PrevFrameViewInfo.GetGPUSizeBytes(bLogSizes)
475 Обновляет TotalSize операцией += с LightShaftOcclusionHistory.GetGPUSizeBytes(bLogSizes)
476 Перебор — for (const TPair<FLightComponentId, TUniquePtr<FTemporalAAHistory>>& LightShaftBloomIt : LightShaftBloomHistoryRTs)
478   Если (LightShaftBloomIt.Value.IsValid())
480     Обновляет TotalSize операцией += с LightShaftBloomIt.Value->GetGPUSizeBytes(bLogSizes)
483 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(DistanceFieldAOHistoryRT, bLogSizes)
484 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(DistanceFieldIrradianceHistoryRT, bLogSizes)
485 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(SubsurfaceScatteringQualityHistoryRT, bLogSizes)
486 Обновляет TotalSize операцией += с Lumen.GetGPUSizeBytes(bLogSizes)
487 Обновляет TotalSize операцией += с MegaLights.GetGPUSizeBytes(bLogSizes)
488 Обновляет TotalSize операцией += с TranslucencyLighting.GetGPUSizeBytes(bLogSizes)
489 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(BloomFFTKernel.Spectral, bLogSizes)
490 Обновляет TotalSize операцией += с GetBufferGPUSizeBytes(BloomFFTKernel.ConstantsBuffer, bLogSizes)
491 Обновляет TotalSize операцией += с GetBufferGPUSizeBytes(FilmGrainCache.ConstantsBuffer, bLogSizes)
492 Ветка препроцессора — #if RHI_RAYTRACING
493   Обновляет TotalSize операцией += с GetBufferGPUSizeBytes(SkyLightVisibilityRaysBuffer, bLogSizes)
495 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(LightScatteringHistory, bLogSizes)
496 Обновляет TotalSize операцией += с GetRenderTargetGPUSizeBytes(PrevLightScatteringConservativeDepthTexture, bLogSizes)
497 Если (GlobalDistanceFieldData.IsValid())
499   Обновляет TotalSize операцией += с GlobalDistanceFieldData->GetGPUSizeBytes(bLogSizes)
501 Обновляет TotalSize операцией += с VolumetricCloudRenderTarget.GetGPUSizeBytes(bLogSizes)
502 Цикл — for (int32 LightIndex = 0; LightIndex < UE_ARRAY_COUNT(VolumetricCloudShadowRenderTarget); LightIndex++)
504   Обновляет TotalSize операцией += с VolumetricCloudShadowRenderTarget[LightIndex].GetGPUSizeBytes(bLogSizes)
506 Обновляет TotalSize операцией += с GetBufferGPUSizeBytes(HairStrandsViewStateData.VoxelFeedbackBuffer, bLogSizes)
507 Обновляет TotalSize операцией += с GetBufferGPUSizeBytes(ShaderPrintStateData.EntryBuffer, bLogSizes)
508 Обновляет TotalSize операцией += с GetBufferGPUSizeBytes(ShaderPrintStateData.StateBuffer, bLogSizes)
511 Если (Scene && bLumenSceneDataAdded)
513   Объявляет — FLumenSceneDataKey ByViewKey = { GetViewKey(), (uint32)INDEX_NONE };
514   Объявляет — FLumenSceneData** SceneData = Scene->PerViewOrGPULumenSceneData.Find(ByViewKey);
516   Если (SceneData)
518     Обновляет TotalSize операцией += с (*SceneData)->GetGPUSizeBytes(bLogSizes)
522 Возвращает TotalSize
```

<a id="sym-1542854"></a>

## FSceneViewState::AddLumenSceneData

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 525 · function

```
void FSceneViewState::AddLumenSceneData(FSceneInterface * InScene,float InSurfaceCacheResolution)
```

AST · строки 525–581

```
527 Вызывает check(InScene)
528 Если (!Scene)
530   Записывает в Scene значение (FScene*)InScene
533   Вызывает ENQUEUE_RENDER_COMMAND(SceneViewStateAdd)( [RenderScene = Scene, RenderViewState = this](FRHICommandListBase&) { RenderScene->ViewStates.Add(RenderViewState); })
540 Если (Scene == InScene && Scene->DefaultLumenSceneData)
543   Если (!bLumenSceneDataAdded)
545     Записывает в bLumenSceneDataAdded значение true
546     Записывает в LumenSurfaceCacheResolution значение InSurfaceCacheResolution
548     Объявляет — FLumenSceneData* SceneData = new FLumenSceneData(Scene->DefaultLumenSceneData->bTrackAllPrimitives);
549     Записывает в SceneData->bViewSpecific значение true
550     Записывает в SceneData->SurfaceCacheResolution значение FMath::Clamp(InSurfaceCacheResolution, 0.5f, 1.0f)
553     Вызывает ENQUEUE_RENDER_COMMAND(LinkLumenSceneData)( [this, SceneData](FRHICommandListBase&) { SceneData->CopyInitialData(*Scene->DefaultLumenSceneData); // Key shouldn't already exist in Scene, because the bLumenSceneDataAdded flag should only allow it to be added once. FLumenSceneDataKey ByViewKey = { GetViewKey(), (uint32)INDEX_NONE }; check(Scene->PerViewOrGPULumenSceneData.Find(ByViewKey) == nullptr); Scene->PerViewOrGPULumenSceneData.Emplace(ByViewKey, SceneData); })
565   Иначе
565     Если (LumenSurfaceCacheResolution != InSurfaceCacheResolution)
567       Записывает в LumenSurfaceCacheResolution значение InSurfaceCacheResolution
569       Вызывает ENQUEUE_RENDER_COMMAND(ChangeLumenSceneDataQuality)( [this, InSurfaceCacheResolution](FRHICommandListBase&) { FLumenSceneDataKey ByViewKey = { GetViewKey(), (uint32)INDEX_NONE }; FLumenSceneData** SceneData = Scene->PerViewOrGPULumenSceneData.Find(ByViewKey); check(SceneData); (*SceneData)->SurfaceCacheResolution = FMath::Clamp(InSurfaceCacheResolution, 0.5f, 1.0f); })
```

<a id="sym-1542855"></a>

## FSceneViewState::AddLumenSceneData::__anon6ae7d0a30102

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 535 · function

```
FSceneViewState::AddLumenSceneData::__anon6ae7d0a30102(FRHICommandListBase&)
```

Лямбда AST · строки 535–537

```
534 Захват лямбды — [RenderScene = Scene, RenderViewState = this]
536 Вызывает RenderScene->ViewStates.Add(RenderViewState)
```

<a id="sym-1542856"></a>

## FSceneViewState::AddLumenSceneData::__anon6ae7d0a30202

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 555 · function

```
FSceneViewState::AddLumenSceneData::__anon6ae7d0a30202(FRHICommandListBase&)
```

Лямбда AST · строки 555–563

```
554 Захват лямбды — [this, SceneData]
556 Вызывает SceneData->CopyInitialData(*Scene->DefaultLumenSceneData)
559 Объявляет — FLumenSceneDataKey ByViewKey = { GetViewKey(), (uint32)INDEX_NONE };
560 Вызывает check(Scene->PerViewOrGPULumenSceneData.Find(ByViewKey) == nullptr)
562 Вызывает Scene->PerViewOrGPULumenSceneData.Emplace(ByViewKey, SceneData)
```

<a id="sym-1542857"></a>

## FSceneViewState::AddLumenSceneData::__anon6ae7d0a30302

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 571 · function

```
FSceneViewState::AddLumenSceneData::__anon6ae7d0a30302(FRHICommandListBase&)
```

Лямбда AST · строки 571–578

```
570 Захват лямбды — [this, InSurfaceCacheResolution]
572 Объявляет — FLumenSceneDataKey ByViewKey = { GetViewKey(), (uint32)INDEX_NONE };
573 Объявляет — FLumenSceneData** SceneData = Scene->PerViewOrGPULumenSceneData.Find(ByViewKey);
575 Вызывает check(SceneData)
577 Записывает в (*SceneData)->SurfaceCacheResolution значение FMath::Clamp(InSurfaceCacheResolution, 0.5f, 1.0f)
```

<a id="sym-1542858"></a>

## FSceneViewState::RemoveLumenSceneData

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 583 · function

```
void FSceneViewState::RemoveLumenSceneData(FSceneInterface * InScene)
```

AST · строки 583–602

```
585 Вызывает check(InScene)
586 Если (Scene == InScene && bLumenSceneDataAdded)
588   Записывает в bLumenSceneDataAdded значение false
590   Вызывает ENQUEUE_RENDER_COMMAND(RemoveLumenSceneData)( [this](FRHICommandListBase&) { FLumenSceneDataKey ByViewKey = { GetViewKey(), (uint32)INDEX_NONE }; FLumenSceneData** SceneData = Scene->PerViewOrGPULumenSceneData.Find(ByViewKey); check(SceneData); delete* SceneData; Scene->PerViewOrGPULumenSceneData.Remove(ByViewKey); })
```

<a id="sym-1542859"></a>

## FSceneViewState::RemoveLumenSceneData::__anon6ae7d0a30402

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 592 · function

```
FSceneViewState::RemoveLumenSceneData::__anon6ae7d0a30402(FRHICommandListBase&)
```

Лямбда AST · строки 592–600

```
591 Захват лямбды — [this]
593 Объявляет — FLumenSceneDataKey ByViewKey = { GetViewKey(), (uint32)INDEX_NONE };
594 Объявляет — FLumenSceneData** SceneData = Scene->PerViewOrGPULumenSceneData.Find(ByViewKey);
596 Вызывает check(SceneData)
597 Операция — delete* SceneData
599 Вызывает Scene->PerViewOrGPULumenSceneData.Remove(ByViewKey)
```

<a id="sym-1542860"></a>

## FSceneViewState::HasLumenSceneData

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 604 · function

```
bool FSceneViewState::HasLumenSceneData() const
```

AST · строки 604–607

```
606 Возвращает bLumenSceneDataAdded
```

<a id="sym-1542861"></a>

## SystemMemoryBackupTextureSupported

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 609 · function

```
bool SystemMemoryBackupTextureSupported(const FRHITextureDesc & Desc)
```

AST · строки 609–614

```
613 Возвращает (Desc.Dimension == ETextureDimension::Texture2D || (Desc.Dimension == ETextureDimension::Texture2DArray && Desc.ArraySize == 1)) && Desc.NumMips == 1 && Desc.NumSamples == 1
```

<a id="sym-1542862"></a>

## SystemMemoryBackupTextureBegin

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 616 · function

```
void SystemMemoryBackupTextureBegin(FRHICommandListImmediate & RHICmdList,FSceneViewStateSystemMemoryMirror & SystemMemoryMirror,FSceneViewState & ViewState,TRefCountPtr<IPooledRenderTarget> & Texture)
```

AST · строки 616–676

```
618 Если (Texture.IsValid())
620   Объявляет — FRHITexture* TextureRHI = Texture->GetRHI();
622   Если (TextureRHI && SystemMemoryBackupTextureSupported(TextureRHI->GetDesc()))
624     Объявляет — int64 StructureOffset = (uint8*)&Texture - (uint8*)&ViewState;
625     Объявляет — TArray<FSceneViewStateSystemMemoryTexture>& TextureMirrorArray = SystemMemoryMirror.TextureMirrors.FindOrAdd(StructureOffset);
628     Объявляет — FRHITextureDesc Desc = TextureRHI->GetDesc();
629     Если (Desc.Format != PF_DepthStencil)
631       Обновляет Desc.Flags операцией |= с ETextureCreateFlags::Dynamic
634     Объявляет — int32 MatchingIndex;
635     Цикл — for (MatchingIndex = 0; MatchingIndex < TextureMirrorArray.Num(); MatchingIndex++)
637       Если (TextureMirrorArray[MatchingIndex].Desc == Desc)
639         Выходит из ближайшего цикла или switch — break;
643     Если (MatchingIndex == TextureMirrorArray.Num())
645       Объявляет — FSceneViewStateSystemMemoryTexture& TextureMirror = TextureMirrorArray.AddDefaulted_GetRef();
646       Записывает в TextureMirror.Desc значение Desc
647       Записывает в TextureMirror.DebugName значение Texture->GetDesc().DebugName
648       Записывает в TextureMirror.Readback значение MakeUnique<FRHIGPUTextureReadback>(TextureMirror.DebugName)
651     Объявляет — FSceneViewStateSystemMemoryTexture& TextureMirror = TextureMirrorArray[MatchingIndex];
653     Если (Desc.Format == PF_DepthStencil)
657       Объявляет — FRHITextureDesc TemporaryTextureDesc = TextureMirror.Desc;
658       Записывает в TemporaryTextureDesc.Flags значение ETextureCreateFlags::Dynamic
659       Записывает в TemporaryTextureDesc.Format значение PF_R32_FLOAT
661       Объявляет — TRefCountPtr<IPooledRenderTarget> TemporaryTexture;
662       Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, TemporaryTextureDesc, TemporaryTexture, TextureMirror.DebugName)
665       Вызывает SystemMemoryMirror.TemporaryTextures.Add(TemporaryTexture)
667       Вызывает RHICmdList.CopyTexture(Texture->GetRHI(), TemporaryTexture->GetRHI(), {})
668       Вызывает TextureMirror.Readback->EnqueueCopy(RHICmdList, TemporaryTexture->GetRHI(), FIntVector(0, 0, 0), 0, FIntVector(0, 0, 0))
670     Иначе
672       Вызывает TextureMirror.Readback->EnqueueCopy(RHICmdList, TextureRHI, FIntVector(0, 0, 0), 0, FIntVector(0, 0, 0))
```

<a id="sym-1542863"></a>

## SystemMemoryBackupTextureEnd

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 678 · function

```
void SystemMemoryBackupTextureEnd(FRHICommandListImmediate & RHICmdList,FSceneViewStateSystemMemoryMirror & SystemMemoryMirror,FSceneViewState & ViewState,TRefCountPtr<IPooledRenderTarget> & Texture)
```

AST · строки 678–731

```
680 Если (Texture.IsValid())
682   Объявляет — FRHITexture* TextureRHI = Texture->GetRHI();
684   Если (TextureRHI && SystemMemoryBackupTextureSupported(TextureRHI->GetDesc()))
686     Объявляет — int64 StructureOffset = (uint8*)&Texture - (uint8*)&ViewState;
687     Объявляет — TArray<FSceneViewStateSystemMemoryTexture>& TextureMirrorArray = SystemMemoryMirror.TextureMirrors.FindOrAdd(StructureOffset);
690     Объявляет — FRHITextureDesc Desc = TextureRHI->GetDesc();
691     Если (Desc.Format != PF_DepthStencil)
693       Обновляет Desc.Flags операцией |= с ETextureCreateFlags::Dynamic
696     Объявляет — int32 MatchingIndex;
697     Цикл — for (MatchingIndex = 0; MatchingIndex < TextureMirrorArray.Num(); MatchingIndex++)
699       Если (TextureMirrorArray[MatchingIndex].Desc == Desc)
701         Выходит из ближайшего цикла или switch — break;
704     Вызывает check(MatchingIndex < TextureMirrorArray.Num())
706     Объявляет — FSceneViewStateSystemMemoryTexture& TextureMirror = TextureMirrorArray[MatchingIndex];
707     Объявляет — int32 SrcPitchInPixels;
708     Объявляет — void* TextureBuffer = TextureMirror.Readback->Lock(SrcPitchInPixels);
711     Объявляет — EPixelFormat CopyFormat = Desc.Format == PF_DepthStencil ? PF_R32_FLOAT : Desc.Format;
712     Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[CopyFormat];
713     Объявляет — int32 DestPitchInPixels = (Desc.Extent.X + FormatInfo.BlockSizeX - 1) / FormatInfo.BlockSizeX * FormatInfo.BlockSizeX;
716     Объявляет — SIZE_T ImageSize = CalcTextureMipMapSize(DestPitchInPixels, Desc.Extent.Y, CopyFormat, 0);
717     Объявляет — TArray<uint8>& ImageBuffer = TextureMirror.Instances.FindOrAdd(ViewState.GetViewKey());
718     Вызывает ImageBuffer.SetNumUninitialized(ImageSize)
721     Объявляет — int32 SrcStrideInBytes = SrcPitchInPixels / FormatInfo.BlockSizeX * FormatInfo.BlockBytes;
722     Объявляет — int32 DestStrideInBytes = DestPitchInPixels / FormatInfo.BlockSizeX * FormatInfo.BlockBytes;
724     Вызывает CopyTextureData2D(TextureBuffer, ImageBuffer.GetData(), Desc.Extent.Y, CopyFormat, SrcStrideInBytes, DestStrideInBytes)
726     Вызывает TextureMirror.Readback->Unlock()
728     Записывает в Texture значение nullptr
```

<a id="sym-1542864"></a>

## SystemMemoryUpdateTexture

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 735 · function

```
void SystemMemoryUpdateTexture(FRHICommandListImmediate & RHICmdList,FRHITexture * TextureRHI,const FRHITextureDesc & Desc,const uint8 * CopySrc)
```

AST · строки 735–758

```
737 Объявляет — FIntPoint Extent = Desc.Extent;
738 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[Desc.Format];
741 Объявляет — uint32 SourcePitchInPixels = (Extent.X + FormatInfo.BlockSizeX - 1) / FormatInfo.BlockSizeX * FormatInfo.BlockSizeX;
742 Объявляет — uint32 WidthInBlocks = (Extent.X + FormatInfo.BlockSizeX - 1) / FormatInfo.BlockSizeX;
743 Объявляет — uint32 HeightInBlocks = (Extent.Y + FormatInfo.BlockSizeY - 1) / FormatInfo.BlockSizeY;
744 Объявляет — uint32 SourcePitchInBytes = SourcePitchInPixels / FormatInfo.BlockSizeX * FormatInfo.BlockBytes;
746 Объявляет — FRHILockTextureArgs LockArgs = FRHILockTextureArgs::Lock2D(TextureRHI, 0, EResourceLockMode::RLM_WriteOnly, false, false);
747 Объявляет — FRHILockTextureResult LockResult = RHICmdList.LockTexture(LockArgs);
749 Объявляет — uint8* CopyDst = (uint8*)LockResult.Data;
750 Цикл — for (uint32 BlockRow = 0; BlockRow < HeightInBlocks; BlockRow++)
752   Вызывает FMemory::Memcpy(CopyDst, CopySrc, WidthInBlocks * FormatInfo.BlockBytes)
753   Обновляет CopySrc операцией += с SourcePitchInBytes
754   Обновляет CopyDst операцией += с LockResult.Stride
757 Вызывает RHICmdList.UnlockTexture(LockArgs)
```

<a id="sym-1542865"></a>

## SystemMemoryRestoreTexture

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 760 · function

```
void SystemMemoryRestoreTexture(FRHICommandListImmediate & RHICmdList,FSceneViewStateSystemMemoryMirror & SystemMemoryMirror,FSceneViewState & ViewState,TRefCountPtr<IPooledRenderTarget> & Texture)
```

AST · строки 760–804

```
762 Объявляет — int64 StructureOffset = (uint8*)&Texture - (uint8*)&ViewState;
763 Объявляет — TArray<FSceneViewStateSystemMemoryTexture>* TextureMirrorArray = SystemMemoryMirror.TextureMirrors.Find(StructureOffset);
765 Если (TextureMirrorArray)
767   Объявляет — int32 MatchingIndex;
768   Цикл — for (MatchingIndex = 0; MatchingIndex < TextureMirrorArray->Num(); MatchingIndex++)
770     Если ((*TextureMirrorArray)[MatchingIndex].Instances.Contains(ViewState.GetViewKey()))
772       Выходит из ближайшего цикла или switch — break;
776   Если (MatchingIndex < TextureMirrorArray->Num())
778     Объявляет — const FRHITextureDesc& Desc = (*TextureMirrorArray)[MatchingIndex].Desc;
780     Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, Desc, Texture, (*TextureMirrorArray)[MatchingIndex].DebugName)
782     Объявляет — TArray<uint8>* ImageBuffer = (*TextureMirrorArray)[MatchingIndex].Instances.Find(ViewState.GetViewKey());
783     Вызывает check(ImageBuffer)
785     Если (Desc.Format == PF_DepthStencil)
788       Объявляет — FRHITextureDesc TemporaryTextureDesc = (*TextureMirrorArray)[MatchingIndex].Desc;
789       Записывает в TemporaryTextureDesc.Flags значение ETextureCreateFlags::Dynamic
790       Записывает в TemporaryTextureDesc.Format значение PF_R32_FLOAT
792       Объявляет — TRefCountPtr<IPooledRenderTarget> TemporaryTexture;
793       Вызывает GRenderTargetPool.FindFreeElement(RHICmdList, TemporaryTextureDesc, TemporaryTexture, (*TextureMirrorArray)[MatchingIndex].DebugName)
795       Вызывает SystemMemoryUpdateTexture(RHICmdList, TemporaryTexture->GetRHI(), TemporaryTextureDesc, ImageBuffer->GetData())
796       Вызывает RHICmdList.CopyTexture(TemporaryTexture->GetRHI(), Texture->GetRHI(), {})
798     Иначе
800       Вызывает SystemMemoryUpdateTexture(RHICmdList, Texture->GetRHI(), Desc, ImageBuffer->GetData())
```

<a id="sym-1542866"></a>

## SystemMemoryForEachTexture

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 806 · function

```
void SystemMemoryForEachTexture(FRHICommandListImmediate & RHICmdList,FSceneViewStateSystemMemoryMirror & SystemMemoryMirror,FSceneViewState & ViewState,void (* TextureFunction)(FRHICommandListImmediate &,FSceneViewStateSystemMemoryMirror &,FSceneViewState &,TRefCountPtr<IPooledRenderTarget> &))
```

AST · строки 806–858

```
809 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.PrevFrameViewInfo.DepthBuffer)
810 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.PrevFrameViewInfo.GBufferA)
811 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.PrevFrameViewInfo.GBufferB)
812 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.PrevFrameViewInfo.GBufferC)
813 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.PrevFrameViewInfo.DistortingDisplacementTexture)
814 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.PrevFrameViewInfo.CompressedDepthViewNormal)
815 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.PrevFrameViewInfo.CompressedOpaqueDepth)
816 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.PrevFrameViewInfo.CompressedOpaqueShadingModel)
817 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.PrevFrameViewInfo.ScreenSpaceRayTracingInput)
822 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ScreenProbeGatherState.DiffuseIndirectHistoryRT)
823 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ScreenProbeGatherState.BackfaceDiffuseIndirectHistoryRT)
824 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ScreenProbeGatherState.RoughSpecularIndirectHistoryRT)
825 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ScreenProbeGatherState.FastUpdateMode_NumFramesAccumulatedHistoryRT)
826 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ScreenProbeGatherState.ShortRangeAOHistoryRT)
827 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ScreenProbeGatherState.HistoryScreenProbeSceneDepth)
828 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ScreenProbeGatherState.HistoryScreenProbeTranslatedWorldPosition)
829 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ScreenProbeGatherState.ProbeHistoryScreenProbeRadiance)
830 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ScreenProbeGatherState.ImportanceSamplingHistoryScreenProbeRadiance)
832 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ReflectionState.SpecularAndSecondMomentHistory)
833 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.ReflectionState.NumFramesAccumulatedHistory)
835 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.TranslucentReflectionState.SpecularAndSecondMomentHistory)
836 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.TranslucentReflectionState.NumFramesAccumulatedHistory)
838 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.WaterReflectionState.SpecularAndSecondMomentHistory)
839 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.WaterReflectionState.NumFramesAccumulatedHistory)
841 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.RadianceCacheState.RadianceProbeAtlasTexture)
842 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.RadianceCacheState.SkyVisibilityProbeAtlasTexture)
843 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.RadianceCacheState.FinalRadianceAtlas)
844 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.RadianceCacheState.FinalSkyVisibilityAtlas)
845 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.RadianceCacheState.DepthProbeAtlasTexture)
847 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.TranslucencyVolumeRadianceCacheState.RadianceProbeAtlasTexture)
848 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.TranslucencyVolumeRadianceCacheState.SkyVisibilityProbeAtlasTexture)
849 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.TranslucencyVolumeRadianceCacheState.FinalRadianceAtlas)
850 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.TranslucencyVolumeRadianceCacheState.FinalSkyVisibilityAtlas)
851 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.Lumen.TranslucencyVolumeRadianceCacheState.DepthProbeAtlasTexture)
853 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.StochasticLighting.SceneDepthHistory)
854 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.StochasticLighting.SceneNormalHistory)
855 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.StochasticLighting.SceneClosureHistory)
857 Вызывает TextureFunction(RHICmdList, SystemMemoryMirror, ViewState, ViewState.BloomFFTKernel.Spectral)
```

<a id="sym-1542867"></a>

## FSceneViewState::SystemMemoryMirrorBackup

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 860 · function

```
void FSceneViewState::SystemMemoryMirrorBackup(FSceneViewStateSystemMemoryMirror * SystemMemoryMirror)
```

AST · строки 860–879

```
862 Вызывает ENQUEUE_RENDER_COMMAND(ViewStateSystemMemoryBackup)([&](FRHICommandListImmediate& RHICmdList) { { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, SystemMemoryBackup, "SystemMemoryBackup"); SystemMemoryForEachTexture(RHICmdList, *SystemMemoryMirror, *this, SystemMemoryBackupTextureBegin); } constexpr bool bFlushResources = true; RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources); // Clear out any temporary textures used to copy depth SystemMemoryMirror->TemporaryTextures.Reset(); SystemMemoryForEachTexture(RHICmdList, *SystemMemoryMirror, *this, SystemMemoryBackupTextureEnd); })
878 Вызывает FlushRenderingCommands()
```

<a id="sym-1542868"></a>

## FSceneViewState::SystemMemoryMirrorBackup::__anon6ae7d0a30502

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 863 · function

```
FSceneViewState::SystemMemoryMirrorBackup::__anon6ae7d0a30502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 863–876

```
862 Захват лямбды — [&]
865 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, SystemMemoryBackup, "SystemMemoryBackup")
866 Вызывает SystemMemoryForEachTexture(RHICmdList, *SystemMemoryMirror, *this, SystemMemoryBackupTextureBegin)
869 Объявляет — constexpr bool bFlushResources = true;
870 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle(bFlushResources)
873 Вызывает SystemMemoryMirror->TemporaryTextures.Reset()
875 Вызывает SystemMemoryForEachTexture(RHICmdList, *SystemMemoryMirror, *this, SystemMemoryBackupTextureEnd)
```

<a id="sym-1542869"></a>

## FSceneViewState::SystemMemoryMirrorRestore

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 881 · function

```
void FSceneViewState::SystemMemoryMirrorRestore(FSceneViewStateSystemMemoryMirror * SystemMemoryMirror)
```

AST · строки 881–890

```
883 Вызывает ENQUEUE_RENDER_COMMAND(ViewStateSystemMemoryRestore)([&](FRHICommandListImmediate& RHICmdList) { RHI_BREADCRUMB_EVENT_STAT(RHICmdList, SystemMemoryRestore, "SystemMemoryRestore"); SystemMemoryForEachTexture(RHICmdList, *SystemMemoryMirror, *this, SystemMemoryRestoreTexture); })
889 Вызывает FlushRenderingCommands()
```

<a id="sym-1542870"></a>

## FSceneViewState::SystemMemoryMirrorRestore::__anon6ae7d0a30602

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 884 · function

```
FSceneViewState::SystemMemoryMirrorRestore::__anon6ae7d0a30602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 884–887

```
883 Захват лямбды — [&]
885 Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, SystemMemoryRestore, "SystemMemoryRestore")
886 Вызывает SystemMemoryForEachTexture(RHICmdList, *SystemMemoryMirror, *this, SystemMemoryRestoreTexture)
```

<a id="sym-1542871"></a>

## FSceneViewState::AddReferencedObjects

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 892 · function

```
void FSceneViewState::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами MIDPool. Сам вызов записан как отдельная инструкция.

AST · строки 892–895

```
894 Вызывает Collector.AddReferencedObjects(MIDPool)
```

<a id="sym-1542872"></a>

## FSceneViewState::GetReusableMID

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 897 · function

```
UMaterialInstanceDynamic * FSceneViewState::GetReusableMID(class UMaterialInterface * InSource)
```

AST · строки 897–946

```
899 Вызывает check(IsInGameThread())
900 Вызывает check(InSource)
903 Объявляет — auto InputAsMID = Cast<UMaterialInstanceDynamic>(InSource);
906 Объявляет — UMaterialInterface* ParentOfTheNewMID = InputAsMID ? ToRawPtr(InputAsMID->Parent) : InSource;
909 Вызывает check(!ParentOfTheNewMID->IsA(UMaterialInstanceDynamic::StaticClass()))
911 Объявляет — UMaterialInstanceDynamic* NewMID = 0;
913 Если (MIDUsedCount < (uint32)MIDPool.Num())
915   Записывает в NewMID значение MIDPool[MIDUsedCount]
917   Если (NewMID->Parent != ParentOfTheNewMID)
922     Записывает в NewMID значение UMaterialInstanceDynamic::Create(ParentOfTheNewMID, 0)
923     Записывает в MIDPool[MIDUsedCount] значение NewMID
927   Вызывает NewMID->ClearParameterValues()
929 Иначе
931   Записывает в NewMID значение UMaterialInstanceDynamic::Create(ParentOfTheNewMID, 0)
932   Вызывает check(NewMID)
934   Вызывает MIDPool.Add(NewMID)
937 Если (InputAsMID)
940   Вызывает NewMID->CopyInterpParameters(InputAsMID)
943 Вызывает check(!FApp::CanEverRender() || NewMID->GetRenderProxy())
944 Операция — MIDUsedCount++
945 Возвращает NewMID
```

<a id="sym-1542873"></a>

## FSceneViewState::ClearMIDPool

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 948 · function

```
void FSceneViewState::ClearMIDPool(FStringView MidParentRootPath)
```

AST · строки 948–969

```
950 Вызывает check(IsInGameThread())
951 Если (MidParentRootPath.IsEmpty())
953   Вызывает MIDPool.Empty()
954   Завершает вызов без значения
957 Объявляет — FNameBuilder PackagePath;
958 Объявляет — const int32 RemoveNum = Algo::RemoveIf(MIDPool, [&PackagePath, MidParentRootPath](UMaterialInstanceDynamic* MID) -> bool { if (MID->Parent) { MID->Parent->GetPackage()->GetFName().ToString(PackagePath); return FStringView(PackagePath).StartsWith(MidParentRootPath); } return false; });
968 Вызывает MIDPool.SetNum(RemoveNum)
```

<a id="sym-1542874"></a>

## FSceneViewState::ClearMIDPool::__anon6ae7d0a30702

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 959 · function

```
bool FSceneViewState::ClearMIDPool::__anon6ae7d0a30702(UMaterialInstanceDynamic* MID)
```

Лямбда AST · строки 959–966

```
958 Захват лямбды — [&PackagePath, MidParentRootPath]
960 Если (MID->Parent)
962   Вызывает MID->Parent->GetPackage()->GetFName().ToString(PackagePath)
963   Возвращает FStringView(PackagePath).StartsWith(MidParentRootPath)
965 Возвращает false
```

<a id="sym-1542875"></a>

## FSceneViewState::ActivateFrozenViewMatrices

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 972 · function

```
void FSceneViewState::ActivateFrozenViewMatrices(FSceneView & SceneView)
```

AST · строки 972–982

```
974 Объявляет — auto* ViewState = static_cast<FSceneViewState*>(SceneView.State);
975 Если (ViewState->bIsFrozen)
977   Вызывает check(ViewState->bIsFrozenViewMatricesCached)
979   Вызывает Swap(SceneView.ViewMatrices, ViewState->CachedViewMatrices)
980   Записывает в ViewState->bIsFrozenViewMatricesCached значение false
```

<a id="sym-1542876"></a>

## FSceneViewState::RestoreUnfrozenViewMatrices

Source/Runtime/Renderer/Private/SceneViewState.cpp, строка 984 · function

```
void FSceneViewState::RestoreUnfrozenViewMatrices(FSceneView & SceneView)
```

AST · строки 984–994

```
986 Объявляет — auto* ViewState = static_cast<FSceneViewState*>(SceneView.State);
987 Если (ViewState->bIsFrozen)
989   Вызывает check(!ViewState->bIsFrozenViewMatricesCached)
991   Вызывает Swap(SceneView.ViewMatrices, ViewState->CachedViewMatrices)
992   Записывает в ViewState->bIsFrozenViewMatricesCached значение true
```

<a id="sym-1542877"></a>

## FSceneViewState::FProjectedShadowKey::operator ==

Source/Runtime/Renderer/Private/SceneViewState.h, строка 67 · function

```
bool FSceneViewState::FProjectedShadowKey::operator ==(const FProjectedShadowKey & Other) const
```

AST · строки 67–73

```
69 Возвращает ((PrimitiveId == Other.PrimitiveId) && (LightComponentId == Other.LightComponentId) && (ShadowSplitIndex == Other.ShadowSplitIndex) && (bTranslucentShadow == Other.bTranslucentShadow))
```

<a id="sym-1542878"></a>

## FSceneViewState::FProjectedShadowKey::FProjectedShadowKey

Source/Runtime/Renderer/Private/SceneViewState.h, строка 75 · prototype

```
FSceneViewState::FProjectedShadowKey::FProjectedShadowKey(const FProjectedShadowInfo & ProjectedShadowInfo)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544068)

<a id="sym-1542879"></a>

## FSceneViewState::FProjectedShadowKey::FProjectedShadowKey

Source/Runtime/Renderer/Private/SceneViewState.h, строка 77 · function

```
FSceneViewState::FProjectedShadowKey::FProjectedShadowKey(FPrimitiveComponentId InPrimitiveId,const FLightComponentId & InLightComponentId,int32 InSplitIndex,bool bInTranslucentShadow)
```

AST · строки 77–83

```
78 Инициализирует — : PrimitiveId(InPrimitiveId) , LightComponentId(InLightComponentId) , ShadowSplitIndex(InSplitIndex) , bTranslucentShadow(bInTranslucentShadow)
82 Пустое тело функции.
```

<a id="sym-1542880"></a>

## FSceneViewState::GetTypeHash

Source/Runtime/Renderer/Private/SceneViewState.h, строка 85 · function

```
uint32 FSceneViewState::GetTypeHash(const FSceneViewState::FProjectedShadowKey & Key)
```

AST · строки 85–88

```
87 Возвращает HashCombineFast(GetTypeHash(Key.LightComponentId), GetTypeHash(Key.PrimitiveId))
```

<a id="sym-1542881"></a>

## FSceneViewState::FEyeAdaptationManager::FEyeAdaptationManager

Source/Runtime/Renderer/Private/SceneViewState.h, строка 182 · prototype

```
FSceneViewState::FEyeAdaptationManager::FEyeAdaptationManager()
```

[Разбор связанной реализации](symbols-1539.md#sym-1538025)

<a id="sym-1542882"></a>

## FSceneViewState::FEyeAdaptationManager::SafeRelease

Source/Runtime/Renderer/Private/SceneViewState.h, строка 184 · prototype

```
void FSceneViewState::FEyeAdaptationManager::SafeRelease()
```

[Разбор связанной реализации](symbols-1539.md#sym-1538026)

<a id="sym-1542883"></a>

## FSceneViewState::FEyeAdaptationManager::GetLastExposure

Source/Runtime/Renderer/Private/SceneViewState.h, строка 187 · function

```
float FSceneViewState::FEyeAdaptationManager::GetLastExposure() const
```

AST · строки 187–187

```
187 Возвращает LastExposure
```

<a id="sym-1542884"></a>

## FSceneViewState::FEyeAdaptationManager::GetLastAverageLocalExposure

Source/Runtime/Renderer/Private/SceneViewState.h, строка 190 · function

```
float FSceneViewState::FEyeAdaptationManager::GetLastAverageLocalExposure() const
```

AST · строки 190–190

```
190 Возвращает LastAverageLocalExposure
```

<a id="sym-1542885"></a>

## FSceneViewState::FEyeAdaptationManager::GetLastAverageSceneLuminance

Source/Runtime/Renderer/Private/SceneViewState.h, строка 193 · function

```
float FSceneViewState::FEyeAdaptationManager::GetLastAverageSceneLuminance() const
```

AST · строки 193–193

```
193 Возвращает LastAverageSceneLuminance
```

<a id="sym-1542886"></a>

## FSceneViewState::FEyeAdaptationManager::GetCurrentBuffer

Source/Runtime/Renderer/Private/SceneViewState.h, строка 195 · function

```
const TRefCountPtr<FRDGPooledBuffer> & FSceneViewState::FEyeAdaptationManager::GetCurrentBuffer() const
```

Возвращает результат GetBuffer с аргументами CurrentBufferIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 195–198

```
197 Возвращает GetBuffer(CurrentBufferIndex)
```

<a id="sym-1542887"></a>

## FSceneViewState::FEyeAdaptationManager::GetCurrentBuffer

Source/Runtime/Renderer/Private/SceneViewState.h, строка 200 · function

```
const TRefCountPtr<FRDGPooledBuffer> & FSceneViewState::FEyeAdaptationManager::GetCurrentBuffer(FRDGBuilder & GraphBuilder)
```

Возвращает результат GetOrCreateBuffer с аргументами GraphBuilder, CurrentBufferIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200–203

```
202 Возвращает GetOrCreateBuffer(GraphBuilder, CurrentBufferIndex)
```

<a id="sym-1542888"></a>

## FSceneViewState::FEyeAdaptationManager::SwapBuffers

Source/Runtime/Renderer/Private/SceneViewState.h, строка 205 · prototype

```
void FSceneViewState::FEyeAdaptationManager::SwapBuffers()
```

[Разбор связанной реализации](symbols-1539.md#sym-1538030)

<a id="sym-1542889"></a>

## FSceneViewState::FEyeAdaptationManager::UpdateLastExposureFromBuffer

Source/Runtime/Renderer/Private/SceneViewState.h, строка 206 · prototype

```
void FSceneViewState::FEyeAdaptationManager::UpdateLastExposureFromBuffer()
```

[Разбор связанной реализации](symbols-1539.md#sym-1538031)

<a id="sym-1542890"></a>

## FSceneViewState::FEyeAdaptationManager::EnqueueExposureBufferReadback

Source/Runtime/Renderer/Private/SceneViewState.h, строка 207 · prototype

```
void FSceneViewState::FEyeAdaptationManager::EnqueueExposureBufferReadback(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538032)

<a id="sym-1542891"></a>

## FSceneViewState::FEyeAdaptationManager::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.h, строка 209 · prototype

```
uint64 FSceneViewState::FEyeAdaptationManager::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542832)

<a id="sym-1542892"></a>

## FSceneViewState::FEyeAdaptationManager::GetBuffer

Source/Runtime/Renderer/Private/SceneViewState.h, строка 212 · prototype

```
const TRefCountPtr<FRDGPooledBuffer> & FSceneViewState::FEyeAdaptationManager::GetBuffer(uint32 BufferIndex) const
```

[Разбор связанной реализации](symbols-1539.md#sym-1538027)

<a id="sym-1542893"></a>

## FSceneViewState::FEyeAdaptationManager::GetOrCreateBuffer

Source/Runtime/Renderer/Private/SceneViewState.h, строка 213 · prototype

```
const TRefCountPtr<FRDGPooledBuffer> & FSceneViewState::FEyeAdaptationManager::GetOrCreateBuffer(FRDGBuilder & GraphBuilder,uint32 BufferIndex)
```

[Разбор связанной реализации](symbols-1539.md#sym-1538028)

<a id="sym-1542894"></a>

## FSceneViewState::FEyeAdaptationManager::GetLatestReadbackBuffer

Source/Runtime/Renderer/Private/SceneViewState.h, строка 215 · prototype

```
FRHIGPUBufferReadback * FSceneViewState::FEyeAdaptationManager::GetLatestReadbackBuffer()
```

[Разбор связанной реализации](symbols-1539.md#sym-1538029)

<a id="sym-1542895"></a>

## FSceneViewState::__anonb37675080208::SafeRelease

Source/Runtime/Renderer/Private/SceneViewState.h, строка 341 · function

```
void FSceneViewState::__anonb37675080208::SafeRelease()
```

AST · строки 341–346

```
343 Записывает в PhysicalRHI значение nullptr
344 Вызывает Spectral.SafeRelease()
345 Вызывает ConstantsBuffer.SafeRelease()
```

<a id="sym-1542896"></a>

## FSceneViewState::__anonb37675080308::SafeRelease

Source/Runtime/Renderer/Private/SceneViewState.h, строка 372 · function

```
void FSceneViewState::__anonb37675080308::SafeRelease()
```

AST · строки 372–376

```
374 Записывает в TextureRHI значение nullptr
375 Вызывает ConstantsBuffer.SafeRelease()
```

<a id="sym-1542897"></a>

## FSceneViewState::PathTracingInvalidate

Source/Runtime/Renderer/Private/SceneViewState.h, строка 394 · prototype

```
void FSceneViewState::PathTracingInvalidate(bool InvalidateAnimationStates=true)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537387)

Комментарий исходника

```
Invalidates cached results related to the path tracer so accumulated rendering can start over
```

<a id="sym-1542898"></a>

## FSceneViewState::GetPathTracingSampleIndex

Source/Runtime/Renderer/Private/SceneViewState.h, строка 395 · prototype

```
uint32 FSceneViewState::GetPathTracingSampleIndex() const
```

[Разбор связанной реализации](symbols-1538.md#sym-1537388)

<a id="sym-1542899"></a>

## FSceneViewState::GetPathTracingSampleCount

Source/Runtime/Renderer/Private/SceneViewState.h, строка 396 · prototype

```
uint32 FSceneViewState::GetPathTracingSampleCount() const
```

[Разбор связанной реализации](symbols-1538.md#sym-1537389)

<a id="sym-1542900"></a>

## FSceneViewState::SetLandscapeRayTracingStates

Source/Runtime/Renderer/Private/SceneViewState.h, строка 409 · function

```
void FSceneViewState::SetLandscapeRayTracingStates(TPimplPtr<FLandscapeRayTracingStateList> && InLandscapeRayTracingStates)
```

AST · строки 409–409

```
409 Записывает в LandscapeRayTracingStates значение MoveTemp(InLandscapeRayTracingStates)
```

<a id="sym-1542901"></a>

## FSceneViewState::GetLandscapeRayTracingStates

Source/Runtime/Renderer/Private/SceneViewState.h, строка 410 · function

```
FLandscapeRayTracingStateList * FSceneViewState::GetLandscapeRayTracingStates() const
```

Возвращает результат LandscapeRayTracingStates.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–410

```
410 Возвращает LandscapeRayTracingStates.Get()
```

<a id="sym-1542902"></a>

## FSceneViewState::GetVolumetricCloudTexture

Source/Runtime/Renderer/Private/SceneViewState.h, строка 441 · function

```
FRDGTextureRef FSceneViewState::GetVolumetricCloudTexture(FRDGBuilder & GraphBuilder)
```

Возвращает результат VolumetricCloudRenderTarget.GetDstVolumetricReconstructRT с аргументами GraphBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает VolumetricCloudRenderTarget.GetDstVolumetricReconstructRT(GraphBuilder)
```

<a id="sym-1542903"></a>

## FSceneViewState::GetVolumetricCloudTextureUVScale

Source/Runtime/Renderer/Private/SceneViewState.h, строка 446 · function

```
FVector2f FSceneViewState::GetVolumetricCloudTextureUVScale() const
```

Возвращает результат VolumetricCloudRenderTarget.GetDstVolumetricReconstructUVScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает VolumetricCloudRenderTarget.GetDstVolumetricReconstructUVScale()
```

<a id="sym-1542904"></a>

## FSceneViewState::GetVolumetricCloudTextureUVMax

Source/Runtime/Renderer/Private/SceneViewState.h, строка 451 · function

```
FVector2f FSceneViewState::GetVolumetricCloudTextureUVMax() const
```

Возвращает результат VolumetricCloudRenderTarget.GetDstVolumetricReconstructUVMax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает VolumetricCloudRenderTarget.GetDstVolumetricReconstructUVMax()
```

<a id="sym-1542905"></a>

## FSceneViewState::GetCurrentTemporalAASampleIndex

Source/Runtime/Renderer/Private/SceneViewState.h, строка 464 · function

```
uint32 FSceneViewState::GetCurrentTemporalAASampleIndex() const
```

AST · строки 464–467

```
466 Возвращает TemporalAASampleIndex
```

<a id="sym-1542906"></a>

## FSceneViewState::GetFrameIndex

Source/Runtime/Renderer/Private/SceneViewState.h, строка 470 · function

```
uint32 FSceneViewState::GetFrameIndex(uint32 Pow2Modulus) const
```

AST · строки 470–474

```
472 Вызывает check(FMath::IsPowerOfTwo(Pow2Modulus))
473 Возвращает FrameIndex & (Pow2Modulus - 1)
```

<a id="sym-1542907"></a>

## FSceneViewState::GetFrameIndex

Source/Runtime/Renderer/Private/SceneViewState.h, строка 477 · function

```
uint32 FSceneViewState::GetFrameIndex() const
```

AST · строки 477–480

```
479 Возвращает FrameIndex
```

<a id="sym-1542908"></a>

## FSceneViewState::GetOutputFrameIndex

Source/Runtime/Renderer/Private/SceneViewState.h, строка 483 · function

```
uint32 FSceneViewState::GetOutputFrameIndex(uint32 Pow2Modulus) const
```

AST · строки 483–487

```
485 Вызывает check(FMath::IsPowerOfTwo(Pow2Modulus))
486 Возвращает OutputFrameIndex & (Pow2Modulus - 1)
```

<a id="sym-1542909"></a>

## FSceneViewState::GetOutputFrameIndex

Source/Runtime/Renderer/Private/SceneViewState.h, строка 490 · function

```
uint32 FSceneViewState::GetOutputFrameIndex() const
```

AST · строки 490–493

```
492 Возвращает OutputFrameIndex
```

<a id="sym-1542910"></a>

## FSceneViewState::ResetViewState

Source/Runtime/Renderer/Private/SceneViewState.h, строка 496 · function

```
void FSceneViewState::ResetViewState()
```

AST · строки 496–507

```
498 Записывает в TemporalAASampleIndex значение 0
499 Записывает в FrameIndex значение 0
500 Записывает в OutputFrameIndex значение 0
501 Записывает в DistanceFieldTemporalSampleIndex значение 0
502 Записывает в PreExposure значение 1.f
504 Вызывает ResetVolumetricFogState()
506 Вызывает ReleaseRHI()
```

<a id="sym-1542911"></a>

## FSceneViewState::SetupDistanceFieldTemporalOffset

Source/Runtime/Renderer/Private/SceneViewState.h, строка 509 · function

```
void FSceneViewState::SetupDistanceFieldTemporalOffset(const FSceneViewFamily & Family)
```

AST · строки 509–520

```
511 Если (!Family.bWorldIsPaused)
513   Операция — DistanceFieldTemporalSampleIndex++
516 Если (DistanceFieldTemporalSampleIndex >= 4)
518   Записывает в DistanceFieldTemporalSampleIndex значение 0
```

<a id="sym-1542912"></a>

## FSceneViewState::GetDistanceFieldTemporalSampleIndex

Source/Runtime/Renderer/Private/SceneViewState.h, строка 522 · function

```
uint32 FSceneViewState::GetDistanceFieldTemporalSampleIndex() const
```

AST · строки 522–525

```
524 Возвращает DistanceFieldTemporalSampleIndex
```

<a id="sym-1542913"></a>

## FSceneViewState::ResetVolumetricFogState

Source/Runtime/Renderer/Private/SceneViewState.h, строка 527 · prototype

```
void FSceneViewState::ResetVolumetricFogState()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540415)

<a id="sym-1542914"></a>

## FSceneViewState::FSceneViewState

Source/Runtime/Renderer/Private/SceneViewState.h, строка 530 · prototype

```
FSceneViewState::FSceneViewState(ERHIFeatureLevel::Type FeatureLevel,FSceneViewState * ShareOriginTarget)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540416)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1542915"></a>

## FSceneViewState::~FSceneViewState

Source/Runtime/Renderer/Private/SceneViewState.h, строка 534 · prototype

```
FSceneViewState::~FSceneViewState()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540418)

Комментарий исходника

```
May only be called via Destroy (ensuring it happens on the RT)
```

<a id="sym-1542916"></a>

## FSceneViewState::UpdateLastRenderTime

Source/Runtime/Renderer/Private/SceneViewState.h, строка 538 · function

```
void FSceneViewState::UpdateLastRenderTime(const FSceneViewFamily & Family)
```

AST · строки 538–541

```
540 Записывает в LastRenderTime значение Family.Time.GetRealTimeSeconds()
```

<a id="sym-1542917"></a>

## FSceneViewState::TrimHistoryRenderTargets

Source/Runtime/Renderer/Private/SceneViewState.h, строка 544 · prototype

```
void FSceneViewState::TrimHistoryRenderTargets(const FScene * InScene)
```

[Разбор связанной реализации](symbols-1533.md#sym-1532756)

Комментарий исходника

```
InScene is passed in, as the Scene pointer in the class itself may be null, if it was allocated without a scene.
```

<a id="sym-1542918"></a>

## FSceneViewState::UpdateMotionBlurTimeScale

Source/Runtime/Renderer/Private/SceneViewState.h, строка 550 · prototype

```
void FSceneViewState::UpdateMotionBlurTimeScale(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543104)

Комментарий исходника

```
Calculates and stores the scale factor to apply to motion vectors based on the current game
time and view post process settings.
```

<a id="sym-1542919"></a>

## FSceneViewState::UpdateTemporalLODTransition

Source/Runtime/Renderer/Private/SceneViewState.h, строка 555 · function

```
void FSceneViewState::UpdateTemporalLODTransition(const FViewInfo & View)
```

AST · строки 555–565

```
557 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
558   Если (bIsFrozen)
560     Завершает вызов без значения
564 Вызывает TemporalLODState.UpdateTemporalLODTransition(View, LastRenderTime)
```

<a id="sym-1542920"></a>

## FSceneViewState::ResolvePrecomputedVisibilityData

Source/Runtime/Renderer/Private/SceneViewState.h, строка 573 · prototype

```
const uint8 * FSceneViewState::ResolvePrecomputedVisibilityData(FViewInfo & View,const FScene * InScene)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541410)

Комментарий исходника

```
Returns an array of visibility data for the given view, or NULL if none exists. 
The data bits are indexed by VisibilityId of each primitive in the scene.
This method decompresses data if necessary and caches it based on the bucket and chunk index in the view state.
InScene is passed in, as the Scene pointer in the class itself may be null, if it was allocated without a scene.
```

<a id="sym-1542921"></a>

## FSceneViewState::TrimOcclusionHistory

Source/Runtime/Renderer/Private/SceneViewState.h, строка 582 · prototype

```
void FSceneViewState::TrimOcclusionHistory(float CurrentTime,float MinHistoryTime,float MinQueryTime,int32 FrameNumber)
```

[Разбор связанной реализации](symbols-1542.md#sym-1541411)

Комментарий исходника

```
Cleans out old entries from the primitive occlusion history, and resets unused pending occlusion queries.
@param MinHistoryTime - The occlusion history for any primitives which have been visible and unoccluded since
						this time will be kept.  The occlusion history for any primitives which haven't been
						visible and unoccluded since this time will be discarded.
@param MinQueryTime - The pending occlusion queries older than this will be discarded.
```

<a id="sym-1542922"></a>

## FSceneViewState::UpdateRoundRobin

Source/Runtime/Renderer/Private/SceneViewState.h, строка 584 · function

```
void FSceneViewState::UpdateRoundRobin(const bool bUseRoundRobin)
```

Выполняет присваивание bRoundRobinOcclusionEnabled из bUseRoundRobin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 584–587

```
586 Записывает в bRoundRobinOcclusionEnabled значение bUseRoundRobin
```

<a id="sym-1542923"></a>

## FSceneViewState::IsRoundRobinEnabled

Source/Runtime/Renderer/Private/SceneViewState.h, строка 589 · function

```
bool FSceneViewState::IsRoundRobinEnabled() const
```

AST · строки 589–592

```
591 Возвращает bRoundRobinOcclusionEnabled
```

<a id="sym-1542924"></a>

## FSceneViewState::IsShadowOccluded

Source/Runtime/Renderer/Private/SceneViewState.h, строка 599 · prototype

```
bool FSceneViewState::IsShadowOccluded(FSceneViewState::FProjectedShadowKey ShadowKey,int32 NumBufferedFrames) const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541412)

Комментарий исходника

```
Checks whether a shadow is occluded this frame.
@param Primitive - The shadow subject.
@param Light - The shadow source.
```

<a id="sym-1542925"></a>

## FSceneViewState::GetCurrentEyeAdaptationBuffer

Source/Runtime/Renderer/Private/SceneViewState.h, строка 601 · function

```
FRDGPooledBuffer * FSceneViewState::GetCurrentEyeAdaptationBuffer() const
```

AST · строки 601–606

```
603 Объявляет — FRDGPooledBuffer* Buffer = EyeAdaptationManager.GetCurrentBuffer().GetReference();
604 Вызывает check(bValidEyeAdaptationBuffer && Buffer)
605 Возвращает Buffer
```

<a id="sym-1542926"></a>

## FSceneViewState::GetCurrentEyeAdaptationBuffer

Source/Runtime/Renderer/Private/SceneViewState.h, строка 608 · function

```
FRDGPooledBuffer * FSceneViewState::GetCurrentEyeAdaptationBuffer(FRDGBuilder & GraphBuilder)
```

AST · строки 608–612

```
610 Записывает в bValidEyeAdaptationBuffer значение true
611 Возвращает EyeAdaptationManager.GetCurrentBuffer(GraphBuilder).GetReference()
```

<a id="sym-1542927"></a>

## FSceneViewState::SwapEyeAdaptationBuffers

Source/Runtime/Renderer/Private/SceneViewState.h, строка 614 · function

```
void FSceneViewState::SwapEyeAdaptationBuffers()
```

Передаёт управление EyeAdaptationManager.SwapBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 614–617

```
616 Вызывает EyeAdaptationManager.SwapBuffers()
```

<a id="sym-1542928"></a>

## FSceneViewState::UpdateEyeAdaptationLastExposureFromBuffer

Source/Runtime/Renderer/Private/SceneViewState.h, строка 619 · function

```
void FSceneViewState::UpdateEyeAdaptationLastExposureFromBuffer()
```

AST · строки 619–625

```
621 Если (bUpdateLastExposure && bValidEyeAdaptationBuffer)
623   Вызывает EyeAdaptationManager.UpdateLastExposureFromBuffer()
```

<a id="sym-1542929"></a>

## FSceneViewState::EnqueueEyeAdaptationExposureBufferReadback

Source/Runtime/Renderer/Private/SceneViewState.h, строка 627 · function

```
void FSceneViewState::EnqueueEyeAdaptationExposureBufferReadback(FRDGBuilder & GraphBuilder)
```

AST · строки 627–633

```
629 Если (bUpdateLastExposure && bValidEyeAdaptationBuffer)
631   Вызывает EyeAdaptationManager.EnqueueExposureBufferReadback(GraphBuilder)
```

<a id="sym-1542930"></a>

## FSceneViewState::GetLastEyeAdaptationExposure

Source/Runtime/Renderer/Private/SceneViewState.h, строка 635 · function

```
float FSceneViewState::GetLastEyeAdaptationExposure() const
```

Возвращает результат EyeAdaptationManager.GetLastExposure без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает EyeAdaptationManager.GetLastExposure()
```

<a id="sym-1542931"></a>

## FSceneViewState::GetLastAverageLocalExposure

Source/Runtime/Renderer/Private/SceneViewState.h, строка 640 · function

```
float FSceneViewState::GetLastAverageLocalExposure() const
```

Возвращает результат EyeAdaptationManager.GetLastAverageLocalExposure без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–643

```
642 Возвращает EyeAdaptationManager.GetLastAverageLocalExposure()
```

<a id="sym-1542932"></a>

## FSceneViewState::GetLastAverageSceneLuminance

Source/Runtime/Renderer/Private/SceneViewState.h, строка 645 · function

```
float FSceneViewState::GetLastAverageSceneLuminance() const
```

Возвращает результат EyeAdaptationManager.GetLastAverageSceneLuminance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает EyeAdaptationManager.GetLastAverageSceneLuminance()
```

<a id="sym-1542933"></a>

## FSceneViewState::GetExposureCompensationCurveLUT

Source/Runtime/Renderer/Private/SceneViewState.h, строка 650 · function

```
FRHITexture * FSceneViewState::GetExposureCompensationCurveLUT() const
```

AST · строки 650–653

```
652 Возвращает ExposureCompensationCurveLUT.Texture
```

<a id="sym-1542934"></a>

## FSceneViewState::SetExposureCompensationCurve

Source/Runtime/Renderer/Private/SceneViewState.h, строка 655 · prototype

```
void FSceneViewState::SetExposureCompensationCurve(UCurveFloat * NewCurve)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537998)

<a id="sym-1542935"></a>

## FSceneViewState::UpdateExposureCompensationCurveLUT

Source/Runtime/Renderer/Private/SceneViewState.h, строка 657 · prototype

```
void FSceneViewState::UpdateExposureCompensationCurveLUT(FRHICommandList & RHICmdList,UCurveFloat * Curve)
```

[Разбор связанной реализации](symbols-1538.md#sym-1538000)

<a id="sym-1542936"></a>

## FSceneViewState::HasValidTonemappingLUT

Source/Runtime/Renderer/Private/SceneViewState.h, строка 659 · function

```
bool FSceneViewState::HasValidTonemappingLUT() const
```

AST · строки 659–662

```
661 Возвращает bValidTonemappingLUT
```

<a id="sym-1542937"></a>

## FSceneViewState::SetValidTonemappingLUT

Source/Runtime/Renderer/Private/SceneViewState.h, строка 664 · function

```
void FSceneViewState::SetValidTonemappingLUT(bool bValid=true)
```

Выполняет присваивание bValidTonemappingLUT из bValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 664–667

```
666 Записывает в bValidTonemappingLUT значение bValid
```

<a id="sym-1542938"></a>

## FSceneViewState::CreateLUTRenderTarget

Source/Runtime/Renderer/Private/SceneViewState.h, строка 669 · prototype

```
FPooledRenderTargetDesc FSceneViewState::CreateLUTRenderTarget(const int32 LUTSize,const bool bNeedFloatOutput,const TCHAR * const DebugName)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537850)

<a id="sym-1542939"></a>

## FSceneViewState::GetTonemappingLUT

Source/Runtime/Renderer/Private/SceneViewState.h, строка 672 · prototype

```
IPooledRenderTarget * FSceneViewState::GetTonemappingLUT(FRHICommandList & RHICmdList,const int32 LUTSize,const bool bNeedFloatOutput)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537851)

Комментарий исходника

```
Returns a reference to the render target used for the LUT. Allocated on the first request.
```

<a id="sym-1542940"></a>

## FSceneViewState::GetInnerTonemappingLUT

Source/Runtime/Renderer/Private/SceneViewState.h, строка 675 · prototype

```
IPooledRenderTarget * FSceneViewState::GetInnerTonemappingLUT(FRHICommandList & RHICmdList,const int32 LUTSize,const bool bNeedFloatOutput)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537852)

Комментарий исходника

```
Returns a reference to the render target used for the inner LUT. Allocated on the first request.
```

<a id="sym-1542941"></a>

## FSceneViewState::GetTonemappingLUT

Source/Runtime/Renderer/Private/SceneViewState.h, строка 677 · function

```
IPooledRenderTarget * FSceneViewState::GetTonemappingLUT() const
```

Возвращает результат CombinedLUTRenderTarget.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает CombinedLUTRenderTarget.GetReference()
```

<a id="sym-1542942"></a>

## FSceneViewState::ClearInnerTonemappingLUT

Source/Runtime/Renderer/Private/SceneViewState.h, строка 682 · function

```
void FSceneViewState::ClearInnerTonemappingLUT()
```

Передаёт управление InnerLUTRenderTarget.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 682–685

```
684 Вызывает InnerLUTRenderTarget.SafeRelease()
```

<a id="sym-1542943"></a>

## FSceneViewState::GetSubstrateViewDebugData

Source/Runtime/Renderer/Private/SceneViewState.h, строка 687 · function

```
FSubstrateViewDebugData & FSceneViewState::GetSubstrateViewDebugData()
```

Границы Ctags · строки 687–690

```
689 Возвращает SubstrateViewDebugData
```

<a id="sym-1542944"></a>

## FSceneViewState::InitRHI

Source/Runtime/Renderer/Private/SceneViewState.h, строка 693 · function

```
void FSceneViewState::InitRHI(FRHICommandListBase & RHICmdList)
```

Передаёт управление HZBOcclusionTests.InitRHI с аргументами RHICmdList. Сам вызов записан как отдельная инструкция.

AST · строки 693–696

```
695 Вызывает HZBOcclusionTests.InitRHI(RHICmdList)
```

<a id="sym-1542945"></a>

## FSceneViewState::ReleaseRHI

Source/Runtime/Renderer/Private/SceneViewState.h, строка 698 · prototype

```
void FSceneViewState::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540419)

<a id="sym-1542946"></a>

## FSceneViewState::Destroy

Source/Runtime/Renderer/Private/SceneViewState.h, строка 701 · prototype

```
void FSceneViewState::Destroy()
```

[Разбор связанной реализации](symbols-1542.md#sym-1541413)

Комментарий исходника

```
FSceneViewStateInterface
```

<a id="sym-1542947"></a>

## FSceneViewState::GetConcreteViewState

Source/Runtime/Renderer/Private/SceneViewState.h, строка 703 · function

```
FSceneViewState * FSceneViewState::GetConcreteViewState()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 703–706

```
705 Возвращает this
```

<a id="sym-1542948"></a>

## FSceneViewState::AddReferencedObjects

Source/Runtime/Renderer/Private/SceneViewState.h, строка 708 · prototype

```
void FSceneViewState::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542871)

<a id="sym-1542949"></a>

## FSceneViewState::OnStartPostProcessing

Source/Runtime/Renderer/Private/SceneViewState.h, строка 711 · function

```
void FSceneViewState::OnStartPostProcessing(FSceneView & CurrentView)
```

AST · строки 711–718

```
713 Вызывает check(IsInGameThread())
717 Записывает в MIDUsedCount значение 0
```

<a id="sym-1542950"></a>

## FSceneViewState::GetPreExposure

Source/Runtime/Renderer/Private/SceneViewState.h, строка 721 · function

```
float FSceneViewState::GetPreExposure() const
```

AST · строки 721–724

```
723 Возвращает PreExposure
```

<a id="sym-1542951"></a>

## FSceneViewState::GetReusableMID

Source/Runtime/Renderer/Private/SceneViewState.h, строка 727 · prototype

```
UMaterialInstanceDynamic * FSceneViewState::GetReusableMID(class UMaterialInterface * InSource)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542872)

Комментарий исходника

```
Note: OnStartPostProcessing() needs to be called each frame for each view
```

<a id="sym-1542952"></a>

## FSceneViewState::ClearMIDPool

Source/Runtime/Renderer/Private/SceneViewState.h, строка 729 · prototype

```
void FSceneViewState::ClearMIDPool(FStringView MidParentRootPath={})
```

[Разбор связанной реализации](symbols-1543.md#sym-1542873)

<a id="sym-1542953"></a>

## FSceneViewState::GetFrozenViewMatrices

Source/Runtime/Renderer/Private/SceneViewState.h, строка 732 · function

```
const FViewMatrices * FSceneViewState::GetFrozenViewMatrices() const
```

AST · строки 732–739

```
734 Если (bIsFrozen && bIsFrozenViewMatricesCached)
736   Возвращает &CachedViewMatrices
738 Возвращает nullptr
```

<a id="sym-1542954"></a>

## FSceneViewState::ActivateFrozenViewMatrices

Source/Runtime/Renderer/Private/SceneViewState.h, строка 741 · prototype

```
void FSceneViewState::ActivateFrozenViewMatrices(FSceneView & SceneView)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542875)

<a id="sym-1542955"></a>

## FSceneViewState::RestoreUnfrozenViewMatrices

Source/Runtime/Renderer/Private/SceneViewState.h, строка 743 · prototype

```
void FSceneViewState::RestoreUnfrozenViewMatrices(FSceneView & SceneView)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542876)

<a id="sym-1542956"></a>

## FSceneViewState::GetTemporalLODState

Source/Runtime/Renderer/Private/SceneViewState.h, строка 746 · function

```
FTemporalLODState & FSceneViewState::GetTemporalLODState()
```

Границы Ctags · строки 746–749

```
748 Возвращает TemporalLODState
```

<a id="sym-1542957"></a>

## FSceneViewState::GetTemporalLODState

Source/Runtime/Renderer/Private/SceneViewState.h, строка 751 · function

```
const FTemporalLODState & FSceneViewState::GetTemporalLODState() const
```

Границы Ctags · строки 751–754

```
753 Возвращает TemporalLODState
```

<a id="sym-1542958"></a>

## FSceneViewState::GetTemporalLODTransition

Source/Runtime/Renderer/Private/SceneViewState.h, строка 756 · function

```
float FSceneViewState::GetTemporalLODTransition() const
```

Возвращает результат TemporalLODState.GetTemporalLODTransition с аргументами LastRenderTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 756–759

```
758 Возвращает TemporalLODState.GetTemporalLODTransition(LastRenderTime)
```

<a id="sym-1542959"></a>

## FSceneViewState::GetViewKey

Source/Runtime/Renderer/Private/SceneViewState.h, строка 761 · function

```
uint32 FSceneViewState::GetViewKey() const
```

AST · строки 761–764

```
763 Возвращает UniqueID
```

<a id="sym-1542960"></a>

## FSceneViewState::GetShareOriginViewKey

Source/Runtime/Renderer/Private/SceneViewState.h, строка 766 · function

```
uint32 FSceneViewState::GetShareOriginViewKey() const
```

AST · строки 766–769

```
768 Возвращает ShareOriginUniqueID
```

<a id="sym-1542961"></a>

## FSceneViewState::GetOcclusionFrameCounter

Source/Runtime/Renderer/Private/SceneViewState.h, строка 771 · function

```
uint32 FSceneViewState::GetOcclusionFrameCounter() const
```

AST · строки 771–774

```
773 Возвращает OcclusionFrameCounter
```

<a id="sym-1542962"></a>

## FSceneViewState::GetSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.h, строка 776 · prototype

```
SIZE_T FSceneViewState::GetSizeBytes() const
```

[Разбор связанной реализации](symbols-1542.md#sym-1541415)

<a id="sym-1542963"></a>

## FSceneViewState::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewState.h, строка 777 · prototype

```
uint64 FSceneViewState::GetGPUSizeBytes(bool bLogSizes=false) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542853)

<a id="sym-1542964"></a>

## FSceneViewState::SetSequencerState

Source/Runtime/Renderer/Private/SceneViewState.h, строка 779 · function

```
void FSceneViewState::SetSequencerState(ESequencerState InSequencerState)
```

Выполняет присваивание SequencerState из InSequencerState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 779–782

```
781 Записывает в SequencerState значение InSequencerState
```

<a id="sym-1542965"></a>

## FSceneViewState::GetSequencerState

Source/Runtime/Renderer/Private/SceneViewState.h, строка 784 · function

```
ESequencerState FSceneViewState::GetSequencerState()
```

AST · строки 784–787

```
786 Возвращает SequencerState
```

<a id="sym-1542966"></a>

## FSceneViewState::AddLumenSceneData

Source/Runtime/Renderer/Private/SceneViewState.h, строка 789 · prototype

```
void FSceneViewState::AddLumenSceneData(FSceneInterface * InScene,float SurfaceCacheResolution)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542854)

<a id="sym-1542967"></a>

## FSceneViewState::RemoveLumenSceneData

Source/Runtime/Renderer/Private/SceneViewState.h, строка 790 · prototype

```
void FSceneViewState::RemoveLumenSceneData(FSceneInterface * InScene)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542858)

<a id="sym-1542968"></a>

## FSceneViewState::HasLumenSceneData

Source/Runtime/Renderer/Private/SceneViewState.h, строка 791 · prototype

```
bool FSceneViewState::HasLumenSceneData() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542860)

<a id="sym-1542969"></a>

## FSceneViewState::SystemMemoryMirrorBackup

Source/Runtime/Renderer/Private/SceneViewState.h, строка 806 · prototype

```
void FSceneViewState::SystemMemoryMirrorBackup(FSceneViewStateSystemMemoryMirror * SystemMemoryMirror)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542867)

<a id="sym-1542970"></a>

## FSceneViewState::SystemMemoryMirrorRestore

Source/Runtime/Renderer/Private/SceneViewState.h, строка 807 · prototype

```
void FSceneViewState::SystemMemoryMirrorRestore(FSceneViewStateSystemMemoryMirror * SystemMemoryMirror)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542869)

<a id="sym-1542971"></a>

## FGlobalDistanceCullFadeUniformBuffer::InitContents

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 31 · function

```
void FGlobalDistanceCullFadeUniformBuffer::InitContents()
```

AST · строки 31–37

```
33 Объявляет — FDistanceCullFadeUniformShaderParameters Parameters;
34 Записывает в Parameters.FadeTimeScaleBias.X значение 0.0f
35 Записывает в Parameters.FadeTimeScaleBias.Y значение 1.0f
36 Вызывает SetContents(FRenderResource::GetImmediateCommandList(), Parameters)
```

<a id="sym-1542972"></a>

## FGlobalDitherUniformBuffer::InitContents

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 49 · function

```
void FGlobalDitherUniformBuffer::InitContents()
```

AST · строки 49–54

```
51 Объявляет — FDitherUniformShaderParameters Parameters;
52 Записывает в Parameters.LODFactor значение 0.0f
53 Вызывает SetContents(FRenderResource::GetImmediateCommandList(), Parameters)
```

<a id="sym-1542973"></a>

## FPrimitiveFadingState::FPrimitiveFadingState

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 66 · function

```
FPrimitiveFadingState::FPrimitiveFadingState()
```

AST · строки 66–73

```
67 Инициализирует — : FadeTimeScaleBias(ForceInitToZero) , FrameNumber(0) , EndTime(0.0f) , bIsVisible(false) , bValid(false)
72 Пустое тело функции.
```

<a id="sym-1542974"></a>

## FGlobalDistanceFieldClipmapState::FGlobalDistanceFieldClipmapState

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 104 · function

```
FGlobalDistanceFieldClipmapState::FGlobalDistanceFieldClipmapState()
```

AST · строки 104–113

```
106 Записывает в FullUpdateOriginInPages значение FInt64Vector::ZeroValue
107 Записывает в LastPartialUpdateOriginInPages значение FInt64Vector::ZeroValue
108 Записывает в CachedClipmapCenter значение FVector3f(0.0f, 0.0f, 0.0f)
109 Записывает в CachedClipmapExtent значение 0.0f
110 Записывает в CacheClipmapInfluenceRadius значение 0.0f
111 Записывает в CacheMostlyStaticSeparately значение 1
112 Записывает в LastUsedSceneDataForFullUpdate значение nullptr
```

<a id="sym-1542975"></a>

## FOcclusionRandomStream::FOcclusionRandomStream

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 138 · function

```
FOcclusionRandomStream::FOcclusionRandomStream()
```

AST · строки 138–149

```
139 Инициализирует — : CurrentSample(0)
141 Объявляет — FRandomStream RandomStream(0x83246);
142 Цикл — for (int32 Index = 0; Index < NumSamples; Index++)
144   Записывает в Samples[Index] значение RandomStream.GetFraction()
146 Записывает в Samples[0] значение 0.0f
147 Записывает в Samples[NumSamples/3] значение 0.0f
148 Записывает в Samples[(NumSamples*2)/3] значение 0.0f
```

<a id="sym-1542976"></a>

## FOcclusionRandomStream::GetFraction

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 152 · function

```
float FOcclusionRandomStream::GetFraction()
```

AST · строки 152–168

```
154 Объявляет — uint32 Current = CurrentSample.fetch_add(1);
156 Если (Current >= NumSamples)
158   Операция — Current++
159   Вызывает CurrentSample.compare_exchange_strong(Current, 0)
160   Записывает в Current значение 0
166 Объявляет — float Fraction = Samples[Current];
167 Возвращает Fraction
```

<a id="sym-1542977"></a>

## FHLODVisibilityState::FHLODVisibilityState

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 184 · function

```
FHLODVisibilityState::FHLODVisibilityState()
```

AST · строки 184–188

```
185 Инициализирует — : TemporalLODSyncTime(0.0f) , FOVDistanceScaleSq(1.0f) , UpdateCount(0)
188 Пустое тело функции.
```

<a id="sym-1542978"></a>

## FHLODVisibilityState::IsNodeFading

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 190 · function

```
bool FHLODVisibilityState::IsNodeFading(const int32 PrimIndex) const
```

AST · строки 190–194

```
192 Вызывает checkSlow(IsValidPrimitiveIndex(PrimIndex))
193 Возвращает PrimitiveFadingLODMap[PrimIndex]
```

<a id="sym-1542979"></a>

## FHLODVisibilityState::IsNodeFadingOut

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 196 · function

```
bool FHLODVisibilityState::IsNodeFadingOut(const int32 PrimIndex) const
```

AST · строки 196–200

```
198 Вызывает checkSlow(IsValidPrimitiveIndex(PrimIndex))
199 Возвращает PrimitiveFadingOutLODMap[PrimIndex]
```

<a id="sym-1542980"></a>

## FHLODVisibilityState::IsNodeForcedVisible

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 202 · function

```
bool FHLODVisibilityState::IsNodeForcedVisible(const int32 PrimIndex) const
```

AST · строки 202–206

```
204 Вызывает checkSlow(IsValidPrimitiveIndex(PrimIndex))
205 Возвращает ForcedVisiblePrimitiveMap[PrimIndex]
```

<a id="sym-1542981"></a>

## FHLODVisibilityState::IsNodeForcedHidden

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 208 · function

```
bool FHLODVisibilityState::IsNodeForcedHidden(const int32 PrimIndex) const
```

AST · строки 208–212

```
210 Вызывает checkSlow(IsValidPrimitiveIndex(PrimIndex))
211 Возвращает ForcedHiddenPrimitiveMap[PrimIndex]
```

<a id="sym-1542982"></a>

## FHLODVisibilityState::IsValidPrimitiveIndex

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 214 · function

```
bool FHLODVisibilityState::IsValidPrimitiveIndex(const int32 PrimIndex) const
```

Возвращает результат ForcedHiddenPrimitiveMap.IsValidIndex с аргументами PrimIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает ForcedHiddenPrimitiveMap.IsValidIndex(PrimIndex)
```

<a id="sym-1542983"></a>

## FHLODSceneNodeVisibilityState::FHLODSceneNodeVisibilityState

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 231 · function

```
FHLODSceneNodeVisibilityState::FHLODSceneNodeVisibilityState()
```

AST · строки 231–236

```
232 Инициализирует — : UpdateCount(0) , bWasVisible(0) , bIsVisible(0) , bIsFading(0)
236 Пустое тело функции.
```

<a id="sym-1542984"></a>

## FShaderPrintStateData::Release

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 254 · function

```
void FShaderPrintStateData::Release()
```

AST · строки 254–260

```
256 Записывает в bIsLocked значение false
257 Записывает в PreViewTranslation значение FVector::ZeroVector
258 Записывает в StateBuffer значение nullptr
259 Записывает в EntryBuffer значение nullptr
```

<a id="sym-1542985"></a>

## FPersistentSkyAtmosphereData::FPersistentSkyAtmosphereData

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 268 · prototype

```
FPersistentSkyAtmosphereData::FPersistentSkyAtmosphereData()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540410)

<a id="sym-1542986"></a>

## FPersistentSkyAtmosphereData::InitialiseOrNextFrame

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 270 · prototype

```
void FPersistentSkyAtmosphereData::InitialiseOrNextFrame(ERHIFeatureLevel::Type FeatureLevel,FPooledRenderTargetDesc & AerialPerspectiveDesc,FRHICommandListImmediate & RHICmdList,bool bSeparatedAtmosphereMieRayLeigh)
```

[Разбор связанной реализации](symbols-1541.md#sym-1540411)

<a id="sym-1542987"></a>

## FPersistentSkyAtmosphereData::GetCurrentCameraAerialPerspectiveVolume

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 272 · prototype

```
TRefCountPtr<IPooledRenderTarget> FPersistentSkyAtmosphereData::GetCurrentCameraAerialPerspectiveVolume()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540412)

<a id="sym-1542988"></a>

## FPersistentSkyAtmosphereData::GetCurrentCameraAerialPerspectiveVolumeMieOnly

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 273 · prototype

```
TRefCountPtr<IPooledRenderTarget> FPersistentSkyAtmosphereData::GetCurrentCameraAerialPerspectiveVolumeMieOnly()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540413)

<a id="sym-1542989"></a>

## FPersistentSkyAtmosphereData::GetCurrentCameraAerialPerspectiveVolumeRayOnly

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 274 · prototype

```
TRefCountPtr<IPooledRenderTarget> FPersistentSkyAtmosphereData::GetCurrentCameraAerialPerspectiveVolumeRayOnly()
```

[Разбор связанной реализации](symbols-1541.md#sym-1540414)

<a id="sym-1542990"></a>

## FPersistentSkyAtmosphereData::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 276 · prototype

```
uint64 FPersistentSkyAtmosphereData::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542831)

<a id="sym-1542991"></a>

## FGlobalDistanceFieldStreamingReadback::FGlobalDistanceFieldStreamingReadback

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 293 · function

```
FGlobalDistanceFieldStreamingReadback::FGlobalDistanceFieldStreamingReadback()
```

Передаёт управление PendingStreamingReadbackBuffers.SetNum с аргументами MaxPendingStreamingReadbackBuffers. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает PendingStreamingReadbackBuffers.SetNum(MaxPendingStreamingReadbackBuffers)
```

<a id="sym-1542992"></a>

## FPersistentGlobalDistanceFieldData::GetGPUSizeBytes

Source/Runtime/Renderer/Private/SceneViewStateData.h, строка 335 · prototype

```
uint64 FPersistentGlobalDistanceFieldData::GetGPUSizeBytes(bool bLogSizes) const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542847)

<a id="sym-1542993"></a>

## GetNumDynamicMeshElementTasks

Source/Runtime/Renderer/Private/SceneVisibility.cpp, строка 385 · function

```
uint32 GetNumDynamicMeshElementTasks()
```

AST · строки 385–393

```
387 Если (!IsParallelGatherDynamicMeshElementsEnabled())
389   Возвращает 0
392 Возвращает FMath::Clamp<int32>(GNumDynamicMeshElementTasks, 0, LowLevelTasks::FScheduler::Get().GetNumWorkers())
```

<a id="sym-1542994"></a>

## DoOcclusionQueries

Source/Runtime/Renderer/Private/SceneVisibility.cpp, строка 404 · function

```
bool DoOcclusionQueries(const FSceneViewFamily & ViewFamily)
```

AST · строки 404–407

```
406 Возвращает GOcclusionCullEnabled && !ViewFamily.EngineShowFlags.DisableOcclusionQueries
```

<a id="sym-1542995"></a>

## FSceneRenderer::DoOcclusionQueries

Source/Runtime/Renderer/Private/SceneVisibility.cpp, строка 409 · function

```
bool FSceneRenderer::DoOcclusionQueries() const
```

AST · строки 409–412

```
411 Возвращает ::DoOcclusionQueries(ViewFamily)
```

<a id="sym-1542996"></a>

## LaunchVisibilityTasks

Source/Runtime/Renderer/Private/SceneVisibility.cpp, строка 466 · function

```
IVisibilityTaskData * LaunchVisibilityTasks(FRHICommandListImmediate & RHICmdList,FSceneRenderer & SceneRenderer,const UE::Tasks::FTask & BeginInitVisibilityPrerequisites)
```

AST · строки 466–471

```
468 Объявляет — FVisibilityTaskData* TaskData = SceneRenderer.Allocator.Create<FVisibilityTaskData>(RHICmdList, SceneRenderer);
469 Вызывает TaskData->LaunchVisibilityTasks(BeginInitVisibilityPrerequisites)
470 Возвращает TaskData
```

<a id="sym-1542997"></a>

## FViewInfo::IsDistanceCulled

Source/Runtime/Renderer/Private/SceneVisibility.cpp, строка 475 · function

```
bool FViewInfo::IsDistanceCulled(float DistanceSquared,float MinDrawDistance,float InMaxDrawDistance,const FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

AST · строки 475–487

```
477 Объявляет — bool bMayBeFading;
478 Объявляет — bool bFadingIn;
479 Объявляет — bool bDistanceCulled = IsDistanceCulled_AnyThread(DistanceSquared, MinDrawDistance, InMaxDrawDistance, PrimitiveSceneInfo, bMayBeFading, bFadingIn);
481 Если (bMayBeFading)
483   Записывает в bDistanceCulled значение UpdatePrimitiveFadingState(PrimitiveSceneInfo, bFadingIn)
486 Возвращает bDistanceCulled
```

<a id="sym-1542998"></a>

## FViewInfo::IsDistanceCulled_AnyThread

Source/Runtime/Renderer/Private/SceneVisibility.cpp, строка 489 · function

```
bool FViewInfo::IsDistanceCulled_AnyThread(float DistanceSquared,float InMinDrawDistance,float InMaxDrawDistance,const FPrimitiveSceneInfo * PrimitiveSceneInfo,bool & bOutMayBeFading,bool & bOutFadingIn) const
```

AST · строки 489–529

```
491 Объявляет — const float MaxDrawDistanceScale = GetCachedScalabilityCVars().ViewDistanceScale;
492 Объявляет — const float FadeRadius = GDisableLODFade ? 0.0f : GDistanceFadeMaxTravel;
493 Объявляет — const float MaxDrawDistance = InMaxDrawDistance * MaxDrawDistanceScale;
494 Объявляет — const float MinDrawDistance = InMinDrawDistance * MaxDrawDistanceScale;
496 Объявляет — bool bHasMaxDrawDistance = InMaxDrawDistance != FLT_MAX;
497 Объявляет — bool bHasMinDrawDistance = InMinDrawDistance > 0;
498 Записывает в bOutMayBeFading значение false
501 Если (!bHasMaxDrawDistance && !bHasMinDrawDistance)
503   Возвращает false
507 Если (Family->EngineShowFlags.DistanceCulledPrimitives && !PrimitiveSceneInfo->Proxy->IsDetailMesh())
509   Возвращает false
513 Если ((bHasMaxDrawDistance && DistanceSquared > FMath::Square(MaxDrawDistance + FadeRadius)) || (bHasMinDrawDistance && DistanceSquared < FMath::Square(MinDrawDistance)))
515   Возвращает true
518 Объявляет — const bool bDistanceCulled = bHasMaxDrawDistance && (DistanceSquared > FMath::Square(MaxDrawDistance));
519 Объявляет — const bool bMayBeFading = bHasMaxDrawDistance && (DistanceSquared > FMath::Square(MaxDrawDistance - FadeRadius));
521 Если (!GDisableLODFade && bMayBeFading && State != NULL && !bDisableDistanceBasedFadeTransitions && PrimitiveSceneInfo->Proxy->IsUsingDistanceCullFade())
524   Записывает в bOutMayBeFading значение true
525   Записывает в bOutFadingIn значение !bDistanceCulled
528 Возвращает bDistanceCulled && !bOutMayBeFading
```

<a id="sym-1542999"></a>

## IntersectBox8Plane

Source/Runtime/Renderer/Private/SceneVisibility.cpp, строка 531 · function

```
bool IntersectBox8Plane(const FVector & InOrigin,const FVector & InExtent,const FPlane * PermutedPlanePtr)
```

AST · строки 531–589

```
535 Объявляет — const VectorRegister Origin = VectorLoadFloat3(&InOrigin);
536 Объявляет — const VectorRegister Extent = VectorLoadFloat3(&InExtent);
538 Объявляет — const VectorRegister PlanesX_0 = VectorLoadAligned(&PermutedPlanePtr[0]);
539 Объявляет — const VectorRegister PlanesY_0 = VectorLoadAligned(&PermutedPlanePtr[1]);
540 Объявляет — const VectorRegister PlanesZ_0 = VectorLoadAligned(&PermutedPlanePtr[2]);
541 Объявляет — const VectorRegister PlanesW_0 = VectorLoadAligned(&PermutedPlanePtr[3]);
543 Объявляет — const VectorRegister PlanesX_1 = VectorLoadAligned(&PermutedPlanePtr[4]);
544 Объявляет — const VectorRegister PlanesY_1 = VectorLoadAligned(&PermutedPlanePtr[5]);
545 Объявляет — const VectorRegister PlanesZ_1 = VectorLoadAligned(&PermutedPlanePtr[6]);
546 Объявляет — const VectorRegister PlanesW_1 = VectorLoadAligned(&PermutedPlanePtr[7]);
549 Объявляет — VectorRegister OrigX = VectorReplicate(Origin, 0);
550 Объявляет — VectorRegister OrigY = VectorReplicate(Origin, 1);
551 Объявляет — VectorRegister OrigZ = VectorReplicate(Origin, 2);
553 Объявляет — VectorRegister AbsExtentX = VectorReplicate(Extent, 0);
554 Объявляет — VectorRegister AbsExtentY = VectorReplicate(Extent, 1);
555 Объявляет — VectorRegister AbsExtentZ = VectorReplicate(Extent, 2);
558 Объявляет — VectorRegister DistX_0 = VectorMultiply(OrigX, PlanesX_0);
559 Объявляет — VectorRegister DistY_0 = VectorMultiplyAdd(OrigY, PlanesY_0, DistX_0);
560 Объявляет — VectorRegister DistZ_0 = VectorMultiplyAdd(OrigZ, PlanesZ_0, DistY_0);
561 Объявляет — VectorRegister Distance_0 = VectorSubtract(DistZ_0, PlanesW_0);
563 Объявляет — VectorRegister PushX_0 = VectorMultiply(AbsExtentX, VectorAbs(PlanesX_0));
564 Объявляет — VectorRegister PushY_0 = VectorMultiplyAdd(AbsExtentY, VectorAbs(PlanesY_0), PushX_0);
565 Объявляет — VectorRegister PushOut_0 = VectorMultiplyAdd(AbsExtentZ, VectorAbs(PlanesZ_0), PushY_0);
568 Если (VectorAnyGreaterThan(Distance_0, PushOut_0))
570   Возвращает false
574 Объявляет — VectorRegister DistX_1 = VectorMultiply(OrigX, PlanesX_1);
575 Объявляет — VectorRegister DistY_1 = VectorMultiplyAdd(OrigY, PlanesY_1, DistX_1);
576 Объявляет — VectorRegister DistZ_1 = VectorMultiplyAdd(OrigZ, PlanesZ_1, DistY_1);
577 Объявляет — VectorRegister Distance_1 = VectorSubtract(DistZ_1, PlanesW_1);
579 Объявляет — VectorRegister PushX_1 = VectorMultiply(AbsExtentX, VectorAbs(PlanesX_1));
580 Объявляет — VectorRegister PushY_1 = VectorMultiplyAdd(AbsExtentY, VectorAbs(PlanesY_1), PushX_1);
581 Объявляет — VectorRegister PushOut_1 = VectorMultiplyAdd(AbsExtentZ, VectorAbs(PlanesZ_1), PushY_1);
584 Если (VectorAnyGreaterThan(Distance_1, PushOut_1))
586   Возвращает false
588 Возвращает true
```

<a id="sym-1543000"></a>

## IsPrimitiveVisible

Source/Runtime/Renderer/Private/SceneVisibility.cpp, строка 603 · function

```
bool IsPrimitiveVisible(FViewInfo & View,const FPlane * PermutedPlanePtr,const FConvexVolume & ViewCullingFrustum,const FPrimitiveBounds & Bounds,int32 VisibilityId,FFrustumCullingFlags Flags)
```

AST · строки 603–627

```
609 Если (Flags.bUseCustomCulling && !View.CustomVisibilityQuery->IsVisible(VisibilityId, FBoxSphereBounds(Bounds.BoxSphereBounds.Origin, Bounds.BoxSphereBounds.BoxExtent, Bounds.BoxSphereBounds.SphereRadius)))
611   Возвращает false
614 Если (Flags.bUseSphereTestFirst && !ViewCullingFrustum.IntersectSphere(Bounds.BoxSphereBounds.Origin, Bounds.BoxSphereBounds.SphereRadius))
616   Возвращает false
619 Если (Flags.bUseFastIntersect)
621   Возвращает IntersectBox8Plane(Bounds.BoxSphereBounds.Origin, Bounds.BoxSphereBounds.BoxExtent, PermutedPlanePtr)
623 Иначе
625   Возвращает ViewCullingFrustum.IntersectBox(Bounds.BoxSphereBounds.Origin, Bounds.BoxSphereBounds.BoxExtent)
```

