# Записи 356001–357000

[По модулям](README.md) · [Предыдущий том](symbols-0356.md) · [Следующий том](symbols-0358.md)

<a id="sym-356001"></a>

## UWaterBodyComponent::UpdateWaterInfoMeshComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 562 · prototype

```
void UWaterBodyComponent::UpdateWaterInfoMeshComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354829)

<a id="sym-356002"></a>

## UWaterBodyComponent::UpdateWaterBodyStaticMeshComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 563 · prototype

```
void UWaterBodyComponent::UpdateWaterBodyStaticMeshComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354830)

<a id="sym-356003"></a>

## UWaterBodyComponent::GetCustomHLODBuilderClass

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 565 · prototype

```
TSubclassOf<class UHLODBuilder> UWaterBodyComponent::GetCustomHLODBuilderClass() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354834)

<a id="sym-356004"></a>

## UWaterBodyComponent::GetNavigationData

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 570 · prototype

```
void UWaterBodyComponent::GetNavigationData(struct FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354793)

Комментарий исходника

```
INavRelevantInterface start
```

<a id="sym-356005"></a>

## UWaterBodyComponent::GetNavigationBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 571 · prototype

```
FBox UWaterBodyComponent::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354794)

<a id="sym-356006"></a>

## UWaterBodyComponent::IsNavigationRelevant

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyComponent.h, строка 572 · prototype

```
bool UWaterBodyComponent::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354795)

<a id="sym-356007"></a>

## AWaterBodyCustom::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomActor.h, строка 32 · prototype

```
UE_API void AWaterBodyCustom::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354839)

<a id="sym-356008"></a>

## UWaterBodyCustomComponent::GetWaterBodyType

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 21 · function

```
EWaterBodyType UWaterBodyCustomComponent::GetWaterBodyType() const
```

AST · строки 21–21

```
21 Возвращает EWaterBodyType::Transition
```

<a id="sym-356009"></a>

## UWaterBodyCustomComponent::GetCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 22 · prototype

```
UE_API TArray<UPrimitiveComponent * > UWaterBodyCustomComponent::GetCollisionComponents(bool bInOnlyEnabledComponents=true) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354842)

<a id="sym-356010"></a>

## UWaterBodyCustomComponent::GetStandardRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 23 · prototype

```
UE_API TArray<UPrimitiveComponent * > UWaterBodyCustomComponent::GetStandardRenderableComponents() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354843)

<a id="sym-356011"></a>

## UWaterBodyCustomComponent::CanEverAffectWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 24 · function

```
bool UWaterBodyCustomComponent::CanEverAffectWaterMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-356012"></a>

## UWaterBodyCustomComponent::CanEverAffectWaterInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 25 · function

```
bool UWaterBodyCustomComponent::CanEverAffectWaterInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-356013"></a>

## UWaterBodyCustomComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 27 · prototype

```
UE_API FBoxSphereBounds UWaterBodyCustomComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354844)

<a id="sym-356014"></a>

## UWaterBodyCustomComponent::Reset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 31 · prototype

```
UE_API void UWaterBodyCustomComponent::Reset()
```

[Разбор связанной реализации](symbols-0355.md#sym-354845)

Комментарий исходника

```
UWaterBodyComponent Interface
```

<a id="sym-356015"></a>

## UWaterBodyCustomComponent::BeginUpdateWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 32 · prototype

```
UE_API void UWaterBodyCustomComponent::BeginUpdateWaterBody()
```

[Разбор связанной реализации](symbols-0355.md#sym-354849)

<a id="sym-356016"></a>

## UWaterBodyCustomComponent::OnUpdateBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 33 · prototype

```
UE_API void UWaterBodyCustomComponent::OnUpdateBody(bool bWithExclusionVolumes)
```

[Разбор связанной реализации](symbols-0355.md#sym-354846)

<a id="sym-356017"></a>

## UWaterBodyCustomComponent::CreateOrUpdateWaterMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 34 · prototype

```
UE_API void UWaterBodyCustomComponent::CreateOrUpdateWaterMID()
```

[Разбор связанной реализации](symbols-0355.md#sym-354847)

<a id="sym-356018"></a>

## UWaterBodyCustomComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 36 · prototype

```
UE_API FPrimitiveSceneProxy * UWaterBodyCustomComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0355.md#sym-354848)

<a id="sym-356019"></a>

## UWaterBodyCustomComponent::CheckWaterBodyStatus

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 38 · prototype

```
UE_API TArray<TSharedRef<FTokenizedMessage>> UWaterBodyCustomComponent::CheckWaterBodyStatus()
```

[Разбор связанной реализации](symbols-0355.md#sym-354850)

<a id="sym-356020"></a>

## UWaterBodyCustomComponent::GetWaterSpriteTextureName

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 40 · prototype

```
UE_API const TCHAR * UWaterBodyCustomComponent::GetWaterSpriteTextureName() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354851)

<a id="sym-356021"></a>

## UWaterBodyCustomComponent::IsIconVisible

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 42 · prototype

```
UE_API bool UWaterBodyCustomComponent::IsIconVisible() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354852)

<a id="sym-356022"></a>

## UWaterBodyCustomComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyCustomComponent.h, строка 44 · prototype

```
UE_API void UWaterBodyCustomComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354853)

<a id="sym-356023"></a>

## FWaterExclusionVolumeChangedParams::FWaterExclusionVolumeChangedParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 29 · function

```
FWaterExclusionVolumeChangedParams::FWaterExclusionVolumeChangedParams(const FPropertyChangedEvent & InPropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

AST · строки 29–31

```
30 Инициализирует — : PropertyChangedEvent(InPropertyChangedEvent)
31 Пустое тело функции.
```

<a id="sym-356024"></a>

## AWaterBodyExclusionVolume::UpdateOverlappingWaterBodies

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 49 · prototype

```
UE_API void AWaterBodyExclusionVolume::UpdateOverlappingWaterBodies(const FWaterExclusionVolumeChangedParams & Params)
```

[Разбор связанной реализации](symbols-0355.md#sym-354855)

<a id="sym-356025"></a>

## AWaterBodyExclusionVolume::UpdateActorIcon

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 52 · prototype

```
UE_API void AWaterBodyExclusionVolume::UpdateActorIcon()
```

[Разбор связанной реализации](symbols-0355.md#sym-354857)

<a id="sym-356026"></a>

## AWaterBodyExclusionVolume::PostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 55 · prototype

```
UE_API void AWaterBodyExclusionVolume::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354858)

<a id="sym-356027"></a>

## AWaterBodyExclusionVolume::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 57 · prototype

```
UE_API void AWaterBodyExclusionVolume::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354861)

<a id="sym-356028"></a>

## AWaterBodyExclusionVolume::Serialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 58 · prototype

```
UE_API void AWaterBodyExclusionVolume::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0355.md#sym-354862)

<a id="sym-356029"></a>

## AWaterBodyExclusionVolume::Destroyed

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 59 · prototype

```
UE_API void AWaterBodyExclusionVolume::Destroyed()
```

[Разбор связанной реализации](symbols-0355.md#sym-354863)

<a id="sym-356030"></a>

## AWaterBodyExclusionVolume::PostEditMove

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 62 · prototype

```
UE_API void AWaterBodyExclusionVolume::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0355.md#sym-354864)

<a id="sym-356031"></a>

## AWaterBodyExclusionVolume::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 63 · prototype

```
UE_API void AWaterBodyExclusionVolume::PostEditUndo()
```

[Разбор связанной реализации](symbols-0355.md#sym-354865)

<a id="sym-356032"></a>

## AWaterBodyExclusionVolume::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 64 · prototype

```
UE_API void AWaterBodyExclusionVolume::PostEditImport()
```

[Разбор связанной реализации](symbols-0355.md#sym-354866)

<a id="sym-356033"></a>

## AWaterBodyExclusionVolume::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 65 · prototype

```
UE_API void AWaterBodyExclusionVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354867)

<a id="sym-356034"></a>

## AWaterBodyExclusionVolume::GetCustomIconName

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 66 · prototype

```
UE_API FName AWaterBodyExclusionVolume::GetCustomIconName() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354868)

<a id="sym-356035"></a>

## AWaterBodyExclusionVolume::UpdateAffectedWaterBodyCollisions

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyExclusionVolume.h, строка 70 · prototype

```
UE_API void AWaterBodyExclusionVolume::UpdateAffectedWaterBodyCollisions(const FWaterExclusionVolumeChangedParams & Params)
```

[Разбор связанной реализации](symbols-0355.md#sym-354859)

Комментарий исходника

```
Updates all water bodies affected by this exclusion volume to rebuild due to a change in this exclusion volume.
```

<a id="sym-356036"></a>

## UWaterBodyHLODBuilder::ComputeHLODHash

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyHLODBuilder.h, строка 16 · prototype

```
bool UWaterBodyHLODBuilder::ComputeHLODHash(FHLODHashBuilder & HashBuilder,const UActorComponent * InSourceComponent) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354871)

<a id="sym-356037"></a>

## UWaterBodyHLODBuilder::Build

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyHLODBuilder.h, строка 21 · prototype

```
TArray<UActorComponent * > UWaterBodyHLODBuilder::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354872)

Комментарий исходника

```
Components created with this method need to be properly outered & assigned to your target actor.
```

<a id="sym-356038"></a>

## FWaterBodyHeightmapSettings::FWaterBodyHeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyHeightmapSettings.h, строка 29 · prototype

```
FWaterBodyHeightmapSettings::FWaterBodyHeightmapSettings()
```

[Разбор связанной реализации](symbols-0355.md#sym-354873)

<a id="sym-356039"></a>

## FOnWaterBodyIslandChangedParams::FOnWaterBodyIslandChangedParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 24 · function

```
FOnWaterBodyIslandChangedParams::FOnWaterBodyIslandChangedParams(const FPropertyChangedEvent & InPropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

AST · строки 24–26

```
25 Инициализирует — : PropertyChangedEvent(InPropertyChangedEvent)
26 Пустое тело функции.
```

<a id="sym-356040"></a>

## AWaterBodyIsland::AffectsLandscape

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 51 · function

```
bool AWaterBodyIsland::AffectsLandscape() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-356041"></a>

## AWaterBodyIsland::AffectsWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 52 · function

```
bool AWaterBodyIsland::AffectsWaterMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-356042"></a>

## AWaterBodyIsland::CanEverAffectWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 53 · function

```
bool AWaterBodyIsland::CanEverAffectWaterMesh() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-356043"></a>

## AWaterBodyIsland::CanEverAffectWaterInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 54 · function

```
bool AWaterBodyIsland::CanEverAffectWaterInfo() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-356044"></a>

## AWaterBodyIsland::GetWaterCurveSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 57 · function

```
const FWaterCurveSettings & AWaterBodyIsland::GetWaterCurveSettings() const
```

Границы Ctags · строки 57–57

```
57 Возвращает WaterCurveSettings
```

<a id="sym-356045"></a>

## AWaterBodyIsland::GetWaterHeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 58 · function

```
const FWaterBodyHeightmapSettings & AWaterBodyIsland::GetWaterHeightmapSettings() const
```

Границы Ctags · строки 58–58

```
58 Возвращает WaterHeightmapSettings
```

<a id="sym-356046"></a>

## AWaterBodyIsland::GetLayerWeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 59 · function

```
const TMap<FName,FWaterBodyWeightmapSettings> & AWaterBodyIsland::GetLayerWeightmapSettings() const
```

Границы Ctags · строки 59–59

```
59 Возвращает WaterWeightmapSettings
```

<a id="sym-356047"></a>

## AWaterBodyIsland::GetBrushRenderTargetFormat

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 60 · prototype

```
UE_API ETextureRenderTargetFormat AWaterBodyIsland::GetBrushRenderTargetFormat() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354893)

<a id="sym-356048"></a>

## AWaterBodyIsland::GetBrushRenderDependencies

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 61 · prototype

```
UE_API void AWaterBodyIsland::GetBrushRenderDependencies(TSet<UObject * > & OutDependencies) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354894)

<a id="sym-356049"></a>

## AWaterBodyIsland::PostEditMove

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 67 · prototype

```
UE_API void AWaterBodyIsland::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0355.md#sym-354902)

<a id="sym-356050"></a>

## AWaterBodyIsland::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 68 · prototype

```
UE_API void AWaterBodyIsland::PostEditUndo()
```

[Разбор связанной реализации](symbols-0355.md#sym-354903)

<a id="sym-356051"></a>

## AWaterBodyIsland::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 69 · prototype

```
UE_API void AWaterBodyIsland::PostEditImport()
```

[Разбор связанной реализации](symbols-0355.md#sym-354904)

<a id="sym-356052"></a>

## AWaterBodyIsland::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 70 · prototype

```
UE_API void AWaterBodyIsland::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354907)

<a id="sym-356053"></a>

## AWaterBodyIsland::GetWaterSpline

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 75 · function

```
UWaterSplineComponent * AWaterBodyIsland::GetWaterSpline() const
```

AST · строки 75–75

```
75 Возвращает SplineComp
```

<a id="sym-356054"></a>

## AWaterBodyIsland::UpdateHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 77 · prototype

```
UE_API void AWaterBodyIsland::UpdateHeight()
```

[Разбор связанной реализации](symbols-0355.md#sym-354895)

<a id="sym-356055"></a>

## AWaterBodyIsland::Serialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 79 · prototype

```
UE_API void AWaterBodyIsland::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0355.md#sym-354897)

<a id="sym-356056"></a>

## AWaterBodyIsland::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 80 · prototype

```
UE_API void AWaterBodyIsland::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354898)

<a id="sym-356057"></a>

## AWaterBodyIsland::GetActorDescProperties

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 83 · prototype

```
UE_API void AWaterBodyIsland::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354899)

<a id="sym-356058"></a>

## AWaterBodyIsland::UpdateOverlappingWaterBodyComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 84 · prototype

```
UE_API void AWaterBodyIsland::UpdateOverlappingWaterBodyComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354900)

<a id="sym-356059"></a>

## AWaterBodyIsland::UpdateActorIcon

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 85 · prototype

```
UE_API void AWaterBodyIsland::UpdateActorIcon()
```

[Разбор связанной реализации](symbols-0355.md#sym-354906)

<a id="sym-356060"></a>

## AWaterBodyIsland::Destroyed

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 103 · prototype

```
UE_API void AWaterBodyIsland::Destroyed()
```

[Разбор связанной реализации](symbols-0355.md#sym-354896)

<a id="sym-356061"></a>

## AWaterBodyIsland::UpdateAll

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 106 · prototype

```
UE_API void AWaterBodyIsland::UpdateAll(const FOnWaterBodyIslandChangedParams & InParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354905)

<a id="sym-356062"></a>

## AWaterBodyIsland::OnWaterSplineDataChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 108 · prototype

```
UE_API void AWaterBodyIsland::OnWaterSplineDataChanged(const FOnWaterSplineDataChangedParams & InParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354908)

<a id="sym-356063"></a>

## AWaterBodyIsland::OnWaterBodyIslandChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyIslandActor.h, строка 109 · prototype

```
UE_API void AWaterBodyIsland::OnWaterBodyIslandChanged(const FOnWaterBodyIslandChangedParams & InParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354909)

<a id="sym-356064"></a>

## AWaterBodyLake::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeActor.h, строка 37 · prototype

```
UE_API void AWaterBodyLake::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354911)

<a id="sym-356065"></a>

## UWaterBodyLakeComponent::GetWaterBodyType

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeComponent.h, строка 24 · function

```
EWaterBodyType UWaterBodyLakeComponent::GetWaterBodyType() const
```

AST · строки 24–24

```
24 Возвращает EWaterBodyType::Lake
```

<a id="sym-356066"></a>

## UWaterBodyLakeComponent::GetCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeComponent.h, строка 25 · prototype

```
UE_API TArray<UPrimitiveComponent * > UWaterBodyLakeComponent::GetCollisionComponents(bool bInOnlyEnabledComponents=true) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354914)

<a id="sym-356067"></a>

## UWaterBodyLakeComponent::GetStandardRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeComponent.h, строка 26 · prototype

```
UE_API TArray<UPrimitiveComponent * > UWaterBodyLakeComponent::GetStandardRenderableComponents() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354915)

<a id="sym-356068"></a>

## UWaterBodyLakeComponent::GenerateWaterBodyMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeComponent.h, строка 27 · prototype

```
UE_API bool UWaterBodyLakeComponent::GenerateWaterBodyMesh(UE::Geometry::FDynamicMesh3 & OutMesh,UE::Geometry::FDynamicMesh3 * OutDilatedMesh=nullptr) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354916)

<a id="sym-356069"></a>

## UWaterBodyLakeComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeComponent.h, строка 29 · prototype

```
UE_API FBoxSphereBounds UWaterBodyLakeComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354917)

<a id="sym-356070"></a>

## UWaterBodyLakeComponent::Reset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeComponent.h, строка 33 · prototype

```
UE_API void UWaterBodyLakeComponent::Reset()
```

[Разбор связанной реализации](symbols-0355.md#sym-354918)

Комментарий исходника

```
UWaterBodyComponent Interface
```

<a id="sym-356071"></a>

## UWaterBodyLakeComponent::OnUpdateBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeComponent.h, строка 34 · prototype

```
UE_API void UWaterBodyLakeComponent::OnUpdateBody(bool bWithExclusionVolumes)
```

[Разбор связанной реализации](symbols-0355.md#sym-354919)

<a id="sym-356072"></a>

## UWaterBodyLakeComponent::GetWaterSpriteTextureName

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeComponent.h, строка 37 · prototype

```
UE_API const TCHAR * UWaterBodyLakeComponent::GetWaterSpriteTextureName() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354920)

<a id="sym-356073"></a>

## UWaterBodyLakeComponent::GetWaterSpriteLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyLakeComponent.h, строка 39 · prototype

```
UE_API FVector UWaterBodyLakeComponent::GetWaterSpriteLocation() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354921)

<a id="sym-356074"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FWaterBodyEvent,UWaterBodyComponent *)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaterBodyEvent,UWaterBodyComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-356075"></a>

## FWaterBodyManager::Initialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 20 · prototype

```
UE_API void FWaterBodyManager::Initialize(UWorld * World)
```

[Разбор связанной реализации](symbols-0355.md#sym-354922)

<a id="sym-356076"></a>

## FWaterBodyManager::Deinitialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 21 · prototype

```
UE_API void FWaterBodyManager::Deinitialize()
```

[Разбор связанной реализации](symbols-0355.md#sym-354923)

<a id="sym-356077"></a>

## FWaterBodyManager::AddWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 28 · prototype

```
UE_API int32 FWaterBodyManager::AddWaterBodyComponent(UWaterBodyComponent * InWaterBodyComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354924)

Комментарий исходника

```
Register any water body component upon addition to the world
@param InWaterBodyComponent
@return int32 the unique sequential index assigned to this water body component
```

<a id="sym-356078"></a>

## FWaterBodyManager::RemoveWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 31 · prototype

```
UE_API void FWaterBodyManager::RemoveWaterBodyComponent(UWaterBodyComponent * InWaterBodyComponent)
```

[Разбор связанной реализации](symbols-0355.md#sym-354925)

Комментарий исходника

```
Unregister any water body upon removal to the world
```

<a id="sym-356079"></a>

## FWaterBodyManager::AddWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 33 · prototype

```
UE_API int32 FWaterBodyManager::AddWaterZone(AWaterZone * InWaterZone)
```

[Разбор связанной реализации](symbols-0355.md#sym-354926)

<a id="sym-356080"></a>

## FWaterBodyManager::RemoveWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 34 · prototype

```
UE_API void FWaterBodyManager::RemoveWaterZone(AWaterZone * InWaterZone)
```

[Разбор связанной реализации](symbols-0355.md#sym-354927)

<a id="sym-356081"></a>

## FWaterBodyManager::RequestGPUDataRebuild

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 37 · prototype

```
UE_API void FWaterBodyManager::RequestGPUDataRebuild()
```

[Разбор связанной реализации](symbols-0355.md#sym-354928)

Комментарий исходника

```
Recomputes water gpu data whenever it changes on one of the managed water types.
```

<a id="sym-356082"></a>

## FWaterBodyManager::RequestWaveDataRebuild

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 40 · prototype

```
UE_API void FWaterBodyManager::RequestWaveDataRebuild()
```

[Разбор связанной реализации](symbols-0355.md#sym-354929)

Комментарий исходника

```
Recomputes wave-related data whenever it changes on one of water bodies.
```

<a id="sym-356083"></a>

## FWaterBodyManager::GetGlobalMaxWaveHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 43 · function

```
float FWaterBodyManager::GetGlobalMaxWaveHeight() const
```

AST · строки 43–43

```
43 Возвращает GlobalMaxWaveHeight
```

<a id="sym-356084"></a>

## FWaterBodyManager::ForEachWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 46 · prototype

```
UE_API void FWaterBodyManager::ForEachWaterBodyComponent(TFunctionRef<bool (UWaterBodyComponent *)> Pred) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354931)

Комментарий исходника

```
Execute a predicate function on each valid water body. Predicate should return false for early exit.
```

<a id="sym-356085"></a>

## FWaterBodyManager::ForEachWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 49 · prototype

```
UE_API void FWaterBodyManager::ForEachWaterBodyComponent(const UWorld * World,TFunctionRef<bool (UWaterBodyComponent *)> Pred)
```

[Разбор связанной реализации](symbols-0355.md#sym-354932)

Комментарий исходника

```
Execute a predicate function on each valid water body. Predicate should return false for early exit.
```

<a id="sym-356086"></a>

## FWaterBodyManager::ForEachWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 51 · prototype

```
UE_API void FWaterBodyManager::ForEachWaterZone(TFunctionRef<bool (AWaterZone *)> Pred) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354933)

<a id="sym-356087"></a>

## FWaterBodyManager::ForEachWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 52 · prototype

```
UE_API void FWaterBodyManager::ForEachWaterZone(const UWorld * World,TFunctionRef<bool (AWaterZone *)> Pred)
```

[Разбор связанной реализации](symbols-0355.md#sym-354934)

<a id="sym-356088"></a>

## FWaterBodyManager::HasAnyWaterBodies

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 54 · function

```
bool FWaterBodyManager::HasAnyWaterBodies() const
```

AST · строки 54–54

```
54 Возвращает WaterBodyComponents.Num() > 0
```

<a id="sym-356089"></a>

## FWaterBodyManager::NumWaterBodies

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 56 · function

```
int32 FWaterBodyManager::NumWaterBodies() const
```

Возвращает результат WaterBodyComponents.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает WaterBodyComponents.Num()
```

<a id="sym-356090"></a>

## FWaterBodyManager::MaxWaterBodyIndex

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 57 · function

```
int32 FWaterBodyManager::MaxWaterBodyIndex() const
```

Возвращает результат WaterBodyComponents.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает WaterBodyComponents.GetMaxIndex()
```

<a id="sym-356091"></a>

## FWaterBodyManager::Shrink

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 60 · prototype

```
UE_API void FWaterBodyManager::Shrink()
```

[Разбор связанной реализации](symbols-0355.md#sym-354935)

Комментарий исходника

```
Shrinks the sparse array storage for water body components and water zones. Ensures that MaxIndex == MaxAllocatedIndex
```

<a id="sym-356092"></a>

## FWaterBodyManager::NumWaterZones

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 62 · function

```
int32 FWaterBodyManager::NumWaterZones() const
```

Возвращает результат WaterZones.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает WaterZones.Num()
```

<a id="sym-356093"></a>

## FWaterBodyManager::GetWaterViewExtension

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 64 · function

```
FWaterViewExtension * FWaterBodyManager::GetWaterViewExtension()
```

Возвращает результат WaterViewExtension.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает WaterViewExtension.Get()
```

<a id="sym-356094"></a>

## FWaterBodyManager::GetWaterViewExtensionWeakPtr

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyManager.h, строка 66 · function

```
TWeakPtr<FWaterViewExtension,ESPMode::ThreadSafe> FWaterBodyManager::GetWaterViewExtensionWeakPtr()
```

AST · строки 66–66

```
66 Возвращает WaterViewExtension
```

<a id="sym-356095"></a>

## UWaterBodyMeshComponent::CanCreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyMeshComponent.h, строка 25 · prototype

```
bool UWaterBodyMeshComponent::CanCreateSceneProxy() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354955)

<a id="sym-356096"></a>

## UWaterBodyMeshComponent::IsHLODRelevant

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyMeshComponent.h, строка 28 · function

```
bool UWaterBodyMeshComponent::IsHLODRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-356097"></a>

## UWaterBodyMeshComponent::NeedsLoadForServer

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyMeshComponent.h, строка 31 · function

```
bool UWaterBodyMeshComponent::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-356098"></a>

## UWaterBodyMeshComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyMeshComponent.h, строка 34 · prototype

```
void UWaterBodyMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354956)

<a id="sym-356099"></a>

## UWaterBodyMeshComponent::PostStaticMeshCompilation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyMeshComponent.h, строка 35 · prototype

```
void UWaterBodyMeshComponent::PostStaticMeshCompilation()
```

[Разбор связанной реализации](symbols-0355.md#sym-354957)

<a id="sym-356100"></a>

## UWaterBodyMeshComponent::FixupCollisionOnBodySetup

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyMeshComponent.h, строка 36 · prototype

```
void UWaterBodyMeshComponent::FixupCollisionOnBodySetup()
```

[Разбор связанной реализации](symbols-0355.md#sym-354958)

<a id="sym-356101"></a>

## AWaterBodyOcean::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanActor.h, строка 34 · prototype

```
UE_API void AWaterBodyOcean::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354960)

<a id="sym-356102"></a>

## UWaterBodyOceanComponent::GetWaterBodyType

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 23 · function

```
EWaterBodyType UWaterBodyOceanComponent::GetWaterBodyType() const
```

AST · строки 23–23

```
23 Возвращает EWaterBodyType::Ocean
```

<a id="sym-356103"></a>

## UWaterBodyOceanComponent::GetCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 24 · prototype

```
UE_API TArray<UPrimitiveComponent * > UWaterBodyOceanComponent::GetCollisionComponents(bool bInOnlyEnabledComponents=true) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354963)

<a id="sym-356104"></a>

## UWaterBodyOceanComponent::GetCollisionExtents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 25 · function

```
FVector UWaterBodyOceanComponent::GetCollisionExtents() const
```

AST · строки 25–25

```
25 Возвращает CollisionExtents
```

<a id="sym-356105"></a>

## UWaterBodyOceanComponent::SetHeightOffset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 26 · prototype

```
UE_API void UWaterBodyOceanComponent::SetHeightOffset(float InHeightOffset)
```

[Разбор связанной реализации](symbols-0355.md#sym-354968)

<a id="sym-356106"></a>

## UWaterBodyOceanComponent::GetHeightOffset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 27 · function

```
float UWaterBodyOceanComponent::GetHeightOffset() const
```

AST · строки 27–27

```
27 Возвращает HeightOffset
```

<a id="sym-356107"></a>

## UWaterBodyOceanComponent::SetCollisionExtents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 30 · prototype

```
UE_API void UWaterBodyOceanComponent::SetCollisionExtents(const FVector & NewExtents)
```

[Разбор связанной реализации](symbols-0355.md#sym-354970)

<a id="sym-356108"></a>

## UWaterBodyOceanComponent::SetOceanExtent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 32 · prototype

```
UE_API void UWaterBodyOceanComponent::SetOceanExtent(const FVector2D & NewExtents)
```

[Разбор связанной реализации](symbols-0355.md#sym-354971)

<a id="sym-356109"></a>

## UWaterBodyOceanComponent::FillWaterZoneWithOcean

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 36 · prototype

```
UE_API void UWaterBodyOceanComponent::FillWaterZoneWithOcean()
```

[Разбор связанной реализации](symbols-0355.md#sym-354972)

Комментарий исходника

```
Rebuilds the ocean mesh to completely fill the zone to which it belongs.
```

<a id="sym-356110"></a>

## UWaterBodyOceanComponent::IsBodyDynamic

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 41 · function

```
bool UWaterBodyOceanComponent::IsBodyDynamic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-356111"></a>

## UWaterBodyOceanComponent::BeginUpdateWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 42 · prototype

```
UE_API void UWaterBodyOceanComponent::BeginUpdateWaterBody()
```

[Разбор связанной реализации](symbols-0355.md#sym-354969)

<a id="sym-356112"></a>

## UWaterBodyOceanComponent::OnUpdateBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 43 · prototype

```
UE_API void UWaterBodyOceanComponent::OnUpdateBody(bool bWithExclusionVolumes)
```

[Разбор связанной реализации](symbols-0355.md#sym-354985)

<a id="sym-356113"></a>

## UWaterBodyOceanComponent::Reset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 44 · prototype

```
UE_API void UWaterBodyOceanComponent::Reset()
```

[Разбор связанной реализации](symbols-0355.md#sym-354977)

<a id="sym-356114"></a>

## UWaterBodyOceanComponent::GenerateWaterBodyMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 45 · prototype

```
UE_API bool UWaterBodyOceanComponent::GenerateWaterBodyMesh(UE::Geometry::FDynamicMesh3 & OutMesh,UE::Geometry::FDynamicMesh3 * OutDilatedMesh=nullptr) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354976)

<a id="sym-356115"></a>

## UWaterBodyOceanComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 47 · prototype

```
UE_API void UWaterBodyOceanComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354978)

<a id="sym-356116"></a>

## UWaterBodyOceanComponent::OnPostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 48 · prototype

```
UE_API void UWaterBodyOceanComponent::OnPostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0355.md#sym-354979)

<a id="sym-356117"></a>

## UWaterBodyOceanComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 49 · prototype

```
UE_API FBoxSphereBounds UWaterBodyOceanComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354980)

<a id="sym-356118"></a>

## UWaterBodyOceanComponent::OnPostActorCreated

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 51 · prototype

```
UE_API void UWaterBodyOceanComponent::OnPostActorCreated()
```

[Разбор связанной реализации](symbols-0355.md#sym-354981)

<a id="sym-356119"></a>

## UWaterBodyOceanComponent::OnPostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 54 · prototype

```
UE_API void UWaterBodyOceanComponent::OnPostEditChangeProperty(FOnWaterBodyChangedParams & InOutOnWaterBodyChangedParams)
```

[Разбор связанной реализации](symbols-0355.md#sym-354973)

<a id="sym-356120"></a>

## UWaterBodyOceanComponent::GetWaterSpriteTextureName

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 56 · prototype

```
UE_API const TCHAR * UWaterBodyOceanComponent::GetWaterSpriteTextureName() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354974)

<a id="sym-356121"></a>

## UWaterBodyOceanComponent::CheckWaterBodyStatus

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 58 · prototype

```
UE_API TArray<TSharedRef<FTokenizedMessage>> UWaterBodyOceanComponent::CheckWaterBodyStatus()
```

[Разбор связанной реализации](symbols-0355.md#sym-354983)

<a id="sym-356122"></a>

## UWaterBodyOceanComponent::OnWaterBodyRenderDataUpdated

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyOceanComponent.h, строка 60 · prototype

```
UE_API void UWaterBodyOceanComponent::OnWaterBodyRenderDataUpdated()
```

[Разбор связанной реализации](symbols-0355.md#sym-354982)

<a id="sym-356123"></a>

## AWaterBodyRiver::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverActor.h, строка 32 · prototype

```
UE_API void AWaterBodyRiver::PostLoad()
```

[Разбор связанной реализации](symbols-0355.md#sym-354987)

<a id="sym-356124"></a>

## UWaterBodyRiverComponent::GetWaterBodyType

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 22 · function

```
EWaterBodyType UWaterBodyRiverComponent::GetWaterBodyType() const
```

AST · строки 22–22

```
22 Возвращает EWaterBodyType::River
```

<a id="sym-356125"></a>

## UWaterBodyRiverComponent::GetCollisionComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 23 · prototype

```
UE_API TArray<UPrimitiveComponent * > UWaterBodyRiverComponent::GetCollisionComponents(bool bInOnlyEnabledComponents=true) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354990)

<a id="sym-356126"></a>

## UWaterBodyRiverComponent::GetStandardRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 24 · prototype

```
UE_API TArray<UPrimitiveComponent * > UWaterBodyRiverComponent::GetStandardRenderableComponents() const
```

[Разбор связанной реализации](symbols-0355.md#sym-354993)

<a id="sym-356127"></a>

## UWaterBodyRiverComponent::GetRiverToLakeTransitionMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 25 · prototype

```
UE_API UMaterialInstanceDynamic * UWaterBodyRiverComponent::GetRiverToLakeTransitionMaterialInstance()
```

[Разбор связанной реализации](symbols-0356.md#sym-355009)

<a id="sym-356128"></a>

## UWaterBodyRiverComponent::GetRiverToOceanTransitionMaterialInstance

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 26 · prototype

```
UE_API UMaterialInstanceDynamic * UWaterBodyRiverComponent::GetRiverToOceanTransitionMaterialInstance()
```

[Разбор связанной реализации](symbols-0356.md#sym-355010)

<a id="sym-356129"></a>

## UWaterBodyRiverComponent::GetRiverToLakeTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 27 · prototype

```
UE_API UMaterialInterface * UWaterBodyRiverComponent::GetRiverToLakeTransitionMaterial() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355011)

<a id="sym-356130"></a>

## UWaterBodyRiverComponent::GetRiverToOceanTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 28 · prototype

```
UE_API UMaterialInterface * UWaterBodyRiverComponent::GetRiverToOceanTransitionMaterial() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355012)

<a id="sym-356131"></a>

## UWaterBodyRiverComponent::GetBrushRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 31 · prototype

```
UE_API TArray<UPrimitiveComponent * > UWaterBodyRiverComponent::GetBrushRenderableComponents() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355013)

<a id="sym-356132"></a>

## UWaterBodyRiverComponent::SetLakeTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 35 · prototype

```
UE_API void UWaterBodyRiverComponent::SetLakeTransitionMaterial(UMaterialInterface * InMat)
```

[Разбор связанной реализации](symbols-0356.md#sym-355001)

<a id="sym-356133"></a>

## UWaterBodyRiverComponent::SetOceanTransitionMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 38 · prototype

```
UE_API void UWaterBodyRiverComponent::SetOceanTransitionMaterial(UMaterialInterface * InMat)
```

[Разбор связанной реализации](symbols-0356.md#sym-355002)

<a id="sym-356134"></a>

## UWaterBodyRiverComponent::SetLakeAndOceanTransitionMaterials

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 41 · prototype

```
UE_API void UWaterBodyRiverComponent::SetLakeAndOceanTransitionMaterials(UMaterialInterface * InLakeTransition,UMaterialInterface * InOceanTransition)
```

[Разбор связанной реализации](symbols-0356.md#sym-355003)

<a id="sym-356135"></a>

## UWaterBodyRiverComponent::GetRiverWidthAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 45 · prototype

```
UE_API float UWaterBodyRiverComponent::GetRiverWidthAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355004)

<a id="sym-356136"></a>

## UWaterBodyRiverComponent::GetRiverDepthAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 48 · prototype

```
UE_API float UWaterBodyRiverComponent::GetRiverDepthAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355005)

<a id="sym-356137"></a>

## UWaterBodyRiverComponent::SetRiverWidthAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 51 · prototype

```
UE_API void UWaterBodyRiverComponent::SetRiverWidthAtSplineInputKey(float InKey,float InWidth)
```

[Разбор связанной реализации](symbols-0356.md#sym-355006)

<a id="sym-356138"></a>

## UWaterBodyRiverComponent::SetRiverDepthAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 54 · prototype

```
UE_API void UWaterBodyRiverComponent::SetRiverDepthAtSplineInputKey(float InKey,float InDepth)
```

[Разбор связанной реализации](symbols-0356.md#sym-355007)

<a id="sym-356139"></a>

## UWaterBodyRiverComponent::Reset

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 58 · prototype

```
UE_API void UWaterBodyRiverComponent::Reset()
```

[Разбор связанной реализации](symbols-0356.md#sym-355008)

Комментарий исходника

```
UWaterBodyComponent Interface
```

<a id="sym-356140"></a>

## UWaterBodyRiverComponent::UpdateMaterialInstances

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 59 · prototype

```
UE_API void UWaterBodyRiverComponent::UpdateMaterialInstances()
```

[Разбор связанной реализации](symbols-0355.md#sym-355000)

<a id="sym-356141"></a>

## UWaterBodyRiverComponent::OnUpdateBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 60 · prototype

```
UE_API void UWaterBodyRiverComponent::OnUpdateBody(bool bWithExclusionVolumes)
```

[Разбор связанной реализации](symbols-0355.md#sym-354995)

<a id="sym-356142"></a>

## UWaterBodyRiverComponent::GenerateWaterBodyMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 61 · prototype

```
UE_API bool UWaterBodyRiverComponent::GenerateWaterBodyMesh(UE::Geometry::FDynamicMesh3 & OutMesh,UE::Geometry::FDynamicMesh3 * OutDilatedMesh=nullptr) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354998)

<a id="sym-356143"></a>

## UWaterBodyRiverComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 63 · prototype

```
UE_API FBoxSphereBounds UWaterBodyRiverComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0355.md#sym-354999)

<a id="sym-356144"></a>

## UWaterBodyRiverComponent::OnPostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 65 · prototype

```
UE_API void UWaterBodyRiverComponent::OnPostEditChangeProperty(FOnWaterBodyChangedParams & InOutOnWaterBodyChangedParams)
```

[Разбор связанной реализации](symbols-0356.md#sym-355019)

<a id="sym-356145"></a>

## UWaterBodyRiverComponent::GetWaterSpriteTextureName

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 67 · prototype

```
UE_API const TCHAR * UWaterBodyRiverComponent::GetWaterSpriteTextureName() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355020)

<a id="sym-356146"></a>

## UWaterBodyRiverComponent::CreateOrUpdateLakeTransitionMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 70 · prototype

```
UE_API void UWaterBodyRiverComponent::CreateOrUpdateLakeTransitionMID()
```

[Разбор связанной реализации](symbols-0356.md#sym-355015)

<a id="sym-356147"></a>

## UWaterBodyRiverComponent::CreateOrUpdateOceanTransitionMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 71 · prototype

```
UE_API void UWaterBodyRiverComponent::CreateOrUpdateOceanTransitionMID()
```

[Разбор связанной реализации](symbols-0356.md#sym-355016)

<a id="sym-356148"></a>

## UWaterBodyRiverComponent::GenerateMeshes

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 73 · prototype

```
UE_API void UWaterBodyRiverComponent::GenerateMeshes()
```

[Разбор связанной реализации](symbols-0356.md#sym-355017)

<a id="sym-356149"></a>

## UWaterBodyRiverComponent::UpdateSplineMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyRiverComponent.h, строка 74 · prototype

```
UE_API void UWaterBodyRiverComponent::UpdateSplineMesh(USplineMeshComponent * MeshComp,int32 SplinePointIndex)
```

[Разбор связанной реализации](symbols-0356.md#sym-355018)

<a id="sym-356150"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 51 · prototype

```
ENUM_CLASS_FLAGS(EWaterBodyQueryFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-356151"></a>

## FWaterBodyQueryResult::FWaterBodyQueryResult

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 85 · function

```
FWaterBodyQueryResult::FWaterBodyQueryResult(const TOptional<float> & InSplineInputKey=TOptional<float> ())
```

AST · строки 85–88

```
86 Инициализирует — : SplineInputKey(InSplineInputKey)
87 Пустое тело функции.
```

<a id="sym-356152"></a>

## FWaterBodyQueryResult::GetQueryFlags

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 90 · function

```
EWaterBodyQueryFlags FWaterBodyQueryResult::GetQueryFlags() const
```

AST · строки 90–90

```
90 Возвращает QueryFlags
```

<a id="sym-356153"></a>

## FWaterBodyQueryResult::GetWaterPlaneLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 91 · function

```
const FVector & FWaterBodyQueryResult::GetWaterPlaneLocation() const
```

Границы Ctags · строки 91–91

```
91 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeLocation)
91 Возвращает WaterPlaneLocation
```

<a id="sym-356154"></a>

## FWaterBodyQueryResult::GetWaterSurfaceLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 92 · function

```
const FVector & FWaterBodyQueryResult::GetWaterSurfaceLocation() const
```

Границы Ctags · строки 92–92

```
92 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeLocation)
92 Возвращает WaterSurfaceLocation
```

<a id="sym-356155"></a>

## FWaterBodyQueryResult::GetWaterPlaneNormal

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 93 · function

```
const FVector & FWaterBodyQueryResult::GetWaterPlaneNormal() const
```

Границы Ctags · строки 93–93

```
93 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeNormal)
93 Возвращает WaterPlaneNormal
```

<a id="sym-356156"></a>

## FWaterBodyQueryResult::GetWaterSurfaceNormal

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 94 · function

```
const FVector & FWaterBodyQueryResult::GetWaterSurfaceNormal() const
```

Границы Ctags · строки 94–94

```
94 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeNormal)
94 Возвращает WaterSurfaceNormal
```

<a id="sym-356157"></a>

## FWaterBodyQueryResult::GetWaterPlaneDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 95 · function

```
float FWaterBodyQueryResult::GetWaterPlaneDepth() const
```

AST · строки 95–95

```
95 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeDepth)
95 Возвращает WaterPlaneDepth
```

<a id="sym-356158"></a>

## FWaterBodyQueryResult::GetWaterSurfaceDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 96 · function

```
float FWaterBodyQueryResult::GetWaterSurfaceDepth() const
```

AST · строки 96–96

```
96 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeDepth)
96 Возвращает WaterSurfaceDepth
```

<a id="sym-356159"></a>

## FWaterBodyQueryResult::GetWaveInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 97 · function

```
const FWaveInfo & FWaterBodyQueryResult::GetWaveInfo() const
```

Границы Ctags · строки 97–97

```
97 Вызывает check(EnumHasAnyFlags(QueryFlags, EWaterBodyQueryFlags::IncludeWaves))
97 Возвращает WaveInfo
```

<a id="sym-356160"></a>

## FWaterBodyQueryResult::GetImmersionDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 98 · function

```
float FWaterBodyQueryResult::GetImmersionDepth() const
```

AST · строки 98–98

```
98 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeImmersionDepth)
98 Возвращает ImmersionDepth
```

<a id="sym-356161"></a>

## FWaterBodyQueryResult::IsInWater

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 99 · function

```
bool FWaterBodyQueryResult::IsInWater() const
```

AST · строки 99–99

```
99 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeImmersionDepth)
99 Возвращает (ImmersionDepth > 0.f)
```

<a id="sym-356162"></a>

## FWaterBodyQueryResult::GetVelocity

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 100 · function

```
const FVector & FWaterBodyQueryResult::GetVelocity() const
```

Границы Ctags · строки 100–100

```
100 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeVelocity)
100 Возвращает Velocity
```

<a id="sym-356163"></a>

## FWaterBodyQueryResult::GetSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 101 · function

```
const TOptional<float> & FWaterBodyQueryResult::GetSplineInputKey() const
```

Границы Ctags · строки 101–101

```
101 Возвращает SplineInputKey
```

<a id="sym-356164"></a>

## FWaterBodyQueryResult::IsInExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 102 · function

```
bool FWaterBodyQueryResult::IsInExclusionVolume() const
```

AST · строки 102–102

```
102 Возвращает bIsInExclusionVolume
```

<a id="sym-356165"></a>

## FWaterBodyQueryResult::SetQueryFlags

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 104 · function

```
void FWaterBodyQueryResult::SetQueryFlags(EWaterBodyQueryFlags InFlags)
```

Выполняет присваивание QueryFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в QueryFlags значение InFlags
```

<a id="sym-356166"></a>

## FWaterBodyQueryResult::LazilyComputeSplineKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 105 · prototype

```
float FWaterBodyQueryResult::LazilyComputeSplineKey(const UWaterBodyComponent & InWaterBodyComponent,const FVector & InWorldLocation)
```

[Разбор связанной реализации](symbols-0356.md#sym-355021)

<a id="sym-356167"></a>

## FWaterBodyQueryResult::LazilyComputeSplineKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 106 · prototype

```
float FWaterBodyQueryResult::LazilyComputeSplineKey(const FWaterSplineDataPhysics & InWaterSpline,const FVector & InWorldLocation)
```

[Разбор связанной реализации](symbols-0356.md#sym-355022)

<a id="sym-356168"></a>

## FWaterBodyQueryResult::SetWaterPlaneLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 107 · function

```
void FWaterBodyQueryResult::SetWaterPlaneLocation(const FVector & InValue)
```

AST · строки 107–107

```
107 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeLocation)
107 Записывает в WaterPlaneLocation значение InValue
```

<a id="sym-356169"></a>

## FWaterBodyQueryResult::SetWaterSurfaceLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 108 · function

```
void FWaterBodyQueryResult::SetWaterSurfaceLocation(const FVector & InValue)
```

AST · строки 108–108

```
108 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeLocation)
108 Записывает в WaterSurfaceLocation значение InValue
```

<a id="sym-356170"></a>

## FWaterBodyQueryResult::SetWaterPlaneNormal

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 109 · function

```
void FWaterBodyQueryResult::SetWaterPlaneNormal(const FVector & InValue)
```

AST · строки 109–109

```
109 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeNormal)
109 Записывает в WaterPlaneNormal значение InValue
```

<a id="sym-356171"></a>

## FWaterBodyQueryResult::SetWaterSurfaceNormal

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 110 · function

```
void FWaterBodyQueryResult::SetWaterSurfaceNormal(const FVector & InValue)
```

AST · строки 110–110

```
110 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeNormal)
110 Записывает в WaterSurfaceNormal значение InValue
```

<a id="sym-356172"></a>

## FWaterBodyQueryResult::SetWaterPlaneDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 111 · function

```
void FWaterBodyQueryResult::SetWaterPlaneDepth(float InValue)
```

AST · строки 111–111

```
111 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeDepth)
111 Записывает в WaterPlaneDepth значение InValue
```

<a id="sym-356173"></a>

## FWaterBodyQueryResult::SetWaterSurfaceDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 112 · function

```
void FWaterBodyQueryResult::SetWaterSurfaceDepth(float InValue)
```

AST · строки 112–112

```
112 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeDepth)
112 Записывает в WaterSurfaceDepth значение InValue
```

<a id="sym-356174"></a>

## FWaterBodyQueryResult::SetWaveInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 113 · function

```
void FWaterBodyQueryResult::SetWaveInfo(const FWaveInfo & InValue)
```

AST · строки 113–113

```
113 Вызывает check(EnumHasAllFlags(QueryFlags, EWaterBodyQueryFlags::IncludeWaves))
113 Записывает в WaveInfo значение InValue
```

<a id="sym-356175"></a>

## FWaterBodyQueryResult::SetImmersionDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 114 · function

```
void FWaterBodyQueryResult::SetImmersionDepth(float InValue)
```

AST · строки 114–114

```
114 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeImmersionDepth)
114 Записывает в ImmersionDepth значение InValue
```

<a id="sym-356176"></a>

## FWaterBodyQueryResult::SetVelocity

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 115 · function

```
void FWaterBodyQueryResult::SetVelocity(const FVector & InValue)
```

AST · строки 115–115

```
115 Вызывает check(QueryFlags & EWaterBodyQueryFlags::ComputeVelocity)
115 Записывает в Velocity значение InValue
```

<a id="sym-356177"></a>

## FWaterBodyQueryResult::SetIsInExclusionVolume

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 116 · function

```
void FWaterBodyQueryResult::SetIsInExclusionVolume(bool bInValue)
```

Выполняет присваивание bIsInExclusionVolume из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в bIsInExclusionVolume значение bInValue
```

<a id="sym-356178"></a>

## FWaterSplineMetadataPhysics::FWaterSplineMetadataPhysics

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 156 · function

```
FWaterSplineMetadataPhysics::FWaterSplineMetadataPhysics()
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-356179"></a>

## FWaterSplineMetadataPhysics::operator =

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 157 · prototype

```
FWaterSplineMetadataPhysics & FWaterSplineMetadataPhysics::operator =(const UWaterSplineMetadata * Metadata)
```

[Разбор связанной реализации](symbols-0356.md#sym-355039)

<a id="sym-356180"></a>

## FWaterSplineDataPhysics::FWaterSplineDataPhysics

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 166 · function

```
FWaterSplineDataPhysics::FWaterSplineDataPhysics()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-356181"></a>

## FWaterSplineDataPhysics::FWaterSplineDataPhysics

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 167 · prototype

```
FWaterSplineDataPhysics::FWaterSplineDataPhysics(UWaterSplineComponent * WaterSplineComponent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355028)

<a id="sym-356182"></a>

## FWaterSplineDataPhysics::operator =

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 168 · prototype

```
FWaterSplineDataPhysics & FWaterSplineDataPhysics::operator =(const UWaterSplineComponent * WaterSplineComponent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355029)

<a id="sym-356183"></a>

## FWaterSplineDataPhysics::FindInputKeyClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 169 · prototype

```
float FWaterSplineDataPhysics::FindInputKeyClosestToWorldLocation(const FVector & WorldLocation) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355023)

<a id="sym-356184"></a>

## FWaterSplineDataPhysics::GetLocationAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 170 · prototype

```
FVector FWaterSplineDataPhysics::GetLocationAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace=ESplineCoordinateSpace::World) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355027)

<a id="sym-356185"></a>

## FWaterSplineDataPhysics::GetUpVectorAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 171 · prototype

```
FVector FWaterSplineDataPhysics::GetUpVectorAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace=ESplineCoordinateSpace::World) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355024)

<a id="sym-356186"></a>

## FWaterSplineDataPhysics::GetQuaternionAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 172 · prototype

```
FQuat FWaterSplineDataPhysics::GetQuaternionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace=ESplineCoordinateSpace::World) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355025)

<a id="sym-356187"></a>

## FWaterSplineDataPhysics::GetDirectionAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 173 · prototype

```
FVector FWaterSplineDataPhysics::GetDirectionAtSplineInputKey(float InKey,ESplineCoordinateSpace::Type CoordinateSpace=ESplineCoordinateSpace::World) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355026)

<a id="sym-356188"></a>

## FSolverSafeWaterBodyData::FSolverSafeWaterBodyData

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 191 · function

```
FSolverSafeWaterBodyData::FSolverSafeWaterBodyData()
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-356189"></a>

## FSolverSafeWaterBodyData::FSolverSafeWaterBodyData

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 192 · prototype

```
FSolverSafeWaterBodyData::FSolverSafeWaterBodyData(UWaterBodyComponent * WaterBodyComponent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355030)

<a id="sym-356190"></a>

## FSolverSafeWaterBodyData::QueryWaterInfoClosestToWorldLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 194 · prototype

```
FWaterBodyQueryResult FSolverSafeWaterBodyData::QueryWaterInfoClosestToWorldLocation(const FVector & InWorldLocation,EWaterBodyQueryFlags InQueryFlags,float InWaveReferenceTime,const TOptional<float> & InSplineInputKey=TOptional<float> ()) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355031)

<a id="sym-356191"></a>

## FSolverSafeWaterBodyData::GetWaterVelocityAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 195 · prototype

```
float FSolverSafeWaterBodyData::GetWaterVelocityAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355032)

<a id="sym-356192"></a>

## FSolverSafeWaterBodyData::GetWaterVelocityVectorAtSplineInputKey

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 196 · prototype

```
FVector FSolverSafeWaterBodyData::GetWaterVelocityVectorAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355033)

<a id="sym-356193"></a>

## FSolverSafeWaterBodyData::WaterBodyTypeSupportsWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 197 · function

```
bool FSolverSafeWaterBodyData::WaterBodyTypeSupportsWaves() const
```

AST · строки 197–197

```
197 Возвращает (WaterBodyType == EWaterBodyType::Lake || WaterBodyType == EWaterBodyType::Ocean)
```

<a id="sym-356194"></a>

## FSolverSafeWaterBodyData::CheckAndAjustQueryFlags

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 198 · prototype

```
EWaterBodyQueryFlags FSolverSafeWaterBodyData::CheckAndAjustQueryFlags(EWaterBodyQueryFlags InQueryFlags) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355034)

<a id="sym-356195"></a>

## FSolverSafeWaterBodyData::GetWaveInfoAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 205 · prototype

```
bool FSolverSafeWaterBodyData::GetWaveInfoAtPosition(const FVector & InPosition,float InWaterDepth,float InWaveReferenceTime,bool bInSimpleWaves,FWaveInfo & InOutWaveInfo) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355038)

Комментарий исходника

```
Fills wave-related information at the given world position and for this water depth.
- InPosition : water surface position at which to query the wave information
- InWaterDepth : water depth at this location
- bSimpleWaves : true for the simple version (faster computation, lesser accuracy, doesn't perturb the normal)
- FWaveInfo : input/output : the structure's field must be initialized prior to the call (e.g. InOutWaveInfo.Normal is the unperturbed normal)
Returns true if waves are supported, false otherwise.
```

<a id="sym-356196"></a>

## FSolverSafeWaterBodyData::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 206 · prototype

```
float FSolverSafeWaterBodyData::GetWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime,FVector & OutNormal) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355035)

<a id="sym-356197"></a>

## FSolverSafeWaterBodyData::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 208 · prototype

```
float FSolverSafeWaterBodyData::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355036)

Комментарий исходника

```
Computes the raw wave perturbation of the water height only (simple version : faster computation)
```

<a id="sym-356198"></a>

## FSolverSafeWaterBodyData::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyTypes.h, строка 210 · prototype

```
float FSolverSafeWaterBodyData::GetWaveAttenuationFactor(const FVector & InPosition,float InWaterDepth) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355037)

Комментарий исходника

```
Computes the attenuation factor to apply to the raw wave perturbation. Attenuates : normal/wave height/max wave height.
```

<a id="sym-356199"></a>

## FWaterBodyWeightmapSettings::FWaterBodyWeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBodyWeightmapSettings.h, строка 15 · function

```
FWaterBodyWeightmapSettings::FWaterBodyWeightmapSettings()
```

AST · строки 15–23

```
16 Инициализирует — : FalloffWidth(512.f) , EdgeOffset(0) , ModulationTexture(nullptr) , TextureTiling(4.0f) , TextureInfluence(.5f) , Midpoint(0.5f) , FinalOpacity(1.0f)
23 Пустое тело функции.
```

<a id="sym-356200"></a>

## IWaterBrushActorInterface::GENERATED_IINTERFACE_BODY

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 28 · prototype

```
IWaterBrushActorInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-356201"></a>

## IWaterBrushActorInterface::AffectsWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 38 · prototype

```
bool IWaterBrushActorInterface::AffectsWaterMesh() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356202"></a>

## IWaterBrushActorInterface::CanEverAffectWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 43 · prototype

```
bool IWaterBrushActorInterface::CanEverAffectWaterMesh() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356203"></a>

## IWaterBrushActorInterface::CanEverAffectWaterInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 48 · prototype

```
bool IWaterBrushActorInterface::CanEverAffectWaterInfo() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356204"></a>

## IWaterBrushActorInterface::GetWaterCurveSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 54 · prototype

```
const FWaterCurveSettings & IWaterBrushActorInterface::GetWaterCurveSettings() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356205"></a>

## IWaterBrushActorInterface::GetWaterHeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 59 · prototype

```
const FWaterBodyHeightmapSettings & IWaterBrushActorInterface::GetWaterHeightmapSettings() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356206"></a>

## IWaterBrushActorInterface::GetLayerWeightmapSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 64 · prototype

```
const TMap<FName,FWaterBodyWeightmapSettings> & IWaterBrushActorInterface::GetLayerWeightmapSettings() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356207"></a>

## IWaterBrushActorInterface::GetBrushRenderTargetFormat

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 69 · prototype

```
ETextureRenderTargetFormat IWaterBrushActorInterface::GetBrushRenderTargetFormat() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356208"></a>

## IWaterBrushActorInterface::GetBrushRenderableComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 74 · prototype

```
UE_API TArray<UPrimitiveComponent * > IWaterBrushActorInterface::GetBrushRenderableComponents() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355103)

Комментарий исходника

```
Returns an ordered list of components to render in the actor brush render pass (e.g. USplineMeshComponents for rivers)
```

<a id="sym-356209"></a>

## IWaterBrushActorInterface::GetBrushRenderDependencies

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 79 · prototype

```
void IWaterBrushActorInterface::GetBrushRenderDependencies(TSet<UObject * > & OutDependencies) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356210"></a>

## IWaterBrushActorInterface::FWaterBrushActorChangedEventParams::FWaterBrushActorChangedEventParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 86 · function

```
IWaterBrushActorInterface::FWaterBrushActorChangedEventParams::FWaterBrushActorChangedEventParams(IWaterBrushActorInterface * InWaterBrushActor,const FPropertyChangedEvent & InPropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

AST · строки 86–89

```
87 Инициализирует — : WaterBrushActor(InWaterBrushActor) , PropertyChangedEvent(InPropertyChangedEvent)
89 Пустое тело функции.
```

<a id="sym-356211"></a>

## IWaterBrushActorInterface::DECLARE_EVENT_OneParam

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 110 · prototype

```
IWaterBrushActorInterface::DECLARE_EVENT_OneParam(IWaterBrushActorInterface,FWaterBrushActorChangedEvent,const FWaterBrushActorChangedEventParams &)
```

Явное объявление · строки 110–110

```
Объявляет событие. Аргументы объявления — (IWaterBrushActorInterface,FWaterBrushActorChangedEvent,const FWaterBrushActorChangedEventParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-356212"></a>

## IWaterBrushActorInterface::GetOnWaterBrushActorChangedEvent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 111 · prototype

```
UE_API FWaterBrushActorChangedEvent & IWaterBrushActorInterface::GetOnWaterBrushActorChangedEvent()
```

[Разбор связанной реализации](symbols-0356.md#sym-355104)

<a id="sym-356213"></a>

## IWaterBrushActorInterface::BroadcastWaterBrushActorChangedEvent

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushActorInterface.h, строка 113 · function

```
void IWaterBrushActorInterface::BroadcastWaterBrushActorChangedEvent(const FWaterBrushActorChangedEventParams & InParams)
```

AST · строки 113–123

```
115 Если (GIsEditor)
117   Объявляет — FWaterBrushActorChangedEvent& Event = GetOnWaterBrushActorChangedEvent();
118   Если (Event.IsBound())
120     Вызывает Event.Broadcast(InParams)
```

<a id="sym-356214"></a>

## FWaterBrushEffectBlurring::FWaterBrushEffectBlurring

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushEffects.h, строка 15 · function

```
FWaterBrushEffectBlurring::FWaterBrushEffectBlurring()
```

AST · строки 15–18

```
16 Инициализирует — : bBlurShape(true) , Radius(2)
18 Пустое тело функции.
```

<a id="sym-356215"></a>

## FWaterBrushEffectCurlNoise::FWaterBrushEffectCurlNoise

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushEffects.h, строка 33 · function

```
FWaterBrushEffectCurlNoise::FWaterBrushEffectCurlNoise()
```

AST · строки 33–38

```
34 Инициализирует — : Curl1Amount(0) , Curl2Amount(0) , Curl1Tiling(16.0) , Curl2Tiling(3.0)
38 Пустое тело функции.
```

<a id="sym-356216"></a>

## FWaterBrushEffectCurves::FWaterBrushEffectCurves

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushEffects.h, строка 58 · function

```
FWaterBrushEffectCurves::FWaterBrushEffectCurves()
```

AST · строки 58–64

```
59 Инициализирует — : bUseCurveChannel(true) , ElevationCurveAsset(nullptr) , ChannelEdgeOffset(0.0f) , ChannelDepth(0.0f) , CurveRampWidth(512.0f)
64 Пустое тело функции.
```

<a id="sym-356217"></a>

## FWaterBrushEffectDisplacement::FWaterBrushEffectDisplacement

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushEffects.h, строка 88 · function

```
FWaterBrushEffectDisplacement::FWaterBrushEffectDisplacement()
```

AST · строки 88–95

```
89 Инициализирует — : DisplacementHeight(0) , DisplacementTiling(0) , Texture(nullptr) , Midpoint(-128.0f) , Channel(0,0,0,1) , WeightmapInfluence(0.0f)
95 Пустое тело функции.
```

<a id="sym-356218"></a>

## FWaterBrushEffectTerracing::FWaterBrushEffectTerracing

Plugins/Experimental/Water/Source/Runtime/Public/WaterBrushEffects.h, строка 134 · function

```
FWaterBrushEffectTerracing::FWaterBrushEffectTerracing()
```

AST · строки 134–140

```
135 Инициализирует — : TerraceAlpha(0.0f) , TerraceSpacing(256.0f) , TerraceSmoothness(0.0f) , MaskLength(0.0f) , MaskStartOffset(0.0f)
140 Пустое тело функции.
```

<a id="sym-356219"></a>

## IWaterEditorServices::~IWaterEditorServices

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 16 · prototype

```
IWaterEditorServices::~IWaterEditorServices()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-356220"></a>

## IWaterEditorServices::RegisterWaterActorSprite

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 18 · prototype

```
void IWaterEditorServices::RegisterWaterActorSprite(UClass * InClass,UTexture2D * Texture)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356221"></a>

## IWaterEditorServices::GetWaterActorSprite

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 19 · prototype

```
UTexture2D * IWaterEditorServices::GetWaterActorSprite(UClass * InClass) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356222"></a>

## IWaterEditorServices::GetErrorSprite

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 20 · prototype

```
UTexture2D * IWaterEditorServices::GetErrorSprite() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356223"></a>

## IWaterEditorServices::TryMarkPackageAsModified

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 26 · prototype

```
bool IWaterEditorServices::TryMarkPackageAsModified(UPackage * InPackage)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356224"></a>

## IWaterEditorServices::HasAnyModifiedPackages

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 27 · prototype

```
bool IWaterEditorServices::HasAnyModifiedPackages() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356225"></a>

## IWaterEditorServices::ForEachModifiedPackage

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 28 · prototype

```
void IWaterEditorServices::ForEachModifiedPackage(const TFunctionRef<bool (UPackage *)> & Func) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356226"></a>

## IWaterEditorServices::ClearModifiedPackages

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 29 · prototype

```
void IWaterEditorServices::ClearModifiedPackages()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356227"></a>

## IWaterEditorServices::DirtyAllModifiedPackages

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 30 · prototype

```
void IWaterEditorServices::DirtyAllModifiedPackages()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356228"></a>

## IWaterEditorServices::GetShouldUpdateWaterMeshDuringInteractiveChanges

Plugins/Experimental/Water/Source/Runtime/Public/WaterEditorServices.h, строка 32 · prototype

```
bool IWaterEditorServices::GetShouldUpdateWaterMeshDuringInteractiveChanges() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356229"></a>

## FWaterFalloffSettings::FWaterFalloffSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterFalloffSettings.h, строка 18 · prototype

```
FWaterFalloffSettings::FWaterFalloffSettings()
```

[Разбор связанной реализации](symbols-0356.md#sym-355105)

<a id="sym-356230"></a>

## FWaterIconHelper::EnsureSpriteComponentCreated

Plugins/Experimental/Water/Source/Runtime/Public/WaterIconHelper.h, строка 19 · function

```
UBillboardComponent * FWaterIconHelper::EnsureSpriteComponentCreated(ActorType * Actor,const TCHAR * InIconTextureName)
```

AST · строки 19–22

```
21 Возвращает EnsureSpriteComponentCreated_Internal(Actor, ActorType::StaticClass(), InIconTextureName)
```

<a id="sym-356231"></a>

## FWaterIconHelper::UpdateSpriteComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterIconHelper.h, строка 25 · prototype

```
void FWaterIconHelper::UpdateSpriteComponent(AActor * Actor,UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0356.md#sym-355107)

Комментарий исходника

```
Updates the texture/scale/position of the actor's billboard component, if any
```

<a id="sym-356232"></a>

## FWaterIconHelper::EnsureSpriteComponentCreated_Internal

Plugins/Experimental/Water/Source/Runtime/Public/WaterIconHelper.h, строка 28 · prototype

```
UBillboardComponent * FWaterIconHelper::EnsureSpriteComponentCreated_Internal(AActor * Actor,UClass * InClass,const TCHAR * InIconTextureName)
```

[Разбор связанной реализации](symbols-0356.md#sym-355106)

<a id="sym-356233"></a>

## TWaterInstanceDataBuffers::TWaterInstanceDataBuffers

Plugins/Experimental/Water/Source/Runtime/Public/WaterInstanceDataBuffer.h, строка 13 · function

```
TWaterInstanceDataBuffers::TWaterInstanceDataBuffers(int32 InInstanceCount)
```

AST · строки 13–33

```
15 Вызывает ENQUEUE_RENDER_COMMAND(AllocateWaterInstanceDataBuffer) ( [this, InInstanceCount](FRHICommandListImmediate& RHICmdList) { const int32 SizeInBytes = Align<int32>(InInstanceCount * sizeof(FVector4f), 4 * 1024); const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("WaterInstanceDataBuffers"), SizeInBytes) .AddUsage(EBufferUsageFlags::Dynamic) .DetermineInitialState(); for (int32 i = 0; i < NumBuffers; ++i) { Buffer[i] = RHICmdList.CreateBuffer(CreateDesc); BufferMemory[i] = TArrayView<FVector4f>(); } } )
```

<a id="sym-356234"></a>

## TWaterInstanceDataBuffers::TWaterInstanceDataBuffers::__anon29875de80102

Plugins/Experimental/Water/Source/Runtime/Public/WaterInstanceDataBuffer.h, строка 18 · function

```
TWaterInstanceDataBuffers::TWaterInstanceDataBuffers::__anon29875de80102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 18–31

```
17 Захват лямбды — [this, InInstanceCount]
19 Объявляет — const int32 SizeInBytes = Align<int32>(InInstanceCount * sizeof(FVector4f), 4 * 1024);
21 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("WaterInstanceDataBuffers"), SizeInBytes) .AddUsage(EBufferUsageFlags::Dynamic) .DetermineInitialState();
26 Цикл — for (int32 i = 0; i < NumBuffers; ++i)
28   Записывает в Buffer[i] значение RHICmdList.CreateBuffer(CreateDesc)
29   Записывает в BufferMemory[i] значение TArrayView<FVector4f>()
```

<a id="sym-356235"></a>

## TWaterInstanceDataBuffers::~TWaterInstanceDataBuffers

Plugins/Experimental/Water/Source/Runtime/Public/WaterInstanceDataBuffer.h, строка 35 · function

```
TWaterInstanceDataBuffers::~TWaterInstanceDataBuffers()
```

AST · строки 35–41

```
37 Цикл — for (int32 i = 0; i < NumBuffers; ++i)
39   Вызывает Buffer[i].SafeRelease()
```

<a id="sym-356236"></a>

## TWaterInstanceDataBuffers::Lock

Plugins/Experimental/Water/Source/Runtime/Public/WaterInstanceDataBuffer.h, строка 43 · function

```
void TWaterInstanceDataBuffers::Lock(FRHICommandListBase & RHICmdList,int32 InInstanceCount)
```

AST · строки 43–49

```
45 Цикл — for (int32 i = 0; i < NumBuffers; ++i)
47   Записывает в BufferMemory[i] значение Lock(RHICmdList, InInstanceCount, i)
```

<a id="sym-356237"></a>

## TWaterInstanceDataBuffers::Unlock

Plugins/Experimental/Water/Source/Runtime/Public/WaterInstanceDataBuffer.h, строка 51 · function

```
void TWaterInstanceDataBuffers::Unlock(FRHICommandListBase & RHICmdList)
```

AST · строки 51–58

```
53 Цикл — for (int32 i = 0; i < NumBuffers; ++i)
55   Вызывает Unlock(RHICmdList, i)
56   Записывает в BufferMemory[i] значение TArrayView<FVector4f>()
```

<a id="sym-356238"></a>

## TWaterInstanceDataBuffers::GetBuffer

Plugins/Experimental/Water/Source/Runtime/Public/WaterInstanceDataBuffer.h, строка 60 · function

```
FBufferRHIRef TWaterInstanceDataBuffers::GetBuffer(int32 InBufferID) const
```

Возвращает результат индексирования Buffer значением InBufferID. Проверка допустимости индекса внутри оператора [] зависит от типа Buffer.

AST · строки 60–63

```
62 Возвращает Buffer[InBufferID]
```

<a id="sym-356239"></a>

## TWaterInstanceDataBuffers::GetBufferMemory

Plugins/Experimental/Water/Source/Runtime/Public/WaterInstanceDataBuffer.h, строка 65 · function

```
TArrayView<FVector4f> TWaterInstanceDataBuffers::GetBufferMemory(int32 InBufferID) const
```

AST · строки 65–69

```
67 Вызывает check(!BufferMemory[InBufferID].IsEmpty())
68 Возвращает BufferMemory[InBufferID]
```

<a id="sym-356240"></a>

## TWaterInstanceDataBuffers::Lock

Plugins/Experimental/Water/Source/Runtime/Public/WaterInstanceDataBuffer.h, строка 72 · function

```
TArrayView<FVector4f> TWaterInstanceDataBuffers::Lock(FRHICommandListBase & RHICmdList,int32 InInstanceCount,int32 InBufferID)
```

AST · строки 72–93

```
74 Объявляет — uint32 SizeInBytes = InInstanceCount * sizeof(FVector4f);
76 Если (SizeInBytes > Buffer[InBufferID]->GetSize())
78   Вызывает Buffer[InBufferID].SafeRelease()
81   Объявляет — uint32 AlignedSizeInBytes = Align<uint32>(SizeInBytes, 4 * 1024);
83   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(TEXT("WaterInstanceDataBuffers"), AlignedSizeInBytes) .AddUsage(EBufferUsageFlags::Dynamic) .DetermineInitialState();
88   Записывает в Buffer[InBufferID] значение RHICmdList.CreateBuffer(CreateDesc)
91 Объявляет — FVector4f* Data = reinterpret_cast<FVector4f*>(RHICmdList.LockBuffer(Buffer[InBufferID], 0, SizeInBytes, RLM_WriteOnly));
92 Возвращает TArrayView<FVector4f>(Data, InInstanceCount)
```

<a id="sym-356241"></a>

## TWaterInstanceDataBuffers::Unlock

Plugins/Experimental/Water/Source/Runtime/Public/WaterInstanceDataBuffer.h, строка 95 · function

```
void TWaterInstanceDataBuffers::Unlock(FRHICommandListBase & RHICmdList,int32 InBufferID)
```

Передаёт управление RHICmdList.UnlockBuffer с аргументами Buffer[InBufferID]. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает RHICmdList.UnlockBuffer(Buffer[InBufferID])
```

<a id="sym-356242"></a>

## UWaterMeshComponent::UWaterMeshComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 24 · prototype

```
UE_API UWaterMeshComponent::UWaterMeshComponent()
```

[Разбор связанной реализации](symbols-0356.md#sym-355146)

<a id="sym-356243"></a>

## UWaterMeshComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 27 · prototype

```
UE_API void UWaterMeshComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0356.md#sym-355147)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-356244"></a>

## UWaterMeshComponent::PostInitProperties

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 28 · prototype

```
UE_API void UWaterMeshComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0356.md#sym-355149)

<a id="sym-356245"></a>

## UWaterMeshComponent::GetNumMaterials

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 32 · function

```
int32 UWaterMeshComponent::GetNumMaterials() const
```

AST · строки 32–32

```
32 Возвращает 0
```

<a id="sym-356246"></a>

## UWaterMeshComponent::CreateSceneProxy

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 36 · prototype

```
UE_API FPrimitiveSceneProxy * UWaterMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0356.md#sym-355150)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-356247"></a>

## UWaterMeshComponent::GetUsedMaterials

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 37 · prototype

```
UE_API void UWaterMeshComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355151)

<a id="sym-356248"></a>

## UWaterMeshComponent::SetMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 38 · prototype

```
UE_API void UWaterMeshComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0356.md#sym-355152)

<a id="sym-356249"></a>

## UWaterMeshComponent::ShouldRenderSelected

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 40 · prototype

```
UE_API bool UWaterMeshComponent::ShouldRenderSelected() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355153)

<a id="sym-356250"></a>

## UWaterMeshComponent::IsNavigationRelevant

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 45 · function

```
bool UWaterMeshComponent::IsNavigationRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-356251"></a>

## UWaterMeshComponent::CollectPSOPrecacheData

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 48 · prototype

```
UE_API void UWaterMeshComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-0356.md#sym-355148)

<a id="sym-356252"></a>

## UWaterMeshComponent::Update

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 50 · prototype

```
UE_API void UWaterMeshComponent::Update()
```

[Разбор связанной реализации](symbols-0356.md#sym-355168)

<a id="sym-356253"></a>

## UWaterMeshComponent::GetWaterMaterialRelevance

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 54 · prototype

```
UE_API FMaterialRelevance UWaterMeshComponent::GetWaterMaterialRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355155)

Комментарий исходника

```
Use this instead of GetMaterialRelevance, since this one will go over all materials from all tiles
```

<a id="sym-356254"></a>

## UWaterMeshComponent::GetWaterMaterialRelevance

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 55 · prototype

```
UE_API FMaterialRelevance UWaterMeshComponent::GetWaterMaterialRelevance(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355156)

<a id="sym-356255"></a>

## UWaterMeshComponent::GetWaterQuadTreeBuilder

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 57 · function

```
const FWaterQuadTreeBuilder & UWaterMeshComponent::GetWaterQuadTreeBuilder() const
```

Границы Ctags · строки 57–57

```
57 Возвращает WaterQuadTreeBuilder
```

<a id="sym-356256"></a>

## UWaterMeshComponent::GetUsedMaterialsSet

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 59 · function

```
const TSet<TObjectPtr<UMaterialInterface>> & UWaterMeshComponent::GetUsedMaterialsSet() const
```

Границы Ctags · строки 59–59

```
59 Возвращает UsedMaterials
```

<a id="sym-356257"></a>

## UWaterMeshComponent::MarkWaterMeshGridDirty

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 61 · function

```
void UWaterMeshComponent::MarkWaterMeshGridDirty()
```

Выполняет присваивание bNeedsRebuild из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в bNeedsRebuild значение true
```

<a id="sym-356258"></a>

## UWaterMeshComponent::GetTessellationFactor

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 63 · function

```
int32 UWaterMeshComponent::GetTessellationFactor() const
```

Возвращает результат FMath::Clamp с аргументами TessellationFactor + TessFactorBiasScalability, 1, 12. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает FMath::Clamp(TessellationFactor + TessFactorBiasScalability, 1, 12)
```

<a id="sym-356259"></a>

## UWaterMeshComponent::GetLODScale

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 65 · function

```
float UWaterMeshComponent::GetLODScale() const
```

AST · строки 65–65

```
65 Возвращает LODScale + LODScaleBiasScalability
```

<a id="sym-356260"></a>

## UWaterMeshComponent::GetExtentInTiles

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 67 · prototype

```
UE_API FIntPoint UWaterMeshComponent::GetExtentInTiles() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355160)

<a id="sym-356261"></a>

## UWaterMeshComponent::SetDynamicWaterMeshCenter

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 70 · function

```
void UWaterMeshComponent::SetDynamicWaterMeshCenter(const FVector2D & NewCenter)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-356262"></a>

## UWaterMeshComponent::GetDynamicWaterMeshCenter

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 72 · function

```
FVector2D UWaterMeshComponent::GetDynamicWaterMeshCenter() const
```

AST · строки 72–72

```
72 Возвращает FVector2D::ZeroVector
```

<a id="sym-356263"></a>

## UWaterMeshComponent::GetGlobalWaterMeshCenter

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 74 · prototype

```
UE_API FVector2D UWaterMeshComponent::GetGlobalWaterMeshCenter() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355157)

<a id="sym-356264"></a>

## UWaterMeshComponent::IsLocalOnlyTessellationEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 76 · prototype

```
UE_API bool UWaterMeshComponent::IsLocalOnlyTessellationEnabled() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355158)

<a id="sym-356265"></a>

## UWaterMeshComponent::SetTileSize

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 78 · prototype

```
UE_API void UWaterMeshComponent::SetTileSize(float NewTileSize)
```

[Разбор связанной реализации](symbols-0356.md#sym-355159)

<a id="sym-356266"></a>

## UWaterMeshComponent::GetTileSize

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 79 · function

```
float UWaterMeshComponent::GetTileSize() const
```

AST · строки 79–79

```
79 Возвращает TileSize
```

<a id="sym-356267"></a>

## UWaterMeshComponent::IsEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 97 · function

```
bool UWaterMeshComponent::IsEnabled() const
```

AST · строки 97–97

```
97 Возвращает bIsEnabled
```

<a id="sym-356268"></a>

## UWaterMeshComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 101 · prototype

```
UE_API FBoxSphereBounds UWaterMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355161)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-356269"></a>

## UWaterMeshComponent::RebuildWaterMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 105 · prototype

```
UE_API void UWaterMeshComponent::RebuildWaterMesh(float InTileSize,const FIntPoint & InExtentInTiles)
```

[Разбор связанной реализации](symbols-0356.md#sym-355163)

Комментарий исходника

```
Based on all water bodies in the scene, rebuild the water mesh
```

<a id="sym-356270"></a>

## UWaterMeshComponent::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshComponent.h, строка 161 · prototype

```
UE_API void UWaterMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355169)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-356271"></a>

## FViewWaterQuadTree::Update

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 58 · prototype

```
void FViewWaterQuadTree::Update(const FWaterQuadTreeBuilder & Builder,const FVector2D & CenterPosition)
```

[Разбор связанной реализации](symbols-0356.md#sym-355194)

Комментарий исходника

```
Rebuilds the quadtree at the specified position.
```

<a id="sym-356272"></a>

## FViewWaterQuadTree::TraverseGPUQuadTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 61 · prototype

```
void FViewWaterQuadTree::TraverseGPUQuadTree(FRDGBuilder & GraphBuilder,bool bDepthBufferIsPopulated)
```

[Разбор связанной реализации](symbols-0356.md#sym-355195)

Комментарий исходника

```
Traverses the GPU quadtree to build indirect draw calls and associated buffers. May also initialize the GPU quadtree if it wasn't initialized already.
```

<a id="sym-356273"></a>

## FViewWaterQuadTree::PrepareGPUQuadTreeForRendering

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 64 · prototype

```
FUserDataAndIndirectArgs FViewWaterQuadTree::PrepareGPUQuadTreeForRendering(const TArray<const FSceneView * > & Views,uint32 VisibilityMap,FMeshElementCollector & Collector,const FWaterQuadTreeConstants & QuadTreeConstants,const TArrayView<const EWaterMeshRenderGroupType> & BatchRenderGroups,FRHICommandListBase & RHICmdList) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355196)

Комментарий исходника

```
Allocates transient GPU resources to build indirect draw calls for the GPU quadtree and returns parameters needed by the water vertex factory to draw the quadtree.
```

<a id="sym-356274"></a>

## FViewWaterQuadTree::GetWaterLODParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 67 · prototype

```
FWaterLODParams FViewWaterQuadTree::GetWaterLODParams(const FVector & Position,float LODScale) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355197)

Комментарий исходника

```
Evaluates the CPU quadtree at the given position and returns parameters used for CPU quadtree draw call generation.
```

<a id="sym-356275"></a>

## FViewWaterQuadTree::GetWaterQuadTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 69 · function

```
const FWaterQuadTree & FViewWaterQuadTree::GetWaterQuadTree() const
```

Границы Ctags · строки 69–69

```
69 Возвращает WaterQuadTree
```

<a id="sym-356276"></a>

## FViewWaterQuadTree::GetWaterInstanceDataBuffers

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 70 · function

```
FWaterInstanceDataBuffersType * FViewWaterQuadTree::GetWaterInstanceDataBuffers() const
```

Возвращает результат WaterInstanceDataBuffers.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает WaterInstanceDataBuffers.Get()
```

<a id="sym-356277"></a>

## FViewWaterQuadTree::GetWaterMeshUserDataBuffers

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 71 · function

```
FWaterMeshUserDataBuffersType * FViewWaterQuadTree::GetWaterMeshUserDataBuffers() const
```

Возвращает результат WaterMeshUserDataBuffers.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает WaterMeshUserDataBuffers.Get()
```

<a id="sym-356278"></a>

## FViewWaterQuadTree::GetMinHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 72 · function

```
double FViewWaterQuadTree::GetMinHeight() const
```

AST · строки 72–72

```
72 Возвращает WaterQuadTreeMinHeight
```

<a id="sym-356279"></a>

## FViewWaterQuadTree::GetMaxHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 73 · function

```
double FViewWaterQuadTree::GetMaxHeight() const
```

AST · строки 73–73

```
73 Возвращает WaterQuadTreeMaxHeight
```

<a id="sym-356280"></a>

## FViewWaterQuadTree::BuildGPUQuadTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 97 · prototype

```
void FViewWaterQuadTree::BuildGPUQuadTree(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0356.md#sym-355198)

Комментарий исходника

```
Initializes the GPU quad tree.
```

<a id="sym-356281"></a>

## FWaterMeshSceneProxy::GetTypeHash

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 106 · function

```
SIZE_T FWaterMeshSceneProxy::GetTypeHash() const
```

AST · строки 106–110

```
108 Объявляет — static size_t UniquePointer;
109 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-356282"></a>

## FWaterMeshSceneProxy::FWaterMeshSceneProxy

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 112 · prototype

```
FWaterMeshSceneProxy::FWaterMeshSceneProxy(UWaterMeshComponent * Component)
```

[Разбор связанной реализации](symbols-0356.md#sym-355170)

<a id="sym-356283"></a>

## FWaterMeshSceneProxy::~FWaterMeshSceneProxy

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 114 · prototype

```
FWaterMeshSceneProxy::~FWaterMeshSceneProxy()
```

[Разбор связанной реализации](symbols-0356.md#sym-355171)

<a id="sym-356284"></a>

## FWaterMeshSceneProxy::CreateRenderThreadResources

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 116 · prototype

```
void FWaterMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0356.md#sym-355172)

<a id="sym-356285"></a>

## FWaterMeshSceneProxy::DestroyRenderThreadResources

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 118 · prototype

```
void FWaterMeshSceneProxy::DestroyRenderThreadResources()
```

[Разбор связанной реализации](symbols-0356.md#sym-355174)

<a id="sym-356286"></a>

## FWaterMeshSceneProxy::GetDynamicMeshElements

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 120 · prototype

```
void FWaterMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355176)

<a id="sym-356287"></a>

## FWaterMeshSceneProxy::GetOcclusionQueries

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 122 · prototype

```
const TArray<FBoxSphereBounds> * FWaterMeshSceneProxy::GetOcclusionQueries(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355177)

<a id="sym-356288"></a>

## FWaterMeshSceneProxy::AcceptOcclusionResults

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 124 · prototype

```
void FWaterMeshSceneProxy::AcceptOcclusionResults(const FSceneView * View,TArray<bool> * Results,int32 ResultsStart,int32 NumResults)
```

[Разбор связанной реализации](symbols-0356.md#sym-355178)

<a id="sym-356289"></a>

## FWaterMeshSceneProxy::GetViewRelevance

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 126 · prototype

```
FPrimitiveViewRelevance FWaterMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355191)

<a id="sym-356290"></a>

## FWaterMeshSceneProxy::HasSubprimitiveOcclusionQueries

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 128 · prototype

```
bool FWaterMeshSceneProxy::HasSubprimitiveOcclusionQueries() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355192)

<a id="sym-356291"></a>

## FWaterMeshSceneProxy::CanBeOccluded

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 130 · function

```
bool FWaterMeshSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 130–133

```
132 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-356292"></a>

## FWaterMeshSceneProxy::GetMemoryFootprint

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 135 · function

```
uint32 FWaterMeshSceneProxy::GetMemoryFootprint() const
```

AST · строки 135–138

```
137 Возвращает (sizeof(*this) + GetAllocatedSize())
```

<a id="sym-356293"></a>

## FWaterMeshSceneProxy::GetAllocatedSize

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 140 · function

```
uint32 FWaterMeshSceneProxy::GetAllocatedSize() const
```

AST · строки 140–143

```
142 Возвращает (FPrimitiveSceneProxy::GetAllocatedSize() + (WaterVertexFactories.GetAllocatedSize() + WaterVertexFactories.Num() * sizeof(FWaterVertexFactoryType)) + ViewQuadTrees.GetAllocatedSize())
```

<a id="sym-356294"></a>

## FWaterMeshSceneProxy::CreateHitProxies

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 146 · prototype

```
HHitProxy * FWaterMeshSceneProxy::CreateHitProxies(UPrimitiveComponent * Component,TArray<TRefCountPtr<HHitProxy>> & OutHitProxies)
```

[Разбор связанной реализации](symbols-0356.md#sym-355193)

<a id="sym-356295"></a>

## FWaterMeshSceneProxy::GetDynamicRayTracingInstances

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 155 · prototype

```
void FWaterMeshSceneProxy::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector)
```

[Разбор связанной реализации](symbols-0356.md#sym-355186)

<a id="sym-356296"></a>

## FWaterMeshSceneProxy::HasRayTracingRepresentation

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 156 · function

```
bool FWaterMeshSceneProxy::HasRayTracingRepresentation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 156–156

```
156 Возвращает true
```

<a id="sym-356297"></a>

## FWaterMeshSceneProxy::IsRayTracingRelevant

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 157 · function

```
bool FWaterMeshSceneProxy::IsRayTracingRelevant() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–157

```
157 Возвращает true
```

<a id="sym-356298"></a>

## FWaterMeshSceneProxy::CreateViewWaterQuadTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 161 · prototype

```
bool FWaterMeshSceneProxy::CreateViewWaterQuadTree(int32 Key,const FVector2D & CenterPosition)
```

[Разбор связанной реализации](symbols-0356.md#sym-355188)

Комментарий исходника

```
Creates and initializes a new quadtree centered around CenterPosition and associated with the given key. Returns true if the quadtree was created and false if it already exists.
```

<a id="sym-356299"></a>

## FWaterMeshSceneProxy::UpdateViewWaterQuadTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 163 · prototype

```
bool FWaterMeshSceneProxy::UpdateViewWaterQuadTree(int32 Key,const FVector2D & CenterPosition)
```

[Разбор связанной реализации](symbols-0356.md#sym-355189)

Комментарий исходника

```
Updates an existing quadtree by reconstructing it at a new CenterPosition. Returns true if the quadtree exists and was updated and false otherwise.
```

<a id="sym-356300"></a>

## FWaterMeshSceneProxy::DestroyViewWaterQuadTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 165 · prototype

```
void FWaterMeshSceneProxy::DestroyViewWaterQuadTree(int32 Key)
```

[Разбор связанной реализации](symbols-0356.md#sym-355190)

Комментарий исходника

```
Destroys the quadtree associated with Key.
```

<a id="sym-356301"></a>

## FWaterMeshSceneProxy::FindBestQuadTreeForViewLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 167 · prototype

```
int32 FWaterMeshSceneProxy::FindBestQuadTreeForViewLocation(const FVector2D & ViewPosition2D) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355183)

<a id="sym-356302"></a>

## FWaterMeshSceneProxy::HasWaterData

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 215 · prototype

```
bool FWaterMeshSceneProxy::HasWaterData() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355179)

<a id="sym-356303"></a>

## FWaterMeshSceneProxy::GetBatchRenderGroups

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 216 · prototype

```
TArray<EWaterMeshRenderGroupType,TInlineAllocator<FWaterVertexFactoryType::NumRenderGroups>> FWaterMeshSceneProxy::GetBatchRenderGroups(const TArray<const FSceneView * > & Views,uint32 VisibilityMap) const
```

Реализация для этой записи пока не установлена.

<a id="sym-356304"></a>

## FWaterMeshSceneProxy::GetWireframeVisibilityMapAndMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 217 · prototype

```
uint32 FWaterMeshSceneProxy::GetWireframeVisibilityMapAndMaterial(const TArray<const FSceneView * > & Views,uint32 VisibilityMap,FMeshElementCollector & Collector,class FColoredMaterialRenderProxy * & OutMaterialInstance) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355181)

<a id="sym-356305"></a>

## FWaterMeshSceneProxy::FindBestQuadTreeForView

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 218 · prototype

```
int32 FWaterMeshSceneProxy::FindBestQuadTreeForView(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355182)

<a id="sym-356306"></a>

## FWaterMeshSceneProxy::GetViewToQuadTreeMapping

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 219 · prototype

```
TArray<int32,TInlineAllocator<8>> FWaterMeshSceneProxy::GetViewToQuadTreeMapping(const TArray<const FSceneView * > & Views,uint32 VisibilityMap) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355184)

<a id="sym-356307"></a>

## FWaterMeshSceneProxy::SetupRayTracingInstances

Plugins/Experimental/Water/Source/Runtime/Public/WaterMeshSceneProxy.h, строка 221 · prototype

```
void FWaterMeshSceneProxy::SetupRayTracingInstances(FRHICommandListBase & RHICmdList,int32 NumInstances,uint32 DensityIndex)
```

[Разбор связанной реализации](symbols-0356.md#sym-355185)

<a id="sym-356308"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Water/Source/Runtime/Public/WaterModule.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWater,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-356309"></a>

## IWaterModuleInterface::SetWaterEditorServices

Plugins/Experimental/Water/Source/Runtime/Public/WaterModule.h, строка 20 · prototype

```
void IWaterModuleInterface::SetWaterEditorServices(IWaterEditorServices * InWaterEditorServices)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356310"></a>

## IWaterModuleInterface::GetWaterEditorServices

Plugins/Experimental/Water/Source/Runtime/Public/WaterModule.h, строка 21 · prototype

```
IWaterEditorServices * IWaterModuleInterface::GetWaterEditorServices() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-356311"></a>

## FWaterBodyRenderData::IsRiver

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 17 · function

```
bool FWaterBodyRenderData::IsRiver() const
```

Результат определяет оператор == для левого операнда WaterBodyType и правого операнда 0.

AST · строки 17–17

```
17 Возвращает WaterBodyType == 0
```

<a id="sym-356312"></a>

## FWaterBodyRenderData::IsLake

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 18 · function

```
bool FWaterBodyRenderData::IsLake() const
```

Результат определяет оператор == для левого операнда WaterBodyType и правого операнда 1.

AST · строки 18–18

```
18 Возвращает WaterBodyType == 1
```

<a id="sym-356313"></a>

## FWaterBodyRenderData::IsOcean

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 19 · function

```
bool FWaterBodyRenderData::IsOcean() const
```

Результат определяет оператор == для левого операнда WaterBodyType и правого операнда 2.

AST · строки 19–19

```
19 Возвращает WaterBodyType == 2
```

<a id="sym-356314"></a>

## FWaterBodyRenderData::operator ==

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 59 · function

```
bool FWaterBodyRenderData::operator ==(const FWaterBodyRenderData & Other) const
```

AST с фрагментами · строки 59–73

```
61 Возвращает Material == Other.Material && RiverToLakeMaterial == Other.RiverToLakeMaterial && RiverToOceanMaterial == Other.RiverToOceanMaterial && SurfaceBaseHeight == Other.SurfaceBaseHeight && Priority == Other.Priority && WaterBodyIndex == Other.WaterBodyIndex && WaterBodyType == Other.WaterBodyType
68 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
69   Фрагмент с неоднозначным синтаксисом — && HitProxy == Other.HitProxy && bWaterBodySelected == Other.bWaterBodySelected
72 Операция — ;
```

<a id="sym-356315"></a>

## FWaterQuadTree::InitTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 144 · prototype

```
void FWaterQuadTree::InitTree(const FBox2D & InBounds,float InTileSize,FIntPoint InExtentInTiles,bool bInIsGPUQuadTree)
```

[Разбор связанной реализации](symbols-0356.md#sym-355213)

Комментарий исходника

```
Initialize the tree. This will unlock the tree for node insertion using AddWaterTilesInsideBounds(...). 
Tree must be locked before traversal, see Lock().
```

<a id="sym-356316"></a>

## FWaterQuadTree::Unlock

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 147 · prototype

```
void FWaterQuadTree::Unlock(bool bPruneRedundantNodes)
```

[Разбор связанной реализации](symbols-0356.md#sym-355214)

Комментарий исходника

```
Unlock to make it read-only. This will optionally prune the node array to remove redundant nodes, nodes that can be implicitly traversed
```

<a id="sym-356317"></a>

## FWaterQuadTree::AddWaterTilesInsideBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 150 · prototype

```
void FWaterQuadTree::AddWaterTilesInsideBounds(const FBox & InBounds,uint32 InWaterBodyIndex)
```

[Разбор связанной реализации](symbols-0356.md#sym-355220)

Комментарий исходника

```
Add tiles that intersect InBounds recursively from the root node. Tree must be unlocked. Typically called on Game Thread
```

<a id="sym-356318"></a>

## FWaterQuadTree::AddOcean

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 153 · prototype

```
void FWaterQuadTree::AddOcean(const TArray<FVector2D> & InPoly,const FBox & InOceanBounds,uint32 InWaterBodyIndex)
```

[Разбор связанной реализации](symbols-0356.md#sym-355221)

Комментарий исходника

```
Add Ocean by giving a closed spline that represents the land mass for this ocean.
```

<a id="sym-356319"></a>

## FWaterQuadTree::AddLake

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 156 · prototype

```
void FWaterQuadTree::AddLake(const TArray<FVector2D> & InPoly,const FBox & InLakeBounds,uint32 InWaterBodyIndex)
```

[Разбор связанной реализации](symbols-0356.md#sym-355222)

Комментарий исходника

```
Add Lake by giving a closed spline that represents the lake
```

<a id="sym-356320"></a>

## FWaterQuadTree::AddFarMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 159 · prototype

```
void FWaterQuadTree::AddFarMesh(FMaterialRenderProxy * InFarMeshMaterial,const FBox2D & InInnerRegion,double InFarDistanceMeshExtent,double InFarDistanceMeshHeight)
```

[Разбор связанной реализации](symbols-0356.md#sym-355223)

Комментарий исходника

```
Add an automatically generated mesh (8 quads) skirt around InInnerRegion which extends out InFarDistanceMeshExtent, is placed at Z value InFarDistanceMeshHeight and is rendered using InFarMeshMaterial
```

<a id="sym-356321"></a>

## FWaterQuadTree::BuildMaterialIndices

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 162 · prototype

```
void FWaterQuadTree::BuildMaterialIndices()
```

[Разбор связанной реализации](symbols-0356.md#sym-355224)

Комментарий исходника

```
Assign an index to each material
```

<a id="sym-356322"></a>

## FWaterQuadTree::AddWaterBodyRenderData

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 165 · function

```
uint32 FWaterQuadTree::AddWaterBodyRenderData(const FWaterBodyRenderData & InWaterBodyRenderData)
```

Возвращает результат NodeData.WaterBodyRenderData.Add с аргументами InWaterBodyRenderData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает NodeData.WaterBodyRenderData.Add(InWaterBodyRenderData)
```

<a id="sym-356323"></a>

## FWaterQuadTree::AddWaterBodyRasterInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 167 · function

```
void FWaterQuadTree::AddWaterBodyRasterInfo(const FWaterBodyQuadTreeRasterInfo & InWaterBodyRasterInfo)
```

Передаёт управление WaterBodyRasterInfos.Add с аргументами InWaterBodyRasterInfo. Сам вызов записан как отдельная инструкция.

AST · строки 167–167

```
167 Вызывает WaterBodyRasterInfos.Add(InWaterBodyRasterInfo)
```

<a id="sym-356324"></a>

## FWaterQuadTree::GetBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 170 · function

```
FBox FWaterQuadTree::GetBounds() const
```

AST · строки 170–170

```
170 Возвращает NodeData.Nodes.Num() > 0 ? NodeData.Nodes[0].Bounds : FBox(-FVector::OneVector, FVector::OneVector)
```

<a id="sym-356325"></a>

## FWaterQuadTree::GetBoundsIncludingFarMesh

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 173 · function

```
FBox FWaterQuadTree::GetBoundsIncludingFarMesh() const
```

AST · строки 173–173

```
173 Возвращает GetBounds() + FarMeshData.FarMeshBounds
```

<a id="sym-356326"></a>

## FWaterQuadTree::GetTileRegion

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 176 · function

```
FBox2D FWaterQuadTree::GetTileRegion() const
```

AST · строки 176–176

```
176 Возвращает TileRegion
```

<a id="sym-356327"></a>

## FWaterQuadTree::BuildWaterTileInstanceData

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 179 · prototype

```
void FWaterQuadTree::BuildWaterTileInstanceData(const FTraversalDesc & InTraversalDesc,FTraversalOutput & Output) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355226)

Комментарий исходника

```
Build the instance data needed to render the water tiles from a given point of view. Typically called on Render Thread for rendering
```

<a id="sym-356328"></a>

## FWaterQuadTree::QueryInterpolatedTileBaseHeightAtLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 182 · prototype

```
bool FWaterQuadTree::QueryInterpolatedTileBaseHeightAtLocation(const FVector2D & InWorldLocationXY,float & OutHeight) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355227)

Комментарий исходника

```
Bilinear interpolation between four neighboring base height samples around InWorldLocationXY. The samples are done on the leaf node grid resolution. Returns true if all 4 samples were taken in valid nodes
```

<a id="sym-356329"></a>

## FWaterQuadTree::QueryTileBaseHeightAtLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 185 · prototype

```
bool FWaterQuadTree::QueryTileBaseHeightAtLocation(const FVector2D & InWorldLocationXY,float & OutWorldHeight) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355228)

Комментарий исходника

```
Walks down the tree and returns the tile height at InWorldLocationXY in OutWorldHeight. Returns true if the query hits an exact solution (either leaf tile or a complete subtree parent), otherwise false.
```

<a id="sym-356330"></a>

## FWaterQuadTree::QueryTileBoundsAtLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 188 · prototype

```
bool FWaterQuadTree::QueryTileBoundsAtLocation(const FVector2D & InWorldLocationXY,FBox & OutWorldBounds) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355229)

Комментарий исходника

```
Walks down the tree and returns the tile bounds at InWorldLocationXY in OutWorldBounds. Returns true if the query finds a leaf tile to return, otherwise false.
```

<a id="sym-356331"></a>

## FWaterQuadTree::GetNodeCount

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 191 · function

```
int32 FWaterQuadTree::GetNodeCount() const
```

Возвращает результат NodeData.Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает NodeData.Nodes.Num()
```

<a id="sym-356332"></a>

## FWaterQuadTree::GetLeafSize

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 194 · function

```
float FWaterQuadTree::GetLeafSize() const
```

AST · строки 194–194

```
194 Возвращает LeafSize
```

<a id="sym-356333"></a>

## FWaterQuadTree::GetMaxLeafCount

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 197 · function

```
int32 FWaterQuadTree::GetMaxLeafCount() const
```

AST · строки 197–197

```
197 Возвращает MaxLeafCount
```

<a id="sym-356334"></a>

## FWaterQuadTree::GetTreeDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 200 · function

```
int32 FWaterQuadTree::GetTreeDepth() const
```

AST · строки 200–200

```
200 Возвращает TreeDepth
```

<a id="sym-356335"></a>

## FWaterQuadTree::GetWaterMaterials

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 202 · function

```
const TArray<FMaterialRenderProxy * > & FWaterQuadTree::GetWaterMaterials() const
```

Границы Ctags · строки 202–202

```
202 Возвращает WaterMaterials
```

<a id="sym-356336"></a>

## FWaterQuadTree::GetWaterBodyRasterInfos

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 204 · function

```
const TArray<FWaterBodyQuadTreeRasterInfo> & FWaterQuadTree::GetWaterBodyRasterInfos() const
```

Границы Ctags · строки 204–204

```
204 Возвращает WaterBodyRasterInfos
```

<a id="sym-356337"></a>

## FWaterQuadTree::GetWaterBodyRenderData

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 206 · function

```
const TArray<FWaterBodyRenderData> & FWaterQuadTree::GetWaterBodyRenderData() const
```

Границы Ctags · строки 206–206

```
206 Возвращает NodeData.WaterBodyRenderData
```

<a id="sym-356338"></a>

## FWaterQuadTree::GetResolution

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 208 · function

```
FIntPoint FWaterQuadTree::GetResolution() const
```

AST · строки 208–208

```
208 Возвращает ExtentInTiles * 2
```

<a id="sym-356339"></a>

## FWaterQuadTree::IsGPUQuadTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 210 · function

```
bool FWaterQuadTree::IsGPUQuadTree() const
```

AST · строки 210–210

```
210 Возвращает bIsGPUQuadTree
```

<a id="sym-356340"></a>

## FWaterQuadTree::GetLODDistance

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 213 · function

```
float FWaterQuadTree::GetLODDistance(int32 InLODLevel,float InLODScale)
```

AST · строки 213–213

```
213 Возвращает FMath::Pow(2.0f, (float)(InLODLevel + 1)) * InLODScale
```

<a id="sym-356341"></a>

## FWaterQuadTree::GetAllocatedSize

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 216 · function

```
uint32 FWaterQuadTree::GetAllocatedSize() const
```

AST · строки 216–216

```
216 Возвращает NodeData.GetAllocatedSize() + WaterMaterials.GetAllocatedSize() + WaterBodyRasterInfos.GetAllocatedSize() + BreadthFirstOrder.GetAllocatedSize() + FarMeshData.GetAllocatedSize()
```

<a id="sym-356342"></a>

## FWaterQuadTree::GatherHitProxies

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 220 · prototype

```
void FWaterQuadTree::GatherHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355230)

Комментарий исходника

```
Obtain all possible hit proxies (proxies of all the water bodies)
```

<a id="sym-356343"></a>

## FWaterQuadTree::ComputeNodeBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 223 · prototype

```
TArray<FBoxSphereBounds> FWaterQuadTree::ComputeNodeBounds(int32 MaxNumBounds,float OcclusionCullExpandBoundsAmountXY,bool bIncludeFarMeshTiles,int32 * OutFarMeshOffset) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355231)

<a id="sym-356344"></a>

## FWaterQuadTree::AddOceanRecursive

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 229 · prototype

```
void FWaterQuadTree::AddOceanRecursive(const TArray<FVector2D> & InPoly,const FBox2D & InBox,const FVector2D & InZBounds,bool HSplit,int32 InDepth,uint32 InWaterBodyIndex)
```

[Разбор связанной реализации](symbols-0356.md#sym-355234)

Комментарий исходника

```
Private recursion function, see AddOcean(...)
```

<a id="sym-356345"></a>

## FWaterQuadTree::AddLakeRecursive

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 232 · prototype

```
void FWaterQuadTree::AddLakeRecursive(const TArray<FVector2D> & InPoly,const FBox2D & InBox,const FVector2D & InZBounds,bool HSplit,int32 InDepth,uint32 InWaterBodyIndex)
```

[Разбор связанной реализации](symbols-0356.md#sym-355235)

Комментарий исходника

```
Private recursion function, see AddLake(...)
```

<a id="sym-356346"></a>

## FWaterQuadTree::FNode::FNode

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 237 · function

```
FWaterQuadTree::FNode::FNode()
```

AST · строки 237–237

```
237 Инициализирует — : WaterBodyIndex(0), TransitionWaterBodyIndex(0), ParentIndex(INVALID_PARENT), HasCompleteSubtree(1), IsSubtreeSameWaterBody(1), HasMaterial(0)
237 Пустое тело функции.
```

<a id="sym-356347"></a>

## FWaterQuadTree::FNode::CanRender

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 240 · prototype

```
bool FWaterQuadTree::FNode::CanRender(int32 InDensityLevel,int32 InForceCollapseDensityLevel,const FWaterBodyRenderData & InWaterBodyRenderData) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355207)

Комментарий исходника

```
If this node is allowed to be rendered, it means it can be rendered in place of all leaf nodes in its subtree.
```

<a id="sym-356348"></a>

## FWaterQuadTree::FNode::AddNodeForRender

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 243 · prototype

```
void FWaterQuadTree::FNode::AddNodeForRender(const FNodeData & InNodeData,const FWaterBodyRenderData & InWaterBodyRenderData,int32 InDensityLevel,int32 InLODLevel,const FTraversalDesc & InTraversalDesc,FTraversalOutput & Output) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355206)

Комментарий исходника

```
Add instance for rendering this node
```

<a id="sym-356349"></a>

## FWaterQuadTree::FNode::SelectLODRefinement

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 246 · prototype

```
void FWaterQuadTree::FNode::SelectLODRefinement(const FNodeData & InNodeData,int32 InDensityLevel,int32 InLODLevel,const FTraversalDesc & InTraversalDesc,FTraversalOutput & Output) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355208)

Комментарий исходника

```
Recursive function to traverse down to the appropriate density level. The LODLevel is constant here since this function is only called on tiles that are fully inside a LOD range
```

<a id="sym-356350"></a>

## FWaterQuadTree::FNode::SelectLOD

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 249 · prototype

```
void FWaterQuadTree::FNode::SelectLOD(const FNodeData & InNodeData,int32 InLODLevel,const FTraversalDesc & InTraversalDesc,FTraversalOutput & Output) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355209)

Комментарий исходника

```
Recursive function to select nodes visible from the current point of view
```

<a id="sym-356351"></a>

## FWaterQuadTree::FNode::SelectLODWithinBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 252 · prototype

```
void FWaterQuadTree::FNode::SelectLODWithinBounds(const FNodeData & InNodeData,int32 InLODLevel,const FTraversalDesc & InTraversalDesc,FTraversalOutput & Output) const
```

Комментарий исходника

```
Recursive function to select nodes visible from the current point of view within an active bounding box
```

<a id="sym-356352"></a>

## FWaterQuadTree::FNode::QueryBaseHeightAtLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 255 · prototype

```
bool FWaterQuadTree::FNode::QueryBaseHeightAtLocation(const FNodeData & InNodeData,const FVector2D & InWorldLocationXY,float & OutHeight) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355211)

Комментарий исходника

```
Recursive function to query the height(prior to any displacement) at a given location, return false if no height could be found
```

<a id="sym-356353"></a>

## FWaterQuadTree::FNode::QueryBoundsAtLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 258 · prototype

```
bool FWaterQuadTree::FNode::QueryBoundsAtLocation(const FNodeData & InNodeData,const FVector2D & InWorldLocationXY,FBox & OutHeight) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355212)

Комментарий исходника

```
Recursive function to query the bounds of a tile at a given location, return false if no leaf node could be found
```

<a id="sym-356354"></a>

## FWaterQuadTree::FNode::AddNodes

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 261 · prototype

```
void FWaterQuadTree::FNode::AddNodes(FNodeData & InNodeData,const FBox & InMeshBounds,const FBox & InWaterBodyBounds,uint32 InWaterBodyIndex,int32 InLODLevel,uint32 InParentIndex)
```

[Разбор связанной реализации](symbols-0356.md#sym-355210)

Комментарий исходника

```
Add nodes that intersect InMeshBounds. LODLevel is the current level. This is the only method used to generate the tree
```

<a id="sym-356355"></a>

## FWaterQuadTree::FNode::CanMerge

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 264 · function

```
bool FWaterQuadTree::FNode::CanMerge(const FNode & Other) const
```

AST · строки 264–264

```
264 Возвращает Other.WaterBodyIndex == WaterBodyIndex && Other.TransitionWaterBodyIndex == TransitionWaterBodyIndex
```

<a id="sym-356356"></a>

## FWaterQuadTree::FNodeData::GetAllocatedSize

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 316 · function

```
uint32 FWaterQuadTree::FNodeData::GetAllocatedSize() const
```

AST · строки 316–316

```
316 Возвращает Nodes.GetAllocatedSize() + WaterBodyRenderData.GetAllocatedSize()
```

<a id="sym-356357"></a>

## FWaterQuadTree::FFarMeshData::Clear

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 340 · function

```
void FWaterQuadTree::FFarMeshData::Clear()
```

AST · строки 340–346

```
342 Вызывает InstanceData.Empty()
343 Записывает в Material значение nullptr
344 Записывает в MaterialIndex значение INDEX_NONE
345 Вызывает FarMeshBounds.Init()
```

<a id="sym-356358"></a>

## FWaterQuadTree::FFarMeshData::GetAllocatedSize

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTree.h, строка 349 · function

```
uint32 FWaterQuadTree::FFarMeshData::GetAllocatedSize() const
```

Возвращает результат InstanceData.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–349

```
349 Возвращает InstanceData.GetAllocatedSize()
```

<a id="sym-356359"></a>

## FWaterQuadTreeBuilder::Init

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTreeBuilder.h, строка 38 · prototype

```
void FWaterQuadTreeBuilder::Init(const FBox2D & InWaterZoneBounds2D,const FIntPoint & InExtentInTiles,float InTileSize,const UMaterialInterface * InFarDistanceMaterial,float InFarDistanceMeshExtent,double InDefaultFarDistanceMeshHeight,bool bInUseFarMeshWithoutOcean,bool bInIsGPUQuadTree)
```

[Разбор связанной реализации](symbols-0356.md#sym-355236)

<a id="sym-356360"></a>

## FWaterQuadTreeBuilder::AddWaterBody

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTreeBuilder.h, строка 39 · prototype

```
void FWaterQuadTreeBuilder::AddWaterBody(const FWaterBody & WaterBody)
```

[Разбор связанной реализации](symbols-0356.md#sym-355237)

<a id="sym-356361"></a>

## FWaterQuadTreeBuilder::BuildWaterQuadTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTreeBuilder.h, строка 40 · prototype

```
bool FWaterQuadTreeBuilder::BuildWaterQuadTree(FWaterQuadTree & WaterQuadTree,const FVector2D & GridPosition) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355238)

<a id="sym-356362"></a>

## FWaterQuadTreeBuilder::GatherHitProxies

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTreeBuilder.h, строка 42 · prototype

```
void FWaterQuadTreeBuilder::GatherHitProxies(TArray<TRefCountPtr<HHitProxy>> & OutHitProxies) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355239)

<a id="sym-356363"></a>

## FWaterQuadTreeBuilder::IsGPUQuadTree

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTreeBuilder.h, строка 44 · prototype

```
bool FWaterQuadTreeBuilder::IsGPUQuadTree() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355240)

<a id="sym-356364"></a>

## FWaterQuadTreeBuilder::GetLeafSize

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTreeBuilder.h, строка 45 · prototype

```
float FWaterQuadTreeBuilder::GetLeafSize() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355241)

<a id="sym-356365"></a>

## FWaterQuadTreeBuilder::GetMaxLeafCount

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTreeBuilder.h, строка 46 · prototype

```
int32 FWaterQuadTreeBuilder::GetMaxLeafCount() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355242)

<a id="sym-356366"></a>

## FWaterQuadTreeBuilder::GetTreeDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTreeBuilder.h, строка 47 · prototype

```
int32 FWaterQuadTreeBuilder::GetTreeDepth() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355243)

<a id="sym-356367"></a>

## FWaterQuadTreeBuilder::GetResolution

Plugins/Experimental/Water/Source/Runtime/Public/WaterQuadTreeBuilder.h, строка 48 · prototype

```
FIntPoint FWaterQuadTreeBuilder::GetResolution() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355244)

<a id="sym-356368"></a>

## UWaterRuntimeSettings::UWaterRuntimeSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 30 · prototype

```
UE_API UWaterRuntimeSettings::UWaterRuntimeSettings()
```

[Разбор связанной реализации](symbols-0356.md#sym-355301)

<a id="sym-356369"></a>

## UWaterRuntimeSettings::GetCategoryName

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 32 · prototype

```
UE_API FName UWaterRuntimeSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355302)

<a id="sym-356370"></a>

## UWaterRuntimeSettings::GetDefaultWaterCollisionProfileName

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 34 · function

```
FName UWaterRuntimeSettings::GetDefaultWaterCollisionProfileName() const
```

AST · строки 34–34

```
34 Возвращает DefaultWaterCollisionProfileName
```

<a id="sym-356371"></a>

## UWaterRuntimeSettings::GetDefaultWaterInfoMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 36 · prototype

```
UE_API UMaterialInterface * UWaterRuntimeSettings::GetDefaultWaterInfoMaterial() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355303)

<a id="sym-356372"></a>

## UWaterRuntimeSettings::GetWaterBodyRiverComponentClass

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 39 · prototype

```
UE_API TSubclassOf<UWaterBodyRiverComponent> UWaterRuntimeSettings::GetWaterBodyRiverComponentClass() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355305)

<a id="sym-356373"></a>

## UWaterRuntimeSettings::GetWaterBodyLakeComponentClass

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 42 · prototype

```
UE_API TSubclassOf<UWaterBodyLakeComponent> UWaterRuntimeSettings::GetWaterBodyLakeComponentClass() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355306)

<a id="sym-356374"></a>

## UWaterRuntimeSettings::GetWaterBodyOceanComponentClass

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 45 · prototype

```
UE_API TSubclassOf<UWaterBodyOceanComponent> UWaterRuntimeSettings::GetWaterBodyOceanComponentClass() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355307)

<a id="sym-356375"></a>

## UWaterRuntimeSettings::GetWaterBodyCustomComponentClass

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 48 · prototype

```
UE_API TSubclassOf<UWaterBodyCustomComponent> UWaterRuntimeSettings::GetWaterBodyCustomComponentClass() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355308)

<a id="sym-356376"></a>

## UWaterRuntimeSettings::ShouldWarnOnMismatchOceanExtent

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 51 · function

```
bool UWaterRuntimeSettings::ShouldWarnOnMismatchOceanExtent() const
```

AST · строки 51–51

```
51 Возвращает bWarnOnMismatchOceanExtent
```

<a id="sym-356377"></a>

## UWaterRuntimeSettings::SetShouldWarnOnMismatchOceanExtent

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 52 · function

```
void UWaterRuntimeSettings::SetShouldWarnOnMismatchOceanExtent(bool bEnable)
```

AST · строки 52–52

```
52 Вызывает Modify()
52 Записывает в bWarnOnMismatchOceanExtent значение bEnable
```

<a id="sym-356378"></a>

## UWaterRuntimeSettings::PostInitProperties

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 54 · prototype

```
UE_API void UWaterRuntimeSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0356.md#sym-355304)

<a id="sym-356379"></a>

## UWaterRuntimeSettings::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 56 · prototype

```
UE_API void UWaterRuntimeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355309)

<a id="sym-356380"></a>

## UWaterRuntimeSettings::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterRuntimeSettings.h, строка 73 · prototype

```
UWaterRuntimeSettings::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateSettings,const UWaterRuntimeSettings *,EPropertyChangeType::Type)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateSettings,const UWaterRuntimeSettings *,EPropertyChangeType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-356381"></a>

## FOnWaterSplineDataChangedParams::FOnWaterSplineDataChangedParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 13 · function

```
FOnWaterSplineDataChangedParams::FOnWaterSplineDataChangedParams(const FPropertyChangedEvent & InPropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

AST · строки 13–15

```
14 Инициализирует — : PropertyChangedEvent(InPropertyChangedEvent)
15 Пустое тело функции.
```

<a id="sym-356382"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWaterSplineDataChanged,const FOnWaterSplineDataChangedParams &)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWaterSplineDataChanged,const FOnWaterSplineDataChangedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-356383"></a>

## UWaterSplineComponent::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 44 · prototype

```
UE_API void UWaterSplineComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0356.md#sym-355311)

<a id="sym-356384"></a>

## UWaterSplineComponent::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 45 · prototype

```
UE_API void UWaterSplineComponent::PostDuplicate(bool bDuplicateForPie)
```

[Разбор связанной реализации](symbols-0356.md#sym-355312)

<a id="sym-356385"></a>

## UWaterSplineComponent::GetSplinePointsMetadata

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 48 · prototype

```
UE_API USplineMetadata * UWaterSplineComponent::GetSplinePointsMetadata()
```

[Разбор связанной реализации](symbols-0356.md#sym-355313)

Комментарий исходника

```
Spline component interface
```

<a id="sym-356386"></a>

## UWaterSplineComponent::GetSplinePointsMetadata

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 49 · prototype

```
UE_API const USplineMetadata * UWaterSplineComponent::GetSplinePointsMetadata() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355314)

<a id="sym-356387"></a>

## UWaterSplineComponent::GetEnabledSplinePointTypes

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 51 · prototype

```
UE_API TArray<ESplinePointType::Type> UWaterSplineComponent::GetEnabledSplinePointTypes() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355315)

<a id="sym-356388"></a>

## UWaterSplineComponent::AllowsSplinePointScaleEditing

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 53 · function

```
bool UWaterSplineComponent::AllowsSplinePointScaleEditing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-356389"></a>

## UWaterSplineComponent::K2_SynchronizeAndBroadcastDataChange

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 60 · prototype

```
UE_API void UWaterSplineComponent::K2_SynchronizeAndBroadcastDataChange()
```

[Разбор связанной реализации](symbols-0356.md#sym-355318)

Комментарий исходника

```
Call to update water spline
Necessary if using USplineComponent::AddPoint(s) instead of editing the spline in editor
```

<a id="sym-356390"></a>

## UWaterSplineComponent::OnWaterSplineDataChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 63 · function

```
FOnWaterSplineDataChanged & UWaterSplineComponent::OnWaterSplineDataChanged()
```

Границы Ctags · строки 63–63

```
63 Возвращает WaterSplineDataChangedEvent
```

<a id="sym-356391"></a>

## UWaterSplineComponent::CanEditChange

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 65 · prototype

```
UE_API bool UWaterSplineComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355319)

<a id="sym-356392"></a>

## UWaterSplineComponent::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 66 · prototype

```
UE_API void UWaterSplineComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0356.md#sym-355320)

<a id="sym-356393"></a>

## UWaterSplineComponent::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 67 · prototype

```
UE_API void UWaterSplineComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355321)

<a id="sym-356394"></a>

## UWaterSplineComponent::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 68 · prototype

```
UE_API void UWaterSplineComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0356.md#sym-355322)

<a id="sym-356395"></a>

## UWaterSplineComponent::ResetSpline

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 70 · prototype

```
UE_API void UWaterSplineComponent::ResetSpline(const TArray<FVector> & Points)
```

[Разбор связанной реализации](symbols-0356.md#sym-355323)

<a id="sym-356396"></a>

## UWaterSplineComponent::SynchronizeWaterProperties

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 71 · prototype

```
UE_API bool UWaterSplineComponent::SynchronizeWaterProperties()
```

[Разбор связанной реализации](symbols-0356.md#sym-355324)

<a id="sym-356397"></a>

## UWaterSplineComponent::CalcBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 74 · prototype

```
UE_API FBoxSphereBounds UWaterSplineComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355317)

<a id="sym-356398"></a>

## UWaterSplineComponent::Serialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineComponent.h, строка 75 · prototype

```
UE_API void UWaterSplineComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0356.md#sym-355316)

<a id="sym-356399"></a>

## FOnWaterSplineMetadataChangedParams::FOnWaterSplineMetadataChangedParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 18 · function

```
FOnWaterSplineMetadataChangedParams::FOnWaterSplineMetadataChangedParams(const FPropertyChangedEvent & InPropertyChangedEvent=FPropertyChangedEvent (nullptr))
```

AST · строки 18–20

```
19 Инициализирует — : PropertyChangedEvent(InPropertyChangedEvent)
20 Пустое тело функции.
```

<a id="sym-356400"></a>

## FWaterSplineCurveDefaults::FWaterSplineCurveDefaults

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 37 · function

```
FWaterSplineCurveDefaults::FWaterSplineCurveDefaults()
```

AST · строки 37–42

```
38 Инициализирует — : DefaultDepth(150.f) , DefaultWidth(2048.f) , DefaultVelocity(128.f) , DefaultAudioIntensity(1.f)
42 Пустое тело функции.
```

<a id="sym-356401"></a>

## UWaterSplineMetadata::CanEditRiverWidth

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 64 · prototype

```
UE_API bool UWaterSplineMetadata::CanEditRiverWidth() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355327)

<a id="sym-356402"></a>

## UWaterSplineMetadata::CanEditDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 65 · prototype

```
UE_API bool UWaterSplineMetadata::CanEditDepth() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355328)

<a id="sym-356403"></a>

## UWaterSplineMetadata::CanEditVelocity

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 66 · prototype

```
UE_API bool UWaterSplineMetadata::CanEditVelocity() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355329)

<a id="sym-356404"></a>

## UWaterSplineMetadata::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 67 · prototype

```
UE_API void UWaterSplineMetadata::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355330)

<a id="sym-356405"></a>

## UWaterSplineMetadata::InsertPoint

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 70 · prototype

```
UE_API void UWaterSplineMetadata::InsertPoint(int32 Index,float t,bool bClosedLoop)
```

[Разбор связанной реализации](symbols-0356.md#sym-355331)

Комментарий исходника

```
Insert point before index, lerping metadata between previous and next key values
```

<a id="sym-356406"></a>

## UWaterSplineMetadata::UpdatePoint

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 72 · prototype

```
UE_API void UWaterSplineMetadata::UpdatePoint(int32 Index,float t,bool bClosedLoop)
```

[Разбор связанной реализации](symbols-0356.md#sym-355332)

Комментарий исходника

```
Update point at index by lerping metadata between previous and next key values
```

<a id="sym-356407"></a>

## UWaterSplineMetadata::AddPoint

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 73 · prototype

```
UE_API void UWaterSplineMetadata::AddPoint(float InputKey)
```

[Разбор связанной реализации](symbols-0356.md#sym-355333)

<a id="sym-356408"></a>

## UWaterSplineMetadata::RemovePoint

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 74 · prototype

```
UE_API void UWaterSplineMetadata::RemovePoint(int32 Index)
```

[Разбор связанной реализации](symbols-0356.md#sym-355334)

<a id="sym-356409"></a>

## UWaterSplineMetadata::DuplicatePoint

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 75 · prototype

```
UE_API void UWaterSplineMetadata::DuplicatePoint(int32 Index)
```

[Разбор связанной реализации](symbols-0356.md#sym-355335)

<a id="sym-356410"></a>

## UWaterSplineMetadata::CopyPoint

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 76 · prototype

```
UE_API void UWaterSplineMetadata::CopyPoint(const USplineMetadata * FromSplineMetadata,int32 FromIndex,int32 ToIndex)
```

[Разбор связанной реализации](symbols-0356.md#sym-355336)

<a id="sym-356411"></a>

## UWaterSplineMetadata::Reset

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 77 · prototype

```
UE_API void UWaterSplineMetadata::Reset(int32 NumPoints)
```

[Разбор связанной реализации](symbols-0356.md#sym-355337)

<a id="sym-356412"></a>

## UWaterSplineMetadata::Fixup

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 78 · prototype

```
UE_API void UWaterSplineMetadata::Fixup(int32 NumPoints,USplineComponent * SplineComp)
```

[Разбор связанной реализации](symbols-0356.md#sym-355340)

<a id="sym-356413"></a>

## UWaterSplineMetadata::PropagateDefaultValue

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 80 · prototype

```
UE_API bool UWaterSplineMetadata::PropagateDefaultValue(int32 PointIndex,const FWaterSplineCurveDefaults & CurrentDefaults,const FWaterSplineCurveDefaults & NewDefaults)
```

[Разбор связанной реализации](symbols-0356.md#sym-355341)

<a id="sym-356414"></a>

## UWaterSplineMetadata::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Water/Source/Runtime/Public/WaterSplineMetadata.h, строка 111 · prototype

```
UWaterSplineMetadata::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWaterSplineMetadataChanged,const FOnWaterSplineMetadataChangedParams &)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWaterSplineMetadataChanged,const FOnWaterSplineMetadataChangedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-356415"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnCameraUnderwaterStateChanged,bool,bIsUnderWater,float,DepthUnderwater)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCameraUnderwaterStateChanged,bool,bIsUnderWater,float,DepthUnderwater). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-356416"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 22 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnWaterScalabilityChanged)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWaterScalabilityChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-356417"></a>

## IsWaterEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 36 · prototype

```
bool IsWaterEnabled(bool bIsRenderThread)
```

Реализация для этой записи пока не установлена.

<a id="sym-356418"></a>

## UUnderwaterPostProcessVolume::UUnderwaterPostProcessVolume

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 44 · function

```
UUnderwaterPostProcessVolume::UUnderwaterPostProcessVolume()
```

AST · строки 44–48

```
45 Инициализирует — : PostProcessProperties()
47 Записывает в PostProcessProperties.VolumeGuid значение FGuid(0x857a3d0e, 0x222e4c40, 0x833b5e81, 0x499b8d95)
```

<a id="sym-356419"></a>

## UUnderwaterPostProcessVolume::EncompassesPoint

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 50 · function

```
bool UUnderwaterPostProcessVolume::EncompassesPoint(FVector Point,float SphereRadius,float * OutDistanceToPoint)
```

AST · строки 50–60

```
53 Если (OutDistanceToPoint)
55   Записывает в *OutDistanceToPoint значение 0
59 Возвращает PostProcessProperties.bIsEnabled && PostProcessProperties.Settings
```

<a id="sym-356420"></a>

## UUnderwaterPostProcessVolume::GetProperties

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 62 · function

```
FPostProcessVolumeProperties UUnderwaterPostProcessVolume::GetProperties() const
```

AST · строки 62–65

```
64 Возвращает PostProcessProperties
```

<a id="sym-356421"></a>

## UUnderwaterPostProcessVolume::GetDebugName

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 68 · function

```
FString UUnderwaterPostProcessVolume::GetDebugName() const
```

Возвращает результат FString с аргументами "UnderwaterPostProcessVolume". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FString("UnderwaterPostProcessVolume")
```

<a id="sym-356422"></a>

## UWaterSubsystem::UWaterSubsystem

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 86 · prototype

```
UE_API UWaterSubsystem::UWaterSubsystem()
```

[Разбор связанной реализации](symbols-0356.md#sym-355342)

<a id="sym-356423"></a>

## UWaterSubsystem::IsTickable

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 89 · function

```
bool UWaterSubsystem::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–89

```
89 Возвращает true
```

<a id="sym-356424"></a>

## UWaterSubsystem::IsTickableInEditor

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 90 · function

```
bool UWaterSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-356425"></a>

## UWaterSubsystem::Tick

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 91 · prototype

```
UE_API void UWaterSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0356.md#sym-355348)

<a id="sym-356426"></a>

## UWaterSubsystem::GetStatId

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 92 · prototype

```
UE_API TStatId UWaterSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355350)

<a id="sym-356427"></a>

## UWaterSubsystem::DoesSupportWorldType

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 97 · prototype

```
UE_API bool UWaterSubsystem::DoesSupportWorldType(EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355351)

Комментарий исходника

```
Override to support water subsystems in editor preview worlds
```

<a id="sym-356428"></a>

## UWaterSubsystem::Initialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 101 · prototype

```
UE_API void UWaterSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0356.md#sym-355352)

Комментарий исходника

```
USubsystem implementation Begin
```

<a id="sym-356429"></a>

## UWaterSubsystem::PostInitialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 102 · prototype

```
UE_API void UWaterSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0356.md#sym-355353)

<a id="sym-356430"></a>

## UWaterSubsystem::Deinitialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 103 · prototype

```
UE_API void UWaterSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0356.md#sym-355354)

<a id="sym-356431"></a>

## UWaterSubsystem::GetWaterSubsystem

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 107 · prototype

```
UE_API UWaterSubsystem * UWaterSubsystem::GetWaterSubsystem(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0356.md#sym-355344)

Комментарий исходника

```
Static helper function to get a water subsystem from a world, returns nullptr if world or subsystem don't exist
```

<a id="sym-356432"></a>

## UWaterSubsystem::GetWaterBodyManager

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 110 · prototype

```
UE_API FWaterBodyManager * UWaterSubsystem::GetWaterBodyManager(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0356.md#sym-355345)

Комментарий исходника

```
Static helper function to get a waterbody manager from a world, returns nullptr if world or manager don't exist
```

<a id="sym-356433"></a>

## UWaterSubsystem::GetWaterViewExtension

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 113 · prototype

```
UE_API FWaterViewExtension * UWaterSubsystem::GetWaterViewExtension(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0356.md#sym-355346)

Комментарий исходника

```
Static helper function to get a weak ptr to the water scene view extension for a given world.
```

<a id="sym-356434"></a>

## UWaterSubsystem::GetWaterViewExtensionWeakPtr

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 116 · prototype

```
TWeakPtr<FWaterViewExtension,ESPMode::ThreadSafe> UWaterSubsystem::GetWaterViewExtensionWeakPtr(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0356.md#sym-355347)

Комментарий исходника

```
Static helper function to get a TWeakPtr to the water scene view extension for a given world.
```

<a id="sym-356435"></a>

## UWaterSubsystem::GetBuoyancyManager

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 118 · function

```
ABuoyancyManager * UWaterSubsystem::GetBuoyancyManager() const
```

AST · строки 118–118

```
118 Возвращает BuoyancyManager
```

<a id="sym-356436"></a>

## UWaterSubsystem::GetOceanBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 120 · function

```
TWeakObjectPtr<UWaterBodyComponent> UWaterSubsystem::GetOceanBodyComponent()
```

AST · строки 120–120

```
120 Возвращает OceanBodyComponent
```

<a id="sym-356437"></a>

## UWaterSubsystem::SetOceanBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 121 · function

```
void UWaterSubsystem::SetOceanBodyComponent(TWeakObjectPtr<UWaterBodyComponent> InOceanBodyComponent)
```

Выполняет присваивание OceanBodyComponent из InOceanBodyComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в OceanBodyComponent значение InOceanBodyComponent
```

<a id="sym-356438"></a>

## UWaterSubsystem::IsShallowWaterSimulationEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 124 · prototype

```
UE_API bool UWaterSubsystem::IsShallowWaterSimulationEnabled() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355360)

<a id="sym-356439"></a>

## UWaterSubsystem::IsUnderwaterPostProcessEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 127 · prototype

```
UE_API bool UWaterSubsystem::IsUnderwaterPostProcessEnabled() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355361)

<a id="sym-356440"></a>

## UWaterSubsystem::GetUnderwaterCollisionTraceDistance

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 130 · prototype

```
UE_API float UWaterSubsystem::GetUnderwaterCollisionTraceDistance()
```

[Разбор связанной реализации](symbols-0356.md#sym-355362)

<a id="sym-356441"></a>

## UWaterSubsystem::GetUnderwaterPreciseTraceDistance

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 133 · prototype

```
UE_API float UWaterSubsystem::GetUnderwaterPreciseTraceDistance()
```

[Разбор связанной реализации](symbols-0356.md#sym-355363)

<a id="sym-356442"></a>

## UWaterSubsystem::GetShallowWaterMaxDynamicForces

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 136 · prototype

```
UE_API int32 UWaterSubsystem::GetShallowWaterMaxDynamicForces()
```

[Разбор связанной реализации](symbols-0356.md#sym-355364)

<a id="sym-356443"></a>

## UWaterSubsystem::GetShallowWaterMaxImpulseForces

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 139 · prototype

```
UE_API int32 UWaterSubsystem::GetShallowWaterMaxImpulseForces()
```

[Разбор связанной реализации](symbols-0356.md#sym-355365)

<a id="sym-356444"></a>

## UWaterSubsystem::GetShallowWaterSimulationRenderTargetSize

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 142 · prototype

```
UE_API int32 UWaterSubsystem::GetShallowWaterSimulationRenderTargetSize()
```

[Разбор связанной реализации](symbols-0356.md#sym-355366)

<a id="sym-356445"></a>

## UWaterSubsystem::IsWaterRenderingEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 145 · prototype

```
UE_API bool UWaterSubsystem::IsWaterRenderingEnabled() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355367)

<a id="sym-356446"></a>

## UWaterSubsystem::GetWaterTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 148 · prototype

```
UE_API float UWaterSubsystem::GetWaterTimeSeconds() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355368)

<a id="sym-356447"></a>

## UWaterSubsystem::GetSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 151 · prototype

```
UE_API float UWaterSubsystem::GetSmoothedWorldTimeSeconds() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355369)

<a id="sym-356448"></a>

## UWaterSubsystem::GetCameraUnderwaterDepth

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 154 · function

```
float UWaterSubsystem::GetCameraUnderwaterDepth() const
```

AST · строки 154–154

```
154 Возвращает CachedDepthUnderwater
```

<a id="sym-356449"></a>

## UWaterSubsystem::PrintToWaterLog

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 157 · prototype

```
UE_API void UWaterSubsystem::PrintToWaterLog(const FString & Message,bool bWarning)
```

[Разбор связанной реализации](symbols-0356.md#sym-355370)

<a id="sym-356450"></a>

## UWaterSubsystem::GetOceanBaseHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 161 · prototype

```
UE_API float UWaterSubsystem::GetOceanBaseHeight() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355377)

Комментарий исходника

```
Returns the base height of the ocean. This should correspond to its world Z position
```

<a id="sym-356451"></a>

## UWaterSubsystem::GetOceanFloodHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 165 · function

```
float UWaterSubsystem::GetOceanFloodHeight() const
```

AST · строки 165–165

```
165 Возвращает FloodHeight
```

<a id="sym-356452"></a>

## UWaterSubsystem::GetOceanTotalHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 169 · function

```
float UWaterSubsystem::GetOceanTotalHeight() const
```

AST · строки 169–169

```
169 Возвращает GetOceanBaseHeight() + GetOceanFloodHeight()
```

<a id="sym-356453"></a>

## UWaterSubsystem::SetOceanFloodHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 172 · prototype

```
UE_API void UWaterSubsystem::SetOceanFloodHeight(float InFloodHeight)
```

[Разбор связанной реализации](symbols-0356.md#sym-355375)

<a id="sym-356454"></a>

## UWaterSubsystem::SetSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 174 · prototype

```
UE_API void UWaterSubsystem::SetSmoothedWorldTimeSeconds(float InTime)
```

[Разбор связанной реализации](symbols-0356.md#sym-355371)

<a id="sym-356455"></a>

## UWaterSubsystem::SetOverrideSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 176 · prototype

```
UE_API void UWaterSubsystem::SetOverrideSmoothedWorldTimeSeconds(float InTime)
```

[Разбор связанной реализации](symbols-0356.md#sym-355372)

<a id="sym-356456"></a>

## UWaterSubsystem::GetOverrideSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 177 · function

```
float UWaterSubsystem::GetOverrideSmoothedWorldTimeSeconds() const
```

AST · строки 177–177

```
177 Возвращает OverrideWorldTimeSeconds
```

<a id="sym-356457"></a>

## UWaterSubsystem::SetShouldOverrideSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 179 · prototype

```
UE_API void UWaterSubsystem::SetShouldOverrideSmoothedWorldTimeSeconds(bool bOverride)
```

[Разбор связанной реализации](symbols-0356.md#sym-355373)

<a id="sym-356458"></a>

## UWaterSubsystem::GetShouldOverrideSmoothedWorldTimeSeconds

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 180 · function

```
bool UWaterSubsystem::GetShouldOverrideSmoothedWorldTimeSeconds() const
```

AST · строки 180–180

```
180 Возвращает bUsingOverrideWorldTimeSeconds
```

<a id="sym-356459"></a>

## UWaterSubsystem::SetShouldPauseWaveTime

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 182 · prototype

```
UE_API void UWaterSubsystem::SetShouldPauseWaveTime(bool bInPauseWaveTime)
```

[Разбор связанной реализации](symbols-0356.md#sym-355374)

<a id="sym-356460"></a>

## UWaterSubsystem::GetMaterialParameterCollection

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 184 · function

```
UMaterialParameterCollection * UWaterSubsystem::GetMaterialParameterCollection() const
```

AST · строки 184–184

```
184 Возвращает MaterialParameterCollection
```

<a id="sym-356461"></a>

## UWaterSubsystem::MarkAllWaterZonesForRebuild

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 186 · prototype

```
UE_API void UWaterSubsystem::MarkAllWaterZonesForRebuild(EWaterZoneRebuildFlags RebuildFlags=EWaterZoneRebuildFlags::All,const UObject * DebugRequestingObject=nullptr)
```

[Разбор связанной реализации](symbols-0356.md#sym-355378)

<a id="sym-356462"></a>

## UWaterSubsystem::MarkWaterZonesInRegionForRebuild

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 187 · prototype

```
UE_API void UWaterSubsystem::MarkWaterZonesInRegionForRebuild(const FBox2D & InUpdateRegion,EWaterZoneRebuildFlags InRebuildFlags,const UObject * DebugRequestingObject=nullptr)
```

[Разбор связанной реализации](symbols-0356.md#sym-355379)

<a id="sym-356463"></a>

## UWaterSubsystem::FindWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 190 · prototype

```
UE_API TSoftObjectPtr<AWaterZone> UWaterSubsystem::FindWaterZone(const UWorld * World,const FBox2D & Bounds,const TSoftObjectPtr<const ULevel> PreferredLevel={})
```

[Разбор связанной реализации](symbols-0356.md#sym-355380)

Комментарий исходника

```
Returns the water with the highest priority within the bounds provided.
```

<a id="sym-356464"></a>

## UWaterSubsystem::FindWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 191 · prototype

```
UE_API TSoftObjectPtr<AWaterZone> UWaterSubsystem::FindWaterZone(const FBox2D & Bounds,const TSoftObjectPtr<const ULevel> PreferredLevel={}) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355383)

<a id="sym-356465"></a>

## UWaterSubsystem::RegisterWaterTerrainComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 193 · prototype

```
UE_API void UWaterSubsystem::RegisterWaterTerrainComponent(UWaterTerrainComponent * WaterTerrainComponent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355384)

<a id="sym-356466"></a>

## UWaterSubsystem::UnregisterWaterTerrainComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 194 · prototype

```
UE_API void UWaterSubsystem::UnregisterWaterTerrainComponent(UWaterTerrainComponent * WaterTerrainComponent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355385)

<a id="sym-356467"></a>

## UWaterSubsystem::GetWaterTerrainComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 197 · prototype

```
UE_API void UWaterSubsystem::GetWaterTerrainComponents(TArray<UWaterTerrainComponent * > & OutWaterTerrainComponents) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355386)

Комментарий исходника

```
Returns a list of all water terrain components registered to the water subsystem. Can be used instead of searching all actors to find them.
```

<a id="sym-356468"></a>

## UWaterSubsystem::OnActorMoved

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 200 · prototype

```
UE_API void UWaterSubsystem::OnActorMoved(AActor * MovedActor)
```

[Разбор связанной реализации](symbols-0356.md#sym-355359)

<a id="sym-356469"></a>

## UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::FScopedAllowWaterSubsystemOnPreviewWorld

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 205 · prototype

```
UE_API UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::FScopedAllowWaterSubsystemOnPreviewWorld(bool bNewValue)
```

[Разбор связанной реализации](symbols-0356.md#sym-355399)

<a id="sym-356470"></a>

## UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::~FScopedAllowWaterSubsystemOnPreviewWorld

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 206 · prototype

```
UE_API UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::~FScopedAllowWaterSubsystemOnPreviewWorld()
```

[Разбор связанной реализации](symbols-0356.md#sym-355400)

<a id="sym-356471"></a>

## UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::FScopedAllowWaterSubsystemOnPreviewWorld

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 210 · prototype

```
UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::FScopedAllowWaterSubsystemOnPreviewWorld()
```

Явное объявление · строки 210–210

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-356472"></a>

## UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::operator =

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 211 · prototype

```
FScopedAllowWaterSubsystemOnPreviewWorld & UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::operator =(const FScopedAllowWaterSubsystemOnPreviewWorld &)
```

Явное объявление · строки 211–211

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-356473"></a>

## UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::FScopedAllowWaterSubsystemOnPreviewWorld

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 212 · prototype

```
UWaterSubsystem::FScopedAllowWaterSubsystemOnPreviewWorld::FScopedAllowWaterSubsystemOnPreviewWorld(const FScopedAllowWaterSubsystemOnPreviewWorld &)
```

Явное объявление · строки 212–212

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-356474"></a>

## UWaterSubsystem::SetAllowWaterSubsystemOnPreviewWorld

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 216 · function

```
void UWaterSubsystem::SetAllowWaterSubsystemOnPreviewWorld(bool bInValue)
```

Выполняет присваивание bAllowWaterSubsystemOnPreviewWorld из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–216

```
216 Записывает в bAllowWaterSubsystemOnPreviewWorld значение bInValue
```

<a id="sym-356475"></a>

## UWaterSubsystem::GetAllowWaterSubsystemOnPreviewWorld

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 217 · function

```
bool UWaterSubsystem::GetAllowWaterSubsystemOnPreviewWorld()
```

AST · строки 217–217

```
217 Возвращает bAllowWaterSubsystemOnPreviewWorld
```

<a id="sym-356476"></a>

## UWaterSubsystem::NotifyWaterScalabilityChangedInternal

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 221 · prototype

```
void UWaterSubsystem::NotifyWaterScalabilityChangedInternal(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-0356.md#sym-355387)

<a id="sym-356477"></a>

## UWaterSubsystem::NotifyWaterVisibilityChangedInternal

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 222 · prototype

```
void UWaterSubsystem::NotifyWaterVisibilityChangedInternal(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-0356.md#sym-355388)

<a id="sym-356478"></a>

## UWaterSubsystem::ComputeUnderwaterPostProcess

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 223 · prototype

```
void UWaterSubsystem::ComputeUnderwaterPostProcess(FVector ViewLocation,FSceneView * SceneView)
```

[Разбор связанной реализации](symbols-0356.md#sym-355392)

<a id="sym-356479"></a>

## UWaterSubsystem::SetMPCTime

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 224 · prototype

```
void UWaterSubsystem::SetMPCTime(float Time,float PrevTime)
```

[Разбор связанной реализации](symbols-0356.md#sym-355396)

<a id="sym-356480"></a>

## UWaterSubsystem::AdjustUnderwaterWaterInfoQueryFlags

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 225 · prototype

```
void UWaterSubsystem::AdjustUnderwaterWaterInfoQueryFlags(EWaterBodyQueryFlags & InOutFlags)
```

[Разбор связанной реализации](symbols-0356.md#sym-355397)

<a id="sym-356481"></a>

## UWaterSubsystem::ApplyRuntimeSettings

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 226 · prototype

```
void UWaterSubsystem::ApplyRuntimeSettings(const UWaterRuntimeSettings * Settings,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0356.md#sym-355355)

<a id="sym-356482"></a>

## UWaterSubsystem::OnMarkRenderStateDirty

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 228 · prototype

```
void UWaterSubsystem::OnMarkRenderStateDirty(UActorComponent & Component)
```

[Разбор связанной реализации](symbols-0356.md#sym-355357)

<a id="sym-356483"></a>

## UWaterSubsystem::OnWaterTerrainActorChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 230 · prototype

```
void UWaterSubsystem::OnWaterTerrainActorChanged(const AActor * TerrainActor)
```

[Разбор связанной реализации](symbols-0356.md#sym-355358)

<a id="sym-356484"></a>

## UWaterSubsystem::ShowOnScreenDebugInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 233 · prototype

```
void UWaterSubsystem::ShowOnScreenDebugInfo(const FVector & InViewLocation,const FUnderwaterPostProcessDebugInfo & InDebugInfo)
```

[Разбор связанной реализации](symbols-0356.md#sym-355398)

<a id="sym-356485"></a>

## UWaterSubsystem::DECLARE_EVENT_OneParam

Plugins/Experimental/Water/Source/Runtime/Public/WaterSubsystem.h, строка 240 · prototype

```
UWaterSubsystem::DECLARE_EVENT_OneParam(UWaterSubsystem,FOnWaterSubsystemInitialized,UWaterSubsystem *)
```

Явное объявление · строки 240–240

```
Объявляет событие. Аргументы объявления — (UWaterSubsystem,FOnWaterSubsystemInitialized,UWaterSubsystem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-356486"></a>

## UWaterTerrainComponent::GetTerrainPrimitives

Plugins/Experimental/Water/Source/Runtime/Public/WaterTerrainComponent.h, строка 23 · prototype

```
UE_API TArray<UPrimitiveComponent * > UWaterTerrainComponent::GetTerrainPrimitives() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355401)

Комментарий исходника

```
Returns a list of all Primitive Components that should render as the terrain
```

<a id="sym-356487"></a>

## UWaterTerrainComponent::GetTerrainBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterTerrainComponent.h, строка 25 · prototype

```
UE_API FBox2D UWaterTerrainComponent::GetTerrainBounds() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355402)

<a id="sym-356488"></a>

## UWaterTerrainComponent::OnRegister

Plugins/Experimental/Water/Source/Runtime/Public/WaterTerrainComponent.h, строка 27 · prototype

```
UE_API void UWaterTerrainComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0356.md#sym-355404)

<a id="sym-356489"></a>

## UWaterTerrainComponent::OnUnregister

Plugins/Experimental/Water/Source/Runtime/Public/WaterTerrainComponent.h, строка 28 · prototype

```
UE_API void UWaterTerrainComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0356.md#sym-355405)

<a id="sym-356490"></a>

## UWaterTerrainComponent::AffectsWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterTerrainComponent.h, строка 30 · prototype

```
UE_API bool UWaterTerrainComponent::AffectsWaterZone(AWaterZone * WaterZone) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355403)

<a id="sym-356491"></a>

## UWaterTerrainComponent::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterTerrainComponent.h, строка 34 · prototype

```
UE_API void UWaterTerrainComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355406)

<a id="sym-356492"></a>

## FWaterUtils::GetOrCreateTransientMID

Plugins/Experimental/Water/Source/Runtime/Public/WaterUtils.h, строка 26 · prototype

```
UMaterialInstanceDynamic * FWaterUtils::GetOrCreateTransientMID(UMaterialInstanceDynamic * InMID,FName InMIDName,UMaterialInterface * InMaterialInterface,EObjectFlags InAdditionalObjectFlags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-0356.md#sym-355407)

Комментарий исходника

```
Creates a transient UMaterialInstanceDynamic out of the material interface in input or returns the existing one if it's compatible (same parent material)
@param InMID is the current MID currently used. It will be the one returned if it's already compatible with InMaterialInterface
@param InMIDName is the UObject's name in case we need to create a MID
@param InMaterialInterface is the parent material interface of the desired MID: can be a UMaterial or UMaterialInstanceConstant, in which case 
a MID can be created, or a UMaterialInstanceDynamic, which will just be returned as-is (as we can't create MID out of another). In the latter case, it is expected to be a transient MID.
InMID is read-only so it's up to the caller to decide to update or not the MID. Usually, the calling code will be : MID = FWaterUtils::GetOrCreateTransientMID(MID, ...)
@param InAdditionalObjectFlags is the additional flags that should be set on the newly-created object, if any (it will come out with at least RF_Transient as the name of the function implies)
@return a compatible transient MID if InMaterialInterface is valid, nullptr otherwise
```

<a id="sym-356493"></a>

## FWaterUtils::GetOrCreateTransientRenderTarget2D

Plugins/Experimental/Water/Source/Runtime/Public/WaterUtils.h, строка 39 · prototype

```
UTextureRenderTarget2D * FWaterUtils::GetOrCreateTransientRenderTarget2D(UTextureRenderTarget2D * InRenderTarget,FName InRenderTargetName,const FIntPoint & InSize,ETextureRenderTargetFormat InFormat,const FLinearColor & InClearColor=FLinearColor::Black,bool bInAutoGenerateMipMaps=false)
```

[Разбор связанной реализации](symbols-0356.md#sym-355408)

Комментарий исходника

```
Creates a transient render target of the proper size/format/... or returns the existing one if it's compatible.
InRenderTarget is read-only so it's up to the caller to decide to update or not the RT. Usually, the calling code will be : RT = FWaterUtils::GetOrCreateTransientRenderTarget2D(RT, ...)
@param InRenderTarget is the current render target currently used. It will be the one returned if it's already compatible with the size/format/...
@param InRenderTargetName is the UObject's name in case we need to create a MID
@param InSize is the render target's size
@param InFormat is the render target's format
@param InClearColor is the render target's default clear color
@param bInAutoGenerateMipMaps is for generating mipmaps automatically after rendering to the render target
@return a compatible transient render target if InMaterialInterface is size/format/... is valid, nullptr otherwise
```

<a id="sym-356494"></a>

## FWaterUtils::GetOrCreateTransientRenderTarget2DArray

Plugins/Experimental/Water/Source/Runtime/Public/WaterUtils.h, строка 54 · prototype

```
UTextureRenderTarget2DArray * FWaterUtils::GetOrCreateTransientRenderTarget2DArray(UTextureRenderTarget2DArray * InRenderTarget,FName InRenderTargetName,const FIntPoint & InSize,int32 InSlices,ETextureRenderTargetFormat InFormat,const FLinearColor & InClearColor=FLinearColor::Black,bool bInAutoGenerateMipMaps=false)
```

[Разбор связанной реализации](symbols-0356.md#sym-355410)

Комментарий исходника

```
Creates a transient render target of the proper size/format/... or returns the existing one if it's compatible.
InRenderTarget is read-only so it's up to the caller to decide to update or not the RT. Usually, the calling code will be : RT = FWaterUtils::GetOrCreateTransientRenderTarget2D(RT, ...)
@param InRenderTarget is the current render target currently used. It will be the one returned if it's already compatible with the size/format/...
@param InRenderTargetName is the UObject's name in case we need to create a MID
@param InSize is the render target's size
@param InSlices is the number of slices of the render target
@param InFormat is the render target's format
@param InClearColor is the render target's default clear color
@param bInAutoGenerateMipMaps is for generating mipmaps automatically after rendering to the render target
@return a compatible transient render target if InMaterialInterface is size/format/... is valid, nullptr otherwise
```

<a id="sym-356495"></a>

## FWaterUtils::StringToGuid

Plugins/Experimental/Water/Source/Runtime/Public/WaterUtils.h, строка 57 · prototype

```
FGuid FWaterUtils::StringToGuid(const FString & InStr)
```

[Разбор связанной реализации](symbols-0356.md#sym-355412)

<a id="sym-356496"></a>

## FWaterUtils::IsWaterEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterUtils.h, строка 59 · prototype

```
bool FWaterUtils::IsWaterEnabled(bool bIsRenderThread)
```

[Разбор связанной реализации](symbols-0356.md#sym-355413)

<a id="sym-356497"></a>

## FWaterUtils::IsWaterMeshEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterUtils.h, строка 60 · prototype

```
bool FWaterUtils::IsWaterMeshEnabled(bool bIsRenderThread)
```

[Разбор связанной реализации](symbols-0356.md#sym-355414)

<a id="sym-356498"></a>

## FWaterUtils::IsWaterMeshRenderingEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterUtils.h, строка 61 · prototype

```
bool FWaterUtils::IsWaterMeshRenderingEnabled(bool bIsRenderThread)
```

[Разбор связанной реализации](symbols-0356.md#sym-355415)

<a id="sym-356499"></a>

## FWaterUtils::GetWaterMaxFlowVelocity

Plugins/Experimental/Water/Source/Runtime/Public/WaterUtils.h, строка 62 · prototype

```
float FWaterUtils::GetWaterMaxFlowVelocity(bool bIsRenderThread)
```

[Разбор связанной реализации](symbols-0356.md#sym-355416)

<a id="sym-356500"></a>

## FWaterUtils::PackFlowData

Plugins/Experimental/Water/Source/Runtime/Public/WaterUtils.h, строка 64 · prototype

```
FVector4f FWaterUtils::PackFlowData(float VelocityMagnitude,float DirectionAngle)
```

[Разбор связанной реализации](symbols-0356.md#sym-355417)

<a id="sym-356501"></a>

## FWaterCustomVersion::FWaterCustomVersion

Plugins/Experimental/Water/Source/Runtime/Public/WaterVersion.h, строка 46 · function

```
FWaterCustomVersion::FWaterCustomVersion()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-356502"></a>

## FWaterMeshIndexBuffer::FWaterMeshIndexBuffer

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 41 · function

```
FWaterMeshIndexBuffer::FWaterMeshIndexBuffer(int32 InNumQuadsPerSide)
```

AST · строки 41–41

```
41 Инициализирует — : NumQuadsPerSide(InNumQuadsPerSide)
41 Пустое тело функции.
```

<a id="sym-356503"></a>

## FWaterMeshIndexBuffer::InitRHI

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 43 · function

```
void FWaterMeshIndexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 43–54

```
46 Если (NumQuadsPerSide < 256)
48   Записывает в IndexBufferRHI значение CreateIndexBuffer<uint16>(RHICmdList)
50 Иначе
52   Записывает в IndexBufferRHI значение CreateIndexBuffer<uint32>(RHICmdList)
```

<a id="sym-356504"></a>

## FWaterMeshIndexBuffer::GetIndexCount

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 56 · function

```
int32 FWaterMeshIndexBuffer::GetIndexCount() const
```

AST · строки 56–56

```
56 Возвращает NumIndices
```

<a id="sym-356505"></a>

## FWaterMeshIndexBuffer::CreateIndexBuffer

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 60 · function

```
FBufferRHIRef FWaterMeshIndexBuffer::CreateIndexBuffer(FRHICommandListBase & RHICmdList)
```

AST · строки 60–101

```
62 Объявляет — TArray<IndexType> Indices;
65 Вызывает Indices.Reserve(NumQuadsPerSide * NumQuadsPerSide * 6)
68 Цикл — for (int32 Morton = 0; Morton < NumQuadsPerSide * NumQuadsPerSide; Morton++)
70   Объявляет — int32 SquareX = FMath::ReverseMortonCode2(Morton);
71   Объявляет — int32 SquareY = FMath::ReverseMortonCode2(Morton >> 1);
73   Объявляет — bool ForwardDiagonal = false;
75   Если (SquareX % 2)
77     Записывает в ForwardDiagonal значение !ForwardDiagonal
79   Если (SquareY % 2)
81     Записывает в ForwardDiagonal значение !ForwardDiagonal
84   Объявляет — int32 Index0 = SquareX + SquareY * (NumQuadsPerSide + 1);
85   Объявляет — int32 Index1 = Index0 + 1;
86   Объявляет — int32 Index2 = Index0 + (NumQuadsPerSide + 1);
87   Объявляет — int32 Index3 = Index2 + 1;
89   Вызывает Indices.Add(Index3)
90   Вызывает Indices.Add(Index1)
91   Вызывает Indices.Add(ForwardDiagonal ? Index2 : Index0)
92   Вызывает Indices.Add(Index0)
93   Вызывает Indices.Add(Index2)
94   Вызывает Indices.Add(ForwardDiagonal ? Index1 : Index3)
97 Записывает в NumIndices значение Indices.Num()
100 Возвращает UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FWaterMeshIndexBuffer"), EBufferUsageFlags::Static, MakeConstArrayView(Indices))
```

<a id="sym-356506"></a>

## FWaterMeshVertexBuffer::FWaterMeshVertexBuffer

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 112 · function

```
FWaterMeshVertexBuffer::FWaterMeshVertexBuffer(int32 InNumQuadsPerSide)
```

AST · строки 112–112

```
112 Инициализирует — : NumQuadsPerSide(InNumQuadsPerSide)
112 Пустое тело функции.
```

<a id="sym-356507"></a>

## FWaterMeshVertexBuffer::InitRHI

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 114 · function

```
void FWaterMeshVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 114–148

```
116 Вызывает ensureAlways(NumQuadsPerSide > 0)
117 Объявляет — const uint32 NumVertsPerSide = NumQuadsPerSide + 1;
119 Записывает в NumVerts значение NumVertsPerSide * NumVertsPerSide
121 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex<FVector4f>(TEXT("FWaterMeshVertexBuffer"), NumVerts) .AddUsage(EBufferUsageFlags::Static | EBufferUsageFlags::ShaderResource) .SetInitialState(ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask) .SetInitActionInitializer();
127 Объявляет — TRHIBufferInitializer<FVector4f> DummyContents = RHICmdList.CreateBufferInitializer(CreateDesc);
129 Цикл — for (uint32 VertY = 0; VertY < NumVertsPerSide; VertY++)
131   Объявляет — FVector4f VertPos;
132   Записывает в VertPos.Y значение (float)VertY / NumQuadsPerSide - 0.5f
134   Цикл — for (uint32 VertX = 0; VertX < NumVertsPerSide; VertX++)
136     Записывает в VertPos.X значение (float)VertX / NumQuadsPerSide - 0.5f
138     Записывает в DummyContents[NumVertsPerSide * VertY + VertX] значение VertPos
142 Записывает в VertexBufferRHI значение DummyContents.Finalize()
143 Записывает в SRV значение RHICmdList.CreateShaderResourceView( VertexBufferRHI, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(PF_R32_FLOAT))
```

<a id="sym-356508"></a>

## FWaterMeshVertexBuffer::ReleaseRHI

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 150 · function

```
void FWaterMeshVertexBuffer::ReleaseRHI()
```

AST · строки 150–154

```
152 Вызывает SRV.SafeRelease()
153 Вызывает FVertexBuffer::ReleaseRHI()
```

<a id="sym-356509"></a>

## FWaterMeshVertexBuffer::GetVertexCount

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 156 · function

```
int32 FWaterMeshVertexBuffer::GetVertexCount() const
```

AST · строки 156–156

```
156 Возвращает NumVerts
```

<a id="sym-356510"></a>

## FWaterMeshVertexBuffer::GetSRV

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 157 · function

```
FRHIShaderResourceView * FWaterMeshVertexBuffer::GetSRV()
```

AST · строки 157–157

```
157 Возвращает SRV
```

<a id="sym-356511"></a>

## TWaterVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 194 · prototype

```
TWaterVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(FWaterVertexFactoryType)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-356512"></a>

## TWaterVertexFactory::TWaterVertexFactory

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 203 · prototype

```
TWaterVertexFactory::TWaterVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,int32 InNumQuadsPerSide,int32 InNumQuadsLOD0,int32 InNumDensities,float InLeafSize,float InLODScale)
```

[Разбор связанной реализации](symbols-0357.md#sym-356529)

<a id="sym-356513"></a>

## TWaterVertexFactory::~TWaterVertexFactory

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 204 · prototype

```
TWaterVertexFactory::~TWaterVertexFactory()
```

[Разбор связанной реализации](symbols-0357.md#sym-356530)

<a id="sym-356514"></a>

## TWaterVertexFactory::InitRHI

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 209 · prototype

```
void TWaterVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0357.md#sym-356531)

Комментарий исходника

```
Constructs render resources for this vertex factory.
```

<a id="sym-356515"></a>

## TWaterVertexFactory::ReleaseRHI

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 214 · prototype

```
void TWaterVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0357.md#sym-356532)

Комментарий исходника

```
Release render resources for this vertex factory.
```

<a id="sym-356516"></a>

## TWaterVertexFactory::ShouldCompilePermutation

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 219 · prototype

```
bool TWaterVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-0357.md#sym-356534)

Комментарий исходника

```
Should we cache the material's shader type on this platform with this vertex factory?
```

<a id="sym-356517"></a>

## TWaterVertexFactory::ModifyCompilationEnvironment

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 221 · prototype

```
void TWaterVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0357.md#sym-356535)

<a id="sym-356518"></a>

## TWaterVertexFactory::ValidateCompiledResult

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 223 · prototype

```
void TWaterVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0357.md#sym-356536)

<a id="sym-356519"></a>

## TWaterVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 225 · prototype

```
void TWaterVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-0357.md#sym-356537)

<a id="sym-356520"></a>

## TWaterVertexFactory::GetWaterVertexFactoryUniformBuffer

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 227 · function

```
const FUniformBufferRHIRef TWaterVertexFactory::GetWaterVertexFactoryUniformBuffer(EWaterMeshRenderGroupType InRenderGroupType) const
```

AST · строки 227–227

```
227 Возвращает UniformBuffers[(int32)InRenderGroupType]
```

<a id="sym-356521"></a>

## TWaterVertexFactory::UsesIndirectDraws

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 229 · function

```
bool TWaterVertexFactory::UsesIndirectDraws()
```

AST · строки 229–229

```
229 Возвращает DrawMode == EWaterVertexFactoryDrawMode::Indirect || DrawMode == EWaterVertexFactoryDrawMode::IndirectInstancedStereo
```

<a id="sym-356522"></a>

## TWaterVertexFactory::UsesInstancedStereo

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 230 · function

```
bool TWaterVertexFactory::UsesInstancedStereo()
```

Результат определяет оператор == для левого операнда DrawMode и правого операнда EWaterVertexFactoryDrawMode::IndirectInstancedStereo.

AST · строки 230–230

```
230 Возвращает DrawMode == EWaterVertexFactoryDrawMode::IndirectInstancedStereo
```

<a id="sym-356523"></a>

## TWaterVertexFactory::SetupUniformDataForGroup

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 233 · prototype

```
void TWaterVertexFactory::SetupUniformDataForGroup(EWaterMeshRenderGroupType InRenderGroupType)
```

[Разбор связанной реализации](symbols-0357.md#sym-356533)

<a id="sym-356524"></a>

## GetWaterVertexFactoryType

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 249 · prototype

```
const FVertexFactoryType * GetWaterVertexFactoryType(bool bWithWaterSelectionSupport,EWaterVertexFactoryDrawMode DrawMode)
```

[Разбор связанной реализации](symbols-0356.md#sym-355441)

<a id="sym-356525"></a>

## TWaterMeshUserData::TWaterMeshUserData

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 258 · prototype

```
TWaterMeshUserData::TWaterMeshUserData()
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-356526"></a>

## TWaterMeshUserData::TWaterMeshUserData

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 260 · function

```
TWaterMeshUserData::TWaterMeshUserData(EWaterMeshRenderGroupType InRenderGroupType,const TWaterInstanceDataBuffers<bWithWaterSelectionSupport> * InInstanceDataBuffers)
```

AST · строки 260–264

```
261 Инициализирует — : RenderGroupType(InRenderGroupType) , InstanceDataBuffers(InInstanceDataBuffers)
263 Пустое тело функции.
```

<a id="sym-356527"></a>

## TWaterMeshUserDataBuffers::TWaterMeshUserDataBuffers

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 294 · function

```
TWaterMeshUserDataBuffers::TWaterMeshUserDataBuffers(const TWaterInstanceDataBuffers<bWithWaterSelectionSupport> * InInstanceDataBuffers)
```

AST · строки 294–306

```
296 Объявляет — int32 Index = 0;
297 Записывает в UserData[Index++] значение MakeUnique<WaterMeshUserDataType>(EWaterMeshRenderGroupType::RG_RenderWaterTiles, InInstanceDataBuffers)
299 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
300   Если (bWithWaterSelectionSupport)
302     Записывает в UserData[Index++] значение MakeUnique<WaterMeshUserDataType>(EWaterMeshRenderGroupType::RG_RenderSelectedWaterTilesOnly, InInstanceDataBuffers)
303     Записывает в UserData[Index++] значение MakeUnique<WaterMeshUserDataType>(EWaterMeshRenderGroupType::RG_RenderUnselectedWaterTilesOnly, InInstanceDataBuffers)
```

<a id="sym-356528"></a>

## TWaterMeshUserDataBuffers::GetUserData

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.h, строка 308 · function

```
const WaterMeshUserDataType * TWaterMeshUserDataBuffers::GetUserData(EWaterMeshRenderGroupType InRenderGroupType)
```

AST · строки 308–311

```
310 Возвращает UserData[(int32)InRenderGroupType].Get()
```

<a id="sym-356529"></a>

## TWaterVertexFactory::TWaterVertexFactory

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.inl, строка 18 · function

```
TWaterVertexFactory::TWaterVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,int32 InNumQuadsPerSide,int32 InNumQuadsLOD0,int32 InNumDensities,float InLeafSize,float InLODScale)
```

AST · строки 18–28

```
19 Инициализирует — : FVertexFactory(InFeatureLevel) , NumQuadsPerSide(InNumQuadsPerSide) , NumQuadsLOD0(InNumQuadsLOD0) , NumDensities(InNumDensities) , LeafSize(InLeafSize) , LODScale(InLODScale)
26 Записывает в VertexBuffer значение new FWaterMeshVertexBuffer(NumQuadsPerSide)
27 Записывает в IndexBuffer значение new FWaterMeshIndexBuffer(NumQuadsPerSide)
```

<a id="sym-356530"></a>

## TWaterVertexFactory::~TWaterVertexFactory

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.inl, строка 31 · function

```
TWaterVertexFactory::~TWaterVertexFactory()
```

AST · строки 31–35

```
33 Операция — delete VertexBuffer
34 Операция — delete IndexBuffer
```

<a id="sym-356531"></a>

## TWaterVertexFactory::InitRHI

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.inl, строка 38 · function

```
void TWaterVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 38–120

```
40 Вызывает Super::InitRHI(RHICmdList)
43 Вызывает SetupUniformDataForGroup(EWaterMeshRenderGroupType::RG_RenderWaterTiles)
45 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
46   Вызывает SetupUniformDataForGroup(EWaterMeshRenderGroupType::RG_RenderSelectedWaterTilesOnly)
47   Вызывает SetupUniformDataForGroup(EWaterMeshRenderGroupType::RG_RenderUnselectedWaterTilesOnly)
50 Вызывает VertexBuffer->InitResource(RHICmdList)
51 Вызывает IndexBuffer->InitResource(RHICmdList)
54 Вызывает check(Streams.Num() == 0)
57 Объявляет — FVertexStream PositionVertexStream;
58 Записывает в PositionVertexStream.VertexBuffer значение VertexBuffer
59 Записывает в PositionVertexStream.Stride значение sizeof(FVector4f)
60 Записывает в PositionVertexStream.Offset значение 0
61 Записывает в PositionVertexStream.VertexStreamUsage значение EVertexStreamUsage::Default
63 Объявляет — FVertexElement VertexPositionElement(Streams.Add(PositionVertexStream), 0, VET_Float4, 0, PositionVertexStream.Stride, false);
66 Объявляет — FVertexDeclarationElementList Elements;
67 Вызывает Elements.Add(VertexPositionElement)
70 Если (UsesIndirectDraws())
73   Если (!UsesInstancedStereo())
75     Объявляет — FVertexStream InstanceDataVertexStream;
76     Записывает в InstanceDataVertexStream.VertexBuffer значение nullptr
77     Записывает в InstanceDataVertexStream.Stride значение sizeof(uint32)
78     Записывает в InstanceDataVertexStream.Offset значение 0
79     Записывает в InstanceDataVertexStream.VertexStreamUsage значение EVertexStreamUsage::Instancing
81     Объявляет — constexpr int NumBuffers = bWithWaterSelectionSupport ? 4 : 3;
83     Цикл — for (int i = 0; i < NumBuffers; ++i)
85       Вызывает Elements.Add(FVertexElement(Streams.Add(InstanceDataVertexStream), 0, VET_UInt, 8 + i, InstanceDataVertexStream.Stride, true))
89 Иначе
89   Если (NumAdditionalVertexStreams > 0)
92     Объявляет — FVertexStream InstanceDataVertexStream;
93     Записывает в InstanceDataVertexStream.VertexBuffer значение nullptr
94     Записывает в InstanceDataVertexStream.Stride значение sizeof(FVector4f)
95     Записывает в InstanceDataVertexStream.Offset значение 0
96     Записывает в InstanceDataVertexStream.VertexStreamUsage значение EVertexStreamUsage::Instancing
98     Цикл — for (int32 StreamIdx = 0; StreamIdx < NumAdditionalVertexStreams; ++StreamIdx)
100       Объявляет — FVertexElement InstanceElement(Streams.Add(InstanceDataVertexStream), 0, VET_Float4, 8 + StreamIdx, InstanceDataVertexStream.Stride, true);
101       Вызывает Elements.Add(InstanceElement)
105 Ветка препроцессора — #if 0
106   Объявляет — const bool bCanUseGPUScene = UseGPUScene(GMaxRHIShaderPlatform, GMaxRHIFeatureLevel);
109   Объявляет — const uint8 Index = static_cast<uint8>(EVertexInputStreamType::Default);
110   Записывает в PrimitiveIdStreamIndex[Index] значение -1
111   Если (GetType()->SupportsPrimitiveIdStream() && bCanUseGPUScene)
114     Вызывает Elements.Add(AccessStreamComponent(FVertexStreamComponent(&GPrimitiveIdDummy, 0, 0, sizeof(uint32), VET_UInt, EVertexStreamUsage::Instancing), 13))
115     Записывает в PrimitiveIdStreamIndex[Index] значение Elements.Last().StreamIndex
119 Вызывает InitDeclaration(Elements)
```

<a id="sym-356532"></a>

## TWaterVertexFactory::ReleaseRHI

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.inl, строка 123 · function

```
void TWaterVertexFactory::ReleaseRHI()
```

AST · строки 123–141

```
125 Перебор — for (auto& UniformBuffer : UniformBuffers)
127   Вызывает UniformBuffer.SafeRelease()
130 Если (VertexBuffer)
132   Вызывает VertexBuffer->ReleaseResource()
135 Если (IndexBuffer)
137   Вызывает IndexBuffer->ReleaseResource()
140 Вызывает Super::ReleaseRHI()
```

<a id="sym-356533"></a>

## TWaterVertexFactory::SetupUniformDataForGroup

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.inl, строка 144 · function

```
void TWaterVertexFactory::SetupUniformDataForGroup(EWaterMeshRenderGroupType InRenderGroupType)
```

AST · строки 144–161

```
146 Объявляет — FWaterVertexFactoryParameters UniformParams;
147 Записывает в UniformParams.NumQuadsPerTileSide значение NumQuadsPerSide
148 Записывает в UniformParams.NumQuadsLOD0 значение NumQuadsLOD0
149 Записывает в UniformParams.NumDensities значение NumDensities
150 Записывает в UniformParams.LODScale значение LODScale
151 Записывает в UniformParams.LeafSize значение LeafSize
152 Записывает в UniformParams.bRenderSelected значение true
153 Записывает в UniformParams.bRenderUnselected значение true
155 Ветка препроцессора — #if WITH_WATER_SELECTION_SUPPORT
156   Записывает в UniformParams.bRenderSelected значение (InRenderGroupType != EWaterMeshRenderGroupType::RG_RenderUnselectedWaterTilesOnly)
157   Записывает в UniformParams.bRenderUnselected значение (InRenderGroupType != EWaterMeshRenderGroupType::RG_RenderSelectedWaterTilesOnly)
160 Записывает в UniformBuffers[(int32)InRenderGroupType] значение FWaterVertexFactoryBufferRef::CreateUniformBufferImmediate(UniformParams, UniformBuffer_MultiFrame)
```

<a id="sym-356534"></a>

## TWaterVertexFactory::ShouldCompilePermutation

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.inl, строка 164 · function

```
bool TWaterVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

AST · строки 164–187

```
166 Объявляет — const bool bIsCompatibleWithWater = ((Parameters.MaterialParameters.MaterialDomain == MD_Surface) && Parameters.MaterialParameters.bIsUsedWithWater) || Parameters.MaterialParameters.bIsSpecialEngineMaterial;
167 Если (bIsCompatibleWithWater)
170   Если (UsesIndirectDraws())
172     Объявляет — const UE::StereoRenderUtils::FStereoShaderAspects Aspects(Parameters.Platform);
173     Объявляет — const bool bMatchingISRConfig = UsesInstancedStereo() == Aspects.IsInstancedStereoEnabled();
174     Если (!bMatchingISRConfig)
176       Возвращает false
181   Объявляет — const bool bSupportEditor = EnumHasAllFlags(Parameters.Flags, EShaderPermutationFlags::HasEditorOnlyData);
182   Объявляет — const bool bSupportCookedEditor = IsPCPlatform(Parameters.Platform) && !IsMobilePlatform(Parameters.Platform);
184   Возвращает !bWithWaterSelectionSupport || bSupportEditor || bSupportCookedEditor
186 Возвращает false
```

<a id="sym-356535"></a>

## TWaterVertexFactory::ModifyCompilationEnvironment

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.inl, строка 190 · function

```
void TWaterVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 190–215

```
192 Вызывает OutEnvironment.SetDefine(TEXT("WATER_MESH_FACTORY"), 1)
193 Ветка препроцессора — #if 0
194   Объявляет — const bool bUseGPUSceneAndPrimitiveIdStream = Type->SupportsPrimitiveIdStream() && UseGPUScene(Parameters.Platform, GetMaxSupportedFeatureLevel(Parameters.Platform)) // TODO: support GPUScene on mobile && !IsMobilePlatform(Parameters.Platform);
200   Вызывает OutEnvironment.SetDefine(TEXT("VF_SUPPORTS_PRIMITIVE_SCENE_DATA"), bUseGPUSceneAndPrimitiveIdStream)
203 Если (bWithWaterSelectionSupport)
205   Вызывает OutEnvironment.SetDefine(TEXT("USE_VERTEXFACTORY_HITPROXY_ID"), TEXT("1"))
206   Вызывает OutEnvironment.SetDefine(TEXT("WITH_WATER_SELECTION_SUPPORT_VF"), TEXT("1"))
208 Если (UsesIndirectDraws())
210   Вызывает OutEnvironment.SetDefine(TEXT("WATER_MESH_DRAW_INDIRECT"), TEXT("1"))
211   Вызывает OutEnvironment.CompilerFlags.Add(CFLAG_IndirectDraw)
214 Вызывает OutEnvironment.SetDefine(TEXT("RAY_TRACING_DYNAMIC_MESH_IN_WORLD_SPACE"), TEXT("1"))
```

<a id="sym-356536"></a>

## TWaterVertexFactory::ValidateCompiledResult

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.inl, строка 218 · function

```
void TWaterVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

AST · строки 218–228

```
220 Ветка препроцессора — #if 0
221   Если (Type->SupportsPrimitiveIdStream() && UseGPUScene(Platform, GetMaxSupportedFeatureLevel(Platform)) && ParameterMap.ContainsParameterAllocation(FPrimitiveUniformShaderParameters::FTypeInfo::GetStructMetadata()->GetShaderVariableName()))
225     Вызывает OutErrors.AddUnique(*FString::Printf(TEXT("Shader attempted to bind the Primitive uniform buffer even though Vertex Factory %s computes a PrimitiveId per-instance.  This will break auto-instancing.  Shaders should use GetPrimitiveData(Parameters).Member instead of Primitive.Member."), Type->GetName()))
```

<a id="sym-356537"></a>

## TWaterVertexFactory::GetPSOPrecacheVertexFetchElements

Plugins/Experimental/Water/Source/Runtime/Public/WaterVertexFactory.inl, строка 231 · function

```
void TWaterVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

AST · строки 231–258

```
234 Вызывает Elements.Add(FVertexElement(0, 0, VET_Float4, 0, sizeof(FVector4f), false))
237 Если (UsesIndirectDraws())
240   Если (!UsesInstancedStereo())
242     Вызывает Elements.Add(FVertexElement(1, 0, VET_UInt, 8, sizeof(uint32), true))
243     Вызывает Elements.Add(FVertexElement(2, 0, VET_UInt, 9, sizeof(uint32), true))
244     Вызывает Elements.Add(FVertexElement(3, 0, VET_UInt, 10, sizeof(uint32), true))
245     Если (bWithWaterSelectionSupport)
247       Вызывает Elements.Add(FVertexElement(4, 0, VET_UInt, 11, sizeof(uint32), true))
251 Иначе
251   Если (NumAdditionalVertexStreams > 0)
253     Цикл — for (int32 StreamIdx = 0; StreamIdx < NumAdditionalVertexStreams; ++StreamIdx)
255       Вызывает Elements.Add(FVertexElement(1 + StreamIdx, 0, VET_Float4, 8 + StreamIdx, sizeof(FVector4f), true))
```

<a id="sym-356538"></a>

## FWaterViewExtension::FWaterViewExtension

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 16 · prototype

```
FWaterViewExtension::FWaterViewExtension(const FAutoRegister & AutoReg,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0356.md#sym-355443)

<a id="sym-356539"></a>

## FWaterViewExtension::~FWaterViewExtension

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 17 · prototype

```
FWaterViewExtension::~FWaterViewExtension()
```

[Разбор связанной реализации](symbols-0356.md#sym-355444)

<a id="sym-356540"></a>

## FWaterViewExtension::Initialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 19 · prototype

```
void FWaterViewExtension::Initialize()
```

[Разбор связанной реализации](symbols-0356.md#sym-355446)

<a id="sym-356541"></a>

## FWaterViewExtension::Deinitialize

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 20 · prototype

```
void FWaterViewExtension::Deinitialize()
```

[Разбор связанной реализации](symbols-0356.md#sym-355447)

<a id="sym-356542"></a>

## FWaterViewExtension::SetupView

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 23 · prototype

```
void FWaterViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0356.md#sym-355463)

Комментарий исходника

```
FSceneViewExtensionBase implementation :
```

<a id="sym-356543"></a>

## FWaterViewExtension::SetupViewFamily

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 24 · prototype

```
void FWaterViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0356.md#sym-355460)

<a id="sym-356544"></a>

## FWaterViewExtension::BeginRenderViewFamily

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 25 · prototype

```
void FWaterViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0356.md#sym-355465)

<a id="sym-356545"></a>

## FWaterViewExtension::PreRenderViewFamily_RenderThread

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 26 · prototype

```
void FWaterViewExtension::PreRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0356.md#sym-355470)

<a id="sym-356546"></a>

## FWaterViewExtension::PreRenderView_RenderThread

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 27 · prototype

```
void FWaterViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0356.md#sym-355471)

<a id="sym-356547"></a>

## FWaterViewExtension::PreRenderBasePass_RenderThread

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 28 · prototype

```
void FWaterViewExtension::PreRenderBasePass_RenderThread(FRDGBuilder & GraphBuilder,bool bDepthBufferIsPopulated)
```

[Разбор связанной реализации](symbols-0356.md#sym-355472)

<a id="sym-356548"></a>

## FWaterViewExtension::MarkWaterInfoTextureForRebuild

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 31 · prototype

```
void FWaterViewExtension::MarkWaterInfoTextureForRebuild(const UE::WaterInfo::FRenderingContext & RenderContext)
```

[Разбор связанной реализации](symbols-0356.md#sym-355473)

<a id="sym-356549"></a>

## FWaterViewExtension::MarkGPUDataDirty

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 33 · prototype

```
void FWaterViewExtension::MarkGPUDataDirty()
```

[Разбор связанной реализации](symbols-0356.md#sym-355474)

<a id="sym-356550"></a>

## FWaterViewExtension::AddWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 35 · prototype

```
void FWaterViewExtension::AddWaterZone(AWaterZone * InWaterZone)
```

[Разбор связанной реализации](symbols-0356.md#sym-355475)

<a id="sym-356551"></a>

## FWaterViewExtension::RemoveWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 36 · prototype

```
void FWaterViewExtension::RemoveWaterZone(AWaterZone * InWaterZone)
```

[Разбор связанной реализации](symbols-0356.md#sym-355476)

<a id="sym-356552"></a>

## FWaterViewExtension::GetZoneLocation

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 38 · prototype

```
bool FWaterViewExtension::GetZoneLocation(const AWaterZone * InWaterZone,int32 PlayerIndex,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355477)

<a id="sym-356553"></a>

## FWaterViewExtension::CreateSceneProxyQuadtrees

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 40 · prototype

```
void FWaterViewExtension::CreateSceneProxyQuadtrees(FWaterMeshSceneProxy * SceneProxy)
```

[Разбор связанной реализации](symbols-0356.md#sym-355478)

<a id="sym-356554"></a>

## FWaterViewExtension::GetWaterZoneInfos

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 64 · function

```
const TWeakObjectPtrKeyMap<AWaterZone,FWaterZoneInfo> & FWaterViewExtension::GetWaterZoneInfos() const
```

Границы Ctags · строки 64–64

```
64 Возвращает WaterZoneInfos
```

<a id="sym-356555"></a>

## FWaterViewExtension::UpdateGPUBuffers

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 99 · prototype

```
void FWaterViewExtension::UpdateGPUBuffers()
```

[Разбор связанной реализации](symbols-0356.md#sym-355449)

<a id="sym-356556"></a>

## FWaterViewExtension::UpdateViewInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 101 · prototype

```
void FWaterViewExtension::UpdateViewInfo(AWaterZone * WaterZone,const FSceneView & InView)
```

[Разбор связанной реализации](symbols-0356.md#sym-355461)

<a id="sym-356557"></a>

## FWaterViewExtension::RenderWaterInfoTexture

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 103 · prototype

```
void FWaterViewExtension::RenderWaterInfoTexture(FSceneViewFamily & InViewFamily,FSceneView & InView,const FWaterZoneInfo * WaterZoneInfo,FSceneInterface * Scene,const FVector & ZoneCenter)
```

[Разбор связанной реализации](symbols-0356.md#sym-355462)

<a id="sym-356558"></a>

## FWaterViewExtension::GetOrAddViewindex

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 106 · prototype

```
int32 FWaterViewExtension::GetOrAddViewindex(const FSceneView & InView)
```

[Разбор связанной реализации](symbols-0356.md#sym-355457)

Комментарий исходника

```
Returns the index in the views array corresponding to InView's PlayerIndex. If the index is not found it adds a new entry.
```

<a id="sym-356559"></a>

## FWaterViewExtension::GetViewIndex

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 108 · prototype

```
int32 FWaterViewExtension::GetViewIndex(int32 PlayerIndex) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355458)

Комментарий исходника

```
Returns the index in the views array corresponding to InView's PlayerIndex. INDEX_NONE if it doesn't find it
```

<a id="sym-356560"></a>

## FWaterViewExtension::GetViewIndex

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 109 · prototype

```
int32 FWaterViewExtension::GetViewIndex(const FSceneView & InView) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355459)

<a id="sym-356561"></a>

## FWaterViewExtension::ShouldHaveWaterZoneViewData

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 111 · prototype

```
bool FWaterViewExtension::ShouldHaveWaterZoneViewData(const FSceneView & InView) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355468)

<a id="sym-356562"></a>

## FWaterViewExtension::DrawDebugInfo

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 113 · prototype

```
void FWaterViewExtension::DrawDebugInfo(const FSceneView & InView,AWaterZone * WaterZone)
```

[Разбор связанной реализации](symbols-0356.md#sym-355469)

<a id="sym-356563"></a>

## FWaterViewExtension::OnWorldDestroyed

Plugins/Experimental/Water/Source/Runtime/Public/WaterViewExtension.h, строка 115 · prototype

```
void FWaterViewExtension::OnWorldDestroyed(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0356.md#sym-355445)

<a id="sym-356564"></a>

## UWaterWavesBase::GetMaxWaveHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 19 · prototype

```
float UWaterWavesBase::GetMaxWaveHeight() const
```

Явное объявление · строки 19–19

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-356565"></a>

## UWaterWavesBase::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 40 · prototype

```
UWaterWavesBase::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateWavesData,UWaterWavesBase *,EPropertyChangeType::Type)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateWavesData,UWaterWavesBase *,EPropertyChangeType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-356566"></a>

## UWaterWaves::GetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 50 · function

```
const UWaterWaves * UWaterWaves::GetWaterWaves() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 50–50

```
50 Возвращает this
```

<a id="sym-356567"></a>

## UWaterWaves::GetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 51 · function

```
UWaterWaves * UWaterWaves::GetWaterWaves()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 51–51

```
51 Возвращает this
```

<a id="sym-356568"></a>

## UWaterWavesAsset::UWaterWavesAsset

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 60 · prototype

```
UE_API UWaterWavesAsset::UWaterWavesAsset()
```

[Разбор связанной реализации](symbols-0356.md#sym-355480)

<a id="sym-356569"></a>

## UWaterWavesAsset::SetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 62 · prototype

```
UE_API void UWaterWavesAsset::SetWaterWaves(UWaterWaves * InWaterWaves)
```

[Разбор связанной реализации](symbols-0356.md#sym-355481)

<a id="sym-356570"></a>

## UWaterWavesAsset::GetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 63 · function

```
const UWaterWaves * UWaterWavesAsset::GetWaterWaves() const
```

AST · строки 63–63

```
63 Возвращает WaterWaves
```

<a id="sym-356571"></a>

## UWaterWavesAsset::GetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 64 · function

```
UWaterWaves * UWaterWavesAsset::GetWaterWaves()
```

AST · строки 64–64

```
64 Возвращает WaterWaves
```

<a id="sym-356572"></a>

## UWaterWavesAsset::BeginDestroy

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 66 · prototype

```
UE_API void UWaterWavesAsset::BeginDestroy()
```

[Разбор связанной реализации](symbols-0356.md#sym-355482)

<a id="sym-356573"></a>

## UWaterWavesAsset::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 68 · prototype

```
UE_API void UWaterWavesAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0356.md#sym-355483)

<a id="sym-356574"></a>

## UWaterWavesAsset::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 69 · prototype

```
UE_API void UWaterWavesAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0356.md#sym-355484)

<a id="sym-356575"></a>

## UWaterWavesAsset::PreEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 70 · prototype

```
UE_API void UWaterWavesAsset::PreEditUndo()
```

[Разбор связанной реализации](symbols-0356.md#sym-355485)

<a id="sym-356576"></a>

## UWaterWavesAsset::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 71 · prototype

```
UE_API void UWaterWavesAsset::PostEditUndo()
```

[Разбор связанной реализации](symbols-0356.md#sym-355486)

<a id="sym-356577"></a>

## UWaterWavesAsset::PreEditChange

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 72 · prototype

```
UE_API void UWaterWavesAsset::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0356.md#sym-355487)

<a id="sym-356578"></a>

## UWaterWavesAsset::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 73 · prototype

```
UE_API void UWaterWavesAsset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355488)

<a id="sym-356579"></a>

## UWaterWavesAsset::OnWavesDataUpdated

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 78 · prototype

```
UE_API void UWaterWavesAsset::OnWavesDataUpdated(UWaterWavesBase * InWaterWaves,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-0356.md#sym-355489)

<a id="sym-356580"></a>

## UWaterWavesAsset::RegisterOnUpdateWavesData

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 79 · prototype

```
UE_API void UWaterWavesAsset::RegisterOnUpdateWavesData(UWaterWaves * InWaterWaves,bool bRegister)
```

[Разбор связанной реализации](symbols-0356.md#sym-355490)

<a id="sym-356581"></a>

## UWaterWavesAsset::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 85 · prototype

```
UWaterWavesAsset::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateWavesAssetData,UWaterWavesAsset *,EPropertyChangeType::Type)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateWavesAssetData,UWaterWavesAsset *,EPropertyChangeType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-356582"></a>

## UWaterWavesAssetReference::SetWaterWavesAsset

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 100 · prototype

```
UE_API void UWaterWavesAssetReference::SetWaterWavesAsset(UWaterWavesAsset * InWaterWavesAsset)
```

[Разбор связанной реализации](symbols-0356.md#sym-355491)

<a id="sym-356583"></a>

## UWaterWavesAssetReference::BeginDestroy

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 101 · prototype

```
UE_API void UWaterWavesAssetReference::BeginDestroy()
```

[Разбор связанной реализации](symbols-0356.md#sym-355492)

<a id="sym-356584"></a>

## UWaterWavesAssetReference::GetWaterWavesAsset

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 102 · function

```
const UWaterWavesAsset * UWaterWavesAssetReference::GetWaterWavesAsset(UWaterWaves * InWaterWavesAsset) const
```

AST · строки 102–102

```
102 Возвращает WaterWavesAsset
```

<a id="sym-356585"></a>

## UWaterWavesAssetReference::GetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 109 · function

```
const UWaterWaves * UWaterWavesAssetReference::GetWaterWaves() const
```

AST · строки 109–109

```
109 Возвращает WaterWavesAsset ? WaterWavesAsset->GetWaterWaves() : nullptr
```

<a id="sym-356586"></a>

## UWaterWavesAssetReference::GetWaterWaves

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 110 · function

```
UWaterWaves * UWaterWavesAssetReference::GetWaterWaves()
```

AST · строки 110–110

```
110 Возвращает WaterWavesAsset ? WaterWavesAsset->GetWaterWaves() : nullptr
```

<a id="sym-356587"></a>

## UWaterWavesAssetReference::GetMaxWaveHeight

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 112 · prototype

```
UE_API float UWaterWavesAssetReference::GetMaxWaveHeight() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355493)

<a id="sym-356588"></a>

## UWaterWavesAssetReference::GetWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 113 · prototype

```
UE_API float UWaterWavesAssetReference::GetWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime,FVector & OutNormal) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355494)

<a id="sym-356589"></a>

## UWaterWavesAssetReference::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 114 · prototype

```
UE_API float UWaterWavesAssetReference::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InWaterDepth,float InTime) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355495)

<a id="sym-356590"></a>

## UWaterWavesAssetReference::GetWaveAttenuationFactor

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 115 · prototype

```
UE_API float UWaterWavesAssetReference::GetWaveAttenuationFactor(const FVector & InPosition,float InWaterDepth,float InTargetWaveMaskDepth) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355496)

<a id="sym-356591"></a>

## UWaterWavesAssetReference::PostDuplicate

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 118 · prototype

```
UE_API void UWaterWavesAssetReference::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0356.md#sym-355497)

<a id="sym-356592"></a>

## UWaterWavesAssetReference::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 119 · prototype

```
UE_API void UWaterWavesAssetReference::PostLoad()
```

[Разбор связанной реализации](symbols-0356.md#sym-355498)

<a id="sym-356593"></a>

## UWaterWavesAssetReference::PreEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 120 · prototype

```
UE_API void UWaterWavesAssetReference::PreEditUndo()
```

[Разбор связанной реализации](symbols-0356.md#sym-355499)

<a id="sym-356594"></a>

## UWaterWavesAssetReference::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 121 · prototype

```
UE_API void UWaterWavesAssetReference::PostEditUndo()
```

[Разбор связанной реализации](symbols-0356.md#sym-355500)

<a id="sym-356595"></a>

## UWaterWavesAssetReference::PreEditChange

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 122 · prototype

```
UE_API void UWaterWavesAssetReference::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0356.md#sym-355501)

<a id="sym-356596"></a>

## UWaterWavesAssetReference::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 123 · prototype

```
UE_API void UWaterWavesAssetReference::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355502)

<a id="sym-356597"></a>

## UWaterWavesAssetReference::OnWavesAssetDataUpdated

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 128 · prototype

```
UE_API void UWaterWavesAssetReference::OnWavesAssetDataUpdated(UWaterWavesAsset * InWaterWavesAsset,EPropertyChangeType::Type InChangeType)
```

[Разбор связанной реализации](symbols-0356.md#sym-355503)

<a id="sym-356598"></a>

## UWaterWavesAssetReference::RegisterOnUpdateWavesAssetData

Plugins/Experimental/Water/Source/Runtime/Public/WaterWaves.h, строка 129 · prototype

```
UE_API void UWaterWavesAssetReference::RegisterOnUpdateWavesAssetData(UWaterWavesAsset * InWaterWavesAsset,bool bRegister)
```

[Разбор связанной реализации](symbols-0356.md#sym-355504)

<a id="sym-356599"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 29 · prototype

```
ENUM_CLASS_FLAGS(EWaterZoneRebuildFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-356600"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 32 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnWaterInfoTextureArrayCreated,const UTextureRenderTarget2DArray *,WaterInfoTextureArray)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWaterInfoTextureArrayCreated,const UTextureRenderTarget2DArray *,WaterInfoTextureArray). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-356601"></a>

## AWaterZone::GetWaterMeshComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 39 · function

```
UWaterMeshComponent * AWaterZone::GetWaterMeshComponent()
```

AST · строки 39–39

```
39 Возвращает WaterMesh
```

<a id="sym-356602"></a>

## AWaterZone::GetWaterMeshComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 40 · function

```
const UWaterMeshComponent * AWaterZone::GetWaterMeshComponent() const
```

AST · строки 40–40

```
40 Возвращает WaterMesh
```

<a id="sym-356603"></a>

## AWaterZone::MarkForRebuild

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 43 · prototype

```
UE_API void AWaterZone::MarkForRebuild(EWaterZoneRebuildFlags Flags,const FBox2D & RebuildRegion,const UObject * DebugRequestingObject=nullptr)
```

[Разбор связанной реализации](symbols-0356.md#sym-355524)

Комментарий исходника

```
Mark aspects of the water zone for rebuild based on the Flags parameter within a given region. Optionally the caller can pass in a UObject to identify who requested the update.
```

<a id="sym-356604"></a>

## AWaterZone::MarkForRebuild

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 45 · prototype

```
UE_API void AWaterZone::MarkForRebuild(EWaterZoneRebuildFlags Flags,const UObject * DebugRequestingObject=nullptr)
```

[Разбор связанной реализации](symbols-0356.md#sym-355525)

Комментарий исходника

```
Mark aspects of the water zone for rebuild based on the Flags parameter. Optionally the caller can pass in a UObject to identify who requested the update.
```

<a id="sym-356605"></a>

## AWaterZone::Update

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 47 · prototype

```
UE_API void AWaterZone::Update()
```

[Разбор связанной реализации](symbols-0356.md#sym-355530)

<a id="sym-356606"></a>

## AWaterZone::ForEachWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 50 · prototype

```
UE_API void AWaterZone::ForEachWaterBodyComponent(TFunctionRef<bool (UWaterBodyComponent *)> Predicate) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355526)

Комментарий исходника

```
Execute a predicate function on each valid water body within the water zone. Predicate should return false for early exit.
```

<a id="sym-356607"></a>

## AWaterZone::AddWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 52 · prototype

```
UE_API void AWaterZone::AddWaterBodyComponent(UWaterBodyComponent * WaterBodyComponent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355527)

<a id="sym-356608"></a>

## AWaterZone::RemoveWaterBodyComponent

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 53 · prototype

```
UE_API void AWaterZone::RemoveWaterBodyComponent(UWaterBodyComponent * WaterBodyComponent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355528)

<a id="sym-356609"></a>

## AWaterZone::GetZoneExtent

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 55 · prototype

```
UE_API FVector2D AWaterZone::GetZoneExtent() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355529)

<a id="sym-356610"></a>

## AWaterZone::SetZoneExtent

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 56 · prototype

```
UE_API void AWaterZone::SetZoneExtent(FVector2D NewExtents)
```

[Разбор связанной реализации](symbols-0356.md#sym-355510)

<a id="sym-356611"></a>

## AWaterZone::GetZoneBounds2D

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 58 · prototype

```
UE_API FBox2D AWaterZone::GetZoneBounds2D() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355511)

<a id="sym-356612"></a>

## AWaterZone::GetZoneBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 59 · prototype

```
UE_API FBox AWaterZone::GetZoneBounds() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355514)

<a id="sym-356613"></a>

## AWaterZone::GetAllDynamicWaterInfoBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 62 · prototype

```
UE_API void AWaterZone::GetAllDynamicWaterInfoBounds(TArray<FBox> & OutBounds) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355512)

Комментарий исходника

```
Retrieves all the per-view bounds for this water zone
```

<a id="sym-356614"></a>

## AWaterZone::GetAllDynamicWaterInfoCenters

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 64 · prototype

```
UE_API void AWaterZone::GetAllDynamicWaterInfoCenters(TArray<FVector> & OutCenters) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355513)

Комментарий исходника

```
Retrieves all the per-view centers for this water zone
```

<a id="sym-356615"></a>

## AWaterZone::SetRenderTargetResolution

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 66 · prototype

```
UE_API void AWaterZone::SetRenderTargetResolution(FIntPoint NewResolution)
```

[Разбор связанной реализации](symbols-0356.md#sym-355516)

<a id="sym-356616"></a>

## AWaterZone::GetRenderTargetResolution

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 67 · prototype

```
FIntPoint AWaterZone::GetRenderTargetResolution() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355515)

<a id="sym-356617"></a>

## AWaterZone::GetVelocityBlurRadius

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 69 · function

```
uint32 AWaterZone::GetVelocityBlurRadius() const
```

AST · строки 69–69

```
69 Возвращает VelocityBlurRadius
```

<a id="sym-356618"></a>

## AWaterZone::GetDynamicWaterInfoCenter

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 72 · prototype

```
UE_API bool AWaterZone::GetDynamicWaterInfoCenter(int32 PlayerIndex,FVector & OutCenter) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355555)

Комментарий исходника

```
Retrieves the dynamic water info center for a specific player index in OutCenter. Returns true if a valid zone location has been found.
```

<a id="sym-356619"></a>

## AWaterZone::GetDynamicWaterInfoBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 74 · prototype

```
UE_API bool AWaterZone::GetDynamicWaterInfoBounds(int32 PlayerIndex,FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355556)

Комментарий исходника

```
Retrieves the dynamic water info bounds for a specific player index in OutBounds. Returns true if a valid zone location has been found.
```

<a id="sym-356620"></a>

## AWaterZone::GetDynamicWaterInfoExtent

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 76 · prototype

```
UE_API FVector AWaterZone::GetDynamicWaterInfoExtent() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355554)

<a id="sym-356621"></a>

## AWaterZone::IsLocalOnlyTessellationEnabled

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 78 · function

```
bool AWaterZone::IsLocalOnlyTessellationEnabled() const
```

AST · строки 78–78

```
78 Возвращает bEnableLocalOnlyTessellation
```

<a id="sym-356622"></a>

## AWaterZone::BeginPlay

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 80 · prototype

```
UE_API void AWaterZone::BeginPlay()
```

[Разбор связанной реализации](symbols-0356.md#sym-355517)

<a id="sym-356623"></a>

## AWaterZone::EndPlay

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 81 · prototype

```
UE_API void AWaterZone::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0356.md#sym-355518)

<a id="sym-356624"></a>

## AWaterZone::PostLoadSubobjects

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 82 · prototype

```
UE_API void AWaterZone::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

[Разбор связанной реализации](symbols-0356.md#sym-355519)

<a id="sym-356625"></a>

## AWaterZone::PostLoad

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 83 · prototype

```
UE_API void AWaterZone::PostLoad()
```

[Разбор связанной реализации](symbols-0356.md#sym-355520)

<a id="sym-356626"></a>

## AWaterZone::PostRegisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 84 · prototype

```
UE_API void AWaterZone::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0356.md#sym-355521)

<a id="sym-356627"></a>

## AWaterZone::PostUnregisterAllComponents

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 85 · prototype

```
UE_API void AWaterZone::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0356.md#sym-355522)

<a id="sym-356628"></a>

## AWaterZone::DeclareConstructClasses

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 87 · prototype

```
UE_API void AWaterZone::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0356.md#sym-355523)

<a id="sym-356629"></a>

## AWaterZone::GetWaterHeightExtents

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 90 · function

```
FVector2f AWaterZone::GetWaterHeightExtents() const
```

AST · строки 90–90

```
90 Возвращает WaterHeightExtents
```

<a id="sym-356630"></a>

## AWaterZone::GetGroundZMin

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 91 · function

```
float AWaterZone::GetGroundZMin() const
```

AST · строки 91–91

```
91 Возвращает GroundZMin
```

<a id="sym-356631"></a>

## AWaterZone::GetOverlapPriority

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 93 · function

```
int32 AWaterZone::GetOverlapPriority() const
```

AST · строки 93–93

```
93 Возвращает OverlapPriority
```

<a id="sym-356632"></a>

## AWaterZone::GetWaterZoneIndex

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 96 · function

```
int32 AWaterZone::GetWaterZoneIndex() const
```

AST · строки 96–96

```
96 Возвращает WaterZoneIndex
```

<a id="sym-356633"></a>

## AWaterZone::GetOnWaterInfoTextureArrayCreated

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 104 · function

```
FOnWaterInfoTextureArrayCreated & AWaterZone::GetOnWaterInfoTextureArrayCreated()
```

Границы Ctags · строки 104–104

```
104 Возвращает OnWaterInfoTextureArrayCreated
```

<a id="sym-356634"></a>

## AWaterZone::CreateClassActorDesc

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 107 · prototype

```
UE_API TUniquePtr<class FWorldPartitionActorDesc> AWaterZone::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-0356.md#sym-355540)

<a id="sym-356635"></a>

## AWaterZone::GetStreamingBounds

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 108 · prototype

```
UE_API void AWaterZone::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355541)

<a id="sym-356636"></a>

## AWaterZone::SetFarMeshMaterial

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 112 · prototype

```
UE_API void AWaterZone::SetFarMeshMaterial(UMaterialInterface * InFarMaterial)
```

[Разбор связанной реализации](symbols-0356.md#sym-355545)

<a id="sym-356637"></a>

## AWaterZone::UpdateWaterInfoTexture

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 120 · prototype

```
UE_API bool AWaterZone::UpdateWaterInfoTexture()
```

[Разбор связанной реализации](symbols-0356.md#sym-355550)

Комментарий исходника

```
Enqueues a command on the Water Scene View Extension to re-render the water info on the next frame.
Returns false if the water info cannot be rendered this frame due to one of the dependencies not being ready yet (ie. a material under On-Demand-Shader-Compilation)
```

<a id="sym-356638"></a>

## AWaterZone::UpdateOverlappingWaterBodies

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 126 · prototype

```
UE_API bool AWaterZone::UpdateOverlappingWaterBodies()
```

[Разбор связанной реализации](symbols-0356.md#sym-355547)

Комментарий исходника

```
Updates the list of owned water bodies causing any overlapping water bodies which do no have an owning water zone to register themselves to this water zone.
Returns true if any any change to the list of owned water bodies occurred
```

<a id="sym-356639"></a>

## AWaterZone::OnExtentChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 128 · prototype

```
UE_API void AWaterZone::OnExtentChanged()
```

[Разбор связанной реализации](symbols-0356.md#sym-355546)

<a id="sym-356640"></a>

## AWaterZone::OnLevelAddedToWorld

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 131 · prototype

```
UE_API void AWaterZone::OnLevelAddedToWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0356.md#sym-355557)

Комментарий исходника

```
Delegates called when levels are added or removed from world.
```

<a id="sym-356641"></a>

## AWaterZone::OnLevelRemovedFromWorld

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 132 · prototype

```
UE_API void AWaterZone::OnLevelRemovedFromWorld(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0356.md#sym-355558)

<a id="sym-356642"></a>

## AWaterZone::OnLevelChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 133 · prototype

```
UE_API void AWaterZone::OnLevelChanged(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0356.md#sym-355561)

<a id="sym-356643"></a>

## AWaterZone::ContainsActorsAffectingWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 135 · prototype

```
UE_API bool AWaterZone::ContainsActorsAffectingWaterZone(ULevel * InLevel,const FBox & WaterZoneBounds) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355559)

<a id="sym-356644"></a>

## AWaterZone::IsAffectingWaterZone

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 143 · prototype

```
UE_API bool AWaterZone::IsAffectingWaterZone(const FBox & InWaterZoneBounds,const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0356.md#sym-355562)

Комментарий исходника

```
Returns true if the provided actor can affect waterzone resources.

@param	InWaterZoneBounds	The bounds of this waterzone.
@param	InActor		The Actor to check
@return true if the provided actor can affect waterzone resources.
```

<a id="sym-356645"></a>

## AWaterZone::OnActorSelectionChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 146 · prototype

```
UE_API void AWaterZone::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-0356.md#sym-355536)

<a id="sym-356646"></a>

## AWaterZone::ForceUpdateWaterInfoTexture

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 149 · prototype

```
UE_API void AWaterZone::ForceUpdateWaterInfoTexture()
```

[Разбор связанной реализации](symbols-0356.md#sym-355531)

<a id="sym-356647"></a>

## AWaterZone::PostEditMove

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 151 · prototype

```
UE_API void AWaterZone::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-0356.md#sym-355532)

<a id="sym-356648"></a>

## AWaterZone::PostEditUndo

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 152 · prototype

```
UE_API void AWaterZone::PostEditUndo()
```

[Разбор связанной реализации](symbols-0356.md#sym-355533)

<a id="sym-356649"></a>

## AWaterZone::PostEditImport

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 153 · prototype

```
UE_API void AWaterZone::PostEditImport()
```

[Разбор связанной реализации](symbols-0356.md#sym-355534)

<a id="sym-356650"></a>

## AWaterZone::PostEditChangeProperty

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 155 · prototype

```
UE_API void AWaterZone::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0356.md#sym-355535)

<a id="sym-356651"></a>

## AWaterZone::OnBoundsComponentModified

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 158 · prototype

```
UE_API void AWaterZone::OnBoundsComponentModified()
```

[Разбор связанной реализации](symbols-0356.md#sym-355549)

Комментарий исходника

```
Called when the Bounds component is modified. Updates the value of ZoneExtent to match the new bounds
```

<a id="sym-356652"></a>

## AWaterZone::OnLandscapeHeightmapStreamed

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 161 · prototype

```
UE_API void AWaterZone::OnLandscapeHeightmapStreamed(const struct FOnHeightmapStreamedContext & InContext)
```

[Разбор связанной реализации](symbols-0356.md#sym-355542)

Комментарий исходника

```
Called whenever a landscape component has its heightmap streamed
```

<a id="sym-356653"></a>

## AWaterZone::OnLandscapeComponentDataChanged

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 164 · prototype

```
UE_API void AWaterZone::OnLandscapeComponentDataChanged(ALandscapeProxy * InLandscape,const FLandscapeProxyComponentDataChangedParams & InChangeParams)
```

[Разбор связанной реализации](symbols-0356.md#sym-355543)

Комментарий исходника

```
Called whenever a landscape component has its heightmap updated
```

<a id="sym-356654"></a>

## DEFINE_ACTORDESC_TYPE

Plugins/Experimental/Water/Source/Runtime/Public/WaterZoneActor.h, строка 254 · prototype

```
DEFINE_ACTORDESC_TYPE(AWaterZone,FWaterZoneActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-356655"></a>

## BracketAngle

Plugins/Experimental/WaterAdvanced/Shaders/WaterAdvanced.ush, строка 11 · function

```
void BracketAngle(float2 Velocity,float BracketAngleDelta,out float2 VelocityDir0,out float2 VelocityDir1,out float BlendAlpha)
```

AST · строки 11–42

```
13 Если (BracketAngleDelta > 1e-5)
15   Объявляет — const float AngleDelta = BracketAngleDelta * PI / 180.0;
16   Объявляет — const float2x2 RotateByAngleDelta = float2x2(cos(AngleDelta), sin(AngleDelta), -sin(AngleDelta), cos(AngleDelta));
19   Объявляет — float Angle = atan2(Velocity.y, Velocity.x);
20   Записывает в Angle значение Angle < 0.0 ? Angle + 2.0 * PI : Angle
23   Объявляет — const float Fractional = fmod(Angle, AngleDelta);
24   Объявляет — const float Angle0 = Angle - Fractional;
27   Записывает в VelocityDir0 значение float2(cos(Angle0), sin(Angle0))
30   Записывает в VelocityDir1 значение mul(VelocityDir0, RotateByAngleDelta)
33   Записывает в BlendAlpha значение Fractional / AngleDelta
35 Иначе
38   Записывает в VelocityDir0 значение normalize(Velocity)
39   Записывает в VelocityDir1 значение VelocityDir0
40   Записывает в BlendAlpha значение 0.0
```

<a id="sym-356656"></a>

## BracketValue

Plugins/Experimental/WaterAdvanced/Shaders/WaterAdvanced.ush, строка 45 · function

```
void BracketValue(float Value,float BracketMagnitudeDelta,out float Value0,out float Value1,out float BlendAlpha)
```

AST · строки 45–61

```
47 Если (BracketMagnitudeDelta > 1e-5)
49   Объявляет — const float Fractional = fmod(Value, BracketMagnitudeDelta);
50   Записывает в Value0 значение Value - Fractional
51   Записывает в Value1 значение Value0 + BracketMagnitudeDelta
52   Записывает в BlendAlpha значение Fractional / BracketMagnitudeDelta
54 Иначе
57   Записывает в Value0 значение Value
58   Записывает в Value1 значение Value
59   Записывает в BlendAlpha значение 0.
```

<a id="sym-356657"></a>

## CalculateUV

Plugins/Experimental/WaterAdvanced/Shaders/WaterAdvanced.ush, строка 63 · function

```
float2 CalculateUV(float2 vAxis,float2 position,float Time,float Speed)
```

AST · строки 63–75

```
66 Объявляет — const float2 uAxis = float2(-vAxis.y, vAxis.x);
69 Объявляет — float2 uv = float2(dot(position, uAxis), dot(position, vAxis));
72 Обновляет uv.y операцией -= с Time * Speed
74 Возвращает uv
```

<a id="sym-356658"></a>

## ComputeMipLevel

Plugins/Experimental/WaterAdvanced/Shaders/WaterAdvanced.ush, строка 77 · function

```
float ComputeMipLevel(float2 uv,int2 sz)
```

AST · строки 77–87

```
79 Объявляет — const float2 dxval = ddx(uv) * sz;
80 Объявляет — const float2 dyval = ddy(uv) * sz;
82 Объявляет — const float DDXLengthSquared = dot(dxval, dxval);
83 Объявляет — const float DDYLengthSquared = dot(dyval, dyval);
84 Объявляет — const float MaxLengthSquared = max(DDXLengthSquared, DDYLengthSquared);
86 Возвращает 0.5f * log2(max(MaxLengthSquared, 1e-8f))
```

<a id="sym-356659"></a>

## Compute3Phases

Plugins/Experimental/WaterAdvanced/Shaders/WaterAdvanced.ush, строка 89 · function

```
void Compute3Phases(const float PulseLength,const float Time,out float lerp0,out float lerp1,out float lerp2,out float t0,out float t1,out float t2,out float3 CycleCount)
```

AST · строки 89–113

```
93 Объявляет — const float TimeScale = TWOPI / PulseLength;
95 Объявляет — const int NumPhases = 3;
97 Объявляет — const float lerp_t0 = TimeScale * Time + 0. * TWOPI / NumPhases;
98 Объявляет — const float lerp_t1 = TimeScale * Time + 1. * TWOPI / NumPhases;
99 Объявляет — const float lerp_t2 = TimeScale * Time + 2. * TWOPI / NumPhases;
101 Записывает в lerp0 значение (.5 - .5 * cos(lerp_t0)) / 1.5
102 Записывает в lerp1 значение (.5 - .5 * cos(lerp_t1)) / 1.5
103 Записывает в lerp2 значение (.5 - .5 * cos(lerp_t2)) / 1.5
105 Записывает в t0 значение (Time + PulseLength * 0. / NumPhases) % PulseLength
106 Записывает в t1 значение (Time + PulseLength * 1. / NumPhases) % PulseLength
107 Записывает в t2 значение (Time + PulseLength * 2. / NumPhases) % PulseLength
109 Записывает в CycleCount значение float3( floor((Time + PulseLength * 0. / NumPhases) / PulseLength), floor((Time + PulseLength * 1. / NumPhases) / PulseLength), floor((Time + PulseLength * 2. / NumPhases) / PulseLength))
```

<a id="sym-356660"></a>

## Compute2Phases

Plugins/Experimental/WaterAdvanced/Shaders/WaterAdvanced.ush, строка 115 · function

```
void Compute2Phases(const float PulseLength,const float Time,out float lerpV,out float t0,out float t1,out float2 CycleCount)
```

AST · строки 115–126

```
119 Объявляет — const float HalfPulseLength = .5 * PulseLength;
120 Записывает в t0 значение Time % PulseLength
121 Записывает в t1 значение (Time + HalfPulseLength) % PulseLength
123 Записывает в lerpV значение -abs(t1 * 2. / PulseLength - 1.) + 1.
125 Записывает в CycleCount значение float2(floor(Time / PulseLength), floor((Time + HalfPulseLength) / PulseLength))
```

<a id="sym-356661"></a>

## AdvectionInterpolation2

Plugins/Experimental/WaterAdvanced/Shaders/WaterAdvanced.ush, строка 128 · function

```
float4 AdvectionInterpolation2(float2 UV,float2 Velocity,float t0,float t1,float lerpV,float AdvectedTextureScale,float2 TexMipLevel,Texture2D<float4> Tex,SamplerState TexSampler,float2 CycleCount)
```

AST · строки 128–148

```
132 Объявляет — float OffsetRandX = PseudoRandom(float2(CycleCount.x, 0))*1024.;
133 Объявляет — float OffsetRandY = PseudoRandom(float2(CycleCount.y, 0))*1024.;
135 Объявляет — const float2 AdvectedUV0 = UV - Velocity * t0 + OffsetRandX;
136 Объявляет — const float2 AdvectedUV1 = UV - Velocity * t1 + OffsetRandY;
139 Объявляет — const float2 uv0 = AdvectedUV0 * AdvectedTextureScale;
140 Объявляет — const float2 uv1 = AdvectedUV1 * AdvectedTextureScale;
143 Объявляет — const float4 TextureSample0 = Tex.SampleLevel(TexSampler, uv0, TexMipLevel.x);
144 Объявляет — const float4 TextureSample1 = Tex.SampleLevel(TexSampler, uv1, TexMipLevel.y);
147 Возвращает lerp(TextureSample0, TextureSample1, lerpV)
```

<a id="sym-356662"></a>

## AdvectionInterpolation3

Plugins/Experimental/WaterAdvanced/Shaders/WaterAdvanced.ush, строка 150 · function

```
float4 AdvectionInterpolation3(float2 UV,float2 Velocity,float t0,float t1,float t2,float lerp0,float lerp1,float lerp2,float AdvectedTextureScale,float3 TexMipLevel,Texture2D<float4> Tex,SamplerState TexSampler,float3 CycleCount)
```

AST · строки 150–174

```
154 Объявляет — float OffsetRandX = PseudoRandom(float2(CycleCount.x, 0))*1024.;
155 Объявляет — float OffsetRandY = PseudoRandom(float2(CycleCount.y, 0))*1024.;
156 Объявляет — float OffsetRandZ = PseudoRandom(float2(CycleCount.z, 0))*1024.;
158 Объявляет — const float2 AdvectedUV0 = UV - Velocity * t0 + OffsetRandX;
159 Объявляет — const float2 AdvectedUV1 = UV - Velocity * t1 + OffsetRandY;
160 Объявляет — const float2 AdvectedUV2 = UV - Velocity * t2 + OffsetRandZ;
163 Объявляет — const float2 uv0 = AdvectedUV0 * AdvectedTextureScale;
164 Объявляет — const float2 uv1 = AdvectedUV1 * AdvectedTextureScale;
165 Объявляет — const float2 uv2 = AdvectedUV2 * AdvectedTextureScale;
168 Объявляет — const float4 TextureSample0 = Tex.SampleLevel(TexSampler, uv0, TexMipLevel.x);
169 Объявляет — const float4 TextureSample1 = Tex.SampleLevel(TexSampler, uv1, TexMipLevel.y);
170 Объявляет — const float4 TextureSample2 = Tex.SampleLevel(TexSampler, uv2, TexMipLevel.z);
173 Возвращает TextureSample0 * lerp0 + TextureSample1 * lerp1 + TextureSample2 * lerp2
```

<a id="sym-356663"></a>

## UBasicShallowWaterSubsystem::UBasicShallowWaterSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/BasicShallowWaterSubsystem.cpp, строка 7 · function

```
UBasicShallowWaterSubsystem::UBasicShallowWaterSubsystem()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-356664"></a>

## UBasicShallowWaterSubsystem::ShouldCreateSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/BasicShallowWaterSubsystem.cpp, строка 11 · function

```
bool UBasicShallowWaterSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 11–22

```
13 Объявляет — TObjectPtr<UShallowWaterSettings> TmpSettings = GetMutableDefault<UShallowWaterSettings>();
14 Если (TmpSettings && !TmpSettings->UseDefaultShallowWaterSubsystem)
16   Возвращает false
18 Иначе
20   Возвращает Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-356665"></a>

## UBasicShallowWaterSubsystem::IsShallowWaterAllowedToInitialize

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/BasicShallowWaterSubsystem.cpp, строка 24 · function

```
bool UBasicShallowWaterSubsystem::IsShallowWaterAllowedToInitialize() const
```

AST · строки 24–33

```
26 Объявляет — TObjectPtr<UShallowWaterSettings> TmpSettings = GetMutableDefault<UShallowWaterSettings>();
27 Если (TmpSettings)
29   Возвращает TmpSettings->UseDefaultShallowWaterSubsystem
32 Возвращает false
```

<a id="sym-356666"></a>

## UFFTOceanPatchSubsystem::UFFTOceanPatchSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/FFTOceanPatchSubsystem.cpp, строка 16 · function

```
UFFTOceanPatchSubsystem::UFFTOceanPatchSubsystem()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-356667"></a>

## UFFTOceanPatchSubsystem::ShouldCreateSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/FFTOceanPatchSubsystem.cpp, строка 20 · function

```
bool UFFTOceanPatchSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 20–37

```
22 Если (!FApp::CanEverRender() || IsRunningDedicatedServer())
24   Возвращает false
28 Если (UWorld* World = Cast<UWorld>(Outer))
30   Если (World->IsNetMode(NM_DedicatedServer))
32     Возвращает false
36 Возвращает Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-356668"></a>

## UFFTOceanPatchSubsystem::PostInitialize

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/FFTOceanPatchSubsystem.cpp, строка 39 · function

```
void UFFTOceanPatchSubsystem::PostInitialize()
```

AST · строки 39–84

```
41 Вызывает Super::PostInitialize()
43 Записывает в Settings значение GetMutableDefault<UShallowWaterSettings>()
45 Если (!Settings)
47   Вызывает ensureMsgf(false, TEXT("UShallowWaterSubsystem::PostInitialize() - UShallowWaterSettings is not valid"))
48   Завершает вызов без значения
51 Объявляет — TArray<FSoftObjectPath> ObjectsToLoad;
52 Вызывает ObjectsToLoad.Add(Settings->DefaultOceanPatchNiagaraSystem.ToSoftObjectPath())
55 Если (FPlatformProperties::RequiresCookedData())
57   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
59   Цикл — for (auto It=ObjectsToLoad.CreateIterator(); It; ++It)
61     Объявляет — FAssetData AssetData;
62     Если (AssetRegistry.TryGetAssetByObjectPath(*It, AssetData) != UE::AssetRegistry::EExists::Exists)
64       Вызывает It.RemoveCurrentSwap()
69 Если (ObjectsToLoad.Num() > 0)
71   Вызывает UAssetManager::GetStreamableManager().RequestAsyncLoad( ObjectsToLoad, FStreamableDelegate::CreateWeakLambda(this, [this]() { // continue with initialization } ) )
82 Записывает в FFTOceanSystem значение nullptr
83 Записывает в OceanNormalRT значение nullptr
```

<a id="sym-356669"></a>

## UFFTOceanPatchSubsystem::PostInitialize::__anon9617dda30102

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/FFTOceanPatchSubsystem.cpp, строка 75 · function

```
UFFTOceanPatchSubsystem::PostInitialize::__anon9617dda30102()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this]
75 Пустое тело функции.
```

<a id="sym-356670"></a>

## UFFTOceanPatchSubsystem::GetStatId

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/FFTOceanPatchSubsystem.cpp, строка 86 · function

```
TStatId UFFTOceanPatchSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UFFTOceanPatchSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UFFTOceanPatchSubsystem, STATGROUP_Tickables)
```

<a id="sym-356671"></a>

## UFFTOceanPatchSubsystem::GetOceanNormalRT

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/FFTOceanPatchSubsystem.cpp, строка 91 · function

```
TObjectPtr<UTextureRenderTarget2D> UFFTOceanPatchSubsystem::GetOceanNormalRT(UWorld * World)
```

AST · строки 91–138

```
93 Если (FFTOceanSystem == nullptr)
95   Записывает в Settings значение GetMutableDefault<UShallowWaterSettings>()
96   Объявляет — UNiagaraSystem *NiagaraOceanSimulation = Settings->DefaultOceanPatchNiagaraSystem.Get();
98   Если (NiagaraOceanSimulation == nullptr)
100     Вызывает UE_LOGF(LogShallowWater, Warning, "UFFTOceanPatchSubsystem::GetOceanNormalRT - Ocean simulation system not loaded")
101     Возвращает nullptr
104   Записывает в FFTOceanSystem значение UNiagaraFunctionLibrary::SpawnSystemAtLocation(World, NiagaraOceanSimulation, FVector(0,0,0), FRotator::ZeroRotator, FVector::OneVector, false, false, ENCPoolMethod::None, false)
109   Если (FFTOceanSystem == nullptr)
111     Вызывает UE_LOGF(LogShallowWater, Warning, "UFFTOceanPatchSubsystem::GetOceanNormalRT - Cannot spawn fft ocean system")
112     Возвращает nullptr
115   Если (World && World->bIsWorldInitialized)
117     Если (!FFTOceanSystem->IsRegistered())
119       Вызывает FFTOceanSystem->RegisterComponentWithWorld(World)
122   Иначе
124     Вызывает UE_LOGF(LogShallowWater, Warning, "UFFTOceanPatchSubsystem::GetOceanNormalRT - World not initialized")
125     Возвращает nullptr
128   Вызывает FFTOceanSystem->SetVisibleFlag(true)
129   Вызывает FFTOceanSystem->SetAsset(NiagaraOceanSimulation)
131   Записывает в OceanNormalRT значение NewObject<UTextureRenderTarget2D>(this, NAME_None, RF_Transient)
132   Вызывает OceanNormalRT->InitAutoFormat(1, 1)
133   Вызывает FFTOceanSystem->SetVariableTextureRenderTarget(FName("OceanNormalRT"), OceanNormalRT)
134   Вызывает FFTOceanSystem->Activate()
137 Возвращает OceanNormalRT
```

<a id="sym-356672"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterCommon.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogShallowWater)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-356673"></a>

## UShallowWaterRiverComponent::UShallowWaterRiverComponent

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 48 · function

```
UShallowWaterRiverComponent::UShallowWaterRiverComponent(const FObjectInitializer & Initializer)
```

AST · строки 48–80

```
49 Инициализирует — : Super(Initializer)
51 Записывает в PrimaryComponentTick.bCanEverTick значение true
53 Ветка препроцессора — #if WITH_EDITORONLY_DATA
54   Записывает в bTickInEditor значение true
57 Записывает в bIsInitialized значение false
58 Записывает в bTickInitialize значение false
59 Записывает в bRenderStateTickInitialize значение false
61 Записывает в ResolutionMaxAxis значение 512
62 Записывает в SourceSize значение 1000
68 Если (IsInGameThread() && GetWorld())
70   Цикл — for (TActorIterator<ALandscape> It(GetWorld(), ALandscape::StaticClass()); It; ++It)
72     Вызывает BottomContourLandscapeActors.Add(*It)
75   Цикл — for (TActorIterator<ALandscapeStreamingProxy> It(GetWorld(), ALandscapeStreamingProxy::StaticClass()); It; ++It)
77     Вызывает BottomContourLandscapeActors.Add(*It)
```

<a id="sym-356674"></a>

## UShallowWaterRiverComponent::GetSharedFFTOceanPatchNormalRTFromSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 82 · function

```
TObjectPtr<UTextureRenderTarget2D> UShallowWaterRiverComponent::GetSharedFFTOceanPatchNormalRTFromSubsystem(UWorld * World)
```

AST · строки 82–103

```
84 Если (World != nullptr)
86   Объявляет — UFFTOceanPatchSubsystem *OceanPatchSubsystem = World->GetSubsystem<UFFTOceanPatchSubsystem>();
88   Если (OceanPatchSubsystem != nullptr)
90     Возвращает OceanPatchSubsystem->GetOceanNormalRT(World)
92   Иначе
94     Вызывает UE_LOGF(LogShallowWater, Warning, "No valid FFT ocean patch subsystem.")
97 Иначе
99   Вызывает UE_LOGF(LogShallowWater, Warning, "No valid World.")
102 Возвращает nullptr
```

<a id="sym-356675"></a>

## UShallowWaterRiverComponent::InitializeCaptureDI

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 105 · function

```
FBoxSphereBounds UShallowWaterRiverComponent::InitializeCaptureDI(const FName & DIName,TArray<AActor * > RawActorPtrArray)
```

AST · строки 105–138

```
107 Вызывает UNiagaraFunctionLibrary::SetSceneCapture2DDataInterfaceManagedMode(RiverSimSystem, DIName, ESceneCaptureSource::SCS_SceneDepth, FIntPoint(ResolutionMaxAxis, ResolutionMaxAxis), ETextureRenderTargetFormat::RTF_R32f, ECameraProjectionMode::Orthographic, 90.0f, FMath::Max(WorldGridSize.X, WorldGridSize.Y), true, false, RawActorPtrArray, SceneCaptureLODDistanceFactor)
120 Объявляет — FBoxSphereBounds::Builder BottomContourCombinedWorldBoundsBuilder;
121 Перебор — for (AActor *BottomContourActor : RawActorPtrArray)
123   Если (BottomContourActor != nullptr)
126     Объявляет — FBoxSphereBounds WorldBounds;
127     Вызывает BottomContourActor->GetActorBounds(false, WorldBounds.Origin, WorldBounds.BoxExtent)
129     Обновляет BottomContourCombinedWorldBoundsBuilder операцией += с WorldBounds
131   Иначе
133     Вызывает UE_LOGF(LogShallowWater, Verbose, "UShallowWaterRiverComponent::Rebuild() - skipping null bottom contour boundary actor found")
134     Переходит к следующей итерации — continue;
137 Возвращает FBoxSphereBounds(BottomContourCombinedWorldBoundsBuilder)
```

<a id="sym-356676"></a>

## UShallowWaterRiverComponent::ConvertToVirtualTextures

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 140 · function

```
void UShallowWaterRiverComponent::ConvertToVirtualTextures()
```

AST · строки 140–203

```
142 Ветка препроцессора — #if WITH_EDITOR
143   Объявляет — bool HasChanged = false;
145   Записывает в bUseVirtualTextures значение true
147   Если (BakedWaterSurfaceTexture != NULL && !BakedWaterSurfaceTexture->VirtualTextureStreaming && bUseVirtualTextures)
149     Записывает в SimRes значение FVector2D(BakedWaterSurfaceTexture->Source.GetSizeX(), BakedWaterSurfaceTexture->Source.GetSizeY())
150     Вызывает RiverSimSystem->SetVariableVec2(FName("SimRes"), SimRes)
152     Вызывает InitializeVirtualTexture(BakedWaterSurfaceTexture)
153     Вызывает UE_LOGF(LogShallowWater, Warning, "Baked water surface texture was not virtual- converting.  Recommended resave.")
155     Записывает в HasChanged значение true
157   Иначе
157     Если (BakedWaterSurfaceTexture != NULL && BakedWaterSurfaceTexture->VirtualTextureStreaming && BakedWaterSurfaceTexture->PowerOfTwoMode != ETexturePowerOfTwoSetting::StretchToPowerOfTwo && bUseVirtualTextures)
160       Вызывает InitializeVirtualTexture(BakedWaterSurfaceTexture)
161       Вызывает UE_LOGF(LogShallowWater, Warning, "Baked water surface texture wrong power of two mode - converting.  Recommended resave.")
163       Записывает в HasChanged значение true
166   Если (BakedWaterSurfaceNormalTexture != NULL && !BakedWaterSurfaceNormalTexture->VirtualTextureStreaming && bUseVirtualTextures)
168     Вызывает InitializeVirtualTexture(BakedWaterSurfaceNormalTexture)
169     Вызывает UE_LOGF(LogShallowWater, Warning, "Baked water surface normal texture was not virtual- converting.  Recommended resave.")
171     Записывает в HasChanged значение true
173   Иначе
173     Если (BakedWaterSurfaceNormalTexture != NULL && BakedWaterSurfaceNormalTexture->VirtualTextureStreaming && BakedWaterSurfaceNormalTexture->PowerOfTwoMode != ETexturePowerOfTwoSetting::StretchToPowerOfTwo && bUseVirtualTextures)
176       Вызывает InitializeVirtualTexture(BakedWaterSurfaceNormalTexture)
177       Вызывает UE_LOGF(LogShallowWater, Warning, "Baked water surface normal texture wrong power of two mode - converting.  Recommended resave.")
179       Записывает в HasChanged значение true
182   Если (BakedFoamTexture != NULL && !BakedFoamTexture->VirtualTextureStreaming && bUseVirtualTextures)
184     Вызывает InitializeVirtualTexture(BakedFoamTexture)
185     Вызывает UE_LOGF(LogShallowWater, Warning, "Baked foam texture was not virtual- converting.  Recommended resave.")
187     Записывает в HasChanged значение true
189   Иначе
189     Если (BakedFoamTexture != NULL && BakedFoamTexture->VirtualTextureStreaming && BakedFoamTexture->PowerOfTwoMode != ETexturePowerOfTwoSetting::StretchToPowerOfTwo && bUseVirtualTextures)
192       Вызывает InitializeVirtualTexture(BakedFoamTexture)
193       Вызывает UE_LOGF(LogShallowWater, Warning, "Baked water surface foam texture wrong power of two mode - converting.  Recommended resave.")
195       Записывает в HasChanged значение true
198   Если (HasChanged)
200     Вызывает PostEditChange()
```

<a id="sym-356677"></a>

## UShallowWaterRiverComponent::PostLoad

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 205 · function

```
void UShallowWaterRiverComponent::PostLoad()
```

AST · строки 205–229

```
207 Вызывает Super::PostLoad()
211 Вызывает ConvertToVirtualTextures()
213 Если (RenderState == EShallowWaterRenderState::LiveSim || RiverSimSystem == nullptr)
215   Ветка препроцессора — #if WITH_EDITOR
216     Записывает в bIsInitialized значение false
217     Записывает в bTickInitialize значение false
219     Вызывает Rebuild()
222 Иначе
224   Вызывает RiverSimSystem->ReinitializeSystem()
225   Вызывает RiverSimSystem->Activate()
228 Записывает в bRenderStateTickInitialize значение false
```

<a id="sym-356678"></a>

## UShallowWaterRiverComponent::TickComponent

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 231 · function

```
void UShallowWaterRiverComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 231–275

```
234 Если (!FApp::CanEverRender() || IsRunningDedicatedServer())
236   Завершает вызов без значения
238 Иначе
238   Если (UWorld* World = GetWorld())
240     Если (World->IsNetMode(NM_DedicatedServer))
242       Завершает вызов без значения
246 Ветка препроцессора — #if WITH_EDITOR
248   Если (!bTickInitialize && (RiverSimSystem == nullptr || (RenderState == EShallowWaterRenderState::LiveSim && !bIsInitialized)))
250     Записывает в bTickInitialize значение true
251     Вызывает Rebuild()
253   Иначе
253     Если (bIsInitialized)
255       Если (RiverSimSystem)
257         Вызывает RiverSimSystem->Activate()
259       Иначе
261         Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::TickComponent() - null Niagara sim when trying to activate. Please reset.")
264     Иначе
271 Если (!bRenderStateTickInitialize)
273   Вызывает UpdateRenderState()
```

<a id="sym-356679"></a>

## UShallowWaterRiverComponent::BeginPlay

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 277 · function

```
void UShallowWaterRiverComponent::BeginPlay()
```

AST · строки 277–293

```
279 Вызывает Super::BeginPlay()
281 Записывает в bRenderStateTickInitialize значение false
283 Вызывает UpdateRenderState()
286 Объявляет — bool bReadBakedSim = RenderState == EShallowWaterRenderState::BakedSim || RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim || RenderState == EShallowWaterRenderState::WaterComponent;
287 Если (RiverSimSystem != nullptr && bReadBakedSim)
289   Вызывает RiverSimSystem->SetVariableBool(FName("ReadCachedSim"), bReadBakedSim)
290   Вызывает RiverSimSystem->ReinitializeSystem()
291   Вызывает RiverSimSystem->Activate()
```

<a id="sym-356680"></a>

## UShallowWaterRiverComponent::OnUnregister

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 295 · function

```
void UShallowWaterRiverComponent::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает Super::OnUnregister()
```

<a id="sym-356681"></a>

## UShallowWaterRiverComponent::PostEditChangeProperty

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 302 · function

```
void UShallowWaterRiverComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 302–330

```
304 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
306 Объявляет — FName PropertyName;
307 Если (PropertyChangedEvent.Property)
309   Записывает в PropertyName значение PropertyChangedEvent.Property->GetFName()
313 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UShallowWaterRiverComponent, RenderState) && RiverSimSystem != nullptr && RiverSimSystem->IsActive())
315   Объявляет — bool bReadBakedSim = RenderState == EShallowWaterRenderState::BakedSim || RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim || RenderState == EShallowWaterRenderState::WaterComponent;
316   Вызывает RiverSimSystem->SetVariableBool(FName("ReadCachedSim"), bReadBakedSim)
318 Иначе
320   Записывает в bIsInitialized значение false
321   Записывает в bTickInitialize значение false
324 Записывает в bRenderStateTickInitialize значение false
326 Вызывает Rebuild()
327 Вызывает UpdateRenderState()
328 Вызывает ReregisterComponent()
```

<a id="sym-356682"></a>

## UShallowWaterRiverComponent::Rebuild

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 332 · function

```
void UShallowWaterRiverComponent::Rebuild()
```

AST · строки 332–773

```
334 Записывает в bIsInitialized значение false
335 Записывает в bTickInitialize значение false
337 Если (NiagaraRiverSimulation == nullptr)
339   Записывает в NiagaraRiverSimulation значение LoadObject<UNiagaraSystem>(nullptr, TEXT("/WaterAdvanced/Niagara/Systems/Grid2D_SW_River.Grid2D_SW_River"))
342 Если (OceanPatchSystem == nullptr)
344   Записывает в OceanPatchSystem значение LoadObject<UNiagaraSystem>(nullptr, TEXT("/WaterAdvanced/Niagara/Systems/Grid2D_OceanPatch.Grid2D_OceanPatch"))
347 Если (RiverSimSystem != nullptr)
349   Вызывает RiverSimSystem->SetActive(false)
350   Вызывает RiverSimSystem->DestroyComponent()
351   Записывает в RiverSimSystem значение nullptr
354 Если (ResolutionMaxAxis <= 0)
356   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - resolution must be greater than 0")
357   Завершает вызов без значения
360 Если (NumSteps <= 0)
362   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - num steps must be greater than 0")
363   Завершает вызов без значения
366 Если (SimSpeed <= 1e-8)
368   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - speed must be greater than zero")
369   Завершает вызов без значения
372 Если (NiagaraRiverSimulation == nullptr)
374   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - null Niagara system asset")
375   Завершает вызов без значения
378 Вызывает AllWaterBodies.Empty()
381 Если (SourceRiverWaterBodies.Num() != 0)
383   Перебор — for (TSoftObjectPtr<AWaterBody > CurrWaterBody : SourceRiverWaterBodies)
385     Если (CurrWaterBody)
387       Вызывает AllWaterBodies.Add(CurrWaterBody)
389     Иначе
391       Вызывает UE_LOGF(LogShallowWater, Verbose, "UShallowWaterRiverComponent::Rebuild() - skipping null water body actor found")
392       Переходит к следующей итерации — continue;
396 Иначе
398   Вызывает UE_LOGF(LogShallowWater, Verbose, "UShallowWaterRiverComponent::Rebuild() - No source water bodies specified")
399   Завершает вызов без значения
402 Если (AllWaterBodies.Num() == 0)
404   Вызывает UE_LOGF(LogShallowWater, Verbose, "UShallowWaterRiverComponent::Rebuild() - No valid source water bodies specified")
405   Завершает вызов без значения
408 Объявляет — bool HasValidSinks = false;
409 Перебор — for (TSoftObjectPtr<AWaterBody> CurrWaterBody : SinkRiverWaterBodies)
411   Если (CurrWaterBody != nullptr)
413     Записывает в HasValidSinks значение true
414     Вызывает AllWaterBodies.Add(CurrWaterBody)
416   Иначе
418     Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - skipping null sink water body actor found")
419     Переходит к следующей итерации — continue;
424 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
425   Вызывает FlushPersistentDebugLines(GetWorld())
428 Если (!HasValidSinks)
430   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - no valid sinks, using the first source as a sink")
431   Вызывает SinkRiverWaterBodies.Add(*AllWaterBodies.CreateConstIterator())
435 Объявляет — FBoxSphereBounds::Builder CombinedWorldBoundsBuilder;
436 Перебор — for (TSoftObjectPtr<AWaterBody > CurrWaterBody : AllWaterBodies)
438   Объявляет — TObjectPtr<UWaterBodyComponent> CurrWaterBodyComponent = CurrWaterBody->GetWaterBodyComponent();
440   Если (CurrWaterBodyComponent != nullptr)
443     Объявляет — FBoxSphereBounds WorldBounds;
444     Вызывает CurrWaterBody->GetActorBounds(true, WorldBounds.Origin, WorldBounds.BoxExtent)
446     Обновляет CombinedWorldBoundsBuilder операцией += с WorldBounds
449 Объявляет — FBoxSphereBounds CombinedBounds(CombinedWorldBoundsBuilder);
451 Если (CombinedBounds.BoxExtent.Length() < SMALL_NUMBER)
453   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - river bodies have zero bounds")
454   Завершает вызов без значения
457 Записывает в SystemPos значение CombinedBounds.Origin - FVector(0, 0, CombinedBounds.BoxExtent.Z)
458 Записывает в WorldGridSize значение 2.0f * FVector2D(CombinedBounds.BoxExtent.X, CombinedBounds.BoxExtent.Y)
460 Если (WorldGridSize.X < SMALL_NUMBER || WorldGridSize.Y < SMALL_NUMBER)
462   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - Simulation grid has (0,0) size.")
463   Завершает вызов без значения
466 Записывает в RiverSimSystem значение NewObject<UNiagaraComponent>(this, NAME_None, RF_Public)
467 Записывает в RiverSimSystem->bUseAttachParentBound значение false
468 Вызывает RiverSimSystem->SetWorldLocation(SystemPos)
470 Объявляет — bool bReadBakedSim = RenderState == EShallowWaterRenderState::BakedSim || RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim || RenderState == EShallowWaterRenderState::WaterComponent;
472 Если (GetWorld() && GetWorld()->bIsWorldInitialized)
474   Если (!RiverSimSystem->IsRegistered())
476     Вызывает RiverSimSystem->RegisterComponentWithWorld(GetWorld())
479   Вызывает RiverSimSystem->SetVisibleFlag(true)
480   Вызывает RiverSimSystem->SetAsset(NiagaraRiverSimulation)
483   Если (!bReadBakedSim && bUseCapture)
486     Объявляет — TArray<AActor*> LandscapeBottomContourActorsRawPtr;
487     Вызывает LandscapeBottomContourActorsRawPtr.Add(nullptr)
488     Перебор — for (TSoftObjectPtr<AActor> CurrLandscapeActor : BottomContourLandscapeActors)
491       Если (!Cast<ALandscape>(CurrLandscapeActor.Get()) && !Cast<ALandscapeStreamingProxy>(CurrLandscapeActor.Get()))
493         Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - Landscape bottom contour actors can only be ALandscape actors or ALandscapeStreamingProxy actors")
494         Переходит к следующей итерации — continue;
497       Вызывает LandscapeBottomContourActorsRawPtr.Add(CurrLandscapeActor.Get())
499     Объявляет — FBoxSphereBounds LandscapeBottomContourBounds = InitializeCaptureDI("User.LandscapeBottomCapture", LandscapeBottomContourActorsRawPtr);
502     Объявляет — TArray<AActor*> BottomContourActorsRawPtr;
503     Вызывает BottomContourActorsRawPtr.Add(nullptr)
504     Вызывает AddActorsToRawArray(BottomContourActors, BottomContourActorsRawPtr)
505     Вызывает AddTaggedActorsToArray(BottomContourTags, BottomContourActorsRawPtr)
506     Объявляет — FBoxSphereBounds CombinedBottomContourBounds = InitializeCaptureDI("User.BottomCapture", BottomContourActorsRawPtr);
507     Объявляет — FBoxSphereBounds CombinedBottomContourBoundsUnder = InitializeCaptureDI("User.BottomCaptureUnder", BottomContourActorsRawPtr);
510     Объявляет — TArray<AActor*> DilatedBottomContourActorsRawPtr;
511     Вызывает DilatedBottomContourActorsRawPtr.Add(nullptr)
512     Вызывает AddActorsToRawArray(DilatedBottomContourActors, DilatedBottomContourActorsRawPtr)
513     Вызывает AddTaggedActorsToArray(DilatedBottomContourTags, DilatedBottomContourActorsRawPtr)
515     Объявляет — FBoxSphereBounds DilatedCombinedBottomContourBounds = InitializeCaptureDI("User.DilatedBottomCapture", DilatedBottomContourActorsRawPtr);
516     Объявляет — FBoxSphereBounds DilatedCombinedBottomContourBoundsUnder = InitializeCaptureDI("User.DilatedBottomCaptureUnder", DilatedBottomContourActorsRawPtr);
519     Вызывает RiverSimSystem->ReinitializeSystem()
521     Вызывает RiverSimSystem->SetVariableFloat(FName("LandscapeCaptureOffset"), LandscapeBottomContourBounds.Origin.Z + LandscapeBottomContourBounds.BoxExtent.Z + BottomContourCaptureOffset)
523     Вызывает RiverSimSystem->SetVariableFloat(FName("CaptureOffset"), CombinedBottomContourBounds.Origin.Z + CombinedBottomContourBounds.BoxExtent.Z + BottomContourCaptureOffset)
524     Вызывает RiverSimSystem->SetVariableFloat(FName("DilatedCaptureOffset"), DilatedCombinedBottomContourBounds.Origin.Z + DilatedCombinedBottomContourBounds.BoxExtent.Z + BottomContourCaptureOffset)
526     Вызывает RiverSimSystem->SetVariableFloat(FName("CaptureOffsetUnder"), CombinedBottomContourBounds.Origin.Z - CombinedBottomContourBounds.BoxExtent.Z - BottomContourCaptureOffset)
527     Вызывает RiverSimSystem->SetVariableFloat(FName("DilatedCaptureOffsetUnder"), DilatedCombinedBottomContourBounds.Origin.Z - DilatedCombinedBottomContourBounds.BoxExtent.Z - BottomContourCaptureOffset)
529   Иначе
531     Вызывает RiverSimSystem->ReinitializeSystem()
534 Иначе
536   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - World not initialized")
537   Завершает вызов без значения
541 Если (RiverSimSystem == nullptr)
543   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - Cannot spawn river system")
544   Завершает вызов без значения
548 Перебор — for (TSoftObjectPtr<AWaterBody > CurrWaterBody : AllWaterBodies)
550   Если (AWaterZone* WaterZone = CurrWaterBody->GetWaterBodyComponent()->GetWaterZone())
552     Объявляет — const TObjectPtr<UTextureRenderTarget2DArray> NewWaterInfoTexture = WaterZone->WaterInfoTextureArray;
553     Если (NewWaterInfoTexture == nullptr)
555       Вызывает WaterZone->GetOnWaterInfoTextureArrayCreated().RemoveDynamic(this, &UShallowWaterRiverComponent::OnWaterInfoTextureArrayCreated)
556       Вызывает WaterZone->GetOnWaterInfoTextureArrayCreated().AddDynamic(this, &UShallowWaterRiverComponent::OnWaterInfoTextureArrayCreated)
558     Иначе
560       Вызывает OnWaterInfoTextureArrayCreated(NewWaterInfoTexture)
563     Объявляет — const int32 PlayerIndex = 0;
564     Объявляет — FVector ZoneLocation;
565     Вызывает WaterZone->GetDynamicWaterInfoCenter(PlayerIndex, ZoneLocation)
566     Объявляет — const FVector2D ZoneExtent = FVector2D(WaterZone->GetDynamicWaterInfoExtent());
567     Объявляет — const FVector2D WaterHeightExtents = FVector2D(WaterZone->GetWaterHeightExtents());
568     Объявляет — const float GroundZMin = WaterZone->GetGroundZMin();
570     Вызывает RiverSimSystem->SetVariableVec2(FName("WaterZoneLocation"), FVector2D(ZoneLocation))
571     Вызывает RiverSimSystem->SetVariableVec2(FName("WaterZoneExtent"), ZoneExtent)
572     Вызывает RiverSimSystem->SetVariableInt(FName("WaterZoneIdx"), WaterZone->GetWaterZoneIndex())
574     Выходит из ближайшего цикла или switch — break;
578 Вызывает RiverSimSystem->Activate()
580 Вызывает RiverSimSystem->SetVariableVec2(FName("WorldGridSize"), WorldGridSize)
581 Вызывает RiverSimSystem->SetVariableInt(FName("ResolutionMaxAxis"), ResolutionMaxAxis)
584 Объявляет — double CellSize = FMath::Max(WorldGridSize.X, WorldGridSize.Y) / ResolutionMaxAxis;
586 Записывает в SimRes значение FVector2D(ResolutionMaxAxis, FMath::FloorToInt(ResolutionMaxAxis * WorldGridSize.Y / WorldGridSize.X))
588 Если (WorldGridSize.Y > WorldGridSize.X)
590   Записывает в SimRes значение FVector2D(FMath::FloorToInt(ResolutionMaxAxis * WorldGridSize.X / WorldGridSize.Y), ResolutionMaxAxis)
593 Если (WorldGridSize.X > WorldGridSize.Y && FMath::Abs(CellSize * SimRes.Y - WorldGridSize.Y) > SMALL_NUMBER)
595   Операция — SimRes.Y++
598 Если (WorldGridSize.X < WorldGridSize.Y && FMath::Abs(CellSize * SimRes.X - WorldGridSize.X) > SMALL_NUMBER)
600   Операция — SimRes.X++
603 Вызывает RiverSimSystem->SetVariableVec2(FName("SimRes"), SimRes)
606 Объявляет — float Overshoot = 1000.f;
607 Объявляет — float FinalSourceHeight = 2. * CombinedBounds.BoxExtent.Z + Overshoot;
610 Объявляет — TArray<FVector> SourcePosArray;
611 Объявляет — TArray<FVector3f> FullSourceSizeArray;
612 Объявляет — TArray<float> FullSourceAngleArray;
613 Перебор — for (TSoftObjectPtr<AWaterBody> CurrWaterBody : SourceRiverWaterBodies)
615   Объявляет — FVector CurrSourcePos;
616   Объявляет — float CurrSourceWidth;
617   Объявляет — float CurrSourceDepth;
618   Объявляет — FVector CurrSourceDir;
619   Если (!QueryWaterAtSplinePoint(CurrWaterBody, 0, CurrSourcePos, CurrSourceDir, CurrSourceWidth, CurrSourceDepth))
621     Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - water source query failed")
622     Переходит к следующей итерации — continue;
625   Объявляет — FVector FullSourcePos = CurrSourcePos - FVector(0, 0, .5 * FinalSourceHeight) + FVector(CurrSourceDir.X, CurrSourceDir.Y, 0) * .5 * SourceSize;
626   Объявляет — FVector FullSourceSize = FVector(CurrSourceWidth, SourceSize, FinalSourceHeight);
628   Записывает в CurrSourceDir значение FVector(CurrSourceDir.X, CurrSourceDir.Y, 0)
629   Вызывает CurrSourceDir.Normalize()
631   Объявляет — FVector BaseVector = {0,1,0};
632   Объявляет — double FullSourceAngle = FMath::Acos(FVector::DotProduct(BaseVector, CurrSourceDir));
634   Объявляет — FVector AxisToUse = FVector::CrossProduct(BaseVector, CurrSourceDir);
635   Вызывает AxisToUse.Normalize()
637   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
638     Если (bShallowWaterRiverDebugVisualize)
640       Объявляет — FQuat TmpQ = FQuat::MakeFromRotationVector(AxisToUse * FullSourceAngle);
641       Вызывает DrawDebugBox(GetWorld() , (FVector) FullSourcePos, .5 * FullSourceSize, TmpQ, FColor::Green, true)
646   Если (AxisToUse.Z < 0)
648     Обновляет FullSourceAngle операцией *= с -1
652   Вызывает SourcePosArray.Add(FullSourcePos)
653   Вызывает FullSourceSizeArray.Add(FVector3f(FullSourceSize))
654   Вызывает FullSourceAngleArray.Add(FullSourceAngle)
656 Вызывает UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayPosition(RiverSimSystem, "User.SourcePosArray",SourcePosArray)
657 Вызывает UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector(RiverSimSystem, "User.SourceSizeArray", FullSourceSizeArray)
658 Вызывает UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayFloat(RiverSimSystem, "User.SourceAngleArray", FullSourceAngleArray)
661 Объявляет — TArray<FVector> SinkPosArray;
662 Объявляет — TArray<FVector3f> FullSinkSizeArray;
663 Объявляет — TArray<float> FullSinkAngleArray;
665 Перебор — for (TSoftObjectPtr<AWaterBody> CurrWaterBody : SinkRiverWaterBodies)
667   Объявляет — FVector SinkPos(0, 0, 0);
668   Объявляет — float SinkWidth = 1;
669   Объявляет — float SinkDepth = 1;
670   Объявляет — FVector SinkDir(1, 0, 0);
671   Если (!QueryWaterAtSplinePoint(CurrWaterBody, -1, SinkPos, SinkDir, SinkWidth, SinkDepth))
673     Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - water sink query failed")
674     Переходит к следующей итерации — continue;
678   Объявляет — float SinkBoxHeight = 100000;
679   Объявляет — FVector FullSinkSize = FVector(SinkWidth, SourceSize, SinkBoxHeight);
681   Записывает в SinkDir значение FVector(SinkDir.X, SinkDir.Y, 0)
682   Вызывает SinkDir.Normalize()
684   Объявляет — FVector BaseVector = {0,1,0};
685   Объявляет — double FullSinkAngle = FMath::Acos(FVector::DotProduct(BaseVector, SinkDir));
687   Объявляет — FVector AxisToUse = FVector::CrossProduct(BaseVector, SinkDir);
688   Вызывает AxisToUse.Normalize()
690   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
691     Если (bShallowWaterRiverDebugVisualize)
693       Объявляет — FQuat TmpQ = FQuat::MakeFromRotationVector(AxisToUse * FullSinkAngle);
694       Вызывает DrawDebugBox(GetWorld() , (FVector) SinkPos, .5 * FullSinkSize, TmpQ, FColor::Red, true)
699   Если (AxisToUse.Z < 0)
701     Обновляет FullSinkAngle операцией *= с -1
704   Вызывает SinkPosArray.Add(SinkPos)
705   Вызывает FullSinkSizeArray.Add(FVector3f(FullSinkSize))
706   Вызывает FullSinkAngleArray.Add(FullSinkAngle)
708 Вызывает UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayPosition(RiverSimSystem, "User.SinkPosArray",SinkPosArray)
709 Вызывает UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector(RiverSimSystem, "User.SinkSizeArray", FullSinkSizeArray)
710 Вызывает UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayFloat(RiverSimSystem, "User.SinkAngleArray", FullSinkAngleArray)
712 Вызывает RiverSimSystem->SetVariableFloat(FName("SimSpeed"), SimSpeed)
713 Вызывает RiverSimSystem->SetVariableInt(FName("NumSteps"), NumSteps)
715 Вызывает RiverSimSystem->SetVariableBool(FName("MatchSpline"), bMatchSpline)
716 Вызывает RiverSimSystem->SetVariableFloat(FName("RemoveOutsideSplineAmount"), RemoveOutsideSplineAmount)
717 Вызывает RiverSimSystem->SetVariableFloat(FName("SplineHeightMatchingAmount"), MatchSplineHeightAmount)
719 Записывает в BakedWaterSurfaceRT значение NewObject<UTextureRenderTarget2D>(this, NAME_None, RF_Transient)
720 Вызывает BakedWaterSurfaceRT->InitAutoFormat(1, 1)
721 Вызывает RiverSimSystem->SetVariableTextureRenderTarget(FName("SimGridRT"), BakedWaterSurfaceRT)
723 Записывает в BakedFoamRT значение NewObject<UTextureRenderTarget2D>(this, NAME_None, RF_Transient)
724 Вызывает BakedFoamRT->InitAutoFormat(1, 1)
725 Вызывает RiverSimSystem->SetVariableTextureRenderTarget(FName("FoamRT"), BakedFoamRT)
727 Записывает в BakedWaterSurfaceNormalRT значение NewObject<UTextureRenderTarget2D>(this, NAME_None, RF_Transient)
728 Вызывает BakedWaterSurfaceNormalRT->InitAutoFormat(1, 1)
729 Вызывает RiverSimSystem->SetVariableTextureRenderTarget(FName("NormalRT"), BakedWaterSurfaceNormalRT)
731 Вызывает RiverSimSystem->SetVariableBool(FName("ReadCachedSim"), bReadBakedSim)
733 Вызывает RiverSimSystem->SetVariableFloat(FName("BottomContourCollisionDilation"), BottomContourCollisionDilation)
735 Вызывает RiverSimSystem->SetVariableInt(FName("ExtrapolationHalfWidth"), SmoothingWidth)
736 Вызывает RiverSimSystem->SetVariableFloat(FName("SmoothingHeightCutoff"), SmoothingCutoff)
738 Если (BakedWaterSurfaceTexture != nullptr && BakedFoamTexture != nullptr && BakedWaterSurfaceNormalTexture != nullptr)
740   Вызывает RiverSimSystem->SetVariableTexture(FName("BakedSimTexture"), BakedWaterSurfaceTexture)
741   Вызывает RiverSimSystem->SetVariableTexture(FName("BakedFoamTexture"), BakedFoamTexture)
742   Вызывает RiverSimSystem->SetVariableTexture(FName("BakedWaterSurfaceNormalTexture"), BakedWaterSurfaceNormalTexture)
745 Объявляет — TObjectPtr<UTextureRenderTarget2D> OceanPatchNormalRT = GetSharedFFTOceanPatchNormalRTFromSubsystem(GetWorld());
747 Если (OceanPatchNormalRT == nullptr)
749   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - ocean patch normal RT is not initialized")
750   Завершает вызов без значения
753 Записывает в NormalDetailRT значение OceanPatchNormalRT
754 Вызывает RiverSimSystem->SetVariableTextureRenderTarget(FName("NormalDetailRT"), NormalDetailRT)
756 Ветка препроцессора — #if WITH_EDITOR
758   Если (!bReadBakedSim)
760     Вызывает GEditor->ShouldDisableCPUThrottlingDelegates.Add(UEditorEngine::FShouldDisableCPUThrottling::CreateUObject(this, &UShallowWaterRiverComponent::ShouldDisableCPUThrottling))
761     Записывает в ShouldDisableCPUThrottlingDelegateHandle значение GEditor->ShouldDisableCPUThrottlingDelegates.Last().GetHandle()
763   Иначе
765     Вызывает GEditor->ShouldDisableCPUThrottlingDelegates.RemoveAll([this](const UEditorEngine::FShouldDisableCPUThrottling& Delegate) { return Delegate.GetHandle() == ShouldDisableCPUThrottlingDelegateHandle; })
772 Записывает в bIsInitialized значение true
```

<a id="sym-356683"></a>

## UShallowWaterRiverComponent::Rebuild::__anonc0064b1c0102

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 766 · function

```
UShallowWaterRiverComponent::Rebuild::__anonc0064b1c0102(const UEditorEngine::FShouldDisableCPUThrottling& Delegate)
```

Лямбда AST · строки 766–768

```
765 Захват лямбды — [this]
767 Возвращает Delegate.GetHandle() == ShouldDisableCPUThrottlingDelegateHandle
```

<a id="sym-356684"></a>

## UShallowWaterRiverComponent::AddActorsToRawArray

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 775 · function

```
void UShallowWaterRiverComponent::AddActorsToRawArray(const TArray<TSoftObjectPtr<AActor>> & ActorsArray,TArray<AActor * > & BottomContourActorsRawPtr)
```

AST · строки 775–806

```
777 Перебор — for (TSoftObjectPtr<AActor> CurrActor : ActorsArray)
779   Объявляет — AActor* CurrActorRawPtr = CurrActor.Get();
782   Если (ALevelInstance* LevelInstancePtr = Cast<ALevelInstance>(CurrActorRawPtr))
784     Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>();
786     Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstancePtr, [&](AActor* SubActor) { BottomContourActorsRawPtr.Add(SubActor); return true; })
792   Иначе
792     Если (bRecursivelyAddAttachedActors)
794       Объявляет — TArray<AActor*> Meshes;
795       Вызывает CurrActorRawPtr->GetAttachedActors(Meshes)
796       Перебор — for (AActor* AttachedMesh : Meshes)
798         Вызывает BottomContourActorsRawPtr.Add(AttachedMesh)
801     Иначе
803       Вызывает BottomContourActorsRawPtr.Add(CurrActorRawPtr)
```

<a id="sym-356685"></a>

## UShallowWaterRiverComponent::AddActorsToRawArray::__anonc0064b1c0202

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 787 · function

```
UShallowWaterRiverComponent::AddActorsToRawArray::__anonc0064b1c0202(AActor* SubActor)
```

Лямбда AST · строки 787–790

```
786 Захват лямбды — [&]
788 Вызывает BottomContourActorsRawPtr.Add(SubActor)
789 Возвращает true
```

<a id="sym-356686"></a>

## UShallowWaterRiverComponent::AddTaggedActorsToArray

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 808 · function

```
void UShallowWaterRiverComponent::AddTaggedActorsToArray(TArray<FName> & TagsToUse,TArray<AActor * > & BottomContourActorsRawPtr)
```

AST · строки 808–851

```
815 Если (!TagsToUse.IsEmpty())
817   Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(ShallowWaterRiverActorQuery), false);
819   Объявляет — TArray<FOverlapResult> Overlaps;
820   Вызывает GetWorld()->OverlapMultiByChannel(Overlaps, SystemPos, FQuat::Identity, ECollisionChannel::ECC_WorldStatic, FCollisionShape::MakeBox(0.5f * FVector(WorldGridSize.X, WorldGridSize.Y, 100000)), Params)
823   Перебор — for (const FOverlapResult& OverlapResult : Overlaps)
825     Если (UPrimitiveComponent* PrimitiveComponent = OverlapResult.GetComponent())
827       Если (AActor* ComponentActor = PrimitiveComponent->GetOwner())
829         Если (TagsToUse.ContainsByPredicate([&](const FName& Tag) { return Tag == NAME_None || ComponentActor->Tags.Contains(Tag); }))
832           Если (ALevelInstance* LevelInstancePtr = Cast<ALevelInstance>(ComponentActor))
834             Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>();
836             Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstancePtr, [&](AActor* SubActor) { BottomContourActorsRawPtr.Add(SubActor); return true; })
842           Иначе
844             Вызывает BottomContourActorsRawPtr.Add(ComponentActor)
```

<a id="sym-356687"></a>

## UShallowWaterRiverComponent::AddTaggedActorsToArray::__anonc0064b1c0302

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 829 · function

```
UShallowWaterRiverComponent::AddTaggedActorsToArray::__anonc0064b1c0302(const FName& Tag)
```

Лямбда AST · строки 829–829

```
829 Захват лямбды — [&]
829 Возвращает Tag == NAME_None || ComponentActor->Tags.Contains(Tag)
```

<a id="sym-356688"></a>

## UShallowWaterRiverComponent::AddTaggedActorsToArray::__anonc0064b1c0402

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 837 · function

```
UShallowWaterRiverComponent::AddTaggedActorsToArray::__anonc0064b1c0402(AActor* SubActor)
```

Лямбда AST · строки 837–840

```
836 Захват лямбды — [&]
838 Вызывает BottomContourActorsRawPtr.Add(SubActor)
839 Возвращает true
```

<a id="sym-356689"></a>

## UShallowWaterRiverComponent::Bake

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 853 · function

```
void UShallowWaterRiverComponent::Bake()
```

AST · строки 853–1132

```
855 Объявляет — EObjectFlags TextureObjectFlags = EObjectFlags::RF_Public;
857 Если (!RiverSimSystem || !BakedWaterSurfaceRT || !BakedFoamRT || !BakedWaterSurfaceNormalRT)
859   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Bake() - No simulation to bake")
860   Завершает вызов без значения
863 Если (RenderState != EShallowWaterRenderState::LiveSim)
865   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Bake() - Must be in live sim mode to bake")
866   Завершает вызов без значения
869 Если (SourceRiverWaterBodies.Num() != 0)
871   Перебор — for (TSoftObjectPtr<AWaterBody > CurrWaterBody : SourceRiverWaterBodies)
873     Если (CurrWaterBody == nullptr)
875       Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Bake() - Cannot bake with a null water body.  Please make sure all water bodies are loaded and that all entries on the actor are valid")
876       Завершает вызов без значения
881 Записывает в SimRes значение FVector2D(BakedWaterSurfaceRT->SizeX, BakedWaterSurfaceRT->SizeY)
882 Вызывает RiverSimSystem->SetVariableVec2(FName("SimRes"), SimRes)
884 Если (WorldGridSize.X > WorldGridSize.Y)
886   Записывает в SimDx значение WorldGridSize.X / ResolutionMaxAxis
888 Иначе
890   Записывает в SimDx значение WorldGridSize.Y / ResolutionMaxAxis
893 Записывает в BakedWaterSurfaceTexture значение BakedWaterSurfaceRT->ConstructTexture2D(this, "BakedRiverTexture", TextureObjectFlags)
895 Если (bUseVirtualTextures)
897   Вызывает InitializeVirtualTexture(BakedWaterSurfaceTexture)
900 Вызывает RiverSimSystem->SetVariableTexture(FName("BakedSimTexture"), BakedWaterSurfaceTexture)
903 Объявляет — TArray<FFloat16Color> TmpShallowWaterSimArrayValues;
904 Вызывает BakedWaterSurfaceRT->GameThread_GetRenderTargetResource()->ReadFloat16Pixels(TmpShallowWaterSimArrayValues)
907 Записывает в BakedFoamTexture значение BakedFoamRT->ConstructTexture2D(this, "BakedFoamTexture", TextureObjectFlags)
909 Если (bUseVirtualTextures)
911   Вызывает InitializeVirtualTexture(BakedFoamTexture)
914 Вызывает RiverSimSystem->SetVariableTexture(FName("BakedFoamTexture"), BakedFoamTexture)
917 Записывает в BakedWaterSurfaceNormalTexture значение BakedWaterSurfaceNormalRT->ConstructTexture2D(this, "BakedWaterSurfaceNormalTexture", TextureObjectFlags)
919 Если (bUseVirtualTextures)
921   Вызывает InitializeVirtualTexture(BakedWaterSurfaceNormalTexture)
924 Вызывает RiverSimSystem->SetVariableTexture(FName("BakedWaterSurfaceNormalTexture"), BakedWaterSurfaceNormalTexture)
927 Если (BakedSim != nullptr)
929   Перебор — for (TSoftObjectPtr<AWaterBody > CurrWaterBody : BakedSim->WaterBodies)
931     Если (CurrWaterBody != nullptr)
933       Объявляет — TObjectPtr<UWaterBodyComponent> CurrWaterBodyComponent = CurrWaterBody->GetWaterBodyComponent();
935       Если (CurrWaterBodyComponent != nullptr)
937         Вызывает CurrWaterBodyComponent->SetBakedShallowWaterSimulation(nullptr)
938         Вызывает CurrWaterBodyComponent->PostEditChange()
944 Записывает в BakedSim значение NewObject<UBakedShallowWaterSimulationComponent>(this, NAME_None, RF_Public)
946 Объявляет — TObjectPtr<UShallowWaterSimulationDataSparse> BakedSimulationData = NewObject<UShallowWaterSimulationDataSparse>(BakedSim, NAME_None, RF_Public);
947 Записывает в BakedSim->BakedSimulationData значение BakedSimulationData
949 Вызывает BakedSimulationData->Build(TmpShallowWaterSimArrayValues, FIntVector2(BakedWaterSurfaceRT->SizeX, BakedWaterSurfaceRT->SizeY))
951 Если (BakedSimulationData->GetTotalNumCells() > 0)
953   Вызывает UE_LOGF(LogShallowWater, Log, "Baked Shallow Water Simulation: Sparseness: %f", ((float) BakedSimulationData->GetNumAllocatedCells()) / BakedSimulationData->GetTotalNumCells())
955 Вызывает UE_LOGF(LogShallowWater, Log, "Baked Shallow Water Simulation: CPU Memory Usage: %d", BakedSimulationData->GetMemoryInBytes())
957 Записывает в BakedSimulationData->Position значение SystemPos
958 Записывает в BakedSimulationData->Size значение WorldGridSize
959 Записывает в BakedSimulationData->BakedTexture значение BakedWaterSurfaceTexture
961 Записывает в BakedSim->WaterBodies значение AllWaterBodies
967 Операция — struct FConvexInfo { FKConvexElem* Convex; FTransform Transform; FBox AABBox; USplineMeshComponent* SplineComponent; // Needed for PostEditChange after vertex modification }
974 Объявляет — TArray<FConvexInfo> AllConvexes;
976 Перебор — for (TSoftObjectPtr<AWaterBody> CurrWaterBody : AllWaterBodies)
978   Если (TObjectPtr<UWaterBodyComponent> CurrWaterBodyComponent = CurrWaterBody->GetWaterBodyComponent())
980     Объявляет — TArray<UPrimitiveComponent*> CollisionComponents = CurrWaterBodyComponent->GetCollisionComponents();
982     Перебор — for (UPrimitiveComponent* CurrCollisionComponent : CollisionComponents)
984       Если (USplineMeshComponent* CurrSplineComponent = Cast<USplineMeshComponent>(CurrCollisionComponent))
986         Если (TObjectPtr<UBodySetup> CurrBodySetup = CurrSplineComponent->BodySetup)
988           Объявляет — const FTransform CurrMeshTransform = CurrCollisionComponent->GetComponentTransform();
989           Перебор — for (FKConvexElem& ConvexElem : CurrBodySetup->AggGeom.ConvexElems)
991             Объявляет — const FBox CurrBox = ConvexElem.CalcAABB(CurrMeshTransform, FVector(1, 1, 1));
992             Вызывает AllConvexes.Add({ &ConvexElem, CurrMeshTransform, CurrBox, CurrSplineComponent })
1003 Объявляет — TMap<FKConvexElem*, float> ConvexToMaxHeight;
1005 Перебор — for (const auto& BlockPair : BakedSimulationData->GridIndexToBlockIndex)
1007   Объявляет — const FIntVector2 BlockIndex = BlockPair.Key;
1010   Объявляет — const int32 StartX = BlockIndex.X * UShallowWaterSimulationDataSparse::BlockSize;
1011   Объявляет — const int32 StartY = BlockIndex.Y * UShallowWaterSimulationDataSparse::BlockSize;
1012   Объявляет — const int32 EndX = FMath::Min(StartX + UShallowWaterSimulationDataSparse::BlockSize, BakedWaterSurfaceRT->SizeX);
1013   Объявляет — const int32 EndY = FMath::Min(StartY + UShallowWaterSimulationDataSparse::BlockSize, BakedWaterSurfaceRT->SizeY);
1016   Цикл — for (int32 y = StartY; y < EndY; ++y)
1017     Цикл — for (int32 x = StartX; x < EndX; ++x)
1018       Объявляет — FVector WorldPos = BakedSimulationData->IndexToWorld(FIntVector2(x, y));
1020       Объявляет — FVector Vel;
1021       Объявляет — float Height, Depth;
1022       Вызывает BakedSimulationData->QueryShallowWaterSimulationAtIndex(FIntVector2(x, y), Vel, Height, Depth)
1023       Записывает в WorldPos.Z значение Height
1026       Если (Depth > 1e-5)
1029         Перебор — for (const FConvexInfo& ConvexInfo : AllConvexes)
1032           Если (ConvexInfo.AABBox.IsInsideXY(FBox(WorldPos, WorldPos)))
1034             Объявляет — float* TmpMaxHeight = ConvexToMaxHeight.Find(ConvexInfo.Convex);
1035             Если (TmpMaxHeight == nullptr)
1037               Вызывает ConvexToMaxHeight.Emplace(ConvexInfo.Convex, WorldPos.Z)
1039             Иначе
1041               Записывает в *TmpMaxHeight значение FMath::Max(*TmpMaxHeight, WorldPos.Z)
1051 Объявляет — TSet<USplineMeshComponent*> ModifiedSplineComponents;
1052 Перебор — for (const FConvexInfo& ConvexInfo : AllConvexes)
1054   Если (const float* WorldMaxZForConvex = ConvexToMaxHeight.Find(ConvexInfo.Convex))
1056     Объявляет — TArray<FVector>& VertexData = ConvexInfo.Convex->VertexData;
1059     Объявляет — int32 Idx = 0;
1060     Перебор — for (FVector& Vertex : VertexData)
1063       Если (Idx >= 4)
1065         Объявляет — FVector VWorld = ConvexInfo.Transform.TransformPosition(Vertex);
1066         Записывает в VWorld.Z значение FMath::Max(VWorld.Z, *WorldMaxZForConvex)
1068         Объявляет — const FVector VLocal = ConvexInfo.Transform.InverseTransformPosition(VWorld);
1069         Записывает в Vertex.X значение VLocal.X
1070         Записывает в Vertex.Y значение VLocal.Y
1071         Записывает в Vertex.Z значение VLocal.Z
1074       Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1075         Если (bShallowWaterRiverDebugVisualize)
1077           Объявляет — FVector VWorld = ConvexInfo.Transform.TransformPosition(Vertex);
1079           Выбор ветви — switch (Idx)
1081             Ветка 0
1082               Вызывает DrawDebugSphere(GetWorld(), VWorld, 10., 2, FColor::Red, true)
1083               Выходит из ближайшего цикла или switch — break;
1084             Ветка 1
1085               Вызывает DrawDebugSphere(GetWorld(), VWorld, 10., 3, FColor::Green, true)
1086               Выходит из ближайшего цикла или switch — break;
1087             Ветка 2
1088               Вызывает DrawDebugSphere(GetWorld(), VWorld, 10., 4, FColor::Blue, true)
1089               Выходит из ближайшего цикла или switch — break;
1090             Ветка 3
1091               Вызывает DrawDebugSphere(GetWorld(), VWorld, 10., 5, FColor::Black, true)
1092               Выходит из ближайшего цикла или switch — break;
1093             Ветка 4
1094               Вызывает DrawDebugSphere(GetWorld(), VWorld, 10., 6, FColor::White, true)
1095               Выходит из ближайшего цикла или switch — break;
1096             Ветка 5
1097               Вызывает DrawDebugSphere(GetWorld(), VWorld, 10., 7, FColor::Magenta, true)
1098               Выходит из ближайшего цикла или switch — break;
1099             Ветка 6
1100               Вызывает DrawDebugSphere(GetWorld(), VWorld, 10., 8, FColor::Orange, true)
1101               Выходит из ближайшего цикла или switch — break;
1102             Ветка 7
1103               Вызывает DrawDebugSphere(GetWorld(), VWorld, 10., 9, FColor::Purple, true)
1104               Выходит из ближайшего цикла или switch — break;
1109       Операция — Idx++
1113     Вызывает ModifiedSplineComponents.Add(ConvexInfo.SplineComponent)
1118 Перебор — for (USplineMeshComponent* SplineComponent : ModifiedSplineComponents)
1120   Вызывает SplineComponent->PostEditChange()
1124 Перебор — for (TSoftObjectPtr<AWaterBody> CurrWaterBody : AllWaterBodies)
1126   Если (TObjectPtr<UWaterBodyComponent> CurrWaterBodyComponent = CurrWaterBody->GetWaterBodyComponent())
1128     Вызывает CurrWaterBodyComponent->SetBakedShallowWaterSimulation(BakedSim)
1129     Вызывает CurrWaterBodyComponent->PostEditChange()
```

<a id="sym-356690"></a>

## UShallowWaterRiverComponent::InitializeVirtualTexture

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 1134 · function

```
void UShallowWaterRiverComponent::InitializeVirtualTexture(TObjectPtr<UTexture2D> InTexture)
```

AST · строки 1134–1145

```
1136 Вызывает InTexture->Modify()
1137 Записывает в InTexture->MipGenSettings значение TextureMipGenSettings::TMGS_SimpleAverage
1138 Записывает в InTexture->PowerOfTwoMode значение ETexturePowerOfTwoSetting::StretchToPowerOfTwo
1139 Записывает в InTexture->VirtualTextureStreaming значение true
1141 Вызывает InTexture->UpdateResource()
1142 Вызывает InTexture->WaitForStreaming(UStreamableRenderAsset::ETickStreamingFlags::SendCompletionEvents)
1143 Вызывает InTexture->BlockOnAnyAsyncBuild()
1144 Вызывает InTexture->PostEditChange()
```

<a id="sym-356691"></a>

## UShallowWaterRiverComponent::QueryWaterAtSplinePoint

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 1147 · function

```
bool UShallowWaterRiverComponent::QueryWaterAtSplinePoint(TSoftObjectPtr<AWaterBody> WaterBody,int SplinePoint,FVector & OutPos,FVector & OutTangent,float & OutWidth,float & OutDepth)
```

AST · строки 1147–1197

```
1149 Если (WaterBody != nullptr)
1151   Объявляет — TObjectPtr<UWaterBodyComponent> CurrWaterBodyComponent = WaterBody->GetWaterBodyComponent();
1153   Объявляет — UWaterSplineComponent* CurrSpline = WaterBody->GetWaterSpline();
1155   Если (CurrSpline != nullptr)
1158     Если (SplinePoint == -1)
1160       Записывает в SplinePoint значение CurrSpline->GetNumberOfSplinePoints() - 1
1163     Объявляет — UWaterSplineMetadata* Metadata = WaterBody->GetWaterSplineMetadata();
1165     Если (Metadata != nullptr)
1167       Записывает в OutPos значение CurrSpline->GetLocationAtSplineInputKey(SplinePoint, ESplineCoordinateSpace::Local)
1168       Записывает в OutPos значение CurrSpline->GetComponentTransform().TransformPosition(OutPos)
1170       Записывает в OutWidth значение Metadata->RiverWidth.Points[SplinePoint].OutVal
1171       Записывает в OutDepth значение Metadata->Depth.Points[SplinePoint].OutVal
1173       Записывает в OutTangent значение CurrSpline->GetLeaveTangentAtSplinePoint(SplinePoint, ESplineCoordinateSpace::Local)
1175       Записывает в OutTangent значение CurrSpline->GetComponentTransform().TransformVector(OutTangent)
1176       Вызывает OutTangent.Normalize()
1178     Иначе
1180       Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::QueryWaterAtSplinePoint() - Water spline metadata is null")
1181       Возвращает false
1184   Иначе
1186     Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::QueryWaterAtSplinePoint() - Water spline component is null")
1187     Возвращает false
1190 Иначе
1192   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::QueryWaterAtSplinePoint() - Water actor is null")
1193   Возвращает false
1196 Возвращает true
```

<a id="sym-356692"></a>

## UShallowWaterRiverComponent::OnWaterInfoTextureArrayCreated

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 1199 · function

```
void UShallowWaterRiverComponent::OnWaterInfoTextureArrayCreated(const UTextureRenderTarget2DArray * InWaterInfoTexture)
```

AST · строки 1199–1224

```
1201 Если (InWaterInfoTexture == nullptr)
1203   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::OnWaterInfoTextureCreated was called with NULL WaterInfoTexture")
1204   Завершает вызов без значения
1207 Записывает в WaterInfoTexture значение InWaterInfoTexture
1208 Если (RiverSimSystem)
1210   Объявляет — UTexture* WITTextureArray = Cast<UTexture>(const_cast<UTextureRenderTarget2DArray*>(WaterInfoTexture.Get()));
1211   Если (WITTextureArray == nullptr)
1213     Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::OnWaterInfoTextureCreated was called with Water Info Texture that isn't valid")
1214     Завершает вызов без значения
1217   Вызывает RiverSimSystem->SetVariableTexture(FName("WaterInfoTexture"), WITTextureArray)
1219 Иначе
1221   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::OnWaterInfoTextureCreated was called with NULL ShallowWaterNiagaraSimulation")
1222   Завершает вызов без значения
```

<a id="sym-356693"></a>

## UShallowWaterRiverComponent::SetPaused

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 1227 · function

```
void UShallowWaterRiverComponent::SetPaused(bool Pause)
```

AST · строки 1227–1243

```
1229 Если (RiverSimSystem)
1231   Вызывает RiverSimSystem->SetPaused(Pause)
1234 Объявляет — UFFTOceanPatchSubsystem *OceanPatchSubsystem = GetWorld()->GetSubsystem<UFFTOceanPatchSubsystem>();
1235 Если (OceanPatchSubsystem != nullptr)
1237   Объявляет — TObjectPtr<UNiagaraComponent> OceanSystem = OceanPatchSubsystem->GetOceanSystem();
1238   Если (OceanSystem)
1240     Вызывает OceanSystem->SetPaused(Pause)
```

<a id="sym-356694"></a>

## UShallowWaterRiverComponent::UpdateRenderState

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 1245 · function

```
void UShallowWaterRiverComponent::UpdateRenderState()
```

AST · строки 1245–1400

```
1247 Объявляет — TObjectPtr<UTextureRenderTarget2D> OceanPatchNormalRT = GetSharedFFTOceanPatchNormalRTFromSubsystem(GetWorld());
1249 Если (OceanPatchNormalRT == nullptr)
1251   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::Rebuild() - ocean patch normal RT is not initialized")
1252   Завершает вызов без значения
1255 Записывает в NormalDetailRT значение OceanPatchNormalRT
1257 Если (BakedSimMaterial == nullptr)
1259   Записывает в BakedSimMaterial значение LoadObject<UMaterialInstance>(nullptr, TEXT("/WaterAdvanced/Niagara/Materials/SW_Water_Material_River.SW_Water_Material_River"))
1262 Если (BakedSimUnderWaterMaterial == nullptr)
1264   Записывает в BakedSimUnderWaterMaterial значение LoadObject<UMaterialInstance>(nullptr, TEXT("/WaterAdvanced/Materials/M_UnderWater_PostProcess_Volume_SW.M_UnderWater_PostProcess_Volume_SW"))
1267 Если (BakedSimRiverToLakeTransitionMaterial == nullptr)
1269   Записывает в BakedSimRiverToLakeTransitionMaterial значение LoadObject<UMaterialInstance>(nullptr, TEXT("/WaterAdvanced/Niagara/Materials/SW_Water_Material_River_To_Lake_Transition.SW_Water_Material_River_To_Lake_Transition"))
1272 Если (BakedSimRiverToOceanTransitionMaterial == nullptr)
1274   Записывает в BakedSimRiverToOceanTransitionMaterial значение LoadObject<UMaterialInstance>(nullptr, TEXT("/WaterAdvanced/Niagara/Materials/SW_Water_Material_River_To_Ocean_Transition.SW_Water_Material_River_To_Ocean_Transition"))
1277 Если (SplineRiverMaterial == nullptr)
1279   Записывает в SplineRiverMaterial значение LoadObject<UMaterialInstance>(nullptr, TEXT("/WaterAdvanced/Niagara/Materials/SW_Water_Material_River_Spline.SW_Water_Material_River_Spline"))
1282 Если (SplineRiverToLakeTransitionMaterial == nullptr)
1284   Записывает в SplineRiverToLakeTransitionMaterial значение LoadObject<UMaterialInstance>(nullptr, TEXT("/WaterAdvanced/Niagara/Materials/SW_Water_Material_River_To_Lake_Transition_Spline.SW_Water_Material_River_To_Lake_Transition_Spline"))
1287 Если (SplineRiverToOceanTransitionMaterial == nullptr)
1289   Записывает в SplineRiverToOceanTransitionMaterial значение LoadObject<UMaterialInstance>(nullptr, TEXT("/WaterAdvanced/Niagara/Materials/SW_Water_Material_River_To_Ocean_Transition_Spline.SW_Water_Material_River_To_Ocean_Transition_Spline"))
1292 Если (SplineRiverUnderWaterMaterial == nullptr)
1294   Записывает в SplineRiverUnderWaterMaterial значение LoadObject<UMaterialInstance>(nullptr, TEXT("/WaterAdvanced/Materials/M_UnderWater_PostProcess_Volume_Spline.M_UnderWater_PostProcess_Volume_Spline"))
1297 Объявляет — bool bReadBakedSim = RenderState == EShallowWaterRenderState::BakedSim || RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim || RenderState == EShallowWaterRenderState::WaterComponent;
1298 Объявляет — bool RenderWaterBody = RenderState == EShallowWaterRenderState::WaterComponent || RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim;
1299 Объявляет — bool RenderSecondary = RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim || RenderState == EShallowWaterRenderState::BakedSim || RenderState == EShallowWaterRenderState::LiveSim;
1303 Если (RiverSimSystem != nullptr)
1305   Вызывает RiverSimSystem->SetVariableVec2(FName("SimRes"), SimRes)
1307   Вызывает RiverSimSystem->SetVariableBool(FName("RenderWaterSurface"), !RenderWaterBody)
1308   Вызывает RiverSimSystem->SetVariableBool(FName("RenderSecondary"), RenderSecondary)
1309   Вызывает RiverSimSystem->SetVariableBool(FName("DebugRenderBottomContour"), RenderState == EShallowWaterRenderState::DebugRenderBottomContour)
1310   Вызывает RiverSimSystem->SetVariableBool(FName("DebugRenderFoam"), RenderState == EShallowWaterRenderState::DebugRenderFoam)
1311   Вызывает RiverSimSystem->SetVariableBool(FName("ReadCachedSim"), bReadBakedSim)
1313   Вызывает RiverSimSystem->SetVariableTextureRenderTarget("OceanNormalRT", NormalDetailRT)
1314   Вызывает RiverSimSystem->ReinitializeSystem()
1317 Если ((RenderState == EShallowWaterRenderState::BakedSim || RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim) && (BakedWaterSurfaceTexture == nullptr || BakedWaterSurfaceTexture->GetSizeX() == 0 || BakedWaterSurfaceTexture->GetSizeY() == 0))
1320   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::UpdateRenderState() - No baked sim to render")
1323 Перебор — for (TSoftObjectPtr<AWaterBody > CurrWaterBody : AllWaterBodies)
1325   Если (!CurrWaterBody)
1327     Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::UpdateRenderState() - Water Body Actor is null- skipping setting render state")
1328     Переходит к следующей итерации — continue;
1331   Объявляет — TObjectPtr<UWaterBodyRiverComponent> CurrWaterBodyComponent = Cast<UWaterBodyRiverComponent>(CurrWaterBody->GetWaterBodyComponent());
1333   Если (CurrWaterBodyComponent != nullptr)
1335     Вызывает CurrWaterBodyComponent->SetVisibility(RenderWaterBody)
1337     Если (RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim)
1339       Вызывает CurrWaterBodyComponent->SetWaterMaterial(BakedSimMaterial)
1340       Объявляет — UMaterialInstanceDynamic* WaterMID = CurrWaterBodyComponent->GetWaterMaterialInstance();
1341       Вызывает SetWaterMIDParameters(WaterMID)
1343       Вызывает CurrWaterBodyComponent->SetUnderwaterPostProcessMaterial(BakedSimUnderWaterMaterial)
1344       Объявляет — UMaterialInstanceDynamic* UnderWaterMID = CurrWaterBodyComponent->GetUnderwaterPostProcessMaterialInstance();
1345       Вызывает SetWaterMIDParameters(UnderWaterMID)
1347       Вызывает CurrWaterBodyComponent->SetLakeTransitionMaterial(BakedSimRiverToLakeTransitionMaterial)
1348       Объявляет — UMaterialInstanceDynamic* WaterLakeTransitionMID = CurrWaterBodyComponent->GetRiverToLakeTransitionMaterialInstance();
1349       Вызывает SetWaterMIDParameters(WaterLakeTransitionMID)
1351       Вызывает CurrWaterBodyComponent->SetOceanTransitionMaterial(BakedSimRiverToOceanTransitionMaterial)
1352       Объявляет — UMaterialInstanceDynamic* WaterOceanTransitionMID = CurrWaterBodyComponent->GetRiverToOceanTransitionMaterialInstance();
1353       Вызывает SetWaterMIDParameters(WaterOceanTransitionMID)
1355       Объявляет — UMaterialInstanceDynamic* WaterInfoMID = CurrWaterBodyComponent->GetWaterInfoMaterialInstance();
1356       Если (WaterInfoMID)
1358         Вызывает WaterInfoMID->SetTextureParameterValue("BakedWaterSimTex", BakedWaterSurfaceTexture)
1359         Вызывает WaterInfoMID->SetTextureParameterValue("FoamTex", BakedFoamTexture)
1360         Вызывает WaterInfoMID->SetTextureParameterValue("BakedWaterSimNormalTex", BakedWaterSurfaceNormalTexture)
1361         Вызывает WaterInfoMID->SetVectorParameterValue("BakedWaterSimLocation", SystemPos)
1362         Вызывает WaterInfoMID->SetDoubleVectorParameterValue("BakedWaterSimLocationDouble", SystemPos)
1363         Вызывает WaterInfoMID->SetVectorParameterValue("BakedWaterSimSize", FVector(WorldGridSize.X, WorldGridSize.Y, 1))
1365       Иначе
1367         Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::UpdateRenderState() - Water Component Water Info MID is null")
1368         Завершает вызов без значения
1371     Иначе
1371       Если (RenderState == EShallowWaterRenderState::WaterComponent)
1373         Вызывает CurrWaterBodyComponent->SetWaterMaterial(SplineRiverMaterial)
1374         Вызывает CurrWaterBodyComponent->SetLakeTransitionMaterial(SplineRiverToLakeTransitionMaterial)
1375         Вызывает CurrWaterBodyComponent->SetOceanTransitionMaterial(SplineRiverToOceanTransitionMaterial)
1376         Вызывает CurrWaterBodyComponent->SetUnderwaterPostProcessMaterial(SplineRiverUnderWaterMaterial)
1379     Вызывает CurrWaterBodyComponent->SetUseBakedSimulationForQueriesAndPhysics( RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim || RenderState == EShallowWaterRenderState::BakedSim)
1399 Записывает в bRenderStateTickInitialize значение true
```

<a id="sym-356695"></a>

## UShallowWaterRiverComponent::SetWaterMIDParameters

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 1402 · function

```
void UShallowWaterRiverComponent::SetWaterMIDParameters(UMaterialInstanceDynamic * WaterMID)
```

AST · строки 1402–1447

```
1404 Если (WaterMID)
1406   Если (bUseVirtualTextures)
1408     Вызывает WaterMID->SetTextureParameterValue("BakedWaterSimTexVT", BakedWaterSurfaceTexture)
1409     Вызывает WaterMID->SetTextureParameterValue("FoamTexVT", BakedFoamTexture)
1410     Вызывает WaterMID->SetTextureParameterValue("BakedWaterSimNormalTexVT", BakedWaterSurfaceNormalTexture)
1412     Объявляет — UTexture2D *EmptyPtr = nullptr;
1413     Вызывает WaterMID->SetTextureParameterValue("BakedWaterSimTex", EmptyPtr)
1414     Вызывает WaterMID->SetTextureParameterValue("FoamTex", EmptyPtr)
1415     Вызывает WaterMID->SetTextureParameterValue("BakedWaterSimNormalTex", EmptyPtr)
1417   Иначе
1419     Вызывает WaterMID->SetTextureParameterValue("BakedWaterSimTex", BakedWaterSurfaceTexture)
1420     Вызывает WaterMID->SetTextureParameterValue("FoamTex", BakedFoamTexture)
1421     Вызывает WaterMID->SetTextureParameterValue("BakedWaterSimNormalTex", BakedWaterSurfaceNormalTexture)
1423     Объявляет — UTexture2D *EmptyPtr = nullptr;
1424     Вызывает WaterMID->SetTextureParameterValue("BakedWaterSimTexVT", EmptyPtr)
1425     Вызывает WaterMID->SetTextureParameterValue("FoamTexVT", EmptyPtr)
1426     Вызывает WaterMID->SetTextureParameterValue("BakedWaterSimNormalTexVT", EmptyPtr)
1430   Вызывает WaterMID->SetVectorParameterValue("BakedWaterSimLocation", SystemPos)
1431   Вызывает WaterMID->SetDoubleVectorParameterValue("BakedWaterSimLocationDouble", SystemPos)
1432   Вызывает WaterMID->SetVectorParameterValue("BakedWaterSimSize", FVector(WorldGridSize.X, WorldGridSize.Y, 1))
1434   Вызывает WaterMID->SetTextureParameterValue("NormalDetailTex", NormalDetailRT)
1436   Вызывает WaterMID->SetScalarParameterValue("BakedWaterSimDx", SimDx)
1438   Вызывает WaterMID->SetScalarParameterValue("UseBakedSimHack", RenderState == EShallowWaterRenderState::WaterComponentWithBakedSim ? 1 : 0)
1440   Вызывает WaterMID->SetVectorParameterValue("SimRes", FVector(SimRes.X, SimRes.Y, 0))
1442 Иначе
1444   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterRiverComponent::UpdateRenderState() - Water Component MID is null")
1445   Завершает вызов без значения
```

<a id="sym-356696"></a>

## AShallowWaterRiver::AShallowWaterRiver

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverActor.cpp, строка 1449 · function

```
AShallowWaterRiver::AShallowWaterRiver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1449–1457

```
1450 Инициализирует — : Super(ObjectInitializer)
1452 Записывает в ShallowWaterRiverComponent значение CreateDefaultSubobject<UShallowWaterRiverComponent>(TEXT("ShallowWaterRiverComponent"))
1453 Записывает в RootComponent значение ShallowWaterRiverComponent
1455 Записывает в PrimaryActorTick.bCanEverTick значение true
1456 Вызывает SetHidden(false)
```

<a id="sym-356697"></a>

## FShallowWaterRiverDetails::MakeInstance

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.cpp, строка 28 · function

```
TSharedRef<IDetailCustomization> FShallowWaterRiverDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FShallowWaterRiverDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MakeShareable(new FShallowWaterRiverDetails)
```

<a id="sym-356698"></a>

## FShallowWaterRiverDetails::~FShallowWaterRiverDetails

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.cpp, строка 33 · function

```
FShallowWaterRiverDetails::~FShallowWaterRiverDetails()
```

AST · строки 33–43

```
34 Пустое тело функции.
```

<a id="sym-356699"></a>

## FShallowWaterRiverDetails::OnPiEEnd

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.cpp, строка 45 · function

```
void FShallowWaterRiverDetails::OnPiEEnd()
```

AST · строки 45–60

```
47 Вызывает UE_LOGF(LogTemp, Log, "onPieEnd")
48 Если (Component.IsValid())
50   Если (Component->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
52     Вызывает UE_LOGF(LogTemp, Log, "onPieEnd - has package flags")
53     Объявляет — UWorld* TheWorld = UWorld::FindWorldInPackage(Component->GetOutermost());
54     Если (TheWorld)
56       Вызывает OnWorldDestroyed(TheWorld)
```

<a id="sym-356700"></a>

## FShallowWaterRiverDetails::OnWorldDestroyed

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.cpp, строка 62 · function

```
void FShallowWaterRiverDetails::OnWorldDestroyed(class UWorld * InWorld)
```

AST · строки 62–74

```
66 Если (Component.IsValid())
68   Если (Component->GetWorld() == InWorld)
70     Вызывает UE_LOGF(LogTemp, Log, "OnWorldDestroyed - matched up")
71     Записывает в Builder значение nullptr
```

<a id="sym-356701"></a>

## FShallowWaterRiverDetails::CustomizeDetails

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.cpp, строка 76 · function

```
void FShallowWaterRiverDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 76–118

```
78 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
80 Записывает в Builder значение &DetailBuilder
82 Объявляет — static const FName ParamUtilitiesName = TEXT("ShallowWaterRiverComponent_Utilities");
83 Объявляет — IDetailCategoryBuilder& CustomCategory = DetailBuilder.EditCategory(ParamUtilitiesName, LOCTEXT("ParamUtilsCategoryName", "Utilities"), ECategoryPriority::Important);
85 Операция — CustomCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() .HAlign(HAlign_Left) [ SNew(SBox) .MaxDesiredWidth(300.f) [ SNew(SUniformGridPanel) .SlotPadding(2.0f) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .OnClicked(this, &FShallowWaterRiverDetails::OnResetSelectedSystem) .ToolTipText(LOCTEXT("ResetSystemButtonTooltip", "Resets the river system.")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ResetSystemButton", "Reset")) ] ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .OnClicked(this, &FShallowWaterRiverDetails::OnBakeSelectedSystem) .ToolTipText(LOCTEXT("BakeSystemButtonTooltip", "Bakes the river system.")) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BakeSystemButton", "Bake")) ] ] ] ]
```

<a id="sym-356702"></a>

## FShallowWaterRiverDetails::OnResetSelectedSystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.cpp, строка 120 · function

```
FReply FShallowWaterRiverDetails::OnResetSelectedSystem()
```

AST · строки 120–159

```
122 Если (!Builder)
123   Возвращает FReply::Handled()
125 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = Builder->GetSelectedObjects();
127 Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
129   Если (SelectedObjects[Idx].IsValid())
131     Если (AActor* Actor = Cast<AActor>(SelectedObjects[Idx].Get()))
133       Перебор — for (UActorComponent* AC : Actor->GetComponents())
135         Если (AC)
137           Если (UShallowWaterRiverComponent* ShallowWaterComponent = Cast<UShallowWaterRiverComponent>(AC))
139             Записывает в ShallowWaterComponent->RenderState значение EShallowWaterRenderState::LiveSim
140             Вызывает ShallowWaterComponent->Rebuild()
141             Вызывает ShallowWaterComponent->UpdateRenderState()
142             Вызывает ShallowWaterComponent->ReregisterComponent()
147     Иначе
147       Если (UShallowWaterRiverComponent* ShallowWaterComponent = Cast<UShallowWaterRiverComponent>(SelectedObjects[Idx].Get()))
149         Записывает в ShallowWaterComponent->RenderState значение EShallowWaterRenderState::LiveSim
150         Вызывает ShallowWaterComponent->UpdateRenderState()
151         Вызывает ShallowWaterComponent->Rebuild()
152         Вызывает ShallowWaterComponent->ReregisterComponent()
158 Возвращает FReply::Handled()
```

<a id="sym-356703"></a>

## FShallowWaterRiverDetails::OnBakeSelectedSystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.cpp, строка 161 · function

```
FReply FShallowWaterRiverDetails::OnBakeSelectedSystem()
```

AST · строки 161–195

```
163 Если (!Builder)
164   Возвращает FReply::Handled()
166 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = Builder->GetSelectedObjects();
168 Цикл — for (int32 Idx = 0; Idx < SelectedObjects.Num(); ++Idx)
170   Если (SelectedObjects[Idx].IsValid())
172     Если (AActor* Actor = Cast<AActor>(SelectedObjects[Idx].Get()))
174       Перебор — for (UActorComponent* AC : Actor->GetComponents())
176         Если (AC)
178           Если (UShallowWaterRiverComponent* ShallowWaterComponent = Cast<UShallowWaterRiverComponent>(AC))
180             Вызывает ShallowWaterComponent->Bake()
181             Выходит из ближайшего цикла или switch — break;
186     Иначе
186       Если (UShallowWaterRiverComponent* ShallowWaterComponent = Cast<UShallowWaterRiverComponent>(SelectedObjects[Idx].Get()))
188         Вызывает ShallowWaterComponent->Bake()
194 Возвращает FReply::Handled()
```

<a id="sym-356704"></a>

## FShallowWaterRiverDetails::MakeInstance

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FShallowWaterRiverDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0357.md#sym-356697)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-356705"></a>

## FShallowWaterRiverDetails::CustomizeDetails

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.h, строка 22 · prototype

```
void FShallowWaterRiverDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0357.md#sym-356701)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-356706"></a>

## FShallowWaterRiverDetails::OnWorldDestroyed

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.h, строка 25 · prototype

```
void FShallowWaterRiverDetails::OnWorldDestroyed(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0357.md#sym-356700)

<a id="sym-356707"></a>

## FShallowWaterRiverDetails::OnPiEEnd

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.h, строка 26 · prototype

```
void FShallowWaterRiverDetails::OnPiEEnd()
```

[Разбор связанной реализации](symbols-0357.md#sym-356699)

<a id="sym-356708"></a>

## FShallowWaterRiverDetails::OnResetSelectedSystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.h, строка 28 · prototype

```
FReply FShallowWaterRiverDetails::OnResetSelectedSystem()
```

[Разбор связанной реализации](symbols-0357.md#sym-356702)

<a id="sym-356709"></a>

## FShallowWaterRiverDetails::OnBakeSelectedSystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterRiverDetails.h, строка 29 · prototype

```
FReply FShallowWaterRiverDetails::OnBakeSelectedSystem()
```

[Разбор связанной реализации](symbols-0357.md#sym-356703)

<a id="sym-356710"></a>

## UShallowWaterSettings::UShallowWaterSettings

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSettings.cpp, строка 7 · function

```
UShallowWaterSettings::UShallowWaterSettings()
```

AST · строки 7–13

```
9 Записывает в DefaultShallowWaterNiagaraSimulation значение TSoftObjectPtr<UNiagaraSystem>(FSoftObjectPath(TEXT("/WaterAdvanced/Niagara/Systems/Grid2D_SW_WaterBody.Grid2D_SW_WaterBody")))
10 Записывает в DefaultShallowWaterCollisionNDC значение TSoftObjectPtr<UNiagaraDataChannelAsset>(FSoftObjectPath(TEXT("/WaterAdvanced/Niagara/DataChannels/NDC_ShallowWater.NDC_ShallowWater")))
11 Записывает в DefaultOceanPatchNiagaraSystem значение TSoftObjectPtr<UNiagaraSystem>(FSoftObjectPath(TEXT("/WaterAdvanced/Niagara/Systems/Grid2D_OceanPatch.Grid2D_OceanPatch")))
12 Записывает в WaterMPC значение TSoftObjectPtr<UMaterialParameterCollection>(FSoftObjectPath(TEXT("/Water/Materials/MPC/MPC_Water.MPC_Water")))
```

<a id="sym-356711"></a>

## UShallowWaterSettings::GetCategoryName

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSettings.cpp, строка 15 · function

```
FName UShallowWaterSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FName("Plugins")
```

<a id="sym-356712"></a>

## FShallowWaterCollisionTracker_Actor::GetOverlappingWaterBodies

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 87 · function

```
void FShallowWaterCollisionTracker_Actor::GetOverlappingWaterBodies(TSet<AWaterBody * > & WaterBodies) const
```

AST · строки 87–98

```
89 Если (const AActor* ActorPointer = CollisionActor.Get())
91   Объявляет — TSet<AActor*> OverlappingActors;
92   Вызывает ActorPointer->GetOverlappingActors(OverlappingActors, AWaterBody::StaticClass())
93   Перебор — for (AActor* WaterBody : OverlappingActors)
95     Вызывает WaterBodies.Add(CastChecked<AWaterBody>(WaterBody))
```

<a id="sym-356713"></a>

## UShallowWaterSubsystem::UShallowWaterSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 100 · function

```
UShallowWaterSubsystem::UShallowWaterSubsystem()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-356714"></a>

## UShallowWaterSubsystem::PostInitialize

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 104 · function

```
void UShallowWaterSubsystem::PostInitialize()
```

AST · строки 104–114

```
106 Вызывает Super::PostInitialize()
109 Записывает в Settings значение GetMutableDefault<UShallowWaterSettings>()
110 Если (!Settings)
112   Вызывает ensureMsgf(false, TEXT("UShallowWaterSubsystem::PostInitialize() - UShallowWaterSettings is not valid"))
```

<a id="sym-356715"></a>

## UShallowWaterSubsystem::OnWorldBeginPlay

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 116 · function

```
void UShallowWaterSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 116–139

```
118 Вызывает Super::OnWorldBeginPlay(InWorld)
120 Объявляет — TArray<ULocalPlayer*> LocalPlayers = InWorld.GetGameInstance() != nullptr ? InWorld.GetGameInstance()->GetLocalPlayers() : TArray<ULocalPlayer*>();
123 Если (LocalPlayers.Num() == 1)
125   Если (ULocalPlayer* const LocalPlayer = LocalPlayers[0])
127     Объявляет — APlayerController* Controller = LocalPlayer->GetPlayerController(&InWorld);
128     Если (Controller)
130       Вызывает OnLocalPlayerControllerBecomesValid(Controller)
132     Вызывает LocalPlayer->OnPlayerControllerChanged().AddUObject(this, &UShallowWaterSubsystem::OnLocalPlayerControllerBecomesValid)
135 Иначе
135   Если (LocalPlayers.Num() > 1)
137     Вызывает UE_LOGF(LogShallowWater, Warning, "Shallow Water Simulation is disabled during splitscreen")
```

<a id="sym-356716"></a>

## UShallowWaterSubsystem::ShouldCreateSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 141 · function

```
bool UShallowWaterSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 141–163

```
143 Если (!GSWEnabled)
145   Возвращает false
148 Если (!FApp::CanEverRender() || IsRunningDedicatedServer())
150   Возвращает false
154 Если (UWorld* World = Cast<UWorld>(Outer))
156   Если (World->IsNetMode(NM_DedicatedServer))
158     Возвращает false
162 Возвращает Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-356717"></a>

## UShallowWaterSubsystem::Tick

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 165 · function

```
void UShallowWaterSubsystem::Tick(float DeltaTime)
```

AST · строки 165–253

```
167 Вызывает Super::Tick(DeltaTime)
169 Если (!IsShallowWaterInitialized())
171   Завершает вызов без значения
174 Вызывает UpdateActivePawns()
175 Вызывает UpdateCollisionForPendingContexts()
189 Объявляет — TSet<AWaterBody*> WaterBodies = GetAllOverlappingWaterBodiesAndUpdateCollisionTrackers();
190 Если (!WaterBodies.IsEmpty())
192   Вызывает UpdateOverlappingWaterBodiesHistory(WaterBodies.Array())
194   Перебор — for (AWaterBody* Water : WaterBodies)
196     Если (Water == nullptr)
198       Переходит к следующей итерации — continue;
203     Если (UWaterBodyComponent* WaterBodyComp = Water->GetWaterBodyComponent())
205       Если (AWaterZone* WaterZone = WaterBodyComp->GetWaterZone())
208         Если (!WaterZonesWithMaterialsInitialized.Find(WaterZone))
210           Вызывает WaterZone->ForEachWaterBodyComponent([this](UWaterBodyComponent* WaterBodyComponent) { TryUpdateWaterBodyMIDParameters(WaterBodyComponent); return true; } )
218           Вызывает WaterZonesWithMaterialsInitialized.Add(WaterZone)
228 Если (bFlushPendingImpactsNextTick)
230   Вызывает FlushPendingImpacts()
232 Записывает в bFlushPendingImpactsNextTick значение false
234 Если (ShouldSimulateThisFrame())
236   Вызывает UpdateGridMovement()
237   Если (!ShallowWaterNiagaraSimulation->IsActive())
239     Вызывает ShallowWaterNiagaraSimulation->Activate(false)
241     Записывает в bFlushPendingImpactsNextTick значение true
244 Иначе
246   Если (ShallowWaterNiagaraSimulation->IsActive())
248     Вызывает ShallowWaterNiagaraSimulation->Deactivate()
252 Вызывает ClearTickCache()
```

<a id="sym-356718"></a>

## UShallowWaterSubsystem::Tick::__anonbb8990aa0102

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 211 · function

```
UShallowWaterSubsystem::Tick::__anonbb8990aa0102(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 211–215

```
210 Захват лямбды — [this]
212 Вызывает TryUpdateWaterBodyMIDParameters(WaterBodyComponent)
214 Возвращает true
```

<a id="sym-356719"></a>

## UShallowWaterSubsystem::GetStatId

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 255 · function

```
TStatId UShallowWaterSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UShallowWaterSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UShallowWaterSubsystem, STATGROUP_Tickables)
```

<a id="sym-356720"></a>

## UShallowWaterSubsystem::InitializeShallowWater

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 260 · function

```
void UShallowWaterSubsystem::InitializeShallowWater()
```

AST · строки 260–386

```
262 Если (!ensure(WeakPlayerController.IsValid()))
264   Вызывает UE_LOGF(LogShallowWater, Warning, "PlayerController is invalid during initialization")
265   Завершает вызов без значения
269 Если (WeakPlayerController->GetSplitscreenPlayerCount() > 1)
271   Вызывает UE_LOGF(LogShallowWater, Warning, "Shallow Water Simulation is disabled during splitscreen")
272   Завершает вызов без значения
275 Если (!IsShallowWaterAllowedToInitialize())
277   Завершает вызов без значения
281 Если (!bInitializationAsyncLoadsAttempted)
283   Записывает в bInitializationAsyncLoadsAttempted значение true
285   Записывает в Settings значение GetMutableDefault<UShallowWaterSettings>()
287   Объявляет — TArray< FSoftObjectPath> ObjectsToLoad;
288   Вызывает ObjectsToLoad.Add(Settings->WaterMPC.ToSoftObjectPath())
289   Вызывает ObjectsToLoad.Add(Settings->DefaultShallowWaterNiagaraSimulation.ToSoftObjectPath())
290   Вызывает ObjectsToLoad.Add(Settings->DefaultShallowWaterCollisionNDC.ToSoftObjectPath())
291   Вызывает ObjectsToLoad.Add(Settings->PhysicsAssetProxiesDataAsset.ToSoftObjectPath())
293   Вызывает UAssetManager::GetStreamableManager().RequestAsyncLoad(ObjectsToLoad, FStreamableDelegate::CreateWeakLambda(this, [this]() { // continue with initialization after MPC and NS are loaded InitializeShallowWater(); }) )
301   Завершает вызов без значения
304 Записывает в MPC значение Settings->WaterMPC.Get()
305 Если (MPC == nullptr)
307   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterSubsystem::InitializeShallowWater() - MPC cannot be loaded. Make sure it's set in ShallowWater Settings.")
308   Завершает вызов без значения
315 Объявляет — const APawn* CursorPawn = GetTheMostRelevantPlayerPawn();
316 Если (CursorPawn == nullptr)
318   Вызывает UE_LOGF(LogShallowWater, Warning, "Could not find CursorPawn during initialization")
319   Завершает вызов без значения
323 Объявляет — UNiagaraSystem* ShallowWaterTemplate = Settings->DefaultShallowWaterNiagaraSimulation.Get();
324 Если (ShallowWaterTemplate == nullptr)
326   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterSubsystem::InitializeShallowWater() - Couldn't find ShallowWater template in settings")
327   Завершает вызов без значения
331 Объявляет — UNiagaraDataChannelAsset* ShallowWaterCollisionNDC = Settings->DefaultShallowWaterCollisionNDC.Get();
332 Если (ShallowWaterCollisionNDC == nullptr)
334   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterSubsystem::InitializeShallowWater() - Couldn't find ShallowWater collision NDC in settings")
335   Завершает вызов без значения
338 Объявляет — const FVector SpawnLocation = CursorPawn->GetActorLocation();
339 Записывает в ShallowWaterNiagaraSimulation значение UNiagaraFunctionLibrary::SpawnSystemAtLocation(GetWorld(), ShallowWaterTemplate, SpawnLocation, FRotator::ZeroRotator, FVector::OneVector, false, false, ENCPoolMethod::None, false)
344 Если (ShallowWaterNiagaraSimulation == nullptr)
346   Вызывает UE_LOGF(LogShallowWater, Warning, "UShallowWaterSubsystem::InitializeShallowWater() - ShallowWaterNiagaraSystem spawn failed")
347   Завершает вызов без значения
353 Записывает в bIsShallowWaterInitialized значение true
355 Вызывает WaterZonesWithMaterialsInitialized.Empty()
357 Вызывает CreateRTs()
359 Вызывает ShallowWaterNiagaraSimulation->SetUsingAbsoluteRotation(true)
360 Вызывает ShallowWaterNiagaraSimulation->Activate()
362 Вызывает InitializeParameters()
364 Перебор — for (TWeakObjectPtr<AWaterBody> WeakWaterBody : PendingWaterBodiesToSetMIDOnInitialize)
366   Если (AWaterBody* WaterBody = WeakWaterBody.Get())
368     Вызывает TryUpdateWaterBodyMIDParameters(WaterBody->GetWaterBodyComponent())
371 Вызывает PendingWaterBodiesToSetMIDOnInitialize.Empty()
373 Вызывает PendingImpacts.Reset()
376 Если (Settings->PhysicsAssetProxiesDataAsset.IsValid())
378   Вызывает RegisterPhysicsAssetProxiesDataAsset(Settings->PhysicsAssetProxiesDataAsset.Get())
380 Иначе
382   Вызывает UE_LOGF(LogShallowWater, Log, "UShallowWaterSubsystem::InitializeShallowWater() - UShallowWaterSettings::PhyicsAssetProxiesDataAsset is not valid")
385 Вызывает UE_LOGF(LogShallowWater, Log, "UShallowWaterSubsystem::InitializeShallowWater() finished successfully")
```

<a id="sym-356721"></a>

## UShallowWaterSubsystem::InitializeShallowWater::__anonbb8990aa0202

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 295 · function

```
UShallowWaterSubsystem::InitializeShallowWater::__anonbb8990aa0202()
```

Лямбда AST · строки 295–298

```
294 Захват лямбды — [this]
297 Вызывает InitializeShallowWater()
```

<a id="sym-356722"></a>

## UShallowWaterSubsystem::IsShallowWaterAllowedToInitialize

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 388 · function

```
bool UShallowWaterSubsystem::IsShallowWaterAllowedToInitialize() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 388–391

```
390 Возвращает false
```

<a id="sym-356723"></a>

## UShallowWaterSubsystem::IsShallowWaterInitialized

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 393 · function

```
bool UShallowWaterSubsystem::IsShallowWaterInitialized() const
```

AST · строки 393–396

```
395 Возвращает bIsShallowWaterInitialized
```

<a id="sym-356724"></a>

## UShallowWaterSubsystem::GetNonSpectatorPawnFromWeakController

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 398 · function

```
APawn * UShallowWaterSubsystem::GetNonSpectatorPawnFromWeakController() const
```

AST · строки 398–410

```
400 Объявляет — const APlayerController* Controller = WeakPlayerController.Get();
401 Если (Controller)
403   Объявляет — APawn* Pawn = Controller->GetPawn();
404   Если (Pawn && !Pawn->GetClass()->IsChildOf(ASpectatorPawn::StaticClass()))
406     Возвращает Pawn
409 Возвращает nullptr
```

<a id="sym-356725"></a>

## UShallowWaterSubsystem::GetCameraLocationFromWeakController

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 412 · function

```
TOptional<FVector> UShallowWaterSubsystem::GetCameraLocationFromWeakController() const
```

AST · строки 412–426

```
414 Объявляет — TOptional<FVector> Result;
415 Объявляет — const APlayerController* Controller = WeakPlayerController.Get();
416 Если (Controller)
418   Объявляет — const TObjectPtr<APlayerCameraManager> CamMan = Controller->PlayerCameraManager;
419   Если (CamMan)
421     Записывает в Result значение CamMan->GetCameraLocation()
422     Возвращает Result
425 Возвращает Result
```

<a id="sym-356726"></a>

## UShallowWaterSubsystem::GetTheMostRelevantPlayerPawn

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 428 · function

```
APawn * UShallowWaterSubsystem::GetTheMostRelevantPlayerPawn() const
```

AST · строки 428–465

```
430 Если (bTickCacheValid && CachedCursorPawn)
432   Возвращает CachedCursorPawn
435 Объявляет — const APlayerController* Controller = WeakPlayerController.Get();
436 Если (Controller)
438   Объявляет — APawn* Pawn = GetNonSpectatorPawnFromWeakController();
439   Если (Pawn)
441     Возвращает Pawn
444   Объявляет — const TOptional<FVector> CamLoc = GetCameraLocationFromWeakController();
445   Если (CamLoc.IsSet())
447     Объявляет — APawn* BestPawn = nullptr;
448     Объявляет — float BestDistance = FLT_MAX;
449     Перебор — for (APawn* TestPawn : GetPawnsInRange())
451       Объявляет — const float Distance = FVector::Distance(CamLoc.GetValue(), TestPawn->GetActorLocation());
452       Если (Distance < BestDistance)
454         Записывает в BestDistance значение Distance
455         Записывает в BestPawn значение TestPawn
458     Если (BestPawn)
460       Возвращает BestPawn
464 Возвращает nullptr
```

<a id="sym-356727"></a>

## UShallowWaterSubsystem::CreateRTs

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 467 · function

```
void UShallowWaterSubsystem::CreateRTs()
```

AST с фрагментами · строки 467–507

```
469 Если (Settings == nullptr)
471   Вызывает UE_LOGF(LogShallowWater, Warning, "ShallowWaterComponent: Null settings.")
475 Объявляет — int32 Resolution = Settings->ShallowWaterSimParameters.ResolutionMaxAxis;
477 Если (Resolution <= 0)
479   Вызывает UE_LOGF(LogShallowWater, Warning, "ShallowWaterComponent: Invalid Resolution Max Axis.  Defauling to 1x1 simulation.")
480   Записывает в Resolution значение 1
483 Записывает в NormalRT значение NewObject<UTextureRenderTarget2D>(this)
484 Вызывает check(NormalRT)
485 Записывает в NormalRT->RenderTargetFormat значение ETextureRenderTargetFormat::RTF_RGBA16f
486 Записывает в NormalRT->ClearColor значение FLinearColor(0.f,0.f,0.f,0.f)
487 Записывает в NormalRT->bAutoGenerateMips значение false
488 Записывает в NormalRT->bCanCreateUAV значение true
489 Вызывает NormalRT->InitAutoFormat(Resolution, Resolution)
490 Вызывает NormalRT->UpdateResourceImmediate(true)
492 Если (Settings->OutputVelocity)
494   Записывает в VelocityRT значение NewObject<UTextureRenderTarget2D>(this)
495   Вызывает check(VelocityRT)
496   Записывает в VelocityRT->RenderTargetFormat значение ETextureRenderTargetFormat::RTF_RG16f
497   Записывает в VelocityRT->ClearColor значение FLinearColor(0.f,0.f,0.f,0.f)
498   Записывает в VelocityRT->bAutoGenerateMips значение false
499   Записывает в VelocityRT->bCanCreateUAV значение true
500   Вызывает VelocityRT->InitAutoFormat(Resolution, Resolution)
501   Вызывает VelocityRT->UpdateResourceImmediate(true)
503 Иначе
505   Записывает в VelocityRT значение nullptr
```

<a id="sym-356728"></a>

## UShallowWaterSubsystem::InitializeParameters

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 509 · function

```
void UShallowWaterSubsystem::InitializeParameters()
```

AST с фрагментами · строки 509–545

```
511 Если (Settings == nullptr)
513   Вызывает UE_LOGF(LogShallowWater, Warning, "ShallowWaterComponent: Null settings.")
517 Если (ShallowWaterNiagaraSimulation)
519   Вызывает ShallowWaterNiagaraSimulation->SetVariableVec2(FName("WorldGridSize"), FVector2D(GetGridSize()))
520   Вызывает ShallowWaterNiagaraSimulation->SetVariableInt(FName("ResolutionMaxAxis"), GetGridResolution())
521   Вызывает ShallowWaterNiagaraSimulation->SetVariableTextureRenderTarget(Settings->NormalRTNiagaraName, NormalRT)
523   Вызывает ShallowWaterNiagaraSimulation->SetVariableTextureRenderTarget(Settings->VelocityRTNiagaraName, VelocityRT)
525   Вызывает ShallowWaterNiagaraSimulation->SetVariableBool(FName("UseBakedSim"), false)
527 Иначе
529   Вызывает UE_LOGF(LogShallowWater, Error, "ShallowWaterComponent: No simulation found on component.")
532 Если (MPC)
534   Вызывает UKismetMaterialLibrary::SetScalarParameterValue(this, MPC, Settings->WorldGridSizeMPCName, GetGridSize())
537   Вызывает UKismetMaterialLibrary::SetScalarParameterValue(this, MPC, Settings->ResolutionMaxAxisMPCName, GetGridResolution())
541 Иначе
543   Вызывает UE_LOGF(LogShallowWater, Warning, "ShallowWaterComponent: No valid MPC found in Project Settings - Water Advanced. The simulation will work but would show preview from the Niagara renderer only.")
```

<a id="sym-356729"></a>

## UShallowWaterSubsystem::UpdateGridMovement

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 547 · function

```
void UShallowWaterSubsystem::UpdateGridMovement()
```

AST · строки 547–667

```
549 Если (ShallowWaterNiagaraSimulation == nullptr)
551   Завершает вызов без значения
554 Объявляет — APawn* CursorPawn = GetTheMostRelevantPlayerPawn();
555 Если (CursorPawn == nullptr)
557   Завершает вызов без значения
560 Объявляет — const FVector CursorPawnLocation = CursorPawn->GetActorLocation();
568 Объявляет — float BestDistanceSqr = FLT_MAX;
569 Объявляет — TOptional<FVector> BestWaterLocation;
570 Объявляет — TWeakObjectPtr<AWaterBody> NewBestWaterBody;
572 Перебор — for (TWeakObjectPtr<AWaterBody> WeakWaterBody : LastOverlappingWaterBodies_Internal)
574   Если (const AWaterBody* WaterBody = WeakWaterBody.Get())
576     Объявляет — const TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> WaterInfo = WaterBody->GetWaterBodyComponent()->TryQueryWaterInfoClosestToWorldLocation( CursorPawnLocation, EWaterBodyQueryFlags::ComputeLocation);
579     Если (!WaterInfo.HasValue())
581       Переходит к следующей итерации — continue;
584     Объявляет — const FVector WaterLocation = WaterInfo.GetValue().GetWaterSurfaceLocation();
585     Объявляет — const float ds = FVector::DistSquared(WaterLocation, CursorPawnLocation);
586     Если (ds < BestDistanceSqr)
588       Записывает в BestDistanceSqr значение ds
589       Записывает в BestWaterLocation значение WaterLocation
590       Записывает в NewBestWaterBody значение WeakWaterBody
595 Если (!BestWaterLocation.IsSet())
597   Завершает вызов без значения
601 Объявляет — bool BestWaterBodyChanged = NewBestWaterBody != BestWaterBody;
602 Записывает в BestWaterBody значение NewBestWaterBody
604 Объявляет — const FVector ProjectedLocation = FVector(CursorPawnLocation.X, CursorPawnLocation.Y, 0);
605 Вызывает ShallowWaterNiagaraSimulation->SetWorldLocation(ProjectedLocation)
606 Вызывает ShallowWaterNiagaraSimulation->SetVariableFloat(FName("WaterHeightAtParent"), BestWaterLocation.GetValue().Z)
609 Объявляет — const float SecondsSinceCollision = GetWorld()->GetTimeSeconds() - LastTimeOverlappingAnyWaterBody;
610 Объявляет — const float SecondsUntilDestroyed = FMath::Max(0, GSWRemainActiveForSeconds - SecondsSinceCollision);
611 Вызывает ShallowWaterNiagaraSimulation->SetVariableFloat(FName("SecondsUntilDestroyed"), SecondsUntilDestroyed)
613 Вызывает ShallowWaterNiagaraSimulation->SetVariableBool(FName("UseDebugRender"), GSWDebugRender == 1)
615 Если (BestWaterBodyChanged && BestWaterBody != nullptr)
617   Объявляет — bool UseBakedSim = false;
619   Если (const UWaterBodyComponent* WaterBodyComp = BestWaterBody->GetWaterBodyComponent())
621     Если (WaterBodyComp->UseBakedSimulationForQueriesAndPhysics())
623       Объявляет — UBakedShallowWaterSimulationComponent* BakedSim = WaterBodyComp->GetBakedShallowWaterSimulation();
624       Объявляет — UTexture* BakedSimTex = Cast<UTexture>(BakedSim->BakedSimulationData->BakedTexture.Get());
626       Если (BakedSimTex != nullptr)
628         Вызывает ShallowWaterNiagaraSimulation->SetVariableVec3(FName("BakedWaterSimLocation"), BakedSim->BakedSimulationData->Position)
629         Вызывает ShallowWaterNiagaraSimulation->SetVariableVec2(FName("BakedWaterSimSize"), BakedSim->BakedSimulationData->Size)
630         Вызывает ShallowWaterNiagaraSimulation->SetVariableVec2(FName("BakedWaterSimRes"), FVector2D(BakedSim->BakedSimulationData->NumCells.X, BakedSim->BakedSimulationData->NumCells.Y))
632         Вызывает ShallowWaterNiagaraSimulation->SetVariableTexture(FName("BakedWaterSimTexture"), BakedSimTex)
634         Записывает в UseBakedSim значение true
639   Вызывает ShallowWaterNiagaraSimulation->SetVariableBool(FName("UseBakedSim"), UseBakedSim)
642   Объявляет — bool UseWaterInfoTexture = GSWUseWaterInfoTexture == 1;
643   Вызывает ShallowWaterNiagaraSimulation->SetVariableBool(FName("UseWaterInfoTexture"), UseWaterInfoTexture)
644   Если (UseWaterInfoTexture)
646     Вызывает TryGetOrWaitForWaterInfoTextureFromWaterBody(BestWaterBody.Get())
650 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
651   Если (GSWDrawWaterSurfaceProjection)
653     Вызывает DrawDebugLine(GetWorld(), CursorPawnLocation, BestWaterLocation.GetValue(), FColor::Yellow, false, 0.5f)
654     Вызывает DrawDebugPoint(GetWorld(), BestWaterLocation.GetValue(), 5.f, FColor::Yellow, false, 0.5f)
661 Если (MPC != nullptr)
663   Вызывает UKismetMaterialLibrary::SetVectorParameterValue(this, MPC, Settings->GridCenterMPCName, FLinearColor(PreviousProjectedLocation.X, PreviousProjectedLocation.Y, 0.f, 0.f))
666 Записывает в PreviousProjectedLocation значение ProjectedLocation
```

<a id="sym-356730"></a>

## UShallowWaterSubsystem::RegisterImpact

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 669 · function

```
void UShallowWaterSubsystem::RegisterImpact(FVector ImpactPosition,FVector ImpactVelocity,float ImpactRadius)
```

AST · строки 669–699

```
671 Если (ShallowWaterNiagaraSimulation == nullptr)
673   Завершает вызов без значения
676 Объявляет — FHitResult OutHit;
677 Вызывает GetWorld()->LineTraceSingleByChannel(OutHit, ImpactPosition + FVector(0,0,10.f), ImpactPosition + FVector(0,0,-10.f), GetImpactCollisionChannel())
679 Объявляет — AWaterBody* WaterBody = Cast<AWaterBody>(OutHit.GetActor());
680 Если (WaterBody == nullptr)
682   Завершает вызов без значения
684 Вызывает Tracker_Directs.Add(FShallowWaterCollisionTracker_Direct(GetWorld()->GetTimeSeconds(), GSWImpactTrackerActiveForSeconds, WaterBody))
686 Если (!ShallowWaterNiagaraSimulation->IsActive())
689   Объявляет — PendingImpact TmpImpact;
690   Записывает в TmpImpact.ImpactPosition значение ImpactPosition
691   Записывает в TmpImpact.ImpactVelocity значение ImpactVelocity
692   Записывает в TmpImpact.ImpactRadius значение ImpactRadius
693   Вызывает PendingImpacts.Add(TmpImpact)
695   Завершает вызов без значения
698 Вызывает WriteImpactToNDC(ImpactPosition, ImpactVelocity, ImpactRadius)
```

<a id="sym-356731"></a>

## UShallowWaterSubsystem::FlushPendingImpacts

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 703 · function

```
void UShallowWaterSubsystem::FlushPendingImpacts()
```

AST · строки 703–710

```
705 Перебор — for (PendingImpact CurrPendingImpact : PendingImpacts)
707   Вызывает WriteImpactToNDC(CurrPendingImpact.ImpactPosition, CurrPendingImpact.ImpactVelocity, CurrPendingImpact.ImpactRadius)
709 Вызывает PendingImpacts.Reset()
```

<a id="sym-356732"></a>

## UShallowWaterSubsystem::WriteImpactToNDC

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 712 · function

```
void UShallowWaterSubsystem::WriteImpactToNDC(FVector ImpactPosition,FVector ImpactVelocity,float ImpactRadius)
```

AST · строки 712–728

```
714 Объявляет — FNiagaraDataChannelSearchParameters SearchParams(ImpactPosition);
715 Объявляет — const UNiagaraDataChannelAsset* NDC = Settings->DefaultShallowWaterCollisionNDC.Get();
716 Если (NDC == nullptr)
718   Завершает вызов без значения
721 Если (UNiagaraDataChannelWriter* DCWriter = UNiagaraDataChannelLibrary::WriteToNiagaraDataChannel(ShallowWaterNiagaraSimulation, NDC, SearchParams, 1, false, true, true, TEXT("ShallowWaterWriteImpact")))
723   Объявляет — int32 Index = 0;
724   Вызывает DCWriter->WritePosition(TEXT("Position"), Index, ImpactPosition)
725   Вызывает DCWriter->WriteVector(TEXT("Velocity"), Index, ImpactVelocity)
726   Вызывает DCWriter->WriteFloat(TEXT("Radius"), Index, ImpactRadius)
```

<a id="sym-356733"></a>

## UShallowWaterSubsystem::SetWaterBodyMIDParameters

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 730 · function

```
void UShallowWaterSubsystem::SetWaterBodyMIDParameters(AWaterBody * WaterBody)
```

AST · строки 730–744

```
732 Если (WaterBody)
734   Если (IsShallowWaterInitialized())
736     Вызывает TryUpdateWaterBodyMIDParameters(WaterBody->GetWaterBodyComponent())
738   Иначе
741     Вызывает PendingWaterBodiesToSetMIDOnInitialize.AddUnique(WaterBody)
```

<a id="sym-356734"></a>

## UShallowWaterSubsystem::TryUpdateWaterBodyMIDParameters

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 746 · function

```
void UShallowWaterSubsystem::TryUpdateWaterBodyMIDParameters(UWaterBodyComponent * WaterBodyComponent)
```

AST · строки 746–773

```
748 Если (WaterBodyComponent == nullptr || WaterBodyComponentsWithProperMIDParameters.Contains(WaterBodyComponent))
751   Завершает вызов без значения
753 Вызывает WaterBodyComponentsWithProperMIDParameters.Add(WaterBodyComponent)
755 Если (UMaterialInstanceDynamic* WaterMID = WaterBodyComponent->GetWaterMaterialInstance(); WaterMID)
757   Вызывает WaterMID->SetTextureParameterValue(Settings->NormalRTMaterialName, NormalRT)
758   Вызывает WaterMID->SetTextureParameterValue(Settings->VelocityRTMaterialName, VelocityRT)
759   Вызывает WaterMID->SetScalarParameterValue(FName(TEXT("DEV_UseNewShallowWaterSubsystem")), 1.f)
761 Если (UMaterialInstanceDynamic* WaterMID = WaterBodyComponent->GetRiverToOceanTransitionMaterialInstance(); WaterMID)
763   Вызывает WaterMID->SetTextureParameterValue(Settings->NormalRTMaterialName, NormalRT)
764   Вызывает WaterMID->SetTextureParameterValue(Settings->VelocityRTMaterialName, VelocityRT)
765   Вызывает WaterMID->SetScalarParameterValue(FName(TEXT("DEV_UseNewShallowWaterSubsystem")), 1.f)
767 Если (UMaterialInstanceDynamic* WaterMID = WaterBodyComponent->GetRiverToLakeTransitionMaterialInstance(); WaterMID)
769   Вызывает WaterMID->SetTextureParameterValue(Settings->NormalRTMaterialName, NormalRT)
770   Вызывает WaterMID->SetTextureParameterValue(Settings->VelocityRTMaterialName, VelocityRT)
771   Вызывает WaterMID->SetScalarParameterValue(FName(TEXT("DEV_UseNewShallowWaterSubsystem")), 1.f)
```

<a id="sym-356735"></a>

## UShallowWaterSubsystem::RegisterPhysicsAssetProxiesDataAsset

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 775 · function

```
void UShallowWaterSubsystem::RegisterPhysicsAssetProxiesDataAsset(const UShallowWaterPhysicsAssetOverridesDataAsset * Proxies)
```

AST с фрагментами · строки 775–803

```
777 Если (Proxies == nullptr)
779   Вызывает UE_LOGF(LogShallowWater, Warning, "ShallowWaterComponent: UShallowWaterPhysicsAssetOverridesDataAsset is NULL.  No vehicle interaction will be possible.")
782 Иначе
782   Если (Proxies->Overrides.Num() <= 0)
784     Вызывает UE_LOGF(LogShallowWater, Warning, "ShallowWaterComponent: Input UShallowWaterPhysicsAssetOverridesDataAsset: %ls has 0 entries.  No additional vehicles will be supported.", *Proxies->GetName())
788 Перебор — for (const TTuple<FGameplayTag, FShallowWaterPhysicsAssetOverride>& Override : Proxies->Overrides)
790   Если (RegisteredPhysicsAssetProxies.Contains(Override.Key))
792     Вызывает UE_LOGF(LogShallowWater, Log, "Physics Asset Override in %ls is overwriting an existing Override. GameplayTag = %ls. This could be intended.", *Proxies->GetName(), *Override.Key.ToString())
796 Вызывает RegisteredPhysicsAssetProxies.Append(Proxies->Overrides)
798 Если (RegisteredPhysicsAssetProxies.Num() <= 0)
800   Вызывает UE_LOGF(LogShallowWater, Warning, "ShallowWaterComponent: RegisteredPhysicsAssetProxies has 0 entries.  No vehicle interaction will be possible.")
```

<a id="sym-356736"></a>

## UShallowWaterSubsystem::GetAllOverlappingWaterBodiesAndUpdateCollisionTrackers

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 805 · function

```
TSet<AWaterBody * > UShallowWaterSubsystem::GetAllOverlappingWaterBodiesAndUpdateCollisionTrackers()
```

AST · строки 805–811

```
807 Объявляет — TSet<AWaterBody*> Result = GetOverlappingWaterBodiesFromPawns();
808 Вызывает GetOverlappingWaterBodiesFromActorTrackersAndUpdate(Result)
809 Вызывает GetOverlappingWaterBodiesFromDirectTrackersAndUpdate(Result)
810 Возвращает Result
```

<a id="sym-356737"></a>

## UShallowWaterSubsystem::AddCollisionTrackerForActor

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 813 · function

```
void UShallowWaterSubsystem::AddCollisionTrackerForActor(AActor * CollisionTrackerActor,float MaxLifespan)
```

AST · строки 813–834

```
815 Если (CollisionTrackerActor == nullptr)
817   Завершает вызов без значения
820 Объявляет — bool bFound = false;
821 Перебор — for (FShallowWaterCollisionTracker_Actor& Tracker : Tracker_Actors)
823   Если (Tracker.CollisionActor == CollisionTrackerActor)
825     Записывает в Tracker.TimeSpawned значение GetWorld()->GetTimeSeconds()
826     Записывает в bFound значение true
827     Выходит из ближайшего цикла или switch — break;
830 Если (!bFound)
832   Вызывает Tracker_Actors.Add(FShallowWaterCollisionTracker_Actor(GetWorld()->GetTimeSeconds(), MaxLifespan, CollisionTrackerActor))
```

<a id="sym-356738"></a>

## UShallowWaterSubsystem::RemoveCollisionTrackerForActor

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 836 · function

```
void UShallowWaterSubsystem::RemoveCollisionTrackerForActor(AActor * CollisionTrackerActor)
```

AST · строки 836–850

```
838 Если (CollisionTrackerActor == nullptr)
840   Завершает вызов без значения
843 Цикл — for (int32 Index = Tracker_Actors.Num()-1; Index >= 0; Index--)
845   Если (Tracker_Actors[Index].CollisionActor == CollisionTrackerActor)
847     Вызывает Tracker_Actors.RemoveAt(Index)
```

<a id="sym-356739"></a>

## UShallowWaterSubsystem::GetOverlappingWaterBodiesFromPawns

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 852 · function

```
TSet<AWaterBody * > UShallowWaterSubsystem::GetOverlappingWaterBodiesFromPawns() const
```

AST · строки 852–869

```
854 Объявляет — TSet<AWaterBody*> Result;
855 Объявляет — TArray<APawn*> Pawns = GetPawnsInRange();
857 Объявляет — TSet<AActor*> OverlappingActors;
858 Объявляет — TSubclassOf<AActor> WaterBodyClass = AWaterBody::StaticClass();
860 Перебор — for (const APawn* Pawn : Pawns)
862   Вызывает Pawn->GetOverlappingActors(OverlappingActors, WaterBodyClass)
863   Перебор — for (AActor* WaterBody : OverlappingActors)
865     Вызывает Result.Add(CastChecked<AWaterBody>(WaterBody))
868 Возвращает Result
```

<a id="sym-356740"></a>

## UShallowWaterSubsystem::GetOverlappingWaterBodiesFromActorTrackersAndUpdate

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 871 · function

```
void UShallowWaterSubsystem::GetOverlappingWaterBodiesFromActorTrackersAndUpdate(TSet<AWaterBody * > & WaterBodies)
```

AST · строки 871–882

```
873 Цикл — for (int32 Index = Tracker_Actors.Num() - 1; Index >= 0; Index--)
875   Если (!Tracker_Actors[Index].IsValid(GetWorld()->GetTimeSeconds()))
877     Вызывает Tracker_Actors.RemoveAt(Index)
878     Переходит к следующей итерации — continue;
880   Вызывает Tracker_Actors[Index].GetOverlappingWaterBodies(WaterBodies)
```

<a id="sym-356741"></a>

## UShallowWaterSubsystem::GetOverlappingWaterBodiesFromDirectTrackersAndUpdate

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 884 · function

```
void UShallowWaterSubsystem::GetOverlappingWaterBodiesFromDirectTrackersAndUpdate(TSet<AWaterBody * > & WaterBodies)
```

AST · строки 884–898

```
886 Цикл — for (int32 Index = Tracker_Directs.Num() - 1; Index >= 0; Index--)
888   Если (!Tracker_Directs[Index].IsValid(GetWorld()->GetTimeSeconds()))
890     Вызывает Tracker_Directs.RemoveAt(Index)
891     Переходит к следующей итерации — continue;
893   Если (AWaterBody* WaterBody = Tracker_Directs[Index].GetOverlappingWaterBody())
895     Вызывает WaterBodies.Add(WaterBody)
```

<a id="sym-356742"></a>

## UShallowWaterSubsystem::UpdateOverlappingWaterBodiesHistory

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 900 · function

```
void UShallowWaterSubsystem::UpdateOverlappingWaterBodiesHistory(TArray<AWaterBody * > OverlappingWaterBodies)
```

AST · строки 900–911

```
902 Если (!OverlappingWaterBodies.IsEmpty())
904   Записывает в LastTimeOverlappingAnyWaterBody значение GetWorld()->GetTimeSeconds()
905   Вызывает LastOverlappingWaterBodies_Internal.Reset()
906   Перебор — for (AWaterBody* WaterBody : OverlappingWaterBodies)
908     Вызывает LastOverlappingWaterBodies_Internal.Add(WaterBody)
```

<a id="sym-356743"></a>

## UShallowWaterSubsystem::ShouldSimulateThisFrame

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 913 · function

```
bool UShallowWaterSubsystem::ShouldSimulateThisFrame() const
```

AST · строки 913–916

```
915 Возвращает (GetWorld()->GetTimeSeconds() - LastTimeOverlappingAnyWaterBody <= GSWRemainActiveForSeconds)
```

<a id="sym-356744"></a>

## UShallowWaterSubsystem::ClearTickCache

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 918 · function

```
void UShallowWaterSubsystem::ClearTickCache()
```

AST · строки 918–923

```
920 Записывает в bTickCacheValid значение false
921 Записывает в CachedCursorPawn значение nullptr
922 Вызывает CachedPawnsInRange.Reset()
```

<a id="sym-356745"></a>

## UShallowWaterSubsystem::UpdateActivePawns

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 925 · function

```
int32 UShallowWaterSubsystem::UpdateActivePawns()
```

AST · строки 925–1013

```
927 Записывает в bTickCacheValid значение false
929 Записывает в CachedCursorPawn значение GetTheMostRelevantPlayerPawn()
930 Если (CachedCursorPawn == nullptr)
932   Вызывает ActivePawns.Empty()
933   Возвращает 0
936 Объявляет — FVector CursorPawnLocation = CachedCursorPawn->GetActorLocation();
939 Объявляет — TArray<APawn*> ValidActivePawns;
940 Вызывает ValidActivePawns.Reserve(ActivePawns.Num())
942 Объявляет — FVector::FReal DistanceSquared = FMath::Square(GetColliderMaxRange());
944 Вызывает ActivePawns.RemoveAll([&](TWeakObjectPtr<APawn> WeakPawn) { APawn* Pawn = WeakPawn.Get(); if (Pawn && (Pawn->GetActorLocation() - CursorPawnLocation).SquaredLength() <= DistanceSquared) { // Add to valid list if it's within range ValidActivePawns.Add(Pawn); return false; } // Remove from weak pointer list return true; })
958 Записывает в CachedPawnsInRange значение GetPawnsInRange(CursorPawnLocation, false)
960 Объявляет — const int32 SlotsLeft = Settings->MaxActivePawnNum - ValidActivePawns.Num();
961 Объявляет — int32 NewPawnsAdded = 0;
962 Если (SlotsLeft > 0)
965   Объявляет — TArray<APawn*> RelevantPawns = CachedPawnsInRange;
968   Вызывает RelevantPawns.RemoveAllSwap([&](APawn* Pawn) { return ValidActivePawns.Contains(Pawn); }, EAllowShrinking::No)
974   Вызывает RelevantPawns.Sort([CursorPawnLocation] (const APawn& Left, const APawn& Right) { // Compare 3D distance since the other player right above you, although might be pretty far away, are going to drop on your face fast // Thus prioritized over the player in water but a little further away return (Left.GetActorLocation() - CursorPawnLocation).SquaredLength() < (Right.GetActorLocation() - CursorPawnLocation).SquaredLength(); })
982   Записывает в NewPawnsAdded значение FMath::Min(SlotsLeft, RelevantPawns.Num())
983   Цикл — for (int32 Index = 0; Index < NewPawnsAdded; Index++)
986     Вызывает ActivePawns.Add(RelevantPawns[Index])
987     Вызывает ValidActivePawns.Add(RelevantPawns[Index])
990   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
991     Если (Settings->bVisualizeActivePawn)
999 Перебор — for (APawn* PawnPtr : ValidActivePawns)
1001   Объявляет — TOptional<FShallowWaterCollisionContext> Context = GetCollisionContextFromPawn(PawnPtr);
1002   Если (Context.IsSet())
1005     Вызывает PendingContexts.AddUnique(Context.GetValue())
1010 Записывает в bTickCacheValid значение true
1012 Возвращает NewPawnsAdded
```

<a id="sym-356746"></a>

## UShallowWaterSubsystem::UpdateActivePawns::__anonbb8990aa0302

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 945 · function

```
UShallowWaterSubsystem::UpdateActivePawns::__anonbb8990aa0302(TWeakObjectPtr<APawn> WeakPawn)
```

Лямбда AST · строки 945–955

```
944 Захват лямбды — [&]
946 Объявляет — APawn* Pawn = WeakPawn.Get();
947 Если (Pawn && (Pawn->GetActorLocation() - CursorPawnLocation).SquaredLength() <= DistanceSquared)
950   Вызывает ValidActivePawns.Add(Pawn)
951   Возвращает false
954 Возвращает true
```

<a id="sym-356747"></a>

## UShallowWaterSubsystem::UpdateActivePawns::__anonbb8990aa0402

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 969 · function

```
UShallowWaterSubsystem::UpdateActivePawns::__anonbb8990aa0402(APawn* Pawn)
```

Лямбда AST · строки 969–971

```
968 Захват лямбды — [&]
970 Возвращает ValidActivePawns.Contains(Pawn)
```

<a id="sym-356748"></a>

## UShallowWaterSubsystem::UpdateActivePawns::__anonbb8990aa0502

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 975 · function

```
UShallowWaterSubsystem::UpdateActivePawns::__anonbb8990aa0502(const APawn& Left, const APawn& Right)
```

Лямбда AST · строки 975–980

```
974 Захват лямбды — [CursorPawnLocation]
978 Возвращает (Left.GetActorLocation() - CursorPawnLocation).SquaredLength() < (Right.GetActorLocation() - CursorPawnLocation).SquaredLength()
```

<a id="sym-356749"></a>

## UShallowWaterSubsystem::GetCollisionContextFromPawn

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1015 · function

```
TOptional<FShallowWaterCollisionContext> UShallowWaterSubsystem::GetCollisionContextFromPawn(APawn * InPawn) const
```

AST · строки 1015–1033

```
1017 Объявляет — TOptional<FShallowWaterCollisionContext> Result;
1018 Объявляет — USkeletalMeshComponent* Component = nullptr;
1019 Объявляет — const ACharacter* Character = Cast<ACharacter>(InPawn);
1020 Если (Character)
1022   Записывает в Component значение Character->GetMesh()
1024 Иначе
1026   Записывает в Component значение InPawn->GetComponentByClass<USkeletalMeshComponent>()
1028 Если (Component)
1030   Записывает в Result значение FShallowWaterCollisionContext(EShallowWaterCollisionContextType::Pawn, Component)
1032 Возвращает Result
```

<a id="sym-356750"></a>

## UShallowWaterSubsystem::CleanUpVehicleCollisionProxies

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1035 · function

```
void UShallowWaterSubsystem::CleanUpVehicleCollisionProxies()
```

AST · строки 1035–1052

```
1037 Объявляет — TArray<TTuple<const FShallowWaterCollisionContext, USkeletalMeshComponent*>> EntriesToRemove;
1038 Перебор — for (TTuple<const FShallowWaterCollisionContext, USkeletalMeshComponent*> Entry : VehicleCollisionProxies)
1042   Если ( Entry.Key.WeakComponent.Get() == nullptr || Entry.Value == nullptr || Entry.Value->IsBeingDestroyed())
1045     Вызывает EntriesToRemove.Add(Entry)
1048 Перебор — for (TTuple<const FShallowWaterCollisionContext, USkeletalMeshComponent*> Entry : EntriesToRemove)
1050   Вызывает DisableCollisionForVehicle(Entry.Key)
```

<a id="sym-356751"></a>

## UShallowWaterSubsystem::UpdateCollisionForPendingContexts

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1054 · function

```
void UShallowWaterSubsystem::UpdateCollisionForPendingContexts()
```

AST · строки 1054–1078

```
1056 Вызывает CleanUpVehicleCollisionProxies()
1059 Перебор — for (const FShallowWaterCollisionContext& Context : PreviousContexts)
1061   Если (!PendingContexts.Contains(Context))
1063     Вызывает DisableCollisionForContext(Context)
1068 Перебор — for (const FShallowWaterCollisionContext& Context : PendingContexts)
1070   Если (!PreviousContexts.Contains(Context))
1072     Вызывает EnableCollisionForContext(Context)
1076 Записывает в PreviousContexts значение PendingContexts
1077 Вызывает PendingContexts.Reset()
```

<a id="sym-356752"></a>

## UShallowWaterSubsystem::EnableCollisionForContext

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1080 · function

```
void UShallowWaterSubsystem::EnableCollisionForContext(const FShallowWaterCollisionContext & Context)
```

AST · строки 1080–1169

```
1082 Объявляет — USkeletalMeshComponent* Component = Context.WeakComponent.Get();
1083 Если (Component == nullptr)
1085   Вызывает UE_LOGF(LogShallowWater, Warning, "EnableCollisionForContext() - Context Component is nullptr")
1086   Завершает вызов без значения
1088 Выбор ветви — switch (Context.Type)
1090   Ветка EShallowWaterCollisionContextType::Pawn
1092     Вызывает Component->ComponentTags.AddUnique(ColliderComponentTag)
1093     Выходит из ближайшего цикла или switch — break;
1095   Ветка EShallowWaterCollisionContextType::Vehicle
1098     Объявляет — const FString BaseName = TEXT("FluidsimCollisionProxy");
1099     Объявляет — const FName CompName = MakeUniqueObjectName(this, USkeletalMeshComponent::StaticClass(), FName(*BaseName));
1100     Объявляет — USkeletalMeshComponent* ProxyComp = NewObject<USkeletalMeshComponent>(Component->GetOwner(), USkeletalMeshComponent::StaticClass(), CompName);
1101     Вызывает ProxyComp->SetSkeletalMeshAsset(Component->GetSkeletalMeshAsset())
1106     Объявляет — UPhysicsAsset* PhysicsAssetOverride = nullptr;
1107     Объявляет — bool IsSet = false;
1108     Если (!RegisteredPhysicsAssetProxies.IsEmpty())
1110       Объявляет — const FGameplayTagContainer VehicleTags = GetVehicleTags(Context);
1112       Объявляет — const FShallowWaterPhysicsAssetOverride* FoundOverride = nullptr;
1113       Перебор — for (FGameplayTag Tag : VehicleTags)
1115         Записывает в FoundOverride значение RegisteredPhysicsAssetProxies.Find(Tag)
1116         Если (FoundOverride)
1118           Выходит из ближайшего цикла или switch — break;
1121       Если (FoundOverride)
1123         Записывает в IsSet значение true
1125         Объявляет — TSoftObjectPtr<UPhysicsAsset> TmpPhysicsAsset = FoundOverride->PhysicsAsset;
1127         Вызывает UAssetManager::GetStreamableManager().RequestAsyncLoad(TmpPhysicsAsset.ToSoftObjectPath(), FStreamableDelegate::CreateWeakLambda(this, [this, TmpPhysicsAsset, ProxyComp, Context, Component]() { USkeletalMeshComponent* ContextComponent = Context.WeakComponent.Get(); if (ContextComponent && ContextComponent->GetOwner() && TmpPhysicsAsset.IsValid()) { UPhysicsAsset* PhysicsAssetOverride = TmpPhysicsAsset.Get(); ProxyComp->SetPhysicsAsset(PhysicsAssetOverride); ProxyComp->ComponentTags.AddUnique(ColliderComponentTag); ProxyComp->SetupAttachment(ContextComponent->GetOwner()->GetRootComponent()); ProxyComp->SetWorldTransform(ContextComponent->GetComponentTransform()); ProxyComp->SetLeaderPoseComponent(ContextComponent); ProxyComp->SetVisibility(false); ProxyComp->SetCollisionEnabled(ECollisionEnabled::NoCollision); ProxyComp->RegisterComponent(); VehicleCollisionProxies.Add(Context, ProxyComp); } }) )
1152     Если (!IsSet)
1154       Если (GSWUseFullVehiclePhysicsAssets)
1156         Вызывает Component->ComponentTags.AddUnique(ColliderComponentTag)
1158       Иначе
1160         Вызывает UE_LOGF(LogShallowWater, Warning, "EnableCollisionForContext() - Vehicle will not have collisions because no physics asset override was found")
1163     Выходит из ближайшего цикла или switch — break;
1166   Ветка default
1167     Операция — ;
```

<a id="sym-356753"></a>

## UShallowWaterSubsystem::EnableCollisionForContext::__anonbb8990aa0602

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1129 · function

```
UShallowWaterSubsystem::EnableCollisionForContext::__anonbb8990aa0602()
```

Лямбда AST · строки 1129–1148

```
1128 Захват лямбды — [this, TmpPhysicsAsset, ProxyComp, Context, Component]
1130 Объявляет — USkeletalMeshComponent* ContextComponent = Context.WeakComponent.Get();
1131 Если (ContextComponent && ContextComponent->GetOwner() && TmpPhysicsAsset.IsValid())
1133   Объявляет — UPhysicsAsset* PhysicsAssetOverride = TmpPhysicsAsset.Get();
1135   Вызывает ProxyComp->SetPhysicsAsset(PhysicsAssetOverride)
1137   Вызывает ProxyComp->ComponentTags.AddUnique(ColliderComponentTag)
1139   Вызывает ProxyComp->SetupAttachment(ContextComponent->GetOwner()->GetRootComponent())
1140   Вызывает ProxyComp->SetWorldTransform(ContextComponent->GetComponentTransform())
1141   Вызывает ProxyComp->SetLeaderPoseComponent(ContextComponent)
1142   Вызывает ProxyComp->SetVisibility(false)
1143   Вызывает ProxyComp->SetCollisionEnabled(ECollisionEnabled::NoCollision)
1144   Вызывает ProxyComp->RegisterComponent()
1146   Вызывает VehicleCollisionProxies.Add(Context, ProxyComp)
```

<a id="sym-356754"></a>

## UShallowWaterSubsystem::DisableCollisionForContext

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1171 · function

```
void UShallowWaterSubsystem::DisableCollisionForContext(const FShallowWaterCollisionContext & Context)
```

AST · строки 1171–1203

```
1173 Если (!Context.IsValidAndAlive())
1175   Выбор ветви — switch (Context.Type)
1177     Ветка EShallowWaterCollisionContextType::Pawn
1178       Выходит из ближайшего цикла или switch — break;
1179     Ветка EShallowWaterCollisionContextType::Vehicle
1180       Вызывает DisableCollisionForVehicle(Context)
1181       Выходит из ближайшего цикла или switch — break;
1182     Ветка default
1183       Операция — ;
1186   Завершает вызов без значения
1189 Выбор ветви — switch (Context.Type)
1191   Ветка EShallowWaterCollisionContextType::Pawn
1192     Если (USkeletalMeshComponent* Component = Context.WeakComponent.Get())
1194       Вызывает Component->ComponentTags.Remove(ColliderComponentTag)
1196     Выходит из ближайшего цикла или switch — break;
1197   Ветка EShallowWaterCollisionContextType::Vehicle
1198     Вызывает DisableCollisionForVehicle(Context)
1199     Выходит из ближайшего цикла или switch — break;
1200   Ветка default
1201     Операция — ;
```

<a id="sym-356755"></a>

## UShallowWaterSubsystem::DisableCollisionForVehicle

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1205 · function

```
void UShallowWaterSubsystem::DisableCollisionForVehicle(const FShallowWaterCollisionContext & Context)
```

AST · строки 1205–1224

```
1207 Если (Context.Type != EShallowWaterCollisionContextType::Vehicle)
1209   Завершает вызов без значения
1212 Объявляет — TObjectPtr<USkeletalMeshComponent>* ProxyPointer = VehicleCollisionProxies.Find(Context);
1213 Если (ProxyPointer == nullptr)
1215   Завершает вызов без значения
1218 Объявляет — USkeletalMeshComponent* Proxy = ToRawPtr(*ProxyPointer);
1219 Если (Proxy && !Proxy->IsBeingDestroyed())
1221   Вызывает Proxy->DestroyComponent()
1223 Вызывает VehicleCollisionProxies.Remove(Context)
```

<a id="sym-356756"></a>

## UShallowWaterSubsystem::GetColliderMaxRange

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1226 · function

```
float UShallowWaterSubsystem::GetColliderMaxRange() const
```

AST · строки 1226–1229

```
1228 Возвращает GetGridSize() * 0.5f
```

<a id="sym-356757"></a>

## UShallowWaterSubsystem::GetPawnsInRange

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1231 · function

```
TArray<APawn * > UShallowWaterSubsystem::GetPawnsInRange(const bool bShouldSortBySignificance) const
```

AST · строки 1231–1265

```
1233 Если (bTickCacheValid && !bShouldSortBySignificance)
1235   Возвращает CachedPawnsInRange
1238 Объявляет — const APlayerController* Controller = WeakPlayerController.Get();
1239 Объявляет — APawn* CursorPawn = nullptr;
1240 Если (Controller)
1242   Записывает в CursorPawn значение GetNonSpectatorPawnFromWeakController()
1245 Объявляет — FVector ObservingLocation;
1246 Если (CursorPawn)
1248   Записывает в ObservingLocation значение CursorPawn->GetActorLocation()
1250 Иначе
1252   Объявляет — TOptional<FVector> CamLoc = GetCameraLocationFromWeakController();
1253   Если (CamLoc.IsSet())
1255     Записывает в ObservingLocation значение CamLoc.GetValue()
1257   Иначе
1260     Возвращает TArray<APawn*>()
1264 Возвращает GetPawnsInRange(ObservingLocation, bShouldSortBySignificance)
```

<a id="sym-356758"></a>

## UShallowWaterSubsystem::GetPawnsInRange

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1267 · function

```
TArray<APawn * > UShallowWaterSubsystem::GetPawnsInRange(const FVector ObservingLocation,const bool bShouldSortBySignificance) const
```

AST · строки 1267–1291

```
1269 Объявляет — UWorld* World = GetWorld();
1271 Объявляет — FVector::FReal DistanceSquared = FMath::Square(GetColliderMaxRange());
1272 Объявляет — TArray<APawn*> Results;
1273 Цикл — for (TActorIterator<APawn> It(World, APawn::StaticClass()); It; ++It)
1275   Объявляет — APawn *Pawn = *It;
1276   Если ((ObservingLocation - Pawn->GetActorLocation()).SquaredLength() <= DistanceSquared)
1278     Вызывает Results.Add(Pawn)
1282 Если (bShouldSortBySignificance)
1284   Вызывает Results.Sort([ObservingLocation](APawn& PawnA, APawn& PawnB) { return (ObservingLocation - PawnA.GetActorLocation()).SquaredLength() < (ObservingLocation - PawnB.GetActorLocation()).SquaredLength(); })
1290 Возвращает Results
```

<a id="sym-356759"></a>

## UShallowWaterSubsystem::GetPawnsInRange::__anonbb8990aa0702

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1285 · function

```
UShallowWaterSubsystem::GetPawnsInRange::__anonbb8990aa0702(APawn& PawnA, APawn& PawnB)
```

Лямбда AST · строки 1285–1287

```
1284 Захват лямбды — [ObservingLocation]
1286 Возвращает (ObservingLocation - PawnA.GetActorLocation()).SquaredLength() < (ObservingLocation - PawnB.GetActorLocation()).SquaredLength()
```

<a id="sym-356760"></a>

## UShallowWaterSubsystem::SetSimParametersForWaterZone

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1293 · function

```
void UShallowWaterSubsystem::SetSimParametersForWaterZone(AWaterZone * WaterZone)
```

AST · строки 1293–1307

```
1296 Объявляет — const int32 PlayerIndex = 0;
1297 Объявляет — FVector ZoneLocation;
1298 Вызывает WaterZone->GetDynamicWaterInfoCenter(PlayerIndex, ZoneLocation)
1300 Объявляет — const FVector2D ZoneExtent = FVector2D(WaterZone->GetDynamicWaterInfoExtent());
1301 Объявляет — const FVector2D WaterHeightExtents = FVector2D(WaterZone->GetWaterHeightExtents());
1302 Объявляет — const float GroundZMin = WaterZone->GetGroundZMin();
1304 Вызывает ShallowWaterNiagaraSimulation->SetVariableVec2(FName("WaterZoneLocation"), FVector2D(ZoneLocation))
1305 Вызывает ShallowWaterNiagaraSimulation->SetVariableVec2(FName("WaterZoneExtent"), ZoneExtent)
1306 Вызывает ShallowWaterNiagaraSimulation->SetVariableInt(FName("WaterZoneIdx"), WaterZone->GetWaterZoneIndex())
```

<a id="sym-356761"></a>

## UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBody

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1309 · function

```
bool UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBody(AWaterBody * CurrentWaterBody)
```

AST · строки 1309–1343

```
1311 Если (const UWaterBodyComponent* WaterBodyComp = CurrentWaterBody->GetWaterBodyComponent())
1313   Если (AWaterZone* WaterZone = WaterBodyComp->GetWaterZone())
1315     Объявляет — const TObjectPtr<UTextureRenderTarget2DArray> NewWaterInfoTexture = WaterZone->WaterInfoTextureArray;
1317     Если (NewWaterInfoTexture == nullptr)
1319       Вызывает WaterZone->GetOnWaterInfoTextureArrayCreated().RemoveDynamic(this, &UShallowWaterSubsystem::OnWaterInfoTextureArrayCreated)
1320       Вызывает WaterZone->GetOnWaterInfoTextureArrayCreated().AddDynamic(this, &UShallowWaterSubsystem::OnWaterInfoTextureArrayCreated)
1322     Иначе
1324       Вызывает OnWaterInfoTextureArrayCreated(NewWaterInfoTexture)
1327     Если (ShallowWaterNiagaraSimulation)
1329       Вызывает SetSimParametersForWaterZone(WaterZone)
1331     Иначе
1333       Вызывает ensureMsgf(false, TEXT("UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBodies was called with NULL ShallowWaterNiagaraSimulation"))
1334       Возвращает false
1338     Возвращает true
1342 Возвращает false
```

<a id="sym-356762"></a>

## UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBodies

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1345 · function

```
void UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBodies(TSet<AWaterBody * > CurrentWaterBodies)
```

AST · строки 1345–1380

```
1347 Перебор — for (const AWaterBody* CurrentWaterBody : CurrentWaterBodies)
1349   Если (const UWaterBodyComponent* WaterBodyComp = CurrentWaterBody->GetWaterBodyComponent())
1351     Если (AWaterZone* WaterZone = WaterBodyComp->GetWaterZone())
1353       Объявляет — const TObjectPtr<UTextureRenderTarget2DArray> NewWaterInfoTexture = WaterZone->WaterInfoTextureArray;
1355       Если (NewWaterInfoTexture == nullptr)
1357         Вызывает WaterZone->GetOnWaterInfoTextureArrayCreated().RemoveDynamic(this, &UShallowWaterSubsystem::OnWaterInfoTextureArrayCreated)
1358         Вызывает WaterZone->GetOnWaterInfoTextureArrayCreated().AddDynamic(this, &UShallowWaterSubsystem::OnWaterInfoTextureArrayCreated)
1360       Иначе
1362         Вызывает OnWaterInfoTextureArrayCreated(NewWaterInfoTexture)
1365       Если (ShallowWaterNiagaraSimulation)
1367         Вызывает SetSimParametersForWaterZone(WaterZone)
1369       Иначе
1371         Вызывает ensureMsgf(false, TEXT("UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBodies was called with NULL ShallowWaterNiagaraSimulation"))
1372         Завершает вызов без значения
1376       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-356763"></a>

## UShallowWaterSubsystem::OnWaterInfoTextureArrayCreated

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1382 · function

```
void UShallowWaterSubsystem::OnWaterInfoTextureArrayCreated(const UTextureRenderTarget2DArray * InWaterInfoTexture)
```

AST · строки 1382–1406

```
1384 Если (InWaterInfoTexture == nullptr)
1386   Вызывает ensureMsgf(false, TEXT("UShallowWaterSubsystem::OnWaterInfoTextureCreated was called with NULL WaterInfoTexture"))
1387   Завершает вызов без значения
1389 Записывает в WaterInfoTexture значение InWaterInfoTexture
1390 Если (ShallowWaterNiagaraSimulation)
1392   Объявляет — UTexture* WITTextureArray = Cast<UTexture>(const_cast<UTextureRenderTarget2DArray*>(WaterInfoTexture.Get()));
1393   Если (WITTextureArray == nullptr)
1395     Вызывает ensureMsgf(false, TEXT("UShallowWaterSubsystem::OnWaterInfoTextureCreated was called with Water Info Texture that isn't valid"))
1396     Завершает вызов без значения
1399   Вызывает ShallowWaterNiagaraSimulation->SetVariableTexture(FName("WaterInfoTexture"), WITTextureArray)
1401 Иначе
1403   Вызывает ensureMsgf(false, TEXT("UShallowWaterSubsystem::OnWaterInfoTextureCreated was called with NULL ShallowWaterNiagaraSimulation"))
1404   Завершает вызов без значения
```

<a id="sym-356764"></a>

## UShallowWaterSubsystem::OnLocalPlayerControllerBecomesValid

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1408 · function

```
void UShallowWaterSubsystem::OnLocalPlayerControllerBecomesValid(APlayerController * InPlayerController)
```

AST с фрагментами · строки 1408–1424

```
1410 Если (InPlayerController == nullptr)
1412   Вызывает UE_LOGF(LogShallowWater, Log, "OnLocalPlayerControllerBecomesValid() returned nullptr")
1416 Вызывает UE_LOGF(LogShallowWater, Log, "OnLocalPlayerControllerBecomesValid() returned PC: %ls", *InPlayerController->GetFullName())
1417 Записывает в WeakPlayerController значение InPlayerController
1418 Если (APawn* const Pawn = InPlayerController->GetPawn())
1420   Вызывает OnLocalPlayerPawnBecomesValid(nullptr, Pawn)
1422 Вызывает InPlayerController->OnPossessedPawnChanged.RemoveDynamic(this, &ThisClass::OnLocalPlayerPawnBecomesValid)
1423 Вызывает InPlayerController->OnPossessedPawnChanged.AddDynamic(this, &ThisClass::OnLocalPlayerPawnBecomesValid)
```

<a id="sym-356765"></a>

## UShallowWaterSubsystem::OnLocalPlayerPawnBecomesValid

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/ShallowWaterSubsystem.cpp, строка 1426 · function

```
void UShallowWaterSubsystem::OnLocalPlayerPawnBecomesValid(APawn * OldPawn,APawn * NewPawn)
```

AST с фрагментами · строки 1426–1444

```
1428 Если (NewPawn == nullptr)
1430   Вызывает UE_LOGF(LogShallowWater, Log, "OnLocalPlayerPawnBecomesValid() returned nullptr")
1434 Вызывает UE_LOGF(LogShallowWater, Log, "OnLocalPlayerPawnBecomesValid() returned Pawn: %ls", *NewPawn->GetFullName())
1436 Если (!IsShallowWaterInitialized())
1438   Вызывает InitializeShallowWater()
1440 Иначе
1442   Вызывает UE_LOGF(LogShallowWater, Log, "OnLocalPlayerPawnBecomesValid called but subsystem is already initialized.")
```

<a id="sym-356766"></a>

## FWaterAdvancedModule::StartupModule

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/WaterAdvanced.cpp, строка 15 · function

```
void FWaterAdvancedModule::StartupModule()
```

AST · строки 15–27

```
18 Ветка препроцессора — #if WITH_EDITOR
19   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
21   Вызывает PropertyModule.RegisterCustomClassLayout( UShallowWaterRiverComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FShallowWaterRiverDetails::MakeInstance))
25 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("WaterAdvanced"))->GetBaseDir(), TEXT("Shaders"));
26 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/Experimental/WaterAdvanced"), PluginShaderDir)
```

<a id="sym-356767"></a>

## FWaterAdvancedModule::ShutdownModule

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Private/WaterAdvanced.cpp, строка 29 · function

```
void FWaterAdvancedModule::ShutdownModule()
```

AST · строки 29–33

```
30 Пустое тело функции.
```

<a id="sym-356768"></a>

## UBasicShallowWaterSubsystem::UBasicShallowWaterSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/BasicShallowWaterSubsystem.h, строка 17 · prototype

```
UE_API UBasicShallowWaterSubsystem::UBasicShallowWaterSubsystem()
```

[Разбор связанной реализации](symbols-0357.md#sym-356663)

<a id="sym-356769"></a>

## UBasicShallowWaterSubsystem::ShouldCreateSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/BasicShallowWaterSubsystem.h, строка 19 · prototype

```
UE_API bool UBasicShallowWaterSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356664)

<a id="sym-356770"></a>

## UBasicShallowWaterSubsystem::IsShallowWaterAllowedToInitialize

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/BasicShallowWaterSubsystem.h, строка 20 · prototype

```
UE_API bool UBasicShallowWaterSubsystem::IsShallowWaterAllowedToInitialize() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356665)

<a id="sym-356771"></a>

## UFFTOceanPatchSubsystem::UFFTOceanPatchSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/FFTOceanPatchSubsystem.h, строка 20 · prototype

```
UE_API UFFTOceanPatchSubsystem::UFFTOceanPatchSubsystem()
```

[Разбор связанной реализации](symbols-0357.md#sym-356666)

<a id="sym-356772"></a>

## UFFTOceanPatchSubsystem::ShouldCreateSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/FFTOceanPatchSubsystem.h, строка 22 · prototype

```
UE_API bool UFFTOceanPatchSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356667)

<a id="sym-356773"></a>

## UFFTOceanPatchSubsystem::PostInitialize

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/FFTOceanPatchSubsystem.h, строка 23 · prototype

```
UE_API void UFFTOceanPatchSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0357.md#sym-356668)

<a id="sym-356774"></a>

## UFFTOceanPatchSubsystem::GetStatId

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/FFTOceanPatchSubsystem.h, строка 24 · prototype

```
UE_API TStatId UFFTOceanPatchSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356670)

<a id="sym-356775"></a>

## UFFTOceanPatchSubsystem::GetOceanNormalRT

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/FFTOceanPatchSubsystem.h, строка 26 · prototype

```
UE_API TObjectPtr<UTextureRenderTarget2D> UFFTOceanPatchSubsystem::GetOceanNormalRT(UWorld * World)
```

[Разбор связанной реализации](symbols-0357.md#sym-356671)

<a id="sym-356776"></a>

## UFFTOceanPatchSubsystem::GetOceanSystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/FFTOceanPatchSubsystem.h, строка 27 · function

```
TObjectPtr<UNiagaraComponent> UFFTOceanPatchSubsystem::GetOceanSystem()
```

AST · строки 27–27

```
27 Возвращает FFTOceanSystem
```

<a id="sym-356777"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterCommon.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogShallowWater,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-356778"></a>

## UShallowWaterRiverComponent::PostLoad

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 161 · prototype

```
UE_API void UShallowWaterRiverComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0357.md#sym-356677)

<a id="sym-356779"></a>

## UShallowWaterRiverComponent::TickComponent

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 163 · prototype

```
UE_API void UShallowWaterRiverComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0357.md#sym-356678)

<a id="sym-356780"></a>

## UShallowWaterRiverComponent::BeginPlay

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 164 · prototype

```
UE_API void UShallowWaterRiverComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0357.md#sym-356679)

<a id="sym-356781"></a>

## UShallowWaterRiverComponent::OnUnregister

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 166 · prototype

```
UE_API void UShallowWaterRiverComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0357.md#sym-356680)

<a id="sym-356782"></a>

## UShallowWaterRiverComponent::UpdateRenderState

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 168 · prototype

```
UE_API void UShallowWaterRiverComponent::UpdateRenderState()
```

[Разбор связанной реализации](symbols-0357.md#sym-356694)

<a id="sym-356783"></a>

## UShallowWaterRiverComponent::SetWaterMIDParameters

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 170 · prototype

```
UE_API void UShallowWaterRiverComponent::SetWaterMIDParameters(UMaterialInstanceDynamic * WaterMID)
```

[Разбор связанной реализации](symbols-0357.md#sym-356695)

<a id="sym-356784"></a>

## UShallowWaterRiverComponent::Rebuild

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 173 · prototype

```
UE_API void UShallowWaterRiverComponent::Rebuild()
```

[Разбор связанной реализации](symbols-0357.md#sym-356682)

<a id="sym-356785"></a>

## UShallowWaterRiverComponent::AddActorsToRawArray

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 175 · prototype

```
UE_API void UShallowWaterRiverComponent::AddActorsToRawArray(const TArray<TSoftObjectPtr<AActor>> & ActorsArray,TArray<AActor * > & BottomContourActorsRawPtr)
```

[Разбор связанной реализации](symbols-0357.md#sym-356684)

<a id="sym-356786"></a>

## UShallowWaterRiverComponent::AddTaggedActorsToArray

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 177 · prototype

```
UE_API void UShallowWaterRiverComponent::AddTaggedActorsToArray(TArray<FName> & TagsToUse,TArray<AActor * > & BottomContourActorsRawPtr)
```

[Разбор связанной реализации](symbols-0357.md#sym-356686)

<a id="sym-356787"></a>

## UShallowWaterRiverComponent::Bake

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 179 · prototype

```
UE_API void UShallowWaterRiverComponent::Bake()
```

[Разбор связанной реализации](symbols-0357.md#sym-356689)

<a id="sym-356788"></a>

## UShallowWaterRiverComponent::InitializeVirtualTexture

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 181 · prototype

```
UE_API void UShallowWaterRiverComponent::InitializeVirtualTexture(TObjectPtr<UTexture2D> InTexture)
```

[Разбор связанной реализации](symbols-0357.md#sym-356690)

<a id="sym-356789"></a>

## UShallowWaterRiverComponent::PostEditChangeProperty

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 183 · prototype

```
UE_API void UShallowWaterRiverComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0357.md#sym-356681)

<a id="sym-356790"></a>

## UShallowWaterRiverComponent::OnWaterInfoTextureArrayCreated

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 186 · prototype

```
UE_API void UShallowWaterRiverComponent::OnWaterInfoTextureArrayCreated(const UTextureRenderTarget2DArray * InWaterInfoTexture)
```

[Разбор связанной реализации](symbols-0357.md#sym-356692)

<a id="sym-356791"></a>

## UShallowWaterRiverComponent::ShouldDisableCPUThrottling

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 188 · function

```
bool UShallowWaterRiverComponent::ShouldDisableCPUThrottling()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 188–188

```
188 Возвращает true
```

<a id="sym-356792"></a>

## UShallowWaterRiverComponent::SetPaused

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 192 · prototype

```
UE_API void UShallowWaterRiverComponent::SetPaused(bool Pause)
```

[Разбор связанной реализации](symbols-0357.md#sym-356693)

<a id="sym-356793"></a>

## UShallowWaterRiverComponent::QueryWaterAtSplinePoint

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 214 · prototype

```
UE_API bool UShallowWaterRiverComponent::QueryWaterAtSplinePoint(TSoftObjectPtr<AWaterBody> WaterBody,int SplinePoint,FVector & OutPos,FVector & OutTangent,float & OutWidth,float & OutDepth)
```

[Разбор связанной реализации](symbols-0357.md#sym-356691)

<a id="sym-356794"></a>

## UShallowWaterRiverComponent::ConvertToVirtualTextures

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 215 · prototype

```
UE_API void UShallowWaterRiverComponent::ConvertToVirtualTextures()
```

[Разбор связанной реализации](symbols-0357.md#sym-356676)

<a id="sym-356795"></a>

## UShallowWaterRiverComponent::GetSharedFFTOceanPatchNormalRTFromSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 240 · prototype

```
TObjectPtr<UTextureRenderTarget2D> UShallowWaterRiverComponent::GetSharedFFTOceanPatchNormalRTFromSubsystem(UWorld * World)
```

[Разбор связанной реализации](symbols-0357.md#sym-356674)

Комментарий исходника

```
Find/create the level set renderer singleton actor as required. Return whether the found or created actor.
```

<a id="sym-356796"></a>

## UShallowWaterRiverComponent::InitializeCaptureDI

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterRiverActor.h, строка 242 · prototype

```
FBoxSphereBounds UShallowWaterRiverComponent::InitializeCaptureDI(const FName & DIName,TArray<AActor * > RawActorPtrArray)
```

[Разбор связанной реализации](symbols-0357.md#sym-356675)

<a id="sym-356797"></a>

## UShallowWaterSettings::UShallowWaterSettings

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSettings.h, строка 20 · prototype

```
UShallowWaterSettings::UShallowWaterSettings()
```

[Разбор связанной реализации](symbols-0357.md#sym-356710)

<a id="sym-356798"></a>

## UShallowWaterSettings::GetCategoryName

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSettings.h, строка 23 · prototype

```
UE_API FName UShallowWaterSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356711)

<a id="sym-356799"></a>

## FShallowWaterCollisionContext::FShallowWaterCollisionContext

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 40 · function

```
FShallowWaterCollisionContext::FShallowWaterCollisionContext()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-356800"></a>

## FShallowWaterCollisionContext::FShallowWaterCollisionContext

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 41 · function

```
FShallowWaterCollisionContext::FShallowWaterCollisionContext(EShallowWaterCollisionContextType InType,USkeletalMeshComponent * InComponent)
```

AST · строки 41–51

```
42 Инициализирует — : Type(InType) , WeakComponent(InComponent)
45 Если (InComponent == nullptr)
47   Вызывает ensureMsgf(false, TEXT("FShallowWaterCollisionContext constructor was given nullptr component as input"))
48   Завершает вызов без значения
50 Записывает в UniqueID значение InComponent->GetUniqueID()
```

<a id="sym-356801"></a>

## FShallowWaterCollisionContext::IsValidAndAlive

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 61 · function

```
bool FShallowWaterCollisionContext::IsValidAndAlive() const
```

AST · строки 61–61

```
61 Возвращает WeakComponent.Get() != nullptr
```

<a id="sym-356802"></a>

## FShallowWaterCollisionContext::operator ==

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 63 · function

```
bool FShallowWaterCollisionContext::operator ==(const FShallowWaterCollisionContext & Other) const
```

Результат определяет оператор == для левого операнда UniqueID и правого операнда Other.UniqueID.

AST · строки 63–66

```
65 Возвращает UniqueID == Other.UniqueID
```

<a id="sym-356803"></a>

## GetTypeHash

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 67 · function

```
uint32 GetTypeHash(const FShallowWaterCollisionContext & Context)
```

AST · строки 67–70

```
69 Возвращает Context.UniqueID
```

<a id="sym-356804"></a>

## FShallowWaterCollisionTracker_Actor::FShallowWaterCollisionTracker_Actor

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 79 · function

```
FShallowWaterCollisionTracker_Actor::FShallowWaterCollisionTracker_Actor()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-356805"></a>

## FShallowWaterCollisionTracker_Actor::FShallowWaterCollisionTracker_Actor

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 80 · function

```
FShallowWaterCollisionTracker_Actor::FShallowWaterCollisionTracker_Actor(float InTimeSpawned,float InLifespan,TWeakObjectPtr<AActor> InCollisionActor)
```

AST · строки 80–82

```
81 Инициализирует — : TimeSpawned(InTimeSpawned), Lifespan(InLifespan), CollisionActor(InCollisionActor)
82 Пустое тело функции.
```

<a id="sym-356806"></a>

## FShallowWaterCollisionTracker_Actor::GetOverlappingWaterBodies

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 84 · prototype

```
UE_API void FShallowWaterCollisionTracker_Actor::GetOverlappingWaterBodies(TSet<AWaterBody * > & WaterBodies) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356712)

<a id="sym-356807"></a>

## FShallowWaterCollisionTracker_Actor::IsValid

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 85 · function

```
bool FShallowWaterCollisionTracker_Actor::IsValid(const float CurrentTime) const
```

AST · строки 85–85

```
85 Возвращает CollisionActor.IsValid() && CurrentTime - TimeSpawned <= Lifespan
```

<a id="sym-356808"></a>

## FShallowWaterCollisionTracker_Actor::operator ==

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 91 · function

```
bool FShallowWaterCollisionTracker_Actor::operator ==(const FShallowWaterCollisionTracker_Actor & Other) const
```

Результат определяет оператор == для левого операнда CollisionActor и правого операнда Other.CollisionActor.

AST · строки 91–94

```
93 Возвращает CollisionActor == Other.CollisionActor
```

<a id="sym-356809"></a>

## FShallowWaterCollisionTracker_Direct::FShallowWaterCollisionTracker_Direct

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 102 · function

```
FShallowWaterCollisionTracker_Direct::FShallowWaterCollisionTracker_Direct()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-356810"></a>

## FShallowWaterCollisionTracker_Direct::FShallowWaterCollisionTracker_Direct

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 103 · function

```
FShallowWaterCollisionTracker_Direct::FShallowWaterCollisionTracker_Direct(float InTimeSpawned,float InLifespan,TWeakObjectPtr<AWaterBody> InWaterBody)
```

AST · строки 103–105

```
104 Инициализирует — : TimeSpawned(InTimeSpawned), Lifespan(InLifespan), WaterBody(InWaterBody)
105 Пустое тело функции.
```

<a id="sym-356811"></a>

## FShallowWaterCollisionTracker_Direct::GetOverlappingWaterBody

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 107 · function

```
AWaterBody * FShallowWaterCollisionTracker_Direct::GetOverlappingWaterBody() const
```

Возвращает результат WaterBody.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает WaterBody.Get()
```

<a id="sym-356812"></a>

## FShallowWaterCollisionTracker_Direct::IsValid

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 108 · function

```
bool FShallowWaterCollisionTracker_Direct::IsValid(const float CurrentTime) const
```

AST · строки 108–108

```
108 Возвращает WaterBody.IsValid() && CurrentTime - TimeSpawned <= Lifespan
```

<a id="sym-356813"></a>

## UShallowWaterSubsystem::UShallowWaterSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 122 · prototype

```
UE_API UShallowWaterSubsystem::UShallowWaterSubsystem()
```

[Разбор связанной реализации](symbols-0357.md#sym-356713)

<a id="sym-356814"></a>

## UShallowWaterSubsystem::PostInitialize

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 123 · prototype

```
UE_API void UShallowWaterSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0357.md#sym-356714)

<a id="sym-356815"></a>

## UShallowWaterSubsystem::OnWorldBeginPlay

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 124 · prototype

```
UE_API void UShallowWaterSubsystem::OnWorldBeginPlay(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0357.md#sym-356715)

<a id="sym-356816"></a>

## UShallowWaterSubsystem::ShouldCreateSubsystem

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 125 · prototype

```
UE_API bool UShallowWaterSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356716)

<a id="sym-356817"></a>

## UShallowWaterSubsystem::Tick

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 126 · prototype

```
UE_API void UShallowWaterSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0357.md#sym-356717)

<a id="sym-356818"></a>

## UShallowWaterSubsystem::GetStatId

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 127 · prototype

```
UE_API TStatId UShallowWaterSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356719)

<a id="sym-356819"></a>

## UShallowWaterSubsystem::InitializeShallowWater

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 129 · prototype

```
UE_API void UShallowWaterSubsystem::InitializeShallowWater()
```

[Разбор связанной реализации](symbols-0357.md#sym-356720)

<a id="sym-356820"></a>

## UShallowWaterSubsystem::IsShallowWaterAllowedToInitialize

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 136 · prototype

```
UE_API bool UShallowWaterSubsystem::IsShallowWaterAllowedToInitialize() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356722)

Комментарий исходника

```
Note: A world subsystem is always created and activated even when the plugin (GFP or not) it resides in is completely disabled
When the subclass of this class is a Game Feature Plugin. This can be used to limit when ShallowWater is actually enabled
by checking GameFeaturesSubsystem.GetPluginURLByName(PluginName, PluginURL))
and GameFeaturesSubsystem.IsGameFeaturePluginActive(PluginURL, true)
```

<a id="sym-356821"></a>

## UShallowWaterSubsystem::IsShallowWaterInitialized

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 137 · prototype

```
UE_API bool UShallowWaterSubsystem::IsShallowWaterInitialized() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356723)

<a id="sym-356822"></a>

## UShallowWaterSubsystem::GetNonSpectatorPawnFromWeakController

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 138 · prototype

```
UE_API APawn * UShallowWaterSubsystem::GetNonSpectatorPawnFromWeakController() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356724)

<a id="sym-356823"></a>

## UShallowWaterSubsystem::GetCameraLocationFromWeakController

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 139 · prototype

```
UE_API TOptional<FVector> UShallowWaterSubsystem::GetCameraLocationFromWeakController() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356725)

<a id="sym-356824"></a>

## UShallowWaterSubsystem::GetTheMostRelevantPlayerPawn

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 144 · prototype

```
UE_API APawn * UShallowWaterSubsystem::GetTheMostRelevantPlayerPawn() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356726)

Комментарий исходника

```
Think of this as a cursor that in most time locks on the current player pawn
If the player doesn't have a physical pawn (e.g. spectating), the cursor jump around and lock on the nearest pawn to the camera
If there is no relevant pawn (all eliminate), returns nullptr
```

<a id="sym-356825"></a>

## UShallowWaterSubsystem::GetVehicleTags

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 145 · function

```
FGameplayTagContainer UShallowWaterSubsystem::GetVehicleTags(FShallowWaterCollisionContext Context) const
```

AST · строки 145–145

```
145 Возвращает FGameplayTagContainer::EmptyContainer
```

<a id="sym-356826"></a>

## UShallowWaterSubsystem::CreateRTs

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 147 · prototype

```
UE_API void UShallowWaterSubsystem::CreateRTs()
```

[Разбор связанной реализации](symbols-0357.md#sym-356727)

<a id="sym-356827"></a>

## UShallowWaterSubsystem::InitializeParameters

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 148 · prototype

```
UE_API void UShallowWaterSubsystem::InitializeParameters()
```

[Разбор связанной реализации](symbols-0357.md#sym-356728)

<a id="sym-356828"></a>

## UShallowWaterSubsystem::UpdateGridMovement

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 152 · prototype

```
UE_API void UShallowWaterSubsystem::UpdateGridMovement()
```

[Разбор связанной реализации](symbols-0357.md#sym-356729)

Комментарий исходника

```
@param WaterBody
```

<a id="sym-356829"></a>

## UShallowWaterSubsystem::RegisterImpact

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 155 · prototype

```
UE_API void UShallowWaterSubsystem::RegisterImpact(FVector ImpactPosition,FVector ImpactVelocity,float ImpactRadius)
```

[Разбор связанной реализации](symbols-0357.md#sym-356730)

<a id="sym-356830"></a>

## UShallowWaterSubsystem::FlushPendingImpacts

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 157 · prototype

```
UE_API void UShallowWaterSubsystem::FlushPendingImpacts()
```

[Разбор связанной реализации](symbols-0357.md#sym-356731)

<a id="sym-356831"></a>

## UShallowWaterSubsystem::WriteImpactToNDC

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 158 · prototype

```
UE_API void UShallowWaterSubsystem::WriteImpactToNDC(FVector ImpactPosition,FVector ImpactVelocity,float ImpactRadius)
```

[Разбор связанной реализации](symbols-0357.md#sym-356732)

<a id="sym-356832"></a>

## UShallowWaterSubsystem::GetImpactCollisionChannel

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 160 · function

```
ECollisionChannel UShallowWaterSubsystem::GetImpactCollisionChannel()
```

AST · строки 160–160

```
160 Возвращает ECC_WorldDynamic
```

<a id="sym-356833"></a>

## UShallowWaterSubsystem::SetWaterBodyMIDParameters

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 165 · prototype

```
UE_API void UShallowWaterSubsystem::SetWaterBodyMIDParameters(AWaterBody * WaterBody)
```

[Разбор связанной реализации](symbols-0357.md#sym-356733)

Комментарий исходника

```
Manually set MID parameters for water bodies before they collide with any pawns or CollisionTrackers
```

<a id="sym-356834"></a>

## UShallowWaterSubsystem::TryUpdateWaterBodyMIDParameters

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 167 · prototype

```
UE_API void UShallowWaterSubsystem::TryUpdateWaterBodyMIDParameters(UWaterBodyComponent * WaterBodyComponent)
```

[Разбор связанной реализации](symbols-0357.md#sym-356734)

<a id="sym-356835"></a>

## UShallowWaterSubsystem::GetGridSize

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 168 · function

```
float UShallowWaterSubsystem::GetGridSize() const
```

AST · строки 168–168

```
168 Возвращает Settings->ShallowWaterSimParameters.WorldGridSize
```

<a id="sym-356836"></a>

## UShallowWaterSubsystem::GetGridResolution

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 169 · function

```
int32 UShallowWaterSubsystem::GetGridResolution() const
```

AST · строки 169–169

```
169 Возвращает Settings->ShallowWaterSimParameters.ResolutionMaxAxis
```

<a id="sym-356837"></a>

## UShallowWaterSubsystem::RegisterPhysicsAssetProxiesDataAsset

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 174 · prototype

```
UE_API void UShallowWaterSubsystem::RegisterPhysicsAssetProxiesDataAsset(const UShallowWaterPhysicsAssetOverridesDataAsset * Proxies)
```

[Разбор связанной реализации](symbols-0357.md#sym-356735)

Комментарий исходника

```
Add PA overrides. Designed to be called by Game Feature Plugins.
```

<a id="sym-356838"></a>

## UShallowWaterSubsystem::GetAllOverlappingWaterBodiesAndUpdateCollisionTrackers

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 190 · prototype

```
UE_API TSet<AWaterBody * > UShallowWaterSubsystem::GetAllOverlappingWaterBodiesAndUpdateCollisionTrackers()
```

[Разбор связанной реализации](symbols-0357.md#sym-356736)

Комментарий исходника

```
WaterBody is used for:
    Get water data texture
    Get water zone
    Get character location projected onto water surface
    Check if character or vehicle is 'in water'
@return Should be the the water body touched by the most relevant pawn. If that's not available we try to find water body touched by nearby pawns, sorted by significance.
```

<a id="sym-356839"></a>

## UShallowWaterSubsystem::AddCollisionTrackerForActor

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 195 · prototype

```
UE_API void UShallowWaterSubsystem::AddCollisionTrackerForActor(AActor * CollisionTrackerActor,float MaxLifespan=60.f)
```

[Разбор связанной реализации](symbols-0357.md#sym-356737)

Комментарий исходника

```
@param MaxLifespan    Max lifespan in case RemoveCollisionTrackerForActor() is not called on tracker destroy, which could causing the sim to keep active indefinitely
```

<a id="sym-356840"></a>

## UShallowWaterSubsystem::RemoveCollisionTrackerForActor

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 197 · prototype

```
UE_API void UShallowWaterSubsystem::RemoveCollisionTrackerForActor(AActor * CollisionTrackerActor)
```

[Разбор связанной реализации](symbols-0357.md#sym-356738)

<a id="sym-356841"></a>

## UShallowWaterSubsystem::GetOverlappingWaterBodiesFromPawns

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 199 · prototype

```
UE_API TSet<AWaterBody * > UShallowWaterSubsystem::GetOverlappingWaterBodiesFromPawns() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356739)

<a id="sym-356842"></a>

## UShallowWaterSubsystem::GetOverlappingWaterBodiesFromActorTrackersAndUpdate

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 200 · prototype

```
UE_API void UShallowWaterSubsystem::GetOverlappingWaterBodiesFromActorTrackersAndUpdate(TSet<AWaterBody * > & WaterBodies)
```

[Разбор связанной реализации](symbols-0357.md#sym-356740)

<a id="sym-356843"></a>

## UShallowWaterSubsystem::GetOverlappingWaterBodiesFromDirectTrackersAndUpdate

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 201 · prototype

```
UE_API void UShallowWaterSubsystem::GetOverlappingWaterBodiesFromDirectTrackersAndUpdate(TSet<AWaterBody * > & WaterBodies)
```

[Разбор связанной реализации](symbols-0357.md#sym-356741)

<a id="sym-356844"></a>

## UShallowWaterSubsystem::UpdateOverlappingWaterBodiesHistory

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 202 · prototype

```
UE_API void UShallowWaterSubsystem::UpdateOverlappingWaterBodiesHistory(TArray<AWaterBody * > OverlappingWaterBodies)
```

[Разбор связанной реализации](symbols-0357.md#sym-356742)

<a id="sym-356845"></a>

## UShallowWaterSubsystem::ShouldSimulateThisFrame

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 203 · prototype

```
UE_API bool UShallowWaterSubsystem::ShouldSimulateThisFrame() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356743)

<a id="sym-356846"></a>

## UShallowWaterSubsystem::ClearTickCache

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 204 · prototype

```
UE_API void UShallowWaterSubsystem::ClearTickCache()
```

[Разбор связанной реализации](symbols-0357.md#sym-356744)

<a id="sym-356847"></a>

## UShallowWaterSubsystem::UpdateActivePawns

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 213 · prototype

```
UE_API int32 UShallowWaterSubsystem::UpdateActivePawns()
```

[Разбор связанной реализации](symbols-0357.md#sym-356745)

Комментарий исходника

```
Override to get most relevant pawns every frame, this also sets up the per-tick cache that is reset with ClearTickCache
```

<a id="sym-356848"></a>

## UShallowWaterSubsystem::GetCollisionContextFromPawn

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 216 · prototype

```
UE_API TOptional<FShallowWaterCollisionContext> UShallowWaterSubsystem::GetCollisionContextFromPawn(APawn * InPawn) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356749)

Комментарий исходника

```
By default getting the first SKM, if is ACharacter, get 'Mesh' component
Override if e.g. The pawn is driving a boat, return SKM of boat instead
```

<a id="sym-356849"></a>

## UShallowWaterSubsystem::CleanUpVehicleCollisionProxies

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 218 · prototype

```
UE_API void UShallowWaterSubsystem::CleanUpVehicleCollisionProxies()
```

[Разбор связанной реализации](symbols-0357.md#sym-356750)

Комментарий исходника

```
Remove invalid references. The owning actor may get destroyed.
```

<a id="sym-356850"></a>

## UShallowWaterSubsystem::UpdateCollisionForPendingContexts

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 219 · prototype

```
UE_API void UShallowWaterSubsystem::UpdateCollisionForPendingContexts()
```

[Разбор связанной реализации](symbols-0357.md#sym-356751)

<a id="sym-356851"></a>

## UShallowWaterSubsystem::EnableCollisionForContext

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 220 · prototype

```
UE_API void UShallowWaterSubsystem::EnableCollisionForContext(const FShallowWaterCollisionContext & Context)
```

[Разбор связанной реализации](symbols-0357.md#sym-356752)

<a id="sym-356852"></a>

## UShallowWaterSubsystem::DisableCollisionForContext

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 221 · prototype

```
UE_API void UShallowWaterSubsystem::DisableCollisionForContext(const FShallowWaterCollisionContext & Context)
```

[Разбор связанной реализации](symbols-0357.md#sym-356754)

<a id="sym-356853"></a>

## UShallowWaterSubsystem::DisableCollisionForVehicle

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 223 · prototype

```
UE_API void UShallowWaterSubsystem::DisableCollisionForVehicle(const FShallowWaterCollisionContext & Context)
```

[Разбор связанной реализации](symbols-0357.md#sym-356755)

Комментарий исходника

```
VehicleCollisionProxies is handled inside
```

<a id="sym-356854"></a>

## UShallowWaterSubsystem::GetColliderMaxRange

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 225 · prototype

```
UE_API float UShallowWaterSubsystem::GetColliderMaxRange() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356756)

<a id="sym-356855"></a>

## UShallowWaterSubsystem::GetPawnsInRange

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 227 · prototype

```
UE_API TArray<APawn * > UShallowWaterSubsystem::GetPawnsInRange(const bool bShouldSortBySignificance=false) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356757)

Комментарий исходника

```
For overriden functions: Do not use GetTheMostRelevantPlayerPawn() inside to avoid loop. Use local controlled pawn location or camera location instead
```

<a id="sym-356856"></a>

## UShallowWaterSubsystem::GetPawnsInRange

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 228 · prototype

```
UE_API TArray<APawn * > UShallowWaterSubsystem::GetPawnsInRange(const FVector ObservingLocation,const bool bShouldSortBySignificance=false) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356758)

<a id="sym-356857"></a>

## UShallowWaterSubsystem::SetSimParametersForWaterZone

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 233 · prototype

```
UE_API void UShallowWaterSubsystem::SetSimParametersForWaterZone(AWaterZone * WaterZone)
```

[Разбор связанной реализации](symbols-0357.md#sym-356760)

Комментарий исходника

```
WaterBody
```

<a id="sym-356858"></a>

## UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBody

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 234 · prototype

```
UE_API bool UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBody(AWaterBody * CurrentWaterBody)
```

[Разбор связанной реализации](symbols-0357.md#sym-356761)

<a id="sym-356859"></a>

## UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBodies

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 235 · prototype

```
UE_API void UShallowWaterSubsystem::TryGetOrWaitForWaterInfoTextureFromWaterBodies(TSet<AWaterBody * > CurrentWaterBodies)
```

[Разбор связанной реализации](symbols-0357.md#sym-356762)

<a id="sym-356860"></a>

## UShallowWaterSubsystem::OnWaterInfoTextureArrayCreated

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 237 · prototype

```
UE_API void UShallowWaterSubsystem::OnWaterInfoTextureArrayCreated(const UTextureRenderTarget2DArray * WaterInfoTexture)
```

[Разбор связанной реализации](symbols-0357.md#sym-356763)

<a id="sym-356861"></a>

## UShallowWaterSubsystem::OnLocalPlayerControllerBecomesValid

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 301 · prototype

```
UE_API void UShallowWaterSubsystem::OnLocalPlayerControllerBecomesValid(APlayerController * InPlayerController)
```

[Разбор связанной реализации](symbols-0357.md#sym-356764)

<a id="sym-356862"></a>

## UShallowWaterSubsystem::OnLocalPlayerPawnBecomesValid

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/ShallowWaterSubsystem.h, строка 303 · prototype

```
UE_API void UShallowWaterSubsystem::OnLocalPlayerPawnBecomesValid(APawn * OldPawn,APawn * NewPawn)
```

[Разбор связанной реализации](symbols-0357.md#sym-356765)

<a id="sym-356863"></a>

## FWaterAdvancedModule::StartupModule

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/WaterAdvanced.h, строка 13 · prototype

```
void FWaterAdvancedModule::StartupModule()
```

[Разбор связанной реализации](symbols-0357.md#sym-356766)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-356864"></a>

## FWaterAdvancedModule::ShutdownModule

Plugins/Experimental/WaterAdvanced/Source/WaterAdvanced/Public/WaterAdvanced.h, строка 14 · prototype

```
void FWaterAdvancedModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0357.md#sym-356767)

<a id="sym-356865"></a>

## FWaveFunctionCollapseModule::StartupModule

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapse.cpp, строка 13 · function

```
void FWaveFunctionCollapseModule::StartupModule()
```

AST · строки 13–36

```
16 Вызывает FWaveFunctionCollapseEditorCommands::Register()
18 Записывает в PluginCommands значение MakeShareable(new FUICommandList)
20 Вызывает PluginCommands->MapAction( FWaveFunctionCollapseEditorCommands::Get().WaveFunctionCollapseWidget, FExecuteAction::CreateRaw(this, &FWaveFunctionCollapseModule::WaveFunctionCollapseUI) )
25 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
28 Объявляет — TSharedPtr<FExtender> NewMenuExtender = MakeShareable(new FExtender);
29 Вызывает NewMenuExtender->AddMenuExtension("LevelEditor", EExtensionHook::After, PluginCommands, FMenuExtensionDelegate::CreateRaw(this, &FWaveFunctionCollapseModule::AddMenuEntry))
34 Вызывает LevelEditorModule.GetMenuExtensibilityManager()->AddExtender(NewMenuExtender)
```

<a id="sym-356866"></a>

## FWaveFunctionCollapseModule::ShutdownModule

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapse.cpp, строка 38 · function

```
void FWaveFunctionCollapseModule::ShutdownModule()
```

Передаёт управление FWaveFunctionCollapseEditorCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–43

```
42 Вызывает FWaveFunctionCollapseEditorCommands::Unregister()
```

<a id="sym-356867"></a>

## FWaveFunctionCollapseModule::AddMenuEntry

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapse.cpp, строка 45 · function

```
void FWaveFunctionCollapseModule::AddMenuEntry(FMenuBuilder & MenuBuilder)
```

AST · строки 45–50

```
47 Вызывает MenuBuilder.BeginSection("CustomMenu", TAttribute<FText>(FText::FromString("WaveFunctionCollapse")))
48 Вызывает MenuBuilder.AddMenuEntry(FWaveFunctionCollapseEditorCommands::Get().WaveFunctionCollapseWidget)
49 Вызывает MenuBuilder.EndSection()
```

<a id="sym-356868"></a>

## FWaveFunctionCollapseModule::WaveFunctionCollapseUI

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapse.cpp, строка 52 · function

```
void FWaveFunctionCollapseModule::WaveFunctionCollapseUI()
```

AST · строки 52–57

```
54 Объявляет — UEditorUtilitySubsystem* EUSubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
55 Объявляет — UEditorUtilityWidgetBlueprint* WaveFunctionCollapseEUWBP = LoadObject<UEditorUtilityWidgetBlueprint>(NULL, TEXT("/WaveFunctionCollapse/Core/WaveFunctionCollapse.WaveFunctionCollapse"), NULL, LOAD_None, NULL);
56 Объявляет — UEditorUtilityWidget* WaveFunctionCollapseEUW = EUSubsystem->SpawnAndRegisterTab(WaveFunctionCollapseEUWBP);
```

<a id="sym-356869"></a>

## UWaveFunctionCollapseBPLibrary::UWaveFunctionCollapseBPLibrary

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 9 · function

```
UWaveFunctionCollapseBPLibrary::UWaveFunctionCollapseBPLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-356870"></a>

## UWaveFunctionCollapseBPLibrary::CalculateShannonEntropy

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 14 · function

```
float UWaveFunctionCollapseBPLibrary::CalculateShannonEntropy(const TArray<FWaveFunctionCollapseOption> & Options,UWaveFunctionCollapseModel * WFCModel)
```

AST · строки 14–41

```
16 Если (Options.IsEmpty())
18   Вызывает UE_LOGF(LogWFC, Display, "Cannot calculate shannon entropy because the options are empty.")
19   Возвращает -1
22 Объявляет — float SumWeights = 0;
23 Объявляет — float SumWeightXLogWeight = 0;
24 Перебор — for (const FWaveFunctionCollapseOption& Option : Options)
26   Если (WFCModel->Constraints.Contains(Option))
28     Объявляет — const float& Weight = WFCModel->Constraints.FindRef(Option).Weight;
29     Обновляет SumWeights операцией += с Weight
30     Обновляет SumWeightXLogWeight операцией += с (Weight * log(Weight))
34 Если (SumWeights == 0)
36   Вызывает UE_LOGF(LogWFC, Display, "Cannot calculate shannon entropy because the sum of weights equals zero.")
37   Возвращает -1
40 Возвращает log(SumWeights) - (SumWeightXLogWeight / SumWeights)
```

<a id="sym-356871"></a>

## UWaveFunctionCollapseBPLibrary::PositionAsIndex

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 43 · function

```
int32 UWaveFunctionCollapseBPLibrary::PositionAsIndex(FIntVector Position,FIntVector Resolution)
```

AST · строки 43–46

```
45 Возвращает Position.X + (Position.Y * Resolution.X) + (Position.Z * Resolution.X * Resolution.Y)
```

<a id="sym-356872"></a>

## UWaveFunctionCollapseBPLibrary::IndexAsPosition

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 48 · function

```
FIntVector UWaveFunctionCollapseBPLibrary::IndexAsPosition(int32 Index,FIntVector Resolution)
```

AST · строки 48–55

```
50 Объявляет — FIntVector Position;
51 Записывает в Position.Z значение floor(Index / (Resolution.X * Resolution.Y))
52 Записывает в Position.Y значение floor((Index - (Position.Z * Resolution.X * Resolution.Y)) / Resolution.X)
53 Записывает в Position.X значение Index - (Position.Y * Resolution.X) - (Position.Z * Resolution.X * Resolution.Y)
54 Возвращает Position
```

<a id="sym-356873"></a>

## UWaveFunctionCollapseBPLibrary::BuildInitialTile

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 57 · function

```
FWaveFunctionCollapseTile UWaveFunctionCollapseBPLibrary::BuildInitialTile(UWaveFunctionCollapseModel * WFCModel)
```

AST · строки 57–66

```
59 Объявляет — FWaveFunctionCollapseTile InitialTile;
60 Перебор — for (TPair<FWaveFunctionCollapseOption, FWaveFunctionCollapseAdjacencyToOptionsMap>& Constraint : WFCModel->Constraints)
62   Вызывает InitialTile.RemainingOptions.AddUnique(Constraint.Key)
64 Записывает в InitialTile.ShannonEntropy значение UWaveFunctionCollapseBPLibrary::CalculateShannonEntropy(InitialTile.RemainingOptions, WFCModel)
65 Возвращает InitialTile
```

<a id="sym-356874"></a>

## UWaveFunctionCollapseBPLibrary::GetAdjacentIndices

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 68 · function

```
TMap<int32,EWaveFunctionCollapseAdjacency> UWaveFunctionCollapseBPLibrary::GetAdjacentIndices(int32 Index,FIntVector Resolution)
```

AST · строки 68–98

```
70 Объявляет — TMap<int32, EWaveFunctionCollapseAdjacency> AdjacentIndices;
71 Объявляет — FIntVector Position = IndexAsPosition(Index, Resolution);
72 Если (Position.X + 1 < Resolution.X)
74   Вызывает AdjacentIndices.Add(PositionAsIndex(Position + FIntVector(1, 0, 0), Resolution),EWaveFunctionCollapseAdjacency::Front)
76 Если (Position.X - 1 >= 0)
78   Вызывает AdjacentIndices.Add(PositionAsIndex(Position + FIntVector(-1, 0, 0), Resolution), EWaveFunctionCollapseAdjacency::Back)
80 Если (Position.Y + 1 < Resolution.Y)
82   Вызывает AdjacentIndices.Add(PositionAsIndex(Position + FIntVector(0, 1, 0), Resolution), EWaveFunctionCollapseAdjacency::Right)
84 Если (Position.Y - 1 >= 0)
86   Вызывает AdjacentIndices.Add(PositionAsIndex(Position + FIntVector(0, -1, 0), Resolution), EWaveFunctionCollapseAdjacency::Left)
88 Если (Position.Z + 1 < Resolution.Z)
90   Вызывает AdjacentIndices.Add(PositionAsIndex(Position + FIntVector(0, 0, 1), Resolution), EWaveFunctionCollapseAdjacency::Up)
92 Если (Position.Z - 1 >= 0)
94   Вызывает AdjacentIndices.Add(PositionAsIndex(Position + FIntVector(0, 0, -1), Resolution), EWaveFunctionCollapseAdjacency::Down)
97 Возвращает AdjacentIndices
```

<a id="sym-356875"></a>

## UWaveFunctionCollapseBPLibrary::GetAdjacentPositions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 100 · function

```
TMap<FIntVector,EWaveFunctionCollapseAdjacency> UWaveFunctionCollapseBPLibrary::GetAdjacentPositions(FIntVector Position,FIntVector Resolution)
```

AST · строки 100–129

```
102 Объявляет — TMap<FIntVector, EWaveFunctionCollapseAdjacency> AdjacentPositions;
103 Если (Position.X + 1 < Resolution.X)
105   Вызывает AdjacentPositions.Add(Position + FIntVector(1, 0, 0), EWaveFunctionCollapseAdjacency::Front)
107 Если (Position.X - 1 >= 0)
109   Вызывает AdjacentPositions.Add(Position + FIntVector(-1, 0, 0), EWaveFunctionCollapseAdjacency::Back)
111 Если (Position.Y + 1 < Resolution.Y)
113   Вызывает AdjacentPositions.Add(Position + FIntVector(0, 1, 0), EWaveFunctionCollapseAdjacency::Right)
115 Если (Position.Y - 1 >= 0)
117   Вызывает AdjacentPositions.Add(Position + FIntVector(0, -1, 0), EWaveFunctionCollapseAdjacency::Left)
119 Если (Position.Z + 1 < Resolution.Z)
121   Вызывает AdjacentPositions.Add(Position + FIntVector(0, 0, 1), EWaveFunctionCollapseAdjacency::Up)
123 Если (Position.Z - 1 >= 0)
125   Вызывает AdjacentPositions.Add(Position + FIntVector(0, 0, -1), EWaveFunctionCollapseAdjacency::Down)
128 Возвращает AdjacentPositions
```

<a id="sym-356876"></a>

## UWaveFunctionCollapseBPLibrary::IsOptionContained

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 131 · function

```
bool UWaveFunctionCollapseBPLibrary::IsOptionContained(const FWaveFunctionCollapseOption & Option,const TArray<FWaveFunctionCollapseOption> & Options)
```

AST · строки 131–141

```
133 Перебор — for (const FWaveFunctionCollapseOption& CheckAgainst : Options)
135   Если (Option == CheckAgainst)
137     Возвращает true
140 Возвращает false
```

<a id="sym-356877"></a>

## UWaveFunctionCollapseBPLibrary::GetOppositeAdjacency

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 143 · function

```
EWaveFunctionCollapseAdjacency UWaveFunctionCollapseBPLibrary::GetOppositeAdjacency(EWaveFunctionCollapseAdjacency Adjacency)
```

AST · строки 143–162

```
145 Выбор ветви — switch (Adjacency)
147   Ветка EWaveFunctionCollapseAdjacency::Front
148     Возвращает EWaveFunctionCollapseAdjacency::Back
149   Ветка EWaveFunctionCollapseAdjacency::Back
150     Возвращает EWaveFunctionCollapseAdjacency::Front
151   Ветка EWaveFunctionCollapseAdjacency::Right
152     Возвращает EWaveFunctionCollapseAdjacency::Left
153   Ветка EWaveFunctionCollapseAdjacency::Left
154     Возвращает EWaveFunctionCollapseAdjacency::Right
155   Ветка EWaveFunctionCollapseAdjacency::Up
156     Возвращает EWaveFunctionCollapseAdjacency::Down
157   Ветка EWaveFunctionCollapseAdjacency::Down
158     Возвращает EWaveFunctionCollapseAdjacency::Up
159   Ветка default
160     Возвращает Adjacency
```

<a id="sym-356878"></a>

## UWaveFunctionCollapseBPLibrary::GetNextZAxisClockwiseAdjacency

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 164 · function

```
EWaveFunctionCollapseAdjacency UWaveFunctionCollapseBPLibrary::GetNextZAxisClockwiseAdjacency(EWaveFunctionCollapseAdjacency Adjacency)
```

AST · строки 164–183

```
166 Выбор ветви — switch (Adjacency)
168   Ветка EWaveFunctionCollapseAdjacency::Front
169     Возвращает EWaveFunctionCollapseAdjacency::Right
170   Ветка EWaveFunctionCollapseAdjacency::Right
171     Возвращает EWaveFunctionCollapseAdjacency::Back
172   Ветка EWaveFunctionCollapseAdjacency::Back
173     Возвращает EWaveFunctionCollapseAdjacency::Left
174   Ветка EWaveFunctionCollapseAdjacency::Left
175     Возвращает EWaveFunctionCollapseAdjacency::Front
176   Ветка EWaveFunctionCollapseAdjacency::Up
177     Возвращает EWaveFunctionCollapseAdjacency::Up
178   Ветка EWaveFunctionCollapseAdjacency::Down
179     Возвращает EWaveFunctionCollapseAdjacency::Down
180   Ветка default
181     Возвращает Adjacency
```

<a id="sym-356879"></a>

## UWaveFunctionCollapseBPLibrary::AddToAdjacencyToOptionsMap

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 185 · function

```
void UWaveFunctionCollapseBPLibrary::AddToAdjacencyToOptionsMap(FWaveFunctionCollapseAdjacencyToOptionsMap & AdjacencyToOptionsMap,EWaveFunctionCollapseAdjacency OptionAdjacency,FWaveFunctionCollapseOption OptionObject)
```

AST · строки 185–201

```
187 Если (FWaveFunctionCollapseOptions* Options = AdjacencyToOptionsMap.AdjacencyToOptionsMap.Find(OptionAdjacency))
190   Если (!Options->Options.Contains(OptionObject))
192     Вызывает Options->Options.Add(OptionObject)
195 Иначе
197   Объявляет — FWaveFunctionCollapseOptions NewOptions;
198   Вызывает NewOptions.Options.Add(OptionObject)
199   Вызывает AdjacencyToOptionsMap.AdjacencyToOptionsMap.Add(OptionAdjacency, NewOptions)
```

<a id="sym-356880"></a>

## UWaveFunctionCollapseBPLibrary::IsSoftObjPathEqual

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 203 · function

```
bool UWaveFunctionCollapseBPLibrary::IsSoftObjPathEqual(const FSoftObjectPath & SoftObjectPathA,const FSoftObjectPath & SoftObjectPathB)
```

Результат определяет оператор == для левого операнда SoftObjectPathA и правого операнда SoftObjectPathB.

AST · строки 203–206

```
205 Возвращает SoftObjectPathA == SoftObjectPathB
```

<a id="sym-356881"></a>

## UWaveFunctionCollapseBPLibrary::SanitizeRotator

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 208 · function

```
FRotator UWaveFunctionCollapseBPLibrary::SanitizeRotator(FRotator Rotator)
```

AST · строки 208–244

```
210 Объявляет — FRotator OutputRotator;
211 Записывает в OutputRotator значение Rotator
214 Записывает в OutputRotator.Roll значение FMath::RoundHalfToEven(OutputRotator.Roll / 90) * 90
215 Записывает в OutputRotator.Pitch значение FMath::RoundHalfToEven(OutputRotator.Pitch / 90) * 90
216 Записывает в OutputRotator.Yaw значение FMath::RoundHalfToEven(OutputRotator.Yaw / 90) * 90
217 Вызывает OutputRotator.Normalize()
220 Объявляет — FTransform MyTransform;
221 Вызывает MyTransform.SetRotation(FQuat(OutputRotator))
222 Объявляет — FMatrix MyMatrix = MyTransform.ToMatrixNoScale();
223 Записывает в OutputRotator значение MyMatrix.Rotator()
226 Вызывает OutputRotator.Normalize()
227 Записывает в OutputRotator.Roll значение FMath::RoundHalfToEven(OutputRotator.Roll)
228 Если (OutputRotator.Roll == -180)
230   Записывает в OutputRotator.Roll значение 180
232 Записывает в OutputRotator.Pitch значение FMath::RoundHalfToEven(OutputRotator.Pitch)
233 Если (OutputRotator.Pitch == -180)
235   Записывает в OutputRotator.Pitch значение 180
237 Записывает в OutputRotator.Yaw значение FMath::RoundHalfToEven(OutputRotator.Yaw)
238 Если (OutputRotator.Yaw == -180)
240   Записывает в OutputRotator.Yaw значение 180
243 Возвращает OutputRotator
```

<a id="sym-356882"></a>

## UWaveFunctionCollapseBPLibrary::DeriveModelFromActors

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 246 · function

```
void UWaveFunctionCollapseBPLibrary::DeriveModelFromActors(const TArray<AActor * > & InputActors,UWaveFunctionCollapseModel * WFCModel,float TileSize,bool bIsBorderEmptyOption,bool bIsMinZFloorOption,bool bUseUniformWeightDistribution,bool bAutoDeriveZAxisRotationConstraints,const TArray<FSoftObjectPath> & SpawnExclusionAssets,const TArray<FSoftObjectPath> & IgnoreRotationAssets)
```

AST · строки 246–521

```
257 Если (InputActors.IsEmpty())
259   Завершает вызов без значения
263 Если (!WFCModel)
265   Завершает вызов без значения
269 Объявляет — TMap<FIntVector, FWaveFunctionCollapseOption> PositionToOptionWithBorderMap;
270 Объявляет — FIntVector ResolutionWithBorder;
273 Вызывает WFCModel->Modify()
274 Записывает в WFCModel->TileSize значение TileSize
277 Вызывает WFCModel->AddConstraint(FWaveFunctionCollapseOption::EmptyOption, EWaveFunctionCollapseAdjacency::Front, FWaveFunctionCollapseOption::EmptyOption)
278 Вызывает WFCModel->AddConstraint(FWaveFunctionCollapseOption::EmptyOption, EWaveFunctionCollapseAdjacency::Back, FWaveFunctionCollapseOption::EmptyOption)
279 Вызывает WFCModel->AddConstraint(FWaveFunctionCollapseOption::EmptyOption, EWaveFunctionCollapseAdjacency::Left, FWaveFunctionCollapseOption::EmptyOption)
280 Вызывает WFCModel->AddConstraint(FWaveFunctionCollapseOption::EmptyOption, EWaveFunctionCollapseAdjacency::Right, FWaveFunctionCollapseOption::EmptyOption)
281 Вызывает WFCModel->AddConstraint(FWaveFunctionCollapseOption::EmptyOption, EWaveFunctionCollapseAdjacency::Up, FWaveFunctionCollapseOption::EmptyOption)
282 Вызывает WFCModel->AddConstraint(FWaveFunctionCollapseOption::EmptyOption, EWaveFunctionCollapseAdjacency::Down, FWaveFunctionCollapseOption::EmptyOption)
285 Объявляет — FIntVector MinPosition = FIntVector::ZeroValue;
286 Объявляет — FIntVector MaxPosition = FIntVector::ZeroValue;
287 Объявляет — FVector TmpOrigin = InputActors[0]->GetActorLocation();
288 Объявляет — TMap<FIntVector, FWaveFunctionCollapseOption> TmpPositionToOptionMap;
289 Цикл — for (int32 InputActorIndex = 0; InputActorIndex < InputActors.Num(); InputActorIndex++)
291   Объявляет — AStaticMeshActor* InputStaticMeshActor = Cast<AStaticMeshActor>(InputActors[InputActorIndex]);
292   Если (InputStaticMeshActor)
294     Объявляет — UStaticMesh* InputStaticMesh = InputStaticMeshActor->GetStaticMeshComponent()->GetStaticMesh();
295     Если (!InputStaticMesh)
297       Вызывает UE_LOGF(LogWFC, Display, "%ls contains invalid StaticMesh, skipping.", *InputStaticMeshActor->GetFName().ToString())
298       Переходит к следующей итерации — continue;
302     Объявляет — FVector CurrentGridPositionFloat = (InputStaticMeshActor->GetActorLocation() - TmpOrigin) / TileSize;
303     Объявляет — FIntVector CurrentGridPosition = FIntVector(FMath::RoundHalfFromZero(CurrentGridPositionFloat.X), FMath::RoundHalfFromZero(CurrentGridPositionFloat.Y), FMath::RoundHalfFromZero(CurrentGridPositionFloat.Z));
304     Если (TmpPositionToOptionMap.Contains(CurrentGridPosition))
306       Вызывает UE_LOGF(LogWFC, Display, "%ls is in an overlapping position, skipping.", *InputStaticMeshActor->GetFName().ToString())
307       Переходит к следующей итерации — continue;
311     Записывает в MinPosition.X значение FMath::Min(MinPosition.X, CurrentGridPosition.X)
312     Записывает в MinPosition.Y значение FMath::Min(MinPosition.Y, CurrentGridPosition.Y)
313     Записывает в MinPosition.Z значение FMath::Min(MinPosition.Z, CurrentGridPosition.Z)
314     Записывает в MaxPosition.X значение FMath::Max(MaxPosition.X, CurrentGridPosition.X)
315     Записывает в MaxPosition.Y значение FMath::Max(MaxPosition.Y, CurrentGridPosition.Y)
316     Записывает в MaxPosition.Z значение FMath::Max(MaxPosition.Z, CurrentGridPosition.Z)
319     Объявляет — FRotator CurrentRotator = FRotator::ZeroRotator;
320     Если (!IgnoreRotationAssets.Contains(FSoftObjectPath(InputStaticMesh->GetPathName())))
322       Записывает в CurrentRotator значение SanitizeRotator(InputStaticMeshActor->GetActorRotation())
324     Объявляет — FWaveFunctionCollapseOption CurrentOption(InputStaticMesh->GetPathName(), CurrentRotator, InputStaticMeshActor->GetActorScale3D());
325     Вызывает TmpPositionToOptionMap.Add(CurrentGridPosition, CurrentOption)
330 Перебор — for (TPair<FIntVector, FWaveFunctionCollapseOption>& TmpPositionToOption : TmpPositionToOptionMap)
332   Вызывает PositionToOptionWithBorderMap.Add(TmpPositionToOption.Key - MinPosition + FIntVector(1), TmpPositionToOption.Value)
334 Вызывает TmpPositionToOptionMap.Empty()
337 Записывает в ResolutionWithBorder значение MaxPosition - MinPosition + FIntVector(3)
340 Перебор — for (TPair<FIntVector, FWaveFunctionCollapseOption>& PositionToOptionWithBorder : PositionToOptionWithBorderMap)
342   Объявляет — TMap<FIntVector, EWaveFunctionCollapseAdjacency> PositionToAdjacenciesMap = GetAdjacentPositions(PositionToOptionWithBorder.Key, ResolutionWithBorder);
343   Перебор — for (TPair<FIntVector, EWaveFunctionCollapseAdjacency>& PositionToAdjacencies : PositionToAdjacenciesMap)
345     Объявляет — FIntVector PositionToCheck = PositionToAdjacencies.Key;
348     Если (PositionToOptionWithBorderMap.Contains(PositionToCheck))
350       Вызывает WFCModel->AddConstraint(PositionToOptionWithBorder.Value, PositionToAdjacencies.Value, PositionToOptionWithBorderMap.FindRef(PositionToCheck))
353     Иначе
353       Если (bIsMinZFloorOption && PositionToCheck.Z == 0)
355         Вызывает WFCModel->AddConstraint(FWaveFunctionCollapseOption::BorderOption, GetOppositeAdjacency(PositionToAdjacencies.Value), PositionToOptionWithBorder.Value)
358       Иначе
358         Если (PositionToCheck.X == 0 || PositionToCheck.Y == 0 || PositionToCheck.Z == 0 || PositionToCheck.X == ResolutionWithBorder.X - 1 || PositionToCheck.Y == ResolutionWithBorder.Y - 1 || PositionToCheck.Z == ResolutionWithBorder.Z - 1)
365           Если (bIsBorderEmptyOption)
367             Вызывает WFCModel->AddConstraint(PositionToOptionWithBorder.Value, PositionToAdjacencies.Value, FWaveFunctionCollapseOption::EmptyOption)
368             Вызывает WFCModel->AddConstraint(FWaveFunctionCollapseOption::EmptyOption, GetOppositeAdjacency(PositionToAdjacencies.Value), PositionToOptionWithBorder.Value)
372         Иначе
374           Вызывает WFCModel->AddConstraint(PositionToOptionWithBorder.Value, PositionToAdjacencies.Value, FWaveFunctionCollapseOption::EmptyOption)
375           Вызывает WFCModel->AddConstraint(FWaveFunctionCollapseOption::EmptyOption, GetOppositeAdjacency(PositionToAdjacencies.Value), PositionToOptionWithBorder.Value)
379 Вызывает PositionToOptionWithBorderMap.Empty()
382 Если (bAutoDeriveZAxisRotationConstraints)
384   Объявляет — TArray<FWaveFunctionCollapseOption> NewKeyOptions;
385   Объявляет — TArray<EWaveFunctionCollapseAdjacency> NewAdjacencies;
386   Объявляет — TArray<FWaveFunctionCollapseOption> NewAdjacentOptions;
388   Перебор — for (const TPair<FWaveFunctionCollapseOption, FWaveFunctionCollapseAdjacencyToOptionsMap>& Constraint : WFCModel->Constraints)
390     Перебор — for (const TPair<EWaveFunctionCollapseAdjacency, FWaveFunctionCollapseOptions>& AdjacencyToOptionsPair : Constraint.Value.AdjacencyToOptionsMap)
392       Перебор — for (const FWaveFunctionCollapseOption& AdjacentOption : AdjacencyToOptionsPair.Value.Options)
394         Объявляет — FWaveFunctionCollapseOption NewKeyOption = Constraint.Key;
395         Объявляет — FWaveFunctionCollapseOption NewAdjacentOption = AdjacentOption;
396         Объявляет — EWaveFunctionCollapseAdjacency NewAdjacency = AdjacencyToOptionsPair.Key;
398         Объявляет — int32 KeyOptionRotationMultiplier = 0;
399         Если (!(IgnoreRotationAssets.Contains(NewKeyOption.BaseObject) || NewKeyOption == FWaveFunctionCollapseOption::EmptyOption || NewKeyOption == FWaveFunctionCollapseOption::BorderOption || NewKeyOption == FWaveFunctionCollapseOption::VoidOption))
404           Записывает в KeyOptionRotationMultiplier значение 1
407         Объявляет — int32 AdjacentOptionRotationMultiplier = 0;
408         Если (!(IgnoreRotationAssets.Contains(NewAdjacentOption.BaseObject) || NewAdjacentOption == FWaveFunctionCollapseOption::EmptyOption || NewAdjacentOption == FWaveFunctionCollapseOption::BorderOption || NewAdjacentOption == FWaveFunctionCollapseOption::VoidOption))
413           Записывает в AdjacentOptionRotationMultiplier значение 1
416         Цикл — for (int32 RotationIncrement = 1; RotationIncrement <= 3; RotationIncrement++)
418           Обновляет NewKeyOption.BaseRotator.Yaw операцией += с (90.0f * KeyOptionRotationMultiplier)
419           Записывает в NewKeyOption.BaseRotator значение SanitizeRotator(NewKeyOption.BaseRotator)
420           Обновляет NewAdjacentOption.BaseRotator.Yaw операцией += с (90.0f * AdjacentOptionRotationMultiplier)
421           Записывает в NewAdjacentOption.BaseRotator значение SanitizeRotator(NewAdjacentOption.BaseRotator)
422           Записывает в NewAdjacency значение GetNextZAxisClockwiseAdjacency(NewAdjacency)
425           Вызывает NewKeyOptions.Add(NewKeyOption)
426           Вызывает NewAdjacencies.Add(NewAdjacency)
427           Вызывает NewAdjacentOptions.Add(NewAdjacentOption)
434   Цикл — for (int32 Index = 0; Index < NewKeyOptions.Num(); Index++)
436     Вызывает WFCModel->AddConstraint(NewKeyOptions[Index], NewAdjacencies[Index], NewAdjacentOptions[Index])
441 Объявляет — TArray<FWaveFunctionCollapseOption> EmptyVoidAdjacentKeyOptions;
442 Объявляет — TArray<EWaveFunctionCollapseAdjacency> EmptyVoidAdjacentAdjacencies;
443 Объявляет — TArray<FWaveFunctionCollapseOption> EmptyVoidAdjacentAdjacentOptions;
444 Объявляет — const FWaveFunctionCollapseAdjacencyToOptionsMap& EmptyOptionConstraints = WFCModel->Constraints.FindRef(FWaveFunctionCollapseOption::EmptyOption);
445 Перебор — for (const TPair<EWaveFunctionCollapseAdjacency, FWaveFunctionCollapseOptions>& AdjacencyToOptionsPair : EmptyOptionConstraints.AdjacencyToOptionsMap)
447   Перебор — for (const FWaveFunctionCollapseOption& EmptyAdjacentOption : AdjacencyToOptionsPair.Value.Options)
449     Если (EmptyAdjacentOption == FWaveFunctionCollapseOption::EmptyOption)
451       Переходит к следующей итерации — continue;
454     Если (const FWaveFunctionCollapseOptions* OppositeEmptyAdjacenctOptions = EmptyOptionConstraints.AdjacencyToOptionsMap.Find(GetOppositeAdjacency(AdjacencyToOptionsPair.Key)))
456       Перебор — for (const FWaveFunctionCollapseOption& OppositeEmptyAdjacentOption : OppositeEmptyAdjacenctOptions->Options)
458         Если (OppositeEmptyAdjacentOption == FWaveFunctionCollapseOption::EmptyOption)
460           Переходит к следующей итерации — continue;
463         Вызывает EmptyVoidAdjacentKeyOptions.Add(EmptyAdjacentOption)
464         Вызывает EmptyVoidAdjacentAdjacencies.Add(GetOppositeAdjacency(AdjacencyToOptionsPair.Key))
465         Вызывает EmptyVoidAdjacentAdjacentOptions.Add(OppositeEmptyAdjacentOption)
472 Объявляет — const FWaveFunctionCollapseAdjacencyToOptionsMap& VoidOptionConstraints = WFCModel->Constraints.FindRef(FWaveFunctionCollapseOption::VoidOption);
473 Перебор — for (const TPair<EWaveFunctionCollapseAdjacency, FWaveFunctionCollapseOptions>& AdjacencyToOptionsPair : VoidOptionConstraints.AdjacencyToOptionsMap)
475   Перебор — for (const FWaveFunctionCollapseOption& VoidAdjacentOption : AdjacencyToOptionsPair.Value.Options)
477     Если (VoidAdjacentOption == FWaveFunctionCollapseOption::VoidOption)
479       Переходит к следующей итерации — continue;
482     Если (const FWaveFunctionCollapseOptions* OppositeVoidAdjacenctOptions = VoidOptionConstraints.AdjacencyToOptionsMap.Find(GetOppositeAdjacency(AdjacencyToOptionsPair.Key)))
484       Перебор — for (const FWaveFunctionCollapseOption& OppositeVoidAdjacentOption : OppositeVoidAdjacenctOptions->Options)
486         Если (VoidAdjacentOption == FWaveFunctionCollapseOption::VoidOption)
488           Переходит к следующей итерации — continue;
491         Вызывает EmptyVoidAdjacentKeyOptions.Add(VoidAdjacentOption)
492         Вызывает EmptyVoidAdjacentAdjacencies.Add(GetOppositeAdjacency(AdjacencyToOptionsPair.Key))
493         Вызывает EmptyVoidAdjacentAdjacentOptions.Add(OppositeVoidAdjacentOption)
500 Цикл — for (int32 Index = 0; Index < EmptyVoidAdjacentKeyOptions.Num(); Index++)
502   Вызывает WFCModel->AddConstraint(EmptyVoidAdjacentKeyOptions[Index], EmptyVoidAdjacentAdjacencies[Index], EmptyVoidAdjacentAdjacentOptions[Index])
506 Если (bUseUniformWeightDistribution)
508   Вызывает WFCModel->SetAllContributions(1)
510 Вызывает WFCModel->SetOptionContribution(FWaveFunctionCollapseOption::BorderOption, 0)
511 Вызывает WFCModel->SetWeightsFromContributions()
514 Перебор — for (FSoftObjectPath SpawnExclusionAsset : SpawnExclusionAssets)
516   Если (SpawnExclusionAsset.IsValid())
518     Вызывает WFCModel->SpawnExclusion.AddUnique(SpawnExclusionAsset)
```

<a id="sym-356883"></a>

## UWaveFunctionCollapseBPLibrary::GetPositionToOptionMapFromActor

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 523 · function

```
bool UWaveFunctionCollapseBPLibrary::GetPositionToOptionMapFromActor(AActor * Actor,float TileSize,TMap<FIntVector,FWaveFunctionCollapseOption> & PositionToOptionMap)
```

AST · строки 523–587

```
526 Если (!Actor)
528   Вызывает UE_LOGF(LogWFC, Display, "GetPositionToOptionMapFromActor called with a null Actor")
529   Возвращает false
533 Объявляет — FIntVector MinPosition = FIntVector::ZeroValue;
534 Объявляет — FIntVector MaxPosition = FIntVector::ZeroValue;
535 Объявляет — TMap<FIntVector, FWaveFunctionCollapseOption> TmpPositionToOptionMap;
538 Объявляет — TInlineComponentArray<UInstancedStaticMeshComponent*> ISMComponents;
539 Вызывает Actor->GetComponents(ISMComponents)
540 Цикл — for (int32 ISMComponentIndex = 0; ISMComponentIndex < ISMComponents.Num(); ISMComponentIndex++)
542   Объявляет — UInstancedStaticMeshComponent* ISMComponent = ISMComponents[ISMComponentIndex];
543   Объявляет — UStaticMesh* InputStaticMesh = ISMComponent->GetStaticMesh();
544   Если (!InputStaticMesh)
546     Вызывает UE_LOGF(LogWFC, Display, "%ls.%ls contains invalid StaticMesh, skipping.", *Actor->GetFName().ToString(), *ISMComponent->GetFName().ToString())
547     Переходит к следующей итерации — continue;
549   Иначе
551     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ISMComponent->GetInstanceCount(); InstanceIndex++)
553       Объявляет — FTransform InstanceTransform;
554       Вызывает ISMComponent->GetInstanceTransform(InstanceIndex, InstanceTransform)
557       Объявляет — FVector CurrentGridPositionFloat = InstanceTransform.GetLocation() / TileSize;
558       Объявляет — FIntVector CurrentGridPosition = FIntVector(FMath::RoundHalfFromZero(CurrentGridPositionFloat.X), FMath::RoundHalfFromZero(CurrentGridPositionFloat.Y), FMath::RoundHalfFromZero(CurrentGridPositionFloat.Z));
559       Если (TmpPositionToOptionMap.Contains(CurrentGridPosition))
561         Вызывает UE_LOGF(LogWFC, Display, "%ls.%ls Index %d is in an overlapping position, skipping.", *Actor->GetFName().ToString(), *ISMComponent->GetFName().ToString(), InstanceIndex)
562         Переходит к следующей итерации — continue;
566       Записывает в MinPosition.X значение FMath::Min(MinPosition.X, CurrentGridPosition.X)
567       Записывает в MinPosition.Y значение FMath::Min(MinPosition.Y, CurrentGridPosition.Y)
568       Записывает в MinPosition.Z значение FMath::Min(MinPosition.Z, CurrentGridPosition.Z)
569       Записывает в MaxPosition.X значение FMath::Max(MaxPosition.X, CurrentGridPosition.X)
570       Записывает в MaxPosition.Y значение FMath::Max(MaxPosition.Y, CurrentGridPosition.Y)
571       Записывает в MaxPosition.Z значение FMath::Max(MaxPosition.Z, CurrentGridPosition.Z)
574       Объявляет — FWaveFunctionCollapseOption CurrentOption(InputStaticMesh->GetPathName(), InstanceTransform.Rotator(), InstanceTransform.GetScale3D());
575       Вызывает TmpPositionToOptionMap.Add(CurrentGridPosition, CurrentOption)
581 Перебор — for (TPair<FIntVector, FWaveFunctionCollapseOption>& TmpPositionToOption : TmpPositionToOptionMap)
583   Вызывает PositionToOptionMap.Add(TmpPositionToOption.Key - MinPosition, TmpPositionToOption.Value)
586 Возвращает !PositionToOptionMap.IsEmpty()
```

<a id="sym-356884"></a>

## UWaveFunctionCollapseBPLibrary::MakeEmptyOption

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 589 · function

```
FWaveFunctionCollapseOption UWaveFunctionCollapseBPLibrary::MakeEmptyOption()
```

AST · строки 589–592

```
591 Возвращает FWaveFunctionCollapseOption::EmptyOption
```

<a id="sym-356885"></a>

## UWaveFunctionCollapseBPLibrary::MakeBorderOption

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 594 · function

```
FWaveFunctionCollapseOption UWaveFunctionCollapseBPLibrary::MakeBorderOption()
```

AST · строки 594–597

```
596 Возвращает FWaveFunctionCollapseOption::BorderOption
```

<a id="sym-356886"></a>

## UWaveFunctionCollapseBPLibrary::MakeVoidOption

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseBPLibrary.cpp, строка 599 · function

```
FWaveFunctionCollapseOption UWaveFunctionCollapseBPLibrary::MakeVoidOption()
```

AST · строки 599–602

```
601 Возвращает FWaveFunctionCollapseOption::VoidOption
```

<a id="sym-356887"></a>

## FWaveFunctionCollapseEditorCommands::RegisterCommands

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseEditorCommands.cpp, строка 7 · function

```
void FWaveFunctionCollapseEditorCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(WaveFunctionCollapseWidget, "WaveFunctionCollapse", "Wave Function Collapse Tool", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-356888"></a>

## FWaveFunctionCollapseEditorCommands::FWaveFunctionCollapseEditorCommands

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseEditorCommands.h, строка 12 · function

```
FWaveFunctionCollapseEditorCommands::FWaveFunctionCollapseEditorCommands()
```

AST · строки 12–20

```
13 Инициализирует — : TCommands<FWaveFunctionCollapseEditorCommands> ( TEXT("WaveFunctionCollapse"), NSLOCTEXT("Contexts", "WaveFunctionCollapse", "WaveFunctionCollapse Plugin"), NAME_None, FAppStyle::GetAppStyleSetName() )
20 Пустое тело функции.
```

<a id="sym-356889"></a>

## FWaveFunctionCollapseEditorCommands::RegisterCommands

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseEditorCommands.h, строка 22 · prototype

```
void FWaveFunctionCollapseEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0357.md#sym-356887)

<a id="sym-356890"></a>

## UWaveFunctionCollapseModel::AddConstraint

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 10 · function

```
void UWaveFunctionCollapseModel::AddConstraint(const FWaveFunctionCollapseOption & KeyOption,EWaveFunctionCollapseAdjacency Adjacency,const FWaveFunctionCollapseOption & AdjacentOption)
```

AST · строки 10–43

```
12 Вызывает Modify(true)
14 Если (FWaveFunctionCollapseAdjacencyToOptionsMap* AdjacencyToOptionsMap = Constraints.Find(KeyOption))
17   Если (FWaveFunctionCollapseOptions* Options = AdjacencyToOptionsMap->AdjacencyToOptionsMap.Find(Adjacency))
20     Если (!Options->Options.Contains(AdjacentOption))
22       Вызывает Options->Options.Add(AdjacentOption)
23       Обновляет AdjacencyToOptionsMap->Contribution операцией += с 1
26   Иначе
28     Объявляет — FWaveFunctionCollapseOptions NewOptions;
29     Вызывает NewOptions.Options.Add(AdjacentOption)
30     Вызывает AdjacencyToOptionsMap->AdjacencyToOptionsMap.Add(Adjacency, NewOptions)
31     Обновляет AdjacencyToOptionsMap->Contribution операцией += с 1
34 Иначе
36   Объявляет — FWaveFunctionCollapseOptions NewOptions;
37   Вызывает NewOptions.Options.Add(AdjacentOption)
38   Объявляет — FWaveFunctionCollapseAdjacencyToOptionsMap NewAdjacencyToOptionsMap;
39   Вызывает NewAdjacencyToOptionsMap.AdjacencyToOptionsMap.Add(Adjacency, NewOptions)
40   Вызывает Constraints.Add(KeyOption, NewAdjacencyToOptionsMap)
```

<a id="sym-356891"></a>

## UWaveFunctionCollapseModel::GetOptions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 45 · function

```
FWaveFunctionCollapseOptions UWaveFunctionCollapseModel::GetOptions(const FWaveFunctionCollapseOption & KeyOption,EWaveFunctionCollapseAdjacency Adjacency) const
```

AST · строки 45–58

```
48 Если (const FWaveFunctionCollapseAdjacencyToOptionsMap* AdjacencyToOptionsMap = Constraints.Find(KeyOption))
51   Если (const FWaveFunctionCollapseOptions* FoundOptions = AdjacencyToOptionsMap->AdjacencyToOptionsMap.Find(Adjacency))
53     Возвращает *FoundOptions
57 Возвращает FWaveFunctionCollapseOptions()
```

<a id="sym-356892"></a>

## UWaveFunctionCollapseModel::SetWeightsFromContributions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 60 · function

```
void UWaveFunctionCollapseModel::SetWeightsFromContributions()
```

AST · строки 60–78

```
62 Если (Constraints.IsEmpty())
64   Завершает вызов без значения
67 Вызывает Modify(true)
68 Объявляет — int32 SumOfContributions = 0;
69 Перебор — for (TPair<FWaveFunctionCollapseOption, FWaveFunctionCollapseAdjacencyToOptionsMap>& Constraint : Constraints)
71   Обновляет SumOfContributions операцией += с Constraint.Value.Contribution
74 Перебор — for (TPair<FWaveFunctionCollapseOption, FWaveFunctionCollapseAdjacencyToOptionsMap>& Constraint : Constraints)
76   Записывает в Constraint.Value.Weight значение float(Constraint.Value.Contribution) / SumOfContributions
```

<a id="sym-356893"></a>

## UWaveFunctionCollapseModel::SetAllWeights

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 80 · function

```
void UWaveFunctionCollapseModel::SetAllWeights(float Weight)
```

AST · строки 80–92

```
82 Если (Constraints.IsEmpty())
84   Завершает вызов без значения
87 Вызывает Modify(true)
88 Перебор — for (TPair<FWaveFunctionCollapseOption, FWaveFunctionCollapseAdjacencyToOptionsMap>& Constraint : Constraints)
90   Записывает в Constraint.Value.Weight значение Weight
```

<a id="sym-356894"></a>

## UWaveFunctionCollapseModel::SetAllContributions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 94 · function

```
void UWaveFunctionCollapseModel::SetAllContributions(int32 Contribution)
```

AST · строки 94–106

```
96 Если (Constraints.IsEmpty())
98   Завершает вызов без значения
101 Вызывает Modify(true)
102 Перебор — for (TPair<FWaveFunctionCollapseOption, FWaveFunctionCollapseAdjacencyToOptionsMap>& Constraint : Constraints)
104   Записывает в Constraint.Value.Contribution значение Contribution
```

<a id="sym-356895"></a>

## UWaveFunctionCollapseModel::SetOptionContribution

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 108 · function

```
void UWaveFunctionCollapseModel::SetOptionContribution(const FWaveFunctionCollapseOption & Option,int32 Contribution)
```

AST · строки 108–116

```
110 Если (Constraints.Contains(Option))
112   Вызывает Modify(true)
113   Объявляет — FWaveFunctionCollapseAdjacencyToOptionsMap& AdjacencyToOptionsMap = *Constraints.Find(Option);
114   Записывает в AdjacencyToOptionsMap.Contribution значение Contribution
```

<a id="sym-356896"></a>

## UWaveFunctionCollapseModel::GetOptionWeight

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 118 · function

```
float UWaveFunctionCollapseModel::GetOptionWeight(const FWaveFunctionCollapseOption & Option) const
```

AST · строки 118–128

```
120 Если (const FWaveFunctionCollapseAdjacencyToOptionsMap* Constraint = Constraints.Find(Option))
122   Возвращает Constraint->Weight
124 Иначе
126   Возвращает 0
```

<a id="sym-356897"></a>

## UWaveFunctionCollapseModel::GetOptionContribution

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 130 · function

```
int32 UWaveFunctionCollapseModel::GetOptionContribution(const FWaveFunctionCollapseOption & Option) const
```

AST · строки 130–140

```
132 Если (const FWaveFunctionCollapseAdjacencyToOptionsMap* Constraint = Constraints.Find(Option))
134   Возвращает Constraint->Contribution
136 Иначе
138   Возвращает 0
```

<a id="sym-356898"></a>

## UWaveFunctionCollapseModel::GetConstraintCount

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 142 · function

```
int32 UWaveFunctionCollapseModel::GetConstraintCount() const
```

AST · строки 142–153

```
144 Объявляет — int32 ConstraintCount = 0;
145 Перебор — for (const TPair<FWaveFunctionCollapseOption, FWaveFunctionCollapseAdjacencyToOptionsMap>& Constraint : Constraints)
147   Перебор — for (const TPair<EWaveFunctionCollapseAdjacency, FWaveFunctionCollapseOptions>& AdjacencyToOptions : Constraint.Value.AdjacencyToOptionsMap)
149     Обновляет ConstraintCount операцией += с AdjacencyToOptions.Value.Options.Num()
152 Возвращает ConstraintCount
```

<a id="sym-356899"></a>

## UWaveFunctionCollapseModel::SwapMeshes

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseModel.cpp, строка 155 · function

```
void UWaveFunctionCollapseModel::SwapMeshes(TMap<UStaticMesh *,UStaticMesh * > SourceToTargetMeshMap)
```

AST · строки 155–181

```
157 Вызывает Modify(true)
158 Перебор — for (TPair<UStaticMesh*, UStaticMesh*>& SourceToTargetMesh : SourceToTargetMeshMap)
160   Объявляет — UStaticMesh* SourceMesh = SourceToTargetMesh.Key;
161   Объявляет — UStaticMesh* TargetMesh = SourceToTargetMesh.Value;
162   Перебор — for (TPair<FWaveFunctionCollapseOption, FWaveFunctionCollapseAdjacencyToOptionsMap>& Constraint : Constraints)
164     Если (Constraint.Key.BaseObject == SourceMesh)
166       Записывает в Constraint.Key.BaseObject значение TargetMesh
169     Перебор — for (TPair<EWaveFunctionCollapseAdjacency, FWaveFunctionCollapseOptions>& AdjacencyToOptions : Constraint.Value.AdjacencyToOptionsMap)
171       Перебор — for (FWaveFunctionCollapseOption& Option : AdjacencyToOptions.Value.Options)
173         Если (Option.BaseObject == SourceMesh)
175           Записывает в Option.BaseObject значение TargetMesh
```

<a id="sym-356900"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogWFC)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-356901"></a>

## UWaveFunctionCollapseSubsystem::Collapse

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 14 · function

```
AActor * UWaveFunctionCollapseSubsystem::Collapse(int32 TryCount,int32 RandomSeed)
```

AST · строки 14–82

```
16 Если (!WFCModel)
18   Вызывает UE_LOGF(LogWFC, Error, "Invalid WFC Model")
19   Возвращает nullptr
22 Вызывает UE_LOGF(LogWFC, Display, "Starting WFC - Model: %ls, Resolution %dx%dx%d", *WFCModel->GetFName().ToString(), Resolution.X, Resolution.Y, Resolution.Z)
25 Объявляет — int32 ChosenRandomSeed = (RandomSeed != 0 ? RandomSeed : FMath::RandRange(1, TNumericLimits<int32>::Max()));
27 Объявляет — int32 ArrayReserveValue = Resolution.X * Resolution.Y * Resolution.Z;
28 Объявляет — TArray<FWaveFunctionCollapseTile> Tiles;
29 Объявляет — TArray<int32> RemainingTiles;
30 Объявляет — TMap<int32, FWaveFunctionCollapseQueueElement> ObservationQueue;
31 Вызывает Tiles.Reserve(ArrayReserveValue)
32 Вызывает RemainingTiles.Reserve(ArrayReserveValue)
34 Вызывает InitializeWFC(Tiles, RemainingTiles)
36 Объявляет — bool bSuccessfulSolve = false;
38 Если (TryCount > 1)
41   Объявляет — TArray<FWaveFunctionCollapseTile> TilesCopy = Tiles;
42   Объявляет — TArray<int32> RemainingTilesCopy = RemainingTiles;
44   Объявляет — int32 CurrentTry = 1;
45   Записывает в bSuccessfulSolve значение ObservationPropagation(Tiles, RemainingTiles, ObservationQueue, ChosenRandomSeed)
46   Объявляет — FRandomStream RandomStream(ChosenRandomSeed);
47   Цикл с условием — while (!bSuccessfulSolve && CurrentTry<TryCount)
49     Обновляет CurrentTry операцией += с 1
50     Вызывает UE_LOGF(LogWFC, Warning, "Failed with Seed Value: %d. Trying again.  Attempt number: %d", ChosenRandomSeed, CurrentTry)
51     Записывает в ChosenRandomSeed значение RandomStream.RandRange(1, TNumericLimits<int32>::Max())
54     Записывает в Tiles значение TilesCopy
55     Записывает в RemainingTiles значение RemainingTilesCopy
56     Вызывает ObservationQueue.Empty()
57     Записывает в bSuccessfulSolve значение ObservationPropagation(Tiles, RemainingTiles, ObservationQueue, ChosenRandomSeed)
60 Иначе
60   Если (TryCount == 1)
62     Записывает в bSuccessfulSolve значение ObservationPropagation(Tiles, RemainingTiles, ObservationQueue, ChosenRandomSeed)
64   Иначе
66     Вызывает UE_LOGF(LogWFC, Error, "Invalid TryCount on Collapse: %d", TryCount)
67     Возвращает nullptr
71 Если (bSuccessfulSolve)
73   Объявляет — AActor* SpawnedActor = SpawnActorFromTiles(Tiles);
74   Вызывает UE_LOGF(LogWFC, Display, "Success! Seed Value: %d. Spawned Actor: %ls", ChosenRandomSeed, *SpawnedActor->GetActorLabel())
75   Возвращает SpawnedActor
77 Иначе
79   Вызывает UE_LOGF(LogWFC, Error, "Failed after %d tries.", TryCount)
80   Возвращает nullptr
```

<a id="sym-356902"></a>

## UWaveFunctionCollapseSubsystem::InitializeWFC

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 84 · function

```
void UWaveFunctionCollapseSubsystem::InitializeWFC(TArray<FWaveFunctionCollapseTile> & Tiles,TArray<int32> & RemainingTiles)
```

AST · строки 84–165

```
86 Объявляет — FWaveFunctionCollapseTile InitialTile;
87 Объявляет — int32 SwapIndex = 0;
89 Если (BuildInitialTile(InitialTile))
91   Объявляет — float MinEntropy = InitialTile.ShannonEntropy;
92   Цикл — for (int32 Z = 0;Z < Resolution.Z; Z++)
94     Цикл — for (int32 Y = 0;Y < Resolution.Y; Y++)
96       Цикл — for (int32 X = 0;X < Resolution.X; X++)
99         Если (FWaveFunctionCollapseOption* StarterOption = StarterOptions.Find(FIntVector(X, Y, Z)))
101           Объявляет — FWaveFunctionCollapseTile StarterTile;
102           Вызывает StarterTile.RemainingOptions.Add(*StarterOption)
103           Записывает в StarterTile.ShannonEntropy значение UWaveFunctionCollapseBPLibrary::CalculateShannonEntropy(StarterTile.RemainingOptions, WFCModel)
104           Вызывает Tiles.Add(StarterTile)
105           Вызывает RemainingTiles.Add(UWaveFunctionCollapseBPLibrary::PositionAsIndex(FIntVector(X, Y, Z), Resolution))
108           Если (StarterTile.ShannonEntropy < MinEntropy)
110             Вызывает RemainingTiles.Swap(0, RemainingTiles.Num() - 1)
111             Записывает в MinEntropy значение StarterTile.ShannonEntropy
112             Записывает в SwapIndex значение 0
116           Иначе
116             Если (StarterTile.ShannonEntropy == MinEntropy && StarterTile.ShannonEntropy != InitialTile.ShannonEntropy)
118               Обновляет SwapIndex операцией += с 1
119               Вызывает RemainingTiles.Swap(SwapIndex, RemainingTiles.Num() - 1)
124         Иначе
124           Если (IsPositionInnerBorder(FIntVector(X, Y, Z)) && (bUseEmptyBorder || WFCModel->Constraints.Contains(FWaveFunctionCollapseOption::BorderOption)))
127             Объявляет — FWaveFunctionCollapseTile BorderTile;
128             Записывает в BorderTile.RemainingOptions значение GetInnerBorderOptions(FIntVector(X, Y, Z), InitialTile.RemainingOptions)
129             Записывает в BorderTile.ShannonEntropy значение UWaveFunctionCollapseBPLibrary::CalculateShannonEntropy(BorderTile.RemainingOptions, WFCModel)
130             Вызывает Tiles.Add(BorderTile)
131             Вызывает RemainingTiles.Add(UWaveFunctionCollapseBPLibrary::PositionAsIndex(FIntVector(X, Y, Z), Resolution))
134             Если (BorderTile.ShannonEntropy < MinEntropy)
136               Вызывает RemainingTiles.Swap(0, RemainingTiles.Num() - 1)
137               Записывает в MinEntropy значение BorderTile.ShannonEntropy
138               Записывает в SwapIndex значение 0
142             Иначе
142               Если (BorderTile.ShannonEntropy == MinEntropy && BorderTile.ShannonEntropy != InitialTile.ShannonEntropy)
144                 Обновляет SwapIndex операцией += с 1
145                 Вызывает RemainingTiles.Swap(SwapIndex, RemainingTiles.Num() - 1)
150           Иначе
152             Вызывает Tiles.Add(InitialTile)
153             Вызывает RemainingTiles.Add(UWaveFunctionCollapseBPLibrary::PositionAsIndex(FIntVector(X, Y, Z), Resolution))
158   Вызывает StarterOptions.Empty()
160 Иначе
162   Вызывает UE_LOGF(LogWFC, Error, "Could not create Initial Tile from Model")
```

<a id="sym-356903"></a>

## UWaveFunctionCollapseSubsystem::BuildInitialTile

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 167 · function

```
bool UWaveFunctionCollapseSubsystem::BuildInitialTile(FWaveFunctionCollapseTile & InitialTile)
```

AST · строки 167–188

```
169 Объявляет — TArray<FWaveFunctionCollapseOption> InitialOptions;
170 Перебор — for (const TPair< FWaveFunctionCollapseOption, FWaveFunctionCollapseAdjacencyToOptionsMap>& Constraint : WFCModel->Constraints)
172   Если (Constraint.Key.BaseObject != FWaveFunctionCollapseOption::BorderOption.BaseObject)
174     Вызывает InitialOptions.Add(Constraint.Key)
178 Если (!InitialOptions.IsEmpty())
180   Записывает в InitialTile.RemainingOptions значение InitialOptions
181   Записывает в InitialTile.ShannonEntropy значение UWaveFunctionCollapseBPLibrary::CalculateShannonEntropy(InitialOptions, WFCModel)
182   Возвращает true
184 Иначе
186   Возвращает false
```

<a id="sym-356904"></a>

## UWaveFunctionCollapseSubsystem::GetInnerBorderOptions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 190 · function

```
TArray<FWaveFunctionCollapseOption> UWaveFunctionCollapseSubsystem::GetInnerBorderOptions(FIntVector Position,const TArray<FWaveFunctionCollapseOption> & InitialOptions)
```

AST · строки 190–233

```
192 Объявляет — TArray<FWaveFunctionCollapseOption> InnerBorderOptions;
193 Объявляет — TArray<FWaveFunctionCollapseOption> InnerBorderOptionsToRemove;
194 Записывает в InnerBorderOptions значение InitialOptions
197 Если (Position.X == 0)
199   Вызывает GatherInnerBorderOptionsToRemove(EWaveFunctionCollapseAdjacency::Front, InnerBorderOptions, InnerBorderOptionsToRemove)
201 Если (Position.X == Resolution.X - 1)
203   Вызывает GatherInnerBorderOptionsToRemove(EWaveFunctionCollapseAdjacency::Back, InnerBorderOptions, InnerBorderOptionsToRemove)
205 Если (Position.Y == 0)
207   Вызывает GatherInnerBorderOptionsToRemove(EWaveFunctionCollapseAdjacency::Right, InnerBorderOptions, InnerBorderOptionsToRemove)
209 Если (Position.Y == Resolution.Y - 1)
211   Вызывает GatherInnerBorderOptionsToRemove(EWaveFunctionCollapseAdjacency::Left, InnerBorderOptions, InnerBorderOptionsToRemove)
213 Если (Position.Z == 0)
215   Вызывает GatherInnerBorderOptionsToRemove(EWaveFunctionCollapseAdjacency::Up, InnerBorderOptions, InnerBorderOptionsToRemove)
217 Если (Position.Z == Resolution.Z - 1)
219   Вызывает GatherInnerBorderOptionsToRemove(EWaveFunctionCollapseAdjacency::Down, InnerBorderOptions, InnerBorderOptionsToRemove)
223 Если (!InnerBorderOptionsToRemove.IsEmpty())
225   Перебор — for (FWaveFunctionCollapseOption& RemoveThisOption : InnerBorderOptionsToRemove)
227     Вызывает InnerBorderOptions.RemoveSingleSwap(RemoveThisOption, EAllowShrinking::No)
229   Вызывает InnerBorderOptions.Shrink()
232 Возвращает InnerBorderOptions
```

<a id="sym-356905"></a>

## UWaveFunctionCollapseSubsystem::GatherInnerBorderOptionsToRemove

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 235 · function

```
void UWaveFunctionCollapseSubsystem::GatherInnerBorderOptionsToRemove(EWaveFunctionCollapseAdjacency Adjacency,const TArray<FWaveFunctionCollapseOption> & InitialOptions,TArray<FWaveFunctionCollapseOption> & OutBorderOptionsToRemove)
```

AST · строки 235–268

```
237 Объявляет — bool bFoundBorderOptions = false;
238 Перебор — for (const FWaveFunctionCollapseOption& InitialOption : InitialOptions)
241   Если (FWaveFunctionCollapseAdjacencyToOptionsMap* FoundBorderAdjacencyToOptionsMap = WFCModel->Constraints.Find(FWaveFunctionCollapseOption::BorderOption))
243     Если (FWaveFunctionCollapseOptions* FoundBorderOptions = FoundBorderAdjacencyToOptionsMap->AdjacencyToOptionsMap.Find(Adjacency))
245       Если (!FoundBorderOptions->Options.Contains(InitialOption))
247         Вызывает OutBorderOptionsToRemove.AddUnique(InitialOption)
248         Записывает в bFoundBorderOptions значение true
254   Если (bUseEmptyBorder && !bFoundBorderOptions)
256     Если (FWaveFunctionCollapseAdjacencyToOptionsMap* FoundEmptyAdjacencyToOptionsMap = WFCModel->Constraints.Find(FWaveFunctionCollapseOption::EmptyOption))
258       Если (FWaveFunctionCollapseOptions* FoundEmptyOptions = FoundEmptyAdjacencyToOptionsMap->AdjacencyToOptionsMap.Find(Adjacency))
260         Если (!FoundEmptyOptions->Options.Contains(InitialOption))
262           Вызывает OutBorderOptionsToRemove.AddUnique(InitialOption)
```

<a id="sym-356906"></a>

## UWaveFunctionCollapseSubsystem::IsPositionInnerBorder

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 270 · function

```
bool UWaveFunctionCollapseSubsystem::IsPositionInnerBorder(FIntVector Position)
```

AST · строки 270–278

```
272 Возвращает (Position.X == 0 || Position.Y == 0 || Position.Z == 0 || Position.X == Resolution.X - 1 || Position.Y == Resolution.Y - 1 || Position.Z == Resolution.Z - 1)
```

<a id="sym-356907"></a>

## UWaveFunctionCollapseSubsystem::Observe

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 280 · function

```
bool UWaveFunctionCollapseSubsystem::Observe(TArray<FWaveFunctionCollapseTile> & Tiles,TArray<int32> & RemainingTiles,TMap<int32,FWaveFunctionCollapseQueueElement> & ObservationQueue,int32 RandomSeed)
```

AST · строки 280–390

```
285 Объявляет — float MinEntropy = 0;
286 Объявляет — int32 LastSameMinEntropyIndex = 0;
287 Объявляет — int32 SelectedMinEntropyIndex = 0;
288 Объявляет — int32 MinEntropyIndex = 0;
289 Объявляет — FRandomStream RandomStream(RandomSeed);
292 Если (RemainingTiles.Num() > 1)
294   Цикл — for (int32 index = 0; index<RemainingTiles.Num(); index++)
296     Если (index == 0)
298       Записывает в MinEntropy значение Tiles[RemainingTiles[index]].ShannonEntropy
300     Иначе
302       Если (Tiles[RemainingTiles[index]].ShannonEntropy > MinEntropy)
304         Выходит из ближайшего цикла или switch — break;
306       Иначе
308         Обновляет LastSameMinEntropyIndex операцией += с 1
312   Записывает в SelectedMinEntropyIndex значение RandomStream.RandRange(0, LastSameMinEntropyIndex)
313   Записывает в MinEntropyIndex значение RemainingTiles[SelectedMinEntropyIndex]
315 Иначе
317   Записывает в MinEntropyIndex значение RemainingTiles[0]
321 Объявляет — TArray<float> CumulativeDensity;
322 Вызывает CumulativeDensity.Reserve(Tiles[MinEntropyIndex].RemainingOptions.Num())
323 Объявляет — float CumulativeWeight = 0;
324 Перебор — for (FWaveFunctionCollapseOption& Option : Tiles[MinEntropyIndex].RemainingOptions)
326   Обновляет CumulativeWeight операцией += с WFCModel->Constraints.Find(Option)->Weight
327   Вызывает CumulativeDensity.Add(CumulativeWeight)
330 Объявляет — int32 SelectedOptionIndex = 0;
331 Объявляет — float RandomDensity = RandomStream.FRandRange(0.0f, CumulativeDensity.Last());
332 Цикл — for (int32 Index = 0; Index < CumulativeDensity.Num(); Index++)
334   Если (CumulativeDensity[Index] > RandomDensity)
336     Записывает в SelectedOptionIndex значение Index
337     Выходит из ближайшего цикла или switch — break;
342 Записывает в Tiles[MinEntropyIndex] значение FWaveFunctionCollapseTile(Tiles[MinEntropyIndex].RemainingOptions[SelectedOptionIndex], TNumericLimits<float>::Max())
344 Если (SelectedMinEntropyIndex != LastSameMinEntropyIndex)
346   Вызывает RemainingTiles.Swap(SelectedMinEntropyIndex, LastSameMinEntropyIndex)
348 Вызывает RemainingTiles.RemoveAtSwap(LastSameMinEntropyIndex)
350 Если (!RemainingTiles.IsEmpty())
353   Если (Tiles[RemainingTiles[0]].ShannonEntropy != MinEntropy)
355     Объявляет — int32 SwapToIndex = 0;
356     Цикл — for (int32 index = 0; index < RemainingTiles.Num(); index++)
358       Если (index == 0)
360         Записывает в MinEntropy значение Tiles[RemainingTiles[index]].ShannonEntropy
362       Иначе
364         Если (Tiles[RemainingTiles[index]].ShannonEntropy < MinEntropy)
366           Записывает в SwapToIndex значение 0
367           Записывает в MinEntropy значение Tiles[RemainingTiles[index]].ShannonEntropy
368           Вызывает RemainingTiles.Swap(SwapToIndex, index)
370         Иначе
370           Если (Tiles[RemainingTiles[index]].ShannonEntropy == MinEntropy)
372             Обновляет SwapToIndex операцией += с 1
373             Вызывает RemainingTiles.Swap(SwapToIndex, index)
380   Вызывает AddAdjacentIndicesToQueue(MinEntropyIndex, RemainingTiles, ObservationQueue)
383   Возвращает true
385 Иначе
388   Возвращает false
```

<a id="sym-356908"></a>

## UWaveFunctionCollapseSubsystem::AddAdjacentIndicesToQueue

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 392 · function

```
void UWaveFunctionCollapseSubsystem::AddAdjacentIndicesToQueue(int32 CenterIndex,const TArray<int32> & RemainingTiles,TMap<int32,FWaveFunctionCollapseQueueElement> & OutQueue)
```

AST · строки 392–425

```
394 Объявляет — FIntVector Position = UWaveFunctionCollapseBPLibrary::IndexAsPosition(CenterIndex, Resolution);
395 Если (Position.X + 1 < Resolution.X && RemainingTiles.Contains(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(1, 0, 0), Resolution)))
397   Вызывает OutQueue.Add(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(1, 0, 0), Resolution), FWaveFunctionCollapseQueueElement(CenterIndex, EWaveFunctionCollapseAdjacency::Front))
400 Если (Position.X - 1 >= 0 && RemainingTiles.Contains(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(-1, 0, 0), Resolution)))
402   Вызывает OutQueue.Add(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(-1, 0, 0), Resolution), FWaveFunctionCollapseQueueElement(CenterIndex, EWaveFunctionCollapseAdjacency::Back))
405 Если (Position.Y + 1 < Resolution.Y && RemainingTiles.Contains(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(0, 1, 0), Resolution)))
407   Вызывает OutQueue.Add(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(0, 1, 0), Resolution), FWaveFunctionCollapseQueueElement(CenterIndex, EWaveFunctionCollapseAdjacency::Right))
410 Если (Position.Y - 1 >= 0 && RemainingTiles.Contains(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(0, -1, 0), Resolution)))
412   Вызывает OutQueue.Add(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(0, -1, 0), Resolution), FWaveFunctionCollapseQueueElement(CenterIndex, EWaveFunctionCollapseAdjacency::Left))
415 Если (Position.Z + 1 < Resolution.Z && RemainingTiles.Contains(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(0, 0, 1), Resolution)))
417   Вызывает OutQueue.Add(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(0, 0, 1), Resolution), FWaveFunctionCollapseQueueElement(CenterIndex, EWaveFunctionCollapseAdjacency::Up))
420 Если (Position.Z - 1 >= 0 && RemainingTiles.Contains(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(0, 0, -1), Resolution)))
422   Вызывает OutQueue.Add(UWaveFunctionCollapseBPLibrary::PositionAsIndex(Position + FIntVector(0, 0, -1), Resolution), FWaveFunctionCollapseQueueElement(CenterIndex, EWaveFunctionCollapseAdjacency::Down))
```

<a id="sym-356909"></a>

## UWaveFunctionCollapseSubsystem::Propagate

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 427 · function

```
bool UWaveFunctionCollapseSubsystem::Propagate(TArray<FWaveFunctionCollapseTile> & Tiles,TArray<int32> & RemainingTiles,TMap<int32,FWaveFunctionCollapseQueueElement> & ObservationQueue,int32 & PropagationCount)
```

AST · строки 427–531

```
432 Объявляет — TMap<int32, FWaveFunctionCollapseQueueElement> PropagationQueue;
434 Цикл с условием — while (!ObservationQueue.IsEmpty())
436   Перебор — for (TPair<int32, FWaveFunctionCollapseQueueElement>& ObservationAdjacenctElement : ObservationQueue)
439     Если (!RemainingTiles.Contains(ObservationAdjacenctElement.Key))
441       Переходит к следующей итерации — continue;
444     Объявляет — TArray<FWaveFunctionCollapseOption>& ObservationRemainingOptions = Tiles[ObservationAdjacenctElement.Key].RemainingOptions;
447     Объявляет — TArray<FWaveFunctionCollapseOption> OptionsToCheckAgainst;
448     Вызывает OptionsToCheckAgainst.Reserve(WFCModel->Constraints.Num())
449     Перебор — for (FWaveFunctionCollapseOption& CenterOption : Tiles[ObservationAdjacenctElement.Value.CenterObjectIndex].RemainingOptions)
451       Перебор — for (FWaveFunctionCollapseOption& Option : WFCModel->Constraints.FindRef(CenterOption).AdjacencyToOptionsMap.FindRef(ObservationAdjacenctElement.Value.Adjacency).Options)
453         Вызывает OptionsToCheckAgainst.AddUnique(Option)
458     Объявляет — bool bAddToPropagationQueue = false;
459     Объявляет — TArray<FWaveFunctionCollapseOption> TmpRemainingOptionsAccumulation;
460     Вызывает TmpRemainingOptionsAccumulation.Reserve(ObservationRemainingOptions.Num())
461     Перебор — for (FWaveFunctionCollapseOption& ObservationRemainingOption : ObservationRemainingOptions)
463       Если (OptionsToCheckAgainst.Contains(ObservationRemainingOption))
465         Вызывает TmpRemainingOptionsAccumulation.AddUnique(ObservationRemainingOption)
467       Иначе
469         Записывает в bAddToPropagationQueue значение true
474     Если (bAddToPropagationQueue)
476       Если (!TmpRemainingOptionsAccumulation.IsEmpty())
478         Вызывает AddAdjacentIndicesToQueue(ObservationAdjacenctElement.Key, RemainingTiles, PropagationQueue)
481         Объявляет — float MinEntropy = Tiles[RemainingTiles[0]].ShannonEntropy;
482         Объявляет — float NewEntropy = UWaveFunctionCollapseBPLibrary::CalculateShannonEntropy(TmpRemainingOptionsAccumulation, WFCModel);
483         Объявляет — int32 CurrentRemainingTileIndex;
486         Если (NewEntropy < MinEntropy)
488           Записывает в MinEntropy значение NewEntropy
489           Записывает в CurrentRemainingTileIndex значение RemainingTiles.Find(ObservationAdjacenctElement.Key)
490           Если (CurrentRemainingTileIndex != 0)
492             Вызывает RemainingTiles.Swap(0, CurrentRemainingTileIndex)
495         Иначе
495           Если (NewEntropy == MinEntropy)
497             Записывает в CurrentRemainingTileIndex значение RemainingTiles.Find(ObservationAdjacenctElement.Key)
498             Цикл — for (int32 Index = 1; Index < RemainingTiles.Num(); Index++)
500               Если (MinEntropy != Tiles[RemainingTiles[Index]].ShannonEntropy)
502                 Если (CurrentRemainingTileIndex != Index)
504                   Вызывает RemainingTiles.Swap(Index, CurrentRemainingTileIndex)
506                 Выходит из ближайшего цикла или switch — break;
511         Записывает в Tiles[ObservationAdjacenctElement.Key] значение FWaveFunctionCollapseTile(TmpRemainingOptionsAccumulation, NewEntropy)
513       Иначе
516         Вызывает UE_LOGF(LogWFC, Error, "Encountered Contradiction on Index %d", ObservationAdjacenctElement.Key)
517         Возвращает false
522   Записывает в ObservationQueue значение PropagationQueue
523   Если (!PropagationQueue.IsEmpty())
525     Обновляет PropagationCount операцией += с 1
526     Вызывает PropagationQueue.Reset()
530 Возвращает true
```

<a id="sym-356910"></a>

## UWaveFunctionCollapseSubsystem::ObservationPropagation

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 533 · function

```
bool UWaveFunctionCollapseSubsystem::ObservationPropagation(TArray<FWaveFunctionCollapseTile> & Tiles,TArray<int32> & RemainingTiles,TMap<int32,FWaveFunctionCollapseQueueElement> & ObservationQueue,int32 RandomSeed)
```

AST · строки 533–554

```
538 Объявляет — int32 PropagationCount = 1;
539 Объявляет — int32 MutatedRandomSeed = RandomSeed;
541 Цикл с условием — while (Observe(Tiles, RemainingTiles, ObservationQueue, MutatedRandomSeed))
543   Если (!Propagate(Tiles, RemainingTiles, ObservationQueue, PropagationCount))
545     Возвращает false
549   Операция — MutatedRandomSeed--
553 Возвращает !AreAllTilesNonSpawnable(Tiles)
```

<a id="sym-356911"></a>

## UWaveFunctionCollapseSubsystem::AddNamedInstanceComponent

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 556 · function

```
UActorComponent * UWaveFunctionCollapseSubsystem::AddNamedInstanceComponent(AActor * Actor,TSubclassOf<UActorComponent> ComponentClass,FName ComponentName)
```

AST · строки 556–574

```
558 Вызывает Actor->Modify()
560 Объявляет — int32 Counter = 1;
561 Объявляет — FName ComponentInstanceName = ComponentName;
562 Цикл с условием — while (!FComponentEditorUtils::IsComponentNameAvailable(ComponentInstanceName.ToString(), Actor))
564   Записывает в ComponentInstanceName значение FName(*FString::Printf(TEXT("%s_%d"), *ComponentName.ToString(), Counter++))
566 Объявляет — UActorComponent* InstanceComponent = NewObject<UActorComponent>(Actor, ComponentClass, ComponentInstanceName, RF_Transactional);
567 Если (InstanceComponent)
569   Вызывает Actor->AddInstanceComponent(InstanceComponent)
570   Вызывает Actor->FinishAddComponent(InstanceComponent, false, FTransform::Identity)
571   Вызывает Actor->RerunConstructionScripts()
573 Возвращает InstanceComponent
```

<a id="sym-356912"></a>

## UWaveFunctionCollapseSubsystem::SpawnActorFromTiles

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 576 · function

```
AActor * UWaveFunctionCollapseSubsystem::SpawnActorFromTiles(const TArray<FWaveFunctionCollapseTile> & Tiles)
```

AST · строки 576–661

```
578 Объявляет — UEditorActorSubsystem* EditorActorSubsystem = GEditor->GetEditorSubsystem<UEditorActorSubsystem>();
580 Объявляет — AActor* SpawnedActor = EditorActorSubsystem->SpawnActorFromClass(AActor::StaticClass(), FVector::ZeroVector);
581 Вызывает SpawnedActor->GetRootComponent()->SetMobility(EComponentMobility::Static)
582 Вызывает SpawnedActor->SetActorLocationAndRotation(OriginLocation, Orientation)
583 Вызывает FActorLabelUtilities::SetActorLabelUnique(SpawnedActor, WFCModel->GetFName().ToString())
586 Объявляет — TMap<FSoftObjectPath, UInstancedStaticMeshComponent*> BaseObjectToISM;
587 Цикл — for (int32 index = 0; index < Tiles.Num(); index++)
589   Если (Tiles[index].RemainingOptions.Num() != 1)
591     Переходит к следующей итерации — continue;
595   Объявляет — FSoftObjectPath BaseObject = Tiles[index].RemainingOptions[0].BaseObject;
596   Если (BaseObject == FWaveFunctionCollapseOption::EmptyOption.BaseObject || BaseObject == FWaveFunctionCollapseOption::VoidOption.BaseObject)
599     Переходит к следующей итерации — continue;
603   Если (WFCModel->SpawnExclusion.Contains(BaseObject))
605     Переходит к следующей итерации — continue;
608   Объявляет — UObject* LoadedObject = BaseObject.TryLoad();
609   Если (LoadedObject)
611     Объявляет — FRotator BaseRotator = Tiles[index].RemainingOptions[0].BaseRotator;
612     Объявляет — FVector BaseScale3D = Tiles[index].RemainingOptions[0].BaseScale3D;
613     Объявляет — FVector PositionOffset = FVector(WFCModel->TileSize * 0.5f);
614     Объявляет — FVector TilePosition = (FVector(UWaveFunctionCollapseBPLibrary::IndexAsPosition(index, Resolution)) * WFCModel->TileSize) + PositionOffset;
617     Если (UStaticMesh* LoadedStaticMesh = Cast<UStaticMesh>(LoadedObject))
619       Объявляет — UInstancedStaticMeshComponent* ISMComponent;
620       Если (UInstancedStaticMeshComponent** FoundISMComponentPtr = BaseObjectToISM.Find(BaseObject))
622         Записывает в ISMComponent значение *FoundISMComponentPtr
624       Иначе
626         Записывает в ISMComponent значение Cast<UInstancedStaticMeshComponent>(UWaveFunctionCollapseSubsystem::AddNamedInstanceComponent(SpawnedActor, UInstancedStaticMeshComponent::StaticClass(), LoadedObject->GetFName()))
627         Вызывает BaseObjectToISM.Add(BaseObject, ISMComponent)
629       Вызывает ISMComponent->SetStaticMesh(LoadedStaticMesh)
630       Вызывает ISMComponent->SetMobility(EComponentMobility::Static)
631       Вызывает ISMComponent->AddInstance(FTransform(BaseRotator, TilePosition, BaseScale3D))
634     Иначе
634       Если (UBlueprint* LoadedBlueprint = Cast<UBlueprint>(LoadedObject))
636         Объявляет — const TSubclassOf<UObject> GeneratedClass = LoadedBlueprint->GeneratedClass;
639         Если (!(GeneratedClass->GetClass()->HasAnyClassFlags(CLASS_NotPlaceable | CLASS_Deprecated | CLASS_Abstract)) && GeneratedClass->GetClass()->IsChildOf(AActor::StaticClass()))
642           Объявляет — UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(UWaveFunctionCollapseSubsystem::AddNamedInstanceComponent(SpawnedActor, UChildActorComponent::StaticClass(), LoadedObject->GetFName()));
643           Вызывает ChildActorComponent->SetChildActorClass(*GeneratedClass)
644           Вызывает ChildActorComponent->SetRelativeLocation(TilePosition)
645           Вызывает ChildActorComponent->SetRelativeRotation(BaseRotator)
646           Вызывает ChildActorComponent->SetRelativeScale3D(BaseScale3D)
649       Иначе
651         Вызывает UE_LOGF(LogWFC, Warning, "Invalid Type, skipping: %ls", *BaseObject.ToString())
654   Иначе
656     Вызывает UE_LOGF(LogWFC, Warning, "Unable to load object, skipping: %ls", *BaseObject.ToString())
660 Возвращает SpawnedActor
```

<a id="sym-356913"></a>

## UWaveFunctionCollapseSubsystem::AreAllTilesNonSpawnable

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 663 · function

```
bool UWaveFunctionCollapseSubsystem::AreAllTilesNonSpawnable(const TArray<FWaveFunctionCollapseTile> & Tiles)
```

AST · строки 663–681

```
665 Объявляет — bool bAllTilesAreNonSpawnable = true;
666 Цикл — for (int32 index = 0; index < Tiles.Num(); index++)
668   Если (Tiles[index].RemainingOptions.Num() == 1)
670     Объявляет — FSoftObjectPath BaseObject = Tiles[index].RemainingOptions[0].BaseObject;
671     Если (!(BaseObject == FWaveFunctionCollapseOption::EmptyOption.BaseObject || BaseObject == FWaveFunctionCollapseOption::VoidOption.BaseObject || WFCModel->SpawnExclusion.Contains(BaseObject)))
675       Записывает в bAllTilesAreNonSpawnable значение false
676       Выходит из ближайшего цикла или switch — break;
680 Возвращает bAllTilesAreNonSpawnable
```

<a id="sym-356914"></a>

## UWaveFunctionCollapseSubsystem::DeriveGridFromTransformBounds

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 683 · function

```
void UWaveFunctionCollapseSubsystem::DeriveGridFromTransformBounds(const TArray<FTransform> & Transforms)
```

AST · строки 683–770

```
685 Если (Transforms.IsEmpty())
687   Вызывает UE_LOGF(LogWFC, Error, "Empty Transform Array.")
688   Завершает вызов без значения
691 Объявляет — FVector TransformPivot;
692 Объявляет — FVector AxisAlignedPoint = FVector::ZeroVector;
693 Объявляет — FVector MinBound = FVector::ZeroVector;
694 Объявляет — FVector MaxBound = FVector::ZeroVector;
695 Объявляет — TMap<FIntVector, int32> PositionToPointCount;
696 Объявляет — float TransformOrientation = Transforms[0].GetRotation().Rotator().Yaw;
698 Объявляет — float CosOrientation = FMath::Cos(PI / (180.f) * -TransformOrientation);
699 Объявляет — float SinOrientation = FMath::Sin(PI / (180.f) * -TransformOrientation);
700 Объявляет — float UnitScale = 1.0f;
702 Цикл — for (int32 index = 0; index < Transforms.Num(); index++)
704   Если (index == 0)
706     Записывает в TransformPivot значение Transforms[index].GetLocation() * UnitScale
708   Иначе
710     Объявляет — FVector OffsetPoint = Transforms[index].GetLocation() * UnitScale - TransformPivot;
711     Записывает в AxisAlignedPoint.X значение (OffsetPoint.X * CosOrientation) - (OffsetPoint.Y * SinOrientation)
712     Записывает в AxisAlignedPoint.Y значение (OffsetPoint.X * SinOrientation) + (OffsetPoint.Y * CosOrientation)
713     Записывает в AxisAlignedPoint.Z значение OffsetPoint.Z
714     Записывает в MinBound.X значение FMath::Min(AxisAlignedPoint.X, MinBound.X)
715     Записывает в MinBound.Y значение FMath::Min(AxisAlignedPoint.Y, MinBound.Y)
716     Записывает в MinBound.Z значение FMath::Min(AxisAlignedPoint.Z, MinBound.Z)
717     Записывает в MaxBound.X значение FMath::Max(AxisAlignedPoint.X, MaxBound.X)
718     Записывает в MaxBound.Y значение FMath::Max(AxisAlignedPoint.Y, MaxBound.Y)
719     Записывает в MaxBound.Z значение FMath::Max(AxisAlignedPoint.Z, MaxBound.Z)
722   Объявляет — FIntVector PointPosition;
723   Записывает в PointPosition.X значение (int32)FMath::RoundHalfFromZero(AxisAlignedPoint.X / WFCModel->TileSize)
724   Записывает в PointPosition.Y значение (int32)FMath::RoundHalfFromZero(AxisAlignedPoint.Y / WFCModel->TileSize)
725   Записывает в PointPosition.Z значение (int32)FMath::RoundHalfFromZero(AxisAlignedPoint.Z / WFCModel->TileSize)
726   Если (int32* PointCount = PositionToPointCount.Find(PointPosition))
728     Вызывает PositionToPointCount.Add(PointPosition, *PointCount + 1)
730   Иначе
732     Вызывает PositionToPointCount.Add(PointPosition, 1)
737 Записывает в Resolution.X значение (int32)FMath::RoundHalfFromZero(MaxBound.X / WFCModel->TileSize) - (int32)FMath::RoundHalfFromZero(MinBound.X / WFCModel->TileSize) + 1
738 Записывает в Resolution.Y значение (int32)FMath::RoundHalfFromZero(MaxBound.Y / WFCModel->TileSize) - (int32)FMath::RoundHalfFromZero(MinBound.Y / WFCModel->TileSize) + 1
739 Записывает в Resolution.Z значение (int32)FMath::RoundHalfFromZero(MaxBound.Z / WFCModel->TileSize) - (int32)FMath::RoundHalfFromZero(MinBound.Z / WFCModel->TileSize) + 1
742 Объявляет — FVector ReorientedMinPoint;
743 Записывает в ReorientedMinPoint.X значение ((MinBound.X - (WFCModel->TileSize * 0.5f)) * CosOrientation) - ((MinBound.Y - (WFCModel->TileSize * 0.5f)) * -SinOrientation)
744 Записывает в ReorientedMinPoint.Y значение ((MinBound.X - (WFCModel->TileSize * 0.5f)) * -SinOrientation) + ((MinBound.Y - (WFCModel->TileSize * 0.5f)) * CosOrientation)
745 Записывает в ReorientedMinPoint.Z значение MinBound.Z - (WFCModel->TileSize * 0.5f)
746 Записывает в OriginLocation значение ReorientedMinPoint + TransformPivot
749 Записывает в Orientation значение FRotator(0, TransformOrientation, 0)
752 Объявляет — FIntVector PositionOffset;
753 Записывает в PositionOffset.X значение (int32)FMath::RoundHalfFromZero(MinBound.X / WFCModel->TileSize)
754 Записывает в PositionOffset.Y значение (int32)FMath::RoundHalfFromZero(MinBound.Y / WFCModel->TileSize)
755 Записывает в PositionOffset.Z значение (int32)FMath::RoundHalfFromZero(MinBound.Z / WFCModel->TileSize)
756 Вызывает StarterOptions.Empty()
757 Цикл — for (int32 z = 0;z < Resolution.Z; z++)
759   Цикл — for (int32 y = 0;y < Resolution.Y; y++)
761     Цикл — for (int32 x = 0;x < Resolution.X; x++)
763       Если (!PositionToPointCount.Contains(FIntVector(x + PositionOffset.X, y + PositionOffset.Y, z + PositionOffset.Z)))
765         Вызывает StarterOptions.Add(FIntVector(x,y,z), FWaveFunctionCollapseOption::EmptyOption)
```

<a id="sym-356915"></a>

## UWaveFunctionCollapseSubsystem::DeriveGridFromTransforms

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Private/WaveFunctionCollapseSubsystem.cpp, строка 772 · function

```
void UWaveFunctionCollapseSubsystem::DeriveGridFromTransforms(const TArray<FTransform> & Transforms)
```

AST · строки 772–856

```
774 Если (Transforms.IsEmpty())
776   Вызывает UE_LOGF(LogWFC, Error, "Empty Transform Array.")
777   Завершает вызов без значения
780 Объявляет — FVector TransformPivot;
781 Объявляет — FVector AxisAlignedPoint = FVector::ZeroVector;
782 Объявляет — FVector MinBound = FVector::ZeroVector;
783 Объявляет — FVector MaxBound = FVector::ZeroVector;
784 Объявляет — TArray<FIntVector> PointPositions;
785 Объявляет — float TransformOrientation = Transforms[0].GetRotation().Rotator().Yaw;
787 Объявляет — float CosOrientation = FMath::Cos(PI / (180.f) * -TransformOrientation);
788 Объявляет — float SinOrientation = FMath::Sin(PI / (180.f) * -TransformOrientation);
789 Объявляет — float UnitScale = 1.0f;
791 Цикл — for (int32 index = 0; index < Transforms.Num(); index++)
793   Если (index == 0)
795     Записывает в TransformPivot значение (Transforms[index].GetLocation() * UnitScale)
797   Иначе
799     Объявляет — FVector LocalPoint = Transforms[index].GetLocation() * UnitScale - TransformPivot;
800     Записывает в AxisAlignedPoint.X значение (LocalPoint.X * CosOrientation) - (LocalPoint.Y * SinOrientation)
801     Записывает в AxisAlignedPoint.Y значение (LocalPoint.X * SinOrientation) + (LocalPoint.Y * CosOrientation)
802     Записывает в AxisAlignedPoint.Z значение LocalPoint.Z
803     Записывает в MinBound.X значение FMath::Min(AxisAlignedPoint.X, MinBound.X)
804     Записывает в MinBound.Y значение FMath::Min(AxisAlignedPoint.Y, MinBound.Y)
805     Записывает в MinBound.Z значение FMath::Min(AxisAlignedPoint.Z, MinBound.Z)
806     Записывает в MaxBound.X значение FMath::Max(AxisAlignedPoint.X, MaxBound.X)
807     Записывает в MaxBound.Y значение FMath::Max(AxisAlignedPoint.Y, MaxBound.Y)
808     Записывает в MaxBound.Z значение FMath::Max(AxisAlignedPoint.Z, MaxBound.Z)
811   Объявляет — FIntVector PointPosition;
812   Записывает в PointPosition.X значение (int32)FMath::RoundHalfFromZero(AxisAlignedPoint.X / WFCModel->TileSize)
813   Записывает в PointPosition.Y значение (int32)FMath::RoundHalfFromZero(AxisAlignedPoint.Y / WFCModel->TileSize)
814   Записывает в PointPosition.Z значение (int32)FMath::RoundHalfFromZero(AxisAlignedPoint.Z / WFCModel->TileSize)
815   Вызывает PointPositions.AddUnique(PointPosition)
819 Записывает в Resolution.X значение (int32)FMath::RoundHalfFromZero(MaxBound.X / WFCModel->TileSize) - (int32)FMath::RoundHalfFromZero(MinBound.X / WFCModel->TileSize) + 1
820 Записывает в Resolution.Y значение (int32)FMath::RoundHalfFromZero(MaxBound.Y / WFCModel->TileSize) - (int32)FMath::RoundHalfFromZero(MinBound.Y / WFCModel->TileSize) + 1
821 Записывает в Resolution.Z значение (int32)FMath::RoundHalfFromZero(MaxBound.Z / WFCModel->TileSize) - (int32)FMath::RoundHalfFromZero(MinBound.Z / WFCModel->TileSize) + 1
824 Объявляет — FVector ReorientedMinPoint;
825 Записывает в ReorientedMinPoint.X значение ((MinBound.X - (WFCModel->TileSize * 0.5f)) * CosOrientation) - ((MinBound.Y - (WFCModel->TileSize * 0.5f)) * -SinOrientation)
826 Записывает в ReorientedMinPoint.Y значение ((MinBound.X - (WFCModel->TileSize * 0.5f)) * -SinOrientation) + ((MinBound.Y - (WFCModel->TileSize * 0.5f)) * CosOrientation)
827 Записывает в ReorientedMinPoint.Z значение MinBound.Z - (WFCModel->TileSize * 0.5f)
828 Записывает в OriginLocation значение ReorientedMinPoint + TransformPivot
831 Записывает в Orientation значение FRotator(0, TransformOrientation, 0)
834 Объявляет — FIntVector PositionOffset;
835 Записывает в PositionOffset.X значение (int32)FMath::RoundHalfFromZero(MinBound.X / WFCModel->TileSize)
836 Записывает в PositionOffset.Y значение (int32)FMath::RoundHalfFromZero(MinBound.Y / WFCModel->TileSize)
837 Записывает в PositionOffset.Z значение (int32)FMath::RoundHalfFromZero(MinBound.Z / WFCModel->TileSize)
838 Вызывает StarterOptions.Empty()
839 Цикл — for (int32 z = 0;z < Resolution.Z; z++)
841   Цикл — for (int32 y = 0;y < Resolution.Y; y++)
843     Цикл — for (int32 x = 0;x < Resolution.X; x++)
845       Если (!PointPositions.Contains(FIntVector(x + PositionOffset.X, y + PositionOffset.Y, z + PositionOffset.Z)))
847         Вызывает StarterOptions.Add(FIntVector(x, y, z), FWaveFunctionCollapseOption::EmptyOption)
852 Перебор — for (TPair<FIntVector,FWaveFunctionCollapseOption> StarterOption : StarterOptions)
854   Вызывает UE_LOGF(LogWFC, Display, "StartOption at: %d,%d,%d", StarterOption.Key.X, StarterOption.Key.Y, StarterOption.Key.Z)
```

<a id="sym-356916"></a>

## FWaveFunctionCollapseModule::StartupModule

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapse.h, строка 15 · prototype

```
void FWaveFunctionCollapseModule::StartupModule()
```

[Разбор связанной реализации](symbols-0357.md#sym-356865)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-356917"></a>

## FWaveFunctionCollapseModule::ShutdownModule

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapse.h, строка 16 · prototype

```
void FWaveFunctionCollapseModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0357.md#sym-356866)

<a id="sym-356918"></a>

## FWaveFunctionCollapseModule::AddMenuEntry

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapse.h, строка 20 · prototype

```
void FWaveFunctionCollapseModule::AddMenuEntry(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0357.md#sym-356867)

<a id="sym-356919"></a>

## FWaveFunctionCollapseModule::WaveFunctionCollapseUI

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapse.h, строка 21 · prototype

```
void FWaveFunctionCollapseModule::WaveFunctionCollapseUI()
```

[Разбор связанной реализации](symbols-0357.md#sym-356868)

<a id="sym-356920"></a>

## UWaveFunctionCollapseBPLibrary::CalculateShannonEntropy

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 59 · prototype

```
float UWaveFunctionCollapseBPLibrary::CalculateShannonEntropy(const TArray<FWaveFunctionCollapseOption> & Options,UWaveFunctionCollapseModel * WFCModel)
```

[Разбор связанной реализации](symbols-0357.md#sym-356870)

Комментарий исходника

```
Calculates Shannon Entropy from an array of options and a given model
@param Options Array of options
@param WFCModel WaveFunctionCollapseModel that stores weights for options
```

<a id="sym-356921"></a>

## UWaveFunctionCollapseBPLibrary::PositionAsIndex

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 68 · prototype

```
int32 UWaveFunctionCollapseBPLibrary::PositionAsIndex(FIntVector Position,FIntVector Resolution)
```

[Разбор связанной реализации](symbols-0357.md#sym-356871)

Комментарий исходника

```
Convert 3D grid position to 2D array index
@param Position 3D grid position
@param Resolution Grid resolution
@return 2D array index
```

<a id="sym-356922"></a>

## UWaveFunctionCollapseBPLibrary::IndexAsPosition

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 77 · prototype

```
FIntVector UWaveFunctionCollapseBPLibrary::IndexAsPosition(int32 Index,FIntVector Resolution)
```

[Разбор связанной реализации](symbols-0357.md#sym-356872)

Комментарий исходника

```
Convert 2D array index to 3D grid position
@param Index 2D array index
@param Resolution
@return 3D grid position
```

<a id="sym-356923"></a>

## UWaveFunctionCollapseBPLibrary::BuildInitialTile

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 84 · prototype

```
FWaveFunctionCollapseTile UWaveFunctionCollapseBPLibrary::BuildInitialTile(UWaveFunctionCollapseModel * WFCModel)
```

[Разбор связанной реализации](symbols-0357.md#sym-356873)

Комментарий исходника

```
Builds the initial tile which adds every unique option in a model to its RemainingOptions array and calculates its entropy
@param WFCModel WaveFunctionCollapseModel
```

<a id="sym-356924"></a>

## UWaveFunctionCollapseBPLibrary::GetAdjacentIndices

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 93 · prototype

```
TMap<int32,EWaveFunctionCollapseAdjacency> UWaveFunctionCollapseBPLibrary::GetAdjacentIndices(int32 Index,FIntVector Resolution)
```

[Разбор связанной реализации](symbols-0357.md#sym-356874)

Комментарий исходника

```
Get adjacent indices of a given index and its adjacency
@param Index 2D array index
@param Resolution
@return Map of valid adjacent indices and its adjacency in relation to the given index
```

<a id="sym-356925"></a>

## UWaveFunctionCollapseBPLibrary::GetAdjacentPositions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 102 · prototype

```
TMap<FIntVector,EWaveFunctionCollapseAdjacency> UWaveFunctionCollapseBPLibrary::GetAdjacentPositions(FIntVector Position,FIntVector Resolution)
```

[Разбор связанной реализации](symbols-0357.md#sym-356875)

Комментарий исходника

```
Get adjacent positions of a given position and its adjacency
@param Position 3D grid position
@param Resolution Grid resolution
@return Map of valid adjacent positions and its adjacency in relation to the given position
```

<a id="sym-356926"></a>

## UWaveFunctionCollapseBPLibrary::IsOptionContained

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 110 · prototype

```
bool UWaveFunctionCollapseBPLibrary::IsOptionContained(const FWaveFunctionCollapseOption & Option,const TArray<FWaveFunctionCollapseOption> & Options)
```

[Разбор связанной реализации](symbols-0357.md#sym-356876)

Комментарий исходника

```
Is the option contained in the given options array
@param Option Option to check for
@param Options Array of options
```

<a id="sym-356927"></a>

## UWaveFunctionCollapseBPLibrary::GetOppositeAdjacency

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 117 · prototype

```
EWaveFunctionCollapseAdjacency UWaveFunctionCollapseBPLibrary::GetOppositeAdjacency(EWaveFunctionCollapseAdjacency Adjacency)
```

[Разбор связанной реализации](symbols-0357.md#sym-356877)

Комментарий исходника

```
Get the opposite adjacency for a given adjacency.  For example GetOppositeAdjacency(Front) will return Back.
@param Adjacency Adjacency direction
```

<a id="sym-356928"></a>

## UWaveFunctionCollapseBPLibrary::GetNextZAxisClockwiseAdjacency

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 126 · prototype

```
EWaveFunctionCollapseAdjacency UWaveFunctionCollapseBPLibrary::GetNextZAxisClockwiseAdjacency(EWaveFunctionCollapseAdjacency Adjacency)
```

[Разбор связанной реализации](symbols-0357.md#sym-356878)

Комментарий исходника

```
Get the next adjacency in clockwise direction on a Z-axis for a given adjacency.
For example GetNextZAxisClockwiseAdjacency(Front) will return Right.
Up or Down will return the original adjacency.
@param Adjacency Adjacency direction
```

<a id="sym-356929"></a>

## UWaveFunctionCollapseBPLibrary::AddToAdjacencyToOptionsMap

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 132 · prototype

```
void UWaveFunctionCollapseBPLibrary::AddToAdjacencyToOptionsMap(FWaveFunctionCollapseAdjacencyToOptionsMap & AdjacencyToOptionsMap,EWaveFunctionCollapseAdjacency Adjacency,FWaveFunctionCollapseOption Option)
```

[Разбор связанной реализации](symbols-0357.md#sym-356879)

Комментарий исходника

```
Add an entry to an AdjacencyToOptionsMap
```

<a id="sym-356930"></a>

## UWaveFunctionCollapseBPLibrary::IsSoftObjPathEqual

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 135 · prototype

```
bool UWaveFunctionCollapseBPLibrary::IsSoftObjPathEqual(const FSoftObjectPath & SoftObjectPathA,const FSoftObjectPath & SoftObjectPathB)
```

[Разбор связанной реализации](symbols-0357.md#sym-356880)

<a id="sym-356931"></a>

## UWaveFunctionCollapseBPLibrary::SanitizeRotator

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 141 · prototype

```
FRotator UWaveFunctionCollapseBPLibrary::SanitizeRotator(FRotator Rotator)
```

[Разбор связанной реализации](symbols-0357.md#sym-356881)

Комментарий исходника

```
Converts Rotator to Matrix and back to sanitize multiple representations of the same rotation to a common Rotator value
```

<a id="sym-356932"></a>

## UWaveFunctionCollapseBPLibrary::DeriveModelFromActors

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 155 · prototype

```
void UWaveFunctionCollapseBPLibrary::DeriveModelFromActors(const TArray<AActor * > & Actors,UWaveFunctionCollapseModel * WFCModel,float TileSize,bool bIsBorderEmptyOption,bool bIsMinZFloorOption,bool bUseUniformWeightDistribution,bool bAutoDeriveZAxisRotationConstraints,const TArray<FSoftObjectPath> & SpawnExclusionAssets,const TArray<FSoftObjectPath> & IgnoreRotationAssets)
```

[Разбор связанной реализации](symbols-0357.md#sym-356882)

Комментарий исходника

```
Derive constraints from a given layout of actors and append them to a model
@param Actors array of actors to evaluate
@param WFCModel to add constraints to
@param TileSize distance between tiles
@param bIsBorderEmptyOption should the border be considered EmptyOption
@param bIsMinZFloorOption should the minimum Z actors be considered floor options (nothing can go below it)
@param bAutoDeriveZAxisRotationConstraints should it auto derive z-axis rotational variants
@param SpawnExclusionAssets assets to exclude when spawning
@param IgnoreRotationAssets assets to ignore rotation variants
```

<a id="sym-356933"></a>

## UWaveFunctionCollapseBPLibrary::GetPositionToOptionMapFromActor

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 174 · prototype

```
bool UWaveFunctionCollapseBPLibrary::GetPositionToOptionMapFromActor(AActor * Actor,float TileSize,TMap<FIntVector,FWaveFunctionCollapseOption> & PositionToOptionMap)
```

[Разбор связанной реализации](symbols-0357.md#sym-356883)

Комментарий исходника

```
Get PositionToOptionsMap from a given actor that has ISM components.
This is useful when you want to derive neighboring tile data from a WFC-solved actor to be used for post processing.
This will only evaluate ISM components.
@param Actor Actor with ISM components
@param TileSize distance between tiles
@param PositionToOptionMap
```

<a id="sym-356934"></a>

## UWaveFunctionCollapseBPLibrary::MakeEmptyOption

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 180 · prototype

```
FWaveFunctionCollapseOption UWaveFunctionCollapseBPLibrary::MakeEmptyOption()
```

[Разбор связанной реализации](symbols-0357.md#sym-356884)

Комментарий исходника

```
Make FWaveFunctionCollapseOption of type: EmptyOption
```

<a id="sym-356935"></a>

## UWaveFunctionCollapseBPLibrary::MakeBorderOption

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 186 · prototype

```
FWaveFunctionCollapseOption UWaveFunctionCollapseBPLibrary::MakeBorderOption()
```

[Разбор связанной реализации](symbols-0357.md#sym-356885)

Комментарий исходника

```
Make FWaveFunctionCollapseOption of type: BorderOption
```

<a id="sym-356936"></a>

## UWaveFunctionCollapseBPLibrary::MakeVoidOption

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseBPLibrary.h, строка 192 · prototype

```
FWaveFunctionCollapseOption UWaveFunctionCollapseBPLibrary::MakeVoidOption()
```

[Разбор связанной реализации](symbols-0357.md#sym-356886)

Комментарий исходника

```
Make FWaveFunctionCollapseOption of type: VoidOption
```

<a id="sym-356937"></a>

## FWaveFunctionCollapseOption::FWaveFunctionCollapseOption

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 37 · prototype

```
FWaveFunctionCollapseOption::FWaveFunctionCollapseOption()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-356938"></a>

## FWaveFunctionCollapseOption::FWaveFunctionCollapseOption

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 39 · function

```
FWaveFunctionCollapseOption::FWaveFunctionCollapseOption(FString Object,FRotator Rotator,FVector Scale3d)
```

AST · строки 39–44

```
41 Записывает в BaseObject значение FSoftObjectPath(Object)
42 Записывает в BaseRotator значение Rotator
43 Записывает в BaseScale3D значение Scale3d
```

<a id="sym-356939"></a>

## FWaveFunctionCollapseOption::FWaveFunctionCollapseOption

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 46 · function

```
FWaveFunctionCollapseOption::FWaveFunctionCollapseOption(FString Object)
```

AST · строки 46–49

```
48 Записывает в BaseObject значение FSoftObjectPath(Object)
```

<a id="sym-356940"></a>

## GetTypeHash

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 55 · function

```
uint32 GetTypeHash(FWaveFunctionCollapseOption Output)
```

AST · строки 55–61

```
57 Объявляет — uint32 OutputHash;
58 Записывает в OutputHash значение HashCombine(GetTypeHash(Output.BaseRotator.Vector()), GetTypeHash(Output.BaseScale3D))
59 Записывает в OutputHash значение HashCombine(OutputHash, GetTypeHash(Output.BaseObject))
60 Возвращает OutputHash
```

<a id="sym-356941"></a>

## FWaveFunctionCollapseOption::operator ==

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 63 · function

```
bool FWaveFunctionCollapseOption::operator ==(const FWaveFunctionCollapseOption & Rhs) const
```

AST · строки 63–66

```
65 Возвращает BaseObject == Rhs.BaseObject && BaseRotator.Equals(Rhs.BaseRotator) && BaseScale3D.Equals(Rhs.BaseScale3D)
```

<a id="sym-356942"></a>

## FWaveFunctionCollapseOption::operator !=

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 68 · function

```
bool FWaveFunctionCollapseOption::operator !=(const FWaveFunctionCollapseOption & Rhs) const
```

AST · строки 68–71

```
70 Возвращает BaseObject != Rhs.BaseObject || !BaseRotator.Equals(Rhs.BaseRotator) || !BaseScale3D.Equals(Rhs.BaseScale3D)
```

<a id="sym-356943"></a>

## FWaveFunctionCollapseOption::IsBaseObject

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 73 · function

```
bool FWaveFunctionCollapseOption::IsBaseObject(FString ObjectPath)
```

AST · строки 73–76

```
75 Возвращает (BaseObject == FSoftObjectPath(ObjectPath))
```

<a id="sym-356944"></a>

## UWaveFunctionCollapseModel::AddConstraint

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 146 · prototype

```
void UWaveFunctionCollapseModel::AddConstraint(const FWaveFunctionCollapseOption & KeyOption,EWaveFunctionCollapseAdjacency Adjacency,const FWaveFunctionCollapseOption & AdjacentOption)
```

[Разбор связанной реализации](symbols-0357.md#sym-356890)

Комментарий исходника

```
Create a constraint
@param KeyOption Key option
@param Adjacency Adjacency from KeyOption to AdjacentOption
@param AdjacentOption Adjacent option
```

<a id="sym-356945"></a>

## UWaveFunctionCollapseModel::GetOptions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 154 · prototype

```
FWaveFunctionCollapseOptions UWaveFunctionCollapseModel::GetOptions(const FWaveFunctionCollapseOption & KeyOption,EWaveFunctionCollapseAdjacency Adjacency) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356891)

Комментарий исходника

```
Get all options for a given key option in a given adjacency
@param KeyOption Key option
@param Adjacency Adjacency from KeyOption to AdjacentOption
```

<a id="sym-356946"></a>

## UWaveFunctionCollapseModel::SetWeightsFromContributions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 160 · prototype

```
void UWaveFunctionCollapseModel::SetWeightsFromContributions()
```

[Разбор связанной реализации](symbols-0357.md#sym-356892)

Комментарий исходника

```
Set the weights of key objects based on their contribution values
```

<a id="sym-356947"></a>

## UWaveFunctionCollapseModel::SetAllWeights

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 166 · prototype

```
void UWaveFunctionCollapseModel::SetAllWeights(float Weight)
```

[Разбор связанной реализации](symbols-0357.md#sym-356893)

Комментарий исходника

```
Set the weights of key objects to a given value
```

<a id="sym-356948"></a>

## UWaveFunctionCollapseModel::SetAllContributions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 172 · prototype

```
void UWaveFunctionCollapseModel::SetAllContributions(int32 Contribution)
```

[Разбор связанной реализации](symbols-0357.md#sym-356894)

Комментарий исходника

```
Set the contribution values of key objects to a given value
```

<a id="sym-356949"></a>

## UWaveFunctionCollapseModel::SetOptionContribution

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 178 · prototype

```
void UWaveFunctionCollapseModel::SetOptionContribution(const FWaveFunctionCollapseOption & Option,int32 Contribution)
```

[Разбор связанной реализации](symbols-0357.md#sym-356895)

Комментарий исходника

```
Set the contribution value of a key object to a given value
```

<a id="sym-356950"></a>

## UWaveFunctionCollapseModel::GetOptionWeight

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 184 · prototype

```
float UWaveFunctionCollapseModel::GetOptionWeight(const FWaveFunctionCollapseOption & Option) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356896)

Комментарий исходника

```
Get the weight value of an option
```

<a id="sym-356951"></a>

## UWaveFunctionCollapseModel::GetOptionContribution

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 190 · prototype

```
int32 UWaveFunctionCollapseModel::GetOptionContribution(const FWaveFunctionCollapseOption & Option) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356897)

Комментарий исходника

```
Get the contribution value of an option
```

<a id="sym-356952"></a>

## UWaveFunctionCollapseModel::GetConstraintCount

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 196 · prototype

```
int32 UWaveFunctionCollapseModel::GetConstraintCount() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356898)

Комментарий исходника

```
Get the total count of constraints in this model
```

<a id="sym-356953"></a>

## UWaveFunctionCollapseModel::SwapMeshes

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 203 · prototype

```
void UWaveFunctionCollapseModel::SwapMeshes(TMap<UStaticMesh *,UStaticMesh * > SourceToTargetMeshMap)
```

[Разбор связанной реализации](symbols-0357.md#sym-356899)

Комментарий исходника

```
Swap meshes in the model with other meshes based on a map.  
This is useful when working with template meshes that need to be swapped.
```

<a id="sym-356954"></a>

## FWaveFunctionCollapseTile::FWaveFunctionCollapseTile

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 220 · prototype

```
FWaveFunctionCollapseTile::FWaveFunctionCollapseTile()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-356955"></a>

## FWaveFunctionCollapseTile::FWaveFunctionCollapseTile

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 222 · function

```
FWaveFunctionCollapseTile::FWaveFunctionCollapseTile(const TArray<FWaveFunctionCollapseOption> & Options,float Entropy)
```

AST · строки 222–226

```
224 Записывает в RemainingOptions значение Options
225 Записывает в ShannonEntropy значение Entropy
```

<a id="sym-356956"></a>

## FWaveFunctionCollapseTile::FWaveFunctionCollapseTile

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 229 · function

```
FWaveFunctionCollapseTile::FWaveFunctionCollapseTile(const FWaveFunctionCollapseOption & Option,float Entropy)
```

AST · строки 229–233

```
231 Вызывает RemainingOptions.Add(Option)
232 Записывает в ShannonEntropy значение Entropy
```

<a id="sym-356957"></a>

## FWaveFunctionCollapseQueueElement::FWaveFunctionCollapseQueueElement

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 250 · prototype

```
FWaveFunctionCollapseQueueElement::FWaveFunctionCollapseQueueElement()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-356958"></a>

## FWaveFunctionCollapseQueueElement::FWaveFunctionCollapseQueueElement

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseModel.h, строка 252 · function

```
FWaveFunctionCollapseQueueElement::FWaveFunctionCollapseQueueElement(int32 CenterObjectIndexInput,EWaveFunctionCollapseAdjacency AdjacencyInput)
```

AST · строки 252–256

```
254 Записывает в CenterObjectIndex значение CenterObjectIndexInput
255 Записывает в Adjacency значение AdjacencyInput
```

<a id="sym-356959"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWFC,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-356960"></a>

## UWaveFunctionCollapseSubsystem::Collapse

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 43 · prototype

```
AActor * UWaveFunctionCollapseSubsystem::Collapse(int32 TryCount=1,int32 RandomSeed=0)
```

[Разбор связанной реализации](symbols-0357.md#sym-356901)

Комментарий исходника

```
Solve a grid using a WFC model.  If successful, spawn an actor.
@param TryCount Amount of times to attempt a successful solve
@param RandomSeed Seed for deterministic results.  When this value is 0 the seed will be generated. Seed value will be logged during the solve.
```

<a id="sym-356961"></a>

## UWaveFunctionCollapseSubsystem::InitializeWFC

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 52 · prototype

```
void UWaveFunctionCollapseSubsystem::InitializeWFC(TArray<FWaveFunctionCollapseTile> & Tiles,TArray<int32> & RemainingTiles)
```

[Разбор связанной реализации](symbols-0357.md#sym-356902)

Комментарий исходника

```
Initialize WFC process which sets up Tiles and RemainingTiles arrays
Pre-populates Tiles with StarterOptions, BorderOptions and InitialTiles
@param Tiles Array of tiles (by ref)
@param RemainingTiles Array of remaining tile indices.  Semi-sorted: Min Entropy tiles at the front, the rest remains unsorted (by ref)
```

<a id="sym-356962"></a>

## UWaveFunctionCollapseSubsystem::Observe

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 63 · prototype

```
bool UWaveFunctionCollapseSubsystem::Observe(TArray<FWaveFunctionCollapseTile> & Tiles,TArray<int32> & RemainingTiles,TMap<int32,FWaveFunctionCollapseQueueElement> & ObservationQueue,int32 RandomSeed)
```

[Разбор связанной реализации](symbols-0357.md#sym-356907)

Комментарий исходника

```
Observation phase: 
This process randomly selects one tile from minimum entropy tiles
then randomly selects a valid option for that tile
@param Tiles Array of tiles (by ref)
@param RemainingTiles Array of remaining tile indices.  Semi-sorted: Min Entropy tiles at the front, the rest remains unsorted (by ref)
@param ObservationQueue Array to store tiles that need to be checked whether remaining options are affected during propagation phase (by ref)
```

<a id="sym-356963"></a>

## UWaveFunctionCollapseSubsystem::Propagate

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 80 · prototype

```
bool UWaveFunctionCollapseSubsystem::Propagate(TArray<FWaveFunctionCollapseTile> & Tiles,TArray<int32> & RemainingTiles,TMap<int32,FWaveFunctionCollapseQueueElement> & ObservationQueue,int32 & PropagationCount)
```

[Разбор связанной реализации](symbols-0357.md#sym-356909)

Комментарий исходника

```
Propagation phase: 
This process checks if the selection made during the observation is valid by checking constraint validity with neighboring tiles. 
Neighboring tiles may reduce their remaining options to include only valid options.
If the remaining options of a tile were modified, the neighboring tiles of the modified tile will be added to a queue.
During this process, if any contradiction (a tile with zero remaining options) is encountered, the current solve will fail.
@param Tiles Array of tiles (by ref)
@param RemainingTiles Array of remaining tile indices.  Semi-sorted: Min Entropy tiles at the front, the rest remains unsorted (by ref)
@param ObservationQueue Array to store tiles that need to be checked whether remaining options are affected (by ref)
@param PropagationCount Counter for propagation passes
```

<a id="sym-356964"></a>

## UWaveFunctionCollapseSubsystem::ObservationPropagation

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 92 · prototype

```
bool UWaveFunctionCollapseSubsystem::ObservationPropagation(TArray<FWaveFunctionCollapseTile> & Tiles,TArray<int32> & RemainingTiles,TMap<int32,FWaveFunctionCollapseQueueElement> & ObservationQueue,int32 RandomSeed)
```

[Разбор связанной реализации](symbols-0357.md#sym-356910)

Комментарий исходника

```
Recursive Observation and Propagation cycle
@param Tiles Array of tiles (by ref)
@param RemainingTiles Array of remaining tile indices (by ref)
@param ObservationQueue Array to store tiles that need to be checked whether remaining options are affected (by ref)
```

<a id="sym-356965"></a>

## UWaveFunctionCollapseSubsystem::DeriveGridFromTransformBounds

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 106 · prototype

```
void UWaveFunctionCollapseSubsystem::DeriveGridFromTransformBounds(const TArray<FTransform> & Transforms)
```

[Разбор связанной реализации](symbols-0357.md#sym-356914)

Комментарий исходника

```
Derive grid from the bounds of an array of transforms
Assumptions:
-Transforms can only represent a single grid
  -Sets empty starter option if there is a valid grid position with no transform
  -Orientation is determined by the yaw of the first transform in the array
@param Transforms Array of transforms (by ref)
```

<a id="sym-356966"></a>

## UWaveFunctionCollapseSubsystem::DeriveGridFromTransforms

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 117 · prototype

```
void UWaveFunctionCollapseSubsystem::DeriveGridFromTransforms(const TArray<FTransform> & Transforms)
```

[Разбор связанной реализации](symbols-0357.md#sym-356915)

Комментарий исходника

```
Derive grid from an array of transforms
Assumptions:
  -Every transform represents the center point of a tile position
  -Sets empty starter option if there is a valid grid position with no transform
  -Orientation is determined by the yaw of the first transform in the array
@param Transforms Array of transforms (by ref)
```

<a id="sym-356967"></a>

## UWaveFunctionCollapseSubsystem::BuildInitialTile

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 125 · prototype

```
bool UWaveFunctionCollapseSubsystem::BuildInitialTile(FWaveFunctionCollapseTile & InitialTile)
```

[Разбор связанной реализации](symbols-0357.md#sym-356903)

Комментарий исходника

```
Builds the Initial Tile which is a tile containing all possible options
@param InitialTile The Initial Tile (by ref)
```

<a id="sym-356968"></a>

## UWaveFunctionCollapseSubsystem::GetInnerBorderOptions

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 132 · prototype

```
TArray<FWaveFunctionCollapseOption> UWaveFunctionCollapseSubsystem::GetInnerBorderOptions(FIntVector Position,const TArray<FWaveFunctionCollapseOption> & InitialOptions)
```

[Разбор связанной реализации](symbols-0357.md#sym-356904)

Комментарий исходника

```
Get valid options for a border tile
@param Position Position of border tile
@param TmpInitialOptions Initial options which should contain all possible options
```

<a id="sym-356969"></a>

## UWaveFunctionCollapseSubsystem::GatherInnerBorderOptionsToRemove

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 140 · prototype

```
void UWaveFunctionCollapseSubsystem::GatherInnerBorderOptionsToRemove(EWaveFunctionCollapseAdjacency Adjacency,const TArray<FWaveFunctionCollapseOption> & InitialOptions,TArray<FWaveFunctionCollapseOption> & OutBorderOptionsToRemove)
```

[Разбор связанной реализации](symbols-0357.md#sym-356905)

Комментарий исходника

```
Used in GetBorderOptions to gather invalid options for border tiles that should be removed from the InitialOptions set
@param Adjacency Direction from Exterior Border to Inner Border
@param InInitialOptions This should be the InitialOptions
@param OutBorderOptionsToRemove Array containing gathered options to remove
```

<a id="sym-356970"></a>

## UWaveFunctionCollapseSubsystem::IsPositionInnerBorder

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 146 · prototype

```
bool UWaveFunctionCollapseSubsystem::IsPositionInnerBorder(FIntVector Position)
```

[Разбор связанной реализации](symbols-0357.md#sym-356906)

Комментарий исходника

```
Checks if a position is an inner border
@param Position
```

<a id="sym-356971"></a>

## UWaveFunctionCollapseSubsystem::AddAdjacentIndicesToQueue

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 154 · prototype

```
void UWaveFunctionCollapseSubsystem::AddAdjacentIndicesToQueue(int32 CenterIndex,const TArray<int32> & RemainingTiles,TMap<int32,FWaveFunctionCollapseQueueElement> & OutQueue)
```

[Разбор связанной реализации](symbols-0357.md#sym-356908)

Комментарий исходника

```
Used in Observe and Propagate to add adjacent indices to a queue
@param CenterIndex Index of the center object
@param RemainingTiles Used to check if index still remains in RemainingTiles
@param OutQueue Queue to add indices to
```

<a id="sym-356972"></a>

## UWaveFunctionCollapseSubsystem::AddNamedInstanceComponent

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 162 · prototype

```
UActorComponent * UWaveFunctionCollapseSubsystem::AddNamedInstanceComponent(AActor * Actor,TSubclassOf<UActorComponent> ComponentClass,FName ComponentName)
```

[Разбор связанной реализации](symbols-0357.md#sym-356911)

Комментарий исходника

```
Add an Instance Component with a given name
@param Actor Actor to add component to
@param ComponentClass
@param ComponentName
```

<a id="sym-356973"></a>

## UWaveFunctionCollapseSubsystem::SpawnActorFromTiles

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 168 · prototype

```
AActor * UWaveFunctionCollapseSubsystem::SpawnActorFromTiles(const TArray<FWaveFunctionCollapseTile> & Tiles)
```

[Разбор связанной реализации](symbols-0357.md#sym-356912)

Комментарий исходника

```
Spawn an actor given an array of successfully solved tiles
@param Tiles Successfully solved array of tiles
```

<a id="sym-356974"></a>

## UWaveFunctionCollapseSubsystem::AreAllTilesNonSpawnable

Plugins/Experimental/WaveFunctionCollapse/Source/WaveFunctionCollapse/Public/WaveFunctionCollapseSubsystem.h, строка 174 · prototype

```
bool UWaveFunctionCollapseSubsystem::AreAllTilesNonSpawnable(const TArray<FWaveFunctionCollapseTile> & Tiles)
```

[Разбор связанной реализации](symbols-0357.md#sym-356913)

Комментарий исходника

```
Returns true if no remaining options in given tiles are an empty/void option or included in the SpawnExclusion list
@param Tiles Successfully solved array of tiles
```

<a id="sym-356975"></a>

## UWebAPIOAuthSettings::UWebAPIOAuthSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/Security/WebAPIAuthentication.cpp, строка 14 · function

```
UWebAPIOAuthSettings::UWebAPIOAuthSettings()
```

AST · строки 14–17

```
16 Записывает в SchemeName значение TEXT("OAuth")
```

<a id="sym-356976"></a>

## UWebAPIOAuthSettings::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/Security/WebAPIAuthentication.cpp, строка 19 · function

```
bool UWebAPIOAuthSettings::IsValid() const
```

AST · строки 19–22

```
21 Возвращает !ClientId.IsEmpty() && !ClientSecret.IsEmpty()
```

<a id="sym-356977"></a>

## FWebAPIOAuthSchemeHandler::HandleHttpRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/Security/WebAPIAuthentication.cpp, строка 24 · function

```
bool FWebAPIOAuthSchemeHandler::HandleHttpRequest(TSharedPtr<IHttpRequest> InRequest,UWebAPIDeveloperSettings * InSettings)
```

AST · строки 24–44

```
26 Вызывает check(InSettings)
28 Объявляет — const UWebAPIOAuthSettings* AuthSettings = GetAuthSettings(InSettings);
29 Вызывает check(AuthSettings)
31 Если (!ensureMsgf(AuthSettings->IsValid(), TEXT("Authentication settings are missing one or more required properties.")))
33   Возвращает false
36 Если (AuthSettings->AccessToken.IsEmpty())
38   Возвращает false
41 Вызывает InRequest->SetHeader(TEXT("Authorization"), FString::Printf(TEXT("%s %s"), *AuthSettings->TokenType, *AuthSettings->AccessToken))
43 Возвращает true
```

<a id="sym-356978"></a>

## FWebAPIOAuthSchemeHandler::HandleHttpResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/Security/WebAPIAuthentication.cpp, строка 46 · function

```
bool FWebAPIOAuthSchemeHandler::HandleHttpResponse(EHttpResponseCodes::Type InResponseCode,TSharedPtr<IHttpResponse,ESPMode::ThreadSafe> InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings)
```

AST · строки 46–158

```
48 Вызывает check(InSettings)
50 Объявляет — UWebAPIOAuthSettings* AuthSettings = GetAuthSettings(InSettings);
51 Вызывает check(AuthSettings)
53 Если (!ensureMsgf(AuthSettings->IsValid(), TEXT("Authentication settings are missing one or more required properties.")))
55   Возвращает false
58 Вызывает GEngine->GetEngineSubsystem<UWebAPISubsystem>()->MakeHttpRequest(TEXT("POST"), [&, AuthSettings](const TSharedPtr<IHttpRequest>& InRequest) { FStringFormatNamedArguments UrlArgs; for(const TPair<FString, FString>& KVP : AuthSettings->AdditionalRequestQueryParameters) { UrlArgs.Add(KVP.Key, KVP.Value); } const FString Url = FString::Format(*AuthSettings->AuthenticationServer, UrlArgs); FString StringPayload = "grant_type=client_credentials"; StringPayload.Append("&client_id=" + AuthSettings->ClientId); StringPayload.Append("&client_secret=" + AuthSettings->ClientSecret); for(const TPair<FString, FString>& KVP : AuthSettings->AdditionalRequestQueryParameters) { StringPayload.Append(FString::Printf(TEXT("&%s=%s"), *KVP.Key, *KVP.Value)); } InRequest->SetURL(Url); InRequest->SetContentAsString(StringPayload); TMap<FString, FString> Headers; const FString Host = UWebAPIUtilities::GetHostFromUrl(*Url); Headers.Add("Host", Host); Headers.Add("Content-Type", "application/x-www-form-urlencoded"); for (const TPair<FString, FString>& Header : Headers) { InRequest->SetHeader(Header.Key, Header.Value); } }) .Next([this, AuthSettings](const TTuple<FHttpResponsePtr, bool>& InResponse) { // Request failed if(!InResponse.Get<bool>()) { return false; } const FHttpResponsePtr Response = InResponse.Get<FHttpResponsePtr>(); FString Message; FString AccessTkn; bool bSuccess = false; if (Response.IsValid()) { const int32 ResponseCode = Response->GetResponseCode(); Message = Response->GetContentAsString(); if (EHttpResponseCodes::IsOk(ResponseCode)) { const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString()); TSharedPtr<FJsonObject> JsonObject; if(FJsonSerializer::Deserialize(JsonReader, JsonObject)) { const int32 UnixTimeExpire = JsonObject->GetNumberField(TEXT("expires_on")); UE_LOGF(LogWebAPI, Display, "Generate token Response success"); AuthSettings->TokenType = JsonObject->GetStringField(TEXT("token_type")); AuthSettings->AccessToken = JsonObject->GetStringField(TEXT("access_token")); AuthSettings->ExpiresOn = FDateTime::FromUnixTimestamp(UnixTimeExpire); AuthSettings->SaveConfig(); bSuccess = true; } else { UE_LOGF(LogWebAPI, Warning, "Deserialize JSON failed"); UE_LOGF(LogWebAPI, Error, "Authentication failed: Deserialize JSON Response token failed"); Message = "Deserialize JSON Response token failed:" + Message; } } else { UE_LOGF(LogWebAPI, Error, "Authentication failed: Response not valid"); Message = "Response code not valid:" + Message; } } else { UE_LOGF(LogWebAPI, Error, "Authentication failed: Generate token Response not valid"); Message = "Response is null"; } if(bSuccess) { const FString Host = UWebAPIUtilities::GetHostFromUrl(InResponse.Key->GetURL()); // Auth succeeded, retry any buffered, previous denied requests GEngine->GetEngineSubsystem<UWebAPISubsystem>()->RetryRequestsForHost(Host); } return bSuccess; })
157 Возвращает true
```

<a id="sym-356979"></a>

## FWebAPIOAuthSchemeHandler::HandleHttpResponse::__anon128135880102

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/Security/WebAPIAuthentication.cpp, строка 59 · function

```
FWebAPIOAuthSchemeHandler::HandleHttpResponse::__anon128135880102(const TSharedPtr<IHttpRequest>& InRequest)
```

Лямбда AST · строки 59–92

```
58 Захват лямбды — [&, AuthSettings]
60 Объявляет — FStringFormatNamedArguments UrlArgs;
61 Перебор — for(const TPair<FString, FString>& KVP : AuthSettings->AdditionalRequestQueryParameters)
63   Вызывает UrlArgs.Add(KVP.Key, KVP.Value)
66 Объявляет — const FString Url = FString::Format(*AuthSettings->AuthenticationServer, UrlArgs);
69 Объявляет — FString StringPayload = "grant_type=client_credentials";
70 Вызывает StringPayload.Append("&client_id=" + AuthSettings->ClientId)
71 Вызывает StringPayload.Append("&client_secret=" + AuthSettings->ClientSecret)
73 Перебор — for(const TPair<FString, FString>& KVP : AuthSettings->AdditionalRequestQueryParameters)
75   Вызывает StringPayload.Append(FString::Printf(TEXT("&%s=%s"), *KVP.Key, *KVP.Value))
78 Вызывает InRequest->SetURL(Url)
79 Вызывает InRequest->SetContentAsString(StringPayload)
81 Объявляет — TMap<FString, FString> Headers;
83 Объявляет — const FString Host = UWebAPIUtilities::GetHostFromUrl(*Url);
85 Вызывает Headers.Add("Host", Host)
86 Вызывает Headers.Add("Content-Type", "application/x-www-form-urlencoded")
88 Перебор — for (const TPair<FString, FString>& Header : Headers)
90   Вызывает InRequest->SetHeader(Header.Key, Header.Value)
```

<a id="sym-356980"></a>

## FWebAPIOAuthSchemeHandler::HandleHttpResponse::__anon128135880202

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/Security/WebAPIAuthentication.cpp, строка 94 · function

```
FWebAPIOAuthSchemeHandler::HandleHttpResponse::__anon128135880202(const TTuple<FHttpResponsePtr, bool>& InResponse)
```

Лямбда AST · строки 94–155

```
93 Захват лямбды — [this, AuthSettings]
96 Если (!InResponse.Get<bool>())
98   Возвращает false
101 Объявляет — const FHttpResponsePtr Response = InResponse.Get<FHttpResponsePtr>();
103 Объявляет — FString Message;
104 Объявляет — FString AccessTkn;
105 Объявляет — bool bSuccess = false;
107 Если (Response.IsValid())
109   Объявляет — const int32 ResponseCode = Response->GetResponseCode();
110   Записывает в Message значение Response->GetContentAsString()
112   Если (EHttpResponseCodes::IsOk(ResponseCode))
114     Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Response->GetContentAsString());
115     Объявляет — TSharedPtr<FJsonObject> JsonObject;
116     Если (FJsonSerializer::Deserialize(JsonReader, JsonObject))
118       Объявляет — const int32 UnixTimeExpire = JsonObject->GetNumberField(TEXT("expires_on"));
120       Вызывает UE_LOGF(LogWebAPI, Display, "Generate token Response success")
121       Записывает в AuthSettings->TokenType значение JsonObject->GetStringField(TEXT("token_type"))
122       Записывает в AuthSettings->AccessToken значение JsonObject->GetStringField(TEXT("access_token"))
123       Записывает в AuthSettings->ExpiresOn значение FDateTime::FromUnixTimestamp(UnixTimeExpire)
124       Вызывает AuthSettings->SaveConfig()
125       Записывает в bSuccess значение true
127     Иначе
129       Вызывает UE_LOGF(LogWebAPI, Warning, "Deserialize JSON failed")
130       Вызывает UE_LOGF(LogWebAPI, Error, "Authentication failed: Deserialize JSON Response token failed")
131       Записывает в Message значение "Deserialize JSON Response token failed:" + Message
134   Иначе
136     Вызывает UE_LOGF(LogWebAPI, Error, "Authentication failed: Response not valid")
137     Записывает в Message значение "Response code not valid:" + Message
140 Иначе
142   Вызывает UE_LOGF(LogWebAPI, Error, "Authentication failed: Generate token Response not valid")
143   Записывает в Message значение "Response is null"
146 Если (bSuccess)
148   Объявляет — const FString Host = UWebAPIUtilities::GetHostFromUrl(InResponse.Key->GetURL());
151   Вызывает GEngine->GetEngineSubsystem<UWebAPISubsystem>()->RetryRequestsForHost(Host)
154 Возвращает bSuccess
```

<a id="sym-356981"></a>

## FWebAPIOAuthSchemeHandler::GetAuthSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/Security/WebAPIAuthentication.cpp, строка 160 · function

```
UWebAPIOAuthSettings * FWebAPIOAuthSchemeHandler::GetAuthSettings(const UWebAPIDeveloperSettings * InSettings)
```

AST · строки 160–172

```
162 Если (!CachedAuthSettings.IsValid() && InSettings)
164   Объявляет — UWebAPIOAuthSettings* OAuthSettings = nullptr;
165   Вызывает InSettings->AuthenticationSettings.FindItemByClass<UWebAPIOAuthSettings>(&OAuthSettings)
166   Вызывает check(OAuthSettings)
168   Записывает в CachedAuthSettings значение OAuthSettings
171 Возвращает CachedAuthSettings.IsValid() ? CachedAuthSettings.Get() : nullptr
```

<a id="sym-356982"></a>

## UWebAPIDeveloperSettings::UWebAPIDeveloperSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIDeveloperSettings.cpp, строка 9 · function

```
UWebAPIDeveloperSettings::UWebAPIDeveloperSettings()
```

AST · строки 9–12

```
11 Вызывает AuthenticationSettings.Add(CreateDefaultSubobject<UWebAPIAuthenticationSettings, UWebAPIOAuthSettings>(TEXT("OAuth")))
```

<a id="sym-356983"></a>

## UWebAPIDeveloperSettings::FormatUrl

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIDeveloperSettings.cpp, строка 14 · function

```
FString UWebAPIDeveloperSettings::FormatUrl(const FString & InSubPath) const
```

AST · строки 14–33

```
16 Объявляет — const FString URIScheme = GetURI();
17 Вызывает check(!URIScheme.IsEmpty())
19 Объявляет — FString HostStr = Host;
20 Вызывает HostStr.RemoveFromEnd(TEXT("/"))
22 Объявляет — FString BaseStr = BaseUrl;
23 Записывает в BaseStr значение BaseStr.TrimChar(TEXT('/'))
24 Если (!BaseStr.IsEmpty())
26   Обновляет BaseStr операцией += с TEXT("/")
29 Объявляет — FString SubPathStr = InSubPath;
30 Записывает в SubPathStr значение SubPathStr.TrimChar(TEXT('/'))
32 Возвращает FString::Printf(TEXT("%s://%s/%s%s"), *URIScheme, *HostStr, *BaseStr, *SubPathStr)
```

<a id="sym-356984"></a>

## UWebAPIDeveloperSettings::GetURI

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIDeveloperSettings.cpp, строка 35 · function

```
FString UWebAPIDeveloperSettings::GetURI() const
```

AST · строки 35–54

```
37 Если (bOverrideScheme && !URISchemeOverride.IsEmpty())
39   Возвращает URISchemeOverride
42 Объявляет — const FString PreferredScheme = TEXT("https");
43 Если (URISchemes.Contains(PreferredScheme))
45   Возвращает PreferredScheme
48 Если (!URISchemes.IsEmpty())
50   Возвращает URISchemes[0]
53 Возвращает TEXT("")
```

<a id="sym-356985"></a>

## UWebAPIDeveloperSettings::MakeDefaultHeaders

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIDeveloperSettings.cpp, строка 56 · function

```
TMap<FString,FString> UWebAPIDeveloperSettings::MakeDefaultHeaders(const FName & InVerb) const
```

AST · строки 56–67

```
58 Объявляет — TMap<FString, FString> Headers;
59 Вызывает Headers.Add(TEXT("Host"), Host)
61 Если (InVerb == UE::WebAPI::HttpVerb::NAME_Post)
63   Вызывает Headers.Add(TEXT("Content-Type"), TEXT("application/json"))
66 Возвращает Headers
```

<a id="sym-356986"></a>

## UWebAPIDeveloperSettings::GetAuthenticationHandlers

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIDeveloperSettings.cpp, строка 69 · function

```
const TArray<TSharedPtr<FWebAPIAuthenticationSchemeHandler>> & UWebAPIDeveloperSettings::GetAuthenticationHandlers() const
```

Границы Ctags · строки 69–72

```
71 Возвращает AuthenticationHandlers
```

<a id="sym-356987"></a>

## UWebAPIDeveloperSettings::PostEditChangeChainProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIDeveloperSettings.cpp, строка 75 · function

```
void UWebAPIDeveloperSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 75–89

```
77 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
79 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
80 Объявляет — const FName PropertyName = Property->GetFName();
81 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWebAPIDeveloperSettings, AuthenticationSettings))
83   Перебор — for(const TObjectPtr<UWebAPIAuthenticationSettings>& Item : AuthenticationSettings)
85     Вызывает Item->SaveConfig()
87   Вызывает SaveConfig()
```

<a id="sym-356988"></a>

## UWebAPIDeveloperSettings::HandleHttpResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIDeveloperSettings.cpp, строка 92 · function

```
bool UWebAPIDeveloperSettings::HandleHttpResponse(EHttpResponseCodes::Type InResponseCode,TSharedPtr<IHttpResponse,ESPMode::ThreadSafe> InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-356989"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPILog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogWebAPI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-356990"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPILog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebAPI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-356991"></a>

## FWebAPIModule::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIModule.cpp, строка 7 · function

```
void FWebAPIModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-356992"></a>

## FWebAPIModule::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIModule.cpp, строка 12 · function

```
void FWebAPIModule::ShutdownModule()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-356993"></a>

## FWebAPIModule::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIModule.h, строка 12 · prototype

```
void FWebAPIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0357.md#sym-356991)

<a id="sym-356994"></a>

## FWebAPIModule::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIModule.h, строка 13 · prototype

```
void FWebAPIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0357.md#sym-356992)

<a id="sym-356995"></a>

## UWebAPIOperationObject::~UWebAPIOperationObject

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIOperationObject.cpp, строка 12 · function

```
UWebAPIOperationObject::~UWebAPIOperationObject()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Reset()
```

<a id="sym-356996"></a>

## UWebAPIOperationObject::Reset

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIOperationObject.cpp, строка 17 · function

```
void UWebAPIOperationObject::Reset()
```

AST · строки 17–33

```
19 Если (HttpRequest.IsValid())
21   Если (!EHttpRequestStatus::IsFinished(HttpRequest->GetStatus()) && Promise.IsValid())
23     Вызывает Promise->SetValue(FRawResponse{nullptr, nullptr, false, true})
26   Вызывает HttpRequest.Reset()
29 Если (Promise.IsValid())
31   Вызывает Promise.Reset()
```

<a id="sym-356997"></a>

## UWebAPIOperationObject::OnResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIOperationObject.cpp, строка 35 · function

```
void UWebAPIOperationObject::OnResponse(FHttpRequestPtr InRequest,FHttpResponsePtr InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings) const
```

AST · строки 35–40

```
37 Вызывает Promise->SetValue(FRawResponse{InRequest, InResponse, bInWasSuccessful, false})
38 Объявляет — const EHttpResponseCodes::Type ResponseCode = InResponse ? StaticCast<EHttpResponseCodes::Type>(InResponse->GetResponseCode()) : EHttpResponseCodes::Unknown;
39 Вызывает GEngine->GetEngineSubsystem<UWebAPISubsystem>()->HandleHttpResponse(ResponseCode, InResponse, bInWasSuccessful, InSettings)
```

<a id="sym-356998"></a>

## UWebAPIOperationObject::RequestInternal

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIOperationObject.cpp, строка 42 · function

```
TFuture<UWebAPIOperationObject::FRawResponse> UWebAPIOperationObject::RequestInternal(const FName & InVerb,UWebAPIDeveloperSettings * InSettings,TUniqueFunction<void (const TSharedRef<IHttpRequest,ESPMode::ThreadSafe>)> OnRequestCreated)
```

AST · строки 42–74

```
44 Вызывает check(!InVerb.IsNone())
45 Вызывает check(InSettings)
47 Вызывает Reset()
49 Объявляет — FHttpModule& HttpModule = FHttpModule::Get();
51 Записывает в HttpRequest значение HttpModule.CreateRequest()
52 Вызывает HttpRequest->SetVerb(InVerb.ToString())
54 Перебор — for(const TTuple<FString, FString>& HeaderPair : InSettings->MakeDefaultHeaders(InVerb))
56   Вызывает HttpRequest->SetHeader(HeaderPair.Key, HeaderPair.Value)
59 Вызывает HttpRequest->OnProcessRequestComplete().BindUObject(this, &UWebAPIOperationObject::OnResponse, InSettings)
62 Вызывает OnRequestCreated(HttpRequest.ToSharedRef())
64 Вызывает GEngine->GetEngineSubsystem<UWebAPISubsystem>()->HandleHttpRequest(HttpRequest, InSettings)
66 Записывает в Promise значение MakeShared<TPromise<FRawResponse>, ESPMode::ThreadSafe>()
68 Если (!HttpRequest->ProcessRequest())
70   Вызывает UE_LOGF(LogWebAPI, Warning, "Error processing HttpRequest")
73 Возвращает Promise->GetFuture()
```

<a id="sym-356999"></a>

## FWebAPIPooledOperation::Pop

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 20 · function

```
TObjectPtr<UWebAPIOperationObject> FWebAPIPooledOperation::Pop()
```

AST · строки 20–39

```
22 Если (ensureMsgf(!ItemClass.IsNull(), TEXT("ItemClass %s could not be loaded."), *ItemClass.GetAssetName()))
25   Если (AvailableItems.IsEmpty())
27     Объявляет — TObjectPtr<UWebAPIOperationObject> NewItem = NewObject<UWebAPIOperationObject>(GEngine->GetEngineSubsystemBase(UWebAPISubsystem::StaticClass()), ItemClass.LoadSynchronous());
28     Возвращает ItemsInUse.Add_GetRef(MoveTemp(NewItem))
32   Объявляет — TObjectPtr<UWebAPIOperationObject> AvailableItem = AvailableItems.Pop(EAllowShrinking::No);
35   Возвращает ItemsInUse.Add_GetRef(MoveTemp(AvailableItem))
38 Возвращает nullptr
```

<a id="sym-357000"></a>

## FWebAPIPooledOperation::Push

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 41 · function

```
bool FWebAPIPooledOperation::Push(const TObjectPtr<UWebAPIOperationObject> & InItem)
```

AST · строки 41–59

```
43 Вызывает check(InItem)
45 Ветка препроцессора — #if UE_BUILD_DEBUG
46   Вызывает check(ItemsInUse.Contains(InItem))
50 Объявляет — const int32 ItemsRemoved = ItemsInUse.RemoveSwap(InItem, EAllowShrinking::No);
53 Вызывает InItem->Reset()
56 Вызывает AvailableItems.Add(InItem)
58 Возвращает ItemsRemoved > 0
```

