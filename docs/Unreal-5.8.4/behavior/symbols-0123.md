# Записи 122001–123000

[По модулям](README.md) · [Предыдущий том](symbols-0122.md) · [Следующий том](symbols-0124.md)

<a id="sym-122001"></a>

## FChaosVDScene::GetParticleInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 204 · prototype

```
TSharedPtr<FChaosVDSceneParticle> FChaosVDScene::GetParticleInstance(int32 SolverID,int32 ParticleID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119620)

Комментарий исходника

```
Returns a ptr to the particle actor representing the provided Particle ID
@param SolverID ID of the solver owning the Particle
@param ParticleID ID of the particle
```

<a id="sym-122002"></a>

## FChaosVDScene::GetSolverInfoActorsMap

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 207 · function

```
const FChaosVDSolverInfoByIDMap & FChaosVDScene::GetSolverInfoActorsMap()
```

Границы Ctags · строки 207–210

```
209 Возвращает SolverDataContainerBySolverID
```

<a id="sym-122003"></a>

## FChaosVDScene::GetSolverInfoActor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 215 · prototype

```
AChaosVDSolverInfoActor * FChaosVDScene::GetSolverInfoActor(int32 SolverID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119621)

Комментарий исходника

```
Returns a ptr of a Solver info actor instance for the provided solver ID, if exists
@param SolverID ID of the solver
```

<a id="sym-122004"></a>

## FChaosVDScene::OnSolverInfoActorCreated

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 218 · function

```
FChaosVDSolverInfoActorCreatedDelegate & FChaosVDScene::OnSolverInfoActorCreated()
```

Границы Ctags · строки 218–221

```
220 Возвращает SolverInfoActorCreatedDelegate
```

<a id="sym-122005"></a>

## FChaosVDScene::OnSolverVisibilityUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 224 · function

```
FChaosVDSolverVisibilityChangedDelegate & FChaosVDScene::OnSolverVisibilityUpdated()
```

Границы Ctags · строки 224–227

```
226 Возвращает SolverVisibilityChangedDelegate
```

<a id="sym-122006"></a>

## FChaosVDScene::UpdateSelectionProxiesForActors

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 230 · prototype

```
void FChaosVDScene::UpdateSelectionProxiesForActors(TArrayView<AActor * > SelectedActors)
```

[Разбор связанной реализации](symbols-0120.md#sym-119628)

Комментарий исходника

```
Updates the render state of the hit proxies of an array of actors. This used to update the selection outline state
```

<a id="sym-122007"></a>

## FChaosVDScene::GetSolverDataSelectionObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 233 · function

```
TWeakPtr<FChaosVDSolverDataSelection> FChaosVDScene::GetSolverDataSelectionObject()
```

Выбирает возвращаемое выражение по условию SolverDataSelectionObject. При истинном условии вычисляется SolverDataSelectionObject, при ложном — nullptr.

AST · строки 233–236

```
235 Возвращает SolverDataSelectionObject ? SolverDataSelectionObject : nullptr
```

<a id="sym-122008"></a>

## FChaosVDScene::GetDataContainerActorsView

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 239 · function

```
TConstArrayView<TObjectPtr<AChaosVDDataContainerBaseActor>> FChaosVDScene::GetDataContainerActorsView() const
```

AST · строки 239–242

```
241 Возвращает AvailableDataContainerActors
```

<a id="sym-122009"></a>

## FChaosVDScene::GetLoadedRecording

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 244 · function

```
TSharedPtr<FChaosVDRecording> FChaosVDScene::GetLoadedRecording() const
```

AST · строки 244–247

```
246 Возвращает LoadedRecording
```

<a id="sym-122010"></a>

## FChaosVDScene::GetSelectedElementHandles

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 250 · prototype

```
TArray<FTypedElementHandle> FChaosVDScene::GetSelectedElementHandles()
```

[Разбор связанной реализации](symbols-0120.md#sym-119626)

Комментарий исходника

```
Returns the currently selected elements in the scene, which can then be further inspected with GetStructDataFromTypedElementHandle
```

<a id="sym-122011"></a>

## FChaosVDScene::GetTEDSSelectionSetName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 252 · prototype

```
FName FChaosVDScene::GetTEDSSelectionSetName()
```

[Разбор связанной реализации](symbols-0120.md#sym-119629)

<a id="sym-122012"></a>

## FChaosVDScene::ClearSelectionAndNotify

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 254 · prototype

```
void FChaosVDScene::ClearSelectionAndNotify()
```

[Разбор связанной реализации](symbols-0120.md#sym-119632)

<a id="sym-122013"></a>

## FChaosVDScene::RequestUpdate

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 256 · prototype

```
void FChaosVDScene::RequestUpdate()
```

[Разбор связанной реализации](symbols-0120.md#sym-119633)

<a id="sym-122014"></a>

## FChaosVDScene::Tick

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 258 · prototype

```
bool FChaosVDScene::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0120.md#sym-119634)

<a id="sym-122015"></a>

## FChaosVDScene::UpdateWorldStreamingLocation

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 260 · prototype

```
void FChaosVDScene::UpdateWorldStreamingLocation(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-0120.md#sym-119635)

<a id="sym-122016"></a>

## FChaosVDScene::GetWorldStreamingLocation

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 262 · function

```
const FVector & FChaosVDScene::GetWorldStreamingLocation() const
```

Границы Ctags · строки 262–265

```
264 Возвращает WorldStreamingLocation
```

<a id="sym-122017"></a>

## FChaosVDScene::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 273 · prototype

```
void FChaosVDScene::AppendSceneCompositionTestData(FChaosVDPlaybackEngineSnapshot & OutStateTestData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119636)

Комментарий исходника

```
Appends Scene Data relevant for functional tests
@param OutStateTestData Structure instance where to add the data
@note If you change the data being added here, you need to re-generate the snapshots used by the
scene integrity playback tests in the Simulation Tests Plugin
```

<a id="sym-122018"></a>

## FChaosVDScene::AddFromCVDWorldTagToActor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 279 · prototype

```
void FChaosVDScene::AddFromCVDWorldTagToActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0120.md#sym-119609)

<a id="sym-122019"></a>

## FChaosVDScene::SetLoadedRecording

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 283 · prototype

```
void FChaosVDScene::SetLoadedRecording(const TSharedPtr<FChaosVDRecording> & NewRecordingInstance)
```

[Разбор связанной реализации](symbols-0120.md#sym-119610)

<a id="sym-122020"></a>

## FChaosVDScene::GetMeshComponentsContainerActor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 287 · prototype

```
AActor * FChaosVDScene::GetMeshComponentsContainerActor() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119611)

<a id="sym-122021"></a>

## FChaosVDScene::GetSkySphereActor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 289 · function

```
AActor * FChaosVDScene::GetSkySphereActor() const
```

AST · строки 289–292

```
291 Возвращает SkySphere
```

<a id="sym-122022"></a>

## FChaosVDScene::PerformGarbageCollection

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 294 · prototype

```
void FChaosVDScene::PerformGarbageCollection()
```

[Разбор связанной реализации](symbols-0120.md#sym-119605)

<a id="sym-122023"></a>

## FChaosVDScene::CreateBaseLights

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 296 · prototype

```
void FChaosVDScene::CreateBaseLights(UWorld * TargetWorld)
```

[Разбор связанной реализации](symbols-0120.md#sym-119622)

<a id="sym-122024"></a>

## FChaosVDScene::CreatePostProcessingVolumes

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 298 · prototype

```
void FChaosVDScene::CreatePostProcessingVolumes(UWorld * TargetWorld)
```

[Разбор связанной реализации](symbols-0120.md#sym-119623)

<a id="sym-122025"></a>

## FChaosVDScene::GetOrCreateSolverInfoActor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 301 · prototype

```
AChaosVDSolverInfoActor * FChaosVDScene::GetOrCreateSolverInfoActor(int32 SolverID)
```

[Разбор связанной реализации](symbols-0120.md#sym-119612)

Комментарий исходника

```
Creates an actor that will contain all solver data for the provided Solver ID
```

<a id="sym-122026"></a>

## FChaosVDScene::GetOrCreateGameFrameInfoActor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 304 · prototype

```
AChaosVDGameFrameInfoActor * FChaosVDScene::GetOrCreateGameFrameInfoActor()
```

[Разбор связанной реализации](symbols-0120.md#sym-119613)

Комментарий исходника

```
Creates an actor that will contain all non-solver data for recorded from any thread
```

<a id="sym-122027"></a>

## FChaosVDScene::CreateMeshComponentsContainer

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 306 · prototype

```
AActor * FChaosVDScene::CreateMeshComponentsContainer(UWorld * TargetWorld)
```

[Разбор связанной реализации](symbols-0120.md#sym-119624)

<a id="sym-122028"></a>

## FChaosVDScene::CreatePhysicsVDWorld

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 309 · prototype

```
UWorld * FChaosVDScene::CreatePhysicsVDWorld()
```

[Разбор связанной реализации](symbols-0120.md#sym-119625)

Комментарий исходника

```
Creates the instance of the World which will be used the recorded data
```

<a id="sym-122029"></a>

## FChaosVDScene::GetSelectionHandleForObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 315 · prototype

```
FTypedElementHandle FChaosVDScene::GetSelectionHandleForObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119627)

Комментарий исходника

```
Returns the correct TypedElementHandle based on an object type so it can be used with the selection set object
```

<a id="sym-122030"></a>

## FChaosVDScene::HandleDeSelectElement

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 317 · prototype

```
void FChaosVDScene::HandleDeSelectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-0120.md#sym-119630)

<a id="sym-122031"></a>

## FChaosVDScene::HandleSelectElement

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 318 · prototype

```
void FChaosVDScene::HandleSelectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,FTypedElementListRef InSelectionSet,const FTypedElementSelectionOptions & InSelectionOptions)
```

[Разбор связанной реализации](symbols-0120.md#sym-119631)

<a id="sym-122032"></a>

## FChaosVDScene::InitializeSelectionSets

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 320 · prototype

```
void FChaosVDScene::InitializeSelectionSets()
```

[Разбор связанной реализации](symbols-0120.md#sym-119637)

<a id="sym-122033"></a>

## FChaosVDScene::DeInitializeSelectionSets

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 321 · prototype

```
void FChaosVDScene::DeInitializeSelectionSets()
```

[Разбор связанной реализации](symbols-0120.md#sym-119638)

<a id="sym-122034"></a>

## FChaosVDScene::HandleActorDestroyed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDScene.h, строка 323 · prototype

```
void FChaosVDScene::HandleActorDestroyed(AActor * ActorDestroyed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119639)

<a id="sym-122035"></a>

## FChaosVDSceneParticle::FChaosVDSceneParticle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 38 · prototype

```
FChaosVDSceneParticle::FChaosVDSceneParticle()
```

[Разбор связанной реализации](symbols-0120.md#sym-119646)

<a id="sym-122036"></a>

## FChaosVDSceneParticle::PreUpdateFromRecordedParticleData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 40 · prototype

```
void FChaosVDSceneParticle::PreUpdateFromRecordedParticleData(const TSharedPtr<FChaosVDParticleDataWrapper> & InRecordedData,const Chaos::FRigidTransform3 & SimulationTransform)
```

[Разбор связанной реализации](symbols-0120.md#sym-119653)

<a id="sym-122037"></a>

## FChaosVDSceneParticle::ProcessPendingParticleDataUpdates

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 41 · prototype

```
void FChaosVDSceneParticle::ProcessPendingParticleDataUpdates()
```

[Разбор связанной реализации](symbols-0120.md#sym-119654)

<a id="sym-122038"></a>

## FChaosVDSceneParticle::GetParticleData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 43 · function

```
TSharedPtr<const FChaosVDParticleDataWrapper> FChaosVDSceneParticle::GetParticleData() const
```

AST · строки 43–46

```
45 Возвращает ParticleDataPtr
```

<a id="sym-122039"></a>

## FChaosVDSceneParticle::SetParent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 48 · prototype

```
void FChaosVDSceneParticle::SetParent(const TSharedPtr<FChaosVDBaseSceneObject> & NewParent)
```

[Разбор связанной реализации](symbols-0120.md#sym-119678)

<a id="sym-122040"></a>

## FChaosVDSceneParticle::UpdateGeometryComponentsVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 50 · prototype

```
void FChaosVDSceneParticle::UpdateGeometryComponentsVisibility(EChaosVDParticleVisibilityUpdateFlags Flags=EChaosVDParticleVisibilityUpdateFlags::None)
```

[Разбор связанной реализации](symbols-0120.md#sym-119679)

<a id="sym-122041"></a>

## FChaosVDSceneParticle::UpdateGeometryColors

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 52 · prototype

```
void FChaosVDSceneParticle::UpdateGeometryColors()
```

[Разбор связанной реализации](symbols-0120.md#sym-119681)

<a id="sym-122042"></a>

## FChaosVDSceneParticle::SetIsActive

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 55 · prototype

```
void FChaosVDSceneParticle::SetIsActive(bool bNewActive)
```

[Разбор связанной реализации](symbols-0120.md#sym-119683)

Комментарий исходника

```
Changes the active state of this CVD Particle Actor
```

<a id="sym-122043"></a>

## FChaosVDSceneParticle::AddHiddenFlag

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 57 · prototype

```
void FChaosVDSceneParticle::AddHiddenFlag(EChaosVDHideParticleFlags Flag)
```

[Разбор связанной реализации](symbols-0120.md#sym-119684)

<a id="sym-122044"></a>

## FChaosVDSceneParticle::RemoveHiddenFlag

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 59 · prototype

```
void FChaosVDSceneParticle::RemoveHiddenFlag(EChaosVDHideParticleFlags Flag)
```

[Разбор связанной реализации](symbols-0120.md#sym-119685)

<a id="sym-122045"></a>

## FChaosVDSceneParticle::HideImmediate

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 66 · prototype

```
void FChaosVDSceneParticle::HideImmediate(EChaosVDHideParticleFlags Flag)
```

[Разбор связанной реализации](symbols-0120.md#sym-119686)

Комментарий исходника

```
Performs all the required steps to hide a particle and update the viewport / scene outliner.
@param Flag Context flags about what is hiding this particle
@note Don't use when performing operation on multiple particles or other performance sensitive operations.
See UChaosVDParticleDataComponent for examples of batch visibility update operations
```

<a id="sym-122046"></a>

## FChaosVDSceneParticle::ShowImmediate

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 72 · prototype

```
void FChaosVDSceneParticle::ShowImmediate()
```

[Разбор связанной реализации](symbols-0120.md#sym-119687)

Комментарий исходника

```
Performs all the required steps to show a particle and update the viewport / scene outliner.
@note Don't use when performing operation on multiple particles or other performance sensitive operations.
See UChaosVDParticleDataComponent for examples of batch visibility update operations
```

<a id="sym-122047"></a>

## FChaosVDSceneParticle::GetHideFlags

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 74 · function

```
EChaosVDHideParticleFlags FChaosVDSceneParticle::GetHideFlags() const
```

AST · строки 74–77

```
76 Возвращает HideParticleFlags
```

<a id="sym-122048"></a>

## FChaosVDSceneParticle::IsVisible

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 79 · function

```
bool FChaosVDSceneParticle::IsVisible() const
```

Результат определяет оператор == для левого операнда HideParticleFlags и правого операнда EChaosVDHideParticleFlags::None.

AST · строки 79–82

```
81 Возвращает HideParticleFlags == EChaosVDHideParticleFlags::None
```

<a id="sym-122049"></a>

## FChaosVDSceneParticle::IsActive

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 87 · function

```
bool FChaosVDSceneParticle::IsActive() const
```

AST · строки 87–90

```
89 Возвращает bIsActive
```

<a id="sym-122050"></a>

## FChaosVDSceneParticle::GetBoundingBox

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 92 · prototype

```
FBox FChaosVDSceneParticle::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119663)

<a id="sym-122051"></a>

## FChaosVDSceneParticle::GetInflatedBoundingBox

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 93 · prototype

```
FBox FChaosVDSceneParticle::GetInflatedBoundingBox() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119664)

<a id="sym-122052"></a>

## FChaosVDSceneParticle::GetChaosBoundingBox

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 94 · prototype

```
Chaos::TAABB<double,3> FChaosVDSceneParticle::GetChaosBoundingBox() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119665)

<a id="sym-122053"></a>

## FChaosVDSceneParticle::GetCollisionData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 96 · prototype

```
TConstArrayView<TSharedPtr<FChaosVDParticlePairMidPhase>> FChaosVDSceneParticle::GetCollisionData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119666)

<a id="sym-122054"></a>

## FChaosVDSceneParticle::HasCollisionData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 97 · prototype

```
bool FChaosVDSceneParticle::HasCollisionData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119667)

<a id="sym-122055"></a>

## FChaosVDSceneParticle::GetCharacterGroundConstraintData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 100 · prototype

```
void FChaosVDSceneParticle::GetCharacterGroundConstraintData(TArray<TSharedPtr<FChaosVDCharacterGroundConstraint>> & OutConstraintsFound)
```

[Разбор связанной реализации](symbols-0120.md#sym-119670)

Комментарий исходника

```
BEGIN IChaosVDCharacterGroundConstraintDataProviderInterface
```

<a id="sym-122056"></a>

## FChaosVDSceneParticle::HasCharacterGroundConstraintData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 101 · prototype

```
bool FChaosVDSceneParticle::HasCharacterGroundConstraintData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119671)

<a id="sym-122057"></a>

## FChaosVDSceneParticle::SetIsServerParticle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 104 · function

```
void FChaosVDSceneParticle::SetIsServerParticle(bool bNewIsServer)
```

Выполняет присваивание bIsServer из bNewIsServer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в bIsServer значение bNewIsServer
```

<a id="sym-122058"></a>

## FChaosVDSceneParticle::GetIsServerParticle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 109 · function

```
bool FChaosVDSceneParticle::GetIsServerParticle() const
```

AST · строки 109–112

```
111 Возвращает bIsServer
```

<a id="sym-122059"></a>

## FChaosVDSceneParticle::UpdateMeshInstancesSelectionState

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 114 · prototype

```
void FChaosVDSceneParticle::UpdateMeshInstancesSelectionState()
```

[Разбор связанной реализации](symbols-0120.md#sym-119668)

<a id="sym-122060"></a>

## FChaosVDSceneParticle::GetMeshInstances

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 117 · function

```
TConstArrayView<TSharedRef<FChaosVDInstancedMeshData>> FChaosVDSceneParticle::GetMeshInstances() const
```

AST · строки 117–120

```
119 Возвращает MeshDataHandles
```

<a id="sym-122061"></a>

## FChaosVDSceneParticle::SetSelectedMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 122 · prototype

```
void FChaosVDSceneParticle::SetSelectedMeshInstance(const TWeakPtr<FChaosVDInstancedMeshData> & GeometryInstanceToSelect)
```

[Разбор связанной реализации](symbols-0120.md#sym-119655)

<a id="sym-122062"></a>

## FChaosVDSceneParticle::GetSelectedMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 124 · function

```
TWeakPtr<FChaosVDInstancedMeshData> FChaosVDSceneParticle::GetSelectedMeshInstance() const
```

AST · строки 124–127

```
126 Возвращает CurrentSelectedGeometryInstance
```

<a id="sym-122063"></a>

## FChaosVDSceneParticle::HandleDeSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 131 · prototype

```
void FChaosVDSceneParticle::HandleDeSelected()
```

[Разбор связанной реализации](symbols-0120.md#sym-119656)

<a id="sym-122064"></a>

## FChaosVDSceneParticle::HandleSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 132 · prototype

```
void FChaosVDSceneParticle::HandleSelected()
```

[Разбор связанной реализации](symbols-0120.md#sym-119657)

<a id="sym-122065"></a>

## FChaosVDSceneParticle::IsSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 134 · prototype

```
bool FChaosVDSceneParticle::IsSelected()
```

[Разбор связанной реализации](symbols-0120.md#sym-119658)

<a id="sym-122066"></a>

## FChaosVDSceneParticle::SetScene

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 136 · function

```
void FChaosVDSceneParticle::SetScene(const TWeakPtr<FChaosVDScene> & NewScene)
```

Выполняет присваивание SceneWeakPtr из NewScene. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в SceneWeakPtr значение NewScene
```

<a id="sym-122067"></a>

## FChaosVDSceneParticle::GetScene

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 141 · function

```
TWeakPtr<FChaosVDScene> FChaosVDSceneParticle::GetScene() const
```

AST · строки 141–144

```
143 Возвращает SceneWeakPtr
```

<a id="sym-122068"></a>

## FChaosVDSceneParticle::GetParentParticle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 146 · function

```
TWeakPtr<FChaosVDSceneParticle> FChaosVDSceneParticle::GetParentParticle()
```

AST · строки 146–149

```
148 Возвращает ParentParticleInstance
```

<a id="sym-122069"></a>

## FChaosVDSceneParticle::GetRootImplicitView

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 151 · function

```
TWeakPtr<Chaos::VD::FChaosVDImplicitObjectView> FChaosVDSceneParticle::GetRootImplicitView() const
```

Возвращает результат RootImplicitView.ToWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает RootImplicitView.ToWeakPtr()
```

<a id="sym-122070"></a>

## FChaosVDSceneParticle::GetDirtyFlags

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 156 · function

```
EChaosVDSceneParticleDirtyFlags FChaosVDSceneParticle::GetDirtyFlags() const
```

AST · строки 156–159

```
158 Возвращает DirtyFlags
```

<a id="sym-122071"></a>

## FChaosVDSceneParticle::RemoveAllGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 161 · prototype

```
void FChaosVDSceneParticle::RemoveAllGeometry()
```

[Разбор связанной реализации](symbols-0120.md#sym-119647)

<a id="sym-122072"></a>

## FChaosVDSceneParticle::GetStreamingBounds

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 163 · prototype

```
FBox FChaosVDSceneParticle::GetStreamingBounds() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119649)

<a id="sym-122073"></a>

## FChaosVDSceneParticle::SyncStreamingState

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 165 · prototype

```
void FChaosVDSceneParticle::SyncStreamingState()
```

[Разбор связанной реализации](symbols-0120.md#sym-119650)

<a id="sym-122074"></a>

## FChaosVDSceneParticle::GetStreamingID

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 167 · prototype

```
int32 FChaosVDSceneParticle::GetStreamingID() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119651)

<a id="sym-122075"></a>

## FChaosVDSceneParticle::UpdateGeometry

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 171 · prototype

```
void FChaosVDSceneParticle::UpdateGeometry(const Chaos::FConstImplicitObjectPtr & InImplicitObject,EChaosVDActorGeometryUpdateFlags OptionsFlags=EChaosVDActorGeometryUpdateFlags::None)
```

[Разбор связанной реализации](symbols-0120.md#sym-119660)

<a id="sym-122076"></a>

## FChaosVDSceneParticle::CalculateAndCacheBounds

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 173 · prototype

```
void FChaosVDSceneParticle::CalculateAndCacheBounds() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119662)

<a id="sym-122077"></a>

## FChaosVDSceneParticle::UpdateParent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 175 · prototype

```
void FChaosVDSceneParticle::UpdateParent(const TSharedPtr<FChaosVDParticleDataWrapper> & InRecordedData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119652)

<a id="sym-122078"></a>

## FChaosVDSceneParticle::ProcessUpdatedAndRemovedHandles

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 177 · prototype

```
void FChaosVDSceneParticle::ProcessUpdatedAndRemovedHandles(TArray<TPair<TSharedPtr<FChaosVDExtractedGeometryDataHandle>,TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>> & OutExtractedGeometryDataHandles)
```

[Разбор связанной реализации](symbols-0120.md#sym-119659)

<a id="sym-122079"></a>

## FChaosVDSceneParticle::GetCollisionMidPhasesArray

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 179 · prototype

```
const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>> * FChaosVDSceneParticle::GetCollisionMidPhasesArray() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119672)

<a id="sym-122080"></a>

## FChaosVDSceneParticle::GetCharacterGroundConstraintArray

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 181 · prototype

```
const TArray<TSharedPtr<FChaosVDConstraintDataWrapperBase>> * FChaosVDSceneParticle::GetCharacterGroundConstraintArray() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119673)

<a id="sym-122081"></a>

## FChaosVDSceneParticle::UpdateShapeDataComponents

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 183 · prototype

```
void FChaosVDSceneParticle::UpdateShapeDataComponents()
```

[Разбор связанной реализации](symbols-0120.md#sym-119674)

<a id="sym-122082"></a>

## FChaosVDSceneParticle::ApplyPendingTransformData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 185 · prototype

```
void FChaosVDSceneParticle::ApplyPendingTransformData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119676)

<a id="sym-122083"></a>

## FChaosVDSceneParticle::VisitGeometryInstances

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 188 · prototype

```
void FChaosVDSceneParticle::VisitGeometryInstances(const TTaskCallback & VisitorCallback)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 47](symbols-0120.md#sym-119644) · [строка 73](symbols-0120.md#sym-119647) · [строка 451](symbols-0120.md#sym-119660) · [строка 621](symbols-0120.md#sym-119668)

<a id="sym-122084"></a>

## FChaosVDSceneParticle::VisitGeometryInstances

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneParticle.h, строка 228 · function

```
void FChaosVDSceneParticle::VisitGeometryInstances(const TVisitorCallback & VisitorCallback)
```

AST · строки 228–234

```
230 Перебор — for (TSharedRef<FChaosVDInstancedMeshData>& MeshDataHandle : MeshDataHandles)
232   Вызывает VisitorCallback(MeshDataHandle)
```

<a id="sym-122085"></a>

## FChaosVDSceneSelectionObserver::FChaosVDSceneSelectionObserver

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneSelectionObserver.h, строка 17 · prototype

```
FChaosVDSceneSelectionObserver::FChaosVDSceneSelectionObserver()
```

[Разбор связанной реализации](symbols-0120.md#sym-119730)

<a id="sym-122086"></a>

## FChaosVDSceneSelectionObserver::~FChaosVDSceneSelectionObserver

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneSelectionObserver.h, строка 18 · prototype

```
FChaosVDSceneSelectionObserver::~FChaosVDSceneSelectionObserver()
```

[Разбор связанной реализации](symbols-0120.md#sym-119731)

<a id="sym-122087"></a>

## FChaosVDSceneSelectionObserver::RegisterSelectionSetObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneSelectionObserver.h, строка 23 · prototype

```
void FChaosVDSceneSelectionObserver::RegisterSelectionSetObject(UTypedElementSelectionSet * SelectionSetObject)
```

[Разбор связанной реализации](symbols-0120.md#sym-119732)

Комментарий исходника

```
Stores a weak ptr to the selection set object containing the current selection state
```

<a id="sym-122088"></a>

## FChaosVDSceneSelectionObserver::GetSelectionSetObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneSelectionObserver.h, строка 25 · function

```
const UTypedElementSelectionSet * FChaosVDSceneSelectionObserver::GetSelectionSetObject() const
```

AST · строки 25–25

```
25 Возвращает ObservedSelection.IsValid() ? ObservedSelection.Get() : nullptr
```

<a id="sym-122089"></a>

## FChaosVDSceneSelectionObserver::HandlePreSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneSelectionObserver.h, строка 30 · function

```
void FChaosVDSceneSelectionObserver::HandlePreSelectionChange(const UTypedElementSelectionSet * SelectionSetPreChange)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-122090"></a>

## FChaosVDSceneSelectionObserver::HandlePostSelectionChange

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneSelectionObserver.h, строка 35 · function

```
void FChaosVDSceneSelectionObserver::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangesSelectionSet)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-122091"></a>

## IChaosVDStreamingDataSource::~IChaosVDStreamingDataSource

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 35 · prototype

```
IChaosVDStreamingDataSource::~IChaosVDStreamingDataSource()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-122092"></a>

## IChaosVDStreamingDataSource::GetStreamableSceneObjects

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 37 · prototype

```
TConstArrayView<TSharedRef<FChaosVDBaseSceneObject>> IChaosVDStreamingDataSource::GetStreamableSceneObjects() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-122093"></a>

## IChaosVDStreamingDataSource::GetObjectsLock

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 38 · prototype

```
FRWLock & IChaosVDStreamingDataSource::GetObjectsLock() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-122094"></a>

## FChaosVDSceneStreaming::FChaosVDSceneStreaming

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 51 · prototype

```
FChaosVDSceneStreaming::FChaosVDSceneStreaming()
```

[Разбор связанной реализации](symbols-0120.md#sym-119733)

<a id="sym-122095"></a>

## FChaosVDSceneStreaming::Initialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 69 · prototype

```
void FChaosVDSceneStreaming::Initialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119735)

<a id="sym-122096"></a>

## FChaosVDSceneStreaming::DeInitialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 70 · prototype

```
void FChaosVDSceneStreaming::DeInitialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119736)

<a id="sym-122097"></a>

## FChaosVDSceneStreaming::Tick

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 72 · prototype

```
bool FChaosVDSceneStreaming::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0120.md#sym-119737)

<a id="sym-122098"></a>

## FChaosVDSceneStreaming::EnqueuePendingTrackingOperation

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 75 · prototype

```
void FChaosVDSceneStreaming::EnqueuePendingTrackingOperation(const FPendingTrackingOperation && Operation)
```

[Разбор связанной реализации](symbols-0120.md#sym-119739)

Комментарий исходника

```
Adds an object tracking operation to the queue
```

<a id="sym-122099"></a>

## FChaosVDSceneStreaming::EnqueuePendingTrackingOperation

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 82 · prototype

```
void FChaosVDSceneStreaming::EnqueuePendingTrackingOperation(const TSharedRef<FChaosVDBaseSceneObject> & InSceneObject,FPendingTrackingOperation::EType Type)
```

[Разбор связанной реализации](symbols-0120.md#sym-119740)

Комментарий исходника

```
Creates the request object tracking operation for the provided object and adds it to the queue
@param InSceneObject Object from which create the operation from
@param Type Type of operation to perform (AddOrUpdate, Remove)
```

<a id="sym-122100"></a>

## FChaosVDSceneStreaming::UpdateStreamingSourceLocation

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 88 · prototype

```
void FChaosVDSceneStreaming::UpdateStreamingSourceLocation(const FVector & NewLocation)
```

[Разбор связанной реализации](symbols-0120.md#sym-119741)

Комментарий исходника

```
Updates the current location used to calculate what objects should be fully loaded or not
@param NewLocation New streaming source location
```

<a id="sym-122101"></a>

## FChaosVDSceneStreaming::IsInStreamingRange

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 94 · prototype

```
bool FChaosVDSceneStreaming::IsInStreamingRange(const FBox & Bounds) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119742)

Комментарий исходника

```
Returns true if the provided bounds are within the current calculated streaming volume
@param Bounds Bounds to evaluate
```

<a id="sym-122102"></a>

## FChaosVDSceneStreaming::UpdateStreamingStateForObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 100 · prototype

```
void FChaosVDSceneStreaming::UpdateStreamingStateForObject(const TSharedRef<FChaosVDBaseSceneObject> & InSceneObject) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119743)

Комментарий исходника

```
Sets the correct streaming state for the provided object based on its bounds
@param InSceneObject Object to evaluate
```

<a id="sym-122103"></a>

## FChaosVDSceneStreaming::CreateStreamingTrackingOperation

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 107 · prototype

```
FPendingTrackingOperation FChaosVDSceneStreaming::CreateStreamingTrackingOperation(const TSharedRef<FChaosVDBaseSceneObject> & InSceneObject,FPendingTrackingOperation::EType Type)
```

[Разбор связанной реализации](symbols-0120.md#sym-119744)

Комментарий исходника

```
Creates an object tracking operation structure with the necessary data to update the streaming system state for this object
@param InSceneObject Object from which get the necessary data
@param Type Operation type (AddOrUpdate, Remove)
```

<a id="sym-122104"></a>

## FChaosVDSceneStreaming::Reset

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 112 · prototype

```
void FChaosVDSceneStreaming::Reset()
```

[Разбор связанной реализации](symbols-0120.md#sym-119745)

Комментарий исходника

```
Resets the streaming system state
```

<a id="sym-122105"></a>

## FChaosVDSceneStreaming::SetStreamingDataSource

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 118 · prototype

```
void FChaosVDSceneStreaming::SetStreamingDataSource(IChaosVDStreamingDataSource * InStreamingDataSource)
```

[Разбор связанной реализации](symbols-0120.md#sym-119746)

Комментарий исходника

```
Sets a ptr to an array with all the objects managed by this streaming system
@param InStreamingDataSource Object that provides access to the data this system will manage
```

<a id="sym-122106"></a>

## FChaosVDSceneStreaming::SetStreamingEnabled

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 123 · prototype

```
void FChaosVDSceneStreaming::SetStreamingEnabled(bool bNewEnabled)
```

[Разбор связанной реализации](symbols-0120.md#sym-119747)

Комментарий исходника

```
Changes the enabled state of this streaming system, and updates the world acordingly
@param bNewEnabled New enabled state
```

<a id="sym-122107"></a>

## FChaosVDSceneStreaming::SetScene

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 129 · function

```
void FChaosVDSceneStreaming::SetScene(const TWeakPtr<FChaosVDScene> & InSceneWeakPtr)
```

Выполняет присваивание SceneWeakPtr из InSceneWeakPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в SceneWeakPtr значение InSceneWeakPtr
```

<a id="sym-122108"></a>

## FChaosVDSceneStreaming::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 138 · prototype

```
void FChaosVDSceneStreaming::HandleSettingsChanged(UObject * SettingsObject)
```

[Разбор связанной реализации](symbols-0120.md#sym-119748)

Комментарий исходника

```
Handles any streaming settings changes done by the user and updates the world accordingly
@param SettingsObject Object containing the new settings data
```

<a id="sym-122109"></a>

## FChaosVDSceneStreaming::IsEnabled

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 142 · function

```
bool FChaosVDSceneStreaming::IsEnabled() const
```

AST · строки 142–145

```
144 Возвращает bIsStreamingSystemEnabled
```

<a id="sym-122110"></a>

## FChaosVDSceneStreaming::SetDirtyFlags

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 149 · prototype

```
void FChaosVDSceneStreaming::SetDirtyFlags(EChaosVDStreamingDirtyFlags Flag)
```

[Разбор связанной реализации](symbols-0120.md#sym-119749)

<a id="sym-122111"></a>

## FChaosVDSceneStreaming::RemoveDirtyFlag

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 150 · prototype

```
void FChaosVDSceneStreaming::RemoveDirtyFlag(EChaosVDStreamingDirtyFlags Flag)
```

[Разбор связанной реализации](symbols-0120.md#sym-119750)

<a id="sym-122112"></a>

## FChaosVDSceneStreaming::ProcessPendingOperations

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 152 · prototype

```
void FChaosVDSceneStreaming::ProcessPendingOperations()
```

[Разбор связанной реализации](symbols-0120.md#sym-119751)

<a id="sym-122113"></a>

## FChaosVDSceneStreaming::UpdateStreamingState

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 154 · prototype

```
void FChaosVDSceneStreaming::UpdateStreamingState()
```

[Разбор связанной реализации](symbols-0120.md#sym-119752)

<a id="sym-122114"></a>

## FChaosVDSceneStreaming::SetStreamingExtent

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 156 · prototype

```
void FChaosVDSceneStreaming::SetStreamingExtent(float NewExtent)
```

[Разбор связанной реализации](symbols-0120.md#sym-119754)

<a id="sym-122115"></a>

## FChaosVDSceneStreaming::UpdateStreamingQueryShape

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 158 · prototype

```
void FChaosVDSceneStreaming::UpdateStreamingQueryShape()
```

[Разбор связанной реализации](symbols-0120.md#sym-119755)

<a id="sym-122116"></a>

## FChaosVDSceneStreaming::ReBuildAccelStructureFromSourceDataArray

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 160 · prototype

```
void FChaosVDSceneStreaming::ReBuildAccelStructureFromSourceDataArray()
```

[Разбор связанной реализации](symbols-0120.md#sym-119756)

<a id="sym-122117"></a>

## FChaosVDSceneStreaming::MakeEverythingVisible

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 162 · prototype

```
void FChaosVDSceneStreaming::MakeEverythingVisible()
```

[Разбор связанной реализации](symbols-0120.md#sym-119757)

<a id="sym-122118"></a>

## FChaosVDSceneStreaming::FQueryVisitor::FQueryVisitor

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 196 · function

```
FChaosVDSceneStreaming::FQueryVisitor::FQueryVisitor(TSet<int32> & InResults)
```

AST · строки 196–199

```
196 Инициализирует — : CollectedResults(InResults)
197 Пустое тело функции.
```

<a id="sym-122119"></a>

## FChaosVDSceneStreaming::FQueryVisitor::VisitOverlap

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 201 · function

```
bool FChaosVDSceneStreaming::FQueryVisitor::VisitOverlap(const Chaos::TSpatialVisitorData<int32> & Instance)
```

AST · строки 201–205

```
203 Вызывает CollectedResults.Add(Instance.Payload)
204 Возвращает true
```

<a id="sym-122120"></a>

## FChaosVDSceneStreaming::FQueryVisitor::VisitSweep

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 206 · function

```
bool FChaosVDSceneStreaming::FQueryVisitor::VisitSweep(const Chaos::TSpatialVisitorData<int32> & Instance,Chaos::FQueryFastData & CurData)
```

AST · строки 206–210

```
208 Вызывает check(false)
209 Возвращает true
```

<a id="sym-122121"></a>

## FChaosVDSceneStreaming::FQueryVisitor::VisitRaycast

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 211 · function

```
bool FChaosVDSceneStreaming::FQueryVisitor::VisitRaycast(const Chaos::TSpatialVisitorData<int32> & Instance,Chaos::FQueryFastData & CurData)
```

AST · строки 211–215

```
213 Вызывает check(false)
214 Возвращает true
```

<a id="sym-122122"></a>

## FChaosVDSceneStreaming::FQueryVisitor::GetQueryData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 218 · function

```
const void * FChaosVDSceneStreaming::FQueryVisitor::GetQueryData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 218–221

```
220 Возвращает nullptr
```

<a id="sym-122123"></a>

## FChaosVDSceneStreaming::FQueryVisitor::GetSimData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 224 · function

```
const void * FChaosVDSceneStreaming::FQueryVisitor::GetSimData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 224–227

```
226 Возвращает nullptr
```

<a id="sym-122124"></a>

## FChaosVDSceneStreaming::FQueryVisitor::GetQueryPayload

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 229 · function

```
const void * FChaosVDSceneStreaming::FQueryVisitor::GetQueryPayload() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 229–232

```
231 Возвращает nullptr
```

<a id="sym-122125"></a>

## FChaosVDSceneStreaming::FQueryVisitor::HasBlockingHit

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 234 · function

```
bool FChaosVDSceneStreaming::FQueryVisitor::HasBlockingHit() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 234–237

```
236 Возвращает false
```

<a id="sym-122126"></a>

## FChaosVDSceneStreaming::FQueryVisitor::ShouldIgnore

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 240 · function

```
bool FChaosVDSceneStreaming::FQueryVisitor::ShouldIgnore(const Chaos::TSpatialVisitorData<int32> & Instance) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 240–243

```
242 Возвращает false
```

<a id="sym-122127"></a>

## FChaosVDSceneStreaming::FQueryVisitor::PrePreFilter

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSceneStreaming.h, строка 245 · function

```
const bool FChaosVDSceneStreaming::FQueryVisitor::PrePreFilter(int) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–248

```
247 Возвращает false
```

<a id="sym-122128"></a>

## FChaosVDSettingsManager::FChaosVDSettingsManager

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 13 · prototype

```
FChaosVDSettingsManager::FChaosVDSettingsManager()
```

[Разбор связанной реализации](symbols-0120.md#sym-119763)

<a id="sym-122129"></a>

## FChaosVDSettingsManager::AddReferencedObjects

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 15 · prototype

```
void FChaosVDSettingsManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0120.md#sym-119764)

<a id="sym-122130"></a>

## FChaosVDSettingsManager::GetReferencerName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 16 · prototype

```
FString FChaosVDSettingsManager::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119765)

<a id="sym-122131"></a>

## FChaosVDSettingsManager::Get

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 18 · prototype

```
FChaosVDSettingsManager & FChaosVDSettingsManager::Get()
```

[Разбор связанной реализации](symbols-0120.md#sym-119766)

<a id="sym-122132"></a>

## FChaosVDSettingsManager::TryGet

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 20 · prototype

```
FChaosVDSettingsManager * FChaosVDSettingsManager::TryGet()
```

[Разбор связанной реализации](symbols-0120.md#sym-119767)

Комментарий исходника

```
Returns nullptr if the singleton has not been created yet or has already been torn down.
```

<a id="sym-122133"></a>

## FChaosVDSettingsManager::TearDown

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 21 · prototype

```
void FChaosVDSettingsManager::TearDown()
```

[Разбор связанной реализации](symbols-0120.md#sym-119768)

<a id="sym-122134"></a>

## FChaosVDSettingsManager::GetSettingsObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 25 · prototype

```
SettingsClass * FChaosVDSettingsManager::GetSettingsObject()
```

[Разбор связанной реализации](symbols-0123.md#sym-122139)

Комментарий исходника

```
Returns the setting object of the specified class - If the object does not exist yet, it will be created during this call
```

<a id="sym-122135"></a>

## FChaosVDSettingsManager::GetSettingsObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 28 · prototype

```
UChaosVDSettingsObjectBase * FChaosVDSettingsManager::GetSettingsObject(UClass * SettingsClass)
```

[Разбор связанной реализации](symbols-0120.md#sym-119769)

Комментарий исходника

```
Returns the setting object of the specified class - If the object does not exist yet, it will be created during this call
```

<a id="sym-122136"></a>

## FChaosVDSettingsManager::ResetSettings

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 32 · prototype

```
void FChaosVDSettingsManager::ResetSettings()
```

[Разбор связанной реализации](symbols-0123.md#sym-122140)

Комментарий исходника

```
Deletes any saved config for the setting object of the specified class, and restores its values to be the same as the CDO
```

<a id="sym-122137"></a>

## FChaosVDSettingsManager::ResetSettings

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 35 · prototype

```
void FChaosVDSettingsManager::ResetSettings(UClass * SettingsClass)
```

[Разбор связанной реализации](symbols-0120.md#sym-119770)

Комментарий исходника

```
Deletes any saved config for the setting object of the specified class, and restores its values to be the same as the CDO
```

<a id="sym-122138"></a>

## FChaosVDSettingsManager::RestoreConfigPropertiesValuesFromCDO

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 39 · prototype

```
void FChaosVDSettingsManager::RestoreConfigPropertiesValuesFromCDO(UChaosVDSettingsObjectBase * TargetSettingsObject)
```

[Разбор связанной реализации](symbols-0120.md#sym-119771)

<a id="sym-122139"></a>

## FChaosVDSettingsManager::GetSettingsObject

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 46 · function

```
SettingsClass * FChaosVDSettingsManager::GetSettingsObject()
```

AST · строки 46–49

```
48 Возвращает Cast<SettingsClass>(GetSettingsObject(SettingsClass::StaticClass()))
```

<a id="sym-122140"></a>

## FChaosVDSettingsManager::ResetSettings

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSettingsManager.h, строка 52 · function

```
void FChaosVDSettingsManager::ResetSettings()
```

AST · строки 52–56

```
54 Объявляет — UClass* ObjectClass = SettingsClass::StaticClass();
55 Вызывает ResetSettings(ObjectClass)
```

<a id="sym-122141"></a>

## FChaosVDSelectionMultipleView::AddData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 34 · prototype

```
void FChaosVDSelectionMultipleView::AddData(StructType * Struct,FName GroupName=NAME_None)
```

[Разбор связанной реализации](symbols-0123.md#sym-122144)

<a id="sym-122142"></a>

## FChaosVDSelectionMultipleView::AddData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 36 · function

```
void FChaosVDSelectionMultipleView::AddData(TSharedPtr<FStructOnScope> StructOnScope,FName GroupName=NAME_None)
```

Передаёт управление DataInstances.Add с аргументами { StructOnScope, GroupName }. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает DataInstances.Add({ StructOnScope, GroupName })
```

<a id="sym-122143"></a>

## FChaosVDSelectionMultipleView::Clear

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 41 · function

```
void FChaosVDSelectionMultipleView::Clear()
```

Передаёт управление DataInstances.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает DataInstances.Empty()
```

<a id="sym-122144"></a>

## FChaosVDSelectionMultipleView::AddData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 53 · function

```
void FChaosVDSelectionMultipleView::AddData(StructType * Struct,FName GroupName)
```

AST · строки 53–61

```
55 Если (!Struct)
57   Завершает вызов без значения
60 Вызывает DataInstances.Add({ MakeShared<FStructOnScope>(StructType::StaticStruct(), reinterpret_cast<uint8*>(Struct)), GroupName })
```

<a id="sym-122145"></a>

## FChaosVDSolverDataSelectionHandle::~FChaosVDSolverDataSelectionHandle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 68 · prototype

```
FChaosVDSolverDataSelectionHandle::~FChaosVDSolverDataSelectionHandle()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-122146"></a>

## FChaosVDSolverDataSelectionHandle::SetHandleData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 72 · prototype

```
void FChaosVDSolverDataSelectionHandle::SetHandleData(const TSharedPtr<DataStructType> & Data)
```

[Разбор связанной реализации](symbols-0123.md#sym-122160)

Комментарий исходника

```
Set the data this handle points to
```

<a id="sym-122147"></a>

## FChaosVDSolverDataSelectionHandle::SetHandleContext

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 76 · prototype

```
void FChaosVDSolverDataSelectionHandle::SetHandleContext(ContextDataStructType && ContextData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122161)

Комментарий исходника

```
Set the data that acts as context for this handle
```

<a id="sym-122148"></a>

## FChaosVDSolverDataSelectionHandle::SetOwner

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 79 · prototype

```
void FChaosVDSolverDataSelectionHandle::SetOwner(const TSharedPtr<FChaosVDSolverDataSelection> & InOwner)
```

[Разбор связанной реализации](symbols-0120.md#sym-119774)

Комментарий исходника

```
Sets the selection system instance that owns this handle
```

<a id="sym-122149"></a>

## FChaosVDSolverDataSelectionHandle::IsSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 82 · prototype

```
bool FChaosVDSolverDataSelectionHandle::IsSelected()
```

[Разбор связанной реализации](symbols-0120.md#sym-119775)

Комментарий исходника

```
Returns tru if the data from this selection handle is currently selected
```

<a id="sym-122150"></a>

## FChaosVDSolverDataSelectionHandle::IsValid

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 85 · prototype

```
bool FChaosVDSolverDataSelectionHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119776)

Комментарий исходника

```
Return true if this handle is valid
```

<a id="sym-122151"></a>

## FChaosVDSolverDataSelectionHandle::IsA

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 89 · prototype

```
bool FChaosVDSolverDataSelectionHandle::IsA() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122162)

Комментарий исходника

```
Returns true if the data referenced by this handle is from the specified type
```

<a id="sym-122152"></a>

## FChaosVDSolverDataSelectionHandle::GetData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 93 · prototype

```
DataStructType * FChaosVDSolverDataSelectionHandle::GetData() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122163)

Комментарий исходника

```
Returns a raw ptr to the data this handled references
```

<a id="sym-122153"></a>

## FChaosVDSolverDataSelectionHandle::GetDataAsShared

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 97 · prototype

```
TSharedPtr<DataStructType> FChaosVDSolverDataSelectionHandle::GetDataAsShared() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122164)

Комментарий исходника

```
Returns a shared ptr to the data this handled references
```

<a id="sym-122154"></a>

## FChaosVDSolverDataSelectionHandle::GetContextData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 101 · prototype

```
ContextDataStructType * FChaosVDSolverDataSelectionHandle::GetContextData() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122165)

Комментарий исходника

```
Returns a raw ptr to the context data this handled references
```

<a id="sym-122155"></a>

## FChaosVDSolverDataSelectionHandle::GetDataAsStructScope

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 104 · function

```
TSharedPtr<FStructOnScope> FChaosVDSolverDataSelectionHandle::GetDataAsStructScope()
```

AST · строки 104–107

```
106 Возвращает SelectedDataStruct
```

<a id="sym-122156"></a>

## FChaosVDSolverDataSelectionHandle::GetCustomDataReadOnlyStructViewForDetails

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 112 · function

```
TSharedPtr<FStructOnScope> FChaosVDSolverDataSelectionHandle::GetCustomDataReadOnlyStructViewForDetails()
```

AST · строки 112–115

```
114 Возвращает SelectedDataStruct
```

<a id="sym-122157"></a>

## FChaosVDSolverDataSelectionHandle::operator ==

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 117 · function

```
bool FChaosVDSolverDataSelectionHandle::operator ==(const FChaosVDSolverDataSelectionHandle & Other) const
```

AST · строки 117–120

```
119 Возвращает DataSharedPtr.Get() == Other.DataSharedPtr.Get()
```

<a id="sym-122158"></a>

## FChaosVDSolverDataSelectionHandle::operator !=

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 122 · function

```
bool FChaosVDSolverDataSelectionHandle::operator !=(const FChaosVDSolverDataSelectionHandle & Other) const
```

AST · строки 122–125

```
124 Возвращает DataSharedPtr.Get() != Other.DataSharedPtr.Get()
```

<a id="sym-122159"></a>

## FChaosVDSolverDataSelectionHandle::IsA_Internal

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 130 · prototype

```
bool FChaosVDSolverDataSelectionHandle::IsA_Internal(const TSharedPtr<FStructOnScope> & InStructOnScope) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122166)

<a id="sym-122160"></a>

## FChaosVDSolverDataSelectionHandle::SetHandleData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 143 · function

```
void FChaosVDSolverDataSelectionHandle::SetHandleData(const TSharedPtr<DataStructType> & Data)
```

AST · строки 143–155

```
145 Если (Data)
147   Записывает в SelectedDataStruct значение MakeShared<FStructOnScope>(DataStructType::StaticStruct(), reinterpret_cast<uint8*>(Data.Get()))
148   Записывает в DataSharedPtr значение Data
150 Иначе
152   Вызывает SelectedDataStruct->Reset()
153   Записывает в DataSharedPtr значение nullptr
```

<a id="sym-122161"></a>

## FChaosVDSolverDataSelectionHandle::SetHandleContext

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 158 · function

```
void FChaosVDSolverDataSelectionHandle::SetHandleContext(ContextDataStructType && ContextData)
```

AST · строки 158–165

```
160 Записывает в SelectedDataContextSharedPtr значение MakeShared<ContextDataStructType>()
161 Объявляет — ContextDataStructType* ContextDataRawPtr = StaticCastSharedPtr<ContextDataStructType>(SelectedDataContextSharedPtr).Get();
162 Записывает в *ContextDataRawPtr значение MoveTemp(ContextData)
164 Записывает в SelectedDataContext значение MakeShared<FStructOnScope>(ContextDataStructType::StaticStruct(), reinterpret_cast<uint8*>(ContextDataRawPtr))
```

<a id="sym-122162"></a>

## FChaosVDSolverDataSelectionHandle::IsA

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 168 · function

```
bool FChaosVDSolverDataSelectionHandle::IsA() const
```

AST · строки 168–171

```
170 Возвращает IsA_Internal<DataStructType>(SelectedDataStruct)
```

<a id="sym-122163"></a>

## FChaosVDSolverDataSelectionHandle::GetData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 174 · function

```
DataStructType * FChaosVDSolverDataSelectionHandle::GetData() const
```

AST · строки 174–182

```
176 Если (IsA_Internal<DataStructType>(SelectedDataStruct))
178   Возвращает reinterpret_cast<DataStructType*>(SelectedDataStruct->GetStructMemory())
181 Возвращает nullptr
```

<a id="sym-122164"></a>

## FChaosVDSolverDataSelectionHandle::GetDataAsShared

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 185 · function

```
TSharedPtr<DataStructType> FChaosVDSolverDataSelectionHandle::GetDataAsShared() const
```

AST · строки 185–192

```
187 Если (IsA_Internal<DataStructType>(SelectedDataStruct))
189   Возвращает StaticCastSharedPtr<DataStructType>(DataSharedPtr)
191 Возвращает nullptr
```

<a id="sym-122165"></a>

## FChaosVDSolverDataSelectionHandle::GetContextData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 195 · function

```
ContextDataStructType * FChaosVDSolverDataSelectionHandle::GetContextData() const
```

AST · строки 195–203

```
197 Если (IsA_Internal<ContextDataStructType>(SelectedDataContext))
199   Возвращает reinterpret_cast<ContextDataStructType*>(SelectedDataContext->GetStructMemory())
202 Возвращает nullptr
```

<a id="sym-122166"></a>

## FChaosVDSolverDataSelectionHandle::IsA_Internal

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 206 · function

```
bool FChaosVDSolverDataSelectionHandle::IsA_Internal(const TSharedPtr<FStructOnScope> & InStructOnScope) const
```

AST · строки 206–215

```
208 Если (InStructOnScope)
210   Объявляет — const UStruct* HandleStruct = InStructOnScope->GetStruct();
211   Возвращает HandleStruct && (DataStructType::StaticStruct() == HandleStruct || HandleStruct->IsChildOf(DataStructType::StaticStruct()))
214 Возвращает false
```

<a id="sym-122167"></a>

## FChaosVDSolverDataSelection::SelectData

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 228 · prototype

```
void FChaosVDSolverDataSelection::SelectData(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle)
```

[Разбор связанной реализации](symbols-0120.md#sym-119777)

Комментарий исходника

```
Selects the data in provided selection handle
@param InSelectionHandle Handle that references the data we want to select
```

<a id="sym-122168"></a>

## FChaosVDSolverDataSelection::MakeSelectionHandle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 232 · prototype

```
TSharedPtr<FChaosVDSolverDataSelectionHandle> FChaosVDSolverDataSelection::MakeSelectionHandle(const TSharedPtr<SolverDataType> & InSolverData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122173)

Комментарий исходника

```
Creates a selection handle for the provided data instance. The handle will be owned by this selection systems
```

<a id="sym-122169"></a>

## FChaosVDSolverDataSelection::GetDataSelectionChangedDelegate

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 235 · function

```
FChaosVDSolverDataSelectionChangedDelegate & FChaosVDSolverDataSelection::GetDataSelectionChangedDelegate()
```

Границы Ctags · строки 235–238

```
237 Возвращает SolverDataSelectionChangeDelegate
```

<a id="sym-122170"></a>

## FChaosVDSolverDataSelection::GetCurrentSelectionHandle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 241 · function

```
TSharedPtr<FChaosVDSolverDataSelectionHandle> FChaosVDSolverDataSelection::GetCurrentSelectionHandle()
```

AST · строки 241–244

```
243 Возвращает CurrentSelectedSolverDataHandle
```

<a id="sym-122171"></a>

## FChaosVDSolverDataSelection::IsDataSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 250 · prototype

```
bool FChaosVDSolverDataSelection::IsDataSelected(const TSharedPtr<SolverDataType> & InSolverData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122174)

Комментарий исходника

```
Returns true if the provided solver data instance is selected
@param InSolverData Solver data instance to evaluate
```

<a id="sym-122172"></a>

## FChaosVDSolverDataSelection::IsSelectionHandleSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 252 · prototype

```
bool FChaosVDSolverDataSelection::IsSelectionHandleSelected(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119778)

<a id="sym-122173"></a>

## FChaosVDSolverDataSelection::MakeSelectionHandle

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 260 · function

```
TSharedPtr<FChaosVDSolverDataSelectionHandle> FChaosVDSolverDataSelection::MakeSelectionHandle(const TSharedPtr<SolverDataType> & InSolverData)
```

AST · строки 260–269

```
262 Операция — static_assert(std::is_base_of_v<FChaosVDSolverDataSelectionHandle, HandleType>, "MakeSelectionHandle only supports handles derived from FChaosVDSolverDataSelectionHandle");
264 Объявляет — TSharedPtr<HandleType> NewSelectionHandle = MakeShared<HandleType>();
265 Вызывает NewSelectionHandle->SetHandleData(StaticCastSharedPtr<SolverDataType>(InSolverData))
266 Вызывает NewSelectionHandle->SetOwner(AsShared())
268 Возвращает StaticCastSharedPtr<HandleType>(NewSelectionHandle)
```

<a id="sym-122174"></a>

## FChaosVDSolverDataSelection::IsDataSelected

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDSolverDataSelection.h, строка 272 · function

```
bool FChaosVDSolverDataSelection::IsDataSelected(const TSharedPtr<SolverDataType> & InSolverData)
```

AST · строки 272–276

```
274 Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> SelectionHandle = MakeSelectionHandle(InSolverData);
275 Возвращает SelectionHandle->IsSelected()
```

<a id="sym-122175"></a>

## FChaosVDStyle::Initialize

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDStyle.h, строка 15 · prototype

```
void FChaosVDStyle::Initialize()
```

[Разбор связанной реализации](symbols-0120.md#sym-119784)

<a id="sym-122176"></a>

## FChaosVDStyle::Shutdown

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDStyle.h, строка 17 · prototype

```
void FChaosVDStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0120.md#sym-119785)

<a id="sym-122177"></a>

## FChaosVDStyle::ReloadTextures

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDStyle.h, строка 19 · prototype

```
void FChaosVDStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0120.md#sym-119788)

<a id="sym-122178"></a>

## FChaosVDStyle::Get

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDStyle.h, строка 21 · prototype

```
const ISlateStyle & FChaosVDStyle::Get()
```

[Разбор связанной реализации](symbols-0120.md#sym-119789)

<a id="sym-122179"></a>

## FChaosVDStyle::GetStyleSetName

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDStyle.h, строка 23 · prototype

```
FName FChaosVDStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0120.md#sym-119786)

<a id="sym-122180"></a>

## FChaosVDStyle::Create

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDStyle.h, строка 27 · prototype

```
TSharedRef<FSlateStyleSet> FChaosVDStyle::Create()
```

[Разбор связанной реализации](symbols-0120.md#sym-119787)

<a id="sym-122181"></a>

## FChaosVDTabSpawnerBase::~FChaosVDTabSpawnerBase

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 24 · prototype

```
FChaosVDTabSpawnerBase::~FChaosVDTabSpawnerBase()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-122182"></a>

## FChaosVDTabSpawnerBase::FChaosVDTabSpawnerBase

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 26 · prototype

```
FChaosVDTabSpawnerBase::FChaosVDTabSpawnerBase(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

[Разбор связанной реализации](symbols-0120.md#sym-119790)

<a id="sym-122183"></a>

## FChaosVDTabSpawnerBase::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 32 · prototype

```
TSharedRef<SDockTab> FChaosVDTabSpawnerBase::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-122184"></a>

## FChaosVDTabSpawnerBase::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 38 · prototype

```
void FChaosVDTabSpawnerBase::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0120.md#sym-119791)

Комментарий исходника

```
Handles a tab being spawned by this spawner being closed
@param InTabClosed RefPtr to the tab that was closed
```

<a id="sym-122185"></a>

## FChaosVDTabSpawnerBase::HandleTabSpawned

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 44 · prototype

```
void FChaosVDTabSpawnerBase::HandleTabSpawned(TSharedRef<SDockTab> InTabSpawned)
```

[Разбор связанной реализации](symbols-0120.md#sym-119792)

Комментарий исходника

```
Handles a tab being spawned by this spawner being closed
@param InTabClosed RefPtr to the tab that was closed
```

<a id="sym-122186"></a>

## FChaosVDTabSpawnerBase::OnTabSpawned

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 47 · function

```
FChaosVDTabSpawned & FChaosVDTabSpawnerBase::OnTabSpawned()
```

Границы Ctags · строки 47–50

```
49 Возвращает TabSpawnedDelegate
```

<a id="sym-122187"></a>

## FChaosVDTabSpawnerBase::OnTabDestroyed

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 53 · function

```
FChaosVDTabDestroyed & FChaosVDTabSpawnerBase::OnTabDestroyed()
```

Границы Ctags · строки 53–56

```
55 Возвращает TabDestroyedDelegate
```

<a id="sym-122188"></a>

## FChaosVDTabSpawnerBase::GetTabID

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 61 · function

```
FName FChaosVDTabSpawnerBase::GetTabID() const
```

AST · строки 61–64

```
63 Возвращает TabID
```

<a id="sym-122189"></a>

## FChaosVDTabSpawnerBase::GenerateErrorWidget

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 71 · prototype

```
TSharedRef<SWidget> FChaosVDTabSpawnerBase::GenerateErrorWidget()
```

[Разбор связанной реализации](symbols-0120.md#sym-119793)

Комментарий исходника

```
Generates a generic error widget to indicate that this tab was created, but something went wrong
```

<a id="sym-122190"></a>

## FChaosVDTabSpawnerBase::GetChaosVDWorld

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 79 · prototype

```
UWorld * FChaosVDTabSpawnerBase::GetChaosVDWorld() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119794)

<a id="sym-122191"></a>

## FChaosVDTabSpawnerBase::GetChaosVDScene

Plugins/ChaosVD/Source/ChaosVD/Public/ChaosVDTabSpawnerBase.h, строка 81 · prototype

```
TWeakPtr<FChaosVDScene> FChaosVDTabSpawnerBase::GetChaosVDScene() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119795)

<a id="sym-122192"></a>

## UChaosVDParticleDataComponent::UChaosVDParticleDataComponent

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 33 · prototype

```
UChaosVDParticleDataComponent::UChaosVDParticleDataComponent()
```

[Разбор связанной реализации](symbols-0120.md#sym-119939)

<a id="sym-122193"></a>

## UChaosVDParticleDataComponent::SetScene

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 42 · prototype

```
void UChaosVDParticleDataComponent::SetScene(const TWeakPtr<FChaosVDScene> & InSceneWeakPtr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119940)

<a id="sym-122194"></a>

## UChaosVDParticleDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 43 · prototype

```
void UChaosVDParticleDataComponent::ClearData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119941)

<a id="sym-122195"></a>

## UChaosVDParticleDataComponent::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 45 · prototype

```
void UChaosVDParticleDataComponent::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119952)

<a id="sym-122196"></a>

## UChaosVDParticleDataComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 46 · prototype

```
void UChaosVDParticleDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119955)

<a id="sym-122197"></a>

## UChaosVDParticleDataComponent::VisitSelectedParticleData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 49 · prototype

```
void UChaosVDParticleDataComponent::VisitSelectedParticleData(TCallback VisitCallback) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122222)

<a id="sym-122198"></a>

## UChaosVDParticleDataComponent::VisitAllParticleInstances

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 52 · prototype

```
void UChaosVDParticleDataComponent::VisitAllParticleInstances(TCallback VisitCallback) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122223)

<a id="sym-122199"></a>

## UChaosVDParticleDataComponent::VisitAllParticleData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 55 · prototype

```
void UChaosVDParticleDataComponent::VisitAllParticleData(TCallback VisitCallback) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122224)

<a id="sym-122200"></a>

## UChaosVDParticleDataComponent::SetVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 57 · prototype

```
void UChaosVDParticleDataComponent::SetVisibility(bool bNewIsVisible)
```

[Разбор связанной реализации](symbols-0120.md#sym-119959)

<a id="sym-122201"></a>

## UChaosVDParticleDataComponent::GetParticleInstanceByID

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 59 · prototype

```
TSharedPtr<FChaosVDSceneParticle> UChaosVDParticleDataComponent::GetParticleInstanceByID(int32 ParticleID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119960)

<a id="sym-122202"></a>

## UChaosVDParticleDataComponent::GetParticleInstanceByID_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 60 · prototype

```
TSharedPtr<FChaosVDSceneParticle> UChaosVDParticleDataComponent::GetParticleInstanceByID_AssumesLocked(int32 ParticleID) const
```

[Разбор связанной реализации](symbols-0120.md#sym-119961)

<a id="sym-122203"></a>

## UChaosVDParticleDataComponent::GetParticleContainerByType

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 62 · prototype

```
TSharedPtr<FChaosVDBaseSceneObject> UChaosVDParticleDataComponent::GetParticleContainerByType(EChaosVDParticleType ParticleType)
```

[Разбор связанной реализации](symbols-0120.md#sym-119964)

<a id="sym-122204"></a>

## UChaosVDParticleDataComponent::GetParticleContainerByType_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 63 · prototype

```
TSharedPtr<FChaosVDBaseSceneObject> UChaosVDParticleDataComponent::GetParticleContainerByType_AssumesLocked(EChaosVDParticleType ParticleType)
```

[Разбор связанной реализации](symbols-0120.md#sym-119965)

<a id="sym-122205"></a>

## UChaosVDParticleDataComponent::GetParticleSceneContainersByType

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 65 · function

```
const TSortedMap<EChaosVDParticleType,TSharedPtr<FChaosVDBaseSceneObject>> & UChaosVDParticleDataComponent::GetParticleSceneContainersByType()
```

Границы Ctags · строки 65–68

```
67 Возвращает ParticleSceneContainersByType
```

<a id="sym-122206"></a>

## UChaosVDParticleDataComponent::GetSelectedParticle

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 70 · prototype

```
FChaosVDSceneParticle * UChaosVDParticleDataComponent::GetSelectedParticle() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119942)

<a id="sym-122207"></a>

## UChaosVDParticleDataComponent::HandleWorldStreamingLocationUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 72 · prototype

```
void UChaosVDParticleDataComponent::HandleWorldStreamingLocationUpdated(const FVector & InLocation)
```

[Разбор связанной реализации](symbols-0120.md#sym-119943)

<a id="sym-122208"></a>

## UChaosVDParticleDataComponent::GetStreamableSceneObjects

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 75 · function

```
TConstArrayView<TSharedRef<FChaosVDBaseSceneObject>> UChaosVDParticleDataComponent::GetStreamableSceneObjects() const
```

AST · строки 75–78

```
77 Возвращает SolverParticlesArray
```

<a id="sym-122209"></a>

## UChaosVDParticleDataComponent::GetObjectsLock

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 80 · function

```
FRWLock & UChaosVDParticleDataComponent::GetObjectsLock() const
```

Границы Ctags · строки 80–83

```
82 Возвращает ParticleSceneObjectsLock
```

<a id="sym-122210"></a>

## UChaosVDParticleDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 86 · prototype

```
void UChaosVDParticleDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119944)

<a id="sym-122211"></a>

## UChaosVDParticleDataComponent::GetMaxElementCountForBatchTEDSUpdate_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 90 · prototype

```
int32 UChaosVDParticleDataComponent::GetMaxElementCountForBatchTEDSUpdate_AssumesLocked() const
```

[Разбор связанной реализации](symbols-0120.md#sym-119945)

<a id="sym-122212"></a>

## UChaosVDParticleDataComponent::BatchTEDSSyncFromWorldTag

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 92 · prototype

```
void UChaosVDParticleDataComponent::BatchTEDSSyncFromWorldTag(FTedsHandlesForBatchArray & ParticlesPendingTEDSTagSync,const UE::Editor::DataStorage::ICompatibilityProvider * CompatibilityStorage,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

[Разбор связанной реализации](symbols-0120.md#sym-119949)

<a id="sym-122213"></a>

## UChaosVDParticleDataComponent::BatchTEDSCombinedSyncFromWorldAndActiveTag

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 96 · prototype

```
void UChaosVDParticleDataComponent::BatchTEDSCombinedSyncFromWorldAndActiveTag(FTedsHandlesForBatchArray & ParticlesPendingCombinedTEDSTagSync,const UE::Editor::DataStorage::ICompatibilityProvider * CompatibilityStorage,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

[Разбор связанной реализации](symbols-0120.md#sym-119950)

<a id="sym-122214"></a>

## UChaosVDParticleDataComponent::BatchTEDSAddRemoveTags

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 100 · prototype

```
void UChaosVDParticleDataComponent::BatchTEDSAddRemoveTags(UE::Editor::DataStorage::ICoreProvider * EditorDataStorage,FTedsHandlesForBatchArray & ParticlesPendingTEDSTagSync,TConstArrayView<const UScriptStruct * > ColumnsToAdd,TConstArrayView<const UScriptStruct * > ColumnsToRemove)
```

[Разбор связанной реализации](symbols-0120.md#sym-119951)

<a id="sym-122215"></a>

## UChaosVDParticleDataComponent::ProcessRemovedParticles_AssumessLocked

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 103 · prototype

```
void UChaosVDParticleDataComponent::ProcessRemovedParticles_AssumessLocked(const TSharedRef<FChaosVDScene> & SceneRef,const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData,const TSet<int32> & ParticlesUpdatedIDsForKeyFrameDiff,FTedsHandlesForBatchArray & OutRemovedTedsHandles)
```

[Разбор связанной реализации](symbols-0120.md#sym-119946)

<a id="sym-122216"></a>

## UChaosVDParticleDataComponent::BatchApplySolverVisibilityToParticle

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 106 · prototype

```
void UChaosVDParticleDataComponent::BatchApplySolverVisibilityToParticle(bool bNewIsVisible)
```

[Разбор связанной реализации](symbols-0120.md#sym-119958)

<a id="sym-122217"></a>

## UChaosVDParticleDataComponent::HandleVisibilitySettingsUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 108 · prototype

```
void UChaosVDParticleDataComponent::HandleVisibilitySettingsUpdated(UObject * SettingsObject)
```

[Разбор связанной реализации](symbols-0120.md#sym-119962)

<a id="sym-122218"></a>

## UChaosVDParticleDataComponent::HandleColorsSettingsUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 109 · prototype

```
void UChaosVDParticleDataComponent::HandleColorsSettingsUpdated(UObject * SettingsObject)
```

[Разбор связанной реализации](symbols-0120.md#sym-119963)

<a id="sym-122219"></a>

## UChaosVDParticleDataComponent::IsServerData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 111 · prototype

```
bool UChaosVDParticleDataComponent::IsServerData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119956)

<a id="sym-122220"></a>

## UChaosVDParticleDataComponent::GetSolverName

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 112 · prototype

```
const FString & UChaosVDParticleDataComponent::GetSolverName()
```

[Разбор связанной реализации](symbols-0120.md#sym-119957)

<a id="sym-122221"></a>

## UChaosVDParticleDataComponent::CreateSceneParticle_AssumesLocked

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 115 · prototype

```
TSharedRef<FChaosVDSceneParticle> UChaosVDParticleDataComponent::CreateSceneParticle_AssumesLocked(const TSharedRef<FChaosVDParticleDataWrapper> & InParticleData,const FChaosVDSolverFrameData & InFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119954)

Комментарий исходника

```
Creates an ChaosVDParticle actor for the Provided recorded Particle Data
```

<a id="sym-122222"></a>

## UChaosVDParticleDataComponent::VisitSelectedParticleData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 131 · function

```
void UChaosVDParticleDataComponent::VisitSelectedParticleData(TCallback VisitCallback) const
```

AST · строки 131–165

```
133 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
134 Если (!ScenePtr)
136   Завершает вызов без значения
138 Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
140 Объявляет — TArray<FTypedElementHandle, TInlineAllocator<8>> SelectedParticlesHandles;
141 Вызывает ScenePtr->GetElementSelectionSet()->GetSelectedElementHandles(SelectedParticlesHandles, UChaosVDSelectionInterface::StaticClass())
143 Перебор — for (const FTypedElementHandle& SelectedParticleHandle : SelectedParticlesHandles)
145   Если (FChaosVDSceneParticle* ParticleInstance = GetStructDataFromTypedElementHandle<FChaosVDSceneParticle>(SelectedParticleHandle))
147     Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleDataViewer = ParticleInstance ? ParticleInstance->GetParticleData() : nullptr;
149     Если (!ensure(ParticleDataViewer))
151       Переходит к следующей итерации — continue;
154     Если (ParticleDataViewer->SolverID != SolverID)
156       Переходит к следующей итерации — continue;
159     Если (!VisitCallback(ParticleDataViewer))
161       Завершает вызов без значения
```

<a id="sym-122223"></a>

## UChaosVDParticleDataComponent::VisitAllParticleInstances

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 168 · function

```
void UChaosVDParticleDataComponent::VisitAllParticleInstances(TCallback VisitCallback) const
```

AST · строки 168–179

```
170 Объявляет — FReadScopeLock ReadLock(ParticleSceneObjectsLock);
172 Перебор — for (const TPair<int32, TSharedRef<FChaosVDSceneParticle>>& ParticleWithIDPair : SolverParticlesByID)
174   Если (!VisitCallback(ParticleWithIDPair.Value))
176     Завершает вызов без значения
```

<a id="sym-122224"></a>

## UChaosVDParticleDataComponent::VisitAllParticleData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleDataComponent.h, строка 182 · function

```
void UChaosVDParticleDataComponent::VisitAllParticleData(TCallback VisitCallback) const
```

AST · строки 182–199

```
184 Объявляет — FReadScopeLock ReadLock(ParticleSceneObjectsLock);
186 Перебор — for (const TPair<int32, TSharedRef<FChaosVDSceneParticle>>& ParticleWithIDPair : SolverParticlesByID)
188   Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleDataViewer = ParticleWithIDPair.Value->GetParticleData();
189   Если (!ensure(ParticleDataViewer))
191     Переходит к следующей итерации — continue;
194   Если (!VisitCallback(ParticleDataViewer))
196     Завершает вызов без значения
```

<a id="sym-122225"></a>

## UChaosVDParticleExtraDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleExtraDataComponent.h, строка 41 · prototype

```
void UChaosVDParticleExtraDataComponent::ClearData()
```

[Разбор связанной реализации](symbols-0120.md#sym-119966)

<a id="sym-122226"></a>

## UChaosVDParticleExtraDataComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleExtraDataComponent.h, строка 42 · prototype

```
void UChaosVDParticleExtraDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

[Разбор связанной реализации](symbols-0120.md#sym-119967)

<a id="sym-122227"></a>

## UChaosVDParticleExtraDataComponent::SetScene

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleExtraDataComponent.h, строка 43 · prototype

```
void UChaosVDParticleExtraDataComponent::SetScene(const TWeakPtr<FChaosVDScene> & InSceneWeakPtr)
```

[Разбор связанной реализации](symbols-0120.md#sym-119968)

<a id="sym-122228"></a>

## UChaosVDParticleExtraDataComponent::HandleParticleDetailsExtraData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleExtraDataComponent.h, строка 47 · prototype

```
void UChaosVDParticleExtraDataComponent::HandleParticleDetailsExtraData(int32 InSolverID,int32 InParticleID,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0120.md#sym-119970)

<a id="sym-122229"></a>

## UChaosVDParticleExtraDataComponent::HandleParticleDetailsRefresh

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleExtraDataComponent.h, строка 48 · prototype

```
void UChaosVDParticleExtraDataComponent::HandleParticleDetailsRefresh(int32 InSolverID,int32 InParticleID,bool & bOutNeedsFullRebuild)
```

[Разбор связанной реализации](symbols-0120.md#sym-119972)

<a id="sym-122230"></a>

## UChaosVDParticleExtraDataComponent::UnbindFromScene

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDParticleExtraDataComponent.h, строка 49 · prototype

```
void UChaosVDParticleExtraDataComponent::UnbindFromScene(const TSharedPtr<FChaosVDScene> & Scene)
```

[Разбор связанной реализации](symbols-0120.md#sym-119969)

<a id="sym-122231"></a>

## UChaosVDSolverDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 21 · prototype

```
void UChaosVDSolverDataComponent::ClearData()
```

Явное объявление · строки 21–21

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-122232"></a>

## UChaosVDSolverDataComponent::SetScene

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 22 · prototype

```
void UChaosVDSolverDataComponent::SetScene(const TWeakPtr<FChaosVDScene> & InSceneWeakPtr)
```

[Разбор связанной реализации](symbols-0121.md#sym-120014)

<a id="sym-122233"></a>

## UChaosVDSolverDataComponent::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 24 · function

```
void UChaosVDSolverDataComponent::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-122234"></a>

## UChaosVDSolverDataComponent::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 25 · function

```
void UChaosVDSolverDataComponent::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-122235"></a>

## UChaosVDSolverDataComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 26 · function

```
void UChaosVDSolverDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-122236"></a>

## UChaosVDSolverDataComponent::IsVisible

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 28 · function

```
bool UChaosVDSolverDataComponent::IsVisible() const
```

AST · строки 28–31

```
30 Возвращает bIsVisible
```

<a id="sym-122237"></a>

## UChaosVDSolverDataComponent::SetVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 33 · prototype

```
void UChaosVDSolverDataComponent::SetVisibility(bool bNewIsVisible)
```

[Разбор связанной реализации](symbols-0121.md#sym-120015)

<a id="sym-122238"></a>

## UChaosVDSolverDataComponent::HandleWorldStreamingLocationUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 35 · function

```
void UChaosVDSolverDataComponent::HandleWorldStreamingLocationUpdated(const FVector & InLocation)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-122239"></a>

## UChaosVDSolverDataComponent::SetSolverID

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 37 · function

```
void UChaosVDSolverDataComponent::SetSolverID(int32 InSolverID)
```

Выполняет присваивание SolverID из InSolverID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в SolverID значение InSolverID
```

<a id="sym-122240"></a>

## UChaosVDSolverDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Public/Components/ChaosVDSolverDataComponent.h, строка 48 · function

```
void UChaosVDSolverDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-122241"></a>

## FChaosVDExtension::FChaosVDExtension

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 26 · prototype

```
FChaosVDExtension::FChaosVDExtension()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-122242"></a>

## FChaosVDExtension::~FChaosVDExtension

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 28 · prototype

```
FChaosVDExtension::~FChaosVDExtension()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-122243"></a>

## FChaosVDExtension::GetExtensionType

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 31 · function

```
FName FChaosVDExtension::GetExtensionType() const
```

AST · строки 31–34

```
33 Возвращает ExtensionName
```

<a id="sym-122244"></a>

## FChaosVDExtension::RegisterDataProcessorsInstancesForProvider

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 37 · function

```
void FChaosVDExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-122245"></a>

## FChaosVDExtension::GetSolverDataComponentsClasses

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 40 · function

```
TConstArrayView<TSubclassOf<UActorComponent>> FChaosVDExtension::GetSolverDataComponentsClasses()
```

AST · строки 40–43

```
42 Возвращает TConstArrayView<TSubclassOf<UActorComponent>>()
```

<a id="sym-122246"></a>

## FChaosVDExtension::RegisterComponentVisualizers

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 46 · function

```
void FChaosVDExtension::RegisterComponentVisualizers(const TSharedRef<SChaosVDMainTab> & InCVDToolKit)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-122247"></a>

## FChaosVDExtension::RegisterCustomTabSpawners

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 49 · function

```
void FChaosVDExtension::RegisterCustomTabSpawners(const TSharedRef<SChaosVDMainTab> & InParentTabWidget)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-122248"></a>

## FChaosVDExtension::PostMainTabInitialization

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 52 · function

```
void FChaosVDExtension::PostMainTabInitialization(const TSharedRef<SChaosVDMainTab> & InParentTabWidget)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-122249"></a>

## FChaosVDExtension::SetCustomPropertyLayouts

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 55 · function

```
void FChaosVDExtension::SetCustomPropertyLayouts(IDetailsView * DetailsView,TSharedRef<SChaosVDMainTab> InCVDToolKit)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-122250"></a>

## FChaosVDExtension::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 58 · function

```
void FChaosVDExtension::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InController)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-122251"></a>

## FChaosVDExtension::HandleControllerTrackFrameUpdated

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 61 · function

```
void FChaosVDExtension::HandleControllerTrackFrameUpdated(TWeakPtr<FChaosVDPlaybackController> InController,TWeakPtr<const FChaosVDTrackInfo> UpdatedTrackInfo,FGuid InstigatorGuid)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-122252"></a>

## FChaosVDExtension::HandleRecordingFirstFrameLoaded

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtension.h, строка 64 · function

```
void FChaosVDExtension::HandleRecordingFirstFrameLoaded(TWeakPtr<FChaosVDPlaybackController> InController)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-122253"></a>

## FChaosVDExtensionsManager::FChaosVDExtensionsManager

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 12 · prototype

```
FChaosVDExtensionsManager::FChaosVDExtensionsManager()
```

[Разбор связанной реализации](symbols-0121.md#sym-120208)

<a id="sym-122254"></a>

## FChaosVDExtensionsManager::~FChaosVDExtensionsManager

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 13 · prototype

```
FChaosVDExtensionsManager::~FChaosVDExtensionsManager()
```

[Разбор связанной реализации](symbols-0121.md#sym-120209)

<a id="sym-122255"></a>

## FChaosVDExtensionsManager::EnumerateExtensions

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 19 · prototype

```
void FChaosVDExtensionsManager::EnumerateExtensions(const VisitorType & ExtensionVisitor)
```

[Разбор связанной реализации](symbols-0123.md#sym-122263)

Комментарий исходника

```
Iterates through all registered extensions, and calls the provided callback with them
@param ExtensionVisitor Callback to call for each extension
```

<a id="sym-122256"></a>

## FChaosVDExtensionsManager::Get

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 22 · prototype

```
FChaosVDExtensionsManager & FChaosVDExtensionsManager::Get()
```

[Разбор связанной реализации](symbols-0121.md#sym-120210)

Комментарий исходника

```
Returns an instance to CVD's extensions manager
```

<a id="sym-122257"></a>

## FChaosVDExtensionsManager::TearDown

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 25 · prototype

```
void FChaosVDExtensionsManager::TearDown()
```

[Разбор связанной реализации](symbols-0121.md#sym-120211)

Комментарий исходника

```
De-initializes CVD extenisons manager
```

<a id="sym-122258"></a>

## FChaosVDExtensionsManager::RegisterExtension

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 30 · prototype

```
void FChaosVDExtensionsManager::RegisterExtension(const TSharedRef<FChaosVDExtension> & InExtension)
```

[Разбор связанной реализации](symbols-0121.md#sym-120212)

Комментарий исходника

```
Registers a CVD extension instance
@param InExtension Instances of the extension to register
```

<a id="sym-122259"></a>

## FChaosVDExtensionsManager::UnRegisterExtension

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 35 · prototype

```
void FChaosVDExtensionsManager::UnRegisterExtension(const TSharedRef<FChaosVDExtension> & InExtension)
```

[Разбор связанной реализации](symbols-0121.md#sym-120213)

Комментарий исходника

```
Unregisters a CVD extension instance. Usually called during editor shutdown
@param InExtension Instances of the extension to unregister
```

<a id="sym-122260"></a>

## FChaosVDExtensionsManager::DECLARE_EVENT_OneParam

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 37 · prototype

```
FChaosVDExtensionsManager::DECLARE_EVENT_OneParam(FChaosVDExtensionsManager,FOnExtensionChanged,const TSharedRef<FChaosVDExtension> &)
```

Явное объявление · строки 37–37

```
Объявляет событие. Аргументы объявления — (FChaosVDExtensionsManager,FOnExtensionChanged,const TSharedRef<FChaosVDExtension> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-122261"></a>

## FChaosVDExtensionsManager::OnExtensionRegistered

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 40 · function

```
FOnExtensionChanged & FChaosVDExtensionsManager::OnExtensionRegistered()
```

Границы Ctags · строки 40–43

```
42 Возвращает ExtensionRegisteredEvent
```

<a id="sym-122262"></a>

## FChaosVDExtensionsManager::OnExtensionUnRegistered

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 46 · function

```
FOnExtensionChanged & FChaosVDExtensionsManager::OnExtensionUnRegistered()
```

Границы Ctags · строки 46–49

```
48 Возвращает ExtensionUnRegisteredEvent
```

<a id="sym-122263"></a>

## FChaosVDExtensionsManager::EnumerateExtensions

Plugins/ChaosVD/Source/ChaosVD/Public/ExtensionsSystem/ChaosVDExtensionsManager.h, строка 60 · function

```
void FChaosVDExtensionsManager::EnumerateExtensions(const VisitorType & ExtensionVisitor)
```

AST · строки 60–69

```
62 Перебор — for (const TPair<FName, TSharedRef<FChaosVDExtension>>& ExtensionWithName : AvailableExtensions)
64   Если (!ExtensionVisitor(ExtensionWithName.Value))
66     Завершает вызов без значения
```

<a id="sym-122264"></a>

## IChaosVDSelectableObject::HandleSelected

Plugins/ChaosVD/Source/ChaosVD/Public/Interfaces/ChaosVDSelectableObject.h, строка 22 · prototype

```
void IChaosVDSelectableObject::HandleSelected()
```

Явное объявление · строки 22–22

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-122265"></a>

## IChaosVDSelectableObject::HandleDeSelected

Plugins/ChaosVD/Source/ChaosVD/Public/Interfaces/ChaosVDSelectableObject.h, строка 23 · prototype

```
void IChaosVDSelectableObject::HandleDeSelected()
```

Явное объявление · строки 23–23

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-122266"></a>

## UChaosVDSettingsObjectBase::UChaosVDSettingsObjectBase

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDCoreSettings.h, строка 31 · prototype

```
UChaosVDSettingsObjectBase::UChaosVDSettingsObjectBase()
```

[Разбор связанной реализации](symbols-0121.md#sym-120244)

<a id="sym-122267"></a>

## UChaosVDSettingsObjectBase::PostEditChangeProperty

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDCoreSettings.h, строка 38 · prototype

```
void UChaosVDSettingsObjectBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0121.md#sym-120245)

<a id="sym-122268"></a>

## UChaosVDSettingsObjectBase::OnSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDCoreSettings.h, строка 40 · function

```
FChaosVDSettingChanged & UChaosVDSettingsObjectBase::OnSettingsChanged()
```

Границы Ctags · строки 40–40

```
40 Возвращает SettingsChangedDelegate
```

<a id="sym-122269"></a>

## UChaosVDSettingsObjectBase::PostEditUndo

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDCoreSettings.h, строка 42 · prototype

```
void UChaosVDSettingsObjectBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0121.md#sym-120246)

<a id="sym-122270"></a>

## UChaosVDSettingsObjectBase::OverridePerObjectConfigSection

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDCoreSettings.h, строка 44 · prototype

```
void UChaosVDSettingsObjectBase::OverridePerObjectConfigSection(FString & SectionName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120247)

<a id="sym-122271"></a>

## UChaosVDSettingsObjectBase::GetConfigSectionName

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDCoreSettings.h, строка 46 · function

```
FStringView UChaosVDSettingsObjectBase::GetConfigSectionName()
```

AST · строки 46–49

```
48 Возвращает OverrideConfigSectionName
```

<a id="sym-122272"></a>

## UChaosVDSettingsObjectBase::BroadcastSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDCoreSettings.h, строка 52 · prototype

```
void UChaosVDSettingsObjectBase::BroadcastSettingsChanged()
```

[Разбор связанной реализации](symbols-0121.md#sym-120248)

<a id="sym-122273"></a>

## UChaosVDVisualizationSettingsObjectBase::BroadcastSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDCoreSettings.h, строка 72 · prototype

```
void UChaosVDVisualizationSettingsObjectBase::BroadcastSettingsChanged()
```

[Разбор связанной реализации](symbols-0121.md#sym-120249)

<a id="sym-122274"></a>

## UChaosVDVisualizationSettingsObjectBase::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDCoreSettings.h, строка 76 · prototype

```
bool UChaosVDVisualizationSettingsObjectBase::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0121.md#sym-120251)

Комментарий исходника

```
Returns true if a visualization flag option of this setting option should be enabled in the UI
```

<a id="sym-122275"></a>

## UChaosVDGeneralSettings::GetTransportModeForTargetType

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDGeneralSettings.h, строка 52 · prototype

```
UE::TraceBasedDebuggers::ETraceTransportMode UChaosVDGeneralSettings::GetTransportModeForTargetType(EBuildTargetType TargetType) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120252)

Комментарий исходника

```
Returns the configured transport mode for the provided target type
@param TargetType Build target type to evaluate
```

<a id="sym-122276"></a>

## UChaosVDGeneralSettings::SetTransportModeForTargetType

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDGeneralSettings.h, строка 58 · prototype

```
void UChaosVDGeneralSettings::SetTransportModeForTargetType(EBuildTargetType TargetType,UE::TraceBasedDebuggers::ETraceTransportMode NewTransportMode)
```

[Разбор связанной реализации](symbols-0121.md#sym-120253)

Комментарий исходника

```
Sets a specific transport mode for the provided target type
@param TargetType Build target type to evaluate
@param NewTransportMode New transport mode to use for the provided target
```

<a id="sym-122277"></a>

## UChaosVDGeneralSettings::GetTransportModeForTarget

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDGeneralSettings.h, строка 62 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EChaosVDTransportMode UChaosVDGeneralSettings::GetTransportModeForTarget(EBuildTargetType TargetType) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120254)

<a id="sym-122278"></a>

## UChaosVDGeneralSettings::SetTransportModeForTarget

Plugins/ChaosVD/Source/ChaosVD/Public/Settings/ChaosVDGeneralSettings.h, строка 65 · prototype

```
void UChaosVDGeneralSettings::SetTransportModeForTarget(EBuildTargetType TargetType,EChaosVDTransportMode NewTransportMode)
```

[Разбор связанной реализации](symbols-0121.md#sym-120255)

<a id="sym-122279"></a>

## UChaosVDTedsTypedElementBridgeInterface::GetRowHandle

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDSelectionInterface.h, строка 24 · prototype

```
FTedsRowHandle UChaosVDTedsTypedElementBridgeInterface::GetRowHandle(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120338)

<a id="sym-122280"></a>

## Chaos::VD::TypedElementDataUtil::FStructTypedElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 20 · prototype

```
Chaos::VD::TypedElementDataUtil::FStructTypedElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI(FStructTypedElementData,UE_API)
```

[Одноимённые определения макроса](macros.md#macro-1926)

<a id="sym-122281"></a>

## Chaos::VD::TypedElementDataUtil::FStructTypedElementData::GetData

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 26 · prototype

```
StructDataType * Chaos::VD::TypedElementDataUtil::FStructTypedElementData::GetData() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122283)

<a id="sym-122282"></a>

## Chaos::VD::TypedElementDataUtil::FStructTypedElementData::GetDataAsStructScope

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 28 · prototype

```
UE_API TSharedPtr<FStructOnScope> Chaos::VD::TypedElementDataUtil::FStructTypedElementData::GetDataAsStructScope() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120340)

<a id="sym-122283"></a>

## Chaos::VD::TypedElementDataUtil::FStructTypedElementData::GetData

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 34 · function

```
StructDataType * Chaos::VD::TypedElementDataUtil::FStructTypedElementData::GetData() const
```

AST · строки 34–42

```
36 Если (TypeInfo && StructDataType::StaticStruct()->IsChildOf(TypeInfo))
38   Возвращает static_cast<StructDataType*>(RawData)
41 Возвращает nullptr
```

<a id="sym-122284"></a>

## Chaos::VD::TypedElementDataUtil::CreateTypedElementDataForStructData

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 45 · function

```
TTypedElementOwner<FStructTypedElementData> Chaos::VD::TypedElementDataUtil::CreateTypedElementDataForStructData(StructDataType * InElementData)
```

AST · строки 45–61

```
47 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
49 Объявляет — TTypedElementOwner<FStructTypedElementData> TypedElement;
50 Если (ensureMsgf(Registry, TEXT("Typed element was requested for '%s' before the registry was available! This usually means that NewObject was used instead of CreateDefaultSubobject during CDO construction."), *InElementData->GetDisplayName()))
52   Записывает в TypedElement значение Registry->CreateElement<FStructTypedElementData>(NAME_CVD_StructDataElement)
55 Если (TypedElement)
57   Записывает в TypedElement.GetDataChecked().TypeInfo значение StructDataType::StaticStruct()
58   Записывает в TypedElement.GetDataChecked().RawData значение InElementData
60 Возвращает TypedElement
```

<a id="sym-122285"></a>

## Chaos::VD::TypedElementDataUtil::AcquireTypedElementHandleForStruct

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 64 · function

```
FTypedElementHandle Chaos::VD::TypedElementDataUtil::AcquireTypedElementHandleForStruct(StructDataType * ElementInstance,const bool bAllowCreate)
```

AST · строки 64–84

```
66 Если (!ElementInstance)
68   Возвращает FTypedElementHandle()
71 Объявляет — TTypedElementOwnerScopedAccess<FStructTypedElementData> EditorElement = bAllowCreate ? GCVDTypedStructDataElementOwnerStore.FindOrRegisterElementOwner(ElementInstance, [ElementInstance]() { return CreateTypedElementDataForStructData(ElementInstance); }) : GCVDTypedStructDataElementOwnerStore.FindElementOwner(ElementInstance);
78 Если (EditorElement)
80   Возвращает EditorElement->AcquireHandle()
83 Возвращает FTypedElementHandle()
```

<a id="sym-122286"></a>

## Chaos::VD::TypedElementDataUtil::AcquireTypedElementHandleForStruct::__anond751651e0102

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 73 · function

```
Chaos::VD::TypedElementDataUtil::AcquireTypedElementHandleForStruct::__anond751651e0102()
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [ElementInstance]
74 Возвращает CreateTypedElementDataForStructData(ElementInstance)
```

<a id="sym-122287"></a>

## Chaos::VD::TypedElementDataUtil::DestroyTypedElementHandleForStruct

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 86 · prototype

```
void Chaos::VD::TypedElementDataUtil::DestroyTypedElementHandleForStruct(void * InElementData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120341)

<a id="sym-122288"></a>

## Chaos::VD::TypedElementDataUtil::GetStructDataFromTypedElementHandle

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 89 · function

```
StructDataType * Chaos::VD::TypedElementDataUtil::GetStructDataFromTypedElementHandle(const FTypedElementHandle & InHandle,const bool bSilent=true)
```

AST · строки 89–93

```
91 Объявляет — const FStructTypedElementData* StructElement = InHandle.GetData<FStructTypedElementData>(bSilent);
92 Возвращает StructElement ? StructElement->GetData<StructDataType>() : nullptr
```

<a id="sym-122289"></a>

## Chaos::VD::TypedElementDataUtil::GetStructOnScopeDataFromTypedElementHandle

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 95 · prototype

```
TSharedPtr<FStructOnScope> Chaos::VD::TypedElementDataUtil::GetStructOnScopeDataFromTypedElementHandle(const FTypedElementHandle & InHandle,const bool bSilent=false)
```

[Разбор связанной реализации](symbols-0121.md#sym-120342)

<a id="sym-122290"></a>

## Chaos::VD::TypedElementDataUtil::CleanUpTypedElementStore

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 97 · prototype

```
void Chaos::VD::TypedElementDataUtil::CleanUpTypedElementStore()
```

[Разбор связанной реализации](symbols-0121.md#sym-120343)

<a id="sym-122291"></a>

## GetTypedElementDebugId

Plugins/ChaosVD/Source/ChaosVD/Public/TEDS/ChaosVDStructTypedElementData.h, строка 101 · function

```
FString GetTypedElementDebugId(const Chaos::VD::TypedElementDataUtil::FStructTypedElementData & InElementData)
```

AST · строки 101–104

```
103 Возвращает FString::Printf(TEXT("[%s] - [%p]"), InElementData.TypeInfo ? *InElementData.TypeInfo->GetName() : TEXT("Invalid Struct info"), InElementData.RawData)
```

<a id="sym-122292"></a>

## Chaos::VD::FAsyncProgressNotification::FAsyncProgressNotification

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 25 · function

```
Chaos::VD::FAsyncProgressNotification::FAsyncProgressNotification(const FText &)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-122293"></a>

## Chaos::VD::FAsyncProgressNotification::EnterProgress

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 26 · function

```
void Chaos::VD::FAsyncProgressNotification::EnterProgress(int32 InCurrentProgress)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-122294"></a>

## Chaos::VD::IRemoteSessionDataStream::~IRemoteSessionDataStream

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 32 · prototype

```
Chaos::VD::IRemoteSessionDataStream::~IRemoteSessionDataStream()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-122295"></a>

## Chaos::VD::IRemoteSessionDataStream::GetOwningRemoteSessionID

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 33 · prototype

```
FGuid Chaos::VD::IRemoteSessionDataStream::GetOwningRemoteSessionID() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-122296"></a>

## Chaos::VD::IRemoteSessionDataStream::UpdateAndGetBytesReadSinceLastMeasurement

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 34 · prototype

```
uint64 Chaos::VD::IRemoteSessionDataStream::UpdateAndGetBytesReadSinceLastMeasurement()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-122297"></a>

## Chaos::VD::FSessionStreamStatsUpdater::FSessionStreamStatsUpdater

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 40 · function

```
Chaos::VD::FSessionStreamStatsUpdater::FSessionStreamStatsUpdater(IRemoteSessionDataStream * const DataStreamInstance)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-122298"></a>

## Chaos::VD::FDirectSocketStream::FDirectSocketStream

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 46 · prototype

```
Chaos::VD::FDirectSocketStream::FDirectSocketStream()
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-122299"></a>

## Chaos::VD::FDirectSocketStream::FDirectSocketStream

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 47 · function

```
Chaos::VD::FDirectSocketStream::FDirectSocketStream(FGuid)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-122300"></a>

## Chaos::VD::FDirectSocketStream::FDirectSocketStream

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 48 · function

```
Chaos::VD::FDirectSocketStream::FDirectSocketStream(FGuid,TUniquePtr<FArchiveFileWriterGeneric> && InFileWriter)
```

AST · строки 48–51

```
49 Инициализирует — : UE::Trace::FDirectSocketStream(MoveTemp(InFileWriter))
50 Пустое тело функции.
```

<a id="sym-122301"></a>

## Chaos::VD::FDirectSocketStream::Read

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 53 · function

```
int32 Chaos::VD::FDirectSocketStream::Read(void * Data,uint32 Size)
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-122302"></a>

## Chaos::VD::FDirectSocketStream::GetOwningRemoteSessionID

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 54 · function

```
FGuid Chaos::VD::FDirectSocketStream::GetOwningRemoteSessionID() const
```

AST · строки 54–54

```
54 Возвращает FGuid{}
```

<a id="sym-122303"></a>

## Chaos::VD::FDirectSocketStream::UpdateAndGetBytesReadSinceLastMeasurement

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 55 · function

```
uint64 Chaos::VD::FDirectSocketStream::UpdateAndGetBytesReadSinceLastMeasurement()
```

AST · строки 55–55

```
55 Возвращает 0
```

<a id="sym-122304"></a>

## Chaos::VD::FRelayDataStream::FRelayDataStream

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 61 · function

```
Chaos::VD::FRelayDataStream::FRelayDataStream(FGuid InRemoteSessionID)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-122305"></a>

## Chaos::VD::FRelayDataStream::FRelayDataStream

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 62 · function

```
Chaos::VD::FRelayDataStream::FRelayDataStream(FGuid InRemoteSessionID,TUniquePtr<FArchiveFileWriterGeneric> && InFileWriter)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-122306"></a>

## Chaos::VD::FRelayDataStream::EnqueueRelayedData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 64 · function

```
void Chaos::VD::FRelayDataStream::EnqueueRelayedData(const TConstArrayView<uint8> InTraceDataBuffer)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-122307"></a>

## Chaos::VD::FRelayDataStream::EnqueueRelayedData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 65 · function

```
void Chaos::VD::FRelayDataStream::EnqueueRelayedData(TArray<uint8> && InTraceDataBuffer)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-122308"></a>

## Chaos::VD::FRelayDataStream::GetOwningRemoteSessionID

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 67 · function

```
FGuid Chaos::VD::FRelayDataStream::GetOwningRemoteSessionID() const
```

AST · строки 67–67

```
67 Возвращает FGuid{}
```

<a id="sym-122309"></a>

## Chaos::VD::FRelayDataStream::UpdateAndGetBytesReadSinceLastMeasurement

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 68 · function

```
uint64 Chaos::VD::FRelayDataStream::UpdateAndGetBytesReadSinceLastMeasurement()
```

AST · строки 68–68

```
68 Возвращает 0
```

<a id="sym-122310"></a>

## FChaosVDTraceSessionDescriptor::IsValid

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 86 · function

```
bool FChaosVDTraceSessionDescriptor::IsValid() const
```

AST · строки 86–89

```
88 Возвращает !SessionName.IsEmpty()
```

<a id="sym-122311"></a>

## operator ==

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 91 · function

```
bool operator ==(const FChaosVDTraceSessionDescriptor & Lhs,const FChaosVDTraceSessionDescriptor & RHS)
```

AST · строки 91–95

```
93 Возвращает Lhs.SessionName == RHS.SessionName && Lhs.RemoteSessionID == RHS.RemoteSessionID
```

<a id="sym-122312"></a>

## operator !=

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 97 · function

```
bool operator !=(const FChaosVDTraceSessionDescriptor & Lhs,const FChaosVDTraceSessionDescriptor & RHS)
```

AST · строки 97–100

```
99 Возвращает !(Lhs == RHS)
```

<a id="sym-122313"></a>

## FChaosVDTraceManager::FChaosVDTraceManager

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 119 · prototype

```
FChaosVDTraceManager::FChaosVDTraceManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-122314"></a>

## FChaosVDTraceManager::~FChaosVDTraceManager

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 120 · prototype

```
FChaosVDTraceManager::~FChaosVDTraceManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-122315"></a>

## FChaosVDTraceManager::LoadTraceFile

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 125 · function

```
FString FChaosVDTraceManager::LoadTraceFile(const FString & InTraceFilename,const TSharedPtr<FChaosVDRecording> & ExistingRecordingPtr=nullptr)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FString()
```

<a id="sym-122316"></a>

## FChaosVDTraceManager::LoadTraceFile

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 130 · function

```
FString FChaosVDTraceManager::LoadTraceFile(TUniquePtr<IFileHandle> && InFileHandle,const FString & InTraceSessionName,const TSharedPtr<FChaosVDRecording> & ExistingRecordingPtr)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FString()
```

<a id="sym-122317"></a>

## FChaosVDTraceManager::ConnectToLiveSession

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 142 · function

```
FString FChaosVDTraceManager::ConnectToLiveSession(FStringView InSessionHost,uint32 SessionID,const TSharedPtr<FChaosVDRecording> & ExistingRecordingPtr=nullptr)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает FString()
```

<a id="sym-122318"></a>

## FChaosVDTraceManager::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 148 · function

```
FString FChaosVDTraceManager::ConnectToLiveSession_Direct(uint16 & OutSessionPort,const TSharedPtr<FChaosVDRecording> & ExistingRecordingPtr=nullptr)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FString()
```

<a id="sym-122319"></a>

## FChaosVDTraceManager::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 160 · function

```
FString FChaosVDTraceManager::ConnectToLiveSession_Direct(FGuid RemoteSessionID,uint16 & OutSessionPort,const TSharedPtr<FChaosVDRecording> & ExistingRecordingPtr=nullptr)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FString()
```

<a id="sym-122320"></a>

## FChaosVDTraceManager::ConnectToLiveSession_Relay

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 171 · function

```
FString FChaosVDTraceManager::ConnectToLiveSession_Relay(FGuid RemoteSessionID,const TSharedPtr<FChaosVDRecording> & ExistingRecordingPtr=nullptr)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FString()
```

<a id="sym-122321"></a>

## FChaosVDTraceManager::GetLocalTraceStoreDirPath

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 177 · function

```
FString FChaosVDTraceManager::GetLocalTraceStoreDirPath()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает FString()
```

<a id="sym-122322"></a>

## FChaosVDTraceManager::GetSession

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 183 · function

```
TSharedPtr<const TraceServices::IAnalysisSession> FChaosVDTraceManager::GetSession(const FString & InSessionName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 183–186

```
185 Возвращает nullptr
```

<a id="sym-122323"></a>

## FChaosVDTraceManager::CloseSession

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 189 · function

```
void FChaosVDTraceManager::CloseSession(const FString & InSessionName)
```

AST · строки 189–191

```
190 Пустое тело функции.
```

<a id="sym-122324"></a>

## FChaosVDTraceManager::StopSession

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 194 · function

```
void FChaosVDTraceManager::StopSession(const FString & InSessionName)
```

AST · строки 194–196

```
195 Пустое тело функции.
```

<a id="sym-122325"></a>

## FChaosVDTraceManager::EnumerateActiveSessions

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 199 · function

```
void FChaosVDTraceManager::EnumerateActiveSessions(FStringView InSessionHost,TVisitor Callback)
```

AST · строки 199–202

```
200 Пустое тело функции.
```

<a id="sym-122326"></a>

## FChaosVDTraceManager::GetTraceSessionInfo

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 204 · function

```
const UE::Trace::FStoreClient::FSessionInfo * FChaosVDTraceManager::GetTraceSessionInfo(FStringView InSessionHost,FGuid TraceGuid)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 204–207

```
206 Возвращает nullptr
```

<a id="sym-122327"></a>

## FChaosVDTraceManager::EnumerateActiveSessions

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 210 · function

```
void FChaosVDTraceManager::EnumerateActiveSessions(TVisitor Callback)
```

AST · строки 210–213

```
211 Пустое тело функции.
```

<a id="sym-122328"></a>

## FChaosVDTraceManager::GetTraceFileNameFromStoreForSession

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 220 · function

```
FString FChaosVDTraceManager::GetTraceFileNameFromStoreForSession(FStringView InSessionHost,uint32 SessionID)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает FString()
```

<a id="sym-122329"></a>

## FChaosVDTraceManager::GetTraceDataStreamFromStore

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 229 · function

```
UE::Trace::FStoreClient::FTraceData FChaosVDTraceManager::GetTraceDataStreamFromStore(FStringView InSessionHost,uint32 SessionID)
```

AST · строки 229–232

```
231 Возвращает UE::Trace::FStoreClient::FTraceData{}
```

<a id="sym-122330"></a>

## FChaosVDTraceManager::GetDefaultSaveDirectoryPath

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceManager.h, строка 234 · prototype

```
FString FChaosVDTraceManager::GetDefaultSaveDirectoryPath()
```

Реализация для этой записи пока не установлена.

<a id="sym-122331"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 37 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDSolverStageAccessorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-122332"></a>

## FChaosVDTraceProvider::FChaosVDTraceProvider

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 49 · prototype

```
FChaosVDTraceProvider::FChaosVDTraceProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0121.md#sym-120413)

<a id="sym-122333"></a>

## FChaosVDTraceProvider::CreateRecordingInstanceForSession

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 54 · prototype

```
void FChaosVDTraceProvider::CreateRecordingInstanceForSession(const FString & InSessionName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120414)

Комментарий исходника

```
Creates a CVD recording instances where all the data loaded from the Trace Analisis session will be stored
@param InSessionName Trace session name
```

<a id="sym-122334"></a>

## FChaosVDTraceProvider::SetExternalRecordingInstanceForSession

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 56 · prototype

```
void FChaosVDTraceProvider::SetExternalRecordingInstanceForSession(const TSharedRef<FChaosVDRecording> & InExternalCVDRecording)
```

[Разбор связанной реализации](symbols-0121.md#sym-120415)

<a id="sym-122335"></a>

## FChaosVDTraceProvider::StartSolverFrame

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 62 · prototype

```
void FChaosVDTraceProvider::StartSolverFrame(const int32 InSolverGUID,FChaosVDSolverFrameData && FrameData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120417)

Комментарий исходника

```
Opens a solver frame entry into the active CVD recording structure
@param InSolverGUID ID of the solver
@param FrameData Solver frame data
```

<a id="sym-122336"></a>

## FChaosVDTraceProvider::StartGameFrame

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 67 · prototype

```
void FChaosVDTraceProvider::StartGameFrame(const TSharedPtr<FChaosVDGameFrameData> & InFrameData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120426)

Комментарий исходника

```
Opens a game thread frame entry into the active CVD recording structure
@param InFrameData Solver frame data
```

<a id="sym-122337"></a>

## FChaosVDTraceProvider::GetCurrentSolverFrame

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 72 · prototype

```
FChaosVDSolverFrameData * FChaosVDTraceProvider::GetCurrentSolverFrame(const int32 InSolverGUID)
```

[Разбор связанной реализации](symbols-0121.md#sym-120427)

Комментарий исходника

```
Returns the current solver frame instance that is open and accepting data
@param InSolverGUID ID of the solver
```

<a id="sym-122338"></a>

## FChaosVDTraceProvider::GetCurrentGameFrame

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 75 · prototype

```
TWeakPtr<FChaosVDGameFrameData> FChaosVDTraceProvider::GetCurrentGameFrame()
```

[Разбор связанной реализации](symbols-0121.md#sym-120428)

Комментарий исходника

```
Returns the game thread frame instance that is open and accepting data
```

<a id="sym-122339"></a>

## FChaosVDTraceProvider::GetRecordingForSession

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 78 · prototype

```
TSharedPtr<FChaosVDRecording> FChaosVDTraceProvider::GetRecordingForSession() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120432)

Комментарий исходника

```
Returns the active CVD recording instance
```

<a id="sym-122340"></a>

## FChaosVDTraceProvider::RegisterDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 83 · prototype

```
void FChaosVDTraceProvider::RegisterDataProcessor(TSharedPtr<FChaosVDDataProcessorBase> InDataProcessor)
```

[Разбор связанной реализации](symbols-0121.md#sym-120433)

Комментарий исходника

```
Registers a CVD data processors. These are used to process raw serialized data from CVD's or custom user extensions
@param InDataProcessor Shared ptr to the CVD Data processor we want to register
```

<a id="sym-122341"></a>

## FChaosVDTraceProvider::GetCurrentSolverStageDataForCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 89 · prototype

```
FChaosVDFrameStageData * FChaosVDTraceProvider::GetCurrentSolverStageDataForCurrentFrame(int32 SolverID,EChaosVDSolverStageAccessorFlags Flags)
```

[Разбор связанной реализации](symbols-0121.md#sym-120457)

Комментарий исходника

```
Returns the current open solver stage data for the provided solver ID
@param SolverID ID of the solver
@param Flags Indicating what to do if no solver stage is available
```

<a id="sym-122342"></a>

## FChaosVDTraceProvider::FBinaryDataContainer::FBinaryDataContainer

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 95 · function

```
FChaosVDTraceProvider::FBinaryDataContainer::FBinaryDataContainer(const int32 InDataID)
```

AST · строки 95–98

```
96 Инициализирует — : DataID(InDataID)
97 Пустое тело функции.
```

<a id="sym-122343"></a>

## FChaosVDTraceProvider::GetCurrentTickOffsetsBySolverID

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 108 · function

```
TMap<int32,int32> & FChaosVDTraceProvider::GetCurrentTickOffsetsBySolverID()
```

Границы Ctags · строки 108–111

```
110 Возвращает CurrentNetworkTickOffsets
```

<a id="sym-122344"></a>

## FChaosVDTraceProvider::HandleAnalysisComplete

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 113 · prototype

```
void FChaosVDTraceProvider::HandleAnalysisComplete()
```

[Разбор связанной реализации](symbols-0121.md#sym-120434)

<a id="sym-122345"></a>

## FChaosVDTraceProvider::ShowSafeModeSkippedDialog

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 116 · prototype

```
void FChaosVDTraceProvider::ShowSafeModeSkippedDialog()
```

[Разбор связанной реализации](symbols-0121.md#sym-120437)

Комментарий исходника

```
Shows a Slate dialog listing data types skipped because Safe Loading Mode was active.
```

<a id="sym-122346"></a>

## FChaosVDTraceProvider::ShowUnsafeDataDialog

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 119 · prototype

```
void FChaosVDTraceProvider::ShowUnsafeDataDialog()
```

[Разбор связанной реализации](symbols-0121.md#sym-120442)

Комментарий исходника

```
Shows a Slate dialog warning that non-backwards-compatible types were loaded with Safe Loading Mode disabled.
```

<a id="sym-122347"></a>

## FChaosVDTraceProvider::ShowNativeSerializationDialog

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 123 · prototype

```
void FChaosVDTraceProvider::ShowNativeSerializationDialog()
```

[Разбор связанной реализации](symbols-0121.md#sym-120447)

Комментарий исходника

```
Shows a Slate dialog warning that natively-serialized particle extra data entries are present,
 and lets the user choose whether to display them or skip them.
```

<a id="sym-122348"></a>

## FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 127 · prototype

```
void FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog()
```

[Разбор связанной реализации](symbols-0121.md#sym-120452)

Комментарий исходника

```
Shows a Slate dialog informing the user that natively-serialized particle extra data entries
 were stripped because Particle Extra Data Loading Mode is set to SerializeBin Only.
```

<a id="sym-122349"></a>

## FChaosVDTraceProvider::FindOrAddUnprocessedData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 129 · prototype

```
FBinaryDataContainer & FChaosVDTraceProvider::FindOrAddUnprocessedData(const int32 DataID)
```

[Разбор связанной реализации](symbols-0121.md#sym-120429)

<a id="sym-122350"></a>

## FChaosVDTraceProvider::RemoveUnprocessedData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 130 · prototype

```
void FChaosVDTraceProvider::RemoveUnprocessedData(const int32 DataID)
```

[Разбор связанной реализации](symbols-0121.md#sym-120430)

<a id="sym-122351"></a>

## FChaosVDTraceProvider::ProcessBinaryData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 132 · prototype

```
bool FChaosVDTraceProvider::ProcessBinaryData(const int32 DataID)
```

[Разбор связанной реализации](symbols-0121.md#sym-120431)

<a id="sym-122352"></a>

## FChaosVDTraceProvider::DeleteRecordingInstanceForSession

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 134 · prototype

```
void FChaosVDTraceProvider::DeleteRecordingInstanceForSession()
```

[Разбор связанной реализации](symbols-0121.md#sym-120416)

<a id="sym-122353"></a>

## FChaosVDTraceProvider::RegisterDefaultDataProcessorsIfNeeded

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 136 · prototype

```
void FChaosVDTraceProvider::RegisterDefaultDataProcessorsIfNeeded()
```

[Разбор связанной реализации](symbols-0121.md#sym-120459)

<a id="sym-122354"></a>

## FChaosVDTraceProvider::EnqueueGameFrameForProcessing

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 138 · prototype

```
void FChaosVDTraceProvider::EnqueueGameFrameForProcessing(const TSharedPtr<FChaosVDGameFrameData> & FrameData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120461)

<a id="sym-122355"></a>

## FChaosVDTraceProvider::DeQueueGameFrameForProcessing

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 139 · prototype

```
void FChaosVDTraceProvider::DeQueueGameFrameForProcessing(TSharedPtr<FChaosVDGameFrameData> & OutFrameData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120462)

<a id="sym-122356"></a>

## FChaosVDTraceProvider::CommitProcessedGameFramesToRecording

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 141 · prototype

```
void FChaosVDTraceProvider::CommitProcessedGameFramesToRecording()
```

[Разбор связанной реализации](symbols-0121.md#sym-120425)

<a id="sym-122357"></a>

## FChaosVDTraceProvider::GetAvailablePendingSolverIDsAtGameFrame

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 144 · prototype

```
void FChaosVDTraceProvider::GetAvailablePendingSolverIDsAtGameFrame(const TSharedRef<FChaosVDGameFrameData> & InProcessedGameFrameData,TArray<int32,TInlineAllocator<16>> & OutSolverIDs)
```

[Разбор связанной реализации](symbols-0121.md#sym-120418)

Комментарий исходника

```
Gathers any solver id from solver data that is not fully processed yet but that will be valid for the provided game frame data later on
```

<a id="sym-122358"></a>

## FChaosVDTraceProvider::GenerateFormattedStringListFromSet

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 148 · prototype

```
FString FChaosVDTraceProvider::GenerateFormattedStringListFromSet(const TSet<FString> & StringsSet) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120419)

<a id="sym-122359"></a>

## FChaosVDTraceProvider::RemapSolverID

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 150 · prototype

```
int32 FChaosVDTraceProvider::RemapSolverID(int32 SolverID)
```

[Разбор связанной реализации](symbols-0121.md#sym-120420)

<a id="sym-122360"></a>

## FChaosVDTraceProvider::BeginEdit

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 152 · function

```
void FChaosVDTraceProvider::BeginEdit() const
```

Границы Ctags · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-122361"></a>

## FChaosVDTraceProvider::EndEdit

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 153 · function

```
void FChaosVDTraceProvider::EndEdit() const
```

Границы Ctags · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-122362"></a>

## FChaosVDTraceProvider::EditAccessCheck

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 154 · function

```
void FChaosVDTraceProvider::EditAccessCheck() const
```

Границы Ctags · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-122363"></a>

## FChaosVDTraceProvider::GetRemappedSolverID

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 156 · prototype

```
int32 FChaosVDTraceProvider::GetRemappedSolverID(int32 SolverID)
```

[Разбор связанной реализации](symbols-0121.md#sym-120421)

<a id="sym-122364"></a>

## FChaosVDTraceProvider::DoesOwnRecordingInstance

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 158 · function

```
bool FChaosVDTraceProvider::DoesOwnRecordingInstance() const
```

Возвращает результат применения оператора ! к bHasRecordingOverride.

AST · строки 158–161

```
160 Возвращает !bHasRecordingOverride
```

<a id="sym-122365"></a>

## FChaosVDTraceProvider::GetNameTableInstance

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 164 · function

```
TSharedPtr<Chaos::VisualDebugger::FChaosVDSerializableNameTable> FChaosVDTraceProvider::GetNameTableInstance() const
```

AST · строки 164–167

```
166 Возвращает NameTable
```

<a id="sym-122366"></a>

## FChaosVDTraceProvider::GetHeaderData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 170 · function

```
const Chaos::VisualDebugger::FChaosVDArchiveHeader & FChaosVDTraceProvider::GetHeaderData() const
```

Границы Ctags · строки 170–173

```
172 Возвращает HeaderData
```

<a id="sym-122367"></a>

## FChaosVDTraceProvider::SetHeaderData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 176 · function

```
void FChaosVDTraceProvider::SetHeaderData(Chaos::VisualDebugger::FChaosVDArchiveHeader & InNewHeader)
```

AST · строки 176–179

```
178 Записывает в HeaderData значение MoveTemp(InNewHeader)
```

<a id="sym-122368"></a>

## FChaosVDTraceProvider::GetDataProcessedSoFarNum

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 182 · function

```
int64 FChaosVDTraceProvider::GetDataProcessedSoFarNum() const
```

AST · строки 182–185

```
184 Возвращает DataProcessedSoFarCounter
```

<a id="sym-122369"></a>

## FChaosVDTraceProvider::GetTypesFailedToSerialize

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 187 · function

```
const TSet<FString> & FChaosVDTraceProvider::GetTypesFailedToSerialize() const
```

Границы Ctags · строки 187–190

```
189 Возвращает TypesFailedToSerialize
```

<a id="sym-122370"></a>

## FChaosVDTraceProvider::GetTypesSkippedInSafeMode

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 193 · function

```
const TSet<FString> & FChaosVDTraceProvider::GetTypesSkippedInSafeMode() const
```

Границы Ctags · строки 193–196

```
195 Возвращает TypesSkippedInSafeMode
```

<a id="sym-122371"></a>

## FChaosVDTraceProvider::GetUnsafeTypesProcessed

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 199 · function

```
const TSet<FString> & FChaosVDTraceProvider::GetUnsafeTypesProcessed() const
```

Границы Ctags · строки 199–202

```
201 Возвращает UnsafeTypesProcessed
```

<a id="sym-122372"></a>

## FChaosVDTraceProvider::AddParticleMetadata

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 204 · prototype

```
void FChaosVDTraceProvider::AddParticleMetadata(uint64 MetadaId,const TSharedPtr<FChaosVDParticleMetadata> & InMetadata)
```

[Разбор связанной реализации](symbols-0121.md#sym-120422)

<a id="sym-122373"></a>

## FChaosVDTraceProvider::GetParticleMetadata

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 205 · prototype

```
TSharedPtr<FChaosVDParticleMetadata> FChaosVDTraceProvider::GetParticleMetadata(uint64 MetadataId)
```

[Разбор связанной реализации](symbols-0121.md#sym-120423)

<a id="sym-122374"></a>

## FChaosVDTraceProvider::CreateGeometryArchiveContext

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 207 · prototype

```
void FChaosVDTraceProvider::CreateGeometryArchiveContext()
```

[Разбор связанной реализации](symbols-0121.md#sym-120424)

<a id="sym-122375"></a>

## FChaosVDTraceProvider::GetGeometryArchiveContext

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 209 · function

```
TSharedPtr<Chaos::FChaosArchiveContext> FChaosVDTraceProvider::GetGeometryArchiveContext()
```

AST · строки 209–212

```
211 Возвращает GeometryArchiveContext
```

<a id="sym-122376"></a>

## FChaosVDTraceProvider::GetCurrentGameThreadTrackID

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 216 · function

```
int32 FChaosVDTraceProvider::GetCurrentGameThreadTrackID() const
```

AST · строки 216–219

```
218 Возвращает RemappedGameThreadTrackID
```

<a id="sym-122377"></a>

## FChaosVDTraceProvider::SetCurrentGameThreadTrackID

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/ChaosVDTraceProvider.h, строка 221 · function

```
void FChaosVDTraceProvider::SetCurrentGameThreadTrackID(int32 NewID)
```

Выполняет присваивание RemappedGameThreadTrackID из NewID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в RemappedGameThreadTrackID значение NewID
```

<a id="sym-122378"></a>

## Chaos::VisualDebugger::ApplyHeaderDataToArchive

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 26 · function

```
void Chaos::VisualDebugger::ApplyHeaderDataToArchive(TArchive & InOutArchive,const FChaosVDArchiveHeader & InRecordedHeader)
```

AST · строки 26–31

```
28 Вызывает InOutArchive.SetCustomVersions(InRecordedHeader.CustomVersionContainer)
29 Вызывает InOutArchive.SetEngineVer(InRecordedHeader.EngineVersion)
30 Вызывает InOutArchive.SetShouldSkipUpdateCustomVersion(true)
```

<a id="sym-122379"></a>

## Chaos::VisualDebugger::ReadDataFromBuffer

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 34 · function

```
bool Chaos::VisualDebugger::ReadDataFromBuffer(const TArray<uint8> & InDataBuffer,TDataToSerialize & Data,const TSharedRef<FChaosVDTraceProvider> & DataProvider)
```

AST · строки 34–70

```
36 Объявляет — const TSharedPtr<FChaosVDSerializableNameTable> NameTableInstance = DataProvider->GetNameTableInstance();
38 Если (!ensure(NameTableInstance.IsValid()))
40   Возвращает false
43 Объявляет — FChaosVDMemoryReader MemReader(InDataBuffer, NameTableInstance.ToSharedRef());
44 Объявляет — const FChaosVDArchiveHeader& RecordedHeader = DataProvider->GetHeaderData();
45 Вызывает ApplyHeaderDataToArchive(MemReader, RecordedHeader)
47 Объявляет — bool bSuccess = false;
51 Если (std::is_same_v<TDataToSerialize, FChaosVDImplicitObjectDataWrapper<Chaos::FImplicitObjectPtr, Chaos::FChaosArchive>>)
53   Если (TSharedPtr<FChaosArchiveContext> ProvidedGeometryContext = DataProvider->GetGeometryArchiveContext())
55     Объявляет — FChaosVDSharedContextArchive Ar(MemReader, ProvidedGeometryContext.ToSharedRef());
56     Записывает в bSuccess значение Data.Serialize(Ar)
58   Иначе
60     Объявляет — FChaosArchive Ar(MemReader);
61     Записывает в bSuccess значение Data.Serialize(Ar)
64 Иначе
66   Записывает в bSuccess значение Data.Serialize(MemReader)
69 Возвращает bSuccess
```

<a id="sym-122380"></a>

## FChaosVDDataProcessorBase::FChaosVDDataProcessorBase

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 78 · function

```
FChaosVDDataProcessorBase::FChaosVDDataProcessorBase(FStringView InCompatibleType)
```

AST · строки 78–80

```
78 Инициализирует — : TraceProvider(nullptr), CompatibleType(InCompatibleType), ProcessedBytes(0)
79 Пустое тело функции.
```

<a id="sym-122381"></a>

## FChaosVDDataProcessorBase::~FChaosVDDataProcessorBase

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 82 · prototype

```
FChaosVDDataProcessorBase::~FChaosVDDataProcessorBase()
```

[Разбор связанной реализации](symbols-0121.md#sym-120487)

<a id="sym-122382"></a>

## FChaosVDDataProcessorBase::GetCompatibleTypeName

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 85 · prototype

```
FStringView FChaosVDDataProcessorBase::GetCompatibleTypeName() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120488)

Комментарий исходника

```
Type name this data processor can interpret
```

<a id="sym-122383"></a>

## FChaosVDDataProcessorBase::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 88 · prototype

```
bool FChaosVDDataProcessorBase::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120489)

Комментарий исходника

```
Called with the raw serialized data to be processed
```

<a id="sym-122384"></a>

## FChaosVDDataProcessorBase::GetProcessedBytes

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 91 · prototype

```
uint64 FChaosVDDataProcessorBase::GetProcessedBytes() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120490)

Комментарий исходника

```
Returns the amount of data in bytes processed by this data processor at the moment of being called
```

<a id="sym-122385"></a>

## FChaosVDDataProcessorBase::SetTraceProvider

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 94 · prototype

```
void FChaosVDDataProcessorBase::SetTraceProvider(const TSharedPtr<FChaosVDTraceProvider> & InProvider)
```

[Разбор связанной реализации](symbols-0121.md#sym-120491)

Комментарий исходника

```
Sets the Trace Provider that is storing the data being analyzed
```

<a id="sym-122386"></a>

## FChaosVDDataProcessorBase::GetPostLoadNativeTypesWithChannels

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 99 · function

```
void FChaosVDDataProcessorBase::GetPostLoadNativeTypesWithChannels(TMap<FName,FName> & OutTypeToChannel) const
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-122387"></a>

## FChaosVDDataProcessorBase::IsBackwardsCompatible

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 111 · function

```
bool FChaosVDDataProcessorBase::IsBackwardsCompatible() const
```

AST · строки 111–111

```
111 Возвращает bBackwardsCompatible
```

<a id="sym-122388"></a>

## FChaosVDDataProcessorBase::ShouldAlwaysSkip

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 115 · function

```
bool FChaosVDDataProcessorBase::ShouldAlwaysSkip() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–115

```
115 Возвращает false
```

<a id="sym-122389"></a>

## FChaosVDGenericDataProcessor::FChaosVDGenericDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 134 · prototype

```
FChaosVDGenericDataProcessor::FChaosVDGenericDataProcessor(FStringView InCompatibleType,const TFunction<bool (const TArray<uint8> &)> & InProcessDataCallback)
```

[Разбор связанной реализации](symbols-0121.md#sym-120492)

<a id="sym-122390"></a>

## FChaosVDGenericDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDDataProcessorBase.h, строка 136 · prototype

```
bool FChaosVDGenericDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120493)

<a id="sym-122391"></a>

## FChaosVDParticleExtraDataProcessor::FChaosVDParticleExtraDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.h, строка 17 · prototype

```
FChaosVDParticleExtraDataProcessor::FChaosVDParticleExtraDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120504)

<a id="sym-122392"></a>

## FChaosVDParticleExtraDataProcessor::~FChaosVDParticleExtraDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.h, строка 18 · prototype

```
FChaosVDParticleExtraDataProcessor::~FChaosVDParticleExtraDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120505)

<a id="sym-122393"></a>

## FChaosVDParticleExtraDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.h, строка 20 · prototype

```
bool FChaosVDParticleExtraDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120510)

<a id="sym-122394"></a>

## FChaosVDParticleExtraDataProcessor::ShouldAlwaysSkip

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.h, строка 22 · prototype

```
bool FChaosVDParticleExtraDataProcessor::ShouldAlwaysSkip() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120507)

<a id="sym-122395"></a>

## FChaosVDParticleExtraDataProcessor::IsBackwardsCompatible

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.h, строка 23 · prototype

```
bool FChaosVDParticleExtraDataProcessor::IsBackwardsCompatible() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120508)

<a id="sym-122396"></a>

## FChaosVDParticleExtraDataProcessor::GetPostLoadNativeTypesWithChannels

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.h, строка 24 · prototype

```
void FChaosVDParticleExtraDataProcessor::GetPostLoadNativeTypesWithChannels(TMap<FName,FName> & OutTypeToChannel) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120509)

<a id="sym-122397"></a>

## FChaosVDParticleExtraDataProcessor::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Public/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.h, строка 27 · prototype

```
void FChaosVDParticleExtraDataProcessor::HandleSettingsChanged(UObject * InSettings)
```

[Разбор связанной реализации](symbols-0121.md#sym-120506)

<a id="sym-122398"></a>

## Chaos::VisualDebugger::Utils::MakeStructDetailsViewForMenu

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 15 · prototype

```
TSharedRef<IStructureDetailsView> Chaos::VisualDebugger::Utils::MakeStructDetailsViewForMenu()
```

[Разбор связанной реализации](symbols-0121.md#sym-120557)

<a id="sym-122399"></a>

## Chaos::VisualDebugger::Utils::MakeObjectDetailsViewForMenu

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 17 · prototype

```
TSharedRef<IDetailsView> Chaos::VisualDebugger::Utils::MakeObjectDetailsViewForMenu()
```

[Разбор связанной реализации](symbols-0121.md#sym-120558)

<a id="sym-122400"></a>

## Chaos::VisualDebugger::Utils::MakeEnumMenuEntryWidget

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 20 · function

```
TSharedRef<SWidget> Chaos::VisualDebugger::Utils::MakeEnumMenuEntryWidget(const FText & MenuEntryLabel,const SEnumComboBox::FOnEnumSelectionChanged && EnumValueChanged,const TAttribute<int32> && CurrentValueAttribute)
```

AST · строки 20–40

```
22 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.f) [ SNew(STextBlock) .Text(MenuEntryLabel) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SEnumComboBox, StaticEnum<EnumType>()) .CurrentValue(CurrentValueAttribute) .OnEnumSelectionChanged(EnumValueChanged) ]
```

<a id="sym-122401"></a>

## Chaos::VisualDebugger::Utils::ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 48 · prototype

```
Chaos::VisualDebugger::Utils::ENUM_CLASS_FLAGS(EChaosVDSaveSettingsOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-122402"></a>

## Chaos::VisualDebugger::Utils::CreateMenuEntryForSettingsObject

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 53 · function

```
void Chaos::VisualDebugger::Utils::CreateMenuEntryForSettingsObject(UToolMenu * Menu,EChaosVDSaveSettingsOptions MenuEntryOptions=EChaosVDSaveSettingsOptions::None)
```

AST · строки 53–56

```
55 Вызывает CreateMenuEntryForObject(Menu, FChaosVDSettingsManager::Get().GetSettingsObject<Object>(), MenuEntryOptions)
```

<a id="sym-122403"></a>

## Chaos::VisualDebugger::Utils::SetStructToDetailsView

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 59 · function

```
void Chaos::VisualDebugger::Utils::SetStructToDetailsView(TStruct * NewStruct,TSharedRef<IStructureDetailsView> & InDetailsView)
```

AST · строки 59–69

```
61 Объявляет — TSharedPtr<FStructOnScope> StructDataView = nullptr;
63 Если (NewStruct)
65   Записывает в StructDataView значение MakeShared<FStructOnScope>(TStruct::StaticStruct(), reinterpret_cast<uint8*>(NewStruct))
68 Вызывает InDetailsView->SetStructureData(StructDataView)
```

<a id="sym-122404"></a>

## Chaos::VisualDebugger::Utils::ShouldSettingsObjectVisFlagBeEnabledInUI

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 72 · function

```
bool Chaos::VisualDebugger::Utils::ShouldSettingsObjectVisFlagBeEnabledInUI(VisualizationFlagsType Flag)
```

AST · строки 72–80

```
74 Если (ObjectSettingsType* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<ObjectSettingsType>())
76   Возвращает Settings->CanVisualizationFlagBeChangedByUI(static_cast<uint32>(Flag))
79 Возвращает true
```

<a id="sym-122405"></a>

## Chaos::VisualDebugger::Utils::CreateVisualizationOptionsMenuSections

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 83 · function

```
void Chaos::VisualDebugger::Utils::CreateVisualizationOptionsMenuSections(UToolMenu * Menu,FName SectionName,const FText & InSectionLabel,const FText & InFlagsMenuLabel,const FText & InFlagsMenuTooltip,FSlateIcon FlagsMenuIcon,const FText & InSettingsMenuLabel,const FText & InSettingsMenuTooltip)
```

AST · строки 83–102

```
85 Объявляет — FToolMenuSection& Section = Menu->AddSection(SectionName, InSectionLabel);
87 Вызывает Section.AddSubMenu(FName(InSectionLabel.ToString()), InFlagsMenuLabel, InFlagsMenuTooltip, FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { TSharedRef<SWidget> VisualizationFlagsWidget = SNew(SChaosVDEnumFlagsMenu<VisualizationFlagsType>) .CurrentValue_Static(&ObjectSettingsType::GetDataVisualizationFlags) .OnEnumSelectionChanged_Static(&ObjectSettingsType::SetDataVisualizationFlags) .IsFlagEnabled_Static(&ShouldSettingsObjectVisFlagBeEnabledInUI<ObjectSettingsType,VisualizationFlagsType>); FToolMenuEntry FlagsMenuEntry = FToolMenuEntry::InitWidget("VisualizationFlags", VisualizationFlagsWidget,FText::GetEmpty()); Menu->AddMenuEntry(NAME_None, FlagsMenuEntry); }), false, FlagsMenuIcon)
99 Объявляет — using namespace Chaos::VisualDebugger::Utils;
100 Вызывает Section.AddSubMenu(FName(InSettingsMenuLabel.ToString()), InSettingsMenuLabel, InSettingsMenuTooltip, FNewToolMenuDelegate::CreateStatic(&CreateMenuEntryForSettingsObject<ObjectSettingsType>, EChaosVDSaveSettingsOptions::ShowResetButton), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")))
```

<a id="sym-122406"></a>

## Chaos::VisualDebugger::Utils::CreateVisualizationOptionsMenuSections::__anon9f141e710102

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 88 · function

```
Chaos::VisualDebugger::Utils::CreateVisualizationOptionsMenuSections::__anon9f141e710102(UToolMenu* Menu)
```

Лямбда AST · строки 88–96

```
87 Захват лямбды — []
89 Объявляет — TSharedRef<SWidget> VisualizationFlagsWidget = SNew(SChaosVDEnumFlagsMenu<VisualizationFlagsType>) .CurrentValue_Static(&ObjectSettingsType::GetDataVisualizationFlags) .OnEnumSelectionChanged_Static(&ObjectSettingsType::SetDataVisualizationFlags) .IsFlagEnabled_Static(&ShouldSettingsObjectVisFlagBeEnabledInUI<ObjectSettingsType,VisualizationFlagsType>);
94 Объявляет — FToolMenuEntry FlagsMenuEntry = FToolMenuEntry::InitWidget("VisualizationFlags", VisualizationFlagsWidget,FText::GetEmpty());
95 Вызывает Menu->AddMenuEntry(NAME_None, FlagsMenuEntry)
```

<a id="sym-122407"></a>

## Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI

Plugins/ChaosVD/Source/ChaosVD/Public/Utils/ChaosVDUserInterfaceUtils.h, строка 111 · function

```
bool Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(uint32 FlagToEvaluate,uint32 CurrentFlags,VisFlagsType EnableDrawFlags)
```

AST · строки 111–123

```
113 Объявляет — const VisFlagsType FlagToEvaluateAsEnum = static_cast<VisFlagsType>(FlagToEvaluate);
114 Объявляет — const VisFlagsType CurrentFlagsAsEnum = static_cast<VisFlagsType>(CurrentFlags);
117 Если (EnumHasAnyFlags(EnableDrawFlags, FlagToEvaluateAsEnum))
119   Возвращает true
122 Возвращает EnumHasAnyFlags(CurrentFlagsAsEnum, EnableDrawFlags)
```

<a id="sym-122408"></a>

## HChaosVDComponentVisProxy::HChaosVDComponentVisProxy

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDComponentVisualizerBase.h, строка 40 · function

```
UE_API HChaosVDComponentVisProxy::HChaosVDComponentVisProxy(const UActorComponent * InComponent,const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle)
```

AST · строки 40–43

```
41 Инициализирует — : HComponentVisProxy(InComponent), DataSelectionHandle(InDataSelectionHandle)
42 Пустое тело функции.
```

<a id="sym-122409"></a>

## HChaosVDComponentVisProxy::GetMouseCursor

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDComponentVisualizerBase.h, строка 45 · function

```
EMouseCursor::Type HChaosVDComponentVisProxy::GetMouseCursor()
```

AST · строки 45–48

```
47 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-122410"></a>

## FChaosVDComponentVisualizerBase::VisProxyHandleClick

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDComponentVisualizerBase.h, строка 65 · prototype

```
bool FChaosVDComponentVisualizerBase::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0121.md#sym-120575)

Комментарий исходника

```
Handles a click to any CVD componentvisualization hit proxy
@param InViewportClient Viewport Client where the click happened
@param VisProxy Hit proxy clicked
@param Click Click data
```

<a id="sym-122411"></a>

## FChaosVDComponentVisualizerBase::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDComponentVisualizerBase.h, строка 72 · prototype

```
void FChaosVDComponentVisualizerBase::RegisterVisualizerMenus()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-122412"></a>

## FChaosVDComponentVisualizerBase::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDComponentVisualizerBase.h, строка 76 · prototype

```
bool FChaosVDComponentVisualizerBase::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

Комментарий исходника

```
Returns true if this visualizer can handle a click in the viewport
```

<a id="sym-122413"></a>

## FChaosVDComponentVisualizerBase::SelectVisualizedData

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDComponentVisualizerBase.h, строка 83 · prototype

```
bool FChaosVDComponentVisualizerBase::SelectVisualizedData(const HChaosVDComponentVisProxy & VisProxy,const TSharedRef<FChaosVDScene> & InCVDScene,const TSharedRef<SChaosVDMainTab> & InMainTabToolkitHost)
```

[Разбор связанной реализации](symbols-0121.md#sym-120576)

Комментарий исходника

```
Selects the visualized data referenced by the provided hitproxy
@param VisProxy HitProxy referencing the data to select
@param InCVDScene RefPtr to CVD's Main Scene
@param InMainTabToolkitHost RefPtr to CVD's Main tab (which is also the Editor Toolkit Host)
```

<a id="sym-122414"></a>

## FChaosVDComponentVisualizerBase::CreateGenericVisualizerMenu

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDComponentVisualizerBase.h, строка 95 · prototype

```
void FChaosVDComponentVisualizerBase::CreateGenericVisualizerMenu(FName MenuToExtend,FName SectionName,const FText & InSectionLabel,const FText & InFlagsMenuLabel,const FText & InFlagsMenuTooltip,FSlateIcon FlagsMenuIcon,const FText & InSettingsMenuLabel,const FText & InSettingsMenuTooltip)
```

[Разбор связанной реализации](symbols-0123.md#sym-122415)

Комментарий исходника

```
Creates a menu entry for this visualizer data, as long it is using the supporting settings format and types for visualizers
@param MenuToExtend Name of the menu will be extension
@param SectionName Name of the section for this menu
@param InFlagsMenuLabel Label to use for the submenu created to the visualization flags of this visualizer 
@param InFlagsMenuTooltip Tooltip to use for the submenu created to the visualization flags of this visualizer
@param FlagsMenuIcon Icon to use for the submenu created to the visualization flags of this visualizer
@param InSettingsMenuLabel Label to use for the submenu created to the visualization settings of this visualizer
@param InSettingsMenuTooltip Tooltip to use for the submenu created to the visualization settings of this visualizer
```

<a id="sym-122415"></a>

## FChaosVDComponentVisualizerBase::CreateGenericVisualizerMenu

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDComponentVisualizerBase.h, строка 101 · function

```
void FChaosVDComponentVisualizerBase::CreateGenericVisualizerMenu(FName MenuToExtend,FName SectionName,const FText & InSectionLabel,const FText & InFlagsMenuLabel,const FText & InFlagsMenuTooltip,FSlateIcon FlagsMenuIcon,const FText & InSettingsMenuLabel,const FText & InSettingsMenuTooltip)
```

AST · строки 101–115

```
103 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
105 Если (!ensure(ToolMenus))
107   Завершает вызов без значения
110 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(MenuToExtend))
112   Объявляет — using namespace Chaos::VisualDebugger::Utils;
113   Вызывает CreateVisualizationOptionsMenuSections<ObjectSettingsType, VisualizationFlagsType>(Menu, SectionName, InSectionLabel, InFlagsMenuLabel, InFlagsMenuTooltip, FlagsMenuIcon, InSettingsMenuLabel, InSettingsMenuTooltip)
```

<a id="sym-122416"></a>

## FChaosVDDebugDrawUtils::DrawArrowVector

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 29 · prototype

```
void FChaosVDDebugDrawUtils::DrawArrowVector(FPrimitiveDrawInterface * PDI,const FVector & StartLocation,const FVector & EndLocation,const FText & InDebugText,const FColor & Color,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-0121.md#sym-120577)

<a id="sym-122417"></a>

## FChaosVDDebugDrawUtils::DrawPoint

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 30 · prototype

```
void FChaosVDDebugDrawUtils::DrawPoint(FPrimitiveDrawInterface * PDI,const FVector & Location,const FText & InDebugText,const FColor & Color,float Size=10.0f,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-0121.md#sym-120578)

<a id="sym-122418"></a>

## FChaosVDDebugDrawUtils::DrawString

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 31 · prototype

```
void FChaosVDDebugDrawUtils::DrawString(FStringView StringToDraw,const FVector & Location,const FColor & Color,EChaosVDDebugDrawTextLocationMode LocationMode=EChaosVDDebugDrawTextLocationMode::World)
```

[Разбор связанной реализации](symbols-0121.md#sym-120579)

<a id="sym-122419"></a>

## FChaosVDDebugDrawUtils::DrawText

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 32 · prototype

```
void FChaosVDDebugDrawUtils::DrawText(const FText & InText,const FVector & Location,const FColor & Color,EChaosVDDebugDrawTextLocationMode LocationMode=EChaosVDDebugDrawTextLocationMode::World)
```

[Разбор связанной реализации](symbols-0121.md#sym-120580)

<a id="sym-122420"></a>

## FChaosVDDebugDrawUtils::DrawOnScreenWarning

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 33 · prototype

```
void FChaosVDDebugDrawUtils::DrawOnScreenWarning(const FText & InText,const FColor & Color)
```

[Разбор связанной реализации](symbols-0121.md#sym-120581)

<a id="sym-122421"></a>

## FChaosVDDebugDrawUtils::DrawCircle

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 34 · prototype

```
void FChaosVDDebugDrawUtils::DrawCircle(FPrimitiveDrawInterface * PDI,const FVector & Origin,float Radius,int32 Segments,const FColor & Color,float Thickness,const FVector & XAxis,const FVector & YAxis,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority=SDPG_World)
```

[Разбор связанной реализации](symbols-0121.md#sym-120582)

<a id="sym-122422"></a>

## FChaosVDDebugDrawUtils::DrawBox

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 35 · prototype

```
void FChaosVDDebugDrawUtils::DrawBox(FPrimitiveDrawInterface * PDI,const FVector & InExtents,const FColor & InColor,const FTransform & InTransform,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=2.0f)
```

[Разбор связанной реализации](symbols-0121.md#sym-120583)

<a id="sym-122423"></a>

## FChaosVDDebugDrawUtils::DrawLine

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 36 · prototype

```
void FChaosVDDebugDrawUtils::DrawLine(FPrimitiveDrawInterface * PDI,const FVector & InStartPosition,const FVector & InEndPosition,const FColor & InColor,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=2.0f)
```

[Разбор связанной реализации](symbols-0121.md#sym-120584)

<a id="sym-122424"></a>

## FChaosVDDebugDrawUtils::DrawImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 37 · prototype

```
void FChaosVDDebugDrawUtils::DrawImplicitObject(FPrimitiveDrawInterface * PDI,const TSharedPtr<FChaosVDGeometryBuilder> & GeometryGenerator,const Chaos::FConstImplicitObjectPtr & ImplicitObject,const FTransform & InWorldTransform,const FColor & InColor,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=2.0f)
```

[Разбор связанной реализации](symbols-0121.md#sym-120585)

<a id="sym-122425"></a>

## FChaosVDDebugDrawUtils::DrawSphere

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 39 · prototype

```
void FChaosVDDebugDrawUtils::DrawSphere(FPrimitiveDrawInterface * PDI,const FVector & Center,float Radius,int32 Segments,const FColor & InColor,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority=SDPG_World,float Thickness=2.0f)
```

[Разбор связанной реализации](symbols-0121.md#sym-120586)

<a id="sym-122426"></a>

## FChaosVDDebugDrawUtils::DrawCanvas

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 41 · prototype

```
void FChaosVDDebugDrawUtils::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0121.md#sym-120587)

<a id="sym-122427"></a>

## FChaosVDDebugDrawUtils::CanDebugDraw

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 43 · prototype

```
bool FChaosVDDebugDrawUtils::CanDebugDraw()
```

[Разбор связанной реализации](symbols-0121.md#sym-120588)

<a id="sym-122428"></a>

## FChaosVDDebugDrawUtils::DebugDrawFrameEnd

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 56 · prototype

```
void FChaosVDDebugDrawUtils::DebugDrawFrameEnd()
```

[Разбор связанной реализации](symbols-0121.md#sym-120589)

<a id="sym-122429"></a>

## FChaosVDDebugDrawUtils::IncreaseDebugDrawLineCounter

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 57 · prototype

```
void FChaosVDDebugDrawUtils::IncreaseDebugDrawLineCounter()
```

[Разбор связанной реализации](symbols-0121.md#sym-120590)

<a id="sym-122430"></a>

## Chaos::VisualDebugger::Utils::GenerateDebugTextForVector

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 70 · prototype

```
FString Chaos::VisualDebugger::Utils::GenerateDebugTextForVector(const FVector & InVector,const FString & VectorName,const FString & InVectorUnits)
```

[Разбор связанной реализации](symbols-0121.md#sym-120591)

<a id="sym-122431"></a>

## Chaos::VisualDebugger::Utils::CalculateSceneQueryShapeBounds

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDDebugDrawUtils.h, строка 72 · prototype

```
FBox Chaos::VisualDebugger::Utils::CalculateSceneQueryShapeBounds(const TSharedRef<FChaosVDQueryDataWrapper> & InSceneQueryData,const TSharedRef<FChaosVDRecording> InRecordedData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120592)

<a id="sym-122432"></a>

## FChaosVDParticleDataVisualizationContext::IsVisualizationFlagEnabled

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 35 · prototype

```
bool FChaosVDParticleDataVisualizationContext::IsVisualizationFlagEnabled(EChaosVDParticleDataVisualizationFlags Flag) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120616)

<a id="sym-122433"></a>

## FChaosVDParticleDataComponentVisualizer::FChaosVDParticleDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 44 · prototype

```
FChaosVDParticleDataComponentVisualizer::FChaosVDParticleDataComponentVisualizer()
```

[Разбор связанной реализации](symbols-0121.md#sym-120617)

<a id="sym-122434"></a>

## FChaosVDParticleDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 46 · prototype

```
void FChaosVDParticleDataComponentVisualizer::RegisterVisualizerMenus()
```

[Разбор связанной реализации](symbols-0121.md#sym-120618)

<a id="sym-122435"></a>

## FChaosVDParticleDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 48 · prototype

```
void FChaosVDParticleDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120621)

<a id="sym-122436"></a>

## FChaosVDParticleDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 50 · prototype

```
bool FChaosVDParticleDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

[Разбор связанной реализации](symbols-0121.md#sym-120623)

<a id="sym-122437"></a>

## FChaosVDParticleDataComponentVisualizer::SelectVisualizedData

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 52 · prototype

```
bool FChaosVDParticleDataComponentVisualizer::SelectVisualizedData(const HChaosVDComponentVisProxy & VisProxy,const TSharedRef<FChaosVDScene> & InCVDScene,const TSharedRef<SChaosVDMainTab> & InMainTabToolkitHost)
```

[Разбор связанной реализации](symbols-0121.md#sym-120624)

<a id="sym-122438"></a>

## FChaosVDParticleDataComponentVisualizer::DrawParticleVector

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 56 · prototype

```
void FChaosVDParticleDataComponentVisualizer::DrawParticleVector(FPrimitiveDrawInterface * PDI,const FVector & StartLocation,const FVector & InVector,EChaosVDParticleDataVisualizationFlags VectorID,const FChaosVDParticleDataVisualizationContext & InVisualizationContext,float LineThickness)
```

[Разбор связанной реализации](symbols-0121.md#sym-120625)

<a id="sym-122439"></a>

## FChaosVDParticleDataComponentVisualizer::DrawVisualizationForParticleData

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 57 · prototype

```
void FChaosVDParticleDataComponentVisualizer::DrawVisualizationForParticleData(const UActorComponent * Component,FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDParticleDataVisualizationContext & InVisualizationContext,const FChaosVDSceneParticle & InParticleInstance)
```

[Разбор связанной реализации](symbols-0121.md#sym-120626)

<a id="sym-122440"></a>

## FChaosVDTrimeshBVHVisualizer::Draw

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 63 · prototype

```
void FChaosVDTrimeshBVHVisualizer::Draw(FPrimitiveDrawInterface * PDI,const FChaosVDParticleDataVisualizationContext & InVisualizationContext,const FTransform & LocalToWorldTransform,const Chaos::FTriangleMeshImplicitObject & TriMesh) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120627)

<a id="sym-122441"></a>

## FChaosVDTrimeshBVHVisualizer::DrawBVH

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 65 · prototype

```
void FChaosVDTrimeshBVHVisualizer::DrawBVH(FPrimitiveDrawInterface * PDI,const FTransform & LocalToWorldTransform,const Chaos::FTrimeshBVH & BVH,const int32 TargetLevel) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120628)

<a id="sym-122442"></a>

## FChaosVDTrimeshBVHVisualizer::DrawBVHLevel

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 66 · prototype

```
void FChaosVDTrimeshBVHVisualizer::DrawBVHLevel(FPrimitiveDrawInterface * PDI,const FTransform & LocalToWorldTransform,const Chaos::FTrimeshBVH & BVH,const int32 NodeIndex,const int32 CurrentLevel,const int32 TargetLevel) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120629)

<a id="sym-122443"></a>

## FChaosVDTrimeshBVHVisualizer::DrawAabb

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 67 · prototype

```
void FChaosVDTrimeshBVHVisualizer::DrawAabb(FPrimitiveDrawInterface * PDI,const FTransform & LocalToWorldTransform,const Chaos::FAABB3 & Aabb,const int32 ColorSeed) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120630)

<a id="sym-122444"></a>

## FChaosVDTrimeshBVHVisualizer::ToAabb

Plugins/ChaosVD/Source/ChaosVD/Public/Visualizers/ChaosVDParticleDataComponentVisualizer.h, строка 68 · prototype

```
Chaos::FAABB3 FChaosVDTrimeshBVHVisualizer::ToAabb(const Chaos::FAABBVectorized & AabbVectorized) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120631)

<a id="sym-122445"></a>

## SChaosVDDetailsView::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 27 · function

```
SChaosVDDetailsView::SLATE_BEGIN_ARGS(SChaosVDDetailsView)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-122446"></a>

## SChaosVDDetailsView::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 30 · prototype

```
SChaosVDDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-122447"></a>

## SChaosVDDetailsView::SetSelectedObject

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 36 · prototype

```
void SChaosVDDetailsView::SetSelectedObject(UObject * NewObject)
```

[Разбор связанной реализации](symbols-0121.md#sym-120890)

Комментарий исходника

```
Updates the current object this view details is viewing
```

<a id="sym-122448"></a>

## SChaosVDDetailsView::SetSelectedStruct

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 40 · prototype

```
void SChaosVDDetailsView::SetSelectedStruct(TStruct * NewStruct)
```

[Разбор связанной реализации](symbols-0123.md#sym-122454)

Комментарий исходника

```
Updates the current object this view details is viewing
```

<a id="sym-122449"></a>

## SChaosVDDetailsView::SetSelectedStruct

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 42 · prototype

```
void SChaosVDDetailsView::SetSelectedStruct(const TSharedPtr<FStructOnScope> & NewStruct)
```

[Разбор связанной реализации](symbols-0121.md#sym-120885)

<a id="sym-122450"></a>

## SChaosVDDetailsView::CreateObjectDetailsView

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 46 · prototype

```
TSharedPtr<IDetailsView> SChaosVDDetailsView::CreateObjectDetailsView()
```

[Разбор связанной реализации](symbols-0121.md#sym-120886)

<a id="sym-122451"></a>

## SChaosVDDetailsView::CreateStructureDataDetailsView

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 47 · prototype

```
TSharedPtr<IStructureDetailsView> SChaosVDDetailsView::CreateStructureDataDetailsView() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120887)

<a id="sym-122452"></a>

## SChaosVDDetailsView::GetStructDetailsVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 49 · prototype

```
EVisibility SChaosVDDetailsView::GetStructDetailsVisibility() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120888)

<a id="sym-122453"></a>

## SChaosVDDetailsView::GetObjectDetailsVisibility

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 50 · prototype

```
EVisibility SChaosVDDetailsView::GetObjectDetailsVisibility() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120889)

<a id="sym-122454"></a>

## SChaosVDDetailsView::SetSelectedStruct

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDDetailsView.h, строка 64 · function

```
void SChaosVDDetailsView::SetSelectedStruct(TStruct * NewStruct)
```

AST · строки 64–74

```
66 Объявляет — TSharedPtr<FStructOnScope> StructDataView = nullptr;
68 Если (NewStruct)
70   Записывает в StructDataView значение MakeShared<FStructOnScope>(TStruct::StaticStruct(), reinterpret_cast<uint8*>(NewStruct))
73 Вызывает SetSelectedStruct(StructDataView)
```

<a id="sym-122455"></a>

## SChaosVDEnumFlagsMenu::DECLARE_DELEGATE_OneParam

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 19 · prototype

```
SChaosVDEnumFlagsMenu::DECLARE_DELEGATE_OneParam(FOnEnumSelectionChanged,TEnum)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEnumSelectionChanged,TEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-122456"></a>

## SChaosVDEnumFlagsMenu::DECLARE_DELEGATE_RetVal_OneParam

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 20 · prototype

```
SChaosVDEnumFlagsMenu::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsEnumValueEnabled,TEnum)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsEnumValueEnabled,TEnum). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-122457"></a>

## SChaosVDEnumFlagsMenu::FEnumInfo::FEnumInfo

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 23 · function

```
SChaosVDEnumFlagsMenu::FEnumInfo::FEnumInfo(const int32 InIndex,const TEnum InValue,const FText & InDisplayName,const FText & InTooltipText)
```

AST · строки 23–25

```
24 Инициализирует — : Index(InIndex), Value(InValue), DisplayName(InDisplayName), TooltipText(InTooltipText)
25 Пустое тело функции.
```

<a id="sym-122458"></a>

## SChaosVDEnumFlagsMenu::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 33 · function

```
SChaosVDEnumFlagsMenu::SLATE_BEGIN_ARGS(SChaosVDEnumFlagsMenu)
```

AST · строки 33–35

```
34 Инициализирует — : _CurrentValue()
35 Пустое тело функции.
```

<a id="sym-122459"></a>

## SChaosVDEnumFlagsMenu::SLATE_ATTRIBUTE

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 37 · prototype

```
SChaosVDEnumFlagsMenu::SLATE_ATTRIBUTE(TEnum,CurrentValue)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-122460"></a>

## SChaosVDEnumFlagsMenu::UpdateEnumFlagValue

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 46 · prototype

```
void SChaosVDEnumFlagsMenu::UpdateEnumFlagValue(FEnumInfo FlagInfo)
```

[Разбор связанной реализации](symbols-0123.md#sym-122465)

<a id="sym-122461"></a>

## SChaosVDEnumFlagsMenu::IsEnumFlagSet

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 47 · prototype

```
bool SChaosVDEnumFlagsMenu::IsEnumFlagSet(FEnumInfo FlagInfo) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122466)

<a id="sym-122462"></a>

## SChaosVDEnumFlagsMenu::IsEnumFlagEnabled

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 49 · prototype

```
bool SChaosVDEnumFlagsMenu::IsEnumFlagEnabled(TEnum FlagValue) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122467)

<a id="sym-122463"></a>

## Chaos::VisualDebugger::Utils::EnumAddToggleFlag

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 62 · function

```
void Chaos::VisualDebugger::Utils::EnumAddToggleFlag(Enum & Flags,Enum Flag)
```

AST · строки 62–66

```
64 Операция — using UnderlyingType = __underlying_type(Enum);
65 Записывает в Flags значение (Enum)((UnderlyingType)Flags ^ (UnderlyingType)Flag)
```

<a id="sym-122464"></a>

## SChaosVDEnumFlagsMenu::Construct

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 70 · function

```
void SChaosVDEnumFlagsMenu::Construct(const FArguments & InArgs)
```

AST · строки 70–142

```
72 Записывает в Enum значение StaticEnum<TEnum>()
74 Записывает в CurrentValue значение InArgs._CurrentValue
75 Записывает в OnEnumSelectionChangedDelegate значение InArgs._OnEnumSelectionChanged
76 Записывает в EnumValueEnabledDelegate значение InArgs._IsFlagEnabled
78 Объявляет — using namespace Chaos::VisualDebugger;
80 Объявляет — static const FName UseEnumValuesAsMaskValuesInEditorName(TEXT("UseEnumValuesAsMaskValuesInEditor"));
82 Объявляет — const bool bUseEnumValuesAsMaskValues = Enum ? Enum->GetBoolMetaData(UseEnumValuesAsMaskValuesInEditorName) : false;
84 Если (!ensure(bUseEnumValuesAsMaskValues))
86   Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(NSLOCTEXT("ChaosVisualDebugger", "ChaosVDEnumFlagsMenuErrorMessage", "Incompatible enum. Make sure to add the meta tag UseEnumValuesAsMaskValuesInEditor and it is a valid UEnum")) ] ]
95   Завершает вызов без значения
98 Объявляет — constexpr bool bCloseAfterSelection = false;
99 Объявляет — constexpr bool bCloseSelfOnly = true;
101 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, nullptr, bCloseSelfOnly);
103 Объявляет — const int32 EnumValuesCount = Enum->NumEnums() - 1;
105 Цикл — for (int32 EnumValueIndex = 0; EnumValueIndex < EnumValuesCount ; EnumValueIndex++)
107   Объявляет — const int64 Value =Enum->GetValueByIndex(EnumValueIndex);
108   Объявляет — const int32 Index = EnumValueIndex;
109   Объявляет — const bool bIsHidden = Enum->HasMetaData(TEXT("Hidden"), Index);
110   Если (Value >= 0 && !bIsHidden)
112     Если (!FMath::IsPowerOfTwo(Value))
114       Переходит к следующей итерации — continue;
117     Объявляет — FText DisplayName = Enum->GetDisplayNameTextByIndex(Index);
118     Объявляет — FText TooltipText = Enum->GetToolTipTextByIndex(Index);
119     Если (TooltipText.IsEmpty())
121       Записывает в TooltipText значение FText::Format(NSLOCTEXT("ChaosVisualDebugger", "BitmaskDefaultFlagToolTipText", "Toggle {0} on/off"), DisplayName)
124     Объявляет — FEnumInfo EnumEntryInfo(Index, static_cast<TEnum>(Value), DisplayName, TooltipText);
126     Вызывает MenuBuilder.AddMenuEntry( DisplayName, EnumEntryInfo.TooltipText, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SChaosVDEnumFlagsMenu::UpdateEnumFlagValue, EnumEntryInfo), FCanExecuteAction::CreateSP(this, &SChaosVDEnumFlagsMenu::IsEnumFlagEnabled, EnumEntryInfo.Value), FIsActionChecked::CreateSP(this, &SChaosVDEnumFlagsMenu::IsEnumFlagSet, EnumEntryInfo)), NAME_None, EUserInterfaceActionType::ToggleButton)
138 Операция — this->ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-122465"></a>

## SChaosVDEnumFlagsMenu::UpdateEnumFlagValue

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 145 · function

```
void SChaosVDEnumFlagsMenu::UpdateEnumFlagValue(FEnumInfo FlagInfo)
```

AST · строки 145–151

```
148 Объявляет — TEnum CurrentValueCopy = CurrentValue.Get();
149 Вызывает Chaos::VisualDebugger::Utils::EnumAddToggleFlag(CurrentValueCopy, FlagInfo.Value)
150 Вызывает OnEnumSelectionChangedDelegate.ExecuteIfBound(CurrentValueCopy)
```

<a id="sym-122466"></a>

## SChaosVDEnumFlagsMenu::IsEnumFlagSet

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 154 · function

```
bool SChaosVDEnumFlagsMenu::IsEnumFlagSet(FEnumInfo FlagInfo) const
```

AST · строки 154–157

```
156 Возвращает EnumHasAnyFlags(CurrentValue.Get(), FlagInfo.Value)
```

<a id="sym-122467"></a>

## SChaosVDEnumFlagsMenu::IsEnumFlagEnabled

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDEnumFlagsMenu.h, строка 160 · function

```
bool SChaosVDEnumFlagsMenu::IsEnumFlagEnabled(TEnum FlagValue) const
```

AST · строки 160–163

```
162 Возвращает EnumValueEnabledDelegate.IsBound() ? EnumValueEnabledDelegate.Execute(FlagValue) : true
```

<a id="sym-122468"></a>

## SChaosVDMainTab::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 56 · function

```
SChaosVDMainTab::SLATE_BEGIN_ARGS(SChaosVDMainTab)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-122469"></a>

## SChaosVDMainTab::SLATE_ARGUMENT

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 57 · prototype

```
SChaosVDMainTab::SLATE_ARGUMENT(TSharedPtr<SDockTab>,OwnerTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-122470"></a>

## SChaosVDMainTab::BindUICommands

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 64 · prototype

```
void SChaosVDMainTab::BindUICommands(const TSharedRef<FUICommandList> & InGlobalUICommandsRef)
```

[Разбор связанной реализации](symbols-0121.md#sym-120990)

<a id="sym-122471"></a>

## SChaosVDMainTab::GetChaosVDEngineInstance

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 66 · function

```
TSharedRef<FChaosVDEngine> SChaosVDMainTab::GetChaosVDEngineInstance() const
```

Возвращает результат ChaosVDEngine.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает ChaosVDEngine.ToSharedRef()
```

<a id="sym-122472"></a>

## SChaosVDMainTab::GetScene

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 71 · prototype

```
TSharedPtr<FChaosVDScene> SChaosVDMainTab::GetScene()
```

[Разбор связанной реализации](symbols-0121.md#sym-120997)

<a id="sym-122473"></a>

## SChaosVDMainTab::GetTabSpawnerInstance

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 74 · prototype

```
TWeakPtr<TabType> SChaosVDMainTab::GetTabSpawnerInstance(FName TabID)
```

[Разбор связанной реализации](symbols-0123.md#sym-122537)

<a id="sym-122474"></a>

## SChaosVDMainTab::GetParentWidget

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 77 · function

```
TSharedRef<SWidget> SChaosVDMainTab::GetParentWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает AsShared()
```

<a id="sym-122475"></a>

## SChaosVDMainTab::BringToFront

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 82 · prototype

```
void SChaosVDMainTab::BringToFront()
```

[Разбор связанной реализации](symbols-0121.md#sym-120993)

<a id="sym-122476"></a>

## SChaosVDMainTab::GetTabManager

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 83 · function

```
TSharedPtr<FTabManager> SChaosVDMainTab::GetTabManager() const
```

AST · строки 83–86

```
85 Возвращает TabManager
```

<a id="sym-122477"></a>

## SChaosVDMainTab::OnToolkitHostingStarted

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 87 · prototype

```
void SChaosVDMainTab::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0121.md#sym-120994)

<a id="sym-122478"></a>

## SChaosVDMainTab::OnToolkitHostingFinished

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 88 · prototype

```
void SChaosVDMainTab::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0121.md#sym-120995)

<a id="sym-122479"></a>

## SChaosVDMainTab::GetWorld

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 89 · prototype

```
UWorld * SChaosVDMainTab::GetWorld() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120996)

<a id="sym-122480"></a>

## SChaosVDMainTab::GetEditorModeManager

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 90 · prototype

```
FEditorModeTools & SChaosVDMainTab::GetEditorModeManager() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120998)

<a id="sym-122481"></a>

## SChaosVDMainTab::GetCommonActions

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 92 · function

```
UTypedElementCommonActions * SChaosVDMainTab::GetCommonActions() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 92–95

```
94 Возвращает nullptr
```

<a id="sym-122482"></a>

## SChaosVDMainTab::GetStatusBarName

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 96 · function

```
FName SChaosVDMainTab::GetStatusBarName() const
```

AST · строки 96–96

```
96 Возвращает StatusBarID
```

<a id="sym-122483"></a>

## SChaosVDMainTab::OnActiveViewportChanged

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 97 · function

```
FOnActiveViewportChanged & SChaosVDMainTab::OnActiveViewportChanged()
```

Границы Ctags · строки 97–100

```
99 Возвращает ViewportChangedDelegate
```

<a id="sym-122484"></a>

## SChaosVDMainTab::FindComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 103 · prototype

```
TSharedPtr<FComponentVisualizer> SChaosVDMainTab::FindComponentVisualizer(UClass * ClassPtr)
```

[Разбор связанной реализации](symbols-0121.md#sym-120999)

<a id="sym-122485"></a>

## SChaosVDMainTab::FindComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 104 · prototype

```
TSharedPtr<FComponentVisualizer> SChaosVDMainTab::FindComponentVisualizer(FName ClassName)
```

[Разбор связанной реализации](symbols-0121.md#sym-121000)

<a id="sym-122486"></a>

## SChaosVDMainTab::GetAllComponentVisualizers

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 106 · function

```
TConstArrayView<TSharedPtr<FComponentVisualizer>> SChaosVDMainTab::GetAllComponentVisualizers()
```

AST · строки 106–109

```
108 Возвращает ComponentVisualizers
```

<a id="sym-122487"></a>

## SChaosVDMainTab::ConnectToLiveSession

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 112 · prototype

```
bool SChaosVDMainTab::ConnectToLiveSession(int32 SessionID,const FString & InSessionAddress,EChaosVDLoadRecordedDataMode LoadingMode) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121035)

Комментарий исходника

```
Connects to a live session using via the Unreal Trace Server and its Trace Store. This is a legacy option
```

<a id="sym-122488"></a>

## SChaosVDMainTab::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 115 · prototype

```
bool SChaosVDMainTab::ConnectToLiveSession_Direct(EChaosVDLoadRecordedDataMode LoadingMode) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121036)

<a id="sym-122489"></a>

## SChaosVDMainTab::ConnectToLiveSession_Direct

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 117 · prototype

```
bool SChaosVDMainTab::ConnectToLiveSession_Direct(FGuid RemoteSessionID,EChaosVDLoadRecordedDataMode LoadingMode) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121037)

<a id="sym-122490"></a>

## SChaosVDMainTab::ConnectToLiveSession_Relay

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 119 · prototype

```
bool SChaosVDMainTab::ConnectToLiveSession_Relay(FGuid RemoteSessionID,EChaosVDLoadRecordedDataMode LoadingMode) const
```

[Разбор связанной реализации](symbols-0122.md#sym-121038)

<a id="sym-122491"></a>

## SChaosVDMainTab::IsSupportedFile

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 126 · prototype

```
bool SChaosVDMainTab::IsSupportedFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0122.md#sym-121039)

Комментарий исходника

```
Evaluates a filename to determine if it is a supported filetype
@param InFilename Filename to evaluate
@return true if the file is supported
```

<a id="sym-122492"></a>

## SChaosVDMainTab::LoadCVDFile

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 133 · prototype

```
void SChaosVDMainTab::LoadCVDFile(const FString & InFilename,EChaosVDLoadRecordedDataMode LoadingMode)
```

[Разбор связанной реализации](symbols-0122.md#sym-121023)

Комментарий исходника

```
Load the provided file into the current CVD instance
@param InFilename Filename with path to load
@param LoadingMode Desired loading mode (Single source or multi source)
```

<a id="sym-122493"></a>

## SChaosVDMainTab::LoadCVDFiles

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 140 · prototype

```
void SChaosVDMainTab::LoadCVDFiles(TConstArrayView<FString> InFilenames,EChaosVDLoadRecordedDataMode LoadingMode)
```

[Разбор связанной реализации](symbols-0122.md#sym-121024)

Комментарий исходника

```
Load the provided files into the current CVD instance
@param InFilenames Array view of Filename with paths to load
@param LoadingMode Desired loading mode (Single source or multi source)
```

<a id="sym-122494"></a>

## SChaosVDMainTab::CreateDetailsView

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 142 · prototype

```
TSharedRef<IDetailsView> SChaosVDMainTab::CreateDetailsView(const FDetailsViewArgs & InDetailsViewArgs)
```

[Разбор связанной реализации](symbols-0122.md#sym-121025)

<a id="sym-122495"></a>

## SChaosVDMainTab::CreateStructureDetailsView

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 144 · prototype

```
TSharedRef<IStructureDetailsView> SChaosVDMainTab::CreateStructureDetailsView(const FDetailsViewArgs & InDetailsViewArgs,const FStructureDetailsViewArgs & InStructureDetailsViewArgs,const TSharedPtr<FStructOnScope> & InStructData=nullptr,const FText & CustomName=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0122.md#sym-121026)

<a id="sym-122496"></a>

## SChaosVDMainTab::ProccessKeyEventForPlaybackTrackSelector

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 145 · prototype

```
void SChaosVDMainTab::ProccessKeyEventForPlaybackTrackSelector(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0122.md#sym-121027)

<a id="sym-122497"></a>

## SChaosVDMainTab::GetGlobalUICommandList

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 147 · function

```
TSharedPtr<FUICommandList> SChaosVDMainTab::GetGlobalUICommandList() const
```

AST · строки 147–150

```
149 Возвращает GlobalCommandList
```

<a id="sym-122498"></a>

## SChaosVDMainTab::OnKeyDown

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 152 · prototype

```
FReply SChaosVDMainTab::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0122.md#sym-121028)

<a id="sym-122499"></a>

## SChaosVDMainTab::OnKeyUp

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 153 · prototype

```
FReply SChaosVDMainTab::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0122.md#sym-121029)

<a id="sym-122500"></a>

## SChaosVDMainTab::SupportsKeyboardFocus

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 155 · function

```
bool SChaosVDMainTab::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 155–158

```
157 Возвращает true
```

<a id="sym-122501"></a>

## SChaosVDMainTab::ShouldShowTracksKeyShortcuts

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 160 · prototype

```
bool SChaosVDMainTab::ShouldShowTracksKeyShortcuts()
```

[Разбор связанной реализации](symbols-0122.md#sym-121030)

<a id="sym-122502"></a>

## SChaosVDMainTab::RegisterTabSpawner

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 163 · prototype

```
void SChaosVDMainTab::RegisterTabSpawner(FName TabID)
```

[Разбор связанной реализации](symbols-0123.md#sym-122538)

<a id="sym-122503"></a>

## SChaosVDMainTab::RegisterComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 165 · prototype

```
void SChaosVDMainTab::RegisterComponentVisualizer(FName ClassName,const TSharedPtr<FComponentVisualizer> & Visualizer)
```

[Разбор связанной реализации](symbols-0122.md#sym-121001)

<a id="sym-122504"></a>

## SChaosVDMainTab::GetIndependentDetailsPanelManager

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 167 · prototype

```
const TSharedPtr<FChaosVDIndependentDetailsPanelManager> & SChaosVDMainTab::GetIndependentDetailsPanelManager()
```

[Разбор связанной реализации](symbols-0122.md#sym-121002)

<a id="sym-122505"></a>

## SChaosVDMainTab::Tick

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 169 · prototype

```
void SChaosVDMainTab::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0122.md#sym-121005)

<a id="sym-122506"></a>

## SChaosVDMainTab::GetRecordingControls

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 171 · function

```
TSharedPtr<FChaosVDRecordingControls> SChaosVDMainTab::GetRecordingControls()
```

AST · строки 171–174

```
173 Возвращает RecordingControls
```

<a id="sym-122507"></a>

## SChaosVDMainTab::AddViewportOverlayWidget

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 176 · prototype

```
void SChaosVDMainTab::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder,TSharedPtr<IAssetViewport> InViewport=nullptr)
```

[Разбор связанной реализации](symbols-0121.md#sym-120987)

<a id="sym-122508"></a>

## SChaosVDMainTab::ExtendMainToolbar

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 180 · prototype

```
void SChaosVDMainTab::ExtendMainToolbar()
```

[Разбор связанной реализации](symbols-0121.md#sym-120988)

<a id="sym-122509"></a>

## SChaosVDMainTab::ExtendStatusToolbar

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 181 · prototype

```
void SChaosVDMainTab::ExtendStatusToolbar()
```

[Разбор связанной реализации](symbols-0121.md#sym-120989)

<a id="sym-122510"></a>

## SChaosVDMainTab::CreateProcessingTraceDataNotification

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 183 · prototype

```
TSharedPtr<SNotificationItem> SChaosVDMainTab::CreateProcessingTraceDataNotification()
```

[Разбор связанной реализации](symbols-0122.md#sym-121006)

<a id="sym-122511"></a>

## SChaosVDMainTab::UpdateTraceProcessingNotificationUpdate

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 185 · prototype

```
void SChaosVDMainTab::UpdateTraceProcessingNotificationUpdate()
```

[Разбор связанной реализации](symbols-0122.md#sym-121003)

<a id="sym-122512"></a>

## SChaosVDMainTab::ShowTraceDataProcessingNotification

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 186 · prototype

```
void SChaosVDMainTab::ShowTraceDataProcessingNotification()
```

[Разбор связанной реализации](symbols-0122.md#sym-121007)

<a id="sym-122513"></a>

## SChaosVDMainTab::HideTraceDataProcessingNotification

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 187 · prototype

```
void SChaosVDMainTab::HideTraceDataProcessingNotification()
```

[Разбор связанной реализации](symbols-0122.md#sym-121008)

<a id="sym-122514"></a>

## SChaosVDMainTab::HandlePersistLayout

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 189 · prototype

```
void SChaosVDMainTab::HandlePersistLayout(const TSharedRef<FTabManager::FLayout> & InLayoutToSave)
```

[Разбор связанной реализации](symbols-0122.md#sym-121009)

<a id="sym-122515"></a>

## SChaosVDMainTab::HandlePostInitializationExtensionRegistered

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 191 · prototype

```
void SChaosVDMainTab::HandlePostInitializationExtensionRegistered(const TSharedRef<FChaosVDExtension> & NewExtension)
```

[Разбор связанной реализации](symbols-0122.md#sym-121010)

<a id="sym-122516"></a>

## SChaosVDMainTab::SetCustomPropertyLayouts

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 193 · prototype

```
void SChaosVDMainTab::SetCustomPropertyLayouts(IDetailsView * DetailsView)
```

[Разбор связанной реализации](symbols-0122.md#sym-121031)

<a id="sym-122517"></a>

## SChaosVDMainTab::SetUpDisableCPUThrottlingDelegate

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 195 · prototype

```
void SChaosVDMainTab::SetUpDisableCPUThrottlingDelegate()
```

[Разбор связанной реализации](symbols-0122.md#sym-121040)

<a id="sym-122518"></a>

## SChaosVDMainTab::CleanUpDisableCPUThrottlingDelegate

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 196 · prototype

```
void SChaosVDMainTab::CleanUpDisableCPUThrottlingDelegate() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121041)

<a id="sym-122519"></a>

## SChaosVDMainTab::CreateMainToolbarMenu

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 198 · prototype

```
void SChaosVDMainTab::CreateMainToolbarMenu()
```

[Разбор связанной реализации](symbols-0122.md#sym-121043)

<a id="sym-122520"></a>

## SChaosVDMainTab::AddSettingsMenu

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 199 · prototype

```
void SChaosVDMainTab::AddSettingsMenu()
```

[Разбор связанной реализации](symbols-0122.md#sym-121057)

<a id="sym-122521"></a>

## SChaosVDMainTab::HandleTabSpawned

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 201 · prototype

```
void SChaosVDMainTab::HandleTabSpawned(TSharedRef<SDockTab> Tab,FName TabID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121011)

<a id="sym-122522"></a>

## SChaosVDMainTab::HandleTabDestroyed

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 202 · prototype

```
void SChaosVDMainTab::HandleTabDestroyed(TSharedRef<SDockTab> Tab,FName TabID)
```

[Разбор связанной реализации](symbols-0122.md#sym-121012)

<a id="sym-122523"></a>

## SChaosVDMainTab::GenerateDefaultLayout

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 204 · prototype

```
TSharedRef<FTabManager::FLayout> SChaosVDMainTab::GenerateDefaultLayout()
```

[Разбор связанной реализации](symbols-0122.md#sym-121013)

<a id="sym-122524"></a>

## SChaosVDMainTab::ResetLayout

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 206 · prototype

```
void SChaosVDMainTab::ResetLayout()
```

[Разбор связанной реализации](symbols-0122.md#sym-121014)

<a id="sym-122525"></a>

## SChaosVDMainTab::CombineOpenSessions

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 208 · prototype

```
void SChaosVDMainTab::CombineOpenSessions()
```

[Разбор связанной реализации](symbols-0122.md#sym-121015)

<a id="sym-122526"></a>

## SChaosVDMainTab::GenerateMainWindowMenu

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 210 · prototype

```
void SChaosVDMainTab::GenerateMainWindowMenu()
```

[Разбор связанной реализации](symbols-0122.md#sym-121016)

<a id="sym-122527"></a>

## SChaosVDMainTab::GenerateRecentFilesMenu

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 211 · prototype

```
void SChaosVDMainTab::GenerateRecentFilesMenu(FMenuBuilder & MenuBuilder,UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0122.md#sym-121018)

<a id="sym-122528"></a>

## SChaosVDMainTab::BrowseAndOpenChaosVDRecording

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 213 · prototype

```
FReply SChaosVDMainTab::BrowseAndOpenChaosVDRecording()
```

[Разбор связанной реализации](symbols-0122.md#sym-121020)

<a id="sym-122529"></a>

## SChaosVDMainTab::CreateSimpleButton

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 215 · prototype

```
TSharedRef<SButton> SChaosVDMainTab::CreateSimpleButton(TFunction<FText ()> && GetTextDelegate,TFunction<FText ()> && ToolTipTextDelegate,const FSlateBrush * ButtonIcon,const UChaosVDMainToolbarMenuContext * MenuContext,const FOnClicked & InButtonClickedCallback)
```

[Разбор связанной реализации](symbols-0122.md#sym-121021)

<a id="sym-122530"></a>

## SChaosVDMainTab::GenerateMainToolbarWidget

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 217 · prototype

```
TSharedRef<SWidget> SChaosVDMainTab::GenerateMainToolbarWidget()
```

[Разбор связанной реализации](symbols-0122.md#sym-121022)

<a id="sym-122531"></a>

## SChaosVDMainTab::BrowseChaosVDRecordingFromFolder

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 219 · prototype

```
void SChaosVDMainTab::BrowseChaosVDRecordingFromFolder(FStringView FolderPath,EChaosVDLoadRecordedDataMode LoadingMode)
```

[Разбор связанной реализации](symbols-0122.md#sym-121034)

<a id="sym-122532"></a>

## SChaosVDMainTab::BrowseLiveSessionsFromTraceStore

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 221 · prototype

```
void SChaosVDMainTab::BrowseLiveSessionsFromTraceStore() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121060)

<a id="sym-122533"></a>

## SChaosVDMainTab::ShouldDisableCPUThrottling

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 223 · prototype

```
bool SChaosVDMainTab::ShouldDisableCPUThrottling() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121061)

<a id="sym-122534"></a>

## SChaosVDMainTab::HandleSessionConnectionClicked

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 250 · prototype

```
FReply SChaosVDMainTab::HandleSessionConnectionClicked()
```

[Разбор связанной реализации](symbols-0122.md#sym-121062)

<a id="sym-122535"></a>

## SChaosVDMainTab::HandleDisconnectSessionClicked

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 251 · prototype

```
void SChaosVDMainTab::HandleDisconnectSessionClicked()
```

[Разбор связанной реализации](symbols-0122.md#sym-121063)

<a id="sym-122536"></a>

## SChaosVDMainTab::GetDisconnectButtonText

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 252 · prototype

```
FText SChaosVDMainTab::GetDisconnectButtonText() const
```

[Разбор связанной реализации](symbols-0122.md#sym-121064)

<a id="sym-122537"></a>

## SChaosVDMainTab::GetTabSpawnerInstance

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 269 · function

```
TWeakPtr<TabType> SChaosVDMainTab::GetTabSpawnerInstance(FName TabID)
```

AST · строки 269–277

```
271 Если (TSharedPtr<FChaosVDTabSpawnerBase>* TabSpawnerPtrPtr = TabSpawnersByIDMap.Find(TabID))
273   Возвращает StaticCastSharedPtr<TabType>(*TabSpawnerPtrPtr)
276 Возвращает nullptr
```

<a id="sym-122538"></a>

## SChaosVDMainTab::RegisterTabSpawner

Plugins/ChaosVD/Source/ChaosVD/Public/Widgets/SChaosVDMainTab.h, строка 280 · function

```
void SChaosVDMainTab::RegisterTabSpawner(FName TabID)
```

AST · строки 280–291

```
282 Операция — static_assert(std::is_base_of_v<FChaosVDTabSpawnerBase, TabType> , "SChaosVDMainTab::RegisterTabSpawner Only supports FChaosVDTabSpawnerBase based spawners");
284 Если (!TabSpawnersByIDMap.Contains(TabID))
286   Объявляет — TSharedPtr<TabType> TabSpawner = MakeShared<TabType>(TabID, TabManager, StaticCastWeakPtr<SChaosVDMainTab>(AsWeak()));
287   Вызывает TabSpawner->OnTabSpawned().AddRaw(this, &SChaosVDMainTab::HandleTabSpawned, TabID)
288   Вызывает TabSpawner->OnTabDestroyed().AddRaw(this, &SChaosVDMainTab::HandleTabDestroyed, TabID)
289   Вызывает TabSpawnersByIDMap.Add(TabID, TabSpawner)
```

<a id="sym-122539"></a>

## IMPLEMENT_MODULE

Plugins/ChaosVD/Source/ChaosVDBlueprint/Private/ChaosVDRuntimeBlueprintLibrary.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ChaosVDBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-122540"></a>

## UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawBox

Plugins/ChaosVD/Source/ChaosVDBlueprint/Private/ChaosVDRuntimeBlueprintLibrary.cpp, строка 14 · function

```
void UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawBox(const UObject * WorldContext,const FBox & InBox,FName Tag,FLinearColor Color)
```

AST · строки 14–17

```
16 Вызывает CVD_TRACE_DEBUG_DRAW_BOX(InBox, Tag, Color.ToFColorSRGB(), WorldContext ? CVD_TRACE_GET_SOLVER_ID_FROM_WORLD(WorldContext->GetWorld()) : INDEX_NONE)
```

<a id="sym-122541"></a>

## UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawLine

Plugins/ChaosVD/Source/ChaosVDBlueprint/Private/ChaosVDRuntimeBlueprintLibrary.cpp, строка 19 · function

```
void UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawLine(const UObject * WorldContext,const FVector & InStartLocation,const FVector & InEndLocation,FName Tag,FLinearColor Color)
```

AST · строки 19–22

```
21 Вызывает CVD_TRACE_DEBUG_DRAW_LINE(InStartLocation, InEndLocation, Tag, Color.ToFColorSRGB(), WorldContext ? CVD_TRACE_GET_SOLVER_ID_FROM_WORLD(WorldContext->GetWorld()) : INDEX_NONE)
```

<a id="sym-122542"></a>

## UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawVector

Plugins/ChaosVD/Source/ChaosVDBlueprint/Private/ChaosVDRuntimeBlueprintLibrary.cpp, строка 24 · function

```
void UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawVector(const UObject * WorldContext,const FVector & InStartLocation,const FVector & InVector,FName Tag,FLinearColor Color)
```

AST · строки 24–27

```
26 Вызывает CVD_TRACE_DEBUG_DRAW_VECTOR(InStartLocation, InVector, Tag, Color.ToFColorSRGB(), WorldContext ? CVD_TRACE_GET_SOLVER_ID_FROM_WORLD(WorldContext->GetWorld()) : INDEX_NONE)
```

<a id="sym-122543"></a>

## UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawSphere

Plugins/ChaosVD/Source/ChaosVDBlueprint/Private/ChaosVDRuntimeBlueprintLibrary.cpp, строка 29 · function

```
void UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawSphere(const UObject * WorldContext,const FVector & InCenter,float Radius,FName Tag,FLinearColor Color)
```

AST · строки 29–32

```
31 Вызывает CVD_TRACE_DEBUG_DRAW_SPHERE(InCenter, Radius, Tag, Color.ToFColorSRGB(), WorldContext ? CVD_TRACE_GET_SOLVER_ID_FROM_WORLD(WorldContext->GetWorld()) : INDEX_NONE)
```

<a id="sym-122544"></a>

## UChaosVDRuntimeBlueprintLibrary::SetTraceRelevancyVolume

Plugins/ChaosVD/Source/ChaosVDBlueprint/Private/ChaosVDRuntimeBlueprintLibrary.cpp, строка 34 · function

```
void UChaosVDRuntimeBlueprintLibrary::SetTraceRelevancyVolume(const UObject * WorldContext,const FBox & RelevancyVolume)
```

Передаёт управление CVD_SET_RELEVANCY_VOLUME с аргументами RelevancyVolume. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает CVD_SET_RELEVANCY_VOLUME(RelevancyVolume)
```

<a id="sym-122545"></a>

## UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawBox

Plugins/ChaosVD/Source/ChaosVDBlueprint/Public/ChaosVDRuntimeBlueprintLibrary.h, строка 17 · prototype

```
void UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawBox(const UObject * WorldContext,const FBox & InBox,FName Tag=NAME_None,FLinearColor Color=FLinearColor::Blue)
```

[Разбор связанной реализации](symbols-0123.md#sym-122540)

<a id="sym-122546"></a>

## UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawLine

Plugins/ChaosVD/Source/ChaosVDBlueprint/Public/ChaosVDRuntimeBlueprintLibrary.h, строка 20 · prototype

```
void UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawLine(const UObject * WorldContext,const FVector & InStartLocation,const FVector & InEndLocation,FName Tag=NAME_None,FLinearColor Color=FLinearColor::Blue)
```

[Разбор связанной реализации](symbols-0123.md#sym-122541)

<a id="sym-122547"></a>

## UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawVector

Plugins/ChaosVD/Source/ChaosVDBlueprint/Public/ChaosVDRuntimeBlueprintLibrary.h, строка 23 · prototype

```
void UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawVector(const UObject * WorldContext,const FVector & InStartLocation,const FVector & InVector,FName Tag=NAME_None,FLinearColor Color=FLinearColor::Blue)
```

[Разбор связанной реализации](symbols-0123.md#sym-122542)

<a id="sym-122548"></a>

## UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawSphere

Plugins/ChaosVD/Source/ChaosVDBlueprint/Public/ChaosVDRuntimeBlueprintLibrary.h, строка 26 · prototype

```
void UChaosVDRuntimeBlueprintLibrary::RecordDebugDrawSphere(const UObject * WorldContext,const FVector & InCenter,float Radius,FName Tag=NAME_None,FLinearColor Color=FLinearColor::Blue)
```

[Разбор связанной реализации](symbols-0123.md#sym-122543)

<a id="sym-122549"></a>

## UChaosVDRuntimeBlueprintLibrary::SetTraceRelevancyVolume

Plugins/ChaosVD/Source/ChaosVDBlueprint/Public/ChaosVDRuntimeBlueprintLibrary.h, строка 29 · prototype

```
void UChaosVDRuntimeBlueprintLibrary::SetTraceRelevancyVolume(const UObject * WorldContext,const FBox & RelevancyVolume)
```

[Разбор связанной реализации](symbols-0123.md#sym-122544)

<a id="sym-122550"></a>

## FChaosVDAccelerationStructuresExtension::FChaosVDAccelerationStructuresExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/ChaosVDAccelerationStructuresExtension.cpp, строка 10 · function

```
FChaosVDAccelerationStructuresExtension::FChaosVDAccelerationStructuresExtension()
```

AST · строки 10–15

```
10 Инициализирует — : FChaosVDExtension()
12 Вызывает DataComponentsClasses.Add(UChaosVDGTAccelerationStructuresDataComponent::StaticClass())
14 Записывает в ExtensionName значение FName(TEXT("FChaosVDAccelerationStructuresExtension"))
```

<a id="sym-122551"></a>

## FChaosVDAccelerationStructuresExtension::~FChaosVDAccelerationStructuresExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/ChaosVDAccelerationStructuresExtension.cpp, строка 17 · function

```
FChaosVDAccelerationStructuresExtension::~FChaosVDAccelerationStructuresExtension()
```

Передаёт управление DataComponentsClasses.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает DataComponentsClasses.Reset()
```

<a id="sym-122552"></a>

## FChaosVDAccelerationStructuresExtension::RegisterDataProcessorsInstancesForProvider

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/ChaosVDAccelerationStructuresExtension.cpp, строка 22 · function

```
void FChaosVDAccelerationStructuresExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

AST · строки 22–30

```
24 Вызывает FChaosVDExtension::RegisterDataProcessorsInstancesForProvider(InTraceProvider)
26 Объявляет — TSharedPtr<FChaosVDAABBTreeDataProcessor> AABBTreeDataProcessor = MakeShared<FChaosVDAABBTreeDataProcessor>();
27 Вызывает AABBTreeDataProcessor->SetTraceProvider(InTraceProvider)
28 Вызывает InTraceProvider->RegisterDataProcessor(AABBTreeDataProcessor)
```

<a id="sym-122553"></a>

## FChaosVDAccelerationStructuresExtension::GetSolverDataComponentsClasses

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/ChaosVDAccelerationStructuresExtension.cpp, строка 32 · function

```
TConstArrayView<TSubclassOf<UActorComponent>> FChaosVDAccelerationStructuresExtension::GetSolverDataComponentsClasses()
```

AST · строки 32–35

```
34 Возвращает DataComponentsClasses
```

<a id="sym-122554"></a>

## FChaosVDAccelerationStructuresExtension::RegisterComponentVisualizers

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/ChaosVDAccelerationStructuresExtension.cpp, строка 37 · function

```
void FChaosVDAccelerationStructuresExtension::RegisterComponentVisualizers(const TSharedRef<SChaosVDMainTab> & InCVDToolKit)
```

AST · строки 37–42

```
39 Вызывает FChaosVDExtension::RegisterComponentVisualizers(InCVDToolKit)
41 Вызывает InCVDToolKit->RegisterComponentVisualizer(UChaosVDGTAccelerationStructuresDataComponent::StaticClass()->GetFName(), MakeShared<FChaosVDGTAccelerationStructureDataComponentVisualizer>())
```

<a id="sym-122555"></a>

## FChaosVDAccelerationStructuresExtension::FChaosVDAccelerationStructuresExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/ChaosVDAccelerationStructuresExtension.h, строка 18 · prototype

```
FChaosVDAccelerationStructuresExtension::FChaosVDAccelerationStructuresExtension()
```

[Разбор связанной реализации](symbols-0123.md#sym-122550)

<a id="sym-122556"></a>

## FChaosVDAccelerationStructuresExtension::RegisterDataProcessorsInstancesForProvider

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/ChaosVDAccelerationStructuresExtension.h, строка 21 · prototype

```
void FChaosVDAccelerationStructuresExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

[Разбор связанной реализации](symbols-0123.md#sym-122552)

<a id="sym-122557"></a>

## FChaosVDAccelerationStructuresExtension::GetSolverDataComponentsClasses

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/ChaosVDAccelerationStructuresExtension.h, строка 22 · prototype

```
TConstArrayView<TSubclassOf<UActorComponent>> FChaosVDAccelerationStructuresExtension::GetSolverDataComponentsClasses()
```

[Разбор связанной реализации](symbols-0123.md#sym-122553)

<a id="sym-122558"></a>

## FChaosVDAccelerationStructuresExtension::RegisterComponentVisualizers

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/ChaosVDAccelerationStructuresExtension.h, строка 23 · prototype

```
void FChaosVDAccelerationStructuresExtension::RegisterComponentVisualizers(const TSharedRef<SChaosVDMainTab> & InCVDToolKit)
```

[Разбор связанной реализации](symbols-0123.md#sym-122554)

<a id="sym-122559"></a>

## UChaosVDGTAccelerationStructuresDataComponent::UChaosVDGTAccelerationStructuresDataComponent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Components/ChaosVDGTAccelerationStructuresDataComponent.cpp, строка 10 · function

```
UChaosVDGTAccelerationStructuresDataComponent::UChaosVDGTAccelerationStructuresDataComponent()
```

AST · строки 10–16

```
12 Записывает в PrimaryComponentTick.bCanEverTick значение false
14 Вызывает SetCanEverAffectNavigation(false)
15 Записывает в bNavigationRelevant значение false
```

<a id="sym-122560"></a>

## UChaosVDGTAccelerationStructuresDataComponent::UpdateAABBTreeData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Components/ChaosVDGTAccelerationStructuresDataComponent.cpp, строка 18 · function

```
void UChaosVDGTAccelerationStructuresDataComponent::UpdateAABBTreeData(TConstArrayView<TSharedPtr<FChaosVDAABBTreeDataWrapper>> AABBTreeDataView)
```

AST · строки 18–22

```
20 Вызывает RecordedABBTreeData.Reset(AABBTreeDataView.Num())
21 Вызывает Algo::Copy(AABBTreeDataView, RecordedABBTreeData)
```

<a id="sym-122561"></a>

## UChaosVDGTAccelerationStructuresDataComponent::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Components/ChaosVDGTAccelerationStructuresDataComponent.cpp, строка 24 · function

```
void UChaosVDGTAccelerationStructuresDataComponent::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

AST · строки 24–33

```
26 Если (TSharedPtr<FChaosVDAccelerationStructureContainer> AABBTreeDataContainer = InGameFrameData.GetCustomDataHandler().GetData<FChaosVDAccelerationStructureContainer>())
28   Если (const TArray<TSharedPtr<FChaosVDAABBTreeDataWrapper>>* RecordedAABBTreesData = AABBTreeDataContainer->RecordedAABBTreesBySolverID.Find(SolverID))
30     Вызывает UpdateAABBTreeData(*RecordedAABBTreesData)
```

<a id="sym-122562"></a>

## UChaosVDGTAccelerationStructuresDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Components/ChaosVDGTAccelerationStructuresDataComponent.cpp, строка 35 · function

```
void UChaosVDGTAccelerationStructuresDataComponent::ClearData()
```

Передаёт управление RecordedABBTreeData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает RecordedABBTreeData.Reset()
```

<a id="sym-122563"></a>

## UChaosVDGTAccelerationStructuresDataComponent::UChaosVDGTAccelerationStructuresDataComponent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Components/ChaosVDGTAccelerationStructuresDataComponent.h, строка 18 · prototype

```
UChaosVDGTAccelerationStructuresDataComponent::UChaosVDGTAccelerationStructuresDataComponent()
```

[Разбор связанной реализации](symbols-0123.md#sym-122559)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-122564"></a>

## UChaosVDGTAccelerationStructuresDataComponent::UpdateAABBTreeData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Components/ChaosVDGTAccelerationStructuresDataComponent.h, строка 20 · prototype

```
void UChaosVDGTAccelerationStructuresDataComponent::UpdateAABBTreeData(TConstArrayView<TSharedPtr<FChaosVDAABBTreeDataWrapper>> AABBTreeDataView)
```

[Разбор связанной реализации](symbols-0123.md#sym-122560)

<a id="sym-122565"></a>

## UChaosVDGTAccelerationStructuresDataComponent::GetAABBTreeData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Components/ChaosVDGTAccelerationStructuresDataComponent.h, строка 22 · function

```
TConstArrayView<TSharedPtr<FChaosVDAABBTreeDataWrapper>> UChaosVDGTAccelerationStructuresDataComponent::GetAABBTreeData() const
```

AST · строки 22–22

```
22 Возвращает RecordedABBTreeData
```

<a id="sym-122566"></a>

## UChaosVDGTAccelerationStructuresDataComponent::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Components/ChaosVDGTAccelerationStructuresDataComponent.h, строка 24 · prototype

```
void UChaosVDGTAccelerationStructuresDataComponent::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122561)

<a id="sym-122567"></a>

## UChaosVDGTAccelerationStructuresDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Components/ChaosVDGTAccelerationStructuresDataComponent.h, строка 26 · prototype

```
void UChaosVDGTAccelerationStructuresDataComponent::ClearData()
```

[Разбор связанной реализации](symbols-0123.md#sym-122562)

<a id="sym-122568"></a>

## UChaosVDAccelerationStructureVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Settings/ChaosVDAccelerationStructureVisualizationSettings.cpp, строка 11 · function

```
void UChaosVDAccelerationStructureVisualizationSettings::SetDataVisualizationFlags(EChaosVDAccelerationStructureDataVisualizationFlags NewFlags)
```

AST · строки 11–18

```
13 Если (UChaosVDAccelerationStructureVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDAccelerationStructureVisualizationSettings>())
15   Записывает в Settings->AccelerationStructureDataVisualizationFlags значение static_cast<uint32>(NewFlags)
16   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-122569"></a>

## UChaosVDAccelerationStructureVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Settings/ChaosVDAccelerationStructureVisualizationSettings.cpp, строка 20 · function

```
EChaosVDAccelerationStructureDataVisualizationFlags UChaosVDAccelerationStructureVisualizationSettings::GetDataVisualizationFlags()
```

AST · строки 20–28

```
22 Если (UChaosVDAccelerationStructureVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDAccelerationStructureVisualizationSettings>())
24   Возвращает static_cast<EChaosVDAccelerationStructureDataVisualizationFlags>(Settings->AccelerationStructureDataVisualizationFlags)
27 Возвращает EChaosVDAccelerationStructureDataVisualizationFlags::None
```

<a id="sym-122570"></a>

## UChaosVDAccelerationStructureVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Settings/ChaosVDAccelerationStructureVisualizationSettings.cpp, строка 30 · function

```
bool UChaosVDAccelerationStructureVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Возвращает результат Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI с аргументами Flag, AccelerationStructureDataVisualizationFlags, EChaosVDAccelerationStructureDataVisualizationFlags::EnableDraw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(Flag, AccelerationStructureDataVisualizationFlags, EChaosVDAccelerationStructureDataVisualizationFlags::EnableDraw)
```

<a id="sym-122571"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Settings/ChaosVDAccelerationStructureVisualizationSettings.h, строка 34 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDAccelerationStructureDataVisualizationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-122572"></a>

## UChaosVDAccelerationStructureVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Settings/ChaosVDAccelerationStructureVisualizationSettings.h, строка 53 · prototype

```
void UChaosVDAccelerationStructureVisualizationSettings::SetDataVisualizationFlags(EChaosVDAccelerationStructureDataVisualizationFlags NewFlags)
```

[Разбор связанной реализации](symbols-0123.md#sym-122568)

<a id="sym-122573"></a>

## UChaosVDAccelerationStructureVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Settings/ChaosVDAccelerationStructureVisualizationSettings.h, строка 54 · prototype

```
EChaosVDAccelerationStructureDataVisualizationFlags UChaosVDAccelerationStructureVisualizationSettings::GetDataVisualizationFlags()
```

[Разбор связанной реализации](symbols-0123.md#sym-122569)

<a id="sym-122574"></a>

## UChaosVDAccelerationStructureVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Settings/ChaosVDAccelerationStructureVisualizationSettings.h, строка 56 · prototype

```
bool UChaosVDAccelerationStructureVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0123.md#sym-122570)

<a id="sym-122575"></a>

## Chaos::VisualDebugger::Utils::CalculateAABBTreeDepth

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Trace/ChaosVDAABBTreeDataProcessor.cpp, строка 9 · function

```
int32 Chaos::VisualDebugger::Utils::CalculateAABBTreeDepth(const TSharedRef<FChaosVDAABBTreeDataWrapper> & InTree,int32 StartNodeIndex,int32 CurrentDepth=0)
```

AST · строки 9–32

```
11 Если (InTree->Nodes.IsEmpty() || (!InTree->Nodes.IsValidIndex(StartNodeIndex)))
13   Возвращает 0
16 Если (InTree->Nodes[StartNodeIndex].bLeaf)
18   Возвращает 0
21 Объявляет — int32 LeftDepth = CalculateAABBTreeDepth(InTree, InTree->Nodes[StartNodeIndex].ChildrenNodes[0]);
22 Объявляет — int32 RightDepth = CalculateAABBTreeDepth(InTree, InTree->Nodes[StartNodeIndex].ChildrenNodes[1]);
24 Если (LeftDepth > RightDepth)
26   Возвращает LeftDepth + 1
28 Иначе
30   Возвращает RightDepth + 1
```

<a id="sym-122576"></a>

## FChaosVDAABBTreeDataProcessor::FChaosVDAABBTreeDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Trace/ChaosVDAABBTreeDataProcessor.cpp, строка 35 · function

```
FChaosVDAABBTreeDataProcessor::FChaosVDAABBTreeDataProcessor()
```

AST · строки 35–37

```
35 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDAABBTreeDataWrapper::WrapperTypeName)
36 Пустое тело функции.
```

<a id="sym-122577"></a>

## FChaosVDAABBTreeDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Trace/ChaosVDAABBTreeDataProcessor.cpp, строка 39 · function

```
bool FChaosVDAABBTreeDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 39–70

```
41 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
43 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
44 Если (!ensure(ProviderSharedPtr.IsValid()))
46   Возвращает false
49 Объявляет — const TSharedPtr<FChaosVDAABBTreeDataWrapper> AABBTreeData = MakeShared<FChaosVDAABBTreeDataWrapper>();
50 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *AABBTreeData, ProviderSharedPtr.ToSharedRef());
52 Если (bSuccess)
54   Если (TSharedPtr<FChaosVDGameFrameData> CurrentFrameData = ProviderSharedPtr->GetCurrentGameFrame().Pin())
56     Записывает в AABBTreeData->SolverId значение ProviderSharedPtr->GetRemappedSolverID(AABBTreeData->SolverId)
58     Записывает в AABBTreeData->TreeDepth значение Chaos::VisualDebugger::Utils::CalculateAABBTreeDepth(AABBTreeData.ToSharedRef(), AABBTreeData->GetCorrectedRootNodeIndex())
60     Если (TSharedPtr<FChaosVDAccelerationStructureContainer> AABBTreeDataContainer = CurrentFrameData->GetCustomDataHandler().GetOrAddDefaultData<FChaosVDAccelerationStructureContainer>())
62       Объявляет — TArray<TSharedPtr<FChaosVDAABBTreeDataWrapper>>& ABBTrees = AABBTreeDataContainer->RecordedAABBTreesBySolverID.FindOrAdd(AABBTreeData->SolverId);
63       Вызывает ABBTrees.Add(AABBTreeData)
64       Вызывает CurrentFrameData->MarkDirty()
69 Возвращает bSuccess
```

<a id="sym-122578"></a>

## FChaosVDAABBTreeDataProcessor::FChaosVDAABBTreeDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Trace/ChaosVDAABBTreeDataProcessor.h, строка 12 · prototype

```
FChaosVDAABBTreeDataProcessor::FChaosVDAABBTreeDataProcessor()
```

[Разбор связанной реализации](symbols-0123.md#sym-122576)

<a id="sym-122579"></a>

## FChaosVDAABBTreeDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Trace/ChaosVDAABBTreeDataProcessor.h, строка 14 · prototype

```
bool FChaosVDAABBTreeDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122577)

<a id="sym-122580"></a>

## Chaos::VisualDebugger::Utils::DrawFBoxAtLocation

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 22 · function

```
void Chaos::VisualDebugger::Utils::DrawFBoxAtLocation(FPrimitiveDrawInterface * PDI,const FBox & InBox,FColor Color,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 22–32

```
24 Объявляет — FVector Center;
25 Объявляет — FVector Extents;
26 Вызывает InBox.GetCenterAndExtents(Center, Extents)
28 Объявляет — FTransform LocationTransform;
29 Вызывает LocationTransform.SetLocation(Center)
31 Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, Extents, Color, LocationTransform, FText::GetEmpty(), DepthPriority, Thickness)
```

<a id="sym-122581"></a>

## Chaos::VisualDebugger::Utils::DrawBoxAtLocation

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 34 · function

```
void Chaos::VisualDebugger::Utils::DrawBoxAtLocation(FPrimitiveDrawInterface * PDI,const FVector & Center,const FVector & Extents,FColor Color,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 34–40

```
36 Объявляет — FTransform LocationTransform;
37 Вызывает LocationTransform.SetLocation(Center)
39 Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, Extents, Color, LocationTransform, FText::GetEmpty(), DepthPriority, Thickness)
```

<a id="sym-122582"></a>

## FChaosVDGTAccelerationStructureSelectionHandle::IsSelected

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 43 · function

```
bool FChaosVDGTAccelerationStructureSelectionHandle::IsSelected()
```

AST · строки 43–60

```
46 Если (bool bIsPrimaryDataSelected = FChaosVDSolverDataSelectionHandle::IsSelected())
48   Если (TSharedPtr<FChaosVDSolverDataSelection> OwnerPtr = Owner.Pin())
50     Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> CurrentSelectedDataHandle = OwnerPtr->GetCurrentSelectionHandle();
52     Объявляет — FChaosVDAABBTreeSelectionContext* CurrentSelectionContext = CurrentSelectedDataHandle->GetContextData<FChaosVDAABBTreeSelectionContext>();
53     Объявляет — FChaosVDAABBTreeSelectionContext* HandleSelectionContext = GetContextData<FChaosVDAABBTreeSelectionContext>();
55     Возвращает CurrentSelectionContext && HandleSelectionContext && (*CurrentSelectionContext) == (*HandleSelectionContext)
59 Возвращает false
```

<a id="sym-122583"></a>

## FChaosVDGTAccelerationStructureSelectionHandle::CreateStructViewForDetailsPanelIfNeeded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 62 · function

```
void FChaosVDGTAccelerationStructureSelectionHandle::CreateStructViewForDetailsPanelIfNeeded()
```

AST · строки 62–83

```
64 Если (StructDataView)
66   Завершает вызов без значения
69 Записывает в StructDataView значение MakeShared<FChaosVDSelectionMultipleView>()
71 Если (FChaosVDAABBTreeDataWrapper* TreeData = GetData<FChaosVDAABBTreeDataWrapper>())
73   Вызывает StructDataView->AddData(TreeData)
76 Если (FChaosVDAABBTreeSelectionContext* SelectionContext = GetContextData<FChaosVDAABBTreeSelectionContext>())
78   Вызывает StructDataView->AddData(const_cast<FChaosVDAABBTreeNodeDataWrapper*>(SelectionContext->NodeData))
79   Вызывает StructDataView->AddData(const_cast<FChaosVDAABBTreeLeafDataWrapper*>(SelectionContext->LeafData))
82 Записывает в StructDataViewStructOnScope значение MakeShared<FStructOnScope>(FChaosVDSelectionMultipleView::StaticStruct(), reinterpret_cast<uint8*>(StructDataView.Get()))
```

<a id="sym-122584"></a>

## FChaosVDGTAccelerationStructureSelectionHandle::GetCustomDataReadOnlyStructViewForDetails

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 85 · function

```
TSharedPtr<FStructOnScope> FChaosVDGTAccelerationStructureSelectionHandle::GetCustomDataReadOnlyStructViewForDetails()
```

AST · строки 85–91

```
88 Вызывает CreateStructViewForDetailsPanelIfNeeded()
90 Возвращает StructDataViewStructOnScope
```

<a id="sym-122585"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::FChaosVDGTAccelerationStructureDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 93 · function

```
FChaosVDGTAccelerationStructureDataComponentVisualizer::FChaosVDGTAccelerationStructureDataComponentVisualizer()
```

AST · строки 93–97

```
95 Вызывает RegisterVisualizerMenus()
96 Записывает в InspectorTabID значение FChaosVDTabID::DetailsPanel
```

<a id="sym-122586"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 99 · function

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::RegisterVisualizerMenus()
```

AST · строки 99–111

```
101 Объявляет — FName MenuSection("AccelerationStructureDataVisualization.Show");
102 Объявляет — FText MenuSectionLabel = LOCTEXT("AccelerationStructureDataShowMenuLabel", "Acceleration Structure Data Visualization");
103 Объявляет — FText FlagsMenuLabel = LOCTEXT("AccelerationStructureDataFlagsMenuLabel", "Acceleration Structure Data Flags");
104 Объявляет — FText FlagsMenuTooltip = LOCTEXT("AccelerationStructureDataFlagsMenuToolTip", "Set of flags to enable/disable visibility of specific types of acceleration structure data");
105 Объявляет — FSlateIcon FlagsMenuIcon = FSlateIcon(FChaosVDStyle::Get().GetStyleSetName(), TEXT("SceneQueriesInspectorIcon"));
107 Объявляет — FText SettingsMenuLabel = LOCTEXT("AccelerationStructureSettingsMenuLabel", "Acceleration Structure Visualization Settings");
108 Объявляет — FText SettingsMenuTooltip = LOCTEXT("AccelerationStructureSettingsMenuToolTip", "Options to change how the recorded acceleration structure data is debug drawn");
110 Вызывает CreateGenericVisualizerMenu<UChaosVDAccelerationStructureVisualizationSettings, EChaosVDAccelerationStructureDataVisualizationFlags>(FName("ChaosVDViewportToolbarBase.Show"), MenuSection, MenuSectionLabel, FlagsMenuLabel, FlagsMenuTooltip, FlagsMenuIcon, SettingsMenuLabel, SettingsMenuTooltip)
```

<a id="sym-122587"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 113 · function

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 113–171

```
115 Объявляет — const UChaosVDGTAccelerationStructuresDataComponent* DataComponent = Cast<UChaosVDGTAccelerationStructuresDataComponent>(Component);
116 Если (!DataComponent)
118   Завершает вызов без значения
121 Объявляет — AChaosVDDataContainerBaseActor* DataInfoActor = Cast<AChaosVDDataContainerBaseActor>(Component->GetOwner());
122 Если (!DataInfoActor)
124   Завершает вызов без значения
127 Если (!DataInfoActor->IsVisible())
129   Завершает вызов без значения
132 Объявляет — const TSharedPtr<FChaosVDScene> CVDScene = DataInfoActor->GetScene().Pin();
133 Если (!CVDScene)
135   Завершает вызов без значения
138 Объявляет — FChaosGTAccelerationStructureVisualizationDataContext VisualizationContext;
139 Записывает в VisualizationContext.CVDScene значение CVDScene
140 Записывает в VisualizationContext.SpaceTransform значение DataInfoActor->GetSimulationTransform()
141 Записывает в VisualizationContext.SolverDataSelectionObject значение CVDScene->GetSolverDataSelectionObject().Pin()
142 Записывает в VisualizationContext.DataComponent значение DataComponent
144 Если (const UChaosVDAccelerationStructureVisualizationSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDAccelerationStructureVisualizationSettings>())
146   Записывает в VisualizationContext.VisualizationFlags значение static_cast<uint32>(UChaosVDAccelerationStructureVisualizationSettings::GetDataVisualizationFlags())
147   Записывает в VisualizationContext.DebugDrawSettings значение EditorSettings
148   Записывает в VisualizationContext.DepthPriority значение EditorSettings->DepthPriority
151 Если (!VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::EnableDraw))
153   Завершает вызов без значения
156 Объявляет — TConstArrayView<TSharedPtr<FChaosVDAABBTreeDataWrapper>> RecordedAABBTrees = DataComponent->GetAABBTreeData();
158 Перебор — for (const TSharedPtr<FChaosVDAABBTreeDataWrapper>& AABBTreeDataWrapper : RecordedAABBTrees)
160   Если (AABBTreeDataWrapper)
162     Объявляет — const bool bCanDrawTree = (AABBTreeDataWrapper->bDynamicTree && VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawDynamicTrees)) || (!AABBTreeDataWrapper->bDynamicTree && VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawStaticTrees));
165     Если (bCanDrawTree)
167       Вызывает DrawAABBTree(View, PDI, VisualizationContext, AABBTreeDataWrapper.ToSharedRef())
```

<a id="sym-122588"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 173 · function

```
bool FChaosVDGTAccelerationStructureDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

AST · строки 173–178

```
175 Возвращает VisProxy.DataSelectionHandle && (VisProxy.DataSelectionHandle->IsA<FChaosVDAABBTreeDataWrapper>() || VisProxy.DataSelectionHandle->IsA<FChaosVDAABBTreeNodeDataWrapper>() || VisProxy.DataSelectionHandle->IsA<FChaosVDAABBTreeLeafDataWrapper>())
```

<a id="sym-122589"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTree

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 180 · function

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTree(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosGTAccelerationStructureVisualizationDataContext & VisualizationContext,const TSharedRef<FChaosVDAABBTreeDataWrapper> & AABBTreeData)
```

AST · строки 180–193

```
182 Объявляет — const UChaosVDAccelerationStructureVisualizationSettings* Settings = Cast<const UChaosVDAccelerationStructureVisualizationSettings>(VisualizationContext.DebugDrawSettings);
183 Если (!ensure(Settings))
185   Завершает вызов без значения
188 Объявляет — int32 RootNodeIndex = AABBTreeData->GetCorrectedRootNodeIndex();
189 Если (AABBTreeData->Nodes.Num() > 0 && AABBTreeData->Nodes.IsValidIndex(RootNodeIndex))
191   Вызывает DrawAABBTreeNode(View, PDI, VisualizationContext, AABBTreeData, AABBTreeData->Nodes[RootNodeIndex], Settings->BaseThickness)
```

<a id="sym-122590"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeNode

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 195 · function

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeNode(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosGTAccelerationStructureVisualizationDataContext & VisualizationContext,const TSharedRef<FChaosVDAABBTreeDataWrapper> & AABBTreeData,const FChaosVDAABBTreeNodeDataWrapper & AABBTreeNodeData,float Thickness,int32 CurrentTreeLevel)
```

AST · строки 195–319

```
197 Объявляет — const bool bCanDrawNodeData = VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawNodesBounds | EChaosVDAccelerationStructureDataVisualizationFlags::DrawBranches);
198 Объявляет — const bool bCanDrawLeavesData = VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawLeavesBounds | EChaosVDAccelerationStructureDataVisualizationFlags::DrawLeavesElementBounds | EChaosVDAccelerationStructureDataVisualizationFlags::DrawLeavesElementConnections);
200 Если (!bCanDrawNodeData && !bCanDrawLeavesData)
202   Завершает вызов без значения
205 Если (AABBTreeNodeData.bLeaf)
207   Если (bCanDrawLeavesData)
209     Перебор — for (int32 ChildIndex : AABBTreeNodeData.ChildrenNodes)
211       Если (AABBTreeData->TreeArrayLeafs.IsValidIndex(ChildIndex))
213         Вызывает DrawAABBTreeArrayLeaf(View, PDI, VisualizationContext, AABBTreeData->TreeArrayLeafs[ChildIndex], AABBTreeData, Thickness)
217   Завершает вызов без значения
220 Объявляет — auto IsNodeVisible = [View](const FBox& NodeBounds) { return View->ViewFrustum.IntersectBox(NodeBounds.GetCenter(), NodeBounds.GetExtent()); };
226 Объявляет — FBox TotalNodeBounds(ForceInitToZero);
227 Объявляет — bool IsChildNodeVisible[2] = { false, false };
229 Объявляет — constexpr int32 MaxChildNodeNum = 2;
230 Цикл — for (int32 ChildIndex = 0; ChildIndex < MaxChildNodeNum; ++ChildIndex)
232   Объявляет — const FBox& ChildBounds = AABBTreeNodeData.ChildrenBounds[ChildIndex];
233   Записывает в IsChildNodeVisible[ChildIndex] значение IsNodeVisible(ChildBounds)
235   Обновляет TotalNodeBounds операцией += с ChildBounds
238 Объявляет — const bool bIsCurrentNodeVisible = IsChildNodeVisible[0] || IsChildNodeVisible[1];
239 Если (!bIsCurrentNodeVisible)
242   Завершает вызов без значения
246 Если (bCanDrawNodeData)
248   Объявляет — bool bIsRootNode = AABBTreeNodeData.ParentNode == INDEX_NONE;
249   Объявляет — float FinalThickness = Thickness;
251   Объявляет — FColor BoundsColor = FColor::MakeRedToGreenColorFromScalar(static_cast<float>(CurrentTreeLevel) / static_cast<float>(AABBTreeData->TreeDepth));
253   Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> NodeSelectionHandle = VisualizationContext.SolverDataSelectionObject->MakeSelectionHandle<FChaosVDAABBTreeDataWrapper, FChaosVDGTAccelerationStructureSelectionHandle>(AABBTreeData.ToSharedPtr());
255   Объявляет — FChaosVDAABBTreeSelectionContext ContextData;
257   Записывает в ContextData.NodeData значение &AABBTreeNodeData
258   Вызывает NodeSelectionHandle->SetHandleContext(MoveTemp(ContextData))
260   Записывает в FinalThickness значение NodeSelectionHandle->IsSelected() ? FinalThickness * 2.5f : FinalThickness
262   Вызывает PDI->SetHitProxy(new HChaosVDComponentVisProxy(VisualizationContext.DataComponent, NodeSelectionHandle))
264   Цикл — for (int32 ChildIndex = 0; ChildIndex < MaxChildNodeNum; ++ChildIndex)
266     Если (!IsChildNodeVisible[ChildIndex])
268       Переходит к следующей итерации — continue;
271     Объявляет — const FBox& ChildBounds = AABBTreeNodeData.ChildrenBounds[ChildIndex];
273     Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawNodesBounds))
275       Вызывает Chaos::VisualDebugger::Utils::DrawFBoxAtLocation(PDI, ChildBounds, BoundsColor, VisualizationContext.DepthPriority, FinalThickness)
278     Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawBranches))
280       Объявляет — const FVector NodeCenter = TotalNodeBounds.GetCenter();
281       Объявляет — FColor BranchColor = FColor::MakeRedToGreenColorFromScalar(static_cast<float>(CurrentTreeLevel) / static_cast<float>(AABBTreeData->TreeDepth));
283       Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, NodeCenter, ChildBounds.GetCenter(), BranchColor, FText::GetEmpty(), VisualizationContext.DepthPriority, FinalThickness * 1.2f)
285       Объявляет — constexpr float BranchStatPointBoxSize = 1.0f;
286       Объявляет — static FVector StartPointBoxExtent(BranchStatPointBoxSize, BranchStatPointBoxSize, BranchStatPointBoxSize);
287       Вызывает Chaos::VisualDebugger::Utils::DrawBoxAtLocation(PDI, NodeCenter, StartPointBoxExtent, bIsRootNode ? FColor::Red : BranchColor, VisualizationContext.DepthPriority, FinalThickness * (bIsRootNode ? 7.0f : 4.0f))
291   Если (bIsRootNode && VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawNodesBounds))
294     Вызывает Chaos::VisualDebugger::Utils::DrawFBoxAtLocation(PDI, TotalNodeBounds, FColor::Red, VisualizationContext.DepthPriority, FinalThickness)
297   Вызывает PDI->SetHitProxy(nullptr)
301 Если (bCanDrawLeavesData || bCanDrawNodeData)
303   Цикл — for (int32 ChildIndex = 0; ChildIndex < MaxChildNodeNum; ++ChildIndex)
306     Если (!IsChildNodeVisible[ChildIndex])
308       Переходит к следующей итерации — continue;
311     Объявляет — int32 ChildNodeIndex = AABBTreeNodeData.ChildrenNodes[ChildIndex];
312     Если (ChildNodeIndex > 0 && ChildNodeIndex < AABBTreeData->Nodes.Num())
314       Объявляет — constexpr float LineThicknessRatio = 0.75f;
315       Вызывает DrawAABBTreeNode(View, PDI, VisualizationContext, AABBTreeData, AABBTreeData->Nodes[ChildNodeIndex], Thickness * LineThicknessRatio, CurrentTreeLevel + 1)
```

<a id="sym-122591"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeNode::__anon8014eaec0102

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 221 · function

```
FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeNode::__anon8014eaec0102(const FBox& NodeBounds)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [View]
222 Возвращает View->ViewFrustum.IntersectBox(NodeBounds.GetCenter(), NodeBounds.GetExtent())
```

<a id="sym-122592"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeArrayLeaf

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.cpp, строка 321 · function

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeArrayLeaf(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosGTAccelerationStructureVisualizationDataContext & VisualizationContext,const FChaosVDAABBTreeLeafDataWrapper & AABBTreeArrayLeafData,const TSharedRef<FChaosVDAABBTreeDataWrapper> & AABBTreeData,float Thickness)
```

AST · строки 321–369

```
324 Если (!View->ViewFrustum.IntersectBox(AABBTreeArrayLeafData.Bounds.GetCenter(), AABBTreeArrayLeafData.Bounds.GetExtent()))
326   Завершает вызов без значения
329 Объявляет — constexpr float MaxDensityNumForColor = 10.0f;
330 Объявляет — float InverseAlpha = 1.0f - (static_cast<float>(AABBTreeArrayLeafData.Elements.Num()) / MaxDensityNumForColor);
332 Объявляет — FColor ColorByDensity = FColor::MakeRedToGreenColorFromScalar(InverseAlpha);
334 Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> LeafSelectionHandle = VisualizationContext.SolverDataSelectionObject->MakeSelectionHandle<FChaosVDAABBTreeDataWrapper, FChaosVDGTAccelerationStructureSelectionHandle>(AABBTreeData.ToSharedPtr());
336 Объявляет — FChaosVDAABBTreeSelectionContext ContextData;
338 Записывает в ContextData.LeafData значение &AABBTreeArrayLeafData
339 Вызывает LeafSelectionHandle->SetHandleContext(MoveTemp(ContextData))
341 Вызывает PDI->SetHitProxy(new HChaosVDComponentVisProxy(VisualizationContext.DataComponent, LeafSelectionHandle))
343 Объявляет — float FinalThickness = LeafSelectionHandle->IsSelected() ? Thickness * 2.5f : Thickness;
345 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawLeavesBounds))
347   Вызывает Chaos::VisualDebugger::Utils::DrawFBoxAtLocation(PDI, AABBTreeArrayLeafData.Bounds, FColor::Green, VisualizationContext.DepthPriority, FinalThickness)
350 Перебор — for (const FChaosVDAABBTreePayloadBoundsElement& TreeArrayLeafElement : AABBTreeArrayLeafData.Elements)
352   Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawLeavesElementConnections))
354     Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, AABBTreeArrayLeafData.Bounds.GetCenter(), TreeArrayLeafElement.Bounds.GetCenter(), ColorByDensity, FText::GetEmpty(), VisualizationContext.DepthPriority, FinalThickness)
357   Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawLeavesElementBounds))
359     Вызывает Chaos::VisualDebugger::Utils::DrawFBoxAtLocation(PDI, TreeArrayLeafElement.Bounds, ColorByDensity, VisualizationContext.DepthPriority, FinalThickness * 0.7f)
362   Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags::DrawLeavesRealElementBounds))
364     Вызывает Chaos::VisualDebugger::Utils::DrawFBoxAtLocation(PDI, TreeArrayLeafElement.ActualBounds, FColor::Red, VisualizationContext.DepthPriority, FinalThickness * 0.7f)
368 Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-122593"></a>

## FChaosVDAABBTreeSelectionContext::operator ==

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 31 · function

```
bool FChaosVDAABBTreeSelectionContext::operator ==(const FChaosVDAABBTreeSelectionContext & Other) const
```

AST · строки 31–34

```
33 Возвращает NodeData == Other.NodeData && LeafData == Other.LeafData
```

<a id="sym-122594"></a>

## FChaosVDGTAccelerationStructureSelectionHandle::IsSelected

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 39 · prototype

```
bool FChaosVDGTAccelerationStructureSelectionHandle::IsSelected()
```

[Разбор связанной реализации](symbols-0123.md#sym-122582)

<a id="sym-122595"></a>

## FChaosVDGTAccelerationStructureSelectionHandle::CreateStructViewForDetailsPanelIfNeeded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 40 · prototype

```
void FChaosVDGTAccelerationStructureSelectionHandle::CreateStructViewForDetailsPanelIfNeeded()
```

[Разбор связанной реализации](symbols-0123.md#sym-122583)

<a id="sym-122596"></a>

## FChaosVDGTAccelerationStructureSelectionHandle::GetCustomDataReadOnlyStructViewForDetails

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 42 · prototype

```
TSharedPtr<FStructOnScope> FChaosVDGTAccelerationStructureSelectionHandle::GetCustomDataReadOnlyStructViewForDetails()
```

[Разбор связанной реализации](symbols-0123.md#sym-122584)

<a id="sym-122597"></a>

## FChaosGTAccelerationStructureVisualizationDataContext::IsVisualizationFlagEnabled

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 58 · function

```
bool FChaosGTAccelerationStructureVisualizationDataContext::IsVisualizationFlagEnabled(EChaosVDAccelerationStructureDataVisualizationFlags Flag) const
```

AST · строки 58–62

```
60 Объявляет — const EChaosVDAccelerationStructureDataVisualizationFlags FlagsAsAccelerationStructureVisFlags = static_cast<EChaosVDAccelerationStructureDataVisualizationFlags>(VisualizationFlags);
61 Возвращает EnumHasAnyFlags(FlagsAsAccelerationStructureVisFlags, Flag)
```

<a id="sym-122598"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::FChaosVDGTAccelerationStructureDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 68 · prototype

```
FChaosVDGTAccelerationStructureDataComponentVisualizer::FChaosVDGTAccelerationStructureDataComponentVisualizer()
```

[Разбор связанной реализации](symbols-0123.md#sym-122585)

<a id="sym-122599"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 70 · prototype

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::RegisterVisualizerMenus()
```

[Разбор связанной реализации](symbols-0123.md#sym-122586)

<a id="sym-122600"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 72 · prototype

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0123.md#sym-122587)

<a id="sym-122601"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 74 · prototype

```
bool FChaosVDGTAccelerationStructureDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

[Разбор связанной реализации](symbols-0123.md#sym-122588)

<a id="sym-122602"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTree

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 78 · prototype

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTree(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosGTAccelerationStructureVisualizationDataContext & VisualizationContext,const TSharedRef<FChaosVDAABBTreeDataWrapper> & AABBTreeData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122589)

<a id="sym-122603"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeNode

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 79 · prototype

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeNode(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosGTAccelerationStructureVisualizationDataContext & VisualizationContext,const TSharedRef<FChaosVDAABBTreeDataWrapper> & AABBTreeData,const FChaosVDAABBTreeNodeDataWrapper & AABBTreeNodeData,float Thickness,int32 CurrentTreeLevel=1)
```

[Разбор связанной реализации](symbols-0123.md#sym-122590)

<a id="sym-122604"></a>

## FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeArrayLeaf

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/AccelerationStructures/Visualizers/ChaosVDGTAccelerationStructureDataComponentVisualizer.h, строка 80 · prototype

```
void FChaosVDGTAccelerationStructureDataComponentVisualizer::DrawAABBTreeArrayLeaf(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosGTAccelerationStructureVisualizationDataContext & VisualizationContext,const FChaosVDAABBTreeLeafDataWrapper & AABBTreeArrayLeafData,const TSharedRef<FChaosVDAABBTreeDataWrapper> & AABBTreeData,float Thickness)
```

[Разбор связанной реализации](symbols-0123.md#sym-122592)

<a id="sym-122605"></a>

## FChaosVDCameraTracesExtension::FChaosVDCameraTracesExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 28 · function

```
FChaosVDCameraTracesExtension::FChaosVDCameraTracesExtension()
```

AST · строки 28–33

```
28 Инициализирует — : FChaosVDExtension()
30 Вызывает DataComponentsClasses.Add(UChaosVDCameraDataComponent::StaticClass())
32 Записывает в ExtensionName значение FName(TEXT("FChaosVDCameraTracesExtension"))
```

<a id="sym-122606"></a>

## FChaosVDCameraTracesExtension::~FChaosVDCameraTracesExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 35 · function

```
FChaosVDCameraTracesExtension::~FChaosVDCameraTracesExtension()
```

Передаёт управление DataComponentsClasses.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает DataComponentsClasses.Reset()
```

<a id="sym-122607"></a>

## FChaosVDCameraTracesExtension::RegisterDataProcessorsInstancesForProvider

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 40 · function

```
void FChaosVDCameraTracesExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

AST · строки 40–48

```
42 Вызывает FChaosVDExtension::RegisterDataProcessorsInstancesForProvider(InTraceProvider)
44 Объявляет — TSharedPtr<FChaosVDCameraDataProcessor> CameraDataProcessor = MakeShared<FChaosVDCameraDataProcessor>();
45 Вызывает CameraDataProcessor->SetTraceProvider(InTraceProvider)
46 Вызывает InTraceProvider->RegisterDataProcessor(CameraDataProcessor)
```

<a id="sym-122608"></a>

## FChaosVDCameraTracesExtension::HandleRecordingFirstFrameLoaded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 50 · function

```
void FChaosVDCameraTracesExtension::HandleRecordingFirstFrameLoaded(TWeakPtr<FChaosVDPlaybackController> InController)
```

AST · строки 50–77

```
52 Если (UChaosVDCameraDataSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>())
54   Если (EditorSettings->bViewportStartAtCameraTrace)
56     Если (TSharedPtr<FChaosVDPlaybackController> Playback = InController.Pin())
58       Если (Playback->IsRecordingLoaded())
60         Если (FChaosVDPlaybackViewportClient* ViewportClient = GetPlaybackViewportClient())
62           Объявляет — FViewportCameraTransform& ViewTransform = ViewportClient->GetViewTransform();
63           Объявляет — FVector Position;
64           Объявляет — FQuat Rotation;
65           Объявляет — float FieldOfView;
67           Если (!ViewportClient->IsAutoTrackingSelectedObject() && FindCameraData(Position, Rotation, FieldOfView, ECameraFindFlags::FindFirst))
69             Вызывает ViewTransform.SetLocation(Position)
70             Вызывает ViewTransform.SetRotation(FRotator(Rotation))
```

<a id="sym-122609"></a>

## FChaosVDCameraTracesExtension::GetSolverDataComponentsClasses

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 79 · function

```
TConstArrayView<TSubclassOf<UActorComponent>> FChaosVDCameraTracesExtension::GetSolverDataComponentsClasses()
```

AST · строки 79–82

```
81 Возвращает DataComponentsClasses
```

<a id="sym-122610"></a>

## FChaosVDCameraTracesExtension::FindCameraData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 84 · function

```
bool FChaosVDCameraTracesExtension::FindCameraData(FVector & Position,FQuat & Rotation,float & FieldOfView,ECameraFindFlags CameraFindFlags=ECameraFindFlags::Default) const
```

AST · строки 84–126

```
86 Если (SelectedCamera.IsSet() || CameraFindFlags == ECameraFindFlags::FindFirst)
88   Если (TSharedPtr<FChaosVDScene> ScenePtr = WeakScenePtr.Pin())
90     Объявляет — TConstArrayView<TObjectPtr<AChaosVDDataContainerBaseActor>> DataContainerActors = ScenePtr->GetDataContainerActorsView();
91     Объявляет — TInlineComponentArray<const UChaosVDCameraDataComponent*> CameraComponents;
93     Перебор — for (const TObjectPtr<AChaosVDDataContainerBaseActor>& DataContainerActor : DataContainerActors)
95       Объявляет — constexpr bool bIncludeFromChildActors = false;
97       Вызывает DataContainerActor->ForEachComponent(bIncludeFromChildActors, [&CameraComponents](UActorComponent* Component) { if (const UChaosVDCameraDataComponent* CameraComponent = Cast<UChaosVDCameraDataComponent>(Component)) { CameraComponents.Emplace(CameraComponent); } })
106     Если (CameraComponents.Num() > 0)
108       Перебор — for (const UChaosVDCameraDataComponent* Container : CameraComponents)
110         Объявляет — TConstArrayView<TSharedPtr<FChaosVDCameraDataWrapper>> DataWrappers = Container->GetCameraData();
111         Перебор — for (const TSharedPtr<FChaosVDCameraDataWrapper>& DataWrapper : DataWrappers)
113           Если ((SelectedCamera.IsSet() && DataWrapper->Camera == SelectedCamera.GetValue()) || CameraFindFlags == ECameraFindFlags::FindFirst)
115             Записывает в Position значение DataWrapper->Position
116             Записывает в Rotation значение DataWrapper->Rotation
117             Записывает в FieldOfView значение DataWrapper->FOV
118             Возвращает true
125 Возвращает false
```

<a id="sym-122611"></a>

## FChaosVDCameraTracesExtension::FindCameraData::__anonf36486500102

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 98 · function

```
FChaosVDCameraTracesExtension::FindCameraData::__anonf36486500102(UActorComponent* Component)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [&CameraComponents]
99 Если (const UChaosVDCameraDataComponent* CameraComponent = Cast<UChaosVDCameraDataComponent>(Component))
101   Вызывает CameraComponents.Emplace(CameraComponent)
```

<a id="sym-122612"></a>

## FChaosVDCameraTracesExtension::SetTrackedCamera

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 128 · function

```
void FChaosVDCameraTracesExtension::SetTrackedCamera(FChaosVDCameraIdentifier InTargetCamera)
```

AST · строки 128–133

```
130 Записывает в SelectedCamera значение InTargetCamera
132 Вызывает HandleCVDSceneUpdated()
```

<a id="sym-122613"></a>

## FChaosVDCameraTracesExtension::ClearTrackedCamera

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 135 · function

```
void FChaosVDCameraTracesExtension::ClearTrackedCamera()
```

Передаёт управление SelectedCamera.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает SelectedCamera.Reset()
```

<a id="sym-122614"></a>

## FChaosVDCameraTracesExtension::GetPlaybackViewportClient

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 140 · function

```
FChaosVDPlaybackViewportClient * FChaosVDCameraTracesExtension::GetPlaybackViewportClient()
```

AST · строки 140–156

```
142 Если (TSharedPtr<FEditorModeTools> EditorModeToolsPtr = EditorModeToolsWeakPtr.Pin())
144   Если (FEditorViewportClient* EditorClient = EditorModeToolsPtr->GetHoveredViewportClient())
146     Если (TSharedPtr<SEditorViewport> EditorViewport = EditorClient->GetEditorViewportWidget())
148       Если (EditorViewport->GetType() == ChaosViewportType)
150         Возвращает static_cast<FChaosVDPlaybackViewportClient*>(EditorModeToolsPtr->GetHoveredViewportClient())
155 Возвращает nullptr
```

<a id="sym-122615"></a>

## FChaosVDCameraTracesExtension::HandleCVDSceneUpdated

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 158 · function

```
void FChaosVDCameraTracesExtension::HandleCVDSceneUpdated()
```

AST · строки 158–187

```
160 Если (FChaosVDPlaybackViewportClient* ViewportClient = GetPlaybackViewportClient())
162   Если (!ViewportClient->IsAutoTrackingSelectedObject())
164     Объявляет — FViewportCameraTransform& ViewTransform = ViewportClient->GetViewTransform();
165     Объявляет — FVector Position;
166     Объявляет — FQuat Rotation;
167     Объявляет — float FieldOfView;
169     Если (FindCameraData(Position, Rotation, FieldOfView))
171       Вызывает ViewTransform.SetLocation(Position)
172       Вызывает ViewTransform.SetRotation(FRotator(Rotation))
173       Записывает в ViewportClient->ViewFOV значение FieldOfView
175     Иначе
177       Записывает в ViewportClient->ViewFOV значение ViewportClient->FOVAngle
180     Вызывает ViewportClient->Invalidate()
182   Иначе
184     Вызывает ClearTrackedCamera()
```

<a id="sym-122616"></a>

## FChaosVDCameraTracesExtension::OnSolverVisibilityUpdated

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 189 · function

```
void FChaosVDCameraTracesExtension::OnSolverVisibilityUpdated(int32 SolverID,bool bNewVisibility)
```

Передаёт управление HandleCVDSceneUpdated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает HandleCVDSceneUpdated()
```

<a id="sym-122617"></a>

## FChaosVDCameraTracesExtension::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 194 · function

```
void FChaosVDCameraTracesExtension::HandleSettingsChanged(UObject * SettingsObject)
```

AST · строки 194–200

```
196 Если (UChaosVDCameraDataSettings* Settings = Cast<UChaosVDCameraDataSettings>(SettingsObject))
198   Записывает в bViewportStartAtCameraTrace значение Settings->bViewportStartAtCameraTrace
```

<a id="sym-122618"></a>

## FChaosVDCameraTracesExtension::ToggleOffObjectTracking

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 202 · function

```
void FChaosVDCameraTracesExtension::ToggleOffObjectTracking()
```

AST · строки 202–211

```
204 Если (FChaosVDPlaybackViewportClient* ViewportClient = GetPlaybackViewportClient())
206   Если (ViewportClient->IsAutoTrackingSelectedObject())
208     Вызывает ViewportClient->ToggleObjectTrackingIfSelected()
```

<a id="sym-122619"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 213 · function

```
void FChaosVDCameraTracesExtension::CreateCameraTracesMenu()
```

AST · строки 213–360

```
215 Если (UChaosVDCameraDataSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>())
217   Вызывает Settings->OnSettingsChanged().AddSP(this, &FChaosVDCameraTracesExtension::HandleSettingsChanged)
218   Вызывает HandleSettingsChanged(Settings)
221 Вызывает ToggleOffObjectTracking()
223 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
224 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(FName("ChaosVDViewportToolbarBase")))
226   Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu("CameraTraceSettings", LOCTEXT("CameraTracingSubMenuLabel", "Camera Trace Settings"), LOCTEXT("CameraTracingSubMenuTooltip", "Additional settings for camera traces."), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* Menu) { FToolMenuSection& OptionsSection = Menu->AddDynamicSection("ViewportOptions", FNewToolMenuDelegate::CreateLambda( [this](UToolMenu* InDynamicMenu) { FToolMenuSection& Section = InDynamicMenu->AddSection("CameraTraces"); Section.AddMenuEntry( NAME_None, LOCTEXT("CameraTracingViewportStartAtCameraLabel", "Get viewport starting position from trace"), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")), FUIAction( FExecuteAction::CreateLambda([this]() { if (UChaosVDCameraDataSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>()) { UChaosVDCameraDataSettings::SetViewportStartAtCameraTrace(!EditorSettings->bViewportStartAtCameraTrace); bViewportStartAtCameraTrace = EditorSettings->bViewportStartAtCameraTrace; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bViewportStartAtCameraTrace; }) ), EUserInterfaceActionType::Check ); Section.AddSeparator(CameraSeparatorName); bool bFoundEntry = false; if (TSharedPtr<FChaosVDScene> ScenePtr = this->WeakScenePtr.Pin()) { constexpr bool bIncludeFromChildActors = false; TInlineComponentArray<const UChaosVDCameraDataComponent*> CameraComponents; TConstArrayView<TObjectPtr<AChaosVDDataContainerBaseActor>> DataContainerActors = ScenePtr->GetDataContainerActorsView(); for (const TObjectPtr<AChaosVDDataContainerBaseActor>& DataContainerActor : DataContainerActors) { DataContainerActor->ForEachComponent(bIncludeFromChildActors, [&CameraComponents](UActorComponent* Component) { if (const UChaosVDCameraDataComponent* CameraComponent = Cast<UChaosVDCameraDataComponent>(Component)) { CameraComponents.Emplace(Cast<UChaosVDCameraDataComponent>(CameraComponent)); } }); } TSet<FChaosVDCameraIdentifier> CameraSet; if (CameraComponents.Num() > 0) { for (const UChaosVDCameraDataComponent* Container : CameraComponents) { TConstArrayView<TSharedPtr<FChaosVDCameraDataWrapper>> DataWrappers = Container->GetCameraData(); for (const TSharedPtr<FChaosVDCameraDataWrapper>& DataWrapper : DataWrappers) { FChaosVDCameraIdentifier CameraWrapper = DataWrapper->Camera; if(!CameraSet.Contains(CameraWrapper)) { FUIAction Action( FExecuteAction::CreateLambda([this, CameraWrapper]() { ToggleOffObjectTracking(); SetTrackedCamera(CameraWrapper); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, CameraWrapper]() { return SelectedCamera.IsSet() && SelectedCamera.GetValue() == CameraWrapper; }) ); bFoundEntry |= (SelectedCamera.IsSet() && SelectedCamera.GetValue() == CameraWrapper); Section.AddMenuEntry( NAME_None, FText::FromName(CameraWrapper.CameraName), FText::FromString(FString::Printf(TEXT("%s - %s"), *CameraWrapper.MapAssetPath.ToString(), *CameraWrapper.ActorName.ToString())), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ClassIcon.CameraComponent"), Action, EUserInterfaceActionType::RadioButton ); CameraSet.Add(CameraWrapper); } } } } } FToolMenuEntry PerspectiveEntry = FToolMenuEntry::InitMenuEntry( NAME_None, LOCTEXT("CameraTracingSubMenuPerspectiveLabel", "Perspective View"), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ClassIcon.CameraComponent"), FUIAction( FExecuteAction::CreateLambda([this]() { ClearTrackedCamera(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, bFoundEntry]() { return !bFoundEntry; }) ), EUserInterfaceActionType::RadioButton ); PerspectiveEntry.InsertPosition.Position = EToolMenuInsertType::After; PerspectiveEntry.InsertPosition.Name = CameraSeparatorName; Section.AddEntry(PerspectiveEntry); } )); }));
349   Записывает в Entry.ToolBarData.LabelOverride значение LOCTEXT("CameraTracingMenuLabel", "Camera Tracing")
350   Записывает в Entry.Icon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ClassIcon.CameraComponent")
352   Перебор — for (FToolMenuSection& Sec : Menu->Sections)
354     Если (Sec.Name.IsEqual(FName("Left")))
356       Вызывает Sec.AddEntry(Entry)
```

<a id="sym-122620"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 230 · function

```
FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202(UToolMenu* Menu)
```

Лямбда AST · строки 230–347

```
229 Захват лямбды — [this]
231 Объявляет — FToolMenuSection& OptionsSection = Menu->AddDynamicSection("ViewportOptions", FNewToolMenuDelegate::CreateLambda( [this](UToolMenu* InDynamicMenu) { FToolMenuSection& Section = InDynamicMenu->AddSection("CameraTraces"); Section.AddMenuEntry( NAME_None, LOCTEXT("CameraTracingViewportStartAtCameraLabel", "Get viewport starting position from trace"), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")), FUIAction( FExecuteAction::CreateLambda([this]() { if (UChaosVDCameraDataSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>()) { UChaosVDCameraDataSettings::SetViewportStartAtCameraTrace(!EditorSettings->bViewportStartAtCameraTrace); bViewportStartAtCameraTrace = EditorSettings->bViewportStartAtCameraTrace; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bViewportStartAtCameraTrace; }) ), EUserInterfaceActionType::Check ); Section.AddSeparator(CameraSeparatorName); bool bFoundEntry = false; if (TSharedPtr<FChaosVDScene> ScenePtr = this->WeakScenePtr.Pin()) { constexpr bool bIncludeFromChildActors = false; TInlineComponentArray<const UChaosVDCameraDataComponent*> CameraComponents; TConstArrayView<TObjectPtr<AChaosVDDataContainerBaseActor>> DataContainerActors = ScenePtr->GetDataContainerActorsView(); for (const TObjectPtr<AChaosVDDataContainerBaseActor>& DataContainerActor : DataContainerActors) { DataContainerActor->ForEachComponent(bIncludeFromChildActors, [&CameraComponents](UActorComponent* Component) { if (const UChaosVDCameraDataComponent* CameraComponent = Cast<UChaosVDCameraDataComponent>(Component)) { CameraComponents.Emplace(Cast<UChaosVDCameraDataComponent>(CameraComponent)); } }); } TSet<FChaosVDCameraIdentifier> CameraSet; if (CameraComponents.Num() > 0) { for (const UChaosVDCameraDataComponent* Container : CameraComponents) { TConstArrayView<TSharedPtr<FChaosVDCameraDataWrapper>> DataWrappers = Container->GetCameraData(); for (const TSharedPtr<FChaosVDCameraDataWrapper>& DataWrapper : DataWrappers) { FChaosVDCameraIdentifier CameraWrapper = DataWrapper->Camera; if(!CameraSet.Contains(CameraWrapper)) { FUIAction Action( FExecuteAction::CreateLambda([this, CameraWrapper]() { ToggleOffObjectTracking(); SetTrackedCamera(CameraWrapper); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, CameraWrapper]() { return SelectedCamera.IsSet() && SelectedCamera.GetValue() == CameraWrapper; }) ); bFoundEntry |= (SelectedCamera.IsSet() && SelectedCamera.GetValue() == CameraWrapper); Section.AddMenuEntry( NAME_None, FText::FromName(CameraWrapper.CameraName), FText::FromString(FString::Printf(TEXT("%s - %s"), *CameraWrapper.MapAssetPath.ToString(), *CameraWrapper.ActorName.ToString())), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ClassIcon.CameraComponent"), Action, EUserInterfaceActionType::RadioButton ); CameraSet.Add(CameraWrapper); } } } } } FToolMenuEntry PerspectiveEntry = FToolMenuEntry::InitMenuEntry( NAME_None, LOCTEXT("CameraTracingSubMenuPerspectiveLabel", "Perspective View"), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ClassIcon.CameraComponent"), FUIAction( FExecuteAction::CreateLambda([this]() { ClearTrackedCamera(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, bFoundEntry]() { return !bFoundEntry; }) ), EUserInterfaceActionType::RadioButton ); PerspectiveEntry.InsertPosition.Position = EToolMenuInsertType::After; PerspectiveEntry.InsertPosition.Name = CameraSeparatorName; Section.AddEntry(PerspectiveEntry); } ));
```

<a id="sym-122621"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 233 · function

```
FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302(UToolMenu* InDynamicMenu)
```

Лямбда AST · строки 233–345

```
232 Захват лямбды — [this]
234 Объявляет — FToolMenuSection& Section = InDynamicMenu->AddSection("CameraTraces");
236 Вызывает Section.AddMenuEntry( NAME_None, LOCTEXT("CameraTracingViewportStartAtCameraLabel", "Get viewport starting position from trace"), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")), FUIAction( FExecuteAction::CreateLambda([this]() { if (UChaosVDCameraDataSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>()) { UChaosVDCameraDataSettings::SetViewportStartAtCameraTrace(!EditorSettings->bViewportStartAtCameraTrace); bViewportStartAtCameraTrace = EditorSettings->bViewportStartAtCameraTrace; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bViewportStartAtCameraTrace; }) ), EUserInterfaceActionType::Check )
260 Вызывает Section.AddSeparator(CameraSeparatorName)
262 Объявляет — bool bFoundEntry = false;
264 Если (TSharedPtr<FChaosVDScene> ScenePtr = this->WeakScenePtr.Pin())
265   Объявляет — constexpr bool bIncludeFromChildActors = false;
266   Объявляет — TInlineComponentArray<const UChaosVDCameraDataComponent*> CameraComponents;
267   Объявляет — TConstArrayView<TObjectPtr<AChaosVDDataContainerBaseActor>> DataContainerActors = ScenePtr->GetDataContainerActorsView();
268   Перебор — for (const TObjectPtr<AChaosVDDataContainerBaseActor>& DataContainerActor : DataContainerActors)
270     Вызывает DataContainerActor->ForEachComponent(bIncludeFromChildActors, [&CameraComponents](UActorComponent* Component) { if (const UChaosVDCameraDataComponent* CameraComponent = Cast<UChaosVDCameraDataComponent>(Component)) { CameraComponents.Emplace(Cast<UChaosVDCameraDataComponent>(CameraComponent)); } })
279   Объявляет — TSet<FChaosVDCameraIdentifier> CameraSet;
281   Если (CameraComponents.Num() > 0)
283     Перебор — for (const UChaosVDCameraDataComponent* Container : CameraComponents)
285       Объявляет — TConstArrayView<TSharedPtr<FChaosVDCameraDataWrapper>> DataWrappers = Container->GetCameraData();
286       Перебор — for (const TSharedPtr<FChaosVDCameraDataWrapper>& DataWrapper : DataWrappers)
288         Объявляет — FChaosVDCameraIdentifier CameraWrapper = DataWrapper->Camera;
290         Если (!CameraSet.Contains(CameraWrapper))
292           Объявляет — FUIAction Action( FExecuteAction::CreateLambda([this, CameraWrapper]() { ToggleOffObjectTracking(); SetTrackedCamera(CameraWrapper); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, CameraWrapper]() { return SelectedCamera.IsSet() && SelectedCamera.GetValue() == CameraWrapper; }) );
305           Обновляет bFoundEntry операцией |= с (SelectedCamera.IsSet() && SelectedCamera.GetValue() == CameraWrapper)
307           Вызывает Section.AddMenuEntry( NAME_None, FText::FromName(CameraWrapper.CameraName), FText::FromString(FString::Printf(TEXT("%s - %s"), *CameraWrapper.MapAssetPath.ToString(), *CameraWrapper.ActorName.ToString())), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ClassIcon.CameraComponent"), Action, EUserInterfaceActionType::RadioButton )
315           Вызывает CameraSet.Add(CameraWrapper)
322 Объявляет — FToolMenuEntry PerspectiveEntry = FToolMenuEntry::InitMenuEntry( NAME_None, LOCTEXT("CameraTracingSubMenuPerspectiveLabel", "Perspective View"), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ClassIcon.CameraComponent"), FUIAction( FExecuteAction::CreateLambda([this]() { ClearTrackedCamera(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, bFoundEntry]() { return !bFoundEntry; }) ), EUserInterfaceActionType::RadioButton );
341 Записывает в PerspectiveEntry.InsertPosition.Position значение EToolMenuInsertType::After
342 Записывает в PerspectiveEntry.InsertPosition.Name значение CameraSeparatorName
343 Вызывает Section.AddEntry(PerspectiveEntry)
```

<a id="sym-122622"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500402

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 243 · function

```
FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500402()
```

Лямбда AST · строки 243–250

```
242 Захват лямбды — [this]
245 Если (UChaosVDCameraDataSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>())
247   Вызывает UChaosVDCameraDataSettings::SetViewportStartAtCameraTrace(!EditorSettings->bViewportStartAtCameraTrace)
248   Записывает в bViewportStartAtCameraTrace значение EditorSettings->bViewportStartAtCameraTrace
```

<a id="sym-122623"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500502

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 253 · function

```
FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500502()
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [this]
254 Возвращает bViewportStartAtCameraTrace
```

<a id="sym-122624"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500602

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 271 · function

```
FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500602(UActorComponent* Component)
```

Лямбда AST · строки 271–276

```
270 Захват лямбды — [&CameraComponents]
272 Если (const UChaosVDCameraDataComponent* CameraComponent = Cast<UChaosVDCameraDataComponent>(Component))
274   Вызывает CameraComponents.Emplace(Cast<UChaosVDCameraDataComponent>(CameraComponent))
```

<a id="sym-122625"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500702

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 294 · function

```
FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500702()
```

Лямбда AST · строки 294–297

```
293 Захват лямбды — [this, CameraWrapper]
295 Вызывает ToggleOffObjectTracking()
296 Вызывает SetTrackedCamera(CameraWrapper)
```

<a id="sym-122626"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500802

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 300 · function

```
FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500802()
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [this, CameraWrapper]
301 Возвращает SelectedCamera.IsSet() && SelectedCamera.GetValue() == CameraWrapper
```

<a id="sym-122627"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500902

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 329 · function

```
FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500902()
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — [this]
330 Вызывает ClearTrackedCamera()
```

<a id="sym-122628"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500a02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 334 · function

```
FChaosVDCameraTracesExtension::CreateCameraTracesMenu::__anonf36486500202::__anonf36486500302::__anonf36486500a02()
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [this, bFoundEntry]
335 Возвращает !bFoundEntry
```

<a id="sym-122629"></a>

## FChaosVDCameraTracesExtension::PostMainTabInitialization

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 362 · function

```
void FChaosVDCameraTracesExtension::PostMainTabInitialization(const TSharedRef<SChaosVDMainTab> & InParentTabWidget)
```

Передаёт управление CreateCameraTracesMenu без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает CreateCameraTracesMenu()
```

<a id="sym-122630"></a>

## FChaosVDCameraTracesExtension::RegisterComponentVisualizers

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.cpp, строка 367 · function

```
void FChaosVDCameraTracesExtension::RegisterComponentVisualizers(const TSharedRef<SChaosVDMainTab> & InCVDToolKit)
```

AST · строки 367–393

```
369 Вызывает FChaosVDExtension::RegisterComponentVisualizers(InCVDToolKit)
371 Вызывает InCVDToolKit->RegisterComponentVisualizer(UChaosVDCameraDataComponent::StaticClass()->GetFName(), MakeShared<FChaosVDCameraDataComponentVisualizer>())
372 Объявляет — TSharedPtr<FChaosVDRecordingControls> a = InCVDToolKit->GetRecordingControls();
373 Объявляет — TSharedRef<FChaosVDEngine> EngineInstance = InCVDToolKit->GetChaosVDEngineInstance();
375 Записывает в WeakScenePtr значение nullptr
376 Если (TSharedPtr<FChaosVDScene> ScenePtr = EngineInstance->GetCurrentScene())
378   Записывает в WeakScenePtr значение ScenePtr
381 Записывает в EditorModeToolsWeakPtr значение InCVDToolKit->GetEditorModeManager().AsWeak()
383 Объявляет — TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = EngineInstance->GetPlaybackController();
385 Если (PlaybackControllerPtr)
387   Если (TSharedPtr<FChaosVDScene> ScenePtr = PlaybackControllerPtr->GetControllerScene().Pin())
389     Вызывает ScenePtr->OnSceneUpdated().AddSP(this, &FChaosVDCameraTracesExtension::HandleCVDSceneUpdated)
390     Вызывает ScenePtr->OnSolverVisibilityUpdated().AddSP(this, &FChaosVDCameraTracesExtension::OnSolverVisibilityUpdated)
```

<a id="sym-122631"></a>

## FChaosVDCameraTracesExtension::FChaosVDCameraTracesExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 24 · prototype

```
FChaosVDCameraTracesExtension::FChaosVDCameraTracesExtension()
```

[Разбор связанной реализации](symbols-0123.md#sym-122605)

<a id="sym-122632"></a>

## FChaosVDCameraTracesExtension::RegisterDataProcessorsInstancesForProvider

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 27 · prototype

```
void FChaosVDCameraTracesExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

[Разбор связанной реализации](symbols-0123.md#sym-122607)

<a id="sym-122633"></a>

## FChaosVDCameraTracesExtension::GetSolverDataComponentsClasses

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 28 · prototype

```
TConstArrayView<TSubclassOf<UActorComponent>> FChaosVDCameraTracesExtension::GetSolverDataComponentsClasses()
```

[Разбор связанной реализации](symbols-0123.md#sym-122609)

<a id="sym-122634"></a>

## FChaosVDCameraTracesExtension::RegisterComponentVisualizers

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 29 · prototype

```
void FChaosVDCameraTracesExtension::RegisterComponentVisualizers(const TSharedRef<SChaosVDMainTab> & InCVDToolKit)
```

[Разбор связанной реализации](symbols-0123.md#sym-122630)

<a id="sym-122635"></a>

## FChaosVDCameraTracesExtension::PostMainTabInitialization

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 30 · prototype

```
void FChaosVDCameraTracesExtension::PostMainTabInitialization(const TSharedRef<SChaosVDMainTab> & InParentTabWidget)
```

[Разбор связанной реализации](symbols-0123.md#sym-122629)

<a id="sym-122636"></a>

## FChaosVDCameraTracesExtension::HandleRecordingFirstFrameLoaded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 31 · prototype

```
void FChaosVDCameraTracesExtension::HandleRecordingFirstFrameLoaded(TWeakPtr<FChaosVDPlaybackController> InController)
```

[Разбор связанной реализации](symbols-0123.md#sym-122608)

<a id="sym-122637"></a>

## FChaosVDCameraTracesExtension::SetTrackedCamera

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 48 · prototype

```
void FChaosVDCameraTracesExtension::SetTrackedCamera(FChaosVDCameraIdentifier InTargetCamera)
```

[Разбор связанной реализации](symbols-0123.md#sym-122612)

<a id="sym-122638"></a>

## FChaosVDCameraTracesExtension::ClearTrackedCamera

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 49 · prototype

```
void FChaosVDCameraTracesExtension::ClearTrackedCamera()
```

[Разбор связанной реализации](symbols-0123.md#sym-122613)

<a id="sym-122639"></a>

## FChaosVDCameraTracesExtension::FindCameraData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 50 · prototype

```
bool FChaosVDCameraTracesExtension::FindCameraData(FVector & Position,FQuat & Rotation,float & FieldOfView,ECameraFindFlags CameraFindFlags) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122610)

<a id="sym-122640"></a>

## FChaosVDCameraTracesExtension::HandleCVDSceneUpdated

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 51 · prototype

```
void FChaosVDCameraTracesExtension::HandleCVDSceneUpdated()
```

[Разбор связанной реализации](symbols-0123.md#sym-122615)

<a id="sym-122641"></a>

## FChaosVDCameraTracesExtension::OnSolverVisibilityUpdated

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 52 · prototype

```
void FChaosVDCameraTracesExtension::OnSolverVisibilityUpdated(int32 SolverID,bool bNewVisibility)
```

[Разбор связанной реализации](symbols-0123.md#sym-122616)

<a id="sym-122642"></a>

## FChaosVDCameraTracesExtension::CreateCameraTracesMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 53 · prototype

```
void FChaosVDCameraTracesExtension::CreateCameraTracesMenu()
```

[Разбор связанной реализации](symbols-0123.md#sym-122619)

<a id="sym-122643"></a>

## FChaosVDCameraTracesExtension::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 54 · prototype

```
void FChaosVDCameraTracesExtension::HandleSettingsChanged(UObject * SettingsObject)
```

[Разбор связанной реализации](symbols-0123.md#sym-122617)

<a id="sym-122644"></a>

## FChaosVDCameraTracesExtension::ToggleOffObjectTracking

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 55 · prototype

```
void FChaosVDCameraTracesExtension::ToggleOffObjectTracking()
```

[Разбор связанной реализации](symbols-0123.md#sym-122618)

<a id="sym-122645"></a>

## FChaosVDCameraTracesExtension::GetPlaybackViewportClient

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/ChaosVDCameraTracesExtension.h, строка 56 · prototype

```
FChaosVDPlaybackViewportClient * FChaosVDCameraTracesExtension::GetPlaybackViewportClient()
```

[Разбор связанной реализации](symbols-0123.md#sym-122614)

<a id="sym-122646"></a>

## UChaosVDCameraDataComponent::UChaosVDCameraDataComponent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Components/ChaosVDCameraDataComponent.cpp, строка 10 · function

```
UChaosVDCameraDataComponent::UChaosVDCameraDataComponent()
```

AST · строки 10–16

```
12 Записывает в PrimaryComponentTick.bCanEverTick значение false
14 Вызывает SetCanEverAffectNavigation(false)
15 Записывает в bNavigationRelevant значение false
```

<a id="sym-122647"></a>

## UChaosVDCameraDataComponent::UpdateCameraData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Components/ChaosVDCameraDataComponent.cpp, строка 18 · function

```
void UChaosVDCameraDataComponent::UpdateCameraData(TConstArrayView<TSharedPtr<FChaosVDCameraDataWrapper>> CameraDataView)
```

AST · строки 18–22

```
20 Вызывает RecordedCameraData.Reset(CameraDataView.Num())
21 Вызывает Algo::Copy(CameraDataView, RecordedCameraData)
```

<a id="sym-122648"></a>

## UChaosVDCameraDataComponent::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Components/ChaosVDCameraDataComponent.cpp, строка 24 · function

```
void UChaosVDCameraDataComponent::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

AST · строки 24–31

```
26 Если (TSharedPtr<FChaosVDCameraDataContainer> CameraDataContainer = InGameFrameData.GetCustomDataHandler().GetData<FChaosVDCameraDataContainer>())
28   Объявляет — const TArray<TSharedPtr<FChaosVDCameraDataWrapper>>& RecordedCameraTraceData = CameraDataContainer->CameraData;
29   Вызывает UpdateCameraData(RecordedCameraTraceData)
```

<a id="sym-122649"></a>

## UChaosVDCameraDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Components/ChaosVDCameraDataComponent.cpp, строка 33 · function

```
void UChaosVDCameraDataComponent::ClearData()
```

Передаёт управление RecordedCameraData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает RecordedCameraData.Reset()
```

<a id="sym-122650"></a>

## UChaosVDCameraDataComponent::UChaosVDCameraDataComponent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Components/ChaosVDCameraDataComponent.h, строка 18 · prototype

```
UChaosVDCameraDataComponent::UChaosVDCameraDataComponent()
```

[Разбор связанной реализации](symbols-0123.md#sym-122646)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-122651"></a>

## UChaosVDCameraDataComponent::UpdateCameraData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Components/ChaosVDCameraDataComponent.h, строка 20 · prototype

```
void UChaosVDCameraDataComponent::UpdateCameraData(TConstArrayView<TSharedPtr<FChaosVDCameraDataWrapper>> CameraDataView)
```

[Разбор связанной реализации](symbols-0123.md#sym-122647)

<a id="sym-122652"></a>

## UChaosVDCameraDataComponent::GetCameraData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Components/ChaosVDCameraDataComponent.h, строка 22 · function

```
TConstArrayView<TSharedPtr<FChaosVDCameraDataWrapper>> UChaosVDCameraDataComponent::GetCameraData() const
```

AST · строки 22–25

```
24 Возвращает RecordedCameraData
```

<a id="sym-122653"></a>

## UChaosVDCameraDataComponent::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Components/ChaosVDCameraDataComponent.h, строка 27 · prototype

```
void UChaosVDCameraDataComponent::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122648)

<a id="sym-122654"></a>

## UChaosVDCameraDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Components/ChaosVDCameraDataComponent.h, строка 29 · prototype

```
void UChaosVDCameraDataComponent::ClearData()
```

[Разбор связанной реализации](symbols-0123.md#sym-122649)

<a id="sym-122655"></a>

## UChaosVDCameraDataSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Settings/ChaosVDCameraDataSettings.cpp, строка 11 · function

```
void UChaosVDCameraDataSettings::SetDataVisualizationFlags(EChaosVDCameraDataVisualizationFlags NewFlags)
```

AST · строки 11–18

```
13 Если (UChaosVDCameraDataSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>())
15   Записывает в Settings->DebugDrawFlags значение static_cast<uint32>(NewFlags)
16   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-122656"></a>

## UChaosVDCameraDataSettings::SetViewportStartAtCameraTrace

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Settings/ChaosVDCameraDataSettings.cpp, строка 20 · function

```
void UChaosVDCameraDataSettings::SetViewportStartAtCameraTrace(bool bInViewportStartAtCameraTrace)
```

AST · строки 20–27

```
22 Если (UChaosVDCameraDataSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>())
24   Записывает в Settings->bViewportStartAtCameraTrace значение bInViewportStartAtCameraTrace
25   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-122657"></a>

## UChaosVDCameraDataSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Settings/ChaosVDCameraDataSettings.cpp, строка 29 · function

```
EChaosVDCameraDataVisualizationFlags UChaosVDCameraDataSettings::GetDataVisualizationFlags()
```

AST · строки 29–37

```
31 Если (UChaosVDCameraDataSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>())
33   Возвращает static_cast<EChaosVDCameraDataVisualizationFlags>(Settings->DebugDrawFlags)
36 Возвращает EChaosVDCameraDataVisualizationFlags::None
```

<a id="sym-122658"></a>

## UChaosVDCameraDataSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Settings/ChaosVDCameraDataSettings.cpp, строка 39 · function

```
bool UChaosVDCameraDataSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Возвращает результат Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI с аргументами Flag, DebugDrawFlags, EChaosVDCameraDataVisualizationFlags::EnableDraw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(Flag, DebugDrawFlags, EChaosVDCameraDataVisualizationFlags::EnableDraw)
```

<a id="sym-122659"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Settings/ChaosVDCameraDataSettings.h, строка 15 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDCameraDataVisualizationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-122660"></a>

## UChaosVDCameraDataSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Settings/ChaosVDCameraDataSettings.h, строка 36 · prototype

```
void UChaosVDCameraDataSettings::SetDataVisualizationFlags(EChaosVDCameraDataVisualizationFlags NewFlags)
```

[Разбор связанной реализации](symbols-0123.md#sym-122655)

<a id="sym-122661"></a>

## UChaosVDCameraDataSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Settings/ChaosVDCameraDataSettings.h, строка 37 · prototype

```
EChaosVDCameraDataVisualizationFlags UChaosVDCameraDataSettings::GetDataVisualizationFlags()
```

[Разбор связанной реализации](symbols-0123.md#sym-122657)

<a id="sym-122662"></a>

## UChaosVDCameraDataSettings::SetViewportStartAtCameraTrace

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Settings/ChaosVDCameraDataSettings.h, строка 39 · prototype

```
void UChaosVDCameraDataSettings::SetViewportStartAtCameraTrace(bool bInViewportStartAtCameraTrace)
```

[Разбор связанной реализации](symbols-0123.md#sym-122656)

<a id="sym-122663"></a>

## UChaosVDCameraDataSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Settings/ChaosVDCameraDataSettings.h, строка 41 · prototype

```
bool UChaosVDCameraDataSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0123.md#sym-122658)

<a id="sym-122664"></a>

## FChaosVDCameraDataProcessor::FChaosVDCameraDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Trace/ChaosVDCameraDataProcessor.cpp, строка 12 · function

```
FChaosVDCameraDataProcessor::FChaosVDCameraDataProcessor()
```

AST · строки 12–14

```
12 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDCameraDataWrapper::WrapperTypeName)
13 Пустое тело функции.
```

<a id="sym-122665"></a>

## FChaosVDCameraDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Trace/ChaosVDCameraDataProcessor.cpp, строка 16 · function

```
bool FChaosVDCameraDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 16–42

```
18 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
20 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
21 Если (!ensure(ProviderSharedPtr.IsValid()))
23   Возвращает false
26 Объявляет — const TSharedPtr<FChaosVDCameraDataWrapper> CameraData = MakeShared<FChaosVDCameraDataWrapper>();
27 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *CameraData, ProviderSharedPtr.ToSharedRef());
29 Если (bSuccess)
31   Если (TSharedPtr<FChaosVDGameFrameData> CurrentFrameData = ProviderSharedPtr->GetCurrentGameFrame().Pin())
33     Если (TSharedPtr<FChaosVDCameraDataContainer> CamDataContainer = CurrentFrameData->GetCustomDataHandler().GetOrAddDefaultData<FChaosVDCameraDataContainer>())
35       Вызывает CamDataContainer->CameraData.Add(CameraData)
36       Вызывает CurrentFrameData->MarkDirty()
41 Возвращает bSuccess
```

<a id="sym-122666"></a>

## FChaosVDCameraDataProcessor::FChaosVDCameraDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Trace/ChaosVDCameraDataProcessor.h, строка 13 · prototype

```
FChaosVDCameraDataProcessor::FChaosVDCameraDataProcessor()
```

[Разбор связанной реализации](symbols-0123.md#sym-122664)

<a id="sym-122667"></a>

## FChaosVDCameraDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Trace/ChaosVDCameraDataProcessor.h, строка 15 · prototype

```
bool FChaosVDCameraDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122665)

<a id="sym-122668"></a>

## FChaosVDCameraSelectionHandle::IsSelected

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.cpp, строка 20 · function

```
bool FChaosVDCameraSelectionHandle::IsSelected()
```

AST · строки 20–36

```
22 Если (bool bIsPrimaryDataSelected = FChaosVDSolverDataSelectionHandle::IsSelected())
24   Если (TSharedPtr<FChaosVDSolverDataSelection> OwnerPtr = Owner.Pin())
26     Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> CurrentSelectedDataHandle = OwnerPtr->GetCurrentSelectionHandle();
28     Объявляет — FChaosVDCameraSelectionContext* CurrentSelectionContext = CurrentSelectedDataHandle->GetContextData<FChaosVDCameraSelectionContext>();
29     Объявляет — FChaosVDCameraSelectionContext* HandleSelectionContext = GetContextData<FChaosVDCameraSelectionContext>();
31     Возвращает CurrentSelectionContext && HandleSelectionContext && (*CurrentSelectionContext) == (*HandleSelectionContext)
35 Возвращает false
```

<a id="sym-122669"></a>

## FChaosVDCameraSelectionHandle::CreateStructViewForDetailsPanelIfNeeded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.cpp, строка 38 · function

```
void FChaosVDCameraSelectionHandle::CreateStructViewForDetailsPanelIfNeeded()
```

AST · строки 38–58

```
40 Если (StructDataView)
42   Завершает вызов без значения
45 Записывает в StructDataView значение MakeShared<FChaosVDSelectionMultipleView>()
47 Если (FChaosVDCameraDataWrapper* CameraData = GetData<FChaosVDCameraDataWrapper>())
49   Вызывает StructDataView->AddData(CameraData)
52 Если (FChaosVDCameraSelectionContext* SelectionContext = GetContextData<FChaosVDCameraSelectionContext>())
54   Вызывает StructDataView->AddData(const_cast<FChaosVDCameraDataWrapper*>(SelectionContext->CameraData))
57 Записывает в StructDataViewStructOnScope значение MakeShared<FStructOnScope>(FChaosVDSelectionMultipleView::StaticStruct(), reinterpret_cast<uint8*>(StructDataView.Get()))
```

<a id="sym-122670"></a>

## FChaosVDCameraSelectionHandle::GetCustomDataReadOnlyStructViewForDetails

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.cpp, строка 60 · function

```
TSharedPtr<FStructOnScope> FChaosVDCameraSelectionHandle::GetCustomDataReadOnlyStructViewForDetails()
```

AST · строки 60–65

```
62 Вызывает CreateStructViewForDetailsPanelIfNeeded()
64 Возвращает StructDataViewStructOnScope
```

<a id="sym-122671"></a>

## FChaosVDCameraDataComponentVisualizer::FChaosVDCameraDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.cpp, строка 67 · function

```
FChaosVDCameraDataComponentVisualizer::FChaosVDCameraDataComponentVisualizer()
```

AST · строки 67–71

```
69 Вызывает RegisterVisualizerMenus()
70 Записывает в InspectorTabID значение FChaosVDTabID::DetailsPanel
```

<a id="sym-122672"></a>

## FChaosVDCameraDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.cpp, строка 73 · function

```
void FChaosVDCameraDataComponentVisualizer::RegisterVisualizerMenus()
```

AST · строки 73–86

```
76 Объявляет — FName MenuSection("CameraDataVisualization.Show");
77 Объявляет — FText MenuSectionLabel = LOCTEXT("CameraDataShowMenuLabel", "Camera Data Visualization");
78 Объявляет — FText FlagsMenuLabel = LOCTEXT("CameraDataFlagsMenuLabel", "Camera Data Flags");
79 Объявляет — FText FlagsMenuTooltip = LOCTEXT("CameraDataFlagsMenuToolTip", "Set of flags to enable/disable visibility of camera data visualization");
80 Объявляет — FSlateIcon FlagsMenuIcon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ClassIcon.CameraComponent");
82 Объявляет — FText SettingsMenuLabel = LOCTEXT("CameraDataSettingsMenuLabel", "Camera Data Visualization Settings");
83 Объявляет — FText SettingsMenuTooltip = LOCTEXT("CameraDataSettingsMenuToolTip", "Options to change how the camera data is debug drawn");
85 Вызывает CreateGenericVisualizerMenu<UChaosVDCameraDataSettings, EChaosVDCameraDataVisualizationFlags>(FName("ChaosVDViewportToolbarBase.Show"), MenuSection, MenuSectionLabel, FlagsMenuLabel, FlagsMenuTooltip, FlagsMenuIcon, SettingsMenuLabel, SettingsMenuTooltip)
```

<a id="sym-122673"></a>

## FChaosVDCameraDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.cpp, строка 88 · function

```
void FChaosVDCameraDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 88–140

```
90 Объявляет — const UChaosVDCameraDataComponent* DataComponent = Cast<UChaosVDCameraDataComponent>(Component);
91 Если (!DataComponent)
93   Завершает вызов без значения
96 Объявляет — AChaosVDDataContainerBaseActor* DataInfoActor = Cast<AChaosVDDataContainerBaseActor>(Component->GetOwner());
97 Если (!DataInfoActor)
99   Завершает вызов без значения
102 Если (!DataInfoActor->IsVisible())
104   Завершает вызов без значения
107 Объявляет — const TSharedPtr<FChaosVDScene> CVDScene = DataInfoActor->GetScene().Pin();
108 Если (!CVDScene)
110   Завершает вызов без значения
113 Объявляет — FChaosVDCameraVisualizationDataContext VisualizationContext;
114 Записывает в VisualizationContext.CVDScene значение CVDScene
115 Записывает в VisualizationContext.SpaceTransform значение DataInfoActor->GetSimulationTransform()
116 Записывает в VisualizationContext.SolverDataSelectionObject значение CVDScene->GetSolverDataSelectionObject().Pin()
117 Записывает в VisualizationContext.DataComponent значение DataComponent
119 Если (const UChaosVDCameraDataSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCameraDataSettings>())
121   Записывает в VisualizationContext.VisualizationFlags значение static_cast<uint32>(UChaosVDCameraDataSettings::GetDataVisualizationFlags())
122   Записывает в VisualizationContext.DebugDrawSettings значение EditorSettings
123   Записывает в VisualizationContext.DepthPriority значение EditorSettings->DepthPriority
126 Если (!VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCameraDataVisualizationFlags::EnableDraw))
128   Завершает вызов без значения
131 Объявляет — TConstArrayView<TSharedPtr<FChaosVDCameraDataWrapper>> CameraData = DataComponent->GetCameraData();
133 Перебор — for (const TSharedPtr<FChaosVDCameraDataWrapper>& CameraDataWrapper : CameraData)
135   Если (CameraDataWrapper)
137     Вызывает DrawCameraTrace(View, PDI, VisualizationContext, CameraDataWrapper.ToSharedRef())
```

<a id="sym-122674"></a>

## FChaosVDCameraDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.cpp, строка 142 · function

```
bool FChaosVDCameraDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

AST · строки 142–145

```
144 Возвращает VisProxy.DataSelectionHandle && VisProxy.DataSelectionHandle->IsA<FChaosVDCameraDataWrapper>()
```

<a id="sym-122675"></a>

## FChaosVDCameraDataComponentVisualizer::DrawCameraTrace

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.cpp, строка 147 · function

```
void FChaosVDCameraDataComponentVisualizer::DrawCameraTrace(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosVDCameraVisualizationDataContext & VisualizationContext,const TSharedRef<FChaosVDCameraDataWrapper> & CameraData)
```

AST · строки 147–167

```
149 Объявляет — const UChaosVDCameraDataSettings* Settings = Cast<const UChaosVDCameraDataSettings>(VisualizationContext.DebugDrawSettings);
150 Если (!ensure(Settings))
152   Завершает вызов без значения
155 Объявляет — const FVector Center = CameraData->Position;
156 Объявляет — const FVector DirPos = Center + FRotator(CameraData->Rotation).RotateVector(FVector(42 * Settings->DirectionVectorScale, 0, 0));
159 Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Center, DirPos, FColor::Red, FText::GetEmpty(), VisualizationContext.DepthPriority, 2.0f)
161 Объявляет — constexpr FVector BoxExtents(5.0f, UE::Math::TVectorConstInit{});
163 Объявляет — FTransform LocationTransform;
164 Вызывает LocationTransform.SetLocation(Center)
166 Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, BoxExtents, FColor::Red, LocationTransform, FText::GetEmpty(), VisualizationContext.DepthPriority, 2.0f)
```

<a id="sym-122676"></a>

## FChaosVDCameraSelectionContext::operator ==

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 20 · function

```
bool FChaosVDCameraSelectionContext::operator ==(const FChaosVDCameraSelectionContext & Other) const
```

Результат определяет оператор == для левого операнда CameraData и правого операнда Other.CameraData.

AST · строки 20–23

```
22 Возвращает CameraData == Other.CameraData
```

<a id="sym-122677"></a>

## FChaosVDCameraSelectionHandle::IsSelected

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 28 · prototype

```
bool FChaosVDCameraSelectionHandle::IsSelected()
```

[Разбор связанной реализации](symbols-0123.md#sym-122668)

<a id="sym-122678"></a>

## FChaosVDCameraSelectionHandle::CreateStructViewForDetailsPanelIfNeeded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 29 · prototype

```
void FChaosVDCameraSelectionHandle::CreateStructViewForDetailsPanelIfNeeded()
```

[Разбор связанной реализации](symbols-0123.md#sym-122669)

<a id="sym-122679"></a>

## FChaosVDCameraSelectionHandle::GetCustomDataReadOnlyStructViewForDetails

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 31 · prototype

```
TSharedPtr<FStructOnScope> FChaosVDCameraSelectionHandle::GetCustomDataReadOnlyStructViewForDetails()
```

[Разбор связанной реализации](symbols-0123.md#sym-122670)

<a id="sym-122680"></a>

## FChaosVDCameraVisualizationDataContext::IsVisualizationFlagEnabled

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 47 · function

```
bool FChaosVDCameraVisualizationDataContext::IsVisualizationFlagEnabled(EChaosVDCameraDataVisualizationFlags Flag) const
```

AST · строки 47–51

```
49 Объявляет — const EChaosVDCameraDataVisualizationFlags FlagsAsCameraDataVisFlags = static_cast<EChaosVDCameraDataVisualizationFlags>(VisualizationFlags);
50 Возвращает EnumHasAnyFlags(FlagsAsCameraDataVisFlags, Flag)
```

<a id="sym-122681"></a>

## FChaosVDCameraDataComponentVisualizer::FChaosVDCameraDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 57 · prototype

```
FChaosVDCameraDataComponentVisualizer::FChaosVDCameraDataComponentVisualizer()
```

[Разбор связанной реализации](symbols-0123.md#sym-122671)

<a id="sym-122682"></a>

## FChaosVDCameraDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 59 · prototype

```
void FChaosVDCameraDataComponentVisualizer::RegisterVisualizerMenus()
```

[Разбор связанной реализации](symbols-0123.md#sym-122672)

<a id="sym-122683"></a>

## FChaosVDCameraDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 61 · prototype

```
void FChaosVDCameraDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0123.md#sym-122673)

<a id="sym-122684"></a>

## FChaosVDCameraDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 63 · prototype

```
bool FChaosVDCameraDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

[Разбор связанной реализации](symbols-0123.md#sym-122674)

<a id="sym-122685"></a>

## FChaosVDCameraDataComponentVisualizer::DrawCameraTrace

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/CameraTraces/Visualizers/ChaosVDCameraDataComponentVisualizer.h, строка 67 · prototype

```
void FChaosVDCameraDataComponentVisualizer::DrawCameraTrace(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosVDCameraVisualizationDataContext & VisualizationContext,const TSharedRef<FChaosVDCameraDataWrapper> & CameraData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122675)

<a id="sym-122686"></a>

## FChaosVDBuiltInExtensionsModule::StartupModule

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/ChaosVDBuiltInExtensions.cpp, строка 11 · function

```
void FChaosVDBuiltInExtensionsModule::StartupModule()
```

AST · строки 11–18

```
13 Вызывает CreateAndRegisterExtensionInstance<FChaosVDGenericDebugDrawExtension>()
14 Вызывает CreateAndRegisterExtensionInstance<FChaosVDAccelerationStructuresExtension>()
15 Вызывает CreateAndRegisterExtensionInstance<FChaosVDCameraTracesExtension>()
16 Вызывает CreateAndRegisterExtensionInstance<FChaosVDParticleExtraDataExtension>()
17 Вызывает CreateAndRegisterExtensionInstance<FPerformanceMetricsExtension>()
```

<a id="sym-122687"></a>

## FChaosVDBuiltInExtensionsModule::ShutdownModule

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/ChaosVDBuiltInExtensions.cpp, строка 20 · function

```
void FChaosVDBuiltInExtensionsModule::ShutdownModule()
```

Передаёт управление UnregisterCreatedExtensions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает UnregisterCreatedExtensions()
```

<a id="sym-122688"></a>

## FChaosVDBuiltInExtensionsModule::UnregisterCreatedExtensions

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/ChaosVDBuiltInExtensions.cpp, строка 25 · function

```
void FChaosVDBuiltInExtensionsModule::UnregisterCreatedExtensions()
```

AST · строки 25–36

```
27 Перебор — for (const TWeakPtr<FChaosVDExtension>& Extension : AvailableExtensions)
29   Если (const TSharedPtr<FChaosVDExtension>& ExtensionPtr = Extension.Pin())
31     Вызывает FChaosVDExtensionsManager::Get().UnRegisterExtension(ExtensionPtr.ToSharedRef())
35 Вызывает AvailableExtensions.Reset()
```

<a id="sym-122689"></a>

## FChaosVDGenericDebugDrawExtension::FChaosVDGenericDebugDrawExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/ChaosVDGenericDebugDrawExtension.cpp, строка 14 · function

```
FChaosVDGenericDebugDrawExtension::FChaosVDGenericDebugDrawExtension()
```

AST · строки 14–19

```
14 Инициализирует — : FChaosVDExtension()
16 Вызывает DataComponentsClasses.Add(UChaosVDGenericDebugDrawDataComponent::StaticClass())
18 Записывает в ExtensionName значение FName(TEXT("FChaosVDGenericDebugDrawExtension"))
```

<a id="sym-122690"></a>

## FChaosVDGenericDebugDrawExtension::~FChaosVDGenericDebugDrawExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/ChaosVDGenericDebugDrawExtension.cpp, строка 21 · function

```
FChaosVDGenericDebugDrawExtension::~FChaosVDGenericDebugDrawExtension()
```

Передаёт управление DataComponentsClasses.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает DataComponentsClasses.Reset()
```

<a id="sym-122691"></a>

## FChaosVDGenericDebugDrawExtension::RegisterDataProcessorsInstancesForProvider

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/ChaosVDGenericDebugDrawExtension.cpp, строка 26 · function

```
void FChaosVDGenericDebugDrawExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

AST · строки 26–45

```
28 Вызывает FChaosVDExtension::RegisterDataProcessorsInstancesForProvider(InTraceProvider)
30 Объявляет — TSharedPtr<FChaosVDDebugDrawBoxDataProcessor> DebugDrawBoxesDataProcessor = MakeShared<FChaosVDDebugDrawBoxDataProcessor>();
31 Вызывает DebugDrawBoxesDataProcessor->SetTraceProvider(InTraceProvider)
32 Вызывает InTraceProvider->RegisterDataProcessor(DebugDrawBoxesDataProcessor)
34 Объявляет — TSharedPtr<FChaosVDDebugDrawLineDataProcessor> DebugDrawLinesDataProcessor = MakeShared<FChaosVDDebugDrawLineDataProcessor>();
35 Вызывает DebugDrawLinesDataProcessor->SetTraceProvider(InTraceProvider)
36 Вызывает InTraceProvider->RegisterDataProcessor(DebugDrawLinesDataProcessor)
38 Объявляет — TSharedPtr<FChaosVDDebugDrawSphereDataProcessor> DebugDrawSpheresDataProcessor = MakeShared<FChaosVDDebugDrawSphereDataProcessor>();
39 Вызывает DebugDrawSpheresDataProcessor->SetTraceProvider(InTraceProvider)
40 Вызывает InTraceProvider->RegisterDataProcessor(DebugDrawSpheresDataProcessor)
42 Объявляет — TSharedPtr<FChaosVDDebugDrawImplicitObjectDataProcessor> DebugDrawImplicitObjectDataProcessor = MakeShared<FChaosVDDebugDrawImplicitObjectDataProcessor>();
43 Вызывает DebugDrawImplicitObjectDataProcessor->SetTraceProvider(InTraceProvider)
44 Вызывает InTraceProvider->RegisterDataProcessor(DebugDrawImplicitObjectDataProcessor)
```

<a id="sym-122692"></a>

## FChaosVDGenericDebugDrawExtension::GetSolverDataComponentsClasses

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/ChaosVDGenericDebugDrawExtension.cpp, строка 47 · function

```
TConstArrayView<TSubclassOf<UActorComponent>> FChaosVDGenericDebugDrawExtension::GetSolverDataComponentsClasses()
```

AST · строки 47–50

```
49 Возвращает DataComponentsClasses
```

<a id="sym-122693"></a>

## FChaosVDGenericDebugDrawExtension::RegisterComponentVisualizers

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/ChaosVDGenericDebugDrawExtension.cpp, строка 52 · function

```
void FChaosVDGenericDebugDrawExtension::RegisterComponentVisualizers(const TSharedRef<SChaosVDMainTab> & InCVDToolKit)
```

AST · строки 52–57

```
54 Вызывает FChaosVDExtension::RegisterComponentVisualizers(InCVDToolKit)
56 Вызывает InCVDToolKit->RegisterComponentVisualizer(UChaosVDGenericDebugDrawDataComponent::StaticClass()->GetFName(), MakeShared<FChaosVDGenericDebugDrawDataComponentVisualizer>())
```

<a id="sym-122694"></a>

## FChaosVDGenericDebugDrawExtension::FChaosVDGenericDebugDrawExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/ChaosVDGenericDebugDrawExtension.h, строка 16 · prototype

```
FChaosVDGenericDebugDrawExtension::FChaosVDGenericDebugDrawExtension()
```

[Разбор связанной реализации](symbols-0123.md#sym-122689)

<a id="sym-122695"></a>

## FChaosVDGenericDebugDrawExtension::RegisterDataProcessorsInstancesForProvider

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/ChaosVDGenericDebugDrawExtension.h, строка 19 · prototype

```
void FChaosVDGenericDebugDrawExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

[Разбор связанной реализации](symbols-0123.md#sym-122691)

<a id="sym-122696"></a>

## FChaosVDGenericDebugDrawExtension::GetSolverDataComponentsClasses

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/ChaosVDGenericDebugDrawExtension.h, строка 20 · prototype

```
TConstArrayView<TSubclassOf<UActorComponent>> FChaosVDGenericDebugDrawExtension::GetSolverDataComponentsClasses()
```

[Разбор связанной реализации](symbols-0123.md#sym-122692)

<a id="sym-122697"></a>

## FChaosVDGenericDebugDrawExtension::RegisterComponentVisualizers

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/ChaosVDGenericDebugDrawExtension.h, строка 21 · prototype

```
void FChaosVDGenericDebugDrawExtension::RegisterComponentVisualizers(const TSharedRef<SChaosVDMainTab> & InCVDToolKit)
```

[Разбор связанной реализации](symbols-0123.md#sym-122693)

<a id="sym-122698"></a>

## UChaosVDGenericDebugDrawDataComponent::UChaosVDGenericDebugDrawDataComponent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 9 · function

```
UChaosVDGenericDebugDrawDataComponent::UChaosVDGenericDebugDrawDataComponent()
```

AST · строки 9–14

```
11 Вызывает SetCanEverAffectNavigation(false)
12 Записывает в bNavigationRelevant значение false
13 Записывает в PrimaryComponentTick.bCanEverTick значение false
```

<a id="sym-122699"></a>

## UChaosVDGenericDebugDrawDataComponent::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 16 · function

```
void UChaosVDGenericDebugDrawDataComponent::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

AST · строки 16–29

```
18 Вызывает Super::UpdateFromNewGameFrameData(InGameFrameData)
20 Если (TSharedPtr<FChaosVDMultiSolverDebugShapeDataContainer> MultiSolverData = InGameFrameData.GetCustomDataHandler().GetData<FChaosVDMultiSolverDebugShapeDataContainer>())
22   Объявляет — TSharedPtr<FChaosVDDebugShapeDataContainer>* SolverData = MultiSolverData->DataBySolverID.Find(SolverID);
23   Записывает в CurrentGameFrameDebugDrawData значение SolverData ? *SolverData : nullptr
25 Иначе
27   Записывает в CurrentGameFrameDebugDrawData значение nullptr
```

<a id="sym-122700"></a>

## UChaosVDGenericDebugDrawDataComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 31 · function

```
void UChaosVDGenericDebugDrawDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

AST · строки 31–34

```
33 Записывает в CurrentSolverFrameDebugDrawData значение InSolverFrameData.GetCustomData().GetData<FChaosVDDebugShapeDataContainer>()
```

<a id="sym-122701"></a>

## UChaosVDGenericDebugDrawDataComponent::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 36 · function

```
void UChaosVDGenericDebugDrawDataComponent::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

AST · строки 36–39

```
38 Записывает в CurrentSolverFrameDebugDrawData значение InSolverFrameStageData.GetCustomDataHandler().GetData<FChaosVDDebugShapeDataContainer>()
```

<a id="sym-122702"></a>

## UChaosVDGenericDebugDrawDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 41 · function

```
void UChaosVDGenericDebugDrawDataComponent::ClearData()
```

AST · строки 41–46

```
43 Вызывает CurrentSolverStageDebugDrawData.Reset()
44 Вызывает CurrentSolverFrameDebugDrawData.Reset()
45 Вызывает CurrentGameFrameDebugDrawData.Reset()
```

<a id="sym-122703"></a>

## UChaosVDGenericDebugDrawDataComponent::GetDebugDrawBoxesDataView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 48 · function

```
TConstArrayView<TSharedPtr<FChaosVDDebugDrawBoxDataWrapper>> UChaosVDGenericDebugDrawDataComponent::GetDebugDrawBoxesDataView(EChaosVDDrawDataContainerSource Source) const
```

AST · строки 48–56

```
50 Если (TSharedPtr<FChaosVDDebugShapeDataContainer> DataContainer = GetShapeDataContainer(Source))
52   Возвращает DataContainer->RecordedDebugDrawBoxes
55 Возвращает TConstArrayView<TSharedPtr<FChaosVDDebugDrawBoxDataWrapper>>()
```

<a id="sym-122704"></a>

## UChaosVDGenericDebugDrawDataComponent::GetDebugDrawLinesDataView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 58 · function

```
TConstArrayView<TSharedPtr<FChaosVDDebugDrawLineDataWrapper>> UChaosVDGenericDebugDrawDataComponent::GetDebugDrawLinesDataView(EChaosVDDrawDataContainerSource Source) const
```

AST · строки 58–66

```
60 Если (TSharedPtr<FChaosVDDebugShapeDataContainer> DataContainer = GetShapeDataContainer(Source))
62   Возвращает DataContainer->RecordedDebugDrawLines
65 Возвращает TConstArrayView<TSharedPtr<FChaosVDDebugDrawLineDataWrapper>>()
```

<a id="sym-122705"></a>

## UChaosVDGenericDebugDrawDataComponent::GetDebugDrawSpheresDataView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 68 · function

```
TConstArrayView<TSharedPtr<FChaosVDDebugDrawSphereDataWrapper>> UChaosVDGenericDebugDrawDataComponent::GetDebugDrawSpheresDataView(EChaosVDDrawDataContainerSource Source) const
```

AST · строки 68–76

```
70 Если (TSharedPtr<FChaosVDDebugShapeDataContainer> DataContainer = GetShapeDataContainer(Source))
72   Возвращает DataContainer->RecordedDebugDrawSpheres
75 Возвращает TConstArrayView<TSharedPtr<FChaosVDDebugDrawSphereDataWrapper>>()
```

<a id="sym-122706"></a>

## UChaosVDGenericDebugDrawDataComponent::GetDebugDrawImplicitObjectsDataView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 78 · function

```
TConstArrayView<TSharedPtr<FChaosVDDebugDrawImplicitObjectDataWrapper>> UChaosVDGenericDebugDrawDataComponent::GetDebugDrawImplicitObjectsDataView(EChaosVDDrawDataContainerSource Source) const
```

AST · строки 78–86

```
80 Если (TSharedPtr<FChaosVDDebugShapeDataContainer> DataContainer = GetShapeDataContainer(Source))
82   Возвращает DataContainer->RecordedDebugDrawImplicitObjects
85 Возвращает TConstArrayView<TSharedPtr<FChaosVDDebugDrawImplicitObjectDataWrapper>>()
```

<a id="sym-122707"></a>

## UChaosVDGenericDebugDrawDataComponent::GetShapeDataContainer

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.cpp, строка 88 · function

```
TSharedPtr<FChaosVDDebugShapeDataContainer> UChaosVDGenericDebugDrawDataComponent::GetShapeDataContainer(EChaosVDDrawDataContainerSource Source) const
```

AST · строки 88–101

```
90 Выбор ветви — switch (Source)
92   Ветка EChaosVDDrawDataContainerSource::SolverFrame
93     Возвращает CurrentSolverFrameDebugDrawData
94   Ветка EChaosVDDrawDataContainerSource::SolverStage
95     Возвращает CurrentSolverStageDebugDrawData
96   Ветка EChaosVDDrawDataContainerSource::GameFrame
97     Возвращает CurrentGameFrameDebugDrawData
98   Ветка default
99     Возвращает nullptr
```

<a id="sym-122708"></a>

## UChaosVDGenericDebugDrawDataComponent::UChaosVDGenericDebugDrawDataComponent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 25 · prototype

```
UChaosVDGenericDebugDrawDataComponent::UChaosVDGenericDebugDrawDataComponent()
```

[Разбор связанной реализации](symbols-0123.md#sym-122698)

<a id="sym-122709"></a>

## UChaosVDGenericDebugDrawDataComponent::UpdateFromNewGameFrameData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 27 · prototype

```
void UChaosVDGenericDebugDrawDataComponent::UpdateFromNewGameFrameData(const FChaosVDGameFrameData & InGameFrameData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122699)

<a id="sym-122710"></a>

## UChaosVDGenericDebugDrawDataComponent::UpdateFromSolverFrameData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 29 · prototype

```
void UChaosVDGenericDebugDrawDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122700)

<a id="sym-122711"></a>

## UChaosVDGenericDebugDrawDataComponent::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 31 · prototype

```
void UChaosVDGenericDebugDrawDataComponent::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122701)

<a id="sym-122712"></a>

## UChaosVDGenericDebugDrawDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 33 · prototype

```
void UChaosVDGenericDebugDrawDataComponent::ClearData()
```

[Разбор связанной реализации](symbols-0123.md#sym-122702)

<a id="sym-122713"></a>

## UChaosVDGenericDebugDrawDataComponent::GetDebugDrawBoxesDataView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 35 · prototype

```
TConstArrayView<TSharedPtr<FChaosVDDebugDrawBoxDataWrapper>> UChaosVDGenericDebugDrawDataComponent::GetDebugDrawBoxesDataView(EChaosVDDrawDataContainerSource Source) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122703)

<a id="sym-122714"></a>

## UChaosVDGenericDebugDrawDataComponent::GetDebugDrawLinesDataView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 36 · prototype

```
TConstArrayView<TSharedPtr<FChaosVDDebugDrawLineDataWrapper>> UChaosVDGenericDebugDrawDataComponent::GetDebugDrawLinesDataView(EChaosVDDrawDataContainerSource Source) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122704)

<a id="sym-122715"></a>

## UChaosVDGenericDebugDrawDataComponent::GetDebugDrawSpheresDataView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 37 · prototype

```
TConstArrayView<TSharedPtr<FChaosVDDebugDrawSphereDataWrapper>> UChaosVDGenericDebugDrawDataComponent::GetDebugDrawSpheresDataView(EChaosVDDrawDataContainerSource Source) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122705)

<a id="sym-122716"></a>

## UChaosVDGenericDebugDrawDataComponent::GetDebugDrawImplicitObjectsDataView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 38 · prototype

```
TConstArrayView<TSharedPtr<FChaosVDDebugDrawImplicitObjectDataWrapper>> UChaosVDGenericDebugDrawDataComponent::GetDebugDrawImplicitObjectsDataView(EChaosVDDrawDataContainerSource Source) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122706)

<a id="sym-122717"></a>

## UChaosVDGenericDebugDrawDataComponent::GetShapeDataContainer

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Components/ChaosVDGenericDebugDrawDataComponent.h, строка 40 · prototype

```
TSharedPtr<FChaosVDDebugShapeDataContainer> UChaosVDGenericDebugDrawDataComponent::GetShapeDataContainer(EChaosVDDrawDataContainerSource Source) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122707)

<a id="sym-122718"></a>

## UChaosVDGenericDebugDrawSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Settings/ChaosVDGenericDebugDrawSettings.cpp, строка 11 · function

```
void UChaosVDGenericDebugDrawSettings::SetDataVisualizationFlags(EChaosVDGenericDebugDrawVisualizationFlags NewFlags)
```

AST · строки 11–18

```
13 Если (UChaosVDGenericDebugDrawSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGenericDebugDrawSettings>())
15   Записывает в Settings->DebugDrawFlags значение static_cast<uint32>(NewFlags)
16   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-122719"></a>

## UChaosVDGenericDebugDrawSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Settings/ChaosVDGenericDebugDrawSettings.cpp, строка 20 · function

```
EChaosVDGenericDebugDrawVisualizationFlags UChaosVDGenericDebugDrawSettings::GetDataVisualizationFlags()
```

AST · строки 20–28

```
22 Если (UChaosVDGenericDebugDrawSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGenericDebugDrawSettings>())
24   Возвращает static_cast<EChaosVDGenericDebugDrawVisualizationFlags>(Settings->DebugDrawFlags)
27 Возвращает EChaosVDGenericDebugDrawVisualizationFlags::None
```

<a id="sym-122720"></a>

## UChaosVDGenericDebugDrawSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Settings/ChaosVDGenericDebugDrawSettings.cpp, строка 30 · function

```
bool UChaosVDGenericDebugDrawSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Возвращает результат Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI с аргументами Flag, DebugDrawFlags, EChaosVDGenericDebugDrawVisualizationFlags::EnableDraw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(Flag, DebugDrawFlags, EChaosVDGenericDebugDrawVisualizationFlags::EnableDraw)
```

<a id="sym-122721"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Settings/ChaosVDGenericDebugDrawSettings.h, строка 19 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDGenericDebugDrawVisualizationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-122722"></a>

## UChaosVDGenericDebugDrawSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Settings/ChaosVDGenericDebugDrawSettings.h, строка 40 · prototype

```
void UChaosVDGenericDebugDrawSettings::SetDataVisualizationFlags(EChaosVDGenericDebugDrawVisualizationFlags NewFlags)
```

[Разбор связанной реализации](symbols-0123.md#sym-122718)

<a id="sym-122723"></a>

## UChaosVDGenericDebugDrawSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Settings/ChaosVDGenericDebugDrawSettings.h, строка 41 · prototype

```
EChaosVDGenericDebugDrawVisualizationFlags UChaosVDGenericDebugDrawSettings::GetDataVisualizationFlags()
```

[Разбор связанной реализации](symbols-0123.md#sym-122719)

<a id="sym-122724"></a>

## UChaosVDGenericDebugDrawSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Settings/ChaosVDGenericDebugDrawSettings.h, строка 43 · prototype

```
bool UChaosVDGenericDebugDrawSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0123.md#sym-122720)

<a id="sym-122725"></a>

## FChaosVDDebugDrawBoxDataProcessor::FChaosVDDebugDrawBoxDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawBoxDataProcessor.cpp, строка 10 · function

```
FChaosVDDebugDrawBoxDataProcessor::FChaosVDDebugDrawBoxDataProcessor()
```

AST · строки 10–12

```
10 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDDebugDrawBoxDataWrapper::WrapperTypeName)
11 Пустое тело функции.
```

<a id="sym-122726"></a>

## FChaosVDDebugDrawBoxDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawBoxDataProcessor.cpp, строка 14 · function

```
bool FChaosVDDebugDrawBoxDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 14–42

```
16 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
18 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
19 Если (!ensure(ProviderSharedPtr.IsValid()))
21   Возвращает false
24 Объявляет — const TSharedPtr<FChaosVDDebugDrawBoxDataWrapper> DebugDrawData = MakeShared<FChaosVDDebugDrawBoxDataWrapper>();
25 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *DebugDrawData, ProviderSharedPtr.ToSharedRef());
27 Если (bSuccess)
29   Объявляет — using namespace Chaos::VisualDebugger::Utils;
31   Объявляет — TSharedRef<FChaosVDTraceProvider> ProviderAsSharedRef = ProviderSharedPtr.ToSharedRef();
32   Объявляет — TSharedRef<FChaosVDDebugDrawBoxDataWrapper> DebugDrawDataAsSharedRef = DebugDrawData.ToSharedRef();
33   Вызывает RemapDebugDrawShapeDataSolverID(DebugDrawDataAsSharedRef, ProviderAsSharedRef)
35   Если (TSharedPtr<FChaosVDDebugShapeDataContainer> DebugDrawShapeData = GetShapeDataContainer(DebugDrawDataAsSharedRef, ProviderAsSharedRef, EShapeDataContainerAccessorFlags::MarkFrameDirty))
37     Вызывает DebugDrawShapeData->RecordedDebugDrawBoxes.Add(DebugDrawData)
41 Возвращает bSuccess
```

<a id="sym-122727"></a>

## FChaosVDDebugDrawBoxDataProcessor::FChaosVDDebugDrawBoxDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawBoxDataProcessor.h, строка 12 · prototype

```
FChaosVDDebugDrawBoxDataProcessor::FChaosVDDebugDrawBoxDataProcessor()
```

[Разбор связанной реализации](symbols-0123.md#sym-122725)

<a id="sym-122728"></a>

## FChaosVDDebugDrawBoxDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawBoxDataProcessor.h, строка 14 · prototype

```
bool FChaosVDDebugDrawBoxDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122726)

<a id="sym-122729"></a>

## Chaos::VisualDebugger::Utils::ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawDataProcessorUtils.h, строка 16 · function

```
Chaos::VisualDebugger::Utils::ENUM_CLASS_FLAGS(EShapeDataContainerAccessorFlags)
```

Границы Ctags · строки 16–74

```
21 Объявляет — EChaosVDParticleContext TracedThreadContext = InData->ThreadContext;
22 Если (InData->SolverID == INDEX_NONE)
24   Записывает в TracedThreadContext значение EChaosVDParticleContext::GameThread
27 Выбор ветви — switch (TracedThreadContext)
29   Ветка EChaosVDParticleContext::GameThread
31     Если (TSharedPtr<FChaosVDGameFrameData> CurrentFrameData = TraceProvider->GetCurrentGameFrame().Pin())
33       Если (TSharedPtr<FChaosVDMultiSolverDebugShapeDataContainer> MultiSolverData = CurrentFrameData->GetCustomDataHandler().GetOrAddDefaultData<FChaosVDMultiSolverDebugShapeDataContainer>())
35         Объявляет — TSharedPtr<FChaosVDDebugShapeDataContainer>& SolverData = MultiSolverData->DataBySolverID.FindOrAdd(InData->SolverID);
37         Если (!SolverData)
39           Записывает в SolverData значение MakeShared<FChaosVDDebugShapeDataContainer>()
42         Если (EnumHasAnyFlags(Flags, EShapeDataContainerAccessorFlags::MarkFrameDirty))
44           Вызывает CurrentFrameData->MarkDirty()
47         Возвращает SolverData
50       Возвращает nullptr
52     Выходит из ближайшего цикла или switch — break;
54   Ветка EChaosVDParticleContext::PhysicsThread
56     Объявляет — EChaosVDSolverStageAccessorFlags StageAccessorFlags = EChaosVDSolverStageAccessorFlags::None;
58     Если (FChaosVDFrameStageData* CurrentSolverStage = TraceProvider->GetCurrentSolverStageDataForCurrentFrame(InData->SolverID, StageAccessorFlags))
60       Возвращает CurrentSolverStage->GetCustomDataHandler().GetOrAddDefaultData<FChaosVDDebugShapeDataContainer>()
63     Если (FChaosVDSolverFrameData* CurrentSolverFrameData = TraceProvider->GetCurrentSolverFrame(InData->SolverID))
65       Возвращает CurrentSolverFrameData->GetCustomData().GetOrAddDefaultData<FChaosVDDebugShapeDataContainer>()
68   Ветка EChaosVDParticleContext::Invalid
69   Ветка default
70     Возвращает nullptr
73 Возвращает nullptr
```

<a id="sym-122730"></a>

## Chaos::VisualDebugger::Utils::RemapDebugDrawShapeDataSolverID

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawDataProcessorUtils.h, строка 77 · function

```
void Chaos::VisualDebugger::Utils::RemapDebugDrawShapeDataSolverID(const TSharedRef<DataType> & InData,const TSharedRef<FChaosVDTraceProvider> & TraceProvider)
```

AST · строки 77–83

```
79 Если (InData->SolverID != INDEX_NONE)
81   Записывает в InData->SolverID значение TraceProvider->GetRemappedSolverID(InData->SolverID)
```

<a id="sym-122731"></a>

## FChaosVDDebugDrawImplicitObjectDataProcessor::FChaosVDDebugDrawImplicitObjectDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawImplicitObjectDataProcessor.cpp, строка 9 · function

```
FChaosVDDebugDrawImplicitObjectDataProcessor::FChaosVDDebugDrawImplicitObjectDataProcessor()
```

AST · строки 9–11

```
9 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDDebugDrawImplicitObjectDataWrapper::WrapperTypeName)
10 Пустое тело функции.
```

<a id="sym-122732"></a>

## FChaosVDDebugDrawImplicitObjectDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawImplicitObjectDataProcessor.cpp, строка 13 · function

```
bool FChaosVDDebugDrawImplicitObjectDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 13–41

```
15 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
17 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
18 Если (!ensure(ProviderSharedPtr.IsValid()))
20   Возвращает false
23 Объявляет — const TSharedPtr<FChaosVDDebugDrawImplicitObjectDataWrapper> DebugDrawData = MakeShared<FChaosVDDebugDrawImplicitObjectDataWrapper>();
24 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *DebugDrawData, ProviderSharedPtr.ToSharedRef());
26 Если (bSuccess)
28   Объявляет — using namespace Chaos::VisualDebugger::Utils;
30   Объявляет — TSharedRef<FChaosVDTraceProvider> ProviderAsSharedRef = ProviderSharedPtr.ToSharedRef();
31   Объявляет — TSharedRef<FChaosVDDebugDrawImplicitObjectDataWrapper> DebugDrawDataAsSharedRef = DebugDrawData.ToSharedRef();
32   Вызывает RemapDebugDrawShapeDataSolverID(DebugDrawDataAsSharedRef, ProviderAsSharedRef)
34   Если (TSharedPtr<FChaosVDDebugShapeDataContainer> DebugDrawShapeData = GetShapeDataContainer(DebugDrawDataAsSharedRef, ProviderAsSharedRef, EShapeDataContainerAccessorFlags::MarkFrameDirty))
36     Вызывает DebugDrawShapeData->RecordedDebugDrawImplicitObjects.Add(DebugDrawData)
40 Возвращает bSuccess
```

<a id="sym-122733"></a>

## FChaosVDDebugDrawImplicitObjectDataProcessor::FChaosVDDebugDrawImplicitObjectDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawImplicitObjectDataProcessor.h, строка 12 · prototype

```
FChaosVDDebugDrawImplicitObjectDataProcessor::FChaosVDDebugDrawImplicitObjectDataProcessor()
```

[Разбор связанной реализации](symbols-0123.md#sym-122731)

<a id="sym-122734"></a>

## FChaosVDDebugDrawImplicitObjectDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawImplicitObjectDataProcessor.h, строка 14 · prototype

```
bool FChaosVDDebugDrawImplicitObjectDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122732)

<a id="sym-122735"></a>

## FChaosVDDebugDrawLineDataProcessor::FChaosVDDebugDrawLineDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawLineDataProcessor.cpp, строка 10 · function

```
FChaosVDDebugDrawLineDataProcessor::FChaosVDDebugDrawLineDataProcessor()
```

AST · строки 10–12

```
10 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDDebugDrawLineDataWrapper::WrapperTypeName)
11 Пустое тело функции.
```

<a id="sym-122736"></a>

## FChaosVDDebugDrawLineDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawLineDataProcessor.cpp, строка 14 · function

```
bool FChaosVDDebugDrawLineDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 14–42

```
16 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
18 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
19 Если (!ensure(ProviderSharedPtr.IsValid()))
21   Возвращает false
24 Объявляет — const TSharedPtr<FChaosVDDebugDrawLineDataWrapper> DebugDrawData = MakeShared<FChaosVDDebugDrawLineDataWrapper>();
25 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *DebugDrawData, ProviderSharedPtr.ToSharedRef());
27 Если (bSuccess)
29   Объявляет — using namespace Chaos::VisualDebugger::Utils;
31   Объявляет — TSharedRef<FChaosVDTraceProvider> ProviderAsSharedRef = ProviderSharedPtr.ToSharedRef();
32   Объявляет — TSharedRef<FChaosVDDebugDrawLineDataWrapper> DebugDrawDataAsSharedRef = DebugDrawData.ToSharedRef();
33   Вызывает RemapDebugDrawShapeDataSolverID(DebugDrawDataAsSharedRef, ProviderAsSharedRef)
35   Если (TSharedPtr<FChaosVDDebugShapeDataContainer> DebugDrawShapeData = GetShapeDataContainer(DebugDrawDataAsSharedRef, ProviderAsSharedRef, EShapeDataContainerAccessorFlags::MarkFrameDirty))
37     Вызывает DebugDrawShapeData->RecordedDebugDrawLines.Add(DebugDrawData)
41 Возвращает bSuccess
```

<a id="sym-122737"></a>

## FChaosVDDebugDrawLineDataProcessor::FChaosVDDebugDrawLineDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawLineDataProcessor.h, строка 12 · prototype

```
FChaosVDDebugDrawLineDataProcessor::FChaosVDDebugDrawLineDataProcessor()
```

[Разбор связанной реализации](symbols-0123.md#sym-122735)

<a id="sym-122738"></a>

## FChaosVDDebugDrawLineDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawLineDataProcessor.h, строка 14 · prototype

```
bool FChaosVDDebugDrawLineDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122736)

<a id="sym-122739"></a>

## FChaosVDDebugDrawSphereDataProcessor::FChaosVDDebugDrawSphereDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawSphereDataProcessor.cpp, строка 10 · function

```
FChaosVDDebugDrawSphereDataProcessor::FChaosVDDebugDrawSphereDataProcessor()
```

AST · строки 10–12

```
10 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDDebugDrawSphereDataWrapper::WrapperTypeName)
11 Пустое тело функции.
```

<a id="sym-122740"></a>

## FChaosVDDebugDrawSphereDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawSphereDataProcessor.cpp, строка 14 · function

```
bool FChaosVDDebugDrawSphereDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 14–42

```
16 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
18 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
19 Если (!ensure(ProviderSharedPtr.IsValid()))
21   Возвращает false
24 Объявляет — const TSharedPtr<FChaosVDDebugDrawSphereDataWrapper> DebugDrawData = MakeShared<FChaosVDDebugDrawSphereDataWrapper>();
25 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *DebugDrawData, ProviderSharedPtr.ToSharedRef());
27 Если (bSuccess)
29   Объявляет — using namespace Chaos::VisualDebugger::Utils;
31   Объявляет — TSharedRef<FChaosVDTraceProvider> ProviderAsSharedRef = ProviderSharedPtr.ToSharedRef();
32   Объявляет — TSharedRef<FChaosVDDebugDrawSphereDataWrapper> DebugDrawDataAsSharedRef = DebugDrawData.ToSharedRef();
33   Вызывает RemapDebugDrawShapeDataSolverID(DebugDrawDataAsSharedRef, ProviderAsSharedRef)
35   Если (TSharedPtr<FChaosVDDebugShapeDataContainer> DebugDrawShapeData = GetShapeDataContainer(DebugDrawDataAsSharedRef, ProviderAsSharedRef, EShapeDataContainerAccessorFlags::MarkFrameDirty))
37     Вызывает DebugDrawShapeData->RecordedDebugDrawSpheres.Add(DebugDrawData)
41 Возвращает bSuccess
```

<a id="sym-122741"></a>

## FChaosVDDebugDrawSphereDataProcessor::FChaosVDDebugDrawSphereDataProcessor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawSphereDataProcessor.h, строка 12 · prototype

```
FChaosVDDebugDrawSphereDataProcessor::FChaosVDDebugDrawSphereDataProcessor()
```

[Разбор связанной реализации](symbols-0123.md#sym-122739)

<a id="sym-122742"></a>

## FChaosVDDebugDrawSphereDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Trace/DataProcessors/ChaosVDDebugDrawSphereDataProcessor.h, строка 14 · prototype

```
bool FChaosVDDebugDrawSphereDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0123.md#sym-122740)

<a id="sym-122743"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::FChaosVDGenericDebugDrawDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.cpp, строка 14 · function

```
FChaosVDGenericDebugDrawDataComponentVisualizer::FChaosVDGenericDebugDrawDataComponentVisualizer()
```

Передаёт управление FChaosVDGenericDebugDrawDataComponentVisualizer::RegisterVisualizerMenus без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает FChaosVDGenericDebugDrawDataComponentVisualizer::RegisterVisualizerMenus()
```

<a id="sym-122744"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.cpp, строка 19 · function

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::RegisterVisualizerMenus()
```

AST · строки 19–31

```
21 Объявляет — FName MenuSection("GenericDebugDrawDataVisualization.Show");
22 Объявляет — FText MenuSectionLabel = LOCTEXT("GenericDebugDrawDataShowMenuLabel", "Generic Debug Draw Data Visualization");
23 Объявляет — FText FlagsMenuLabel = LOCTEXT("GenericDebugDrawDataFlagsMenuLabel", "Generic Debug Draw Data Flags");
24 Объявляет — FText FlagsMenuTooltip = LOCTEXT("GenericDebugDrawDataFlagsMenuToolTip", "Set of flags to enable/disable visibility of specific types of Debug Draw Data that are not solver related");
25 Объявляет — FSlateIcon FlagsMenuIcon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("EditorViewport.CollisionVisibility"));
27 Объявляет — FText SettingsMenuLabel = LOCTEXT("GenericDebugDrawDataSettingsMenuLabel", "Generic Debug Draw Data Visualization Settings");
28 Объявляет — FText SettingsMenuTooltip = LOCTEXT("GenericDebugDrawDataSettingsMenuToolTip", "Options to change how the recorded Generic Debug Draw Data is debug drawn");
30 Вызывает CreateGenericVisualizerMenu<UChaosVDGenericDebugDrawSettings, EChaosVDGenericDebugDrawVisualizationFlags>(FName("ChaosVDViewportToolbarBase.Show"), MenuSection, MenuSectionLabel, FlagsMenuLabel, FlagsMenuTooltip, FlagsMenuIcon, SettingsMenuLabel, SettingsMenuTooltip)
```

<a id="sym-122745"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.cpp, строка 33 · function

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawData(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

AST · строки 33–42

```
35 Вызывает DrawBoxes(PDI, View, InVisualizationContext)
37 Вызывает DrawLines(PDI, View, InVisualizationContext)
39 Вызывает DrawSpheres(PDI, View, InVisualizationContext)
41 Вызывает DrawImplicitObjects(PDI, View, InVisualizationContext)
```

<a id="sym-122746"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.cpp, строка 44 · function

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 44–94

```
46 Объявляет — const UChaosVDGenericDebugDrawDataComponent* DebugDrawDataComponent = Cast<UChaosVDGenericDebugDrawDataComponent>(Component);
48 Если (!DebugDrawDataComponent)
50   Завершает вызов без значения
54 Объявляет — AChaosVDDataContainerBaseActor* InfoActor = Cast<AChaosVDDataContainerBaseActor>(Component->GetOwner());
55 Если (!InfoActor)
57   Завершает вызов без значения
60 Если (!InfoActor->IsVisible())
62   Завершает вызов без значения
65 Объявляет — const TSharedPtr<FChaosVDScene> CVDScene = InfoActor->GetScene().Pin();
67 Объявляет — FChaosVDGenericDebugDrawDataVisualizationSettings VisualizationContext;
68 Записывает в VisualizationContext.CVDScene значение CVDScene
69 Записывает в VisualizationContext.SolverDataSelectionObject значение CVDScene->GetSolverDataSelectionObject().Pin()
70 Записывает в VisualizationContext.DataComponent значение DebugDrawDataComponent
72 Если (const UChaosVDGenericDebugDrawSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGenericDebugDrawSettings>())
74   Записывает в VisualizationContext.VisualizationFlags значение static_cast<uint32>(UChaosVDGenericDebugDrawSettings::GetDataVisualizationFlags())
75   Записывает в VisualizationContext.DebugDrawSettings значение EditorSettings
76   Записывает в VisualizationContext.DepthPriority значение EditorSettings->DepthPriority
77   Записывает в VisualizationContext.Thickness значение EditorSettings->BaseThickness
78   Записывает в VisualizationContext.bShowDebugText значение EditorSettings->bShowDebugText
81 Если (!VisualizationContext.IsVisualizationFlagEnabled(EChaosVDGenericDebugDrawVisualizationFlags::EnableDraw))
83   Завершает вызов без значения
86 Записывает в VisualizationContext.DataSource значение EChaosVDDrawDataContainerSource::GameFrame
87 Вызывает DrawData(View, PDI, VisualizationContext)
89 Записывает в VisualizationContext.DataSource значение EChaosVDDrawDataContainerSource::SolverFrame
90 Вызывает DrawData(View, PDI, VisualizationContext)
92 Записывает в VisualizationContext.DataSource значение EChaosVDDrawDataContainerSource::SolverStage
93 Вызывает DrawData(View, PDI, VisualizationContext)
```

<a id="sym-122747"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawBoxes

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.cpp, строка 96 · function

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawBoxes(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

AST · строки 96–120

```
98 Если (InVisualizationContext.IsVisualizationFlagEnabled(EChaosVDGenericDebugDrawVisualizationFlags::DrawBoxes))
100   Объявляет — TConstArrayView<TSharedPtr<FChaosVDDebugDrawBoxDataWrapper>> DebugDrawBoxesView = InVisualizationContext.DataComponent->GetDebugDrawBoxesDataView(InVisualizationContext.DataSource);
101   Перебор — for (const TSharedPtr<FChaosVDDebugDrawBoxDataWrapper>& DebugDrawBox : DebugDrawBoxesView)
103     Если (DebugDrawBox)
105       Объявляет — FVector BoxCenter = DebugDrawBox->Box.GetCenter();
106       Объявляет — FVector BoxExtent = DebugDrawBox->Box.GetExtent();
108       Если (!View->ViewFrustum.IntersectBox(BoxCenter, BoxExtent))
110         Переходит к следующей итерации — continue;
113       Объявляет — const FText& DebugText = InVisualizationContext.bShowDebugText ? FText::FromName(DebugDrawBox->Tag) : FText::GetEmpty();
115       Объявляет — FTransform BoxTransform(BoxCenter);
116       Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, BoxExtent, DebugDrawBox->Color, BoxTransform, DebugText, InVisualizationContext.DepthPriority, InVisualizationContext.Thickness)
```

<a id="sym-122748"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawLines

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.cpp, строка 122 · function

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawLines(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

AST · строки 122–149

```
124 Если (InVisualizationContext.IsVisualizationFlagEnabled(EChaosVDGenericDebugDrawVisualizationFlags::DrawLines))
126   Объявляет — TConstArrayView<TSharedPtr<FChaosVDDebugDrawLineDataWrapper>> DebugDrawLinesView = InVisualizationContext.DataComponent->GetDebugDrawLinesDataView(InVisualizationContext.DataSource);
127   Перебор — for (const TSharedPtr<FChaosVDDebugDrawLineDataWrapper>& DebugDrawLine : DebugDrawLinesView)
129     Если (DebugDrawLine)
131       Если (!View->ViewFrustum.IntersectLineSegment(DebugDrawLine->StartLocation, DebugDrawLine->EndLocation))
133         Переходит к следующей итерации — continue;
136       Объявляет — const FText& DebugText = InVisualizationContext.bShowDebugText ? FText::FromName(DebugDrawLine->Tag) : FText::GetEmpty();
138       Если (DebugDrawLine->bIsArrow)
140         Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, DebugDrawLine->StartLocation, DebugDrawLine->EndLocation, DebugText, DebugDrawLine->Color, InVisualizationContext.DepthPriority, InVisualizationContext.Thickness)
142       Иначе
144         Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, DebugDrawLine->StartLocation, DebugDrawLine->EndLocation, DebugDrawLine->Color, DebugText, InVisualizationContext.DepthPriority, InVisualizationContext.Thickness)
```

<a id="sym-122749"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawSpheres

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.cpp, строка 151 · function

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawSpheres(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

AST · строки 151–172

```
153 Если (InVisualizationContext.IsVisualizationFlagEnabled(EChaosVDGenericDebugDrawVisualizationFlags::DrawSpheres))
155   Объявляет — TConstArrayView<TSharedPtr<FChaosVDDebugDrawSphereDataWrapper>> DebugDrawSpheres = InVisualizationContext.DataComponent->GetDebugDrawSpheresDataView(InVisualizationContext.DataSource);
156   Перебор — for (const TSharedPtr<FChaosVDDebugDrawSphereDataWrapper>& DebugDrawSphere : DebugDrawSpheres)
158     Если (DebugDrawSphere)
160       Если (!View->ViewFrustum.IntersectSphere(DebugDrawSphere->Origin, DebugDrawSphere->Radius))
162         Переходит к следующей итерации — continue;
165       Объявляет — const FText& DebugText = InVisualizationContext.bShowDebugText ? FText::FromName(DebugDrawSphere->Tag) : FText::GetEmpty();
166       Объявляет — constexpr int32 Segments = 12;
168       Вызывает FChaosVDDebugDrawUtils::DrawSphere(PDI, DebugDrawSphere->Origin, DebugDrawSphere->Radius, Segments, DebugDrawSphere->Color, DebugText, InVisualizationContext.DepthPriority, InVisualizationContext.Thickness)
```

<a id="sym-122750"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawImplicitObjects

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.cpp, строка 174 · function

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawImplicitObjects(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

AST · строки 174–210

```
176 Объявляет — using namespace Chaos;
178 Объявляет — TSharedPtr<FChaosVDScene> CVDScene = InVisualizationContext.CVDScene.Pin();
180 Если (!CVDScene)
182   Завершает вызов без значения
185 Если (InVisualizationContext.IsVisualizationFlagEnabled(EChaosVDGenericDebugDrawVisualizationFlags::DrawImplicitObjects))
187   Объявляет — TConstArrayView<TSharedPtr<FChaosVDDebugDrawImplicitObjectDataWrapper>> DebugDrawImplicitObjects = InVisualizationContext.DataComponent->GetDebugDrawImplicitObjectsDataView(InVisualizationContext.DataSource);
188   Перебор — for (const TSharedPtr<FChaosVDDebugDrawImplicitObjectDataWrapper>& DebugDrawImplicitObjectData : DebugDrawImplicitObjects)
190     Если (DebugDrawImplicitObjectData)
192       Если (FConstImplicitObjectPtr LoadedGeometry = CVDScene->GetUpdatedGeometry(DebugDrawImplicitObjectData->ImplicitObjectHash))
194         Объявляет — FAABB3 Bounds = LoadedGeometry->CalculateTransformedBounds(DebugDrawImplicitObjectData->ParentTransform);
195         Если (!View->ViewFrustum.IntersectBox(Bounds.Center(), Bounds.Extents()))
197           Переходит к следующей итерации — continue;
200         Если (InVisualizationContext.bShowDebugText)
202           Вызывает FChaosVDDebugDrawUtils::DrawText(FText::FromName(DebugDrawImplicitObjectData->Tag), DebugDrawImplicitObjectData->ParentTransform.GetLocation(), DebugDrawImplicitObjectData->Color, EChaosVDDebugDrawTextLocationMode::World)
205         Вызывает FChaosVDDebugDrawUtils::DrawImplicitObject(PDI, CVDScene->GetGeometryGenerator().Pin(), LoadedGeometry, DebugDrawImplicitObjectData->ParentTransform, DebugDrawImplicitObjectData->Color, FText::GetEmpty(), InVisualizationContext.DepthPriority, InVisualizationContext.Thickness)
```

<a id="sym-122751"></a>

## FChaosVDGenericDebugDrawDataVisualizationSettings::IsVisualizationFlagEnabled

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 26 · function

```
bool FChaosVDGenericDebugDrawDataVisualizationSettings::IsVisualizationFlagEnabled(EChaosVDGenericDebugDrawVisualizationFlags Flag) const
```

AST · строки 26–30

```
28 Объявляет — const EChaosVDGenericDebugDrawVisualizationFlags FlagsAsGenericDebugDrawVisualizationVisFlags = static_cast<EChaosVDGenericDebugDrawVisualizationFlags>(VisualizationFlags);
29 Возвращает EnumHasAnyFlags(FlagsAsGenericDebugDrawVisualizationVisFlags, Flag)
```

<a id="sym-122752"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::FChaosVDGenericDebugDrawDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 37 · prototype

```
FChaosVDGenericDebugDrawDataComponentVisualizer::FChaosVDGenericDebugDrawDataComponentVisualizer()
```

[Разбор связанной реализации](symbols-0123.md#sym-122743)

<a id="sym-122753"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 39 · prototype

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::RegisterVisualizerMenus()
```

[Разбор связанной реализации](symbols-0123.md#sym-122744)

<a id="sym-122754"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 41 · function

```
bool FChaosVDGenericDebugDrawDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-122755"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 43 · prototype

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0123.md#sym-122746)

<a id="sym-122756"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 45 · prototype

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawData(const FSceneView * View,FPrimitiveDrawInterface * PDI,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

[Разбор связанной реализации](symbols-0123.md#sym-122745)

<a id="sym-122757"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawBoxes

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 47 · prototype

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawBoxes(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

[Разбор связанной реализации](symbols-0123.md#sym-122747)

<a id="sym-122758"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawLines

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 48 · prototype

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawLines(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

[Разбор связанной реализации](symbols-0123.md#sym-122748)

<a id="sym-122759"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawSpheres

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 49 · prototype

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawSpheres(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

[Разбор связанной реализации](symbols-0123.md#sym-122749)

<a id="sym-122760"></a>

## FChaosVDGenericDebugDrawDataComponentVisualizer::DrawImplicitObjects

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/GenericDebugDraw/Visualizers/ChaosVDGenericDebugDrawDataComponentVisualizer.h, строка 50 · prototype

```
void FChaosVDGenericDebugDrawDataComponentVisualizer::DrawImplicitObjects(FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDGenericDebugDrawDataVisualizationSettings & InVisualizationContext)
```

[Разбор связанной реализации](symbols-0123.md#sym-122750)

<a id="sym-122761"></a>

## FChaosVDParticleExtraDataExtension::FChaosVDParticleExtraDataExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/ParticleExtraData/ChaosVDParticleExtraDataExtension.cpp, строка 8 · function

```
FChaosVDParticleExtraDataExtension::FChaosVDParticleExtraDataExtension()
```

AST · строки 8–11

```
10 Записывает в ExtensionName значение FName(TEXT("FChaosVDParticleExtraDataExtension"))
```

<a id="sym-122762"></a>

## FChaosVDParticleExtraDataExtension::RegisterDataProcessorsInstancesForProvider

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/ParticleExtraData/ChaosVDParticleExtraDataExtension.cpp, строка 13 · function

```
void FChaosVDParticleExtraDataExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

AST · строки 13–20

```
15 Вызывает FChaosVDExtension::RegisterDataProcessorsInstancesForProvider(InTraceProvider)
17 Объявляет — TSharedPtr<FChaosVDParticleExtraDataProcessor> Processor = MakeShared<FChaosVDParticleExtraDataProcessor>();
18 Вызывает Processor->SetTraceProvider(InTraceProvider)
19 Вызывает InTraceProvider->RegisterDataProcessor(Processor)
```

<a id="sym-122763"></a>

## FChaosVDParticleExtraDataExtension::FChaosVDParticleExtraDataExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/ParticleExtraData/ChaosVDParticleExtraDataExtension.h, строка 16 · prototype

```
FChaosVDParticleExtraDataExtension::FChaosVDParticleExtraDataExtension()
```

[Разбор связанной реализации](symbols-0123.md#sym-122761)

<a id="sym-122764"></a>

## FChaosVDParticleExtraDataExtension::~FChaosVDParticleExtraDataExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/ParticleExtraData/ChaosVDParticleExtraDataExtension.h, строка 17 · prototype

```
FChaosVDParticleExtraDataExtension::~FChaosVDParticleExtraDataExtension()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-122765"></a>

## FChaosVDParticleExtraDataExtension::RegisterDataProcessorsInstancesForProvider

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/ParticleExtraData/ChaosVDParticleExtraDataExtension.h, строка 19 · prototype

```
void FChaosVDParticleExtraDataExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

[Разбор связанной реализации](symbols-0123.md#sym-122762)

<a id="sym-122766"></a>

## FChaosVDMetricsSettings::GetMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 11 · function

```
double FChaosVDMetricsSettings::GetMinThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity) const
```

AST · строки 11–23

```
13 Выбор ветви — switch (Complexity)
15   Ветка ChaosVDCollisionComplexityFilteringOptions::Simple
16     Возвращает SimpleMinThreshold
17   Ветка ChaosVDCollisionComplexityFilteringOptions::Complex
18     Возвращает ComplexMinThreshold
19   Ветка ChaosVDCollisionComplexityFilteringOptions::All
20     Возвращает AllMinThreshold
22 Возвращает 0
```

<a id="sym-122767"></a>

## FChaosVDMetricsSettings::SetMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 25 · function

```
void FChaosVDMetricsSettings::SetMinThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,double InMin)
```

AST · строки 25–39

```
27 Выбор ветви — switch (Complexity)
29   Ветка ChaosVDCollisionComplexityFilteringOptions::Simple
30     Записывает в SimpleMinThreshold значение InMin
31     Выходит из ближайшего цикла или switch — break;
32   Ветка ChaosVDCollisionComplexityFilteringOptions::Complex
33     Записывает в ComplexMinThreshold значение InMin
34     Выходит из ближайшего цикла или switch — break;
35   Ветка ChaosVDCollisionComplexityFilteringOptions::All
36     Записывает в AllMinThreshold значение InMin
37     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-122768"></a>

## FChaosVDMetricsSettings::GetMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 41 · function

```
double FChaosVDMetricsSettings::GetMaxThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity) const
```

AST · строки 41–53

```
43 Выбор ветви — switch (Complexity)
45   Ветка ChaosVDCollisionComplexityFilteringOptions::Simple
46     Возвращает SimpleMaxThreshold
47   Ветка ChaosVDCollisionComplexityFilteringOptions::Complex
48     Возвращает ComplexMaxThreshold
49   Ветка ChaosVDCollisionComplexityFilteringOptions::All
50     Возвращает AllMaxThreshold
52 Возвращает 0
```

<a id="sym-122769"></a>

## FChaosVDMetricsSettings::SetMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 55 · function

```
void FChaosVDMetricsSettings::SetMaxThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,double InMax)
```

AST · строки 55–69

```
57 Выбор ветви — switch (Complexity)
59   Ветка ChaosVDCollisionComplexityFilteringOptions::Simple
60     Записывает в SimpleMaxThreshold значение InMax
61     Выходит из ближайшего цикла или switch — break;
62   Ветка ChaosVDCollisionComplexityFilteringOptions::Complex
63     Записывает в ComplexMaxThreshold значение InMax
64     Выходит из ближайшего цикла или switch — break;
65   Ветка ChaosVDCollisionComplexityFilteringOptions::All
66     Записывает в AllMaxThreshold значение InMax
67     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-122770"></a>

## FParticleMetricEntry::GetVolumeSafe

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 71 · function

```
double FParticleMetricEntry::GetVolumeSafe()
```

AST · строки 71–78

```
73 Объявляет — const FVector& Extents = ParticleBounds.GetExtent();
75 Объявляет — FVector Bounded = FVector::Max(Extents, FVector(100));
77 Возвращает (Bounded.X * Bounded.Y * Bounded.Z) * 8 / 1000000
```

<a id="sym-122771"></a>

## FParticleMetricEntry::GetMetric

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 80 · function

```
double FParticleMetricEntry::GetMetric(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metric)
```

AST · строки 80–113

```
82 Выбор ветви — switch (Complexity)
84   Ветка ChaosVDCollisionComplexityFilteringOptions::Simple
85     Выбор ветви — switch (Metric)
87       Ветка ChaosVDParticleMetricsType::PrimitiveDensity
88         Возвращает SimplePrimitives / GetVolumeSafe()
89       Ветка ChaosVDParticleMetricsType::MemoryUsage
90         Возвращает SimpleMemoryUsage
92     Выходит из ближайшего цикла или switch — break;
93   Ветка ChaosVDCollisionComplexityFilteringOptions::Complex
94     Выбор ветви — switch (Metric)
96       Ветка ChaosVDParticleMetricsType::PrimitiveDensity
97         Возвращает ComplexPrimitives / GetVolumeSafe()
98       Ветка ChaosVDParticleMetricsType::MemoryUsage
99         Возвращает ComplexMemoryUsage
101     Выходит из ближайшего цикла или switch — break;
102   Ветка ChaosVDCollisionComplexityFilteringOptions::All
103     Выбор ветви — switch (Metric)
105       Ветка ChaosVDParticleMetricsType::PrimitiveDensity
106         Возвращает AllPrimitives / GetVolumeSafe()
107       Ветка ChaosVDParticleMetricsType::MemoryUsage
108         Возвращает SimpleMemoryUsage + ComplexMemoryUsage
110     Выходит из ближайшего цикла или switch — break;
112 Возвращает 0
```

<a id="sym-122772"></a>

## FParticleMetricEntry::Aggregate

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 115 · function

```
void FParticleMetricEntry::Aggregate(FParticleMetricEntry & Metric)
```

AST · строки 115–122

```
117 Обновляет SimplePrimitives операцией += с Metric.SimplePrimitives
118 Обновляет SimpleMemoryUsage операцией += с Metric.SimpleMemoryUsage
119 Обновляет ComplexPrimitives операцией += с Metric.ComplexPrimitives
120 Обновляет ComplexMemoryUsage операцией += с Metric.ComplexMemoryUsage
121 Обновляет AllPrimitives операцией += с Metric.AllPrimitives
```

<a id="sym-122773"></a>

## ChaosVDMetrics::GetPrimitiveCount

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 124 · function

```
uint32 ChaosVDMetrics::GetPrimitiveCount(const Chaos::FImplicitObject * ImplicitPtr,const Chaos::EImplicitObjectType ImplicitType)
```

AST · строки 124–163

```
126 Объявляет — using namespace Chaos;
128 Выбор ветви — switch (ImplicitType)
130   Ветка ImplicitObjectType::Box
131   Ветка ImplicitObjectType::Capsule
132   Ветка ImplicitObjectType::Sphere
134     Возвращает 1
136   Ветка ImplicitObjectType::Convex
138     Если (const FConvex* AsConvex = ImplicitPtr->template AsA<FConvex>())
140       Возвращает AsConvex->NumPlanes()
143     Выходит из ближайшего цикла или switch — break;
144   Ветка ImplicitObjectType::TriangleMesh
146     Если (const FTriangleMeshImplicitObject* AsTriMesh = ImplicitPtr->template AsA<FTriangleMeshImplicitObject>())
148       Возвращает AsTriMesh->Elements().GetNumTriangles()
151     Выходит из ближайшего цикла или switch — break;
152   Ветка ImplicitObjectType::HeightField
154     Если (const FHeightField* AsHeightField = ImplicitPtr->template AsA<FHeightField>())
156       Возвращает AsHeightField->GetNumCols() * AsHeightField->GetNumRows()
159     Выходит из ближайшего цикла или switch — break;
162 Возвращает 0
```

<a id="sym-122774"></a>

## ChaosVDMetrics::GetMemoryUsage

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 165 · function

```
uint32 ChaosVDMetrics::GetMemoryUsage(const Chaos::FImplicitObject * ImplicitPtr,const Chaos::EImplicitObjectType ImplicitType)
```

AST · строки 165–229

```
167 Объявляет — using namespace Chaos;
169 Выбор ветви — switch (ImplicitType)
171   Ветка ImplicitObjectType::Box
173     Возвращает sizeof(TBox<double, 3>)
175   Ветка ImplicitObjectType::Capsule
177     Возвращает sizeof(Chaos::FCapsule)
179   Ветка ImplicitObjectType::Sphere
181     Возвращает sizeof(Chaos::TSphere<double, 3>)
183   Ветка ImplicitObjectType::Convex
186     Если (FConvex* AsConvex = const_cast<FConvex*>(ImplicitPtr->template AsA<FConvex>()))
188       Объявляет — FArchiveCountMem CountMem(nullptr);
189       Вызывает CountMem.SetIsSaving(true)
190       Вызывает CountMem.SetIsPersistent(false)
191       Объявляет — Chaos::FChaosArchive ChaosAr(CountMem);
192       Вызывает AsConvex->Serialize(ChaosAr)
193       Возвращает CountMem.GetNum()
196     Выходит из ближайшего цикла или switch — break;
197   Ветка ImplicitObjectType::TriangleMesh
200     Если (FTriangleMeshImplicitObject* AsTriMesh = const_cast<FTriangleMeshImplicitObject*>(ImplicitPtr->template AsA<FTriangleMeshImplicitObject>()))
202       Объявляет — FArchiveCountMem CountMem(nullptr);
203       Вызывает CountMem.SetIsSaving(true)
204       Вызывает CountMem.SetIsPersistent(false)
205       Объявляет — Chaos::FChaosArchive ChaosAr(CountMem);
206       Вызывает ChaosAr.GetArchiveState().SetShouldSkipUpdateCustomVersion(true)
207       Вызывает AsTriMesh->Serialize(ChaosAr)
208       Возвращает CountMem.GetNum()
211     Выходит из ближайшего цикла или switch — break;
212   Ветка ImplicitObjectType::HeightField
215     Если (FHeightField* AsHeightmap = const_cast<FHeightField*>(ImplicitPtr->template AsA<FHeightField>()))
217       Объявляет — FArchiveCountMem CountMem(nullptr);
218       Вызывает CountMem.SetIsSaving(true)
219       Вызывает CountMem.SetIsPersistent(false)
220       Объявляет — Chaos::FChaosArchive ChaosAr(CountMem);
221       Вызывает AsHeightmap->Serialize(ChaosAr)
222       Возвращает CountMem.GetNum()
225     Выходит из ближайшего цикла или switch — break;
228 Возвращает 0
```

<a id="sym-122775"></a>

## ChaosVDMetrics::CalculateMetrics

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 231 · function

```
void ChaosVDMetrics::CalculateMetrics(const TSharedRef<FChaosVDSceneParticle> & InParticleInstance,TWeakPtr<FChaosVDScene> WeakCVDScene,FParticleMetricEntry & OutMetrics)
```

AST · строки 231–248

```
233 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = WeakCVDScene.Pin();
234 Если (!ScenePtr)
236   Завершает вызов без значения
239 Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = InParticleInstance->GetParticleData();
241 Объявляет — Chaos::FConstImplicitObjectPtr RootGeometry = ParticleData ? ScenePtr->GetUpdatedGeometry(ParticleData->GeometryHash) : nullptr;
242 Записывает в OutMetrics.ParticleID значение ParticleData->ParticleIndex
243 Записывает в OutMetrics.SolverID значение ParticleData->SolverID
244 Записывает в OutMetrics.ParticleName значение FName(InParticleInstance->GetDisplayName())
245 Вызывает CalculateImplicitMetrics(RootGeometry, WeakCVDScene, InParticleInstance, OutMetrics, 0)
247 Записывает в OutMetrics.ParticleBounds значение InParticleInstance->GetBoundingBox()
```

<a id="sym-122776"></a>

## ChaosVDMetrics::CalculateImplicitMetrics

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.cpp, строка 252 · function

```
void ChaosVDMetrics::CalculateImplicitMetrics(Chaos::FConstImplicitObjectPtr InImplicitObject,TWeakPtr<FChaosVDScene> WeakCVDScene,const TSharedRef<FChaosVDSceneParticle> & InParticleInstance,FParticleMetricEntry & OutMetrics,int ShapeIndex)
```

AST · строки 252–350

```
254 Объявляет — using namespace Chaos;
256 Если (!InImplicitObject)
258   Завершает вызов без значения
261 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = WeakCVDScene.Pin();
262 Если (!ScenePtr)
264   Завершает вызов без значения
266 Объявляет — const bool bNeedsUnpack = ScenePtr->DoesGeometryNeedUnpacking(InImplicitObject);
267 Объявляет — FRigidTransform3 ExtractedTransform;
268 Объявляет — const FImplicitObject* ImplicitObjectToProcess = bNeedsUnpack ? ScenePtr->UnpackGeometry(InImplicitObject, ExtractedTransform) : InImplicitObject.GetReference();
270 Объявляет — bool bSimpleCollision = false;
271 Объявляет — bool bComplexCollision = false;
273 Если (InParticleInstance->GetParticleData() && InParticleInstance->GetParticleData()->CollisionDataPerShape.IsValidIndex(ShapeIndex))
275   Объявляет — const FChaosVDShapeCollisionData& Data = InParticleInstance->GetParticleData()->CollisionDataPerShape[ShapeIndex];
277   Объявляет — uint32 Flags = Data.FilterData.GetFlags();
279   Записывает в bSimpleCollision значение Flags & static_cast<uint32>(EFilterFlags::SimpleCollision)
280   Записывает в bComplexCollision значение Flags & static_cast<uint32>(EFilterFlags::ComplexCollision)
283 Объявляет — const EImplicitObjectType InnerType = GetInnerType(ImplicitObjectToProcess->GetType());
285 Объявляет — uint32 PrimitiveCount = GetPrimitiveCount(ImplicitObjectToProcess, InnerType);
286 Объявляет — uint32 MemoryUsage = GetMemoryUsage(ImplicitObjectToProcess, InnerType);
288 Если (bSimpleCollision)
290   Обновляет OutMetrics.SimplePrimitives операцией += с PrimitiveCount
293   Обновляет OutMetrics.SimpleMemoryUsage операцией += с (bComplexCollision && InnerType == ImplicitObjectType::TriangleMesh) ? 0 : MemoryUsage
296 Если (bComplexCollision)
298   Обновляет OutMetrics.ComplexPrimitives операцией += с PrimitiveCount
301   Обновляет OutMetrics.ComplexMemoryUsage операцией += с (bSimpleCollision && InnerType != ImplicitObjectType::TriangleMesh) ? 0 : MemoryUsage
304 Обновляет OutMetrics.AllPrimitives операцией += с PrimitiveCount
306 Выбор ветви — switch (InnerType)
308   Ветка ImplicitObjectType::Union
309   Ветка ImplicitObjectType::UnionClustered
311     Объявляет — const bool bIsRootUnion = ShapeIndex == 0;
312     Объявляет — const bool bIsCluster = InnerType == ImplicitObjectType::UnionClustered;
314     Если (const FImplicitObjectUnion* Union = InImplicitObject->template AsA<FImplicitObjectUnion>())
316       Объявляет — const TArray<Chaos::FImplicitObjectPtr>& UnionObjects = Union->GetObjects();
317       Объявляет — int32 ObjectIndex = 0;
318       Перебор — for (const FImplicitObjectPtr& UnionImplicit : UnionObjects)
320         Если (bIsRootUnion)
322           Если (bIsCluster)
326             Если (InParticleInstance->GetParticleData() && InParticleInstance->GetParticleData()->CollisionDataPerShape.Num() == 1)
328               Записывает в ShapeIndex значение 0
331           Иначе
333             Записывает в ShapeIndex значение ObjectIndex
337         Вызывает CalculateImplicitMetrics(UnionImplicit.GetReference(), WeakCVDScene, InParticleInstance, OutMetrics, ShapeIndex)
338         Операция — ObjectIndex++
342     Выходит из ближайшего цикла или switch — break;
343   Ветка ImplicitObjectType::Transformed
345     Объявляет — const TImplicitObjectTransformed<FReal, 3>* Transformed = InImplicitObject->template GetObject<TImplicitObjectTransformed<FReal, 3>>();
346     Вызывает CalculateImplicitMetrics(Transformed->GetTransformedObject(), WeakCVDScene, InParticleInstance, OutMetrics, ShapeIndex)
348     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-122777"></a>

## FChaosVDMetricsSettings::GetMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 50 · prototype

```
double FChaosVDMetricsSettings::GetMinThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122766)

<a id="sym-122778"></a>

## FChaosVDMetricsSettings::SetMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 51 · prototype

```
void FChaosVDMetricsSettings::SetMinThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,double InMin)
```

[Разбор связанной реализации](symbols-0123.md#sym-122767)

<a id="sym-122779"></a>

## FChaosVDMetricsSettings::GetMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 53 · prototype

```
double FChaosVDMetricsSettings::GetMaxThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122768)

<a id="sym-122780"></a>

## FChaosVDMetricsSettings::SetMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 54 · prototype

```
void FChaosVDMetricsSettings::SetMaxThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,double InMax)
```

[Разбор связанной реализации](symbols-0123.md#sym-122769)

<a id="sym-122781"></a>

## FParticleMetricEntry::GetVolumeSafe

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 69 · prototype

```
double FParticleMetricEntry::GetVolumeSafe()
```

[Разбор связанной реализации](symbols-0123.md#sym-122770)

<a id="sym-122782"></a>

## FParticleMetricEntry::GetMetric

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 71 · prototype

```
double FParticleMetricEntry::GetMetric(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metric)
```

[Разбор связанной реализации](symbols-0123.md#sym-122771)

<a id="sym-122783"></a>

## FParticleMetricEntry::Aggregate

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 73 · prototype

```
void FParticleMetricEntry::Aggregate(FParticleMetricEntry & Metric)
```

[Разбор связанной реализации](symbols-0123.md#sym-122772)

<a id="sym-122784"></a>

## ChaosVDMetrics::GetPrimitiveCount

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 78 · prototype

```
uint32 ChaosVDMetrics::GetPrimitiveCount(const Chaos::FImplicitObject * ImplicitPtr,const Chaos::EImplicitObjectType ImplicitType)
```

[Разбор связанной реализации](symbols-0123.md#sym-122773)

<a id="sym-122785"></a>

## ChaosVDMetrics::GetMemoryUsage

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 79 · prototype

```
uint32 ChaosVDMetrics::GetMemoryUsage(const Chaos::FImplicitObject * ImplicitPtr,const Chaos::EImplicitObjectType ImplicitType)
```

[Разбор связанной реализации](symbols-0123.md#sym-122774)

<a id="sym-122786"></a>

## ChaosVDMetrics::CalculateMetrics

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 80 · prototype

```
void ChaosVDMetrics::CalculateMetrics(const TSharedRef<FChaosVDSceneParticle> & InParticleInstance,TWeakPtr<FChaosVDScene> WeakCVDScene,FParticleMetricEntry & OutMetrics)
```

[Разбор связанной реализации](symbols-0123.md#sym-122775)

<a id="sym-122787"></a>

## ChaosVDMetrics::CalculateImplicitMetrics

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/ChaosVDMetrics.h, строка 81 · prototype

```
void ChaosVDMetrics::CalculateImplicitMetrics(Chaos::FConstImplicitObjectPtr InImplicitObject,TWeakPtr<FChaosVDScene> WeakCVDScene,const TSharedRef<FChaosVDSceneParticle> & InParticleInstance,FParticleMetricEntry & OutMetrics,int ShapeIndex)
```

[Разбор связанной реализации](symbols-0123.md#sym-122776)

<a id="sym-122788"></a>

## FChaosVDMetricsHeatmapCommands::FChaosVDMetricsHeatmapCommands

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Commands/ChaosVDMetricsHeatmapCommands.cpp, строка 8 · function

```
FChaosVDMetricsHeatmapCommands::FChaosVDMetricsHeatmapCommands()
```

AST · строки 8–11

```
9 Инициализирует — : Super(TEXT("ChaosVDMetricsHeatmapCommands"), NSLOCTEXT("Contexts", "ChaosVDMetricsHeatmapCommands", "Grid"), NAME_None, FAppStyle::Get().GetStyleSetName())
10 Пустое тело функции.
```

<a id="sym-122789"></a>

## FChaosVDMetricsHeatmapCommands::RegisterCommands

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Commands/ChaosVDMetricsHeatmapCommands.cpp, строка 13 · function

```
void FChaosVDMetricsHeatmapCommands::RegisterCommands()
```

AST · строки 13–17

```
15 Вызывает UI_COMMAND(FocusBounds, "Focus Bounds", "Focus on the center of the map bounds", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(TrackEditorView, "Track Editor View", "Toggle Track Editor View", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-122790"></a>

## FChaosVDMetricsHeatmapCommands::FChaosVDMetricsHeatmapCommands

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Commands/ChaosVDMetricsHeatmapCommands.h, строка 13 · prototype

```
FChaosVDMetricsHeatmapCommands::FChaosVDMetricsHeatmapCommands()
```

[Разбор связанной реализации](symbols-0123.md#sym-122788)

<a id="sym-122791"></a>

## FChaosVDMetricsHeatmapCommands::~FChaosVDMetricsHeatmapCommands

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Commands/ChaosVDMetricsHeatmapCommands.h, строка 15 · prototype

```
FChaosVDMetricsHeatmapCommands::~FChaosVDMetricsHeatmapCommands()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-122792"></a>

## FChaosVDMetricsHeatmapCommands::RegisterCommands

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Commands/ChaosVDMetricsHeatmapCommands.h, строка 17 · prototype

```
void FChaosVDMetricsHeatmapCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0123.md#sym-122789)

<a id="sym-122793"></a>

## FPerformanceMetricsExtension::FPerformanceMetricsExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/PerformanceMetricsExtension.cpp, строка 11 · function

```
FPerformanceMetricsExtension::FPerformanceMetricsExtension()
```

AST · строки 11–15

```
13 Записывает в ExtensionName значение FName(TEXT("FPerformanceMetricsExtension"))
14 Вызывает FChaosVDMetricsHeatmapCommands::Register()
```

<a id="sym-122794"></a>

## FPerformanceMetricsExtension::~FPerformanceMetricsExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/PerformanceMetricsExtension.cpp, строка 16 · function

```
FPerformanceMetricsExtension::~FPerformanceMetricsExtension()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-122795"></a>

## FPerformanceMetricsExtension::RegisterCustomTabSpawners

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/PerformanceMetricsExtension.cpp, строка 19 · function

```
void FPerformanceMetricsExtension::RegisterCustomTabSpawners(const TSharedRef<SChaosVDMainTab> & InParentTabWidget)
```

AST · строки 19–24

```
21 Вызывает InParentTabWidget->RegisterTabSpawner<FPerformanceMetricsTabSpawner>(TabID)
23 Записывает в WeakCVDToolKit значение InParentTabWidget
```

<a id="sym-122796"></a>

## FPerformanceMetricsExtension::RegisterComponentVisualizers

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/PerformanceMetricsExtension.cpp, строка 26 · function

```
void FPerformanceMetricsExtension::RegisterComponentVisualizers(const TSharedRef<SChaosVDMainTab> & InCVDToolKit)
```

AST · строки 26–29

```
28 Записывает в EditorModeToolsWeakPtr значение InCVDToolKit->GetEditorModeManager().AsWeak()
```

<a id="sym-122797"></a>

## FPerformanceMetricsExtension::HandleRecordingFirstFrameLoaded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/PerformanceMetricsExtension.cpp, строка 31 · function

```
void FPerformanceMetricsExtension::HandleRecordingFirstFrameLoaded(TWeakPtr<FChaosVDPlaybackController> InController)
```

AST · строки 31–48

```
33 Если (const TSharedPtr<SChaosVDMainTab> ParentTabWidget = WeakCVDToolKit.Pin())
35   Объявляет — TWeakPtr<FPerformanceMetricsTabSpawner> WeakTabSpawner = ParentTabWidget->GetTabSpawnerInstance<FPerformanceMetricsTabSpawner>(TabID);
37   Если (TSharedPtr<FPerformanceMetricsTabSpawner> TabSpawner = WeakTabSpawner.Pin())
39     Если (TSharedPtr<FChaosVDPlaybackController> Playback = InController.Pin())
41       Если (Playback->IsRecordingLoaded())
43         Вызывает TabSpawner->HandleRecordingFirstFrameLoaded(InController)
```

<a id="sym-122798"></a>

## FPerformanceMetricsExtension::FPerformanceMetricsExtension

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/PerformanceMetricsExtension.h, строка 12 · prototype

```
FPerformanceMetricsExtension::FPerformanceMetricsExtension()
```

[Разбор связанной реализации](symbols-0123.md#sym-122793)

<a id="sym-122799"></a>

## FPerformanceMetricsExtension::RegisterCustomTabSpawners

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/PerformanceMetricsExtension.h, строка 14 · prototype

```
void FPerformanceMetricsExtension::RegisterCustomTabSpawners(const TSharedRef<SChaosVDMainTab> & InParentTabWidget)
```

[Разбор связанной реализации](symbols-0123.md#sym-122795)

<a id="sym-122800"></a>

## FPerformanceMetricsExtension::RegisterComponentVisualizers

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/PerformanceMetricsExtension.h, строка 15 · prototype

```
void FPerformanceMetricsExtension::RegisterComponentVisualizers(const TSharedRef<SChaosVDMainTab> & InCVDToolKit)
```

[Разбор связанной реализации](symbols-0123.md#sym-122796)

<a id="sym-122801"></a>

## FPerformanceMetricsExtension::HandleRecordingFirstFrameLoaded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/PerformanceMetricsExtension.h, строка 16 · prototype

```
void FPerformanceMetricsExtension::HandleRecordingFirstFrameLoaded(TWeakPtr<FChaosVDPlaybackController> InController)
```

[Разбор связанной реализации](symbols-0123.md#sym-122797)

<a id="sym-122802"></a>

## UChaosVDMetricsViewSettings::UChaosVDMetricsViewSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 10 · function

```
UChaosVDMetricsViewSettings::UChaosVDMetricsViewSettings()
```

Передаёт управление SetDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает SetDefaults()
```

<a id="sym-122803"></a>

## UChaosVDMetricsViewSettings::PostInitProperties

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 15 · function

```
void UChaosVDMetricsViewSettings::PostInitProperties()
```

AST · строки 15–21

```
17 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
19 Вызывает Super::PostInitProperties()
20 Записывает в HeatmapCellSize значение FMath::Clamp(HeatmapCellSize, SettingsBounds::MinCellSize, SettingsBounds::MaxCellSize)
```

<a id="sym-122804"></a>

## UChaosVDMetricsViewSettings::GetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 23 · function

```
uint32 UChaosVDMetricsViewSettings::GetHeatmapCellSize() const
```

AST · строки 23–26

```
25 Возвращает HeatmapCellSize
```

<a id="sym-122805"></a>

## UChaosVDMetricsViewSettings::SetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 28 · function

```
void UChaosVDMetricsViewSettings::SetHeatmapCellSize(uint32 InValue)
```

AST · строки 28–35

```
30 Если (UChaosVDMetricsViewSettings* MetricsSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDMetricsViewSettings>())
32   Записывает в MetricsSettings->HeatmapCellSize значение InValue
33   Вызывает MetricsSettings->BroadcastSettingsChanged()
```

<a id="sym-122806"></a>

## UChaosVDMetricsViewSettings::SetHeatmapCellMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 37 · function

```
void UChaosVDMetricsViewSettings::SetHeatmapCellMinThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metrics,double InMin)
```

AST · строки 37–44

```
39 Если (UChaosVDMetricsViewSettings* MetricsSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDMetricsViewSettings>())
41   Вызывает MetricsSettings->MetricSettings.Find(Metrics)->SetMinThreshold(Complexity, InMin)
42   Вызывает MetricsSettings->BroadcastSettingsChanged()
```

<a id="sym-122807"></a>

## UChaosVDMetricsViewSettings::GetHeatmapCellMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 46 · function

```
double UChaosVDMetricsViewSettings::GetHeatmapCellMinThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metrics) const
```

AST · строки 46–50

```
48 Объявляет — const FChaosVDMetricsSettings* MetricSetting = MetricSettings.Find(Metrics);
49 Возвращает MetricSetting ? MetricSettings.Find(Metrics)->GetMinThreshold(Complexity) : 0
```

<a id="sym-122808"></a>

## UChaosVDMetricsViewSettings::SetHeatmapCellMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 52 · function

```
void UChaosVDMetricsViewSettings::SetHeatmapCellMaxThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metrics,double InMax)
```

AST · строки 52–59

```
54 Если (UChaosVDMetricsViewSettings* MetricsSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDMetricsViewSettings>())
56   Вызывает MetricsSettings->MetricSettings.Find(Metrics)->SetMaxThreshold(Complexity, InMax)
57   Вызывает MetricsSettings->BroadcastSettingsChanged()
```

<a id="sym-122809"></a>

## UChaosVDMetricsViewSettings::GetHeatmapCellMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 61 · function

```
double UChaosVDMetricsViewSettings::GetHeatmapCellMaxThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metrics) const
```

AST · строки 61–65

```
63 Объявляет — const FChaosVDMetricsSettings* MetricSetting = MetricSettings.Find(Metrics);
64 Возвращает MetricSetting ? MetricSetting->GetMaxThreshold(Complexity) : 0
```

<a id="sym-122810"></a>

## UChaosVDMetricsViewSettings::SetHeatmapColorSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 67 · function

```
void UChaosVDMetricsViewSettings::SetHeatmapColorSettings(FChaosVDHeatmapColorSettings & InSettings)
```

AST · строки 67–74

```
69 Если (UChaosVDMetricsViewSettings* MetricsSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDMetricsViewSettings>())
71   Записывает в MetricsSettings->HeatmapColorSettings значение InSettings
72   Вызывает MetricsSettings->BroadcastSettingsChanged()
```

<a id="sym-122811"></a>

## UChaosVDMetricsViewSettings::GetDefaultSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 77 · function

```
const UChaosVDMetricsViewSettings * UChaosVDMetricsViewSettings::GetDefaultSettings()
```

AST · строки 77–89

```
79 Если (DefaultSettings)
81   Возвращает DefaultSettings.Get()
83 Иначе
85   Записывает в DefaultSettings значение TStrongObjectPtr<UChaosVDMetricsViewSettings>(NewObject<UChaosVDMetricsViewSettings>())
86   Вызывает DefaultSettings->SetDefaults()
87   Возвращает DefaultSettings.Get()
```

<a id="sym-122812"></a>

## UChaosVDMetricsViewSettings::SetDefaults

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.cpp, строка 91 · function

```
void UChaosVDMetricsViewSettings::SetDefaults()
```

AST · строки 91–122

```
93 Объявляет — static constexpr double SampleArea = (25 * (100* 100));
95 Объявляет — static constexpr double SimplePrimitivesBaseline = 45.5;
96 Объявляет — static constexpr double SimplePrimitivesHigh = 1455.5;
97 Объявляет — static constexpr double ComplexPrimitivesBaseline = 2450;
98 Объявляет — static constexpr double ComplexPrimitivesMax = 40000;
100 Объявляет — FChaosVDMetricsSettings& DensityDefaultSettings = MetricSettings.FindOrAdd(ChaosVDParticleMetricsType::PrimitiveDensity);
101 Записывает в DensityDefaultSettings.SimpleMinThreshold значение static_cast<float>(SimplePrimitivesBaseline / SampleArea)
102 Записывает в DensityDefaultSettings.SimpleMaxThreshold значение static_cast<float>(SimplePrimitivesHigh / SampleArea)
103 Записывает в DensityDefaultSettings.ComplexMinThreshold значение static_cast<float>(ComplexPrimitivesBaseline / SampleArea)
104 Записывает в DensityDefaultSettings.ComplexMaxThreshold значение static_cast<float>(ComplexPrimitivesMax / SampleArea)
105 Записывает в DensityDefaultSettings.AllMinThreshold значение DensityDefaultSettings.SimpleMinThreshold + DensityDefaultSettings.ComplexMinThreshold
106 Записывает в DensityDefaultSettings.AllMaxThreshold значение DensityDefaultSettings.SimpleMaxThreshold + DensityDefaultSettings.ComplexMaxThreshold
108 Объявляет — static constexpr double SimpleMemoryBaseline = 56.2587;
109 Объявляет — static constexpr double SimpleMemoryMax = 20000;
110 Объявляет — static constexpr double ComplexMemoryBaseline = 25000;
111 Объявляет — static constexpr double ComplexMemoryMax = 200000;
113 Объявляет — FChaosVDMetricsSettings& MemoryDefaultSettings = MetricSettings.FindOrAdd(ChaosVDParticleMetricsType::MemoryUsage);
114 Записывает в MemoryDefaultSettings.SimpleMinThreshold значение static_cast<float>(SimpleMemoryBaseline / SampleArea)
115 Записывает в MemoryDefaultSettings.SimpleMaxThreshold значение static_cast<float>(SimpleMemoryMax / SampleArea)
116 Записывает в MemoryDefaultSettings.ComplexMinThreshold значение static_cast<float>(ComplexMemoryBaseline / SampleArea)
117 Записывает в MemoryDefaultSettings.ComplexMaxThreshold значение static_cast<float>(ComplexMemoryMax / SampleArea)
118 Записывает в MemoryDefaultSettings.AllMinThreshold значение MemoryDefaultSettings.SimpleMinThreshold + MemoryDefaultSettings.ComplexMinThreshold
119 Записывает в MemoryDefaultSettings.AllMaxThreshold значение MemoryDefaultSettings.SimpleMaxThreshold + MemoryDefaultSettings.ComplexMaxThreshold
121 Записывает в HeatmapCellSize значение 2000
```

<a id="sym-122813"></a>

## UChaosVDMetricsViewSettings::UChaosVDMetricsViewSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 67 · prototype

```
UChaosVDMetricsViewSettings::UChaosVDMetricsViewSettings()
```

[Разбор связанной реализации](symbols-0123.md#sym-122802)

<a id="sym-122814"></a>

## UChaosVDMetricsViewSettings::PostInitProperties

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 75 · prototype

```
void UChaosVDMetricsViewSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0123.md#sym-122803)

<a id="sym-122815"></a>

## UChaosVDMetricsViewSettings::GetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 77 · prototype

```
uint32 UChaosVDMetricsViewSettings::GetHeatmapCellSize() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122804)

<a id="sym-122816"></a>

## UChaosVDMetricsViewSettings::SetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 78 · prototype

```
void UChaosVDMetricsViewSettings::SetHeatmapCellSize(uint32 InValue)
```

[Разбор связанной реализации](symbols-0123.md#sym-122805)

<a id="sym-122817"></a>

## UChaosVDMetricsViewSettings::SetHeatmapCellMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 80 · prototype

```
void UChaosVDMetricsViewSettings::SetHeatmapCellMinThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metrics,double InMin)
```

[Разбор связанной реализации](symbols-0123.md#sym-122806)

<a id="sym-122818"></a>

## UChaosVDMetricsViewSettings::GetHeatmapCellMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 81 · prototype

```
double UChaosVDMetricsViewSettings::GetHeatmapCellMinThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metrics) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122807)

<a id="sym-122819"></a>

## UChaosVDMetricsViewSettings::SetHeatmapCellMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 83 · prototype

```
void UChaosVDMetricsViewSettings::SetHeatmapCellMaxThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metrics,double InMax)
```

[Разбор связанной реализации](symbols-0123.md#sym-122808)

<a id="sym-122820"></a>

## UChaosVDMetricsViewSettings::GetHeatmapCellMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 84 · prototype

```
double UChaosVDMetricsViewSettings::GetHeatmapCellMaxThreshold(ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metrics) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122809)

<a id="sym-122821"></a>

## UChaosVDMetricsViewSettings::SetHeatmapColorSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 86 · prototype

```
void UChaosVDMetricsViewSettings::SetHeatmapColorSettings(FChaosVDHeatmapColorSettings & InSettings)
```

[Разбор связанной реализации](symbols-0123.md#sym-122810)

<a id="sym-122822"></a>

## UChaosVDMetricsViewSettings::GetDefaultSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 88 · prototype

```
const UChaosVDMetricsViewSettings * UChaosVDMetricsViewSettings::GetDefaultSettings()
```

[Разбор связанной реализации](symbols-0123.md#sym-122811)

<a id="sym-122823"></a>

## UChaosVDMetricsViewSettings::SetDefaults

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Settings/ChaosVDMetricsViewSettings.h, строка 89 · prototype

```
void UChaosVDMetricsViewSettings::SetDefaults()
```

[Разбор связанной реализации](symbols-0123.md#sym-122812)

<a id="sym-122824"></a>

## FPerformanceMetricsTabSpawner::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.cpp, строка 11 · function

```
TSharedRef<SDockTab> FPerformanceMetricsTabSpawner::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 11–35

```
13 Объявляет — TSharedRef<SDockTab> ComplexityViewerTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("ComplexityViewerTabLabel", "Complexity Viewer")) .ToolTipText(LOCTEXT("ComplexityViewerTabToolTip", "Tool that allows you to analyze the current frame and analyze the collision geometry complexity in the recorded world"));
18 Если (TSharedPtr<SChaosVDMainTab> OwnerTab = OwningTabWidget.Pin())
20   Вызывает ComplexityViewerTab->SetContent ( SAssignNew(PerfViewerTabContent, SPerfMetricsViewer, OwnerTab->GetChaosVDEngineInstance()->GetCurrentScene(), OwningTabWidget) )
24   Вызывает ComplexityViewerTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("TabIconWorldOutliner"))
26 Иначе
28   Вызывает ComplexityViewerTab->SetContent ( GenerateErrorWidget() )
33 Вызывает HandleTabSpawned(ComplexityViewerTab)
34 Возвращает ComplexityViewerTab
```

<a id="sym-122825"></a>

## FPerformanceMetricsTabSpawner::~FPerformanceMetricsTabSpawner

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.cpp, строка 37 · function

```
FPerformanceMetricsTabSpawner::~FPerformanceMetricsTabSpawner()
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-122826"></a>

## FPerformanceMetricsTabSpawner::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.cpp, строка 40 · function

```
void FPerformanceMetricsTabSpawner::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

Передаёт управление FChaosVDTabSpawnerBase::HandleTabClosed с аргументами InTabClosed. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FChaosVDTabSpawnerBase::HandleTabClosed(InTabClosed)
```

<a id="sym-122827"></a>

## FPerformanceMetricsTabSpawner::HandleTabSpawned

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.cpp, строка 45 · function

```
void FPerformanceMetricsTabSpawner::HandleTabSpawned(TSharedRef<SDockTab> InTabSpawned)
```

Передаёт управление FChaosVDTabSpawnerBase::HandleTabSpawned с аргументами InTabSpawned. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FChaosVDTabSpawnerBase::HandleTabSpawned(InTabSpawned)
```

<a id="sym-122828"></a>

## FPerformanceMetricsTabSpawner::HandleRecordingFirstFrameLoaded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.cpp, строка 50 · function

```
void FPerformanceMetricsTabSpawner::HandleRecordingFirstFrameLoaded(TWeakPtr<FChaosVDPlaybackController> InController)
```

AST · строки 50–56

```
52 Если (PerfViewerTabContent)
54   Вызывает PerfViewerTabContent->HandleRecordingFirstFrameLoaded(InController)
```

<a id="sym-122829"></a>

## FPerformanceMetricsTabSpawner::FPerformanceMetricsTabSpawner

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.h, строка 11 · function

```
FPerformanceMetricsTabSpawner::FPerformanceMetricsTabSpawner(const FName & InTabID,const TSharedPtr<FTabManager> & InTabManager,const TWeakPtr<SChaosVDMainTab> & InOwningTabWidget)
```

AST · строки 11–13

```
12 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
13 Пустое тело функции.
```

<a id="sym-122830"></a>

## FPerformanceMetricsTabSpawner::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.h, строка 14 · prototype

```
TSharedRef<SDockTab> FPerformanceMetricsTabSpawner::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0123.md#sym-122824)

<a id="sym-122831"></a>

## FPerformanceMetricsTabSpawner::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.h, строка 16 · prototype

```
void FPerformanceMetricsTabSpawner::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0123.md#sym-122826)

<a id="sym-122832"></a>

## FPerformanceMetricsTabSpawner::HandleTabSpawned

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.h, строка 17 · prototype

```
void FPerformanceMetricsTabSpawner::HandleTabSpawned(TSharedRef<SDockTab> InTabSpawned)
```

[Разбор связанной реализации](symbols-0123.md#sym-122827)

<a id="sym-122833"></a>

## FPerformanceMetricsTabSpawner::HandleRecordingFirstFrameLoaded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Tabs/PerformanceMetricsTabSpawner.h, строка 18 · prototype

```
void FPerformanceMetricsTabSpawner::HandleRecordingFirstFrameLoaded(TWeakPtr<FChaosVDPlaybackController> InController)
```

[Разбор связанной реализации](symbols-0123.md#sym-122828)

<a id="sym-122834"></a>

## Chaos::VD::PerformanceMetrics::Private::SMenuPropertyEntry::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 45 · function

```
Chaos::VD::PerformanceMetrics::Private::SMenuPropertyEntry::SLATE_BEGIN_ARGS(SMenuPropertyEntry)
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-122835"></a>

## Chaos::VD::PerformanceMetrics::Private::SMenuPropertyEntry::SLATE_ATTRIBUTE

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 47 · prototype

```
Chaos::VD::PerformanceMetrics::Private::SMenuPropertyEntry::SLATE_ATTRIBUTE(FText,Label)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-122836"></a>

## Chaos::VD::PerformanceMetrics::Private::SMenuPropertyEntry::SLATE_ARGUMENT_DEFAULT

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 50 · prototype

```
Chaos::VD::PerformanceMetrics::Private::SMenuPropertyEntry::SLATE_ARGUMENT_DEFAULT(float,ContentWidth)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-122837"></a>

## Chaos::VD::PerformanceMetrics::Private::SMenuPropertyEntry::SLATE_NAMED_SLOT

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 51 · function

```
Chaos::VD::PerformanceMetrics::Private::SMenuPropertyEntry::SLATE_NAMED_SLOT(FArguments,CheckboxContent)
```

Границы Ctags · строки 51–124

```
59 Записывает в Label значение InArgs._Label
60 Записывает в ToolTip значение InArgs._ToolTip
61 Записывает в OnResetValue значение InArgs._OnResetValue
63 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(12, 0, 0, 0) .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(16) [ InArgs._CheckboxContent.Widget ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(12, 0, 0, 0) .AutoWidth() [ SNew(SBox) .WidthOverride(InArgs._FieldWidth) [ SNew(STextBlock) .Text(Label) .ToolTipText(ToolTip) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(InArgs._ContentWidth) [ InArgs._Content.Widget ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(0, 0, 8, 0) [ SNew(SButton) .ToolTipText(LOCTEXT("ResetTooltip", "Reset")) .OnClicked(OnResetValue) .ButtonStyle(FAppStyle::Get(), "NoBorder") [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .DesiredSizeOverride(FVector2D(16, 16)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
```

<a id="sym-122838"></a>

## Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 141 · function

```
Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_BEGIN_ARGS(SNumericMenuPropertyEntry)
```

AST · строки 141–142

```
142 Пустое тело функции.
```

<a id="sym-122839"></a>

## Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ATTRIBUTE

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 143 · prototype

```
Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ATTRIBUTE(FText,Label)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-122840"></a>

## Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ARGUMENT_DEFAULT

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 146 · prototype

```
Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ARGUMENT_DEFAULT(float,ContentWidth)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-122841"></a>

## Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ATTRIBUTE

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 147 · prototype

```
Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ATTRIBUTE(TOptional<double>,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-122842"></a>

## Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ATTRIBUTE

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 149 · prototype

```
Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ATTRIBUTE(TOptional<double>,MaxValue)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-122843"></a>

## Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ARGUMENT_DEFAULT

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 150 · prototype

```
Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_ARGUMENT_DEFAULT(int,MaxDecimals)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-122844"></a>

## Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_EVENT

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 151 · function

```
Chaos::VD::PerformanceMetrics::Private::SNumericMenuPropertyEntry::SLATE_EVENT(FOnValueChangedDelegate,OnValueChanged)
```

Границы Ctags · строки 151–181

```
158 Операция — ChildSlot [ SNew(SMenuPropertyEntry) .Label(InArgs._Label) .ToolTip(InArgs._ToolTip) .FieldWidth(InArgs._FieldWidth) .ContentWidth(InArgs._ContentWidth) .OnResetValue(InArgs._OnResetValue) [ SNew(SNumericEntryBox<double>) .MinFractionalDigits(0) .MaxFractionalDigits(InArgs._MaxDecimals) .ToolTipText(InArgs._ToolTip) .AllowSpin(false) .MinValue(InArgs._MinValue) .MaxValue(InArgs._MaxValue) .MinSliderValue(InArgs._MinValue) .MaxSliderValue(InArgs._MaxValue) .Value(InArgs._Value) .OnValueChanged(InArgs._OnValueChanged) .OnValueCommitted(InArgs._OnValueCommitted) ] ]
```

<a id="sym-122845"></a>

## Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 192 · function

```
Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::SLATE_BEGIN_ARGS(SColorMenuPropertyEntry)
```

AST · строки 192–193

```
193 Пустое тело функции.
```

<a id="sym-122846"></a>

## Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::SLATE_ATTRIBUTE

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 194 · prototype

```
Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::SLATE_ATTRIBUTE(FText,Label)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-122847"></a>

## Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::SLATE_ARGUMENT_DEFAULT

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 197 · prototype

```
Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::SLATE_ARGUMENT_DEFAULT(float,ContentWidth)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-122848"></a>

## Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::SLATE_ATTRIBUTE

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 198 · function

```
Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::SLATE_ATTRIBUTE(FColor,Color)
```

Границы Ctags · строки 198–231

```
206 Записывает в Color значение InArgs._Color
207 Записывает в OnColorChanged значение InArgs._OnColorChanged
209 Объявляет — static const FVector2D ColorBlockSize(20.0f, 20.0f);
210 Объявляет — static const FVector4 ColorBlockCornerRadius(4.0f, 4.0f, 4.0f, 4.0f);
212 Операция — ChildSlot [ SNew(SMenuPropertyEntry) .Label(InArgs._Label) .ToolTip(InArgs._ToolTip) .FieldWidth(InArgs._FieldWidth) .ContentWidth(InArgs._ContentWidth) .OnResetValue(InArgs._OnResetValue) [ SNew(SColorBlock) .Size(ColorBlockSize) .ToolTipText(InArgs._ToolTip) .CornerRadius(ColorBlockCornerRadius) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .UseSRGB(true) .Color(this, &SColorMenuPropertyEntry::GetColor) .OnMouseButtonDown(this, &SColorMenuPropertyEntry::OnColorBlockClicked) ] ]
```

<a id="sym-122849"></a>

## Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::GetColor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 234 · function

```
FLinearColor Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::GetColor() const
```

AST · строки 234–237

```
236 Возвращает FLinearColor(Color.Get())
```

<a id="sym-122850"></a>

## Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::OnColorBlockClicked

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 239 · function

```
FReply Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::OnColorBlockClicked(const FGeometry &,const FPointerEvent &)
```

AST · строки 239–248

```
241 Объявляет — FColorPickerArgs PickerArgs;
242 Записывает в PickerArgs.bUseAlpha значение false
243 Записывает в PickerArgs.DisplayGamma значение MakeAttributeUObject<float>(GEngine, &UEngine::GetDisplayGamma)
244 Записывает в PickerArgs.InitialColor значение Color.Get()
245 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &ThisClass::OnColorCommitted)
246 Вызывает OpenColorPicker(PickerArgs)
247 Возвращает FReply::Handled()
```

<a id="sym-122851"></a>

## Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::OnColorCommitted

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 250 · function

```
void Chaos::VD::PerformanceMetrics::Private::SColorMenuPropertyEntry::OnColorCommitted(FLinearColor LinearColor)
```

AST · строки 250–253

```
252 Вызывает OnColorChanged.ExecuteIfBound(LinearColor.ToFColor(true))
```

<a id="sym-122852"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 261 · function

```
SLATE_IMPLEMENT_WIDGET(SCVDMetricsHeatmapToolbar)
```

Границы Ctags · строки 261–265

```
264 Пустое тело функции.
```

<a id="sym-122853"></a>

## SCVDMetricsHeatmapToolbar::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 267 · function

```
void SCVDMetricsHeatmapToolbar::Construct(const FArguments & InArgs,TSharedPtr<FChaosVDMetricsViewerState> InViewerState)
```

AST · строки 267–304

```
269 Записывает в CommandList значение InArgs._EditorCommands
271 Вызывает check(CommandList)
273 Записывает в ViewerState значение InViewerState
276 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewportToolBar.Background")) .Cursor(EMouseCursor::Default) [ SNew(SHorizontalBox) // Options menu +SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 1.0f) [ SNew(SEditorViewportToolbarMenu) .Image("EditorViewportToolBar.OptionsDropdown") .ParentToolBar(SharedThis(this)) .OnGetMenuContent(this, &SCVDMetricsHeatmapToolbar::GenerateOptionsMenu) ] // Focus menu +SHorizontalBox::Slot() .Padding(4.0f, 1.0f) .HAlign(HAlign_Right) [ GenerateFocusMenu() ] ] ]
```

<a id="sym-122854"></a>

## SCVDMetricsHeatmapToolbar::GenerateOptionsMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 306 · function

```
TSharedRef<SWidget> SCVDMetricsHeatmapToolbar::GenerateOptionsMenu()
```

AST · строки 306–320

```
308 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
310 Вызывает RegisterOptionsMenu()
312 Объявляет — FToolMenuContext MenuContext(CommandList);
316 Объявляет — UToolMenuWidgetCollectionContext* WidgetCollection = UToolMenuWidgetCollectionContext::Get(MenuContext);
317 Вызывает WidgetCollection->AddWidget(SharedThis(this))
319 Возвращает UToolMenus::Get()->GenerateWidget(Private::ToolbarOptionsMenuName, MenuContext)
```

<a id="sym-122855"></a>

## SCVDMetricsHeatmapToolbar::GenerateFocusMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 322 · function

```
TSharedRef<SWidget> SCVDMetricsHeatmapToolbar::GenerateFocusMenu() const
```

AST · строки 322–333

```
324 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
326 Вызывает RegisterFocusMenu()
328 Объявляет — const FToolMenuContext MenuContext(CommandList);
332 Возвращает UToolMenus::Get()->GenerateWidget(Private::FocusMenuName, MenuContext)
```

<a id="sym-122856"></a>

## SCVDMetricsHeatmapToolbar::RegisterOptionsMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 335 · function

```
void SCVDMetricsHeatmapToolbar::RegisterOptionsMenu()
```

AST · строки 335–372

```
337 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
339 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
340 Если (!ToolMenus || ToolMenus->IsMenuRegistered(Private::ToolbarOptionsMenuName))
342   Завершает вызов без значения
345 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
346 Объявляет — UToolMenu* OptionsMenu = ToolMenus->RegisterMenu(Private::ToolbarOptionsMenuName);
347 Записывает в OptionsMenu->bSearchable значение false
351 Вызывает OptionsMenu->AddDynamicSection(Private::MetricSettingsName, FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { const UToolMenuWidgetCollectionContext* WidgetCollection = UToolMenuWidgetCollectionContext::Get(Menu->Context); const TSharedRef<SCVDMetricsHeatmapToolbar> OwningWidget = WidgetCollection->FindWidget<SCVDMetricsHeatmapToolbar>().ToSharedRef(); OwningWidget->PopulateMenuMetricSettings( Menu->AddSection(Private::MetricSettingsName, LOCTEXT("MetricSettings", "Heatmap Metric Settings")) ); }))
363 Вызывает OptionsMenu->AddDynamicSection(Private::HeatmapColorSettingsName, FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { const UToolMenuWidgetCollectionContext* WidgetCollection = UToolMenuWidgetCollectionContext::Get(Menu->Context); const TSharedRef<SCVDMetricsHeatmapToolbar> OwningWidget = WidgetCollection->FindWidget<SCVDMetricsHeatmapToolbar>().ToSharedRef(); OwningWidget->PopulateMenuHeatmapColorSettings( Menu->AddSection(Private::HeatmapColorSettingsName, LOCTEXT("HeatmapSettings", "Heatmap Color Settings")) ); }))
```

<a id="sym-122857"></a>

## SCVDMetricsHeatmapToolbar::RegisterOptionsMenu::__anon101b39be0102

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 352 · function

```
SCVDMetricsHeatmapToolbar::RegisterOptionsMenu::__anon101b39be0102(UToolMenu* Menu)
```

Лямбда AST · строки 352–359

```
351 Захват лямбды — []
353 Объявляет — const UToolMenuWidgetCollectionContext* WidgetCollection = UToolMenuWidgetCollectionContext::Get(Menu->Context);
354 Объявляет — const TSharedRef<SCVDMetricsHeatmapToolbar> OwningWidget = WidgetCollection->FindWidget<SCVDMetricsHeatmapToolbar>().ToSharedRef();
356 Вызывает OwningWidget->PopulateMenuMetricSettings( Menu->AddSection(Private::MetricSettingsName, LOCTEXT("MetricSettings", "Heatmap Metric Settings")) )
```

<a id="sym-122858"></a>

## SCVDMetricsHeatmapToolbar::RegisterOptionsMenu::__anon101b39be0202

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 364 · function

```
SCVDMetricsHeatmapToolbar::RegisterOptionsMenu::__anon101b39be0202(UToolMenu* Menu)
```

Лямбда AST · строки 364–371

```
363 Захват лямбды — []
365 Объявляет — const UToolMenuWidgetCollectionContext* WidgetCollection = UToolMenuWidgetCollectionContext::Get(Menu->Context);
366 Объявляет — const TSharedRef<SCVDMetricsHeatmapToolbar> OwningWidget = WidgetCollection->FindWidget<SCVDMetricsHeatmapToolbar>().ToSharedRef();
368 Вызывает OwningWidget->PopulateMenuHeatmapColorSettings( Menu->AddSection(Private::HeatmapColorSettingsName, LOCTEXT("HeatmapSettings", "Heatmap Color Settings")) )
```

<a id="sym-122859"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 374 · function

```
void SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings(FToolMenuSection & Section)
```

AST · строки 374–480

```
376 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
378 Объявляет — static constexpr double M2ToCm2 = 10000;
379 Объявляет — static constexpr double Cm2ToM2 = 1 / M2ToCm2;
382 Объявляет — TSharedRef<SWidget> ThresholdMinValueWidget = SNew(Private::SNumericMenuPropertyEntry) .Label(LOCTEXT("ThresholdMinValueLabel", "Min Threshold")) .ToolTip(LOCTEXT("ThresholdMinValueToolTip", "Metric Min Threshold in Metric / M^2")) .MinValue(0) .MaxValue_Lambda([this](){return (ViewerState ? ViewerState->GetHeatmapCellMaxThreshold() : 0) * M2ToCm2;}) .Value_Lambda([this](){return (ViewerState ? ViewerState->GetHeatmapCellMinThreshold() : 0) * M2ToCm2;}) .OnValueChanged_Lambda([this](double NewValue) { if (ViewerState) { NewValue = FMath::Clamp(NewValue, 0, ViewerState->GetHeatmapCellMaxThreshold() * M2ToCm2); ViewerState->SetHeatmapCellMinThreshold(NewValue * Cm2ToM2, false); } }) .OnValueCommitted_Lambda([this](double NewValue, ETextCommit::Type CommitType) { if (ViewerState) { NewValue = FMath::Clamp(NewValue, 0, ViewerState->GetHeatmapCellMaxThreshold() * M2ToCm2); ViewerState->SetHeatmapCellMinThreshold(NewValue * Cm2ToM2, true); } }) .MaxDecimals(3) .OnResetValue_Lambda([this]() { if (ViewerState) { if(const UChaosVDMetricsViewSettings* DefaultSettings = UChaosVDMetricsViewSettings::GetDefaultSettings()) { ViewerState->SetHeatmapCellMinThreshold(DefaultSettings->GetHeatmapCellMinThreshold(ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric()), true); } } return FReply::Handled(); });
415 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("ThresholdMinValueWidget"), ThresholdMinValueWidget, FText::GetEmpty()))
419 Объявляет — TSharedRef<SWidget> ThresholdMaxValueWidget = SNew(Private::SNumericMenuPropertyEntry) .Label(LOCTEXT("ThresholdMaxValueLabel", "Max Threshold")) .ToolTip(LOCTEXT("ThresholdMaxValueToolTip", "Metric Max Threshold in Metric / M^2")) .MinValue_Lambda([this](){return (ViewerState ? ViewerState->GetHeatmapCellMinThreshold() : 0) * M2ToCm2;}) .MaxValue(8000) .Value_Lambda([this](){return (ViewerState ? ViewerState->GetHeatmapCellMaxThreshold() : 0) * M2ToCm2;}) .OnValueChanged_Lambda([this](double NewValue) { if (ViewerState) { NewValue = FMath::Clamp(NewValue, ViewerState->GetHeatmapCellMinThreshold() * M2ToCm2, 8000); ViewerState->SetHeatmapCellMaxThreshold(NewValue * Cm2ToM2, false); } }) .OnValueCommitted_Lambda([this](double NewValue, ETextCommit::Type CommitType) { if (ViewerState) { NewValue = FMath::Clamp(NewValue, ViewerState->GetHeatmapCellMinThreshold() * M2ToCm2, 8000); ViewerState->SetHeatmapCellMaxThreshold(NewValue * Cm2ToM2, true); } }) .MaxDecimals(3) .OnResetValue_Lambda([this]() { if (ViewerState) { if(const UChaosVDMetricsViewSettings* DefaultSettings = UChaosVDMetricsViewSettings::GetDefaultSettings()) { ViewerState->SetHeatmapCellMaxThreshold(DefaultSettings->GetHeatmapCellMaxThreshold(ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric()), true); } } return FReply::Handled(); });
451 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("ThresholdMaxValueWidget"), ThresholdMaxValueWidget, FText::GetEmpty()))
455 Объявляет — TSharedRef<SWidget> CellSizeWidget = SNew(Private::SNumericMenuPropertyEntry) .MinValue(SettingsBounds::MinCellSize).MaxValue(SettingsBounds::MaxCellSize) .Label(LOCTEXT("CellSizeLabel", "Cell Size")) .ToolTip(LOCTEXT("CellSizeToolTip", "Cell Size")) .Value_Lambda([this](){return ViewerState ? ViewerState->GetHeatmapCellSize() : 0;}) .MaxDecimals(0) .OnValueCommitted_Lambda([this](double NewValue, ETextCommit::Type CommitType) { if (ViewerState) { NewValue = FMath::Clamp(NewValue, SettingsBounds::MinCellSize, SettingsBounds::MaxCellSize); ViewerState->SetHeatmapCellSize((uint32)NewValue); } }) .OnResetValue_Lambda([this]() { if (ViewerState) { if (const UChaosVDMetricsViewSettings* DefaultSettings = UChaosVDMetricsViewSettings::GetDefaultSettings()) { ViewerState->SetHeatmapCellSize(DefaultSettings->GetHeatmapCellSize(), true); } } return FReply::Handled(); });
478 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("CellSizeWidget"), CellSizeWidget, FText::GetEmpty()))
```

<a id="sym-122860"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0302

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 387 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0302()
```

Лямбда AST · строки 387–387

```
387 Захват лямбды — [this]
387 Возвращает (ViewerState ? ViewerState->GetHeatmapCellMaxThreshold() : 0) * M2ToCm2
```

<a id="sym-122861"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0402

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 388 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0402()
```

Лямбда AST · строки 388–388

```
388 Захват лямбды — [this]
388 Возвращает (ViewerState ? ViewerState->GetHeatmapCellMinThreshold() : 0) * M2ToCm2
```

<a id="sym-122862"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0502

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 389 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0502(double NewValue)
```

Лямбда AST · строки 389–395

```
389 Захват лямбды — [this]
390 Если (ViewerState)
392   Записывает в NewValue значение FMath::Clamp(NewValue, 0, ViewerState->GetHeatmapCellMaxThreshold() * M2ToCm2)
393   Вызывает ViewerState->SetHeatmapCellMinThreshold(NewValue * Cm2ToM2, false)
```

<a id="sym-122863"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0602

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 396 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0602(double NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 396–402

```
396 Захват лямбды — [this]
397 Если (ViewerState)
399   Записывает в NewValue значение FMath::Clamp(NewValue, 0, ViewerState->GetHeatmapCellMaxThreshold() * M2ToCm2)
400   Вызывает ViewerState->SetHeatmapCellMinThreshold(NewValue * Cm2ToM2, true)
```

<a id="sym-122864"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0702

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 404 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0702()
```

Лямбда AST · строки 404–413

```
404 Захват лямбды — [this]
405 Если (ViewerState)
407   Если (const UChaosVDMetricsViewSettings* DefaultSettings = UChaosVDMetricsViewSettings::GetDefaultSettings())
409     Вызывает ViewerState->SetHeatmapCellMinThreshold(DefaultSettings->GetHeatmapCellMinThreshold(ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric()), true)
412 Возвращает FReply::Handled()
```

<a id="sym-122865"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0802

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 423 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0802()
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — [this]
423 Возвращает (ViewerState ? ViewerState->GetHeatmapCellMinThreshold() : 0) * M2ToCm2
```

<a id="sym-122866"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0902

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 425 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0902()
```

Лямбда AST · строки 425–425

```
425 Захват лямбды — [this]
425 Возвращает (ViewerState ? ViewerState->GetHeatmapCellMaxThreshold() : 0) * M2ToCm2
```

<a id="sym-122867"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0a02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 426 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0a02(double NewValue)
```

Лямбда AST · строки 426–432

```
426 Захват лямбды — [this]
427 Если (ViewerState)
429   Записывает в NewValue значение FMath::Clamp(NewValue, ViewerState->GetHeatmapCellMinThreshold() * M2ToCm2, 8000)
430   Вызывает ViewerState->SetHeatmapCellMaxThreshold(NewValue * Cm2ToM2, false)
```

<a id="sym-122868"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0b02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 433 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0b02(double NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 433–439

```
433 Захват лямбды — [this]
434 Если (ViewerState)
436   Записывает в NewValue значение FMath::Clamp(NewValue, ViewerState->GetHeatmapCellMinThreshold() * M2ToCm2, 8000)
437   Вызывает ViewerState->SetHeatmapCellMaxThreshold(NewValue * Cm2ToM2, true)
```

<a id="sym-122869"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0c02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 441 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0c02()
```

Лямбда AST · строки 441–450

```
441 Захват лямбды — [this]
442 Если (ViewerState)
444   Если (const UChaosVDMetricsViewSettings* DefaultSettings = UChaosVDMetricsViewSettings::GetDefaultSettings())
446     Вызывает ViewerState->SetHeatmapCellMaxThreshold(DefaultSettings->GetHeatmapCellMaxThreshold(ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric()), true)
449 Возвращает FReply::Handled()
```

<a id="sym-122870"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0d02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 459 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0d02()
```

Лямбда AST · строки 459–459

```
459 Захват лямбды — [this]
459 Возвращает ViewerState ? ViewerState->GetHeatmapCellSize() : 0
```

<a id="sym-122871"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0e02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 461 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0e02(double NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 461–467

```
461 Захват лямбды — [this]
462 Если (ViewerState)
464   Записывает в NewValue значение FMath::Clamp(NewValue, SettingsBounds::MinCellSize, SettingsBounds::MaxCellSize)
465   Вызывает ViewerState->SetHeatmapCellSize((uint32)NewValue)
```

<a id="sym-122872"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0f02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 468 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings::__anon101b39be0f02()
```

Лямбда AST · строки 468–477

```
468 Захват лямбды — [this]
469 Если (ViewerState)
471   Если (const UChaosVDMetricsViewSettings* DefaultSettings = UChaosVDMetricsViewSettings::GetDefaultSettings())
473     Вызывает ViewerState->SetHeatmapCellSize(DefaultSettings->GetHeatmapCellSize(), true)
476 Возвращает FReply::Handled()
```

<a id="sym-122873"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 482 · function

```
void SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings(FToolMenuSection & Section)
```

AST · строки 482–592

```
484 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
486 Объявляет — TSharedRef<SWidget> LowValueColorWidget = SNew(Private::SColorMenuPropertyEntry) .Label(LOCTEXT("MinColorEntry", "Low")) .ToolTip(LOCTEXT("MinColorEntryToolTip", "Color for low values.")) .Color_Lambda([this](){return ViewerState ? ViewerState->GetHeatmapColorSettings().LowValueColor : FColor::Black;}) .OnColorChanged_Lambda([this](FColor Color){ if (ViewerState) { FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings(); Settings.LowValueColor = Color; ViewerState->SetHeatmapColorSettings(Settings); } }) .OnResetValue_Lambda([this]() { if (ViewerState) { FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings(); Settings.LowValueColor = FChaosVDHeatmapColorSettings().LowValueColor; ViewerState->SetHeatmapColorSettings(Settings); } return FReply::Handled(); });
509 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("MinColor"), LowValueColorWidget, FText::GetEmpty()))
513 Объявляет — TSharedRef<SWidget> MidpointValueColorWidget = SNew(Private::SColorMenuPropertyEntry) .Label(LOCTEXT("MidpointColorEntry", "Midpoint")) .ToolTip(LOCTEXT("MidpointColorEntryToolTip", "Color for the midpoint value.")) .Color_Lambda([this](){return ViewerState ? ViewerState->GetHeatmapColorSettings().MidpointValueColor : FColor::Black;}) .OnColorChanged_Lambda([this](FColor Color){ if (ViewerState) { FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings(); Settings.MidpointValueColor = Color; ViewerState->SetHeatmapColorSettings(Settings); } }) .OnResetValue_Lambda([this]() { if(ViewerState) { FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings(); Settings.MidpointValueColor = FChaosVDHeatmapColorSettings().MidpointValueColor; ViewerState->SetHeatmapColorSettings(Settings); } return FReply::Handled(); });
536 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("MidpointValueColor"), MidpointValueColorWidget, FText::GetEmpty()))
540 Объявляет — TSharedRef<SWidget> HighValueColorWidget = SNew(Private::SColorMenuPropertyEntry) .Label(LOCTEXT("HighColorEntry", "High")) .ToolTip(LOCTEXT("HighColorEntryToolTip", "Color for high values (reaching the threshold value).")) .Color_Lambda([this](){return ViewerState ? ViewerState->GetHeatmapColorSettings().HighValueColor : FColor::Black;}) .OnColorChanged_Lambda([this](FColor Color){ if (ViewerState) { FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings(); Settings.HighValueColor = Color; ViewerState->SetHeatmapColorSettings(Settings); } }) .OnResetValue_Lambda([this]() { if (ViewerState) { FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings(); Settings.HighValueColor = FChaosVDHeatmapColorSettings().HighValueColor; ViewerState->SetHeatmapColorSettings(Settings); } return FReply::Handled(); });
563 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("HighValueColor"), HighValueColorWidget, FText::GetEmpty()))
567 Объявляет — TSharedRef<SWidget> MaxValueColorWidget = SNew(Private::SColorMenuPropertyEntry) .Label(LOCTEXT("MaxColorEntry", "Max")) .ToolTip(LOCTEXT("MaxColorEntryToolTip", "Color for the maximum expected value.")) .Color_Lambda([this](){return ViewerState ? ViewerState->GetHeatmapColorSettings().MaxValueColor : FColor::Black;}) .OnColorChanged_Lambda([this](FColor Color){ if (ViewerState) { FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings(); Settings.MaxValueColor = Color; ViewerState->SetHeatmapColorSettings(Settings); } }) .OnResetValue_Lambda([this]() { if (ViewerState) { FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings(); Settings.MaxValueColor = FChaosVDHeatmapColorSettings().MaxValueColor; ViewerState->SetHeatmapColorSettings(Settings); } return FReply::Handled(); });
590 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("MaxColor"), MaxValueColorWidget, FText::GetEmpty()))
```

<a id="sym-122874"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1002

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 490 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1002()
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — [this]
490 Возвращает ViewerState ? ViewerState->GetHeatmapColorSettings().LowValueColor : FColor::Black
```

<a id="sym-122875"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1102

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 491 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1102(FColor Color)
```

Лямбда AST · строки 491–498

```
491 Захват лямбды — [this]
492 Если (ViewerState)
494   Объявляет — FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings();
495   Записывает в Settings.LowValueColor значение Color
496   Вызывает ViewerState->SetHeatmapColorSettings(Settings)
```

<a id="sym-122876"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1202

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 499 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1202()
```

Лямбда AST · строки 499–507

```
499 Захват лямбды — [this]
500 Если (ViewerState)
502   Объявляет — FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings();
503   Записывает в Settings.LowValueColor значение FChaosVDHeatmapColorSettings().LowValueColor
504   Вызывает ViewerState->SetHeatmapColorSettings(Settings)
506 Возвращает FReply::Handled()
```

<a id="sym-122877"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1302

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 517 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1302()
```

Лямбда AST · строки 517–517

```
517 Захват лямбды — [this]
517 Возвращает ViewerState ? ViewerState->GetHeatmapColorSettings().MidpointValueColor : FColor::Black
```

<a id="sym-122878"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1402

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 518 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1402(FColor Color)
```

Лямбда AST · строки 518–525

```
518 Захват лямбды — [this]
519 Если (ViewerState)
521   Объявляет — FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings();
522   Записывает в Settings.MidpointValueColor значение Color
523   Вызывает ViewerState->SetHeatmapColorSettings(Settings)
```

<a id="sym-122879"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1502

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 526 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1502()
```

Лямбда AST · строки 526–534

```
526 Захват лямбды — [this]
527 Если (ViewerState)
529   Объявляет — FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings();
530   Записывает в Settings.MidpointValueColor значение FChaosVDHeatmapColorSettings().MidpointValueColor
531   Вызывает ViewerState->SetHeatmapColorSettings(Settings)
533 Возвращает FReply::Handled()
```

<a id="sym-122880"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1602

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 544 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1602()
```

Лямбда AST · строки 544–544

```
544 Захват лямбды — [this]
544 Возвращает ViewerState ? ViewerState->GetHeatmapColorSettings().HighValueColor : FColor::Black
```

<a id="sym-122881"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1702

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 545 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1702(FColor Color)
```

Лямбда AST · строки 545–552

```
545 Захват лямбды — [this]
546 Если (ViewerState)
548   Объявляет — FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings();
549   Записывает в Settings.HighValueColor значение Color
550   Вызывает ViewerState->SetHeatmapColorSettings(Settings)
```

<a id="sym-122882"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1802

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 553 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1802()
```

Лямбда AST · строки 553–561

```
553 Захват лямбды — [this]
554 Если (ViewerState)
556   Объявляет — FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings();
557   Записывает в Settings.HighValueColor значение FChaosVDHeatmapColorSettings().HighValueColor
558   Вызывает ViewerState->SetHeatmapColorSettings(Settings)
560 Возвращает FReply::Handled()
```

<a id="sym-122883"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1902

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 571 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1902()
```

Лямбда AST · строки 571–571

```
571 Захват лямбды — [this]
571 Возвращает ViewerState ? ViewerState->GetHeatmapColorSettings().MaxValueColor : FColor::Black
```

<a id="sym-122884"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1a02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 572 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1a02(FColor Color)
```

Лямбда AST · строки 572–579

```
572 Захват лямбды — [this]
573 Если (ViewerState)
575   Объявляет — FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings();
576   Записывает в Settings.MaxValueColor значение Color
577   Вызывает ViewerState->SetHeatmapColorSettings(Settings)
```

<a id="sym-122885"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1b02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 580 · function

```
SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings::__anon101b39be1b02()
```

Лямбда AST · строки 580–588

```
580 Захват лямбды — [this]
581 Если (ViewerState)
583   Объявляет — FChaosVDHeatmapColorSettings& Settings = ViewerState->GetHeatmapColorSettings();
584   Записывает в Settings.MaxValueColor значение FChaosVDHeatmapColorSettings().MaxValueColor
585   Вызывает ViewerState->SetHeatmapColorSettings(Settings)
587 Возвращает FReply::Handled()
```

<a id="sym-122886"></a>

## SCVDMetricsHeatmapToolbar::RegisterFocusMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.cpp, строка 594 · function

```
void SCVDMetricsHeatmapToolbar::RegisterFocusMenu()
```

AST · строки 594–626

```
596 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
598 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
599 Если (!ToolMenus || ToolMenus->IsMenuRegistered(Private::FocusMenuName))
601   Завершает вызов без значения
604 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
605 Объявляет — UToolMenu* FocusMenu = ToolMenus->RegisterMenu(Private::FocusMenuName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
607 Записывает в FocusMenu->StyleName значение "EditorViewportToolBar"
609 Объявляет — FToolMenuSection& FocusSection = FocusMenu->FindOrAddSection("Toolbar.Focus");
611 Объявляет — const FChaosVDMetricsHeatmapCommands& Commands = FChaosVDMetricsHeatmapCommands::Get();
613 Объявляет — const FName StyleSetName = FAppStyle::Get().GetStyleSetName();
615 Объявляет — FToolMenuEntry& TrackFocusLocationEntry = FocusSection.AddMenuEntry(Commands.TrackEditorView);
616 Записывает в TrackFocusLocationEntry.Label значение FText()
617 Записывает в TrackFocusLocationEntry.Icon значение FSlateIcon(StyleSetName, "LevelEditor.SnapCameraToObject")
618 Записывает в TrackFocusLocationEntry.ToolBarData.BlockGroupName значение "Focus"
619 Записывает в TrackFocusLocationEntry.UserInterfaceActionType значение EUserInterfaceActionType::ToggleButton
621 Объявляет — FToolMenuEntry& FocusBoundsEntry = FocusSection.AddMenuEntry(Commands.FocusBounds);
622 Записывает в FocusBoundsEntry.Label значение FText()
623 Записывает в FocusBoundsEntry.Icon значение FSlateIcon(StyleSetName, "WorldPartition.FocusLoadedRegions")
624 Записывает в FocusBoundsEntry.ToolBarData.BlockGroupName значение "Focus"
```

<a id="sym-122887"></a>

## SCVDMetricsHeatmapToolbar::SLATE_DECLARE_WIDGET

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.h, строка 13 · prototype

```
SCVDMetricsHeatmapToolbar::SLATE_DECLARE_WIDGET(SCVDMetricsHeatmapToolbar,SViewportToolBar)
```

[Одноимённые определения макроса](macros.md#macro-1807)

<a id="sym-122888"></a>

## SCVDMetricsHeatmapToolbar::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.h, строка 16 · function

```
SCVDMetricsHeatmapToolbar::SLATE_BEGIN_ARGS(SCVDMetricsHeatmapToolbar)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-122889"></a>

## SCVDMetricsHeatmapToolbar::SLATE_ARGUMENT

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.h, строка 17 · prototype

```
SCVDMetricsHeatmapToolbar::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,EditorCommands)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-122890"></a>

## SCVDMetricsHeatmapToolbar::GenerateOptionsMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.h, строка 23 · prototype

```
TSharedRef<SWidget> SCVDMetricsHeatmapToolbar::GenerateOptionsMenu()
```

[Разбор связанной реализации](symbols-0123.md#sym-122854)

<a id="sym-122891"></a>

## SCVDMetricsHeatmapToolbar::GenerateFocusMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.h, строка 24 · prototype

```
TSharedRef<SWidget> SCVDMetricsHeatmapToolbar::GenerateFocusMenu() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122855)

<a id="sym-122892"></a>

## SCVDMetricsHeatmapToolbar::RegisterOptionsMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.h, строка 26 · prototype

```
void SCVDMetricsHeatmapToolbar::RegisterOptionsMenu()
```

[Разбор связанной реализации](symbols-0123.md#sym-122856)

<a id="sym-122893"></a>

## SCVDMetricsHeatmapToolbar::RegisterFocusMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.h, строка 27 · prototype

```
void SCVDMetricsHeatmapToolbar::RegisterFocusMenu()
```

[Разбор связанной реализации](symbols-0123.md#sym-122886)

<a id="sym-122894"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.h, строка 29 · prototype

```
void SCVDMetricsHeatmapToolbar::PopulateMenuHeatmapColorSettings(FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0123.md#sym-122873)

<a id="sym-122895"></a>

## SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHeatmapToolbar.h, строка 30 · prototype

```
void SCVDMetricsHeatmapToolbar::PopulateMenuMetricSettings(FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0123.md#sym-122859)

<a id="sym-122896"></a>

## FExponentialTypeInterface::ToString

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 40 · function

```
FString FExponentialTypeInterface::ToString(const double & Value) const
```

AST · строки 40–43

```
42 Возвращает Value > 1000000000000 ? TEXT("MAX") : FString::Printf(TEXT("%.5g"), Value)
```

<a id="sym-122897"></a>

## FExponentialTypeInterface::IsCharacterValid

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 45 · function

```
bool FExponentialTypeInterface::IsCharacterValid(TCHAR InChar) const
```

AST · строки 45–53

```
47 Возвращает FChar::IsDigit(InChar) || InChar == TEXT('.') || InChar == TEXT('-') || InChar == TEXT('+') || InChar == TEXT('e') || InChar == TEXT('E')
```

<a id="sym-122898"></a>

## FExponentialTypeInterface::FromString

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 55 · function

```
TOptional<double> FExponentialTypeInterface::FromString(const FString & InString,const double & ExistingValue)
```

AST · строки 55–63

```
57 Объявляет — double Result = 0.0;
58 Если (LexTryParseString(Result, *InString))
60   Возвращает Result
62 Возвращает TOptional<double>()
```

<a id="sym-122899"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 65 · function

```
SLATE_IMPLEMENT_WIDGET(SCVDMetricsHistogramPanelView)
```

Границы Ctags · строки 65–69

```
68 Пустое тело функции.
```

<a id="sym-122900"></a>

## SCVDMetricsHistogramPanelView::SCVDMetricsHistogramPanelView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 71 · function

```
SCVDMetricsHistogramPanelView::SCVDMetricsHistogramPanelView()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-122901"></a>

## SCVDMetricsHistogramPanelView::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 75 · function

```
void SCVDMetricsHistogramPanelView::Construct(const FArguments & InArgs,TSharedPtr<FChaosVDMetricsViewerState> InViewerState)
```

AST · строки 75–253

```
77 Записывает в ViewerState значение InViewerState
79 Записывает в HistogramData значение MakeShared<SCVDMetricsHistogramData>()
81 Вызывает ViewerState->OnSelectedMetricChanged().AddSPLambda(this, [this](const ChaosVDParticleMetricsType& Metrics, const ChaosVDCollisionComplexityFilteringOptions& Complexity) { UpdateHistogram(); })
85 Вызывает ViewerState->OnSelectionBoxChanged().AddSPLambda(this, [this](const FBox2D& Selection) { UpdateHistogram(); })
90 Записывает в ExponentialFormat значение MakeShared<FExponentialTypeInterface>()
92 Операция — ChildSlot .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SCVDMetricsHistogramCanvas, HistogramData, ViewerState) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(10) [ SNew(SGridPanel) .FillColumn(1, 1.f) + SGridPanel::Slot(0, 0) .Padding(4.f) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("HistogramSideBoxLabel", "Histogram")) ] + SGridPanel::Slot(1, 0) .Padding(4.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(18) .HeightOverride(18) [ SNew(SComboButton) .OnGetMenuContent(this, &SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent) .ContentPadding(FMargin(1.f, 2.f)) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(18, 18)) .Image(FAppStyle::GetBrush("Icons.Toolbar.Settings")) ] ] ] + SGridPanel::Slot(0, 1) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("HistogramSideBoxValues", "Values:")) ] + SGridPanel::Slot(1, 1) .Padding(4.f) [ SNew(STextBlock).Text_Lambda([this]() { return FText::AsNumber(HistogramData ? HistogramData->NumValues : 0); }) ] + SGridPanel::Slot(0, 2) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("HistogramSideBoxMin", "Min:")) ] + SGridPanel::Slot(1, 2) .Padding(4.f) [ SNew(STextBlock).Text_Lambda([this]() { return FText::AsNumber(HistogramData && HistogramData->NumValues ? HistogramData->MinStat : 0); }) ] + SGridPanel::Slot(0, 3) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("HistogramSideBoxMax", "Max:")) ] + SGridPanel::Slot(1, 3) .Padding(4.f) [ SNew(STextBlock).Text_Lambda([this]() { return FText::AsNumber(HistogramData && HistogramData->NumValues ? HistogramData->MaxStat : 0); }) ] + SGridPanel::Slot(0, 4) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("HistogramSideBoxAvg", "Avg:")) ] + SGridPanel::Slot(1, 4) .Padding(4.f) [ SNew(STextBlock).Text_Lambda([this]() { return FText::AsNumber(HistogramData && HistogramData->NumValues ? HistogramData->AvgStat : 0); }) ] + SGridPanel::Slot(0, 5) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("HistogramSideBoxMed", "Med:")) ] + SGridPanel::Slot(1, 5) .Padding(4.f) [ SNew(STextBlock).Text_Lambda([this]() { return FText::AsNumber(HistogramData && HistogramData->NumValues ? HistogramData->MedianStat : 0); }) ] + SGridPanel::Slot(0, 6) .ColumnSpan(2) .Padding(0,2) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SGridPanel::Slot(0, 7) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("HistogramSideBoxNumBins", "Num Bins:")) ] + SGridPanel::Slot(1, 7) .Padding(4.f) [ SNew(STextBlock).Text_Lambda([this]() { return FText::AsNumber(HistogramData ? HistogramData->NumBins : 0); }) ] + SGridPanel::Slot(0, 8) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("HistogramSideBoxLowThreshold", "Lower Bound:")) ] + SGridPanel::Slot(1, 8) .Padding(4.f) [ SNew(STextBlock).Text_Lambda([this]() { return FText::FromString(ExponentialFormat->ToString(HistogramData ? HistogramData->LowerThreshold : 0)); }) ] + SGridPanel::Slot(0, 9) .Padding(4.f) [ SNew(STextBlock).Text(LOCTEXT("HistogramSideBoxUpperThreshold", "Upper Bound:")) ] + SGridPanel::Slot(1, 9) .Padding(4.f) [ SNew(STextBlock).Text_Lambda([this]() { return FText::FromString(ExponentialFormat->ToString(HistogramData ? HistogramData->UpperThreshold : 0)); }) ] ] ] ]
```

<a id="sym-122902"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90102

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 82 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90102(const ChaosVDParticleMetricsType& Metrics, const ChaosVDCollisionComplexityFilteringOptions& Complexity)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [this]
83 Вызывает UpdateHistogram()
```

<a id="sym-122903"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90202

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 86 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90202(const FBox2D& Selection)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Вызывает UpdateHistogram()
```

<a id="sym-122904"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90302

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 147 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90302()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [this]
148 Возвращает FText::AsNumber(HistogramData ? HistogramData->NumValues : 0)
```

<a id="sym-122905"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90402

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 160 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90402()
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [this]
161 Возвращает FText::AsNumber(HistogramData && HistogramData->NumValues ? HistogramData->MinStat : 0)
```

<a id="sym-122906"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90502

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 173 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90502()
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [this]
174 Возвращает FText::AsNumber(HistogramData && HistogramData->NumValues ? HistogramData->MaxStat : 0)
```

<a id="sym-122907"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90602

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 186 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90602()
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this]
187 Возвращает FText::AsNumber(HistogramData && HistogramData->NumValues ? HistogramData->AvgStat : 0)
```

<a id="sym-122908"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90702

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 199 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90702()
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [this]
200 Возвращает FText::AsNumber(HistogramData && HistogramData->NumValues ? HistogramData->MedianStat : 0)
```

<a id="sym-122909"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90802

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 219 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90802()
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [this]
220 Возвращает FText::AsNumber(HistogramData ? HistogramData->NumBins : 0)
```

<a id="sym-122910"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90902

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 232 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90902()
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [this]
233 Возвращает FText::FromString(ExponentialFormat->ToString(HistogramData ? HistogramData->LowerThreshold : 0))
```

<a id="sym-122911"></a>

## SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90a02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 245 · function

```
SCVDMetricsHistogramPanelView::Construct::__anon1b3c10f90a02()
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [this]
246 Возвращает FText::FromString(ExponentialFormat->ToString(HistogramData ? HistogramData->UpperThreshold : 0))
```

<a id="sym-122912"></a>

## SCVDMetricsHistogramPanelView::UpdateHistogram

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 255 · function

```
void SCVDMetricsHistogramPanelView::UpdateHistogram()
```

AST · строки 255–345

```
257 Если (!HistogramData)
259   Записывает в HistogramData значение MakeShared<SCVDMetricsHistogramData>()
261   Если (!HistogramData)
263     Завершает вызов без значения
267 Записывает в HistogramData->MinStat значение 10000000000
268 Записывает в HistogramData->MaxStat значение 0
269 Записывает в HistogramData->AvgStat значение 0
270 Записывает в HistogramData->MedianStat значение 0
271 Записывает в HistogramData->NumValues значение 0
272 Записывает в HistogramData->MaxBinCount значение 0
273 Записывает в HistogramData->MinBinCount значение 1000000000
275 Вызывает HistogramData->Bins.Reset()
277 Если (!ViewerState || !ViewerState->IsParticleDataValid())
279   Завершает вызов без значения
282 Объявляет — TArray<TSharedPtr<FParticleMetricEntry>> ParticleMetrics = *(ViewerState->GetParticleEntries());
284 Вызывает HistogramData->Bins.Reserve(HistogramData->NumBins)
285 Записывает в HistogramData->NumValues значение ParticleMetrics.Num()
287 Цикл — for (uint32 Index = 0; Index < HistogramData->NumBins; Index++)
289   Вызывает HistogramData->Bins.Add(0)
292 Если (!HistogramData->NumValues)
294   Завершает вызов без значения
297 Объявляет — TArray<double> Values;
298 Вызывает Values.Reserve(HistogramData->NumValues)
300 Объявляет — const FBox2D& SelectionBox = ViewerState->GetSelectionBox();
301 Объявляет — const FBox& SelectionBox3D = FBox(FVector(SelectionBox.Min.X,SelectionBox.Min.Y,0),FVector(SelectionBox.Max.X,SelectionBox.Max.Y,0));
303 Перебор — for (const TSharedPtr<FParticleMetricEntry>& Particle : ParticleMetrics)
305   Объявляет — double Stat = Particle->GetMetric(ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric());
307   Если ((SelectionBox.GetArea() > 0 && !Particle->ParticleBounds.IntersectXY(SelectionBox3D)) || Stat > HistogramData->UpperThreshold || Stat < HistogramData->LowerThreshold)
309     Переходит к следующей итерации — continue;
312   Вызывает Values.Add(Stat)
313   Обновляет HistogramData->AvgStat операцией += с Stat
314   Записывает в HistogramData->MinStat значение FMath::Min(HistogramData->MinStat, Stat)
315   Записывает в HistogramData->MaxStat значение FMath::Max(HistogramData->MaxStat, Stat)
318 Записывает в HistogramData->NumValues значение Values.Num()
320 Если (!HistogramData->NumValues)
322   Завершает вызов без значения
325 Записывает в HistogramData->AvgStat значение HistogramData->NumValues ? HistogramData->AvgStat / HistogramData->NumValues : 0
327 Объявляет — int32 Mid = Values.Num() / 2;
328 Вызывает Algo::Sort(Values)
329 Записывает в HistogramData->MedianStat значение Values[Mid]
331 Объявляет — double BinSize = (HistogramData->MaxStat + 1 - HistogramData->MinStat) / HistogramData->NumBins;
333 Перебор — for (double Metric : Values)
335   Объявляет — uint32 Index = (uint32)((Metric - HistogramData->MinStat) / BinSize);
336   Записывает в Index значение Index < HistogramData->NumBins ? Index : 0
337   Обновляет HistogramData->Bins[Index] операцией += с 1
340 Цикл — for (uint32 Index = 0; Index < HistogramData->NumBins; Index++)
342   Записывает в HistogramData->MinBinCount значение FMath::Min(HistogramData->Bins[Index], HistogramData->MinBinCount)
343   Записывает в HistogramData->MaxBinCount значение FMath::Max(HistogramData->Bins[Index], HistogramData->MaxBinCount)
```

<a id="sym-122913"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 347 · function

```
TSharedRef<SWidget> SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent()
```

AST · строки 347–424

```
349 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
351 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
353 Объявляет — UToolMenu* Menu = ToolMenus->FindMenu(Private::HistogramOptionsMenuName);
354 Если (!Menu || !ToolMenus->IsMenuRegistered(Private::HistogramOptionsMenuName))
356   Записывает в Menu значение UToolMenus::Get()->RegisterMenu(Private::HistogramOptionsMenuName, NAME_None, EMultiBoxType::Menu)
359 Вызывает Menu->Sections.Empty()
361 Объявляет — FToolMenuSection& Section = Menu->AddSection(FName("ChaosVDMetricsHistogramSection"), LOCTEXT("HistogramSectionLabel", "Histogram Settings"));
363 Объявляет — TSharedRef<SWidget> NumBinsWidget = SNew(SNumericEntryBox<uint32>).Value_Lambda([this]() { return HistogramData->NumBins; }) .AllowSpin(true) .MinValue(5) .MaxValue(20) .OnValueChanged_Lambda([this](uint32 InValue) { HistogramData->NumBins = InValue; }) .OnValueCommitted_Lambda([this](uint32 InValue, ETextCommit::Type InCommit){ HistogramData->NumBins = InValue; UpdateHistogram(); });
378 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("NumBinsWidget"), NumBinsWidget, LOCTEXT("HistogramNumBinsLabel", "Num Bins")))
380 Объявляет — TSharedRef<SWidget> LowThresholdWidget = SNew(SNumericEntryBox<double>).Value_Lambda([this]() { return HistogramData->LowerThreshold; }) .MinValue(0) .MaxValue_Lambda([this]() { return HistogramData->UpperThreshold - 0.05; }) .OnValueChanged_Lambda([this](double InValue) { HistogramData->LowerThreshold = FMath::Clamp(InValue, 0, HistogramData->UpperThreshold - 0.05); }) .OnValueCommitted_Lambda([this](double InValue, ETextCommit::Type InCommit) { HistogramData->LowerThreshold = FMath::Clamp(InValue, 0, HistogramData->UpperThreshold - 0.05); UpdateHistogram(); }) .TypeInterface(ExponentialFormat);
400 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("LowThresholdWidget"), LowThresholdWidget, LOCTEXT("HistogramLowLabel", "Lower Cutoff")))
402 Объявляет — TSharedRef<SWidget> HighThresholdWidget = SNew(SNumericEntryBox<double>).Value_Lambda([this]() { return HistogramData->UpperThreshold; }) .MinValue_Lambda([this]() { return HistogramData->LowerThreshold + 0.05; }) .OnValueChanged_Lambda([this](double InValue) { HistogramData->UpperThreshold = FMath::Max(InValue, HistogramData->LowerThreshold + 0.05); }) .OnValueCommitted_Lambda([this](double InValue, ETextCommit::Type InCommit) { HistogramData->UpperThreshold = FMath::Max(InValue, HistogramData->LowerThreshold + 0.05); UpdateHistogram(); }) .TypeInterface(ExponentialFormat);
421 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(TEXT("UpperThresholdWidget"), HighThresholdWidget, LOCTEXT("HistogramUpperLabel", "Upper Cutoff")))
423 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-122914"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90b02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 364 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90b02()
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [this]
365 Возвращает HistogramData->NumBins
```

<a id="sym-122915"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90c02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 370 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90c02(uint32 InValue)
```

Лямбда AST · строки 370–372

```
370 Захват лямбды — [this]
371 Записывает в HistogramData->NumBins значение InValue
```

<a id="sym-122916"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90d02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 373 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90d02(uint32 InValue, ETextCommit::Type InCommit)
```

Лямбда AST · строки 373–376

```
373 Захват лямбды — [this]
374 Записывает в HistogramData->NumBins значение InValue
375 Вызывает UpdateHistogram()
```

<a id="sym-122917"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90e02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 381 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90e02()
```

Лямбда AST · строки 381–383

```
380 Захват лямбды — [this]
382 Возвращает HistogramData->LowerThreshold
```

<a id="sym-122918"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90f02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 386 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f90f02()
```

Лямбда AST · строки 386–388

```
385 Захват лямбды — [this]
387 Возвращает HistogramData->UpperThreshold - 0.05
```

<a id="sym-122919"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91002

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 390 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91002(double InValue)
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [this]
391 Записывает в HistogramData->LowerThreshold значение FMath::Clamp(InValue, 0, HistogramData->UpperThreshold - 0.05)
```

<a id="sym-122920"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91102

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 394 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91102(double InValue, ETextCommit::Type InCommit)
```

Лямбда AST · строки 394–397

```
393 Захват лямбды — [this]
395 Записывает в HistogramData->LowerThreshold значение FMath::Clamp(InValue, 0, HistogramData->UpperThreshold - 0.05)
396 Вызывает UpdateHistogram()
```

<a id="sym-122921"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91202

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 403 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91202()
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [this]
404 Возвращает HistogramData->UpperThreshold
```

<a id="sym-122922"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91302

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 407 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91302()
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [this]
408 Возвращает HistogramData->LowerThreshold + 0.05
```

<a id="sym-122923"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91402

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 411 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91402(double InValue)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [this]
412 Записывает в HistogramData->UpperThreshold значение FMath::Max(InValue, HistogramData->LowerThreshold + 0.05)
```

<a id="sym-122924"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91502

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 415 · function

```
SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent::__anon1b3c10f91502(double InValue, ETextCommit::Type InCommit)
```

Лямбда AST · строки 415–418

```
414 Захват лямбды — [this]
416 Записывает в HistogramData->UpperThreshold значение FMath::Max(InValue, HistogramData->LowerThreshold + 0.05)
417 Вызывает UpdateHistogram()
```

<a id="sym-122925"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 426 · function

```
SLATE_IMPLEMENT_WIDGET(SCVDMetricsHistogramCanvas)
```

Границы Ctags · строки 426–430

```
429 Пустое тело функции.
```

<a id="sym-122926"></a>

## SCVDMetricsHistogramCanvas::SCVDMetricsHistogramCanvas

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 432 · function

```
SCVDMetricsHistogramCanvas::SCVDMetricsHistogramCanvas()
```

AST · строки 432–434

```
433 Пустое тело функции.
```

<a id="sym-122927"></a>

## SCVDMetricsHistogramCanvas::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 436 · function

```
void SCVDMetricsHistogramCanvas::Construct(const FArguments & InArgs,TSharedPtr<SCVDMetricsHistogramData> & InHistogramData,TSharedPtr<FChaosVDMetricsViewerState> & InViewerState)
```

AST · строки 436–468

```
438 Записывает в HistogramData значение InHistogramData
439 Записывает в ViewerState значение InViewerState
441 Объявляет — const TAttribute<FText> ToolTipTextAttribute(this, &SCVDMetricsHistogramCanvas::GetTooltipText);
442 Вызывает SetToolTipText(ToolTipTextAttribute)
444 Операция — ChildSlot .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(ScrollBarAreaWidget, SSpacer) ] +SOverlay::Slot() [ SAssignNew(ScrollBar, SScrollBar) .Orientation(Orient_Horizontal) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) ] ]
```

<a id="sym-122928"></a>

## SCVDMetricsHistogramCanvas::OnPaint

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 470 · function

```
int32 SCVDMetricsHistogramCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 470–477

```
472 Записывает в LayerId значение PaintBackground(AllottedGeometry, OutDrawElements, LayerId, InWidgetStyle)
473 Записывает в LayerId значение PaintValues(HistogramBarsGeometry, OutDrawElements, LayerId)
475 Возвращает Super::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-122929"></a>

## SCVDMetricsHistogramCanvas::PaintBackground

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 479 · function

```
int32 SCVDMetricsHistogramCanvas::PaintBackground(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,const int32 LayerId,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 479–496

```
485 Объявляет — const FSlateBrush* ImageBrush = FAppStyle::GetBrush(TEXT("WhiteTexture"));
486 Объявляет — const FSlateColor ColorAndOpacity = FStyleColors::Recessed;
487 Объявляет — const FLinearColor FinalColorAndOpacity( InWidgetStyle.GetColorAndOpacityTint() * ColorAndOpacity.GetColor(InWidgetStyle) * ImageBrush->GetTint(InWidgetStyle));
491 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), ImageBrush, ESlateDrawEffect::None, FinalColorAndOpacity)
495 Возвращает LayerId + 1
```

<a id="sym-122930"></a>

## SCVDMetricsHistogramCanvas::PaintValues

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 498 · function

```
int32 SCVDMetricsHistogramCanvas::PaintValues(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 498–560

```
503 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
505 Если (!ViewerState || !HistogramData || HistogramData->NumValues <= 0 || HistogramData->Bins.Num() <= 0)
507   Возвращает LayerId + 1
510 Объявляет — int32 MouseHoverBarIndex = INDEX_NONE;
511 Если (HistogramBarsGeometry.IsUnderLocation(GetPaintSpaceGeometry().LocalToAbsolute(CursorScreenSpacePosition)))
513   Записывает в MouseHoverBarIndex значение GetIndexFromScreenSpacePosition(CursorScreenSpacePosition)
516 Объявляет — uint32 NumBarsDrawn = HistogramData->Bins.Num();
517 Объявляет — uint32 ScrollOffset = 0;
518 Объявляет — float HistogramBarScale = 1;
519 Объявляет — float HistogramBarPadding = 1;
520 Объявляет — float HistogramBarWidth = (AllottedGeometry.GetLocalSize().X - HistogramBarPadding * NumBarsDrawn) / NumBarsDrawn;
521 Записывает в LastBarWidth значение HistogramBarWidth
523 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush(TEXT("WhiteTexture"));
525 Цикл — for (uint32 Index = 0; Index < NumBarsDrawn; Index++)
527   Объявляет — const float NormalizedValue = (HistogramData->MaxBinCount == HistogramData->MinBinCount) ? 1.0f / NumBarsDrawn : ((float)(HistogramData->Bins[Index] - HistogramData->MinBinCount))/(HistogramData->MaxBinCount - HistogramData->MinBinCount);
529   Объявляет — const float BarHeight = AllottedGeometry.GetLocalSize().Y * NormalizedValue * HistogramBarScale;
531   Объявляет — const FVector2D BarSize(HistogramBarWidth, BarHeight);
532   Объявляет — const FVector2D BarPosition( (HistogramBarPadding + HistogramBarWidth) * Index, AllottedGeometry.GetLocalSize().Y - BarHeight);
534   Объявляет — const FPaintGeometry BarGeometry = AllottedGeometry.ToPaintGeometry(BarSize, FSlateLayoutTransform(BarPosition));
537   Объявляет — FLinearColor BarColor = Private::BarColors[Index % 2];
539   Если (Index == SelectedBarIndex)
541     Записывает в BarColor значение Private::BarSelectionColor
543     Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
545     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { FVector2d(BarPosition.X - 1, AllottedGeometry.GetLocalSize().Y), FVector2d(BarPosition.X - 1, 0) }, ESlateDrawEffect::None, BarColor, false, 1)
546     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { FVector2d(BarPosition.X + HistogramBarWidth + 1, AllottedGeometry.GetLocalSize().Y), FVector2d(BarPosition.X + HistogramBarWidth + 1, 0) }, ESlateDrawEffect::None, BarColor, false, 1)
550   Если (Index == MouseHoverBarIndex)
552     Записывает в BarColor значение Private::BarHoverColor
555   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, BarGeometry, WhiteBrush, ESlateDrawEffect::None, BarColor)
559 Возвращает LayerId + 1
```

<a id="sym-122931"></a>

## SCVDMetricsHistogramCanvas::OnMouseButtonUp

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 562 · function

```
FReply SCVDMetricsHistogramCanvas::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 562–590

```
564 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
566   Если (!HistogramData || HistogramData->NumBins <= 0)
568     Записывает в SelectedBarIndex значение INDEX_NONE
570   Иначе
572     Объявляет — const int32 Index = GetIndexFromScreenSpacePosition(CursorScreenSpacePosition);
574     Объявляет — double BinSize = (HistogramData->MaxStat + 1 - HistogramData->MinStat) / HistogramData->NumBins;
576     Если (SelectedBarIndex == Index)
578       Вызывает ViewerState->SetHistogramFilter(-1, -1)
579       Записывает в SelectedBarIndex значение INDEX_NONE
581     Иначе
583       Вызывает ViewerState->SetHistogramFilter(Index * BinSize + HistogramData->MinStat, (Index + 1) * BinSize + HistogramData->MinStat)
584       Записывает в SelectedBarIndex значение Index
589 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-122932"></a>

## SCVDMetricsHistogramCanvas::OnMouseMove

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 592 · function

```
FReply SCVDMetricsHistogramCanvas::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 592–596

```
594 Записывает в CursorScreenSpacePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
595 Возвращает SCompoundWidget::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-122933"></a>

## SCVDMetricsHistogramCanvas::Tick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 598 · function

```
void SCVDMetricsHistogramCanvas::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 598–604

```
603 Записывает в HistogramBarsGeometry значение GetHistogramBarsGeometry(GetPaintSpaceGeometry())
```

<a id="sym-122934"></a>

## SCVDMetricsHistogramCanvas::GetTooltipText

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 606 · function

```
FText SCVDMetricsHistogramCanvas::GetTooltipText() const
```

AST · строки 606–628

```
608 Если (!HistogramBarsGeometry.IsUnderLocation(GetPaintSpaceGeometry().LocalToAbsolute(CursorScreenSpacePosition)))
610   Возвращает FText::GetEmpty()
613 Если (!ViewerState || !HistogramData || HistogramData->Bins.IsEmpty())
615   Возвращает FText::GetEmpty()
618 Объявляет — const int32 Index = GetIndexFromScreenSpacePosition(CursorScreenSpacePosition);
619 Если (Index == INDEX_NONE)
621   Возвращает FText::GetEmpty()
624 Объявляет — double BinSize = (HistogramData->MaxStat - HistogramData->MinStat) / HistogramData->Bins.Num();
626 Возвращает FText::Format( LOCTEXT("HistogramValueText", "Range: {0} - {1}\nNum: {2}"), FText::AsNumber(HistogramData->MinStat + BinSize * Index), FText::AsNumber( HistogramData->MinStat + BinSize * (Index + 1)), FText::AsNumber(HistogramData->Bins[Index]))
```

<a id="sym-122935"></a>

## SCVDMetricsHistogramCanvas::GetScrollBarAreaGeometry

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 630 · function

```
FGeometry SCVDMetricsHistogramCanvas::GetScrollBarAreaGeometry() const
```

AST · строки 630–633

```
632 Возвращает FindChildGeometry(HistogramBarsGeometry, ScrollBarAreaWidget.ToSharedRef())
```

<a id="sym-122936"></a>

## SCVDMetricsHistogramCanvas::GetHistogramBarsGeometry

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 635 · function

```
FGeometry SCVDMetricsHistogramCanvas::GetHistogramBarsGeometry(const FGeometry & AllottedGeometry) const
```

AST · строки 635–647

```
637 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
639 Объявляет — const FGeometry ScrollBarAreaGeometry = GetScrollBarAreaGeometry();
640 Объявляет — const float ScrollBarHeight = ScrollBarAreaGeometry.GetLocalSize().Y;
642 Объявляет — FVector2f NewSize = AllottedGeometry.GetLocalSize();
643 Обновляет NewSize.X операцией -= с 10
644 Обновляет NewSize.Y операцией -= с (Private::TopPadding * 2.0f) + ScrollBarHeight
646 Возвращает AllottedGeometry.MakeChild(NewSize.ComponentMax(FVector2f::ZeroVector), FSlateLayoutTransform(1.0f, FVector2f(0.0f, 0.0f)))
```

<a id="sym-122937"></a>

## SCVDMetricsHistogramCanvas::GetClippingGeometry

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 649 · function

```
FGeometry SCVDMetricsHistogramCanvas::GetClippingGeometry(const FGeometry & AllottedGeometry) const
```

Возвращает результат GetHistogramBarsGeometry с аргументами AllottedGeometry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает GetHistogramBarsGeometry(AllottedGeometry)
```

<a id="sym-122938"></a>

## SCVDMetricsHistogramCanvas::GetIndexFromScreenSpacePosition

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.cpp, строка 654 · function

```
int32 SCVDMetricsHistogramCanvas::GetIndexFromScreenSpacePosition(const FVector2D & ScreenSpacePosition) const
```

AST · строки 654–663

```
656 Если (!HistogramData || HistogramData->Bins.IsEmpty())
658   Возвращает INDEX_NONE
661 Объявляет — const float BarWidth = LastBarWidth;
662 Возвращает FMath::Min(HistogramData->Bins.Num() - 1, ScreenSpacePosition.X / BarWidth)
```

<a id="sym-122939"></a>

## FExponentialTypeInterface::ToString

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 16 · prototype

```
FString FExponentialTypeInterface::ToString(const double & Value) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122896)

<a id="sym-122940"></a>

## FExponentialTypeInterface::FromString

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 18 · prototype

```
TOptional<double> FExponentialTypeInterface::FromString(const FString & InString,const double & ExistingValue)
```

[Разбор связанной реализации](symbols-0123.md#sym-122898)

<a id="sym-122941"></a>

## FExponentialTypeInterface::IsCharacterValid

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 20 · prototype

```
bool FExponentialTypeInterface::IsCharacterValid(TCHAR InChar) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122897)

<a id="sym-122942"></a>

## FExponentialTypeInterface::GetMinFractionalDigits

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 22 · function

```
int32 FExponentialTypeInterface::GetMinFractionalDigits() const
```

AST · строки 22–24

```
23 Возвращает 0
```

<a id="sym-122943"></a>

## FExponentialTypeInterface::GetMaxFractionalDigits

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 25 · function

```
int32 FExponentialTypeInterface::GetMaxFractionalDigits() const
```

AST · строки 25–27

```
26 Возвращает 6
```

<a id="sym-122944"></a>

## FExponentialTypeInterface::SetMinFractionalDigits

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 28 · function

```
void FExponentialTypeInterface::SetMinFractionalDigits(const TAttribute<TOptional<int32>> & InMinFractionalDigits)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-122945"></a>

## FExponentialTypeInterface::SetMaxFractionalDigits

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 29 · function

```
void FExponentialTypeInterface::SetMaxFractionalDigits(const TAttribute<TOptional<int32>> & InMaxFractionalDigits)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-122946"></a>

## SCVDMetricsHistogramPanelView::SLATE_DECLARE_WIDGET

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 52 · prototype

```
SCVDMetricsHistogramPanelView::SLATE_DECLARE_WIDGET(SCVDMetricsHistogramPanelView,SCompoundWidget)
```

[Одноимённые определения макроса](macros.md#macro-1807)

<a id="sym-122947"></a>

## SCVDMetricsHistogramPanelView::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 55 · function

```
SCVDMetricsHistogramPanelView::SLATE_BEGIN_ARGS(SCVDMetricsHistogramPanelView)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-122948"></a>

## SCVDMetricsHistogramPanelView::SCVDMetricsHistogramPanelView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 58 · prototype

```
SLATE_END_ARGS () SCVDMetricsHistogramPanelView::SCVDMetricsHistogramPanelView()
```

Реализация для этой записи пока не установлена.

<a id="sym-122949"></a>

## SCVDMetricsHistogramPanelView::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 60 · prototype

```
void SCVDMetricsHistogramPanelView::Construct(const FArguments & InArgs,TSharedPtr<FChaosVDMetricsViewerState> InViewerState)
```

[Разбор связанной реализации](symbols-0123.md#sym-122901)

<a id="sym-122950"></a>

## SCVDMetricsHistogramPanelView::UpdateHistogram

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 62 · prototype

```
void SCVDMetricsHistogramPanelView::UpdateHistogram()
```

[Разбор связанной реализации](symbols-0123.md#sym-122912)

<a id="sym-122951"></a>

## SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 64 · prototype

```
TSharedRef<SWidget> SCVDMetricsHistogramPanelView::GetHistogramSettingsMenuContent()
```

[Разбор связанной реализации](symbols-0123.md#sym-122913)

<a id="sym-122952"></a>

## SCVDMetricsHistogramCanvas::SLATE_DECLARE_WIDGET

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 78 · prototype

```
SCVDMetricsHistogramCanvas::SLATE_DECLARE_WIDGET(SCVDMetricsHistogramCanvas,SCompoundWidget)
```

[Одноимённые определения макроса](macros.md#macro-1807)

<a id="sym-122953"></a>

## SCVDMetricsHistogramCanvas::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 81 · function

```
SCVDMetricsHistogramCanvas::SLATE_BEGIN_ARGS(SCVDMetricsHistogramCanvas)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-122954"></a>

## SCVDMetricsHistogramCanvas::SCVDMetricsHistogramCanvas

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 84 · prototype

```
SLATE_END_ARGS () SCVDMetricsHistogramCanvas::SCVDMetricsHistogramCanvas()
```

Реализация для этой записи пока не установлена.

<a id="sym-122955"></a>

## SCVDMetricsHistogramCanvas::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 86 · prototype

```
void SCVDMetricsHistogramCanvas::Construct(const FArguments & InArgs,TSharedPtr<SCVDMetricsHistogramData> & InHistogramData,TSharedPtr<FChaosVDMetricsViewerState> & InViewerState)
```

[Разбор связанной реализации](symbols-0123.md#sym-122927)

<a id="sym-122956"></a>

## SCVDMetricsHistogramCanvas::Tick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 89 · prototype

```
void SCVDMetricsHistogramCanvas::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0123.md#sym-122933)

<a id="sym-122957"></a>

## SCVDMetricsHistogramCanvas::OnPaint

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 90 · prototype

```
int32 SCVDMetricsHistogramCanvas::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122928)

<a id="sym-122958"></a>

## SCVDMetricsHistogramCanvas::OnMouseButtonUp

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 91 · prototype

```
FReply SCVDMetricsHistogramCanvas::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0123.md#sym-122931)

<a id="sym-122959"></a>

## SCVDMetricsHistogramCanvas::OnMouseMove

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 92 · prototype

```
FReply SCVDMetricsHistogramCanvas::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0123.md#sym-122932)

<a id="sym-122960"></a>

## SCVDMetricsHistogramCanvas::PaintBackground

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 94 · prototype

```
int32 SCVDMetricsHistogramCanvas::PaintBackground(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122929)

<a id="sym-122961"></a>

## SCVDMetricsHistogramCanvas::PaintValues

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 95 · prototype

```
int32 SCVDMetricsHistogramCanvas::PaintValues(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122930)

<a id="sym-122962"></a>

## SCVDMetricsHistogramCanvas::GetScrollBarAreaGeometry

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 97 · prototype

```
FGeometry SCVDMetricsHistogramCanvas::GetScrollBarAreaGeometry() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122935)

<a id="sym-122963"></a>

## SCVDMetricsHistogramCanvas::GetHistogramBarsGeometry

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 98 · prototype

```
FGeometry SCVDMetricsHistogramCanvas::GetHistogramBarsGeometry(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122936)

<a id="sym-122964"></a>

## SCVDMetricsHistogramCanvas::GetClippingGeometry

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 100 · prototype

```
FGeometry SCVDMetricsHistogramCanvas::GetClippingGeometry(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122937)

<a id="sym-122965"></a>

## SCVDMetricsHistogramCanvas::GetIndexFromScreenSpacePosition

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 101 · prototype

```
int32 SCVDMetricsHistogramCanvas::GetIndexFromScreenSpacePosition(const FVector2D & ScreenSpacePosition) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122938)

<a id="sym-122966"></a>

## SCVDMetricsHistogramCanvas::GetTooltipText

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SCVDMetricsHistogram.h, строка 102 · prototype

```
FText SCVDMetricsHistogramCanvas::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122934)

<a id="sym-122967"></a>

## SParticleMetricRowWidget::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 17 · function

```
void SParticleMetricRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,TSharedPtr<FParticleMetricEntry> InItem,ChaosVDCollisionComplexityFilteringOptions Complexity,ChaosVDParticleMetricsType Metric,TSharedPtr<FParticleMetricEntry> InSumMetric)
```

AST · строки 17–24

```
19 Записывает в Item значение InItem
20 Записывает в SelectedComplexity значение Complexity
21 Записывает в SelectedMetric значение Metric
22 Записывает в SumMetric значение InSumMetric
23 Вызывает SMultiColumnTableRow<TSharedPtr<FParticleMetricEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-122968"></a>

## SParticleMetricRowWidget::GenerateWidgetForColumn

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 26 · function

```
TSharedRef<SWidget> SParticleMetricRowWidget::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 26–76

```
28 Объявляет — FText ItemText = FText::GetEmpty();
29 Объявляет — FText TooltipText = FText::GetEmpty();
31 Объявляет — FNumberFormattingOptions MetricFormatOptions;
32 Вызывает MetricFormatOptions.SetMinimumFractionalDigits(2)
33 Вызывает MetricFormatOptions.SetMaximumFractionalDigits(2)
35 Объявляет — ETextJustify::Type Alignment = ETextJustify::Left;
37 Если (ColumnName == SChaosVDMetricsView::ColumnNames.Name)
39   Записывает в ItemText значение FText::FromName(Item->ParticleName)
40   Записывает в TooltipText значение ItemText
42 Иначе
42   Если (ColumnName == SChaosVDMetricsView::ColumnNames.Metric)
44     Объявляет — const double Metric = Item->GetMetric(SelectedComplexity, SelectedMetric);
45     Записывает в ItemText значение FText::AsNumber(Metric, &MetricFormatOptions)
47     Если (SelectedMetric == ChaosVDParticleMetricsType::PrimitiveDensity)
49       Объявляет — const double Volume = Item->GetVolumeSafe();
51       Записывает в TooltipText значение FText::Format(LOCTEXT("PrimitiveDensityTooltip", "{0}/{1}"), FText::AsNumber(Metric * Volume, &MetricFormatOptions), FText::AsNumber(Volume, &MetricFormatOptions) )
56     Иначе
58       Записывает в TooltipText значение ItemText
61     Записывает в Alignment значение ETextJustify::Right
63   Иначе
63     Если (ColumnName == SChaosVDMetricsView::ColumnNames.Percentage)
65       Объявляет — const double TotalMetric = SumMetric->GetMetric(SelectedComplexity, SelectedMetric);
66       Записывает в ItemText значение FText::AsNumber(TotalMetric == 0.0 ? 0 : Item->GetMetric(SelectedComplexity, SelectedMetric) / TotalMetric * 100, &MetricFormatOptions)
67       Записывает в TooltipText значение ItemText
68       Записывает в Alignment значение ETextJustify::Right
71 Возвращает SNew(STextBlock) .Text(ItemText) .ToolTipText(TooltipText) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .Justification(Alignment)
```

<a id="sym-122969"></a>

## SChaosVDMetricsView::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 78 · function

```
void SChaosVDMetricsView::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDScene> InCVDScene,TSharedPtr<FChaosVDMetricsViewerState> InViewerState)
```

AST · строки 78–155

```
80 Записывает в SumStatistics значение MakeShared<FParticleMetricEntry>()
81 Записывает в ViewerState значение InViewerState
83 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchBoxHint", "Search by objects")) .OnTextChanged_Lambda([this](const FText& SearchText) { this->ApplyFiltering(); }) .IsEnabled_Lambda([this]() { return ViewerState && ViewerState->IsParticleDataValid(); }) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search by object name.")) ] ] + SVerticalBox::Slot() .FillHeight(1) .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SAssignNew(ComplexityListView, SListView<TSharedPtr<::FParticleMetricEntry>>) .Orientation(Orient_Vertical) .ListItemsSource(&FilteredParticleEntries) .OnGenerateRow_Raw(this, &SChaosVDMetricsView::GenerateComplexityEntryRow) .OnMouseButtonDoubleClick(this, &SChaosVDMetricsView::HandleListDoubleClick) .OnSelectionChanged(this, &SChaosVDMetricsView::HandleListSelectionChanged) .SelectionMode(ESelectionMode::Single) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SChaosVDMetricsView::ColumnNames.Name).DefaultLabel(LOCTEXT("ColumnNameLabel", "Name")).FillWidth(4) + SHeaderRow::Column(SChaosVDMetricsView::ColumnNames.Metric).DefaultLabel(LOCTEXT("ColumnMetricLabel", "Metric")).FillWidth(1) [ SNew( SBox ) .HeightOverride(24.0f) .Padding(0.0f) .VAlign(VAlign_Center) [ SAssignNew(MetricHeaderText, STextBlock) .Text(LOCTEXT("ColumnMetricLabel", "Metric")) ] ] + SHeaderRow::Column(SChaosVDMetricsView::ColumnNames.Percentage).DefaultLabel(LOCTEXT("ColumnPercentageLabel", "Percentage")).FillWidth(1) ) ] ]
139 Записывает в CVDScene значение InCVDScene
141 Вызывает ViewerState->OnSelectedMetricChanged().AddSPLambda(this, [this](const ChaosVDParticleMetricsType& Metrics, const ChaosVDCollisionComplexityFilteringOptions& Complexity) { ApplyFiltering(); })
145 Вызывает ViewerState->OnSelectionBoxChanged().AddSPLambda(this, [this](const FBox2D& Selection) { ApplyFiltering(); })
149 Вызывает ViewerState->OnHistogramFilterChanged().AddSPLambda(this, [this](double Min, double Max) { ApplyFiltering(); })
154 Вызывает ApplyFiltering()
```

<a id="sym-122970"></a>

## SChaosVDMetricsView::Construct::__anon683b05910102

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 98 · function

```
SChaosVDMetricsView::Construct::__anon683b05910102(const FText& SearchText)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [this]
99 Вызывает this->ApplyFiltering()
```

<a id="sym-122971"></a>

## SChaosVDMetricsView::Construct::__anon683b05910202

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 102 · function

```
SChaosVDMetricsView::Construct::__anon683b05910202()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Возвращает ViewerState && ViewerState->IsParticleDataValid()
```

<a id="sym-122972"></a>

## SChaosVDMetricsView::Construct::__anon683b05910302

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 142 · function

```
SChaosVDMetricsView::Construct::__anon683b05910302(const ChaosVDParticleMetricsType& Metrics, const ChaosVDCollisionComplexityFilteringOptions& Complexity)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [this]
143 Вызывает ApplyFiltering()
```

<a id="sym-122973"></a>

## SChaosVDMetricsView::Construct::__anon683b05910402

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 146 · function

```
SChaosVDMetricsView::Construct::__anon683b05910402(const FBox2D& Selection)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [this]
147 Вызывает ApplyFiltering()
```

<a id="sym-122974"></a>

## SChaosVDMetricsView::Construct::__anon683b05910502

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 150 · function

```
SChaosVDMetricsView::Construct::__anon683b05910502(double Min, double Max)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [this]
151 Вызывает ApplyFiltering()
```

<a id="sym-122975"></a>

## SChaosVDMetricsView::GenerateComplexityEntryRow

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 157 · function

```
TSharedRef<ITableRow> SChaosVDMetricsView::GenerateComplexityEntryRow(TSharedPtr<FParticleMetricEntry> ParticleComplexityEntry,const TSharedRef<STableViewBase> & TableViewBase) const
```

AST · строки 157–160

```
159 Возвращает SNew(SParticleMetricRowWidget, TableViewBase, ParticleComplexityEntry, ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric(), SumStatistics)
```

<a id="sym-122976"></a>

## SChaosVDMetricsView::HandleListDoubleClick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 161 · function

```
void SChaosVDMetricsView::HandleListDoubleClick(TSharedPtr<FParticleMetricEntry> ParticleComplexityEntry)
```

AST · строки 161–180

```
163 Если (!ParticleComplexityEntry)
165   Завершает вызов без значения
167 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = CVDScene.Pin();
168 Если (!ScenePtr)
170   Завершает вызов без значения
172 Объявляет — TSharedPtr<FChaosVDSceneParticle> ParticleInstance = ScenePtr->GetParticleInstance(ParticleComplexityEntry->SolverID, ParticleComplexityEntry->ParticleID);
173 Если (!ParticleInstance)
175   Завершает вызов без значения
178 Вызывает ScenePtr->SetSelected(Chaos::VD::TypedElementDataUtil::AcquireTypedElementHandleForStruct(ParticleInstance.Get(), true))
179 Вызывает ScenePtr->OnFocusRequest().Broadcast(ParticleInstance->GetBoundingBox())
```

<a id="sym-122977"></a>

## SChaosVDMetricsView::HandleListSelectionChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 181 · function

```
void SChaosVDMetricsView::HandleListSelectionChanged(TSharedPtr<FParticleMetricEntry> ParticleComplexityEntry,ESelectInfo::Type SelectionType)
```

AST · строки 181–197

```
183 Если (!ParticleComplexityEntry)
185   Завершает вызов без значения
187 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = CVDScene.Pin();
188 Если (!ScenePtr)
190   Завершает вызов без значения
192 Объявляет — TSharedPtr<FChaosVDSceneParticle> ParticleInstance = ScenePtr->GetParticleInstance(ParticleComplexityEntry->SolverID, ParticleComplexityEntry->ParticleID);
193 Если (!ParticleInstance)
195   Завершает вызов без значения
```

<a id="sym-122978"></a>

## SChaosVDMetricsView::ApplyFiltering

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 199 · function

```
void SChaosVDMetricsView::ApplyFiltering()
```

AST · строки 199–257

```
201 Вызывает FilteredParticleEntries.Reset()
203 Если (!ViewerState || !ViewerState->IsParticleDataValid())
205   Вызывает ComplexityListView->RebuildList()
206   Завершает вызов без значения
209 Объявляет — TArray<TSharedPtr<FParticleMetricEntry>> ParticleMetrics = *(ViewerState->GetParticleEntries());
211 Записывает в *SumStatistics значение FParticleMetricEntry()
213 Объявляет — const FBox2D& SelectionBox = ViewerState->GetSelectionBox();
215 Объявляет — const FBox& SelectionBox3D = FBox(FVector(SelectionBox.Min.X,SelectionBox.Min.Y,0),FVector(SelectionBox.Max.X,SelectionBox.Max.Y,0));
217 Объявляет — double HistogramMin;
218 Объявляет — double HistogramMax;
220 Вызывает ViewerState->GetHistogramFilter(HistogramMin, HistogramMax)
222 Перебор — for (const TSharedPtr<FParticleMetricEntry>& Metric : ParticleMetrics)
224   Вызывает SumStatistics->Aggregate(*Metric)
226   Объявляет — double MetricValue = Metric->GetMetric(ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric());
227   Объявляет — bool bInHistogramRange = HistogramMin < 0 || HistogramMax < 0 || (MetricValue >= HistogramMin && MetricValue <= HistogramMax);
229   Объявляет — bool bInHeatmapSelection = (SelectionBox.GetArea() == 0 || Metric->ParticleBounds.IntersectXY(SelectionBox3D));
231   Объявляет — bool bInNameFilter = Metric->ParticleName.ToString().ToLower().Contains(SearchBox->GetText().ToString().ToLower());
233   Если (bInHistogramRange && bInHeatmapSelection && bInNameFilter)
235     Вызывает FilteredParticleEntries.Add(Metric)
239 Вызывает FilteredParticleEntries.Sort([this](const TSharedPtr<FParticleMetricEntry>& Entry1, const TSharedPtr<FParticleMetricEntry>& Entry2) { return Entry1->GetMetric(ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric()) > Entry2->GetMetric(ViewerState->GetSelectedComplexity(),ViewerState->GetSelectedMetric()); })
244 Выбор ветви — switch (ViewerState->GetSelectedMetric())
246   Ветка ChaosVDParticleMetricsType::MemoryUsage
247     Вызывает MetricHeaderText->SetText(LOCTEXT("MemoryUsageSelectorLabel", "Memory Usage"))
248     Вызывает MetricHeaderText->SetToolTipText(LOCTEXT("MemoryUsageToolTipLabel", "Memory Usage in Bytes"))
249     Выходит из ближайшего цикла или switch — break;
250   Ветка ChaosVDParticleMetricsType::PrimitiveDensity
251     Вызывает MetricHeaderText->SetText(LOCTEXT("PrimitiveDensitySelectorLabel", "Primitive Density"))
252     Вызывает MetricHeaderText->SetToolTipText(LOCTEXT("PrimitiveDensityToolTipLabel", "Density as #Primitives / M^3"))
253     Выходит из ближайшего цикла или switch — break;
256 Вызывает ComplexityListView->RebuildList()
```

<a id="sym-122979"></a>

## SChaosVDMetricsView::ApplyFiltering::__anon683b05910602

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.cpp, строка 240 · function

```
SChaosVDMetricsView::ApplyFiltering::__anon683b05910602(const TSharedPtr<FParticleMetricEntry>& Entry1, const TSharedPtr<FParticleMetricEntry>& Entry2)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this]
241 Возвращает Entry1->GetMetric(ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric()) > Entry2->GetMetric(ViewerState->GetSelectedComplexity(),ViewerState->GetSelectedMetric())
```

<a id="sym-122980"></a>

## SParticleMetricRowWidget::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 29 · function

```
SParticleMetricRowWidget::SLATE_BEGIN_ARGS(SParticleMetricRowWidget)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-122981"></a>

## SParticleMetricRowWidget::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 30 · prototype

```
SParticleMetricRowWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-122982"></a>

## SParticleMetricRowWidget::GenerateWidgetForColumn

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 34 · prototype

```
TSharedRef<SWidget> SParticleMetricRowWidget::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0123.md#sym-122968)

<a id="sym-122983"></a>

## SChaosVDMetricsView::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 45 · function

```
SChaosVDMetricsView::SLATE_BEGIN_ARGS(SChaosVDMetricsView)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-122984"></a>

## SChaosVDMetricsView::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 46 · prototype

```
SChaosVDMetricsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-122985"></a>

## SChaosVDMetricsView::Reset

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 50 · prototype

```
void SChaosVDMetricsView::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-122986"></a>

## SChaosVDMetricsView::ApplyFiltering

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 52 · prototype

```
void SChaosVDMetricsView::ApplyFiltering()
```

[Разбор связанной реализации](symbols-0123.md#sym-122978)

<a id="sym-122987"></a>

## SChaosVDMetricsView::GenerateComplexityEntryRow

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 68 · prototype

```
TSharedRef<ITableRow> SChaosVDMetricsView::GenerateComplexityEntryRow(TSharedPtr<FParticleMetricEntry> ParticleComplexityEntry,const TSharedRef<STableViewBase> & TableViewBase) const
```

[Разбор связанной реализации](symbols-0123.md#sym-122975)

<a id="sym-122988"></a>

## SChaosVDMetricsView::HandleListDoubleClick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 69 · prototype

```
void SChaosVDMetricsView::HandleListDoubleClick(TSharedPtr<FParticleMetricEntry> ParticleComplexityEntry)
```

[Разбор связанной реализации](symbols-0123.md#sym-122976)

<a id="sym-122989"></a>

## SChaosVDMetricsView::HandleListSelectionChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsView.h, строка 70 · prototype

```
void SChaosVDMetricsView::HandleListSelectionChanged(TSharedPtr<FParticleMetricEntry> ParticleComplexityEntry,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0123.md#sym-122977)

<a id="sym-122990"></a>

## FChaosVDMetricsViewerState::OnSelectedMetricChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 13 · function

```
TMulticastDelegateRegistration<FChaosVDMetricsViewerState::FSelectedMetricChangedSignature> & FChaosVDMetricsViewerState::OnSelectedMetricChanged()
```

Границы Ctags · строки 13–16

```
15 Возвращает SelectedMetricChangedDelegate
```

<a id="sym-122991"></a>

## FChaosVDMetricsViewerState::OnSelectionBoxChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 18 · function

```
TMulticastDelegateRegistration<FChaosVDMetricsViewerState::FSelectionBoxChangedSignature> & FChaosVDMetricsViewerState::OnSelectionBoxChanged()
```

Границы Ctags · строки 18–21

```
20 Возвращает SelectionBoxChangedDelegate
```

<a id="sym-122992"></a>

## FChaosVDMetricsViewerState::OnHeatmapCellSizeChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 23 · function

```
TMulticastDelegateRegistration<FChaosVDMetricsViewerState::FHeatmapCellSizeChangedSignature> & FChaosVDMetricsViewerState::OnHeatmapCellSizeChanged()
```

Границы Ctags · строки 23–26

```
25 Возвращает HeatmapCellSizeChangedDelegate
```

<a id="sym-122993"></a>

## FChaosVDMetricsViewerState::OnHistogramFilterChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 28 · function

```
TMulticastDelegateRegistration<FChaosVDMetricsViewerState::FHistogramFilterSignature> & FChaosVDMetricsViewerState::OnHistogramFilterChanged()
```

Границы Ctags · строки 28–31

```
30 Возвращает HistogramFilterChangedDelegate
```

<a id="sym-122994"></a>

## FChaosVDMetricsViewerState::SetSelectedComplexity

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 33 · function

```
void FChaosVDMetricsViewerState::SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions Complexity)
```

AST · строки 33–45

```
35 Если (SelectedComplexity == Complexity)
37   Завершает вызов без значения
40 Записывает в SelectedComplexity значение Complexity
42 Вызывает UpdateDataFromSettings()
44 Вызывает SelectedMetricChangedDelegate.Broadcast(SelectedMetric, SelectedComplexity)
```

<a id="sym-122995"></a>

## FChaosVDMetricsViewerState::SetSelectedMetric

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 47 · function

```
void FChaosVDMetricsViewerState::SetSelectedMetric(ChaosVDParticleMetricsType Metric)
```

AST · строки 47–59

```
49 Если (SelectedMetric == Metric)
51   Завершает вызов без значения
54 Записывает в SelectedMetric значение Metric
56 Вызывает UpdateDataFromSettings()
58 Вызывает SelectedMetricChangedDelegate.Broadcast(SelectedMetric, SelectedComplexity)
```

<a id="sym-122996"></a>

## FChaosVDMetricsViewerState::GetSelectedComplexity

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 61 · function

```
ChaosVDCollisionComplexityFilteringOptions FChaosVDMetricsViewerState::GetSelectedComplexity()
```

AST · строки 61–64

```
63 Возвращает SelectedComplexity
```

<a id="sym-122997"></a>

## FChaosVDMetricsViewerState::GetSelectedMetric

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 66 · function

```
ChaosVDParticleMetricsType FChaosVDMetricsViewerState::GetSelectedMetric()
```

AST · строки 66–69

```
68 Возвращает SelectedMetric
```

<a id="sym-122998"></a>

## FChaosVDMetricsViewerState::SetSelectionBox

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 71 · function

```
void FChaosVDMetricsViewerState::SetSelectionBox(const FBox2D & InSelectionBox)
```

AST · строки 71–76

```
73 Записывает в SelectionBox значение InSelectionBox
75 Вызывает SelectionBoxChangedDelegate.Broadcast(SelectionBox)
```

<a id="sym-122999"></a>

## FChaosVDMetricsViewerState::GetSelectionBox

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 78 · function

```
const FBox2D & FChaosVDMetricsViewerState::GetSelectionBox() const
```

Границы Ctags · строки 78–81

```
80 Возвращает SelectionBox
```

<a id="sym-123000"></a>

## FChaosVDMetricsViewerState::GetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 83 · function

```
uint32 FChaosVDMetricsViewerState::GetHeatmapCellSize() const
```

AST · строки 83–86

```
85 Возвращает HeatmapCellSize
```

