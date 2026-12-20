# Записи 246001–247000

[По модулям](README.md) · [Предыдущий том](symbols-0246.md) · [Следующий том](symbols-0248.md)

<a id="sym-246001"></a>

## GPULightmass::FDirectionalLightBuildInfo::AffectsBounds

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 168 · function

```
bool GPULightmass::FDirectionalLightBuildInfo::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–168

```
168 Возвращает true
```

<a id="sym-246002"></a>

## GPULightmass::FPointLightBuildInfo::FPointLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 175 · prototype

```
GPULightmass::FPointLightBuildInfo::FPointLightBuildInfo(UPointLightComponent * ComponentUObject)
```

[Разбор связанной реализации](symbols-0246.md#sym-245953)

<a id="sym-246003"></a>

## GPULightmass::FPointLightBuildInfo::GetComponentUObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 182 · function

```
ULightComponent * GPULightmass::FPointLightBuildInfo::GetComponentUObject() const
```

AST · строки 182–182

```
182 Возвращает ComponentUObject
```

<a id="sym-246004"></a>

## GPULightmass::FPointLightBuildInfo::AffectsBounds

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 183 · prototype

```
bool GPULightmass::FPointLightBuildInfo::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245954)

<a id="sym-246005"></a>

## GPULightmass::FSpotLightBuildInfo::FSpotLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 190 · prototype

```
GPULightmass::FSpotLightBuildInfo::FSpotLightBuildInfo(USpotLightComponent * ComponentUObject)
```

[Разбор связанной реализации](symbols-0246.md#sym-245956)

<a id="sym-246006"></a>

## GPULightmass::FSpotLightBuildInfo::GetComponentUObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 200 · function

```
ULightComponent * GPULightmass::FSpotLightBuildInfo::GetComponentUObject() const
```

AST · строки 200–200

```
200 Возвращает ComponentUObject
```

<a id="sym-246007"></a>

## GPULightmass::FSpotLightBuildInfo::AffectsBounds

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 201 · prototype

```
bool GPULightmass::FSpotLightBuildInfo::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245957)

<a id="sym-246008"></a>

## GPULightmass::FRectLightBuildInfo::FRectLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 208 · prototype

```
GPULightmass::FRectLightBuildInfo::FRectLightBuildInfo(URectLightComponent * ComponentUObject)
```

[Разбор связанной реализации](symbols-0246.md#sym-245959)

<a id="sym-246009"></a>

## GPULightmass::FRectLightBuildInfo::GetComponentUObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 215 · function

```
ULightComponent * GPULightmass::FRectLightBuildInfo::GetComponentUObject() const
```

AST · строки 215–215

```
215 Возвращает ComponentUObject
```

<a id="sym-246010"></a>

## GPULightmass::FRectLightBuildInfo::AffectsBounds

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 216 · prototype

```
bool GPULightmass::FRectLightBuildInfo::AffectsBounds(const FBoxSphereBounds & InBounds) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245960)

<a id="sym-246011"></a>

## GPULightmass::FDirectionalLightRenderState::FDirectionalLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 223 · prototype

```
GPULightmass::FDirectionalLightRenderState::FDirectionalLightRenderState(UDirectionalLightComponent * DirectionalLightComponent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245952)

<a id="sym-246012"></a>

## GPULightmass::FDirectionalLightRenderState::GetLightShaderParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 230 · prototype

```
FLightRenderParameters GPULightmass::FDirectionalLightRenderState::GetLightShaderParameters() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245964)

<a id="sym-246013"></a>

## GPULightmass::FDirectionalLightRenderState::RenderStaticShadowDepthMap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 231 · prototype

```
void GPULightmass::FDirectionalLightRenderState::RenderStaticShadowDepthMap(FRHICommandListImmediate & RHICmdList,FSceneRenderState & RenderState)
```

[Разбор связанной реализации](symbols-0246.md#sym-245969)

<a id="sym-246014"></a>

## GPULightmass::FPointLightRenderState::FPointLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 238 · prototype

```
GPULightmass::FPointLightRenderState::FPointLightRenderState(UPointLightComponent * PointLightComponent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245955)

<a id="sym-246015"></a>

## GPULightmass::FPointLightRenderState::GetLightShaderParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 251 · prototype

```
FLightRenderParameters GPULightmass::FPointLightRenderState::GetLightShaderParameters() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245965)

<a id="sym-246016"></a>

## GPULightmass::FPointLightRenderState::RenderStaticShadowDepthMap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 252 · prototype

```
void GPULightmass::FPointLightRenderState::RenderStaticShadowDepthMap(FRHICommandListImmediate & RHICmdList,FSceneRenderState & RenderState)
```

[Разбор связанной реализации](symbols-0246.md#sym-245973)

<a id="sym-246017"></a>

## GPULightmass::FSpotLightRenderState::FSpotLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 259 · prototype

```
GPULightmass::FSpotLightRenderState::FSpotLightRenderState(USpotLightComponent * ComponentUObject)
```

[Разбор связанной реализации](symbols-0246.md#sym-245958)

<a id="sym-246018"></a>

## GPULightmass::FSpotLightRenderState::GetLightShaderParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 273 · prototype

```
FLightRenderParameters GPULightmass::FSpotLightRenderState::GetLightShaderParameters() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245966)

<a id="sym-246019"></a>

## GPULightmass::FSpotLightRenderState::RenderStaticShadowDepthMap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 274 · prototype

```
void GPULightmass::FSpotLightRenderState::RenderStaticShadowDepthMap(FRHICommandListImmediate & RHICmdList,FSceneRenderState & RenderState)
```

[Разбор связанной реализации](symbols-0246.md#sym-245971)

<a id="sym-246020"></a>

## GPULightmass::FRectLightRenderState::FRectLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 281 · prototype

```
GPULightmass::FRectLightRenderState::FRectLightRenderState(URectLightComponent * ComponentUObject)
```

[Разбор связанной реализации](symbols-0246.md#sym-245961)

<a id="sym-246021"></a>

## GPULightmass::FRectLightRenderState::RenderThreadInit

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 282 · prototype

```
void GPULightmass::FRectLightRenderState::RenderThreadInit()
```

[Разбор связанной реализации](symbols-0246.md#sym-245962)

<a id="sym-246022"></a>

## GPULightmass::FRectLightRenderState::RenderThreadFinalize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 283 · prototype

```
void GPULightmass::FRectLightRenderState::RenderThreadFinalize()
```

[Разбор связанной реализации](symbols-0246.md#sym-245963)

<a id="sym-246023"></a>

## GPULightmass::FRectLightRenderState::GetLightShaderParameters

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 300 · prototype

```
FLightRenderParameters GPULightmass::FRectLightRenderState::GetLightShaderParameters() const
```

[Разбор связанной реализации](symbols-0246.md#sym-245967)

<a id="sym-246024"></a>

## GPULightmass::FRectLightRenderState::RenderStaticShadowDepthMap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 301 · prototype

```
void GPULightmass::FRectLightRenderState::RenderStaticShadowDepthMap(FRHICommandListImmediate & RHICmdList,FSceneRenderState & RenderState)
```

[Разбор связанной реализации](symbols-0246.md#sym-245975)

<a id="sym-246025"></a>

## GPULightmass::FSkyLightRenderState::CastsStationaryShadow

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 310 · function

```
bool GPULightmass::FSkyLightRenderState::CastsStationaryShadow()
```

AST · строки 310–310

```
310 Возвращает bStationary && bCastShadow
```

<a id="sym-246026"></a>

## GPULightmass::FSkyLightRenderState::PrepareSkyTexture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 320 · prototype

```
void GPULightmass::FSkyLightRenderState::PrepareSkyTexture(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-0246.md#sym-245968)

Комментарий исходника

```
New sky dome
```

<a id="sym-246027"></a>

## GPULightmass::FSkyLightBuildInfo::CastsStationaryShadow

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 333 · function

```
bool GPULightmass::FSkyLightBuildInfo::CastsStationaryShadow()
```

AST · строки 333–333

```
333 Возвращает bStationary && bCastShadow
```

<a id="sym-246028"></a>

## GPULightmass::FLightArrayBase::~FLightArrayBase

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 339 · function

```
GPULightmass::FLightArrayBase::~FLightArrayBase()
```

AST · строки 339–339

```
339 Пустое тело функции.
```

<a id="sym-246029"></a>

## GPULightmass::FLightArrayBase::Remove

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 340 · prototype

```
void GPULightmass::FLightArrayBase::Remove(const FLightBuildInfoRef & Light)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246030"></a>

## GPULightmass::FLightArrayBase::ResolveAsLocalLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 341 · prototype

```
FLocalLightBuildInfo & GPULightmass::FLightArrayBase::ResolveAsLocalLightBuildInfo(const FLightBuildInfoRef & Light)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246031"></a>

## GPULightmass::TLightArray::Remove

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 348 · function

```
void GPULightmass::TLightArray::Remove(const FLightBuildInfoRef & Light)
```

AST · строки 348–353

```
350 Вызывает check(&Light.LightArray == (FLightArrayBase*)this)
352 Вызывает this->RemoveAt(Light.GetElementIdChecked())
```

<a id="sym-246032"></a>

## GPULightmass::TLightArray::ResolveAsLocalLightBuildInfo

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 355 · function

```
FLocalLightBuildInfo & GPULightmass::TLightArray::ResolveAsLocalLightBuildInfo(const FLightBuildInfoRef & Light)
```

Границы Ctags · строки 355–360

```
357 Вызывает check(&Light.LightArray == (FLightArrayBase*)this)
359 Возвращает this->Elements[Light.GetElementIdChecked()]
```

<a id="sym-246033"></a>

## GPULightmass::FLightRenderStateArrayBase::~FLightRenderStateArrayBase

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 366 · function

```
GPULightmass::FLightRenderStateArrayBase::~FLightRenderStateArrayBase()
```

AST · строки 366–366

```
366 Пустое тело функции.
```

<a id="sym-246034"></a>

## GPULightmass::FLightRenderStateArrayBase::ResolveAsLocalLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 367 · prototype

```
FLocalLightRenderState & GPULightmass::FLightRenderStateArrayBase::ResolveAsLocalLightRenderState(const FLightRenderStateRef & Light)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246035"></a>

## GPULightmass::TLightRenderStateArray::ResolveAsLocalLightRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 374 · function

```
FLocalLightRenderState & GPULightmass::TLightRenderStateArray::ResolveAsLocalLightRenderState(const FLightRenderStateRef & Light)
```

Границы Ctags · строки 374–379

```
376 Вызывает check(&Light.LightRenderStateArray == (FLightRenderStateArrayBase*)this)
378 Возвращает this->Elements[Light.GetElementIdChecked()]
```

<a id="sym-246036"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 407 · function

```
uint32 GetTypeHash(const GPULightmass::FDirectionalLightRenderState & O)
```

AST · строки 407–410

```
409 Возвращает HashCombine(GetTypeHash(O.ShadowMapChannel), HashCombine(GetTypeHash(O.LightSourceAngle), HashCombine(GetTypeHash(O.Color), HashCombine(GetTypeHash(O.Direction), GetTypeHash(O.bStationary)))))
```

<a id="sym-246037"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 412 · function

```
uint32 GetTypeHash(const GPULightmass::FDirectionalLightRenderStateRef & Ref)
```

AST · строки 412–415

```
414 Возвращает GetTypeHash(Ref.GetReference_Unsafe())
```

<a id="sym-246038"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 417 · function

```
uint32 GetTypeHash(const GPULightmass::FPointLightRenderState & O)
```

AST · строки 417–420

```
419 Возвращает HashCombine(GetTypeHash(O.AttenuationRadius), HashCombine(GetTypeHash(O.ShadowMapChannel), HashCombine(GetTypeHash(O.SourceRadius), HashCombine(GetTypeHash(O.Color), HashCombine(GetTypeHash(O.Position), GetTypeHash(O.bStationary))))))
```

<a id="sym-246039"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 422 · function

```
uint32 GetTypeHash(const GPULightmass::FPointLightRenderStateRef & Ref)
```

AST · строки 422–425

```
424 Возвращает GetTypeHash(Ref.GetReference_Unsafe())
```

<a id="sym-246040"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 427 · function

```
uint32 GetTypeHash(const GPULightmass::FSpotLightRenderState & O)
```

AST · строки 427–430

```
429 Возвращает HashCombine(GetTypeHash(O.Tangent), HashCombine(GetTypeHash(O.SpotAngles), HashCombine(GetTypeHash(O.Direction), HashCombine(GetTypeHash(O.AttenuationRadius), HashCombine(GetTypeHash(O.ShadowMapChannel), HashCombine(GetTypeHash(O.SourceRadius), HashCombine(GetTypeHash(O.Color), HashCombine(GetTypeHash(O.Position), GetTypeHash(O.bStationary)))))))))
```

<a id="sym-246041"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 432 · function

```
uint32 GetTypeHash(const GPULightmass::FSpotLightRenderStateRef & Ref)
```

AST · строки 432–435

```
434 Возвращает GetTypeHash(Ref.GetReference_Unsafe())
```

<a id="sym-246042"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 437 · function

```
uint32 GetTypeHash(const GPULightmass::FRectLightRenderState & O)
```

AST · строки 437–450

```
439 Возвращает HashCombine(GetTypeHash(O.Tangent), HashCombine(GetTypeHash(O.SourceWidth), HashCombine(GetTypeHash(O.SourceHeight), HashCombine(GetTypeHash(O.BarnDoorAngle), HashCombine(GetTypeHash(O.BarnDoorLength), HashCombine(GetTypeHash(O.Direction), HashCombine(GetTypeHash(O.AttenuationRadius), HashCombine(GetTypeHash(O.ShadowMapChannel), HashCombine(GetTypeHash(O.Color), HashCombine(GetTypeHash(O.Position), GetTypeHash(O.bStationary)))))))))))
```

<a id="sym-246043"></a>

## GetTypeHash

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Lights.h, строка 452 · function

```
uint32 GetTypeHash(const GPULightmass::FRectLightRenderStateRef & Ref)
```

AST · строки 452–455

```
454 Возвращает GetTypeHash(Ref.GetReference_Unsafe())
```

<a id="sym-246044"></a>

## GetTerrainExpandPatchCount

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 40 · prototype

```
float GetTerrainExpandPatchCount(float LightMapRes,int32 & X,int32 & Y,int32 ComponentSize,int32 LightmapSize,int32 & DesiredSize,uint32 LightingLOD)
```

Реализация для этой записи пока не установлена.

<a id="sym-246045"></a>

## GPULightmass::FScene::FScene

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 45 · function

```
GPULightmass::FScene::FScene(FGPULightmass * InGPULightmass)
```

AST · строки 45–63

```
46 Инициализирует — : GPULightmass(InGPULightmass) , Settings(InGPULightmass->Settings) , Geometries(*this) , FeatureLevel(InGPULightmass->World->GetFeatureLevel())
51 Вызывает StaticMeshInstances.LinkRenderStateArray(RenderState.StaticMeshInstanceRenderStates)
52 Вызывает InstanceGroups.LinkRenderStateArray(RenderState.InstanceGroupRenderStates)
53 Вызывает Landscapes.LinkRenderStateArray(RenderState.LandscapeRenderStates)
55 Записывает в RenderState.Settings значение Settings
56 Записывает в RenderState.FeatureLevel значение FeatureLevel
58 Вызывает ENQUEUE_RENDER_COMMAND(RenderThreadInit)( [&RenderState = RenderState](FRHICommandListImmediate& RHICmdList) mutable { RenderState.RenderThreadInit(RHICmdList); })
```

<a id="sym-246046"></a>

## GPULightmass::FScene::FScene::__anona7f016e70102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 60 · function

```
GPULightmass::FScene::FScene::__anona7f016e70102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [&RenderState = RenderState]
61 Вызывает RenderState.RenderThreadInit(RHICmdList)
```

<a id="sym-246047"></a>

## GPULightmass::FSceneRenderState::RenderThreadInit

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 65 · function

```
void GPULightmass::FSceneRenderState::RenderThreadInit(FRHICommandList & RHICmdList)
```

AST · строки 65–73

```
67 Вызывает check(IsInRenderingThread())
69 Записывает в LightmapRenderer значение MakeUnique<FLightmapRenderer>(RHICmdList, this)
70 Записывает в VolumetricLightmapRenderer значение MakeUnique<FVolumetricLightmapRenderer>(this)
71 Записывает в IrradianceCache значение MakeUnique<FIrradianceCache>(RHICmdList, Settings->IrradianceCacheQuality, Settings->IrradianceCacheSpacing, Settings->IrradianceCacheCornerRejection)
72 Записывает в IrradianceCache->CurrentRevision значение LightmapRenderer->GetCurrentRevision()
```

<a id="sym-246048"></a>

## GPULightmass::FScene::GetComponentLightmapData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 75 · function

```
const FMeshMapBuildData * GPULightmass::FScene::GetComponentLightmapData(const UPrimitiveComponent * InComponent,int32 LODIndex)
```

AST · строки 75–106

```
77 Если (const ULandscapeComponent* LandscapeComponent = Cast<const ULandscapeComponent>(InComponent))
79   Если (RegisteredLandscapeComponentUObjects.Contains(LandscapeComponent))
81     Объявляет — FLandscapeRef Instance = RegisteredLandscapeComponentUObjects[LandscapeComponent];
83     Возвращает Instance->GetMeshMapBuildDataForLODIndex(LODIndex)
86 Иначе
86   Если (const UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<const UInstancedStaticMeshComponent>(InComponent))
88     Если (RegisteredInstancedStaticMeshComponentUObjects.Contains(InstancedStaticMeshComponent))
90       Объявляет — FInstanceGroupRef Instance = RegisteredInstancedStaticMeshComponentUObjects[InstancedStaticMeshComponent];
92       Возвращает Instance->GetMeshMapBuildDataForLODIndex(LODIndex)
95   Иначе
95     Если (const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>(InComponent))
97       Если (RegisteredStaticMeshComponentUObjects.Contains(StaticMeshComponent))
99         Объявляет — FStaticMeshInstanceRef Instance = RegisteredStaticMeshComponentUObjects[StaticMeshComponent];
101         Возвращает Instance->GetMeshMapBuildDataForLODIndex(LODIndex)
105 Возвращает nullptr
```

<a id="sym-246049"></a>

## GPULightmass::FScene::GetComponentLightmapData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 108 · function

```
const FLightComponentMapBuildData * GPULightmass::FScene::GetComponentLightmapData(const ULightComponent * InComponent)
```

AST · строки 108–140

```
110 Если (const UDirectionalLightComponent* DirectionalLight = Cast<UDirectionalLightComponent>(InComponent))
112   Если (LightScene.RegisteredDirectionalLightComponentUObjects.Contains(DirectionalLight))
114     Возвращает LightScene.RegisteredDirectionalLightComponentUObjects[DirectionalLight]->LightComponentMapBuildData.Get()
117 Иначе
117   Если (const URectLightComponent* RectLight = Cast<URectLightComponent>(InComponent))
119     Если (LightScene.RegisteredRectLightComponentUObjects.Contains(RectLight))
121       Возвращает LightScene.RegisteredRectLightComponentUObjects[RectLight]->LightComponentMapBuildData.Get()
124   Иначе
124     Если (const USpotLightComponent* SpotLight = Cast<USpotLightComponent>(InComponent))
126       Если (LightScene.RegisteredSpotLightComponentUObjects.Contains(SpotLight))
128         Возвращает LightScene.RegisteredSpotLightComponentUObjects[SpotLight]->LightComponentMapBuildData.Get()
131     Иначе
131       Если (const UPointLightComponent* PointLight = Cast<UPointLightComponent>(InComponent))
133         Если (LightScene.RegisteredPointLightComponentUObjects.Contains(PointLight))
135           Возвращает LightScene.RegisteredPointLightComponentUObjects[PointLight]->LightComponentMapBuildData.Get()
139 Возвращает nullptr
```

<a id="sym-246050"></a>

## GPULightmass::FScene::GatherImportanceVolumes

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 142 · function

```
void GPULightmass::FScene::GatherImportanceVolumes()
```

AST · строки 142–204

```
144 Объявляет — FBox CombinedImportanceVolume(ForceInit);
145 Объявляет — TArray<FBox> ImportanceVolumes;
147 Цикл — for (TObjectIterator<ALightmassImportanceVolume> It; It; ++It)
149   Объявляет — ALightmassImportanceVolume* LMIVolume = *It;
150   Если (GPULightmass->World->ContainsActor(LMIVolume) && IsValid(LMIVolume))
152     Обновляет CombinedImportanceVolume операцией += с LMIVolume->GetComponentsBoundingBox(true)
153     Вызывает ImportanceVolumes.Add(LMIVolume->GetComponentsBoundingBox(true))
157 Если (CombinedImportanceVolume.GetExtent().SizeSquared() == 0)
159   Объявляет — float MinimumImportanceVolumeExtentWithoutWarning = 0.0f;
160   Вызывает verify(GConfig->GetFloat(TEXT("DevOptions.StaticLightingSceneConstants"), TEXT("MinimumImportanceVolumeExtentWithoutWarning"), MinimumImportanceVolumeExtentWithoutWarning, GLightmassIni))
162   Объявляет — FBox AutomaticImportanceVolumeBounds(ForceInit);
164   Перебор — for (FGeometryAndItsArray GeomIt : Geometries)
166     Объявляет — FGeometry& Geometry = GeomIt.GetGeometry();
168     Если (Geometry.bCastShadow)
170       Обновляет AutomaticImportanceVolumeBounds операцией += с Geometry.WorldBounds.GetBox()
174   Объявляет — FBox ReasonableSceneBounds = AutomaticImportanceVolumeBounds;
175   Если (ReasonableSceneBounds.GetExtent().SizeSquared() > (MinimumImportanceVolumeExtentWithoutWarning * MinimumImportanceVolumeExtentWithoutWarning))
178     Вызывает FMessageLog("LightingResults").PerformanceWarning(LOCTEXT("LightmassError_MissingImportanceVolume", "No importance volume found and the scene is so large that the automatically synthesized volume will not yield good results.  Please add a tightly bounding lightmass importance volume to optimize your scene's quality and lighting build times."))
181     Записывает в ReasonableSceneBounds значение FBox(ReasonableSceneBounds.GetCenter() - MinimumImportanceVolumeExtentWithoutWarning, ReasonableSceneBounds.GetCenter() + MinimumImportanceVolumeExtentWithoutWarning)
183   Иначе
187     Вызывает UE_LOGF(LogGPULightmass, Warning, "No importance volume found, so the scene bounding box was used.  You can optimize your scene's quality and lighting build times by adding importance volumes.")
189     Объявляет — float AutomaticImportanceVolumeExpandBy = 0.0f;
190     Вызывает verify(GConfig->GetFloat(TEXT("DevOptions.StaticLightingSceneConstants"), TEXT("AutomaticImportanceVolumeExpandBy"), AutomaticImportanceVolumeExpandBy, GLightmassIni))
193     Записывает в ReasonableSceneBounds значение ReasonableSceneBounds.ExpandBy(AutomaticImportanceVolumeExpandBy)
196   Записывает в CombinedImportanceVolume значение ReasonableSceneBounds
197   Вызывает ImportanceVolumes.Add(ReasonableSceneBounds)
200 Вызывает ENQUEUE_RENDER_COMMAND(UpdateLIVs)([&RenderState = RenderState, CombinedImportanceVolume, ImportanceVolumes](FRHICommandList&) mutable { RenderState.CombinedImportanceVolume = CombinedImportanceVolume; RenderState.ImportanceVolumes = ImportanceVolumes; })
```

<a id="sym-246051"></a>

## GPULightmass::FScene::GatherImportanceVolumes::__anona7f016e70202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 200 · function

```
GPULightmass::FScene::GatherImportanceVolumes::__anona7f016e70202(FRHICommandList&)
```

Лямбда AST · строки 200–203

```
200 Захват лямбды — [&RenderState = RenderState, CombinedImportanceVolume, ImportanceVolumes]
201 Записывает в RenderState.CombinedImportanceVolume значение CombinedImportanceVolume
202 Записывает в RenderState.ImportanceVolumes значение ImportanceVolumes
```

<a id="sym-246052"></a>

## GPULightmass::FGeometryRange::begin

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 206 · function

```
FGeometryIterator GPULightmass::FGeometryRange::begin()
```

AST · строки 206–215

```
208 Объявляет — TArray<FGeometryArrayBase*> Arrays { &Scene.StaticMeshInstances, &Scene.InstanceGroups, &Scene.Landscapes };
209 Объявляет — int StartIndex = 0;
210 Цикл с условием — while (StartIndex < Arrays.Num() && Arrays[StartIndex]->Num() == 0)
212   Операция — StartIndex++
214 Возвращает FGeometryIterator { 0, Arrays, StartIndex }
```

<a id="sym-246053"></a>

## GPULightmass::FGeometryRange::end

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 217 · function

```
FGeometryIterator GPULightmass::FGeometryRange::end()
```

AST · строки 217–220

```
219 Возвращает FGeometryIterator { Scene.Landscapes.Num(), {&Scene.StaticMeshInstances, &Scene.InstanceGroups, &Scene.Landscapes}, 3 }
```

<a id="sym-246054"></a>

## GPULightmass::AddLightToLightmap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 222 · function

```
void GPULightmass::AddLightToLightmap(FLightmap & Lightmap,FLocalLightBuildInfo & Light)
```

AST · строки 222–238

```
227 Вызывает Lightmap.LightmapObject->LightGuids.Add(Light.GetComponentUObject()->LightGuid)
229 Если (Light.CastsStationaryShadow())
231   Операция — Lightmap.NumStationaryLightsPerShadowChannel[Light.ShadowMapChannel]++
232   Записывает в Lightmap.LightmapObject->bShadowChannelValid[Light.ShadowMapChannel] значение true
234   Записывает в Lightmap.LightmapObject->InvUniformPenumbraSize[Light.ShadowMapChannel] значение 1.0f / Light.GetComponentUObject()->GetUniformPenumbraSize()
```

<a id="sym-246055"></a>

## GPULightmass::RemoveLightFromLightmap

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 240 · function

```
void GPULightmass::RemoveLightFromLightmap(FLightmap & Lightmap,FLocalLightBuildInfo & Light)
```

AST · строки 240–256

```
244 Вызывает Lightmap.LightmapObject->LightGuids.Remove(Light.GetComponentUObject()->LightGuid)
246 Если (Light.CastsStationaryShadow())
248   Операция — Lightmap.NumStationaryLightsPerShadowChannel[Light.ShadowMapChannel]--
250   Если (Lightmap.NumStationaryLightsPerShadowChannel[Light.ShadowMapChannel] == 0)
252     Записывает в Lightmap.LightmapObject->bShadowChannelValid[Light.ShadowMapChannel] значение false
253     Записывает в Lightmap.LightmapObject->InvUniformPenumbraSize[Light.ShadowMapChannel] значение 1.0f
```

<a id="sym-246056"></a>

## GPULightmass::LightTypeInfo::GetLightComponentRegistration

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 271 · function

```
LightComponentRegistrationType & GPULightmass::LightTypeInfo::GetLightComponentRegistration(FLightScene & LightScene)
```

Границы Ctags · строки 271–274

```
273 Возвращает LightScene.RegisteredDirectionalLightComponentUObjects
```

<a id="sym-246057"></a>

## GPULightmass::LightTypeInfo::GetLightArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 277 · function

```
LightArrayType & GPULightmass::LightTypeInfo::GetLightArray(FLightScene & LightScene)
```

Границы Ctags · строки 277–280

```
279 Возвращает LightScene.DirectionalLights
```

<a id="sym-246058"></a>

## GPULightmass::LightTypeInfo::GetLightRenderStateArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 283 · function

```
LightRenderStateArrayType & GPULightmass::LightTypeInfo::GetLightRenderStateArray(FLightSceneRenderState & LightSceneRenderState)
```

Границы Ctags · строки 283–286

```
285 Возвращает LightSceneRenderState.DirectionalLights
```

<a id="sym-246059"></a>

## GPULightmass::LightTypeInfo::GetLightComponentRegistration

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 298 · function

```
LightComponentRegistrationType & GPULightmass::LightTypeInfo::GetLightComponentRegistration(FLightScene & LightScene)
```

Границы Ctags · строки 298–301

```
300 Возвращает LightScene.RegisteredPointLightComponentUObjects
```

<a id="sym-246060"></a>

## GPULightmass::LightTypeInfo::GetLightArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 304 · function

```
LightArrayType & GPULightmass::LightTypeInfo::GetLightArray(FLightScene & LightScene)
```

Границы Ctags · строки 304–307

```
306 Возвращает LightScene.PointLights
```

<a id="sym-246061"></a>

## GPULightmass::LightTypeInfo::GetLightRenderStateArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 310 · function

```
LightRenderStateArrayType & GPULightmass::LightTypeInfo::GetLightRenderStateArray(FLightSceneRenderState & LightSceneRenderState)
```

Границы Ctags · строки 310–313

```
312 Возвращает LightSceneRenderState.PointLights
```

<a id="sym-246062"></a>

## GPULightmass::LightTypeInfo::GetLightComponentRegistration

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 325 · function

```
LightComponentRegistrationType & GPULightmass::LightTypeInfo::GetLightComponentRegistration(FLightScene & LightScene)
```

Границы Ctags · строки 325–328

```
327 Возвращает LightScene.RegisteredSpotLightComponentUObjects
```

<a id="sym-246063"></a>

## GPULightmass::LightTypeInfo::GetLightArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 331 · function

```
LightArrayType & GPULightmass::LightTypeInfo::GetLightArray(FLightScene & LightScene)
```

Границы Ctags · строки 331–334

```
333 Возвращает LightScene.SpotLights
```

<a id="sym-246064"></a>

## GPULightmass::LightTypeInfo::GetLightRenderStateArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 337 · function

```
LightRenderStateArrayType & GPULightmass::LightTypeInfo::GetLightRenderStateArray(FLightSceneRenderState & LightSceneRenderState)
```

Границы Ctags · строки 337–340

```
339 Возвращает LightSceneRenderState.SpotLights
```

<a id="sym-246065"></a>

## GPULightmass::LightTypeInfo::GetLightComponentRegistration

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 352 · function

```
LightComponentRegistrationType & GPULightmass::LightTypeInfo::GetLightComponentRegistration(FLightScene & LightScene)
```

Границы Ctags · строки 352–355

```
354 Возвращает LightScene.RegisteredRectLightComponentUObjects
```

<a id="sym-246066"></a>

## GPULightmass::LightTypeInfo::GetLightArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 358 · function

```
LightArrayType & GPULightmass::LightTypeInfo::GetLightArray(FLightScene & LightScene)
```

Границы Ctags · строки 358–361

```
360 Возвращает LightScene.RectLights
```

<a id="sym-246067"></a>

## GPULightmass::LightTypeInfo::GetLightRenderStateArray

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 364 · function

```
LightRenderStateArrayType & GPULightmass::LightTypeInfo::GetLightRenderStateArray(FLightSceneRenderState & LightSceneRenderState)
```

Границы Ctags · строки 364–367

```
366 Возвращает LightSceneRenderState.RectLights
```

<a id="sym-246068"></a>

## GPULightmass::FScene::AddLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 371 · function

```
void GPULightmass::FScene::AddLight(LightComponentType * LightComponent)
```

AST · строки 371–482

```
373 Если (LightTypeInfo<LightComponentType>::GetLightComponentRegistration(LightScene).Contains(LightComponent))
375   Завершает вызов без значения
378 Объявляет — const bool bCastStationaryShadows = LightComponent->CastShadows && LightComponent->CastStaticShadows && LightComponent->Mobility == EComponentMobility::Stationary;
380 Если (bCastStationaryShadows)
382   Если (LightComponent->PreviewShadowMapChannel == INDEX_NONE)
384     Вызывает UE_LOGF(LogGPULightmass, Log, "Ignoring light with ShadowMapChannel == -1 (probably in the middle of SpawnActor)")
385     Завершает вызов без значения
389 Объявляет — typename LightTypeInfo<LightComponentType>::BuildInfoType Light(LightComponent);
391 Объявляет — typename LightTypeInfo<LightComponentType>::LightRefType LightRef = LightTypeInfo<LightComponentType>::GetLightArray(LightScene).Emplace(MoveTemp(Light));
392 Вызывает LightTypeInfo<LightComponentType>::GetLightComponentRegistration(LightScene).Add(LightComponent, LightRef)
394 Объявляет — typename LightTypeInfo<LightComponentType>::RenderStateType LightRenderState(LightComponent);
395 Записывает в LightRenderState.LightComponentMapBuildData значение LightRef->LightComponentMapBuildData
397 Объявляет — TArray<FPrimitiveSceneProxy*> SceneProxiesToUpdateOnRenderThread;
398 Объявляет — TArray<FGeometryRenderStateToken> RelevantGeometriesToUpdateOnRenderThread;
400 Перебор — for (FGeometryAndItsArray GeomIt : Geometries)
402   Объявляет — FGeometry& Geometry = GeomIt.GetGeometry();
404   Если (LightRef->AffectsBounds(Geometry.WorldBounds))
406     Если (LightRef->CastsStationaryShadow())
408       Вызывает RelevantGeometriesToUpdateOnRenderThread.Add({ GeomIt.Index, GeomIt.Array.GetRenderStateArray() })
411     Перебор — for (FLightmapRef& Lightmap : Geometry.LODLightmaps)
413       Если (Lightmap.IsValid())
415         Вызывает AddLightToLightmap(Lightmap.GetReference_Unsafe(), LightRef.GetReference_Unsafe())
419     Если (Geometry.GetComponentUObject()->SceneProxy)
421       Вызывает SceneProxiesToUpdateOnRenderThread.Add(Geometry.GetComponentUObject()->SceneProxy)
426 Если (LightRef->CastsStationaryShadow())
428   Вызывает GatherImportanceVolumes()
431 Вызывает ENQUEUE_RENDER_COMMAND(UpdateStaticLightingBufferCmd)( [SceneProxiesToUpdateOnRenderThread = MoveTemp(SceneProxiesToUpdateOnRenderThread)](FRHICommandListImmediate& RHICmdList) { for (FPrimitiveSceneProxy* SceneProxy : SceneProxiesToUpdateOnRenderThread) { FPrimitiveSceneInfo* PrimitiveSceneInfo = SceneProxy->GetPrimitiveSceneInfo(); if (PrimitiveSceneInfo && PrimitiveSceneInfo->IsIndexValid()) { PrimitiveSceneInfo->RequestGPUSceneUpdate(EPrimitiveDirtyState::ChangedStaticLighting); } } })
444 Вызывает ENQUEUE_RENDER_COMMAND(RenderThreadUpdate)( [ &RenderState = RenderState, LightRenderState = MoveTemp(LightRenderState), RelevantGeometriesToUpdateOnRenderThread, bShouldRenderStaticShadowDepthMap = LightRef->CastsStationaryShadow(), &StaticShadowDepthMap = LightComponent->StaticShadowDepthMap, DepthMapPtr = &LightRef->LightComponentMapBuildData->DepthMap ](FRHICommandListImmediate& RHICmdList) mutable { typename LightTypeInfo<LightComponentType>::RenderStateRefType LightRenderStateRef = LightTypeInfo<LightComponentType>::GetLightRenderStateArray(RenderState.LightSceneRenderState).Emplace(MoveTemp(LightRenderState)); LightRenderStateRef->RenderThreadInit(); if (bShouldRenderStaticShadowDepthMap) { LightRenderStateRef->RenderStaticShadowDepthMap(RHICmdList, RenderState); StaticShadowDepthMap.Data = DepthMapPtr; StaticShadowDepthMap.InitRHI(RHICmdList); } for (FGeometryRenderStateToken Token : RelevantGeometriesToUpdateOnRenderThread) { for (FLightmapRenderStateRef& Lightmap : Token.RenderStateArray->Get(Token.ElementId).LODLightmapRenderStates) { if (Lightmap.IsValid()) { Lightmap->AddRelevantLight(LightRenderStateRef); } } } })
477 Вызывает ENQUEUE_RENDER_COMMAND(InvalidateRevision)([&RenderState = RenderState](FRHICommandListImmediate& RHICmdList) { RenderState.LightmapRenderer->BumpRevision(); RenderState.VolumetricLightmapRenderer->FrameNumber = 0; RenderState.VolumetricLightmapRenderer->SamplesTaken = 0; })
```

<a id="sym-246069"></a>

## GPULightmass::FScene::AddLight::__anona7f016e70302

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 433 · function

```
GPULightmass::FScene::AddLight::__anona7f016e70302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 433–442

```
432 Захват лямбды — [SceneProxiesToUpdateOnRenderThread = MoveTemp(SceneProxiesToUpdateOnRenderThread)]
434 Перебор — for (FPrimitiveSceneProxy* SceneProxy : SceneProxiesToUpdateOnRenderThread)
436   Объявляет — FPrimitiveSceneInfo* PrimitiveSceneInfo = SceneProxy->GetPrimitiveSceneInfo();
437   Если (PrimitiveSceneInfo && PrimitiveSceneInfo->IsIndexValid())
439     Вызывает PrimitiveSceneInfo->RequestGPUSceneUpdate(EPrimitiveDirtyState::ChangedStaticLighting)
```

<a id="sym-246070"></a>

## GPULightmass::FScene::AddLight::__anona7f016e70402

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 453 · function

```
GPULightmass::FScene::AddLight::__anona7f016e70402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 453–475

```
445 Захват лямбды — [ &RenderState = RenderState, LightRenderState = MoveTemp(LightRenderState), RelevantGeometriesToUpdateOnRenderThread, bShouldRenderStaticShadowDepthMap = LightRef->CastsStationaryShadow(), &StaticShadowDepthMap = LightComponent->StaticShadowDepthMap, DepthMapPtr = &LightRef->LightComponentMapBuildData->DepthMap ]
454 Объявляет — typename LightTypeInfo<LightComponentType>::RenderStateRefType LightRenderStateRef = LightTypeInfo<LightComponentType>::GetLightRenderStateArray(RenderState.LightSceneRenderState).Emplace(MoveTemp(LightRenderState));
456 Вызывает LightRenderStateRef->RenderThreadInit()
458 Если (bShouldRenderStaticShadowDepthMap)
460   Вызывает LightRenderStateRef->RenderStaticShadowDepthMap(RHICmdList, RenderState)
461   Записывает в StaticShadowDepthMap.Data значение DepthMapPtr
462   Вызывает StaticShadowDepthMap.InitRHI(RHICmdList)
465 Перебор — for (FGeometryRenderStateToken Token : RelevantGeometriesToUpdateOnRenderThread)
467   Перебор — for (FLightmapRenderStateRef& Lightmap : Token.RenderStateArray->Get(Token.ElementId).LODLightmapRenderStates)
469     Если (Lightmap.IsValid())
471       Вызывает Lightmap->AddRelevantLight(LightRenderStateRef)
```

<a id="sym-246071"></a>

## GPULightmass::FScene::AddLight::__anona7f016e70502

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 477 · function

```
GPULightmass::FScene::AddLight::__anona7f016e70502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 477–481

```
477 Захват лямбды — [&RenderState = RenderState]
478 Вызывает RenderState.LightmapRenderer->BumpRevision()
479 Записывает в RenderState.VolumetricLightmapRenderer->FrameNumber значение 0
480 Записывает в RenderState.VolumetricLightmapRenderer->SamplesTaken значение 0
```

<a id="sym-246072"></a>

## GPULightmass::FScene::RemoveLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 490 · function

```
void GPULightmass::FScene::RemoveLight(LightComponentType * PointLightComponent)
```

AST · строки 490–575

```
492 Если (!LightTypeInfo<LightComponentType>::GetLightComponentRegistration(LightScene).Contains(PointLightComponent))
494   Завершает вызов без значения
497 Объявляет — typename LightTypeInfo<LightComponentType>::LightRefType Light = LightTypeInfo<LightComponentType>::GetLightComponentRegistration(LightScene)[PointLightComponent];
499 Объявляет — TArray<FPrimitiveSceneProxy*> SceneProxiesToUpdateOnRenderThread;
500 Объявляет — TArray<FGeometryRenderStateToken> RelevantGeometriesToUpdateOnRenderThread;
502 Перебор — for (FGeometryAndItsArray GeomIt : Geometries)
504   Объявляет — FGeometry& Geometry = GeomIt.GetGeometry();
506   Если (Light->AffectsBounds(Geometry.WorldBounds))
508     Если (Light->bStationary)
510       Вызывает RelevantGeometriesToUpdateOnRenderThread.Add({ GeomIt.Index, GeomIt.Array.GetRenderStateArray() })
513     Перебор — for (FLightmapRef& Lightmap : Geometry.LODLightmaps)
515       Если (Lightmap.IsValid())
517         Вызывает RemoveLightFromLightmap(Lightmap.GetReference_Unsafe(), Light)
521     Если (Geometry.GetComponentUObject()->SceneProxy)
523       Вызывает SceneProxiesToUpdateOnRenderThread.Add(Geometry.GetComponentUObject()->SceneProxy)
528 Вызывает ENQUEUE_RENDER_COMMAND(UpdateStaticLightingBufferCmd)( [SceneProxiesToUpdateOnRenderThread = MoveTemp(SceneProxiesToUpdateOnRenderThread)](FRHICommandListImmediate& RHICmdList) { for (FPrimitiveSceneProxy* SceneProxy : SceneProxiesToUpdateOnRenderThread) { FPrimitiveSceneInfo* PrimitiveSceneInfo = SceneProxy->GetPrimitiveSceneInfo(); if (PrimitiveSceneInfo && PrimitiveSceneInfo->IsIndexValid()) { PrimitiveSceneInfo->RequestGPUSceneUpdate(EPrimitiveDirtyState::ChangedStaticLighting); } } })
541 Объявляет — int32 ElementId = Light.GetElementId();
542 Вызывает LightTypeInfo<LightComponentType>::GetLightArray(LightScene).RemoveAt(ElementId)
543 Вызывает LightTypeInfo<LightComponentType>::GetLightComponentRegistration(LightScene).Remove(PointLightComponent)
545 Вызывает ENQUEUE_RENDER_COMMAND(RenderThreadUpdate)( [ &RenderState = RenderState, RelevantGeometriesToUpdateOnRenderThread, ElementId ](FRHICommandListImmediate& RHICmdList) mutable { typename LightTypeInfo<LightComponentType>::RenderStateRefType LightRenderStateRef(LightTypeInfo<LightComponentType>::GetLightRenderStateArray(RenderState.LightSceneRenderState).Elements[ElementId], LightTypeInfo<LightComponentType>::GetLightRenderStateArray(RenderState.LightSceneRenderState)); LightRenderStateRef->RenderThreadFinalize(); for (FGeometryRenderStateToken Token : RelevantGeometriesToUpdateOnRenderThread) { for (FLightmapRenderStateRef& Lightmap : Token.RenderStateArray->Get(Token.ElementId).LODLightmapRenderStates) { if (Lightmap.IsValid()) { Lightmap->RemoveRelevantLight(LightRenderStateRef); } } } LightTypeInfo<LightComponentType>::GetLightRenderStateArray(RenderState.LightSceneRenderState).RemoveAt(ElementId); })
570 Вызывает ENQUEUE_RENDER_COMMAND(InvalidateRevision)([&RenderState = RenderState](FRHICommandListImmediate& RHICmdList) { RenderState.LightmapRenderer->BumpRevision(); RenderState.VolumetricLightmapRenderer->FrameNumber = 0; RenderState.VolumetricLightmapRenderer->SamplesTaken = 0; })
```

<a id="sym-246073"></a>

## GPULightmass::FScene::RemoveLight::__anona7f016e70602

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 530 · function

```
GPULightmass::FScene::RemoveLight::__anona7f016e70602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 530–539

```
529 Захват лямбды — [SceneProxiesToUpdateOnRenderThread = MoveTemp(SceneProxiesToUpdateOnRenderThread)]
531 Перебор — for (FPrimitiveSceneProxy* SceneProxy : SceneProxiesToUpdateOnRenderThread)
533   Объявляет — FPrimitiveSceneInfo* PrimitiveSceneInfo = SceneProxy->GetPrimitiveSceneInfo();
534   Если (PrimitiveSceneInfo && PrimitiveSceneInfo->IsIndexValid())
536     Вызывает PrimitiveSceneInfo->RequestGPUSceneUpdate(EPrimitiveDirtyState::ChangedStaticLighting)
```

<a id="sym-246074"></a>

## GPULightmass::FScene::RemoveLight::__anona7f016e70702

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 551 · function

```
GPULightmass::FScene::RemoveLight::__anona7f016e70702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 551–568

```
546 Захват лямбды — [ &RenderState = RenderState, RelevantGeometriesToUpdateOnRenderThread, ElementId ]
552 Объявляет — typename LightTypeInfo<LightComponentType>::RenderStateRefType LightRenderStateRef(LightTypeInfo<LightComponentType>::GetLightRenderStateArray(RenderState.LightSceneRenderState).Elements[ElementId], LightTypeInfo<LightComponentType>::GetLightRenderStateArray(RenderState.LightSceneRenderState));
554 Вызывает LightRenderStateRef->RenderThreadFinalize()
556 Перебор — for (FGeometryRenderStateToken Token : RelevantGeometriesToUpdateOnRenderThread)
558   Перебор — for (FLightmapRenderStateRef& Lightmap : Token.RenderStateArray->Get(Token.ElementId).LODLightmapRenderStates)
560     Если (Lightmap.IsValid())
562       Вызывает Lightmap->RemoveRelevantLight(LightRenderStateRef)
567 Вызывает LightTypeInfo<LightComponentType>::GetLightRenderStateArray(RenderState.LightSceneRenderState).RemoveAt(ElementId)
```

<a id="sym-246075"></a>

## GPULightmass::FScene::RemoveLight::__anona7f016e70802

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 570 · function

```
GPULightmass::FScene::RemoveLight::__anona7f016e70802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 570–574

```
570 Захват лямбды — [&RenderState = RenderState]
571 Вызывает RenderState.LightmapRenderer->BumpRevision()
572 Записывает в RenderState.VolumetricLightmapRenderer->FrameNumber значение 0
573 Записывает в RenderState.VolumetricLightmapRenderer->SamplesTaken значение 0
```

<a id="sym-246076"></a>

## GPULightmass::FScene::HasLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 583 · function

```
bool GPULightmass::FScene::HasLight(LightComponentType * PointLightComponent)
```

AST · строки 583–586

```
585 Возвращает LightTypeInfo<LightComponentType>::GetLightComponentRegistration(LightScene).Contains(PointLightComponent)
```

<a id="sym-246077"></a>

## GPULightmass::FScene::AddLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 593 · function

```
void GPULightmass::FScene::AddLight(USkyLightComponent * SkyLight)
```

AST · строки 593–648

```
595 Если (LightScene.SkyLight.IsSet() && LightScene.SkyLight->ComponentUObject == SkyLight)
597   Завершает вызов без значения
600 Если (!SkyLight->GetProcessedSkyTexture())
602   Вызывает UE_LOGF(LogGPULightmass, Log, "Skipping skylight with empty cubemap")
603   Завершает вызов без значения
606 Если (LightScene.SkyLight.IsSet())
608   Вызывает UE_LOGF(LogGPULightmass, Log, "Warning: trying to add more than one skylight - removing the old one")
609   Вызывает RemoveLight(LightScene.SkyLight->ComponentUObject)
612 Объявляет — int32 LightId = INDEX_NONE;
614 Объявляет — FSkyLightBuildInfo NewSkyLight;
615 Записывает в NewSkyLight.ComponentUObject значение SkyLight
616 Записывает в NewSkyLight.bStationary значение SkyLight->Mobility == EComponentMobility::Stationary
617 Записывает в NewSkyLight.bCastShadow значение SkyLight->CastShadows && SkyLight->CastStaticShadows
619 Записывает в LightScene.SkyLight значение MoveTemp(NewSkyLight)
621 Объявляет — FSkyLightRenderState NewSkyLightRenderState;
622 Записывает в NewSkyLightRenderState.bStationary значение SkyLight->Mobility == EComponentMobility::Stationary
623 Записывает в NewSkyLightRenderState.bCastShadow значение SkyLight->CastShadows && SkyLight->CastStaticShadows
624 Записывает в NewSkyLightRenderState.Color значение SkyLight->GetLightColor() * SkyLight->Intensity
625 Записывает в NewSkyLightRenderState.TextureDimensions значение FIntPoint(SkyLight->GetProcessedSkyTexture()->GetSizeX(), SkyLight->GetProcessedSkyTexture()->GetSizeY())
626 Записывает в NewSkyLightRenderState.IrradianceEnvironmentMap значение SkyLight->GetIrradianceEnvironmentMap()
628 Вызывает ENQUEUE_RENDER_COMMAND(AddLightRenderState)( [&RenderState = RenderState, NewSkyLightRenderState = MoveTemp(NewSkyLightRenderState), ProcessedSkyTexture = SkyLight->GetProcessedSkyTexture(), FeatureLevel = FeatureLevel](FRHICommandListImmediate& RHICmdList) mutable { // Dereferencing ProcessedSkyTexture must be deferred onto render thread NewSkyLightRenderState.ProcessedTexture = ProcessedSkyTexture->TextureRHI; NewSkyLightRenderState.ProcessedTextureSampler = ProcessedSkyTexture->SamplerStateRHI; NewSkyLightRenderState.SkyIrradianceEnvironmentMap.Initialize(RHICmdList, TEXT("SkyIrradianceEnvironmentMap"), sizeof(FVector4f), 7); NewSkyLightRenderState.PrepareSkyTexture(RHICmdList, FeatureLevel); // Set the captured environment map data void* DataPtr = RHICmdList.LockBuffer(NewSkyLightRenderState.SkyIrradianceEnvironmentMap.Buffer, 0, NewSkyLightRenderState.SkyIrradianceEnvironmentMap.NumBytes, RLM_WriteOnly); SetupSkyIrradianceEnvironmentMapConstantsFromSkyIrradiance((FVector4f*)DataPtr, NewSkyLightRenderState.IrradianceEnvironmentMap); RHICmdList.UnlockBuffer(NewSkyLightRenderState.SkyIrradianceEnvironmentMap.Buffer); RenderState.LightSceneRenderState.SkyLight = MoveTemp(NewSkyLightRenderState); RenderState.LightmapRenderer->BumpRevision(); })
```

<a id="sym-246078"></a>

## GPULightmass::FScene::AddLight::__anona7f016e70902

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 630 · function

```
GPULightmass::FScene::AddLight::__anona7f016e70902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 630–647

```
629 Захват лямбды — [&RenderState = RenderState, NewSkyLightRenderState = MoveTemp(NewSkyLightRenderState), ProcessedSkyTexture = SkyLight->GetProcessedSkyTexture(), FeatureLevel = FeatureLevel]
632 Записывает в NewSkyLightRenderState.ProcessedTexture значение ProcessedSkyTexture->TextureRHI
633 Записывает в NewSkyLightRenderState.ProcessedTextureSampler значение ProcessedSkyTexture->SamplerStateRHI
635 Вызывает NewSkyLightRenderState.SkyIrradianceEnvironmentMap.Initialize(RHICmdList, TEXT("SkyIrradianceEnvironmentMap"), sizeof(FVector4f), 7)
637 Вызывает NewSkyLightRenderState.PrepareSkyTexture(RHICmdList, FeatureLevel)
640 Объявляет — void* DataPtr = RHICmdList.LockBuffer(NewSkyLightRenderState.SkyIrradianceEnvironmentMap.Buffer, 0, NewSkyLightRenderState.SkyIrradianceEnvironmentMap.NumBytes, RLM_WriteOnly);
641 Вызывает SetupSkyIrradianceEnvironmentMapConstantsFromSkyIrradiance((FVector4f*)DataPtr, NewSkyLightRenderState.IrradianceEnvironmentMap)
642 Вызывает RHICmdList.UnlockBuffer(NewSkyLightRenderState.SkyIrradianceEnvironmentMap.Buffer)
644 Записывает в RenderState.LightSceneRenderState.SkyLight значение MoveTemp(NewSkyLightRenderState)
646 Вызывает RenderState.LightmapRenderer->BumpRevision()
```

<a id="sym-246079"></a>

## GPULightmass::FScene::RemoveLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 650 · function

```
void GPULightmass::FScene::RemoveLight(USkyLightComponent * SkyLight)
```

AST · строки 650–668

```
652 Если (!LightScene.SkyLight.IsSet() || LightScene.SkyLight->ComponentUObject != SkyLight)
654   Завершает вызов без значения
657 Вызывает check(LightScene.SkyLight.IsSet())
659 Вызывает LightScene.SkyLight.Reset()
661 Вызывает ENQUEUE_RENDER_COMMAND(RemoveLightRenderState)( [&RenderState = RenderState](FRHICommandListImmediate& RHICmdList) mutable { RenderState.LightSceneRenderState.SkyLight.Reset(); RenderState.LightmapRenderer->BumpRevision(); })
```

<a id="sym-246080"></a>

## GPULightmass::FScene::RemoveLight::__anona7f016e70a02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 663 · function

```
GPULightmass::FScene::RemoveLight::__anona7f016e70a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 663–667

```
662 Захват лямбды — [&RenderState = RenderState]
664 Вызывает RenderState.LightSceneRenderState.SkyLight.Reset()
666 Вызывает RenderState.LightmapRenderer->BumpRevision()
```

<a id="sym-246081"></a>

## GPULightmass::FScene::OnSkyAtmosphereModified

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 670 · function

```
void GPULightmass::FScene::OnSkyAtmosphereModified()
```

Передаёт управление ConditionalTriggerSkyLightRecapture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 670–673

```
672 Вызывает ConditionalTriggerSkyLightRecapture()
```

<a id="sym-246082"></a>

## GPULightmass::FScene::ConditionalTriggerSkyLightRecapture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 675 · function

```
void GPULightmass::FScene::ConditionalTriggerSkyLightRecapture()
```

AST · строки 675–686

```
677 Если (LightScene.SkyLight.IsSet())
679   Объявляет — USkyLightComponent* SkyLight = LightScene.SkyLight->ComponentUObject;
680   Если (SkyLight->SourceType == SLS_CapturedScene || SkyLight->bRealTimeCapture)
682     Вызывает SkyLight->SetCaptureIsDirty()
683     Вызывает SkyLight->UpdateSkyCaptureContents(SkyLight->GetWorld())
```

<a id="sym-246083"></a>

## GPULightmass::AddAllPossiblyRelevantLightsToGeometry

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 689 · function

```
TArray<int32> GPULightmass::AddAllPossiblyRelevantLightsToGeometry(TEntityArray<LightType> & LightArray,GeometryRefType Instance)
```

AST · строки 689–716

```
694 Объявляет — TArray<int32> RelevantLightsToAddOnRenderThread;
696 Перебор — for (LightType& Light : LightArray.Elements)
698   Если (Light.AffectsBounds(Instance->WorldBounds))
700     Если (Light.CastsStationaryShadow())
702       Вызывает RelevantLightsToAddOnRenderThread.Add(&Light - LightArray.Elements.GetData())
705     Перебор — for (FLightmapRef& Lightmap : Instance->LODLightmaps)
707       Если (Lightmap.IsValid())
709         Вызывает AddLightToLightmap(Lightmap.GetReference_Unsafe(), Light)
715 Возвращает RelevantLightsToAddOnRenderThread
```

<a id="sym-246084"></a>

## GPULightmass::FScene::AddGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 718 · function

```
void GPULightmass::FScene::AddGeometryInstanceFromComponent(UStaticMeshComponent * InComponent)
```

AST · строки 718–885

```
720 Если (RegisteredStaticMeshComponentUObjects.Contains(InComponent))
722   Завершает вызов без значения
725 Объявляет — FStaticMeshInstanceRef Instance = StaticMeshInstances.Emplace(InComponent);
726 Записывает в Instance->WorldBounds значение InComponent->Bounds
727 Записывает в Instance->bCastShadow значение InComponent->CastShadow && InComponent->bCastStaticShadow
728 Записывает в Instance->bLODsShareStaticLighting значение InComponent->GetStaticMesh()->CanLODsShareStaticLighting()
730 Вызывает RegisteredStaticMeshComponentUObjects.Add(InComponent, Instance)
732 Объявляет — const int32 SMCurrentMinLOD = InComponent->GetStaticMesh()->GetDefaultMinLOD();
733 Объявляет — int32 EffectiveMinLOD = InComponent->bOverrideMinLOD ? InComponent->MinLOD : SMCurrentMinLOD;
736 Объявляет — int FirstAvailableLOD = 0;
737 Цикл — for (; FirstAvailableLOD < InComponent->GetStaticMesh()->GetRenderData()->LODResources.Num(); FirstAvailableLOD++)
739   Если (InComponent->GetStaticMesh()->GetRenderData()->LODResources[FirstAvailableLOD].GetNumVertices() > 0)
741     Выходит из ближайшего цикла или switch — break;
745 Записывает в Instance->ClampedMinLOD значение FMath::Clamp(EffectiveMinLOD, FirstAvailableLOD, InComponent->GetStaticMesh()->GetRenderData()->LODResources.Num() - 1)
747 Вызывает Instance->AllocateLightmaps(Lightmaps)
749 Объявляет — FStaticMeshInstanceRenderState InstanceRenderState;
750 Записывает в InstanceRenderState.ComponentUObject значение Instance->ComponentUObject
751 Записывает в InstanceRenderState.RenderData значение Instance->ComponentUObject->GetStaticMesh()->GetRenderData()
752 Записывает в InstanceRenderState.LocalToWorld значение InComponent->GetRenderMatrix()
753 Записывает в InstanceRenderState.WorldBounds значение InComponent->Bounds
754 Записывает в InstanceRenderState.ActorPosition значение InComponent->GetActorPositionForRenderer()
755 Записывает в InstanceRenderState.LocalBounds значение InComponent->CalcBounds(FTransform::Identity)
756 Записывает в InstanceRenderState.bCastShadow значение InComponent->CastShadow && InComponent->bCastStaticShadow
757 Вызывает InstanceRenderState.LODOverrideColorVertexBuffers.AddZeroed(InComponent->GetStaticMesh()->GetRenderData()->LODResources.Num())
758 Вызывает InstanceRenderState.LODOverrideColorVFUniformBuffers.AddDefaulted(InComponent->GetStaticMesh()->GetRenderData()->LODResources.Num())
759 Записывает в InstanceRenderState.ClampedMinLOD значение Instance->ClampedMinLOD
761 Цикл — for (int32 LODIndex = Instance->ClampedMinLOD; LODIndex < FMath::Min(InComponent->LODData.Num(), InComponent->GetStaticMesh()->GetRenderData()->LODResources.Num()); LODIndex++)
763   Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = InComponent->LODData[LODIndex];
766   Если (ComponentLODInfo.OverrideVertexColors)
768     Объявляет — bool bBroken = false;
769     Цикл — for (int32 SectionIndex = 0; SectionIndex < InComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndex].Sections.Num(); SectionIndex++)
771       Объявляет — const FStaticMeshSection& Section = InComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndex].Sections[SectionIndex];
772       Если (Section.MaxVertexIndex >= ComponentLODInfo.OverrideVertexColors->GetNumVertices())
774         Записывает в bBroken значение true
775         Выходит из ближайшего цикла или switch — break;
778     Если (!bBroken)
780       Записывает в InstanceRenderState.LODOverrideColorVertexBuffers[LODIndex] значение ComponentLODInfo.OverrideVertexColors
785 Объявляет — TArray<FLightmapRenderState::Initializer> InstanceLightmapRenderStateInitializers;
787 Перебор — for (FLightmapRef& Lightmap : Instance->LODLightmaps)
789   Если (Lightmap.IsValid())
791     Вызывает Lightmap->CreateGameThreadResources()
793     Перебор — for (FDirectionalLightBuildInfo& DirectionalLight : LightScene.DirectionalLights.Elements)
795       Вызывает AddLightToLightmap(Lightmap.GetReference_Unsafe(), DirectionalLight)
799     Объявляет — FLightmapResourceCluster* ResourceCluster = Lightmap->ResourceCluster.Release();
801     Объявляет — FLightmapRenderState::Initializer Initializer { Lightmap->Name, Lightmap->Size, FMath::Min((int32)FMath::CeilLogTwo((uint32)FMath::Min(Lightmap->GetPaddedSizeInTiles().X, Lightmap->GetPaddedSizeInTiles().Y)), GPreviewLightmapMipmapMaxLevel), ResourceCluster, FVector4f(FVector2f(Lightmap->LightmapObject->CoordinateScale), FVector2f(Lightmap->LightmapObject->CoordinateBias)) };
809     Вызывает InstanceLightmapRenderStateInitializers.Add(MoveTemp(Initializer))
811   Иначе
813     Вызывает InstanceLightmapRenderStateInitializers.Add(FLightmapRenderState::Initializer {})
817 Объявляет — TArray<int32> RelevantPointLightsToAddOnRenderThread = AddAllPossiblyRelevantLightsToGeometry(LightScene.PointLights, Instance);
818 Объявляет — TArray<int32> RelevantSpotLightsToAddOnRenderThread = AddAllPossiblyRelevantLightsToGeometry(LightScene.SpotLights, Instance);
819 Объявляет — TArray<int32> RelevantRectLightsToAddOnRenderThread = AddAllPossiblyRelevantLightsToGeometry(LightScene.RectLights, Instance);
821 Вызывает ENQUEUE_RENDER_COMMAND(RenderThreadInit)( [ FeatureLevel = FeatureLevel, InstanceRenderState = MoveTemp(InstanceRenderState), InstanceLightmapRenderStateInitializers = MoveTemp(InstanceLightmapRenderStateInitializers), &RenderState = RenderState, RelevantPointLightsToAddOnRenderThread, RelevantSpotLightsToAddOnRenderThread, RelevantRectLightsToAddOnRenderThread ](FRHICommandListImmediate&) mutable { FStaticMeshInstanceRenderStateRef InstanceRenderStateRef = RenderState.StaticMeshInstanceRenderStates.Emplace(MoveTemp(InstanceRenderState)); for (int32 LODIndex = 0; LODIndex < InstanceLightmapRenderStateInitializers.Num(); LODIndex++) { FLightmapRenderState::Initializer& Initializer = InstanceLightmapRenderStateInitializers[LODIndex]; if (Initializer.IsValid()) { FLightmapRenderStateRef LightmapRenderState = RenderState.LightmapRenderStates.Emplace(Initializer, RenderState.StaticMeshInstanceRenderStates.CreateGeometryInstanceRef(InstanceRenderStateRef, LODIndex)); CreateLightmapPreviewVirtualTexture(LightmapRenderState, FeatureLevel, RenderState.LightmapRenderer.Get()); InstanceRenderStateRef->LODLightmapRenderStates.Emplace(LightmapRenderState); for (int32 ElementId : RelevantPointLightsToAddOnRenderThread) { LightmapRenderState->AddRelevantLight(FPointLightRenderStateRef(RenderState.LightSceneRenderState.PointLights.Elements[ElementId], RenderState.LightSceneRenderState.PointLights)); } for (int32 ElementId : RelevantSpotLightsToAddOnRenderThread) { LightmapRenderState->AddRelevantLight(FSpotLightRenderStateRef(RenderState.LightSceneRenderState.SpotLights.Elements[ElementId], RenderState.LightSceneRenderState.SpotLights)); } for (int32 ElementId : RelevantRectLightsToAddOnRenderThread) { LightmapRenderState->AddRelevantLight(FRectLightRenderStateRef(RenderState.LightSceneRenderState.RectLights.Elements[ElementId], RenderState.LightSceneRenderState.RectLights)); } } else { InstanceRenderStateRef->LODLightmapRenderStates.Emplace(RenderState.LightmapRenderStates.CreateNullRef()); } } for (int32 LODIndex = InstanceRenderStateRef->ClampedMinLOD; LODIndex < InstanceLightmapRenderStateInitializers.Num(); LODIndex++) { if (InstanceRenderStateRef->LODOverrideColorVertexBuffers[LODIndex] != nullptr) { const FLocalVertexFactory* LocalVF = &InstanceRenderStateRef->ComponentUObject->GetStaticMesh()->GetRenderData()->LODVertexFactories[LODIndex].VertexFactoryOverrideColorVertexBuffer; InstanceRenderStateRef->LODOverrideColorVFUniformBuffers[LODIndex] = CreateLocalVFUniformBuffer(LocalVF, LODIndex, InstanceRenderStateRef->LODOverrideColorVertexBuffers[LODIndex], 0, 0); } } RenderState.LightmapRenderer->BumpRevision(); RenderState.CachedRayTracingScene.Reset(); })
879 Записывает в bNeedsVoxelization значение true
881 Если (InComponent->GetWorld())
883   Вызывает InComponent->GetWorld()->SendAllEndOfFrameUpdates()
```

<a id="sym-246085"></a>

## GPULightmass::FScene::AddGeometryInstanceFromComponent::__anona7f016e70b02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 831 · function

```
GPULightmass::FScene::AddGeometryInstanceFromComponent::__anona7f016e70b02(FRHICommandListImmediate&)
```

Лямбда AST · строки 831–877

```
822 Захват лямбды — [ FeatureLevel = FeatureLevel, InstanceRenderState = MoveTemp(InstanceRenderState), InstanceLightmapRenderStateInitializers = MoveTemp(InstanceLightmapRenderStateInitializers), &RenderState = RenderState, RelevantPointLightsToAddOnRenderThread, RelevantSpotLightsToAddOnRenderThread, RelevantRectLightsToAddOnRenderThread ]
832 Объявляет — FStaticMeshInstanceRenderStateRef InstanceRenderStateRef = RenderState.StaticMeshInstanceRenderStates.Emplace(MoveTemp(InstanceRenderState));
834 Цикл — for (int32 LODIndex = 0; LODIndex < InstanceLightmapRenderStateInitializers.Num(); LODIndex++)
836   Объявляет — FLightmapRenderState::Initializer& Initializer = InstanceLightmapRenderStateInitializers[LODIndex];
837   Если (Initializer.IsValid())
839     Объявляет — FLightmapRenderStateRef LightmapRenderState = RenderState.LightmapRenderStates.Emplace(Initializer, RenderState.StaticMeshInstanceRenderStates.CreateGeometryInstanceRef(InstanceRenderStateRef, LODIndex));
840     Вызывает CreateLightmapPreviewVirtualTexture(LightmapRenderState, FeatureLevel, RenderState.LightmapRenderer.Get())
842     Вызывает InstanceRenderStateRef->LODLightmapRenderStates.Emplace(LightmapRenderState)
844     Перебор — for (int32 ElementId : RelevantPointLightsToAddOnRenderThread)
846       Вызывает LightmapRenderState->AddRelevantLight(FPointLightRenderStateRef(RenderState.LightSceneRenderState.PointLights.Elements[ElementId], RenderState.LightSceneRenderState.PointLights))
849     Перебор — for (int32 ElementId : RelevantSpotLightsToAddOnRenderThread)
851       Вызывает LightmapRenderState->AddRelevantLight(FSpotLightRenderStateRef(RenderState.LightSceneRenderState.SpotLights.Elements[ElementId], RenderState.LightSceneRenderState.SpotLights))
854     Перебор — for (int32 ElementId : RelevantRectLightsToAddOnRenderThread)
856       Вызывает LightmapRenderState->AddRelevantLight(FRectLightRenderStateRef(RenderState.LightSceneRenderState.RectLights.Elements[ElementId], RenderState.LightSceneRenderState.RectLights))
859   Иначе
861     Вызывает InstanceRenderStateRef->LODLightmapRenderStates.Emplace(RenderState.LightmapRenderStates.CreateNullRef())
865 Цикл — for (int32 LODIndex = InstanceRenderStateRef->ClampedMinLOD; LODIndex < InstanceLightmapRenderStateInitializers.Num(); LODIndex++)
867   Если (InstanceRenderStateRef->LODOverrideColorVertexBuffers[LODIndex] != nullptr)
869     Объявляет — const FLocalVertexFactory* LocalVF = &InstanceRenderStateRef->ComponentUObject->GetStaticMesh()->GetRenderData()->LODVertexFactories[LODIndex].VertexFactoryOverrideColorVertexBuffer;
870     Записывает в InstanceRenderStateRef->LODOverrideColorVFUniformBuffers[LODIndex] значение CreateLocalVFUniformBuffer(LocalVF, LODIndex, InstanceRenderStateRef->LODOverrideColorVertexBuffers[LODIndex], 0, 0)
874 Вызывает RenderState.LightmapRenderer->BumpRevision()
876 Вызывает RenderState.CachedRayTracingScene.Reset()
```

<a id="sym-246086"></a>

## GPULightmass::FScene::RemoveGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 887 · function

```
void GPULightmass::FScene::RemoveGeometryInstanceFromComponent(UStaticMeshComponent * InComponent)
```

AST · строки 887–927

```
889 Если (!RegisteredStaticMeshComponentUObjects.Contains(InComponent))
891   Завершает вызов без значения
894 Объявляет — FStaticMeshInstanceRef Instance = RegisteredStaticMeshComponentUObjects[InComponent];
895 Перебор — for (FLightmapRef& Lightmap : Instance->LODLightmaps)
897   Если (Lightmap.IsValid())
899     Вызывает Lightmaps.Remove(Lightmap)
903 Объявляет — int32 ElementId = Instance.GetElementId();
904 Вызывает StaticMeshInstances.RemoveAt(ElementId)
905 Вызывает RegisteredStaticMeshComponentUObjects.Remove(InComponent)
907 Вызывает ENQUEUE_RENDER_COMMAND(RenderThreadRemove)( [ElementId, &RenderState = RenderState](FRHICommandListImmediate&) mutable { for (FLightmapRenderStateRef& Lightmap : RenderState.StaticMeshInstanceRenderStates.Elements[ElementId].LODLightmapRenderStates) { if (Lightmap.IsValid()) { Lightmap->ReleasePreviewVirtualTexture(); RenderState.LightmapRenderStates.Remove(Lightmap); } } RenderState.StaticMeshInstanceRenderStates.RemoveAt(ElementId); RenderState.LightmapRenderer->BumpRevision(); RenderState.CachedRayTracingScene.Reset(); })
926 Записывает в bNeedsVoxelization значение true
```

<a id="sym-246087"></a>

## GPULightmass::FScene::RemoveGeometryInstanceFromComponent::__anona7f016e70c02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 909 · function

```
GPULightmass::FScene::RemoveGeometryInstanceFromComponent::__anona7f016e70c02(FRHICommandListImmediate&)
```

Лямбда AST · строки 909–924

```
908 Захват лямбды — [ElementId, &RenderState = RenderState]
910 Перебор — for (FLightmapRenderStateRef& Lightmap : RenderState.StaticMeshInstanceRenderStates.Elements[ElementId].LODLightmapRenderStates)
912   Если (Lightmap.IsValid())
914     Вызывает Lightmap->ReleasePreviewVirtualTexture()
915     Вызывает RenderState.LightmapRenderStates.Remove(Lightmap)
919 Вызывает RenderState.StaticMeshInstanceRenderStates.RemoveAt(ElementId)
921 Вызывает RenderState.LightmapRenderer->BumpRevision()
923 Вызывает RenderState.CachedRayTracingScene.Reset()
```

<a id="sym-246088"></a>

## GPULightmass::FScene::AddGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 929 · function

```
void GPULightmass::FScene::AddGeometryInstanceFromComponent(UInstancedStaticMeshComponent * InComponent)
```

AST · строки 929–1106

```
931 Если (InComponent->PerInstanceSMData.Num() == 0)
933   Завершает вызов без значения
936 Если (RegisteredInstancedStaticMeshComponentUObjects.Contains(InComponent))
938   Завершает вызов без значения
941 Объявляет — FInstanceGroupRef Instance = InstanceGroups.Emplace(InComponent);
942 Записывает в Instance->WorldBounds значение InComponent->Bounds
943 Записывает в Instance->bCastShadow значение InComponent->CastShadow && InComponent->bCastStaticShadow
945 Вызывает RegisteredInstancedStaticMeshComponentUObjects.Add(InComponent, Instance)
947 Если (InComponent->GetWorld())
949   Если (UHierarchicalInstancedStaticMeshComponent* HISMC = Cast<UHierarchicalInstancedStaticMeshComponent>(InComponent))
951     Вызывает HISMC->BuildTreeIfOutdated(false, true)
954   Вызывает InComponent->GetWorld()->SendAllEndOfFrameUpdates()
957 Вызывает Instance->AllocateLightmaps(Lightmaps)
959 Объявляет — TArray<FLightmapRenderState::Initializer> InstanceLightmapRenderStateInitializers;
961 Цикл — for (int32 LODIndex = 0; LODIndex < Instance->LODLightmaps.Num(); LODIndex++)
963   Объявляет — FLightmapRef& Lightmap = Instance->LODLightmaps[LODIndex];
965   Если (Lightmap.IsValid())
967     Вызывает Lightmap->CreateGameThreadResources()
970     Объявляет — int32 BaseLightMapWidth = Instance->LODPerInstanceLightmapSize[LODIndex].X;
971     Объявляет — int32 BaseLightMapHeight = Instance->LODPerInstanceLightmapSize[LODIndex].Y;
973     Объявляет — FVector2D Scale = FVector2D(BaseLightMapWidth - 2, BaseLightMapHeight - 2) / Lightmap->GetPaddedSize();
974     Записывает в Lightmap->LightmapObject->CoordinateScale значение Scale
975     Записывает в Lightmap->LightmapObject->CoordinateBias значение FVector2D(0, 0)
977     Объявляет — int32 InstancesPerRow = FMath::CeilToInt(FMath::Sqrt(static_cast<float>(InComponent->PerInstanceSMData.Num())));
978     Вызывает Lightmap->MeshMapBuildData->PerInstanceLightmapData.AddDefaulted(InComponent->PerInstanceSMData.Num())
979     Цикл — for (int32 GameThreadInstanceIndex = 0; GameThreadInstanceIndex < InComponent->PerInstanceSMData.Num(); GameThreadInstanceIndex++)
981       Объявляет — int32 RenderIndex = InComponent->GetRenderIndex(GameThreadInstanceIndex);
982       Если (RenderIndex != INDEX_NONE)
984         Объявляет — int32 X = RenderIndex % InstancesPerRow;
985         Объявляет — int32 Y = RenderIndex / InstancesPerRow;
986         Объявляет — FVector2f Bias = (FVector2f(X, Y) * FVector2f(BaseLightMapWidth, BaseLightMapHeight) + FVector2f(1, 1)) / Lightmap->GetPaddedSize();
987         Записывает в Lightmap->MeshMapBuildData->PerInstanceLightmapData[GameThreadInstanceIndex].LightmapUVBias значение Bias
988         Записывает в Lightmap->MeshMapBuildData->PerInstanceLightmapData[GameThreadInstanceIndex].ShadowmapUVBias значение Bias
993     Перебор — for (FDirectionalLightBuildInfo& DirectionalLight : LightScene.DirectionalLights.Elements)
995       Вызывает AddLightToLightmap(Lightmap.GetReference_Unsafe(), DirectionalLight)
999     Объявляет — FLightmapResourceCluster* ResourceCluster = Lightmap->ResourceCluster.Release();
1001     Объявляет — FLightmapRenderState::Initializer Initializer { Lightmap->Name, Lightmap->Size, FMath::Min((int32)FMath::CeilLogTwo((uint32)FMath::Min(Lightmap->GetPaddedSizeInTiles().X, Lightmap->GetPaddedSizeInTiles().Y)), GPreviewLightmapMipmapMaxLevel), ResourceCluster, FVector4f(FVector4(Lightmap->LightmapObject->CoordinateScale, Lightmap->LightmapObject->CoordinateBias)) };
1009     Вызывает InstanceLightmapRenderStateInitializers.Add(Initializer)
1011   Иначе
1013     Вызывает InstanceLightmapRenderStateInitializers.Add(FLightmapRenderState::Initializer{})
1017 Объявляет — FInstanceGroupRenderState InstanceRenderState;
1018 Записывает в InstanceRenderState.ComponentUObject значение Instance->ComponentUObject
1019 Записывает в InstanceRenderState.RenderData значение Instance->ComponentUObject->GetStaticMesh()->GetRenderData()
1020 Объявляет — FInstancedStaticMeshSceneProxyDesc ProxyDesc(Instance->ComponentUObject);
1021 Если (DoesPlatformUseInstancedStaticMeshVertexFactory(GMaxRHIShaderPlatform))
1023   Записывает в InstanceRenderState.InstancedRenderData значение MakeUnique<FInstancedStaticMeshRenderData>(&ProxyDesc, FeatureLevel)
1025 Записывает в InstanceRenderState.InstanceDataSceneProxy значение ProxyDesc.InstanceDataSceneProxy
1026 Записывает в InstanceRenderState.LocalToWorld значение InComponent->GetRenderMatrix()
1027 Записывает в InstanceRenderState.WorldBounds значение InComponent->Bounds
1028 Записывает в InstanceRenderState.ActorPosition значение InComponent->GetActorPositionForRenderer()
1029 Записывает в InstanceRenderState.LocalBounds значение InComponent->CalcBounds(FTransform::Identity)
1030 Записывает в InstanceRenderState.bCastShadow значение InComponent->CastShadow && InComponent->bCastStaticShadow
1032 Вызывает InstanceRenderState.ComponentUObject->SetBakedLightingDataChangedAll()
1034 Цикл — for (int32 LODIndex = 0; LODIndex < Instance->LODLightmaps.Num(); LODIndex++)
1036   Вызывает InstanceRenderState.LODPerInstanceLightmapSize.Add(Instance->LODPerInstanceLightmapSize[LODIndex])
1039 Объявляет — TArray<int32> RelevantPointLightsToAddOnRenderThread = AddAllPossiblyRelevantLightsToGeometry(LightScene.PointLights, Instance);
1040 Объявляет — TArray<int32> RelevantSpotLightsToAddOnRenderThread = AddAllPossiblyRelevantLightsToGeometry(LightScene.SpotLights, Instance);
1041 Объявляет — TArray<int32> RelevantRectLightsToAddOnRenderThread = AddAllPossiblyRelevantLightsToGeometry(LightScene.RectLights, Instance);
1043 Вызывает ENQUEUE_RENDER_COMMAND(RenderThreadInit)( [ FeatureLevel = FeatureLevel, InstanceRenderState = MoveTemp(InstanceRenderState), InstanceLightmapRenderStateInitializers = MoveTemp(InstanceLightmapRenderStateInitializers), &RenderState = RenderState, RelevantPointLightsToAddOnRenderThread, RelevantSpotLightsToAddOnRenderThread, RelevantRectLightsToAddOnRenderThread ](FRHICommandListImmediate& RHICmdList) mutable { if (InstanceRenderState.InstancedRenderData) { InstanceRenderState.InstancedRenderData->BindBuffersToVertexFactories(RHICmdList, nullptr); } if (FInstanceDataUpdateTaskInfo *TaskInfo = InstanceRenderState.InstanceDataSceneProxy->GetUpdateTaskInfo()) { TaskInfo->WaitForUpdateCompletion(); } InstanceRenderState.InstanceSceneDataBuffers = InstanceRenderState.InstanceDataSceneProxy->GeInstanceSceneDataBuffers(); InstanceRenderState.NumInstances = InstanceRenderState.InstanceSceneDataBuffers->GetNumInstances(); FInstanceGroupRenderStateRef InstanceRenderStateRef = RenderState.InstanceGroupRenderStates.Emplace(MoveTemp(InstanceRenderState)); for (int32 LODIndex = 0; LODIndex < InstanceLightmapRenderStateInitializers.Num(); LODIndex++) { FLightmapRenderState::Initializer& Initializer = InstanceLightmapRenderStateInitializers[LODIndex]; if (Initializer.IsValid()) { FLightmapRenderStateRef LightmapRenderState = RenderState.LightmapRenderStates.Emplace(Initializer, RenderState.InstanceGroupRenderStates.CreateGeometryInstanceRef(InstanceRenderStateRef, LODIndex)); CreateLightmapPreviewVirtualTexture(LightmapRenderState, FeatureLevel, RenderState.LightmapRenderer.Get()); InstanceRenderStateRef->LODLightmapRenderStates.Emplace(MoveTemp(LightmapRenderState)); for (int32 ElementId : RelevantPointLightsToAddOnRenderThread) { LightmapRenderState->AddRelevantLight(FPointLightRenderStateRef(RenderState.LightSceneRenderState.PointLights.Elements[ElementId], RenderState.LightSceneRenderState.PointLights)); } for (int32 ElementId : RelevantSpotLightsToAddOnRenderThread) { LightmapRenderState->AddRelevantLight(FSpotLightRenderStateRef(RenderState.LightSceneRenderState.SpotLights.Elements[ElementId], RenderState.LightSceneRenderState.SpotLights)); } for (int32 ElementId : RelevantRectLightsToAddOnRenderThread) { LightmapRenderState->AddRelevantLight(FRectLightRenderStateRef(RenderState.LightSceneRenderState.RectLights.Elements[ElementId], RenderState.LightSceneRenderState.RectLights)); } } else { InstanceRenderStateRef->LODLightmapRenderStates.Emplace(RenderState.LightmapRenderStates.CreateNullRef()); } } RenderState.LightmapRenderer->BumpRevision(); RenderState.CachedRayTracingScene.Reset(); })
1105 Записывает в bNeedsVoxelization значение true
```

<a id="sym-246089"></a>

## GPULightmass::FScene::AddGeometryInstanceFromComponent::__anona7f016e70d02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1053 · function

```
GPULightmass::FScene::AddGeometryInstanceFromComponent::__anona7f016e70d02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1053–1103

```
1044 Захват лямбды — [ FeatureLevel = FeatureLevel, InstanceRenderState = MoveTemp(InstanceRenderState), InstanceLightmapRenderStateInitializers = MoveTemp(InstanceLightmapRenderStateInitializers), &RenderState = RenderState, RelevantPointLightsToAddOnRenderThread, RelevantSpotLightsToAddOnRenderThread, RelevantRectLightsToAddOnRenderThread ]
1054 Если (InstanceRenderState.InstancedRenderData)
1056   Вызывает InstanceRenderState.InstancedRenderData->BindBuffersToVertexFactories(RHICmdList, nullptr)
1059 Если (FInstanceDataUpdateTaskInfo *TaskInfo = InstanceRenderState.InstanceDataSceneProxy->GetUpdateTaskInfo())
1061   Вызывает TaskInfo->WaitForUpdateCompletion()
1063 Записывает в InstanceRenderState.InstanceSceneDataBuffers значение InstanceRenderState.InstanceDataSceneProxy->GeInstanceSceneDataBuffers()
1064 Записывает в InstanceRenderState.NumInstances значение InstanceRenderState.InstanceSceneDataBuffers->GetNumInstances()
1066 Объявляет — FInstanceGroupRenderStateRef InstanceRenderStateRef = RenderState.InstanceGroupRenderStates.Emplace(MoveTemp(InstanceRenderState));
1068 Цикл — for (int32 LODIndex = 0; LODIndex < InstanceLightmapRenderStateInitializers.Num(); LODIndex++)
1070   Объявляет — FLightmapRenderState::Initializer& Initializer = InstanceLightmapRenderStateInitializers[LODIndex];
1071   Если (Initializer.IsValid())
1073     Объявляет — FLightmapRenderStateRef LightmapRenderState = RenderState.LightmapRenderStates.Emplace(Initializer, RenderState.InstanceGroupRenderStates.CreateGeometryInstanceRef(InstanceRenderStateRef, LODIndex));
1074     Вызывает CreateLightmapPreviewVirtualTexture(LightmapRenderState, FeatureLevel, RenderState.LightmapRenderer.Get())
1077     Вызывает InstanceRenderStateRef->LODLightmapRenderStates.Emplace(MoveTemp(LightmapRenderState))
1079     Перебор — for (int32 ElementId : RelevantPointLightsToAddOnRenderThread)
1081       Вызывает LightmapRenderState->AddRelevantLight(FPointLightRenderStateRef(RenderState.LightSceneRenderState.PointLights.Elements[ElementId], RenderState.LightSceneRenderState.PointLights))
1084     Перебор — for (int32 ElementId : RelevantSpotLightsToAddOnRenderThread)
1086       Вызывает LightmapRenderState->AddRelevantLight(FSpotLightRenderStateRef(RenderState.LightSceneRenderState.SpotLights.Elements[ElementId], RenderState.LightSceneRenderState.SpotLights))
1089     Перебор — for (int32 ElementId : RelevantRectLightsToAddOnRenderThread)
1091       Вызывает LightmapRenderState->AddRelevantLight(FRectLightRenderStateRef(RenderState.LightSceneRenderState.RectLights.Elements[ElementId], RenderState.LightSceneRenderState.RectLights))
1094   Иначе
1096     Вызывает InstanceRenderStateRef->LODLightmapRenderStates.Emplace(RenderState.LightmapRenderStates.CreateNullRef())
1100 Вызывает RenderState.LightmapRenderer->BumpRevision()
1102 Вызывает RenderState.CachedRayTracingScene.Reset()
```

<a id="sym-246090"></a>

## GPULightmass::FScene::RemoveGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1108 · function

```
void GPULightmass::FScene::RemoveGeometryInstanceFromComponent(UInstancedStaticMeshComponent * InComponent)
```

AST · строки 1108–1159

```
1110 Если (!RegisteredInstancedStaticMeshComponentUObjects.Contains(InComponent))
1112   Завершает вызов без значения
1115 Объявляет — FInstanceGroupRef Instance = RegisteredInstancedStaticMeshComponentUObjects[InComponent];
1116 Перебор — for (FLightmapRef& Lightmap : Instance->LODLightmaps)
1118   Если (Lightmap.IsValid())
1120     Вызывает Lightmaps.Remove(Lightmap)
1124 Объявляет — int32 ElementId = Instance.GetElementId();
1125 Вызывает InstanceGroups.RemoveAt(ElementId)
1126 Вызывает RegisteredInstancedStaticMeshComponentUObjects.Remove(InComponent)
1128 Если (UHierarchicalInstancedStaticMeshComponent* HISMC = Cast<UHierarchicalInstancedStaticMeshComponent>(InComponent))
1130   Вызывает HISMC->BuildTreeIfOutdated(false, true)
1133 Вызывает InComponent->SetBakedLightingDataChangedAll()
1135 Вызывает ENQUEUE_RENDER_COMMAND(RenderThreadRemove)( [ElementId, &RenderState = RenderState](FRHICommandListImmediate&) mutable { if (RenderState.InstanceGroupRenderStates.Elements[ElementId].InstancedRenderData) { RenderState.InstanceGroupRenderStates.Elements[ElementId].InstancedRenderData->ReleaseResources(nullptr, nullptr); } for (FLightmapRenderStateRef& Lightmap : RenderState.InstanceGroupRenderStates.Elements[ElementId].LODLightmapRenderStates) { if (Lightmap.IsValid()) { Lightmap->ReleasePreviewVirtualTexture(); RenderState.LightmapRenderStates.Remove(Lightmap); } } RenderState.InstanceGroupRenderStates.RemoveAt(ElementId); RenderState.LightmapRenderer->BumpRevision(); RenderState.CachedRayTracingScene.Reset(); })
1158 Записывает в bNeedsVoxelization значение true
```

<a id="sym-246091"></a>

## GPULightmass::FScene::RemoveGeometryInstanceFromComponent::__anona7f016e70e02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1137 · function

```
GPULightmass::FScene::RemoveGeometryInstanceFromComponent::__anona7f016e70e02(FRHICommandListImmediate&)
```

Лямбда AST · строки 1137–1156

```
1136 Захват лямбды — [ElementId, &RenderState = RenderState]
1138 Если (RenderState.InstanceGroupRenderStates.Elements[ElementId].InstancedRenderData)
1140   Вызывает RenderState.InstanceGroupRenderStates.Elements[ElementId].InstancedRenderData->ReleaseResources(nullptr, nullptr)
1142 Перебор — for (FLightmapRenderStateRef& Lightmap : RenderState.InstanceGroupRenderStates.Elements[ElementId].LODLightmapRenderStates)
1144   Если (Lightmap.IsValid())
1146     Вызывает Lightmap->ReleasePreviewVirtualTexture()
1147     Вызывает RenderState.LightmapRenderStates.Remove(Lightmap)
1151 Вызывает RenderState.InstanceGroupRenderStates.RemoveAt(ElementId)
1153 Вызывает RenderState.LightmapRenderer->BumpRevision()
1155 Вызывает RenderState.CachedRayTracingScene.Reset()
```

<a id="sym-246092"></a>

## GPULightmass::FScene::AddGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1161 · function

```
void GPULightmass::FScene::AddGeometryInstanceFromComponent(ULandscapeComponent * InComponent)
```

AST · строки 1161–1423

```
1163 Если (InComponent->GetLandscapeInfo() == nullptr)
1165   Завершает вызов без значения
1168 Если (RegisteredLandscapeComponentUObjects.Contains(InComponent))
1170   Завершает вызов без значения
1173 Объявляет — FLandscapeRef Instance = Landscapes.Emplace(InComponent);
1174 Записывает в Instance->WorldBounds значение InComponent->Bounds
1175 Записывает в Instance->bCastShadow значение InComponent->CastShadow && InComponent->bCastStaticShadow
1177 Вызывает RegisteredLandscapeComponentUObjects.Add(InComponent, Instance)
1179 Вызывает Instance->AllocateLightmaps(Lightmaps)
1181 Объявляет — TArray<FLightmapRenderState::Initializer> InstanceLightmapRenderStateInitializers;
1183 Цикл — for (int32 LODIndex = 0; LODIndex < Instance->LODLightmaps.Num(); LODIndex++)
1185   Объявляет — FLightmapRef& Lightmap = Instance->LODLightmaps[LODIndex];
1187   Если (Lightmap.IsValid())
1189     Вызывает Lightmap->CreateGameThreadResources()
1191     Записывает в Lightmap->LightmapObject->CoordinateScale значение FVector2D(Lightmap->Size) / Lightmap->GetPaddedSize()
1192     Записывает в Lightmap->LightmapObject->CoordinateBias значение FVector2D(0, 0)
1194     Перебор — for (FDirectionalLightBuildInfo& DirectionalLight : LightScene.DirectionalLights.Elements)
1196       Вызывает AddLightToLightmap(Lightmap.GetReference_Unsafe(), DirectionalLight)
1200     Объявляет — FLightmapResourceCluster* ResourceCluster = Lightmap->ResourceCluster.Release();
1202     Объявляет — FLightmapRenderState::Initializer Initializer{ Lightmap->Name, Lightmap->Size, FMath::Min((int32)FMath::CeilLogTwo((uint32)FMath::Min(Lightmap->GetPaddedSizeInTiles().X, Lightmap->GetPaddedSizeInTiles().Y)), GPreviewLightmapMipmapMaxLevel), ResourceCluster, FVector4f(FVector4(Lightmap->LightmapObject->CoordinateScale, Lightmap->LightmapObject->CoordinateBias)) };
1210     Вызывает InstanceLightmapRenderStateInitializers.Add(Initializer)
1212   Иначе
1214     Вызывает InstanceLightmapRenderStateInitializers.Add(FLightmapRenderState::Initializer{})
1218 Объявляет — FLandscapeRenderState InstanceRenderState;
1219 Записывает в InstanceRenderState.ComponentUObject значение Instance->ComponentUObject
1220 Записывает в InstanceRenderState.LocalToWorld значение InComponent->GetRenderMatrix()
1221 Записывает в InstanceRenderState.WorldBounds значение InComponent->Bounds
1222 Записывает в InstanceRenderState.ActorPosition значение InComponent->GetActorPositionForRenderer()
1223 Записывает в InstanceRenderState.LocalBounds значение InComponent->CalcBounds(FTransform::Identity)
1224 Записывает в InstanceRenderState.bCastShadow значение InComponent->CastShadow && InComponent->bCastStaticShadow
1226 Объявляет — const int8 SubsectionSizeLog2 = FMath::CeilLogTwo(InComponent->SubsectionSizeQuads + 1);
1227 Записывает в InstanceRenderState.SharedBuffersKey значение (SubsectionSizeLog2 & 0xf) | ((InComponent->NumSubsections & 0xf) << 4)
1228 Обновляет InstanceRenderState.SharedBuffersKey операцией |= с 1 << 29
1230 Объявляет — TArray<UMaterialInterface*> AvailableMaterials;
1232 Если (InComponent->GetLandscapeProxy()->bUseDynamicMaterialInstance)
1234   Вызывает AvailableMaterials.Append(InComponent->MaterialInstancesDynamic)
1236 Иначе
1238   Вызывает AvailableMaterials.Append(InComponent->MaterialInstances)
1241 Объявляет — int32 LODIndex = 0;
1242 Записывает в InstanceRenderState.MaterialInterface значение AvailableMaterials[InComponent->LODIndexToMaterialIndex[LODIndex]]
1244 Записывает в InstanceRenderState.LocalToWorldNoScaling значение InstanceRenderState.LocalToWorld
1245 Вызывает InstanceRenderState.LocalToWorldNoScaling.RemoveScaling()
1247 Объявляет — FLandscapeRenderState::Initializer Initializer;
1248 Записывает в Initializer.SubsectionSizeQuads значение InComponent->SubsectionSizeQuads
1249 Записывает в Initializer.SubsectionSizeVerts значение InComponent->SubsectionSizeQuads + 1
1250 Записывает в Initializer.NumSubsections значение InComponent->NumSubsections
1251 Записывает в Initializer.ComponentSizeQuads значение InComponent->ComponentSizeQuads
1252 Записывает в Initializer.ComponentSizeVerts значение InComponent->ComponentSizeQuads + 1
1253 Записывает в Initializer.StaticLightingResolution значение InComponent->StaticLightingResolution > 0.f ? InComponent->StaticLightingResolution : InComponent->GetLandscapeProxy()->StaticLightingResolution
1254 Записывает в Initializer.StaticLightingLOD значение InComponent->GetLandscapeProxy()->StaticLightingLOD
1255 Записывает в Initializer.ComponentBase значение InComponent->GetSectionBase() / InComponent->ComponentSizeQuads
1256 Записывает в Initializer.SectionBase значение InComponent->GetSectionBase()
1257 Записывает в Initializer.HeightmapTexture значение InComponent->GetHeightmap()
1258 Записывает в Initializer.HeightmapSubsectionOffsetU значение ((float)(InComponent->SubsectionSizeQuads + 1) / (float)InComponent->GetHeightmap()->GetSizeX())
1259 Записывает в Initializer.HeightmapSubsectionOffsetV значение ((float)(InComponent->SubsectionSizeQuads + 1) / (float)InComponent->GetHeightmap()->GetSizeY())
1260 Записывает в Initializer.HeightmapScaleBias значение (FVector4f)InComponent->HeightmapScaleBias
1261 Записывает в Initializer.WeightmapScaleBias значение (FVector4f)InComponent->WeightmapScaleBias
1262 Записывает в Initializer.WeightmapSubsectionOffset значение InComponent->WeightmapSubsectionOffset
1263 Записывает в Initializer.InvLODBlendRange значение 1.0f / FMath::Max(InComponent->GetLandscapeProxy()->LODBlendRange, 0.01f)
1265 Объявляет — TArray<int32> RelevantPointLightsToAddOnRenderThread = AddAllPossiblyRelevantLightsToGeometry(LightScene.PointLights, Instance);
1266 Объявляет — TArray<int32> RelevantSpotLightsToAddOnRenderThread = AddAllPossiblyRelevantLightsToGeometry(LightScene.SpotLights, Instance);
1267 Объявляет — TArray<int32> RelevantRectLightsToAddOnRenderThread = AddAllPossiblyRelevantLightsToGeometry(LightScene.RectLights, Instance);
1269 Вызывает ENQUEUE_RENDER_COMMAND(RenderThreadInit)( [ InstanceRenderState = MoveTemp(InstanceRenderState), LocalFeatureLevel = FeatureLevel, Initializer, InstanceLightmapRenderStateInitializers = MoveTemp(InstanceLightmapRenderStateInitializers), &RenderState = RenderState, RelevantPointLightsToAddOnRenderThread, RelevantSpotLightsToAddOnRenderThread, RelevantRectLightsToAddOnRenderThread ](FRHICommandListImmediate& RHICmdList) mutable { InstanceRenderState.SharedBuffers = FLandscapeComponentSceneProxy::SharedBuffersMap.FindRef(InstanceRenderState.SharedBuffersKey); if (InstanceRenderState.SharedBuffers == nullptr) { int NumRTSections = 1; InstanceRenderState.SharedBuffers = new FLandscapeSharedBuffers( RHICmdList, InstanceRenderState.SharedBuffersKey, Initializer.SubsectionSizeQuads, Initializer.NumSubsections, NumRTSections, LocalFeatureLevel); FLandscapeComponentSceneProxy::SharedBuffersMap.Add(InstanceRenderState.SharedBuffersKey, InstanceRenderState.SharedBuffers); FLandscapeFixedGridVertexFactory* LandscapeVertexFactory = new FLandscapeFixedGridVertexFactory(LocalFeatureLevel); LandscapeVertexFactory->Data.PositionComponent = FVertexStreamComponent(InstanceRenderState.SharedBuffers->VertexBuffer, 0, sizeof(FLandscapeVertex), VET_UByte4); LandscapeVertexFactory->InitResource(RHICmdList); InstanceRenderState.SharedBuffers->FixedGridVertexFactory = LandscapeVertexFactory; } check(InstanceRenderState.SharedBuffers); InstanceRenderState.SharedBuffers->AddRef(); InstanceRenderState.SubsectionSizeVerts = Initializer.SubsectionSizeVerts; InstanceRenderState.NumSubsections = Initializer.NumSubsections; FLandscapeRenderStateRef InstanceRenderStateRef = RenderState.LandscapeRenderStates.Emplace(MoveTemp(InstanceRenderState)); int32 MaxLOD = 0; InstanceRenderStateRef->LandscapeFixedGridUniformShaderParameters.AddDefaulted(MaxLOD + 1); for (int32 LodIndex = 0; LodIndex <= MaxLOD; ++LodIndex) { InstanceRenderStateRef->LandscapeFixedGridUniformShaderParameters[LodIndex].InitResource(RHICmdList); FLandscapeFixedGridUniformShaderParameters Parameters; Parameters.LodValues = FVector4f( LodIndex, 0.f, (float)((InstanceRenderStateRef->SubsectionSizeVerts >> LodIndex) - 1), 1.f / (float)((InstanceRenderStateRef->SubsectionSizeVerts >> LodIndex) - 1)); InstanceRenderStateRef->LandscapeFixedGridUniformShaderParameters[LodIndex].SetContents(RHICmdList, Parameters); } { // Set Lightmap ScaleBias int32 PatchExpandCountX = 0; int32 PatchExpandCountY = 0; int32 DesiredSize = 1; // output by GetTerrainExpandPatchCount but not used below const float LightMapRatio = GetTerrainExpandPatchCount(Initializer.StaticLightingResolution, PatchExpandCountX, PatchExpandCountY, Initializer.ComponentSizeQuads, (Initializer.NumSubsections * (Initializer.SubsectionSizeQuads + 1)), DesiredSize, Initializer.StaticLightingLOD); const float LightmapLODScaleX = LightMapRatio / ((Initializer.ComponentSizeVerts >> Initializer.StaticLightingLOD) + 2 * PatchExpandCountX); const float LightmapLODScaleY = LightMapRatio / ((Initializer.ComponentSizeVerts >> Initializer.StaticLightingLOD) + 2 * PatchExpandCountY); const float LightmapBiasX = PatchExpandCountX * LightmapLODScaleX; const float LightmapBiasY = PatchExpandCountY * LightmapLODScaleY; const float LightmapScaleX = LightmapLODScaleX * (float)((Initializer.ComponentSizeVerts >> Initializer.StaticLightingLOD) - 1) / Initializer.ComponentSizeQuads; const float LightmapScaleY = LightmapLODScaleY * (float)((Initializer.ComponentSizeVerts >> Initializer.StaticLightingLOD) - 1) / Initializer.ComponentSizeQuads; const float LightmapExtendFactorX = (float)Initializer.SubsectionSizeQuads * LightmapScaleX; const float LightmapExtendFactorY = (float)Initializer.SubsectionSizeQuads * LightmapScaleY; // Set FLandscapeUniformVSParameters for this subsection FLandscapeUniformShaderParameters LandscapeParams; LandscapeParams.ComponentBaseX = Initializer.ComponentBase.X; LandscapeParams.ComponentBaseY = Initializer.ComponentBase.Y; LandscapeParams.SubsectionSizeVerts = Initializer.SubsectionSizeVerts; LandscapeParams.NumSubsections = Initializer.NumSubsections; LandscapeParams.LastLOD = FMath::CeilLogTwo(Initializer.SubsectionSizeQuads + 1) - 1; LandscapeParams.HeightmapUVScaleBias = Initializer.HeightmapScaleBias; LandscapeParams.WeightmapUVScaleBias = Initializer.WeightmapScaleBias; LandscapeParams.LocalToWorldNoScaling = FMatrix44f(InstanceRenderState.LocalToWorldNoScaling); // LWC_TODO: Precision loss LandscapeParams.InvLODBlendRange = Initializer.InvLODBlendRange; LandscapeParams.LandscapeLightmapScaleBias = FVector4f( LightmapScaleX, LightmapScaleY, LightmapBiasY, LightmapBiasX); LandscapeParams.SubsectionSizeVertsLayerUVPan = FVector4f( Initializer.SubsectionSizeQuads + 1, 1.f / (float)Initializer.SubsectionSizeQuads, Initializer.SectionBase.X, Initializer.SectionBase.Y ); LandscapeParams.SubsectionOffsetParams = FVector4f( Initializer.HeightmapSubsectionOffsetU, Initializer.HeightmapSubsectionOffsetV, Initializer.WeightmapSubsectionOffset, Initializer.SubsectionSizeQuads ); LandscapeParams.LightmapSubsectionOffsetParams = FVector4f( LightmapExtendFactorX, LightmapExtendFactorY, 0, 0 ); LandscapeParams.HeightmapTexture = Initializer.HeightmapTexture->TextureReference.TextureReferenceRHI; LandscapeParams.HeightmapTextureSampler = TStaticSamplerState<SF_Point>::GetRHI(); LandscapeParams.NormalmapTexture = Initializer.HeightmapTexture->TextureReference.TextureReferenceRHI; LandscapeParams.NormalmapTextureSampler = TStaticSamplerState<SF_Point>::GetRHI(); InstanceRenderStateRef->LandscapeUniformShaderParameters = MakeUnique<TUniformBuffer<FLandscapeUniformShaderParameters>>(); InstanceRenderStateRef->LandscapeUniformShaderParameters->SetContents(RHICmdList, LandscapeParams); InstanceRenderStateRef->LandscapeUniformShaderParameters->InitResource(RHICmdList); } for (int32 LODIndex = 0; LODIndex < InstanceLightmapRenderStateInitializers.Num(); LODIndex++) { FLightmapRenderState::Initializer& LightmapInitializer = InstanceLightmapRenderStateInitializers[LODIndex]; if (LightmapInitializer.IsValid()) { FLightmapRenderStateRef LightmapRenderState = RenderState.LightmapRenderStates.Emplace(LightmapInitializer, RenderState.LandscapeRenderStates.CreateGeometryInstanceRef(InstanceRenderStateRef, LODIndex)); CreateLightmapPreviewVirtualTexture(LightmapRenderState, LocalFeatureLevel, RenderState.LightmapRenderer.Get()); InstanceRenderStateRef->LODLightmapRenderStates.Emplace(MoveTemp(LightmapRenderState)); for (int32 ElementId : RelevantPointLightsToAddOnRenderThread) { LightmapRenderState->AddRelevantLight(FPointLightRenderStateRef(RenderState.LightSceneRenderState.PointLights.Elements[ElementId], RenderState.LightSceneRenderState.PointLights)); } for (int32 ElementId : RelevantSpotLightsToAddOnRenderThread) { LightmapRenderState->AddRelevantLight(FSpotLightRenderStateRef(RenderState.LightSceneRenderState.SpotLights.Elements[ElementId], RenderState.LightSceneRenderState.SpotLights)); } for (int32 ElementId : RelevantRectLightsToAddOnRenderThread) { LightmapRenderState->AddRelevantLight(FRectLightRenderStateRef(RenderState.LightSceneRenderState.RectLights.Elements[ElementId], RenderState.LightSceneRenderState.RectLights)); } } else { InstanceRenderStateRef->LODLightmapRenderStates.Emplace(RenderState.LightmapRenderStates.CreateNullRef()); } } RenderState.LightmapRenderer->BumpRevision(); RenderState.CachedRayTracingScene.Reset(); })
1417 Записывает в bNeedsVoxelization значение true
1419 Если (InComponent->GetWorld())
1421   Вызывает InComponent->GetWorld()->SendAllEndOfFrameUpdates()
```

<a id="sym-246093"></a>

## GPULightmass::FScene::AddGeometryInstanceFromComponent::__anona7f016e70f02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1280 · function

```
GPULightmass::FScene::AddGeometryInstanceFromComponent::__anona7f016e70f02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1280–1415

```
1270 Захват лямбды — [ InstanceRenderState = MoveTemp(InstanceRenderState), LocalFeatureLevel = FeatureLevel, Initializer, InstanceLightmapRenderStateInitializers = MoveTemp(InstanceLightmapRenderStateInitializers), &RenderState = RenderState, RelevantPointLightsToAddOnRenderThread, RelevantSpotLightsToAddOnRenderThread, RelevantRectLightsToAddOnRenderThread ]
1281 Записывает в InstanceRenderState.SharedBuffers значение FLandscapeComponentSceneProxy::SharedBuffersMap.FindRef(InstanceRenderState.SharedBuffersKey)
1282 Если (InstanceRenderState.SharedBuffers == nullptr)
1284   Объявляет — int NumRTSections = 1;
1285   Записывает в InstanceRenderState.SharedBuffers значение new FLandscapeSharedBuffers( RHICmdList, InstanceRenderState.SharedBuffersKey, Initializer.SubsectionSizeQuads, Initializer.NumSubsections, NumRTSections, LocalFeatureLevel)
1290   Вызывает FLandscapeComponentSceneProxy::SharedBuffersMap.Add(InstanceRenderState.SharedBuffersKey, InstanceRenderState.SharedBuffers)
1292   Объявляет — FLandscapeFixedGridVertexFactory* LandscapeVertexFactory = new FLandscapeFixedGridVertexFactory(LocalFeatureLevel);
1293   Записывает в LandscapeVertexFactory->Data.PositionComponent значение FVertexStreamComponent(InstanceRenderState.SharedBuffers->VertexBuffer, 0, sizeof(FLandscapeVertex), VET_UByte4)
1294   Вызывает LandscapeVertexFactory->InitResource(RHICmdList)
1295   Записывает в InstanceRenderState.SharedBuffers->FixedGridVertexFactory значение LandscapeVertexFactory
1297 Вызывает check(InstanceRenderState.SharedBuffers)
1298 Вызывает InstanceRenderState.SharedBuffers->AddRef()
1300 Записывает в InstanceRenderState.SubsectionSizeVerts значение Initializer.SubsectionSizeVerts
1301 Записывает в InstanceRenderState.NumSubsections значение Initializer.NumSubsections
1303 Объявляет — FLandscapeRenderStateRef InstanceRenderStateRef = RenderState.LandscapeRenderStates.Emplace(MoveTemp(InstanceRenderState));
1305 Объявляет — int32 MaxLOD = 0;
1306 Вызывает InstanceRenderStateRef->LandscapeFixedGridUniformShaderParameters.AddDefaulted(MaxLOD + 1)
1307 Цикл — for (int32 LodIndex = 0; LodIndex <= MaxLOD; ++LodIndex)
1309   Вызывает InstanceRenderStateRef->LandscapeFixedGridUniformShaderParameters[LodIndex].InitResource(RHICmdList)
1310   Объявляет — FLandscapeFixedGridUniformShaderParameters Parameters;
1311   Записывает в Parameters.LodValues значение FVector4f( LodIndex, 0.f, (float)((InstanceRenderStateRef->SubsectionSizeVerts >> LodIndex) - 1), 1.f / (float)((InstanceRenderStateRef->SubsectionSizeVerts >> LodIndex) - 1))
1316   Вызывает InstanceRenderStateRef->LandscapeFixedGridUniformShaderParameters[LodIndex].SetContents(RHICmdList, Parameters)
1321 Объявляет — int32 PatchExpandCountX = 0;
1322 Объявляет — int32 PatchExpandCountY = 0;
1323 Объявляет — int32 DesiredSize = 1;
1324 Объявляет — const float LightMapRatio = GetTerrainExpandPatchCount(Initializer.StaticLightingResolution, PatchExpandCountX, PatchExpandCountY, Initializer.ComponentSizeQuads, (Initializer.NumSubsections * (Initializer.SubsectionSizeQuads + 1)), DesiredSize, Initializer.StaticLightingLOD);
1325 Объявляет — const float LightmapLODScaleX = LightMapRatio / ((Initializer.ComponentSizeVerts >> Initializer.StaticLightingLOD) + 2 * PatchExpandCountX);
1326 Объявляет — const float LightmapLODScaleY = LightMapRatio / ((Initializer.ComponentSizeVerts >> Initializer.StaticLightingLOD) + 2 * PatchExpandCountY);
1327 Объявляет — const float LightmapBiasX = PatchExpandCountX * LightmapLODScaleX;
1328 Объявляет — const float LightmapBiasY = PatchExpandCountY * LightmapLODScaleY;
1329 Объявляет — const float LightmapScaleX = LightmapLODScaleX * (float)((Initializer.ComponentSizeVerts >> Initializer.StaticLightingLOD) - 1) / Initializer.ComponentSizeQuads;
1330 Объявляет — const float LightmapScaleY = LightmapLODScaleY * (float)((Initializer.ComponentSizeVerts >> Initializer.StaticLightingLOD) - 1) / Initializer.ComponentSizeQuads;
1331 Объявляет — const float LightmapExtendFactorX = (float)Initializer.SubsectionSizeQuads * LightmapScaleX;
1332 Объявляет — const float LightmapExtendFactorY = (float)Initializer.SubsectionSizeQuads * LightmapScaleY;
1335 Объявляет — FLandscapeUniformShaderParameters LandscapeParams;
1336 Записывает в LandscapeParams.ComponentBaseX значение Initializer.ComponentBase.X
1337 Записывает в LandscapeParams.ComponentBaseY значение Initializer.ComponentBase.Y
1338 Записывает в LandscapeParams.SubsectionSizeVerts значение Initializer.SubsectionSizeVerts
1339 Записывает в LandscapeParams.NumSubsections значение Initializer.NumSubsections
1340 Записывает в LandscapeParams.LastLOD значение FMath::CeilLogTwo(Initializer.SubsectionSizeQuads + 1) - 1
1341 Записывает в LandscapeParams.HeightmapUVScaleBias значение Initializer.HeightmapScaleBias
1342 Записывает в LandscapeParams.WeightmapUVScaleBias значение Initializer.WeightmapScaleBias
1343 Записывает в LandscapeParams.LocalToWorldNoScaling значение FMatrix44f(InstanceRenderState.LocalToWorldNoScaling)
1344 Записывает в LandscapeParams.InvLODBlendRange значение Initializer.InvLODBlendRange
1346 Записывает в LandscapeParams.LandscapeLightmapScaleBias значение FVector4f( LightmapScaleX, LightmapScaleY, LightmapBiasY, LightmapBiasX)
1351 Записывает в LandscapeParams.SubsectionSizeVertsLayerUVPan значение FVector4f( Initializer.SubsectionSizeQuads + 1, 1.f / (float)Initializer.SubsectionSizeQuads, Initializer.SectionBase.X, Initializer.SectionBase.Y )
1357 Записывает в LandscapeParams.SubsectionOffsetParams значение FVector4f( Initializer.HeightmapSubsectionOffsetU, Initializer.HeightmapSubsectionOffsetV, Initializer.WeightmapSubsectionOffset, Initializer.SubsectionSizeQuads )
1363 Записывает в LandscapeParams.LightmapSubsectionOffsetParams значение FVector4f( LightmapExtendFactorX, LightmapExtendFactorY, 0, 0 )
1370 Записывает в LandscapeParams.HeightmapTexture значение Initializer.HeightmapTexture->TextureReference.TextureReferenceRHI
1371 Записывает в LandscapeParams.HeightmapTextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
1373 Записывает в LandscapeParams.NormalmapTexture значение Initializer.HeightmapTexture->TextureReference.TextureReferenceRHI
1374 Записывает в LandscapeParams.NormalmapTextureSampler значение TStaticSamplerState<SF_Point>::GetRHI()
1376 Записывает в InstanceRenderStateRef->LandscapeUniformShaderParameters значение MakeUnique<TUniformBuffer<FLandscapeUniformShaderParameters>>()
1377 Вызывает InstanceRenderStateRef->LandscapeUniformShaderParameters->SetContents(RHICmdList, LandscapeParams)
1378 Вызывает InstanceRenderStateRef->LandscapeUniformShaderParameters->InitResource(RHICmdList)
1381 Цикл — for (int32 LODIndex = 0; LODIndex < InstanceLightmapRenderStateInitializers.Num(); LODIndex++)
1383   Объявляет — FLightmapRenderState::Initializer& LightmapInitializer = InstanceLightmapRenderStateInitializers[LODIndex];
1384   Если (LightmapInitializer.IsValid())
1386     Объявляет — FLightmapRenderStateRef LightmapRenderState = RenderState.LightmapRenderStates.Emplace(LightmapInitializer, RenderState.LandscapeRenderStates.CreateGeometryInstanceRef(InstanceRenderStateRef, LODIndex));
1387     Вызывает CreateLightmapPreviewVirtualTexture(LightmapRenderState, LocalFeatureLevel, RenderState.LightmapRenderer.Get())
1389     Вызывает InstanceRenderStateRef->LODLightmapRenderStates.Emplace(MoveTemp(LightmapRenderState))
1391     Перебор — for (int32 ElementId : RelevantPointLightsToAddOnRenderThread)
1393       Вызывает LightmapRenderState->AddRelevantLight(FPointLightRenderStateRef(RenderState.LightSceneRenderState.PointLights.Elements[ElementId], RenderState.LightSceneRenderState.PointLights))
1396     Перебор — for (int32 ElementId : RelevantSpotLightsToAddOnRenderThread)
1398       Вызывает LightmapRenderState->AddRelevantLight(FSpotLightRenderStateRef(RenderState.LightSceneRenderState.SpotLights.Elements[ElementId], RenderState.LightSceneRenderState.SpotLights))
1401     Перебор — for (int32 ElementId : RelevantRectLightsToAddOnRenderThread)
1403       Вызывает LightmapRenderState->AddRelevantLight(FRectLightRenderStateRef(RenderState.LightSceneRenderState.RectLights.Elements[ElementId], RenderState.LightSceneRenderState.RectLights))
1406   Иначе
1408     Вызывает InstanceRenderStateRef->LODLightmapRenderStates.Emplace(RenderState.LightmapRenderStates.CreateNullRef())
1412 Вызывает RenderState.LightmapRenderer->BumpRevision()
1414 Вызывает RenderState.CachedRayTracingScene.Reset()
```

<a id="sym-246094"></a>

## GPULightmass::FScene::RemoveGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1425 · function

```
void GPULightmass::FScene::RemoveGeometryInstanceFromComponent(ULandscapeComponent * InComponent)
```

AST · строки 1425–1505

```
1427 Если (!RegisteredLandscapeComponentUObjects.Contains(InComponent))
1429   Завершает вызов без значения
1432 Объявляет — FLandscapeRef Instance = RegisteredLandscapeComponentUObjects[InComponent];
1434 Перебор — for (FLightmapRef& Lightmap : Instance->LODLightmaps)
1436   Если (Lightmap.IsValid())
1438     Вызывает Lightmaps.Remove(Lightmap)
1442 Объявляет — int32 ElementId = Instance.GetElementId();
1443 Вызывает Landscapes.RemoveAt(ElementId)
1444 Вызывает RegisteredLandscapeComponentUObjects.Remove(InComponent)
1446 Если (InComponent->GetLandscapeProxy())
1448   Объявляет — TSet<ULandscapeComponent*> Components;
1449   Вызывает Components.Add(InComponent)
1450   Вызывает InComponent->GetLandscapeProxy()->FlushGrassComponents(&Components, false)
1453 Вызывает ENQUEUE_RENDER_COMMAND(RenderThreadRemove)( [ElementId, &RenderState = RenderState](FRHICommandListImmediate&) mutable { FLandscapeRenderState& LandscapeRenderState = RenderState.LandscapeRenderStates.Elements[ElementId]; LandscapeRenderState.SharedBuffers->Release(); LandscapeRenderState.SharedBuffers = nullptr; LandscapeRenderState.LandscapeUniformShaderParameters->ReleaseResource(); for (auto& UniformBuffer : LandscapeRenderState.LandscapeFixedGridUniformShaderParameters) { UniformBuffer.ReleaseResource(); } if (IsRayTracingEnabled()) { for (int32 SubY = 0; SubY < LandscapeRenderState.NumSubsections; SubY++) { for (int32 SubX = 0; SubX < LandscapeRenderState.NumSubsections; SubX++) { const int8 SubSectionIdx = SubX + SubY * LandscapeRenderState.NumSubsections; if (LandscapeRenderState.SectionRayTracingStates[SubSectionIdx].IsValid()) { LandscapeRenderState.SectionRayTracingStates[SubSectionIdx]->Geometry.ReleaseResource(); } } } } for (FLightmapRenderStateRef& Lightmap : RenderState.LandscapeRenderStates.Elements[ElementId].LODLightmapRenderStates) { if (Lightmap.IsValid()) { Lightmap->ReleasePreviewVirtualTexture(); RenderState.LightmapRenderStates.Remove(Lightmap); } } RenderState.LandscapeRenderStates.RemoveAt(ElementId); RenderState.LightmapRenderer->BumpRevision(); RenderState.CachedRayTracingScene.Reset(); })
1499 Записывает в bNeedsVoxelization значение true
1501 Если (InComponent->GetWorld())
1503   Вызывает InComponent->GetWorld()->SendAllEndOfFrameUpdates()
```

<a id="sym-246095"></a>

## GPULightmass::FScene::RemoveGeometryInstanceFromComponent::__anona7f016e71002

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1455 · function

```
GPULightmass::FScene::RemoveGeometryInstanceFromComponent::__anona7f016e71002(FRHICommandListImmediate&)
```

Лямбда AST · строки 1455–1497

```
1454 Захват лямбды — [ElementId, &RenderState = RenderState]
1456 Объявляет — FLandscapeRenderState& LandscapeRenderState = RenderState.LandscapeRenderStates.Elements[ElementId];
1457 Вызывает LandscapeRenderState.SharedBuffers->Release()
1458 Записывает в LandscapeRenderState.SharedBuffers значение nullptr
1460 Вызывает LandscapeRenderState.LandscapeUniformShaderParameters->ReleaseResource()
1462 Перебор — for (auto& UniformBuffer : LandscapeRenderState.LandscapeFixedGridUniformShaderParameters)
1464   Вызывает UniformBuffer.ReleaseResource()
1467 Если (IsRayTracingEnabled())
1469   Цикл — for (int32 SubY = 0; SubY < LandscapeRenderState.NumSubsections; SubY++)
1471     Цикл — for (int32 SubX = 0; SubX < LandscapeRenderState.NumSubsections; SubX++)
1473       Объявляет — const int8 SubSectionIdx = SubX + SubY * LandscapeRenderState.NumSubsections;
1475       Если (LandscapeRenderState.SectionRayTracingStates[SubSectionIdx].IsValid())
1477         Вызывает LandscapeRenderState.SectionRayTracingStates[SubSectionIdx]->Geometry.ReleaseResource()
1483 Перебор — for (FLightmapRenderStateRef& Lightmap : RenderState.LandscapeRenderStates.Elements[ElementId].LODLightmapRenderStates)
1485   Если (Lightmap.IsValid())
1487     Вызывает Lightmap->ReleasePreviewVirtualTexture()
1488     Вызывает RenderState.LightmapRenderStates.Remove(Lightmap)
1492 Вызывает RenderState.LandscapeRenderStates.RemoveAt(ElementId)
1494 Вызывает RenderState.LightmapRenderer->BumpRevision()
1496 Вызывает RenderState.CachedRayTracingScene.Reset()
```

<a id="sym-246096"></a>

## GPULightmass::FScene::BackgroundTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1507 · function

```
void GPULightmass::FScene::BackgroundTick()
```

AST · строки 1507–1593

```
1509 Объявляет — int32 Percentage = FPlatformAtomics::AtomicRead(&RenderState.Percentage);
1511 Если (Percentage != 100)
1513   Вызывает GPULightmass->ShowLightBuildNotification()
1515 Иначе
1517   Вызывает GPULightmass->RemoveLightBuildNotification()
1520 Если (GPULightmass->LightBuildNotification.IsValid())
1522   Объявляет — const bool bIsViewportNonRealtime = !FGPULightmassModule::IsRealtimeOn();
1523   Если (bIsViewportNonRealtime)
1525     Если (GPULightmass->Settings->Mode == EGPULightmassMode::FullBake)
1527       Объявляет — FText Text = FText::Format(LOCTEXT("LightBuildProgressMessage", "Building lighting{0}:  {1}%"), FText(), FText::AsNumber(Percentage));
1528       Вызывает GPULightmass->LightBuildNotification->SetText(Text)
1530     Иначе
1532       Объявляет — FText Text = FText::Format(LOCTEXT("LightBuildProgressForCurrentViewMessage", "Building lighting for current view{0}:  {1}%"), FText(), FText::AsNumber(Percentage));
1533       Вызывает GPULightmass->LightBuildNotification->SetText(Text)
1536   Иначе
1538     Если (GPULightmass->Settings->Mode == EGPULightmassMode::FullBake)
1540       Объявляет — FText Text = FText::Format(LOCTEXT("LightBuildProgressSlowModeMessage", "Building lighting{0}:  {1}% (slow mode)"), FText(), FText::AsNumber(Percentage));
1541       Вызывает GPULightmass->LightBuildNotification->SetText(Text)
1543     Иначе
1545       Объявляет — FText Text = FText::Format(LOCTEXT("LightBuildProgressForCurrentViewSlowModeMessage", "Building lighting for current view{0}:  {1}% (slow mode)"), FText(), FText::AsNumber(Percentage));
1546       Вызывает GPULightmass->LightBuildNotification->SetText(Text)
1550 Записывает в GPULightmass->LightBuildPercentage значение Percentage
1552 Если (Percentage < 100 || GPULightmass->Settings->Mode == EGPULightmassMode::BakeWhatYouSee)
1554   Объявляет — bool bIsCompilingShaders = GShaderCompilingManager && GShaderCompilingManager->IsCompiling();
1556   Если (!bIsCompilingShaders)
1558     Если (bNeedsVoxelization)
1560       Вызывает GatherImportanceVolumes()
1562       Объявляет — float TargetDetailCellSize = Settings->VolumetricLightmapDetailCellSize;
1564       Вызывает ENQUEUE_RENDER_COMMAND(BackgroundTickRenderThread)( [&RenderState = RenderState, TargetDetailCellSize](FRHICommandListImmediate& RHICmdList) mutable { RenderState.VolumetricLightmapRenderer->TargetDetailCellSize = TargetDetailCellSize; RenderState.VolumetricLightmapRenderer->VoxelizeScene(RHICmdList); RenderState.VolumetricLightmapRenderer->FrameNumber = 0; RenderState.VolumetricLightmapRenderer->SamplesTaken = 0; })
1573       Записывает в bNeedsVoxelization значение false
1576     Вызывает ENQUEUE_RENDER_COMMAND(BackgroundTickRenderThread)( [&RenderState = RenderState](FRHICommandListImmediate& RHICmdList) mutable { RenderState.BackgroundTick(RHICmdList); })
1583 Иначе
1585   Если (!bNeedsVoxelization)
1587     Вызывает ApplyFinishedLightmapsToWorld()
1588     Вызывает GPULightmass->World->GetSubsystem<UGPULightmassSubsystem>()->OnLightBuildEnded().Broadcast()
```

<a id="sym-246097"></a>

## GPULightmass::FScene::BackgroundTick::__anona7f016e71102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1566 · function

```
GPULightmass::FScene::BackgroundTick::__anona7f016e71102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1566–1571

```
1565 Захват лямбды — [&RenderState = RenderState, TargetDetailCellSize]
1567 Записывает в RenderState.VolumetricLightmapRenderer->TargetDetailCellSize значение TargetDetailCellSize
1568 Вызывает RenderState.VolumetricLightmapRenderer->VoxelizeScene(RHICmdList)
1569 Записывает в RenderState.VolumetricLightmapRenderer->FrameNumber значение 0
1570 Записывает в RenderState.VolumetricLightmapRenderer->SamplesTaken значение 0
```

<a id="sym-246098"></a>

## GPULightmass::FScene::BackgroundTick::__anona7f016e71202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1578 · function

```
GPULightmass::FScene::BackgroundTick::__anona7f016e71202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1578–1580

```
1577 Захват лямбды — [&RenderState = RenderState]
1579 Вызывает RenderState.BackgroundTick(RHICmdList)
```

<a id="sym-246099"></a>

## GPULightmass::FSceneRenderState::BackgroundTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1595 · function

```
void GPULightmass::FSceneRenderState::BackgroundTick(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1595–1693

```
1597 Если (IrradianceCache->CurrentRevision != LightmapRenderer->GetCurrentRevision())
1599   Записывает в IrradianceCache значение MakeUnique<FIrradianceCache>(RHICmdList, Settings->IrradianceCacheQuality, Settings->IrradianceCacheSpacing, Settings->IrradianceCacheCornerRejection)
1600   Записывает в IrradianceCache->CurrentRevision значение LightmapRenderer->GetCurrentRevision()
1603 Объявляет — bool bHaveFinishedSurfaceLightmaps = false;
1606 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GPULightmassCountProgress)
1608 Объявляет — uint64 SamplesTaken = 0;
1609 Объявляет — uint64 TotalSamples = 0;
1612 Если (!LightmapRenderer->bOnlyBakeWhatYouSee)
1615   Перебор — for (FLightmapRenderState& Lightmap : LightmapRenderStates.Elements)
1617     Цикл — for (int32 Y = 0; Y < Lightmap.GetPaddedSizeInTiles().Y; Y++)
1619       Цикл — for (int32 X = 0; X < Lightmap.GetPaddedSizeInTiles().X; X++)
1621         Объявляет — FTileVirtualCoordinates VirtualCoordinates(FIntPoint(X, Y), 0);
1623         Обновляет TotalSamples операцией += с LightmapRenderer->NumTotalPassesToRender * GPreviewLightmapPhysicalTileSize * GPreviewLightmapPhysicalTileSize
1624         Обновляет SamplesTaken операцией += с (Lightmap.DoesTileHaveValidCPUData(VirtualCoordinates, LightmapRenderer->GetCurrentRevision()) ? LightmapRenderer->NumTotalPassesToRender : FMath::Min(Lightmap.RetrieveTileState(VirtualCoordinates).RenderPassIndex, LightmapRenderer->NumTotalPassesToRender - 1)) * GPreviewLightmapPhysicalTileSize * GPreviewLightmapPhysicalTileSize
1631 Иначе
1633   Если (LightmapRenderer->RecordedTileRequests.Num() > 0)
1635     Перебор — for (FLightmapTileRequest& Tile : LightmapRenderer->RecordedTileRequests)
1637       Обновляет TotalSamples операцией += с LightmapRenderer->NumTotalPassesToRender * GPreviewLightmapPhysicalTileSize * GPreviewLightmapPhysicalTileSize
1639       Обновляет SamplesTaken операцией += с (Tile.RenderState->DoesTileHaveValidCPUData(Tile.VirtualCoordinates, LightmapRenderer->GetCurrentRevision()) ? LightmapRenderer->NumTotalPassesToRender : FMath::Min(Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).RenderPassIndex, LightmapRenderer->NumTotalPassesToRender - 1)) * GPreviewLightmapPhysicalTileSize * GPreviewLightmapPhysicalTileSize
1644   Иначе
1646     Перебор — for (TArray<FLightmapTileRequest>& FrameRequests : LightmapRenderer->TilesVisibleLastFewFrames)
1648       Перебор — for (FLightmapTileRequest& Tile : FrameRequests)
1650         Обновляет TotalSamples операцией += с LightmapRenderer->NumTotalPassesToRender * GPreviewLightmapPhysicalTileSize * GPreviewLightmapPhysicalTileSize
1652         Обновляет SamplesTaken операцией += с (Tile.RenderState->DoesTileHaveValidCPUData(Tile.VirtualCoordinates, LightmapRenderer->GetCurrentRevision()) ? LightmapRenderer->NumTotalPassesToRender : FMath::Min(Tile.RenderState->RetrieveTileState(Tile.VirtualCoordinates).RenderPassIndex, LightmapRenderer->NumTotalPassesToRender - 1)) * GPreviewLightmapPhysicalTileSize * GPreviewLightmapPhysicalTileSize
1660 Записывает в bHaveFinishedSurfaceLightmaps значение SamplesTaken == TotalSamples
1663 Объявляет — int32 NumCellsPerBrick = 5 * 5 * 5;
1666 Обновляет SamplesTaken операцией += с 2 * VolumetricLightmapRenderer->SamplesTaken * NumCellsPerBrick
1667 Обновляет TotalSamples операцией += с 2 * (uint64)VolumetricLightmapRenderer->NumTotalBricks * NumCellsPerBrick * VolumetricLightmapRenderer->NumTotalPassesToRender
1670 Объявляет — int32 IntPercentage = FMath::FloorToInt(SamplesTaken * 100.0 / TotalSamples);
1671 Записывает в IntPercentage значение FMath::Max(IntPercentage, 0)
1673 Если (SamplesTaken < TotalSamples)
1675   Записывает в IntPercentage значение FMath::Min(IntPercentage, 99)
1677 Иначе
1679   Записывает в IntPercentage значение 100
1682 Вызывает FPlatformAtomics::InterlockedExchange(&Percentage, IntPercentage)
1685 Вызывает LightmapRenderer->BackgroundTick(RHICmdList)
1688 Объявляет — const bool bIsViewportNonRealtime = !FGPULightmassModule::IsRealtimeOn();
1689 Если (!bIsViewportNonRealtime || (bIsViewportNonRealtime && bHaveFinishedSurfaceLightmaps))
1691   Вызывает VolumetricLightmapRenderer->BackgroundTick(RHICmdList)
```

<a id="sym-246100"></a>

## GPULightmass::CopyRectTiled

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1696 · function

```
void GPULightmass::CopyRectTiled(FIntPoint SrcMin,FIntRect DstRect,int32 SrcRowPitchInPixels,int32 DstRowPitchInPixels,CopyFunc Func,int32 VirtualTileSize=GPreviewLightmapVirtualTileSize,int32 PhysicalTileSize=GPreviewLightmapVirtualTileSize,int32 TileBorderSize=0)
```

AST · строки 1696–1725

```
1707 Вызывает ParallelFor(DstRect.Max.Y - DstRect.Min.Y, [&](int32 dy) { int32 Y = DstRect.Min.Y + dy; for (int32 X = DstRect.Min.X; X < DstRect.Max.X; X++) { FIntPoint SrcPosition = FIntPoint(X, Y) - DstRect.Min + SrcMin; FIntPoint SrcTilePosition(SrcPosition.X / VirtualTileSize, SrcPosition.Y / VirtualTileSize); FIntPoint PositionInTile(SrcPosition.X % VirtualTileSize, SrcPosition.Y % VirtualTileSize); FIntPoint SrcPixelPosition = PositionInTile + FIntPoint(TileBorderSize, TileBorderSize); FIntPoint DstPixelPosition = FIntPoint(X, Y); int32 SrcLinearIndex = SrcPixelPosition.Y * SrcRowPitchInPixels + SrcPixelPosition.X; int32 DstLinearIndex = DstPixelPosition.Y * DstRowPitchInPixels + DstPixelPosition.X; Func(DstLinearIndex, SrcTilePosition, SrcLinearIndex); } })
```

<a id="sym-246101"></a>

## GPULightmass::CopyRectTiled::__anona7f016e71302

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1708 · function

```
GPULightmass::CopyRectTiled::__anona7f016e71302(int32 dy)
```

Лямбда AST · строки 1708–1724

```
1707 Захват лямбды — [&]
1709 Объявляет — int32 Y = DstRect.Min.Y + dy;
1710 Цикл — for (int32 X = DstRect.Min.X; X < DstRect.Max.X; X++)
1712   Объявляет — FIntPoint SrcPosition = FIntPoint(X, Y) - DstRect.Min + SrcMin;
1713   Объявляет — FIntPoint SrcTilePosition(SrcPosition.X / VirtualTileSize, SrcPosition.Y / VirtualTileSize);
1714   Объявляет — FIntPoint PositionInTile(SrcPosition.X % VirtualTileSize, SrcPosition.Y % VirtualTileSize);
1716   Объявляет — FIntPoint SrcPixelPosition = PositionInTile + FIntPoint(TileBorderSize, TileBorderSize);
1717   Объявляет — FIntPoint DstPixelPosition = FIntPoint(X, Y);
1719   Объявляет — int32 SrcLinearIndex = SrcPixelPosition.Y * SrcRowPitchInPixels + SrcPixelPosition.X;
1720   Объявляет — int32 DstLinearIndex = DstPixelPosition.Y * DstRowPitchInPixels + DstPixelPosition.X;
1722   Вызывает Func(DstLinearIndex, SrcTilePosition, SrcLinearIndex)
```

<a id="sym-246102"></a>

## GPULightmass::ReadbackVolumetricLightmapDataLayerFromGPU

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1727 · function

```
void GPULightmass::ReadbackVolumetricLightmapDataLayerFromGPU(FRHICommandListImmediate & RHICmdList,FVolumetricLightmapDataLayer & Layer,FIntVector Dimensions)
```

AST · строки 1727–1773

```
1729 Объявляет — const FRHITextureCreateDesc StagingDesc = FRHITextureCreateDesc::Create2D(TEXT("VolumetricLightmapDataLayerReadback"), Layer.Texture->GetSizeX(), Layer.Texture->GetSizeY(), Layer.Texture->GetFormat()) .SetFlags(ETextureCreateFlags::CPUReadback | ETextureCreateFlags::HideInVisualizeTexture);
1733 Объявляет — FTextureRHIRef StagingTexture2DSlice = RHICmdList.CreateTexture(StagingDesc);
1734 Объявляет — FGPUFenceRHIRef Fence = RHICreateGPUFence(TEXT("VolumetricLightmapDataLayerReadback"));
1736 Вызывает check(Dimensions.Z == Layer.Texture->GetSizeZ())
1738 Вызывает Layer.Resize(Dimensions.X * Dimensions.Y * Dimensions.Z * GPixelFormats[Layer.Format].BlockBytes)
1740 Цикл — for (int32 SliceIndex = 0; SliceIndex < (int32)Layer.Texture->GetSizeZ(); SliceIndex++)
1742   Вызывает Fence->Clear()
1744   Объявляет — FRHICopyTextureInfo CopyInfo;
1745   Записывает в CopyInfo.Size значение FIntVector(Layer.Texture->GetSizeX(), Layer.Texture->GetSizeY(), 1)
1746   Записывает в CopyInfo.SourcePosition значение FIntVector(0, 0, SliceIndex)
1747   Вызывает RHICmdList.CopyTexture(Layer.Texture, StagingTexture2DSlice, CopyInfo)
1748   Вызывает RHICmdList.WriteGPUFence(Fence)
1750   Объявляет — uint8* Buffer;
1751   Объявляет — int32 RowPitchInPixels;
1752   Объявляет — int32 Height;
1753   Вызывает RHICmdList.MapStagingSurface(StagingTexture2DSlice, Fence, (void*&)Buffer, RowPitchInPixels, Height)
1754   Вызывает check(RowPitchInPixels >= Dimensions.X)
1755   Вызывает check(Height == Dimensions.Y)
1757   Объявляет — const int32 SrcPitch = RowPitchInPixels * GPixelFormats[Layer.Format].BlockBytes;
1758   Объявляет — const int32 DstPitch = Dimensions.X * GPixelFormats[Layer.Format].BlockBytes;
1759   Объявляет — const int32 DepthPitch = Dimensions.Y * Dimensions.X * GPixelFormats[Layer.Format].BlockBytes;
1761   Объявляет — const int32 DestZIndex = SliceIndex * DepthPitch;
1763   Цикл — for (int32 YIndex = 0; YIndex < Dimensions.Y; YIndex++)
1765     Объявляет — const int32 DestIndex = DestZIndex + YIndex * DstPitch;
1766     Объявляет — const int32 SourceIndex = YIndex * SrcPitch;
1767     Вызывает FMemory::Memcpy((uint8*)&Layer.Data[DestIndex], (const uint8*)&Buffer[SourceIndex], DstPitch)
1770   Вызывает RHICmdList.UnmapStagingSurface(StagingTexture2DSlice)
```

<a id="sym-246103"></a>

## GPULightmass::GatherBuildDataResourcesToKeep

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1775 · function

```
void GPULightmass::GatherBuildDataResourcesToKeep(const ULevel * InLevel,ULevel * LightingScenario,TSet<FGuid> & BuildDataResourcesToKeep)
```

AST · строки 1775–1819

```
1778 Если (InLevel && LightingScenario)
1780   Вызывает BuildDataResourcesToKeep.Add(InLevel->LevelBuildDataId)
1782   Перебор — for (const AActor* Actor : InLevel->Actors)
1784     Если (!Actor)
1786       Переходит к следующей итерации — continue;
1789     Перебор — for (const UActorComponent* Component : Actor->GetComponents())
1791       Если (!Component)
1793         Переходит к следующей итерации — continue;
1796       Объявляет — const UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component);
1797       Если (PrimitiveComponent)
1799         Вызывает PrimitiveComponent->AddMapBuildDataGUIDs(BuildDataResourcesToKeep)
1800         Переходит к следующей итерации — continue;
1803       Объявляет — const ULightComponent* LightComponent = Cast<ULightComponent>(Component);
1804       Если (LightComponent)
1806         Вызывает BuildDataResourcesToKeep.Add(LightComponent->LightGuid)
1807         Переходит к следующей итерации — continue;
1810       Объявляет — const UReflectionCaptureComponent* ReflectionCaptureComponent = Cast<UReflectionCaptureComponent>(Component);
1811       Если (ReflectionCaptureComponent)
1813         Вызывает BuildDataResourcesToKeep.Add(ReflectionCaptureComponent->MapBuildDataId)
1814         Переходит к следующей итерации — continue;
```

<a id="sym-246104"></a>

## GPULightmass::FLocalLightBuildInfo::AllocateMapBuildData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1821 · function

```
void GPULightmass::FLocalLightBuildInfo::AllocateMapBuildData(ULevel * StorageLevel)
```

AST · строки 1821–1830

```
1823 Вызывает check(!CastsStationaryShadow() || GetComponentUObject()->PreviewShadowMapChannel != INDEX_NONE)
1825 Объявляет — UMapBuildDataRegistry* Registry = StorageLevel->GetOrCreateMapBuildData();
1826 Объявляет — FLightComponentMapBuildData& LightBuildData = Registry->FindOrAllocateLightBuildData(GetComponentUObject()->LightGuid, true);
1827 Записывает в LightBuildData.ShadowMapChannel значение CastsStationaryShadow() ? GetComponentUObject()->PreviewShadowMapChannel : INDEX_NONE
1829 Записывает в LightBuildData.DepthMap значение LightComponentMapBuildData->DepthMap
```

<a id="sym-246105"></a>

## GPULightmass::FScene::AddRelevantStaticLightGUIDs

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1832 · function

```
void GPULightmass::FScene::AddRelevantStaticLightGUIDs(FQuantizedLightmapData * QuantizedLightmapData,const FBoxSphereBounds & WorldBounds)
```

AST · строки 1832–1879

```
1835 Перебор — for (FDirectionalLightBuildInfo& DirectionalLight : LightScene.DirectionalLights.Elements)
1837   Если (!DirectionalLight.bStationary)
1839     Объявляет — UDirectionalLightComponent* Light = DirectionalLight.ComponentUObject;
1840     Вызывает QuantizedLightmapData->LightGuids.Add(Light->LightGuid)
1844 Перебор — for (FPointLightBuildInfo& PointLight : LightScene.PointLights.Elements)
1846   Если (!PointLight.bStationary)
1848     Объявляет — UPointLightComponent* Light = PointLight.ComponentUObject;
1849     Если (PointLight.AffectsBounds(WorldBounds))
1851       Вызывает QuantizedLightmapData->LightGuids.Add(Light->LightGuid)
1856 Перебор — for (FSpotLightBuildInfo& SpotLight : LightScene.SpotLights.Elements)
1858   Если (!SpotLight.bStationary)
1860     Объявляет — USpotLightComponent* Light = SpotLight.ComponentUObject;
1861     Если (SpotLight.AffectsBounds(WorldBounds))
1863       Вызывает QuantizedLightmapData->LightGuids.Add(Light->LightGuid)
1868 Перебор — for (FRectLightBuildInfo& RectLight : LightScene.RectLights.Elements)
1870   Если (!RectLight.bStationary)
1872     Объявляет — URectLightComponent* Light = RectLight.ComponentUObject;
1873     Если (RectLight.AffectsBounds(WorldBounds))
1875       Вызывает QuantizedLightmapData->LightGuids.Add(Light->LightGuid)
```

<a id="sym-246106"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1881 · function

```
void GPULightmass::FScene::ApplyFinishedLightmapsToWorld()
```

AST · строки 1881–3034

```
1883 Объявляет — UWorld* World = GPULightmass->World;
1885 Объявляет — const bool bUseVirtualTextures = UseVirtualTextureLightmap(GetFeatureLevelShaderPlatform(World->GetFeatureLevel()));
1887 Объявляет — bool bHasSkyShadowing = LightScene.SkyLight.IsSet() && LightScene.SkyLight->CastsStationaryShadow();
1890 Объявляет — FScopedSlowTask SlowTask(3);
1891 Вызывает SlowTask.MakeDialog()
1893 Вызывает SlowTask.EnterProgressFrame(1, LOCTEXT("InvalidatingPreviousLightingStatus", "Invalidating previous lighting"))
1895 Объявляет — FGlobalComponentRecreateRenderStateContext RecreateRenderStateContext;
1897 Объявляет — ULevel* LightingScenario = World->GetActiveLightingScenario();
1901 Объявляет — TSet<FGuid> BuildDataResourcesToKeep;
1903 Цикл — for (int32 LevelIndex = 0; LevelIndex < World->GetNumLevels(); LevelIndex++)
1905   Объявляет — ULevel* Level = World->GetLevel(LevelIndex);
1907   Если (Level)
1909     Если (!Level->bIsVisible && !Level->bIsLightingScenario)
1912       Вызывает GatherBuildDataResourcesToKeep(Level, LightingScenario, BuildDataResourcesToKeep)
1917 Цикл — for (int32 LevelIndex = 0; LevelIndex < World->GetNumLevels(); LevelIndex++)
1919   Объявляет — ULevel* Level = World->GetLevel(LevelIndex);
1921   Если (Level)
1925     Если (Level->bIsVisible && (!Level->bIsLightingScenario || Level == LightingScenario))
1927       Вызывает Level->ReleaseRenderingResources()
1929       Если (Level->MapBuildData)
1931         Вызывает Level->MapBuildData->InvalidateStaticLighting(World, false, &BuildDataResourcesToKeep)
1937 Перебор — for (FDirectionalLightBuildInfo& DirectionalLight : LightScene.DirectionalLights.Elements)
1939   Вызывает DirectionalLight.AllocateMapBuildData(LightingScenario ? LightingScenario : DirectionalLight.ComponentUObject->GetOwner()->GetLevel())
1942 Перебор — for (FPointLightBuildInfo& PointLight : LightScene.PointLights.Elements)
1944   Вызывает PointLight.AllocateMapBuildData(LightingScenario ? LightingScenario : PointLight.ComponentUObject->GetOwner()->GetLevel())
1947 Перебор — for (FSpotLightBuildInfo& SpotLight : LightScene.SpotLights.Elements)
1949   Вызывает SpotLight.AllocateMapBuildData(LightingScenario ? LightingScenario : SpotLight.ComponentUObject->GetOwner()->GetLevel())
1952 Перебор — for (FRectLightBuildInfo& RectLight : LightScene.RectLights.Elements)
1954   Вызывает RectLight.AllocateMapBuildData(LightingScenario ? LightingScenario : RectLight.ComponentUObject->GetOwner()->GetLevel())
1957 Если (RenderState.VolumetricLightmapRenderer->NumTotalBricks > 0)
1959   Объявляет — ULevel* SubLevelStorageLevel = LightingScenario ? LightingScenario : ToRawPtr(World->PersistentLevel);
1960   Объявляет — UMapBuildDataRegistry* SubLevelRegistry = SubLevelStorageLevel->GetOrCreateMapBuildData();
1961   Объявляет — FPrecomputedVolumetricLightmapData& SubLevelData = SubLevelRegistry->AllocateLevelPrecomputedVolumetricLightmapBuildData(World->PersistentLevel->LevelBuildDataId);
1963   Записывает в SubLevelData значение *RenderState.VolumetricLightmapRenderer->GetPrecomputedVolumetricLightmapForPreview()->Data
1965   Вызывает ENQUEUE_RENDER_COMMAND(ReadbackVLMDataCmd)([&SubLevelData](FRHICommandListImmediate& RHICmdList) { SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::GPU0()); ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.IndirectionTexture, SubLevelData.IndirectionTextureDimensions); ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.BrickData.AmbientVector, SubLevelData.BrickDataDimensions); for (int32 i = 0; i < UE_ARRAY_COUNT(SubLevelData.BrickData.SHCoefficients); i++) { ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.BrickData.SHCoefficients[i], SubLevelData.BrickDataDimensions); } ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.BrickData.DirectionalLightShadowing, SubLevelData.BrickDataDimensions); ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.BrickData.SkyBentNormal, SubLevelData.BrickDataDimensions); })
1979 Если (RenderState.LightmapRenderer->bOnlyBakeWhatYouSee)
1981   Перебор — for (FLightmapRenderState& Lightmap : RenderState.LightmapRenderStates.Elements)
1983     Цикл — for (int32 TileX = 0; TileX < Lightmap.GetPaddedSizeInTiles().X; TileX++)
1985       Вызывает FTileDataLayer::Evict()
1987       Цикл — for (int32 TileY = 0; TileY < Lightmap.GetPaddedSizeInTiles().Y; TileY++)
1989         Объявляет — FTileVirtualCoordinates Coords(FIntPoint(TileX, TileY), 0);
1990         Если (!Lightmap.DoesTileHaveValidCPUData(Coords, RenderState.LightmapRenderer->GetCurrentRevision()))
1992           Если (!Lightmap.TileStorage.Contains(Coords))
1994             Вызывает Lightmap.TileStorage.Add(Coords, FTileStorage{})
1997           Цикл — for (int32 MipLevel = 0; MipLevel <= Lightmap.GetMaxLevel(); MipLevel++)
1999             Объявляет — FTileVirtualCoordinates ParentCoords(FIntPoint(TileX / (1 << MipLevel), TileY / (1 << MipLevel)), MipLevel);
2000             Если (Lightmap.DoesTileHaveValidCPUData(ParentCoords, RenderState.LightmapRenderer->GetCurrentRevision()))
2002               Вызывает Lightmap.TileStorage[Coords].CPUTextureData[0]->Decompress()
2003               Вызывает Lightmap.TileStorage[Coords].CPUTextureData[1]->Decompress()
2004               Вызывает Lightmap.TileStorage[Coords].CPUTextureData[2]->Decompress()
2005               Вызывает Lightmap.TileStorage[Coords].CPUTextureData[3]->Decompress()
2007               Вызывает Lightmap.TileStorage[ParentCoords].CPUTextureData[0]->Decompress()
2008               Вызывает Lightmap.TileStorage[ParentCoords].CPUTextureData[1]->Decompress()
2009               Вызывает Lightmap.TileStorage[ParentCoords].CPUTextureData[2]->Decompress()
2010               Вызывает Lightmap.TileStorage[ParentCoords].CPUTextureData[3]->Decompress()
2012               Цикл — for (int32 X = 0; X < GPreviewLightmapVirtualTileSize; X++)
2014                 Цикл — for (int32 Y = 0; Y < GPreviewLightmapVirtualTileSize; Y++)
2016                   Объявляет — FIntPoint DstPixelPosition = FIntPoint(X, Y);
2017                   Объявляет — FIntPoint SrcPixelPosition = (FIntPoint(TileX, TileY) * GPreviewLightmapVirtualTileSize + FIntPoint(X, Y)) / (1 << MipLevel);
2018                   Обновляет SrcPixelPosition.X операцией %= с GPreviewLightmapVirtualTileSize
2019                   Обновляет SrcPixelPosition.Y операцией %= с GPreviewLightmapVirtualTileSize
2021                   Объявляет — int32 DstRowPitchInPixels = GPreviewLightmapVirtualTileSize;
2022                   Объявляет — int32 SrcRowPitchInPixels = GPreviewLightmapVirtualTileSize;
2024                   Объявляет — int32 SrcLinearIndex = SrcPixelPosition.Y * SrcRowPitchInPixels + SrcPixelPosition.X;
2025                   Объявляет — int32 DstLinearIndex = DstPixelPosition.Y * DstRowPitchInPixels + DstPixelPosition.X;
2027                   Записывает в Lightmap.TileStorage[Coords].CPUTextureData[0]->Data[DstLinearIndex] значение Lightmap.TileStorage[ParentCoords].CPUTextureData[0]->Data[SrcLinearIndex]
2028                   Записывает в Lightmap.TileStorage[Coords].CPUTextureData[1]->Data[DstLinearIndex] значение Lightmap.TileStorage[ParentCoords].CPUTextureData[1]->Data[SrcLinearIndex]
2029                   Записывает в Lightmap.TileStorage[Coords].CPUTextureData[2]->Data[DstLinearIndex] значение Lightmap.TileStorage[ParentCoords].CPUTextureData[2]->Data[SrcLinearIndex]
2030                   Записывает в Lightmap.TileStorage[Coords].CPUTextureData[3]->Data[DstLinearIndex] значение Lightmap.TileStorage[ParentCoords].CPUTextureData[3]->Data[SrcLinearIndex]
2034               Выходит из ближайшего цикла или switch — break;
2043 Вызывает SlowTask.EnterProgressFrame(1, LOCTEXT("EncodingTexturesStaticLightingStatis", "Encoding textures"))
2046 Объявляет — int32 NumLightmapsToTranscode = 0;
2048 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < StaticMeshInstances.Elements.Num(); InstanceIndex++)
2050   Цикл — for (int32 LODIndex = 0; LODIndex < StaticMeshInstances.Elements[InstanceIndex].LODLightmaps.Num(); LODIndex++)
2052     Если (StaticMeshInstances.Elements[InstanceIndex].LODLightmaps[LODIndex].IsValid())
2054       Операция — NumLightmapsToTranscode++
2059 Цикл — for (int32 InstanceGroupIndex = 0; InstanceGroupIndex < InstanceGroups.Elements.Num(); InstanceGroupIndex++)
2061   Цикл — for (int32 LODIndex = 0; LODIndex < InstanceGroups.Elements[InstanceGroupIndex].LODLightmaps.Num(); LODIndex++)
2063     Если (InstanceGroups.Elements[InstanceGroupIndex].LODLightmaps[LODIndex].IsValid())
2065       Операция — NumLightmapsToTranscode++
2070 Цикл — for (int32 LandscapeIndex = 0; LandscapeIndex < Landscapes.Elements.Num(); LandscapeIndex++)
2072   Цикл — for (int32 LODIndex = 0; LODIndex < Landscapes.Elements[LandscapeIndex].LODLightmaps.Num(); LODIndex++)
2074     Если (Landscapes.Elements[LandscapeIndex].LODLightmaps[LODIndex].IsValid())
2076       Операция — NumLightmapsToTranscode++
2081 Объявляет — FDenoiserContext DenoiserContext;
2083 Объявляет — FScopedSlowTask SubSlowTask(NumLightmapsToTranscode, LOCTEXT("TranscodingLightmaps", "Transcoding lightmaps"));
2084 Вызывает SubSlowTask.MakeDialog()
2086 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < StaticMeshInstances.Elements.Num(); InstanceIndex++)
2088   Цикл — for (int32 LODIndex = 0; LODIndex < StaticMeshInstances.Elements[InstanceIndex].LODLightmaps.Num(); LODIndex++)
2090     Если (StaticMeshInstances.Elements[InstanceIndex].LODLightmaps[LODIndex].IsValid())
2092       Если (Settings->DenoisingOptions == EGPULightmassDenoisingOptions::OnCompletion)
2094         Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("DenoisingAndTranscodingLightmaps", "Denoising & transcoding lightmaps"))
2096       Иначе
2098         Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("TranscodingLightmaps", "Transcoding lightmaps"))
2101       Объявляет — FLightmapRenderState& Lightmap = RenderState.LightmapRenderStates.Elements[StaticMeshInstances.Elements[InstanceIndex].LODLightmaps[LODIndex].GetElementId()];
2103       Перебор — for (auto& Tile : Lightmap.TileStorage)
2105         Вызывает Tile.Value.CPUTextureData[0]->Decompress()
2106         Вызывает Tile.Value.CPUTextureData[1]->Decompress()
2107         Вызывает Tile.Value.CPUTextureData[2]->Decompress()
2108         Вызывает Tile.Value.CPUTextureData[3]->Decompress()
2112       Объявляет — TArray<FLightSampleData> LightSampleData;
2113       Вызывает LightSampleData.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2115       Объявляет — TArray<FLinearColor> IncidentLighting;
2116       Объявляет — TArray<FLinearColor> LuminanceSH;
2117       Объявляет — TArray<FVector3f> SkyBentNormal;
2119       Вызывает IncidentLighting.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2120       Вызывает LuminanceSH.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2123       Объявляет — int32 SrcRowPitchInPixels = GPreviewLightmapVirtualTileSize;
2124       Объявляет — int32 DstRowPitchInPixels = Lightmap.GetSize().X;
2126       Вызывает CopyRectTiled( FIntPoint(0, 0), FIntRect(FIntPoint(0, 0), Lightmap.GetSize()), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &IncidentLighting, &LuminanceSH](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { IncidentLighting[DstLinearIndex] = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[0]->Data[SrcLinearIndex]; LuminanceSH[DstLinearIndex] = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[1]->Data[SrcLinearIndex]; })
2137       Если (bHasSkyShadowing)
2139         Вызывает SkyBentNormal.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2141         Вызывает CopyRectTiled( FIntPoint(0, 0), FIntRect(FIntPoint(0, 0), Lightmap.GetSize()), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &SkyBentNormal](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { FLinearColor SkyOcclusion = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[3]->Data[SrcLinearIndex]; // Revert sqrt in LightmapEncoding.ush which was done for preview float Length = SkyOcclusion.A * SkyOcclusion.A; FVector3f UnpackedBentNormalVector = FVector3f(SkyOcclusion) * 2.0f - 1.0f; SkyBentNormal[DstLinearIndex] = UnpackedBentNormalVector * Length; })
2158       Если (Settings->DenoisingOptions == EGPULightmassDenoisingOptions::OnCompletion)
2160         Если (Settings->Denoiser == EGPULightmassDenoiser::SimpleFireflyRemover)
2162           Объявляет — TLightSampleDataProvider<FLinearColor> GISampleData(Lightmap.GetSize(), IncidentLighting, LuminanceSH);
2163           Вызывает SimpleFireflyFilter(GISampleData)
2165           Если (bHasSkyShadowing)
2167             Объявляет — TLightSampleDataProvider<FVector3f> SkyBentNormalSampleData(Lightmap.GetSize(), IncidentLighting, SkyBentNormal);
2168             Вызывает SimpleFireflyFilter(SkyBentNormalSampleData)
2171         Иначе
2173           Если (bHasSkyShadowing)
2175             Вызывает DenoiseSkyBentNormal(Lightmap.GetSize(), IncidentLighting, SkyBentNormal, DenoiserContext)
2177           Вызывает DenoiseRawData(Lightmap.GetSize(), IncidentLighting, LuminanceSH, DenoiserContext)
2181       Цикл — for (int32 Y = 0 ; Y < Lightmap.GetSize().Y; Y++)
2183         Цикл — for (int32 X = 0 ; X < Lightmap.GetSize().X; X++)
2185           Объявляет — int32 LinearIndex = Y * Lightmap.GetSize().X + X;
2186           Записывает в LightSampleData[LinearIndex] значение ConvertToLightSample(IncidentLighting[LinearIndex], LuminanceSH[LinearIndex])
2190       Если (bHasSkyShadowing)
2192         Цикл — for (int32 Y = 0 ; Y < Lightmap.GetSize().Y; Y++)
2194           Цикл — for (int32 X = 0 ; X < Lightmap.GetSize().X; X++)
2196             Объявляет — int32 LinearIndex = Y * Lightmap.GetSize().X + X;
2197             Записывает в LightSampleData[LinearIndex].SkyOcclusion[0] значение SkyBentNormal[LinearIndex].X
2198             Записывает в LightSampleData[LinearIndex].SkyOcclusion[1] значение SkyBentNormal[LinearIndex].Y
2199             Записывает в LightSampleData[LinearIndex].SkyOcclusion[2] значение SkyBentNormal[LinearIndex].Z
2204       Ветка препроцессора — #if 0
2207         Объявляет — TArray<FVector> Color;
2208         Объявляет — TArray<FVector> SH;
2209         Вызывает Color.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2210         Вызывает SH.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2212         Цикл — for (int32 Y = 0; Y < Lightmap.GetSize().Y; Y++)
2214           Цикл — for (int32 X = 0; X < Lightmap.GetSize().X; X++)
2216             Записывает в Color[Y * Lightmap.GetSize().X + X][0] значение LightSampleData[Y * Lightmap.GetSize().X + X].Coefficients[0][0]
2217             Записывает в Color[Y * Lightmap.GetSize().X + X][1] значение LightSampleData[Y * Lightmap.GetSize().X + X].Coefficients[0][1]
2218             Записывает в Color[Y * Lightmap.GetSize().X + X][2] значение LightSampleData[Y * Lightmap.GetSize().X + X].Coefficients[0][2]
2220             Записывает в SH[Y * Lightmap.GetSize().X + X][0] значение LightSampleData[Y * Lightmap.GetSize().X + X].Coefficients[1][0]
2221             Записывает в SH[Y * Lightmap.GetSize().X + X][1] значение LightSampleData[Y * Lightmap.GetSize().X + X].Coefficients[1][1]
2222             Записывает в SH[Y * Lightmap.GetSize().X + X][2] значение LightSampleData[Y * Lightmap.GetSize().X + X].Coefficients[1][2]
2227         Вызывает FFileHelper::SaveStringToFile( FString::Printf(TEXT("PF\n%d %d\n-1.0\n"), Lightmap.GetSize().X, Lightmap.GetSize().Y), *FString::Printf(TEXT("%s_Irradiance_%dspp.pfm"), *Lightmap.Name, GGPULightmassSamplesPerTexel), FFileHelper::EEncodingOptions::ForceAnsi )
2233         Объявляет — TArray<uint8> Bytes((uint8*)Color.GetData(), Color.GetTypeSize() * Color.Num());
2235         Вызывает FFileHelper::SaveArrayToFile(Bytes, *FString::Printf(TEXT("%s_Irradiance_%dspp.pfm"), *Lightmap.Name, GGPULightmassSamplesPerTexel), &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
2239         Вызывает FFileHelper::SaveStringToFile( FString::Printf(TEXT("PF\n%d %d\n-1.0\n"), Lightmap.GetSize().X, Lightmap.GetSize().Y), *FString::Printf(TEXT("%s_SH_%dspp.pfm"), *Lightmap.Name, GGPULightmassSamplesPerTexel), FFileHelper::EEncodingOptions::ForceAnsi )
2245         Объявляет — TArray<uint8> Bytes((uint8*)SH.GetData(), SH.GetTypeSize() * SH.Num());
2247         Вызывает FFileHelper::SaveArrayToFile(Bytes, *FString::Printf(TEXT("%s_SH_%dspp.pfm"), *Lightmap.Name, GGPULightmassSamplesPerTexel), &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
2252       Объявляет — FQuantizedLightmapData* QuantizedLightmapData = new FQuantizedLightmapData();
2253       Записывает в QuantizedLightmapData->SizeX значение Lightmap.GetSize().X
2254       Записывает в QuantizedLightmapData->SizeY значение Lightmap.GetSize().Y
2255       Записывает в QuantizedLightmapData->bHasSkyShadowing значение bHasSkyShadowing
2257       Вызывает QuantizeLightSamples(LightSampleData, QuantizedLightmapData->Data, QuantizedLightmapData->Scale, QuantizedLightmapData->Add)
2259       Вызывает AddRelevantStaticLightGUIDs(QuantizedLightmapData, StaticMeshInstances.Elements[InstanceIndex].WorldBounds)
2262       Объявляет — TMap<ULightComponent*, FShadowMapData2D*> ShadowMaps;
2264       Объявляет — auto TransencodeShadowMap = [&Lightmap, &ShadowMaps]( FLocalLightBuildInfo& LightBuildInfo, FLocalLightRenderState& Light ) { check(Light.bStationary && Light.bCastShadow); check(Light.ShadowMapChannel != INDEX_NONE); FQuantizedShadowSignedDistanceFieldData2D* ShadowMap = new FQuantizedShadowSignedDistanceFieldData2D(Lightmap.GetSize().X, Lightmap.GetSize().Y); int32 SrcRowPitchInPixels = GPreviewLightmapVirtualTileSize; int32 DstRowPitchInPixels = Lightmap.GetSize().X; CopyRectTiled( FIntPoint(0, 0), FIntRect(FIntPoint(0, 0), Lightmap.GetSize()), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &ShadowMap, &Light](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { ShadowMap->GetData()[DstLinearIndex] = ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], Light.ShadowMapChannel); }); ShadowMaps.Add(LightBuildInfo.GetComponentUObject(), ShadowMap); };
2291       Перебор — for (FDirectionalLightBuildInfo& DirectionalLight : LightScene.DirectionalLights.Elements)
2293         Если (!DirectionalLight.CastsStationaryShadow())
2295           Переходит к следующей итерации — continue;
2298         Объявляет — int32 ElementId = &DirectionalLight - LightScene.DirectionalLights.Elements.GetData();
2299         Вызывает TransencodeShadowMap(DirectionalLight, RenderState.LightSceneRenderState.DirectionalLights.Elements[ElementId])
2302       Перебор — for (FPointLightRenderStateRef& PointLight : Lightmap.RelevantPointLights)
2304         Объявляет — int32 ElementId = PointLight.GetElementIdChecked();
2305         Вызывает TransencodeShadowMap(LightScene.PointLights.Elements[ElementId], PointLight)
2308       Перебор — for (FSpotLightRenderStateRef& SpotLight : Lightmap.RelevantSpotLights)
2310         Объявляет — int32 ElementId = SpotLight.GetElementIdChecked();
2311         Вызывает TransencodeShadowMap(LightScene.SpotLights.Elements[ElementId], SpotLight)
2314       Перебор — for (FRectLightRenderStateRef& RectLight : Lightmap.RelevantRectLights)
2316         Объявляет — int32 ElementId = RectLight.GetElementIdChecked();
2317         Вызывает TransencodeShadowMap(LightScene.RectLights.Elements[ElementId], RectLight)
2322       Объявляет — UStaticMeshComponent* StaticMeshComponent = StaticMeshInstances.Elements[InstanceIndex].ComponentUObject;
2323       Если (StaticMeshComponent && StaticMeshComponent->GetOwner() && StaticMeshComponent->GetOwner()->GetLevel())
2326         Вызывает check(!StaticMeshComponent->IsRenderStateCreated())
2330         Вызывает check(StaticMeshComponent->GetSceneData().AttachmentCounter.GetValue() == 0)
2333         Объявляет — const bool bLODDataCountChanged = StaticMeshComponent->SetLODDataCount(LODIndex + 1, StaticMeshComponent->GetStaticMesh()->GetNumLODs());
2334         Если (bLODDataCountChanged)
2336           Вызывает StaticMeshComponent->MarkPackageDirty()
2339         Объявляет — ELightMapPaddingType PaddingType = GAllowLightmapPadding ? LMPT_NormalPadding : LMPT_NoPadding;
2340         Объявляет — const bool bHasNonZeroData = QuantizedLightmapData->HasNonZeroData();
2342         Объявляет — ULevel* StorageLevel = LightingScenario ? LightingScenario : StaticMeshComponent->GetOwner()->GetLevel();
2343         Объявляет — UMapBuildDataRegistry* Registry = StorageLevel->GetOrCreateMapBuildData();
2347         Объявляет — int32 LODLevelToStoreLODInfo = StaticMeshComponent->GetStaticMesh()->HasValidNaniteData() ? 0 : LODIndex;
2348         Объявляет — FStaticMeshComponentLODInfo& ComponentLODInfo = StaticMeshComponent->LODData[LODLevelToStoreLODInfo];
2351         Если (Registry->GetMeshBuildDataDuringBuild(ComponentLODInfo.MapBuildDataId))
2353           Вызывает ComponentLODInfo.MapBuildDataId.Invalidate()
2355           Если (LODLevelToStoreLODInfo > 0)
2358             Вызывает StaticMeshComponent->LODData[0].MapBuildDataId.Invalidate()
2359             Вызывает verify(StaticMeshComponent->LODData[0].CreateMapBuildDataId(0))
2363         Если (ComponentLODInfo.CreateMapBuildDataId(LODLevelToStoreLODInfo))
2365           Вызывает StaticMeshComponent->MarkPackageDirty()
2368         Объявляет — FMeshMapBuildData& MeshBuildData = Registry->AllocateMeshBuildData(ComponentLODInfo.MapBuildDataId, true);
2370         Объявляет — const bool bNeedsLightMap = bHasNonZeroData || (bUseVirtualTextures && ShadowMaps.Num() > 0);
2371         Если (bNeedsLightMap)
2374           Объявляет — TMap<ULightComponent*, FShadowMapData2D*> EmptyShadowMapData;
2375           Записывает в MeshBuildData.LightMap значение FLightMap2D::AllocateLightMap( Registry, QuantizedLightmapData, bUseVirtualTextures ? ShadowMaps : EmptyShadowMapData, StaticMeshComponent->Bounds, PaddingType, LMF_Streamed )
2384         Иначе
2386           Записывает в MeshBuildData.LightMap значение NULL
2387           Операция — delete QuantizedLightmapData
2390         Если (ShadowMaps.Num() > 0 && !bUseVirtualTextures)
2392           Записывает в MeshBuildData.ShadowMap значение FShadowMap2D::AllocateShadowMap( Registry, ShadowMaps, StaticMeshComponent->Bounds, PaddingType, SMF_Streamed )
2400         Иначе
2402           Записывает в MeshBuildData.ShadowMap значение NULL
2407       Вызывает FTileDataLayer::Evict()
2412 Цикл — for (int32 InstanceGroupIndex = 0; InstanceGroupIndex < InstanceGroups.Elements.Num(); InstanceGroupIndex++)
2414   Цикл — for (int32 LODIndex = 0; LODIndex < InstanceGroups.Elements[InstanceGroupIndex].LODLightmaps.Num(); LODIndex++)
2416     Если (InstanceGroups.Elements[InstanceGroupIndex].LODLightmaps[LODIndex].IsValid())
2418       Если (Settings->DenoisingOptions == EGPULightmassDenoisingOptions::OnCompletion)
2420         Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("DenoisingAndTranscodingLightmaps", "Denoising & transcoding lightmaps"))
2422       Иначе
2424         Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("TranscodingLightmaps", "Transcoding lightmaps"))
2427       Объявляет — FLightmapRenderState& Lightmap = RenderState.LightmapRenderStates.Elements[InstanceGroups.Elements[InstanceGroupIndex].LODLightmaps[LODIndex].GetElementId()];
2429       Перебор — for (auto& Tile : Lightmap.TileStorage)
2431         Вызывает Tile.Value.CPUTextureData[0]->Decompress()
2432         Вызывает Tile.Value.CPUTextureData[1]->Decompress()
2433         Вызывает Tile.Value.CPUTextureData[2]->Decompress()
2434         Вызывает Tile.Value.CPUTextureData[3]->Decompress()
2437       Объявляет — FInstanceGroup& InstanceGroup = InstanceGroups.Elements[InstanceGroupIndex];
2439       Объявляет — int32 BaseLightMapWidth = InstanceGroup.LODPerInstanceLightmapSize[LODIndex].X;
2440       Объявляет — int32 BaseLightMapHeight = InstanceGroup.LODPerInstanceLightmapSize[LODIndex].Y;
2442       Объявляет — int32 InstancesPerRow = FMath::CeilToInt(FMath::Sqrt(static_cast<float>(InstanceGroup.ComponentUObject->PerInstanceSMData.Num())));
2445       Объявляет — TArray<TArray<FLightSampleData>> InstanceGroupLightSampleData;
2446       Объявляет — TArray<TUniquePtr<FQuantizedLightmapData>> InstancedSourceQuantizedData;
2447       Объявляет — TArray<TMap<ULightComponent*, TUniquePtr<FShadowMapData2D>>> InstancedShadowMapData;
2448       Вызывает InstanceGroupLightSampleData.AddDefaulted(InstanceGroup.ComponentUObject->PerInstanceSMData.Num())
2449       Вызывает InstancedSourceQuantizedData.AddDefaulted(InstanceGroup.ComponentUObject->PerInstanceSMData.Num())
2450       Вызывает InstancedShadowMapData.AddDefaulted(InstanceGroup.ComponentUObject->PerInstanceSMData.Num())
2452       Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceGroupLightSampleData.Num(); InstanceIndex++)
2454         Объявляет — TArray<FLinearColor> IncidentLighting;
2455         Объявляет — TArray<FLinearColor> LuminanceSH;
2456         Объявляет — TArray<FVector3f> SkyBentNormal;
2457         Вызывает IncidentLighting.AddZeroed(BaseLightMapWidth * BaseLightMapHeight)
2458         Вызывает LuminanceSH.AddZeroed(BaseLightMapWidth * BaseLightMapHeight)
2460         Объявляет — TArray<FLightSampleData>& LightSampleData = InstanceGroupLightSampleData[InstanceIndex];
2461         Вызывает LightSampleData.AddZeroed(BaseLightMapWidth * BaseLightMapHeight)
2462         Записывает в InstancedSourceQuantizedData[InstanceIndex] значение MakeUnique<FQuantizedLightmapData>()
2464         Объявляет — int32 SrcRowPitchInPixels = GPreviewLightmapVirtualTileSize;
2465         Объявляет — int32 DstRowPitchInPixels = BaseLightMapWidth;
2467         Объявляет — int32 RenderIndex = InstanceGroup.ComponentUObject->GetRenderIndex(InstanceIndex);
2469         Если (RenderIndex != INDEX_NONE)
2471           Объявляет — FIntPoint InstanceTilePos = FIntPoint(RenderIndex % InstancesPerRow, RenderIndex / InstancesPerRow);
2472           Объявляет — FIntPoint InstanceTileMin = FIntPoint(InstanceTilePos.X * BaseLightMapWidth, InstanceTilePos.Y * BaseLightMapHeight);
2474           Вызывает CopyRectTiled( InstanceTileMin, FIntRect(FIntPoint(0, 0), FIntPoint(BaseLightMapWidth, BaseLightMapHeight)), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &IncidentLighting, &LuminanceSH](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { IncidentLighting[DstLinearIndex] = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[0]->Data[SrcLinearIndex]; LuminanceSH[DstLinearIndex] = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[1]->Data[SrcLinearIndex]; })
2485           Если (bHasSkyShadowing)
2487             Вызывает SkyBentNormal.AddZeroed(BaseLightMapWidth * BaseLightMapHeight)
2489             Вызывает CopyRectTiled( InstanceTileMin, FIntRect(FIntPoint(0, 0), FIntPoint(BaseLightMapWidth, BaseLightMapHeight)), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &SkyBentNormal](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { FLinearColor SkyOcclusion = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[3]->Data[SrcLinearIndex]; // Revert sqrt in LightmapEncoding.ush which was done for preview float Length = SkyOcclusion.A * SkyOcclusion.A; FVector3f UnpackedBentNormalVector = FVector3f(SkyOcclusion) * 2.0f - 1.0f; SkyBentNormal[DstLinearIndex] = UnpackedBentNormalVector * Length; })
2505           Если (Settings->DenoisingOptions == EGPULightmassDenoisingOptions::OnCompletion)
2507             Если (Settings->Denoiser == EGPULightmassDenoiser::SimpleFireflyRemover)
2509               Объявляет — TLightSampleDataProvider<FLinearColor> SampleData(FIntPoint{BaseLightMapWidth, BaseLightMapHeight}, IncidentLighting, LuminanceSH);
2510               Вызывает SimpleFireflyFilter(SampleData)
2512               Если (bHasSkyShadowing)
2514                 Объявляет — TLightSampleDataProvider<FVector3f> SkyBentNormalSampleData(FIntPoint{BaseLightMapWidth, BaseLightMapHeight}, IncidentLighting, SkyBentNormal);
2515                 Вызывает SimpleFireflyFilter(SkyBentNormalSampleData)
2518             Иначе
2520               Если (bHasSkyShadowing)
2522                 Вызывает DenoiseSkyBentNormal(FIntPoint{BaseLightMapWidth, BaseLightMapHeight}, IncidentLighting, SkyBentNormal, DenoiserContext)
2524               Вызывает DenoiseRawData(FIntPoint{BaseLightMapWidth, BaseLightMapHeight}, IncidentLighting, LuminanceSH, DenoiserContext)
2528           Цикл — for (int32 Y = 0; Y < BaseLightMapHeight; Y++)
2530             Цикл — for (int32 X = 0; X < BaseLightMapWidth; X++)
2532               Объявляет — int32 LinearIndex = Y * BaseLightMapWidth + X;
2533               Записывает в LightSampleData[LinearIndex] значение ConvertToLightSample(IncidentLighting[LinearIndex], LuminanceSH[LinearIndex])
2537           Если (bHasSkyShadowing)
2539             Цикл — for (int32 Y = 0; Y < BaseLightMapHeight; Y++)
2541               Цикл — for (int32 X = 0; X < BaseLightMapWidth; X++)
2543                 Объявляет — int32 LinearIndex = Y * BaseLightMapWidth + X;
2544                 Записывает в LightSampleData[LinearIndex].SkyOcclusion[0] значение SkyBentNormal[LinearIndex].X
2545                 Записывает в LightSampleData[LinearIndex].SkyOcclusion[1] значение SkyBentNormal[LinearIndex].Y
2546                 Записывает в LightSampleData[LinearIndex].SkyOcclusion[2] значение SkyBentNormal[LinearIndex].Z
2552         Объявляет — FQuantizedLightmapData& QuantizedLightmapData = *InstancedSourceQuantizedData[InstanceIndex];
2553         Записывает в QuantizedLightmapData.SizeX значение BaseLightMapWidth
2554         Записывает в QuantizedLightmapData.SizeY значение BaseLightMapHeight
2555         Записывает в QuantizedLightmapData.bHasSkyShadowing значение bHasSkyShadowing
2557         Вызывает QuantizeLightSamples(LightSampleData, QuantizedLightmapData.Data, QuantizedLightmapData.Scale, QuantizedLightmapData.Add)
2560         Объявляет — TMap<ULightComponent*, TUniquePtr<FShadowMapData2D>>& ShadowMaps = InstancedShadowMapData[InstanceIndex];
2565         Перебор — for (FDirectionalLightBuildInfo& DirectionalLight : LightScene.DirectionalLights.Elements)
2567           Если (!DirectionalLight.CastsStationaryShadow())
2569             Переходит к следующей итерации — continue;
2572           Вызывает check(DirectionalLight.ShadowMapChannel != INDEX_NONE)
2573           Объявляет — TUniquePtr<FQuantizedShadowSignedDistanceFieldData2D> ShadowMap = MakeUnique<FQuantizedShadowSignedDistanceFieldData2D>(BaseLightMapWidth, BaseLightMapHeight);
2575           Если (RenderIndex != INDEX_NONE)
2577             Объявляет — FIntPoint InstanceTilePos = FIntPoint(RenderIndex % InstancesPerRow, RenderIndex / InstancesPerRow);
2578             Объявляет — FIntPoint InstanceTileMin = FIntPoint(InstanceTilePos.X * BaseLightMapWidth, InstanceTilePos.Y * BaseLightMapHeight);
2580             Вызывает CopyRectTiled( InstanceTileMin, FIntRect(FIntPoint(0, 0), FIntPoint(BaseLightMapWidth, BaseLightMapHeight)), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &ShadowMap, &DirectionalLight](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { ShadowMap->GetData()[DstLinearIndex] = ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], DirectionalLight.ShadowMapChannel); })
2591           Вызывает ShadowMaps.Add(DirectionalLight.ComponentUObject, MoveTemp(ShadowMap))
2594         Перебор — for (FPointLightRenderStateRef& PointLight : Lightmap.RelevantPointLights)
2596           Вызывает check(PointLight->bStationary && PointLight->bCastShadow)
2597           Вызывает check(PointLight->ShadowMapChannel != INDEX_NONE)
2598           Объявляет — TUniquePtr<FQuantizedShadowSignedDistanceFieldData2D> ShadowMap = MakeUnique<FQuantizedShadowSignedDistanceFieldData2D>(BaseLightMapWidth, BaseLightMapHeight);
2600           Если (RenderIndex != INDEX_NONE)
2602             Объявляет — FIntPoint InstanceTilePos = FIntPoint(RenderIndex % InstancesPerRow, RenderIndex / InstancesPerRow);
2603             Объявляет — FIntPoint InstanceTileMin = FIntPoint(InstanceTilePos.X * BaseLightMapWidth, InstanceTilePos.Y * BaseLightMapHeight);
2605             Вызывает CopyRectTiled( InstanceTileMin, FIntRect(FIntPoint(0, 0), FIntPoint(BaseLightMapWidth, BaseLightMapHeight)), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &ShadowMap, &PointLight](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { ShadowMap->GetData()[DstLinearIndex] = ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], PointLight->ShadowMapChannel); })
2616           Вызывает ShadowMaps.Add(LightScene.PointLights.Elements[PointLight.GetElementIdChecked()].ComponentUObject, MoveTemp(ShadowMap))
2619         Перебор — for (FSpotLightRenderStateRef& SpotLight : Lightmap.RelevantSpotLights)
2621           Вызывает check(SpotLight->bStationary && SpotLight->bCastShadow)
2622           Вызывает check(SpotLight->ShadowMapChannel != INDEX_NONE)
2623           Объявляет — TUniquePtr<FQuantizedShadowSignedDistanceFieldData2D> ShadowMap = MakeUnique<FQuantizedShadowSignedDistanceFieldData2D>(BaseLightMapWidth, BaseLightMapHeight);
2625           Если (RenderIndex != INDEX_NONE)
2627             Объявляет — FIntPoint InstanceTilePos = FIntPoint(RenderIndex % InstancesPerRow, RenderIndex / InstancesPerRow);
2628             Объявляет — FIntPoint InstanceTileMin = FIntPoint(InstanceTilePos.X * BaseLightMapWidth, InstanceTilePos.Y * BaseLightMapHeight);
2630             Вызывает CopyRectTiled( InstanceTileMin, FIntRect(FIntPoint(0, 0), FIntPoint(BaseLightMapWidth, BaseLightMapHeight)), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &ShadowMap, &SpotLight](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { ShadowMap->GetData()[DstLinearIndex] = ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], SpotLight->ShadowMapChannel); })
2641           Вызывает ShadowMaps.Add(LightScene.SpotLights.Elements[SpotLight.GetElementIdChecked()].ComponentUObject, MoveTemp(ShadowMap))
2644         Перебор — for (FRectLightRenderStateRef& RectLight : Lightmap.RelevantRectLights)
2646           Вызывает check(RectLight->bStationary && RectLight->bCastShadow)
2647           Вызывает check(RectLight->ShadowMapChannel != INDEX_NONE)
2648           Объявляет — TUniquePtr<FQuantizedShadowSignedDistanceFieldData2D> ShadowMap = MakeUnique<FQuantizedShadowSignedDistanceFieldData2D>(BaseLightMapWidth, BaseLightMapHeight);
2650           Если (RenderIndex != INDEX_NONE)
2652             Объявляет — FIntPoint InstanceTilePos = FIntPoint(RenderIndex % InstancesPerRow, RenderIndex / InstancesPerRow);
2653             Объявляет — FIntPoint InstanceTileMin = FIntPoint(InstanceTilePos.X * BaseLightMapWidth, InstanceTilePos.Y * BaseLightMapHeight);
2655             Вызывает CopyRectTiled( InstanceTileMin, FIntRect(FIntPoint(0, 0), FIntPoint(BaseLightMapWidth, BaseLightMapHeight)), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &ShadowMap, &RectLight](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { ShadowMap->GetData()[DstLinearIndex] = ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], RectLight->ShadowMapChannel); })
2666           Вызывает ShadowMaps.Add(LightScene.RectLights.Elements[RectLight.GetElementIdChecked()].ComponentUObject, MoveTemp(ShadowMap))
2673       Если (InstancedSourceQuantizedData.Num() > 0)
2675         Объявляет — TUniquePtr<FQuantizedLightmapData>& QuantizedLightmapData = InstancedSourceQuantizedData[0];
2677         Вызывает AddRelevantStaticLightGUIDs(QuantizedLightmapData.Get(), InstanceGroup.WorldBounds)
2680       Объявляет — UStaticMesh* ResolvedMesh = InstanceGroup.ComponentUObject->GetStaticMesh();
2681       Если (InstanceGroup.ComponentUObject->LODData.Num() != ResolvedMesh->GetNumLODs())
2683         Вызывает InstanceGroup.ComponentUObject->MarkPackageDirty()
2687       Вызывает InstanceGroup.ComponentUObject->SetLODDataCount(ResolvedMesh->GetNumLODs(), ResolvedMesh->GetNumLODs())
2689       Объявляет — ULevel* StorageLevel = LightingScenario ? LightingScenario : InstanceGroup.ComponentUObject->GetOwner()->GetLevel();
2690       Объявляет — UMapBuildDataRegistry* Registry = StorageLevel->GetOrCreateMapBuildData();
2694       Объявляет — int32 LODLevelToStoreLODInfo = InstanceGroup.ComponentUObject->GetStaticMesh()->HasValidNaniteData() ? 0 : LODIndex;
2695       Объявляет — FStaticMeshComponentLODInfo& ComponentLODInfo = InstanceGroup.ComponentUObject->LODData[LODLevelToStoreLODInfo];
2698       Если (Registry->GetMeshBuildDataDuringBuild(ComponentLODInfo.MapBuildDataId))
2700         Вызывает ComponentLODInfo.MapBuildDataId.Invalidate()
2702         Если (LODLevelToStoreLODInfo > 0)
2705           Вызывает InstanceGroup.ComponentUObject->LODData[0].MapBuildDataId.Invalidate()
2706           Вызывает check(InstanceGroup.ComponentUObject->LODData[0].CreateMapBuildDataId(0))
2710       Если (ComponentLODInfo.CreateMapBuildDataId(LODLevelToStoreLODInfo))
2712         Вызывает InstanceGroup.ComponentUObject->MarkPackageDirty()
2715       Объявляет — FMeshMapBuildData& MeshBuildData = Registry->AllocateMeshBuildData(InstanceGroup.ComponentUObject->LODData[LODIndex].MapBuildDataId, true);
2717       Вызывает MeshBuildData.PerInstanceLightmapData.Empty(InstancedSourceQuantizedData.Num())
2718       Вызывает MeshBuildData.PerInstanceLightmapData.AddZeroed(InstancedSourceQuantizedData.Num())
2722       Объявляет — const ELightMapPaddingType PaddingType = GAllowLightmapPadding ? LMPT_NormalPadding : LMPT_NoPadding;
2724       Объявляет — TArray<TMap<ULightComponent*, TUniquePtr<FShadowMapData2D>>> EmptyShadowMapData;
2725       Объявляет — TRefCountPtr<FLightMap2D> NewLightMap = FLightMap2D::AllocateInstancedLightMap(Registry, InstanceGroup.ComponentUObject, MoveTemp(InstancedSourceQuantizedData), bUseVirtualTextures ? MoveTemp(InstancedShadowMapData) : MoveTemp(EmptyShadowMapData), Registry, InstanceGroup.ComponentUObject->LODData[LODIndex].MapBuildDataId, InstanceGroup.ComponentUObject->Bounds, PaddingType, LMF_Streamed);
2730       Записывает в MeshBuildData.LightMap значение NewLightMap
2732       Цикл — for (auto It = InstancedShadowMapData.CreateIterator(); It; It++)
2734         Если (It->Num() == 0)
2736           Вызывает It.RemoveCurrent()
2740       Если (InstancedShadowMapData.Num() > 0 && !bUseVirtualTextures)
2742         Объявляет — TRefCountPtr<FShadowMap2D> NewShadowMap = FShadowMap2D::AllocateInstancedShadowMap(Registry, InstanceGroup.ComponentUObject, MoveTemp(InstancedShadowMapData), Registry, InstanceGroup.ComponentUObject->LODData[LODIndex].MapBuildDataId, InstanceGroup.ComponentUObject->Bounds, PaddingType, SMF_Streamed);
2746         Записывает в MeshBuildData.ShadowMap значение NewShadowMap
2749       Вызывает FTileDataLayer::Evict()
2754 Цикл — for (int32 LandscapeIndex = 0; LandscapeIndex < Landscapes.Elements.Num(); LandscapeIndex++)
2756   Цикл — for (int32 LODIndex = 0; LODIndex < Landscapes.Elements[LandscapeIndex].LODLightmaps.Num(); LODIndex++)
2758     Если (Landscapes.Elements[LandscapeIndex].LODLightmaps[LODIndex].IsValid())
2760       Если (Settings->DenoisingOptions == EGPULightmassDenoisingOptions::OnCompletion)
2762         Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("DenoisingAndTranscodingLightmaps", "Denoising & transcoding lightmaps"))
2764       Иначе
2766         Вызывает SubSlowTask.EnterProgressFrame(1, LOCTEXT("TranscodingLightmaps", "Transcoding lightmaps"))
2769       Объявляет — FLightmapRenderState& Lightmap = RenderState.LightmapRenderStates.Elements[Landscapes.Elements[LandscapeIndex].LODLightmaps[LODIndex].GetElementId()];
2771       Перебор — for (auto& Tile : Lightmap.TileStorage)
2773         Вызывает Tile.Value.CPUTextureData[0]->Decompress()
2774         Вызывает Tile.Value.CPUTextureData[1]->Decompress()
2775         Вызывает Tile.Value.CPUTextureData[2]->Decompress()
2776         Вызывает Tile.Value.CPUTextureData[3]->Decompress()
2780       Объявляет — TArray<FLightSampleData> LightSampleData;
2781       Вызывает LightSampleData.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2783       Объявляет — TArray<FLinearColor> IncidentLighting;
2784       Объявляет — TArray<FLinearColor> LuminanceSH;
2785       Объявляет — TArray<FVector3f> SkyBentNormal;
2786       Вызывает IncidentLighting.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2787       Вызывает LuminanceSH.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2790       Объявляет — int32 SrcRowPitchInPixels = GPreviewLightmapVirtualTileSize;
2791       Объявляет — int32 DstRowPitchInPixels = Lightmap.GetSize().X;
2793       Вызывает CopyRectTiled( FIntPoint(0, 0), FIntRect(FIntPoint(0, 0), Lightmap.GetSize()), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &IncidentLighting, &LuminanceSH](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { IncidentLighting[DstLinearIndex] = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[0]->Data[SrcLinearIndex]; LuminanceSH[DstLinearIndex] = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[1]->Data[SrcLinearIndex]; })
2804       Если (bHasSkyShadowing)
2806         Вызывает SkyBentNormal.AddZeroed(Lightmap.GetSize().X * Lightmap.GetSize().Y)
2808         Вызывает CopyRectTiled( FIntPoint(0, 0), FIntRect(FIntPoint(0, 0), Lightmap.GetSize()), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &SkyBentNormal](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { FLinearColor SkyOcclusion = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[3]->Data[SrcLinearIndex]; // Revert sqrt in LightmapEncoding.ush which was done for preview float Length = SkyOcclusion.A * SkyOcclusion.A; FVector3f UnpackedBentNormalVector = FVector3f(SkyOcclusion) * 2.0f - 1.0f; SkyBentNormal[DstLinearIndex] = UnpackedBentNormalVector * Length; })
2824       Если (Settings->DenoisingOptions == EGPULightmassDenoisingOptions::OnCompletion)
2826         Если (Settings->Denoiser == EGPULightmassDenoiser::SimpleFireflyRemover)
2828           Объявляет — TLightSampleDataProvider<FLinearColor> GISampleData(Lightmap.GetSize(), IncidentLighting, LuminanceSH);
2829           Вызывает SimpleFireflyFilter(GISampleData)
2831           Если (bHasSkyShadowing)
2833             Объявляет — TLightSampleDataProvider<FVector3f> SkyBentNormalSampleData(Lightmap.GetSize(), IncidentLighting, SkyBentNormal);
2834             Вызывает SimpleFireflyFilter(SkyBentNormalSampleData)
2837         Иначе
2839           Если (bHasSkyShadowing)
2841             Вызывает DenoiseSkyBentNormal(Lightmap.GetSize(), IncidentLighting, SkyBentNormal, DenoiserContext)
2843           Вызывает DenoiseRawData(Lightmap.GetSize(), IncidentLighting, LuminanceSH, DenoiserContext)
2847       Цикл — for (int32 Y = 0 ; Y < Lightmap.GetSize().Y; Y++)
2849         Цикл — for (int32 X = 0 ; X < Lightmap.GetSize().X; X++)
2851           Объявляет — int32 LinearIndex = Y * Lightmap.GetSize().X + X;
2852           Записывает в LightSampleData[LinearIndex] значение ConvertToLightSample(IncidentLighting[LinearIndex], LuminanceSH[LinearIndex])
2856       Если (bHasSkyShadowing)
2858         Цикл — for (int32 Y = 0 ; Y < Lightmap.GetSize().Y; Y++)
2860           Цикл — for (int32 X = 0 ; X < Lightmap.GetSize().X; X++)
2862             Объявляет — int32 LinearIndex = Y * Lightmap.GetSize().X + X;
2863             Записывает в LightSampleData[LinearIndex].SkyOcclusion[0] значение SkyBentNormal[LinearIndex].X
2864             Записывает в LightSampleData[LinearIndex].SkyOcclusion[1] значение SkyBentNormal[LinearIndex].Y
2865             Записывает в LightSampleData[LinearIndex].SkyOcclusion[2] значение SkyBentNormal[LinearIndex].Z
2871       Объявляет — FQuantizedLightmapData* QuantizedLightmapData = new FQuantizedLightmapData();
2872       Записывает в QuantizedLightmapData->SizeX значение Lightmap.GetSize().X
2873       Записывает в QuantizedLightmapData->SizeY значение Lightmap.GetSize().Y
2874       Записывает в QuantizedLightmapData->bHasSkyShadowing значение bHasSkyShadowing
2876       Вызывает QuantizeLightSamples(LightSampleData, QuantizedLightmapData->Data, QuantizedLightmapData->Scale, QuantizedLightmapData->Add)
2878       Вызывает AddRelevantStaticLightGUIDs(QuantizedLightmapData, Landscapes.Elements[LandscapeIndex].WorldBounds)
2881       Объявляет — TMap<ULightComponent*, FShadowMapData2D*> ShadowMaps;
2883       Объявляет — auto TransencodeShadowMap = [&Lightmap, &ShadowMaps]( FLocalLightBuildInfo& LightBuildInfo, FLocalLightRenderState& Light ) { check(Light.bStationary && Light.bCastShadow); check(Light.ShadowMapChannel != INDEX_NONE); FQuantizedShadowSignedDistanceFieldData2D* ShadowMap = new FQuantizedShadowSignedDistanceFieldData2D(Lightmap.GetSize().X, Lightmap.GetSize().Y); int32 SrcRowPitchInPixels = GPreviewLightmapVirtualTileSize; int32 DstRowPitchInPixels = Lightmap.GetSize().X; CopyRectTiled( FIntPoint(0, 0), FIntRect(FIntPoint(0, 0), Lightmap.GetSize()), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &ShadowMap, &Light](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { ShadowMap->GetData()[DstLinearIndex] = ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], Light.ShadowMapChannel); }); ShadowMaps.Add(LightBuildInfo.GetComponentUObject(), ShadowMap); };
2910       Перебор — for (FDirectionalLightBuildInfo& DirectionalLight : LightScene.DirectionalLights.Elements)
2912         Если (!DirectionalLight.CastsStationaryShadow())
2914           Переходит к следующей итерации — continue;
2917         Объявляет — int32 ElementId = &DirectionalLight - LightScene.DirectionalLights.Elements.GetData();
2918         Вызывает TransencodeShadowMap(DirectionalLight, RenderState.LightSceneRenderState.DirectionalLights.Elements[ElementId])
2921       Перебор — for (FPointLightRenderStateRef& PointLight : Lightmap.RelevantPointLights)
2923         Объявляет — int32 ElementId = PointLight.GetElementIdChecked();
2924         Вызывает TransencodeShadowMap(LightScene.PointLights.Elements[ElementId], PointLight)
2927       Перебор — for (FSpotLightRenderStateRef& SpotLight : Lightmap.RelevantSpotLights)
2929         Объявляет — int32 ElementId = SpotLight.GetElementIdChecked();
2930         Вызывает TransencodeShadowMap(LightScene.SpotLights.Elements[ElementId], SpotLight)
2933       Перебор — for (FRectLightRenderStateRef& RectLight : Lightmap.RelevantRectLights)
2935         Объявляет — int32 ElementId = RectLight.GetElementIdChecked();
2936         Вызывает TransencodeShadowMap(LightScene.RectLights.Elements[ElementId], RectLight)
2941       Объявляет — ULandscapeComponent* LandscapeComponent = Landscapes.Elements[LandscapeIndex].ComponentUObject;
2942       Объявляет — ELightMapPaddingType PaddingType = LMPT_NoPadding;
2943       Объявляет — const bool bHasNonZeroData = QuantizedLightmapData->HasNonZeroData() || (bUseVirtualTextures && ShadowMaps.Num() > 0);
2945       Объявляет — ULevel* StorageLevel = LightingScenario ? LightingScenario : LandscapeComponent->GetOwner()->GetLevel();
2946       Объявляет — UMapBuildDataRegistry* Registry = StorageLevel->GetOrCreateMapBuildData();
2947       Объявляет — FMeshMapBuildData& MeshBuildData = Registry->AllocateMeshBuildData(LandscapeComponent->MapBuildDataId, true);
2949       Объявляет — const bool bNeedsLightMap = true;
2950       Если (bNeedsLightMap)
2953         Объявляет — TMap<ULightComponent*, FShadowMapData2D*> EmptyShadowMapData;
2954         Записывает в MeshBuildData.LightMap значение FLightMap2D::AllocateLightMap( Registry, QuantizedLightmapData, bUseVirtualTextures ? ShadowMaps : EmptyShadowMapData, LandscapeComponent->Bounds, PaddingType, LMF_Streamed )
2963       Иначе
2965         Записывает в MeshBuildData.LightMap значение NULL
2966         Операция — delete QuantizedLightmapData
2969       Если (ShadowMaps.Num() > 0 && !bUseVirtualTextures)
2971         Записывает в MeshBuildData.ShadowMap значение FShadowMap2D::AllocateShadowMap( Registry, ShadowMaps, LandscapeComponent->Bounds, PaddingType, SMF_Streamed )
2979       Иначе
2981         Записывает в MeshBuildData.ShadowMap значение NULL
2984       Если (ALandscapeProxy* Proxy = Cast<ALandscapeProxy>(LandscapeComponent->GetOuter()))
2986         Объявляет — TSet<ULandscapeComponent*> Components;
2987         Вызывает Components.Add(LandscapeComponent)
2988         Вызывает Proxy->FlushGrassComponents(&Components, false)
2992       Вызывает FTileDataLayer::Evict()
2999 Записывает в GCompressLightmaps значение Settings->bCompressLightmaps
3002 Объявляет — FStaticLightingBuildContext LightingContext (World, LightingScenario);
3004 Вызывает FLightMap2D::EncodeTextures(&LightingContext, true, true)
3005 Вызывает FShadowMap2D::EncodeTextures(&LightingContext, true, true)
3007 Вызывает SlowTask.EnterProgressFrame(1, LOCTEXT("ApplyingNewLighting", "Applying new lighting"))
3009 Цикл — for (int32 LevelIndex = 0; LevelIndex < World->GetNumLevels(); LevelIndex++)
3011   Объявляет — bool bMarkLevelDirty = false;
3012   Объявляет — ULevel* Level = World->GetLevel(LevelIndex);
3014   Если (Level)
3016     Если (Level->bIsVisible && (!Level->bIsLightingScenario || Level == LightingScenario))
3018       Объявляет — ULevel* StorageLevel = LightingScenario ? LightingScenario : Level;
3019       Объявляет — UMapBuildDataRegistry* Registry = StorageLevel->GetOrCreateMapBuildData();
3021       Вызывает Registry->SetupLightmapResourceClusters()
3023       Вызывает Level->InitializeRenderingResources()
3030 Если (GCurrentLevelEditingViewportClient)
3032   Вызывает GCurrentLevelEditingViewportClient->SetRealtime(true)
```

<a id="sym-246107"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71402

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 1965 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1965–1975

```
1965 Захват лямбды — [&SubLevelData]
1966 Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::GPU0())
1967 Вызывает ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.IndirectionTexture, SubLevelData.IndirectionTextureDimensions)
1968 Вызывает ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.BrickData.AmbientVector, SubLevelData.BrickDataDimensions)
1969 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(SubLevelData.BrickData.SHCoefficients); i++)
1971   Вызывает ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.BrickData.SHCoefficients[i], SubLevelData.BrickDataDimensions)
1973 Вызывает ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.BrickData.DirectionalLightShadowing, SubLevelData.BrickDataDimensions)
1974 Вызывает ReadbackVolumetricLightmapDataLayerFromGPU(RHICmdList, SubLevelData.BrickData.SkyBentNormal, SubLevelData.BrickDataDimensions)
```

<a id="sym-246108"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71502

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2132 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71502(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2132–2135

```
2131 Захват лямбды — [&Lightmap, &IncidentLighting, &LuminanceSH]
2133 Записывает в IncidentLighting[DstLinearIndex] значение Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[0]->Data[SrcLinearIndex]
2134 Записывает в LuminanceSH[DstLinearIndex] значение Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[1]->Data[SrcLinearIndex]
```

<a id="sym-246109"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71602

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2147 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71602(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2147–2154

```
2146 Захват лямбды — [&Lightmap, &SkyBentNormal]
2148 Объявляет — FLinearColor SkyOcclusion = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[3]->Data[SrcLinearIndex];
2151 Объявляет — float Length = SkyOcclusion.A * SkyOcclusion.A;
2152 Объявляет — FVector3f UnpackedBentNormalVector = FVector3f(SkyOcclusion) * 2.0f - 1.0f;
2153 Записывает в SkyBentNormal[DstLinearIndex] значение UnpackedBentNormalVector * Length
```

<a id="sym-246110"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71702

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2268 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71702( FLocalLightBuildInfo& LightBuildInfo, FLocalLightRenderState& Light )
```

Лямбда AST · строки 2268–2287

```
2264 Захват лямбды — [&Lightmap, &ShadowMaps]
2269 Вызывает check(Light.bStationary && Light.bCastShadow)
2270 Вызывает check(Light.ShadowMapChannel != INDEX_NONE)
2271 Объявляет — FQuantizedShadowSignedDistanceFieldData2D* ShadowMap = new FQuantizedShadowSignedDistanceFieldData2D(Lightmap.GetSize().X, Lightmap.GetSize().Y);
2273 Объявляет — int32 SrcRowPitchInPixels = GPreviewLightmapVirtualTileSize;
2274 Объявляет — int32 DstRowPitchInPixels = Lightmap.GetSize().X;
2276 Вызывает CopyRectTiled( FIntPoint(0, 0), FIntRect(FIntPoint(0, 0), Lightmap.GetSize()), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &ShadowMap, &Light](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { ShadowMap->GetData()[DstLinearIndex] = ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], Light.ShadowMapChannel); })
2286 Вызывает ShadowMaps.Add(LightBuildInfo.GetComponentUObject(), ShadowMap)
```

<a id="sym-246111"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71702::__anona7f016e71802

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2282 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71702::__anona7f016e71802(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2282–2284

```
2281 Захват лямбды — [&Lightmap, &ShadowMap, &Light]
2283 Записывает в ShadowMap->GetData()[DstLinearIndex] значение ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], Light.ShadowMapChannel)
```

<a id="sym-246112"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71902

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2480 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71902(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2480–2483

```
2479 Захват лямбды — [&Lightmap, &IncidentLighting, &LuminanceSH]
2481 Записывает в IncidentLighting[DstLinearIndex] значение Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[0]->Data[SrcLinearIndex]
2482 Записывает в LuminanceSH[DstLinearIndex] значение Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[1]->Data[SrcLinearIndex]
```

<a id="sym-246113"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71a02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2495 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71a02(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2495–2502

```
2494 Захват лямбды — [&Lightmap, &SkyBentNormal]
2496 Объявляет — FLinearColor SkyOcclusion = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[3]->Data[SrcLinearIndex];
2499 Объявляет — float Length = SkyOcclusion.A * SkyOcclusion.A;
2500 Объявляет — FVector3f UnpackedBentNormalVector = FVector3f(SkyOcclusion) * 2.0f - 1.0f;
2501 Записывает в SkyBentNormal[DstLinearIndex] значение UnpackedBentNormalVector * Length
```

<a id="sym-246114"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71b02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2586 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71b02(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2586–2588

```
2585 Захват лямбды — [&Lightmap, &ShadowMap, &DirectionalLight]
2587 Записывает в ShadowMap->GetData()[DstLinearIndex] значение ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], DirectionalLight.ShadowMapChannel)
```

<a id="sym-246115"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71c02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2611 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71c02(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2611–2613

```
2610 Захват лямбды — [&Lightmap, &ShadowMap, &PointLight]
2612 Записывает в ShadowMap->GetData()[DstLinearIndex] значение ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], PointLight->ShadowMapChannel)
```

<a id="sym-246116"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71d02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2636 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71d02(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2636–2638

```
2635 Захват лямбды — [&Lightmap, &ShadowMap, &SpotLight]
2637 Записывает в ShadowMap->GetData()[DstLinearIndex] значение ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], SpotLight->ShadowMapChannel)
```

<a id="sym-246117"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71e02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2661 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71e02(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2661–2663

```
2660 Захват лямбды — [&Lightmap, &ShadowMap, &RectLight]
2662 Записывает в ShadowMap->GetData()[DstLinearIndex] значение ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], RectLight->ShadowMapChannel)
```

<a id="sym-246118"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71f02

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2799 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e71f02(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2799–2802

```
2798 Захват лямбды — [&Lightmap, &IncidentLighting, &LuminanceSH]
2800 Записывает в IncidentLighting[DstLinearIndex] значение Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[0]->Data[SrcLinearIndex]
2801 Записывает в LuminanceSH[DstLinearIndex] значение Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[1]->Data[SrcLinearIndex]
```

<a id="sym-246119"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e72002

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2814 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e72002(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2814–2821

```
2813 Захват лямбды — [&Lightmap, &SkyBentNormal]
2815 Объявляет — FLinearColor SkyOcclusion = Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[3]->Data[SrcLinearIndex];
2818 Объявляет — float Length = SkyOcclusion.A * SkyOcclusion.A;
2819 Объявляет — FVector3f UnpackedBentNormalVector = FVector3f(SkyOcclusion) * 2.0f - 1.0f;
2820 Записывает в SkyBentNormal[DstLinearIndex] значение UnpackedBentNormalVector * Length
```

<a id="sym-246120"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e72102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2887 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e72102( FLocalLightBuildInfo& LightBuildInfo, FLocalLightRenderState& Light )
```

Лямбда AST · строки 2887–2906

```
2883 Захват лямбды — [&Lightmap, &ShadowMaps]
2888 Вызывает check(Light.bStationary && Light.bCastShadow)
2889 Вызывает check(Light.ShadowMapChannel != INDEX_NONE)
2890 Объявляет — FQuantizedShadowSignedDistanceFieldData2D* ShadowMap = new FQuantizedShadowSignedDistanceFieldData2D(Lightmap.GetSize().X, Lightmap.GetSize().Y);
2892 Объявляет — int32 SrcRowPitchInPixels = GPreviewLightmapVirtualTileSize;
2893 Объявляет — int32 DstRowPitchInPixels = Lightmap.GetSize().X;
2895 Вызывает CopyRectTiled( FIntPoint(0, 0), FIntRect(FIntPoint(0, 0), Lightmap.GetSize()), SrcRowPitchInPixels, DstRowPitchInPixels, [&Lightmap, &ShadowMap, &Light](int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex) mutable { ShadowMap->GetData()[DstLinearIndex] = ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], Light.ShadowMapChannel); })
2905 Вызывает ShadowMaps.Add(LightBuildInfo.GetComponentUObject(), ShadowMap)
```

<a id="sym-246121"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e72102::__anona7f016e72202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 2901 · function

```
GPULightmass::FScene::ApplyFinishedLightmapsToWorld::__anona7f016e72102::__anona7f016e72202(int32 DstLinearIndex, FIntPoint SrcTilePosition, int32 SrcLinearIndex)
```

Лямбда AST · строки 2901–2903

```
2900 Захват лямбды — [&Lightmap, &ShadowMap, &Light]
2902 Записывает в ShadowMap->GetData()[DstLinearIndex] значение ConvertToShadowSample(Lightmap.TileStorage[FTileVirtualCoordinates(SrcTilePosition, 0)].CPUTextureData[2]->Data[SrcLinearIndex], Light.ShadowMapChannel)
```

<a id="sym-246122"></a>

## GPULightmass::FScene::RemoveAllComponents

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.cpp, строка 3036 · function

```
void GPULightmass::FScene::RemoveAllComponents()
```

AST · строки 3036–3088

```
3038 Объявляет — TArray<UStaticMeshComponent*> RegisteredStaticMeshComponents;
3039 Объявляет — TArray<UInstancedStaticMeshComponent*> RegisteredInstancedStaticMeshComponents;
3040 Объявляет — TArray<ULandscapeComponent*> RegisteredLandscapeComponents;
3041 Вызывает RegisteredStaticMeshComponentUObjects.GetKeys(RegisteredStaticMeshComponents)
3042 Вызывает RegisteredInstancedStaticMeshComponentUObjects.GetKeys(RegisteredInstancedStaticMeshComponents)
3043 Вызывает RegisteredLandscapeComponentUObjects.GetKeys(RegisteredLandscapeComponents)
3045 Перебор — for (auto Component : RegisteredStaticMeshComponents)
3047   Вызывает RemoveGeometryInstanceFromComponent(Component)
3049 Перебор — for (auto Component : RegisteredInstancedStaticMeshComponents)
3051   Вызывает RemoveGeometryInstanceFromComponent(Component)
3053 Перебор — for (auto Component : RegisteredLandscapeComponents)
3055   Вызывает RemoveGeometryInstanceFromComponent(Component)
3058 Объявляет — TArray<UDirectionalLightComponent*> RegisteredDirectionalLightComponents;
3059 Объявляет — TArray<UPointLightComponent*> RegisteredPointLightComponents;
3060 Объявляет — TArray<USpotLightComponent*> RegisteredSpotLightComponents;
3061 Объявляет — TArray<URectLightComponent*> RegisteredRectLightComponents;
3062 Вызывает LightScene.RegisteredDirectionalLightComponentUObjects.GetKeys(RegisteredDirectionalLightComponents)
3063 Вызывает LightScene.RegisteredPointLightComponentUObjects.GetKeys(RegisteredPointLightComponents)
3064 Вызывает LightScene.RegisteredSpotLightComponentUObjects.GetKeys(RegisteredSpotLightComponents)
3065 Вызывает LightScene.RegisteredRectLightComponentUObjects.GetKeys(RegisteredRectLightComponents)
3067 Перебор — for (auto Light : RegisteredDirectionalLightComponents)
3069   Вызывает RemoveLight(Light)
3071 Перебор — for (auto Light : RegisteredPointLightComponents)
3073   Вызывает RemoveLight(Light)
3075 Перебор — for (auto Light : RegisteredSpotLightComponents)
3077   Вызывает RemoveLight(Light)
3079 Перебор — for (auto Light : RegisteredRectLightComponents)
3081   Вызывает RemoveLight(Light)
3084 Если (LightScene.SkyLight.IsSet())
3086   Вызывает RemoveLight(LightScene.SkyLight->ComponentUObject)
```

<a id="sym-246123"></a>

## GPULightmass::FFullyCachedRayTracingMeshCommandContext::FFullyCachedRayTracingMeshCommandContext

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 28 · function

```
GPULightmass::FFullyCachedRayTracingMeshCommandContext::FFullyCachedRayTracingMeshCommandContext(TChunkedArray<FRayTracingMeshCommand> & CommandStorage,TArray<FRayTracingShaderBindingData> & InDirtyShaderBindingsStorage,const FRHIRayTracingGeometry * InRayTracingGeometry,uint32 InGeometrySegmentIndex,bool bInDynamicRayTracingGeometry,FRayTracingSBTAllocation * InSBTAllocation)
```

AST · строки 28–41

```
36 Инициализирует — : CommandStorage(CommandStorage) , DirtyShaderBindingsStorage(InDirtyShaderBindingsStorage) , RayTracingGeometry(InRayTracingGeometry) , GeometrySegmentIndex(InGeometrySegmentIndex) , bDynamicRayTracingGeometry(bInDynamicRayTracingGeometry) , SBTAllocation(InSBTAllocation)
41 Пустое тело функции.
```

<a id="sym-246124"></a>

## GPULightmass::FFullyCachedRayTracingMeshCommandContext::AddCommand

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 43 · function

```
FRayTracingMeshCommand & GPULightmass::FFullyCachedRayTracingMeshCommandContext::AddCommand(const FRayTracingMeshCommand & Initializer)
```

Границы Ctags · строки 43–49

```
45 Объявляет — const int32 Index = CommandStorage.AddElement(Initializer);
46 Объявляет — FRayTracingMeshCommand& NewCommand = CommandStorage[Index];
47 Записывает в NewCommand.GeometrySegmentIndex значение GeometrySegmentIndex
48 Возвращает NewCommand
```

<a id="sym-246125"></a>

## GPULightmass::FFullyCachedRayTracingMeshCommandContext::FinalizeCommand

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 51 · function

```
void GPULightmass::FFullyCachedRayTracingMeshCommandContext::FinalizeCommand(FRayTracingMeshCommand & RayTracingMeshCommand)
```

AST · строки 51–59

```
53 Вызывает check(GeometrySegmentIndex == RayTracingMeshCommand.GeometrySegmentIndex)
54 Объявляет — bool bHidden = false;
55 Объявляет — const uint32 RecordIndex = SBTAllocation->GetRecordIndex(ERayTracingShaderBindingLayer::Base, RayTracingMeshCommand.GeometrySegmentIndex);
56 Объявляет — FRayTracingShaderBindingData DirtyShaderBinding(&RayTracingMeshCommand, RayTracingGeometry, bDynamicRayTracingGeometry, RecordIndex, ERayTracingLocalShaderBindingType::Transient, bHidden);
57 Вызывает DirtyShaderBindingsStorage.Add(DirtyShaderBinding)
58 Вызывает check(DirtyShaderBinding.RayTracingMeshCommand)
```

<a id="sym-246126"></a>

## GPULightmass::FCachedRayTracingSceneData::~FCachedRayTracingSceneData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 73 · prototype

```
GPULightmass::FCachedRayTracingSceneData::~FCachedRayTracingSceneData()
```

[Разбор связанной реализации](symbols-0246.md#sym-245739)

<a id="sym-246127"></a>

## GPULightmass::FCachedRayTracingSceneData::SetupViewAndSceneUniformBufferFromSceneRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 98 · prototype

```
void GPULightmass::FCachedRayTracingSceneData::SetupViewAndSceneUniformBufferFromSceneRenderState(FRDGBuilder & GraphBuilder,class FSceneRenderState & Scene,FSceneUniformBuffer & SceneUniforms)
```

[Разбор связанной реализации](symbols-0246.md#sym-245734)

<a id="sym-246128"></a>

## GPULightmass::FCachedRayTracingSceneData::SetupFromSceneRenderState

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 99 · prototype

```
void GPULightmass::FCachedRayTracingSceneData::SetupFromSceneRenderState(class FSceneRenderState & Scene)
```

[Разбор связанной реализации](symbols-0246.md#sym-245737)

<a id="sym-246129"></a>

## GPULightmass::FCachedRayTracingSceneData::RestoreCachedBuffers

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 100 · prototype

```
void GPULightmass::FCachedRayTracingSceneData::RestoreCachedBuffers(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniforms)
```

[Разбор связанной реализации](symbols-0246.md#sym-245738)

<a id="sym-246130"></a>

## GPULightmass::FSceneRenderState::RenderThreadInit

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 108 · prototype

```
void GPULightmass::FSceneRenderState::RenderThreadInit(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-0247.md#sym-246047)

<a id="sym-246131"></a>

## GPULightmass::FSceneRenderState::BackgroundTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 109 · prototype

```
void GPULightmass::FSceneRenderState::BackgroundTick(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0247.md#sym-246099)

<a id="sym-246132"></a>

## GPULightmass::FSceneRenderState::GetPrimitiveIdForGPUScene

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 140 · prototype

```
int32 GPULightmass::FSceneRenderState::GetPrimitiveIdForGPUScene(const FGeometryInstanceRenderStateRef & GeometryInstanceRef) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245733)

<a id="sym-246133"></a>

## GPULightmass::FSceneRenderState::SetupRayTracingScene

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 142 · prototype

```
bool GPULightmass::FSceneRenderState::SetupRayTracingScene(FRDGBuilder & GraphBuilder,FSceneUniformBuffer & SceneUniforms,int32 LODIndex=INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-246134"></a>

## GPULightmass::FSceneRenderState::DestroyRayTracingScene

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 143 · prototype

```
void GPULightmass::FSceneRenderState::DestroyRayTracingScene()
```

[Разбор связанной реализации](symbols-0246.md#sym-245746)

<a id="sym-246135"></a>

## GPULightmass::FSceneRenderState::CalculateDistributionPrefixSumForAllLightmaps

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 145 · prototype

```
void GPULightmass::FSceneRenderState::CalculateDistributionPrefixSumForAllLightmaps()
```

[Разбор связанной реализации](symbols-0246.md#sym-245747)

<a id="sym-246136"></a>

## GPULightmass::FSceneRenderState::BuildMortonSortedLightmapRefList

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 148 · prototype

```
void GPULightmass::FSceneRenderState::BuildMortonSortedLightmapRefList()
```

[Разбор связанной реализации](symbols-0246.md#sym-245778)

<a id="sym-246137"></a>

## GPULightmass::FGeometryRange::FGeometryRange

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 158 · function

```
GPULightmass::FGeometryRange::FGeometryRange(FScene & Scene)
```

AST · строки 158–158

```
158 Инициализирует — : Scene(Scene)
158 Пустое тело функции.
```

<a id="sym-246138"></a>

## GPULightmass::FGeometryRange::begin

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 160 · prototype

```
FGeometryIterator GPULightmass::FGeometryRange::begin()
```

[Разбор связанной реализации](symbols-0247.md#sym-246052)

<a id="sym-246139"></a>

## GPULightmass::FGeometryRange::end

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 161 · prototype

```
FGeometryIterator GPULightmass::FGeometryRange::end()
```

[Разбор связанной реализации](symbols-0247.md#sym-246053)

<a id="sym-246140"></a>

## GPULightmass::FScene::FScene

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 170 · prototype

```
GPULightmass::FScene::FScene(FGPULightmass * InGPULightmass)
```

[Разбор связанной реализации](symbols-0247.md#sym-246045)

<a id="sym-246141"></a>

## GPULightmass::FScene::GetComponentLightmapData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 175 · prototype

```
const FMeshMapBuildData * GPULightmass::FScene::GetComponentLightmapData(const UPrimitiveComponent * InComponent,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0247.md#sym-246048)

<a id="sym-246142"></a>

## GPULightmass::FScene::GetComponentLightmapData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 176 · prototype

```
const FLightComponentMapBuildData * GPULightmass::FScene::GetComponentLightmapData(const ULightComponent * InComponent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246049)

<a id="sym-246143"></a>

## GPULightmass::FScene::AddGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 178 · prototype

```
void GPULightmass::FScene::AddGeometryInstanceFromComponent(UStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246084)

<a id="sym-246144"></a>

## GPULightmass::FScene::RemoveGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 179 · prototype

```
void GPULightmass::FScene::RemoveGeometryInstanceFromComponent(UStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246086)

<a id="sym-246145"></a>

## GPULightmass::FScene::AddGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 181 · prototype

```
void GPULightmass::FScene::AddGeometryInstanceFromComponent(UInstancedStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246088)

<a id="sym-246146"></a>

## GPULightmass::FScene::RemoveGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 182 · prototype

```
void GPULightmass::FScene::RemoveGeometryInstanceFromComponent(UInstancedStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246090)

<a id="sym-246147"></a>

## GPULightmass::FScene::AddGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 184 · prototype

```
void GPULightmass::FScene::AddGeometryInstanceFromComponent(ULandscapeComponent * InComponent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246092)

<a id="sym-246148"></a>

## GPULightmass::FScene::RemoveGeometryInstanceFromComponent

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 185 · prototype

```
void GPULightmass::FScene::RemoveGeometryInstanceFromComponent(ULandscapeComponent * InComponent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246094)

<a id="sym-246149"></a>

## GPULightmass::FScene::AddLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 187 · prototype

```
void GPULightmass::FScene::AddLight(USkyLightComponent * SkyLight)
```

[Разбор связанной реализации](symbols-0247.md#sym-246077)

<a id="sym-246150"></a>

## GPULightmass::FScene::RemoveLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 188 · prototype

```
void GPULightmass::FScene::RemoveLight(USkyLightComponent * SkyLight)
```

[Разбор связанной реализации](symbols-0247.md#sym-246079)

<a id="sym-246151"></a>

## GPULightmass::FScene::AddLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 191 · prototype

```
void GPULightmass::FScene::AddLight(LightComponentType * Light)
```

[Разбор связанной реализации](symbols-0247.md#sym-246068)

<a id="sym-246152"></a>

## GPULightmass::FScene::RemoveLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 194 · prototype

```
void GPULightmass::FScene::RemoveLight(LightComponentType * Light)
```

[Разбор связанной реализации](symbols-0247.md#sym-246072)

<a id="sym-246153"></a>

## GPULightmass::FScene::HasLight

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 197 · prototype

```
bool GPULightmass::FScene::HasLight(LightComponentType * Light)
```

[Разбор связанной реализации](symbols-0247.md#sym-246076)

<a id="sym-246154"></a>

## GPULightmass::FScene::GatherImportanceVolumes

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 199 · prototype

```
void GPULightmass::FScene::GatherImportanceVolumes()
```

[Разбор связанной реализации](symbols-0247.md#sym-246050)

<a id="sym-246155"></a>

## GPULightmass::FScene::OnSkyAtmosphereModified

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 200 · prototype

```
void GPULightmass::FScene::OnSkyAtmosphereModified()
```

[Разбор связанной реализации](symbols-0247.md#sym-246081)

<a id="sym-246156"></a>

## GPULightmass::FScene::ConditionalTriggerSkyLightRecapture

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 201 · prototype

```
void GPULightmass::FScene::ConditionalTriggerSkyLightRecapture()
```

[Разбор связанной реализации](symbols-0247.md#sym-246082)

<a id="sym-246157"></a>

## GPULightmass::FScene::BackgroundTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 203 · prototype

```
void GPULightmass::FScene::BackgroundTick()
```

[Разбор связанной реализации](symbols-0247.md#sym-246096)

<a id="sym-246158"></a>

## GPULightmass::FScene::AddRelevantStaticLightGUIDs

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 204 · prototype

```
void GPULightmass::FScene::AddRelevantStaticLightGUIDs(FQuantizedLightmapData * QuantizedLightmapData,const FBoxSphereBounds & WorldBounds)
```

[Разбор связанной реализации](symbols-0247.md#sym-246105)

<a id="sym-246159"></a>

## GPULightmass::FScene::ApplyFinishedLightmapsToWorld

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 205 · prototype

```
void GPULightmass::FScene::ApplyFinishedLightmapsToWorld()
```

[Разбор связанной реализации](symbols-0247.md#sym-246106)

<a id="sym-246160"></a>

## GPULightmass::FScene::RemoveAllComponents

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/Scene.h, строка 206 · prototype

```
void GPULightmass::FScene::RemoveAllComponents()
```

[Разбор связанной реализации](symbols-0247.md#sym-246122)

<a id="sym-246161"></a>

## GPULightmass::FStaticMeshInstance::FStaticMeshInstance

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.cpp, строка 12 · function

```
GPULightmass::FStaticMeshInstance::FStaticMeshInstance(UStaticMeshComponent * ComponentUObject)
```

AST · строки 12–16

```
13 Инициализирует — : ComponentUObject(ComponentUObject)
14 Пустое тело функции.
```

<a id="sym-246162"></a>

## GPULightmass::FStaticMeshInstance::GetMeshMapBuildDataForLODIndex

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.cpp, строка 18 · function

```
const FMeshMapBuildData * GPULightmass::FStaticMeshInstance::GetMeshMapBuildDataForLODIndex(int32 LODIndex)
```

AST · строки 18–32

```
20 Если (bLODsShareStaticLighting)
22   Цикл — for (int32 Index = 0; Index < LODLightmaps.Num(); Index++)
24     Если (LODLightmaps[Index].IsValid())
26       Возвращает LODLightmaps[Index]->MeshMapBuildData.Get()
31 Возвращает LODLightmaps[LODIndex].IsValid() ? LODLightmaps[LODIndex]->MeshMapBuildData.Get() : nullptr
```

<a id="sym-246163"></a>

## GPULightmass::FStaticMeshInstance::AllocateLightmaps

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.cpp, строка 34 · function

```
void GPULightmass::FStaticMeshInstance::AllocateLightmaps(TEntityArray<FLightmap> & LightmapContainer)
```

AST · строки 34–82

```
36 Цикл — for (int32 LODIndex = 0; LODIndex < ComponentUObject->GetStaticMesh()->GetRenderData()->LODResources.Num(); LODIndex++)
38   Объявляет — FStaticMeshLODResources& LODModel = ComponentUObject->GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
40   Объявляет — int32 BaseLightMapWidth;
41   Объявляет — int32 BaseLightMapHeight;
42   Вызывает ComponentUObject->GetLightMapResolution(BaseLightMapWidth, BaseLightMapHeight)
44   Объявляет — bool bValidTextureMap = false;
45   Если (BaseLightMapWidth > 0 && BaseLightMapHeight > 0 && ComponentUObject->GetStaticMesh()->GetLightMapCoordinateIndex() >= 0 && (uint32)ComponentUObject->GetStaticMesh()->GetLightMapCoordinateIndex() < LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords())
50     Записывает в bValidTextureMap значение true
53   Если (bValidTextureMap && (!bLODsShareStaticLighting ? LODIndex >= ClampedMinLOD : LODIndex == ClampedMinLOD) && ComponentUObject->GetLightmapType() != ELightmapType::ForceVolumetric)
56     Объявляет — const int32 LightMapWidth = LODIndex > 0 ? FMath::Max(BaseLightMapWidth / (2 << (LODIndex - 1)), 32) : BaseLightMapWidth;
57     Объявляет — const int32 LightMapHeight = LODIndex > 0 ? FMath::Max(BaseLightMapHeight / (2 << (LODIndex - 1)), 32) : BaseLightMapHeight;
59     Объявляет — FString LightmapName;
60     Если (ComponentUObject->GetStaticMesh()->GetRenderData()->LODResources.Num() > 1)
62       Записывает в LightmapName значение FString::Printf( TEXT("Lightmap_%s:LOD%d"), *(ComponentUObject->GetOwner() ? ComponentUObject->GetOwner()->GetActorLabel() : FString()), LODIndex)
67     Иначе
69       Записывает в LightmapName значение FString::Printf( TEXT("Lightmap_%s"), *(ComponentUObject->GetOwner() ? ComponentUObject->GetOwner()->GetActorLabel() : FString()))
75     Вызывает LODLightmaps.Add(LightmapContainer.Emplace(LightmapName, FIntPoint(LightMapWidth, LightMapHeight)))
77   Иначе
79     Вызывает LODLightmaps.Add(LightmapContainer.CreateNullRef())
```

<a id="sym-246164"></a>

## GPULightmass::FStaticMeshInstanceRenderState::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.cpp, строка 84 · function

```
TArray<FMeshBatch> GPULightmass::FStaticMeshInstanceRenderState::GetMeshBatchesForGBufferRendering(int32 LODIndex)
```

AST · строки 84–143

```
86 Записывает в LODIndex значение FMath::Max(LODIndex, ClampedMinLOD)
88 Объявляет — TArray<FMeshBatch> MeshBatches;
91 Объявляет — FStaticMeshLODResources& LODModel = RenderData->LODResources[LODIndex];
92 Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
94   Объявляет — const FStaticMeshSection& Section = LODModel.Sections[SectionIndex];
95   Если (Section.NumTriangles == 0)
97     Переходит к следующей итерации — continue;
100   Объявляет — FMeshBatch MeshBatch;
102   Записывает в MeshBatch.VertexFactory значение &RenderData->LODVertexFactories[LODIndex].VertexFactory
104   Объявляет — FMeshBatchElement& MeshBatchElement = MeshBatch.Elements[0];
105   Если (LODOverrideColorVertexBuffers[LODIndex] != nullptr)
107     Записывает в MeshBatch.VertexFactory значение &RenderData->LODVertexFactories[LODIndex].VertexFactoryOverrideColorVertexBuffer
109     Записывает в MeshBatchElement.VertexFactoryUserData значение LODOverrideColorVFUniformBuffers[LODIndex].GetReference()
110     Записывает в MeshBatchElement.UserData значение LODOverrideColorVertexBuffers[LODIndex]
111     Записывает в MeshBatchElement.bUserDataIsColorVertexBuffer значение true
113   Иначе
115     Записывает в MeshBatch.VertexFactory значение &RenderData->LODVertexFactories[LODIndex].VertexFactory
117     Записывает в MeshBatchElement.VertexFactoryUserData значение ((FLocalVertexFactory*)MeshBatch.VertexFactory)->GetUniformBuffer()
120   Записывает в MeshBatchElement.IndexBuffer значение &LODModel.IndexBuffer
121   Записывает в MeshBatchElement.FirstIndex значение Section.FirstIndex
122   Записывает в MeshBatchElement.NumPrimitives значение Section.NumTriangles
123   Записывает в MeshBatchElement.MinVertexIndex значение Section.MinVertexIndex
124   Записывает в MeshBatchElement.MaxVertexIndex значение Section.MaxVertexIndex
125   Записывает в MeshBatchElement.PrimitiveIdMode значение PrimID_DynamicPrimitiveShaderData
127   Записывает в MeshBatch.LODIndex значение LODIndex
128   Записывает в MeshBatch.SegmentIndex значение SectionIndex
129   Записывает в MeshBatch.CastShadow значение bCastShadow && Section.bCastShadow
131   Если (MeshBatchElement.NumPrimitives > 0)
133     Если (ComponentUObject->GetMaterial(Section.MaterialIndex) != nullptr)
135       Записывает в MeshBatch.MaterialRenderProxy значение ComponentUObject->GetMaterial(Section.MaterialIndex)->GetRenderProxy()
137       Вызывает MeshBatches.Add(MeshBatch)
142 Возвращает MeshBatches
```

<a id="sym-246165"></a>

## GPULightmass::TGeometryInstanceRenderStateCollection::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.cpp, строка 146 · function

```
TArray<FMeshBatch> GPULightmass::TGeometryInstanceRenderStateCollection::GetMeshBatchesForGBufferRendering(const FGeometryInstanceRenderStateRef & GeometryInstanceRef,FTileVirtualCoordinates CoordsForCulling)
```

AST · строки 146–151

```
148 Объявляет — FStaticMeshInstanceRenderState& Instance = ResolveGeometryInstanceRef(GeometryInstanceRef);
150 Возвращает Instance.GetMeshBatchesForGBufferRendering(GeometryInstanceRef.LODIndex)
```

<a id="sym-246166"></a>

## GPULightmass::FStaticMeshInstanceRenderState::GetMeshBatchesForGBufferRendering

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.h, строка 22 · prototype

```
TArray<FMeshBatch> GPULightmass::FStaticMeshInstanceRenderState::GetMeshBatchesForGBufferRendering(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0247.md#sym-246164)

<a id="sym-246167"></a>

## GPULightmass::FStaticMeshInstance::FStaticMeshInstance

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.h, строка 32 · prototype

```
GPULightmass::FStaticMeshInstance::FStaticMeshInstance(UStaticMeshComponent * ComponentUObject)
```

[Разбор связанной реализации](symbols-0247.md#sym-246161)

<a id="sym-246168"></a>

## GPULightmass::FStaticMeshInstance::GetMeshMapBuildDataForLODIndex

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.h, строка 34 · prototype

```
const class FMeshMapBuildData * GPULightmass::FStaticMeshInstance::GetMeshMapBuildDataForLODIndex(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0247.md#sym-246162)

<a id="sym-246169"></a>

## GPULightmass::FStaticMeshInstance::AllocateLightmaps

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.h, строка 36 · prototype

```
void GPULightmass::FStaticMeshInstance::AllocateLightmaps(TEntityArray<FLightmap> & LightmapContainer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246163)

<a id="sym-246170"></a>

## GPULightmass::FStaticMeshInstance::GetComponentUObject

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/Scene/StaticMesh.h, строка 40 · function

```
UPrimitiveComponent * GPULightmass::FStaticMeshInstance::GetComponentUObject() const
```

AST · строки 40–40

```
40 Возвращает ComponentUObject
```

<a id="sym-246171"></a>

## InitializeBrickData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 36 · function

```
void InitializeBrickData(FRHICommandListBase & RHICmdList,FIntVector BrickDataDimensions,FVolumetricLightmapBrickData & BrickData,const bool bForAccumulation)
```

AST · строки 36–70

```
38 Записывает в BrickData.AmbientVector.Format значение bForAccumulation ? PF_A32B32G32R32F : PF_FloatR11G11B10
39 Записывает в BrickData.SkyBentNormal.Format значение bForAccumulation ? PF_A32B32G32R32F : PF_R8G8B8A8
40 Записывает в BrickData.DirectionalLightShadowing.Format значение PF_G8
42 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(BrickData.SHCoefficients); i++)
44   Записывает в BrickData.SHCoefficients[i].Format значение bForAccumulation ? PF_A32B32G32R32F : PF_R8G8B8A8
47 Вызывает BrickData.AmbientVector.CreateTargetTexture(RHICmdList, BrickDataDimensions)
48 Вызывает BrickData.AmbientVector.CreateUAV(RHICmdList)
50 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(BrickData.SHCoefficients); i++)
52   Вызывает BrickData.SHCoefficients[i].CreateTargetTexture(RHICmdList, BrickDataDimensions)
53   Вызывает BrickData.SHCoefficients[i].CreateUAV(RHICmdList)
56 Вызывает BrickData.SkyBentNormal.CreateTargetTexture(RHICmdList, BrickDataDimensions)
57 Вызывает BrickData.SkyBentNormal.CreateUAV(RHICmdList)
59 Вызывает BrickData.DirectionalLightShadowing.CreateTargetTexture(RHICmdList, BrickDataDimensions)
60 Вызывает BrickData.DirectionalLightShadowing.CreateUAV(RHICmdList)
62 Объявляет — size_t TotalSize = 0;
63 Обновляет TotalSize операцией += с GPixelFormats[BrickData.AmbientVector.Format].BlockBytes
64 Обновляет TotalSize операцией += с UE_ARRAY_COUNT(BrickData.SHCoefficients) * GPixelFormats[BrickData.SHCoefficients[0].Format].BlockBytes
65 Обновляет TotalSize операцией += с GPixelFormats[BrickData.SkyBentNormal.Format].BlockBytes
66 Обновляет TotalSize операцией += с GPixelFormats[BrickData.DirectionalLightShadowing.Format].BlockBytes
67 Обновляет TotalSize операцией *= с BrickDataDimensions.X * BrickDataDimensions.Y * BrickDataDimensions.Z
69 Вызывает UE_LOGF(LogGPULightmass, Log, "Allocated %.2fMB for volumetric lightmap %ls brick data", TotalSize / 1024.0f / 1024.0f, bForAccumulation ? TEXT("accumulation") : TEXT("display"))
```

<a id="sym-246172"></a>

## ReleaseBrickData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 72 · function

```
void ReleaseBrickData(FVolumetricLightmapBrickData & BrickData)
```

AST · строки 72–89

```
74 Вызывает BrickData.AmbientVector.Texture.SafeRelease()
75 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(BrickData.SHCoefficients); i++)
77   Вызывает BrickData.SHCoefficients[i].Texture.SafeRelease()
79 Вызывает BrickData.SkyBentNormal.Texture.SafeRelease()
80 Вызывает BrickData.DirectionalLightShadowing.Texture.SafeRelease()
82 Вызывает BrickData.AmbientVector.UAV.SafeRelease()
83 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(BrickData.SHCoefficients); i++)
85   Вызывает BrickData.SHCoefficients[i].UAV.SafeRelease()
87 Вызывает BrickData.SkyBentNormal.UAV.SafeRelease()
88 Вызывает BrickData.DirectionalLightShadowing.UAV.SafeRelease()
```

<a id="sym-246173"></a>

## GPULightmass::FVolumetricLightmapRenderer::FVolumetricLightmapRenderer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 97 · function

```
GPULightmass::FVolumetricLightmapRenderer::FVolumetricLightmapRenderer(FSceneRenderState * Scene)
```

AST · строки 97–108

```
98 Инициализирует — : Scene(Scene)
100 Записывает в VolumetricLightmap.Data значение &VolumetricLightmapData
102 Записывает в NumTotalPassesToRender значение Scene->Settings->GISamples * Scene->Settings->VolumetricLightmapQualityMultiplier
104 Если (Scene->Settings->bUseIrradianceCaching)
106   Обновляет NumTotalPassesToRender операцией += с Scene->Settings->IrradianceCacheQuality
```

<a id="sym-246174"></a>

## GPULightmass::FVolumetricLightmapRenderer::GetPrecomputedVolumetricLightmapForPreview

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 110 · function

```
FPrecomputedVolumetricLightmap * GPULightmass::FVolumetricLightmapRenderer::GetPrecomputedVolumetricLightmapForPreview()
```

Применяет унарный оператор & к VolumetricLightmap и возвращает результат.

AST · строки 110–113

```
112 Возвращает &VolumetricLightmap
```

<a id="sym-246175"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 116 · function

```
FVoxelizeMeshPassParameters, GPULightmass::SHADER_PARAMETER_STRUCT_REF(FViewUniformShaderParameters,View)
```

Границы Ctags с фрагментами · строки 116–618

```
136 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(Scene->FeatureLevel);
138 Цикл — for (int32 MipLevel = 0; MipLevel < VoxelizationVolumeMips.Num(); MipLevel++)
140   Вызывает VoxelizationVolumeMips[MipLevel].SafeRelease()
143 Вызывает IndirectionTexture.SafeRelease()
144 Вызывает ValidityBrickData.SafeRelease()
146 Вызывает ReleaseBrickData(VolumetricLightmapData.BrickData)
147 Вызывает ReleaseBrickData(AccumulationBrickData)
149 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
151 Записывает в VolumeMin значение Scene->CombinedImportanceVolume.Min
153 Объявляет — FIntVector FullGridSize( FMath::TruncToInt(2 * Scene->CombinedImportanceVolume.GetExtent().X / TargetDetailCellSize) + 1, FMath::TruncToInt(2 * Scene->CombinedImportanceVolume.GetExtent().Y / TargetDetailCellSize) + 1, FMath::TruncToInt(2 * Scene->CombinedImportanceVolume.GetExtent().Z / TargetDetailCellSize) + 1);
158 Объявляет — const int32 BrickSizeLog2 = FMath::FloorLog2(BrickSize);
159 Объявляет — const int32 DetailCellsPerTopLevelBrick = 1 << (MaxRefinementLevels * BrickSizeLog2);
161 Объявляет — FIntVector TopLevelGridSize = FIntVector::DivideAndRoundUp(FullGridSize, DetailCellsPerTopLevelBrick);
163 Записывает в VolumeSize значение FVector(TopLevelGridSize) * DetailCellsPerTopLevelBrick * TargetDetailCellSize
164 Объявляет — FBox FinalVolume(VolumeMin, VolumeMin + VolumeSize);
166 Объявляет — const int32 IndirectionCellsPerTopLevelCell = DetailCellsPerTopLevelBrick / BrickSize;
168 Записывает в IndirectionTextureDimensions значение TopLevelGridSize * IndirectionCellsPerTopLevelCell
170 Вызывает VoxelizationVolumeMips.Empty()
173 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
174 Операция — ON_SCOPE_EXIT{ GraphBuilder.Execute(); }
176 Объявляет — FRDGTextureUAV* IndirectionTextureUAV = nullptr;
179 Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create3D( FIntVector(IndirectionTextureDimensions.X, IndirectionTextureDimensions.Y, IndirectionTextureDimensions.Z), PF_R8G8B8A8_UINT, FClearValueBinding::Black, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV);
185 Объявляет — FRDGTexture* Texture = GraphBuilder.CreateTexture(Desc, TEXT("GPULightmassVLMIndirectionTexture"));
186 Записывает в IndirectionTexture значение GraphBuilder.ConvertToExternalTexture(Texture)
187 Записывает в IndirectionTextureUAV значение GraphBuilder.CreateUAV(Texture)
189 Вызывает UE_LOGF(LogGPULightmass, Log, "Allocated %.2fMB for volumetric lightmap indirection texture", IndirectionTextureDimensions.X * IndirectionTextureDimensions.Y * IndirectionTextureDimensions.Z * GPixelFormats[Desc.Format].BlockBytes / 1024.0f / 1024.0f)
193 Объявляет — TArray<FRDGTextureUAV*, FRDGArrayAllocator> VoxelizationVolumeMipUAVs;
195 Цикл — for (int32 Level = 0; Level < MaxRefinementLevels; Level++)
197   Объявляет — const FRDGTextureDesc Desc = FRDGTextureDesc::Create3D( FIntVector(IndirectionTextureDimensions.X >> (Level * BrickSizeLog2), IndirectionTextureDimensions.Y >> (Level * BrickSizeLog2), IndirectionTextureDimensions.Z >> (Level * BrickSizeLog2)), PF_R32_UINT, FClearValueBinding::Black, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV);
203   Объявляет — FRDGTexture* Texture = GraphBuilder.CreateTexture(Desc, TEXT("GPULightmassVLMVoxelizationVolumeMips"));
205   Вызывает VoxelizationVolumeMips.Emplace(GraphBuilder.ConvertToExternalTexture(Texture))
206   Вызывает VoxelizationVolumeMipUAVs.Emplace(GraphBuilder.CreateUAV(Texture))
209 Записывает в VolumetricLightmapData.Bounds значение FinalVolume
210 Записывает в VolumetricLightmapData.IndirectionTexture.Texture значение IndirectionTexture->GetRHI()
211 Записывает в VolumetricLightmapData.IndirectionTexture.Format значение PF_R8G8B8A8_UINT
212 Записывает в VolumetricLightmapData.IndirectionTextureDimensions значение FIntVector(IndirectionTextureDimensions)
213 Записывает в VolumetricLightmapData.BrickSize значение 4
215 Объявляет — FBox CubeVolume(VolumeMin, VolumeMin + FVector(FMath::Max3(VolumeSize.X, VolumeSize.Y, VolumeSize.Z)));
216 Объявляет — int32 CubeMaxDim = FMath::Max3(IndirectionTextureDimensions.X, IndirectionTextureDimensions.Y, IndirectionTextureDimensions.Z);
218 Объявляет — FRDGTexture* VoxelizationVolumeMipsRDG = GraphBuilder.RegisterExternalTexture(VoxelizationVolumeMips[0]);
219 Объявляет — FRDGTexture* IndirectTextureRDG = GraphBuilder.RegisterExternalTexture(IndirectionTexture);
221 Объявляет — FVLMVoxelizationParams* VLMVoxelizationParams = GraphBuilder.AllocParameters<FVLMVoxelizationParams>();
222 Записывает в VLMVoxelizationParams->VolumeCenter значение (FVector3f)CubeVolume.GetCenter()
223 Записывает в VLMVoxelizationParams->VolumeExtent значение (FVector3f)CubeVolume.GetExtent()
224 Записывает в VLMVoxelizationParams->VolumeMaxDim значение CubeMaxDim
225 Записывает в VLMVoxelizationParams->VoxelizeVolume значение VoxelizationVolumeMipUAVs[0]
226 Записывает в VLMVoxelizationParams->IndirectionTexture значение IndirectionTextureUAV
227 Объявляет — TRDGUniformBufferRef<FVLMVoxelizationParams> PassUniformBuffer = GraphBuilder.CreateUniformBuffer(VLMVoxelizationParams);
229 Цикл — for (int32 MipLevel = 0; MipLevel < VoxelizationVolumeMips.Num(); MipLevel++)
231   Объявляет — FClearVolumeCS::FParameters* Parameters = GraphBuilder.AllocParameters<FClearVolumeCS::FParameters>();
232   Записывает в Parameters->VolumeSize значение VoxelizationVolumeMips[MipLevel]->GetDesc().GetSize()
233   Записывает в Parameters->VoxelizeVolume значение VoxelizationVolumeMipUAVs[MipLevel]
235   Объявляет — TShaderMapRef<FClearVolumeCS> ComputeShader(GlobalShaderMap);
236   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("ClearVolume"), ComputeShader, Parameters, FComputeShaderUtils::GetGroupCount(VoxelizationVolumeMips[MipLevel]->GetDesc().GetSize(), FIntVector(4)))
244 Перебор — for (FBox ImportanceVolume : Scene->ImportanceVolumes)
246   Объявляет — TShaderMapRef<FVoxelizeImportanceVolumeCS> ComputeShader(GlobalShaderMap);
248   Объявляет — FVoxelizeImportanceVolumeCS::FParameters* Parameters = GraphBuilder.AllocParameters<FVoxelizeImportanceVolumeCS::FParameters>();
249   Записывает в Parameters->VolumeSize значение VoxelizationVolumeMips[0]->GetDesc().GetSize()
250   Записывает в Parameters->ImportanceVolumeMin значение (FVector3f)ImportanceVolume.Min - FVector3f(2 * TargetDetailCellSize)
251   Записывает в Parameters->ImportanceVolumeMax значение (FVector3f)ImportanceVolume.Max + FVector3f(2 * TargetDetailCellSize)
252   Записывает в Parameters->VLMVoxelizationParams значение PassUniformBuffer
253   Записывает в Parameters->VoxelizeVolume значение VoxelizationVolumeMipUAVs[0]
255   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("VoxelizeImportanceVolume"), ComputeShader, Parameters, FComputeShaderUtils::GetGroupCount(VoxelizationVolumeMips[0]->GetDesc().GetSize(), FIntVector(4)))
264 Объявляет — FSceneUniformBuffer SceneUniforms {};
265 Если (!Scene->SetupRayTracingScene(GraphBuilder, SceneUniforms))
267   Завершает вызов без значения
270 Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FVoxelizeMeshPassParameters>();
271 Записывает в PassParameters->View значение Scene->ReferenceView->ViewUniformBuffer
272 Записывает в PassParameters->Scene значение SceneUniforms.GetBuffer(GraphBuilder)
273 Записывает в PassParameters->PassUniformBuffer значение GraphBuilder.CreateUniformBuffer(VLMVoxelizationParams)
274 Записывает в PassParameters->InstanceCulling значение FInstanceCullingContext::CreateDummyInstanceCullingUniformBuffer(GraphBuilder)
276 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("VLM Mesh Voxelization"), PassParameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull, [this, CubeMaxDim, PassUniformBuffer, PassParameters](FRHICommandList& RHICmdList) { // Must match VolumetricLightmapVoxelization.usf const int32 SUPER_RESOLUTION_FACTOR = 4; RHICmdList.SetViewport(0, 0, 0, CubeMaxDim * SUPER_RESOLUTION_FACTOR, CubeMaxDim * SUPER_RESOLUTION_FACTOR, 1); SCOPED_DRAW_EVENTF(RHICmdList, GPULightmassVoxelizeScene, TEXT("GPULightmass VoxelizeScene")); DrawDynamicMeshPass( *Scene->ReferenceView, RHICmdList, [&Scene = Scene, View = Scene->ReferenceView.Get(), ImportanceVolumes = Scene->ImportanceVolumes](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FVLMVoxelizationMeshProcessor MeshProcessor(nullptr, View, DynamicMeshPassContext); for (int32 InstanceIndex = 0; InstanceIndex < Scene->StaticMeshInstanceRenderStates.Elements.Num(); InstanceIndex++) { FStaticMeshInstanceRenderState& Instance = Scene->StaticMeshInstanceRenderStates.Elements[InstanceIndex]; bool bIntersectsAnyImportanceVolume = false; for (FBox ImportanceVolume : ImportanceVolumes) { if (Instance.WorldBounds.GetBox().Intersect(ImportanceVolume)) { bIntersectsAnyImportanceVolume = true; break; } } if (!bIntersectsAnyImportanceVolume) continue; TArray<FMeshBatch> MeshBatches = Instance.GetMeshBatchesForGBufferRendering(0); for (auto& MeshBatch : MeshBatches) { MeshBatch.Elements[0].DynamicPrimitiveIndex = InstanceIndex; MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr); }; } for (int32 InstanceGroupIndex = 0; InstanceGroupIndex < Scene->InstanceGroupRenderStates.Elements.Num(); InstanceGroupIndex++) { FInstanceGroupRenderState& InstanceGroup = Scene->InstanceGroupRenderStates.Elements[InstanceGroupIndex]; bool bIntersectsAnyImportanceVolume = false; for (FBox ImportanceVolume : ImportanceVolumes) { if (InstanceGroup.WorldBounds.GetBox().Intersect(ImportanceVolume)) { bIntersectsAnyImportanceVolume = true; break; } } if (!bIntersectsAnyImportanceVolume) continue; TArray<FMeshBatch> MeshBatches = InstanceGroup.GetMeshBatchesForGBufferRendering(0, FTileVirtualCoordinates{}); for (auto& MeshBatch : MeshBatches) { MeshBatch.Elements[0].DynamicPrimitiveIndex = Scene->StaticMeshInstanceRenderStates.Elements.Num() + InstanceGroupIndex; MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr); }; } for (int32 LandscapeIndex = 0; LandscapeIndex < Scene->LandscapeRenderStates.Elements.Num(); LandscapeIndex++) { FLandscapeRenderState& Landscape = Scene->LandscapeRenderStates.Elements[LandscapeIndex]; bool bIntersectsAnyImportanceVolume = false; for (FBox ImportanceVolume : ImportanceVolumes) { if (Landscape.WorldBounds.GetBox().Intersect(ImportanceVolume)) { bIntersectsAnyImportanceVolume = true; break; } } if (!bIntersectsAnyImportanceVolume) continue; TArray<FMeshBatch> MeshBatches = Landscape.GetMeshBatchesForGBufferRendering(0); for (auto& MeshBatch : MeshBatches) { MeshBatch.Elements[0].DynamicPrimitiveIndex = Scene->StaticMeshInstanceRenderStates.Elements.Num() + Scene->InstanceGroupRenderStates.Elements.Num() + LandscapeIndex; MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr); }; } }); })
376 Цикл — for (int32 MipLevel = 1; MipLevel < VoxelizationVolumeMips.Num(); MipLevel++)
378   Объявляет — TShaderMapRef<FDownsampleVolumeCS> ComputeShader(GlobalShaderMap);
380   Объявляет — FDownsampleVolumeCS::FParameters* Parameters = GraphBuilder.AllocParameters<FDownsampleVolumeCS::FParameters>();
381   Записывает в Parameters->bIsHighestMip значение (MipLevel == VoxelizationVolumeMips.Num() - 1) ? 1 : 0
382   Записывает в Parameters->VoxelizeVolume значение VoxelizationVolumeMipUAVs[MipLevel]
383   Записывает в Parameters->VoxelizeVolumePrevMip значение VoxelizationVolumeMipUAVs[MipLevel - 1]
385   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("DownsampleVolume"), ComputeShader, Parameters, VoxelizationVolumeMips[MipLevel]->GetDesc().GetSize())
394 Объявляет — TResourceArray<int32> InitialBrickAllocatorParams;
395 Вызывает InitialBrickAllocatorParams.Add(0)
396 Вызывает InitialBrickAllocatorParams.Add(0)
397 Вызывает BrickAllocatorParameters.Initialize(RHICmdList, TEXT("VolumetricLightmapBrickAllocatorParameters"), 4, 2, PF_R32_SINT, BUF_UnorderedAccess | BUF_SourceCopy, &InitialBrickAllocatorParams)
399 Вызывает RHICmdList.Transition(FRHITransitionInfo(BrickAllocatorParameters.UAV, ERHIAccess::Unknown, ERHIAccess::UAVCompute))
402 Цикл — for (int32 MipLevel = VoxelizationVolumeMips.Num() - 1; MipLevel >= 0; MipLevel--)
404   Объявляет — TShaderMapRef<FCountNumBricksCS> ComputeShader(GlobalShaderMap);
406   Объявляет — FCountNumBricksCS::FParameters* Parameters = GraphBuilder.AllocParameters<FCountNumBricksCS::FParameters>();
407   Записывает в Parameters->VolumeSize значение VoxelizationVolumeMips[MipLevel]->GetDesc().GetSize()
408   Записывает в Parameters->VoxelizeVolume значение VoxelizationVolumeMipUAVs[MipLevel]
409   Записывает в Parameters->BrickAllocatorParameters значение BrickAllocatorParameters.UAV
411   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("CountNumBricks"), ComputeShader, Parameters, FComputeShaderUtils::GetGroupCount(VoxelizationVolumeMips[MipLevel]->GetDesc().GetSize(), FIntVector(4)))
421 Объявляет — FRHIGPUBufferReadback NumBricksReadback(TEXT("NumBricksReadback"));
422 Вызывает NumBricksReadback.EnqueueCopy(RHICmdList, BrickAllocatorParameters.Buffer)
423 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
424 Вызывает check(NumBricksReadback.IsReady())
426 Объявляет — int32* Buffer = (int32*)NumBricksReadback.Lock(8);
427 Записывает в NumTotalBricks значение Buffer[0]
428 Вызывает UE_LOGF(LogGPULightmass, Log, "Volumetric lightmap NumTotalBricks = %d", NumTotalBricks)
429 Вызывает NumBricksReadback.Unlock()
432 Если (NumTotalBricks == 0)
434   Завершает вызов без значения
437 Объявляет — int32 MaxBricksInLayoutOneDim = 256;
439 Объявляет — FIntVector BrickLayoutDimensions;
442 Объявляет — int32 BrickTextureLinearAllocator = NumTotalBricks;
443 Записывает в BrickLayoutDimensions.X значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
444 Записывает в BrickTextureLinearAllocator значение FMath::DivideAndRoundUp(BrickTextureLinearAllocator, BrickLayoutDimensions.X)
445 Записывает в BrickLayoutDimensions.Y значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
446 Записывает в BrickTextureLinearAllocator значение FMath::DivideAndRoundUp(BrickTextureLinearAllocator, BrickLayoutDimensions.Y)
447 Записывает в BrickLayoutDimensions.Z значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
450 Вызывает InitializeBrickData(RHICmdList, BrickLayoutDimensions * 5, VolumetricLightmapData.BrickData, false)
452 Объявляет — FIntVector BrickLayoutDimensionsForAccumulation;
455 Объявляет — int32 BrickTextureLinearAllocator = BrickBatchSize;
456 Записывает в BrickLayoutDimensionsForAccumulation.X значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
457 Записывает в BrickTextureLinearAllocator значение FMath::DivideAndRoundUp(BrickTextureLinearAllocator, BrickLayoutDimensionsForAccumulation.X)
458 Записывает в BrickLayoutDimensionsForAccumulation.Y значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
459 Записывает в BrickTextureLinearAllocator значение FMath::DivideAndRoundUp(BrickTextureLinearAllocator, BrickLayoutDimensionsForAccumulation.Y)
460 Записывает в BrickLayoutDimensionsForAccumulation.Z значение FMath::Min(BrickTextureLinearAllocator, MaxBricksInLayoutOneDim)
463 Вызывает InitializeBrickData(RHICmdList, BrickLayoutDimensionsForAccumulation * 5, AccumulationBrickData, true)
465 Вызывает BrickRequests.Initialize(RHICmdList, TEXT("BrickRequests"), 16, NumTotalBricks, PF_R32G32B32A32_UINT, BUF_UnorderedAccess)
467 Записывает в VolumetricLightmapData.BrickDataDimensions значение BrickLayoutDimensions * 5
470 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
472 Объявляет — FRDGTextureRef ValidityMask = GraphBuilder.CreateTexture(FRDGTextureDesc::Create3D(VolumetricLightmapData.BrickDataDimensions, PF_R8_UINT, FClearValueBinding::Black, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV), TEXT("ValidityBrickData"));
476 Записывает в ValidityBrickData значение GraphBuilder.ConvertToExternalTexture(ValidityMask)
478 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(ValidityMask), 0u)
480 Вызывает UE_LOGF(LogGPULightmass, Log, "Allocated %.2fMB for volumetric lightmap validity mask", VolumetricLightmapData.BrickDataDimensions.X * VolumetricLightmapData.BrickDataDimensions.Y * VolumetricLightmapData.BrickDataDimensions.Z * GPixelFormats[PF_R8_UINT].BlockBytes / 1024.0f / 1024.0f)
483 Объявляет — FRDGTextureUAV* IndirectionTextureUAV = GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalTexture(IndirectionTexture));
484 Объявляет — FRDGBufferRef BrickRequestsUnsorted = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(FIntVector4), NumTotalBricks), TEXT("BrickRequestsUnsorted"));
485 Объявляет — FRDGBufferRef BrickRequestKeys = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), NumTotalBricks), TEXT("BrickRequestKeys"));
486 Объявляет — FRDGBufferRef BrickRequestSortedIndices = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), NumTotalBricks), TEXT("BrickRequestSortedIndices"));
487 Объявляет — FRDGBufferRef BrickRequestKeys2 = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), NumTotalBricks), TEXT("BrickRequestKeys2"));
488 Объявляет — FRDGBufferRef BrickRequestSortedIndices2 = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), NumTotalBricks), TEXT("BrickRequestSortedIndices2"));
489 Объявляет — FRDGBufferRef BrickRequestSortedIndicesInverse = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), NumTotalBricks), TEXT("BrickRequestSortedIndices2"));
491 Объявляет — TArray<FRDGTextureUAV*, FRDGArrayAllocator> VoxelizationVolumeMipUAVs;
493 Перебор — for (const TRefCountPtr<IPooledRenderTarget>& Mip : VoxelizationVolumeMips)
495   Вызывает VoxelizationVolumeMipUAVs.Emplace(GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalTexture(Mip)))
498 Цикл — for (int32 MipLevel = VoxelizationVolumeMips.Num() - 1; MipLevel >= 0; MipLevel--)
500   Объявляет — TShaderMapRef<FGatherBrickRequestsCS> ComputeShader(GlobalShaderMap);
502   Объявляет — FGatherBrickRequestsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FGatherBrickRequestsCS::FParameters>();
503   Записывает в PassParameters->VolumeSize значение VoxelizationVolumeMips[MipLevel]->GetDesc().GetSize()
504   Записывает в PassParameters->BrickSize значение 1 << (MipLevel * BrickSizeLog2)
505   Записывает в PassParameters->MipLevel значение MipLevel
506   Записывает в PassParameters->VoxelizeVolume значение VoxelizationVolumeMipUAVs[MipLevel]
507   Записывает в PassParameters->BrickAllocatorParameters значение BrickAllocatorParameters.UAV
508   Записывает в PassParameters->BrickRequestsUnsorted значение GraphBuilder.CreateUAV(BrickRequestsUnsorted, PF_R32G32B32A32_UINT)
509   Записывает в PassParameters->BrickRequestKeys значение GraphBuilder.CreateUAV(BrickRequestKeys, PF_R32_UINT)
510   Записывает в PassParameters->BrickRequestSortedIndices значение GraphBuilder.CreateUAV(BrickRequestSortedIndices, PF_R32_UINT)
512   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("GatherBrickRequests"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(VoxelizationVolumeMips[MipLevel]->GetDesc().GetSize(), FIntVector(4)))
521 Объявляет — FSortBrickRequestsPassParameters* PassParameters = GraphBuilder.AllocParameters<FSortBrickRequestsPassParameters>();
522 Записывает в PassParameters->BrickRequestKeysSRV значение GraphBuilder.CreateSRV(BrickRequestKeys, PF_R32_UINT)
523 Записывает в PassParameters->BrickRequestKeysSRV2 значение GraphBuilder.CreateSRV(BrickRequestKeys2, PF_R32_UINT)
524 Записывает в PassParameters->BrickRequestKeysUAV значение GraphBuilder.CreateUAV(BrickRequestKeys, PF_R32_UINT)
525 Записывает в PassParameters->BrickRequestKeysUAV2 значение GraphBuilder.CreateUAV(BrickRequestKeys2, PF_R32_UINT)
526 Записывает в PassParameters->BrickRequestSortedIndicesSRV значение GraphBuilder.CreateSRV(BrickRequestSortedIndices, PF_R32_UINT)
527 Записывает в PassParameters->BrickRequestSortedIndicesSRV2 значение GraphBuilder.CreateSRV(BrickRequestSortedIndices2, PF_R32_UINT)
528 Записывает в PassParameters->BrickRequestSortedIndicesUAV значение GraphBuilder.CreateUAV(BrickRequestSortedIndices, PF_R32_UINT)
529 Записывает в PassParameters->BrickRequestSortedIndicesUAV2 значение GraphBuilder.CreateUAV(BrickRequestSortedIndices2, PF_R32_UINT)
531 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(BrickRequestKeys2, PF_R32_UINT), 0)
532 Вызывает AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(BrickRequestSortedIndices2, PF_R32_UINT), 0)
534 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("SortBrickRequests"), PassParameters, ERDGPassFlags::Compute, [ PassParameters, NumTotalBricks = NumTotalBricks ](FRHICommandList& RHICmdList) { FGPUSortBuffers SortBuffers; SortBuffers.RemoteKeySRVs[0] = PassParameters->BrickRequestKeysSRV->GetRHI(); SortBuffers.RemoteKeySRVs[1] = PassParameters->BrickRequestKeysSRV2->GetRHI(); SortBuffers.RemoteKeyUAVs[0] = PassParameters->BrickRequestKeysUAV->GetRHI(); SortBuffers.RemoteKeyUAVs[1] = PassParameters->BrickRequestKeysUAV2->GetRHI(); SortBuffers.RemoteValueSRVs[0] = PassParameters->BrickRequestSortedIndicesSRV->GetRHI(); SortBuffers.RemoteValueSRVs[1] = PassParameters->BrickRequestSortedIndicesSRV2->GetRHI(); SortBuffers.RemoteValueUAVs[0] = PassParameters->BrickRequestSortedIndicesUAV->GetRHI(); SortBuffers.RemoteValueUAVs[1] = PassParameters->BrickRequestSortedIndicesUAV2->GetRHI(); int32 ResultBufferIndex = SortGPUBuffers(RHICmdList, SortBuffers, 0, 0xFFFFFFFF, NumTotalBricks, GMaxRHIFeatureLevel); check(ResultBufferIndex == 0); } )
560 Объявляет — FWriteSortedBrickRequestsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FWriteSortedBrickRequestsCS::FParameters>();
561 Записывает в PassParameters->NumTotalBricks значение NumTotalBricks
562 Записывает в PassParameters->BrickRequests значение BrickRequests.UAV
563 Записывает в PassParameters->BrickRequestsUnsorted значение GraphBuilder.CreateUAV(BrickRequestsUnsorted, PF_R32G32B32A32_UINT)
564 Записывает в PassParameters->BrickRequestSortedIndices значение GraphBuilder.CreateUAV(BrickRequestSortedIndices, PF_R32_UINT)
565 Записывает в PassParameters->BrickRequestSortedIndicesInverse значение GraphBuilder.CreateUAV(BrickRequestSortedIndicesInverse, PF_R32_UINT)
567 Объявляет — TShaderMapRef<FWriteSortedBrickRequestsCS> ComputeShader(GlobalShaderMap);
569 Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("WriteSortedBrickRequests"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(NumTotalBricks, 64))
577 Цикл — for (int32 MipLevel = VoxelizationVolumeMips.Num() - 1; MipLevel >= 0; MipLevel--)
579   Объявляет — TShaderMapRef<FPermuteVoxelizeVolumeCS> ComputeShader(GlobalShaderMap);
581   Объявляет — FPermuteVoxelizeVolumeCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FPermuteVoxelizeVolumeCS::FParameters>();
582   Записывает в PassParameters->VolumeSize значение VoxelizationVolumeMips[MipLevel]->GetDesc().GetSize()
583   Записывает в PassParameters->VoxelizeVolume значение VoxelizationVolumeMipUAVs[MipLevel]
584   Записывает в PassParameters->BrickRequestSortedIndicesInverse значение GraphBuilder.CreateUAV(BrickRequestSortedIndicesInverse, PF_R32_UINT)
586   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("PermuteVoxelizeVolume"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(VoxelizationVolumeMips[MipLevel]->GetDesc().GetSize(), FIntVector(4)))
594 Цикл — for (int32 MipLevel = VoxelizationVolumeMips.Num() - 1; MipLevel >= 0; MipLevel--)
596   Объявляет — TShaderMapRef<FSplatVolumeCS> ComputeShader(GlobalShaderMap);
598   Объявляет — FSplatVolumeCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FSplatVolumeCS::FParameters>();
599   Записывает в PassParameters->VolumeSize значение IndirectionTextureDimensions
600   Записывает в PassParameters->BrickSize значение 1 << (MipLevel * BrickSizeLog2)
601   Записывает в PassParameters->bIsHighestMip значение MipLevel == VoxelizationVolumeMips.Num() - 1
602   Записывает в PassParameters->VoxelizeVolume значение VoxelizationVolumeMipUAVs[MipLevel]
603   Записывает в PassParameters->IndirectionTexture значение IndirectionTextureUAV
604   Записывает в PassParameters->BrickAllocatorParameters значение BrickAllocatorParameters.UAV
606   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("SplatVolume"), ComputeShader, PassParameters, FComputeShaderUtils::GetGroupCount(IndirectionTextureDimensions, FIntVector(4)))
614 Вызывает GraphBuilder.Execute()
617 Вызывает Scene->DestroyRayTracingScene()
```

<a id="sym-246176"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anon96a7477c0102

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 281 · function

```
GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anon96a7477c0102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 281–374

```
280 Захват лямбды — [this, CubeMaxDim, PassUniformBuffer, PassParameters]
283 Объявляет — const int32 SUPER_RESOLUTION_FACTOR = 4;
285 Вызывает RHICmdList.SetViewport(0, 0, 0, CubeMaxDim * SUPER_RESOLUTION_FACTOR, CubeMaxDim * SUPER_RESOLUTION_FACTOR, 1)
287 Вызывает SCOPED_DRAW_EVENTF(RHICmdList, GPULightmassVoxelizeScene, TEXT("GPULightmass VoxelizeScene"))
289 Вызывает DrawDynamicMeshPass( *Scene->ReferenceView, RHICmdList, [&Scene = Scene, View = Scene->ReferenceView.Get(), ImportanceVolumes = Scene->ImportanceVolumes](FDynamicPassMeshDrawListContext* DynamicMeshPassContext) { FVLMVoxelizationMeshProcessor MeshProcessor(nullptr, View, DynamicMeshPassContext); for (int32 InstanceIndex = 0; InstanceIndex < Scene->StaticMeshInstanceRenderStates.Elements.Num(); InstanceIndex++) { FStaticMeshInstanceRenderState& Instance = Scene->StaticMeshInstanceRenderStates.Elements[InstanceIndex]; bool bIntersectsAnyImportanceVolume = false; for (FBox ImportanceVolume : ImportanceVolumes) { if (Instance.WorldBounds.GetBox().Intersect(ImportanceVolume)) { bIntersectsAnyImportanceVolume = true; break; } } if (!bIntersectsAnyImportanceVolume) continue; TArray<FMeshBatch> MeshBatches = Instance.GetMeshBatchesForGBufferRendering(0); for (auto& MeshBatch : MeshBatches) { MeshBatch.Elements[0].DynamicPrimitiveIndex = InstanceIndex; MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr); }; } for (int32 InstanceGroupIndex = 0; InstanceGroupIndex < Scene->InstanceGroupRenderStates.Elements.Num(); InstanceGroupIndex++) { FInstanceGroupRenderState& InstanceGroup = Scene->InstanceGroupRenderStates.Elements[InstanceGroupIndex]; bool bIntersectsAnyImportanceVolume = false; for (FBox ImportanceVolume : ImportanceVolumes) { if (InstanceGroup.WorldBounds.GetBox().Intersect(ImportanceVolume)) { bIntersectsAnyImportanceVolume = true; break; } } if (!bIntersectsAnyImportanceVolume) continue; TArray<FMeshBatch> MeshBatches = InstanceGroup.GetMeshBatchesForGBufferRendering(0, FTileVirtualCoordinates{}); for (auto& MeshBatch : MeshBatches) { MeshBatch.Elements[0].DynamicPrimitiveIndex = Scene->StaticMeshInstanceRenderStates.Elements.Num() + InstanceGroupIndex; MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr); }; } for (int32 LandscapeIndex = 0; LandscapeIndex < Scene->LandscapeRenderStates.Elements.Num(); LandscapeIndex++) { FLandscapeRenderState& Landscape = Scene->LandscapeRenderStates.Elements[LandscapeIndex]; bool bIntersectsAnyImportanceVolume = false; for (FBox ImportanceVolume : ImportanceVolumes) { if (Landscape.WorldBounds.GetBox().Intersect(ImportanceVolume)) { bIntersectsAnyImportanceVolume = true; break; } } if (!bIntersectsAnyImportanceVolume) continue; TArray<FMeshBatch> MeshBatches = Landscape.GetMeshBatchesForGBufferRendering(0); for (auto& MeshBatch : MeshBatches) { MeshBatch.Elements[0].DynamicPrimitiveIndex = Scene->StaticMeshInstanceRenderStates.Elements.Num() + Scene->InstanceGroupRenderStates.Elements.Num() + LandscapeIndex; MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr); }; } })
```

<a id="sym-246177"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anon96a7477c0102::__anon96a7477c0202

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 293 · function

```
GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anon96a7477c0102::__anon96a7477c0202(FDynamicPassMeshDrawListContext* DynamicMeshPassContext)
```

Лямбда AST · строки 293–373

```
292 Захват лямбды — [&Scene = Scene, View = Scene->ReferenceView.Get(), ImportanceVolumes = Scene->ImportanceVolumes]
294 Объявляет — FVLMVoxelizationMeshProcessor MeshProcessor(nullptr, View, DynamicMeshPassContext);
296 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < Scene->StaticMeshInstanceRenderStates.Elements.Num(); InstanceIndex++)
298   Объявляет — FStaticMeshInstanceRenderState& Instance = Scene->StaticMeshInstanceRenderStates.Elements[InstanceIndex];
300   Объявляет — bool bIntersectsAnyImportanceVolume = false;
302   Перебор — for (FBox ImportanceVolume : ImportanceVolumes)
304     Если (Instance.WorldBounds.GetBox().Intersect(ImportanceVolume))
306       Записывает в bIntersectsAnyImportanceVolume значение true
307       Выходит из ближайшего цикла или switch — break;
311   Если (!bIntersectsAnyImportanceVolume)
311     Переходит к следующей итерации — continue;
313   Объявляет — TArray<FMeshBatch> MeshBatches = Instance.GetMeshBatchesForGBufferRendering(0);
315   Перебор — for (auto& MeshBatch : MeshBatches)
317     Записывает в MeshBatch.Elements[0].DynamicPrimitiveIndex значение InstanceIndex
318     Вызывает MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr)
319   Операция — ;
322 Цикл — for (int32 InstanceGroupIndex = 0; InstanceGroupIndex < Scene->InstanceGroupRenderStates.Elements.Num(); InstanceGroupIndex++)
324   Объявляет — FInstanceGroupRenderState& InstanceGroup = Scene->InstanceGroupRenderStates.Elements[InstanceGroupIndex];
326   Объявляет — bool bIntersectsAnyImportanceVolume = false;
328   Перебор — for (FBox ImportanceVolume : ImportanceVolumes)
330     Если (InstanceGroup.WorldBounds.GetBox().Intersect(ImportanceVolume))
332       Записывает в bIntersectsAnyImportanceVolume значение true
333       Выходит из ближайшего цикла или switch — break;
337   Если (!bIntersectsAnyImportanceVolume)
337     Переходит к следующей итерации — continue;
339   Объявляет — TArray<FMeshBatch> MeshBatches = InstanceGroup.GetMeshBatchesForGBufferRendering(0, FTileVirtualCoordinates{});
341   Перебор — for (auto& MeshBatch : MeshBatches)
343     Записывает в MeshBatch.Elements[0].DynamicPrimitiveIndex значение Scene->StaticMeshInstanceRenderStates.Elements.Num() + InstanceGroupIndex
344     Вызывает MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr)
345   Операция — ;
348 Цикл — for (int32 LandscapeIndex = 0; LandscapeIndex < Scene->LandscapeRenderStates.Elements.Num(); LandscapeIndex++)
350   Объявляет — FLandscapeRenderState& Landscape = Scene->LandscapeRenderStates.Elements[LandscapeIndex];
352   Объявляет — bool bIntersectsAnyImportanceVolume = false;
354   Перебор — for (FBox ImportanceVolume : ImportanceVolumes)
356     Если (Landscape.WorldBounds.GetBox().Intersect(ImportanceVolume))
358       Записывает в bIntersectsAnyImportanceVolume значение true
359       Выходит из ближайшего цикла или switch — break;
363   Если (!bIntersectsAnyImportanceVolume)
363     Переходит к следующей итерации — continue;
365   Объявляет — TArray<FMeshBatch> MeshBatches = Landscape.GetMeshBatchesForGBufferRendering(0);
367   Перебор — for (auto& MeshBatch : MeshBatches)
369     Записывает в MeshBatch.Elements[0].DynamicPrimitiveIndex значение Scene->StaticMeshInstanceRenderStates.Elements.Num() + Scene->InstanceGroupRenderStates.Elements.Num() + LandscapeIndex
370     Вызывает MeshProcessor.AddMeshBatch(MeshBatch, ~0ull, nullptr)
371   Операция — ;
```

<a id="sym-246178"></a>

## GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anon96a7477c0302

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 542 · function

```
GPULightmass::SHADER_PARAMETER_STRUCT_REF::__anon96a7477c0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 542–555

```
538 Захват лямбды — [ PassParameters, NumTotalBricks = NumTotalBricks ]
543 Объявляет — FGPUSortBuffers SortBuffers;
544 Записывает в SortBuffers.RemoteKeySRVs[0] значение PassParameters->BrickRequestKeysSRV->GetRHI()
545 Записывает в SortBuffers.RemoteKeySRVs[1] значение PassParameters->BrickRequestKeysSRV2->GetRHI()
546 Записывает в SortBuffers.RemoteKeyUAVs[0] значение PassParameters->BrickRequestKeysUAV->GetRHI()
547 Записывает в SortBuffers.RemoteKeyUAVs[1] значение PassParameters->BrickRequestKeysUAV2->GetRHI()
548 Записывает в SortBuffers.RemoteValueSRVs[0] значение PassParameters->BrickRequestSortedIndicesSRV->GetRHI()
549 Записывает в SortBuffers.RemoteValueSRVs[1] значение PassParameters->BrickRequestSortedIndicesSRV2->GetRHI()
550 Записывает в SortBuffers.RemoteValueUAVs[0] значение PassParameters->BrickRequestSortedIndicesUAV->GetRHI()
551 Записывает в SortBuffers.RemoteValueUAVs[1] значение PassParameters->BrickRequestSortedIndicesUAV2->GetRHI()
553 Объявляет — int32 ResultBufferIndex = SortGPUBuffers(RHICmdList, SortBuffers, 0, 0xFFFFFFFF, NumTotalBricks, GMaxRHIFeatureLevel);
554 Вызывает check(ResultBufferIndex == 0)
```

<a id="sym-246179"></a>

## GPULightmass::FVolumetricLightmapBrickDataRDG::CreateWrapperRenderTargetForLayer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 637 · function

```
TRefCountPtr<IPooledRenderTarget> GPULightmass::FVolumetricLightmapBrickDataRDG::CreateWrapperRenderTargetForLayer(FVolumetricLightmapDataLayer & Layer,FIntVector Dimensions)
```

AST · строки 637–651

```
639 Возвращает TRefCountPtr<IPooledRenderTarget>(new FPooledRenderTarget( Layer.Texture, FPooledRenderTargetDesc::CreateVolumeDesc( Dimensions.X, Dimensions.Y, Dimensions.Z, Layer.Format, FClearValueBinding::None, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::UAV, false), nullptr ) )
```

<a id="sym-246180"></a>

## GPULightmass::FVolumetricLightmapBrickDataRDG::CreateFromBrickData

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 653 · function

```
void GPULightmass::FVolumetricLightmapBrickDataRDG::CreateFromBrickData(FRDGBuilder & GraphBuilder,FVolumetricLightmapBrickData & BrickData,FIntVector Dimensions)
```

AST · строки 653–673

```
655 Записывает в AmbientVectorWrapperRT значение CreateWrapperRenderTargetForLayer(BrickData.AmbientVector, Dimensions)
656 Записывает в AmbientVectorRDG значение GraphBuilder.RegisterExternalTexture(AmbientVectorWrapperRT)
657 Записывает в AmbientVector значение GraphBuilder.CreateUAV(AmbientVectorRDG)
659 Цикл — for (int32 CoefficientIndex = 0; CoefficientIndex < UE_ARRAY_COUNT(SHCoefficients); CoefficientIndex++)
661   Записывает в SHCoefficientsWrapperRT[CoefficientIndex] значение CreateWrapperRenderTargetForLayer(BrickData.SHCoefficients[CoefficientIndex], Dimensions)
662   Записывает в SHCoefficientsRDG[CoefficientIndex] значение GraphBuilder.RegisterExternalTexture(SHCoefficientsWrapperRT[CoefficientIndex])
663   Записывает в SHCoefficients[CoefficientIndex] значение GraphBuilder.CreateUAV(SHCoefficientsRDG[CoefficientIndex])
666 Записывает в SkyBentNormalWrapperRT значение CreateWrapperRenderTargetForLayer(BrickData.SkyBentNormal, Dimensions)
667 Записывает в SkyBentNormalRDG значение GraphBuilder.RegisterExternalTexture(SkyBentNormalWrapperRT)
668 Записывает в SkyBentNormal значение GraphBuilder.CreateUAV(SkyBentNormalRDG)
670 Записывает в DirectionalLightShadowingWrapperRT значение CreateWrapperRenderTargetForLayer(BrickData.DirectionalLightShadowing, Dimensions)
671 Записывает в DirectionalLightShadowingRDG значение GraphBuilder.RegisterExternalTexture(DirectionalLightShadowingWrapperRT)
672 Записывает в DirectionalLightShadowing значение GraphBuilder.CreateUAV(DirectionalLightShadowingRDG)
```

<a id="sym-246181"></a>

## GPULightmass::FVolumetricLightmapBrickDataRDG::QueueTextureExtractions

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 675 · function

```
void GPULightmass::FVolumetricLightmapBrickDataRDG::QueueTextureExtractions(FRDGBuilder & GraphBuilder)
```

AST · строки 675–686

```
677 Вызывает GraphBuilder.QueueTextureExtraction(AmbientVectorRDG, &AmbientVectorWrapperRT)
679 Цикл — for (int32 CoefficientIndex = 0; CoefficientIndex < UE_ARRAY_COUNT(SHCoefficients); CoefficientIndex++)
681   Вызывает GraphBuilder.QueueTextureExtraction(SHCoefficientsRDG[CoefficientIndex], &SHCoefficientsWrapperRT[CoefficientIndex])
684 Вызывает GraphBuilder.QueueTextureExtraction(SkyBentNormalRDG, &SkyBentNormalWrapperRT)
685 Вызывает GraphBuilder.QueueTextureExtraction(DirectionalLightShadowingRDG, &DirectionalLightShadowingWrapperRT)
```

<a id="sym-246182"></a>

## GPULightmass::FVolumetricLightmapBrickDataRDG::DebugSetupInvariants

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 693 · function

```
void GPULightmass::FVolumetricLightmapBrickDataRDG::DebugSetupInvariants()
```

AST · строки 693–702

```
695 Записывает в OldAmbientVectorWrapperRT значение AmbientVectorWrapperRT
696 Цикл — for (int32 CoefficientIndex = 0; CoefficientIndex < UE_ARRAY_COUNT(SHCoefficients); CoefficientIndex++)
698   Записывает в OldSHCoefficientsWrapperRT[CoefficientIndex] значение SHCoefficientsWrapperRT[CoefficientIndex]
700 Записывает в OldSkyBentNormalWrapperRT значение SkyBentNormalWrapperRT
701 Записывает в OldDirectionalLightShadowingWrapperRT значение DirectionalLightShadowingWrapperRT
```

<a id="sym-246183"></a>

## GPULightmass::FVolumetricLightmapBrickDataRDG::DebugCheckInvariants

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 704 · function

```
void GPULightmass::FVolumetricLightmapBrickDataRDG::DebugCheckInvariants()
```

AST · строки 704–714

```
706 Вызывает checkf(OldAmbientVectorWrapperRT == AmbientVectorWrapperRT, TEXT("The code relies on the fact that the texture extracted from RDG is exactly the same as the one registered"))
708 Цикл — for (int32 CoefficientIndex = 0; CoefficientIndex < UE_ARRAY_COUNT(SHCoefficients); CoefficientIndex++)
710   Вызывает check(OldSHCoefficientsWrapperRT[CoefficientIndex] == SHCoefficientsWrapperRT[CoefficientIndex])
712 Вызывает check(OldSkyBentNormalWrapperRT == SkyBentNormalWrapperRT)
713 Вызывает check(OldDirectionalLightShadowingWrapperRT == DirectionalLightShadowingWrapperRT)
```

<a id="sym-246184"></a>

## GPULightmass::FVolumetricLightmapRenderer::BackgroundTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 717 · function

```
void GPULightmass::FVolumetricLightmapRenderer::BackgroundTick(FRHICommandListImmediate & RHICmdList)
```

AST · строки 717–1084

```
719 Если (NumTotalBricks == 0)
721   Завершает вызов без значения
724 Если (SamplesTaken >= (uint64)NumTotalBricks * NumTotalPassesToRender)
726   Завершает вызов без значения
729 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FVolumetricLightmapRenderer::BackgroundTick)
731 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
732 Объявляет — FSceneUniformBuffer SceneUniforms {};
734 Если (IsRayTracingEnabled())
736   Если (!Scene->SetupRayTracingScene(GraphBuilder, SceneUniforms))
738     Завершает вызов без значения
742 Объявляет — FVolumetricLightmapBrickDataRDG AccumulationBrickDataRDG;
743 Вызывает AccumulationBrickDataRDG.CreateFromBrickData(GraphBuilder, AccumulationBrickData, VolumetricLightmapData.BrickDataDimensions)
744 Вызывает AccumulationBrickDataRDG.DebugSetupInvariants()
746 Объявляет — FVolumetricLightmapBrickDataRDG OutputBrickDataRDG;
747 Вызывает OutputBrickDataRDG.CreateFromBrickData(GraphBuilder, VolumetricLightmapData.BrickData, VolumetricLightmapData.BrickDataDimensions)
748 Вызывает OutputBrickDataRDG.DebugSetupInvariants()
750 Вызывает RectLightAtlas::UpdateAtlasTexture(GraphBuilder, Scene->FeatureLevel)
751 Вызывает IESAtlas::UpdateAtlasTexture(GraphBuilder, GetFeatureLevelShaderPlatform(Scene->FeatureLevel))
753 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(Scene->FeatureLevel);
755 Объявляет — const bool bIsViewportNonRealtime = !FGPULightmassModule::IsRealtimeOn();
756 Объявляет — const int32 NumSamplesPerFrame = bIsViewportNonRealtime ? Scene->Settings->TilePassesInFullSpeedMode : Scene->Settings->TilePassesInSlowMode;
758 Объявляет — FVolumetricLightmapPathTracingRGS::FParameters* PreviousPassParameters = nullptr;
760 Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamplesPerFrame; SampleIndex++)
762   Объявляет — const uint64 NumTotalSamples = (uint64)NumTotalBricks * NumTotalPassesToRender;
763   Объявляет — const int32 BrickBatchIndexToWorkOn = SamplesTaken / (NumTotalPassesToRender * BrickBatchSize);
764   Объявляет — const int32 BrickBatchOffset = BrickBatchIndexToWorkOn * BrickBatchSize;
765   Объявляет — const int32 BricksToCalcThisFrame = FMath::Min(BrickBatchSize, NumTotalBricks - BrickBatchOffset);
766   Объявляет — const int32 RenderPassIndex = (SamplesTaken - BrickBatchOffset * NumTotalPassesToRender) / BricksToCalcThisFrame;
767   Если (BricksToCalcThisFrame <= 0)
767     Переходит к следующей итерации — continue;
769   Ветка препроцессора — #if RHI_RAYTRACING
770     Если (IsRayTracingEnabled())
772       Объявляет — FVolumetricLightmapPathTracingRGS::FPermutationDomain PermutationVector;
773       Вызывает PermutationVector.Set<FVolumetricLightmapPathTracingRGS::FUseIrradianceCaching>(Scene->Settings->bUseIrradianceCaching)
774       Объявляет — TShaderRef<FVolumetricLightmapPathTracingRGS> RayGenShader = GlobalShaderMap->GetShader<FVolumetricLightmapPathTracingRGS>(PermutationVector);
776       Объявляет — FVolumetricLightmapPathTracingRGS::FParameters* PassParameters = GraphBuilder.AllocParameters<FVolumetricLightmapPathTracingRGS::FParameters>();
777       Вызывает CA_ASSUME(PassParameters)
779       Записывает в PassParameters->FrameNumber значение RenderPassIndex
780       Записывает в PassParameters->VolumeMin значение (FVector3f)VolumeMin
781       Записывает в PassParameters->VolumeSize значение (FVector3f)VolumeSize
782       Записывает в PassParameters->IndirectionTextureDim значение IndirectionTextureDimensions
783       Записывает в PassParameters->TLAS значение Scene->RayTracingSceneSRV
784       Записывает в PassParameters->BrickRequests значение BrickRequests.SRV
785       Записывает в PassParameters->NumTotalBricks значение NumTotalBricks
786       Записывает в PassParameters->BrickBatchOffset значение BrickBatchOffset
787       Записывает в PassParameters->AmbientVector значение AccumulationBrickDataRDG.AmbientVector
788       Записывает в PassParameters->SHCoefficients0R значение AccumulationBrickDataRDG.SHCoefficients[0]
789       Записывает в PassParameters->SHCoefficients1R значение AccumulationBrickDataRDG.SHCoefficients[1]
790       Записывает в PassParameters->SHCoefficients0G значение AccumulationBrickDataRDG.SHCoefficients[2]
791       Записывает в PassParameters->SHCoefficients1G значение AccumulationBrickDataRDG.SHCoefficients[3]
792       Записывает в PassParameters->SHCoefficients0B значение AccumulationBrickDataRDG.SHCoefficients[4]
793       Записывает в PassParameters->SHCoefficients1B значение AccumulationBrickDataRDG.SHCoefficients[5]
794       Записывает в PassParameters->SkyBentNormal значение AccumulationBrickDataRDG.SkyBentNormal
795       Записывает в PassParameters->DirectionalLightShadowing значение AccumulationBrickDataRDG.DirectionalLightShadowing
796       Записывает в PassParameters->ViewUniformBuffer значение Scene->ReferenceView->ViewUniformBuffer
797       Записывает в PassParameters->IrradianceCachingParameters значение Scene->IrradianceCache->IrradianceCachingParametersUniformBuffer
799       Если (PreviousPassParameters == nullptr)
801         Вызывает SetupPathTracingLightParameters(Scene->LightSceneRenderState, GraphBuilder, *Scene->ReferenceView, PassParameters)
802         Записывает в PreviousPassParameters значение PassParameters
804       Иначе
806         Записывает в PassParameters->LightGridParameters значение PreviousPassParameters->LightGridParameters
807         Записывает в PassParameters->SceneLightCount значение PreviousPassParameters->SceneLightCount
808         Записывает в PassParameters->SceneVisibleLightCount значение PreviousPassParameters->SceneVisibleLightCount
809         Записывает в PassParameters->SceneLights значение PreviousPassParameters->SceneLights
810         Записывает в PassParameters->SkylightTexture значение PreviousPassParameters->SkylightTexture
811         Записывает в PassParameters->SkylightTextureSampler значение PreviousPassParameters->SkylightTextureSampler
812         Записывает в PassParameters->SkylightPdf значение PreviousPassParameters->SkylightPdf
813         Записывает в PassParameters->SkylightInvResolution значение PreviousPassParameters->SkylightInvResolution
814         Записывает в PassParameters->SkylightMipCount значение PreviousPassParameters->SkylightMipCount
817       Объявляет — TArray<FLightShaderConstants> OptionalStationaryDirectionalLightShadowing;
818       Перебор — for (FDirectionalLightRenderState& DirectionalLight : Scene->LightSceneRenderState.DirectionalLights.Elements)
820         Если (DirectionalLight.bStationary)
822           Вызывает OptionalStationaryDirectionalLightShadowing.Add(DirectionalLight.GetLightShaderParameters())
823           Выходит из ближайшего цикла или switch — break;
827       Если (OptionalStationaryDirectionalLightShadowing.Num() == 0)
829         Вызывает OptionalStationaryDirectionalLightShadowing.AddZeroed()
832       Записывает в PassParameters->LightShaderParametersArray значение GraphBuilder.CreateSRV(FRDGBufferSRVDesc(CreateStructuredBuffer( GraphBuilder, TEXT("OptionalStationaryDirectionalLightShadowing"), sizeof(FLightShaderConstants), OptionalStationaryDirectionalLightShadowing.Num(), OptionalStationaryDirectionalLightShadowing.GetData(), sizeof(FLightShaderConstants) * OptionalStationaryDirectionalLightShadowing.Num() )))
839       Объявляет — FSceneRenderState* SceneRenderState = Scene;
840       Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("VolumetricLightmapPathTracing %d bricks %d rays", BricksToCalcThisFrame, BricksToCalcThisFrame * BrickSize * BrickSize * BrickSize), PassParameters, ERDGPassFlags::Compute, [ PassParameters, RayGenShader, RayTracingPipelineState = Scene->RayTracingPipelineState, SBT = Scene->SBT, BricksToCalcThisFrame ](FRHICommandList& RHICmdList) { FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters(); SetShaderParameters(GlobalResources, RayGenShader, *PassParameters); RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, BricksToCalcThisFrame * BrickSize * BrickSize * BrickSize, 1); } )
862   Объявляет — FRDGTextureUAVRef ValidityBrickDataUAV = GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalTexture(ValidityBrickData));
865   Если (!bIsViewportNonRealtime || RenderPassIndex == NumTotalPassesToRender - 1)
867     Объявляет — TShaderMapRef<FFinalizeBrickResultsCS> ComputeShader(GlobalShaderMap);
869     Объявляет — FFinalizeBrickResultsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FFinalizeBrickResultsCS::FParameters>();
870     Записывает в PassParameters->NumTotalBricks значение NumTotalBricks
871     Записывает в PassParameters->BrickBatchOffset значение BrickBatchOffset
872     Записывает в PassParameters->NumTotalPassesToRender значение NumTotalPassesToRender
874     Если (Scene->Settings->bUseIrradianceCaching)
876       Обновляет PassParameters->NumTotalPassesToRender операцией -= с Scene->Settings->IrradianceCacheQuality
879     Записывает в PassParameters->BrickRequests значение BrickRequests.UAV
880     Записывает в PassParameters->AmbientVector значение AccumulationBrickDataRDG.AmbientVectorRDG
881     Записывает в PassParameters->SHCoefficients0R значение AccumulationBrickDataRDG.SHCoefficientsRDG[0]
882     Записывает в PassParameters->SHCoefficients1R значение AccumulationBrickDataRDG.SHCoefficientsRDG[1]
883     Записывает в PassParameters->SHCoefficients0G значение AccumulationBrickDataRDG.SHCoefficientsRDG[2]
884     Записывает в PassParameters->SHCoefficients1G значение AccumulationBrickDataRDG.SHCoefficientsRDG[3]
885     Записывает в PassParameters->SHCoefficients0B значение AccumulationBrickDataRDG.SHCoefficientsRDG[4]
886     Записывает в PassParameters->SHCoefficients1B значение AccumulationBrickDataRDG.SHCoefficientsRDG[5]
887     Записывает в PassParameters->SkyBentNormal значение AccumulationBrickDataRDG.SkyBentNormalRDG
888     Записывает в PassParameters->DirectionalLightShadowing значение AccumulationBrickDataRDG.DirectionalLightShadowingRDG
889     Записывает в PassParameters->OutAmbientVector значение OutputBrickDataRDG.AmbientVector
890     Записывает в PassParameters->OutSHCoefficients0R значение OutputBrickDataRDG.SHCoefficients[0]
891     Записывает в PassParameters->OutSHCoefficients1R значение OutputBrickDataRDG.SHCoefficients[1]
892     Записывает в PassParameters->OutSHCoefficients0G значение OutputBrickDataRDG.SHCoefficients[2]
893     Записывает в PassParameters->OutSHCoefficients1G значение OutputBrickDataRDG.SHCoefficients[3]
894     Записывает в PassParameters->OutSHCoefficients0B значение OutputBrickDataRDG.SHCoefficients[4]
895     Записывает в PassParameters->OutSHCoefficients1B значение OutputBrickDataRDG.SHCoefficients[5]
896     Записывает в PassParameters->OutSkyBentNormal значение OutputBrickDataRDG.SkyBentNormal
897     Записывает в PassParameters->OutDirectionalLightShadowing значение OutputBrickDataRDG.DirectionalLightShadowing
898     Записывает в PassParameters->ValidityMask значение ValidityBrickDataUAV
900     Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("FinalizeBrickResults"), ComputeShader, PassParameters, FIntVector(BricksToCalcThisFrame, 1, 1))
903   Объявляет — FRDGTextureUAV* IndirectionTextureUAV = GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalTexture(IndirectionTexture));
906   Если (!bIsViewportNonRealtime)
908     Цикл — for (int32 MipLevel = VoxelizationVolumeMips.Num() - 1; MipLevel >= 0; MipLevel--)
911       Объявляет — TShaderMapRef<FCopyPaddingStripsCS> ComputeShader(GlobalShaderMap);
913       Объявляет — FCopyPaddingStripsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCopyPaddingStripsCS::FParameters>();
914       Записывает в PassParameters->BrickDataDimensions значение VolumetricLightmapData.BrickDataDimensions
915       Записывает в PassParameters->IndirectionTextureDim значение IndirectionTextureDimensions
916       Записывает в PassParameters->FrameNumber значение NumTotalPassesToRender
917       Записывает в PassParameters->NumTotalBricks значение NumTotalBricks
918       Записывает в PassParameters->BrickBatchOffset значение BrickBatchOffset
919       Записывает в PassParameters->IndirectionTexture значение IndirectionTextureUAV
920       Записывает в PassParameters->MipLevel значение MipLevel
921       Записывает в PassParameters->VoxelizeVolume значение GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalTexture(VoxelizationVolumeMips[MipLevel]))
922       Записывает в PassParameters->ValidityMask значение ValidityBrickDataUAV
923       Записывает в PassParameters->BrickRequests значение BrickRequests.UAV
924       Записывает в PassParameters->OutAmbientVector значение OutputBrickDataRDG.AmbientVector
925       Записывает в PassParameters->OutSHCoefficients0R значение OutputBrickDataRDG.SHCoefficients[0]
926       Записывает в PassParameters->OutSHCoefficients1R значение OutputBrickDataRDG.SHCoefficients[1]
927       Записывает в PassParameters->OutSHCoefficients0G значение OutputBrickDataRDG.SHCoefficients[2]
928       Записывает в PassParameters->OutSHCoefficients1G значение OutputBrickDataRDG.SHCoefficients[3]
929       Записывает в PassParameters->OutSHCoefficients0B значение OutputBrickDataRDG.SHCoefficients[4]
930       Записывает в PassParameters->OutSHCoefficients1B значение OutputBrickDataRDG.SHCoefficients[5]
931       Записывает в PassParameters->OutSkyBentNormal значение OutputBrickDataRDG.SkyBentNormal
932       Записывает в PassParameters->OutDirectionalLightShadowing значение OutputBrickDataRDG.DirectionalLightShadowing
934       Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("VolumetricLightmapCopyPaddingStrips %d bricks", BrickBatchSize), ComputeShader, PassParameters, FIntVector(BrickBatchSize, 1, 1))
938     Если (RenderPassIndex == NumTotalPassesToRender - 1)
940       Объявляет — TShaderMapRef<FFillInvalidCellCS> ComputeShader(GlobalShaderMap);
942       Объявляет — FFillInvalidCellCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FFillInvalidCellCS::FParameters>();
943       Записывает в PassParameters->BrickDataDimensions значение VolumetricLightmapData.BrickDataDimensions
944       Записывает в PassParameters->IndirectionTextureDim значение IndirectionTextureDimensions
945       Записывает в PassParameters->FrameNumber значение NumTotalPassesToRender
946       Записывает в PassParameters->NumTotalBricks значение NumTotalBricks
947       Записывает в PassParameters->BrickBatchOffset значение BrickBatchOffset
948       Записывает в PassParameters->IndirectionTexture значение IndirectionTextureUAV
949       Записывает в PassParameters->ValidityMask значение ValidityBrickDataUAV
950       Записывает в PassParameters->BrickRequests значение BrickRequests.UAV
951       Записывает в PassParameters->OutAmbientVector значение OutputBrickDataRDG.AmbientVector
952       Записывает в PassParameters->OutSHCoefficients0R значение OutputBrickDataRDG.SHCoefficients[0]
953       Записывает в PassParameters->OutSHCoefficients1R значение OutputBrickDataRDG.SHCoefficients[1]
954       Записывает в PassParameters->OutSHCoefficients0G значение OutputBrickDataRDG.SHCoefficients[2]
955       Записывает в PassParameters->OutSHCoefficients1G значение OutputBrickDataRDG.SHCoefficients[3]
956       Записывает в PassParameters->OutSHCoefficients0B значение OutputBrickDataRDG.SHCoefficients[4]
957       Записывает в PassParameters->OutSHCoefficients1B значение OutputBrickDataRDG.SHCoefficients[5]
958       Записывает в PassParameters->OutSkyBentNormal значение OutputBrickDataRDG.SkyBentNormal
959       Записывает в PassParameters->OutDirectionalLightShadowing значение OutputBrickDataRDG.DirectionalLightShadowing
961       Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("VolumetricLightmapFillInvalidCell %d bricks", BrickBatchSize), ComputeShader, PassParameters, FIntVector(BrickBatchSize, 1, 1))
967   Если (SamplesTaken < NumTotalSamples && SamplesTaken + BricksToCalcThisFrame >= NumTotalSamples)
969     Объявляет — const int32 StitchingBrickBatchSize = 256;
971     Цикл — for (int32 MipLevel = VoxelizationVolumeMips.Num() - 1; MipLevel >= 0; MipLevel--)
974       Цикл — for (int32 StitchingBrickBatchOffset = 0; StitchingBrickBatchOffset < NumTotalBricks; StitchingBrickBatchOffset += StitchingBrickBatchSize)
976         Объявляет — TShaderMapRef<FCopyPaddingStripsCS> ComputeShader(GlobalShaderMap);
978         Объявляет — FCopyPaddingStripsCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FCopyPaddingStripsCS::FParameters>();
979         Записывает в PassParameters->BrickDataDimensions значение VolumetricLightmapData.BrickDataDimensions
980         Записывает в PassParameters->IndirectionTextureDim значение IndirectionTextureDimensions
981         Записывает в PassParameters->FrameNumber значение NumTotalPassesToRender
982         Записывает в PassParameters->NumTotalBricks значение NumTotalBricks
983         Записывает в PassParameters->BrickBatchOffset значение StitchingBrickBatchOffset
984         Записывает в PassParameters->IndirectionTexture значение IndirectionTextureUAV
985         Записывает в PassParameters->MipLevel значение MipLevel
986         Записывает в PassParameters->VoxelizeVolume значение GraphBuilder.CreateUAV(GraphBuilder.RegisterExternalTexture(VoxelizationVolumeMips[MipLevel]))
987         Записывает в PassParameters->ValidityMask значение ValidityBrickDataUAV
988         Записывает в PassParameters->BrickRequests значение BrickRequests.UAV
989         Записывает в PassParameters->OutAmbientVector значение OutputBrickDataRDG.AmbientVector
990         Записывает в PassParameters->OutSHCoefficients0R значение OutputBrickDataRDG.SHCoefficients[0]
991         Записывает в PassParameters->OutSHCoefficients1R значение OutputBrickDataRDG.SHCoefficients[1]
992         Записывает в PassParameters->OutSHCoefficients0G значение OutputBrickDataRDG.SHCoefficients[2]
993         Записывает в PassParameters->OutSHCoefficients1G значение OutputBrickDataRDG.SHCoefficients[3]
994         Записывает в PassParameters->OutSHCoefficients0B значение OutputBrickDataRDG.SHCoefficients[4]
995         Записывает в PassParameters->OutSHCoefficients1B значение OutputBrickDataRDG.SHCoefficients[5]
996         Записывает в PassParameters->OutSkyBentNormal значение OutputBrickDataRDG.SkyBentNormal
997         Записывает в PassParameters->OutDirectionalLightShadowing значение OutputBrickDataRDG.DirectionalLightShadowing
999         Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("VolumetricLightmapCopyPaddingStrips %d bricks", StitchingBrickBatchSize), ComputeShader, PassParameters, FIntVector(StitchingBrickBatchSize, 1, 1))
1005     Цикл — for (int32 StitchingBrickBatchOffset = 0; StitchingBrickBatchOffset < NumTotalBricks; StitchingBrickBatchOffset += StitchingBrickBatchSize)
1007       Объявляет — TShaderMapRef<FFillInvalidCellCS> ComputeShader(GlobalShaderMap);
1009       Объявляет — FFillInvalidCellCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FFillInvalidCellCS::FParameters>();
1010       Записывает в PassParameters->BrickDataDimensions значение VolumetricLightmapData.BrickDataDimensions
1011       Записывает в PassParameters->IndirectionTextureDim значение IndirectionTextureDimensions
1012       Записывает в PassParameters->FrameNumber значение NumTotalPassesToRender
1013       Записывает в PassParameters->NumTotalBricks значение NumTotalBricks
1014       Записывает в PassParameters->BrickBatchOffset значение StitchingBrickBatchOffset
1015       Записывает в PassParameters->IndirectionTexture значение IndirectionTextureUAV
1016       Записывает в PassParameters->ValidityMask значение ValidityBrickDataUAV
1017       Записывает в PassParameters->BrickRequests значение BrickRequests.UAV
1018       Записывает в PassParameters->OutAmbientVector значение OutputBrickDataRDG.AmbientVector
1019       Записывает в PassParameters->OutSHCoefficients0R значение OutputBrickDataRDG.SHCoefficients[0]
1020       Записывает в PassParameters->OutSHCoefficients1R значение OutputBrickDataRDG.SHCoefficients[1]
1021       Записывает в PassParameters->OutSHCoefficients0G значение OutputBrickDataRDG.SHCoefficients[2]
1022       Записывает в PassParameters->OutSHCoefficients1G значение OutputBrickDataRDG.SHCoefficients[3]
1023       Записывает в PassParameters->OutSHCoefficients0B значение OutputBrickDataRDG.SHCoefficients[4]
1024       Записывает в PassParameters->OutSHCoefficients1B значение OutputBrickDataRDG.SHCoefficients[5]
1025       Записывает в PassParameters->OutSkyBentNormal значение OutputBrickDataRDG.SkyBentNormal
1026       Записывает в PassParameters->OutDirectionalLightShadowing значение OutputBrickDataRDG.DirectionalLightShadowing
1028       Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("VolumetricLightmapFillInvalidCell %d bricks", StitchingBrickBatchSize), ComputeShader, PassParameters, FIntVector(StitchingBrickBatchSize, 1, 1))
1033     Цикл — for (int32 StitchPass = 0; StitchPass < 2; StitchPass++)
1035       Цикл — for (int32 StitchingBrickBatchOffset = 0; StitchingBrickBatchOffset < NumTotalBricks; StitchingBrickBatchOffset += StitchingBrickBatchSize)
1037         Объявляет — TShaderMapRef<FStitchBorderCS> ComputeShader(GlobalShaderMap);
1039         Объявляет — FStitchBorderCS::FParameters* PassParameters = GraphBuilder.AllocParameters<FStitchBorderCS::FParameters>();
1040         Записывает в PassParameters->BrickDataDimensions значение VolumetricLightmapData.BrickDataDimensions
1041         Записывает в PassParameters->IndirectionTextureDim значение IndirectionTextureDimensions
1042         Записывает в PassParameters->FrameNumber значение NumTotalPassesToRender
1043         Записывает в PassParameters->NumTotalBricks значение NumTotalBricks
1044         Записывает в PassParameters->BrickBatchOffset значение StitchingBrickBatchOffset
1045         Записывает в PassParameters->IndirectionTexture значение IndirectionTextureUAV
1046         Записывает в PassParameters->ValidityMask значение ValidityBrickDataUAV
1047         Записывает в PassParameters->BrickRequests значение BrickRequests.UAV
1048         Записывает в PassParameters->OutAmbientVector значение OutputBrickDataRDG.AmbientVector
1049         Записывает в PassParameters->OutSHCoefficients0R значение OutputBrickDataRDG.SHCoefficients[0]
1050         Записывает в PassParameters->OutSHCoefficients1R значение OutputBrickDataRDG.SHCoefficients[1]
1051         Записывает в PassParameters->OutSHCoefficients0G значение OutputBrickDataRDG.SHCoefficients[2]
1052         Записывает в PassParameters->OutSHCoefficients1G значение OutputBrickDataRDG.SHCoefficients[3]
1053         Записывает в PassParameters->OutSHCoefficients0B значение OutputBrickDataRDG.SHCoefficients[4]
1054         Записывает в PassParameters->OutSHCoefficients1B значение OutputBrickDataRDG.SHCoefficients[5]
1055         Записывает в PassParameters->OutSkyBentNormal значение OutputBrickDataRDG.SkyBentNormal
1056         Записывает в PassParameters->OutDirectionalLightShadowing значение OutputBrickDataRDG.DirectionalLightShadowing
1058         Вызывает FComputeShaderUtils::AddPass(GraphBuilder, RDG_EVENT_NAME("VolumetricLightmapStitching %d bricks", StitchingBrickBatchSize), ComputeShader, PassParameters, FIntVector(StitchingBrickBatchSize, 1, 1))
1064   Обновляет SamplesTaken операцией += с BricksToCalcThisFrame
1066   Если (SamplesTaken >= NumTotalSamples)
1068     Выходит из ближайшего цикла или switch — break;
1072 Вызывает AccumulationBrickDataRDG.QueueTextureExtractions(GraphBuilder)
1073 Вызывает OutputBrickDataRDG.QueueTextureExtractions(GraphBuilder)
1075 Вызывает GraphBuilder.Execute()
1077 Вызывает AccumulationBrickDataRDG.DebugCheckInvariants()
1078 Вызывает OutputBrickDataRDG.DebugCheckInvariants()
1080 Если (IsRayTracingEnabled())
1082   Вызывает Scene->DestroyRayTracingScene()
```

<a id="sym-246185"></a>

## GPULightmass::FVolumetricLightmapRenderer::BackgroundTick::__anon96a7477c0402

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.cpp, строка 851 · function

```
GPULightmass::FVolumetricLightmapRenderer::BackgroundTick::__anon96a7477c0402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 851–857

```
844 Захват лямбды — [ PassParameters, RayGenShader, RayTracingPipelineState = Scene->RayTracingPipelineState, SBT = Scene->SBT, BricksToCalcThisFrame ]
852 Объявляет — FRHIBatchedShaderParameters& GlobalResources = RHICmdList.GetScratchShaderParameters();
853 Вызывает SetShaderParameters(GlobalResources, RayGenShader, *PassParameters)
855 Вызывает RHICmdList.RayTraceDispatch(RayTracingPipelineState, RayGenShader.GetRayTracingShader(), SBT, GlobalResources, BricksToCalcThisFrame * BrickSize * BrickSize * BrickSize, 1)
```

<a id="sym-246186"></a>

## GPULightmass::FVolumetricLightmapRenderer::FVolumetricLightmapRenderer

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.h, строка 19 · prototype

```
GPULightmass::FVolumetricLightmapRenderer::FVolumetricLightmapRenderer(FSceneRenderState * Scene)
```

[Разбор связанной реализации](symbols-0247.md#sym-246173)

<a id="sym-246187"></a>

## GPULightmass::FVolumetricLightmapRenderer::VoxelizeScene

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.h, строка 21 · prototype

```
void GPULightmass::FVolumetricLightmapRenderer::VoxelizeScene(FRHICommandListImmediate & RHICmdList)
```

Реализация для этой записи пока не установлена.

<a id="sym-246188"></a>

## GPULightmass::FVolumetricLightmapRenderer::BackgroundTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.h, строка 22 · prototype

```
void GPULightmass::FVolumetricLightmapRenderer::BackgroundTick(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0247.md#sym-246184)

<a id="sym-246189"></a>

## GPULightmass::FVolumetricLightmapRenderer::GetPrecomputedVolumetricLightmapForPreview

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmap.h, строка 24 · prototype

```
FPrecomputedVolumetricLightmap * GPULightmass::FVolumetricLightmapRenderer::GetPrecomputedVolumetricLightmapForPreview()
```

[Разбор связанной реализации](symbols-0247.md#sym-246174)

<a id="sym-246190"></a>

## IsSupportedVertexFactoryType

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 30 · prototype

```
bool IsSupportedVertexFactoryType(const FVertexFactoryType * VertexFactoryType)
```

Реализация для этой записи пока не установлена.

<a id="sym-246191"></a>

## FVLMVoxelizationVS::DECLARE_SHADER_TYPE

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 34 · prototype

```
FVLMVoxelizationVS::DECLARE_SHADER_TYPE(FVLMVoxelizationVS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-246192"></a>

## FVLMVoxelizationVS::FVLMVoxelizationVS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 38 · function

```
FVLMVoxelizationVS::FVLMVoxelizationVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 38–41

```
39 Инициализирует — : FMeshMaterialShader(Initializer)
40 Пустое тело функции.
```

<a id="sym-246193"></a>

## FVLMVoxelizationVS::FVLMVoxelizationVS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 43 · function

```
FVLMVoxelizationVS::FVLMVoxelizationVS()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-246194"></a>

## FVLMVoxelizationVS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 47 · function

```
bool FVLMVoxelizationVS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 47–53

```
49 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && IsSupportedVertexFactoryType(Parameters.VertexFactoryType) && Parameters.MaterialParameters.bIsSpecialEngineMaterial
```

<a id="sym-246195"></a>

## FVLMVoxelizationGS::DECLARE_SHADER_TYPE

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 58 · prototype

```
FVLMVoxelizationGS::DECLARE_SHADER_TYPE(FVLMVoxelizationGS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-246196"></a>

## FVLMVoxelizationGS::FVLMVoxelizationGS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 62 · function

```
FVLMVoxelizationGS::FVLMVoxelizationGS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 62–65

```
63 Инициализирует — : FMeshMaterialShader(Initializer)
64 Пустое тело функции.
```

<a id="sym-246197"></a>

## FVLMVoxelizationGS::FVLMVoxelizationGS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 67 · function

```
FVLMVoxelizationGS::FVLMVoxelizationGS()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-246198"></a>

## FVLMVoxelizationGS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 71 · function

```
bool FVLMVoxelizationGS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 71–77

```
73 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && IsSupportedVertexFactoryType(Parameters.VertexFactoryType) && Parameters.MaterialParameters.bIsSpecialEngineMaterial
```

<a id="sym-246199"></a>

## FVLMVoxelizationPS::DECLARE_SHADER_TYPE

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 82 · prototype

```
FVLMVoxelizationPS::DECLARE_SHADER_TYPE(FVLMVoxelizationPS,MeshMaterial)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-246200"></a>

## FVLMVoxelizationPS::FVLMVoxelizationPS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 86 · function

```
FVLMVoxelizationPS::FVLMVoxelizationPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 86–89

```
87 Инициализирует — : FMeshMaterialShader(Initializer)
88 Пустое тело функции.
```

<a id="sym-246201"></a>

## FVLMVoxelizationPS::FVLMVoxelizationPS

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 91 · function

```
FVLMVoxelizationPS::FVLMVoxelizationPS()
```

AST · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-246202"></a>

## FVLMVoxelizationPS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 95 · function

```
bool FVLMVoxelizationPS::ShouldCompilePermutation(const FMeshMaterialShaderPermutationParameters & Parameters)
```

AST · строки 95–101

```
97 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && IsSupportedVertexFactoryType(Parameters.VertexFactoryType) && Parameters.MaterialParameters.bIsSpecialEngineMaterial
```

<a id="sym-246203"></a>

## FVLMVoxelizationMeshProcessor::FVLMVoxelizationMeshProcessor

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 107 · function

```
FVLMVoxelizationMeshProcessor::FVLMVoxelizationMeshProcessor(const FScene * InScene,const FSceneView * InView,FMeshPassDrawListContext * InDrawListContext)
```

AST · строки 107–112

```
108 Инициализирует — : FMeshPassProcessor(TEXT("VLMVoxelization"), InScene, InView->GetFeatureLevel(), InView, InDrawListContext)
110 Вызывает DrawRenderState.SetDepthStencilState(TStaticDepthStencilState<false, CF_Always>::GetRHI())
111 Вызывает DrawRenderState.SetBlendState(TStaticBlendState<>::GetRHI())
```

<a id="sym-246204"></a>

## FVLMVoxelizationMeshProcessor::AddMeshBatch

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 114 · function

```
void FVLMVoxelizationMeshProcessor::AddMeshBatch(const FMeshBatch & RESTRICT MeshBatch,uint64 BatchElementMask,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,int32 StaticMeshId=-1)
```

AST · строки 114–128

```
116 Если (MeshBatch.bUseForMaterial && IsSupportedVertexFactoryType(MeshBatch.VertexFactory->GetType()))
118   Объявляет — const FMaterial& Material = MeshBatch.MaterialRenderProxy->GetIncompleteMaterialWithFallback(FeatureLevel);
120   Если (IsOpaqueBlendMode(Material) || Material.IsMasked())
122     Объявляет — const FMaterialRenderProxy& DefaultProxy = *UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy();
123     Объявляет — const FMaterial& DefaultMaterial = *DefaultProxy.GetMaterialNoFallback(FeatureLevel);
125     Вызывает Process(MeshBatch, BatchElementMask, StaticMeshId, PrimitiveSceneProxy, DefaultProxy, DefaultMaterial)
```

<a id="sym-246205"></a>

## FVLMVoxelizationMeshProcessor::Process

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 131 · function

```
bool FVLMVoxelizationMeshProcessor::Process(const FMeshBatch & MeshBatch,uint64 BatchElementMask,int32 StaticMeshId,const FPrimitiveSceneProxy * RESTRICT PrimitiveSceneProxy,const FMaterialRenderProxy & RESTRICT MaterialRenderProxy,const FMaterial & RESTRICT MaterialResource)
```

AST · строки 131–183

```
139 Объявляет — const FVertexFactory* VertexFactory = MeshBatch.VertexFactory;
141 Объявляет — FMaterialShaderTypes ShaderTypes;
142 Вызывает ShaderTypes.AddShaderType<FVLMVoxelizationVS>()
143 Вызывает ShaderTypes.AddShaderType<FVLMVoxelizationGS>()
144 Вызывает ShaderTypes.AddShaderType<FVLMVoxelizationPS>()
146 Объявляет — FMaterialShaders MaterialShaders;
148 Вызывает verify(MaterialResource.TryGetShaders(ShaderTypes, MeshBatch.VertexFactory->GetType(), MaterialShaders))
150 Объявляет — TMeshProcessorShaders< FVLMVoxelizationVS, FVLMVoxelizationPS, FVLMVoxelizationGS> Shaders;
155 Вызывает MaterialShaders.TryGetVertexShader(Shaders.VertexShader)
156 Вызывает MaterialShaders.TryGetGeometryShader(Shaders.GeometryShader)
157 Вызывает MaterialShaders.TryGetPixelShader(Shaders.PixelShader)
159 Объявляет — const FMeshDrawingPolicyOverrideSettings OverrideSettings = ComputeMeshOverrideSettings(MeshBatch);
160 Объявляет — ERasterizerFillMode MeshFillMode = ComputeMeshFillMode(MaterialResource, OverrideSettings);
161 Объявляет — ERasterizerCullMode MeshCullMode = CM_None;
163 Объявляет — FMeshMaterialShaderElementData ShaderElementData;
164 Вызывает ShaderElementData.InitializeMeshMaterialData(ViewIfDynamicMeshCommand, PrimitiveSceneProxy, MeshBatch, StaticMeshId, false)
166 Объявляет — FMeshDrawCommandSortKey SortKey{};
168 Вызывает BuildMeshDrawCommands( MeshBatch, BatchElementMask, PrimitiveSceneProxy, MaterialRenderProxy, MaterialResource, DrawRenderState, Shaders, MeshFillMode, MeshCullMode, SortKey, EMeshPassFeatures::Default, ShaderElementData)
182 Возвращает true
```

<a id="sym-246206"></a>

## FClearVolumeCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 191 · prototype

```
FClearVolumeCS::DECLARE_GLOBAL_SHADER(FClearVolumeCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246207"></a>

## FClearVolumeCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 192 · prototype

```
FClearVolumeCS::SHADER_USE_PARAMETER_STRUCT(FClearVolumeCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246208"></a>

## FClearVolumeCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 194 · function

```
bool FClearVolumeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 194–197

```
196 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246209"></a>

## FClearVolumeCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 199 · function

```
void FClearVolumeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246210"></a>

## FVoxelizeImportanceVolumeCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 212 · prototype

```
FVoxelizeImportanceVolumeCS::DECLARE_GLOBAL_SHADER(FVoxelizeImportanceVolumeCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246211"></a>

## FVoxelizeImportanceVolumeCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 213 · prototype

```
FVoxelizeImportanceVolumeCS::SHADER_USE_PARAMETER_STRUCT(FVoxelizeImportanceVolumeCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246212"></a>

## FVoxelizeImportanceVolumeCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 215 · function

```
bool FVoxelizeImportanceVolumeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 215–218

```
217 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246213"></a>

## FVoxelizeImportanceVolumeCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 220 · function

```
void FVoxelizeImportanceVolumeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246214"></a>

## FDownsampleVolumeCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 236 · prototype

```
FDownsampleVolumeCS::DECLARE_GLOBAL_SHADER(FDownsampleVolumeCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246215"></a>

## FDownsampleVolumeCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 237 · prototype

```
FDownsampleVolumeCS::SHADER_USE_PARAMETER_STRUCT(FDownsampleVolumeCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246216"></a>

## FDownsampleVolumeCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 239 · function

```
bool FDownsampleVolumeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 239–242

```
241 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246217"></a>

## FDownsampleVolumeCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 244 · function

```
void FDownsampleVolumeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246218"></a>

## FCountNumBricksCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 258 · prototype

```
FCountNumBricksCS::DECLARE_GLOBAL_SHADER(FCountNumBricksCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246219"></a>

## FCountNumBricksCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 259 · prototype

```
FCountNumBricksCS::SHADER_USE_PARAMETER_STRUCT(FCountNumBricksCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246220"></a>

## FCountNumBricksCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 261 · function

```
bool FCountNumBricksCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 261–264

```
263 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246221"></a>

## FCountNumBricksCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 266 · function

```
void FCountNumBricksCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246222"></a>

## FGatherBrickRequestsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 280 · prototype

```
FGatherBrickRequestsCS::DECLARE_GLOBAL_SHADER(FGatherBrickRequestsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246223"></a>

## FGatherBrickRequestsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 281 · prototype

```
FGatherBrickRequestsCS::SHADER_USE_PARAMETER_STRUCT(FGatherBrickRequestsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246224"></a>

## FGatherBrickRequestsCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 283 · function

```
bool FGatherBrickRequestsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 283–286

```
285 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246225"></a>

## FGatherBrickRequestsCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 288 · function

```
void FGatherBrickRequestsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246226"></a>

## FWriteSortedBrickRequestsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 307 · prototype

```
FWriteSortedBrickRequestsCS::DECLARE_GLOBAL_SHADER(FWriteSortedBrickRequestsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246227"></a>

## FWriteSortedBrickRequestsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 308 · prototype

```
FWriteSortedBrickRequestsCS::SHADER_USE_PARAMETER_STRUCT(FWriteSortedBrickRequestsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246228"></a>

## FWriteSortedBrickRequestsCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 310 · function

```
bool FWriteSortedBrickRequestsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 310–313

```
312 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246229"></a>

## FWriteSortedBrickRequestsCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 315 · function

```
void FWriteSortedBrickRequestsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246230"></a>

## FPermuteVoxelizeVolumeCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 331 · prototype

```
FPermuteVoxelizeVolumeCS::DECLARE_GLOBAL_SHADER(FPermuteVoxelizeVolumeCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246231"></a>

## FPermuteVoxelizeVolumeCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 332 · prototype

```
FPermuteVoxelizeVolumeCS::SHADER_USE_PARAMETER_STRUCT(FPermuteVoxelizeVolumeCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246232"></a>

## FPermuteVoxelizeVolumeCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 334 · function

```
bool FPermuteVoxelizeVolumeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 334–337

```
336 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246233"></a>

## FPermuteVoxelizeVolumeCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 339 · function

```
void FPermuteVoxelizeVolumeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246234"></a>

## FSplatVolumeCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 353 · prototype

```
FSplatVolumeCS::DECLARE_GLOBAL_SHADER(FSplatVolumeCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246235"></a>

## FSplatVolumeCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 354 · prototype

```
FSplatVolumeCS::SHADER_USE_PARAMETER_STRUCT(FSplatVolumeCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246236"></a>

## FSplatVolumeCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 356 · function

```
bool FSplatVolumeCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 356–359

```
358 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246237"></a>

## FSplatVolumeCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 361 · function

```
void FSplatVolumeCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246238"></a>

## FStitchBorderCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 378 · prototype

```
FStitchBorderCS::DECLARE_GLOBAL_SHADER(FStitchBorderCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246239"></a>

## FStitchBorderCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 379 · prototype

```
FStitchBorderCS::SHADER_USE_PARAMETER_STRUCT(FStitchBorderCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246240"></a>

## FStitchBorderCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 381 · function

```
bool FStitchBorderCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 381–384

```
383 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246241"></a>

## FStitchBorderCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 386 · function

```
void FStitchBorderCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246242"></a>

## FCopyPaddingStripsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 414 · prototype

```
FCopyPaddingStripsCS::DECLARE_GLOBAL_SHADER(FCopyPaddingStripsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246243"></a>

## FCopyPaddingStripsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 415 · prototype

```
FCopyPaddingStripsCS::SHADER_USE_PARAMETER_STRUCT(FCopyPaddingStripsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246244"></a>

## FCopyPaddingStripsCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 417 · function

```
bool FCopyPaddingStripsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 417–420

```
419 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246245"></a>

## FCopyPaddingStripsCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 422 · function

```
void FCopyPaddingStripsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246246"></a>

## FFillInvalidCellCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 452 · prototype

```
FFillInvalidCellCS::DECLARE_GLOBAL_SHADER(FFillInvalidCellCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246247"></a>

## FFillInvalidCellCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 453 · prototype

```
FFillInvalidCellCS::SHADER_USE_PARAMETER_STRUCT(FFillInvalidCellCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246248"></a>

## FFillInvalidCellCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 455 · function

```
bool FFillInvalidCellCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 455–458

```
457 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246249"></a>

## FFillInvalidCellCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 460 · function

```
void FFillInvalidCellCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246250"></a>

## FFinalizeBrickResultsCS::DECLARE_GLOBAL_SHADER

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 488 · prototype

```
FFinalizeBrickResultsCS::DECLARE_GLOBAL_SHADER(FFinalizeBrickResultsCS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-246251"></a>

## FFinalizeBrickResultsCS::SHADER_USE_PARAMETER_STRUCT

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 489 · prototype

```
FFinalizeBrickResultsCS::SHADER_USE_PARAMETER_STRUCT(FFinalizeBrickResultsCS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-246252"></a>

## FFinalizeBrickResultsCS::ShouldCompilePermutation

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 491 · function

```
bool FFinalizeBrickResultsCS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 491–494

```
493 Возвращает EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData) && ShouldCompileRayTracingShadersForProject(Parameters.Platform) && IsPCPlatform(Parameters.Platform)
```

<a id="sym-246253"></a>

## FFinalizeBrickResultsCS::ModifyCompilationEnvironment

Plugins/Experimental/GPULightmass/Source/GPULightmass/Private/VolumetricLightmapVoxelization.h, строка 496 · function

```
void FFinalizeBrickResultsCS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Передаёт управление OutEnvironment.CompilerFlags.Add с аргументами CFLAG_ForceDXC. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC)
```

<a id="sym-246254"></a>

## FGPULightmassModule::RunSelfTests

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 13 · prototype

```
void FGPULightmassModule::RunSelfTests()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 27](symbols-0246.md#sym-245592)

<a id="sym-246255"></a>

## FGPULightmassModule::StartupModule

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 16 · prototype

```
void FGPULightmassModule::StartupModule()
```

[Разбор связанной реализации](symbols-0246.md#sym-245592)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-246256"></a>

## FGPULightmassModule::ShutdownModule

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 17 · prototype

```
void FGPULightmassModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0246.md#sym-245593)

<a id="sym-246257"></a>

## FGPULightmassModule::GetStaticLightingSystemForWorld

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 19 · prototype

```
IStaticLightingSystem * FGPULightmassModule::GetStaticLightingSystemForWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0246.md#sym-245597)

<a id="sym-246258"></a>

## FGPULightmassModule::IsStaticLightingSystemRunning

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 20 · prototype

```
bool FGPULightmassModule::IsStaticLightingSystemRunning()
```

[Разбор связанной реализации](symbols-0246.md#sym-245599)

<a id="sym-246259"></a>

## FGPULightmassModule::EditorTick

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 21 · prototype

```
void FGPULightmassModule::EditorTick()
```

[Разбор связанной реализации](symbols-0246.md#sym-245598)

<a id="sym-246260"></a>

## FGPULightmassModule::CreateGPULightmassForWorld

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 23 · prototype

```
class:FGPULightmass * FGPULightmassModule::CreateGPULightmassForWorld(UWorld * InWorld,class UGPULightmassSettings * Settings)
```

[Разбор связанной реализации](symbols-0246.md#sym-245594)

<a id="sym-246261"></a>

## FGPULightmassModule::RemoveGPULightmassFromWorld

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 24 · prototype

```
void FGPULightmassModule::RemoveGPULightmassFromWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0246.md#sym-245595)

<a id="sym-246262"></a>

## FGPULightmassModule::IsRealtimeOn

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 26 · prototype

```
bool FGPULightmassModule::IsRealtimeOn()
```

[Разбор связанной реализации](symbols-0246.md#sym-245600)

<a id="sym-246263"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassModule.h, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGPULightmass,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-246264"></a>

## UGPULightmassSettings::ApplyImmediateSettingsToRunningInstances

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 134 · prototype

```
void UGPULightmassSettings::ApplyImmediateSettingsToRunningInstances()
```

[Разбор связанной реализации](symbols-0246.md#sym-245602)

<a id="sym-246265"></a>

## UGPULightmassSettings::PostEditChangeProperty

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 137 · prototype

```
void UGPULightmassSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0246.md#sym-245603)

<a id="sym-246266"></a>

## UGPULightmassSettings::CanEditChange

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 138 · prototype

```
bool UGPULightmassSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0246.md#sym-245604)

<a id="sym-246267"></a>

## AGPULightmassSettingsActor::ActorTypeIsMainWorldOnly

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 148 · function

```
bool AGPULightmassSettingsActor::ActorTypeIsMainWorldOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–148

```
148 Возвращает true
```

<a id="sym-246268"></a>

## UGPULightmassSubsystem::PostInitialize

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 161 · prototype

```
void UGPULightmassSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0246.md#sym-245605)

<a id="sym-246269"></a>

## UGPULightmassSubsystem::GetSettings

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 164 · prototype

```
UGPULightmassSettings * UGPULightmassSubsystem::GetSettings()
```

[Разбор связанной реализации](symbols-0246.md#sym-245611)

<a id="sym-246270"></a>

## UGPULightmassSubsystem::Launch

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 167 · prototype

```
void UGPULightmassSubsystem::Launch()
```

[Разбор связанной реализации](symbols-0246.md#sym-245607)

<a id="sym-246271"></a>

## UGPULightmassSubsystem::Stop

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 170 · prototype

```
void UGPULightmassSubsystem::Stop()
```

[Разбор связанной реализации](symbols-0246.md#sym-245608)

<a id="sym-246272"></a>

## UGPULightmassSubsystem::IsRunning

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 173 · prototype

```
bool UGPULightmassSubsystem::IsRunning()
```

[Разбор связанной реализации](symbols-0246.md#sym-245609)

<a id="sym-246273"></a>

## UGPULightmassSubsystem::StartRecordingVisibleTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 176 · prototype

```
void UGPULightmassSubsystem::StartRecordingVisibleTiles()
```

[Разбор связанной реализации](symbols-0246.md#sym-245612)

<a id="sym-246274"></a>

## UGPULightmassSubsystem::EndRecordingVisibleTiles

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 179 · prototype

```
void UGPULightmassSubsystem::EndRecordingVisibleTiles()
```

[Разбор связанной реализации](symbols-0246.md#sym-245613)

<a id="sym-246275"></a>

## UGPULightmassSubsystem::GetPercentage

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 182 · prototype

```
int32 UGPULightmassSubsystem::GetPercentage()
```

[Разбор связанной реализации](symbols-0246.md#sym-245614)

<a id="sym-246276"></a>

## UGPULightmassSubsystem::SetRealtime

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 185 · prototype

```
void UGPULightmassSubsystem::SetRealtime(bool bInRealtime)
```

[Разбор связанной реализации](symbols-0246.md#sym-245615)

<a id="sym-246277"></a>

## UGPULightmassSubsystem::Save

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 188 · prototype

```
void UGPULightmassSubsystem::Save()
```

[Разбор связанной реализации](symbols-0246.md#sym-245616)

<a id="sym-246278"></a>

## UGPULightmassSubsystem::OnLightBuildEnded

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 191 · function

```
FSimpleMulticastDelegate & UGPULightmassSubsystem::OnLightBuildEnded()
```

Границы Ctags · строки 191–194

```
193 Возвращает LightBuildEnded
```

<a id="sym-246279"></a>

## UGPULightmassSubsystem::GetSettingsActor

Plugins/Experimental/GPULightmass/Source/GPULightmass/Public/GPULightmassSettings.h, строка 197 · prototype

```
AGPULightmassSettingsActor * UGPULightmassSubsystem::GetSettingsActor()
```

[Разбор связанной реализации](symbols-0246.md#sym-245610)

<a id="sym-246280"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 36 · prototype

```
IMPLEMENT_MODULE(FGPULightmassEditorModule,GPULightmassEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-246281"></a>

## __anonceddf1080102

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 47 · function

```
__anonceddf1080102
```

Лямбда AST · строки 47–59

```
47 Захват лямбды — []
48 Объявляет — FGPULightmassEditorModule* LightmassModule = FModuleManager::Get().GetModulePtr<FGPULightmassEditorModule>("GPULightmass");
49 Если (LightmassModule)
51   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
53     Если (!World->GetSubsystem<UGPULightmassSubsystem>()->IsRunning())
55       Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->Launch()
```

<a id="sym-246282"></a>

## IsRenderDocPresent

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 61 · function

```
bool IsRenderDocPresent()
```

AST · строки 61–71

```
63 Ветка препроцессора — #if PLATFORM_WINDOWS
65   Объявляет — static HMODULE RenderDocDLLHandle = GetModuleHandleW(L"renderdoc.dll");
66   Возвращает RenderDocDLLHandle != nullptr
67   Ветка препроцессора — #else
69     Возвращает false
```

<a id="sym-246283"></a>

## IsCurrentRHIRayTracingCapable

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 73 · function

```
bool IsCurrentRHIRayTracingCapable()
```

AST · строки 73–83

```
75 Выбор ветви — switch(RHIGetInterfaceType())
77   Ветка ERHIInterfaceType::D3D12
78   Ветка ERHIInterfaceType::Vulkan
79     Возвращает true
80   Ветка default
81     Возвращает false
```

<a id="sym-246284"></a>

## GetRayTracingDisabledReason

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 103 · function

```
ERayTracingDisabledReason GetRayTracingDisabledReason(EShaderPlatform ShaderPlatform)
```

AST · строки 103–138

```
105 Если (IsRayTracingEnabled(ShaderPlatform))
107   Возвращает ERayTracingDisabledReason::OK
110 Объявляет — static IConsoleVariable* RayTracingCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing"));
111 Если (RayTracingCVar->GetInt() == 0)
113   Возвращает ERayTracingDisabledReason::DISABLED_BY_PROJECT_SETTINGS
116 Если (!RHISupportsRayTracing(ShaderPlatform))
118   Возвращает ERayTracingDisabledReason::INCOMPATIBLE_SHADER_PLATFORM
121 Иначе
121   Если (RHISupportsRayTracing(ShaderPlatform) && (GRayTracingPlatformMask[(int)ShaderPlatform]) == 0)
123     Возвращает ERayTracingDisabledReason::DISABLED_BY_TARGET_PLATFORM
126 Если (!IsCurrentRHIRayTracingCapable())
128   Возвращает ERayTracingDisabledReason::INCAPABLE_RHI
131 Если (IsRenderDocPresent())
133   Возвращает ERayTracingDisabledReason::INCOMPATIBLE_PLUGIN
137 Возвращает ERayTracingDisabledReason::INCAPABLE_HARDWARE
```

<a id="sym-246285"></a>

## GetRayTracingDisabledReason

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 140 · function

```
ERayTracingDisabledReason GetRayTracingDisabledReason()
```

AST · строки 140–151

```
142 Объявляет — ERayTracingDisabledReason RayTracingStatus = ERayTracingDisabledReason::INCAPABLE_HARDWARE;
143 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
145   Если (World->Scene)
147     Записывает в RayTracingStatus значение GetRayTracingDisabledReason(World->Scene->GetShaderPlatform())
150 Возвращает RayTracingStatus
```

<a id="sym-246286"></a>

## GenerateRayTracingDisabledReasonMessage

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 153 · function

```
FText GenerateRayTracingDisabledReasonMessage(ERayTracingDisabledReason Reason)
```

AST · строки 153–176

```
155 Выбор ветви — switch (Reason)
157   Ветка ERayTracingDisabledReason::DISABLED_BY_PROJECT_SETTINGS
158     Возвращает LOCTEXT("GPULightmassHWRayTracingDisabled", "GPU Lightmass requires 'Support Hardware Ray Tracing' enabled in your project settings.")
160   Ветка ERayTracingDisabledReason::DISABLED_BY_TARGET_PLATFORM
161   Ветка ERayTracingDisabledReason::INCOMPATIBLE_SHADER_PLATFORM
162     Возвращает LOCTEXT("GPULightmassHWRayTracingDisabledByPlatformSettings", "GPU Lightmass requires hardware ray tracing which is disabled by some of your project settings (an incompatible shader platform (eg. ES3.1) is enabled and active, or disabled on your current target platform).")
164   Ветка ERayTracingDisabledReason::INCAPABLE_RHI
165     Возвращает LOCTEXT("GPULightmassHWRayTracingDisabledRHI", "GPU Lightmass requires hardware ray tracing which is not supported by the current RHI.")
167   Ветка ERayTracingDisabledReason::INCOMPATIBLE_PLUGIN
168     Возвращает LOCTEXT("GPULightmassHWRayTracingDisabledPossiblyByRenderDoc", "GPU Lightmass requires hardware ray tracing support which is disabled by an incompatible plugin, possibly RenderDoc.")
170   Ветка ERayTracingDisabledReason::INCAPABLE_HARDWARE
171     Возвращает LOCTEXT("GPULightmassHWRayTracingDisabledGPU", "GPU Lightmass requires hardware ray tracing which isn't supported by your GPU.")
173   Ветка default
174     Возвращает FText()
```

<a id="sym-246287"></a>

## IsPathTracingEnabled

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 178 · function

```
bool IsPathTracingEnabled()
```

AST · строки 178–182

```
180 Объявляет — static const auto CVarPathTracing = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.PathTracing"));
181 Возвращает CVarPathTracing && CVarPathTracing->GetValueOnAnyThread() > 0
```

<a id="sym-246288"></a>

## FGPULightmassEditorModule::StartupModule

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 184 · function

```
void FGPULightmassEditorModule::StartupModule()
```

AST · строки 184–206

```
186 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
187 Вызывает LevelEditorModule.OnTabManagerChanged().AddRaw(this, &FGPULightmassEditorModule::RegisterTabSpawner)
188 Вызывает LevelEditorModule.OnMapChanged().AddRaw(this, &FGPULightmassEditorModule::OnMapChanged)
189 Объявляет — auto BuildMenuExtender = FLevelEditorModule::FLevelEditorMenuExtender::CreateRaw(this, &FGPULightmassEditorModule::OnExtendLevelEditorBuildMenu);
190 Вызывает LevelEditorModule.GetAllLevelEditorToolbarBuildMenuExtenders().Add(BuildMenuExtender)
192 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Build");
193 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("LevelEditorLighting");
195 Объявляет — FUIAction ActionOpenGPULightmassSettingsTab(FExecuteAction::CreateLambda([]() { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->TryInvokeTab(GPULightmassSettingsTabName); }), FCanExecuteAction());
201 Объявляет — FToolMenuEntry& Entry = Section.AddMenuEntry(NAME_None, LOCTEXT("GPULightmassSettingsTitle", "GPU Lightmass"), LOCTEXT("OpensGPULightmassSettings", "Opens GPU Lightmass settings tab."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Level.LightingScenarioIcon16x"), ActionOpenGPULightmassSettingsTab, EUserInterfaceActionType::Button);
```

<a id="sym-246289"></a>

## FGPULightmassEditorModule::StartupModule::__anonceddf1080202

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 195 · function

```
FGPULightmassEditorModule::StartupModule::__anonceddf1080202()
```

Лямбда AST · строки 195–199

```
195 Захват лямбды — []
196 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
197 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
198 Вызывает LevelEditorTabManager->TryInvokeTab(GPULightmassSettingsTabName)
```

<a id="sym-246290"></a>

## FGPULightmassEditorModule::ShutdownModule

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 208 · function

```
void FGPULightmassEditorModule::ShutdownModule()
```

AST · строки 208–210

```
209 Пустое тело функции.
```

<a id="sym-246291"></a>

## FGPULightmassEditorModule::RegisterTabSpawner

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 212 · function

```
void FGPULightmassEditorModule::RegisterTabSpawner()
```

AST · строки 212–222

```
214 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
215 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
217 Вызывает LevelEditorTabManager->RegisterTabSpawner(GPULightmassSettingsTabName, FOnSpawnTab::CreateRaw(this, &FGPULightmassEditorModule::SpawnSettingsTab)) .SetDisplayName(LOCTEXT("GPULightmassSettingsTitle", "GPU Lightmass")) //.SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Level.LightingScenarioIcon16x")) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-246292"></a>

## FGPULightmassEditorModule::SpawnSettingsTab

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 224 · function

```
TSharedRef<SDockTab> FGPULightmassEditorModule::SpawnSettingsTab(const FSpawnTabArgs & Args)
```

AST · строки 224–459

```
226 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
227 Объявляет — FDetailsViewArgs DetailsViewArgs;
228 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
229 Записывает в DetailsViewArgs.NotifyHook значение GUnrealEd
231 Записывает в SettingsView значение PropPlugin.CreateDetailView(DetailsViewArgs)
233 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
235   Если (World->GetSubsystem<UGPULightmassSubsystem>())
237     Вызывает SettingsView->SetObject(World->GetSubsystem<UGPULightmassSubsystem>()->GetSettings())
241 Возвращает SNew(SDockTab) .Label(NSLOCTEXT("GPULightmass", "GPULightmassSettingsTabTitle", "GPU Lightmass")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(12.0f, 8.0f) [ // Start Build SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 8.f, 0.0f) [ SNew(SPrimaryButton) .Icon(FAppStyle::Get().GetBrush("EditorViewport.LightingOnlyMode")) .Text_Lambda( []() { return FGPULightmassEditorModule::IsBakeWhatYouSeeMode() ? LOCTEXT("GPULightmassSettingsStartInteractive", "Start Building Lighting") : LOCTEXT("GPULightmassSettingsStartFull", "Build Lighting"); }) .IsEnabled_Lambda( []() { return (GetRayTracingDisabledReason() == ERayTracingDisabledReason::OK) && IsStaticLightingAllowed() && IsPathTracingEnabled(); }) .Visibility_Lambda([](){ return IsRunning() ? EVisibility::Collapsed : EVisibility::Visible; }) .OnClicked_Raw(this, &FGPULightmassEditorModule::OnStartClicked) ] // Save and Stop Building +SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.f, 0.0f) .AutoWidth() [ SNew(SPrimaryButton) .Icon(FAppStyle::Get().GetBrush("EditorViewport.LightingOnlyMode")) .Text(LOCTEXT("GPULightmassSettingsSaveAndStop", "Save And Stop Building")) .Visibility_Lambda([](){ return IsRunning() && IsBakeWhatYouSeeMode() ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked_Raw(this, &FGPULightmassEditorModule::OnSaveAndStopClicked) ] // Cancel Build +SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.f, 0.0f) .AutoWidth() [ SNew(SNegativeActionButton) .Visibility_Lambda([](){ return IsRunning() ? EVisibility::Visible: EVisibility::Collapsed; }) .OnClicked_Raw(this, &FGPULightmassEditorModule::OnCancelClicked) .Text(LOCTEXT("GPULightmassSettingsCancel", "Cancel Build")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SBox) .ToolTipText(LOCTEXT("GPULightmassSettingsRealtimeToggleTooltip", "GPU Lightmass runs in slow mode when the viewport is realtime to avoid freezing. Uncheck Viewport Realtime to get full speed.")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0, 0, 2, 0) [ SNew(SCheckBox) .IsChecked_Lambda( [] () { return FGPULightmassEditorModule::IsRealtimeOn() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda( [] (ECheckBoxState NewState) { if (GCurrentLevelEditingViewportClient) { GCurrentLevelEditingViewportClient->SetRealtime( NewState == ECheckBoxState::Checked ); } }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0, 0, 4, 0) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("EditorViewport.ToggleRealTime"))) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0, 0, 2, 0) [ SNew(STextBlock) .Text(LOCTEXT("GPULightmassRealtimeEnabled", "Realtime Viewport")) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.0f, 4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(0, 0, 4, 0) [ SNew(SImage) .Image_Lambda([this]() -> const FSlateBrush* { // Error if (Message.Severity <= ELogVerbosity::Error) { return FAppStyle::GetBrush(TEXT("Icons.ErrorWithColor")); } // Warning if (Message.Severity == ELogVerbosity::Warning) { return FAppStyle::GetBrush(TEXT("Icons.WarningWithColor")); } // Info return FAppStyle::GetBrush(TEXT("Icons.InfoWithColor")); }) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Fill) .Padding(0, 0, 2, 0) [ SAssignNew(MessageWidget, STextBlock) .AutoWrapText(true) .Text_Lambda( [this]() -> FText { Message.Severity = ELogVerbosity::Error; // Default to error ERayTracingDisabledReason RayTracingStatus = GetRayTracingDisabledReason(); if (RayTracingStatus != ERayTracingDisabledReason::OK) { Message.Text = GenerateRayTracingDisabledReasonMessage(RayTracingStatus); return Message.Text; } else if (!IsStaticLightingAllowed()) { Message.Text = LOCTEXT("GPULightmassAllowStaticLightingDisabled", "GPU Lightmass requires Allow Static Lighting enabled in the project settings."); return Message.Text; } else if (!IsPathTracingEnabled()) { Message.Text = LOCTEXT("GPULightmassPathTracingDisabled", "GPU Lightmass requires Path Tracing enabled in the project settings."); return Message.Text; } // Message is info unless issue found later Message.Severity = ELogVerbosity::Display; // Ready static FText ReadyMsg = FText(LOCTEXT("GPULightmassReady", "GPU Lightmass is ready.")); // Ready, BWYS static FText BWYSReadyMsg = FText(LOCTEXT("GPULightmassReadyBWYS", "GPU Lightmass is ready. Lighting will rebuild continuously in Bake What You See mode until saved or canceled.")); // Ready, BWYS+RT OFF Warning static FText RtOffBWYSWarningMsg = LOCTEXT("GPULightmassSpeedReadyRTWarning", "Building Lighting when using Bake What You See Mode will automatically enable Viewport Realtime to start building. Lighting will rebuild continuously in Bake What You See mode until saved or canceled."); // Building FULL + RT Off Warning UWorld* World = GEditor->GetEditorWorldContext().World(); FText BuildingMsg = FText::Format(LOCTEXT("GPULightmassBuildingLighting", "GPU Lightmass is building lighting for {0}."), FText::FromString(World->GetActiveLightingScenario() ? World->GetActiveLightingScenario()->GetOuter()->GetName() : World->GetName())); // Building FULL + RT ON Warning static FText BuildingFullRTOnMsg = LOCTEXT("GPULightmassBuildingFullRTOn", "GPU Lightmass runs in slow mode when the viewport is realtime to avoid freezing. Uncheck Viewport Realtime to get full speed."); // Building BWYS + RT ON Warning static FText BuildingRTOnMsg = LOCTEXT("GPULightmassBuildingInteractiveRTOn", "Disable Viewport Realtime to speed up building."); // Building BWYS + RT OFF Warning static FText BuidlingRTOffMsg = LOCTEXT("GPULightmassBuildingInteractiveRTOff", "Re-enable Viewport Realtime to preview lighting.  Enabling Viewport Realtime will slow down building, to avoid freezing."); bool bIsRunning = IsRunning(); bool bIsInteractive = IsBakeWhatYouSeeMode(); bool bIsRealtime = IsRealtimeOn(); if (bIsRunning) { if (bIsInteractive) { // Both messages below are considered warnings Message.Severity = ELogVerbosity::Warning; Message.Text = bIsRealtime ? BuildingRTOnMsg : BuidlingRTOffMsg; return Message.Text; } Message.Severity = bIsRealtime ? ELogVerbosity::Warning : ELogVerbosity::Display; Message.Text = bIsRealtime ? BuildingFullRTOnMsg : BuildingMsg; return Message.Text; } else if (bIsInteractive) { // Both messages below are considered warnings Message.Severity = ELogVerbosity::Warning; Message.Text = bIsRealtime ? BWYSReadyMsg : RtOffBWYSWarningMsg; return Message.Text; } Message.Severity = bIsRealtime ? ELogVerbosity::Warning : ELogVerbosity::Display; Message.Text = bIsRealtime ? BuildingFullRTOnMsg : ReadyMsg; return Message.Text; }) ] ] + SVerticalBox::Slot() [ SettingsView.ToSharedRef() ] ]
```

<a id="sym-246293"></a>

## FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080302

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 258 · function

```
FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080302()
```

Лямбда AST · строки 258–262

```
257 Захват лямбды — []
259 Возвращает FGPULightmassEditorModule::IsBakeWhatYouSeeMode() ? LOCTEXT("GPULightmassSettingsStartInteractive", "Start Building Lighting") : LOCTEXT("GPULightmassSettingsStartFull", "Build Lighting")
```

<a id="sym-246294"></a>

## FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080402

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 263 · function

```
FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080402()
```

Лямбда AST · строки 263–265

```
263 Захват лямбды — []
264 Возвращает (GetRayTracingDisabledReason() == ERayTracingDisabledReason::OK) && IsStaticLightingAllowed() && IsPathTracingEnabled()
```

<a id="sym-246295"></a>

## FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080502

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 266 · function

```
FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080502()
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — []
266 Возвращает IsRunning() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-246296"></a>

## FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080602

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 278 · function

```
FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080602()
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — []
278 Возвращает IsRunning() && IsBakeWhatYouSeeMode() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-246297"></a>

## FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080702

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 288 · function

```
FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080702()
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — []
288 Возвращает IsRunning() ? EVisibility::Visible: EVisibility::Collapsed
```

<a id="sym-246298"></a>

## FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080802

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 306 · function

```
FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080802()
```

Лямбда AST · строки 306–306

```
306 Захват лямбды — []
306 Возвращает FGPULightmassEditorModule::IsRealtimeOn() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-246299"></a>

## FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080902

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 308 · function

```
FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080902(ECheckBoxState NewState)
```

Лямбда AST · строки 308–313

```
307 Захват лямбды — []
309 Если (GCurrentLevelEditingViewportClient)
311   Вызывает GCurrentLevelEditingViewportClient->SetRealtime( NewState == ECheckBoxState::Checked )
```

<a id="sym-246300"></a>

## FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080a02

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 351 · function

```
const FSlateBrush * FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080a02()
```

Лямбда AST · строки 351–366

```
350 Захват лямбды — [this]
353 Если (Message.Severity <= ELogVerbosity::Error)
355   Возвращает FAppStyle::GetBrush(TEXT("Icons.ErrorWithColor"))
359 Если (Message.Severity == ELogVerbosity::Warning)
361   Возвращает FAppStyle::GetBrush(TEXT("Icons.WarningWithColor"))
365 Возвращает FAppStyle::GetBrush(TEXT("Icons.InfoWithColor"))
```

<a id="sym-246301"></a>

## FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080b02

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 377 · function

```
FText FGPULightmassEditorModule::SpawnSettingsTab::__anonceddf1080b02()
```

Лямбда AST · строки 377–450

```
376 Захват лямбды — [this]
378 Записывает в Message.Severity значение ELogVerbosity::Error
380 Объявляет — ERayTracingDisabledReason RayTracingStatus = GetRayTracingDisabledReason();
381 Если (RayTracingStatus != ERayTracingDisabledReason::OK)
383   Записывает в Message.Text значение GenerateRayTracingDisabledReasonMessage(RayTracingStatus)
384   Возвращает Message.Text
386 Иначе
386   Если (!IsStaticLightingAllowed())
388     Записывает в Message.Text значение LOCTEXT("GPULightmassAllowStaticLightingDisabled", "GPU Lightmass requires Allow Static Lighting enabled in the project settings.")
389     Возвращает Message.Text
391   Иначе
391     Если (!IsPathTracingEnabled())
393       Записывает в Message.Text значение LOCTEXT("GPULightmassPathTracingDisabled", "GPU Lightmass requires Path Tracing enabled in the project settings.")
394       Возвращает Message.Text
398 Записывает в Message.Severity значение ELogVerbosity::Display
401 Объявляет — static FText ReadyMsg = FText(LOCTEXT("GPULightmassReady", "GPU Lightmass is ready."));
404 Объявляет — static FText BWYSReadyMsg = FText(LOCTEXT("GPULightmassReadyBWYS", "GPU Lightmass is ready. Lighting will rebuild continuously in Bake What You See mode until saved or canceled."));
407 Объявляет — static FText RtOffBWYSWarningMsg = LOCTEXT("GPULightmassSpeedReadyRTWarning", "Building Lighting when using Bake What You See Mode will automatically enable Viewport Realtime to start building. Lighting will rebuild continuously in Bake What You See mode until saved or canceled.");
410 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
411 Объявляет — FText BuildingMsg = FText::Format(LOCTEXT("GPULightmassBuildingLighting", "GPU Lightmass is building lighting for {0}."), FText::FromString(World->GetActiveLightingScenario() ? World->GetActiveLightingScenario()->GetOuter()->GetName() : World->GetName()));
414 Объявляет — static FText BuildingFullRTOnMsg = LOCTEXT("GPULightmassBuildingFullRTOn", "GPU Lightmass runs in slow mode when the viewport is realtime to avoid freezing. Uncheck Viewport Realtime to get full speed.");
417 Объявляет — static FText BuildingRTOnMsg = LOCTEXT("GPULightmassBuildingInteractiveRTOn", "Disable Viewport Realtime to speed up building.");
420 Объявляет — static FText BuidlingRTOffMsg = LOCTEXT("GPULightmassBuildingInteractiveRTOff", "Re-enable Viewport Realtime to preview lighting.  Enabling Viewport Realtime will slow down building, to avoid freezing.");
422 Объявляет — bool bIsRunning = IsRunning();
423 Объявляет — bool bIsInteractive = IsBakeWhatYouSeeMode();
424 Объявляет — bool bIsRealtime = IsRealtimeOn();
425 Если (bIsRunning)
427   Если (bIsInteractive)
430     Записывает в Message.Severity значение ELogVerbosity::Warning
431     Записывает в Message.Text значение bIsRealtime ? BuildingRTOnMsg : BuidlingRTOffMsg
432     Возвращает Message.Text
435   Записывает в Message.Severity значение bIsRealtime ? ELogVerbosity::Warning : ELogVerbosity::Display
436   Записывает в Message.Text значение bIsRealtime ? BuildingFullRTOnMsg : BuildingMsg
437   Возвращает Message.Text
439 Иначе
439   Если (bIsInteractive)
442     Записывает в Message.Severity значение ELogVerbosity::Warning
443     Записывает в Message.Text значение bIsRealtime ? BWYSReadyMsg : RtOffBWYSWarningMsg
444     Возвращает Message.Text
447 Записывает в Message.Severity значение bIsRealtime ? ELogVerbosity::Warning : ELogVerbosity::Display
448 Записывает в Message.Text значение bIsRealtime ? BuildingFullRTOnMsg : ReadyMsg
449 Возвращает Message.Text
```

<a id="sym-246302"></a>

## FGPULightmassEditorModule::UpdateSettingsTab

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 461 · function

```
void FGPULightmassEditorModule::UpdateSettingsTab()
```

AST · строки 461–467

```
463 Если (SettingsView.IsValid())
465   Вызывает SettingsView->ForceRefresh()
```

<a id="sym-246303"></a>

## FGPULightmassEditorModule::IsBakeWhatYouSeeMode

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 469 · function

```
bool FGPULightmassEditorModule::IsBakeWhatYouSeeMode()
```

AST · строки 469–480

```
471 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
473   Если (UGPULightmassSubsystem* LMSubsystem = World->GetSubsystem<UGPULightmassSubsystem>())
475     Возвращает LMSubsystem->GetSettings()->Mode == EGPULightmassMode::BakeWhatYouSee
479 Возвращает false
```

<a id="sym-246304"></a>

## FGPULightmassEditorModule::IsRealtimeOn

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 482 · function

```
bool FGPULightmassEditorModule::IsRealtimeOn()
```

Возвращает результат FGPULightmassModule::IsRealtimeOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает FGPULightmassModule::IsRealtimeOn()
```

<a id="sym-246305"></a>

## FGPULightmassEditorModule::IsRunning

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 487 · function

```
bool FGPULightmassEditorModule::IsRunning()
```

AST · строки 487–495

```
489 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
491   Возвращает World->GetSubsystem<UGPULightmassSubsystem>()->IsRunning()
494 Возвращает false
```

<a id="sym-246306"></a>

## FGPULightmassEditorModule::OnStartClicked

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 497 · function

```
FReply FGPULightmassEditorModule::OnStartClicked()
```

AST · строки 497–516

```
499 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
501   Если (!World->GetSubsystem<UGPULightmassSubsystem>()->IsRunning())
503     Если (IsBakeWhatYouSeeMode() && !IsRealtimeOn() && GCurrentLevelEditingViewportClient != nullptr)
505       Вызывает GCurrentLevelEditingViewportClient->SetRealtime(true)
508     Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->Launch()
509     Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->OnLightBuildEnded().AddRaw(this, &FGPULightmassEditorModule::UpdateSettingsTab)
513 Вызывает UpdateSettingsTab()
515 Возвращает FReply::Handled()
```

<a id="sym-246307"></a>

## FGPULightmassEditorModule::OnSaveAndStopClicked

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 519 · function

```
FReply FGPULightmassEditorModule::OnSaveAndStopClicked()
```

AST · строки 519–534

```
521 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
523   Если (World->GetSubsystem<UGPULightmassSubsystem>()->IsRunning())
525     Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->Save()
526     Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->Stop()
527     Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->OnLightBuildEnded().RemoveAll(this)
531 Вызывает UpdateSettingsTab()
533 Возвращает FReply::Handled()
```

<a id="sym-246308"></a>

## FGPULightmassEditorModule::OnCancelClicked

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 536 · function

```
FReply FGPULightmassEditorModule::OnCancelClicked()
```

AST · строки 536–551

```
539 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
541   Если (World->GetSubsystem<UGPULightmassSubsystem>()->IsRunning())
543     Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->Stop()
544     Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->OnLightBuildEnded().RemoveAll(this)
548 Вызывает UpdateSettingsTab()
550 Возвращает FReply::Handled()
```

<a id="sym-246309"></a>

## FGPULightmassEditorModule::OnMapChanged

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 553 · function

```
void FGPULightmassEditorModule::OnMapChanged(UWorld * InWorld,EMapChangeType MapChangeType)
```

AST · строки 553–572

```
555 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
556 Если (SettingsView.IsValid())
558   Если (World->GetSubsystem<UGPULightmassSubsystem>())
560     Вызывает SettingsView->SetObject(World->GetSubsystem<UGPULightmassSubsystem>()->GetSettings(), true)
562     Если (MapChangeType == EMapChangeType::LoadMap || MapChangeType == EMapChangeType::NewMap)
564       Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->OnLightBuildEnded().AddRaw(this, &FGPULightmassEditorModule::UpdateSettingsTab)
566     Иначе
566       Если (MapChangeType == EMapChangeType::TearDownWorld)
568         Вызывает World->GetSubsystem<UGPULightmassSubsystem>()->OnLightBuildEnded().RemoveAll(this)
```

<a id="sym-246310"></a>

## FGPULightmassEditorModule::OnExtendLevelEditorBuildMenu

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 574 · function

```
TSharedRef<FExtender> FGPULightmassEditorModule::OnExtendLevelEditorBuildMenu(const TSharedRef<FUICommandList> CommandList)
```

AST · строки 574–582

```
576 Объявляет — TSharedRef<FExtender> Extender(new FExtender());
578 Вызывает Extender->AddMenuExtension("LevelEditorLighting", EExtensionHook::First, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FGPULightmassEditorModule::CreateBuildMenu))
581 Возвращает Extender
```

<a id="sym-246311"></a>

## FGPULightmassEditorModule::CreateBuildMenu

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 584 · function

```
void FGPULightmassEditorModule::CreateBuildMenu(FMenuBuilder & Builder)
```

AST · строки 584–595

```
586 Объявляет — FUIAction ActionOpenGPULightmassSettingsTab(FExecuteAction::CreateLambda([]() { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->TryInvokeTab(GPULightmassSettingsTabName); }), FCanExecuteAction());
592 Вызывает Builder.AddMenuEntry(LOCTEXT("GPULightmassSettingsTitle", "GPU Lightmass"), LOCTEXT("OpensGPULightmassSettings", "Opens GPU Lightmass settings tab."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Level.LightingScenarioIcon16x"), ActionOpenGPULightmassSettingsTab, NAME_None, EUserInterfaceActionType::Button)
```

<a id="sym-246312"></a>

## FGPULightmassEditorModule::CreateBuildMenu::__anonceddf1080c02

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.cpp, строка 586 · function

```
FGPULightmassEditorModule::CreateBuildMenu::__anonceddf1080c02()
```

Лямбда AST · строки 586–590

```
586 Захват лямбды — []
587 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
588 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
589 Вызывает LevelEditorTabManager->TryInvokeTab(GPULightmassSettingsTabName)
```

<a id="sym-246313"></a>

## FGPULightmassEditorModule::StartupModule

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 24 · prototype

```
void FGPULightmassEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0247.md#sym-246288)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-246314"></a>

## FGPULightmassEditorModule::ShutdownModule

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 25 · prototype

```
void FGPULightmassEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0247.md#sym-246290)

<a id="sym-246315"></a>

## FGPULightmassEditorModule::SpawnSettingsTab

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 28 · prototype

```
TSharedRef<SDockTab> FGPULightmassEditorModule::SpawnSettingsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0247.md#sym-246292)

<a id="sym-246316"></a>

## FGPULightmassEditorModule::UpdateSettingsTab

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 29 · prototype

```
void FGPULightmassEditorModule::UpdateSettingsTab()
```

[Разбор связанной реализации](symbols-0247.md#sym-246302)

<a id="sym-246317"></a>

## FGPULightmassEditorModule::RegisterTabSpawner

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 30 · prototype

```
void FGPULightmassEditorModule::RegisterTabSpawner()
```

[Разбор связанной реализации](symbols-0247.md#sym-246291)

<a id="sym-246318"></a>

## FGPULightmassEditorModule::OnMapChanged

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 31 · prototype

```
void FGPULightmassEditorModule::OnMapChanged(UWorld * InWorld,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-0247.md#sym-246309)

<a id="sym-246319"></a>

## FGPULightmassEditorModule::OnExtendLevelEditorBuildMenu

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 33 · prototype

```
TSharedRef<FExtender> FGPULightmassEditorModule::OnExtendLevelEditorBuildMenu(const TSharedRef<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0247.md#sym-246310)

<a id="sym-246320"></a>

## FGPULightmassEditorModule::CreateBuildMenu

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 34 · prototype

```
void FGPULightmassEditorModule::CreateBuildMenu(FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-0247.md#sym-246311)

<a id="sym-246321"></a>

## FGPULightmassEditorModule::IsRealtimeOn

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 36 · prototype

```
bool FGPULightmassEditorModule::IsRealtimeOn()
```

[Разбор связанной реализации](symbols-0247.md#sym-246304)

<a id="sym-246322"></a>

## FGPULightmassEditorModule::IsRunning

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 37 · prototype

```
bool FGPULightmassEditorModule::IsRunning()
```

[Разбор связанной реализации](symbols-0247.md#sym-246305)

<a id="sym-246323"></a>

## FGPULightmassEditorModule::IsBakeWhatYouSeeMode

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 38 · prototype

```
bool FGPULightmassEditorModule::IsBakeWhatYouSeeMode()
```

[Разбор связанной реализации](symbols-0247.md#sym-246303)

<a id="sym-246324"></a>

## FGPULightmassEditorModule::OnStartClicked

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 40 · prototype

```
FReply FGPULightmassEditorModule::OnStartClicked()
```

[Разбор связанной реализации](symbols-0247.md#sym-246306)

<a id="sym-246325"></a>

## FGPULightmassEditorModule::OnSaveAndStopClicked

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 41 · prototype

```
FReply FGPULightmassEditorModule::OnSaveAndStopClicked()
```

[Разбор связанной реализации](symbols-0247.md#sym-246307)

<a id="sym-246326"></a>

## FGPULightmassEditorModule::OnCancelClicked

Plugins/Experimental/GPULightmass/Source/GPULightmassEditor/Private/GPULightmassEditorModule.h, строка 42 · prototype

```
FReply FGPULightmassEditorModule::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0247.md#sym-246308)

<a id="sym-246327"></a>

## FGameplayBehaviorsEditorModule::StartupModule

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorModule.cpp, строка 16 · prototype

```
void FGameplayBehaviorsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0247.md#sym-246329)

<a id="sym-246328"></a>

## FGameplayBehaviorsEditorModule::ShutdownModule

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorModule.cpp, строка 17 · prototype

```
void FGameplayBehaviorsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0247.md#sym-246330)

<a id="sym-246329"></a>

## FGameplayBehaviorsEditorModule::StartupModule

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorModule.cpp, строка 20 · function

```
void FGameplayBehaviorsEditorModule::StartupModule()
```

AST · строки 20–27

```
22 Вызывает FGameplayBehaviorsEditorStyle::Get()
24 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("ValueOrBBKey_GameplayTagContainer", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FValueOrBBKeyDetails_WithChild::MakeInstance))
26 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-246330"></a>

## FGameplayBehaviorsEditorModule::ShutdownModule

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorModule.cpp, строка 29 · function

```
void FGameplayBehaviorsEditorModule::ShutdownModule()
```

AST · строки 29–36

```
31 Вызывает FGameplayBehaviorsEditorStyle::Shutdown()
33 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
34 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ValueOrBBKey_GameplayTagContainer")
35 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-246331"></a>

## FGameplayBehaviorsEditorStyle::Instance

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorStyle.cpp, строка 7 · prototype

```
TUniquePtr<FGameplayBehaviorsEditorStyle> FGameplayBehaviorsEditorStyle::Instance(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-246332"></a>

## FGameplayBehaviorsEditorStyle::FGameplayBehaviorsEditorStyle

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorStyle.cpp, строка 10 · function

```
FGameplayBehaviorsEditorStyle::FGameplayBehaviorsEditorStyle()
```

AST · строки 10–14

```
10 Инициализирует — : FSlateStyleSet("GameplayBehaviorsEditorStyle")
12 Вызывает Set("ClassIcon.BlackboardKeyType_GameplayTag", new FSlateRoundedBoxBrush(FLinearColor(GameplayTagTypeColor), 2.5f, FVector2D(16.f, 5.f)))
13 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-246333"></a>

## FGameplayBehaviorsEditorStyle::~FGameplayBehaviorsEditorStyle

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorStyle.cpp, строка 16 · function

```
FGameplayBehaviorsEditorStyle::~FGameplayBehaviorsEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-246334"></a>

## FGameplayBehaviorsEditorStyle::Get

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorStyle.cpp, строка 21 · function

```
FGameplayBehaviorsEditorStyle & FGameplayBehaviorsEditorStyle::Get()
```

Границы Ctags · строки 21–28

```
23 Если (!Instance.IsValid())
25   Записывает в Instance значение TUniquePtr<FGameplayBehaviorsEditorStyle>(new FGameplayBehaviorsEditorStyle)
27 Возвращает *(Instance.Get())
```

<a id="sym-246335"></a>

## FGameplayBehaviorsEditorStyle::Shutdown

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorStyle.cpp, строка 30 · function

```
void FGameplayBehaviorsEditorStyle::Shutdown()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Instance.Reset()
```

<a id="sym-246336"></a>

## FGameplayBehaviorsEditorStyle::~FGameplayBehaviorsEditorStyle

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorStyle.h, строка 10 · prototype

```
FGameplayBehaviorsEditorStyle::~FGameplayBehaviorsEditorStyle()
```

[Разбор связанной реализации](symbols-0247.md#sym-246333)

<a id="sym-246337"></a>

## FGameplayBehaviorsEditorStyle::Get

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorStyle.h, строка 12 · prototype

```
FGameplayBehaviorsEditorStyle & FGameplayBehaviorsEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0247.md#sym-246334)

<a id="sym-246338"></a>

## FGameplayBehaviorsEditorStyle::Shutdown

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorStyle.h, строка 13 · prototype

```
void FGameplayBehaviorsEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0247.md#sym-246335)

<a id="sym-246339"></a>

## FGameplayBehaviorsEditorStyle::FGameplayBehaviorsEditorStyle

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Private/GameplayBehaviorsEditorStyle.h, строка 18 · prototype

```
FGameplayBehaviorsEditorStyle::FGameplayBehaviorsEditorStyle()
```

[Разбор связанной реализации](symbols-0247.md#sym-246332)

<a id="sym-246340"></a>

## IGameplayBehaviorsEditorModule::Get

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Public/GameplayBehaviorsEditorModule.h, строка 21 · function

```
IGameplayBehaviorsEditorModule & IGameplayBehaviorsEditorModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IGameplayBehaviorsEditorModule>("GameplayBehaviorsEditorModule")
```

<a id="sym-246341"></a>

## IGameplayBehaviorsEditorModule::IsAvailable

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsEditorModule/Public/GameplayBehaviorsEditorModule.h, строка 31 · function

```
bool IGameplayBehaviorsEditorModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("GameplayBehaviorsEditorModule")
```

<a id="sym-246342"></a>

## UBTDecorator_GameplayTagQuery::UBTDecorator_GameplayTagQuery

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 19 · function

```
UBTDecorator_GameplayTagQuery::UBTDecorator_GameplayTagQuery(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–30

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в NodeName значение "Gameplay Tag Query"
23 Вызывает INIT_DECORATOR_NODE_NOTIFY_FLAGS()
26 Вызывает ActorForGameplayTagQuery.AddObjectFilter(this, GET_MEMBER_NAME_CHECKED(UBTDecorator_GameplayTagQuery, ActorForGameplayTagQuery), AActor::StaticClass())
29 Записывает в ActorForGameplayTagQuery.SelectedKeyName значение FBlackboard::KeySelf
```

<a id="sym-246343"></a>

## UBTDecorator_GameplayTagQuery::CalculateRawConditionValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 32 · function

```
bool UBTDecorator_GameplayTagQuery::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 32–52

```
34 Объявляет — const UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
35 Если (!BlackboardComp)
38   Возвращает false
41 Объявляет — const IGameplayTagAssetInterface* GameplayTagAssetInterface = Cast<IGameplayTagAssetInterface>(BlackboardComp->GetValue<UBlackboardKeyType_Object>(ActorForGameplayTagQuery.GetSelectedKeyID()));
42 Если (!GameplayTagAssetInterface)
45   Возвращает false
48 Объявляет — FGameplayTagContainer SelectedActorTags;
49 Вызывает GameplayTagAssetInterface->GetOwnedGameplayTags(SelectedActorTags)
51 Возвращает GameplayTagQuery.Matches(SelectedActorTags)
```

<a id="sym-246344"></a>

## UBTDecorator_GameplayTagQuery::OnGameplayTagInQueryChanged

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 54 · function

```
void UBTDecorator_GameplayTagQuery::OnGameplayTagInQueryChanged(const FGameplayTag InTag,int32 NewCount,TWeakObjectPtr<UBehaviorTreeComponent> BehaviorTreeComponent)
```

AST · строки 54–62

```
56 Если (!BehaviorTreeComponent.IsValid())
58   Завершает вызов без значения
61 Вызывает ConditionalFlowAbort(*BehaviorTreeComponent, EBTDecoratorAbortRequest::ConditionResultChanged)
```

<a id="sym-246345"></a>

## UBTDecorator_GameplayTagQuery::GetStaticDescription

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 64 · function

```
FString UBTDecorator_GameplayTagQuery::GetStaticDescription() const
```

AST · строки 64–67

```
66 Возвращает FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), *GameplayTagQuery.GetDescription())
```

<a id="sym-246346"></a>

## UBTDecorator_GameplayTagQuery::InitializeMemory

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 69 · function

```
void UBTDecorator_GameplayTagQuery::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 69–72

```
71 Вызывает InitializeNodeMemory<FBTDecorator_GameplayTagQueryMemory>(NodeMemory, InitType)
```

<a id="sym-246347"></a>

## UBTDecorator_GameplayTagQuery::CleanupMemory

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 74 · function

```
void UBTDecorator_GameplayTagQuery::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 74–79

```
76 Объявляет — const FBTDecorator_GameplayTagQueryMemory* MyMemory = CastInstanceNodeMemory<FBTDecorator_GameplayTagQueryMemory>(NodeMemory);
77 Вызывает ensureMsgf(MyMemory->GameplayTagEventHandles.Num() == 0, TEXT("Dangling gameplay tag event handles for decorator %s"), *GetStaticDescription())
78 Вызывает CleanupNodeMemory<FBTDecorator_GameplayTagQueryMemory>(NodeMemory, CleanupType)
```

<a id="sym-246348"></a>

## UBTDecorator_GameplayTagQuery::OnBecomeRelevant

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 81 · function

```
void UBTDecorator_GameplayTagQuery::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 81–108

```
83 Объявляет — UBlackboardComponent* BlackboardComp = OwnerComp.GetBlackboardComponent();
84 Если (!BlackboardComp)
87   Завершает вызов без значения
90 Объявляет — const AActor* SelectedActor = Cast<AActor>(BlackboardComp->GetValue<UBlackboardKeyType_Object>(ActorForGameplayTagQuery.GetSelectedKeyID()));
91 Если (!SelectedActor)
94   Завершает вызов без значения
97 Объявляет — FBTDecorator_GameplayTagQueryMemory* MyMemory = CastInstanceNodeMemory<FBTDecorator_GameplayTagQueryMemory>(NodeMemory);
98 Записывает в MyMemory->CachedAbilitySystemComponent значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(SelectedActor)
100 Если (MyMemory->CachedAbilitySystemComponent.IsValid())
102   Перебор — for (const FGameplayTag& CurrentTag : QueryTags)
104     Объявляет — FDelegateHandle GameplayTagEventCallbackDelegate = MyMemory->CachedAbilitySystemComponent.Get()->RegisterGameplayTagEvent(CurrentTag, EGameplayTagEventType::Type::AnyCountChange).AddUObject(this, &UBTDecorator_GameplayTagQuery::OnGameplayTagInQueryChanged, TWeakObjectPtr<UBehaviorTreeComponent>(&OwnerComp));
105     Вызывает MyMemory->GameplayTagEventHandles.Emplace(CurrentTag, GameplayTagEventCallbackDelegate)
```

<a id="sym-246349"></a>

## UBTDecorator_GameplayTagQuery::OnCeaseRelevant

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 110 · function

```
void UBTDecorator_GameplayTagQuery::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 110–124

```
112 Объявляет — FBTDecorator_GameplayTagQueryMemory* MyMemory = CastInstanceNodeMemory<FBTDecorator_GameplayTagQueryMemory>(NodeMemory);
114 Если (MyMemory->CachedAbilitySystemComponent.IsValid())
116   Перебор — for (const TTuple<FGameplayTag, FDelegateHandle>& GameplayTagEvent : MyMemory->GameplayTagEventHandles)
118     Вызывает MyMemory->CachedAbilitySystemComponent.Get()->RegisterGameplayTagEvent(GameplayTagEvent.Key, EGameplayTagEventType::Type::AnyCountChange).Remove(GameplayTagEvent.Value)
122 Вызывает MyMemory->GameplayTagEventHandles.Reset()
123 Записывает в MyMemory->CachedAbilitySystemComponent значение nullptr
```

<a id="sym-246350"></a>

## UBTDecorator_GameplayTagQuery::GetInstanceMemorySize

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 126 · function

```
uint16 UBTDecorator_GameplayTagQuery::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTDecorator_GameplayTagQueryMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает sizeof(FBTDecorator_GameplayTagQueryMemory)
```

<a id="sym-246351"></a>

## UBTDecorator_GameplayTagQuery::CacheGameplayTagsInsideQuery

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 132 · function

```
void UBTDecorator_GameplayTagQuery::CacheGameplayTagsInsideQuery()
```

AST · строки 132–136

```
134 Вызывает QueryTags.Reset()
135 Вызывает GameplayTagQuery.GetGameplayTagArray(QueryTags)
```

<a id="sym-246352"></a>

## UBTDecorator_GameplayTagQuery::PostEditChangeProperty

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 138 · function

```
void UBTDecorator_GameplayTagQuery::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 138–147

```
140 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
141 Если (PropertyChangedEvent.Property == NULL)
143   Завершает вызов без значения
146 Вызывает CacheGameplayTagsInsideQuery()
```

<a id="sym-246353"></a>

## UBTDecorator_GameplayTagQuery::GetErrorMessage

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 149 · function

```
FString UBTDecorator_GameplayTagQuery::GetErrorMessage() const
```

AST · строки 149–156

```
151 Если (GetBlackboardAsset() == nullptr)
153   Возвращает UE::BehaviorTree::Messages::BlackboardNotSet.ToString()
155 Возвращает Super::GetErrorMessage()
```

<a id="sym-246354"></a>

## UBTDecorator_GameplayTagQuery::InitializeFromAsset

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTDecorator_GameplayTagQuery.cpp, строка 159 · function

```
void UBTDecorator_GameplayTagQuery::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 159–171

```
161 Вызывает Super::InitializeFromAsset(Asset)
163 Если (const UBlackboardData* BBAsset = GetBlackboardAsset())
165   Вызывает ActorForGameplayTagQuery.ResolveSelectedKey(*BBAsset)
167 Иначе
169   Вызывает ActorForGameplayTagQuery.InvalidateResolvedKey()
```

<a id="sym-246355"></a>

## UBTTask_SetKeyValueGameplayTag::UBTTask_SetKeyValueGameplayTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTTask_SetKeyValueGameplayTag.cpp, строка 10 · function

```
UBTTask_SetKeyValueGameplayTag::UBTTask_SetKeyValueGameplayTag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–18

```
12 Записывает в NodeName значение "Set GameplayTag Key"
13 Вызывает BlackboardKey.AllowNoneAsValue(false)
14 Объявляет — const FName FilterName = MakeUniqueObjectName(this, UBlackboardKeyType_GameplayTag::StaticClass(), *FString::Printf(TEXT("%s_GameplayTag"), *GET_MEMBER_NAME_CHECKED(UBTTask_SetKeyValueGameplayTag, BlackboardKey).ToString()));
15 Объявляет — UBlackboardKeyType_GameplayTag* FilterOb = ObjectInitializer.CreateDefaultSubobject<UBlackboardKeyType_GameplayTag>(this, FilterName, /*Transient*/ true);
16 Вызывает BlackboardKey.AllowedTypes.Add(FilterOb)
17 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
```

<a id="sym-246356"></a>

## UBTTask_SetKeyValueGameplayTag::ExecuteTask

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTTask_SetKeyValueGameplayTag.cpp, строка 20 · function

```
EBTNodeResult::Type UBTTask_SetKeyValueGameplayTag::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 20–35

```
22 Объявляет — UBlackboardComponent* Blackboard = OwnerComp.GetBlackboardComponent();
23 Если (!Blackboard)
25   Возвращает EBTNodeResult::Failed
28 Если (BlackboardKey.GetSelectedKeyID() == FBlackboard::InvalidKey)
30   Возвращает EBTNodeResult::Failed
33 Вызывает Blackboard->SetValue<UBlackboardKeyType_GameplayTag>(BlackboardKey.GetSelectedKeyID(), Value.GetValue(*Blackboard))
34 Возвращает EBTNodeResult::Succeeded
```

<a id="sym-246357"></a>

## UBTTask_SetKeyValueGameplayTag::GetStaticDescription

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTTask_SetKeyValueGameplayTag.cpp, строка 37 · function

```
FString UBTTask_SetKeyValueGameplayTag::GetStaticDescription() const
```

AST · строки 37–40

```
39 Возвращает FString::Format(TEXT("Setting {0} to {1}"), { BlackboardKey.SelectedKeyName.ToString(), Value.ToString() })
```

<a id="sym-246358"></a>

## UBTTask_StopGameplayBehavior::UBTTask_StopGameplayBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTTask_StopGameplayBehavior.cpp, строка 13 · function

```
UBTTask_StopGameplayBehavior::UBTTask_StopGameplayBehavior(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-246359"></a>

## UBTTask_StopGameplayBehavior::ExecuteTask

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTTask_StopGameplayBehavior.cpp, строка 18 · function

```
EBTNodeResult::Type UBTTask_StopGameplayBehavior::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 18–34

```
20 Объявляет — UWorld* World = GetWorld();
21 Объявляет — UGameplayBehaviorSubsystem* Subsystem = UGameplayBehaviorSubsystem::GetCurrent(World);
22 Объявляет — AAIController* MyController = OwnerComp.GetAIOwner();
23 Если (Subsystem == nullptr || MyController == nullptr || MyController->GetPawn() == nullptr)
26   Возвращает EBTNodeResult::Failed
29 Объявляет — AActor& Avatar = *MyController->GetPawn();
31 Возвращает Subsystem->StopBehavior(Avatar, BehaviorToStop) ? EBTNodeResult::Succeeded : EBTNodeResult::Failed
```

<a id="sym-246360"></a>

## UBTTask_StopGameplayBehavior::GetStaticDescription

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/BTTask_StopGameplayBehavior.cpp, строка 36 · function

```
FString UBTTask_StopGameplayBehavior::GetStaticDescription() const
```

AST · строки 36–50

```
38 Объявляет — FString Result;
39 Если (BehaviorToStop)
41   Обновляет Result операцией += с FString::Printf(TEXT("Stop current gameplay behavior of type %s") , *BehaviorToStop->GetName())
44 Иначе
46   Обновляет Result операцией += с FString::Printf(TEXT("Stop any current gameplay behavior"))
49 Возвращает Result
```

<a id="sym-246361"></a>

## UGameplayBehaviorConfig_BehaviorTree::UGameplayBehaviorConfig_BehaviorTree

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/GameplayBehaviorConfig_BehaviorTree.cpp, строка 10 · function

```
UGameplayBehaviorConfig_BehaviorTree::UGameplayBehaviorConfig_BehaviorTree(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в BehaviorClass значение UGameplayBehavior_BehaviorTree::StaticClass()
14 Записывает в bRevertToPreviousBTOnFinish значение true
```

<a id="sym-246362"></a>

## UGameplayBehaviorConfig_BehaviorTree::GetBehaviorTree

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/GameplayBehaviorConfig_BehaviorTree.cpp, строка 17 · function

```
UBehaviorTree * UGameplayBehaviorConfig_BehaviorTree::GetBehaviorTree() const
```

AST · строки 17–22

```
19 Возвращает BehaviorTree.IsPending() ? BehaviorTree.LoadSynchronous() : BehaviorTree.Get()
```

<a id="sym-246363"></a>

## UGameplayBehavior_BehaviorTree::UGameplayBehavior_BehaviorTree

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/GameplayBehavior_BehaviorTree.cpp, строка 18 · function

```
UGameplayBehavior_BehaviorTree::UGameplayBehavior_BehaviorTree(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в InstantiationPolicy значение EGameplayBehaviorInstantiationPolicy::ConditionallyInstantiate
```

<a id="sym-246364"></a>

## UGameplayBehavior_BehaviorTree::Trigger

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/GameplayBehavior_BehaviorTree.cpp, строка 24 · function

```
bool UGameplayBehavior_BehaviorTree::Trigger(AActor & InAvatar,const UGameplayBehaviorConfig * Config,AActor * SmartObjectOwner)
```

AST · строки 24–86

```
26 Объявляет — const UGameplayBehaviorConfig_BehaviorTree* BTConfig = Cast<const UGameplayBehaviorConfig_BehaviorTree>(Config);
27 Если (BTConfig == nullptr)
29   Вызывает UE_VLOG(&InAvatar, LogGameplayBehavior, Warning, TEXT("Failed to trigger behavior %s for %s due to Config being null"), *GetName(), *InAvatar.GetName())
31   Возвращает false
34 Объявляет — UBehaviorTree* BT = BTConfig->GetBehaviorTree();
35 Если (BT == nullptr)
37   Вызывает UE_VLOG(&InAvatar, LogGameplayBehavior, Warning, TEXT("Failed to trigger behavior %s for %s due to Config->BehaviorTree being null"), *GetName(), *InAvatar.GetName())
39   Возвращает false
44 Записывает в AIController значение UAIBlueprintHelperLibrary::GetAIController(&InAvatar)
45 Если (AIController == nullptr)
47   Вызывает UE_VLOG(&InAvatar, LogGameplayBehavior, Warning, TEXT("Failed to trigger behavior %s due to %s not being AI-controlled"), *GetName(), *InAvatar.GetName())
49   Возвращает false
52 Объявляет — UBehaviorTreeComponent* BTComp = Cast<UBehaviorTreeComponent>(AIController->GetBrainComponent());
53 Если (BTComp == nullptr)
55   Вызывает UE_VLOG(&InAvatar, LogGameplayBehavior, Warning, TEXT("Failed to trigger behavior %s due to %s missing a BehaviorTreeComponent"), *GetName(), *InAvatar.GetName())
57   Возвращает false
60 Объявляет — UBlackboardComponent* BlackboardComp = BTComp->GetBlackboardComponent();
61 Если (BlackboardComp == nullptr)
63   Вызывает UE_VLOG(&InAvatar, LogGameplayBehavior, Warning, TEXT("Failed to trigger behavior %s due to %s missing a BlackboardComponent"), *GetName(), *InAvatar.GetName())
65   Возвращает false
68 Записывает в PreviousBT значение BTConfig->ShouldStorePreviousBT() ? BTComp->GetRootTree() : nullptr
69 Если (UBlackboardData* BlackboardAsset = BT->GetBlackboardAsset())
71   Вызывает BlackboardComp->InitializeBlackboard(*BlackboardAsset)
73 Вызывает BTComp->StartTree(*BT, bSingleRun ? EBTExecutionMode::SingleRun : EBTExecutionMode::Looped)
75 Записывает в TimerHandle значение InAvatar.GetWorld()->GetTimerManager().SetTimerForNextTick(this, &UGameplayBehavior_BehaviorTree::OnTimerTick)
78 Если (BTComp->IsPaused())
80   Вызывает BTComp->ResumeLogic(TEXT("Allow inner BT to run within GameplayBehavior_BehaviorTree"))
83 Вызывает AIController->OnPossessedPawnChanged.AddDynamic(this, &ThisClass::OnPossessedPawnChanged)
85 Возвращает true
```

<a id="sym-246365"></a>

## UGameplayBehavior_BehaviorTree::OnTimerTick

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/GameplayBehavior_BehaviorTree.cpp, строка 88 · function

```
void UGameplayBehavior_BehaviorTree::OnTimerTick()
```

AST · строки 88–113

```
90 Если (!ensureMsgf(IsValid(AIController), TEXT("Tick should not have been registered for an invalid AIController")))
92   Завершает вызов без значения
95 Объявляет — const UBehaviorTreeComponent* BTComp = Cast<UBehaviorTreeComponent>(AIController->GetBrainComponent());
96 Если (!ensureMsgf(IsValid(BTComp), TEXT("Tick should not have been registered for an AIController without a valid BehaviorTreeComponent")))
98   Завершает вызов без значения
101 Если (!BTComp->IsRunning())
103   Объявляет — AActor* Pawn = AIController->GetPawn();
104   Если (ensureMsgf(IsValid(Pawn), TEXT("A valid Pawn is required to end the behavior")))
106     Вызывает EndBehavior(*Pawn, /*bInterrupted*/false)
109 Иначе
111   Записывает в TimerHandle значение AIController->GetWorld()->GetTimerManager().SetTimerForNextTick(this, &UGameplayBehavior_BehaviorTree::OnTimerTick)
```

<a id="sym-246366"></a>

## UGameplayBehavior_BehaviorTree::OnPossessedPawnChanged

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/GameplayBehavior_BehaviorTree.cpp, строка 115 · function

```
void UGameplayBehavior_BehaviorTree::OnPossessedPawnChanged(APawn * OldPawn,APawn *)
```

AST · строки 115–121

```
117 Если (OldPawn != nullptr)
119   Вызывает EndBehavior(*OldPawn, /*bInterrupted*/true)
```

<a id="sym-246367"></a>

## UGameplayBehavior_BehaviorTree::EndBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/GameplayBehavior_BehaviorTree.cpp, строка 123 · function

```
void UGameplayBehavior_BehaviorTree::EndBehavior(AActor & InAvatar,const bool bInterrupted)
```

AST · строки 123–144

```
125 Вызывает Super::EndBehavior(InAvatar, bInterrupted)
127 Если (AIController)
129   Вызывает AIController->OnPossessedPawnChanged.RemoveAll(this)
131   Если (bInterrupted)
133     Если (UBehaviorTreeComponent* BTComp = Cast<UBehaviorTreeComponent>(AIController->GetBrainComponent()))
135       Вызывает BTComp->StopTree(EBTStopMode::Safe)
139   Если (PreviousBT)
141     Вызывает AIController->RunBehaviorTree(PreviousBT)
```

<a id="sym-246368"></a>

## UGameplayBehavior_BehaviorTree::NeedsInstance

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/GameplayBehavior_BehaviorTree.cpp, строка 146 · function

```
bool UGameplayBehavior_BehaviorTree::NeedsInstance(const UGameplayBehaviorConfig * Config) const
```

AST · строки 146–150

```
148 Объявляет — const UGameplayBehaviorConfig_BehaviorTree* BTConfig = Cast<const UGameplayBehaviorConfig_BehaviorTree>(Config);
149 Возвращает BTConfig && BTConfig->ShouldStorePreviousBT()
```

<a id="sym-246369"></a>

## FValueOrBBKey_GameplayTagContainer::ToString

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/ValueOrBBKey_GameplayTag.cpp, строка 8 · function

```
FString FValueOrBBKey_GameplayTagContainer::ToString() const
```

AST · строки 8–18

```
10 Если (!Key.IsNone())
12   Возвращает ToStringKeyName()
14 Иначе
16   Возвращает DefaultValue.ToStringSimple(false)
```

<a id="sym-246370"></a>

## FValueOrBBKey_GameplayTagContainer::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/ValueOrBBKey_GameplayTag.cpp, строка 20 · function

```
FGameplayTagContainer FValueOrBBKey_GameplayTagContainer::GetValue(const UBlackboardComponent & Blackboard) const
```

AST · строки 20–23

```
22 Возвращает FBlackboard::GetValue<UBlackboardKeyType_GameplayTag>(Blackboard, Key, KeyId, DefaultValue)
```

<a id="sym-246371"></a>

## FValueOrBBKey_GameplayTagContainer::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/ValueOrBBKey_GameplayTag.cpp, строка 25 · function

```
FGameplayTagContainer FValueOrBBKey_GameplayTagContainer::GetValue(const UBlackboardComponent * Blackboard) const
```

AST · строки 25–28

```
27 Возвращает Blackboard ? GetValue(*Blackboard) : DefaultValue
```

<a id="sym-246372"></a>

## FValueOrBBKey_GameplayTagContainer::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/ValueOrBBKey_GameplayTag.cpp, строка 30 · function

```
FGameplayTagContainer FValueOrBBKey_GameplayTagContainer::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 30–33

```
32 Возвращает FBlackboard::GetValue<UBlackboardKeyType_GameplayTag>(BehaviorComp, Key, KeyId, DefaultValue)
```

<a id="sym-246373"></a>

## FValueOrBBKey_GameplayTagContainer::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/ValueOrBBKey_GameplayTag.cpp, строка 35 · function

```
FGameplayTagContainer FValueOrBBKey_GameplayTagContainer::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 35–38

```
37 Возвращает BehaviorComp ? GetValue(*BehaviorComp) : DefaultValue
```

<a id="sym-246374"></a>

## FValueOrBBKey_GameplayTagContainer::SerializeFromMismatchedTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/ValueOrBBKey_GameplayTag.cpp, строка 40 · function

```
bool FValueOrBBKey_GameplayTagContainer::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 40–48

```
42 Если (Tag.GetType().IsStruct(FGameplayTagContainer::StaticStruct()->GetFName()))
44   Вызывает FGameplayTagContainer::StaticStruct()->SerializeItem(Slot, &DefaultValue, nullptr)
45   Возвращает true
47 Возвращает false
```

<a id="sym-246375"></a>

## UValueOrBBKey_GameplayTagBlueprintUtility::GetTagContainer

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/ValueOrBBKey_GameplayTag.cpp, строка 50 · function

```
FGameplayTagContainer UValueOrBBKey_GameplayTagBlueprintUtility::GetTagContainer(const FValueOrBBKey_GameplayTagContainer & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

Возвращает результат Value.GetValue с аргументами BehaviorTreeComp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Value.GetValue(BehaviorTreeComp)
```

<a id="sym-246376"></a>

## FValueOrBBKey_GameplayTagContainer::IsCompatibleType

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/AI/ValueOrBBKey_GameplayTag.cpp, строка 56 · function

```
bool FValueOrBBKey_GameplayTagContainer::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

AST · строки 56–59

```
58 Возвращает KeyType && KeyType->GetClass() == UBlackboardKeyType_GameplayTag::StaticClass()
```

<a id="sym-246377"></a>

## UBlackboardKeyType_GameplayTag::UBlackboardKeyType_GameplayTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 10 · function

```
UBlackboardKeyType_GameplayTag::UBlackboardKeyType_GameplayTag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в ValueSize значение sizeof(FGameplayTagContainer)
13 Записывает в SupportedOp значение EBlackboardKeyOperation::Text
```

<a id="sym-246378"></a>

## UBlackboardKeyType_GameplayTag::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 16 · function

```
FGameplayTagContainer UBlackboardKeyType_GameplayTag::GetValue(const UBlackboardKeyType_GameplayTag * KeyOb,const uint8 * RawData)
```

AST · строки 16–19

```
18 Возвращает GetValueFromMemory<FGameplayTagContainer>(RawData)
```

<a id="sym-246379"></a>

## UBlackboardKeyType_GameplayTag::SetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 21 · function

```
bool UBlackboardKeyType_GameplayTag::SetValue(UBlackboardKeyType_GameplayTag * KeyOb,uint8 * RawData,const FGameplayTagContainer & Value)
```

AST · строки 21–24

```
23 Возвращает SetValueInMemory<FGameplayTagContainer>(RawData, Value)
```

<a id="sym-246380"></a>

## UBlackboardKeyType_GameplayTag::CompareValues

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 26 · function

```
EBlackboardCompare::Type UBlackboardKeyType_GameplayTag::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 26–33

```
29 Объявляет — const FGameplayTagContainer MyValue = GetValue(this, MemoryBlock);
30 Объявляет — const FGameplayTagContainer OtherValue = GetValue((UBlackboardKeyType_GameplayTag*)OtherKeyOb, OtherMemoryBlock);
32 Возвращает (MyValue.HasAll(OtherValue) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual)
```

<a id="sym-246381"></a>

## UBlackboardKeyType_GameplayTag::DescribeValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 35 · function

```
FString UBlackboardKeyType_GameplayTag::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 35–44

```
37 Объявляет — const FGameplayTagContainer CurrentValue = GetValue(this, RawData);
38 Если (CurrentValue.IsEmpty())
40   Объявляет — static const FString EmptyContainer = TEXT("Empty");
41   Возвращает EmptyContainer
43 Возвращает CurrentValue.ToStringSimple()
```

<a id="sym-246382"></a>

## UBlackboardKeyType_GameplayTag::TestTextOperation

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 46 · function

```
bool UBlackboardKeyType_GameplayTag::TestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

AST · строки 46–59

```
48 Объявляет — const FString Value = GetValue(this, MemoryBlock).ToStringSimple();
49 Выбор ветви — switch (Op)
51   Ветка ETextKeyOperation::Equal
51     Возвращает (Value == OtherString)
52   Ветка ETextKeyOperation::NotEqual
52     Возвращает (Value != OtherString)
53   Ветка ETextKeyOperation::Contain
53     Возвращает (Value.Contains(OtherString) == true)
54   Ветка ETextKeyOperation::NotContain
54     Возвращает (Value.Contains(OtherString) == false)
55   Ветка default
55     Выходит из ближайшего цикла или switch — break;
58 Возвращает false
```

<a id="sym-246383"></a>

## UBlackboardKeyType_GameplayTag::CopyValues

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 61 · function

```
void UBlackboardKeyType_GameplayTag::CopyValues(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock,const UBlackboardKeyType * SourceKeyOb,const uint8 * SourceBlock)
```

AST · строки 61–68

```
63 Объявляет — const UBlackboardKeyType_GameplayTag* GameplayTagSourceKeyOb = Cast<const UBlackboardKeyType_GameplayTag>(SourceKeyOb);
64 Если (GameplayTagSourceKeyOb != nullptr)
66   Вызывает SetValue(this, MemoryBlock, GetValue(GameplayTagSourceKeyOb, SourceBlock))
```

<a id="sym-246384"></a>

## UBlackboardKeyType_GameplayTag::InitializeMemory

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 70 · function

```
void UBlackboardKeyType_GameplayTag::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает SetValue(this, MemoryBlock, DefaultValue)
```

<a id="sym-246385"></a>

## UBlackboardKeyType_GameplayTag::Clear

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 75 · function

```
void UBlackboardKeyType_GameplayTag::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, InvalidValue. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает SetValue(this, MemoryBlock, InvalidValue)
```

<a id="sym-246386"></a>

## UBlackboardKeyType_GameplayTag::IsEmpty

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/BlackboardKeyType_GameplayTag.cpp, строка 80 · function

```
bool UBlackboardKeyType_GameplayTag::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

AST · строки 80–85

```
82 Объявляет — const FDataType TagContainer = GetValue(this, MemoryBlock);
84 Возвращает TagContainer.IsEmpty()
```

<a id="sym-246387"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogGameplayBehavior)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-246388"></a>

## UGameplayBehavior::UGameplayBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 17 · function

```
UGameplayBehavior::UGameplayBehavior(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–46

```
18 Инициализирует — : Super()
20 Записывает в bTransientIsTriggering значение false
21 Записывает в bTransientIsActive значение false
22 Записывает в bTransientIsEnding значение false
23 Записывает в TransientProps значение 0
24 Записывает в InstantiationPolicy значение EGameplayBehaviorInstantiationPolicy::Instantiate
26 Если (HasAnyFlags(RF_ClassDefaultObject))
28   Объявляет — UClass* MyClass = GetClass();
29   Если (ensure(MyClass) && MyClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
31     Объявляет — static const FName FuncNameOnTriggered = TEXT("K2_OnTriggered");
32     Объявляет — static const FName FuncNameOnTriggeredPawn = TEXT("K2_OnTriggeredPawn");
33     Объявляет — static const FName FuncNameOnTriggeredCharacter = TEXT("K2_OnTriggeredCharacter");
34     Объявляет — static const FName FuncNameOnFinished = TEXT("K2_OnFinished");
35     Объявляет — static const FName FuncNameOnFinishedPawn = TEXT("K2_OnFinishedPawn");
36     Объявляет — static const FName FuncNameOnFinishedCharacter = TEXT("K2_OnFinishedCharacter");
38     Записывает в bTriggerGeneric значение bTriggerGeneric || (MyClass->FindFunctionByName(FuncNameOnTriggered) != nullptr)
39     Записывает в bTriggerPawn значение bTriggerPawn || (MyClass->FindFunctionByName(FuncNameOnTriggeredPawn) != nullptr)
40     Записывает в bTriggerCharacter значение bTriggerCharacter || (MyClass->FindFunctionByName(FuncNameOnTriggeredCharacter) != nullptr)
41     Записывает в bFinishedGeneric значение bFinishedGeneric || (MyClass->FindFunctionByName(FuncNameOnFinished) != nullptr)
42     Записывает в bFinishedPawn значение bFinishedPawn || (MyClass->FindFunctionByName(FuncNameOnFinishedPawn) != nullptr)
43     Записывает в bFinishedCharacter значение bFinishedCharacter || (MyClass->FindFunctionByName(FuncNameOnFinishedCharacter) != nullptr)
```

<a id="sym-246389"></a>

## UGameplayBehavior::PostInitProperties

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 48 · function

```
void UGameplayBehavior::PostInitProperties()
```

AST · строки 48–54

```
50 Вызывает Super::PostInitProperties()
52 Объявляет — const UGameplayBehavior* CDO = GetClass()->GetDefaultObject<UGameplayBehavior>();
53 Записывает в TransientProps значение CDO->TransientProps
```

<a id="sym-246390"></a>

## UGameplayBehavior::BeginDestroy

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 56 · function

```
void UGameplayBehavior::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Super::BeginDestroy()
```

<a id="sym-246391"></a>

## UGameplayBehavior::GetWorld

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 61 · function

```
UWorld * UGameplayBehavior::GetWorld() const
```

AST · строки 61–82

```
64 Если (const UObject* Outer = GetOuter())
66   Если (UWorld* World = Outer->GetWorld())
68     Возвращает World
74 Если (TransientAvatar)
76   Возвращает TransientAvatar->GetWorld()
81 Возвращает nullptr
```

<a id="sym-246392"></a>

## UGameplayBehavior::Trigger

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 84 · function

```
bool UGameplayBehavior::Trigger(AActor & Avatar,const UGameplayBehaviorConfig * Config,AActor * SmartObjectOwner)
```

AST · строки 84–121

```
86 Записывает в bTransientIsTriggering значение true
88 Записывает в TransientAvatar значение &Avatar
89 Записывает в TransientSmartObjectOwner значение SmartObjectOwner
91 Если (bTriggerGeneric || bTriggerPawn || bTriggerCharacter)
94   Объявляет — ACharacter* CharacterAvatar = bTriggerCharacter ? Cast<ACharacter>(&Avatar) : nullptr;
95   Если (CharacterAvatar)
97     Записывает в bTransientIsActive значение true
98     Вызывает K2_OnTriggeredCharacter(CharacterAvatar, Config, SmartObjectOwner)
100   Иначе
100     Если (bTriggerGeneric || bTriggerPawn)
102       Объявляет — APawn* PawnAvatar = bTriggerPawn ? Cast<APawn>(&Avatar) : nullptr;
103       Если (PawnAvatar)
105         Записывает в bTransientIsActive значение true
106         Вызывает K2_OnTriggeredPawn(PawnAvatar, Config, SmartObjectOwner)
108       Иначе
108         Если (bTriggerGeneric)
110           Записывает в bTransientIsActive значение true
111           Вызывает K2_OnTriggered(&Avatar, Config, SmartObjectOwner)
116 Записывает в bTransientIsTriggering значение false
120 Возвращает bTransientIsActive
```

<a id="sym-246393"></a>

## UGameplayBehavior::EndBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 123 · function

```
void UGameplayBehavior::EndBehavior(AActor & Avatar,const bool bInterrupted)
```

AST · строки 123–174

```
125 Если (bTransientIsEnding)
127   Завершает вызов без значения
129 Записывает в bTransientIsEnding значение true
133 Цикл — for (int32 TaskIdx = ActiveTasks.Num() - 1; TaskIdx >= 0 && ActiveTasks.Num() > 0; --TaskIdx)
135   Объявляет — UGameplayTask* Task = ActiveTasks[TaskIdx];
136   Если (Task)
138     Вызывает Task->TaskOwnerEnded()
141 Вызывает ActiveTasks.Reset()
143 Если (bFinishedGeneric || bFinishedPawn || bFinishedCharacter)
146   Объявляет — ACharacter* CharacterAvatar = bFinishedGeneric ? Cast<ACharacter>(&Avatar) : nullptr;
147   Если (CharacterAvatar)
149     Вызывает K2_OnFinishedCharacter(CharacterAvatar, bInterrupted)
151   Иначе
151     Если (bFinishedGeneric || bFinishedPawn)
153       Объявляет — APawn* PawnAvatar = bFinishedPawn ? Cast<APawn>(&Avatar) : nullptr;
154       Если (PawnAvatar)
156         Вызывает K2_OnFinishedPawn(PawnAvatar, bInterrupted)
158       Иначе
158         Если (bFinishedGeneric)
160           Вызывает K2_OnFinished(&Avatar, bInterrupted)
167 Если (bTransientIsTriggering == false)
169   Вызывает OnBehaviorFinished.Broadcast(*this, Avatar, bInterrupted)
172 Записывает в bTransientIsEnding значение false
173 Записывает в bTransientIsActive значение false
```

<a id="sym-246394"></a>

## UGameplayBehavior::GetDynamicLocation

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 176 · function

```
TOptional<FVector> UGameplayBehavior::GetDynamicLocation(const AActor * InAvatar,const UGameplayBehaviorConfig * InConfig,const AActor * InSmartObjectOwner) const
```

AST · строки 176–179

```
178 Возвращает TOptional<FVector>()
```

<a id="sym-246395"></a>

## UGameplayBehavior::GetGameplayTasksComponent

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 181 · function

```
UGameplayTasksComponent * UGameplayBehavior::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

AST · строки 181–215

```
184 Объявляет — const UAITask* AITask = Cast<UAITask>(&Task);
185 Если (AITask)
187   Возвращает AITask->GetAIController() ? AITask->GetAIController()->GetGameplayTasksComponent() : nullptr
190 Если (TransientAvatar)
192   Объявляет — APawn* AsPawn = Cast<APawn>(TransientAvatar);
193   Если (AsPawn != nullptr)
195     Объявляет — AAIController* AIController = Cast<AAIController>(AsPawn->GetController());
196     Если (AIController != nullptr)
198       Возвращает AIController->GetGameplayTasksComponent()
202   Объявляет — IAbilitySystemInterface* AsAbilitySysInterface = Cast<IAbilitySystemInterface>(TransientAvatar);
203   Если (AsAbilitySysInterface)
205     Возвращает AsAbilitySysInterface->GetAbilitySystemComponent()
208   Объявляет — IGameplayTaskOwnerInterface* AsTaskOwnerInterface = Cast<IGameplayTaskOwnerInterface>(TransientAvatar);
209   Если (AsTaskOwnerInterface)
211     Возвращает AsTaskOwnerInterface->GetGameplayTasksComponent(Task)
214 Возвращает nullptr
```

<a id="sym-246396"></a>

## UGameplayBehavior::GetGameplayTaskOwner

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 217 · function

```
AActor * UGameplayBehavior::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

AST · строки 217–222

```
220 Объявляет — const UAITask* AITask = Cast<UAITask>(Task);
221 Возвращает AITask ? AITask->GetAIController() : TransientAvatar
```

<a id="sym-246397"></a>

## UGameplayBehavior::GetGameplayTaskAvatar

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 224 · function

```
AActor * UGameplayBehavior::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

AST · строки 224–233

```
226 Если (TransientAvatar)
228   Возвращает TransientAvatar
231 Объявляет — const UAITask* AITask = Cast<UAITask>(Task);
232 Возвращает AITask && AITask->GetAIController() ? AITask->GetAIController()->GetPawn() : nullptr
```

<a id="sym-246398"></a>

## UGameplayBehavior::OnGameplayTaskActivated

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 235 · function

```
void UGameplayBehavior::OnGameplayTaskActivated(UGameplayTask & Task)
```

AST · строки 235–241

```
237 Вызывает UE_VLOG(GetOuter(), LogGameplayBehavior, Log, TEXT("Behavior %s Task STARTED %s") , *GetName(), *Task.GetName())
240 Вызывает ActiveTasks.Add(&Task)
```

<a id="sym-246399"></a>

## UGameplayBehavior::OnGameplayTaskDeactivated

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 243 · function

```
void UGameplayBehavior::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

AST · строки 243–249

```
245 Вызывает UE_VLOG(GetOuter(), LogGameplayBehavior, Log, TEXT("Behavior %s Task ENDED %s") , *GetName(), *Task.GetName())
248 Вызывает ActiveTasks.Remove(&Task)
```

<a id="sym-246400"></a>

## UGameplayBehavior::K2_EndBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 251 · function

```
void UGameplayBehavior::K2_EndBehavior(AActor * Avatar)
```

AST · строки 251–257

```
253 Если (Avatar)
255   Вызывает EndBehavior(*Avatar)
```

<a id="sym-246401"></a>

## UGameplayBehavior::K2_AbortBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 259 · function

```
void UGameplayBehavior::K2_AbortBehavior(AActor * Avatar)
```

AST · строки 259–265

```
261 Если (Avatar)
263   Вызывает AbortBehavior(*Avatar)
```

<a id="sym-246402"></a>

## UGameplayBehavior::K2_TriggerBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 267 · function

```
void UGameplayBehavior::K2_TriggerBehavior(AActor * Avatar,UGameplayBehaviorConfig * Config,AActor * SmartObjectOwner)
```

AST · строки 267–273

```
269 Если (Avatar)
271   Вызывает Trigger(*Avatar, Config, SmartObjectOwner)
```

<a id="sym-246403"></a>

## UGameplayBehavior::K2_GetNextActorIndexInSequence

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior.cpp, строка 275 · function

```
int32 UGameplayBehavior::K2_GetNextActorIndexInSequence(int32 CurrentIndex) const
```

AST · строки 275–288

```
278 Цикл — for (int32 Iteration = 1; Iteration < RelevantActors.Num(); ++Iteration)
280   Объявляет — const int32 Index = (Iteration + CurrentIndex) % RelevantActors.Num();
281   Если (RelevantActors[Index])
283     Возвращает Index
287 Возвращает INDEX_NONE
```

<a id="sym-246404"></a>

## UGameplayBehaviorConfig::GetBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorConfig.cpp, строка 10 · function

```
UGameplayBehavior * UGameplayBehaviorConfig::GetBehavior(UWorld & World) const
```

AST · строки 10–22

```
12 Если (!BehaviorClass)
14   Возвращает nullptr
17 Объявляет — UGameplayBehavior* BehaviorCDO = GetMutableDefault<UGameplayBehavior>(BehaviorClass);
19 Возвращает (BehaviorCDO && BehaviorCDO->IsInstanced(this)) ? NewObject<UGameplayBehavior>(&World, BehaviorClass) : BehaviorCDO
```

<a id="sym-246405"></a>

## UGameplayBehaviorConfig_Animation::UGameplayBehaviorConfig_Animation

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorConfig_Animation.cpp, строка 9 · function

```
UGameplayBehaviorConfig_Animation::UGameplayBehaviorConfig_Animation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в BehaviorClass значение UGameplayBehavior_AnimationBased::StaticClass()
```

<a id="sym-246406"></a>

## UGameplayBehaviorSubsystem::StopBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorSubsystem.cpp, строка 12 · function

```
bool UGameplayBehaviorSubsystem::StopBehavior(AActor & Avatar,const TSubclassOf<UGameplayBehavior> BehaviorToStop)
```

AST · строки 12–30

```
14 Объявляет — FAgentGameplayBehaviors* AgentData = AgentGameplayBehaviors.Find(&Avatar);
16 Если (AgentData)
18   Цикл — for (int32 Index = AgentData->Behaviors.Num() - 1; Index >= 0; --Index)
20     Объявляет — UGameplayBehavior* Beh = AgentData->Behaviors[Index];
22     Если (Beh && (!BehaviorToStop || Beh->IsA(BehaviorToStop)))
24       Вызывает Beh->EndBehavior(Avatar, /*bInterrupted=*/true)
29 Возвращает false
```

<a id="sym-246407"></a>

## UGameplayBehaviorSubsystem::OnBehaviorFinished

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorSubsystem.cpp, строка 32 · function

```
void UGameplayBehaviorSubsystem::OnBehaviorFinished(UGameplayBehavior & Behavior,AActor & Avatar,const bool bInterrupted)
```

AST · строки 32–45

```
34 Объявляет — FAgentGameplayBehaviors* AgentData = AgentGameplayBehaviors.Find(&Avatar);
36 Если (AgentData)
38   Объявляет — const int32 BehaviorIndex = AgentData->Behaviors.Find(&Behavior);
39   Если (BehaviorIndex != INDEX_NONE)
41     Вызывает Behavior.GetOnBehaviorFinishedDelegate().RemoveAll(this)
42     Вызывает AgentData->Behaviors.RemoveAtSwap(BehaviorIndex, EAllowShrinking::No)
```

<a id="sym-246408"></a>

## UGameplayBehaviorSubsystem::TriggerBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorSubsystem.cpp, строка 47 · function

```
bool UGameplayBehaviorSubsystem::TriggerBehavior(const UGameplayBehaviorConfig & Config,AActor & Avatar,AActor * SmartObjectOwner)
```

AST · строки 47–52

```
49 Объявляет — UWorld* World = Avatar.GetWorld();
50 Объявляет — UGameplayBehavior* Behavior = World ? Config.GetBehavior(*World) : nullptr;
51 Возвращает Behavior != nullptr && TriggerBehavior(*Behavior, Avatar, &Config, SmartObjectOwner)
```

<a id="sym-246409"></a>

## UGameplayBehaviorSubsystem::TriggerBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorSubsystem.cpp, строка 54 · function

```
bool UGameplayBehaviorSubsystem::TriggerBehavior(UGameplayBehavior & Behavior,AActor & Avatar,const UGameplayBehaviorConfig * Config,AActor * SmartObjectOwner)
```

AST · строки 54–58

```
56 Объявляет — UGameplayBehaviorSubsystem* Subsystem = GetCurrent(Avatar.GetWorld());
57 Возвращает Subsystem != nullptr && Subsystem->TriggerBehaviorImpl(Behavior, Avatar, Config, SmartObjectOwner)
```

<a id="sym-246410"></a>

## UGameplayBehaviorSubsystem::TriggerBehaviorImpl

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorSubsystem.cpp, строка 60 · function

```
bool UGameplayBehaviorSubsystem::TriggerBehaviorImpl(UGameplayBehavior & Behavior,AActor & Avatar,const UGameplayBehaviorConfig * Config,AActor * SmartObjectOwner)
```

AST · строки 60–72

```
62 Если (Behavior.Trigger(Avatar, Config, SmartObjectOwner))
64   Вызывает Behavior.GetOnBehaviorFinishedDelegate().AddUObject(this, &UGameplayBehaviorSubsystem::OnBehaviorFinished)
66   Объявляет — FAgentGameplayBehaviors& AgentData = AgentGameplayBehaviors.FindOrAdd(&Avatar);
67   Вызывает AgentData.Behaviors.Add(&Behavior)
69   Возвращает true
71 Возвращает false
```

<a id="sym-246411"></a>

## UGameplayBehaviorSubsystem::GetCurrent

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorSubsystem.cpp, строка 74 · function

```
UGameplayBehaviorSubsystem * UGameplayBehaviorSubsystem::GetCurrent(const UWorld * World)
```

AST · строки 74–77

```
76 Возвращает UWorld::GetSubsystem<UGameplayBehaviorSubsystem>(World)
```

<a id="sym-246412"></a>

## UGameplayBehavior_AnimationBased::UGameplayBehavior_AnimationBased

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior_AnimationBased.cpp, строка 14 · function

```
UGameplayBehavior_AnimationBased::UGameplayBehavior_AnimationBased(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-246413"></a>

## UGameplayBehavior_AnimationBased::Trigger

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior_AnimationBased.cpp, строка 20 · function

```
bool UGameplayBehavior_AnimationBased::Trigger(AActor & InAvatar,const UGameplayBehaviorConfig * Config,AActor * SmartObjectOwner)
```

AST · строки 20–31

```
22 Объявляет — const UGameplayBehaviorConfig_Animation* AnimConfig = Cast<const UGameplayBehaviorConfig_Animation>(Config);
23 Если (AnimConfig == nullptr || AnimConfig->GetMontage() == nullptr)
25   Вызывает UE_VLOG(&InAvatar, LogGameplayBehavior, Log, TEXT("Failed to trigger behavior %s due to %s being null") , *InAvatar.GetName(), AnimConfig ? TEXT("Config->Montage") : TEXT("Config"))
27   Возвращает false
30 Возвращает PlayMontage(InAvatar, *AnimConfig->GetMontage(), AnimConfig->GetPlayRate(), AnimConfig->GetStartSectionName(), AnimConfig->IsLooped())
```

<a id="sym-246414"></a>

## UGameplayBehavior_AnimationBased::PlayMontage

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior_AnimationBased.cpp, строка 33 · function

```
bool UGameplayBehavior_AnimationBased::PlayMontage(AActor & InAvatar,UAnimMontage & AnimMontage,const float InPlayRate,const FName StartSectionName,const bool bLoop)
```

AST · строки 33–68

```
35 Объявляет — bool bSuccess = false;
36 Объявляет — UAbilitySystemComponent* ASC = Cast<UAbilitySystemComponent>(InAvatar.FindComponentByClass(UAbilitySystemComponent::StaticClass()));
38 Если (ASC)
40   Объявляет — FGameplayAbilityActivationInfo ActivationInfo(&InAvatar);
41   Записывает в ActivationInfo.bCanBeEndedByOtherInstance значение true
42   Объявляет — const float PlaybackLength = ASC->PlayMontage(/*InAnimatingAbility=*/nullptr, ActivationInfo, &AnimMontage, InPlayRate, StartSectionName);
43   Если (PlaybackLength > 0)
45     Объявляет — FMontagePlaybackData* PlaybackData = ActivePlayback.FindByPredicate([&](const FMontagePlaybackData& Entry) { return Entry == &InAvatar; });
46     Если (PlaybackData == nullptr)
48       Записывает в PlaybackData значение &ActivePlayback.Add_GetRef(FMontagePlaybackData(InAvatar, AnimMontage, InPlayRate, StartSectionName, bLoop))
50     Вызывает check(PlaybackData)
51     Записывает в PlaybackData->AbilityComponent значение ASC
55     Объявляет — UWorld* World = InAvatar.GetWorld();
56     Если (World)
58       Записывает в PlaybackData->TimerDelegate значение FTimerDelegate::CreateUObject(this, &UGameplayBehavior_AnimationBased::OnMontageFinished, &AnimMontage, false, &InAvatar)
60       Вызывает World->GetTimerManager().SetTimer(PlaybackData->TimerHandle, PlaybackData->TimerDelegate, PlaybackLength, /*bLoop=*/false)
63     Записывает в bSuccess значение true
67 Возвращает bSuccess
```

<a id="sym-246415"></a>

## UGameplayBehavior_AnimationBased::PlayMontage::__anon3b8ae1b60102

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior_AnimationBased.cpp, строка 45 · function

```
UGameplayBehavior_AnimationBased::PlayMontage::__anon3b8ae1b60102(const FMontagePlaybackData& Entry)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [&]
45 Возвращает Entry == &InAvatar
```

<a id="sym-246416"></a>

## UGameplayBehavior_AnimationBased::EndBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior_AnimationBased.cpp, строка 70 · function

```
void UGameplayBehavior_AnimationBased::EndBehavior(AActor & InAvatar,const bool bInterrupted)
```

AST · строки 70–93

```
72 Если (bInterrupted)
76   Объявляет — FMontagePlaybackData* PlaybackData = ActivePlayback.FindByPredicate([&](const FMontagePlaybackData& Entry) { return Entry == &InAvatar; });
77   Если (PlaybackData)
79     Объявляет — UWorld* World = InAvatar.GetWorld();
80     Если (World && PlaybackData->TimerHandle.IsValid())
82       Вызывает World->GetTimerManager().ClearTimer(PlaybackData->TimerHandle)
84     Если (PlaybackData->AbilityComponent && PlaybackData->AnimMontage)
86       Вызывает PlaybackData->AbilityComponent->StopMontageIfCurrent(*PlaybackData->AnimMontage)
88     Вызывает ActivePlayback.RemoveSingleSwap(*PlaybackData, EAllowShrinking::No)
92 Вызывает Super::EndBehavior(InAvatar, bInterrupted)
```

<a id="sym-246417"></a>

## UGameplayBehavior_AnimationBased::EndBehavior::__anon3b8ae1b60202

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior_AnimationBased.cpp, строка 76 · function

```
UGameplayBehavior_AnimationBased::EndBehavior::__anon3b8ae1b60202(const FMontagePlaybackData& Entry)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [&]
76 Возвращает Entry == &InAvatar
```

<a id="sym-246418"></a>

## UGameplayBehavior_AnimationBased::OnMontageFinished

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior_AnimationBased.cpp, строка 95 · function

```
void UGameplayBehavior_AnimationBased::OnMontageFinished(UAnimMontage * Montage,bool bInterrupted,AActor * InAvatar)
```

AST · строки 95–129

```
97 Объявляет — FMontagePlaybackData* PlaybackData = ActivePlayback.FindByPredicate([&](const FMontagePlaybackData& Entry) { return Entry == InAvatar; });
98 Вызывает UE_LOGF(LogGameplayBehavior, Error, "Added log!")
100 Если (PlaybackData != nullptr)
102   Вызывает check(Montage && InAvatar)
104   Если (bInterrupted == true || PlaybackData->bLoop == false || PlaybackData->AbilityComponent == nullptr)
107     Вызывает ActivePlayback.RemoveSingleSwap(*PlaybackData, EAllowShrinking::No)
108     Вызывает EndBehavior(*InAvatar, bInterrupted)
110   Иначе
113     Объявляет — FGameplayAbilityActivationInfo ActivationInfo(InAvatar);
114     Записывает в ActivationInfo.bCanBeEndedByOtherInstance значение true
115     Объявляет — const float PlaybackLength = PlaybackData->AbilityComponent->PlayMontage(/*InAnimatingAbility=*/nullptr, ActivationInfo, Montage, PlaybackData->PlayRate, PlaybackData->SectionName);
117     Если (PlaybackLength > 0)
121       Объявляет — UWorld* World = InAvatar->GetWorld();
122       Если (World)
124         Вызывает World->GetTimerManager().SetTimer(PlaybackData->TimerHandle, PlaybackData->TimerDelegate, PlaybackLength, /*bLoop=*/false)
```

<a id="sym-246419"></a>

## UGameplayBehavior_AnimationBased::OnMontageFinished::__anon3b8ae1b60302

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehavior_AnimationBased.cpp, строка 97 · function

```
UGameplayBehavior_AnimationBased::OnMontageFinished::__anon3b8ae1b60302(const FMontagePlaybackData& Entry)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [&]
97 Возвращает Entry == InAvatar
```

<a id="sym-246420"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::StopGameplayBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsBlueprintFunctionLibrary.cpp, строка 11 · function

```
bool UGameplayBehaviorsBlueprintFunctionLibrary::StopGameplayBehavior(TSubclassOf<UGameplayBehavior> GameplayBehaviorClass,AActor * Avatar)
```

AST · строки 11–19

```
13 Если (Avatar == nullptr || !GameplayBehaviorClass)
15   Возвращает false
18 Возвращает false
```

<a id="sym-246421"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::GetBlackboardValueAsGameplayTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsBlueprintFunctionLibrary.cpp, строка 21 · function

```
FGameplayTagContainer UGameplayBehaviorsBlueprintFunctionLibrary::GetBlackboardValueAsGameplayTag(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 21–25

```
23 Объявляет — UBlackboardComponent* BlackboardComp = UBTFunctionLibrary::GetOwnersBlackboard(NodeOwner);
24 Возвращает GetBlackboardValueAsGameplayTagFromBlackboardComp(BlackboardComp, Key.SelectedKeyName)
```

<a id="sym-246422"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::SetBlackboardValueAsGameplayTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsBlueprintFunctionLibrary.cpp, строка 27 · function

```
void UGameplayBehaviorsBlueprintFunctionLibrary::SetBlackboardValueAsGameplayTag(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FGameplayTagContainer Value)
```

AST · строки 27–31

```
29 Объявляет — UBlackboardComponent* BlackboardComp = UBTFunctionLibrary::GetOwnersBlackboard(NodeOwner);
30 Вызывает SetValueAsGameplayTagForBlackboardComp(BlackboardComp, Key.SelectedKeyName, Value)
```

<a id="sym-246423"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::AddGameplayTagFilterToBlackboardKeySelector

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsBlueprintFunctionLibrary.cpp, строка 33 · function

```
void UGameplayBehaviorsBlueprintFunctionLibrary::AddGameplayTagFilterToBlackboardKeySelector(FBlackboardKeySelector & InSelector,UObject * Owner,FName PropertyName)
```

AST · строки 33–37

```
35 Объявляет — const FString FilterName = PropertyName.ToString() + TEXT("_GameplayTag");
36 Вызывает InSelector.AllowedTypes.Add(NewObject<UBlackboardKeyType_GameplayTag>(Owner, *FilterName))
```

<a id="sym-246424"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::GetBlackboardValueAsGameplayTagFromBlackboardComp

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsBlueprintFunctionLibrary.cpp, строка 39 · function

```
FGameplayTagContainer UGameplayBehaviorsBlueprintFunctionLibrary::GetBlackboardValueAsGameplayTagFromBlackboardComp(UBlackboardComponent * BlackboardComp,const FName & KeyName)
```

AST · строки 39–42

```
41 Возвращает BlackboardComp ? BlackboardComp->GetValue<UBlackboardKeyType_GameplayTag>(KeyName) : FGameplayTagContainer::EmptyContainer
```

<a id="sym-246425"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::SetValueAsGameplayTagForBlackboardComp

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsBlueprintFunctionLibrary.cpp, строка 45 · function

```
void UGameplayBehaviorsBlueprintFunctionLibrary::SetValueAsGameplayTagForBlackboardComp(UBlackboardComponent * BlackboardComp,const FName & KeyName,FGameplayTagContainer GameplayTagValue)
```

AST · строки 45–52

```
47 Если (BlackboardComp)
49   Объявляет — const FBlackboard::FKey KeyID = BlackboardComp->GetKeyID(KeyName);
50   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_GameplayTag>(KeyID, GameplayTagValue)
```

<a id="sym-246426"></a>

## FGameplayBehaviorsModule::StartupModule

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsModule.cpp, строка 10 · prototype

```
void FGameplayBehaviorsModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-246427"></a>

## FGameplayBehaviorsModule::ShutdownModule

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsModule.cpp, строка 11 · prototype

```
void FGameplayBehaviorsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0247.md#sym-246429)

<a id="sym-246428"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FGameplayBehaviorsModule,GameplayBehaviorsModule)
```

Границы Ctags · строки 14–21

```
17 Пустое тело функции.
```

<a id="sym-246429"></a>

## FGameplayBehaviorsModule::ShutdownModule

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Private/GameplayBehaviorsModule.cpp, строка 23 · function

```
void FGameplayBehaviorsModule::ShutdownModule()
```

AST · строки 23–29

```
24 Пустое тело функции.
```

<a id="sym-246430"></a>

## UBTDecorator_GameplayTagQuery::UBTDecorator_GameplayTagQuery

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 24 · prototype

```
UBTDecorator_GameplayTagQuery::UBTDecorator_GameplayTagQuery(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246342)

<a id="sym-246431"></a>

## UBTDecorator_GameplayTagQuery::CalculateRawConditionValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 26 · prototype

```
UE_API bool UBTDecorator_GameplayTagQuery::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246343)

<a id="sym-246432"></a>

## UBTDecorator_GameplayTagQuery::OnGameplayTagInQueryChanged

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 29 · prototype

```
void UBTDecorator_GameplayTagQuery::OnGameplayTagInQueryChanged(const FGameplayTag InTag,int32 NewCount,TWeakObjectPtr<UBehaviorTreeComponent> BehaviorTreeComponent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246344)

Комментарий исходника

```
Callback for when a tag in our query changes
```

<a id="sym-246433"></a>

## UBTDecorator_GameplayTagQuery::GetStaticDescription

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 31 · prototype

```
UE_API FString UBTDecorator_GameplayTagQuery::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246345)

<a id="sym-246434"></a>

## UBTDecorator_GameplayTagQuery::InitializeMemory

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 33 · prototype

```
UE_API void UBTDecorator_GameplayTagQuery::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246346)

<a id="sym-246435"></a>

## UBTDecorator_GameplayTagQuery::CleanupMemory

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 34 · prototype

```
UE_API void UBTDecorator_GameplayTagQuery::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246347)

<a id="sym-246436"></a>

## UBTDecorator_GameplayTagQuery::OnBecomeRelevant

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 49 · prototype

```
UE_API void UBTDecorator_GameplayTagQuery::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0247.md#sym-246348)

Комментарий исходника

```
called when execution flow controller becomes active
```

<a id="sym-246437"></a>

## UBTDecorator_GameplayTagQuery::OnCeaseRelevant

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 52 · prototype

```
UE_API void UBTDecorator_GameplayTagQuery::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0247.md#sym-246349)

Комментарий исходника

```
called when execution flow controller becomes inactive
```

<a id="sym-246438"></a>

## UBTDecorator_GameplayTagQuery::GetInstanceMemorySize

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 54 · prototype

```
UE_API uint16 UBTDecorator_GameplayTagQuery::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246350)

<a id="sym-246439"></a>

## UBTDecorator_GameplayTagQuery::CacheGameplayTagsInsideQuery

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 62 · prototype

```
UE_API void UBTDecorator_GameplayTagQuery::CacheGameplayTagsInsideQuery()
```

[Разбор связанной реализации](symbols-0247.md#sym-246351)

Комментарий исходника

```
Get the array of tags onto which we need to add delegates 
The gameplay tag interface forces us to allocate everytime we 
want to know the list of gameplay tags inside a query so we 
do this only once and cache it.
```

<a id="sym-246440"></a>

## UBTDecorator_GameplayTagQuery::GetErrorMessage

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 63 · prototype

```
UE_API FString UBTDecorator_GameplayTagQuery::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246353)

<a id="sym-246441"></a>

## UBTDecorator_GameplayTagQuery::PostEditChangeProperty

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 64 · prototype

```
UE_API void UBTDecorator_GameplayTagQuery::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0247.md#sym-246352)

<a id="sym-246442"></a>

## UBTDecorator_GameplayTagQuery::InitializeFromAsset

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTDecorator_GameplayTagQuery.h, строка 67 · prototype

```
UE_API void UBTDecorator_GameplayTagQuery::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-0247.md#sym-246354)

<a id="sym-246443"></a>

## UBTTask_SetKeyValueGameplayTag::UBTTask_SetKeyValueGameplayTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTTask_SetKeyValueGameplayTag.h, строка 15 · prototype

```
UBTTask_SetKeyValueGameplayTag::UBTTask_SetKeyValueGameplayTag(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246355)

<a id="sym-246444"></a>

## UBTTask_SetKeyValueGameplayTag::ExecuteTask

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTTask_SetKeyValueGameplayTag.h, строка 17 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueGameplayTag::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0247.md#sym-246356)

<a id="sym-246445"></a>

## UBTTask_SetKeyValueGameplayTag::GetStaticDescription

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTTask_SetKeyValueGameplayTag.h, строка 18 · prototype

```
FString UBTTask_SetKeyValueGameplayTag::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246357)

<a id="sym-246446"></a>

## UBTTask_StopGameplayBehavior::UBTTask_StopGameplayBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTTask_StopGameplayBehavior.h, строка 20 · prototype

```
UE_API UBTTask_StopGameplayBehavior::UBTTask_StopGameplayBehavior(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246358)

<a id="sym-246447"></a>

## UBTTask_StopGameplayBehavior::ExecuteTask

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTTask_StopGameplayBehavior.h, строка 22 · prototype

```
UE_API EBTNodeResult::Type UBTTask_StopGameplayBehavior::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0247.md#sym-246359)

<a id="sym-246448"></a>

## UBTTask_StopGameplayBehavior::GetInstanceMemorySize

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTTask_StopGameplayBehavior.h, строка 23 · function

```
uint16 UBTTask_StopGameplayBehavior::GetInstanceMemorySize() const
```

AST · строки 23–23

```
23 Возвращает 0
```

<a id="sym-246449"></a>

## UBTTask_StopGameplayBehavior::GetStaticDescription

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/BTTask_StopGameplayBehavior.h, строка 25 · prototype

```
UE_API FString UBTTask_StopGameplayBehavior::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246360)

<a id="sym-246450"></a>

## UGameplayBehaviorConfig_BehaviorTree::UGameplayBehaviorConfig_BehaviorTree

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/GameplayBehaviorConfig_BehaviorTree.h, строка 19 · prototype

```
UE_API UGameplayBehaviorConfig_BehaviorTree::UGameplayBehaviorConfig_BehaviorTree(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246361)

<a id="sym-246451"></a>

## UGameplayBehaviorConfig_BehaviorTree::GetBehaviorTree

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/GameplayBehaviorConfig_BehaviorTree.h, строка 21 · prototype

```
UE_API UBehaviorTree * UGameplayBehaviorConfig_BehaviorTree::GetBehaviorTree() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246362)

<a id="sym-246452"></a>

## UGameplayBehaviorConfig_BehaviorTree::ShouldStorePreviousBT

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/GameplayBehaviorConfig_BehaviorTree.h, строка 22 · function

```
bool UGameplayBehaviorConfig_BehaviorTree::ShouldStorePreviousBT() const
```

AST · строки 22–22

```
22 Возвращает bRevertToPreviousBTOnFinish
```

<a id="sym-246453"></a>

## UGameplayBehavior_BehaviorTree::UGameplayBehavior_BehaviorTree

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/GameplayBehavior_BehaviorTree.h, строка 20 · prototype

```
UE_API UGameplayBehavior_BehaviorTree::UGameplayBehavior_BehaviorTree(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246363)

<a id="sym-246454"></a>

## UGameplayBehavior_BehaviorTree::Trigger

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/GameplayBehavior_BehaviorTree.h, строка 23 · prototype

```
UE_API bool UGameplayBehavior_BehaviorTree::Trigger(AActor & InAvatar,const UGameplayBehaviorConfig * Config=nullptr,AActor * SmartObjectOwner=nullptr)
```

[Разбор связанной реализации](symbols-0247.md#sym-246364)

<a id="sym-246455"></a>

## UGameplayBehavior_BehaviorTree::EndBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/GameplayBehavior_BehaviorTree.h, строка 24 · prototype

```
UE_API void UGameplayBehavior_BehaviorTree::EndBehavior(AActor & InAvatar,const bool bInterrupted)
```

[Разбор связанной реализации](symbols-0247.md#sym-246367)

<a id="sym-246456"></a>

## UGameplayBehavior_BehaviorTree::NeedsInstance

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/GameplayBehavior_BehaviorTree.h, строка 25 · prototype

```
UE_API bool UGameplayBehavior_BehaviorTree::NeedsInstance(const UGameplayBehaviorConfig * Config) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246368)

<a id="sym-246457"></a>

## UGameplayBehavior_BehaviorTree::OnTimerTick

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/GameplayBehavior_BehaviorTree.h, строка 27 · prototype

```
UE_API void UGameplayBehavior_BehaviorTree::OnTimerTick()
```

[Разбор связанной реализации](symbols-0247.md#sym-246365)

<a id="sym-246458"></a>

## UGameplayBehavior_BehaviorTree::OnPossessedPawnChanged

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/GameplayBehavior_BehaviorTree.h, строка 30 · prototype

```
UE_API void UGameplayBehavior_BehaviorTree::OnPossessedPawnChanged(APawn * OldPawn,APawn * NewPawn)
```

[Разбор связанной реализации](symbols-0247.md#sym-246366)

<a id="sym-246459"></a>

## FValueOrBBKey_GameplayTagContainer::FValueOrBBKey_GameplayTagContainer

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/ValueOrBBKey_GameplayTag.h, строка 15 · function

```
FValueOrBBKey_GameplayTagContainer::FValueOrBBKey_GameplayTagContainer(FGameplayTagContainer Default=FGameplayTagContainer ())
```

AST · строки 15–16

```
16 Инициализирует — : DefaultValue(MoveTemp(Default))
16 Пустое тело функции.
```

<a id="sym-246460"></a>

## FValueOrBBKey_GameplayTagContainer::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/ValueOrBBKey_GameplayTag.h, строка 17 · prototype

```
FGameplayTagContainer FValueOrBBKey_GameplayTagContainer::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246372)

<a id="sym-246461"></a>

## FValueOrBBKey_GameplayTagContainer::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/ValueOrBBKey_GameplayTag.h, строка 18 · prototype

```
FGameplayTagContainer FValueOrBBKey_GameplayTagContainer::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246373)

<a id="sym-246462"></a>

## FValueOrBBKey_GameplayTagContainer::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/ValueOrBBKey_GameplayTag.h, строка 19 · prototype

```
FGameplayTagContainer FValueOrBBKey_GameplayTagContainer::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246370)

<a id="sym-246463"></a>

## FValueOrBBKey_GameplayTagContainer::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/ValueOrBBKey_GameplayTag.h, строка 20 · prototype

```
FGameplayTagContainer FValueOrBBKey_GameplayTagContainer::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246371)

<a id="sym-246464"></a>

## FValueOrBBKey_GameplayTagContainer::SerializeFromMismatchedTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/ValueOrBBKey_GameplayTag.h, строка 22 · prototype

```
bool FValueOrBBKey_GameplayTagContainer::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0247.md#sym-246374)

<a id="sym-246465"></a>

## FValueOrBBKey_GameplayTagContainer::IsCompatibleType

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/ValueOrBBKey_GameplayTag.h, строка 25 · prototype

```
bool FValueOrBBKey_GameplayTagContainer::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246376)

<a id="sym-246466"></a>

## FValueOrBBKey_GameplayTagContainer::ToString

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/ValueOrBBKey_GameplayTag.h, строка 28 · prototype

```
FString FValueOrBBKey_GameplayTagContainer::ToString() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246369)

<a id="sym-246467"></a>

## UValueOrBBKey_GameplayTagBlueprintUtility::GetTagContainer

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/AI/ValueOrBBKey_GameplayTag.h, строка 41 · prototype

```
FGameplayTagContainer UValueOrBBKey_GameplayTagBlueprintUtility::GetTagContainer(const FValueOrBBKey_GameplayTagContainer & Value,const UBehaviorTreeComponent * BehaviorTreeComp)
```

[Разбор связанной реализации](symbols-0247.md#sym-246375)

<a id="sym-246468"></a>

## UBlackboardKeyType_GameplayTag::UBlackboardKeyType_GameplayTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 19 · prototype

```
UE_API UBlackboardKeyType_GameplayTag::UBlackboardKeyType_GameplayTag(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246377)

<a id="sym-246469"></a>

## UBlackboardKeyType_GameplayTag::GetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 24 · prototype

```
UE_API FGameplayTagContainer UBlackboardKeyType_GameplayTag::GetValue(const UBlackboardKeyType_GameplayTag * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-0247.md#sym-246378)

<a id="sym-246470"></a>

## UBlackboardKeyType_GameplayTag::SetValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 25 · prototype

```
UE_API bool UBlackboardKeyType_GameplayTag::SetValue(UBlackboardKeyType_GameplayTag * KeyOb,uint8 * RawData,const FGameplayTagContainer & Value)
```

[Разбор связанной реализации](symbols-0247.md#sym-246379)

<a id="sym-246471"></a>

## UBlackboardKeyType_GameplayTag::CompareValues

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 27 · prototype

```
UE_API EBlackboardCompare::Type UBlackboardKeyType_GameplayTag::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246380)

<a id="sym-246472"></a>

## UBlackboardKeyType_GameplayTag::DescribeValue

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 34 · prototype

```
UE_API FString UBlackboardKeyType_GameplayTag::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246381)

<a id="sym-246473"></a>

## UBlackboardKeyType_GameplayTag::TestTextOperation

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 35 · prototype

```
UE_API bool UBlackboardKeyType_GameplayTag::TestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246382)

<a id="sym-246474"></a>

## UBlackboardKeyType_GameplayTag::CopyValues

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 36 · prototype

```
UE_API void UBlackboardKeyType_GameplayTag::CopyValues(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock,const UBlackboardKeyType * SourceKeyOb,const uint8 * SourceBlock)
```

[Разбор связанной реализации](symbols-0247.md#sym-246383)

<a id="sym-246475"></a>

## UBlackboardKeyType_GameplayTag::InitializeMemory

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 37 · prototype

```
UE_API void UBlackboardKeyType_GameplayTag::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-0247.md#sym-246384)

<a id="sym-246476"></a>

## UBlackboardKeyType_GameplayTag::Clear

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 38 · prototype

```
UE_API void UBlackboardKeyType_GameplayTag::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-0247.md#sym-246385)

<a id="sym-246477"></a>

## UBlackboardKeyType_GameplayTag::IsEmpty

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/BlackboardKeyType_GameplayTag.h, строка 39 · prototype

```
UE_API bool UBlackboardKeyType_GameplayTag::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246386)

<a id="sym-246478"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameplayBehavior,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-246479"></a>

## UGameplayBehavior::UGameplayBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 40 · prototype

```
UE_API UGameplayBehavior::UGameplayBehavior(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246388)

<a id="sym-246480"></a>

## UGameplayBehavior::PostInitProperties

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 42 · prototype

```
UE_API void UGameplayBehavior::PostInitProperties()
```

[Разбор связанной реализации](symbols-0247.md#sym-246389)

<a id="sym-246481"></a>

## UGameplayBehavior::BeginDestroy

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 43 · prototype

```
UE_API void UGameplayBehavior::BeginDestroy()
```

[Разбор связанной реализации](symbols-0247.md#sym-246390)

<a id="sym-246482"></a>

## UGameplayBehavior::GetWorld

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 44 · prototype

```
UE_API UWorld * UGameplayBehavior::GetWorld() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246391)

<a id="sym-246483"></a>

## UGameplayBehavior::Trigger

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 60 · prototype

```
UE_API bool UGameplayBehavior::Trigger(AActor & Avatar,const UGameplayBehaviorConfig * Config=nullptr,AActor * SmartObjectOwner=nullptr)
```

[Разбор связанной реализации](symbols-0247.md#sym-246392)

Комментарий исходника

```
Default implementation will trigger the appropriate Blueprint event based on 
their presence in the script and in the following priority:
 1. OnTriggeredCharacter if used and Avatar is a Character
 2. OnTriggeredPawn if used and Avatar is a Pawn
 3. OnTriggered if used

Subclasses can override this method to control the whole flow
@param Avatar The actor on which the behavior should be execute
@param Config Configuration parameters of the behavior
@param SmartObjectOwner The actor associated to the smart object

@return True if behavior was triggered and caller should register to OnBehaviorFinished to be notified on completion
```

<a id="sym-246484"></a>

## UGameplayBehavior::EndBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 61 · prototype

```
UE_API void UGameplayBehavior::EndBehavior(AActor & Avatar,const bool bInterrupted=false)
```

[Разбор связанной реализации](symbols-0247.md#sym-246393)

<a id="sym-246485"></a>

## UGameplayBehavior::AbortBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 62 · function

```
void UGameplayBehavior::AbortBehavior(AActor & Avatar)
```

Передаёт управление EndBehavior с аргументами Avatar, /*bInterrupted=*/true. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает EndBehavior(Avatar, /*bInterrupted=*/true)
```

<a id="sym-246486"></a>

## UGameplayBehavior::GetOnBehaviorFinishedDelegate

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 64 · function

```
FOnGameplayBehaviorFinished & UGameplayBehavior::GetOnBehaviorFinishedDelegate()
```

Границы Ctags · строки 64–64

```
64 Возвращает OnBehaviorFinished
```

<a id="sym-246487"></a>

## UGameplayBehavior::GetDynamicLocation

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 67 · prototype

```
UE_API TOptional<FVector> UGameplayBehavior::GetDynamicLocation(const AActor * InAvatar=nullptr,const UGameplayBehaviorConfig * InConfig=nullptr,const AActor * InSmartObjectOwner=nullptr) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246394)

Комментарий исходника

```
Can return (it's optional) a dynamic location to use this gameplay behavior
```

<a id="sym-246488"></a>

## UGameplayBehavior::IsInstanced

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 75 · function

```
bool UGameplayBehavior::IsInstanced(const UGameplayBehaviorConfig * Config) const
```

AST · строки 75–81

```
77 Возвращает (HasAnyFlags(RF_ClassDefaultObject) == false) || InstantiationPolicy == EGameplayBehaviorInstantiationPolicy::Instantiate || (InstantiationPolicy == EGameplayBehaviorInstantiationPolicy::ConditionallyInstantiate && NeedsInstance(Config))
```

<a id="sym-246489"></a>

## UGameplayBehavior::SetRelevantActors

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 83 · function

```
void UGameplayBehavior::SetRelevantActors(const TArray<AActor * > & InRelevantActors)
```

Выполняет присваивание RelevantActors из InRelevantActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–83

```
83 Записывает в RelevantActors значение InRelevantActors
```

<a id="sym-246490"></a>

## UGameplayBehavior::GetAvatar

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 84 · function

```
AActor * UGameplayBehavior::GetAvatar() const
```

AST · строки 84–84

```
84 Возвращает TransientAvatar
```

<a id="sym-246491"></a>

## UGameplayBehavior::GetGameplayTasksComponent

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 87 · prototype

```
UE_API UGameplayTasksComponent * UGameplayBehavior::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246395)

Комментарий исходника

```
BEGIN IGameplayTaskOwnerInterface
```

<a id="sym-246492"></a>

## UGameplayBehavior::GetGameplayTaskOwner

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 88 · prototype

```
UE_API AActor * UGameplayBehavior::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246396)

<a id="sym-246493"></a>

## UGameplayBehavior::GetGameplayTaskAvatar

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 89 · prototype

```
UE_API AActor * UGameplayBehavior::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246397)

<a id="sym-246494"></a>

## UGameplayBehavior::GetGameplayTaskDefaultPriority

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 90 · function

```
uint8 UGameplayBehavior::GetGameplayTaskDefaultPriority() const
```

AST · строки 90–90

```
90 Возвращает FGameplayTasks::ScriptedPriority
```

<a id="sym-246495"></a>

## UGameplayBehavior::OnGameplayTaskActivated

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 91 · prototype

```
UE_API void UGameplayBehavior::OnGameplayTaskActivated(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-0247.md#sym-246398)

<a id="sym-246496"></a>

## UGameplayBehavior::OnGameplayTaskDeactivated

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 92 · prototype

```
UE_API void UGameplayBehavior::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-0247.md#sym-246399)

<a id="sym-246497"></a>

## UGameplayBehavior::K2_OnTriggered

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 102 · prototype

```
UE_API void UGameplayBehavior::K2_OnTriggered(AActor * Avatar,const UGameplayBehaviorConfig * Config=nullptr,AActor * SmartObjectOwner=nullptr)
```

Явное объявление · строки 102–102

```
102 Объявляет событие UGameplayBehavior::K2_OnTriggered для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-246498"></a>

## UGameplayBehavior::K2_OnTriggeredPawn

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 105 · prototype

```
UE_API void UGameplayBehavior::K2_OnTriggeredPawn(APawn * Avatar,const UGameplayBehaviorConfig * Config=nullptr,AActor * SmartObjectOwner=nullptr)
```

Явное объявление · строки 105–105

```
105 Объявляет событие UGameplayBehavior::K2_OnTriggeredPawn для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-246499"></a>

## UGameplayBehavior::K2_OnTriggeredCharacter

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 108 · prototype

```
UE_API void UGameplayBehavior::K2_OnTriggeredCharacter(ACharacter * Avatar,const UGameplayBehaviorConfig * Config=nullptr,AActor * SmartObjectOwner=nullptr)
```

Явное объявление · строки 108–108

```
108 Объявляет событие UGameplayBehavior::K2_OnTriggeredCharacter для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-246500"></a>

## UGameplayBehavior::K2_OnFinished

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 111 · prototype

```
UE_API void UGameplayBehavior::K2_OnFinished(AActor * Avatar,bool bWasInterrupted)
```

Явное объявление · строки 111–111

```
111 Объявляет событие UGameplayBehavior::K2_OnFinished для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-246501"></a>

## UGameplayBehavior::K2_OnFinishedPawn

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 114 · prototype

```
UE_API void UGameplayBehavior::K2_OnFinishedPawn(APawn * Avatar,bool bWasInterrupted)
```

Явное объявление · строки 114–114

```
114 Объявляет событие UGameplayBehavior::K2_OnFinishedPawn для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-246502"></a>

## UGameplayBehavior::K2_OnFinishedCharacter

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 117 · prototype

```
UE_API void UGameplayBehavior::K2_OnFinishedCharacter(ACharacter * Avatar,bool bWasInterrupted)
```

Явное объявление · строки 117–117

```
117 Объявляет событие UGameplayBehavior::K2_OnFinishedCharacter для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-246503"></a>

## UGameplayBehavior::K2_EndBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 120 · prototype

```
UE_API void UGameplayBehavior::K2_EndBehavior(AActor * Avatar)
```

[Разбор связанной реализации](symbols-0247.md#sym-246400)

<a id="sym-246504"></a>

## UGameplayBehavior::K2_AbortBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 123 · prototype

```
UE_API void UGameplayBehavior::K2_AbortBehavior(AActor * Avatar)
```

[Разбор связанной реализации](symbols-0247.md#sym-246401)

<a id="sym-246505"></a>

## UGameplayBehavior::K2_TriggerBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 126 · prototype

```
UE_API void UGameplayBehavior::K2_TriggerBehavior(AActor * Avatar,UGameplayBehaviorConfig * Config=nullptr,AActor * SmartObjectOwner=nullptr)
```

[Разбор связанной реализации](symbols-0247.md#sym-246402)

<a id="sym-246506"></a>

## UGameplayBehavior::K2_GetNextActorIndexInSequence

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 130 · prototype

```
UE_API int32 UGameplayBehavior::K2_GetNextActorIndexInSequence(int32 CurrentIndex=0) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246403)

Комментарий исходника

```
@return None if there's no actors or only the one under the index of CurrentIndex is valid
```

<a id="sym-246507"></a>

## UGameplayBehavior::NeedsInstance

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior.h, строка 133 · function

```
bool UGameplayBehavior::NeedsInstance(const UGameplayBehaviorConfig * Config) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-246508"></a>

## UGameplayBehaviorConfig::GetBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorConfig.h, строка 22 · prototype

```
UE_API UGameplayBehavior * UGameplayBehaviorConfig::GetBehavior(UWorld & World) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246404)

Комментарий исходника

```
Depending on the specific UGameplayBehavior class returns an instance or CDO of BehaviorClass.
```

<a id="sym-246509"></a>

## UGameplayBehaviorConfig_Animation::UGameplayBehaviorConfig_Animation

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorConfig_Animation.h, строка 17 · prototype

```
UE_API UGameplayBehaviorConfig_Animation::UGameplayBehaviorConfig_Animation(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246405)

<a id="sym-246510"></a>

## UGameplayBehaviorConfig_Animation::GetMontage

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorConfig_Animation.h, строка 22 · function

```
UAnimMontage * UGameplayBehaviorConfig_Animation::GetMontage() const
```

Возвращает результат AnimMontage.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает AnimMontage.Get()
```

<a id="sym-246511"></a>

## UGameplayBehaviorConfig_Animation::GetPlayRate

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorConfig_Animation.h, строка 23 · function

```
float UGameplayBehaviorConfig_Animation::GetPlayRate() const
```

AST · строки 23–23

```
23 Возвращает PlayRate
```

<a id="sym-246512"></a>

## UGameplayBehaviorConfig_Animation::GetStartSectionName

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorConfig_Animation.h, строка 24 · function

```
FName UGameplayBehaviorConfig_Animation::GetStartSectionName() const
```

AST · строки 24–24

```
24 Возвращает StartSectionName
```

<a id="sym-246513"></a>

## UGameplayBehaviorConfig_Animation::IsLooped

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorConfig_Animation.h, строка 25 · function

```
bool UGameplayBehaviorConfig_Animation::IsLooped() const
```

AST · строки 25–25

```
25 Возвращает (bLoop != 0)
```

<a id="sym-246514"></a>

## UGameplayBehaviorSubsystem::GetCurrent

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorSubsystem.h, строка 32 · prototype

```
UE_API UGameplayBehaviorSubsystem * UGameplayBehaviorSubsystem::GetCurrent(const UWorld * World)
```

[Разбор связанной реализации](symbols-0247.md#sym-246411)

<a id="sym-246515"></a>

## UGameplayBehaviorSubsystem::TriggerBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorSubsystem.h, строка 33 · prototype

```
UE_API bool UGameplayBehaviorSubsystem::TriggerBehavior(const UGameplayBehaviorConfig & Config,AActor & Avatar,AActor * SmartObjectOwner=nullptr)
```

[Разбор связанной реализации](symbols-0247.md#sym-246408)

<a id="sym-246516"></a>

## UGameplayBehaviorSubsystem::TriggerBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorSubsystem.h, строка 34 · prototype

```
UE_API bool UGameplayBehaviorSubsystem::TriggerBehavior(UGameplayBehavior & Behavior,AActor & Avatar,const UGameplayBehaviorConfig * Config,AActor * SmartObjectOwner=nullptr)
```

[Разбор связанной реализации](symbols-0247.md#sym-246409)

<a id="sym-246517"></a>

## UGameplayBehaviorSubsystem::StopBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorSubsystem.h, строка 35 · prototype

```
UE_API bool UGameplayBehaviorSubsystem::StopBehavior(AActor & Avatar,TSubclassOf<UGameplayBehavior> BehaviorToStop)
```

[Разбор связанной реализации](symbols-0247.md#sym-246406)

<a id="sym-246518"></a>

## UGameplayBehaviorSubsystem::OnBehaviorFinished

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorSubsystem.h, строка 38 · prototype

```
UE_API void UGameplayBehaviorSubsystem::OnBehaviorFinished(UGameplayBehavior & Behavior,AActor & Avatar,const bool bInterrupted)
```

[Разбор связанной реализации](symbols-0247.md#sym-246407)

<a id="sym-246519"></a>

## UGameplayBehaviorSubsystem::TriggerBehaviorImpl

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorSubsystem.h, строка 40 · prototype

```
UE_API bool UGameplayBehaviorSubsystem::TriggerBehaviorImpl(UGameplayBehavior & Behavior,AActor & Avatar,const UGameplayBehaviorConfig * Config,AActor * SmartObjectOwner=nullptr)
```

[Разбор связанной реализации](symbols-0247.md#sym-246410)

<a id="sym-246520"></a>

## FMontagePlaybackData::FMontagePlaybackData

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior_AnimationBased.h, строка 37 · function

```
FMontagePlaybackData::FMontagePlaybackData()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает FMemory::Memzero(*this)
```

<a id="sym-246521"></a>

## FMontagePlaybackData::FMontagePlaybackData

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior_AnimationBased.h, строка 42 · function

```
FMontagePlaybackData::FMontagePlaybackData(AActor & InAvatar,UAnimMontage & InAnimMontage,const float InPlayRate=1.f,const FName InSectionName=NAME_None,const bool bInLoop=false)
```

AST · строки 42–46

```
43 Инициализирует — : Avatar(&InAvatar), AnimMontage(&InAnimMontage) , AbilityComponent(nullptr), PlayRate(InPlayRate) , SectionName(InSectionName), bLoop(bInLoop)
46 Пустое тело функции.
```

<a id="sym-246522"></a>

## FMontagePlaybackData::operator ==

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior_AnimationBased.h, строка 48 · function

```
bool FMontagePlaybackData::operator ==(const FMontagePlaybackData & Other) const
```

AST · строки 48–48

```
48 Возвращает Avatar == Other.Avatar && AnimMontage == Other.AnimMontage
```

<a id="sym-246523"></a>

## FMontagePlaybackData::operator ==

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior_AnimationBased.h, строка 49 · function

```
bool FMontagePlaybackData::operator ==(const AActor * InAvatar) const
```

Результат определяет оператор == для левого операнда Avatar и правого операнда InAvatar.

AST · строки 49–49

```
49 Возвращает Avatar == InAvatar
```

<a id="sym-246524"></a>

## UGameplayBehavior_AnimationBased::UGameplayBehavior_AnimationBased

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior_AnimationBased.h, строка 62 · prototype

```
UE_API UGameplayBehavior_AnimationBased::UGameplayBehavior_AnimationBased(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246412)

<a id="sym-246525"></a>

## UGameplayBehavior_AnimationBased::Trigger

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior_AnimationBased.h, строка 64 · prototype

```
UE_API bool UGameplayBehavior_AnimationBased::Trigger(AActor & InAvatar,const UGameplayBehaviorConfig * Config=nullptr,AActor * SmartObjectOwner=nullptr)
```

[Разбор связанной реализации](symbols-0247.md#sym-246413)

<a id="sym-246526"></a>

## UGameplayBehavior_AnimationBased::EndBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior_AnimationBased.h, строка 65 · prototype

```
UE_API void UGameplayBehavior_AnimationBased::EndBehavior(AActor & InAvatar,const bool bInterrupted)
```

[Разбор связанной реализации](symbols-0247.md#sym-246416)

<a id="sym-246527"></a>

## UGameplayBehavior_AnimationBased::PlayMontage

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior_AnimationBased.h, строка 67 · prototype

```
UE_API bool UGameplayBehavior_AnimationBased::PlayMontage(AActor & InAvatar,UAnimMontage & AnimMontage,const float InPlayRate=1.f,const FName StartSectionName=NAME_None,const bool bLoop=false)
```

[Разбор связанной реализации](symbols-0247.md#sym-246414)

<a id="sym-246528"></a>

## UGameplayBehavior_AnimationBased::OnMontageFinished

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehavior_AnimationBased.h, строка 71 · prototype

```
UE_API void UGameplayBehavior_AnimationBased::OnMontageFinished(UAnimMontage * Montage,bool bInterrupted,AActor * InAvatar)
```

[Разбор связанной реализации](symbols-0247.md#sym-246418)

<a id="sym-246529"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::StopGameplayBehavior

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorsBlueprintFunctionLibrary.h, строка 27 · prototype

```
UE_API bool UGameplayBehaviorsBlueprintFunctionLibrary::StopGameplayBehavior(TSubclassOf<UGameplayBehavior> GameplayBehaviorClass,AActor * Avatar)
```

[Разбор связанной реализации](symbols-0247.md#sym-246420)

Комментарий исходника

```
Will force-stop GameplayBehavior on given Avatar assuming the current 
behavior is of GameplayBehaviorClass class
```

<a id="sym-246530"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::GetBlackboardValueAsGameplayTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorsBlueprintFunctionLibrary.h, строка 30 · prototype

```
UE_API FGameplayTagContainer UGameplayBehaviorsBlueprintFunctionLibrary::GetBlackboardValueAsGameplayTag(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

[Разбор связанной реализации](symbols-0247.md#sym-246421)

<a id="sym-246531"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::SetBlackboardValueAsGameplayTag

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorsBlueprintFunctionLibrary.h, строка 33 · prototype

```
UE_API void UGameplayBehaviorsBlueprintFunctionLibrary::SetBlackboardValueAsGameplayTag(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FGameplayTagContainer Value)
```

[Разбор связанной реализации](symbols-0247.md#sym-246422)

<a id="sym-246532"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::AddGameplayTagFilterToBlackboardKeySelector

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorsBlueprintFunctionLibrary.h, строка 36 · prototype

```
UE_API void UGameplayBehaviorsBlueprintFunctionLibrary::AddGameplayTagFilterToBlackboardKeySelector(FBlackboardKeySelector & InSelector,UObject * Owner,FName PropertyName)
```

[Разбор связанной реализации](symbols-0247.md#sym-246423)

<a id="sym-246533"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::GetBlackboardValueAsGameplayTagFromBlackboardComp

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorsBlueprintFunctionLibrary.h, строка 39 · prototype

```
UE_API FGameplayTagContainer UGameplayBehaviorsBlueprintFunctionLibrary::GetBlackboardValueAsGameplayTagFromBlackboardComp(UBlackboardComponent * BlackboardComp,const FName & KeyName)
```

[Разбор связанной реализации](symbols-0247.md#sym-246424)

<a id="sym-246534"></a>

## UGameplayBehaviorsBlueprintFunctionLibrary::SetValueAsGameplayTagForBlackboardComp

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorsBlueprintFunctionLibrary.h, строка 42 · prototype

```
UE_API void UGameplayBehaviorsBlueprintFunctionLibrary::SetValueAsGameplayTagForBlackboardComp(UBlackboardComponent * BlackboardComp,const FName & KeyName,FGameplayTagContainer GameplayTagValue)
```

[Разбор связанной реализации](symbols-0247.md#sym-246425)

<a id="sym-246535"></a>

## IGameplayBehaviorsModule::Get

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorsModule.h, строка 21 · function

```
IGameplayBehaviorsModule & IGameplayBehaviorsModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IGameplayBehaviorsModule>("GameplayBehaviorsModule")
```

<a id="sym-246536"></a>

## IGameplayBehaviorsModule::IsAvailable

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsModule/Public/GameplayBehaviorsModule.h, строка 31 · function

```
bool IGameplayBehaviorsModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("GameplayBehaviorsModule")
```

<a id="sym-246537"></a>

## IGameplayBehaviorsTestSuiteModule::Get

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsTestSuite/Public/GameplayBehaviorsTestSuiteModule.h, строка 22 · function

```
IGameplayBehaviorsTestSuiteModule & IGameplayBehaviorsTestSuiteModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IGameplayBehaviorsTestSuiteModule>("GameplayBehaviorsTestSuiteModule")
```

<a id="sym-246538"></a>

## IGameplayBehaviorsTestSuiteModule::IsAvailable

Plugins/Experimental/GameplayBehaviors/Source/GameplayBehaviorsTestSuite/Public/GameplayBehaviorsTestSuiteModule.h, строка 32 · function

```
bool IGameplayBehaviorsTestSuiteModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("GameplayBehaviorsTestSuiteModule")
```

<a id="sym-246539"></a>

## Graph::Algorithms::FindConnectedComponents

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Algorithms/Connectivity/ConnectedComponents.cpp, строка 9 · function

```
TArray<TSet<FGraphVertexHandle>> Graph::Algorithms::FindConnectedComponents(const TSet<FGraphVertexHandle> & StartingSet)
```

AST · строки 9–47

```
11 Вызывает UE_LOGF(LogGameplayGraph, Verbose, "FindConnectedComponents Starting Set Size: %d", StartingSet.Num())
12 Объявляет — TArray<TSet<FGraphVertexHandle>> Output;
19 Объявляет — TSet<FGraphVertexHandle> WorkQueue = StartingSet;
20 Цикл с условием — while (!WorkQueue.IsEmpty())
22   Объявляет — TSet<FGraphVertexHandle> CurrentComponent;
23   Вызывает BFS( *WorkQueue.CreateConstIterator(), [&CurrentComponent, &WorkQueue, &StartingSet](const FGraphVertexHandle& Handle) { if (StartingSet.Contains(Handle)) { CurrentComponent.Add(Handle); } WorkQueue.Remove(Handle); return false; } )
36   Если (CurrentComponent.IsEmpty())
39     Вызывает UE_LOGF(LogGameplayGraph, Warning, "FindConnectedComponents found an empty component with a non-empty work queue [probably due to an incomplete handle?]")
40     Выходит из ближайшего цикла или switch — break;
43   Вызывает Output.Add(CurrentComponent)
46 Возвращает Output
```

<a id="sym-246540"></a>

## Graph::Algorithms::FindConnectedComponents::__anond0ef68410102

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Algorithms/Connectivity/ConnectedComponents.cpp, строка 26 · function

```
Graph::Algorithms::FindConnectedComponents::__anond0ef68410102(const FGraphVertexHandle& Handle)
```

Лямбда AST · строки 26–33

```
25 Захват лямбды — [&CurrentComponent, &WorkQueue, &StartingSet]
27 Если (StartingSet.Contains(Handle))
29   Вызывает CurrentComponent.Add(Handle)
31 Вызывает WorkQueue.Remove(Handle)
32 Возвращает false
```

<a id="sym-246541"></a>

## Graph::Algorithms::__anon85d4e9d50111::GetNextAndAdvance

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Algorithms/Search/Search.cpp, строка 17 · function

```
FGraphVertexHandle Graph::Algorithms::__anon85d4e9d50111::GetNextAndAdvance(TDataStructure & Queue)
```

AST · строки 17–44

```
19 Если (std::is_same_v<TDataStructure, BFSDataStructure>)
21   Объявляет — FGraphVertexHandle Ret;
22   Если (ensure(Queue.Dequeue(Ret)))
24     Возвращает Ret
26   Возвращает {}
28 Иначе
28   Если (std::is_same_v<TDataStructure, DFSDataStructure>)
30     Если (ensure(!Queue.IsEmpty()))
32       Объявляет — FGraphVertexHandle Next = Queue.Top();
33       Вызывает Queue.Pop()
34       Возвращает Next
37     Возвращает {}
39   Иначе
41     Операция — static_assert("Invalid data structure for graph search [GetNextAndAdvance].");
42     Возвращает {}
```

<a id="sym-246542"></a>

## Graph::Algorithms::__anon85d4e9d50111::AddToWorkQueue

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Algorithms/Search/Search.cpp, строка 47 · function

```
void Graph::Algorithms::__anon85d4e9d50111::AddToWorkQueue(TDataStructure & Queue,const FGraphVertexHandle & Handle)
```

AST · строки 47–61

```
49 Если (std::is_same_v<TDataStructure, BFSDataStructure>)
51   Вызывает Queue.Enqueue(Handle)
53 Иначе
53   Если (std::is_same_v<TDataStructure, DFSDataStructure>)
55     Вызывает Queue.Add(Handle)
57   Иначе
59     Операция — static_assert("Invalid data structure for graph search [AddToWorkQueue].");
```

<a id="sym-246543"></a>

## Graph::Algorithms::__anon85d4e9d50111::GenericSearch

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Algorithms/Search/Search.cpp, строка 64 · function

```
FGraphVertexHandle Graph::Algorithms::__anon85d4e9d50111::GenericSearch(const FGraphVertexHandle & Start,FSearchCallback Callback)
```

AST · строки 64–102

```
66 Объявляет — TDataStructure WorkQueue;
67 Вызывает AddToWorkQueue<TDataStructure>(WorkQueue, Start)
69 Объявляет — TSet<FGraphVertexHandle> Seen;
70 Вызывает Seen.Add(Start)
72 Цикл с условием — while (!WorkQueue.IsEmpty())
74   Объявляет — FGraphVertexHandle Next = GetNextAndAdvance<TDataStructure>(WorkQueue);
75   Если (Callback(Next))
77     Возвращает Next
80   Если (!Next.IsComplete())
82     Переходит к следующей итерации — continue;
86   Если (TObjectPtr<UGraphVertex> Node = Next.GetVertex())
88     Вызывает Node->ForEachAdjacentVertex( [&WorkQueue, &Seen](const FGraphVertexHandle& Neighbor) { if (Neighbor.IsComplete() && !Seen.Contains(Neighbor)) { AddToWorkQueue<TDataStructure>(WorkQueue, Neighbor); Seen.Add(Neighbor); } } )
101 Возвращает {}
```

<a id="sym-246544"></a>

## Graph::Algorithms::__anon85d4e9d50111::GenericSearch::__anon85d4e9d50202

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Algorithms/Search/Search.cpp, строка 90 · function

```
Graph::Algorithms::__anon85d4e9d50111::GenericSearch::__anon85d4e9d50202(const FGraphVertexHandle& Neighbor)
```

Лямбда AST · строки 90–96

```
89 Захват лямбды — [&WorkQueue, &Seen]
91 Если (Neighbor.IsComplete() && !Seen.Contains(Neighbor))
93   Вызывает AddToWorkQueue<TDataStructure>(WorkQueue, Neighbor)
94   Вызывает Seen.Add(Neighbor)
```

<a id="sym-246545"></a>

## Graph::Algorithms::BFS

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Algorithms/Search/Search.cpp, строка 106 · function

```
FGraphVertexHandle Graph::Algorithms::BFS(const FGraphVertexHandle & Start,FSearchCallback Callback)
```

AST · строки 106–109

```
108 Возвращает GenericSearch<BFSDataStructure>(Start, Callback)
```

<a id="sym-246546"></a>

## Graph::Algorithms::DFS

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Algorithms/Search/Search.cpp, строка 111 · function

```
FGraphVertexHandle Graph::Algorithms::DFS(const FGraphVertexHandle & Start,FSearchCallback Callback)
```

AST · строки 111–114

```
113 Возвращает GenericSearch<DFSDataStructure>(Start, Callback)
```

<a id="sym-246547"></a>

## Graph::EstimateNumEdges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 20 · function

```
int32 Graph::EstimateNumEdges(const UGraph & Graph)
```

AST · строки 20–37

```
22 Объявляет — const TMap<FGraphVertexHandle, TObjectPtr<UGraphVertex>>& Vertices = Graph.GetVertices();
23 Если (Vertices.IsEmpty())
25   Возвращает 0
28 Объявляет — const TObjectPtr<UGraphVertex>& FirstVertex = Vertices.CreateConstIterator()->Value;
29 Если (UNLIKELY(!FirstVertex))
31   Возвращает 0
35 Объявляет — uint64 Estimate = static_cast<uint64>(Vertices.Num()) * FMath::Clamp(FirstVertex->NumEdges(), 2, 10);
36 Возвращает IntCastChecked<int32>(FMath::Min<uint64>(Estimate, std::numeric_limits<int32>::max()))
```

<a id="sym-246548"></a>

## UGraph::Empty

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 40 · function

```
void UGraph::Empty()
```

AST · строки 40–44

```
42 Вызывает Vertices.Empty()
43 Вызывает Islands.Empty()
```

<a id="sym-246549"></a>

## UGraph::InitializeFromProperties

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 46 · function

```
void UGraph::InitializeFromProperties(const FGraphProperties & InProperties)
```

AST · строки 46–50

```
48 Вызывает Empty()
49 Записывает в Properties значение InProperties
```

<a id="sym-246550"></a>

## UGraph::CreateVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 52 · function

```
FGraphVertexHandle UGraph::CreateVertex(FGraphUniqueIndex InUniqueIndex)
```

AST · строки 52–77

```
54 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::CreateVertex)
55 Объявляет — TObjectPtr<UGraphVertex> Vertex = CreateTypedVertex();
56 Если (!Vertex)
58   Возвращает {}
61 Если (!ensure(InUniqueIndex.IsValid()))
63   Возвращает {}
66 Вызывает Vertex->SetUniqueIndex(InUniqueIndex)
67 Вызывает Vertex->SetParentGraph(this)
68 Если (Vertices.Contains(Vertex->Handle()))
70   Возвращает {}
73 Вызывает Vertex->OnCreate()
74 Вызывает RegisterVertex(Vertex)
75 Вызывает OnVertexCreated.Broadcast(Vertex->Handle())
76 Возвращает Vertex->Handle()
```

<a id="sym-246551"></a>

## UGraph::ChangeVertexHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 79 · function

```
void UGraph::ChangeVertexHandle(const FGraphVertexHandle & OldVertexHandle,const FGraphVertexHandle & NewVertexHandle)
```

AST · строки 79–109

```
81 Объявляет — UGraphVertex* Vertex = GetSafeVertexFromHandle(OldVertexHandle);
82 Если (!ensure(Vertex))
84   Завершает вызов без значения
88 Вызывает Vertex->SetUniqueIndex(NewVertexHandle.GetUniqueIndex())
90 Вызывает Vertices.Remove(OldVertexHandle)
91 Вызывает Vertices.Add(NewVertexHandle, Vertex)
94 Вызывает Vertex->ForEachAdjacentVertex( [this, &OldVertexHandle, &NewVertexHandle](const FGraphVertexHandle& EdgeVertexHandle) { UGraphVertex* EdgeNode = GetSafeVertexFromHandle(EdgeVertexHandle); if (ensure(EdgeNode)) { EdgeNode->ChangeEdgeVertexHandle(OldVertexHandle, NewVertexHandle); } })
105 Если (UGraphIsland* Island = Vertex->GetParentIsland().GetIsland())
107   Вызывает Island->ChangeVertexHandle(OldVertexHandle, NewVertexHandle)
```

<a id="sym-246552"></a>

## UGraph::ChangeVertexHandle::__anon2a0089230102

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 96 · function

```
UGraph::ChangeVertexHandle::__anon2a0089230102(const FGraphVertexHandle& EdgeVertexHandle)
```

Лямбда AST · строки 96–102

```
95 Захват лямбды — [this, &OldVertexHandle, &NewVertexHandle]
97 Объявляет — UGraphVertex* EdgeNode = GetSafeVertexFromHandle(EdgeVertexHandle);
98 Если (ensure(EdgeNode))
100   Вызывает EdgeNode->ChangeEdgeVertexHandle(OldVertexHandle, NewVertexHandle)
```

<a id="sym-246553"></a>

## UGraph::RegisterVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 111 · function

```
void UGraph::RegisterVertex(TObjectPtr<UGraphVertex> Vertex)
```

AST · строки 111–122

```
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::RegisterVertex)
114 Если (!Vertex)
116   Завершает вызов без значения
119 Вызывает Vertex->SetParentGraph(this)
120 Объявляет — const FGraphVertexHandle Handle = Vertex->Handle();
121 Вызывает Vertices.Add(Handle, Vertex)
```

<a id="sym-246554"></a>

## UGraph::CreateEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 124 · function

```
bool UGraph::CreateEdge(FGraphVertexHandle Node1,FGraphVertexHandle Node2,bool bMergeIslands)
```

AST · строки 124–211

```
126 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::CreateEdge)
127 Если (!Node1.IsComplete() || !Node2.IsComplete())
129   Возвращает false
132 Если (Node2 < Node1)
134   Вызывает std::swap(Node1, Node2)
137 Объявляет — UGraphVertex* Node1Ptr = Node1.GetVertex();
138 Объявляет — UGraphVertex* Node2Ptr = Node2.GetVertex();
139 Если (!Node1Ptr || !Node2Ptr)
141   Возвращает false
145 Если (Node1Ptr->HasEdgeTo(Node2) || Node2Ptr->HasEdgeTo(Node1))
147   Возвращает false
150 Если (Properties.bGenerateIslands)
152   Объявляет — const FGraphIslandHandle& Island1 = Node1Ptr->GetParentIsland();
153   Объявляет — const FGraphIslandHandle& Island2 = Node2Ptr->GetParentIsland();
155   Объявляет — const UGraphIsland* Island1Ptr = Island1.GetIsland();
156   Объявляет — const UGraphIsland* Island2Ptr = Island2.GetIsland();
158   Если (Island1Ptr && Island2Ptr)
161     Объявляет — const bool bIsMerge = Island1 != Island2;
162     Если (bIsMerge && (!Island1Ptr->IsOperationAllowed(EGraphIslandOperations::Merge) || !Island2Ptr->IsOperationAllowed(EGraphIslandOperations::Merge)))
164       Возвращает {}
167   Иначе
167     Если (const UGraphIsland* RelevantIsland = Island1Ptr ? Island1Ptr : Island2Ptr)
170       Если (!RelevantIsland->IsOperationAllowed(EGraphIslandOperations::Add))
172         Возвращает {}
178 Вызывает Node1Ptr->AddEdgeTo(Node2)
179 Вызывает Node2Ptr->AddEdgeTo(Node1)
180 Вызывает OnEdgeCreated.Broadcast(FEdgeSpecifier{Node1, Node2})
183 Если (Properties.bGenerateIslands)
188   Объявляет — const FGraphIslandHandle& IslandHandle1 = Node1Ptr->GetParentIsland();
189   Объявляет — const FGraphIslandHandle& IslandHandle2 = Node2Ptr->GetParentIsland();
191   Если (!IslandHandle1.IsValid() || !IslandHandle2.IsValid())
193     Если (UGraphIsland* Island1 = IslandHandle1.GetIsland())
195       Вызывает Island1->AddVertex(Node2)
197     Иначе
197       Если (UGraphIsland* Island2 = IslandHandle2.GetIsland())
199         Вызывает Island2->AddVertex(Node1)
203   Если (bMergeIslands)
205     Объявляет — const FEdgeSpecifier Edge{ Node1, Node2 };
206     Вызывает MergeOrCreateIslands({ Edge })
210 Возвращает true
```

<a id="sym-246555"></a>

## UGraph::CreateBulkEdges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 213 · function

```
void UGraph::CreateBulkEdges(TArray<FEdgeSpecifier> && NodesToConnect)
```

AST · строки 213–230

```
215 Объявляет — TArray<FEdgeSpecifier> FinalEdges;
216 Вызывает FinalEdges.Reserve(NodesToConnect.Num())
219 Перебор — for (const FEdgeSpecifier& Params : NodesToConnect)
221   Если (CreateEdge(Params.GetVertexHandle1(), Params.GetVertexHandle2(), false))
223     Вызывает FinalEdges.Add(Params)
229 Вызывает MergeOrCreateIslands(FinalEdges)
```

<a id="sym-246556"></a>

## UGraph::CreateIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 232 · function

```
FGraphIslandHandle UGraph::CreateIsland(TArray<FGraphVertexHandle> InputNodes,FGraphUniqueIndex InUniqueIndex)
```

AST · строки 232–257

```
234 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::CreateIsland)
235 Если (InputNodes.IsEmpty())
237   Возвращает {}
240 Объявляет — TObjectPtr<UGraphIsland> Island = CreateTypedIsland();
241 Если (!Island)
243   Возвращает {}
245 Вызывает Island->SetParentGraph(this)
246 Вызывает Island->OnCreate()
247 Вызывает Island->SetUniqueIndex((!InUniqueIndex.IsValid()) ? FGraphUniqueIndex::CreateUniqueIndex() : InUniqueIndex)
248 Вызывает RegisterIsland(Island)
250 Вызывает OnIslandCreated.Broadcast(Island->Handle())
251 Перебор — for (const FGraphVertexHandle& Node : InputNodes)
253   Вызывает Island->AddVertex(Node)
256 Возвращает Island->Handle()
```

<a id="sym-246557"></a>

## UGraph::RegisterIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 259 · function

```
void UGraph::RegisterIsland(TObjectPtr<UGraphIsland> Island)
```

AST · строки 259–269

```
261 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::RegisterIsland)
262 Если (!Island)
264   Завершает вызов без значения
266 Объявляет — const FGraphIslandHandle Handle = Island->Handle();
267 Вызывает Island->SetParentGraph(this)
268 Вызывает Islands.Add(Handle, Island)
```

<a id="sym-246558"></a>

## UGraph::RemoveIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 271 · function

```
void UGraph::RemoveIsland(const FGraphIslandHandle & IslandHandle)
```

AST · строки 271–288

```
273 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::RemoveIsland)
274 Если (!IslandHandle.IsValid())
276   Завершает вызов без значения
279 Если (UGraphIsland* Island = GetSafeIslandFromHandle(IslandHandle))
281   Если (!Island->IsOperationAllowed(EGraphIslandOperations::Destroy))
283     Завершает вызов без значения
285   Вызывает Island->Destroy()
287 Вызывает Islands.Remove(IslandHandle)
```

<a id="sym-246559"></a>

## UGraph::MergeOrCreateIslands

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 290 · function

```
void UGraph::MergeOrCreateIslands(const TArray<FEdgeSpecifier> & InEdges)
```

AST · строки 290–497

```
292 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::MergeOrCreateIslands)
293 Если (InEdges.IsEmpty())
295   Завершает вызов без значения
303 Объявляет — TMap<FGraphVertexHandle, FGraphIslandHandle> VertexIslandChanges;
304 Вызывает VertexIslandChanges.Reserve(InEdges.Num())
306 Объявляет — TMap<FGraphIslandHandle, TSet<FGraphVertexHandle>> IslandVertexAdditions;
307 Объявляет — TMap<FGraphIslandHandle, int32> IslandSizeOverride;
309 Объявляет — FGraphUniqueIndex NextTemporaryIslandId;
310 Вызывает NextTemporaryIslandId.SetTemporary(true)
312 Объявляет — auto IsIslandTemporary = [](const FGraphIslandHandle& Handle) { return Handle.GetUniqueIndex().IsTemporary(); };
317 Объявляет — auto GetIslandSize = [&IslandVertexAdditions, &IsIslandTemporary, &IslandSizeOverride](const FGraphIslandHandle& Handle) { if (IsIslandTemporary(Handle)) { return IslandVertexAdditions.FindRef(Handle).Num(); } else if (int32* Size = IslandSizeOverride.Find(Handle)) { return *Size; } else if (TObjectPtr<UGraphIsland> Island = Handle.GetIsland()) { return Island->Num(); } return 0; };
334 Объявляет — auto RecacheIslandSize = [&IsIslandTemporary, &IslandVertexAdditions, &IslandSizeOverride](const FGraphIslandHandle& Handle, int32 Delta) { if (IsIslandTemporary(Handle)) { return; } if (!IslandSizeOverride.Contains(Handle)) { int32 Size = 0; if (TObjectPtr<UGraphIsland> Island = Handle.GetIsland()) { Size += Island->Num(); } IslandSizeOverride.Add(Handle, Size); } IslandSizeOverride.Add(Handle, IslandSizeOverride.FindRef(Handle) + Delta); };
355 Объявляет — auto ForEveryVertexInIsland = [&IslandVertexAdditions]<typename TLambda>(const FGraphIslandHandle& IslandHandle, TLambda&& Func) { // We need to always iterate over all the vertices in IslandVertexAdditions. for (const FGraphVertexHandle& VertexHandle : IslandVertexAdditions.FindRef(IslandHandle)) { Func(VertexHandle); } // Is this is a real non-temporary island, we need to iterate over its vertices too. Note that we don't need to // keep track of island vertex removals since we never do partial removal from an island. If an island is being removed, // all its vertices are being moved into a different island. if (TObjectPtr<UGraphIsland> Island = IslandHandle.GetIsland()) { for (const FGraphVertexHandle& VertexHandle : Island->GetVertices()) { Func(VertexHandle); } } };
375 Перебор — for (const FEdgeSpecifier& EdgeHandle : InEdges)
377   Объявляет — const FGraphVertexHandle& AHandle = EdgeHandle.GetVertexHandle1();
378   Объявляет — const FGraphVertexHandle& BHandle = EdgeHandle.GetVertexHandle2();
380   Объявляет — UGraphVertex* NodeA = AHandle.GetVertex();
381   Объявляет — UGraphVertex* NodeB = BHandle.GetVertex();
382   Если (!NodeA || !NodeB)
384     Завершает вызов без значения
387   Объявляет — FGraphIslandHandle IslandHandleA = VertexIslandChanges.FindRef(AHandle);
388   Если (!IslandHandleA.IsValid())
390     Записывает в IslandHandleA значение NodeA->GetParentIsland()
393   Объявляет — FGraphIslandHandle IslandHandleB = VertexIslandChanges.FindRef(BHandle);
394   Если (!IslandHandleB.IsValid())
396     Записывает в IslandHandleB значение NodeB->GetParentIsland()
399   Если (IslandHandleA.IsValid() && IslandHandleB.IsValid() && IslandHandleA != IslandHandleB)
402     Объявляет — FGraphIslandHandle ToKeepIsland;
403     Объявляет — FGraphIslandHandle ToRemoveIsland;
405     Объявляет — const bool bIsATemporary = IsIslandTemporary(IslandHandleA);
406     Объявляет — const bool bIsBTemporary = IsIslandTemporary(IslandHandleB);
407     Если (bIsATemporary == bIsBTemporary)
410       Объявляет — const int32 SizeA = GetIslandSize(IslandHandleA);
411       Объявляет — const int32 SizeB = GetIslandSize(IslandHandleB);
412       Записывает в ToKeepIsland значение (SizeA > SizeB) ? IslandHandleA : IslandHandleB
413       Записывает в ToRemoveIsland значение (SizeA > SizeB) ? IslandHandleB : IslandHandleA
415     Иначе
418       Записывает в ToKeepIsland значение bIsATemporary ? IslandHandleB : IslandHandleA
419       Записывает в ToRemoveIsland значение bIsATemporary ? IslandHandleA : IslandHandleB
422     Объявляет — int32 VerticesChanged = 0;
423     Вызывает ForEveryVertexInIsland(ToRemoveIsland, [&VertexIslandChanges, &IslandVertexAdditions, &ToKeepIsland, &VerticesChanged](const FGraphVertexHandle& VertexHandle) { VertexIslandChanges.Add(VertexHandle, ToKeepIsland); IslandVertexAdditions.FindOrAdd(ToKeepIsland).Add(VertexHandle); ++VerticesChanged; } )
432     Вызывает IslandVertexAdditions.Remove(ToRemoveIsland)
433     Вызывает RecacheIslandSize(ToKeepIsland, VerticesChanged)
434     Вызывает RecacheIslandSize(ToRemoveIsland, -VerticesChanged)
436   Иначе
436     Если (IslandHandleA.IsValid() && !IslandHandleB.IsValid())
438       Вызывает VertexIslandChanges.Add(BHandle, IslandHandleA)
439       Вызывает IslandVertexAdditions.FindOrAdd(IslandHandleA).Add(BHandle)
440       Вызывает RecacheIslandSize(IslandHandleA, 1)
442     Иначе
442       Если (IslandHandleB.IsValid() && !IslandHandleA.IsValid())
444         Вызывает VertexIslandChanges.Add(AHandle, IslandHandleB)
445         Вызывает IslandVertexAdditions.FindOrAdd(IslandHandleB).Add(AHandle)
446         Вызывает RecacheIslandSize(IslandHandleB, 1)
448       Иначе
448         Если (!IslandHandleA.IsValid() && !IslandHandleB.IsValid())
451           Объявляет — FGraphIslandHandle NewIsland{ NextTemporaryIslandId.NextUniqueIndex(), nullptr};
452           Вызывает VertexIslandChanges.Add(AHandle, NewIsland)
453           Вызывает VertexIslandChanges.Add(BHandle, NewIsland)
454           Вызывает IslandVertexAdditions.Emplace(NewIsland, TSet<FGraphVertexHandle>{AHandle, BHandle})
460 Перебор — for (const TPair<FGraphVertexHandle, FGraphIslandHandle>& Change : VertexIslandChanges)
462   Если (IsIslandTemporary(Change.Value))
464     Переходит к следующей итерации — continue;
467   Если (TObjectPtr<UGraphIsland> Island = Change.Value.GetIsland())
469     Вызывает Island->AddVertex(Change.Key)
474 Перебор — for (const TPair<FGraphIslandHandle, TSet<FGraphVertexHandle>>& Change : IslandVertexAdditions)
476   Если (!IsIslandTemporary(Change.Key))
478     Переходит к следующей итерации — continue;
481   Вызывает CreateIsland(Change.Value.Array())
485 Перебор — for (const TPair<FGraphIslandHandle, int32>& Change : IslandSizeOverride)
487   Если (IsIslandTemporary(Change.Key))
489     Переходит к следующей итерации — continue;
492   Если (Change.Value == 0)
494     Вызывает RemoveIsland(Change.Key)
```

<a id="sym-246560"></a>

## UGraph::MergeOrCreateIslands::__anon2a0089230202

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 313 · function

```
UGraph::MergeOrCreateIslands::__anon2a0089230202(const FGraphIslandHandle& Handle)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — []
314 Возвращает Handle.GetUniqueIndex().IsTemporary()
```

<a id="sym-246561"></a>

## UGraph::MergeOrCreateIslands::__anon2a0089230302

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 318 · function

```
UGraph::MergeOrCreateIslands::__anon2a0089230302(const FGraphIslandHandle& Handle)
```

Лямбда AST · строки 318–332

```
317 Захват лямбды — [&IslandVertexAdditions, &IsIslandTemporary, &IslandSizeOverride]
319 Если (IsIslandTemporary(Handle))
321   Возвращает IslandVertexAdditions.FindRef(Handle).Num()
323 Иначе
323   Если (int32* Size = IslandSizeOverride.Find(Handle))
325     Возвращает *Size
327   Иначе
327     Если (TObjectPtr<UGraphIsland> Island = Handle.GetIsland())
329       Возвращает Island->Num()
331 Возвращает 0
```

<a id="sym-246562"></a>

## UGraph::MergeOrCreateIslands::__anon2a0089230402

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 335 · function

```
UGraph::MergeOrCreateIslands::__anon2a0089230402(const FGraphIslandHandle& Handle, int32 Delta)
```

Лямбда AST · строки 335–353

```
334 Захват лямбды — [&IsIslandTemporary, &IslandVertexAdditions, &IslandSizeOverride]
336 Если (IsIslandTemporary(Handle))
338   Завершает вызов без значения
341 Если (!IslandSizeOverride.Contains(Handle))
343   Объявляет — int32 Size = 0;
344   Если (TObjectPtr<UGraphIsland> Island = Handle.GetIsland())
346     Обновляет Size операцией += с Island->Num()
349   Вызывает IslandSizeOverride.Add(Handle, Size)
352 Вызывает IslandSizeOverride.Add(Handle, IslandSizeOverride.FindRef(Handle) + Delta)
```

<a id="sym-246563"></a>

## UGraph::MergeOrCreateIslands::__anon2a0089230502

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 425 · function

```
UGraph::MergeOrCreateIslands::__anon2a0089230502(const FGraphVertexHandle& VertexHandle)
```

Лямбда AST · строки 425–429

```
424 Захват лямбды — [&VertexIslandChanges, &IslandVertexAdditions, &ToKeepIsland, &VerticesChanged]
426 Вызывает VertexIslandChanges.Add(VertexHandle, ToKeepIsland)
427 Вызывает IslandVertexAdditions.FindOrAdd(ToKeepIsland).Add(VertexHandle)
428 Операция — ++VerticesChanged
```

<a id="sym-246564"></a>

## UGraph::RemoveVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 499 · function

```
void UGraph::RemoveVertex(const FGraphVertexHandle & NodeHandle)
```

Передаёт управление RemoveBulkVertices с аргументами { NodeHandle }. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает RemoveBulkVertices({ NodeHandle })
```

<a id="sym-246565"></a>

## UGraph::RemoveBulkVertices

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 504 · function

```
void UGraph::RemoveBulkVertices(const TArray<FGraphVertexHandle> & InHandles)
```

AST · строки 504–562

```
506 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::RemoveBulkVertices)
508 Объявляет — TSet<FGraphIslandHandle> AffectedIslands;
510 Объявляет — TArray<FGraphVertexHandle> AffectedVertices;
511 Вызывает AffectedVertices.Reserve(InHandles.Num())
513 Перебор — for (const FGraphVertexHandle& NodeHandle : InHandles)
515   Если (UGraphVertex* Node = GetSafeVertexFromHandle(NodeHandle))
517     Если (TObjectPtr<UGraphIsland> Island = Node->GetParentIsland().GetIsland())
519       Вызывает AffectedIslands.Add(Node->GetParentIsland())
520       Вызывает Island->RemoveVertex(Node->Handle())
525     Объявляет — TArray<FGraphVertexHandle> EdgeCopy;
526     Вызывает EdgeCopy.Reserve(Node->NumEdges())
527     Вызывает Node->ForEachAdjacentVertex( [&EdgeCopy](const FGraphVertexHandle& OtherNodeHandle) { EdgeCopy.Add(OtherNodeHandle); } )
534     Перебор — for (const FGraphVertexHandle& AdjacentVertexHandle : EdgeCopy)
537       Вызывает RemoveEdgeInternal(Node->Handle(), AdjacentVertexHandle, false)
540     Вызывает AffectedVertices.Add(Node->Handle())
544 Если (Properties.bGenerateIslands)
546   Перебор — for (const FGraphIslandHandle& IslandHandle : AffectedIslands)
548     Вызывает RemoveOrSplitIsland(IslandHandle.GetIsland())
554 Перебор — for (const FGraphVertexHandle& NodeHandle : AffectedVertices)
556   Если (UGraphVertex* Node = NodeHandle.GetVertex())
558     Вызывает Node->HandleOnVertexRemoved()
560   Вызывает Vertices.Remove(NodeHandle)
```

<a id="sym-246566"></a>

## UGraph::RemoveBulkVertices::__anon2a0089230602

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 529 · function

```
UGraph::RemoveBulkVertices::__anon2a0089230602(const FGraphVertexHandle& OtherNodeHandle)
```

Лямбда AST · строки 529–531

```
528 Захват лямбды — [&EdgeCopy]
530 Вызывает EdgeCopy.Add(OtherNodeHandle)
```

<a id="sym-246567"></a>

## UGraph::RemoveEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 564 · function

```
void UGraph::RemoveEdge(const FGraphVertexHandle & VertexHandleA,const FGraphVertexHandle & VertexHandleB)
```

Передаёт управление RemoveEdgeInternal с аргументами VertexHandleA, VertexHandleB, true. Сам вызов записан как отдельная инструкция.

AST · строки 564–567

```
566 Вызывает RemoveEdgeInternal(VertexHandleA, VertexHandleB, true)
```

<a id="sym-246568"></a>

## UGraph::RemoveEdgeInternal

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 569 · function

```
void UGraph::RemoveEdgeInternal(const FGraphVertexHandle & VertexHandleA,const FGraphVertexHandle & VertexHandleB,bool bHandleIslands)
```

AST · строки 569–598

```
571 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::RemoveEdgeInternal)
572 Объявляет — FGraphIslandHandle IslandHandle;
575 Если (UGraphVertex* NodeA = VertexHandleA.GetVertex())
577   Вызывает NodeA->RemoveEdge(VertexHandleB)
578   Записывает в IslandHandle значение NodeA->GetParentIsland()
581 Если (UGraphVertex* NodeB = VertexHandleB.GetVertex())
583   Вызывает NodeB->RemoveEdge(VertexHandleA)
584   Если (!IslandHandle.IsValid())
586     Записывает в IslandHandle значение NodeB->GetParentIsland()
590 Вызывает OnEdgeRemoved.Broadcast(FEdgeSpecifier{VertexHandleA, VertexHandleB})
593 Если (Properties.bGenerateIslands && bHandleIslands)
596   Вызывает RemoveOrSplitIsland(IslandHandle.GetIsland())
```

<a id="sym-246569"></a>

## UGraph::RemoveOrSplitIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 600 · function

```
void UGraph::RemoveOrSplitIsland(TObjectPtr<UGraphIsland> Island)
```

AST · строки 600–666

```
602 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::RemoveOrSplitIsland)
603 Если (!Island || !Island->IsOperationAllowed(EGraphIslandOperations::Split))
605   Завершает вызов без значения
608 Если (Island->IsEmpty())
610   Вызывает RemoveIsland(Island->Handle())
612 Иначе
614   Объявляет — TSet<FGraphVertexHandle> IslandNodes = Island->GetVertices();
615   Объявляет — TArray<TSet<FGraphVertexHandle>> ConnectedComponents = Graph::Algorithms::FindConnectedComponents(Island->GetVertices());
620   Вызывает ConnectedComponents.Sort( [](const TSet<FGraphVertexHandle>& A, const TSet<FGraphVertexHandle>& B) { return A.Num() > B.Num(); } )
627   Объявляет — TArray<TObjectPtr<UGraphIsland>> AffectedIslands = { Island };
628   Объявляет — const bool bIsIdentical = ConnectedComponents.Num() == 1 && ConnectedComponents[0].Num() == IslandNodes.Num();
629   Если (!bIsIdentical)
632     Перебор — for (const FGraphVertexHandle& NodeHandle : IslandNodes)
634       Если (!ConnectedComponents[0].Contains(NodeHandle))
636         Вызывает Island->RemoveVertex(NodeHandle)
641     Цикл — for (int32 Index = 1; Index < ConnectedComponents.Num(); ++Index)
643       Объявляет — FGraphIslandHandle NewIsland = CreateIsland(ConnectedComponents[Index].Array());
644       Если (NewIsland.IsComplete())
646         Вызывает AffectedIslands.Add(NewIsland.GetIsland())
655   Перебор — for (UGraphIsland* AffectedIsland : AffectedIslands)
657     Если (!AffectedIsland)
659       Переходит к следующей итерации — continue;
662     Объявляет — const EGraphIslandConnectivityChange ChangeType = (AffectedIsland == Island) ? EGraphIslandConnectivityChange::SplitFrom : EGraphIslandConnectivityChange::SplitTo;
663     Вызывает AffectedIsland->HandleOnConnectivityChanged(ChangeType)
```

<a id="sym-246570"></a>

## UGraph::RemoveOrSplitIsland::__anon2a0089230702

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 622 · function

```
UGraph::RemoveOrSplitIsland::__anon2a0089230702(const TSet<FGraphVertexHandle>& A, const TSet<FGraphVertexHandle>& B)
```

Лямбда AST · строки 622–624

```
621 Захват лямбды — []
623 Возвращает A.Num() > B.Num()
```

<a id="sym-246571"></a>

## UGraph::GetCompleteNodeHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 668 · function

```
FGraphVertexHandle UGraph::GetCompleteNodeHandle(const FGraphVertexHandle & InHandle) const
```

AST · строки 668–682

```
670 Если (!InHandle.IsValid())
672   Возвращает {}
675 Объявляет — const TObjectPtr<UGraphVertex>* Data = Vertices.Find(InHandle);
676 Если (!Data || !*Data)
678   Возвращает {}
681 Возвращает (*Data)->Handle()
```

<a id="sym-246572"></a>

## UGraph::CreateTypedVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 684 · function

```
TObjectPtr<UGraphVertex> UGraph::CreateTypedVertex() const
```

AST · строки 684–687

```
686 Возвращает NewObject<UGraphVertex>(const_cast<UGraph*>(this), UGraphVertex::StaticClass())
```

<a id="sym-246573"></a>

## UGraph::CreateTypedIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 689 · function

```
TObjectPtr<UGraphIsland> UGraph::CreateTypedIsland() const
```

AST · строки 689–692

```
691 Возвращает NewObject<UGraphIsland>(const_cast<UGraph*>(this), UGraphIsland::StaticClass())
```

<a id="sym-246574"></a>

## UGraph::FinalizeVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 694 · function

```
void UGraph::FinalizeVertex(const FGraphVertexHandle & InHandle)
```

AST · строки 694–741

```
696 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::FinalizeVertex)
697 Если (!InHandle.IsComplete())
699   Завершает вызов без значения
702 Объявляет — TObjectPtr<UGraphVertex> Node = InHandle.GetVertex();
703 Если (!Node)
705   Завершает вызов без значения
708 Объявляет — FGraphIslandHandle IslandHandle = Node->GetParentIsland();
709 Если (!IslandHandle.IsComplete())
712   Записывает в IslandHandle значение CreateIsland({ InHandle })
717 Объявляет — TArray<FEdgeSpecifier> EdgesToMerge;
718 Вызывает Node->ForEachAdjacentVertex( [&InHandle, &IslandHandle, &EdgesToMerge](const FGraphVertexHandle& NeighborVertexHandle) { if (UGraphVertex* NeighborVertex = NeighborVertexHandle.GetVertex()) { const FGraphIslandHandle& NeighborIslandHandle = NeighborVertex->GetParentIsland(); if (NeighborIslandHandle.IsComplete() && NeighborIslandHandle != IslandHandle) { EdgesToMerge.Add(FEdgeSpecifier{InHandle, NeighborVertexHandle}); } } } )
732 Если (!EdgesToMerge.IsEmpty())
734   Вызывает MergeOrCreateIslands(EdgesToMerge)
737 Если (TObjectPtr<UGraphIsland> Island = IslandHandle.GetIsland())
739   Вызывает Island->HandleOnConnectivityChanged(EGraphIslandConnectivityChange::VertexAdd)
```

<a id="sym-246575"></a>

## UGraph::FinalizeVertex::__anon2a0089230802

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 720 · function

```
UGraph::FinalizeVertex::__anon2a0089230802(const FGraphVertexHandle& NeighborVertexHandle)
```

Лямбда AST · строки 720–729

```
719 Захват лямбды — [&InHandle, &IslandHandle, &EdgesToMerge]
721 Если (UGraphVertex* NeighborVertex = NeighborVertexHandle.GetVertex())
723   Объявляет — const FGraphIslandHandle& NeighborIslandHandle = NeighborVertex->GetParentIsland();
724   Если (NeighborIslandHandle.IsComplete() && NeighborIslandHandle != IslandHandle)
726     Вызывает EdgesToMerge.Add(FEdgeSpecifier{InHandle, NeighborVertexHandle})
```

<a id="sym-246576"></a>

## UGraph::RefreshIslandConnectivity

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 743 · function

```
void UGraph::RefreshIslandConnectivity(const FGraphIslandHandle & IslandHandle)
```

AST · строки 743–747

```
745 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraph::RefreshIslandConnectivity)
746 Вызывает RemoveOrSplitIsland(IslandHandle.GetIsland())
```

<a id="sym-246577"></a>

## UGraph::GetSafeVertexFromHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 749 · function

```
UGraphVertex * UGraph::GetSafeVertexFromHandle(const FGraphVertexHandle & Handle) const
```

AST · строки 749–752

```
751 Возвращает Handle.IsComplete() ? Handle.GetVertex() : Vertices.FindRef(Handle).Get()
```

<a id="sym-246578"></a>

## UGraph::GetSafeIslandFromHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 754 · function

```
UGraphIsland * UGraph::GetSafeIslandFromHandle(const FGraphIslandHandle & Handle) const
```

AST · строки 754–757

```
756 Возвращает Handle.IsComplete() ? Handle.GetIsland() : Islands.FindRef(Handle).Get()
```

<a id="sym-246579"></a>

## UGraph::ReserveVertices

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 759 · function

```
void UGraph::ReserveVertices(int32 Delta)
```

AST · строки 759–762

```
761 Вызывает Vertices.Reserve(Vertices.Num() + Delta)
```

<a id="sym-246580"></a>

## UGraph::ReserveIslands

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 764 · function

```
void UGraph::ReserveIslands(int32 Delta)
```

AST · строки 764–767

```
766 Вызывает Islands.Reserve(Islands.Num() + Delta)
```

<a id="sym-246581"></a>

## operator <<

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 769 · function

```
void operator <<(IGraphSerialization & Output,const UGraph & Graph)
```

AST · строки 769–821

```
771 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Gameplay Graph Serialization")
773 Вызывает Output.Initialize(Graph.NumVertices(), Graph::EstimateNumEdges(Graph), Graph.NumIslands())
774 Вызывает Output.WriteGraphProperties(Graph.GetProperties())
777 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Serialize Vertices and Edges")
779 Перебор — for (const TPair<FGraphVertexHandle, TObjectPtr<UGraphVertex>>& Kvp : Graph.GetVertices())
783   Вызывает checkSlow(Kvp.Key.IsComplete())
785   Если (!ensure(Kvp.Value))
787     Переходит к следующей итерации — continue;
790   Вызывает Output.WriteGraphVertex(Kvp.Key, Kvp.Value)
792   Вызывает Kvp.Value->ForEachAdjacentVertex( [&Kvp, &Output](const FGraphVertexHandle& AdjacentVertexHandle) { // Only serialize the vertex in one direction, the reverse is implicit and re-created during deserialization. // Note that this permits edges from one vertex back to itself (potentially several such edges), which shall be serialized. if (AdjacentVertexHandle < Kvp.Key) { // This edge is already serialized in the reverse direction as {AdjacentVertexHandle, Kvp.Key} return; } Output.WriteGraphEdge(Kvp.Key, AdjacentVertexHandle); } )
810 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Serialize Islands")
811 Перебор — for (const TPair<FGraphIslandHandle, TObjectPtr<UGraphIsland>>& Kvp : Graph.GetIslands())
813   Если (!ensure(Kvp.Key.IsComplete() && Kvp.Value))
815     Переходит к следующей итерации — continue;
818   Вызывает Output.WriteGraphIsland(Kvp.Key, Kvp.Value)
```

<a id="sym-246582"></a>

## operator <<::__anon2a0089230902

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 794 · function

```
operator <<::__anon2a0089230902(const FGraphVertexHandle& AdjacentVertexHandle)
```

Лямбда AST · строки 794–804

```
793 Захват лямбды — [&Kvp, &Output]
797 Если (AdjacentVertexHandle < Kvp.Key)
800   Завершает вызов без значения
803 Вызывает Output.WriteGraphEdge(Kvp.Key, AdjacentVertexHandle)
```

<a id="sym-246583"></a>

## operator >>

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 823 · function

```
void operator >>(const IGraphDeserialization & Input,UGraph & Graph)
```

AST · строки 823–973

```
825 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Gameplay Graph Deserialization")
826 Вызывает Graph.InitializeFromProperties(Input.GetProperties())
829 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Deserialize Vertices")
830 Вызывает Graph.ReserveVertices(Input.NumVertices())
831 Вызывает Input.ForEveryVertex( [&Graph](const FGraphVertexHandle& InHandle) { if (!InHandle.IsValid()) { return FGraphVertexHandle{}; } return Graph.CreateVertex(InHandle.GetUniqueIndex()); } )
844 Объявляет — TArray<FEdgeSpecifier> AllEdges;
845 Вызывает AllEdges.Reserve(Input.NumEdges())
847 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Deserialize Edges")
848 Вызывает Input.ForEveryEdge( [&Graph, &AllEdges](const FEdgeSpecifier& Data) { const FGraphVertexHandle CompleteHandle1 = Graph.GetCompleteNodeHandle(Data.GetVertexHandle1()); const FGraphVertexHandle CompleteHandle2 = Graph.GetCompleteNodeHandle(Data.GetVertexHandle2()); const bool bSuccess = Graph.CreateEdge( CompleteHandle1, CompleteHandle2, false ); if (bSuccess) { AllEdges.Add(FEdgeSpecifier{CompleteHandle1, CompleteHandle2}); } return bSuccess; } )
869 Объявляет — TArray<FGraphIslandHandle> AllIslands;
870 Вызывает AllIslands.Reserve(Input.NumIslands())
873 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Deserialize Islands")
874 Вызывает Graph.ReserveIslands(Input.NumIslands())
875 Вызывает Input.ForEveryIsland( [&Graph, &AllIslands](const FGraphIslandHandle& InHandle, const IGraphDeserialization::FIslandConstructionData& Data) { if (!InHandle.IsValid()) { return FGraphIslandHandle{}; } TArray<FGraphVertexHandle> NewIslandVertices; NewIslandVertices.Reserve(Data.Vertices.Num()); // This is a fallback to handle potentially degenerate cases where serialization // has said that a vertex is in more than one island. In that case, we treat each a // vertex as having an "implicit edge" to itself. This means that all these islands // should be merged instead of creating a new one. TArray<FGraphIslandHandle> ExistingIslands; UGraphIsland* TargetMergeIsland = nullptr; for (const FGraphVertexHandle& VertexHandle : Data.Vertices) { FGraphVertexHandle CompleteHandle = Graph.GetCompleteNodeHandle(VertexHandle); if (UGraphVertex* Vertex = CompleteHandle.GetVertex()) { if (UGraphIsland* ParentIsland = Vertex->GetParentIsland().GetIsland()) { ExistingIslands.Add(ParentIsland->Handle()); if (TargetMergeIsland) { if (ParentIsland->Num() > TargetMergeIsland->Num()) { TargetMergeIsland = ParentIsland; } } else { TargetMergeIsland = ParentIsland; } } else { NewIslandVertices.Add(CompleteHandle); } } } if (ExistingIslands.IsEmpty() || !TargetMergeIsland) { FGraphIslandHandle NewIslandHandle = Graph.CreateIsland(NewIslandVertices, InHandle.GetUniqueIndex()); AllIslands.Add(NewIslandHandle); return NewIslandHandle; } else { // Stick all new vertices into the target merge island. Also all the ExistingIslands will get merged into the TargetMergeIsland as well. // This handles the case where this new island holds vertices that are different islands already...which would be crazy! for (const FGraphVertexHandle& VertexHandle : NewIslandVertices) { TargetMergeIsland->AddVertex(VertexHandle); } for (const FGraphIslandHandle& IslandHandle : ExistingIslands) { if (IslandHandle == TargetMergeIsland->Handle()) { continue; } if (UGraphIsland* Island = IslandHandle.GetIsland()) { TSet<FGraphVertexHandle> IslandVertices = Island->GetVertices(); for (const FGraphVertexHandle& VertexHandle : IslandVertices) { TargetMergeIsland->AddVertex(VertexHandle); } ensure(Island->Num() == 0); Graph.RemoveIsland(IslandHandle); } } // Return a null handle since this is technically not a new island. return FGraphIslandHandle{}; } } )
963 Если (Graph::bFixupGraphOnLoad)
965   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Post Deserialization Fixup")
966   Вызывает Graph.MergeOrCreateIslands(AllEdges)
968   Перебор — for (const FGraphIslandHandle& NewIslandHandle : AllIslands)
970     Вызывает Graph.RemoveOrSplitIsland(NewIslandHandle.GetIsland())
```

<a id="sym-246584"></a>

## operator >>::__anon2a0089230a02

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 833 · function

```
operator >>::__anon2a0089230a02(const FGraphVertexHandle& InHandle)
```

Лямбда AST · строки 833–840

```
832 Захват лямбды — [&Graph]
834 Если (!InHandle.IsValid())
836   Возвращает FGraphVertexHandle{}
839 Возвращает Graph.CreateVertex(InHandle.GetUniqueIndex())
```

<a id="sym-246585"></a>

## operator >>::__anon2a0089230b02

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 850 · function

```
operator >>::__anon2a0089230b02(const FEdgeSpecifier& Data)
```

Лямбда AST · строки 850–865

```
849 Захват лямбды — [&Graph, &AllEdges]
851 Объявляет — const FGraphVertexHandle CompleteHandle1 = Graph.GetCompleteNodeHandle(Data.GetVertexHandle1());
852 Объявляет — const FGraphVertexHandle CompleteHandle2 = Graph.GetCompleteNodeHandle(Data.GetVertexHandle2());
854 Объявляет — const bool bSuccess = Graph.CreateEdge( CompleteHandle1, CompleteHandle2, false );
860 Если (bSuccess)
862   Вызывает AllEdges.Add(FEdgeSpecifier{CompleteHandle1, CompleteHandle2})
864 Возвращает bSuccess
```

<a id="sym-246586"></a>

## operator >>::__anon2a0089230c02

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/Graph.cpp, строка 877 · function

```
operator >>::__anon2a0089230c02(const FGraphIslandHandle& InHandle, const IGraphDeserialization::FIslandConstructionData& Data)
```

Лямбда AST · строки 877–959

```
876 Захват лямбды — [&Graph, &AllIslands]
878 Если (!InHandle.IsValid())
880   Возвращает FGraphIslandHandle{}
883 Объявляет — TArray<FGraphVertexHandle> NewIslandVertices;
884 Вызывает NewIslandVertices.Reserve(Data.Vertices.Num())
890 Объявляет — TArray<FGraphIslandHandle> ExistingIslands;
891 Объявляет — UGraphIsland* TargetMergeIsland = nullptr;
893 Перебор — for (const FGraphVertexHandle& VertexHandle : Data.Vertices)
895   Объявляет — FGraphVertexHandle CompleteHandle = Graph.GetCompleteNodeHandle(VertexHandle);
896   Если (UGraphVertex* Vertex = CompleteHandle.GetVertex())
898     Если (UGraphIsland* ParentIsland = Vertex->GetParentIsland().GetIsland())
900       Вызывает ExistingIslands.Add(ParentIsland->Handle())
902       Если (TargetMergeIsland)
904         Если (ParentIsland->Num() > TargetMergeIsland->Num())
906           Записывает в TargetMergeIsland значение ParentIsland
909       Иначе
911         Записывает в TargetMergeIsland значение ParentIsland
914     Иначе
916       Вызывает NewIslandVertices.Add(CompleteHandle)
921 Если (ExistingIslands.IsEmpty() || !TargetMergeIsland)
923   Объявляет — FGraphIslandHandle NewIslandHandle = Graph.CreateIsland(NewIslandVertices, InHandle.GetUniqueIndex());
924   Вызывает AllIslands.Add(NewIslandHandle)
925   Возвращает NewIslandHandle
927 Иначе
931   Перебор — for (const FGraphVertexHandle& VertexHandle : NewIslandVertices)
933     Вызывает TargetMergeIsland->AddVertex(VertexHandle)
936   Перебор — for (const FGraphIslandHandle& IslandHandle : ExistingIslands)
938     Если (IslandHandle == TargetMergeIsland->Handle())
940       Переходит к следующей итерации — continue;
943     Если (UGraphIsland* Island = IslandHandle.GetIsland())
945       Объявляет — TSet<FGraphVertexHandle> IslandVertices = Island->GetVertices();
946       Перебор — for (const FGraphVertexHandle& VertexHandle : IslandVertices)
948         Вызывает TargetMergeIsland->AddVertex(VertexHandle)
951       Вызывает ensure(Island->Num() == 0)
952       Вызывает Graph.RemoveIsland(IslandHandle)
957   Возвращает FGraphIslandHandle{}
```

<a id="sym-246587"></a>

## operator ==

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphDefaultSerialization.cpp, строка 7 · function

```
bool operator ==(const FSerializedEdgeData & Lhs,const FSerializedEdgeData & Rhs)
```

AST · строки 7–23

```
13 Если (Lhs.Node1 == Rhs.Node1)
15   Возвращает Lhs.Node2 == Rhs.Node2
17 Иначе
17   Если (Lhs.Node1 == Rhs.Node2)
19     Возвращает Lhs.Node2 == Rhs.Node1
22 Возвращает false
```

<a id="sym-246588"></a>

## operator !=

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphDefaultSerialization.cpp, строка 25 · function

```
bool operator !=(const FSerializedEdgeData & Lhs,const FSerializedEdgeData & Rhs)
```

AST · строки 25–29

```
28 Возвращает !(Lhs == Rhs)
```

<a id="sym-246589"></a>

## operator ==

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphDefaultSerialization.cpp, строка 31 · function

```
bool operator ==(const FSerializedIslandData & Lhs,const FSerializedIslandData & Rhs)
```

AST · строки 31–55

```
33 Если (Lhs.Vertices.Num() != Rhs.Vertices.Num())
35   Возвращает false
43 Объявляет — TSet<FGraphVertexHandle> EqualitySet{ Lhs.Vertices };
44 Вызывает ensure(EqualitySet.Num() == Lhs.Vertices.Num())
46 Перебор — for (const FGraphVertexHandle& VertexHandle : Rhs.Vertices)
48   Если (!EqualitySet.Contains(VertexHandle))
50     Возвращает false
54 Возвращает true
```

<a id="sym-246590"></a>

## operator !=

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphDefaultSerialization.cpp, строка 57 · function

```
bool operator !=(const FSerializedIslandData & Lhs,const FSerializedIslandData & Rhs)
```

AST · строки 57–60

```
59 Возвращает !(Lhs == Rhs)
```

<a id="sym-246591"></a>

## operator ==

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphDefaultSerialization.cpp, строка 62 · function

```
bool operator ==(const FSerializableGraph & Lhs,const FSerializableGraph & Rhs)
```

AST · строки 62–125

```
64 Если (Lhs.Properties != Rhs.Properties)
66   Возвращает false
69 Если (Lhs.Vertices.Num() != Rhs.Vertices.Num())
71   Возвращает false
75 Объявляет — TSet<FGraphVertexHandle> EqualitySet { Lhs.Vertices };
76 Вызывает ensure(EqualitySet.Num() == Lhs.Vertices.Num())
79 Перебор — for (const FGraphVertexHandle& VertexHandle : Rhs.Vertices)
81   Если (!EqualitySet.Contains(VertexHandle))
83     Возвращает false
88 Если (Lhs.Edges.Num() != Rhs.Edges.Num())
90   Возвращает false
94 Объявляет — TSet<FSerializedEdgeData> EqualitySet { Lhs.Edges };
95 Вызывает ensure(EqualitySet.Num() == Lhs.Edges.Num())
96 Перебор — for (const FSerializedEdgeData& EdgeData : Rhs.Edges)
98   Если (!EqualitySet.Contains(EdgeData))
100     Возвращает false
105 Если (Lhs.Islands.Num() != Rhs.Islands.Num())
107   Возвращает false
110 Перебор — for (const TPair<FGraphIslandHandle, FSerializedIslandData>& Kvp : Lhs.Islands)
112   Объявляет — const FSerializedIslandData* RhsData = Rhs.Islands.Find(Kvp.Key);
113   Если (!RhsData)
115     Возвращает false
118   Если (Kvp.Value != *RhsData)
120     Возвращает false
124 Возвращает true
```

<a id="sym-246592"></a>

## UGraphElement::UGraphElement

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphElement.cpp, строка 8 · function

```
UGraphElement::UGraphElement(EGraphElementType InElementType)
```

AST · строки 8–11

```
9 Инициализирует — : ElementType(InElementType)
10 Пустое тело функции.
```

<a id="sym-246593"></a>

## UGraphElement::UGraphElement

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphElement.cpp, строка 13 · function

```
UGraphElement::UGraphElement()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-246594"></a>

## UGraphElement::SetParentGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphElement.cpp, строка 17 · function

```
void UGraphElement::SetParentGraph(TObjectPtr<UGraph> InGraph)
```

Выполняет присваивание ParentGraph из InGraph. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в ParentGraph значение InGraph
```

<a id="sym-246595"></a>

## UGraphElement::GetGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphElement.cpp, строка 22 · function

```
TObjectPtr<UGraph> UGraphElement::GetGraph() const
```

Возвращает результат ParentGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает ParentGraph.Get()
```

<a id="sym-246596"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphHandle.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogGameplayGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-246597"></a>

## FGraphHandle::FGraphHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphHandle.cpp, строка 18 · function

```
FGraphHandle::FGraphHandle(FGraphUniqueIndex InUniqueIndex,UGraph * InGraph)
```

AST · строки 18–22

```
19 Инициализирует — : UniqueIndex(InUniqueIndex) , WeakGraph(InGraph)
21 Пустое тело функции.
```

<a id="sym-246598"></a>

## FGraphHandle::Clear

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphHandle.cpp, строка 24 · function

```
void FGraphHandle::Clear()
```

AST · строки 24–28

```
26 Записывает в UniqueIndex значение FGraphUniqueIndex()
27 Записывает в WeakGraph значение nullptr
```

<a id="sym-246599"></a>

## FGraphVertexHandle::GetVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphHandle.cpp, строка 30 · function

```
UGraphVertex * FGraphVertexHandle::GetVertex() const
```

AST · строки 30–38

```
32 Если (UGraph* Graph = GetGraph())
34   Возвращает Graph->GetVertices().FindRef(*this)
37 Возвращает nullptr
```

<a id="sym-246600"></a>

## FGraphVertexHandle::HasElement

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphHandle.cpp, строка 40 · function

```
bool FGraphVertexHandle::HasElement() const
```

AST · строки 40–48

```
42 Если (UGraph* Graph = GetGraph())
44   Возвращает Graph->GetVertices().Contains(*this)
47 Возвращает false
```

<a id="sym-246601"></a>

## FGraphIslandHandle::GetIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphHandle.cpp, строка 50 · function

```
UGraphIsland * FGraphIslandHandle::GetIsland() const
```

AST · строки 50–58

```
52 Если (UGraph* Graph = GetGraph())
54   Возвращает Graph->GetIslands().FindRef(*this)
57 Возвращает nullptr
```

<a id="sym-246602"></a>

## FGraphIslandHandle::HasElement

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphHandle.cpp, строка 60 · function

```
bool FGraphIslandHandle::HasElement() const
```

AST · строки 60–68

```
62 Если (UGraph* Graph = GetGraph())
64   Возвращает Graph->GetIslands().Contains(*this)
67 Возвращает false
```

<a id="sym-246603"></a>

## UGraphIsland::UGraphIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 9 · function

```
UGraphIsland::UGraphIsland()
```

AST · строки 9–12

```
10 Инициализирует — : Super(EGraphElementType::Island)
11 Пустое тело функции.
```

<a id="sym-246604"></a>

## UGraphIsland::Destroy

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 14 · function

```
void UGraphIsland::Destroy()
```

AST · строки 14–30

```
16 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraphIsland::Destroy)
17 Объявляет — TSet<FGraphVertexHandle> VertexCopy = Vertices;
19 Вызывает Vertices.Empty()
24 Если (UGraph* Graph = GetGraph())
26   Вызывает Graph->RemoveBulkVertices(VertexCopy.Array())
29 Вызывает HandleOnDestroyed()
```

<a id="sym-246605"></a>

## UGraphIsland::AddVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 32 · function

```
void UGraphIsland::AddVertex(const FGraphVertexHandle & Node)
```

AST · строки 32–60

```
34 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraphIsland::AddVertex)
35 Если (!ensure(Node.IsValid()))
37   Завершает вызов без значения
40 Объявляет — UGraphVertex* NodePtr = Node.GetVertex();
41 Если (!ensure(NodePtr))
43   Завершает вызов без значения
46 Объявляет — FGraphIslandHandle OldIslandHandle = NodePtr->GetParentIsland();
47 Если (OldIslandHandle.IsValid())
49   Объявляет — UGraphIsland* OldIsland = OldIslandHandle.GetIsland();
50   Если (ensure(OldIsland))
52     Вызывает OldIsland->RemoveVertex(Node)
56 Вызывает ensure(NodePtr->GetParentIsland() == FGraphIslandHandle{})
57 Вызывает NodePtr->SetParentIsland(Handle())
58 Вызывает Vertices.Add(Node)
59 Вызывает HandleOnVertexAdded(Node)
```

<a id="sym-246606"></a>

## UGraphIsland::RemoveVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 62 · function

```
void UGraphIsland::RemoveVertex(const FGraphVertexHandle & Node)
```

AST · строки 62–92

```
64 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGraphIsland::RemoveVertex)
65 Если (!ensure(Node.IsValid()))
67   Завершает вызов без значения
70 Объявляет — const bool bIsInIslandSet = Vertices.Contains(Node);
71 Объявляет — bool bIsNodeParentSet = false;
73 Объявляет — UGraphVertex* NodePtr = Node.GetVertex();
74 Если (ensure(NodePtr))
76   Записывает в bIsNodeParentSet значение NodePtr->GetParentIsland() == Handle()
77   Если (bIsNodeParentSet)
79     Вызывает NodePtr->SetParentIsland({})
83 Если (bIsInIslandSet)
85   Вызывает Vertices.Remove(Node)
88 Если (bIsInIslandSet || bIsNodeParentSet)
90   Вызывает HandleOnVertexRemoved(Node)
```

<a id="sym-246607"></a>

## UGraphIsland::ChangeVertexHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 94 · function

```
void UGraphIsland::ChangeVertexHandle(const FGraphVertexHandle & OldVertexHandle,const FGraphVertexHandle & NewVertexHandle)
```

AST · строки 94–100

```
96 Если (ensure(Vertices.Remove(OldVertexHandle)))
98   Вызывает Vertices.Add(NewVertexHandle)
```

<a id="sym-246608"></a>

## UGraphIsland::HandleOnVertexAdded

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 102 · function

```
void UGraphIsland::HandleOnVertexAdded(const FGraphVertexHandle & Handle)
```

AST · строки 102–105

```
104 Вызывает OnVertexAdded.Broadcast(this->Handle(), Handle)
```

<a id="sym-246609"></a>

## UGraphIsland::HandleOnVertexRemoved

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 107 · function

```
void UGraphIsland::HandleOnVertexRemoved(const FGraphVertexHandle & Handle)
```

AST · строки 107–110

```
109 Вызывает OnVertexRemoved.Broadcast(this->Handle(), Handle)
```

<a id="sym-246610"></a>

## UGraphIsland::HandleOnDestroyed

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 112 · function

```
void UGraphIsland::HandleOnDestroyed()
```

AST · строки 112–115

```
114 Вызывает OnDestroyed.Broadcast(Handle())
```

<a id="sym-246611"></a>

## UGraphIsland::HandleOnConnectivityChanged

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 117 · function

```
void UGraphIsland::HandleOnConnectivityChanged(EGraphIslandConnectivityChange Change)
```

AST · строки 117–120

```
119 Вызывает OnConnectivityChanged.Broadcast(Handle(), Change)
```

<a id="sym-246612"></a>

## UGraphIsland::SetOperationAllowed

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphIsland.cpp, строка 122 · function

```
void UGraphIsland::SetOperationAllowed(EGraphIslandOperations Op,bool bAllowed)
```

AST · строки 122–132

```
124 Если (bAllowed)
126   Вызывает EnumAddFlags(AllowedOperations, Op)
128 Иначе
130   Вызывает EnumRemoveFlags(AllowedOperations, Op)
```

<a id="sym-246613"></a>

## UGraphVertex::UGraphVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphVertex.cpp, строка 7 · function

```
UGraphVertex::UGraphVertex()
```

AST · строки 7–10

```
8 Инициализирует — : Super(EGraphElementType::Node)
9 Пустое тело функции.
```

<a id="sym-246614"></a>

## UGraphVertex::HasEdgeTo

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphVertex.cpp, строка 12 · function

```
bool UGraphVertex::HasEdgeTo(const FGraphVertexHandle & Other) const
```

Возвращает результат Edges.Contains с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Edges.Contains(Other)
```

<a id="sym-246615"></a>

## UGraphVertex::AddEdgeTo

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphVertex.cpp, строка 17 · function

```
void UGraphVertex::AddEdgeTo(const FGraphVertexHandle & Node)
```

Передаёт управление Edges.Add с аргументами Node. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Edges.Add(Node)
```

<a id="sym-246616"></a>

## UGraphVertex::RemoveEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphVertex.cpp, строка 22 · function

```
void UGraphVertex::RemoveEdge(const FGraphVertexHandle & AdjacentVertexHandle)
```

AST · строки 22–31

```
24 Объявляет — UGraphVertex* AdjacentVertex = AdjacentVertexHandle.GetVertex();
25 Если (ensure(AdjacentVertex))
27   Вызывает AdjacentVertex->Edges.Remove(Handle())
30 Вызывает Edges.Remove(AdjacentVertexHandle)
```

<a id="sym-246617"></a>

## UGraphVertex::ChangeEdgeVertexHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphVertex.cpp, строка 33 · function

```
void UGraphVertex::ChangeEdgeVertexHandle(const FGraphVertexHandle & OldVertexHandle,const FGraphVertexHandle & NewVertexHandle)
```

AST · строки 33–39

```
35 Если (ensure(Edges.Remove(OldVertexHandle)))
37   Вызывает Edges.Add(NewVertexHandle)
```

<a id="sym-246618"></a>

## UGraphVertex::HandleOnVertexRemoved

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphVertex.cpp, строка 41 · function

```
void UGraphVertex::HandleOnVertexRemoved()
```

AST · строки 41–44

```
43 Вызывает OnVertexRemoved.Broadcast(Handle())
```

<a id="sym-246619"></a>

## UGraphVertex::SetParentIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Private/Graph/GraphVertex.cpp, строка 46 · function

```
void UGraphVertex::SetParentIsland(const FGraphIslandHandle & Island)
```

AST · строки 46–50

```
48 Записывает в ParentIsland значение Island
49 Вызывает OnParentIslandSet.Broadcast(Handle(), Island)
```

<a id="sym-246620"></a>

## Graph::Algorithms::FindConnectedComponents

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Algorithms/Connectivity/ConnectedComponents.h, строка 15 · prototype

```
TArray<TSet<FGraphVertexHandle>> Graph::Algorithms::FindConnectedComponents(const TSet<FGraphVertexHandle> & StartingSet)
```

[Разбор связанной реализации](symbols-0247.md#sym-246539)

Комментарий исходника

```
Given a set of nodes, returns an array of connected components.
Note that any nodes that may be otherwise connected to the input nodes will be ignored
for the output if they are not in the input set.
```

<a id="sym-246621"></a>

## Graph::Algorithms::BFS

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Algorithms/Search/Search.h, строка 11 · prototype

```
FGraphVertexHandle Graph::Algorithms::BFS(const FGraphVertexHandle & Start,FSearchCallback Callback)
```

[Разбор связанной реализации](symbols-0247.md#sym-246545)

<a id="sym-246622"></a>

## Graph::Algorithms::DFS

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Algorithms/Search/Search.h, строка 12 · prototype

```
FGraphVertexHandle Graph::Algorithms::DFS(const FGraphVertexHandle & Start,FSearchCallback Callback)
```

[Разбор связанной реализации](symbols-0247.md#sym-246546)

<a id="sym-246623"></a>

## FGraphProperties::FGraphProperties

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 26 · prototype

```
FGraphProperties::FGraphProperties()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246624"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 36 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGraphVertexCreated,const FGraphVertexHandle &)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphVertexCreated,const FGraphVertexHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-246625"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 37 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGraphIslandCreated,const FGraphIslandHandle &)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphIslandCreated,const FGraphIslandHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-246626"></a>

## FEdgeSpecifier::FEdgeSpecifier

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 43 · prototype

```
FEdgeSpecifier::FEdgeSpecifier(const FGraphVertexHandle & InVertexHandle1,const FGraphVertexHandle & InVertexHandle2)
```

[Разбор связанной реализации](symbols-0247.md#sym-246668)

<a id="sym-246627"></a>

## FEdgeSpecifier::FEdgeSpecifier

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 44 · prototype

```
FEdgeSpecifier::FEdgeSpecifier(const FEdgeSpecifier &)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246628"></a>

## FEdgeSpecifier::FEdgeSpecifier

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 45 · prototype

```
FEdgeSpecifier::FEdgeSpecifier(FEdgeSpecifier &&)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246629"></a>

## FEdgeSpecifier::operator =

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 46 · prototype

```
FEdgeSpecifier & FEdgeSpecifier::operator =(const FEdgeSpecifier &)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-246630"></a>

## FEdgeSpecifier::operator =

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 47 · prototype

```
FEdgeSpecifier & FEdgeSpecifier::operator =(FEdgeSpecifier &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-246631"></a>

## GetTypeHash

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 53 · function

```
uint32 GetTypeHash(const FEdgeSpecifier & InEdge)
```

Возвращает результат GetTypeHash с аргументами TPair<FGraphVertexHandle, FGraphVertexHandle>{InEdge.VertexHandle1, InEdge.VertexHandle2}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает GetTypeHash(TPair<FGraphVertexHandle, FGraphVertexHandle>{InEdge.VertexHandle1, InEdge.VertexHandle2})
```

<a id="sym-246632"></a>

## FEdgeSpecifier::GetVertexHandle1

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 58 · function

```
const FGraphVertexHandle & FEdgeSpecifier::GetVertexHandle1() const
```

Границы Ctags · строки 58–58

```
58 Возвращает VertexHandle1
```

<a id="sym-246633"></a>

## FEdgeSpecifier::GetVertexHandle2

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 59 · function

```
const FGraphVertexHandle & FEdgeSpecifier::GetVertexHandle2() const
```

Границы Ctags · строки 59–59

```
59 Возвращает VertexHandle2
```

<a id="sym-246634"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 66 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGraphEdgeCreated,const FEdgeSpecifier &)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphEdgeCreated,const FEdgeSpecifier &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-246635"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 67 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGraphEdgeRemoved,const FEdgeSpecifier &)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphEdgeRemoved,const FEdgeSpecifier &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-246636"></a>

## UGraph::UGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 96 · prototype

```
UGraph::UGraph()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246637"></a>

## UGraph::Empty

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 98 · prototype

```
UE_API void UGraph::Empty()
```

[Разбор связанной реализации](symbols-0247.md#sym-246548)

<a id="sym-246638"></a>

## UGraph::InitializeFromProperties

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 99 · prototype

```
UE_API void UGraph::InitializeFromProperties(const FGraphProperties & Properties)
```

[Разбор связанной реализации](symbols-0247.md#sym-246549)

<a id="sym-246639"></a>

## UGraph::GetCompleteNodeHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 102 · prototype

```
UE_API FGraphVertexHandle UGraph::GetCompleteNodeHandle(const FGraphVertexHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246571)

Комментарий исходника

```
Given a node handle, find the handle in the current graph with a proper element set.
```

<a id="sym-246640"></a>

## UGraph::CreateVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 105 · prototype

```
UE_API FGraphVertexHandle UGraph::CreateVertex(FGraphUniqueIndex InUniqueIndex=FGraphUniqueIndex::CreateUniqueIndex (false))
```

[Разбор связанной реализации](symbols-0247.md#sym-246550)

Комментарий исходника

```
Create a node with the specified subclass, adds it to the graph, and returns a handle to it.
```

<a id="sym-246641"></a>

## UGraph::ChangeVertexHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 108 · prototype

```
UE_API void UGraph::ChangeVertexHandle(const FGraphVertexHandle & OldVertexHandle,const FGraphVertexHandle & NewVertexHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246551)

Комментарий исходника

```
Changes a node handle, updating all the references. The vertex must exist.
```

<a id="sym-246642"></a>

## UGraph::CreateBulkEdges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 111 · prototype

```
UE_API void UGraph::CreateBulkEdges(TArray<FEdgeSpecifier> && NodesToConnect)
```

[Разбор связанной реализации](symbols-0247.md#sym-246555)

Комментарий исходника

```
Creates edges in bulk. This is more efficient than calling CreateEdge multiple times since we will only try to assign a node to an island once.
```

<a id="sym-246643"></a>

## UGraph::RemoveVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 114 · prototype

```
UE_API void UGraph::RemoveVertex(const FGraphVertexHandle & NodeHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246564)

Комментарий исходника

```
Removes a node from the graph along with any edges that contain it.
```

<a id="sym-246644"></a>

## UGraph::RemoveBulkVertices

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 116 · prototype

```
UE_API void UGraph::RemoveBulkVertices(const TArray<FGraphVertexHandle> & InHandles)
```

[Разбор связанной реализации](symbols-0247.md#sym-246565)

<a id="sym-246645"></a>

## UGraph::RemoveEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 119 · prototype

```
UE_API void UGraph::RemoveEdge(const FGraphVertexHandle & VertexHandleA,const FGraphVertexHandle & VertexHandleB)
```

[Разбор связанной реализации](symbols-0247.md#sym-246567)

Комментарий исходника

```
Removes an edge between two nodes
```

<a id="sym-246646"></a>

## UGraph::FinalizeVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 122 · prototype

```
UE_API void UGraph::FinalizeVertex(const FGraphVertexHandle & InHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246574)

Комментарий исходника

```
This should be called immediately after a node and any relevant edges have been added to the graph.
```

<a id="sym-246647"></a>

## UGraph::RemoveIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 125 · prototype

```
UE_API void UGraph::RemoveIsland(const FGraphIslandHandle & IslandHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246558)

Комментарий исходника

```
Remove an island from the graph.
```

<a id="sym-246648"></a>

## UGraph::RefreshIslandConnectivity

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 128 · prototype

```
UE_API void UGraph::RefreshIslandConnectivity(const FGraphIslandHandle & IslandHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246576)

Комментарий исходника

```
Refresh the connectivity of the given island (re-check to see whether it should be split).
```

<a id="sym-246649"></a>

## UGraph::NumVertices

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 130 · function

```
int32 UGraph::NumVertices() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает Vertices.Num()
```

<a id="sym-246650"></a>

## UGraph::NumIslands

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 131 · function

```
int32 UGraph::NumIslands() const
```

Возвращает результат Islands.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает Islands.Num()
```

<a id="sym-246651"></a>

## UGraph::ForEachIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 134 · function

```
void UGraph::ForEachIsland(TLambda && Lambda)
```

AST · строки 134–140

```
136 Перебор — for (const TPair<FGraphIslandHandle, TObjectPtr<UGraphIsland>>& Kvp : Islands)
138   Вызывает Lambda(Kvp.Key, Kvp.Value)
```

<a id="sym-246652"></a>

## UGraph::GetVertices

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 147 · function

```
const TMap<FGraphVertexHandle,TObjectPtr<UGraphVertex>> & UGraph::GetVertices() const
```

Границы Ctags · строки 147–147

```
147 Возвращает Vertices
```

<a id="sym-246653"></a>

## UGraph::GetIslands

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 148 · function

```
const TMap<FGraphIslandHandle,TObjectPtr<UGraphIsland>> & UGraph::GetIslands() const
```

Границы Ctags · строки 148–148

```
148 Возвращает Islands
```

<a id="sym-246654"></a>

## UGraph::GetProperties

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 149 · function

```
const FGraphProperties & UGraph::GetProperties() const
```

Границы Ctags · строки 149–149

```
149 Возвращает Properties
```

<a id="sym-246655"></a>

## UGraph::GetSafeVertexFromHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 151 · prototype

```
UE_API UGraphVertex * UGraph::GetSafeVertexFromHandle(const FGraphVertexHandle & Handle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246577)

<a id="sym-246656"></a>

## UGraph::GetSafeIslandFromHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 152 · prototype

```
UE_API UGraphIsland * UGraph::GetSafeIslandFromHandle(const FGraphIslandHandle & Handle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246578)

<a id="sym-246657"></a>

## UGraph::MergeOrCreateIslands

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 159 · prototype

```
UE_API void UGraph::MergeOrCreateIslands(const TArray<FEdgeSpecifier> & InEdges)
```

[Разбор связанной реализации](symbols-0247.md#sym-246559)

Комментарий исходника

```
When we add multiple edges into the graph. This function will ensure that the interactions we make externally are kept to a minimum.
```

<a id="sym-246658"></a>

## UGraph::RemoveOrSplitIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 162 · prototype

```
UE_API void UGraph::RemoveOrSplitIsland(TObjectPtr<UGraphIsland> Island)
```

[Разбор связанной реализации](symbols-0247.md#sym-246569)

Комментарий исходника

```
After a change, this function will remove the island if it's empty or will attempt to split it into two smaller islands.
```

<a id="sym-246659"></a>

## UGraph::ReserveVertices

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 165 · prototype

```
UE_API void UGraph::ReserveVertices(int32 Delta)
```

[Разбор связанной реализации](symbols-0247.md#sym-246579)

Комментарий исходника

```
Used for bulk loading in vertices/edges/islands.
```

<a id="sym-246660"></a>

## UGraph::ReserveIslands

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 166 · prototype

```
UE_API void UGraph::ReserveIslands(int32 Delta)
```

[Разбор связанной реализации](symbols-0247.md#sym-246580)

<a id="sym-246661"></a>

## UGraph::CreateIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 176 · prototype

```
UE_API FGraphIslandHandle UGraph::CreateIsland(TArray<FGraphVertexHandle> Nodes,FGraphUniqueIndex InUniqueIndex=FGraphUniqueIndex ())
```

[Разбор связанной реализации](symbols-0247.md#sym-246556)

Комментарий исходника

```
Creates an island out of a given set of nodes.
```

<a id="sym-246662"></a>

## UGraph::CreateEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 179 · prototype

```
UE_API bool UGraph::CreateEdge(FGraphVertexHandle Node1,FGraphVertexHandle Node2,bool bMergeIslands=true)
```

[Разбор связанной реализации](symbols-0247.md#sym-246554)

Комментарий исходника

```
Creates an edge between the two nodes.
```

<a id="sym-246663"></a>

## UGraph::RegisterVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 182 · prototype

```
UE_API void UGraph::RegisterVertex(TObjectPtr<UGraphVertex> Node)
```

[Разбор связанной реализации](symbols-0247.md#sym-246553)

Комментарий исходника

```
Adds a node to the graph's node collection and modifies the NextAvailableNodeUniqueIndex as necessary to maintain its validity.
```

<a id="sym-246664"></a>

## UGraph::RegisterIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 185 · prototype

```
UE_API void UGraph::RegisterIsland(TObjectPtr<UGraphIsland> Edge)
```

[Разбор связанной реализации](symbols-0247.md#sym-246557)

Комментарий исходника

```
Add an island to the graph and modifies the NextAvailableIslandUniqueIndex as necessary to maintain its validity.
```

<a id="sym-246665"></a>

## UGraph::RemoveEdgeInternal

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 188 · prototype

```
UE_API void UGraph::RemoveEdgeInternal(const FGraphVertexHandle & VertexHandleA,const FGraphVertexHandle & VertexHandleB,bool bHandleIslands)
```

[Разбор связанной реализации](symbols-0247.md#sym-246568)

Комментарий исходника

```
Need this so that users aren't able to pass in bHandleIslands = false.
```

<a id="sym-246666"></a>

## UGraph::CreateTypedVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 191 · prototype

```
UE_API TObjectPtr<UGraphVertex> UGraph::CreateTypedVertex() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246572)

Комментарий исходника

```
Factory functions for creating an appropriately typed node/edge/island.
```

<a id="sym-246667"></a>

## UGraph::CreateTypedIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 192 · prototype

```
UE_API TObjectPtr<UGraphIsland> UGraph::CreateTypedIsland() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246573)

<a id="sym-246668"></a>

## FEdgeSpecifier::FEdgeSpecifier

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/Graph.h, строка 197 · function

```
FEdgeSpecifier::FEdgeSpecifier(const FGraphVertexHandle & InVertexHandle1,const FGraphVertexHandle & InVertexHandle2)
```

AST · строки 197–205

```
198 Инициализирует — : VertexHandle1(InVertexHandle1) , VertexHandle2(InVertexHandle2)
201 Если (VertexHandle2 < VertexHandle1)
203   Вызывает std::swap(VertexHandle1, VertexHandle2)
```

<a id="sym-246669"></a>

## GetTypeHash

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 27 · function

```
uint32 GetTypeHash(const FSerializedEdgeData & EdgeData)
```

AST · строки 27–30

```
29 Возвращает HashCombine(GetTypeHash(EdgeData.Node1), GetTypeHash(EdgeData.Node2))
```

<a id="sym-246670"></a>

## TDefaultGraphSerialization::~TDefaultGraphSerialization

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 78 · prototype

```
TDefaultGraphSerialization::~TDefaultGraphSerialization()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246671"></a>

## TDefaultGraphSerialization::GetData

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 80 · function

```
const TSerializableGraph & TDefaultGraphSerialization::GetData() const
```

Границы Ctags · строки 80–80

```
80 Возвращает Data
```

<a id="sym-246672"></a>

## TDefaultGraphSerialization::Initialize

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 82 · function

```
void TDefaultGraphSerialization::Initialize(int32 NumVertices,int32 NumEdges,int32 NumIslands)
```

AST · строки 82–87

```
84 Вызывает Data.Vertices.Reserve(NumVertices)
85 Вызывает Data.Edges.Reserve(NumEdges)
86 Вызывает Data.Islands.Reserve(NumIslands)
```

<a id="sym-246673"></a>

## TDefaultGraphSerialization::WriteGraphProperties

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 89 · function

```
void TDefaultGraphSerialization::WriteGraphProperties(const FGraphProperties & Properties)
```

Выполняет присваивание Data.Properties из Properties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в Data.Properties значение Properties
```

<a id="sym-246674"></a>

## TDefaultGraphSerialization::WriteGraphVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 94 · function

```
void TDefaultGraphSerialization::WriteGraphVertex(const FGraphVertexHandle & VertexHandle,const UGraphVertex * Vertex)
```

Передаёт управление Data.Vertices.Add с аргументами VertexHandle. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Data.Vertices.Add(VertexHandle)
```

<a id="sym-246675"></a>

## TDefaultGraphSerialization::WriteGraphEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 99 · function

```
void TDefaultGraphSerialization::WriteGraphEdge(const FGraphVertexHandle & VertexHandleA,const FGraphVertexHandle & VertexHandleB)
```

AST · строки 99–105

```
101 Объявляет — FSerializedEdgeData Serialized;
102 Записывает в Serialized.Node1 значение VertexHandleA
103 Записывает в Serialized.Node2 значение VertexHandleB
104 Вызывает Data.Edges.Emplace(MoveTemp(Serialized))
```

<a id="sym-246676"></a>

## TDefaultGraphSerialization::WriteGraphIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 107 · function

```
void TDefaultGraphSerialization::WriteGraphIsland(const FGraphIslandHandle & IslandHandle,const UGraphIsland * Island)
```

AST · строки 107–121

```
109 Если (!ensure(Island))
111   Завершает вызов без значения
114 Объявляет — FSerializedIslandData Serialized;
115 Перебор — for (const FGraphVertexHandle& Handle : Island->GetVertices())
117   Вызывает Serialized.Vertices.Add(Handle)
120 Вызывает Data.Islands.Emplace(IslandHandle, MoveTemp(Serialized))
```

<a id="sym-246677"></a>

## TDefaultGraphSerialization::Reset

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 123 · function

```
void TDefaultGraphSerialization::Reset()
```

AST · строки 123–128

```
125 Вызывает Data.Vertices.Reset()
126 Вызывает Data.Edges.Reset()
127 Вызывает Data.Islands.Reset()
```

<a id="sym-246678"></a>

## TDefaultGraphDeserialization::TDefaultGraphDeserialization

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 139 · function

```
TDefaultGraphDeserialization::TDefaultGraphDeserialization(const TSerializableGraph & InData)
```

AST · строки 139–142

```
140 Инициализирует — : Data(InData)
141 Пустое тело функции.
```

<a id="sym-246679"></a>

## TDefaultGraphDeserialization::~TDefaultGraphDeserialization

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 143 · prototype

```
TDefaultGraphDeserialization::~TDefaultGraphDeserialization()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246680"></a>

## TDefaultGraphDeserialization::GetProperties

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 145 · function

```
const FGraphProperties & TDefaultGraphDeserialization::GetProperties() const
```

Границы Ctags · строки 145–148

```
147 Возвращает Data.Properties
```

<a id="sym-246681"></a>

## TDefaultGraphDeserialization::NumVertices

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 150 · function

```
int32 TDefaultGraphDeserialization::NumVertices() const
```

Возвращает результат Data.Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Data.Vertices.Num()
```

<a id="sym-246682"></a>

## TDefaultGraphDeserialization::ForEveryVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 155 · function

```
void TDefaultGraphDeserialization::ForEveryVertex(const TFunction<FGraphVertexHandle (const FGraphVertexHandle &)> & Lambda) const
```

AST · строки 155–165

```
157 Перебор — for (const FGraphVertexHandle& SerializedHandle : Data.Vertices)
159   Объявляет — const FGraphVertexHandle FinalHandle = Lambda(SerializedHandle);
160   Если (FinalHandle.IsValid())
162     Вызывает OnDeserializedVertex(FinalHandle)
```

<a id="sym-246683"></a>

## TDefaultGraphDeserialization::NumEdges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 167 · function

```
int32 TDefaultGraphDeserialization::NumEdges() const
```

Возвращает результат Data.Edges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает Data.Edges.Num()
```

<a id="sym-246684"></a>

## TDefaultGraphDeserialization::ForEveryEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 172 · function

```
void TDefaultGraphDeserialization::ForEveryEdge(const TFunction<bool (const FEdgeSpecifier &)> & Lambda) const
```

AST · строки 172–182

```
174 Перебор — for (const FSerializedEdgeData& Serialized : Data.Edges)
176   Объявляет — const FEdgeSpecifier Construction{ Serialized.Node1, Serialized.Node2 };
177   Если (Lambda(Construction))
179     Вызывает OnDeserializedEdge(Construction)
```

<a id="sym-246685"></a>

## TDefaultGraphDeserialization::NumIslands

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 184 · function

```
int32 TDefaultGraphDeserialization::NumIslands() const
```

Возвращает результат Data.Islands.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает Data.Islands.Num()
```

<a id="sym-246686"></a>

## TDefaultGraphDeserialization::ForEveryIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 189 · function

```
void TDefaultGraphDeserialization::ForEveryIsland(const TFunction<FGraphIslandHandle (const FGraphIslandHandle &,const FIslandConstructionData &)> & Lambda) const
```

AST · строки 189–207

```
191 Перебор — for (const TPair<FGraphIslandHandle, FSerializedIslandData>& Serialized : Data.Islands)
193   Если (Serialized.Value.Vertices.IsEmpty())
195     Переходит к следующей итерации — continue;
198   Объявляет — FIslandConstructionData Construction;
199   Записывает в Construction.Vertices значение Serialized.Value.Vertices
201   Объявляет — const FGraphIslandHandle FinalHandle = Lambda(Serialized.Key, Construction);
202   Если (FinalHandle.IsValid())
204     Вызывает OnDeserializedIsland(FinalHandle)
```

<a id="sym-246687"></a>

## TDefaultGraphDeserialization::OnDeserializedVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 210 · function

```
void TDefaultGraphDeserialization::OnDeserializedVertex(const FGraphVertexHandle & VertexHandle) const
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-246688"></a>

## TDefaultGraphDeserialization::OnDeserializedEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 211 · function

```
void TDefaultGraphDeserialization::OnDeserializedEdge(const FEdgeSpecifier & Edge) const
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-246689"></a>

## TDefaultGraphDeserialization::OnDeserializedIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 212 · function

```
void TDefaultGraphDeserialization::OnDeserializedIsland(const FGraphIslandHandle & IslandHandle) const
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-246690"></a>

## TDefaultGraphVertexDeltaAction::TDefaultGraphVertexDeltaAction

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 233 · function

```
TDefaultGraphVertexDeltaAction::TDefaultGraphVertexDeltaAction(const FGraphVertexHandle & InHandle)
```

AST · строки 233–235

```
234 Инициализирует — : VertexHandle(InHandle)
235 Пустое тело функции.
```

<a id="sym-246691"></a>

## TDefaultGraphEdgeDeltaAction::TDefaultGraphEdgeDeltaAction

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 244 · function

```
TDefaultGraphEdgeDeltaAction::TDefaultGraphEdgeDeltaAction(const FEdgeSpecifier & InEdge)
```

AST · строки 244–246

```
245 Инициализирует — : Edge(InEdge)
246 Пустое тело функции.
```

<a id="sym-246692"></a>

## TDefaultGraphIslandDeltaAction::TDefaultGraphIslandDeltaAction

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 255 · function

```
TDefaultGraphIslandDeltaAction::TDefaultGraphIslandDeltaAction(const FGraphIslandHandle & InHandle)
```

AST · строки 255–257

```
256 Инициализирует — : IslandHandle(InHandle)
257 Пустое тело функции.
```

<a id="sym-246693"></a>

## TDefaultGraphIslandVertexDeltaAction::TDefaultGraphIslandVertexDeltaAction

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 267 · function

```
TDefaultGraphIslandVertexDeltaAction::TDefaultGraphIslandVertexDeltaAction(const FGraphIslandHandle & InIslandHandle,const FGraphVertexHandle & InVertexHandle)
```

AST · строки 267–270

```
268 Инициализирует — : IslandHandle(InIslandHandle) , VertexHandle(InVertexHandle)
270 Пустое тело функции.
```

<a id="sym-246694"></a>

## TDefaultGraphDeltaActionHandler::InitializeFromGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 297 · function

```
void TDefaultGraphDeltaActionHandler::InitializeFromGraph(const TInSerializableGraph & InGraph)
```

AST · строки 297–301

```
299 Вызывает IncrementalVertices.Append(InGraph.Vertices)
300 Вызывает IncrementalEdges.Append(InGraph.Edges)
```

<a id="sym-246695"></a>

## TDefaultGraphDeltaActionHandler::Flush

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 303 · function

```
void TDefaultGraphDeltaActionHandler::Flush(TInSerializableGraph & OutGraph)
```

AST · строки 303–307

```
305 Записывает в OutGraph.Vertices значение IncrementalVertices.Array()
306 Записывает в OutGraph.Edges значение IncrementalEdges.Array()
```

<a id="sym-246696"></a>

## TDefaultGraphDeltaActionHandler::Visit

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 309 · function

```
void TDefaultGraphDeltaActionHandler::Visit(const FCreateVertexDeltaAction & Action,TInSerializableGraph & OutGraph)
```

AST · строки 309–313

```
311 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TDefaultGraphDeltaActionHandler::VisitCreateVertex)
312 Вызывает IncrementalVertices.Add(Action.VertexHandle)
```

<a id="sym-246697"></a>

## TDefaultGraphDeltaActionHandler::Visit

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 315 · function

```
void TDefaultGraphDeltaActionHandler::Visit(const FRemoveVertexDeltaAction & Action,TInSerializableGraph & OutGraph)
```

AST · строки 315–319

```
317 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TDefaultGraphDeltaActionHandler::VisitRemoveVertex)
318 Вызывает IncrementalVertices.Remove(Action.VertexHandle)
```

<a id="sym-246698"></a>

## TDefaultGraphDeltaActionHandler::Visit

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 321 · function

```
void TDefaultGraphDeltaActionHandler::Visit(const FCreateEdgeDeltaAction & Action,TInSerializableGraph & OutGraph)
```

AST · строки 321–328

```
323 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TDefaultGraphDeltaActionHandler::VisitCreateEdge)
324 Объявляет — FSerializedEdgeData Data;
325 Записывает в Data.Node1 значение Action.Edge.GetVertexHandle1()
326 Записывает в Data.Node2 значение Action.Edge.GetVertexHandle2()
327 Вызывает IncrementalEdges.Emplace(MoveTemp(Data))
```

<a id="sym-246699"></a>

## TDefaultGraphDeltaActionHandler::Visit

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 330 · function

```
void TDefaultGraphDeltaActionHandler::Visit(const FRemoveEdgeDeltaAction & Action,TInSerializableGraph & OutGraph)
```

AST · строки 330–337

```
332 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TDefaultGraphDeltaActionHandler::VisitRemoveEdge)
333 Объявляет — FSerializedEdgeData Data;
334 Записывает в Data.Node1 значение Action.Edge.GetVertexHandle1()
335 Записывает в Data.Node2 значение Action.Edge.GetVertexHandle2()
336 Вызывает IncrementalEdges.Remove(Data)
```

<a id="sym-246700"></a>

## TDefaultGraphDeltaActionHandler::Visit

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 339 · function

```
void TDefaultGraphDeltaActionHandler::Visit(const FCreateIslandDeltaAction & Action,TInSerializableGraph & OutGraph)
```

AST · строки 339–345

```
341 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TDefaultGraphDeltaActionHandler::VisitCreateIsland)
344 Вызывает OutGraph.Islands.Emplace(Action.IslandHandle, FSerializedIslandData{})
```

<a id="sym-246701"></a>

## TDefaultGraphDeltaActionHandler::Visit

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 347 · function

```
void TDefaultGraphDeltaActionHandler::Visit(const FRemoveIslandDeltaAction & Action,TInSerializableGraph & OutGraph)
```

AST · строки 347–351

```
349 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TDefaultGraphDeltaActionHandler::VisitRemoveIsland)
350 Вызывает OutGraph.Islands.Remove(Action.IslandHandle)
```

<a id="sym-246702"></a>

## TDefaultGraphDeltaActionHandler::Visit

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 353 · function

```
void TDefaultGraphDeltaActionHandler::Visit(const FAddIslandVertexDeltaAction & Action,TInSerializableGraph & OutGraph)
```

AST · строки 353–360

```
355 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TDefaultGraphDeltaActionHandler::VisitAddIslandVertex)
356 Если (FSerializedIslandData* Data = OutGraph.Islands.Find(Action.IslandHandle))
358   Вызывает Data->Vertices.AddUnique(Action.VertexHandle)
```

<a id="sym-246703"></a>

## TDefaultGraphDeltaActionHandler::Visit

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 362 · function

```
void TDefaultGraphDeltaActionHandler::Visit(const FRemoveIslandVertexDeltaAction & Action,TInSerializableGraph & OutGraph)
```

AST · строки 362–369

```
364 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TDefaultGraphDeltaActionHandler::VisitRemoveIslandVertex)
365 Если (FSerializedIslandData* Data = OutGraph.Islands.Find(Action.IslandHandle))
367   Вызывает Data->Vertices.RemoveSwap(Action.VertexHandle, EAllowShrinking::No)
```

<a id="sym-246704"></a>

## TDefaultGraphIncrementalSerialization::TDefaultGraphIncrementalSerialization

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 389 · function

```
TDefaultGraphIncrementalSerialization::TDefaultGraphIncrementalSerialization(UGraph * InGraph)
```

AST · строки 389–409

```
390 Инициализирует — : TGraphIncrementalSerialization<TSerializer, TDeltaActionHandler>(InGraph)
392 Если (InGraph)
394   Вызывает InGraph->OnVertexCreated.AddRaw(this, &TDefaultGraphIncrementalSerialization::OnGraphVertexCreated)
395   Вызывает InGraph->OnEdgeCreated.AddRaw(this, &TDefaultGraphIncrementalSerialization::OnGraphEdgeCreated)
396   Вызывает InGraph->OnEdgeRemoved.AddRaw(this, &TDefaultGraphIncrementalSerialization::OnGraphEdgeRemoved)
397   Вызывает InGraph->OnIslandCreated.AddRaw(this, &TDefaultGraphIncrementalSerialization::OnGraphIslandCreated)
399   Перебор — for (const TPair<FGraphVertexHandle, TObjectPtr<UGraphVertex>>& Kvp : InGraph->GetVertices())
401     Вызывает StartListenToVertexChanges(Kvp.Key)
404   Перебор — for (const TPair<FGraphIslandHandle, TObjectPtr<UGraphIsland>>& Kvp : InGraph->GetIslands())
406     Вызывает StartListenToIslandChanges(Kvp.Key)
```

<a id="sym-246705"></a>

## TDefaultGraphIncrementalSerialization::~TDefaultGraphIncrementalSerialization

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 411 · function

```
TDefaultGraphIncrementalSerialization::~TDefaultGraphIncrementalSerialization()
```

AST · строки 411–430

```
413 Если (UGraph* Graph = this->GetGraph())
415   Вызывает Graph->OnVertexCreated.RemoveAll(this)
416   Вызывает Graph->OnEdgeCreated.RemoveAll(this)
417   Вызывает Graph->OnEdgeRemoved.RemoveAll(this)
418   Вызывает Graph->OnIslandCreated.RemoveAll(this)
420   Перебор — for (const TPair<FGraphVertexHandle, TObjectPtr<UGraphVertex>>& Kvp : Graph->GetVertices())
422     Вызывает StopListenToVertexChanges(Kvp.Key)
425   Перебор — for (const TPair<FGraphIslandHandle, TObjectPtr<UGraphIsland>>& Kvp : Graph->GetIslands())
427     Вызывает StopListenToIslandChanges(Kvp.Key)
```

<a id="sym-246706"></a>

## TDefaultGraphIncrementalSerialization::OnGraphVertexCreated

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 433 · function

```
void TDefaultGraphIncrementalSerialization::OnGraphVertexCreated(const FGraphVertexHandle & VertexHandle)
```

AST · строки 433–437

```
435 Вызывает this->template AddDeltaAction<typename TDeltaActionHandler::FCreateVertexDeltaAction>(VertexHandle)
436 Вызывает StartListenToVertexChanges(VertexHandle)
```

<a id="sym-246707"></a>

## TDefaultGraphIncrementalSerialization::OnGraphVertexRemoved

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 439 · function

```
void TDefaultGraphIncrementalSerialization::OnGraphVertexRemoved(const FGraphVertexHandle & VertexHandle)
```

AST · строки 439–443

```
441 Вызывает this->template AddDeltaAction<typename TDeltaActionHandler::FRemoveVertexDeltaAction>(VertexHandle)
442 Вызывает StopListenToVertexChanges(VertexHandle)
```

<a id="sym-246708"></a>

## TDefaultGraphIncrementalSerialization::OnGraphEdgeCreated

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 445 · function

```
void TDefaultGraphIncrementalSerialization::OnGraphEdgeCreated(const FEdgeSpecifier & Edge)
```

AST · строки 445–448

```
447 Вызывает this->template AddDeltaAction<typename TDeltaActionHandler::FCreateEdgeDeltaAction>(Edge)
```

<a id="sym-246709"></a>

## TDefaultGraphIncrementalSerialization::OnGraphEdgeRemoved

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 450 · function

```
void TDefaultGraphIncrementalSerialization::OnGraphEdgeRemoved(const FEdgeSpecifier & Edge)
```

AST · строки 450–453

```
452 Вызывает this->template AddDeltaAction<typename TDeltaActionHandler::FRemoveEdgeDeltaAction>(Edge)
```

<a id="sym-246710"></a>

## TDefaultGraphIncrementalSerialization::OnGraphIslandCreated

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 455 · function

```
void TDefaultGraphIncrementalSerialization::OnGraphIslandCreated(const FGraphIslandHandle & IslandHandle)
```

AST · строки 455–459

```
457 Вызывает this->template AddDeltaAction<typename TDeltaActionHandler::FCreateIslandDeltaAction>(IslandHandle)
458 Вызывает StartListenToIslandChanges(IslandHandle)
```

<a id="sym-246711"></a>

## TDefaultGraphIncrementalSerialization::OnGraphIslandRemoved

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 461 · function

```
void TDefaultGraphIncrementalSerialization::OnGraphIslandRemoved(const FGraphIslandHandle & IslandHandle)
```

AST · строки 461–465

```
463 Вызывает this->template AddDeltaAction<typename TDeltaActionHandler::FRemoveIslandDeltaAction>(IslandHandle)
464 Вызывает StopListenToIslandChanges(IslandHandle)
```

<a id="sym-246712"></a>

## TDefaultGraphIncrementalSerialization::OnGraphIslandVertexAdded

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 467 · function

```
void TDefaultGraphIncrementalSerialization::OnGraphIslandVertexAdded(const FGraphIslandHandle & IslandHandle,const FGraphVertexHandle & VertexHandle)
```

AST · строки 467–470

```
469 Вызывает this->template AddDeltaAction<typename TDeltaActionHandler::FAddIslandVertexDeltaAction>(IslandHandle, VertexHandle)
```

<a id="sym-246713"></a>

## TDefaultGraphIncrementalSerialization::OnGraphIslandVertexRemoved

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 472 · function

```
void TDefaultGraphIncrementalSerialization::OnGraphIslandVertexRemoved(const FGraphIslandHandle & IslandHandle,const FGraphVertexHandle & VertexHandle)
```

AST · строки 472–475

```
474 Вызывает this->template AddDeltaAction<typename TDeltaActionHandler::FRemoveIslandVertexDeltaAction>(IslandHandle, VertexHandle)
```

<a id="sym-246714"></a>

## TDefaultGraphIncrementalSerialization::StartListenToVertexChanges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 477 · function

```
void TDefaultGraphIncrementalSerialization::StartListenToVertexChanges(const FGraphVertexHandle & VertexHandle)
```

AST · строки 477–483

```
479 Если (UGraphVertex* Vertex = VertexHandle.GetVertex())
481   Вызывает Vertex->OnVertexRemoved.AddRaw(this, &TDefaultGraphIncrementalSerialization::OnGraphVertexRemoved)
```

<a id="sym-246715"></a>

## TDefaultGraphIncrementalSerialization::StopListenToVertexChanges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 485 · function

```
void TDefaultGraphIncrementalSerialization::StopListenToVertexChanges(const FGraphVertexHandle & VertexHandle)
```

AST · строки 485–491

```
487 Если (UGraphVertex* Vertex = VertexHandle.GetVertex())
489   Вызывает Vertex->OnVertexRemoved.RemoveAll(this)
```

<a id="sym-246716"></a>

## TDefaultGraphIncrementalSerialization::StartListenToIslandChanges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 493 · function

```
void TDefaultGraphIncrementalSerialization::StartListenToIslandChanges(const FGraphIslandHandle & IslandHandle)
```

AST · строки 493–501

```
495 Если (UGraphIsland* Island = IslandHandle.GetIsland())
497   Вызывает Island->OnDestroyed.AddRaw(this, &TDefaultGraphIncrementalSerialization::OnGraphIslandRemoved)
498   Вызывает Island->OnVertexAdded.AddRaw(this, &TDefaultGraphIncrementalSerialization::OnGraphIslandVertexAdded)
499   Вызывает Island->OnVertexRemoved.AddRaw(this, &TDefaultGraphIncrementalSerialization::OnGraphIslandVertexRemoved)
```

<a id="sym-246717"></a>

## TDefaultGraphIncrementalSerialization::StopListenToIslandChanges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphDefaultSerialization.h, строка 503 · function

```
void TDefaultGraphIncrementalSerialization::StopListenToIslandChanges(const FGraphIslandHandle & IslandHandle)
```

AST · строки 503–511

```
505 Если (UGraphIsland* Island = IslandHandle.GetIsland())
507   Вызывает Island->OnDestroyed.RemoveAll(this)
508   Вызывает Island->OnVertexAdded.RemoveAll(this)
509   Вызывает Island->OnVertexRemoved.RemoveAll(this)
```

<a id="sym-246718"></a>

## UGraphElement::UGraphElement

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphElement.h, строка 27 · prototype

```
UE_API UGraphElement::UGraphElement(EGraphElementType InElementType)
```

[Разбор связанной реализации](symbols-0247.md#sym-246592)

<a id="sym-246719"></a>

## UGraphElement::GetElementType

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphElement.h, строка 28 · function

```
EGraphElementType UGraphElement::GetElementType() const
```

AST · строки 28–28

```
28 Возвращает ElementType
```

<a id="sym-246720"></a>

## UGraphElement::UGraphElement

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphElement.h, строка 32 · prototype

```
UE_API UGraphElement::UGraphElement()
```

[Разбор связанной реализации](symbols-0247.md#sym-246593)

<a id="sym-246721"></a>

## UGraphElement::SetUniqueIndex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphElement.h, строка 34 · function

```
void UGraphElement::SetUniqueIndex(FGraphUniqueIndex InUniqueIndex)
```

Выполняет присваивание UniqueIndex из InUniqueIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в UniqueIndex значение InUniqueIndex
```

<a id="sym-246722"></a>

## UGraphElement::GetUniqueIndex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphElement.h, строка 35 · function

```
FGraphUniqueIndex UGraphElement::GetUniqueIndex() const
```

AST · строки 35–35

```
35 Возвращает UniqueIndex
```

<a id="sym-246723"></a>

## UGraphElement::SetParentGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphElement.h, строка 37 · prototype

```
UE_API void UGraphElement::SetParentGraph(TObjectPtr<UGraph> InGraph)
```

[Разбор связанной реализации](symbols-0247.md#sym-246594)

<a id="sym-246724"></a>

## UGraphElement::GetGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphElement.h, строка 38 · prototype

```
UE_API TObjectPtr<UGraph> UGraphElement::GetGraph() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246595)

<a id="sym-246725"></a>

## UGraphElement::OnCreate

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphElement.h, строка 41 · function

```
void UGraphElement::OnCreate()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-246726"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameplayGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-246727"></a>

## FGraphUniqueIndex::FGraphUniqueIndex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 22 · function

```
FGraphUniqueIndex::FGraphUniqueIndex(bool InIsTemp=false)
```

AST · строки 22–25

```
23 Инициализирует — : UniqueIndex(FGuid()) , bIsTemporary(InIsTemp)
25 Пустое тело функции.
```

<a id="sym-246728"></a>

## FGraphUniqueIndex::FGraphUniqueIndex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 27 · function

```
FGraphUniqueIndex::FGraphUniqueIndex(FGuid InUniqueIndex,bool InIsTemp=false)
```

AST · строки 27–30

```
28 Инициализирует — : UniqueIndex(InUniqueIndex) , bIsTemporary(InIsTemp)
30 Пустое тело функции.
```

<a id="sym-246729"></a>

## FGraphUniqueIndex::IsValid

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 33 · function

```
bool FGraphUniqueIndex::IsValid() const
```

Возвращает результат UniqueIndex.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает UniqueIndex.IsValid()
```

<a id="sym-246730"></a>

## FGraphUniqueIndex::IsTemporary

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 38 · function

```
bool FGraphUniqueIndex::IsTemporary() const
```

AST · строки 38–41

```
40 Возвращает bIsTemporary
```

<a id="sym-246731"></a>

## FGraphUniqueIndex::SetTemporary

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 43 · function

```
void FGraphUniqueIndex::SetTemporary(bool InTemp)
```

Выполняет присваивание bIsTemporary из InTemp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в bIsTemporary значение InTemp
```

<a id="sym-246732"></a>

## FGraphUniqueIndex::NextUniqueIndex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 48 · function

```
FGraphUniqueIndex FGraphUniqueIndex::NextUniqueIndex() const
```

AST · строки 48–51

```
50 Возвращает FGraphUniqueIndex(FGuid::NewGuid(),bIsTemporary)
```

<a id="sym-246733"></a>

## FGraphUniqueIndex::CreateUniqueIndex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 53 · function

```
FGraphUniqueIndex FGraphUniqueIndex::CreateUniqueIndex(bool InIsTemp=false)
```

AST · строки 53–56

```
55 Возвращает FGraphUniqueIndex(FGuid::NewGuid(), InIsTemp)
```

<a id="sym-246734"></a>

## FGraphUniqueIndex::operator ==

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 58 · function

```
bool FGraphUniqueIndex::operator ==(const FGraphUniqueIndex & Other) const
```

Результат определяет оператор == для левого операнда UniqueIndex и правого операнда Other.UniqueIndex.

AST · строки 58–61

```
60 Возвращает UniqueIndex == Other.UniqueIndex
```

<a id="sym-246735"></a>

## FGraphUniqueIndex::operator !=

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 63 · function

```
bool FGraphUniqueIndex::operator !=(const FGraphUniqueIndex & Other) const
```

Результат определяет оператор != для левого операнда UniqueIndex и правого операнда Other.UniqueIndex.

AST · строки 63–66

```
65 Возвращает UniqueIndex != Other.UniqueIndex
```

<a id="sym-246736"></a>

## FGraphUniqueIndex::operator <

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 68 · function

```
bool FGraphUniqueIndex::operator <(const FGraphUniqueIndex & Other) const
```

Результат определяет оператор < для левого операнда UniqueIndex и правого операнда Other.UniqueIndex.

AST · строки 68–71

```
70 Возвращает UniqueIndex < Other.UniqueIndex
```

<a id="sym-246737"></a>

## GetTypeHash

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 73 · function

```
uint32 GetTypeHash(const FGraphUniqueIndex & InUniqueIndex)
```

AST · строки 73–76

```
75 Возвращает uint32(CityHash64((char*)&InUniqueIndex.UniqueIndex, sizeof(FGuid)))
```

<a id="sym-246738"></a>

## FGraphUniqueIndex::ToString

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 78 · function

```
FString FGraphUniqueIndex::ToString() const
```

Возвращает результат UniqueIndex.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает UniqueIndex.ToString()
```

<a id="sym-246739"></a>

## FGraphHandle::FGraphHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 106 · prototype

```
FGraphHandle::FGraphHandle()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246740"></a>

## FGraphHandle::FGraphHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 107 · prototype

```
UE_API FGraphHandle::FGraphHandle(FGraphUniqueIndex InUniqueIndex,UGraph * InGraph)
```

[Разбор связанной реализации](symbols-0247.md#sym-246597)

<a id="sym-246741"></a>

## FGraphHandle::~FGraphHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 108 · prototype

```
FGraphHandle::~FGraphHandle()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246742"></a>

## FGraphHandle::Clear

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 110 · prototype

```
UE_API void FGraphHandle::Clear()
```

[Разбор связанной реализации](symbols-0247.md#sym-246598)

<a id="sym-246743"></a>

## FGraphHandle::IsValid

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 113 · prototype

```
bool FGraphHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246759)

Комментарий исходника

```
Whether or not this handle has been initialized.
```

<a id="sym-246744"></a>

## FGraphHandle::IsComplete

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 114 · prototype

```
bool FGraphHandle::IsComplete() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246760)

<a id="sym-246745"></a>

## FGraphHandle::HasElement

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 115 · function

```
bool FGraphHandle::HasElement() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–115

```
115 Возвращает false
```

<a id="sym-246746"></a>

## FGraphHandle::GetUniqueIndex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 117 · function

```
FGraphUniqueIndex FGraphHandle::GetUniqueIndex() const
```

AST · строки 117–117

```
117 Возвращает UniqueIndex
```

<a id="sym-246747"></a>

## FGraphHandle::GetGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 118 · function

```
UGraph * FGraphHandle::GetGraph() const
```

Возвращает результат WeakGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает WeakGraph.Get()
```

<a id="sym-246748"></a>

## FGraphHandle::operator ==

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 120 · prototype

```
bool FGraphHandle::operator ==(const FGraphHandle & Other) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246761)

<a id="sym-246749"></a>

## FGraphHandle::operator !=

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 121 · prototype

```
bool FGraphHandle::operator !=(const FGraphHandle & Other) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246762)

<a id="sym-246750"></a>

## FGraphHandle::operator <

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 122 · prototype

```
bool FGraphHandle::operator <(const FGraphHandle & Other) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246763)

<a id="sym-246751"></a>

## FGraphVertexHandle::FGraphVertexHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 142 · prototype

```
FGraphVertexHandle::FGraphVertexHandle()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246752"></a>

## FGraphVertexHandle::FGraphVertexHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 143 · function

```
FGraphVertexHandle::FGraphVertexHandle(FGraphUniqueIndex InUniqueIndex,UGraph * InGraph)
```

AST · строки 143–145

```
144 Инициализирует — : FGraphHandle(InUniqueIndex, InGraph)
145 Пустое тело функции.
```

<a id="sym-246753"></a>

## FGraphVertexHandle::GetVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 147 · prototype

```
UE_API UGraphVertex * FGraphVertexHandle::GetVertex() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246599)

<a id="sym-246754"></a>

## FGraphVertexHandle::HasElement

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 148 · prototype

```
UE_API bool FGraphVertexHandle::HasElement() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246600)

<a id="sym-246755"></a>

## FGraphIslandHandle::FGraphIslandHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 158 · prototype

```
FGraphIslandHandle::FGraphIslandHandle()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246756"></a>

## FGraphIslandHandle::FGraphIslandHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 159 · function

```
FGraphIslandHandle::FGraphIslandHandle(FGraphUniqueIndex InUniqueIndex,UGraph * InGraph)
```

AST · строки 159–161

```
160 Инициализирует — : FGraphHandle(InUniqueIndex, InGraph)
161 Пустое тело функции.
```

<a id="sym-246757"></a>

## FGraphIslandHandle::GetIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 163 · prototype

```
UE_API UGraphIsland * FGraphIslandHandle::GetIsland() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246601)

<a id="sym-246758"></a>

## FGraphIslandHandle::HasElement

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 164 · prototype

```
UE_API bool FGraphIslandHandle::HasElement() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246602)

<a id="sym-246759"></a>

## FGraphHandle::IsValid

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 169 · function

```
bool FGraphHandle::IsValid() const
```

Возвращает результат UniqueIndex.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает UniqueIndex.IsValid()
```

<a id="sym-246760"></a>

## FGraphHandle::IsComplete

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 174 · function

```
bool FGraphHandle::IsComplete() const
```

AST · строки 174–177

```
176 Возвращает IsValid() && HasElement()
```

<a id="sym-246761"></a>

## FGraphHandle::operator ==

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 179 · function

```
bool FGraphHandle::operator ==(const FGraphHandle & Other) const
```

Результат определяет оператор == для левого операнда UniqueIndex и правого операнда Other.UniqueIndex.

AST · строки 179–182

```
181 Возвращает UniqueIndex == Other.UniqueIndex
```

<a id="sym-246762"></a>

## FGraphHandle::operator !=

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 184 · function

```
bool FGraphHandle::operator !=(const FGraphHandle & Other) const
```

Результат определяет оператор != для левого операнда UniqueIndex и правого операнда Other.UniqueIndex.

AST · строки 184–187

```
186 Возвращает UniqueIndex != Other.UniqueIndex
```

<a id="sym-246763"></a>

## FGraphHandle::operator <

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 189 · function

```
bool FGraphHandle::operator <(const FGraphHandle & Other) const
```

Результат определяет оператор < для левого операнда UniqueIndex и правого операнда Other.UniqueIndex.

AST · строки 189–192

```
191 Возвращает UniqueIndex < Other.UniqueIndex
```

<a id="sym-246764"></a>

## GetTypeHash

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphHandle.h, строка 194 · function

```
uint32 GetTypeHash(const FGraphHandle & Handle)
```

Возвращает результат GetTypeHash с аргументами Handle.UniqueIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает GetTypeHash(Handle.UniqueIndex)
```

<a id="sym-246765"></a>

## TDerivedGraphDeltaAction::Accept

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 30 · function

```
void TDerivedGraphDeltaAction::Accept(TDeltaActionHandler & Visitor,typename TDeltaActionHandler::TSerializableGraph & OutGraph) const
```

AST · строки 30–33

```
32 Вызывает Visitor.Visit(*static_cast<const TDerived*>(this), OutGraph)
```

<a id="sym-246766"></a>

## TGraphDeltaActionHandler::TGraphDeltaActionHandler

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 48 · function

```
TGraphDeltaActionHandler::TGraphDeltaActionHandler()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-246767"></a>

## TGraphDeltaActionHandler::~TGraphDeltaActionHandler

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 52 · prototype

```
TGraphDeltaActionHandler::~TGraphDeltaActionHandler()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246768"></a>

## TGraphDeltaActionHandler::InitializeFromGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 54 · function

```
void TGraphDeltaActionHandler::InitializeFromGraph(const TSerializableGraph & InGraph)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-246769"></a>

## TGraphDeltaActionHandler::Flush

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 55 · function

```
void TGraphDeltaActionHandler::Flush(TSerializableGraph & OutGraph)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-246770"></a>

## TGraphDeltaActionHandler::Visit

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 59 · function

```
void TGraphDeltaActionHandler::Visit(const TAction & Action,TSerializableGraph & OutGraph)
```

AST · строки 59–62

```
61 Операция — static_assert(AlwaysFalse<TAction>::False, "Unimplemented Visit function.");
```

<a id="sym-246771"></a>

## TGraphIncrementalSerialization::~TGraphIncrementalSerialization

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 69 · prototype

```
TGraphIncrementalSerialization::~TGraphIncrementalSerialization()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246772"></a>

## TGraphIncrementalSerialization::TGraphIncrementalSerialization

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 71 · function

```
TGraphIncrementalSerialization::TGraphIncrementalSerialization(UGraph * InGraph)
```

AST · строки 71–83

```
72 Инициализирует — : Graph(InGraph)
74 Если (!ensure(InGraph))
76   Завершает вызов без значения
79 Объявляет — TSerializer Serializer;
80 Операция — Serializer << *InGraph
81 Записывает в SerializedGraphData значение Serializer.GetData()
82 Вызывает DeltaActionHandler.InitializeFromGraph(SerializedGraphData)
```

<a id="sym-246773"></a>

## TGraphIncrementalSerialization::GetLatestData

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 88 · function

```
const typename TDeltaActionHandler::TSerializableGraph & TGraphIncrementalSerialization::GetLatestData()
```

Границы Ctags · строки 88–92

```
90 Вызывает DeltaActionHandler.Flush(SerializedGraphData)
91 Возвращает SerializedGraphData
```

<a id="sym-246774"></a>

## TGraphIncrementalSerialization::AddDeltaAction

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 96 · function

```
void TGraphIncrementalSerialization::AddDeltaAction(TParams...Params)
```

AST · строки 96–100

```
98 Объявляет — TDeltaAction DeltaAction{Params...};
99 Вызывает DeltaAction.Accept(DeltaActionHandler, SerializedGraphData)
```

<a id="sym-246775"></a>

## TGraphIncrementalSerialization::GetGraph

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIncrementalSerialization.h, строка 102 · function

```
UGraph * TGraphIncrementalSerialization::GetGraph() const
```

Возвращает результат Graph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Graph.Get()
```

<a id="sym-246776"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 25 · prototype

```
ENUM_CLASS_FLAGS(EGraphIslandOperations)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-246777"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 45 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGraphIslandConnectedComponentsChanged,const FGraphIslandHandle &,EGraphIslandConnectivityChange)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphIslandConnectedComponentsChanged,const FGraphIslandHandle &,EGraphIslandConnectivityChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-246778"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 48 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGraphIslandDestroyed,const FGraphIslandHandle &)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphIslandDestroyed,const FGraphIslandHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-246779"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 51 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGraphIslandVertexAdded,const FGraphIslandHandle &,const FGraphVertexHandle &)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphIslandVertexAdded,const FGraphIslandHandle &,const FGraphVertexHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-246780"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 54 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGraphIslandVertexRemoved,const FGraphIslandHandle &,const FGraphVertexHandle &)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphIslandVertexRemoved,const FGraphIslandHandle &,const FGraphVertexHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-246781"></a>

## UGraphIsland::UGraphIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 61 · prototype

```
UE_API UGraphIsland::UGraphIsland()
```

[Разбор связанной реализации](symbols-0247.md#sym-246603)

<a id="sym-246782"></a>

## UGraphIsland::Handle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 63 · function

```
FGraphIslandHandle UGraphIsland::Handle() const
```

AST · строки 63–66

```
65 Возвращает FGraphIslandHandle{ GetUniqueIndex(), GetGraph() }
```

<a id="sym-246783"></a>

## UGraphIsland::IsEmpty

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 68 · function

```
bool UGraphIsland::IsEmpty() const
```

Возвращает результат Vertices.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает Vertices.IsEmpty()
```

<a id="sym-246784"></a>

## UGraphIsland::GetVertices

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 69 · function

```
const TSet<FGraphVertexHandle> & UGraphIsland::GetVertices() const
```

Границы Ctags · строки 69–69

```
69 Возвращает Vertices
```

<a id="sym-246785"></a>

## UGraphIsland::Num

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 70 · function

```
int32 UGraphIsland::Num() const
```

Возвращает результат Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает Vertices.Num()
```

<a id="sym-246786"></a>

## UGraphIsland::IsOperationAllowed

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 72 · function

```
bool UGraphIsland::IsOperationAllowed(EGraphIslandOperations Op) const
```

Возвращает результат EnumHasAnyFlags с аргументами AllowedOperations, Op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает EnumHasAnyFlags(AllowedOperations, Op)
```

<a id="sym-246787"></a>

## UGraphIsland::SetOperationAllowed

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 73 · prototype

```
UE_API void UGraphIsland::SetOperationAllowed(EGraphIslandOperations Op,bool bAllowed)
```

[Разбор связанной реализации](symbols-0247.md#sym-246612)

<a id="sym-246788"></a>

## UGraphIsland::ForEachVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 76 · function

```
void UGraphIsland::ForEachVertex(TLambda && Lambda)
```

AST · строки 76–82

```
78 Перебор — for (const FGraphVertexHandle& Vh : Vertices)
80   Вызывает Lambda(Vh)
```

<a id="sym-246789"></a>

## UGraphIsland::AddVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 85 · prototype

```
UE_API void UGraphIsland::AddVertex(const FGraphVertexHandle & Node)
```

[Разбор связанной реализации](symbols-0247.md#sym-246605)

Комментарий исходника

```
Adds a single node into this island.
```

<a id="sym-246790"></a>

## UGraphIsland::RemoveVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 88 · prototype

```
UE_API void UGraphIsland::RemoveVertex(const FGraphVertexHandle & Node)
```

[Разбор связанной реализации](symbols-0247.md#sym-246606)

Комментарий исходника

```
Removes a node from the island.
```

<a id="sym-246791"></a>

## UGraphIsland::ChangeVertexHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 91 · prototype

```
UE_API void UGraphIsland::ChangeVertexHandle(const FGraphVertexHandle & OldVertexHandle,const FGraphVertexHandle & NewVertexHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246607)

Комментарий исходника

```
Changes a node handle. The vertex must exist.
```

<a id="sym-246792"></a>

## UGraphIsland::HandleOnVertexAdded

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 101 · prototype

```
UE_API void UGraphIsland::HandleOnVertexAdded(const FGraphVertexHandle & Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246608)

<a id="sym-246793"></a>

## UGraphIsland::HandleOnVertexRemoved

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 102 · prototype

```
UE_API void UGraphIsland::HandleOnVertexRemoved(const FGraphVertexHandle & Handle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246609)

<a id="sym-246794"></a>

## UGraphIsland::HandleOnDestroyed

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 103 · prototype

```
UE_API void UGraphIsland::HandleOnDestroyed()
```

[Разбор связанной реализации](symbols-0247.md#sym-246610)

<a id="sym-246795"></a>

## UGraphIsland::HandleOnConnectivityChanged

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 104 · prototype

```
UE_API void UGraphIsland::HandleOnConnectivityChanged(EGraphIslandConnectivityChange Change)
```

[Разбор связанной реализации](symbols-0247.md#sym-246611)

<a id="sym-246796"></a>

## UGraphIsland::Destroy

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphIsland.h, строка 107 · prototype

```
UE_API void UGraphIsland::Destroy()
```

[Разбор связанной реализации](symbols-0247.md#sym-246604)

Комментарий исходника

```
Called when removing the island from the graph.
```

<a id="sym-246797"></a>

## IGraphSerialization::~IGraphSerialization

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 17 · prototype

```
IGraphSerialization::~IGraphSerialization()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246798"></a>

## IGraphSerialization::Initialize

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 19 · prototype

```
void IGraphSerialization::Initialize(int32 NumVertices,int32 NumEdges,int32 NumIslands)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246799"></a>

## IGraphSerialization::WriteGraphProperties

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 20 · prototype

```
void IGraphSerialization::WriteGraphProperties(const FGraphProperties & Properties)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246800"></a>

## IGraphSerialization::WriteGraphVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 21 · prototype

```
void IGraphSerialization::WriteGraphVertex(const FGraphVertexHandle & VertexHandle,const UGraphVertex * Vertex)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246801"></a>

## IGraphSerialization::WriteGraphEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 22 · prototype

```
void IGraphSerialization::WriteGraphEdge(const FGraphVertexHandle & VertexHandleA,const FGraphVertexHandle & VertexHandleB)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246802"></a>

## IGraphSerialization::WriteGraphIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 23 · prototype

```
void IGraphSerialization::WriteGraphIsland(const FGraphIslandHandle & IslandHandle,const UGraphIsland * Island)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246803"></a>

## IGraphSerialization::Reset

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 24 · prototype

```
void IGraphSerialization::Reset()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246804"></a>

## IGraphDeserialization::~IGraphDeserialization

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 30 · prototype

```
IGraphDeserialization::~IGraphDeserialization()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-246805"></a>

## IGraphDeserialization::GetProperties

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 32 · prototype

```
const FGraphProperties & IGraphDeserialization::GetProperties() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246806"></a>

## IGraphDeserialization::NumVertices

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 33 · prototype

```
int32 IGraphDeserialization::NumVertices() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246807"></a>

## IGraphDeserialization::ForEveryVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 34 · prototype

```
void IGraphDeserialization::ForEveryVertex(const TFunction<FGraphVertexHandle (const FGraphVertexHandle &)> & Lambda) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246808"></a>

## IGraphDeserialization::NumEdges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 36 · prototype

```
int32 IGraphDeserialization::NumEdges() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246809"></a>

## IGraphDeserialization::ForEveryEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 37 · prototype

```
void IGraphDeserialization::ForEveryEdge(const TFunction<bool (const FEdgeSpecifier &)> & Lambda) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246810"></a>

## IGraphDeserialization::NumIslands

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 44 · prototype

```
int32 IGraphDeserialization::NumIslands() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246811"></a>

## IGraphDeserialization::ForEveryIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphSerialization.h, строка 45 · prototype

```
void IGraphDeserialization::ForEveryIsland(const TFunction<FGraphIslandHandle (const FGraphIslandHandle &,const FIslandConstructionData &)> & Lambda) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-246812"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnGraphVertexRemoved,const FGraphVertexHandle &)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphVertexRemoved,const FGraphVertexHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-246813"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGraphVertexParentIslandSet,const FGraphVertexHandle &,const FGraphIslandHandle &)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGraphVertexParentIslandSet,const FGraphVertexHandle &,const FGraphIslandHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-246814"></a>

## UGraphVertex::UGraphVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 19 · prototype

```
UE_API UGraphVertex::UGraphVertex()
```

[Разбор связанной реализации](symbols-0247.md#sym-246613)

<a id="sym-246815"></a>

## UGraphVertex::Handle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 21 · function

```
FGraphVertexHandle UGraphVertex::Handle() const
```

AST · строки 21–24

```
23 Возвращает FGraphVertexHandle{ GetUniqueIndex(), GetGraph()}
```

<a id="sym-246816"></a>

## UGraphVertex::HasEdgeTo

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 26 · prototype

```
UE_API bool UGraphVertex::HasEdgeTo(const FGraphVertexHandle & Other) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246614)

<a id="sym-246817"></a>

## UGraphVertex::NumEdges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 27 · function

```
int32 UGraphVertex::NumEdges() const
```

Возвращает результат Edges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает Edges.Num()
```

<a id="sym-246818"></a>

## UGraphVertex::GetParentIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 29 · function

```
const FGraphIslandHandle & UGraphVertex::GetParentIsland() const
```

Границы Ctags · строки 29–29

```
29 Возвращает ParentIsland
```

<a id="sym-246819"></a>

## UGraphVertex::ForEachAdjacentVertex

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 32 · function

```
void UGraphVertex::ForEachAdjacentVertex(TLambda && Lambda)
```

AST · строки 32–38

```
34 Перебор — for (const FGraphVertexHandle& Vertex : Edges)
36   Вызывает Lambda(Vertex)
```

<a id="sym-246820"></a>

## UGraphVertex::GetEdges

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 40 · function

```
const TSet<FGraphVertexHandle> & UGraphVertex::GetEdges() const
```

Границы Ctags · строки 40–40

```
40 Возвращает Edges
```

<a id="sym-246821"></a>

## UGraphVertex::ChangeEdgeVertexHandle

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 43 · prototype

```
UE_API void UGraphVertex::ChangeEdgeVertexHandle(const FGraphVertexHandle & OldVertexHandle,const FGraphVertexHandle & NewVertexHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246617)

Комментарий исходника

```
Changes an edge vertex handle. The vertex must exist.
```

<a id="sym-246822"></a>

## UGraphVertex::AddEdgeTo

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 52 · prototype

```
UE_API void UGraphVertex::AddEdgeTo(const FGraphVertexHandle & Node)
```

[Разбор связанной реализации](symbols-0247.md#sym-246615)

<a id="sym-246823"></a>

## UGraphVertex::RemoveEdge

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 53 · prototype

```
UE_API void UGraphVertex::RemoveEdge(const FGraphVertexHandle & AdjacentVertexHandle)
```

[Разбор связанной реализации](symbols-0247.md#sym-246616)

<a id="sym-246824"></a>

## UGraphVertex::SetParentIsland

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 54 · prototype

```
UE_API void UGraphVertex::SetParentIsland(const FGraphIslandHandle & Island)
```

[Разбор связанной реализации](symbols-0247.md#sym-246619)

<a id="sym-246825"></a>

## UGraphVertex::HandleOnVertexRemoved

Plugins/Experimental/GameplayGraph/Source/GameplayGraph/Public/Graph/GraphVertex.h, строка 56 · prototype

```
UE_API void UGraphVertex::HandleOnVertexRemoved()
```

[Разбор связанной реализации](symbols-0247.md#sym-246618)

<a id="sym-246826"></a>

## UAbilityTask_PerformTargeting::Activate

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/AbilityTasks/AbilityTask_PerformTargeting.cpp, строка 8 · function

```
void UAbilityTask_PerformTargeting::Activate()
```

AST · строки 8–53

```
10 Если (AActor* SourceActor = GetAvatarActor())
12   Если (UTargetingSubsystem* TargetingSubsystem = UTargetingSubsystem::Get(SourceActor->GetWorld()))
14     Объявляет — FTargetingSourceContext SourceContext;
15     Записывает в SourceContext.SourceActor значение SourceActor
17     Объявляет — FTargetingRequestHandle TargetingHandle = UTargetingSubsystem::MakeTargetRequestHandle(TargetingPreset, SourceContext);
19     Вызывает SetupInitialTargetsForRequest(TargetingHandle)
21     Объявляет — FTargetingRequestDelegate Delegate = FTargetingRequestDelegate::CreateWeakLambda(this, [this](FTargetingRequestHandle TargetingHandle) { OnTargetReady.Broadcast(TargetingHandle); });
26     Если (bPerformAsync)
28       Вызывает TARGETING_LOG(Verbose, TEXT("Starting async targeting ability task"))
30       Объявляет — FTargetingAsyncTaskData& AsyncTaskData = FTargetingAsyncTaskData::FindOrAdd(TargetingHandle);
31       Записывает в AsyncTaskData.bReleaseOnCompletion значение true
33       Вызывает TargetingSubsystem->StartAsyncTargetingRequestWithHandle(TargetingHandle, Delegate)
35     Иначе
37       Вызывает TARGETING_LOG(Verbose, TEXT("Starting immediate targeting ability task"))
39       Объявляет — FTargetingImmediateTaskData& ImmeidateTaskData = FTargetingImmediateTaskData::FindOrAdd(TargetingHandle);
40       Записывает в ImmeidateTaskData.bReleaseOnCompletion значение true
42       Вызывает TargetingSubsystem->ExecuteTargetingRequestWithHandle(TargetingHandle, Delegate)
44       Вызывает EndTask()
48 Иначе
50   Вызывает TARGETING_LOG(Error, TEXT("%s called with an invalid source actor!"), ANSI_TO_TCHAR(__FUNCTION__))
51   Вызывает EndTask()
```

<a id="sym-246827"></a>

## UAbilityTask_PerformTargeting::Activate::__anon4c943ca30102

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/AbilityTasks/AbilityTask_PerformTargeting.cpp, строка 22 · function

```
UAbilityTask_PerformTargeting::Activate::__anon4c943ca30102(FTargetingRequestHandle TargetingHandle)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [this]
23 Вызывает OnTargetReady.Broadcast(TargetingHandle)
```

<a id="sym-246828"></a>

## UAbilityTask_PerformTargeting::PerformTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/AbilityTasks/AbilityTask_PerformTargeting.cpp, строка 55 · function

```
UAbilityTask_PerformTargeting * UAbilityTask_PerformTargeting::PerformTargetingRequest(UGameplayAbility * OwningAbility,UTargetingPreset * InTargetingPreset,bool bAllowAsync)
```

AST · строки 55–67

```
57 Если (!InTargetingPreset)
59   Возвращает nullptr
62 Объявляет — UAbilityTask_PerformTargeting* Task = NewAbilityTask<UAbilityTask_PerformTargeting>(OwningAbility);
63 Записывает в Task->TargetingPreset значение InTargetingPreset
64 Записывает в Task->bPerformAsync значение bAllowAsync
66 Возвращает Task
```

<a id="sym-246829"></a>

## UAbilityTask_PerformTargeting::PerformFilteringRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/AbilityTasks/AbilityTask_PerformTargeting.cpp, строка 69 · function

```
UAbilityTask_PerformTargeting * UAbilityTask_PerformTargeting::PerformFilteringRequest(UGameplayAbility * OwningAbility,UTargetingPreset * InTargetingPreset,const TArray<AActor * > InTargets,bool bAllowAsync)
```

AST · строки 69–82

```
71 Если (!InTargetingPreset)
73   Возвращает nullptr
76 Объявляет — UAbilityTask_PerformTargeting* Task = NewAbilityTask<UAbilityTask_PerformTargeting>(OwningAbility);
77 Записывает в Task->TargetingPreset значение InTargetingPreset
78 Записывает в Task->InitialTargets значение InTargets
79 Записывает в Task->bPerformAsync значение bAllowAsync
81 Возвращает Task
```

<a id="sym-246830"></a>

## UAbilityTask_PerformTargeting::SetupInitialTargetsForRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/AbilityTasks/AbilityTask_PerformTargeting.cpp, строка 84 · function

```
void UAbilityTask_PerformTargeting::SetupInitialTargetsForRequest(FTargetingRequestHandle RequestHandle) const
```

AST · строки 84–110

```
86 Если (RequestHandle.IsValid() && InitialTargets.Num() > 0)
88   Объявляет — FTargetingDefaultResultsSet& TargetingResults = FTargetingDefaultResultsSet::FindOrAdd(RequestHandle);
89   Перебор — for (AActor* Target : InitialTargets)
91     Если (!Target)
93       Переходит к следующей итерации — continue;
96     Объявляет — bool bAddResult = !TargetingResults.TargetResults.ContainsByPredicate([Target](const FTargetingDefaultResultData& Data) -> bool { return (Data.HitResult.GetActor() == Target); });
101     Если (bAddResult)
103       Объявляет — FTargetingDefaultResultData* ResultData = new(TargetingResults.TargetResults) FTargetingDefaultResultData();
104       Записывает в ResultData->HitResult.HitObjectHandle значение FActorInstanceHandle(Target)
105       Записывает в ResultData->HitResult.Location значение Target->GetActorLocation()
```

<a id="sym-246831"></a>

## UAbilityTask_PerformTargeting::SetupInitialTargetsForRequest::__anon4c943ca30202

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/AbilityTasks/AbilityTask_PerformTargeting.cpp, строка 97 · function

```
bool UAbilityTask_PerformTargeting::SetupInitialTargetsForRequest::__anon4c943ca30202(const FTargetingDefaultResultData& Data)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [Target]
98 Возвращает (Data.HitResult.GetActor() == Target)
```

<a id="sym-246832"></a>

## UAsyncAction_PerformTargeting::UAsyncAction_PerformTargeting

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Async/AsyncAction_PerformTargeting.cpp, строка 16 · function

```
UAsyncAction_PerformTargeting::UAsyncAction_PerformTargeting(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bUseAsyncTargeting значение false
```

<a id="sym-246833"></a>

## UAsyncAction_PerformTargeting::PerformTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Async/AsyncAction_PerformTargeting.cpp, строка 22 · function

```
UAsyncAction_PerformTargeting * UAsyncAction_PerformTargeting::PerformTargetingRequest(AActor * SourceActor,UTargetingPreset * TargetingPreset,bool bUseAsyncTargeting)
```

AST · строки 22–42

```
24 Если (!TargetingPreset)
26   Возвращает nullptr
29 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(SourceActor, EGetWorldErrorMode::LogAndReturnNull);
30 Если (!World)
32   Возвращает nullptr
35 Объявляет — UAsyncAction_PerformTargeting* Action = NewObject<UAsyncAction_PerformTargeting>();
36 Записывает в Action->TargetingPreset значение TargetingPreset
37 Записывает в Action->WeakSourceActor значение SourceActor
38 Записывает в Action->bUseAsyncTargeting значение bUseAsyncTargeting
39 Вызывает Action->RegisterWithGameInstance(World)
41 Возвращает Action
```

<a id="sym-246834"></a>

## UAsyncAction_PerformTargeting::PerformFilteringRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Async/AsyncAction_PerformTargeting.cpp, строка 44 · function

```
UAsyncAction_PerformTargeting * UAsyncAction_PerformTargeting::PerformFilteringRequest(AActor * SourceActor,UTargetingPreset * TargetingPreset,bool bUseAsyncTargeting,const TArray<AActor * > InTargets)
```

AST · строки 44–65

```
46 Если (!TargetingPreset)
48   Возвращает nullptr
51 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(SourceActor, EGetWorldErrorMode::LogAndReturnNull);
52 Если (!World)
54   Возвращает nullptr
57 Объявляет — UAsyncAction_PerformTargeting* Action = NewObject<UAsyncAction_PerformTargeting>();
58 Записывает в Action->TargetingPreset значение TargetingPreset
59 Записывает в Action->WeakSourceActor значение SourceActor
60 Записывает в Action->bUseAsyncTargeting значение bUseAsyncTargeting
61 Записывает в Action->InitialTargets значение InTargets
62 Вызывает Action->RegisterWithGameInstance(World)
64 Возвращает Action
```

<a id="sym-246835"></a>

## UAsyncAction_PerformTargeting::Activate

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Async/AsyncAction_PerformTargeting.cpp, строка 67 · function

```
void UAsyncAction_PerformTargeting::Activate()
```

AST · строки 67–114

```
69 Если (AActor* SourceActor = WeakSourceActor.Get())
71   Если (UTargetingSubsystem* TargetingSubsystem = UTargetingSubsystem::Get(SourceActor->GetWorld()))
73     Объявляет — FTargetingSourceContext SourceContext;
74     Записывает в SourceContext.SourceActor значение SourceActor
76     Вызывает TARGETING_LOG(Verbose, TEXT("Source Actor: %s"), *GetNameSafe(SourceContext.SourceActor))
78     Записывает в TargetingHandle значение UTargetingSubsystem::MakeTargetRequestHandle(TargetingPreset, SourceContext)
80     Вызывает SetupInitialTargetsForRequest()
82     Объявляет — FTargetingRequestDelegate Delegate = FTargetingRequestDelegate::CreateWeakLambda(this, [this](FTargetingRequestHandle InTargetingHandle) { TARGETING_LOG(Verbose, TEXT("Entering request lambda")); Targeted.Broadcast(InTargetingHandle); SetReadyToDestroy(); });
90     Если (bUseAsyncTargeting)
92       Вызывает TARGETING_LOG(Verbose, TEXT("Starting async targeting"))
94       Объявляет — FTargetingAsyncTaskData& AsyncTaskData = FTargetingAsyncTaskData::FindOrAdd(TargetingHandle);
95       Записывает в AsyncTaskData.bReleaseOnCompletion значение true
97       Вызывает TargetingSubsystem->StartAsyncTargetingRequestWithHandle(TargetingHandle, Delegate)
99     Иначе
101       Вызывает TARGETING_LOG(Verbose, TEXT("Starting immediate targeting"))
103       Объявляет — FTargetingImmediateTaskData& ImmediateTaskData = FTargetingImmediateTaskData::FindOrAdd(TargetingHandle);
104       Записывает в ImmediateTaskData.bReleaseOnCompletion значение true
106       Вызывает TargetingSubsystem->ExecuteTargetingRequestWithHandle(TargetingHandle, Delegate)
110 Иначе
112   Вызывает SetReadyToDestroy()
```

<a id="sym-246836"></a>

## UAsyncAction_PerformTargeting::Activate::__anon064e02680102

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Async/AsyncAction_PerformTargeting.cpp, строка 83 · function

```
UAsyncAction_PerformTargeting::Activate::__anon064e02680102(FTargetingRequestHandle InTargetingHandle)
```

Лямбда AST · строки 83–88

```
82 Захват лямбды — [this]
84 Вызывает TARGETING_LOG(Verbose, TEXT("Entering request lambda"))
86 Вызывает Targeted.Broadcast(InTargetingHandle)
87 Вызывает SetReadyToDestroy()
```

<a id="sym-246837"></a>

## UAsyncAction_PerformTargeting::SetupInitialTargetsForRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Async/AsyncAction_PerformTargeting.cpp, строка 116 · function

```
void UAsyncAction_PerformTargeting::SetupInitialTargetsForRequest() const
```

AST · строки 116–142

```
118 Если (TargetingHandle.IsValid() && InitialTargets.Num() > 0)
120   Объявляет — FTargetingDefaultResultsSet& TargetingResults = FTargetingDefaultResultsSet::FindOrAdd(TargetingHandle);
121   Перебор — for (AActor* Target : InitialTargets)
123     Если (!Target)
125       Переходит к следующей итерации — continue;
128     Объявляет — bool bAddResult = !TargetingResults.TargetResults.ContainsByPredicate([Target](const FTargetingDefaultResultData& Data) -> bool { return (Data.HitResult.GetActor() == Target); });
133     Если (bAddResult)
135       Объявляет — FTargetingDefaultResultData* ResultData = new(TargetingResults.TargetResults) FTargetingDefaultResultData();
136       Записывает в ResultData->HitResult.HitObjectHandle значение FActorInstanceHandle(Target)
137       Записывает в ResultData->HitResult.Location значение Target->GetActorLocation()
```

<a id="sym-246838"></a>

## UAsyncAction_PerformTargeting::SetupInitialTargetsForRequest::__anon064e02680202

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Async/AsyncAction_PerformTargeting.cpp, строка 129 · function

```
bool UAsyncAction_PerformTargeting::SetupInitialTargetsForRequest::__anon064e02680202(const FTargetingDefaultResultData& Data)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [Target]
130 Возвращает (Data.HitResult.GetActor() == Target)
```

<a id="sym-246839"></a>

## UTargetingPreset::UTargetingPreset

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingPreset.cpp, строка 7 · function

```
UTargetingPreset::UTargetingPreset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-246840"></a>

## UTargetingSubsystem::UTargetingSubsystem

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 81 · function

```
UTargetingSubsystem::UTargetingSubsystem()
```

AST · строки 81–84

```
82 Инициализирует — : UGameInstanceSubsystem()
83 Пустое тело функции.
```

<a id="sym-246841"></a>

## UTargetingSubsystem::Get

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 87 · function

```
UTargetingSubsystem * UTargetingSubsystem::Get(const UWorld * World)
```

AST · строки 87–95

```
89 Если (World)
91   Возвращает UGameInstance::GetSubsystem<UTargetingSubsystem>(World->GetGameInstance())
94 Возвращает nullptr
```

<a id="sym-246842"></a>

## UTargetingSubsystem::GetTargetingSubsystem

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 98 · function

```
UTargetingSubsystem * UTargetingSubsystem::GetTargetingSubsystem(const UObject * WorldContextObject)
```

AST · строки 98–106

```
100 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
102   Возвращает UTargetingSubsystem::Get(World)
105 Возвращает nullptr
```

<a id="sym-246843"></a>

## UTargetingSubsystem::AddReferencedObjects

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 108 · function

```
void UTargetingSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 108–138

```
110 Вызывает Super::AddReferencedObjects(InThis, Collector)
112 Объявляет — UTargetingSubsystem* TypedThis = Cast<UTargetingSubsystem>(InThis);
113 Вызывает check(TypedThis)
116 Перебор — for (FTargetingRequestHandle& CurHandle : TypedThis->AsyncTargetingRequests)
118   Если (FTargetingSourceContext* FoundSource = FTargetingSourceContext::Find(CurHandle))
120     Вызывает Collector.AddReferencedObject(FoundSource->InstigatorActor)
121     Вызывает Collector.AddReferencedObject(FoundSource->SourceActor)
122     Вызывает Collector.AddReferencedObject(FoundSource->SourceObject)
125   Если (FTargetingTaskSet** FoundTaskSetPtr = const_cast<FTargetingTaskSet**>(FTargetingTaskSet::Find(CurHandle)))
127     Если (FTargetingTaskSet* FoundTaskSet = (*FoundTaskSetPtr))
129       Вызывает Collector.AddReferencedObjects<UTargetingTask>(FoundTaskSet->Tasks)
133   Если (FCollisionQueryTaskData* FoundOverride = UE::TargetingSystem::TTargetingDataStore<FCollisionQueryTaskData>::Find(CurHandle))
135     Вызывает FoundOverride->AddStructReferencedObjects(Collector)
```

<a id="sym-246844"></a>

## UTargetingSubsystem::Initialize

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 140 · function

```
void UTargetingSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление FCoreUObjectDelegates::PreLoadMap.AddUObject с аргументами this, &UTargetingSubsystem::HandlePreLoadMap. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает FCoreUObjectDelegates::PreLoadMap.AddUObject(this, &UTargetingSubsystem::HandlePreLoadMap)
```

<a id="sym-246845"></a>

## UTargetingSubsystem::Deinitialize

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 145 · function

```
void UTargetingSubsystem::Deinitialize()
```

AST · строки 145–152

```
147 Вызывает ClearAsyncRequests()
148 Вызывает FCoreUObjectDelegates::PreLoadMap.RemoveAll(this)
151 Вызывает SetTickableTickType(ETickableTickType::Never)
```

<a id="sym-246846"></a>

## UTargetingSubsystem::Exec_Runtime

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 154 · function

```
bool UTargetingSubsystem::Exec_Runtime(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 154–184

```
156 Если (IsTemplate())
158   Возвращает false
161 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
162   Если (FParse::Command(&Cmd, TEXT("ts.debug.ClearTrackedTargetRequests")))
164     Записывает в CurrentImmediateRequestIndex значение 0
165     Перебор — for (FTargetingRequestHandle Handle : DebugTrackedImmediateTargetRequests)
167       Вызывает ReleaseTargetRequestHandle(Handle)
170     Вызывает DebugTrackedImmediateTargetRequests.Empty()
172     Перебор — for (FTargetingRequestHandle Handle : DebugTrackedAsyncTargetRequests)
174       Вызывает ReleaseTargetRequestHandle(Handle)
177     Вызывает DebugTrackedAsyncTargetRequests.Empty()
179     Возвращает true
183 Возвращает false
```

<a id="sym-246847"></a>

## UTargetingSubsystem::Tick

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 186 · function

```
void UTargetingSubsystem::Tick(float DeltaTime)
```

AST с фрагментами · строки 186–276

```
188 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(TargetingSystem)
189 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UTargetingSubsystem::Tick"), STAT_TargetingSystem_Tick, STATGROUP_TargetingSystem)
194 Объявляет — const int32 NumRequests = AsyncTargetingRequests.Num();
196 Записывает в bTickingAsycnRequests значение true
197 Вызывает TARGETING_LOG(Verbose, TEXT("UTargetingSubsystem::Tick - Starting to Process %d requests"), NumRequests)
199 Объявляет — float TimeLeft = TargetingSystemCVars::MaxAsyncTickTime;
200 Цикл — for (int32 RequestIterator = 0; RequestIterator < NumRequests; ++RequestIterator)
202   Объявляет — const double StepStartTime = FPlatformTime::Seconds();
204   Объявляет — FTargetingRequestHandle& TargetingHandle = AsyncTargetingRequests[RequestIterator];
205   Вызывает TARGETING_LOG(Verbose, TEXT("UTargetingSubsystem::Tick - Started Processing Async Request [%d] with Handle [%d]"), RequestIterator, TargetingHandle.Handle)
207   Вызывает ProcessTargetingRequestTasks(TargetingHandle, TimeLeft)
209   Если (TargetingSystemCVars::bUseAsyncTargetingTimeSlicing)
211     Объявляет — const double StepDuration = (FPlatformTime::Seconds() - StepStartTime);
212     Вызывает TARGETING_LOG(VeryVerbose, TEXT("UTargetingSubsystem::Tick - Finished Processing Async Request [%d] in [%f] seconds."), RequestIterator, StepDuration)
214     Обновляет TimeLeft операцией -= с StepDuration
215     Если (TimeLeft <= 0.0f)
217       Вызывает TARGETING_LOG(VeryVerbose, TEXT("UTargetingSubsystem::Tick - Over alloted time, skipping remaining targeting requets this frame."))
218       Выходит из ближайшего цикла или switch — break;
223 Записывает в bTickingAsycnRequests значение false
224 Вызывает OnFinishedTickingAsyncRequests()
228 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UTargetingSubsystem::Tick_HandleCleanup"), STAT_TargetingSystem_TickHandleCleanup, STATGROUP_TargetingSystem)
230 Цикл — for (int32 RequestIterator = NumRequests - 1; RequestIterator >= 0; --RequestIterator)
232   Объявляет — FTargetingRequestHandle TargetingHandle = AsyncTargetingRequests[RequestIterator];
233   Если (FTargetingRequestData* RequestData = FTargetingRequestData::Find(TargetingHandle))
235     Если (RequestData->bComplete)
237       Вызывает AsyncTargetingRequests.RemoveAt(RequestIterator, 1, EAllowShrinking::No)
239       Объявляет — bool bForceRequeueOnCompletion = false;
240       Ветка препроцессора — #if ENABLE_DRAW_DEBUG
241         Записывает в bForceRequeueOnCompletion значение IsTargetingDebugEnabled() && TargetingSystemCVars::bForceRequeueAsyncRequests && DebugTrackedAsyncTargetRequests.Contains(TargetingHandle)
244       Если (FTargetingAsyncTaskData* AsyncTaskData = FTargetingAsyncTaskData::Find(TargetingHandle))
247         Если (AsyncTaskData->bRequeueOnCompletion || bForceRequeueOnCompletion)
249           Записывает в RequestData->bComplete значение false
250           Вызывает AsyncTaskData->InitializeForAsyncProcessing()
252           Если (FTargetingDefaultResultsSet* ResultSet = FTargetingDefaultResultsSet::Find(TargetingHandle))
254             Вызывает ResultSet->TargetResults.Empty()
258           Вызывает AsyncTargetingRequests.Add(TargetingHandle)
261         Иначе
261           Если (AsyncTaskData->bReleaseOnCompletion)
263             Вызывает UTargetingSubsystem::ReleaseTargetRequestHandle(TargetingHandle)
266       Иначе
268         Вызывает TARGETING_LOG(Error, TEXT("[%s] - No Async Task Data for Handle [%d]"), ANSI_TO_TCHAR(__FUNCTION__), TargetingHandle.Handle)
270         Вызывает UTargetingSubsystem::ReleaseTargetRequestHandle(TargetingHandle)
```

<a id="sym-246848"></a>

## UTargetingSubsystem::OnFinishedTickingAsyncRequests

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 278 · function

```
void UTargetingSubsystem::OnFinishedTickingAsyncRequests()
```

AST · строки 278–292

```
281 Перебор — for (const TPair<FTargetingRequestHandle, FTargetingRequestData>& PendingRequest : PendingTargetingRequests)
283   Вызывает ExecuteTargetingRequestWithHandle(PendingRequest.Key, PendingRequest.Value.TargetingRequestDelegate)
285 Вызывает PendingTargetingRequests.Reset()
287 Перебор — for (const TPair<FTargetingRequestHandle, FTargetingRequestData>& PendingAsyncRequest : PendingAsyncTargetingRequests)
289   Вызывает StartAsyncTargetingRequestWithHandle(PendingAsyncRequest.Key, PendingAsyncRequest.Value.TargetingRequestDelegate, PendingAsyncRequest.Value.TargetingRequestDynamicDelegate)
291 Вызывает PendingAsyncTargetingRequests.Reset()
```

<a id="sym-246849"></a>

## UTargetingSubsystem::IsTickable

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 294 · function

```
bool UTargetingSubsystem::IsTickable() const
```

AST · строки 294–297

```
296 Возвращает !HasAnyFlags(RF_BeginDestroyed) && IsValidChecked(this) && (AsyncTargetingRequests.Num() > 0)
```

<a id="sym-246850"></a>

## UTargetingSubsystem::CreateTargetRequestHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 300 · function

```
FTargetingRequestHandle UTargetingSubsystem::CreateTargetRequestHandle()
```

AST · строки 300–305

```
302 Объявляет — static int32 HandleGenerator = 0;
303 Объявляет — FTargetingRequestHandle Handle(++HandleGenerator);
304 Возвращает Handle
```

<a id="sym-246851"></a>

## UTargetingSubsystem::MakeTargetRequestHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 308 · function

```
FTargetingRequestHandle UTargetingSubsystem::MakeTargetRequestHandle(const UTargetingPreset * TargetingPreset,const FTargetingSourceContext & InSourceContext)
```

AST с фрагментами · строки 308–330

```
310 Объявляет — FTargetingRequestHandle Handle = CreateTargetRequestHandle();
313 Если (TargetingPreset)
315   Объявляет — const FTargetingTaskSet*& TaskSet = FTargetingTaskSet::FindOrAdd(Handle);
316   Записывает в TaskSet значение TargetingPreset->GetTargetingTaskSet()
318   Вызывает TARGETING_LOG(Verbose, TEXT("UTargetingSubsystem::MakeTargetRequestHandle - [%s] is Adding TaskSet [0x%08" UPTRINT_x_FMT "] for Handle [%d]"), *GetNameSafe(TargetingPreset), TaskSet, Handle.Handle)
320 Иначе
322   Вызывает TARGETING_LOG(Warning, TEXT("UTargetingSubsystem::MakeTargetRequestHandle - NULL TargetingPreset, no tasks will be setup for the targeting handle [%d]"), Handle.Handle)
326 Объявляет — FTargetingSourceContext& SourceContext = FTargetingSourceContext::FindOrAdd(Handle);
327 Записывает в SourceContext значение InSourceContext
329 Возвращает Handle
```

<a id="sym-246852"></a>

## UTargetingSubsystem::ReleaseTargetRequestHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 333 · function

```
void UTargetingSubsystem::ReleaseTargetRequestHandle(FTargetingRequestHandle & Handle)
```

AST · строки 333–348

```
336 Объявляет — const FTargetingRequestHandle CachedHandle = Handle;
337 Вызывает Handle.Reset()
339 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
340   Если (IsTargetingDebugEnabled())
342     Завершает вызов без значения
346 Вызывает FTargetingRequestHandle::GetReleaseHandleDelegate().Broadcast(CachedHandle)
347 Вызывает TARGETING_LOG(Verbose, TEXT("%s: - Releasigng Handle [%d]"), ANSI_TO_TCHAR(__FUNCTION__), CachedHandle.Handle)
```

<a id="sym-246853"></a>

## UTargetingSubsystem::ExecuteTargetingRequestWithHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 350 · function

```
void UTargetingSubsystem::ExecuteTargetingRequestWithHandle(FTargetingRequestHandle TargetingHandle,FTargetingRequestDelegate CompletionDelegate,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

AST · строки 350–370

```
353 Если (bTickingAsycnRequests)
355   Объявляет — FTargetingRequestData& RequestData = PendingTargetingRequests.FindOrAdd(TargetingHandle);
356   Вызывает RequestData.Initialize(CompletionDelegate, CompletionDynamicDelegate, this)
357   Завершает вызов без значения
360 Вызывает ExecuteTargetingRequestWithHandleInternal(TargetingHandle, CompletionDelegate, CompletionDynamicDelegate)
363 Если (const FTargetingImmediateTaskData* ImmediateTaskData = FTargetingImmediateTaskData::Find(TargetingHandle))
365   Если (ImmediateTaskData->bReleaseOnCompletion)
367     Вызывает UTargetingSubsystem::ReleaseTargetRequestHandle(TargetingHandle)
```

<a id="sym-246854"></a>

## UTargetingSubsystem::ExecuteTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 372 · function

```
void UTargetingSubsystem::ExecuteTargetingRequest(const UTargetingPreset * TargetingPreset,const FTargetingSourceContext & SourceContext,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

AST · строки 372–401

```
374 Объявляет — FTargetingRequestHandle RequestHandle;
375 Если (ensure(TargetingPreset))
377   Записывает в RequestHandle значение MakeTargetRequestHandle(TargetingPreset, SourceContext)
379   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
380     Ветка препроцессора — #if WITH_EDITORONLY_DATA
381       Если (IsTargetingDebugEnabled())
383         Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(RequestHandle);
384         Записывает в DebugData.TargetingPreset значение TargetingPreset
390   Объявляет — FTargetingRequestDelegate CompletionDelegate;
391   Если (bTickingAsycnRequests)
393     Объявляет — FTargetingRequestData& RequestData = PendingTargetingRequests.FindOrAdd(RequestHandle);
394     Вызывает RequestData.Initialize(CompletionDelegate, CompletionDynamicDelegate, this)
395     Завершает вызов без значения
398   Вызывает ExecuteTargetingRequestWithHandleInternal(RequestHandle, CompletionDelegate, CompletionDynamicDelegate)
399   Вызывает UTargetingSubsystem::ReleaseTargetRequestHandle(RequestHandle)
```

<a id="sym-246855"></a>

## UTargetingSubsystem::StartAsyncTargetingRequestWithHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 403 · function

```
void UTargetingSubsystem::StartAsyncTargetingRequestWithHandle(FTargetingRequestHandle TargetingHandle,FTargetingRequestDelegate CompletionDelegate,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

AST · строки 403–414

```
406 Если (bTickingAsycnRequests)
408   Объявляет — FTargetingRequestData& RequestData = PendingAsyncTargetingRequests.FindOrAdd(TargetingHandle);
409   Вызывает RequestData.Initialize(CompletionDelegate, CompletionDynamicDelegate, this)
410   Завершает вызов без значения
413 Вызывает StartAsyncTargetingRequestWithHandleInternal(TargetingHandle, CompletionDelegate, CompletionDynamicDelegate)
```

<a id="sym-246856"></a>

## UTargetingSubsystem::RemoveAsyncTargetingRequestWithHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 416 · function

```
void UTargetingSubsystem::RemoveAsyncTargetingRequestWithHandle(FTargetingRequestHandle & TargetingHandle)
```

AST · строки 416–462

```
418 Если (TargetingHandle.IsValid())
421   Объявляет — bool bRequestComplete = false;
422   Если (FTargetingRequestData* RequestData = FTargetingRequestData::Find(TargetingHandle))
424     Записывает в bRequestComplete значение RequestData->bComplete
427   Если (!bRequestComplete)
429     Если (UTargetingTask* ExecutingTask = FindCurrentExecutingTask(TargetingHandle))
431       Вызывает ExecutingTask->CancelAsync()
436   Если (bTickingAsycnRequests)
439     Если (FTargetingRequestData* RequestData = FTargetingRequestData::Find(TargetingHandle))
441       Записывает в RequestData->bComplete значение true
445     Если (FTargetingAsyncTaskData* AsyncTaskData = FTargetingAsyncTaskData::Find(TargetingHandle))
447       Записывает в AsyncTaskData->bRequeueOnCompletion значение false
451     Вызывает TargetingHandle.Reset()
452     Завершает вызов без значения
455   Вызывает AsyncTargetingRequests.RemoveAll([TargetingHandle](const FTargetingRequestHandle& Handle) { return (TargetingHandle == Handle); })
460   Вызывает UTargetingSubsystem::ReleaseTargetRequestHandle(TargetingHandle)
```

<a id="sym-246857"></a>

## UTargetingSubsystem::RemoveAsyncTargetingRequestWithHandle::__anon8c7bd50d0102

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 456 · function

```
UTargetingSubsystem::RemoveAsyncTargetingRequestWithHandle::__anon8c7bd50d0102(const FTargetingRequestHandle& Handle)
```

Лямбда AST · строки 456–458

```
455 Захват лямбды — [TargetingHandle]
457 Возвращает (TargetingHandle == Handle)
```

<a id="sym-246858"></a>

## UTargetingSubsystem::StartAsyncTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 464 · function

```
FTargetingRequestHandle UTargetingSubsystem::StartAsyncTargetingRequest(const UTargetingPreset * TargetingPreset,const FTargetingSourceContext & SourceContext,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

AST · строки 464–495

```
466 Объявляет — FTargetingRequestHandle RequestHandle;
467 Если (ensure(TargetingPreset))
469   Записывает в RequestHandle значение MakeTargetRequestHandle(TargetingPreset, SourceContext)
471   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
472     Ветка препроцессора — #if WITH_EDITORONLY_DATA
473       Если (IsTargetingDebugEnabled())
475         Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(RequestHandle);
476         Записывает в DebugData.TargetingPreset значение TargetingPreset
481   Объявляет — FTargetingRequestDelegate CompletionDelegate;
484   Если (bTickingAsycnRequests)
486     Объявляет — FTargetingRequestData& RequestData = PendingAsyncTargetingRequests.FindOrAdd(RequestHandle);
487     Вызывает RequestData.Initialize(CompletionDelegate, CompletionDynamicDelegate, this)
488     Возвращает RequestHandle
491   Вызывает StartAsyncTargetingRequestWithHandleInternal(RequestHandle, CompletionDelegate, CompletionDynamicDelegate)
494 Возвращает RequestHandle
```

<a id="sym-246859"></a>

## UTargetingSubsystem::ExecuteTargetingRequestWithHandleInternal

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 497 · function

```
void UTargetingSubsystem::ExecuteTargetingRequestWithHandleInternal(FTargetingRequestHandle TargetingHandle,FTargetingRequestDelegate CompletionDelegate,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

AST · строки 497–545

```
499 Если (ensure(TargetingHandle.IsValid()))
502   Объявляет — FTargetingRequestData& RequestData = FTargetingRequestData::FindOrAdd(TargetingHandle);
503   Вызывает RequestData.Initialize(CompletionDelegate, CompletionDynamicDelegate, this)
505   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
506     Если (IsTargetingDebugEnabled())
508       Вызывает AddDebugTrackedImmediateTargetRequests(TargetingHandle)
512   Если (const FTargetingTaskSet** PtrToTaskSet = FTargetingTaskSet::Find(TargetingHandle))
514     Если (const FTargetingTaskSet* TaskSet = (*PtrToTaskSet))
516       Записывает в RequestData.bComplete значение false
518       Перебор — for (UTargetingTask* Task : TaskSet->Tasks)
520         Если (Task)
522           Вызывает Task->Init(TargetingHandle)
523           Вызывает Task->Execute(TargetingHandle)
527       Записывает в RequestData.bComplete значение true
530       Объявляет — FTargetingRequestData RequestDataCopy = RequestData;
531       Вызывает RequestDataCopy.BroadcastTargetingRequestDelegate(TargetingHandle)
533       Ветка препроцессора — #if ENABLE_DRAW_DEBUG
534         Ветка препроцессора — #if WITH_EDITORONLY_DATA
535           Если (const FTargetingDefaultResultsSet* ResultSet = FTargetingDefaultResultsSet::Find(TargetingHandle))
537             Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
538             Записывает в DebugData.CachedTargetResults значение ResultSet->TargetResults
```

<a id="sym-246860"></a>

## UTargetingSubsystem::StartAsyncTargetingRequestWithHandleInternal

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 547 · function

```
void UTargetingSubsystem::StartAsyncTargetingRequestWithHandleInternal(FTargetingRequestHandle TargetingHandle,FTargetingRequestDelegate CompletionDelegate,FTargetingRequestDynamicDelegate CompletionDynamicDelegate)
```

AST · строки 547–565

```
550 Объявляет — FTargetingRequestData& RequestData = FTargetingRequestData::FindOrAdd(TargetingHandle);
551 Вызывает RequestData.Initialize(CompletionDelegate, CompletionDynamicDelegate, this)
554 Объявляет — FTargetingAsyncTaskData& AsyncTaskData = FTargetingAsyncTaskData::FindOrAdd(TargetingHandle);
555 Вызывает AsyncTaskData.InitializeForAsyncProcessing()
557 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
558   Если (IsTargetingDebugEnabled())
560     Вызывает AddDebugTrackedAsyncTargetRequests(TargetingHandle)
564 Вызывает AsyncTargetingRequests.Add(TargetingHandle)
```

<a id="sym-246861"></a>

## UTargetingSubsystem::ProcessTargetingRequestTasks

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 567 · function

```
void UTargetingSubsystem::ProcessTargetingRequestTasks(FTargetingRequestHandle & TargetingHandle,float & TimeLeft)
```

AST с фрагментами · строки 567–672

```
569 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(TargetingSystem)
570 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UTargetingSubsystem::ProcessTargetingRequestTasks"), STAT_TargetingSystem_TickTasks, STATGROUP_TargetingSystem)
574 Если (FTargetingAsyncTaskData* AsyncStateData = FTargetingAsyncTaskData::Find(TargetingHandle))
576   Если (const FTargetingTaskSet** PtrToTaskSet = FTargetingTaskSet::Find(TargetingHandle))
578     Вызывает TARGETING_LOG(Verbose, TEXT("UTargetingSubsystem::ProcessTargetingRequestTasks - Processing TaskSet [0x%08" UPTRINT_x_FMT "] for Handle [%d]"), (*PtrToTaskSet), TargetingHandle.Handle)
579     Если (const FTargetingTaskSet* TaskSet = (*PtrToTaskSet))
581       Объявляет — bool bRequestComplete = false;
583       Объявляет — int32 CurrentTaskIndex = AsyncStateData->CurrentAsyncTaskIndex;
584       Объявляет — const int32 NumTasks = TaskSet->Tasks.Num();
585       Цикл с условием — while (CurrentTaskIndex < NumTasks)
587         Объявляет — const double StepStartTime = FPlatformTime::Seconds();
589         Вызывает TARGETING_LOG(VeryVerbose, TEXT("UTargetingSubsystem::ProcessTargetingRequestTasks - Processing Async Index [%d] of [%d] for Handle [%d]"), CurrentTaskIndex, NumTasks, TargetingHandle.Handle)
591         Если (UTargetingTask* Task = TaskSet->Tasks[CurrentTaskIndex])
593           Вызывает TARGETING_LOG(VeryVerbose, TEXT("UTargetingSubsystem::ProcessTargetingRequestTasks - Started Processing Task [%s]"), *(GetNameSafe(Task)))
595           Если (AsyncStateData->CurrentAsyncTaskState == ETargetingTaskAsyncState::Unitialized)
597             Вызывает Task->Init(TargetingHandle)
600           Если (AsyncStateData->CurrentAsyncTaskState == ETargetingTaskAsyncState::Initialized)
602             Вызывает Task->Execute(TargetingHandle)
607           Если (AsyncStateData->CurrentAsyncTaskState == ETargetingTaskAsyncState::Executing)
609             Вызывает TARGETING_LOG(VeryVerbose, TEXT("UTargetingSubsystem::ProcessTargetingRequestTasks - Waiting on Task [%s] to finish."), *(GetNameSafe(Task)))
610             Выходит из ближайшего цикла или switch — break;
614           Вызывает ensure(AsyncStateData->CurrentAsyncTaskState == ETargetingTaskAsyncState::Completed)
615           Записывает в AsyncStateData->CurrentAsyncTaskState значение ETargetingTaskAsyncState::Unitialized
617           Операция — ++CurrentTaskIndex
618           Если (CurrentTaskIndex >= NumTasks)
620             Записывает в bRequestComplete значение true
622           Иначе
624             Записывает в AsyncStateData->CurrentAsyncTaskIndex значение CurrentTaskIndex
627             Если (TargetingSystemCVars::bUseAsyncTargetingTimeSlicing)
629               Объявляет — const double StepDuration = (FPlatformTime::Seconds() - StepStartTime);
630               Вызывает TARGETING_LOG(VeryVerbose, TEXT("UTargetingSubsystem::ProcessTargetingRequestTasks - Finished Processing Task [%s] in [%f] seconds."), *(GetNameSafe(Task)), StepDuration)
632               Обновляет TimeLeft операцией -= с StepDuration
633               Если (TimeLeft <= 0.0f)
635                 Выходит из ближайшего цикла или switch — break;
640         Иначе
642           Вызывает TARGETING_LOG(Warning, TEXT("UTargetingSubsystem::ProcessTargetingRequestTasks - Encountered an empty Task, skipping."))
643           Операция — ++CurrentTaskIndex
644           Если (CurrentTaskIndex >= NumTasks)
646             Записывает в bRequestComplete значение true
651       Если (bRequestComplete)
653         Если (FTargetingRequestData* RequestData = FTargetingRequestData::Find(TargetingHandle))
655           Записывает в RequestData->bComplete значение true
656           Вызывает RequestData->BroadcastTargetingRequestDelegate(TargetingHandle)
658           Ветка препроцессора — #if ENABLE_DRAW_DEBUG
659             Ветка препроцессора — #if WITH_EDITORONLY_DATA
660               Если (const FTargetingDefaultResultsSet* ResultSet = FTargetingDefaultResultsSet::Find(TargetingHandle))
662                 Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
663                 Записывает в DebugData.CachedTargetResults значение ResultSet->TargetResults
```

<a id="sym-246862"></a>

## UTargetingSubsystem::GetTargetingSourceContext

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 674 · function

```
FTargetingSourceContext UTargetingSubsystem::GetTargetingSourceContext(FTargetingRequestHandle TargetingHandle) const
```

AST · строки 674–683

```
676 Если (TargetingHandle.IsValid())
678   Объявляет — FTargetingSourceContext& SourceContext = FTargetingSourceContext::FindOrAdd(TargetingHandle);
679   Возвращает SourceContext
682 Возвращает FTargetingSourceContext()
```

<a id="sym-246863"></a>

## UTargetingSubsystem::GetTargetingResultsActors

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 685 · function

```
void UTargetingSubsystem::GetTargetingResultsActors(FTargetingRequestHandle TargetingHandle,TArray<AActor * > & Targets) const
```

AST · строки 685–700

```
687 Если (TargetingHandle.IsValid())
689   Если (FTargetingDefaultResultsSet* Results = FTargetingDefaultResultsSet::Find(TargetingHandle))
691     Перебор — for (const FTargetingDefaultResultData& ResultData : Results->TargetResults)
693       Если (AActor* Target = ResultData.HitResult.GetActor())
695         Вызывает Targets.Add(Target)
```

<a id="sym-246864"></a>

## UTargetingSubsystem::GetTargetingResults

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 702 · function

```
void UTargetingSubsystem::GetTargetingResults(FTargetingRequestHandle TargetingHandle,TArray<FHitResult> & OutTargets) const
```

AST · строки 702–714

```
704 Если (TargetingHandle.IsValid())
706   Если (FTargetingDefaultResultsSet* Results = FTargetingDefaultResultsSet::Find(TargetingHandle))
708     Перебор — for (const FTargetingDefaultResultData& ResultData : Results->TargetResults)
710       Вызывает OutTargets.Add(ResultData.HitResult)
```

<a id="sym-246865"></a>

## UTargetingSubsystem::OverrideCollisionQueryTaskData

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 716 · function

```
void UTargetingSubsystem::OverrideCollisionQueryTaskData(FTargetingRequestHandle TargetingHandle,const FCollisionQueryTaskData & CollisionQueryDataOverride)
```

AST · строки 716–723

```
718 Если (TargetingHandle.IsValid())
720   Объявляет — FCollisionQueryTaskData& AddedCollisionQueryDataOverride = UE::TargetingSystem::TTargetingDataStore<FCollisionQueryTaskData>::FindOrAdd(TargetingHandle);
721   Записывает в AddedCollisionQueryDataOverride значение CollisionQueryDataOverride
```

<a id="sym-246866"></a>

## UTargetingSubsystem::FindCurrentExecutingTask

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 725 · function

```
UTargetingTask * UTargetingSubsystem::FindCurrentExecutingTask(FTargetingRequestHandle Handle) const
```

AST · строки 725–750

```
727 Если (Handle.IsValid())
729   Если (FTargetingAsyncTaskData* TaskData = FTargetingAsyncTaskData::Find(Handle))
731     Объявляет — const int32 CurrentTaskIndex = TaskData->CurrentAsyncTaskIndex;
733     Если (TaskData->CurrentAsyncTaskState == ETargetingTaskAsyncState::Executing)
735       Если (const FTargetingTaskSet** PtrToTaskSet = FTargetingTaskSet::Find(Handle))
737         Если (const FTargetingTaskSet* TaskSet = (*PtrToTaskSet))
739           Если (ensure(TaskSet->Tasks.IsValidIndex(CurrentTaskIndex)))
741             Возвращает TaskSet->Tasks[CurrentTaskIndex]
749 Возвращает nullptr
```

<a id="sym-246867"></a>

## UTargetingSubsystem::HandlePreLoadMap

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 752 · function

```
void UTargetingSubsystem::HandlePreLoadMap(const FString & MapName)
```

Передаёт управление ClearAsyncRequests без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 752–756

```
755 Вызывает ClearAsyncRequests()
```

<a id="sym-246868"></a>

## UTargetingSubsystem::ClearAsyncRequests

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 758 · function

```
void UTargetingSubsystem::ClearAsyncRequests()
```

AST · строки 758–766

```
760 Перебор — for (FTargetingRequestHandle AsyncHandle : AsyncTargetingRequests)
762   Вызывает ReleaseTargetRequestHandle(AsyncHandle)
765 Вызывает AsyncTargetingRequests.Empty()
```

<a id="sym-246869"></a>

## UTargetingSubsystem::IsTargetingDebugEnabled

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 770 · function

```
bool UTargetingSubsystem::IsTargetingDebugEnabled()
```

AST · строки 770–773

```
772 Возвращает TargetingSystemCVars::bEnableTargetingDebugging
```

<a id="sym-246870"></a>

## UTargetingSubsystem::GetOverrideTargetingLifeTime

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 775 · function

```
float UTargetingSubsystem::GetOverrideTargetingLifeTime()
```

AST · строки 775–778

```
777 Возвращает TargetingSystemCVars::OverrideTargetingLifeTime
```

<a id="sym-246871"></a>

## UTargetingSubsystem::OnShowDebugInfo

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 781 · function

```
void UTargetingSubsystem::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 781–796

```
783 Если (IsTargetingDebugEnabled())
785   Если (DisplayInfo.IsDisplayOn(TEXT("TargetingSystem")))
787     Если (UWorld* World = HUD->GetWorld())
789       Если (UTargetingSubsystem* TargetingSubsystem = UGameInstance::GetSubsystem<UTargetingSubsystem>(World->GetGameInstance()))
791         Вызывает TargetingSubsystem->DisplayDebug(Canvas, DisplayInfo, YL, YPos)
```

<a id="sym-246872"></a>

## UTargetingSubsystem::DisplayDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 799 · function

```
void UTargetingSubsystem::DisplayDebug(class UCanvas * Canvas,const class FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 799–816

```
801 Объявляет — FTargetingDebugInfo DebugInfo;
803 Записывает в DebugInfo.bPrintToLog значение TargetingSystemCVars::bPrintTargetingDebugToLog
804 Записывает в DebugInfo.Canvas значение Canvas
805 Записывает в DebugInfo.XPos значение 0.f
806 Записывает в DebugInfo.YPos значение YPos
807 Записывает в DebugInfo.OriginalX значение 0.f
808 Записывает в DebugInfo.OriginalY значение YPos
809 Записывает в DebugInfo.MaxY значение Canvas->ClipY - 150.f
810 Записывает в DebugInfo.NewColumnYPadding значение 30.f
812 Вызывает Debug_Internal(DebugInfo)
814 Записывает в YPos значение DebugInfo.YPos
815 Записывает в YL значение DebugInfo.YL
```

<a id="sym-246873"></a>

## UTargetingSubsystem::Debug_Internal

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 818 · function

```
void UTargetingSubsystem::Debug_Internal(struct FTargetingDebugInfo & Info)
```

AST · строки 818–858

```
820 Объявляет — FString DebugTitle("Targeting System Debug Info");
822 Если (Info.Canvas)
824   Вызывает Info.Canvas->SetDrawColor(FColor::White)
825   Объявляет — FFontRenderInfo RenderInfo = FFontRenderInfo();
826   Записывает в RenderInfo.bEnableShadow значение true
827   Вызывает Info.Canvas->DrawText(GEngine->GetLargeFont(), DebugTitle, Info.XPos + 4.f, 10.f, 1.5f, 1.5f, RenderInfo)
829 Иначе
831   Вызывает DebugLine(Info, DebugTitle, 0.f, 0.f)
834 Объявляет — float MaxCharHeight = 10;
836 Вызывает DebugLine(Info, TEXT(""), 0.f, 0.f, 1)
837 Вызывает DebugLine(Info, TEXT("Immediate Targeting Requests:"), 4.0f, 0.0f)
839 Перебор — for (FTargetingRequestHandle& Handle : DebugTrackedImmediateTargetRequests)
841   Вызывает DebugForHandle_Internal(Handle, Info)
844 Вызывает DebugLine(Info, TEXT(""), 0.f, 0.f, 1)
845 Вызывает DebugLine(Info, TEXT("Async Targeting Requests:"), 4.0f, 0.0f)
847 Перебор — for (FTargetingRequestHandle& Handle : DebugTrackedAsyncTargetRequests)
849   Вызывает DebugForHandle_Internal(Handle, Info)
852 Если (Info.XPos > Info.OriginalX)
855   Записывает в Info.YPos значение Info.MaxY + MaxCharHeight * 2.f
857 Записывает в Info.YL значение MaxCharHeight
```

<a id="sym-246874"></a>

## UTargetingSubsystem::DebugForHandle_Internal

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 860 · function

```
void UTargetingSubsystem::DebugForHandle_Internal(FTargetingRequestHandle & Handle,struct FTargetingDebugInfo & Info)
```

AST · строки 860–946

```
862 Ветка препроцессора — #if WITH_EDITORONLY_DATA
863   Если (Info.Canvas)
865     Вызывает Info.Canvas->SetDrawColor(FColor::White)
868   Если (Handle.IsValid())
870     Объявляет — const FTargetingDebugData* DebugData = FTargetingDebugData::Find(Handle);
872     Объявляет — FString HandleString = FString::Printf(TEXT("Targeting Handle [%d]"), Handle.Handle);
873     Вызывает DebugLine(Info, HandleString, 8.0f, 0.0f)
876     Объявляет — FString PresetName = TEXT("Targeting Preset: <none>");
877     Объявляет — const UTargetingPreset* RequestPreset = nullptr;
878     Если (DebugData)
880       Записывает в RequestPreset значение DebugData->TargetingPreset
881       Записывает в PresetName значение FString::Printf(TEXT("Targeting Preset: %s"), *GetNameSafe(RequestPreset))
883     Вызывает DebugLine(Info, PresetName, 8.0f, 0.0f)
886     Объявляет — FString TasksString = TEXT("Tasks:");
887     Вызывает DebugLine(Info, TasksString, 8.0f, 0.0f)
888     Если (const FTargetingTaskSet** TaskSetPtr = FTargetingTaskSet::Find(Handle))
890       Если (const FTargetingTaskSet* TaskSet = (*TaskSetPtr))
892         Перебор — for (const UTargetingTask* Task : TaskSet->Tasks)
894           Если (Task)
896             Объявляет — FString TaskString;
897             Записывает в TaskString значение FString::Printf(TEXT("%s"), *GetNameSafe(Task))
899             Если (Info.Canvas)
901               Вызывает Info.Canvas->SetDrawColor(FColor::White)
903             Вызывает DebugLine(Info, TaskString, 12.0f, 0.0f)
905             Вызывает Task->DrawDebug(this, Info, Handle, 16.0f, 0.0f)
912     Если (Info.Canvas)
914       Вызывает Info.Canvas->SetDrawColor(FColor::White)
917     Вызывает DebugLine(Info, TEXT("Targets:"), 8.0f, 0.0f)
918     Если (DebugData && DebugData->CachedTargetResults.Num() > 0)
920       Если (Info.Canvas)
922         Вызывает Info.Canvas->SetDrawColor(FColor::Green)
925       Объявляет — FString TargetsString;
926       Перебор — for (const FTargetingDefaultResultData& Result : DebugData->CachedTargetResults)
928         Объявляет — const AActor* TargetActor = Result.HitResult.GetActor();
929         Если (TargetActor)
931           Объявляет — const float Score = Result.Score;
933           Записывает в TargetsString значение FString::Printf(TEXT("%s (%f)"), *GetNameSafe(TargetActor), Score)
934           Вызывает DebugLine(Info, TargetsString, 12.0f, 0.0f)
939     Если (Info.Canvas)
941       Вызывает Info.Canvas->SetDrawColor(FColor::White)
943     Вызывает DebugLine(Info, TEXT(""), 0.0f, 0.0f, 2)
```

<a id="sym-246875"></a>

## UTargetingSubsystem::AccumulateScreenPos

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 948 · function

```
void UTargetingSubsystem::AccumulateScreenPos(FTargetingDebugInfo & Info)
```

AST · строки 948–960

```
950 Объявляет — const float ColumnWidth = Info.Canvas ? Info.Canvas->ClipX * 0.4f : 0.f;
952 Объявляет — float NewY = Info.YPos + Info.YL;
953 Если (NewY > Info.MaxY)
956   Записывает в NewY значение Info.NewColumnYPadding
957   Обновляет Info.XPos операцией += с ColumnWidth
959 Записывает в Info.YPos значение NewY
```

<a id="sym-246876"></a>

## UTargetingSubsystem::DebugLine

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 962 · function

```
void UTargetingSubsystem::DebugLine(struct FTargetingDebugInfo & Info,FString Str,float XOffset,float YOffset,int32 MinTextRowsToAdvance)
```

AST · строки 962–990

```
964 Если (Info.Canvas)
966   Объявляет — FFontRenderInfo RenderInfo = FFontRenderInfo();
967   Записывает в RenderInfo.bEnableShadow значение true
968   Если (const UFont* Font = GEngine->GetTinyFont())
970     Объявляет — float ScaleY = 1.f;
971     Записывает в Info.YL значение Info.Canvas->DrawText(Font, Str, Info.XPos + XOffset, Info.YPos, 1.f, ScaleY, RenderInfo)
972     Если (Info.YL < MinTextRowsToAdvance * (Font->GetMaxCharHeight() * ScaleY))
974       Записывает в Info.YL значение MinTextRowsToAdvance * (Font->GetMaxCharHeight() * ScaleY)
976     Вызывает AccumulateScreenPos(Info)
980 Если (Info.bPrintToLog)
982   Объявляет — FString LogStr;
983   Цикл — for (int32 i = 0; i < (int32)XOffset; ++i)
985     Обновляет LogStr операцией += с TEXT(" ")
987   Обновляет LogStr операцией += с Str
988   Вызывает TARGETING_LOG(Warning, TEXT("%s"), *LogStr)
```

<a id="sym-246877"></a>

## UTargetingSubsystem::AddDebugTrackedImmediateTargetRequests

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 992 · function

```
void UTargetingSubsystem::AddDebugTrackedImmediateTargetRequests(FTargetingRequestHandle TargetingHandle) const
```

AST · строки 992–1010

```
994 Объявляет — int32 Index = CurrentImmediateRequestIndex++;
995 Если (Index >= TargetingSystemCVars::TotalDebugRecentRequestsTracked)
997   Записывает в Index значение 0
998   Записывает в CurrentImmediateRequestIndex значение 0
1001 Если (!DebugTrackedImmediateTargetRequests.IsValidIndex(Index))
1003   Вызывает DebugTrackedImmediateTargetRequests.SetNumZeroed(TargetingSystemCVars::TotalDebugRecentRequestsTracked)
1006 Объявляет — FTargetingRequestHandle PreviousHandle = DebugTrackedImmediateTargetRequests[Index];
1007 Вызывает ReleaseTargetRequestHandle(PreviousHandle)
1009 Записывает в DebugTrackedImmediateTargetRequests[Index] значение TargetingHandle
```

<a id="sym-246878"></a>

## UTargetingSubsystem::AddDebugTrackedAsyncTargetRequests

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystem/TargetingSubsystem.cpp, строка 1012 · function

```
void UTargetingSubsystem::AddDebugTrackedAsyncTargetRequests(FTargetingRequestHandle TargetingHandle) const
```

AST · строки 1012–1030

```
1014 Объявляет — int32 Index = CurrentAsyncRequestIndex++;
1015 Если (Index >= TargetingSystemCVars::TotalDebugRecentRequestsTracked)
1017   Записывает в Index значение 0
1018   Записывает в CurrentAsyncRequestIndex значение 0
1021 Если (!DebugTrackedAsyncTargetRequests.IsValidIndex(Index))
1023   Вызывает DebugTrackedAsyncTargetRequests.SetNumZeroed(TargetingSystemCVars::TotalDebugRecentRequestsTracked)
1026 Объявляет — FTargetingRequestHandle PreviousHandle = DebugTrackedAsyncTargetRequests[Index];
1027 Вызывает ReleaseTargetRequestHandle(PreviousHandle)
1029 Записывает в DebugTrackedAsyncTargetRequests[Index] значение TargetingHandle
```

<a id="sym-246879"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystemModule.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FTargetingSystemModule,TargetingSystem)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-246880"></a>

## FTargetingSystemModule::StartupModule

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystemModule.cpp, строка 15 · function

```
void FTargetingSystemModule::StartupModule()
```

AST · строки 15–23

```
17 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
18   Если (!IsRunningDedicatedServer())
20     Вызывает AHUD::OnShowDebugInfo.AddStatic(&UTargetingSubsystem::OnShowDebugInfo)
```

<a id="sym-246881"></a>

## FTargetingSystemModule::ShutdownModule

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/TargetingSystemModule.cpp, строка 25 · function

```
void FTargetingSystemModule::ShutdownModule()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-246882"></a>

## DEFINE_TARGETING_DATA_STORE

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/CollisionQueryTaskData.cpp, строка 7 · function

```
DEFINE_TARGETING_DATA_STORE(FCollisionQueryTaskData)
```

Границы Ctags · строки 7–15

```
11 Перебор — for (TObjectPtr<AActor>& ReferencedActor : IgnoredActors)
13   Вызывает Collector.AddReferencedObject(ReferencedActor)
```

<a id="sym-246883"></a>

## USimpleTargetingFilterTask::ShouldFilterTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/SimpleTargetingFilterTask.cpp, строка 7 · function

```
bool USimpleTargetingFilterTask::ShouldFilterTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

Возвращает результат BP_ShouldFilterTarget с аргументами TargetingHandle, TargetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает BP_ShouldFilterTarget(TargetingHandle, TargetData)
```

<a id="sym-246884"></a>

## USimpleTargetingSelectionTask::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/SimpleTargetingSelectionTask.cpp, строка 8 · function

```
void USimpleTargetingSelectionTask::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 8–20

```
10 Вызывает Super::Execute(TargetingHandle)
12 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Executing)
14 Если (FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
17   Вызывает SelectTargets(TargetingHandle, *SourceContext)
19 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246885"></a>

## USimpleTargetingSelectionTask::AddTargetActor

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/SimpleTargetingSelectionTask.cpp, строка 22 · function

```
bool USimpleTargetingSelectionTask::AddTargetActor(const FTargetingRequestHandle & TargetingHandle,AActor * Actor) const
```

AST · строки 22–43

```
24 Если (Actor)
26   Объявляет — FTargetingDefaultResultsSet& ResultsSet = FTargetingDefaultResultsSet::FindOrAdd(TargetingHandle);
27   Если (!ResultsSet.TargetResults.FindByPredicate([Actor](const FTargetingDefaultResultData& ResultData){ return ResultData.HitResult.GetActor() == Actor; }))
29     Объявляет — FTargetingDefaultResultData& ResultData = ResultsSet.TargetResults.AddDefaulted_GetRef();
30     Записывает в ResultData.HitResult.HitObjectHandle значение FActorInstanceHandle(Actor)
31     Записывает в ResultData.HitResult.Location значение Actor->GetActorLocation()
32     Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
34       Если (SourceContext->SourceActor)
36         Записывает в ResultData.HitResult.Distance значение FVector::Distance(SourceContext->SourceActor->GetActorLocation(), Actor->GetActorLocation())
39     Возвращает true
42 Возвращает false
```

<a id="sym-246886"></a>

## USimpleTargetingSelectionTask::AddTargetActor::__anon1e4622dd0102

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/SimpleTargetingSelectionTask.cpp, строка 27 · function

```
USimpleTargetingSelectionTask::AddTargetActor::__anon1e4622dd0102(const FTargetingDefaultResultData& ResultData)
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — [Actor]
27 Возвращает ResultData.HitResult.GetActor() == Actor
```

<a id="sym-246887"></a>

## USimpleTargetingSelectionTask::AddHitResult

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/SimpleTargetingSelectionTask.cpp, строка 45 · function

```
bool USimpleTargetingSelectionTask::AddHitResult(const FTargetingRequestHandle & TargetingHandle,const FHitResult & HitResult) const
```

AST · строки 45–67

```
47 Объявляет — FTargetingDefaultResultsSet& ResultsSet = FTargetingDefaultResultsSet::FindOrAdd(TargetingHandle);
48 Если (!ResultsSet.TargetResults.FindByPredicate([HitResult](const FTargetingDefaultResultData& ResultData) { bool bIsSameActor = ResultData.HitResult.GetActor() == HitResult.GetActor(); bool bHasSameComponent = ResultData.HitResult.GetComponent() == HitResult.GetComponent(); return bIsSameActor && bHasSameComponent; }))
55   Объявляет — FTargetingDefaultResultData& ResultData = ResultsSet.TargetResults.AddDefaulted_GetRef();
56   Записывает в ResultData.HitResult значение HitResult
57   Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
59     Если (SourceContext->SourceActor && HitResult.HasValidHitObjectHandle())
61       Записывает в ResultData.HitResult.Distance значение FVector::Distance(SourceContext->SourceActor->GetActorLocation(), HitResult.GetActor()->GetActorLocation())
64   Возвращает true
66 Возвращает false
```

<a id="sym-246888"></a>

## USimpleTargetingSelectionTask::AddHitResult::__anon1e4622dd0202

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/SimpleTargetingSelectionTask.cpp, строка 49 · function

```
USimpleTargetingSelectionTask::AddHitResult::__anon1e4622dd0202(const FTargetingDefaultResultData& ResultData)
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — [HitResult]
50 Объявляет — bool bIsSameActor = ResultData.HitResult.GetActor() == HitResult.GetActor();
51 Объявляет — bool bHasSameComponent = ResultData.HitResult.GetComponent() == HitResult.GetComponent();
52 Возвращает bIsSameActor && bHasSameComponent
```

<a id="sym-246889"></a>

## USimpleTargetingSortTask::GetScoreForTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/SimpleTargetingSortTask.cpp, строка 7 · function

```
float USimpleTargetingSortTask::GetScoreForTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

Возвращает результат BP_GetScoreForTarget с аргументами TargetingHandle, TargetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает BP_GetScoreForTarget(TargetingHandle, TargetData)
```

<a id="sym-246890"></a>

## UTargetingFilterTask_ActorClass::UTargetingFilterTask_ActorClass

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_ActorClass.cpp, строка 9 · function

```
UTargetingFilterTask_ActorClass::UTargetingFilterTask_ActorClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-246891"></a>

## UTargetingFilterTask_ActorClass::ShouldFilterTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_ActorClass.cpp, строка 14 · function

```
bool UTargetingFilterTask_ActorClass::ShouldFilterTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

AST · строки 14–41

```
16 Если (AActor* TargetActor = TargetData.HitResult.GetActor())
19   Перебор — for (UClass* ClassFilter : IgnoredActorClassFilters)
21     Если (TargetActor->IsA(ClassFilter))
23       Возвращает true
28   Перебор — for (UClass* ClassFilter : RequiredActorClassFilters)
30     Если (TargetActor->IsA(ClassFilter))
32       Возвращает false
37   Возвращает (RequiredActorClassFilters.Num() > 0)
40 Возвращает true
```

<a id="sym-246892"></a>

## UTargetingFilterTask_BasicFilterTemplate::UTargetingFilterTask_BasicFilterTemplate

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_BasicFilterTemplate.cpp, строка 15 · function

```
UTargetingFilterTask_BasicFilterTemplate::UTargetingFilterTask_BasicFilterTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-246893"></a>

## UTargetingFilterTask_BasicFilterTemplate::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_BasicFilterTemplate.cpp, строка 20 · function

```
void UTargetingFilterTask_BasicFilterTemplate::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 20–51

```
22 Вызывает Super::Execute(TargetingHandle)
24 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Executing)
26 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
27   Вызывает ResetFilteredTarget(TargetingHandle)
30 Если (TargetingHandle.IsValid())
32   Если (FTargetingDefaultResultsSet* ResultData = FTargetingDefaultResultsSet::Find(TargetingHandle))
34     Объявляет — const int32 NumTargets = ResultData->TargetResults.Num();
35     Цикл — for (int32 TargetIterator = NumTargets - 1; TargetIterator >= 0; --TargetIterator)
37       Объявляет — const FTargetingDefaultResultData& TargetResult = ResultData->TargetResults[TargetIterator];
38       Если (ShouldFilterTarget(TargetingHandle, TargetResult))
40         Ветка препроцессора — #if ENABLE_DRAW_DEBUG
41           Вызывает AddFilteredTarget(TargetingHandle, TargetResult)
44         Вызывает ResultData->TargetResults.RemoveAtSwap(TargetIterator, EAllowShrinking::No)
50 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246894"></a>

## UTargetingFilterTask_BasicFilterTemplate::ShouldFilterTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_BasicFilterTemplate.cpp, строка 53 · function

```
bool UTargetingFilterTask_BasicFilterTemplate::ShouldFilterTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-246895"></a>

## UTargetingFilterTask_BasicFilterTemplate::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_BasicFilterTemplate.cpp, строка 60 · function

```
void UTargetingFilterTask_BasicFilterTemplate::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

AST · строки 60–79

```
62 Ветка препроцессора — #if WITH_EDITORONLY_DATA
63   Если (UTargetingSubsystem::IsTargetingDebugEnabled())
65     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
66     Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
67     Если (!ScratchPadString.IsEmpty())
69       Если (Info.Canvas)
71         Вызывает Info.Canvas->SetDrawColor(FColor::Yellow)
74       Объявляет — FString TaskString = FString::Printf(TEXT("Filtered : %s"), *ScratchPadString);
75       Вызывает TargetingSubsystem->DebugLine(Info, TaskString, XOffset, YOffset, MinTextRowsToAdvance)
```

<a id="sym-246896"></a>

## UTargetingFilterTask_BasicFilterTemplate::AddFilteredTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_BasicFilterTemplate.cpp, строка 81 · function

```
void UTargetingFilterTask_BasicFilterTemplate::AddFilteredTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

AST · строки 81–102

```
83 Ветка препроцессора — #if WITH_EDITORONLY_DATA
84   Если (AActor* FilteredActor = TargetData.HitResult.GetActor())
86     Если (FilteredActor && UTargetingSubsystem::IsTargetingDebugEnabled())
88       Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
89       Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
91       Если (ScratchPadString.IsEmpty())
93         Записывает в ScratchPadString значение FString::Printf(TEXT("%s"), *GetNameSafe(FilteredActor))
95       Иначе
97         Обновляет ScratchPadString операцией += с FString::Printf(TEXT(", %s"), *GetNameSafe(FilteredActor))
```

<a id="sym-246897"></a>

## UTargetingFilterTask_BasicFilterTemplate::ResetFilteredTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_BasicFilterTemplate.cpp, строка 104 · function

```
void UTargetingFilterTask_BasicFilterTemplate::ResetFilteredTarget(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 104–111

```
106 Ветка препроцессора — #if WITH_EDITORONLY_DATA
107   Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
108   Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
109   Вызывает ScratchPadString.Reset()
```

<a id="sym-246898"></a>

## UTargetingFilterTask_SortByDistance::GetScoreForTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_SortByDistance.cpp, строка 9 · function

```
float UTargetingFilterTask_SortByDistance::GetScoreForTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

AST · строки 9–31

```
11 Объявляет — FVector SourceLocation = GetSourceLocation(TargetingHandle);
12 Если (AActor* TargetActor = TargetData.HitResult.GetActor())
14   Объявляет — FVector TargetLocation;
16   Если (bUseDistanceToNearestBlockingCollider)
18     Объявляет — const float DistanceToCollision = TargetActor->ActorGetDistanceToCollision(SourceLocation, DistanceToCollisionChannel, TargetLocation);
20     Если (DistanceToCollision >= 0.f)
22       Возвращает DistanceToCollision * DistanceToCollision
26   Записывает в TargetLocation значение TargetActor->GetActorLocation()
28   Возвращает FVector::DistSquared(SourceLocation, TargetLocation)
30 Возвращает 0.f
```

<a id="sym-246899"></a>

## UTargetingFilterTask_SortByDistance::GetSourceLocation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingFilterTask_SortByDistance.cpp, строка 33 · function

```
FVector UTargetingFilterTask_SortByDistance::GetSourceLocation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 33–49

```
35 Объявляет — FVector SourceLocation = FVector::ZeroVector;
36 Если (FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
38   Если (SourceContext->SourceActor)
40     Записывает в SourceLocation значение SourceContext->SourceActor->GetActorLocation()
42   Иначе
42     Если (!SourceContext->SourceLocation.IsZero())
44       Записывает в SourceLocation значение SourceContext->SourceLocation
48 Возвращает SourceLocation
```

<a id="sym-246900"></a>

## UTargetingSelectionTask_AOE::UTargetingSelectionTask_AOE

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 32 · function

```
UTargetingSelectionTask_AOE::UTargetingSelectionTask_AOE(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–39

```
33 Инициализирует — : Super(ObjectInitializer)
35 Записывает в CollisionChannel значение ECC_PhysicsBody
36 Записывает в bIgnoreSourceActor значение false
37 Записывает в bIgnoreInstigatorActor значение false
38 Записывает в bUseRelativeOffset значение false
```

<a id="sym-246901"></a>

## UTargetingSelectionTask_AOE::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 41 · function

```
void UTargetingSelectionTask_AOE::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 41–57

```
43 Вызывает Super::Execute(TargetingHandle)
45 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Executing)
49 Если (IsAsyncTargetingRequest(TargetingHandle) && (ShapeType != ETargetingAOEShape::SourceComponent))
51   Вызывает ExecuteAsyncTrace(TargetingHandle)
53 Иначе
55   Вызывает ExecuteImmediateTrace(TargetingHandle)
```

<a id="sym-246902"></a>

## UTargetingSelectionTask_AOE::ExecuteImmediateTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 59 · function

```
void UTargetingSelectionTask_AOE::ExecuteImmediateTrace(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 59–123

```
61 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
62   Вызывает ResetDebugString(TargetingHandle)
65 Объявляет — const UWorld* World = GetSourceContextWorld(TargetingHandle);
66 Если (World && TargetingHandle.IsValid())
68   Объявляет — const FVector SourceLocation = GetSourceLocation(TargetingHandle) + GetSourceOffset(TargetingHandle);
69   Объявляет — const FQuat SourceRotation = GetSourceRotation(TargetingHandle) * GetSourceRotationOffset(TargetingHandle).Quaternion();
71   Объявляет — TArray<FOverlapResult> OverlapResults;
72   Если (ShapeType == ETargetingAOEShape::SourceComponent)
74     Если (const UPrimitiveComponent* CollisionComponent = GetCollisionComponent(TargetingHandle))
76       Объявляет — FComponentQueryParams ComponentQueryParams(SCENE_QUERY_STAT(UTargetingSelectionTask_AOE_Component));
77       Вызывает InitCollisionParams(TargetingHandle, ComponentQueryParams)
78       Вызывает World->ComponentOverlapMulti(OverlapResults, CollisionComponent, CollisionComponent->GetComponentLocation(), CollisionComponent->GetComponentRotation(), ComponentQueryParams)
80     Иначе
82       Вызывает TARGETING_LOG(Warning, TEXT("UTargetingSelectionTask_AOE::Execute - Failed to find a collision component w/ tag [%s] for a SourceComponent ShapeType."), *ComponentTag.ToString())
85   Иначе
87     Объявляет — const FCollisionShape CollisionShape = GetCollisionShape();
88     Объявляет — FCollisionQueryParams OverlapParams(TEXT("UTargetingSelectionTask_AOE"), SCENE_QUERY_STAT_ONLY(UTargetingSelectionTask_AOE_Shape), false);
89     Вызывает InitCollisionParams(TargetingHandle, OverlapParams)
91     Если (CollisionObjectTypes.Num() > 0)
93       Объявляет — FCollisionObjectQueryParams ObjectParams;
94       Цикл — for (auto Iter = CollisionObjectTypes.CreateConstIterator(); Iter; ++Iter)
96         Объявляет — const ECollisionChannel& Channel = UCollisionProfile::Get()->ConvertToCollisionChannel(false, *Iter);
97         Вызывает ObjectParams.AddObjectTypesToQuery(Channel)
100       Вызывает World->OverlapMultiByObjectType(OverlapResults, SourceLocation, SourceRotation, ObjectParams, CollisionShape, OverlapParams)
102     Иначе
102       Если (CollisionProfileName.Name != TEXT("NoCollision"))
104         Вызывает World->OverlapMultiByProfile(OverlapResults, SourceLocation, SourceRotation, CollisionProfileName.Name, CollisionShape, OverlapParams)
106       Иначе
108         Вызывает World->OverlapMultiByChannel(OverlapResults, SourceLocation, SourceRotation, CollisionChannel, CollisionShape, OverlapParams)
111     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
112       Если (UTargetingSubsystem::IsTargetingDebugEnabled())
114         Вызывает DebugDrawBoundingVolume(TargetingHandle, FColor::Red)
119   Вызывает ProcessOverlapResults(TargetingHandle, OverlapResults)
122 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246903"></a>

## UTargetingSelectionTask_AOE::DebugDrawBoundingVolume

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 125 · function

```
void UTargetingSelectionTask_AOE::DebugDrawBoundingVolume(const FTargetingRequestHandle & TargetingHandle,const FColor & Color,const FOverlapDatum * OverlapDatum) const
```

AST · строки 125–161

```
127 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
128   Объявляет — const UWorld* World = GetSourceContextWorld(TargetingHandle);
129   Объявляет — const FVector SourceLocation = OverlapDatum ? OverlapDatum->Pos : GetSourceLocation(TargetingHandle) + GetSourceOffset(TargetingHandle);
130   Объявляет — const FQuat SourceRotation = OverlapDatum ? OverlapDatum->Rot : GetSourceRotation(TargetingHandle) * GetSourceRotationOffset(TargetingHandle).Quaternion();
131   Объявляет — const FCollisionShape CollisionShape = GetCollisionShape();
133   Объявляет — const bool bPersistentLines = false;
134   Объявляет — const float LifeTime = UTargetingSubsystem::GetOverrideTargetingLifeTime();
135   Объявляет — const uint8 DepthPriority = 0;
136   Объявляет — const float Thickness = 2.0f;
138   Выбор ветви — switch (ShapeType)
140     Ветка ETargetingAOEShape::Box
141       Вызывает DrawDebugBox(World, SourceLocation, CollisionShape.GetExtent(), SourceRotation, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
143       Выходит из ближайшего цикла или switch — break;
144     Ветка ETargetingAOEShape::Sphere
145       Вызывает DrawDebugCapsule(World, SourceLocation, CollisionShape.GetSphereRadius(), CollisionShape.GetSphereRadius(), SourceRotation, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
147       Выходит из ближайшего цикла или switch — break;
148     Ветка ETargetingAOEShape::Capsule
149       Вызывает DrawDebugCapsule(World, SourceLocation, CollisionShape.GetCapsuleHalfHeight(), CollisionShape.GetCapsuleRadius(), SourceRotation, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
151       Выходит из ближайшего цикла или switch — break;
152     Ветка ETargetingAOEShape::Cylinder
154       Объявляет — const FVector RotatedExtent = SourceRotation * FVector(0, 0, CollisionShape.GetExtent().Z);
155       Вызывает DrawDebugCylinder(World, SourceLocation - RotatedExtent, SourceLocation + RotatedExtent, CollisionShape.GetExtent().X, 32, Color, bPersistentLines, LifeTime, DepthPriority, Thickness)
157       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-246904"></a>

## UTargetingSelectionTask_AOE::SetShapeType

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 163 · function

```
void UTargetingSelectionTask_AOE::SetShapeType(ETargetingAOEShape InShapeType)
```

Выполняет присваивание ShapeType из InShapeType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в ShapeType значение InShapeType
```

<a id="sym-246905"></a>

## UTargetingSelectionTask_AOE::SetHalfExtent

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 168 · function

```
void UTargetingSelectionTask_AOE::SetHalfExtent(FVector InHalfExtent)
```

Выполняет присваивание HalfExtent из InHalfExtent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в HalfExtent значение InHalfExtent
```

<a id="sym-246906"></a>

## UTargetingSelectionTask_AOE::SetRadius

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 173 · function

```
void UTargetingSelectionTask_AOE::SetRadius(FScalableFloat InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в Radius значение InRadius
```

<a id="sym-246907"></a>

## UTargetingSelectionTask_AOE::SetHalfHeight

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 178 · function

```
void UTargetingSelectionTask_AOE::SetHalfHeight(FScalableFloat InHalfHeight)
```

Выполняет присваивание HalfHeight из InHalfHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в HalfHeight значение InHalfHeight
```

<a id="sym-246908"></a>

## UTargetingSelectionTask_AOE::ExecuteAsyncTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 183 · function

```
void UTargetingSelectionTask_AOE::ExecuteAsyncTrace(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 183–220

```
185 Объявляет — UWorld* World = GetSourceContextWorld(TargetingHandle);
186 Если (World && TargetingHandle.IsValid())
188   Объявляет — const FVector SourceLocation = GetSourceLocation(TargetingHandle) + GetSourceOffset(TargetingHandle);
189   Объявляет — const FQuat SourceRotation = GetSourceRotation(TargetingHandle) * GetSourceRotationOffset(TargetingHandle).Quaternion();
191   Объявляет — FCollisionShape CollisionShape = GetCollisionShape();
192   Объявляет — FCollisionQueryParams OverlapParams(TEXT("UTargetingSelectionTask_AOE"), SCENE_QUERY_STAT_ONLY(UTargetingSelectionTask_AOE_Shape), false);
193   Вызывает InitCollisionParams(TargetingHandle, OverlapParams)
195   Объявляет — FOverlapDelegate Delegate = FOverlapDelegate::CreateUObject(this, &UTargetingSelectionTask_AOE::HandleAsyncOverlapComplete, TargetingHandle);
196   Если (CollisionObjectTypes.Num() > 0)
198     Объявляет — FCollisionObjectQueryParams ObjectParams;
199     Цикл — for (auto Iter = CollisionObjectTypes.CreateConstIterator(); Iter; ++Iter)
201       Объявляет — const ECollisionChannel& Channel = UCollisionProfile::Get()->ConvertToCollisionChannel(false, *Iter);
202       Вызывает ObjectParams.AddObjectTypesToQuery(Channel)
205     Вызывает World->AsyncOverlapByObjectType(SourceLocation, SourceRotation, ObjectParams, CollisionShape, OverlapParams, &Delegate)
207   Иначе
207     Если (CollisionProfileName.Name != TEXT("NoCollision"))
209       Вызывает World->AsyncOverlapByProfile(SourceLocation, SourceRotation, CollisionProfileName.Name, CollisionShape, OverlapParams, &Delegate)
211     Иначе
213       Вызывает World->AsyncOverlapByChannel(SourceLocation, SourceRotation, CollisionChannel, CollisionShape, OverlapParams, FCollisionResponseParams::DefaultResponseParam, &Delegate)
216 Иначе
218   Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246909"></a>

## UTargetingSelectionTask_AOE::HandleAsyncOverlapComplete

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 222 · function

```
void UTargetingSelectionTask_AOE::HandleAsyncOverlapComplete(const FTraceHandle & InTraceHandle,FOverlapDatum & InOverlapDatum,FTargetingRequestHandle TargetingHandle) const
```

AST · строки 222–239

```
224 Если (TargetingHandle.IsValid())
226   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
227     Вызывает ResetDebugString(TargetingHandle)
229     Если (UTargetingSubsystem::IsTargetingDebugEnabled())
231       Вызывает DebugDrawBoundingVolume(TargetingHandle, FColor::Red, &InOverlapDatum)
235   Вызывает ProcessOverlapResults(TargetingHandle, InOverlapDatum.OutOverlaps)
238 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246910"></a>

## UTargetingSelectionTask_AOE::ProcessOverlapResults

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 241 · function

```
void UTargetingSelectionTask_AOE::ProcessOverlapResults(const FTargetingRequestHandle & TargetingHandle,const TArray<FOverlapResult> & Overlaps) const
```

AST · строки 241–295

```
244 Если (Overlaps.Num() > 0)
246   Объявляет — FTargetingDefaultResultsSet& TargetingResults = FTargetingDefaultResultsSet::FindOrAdd(TargetingHandle);
247   Объявляет — const FVector SourceLocation = GetSourceLocation(TargetingHandle) + GetSourceOffset(TargetingHandle);
248   Перебор — for (const FOverlapResult& OverlapResult : Overlaps)
251     Если (!OverlapResult.GetActor())
253       Переходит к следующей итерации — continue;
257     Если (ShapeType == ETargetingAOEShape::Cylinder)
259       Объявляет — const float RadiusSquared = (HalfExtent.X * HalfExtent.X);
260       Объявляет — const float DistanceSquared = FVector::DistSquared2D(OverlapResult.GetActor()->GetActorLocation(), SourceLocation);
261       Если (DistanceSquared > RadiusSquared)
263         Переходит к следующей итерации — continue;
267     Объявляет — bool bAddResult = true;
268     Перебор — for (const FTargetingDefaultResultData& ResultData : TargetingResults.TargetResults)
270       Если (ResultData.HitResult.GetActor() == OverlapResult.GetActor())
272         Записывает в bAddResult значение false
273         Выходит из ближайшего цикла или switch — break;
277     Если (bAddResult)
279       Объявляет — FTargetingDefaultResultData* ResultData = new(TargetingResults.TargetResults) FTargetingDefaultResultData();
280       Записывает в ResultData->HitResult.HitObjectHandle значение OverlapResult.OverlapObjectHandle
281       Записывает в ResultData->HitResult.Component значение OverlapResult.GetComponent()
282       Записывает в ResultData->HitResult.ImpactPoint значение OverlapResult.GetActor()->GetActorLocation()
283       Записывает в ResultData->HitResult.Location значение OverlapResult.GetActor()->GetActorLocation()
284       Записывает в ResultData->HitResult.bBlockingHit значение OverlapResult.bBlockingHit
285       Записывает в ResultData->HitResult.TraceStart значение SourceLocation
286       Записывает в ResultData->HitResult.Item значение OverlapResult.GetItemIndex()
287       Записывает в ResultData->HitResult.Distance значение FVector::Distance(OverlapResult.GetActor()->GetActorLocation(), SourceLocation)
291   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
292     Вызывает BuildDebugString(TargetingHandle, TargetingResults.TargetResults)
```

<a id="sym-246911"></a>

## UTargetingSelectionTask_AOE::GetSourceLocation_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 297 · function

```
FVector UTargetingSelectionTask_AOE::GetSourceLocation_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 297–310

```
299 Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
301   Если (SourceContext->SourceActor)
303     Возвращает SourceContext->SourceActor->GetActorLocation()
306   Возвращает SourceContext->SourceLocation
309 Возвращает FVector::ZeroVector
```

<a id="sym-246912"></a>

## UTargetingSelectionTask_AOE::GetSourceOffset_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 312 · function

```
FVector UTargetingSelectionTask_AOE::GetSourceOffset_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 312–329

```
315 Если (bUseRelativeOffset)
317   Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
319     Если (const AActor* SourceActor = SourceContext->SourceActor)
321       Возвращает SourceActor->GetActorForwardVector() * DefaultSourceOffset.X + SourceActor->GetActorRightVector() * DefaultSourceOffset.Y + SourceActor->GetActorUpVector() * DefaultSourceOffset.Z
328 Возвращает DefaultSourceOffset
```

<a id="sym-246913"></a>

## UTargetingSelectionTask_AOE::GetSourceRotation_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 331 · function

```
FQuat UTargetingSelectionTask_AOE::GetSourceRotation_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 331–342

```
333 Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
335   Если (SourceContext->SourceActor)
337     Возвращает SourceContext->SourceActor->GetActorQuat()
341 Возвращает FQuat::Identity
```

<a id="sym-246914"></a>

## UTargetingSelectionTask_AOE::GetSourceRotationOffset_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 344 · function

```
FRotator UTargetingSelectionTask_AOE::GetSourceRotationOffset_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 344–347

```
346 Возвращает DefaultSourceRotationOffset
```

<a id="sym-246915"></a>

## UTargetingSelectionTask_AOE::GetCollisionShape

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 349 · function

```
FCollisionShape UTargetingSelectionTask_AOE::GetCollisionShape() const
```

AST · строки 349–367

```
351 Выбор ветви — switch (ShapeType)
353   Ветка ETargetingAOEShape::Box
354     Возвращает FCollisionShape::MakeBox(HalfExtent)
356   Ветка ETargetingAOEShape::Cylinder
357     Возвращает FCollisionShape::MakeBox(HalfExtent)
359   Ветка ETargetingAOEShape::Sphere
360     Возвращает FCollisionShape::MakeSphere(Radius.GetValue())
362   Ветка ETargetingAOEShape::Capsule
363     Возвращает FCollisionShape::MakeCapsule(Radius.GetValue(), HalfHeight.GetValue())
366 Возвращает FCollisionShape()
```

<a id="sym-246916"></a>

## UTargetingSelectionTask_AOE::GetCollisionComponent

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 369 · function

```
const UPrimitiveComponent * UTargetingSelectionTask_AOE::GetCollisionComponent(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 369–389

```
371 Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
373   Если (SourceContext->SourceActor)
375     Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
376     Вызывает SourceContext->SourceActor->GetComponents<UPrimitiveComponent>(PrimitiveComponents)
378     Перебор — for (UPrimitiveComponent* Component : PrimitiveComponents)
380       Если (Component && Component->ComponentHasTag(ComponentTag))
382         Возвращает Component
388 Возвращает nullptr
```

<a id="sym-246917"></a>

## UTargetingSelectionTask_AOE::InitCollisionParams

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 391 · function

```
void UTargetingSelectionTask_AOE::InitCollisionParams(const FTargetingRequestHandle & TargetingHandle,FCollisionQueryParams & OutParams) const
```

AST · строки 391–413

```
393 Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
395   Если (bIgnoreSourceActor && SourceContext->SourceActor)
397     Вызывает OutParams.AddIgnoredActor(SourceContext->SourceActor)
400   Если (bIgnoreInstigatorActor && SourceContext->InstigatorActor)
402     Вызывает OutParams.AddIgnoredActor(SourceContext->InstigatorActor)
407 Если (FCollisionQueryTaskData* FoundOverride = UE::TargetingSystem::TTargetingDataStore<FCollisionQueryTaskData>::Find(TargetingHandle))
409   Вызывает OutParams.AddIgnoredActors(FoundOverride->IgnoredActors)
412 Записывает в OutParams.bTraceComplex значение TargetingSystemCVars::bEnableComplexTracingAOE && bTraceComplex
```

<a id="sym-246918"></a>

## UTargetingSelectionTask_AOE::CanEditChange

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 416 · function

```
bool UTargetingSelectionTask_AOE::CanEditChange(const FProperty * InProperty) const
```

AST · строки 416–454

```
418 Объявляет — bool bCanEdit = Super::CanEditChange(InProperty);
420 Если (bCanEdit && InProperty)
422   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_AOE, CollisionChannel))
424     Возвращает (CollisionProfileName.Name == TEXT("NoCollision") && CollisionObjectTypes.Num() <= 0)
427   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_AOE, CollisionProfileName))
429     Возвращает (CollisionObjectTypes.Num() <= 0)
432   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_AOE, HalfExtent))
434     Возвращает (ShapeType == ETargetingAOEShape::Box || ShapeType == ETargetingAOEShape::Cylinder)
437   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_AOE, Radius))
439     Возвращает (ShapeType == ETargetingAOEShape::Sphere || ShapeType == ETargetingAOEShape::Capsule)
442   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_AOE, HalfHeight))
444     Возвращает (ShapeType == ETargetingAOEShape::Capsule)
447   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_AOE, ComponentTag))
449     Возвращает (ShapeType == ETargetingAOEShape::SourceComponent)
453 Возвращает true
```

<a id="sym-246919"></a>

## UTargetingSelectionTask_AOE::PostEditChangeProperty

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 456 · function

```
void UTargetingSelectionTask_AOE::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 456–472

```
458 Если (PropertyChangedEvent.MemberProperty)
460   Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_AOE, HalfExtent) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_AOE, ShapeType))
464     Если (ShapeType == ETargetingAOEShape::Cylinder)
466       Записывает в HalfExtent.Y значение HalfExtent.X
471 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-246920"></a>

## UTargetingSelectionTask_AOE::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 477 · function

```
void UTargetingSelectionTask_AOE::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

AST · строки 477–496

```
479 Ветка препроцессора — #if WITH_EDITORONLY_DATA
480   Если (UTargetingSubsystem::IsTargetingDebugEnabled())
482     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
483     Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
484     Если (!ScratchPadString.IsEmpty())
486       Если (Info.Canvas)
488         Вызывает Info.Canvas->SetDrawColor(FColor::Yellow)
491       Объявляет — FString TaskString = FString::Printf(TEXT("Results : %s"), *ScratchPadString);
492       Вызывает TargetingSubsystem->DebugLine(Info, TaskString, XOffset, YOffset, MinTextRowsToAdvance)
```

<a id="sym-246921"></a>

## UTargetingSelectionTask_AOE::BuildDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 498 · function

```
void UTargetingSelectionTask_AOE::BuildDebugString(const FTargetingRequestHandle & TargetingHandle,const TArray<FTargetingDefaultResultData> & TargetResults) const
```

AST · строки 498–522

```
500 Ветка препроцессора — #if WITH_EDITORONLY_DATA
501   Если (UTargetingSubsystem::IsTargetingDebugEnabled())
503     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
504     Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
506     Перебор — for (const FTargetingDefaultResultData& TargetData : TargetResults)
508       Если (const AActor* Target = TargetData.HitResult.GetActor())
510         Если (ScratchPadString.IsEmpty())
512           Записывает в ScratchPadString значение FString::Printf(TEXT("%s"), *GetNameSafe(Target))
514         Иначе
516           Обновляет ScratchPadString операцией += с FString::Printf(TEXT(", %s"), *GetNameSafe(Target))
```

<a id="sym-246922"></a>

## UTargetingSelectionTask_AOE::ResetDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_AOE.cpp, строка 524 · function

```
void UTargetingSelectionTask_AOE::ResetDebugString(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 524–531

```
526 Ветка препроцессора — #if WITH_EDITORONLY_DATA
527   Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
528   Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
529   Вызывает ScratchPadString.Reset()
```

<a id="sym-246923"></a>

## UTargetingSelectionTask_SourceActor::UTargetingSelectionTask_SourceActor

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_SourceActor.cpp, строка 14 · function

```
UTargetingSelectionTask_SourceActor::UTargetingSelectionTask_SourceActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-246924"></a>

## UTargetingSelectionTask_SourceActor::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_SourceActor.cpp, строка 19 · function

```
void UTargetingSelectionTask_SourceActor::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 19–64

```
21 Вызывает Super::Execute(TargetingHandle)
23 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Executing)
25 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
26   Вызывает ResetSourceActorDebugString(TargetingHandle)
29 Если (TargetingHandle.IsValid())
31   Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
33     Если (SourceContext->SourceActor)
35       Объявляет — bool AddSourceActor = true;
37       Объявляет — FTargetingDefaultResultsSet& Results = FTargetingDefaultResultsSet::FindOrAdd(TargetingHandle);
38       Перебор — for (const FTargetingDefaultResultData& ResultData : Results.TargetResults)
40         Если (ResultData.HitResult.GetActor() == SourceContext->SourceActor)
42           Записывает в AddSourceActor значение false
43           Выходит из ближайшего цикла или switch — break;
47       Если (AddSourceActor)
49         Объявляет — FTargetingDefaultResultData* ResultData = new(Results.TargetResults) FTargetingDefaultResultData();
50         Записывает в ResultData->HitResult.HitObjectHandle значение FActorInstanceHandle(SourceContext->SourceActor)
51         Записывает в ResultData->HitResult.Location значение SourceContext->SourceActor->GetActorLocation()
52         Записывает в ResultData->HitResult.Distance значение 0.0f
53         Записывает в ResultData->HitResult.Time значение 0.f
56       Ветка препроцессора — #if ENABLE_DRAW_DEBUG
57         Вызывает AddSourceActorDebugString(TargetingHandle, SourceContext->SourceActor)
63 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246925"></a>

## UTargetingSelectionTask_SourceActor::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_SourceActor.cpp, строка 68 · function

```
void UTargetingSelectionTask_SourceActor::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

AST · строки 68–87

```
70 Ветка препроцессора — #if WITH_EDITORONLY_DATA
71   Если (UTargetingSubsystem::IsTargetingDebugEnabled())
73     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
74     Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
75     Если (!ScratchPadString.IsEmpty())
77       Если (Info.Canvas)
79         Вызывает Info.Canvas->SetDrawColor(FColor::Yellow)
82       Объявляет — FString TaskString = FString::Printf(TEXT(": %s"), *ScratchPadString);
83       Вызывает TargetingSubsystem->DebugLine(Info, TaskString, XOffset, YOffset, MinTextRowsToAdvance)
```

<a id="sym-246926"></a>

## UTargetingSelectionTask_SourceActor::AddSourceActorDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_SourceActor.cpp, строка 89 · function

```
void UTargetingSelectionTask_SourceActor::AddSourceActorDebugString(const FTargetingRequestHandle & TargetingHandle,const AActor * SourceActor) const
```

AST · строки 89–100

```
91 Ветка препроцессора — #if WITH_EDITORONLY_DATA
92   Если (SourceActor && UTargetingSubsystem::IsTargetingDebugEnabled())
94     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
95     Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
97     Записывает в ScratchPadString значение FString::Printf(TEXT("%s"), *GetNameSafe(SourceActor))
```

<a id="sym-246927"></a>

## UTargetingSelectionTask_SourceActor::ResetSourceActorDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_SourceActor.cpp, строка 102 · function

```
void UTargetingSelectionTask_SourceActor::ResetSourceActorDebugString(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 102–109

```
104 Ветка препроцессора — #if WITH_EDITORONLY_DATA
105   Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
106   Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
107   Вызывает ScratchPadString.Reset()
```

<a id="sym-246928"></a>

## UTargetingSelectionTask_Trace::UTargetingSelectionTask_Trace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 21 · function

```
UTargetingSelectionTask_Trace::UTargetingSelectionTask_Trace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–28

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в bMultiTrace значение true
25 Записывает в bComplexTrace значение false
26 Записывает в bIgnoreSourceActor значение false
27 Записывает в bIgnoreInstigatorActor значение false
```

<a id="sym-246929"></a>

## UTargetingSelectionTask_Trace::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 30 · function

```
void UTargetingSelectionTask_Trace::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 30–44

```
32 Вызывает Super::Execute(TargetingHandle)
34 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Executing)
36 Если (IsAsyncTargetingRequest(TargetingHandle))
38   Вызывает ExecuteAsyncTrace(TargetingHandle)
40 Иначе
42   Вызывает ExecuteImmediateTrace(TargetingHandle)
```

<a id="sym-246930"></a>

## UTargetingSelectionTask_Trace::GetSourceLocation_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 46 · function

```
FVector UTargetingSelectionTask_Trace::GetSourceLocation_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 46–59

```
48 Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
50   Если (SourceContext->SourceActor)
52     Возвращает SourceContext->SourceActor->GetActorLocation()
55   Возвращает SourceContext->SourceLocation
58 Возвращает FVector::ZeroVector
```

<a id="sym-246931"></a>

## UTargetingSelectionTask_Trace::GetSourceOffset_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 61 · function

```
FVector UTargetingSelectionTask_Trace::GetSourceOffset_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 61–64

```
63 Возвращает DefaultSourceOffset
```

<a id="sym-246932"></a>

## UTargetingSelectionTask_Trace::GetTraceDirection_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 66 · function

```
FVector UTargetingSelectionTask_Trace::GetTraceDirection_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 66–89

```
68 Если (ExplicitTraceDirection != FVector::ZeroVector)
70   Возвращает ExplicitTraceDirection
73 Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
75   Если (SourceContext->SourceActor)
77     Если (APawn* Pawn = Cast<APawn>(SourceContext->SourceActor))
79       Возвращает Pawn->GetControlRotation().Vector()
81     Иначе
83       Возвращает SourceContext->SourceActor->GetActorForwardVector()
88 Возвращает FVector::ZeroVector
```

<a id="sym-246933"></a>

## UTargetingSelectionTask_Trace::GetTraceLength_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 91 · function

```
float UTargetingSelectionTask_Trace::GetTraceLength_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

Возвращает результат DefaultTraceLength.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает DefaultTraceLength.GetValue()
```

<a id="sym-246934"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceRadius_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 96 · function

```
float UTargetingSelectionTask_Trace::GetSweptTraceRadius_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

Возвращает результат DefaultSweptTraceRadius.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает DefaultSweptTraceRadius.GetValue()
```

<a id="sym-246935"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceCapsuleHalfHeight_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 101 · function

```
float UTargetingSelectionTask_Trace::GetSweptTraceCapsuleHalfHeight_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

Возвращает результат DefaultSweptTraceCapsuleHalfHeight.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает DefaultSweptTraceCapsuleHalfHeight.GetValue()
```

<a id="sym-246936"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceBoxHalfExtents_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 106 · function

```
FVector UTargetingSelectionTask_Trace::GetSweptTraceBoxHalfExtents_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 106–109

```
108 Возвращает FVector(DefaultSweptTraceBoxHalfExtentX.GetValue(), DefaultSweptTraceBoxHalfExtentY.GetValue(), DefaultSweptTraceBoxHalfExtentZ.GetValue())
```

<a id="sym-246937"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceRotation_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 111 · function

```
FRotator UTargetingSelectionTask_Trace::GetSweptTraceRotation_Implementation(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 111–114

```
113 Возвращает DefaultSweptTraceRotation
```

<a id="sym-246938"></a>

## UTargetingSelectionTask_Trace::GetAdditionalActorsToIgnore_Implementation

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 116 · function

```
void UTargetingSelectionTask_Trace::GetAdditionalActorsToIgnore_Implementation(const FTargetingRequestHandle & TargetingHandle,TArray<AActor * > & OutAdditionalActorsToIgnore) const
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-246939"></a>

## UTargetingSelectionTask_Trace::GetSweptTraceQuat

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 120 · function

```
FQuat UTargetingSelectionTask_Trace::GetSweptTraceQuat(const FVector & TraceDirection,const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 120–125

```
122 Объявляет — const FQuat AbsoluteQuat = TraceDirection.ToOrientationQuat();
123 Объявляет — const FQuat RelativeQuat = GetSweptTraceRotation(TargetingHandle).Quaternion();
124 Возвращает AbsoluteQuat * RelativeQuat
```

<a id="sym-246940"></a>

## UTargetingSelectionTask_Trace::ExecuteImmediateTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 127 · function

```
void UTargetingSelectionTask_Trace::ExecuteImmediateTrace(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 127–235

```
129 Если (UWorld* World = GetSourceContextWorld(TargetingHandle))
131   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
132     Вызывает ResetTraceResultsDebugString(TargetingHandle)
135   Объявляет — const FVector Direction = GetTraceDirection(TargetingHandle).GetSafeNormal();
136   Объявляет — const FVector Start = (GetSourceLocation(TargetingHandle) + GetSourceOffset(TargetingHandle));
137   Объявляет — const FVector End = Start + (Direction * GetTraceLength(TargetingHandle));
140   Объявляет — FQuat OrientationQuat = FQuat::Identity;
141   Если (TraceType != ETargetingTraceType::Line && TraceType != ETargetingTraceType::Sphere)
143     Записывает в OrientationQuat значение GetSweptTraceQuat(Direction, TargetingHandle)
146   Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(ExecuteImmediateTrace), bComplexTrace);
147   Вызывает InitCollisionParams(TargetingHandle, Params)
149   Объявляет — FCollisionShape CollisionShape;
150   Выбор ветви — switch (TraceType)
152     Ветка ETargetingTraceType::Sphere
153       Записывает в CollisionShape значение FCollisionShape::MakeSphere(GetSweptTraceRadius(TargetingHandle))
154       Выходит из ближайшего цикла или switch — break;
155     Ветка ETargetingTraceType::Capsule
157       Объявляет — const FVector CapsuleShapeVector = FVector(0.0f, GetSweptTraceRadius(TargetingHandle), GetSweptTraceCapsuleHalfHeight(TargetingHandle));
158       Записывает в CollisionShape значение FCollisionShape::MakeCapsule(CapsuleShapeVector)
160       Выходит из ближайшего цикла или switch — break;
161     Ветка ETargetingTraceType::Box
162       Записывает в CollisionShape значение FCollisionShape::MakeBox(GetSweptTraceBoxHalfExtents(TargetingHandle))
163       Выходит из ближайшего цикла или switch — break;
166   Объявляет — bool bHasBlockingHit = false;
167   Объявляет — TArray<FHitResult> Hits;
169   Если (!bMultiTrace)
172     Вызывает Hits.SetNum(1)
175   Если (CollisionProfileName.Name != TEXT("NoCollision"))
177     Если (TraceType == ETargetingTraceType::Line)
179       Если (bMultiTrace)
181         Записывает в bHasBlockingHit значение World->LineTraceMultiByProfile(Hits, Start, End, CollisionProfileName.Name, Params)
183       Иначе
185         Записывает в bHasBlockingHit значение World->LineTraceSingleByProfile(Hits[0], Start, End, CollisionProfileName.Name, Params)
188     Иначе
190       Если (bMultiTrace)
192         Записывает в bHasBlockingHit значение World->SweepMultiByProfile(Hits, Start, End, OrientationQuat, CollisionProfileName.Name, CollisionShape, Params)
194       Иначе
196         Записывает в bHasBlockingHit значение World->SweepSingleByProfile(Hits[0], Start, End, OrientationQuat, CollisionProfileName.Name, CollisionShape, Params)
200   Иначе
202     Объявляет — const ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(TraceChannel);
203     Если (TraceType == ETargetingTraceType::Line)
205       Если (bMultiTrace)
207         Записывает в bHasBlockingHit значение World->LineTraceMultiByChannel(Hits, Start, End, CollisionChannel, Params)
209       Иначе
211         Записывает в bHasBlockingHit значение World->LineTraceSingleByChannel(Hits[0], Start, End, CollisionChannel, Params)
214     Иначе
216       Если (bMultiTrace)
218         Записывает в bHasBlockingHit значение World->SweepMultiByChannel(Hits, Start, End, OrientationQuat, CollisionChannel, CollisionShape, Params)
220       Иначе
222         Записывает в bHasBlockingHit значение World->SweepSingleByChannel(Hits[0], Start, End, OrientationQuat, CollisionChannel, CollisionShape, Params)
227   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
228     Вызывает DrawDebugTrace(TargetingHandle, Start, End, OrientationQuat, bHasBlockingHit, Hits)
231   Вызывает ProcessHitResults(TargetingHandle, Hits)
234 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246941"></a>

## UTargetingSelectionTask_Trace::ExecuteAsyncTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 237 · function

```
void UTargetingSelectionTask_Trace::ExecuteAsyncTrace(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 237–311

```
239 Если (UWorld* World = GetSourceContextWorld(TargetingHandle))
241   Объявляет — AActor* SourceActor = nullptr;
242   Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
244     Записывает в SourceActor значение SourceContext->SourceActor
246   Объявляет — const FVector Direction = GetTraceDirection(TargetingHandle).GetSafeNormal();
247   Объявляет — const FVector Start = (GetSourceLocation(TargetingHandle) + GetSourceOffset(TargetingHandle));
248   Объявляет — const FVector End = Start + (Direction * GetTraceLength(TargetingHandle));
251   Объявляет — FQuat OrientationQuat = FQuat::Identity;
252   Если (TraceType != ETargetingTraceType::Line && TraceType != ETargetingTraceType::Sphere)
254     Записывает в OrientationQuat значение GetSweptTraceQuat(Direction, TargetingHandle)
257   Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(ExecuteAsyncTrace), bComplexTrace);
258   Вызывает InitCollisionParams(TargetingHandle, Params)
260   Объявляет — FTraceDelegate Delegate = FTraceDelegate::CreateUObject(this, &UTargetingSelectionTask_Trace::HandleAsyncTraceComplete, TargetingHandle);
261   Если (CollisionProfileName.Name != TEXT("NoCollision"))
263     Выбор ветви — switch (TraceType)
265       Ветка ETargetingTraceType::Sphere
266         Вызывает World->AsyncSweepByProfile(EAsyncTraceType::Multi, Start, End, FQuat::Identity, CollisionProfileName.Name, FCollisionShape::MakeSphere(GetSweptTraceRadius(TargetingHandle)), Params, &Delegate)
267         Выходит из ближайшего цикла или switch — break;
268       Ветка ETargetingTraceType::Capsule
270         Объявляет — const FVector CapsuleShapeVector = FVector(0.0f, GetSweptTraceRadius(TargetingHandle), GetSweptTraceCapsuleHalfHeight(TargetingHandle));
271         Вызывает World->AsyncSweepByProfile(EAsyncTraceType::Multi, Start, End, OrientationQuat, CollisionProfileName.Name, FCollisionShape::MakeCapsule(CapsuleShapeVector), Params, &Delegate)
273         Выходит из ближайшего цикла или switch — break;
274       Ветка ETargetingTraceType::Box
275         Вызывает World->AsyncSweepByProfile(EAsyncTraceType::Multi, Start, End, OrientationQuat, CollisionProfileName.Name, FCollisionShape::MakeBox(GetSweptTraceBoxHalfExtents(TargetingHandle)), Params, &Delegate)
276         Выходит из ближайшего цикла или switch — break;
277       Ветка default
278       Ветка ETargetingTraceType::Line
279         Вызывает World->AsyncLineTraceByProfile(EAsyncTraceType::Multi, Start, End, CollisionProfileName.Name, Params, &Delegate)
280         Выходит из ближайшего цикла или switch — break;
283   Иначе
285     Объявляет — const ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(TraceChannel);
286     Выбор ветви — switch (TraceType)
288       Ветка ETargetingTraceType::Sphere
289         Вызывает World->AsyncSweepByChannel(EAsyncTraceType::Multi, Start, End, FQuat::Identity, CollisionChannel, FCollisionShape::MakeSphere(GetSweptTraceRadius(TargetingHandle)), Params, FCollisionResponseParams::DefaultResponseParam, &Delegate)
290         Выходит из ближайшего цикла или switch — break;
291       Ветка ETargetingTraceType::Capsule
293         Объявляет — const FVector CapsuleShapeVector = FVector(0.0f, GetSweptTraceRadius(TargetingHandle), GetSweptTraceCapsuleHalfHeight(TargetingHandle));
294         Вызывает World->AsyncSweepByChannel(EAsyncTraceType::Multi, Start, End, OrientationQuat, CollisionChannel, FCollisionShape::MakeCapsule(CapsuleShapeVector), Params, FCollisionResponseParams::DefaultResponseParam, &Delegate)
296         Выходит из ближайшего цикла или switch — break;
297       Ветка ETargetingTraceType::Box
298         Вызывает World->AsyncSweepByChannel(EAsyncTraceType::Multi, Start, End, OrientationQuat, CollisionChannel, FCollisionShape::MakeBox(GetSweptTraceBoxHalfExtents(TargetingHandle)), Params, FCollisionResponseParams::DefaultResponseParam, &Delegate)
299         Выходит из ближайшего цикла или switch — break;
300       Ветка default
301       Ветка ETargetingTraceType::Line
302         Вызывает World->AsyncLineTraceByChannel(EAsyncTraceType::Multi, Start, End, CollisionChannel, Params, FCollisionResponseParams::DefaultResponseParam, &Delegate)
303         Выходит из ближайшего цикла или switch — break;
307 Иначе
309   Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246942"></a>

## UTargetingSelectionTask_Trace::HandleAsyncTraceComplete

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 313 · function

```
void UTargetingSelectionTask_Trace::HandleAsyncTraceComplete(const FTraceHandle & InTraceHandle,FTraceDatum & InTraceDatum,FTargetingRequestHandle TargetingHandle) const
```

AST · строки 313–339

```
315 Если (TargetingHandle.IsValid())
317   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
318     Вызывает ResetTraceResultsDebugString(TargetingHandle)
321     Объявляет — bool bHasBlockingHit = false;
322     Перебор — for (const FHitResult& HitResult : InTraceDatum.OutHits)
324       Если (HitResult.bBlockingHit)
326         Записывает в bHasBlockingHit значение true
327         Выходит из ближайшего цикла или switch — break;
331     Вызывает DrawDebugTrace(TargetingHandle, InTraceDatum.Start, InTraceDatum.End, InTraceDatum.Rot, bHasBlockingHit, InTraceDatum.OutHits)
335   Вызывает ProcessHitResults(TargetingHandle, InTraceDatum.OutHits)
338 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246943"></a>

## UTargetingSelectionTask_Trace::ProcessHitResults

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 341 · function

```
void UTargetingSelectionTask_Trace::ProcessHitResults(const FTargetingRequestHandle & TargetingHandle,const TArray<FHitResult> & Hits) const
```

AST · строки 341–374

```
343 Если (TargetingHandle.IsValid() && Hits.Num() > 0)
345   Объявляет — FTargetingDefaultResultsSet& TargetingResults = FTargetingDefaultResultsSet::FindOrAdd(TargetingHandle);
346   Перебор — for (const FHitResult& HitResult : Hits)
348     Если (!HitResult.GetActor())
350       Переходит к следующей итерации — continue;
353     Объявляет — bool bAddResult = true;
354     Перебор — for (const FTargetingDefaultResultData& ResultData : TargetingResults.TargetResults)
356       Если (ResultData.HitResult.GetActor() == HitResult.GetActor())
358         Записывает в bAddResult значение false
359         Выходит из ближайшего цикла или switch — break;
363     Если (bAddResult)
365       Объявляет — FTargetingDefaultResultData* ResultData = new(TargetingResults.TargetResults) FTargetingDefaultResultData();
366       Записывает в ResultData->HitResult значение HitResult
370   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
371     Вызывает BuildTraceResultsDebugString(TargetingHandle, TargetingResults.TargetResults)
```

<a id="sym-246944"></a>

## UTargetingSelectionTask_Trace::InitCollisionParams

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 376 · function

```
void UTargetingSelectionTask_Trace::InitCollisionParams(const FTargetingRequestHandle & TargetingHandle,FCollisionQueryParams & OutParams) const
```

AST · строки 376–398

```
378 Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
380   Если (bIgnoreSourceActor && SourceContext->SourceActor)
382     Вызывает OutParams.AddIgnoredActor(SourceContext->SourceActor)
385   Если (bIgnoreInstigatorActor && SourceContext->InstigatorActor)
387     Вызывает OutParams.AddIgnoredActor(SourceContext->InstigatorActor)
390   Объявляет — TArray<AActor*> AdditionalActorsToIgnoreArray;
391   Вызывает GetAdditionalActorsToIgnore(TargetingHandle, AdditionalActorsToIgnoreArray)
393   Если (AdditionalActorsToIgnoreArray.Num() > 0)
395     Вызывает OutParams.AddIgnoredActors(AdditionalActorsToIgnoreArray)
```

<a id="sym-246945"></a>

## UTargetingSelectionTask_Trace::CanEditChange

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 401 · function

```
bool UTargetingSelectionTask_Trace::CanEditChange(const FProperty * InProperty) const
```

AST · строки 401–437

```
403 Объявляет — bool bCanEdit = Super::CanEditChange(InProperty);
405 Если (bCanEdit && InProperty)
407   Объявляет — const FName PropertyName = InProperty->GetFName();
408   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_Trace, DefaultSweptTraceRadius))
410     Возвращает (TraceType == ETargetingTraceType::Sphere || TraceType == ETargetingTraceType::Capsule)
413   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_Trace, DefaultSweptTraceCapsuleHalfHeight))
415     Возвращает (TraceType == ETargetingTraceType::Capsule)
418   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_Trace, DefaultSweptTraceBoxHalfExtentX) || PropertyName == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_Trace, DefaultSweptTraceBoxHalfExtentY) || PropertyName == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_Trace, DefaultSweptTraceBoxHalfExtentZ))
422     Возвращает (TraceType == ETargetingTraceType::Box)
425   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_Trace, DefaultSweptTraceRotation))
427     Возвращает (TraceType == ETargetingTraceType::Capsule || TraceType == ETargetingTraceType::Box)
430   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTargetingSelectionTask_Trace, TraceChannel))
432     Возвращает (CollisionProfileName.Name == TEXT("NoCollision"))
436 Возвращает true
```

<a id="sym-246946"></a>

## UTargetingSelectionTask_Trace::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 441 · function

```
void UTargetingSelectionTask_Trace::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

AST · строки 441–460

```
443 Ветка препроцессора — #if WITH_EDITORONLY_DATA
444   Если (UTargetingSubsystem::IsTargetingDebugEnabled())
446     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
447     Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
448     Если (!ScratchPadString.IsEmpty())
450       Если (Info.Canvas)
452         Вызывает Info.Canvas->SetDrawColor(FColor::Yellow)
455       Объявляет — FString TaskString = FString::Printf(TEXT("Results : %s"), *ScratchPadString);
456       Вызывает TargetingSubsystem->DebugLine(Info, TaskString, XOffset, YOffset, MinTextRowsToAdvance)
```

<a id="sym-246947"></a>

## UTargetingSelectionTask_Trace::DrawDebugTrace

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 462 · function

```
void UTargetingSelectionTask_Trace::DrawDebugTrace(const FTargetingRequestHandle TargetingHandle,const FVector & StartLocation,const FVector & EndLocation,const FQuat & OrientationQuat,const bool bHit,const TArray<FHitResult> & Hits) const
```

AST · строки 462–490

```
464 Если (UTargetingSubsystem::IsTargetingDebugEnabled())
466   Если (UWorld* World = GetSourceContextWorld(TargetingHandle))
468     Объявляет — const float DrawTime = UTargetingSubsystem::GetOverrideTargetingLifeTime();
469     Объявляет — const EDrawDebugTrace::Type DrawDebugType = DrawTime <= 0.0f ? EDrawDebugTrace::Type::ForOneFrame : EDrawDebugTrace::Type::ForDuration;
470     Объявляет — const FLinearColor TraceColor = FLinearColor::Red;
471     Объявляет — const FLinearColor TraceHitColor = FLinearColor::Green;
472     Выбор ветви — switch (TraceType)
474       Ветка ETargetingTraceType::Sphere
475         Вызывает DrawDebugSphereTraceMulti(World, StartLocation, EndLocation, GetSweptTraceRadius(TargetingHandle), DrawDebugType, bHit, Hits, TraceColor, TraceHitColor, DrawTime)
476         Выходит из ближайшего цикла или switch — break;
477       Ветка ETargetingTraceType::Capsule
478         Вызывает DrawDebugCapsuleTraceMulti(World, StartLocation, EndLocation, GetSweptTraceRadius(TargetingHandle), GetSweptTraceCapsuleHalfHeight(TargetingHandle), OrientationQuat.Rotator(), DrawDebugType, bHit, Hits, TraceColor, TraceHitColor, DrawTime)
479         Выходит из ближайшего цикла или switch — break;
480       Ветка ETargetingTraceType::Box
481         Вызывает DrawDebugBoxTraceMulti(World, StartLocation, EndLocation, GetSweptTraceBoxHalfExtents(TargetingHandle), OrientationQuat.Rotator(), DrawDebugType, bHit, Hits, TraceColor, TraceHitColor, DrawTime)
482         Выходит из ближайшего цикла или switch — break;
483       Ветка default
484       Ветка ETargetingTraceType::Line
485         Вызывает DrawDebugLineTraceMulti(World, StartLocation, EndLocation, DrawDebugType, bHit, Hits, TraceColor, TraceHitColor, DrawTime)
486         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-246948"></a>

## UTargetingSelectionTask_Trace::BuildTraceResultsDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 492 · function

```
void UTargetingSelectionTask_Trace::BuildTraceResultsDebugString(const FTargetingRequestHandle & TargetingHandle,const TArray<FTargetingDefaultResultData> & TargetResults) const
```

AST · строки 492–516

```
494 Ветка препроцессора — #if WITH_EDITORONLY_DATA
495   Если (UTargetingSubsystem::IsTargetingDebugEnabled())
497     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
498     Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
500     Перебор — for (const FTargetingDefaultResultData& TargetData : TargetResults)
502       Если (const AActor* Target = TargetData.HitResult.GetActor())
504         Если (ScratchPadString.IsEmpty())
506           Записывает в ScratchPadString значение FString::Printf(TEXT("%s"), *GetNameSafe(Target))
508         Иначе
510           Обновляет ScratchPadString операцией += с FString::Printf(TEXT(", %s"), *GetNameSafe(Target))
```

<a id="sym-246949"></a>

## UTargetingSelectionTask_Trace::ResetTraceResultsDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSelectionTask_Trace.cpp, строка 518 · function

```
void UTargetingSelectionTask_Trace::ResetTraceResultsDebugString(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 518–525

```
520 Ветка препроцессора — #if WITH_EDITORONLY_DATA
521   Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
522   Объявляет — FString& ScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(GetNameSafe(this));
523   Вызывает ScratchPadString.Reset()
```

<a id="sym-246950"></a>

## UTargetingSortTask_Base::UTargetingSortTask_Base

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSortTask_Base.cpp, строка 21 · function

```
UTargetingSortTask_Base::UTargetingSortTask_Base(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–26

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в bAscending значение true
25 Записывает в bStableSort значение false
```

<a id="sym-246951"></a>

## UTargetingSortTask_Base::GetScoreForTarget

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSortTask_Base.cpp, строка 28 · function

```
float UTargetingSortTask_Base::GetScoreForTarget(const FTargetingRequestHandle & TargetingHandle,const FTargetingDefaultResultData & TargetData) const
```

AST · строки 28–31

```
30 Возвращает 0.f
```

<a id="sym-246952"></a>

## UTargetingSortTask_Base::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSortTask_Base.cpp, строка 33 · function

```
void UTargetingSortTask_Base::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 33–99

```
35 Вызывает Super::Execute(TargetingHandle)
37 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Executing)
39 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
40   Вызывает ResetSortDebugStrings(TargetingHandle)
43 Если (TargetingHandle.IsValid())
45   Если (FTargetingDefaultResultsSet* ResultData = FTargetingDefaultResultsSet::Find(TargetingHandle))
47     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
48       Вызывает BuildPreSortDebugString(TargetingHandle, ResultData->TargetResults)
51     Объявляет — const int32 NumTargets = ResultData->TargetResults.Num();
55     Объявляет — float HighestScore = 0.f;
56     Объявляет — TArray<float> RawScores;
57     Перебор — for (const FTargetingDefaultResultData& TargetResult : ResultData->TargetResults)
59       Объявляет — const float RawScore = GetScoreForTarget(TargetingHandle, TargetResult);
60       Вызывает RawScores.Add(RawScore)
61       Записывает в HighestScore значение FMath::Max(HighestScore, RawScore)
64     Если (ensureMsgf(NumTargets == RawScores.Num(), TEXT("The cached raw scores should be the same size as the number of targets!")))
67       Цикл — for (int32 TargetIterator = 0; TargetIterator < NumTargets; ++TargetIterator)
69         Объявляет — FTargetingDefaultResultData& TargetResult = ResultData->TargetResults[TargetIterator];
72         Объявляет — float SortingMultiplier = bAscending ? 1.f : -1.f;
73         Обновляет TargetResult.Score операцией += с UKismetMathLibrary::SafeDivide(RawScores[TargetIterator], HighestScore) * SortingMultiplier
77     Объявляет — auto ByScore = [](const FTargetingDefaultResultData& Lhs, const FTargetingDefaultResultData& Rhs) { return Lhs.Score < Rhs.Score; };
83     Если (bStableSort)
85       Вызывает ResultData->TargetResults.StableSort(ByScore)
87     Иначе
89       Вызывает ResultData->TargetResults.Sort(ByScore)
92     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
93       Вызывает BuildPostSortDebugString(TargetingHandle, ResultData->TargetResults)
98 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Completed)
```

<a id="sym-246953"></a>

## UTargetingSortTask_Base::Execute::__anon948c1d4f0102

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSortTask_Base.cpp, строка 78 · function

```
UTargetingSortTask_Base::Execute::__anon948c1d4f0102(const FTargetingDefaultResultData& Lhs, const FTargetingDefaultResultData& Rhs)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — []
79 Возвращает Lhs.Score < Rhs.Score
```

<a id="sym-246954"></a>

## UTargetingSortTask_Base::DrawDebug

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSortTask_Base.cpp, строка 104 · function

```
void UTargetingSortTask_Base::DrawDebug(UTargetingSubsystem * TargetingSubsystem,FTargetingDebugInfo & Info,const FTargetingRequestHandle & TargetingHandle,float XOffset,float YOffset,int32 MinTextRowsToAdvance) const
```

AST · строки 104–127

```
106 Ветка препроцессора — #if WITH_EDITORONLY_DATA
107   Если (TargetingSubsystem && UTargetingSubsystem::IsTargetingDebugEnabled())
109     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
110     Объявляет — const FString& PreSortScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(SortTaskConstants::PreSortPrefix + GetNameSafe(this));
111     Объявляет — const FString& PostSortScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(SortTaskConstants::PostSortPrefix + GetNameSafe(this));
112     Если (!PreSortScratchPadString.IsEmpty() && !PostSortScratchPadString.IsEmpty())
114       Если (Info.Canvas)
116         Вызывает Info.Canvas->SetDrawColor(FColor::Yellow)
119       Объявляет — FString TaskString = FString::Printf(TEXT("Initial : %s"), *PreSortScratchPadString);
120       Вызывает TargetingSubsystem->DebugLine(Info, TaskString, XOffset, YOffset, MinTextRowsToAdvance)
122       Записывает в TaskString значение FString::Printf(TEXT("Sorted : %s"), *PostSortScratchPadString)
123       Вызывает TargetingSubsystem->DebugLine(Info, TaskString, XOffset, YOffset, MinTextRowsToAdvance)
```

<a id="sym-246955"></a>

## UTargetingSortTask_Base::BuildPreSortDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSortTask_Base.cpp, строка 129 · function

```
void UTargetingSortTask_Base::BuildPreSortDebugString(const FTargetingRequestHandle & TargetingHandle,const TArray<FTargetingDefaultResultData> & TargetResults) const
```

AST · строки 129–153

```
131 Ветка препроцессора — #if WITH_EDITORONLY_DATA
132   Если (UTargetingSubsystem::IsTargetingDebugEnabled())
134     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
135     Объявляет — FString& PreSortScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(SortTaskConstants::PreSortPrefix + GetNameSafe(this));
137     Перебор — for (const FTargetingDefaultResultData& TargetData : TargetResults)
139       Если (const AActor* Target = TargetData.HitResult.GetActor())
141         Если (PreSortScratchPadString.IsEmpty())
143           Записывает в PreSortScratchPadString значение *GetNameSafe(Target)
145         Иначе
147           Обновляет PreSortScratchPadString операцией += с FString::Printf(TEXT(", %s"), *GetNameSafe(Target))
```

<a id="sym-246956"></a>

## UTargetingSortTask_Base::BuildPostSortDebugString

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSortTask_Base.cpp, строка 155 · function

```
void UTargetingSortTask_Base::BuildPostSortDebugString(const FTargetingRequestHandle & TargetingHandle,const TArray<FTargetingDefaultResultData> & TargetResults) const
```

AST · строки 155–179

```
157 Ветка препроцессора — #if WITH_EDITORONLY_DATA
158   Если (UTargetingSubsystem::IsTargetingDebugEnabled())
160     Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
161     Объявляет — FString& PostSortScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(SortTaskConstants::PostSortPrefix + GetNameSafe(this));
163     Перебор — for (const FTargetingDefaultResultData& TargetData : TargetResults)
165       Если (const AActor* Target = TargetData.HitResult.GetActor())
167         Если (PostSortScratchPadString.IsEmpty())
169           Записывает в PostSortScratchPadString значение *GetNameSafe(Target)
171         Иначе
173           Обновляет PostSortScratchPadString операцией += с FString::Printf(TEXT(", %s"), *GetNameSafe(Target))
```

<a id="sym-246957"></a>

## UTargetingSortTask_Base::ResetSortDebugStrings

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingSortTask_Base.cpp, строка 181 · function

```
void UTargetingSortTask_Base::ResetSortDebugStrings(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 181–191

```
183 Ветка препроцессора — #if WITH_EDITORONLY_DATA
184   Объявляет — FTargetingDebugData& DebugData = FTargetingDebugData::FindOrAdd(TargetingHandle);
185   Объявляет — FString& PreSortScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(SortTaskConstants::PreSortPrefix + GetNameSafe(this));
186   Вызывает PreSortScratchPadString.Reset()
188   Объявляет — FString& PostSortScratchPadString = DebugData.DebugScratchPadStrings.FindOrAdd(SortTaskConstants::PostSortPrefix + GetNameSafe(this));
189   Вызывает PostSortScratchPadString.Reset()
```

<a id="sym-246958"></a>

## UTargetingTask::UTargetingTask

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingTask.cpp, строка 11 · function

```
UTargetingTask::UTargetingTask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-246959"></a>

## UTargetingTask::Init

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingTask.cpp, строка 16 · function

```
void UTargetingTask::Init(const FTargetingRequestHandle & TargetingHandle) const
```

Передаёт управление SetTaskAsyncState с аргументами TargetingHandle, ETargetingTaskAsyncState::Initialized. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает SetTaskAsyncState(TargetingHandle, ETargetingTaskAsyncState::Initialized)
```

<a id="sym-246960"></a>

## UTargetingTask::Execute

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingTask.cpp, строка 21 · function

```
void UTargetingTask::Execute(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-246961"></a>

## UTargetingTask::CancelAsync

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingTask.cpp, строка 25 · function

```
void UTargetingTask::CancelAsync() const
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-246962"></a>

## UTargetingTask::IsAsyncTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingTask.cpp, строка 29 · function

```
bool UTargetingTask::IsAsyncTargetingRequest(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 29–37

```
31 Если (FTargetingAsyncTaskData* AsyncStateData = FTargetingAsyncTaskData::Find(TargetingHandle))
33   Возвращает AsyncStateData->bAsyncRequest
36 Возвращает false
```

<a id="sym-246963"></a>

## UTargetingTask::SetTaskAsyncState

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingTask.cpp, строка 39 · function

```
void UTargetingTask::SetTaskAsyncState(const FTargetingRequestHandle & TargetingHandle,ETargetingTaskAsyncState AsyncState) const
```

AST · строки 39–58

```
41 Если (FTargetingAsyncTaskData* AsyncStateData = FTargetingAsyncTaskData::Find(TargetingHandle))
43   Если (AsyncStateData->bAsyncRequest)
45     Если (const FTargetingTaskSet** PtrToTaskSet = FTargetingTaskSet::Find(TargetingHandle))
47       Если (const FTargetingTaskSet* TaskSet = (*PtrToTaskSet))
49         Объявляет — const int32 CurrentTaskIndex = AsyncStateData->CurrentAsyncTaskIndex;
50         Если (this == TaskSet->Tasks[CurrentTaskIndex])
52           Записывает в AsyncStateData->CurrentAsyncTaskState значение AsyncState
```

<a id="sym-246964"></a>

## UTargetingTask::GetTaskAsyncState

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingTask.cpp, строка 60 · function

```
ETargetingTaskAsyncState UTargetingTask::GetTaskAsyncState(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 60–81

```
62 Если (FTargetingAsyncTaskData* AsyncStateData = FTargetingAsyncTaskData::Find(TargetingHandle))
64   Если (AsyncStateData->bAsyncRequest)
66     Если (const FTargetingTaskSet** PtrToTaskSet = FTargetingTaskSet::Find(TargetingHandle))
68       Если (const FTargetingTaskSet* TaskSet = (*PtrToTaskSet))
70         Объявляет — const int32 CurrentTaskIndex = AsyncStateData->CurrentAsyncTaskIndex;
71         Если (this == TaskSet->Tasks[CurrentTaskIndex])
73           Возвращает AsyncStateData->CurrentAsyncTaskState
80 Возвращает ETargetingTaskAsyncState::Unitialized
```

<a id="sym-246965"></a>

## UTargetingTask::GetSourceContextWorld

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingTask.cpp, строка 83 · function

```
UWorld * UTargetingTask::GetSourceContextWorld(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 83–99

```
85 Если (const FTargetingSourceContext* SourceContext = FTargetingSourceContext::Find(TargetingHandle))
87   Если (SourceContext->SourceActor)
89     Возвращает SourceContext->SourceActor->GetWorld()
92   Если (SourceContext->InstigatorActor)
94     Возвращает SourceContext->InstigatorActor->GetWorld()
98 Возвращает GetWorld()
```

<a id="sym-246966"></a>

## UTargetingTask::GetTargetingSubsystem

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Tasks/TargetingTask.cpp, строка 101 · function

```
UTargetingSubsystem * UTargetingTask::GetTargetingSubsystem(const FTargetingRequestHandle & TargetingHandle) const
```

AST · строки 101–108

```
103 Если (const FTargetingRequestData* RequestData = FTargetingRequestData::Find(TargetingHandle))
105   Возвращает RequestData->TargetingSubsystem
107 Возвращает nullptr
```

<a id="sym-246967"></a>

## FTargetingRequestHandle::Reset

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 15 · function

```
void FTargetingRequestHandle::Reset()
```

Выполняет присваивание Handle из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в Handle значение 0
```

<a id="sym-246968"></a>

## FTargetingRequestHandle::NetSerialize

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 20 · function

```
bool FTargetingRequestHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 20–24

```
22 Вызывает TARGETING_LOG(Fatal, TEXT("FTargetingRequestHandle::NetSerialize should not be called!"))
23 Возвращает false
```

<a id="sym-246969"></a>

## FTargetingRequestHandle::GetReleaseHandleDelegate

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 26 · function

```
FTargetingRequestHandle::FOnTargetingRequestHandleReleased & FTargetingRequestHandle::GetReleaseHandleDelegate()
```

Границы Ctags · строки 26–30

```
28 Объявляет — static FTargetingRequestHandle::FOnTargetingRequestHandleReleased Delegate;
29 Возвращает Delegate
```

<a id="sym-246970"></a>

## FTargetingTaskSet::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 34 · function

```
const FTargetingTaskSet * & FTargetingTaskSet::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingTaskSetDataStore.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–37

```
36 Возвращает UE::TargetingSystem::GTargetingTaskSetDataStore.FindOrAdd(Handle)
```

<a id="sym-246971"></a>

## FTargetingTaskSet::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 39 · function

```
const FTargetingTaskSet ** FTargetingTaskSet::Find(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingTaskSetDataStore.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает UE::TargetingSystem::GTargetingTaskSetDataStore.Find(Handle)
```

<a id="sym-246972"></a>

## FTargetingDefaultResultsSet::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 47 · function

```
FTargetingDefaultResultsSet & FTargetingDefaultResultsSet::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingResultsDataStore.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–50

```
49 Возвращает UE::TargetingSystem::GTargetingResultsDataStore.FindOrAdd(Handle)
```

<a id="sym-246973"></a>

## FTargetingDefaultResultsSet::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 52 · function

```
FTargetingDefaultResultsSet * FTargetingDefaultResultsSet::Find(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingResultsDataStore.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UE::TargetingSystem::GTargetingResultsDataStore.Find(Handle)
```

<a id="sym-246974"></a>

## FTargetingSourceContext::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 60 · function

```
FTargetingSourceContext & FTargetingSourceContext::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingSourceDataStore.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–63

```
62 Возвращает UE::TargetingSystem::GTargetingSourceDataStore.FindOrAdd(Handle)
```

<a id="sym-246975"></a>

## FTargetingSourceContext::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 65 · function

```
FTargetingSourceContext * FTargetingSourceContext::Find(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingSourceDataStore.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает UE::TargetingSystem::GTargetingSourceDataStore.Find(Handle)
```

<a id="sym-246976"></a>

## FTargetingRequestData::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 73 · function

```
FTargetingRequestData & FTargetingRequestData::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingRequestDataStore.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–76

```
75 Возвращает UE::TargetingSystem::GTargetingRequestDataStore.FindOrAdd(Handle)
```

<a id="sym-246977"></a>

## FTargetingRequestData::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 79 · function

```
FTargetingRequestData * FTargetingRequestData::Find(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingRequestDataStore.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает UE::TargetingSystem::GTargetingRequestDataStore.Find(Handle)
```

<a id="sym-246978"></a>

## FTargetingRequestData::Initialize

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 84 · function

```
void FTargetingRequestData::Initialize(FTargetingRequestDelegate CompletionDelegate,FTargetingRequestDynamicDelegate CompletionDynamicDelegate,UTargetingSubsystem * Subsystem)
```

AST · строки 84–90

```
86 Записывает в TargetingSubsystem значение Subsystem
87 Записывает в bComplete значение false
88 Записывает в TargetingRequestDelegate значение CompletionDelegate
89 Записывает в TargetingRequestDynamicDelegate значение CompletionDynamicDelegate
```

<a id="sym-246979"></a>

## FTargetingRequestData::BroadcastTargetingRequestDelegate

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 92 · function

```
void FTargetingRequestData::BroadcastTargetingRequestDelegate(FTargetingRequestHandle TargetingRequestHandle)
```

AST · строки 92–96

```
94 Вызывает TargetingRequestDelegate.ExecuteIfBound(TargetingRequestHandle)
95 Вызывает TargetingRequestDynamicDelegate.ExecuteIfBound(TargetingRequestHandle)
```

<a id="sym-246980"></a>

## FTargetingAsyncTaskData::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 101 · function

```
FTargetingAsyncTaskData & FTargetingAsyncTaskData::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingAsyncTaskDataStore.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–104

```
103 Возвращает UE::TargetingSystem::GTargetingAsyncTaskDataStore.FindOrAdd(Handle)
```

<a id="sym-246981"></a>

## FTargetingAsyncTaskData::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 106 · function

```
FTargetingAsyncTaskData * FTargetingAsyncTaskData::Find(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingAsyncTaskDataStore.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает UE::TargetingSystem::GTargetingAsyncTaskDataStore.Find(Handle)
```

<a id="sym-246982"></a>

## FTargetingAsyncTaskData::InitializeForAsyncProcessing

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 111 · function

```
void FTargetingAsyncTaskData::InitializeForAsyncProcessing()
```

AST · строки 111–116

```
113 Записывает в bAsyncRequest значение true
114 Записывает в CurrentAsyncTaskIndex значение 0
115 Записывает в CurrentAsyncTaskState значение ETargetingTaskAsyncState::Unitialized
```

<a id="sym-246983"></a>

## FTargetingImmediateTaskData::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 118 · function

```
FTargetingImmediateTaskData & FTargetingImmediateTaskData::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingImmediateTaskDataStore.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–121

```
120 Возвращает UE::TargetingSystem::GTargetingImmediateTaskDataStore.FindOrAdd(Handle)
```

<a id="sym-246984"></a>

## FTargetingImmediateTaskData::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 123 · function

```
FTargetingImmediateTaskData * FTargetingImmediateTaskData::Find(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingImmediateTaskDataStore.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает UE::TargetingSystem::GTargetingImmediateTaskDataStore.Find(Handle)
```

<a id="sym-246985"></a>

## FTargetingDebugData::FindOrAdd

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 130 · function

```
FTargetingDebugData & FTargetingDebugData::FindOrAdd(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingDebugDataStore.FindOrAdd с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 130–133

```
132 Возвращает UE::TargetingSystem::GTargetingDebugDataStore.FindOrAdd(Handle)
```

<a id="sym-246986"></a>

## FTargetingDebugData::Find

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Private/Types/TargetingSystemTypes.cpp, строка 135 · function

```
FTargetingDebugData * FTargetingDebugData::Find(FTargetingRequestHandle Handle)
```

Возвращает результат UE::TargetingSystem::GTargetingDebugDataStore.Find с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает UE::TargetingSystem::GTargetingDebugDataStore.Find(Handle)
```

<a id="sym-246987"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/AbilityTasks/AbilityTask_PerformTargeting.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FTargetReadyDelegate,FTargetingRequestHandle,TargetingRequestHandle)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FTargetReadyDelegate,FTargetingRequestHandle,TargetingRequestHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-246988"></a>

## UAbilityTask_PerformTargeting::Activate

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/AbilityTasks/AbilityTask_PerformTargeting.h, строка 27 · prototype

```
UE_API void UAbilityTask_PerformTargeting::Activate()
```

[Разбор связанной реализации](symbols-0247.md#sym-246826)

<a id="sym-246989"></a>

## UAbilityTask_PerformTargeting::PerformTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/AbilityTasks/AbilityTask_PerformTargeting.h, строка 31 · prototype

```
UE_API UAbilityTask_PerformTargeting * UAbilityTask_PerformTargeting::PerformTargetingRequest(UGameplayAbility * OwningAbility,UTargetingPreset * InTargetingPreset,bool bAllowAsync)
```

[Разбор связанной реализации](symbols-0247.md#sym-246828)

Комментарий исходника

```
Performs a targeting request based on a Targeting Preset from a GameplayAbility
```

<a id="sym-246990"></a>

## UAbilityTask_PerformTargeting::PerformFilteringRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/AbilityTasks/AbilityTask_PerformTargeting.h, строка 35 · prototype

```
UE_API UAbilityTask_PerformTargeting * UAbilityTask_PerformTargeting::PerformFilteringRequest(UGameplayAbility * OwningAbility,UTargetingPreset * TargetingPreset,const TArray<AActor * > InTargets,bool bAllowAsync)
```

[Разбор связанной реализации](symbols-0247.md#sym-246829)

Комментарий исходника

```
Performs a target filtering request based on a Targeting Preset from a GameplayAbility
```

<a id="sym-246991"></a>

## UAbilityTask_PerformTargeting::SetupInitialTargetsForRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/AbilityTasks/AbilityTask_PerformTargeting.h, строка 39 · prototype

```
void UAbilityTask_PerformTargeting::SetupInitialTargetsForRequest(FTargetingRequestHandle RequestHandle) const
```

[Разбор связанной реализации](symbols-0247.md#sym-246830)

Комментарий исходника

```
Helper function to push the InitialTargets array to the DataStore for Filtering requests
```

<a id="sym-246992"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Async/AsyncAction_PerformTargeting.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPerformTargetingReady,FTargetingRequestHandle,TargetingHandle)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FPerformTargetingReady,FTargetingRequestHandle,TargetingHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-246993"></a>

## UAsyncAction_PerformTargeting::PerformTargetingRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Async/AsyncAction_PerformTargeting.h, строка 28 · prototype

```
UAsyncAction_PerformTargeting * UAsyncAction_PerformTargeting::PerformTargetingRequest(AActor * SourceActor,UTargetingPreset * TargetingPreset,bool bUseAsyncTargeting)
```

[Разбор связанной реализации](symbols-0247.md#sym-246833)

<a id="sym-246994"></a>

## UAsyncAction_PerformTargeting::PerformFilteringRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Async/AsyncAction_PerformTargeting.h, строка 31 · prototype

```
UAsyncAction_PerformTargeting * UAsyncAction_PerformTargeting::PerformFilteringRequest(AActor * SourceActor,UTargetingPreset * TargetingPreset,bool bUseAsyncTargeting,const TArray<AActor * > InTargets)
```

[Разбор связанной реализации](symbols-0247.md#sym-246834)

<a id="sym-246995"></a>

## UAsyncAction_PerformTargeting::GetTargetingHandle

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Async/AsyncAction_PerformTargeting.h, строка 34 · function

```
FTargetingRequestHandle UAsyncAction_PerformTargeting::GetTargetingHandle() const
```

AST · строки 34–34

```
34 Возвращает TargetingHandle
```

<a id="sym-246996"></a>

## UAsyncAction_PerformTargeting::Activate

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Async/AsyncAction_PerformTargeting.h, строка 36 · prototype

```
void UAsyncAction_PerformTargeting::Activate()
```

[Разбор связанной реализации](symbols-0247.md#sym-246835)

<a id="sym-246997"></a>

## UAsyncAction_PerformTargeting::SetupInitialTargetsForRequest

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/Async/AsyncAction_PerformTargeting.h, строка 44 · prototype

```
void UAsyncAction_PerformTargeting::SetupInitialTargetsForRequest() const
```

[Разбор связанной реализации](symbols-0247.md#sym-246837)

Комментарий исходника

```
Method to seed the targeting request w/ the initial set of targets
```

<a id="sym-246998"></a>

## UTargetingPreset::UTargetingPreset

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingPreset.h, строка 32 · prototype

```
UE_API UTargetingPreset::UTargetingPreset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0247.md#sym-246839)

<a id="sym-246999"></a>

## UTargetingPreset::GetTargetingTaskSet

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingPreset.h, строка 35 · function

```
const FTargetingTaskSet * UTargetingPreset::GetTargetingTaskSet() const
```

Применяет унарный оператор & к TargetingTaskSet и возвращает результат.

AST · строки 35–35

```
35 Возвращает &TargetingTaskSet
```

<a id="sym-247000"></a>

## UTargetingPreset::GetMutableTargetingTaskSet

Plugins/Experimental/GameplayTargetingSystem/Source/GameplayTargetingSystem/Public/TargetingSystem/TargetingPreset.h, строка 36 · function

```
FTargetingTaskSet & UTargetingPreset::GetMutableTargetingTaskSet()
```

Границы Ctags · строки 36–36

```
36 Возвращает TargetingTaskSet
```

