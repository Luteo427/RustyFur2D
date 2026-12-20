# Записи 120001–121000

[По модулям](README.md) · [Предыдущий том](symbols-0120.md) · [Следующий том](symbols-0122.md)

<a id="sym-120001"></a>

## UChaosVDSolverCollisionDataComponent::UChaosVDSolverCollisionDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.cpp, строка 10 · function

```
UChaosVDSolverCollisionDataComponent::UChaosVDSolverCollisionDataComponent()
```

AST · строки 10–14

```
12 Вызывает SetCanEverAffectNavigation(false)
13 Записывает в bNavigationRelevant значение false
```

<a id="sym-120002"></a>

## UChaosVDSolverCollisionDataComponent::UpdateCollisionData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.cpp, строка 16 · function

```
void UChaosVDSolverCollisionDataComponent::UpdateCollisionData(const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>> & InMidPhaseData)
```

AST · строки 16–39

```
18 Вызывает ClearData()
20 Вызывает AllMidPhases.Reserve(InMidPhaseData.Num())
21 Записывает в AllMidPhases значение InMidPhaseData
23 Вызывает MidPhasesByParticleID0.Reserve(InMidPhaseData.Num())
24 Вызывает MidPhasesByParticleID1.Reserve(InMidPhaseData.Num())
26 Перебор — for (const TSharedPtr<FChaosVDParticlePairMidPhase>& ParticleIDMidPhase : InMidPhaseData)
28   Вызывает Chaos::VisualDebugger::Utils::AddDataDataToParticleIDMap(MidPhasesByParticleID0, ParticleIDMidPhase, ParticleIDMidPhase->Particle0Idx)
29   Вызывает Chaos::VisualDebugger::Utils::AddDataDataToParticleIDMap(MidPhasesByParticleID1, ParticleIDMidPhase, ParticleIDMidPhase->Particle1Idx)
31   Вызывает ConstraintsByParticleID0.Reserve(ParticleIDMidPhase->Constraints.Num())
32   Вызывает ConstraintsByParticleID1.Reserve(ParticleIDMidPhase->Constraints.Num())
33   Перебор — for (FChaosVDConstraint& Constraint : ParticleIDMidPhase->Constraints)
35     Вызывает Chaos::VisualDebugger::Utils::AddDataDataToParticleIDMap<FChaosVDConstraintByParticleMap, FChaosVDConstraint*>(ConstraintsByParticleID0, &Constraint, Constraint.Particle0Index)
36     Вызывает Chaos::VisualDebugger::Utils::AddDataDataToParticleIDMap<FChaosVDConstraintByParticleMap, FChaosVDConstraint*>(ConstraintsByParticleID1, &Constraint, Constraint.Particle1Index)
```

<a id="sym-120003"></a>

## UChaosVDSolverCollisionDataComponent::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.cpp, строка 41 · function

```
void UChaosVDSolverCollisionDataComponent::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

AST · строки 41–47

```
43 Если (EnumHasAnyFlags(InSolverFrameStageData.StageFlags, EChaosVDSolverStageFlags::ExplicitStage))
45   Вызывает UpdateCollisionData(InSolverFrameStageData.RecordedMidPhases)
```

<a id="sym-120004"></a>

## UChaosVDSolverCollisionDataComponent::GetMidPhasesForParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.cpp, строка 49 · function

```
const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>> * UChaosVDSolverCollisionDataComponent::GetMidPhasesForParticle(int32 ParticleID,EChaosVDParticlePairSlot Options) const
```

AST · строки 49–52

```
51 Возвращает Chaos::VisualDebugger::Utils::GetDataFromParticlePairMaps<FChaosVDMidPhaseByParticleMap, TSharedPtr<FChaosVDParticlePairMidPhase>>(MidPhasesByParticleID0, MidPhasesByParticleID1, ParticleID, Options)
```

<a id="sym-120005"></a>

## UChaosVDSolverCollisionDataComponent::GetConstraintsForParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.cpp, строка 54 · function

```
const TArray<FChaosVDConstraint * > * UChaosVDSolverCollisionDataComponent::GetConstraintsForParticle(int32 ParticleID,EChaosVDParticlePairSlot Options) const
```

AST · строки 54–57

```
56 Возвращает Chaos::VisualDebugger::Utils::GetDataFromParticlePairMaps<FChaosVDConstraintByParticleMap, FChaosVDConstraint*>(ConstraintsByParticleID0, ConstraintsByParticleID1, ParticleID, Options)
```

<a id="sym-120006"></a>

## UChaosVDSolverCollisionDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.cpp, строка 59 · function

```
void UChaosVDSolverCollisionDataComponent::ClearData()
```

AST · строки 59–66

```
61 Вызывает AllMidPhases.Reset()
62 Вызывает MidPhasesByParticleID0.Reset()
63 Вызывает MidPhasesByParticleID1.Reset()
64 Вызывает ConstraintsByParticleID0.Reset()
65 Вызывает ConstraintsByParticleID1.Reset()
```

<a id="sym-120007"></a>

## UChaosVDSolverCollisionDataComponent::UChaosVDSolverCollisionDataComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.h, строка 27 · prototype

```
UChaosVDSolverCollisionDataComponent::UChaosVDSolverCollisionDataComponent()
```

[Разбор связанной реализации](symbols-0121.md#sym-120001)

<a id="sym-120008"></a>

## UChaosVDSolverCollisionDataComponent::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.h, строка 29 · prototype

```
void UChaosVDSolverCollisionDataComponent::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120003)

<a id="sym-120009"></a>

## UChaosVDSolverCollisionDataComponent::GetMidPhases

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.h, строка 31 · function

```
const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>> & UChaosVDSolverCollisionDataComponent::GetMidPhases() const
```

Границы Ctags · строки 31–34

```
33 Возвращает AllMidPhases
```

<a id="sym-120010"></a>

## UChaosVDSolverCollisionDataComponent::GetMidPhasesForParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.h, строка 36 · prototype

```
const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>> * UChaosVDSolverCollisionDataComponent::GetMidPhasesForParticle(int32 ParticleID,EChaosVDParticlePairSlot Options) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120004)

<a id="sym-120011"></a>

## UChaosVDSolverCollisionDataComponent::GetConstraintsForParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.h, строка 37 · prototype

```
const TArray<FChaosVDConstraint * > * UChaosVDSolverCollisionDataComponent::GetConstraintsForParticle(int32 ParticleID,EChaosVDParticlePairSlot Options) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120005)

<a id="sym-120012"></a>

## UChaosVDSolverCollisionDataComponent::ClearData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.h, строка 39 · prototype

```
void UChaosVDSolverCollisionDataComponent::ClearData()
```

[Разбор связанной реализации](symbols-0121.md#sym-120006)

<a id="sym-120013"></a>

## UChaosVDSolverCollisionDataComponent::UpdateCollisionData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverCollisionDataComponent.h, строка 43 · prototype

```
void UChaosVDSolverCollisionDataComponent::UpdateCollisionData(const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>> & InMidPhaseData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120002)

<a id="sym-120014"></a>

## UChaosVDSolverDataComponent::SetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverDataComponent.cpp, строка 7 · function

```
void UChaosVDSolverDataComponent::SetScene(const TWeakPtr<FChaosVDScene> & InSceneWeakPtr)
```

Выполняет присваивание SceneWeakPtr из InSceneWeakPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в SceneWeakPtr значение InSceneWeakPtr
```

<a id="sym-120015"></a>

## UChaosVDSolverDataComponent::SetVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverDataComponent.cpp, строка 12 · function

```
void UChaosVDSolverDataComponent::SetVisibility(bool bNewIsVisible)
```

Выполняет присваивание bIsVisible из bNewIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в bIsVisible значение bNewIsVisible
```

<a id="sym-120016"></a>

## UChaosVDSolverJointConstraintDataComponent::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverJointConstraintDataComponent.cpp, строка 11 · function

```
void UChaosVDSolverJointConstraintDataComponent::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

AST · строки 11–17

```
13 Если (EnumHasAnyFlags(InSolverFrameStageData.StageFlags, EChaosVDSolverStageFlags::ExplicitStage))
15   Вызывает UpdateConstraintData(InSolverFrameStageData.RecordedJointConstraints)
```

<a id="sym-120017"></a>

## UChaosVDSolverJointConstraintDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverJointConstraintDataComponent.cpp, строка 19 · function

```
void UChaosVDSolverJointConstraintDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

AST · строки 19–25

```
21 Вызывает Super::AppendSceneCompositionTestData(OutStateTestData)
23 Объявляет — int32& CurrentCount = OutStateTestData.ObjectsCountByType.FindOrAdd(Chaos::VD::Test::SceneObjectTypes::JointConstraint);
24 Обновляет CurrentCount операцией += с AllConstraints.Num()
```

<a id="sym-120018"></a>

## UChaosVDSolverJointConstraintDataComponent::UpdateFromNewSolverStageData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverJointConstraintDataComponent.h, строка 16 · prototype

```
UE_API void UChaosVDSolverJointConstraintDataComponent::UpdateFromNewSolverStageData(const FChaosVDSolverFrameData & InSolverFrameData,const FChaosVDFrameStageData & InSolverFrameStageData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120016)

<a id="sym-120019"></a>

## UChaosVDSolverJointConstraintDataComponent::AppendSceneCompositionTestData

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDSolverJointConstraintDataComponent.h, строка 18 · prototype

```
void UChaosVDSolverJointConstraintDataComponent::AppendSceneCompositionTestData(FChaosVDSceneCompositionTestData & OutStateTestData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120017)

<a id="sym-120020"></a>

## UChaosVDStaticMeshComponent::GetGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 14 · function

```
uint32 UChaosVDStaticMeshComponent::GetGeometryKey() const
```

AST · строки 14–17

```
16 Возвращает CurrentGeometryKey
```

<a id="sym-120021"></a>

## UChaosVDStaticMeshComponent::UpdateVisibilityForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 19 · function

```
void UChaosVDStaticMeshComponent::UpdateVisibilityForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

AST · строки 19–28

```
21 Если (InInstanceHandle->GetMeshComponent() != this)
23   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Attempted to update a mesh instance using a handle from another component. No instances were updated | Handle Component [%ls] | Current Component [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(InInstanceHandle->GetMeshComponent()), *GetNameSafe(this))
24   Завершает вызов без значения
27 Вызывает SetVisibility(InInstanceHandle->GetState().bIsVisible)
```

<a id="sym-120022"></a>

## UChaosVDStaticMeshComponent::UpdateSelectionStateForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 30 · function

```
void UChaosVDStaticMeshComponent::UpdateSelectionStateForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

AST · строки 30–35

```
32 Записывает в bIsOwningParticleSelected значение InInstanceHandle->GetState().bIsSelected
34 Вызывает PushSelectionToProxy()
```

<a id="sym-120023"></a>

## UChaosVDStaticMeshComponent::ShouldRenderSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 37 · function

```
bool UChaosVDStaticMeshComponent::ShouldRenderSelected() const
```

AST · строки 37–40

```
39 Возвращает bIsOwningParticleSelected
```

<a id="sym-120024"></a>

## UChaosVDStaticMeshComponent::UpdateColorForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 42 · function

```
void UChaosVDStaticMeshComponent::UpdateColorForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

AST · строки 42–72

```
44 Если (InInstanceHandle->GetMeshComponent() != this)
46   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Attempted to update a mesh instance using a handle from another component. No instances were updated | Handle Component [%ls] | Current Component [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(InInstanceHandle->GetMeshComponent()), *GetNameSafe(this))
47   Завершает вызов без значения
50 Объявляет — FLinearColor NewColor = InInstanceHandle->GetInstanceColor();
52 Объявляет — const bool bIsSolidColor = FMath::IsNearlyEqual(NewColor.A, 1.0f);
54 Объявляет — bool bHasOpaqueMaterial = !EnumHasAnyFlags(MeshComponentAttributeFlags, EChaosVDMeshAttributesFlags::TranslucentGeometry);
56 Объявляет — constexpr int32 ColorPrimitiveDataIndex = 0;
57 Вызывает SetCustomPrimitiveDataVector4(ColorPrimitiveDataIndex, NewColor)
60 Если (bHasOpaqueMaterial != bIsSolidColor)
62   Объявляет — TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilder = GeometryBuilderWeakPtr.Pin();
63   Если (ensure(GeometryBuilder))
65     Вызывает EmptyOverrideMaterials()
67     Вызывает Chaos::VisualDebugger::Utils::EnumAddToggleFlag(MeshComponentAttributeFlags, EChaosVDMeshAttributesFlags::TranslucentGeometry)
69     Вызывает GeometryBuilder->RequestMaterialUpdate(this)
```

<a id="sym-120025"></a>

## UChaosVDStaticMeshComponent::UpdateWorldTransformForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 74 · function

```
void UChaosVDStaticMeshComponent::UpdateWorldTransformForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

AST · строки 74–83

```
76 Если (InInstanceHandle->GetMeshComponent() != this)
78   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Attempted to update a mesh instance using a handle from another component. No instances were updated | Handle Component [%ls] | Current Component [%ls]", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(InInstanceHandle->GetMeshComponent()), *GetNameSafe(this))
79   Завершает вызов без значения
82 Вызывает SetWorldTransform(InInstanceHandle->GetWorldTransform())
```

<a id="sym-120026"></a>

## UChaosVDStaticMeshComponent::Reset

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 85 · function

```
void UChaosVDStaticMeshComponent::Reset()
```

AST · строки 85–96

```
87 Записывает в bIsMeshReady значение false
88 Записывает в bIsDestroyed значение false
89 Записывает в MeshReadyDelegate значение FChaosVDMeshReadyDelegate()
90 Записывает в ComponentEmptyDelegate значение FChaosVDMeshComponentEmptyDelegate()
92 Вызывает SetStaticMesh(nullptr)
94 Записывает в CurrentMeshDataHandle значение nullptr
95 Записывает в CurrentGeometryKey значение 0
```

<a id="sym-120027"></a>

## UChaosVDStaticMeshComponent::AddMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 98 · function

```
TSharedPtr<FChaosVDInstancedMeshData> UChaosVDStaticMeshComponent::AddMeshInstance(const FTransform InstanceTransform,bool bIsWorldSpace,const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InGeometryHandle,int32 ParticleID,int32 SolverID)
```

AST · строки 98–115

```
101 Объявляет — constexpr int32 StaticMeshInstanceIndex = 0;
103 Записывает в CurrentMeshDataHandle значение MakeShared<FChaosVDInstancedMeshData>(StaticMeshInstanceIndex, this, ParticleID, SolverID, InGeometryHandle)
105 Объявляет — const uint32 NewHandleGeometryKey = InGeometryHandle->GetGeometryKey();
107 Если (!UpdateGeometryKey(NewHandleGeometryKey))
109   Возвращает nullptr
112 Вызывает CurrentMeshDataHandle->SetWorldTransform(InstanceTransform)
114 Возвращает CurrentMeshDataHandle
```

<a id="sym-120028"></a>

## UChaosVDStaticMeshComponent::AddExistingMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 117 · function

```
void UChaosVDStaticMeshComponent::AddExistingMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InMeshDataHandle)
```

AST · строки 117–130

```
120 Объявляет — constexpr int32 StaticMeshInstanceIndex = 0;
122 Объявляет — const uint32 NewHandleGeometryKey = InMeshDataHandle->ExtractedGeometryHandle->GetGeometryKey();
123 Если (!UpdateGeometryKey(NewHandleGeometryKey))
125   Завершает вызов без значения
128 Вызывает InMeshDataHandle->SetMeshInstanceIndex(StaticMeshInstanceIndex)
129 Вызывает InMeshDataHandle->SetMeshComponent(this)
```

<a id="sym-120029"></a>

## UChaosVDStaticMeshComponent::RemoveMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 132 · function

```
void UChaosVDStaticMeshComponent::RemoveMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InHandleToRemove,ERemovalMode Mode)
```

AST · строки 132–137

```
134 Вызывает SetStaticMesh(nullptr)
135 Записывает в CurrentMeshDataHandle значение nullptr
136 Вызывает ComponentEmptyDelegate.Broadcast(this)
```

<a id="sym-120030"></a>

## UChaosVDStaticMeshComponent::SetGeometryBuilder

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 139 · function

```
void UChaosVDStaticMeshComponent::SetGeometryBuilder(TWeakPtr<FChaosVDGeometryBuilder> GeometryBuilder)
```

Выполняет присваивание GeometryBuilderWeakPtr из GeometryBuilder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в GeometryBuilderWeakPtr значение GeometryBuilder
```

<a id="sym-120031"></a>

## UChaosVDStaticMeshComponent::GetMaterialType

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 144 · function

```
EChaosVDMaterialType UChaosVDStaticMeshComponent::GetMaterialType() const
```

AST · строки 144–152

```
146 Если (EnumHasAnyFlags(MeshComponentAttributeFlags, EChaosVDMeshAttributesFlags::TranslucentGeometry))
148   Возвращает EChaosVDMaterialType::SMTranslucent
151 Возвращает EChaosVDMaterialType::SMOpaque
```

<a id="sym-120032"></a>

## UChaosVDStaticMeshComponent::OnDisposed

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 154 · function

```
void UChaosVDStaticMeshComponent::OnDisposed()
```

AST · строки 154–171

```
156 Вызывает Reset()
158 Записывает в bIsDestroyed значение true
160 Вызывает SetRelativeTransform(FTransform::Identity)
162 Если (IsRegistered())
164   Вызывает UnregisterComponent()
167 Если (AActor* Owner =GetOwner())
169   Вызывает Owner->RemoveOwnedComponent(this)
```

<a id="sym-120033"></a>

## UChaosVDStaticMeshComponent::UpdateGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 173 · function

```
bool UChaosVDStaticMeshComponent::UpdateGeometryKey(uint32 NewHandleGeometryKey)
```

AST · строки 173–188

```
175 Если (CurrentGeometryKey != 0 && CurrentGeometryKey != NewHandleGeometryKey)
177   Вызывает ensure(false)
179   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Attempted to add a mesh instance belonging to another geometry key. No instance was added | CurrentKey [%u] | New Key [%u]", ANSI_TO_TCHAR(__FUNCTION__), CurrentGeometryKey, NewHandleGeometryKey)
180   Возвращает false
182 Иначе
184   Записывает в CurrentGeometryKey значение NewHandleGeometryKey
187 Возвращает true
```

<a id="sym-120034"></a>

## UChaosVDStaticMeshComponent::GetMeshDataInstanceHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 190 · function

```
TSharedPtr<FChaosVDInstancedMeshData> UChaosVDStaticMeshComponent::GetMeshDataInstanceHandle(int32 InstanceIndex) const
```

AST · строки 190–193

```
192 Возвращает CurrentMeshDataHandle
```

<a id="sym-120035"></a>

## UChaosVDStaticMeshComponent::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.cpp, строка 195 · function

```
void UChaosVDStaticMeshComponent::Initialize()
```

AST · строки 195–202

```
197 Объявляет — TSharedPtr<FChaosVDGeometryBuilder> GeometryBuilder = GeometryBuilderWeakPtr.Pin();
198 Если (ensure(GeometryBuilder))
200   Вызывает GeometryBuilder->RequestMaterialUpdate(this)
```

<a id="sym-120036"></a>

## UChaosVDStaticMeshComponent::UChaosVDStaticMeshComponent

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 17 · function

```
UChaosVDStaticMeshComponent::UChaosVDStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–24

```
18 Инициализирует — : Super(ObjectInitializer)
20 Вызывает SetCanEverAffectNavigation(false)
21 Записывает в bNavigationRelevant значение false
22 Записывает в bOverrideWireframeColor значение true
23 Записывает в WireframeColorOverride значение FColor::White
```

<a id="sym-120037"></a>

## UChaosVDStaticMeshComponent::IsMeshReady

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 28 · function

```
bool UChaosVDStaticMeshComponent::IsMeshReady() const
```

AST · строки 28–28

```
28 Возвращает bIsMeshReady
```

<a id="sym-120038"></a>

## UChaosVDStaticMeshComponent::SetIsMeshReady

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 30 · function

```
void UChaosVDStaticMeshComponent::SetIsMeshReady(bool bIsReady)
```

Выполняет присваивание bIsMeshReady из bIsReady. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bIsMeshReady значение bIsReady
```

<a id="sym-120039"></a>

## UChaosVDStaticMeshComponent::OnMeshReady

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 32 · function

```
FChaosVDMeshReadyDelegate * UChaosVDStaticMeshComponent::OnMeshReady()
```

Применяет унарный оператор & к MeshReadyDelegate и возвращает результат.

AST · строки 32–32

```
32 Возвращает &MeshReadyDelegate
```

<a id="sym-120040"></a>

## UChaosVDStaticMeshComponent::OnComponentEmpty

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 34 · function

```
FChaosVDMeshComponentEmptyDelegate * UChaosVDStaticMeshComponent::OnComponentEmpty()
```

Применяет унарный оператор & к ComponentEmptyDelegate и возвращает результат.

AST · строки 34–34

```
34 Возвращает &ComponentEmptyDelegate
```

<a id="sym-120041"></a>

## UChaosVDStaticMeshComponent::GetGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 36 · prototype

```
uint32 UChaosVDStaticMeshComponent::GetGeometryKey() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120020)

<a id="sym-120042"></a>

## UChaosVDStaticMeshComponent::UpdateVisibilityForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 37 · prototype

```
void UChaosVDStaticMeshComponent::UpdateVisibilityForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120021)

<a id="sym-120043"></a>

## UChaosVDStaticMeshComponent::UpdateSelectionStateForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 39 · prototype

```
void UChaosVDStaticMeshComponent::UpdateSelectionStateForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120022)

<a id="sym-120044"></a>

## UChaosVDStaticMeshComponent::ShouldRenderSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 41 · prototype

```
bool UChaosVDStaticMeshComponent::ShouldRenderSelected() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120023)

<a id="sym-120045"></a>

## UChaosVDStaticMeshComponent::UpdateColorForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 43 · prototype

```
void UChaosVDStaticMeshComponent::UpdateColorForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120024)

<a id="sym-120046"></a>

## UChaosVDStaticMeshComponent::UpdateWorldTransformForInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 44 · prototype

```
void UChaosVDStaticMeshComponent::UpdateWorldTransformForInstance(const TSharedRef<FChaosVDInstancedMeshData> & InInstanceHandle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120025)

<a id="sym-120047"></a>

## UChaosVDStaticMeshComponent::SetMeshComponentAttributeFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 46 · function

```
void UChaosVDStaticMeshComponent::SetMeshComponentAttributeFlags(EChaosVDMeshAttributesFlags Flags)
```

Выполняет присваивание MeshComponentAttributeFlags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в MeshComponentAttributeFlags значение Flags
```

<a id="sym-120048"></a>

## UChaosVDStaticMeshComponent::GetMeshComponentAttributeFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 47 · function

```
EChaosVDMeshAttributesFlags UChaosVDStaticMeshComponent::GetMeshComponentAttributeFlags() const
```

AST · строки 47–47

```
47 Возвращает MeshComponentAttributeFlags
```

<a id="sym-120049"></a>

## UChaosVDStaticMeshComponent::GetMeshDataInstanceHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 49 · prototype

```
TSharedPtr<FChaosVDInstancedMeshData> UChaosVDStaticMeshComponent::GetMeshDataInstanceHandle(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120034)

<a id="sym-120050"></a>

## UChaosVDStaticMeshComponent::Initialize

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 51 · prototype

```
void UChaosVDStaticMeshComponent::Initialize()
```

[Разбор связанной реализации](symbols-0121.md#sym-120035)

<a id="sym-120051"></a>

## UChaosVDStaticMeshComponent::Reset

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 52 · prototype

```
void UChaosVDStaticMeshComponent::Reset()
```

[Разбор связанной реализации](symbols-0121.md#sym-120026)

<a id="sym-120052"></a>

## UChaosVDStaticMeshComponent::AddMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 54 · prototype

```
TSharedPtr<FChaosVDInstancedMeshData> UChaosVDStaticMeshComponent::AddMeshInstance(const FTransform InstanceTransform,bool bIsWorldSpace,const TSharedRef<FChaosVDExtractedGeometryDataHandle> & InGeometryHandle,int32 ParticleID,int32 SolverID)
```

[Разбор связанной реализации](symbols-0121.md#sym-120027)

<a id="sym-120053"></a>

## UChaosVDStaticMeshComponent::AddExistingMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 55 · prototype

```
void UChaosVDStaticMeshComponent::AddExistingMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InMeshDataHandle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120028)

<a id="sym-120054"></a>

## UChaosVDStaticMeshComponent::RemoveMeshInstance

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 56 · prototype

```
void UChaosVDStaticMeshComponent::RemoveMeshInstance(const TSharedRef<FChaosVDInstancedMeshData> & InHandleToRemove,ERemovalMode Mode=ERemovalMode::Deferred)
```

[Разбор связанной реализации](symbols-0121.md#sym-120029)

<a id="sym-120055"></a>

## UChaosVDStaticMeshComponent::SetGeometryBuilder

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 58 · prototype

```
void UChaosVDStaticMeshComponent::SetGeometryBuilder(TWeakPtr<FChaosVDGeometryBuilder> GeometryBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120030)

<a id="sym-120056"></a>

## UChaosVDStaticMeshComponent::GetMaterialType

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 60 · prototype

```
EChaosVDMaterialType UChaosVDStaticMeshComponent::GetMaterialType() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120031)

<a id="sym-120057"></a>

## UChaosVDStaticMeshComponent::GetIsDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 62 · function

```
bool UChaosVDStaticMeshComponent::GetIsDestroyed() const
```

AST · строки 62–65

```
64 Возвращает bIsDestroyed
```

<a id="sym-120058"></a>

## UChaosVDStaticMeshComponent::SetIsDestroyed

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 67 · function

```
void UChaosVDStaticMeshComponent::SetIsDestroyed(bool bNewIsPendingDestroy)
```

Выполняет присваивание bIsDestroyed из bNewIsPendingDestroy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в bIsDestroyed значение bNewIsPendingDestroy
```

<a id="sym-120059"></a>

## UChaosVDStaticMeshComponent::OnAcquired

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 75 · function

```
void UChaosVDStaticMeshComponent::OnAcquired()
```

Выполняет присваивание bIsDestroyed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в bIsDestroyed значение false
```

<a id="sym-120060"></a>

## UChaosVDStaticMeshComponent::OnDisposed

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 80 · prototype

```
void UChaosVDStaticMeshComponent::OnDisposed()
```

[Разбор связанной реализации](symbols-0121.md#sym-120032)

<a id="sym-120061"></a>

## UChaosVDStaticMeshComponent::UpdateGeometryKey

Plugins/ChaosVD/Source/ChaosVD/Private/Components/ChaosVDStaticMeshComponent.h, строка 85 · prototype

```
bool UChaosVDStaticMeshComponent::UpdateGeometryKey(uint32 NewHandleGeometryKey)
```

[Разбор связанной реализации](symbols-0121.md#sym-120033)

<a id="sym-120062"></a>

## FChaosVDDetailsCustomizationUtils::HideAllCategories

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 19 · function

```
void FChaosVDDetailsCustomizationUtils::HideAllCategories(IDetailLayoutBuilder & DetailBuilder,const TSet<FName> & AllowedCategories)
```

AST · строки 19–31

```
22 Объявляет — TArray<FName> CurrentCategoryNames;
23 Вызывает DetailBuilder.GetCategoryNames(CurrentCategoryNames)
24 Перебор — for (const FName& CategoryToHide : CurrentCategoryNames)
26   Если (!AllowedCategories.Contains(CategoryToHide))
28     Вызывает DetailBuilder.HideCategory(CategoryToHide)
```

<a id="sym-120063"></a>

## FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 33 · function

```
void FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties(TConstArrayView<TSharedPtr<IPropertyHandle>> InPropertyHandles)
```

AST · строки 33–50

```
35 Если (InPropertyHandles.Num() == 0)
37   Завершает вызов без значения
40 Перебор — for (const TSharedPtr<IPropertyHandle>& Handle : InPropertyHandles)
42   Объявляет — bool bIsParticleDataStruct;
43   Если (Handle && !HasValidCVDWrapperData(Handle, bIsParticleDataStruct))
47     Вызывает Handle->MarkHiddenByCustomization()
```

<a id="sym-120064"></a>

## FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 52 · function

```
void FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties(TConstArrayView<TSharedRef<IPropertyHandle>> InPropertyHandles,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 52–74

```
54 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : InPropertyHandles)
56   Объявляет — bool bIsParticleDataStruct = false;
57   Если (!HasValidCVDWrapperData(PropertyHandle, bIsParticleDataStruct))
59     Если (bIsParticleDataStruct)
61       Вызывает DetailBuilder.HideProperty(PropertyHandle)
65   Объявляет — uint32 NumChildren = 0;
66   Вызывает PropertyHandle->GetNumChildren(NumChildren)
68   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
70     Объявляет — TSharedRef<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
71     Вызывает HideInvalidCVDDataWrapperProperties({ &ChildHandle,1 }, DetailBuilder)
```

<a id="sym-120065"></a>

## FChaosVDDetailsCustomizationUtils::HasValidCVDWrapperData

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 76 · function

```
bool FChaosVDDetailsCustomizationUtils::HasValidCVDWrapperData(const TSharedPtr<IPropertyHandle> & InPropertyHandle,bool & bOutIsCVDBaseDataStruct)
```

AST · строки 76–99

```
78 Если (FProperty* Property = InPropertyHandle ? InPropertyHandle->GetProperty() : nullptr)
80   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
81   Если (StructProperty && StructProperty->Struct && StructProperty->Struct->IsChildOf(FChaosVDWrapperDataBase::StaticStruct()))
83     Записывает в bOutIsCVDBaseDataStruct значение true
85     Объявляет — void* Data = nullptr;
86     Вызывает InPropertyHandle->GetValueData(Data)
87     Если (Data)
89       Объявляет — const FChaosVDWrapperDataBase* DataViewer = static_cast<const FChaosVDWrapperDataBase*>(Data);
93       Возвращает DataViewer->HasValidData()
98 Возвращает true
```

<a id="sym-120066"></a>

## FChaosVDDetailsCustomizationUtils::BuildDefaultCollisionChannelInfo

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 101 · function

```
TSharedPtr<FChaosVDCollisionChannelsInfoContainer> FChaosVDDetailsCustomizationUtils::BuildDefaultCollisionChannelInfo()
```

AST · строки 101–137

```
103 Объявляет — TSharedPtr<FChaosVDCollisionChannelsInfoContainer> NewCollisionChannelsInfoContainer = MakeShared<FChaosVDCollisionChannelsInfoContainer>();
106 Объявляет — UEnum * Enum = StaticEnum<ECollisionChannel>();
107 Если (!ensure(Enum))
109   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed to generate fallback collision channels entry ", ANSI_TO_TCHAR(__FUNCTION__))
110   Возвращает NewCollisionChannelsInfoContainer
113 Объявляет — const int32 NumEnum = Enum->NumEnums();
114 Объявляет — constexpr int32 ExpectedChannels = FChaosVDDetailsCustomizationUtils::GetMaxCollisionChannelIndex();
115 Вызывает NewCollisionChannelsInfoContainer->CollisionChannelInfos.SetNum(ExpectedChannels)
117 Если (NumEnum < ExpectedChannels)
119   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed to generate fallback collision channels entry ", ANSI_TO_TCHAR(__FUNCTION__))
120   Возвращает NewCollisionChannelsInfoContainer
123 Объявляет — const FString KeyName = TEXT("DisplayName");
124 Объявляет — const FString TraceType = TEXT("TraceQuery");
126 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ExpectedChannels; ++ChannelIndex)
128   Объявляет — FChaosVDCollisionChannelInfo Info;
129   Записывает в Info.DisplayName значение Enum->GetDisplayNameTextByIndex(ChannelIndex).ToString()
130   Записывает в Info.CollisionChannel значение static_cast<ECollisionChannel>(ChannelIndex)
131   Записывает в Info.bIsTraceType значение Enum->GetMetaData(*TraceType, ChannelIndex) == TEXT("1")
133   Записывает в NewCollisionChannelsInfoContainer->CollisionChannelInfos[ChannelIndex] значение Info
136 Возвращает NewCollisionChannelsInfoContainer
```

<a id="sym-120067"></a>

## FChaosVDDetailsCustomizationUtils::CreateCollisionChannelsMatrixRow

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 139 · function

```
void FChaosVDDetailsCustomizationUtils::CreateCollisionChannelsMatrixRow(int32 ChannelIndex,const FChaosVDCollisionChannelStateGetter & InChannelStateGetter,const FText & InChannelName,IDetailGroup & CollisionGroup,const float RowWidthCustomization)
```

AST · строки 139–175

```
142 Объявляет — constexpr bool bEnabledState = false;
144 Операция — CollisionGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .IsEnabled(bEnabledState) .Text(InChannelName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(bEnabledState) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateCollisionResponseMatrixCheckbox(InChannelStateGetter, ChannelIndex, ECollisionResponse::ECR_Ignore, RowWidthCustomization) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateCollisionResponseMatrixCheckbox(InChannelStateGetter, ChannelIndex, ECollisionResponse::ECR_Overlap, RowWidthCustomization) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateCollisionResponseMatrixCheckbox(InChannelStateGetter, ChannelIndex, ECollisionResponse::ECR_Block, RowWidthCustomization) ] ]
```

<a id="sym-120068"></a>

## FChaosVDDetailsCustomizationUtils::BuildCollisionChannelMatrix

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 177 · function

```
void FChaosVDDetailsCustomizationUtils::BuildCollisionChannelMatrix(const FChaosVDCollisionChannelStateGetter & InCollisionChannelStateGetter,TConstArrayView<FChaosVDCollisionChannelInfo> CollisionChannelsInfo,IDetailGroup & ParentCategoryGroup)
```

AST · строки 177–246

```
179 Объявляет — constexpr float RowWidthCustomization = 50;
181 Операция — ParentCategoryGroup.AddWidgetRow() .ValueContent() .MaxDesiredWidth(0) .MinDesiredWidth(0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(RowWidthCustomization) .HAlign(HAlign_Left) .Content() [ SNew(STextBlock) .Text(LOCTEXT("IgnoreCollisionLabel", "Ignore")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Left) .WidthOverride(RowWidthCustomization) .Content() [ SNew(STextBlock) .Text(LOCTEXT("OverlapCollisionLabel", "Overlap")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("BlockCollisionLabel", "Block")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ]
222 Объявляет — constexpr bool bStartExpanded = true;
223 Объявляет — IDetailGroup& TraceResponsesGroup = ParentCategoryGroup.AddGroup(TEXT("CollisionTraceResponses"), LOCTEXT("CollisionTraceResponsesLabel", "Trace Responses"), bStartExpanded);
224 Вызывает TraceResponsesGroup.EnableReset(false)
226 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CollisionChannelsInfo.Num(); ++ChannelIndex)
228   Объявляет — const FChaosVDCollisionChannelInfo& ChannelInfo = CollisionChannelsInfo[ChannelIndex];
229   Если (ChannelInfo.bIsTraceType)
231     Вызывает FChaosVDDetailsCustomizationUtils::CreateCollisionChannelsMatrixRow(ChannelIndex, InCollisionChannelStateGetter, FText::FromString(ChannelInfo.DisplayName), TraceResponsesGroup, RowWidthCustomization)
235 Объявляет — IDetailGroup& CollisionResponsesGroup = ParentCategoryGroup.AddGroup(TEXT("CollisionObjectResponses"), LOCTEXT("CollisionObjectResponses", "Object Responses"), bStartExpanded);
236 Вызывает TraceResponsesGroup.EnableReset(false)
238 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < CollisionChannelsInfo.Num(); ++ChannelIndex)
240   Объявляет — const FChaosVDCollisionChannelInfo& ChannelInfo = CollisionChannelsInfo[ChannelIndex];
241   Если (!ChannelInfo.bIsTraceType)
243     Вызывает FChaosVDDetailsCustomizationUtils::CreateCollisionChannelsMatrixRow(ChannelIndex, InCollisionChannelStateGetter, FText::FromString(ChannelInfo.DisplayName), CollisionResponsesGroup, RowWidthCustomization)
```

<a id="sym-120069"></a>

## FChaosVDDetailsCustomizationUtils::CreateCollisionResponseMatrixCheckbox

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 248 · function

```
TSharedRef<SWidget> FChaosVDDetailsCustomizationUtils::CreateCollisionResponseMatrixCheckbox(const FChaosVDCollisionChannelStateGetter & InStateGetter,int32 ChannelIndex,ECollisionResponse TargetResponse,float Width)
```

AST · строки 248–264

```
250 Возвращает SNew(SBox) .WidthOverride(Width) .Content() [ SNew(SCheckBox) .IsChecked_Lambda([GetterCopy = InStateGetter, ChannelIndex, TargetResponse]() { if (GetterCopy.IsBound()) { return GetterCopy.Execute(ChannelIndex) == TargetResponse ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; }) ]
```

<a id="sym-120070"></a>

## FChaosVDDetailsCustomizationUtils::CreateCollisionResponseMatrixCheckbox::__anonb39980180102

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 256 · function

```
FChaosVDDetailsCustomizationUtils::CreateCollisionResponseMatrixCheckbox::__anonb39980180102()
```

Лямбда AST · строки 256–262

```
255 Захват лямбды — [GetterCopy = InStateGetter, ChannelIndex, TargetResponse]
257 Если (GetterCopy.IsBound())
259   Возвращает GetterCopy.Execute(ChannelIndex) == TargetResponse ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
261 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-120071"></a>

## FChaosVDDetailsCustomizationUtils::ExtractResponseContainer

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 266 · function

```
void FChaosVDDetailsCustomizationUtils::ExtractResponseContainer(const uint64 BlockMask,const uint64 OverlapMask,FCollisionResponseContainer & OutResponses)
```

AST · строки 266–285

```
268 Объявляет — constexpr uint32 ChannelCount = UE_ARRAY_COUNT(FCollisionResponseContainer::EnumArray);
269 Операция — static_assert(ChannelCount == 64);
271 Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < ChannelCount; ++ChannelIndex)
273   Объявляет — const uint64 ChannelBit = ECC_TO_BITFIELD(ChannelIndex);
274   Объявляет — uint8 Response = ECR_Ignore;
275   Если (BlockMask & ChannelBit)
277     Записывает в Response значение ECR_Block
279   Иначе
279     Если (OverlapMask & ChannelBit)
281       Записывает в Response значение ECR_Overlap
283   Записывает в OutResponses.EnumArray[ChannelIndex] значение Response
```

<a id="sym-120072"></a>

## FChaosVDDetailsCustomizationUtils::AddWidgetRowForCheckboxValue

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 287 · function

```
void FChaosVDDetailsCustomizationUtils::AddWidgetRowForCheckboxValue(TAttribute<ECheckBoxState> && State,const FText & InValueName,IDetailGroup & DetailGroup)
```

AST · строки 287–307

```
289 Операция — DetailGroup.AddWidgetRow() .IsEnabled(false) .NameContent() [ SNew(STextBlock) .Text(InValueName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SBox) .WidthOverride(50.0f) .Content() [ SNew(SCheckBox) .IsChecked(State) ] ]
```

<a id="sym-120073"></a>

## FChaosVDDetailsCustomizationUtils::GetDefaultCollisionChannelsUseWarningMessage

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.cpp, строка 309 · function

```
FText FChaosVDDetailsCustomizationUtils::GetDefaultCollisionChannelsUseWarningMessage()
```

Возвращает результат LOCTEXT с аргументами "EngineDefaultsWarningMessageBox", "The following names are the Engine's default channel names. \n Some might be incorrect or missing". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает LOCTEXT("EngineDefaultsWarningMessageBox", "The following names are the Engine's default channel names. \n Some might be incorrect or missing")
```

<a id="sym-120074"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 27 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(ECollisionResponse,FChaosVDCollisionChannelStateGetter,int32)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (ECollisionResponse,FChaosVDCollisionChannelStateGetter,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-120075"></a>

## FChaosVDDetailsPropertyDataHandle::FChaosVDDetailsPropertyDataHandle

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 32 · prototype

```
FChaosVDDetailsPropertyDataHandle::FChaosVDDetailsPropertyDataHandle(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120077)

<a id="sym-120076"></a>

## FChaosVDDetailsPropertyDataHandle::GetDataInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 34 · prototype

```
PropertyType * FChaosVDDetailsPropertyDataHandle::GetDataInstance()
```

[Разбор связанной реализации](symbols-0121.md#sym-120078)

<a id="sym-120077"></a>

## FChaosVDDetailsPropertyDataHandle::FChaosVDDetailsPropertyDataHandle

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 42 · function

```
FChaosVDDetailsPropertyDataHandle::FChaosVDDetailsPropertyDataHandle(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 42–62

```
44 Записывает в PropertyHandle значение InPropertyHandle
46 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
47 Если (!Property)
49   Завершает вызов без значения
52 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
53 Если (StructProperty && StructProperty->Struct && StructProperty->Struct->IsChildOf(PropertyType::StaticStruct()))
55   Объявляет — void* Data = nullptr;
56   Вызывает PropertyHandle->GetValueData(Data)
57   Если (Data)
59     Записывает в DataInstance значение static_cast<PropertyType*>(Data)
```

<a id="sym-120078"></a>

## FChaosVDDetailsPropertyDataHandle::GetDataInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 65 · function

```
PropertyType * FChaosVDDetailsPropertyDataHandle::GetDataInstance()
```

AST · строки 65–73

```
67 Если (!PropertyHandle)
69   Возвращает nullptr
72 Возвращает DataInstance
```

<a id="sym-120079"></a>

## FChaosVDDetailsCustomizationUtils::HideAllCategories

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 84 · prototype

```
void FChaosVDDetailsCustomizationUtils::HideAllCategories(IDetailLayoutBuilder & DetailBuilder,const TSet<FName> & AllowedCategories=TSet<FName> ())
```

[Разбор связанной реализации](symbols-0121.md#sym-120062)

Комментарий исходника

```
Hides all categories of this view, except the ones provided in the Allowed Categories set
@param DetailBuilder Layout builder of the class we are customizing
@param AllowedCategories Set of category names we do not want to hide
```

<a id="sym-120080"></a>

## FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 90 · prototype

```
void FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties(TConstArrayView<TSharedPtr<IPropertyHandle>> InPropertyHandles)
```

[Разбор связанной реализации](symbols-0121.md#sym-120063)

Комментарий исходника

```
Marks any property of the provided handles array as hidden if they are not valid CVD properties (meaning they don't have serialized data loaded from a CVD recording)
@param InPropertyHandles Handles of properties to evaluate and hide if needed
```

<a id="sym-120081"></a>

## FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 97 · prototype

```
void FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties(TConstArrayView<TSharedRef<IPropertyHandle>> InPropertyHandles,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120064)

Комментарий исходника

```
Marks any property of the provided handles array as hidden if they are not valid CVD properties (meaning they don't have serialized data loaded from a CVD recording), using the provided details builder
@param InPropertyHandles Handles of properties to evaluate and hide if needed
@param DetailBuilder Details builder that will hide the property
```

<a id="sym-120082"></a>

## FChaosVDDetailsCustomizationUtils::HasValidCVDWrapperData

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 104 · prototype

```
bool FChaosVDDetailsCustomizationUtils::HasValidCVDWrapperData(const TSharedPtr<IPropertyHandle> & InPropertyHandle,bool & bOutIsCVDBaseDataStruct)
```

[Разбор связанной реализации](symbols-0121.md#sym-120065)

Комментарий исходника

```
Marks any property of the provided handles array as hidden if they are not valid CVD properties (meaning they don't have serialized data loaded from a CVD recording), using the provided details builder
@param InPropertyHandle Property Handle to evaluate if it is valid
@param bOutIsCVDBaseDataStruct Set to true if the property handle provided is from a CVD Wrapper Data Base. All other types will be deemed valid
```

<a id="sym-120083"></a>

## FChaosVDDetailsCustomizationUtils::CreateCollisionChannelsMatrixRow

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 106 · prototype

```
void FChaosVDDetailsCustomizationUtils::CreateCollisionChannelsMatrixRow(int32 ChannelIndex,const FChaosVDCollisionChannelStateGetter & InChannelStateGetter,const FText & InChannelName,IDetailGroup & CollisionGroup,const float RowWidthCustomization)
```

[Разбор связанной реализации](symbols-0121.md#sym-120067)

<a id="sym-120084"></a>

## FChaosVDDetailsCustomizationUtils::BuildDefaultCollisionChannelInfo

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 108 · prototype

```
TSharedPtr<FChaosVDCollisionChannelsInfoContainer> FChaosVDDetailsCustomizationUtils::BuildDefaultCollisionChannelInfo()
```

[Разбор связанной реализации](symbols-0121.md#sym-120066)

<a id="sym-120085"></a>

## FChaosVDDetailsCustomizationUtils::BuildCollisionChannelMatrix

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 110 · prototype

```
void FChaosVDDetailsCustomizationUtils::BuildCollisionChannelMatrix(const FChaosVDCollisionChannelStateGetter & InCollisionChannelStateGetter,TConstArrayView<FChaosVDCollisionChannelInfo> CollisionChannelsInfo,IDetailGroup & ParentCategoryGroup)
```

[Разбор связанной реализации](symbols-0121.md#sym-120068)

<a id="sym-120086"></a>

## FChaosVDDetailsCustomizationUtils::CreateCollisionResponseMatrixCheckbox

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 112 · prototype

```
TSharedRef<SWidget> FChaosVDDetailsCustomizationUtils::CreateCollisionResponseMatrixCheckbox(const FChaosVDCollisionChannelStateGetter & InStateGetter,int32 ChannelIndex,ECollisionResponse TargetResponse,float Width)
```

[Разбор связанной реализации](symbols-0121.md#sym-120069)

<a id="sym-120087"></a>

## FChaosVDDetailsCustomizationUtils::GetMaxCollisionChannelIndex

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 114 · prototype

```
int32 FChaosVDDetailsCustomizationUtils::GetMaxCollisionChannelIndex()
```

[Разбор связанной реализации](symbols-0121.md#sym-120091)

<a id="sym-120088"></a>

## FChaosVDDetailsCustomizationUtils::ExtractResponseContainer

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 116 · prototype

```
UE_INTERNAL void FChaosVDDetailsCustomizationUtils::ExtractResponseContainer(const uint64 BlockMask,const uint64 OverlapMask,FCollisionResponseContainer & OutResponses)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 352](symbols-0121.md#sym-120188)

<a id="sym-120089"></a>

## FChaosVDDetailsCustomizationUtils::AddWidgetRowForCheckboxValue

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 118 · prototype

```
void FChaosVDDetailsCustomizationUtils::AddWidgetRowForCheckboxValue(TAttribute<ECheckBoxState> && State,const FText & InValueName,IDetailGroup & DetailGroup)
```

[Разбор связанной реализации](symbols-0121.md#sym-120072)

<a id="sym-120090"></a>

## FChaosVDDetailsCustomizationUtils::GetDefaultCollisionChannelsUseWarningMessage

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 120 · prototype

```
FText FChaosVDDetailsCustomizationUtils::GetDefaultCollisionChannelsUseWarningMessage()
```

[Разбор связанной реализации](symbols-0121.md#sym-120073)

<a id="sym-120091"></a>

## FChaosVDDetailsCustomizationUtils::GetMaxCollisionChannelIndex

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDDetailsCustomizationUtils.h, строка 123 · function

```
int32 FChaosVDDetailsCustomizationUtils::GetMaxCollisionChannelIndex()
```

AST · строки 123–127

```
126 Возвращает ECollisionChannel::ECC_MAX - 1
```

<a id="sym-120092"></a>

## FChaosVDGeometryComponentCustomization::FChaosVDGeometryComponentCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDGeometryComponentCustomization.cpp, строка 8 · function

```
FChaosVDGeometryComponentCustomization::FChaosVDGeometryComponentCustomization()
```

AST · строки 8–13

```
10 Вызывает AllowedCategories.Add(FName("StaticMesh"))
11 Вызывает AllowedCategories.Add(FName("Materials"))
12 Вызывает AllowedCategories.Add(FName("Geometry Data"))
```

<a id="sym-120093"></a>

## FChaosVDGeometryComponentCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDGeometryComponentCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FChaosVDGeometryComponentCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FChaosVDGeometryComponentCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable( new FChaosVDGeometryComponentCustomization )
```

<a id="sym-120094"></a>

## FChaosVDGeometryComponentCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDGeometryComponentCustomization.cpp, строка 20 · function

```
void FChaosVDGeometryComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Передаёт управление FChaosVDDetailsCustomizationUtils::HideAllCategories с аргументами DetailBuilder, AllowedCategories. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FChaosVDDetailsCustomizationUtils::HideAllCategories(DetailBuilder, AllowedCategories)
```

<a id="sym-120095"></a>

## FChaosVDGeometryComponentCustomization::FChaosVDGeometryComponentCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDGeometryComponentCustomization.h, строка 12 · prototype

```
FChaosVDGeometryComponentCustomization::FChaosVDGeometryComponentCustomization()
```

[Разбор связанной реализации](symbols-0121.md#sym-120092)

<a id="sym-120096"></a>

## FChaosVDGeometryComponentCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDGeometryComponentCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FChaosVDGeometryComponentCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0121.md#sym-120093)

<a id="sym-120097"></a>

## FChaosVDGeometryComponentCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDGeometryComponentCustomization.h, строка 16 · prototype

```
void FChaosVDGeometryComponentCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120094)

<a id="sym-120098"></a>

## FChaosVDParticleDataWrapperCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleDataWrapperCustomization.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FChaosVDParticleDataWrapperCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShareable(new FChaosVDParticleDataWrapperCustomization())
```

<a id="sym-120099"></a>

## FChaosVDParticleDataWrapperCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleDataWrapperCustomization.cpp, строка 19 · function

```
void FChaosVDParticleDataWrapperCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–26

```
21 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-120100"></a>

## FChaosVDParticleDataWrapperCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleDataWrapperCustomization.cpp, строка 28 · function

```
void FChaosVDParticleDataWrapperCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–57

```
30 Объявляет — uint32 NumChildren;
31 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
33 Если (NumChildren == 0)
35   Завершает вызов без значения
38 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
40   Объявляет — TSharedPtr<IPropertyHandle> Handle = StructPropertyHandle->GetChildHandle(ChildIndex);
42   Если (!Handle)
44     Переходит к следующей итерации — continue;
47   Объявляет — bool bIsParticleDataStruct = false;
48   Если (FChaosVDDetailsCustomizationUtils::HasValidCVDWrapperData(Handle, bIsParticleDataStruct))
50     Вызывает StructBuilder.AddProperty(Handle.ToSharedRef())
52   Иначе
52     Если (!bIsParticleDataStruct)
54       Вызывает StructBuilder.AddProperty(Handle.ToSharedRef())
```

<a id="sym-120101"></a>

## FChaosVDParticleDataWrapperCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleDataWrapperCustomization.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FChaosVDParticleDataWrapperCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0121.md#sym-120098)

<a id="sym-120102"></a>

## FChaosVDParticleDataWrapperCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleDataWrapperCustomization.h, строка 19 · prototype

```
void FChaosVDParticleDataWrapperCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120099)

<a id="sym-120103"></a>

## FChaosVDParticleDataWrapperCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleDataWrapperCustomization.h, строка 20 · prototype

```
void FChaosVDParticleDataWrapperCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120100)

<a id="sym-120104"></a>

## FChaosVDParticleMetadataCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FChaosVDParticleMetadataCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FChaosVDParticleMetadataCustomization())
```

<a id="sym-120105"></a>

## FChaosVDParticleMetadataCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.cpp, строка 23 · function

```
void FChaosVDParticleMetadataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 23–31

```
26 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-120106"></a>

## FChaosVDParticleMetadataCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.cpp, строка 33 · function

```
void FChaosVDParticleMetadataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 33–69

```
37 Объявляет — FChaosVDDetailsPropertyDataHandle<FChaosVDParticleMetadata> ParticleMetadataHandle(StructPropertyHandle);
38 Объявляет — FChaosVDParticleMetadata* ParticleMetadataInstance = ParticleMetadataHandle.GetDataInstance();
40 Если (!ParticleMetadataInstance)
42   Завершает вызов без значения
45 Объявляет — uint32 NumChildren;
46 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
48 Если (NumChildren == 0)
50   Завершает вызов без значения
53 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
55   Объявляет — TSharedPtr<IPropertyHandle> Handle = StructPropertyHandle->GetChildHandle(ChildIndex);
57   Если (!Handle)
59     Переходит к следующей итерации — continue;
62   Вызывает StructBuilder.AddProperty(Handle.ToSharedRef())
65 Операция — StructBuilder.AddCustomRow(FText::GetEmpty()).WholeRowContent() [ GenerateBrowseParticleOwnerButton(ParticleMetadataInstance->OwnerAssetPath) ]
```

<a id="sym-120107"></a>

## FChaosVDParticleMetadataCustomization::GenerateBrowseParticleOwnerButton

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.cpp, строка 71 · function

```
TSharedRef<SWidget> FChaosVDParticleMetadataCustomization::GenerateBrowseParticleOwnerButton(FTopLevelAssetPath AssetPath)
```

AST · строки 71–100

```
73 Объявляет — TSharedRef<SWidget> BrowseButton = SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(12.0f, 7.0f, 12.0f, 7.0f) .FillWidth(1.0f) [ SNew(SButton) .ToolTip(SNew(SToolTip).Text(LOCTEXT("BrowseParticleOwnerDesc", "Click here to open attempt to find the asset owning this particle in the content browser. This only works if CVD is open in the editor of the project where the recording comes from."))) .ContentPadding(FMargin(0, 5.f, 0, 4.f)) .OnClicked_Raw(this, &FChaosVDParticleMetadataCustomization::BrowseParticleOwner, AssetPath) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(3, 0, 0, 0)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallButtonText") .Text(LOCTEXT("BrowseParticleOwnerText","Attempt To Find in Content Browser")) ] ] ];
99 Возвращает BrowseButton
```

<a id="sym-120108"></a>

## FChaosVDParticleMetadataCustomization::BrowseParticleOwner

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.cpp, строка 102 · function

```
FReply FChaosVDParticleMetadataCustomization::BrowseParticleOwner(FTopLevelAssetPath AssetPath)
```

AST · строки 102–117

```
104 Если (GEditor)
106   Если (UObject* OwnerObject = FindObject<UObject>(AssetPath))
108     Вызывает GEditor->SyncBrowserToObject(OwnerObject)
110   Иначе
112     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("FailedToFindOwnerMessage", " Failed to find the asset from which this particle was created"), LOCTEXT("FailedToFindOwnerTitle", "CVD Asset Finder"))
116 Возвращает FReply::Handled()
```

<a id="sym-120109"></a>

## FChaosVDParticleMetadataCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FChaosVDParticleMetadataCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0121.md#sym-120104)

<a id="sym-120110"></a>

## FChaosVDParticleMetadataCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.h, строка 18 · prototype

```
void FChaosVDParticleMetadataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120105)

<a id="sym-120111"></a>

## FChaosVDParticleMetadataCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.h, строка 19 · prototype

```
void FChaosVDParticleMetadataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120106)

<a id="sym-120112"></a>

## FChaosVDParticleMetadataCustomization::GenerateBrowseParticleOwnerButton

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.h, строка 22 · prototype

```
TSharedRef<SWidget> FChaosVDParticleMetadataCustomization::GenerateBrowseParticleOwnerButton(FTopLevelAssetPath AssetPath)
```

[Разбор связанной реализации](symbols-0121.md#sym-120107)

<a id="sym-120113"></a>

## FChaosVDParticleMetadataCustomization::BrowseParticleOwner

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDParticleMetadataCustomization.h, строка 23 · prototype

```
FReply FChaosVDParticleMetadataCustomization::BrowseParticleOwner(FTopLevelAssetPath AssetPath)
```

[Разбор связанной реализации](symbols-0121.md#sym-120108)

<a id="sym-120114"></a>

## Chaos::VD::Utils::Private::GetParticleSceneFromCVDToolkitHost

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 29 · function

```
TSharedPtr<FChaosVDSceneParticle> Chaos::VD::Utils::Private::GetParticleSceneFromCVDToolkitHost(const TWeakPtr<SChaosVDMainTab> & InCVDToolkitHost,int32 SolverID,int32 ParticleID)
```

AST · строки 29–34

```
31 Объявляет — TSharedPtr<SChaosVDMainTab> CVDToolkitHost = InCVDToolkitHost.Pin();
32 Объявляет — TSharedPtr<FChaosVDScene> CVDScene = CVDToolkitHost ? CVDToolkitHost->GetScene() : nullptr;
33 Возвращает CVDScene ? CVDScene->GetParticleInstance(SolverID, ParticleID) : nullptr
```

<a id="sym-120115"></a>

## Chaos::VD::Utils::Private::PopulateWidgetRowWithParticleName

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 36 · function

```
FDetailWidgetRow & Chaos::VD::Utils::Private::PopulateWidgetRowWithParticleName(FDetailWidgetRow & InOutWidgetRow,const FText & InParticleName)
```

Границы Ctags · строки 36–63

```
38 Операция — InOutWidgetRow.NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("OwningParticleName", "Owning Particle")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(InParticleName) .ToolTipText(InParticleName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
62 Возвращает InOutWidgetRow
```

<a id="sym-120116"></a>

## FChaosVDQueryDataWrappersCustomizationDetails::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 66 · function

```
TSharedRef<IPropertyTypeCustomization> FChaosVDQueryDataWrappersCustomizationDetails::MakeInstance()
```

AST · строки 66–69

```
68 Возвращает MakeShareable(new FChaosVDQueryDataWrappersCustomizationDetails())
```

<a id="sym-120117"></a>

## FChaosVDQueryDataWrappersCustomizationDetails::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 71 · function

```
void FChaosVDQueryDataWrappersCustomizationDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 71–91

```
73 Объявляет — uint32 NumChildren;
74 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
76 Если (NumChildren == 0)
78   Завершает вызов без значения
81 Объявляет — TArray<TSharedPtr<IPropertyHandle>> Handles;
82 Вызывает Handles.Reserve(NumChildren)
84 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
86   Объявляет — TSharedRef<IPropertyHandle> Handle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
87   Вызывает Handles.Add(Handle)
90 Вызывает FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties(Handles)
```

<a id="sym-120118"></a>

## FChaosVDQueryVisitDataCustomization::FChaosVDQueryVisitDataCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 93 · function

```
FChaosVDQueryVisitDataCustomization::FChaosVDQueryVisitDataCustomization(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

AST · строки 93–95

```
93 Инициализирует — : MainTabWeakPtr(InMainTab)
94 Пустое тело функции.
```

<a id="sym-120119"></a>

## FChaosVDQueryVisitDataCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 97 · function

```
TSharedRef<IDetailCustomization> FChaosVDQueryVisitDataCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

AST · строки 97–100

```
99 Возвращает MakeShareable( new FChaosVDQueryVisitDataCustomization(MainTab) )
```

<a id="sym-120120"></a>

## FChaosVDQueryVisitDataCustomization::ReplaceParticleIndexWithParticleName

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 103 · function

```
void FChaosVDQueryVisitDataCustomization::ReplaceParticleIndexWithParticleName(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 103–142

```
105 Объявляет — TArray<TSharedPtr<FStructOnScope>> StructsCustomized;
106 Вызывает DetailBuilder.GetStructsBeingCustomized(StructsCustomized)
108 Если (StructsCustomized.IsEmpty())
110   Завершает вызов без значения
113 Если (!ensure(StructsCustomized.Num() == 1))
115   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%s] Multiple struct selection is not supported yet. The first one will be customized", __func__)
116   Завершает вызов без значения
119 Объявляет — const TSharedPtr<FStructOnScope>& StructScope = StructsCustomized[0];
121 Если (!StructScope || StructScope->GetStruct() != FChaosVDQueryVisitStep::StaticStruct())
123   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%s] attempted to customize an invalid struct ", __func__)
126 Объявляет — const FChaosVDQueryVisitStep* SQVisitData = reinterpret_cast<const FChaosVDQueryVisitStep*>(StructScope->GetStructMemory());
128 Объявляет — using namespace Chaos::VD::Utils::Private;
129 Объявляет — TSharedPtr<FChaosVDSceneParticle> SceneParticle = GetParticleSceneFromCVDToolkitHost(MainTabWeakPtr, SQVisitData->SolverID_Editor, SQVisitData->ParticleIndex);
130 Если (!SceneParticle)
132   Завершает вызов без значения
135 Объявляет — TSharedRef<IPropertyHandle> ParticleIndexPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FChaosVDQueryVisitStep, ParticleIndex));
137 Если (IDetailPropertyRow* ParticleIndexPropertyRow = DetailBuilder.EditDefaultProperty(ParticleIndexPropertyHandle))
139   Объявляет — const FText ParticleNameAsText = FText::FromString(SceneParticle->GetDisplayName());
140   Вызывает PopulateWidgetRowWithParticleName(ParticleIndexPropertyRow->CustomWidget(), ParticleNameAsText)
```

<a id="sym-120121"></a>

## FChaosVDQueryVisitDataCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 144 · function

```
void FChaosVDQueryVisitDataCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 144–158

```
147 Вызывает ReplaceParticleIndexWithParticleName(DetailBuilder)
149 Объявляет — TArray<TSharedRef<IPropertyHandle>> PotentialPropertiesToHide;
151 Объявляет — constexpr int32 PropertiesToEvaluateNum = 2;
152 Вызывает PotentialPropertiesToHide.Reset(PropertiesToEvaluateNum)
154 Вызывает PotentialPropertiesToHide.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FChaosVDQueryVisitStep, QueryFastData)))
155 Вызывает PotentialPropertiesToHide.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FChaosVDQueryVisitStep, HitData)))
157 Вызывает FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties(PotentialPropertiesToHide, DetailBuilder)
```

<a id="sym-120122"></a>

## FChaosVDQueryVisitDataPropertyCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 160 · function

```
TSharedRef<IPropertyTypeCustomization> FChaosVDQueryVisitDataPropertyCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

AST · строки 160–163

```
162 Возвращает MakeShareable( new FChaosVDQueryVisitDataPropertyCustomization(MainTab) )
```

<a id="sym-120123"></a>

## FChaosVDQueryVisitDataPropertyCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 165 · function

```
void FChaosVDQueryVisitDataPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 165–177

```
168 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
173 Операция — HeaderRow.ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-120124"></a>

## FChaosVDQueryVisitDataPropertyCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 179 · function

```
void FChaosVDQueryVisitDataPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 179–220

```
182 Объявляет — FChaosVDDetailsPropertyDataHandle<FChaosVDQueryVisitStep> StructPropertyDataHandle(StructPropertyHandle);
184 Объявляет — FChaosVDQueryVisitStep* SQVisitDataBeingCustomized = StructPropertyDataHandle.GetDataInstance();
185 Если (!SQVisitDataBeingCustomized)
187   Завершает вызов без значения
190 Объявляет — using namespace Chaos::VD::Utils::Private;
191 Объявляет — TSharedPtr<FChaosVDSceneParticle> SceneParticle = GetParticleSceneFromCVDToolkitHost(MainTabWeakPtr, SQVisitDataBeingCustomized->SolverID_Editor, SQVisitDataBeingCustomized->ParticleIndex);
192 Если (!SceneParticle)
194   Завершает вызов без значения
197 Объявляет — uint32 NumChild = 0;
198 Вызывает StructPropertyHandle->GetNumChildren(NumChild)
200 Цикл — for (uint32 PropIndex = 0; PropIndex < NumChild; PropIndex++)
202   Объявляет — TSharedPtr<IPropertyHandle> InnerPropHandle = StructPropertyHandle->GetChildHandle(PropIndex);
204   Если (!InnerPropHandle)
206     Переходит к следующей итерации — continue;
209   Если (InnerPropHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FChaosVDQueryVisitStep, ParticleIndex))
211     Объявляет — const FText ParticleNameAsText = FText::FromString(SceneParticle->GetDisplayName());
212     Объявляет — const FText SearchText = FText::AsCultureInvariant(TEXT("Owning Particle"));
213     Вызывает PopulateWidgetRowWithParticleName(StructBuilder.AddCustomRow(SearchText), ParticleNameAsText)
215   Иначе
217     Вызывает StructBuilder.AddProperty(InnerPropHandle.ToSharedRef())
```

<a id="sym-120125"></a>

## FChaosVDQueryDataWrapperCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 222 · function

```
TSharedRef<IDetailCustomization> FChaosVDQueryDataWrapperCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FChaosVDQueryDataWrapperCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает MakeShareable( new FChaosVDQueryDataWrapperCustomization )
```

<a id="sym-120126"></a>

## FChaosVDQueryDataWrapperCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 227 · function

```
void FChaosVDQueryDataWrapperCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 227–239

```
229 Объявляет — TArray<TSharedRef<IPropertyHandle>> PotentialPropertiesToHide;
231 Объявляет — constexpr int32 PropertiesToEvaluateNum = 3;
232 Вызывает PotentialPropertiesToHide.Reset(PropertiesToEvaluateNum)
234 Вызывает PotentialPropertiesToHide.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FChaosVDQueryDataWrapper, CollisionQueryParams)))
235 Вызывает PotentialPropertiesToHide.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FChaosVDQueryDataWrapper, CollisionResponseParams)))
236 Вызывает PotentialPropertiesToHide.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FChaosVDQueryDataWrapper, CollisionObjectQueryParams)))
238 Вызывает FChaosVDDetailsCustomizationUtils::HideInvalidCVDDataWrapperProperties(PotentialPropertiesToHide, DetailBuilder)
```

<a id="sym-120127"></a>

## FChaosVDCollisionChannelsCustomizationBase::FChaosVDCollisionChannelsCustomizationBase

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 241 · function

```
FChaosVDCollisionChannelsCustomizationBase::FChaosVDCollisionChannelsCustomizationBase(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

AST · строки 241–246

```
243 Записывает в MainTabWeakPtr значение InMainTab
245 Вызывает UpdateCollisionChannelsInfoCache({})
```

<a id="sym-120128"></a>

## FChaosVDCollisionChannelsCustomizationBase::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 248 · function

```
void FChaosVDCollisionChannelsCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 248–261

```
250 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = MainTabWeakPtr.Pin();
251 Объявляет — TSharedPtr<FChaosVDScene> Scene = MainTabPtr ? MainTabPtr->GetChaosVDEngineInstance()->GetCurrentScene() : nullptr;
253 Если (TSharedPtr<FChaosVDRecording> CVDRecording = Scene ? Scene->GetLoadedRecording() : nullptr)
255   Вызывает UpdateCollisionChannelsInfoCache(CVDRecording->GetCollisionChannelsInfoContainer())
257 Иначе
259   Вызывает UpdateCollisionChannelsInfoCache(nullptr)
```

<a id="sym-120129"></a>

## FChaosVDCollisionChannelsCustomizationBase::UpdateCollisionChannelsInfoCache

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 263 · function

```
void FChaosVDCollisionChannelsCustomizationBase::UpdateCollisionChannelsInfoCache(TSharedPtr<FChaosVDCollisionChannelsInfoContainer> NewCollisionChannelsInfo)
```

AST · строки 263–276

```
265 Если (NewCollisionChannelsInfo)
267   Записывает в CachedCollisionChannelInfos значение NewCollisionChannelsInfo
268   Записывает в bChannelInfoBuiltFromDefaults значение false
270 Иначе
273   Записывает в CachedCollisionChannelInfos значение FChaosVDDetailsCustomizationUtils::BuildDefaultCollisionChannelInfo()
274   Записывает в bChannelInfoBuiltFromDefaults значение true
```

<a id="sym-120130"></a>

## FChaosVDCollisionResponseParamsCustomization::GetCurrentCollisionResponseForChannel

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 278 · function

```
ECollisionResponse FChaosVDCollisionResponseParamsCustomization::GetCurrentCollisionResponseForChannel(int32 ChannelIndex) const
```

AST · строки 278–296

```
280 Объявляет — constexpr int32 MaxChannels = FChaosVDDetailsCustomizationUtils::GetMaxCollisionChannelIndex();
282 Если (ChannelIndex >= MaxChannels)
284   Возвращает ECollisionResponse::ECR_MAX
287 Если (FChaosVDCollisionResponseParams* Data = CurrentPropertyDataHandle ? CurrentPropertyDataHandle->GetDataInstance() : nullptr)
289   Если (ensure(ChannelIndex < Data->FlagsPerChannel.Num()))
291     Возвращает static_cast<ECollisionResponse>(Data->FlagsPerChannel[ChannelIndex])
295 Возвращает ECollisionResponse::ECR_MAX
```

<a id="sym-120131"></a>

## FChaosVDCollisionResponseParamsCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 298 · function

```
TSharedRef<IPropertyTypeCustomization> FChaosVDCollisionResponseParamsCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

AST · строки 298–301

```
300 Возвращает MakeShared<FChaosVDCollisionResponseParamsCustomization>(MainTab)
```

<a id="sym-120132"></a>

## FChaosVDCollisionResponseParamsCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 303 · function

```
void FChaosVDCollisionResponseParamsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 303–352

```
305 Вызывает FChaosVDCollisionChannelsCustomizationBase::CustomizeChildren(StructPropertyHandle, StructBuilder, StructCustomizationUtils)
307 Если (!CachedCollisionChannelInfos)
309   Завершает вызов без значения
312 Записывает в CurrentPropertyDataHandle значение MakeShared<FChaosVDDetailsPropertyDataHandle<FChaosVDCollisionResponseParams>>(StructPropertyHandle)
313 Объявляет — FChaosVDCollisionResponseParams* CollisionResponseParams = CurrentPropertyDataHandle->GetDataInstance();
315 Если (!CollisionResponseParams)
317   Записывает в CurrentPropertyDataHandle значение nullptr
318   Завершает вызов без значения
321 Объявляет — IDetailGroup& CollisionGroup = StructBuilder.AddGroup(TEXT("CollisionResponseParams"), LOCTEXT("CollisionResponseQueryParamsLabel", "Collision Response Query Params"));
322 Вызывает CollisionGroup.EnableReset(false)
324 Операция — CollisionGroup.HeaderRow() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("CollisionResponsesLabel", "Collision Response Query params")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
337 Если (bChannelInfoBuiltFromDefaults)
339   Операция — CollisionGroup.AddWidgetRow() .WholeRowContent() [ SNew(SChaosVDWarningMessageBox).WarningText(FChaosVDDetailsCustomizationUtils::GetDefaultCollisionChannelsUseWarningMessage()) ]
346 Объявляет — FChaosVDCollisionChannelStateGetter CollisionChannelStateGetter;
347 Вызывает CollisionChannelStateGetter.BindSP(this, &FChaosVDCollisionResponseParamsCustomization::GetCurrentCollisionResponseForChannel)
349 Вызывает FChaosVDDetailsCustomizationUtils::BuildCollisionChannelMatrix(CollisionChannelStateGetter, CachedCollisionChannelInfos->CollisionChannelInfos, CollisionGroup)
```

<a id="sym-120133"></a>

## FChaosVDCollisionObjectParamsCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 354 · function

```
TSharedRef<IPropertyTypeCustomization> FChaosVDCollisionObjectParamsCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

AST · строки 354–357

```
356 Возвращает MakeShared<FChaosVDCollisionObjectParamsCustomization>(MainTab)
```

<a id="sym-120134"></a>

## FChaosVDCollisionObjectParamsCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 359 · function

```
void FChaosVDCollisionObjectParamsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 359–411

```
361 Вызывает FChaosVDCollisionChannelsCustomizationBase::CustomizeChildren(StructPropertyHandle, StructBuilder, StructCustomizationUtils)
363 Если (!CachedCollisionChannelInfos)
365   Завершает вызов без значения
368 Записывает в CurrentPropertyDataHandle значение MakeShared<FChaosVDDetailsPropertyDataHandle<FChaosVDCollisionObjectQueryParams>>(StructPropertyHandle)
369 Объявляет — FChaosVDCollisionObjectQueryParams* CollisionResponseParams = CurrentPropertyDataHandle->GetDataInstance();
371 Если (!CollisionResponseParams)
373   Записывает в CurrentPropertyDataHandle значение nullptr
374   Завершает вызов без значения
377 Объявляет — IDetailGroup& CollisionGroup = StructBuilder.AddGroup(TEXT("CollisionObjectResponseParams"), LOCTEXT("CollisionObjectResponseQueryParamsLabel", "Collision Response Query Params") );
378 Вызывает CollisionGroup.EnableReset(false)
380 Цикл — for (int32 ChannelIndex = 0 ; ChannelIndex < CachedCollisionChannelInfos->CollisionChannelInfos.Num(); ChannelIndex++)
382   Объявляет — FChaosVDCollisionChannelInfo& ChannelInfo = CachedCollisionChannelInfos->CollisionChannelInfos[ChannelIndex];
384   Если (ChannelInfo.bIsTraceType)
386     Переходит к следующей итерации — continue;
390   Объявляет — constexpr bool bIsEditable = false;
392   Операция — CollisionGroup.AddWidgetRow() .NameContent() [ SNew(STextBlock) .Text(FText::FromString(ChannelInfo.DisplayName)) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SBox) .IsEnabled(bIsEditable) .WidthOverride(50.0f) .Content() [ SNew(SCheckBox) .IsChecked_Raw(this, &FChaosVDCollisionObjectParamsCustomization::GetCurrentObjectFlag, ChannelIndex) ] ]
```

<a id="sym-120135"></a>

## FChaosVDCollisionObjectParamsCustomization::GetCurrentObjectFlag

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.cpp, строка 413 · function

```
ECheckBoxState FChaosVDCollisionObjectParamsCustomization::GetCurrentObjectFlag(int32 ChannelIndex) const
```

AST · строки 413–422

```
415 Объявляет — FChaosVDCollisionObjectQueryParams* CollisionObjectResponseParams = CurrentPropertyDataHandle ? CurrentPropertyDataHandle->GetDataInstance() : nullptr;
416 Если (!CollisionObjectResponseParams)
418   Возвращает ECheckBoxState::Undetermined
421 Возвращает (CollisionObjectResponseParams->ObjectTypesToQuery64 & ECC_TO_BITFIELD(ChannelIndex)) != 0 ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-120136"></a>

## FChaosVDQueryDataWrappersCustomizationDetails::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 17 · prototype

```
TSharedRef<IPropertyTypeCustomization> FChaosVDQueryDataWrappersCustomizationDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0121.md#sym-120116)

<a id="sym-120137"></a>

## FChaosVDQueryDataWrappersCustomizationDetails::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 19 · function

```
void FChaosVDQueryDataWrappersCustomizationDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-120138"></a>

## FChaosVDQueryDataWrappersCustomizationDetails::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 20 · prototype

```
void FChaosVDQueryDataWrappersCustomizationDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120117)

<a id="sym-120139"></a>

## FChaosVDQueryVisitDataCustomization::FChaosVDQueryVisitDataCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 27 · prototype

```
FChaosVDQueryVisitDataCustomization::FChaosVDQueryVisitDataCustomization(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

[Разбор связанной реализации](symbols-0121.md#sym-120118)

<a id="sym-120140"></a>

## FChaosVDQueryVisitDataCustomization::~FChaosVDQueryVisitDataCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 29 · prototype

```
FChaosVDQueryVisitDataCustomization::~FChaosVDQueryVisitDataCustomization()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-120141"></a>

## FChaosVDQueryVisitDataCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 31 · prototype

```
TSharedRef<IDetailCustomization> FChaosVDQueryVisitDataCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

[Разбор связанной реализации](symbols-0121.md#sym-120119)

<a id="sym-120142"></a>

## FChaosVDQueryVisitDataCustomization::ReplaceParticleIndexWithParticleName

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 32 · prototype

```
void FChaosVDQueryVisitDataCustomization::ReplaceParticleIndexWithParticleName(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120120)

<a id="sym-120143"></a>

## FChaosVDQueryVisitDataCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 34 · prototype

```
void FChaosVDQueryVisitDataCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120121)

<a id="sym-120144"></a>

## FChaosVDQueryVisitDataPropertyCustomization::FChaosVDQueryVisitDataPropertyCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 44 · function

```
FChaosVDQueryVisitDataPropertyCustomization::FChaosVDQueryVisitDataPropertyCustomization(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

AST · строки 44–46

```
44 Инициализирует — : MainTabWeakPtr(InMainTab)
45 Пустое тело функции.
```

<a id="sym-120145"></a>

## FChaosVDQueryVisitDataPropertyCustomization::~FChaosVDQueryVisitDataPropertyCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 48 · prototype

```
FChaosVDQueryVisitDataPropertyCustomization::~FChaosVDQueryVisitDataPropertyCustomization()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-120146"></a>

## FChaosVDQueryVisitDataPropertyCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 50 · prototype

```
TSharedRef<IPropertyTypeCustomization> FChaosVDQueryVisitDataPropertyCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

[Разбор связанной реализации](symbols-0121.md#sym-120122)

<a id="sym-120147"></a>

## FChaosVDQueryVisitDataPropertyCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 52 · prototype

```
void FChaosVDQueryVisitDataPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120123)

<a id="sym-120148"></a>

## FChaosVDQueryVisitDataPropertyCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 53 · prototype

```
void FChaosVDQueryVisitDataPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120124)

<a id="sym-120149"></a>

## FChaosVDQueryDataWrapperCustomization::FChaosVDQueryDataWrapperCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 63 · function

```
FChaosVDQueryDataWrapperCustomization::FChaosVDQueryDataWrapperCustomization()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-120150"></a>

## FChaosVDQueryDataWrapperCustomization::~FChaosVDQueryDataWrapperCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 64 · prototype

```
FChaosVDQueryDataWrapperCustomization::~FChaosVDQueryDataWrapperCustomization()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-120151"></a>

## FChaosVDQueryDataWrapperCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 66 · prototype

```
TSharedRef<IDetailCustomization> FChaosVDQueryDataWrapperCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0121.md#sym-120125)

<a id="sym-120152"></a>

## FChaosVDQueryDataWrapperCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 68 · prototype

```
void FChaosVDQueryDataWrapperCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120126)

<a id="sym-120153"></a>

## FChaosVDCollisionChannelsCustomizationBase::FChaosVDCollisionChannelsCustomizationBase

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 76 · prototype

```
FChaosVDCollisionChannelsCustomizationBase::FChaosVDCollisionChannelsCustomizationBase(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

[Разбор связанной реализации](symbols-0121.md#sym-120127)

<a id="sym-120154"></a>

## FChaosVDCollisionChannelsCustomizationBase::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 78 · function

```
void FChaosVDCollisionChannelsCustomizationBase::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-120155"></a>

## FChaosVDCollisionChannelsCustomizationBase::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 79 · prototype

```
void FChaosVDCollisionChannelsCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120128)

<a id="sym-120156"></a>

## FChaosVDCollisionChannelsCustomizationBase::UpdateCollisionChannelsInfoCache

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 82 · prototype

```
void FChaosVDCollisionChannelsCustomizationBase::UpdateCollisionChannelsInfoCache(TSharedPtr<FChaosVDCollisionChannelsInfoContainer> NewCollisionChannelsInfo)
```

[Разбор связанной реализации](symbols-0121.md#sym-120129)

<a id="sym-120157"></a>

## FChaosVDCollisionResponseParamsCustomization::FChaosVDCollisionResponseParamsCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 94 · function

```
FChaosVDCollisionResponseParamsCustomization::FChaosVDCollisionResponseParamsCustomization(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

AST · строки 94–96

```
94 Инициализирует — : FChaosVDCollisionChannelsCustomizationBase(InMainTab)
95 Пустое тело функции.
```

<a id="sym-120158"></a>

## FChaosVDCollisionResponseParamsCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 98 · prototype

```
TSharedRef<IPropertyTypeCustomization> FChaosVDCollisionResponseParamsCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

[Разбор связанной реализации](symbols-0121.md#sym-120131)

<a id="sym-120159"></a>

## FChaosVDCollisionResponseParamsCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 100 · function

```
void FChaosVDCollisionResponseParamsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-120160"></a>

## FChaosVDCollisionResponseParamsCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 101 · prototype

```
void FChaosVDCollisionResponseParamsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120132)

<a id="sym-120161"></a>

## FChaosVDCollisionResponseParamsCustomization::GetCurrentCollisionResponseForChannel

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 105 · prototype

```
ECollisionResponse FChaosVDCollisionResponseParamsCustomization::GetCurrentCollisionResponseForChannel(int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120130)

<a id="sym-120162"></a>

## FChaosVDCollisionObjectParamsCustomization::FChaosVDCollisionObjectParamsCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 114 · function

```
FChaosVDCollisionObjectParamsCustomization::FChaosVDCollisionObjectParamsCustomization(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

AST · строки 114–116

```
114 Инициализирует — : FChaosVDCollisionChannelsCustomizationBase(InMainTab)
115 Пустое тело функции.
```

<a id="sym-120163"></a>

## FChaosVDCollisionObjectParamsCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 118 · prototype

```
TSharedRef<IPropertyTypeCustomization> FChaosVDCollisionObjectParamsCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

[Разбор связанной реализации](symbols-0121.md#sym-120133)

<a id="sym-120164"></a>

## FChaosVDCollisionObjectParamsCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 120 · function

```
void FChaosVDCollisionObjectParamsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-120165"></a>

## FChaosVDCollisionObjectParamsCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 121 · prototype

```
void FChaosVDCollisionObjectParamsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120134)

<a id="sym-120166"></a>

## FChaosVDCollisionObjectParamsCustomization::GetCurrentObjectFlag

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDQueryDataWrappersCustomizationDetails.h, строка 125 · prototype

```
ECheckBoxState FChaosVDCollisionObjectParamsCustomization::GetCurrentObjectFlag(int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120135)

<a id="sym-120167"></a>

## FChaosVDSelectionMultipleViewCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDSelectionMultipleViewCustomization.cpp, строка 12 · function

```
TSharedRef<IDetailCustomization> FChaosVDSelectionMultipleViewCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FChaosVDSelectionMultipleViewCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable( new FChaosVDSelectionMultipleViewCustomization )
```

<a id="sym-120168"></a>

## FChaosVDSelectionMultipleViewCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDSelectionMultipleViewCustomization.cpp, строка 17 · function

```
void FChaosVDSelectionMultipleViewCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 17–58

```
19 Объявляет — TArray<TSharedPtr<FStructOnScope>> StructsBeingCustomized;
20 Вызывает DetailBuilder.GetStructsBeingCustomized(StructsBeingCustomized)
22 Если (!ensure(StructsBeingCustomized.Num() == 1))
24   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] [%d] objects were selectioned but this customization panel only support single object selection.", ANSI_TO_TCHAR(__FUNCTION__), StructsBeingCustomized.Num())
27 Если (StructsBeingCustomized.IsEmpty())
29   Завершает вызов без значения
31 Объявляет — TSharedPtr<FStructOnScope> SelectionViewStructOnScope = StructsBeingCustomized.IsEmpty() ? nullptr : StructsBeingCustomized[0];
33 Если (!SelectionViewStructOnScope)
35   Завершает вызов без значения
38 Объявляет — FChaosVDSelectionMultipleView* StructView = reinterpret_cast<FChaosVDSelectionMultipleView*>(SelectionViewStructOnScope->GetStructMemory());
40 Объявляет — static const FName DefaultCategoryName("Recorded Data");
42 Перебор — for (const FChaosVDSelectionMultipleView::FDataEntry& Entry : StructView->DataInstances)
44   Если (!Entry.StructOnScope || !Entry.StructOnScope->IsValid())
46     Переходит к следующей итерации — continue;
49   Объявляет — const FName CategoryName = Entry.GroupName.IsNone() ? DefaultCategoryName : Entry.GroupName;
50   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(CategoryName);
52   Если (IDetailPropertyRow* CreatedRow = CategoryBuilder.AddExternalStructure(Entry.StructOnScope))
54     Вызывает CreatedRow->DisplayName(Entry.StructOnScope->GetStructPtr()->GetDisplayNameText())
55     Вызывает CreatedRow->ShouldAutoExpand(true)
```

<a id="sym-120169"></a>

## FChaosVDSelectionMultipleViewCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDSelectionMultipleViewCustomization.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FChaosVDSelectionMultipleViewCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0121.md#sym-120167)

<a id="sym-120170"></a>

## FChaosVDSelectionMultipleViewCustomization::CustomizeDetails

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDSelectionMultipleViewCustomization.h, строка 14 · prototype

```
void FChaosVDSelectionMultipleViewCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120168)

<a id="sym-120171"></a>

## FChaosVDShapeDataCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 27 · function

```
TSharedRef<IPropertyTypeCustomization> FChaosVDShapeDataCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

AST · строки 27–30

```
29 Возвращает MakeShared<FChaosVDShapeDataCustomization>(MainTab)
```

<a id="sym-120172"></a>

## FChaosVDShapeDataCustomization::FChaosVDShapeDataCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 32 · function

```
FChaosVDShapeDataCustomization::FChaosVDShapeDataCustomization(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

Выполняет присваивание MainTabWeakPtr из InMainTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в MainTabWeakPtr значение InMainTab
```

<a id="sym-120173"></a>

## FChaosVDShapeDataCustomization::~FChaosVDShapeDataCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 37 · function

```
FChaosVDShapeDataCustomization::~FChaosVDShapeDataCustomization()
```

Передаёт управление RegisterCVDScene с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает RegisterCVDScene(nullptr)
```

<a id="sym-120174"></a>

## FChaosVDShapeDataCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 42 · function

```
void FChaosVDShapeDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 42–46

```
44 Объявляет — constexpr bool bPropagateToChildren = true;
45 Вызывает HeaderRow.OverrideResetToDefault(FResetToDefaultOverride::Hide(bPropagateToChildren))
```

<a id="sym-120175"></a>

## FChaosVDShapeDataCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 48 · function

```
void FChaosVDShapeDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 48–151

```
50 Записывает в CurrentShapeDataHandle значение nullptr
52 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = MainTabWeakPtr.Pin();
53 Объявляет — TSharedPtr<FChaosVDScene> Scene = MainTabPtr ? MainTabPtr->GetChaosVDEngineInstance()->GetCurrentScene() : nullptr;
55 Вызывает RegisterCVDScene(Scene)
57 Если (!Scene)
59   Завершает вызов без значения
62 Если (TSharedPtr<FChaosVDRecording> CVDRecording = Scene->GetLoadedRecording())
64   Вызывает UpdateCollisionChannelsInfoCache(CVDRecording->GetCollisionChannelsInfoContainer())
66 Иначе
68   Вызывает UpdateCollisionChannelsInfoCache(nullptr)
71 Если (!CachedCollisionChannelInfos)
73   Завершает вызов без значения
76 Объявляет — IDetailLayoutBuilder& ParentLayoutBuilder = StructBuilder.GetParentCategory().GetParentLayout();
77 Объявляет — IDetailCategoryBuilder& CollisionCategoryBuilder = ParentLayoutBuilder.EditCategory(TEXT("ShapeCollisionSettings"), LOCTEXT("ShapeDataCollisionSettingsLabel", "Shape Collision Settings"));
79 Записывает в CurrentShapeDataHandle значение MakeShared<FChaosVDDetailsPropertyDataHandle<FChaosVDShapeCollisionData>>(StructPropertyHandle)
81 Объявляет — FChaosVDShapeCollisionData* ShapeData = CurrentShapeDataHandle->GetDataInstance();
83 Если (!ShapeData || !ShapeData->bIsValid)
85   Операция — StructBuilder .AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ SNew(SChaosVDWarningMessageBox).WarningText(LOCTEXT("InvalidShapeDataWarningMessageBox", "Warning : Failed to load shape data for the selected shape! ")) ]
92   Завершает вызов без значения
95 Вызывает CacheCollisionFilterData()
97 Объявляет — TSharedPtr<IPropertyHandle> CollisionTraceTypeHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FChaosVDShapeCollisionData, CollisionTraceType));
98 Вызывает CollisionCategoryBuilder.AddProperty(CollisionTraceTypeHandle.ToSharedRef())
100 Объявляет — constexpr bool bIsEditable = false;
102 Объявляет — const FText& CollisionEnabledRowLabel = LOCTEXT("CollisionEnabledLabel", "Collision Enabled");
103 Операция — CollisionCategoryBuilder.AddCustomRow(CollisionEnabledRowLabel) .NameContent() [ SNew(STextBlock) .Text(CollisionEnabledRowLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SBox) [ SNew(STextBlock) .Text_Raw(this, &FChaosVDShapeDataCustomization::GetCurrentCollisionEnabledAsText) .IsEnabled(bIsEditable) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ]
121 Объявляет — const FText& ComplexCollisionRowLabel = LOCTEXT("ComplexCollisionLabel", "Is Complex");
122 Операция — CollisionCategoryBuilder.AddCustomRow(ComplexCollisionRowLabel) .NameContent() [ SNew(STextBlock) .Text(ComplexCollisionRowLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SBox) .IsEnabled(bIsEditable) .WidthOverride(50.0f) .VAlign(VAlign_Center) .Content() [ SNew(SCheckBox) .IsChecked_Raw(this, &FChaosVDShapeDataCustomization::GetCurrentIsComplexCollision) ] ]
142 Если (!bFiltersRequireSplitView)
144   Вызывает BuildCollisionFilerDataLayout(ECollisionFilterDataType::Query, LOCTEXT("FilterDataLabel", "Filter Data"), ParentLayoutBuilder, ECollisionFilterLayoutFlags::StartExpanded)
146 Иначе
148   Вызывает BuildCollisionFilerDataLayout(ECollisionFilterDataType::Query, LOCTEXT("QueryFilterDataRowLabel", "Query Filter Data"), ParentLayoutBuilder, ECollisionFilterLayoutFlags::StartExpanded)
149   Вызывает BuildCollisionFilerDataLayout(ECollisionFilterDataType::Sim, LOCTEXT("SimFilterDataRowLabel", "Sim Filter Data"), ParentLayoutBuilder, ECollisionFilterLayoutFlags::StartExpanded)
```

<a id="sym-120176"></a>

## FChaosVDShapeDataCustomization::BuildCollisionFilerDataLayout

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 153 · function

```
void FChaosVDShapeDataCustomization::BuildCollisionFilerDataLayout(ECollisionFilterDataType FilterDataType,const FText & InDetailsGroupLabel,IDetailLayoutBuilder & ParentLayoutBuilder,ECollisionFilterLayoutFlags LayoutFlags)
```

AST · строки 153–216

```
155 Объявляет — const bool bStartExpanded = EnumHasAnyFlags(LayoutFlags, ECollisionFilterLayoutFlags::StartExpanded);
156 Объявляет — const bool bIsEditable = EnumHasAnyFlags(LayoutFlags, ECollisionFilterLayoutFlags::IsEditable);
157 Объявляет — const bool bIsAdvanced = EnumHasAnyFlags(LayoutFlags, ECollisionFilterLayoutFlags::IsAdvanced);
159 Объявляет — IDetailCategoryBuilder& FilterDataCategory = ParentLayoutBuilder.EditCategory(FName(InDetailsGroupLabel.ToString()), InDetailsGroupLabel);
161 Если (bChannelInfoBuiltFromDefaults)
163   Операция — FilterDataCategory.AddCustomRow(FText::GetEmpty()) .WholeRowContent() [ SNew(SChaosVDWarningMessageBox).WarningText(FChaosVDDetailsCustomizationUtils::GetDefaultCollisionChannelsUseWarningMessage()) ]
170 Объявляет — const FText CollisionChannelRowLabel = LOCTEXT("FilterDataCollisionChannelLabel", "Collision Channel");
171 Операция — FilterDataCategory.AddCustomRow(CollisionChannelRowLabel) .NameContent() [ SNew(STextBlock) .Text(CollisionChannelRowLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text_Raw(this, &FChaosVDShapeDataCustomization::GetCurrentCollisionChannelAsText, FilterDataType) .IsEnabled(bIsEditable) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ]
186 Объявляет — const FText ExtraFilterRowLabel = LOCTEXT("FilterDataExtraFilterLabel", "Extra Filter");
187 Операция — FilterDataCategory.AddCustomRow(ExtraFilterRowLabel) .NameContent() [ SNew(STextBlock) .Text(ExtraFilterRowLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SSpinBox<uint8>) .Value_Raw(this, &FChaosVDShapeDataCustomization::GetCurrentExtraFilter, FilterDataType) .IsEnabled(bIsEditable) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
202 Вызывает AddExtraCollisionFilterFlags(FilterDataType, LOCTEXT("FilterDataExtraCollisionFilterTags", "Chaos Collision Filter Flags"), FilterDataCategory)
204 Объявляет — IDetailGroup& CollisionResponseGroup = FilterDataCategory.AddGroup(TEXT("FilterDataCollisionResponseGroup"), LOCTEXT("FilterDataCollisionResponseGroupLabel", "Collision Response Flags"), bIsAdvanced, bStartExpanded);
205 Вызывает CollisionResponseGroup.EnableReset(false)
207 Объявляет — FChaosVDCollisionChannelStateGetter CollisionSimChannelStateGetter;
208 Вызывает CollisionSimChannelStateGetter.BindSPLambda(this, [this, FilterDataType](int32 ChannelIndex) { return GetCurrentCollisionResponseForChannel(ChannelIndex, FilterDataType); })
213 Вызывает FChaosVDDetailsCustomizationUtils::BuildCollisionChannelMatrix(CollisionSimChannelStateGetter, CachedCollisionChannelInfos->CollisionChannelInfos, CollisionResponseGroup)
```

<a id="sym-120177"></a>

## FChaosVDShapeDataCustomization::BuildCollisionFilerDataLayout::__anon19a89e4c0102

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 209 · function

```
FChaosVDShapeDataCustomization::BuildCollisionFilerDataLayout::__anon19a89e4c0102(int32 ChannelIndex)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [this, FilterDataType]
210 Возвращает GetCurrentCollisionResponseForChannel(ChannelIndex, FilterDataType)
```

<a id="sym-120178"></a>

## FChaosVDShapeDataCustomization::UpdateCollisionChannelsInfoCache

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 218 · function

```
void FChaosVDShapeDataCustomization::UpdateCollisionChannelsInfoCache(const TSharedPtr<FChaosVDCollisionChannelsInfoContainer> & NewCollisionChannelsInfo)
```

AST · строки 218–231

```
220 Если (NewCollisionChannelsInfo)
222   Записывает в CachedCollisionChannelInfos значение NewCollisionChannelsInfo
223   Записывает в bChannelInfoBuiltFromDefaults значение false
225 Иначе
228   Записывает в CachedCollisionChannelInfos значение FChaosVDDetailsCustomizationUtils::BuildDefaultCollisionChannelInfo()
229   Записывает в bChannelInfoBuiltFromDefaults значение true
```

<a id="sym-120179"></a>

## FChaosVDShapeDataCustomization::GetCurrentCollisionEnabledAsText

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 232 · function

```
FText FChaosVDShapeDataCustomization::GetCurrentCollisionEnabledAsText() const
```

AST · строки 232–242

```
234 Если (!CurrentShapeDataHandle)
236   Возвращает FText::GetEmpty()
239 Объявляет — FChaosVDShapeCollisionData* Data = CurrentShapeDataHandle->GetDataInstance();
241 Возвращает Data ? UEnum::GetDisplayValueAsText(CollisionEnabledFromFlags(Data->bQueryCollision, Data->bSimCollision, Data->bIsProbe)) : FText::GetEmpty()
```

<a id="sym-120180"></a>

## FChaosVDShapeDataCustomization::GetCurrentIsComplexCollision

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 244 · function

```
ECheckBoxState FChaosVDShapeDataCustomization::GetCurrentIsComplexCollision() const
```

AST · строки 244–252

```
246 Если (FChaosVDShapeCollisionData* Data = CurrentShapeDataHandle ? CurrentShapeDataHandle->GetDataInstance() : nullptr)
248   Возвращает Data->bIsComplex ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
251 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-120181"></a>

## FChaosVDShapeDataCustomization::GetCurrentCollisionChannelAsText

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 254 · function

```
FText FChaosVDShapeDataCustomization::GetCurrentCollisionChannelAsText(ECollisionFilterDataType FilterDataType) const
```

AST · строки 254–263

```
256 Если (FChaosVDShapeCollisionData* Data = CurrentShapeDataHandle ? CurrentShapeDataHandle->GetDataInstance() : nullptr)
258   Объявляет — const FCachedFilterData& FilterData = CachedFilterData[FilterDataType];
259   Возвращает UEnum::GetDisplayValueAsText((ECollisionChannel)FilterData.ChannelIndex)
262 Возвращает FText::GetEmpty()
```

<a id="sym-120182"></a>

## FChaosVDShapeDataCustomization::GetCurrentExtraFilter

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 265 · function

```
uint8 FChaosVDShapeDataCustomization::GetCurrentExtraFilter(ECollisionFilterDataType FilterDataType) const
```

AST · строки 265–274

```
267 Если (FChaosVDShapeCollisionData* Data = CurrentShapeDataHandle ? CurrentShapeDataHandle->GetDataInstance() : nullptr)
269   Объявляет — const FCachedFilterData& FilterData = CachedFilterData[FilterDataType];
270   Возвращает FilterData.MaskFilter
273 Возвращает 0
```

<a id="sym-120183"></a>

## FChaosVDShapeDataCustomization::GetCurrentCollisionResponseForChannel

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 276 · function

```
ECollisionResponse FChaosVDShapeDataCustomization::GetCurrentCollisionResponseForChannel(int32 ChannelIndex,ECollisionFilterDataType Type) const
```

AST · строки 276–289

```
278 Если (CurrentShapeDataHandle == nullptr || CurrentShapeDataHandle->GetDataInstance() == nullptr)
280   Возвращает ECollisionResponse::ECR_MAX
283 Объявляет — const FCachedFilterData& FilterData = CachedFilterData[Type];
284 Если (ChannelIndex < 0 || ChannelIndex >= UE_ARRAY_COUNT(FilterData.Responses.EnumArray))
286   Возвращает ECollisionResponse::ECR_MAX
288 Возвращает static_cast<ECollisionResponse>(FilterData.Responses.EnumArray[ChannelIndex])
```

<a id="sym-120184"></a>

## FChaosVDShapeDataCustomization::GetCurrentStateForFilteringFlag

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 291 · function

```
ECheckBoxState FChaosVDShapeDataCustomization::GetCurrentStateForFilteringFlag(ECollisionFilterDataType Type,Chaos::EFilterFlags FilteringFlag) const
```

AST · строки 291–300

```
293 Если (FChaosVDShapeCollisionData* Data = CurrentShapeDataHandle ? CurrentShapeDataHandle->GetDataInstance() : nullptr)
295   Объявляет — const FCachedFilterData& FilterData = CachedFilterData[Type];
296   Возвращает EnumHasAnyFlags(FilterData.Flags, FilteringFlag) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
299 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-120185"></a>

## FChaosVDShapeDataCustomization::AddExtraCollisionFilterFlags

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 301 · function

```
void FChaosVDShapeDataCustomization::AddExtraCollisionFilterFlags(ECollisionFilterDataType Type,const FText & IntSectionLabel,IDetailCategoryBuilder & CategoryBuilder)
```

AST · строки 301–313

```
303 Объявляет — IDetailGroup& ExtraFilterFlagsGroup = CategoryBuilder.AddGroup(FName(IntSectionLabel.ToString()), IntSectionLabel);
304 Вызывает ExtraFilterFlagsGroup.EnableReset(false)
306 Вызывает AddCollisionFilterFlagRow(Type, Chaos::EFilterFlags::SimpleCollision, ExtraFilterFlagsGroup)
307 Вызывает AddCollisionFilterFlagRow(Type, Chaos::EFilterFlags::ComplexCollision, ExtraFilterFlagsGroup)
308 Вызывает AddCollisionFilterFlagRow(Type, Chaos::EFilterFlags::ContactNotify, ExtraFilterFlagsGroup)
309 Вызывает AddCollisionFilterFlagRow(Type, Chaos::EFilterFlags::CCD, ExtraFilterFlagsGroup)
310 Вызывает AddCollisionFilterFlagRow(Type, Chaos::EFilterFlags::ModifyContacts, ExtraFilterFlagsGroup)
311 Вызывает AddCollisionFilterFlagRow(Type, Chaos::EFilterFlags::StaticShape, ExtraFilterFlagsGroup)
312 Вызывает AddCollisionFilterFlagRow(Type, Chaos::EFilterFlags::KinematicKinematicPairs, ExtraFilterFlagsGroup)
```

<a id="sym-120186"></a>

## FChaosVDShapeDataCustomization::AddCollisionFilterFlagRow

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 315 · function

```
void FChaosVDShapeDataCustomization::AddCollisionFilterFlagRow(ECollisionFilterDataType Type,Chaos::EFilterFlags Flag,IDetailGroup & DetailGroup) const
```

AST · строки 315–324

```
317 Объявляет — TAttribute<ECheckBoxState> CheckBoxStateAttribute;
318 Вызывает CheckBoxStateAttribute.BindSPLambda(this, [this, Flag, Type]() { return GetCurrentStateForFilteringFlag(Type, Flag); })
323 Вызывает FChaosVDDetailsCustomizationUtils::AddWidgetRowForCheckboxValue(MoveTemp(CheckBoxStateAttribute), FText::FromString(Chaos::LexToString(Flag)), DetailGroup)
```

<a id="sym-120187"></a>

## FChaosVDShapeDataCustomization::AddCollisionFilterFlagRow::__anon19a89e4c0202

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 319 · function

```
FChaosVDShapeDataCustomization::AddCollisionFilterFlagRow::__anon19a89e4c0202()
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [this, Flag, Type]
320 Возвращает GetCurrentStateForFilteringFlag(Type, Flag)
```

<a id="sym-120188"></a>

## FChaosVDShapeDataCustomization::CacheCollisionFilterData

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 326 · function

```
void FChaosVDShapeDataCustomization::CacheCollisionFilterData()
```

AST · строки 326–369

```
328 Объявляет — const FChaosVDShapeCollisionData* Data = CurrentShapeDataHandle ? CurrentShapeDataHandle->GetDataInstance() : nullptr;
329 Если (Data == nullptr)
331   Завершает вызов без значения
334 Объявляет — const FChaosVDCollisionFilterDataV2& FilterData = Data->FilterData;
335 Объявляет — constexpr uint32 ChannelCount = ECollisionChannel::ECC_OverlapAll_Deprecated;
336 Операция — static_assert(ChannelCount == 64);
337 Операция — static_assert(UE_ARRAY_COUNT(FCollisionResponseContainer::EnumArray) == ChannelCount);
339 Объявляет — FCachedFilterData& QueryFilterData = CachedFilterData[ECollisionFilterDataType::Query];
340 Объявляет — FCachedFilterData& SimFilterData = CachedFilterData[ECollisionFilterDataType::Sim];
341 Записывает в QueryFilterData значение FCachedFilterData()
342 Записывает в SimFilterData значение FCachedFilterData()
343 Записывает в bFiltersRequireSplitView значение false
346 Если (FilterData.CollisionChannelMask != 0)
348   Записывает в QueryFilterData.ChannelIndex значение (uint8)FMath::CountTrailingZeros64(FilterData.CollisionChannelMask)
350 Записывает в QueryFilterData.Flags значение (Chaos::EFilterFlags)FilterData.GetFlags()
351 Записывает в QueryFilterData.MaskFilter значение FilterData.GetMaskFilter()
352 Вызывает FChaosVDDetailsCustomizationUtils::ExtractResponseContainer(FilterData.BlockMask, FilterData.OverlapMask, QueryFilterData.Responses)
354 Если (FilterData.bLoadedFromLegacy)
356   Объявляет — uint32 SimFlags = 0;
357   Вызывает FilterData.ExtractWord3(FilterData.LegacySimWord3, SimFilterData.MaskFilter, SimFilterData.ChannelIndex, SimFlags)
358   Записывает в SimFilterData.Flags значение (Chaos::EFilterFlags)SimFlags
359   Вызывает FChaosVDDetailsCustomizationUtils::ExtractResponseContainer(FilterData.LegacySimBlockMask, 0, SimFilterData.Responses)
360   Записывает в bFiltersRequireSplitView значение SimFilterData.Flags != QueryFilterData.Flags || SimFilterData.ChannelIndex != QueryFilterData.ChannelIndex || SimFilterData.MaskFilter != QueryFilterData.MaskFilter || FilterData.BlockMask != FilterData.LegacySimBlockMask
365 Иначе
367   Записывает в SimFilterData значение QueryFilterData
```

<a id="sym-120189"></a>

## FChaosVDShapeDataCustomization::RegisterCVDScene

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 371 · function

```
void FChaosVDShapeDataCustomization::RegisterCVDScene(const TSharedPtr<FChaosVDScene> & InScene)
```

AST · строки 371–388

```
373 Объявляет — TSharedPtr<FChaosVDScene> CurrentScene = SceneWeakPtr.Pin();
374 Если (InScene != CurrentScene)
376   Если (CurrentScene)
378     Вызывает CurrentScene->OnSceneUpdated().RemoveAll(this)
381   Если (InScene)
383     Вызывает InScene->OnSceneUpdated().AddSP(this, &FChaosVDShapeDataCustomization::HandleSceneUpdated)
386   Записывает в SceneWeakPtr значение InScene
```

<a id="sym-120190"></a>

## FChaosVDShapeDataCustomization::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.cpp, строка 390 · function

```
void FChaosVDShapeDataCustomization::HandleSceneUpdated()
```

Передаёт управление CacheCollisionFilterData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 390–397

```
394 Вызывает CacheCollisionFilterData()
```

<a id="sym-120191"></a>

## FChaosVDShapeDataCustomization::MakeInstance

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FChaosVDShapeDataCustomization::MakeInstance(TWeakPtr<SChaosVDMainTab> MainTab)
```

[Разбор связанной реализации](symbols-0121.md#sym-120171)

<a id="sym-120192"></a>

## FChaosVDShapeDataCustomization::FChaosVDShapeDataCustomization

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 23 · prototype

```
FChaosVDShapeDataCustomization::FChaosVDShapeDataCustomization(const TWeakPtr<SChaosVDMainTab> & InMainTab)
```

[Разбор связанной реализации](symbols-0121.md#sym-120172)

<a id="sym-120193"></a>

## FChaosVDShapeDataCustomization::CustomizeHeader

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 26 · prototype

```
void FChaosVDShapeDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120174)

<a id="sym-120194"></a>

## FChaosVDShapeDataCustomization::CustomizeChildren

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 27 · prototype

```
void FChaosVDShapeDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0121.md#sym-120175)

<a id="sym-120195"></a>

## FChaosVDShapeDataCustomization::UpdateCollisionChannelsInfoCache

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 30 · prototype

```
void FChaosVDShapeDataCustomization::UpdateCollisionChannelsInfoCache(const TSharedPtr<FChaosVDCollisionChannelsInfoContainer> & NewCollisionChannelsInfo)
```

[Разбор связанной реализации](symbols-0121.md#sym-120178)

<a id="sym-120196"></a>

## FChaosVDShapeDataCustomization::GetCurrentCollisionEnabledAsText

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 32 · prototype

```
FText FChaosVDShapeDataCustomization::GetCurrentCollisionEnabledAsText() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120179)

<a id="sym-120197"></a>

## FChaosVDShapeDataCustomization::GetCurrentIsComplexCollision

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 34 · prototype

```
ECheckBoxState FChaosVDShapeDataCustomization::GetCurrentIsComplexCollision() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120180)

<a id="sym-120198"></a>

## FChaosVDShapeDataCustomization::BuildCollisionFilerDataLayout

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 60 · prototype

```
void FChaosVDShapeDataCustomization::BuildCollisionFilerDataLayout(ECollisionFilterDataType FilterDataType,const FText & InDetailsGroupLabel,IDetailLayoutBuilder & ParentLayoutBuilder,ECollisionFilterLayoutFlags LayoutFlags)
```

[Разбор связанной реализации](symbols-0121.md#sym-120176)

<a id="sym-120199"></a>

## FChaosVDShapeDataCustomization::GetCurrentCollisionChannelAsText

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 62 · prototype

```
FText FChaosVDShapeDataCustomization::GetCurrentCollisionChannelAsText(ECollisionFilterDataType FilterDataType) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120181)

<a id="sym-120200"></a>

## FChaosVDShapeDataCustomization::GetCurrentExtraFilter

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 63 · prototype

```
uint8 FChaosVDShapeDataCustomization::GetCurrentExtraFilter(ECollisionFilterDataType FilterDataType) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120182)

<a id="sym-120201"></a>

## FChaosVDShapeDataCustomization::GetCurrentCollisionResponseForChannel

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 65 · prototype

```
ECollisionResponse FChaosVDShapeDataCustomization::GetCurrentCollisionResponseForChannel(int32 ChannelIndex,ECollisionFilterDataType Type) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120183)

<a id="sym-120202"></a>

## FChaosVDShapeDataCustomization::AddCollisionFilterFlagRow

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 67 · prototype

```
void FChaosVDShapeDataCustomization::AddCollisionFilterFlagRow(ECollisionFilterDataType Type,Chaos::EFilterFlags Flag,IDetailGroup & DetailGroup) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120186)

<a id="sym-120203"></a>

## FChaosVDShapeDataCustomization::GetCurrentStateForFilteringFlag

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 68 · prototype

```
ECheckBoxState FChaosVDShapeDataCustomization::GetCurrentStateForFilteringFlag(ECollisionFilterDataType Type,Chaos::EFilterFlags FilteringFlag) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120184)

<a id="sym-120204"></a>

## FChaosVDShapeDataCustomization::AddExtraCollisionFilterFlags

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 70 · prototype

```
void FChaosVDShapeDataCustomization::AddExtraCollisionFilterFlags(ECollisionFilterDataType Type,const FText & IntSectionLabel,IDetailCategoryBuilder & CategoryBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120185)

<a id="sym-120205"></a>

## FChaosVDShapeDataCustomization::CacheCollisionFilterData

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 72 · prototype

```
void FChaosVDShapeDataCustomization::CacheCollisionFilterData()
```

[Разбор связанной реализации](symbols-0121.md#sym-120188)

<a id="sym-120206"></a>

## FChaosVDShapeDataCustomization::RegisterCVDScene

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 74 · prototype

```
void FChaosVDShapeDataCustomization::RegisterCVDScene(const TSharedPtr<FChaosVDScene> & InScene)
```

[Разбор связанной реализации](symbols-0121.md#sym-120189)

<a id="sym-120207"></a>

## FChaosVDShapeDataCustomization::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/DetailsCustomizations/ChaosVDShapeDataCustomization.h, строка 76 · prototype

```
void FChaosVDShapeDataCustomization::HandleSceneUpdated()
```

[Разбор связанной реализации](symbols-0121.md#sym-120190)

<a id="sym-120208"></a>

## FChaosVDExtensionsManager::FChaosVDExtensionsManager

Plugins/ChaosVD/Source/ChaosVD/Private/ExtensionsSystem/ChaosVDExtensionsManager.cpp, строка 9 · function

```
FChaosVDExtensionsManager::FChaosVDExtensionsManager()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-120209"></a>

## FChaosVDExtensionsManager::~FChaosVDExtensionsManager

Plugins/ChaosVD/Source/ChaosVD/Private/ExtensionsSystem/ChaosVDExtensionsManager.cpp, строка 13 · function

```
FChaosVDExtensionsManager::~FChaosVDExtensionsManager()
```

AST · строки 13–26

```
15 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
16 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().RemoveAll(this)
20 Объявляет — TArray<TSharedRef<FChaosVDExtension>> AvailableExtensionsCopy;
21 Вызывает AvailableExtensions.GenerateValueArray(AvailableExtensionsCopy)
22 Перебор — for (TSharedRef<FChaosVDExtension> AvailableExtension : AvailableExtensionsCopy)
24   Вызывает UnRegisterExtension(AvailableExtension)
```

<a id="sym-120210"></a>

## FChaosVDExtensionsManager::Get

Plugins/ChaosVD/Source/ChaosVD/Private/ExtensionsSystem/ChaosVDExtensionsManager.cpp, строка 28 · function

```
FChaosVDExtensionsManager & FChaosVDExtensionsManager::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает TLazySingleton<FChaosVDExtensionsManager>::Get()
```

<a id="sym-120211"></a>

## FChaosVDExtensionsManager::TearDown

Plugins/ChaosVD/Source/ChaosVD/Private/ExtensionsSystem/ChaosVDExtensionsManager.cpp, строка 33 · function

```
void FChaosVDExtensionsManager::TearDown()
```

AST · строки 33–36

```
35 Вызывает TLazySingleton<FChaosVDExtensionsManager>::TearDown()
```

<a id="sym-120212"></a>

## FChaosVDExtensionsManager::RegisterExtension

Plugins/ChaosVD/Source/ChaosVD/Private/ExtensionsSystem/ChaosVDExtensionsManager.cpp, строка 38 · function

```
void FChaosVDExtensionsManager::RegisterExtension(const TSharedRef<FChaosVDExtension> & InExtension)
```

AST · строки 38–53

```
40 Объявляет — FName ExtensionType = InExtension->GetExtensionType();
41 Если (ensure(!AvailableExtensions.Contains(ExtensionType)))
43   Вызывает AvailableExtensions.Add(ExtensionType, InExtension)
45   Вызывает ExtensionRegisteredEvent.Broadcast(InExtension)
47   Вызывает UE_LOGF(LogChaosVDEditor, Log, "[%ls] Registering CVD Extension [%ls] ...", ANSI_TO_TCHAR(__FUNCTION__), *ExtensionType.ToString())
49 Иначе
51   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] CVD Extension [%ls] already registered (or another extension is using the same id). Skipping ...", ANSI_TO_TCHAR(__FUNCTION__), *ExtensionType.ToString())
```

<a id="sym-120213"></a>

## FChaosVDExtensionsManager::UnRegisterExtension

Plugins/ChaosVD/Source/ChaosVD/Private/ExtensionsSystem/ChaosVDExtensionsManager.cpp, строка 55 · function

```
void FChaosVDExtensionsManager::UnRegisterExtension(const TSharedRef<FChaosVDExtension> & InExtension)
```

AST · строки 55–63

```
57 Объявляет — FName ExtensionType = InExtension->GetExtensionType();
58 Вызывает AvailableExtensions.Remove(ExtensionType)
60 Вызывает ExtensionRegisteredEvent.Broadcast(InExtension)
62 Вызывает UE_LOGF(LogChaosVDEditor, Log, "[%ls] UnRegistering CVD Extension [%ls] ...", ANSI_TO_TCHAR(__FUNCTION__), *ExtensionType.ToString())
```

<a id="sym-120214"></a>

## FObjectsWaitingGeometryList::FObjectsWaitingGeometryList

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 21 · function

```
FObjectsWaitingGeometryList::FObjectsWaitingGeometryList(const TFunction<bool (uint32,ObjectType)> & InObjectProcessorCallback,const FTextFormat & InProgressNotificationNameFormat,const TFunction<bool (uint32)> & InShouldProcessObjectsOverride)
```

AST · строки 21–26

```
21 Инициализирует — : ObjectProcessorCallback(InObjectProcessorCallback) , ShouldProcessObjectsForKeyOverride(InShouldProcessObjectsOverride) , AsyncProgressNotification(InProgressNotificationNameFormat)
25 Пустое тело функции.
```

<a id="sym-120215"></a>

## FObjectsWaitingGeometryList::~FObjectsWaitingGeometryList

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 28 · function

```
FObjectsWaitingGeometryList::~FObjectsWaitingGeometryList()
```

AST · строки 28–33

```
31 Вызывает WaitingObjectsByGeometryKey.Empty()
32 Вызывает AsyncProgressNotification.Update(0)
```

<a id="sym-120216"></a>

## FObjectsWaitingGeometryList::AddObject

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 36 · prototype

```
void FObjectsWaitingGeometryList::AddObject(uint32 GeometryKey,ObjectType ObjectToProcess)
```

[Разбор связанной реализации](symbols-0121.md#sym-120220)

Комментарий исходника

```
Adds an object to process when the provided geometry key is ready
```

<a id="sym-120217"></a>

## FObjectsWaitingGeometryList::RemoveObject

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 39 · prototype

```
void FObjectsWaitingGeometryList::RemoveObject(uint32 GeometryKey,ObjectType & OutToProcess)
```

[Разбор связанной реализации](symbols-0121.md#sym-120221)

Комментарий исходника

```
Removed an object to process
```

<a id="sym-120218"></a>

## FObjectsWaitingGeometryList::ProcessWaitingObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 42 · prototype

```
bool FObjectsWaitingGeometryList::ProcessWaitingObjects(float TimeBudgetSeconds)
```

[Разбор связанной реализации](symbols-0121.md#sym-120222)

Комментарий исходника

```
Evaluates the current geometry available, and process any objects on the waiting list for it
```

<a id="sym-120219"></a>

## FObjectsWaitingGeometryList::ShouldProcessObjectsForKey

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 46 · function

```
bool FObjectsWaitingGeometryList::ShouldProcessObjectsForKey(uint32 GeometryKey) const
```

AST · строки 46–53

```
48 Если (ShouldProcessObjectsForKeyOverride)
50   Возвращает ShouldProcessObjectsForKeyOverride(GeometryKey)
52 Возвращает true
```

<a id="sym-120220"></a>

## FObjectsWaitingGeometryList::AddObject

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 67 · function

```
void FObjectsWaitingGeometryList::AddObject(uint32 GeometryKey,ObjectType ObjectToProcess)
```

AST · строки 67–81

```
69 Вызывает check(IsInGameThread())
71 Если (TArray<ObjectType>* ObjectsInQueueForKey = WaitingObjectsByGeometryKey.Find(GeometryKey))
73   Вызывает ObjectsInQueueForKey->Add(ObjectToProcess)
75 Иначе
77   Вызывает WaitingObjectsByGeometryKey.Add(GeometryKey, {ObjectToProcess})
80 Операция — ++QueuedObjectsToProcessNum
```

<a id="sym-120221"></a>

## FObjectsWaitingGeometryList::RemoveObject

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 84 · function

```
void FObjectsWaitingGeometryList::RemoveObject(uint32 GeometryKey,ObjectType & OutToProcess)
```

AST · строки 84–103

```
86 Вызывает check(IsInGameThread())
88 Если (TArray<ObjectType>* QueueObjectsForKey = WaitingObjectsByGeometryKey.Find(GeometryKey))
90   Объявляет — TArray<ObjectType>& QueueObjectsForKeyRef = *QueueObjectsForKey;
91   Цикл — for(typename TArray<ObjectType>::TIterator ObjectToRemoveIterator = QueueObjectsForKeyRef.CreateIterator(); ObjectToRemoveIterator; ++ObjectToRemoveIterator)
93     Объявляет — ObjectType& ObjectToRemove = *ObjectToRemoveIterator;
95     Если (ObjectToRemove == OutToProcess)
97       Вызывает ObjectToRemoveIterator.RemoveCurrent()
99       Операция — --QueuedObjectsToProcessNum
```

<a id="sym-120222"></a>

## FObjectsWaitingGeometryList::ProcessWaitingObjects

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 106 · function

```
bool FObjectsWaitingGeometryList::ProcessWaitingObjects(float TimeBudgetSeconds)
```

AST · строки 106–159

```
108 Вызывает AsyncProgressNotification.Update(QueuedObjectsToProcessNum)
110 Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
111 Объявляет — double CurrentTimeSpentSeconds = 0.0;
112 Объявляет — int32 CurrentObjectsProcessedNum = 0;
114 Объявляет — bool bCanContinueProcessing = true;
115 Цикл — for (typename TMap<uint32, TArray<ObjectType>>::TIterator QueuedObjectRemoveIterator = WaitingObjectsByGeometryKey.CreateIterator(); QueuedObjectRemoveIterator; ++QueuedObjectRemoveIterator)
117   Объявляет — const uint32 GeometryKey = QueuedObjectRemoveIterator.Key();
119   Если (ShouldProcessObjectsForKey(GeometryKey))
121     Цикл — for (typename TArray<ObjectType>::TIterator ObjectRemoveIterator = QueuedObjectRemoveIterator.Value().CreateIterator(); ObjectRemoveIterator; ++ObjectRemoveIterator)
123       Если (ObjectProcessorCallback && ObjectProcessorCallback(GeometryKey, *ObjectRemoveIterator))
125         Операция — CurrentObjectsProcessedNum++
126         Операция — --QueuedObjectsToProcessNum
127         Записывает в bCanContinueProcessing значение CurrentTimeSpentSeconds < TimeBudgetSeconds
129         Вызывает AsyncProgressNotification.Update(QueuedObjectsToProcessNum)
132         Если (CurrentObjectsProcessedNum % 5 == 0)
134           Обновляет CurrentTimeSpentSeconds операцией += с FPlatformTime::Seconds() - StartTimeSeconds
137         Вызывает ObjectRemoveIterator.RemoveCurrent()
142   Если (!bCanContinueProcessing)
144     Выходит из ближайшего цикла или switch — break;
147   Если (QueuedObjectRemoveIterator.Value().IsEmpty())
149     Вызывает QueuedObjectRemoveIterator.RemoveCurrent()
152   Если (!bCanContinueProcessing)
154     Выходит из ближайшего цикла или switch — break;
158 Возвращает bCanContinueProcessing
```

<a id="sym-120223"></a>

## FObjectsWaitingProcessingQueue::FObjectsWaitingProcessingQueue

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 169 · function

```
FObjectsWaitingProcessingQueue::FObjectsWaitingProcessingQueue(const TFunction<bool (ObjectType)> & InObjectProcessorCallback,const FTextFormat & InProgressNotificationNameFormat)
```

AST · строки 169–173

```
169 Инициализирует — : ObjectProcessorCallback(InObjectProcessorCallback) , AsyncProgressNotification(InProgressNotificationNameFormat)
172 Пустое тело функции.
```

<a id="sym-120224"></a>

## FObjectsWaitingProcessingQueue::~FObjectsWaitingProcessingQueue

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 175 · prototype

```
FObjectsWaitingProcessingQueue::~FObjectsWaitingProcessingQueue()
```

[Разбор связанной реализации](symbols-0121.md#sym-120227)

<a id="sym-120225"></a>

## FObjectsWaitingProcessingQueue::EnqueueObject

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 177 · prototype

```
void FObjectsWaitingProcessingQueue::EnqueueObject(ObjectType ObjectToProcess)
```

[Разбор связанной реализации](symbols-0121.md#sym-120228)

<a id="sym-120226"></a>

## FObjectsWaitingProcessingQueue::ProcessWaitingTasks

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 179 · prototype

```
void FObjectsWaitingProcessingQueue::ProcessWaitingTasks(float TimeBudgetSeconds)
```

[Разбор связанной реализации](symbols-0121.md#sym-120229)

<a id="sym-120227"></a>

## FObjectsWaitingProcessingQueue::~FObjectsWaitingProcessingQueue

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 194 · function

```
FObjectsWaitingProcessingQueue::~FObjectsWaitingProcessingQueue()
```

AST · строки 194–198

```
196 Вызывает WaitingObjectQueue.Empty()
197 Вызывает AsyncProgressNotification.Update(0)
```

<a id="sym-120228"></a>

## FObjectsWaitingProcessingQueue::EnqueueObject

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 201 · function

```
void FObjectsWaitingProcessingQueue::EnqueueObject(ObjectType ObjectToProcess)
```

AST · строки 201–205

```
203 Вызывает WaitingObjectQueue.Enqueue(ObjectToProcess)
204 Операция — QueuedObjectsToProcessNum++
```

<a id="sym-120229"></a>

## FObjectsWaitingProcessingQueue::ProcessWaitingTasks

Plugins/ChaosVD/Source/ChaosVD/Private/ObjectsWaitingGeometryList.h, строка 208 · function

```
void FObjectsWaitingProcessingQueue::ProcessWaitingTasks(float TimeBudgetSeconds)
```

AST · строки 208–233

```
210 Вызывает AsyncProgressNotification.Update(QueuedObjectsToProcessNum)
212 Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
213 Объявляет — double CurrentTimeSpentSeconds = 0.0;
214 Объявляет — int32 CurrentTasksProcessedNum = 0;
216 Объявляет — ObjectType QueuedTask;
217 Цикл с условием — while (TimeBudgetSeconds > CurrentTimeSpentSeconds && WaitingObjectQueue.Dequeue(QueuedTask))
220   Если (CurrentTasksProcessedNum % 5 == 0)
222     Обновляет CurrentTimeSpentSeconds операцией += с FPlatformTime::Seconds() - StartTimeSeconds
225   Если (ObjectProcessorCallback(QueuedTask))
227     Операция — CurrentTasksProcessedNum++
228     Операция — --QueuedObjectsToProcessNum
231   Вызывает AsyncProgressNotification.Update(QueuedObjectsToProcessNum)
```

<a id="sym-120230"></a>

## UChaosVDCharacterConstraintsVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCharacterConstraintsVisualizationSettings.cpp, строка 11 · function

```
void UChaosVDCharacterConstraintsVisualizationSettings::SetDataVisualizationFlags(EChaosVDCharacterGroundConstraintDataVisualizationFlags NewFlags)
```

AST · строки 11–18

```
13 Если (UChaosVDCharacterConstraintsVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCharacterConstraintsVisualizationSettings>())
15   Записывает в Settings->GlobalCharacterGroundConstraintDataVisualizationFlags значение static_cast<uint32>(NewFlags)
16   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-120231"></a>

## UChaosVDCharacterConstraintsVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCharacterConstraintsVisualizationSettings.cpp, строка 20 · function

```
EChaosVDCharacterGroundConstraintDataVisualizationFlags UChaosVDCharacterConstraintsVisualizationSettings::GetDataVisualizationFlags()
```

AST · строки 20–28

```
22 Если (UChaosVDCharacterConstraintsVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCharacterConstraintsVisualizationSettings>())
24   Возвращает static_cast<EChaosVDCharacterGroundConstraintDataVisualizationFlags>(Settings->GlobalCharacterGroundConstraintDataVisualizationFlags)
27 Возвращает EChaosVDCharacterGroundConstraintDataVisualizationFlags::None
```

<a id="sym-120232"></a>

## UChaosVDCharacterConstraintsVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCharacterConstraintsVisualizationSettings.cpp, строка 30 · function

```
bool UChaosVDCharacterConstraintsVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Возвращает результат Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI с аргументами Flag, GlobalCharacterGroundConstraintDataVisualizationFlags, EChaosVDCharacterGroundConstraintDataVisualizationFlags::EnableDraw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(Flag, GlobalCharacterGroundConstraintDataVisualizationFlags, EChaosVDCharacterGroundConstraintDataVisualizationFlags::EnableDraw)
```

<a id="sym-120233"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCharacterConstraintsVisualizationSettings.h, строка 34 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDCharacterGroundConstraintDataVisualizationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-120234"></a>

## UChaosVDCharacterConstraintsVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCharacterConstraintsVisualizationSettings.h, строка 76 · prototype

```
void UChaosVDCharacterConstraintsVisualizationSettings::SetDataVisualizationFlags(EChaosVDCharacterGroundConstraintDataVisualizationFlags NewFlags)
```

[Разбор связанной реализации](symbols-0121.md#sym-120230)

<a id="sym-120235"></a>

## UChaosVDCharacterConstraintsVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCharacterConstraintsVisualizationSettings.h, строка 77 · prototype

```
EChaosVDCharacterGroundConstraintDataVisualizationFlags UChaosVDCharacterConstraintsVisualizationSettings::GetDataVisualizationFlags()
```

[Разбор связанной реализации](symbols-0121.md#sym-120231)

<a id="sym-120236"></a>

## UChaosVDCharacterConstraintsVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCharacterConstraintsVisualizationSettings.h, строка 79 · prototype

```
bool UChaosVDCharacterConstraintsVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0121.md#sym-120232)

<a id="sym-120237"></a>

## UChaosVDCollisionDataVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCollisionVisualizationSettings.cpp, строка 11 · function

```
void UChaosVDCollisionDataVisualizationSettings::SetDataVisualizationFlags(EChaosVDCollisionVisualizationFlags NewFlags)
```

AST · строки 11–18

```
13 Если (UChaosVDCollisionDataVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCollisionDataVisualizationSettings>())
15   Записывает в Settings->CollisionDataVisualizationFlags значение static_cast<uint32>(NewFlags)
16   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-120238"></a>

## UChaosVDCollisionDataVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCollisionVisualizationSettings.cpp, строка 20 · function

```
EChaosVDCollisionVisualizationFlags UChaosVDCollisionDataVisualizationSettings::GetDataVisualizationFlags()
```

AST · строки 20–28

```
22 Если (UChaosVDCollisionDataVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCollisionDataVisualizationSettings>())
24   Возвращает static_cast<EChaosVDCollisionVisualizationFlags>(Settings->CollisionDataVisualizationFlags)
27 Возвращает EChaosVDCollisionVisualizationFlags::None
```

<a id="sym-120239"></a>

## UChaosVDCollisionDataVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCollisionVisualizationSettings.cpp, строка 30 · function

```
bool UChaosVDCollisionDataVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Возвращает результат Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI с аргументами Flag, CollisionDataVisualizationFlags, EChaosVDCollisionVisualizationFlags::EnableDraw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(Flag, CollisionDataVisualizationFlags, EChaosVDCollisionVisualizationFlags::EnableDraw)
```

<a id="sym-120240"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCollisionVisualizationSettings.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDCollisionVisualizationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-120241"></a>

## UChaosVDCollisionDataVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCollisionVisualizationSettings.h, строка 47 · prototype

```
void UChaosVDCollisionDataVisualizationSettings::SetDataVisualizationFlags(EChaosVDCollisionVisualizationFlags NewFlags)
```

[Разбор связанной реализации](symbols-0121.md#sym-120237)

<a id="sym-120242"></a>

## UChaosVDCollisionDataVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCollisionVisualizationSettings.h, строка 48 · prototype

```
EChaosVDCollisionVisualizationFlags UChaosVDCollisionDataVisualizationSettings::GetDataVisualizationFlags()
```

[Разбор связанной реализации](symbols-0121.md#sym-120238)

<a id="sym-120243"></a>

## UChaosVDCollisionDataVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCollisionVisualizationSettings.h, строка 50 · prototype

```
bool UChaosVDCollisionDataVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0121.md#sym-120239)

<a id="sym-120244"></a>

## UChaosVDSettingsObjectBase::UChaosVDSettingsObjectBase

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCoreSettings.cpp, строка 11 · function

```
UChaosVDSettingsObjectBase::UChaosVDSettingsObjectBase()
```

AST · строки 11–14

```
12 Пустое тело функции.
```

<a id="sym-120245"></a>

## UChaosVDSettingsObjectBase::PostEditChangeProperty

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCoreSettings.cpp, строка 16 · function

```
void UChaosVDSettingsObjectBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 16–21

```
18 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
20 Вызывает BroadcastSettingsChanged()
```

<a id="sym-120246"></a>

## UChaosVDSettingsObjectBase::PostEditUndo

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCoreSettings.cpp, строка 23 · function

```
void UChaosVDSettingsObjectBase::PostEditUndo()
```

AST · строки 23–27

```
25 Вызывает UObject::PostEditUndo()
26 Вызывает BroadcastSettingsChanged()
```

<a id="sym-120247"></a>

## UChaosVDSettingsObjectBase::OverridePerObjectConfigSection

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCoreSettings.cpp, строка 29 · function

```
void UChaosVDSettingsObjectBase::OverridePerObjectConfigSection(FString & SectionName)
```

AST · строки 29–37

```
31 Если (OverrideConfigSectionName.IsEmpty())
33   Записывает в OverrideConfigSectionName значение GetClass()->GetPathName() + TEXT(" Instance")
36 Записывает в SectionName значение OverrideConfigSectionName
```

<a id="sym-120248"></a>

## UChaosVDSettingsObjectBase::BroadcastSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCoreSettings.cpp, строка 39 · function

```
void UChaosVDSettingsObjectBase::BroadcastSettingsChanged()
```

AST · строки 39–45

```
41 Вызывает SettingsChangedDelegate.Broadcast(this)
43 Объявляет — constexpr bool bAllowCopyToDefaultObject = false;
44 Вызывает SaveConfig(CPF_Config,nullptr, GConfig, bAllowCopyToDefaultObject)
```

<a id="sym-120249"></a>

## UChaosVDVisualizationSettingsObjectBase::BroadcastSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCoreSettings.cpp, строка 47 · function

```
void UChaosVDVisualizationSettingsObjectBase::BroadcastSettingsChanged()
```

AST · строки 47–58

```
49 Вызывает Super::BroadcastSettingsChanged()
53 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([](float DeltaTime) { SChaosVDPlaybackViewport::ExecuteExternalViewportInvalidateRequest(); return false; }))
```

<a id="sym-120250"></a>

## UChaosVDVisualizationSettingsObjectBase::BroadcastSettingsChanged::__anonf603f1410102

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCoreSettings.cpp, строка 54 · function

```
UChaosVDVisualizationSettingsObjectBase::BroadcastSettingsChanged::__anonf603f1410102(float DeltaTime)
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — []
55 Вызывает SChaosVDPlaybackViewport::ExecuteExternalViewportInvalidateRequest()
56 Возвращает false
```

<a id="sym-120251"></a>

## UChaosVDVisualizationSettingsObjectBase::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDCoreSettings.cpp, строка 60 · function

```
bool UChaosVDVisualizationSettingsObjectBase::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-120252"></a>

## UChaosVDGeneralSettings::GetTransportModeForTargetType

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDGeneralSettings.cpp, строка 9 · function

```
UE::TraceBasedDebuggers::ETraceTransportMode UChaosVDGeneralSettings::GetTransportModeForTargetType(EBuildTargetType TargetType) const
```

AST · строки 9–24

```
11 Выбор ветви — switch (TargetType)
13   Ветка EBuildTargetType::Server
14     Возвращает GameServerDataTransportMode
15   Ветка EBuildTargetType::Game
16   Ветка EBuildTargetType::Client
17     Возвращает GameClientDataTransportMode
18   Ветка EBuildTargetType::Editor
19   Ветка EBuildTargetType::Unknown
20   Ветка EBuildTargetType::Program
21   Ветка default
22     Возвращает UE::TraceBasedDebuggers::ETraceTransportMode::Direct
```

<a id="sym-120253"></a>

## UChaosVDGeneralSettings::SetTransportModeForTargetType

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDGeneralSettings.cpp, строка 26 · function

```
void UChaosVDGeneralSettings::SetTransportModeForTargetType(EBuildTargetType TargetType,UE::TraceBasedDebuggers::ETraceTransportMode NewTransportMode)
```

AST · строки 26–53

```
28 Выбор ветви — switch (TargetType)
30   Ветка EBuildTargetType::Server
32     Записывает в GameServerDataTransportMode значение NewTransportMode
33     Выходит из ближайшего цикла или switch — break;
35   Ветка EBuildTargetType::Game
36   Ветка EBuildTargetType::Client
38     Записывает в GameClientDataTransportMode значение NewTransportMode
39     Выходит из ближайшего цикла или switch — break;
41   Ветка EBuildTargetType::Editor
42   Ветка EBuildTargetType::Unknown
43   Ветка EBuildTargetType::Program
44   Ветка default
46     Объявляет — const FString ErrorMessage = FString::Printf(TEXT("[%hs Changing transport mode in the selected target type is not supported. Target type [%s]]"), __func__, LexToString(TargetType));
48     Вызывает ensureMsgf(false, TEXT("[%s]"), *ErrorMessage)
49     Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls]",*ErrorMessage)
50     Завершает вызов без значения
```

<a id="sym-120254"></a>

## UChaosVDGeneralSettings::GetTransportModeForTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDGeneralSettings.cpp, строка 56 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EChaosVDTransportMode UChaosVDGeneralSettings::GetTransportModeForTarget(EBuildTargetType TargetType) const
```

AST · строки 56–59

```
58 Возвращает static_cast<EChaosVDTransportMode>(GetTransportModeForTargetType(TargetType))
```

<a id="sym-120255"></a>

## UChaosVDGeneralSettings::SetTransportModeForTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDGeneralSettings.cpp, строка 61 · function

```
void UChaosVDGeneralSettings::SetTransportModeForTarget(EBuildTargetType TargetType,EChaosVDTransportMode NewTransportMode)
```

AST · строки 61–64

```
63 Вызывает SetTransportModeForTargetType(TargetType, static_cast<UE::TraceBasedDebuggers::ETraceTransportMode>(NewTransportMode))
```

<a id="sym-120256"></a>

## UChaosVDJointConstraintsVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDJointConstraintVisualizationSettings.cpp, строка 11 · function

```
void UChaosVDJointConstraintsVisualizationSettings::SetDataVisualizationFlags(EChaosVDJointsDataVisualizationFlags NewFlags)
```

AST · строки 11–18

```
13 Если (UChaosVDJointConstraintsVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDJointConstraintsVisualizationSettings>())
15   Записывает в Settings->GlobalJointsDataVisualizationFlags значение static_cast<uint32>(NewFlags)
16   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-120257"></a>

## UChaosVDJointConstraintsVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDJointConstraintVisualizationSettings.cpp, строка 20 · function

```
EChaosVDJointsDataVisualizationFlags UChaosVDJointConstraintsVisualizationSettings::GetDataVisualizationFlags()
```

AST · строки 20–28

```
22 Если (UChaosVDJointConstraintsVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDJointConstraintsVisualizationSettings>())
24   Возвращает static_cast<EChaosVDJointsDataVisualizationFlags>(Settings->GlobalJointsDataVisualizationFlags)
27 Возвращает EChaosVDJointsDataVisualizationFlags::None
```

<a id="sym-120258"></a>

## UChaosVDJointConstraintsVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDJointConstraintVisualizationSettings.cpp, строка 30 · function

```
bool UChaosVDJointConstraintsVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Возвращает результат Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI с аргументами Flag, GlobalJointsDataVisualizationFlags, EChaosVDJointsDataVisualizationFlags::EnableDraw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(Flag, GlobalJointsDataVisualizationFlags, EChaosVDJointsDataVisualizationFlags::EnableDraw)
```

<a id="sym-120259"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDJointConstraintVisualizationSettings.h, строка 30 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDJointsDataVisualizationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-120260"></a>

## UChaosVDJointConstraintsVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDJointConstraintVisualizationSettings.h, строка 71 · prototype

```
void UChaosVDJointConstraintsVisualizationSettings::SetDataVisualizationFlags(EChaosVDJointsDataVisualizationFlags NewFlags)
```

[Разбор связанной реализации](symbols-0121.md#sym-120256)

<a id="sym-120261"></a>

## UChaosVDJointConstraintsVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDJointConstraintVisualizationSettings.h, строка 72 · prototype

```
EChaosVDJointsDataVisualizationFlags UChaosVDJointConstraintsVisualizationSettings::GetDataVisualizationFlags()
```

[Разбор связанной реализации](symbols-0121.md#sym-120257)

<a id="sym-120262"></a>

## UChaosVDJointConstraintsVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDJointConstraintVisualizationSettings.h, строка 74 · prototype

```
bool UChaosVDJointConstraintsVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0121.md#sym-120258)

<a id="sym-120263"></a>

## FChaosVDRecentFile::FChaosVDRecentFile

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDMiscSettings.h, строка 22 · function

```
FChaosVDRecentFile::FChaosVDRecentFile()
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-120264"></a>

## FChaosVDRecentFile::FChaosVDRecentFile

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDMiscSettings.h, строка 25 · function

```
FChaosVDRecentFile::FChaosVDRecentFile(const FString & InProjectName,FDateTime InLastOpenTime)
```

AST · строки 25–28

```
26 Инициализирует — : FileName(InProjectName) , LastOpenTime(InLastOpenTime)
28 Пустое тело функции.
```

<a id="sym-120265"></a>

## FChaosVDRecentFile::FRecentFilesSortPredicate::operator ()

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDMiscSettings.h, строка 32 · function

```
bool FChaosVDRecentFile::FRecentFilesSortPredicate::operator ()(const FChaosVDRecentFile & A,const FChaosVDRecentFile & B) const
```

Результат определяет оператор < для левого операнда B.LastOpenTime и правого операнда A.LastOpenTime.

AST · строки 32–35

```
34 Возвращает B.LastOpenTime < A.LastOpenTime
```

<a id="sym-120266"></a>

## FChaosVDRecentFile::operator <

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDMiscSettings.h, строка 38 · function

```
bool FChaosVDRecentFile::operator <(const FChaosVDRecentFile & Other) const
```

Результат определяет оператор < для левого операнда LastOpenTime и правого операнда Other.LastOpenTime.

AST · строки 38–41

```
40 Возвращает LastOpenTime < Other.LastOpenTime
```

<a id="sym-120267"></a>

## FChaosVDRecentFile::operator ==

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDMiscSettings.h, строка 43 · function

```
bool FChaosVDRecentFile::operator ==(const FChaosVDRecentFile & Other) const
```

Результат определяет оператор == для левого операнда FileName и правого операнда Other.FileName.

AST · строки 43–46

```
45 Возвращает FileName == Other.FileName
```

<a id="sym-120268"></a>

## FChaosVDRecentFile::operator ==

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDMiscSettings.h, строка 48 · function

```
bool FChaosVDRecentFile::operator ==(const FString & OtherProjectName) const
```

Результат определяет оператор == для левого операнда FileName и правого операнда OtherProjectName.

AST · строки 48–51

```
50 Возвращает FileName == OtherProjectName
```

<a id="sym-120269"></a>

## FChaosDebugDrawColorsByState::GetColorFromState

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 12 · function

```
FColor FChaosDebugDrawColorsByState::GetColorFromState(EChaosVDObjectStateType State) const
```

AST · строки 12–27

```
14 Выбор ветви — switch (State)
16   Ветка EChaosVDObjectStateType::Sleeping
17     Возвращает SleepingColor
18   Ветка EChaosVDObjectStateType::Kinematic
19     Возвращает KinematicColor
20   Ветка EChaosVDObjectStateType::Static
21     Возвращает StaticColor
22   Ветка EChaosVDObjectStateType::Dynamic
23     Возвращает DynamicColor
24   Ветка default
25     Возвращает FColor::Purple
```

<a id="sym-120270"></a>

## FChaosParticleDataDebugDrawColors::GetColorForDataID

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 29 · function

```
FColor FChaosParticleDataDebugDrawColors::GetColorForDataID(EChaosVDParticleDataVisualizationFlags DataID,bool bIsSelected) const
```

AST · строки 29–36

```
31 Объявляет — constexpr float DefaultIntensityFactor = 0.6f;
32 Объявляет — constexpr float SelectedIntensityFactor = 1.0f;
33 Объявляет — const float IntensityFactor = bIsSelected ? SelectedIntensityFactor : DefaultIntensityFactor;
35 Возвращает (GetLinearColorForDataID(DataID) * IntensityFactor).ToFColorSRGB()
```

<a id="sym-120271"></a>

## FChaosParticleDataDebugDrawColors::GetLinearColorForDataID

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 38 · function

```
const FLinearColor & FChaosParticleDataDebugDrawColors::GetLinearColorForDataID(EChaosVDParticleDataVisualizationFlags DataID) const
```

Границы Ctags · строки 38–64

```
40 Объявляет — static FLinearColor InvalidColor = FColor::Purple;
41 Выбор ветви — switch (DataID)
43   Ветка EChaosVDParticleDataVisualizationFlags::Acceleration
44     Возвращает AccelerationColor
45   Ветка EChaosVDParticleDataVisualizationFlags::Velocity
46     Возвращает VelocityColor
47   Ветка EChaosVDParticleDataVisualizationFlags::AngularVelocity
48     Возвращает AngularVelocityColor
49   Ветка EChaosVDParticleDataVisualizationFlags::AngularAcceleration
50     Возвращает AngularAccelerationColor
51   Ветка EChaosVDParticleDataVisualizationFlags::LinearImpulse
52     Возвращает LinearImpulseColor
53   Ветка EChaosVDParticleDataVisualizationFlags::AngularImpulse
54     Возвращает AngularImpulseColor
55   Ветка EChaosVDParticleDataVisualizationFlags::ClusterConnectivityEdge
56     Возвращает ConnectivityDataColor
57   Ветка EChaosVDParticleDataVisualizationFlags::CenterOfMass
58     Возвращает CenterOfMassColor
59   Ветка EChaosVDParticleDataVisualizationFlags::None
60   Ветка EChaosVDParticleDataVisualizationFlags::DrawDataOnlyForSelectedParticle
61   Ветка default
62     Возвращает InvalidColor
```

<a id="sym-120272"></a>

## UChaosVDParticleVisualizationDebugDrawSettings::GetScaleFortDataID

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 66 · function

```
float UChaosVDParticleVisualizationDebugDrawSettings::GetScaleFortDataID(EChaosVDParticleDataVisualizationFlags DataID) const
```

AST · строки 66–89

```
68 Выбор ветви — switch (DataID)
70   Ветка EChaosVDParticleDataVisualizationFlags::Acceleration
71     Возвращает AccelerationScale
72   Ветка EChaosVDParticleDataVisualizationFlags::Velocity
73     Возвращает VelocityScale
74   Ветка EChaosVDParticleDataVisualizationFlags::AngularVelocity
75     Возвращает AngularVelocityScale
76   Ветка EChaosVDParticleDataVisualizationFlags::AngularAcceleration
77     Возвращает AngularAccelerationScale
78   Ветка EChaosVDParticleDataVisualizationFlags::LinearImpulse
79     Возвращает LinearImpulseScale
80   Ветка EChaosVDParticleDataVisualizationFlags::AngularImpulse
81     Возвращает AngularImpulseScale
82   Ветка EChaosVDParticleDataVisualizationFlags::ClusterConnectivityEdge
83   Ветка EChaosVDParticleDataVisualizationFlags::CenterOfMass
84   Ветка EChaosVDParticleDataVisualizationFlags::None
85   Ветка EChaosVDParticleDataVisualizationFlags::DrawDataOnlyForSelectedParticle
86   Ветка default
87     Возвращает 1.0f
```

<a id="sym-120273"></a>

## UChaosVDParticleVisualizationDebugDrawSettings::SetDataDebugDrawVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 91 · function

```
void UChaosVDParticleVisualizationDebugDrawSettings::SetDataDebugDrawVisualizationFlags(EChaosVDParticleDataVisualizationFlags Flags)
```

AST · строки 91–98

```
93 Если (UChaosVDParticleVisualizationDebugDrawSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationDebugDrawSettings>())
95   Записывает в Settings->ParticleDataVisualizationFlags значение static_cast<uint32>(Flags)
96   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-120274"></a>

## UChaosVDParticleVisualizationDebugDrawSettings::GetDataDebugDrawVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 100 · function

```
EChaosVDParticleDataVisualizationFlags UChaosVDParticleVisualizationDebugDrawSettings::GetDataDebugDrawVisualizationFlags()
```

AST · строки 100–108

```
102 Если (UChaosVDParticleVisualizationDebugDrawSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationDebugDrawSettings>())
104   Возвращает static_cast<EChaosVDParticleDataVisualizationFlags>(Settings->ParticleDataVisualizationFlags)
107 Возвращает EChaosVDParticleDataVisualizationFlags::None
```

<a id="sym-120275"></a>

## UChaosVDParticleVisualizationDebugDrawSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 110 · function

```
bool UChaosVDParticleVisualizationDebugDrawSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Возвращает результат Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI с аргументами Flag, ParticleDataVisualizationFlags, EChaosVDParticleDataVisualizationFlags::EnableDraw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(Flag, ParticleDataVisualizationFlags, EChaosVDParticleDataVisualizationFlags::EnableDraw)
```

<a id="sym-120276"></a>

## UChaosVDParticleVisualizationSettings::SetGeometryVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 115 · function

```
void UChaosVDParticleVisualizationSettings::SetGeometryVisualizationFlags(EChaosVDGeometryVisibilityFlags Flags)
```

AST · строки 115–122

```
117 Если (UChaosVDParticleVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationSettings>())
119   Записывает в Settings->GeometryVisibilityFlags значение static_cast<uint32>(Flags)
120   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-120277"></a>

## UChaosVDParticleVisualizationSettings::GetGeometryVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 124 · function

```
EChaosVDGeometryVisibilityFlags UChaosVDParticleVisualizationSettings::GetGeometryVisualizationFlags()
```

AST · строки 124–132

```
126 Если (UChaosVDParticleVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationSettings>())
128   Возвращает static_cast<EChaosVDGeometryVisibilityFlags>(Settings->GeometryVisibilityFlags)
131 Возвращает EChaosVDGeometryVisibilityFlags::None
```

<a id="sym-120278"></a>

## FChaosDebugDrawColorsByShapeType::GetColorFromShapeType

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 134 · function

```
FColor FChaosDebugDrawColorsByShapeType::GetColorFromShapeType(Chaos::EImplicitObjectType ShapeType) const
```

AST · строки 134–161

```
136 Выбор ветви — switch(ShapeType)
138   Ветка Chaos::ImplicitObjectType::Sphere
139     Возвращает SimpleTypeColor
140   Ветка Chaos::ImplicitObjectType::Box
141     Возвращает SimpleTypeColor
142   Ветка Chaos::ImplicitObjectType::Plane
143     Возвращает SimpleTypeColor
144   Ветка Chaos::ImplicitObjectType::Capsule
145     Возвращает SimpleTypeColor
146   Ветка Chaos::ImplicitObjectType::TaperedCylinder
147     Возвращает SimpleTypeColor
148   Ветка Chaos::ImplicitObjectType::Cylinder
149     Возвращает SimpleTypeColor
150   Ветка Chaos::ImplicitObjectType::Convex
151     Возвращает ConvexColor
152   Ветка Chaos::ImplicitObjectType::HeightField
153     Возвращает HeightFieldColor
154   Ветка Chaos::ImplicitObjectType::TriangleMesh
155     Возвращает TriangleMeshColor
156   Ветка Chaos::ImplicitObjectType::LevelSet
157     Возвращает LevelSetColor
158   Ветка default
159     Возвращает FColor::Purple
```

<a id="sym-120279"></a>

## FChaosDebugDrawColorsByClientServer::GetColorFromState

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 163 · function

```
FColor FChaosDebugDrawColorsByClientServer::GetColorFromState(bool bIsServer,EChaosVDObjectStateType State) const
```

AST · строки 163–182

```
165 Если (State == EChaosVDObjectStateType::Uninitialized)
167   Возвращает FColor::Purple
170 Объявляет — constexpr float IntensityFactor = 1.0f / static_cast<float>(EChaosVDObjectStateType::Count);
173 Если (State == EChaosVDObjectStateType::Static)
176   Объявляет — constexpr float StaticStateIntensity = IntensityFactor * (static_cast<float>(EChaosVDObjectStateType::Sleeping) * 0.6f);
177   Возвращает GetColorAtIntensity(bIsServer ? ServerBaseColor : ClientBaseColor, StaticStateIntensity)
180 Объявляет — const float Intensity = IntensityFactor * static_cast<float>(State);
181 Возвращает GetColorAtIntensity(bIsServer ? ServerBaseColor : ClientBaseColor, Intensity)
```

<a id="sym-120280"></a>

## FChaosDebugDrawColorsByClientServer::GetColorAtIntensity

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.cpp, строка 184 · function

```
FColor FChaosDebugDrawColorsByClientServer::GetColorAtIntensity(const FColor & InColor,float Intensity) const
```

AST · строки 184–187

```
186 Возвращает (FLinearColor(InColor) * Intensity).ToFColor(true)
```

<a id="sym-120281"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 50 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDParticleDataVisualizationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-120282"></a>

## FChaosDebugDrawColorsByShapeType::GetColorFromShapeType

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 79 · prototype

```
FColor FChaosDebugDrawColorsByShapeType::GetColorFromShapeType(Chaos::EImplicitObjectType ShapeType) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120278)

<a id="sym-120283"></a>

## FChaosDebugDrawColorsByClientServer::GetColorFromState

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 96 · prototype

```
FColor FChaosDebugDrawColorsByClientServer::GetColorFromState(bool bIsServer,EChaosVDObjectStateType State) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120279)

<a id="sym-120284"></a>

## FChaosDebugDrawColorsByClientServer::GetColorAtIntensity

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 97 · prototype

```
FColor FChaosDebugDrawColorsByClientServer::GetColorAtIntensity(const FColor & InColor,float Intensity) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120280)

<a id="sym-120285"></a>

## FChaosDebugDrawColorsByState::GetColorFromState

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 135 · prototype

```
FColor FChaosDebugDrawColorsByState::GetColorFromState(EChaosVDObjectStateType State) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120269)

<a id="sym-120286"></a>

## FChaosParticleDataDebugDrawColors::GetColorForDataID

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 175 · prototype

```
FColor FChaosParticleDataDebugDrawColors::GetColorForDataID(EChaosVDParticleDataVisualizationFlags DataID,bool bIsSelected=false) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120270)

<a id="sym-120287"></a>

## FChaosParticleDataDebugDrawColors::GetLinearColorForDataID

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 176 · prototype

```
const FLinearColor & FChaosParticleDataDebugDrawColors::GetLinearColorForDataID(EChaosVDParticleDataVisualizationFlags DataID) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120271)

<a id="sym-120288"></a>

## Chaos::VisualDebugger::ParticleDataUnitsStrings::GetUnitByID

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 188 · function

```
FString Chaos::VisualDebugger::ParticleDataUnitsStrings::GetUnitByID(EChaosVDParticleDataVisualizationFlags DataID)
```

AST · строки 188–212

```
190 Выбор ветви — switch (DataID)
192   Ветка EChaosVDParticleDataVisualizationFlags::Velocity
193     Возвращает Velocity
194   Ветка EChaosVDParticleDataVisualizationFlags::AngularVelocity
195     Возвращает AngularVelocity
196   Ветка EChaosVDParticleDataVisualizationFlags::Acceleration
197     Возвращает Acceleration
198   Ветка EChaosVDParticleDataVisualizationFlags::AngularAcceleration
199     Возвращает AngularAcceleration
200   Ветка EChaosVDParticleDataVisualizationFlags::LinearImpulse
201     Возвращает LinearImpulse
202   Ветка EChaosVDParticleDataVisualizationFlags::AngularImpulse
203     Возвращает AngularImpulse
205   Ветка EChaosVDParticleDataVisualizationFlags::None
206   Ветка EChaosVDParticleDataVisualizationFlags::ClusterConnectivityEdge
207   Ветка EChaosVDParticleDataVisualizationFlags::CenterOfMass
208   Ветка EChaosVDParticleDataVisualizationFlags::DrawDataOnlyForSelectedParticle
209   Ветка default
210     Возвращает TEXT("")
```

<a id="sym-120289"></a>

## UChaosVDParticleVisualizationDebugDrawSettings::GetScaleFortDataID

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 286 · prototype

```
float UChaosVDParticleVisualizationDebugDrawSettings::GetScaleFortDataID(EChaosVDParticleDataVisualizationFlags DataID) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120272)

<a id="sym-120290"></a>

## UChaosVDParticleVisualizationDebugDrawSettings::SetDataDebugDrawVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 288 · prototype

```
void UChaosVDParticleVisualizationDebugDrawSettings::SetDataDebugDrawVisualizationFlags(EChaosVDParticleDataVisualizationFlags Flags)
```

[Разбор связанной реализации](symbols-0121.md#sym-120273)

<a id="sym-120291"></a>

## UChaosVDParticleVisualizationDebugDrawSettings::GetDataDebugDrawVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 290 · prototype

```
EChaosVDParticleDataVisualizationFlags UChaosVDParticleVisualizationDebugDrawSettings::GetDataDebugDrawVisualizationFlags()
```

[Разбор связанной реализации](symbols-0121.md#sym-120274)

<a id="sym-120292"></a>

## UChaosVDParticleVisualizationDebugDrawSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 292 · prototype

```
bool UChaosVDParticleVisualizationDebugDrawSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0121.md#sym-120275)

<a id="sym-120293"></a>

## UChaosVDParticleVisualizationSettings::SetGeometryVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 306 · prototype

```
void UChaosVDParticleVisualizationSettings::SetGeometryVisualizationFlags(EChaosVDGeometryVisibilityFlags Flags)
```

[Разбор связанной реализации](symbols-0121.md#sym-120276)

<a id="sym-120294"></a>

## UChaosVDParticleVisualizationSettings::GetGeometryVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDParticleVisualizationSettings.h, строка 307 · prototype

```
EChaosVDGeometryVisibilityFlags UChaosVDParticleVisualizationSettings::GetGeometryVisualizationFlags()
```

[Разбор связанной реализации](symbols-0121.md#sym-120277)

<a id="sym-120295"></a>

## UChaosVDSceneQueriesVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDSceneQueryVisualizationSettings.cpp, строка 11 · function

```
void UChaosVDSceneQueriesVisualizationSettings::SetDataVisualizationFlags(EChaosVDSceneQueryVisualizationFlags NewFlags)
```

AST · строки 11–18

```
13 Если (UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>())
15   Записывает в Settings->GlobalSceneQueriesVisualizationFlags значение static_cast<uint32>(NewFlags)
16   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-120296"></a>

## UChaosVDSceneQueriesVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDSceneQueryVisualizationSettings.cpp, строка 20 · function

```
EChaosVDSceneQueryVisualizationFlags UChaosVDSceneQueriesVisualizationSettings::GetDataVisualizationFlags()
```

AST · строки 20–28

```
22 Если (UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>())
24   Возвращает static_cast<EChaosVDSceneQueryVisualizationFlags>(Settings->GlobalSceneQueriesVisualizationFlags)
27 Возвращает EChaosVDSceneQueryVisualizationFlags::None
```

<a id="sym-120297"></a>

## UChaosVDSceneQueriesVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDSceneQueryVisualizationSettings.cpp, строка 30 · function

```
bool UChaosVDSceneQueriesVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Возвращает результат Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI с аргументами Flag, GlobalSceneQueriesVisualizationFlags, EChaosVDSceneQueryVisualizationFlags::EnableDraw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(Flag, GlobalSceneQueriesVisualizationFlags, EChaosVDSceneQueryVisualizationFlags::EnableDraw)
```

<a id="sym-120298"></a>

## ENUM_CLASS_FLAGS

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDSceneQueryVisualizationSettings.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(EChaosVDSceneQueryVisualizationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-120299"></a>

## UChaosVDSceneQueriesVisualizationSettings::SetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDSceneQueryVisualizationSettings.h, строка 43 · prototype

```
void UChaosVDSceneQueriesVisualizationSettings::SetDataVisualizationFlags(EChaosVDSceneQueryVisualizationFlags NewFlags)
```

[Разбор связанной реализации](symbols-0121.md#sym-120295)

<a id="sym-120300"></a>

## UChaosVDSceneQueriesVisualizationSettings::GetDataVisualizationFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDSceneQueryVisualizationSettings.h, строка 44 · prototype

```
EChaosVDSceneQueryVisualizationFlags UChaosVDSceneQueriesVisualizationSettings::GetDataVisualizationFlags()
```

[Разбор связанной реализации](symbols-0121.md#sym-120296)

<a id="sym-120301"></a>

## UChaosVDSceneQueriesVisualizationSettings::CanVisualizationFlagBeChangedByUI

Plugins/ChaosVD/Source/ChaosVD/Private/Settings/ChaosVDSceneQueryVisualizationSettings.h, строка 46 · prototype

```
bool UChaosVDSceneQueriesVisualizationSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0121.md#sym-120297)

<a id="sym-120302"></a>

## UChaosVDCustomIconDataStorageFactory::RegisterQueries

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDCustomIconDataStorageFactory.cpp, строка 15 · function

```
void UChaosVDCustomIconDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 15–39

```
17 Вызывает Super::RegisterQueries(DataStorage)
19 Объявляет — using namespace UE::Editor::DataStorage::Queries;
21 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add icon override column to Particle"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo) { if (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FChaosVDBaseSceneObject::StaticStruct())) { FChaosVDBaseSceneObject* SceneObject = static_cast<FChaosVDBaseSceneObject*>(RawObject.Object); Context.AddColumn(Row, FTypedElementIconOverrideColumn{ .IconName = SceneObject->GetIconName() }); } }) .Where() .All<FTypedElementSyncFromWorldTag, FChaosVDObjectDataTag>() .None<FTypedElementIconOverrideColumn>() .Compile())
```

<a id="sym-120303"></a>

## UChaosVDCustomIconDataStorageFactory::RegisterQueries::__anon08225f110102

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDCustomIconDataStorageFactory.cpp, строка 27 · function

```
UChaosVDCustomIconDataStorageFactory::RegisterQueries::__anon08225f110102(IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo)
```

Лямбда AST · строки 27–34

```
26 Захват лямбды — []
28 Если (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FChaosVDBaseSceneObject::StaticStruct()))
30   Объявляет — FChaosVDBaseSceneObject* SceneObject = static_cast<FChaosVDBaseSceneObject*>(RawObject.Object);
32   Вызывает Context.AddColumn(Row, FTypedElementIconOverrideColumn{ .IconName = SceneObject->GetIconName() })
```

<a id="sym-120304"></a>

## UChaosVDCustomIconDataStorageFactory::~UChaosVDCustomIconDataStorageFactory

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDCustomIconDataStorageFactory.h, строка 16 · prototype

```
UChaosVDCustomIconDataStorageFactory::~UChaosVDCustomIconDataStorageFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-120305"></a>

## UChaosVDCustomIconDataStorageFactory::RegisterQueries

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDCustomIconDataStorageFactory.h, строка 18 · prototype

```
void UChaosVDCustomIconDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0121.md#sym-120302)

<a id="sym-120306"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterQueries

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.cpp, строка 20 · function

```
void UChaosVDDataStorageVisibilityQueries::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 20–27

```
22 Вызывает Super::RegisterQueries(DataStorage)
24 Вызывает RegisterParticleAddVisibilityColumn(DataStorage)
25 Вызывает RegisterParticleVisibilityToColumnQuery(DataStorage)
26 Вызывает RegisterVisibilityColumnToParticleQuery(DataStorage)
```

<a id="sym-120307"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterParticleAddVisibilityColumn

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.cpp, строка 29 · function

```
void UChaosVDDataStorageVisibilityQueries::RegisterParticleAddVisibilityColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 29–51

```
31 Объявляет — using namespace UE::Editor::DataStorage::Queries;
33 Вызывает DataStorage.RegisterQuery( Select( TEXT("Particle Visibility Object to New Column"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo) { if (RawObject.Object && TypeInfo.TypeInfo == FChaosVDSceneParticle::StaticStruct()) { FChaosVDSceneParticle* Particle = static_cast<FChaosVDSceneParticle*>(RawObject.Object); Context.AddColumn(Row, FVisibleInEditorColumn{ .bIsVisibleInEditor = Particle->IsVisible() }); } }) .Where() .All<FChaosVDObjectDataTag, FTypedElementSyncFromWorldTag>() .None<FVisibleInEditorColumn>() .Compile() )
```

<a id="sym-120308"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterParticleAddVisibilityColumn::__anon8dbb9d1b0102

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.cpp, строка 38 · function

```
UChaosVDDataStorageVisibilityQueries::RegisterParticleAddVisibilityColumn::__anon8dbb9d1b0102(IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo)
```

Лямбда AST · строки 38–45

```
37 Захват лямбды — []
39 Если (RawObject.Object && TypeInfo.TypeInfo == FChaosVDSceneParticle::StaticStruct())
41   Объявляет — FChaosVDSceneParticle* Particle = static_cast<FChaosVDSceneParticle*>(RawObject.Object);
43   Вызывает Context.AddColumn(Row, FVisibleInEditorColumn{ .bIsVisibleInEditor = Particle->IsVisible() })
```

<a id="sym-120309"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterParticleVisibilityToColumnQuery

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.cpp, строка 53 · function

```
void UChaosVDDataStorageVisibilityQueries::RegisterParticleVisibilityToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 53–74

```
55 Объявляет — using namespace UE::Editor::DataStorage::Queries;
57 Вызывает DataStorage.RegisterQuery( Select( TEXT("Particle Visibility Object to Column"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FVisibleInEditorColumn& VisibilityColumn) { if (RawObject.Object && TypeInfo.TypeInfo == FChaosVDSceneParticle::StaticStruct()) { FChaosVDSceneParticle* Particle = static_cast<FChaosVDSceneParticle*>(RawObject.Object); VisibilityColumn.bIsVisibleInEditor = Particle->IsVisible(); } }) .Where() .All<FChaosVDObjectDataTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-120310"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterParticleVisibilityToColumnQuery::__anon8dbb9d1b0202

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.cpp, строка 62 · function

```
UChaosVDDataStorageVisibilityQueries::RegisterParticleVisibilityToColumnQuery::__anon8dbb9d1b0202(IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FVisibleInEditorColumn& VisibilityColumn)
```

Лямбда AST · строки 62–69

```
61 Захват лямбды — []
63 Если (RawObject.Object && TypeInfo.TypeInfo == FChaosVDSceneParticle::StaticStruct())
65   Объявляет — FChaosVDSceneParticle* Particle = static_cast<FChaosVDSceneParticle*>(RawObject.Object);
67   Записывает в VisibilityColumn.bIsVisibleInEditor значение Particle->IsVisible()
```

<a id="sym-120311"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterVisibilityColumnToParticleQuery

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.cpp, строка 76 · function

```
void UChaosVDDataStorageVisibilityQueries::RegisterVisibilityColumnToParticleQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 76–122

```
78 Объявляет — using namespace UE::Editor::DataStorage::Queries;
80 Операция — struct FSetParticleVisibilityCommand { void operator()() { if (bIsVisible) { Particle->RemoveHiddenFlag(EChaosVDHideParticleFlags::HiddenBySceneOutliner); } else { Particle->AddHiddenFlag(EChaosVDHideParticleFlags::HiddenBySceneOutliner); } Particle->UpdateGeometryComponentsVisibility(EChaosVDParticleVisibilityUpdateFlags::DirtyScene); } FChaosVDSceneParticle* Particle; bool bIsVisible; }
99 Вызывает DataStorage.RegisterQuery( Select( TEXT("Particle Visibility Column to Object"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, const FVisibleInEditorColumn& VisibilityColumn) { if (RawObject.Object && TypeInfo.TypeInfo == FChaosVDSceneParticle::StaticStruct()) { FChaosVDSceneParticle* Particle = static_cast<FChaosVDSceneParticle*>(RawObject.Object); Context.PushCommand(FSetParticleVisibilityCommand { .Particle = Particle, .bIsVisible = VisibilityColumn.bIsVisibleInEditor }); } }) .Where() .All<FChaosVDObjectDataTag, FVisibilityChangedTag>() .Compile() )
```

<a id="sym-120312"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterVisibilityColumnToParticleQuery::FSetParticleVisibilityCommand::operator ()

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.cpp, строка 82 · function

```
void UChaosVDDataStorageVisibilityQueries::RegisterVisibilityColumnToParticleQuery::FSetParticleVisibilityCommand::operator ()()
```

AST · строки 82–94

```
84 Если (bIsVisible)
86   Вызывает Particle->RemoveHiddenFlag(EChaosVDHideParticleFlags::HiddenBySceneOutliner)
88 Иначе
90   Вызывает Particle->AddHiddenFlag(EChaosVDHideParticleFlags::HiddenBySceneOutliner)
93 Вызывает Particle->UpdateGeometryComponentsVisibility(EChaosVDParticleVisibilityUpdateFlags::DirtyScene)
```

<a id="sym-120313"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterVisibilityColumnToParticleQuery::__anon8dbb9d1b0302

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.cpp, строка 104 · function

```
UChaosVDDataStorageVisibilityQueries::RegisterVisibilityColumnToParticleQuery::__anon8dbb9d1b0302(IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, const FVisibleInEditorColumn& VisibilityColumn)
```

Лямбда AST · строки 104–117

```
103 Захват лямбды — []
105 Если (RawObject.Object && TypeInfo.TypeInfo == FChaosVDSceneParticle::StaticStruct())
107   Объявляет — FChaosVDSceneParticle* Particle = static_cast<FChaosVDSceneParticle*>(RawObject.Object);
109   Вызывает Context.PushCommand(FSetParticleVisibilityCommand { .Particle = Particle, .bIsVisible = VisibilityColumn.bIsVisibleInEditor })
```

<a id="sym-120314"></a>

## UChaosVDDataStorageVisibilityQueries::~UChaosVDDataStorageVisibilityQueries

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.h, строка 14 · prototype

```
UChaosVDDataStorageVisibilityQueries::~UChaosVDDataStorageVisibilityQueries()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-120315"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterQueries

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.h, строка 16 · prototype

```
void UChaosVDDataStorageVisibilityQueries::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0121.md#sym-120306)

<a id="sym-120316"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterParticleAddVisibilityColumn

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.h, строка 23 · prototype

```
void UChaosVDDataStorageVisibilityQueries::RegisterParticleAddVisibilityColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120307)

Комментарий исходника

```
Adds the Visibility columns to new actors that do not have one already.
```

<a id="sym-120317"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterParticleVisibilityToColumnQuery

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.h, строка 28 · prototype

```
void UChaosVDDataStorageVisibilityQueries::RegisterParticleVisibilityToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120309)

Комментарий исходника

```
Takes the visibility set on an actor and copies it to the Data Storage if they differ.
```

<a id="sym-120318"></a>

## UChaosVDDataStorageVisibilityQueries::RegisterVisibilityColumnToParticleQuery

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDDataStorageVisibilityQueries.h, строка 33 · prototype

```
void UChaosVDDataStorageVisibilityQueries::RegisterVisibilityColumnToParticleQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120311)

Комментарий исходника

```
Takes the visibility stored in the Data Storage and copies it to the actor's visibility if the FTypedElementSyncBackToWorldTag
has been set and the visibility differ.
```

<a id="sym-120319"></a>

## Chaos::VD::ParentDataStorageUtils::Private::UpdateParentData

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.cpp, строка 26 · function

```
void Chaos::VD::ParentDataStorageUtils::Private::UpdateParentData(ICoreProvider & DataStorage,IQueryContext & Context,FChaosVDTableRowParentColumn & RowParentColumn,RowHandle ItemRowHandle,RowHandle NewParentRowHandle)
```

AST · строки 26–47

```
28 Если (DataStorage.IsRowAvailable(NewParentRowHandle))
30   Если (RowParentColumn.ParentObject != NewParentRowHandle)
32     Если (FChaosVDTableRowParentColumn* OldParentData = DataStorage.GetColumn<FChaosVDTableRowParentColumn>(RowParentColumn.ParentObject))
34       Вызывает OldParentData->ChildrenSet.Remove(ItemRowHandle)
35       Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(RowParentColumn.ParentObject)
38     Записывает в RowParentColumn.ParentObject значение NewParentRowHandle
40     Если (FChaosVDTableRowParentColumn* ParentData = DataStorage.GetColumn<FChaosVDTableRowParentColumn>(NewParentRowHandle))
42       Вызывает ParentData->ChildrenSet.Emplace(NewParentRowHandle)
43       Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(NewParentRowHandle)
```

<a id="sym-120320"></a>

## UChaosVDParentDataStorageFactory::RegisterQueries

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.cpp, строка 50 · function

```
void UChaosVDParentDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 50–67

```
52 Вызывает Super::RegisterQueries(DataStorage)
54 Записывает в DefaultRootObjectForCVDActors значение MakeShared<FChaosVDBaseSceneObject>()
56 Вызывает DefaultRootObjectForCVDActors->SetDisplayName(TEXT("Chaos Visual Debugger"))
57 Вызывает DefaultRootObjectForCVDActors->SetIconName(TEXT("ChaosVisualDebugger"))
59 Вызывает DefaultRootObjectForCVDActors->SetTedsRowHandle(Chaos::VD::TedsUtils::AddObjectToDataStorage(DefaultRootObjectForCVDActors.Get()))
61 Вызывает Chaos::VD::TedsUtils::AddColumnToObject<FTypedElementFromCVDWorldTag>(DefaultRootObjectForCVDActors.Get())
62 Вызывает Chaos::VD::TedsUtils::AddColumnToObject<FChaosVDObjectDataTag>(DefaultRootObjectForCVDActors.Get())
63 Вызывает Chaos::VD::TedsUtils::AddColumnToObject<FChaosVDTableRowParentColumn>(DefaultRootObjectForCVDActors.Get())
65 Вызывает RegisterAddParentColumn(DataStorage)
66 Вызывает RegisterUpdateOrRemoveParentColumn(DataStorage)
```

<a id="sym-120321"></a>

## UChaosVDParentDataStorageFactory::RegisterAddParentColumn

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.cpp, строка 69 · function

```
void UChaosVDParentDataStorageFactory::RegisterAddParentColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 69–101

```
71 Объявляет — using namespace UE::Editor::DataStorage::Queries;
73 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add parent column to actor"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [&DataStorage, DefaultRoot = DefaultRootObjectForCVDActors](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Actor) { if (AActor* CVDActor = Cast<AActor>(Actor.Object)) { if (DefaultRoot) { if (FChaosVDTableRowParentColumn* ParentData = DataStorage.GetColumn<FChaosVDTableRowParentColumn>(DefaultRoot->GetTedsRowHandle())) { FChaosVDTableRowParentColumn ParentColumn; ParentColumn.ParentObject = DefaultRoot->GetTedsRowHandle(); FMapKeyView IdKey = FMapKeyView(CVDActor); RowHandle ActorRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey); ParentData->ChildrenSet.Emplace(ActorRow); Context.AddColumn(Row, MoveTemp(ParentColumn)); } } } }) .Where() .All<FTypedElementSyncFromWorldTag, FTypedElementActorTag, FTypedElementFromCVDWorldTag>() .None<FChaosVDTableRowParentColumn>() .Compile())
```

<a id="sym-120322"></a>

## UChaosVDParentDataStorageFactory::RegisterAddParentColumn::__anon47f13dd70102

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.cpp, строка 79 · function

```
UChaosVDParentDataStorageFactory::RegisterAddParentColumn::__anon47f13dd70102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Actor)
```

Лямбда AST · строки 79–96

```
78 Захват лямбды — [&DataStorage, DefaultRoot = DefaultRootObjectForCVDActors]
80 Если (AActor* CVDActor = Cast<AActor>(Actor.Object))
82   Если (DefaultRoot)
84     Если (FChaosVDTableRowParentColumn* ParentData = DataStorage.GetColumn<FChaosVDTableRowParentColumn>(DefaultRoot->GetTedsRowHandle()))
86       Объявляет — FChaosVDTableRowParentColumn ParentColumn;
87       Записывает в ParentColumn.ParentObject значение DefaultRoot->GetTedsRowHandle()
89       Объявляет — FMapKeyView IdKey = FMapKeyView(CVDActor);
90       Объявляет — RowHandle ActorRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey);
91       Вызывает ParentData->ChildrenSet.Emplace(ActorRow)
92       Вызывает Context.AddColumn(Row, MoveTemp(ParentColumn))
```

<a id="sym-120323"></a>

## UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.cpp, строка 103 · function

```
void UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 103–180

```
105 Объявляет — using namespace UE::Editor::DataStorage::Queries;
106 Объявляет — using namespace Chaos::VD::ParentDataStorageUtils::Private;
108 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync Particle's parent to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [&DataStorage](IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FChaosVDTableRowParentColumn& ParentColumn) { if (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FChaosVDBaseSceneObject::StaticStruct())) { FChaosVDBaseSceneObject* Particle = static_cast<FChaosVDBaseSceneObject*>(RawObject.Object); RowHandle NewParentRowHandle = InvalidRowHandle; if (TSharedPtr<FChaosVDBaseSceneObject> NewParentSceneObject = Particle->GetParent().Pin()) { NewParentRowHandle = NewParentSceneObject->GetTedsRowHandle(); } else if (AChaosVDSolverInfoActor* NewParentActor = Cast<AChaosVDSolverInfoActor>(Particle->GetParentActor())) { FMapKeyView IdKey = FMapKeyView(NewParentActor); NewParentRowHandle = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey); } UpdateParentData(DataStorage, Context, ParentColumn, Row, NewParentRowHandle); } }) .Where() .All<FTypedElementFromCVDWorldTag, FTypedElementSyncFromWorldTag>() .Compile())
137 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync actor's parent to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [&DataStorage](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Actor, FChaosVDTableRowParentColumn& Parent) { if (AActor* ActorPtr = Cast<AActor>(Actor.Object)) { RowHandle NewParentRowHandle = InvalidRowHandle; if (AActor* ParentActor = ActorPtr->GetAttachParentActor()) { FMapKeyView IdKey = FMapKeyView(ParentActor); NewParentRowHandle = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey); } UpdateParentData(DataStorage, Context, Parent, Row, NewParentRowHandle); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile())
161 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove Row From Parent Data"), FObserver::OnRemove<FTypedElementLabelColumn>().SetExecutionMode(EExecutionMode::GameThread), [&DataStorage](IQueryContext& Context, RowHandle Row) { if (FChaosVDTableRowParentColumn* ParentData = DataStorage.GetColumn<FChaosVDTableRowParentColumn>(Row)) { if (FChaosVDTableRowParentColumn* OldParentData = DataStorage.GetColumn<FChaosVDTableRowParentColumn>(ParentData->ParentObject)) { OldParentData->ChildrenSet.Remove(Row); Context.AddColumns<FTypedElementSyncBackToWorldTag>(ParentData->ParentObject); Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row); } } }) .Where() .All<FTypedElementFromCVDWorldTag>() .Compile())
```

<a id="sym-120324"></a>

## UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn::__anon47f13dd70202

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.cpp, строка 114 · function

```
UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn::__anon47f13dd70202(IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FChaosVDTableRowParentColumn& ParentColumn)
```

Лямбда AST · строки 114–132

```
113 Захват лямбды — [&DataStorage]
115 Если (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FChaosVDBaseSceneObject::StaticStruct()))
117   Объявляет — FChaosVDBaseSceneObject* Particle = static_cast<FChaosVDBaseSceneObject*>(RawObject.Object);
119   Объявляет — RowHandle NewParentRowHandle = InvalidRowHandle;
120   Если (TSharedPtr<FChaosVDBaseSceneObject> NewParentSceneObject = Particle->GetParent().Pin())
122     Записывает в NewParentRowHandle значение NewParentSceneObject->GetTedsRowHandle()
124   Иначе
124     Если (AChaosVDSolverInfoActor* NewParentActor = Cast<AChaosVDSolverInfoActor>(Particle->GetParentActor()))
126       Объявляет — FMapKeyView IdKey = FMapKeyView(NewParentActor);
127       Записывает в NewParentRowHandle значение Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey)
130   Вызывает UpdateParentData(DataStorage, Context, ParentColumn, Row, NewParentRowHandle)
```

<a id="sym-120325"></a>

## UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn::__anon47f13dd70302

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.cpp, строка 143 · function

```
UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn::__anon47f13dd70302(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Actor, FChaosVDTableRowParentColumn& Parent)
```

Лямбда AST · строки 143–156

```
142 Захват лямбды — [&DataStorage]
144 Если (AActor* ActorPtr = Cast<AActor>(Actor.Object))
146   Объявляет — RowHandle NewParentRowHandle = InvalidRowHandle;
148   Если (AActor* ParentActor = ActorPtr->GetAttachParentActor())
150     Объявляет — FMapKeyView IdKey = FMapKeyView(ParentActor);
151     Записывает в NewParentRowHandle значение Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, IdKey)
154   Вызывает UpdateParentData(DataStorage, Context, Parent, Row, NewParentRowHandle)
```

<a id="sym-120326"></a>

## UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn::__anon47f13dd70402

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.cpp, строка 166 · function

```
UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn::__anon47f13dd70402(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 166–176

```
165 Захват лямбды — [&DataStorage]
167 Если (FChaosVDTableRowParentColumn* ParentData = DataStorage.GetColumn<FChaosVDTableRowParentColumn>(Row))
169   Если (FChaosVDTableRowParentColumn* OldParentData = DataStorage.GetColumn<FChaosVDTableRowParentColumn>(ParentData->ParentObject))
171     Вызывает OldParentData->ChildrenSet.Remove(Row)
172     Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(ParentData->ParentObject)
173     Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row)
```

<a id="sym-120327"></a>

## UChaosVDParentDataStorageFactory::~UChaosVDParentDataStorageFactory

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.h, строка 31 · prototype

```
UChaosVDParentDataStorageFactory::~UChaosVDParentDataStorageFactory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-120328"></a>

## UChaosVDParentDataStorageFactory::RegisterQueries

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.h, строка 33 · prototype

```
void UChaosVDParentDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0121.md#sym-120320)

<a id="sym-120329"></a>

## UChaosVDParentDataStorageFactory::RegisterAddParentColumn

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.h, строка 40 · prototype

```
void UChaosVDParentDataStorageFactory::RegisterAddParentColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120321)

Комментарий исходника

```
Checks rows with actors that don't have a parent column yet if one needs to be added whenever
the row is marked for updates.
```

<a id="sym-120330"></a>

## UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParentDataStorageFactory.h, строка 45 · prototype

```
void UChaosVDParentDataStorageFactory::RegisterUpdateOrRemoveParentColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120323)

Комментарий исходника

```
Updates the parent column with the parent from the actor or removes it if there's no parent associated
with the actor anymore.
```

<a id="sym-120331"></a>

## UChaosVDParticleEditorDataFactory::RegisterTables

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParticleEditorDataFactory.cpp, строка 25 · function

```
void UChaosVDParticleEditorDataFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::ICompatibilityProvider & DataStorageCompatibility)
```

AST · строки 25–58

```
27 Вызывает Super::RegisterTables(DataStorage, DataStorageCompatibility)
29 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
30 Если (!ensure(Registry))
32   Завершает вызов без значения
35 Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
37 Вызывает Registry->RegisterElementType<FStructTypedElementData, true>(NAME_CVD_StructDataElement)
38 Вызывает Registry->RegisterElementInterface<ITypedElementSelectionInterface>(NAME_CVD_StructDataElement, NewObject<UChaosVDSelectionInterface>())
39 Вызывает Registry->RegisterElementInterface<ITedsTypedElementBridgeInterface>(NAME_CVD_StructDataElement, NewObject<UChaosVDTedsTypedElementBridgeInterface>())
41 Объявляет — using namespace UE::Editor::DataStorage;
43 Объявляет — TableHandle ObjectTable = DataStorage.RegisterTable < FChaosVDObjectDataTag, FTypedElementFromCVDWorldTag, FTypedElementLabelColumn, FTypedElementLabelHashColumn, FVisibleInEditorColumn, FChaosVDTableRowParentColumn, FChaosVDActiveObjectTag >( FName("CVD_SceneObjectDataTable"), FTableRegistrationOptions{ .SourceTable = DataStorage.FindTable(FName("Editor_StandardExternalObjectTable")) });
51 Объявляет — TableHandle ActorTable = DataStorage.RegisterTable <FChaosVDObjectDataTag, FTypedElementFromCVDWorldTag, FVisibleInEditorColumn, FChaosVDTableRowParentColumn, FChaosVDActiveObjectTag>( FName("CVD_ActorDataTable"), FTableRegistrationOptions{ .SourceTable = DataStorage.FindTable(FName("Editor_StandardActorTable")) });
56 Вызывает DataStorageCompatibility.RegisterTypeTableAssociation(FChaosVDBaseSceneObject::StaticStruct(), ObjectTable)
57 Вызывает DataStorageCompatibility.RegisterTypeTableAssociation(AChaosVDSolverInfoActor::StaticClass(), ActorTable)
```

<a id="sym-120332"></a>

## UChaosVDParticleEditorDataFactory::RegisterQueries

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParticleEditorDataFactory.cpp, строка 60 · function

```
void UChaosVDParticleEditorDataFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 60–119

```
62 Вызывает Super::RegisterQueries(DataStorage)
64 Объявляет — using namespace UE::Editor::DataStorage::Queries;
65 Объявляет — using namespace UE::Editor::DataStorage;
67 Вызывает DataStorage.RegisterQuery( Select( TEXT("Generate TypedElement Handle for ChaosVDDataObject"), FObserver::OnAdd<FChaosVDObjectDataTag>(), [](IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo) { if (RawObject.Object) { // Note: Templated AcquireTypedElementHandleForStruct<T> call to CreateTypedElementDataForStructData<T> // implicitly determines the type from T // Therefore it is necessary to explicitly downcast to FChaosVDSceneParticle so that the StructDataType::StaticStruct() // resolves the correct type info. if (TypeInfo.TypeInfo->IsChildOf(FChaosVDSceneParticle::StaticStruct())) { FChaosVDSceneParticle* Particle = static_cast<FChaosVDSceneParticle*>(RawObject.Object); const bool bAllowCreate = true; FTypedElementHandle Handle = Chaos::VD::TypedElementDataUtil::AcquireTypedElementHandleForStruct(Particle, bAllowCreate); Context.AddColumn(Row, Compatibility::FTypedElementColumn { .Handle = MoveTemp(Handle) }); } } }) .Compile())
93 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync particle name to label"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FTypedElementLabelColumn& Label, FTypedElementLabelHashColumn& LabelHash) { if (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FChaosVDBaseSceneObject::StaticStruct())) { FChaosVDBaseSceneObject* SceneObject = static_cast<FChaosVDBaseSceneObject*>(RawObject.Object); const FString& LabelRef = SceneObject->GetDisplayNameRef(); uint64 ObjectLabelHash = CityHash64(reinterpret_cast<const char*>(*LabelRef), LabelRef.Len() * sizeof(**LabelRef)); if (LabelHash.LabelHash != ObjectLabelHash) { FString Name = SceneObject->GetDisplayName(); LabelHash.LabelHash = ObjectLabelHash; Label.Label = MoveTemp(Name); Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row); } } }) .Where() .All<FChaosVDObjectDataTag, FTypedElementSyncFromWorldTag>() .Compile())
```

<a id="sym-120333"></a>

## UChaosVDParticleEditorDataFactory::RegisterQueries::__anon7bcb5df30102

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParticleEditorDataFactory.cpp, строка 72 · function

```
UChaosVDParticleEditorDataFactory::RegisterQueries::__anon7bcb5df30102(IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo)
```

Лямбда AST · строки 72–90

```
71 Захват лямбды — []
73 Если (RawObject.Object)
79   Если (TypeInfo.TypeInfo->IsChildOf(FChaosVDSceneParticle::StaticStruct()))
81     Объявляет — FChaosVDSceneParticle* Particle = static_cast<FChaosVDSceneParticle*>(RawObject.Object);
82     Объявляет — const bool bAllowCreate = true;
83     Объявляет — FTypedElementHandle Handle = Chaos::VD::TypedElementDataUtil::AcquireTypedElementHandleForStruct(Particle, bAllowCreate);
84     Вызывает Context.AddColumn(Row, Compatibility::FTypedElementColumn { .Handle = MoveTemp(Handle) })
```

<a id="sym-120334"></a>

## UChaosVDParticleEditorDataFactory::RegisterQueries::__anon7bcb5df30202

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParticleEditorDataFactory.cpp, строка 100 · function

```
UChaosVDParticleEditorDataFactory::RegisterQueries::__anon7bcb5df30202(IQueryContext& Context, RowHandle Row, const FTypedElementExternalObjectColumn& RawObject, const FTypedElementScriptStructTypeInfoColumn& TypeInfo, FTypedElementLabelColumn& Label, FTypedElementLabelHashColumn& LabelHash)
```

Лямбда AST · строки 100–115

```
98 Захват лямбды — []
101 Если (RawObject.Object && TypeInfo.TypeInfo->IsChildOf(FChaosVDBaseSceneObject::StaticStruct()))
103   Объявляет — FChaosVDBaseSceneObject* SceneObject = static_cast<FChaosVDBaseSceneObject*>(RawObject.Object);
104   Объявляет — const FString& LabelRef = SceneObject->GetDisplayNameRef();
106   Объявляет — uint64 ObjectLabelHash = CityHash64(reinterpret_cast<const char*>(*LabelRef), LabelRef.Len() * sizeof(**LabelRef));
107   Если (LabelHash.LabelHash != ObjectLabelHash)
109     Объявляет — FString Name = SceneObject->GetDisplayName();
110     Записывает в LabelHash.LabelHash значение ObjectLabelHash
111     Записывает в Label.Label значение MoveTemp(Name)
112     Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row)
```

<a id="sym-120335"></a>

## UChaosVDParticleEditorDataFactory::~UChaosVDParticleEditorDataFactory

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParticleEditorDataFactory.h, строка 46 · prototype

```
UChaosVDParticleEditorDataFactory::~UChaosVDParticleEditorDataFactory()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-120336"></a>

## UChaosVDParticleEditorDataFactory::RegisterTables

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParticleEditorDataFactory.h, строка 48 · prototype

```
void UChaosVDParticleEditorDataFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::ICompatibilityProvider & DataStorageCompatibility)
```

[Разбор связанной реализации](symbols-0121.md#sym-120331)

<a id="sym-120337"></a>

## UChaosVDParticleEditorDataFactory::RegisterQueries

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDParticleEditorDataFactory.h, строка 49 · prototype

```
void UChaosVDParticleEditorDataFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0121.md#sym-120332)

<a id="sym-120338"></a>

## UChaosVDTedsTypedElementBridgeInterface::GetRowHandle

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDSelectionInterface.cpp, строка 10 · function

```
FTedsRowHandle UChaosVDTedsTypedElementBridgeInterface::GetRowHandle(const FTypedElementHandle & InElementHandle) const
```

AST · строки 10–19

```
12 Объявляет — const FChaosVDSceneParticle* Particle = Chaos::VD::TypedElementDataUtil::GetStructDataFromTypedElementHandle<FChaosVDSceneParticle>(InElementHandle);
13 Если (Particle)
15   Возвращает FTedsRowHandle(Particle->GetTedsRowHandle())
18 Возвращает FTedsRowHandle()
```

<a id="sym-120339"></a>

## Chaos::VD::TypedElementDataUtil::UE_DEFINE_TYPED_ELEMENT_DATA_RTTI

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDStructTypedElementData.cpp, строка 11 · prototype

```
Chaos::VD::TypedElementDataUtil::UE_DEFINE_TYPED_ELEMENT_DATA_RTTI(FStructTypedElementData)
```

[Одноимённые определения макроса](macros.md#macro-1936)

<a id="sym-120340"></a>

## Chaos::VD::TypedElementDataUtil::FStructTypedElementData::GetDataAsStructScope

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDStructTypedElementData.cpp, строка 15 · function

```
TSharedPtr<FStructOnScope> Chaos::VD::TypedElementDataUtil::FStructTypedElementData::GetDataAsStructScope() const
```

AST · строки 15–23

```
17 Если (TypeInfo && RawData)
19   Возвращает MakeShared<FStructOnScope>(TypeInfo, static_cast<uint8*>(RawData))
22 Возвращает nullptr
```

<a id="sym-120341"></a>

## Chaos::VD::TypedElementDataUtil::DestroyTypedElementHandleForStruct

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDStructTypedElementData.cpp, строка 25 · function

```
void Chaos::VD::TypedElementDataUtil::DestroyTypedElementHandleForStruct(void * InElementData)
```

AST · строки 25–40

```
27 Объявляет — TTypedElementOwner<FStructTypedElementData> EditorElement = GCVDTypedStructDataElementOwnerStore.UnregisterElementOwner(InElementData);
28 Если (!EditorElement)
30   Завершает вызов без значения
33 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
34 Если (!Registry)
36   Завершает вызов без значения
39 Вызывает Registry->DestroyElement(EditorElement)
```

<a id="sym-120342"></a>

## Chaos::VD::TypedElementDataUtil::GetStructOnScopeDataFromTypedElementHandle

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDStructTypedElementData.cpp, строка 42 · function

```
TSharedPtr<FStructOnScope> Chaos::VD::TypedElementDataUtil::GetStructOnScopeDataFromTypedElementHandle(const FTypedElementHandle & InHandle,const bool bSilent)
```

AST · строки 42–46

```
44 Объявляет — const FStructTypedElementData* StructElement = InHandle.GetData<FStructTypedElementData>(bSilent);
45 Возвращает StructElement ? StructElement->GetDataAsStructScope() : nullptr
```

<a id="sym-120343"></a>

## Chaos::VD::TypedElementDataUtil::CleanUpTypedElementStore

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDStructTypedElementData.cpp, строка 48 · function

```
void Chaos::VD::TypedElementDataUtil::CleanUpTypedElementStore()
```

AST · строки 48–68

```
50 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
52 Объявляет — auto DestroyElement = [Registry](TTypedElementOwner<FStructTypedElementData>&& EditorElement) { if (Registry) { Registry->DestroyElement(EditorElement); } else { EditorElement.Private_DestroyNoRef(); } };
64 Вызывает GCVDTypedStructDataElementOwnerStore.UnregisterElementOwners([](const TTypedElementOwner<FStructTypedElementData>& EditorElementDestroyElement) { return true; }, DestroyElement)
```

<a id="sym-120344"></a>

## Chaos::VD::TypedElementDataUtil::CleanUpTypedElementStore::__anon78f381150102

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDStructTypedElementData.cpp, строка 53 · function

```
Chaos::VD::TypedElementDataUtil::CleanUpTypedElementStore::__anon78f381150102(TTypedElementOwner<FStructTypedElementData>&& EditorElement)
```

Лямбда AST · строки 53–62

```
52 Захват лямбды — [Registry]
54 Если (Registry)
56   Вызывает Registry->DestroyElement(EditorElement)
58 Иначе
60   Вызывает EditorElement.Private_DestroyNoRef()
```

<a id="sym-120345"></a>

## Chaos::VD::TypedElementDataUtil::CleanUpTypedElementStore::__anon78f381150202

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDStructTypedElementData.cpp, строка 65 · function

```
Chaos::VD::TypedElementDataUtil::CleanUpTypedElementStore::__anon78f381150202(const TTypedElementOwner<FStructTypedElementData>& EditorElementDestroyElement)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает true
```

<a id="sym-120346"></a>

## Chaos::VD::TedsUtils::AddColumnToObject

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDTedsUtils.h, строка 12 · function

```
void Chaos::VD::TedsUtils::AddColumnToObject(ObjectType * Object)
```

AST · строки 12–27

```
14 Объявляет — using namespace UE::Editor::DataStorage;
16 Если (const ICompatibilityProvider* Compatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
18   Объявляет — RowHandle Row = Compatibility->FindRowWithCompatibleObject(Object);
19   Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
21     Если (DataStorage->IsRowAvailable(Row))
23       Вызывает DataStorage->AddColumn<ColumnType>(Row)
```

<a id="sym-120347"></a>

## Chaos::VD::TedsUtils::AddColumnToHandle

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDTedsUtils.h, строка 30 · function

```
void Chaos::VD::TedsUtils::AddColumnToHandle(UE::Editor::DataStorage::RowHandle Handle)
```

AST · строки 30–41

```
32 Объявляет — using namespace UE::Editor::DataStorage;
34 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
36   Если (DataStorage->IsRowAvailable(Handle))
38     Вызывает DataStorage->AddColumn<ColumnType>(Handle)
```

<a id="sym-120348"></a>

## Chaos::VD::TedsUtils::BatchAddOrRemoveColumn

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDTedsUtils.h, строка 44 · function

```
void Chaos::VD::TedsUtils::BatchAddOrRemoveColumn(TConstArrayView<UE::Editor::DataStorage::RowHandle> Rows)
```

AST · строки 44–52

```
46 Объявляет — using namespace UE::Editor::DataStorage;
48 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
50   Вызывает DataStorage->BatchAddRemoveColumns(Rows, { ColumnType::StaticStruct(), 1}, {})
```

<a id="sym-120349"></a>

## Chaos::VD::TedsUtils::RemoveColumnToHandle

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDTedsUtils.h, строка 55 · function

```
void Chaos::VD::TedsUtils::RemoveColumnToHandle(UE::Editor::DataStorage::RowHandle Handle)
```

AST · строки 55–66

```
57 Объявляет — using namespace UE::Editor::DataStorage;
59 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
61   Если (DataStorage->IsRowAvailable(Handle))
63     Вызывает DataStorage->RemoveColumn<ColumnType>(Handle)
```

<a id="sym-120350"></a>

## Chaos::VD::TedsUtils::RemoveColumnFromObject

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDTedsUtils.h, строка 69 · function

```
void Chaos::VD::TedsUtils::RemoveColumnFromObject(ObjectType * Object)
```

AST · строки 69–85

```
71 Объявляет — using namespace UE::Editor::DataStorage;
73 Если (const ICompatibilityProvider* Compatibility = GetDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
75   Объявляет — RowHandle Row = Compatibility->FindRowWithCompatibleObject(Object);
77   Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
79     Если (DataStorage->IsRowAvailable(Row))
81       Вызывает DataStorage->RemoveColumn<ColumnType>(Row)
```

<a id="sym-120351"></a>

## Chaos::VD::TedsUtils::AddObjectToDataStorage

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDTedsUtils.h, строка 88 · function

```
UE::Editor::DataStorage::RowHandle Chaos::VD::TedsUtils::AddObjectToDataStorage(ObjectType * Object,UE::Editor::DataStorage::ICoreProvider * DataStorageInterface,UE::Editor::DataStorage::ICompatibilityProvider * DataStorageCompatibility)
```

AST · строки 88–99

```
92 Объявляет — using namespace UE::Editor::DataStorage;
93 Если (DataStorageCompatibility != nullptr && DataStorageInterface != nullptr)
95   Возвращает DataStorageCompatibility->AddCompatibleObject(Object)
98 Возвращает InvalidRowHandle
```

<a id="sym-120352"></a>

## Chaos::VD::TedsUtils::AddObjectToDataStorage

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDTedsUtils.h, строка 102 · function

```
UE::Editor::DataStorage::RowHandle Chaos::VD::TedsUtils::AddObjectToDataStorage(ObjectType * Object)
```

AST · строки 102–109

```
104 Объявляет — using namespace UE::Editor::DataStorage;
105 Объявляет — ICoreProvider* DataStorageInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
106 Объявляет — ICompatibilityProvider* DataStorageCompatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
108 Возвращает AddObjectToDataStorage(Object, DataStorageInterface, DataStorageCompatibility)
```

<a id="sym-120353"></a>

## Chaos::VD::TedsUtils::RemoveObjectToFromDataStorage

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDTedsUtils.h, строка 112 · function

```
void Chaos::VD::TedsUtils::RemoveObjectToFromDataStorage(ObjectType * Object,UE::Editor::DataStorage::ICompatibilityProvider * DataStorageCompatibility)
```

AST · строки 112–118

```
114 Если (DataStorageCompatibility != nullptr)
116   Вызывает DataStorageCompatibility->RemoveCompatibleObject(Object)
```

<a id="sym-120354"></a>

## Chaos::VD::TedsUtils::RemoveObjectToFromDataStorage

Plugins/ChaosVD/Source/ChaosVD/Private/TEDS/ChaosVDTedsUtils.h, строка 121 · function

```
void Chaos::VD::TedsUtils::RemoveObjectToFromDataStorage(ObjectType * Object)
```

AST · строки 121–126

```
123 Объявляет — using namespace UE::Editor::DataStorage;
124 Объявляет — ICompatibilityProvider* DataStorageCompatibility = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName);
125 Вызывает RemoveObjectToFromDataStorage(Object, DataStorageCompatibility)
```

<a id="sym-120355"></a>

## FChaosVDSceneQueryBrowserTab::~FChaosVDSceneQueryBrowserTab

Plugins/ChaosVD/Source/ChaosVD/Private/TabSpawers/ChaosVDSceneQueryBrowserTab.cpp, строка 12 · function

```
FChaosVDSceneQueryBrowserTab::~FChaosVDSceneQueryBrowserTab()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-120356"></a>

## FChaosVDSceneQueryBrowserTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/TabSpawers/ChaosVDSceneQueryBrowserTab.cpp, строка 16 · function

```
TSharedRef<SDockTab> FChaosVDSceneQueryBrowserTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 16–41

```
18 Объявляет — TSharedRef<SDockTab> SceneQueryBrowserTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .Label(LOCTEXT("SceneQueryBrowserTab", "Scene Query Browser")) .ToolTipText(LOCTEXT("SceneQueryBrowserTabTabTip", "Shows all recorded scene queries for the current frame, and allows you to select them or play then in order"));
24 Если (const TSharedPtr<SChaosVDMainTab> MainTabPtr = OwningTabWidget.Pin())
26   Вызывает SceneQueryBrowserTab->SetContent ( SAssignNew(SceneQueryBrowser, SChaosVDSceneQueryBrowser, GetChaosVDScene(), MainTabPtr->GetEditorModeManager().AsWeak()) )
31 Иначе
33   Вызывает SceneQueryBrowserTab->SetContent(GenerateErrorWidget())
36 Вызывает SceneQueryBrowserTab->SetTabIcon(FChaosVDStyle::Get().GetBrush("SceneQueriesInspectorIcon"))
38 Вызывает HandleTabSpawned(SceneQueryBrowserTab)
40 Возвращает SceneQueryBrowserTab
```

<a id="sym-120357"></a>

## FChaosVDSceneQueryBrowserTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/TabSpawers/ChaosVDSceneQueryBrowserTab.cpp, строка 43 · function

```
void FChaosVDSceneQueryBrowserTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

Передаёт управление FChaosVDTabSpawnerBase::HandleTabClosed с аргументами InTabClosed. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает FChaosVDTabSpawnerBase::HandleTabClosed(InTabClosed)
```

<a id="sym-120358"></a>

## FChaosVDSceneQueryBrowserTab::FChaosVDSceneQueryBrowserTab

Plugins/ChaosVD/Source/ChaosVD/Private/TabSpawers/ChaosVDSceneQueryBrowserTab.h, строка 14 · function

```
FChaosVDSceneQueryBrowserTab::FChaosVDSceneQueryBrowserTab(const FName & InTabID,const TSharedPtr<FTabManager> & InTabManager,const TWeakPtr<SChaosVDMainTab> & InOwningTabWidget)
```

AST · строки 14–17

```
15 Инициализирует — : FChaosVDTabSpawnerBase(InTabID, InTabManager, InOwningTabWidget)
16 Пустое тело функции.
```

<a id="sym-120359"></a>

## FChaosVDSceneQueryBrowserTab::HandleTabSpawnRequest

Plugins/ChaosVD/Source/ChaosVD/Private/TabSpawers/ChaosVDSceneQueryBrowserTab.h, строка 20 · prototype

```
TSharedRef<SDockTab> FChaosVDSceneQueryBrowserTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0121.md#sym-120356)

<a id="sym-120360"></a>

## FChaosVDSceneQueryBrowserTab::HandleTabClosed

Plugins/ChaosVD/Source/ChaosVD/Private/TabSpawers/ChaosVDSceneQueryBrowserTab.h, строка 21 · prototype

```
void FChaosVDSceneQueryBrowserTab::HandleTabClosed(TSharedRef<SDockTab> InTabClosed)
```

[Разбор связанной реализации](symbols-0121.md#sym-120357)

<a id="sym-120361"></a>

## FChaosVDSceneQueryBrowserTab::GetSceneQueryDataInspectorInstance

Plugins/ChaosVD/Source/ChaosVD/Private/TabSpawers/ChaosVDSceneQueryBrowserTab.h, строка 23 · function

```
TWeakPtr<SChaosVDSceneQueryBrowser> FChaosVDSceneQueryBrowserTab::GetSceneQueryDataInspectorInstance() const
```

AST · строки 23–23

```
23 Возвращает SceneQueryBrowser
```

<a id="sym-120362"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Tell

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 16 · function

```
int64 Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Tell()
```

AST · строки 16–19

```
18 Возвращает ContainerFileHandle->Tell() - DataOffset
```

<a id="sym-120363"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Seek

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 21 · function

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Seek(int64 NewPosition)
```

AST · строки 21–29

```
23 Если (NewPosition >= DataOffset && NewPosition <= (DataOffset + DataSize))
25   Возвращает ensure(ContainerFileHandle->Seek(DataOffset + NewPosition))
28 Возвращает ensure(false)
```

<a id="sym-120364"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::SeekFromEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 31 · function

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd)
```

AST · строки 31–43

```
33 Вызывает check(NewPositionRelativeToEnd <= 0)
34 Объявляет — const int64 EndOfFilePos = DataOffset + DataSize;
36 Объявляет — const int64 NewPosition = EndOfFilePos + NewPositionRelativeToEnd;
37 Если (NewPosition >= DataOffset && NewPosition <= (DataOffset + DataSize))
39   Возвращает ensure(ContainerFileHandle->Seek(NewPosition))
42 Возвращает ensure(false)
```

<a id="sym-120365"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Read

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 45 · function

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 45–48

```
47 Возвращает ensure(ContainerFileHandle->Read(Destination, BytesToRead))
```

<a id="sym-120366"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::ReadAt

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 50 · function

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 50–53

```
52 Возвращает ensure(ContainerFileHandle->ReadAt(Destination, BytesToRead, Offset + DataOffset))
```

<a id="sym-120367"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Write

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 55 · function

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 55–58

```
57 Возвращает ensureMsgf(false, TEXT("Not Supported"))
```

<a id="sym-120368"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Flush

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 60 · function

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Flush(const bool bFullFlush)
```

AST · строки 60–63

```
62 Возвращает ensureMsgf(false, TEXT("Not Supported"))
```

<a id="sym-120369"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Truncate

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 65 · function

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Truncate(int64 NewSize)
```

AST · строки 65–68

```
67 Возвращает ensureMsgf(false, TEXT("Not Supported"))
```

<a id="sym-120370"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Size

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 70 · function

```
int64 Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Size()
```

AST · строки 70–73

```
72 Возвращает DataSize
```

<a id="sym-120371"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::FInnerFileHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 75 · function

```
Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::FInnerFileHandle(const FString & InContainerFilePath,int64 DataOffset,int64 DataSize)
```

AST · строки 75–86

```
76 Инициализирует — : ContainerFileHandle(nullptr) , DataOffset(DataOffset) , DataSize(DataSize)
80 Объявляет — IPlatformFile& FileSystem = IPlatformFile::GetPlatformPhysical();
81 Записывает в ContainerFileHandle значение TUniquePtr<IFileHandle>(FileSystem.OpenRead(*InContainerFilePath))
82 Если (ContainerFileHandle)
84   Вызывает ContainerFileHandle->Seek(DataOffset)
```

<a id="sym-120372"></a>

## Chaos::VisualDebugger::CombinedTraceFile::CombineFiles

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 88 · function

```
bool Chaos::VisualDebugger::CombinedTraceFile::CombineFiles(const TArray<TUniquePtr<IFileHandle>> & InFileHandlesToCombine,const FString & InCombinedFilePathName)
```

AST с фрагментами · строки 88–189

```
90 Объявляет — TUniquePtr<IFileHandle> CombinedFileHandle = nullptr;
92 Если (InFileHandlesToCombine.Num() == 0)
94   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to combine files because an empty file handles array was provided.")
95   Возвращает false
98 Объявляет — IPlatformFile& FileSystem = IPlatformFile::GetPlatformPhysical();
100 Если (FileSystem.FileExists(*InCombinedFilePathName))
102   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to combine files because an the target file name already exists.")
103   Возвращает false
106 Объявляет — IFileManager& FileManager = IFileManager::Get();
108 Объявляет — FArchive* FileWriter = FileManager.CreateFileWriter(*InCombinedFilePathName);
110 Если (!FileWriter)
112   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to combine files because there was an error while creating the target file.")
113   Возвращает false
116 Объявляет — constexpr float AmountOfWork = 1.0f;
117 Объявляет — const float CombiningFilesPercentagePerElement = 1.0f / static_cast<float>(InFileHandlesToCombine.Num());
119 Объявляет — FScopedSlowTask CombiningOpenRecordingsTask(AmountOfWork, NSLOCTEXT("ChaosVisualDebugger", "CombiningFilesMessage", "Combining Open Recordings ..."));
120 Вызывает CombiningOpenRecordingsTask.MakeDialog()
122 Вызывает FChaosVDArchiveHeader::Current().Serialize(*FileWriter)
124 Объявляет — int64 FileTableHeaderPos = FileWriter->Tell();
126 Объявляет — FFileTableHeader EmptyHeaderPlaceholder;
127 Операция — *FileWriter << EmptyHeaderPlaceholder
130 Объявляет — FFileTable FileTable;
131 Перебор — for (const TUniquePtr<IFileHandle>& FileHandle : InFileHandlesToCombine)
133   Объявляет — FScopedSlowTask ProcessingFileForCombiningTask(AmountOfWork, NSLOCTEXT("ChaosVisualDebugger", "ProcessingFileForCombiningTaskMessage", "Processing file ..."));
134   Вызывает CombiningOpenRecordingsTask.MakeDialog()
136   Объявляет — FFileEntry FileEntry;
137   Записывает в FileEntry.Size значение FileHandle->Size()
138   Записывает в FileEntry.StartPos значение FileWriter->Tell()
140   Вызывает FileTable.Files.Emplace(FileEntry)
142   Объявляет — constexpr int32 ReportProgressAfterReadSize = PLATFORM_FILE_WRITER_BUFFER_SIZE * 10;
143   Объявляет — constexpr float ProcessingFileMinProgressAmount = 1.0f / static_cast<float>(ReportProgressAfterReadSize);
145   Объявляет — constexpr int32 MaxChunkSize = PLATFORM_FILE_WRITER_BUFFER_SIZE;
146   Объявляет — TArray<uint8, TInlineAllocator<MaxChunkSize>> ChunkToCopy;
147   Объявляет — int64 DataRemaining = FileEntry.Size;
149   Вызывает FileHandle->Seek(0)
151   Цикл с условием — while (DataRemaining > 0)
153     Объявляет — int32 DataSizeToRead = MaxChunkSize;
154     Если (MaxChunkSize > DataRemaining)
156       Записывает в DataSizeToRead значение static_cast<int32>(DataRemaining)
159     Вызывает ChunkToCopy.SetNum(DataSizeToRead)
161     Вызывает FileHandle->Read(ChunkToCopy.GetData(), DataSizeToRead)
162     Вызывает FileWriter->Serialize(ChunkToCopy.GetData(), DataSizeToRead)
164     Обновляет DataRemaining операцией -= с DataSizeToRead
166     Объявляет — const int64 DataProcessedSoFar = FileEntry.Size - DataRemaining;
167     Если (DataProcessedSoFar % ReportProgressAfterReadSize == 0)
169       Вызывает ProcessingFileForCombiningTask.EnterProgressFrame(ProcessingFileMinProgressAmount)
173   Вызывает CombiningOpenRecordingsTask.EnterProgressFrame(CombiningFilesPercentagePerElement)
176 Объявляет — FFileTableHeader FileHeader;
177 Записывает в FileHeader.FileTablePos значение FileWriter->Tell()
179 Операция — *FileWriter << FileTable
183 Вызывает FileWriter->Seek(FileTableHeaderPos)
184 Операция — *FileWriter << FileHeader
186 Вызывает FileWriter->Close()
188 Возвращает true
```

<a id="sym-120373"></a>

## Chaos::VisualDebugger::CombinedTraceFile::GetInnerFileHandles

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.cpp, строка 191 · function

```
TArray<TUniquePtr<IFileHandle>> Chaos::VisualDebugger::CombinedTraceFile::GetInnerFileHandles(const FString & InContainerFilePath)
```

AST · строки 191–238

```
193 Объявляет — TArray<TUniquePtr<IFileHandle>> FileHandles;
194 Объявляет — IPlatformFile& FileSystem = IPlatformFile::GetPlatformPhysical();
196 Объявляет — IFileHandle* ContainerFileHandle = FileSystem.OpenRead(*InContainerFilePath);
197 Если (!ensure(ContainerFileHandle))
199   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to read combined trace file. There was an error trying to open the file for read | File path [%ls].", *InContainerFilePath)
200   Возвращает FileHandles
203 Объявляет — FArchiveFileReaderGeneric FileReader(ContainerFileHandle, *InContainerFilePath, ContainerFileHandle->Size());
205 Вызывает FChaosVDArchiveHeader::Current().Serialize(FileReader)
207 Объявляет — FFileTableHeader FileTableHeader;
208 Операция — FileReader << FileTableHeader
210 Если (FileTableHeader.FileTablePos == 0)
212   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to read combined trace file. The serialized file table header is not valid | File path [%ls].", *InContainerFilePath)
213   Возвращает FileHandles
216 Вызывает FileReader.Seek(FileTableHeader.FileTablePos)
218 Объявляет — FFileTable FileTable;
219 Операция — FileReader << FileTable
221 Перебор — for (const FFileEntry& FileEntry : FileTable.Files)
223   Объявляет — TUniquePtr<FInnerFileHandle> PackedDataFileHandle = MakeUnique<FInnerFileHandle>(InContainerFilePath, FileEntry.StartPos, FileEntry.Size);
224   Если (ensure(PackedDataFileHandle->IsValidHandle()))
226     Вызывает FileHandles.Emplace(MoveTemp(PackedDataFileHandle))
228   Иначе
230     Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to create a inner file handle for. there was an error trying to open the file for read | Combined file path [%ls].", *InContainerFilePath)
235 Вызывает FileReader.Close()
237 Возвращает MoveTemp(FileHandles)
```

<a id="sym-120374"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Tell

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 15 · prototype

```
int64 Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Tell()
```

[Разбор связанной реализации](symbols-0121.md#sym-120362)

<a id="sym-120375"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Seek

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 16 · prototype

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Seek(int64 NewPosition)
```

[Разбор связанной реализации](symbols-0121.md#sym-120363)

<a id="sym-120376"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::SeekFromEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 17 · prototype

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

[Разбор связанной реализации](symbols-0121.md#sym-120364)

<a id="sym-120377"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Read

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 18 · prototype

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

[Разбор связанной реализации](symbols-0121.md#sym-120365)

<a id="sym-120378"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::ReadAt

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 19 · prototype

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

[Разбор связанной реализации](symbols-0121.md#sym-120366)

<a id="sym-120379"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Write

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 20 · prototype

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

[Разбор связанной реализации](symbols-0121.md#sym-120367)

<a id="sym-120380"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Flush

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 21 · prototype

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Flush(const bool bFullFlush=false)
```

[Разбор связанной реализации](symbols-0121.md#sym-120368)

<a id="sym-120381"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Truncate

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 22 · prototype

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Truncate(int64 NewSize)
```

[Разбор связанной реализации](symbols-0121.md#sym-120369)

<a id="sym-120382"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Size

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 23 · prototype

```
int64 Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::Size()
```

[Разбор связанной реализации](symbols-0121.md#sym-120370)

<a id="sym-120383"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::FInnerFileHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 25 · prototype

```
Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::FInnerFileHandle(const FString & InContainerFilePath,int64 DataOffset,int64 DataSize)
```

[Разбор связанной реализации](symbols-0121.md#sym-120371)

<a id="sym-120384"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::IsValidHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 27 · function

```
bool Chaos::VisualDebugger::CombinedTraceFile::FInnerFileHandle::IsValidHandle() const
```

Возвращает результат ContainerFileHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает ContainerFileHandle.IsValid()
```

<a id="sym-120385"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FFileEntry::Serialize

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 43 · function

```
void Chaos::VisualDebugger::CombinedTraceFile::FFileEntry::Serialize(FArchive & Ar)
```

AST · строки 43–47

```
45 Операция — Ar << StartPos
46 Операция — Ar << Size
```

<a id="sym-120386"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FFileTable::Serialize

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 54 · function

```
void Chaos::VisualDebugger::CombinedTraceFile::FFileTable::Serialize(FArchive & Ar)
```

AST · строки 54–57

```
56 Операция — Ar << Files
```

<a id="sym-120387"></a>

## Chaos::VisualDebugger::CombinedTraceFile::FFileTableHeader::Serialize

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 64 · function

```
void Chaos::VisualDebugger::CombinedTraceFile::FFileTableHeader::Serialize(FArchive & Ar)
```

AST · строки 64–67

```
66 Операция — Ar << FileTablePos
```

<a id="sym-120388"></a>

## Chaos::VisualDebugger::CombinedTraceFile::operator <<

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 70 · function

```
FArchive & Chaos::VisualDebugger::CombinedTraceFile::operator <<(FArchive & Ar,FFileTableHeader & Data)
```

Границы Ctags · строки 70–74

```
72 Вызывает Data.Serialize(Ar)
73 Возвращает Ar
```

<a id="sym-120389"></a>

## Chaos::VisualDebugger::CombinedTraceFile::operator <<

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 76 · function

```
FArchive & Chaos::VisualDebugger::CombinedTraceFile::operator <<(FArchive & Ar,FFileTable & Data)
```

Границы Ctags · строки 76–80

```
78 Вызывает Data.Serialize(Ar)
79 Возвращает Ar
```

<a id="sym-120390"></a>

## Chaos::VisualDebugger::CombinedTraceFile::operator <<

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 82 · function

```
FArchive & Chaos::VisualDebugger::CombinedTraceFile::operator <<(FArchive & Ar,FFileEntry & Data)
```

Границы Ctags · строки 82–86

```
84 Вызывает Data.Serialize(Ar)
85 Возвращает Ar
```

<a id="sym-120391"></a>

## Chaos::VisualDebugger::CombinedTraceFile::CombineFiles

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 94 · prototype

```
bool Chaos::VisualDebugger::CombinedTraceFile::CombineFiles(const TArray<TUniquePtr<IFileHandle>> & InFileHandlesToCombine,const FString & InCombinedFilePathName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120372)

Комментарий исходника

```
Takes an array of file handles and creates a new file that contains all their data, but that can be accessive as indivitual files later on
@param InFileHandlesToCombine File handles to get the data to combine from
@param InCombinedFilePathName Desired file path name for the generated file
@return true if successful
```

<a id="sym-120392"></a>

## Chaos::VisualDebugger::CombinedTraceFile::GetInnerFileHandles

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDCombinedTraceFile.h, строка 101 · prototype

```
TArray<TUniquePtr<IFileHandle>> Chaos::VisualDebugger::CombinedTraceFile::GetInnerFileHandles(const FString & InContainerFilePath)
```

[Разбор связанной реализации](symbols-0121.md#sym-120373)

Комментарий исходника

```
Take a file path to a combined CVD recording file, and returns file handles for the individual files inside it
@param InContainerFilePath File path name to the combined CVD file
@return Unique file handles for each one of the files that were combined
```

<a id="sym-120393"></a>

## FChaosVDTraceAnalyzer::OnAnalysisBegin

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.cpp, строка 12 · function

```
void FChaosVDTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 12–39

```
14 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
15 Вызывает Builder.RouteEvent(RouteId_ChaosVDParticleDestroyed, "ChaosVDLogger", "ChaosVDParticleDestroyed")
17 Вызывает Builder.RouteEvent(RouteId_ChaosVDSolverFrameStart, "ChaosVDLogger", "ChaosVDSolverFrameStart")
18 Вызывает Builder.RouteEvent(RouteId_ChaosVDSolverFrameEnd, "ChaosVDLogger", "ChaosVDSolverFrameEnd")
20 Вызывает Builder.RouteEvent(RouteId_ChaosVDSolverStepStart, "ChaosVDLogger", "ChaosVDSolverStepStart")
21 Вызывает Builder.RouteEvent(RouteId_ChaosVDSolverStepEnd, "ChaosVDLogger", "ChaosVDSolverStepEnd")
23 Вызывает Builder.RouteEvent(RouteId_ChaosVDBinaryDataStart, "ChaosVDLogger", "ChaosVDBinaryDataStart")
24 Вызывает Builder.RouteEvent(RouteId_ChaosVDBinaryDataContent, "ChaosVDLogger", "ChaosVDBinaryDataContent")
25 Вызывает Builder.RouteEvent(RouteId_ChaosVDBinaryDataEnd, "ChaosVDLogger", "ChaosVDBinaryDataEnd")
26 Вызывает Builder.RouteEvent(RouteId_ChaosVDSolverSimulationSpace, "ChaosVDLogger", "ChaosVDSolverSimulationSpace")
28 Вызывает Builder.RouteEvent(RouteId_ChaosVDNetworkTickOffset, "ChaosVDLogger", "ChaosVDNetworkTickOffset")
29 Вызывает Builder.RouteEvent(RouteId_ChaosVDRolledBackDataID, "ChaosVDLogger", "ChaosVDRolledBackDataID")
30 Вызывает Builder.RouteEvent(RouteId_ChaosVDUsesAutoRTFM, "ChaosVDLogger", "ChaosVDUsesAutoRTFM")
32 Вызывает Builder.RouteEvent(RouteId_ChaosVDMiscHeaderData, "ChaosVDLogger", "ChaosVDMiscHeaderData")
34 Вызывает Builder.RouteEvent(RouteId_BeginFrame, "Misc", "BeginFrame")
35 Вызывает Builder.RouteEvent(RouteId_EndFrame, "Misc", "EndFrame")
37 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
38 Вызывает ChaosVDTraceProvider->CreateRecordingInstanceForSession(Session.GetName())
```

<a id="sym-120394"></a>

## FChaosVDTraceAnalyzer::OnAnalysisEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.cpp, строка 41 · function

```
void FChaosVDTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 41–46

```
43 Вызывает ChaosVDTraceProvider->HandleAnalysisComplete()
45 Вызывает OnAnalysisComplete().Broadcast()
```

<a id="sym-120395"></a>

## FChaosVDTraceAnalyzer::PushSimulatedSolverTrackForGTData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.cpp, строка 48 · function

```
void FChaosVDTraceAnalyzer::PushSimulatedSolverTrackForGTData(const UE::Trace::IAnalyzer::FOnEventContext & Context,const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 48–91

```
50 Объявляет — FChaosVDSolverFrameData NewSimulatedSolverFrameData;
52 Объявляет — int32 CurrentGTTrackID = ChaosVDTraceProvider->GetCurrentGameThreadTrackID();
53 Если (CurrentGTTrackID == INDEX_NONE)
55   Записывает в CurrentGTTrackID значение ChaosVDTraceProvider->RemapSolverID(0)
56   Вызывает ChaosVDTraceProvider->SetCurrentGameThreadTrackID(CurrentGTTrackID)
59 Записывает в NewSimulatedSolverFrameData.SolverID значение CurrentGTTrackID
60 Записывает в NewSimulatedSolverFrameData.FrameCycle значение EventData.GetValue<uint64>("Cycle")
61 Записывает в NewSimulatedSolverFrameData.bIsKeyFrame значение true
62 Записывает в NewSimulatedSolverFrameData.bIsResimulated значение false
63 Записывает в NewSimulatedSolverFrameData.StartTime значение Context.EventTime.AsSeconds(NewSimulatedSolverFrameData.FrameCycle)
65 Объявляет — static FString GeneratedStageName = TEXT("Stage 0");
66 Записывает в NewSimulatedSolverFrameData.SolverSteps.AddDefaulted_GetRef().StepName значение GeneratedStageName
68 Объявляет — TSharedPtr<FChaosVDGameFrameData> NewGameFrameData = MakeShared<FChaosVDGameFrameData>();
69 Записывает в NewSimulatedSolverFrameData.GetCustomData().GetOrAddDefaultData<FChaosVDGameFrameDataWrapper>()->FrameData значение NewGameFrameData
71 Если (TSharedPtr<FChaosVDGameFrameDataWrapperContext> FrameDataContext = NewGameFrameData->GetCustomDataHandler().GetOrAddDefaultData<FChaosVDGameFrameDataWrapperContext>())
73   Перебор — for (const TPair<int32, int32>& RemappedID : ChaosVDTraceProvider->RemappedSolversIDs)
75     Вызывает FrameDataContext->SupportedSolverIDs.Emplace(RemappedID.Value)
79 Записывает в NewSimulatedSolverFrameData.DebugFName значение FName(TEXT("Additional Game Frame Data Track"))
81 Вызывает NewSimulatedSolverFrameData.AddAttributes(EChaosVDSolverFrameAttributes::HasGTDataToReRoute)
84 Если (FChaosVDSolverFrameData* PrevFrameData = ChaosVDTraceProvider->GetCurrentSolverFrame(CurrentGTTrackID))
86   Записывает в PrevFrameData->EndTime значение NewSimulatedSolverFrameData.StartTime
90 Вызывает ChaosVDTraceProvider->StartSolverFrame(NewSimulatedSolverFrameData.SolverID, MoveTemp(NewSimulatedSolverFrameData))
```

<a id="sym-120396"></a>

## FChaosVDTraceAnalyzer::OnEvent

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.cpp, строка 93 · function

```
bool FChaosVDTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST с фрагментами · строки 93–353

```
95 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FChaosVDTraceAnalyzer"))
97 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
99 Объявляет — const FEventData& EventData = Context.EventData;
101 Выбор ветви — switch (RouteId)
103   Ветка RouteId_BeginFrame
105     Объявляет — uint8 FrameType = EventData.GetValue<uint8>("FrameType");
106     Если (static_cast<ETraceFrameType>(FrameType) == TraceFrameType_Game)
113       Если (ChaosVDTraceProvider->DoesOwnRecordingInstance())
115         Объявляет — TSharedPtr<FChaosVDGameFrameData> FrameData = MakeShared<FChaosVDGameFrameData>();
116         Записывает в FrameData->FirstCycle значение EventData.GetValue<uint64>("Cycle")
117         Записывает в FrameData->StartTime значение Context.EventTime.AsSeconds(FrameData->FirstCycle)
119         Вызывает ChaosVDTraceProvider->StartGameFrame(FrameData)
121       Иначе
123         Вызывает PushSimulatedSolverTrackForGTData(Context, EventData)
127     Выходит из ближайшего цикла или switch — break;
130   Ветка RouteId_EndFrame
132     Объявляет — uint8 FrameType = EventData.GetValue<uint8>("FrameType");
133     Если (static_cast<ETraceFrameType>(FrameType) == TraceFrameType_Game)
135       Если (TSharedPtr<FChaosVDGameFrameData> CurrentFrameData = ChaosVDTraceProvider->GetCurrentGameFrame().Pin())
137         Записывает в CurrentFrameData->LastCycle значение EventData.GetValue<uint64>("Cycle")
138         Записывает в CurrentFrameData->EndTime значение Context.EventTime.AsSeconds(CurrentFrameData->LastCycle)
141     Выходит из ближайшего цикла или switch — break;
143   Ветка RouteId_ChaosVDSolverFrameStart
145     Объявляет — FChaosVDSolverFrameData NewFrameData;
147     Записывает в NewFrameData.SolverID значение EventData.GetValue<int32>("SolverID")
148     Записывает в NewFrameData.FrameCycle значение EventData.GetValue<uint64>("Cycle")
149     Записывает в NewFrameData.InternalFrameNumber значение EventData.GetValue<int32>("CurrentFrameNumber", INDEX_NONE)
150     Записывает в NewFrameData.bIsKeyFrame значение EventData.GetValue<bool>("IsKeyFrame")
151     Записывает в NewFrameData.bIsResimulated значение EventData.GetValue<bool>("IsReSimulated")
152     Записывает в NewFrameData.StartTime значение Context.EventTime.AsSeconds(NewFrameData.FrameCycle)
154     Объявляет — int32 RemappedExistingSolverID = ChaosVDTraceProvider->GetRemappedSolverID(NewFrameData.SolverID);
156     Если (int32* TickOffsetPtr = ChaosVDTraceProvider->GetCurrentTickOffsetsBySolverID().Find(RemappedExistingSolverID))
158       Записывает в NewFrameData.NetworkTickOffset значение *TickOffsetPtr
161     Объявляет — FWideStringView DebugNameView;
162     Вызывает EventData.GetString("DebugName", DebugNameView)
163     Записывает в NewFrameData.DebugFName значение FName(DebugNameView)
166     Если (RemappedExistingSolverID != INDEX_NONE)
168       Если (FChaosVDSolverFrameData* PrevFrameData = ChaosVDTraceProvider->GetCurrentSolverFrame(RemappedExistingSolverID))
170         Записывает в PrevFrameData->EndTime значение NewFrameData.StartTime
174     Если (RemappedExistingSolverID == INDEX_NONE)
176       Записывает в RemappedExistingSolverID значение ChaosVDTraceProvider->RemapSolverID(NewFrameData.SolverID)
179     Записывает в NewFrameData.SolverID значение RemappedExistingSolverID
182     Вызывает ChaosVDTraceProvider->StartSolverFrame(NewFrameData.SolverID, MoveTemp(NewFrameData))
183     Выходит из ближайшего цикла или switch — break;
185   Ветка RouteId_ChaosVDSolverFrameEnd
187     Выходит из ближайшего цикла или switch — break;
189   Ветка RouteId_ChaosVDSolverStepStart
191     Объявляет — const int32 SolverID = ChaosVDTraceProvider->GetRemappedSolverID(EventData.GetValue<int32>("SolverID"));
194     Если (FChaosVDSolverFrameData* FrameData = ChaosVDTraceProvider->GetCurrentSolverFrame(SolverID))
196       Если (FrameData->SolverSteps.Num() > 0)
198         Объявляет — FChaosVDFrameStageData& LastSolverStage = FrameData->SolverSteps.Last();
199         Если (EnumHasAnyFlags(LastSolverStage.StageFlags, EChaosVDSolverStageFlags::Open) && ensure(!EnumHasAnyFlags(LastSolverStage.StageFlags, EChaosVDSolverStageFlags::ExplicitStage)))
203           Вызывает EnumRemoveFlags(LastSolverStage.StageFlags, EChaosVDSolverStageFlags::Open)
208       Объявляет — FChaosVDFrameStageData& NewSolverStageData = FrameData->SolverSteps.AddDefaulted_GetRef();
210       Объявляет — FWideStringView DebugNameView;
211       Вызывает EventData.GetString("StepName", DebugNameView)
212       Записывает в NewSolverStageData.StepName значение DebugNameView
213       Вызывает EnumAddFlags(NewSolverStageData.StageFlags, EChaosVDSolverStageFlags::Open)
214       Вызывает EnumAddFlags(NewSolverStageData.StageFlags, EChaosVDSolverStageFlags::ExplicitStage)
217     Выходит из ближайшего цикла или switch — break;
219   Ветка RouteId_ChaosVDSolverStepEnd
221     Объявляет — const int32 SolverID = ChaosVDTraceProvider->GetRemappedSolverID(EventData.GetValue<int32>("SolverID"));
222     Если (FChaosVDSolverFrameData* FrameData = ChaosVDTraceProvider->GetCurrentSolverFrame(SolverID))
224       Если (FrameData->SolverSteps.Num() > 0)
226         Вызывает EnumRemoveFlags(FrameData->SolverSteps.Last().StageFlags, EChaosVDSolverStageFlags::Open)
229     Выходит из ближайшего цикла или switch — break;
231   Ветка RouteId_ChaosVDParticleDestroyed
233     Объявляет — const int32 SolverID = ChaosVDTraceProvider->GetRemappedSolverID(EventData.GetValue<int32>("SolverID"));
235     Если (FChaosVDSolverFrameData* FrameData = ChaosVDTraceProvider->GetCurrentSolverFrame(SolverID))
237       Объявляет — int32 ParticleDestroyedID = EventData.GetValue<int32>("ParticleID");
242       Вызывает FrameData->ParticlesDestroyedIDs.Add(ParticleDestroyedID)
244       Если (FrameData->SolverSteps.Num() > 0)
246         Вызывает FrameData->SolverSteps.Last().ParticlesDestroyedIDs.Add(ParticleDestroyedID)
250     Выходит из ближайшего цикла или switch — break;
252   Ветка RouteId_ChaosVDBinaryDataStart
254     Объявляет — const int32 DataID = EventData.GetValue<int32>("DataID");
256     Объявляет — FChaosVDTraceProvider::FBinaryDataContainer& DataContainer = ChaosVDTraceProvider->FindOrAddUnprocessedData(DataID);
257     Записывает в DataContainer.bIsCompressed значение EventData.GetValue<bool>("IsCompressed")
258     Записывает в DataContainer.UncompressedSize значение EventData.GetValue<uint32>("OriginalSize")
259     Записывает в DataContainer.DataID значение EventData.GetValue<int32>("DataID")
261     Вызывает EventData.GetString("TypeName", DataContainer.TypeName)
263     Объявляет — const uint32 DataSize = EventData.GetValue<uint32>("DataSize");
264     Вызывает DataContainer.RawData.Reserve(DataSize)
266     Выходит из ближайшего цикла или switch — break;
268   Ветка RouteId_ChaosVDBinaryDataContent
270     Объявляет — const int32 DataID = EventData.GetValue<int32>("DataID");
272     Объявляет — FChaosVDTraceProvider::FBinaryDataContainer& DataContainer = ChaosVDTraceProvider->FindOrAddUnprocessedData(DataID);
274     Объявляет — const TArrayView<const uint8> SerializedDataChunk = EventData.GetArrayView<uint8>("RawData");
275     Вызывает DataContainer.RawData.Append(SerializedDataChunk.GetData(), SerializedDataChunk.Num())
277     Выходит из ближайшего цикла или switch — break;
279   Ветка RouteId_ChaosVDBinaryDataEnd
281     Объявляет — const int32 DataID = EventData.GetValue<int32>("DataID");
283     Если (!ChaosVDTraceProvider->ProcessBinaryData(DataID))
287       Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls] FailedToProcess Binary Data with ID [%d]", ANSI_TO_TCHAR(__FUNCTION__), DataID)
290     Выходит из ближайшего цикла или switch — break;
292   Ветка RouteId_ChaosVDSolverSimulationSpace
294     Объявляет — const int32 SolverID = ChaosVDTraceProvider->GetRemappedSolverID(EventData.GetValue<int32>("SolverID"));
296     Объявляет — FVector Position;
297     Фрагмент с неоднозначным синтаксисом — CVD_READ_TRACE_VECTOR(Position, Position, float, EventData)
297     Операция — ;
299     Объявляет — FQuat Rotation;
300     Фрагмент с неоднозначным синтаксисом — CVD_READ_TRACE_QUAT(Rotation, Rotation, float, EventData)
300     Операция — ;
303     Если (FChaosVDSolverFrameData* FrameData = ChaosVDTraceProvider->GetCurrentSolverFrame(SolverID))
305       Вызывает FrameData->SimulationTransform.SetLocation(Position)
306       Вызывает FrameData->SimulationTransform.SetRotation(Rotation)
308     Выходит из ближайшего цикла или switch — break;
310   Ветка RouteId_ChaosVDNetworkTickOffset
312     Объявляет — FChaosVDTrackedTransform TrackedTransform;
314     Объявляет — const int32 TickOffset = EventData.GetValue<int32>("Offset");
315     Объявляет — const int32 SolverID = ChaosVDTraceProvider->GetRemappedSolverID(EventData.GetValue<int32>("SolverID"));
317     Если (SolverID != INDEX_NONE)
319       Записывает в ChaosVDTraceProvider->GetCurrentTickOffsetsBySolverID().FindOrAdd(SolverID) значение TickOffset
322     Выходит из ближайшего цикла или switch — break;
324   Ветка RouteId_ChaosVDRolledBackDataID
326     Объявляет — const int32 DataID = EventData.GetValue<int32>("DataID");
327     Вызывает ChaosVDTraceProvider->RemoveUnprocessedData(DataID)
329     Выходит из ближайшего цикла или switch — break;
331   Ветка RouteId_ChaosVDUsesAutoRTFM
333     Если (EventData.GetValue<bool>("bUsingAutoRTFM"))
335       Вызывает UE_LOGF(LogChaosVDEditor, Log, "Processing recording was made with AutoRTFM enabled. ")
338     Выходит из ближайшего цикла или switch — break;
340   Ветка RouteId_ChaosVDMiscHeaderData
342     Если (EventData.GetValue<bool>("bUsesSharedGeometryContextArchive"))
344       Вызывает ChaosVDTraceProvider->CreateGeometryArchiveContext()
346     Выходит из ближайшего цикла или switch — break;
348   Ветка default
349     Выходит из ближайшего цикла или switch — break;
352 Возвращает true
```

<a id="sym-120397"></a>

## FChaosVDTraceAnalyzer::FChaosVDTraceAnalyzer

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.h, строка 24 · function

```
FChaosVDTraceAnalyzer::FChaosVDTraceAnalyzer(TraceServices::IAnalysisSession & Session,const TSharedRef<FChaosVDTraceProvider> & InChaosVDTraceProvider)
```

AST · строки 24–28

```
25 Инициализирует — : Session(Session), ChaosVDTraceProvider(InChaosVDTraceProvider)
27 Пустое тело функции.
```

<a id="sym-120398"></a>

## FChaosVDTraceAnalyzer::OnAnalysisBegin

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.h, строка 30 · prototype

```
void FChaosVDTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0121.md#sym-120393)

<a id="sym-120399"></a>

## FChaosVDTraceAnalyzer::OnAnalysisEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.h, строка 31 · prototype

```
void FChaosVDTraceAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0121.md#sym-120394)

<a id="sym-120400"></a>

## FChaosVDTraceAnalyzer::PushSimulatedSolverTrackForGTData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.h, строка 32 · prototype

```
void FChaosVDTraceAnalyzer::PushSimulatedSolverTrackForGTData(const UE::Trace::IAnalyzer::FOnEventContext & Context,const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120395)

<a id="sym-120401"></a>

## FChaosVDTraceAnalyzer::OnEvent

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.h, строка 33 · prototype

```
bool FChaosVDTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0121.md#sym-120396)

<a id="sym-120402"></a>

## FChaosVDTraceAnalyzer::OnAnalysisComplete

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceAnalyzer.h, строка 35 · function

```
FChaosVDTraceAnalysisComplete & FChaosVDTraceAnalyzer::OnAnalysisComplete()
```

Границы Ctags · строки 35–38

```
37 Возвращает ChaosVDTraceAnalysisCompleteDelegate
```

<a id="sym-120403"></a>

## FChaosVDTraceModule::GetModuleInfo

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.cpp, строка 13 · function

```
void FChaosVDTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 13–17

```
15 Записывает в OutModuleInfo.Name значение ModuleName
16 Записывает в OutModuleInfo.DisplayName значение TEXT("ChaosVisualDebugger")
```

<a id="sym-120404"></a>

## FChaosVDTraceModule::OnAnalysisBegin

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.cpp, строка 19 · function

```
void FChaosVDTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 19–38

```
21 Объявляет — const TSharedRef<FChaosVDTraceProvider> Provider = MakeShared<FChaosVDTraceProvider>(InSession);
28 Вызывает ensure(IsInGameThread())
29 Объявляет — TWeakPtr<FChaosVDRecording>& PendingRecording = FChaosVDTraceManagerThreadContext::Get().PendingExternalRecordingWeakPtr;
30 Если (TSharedPtr<FChaosVDRecording> RecordingInstance = PendingRecording.Pin())
32   Вызывает Provider->SetExternalRecordingInstanceForSession(RecordingInstance.ToSharedRef())
33   Вызывает PendingRecording.Reset()
36 Вызывает InSession.AddProvider(FChaosVDTraceProvider::ProviderName, Provider, Provider)
37 Вызывает InSession.AddAnalyzer(new FChaosVDTraceAnalyzer(InSession, Provider))
```

<a id="sym-120405"></a>

## FChaosVDTraceModule::GetLoggers

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.cpp, строка 40 · function

```
void FChaosVDTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 40–43

```
42 Вызывает OutLoggers.Add(TEXT("ChaosVD"))
```

<a id="sym-120406"></a>

## FChaosVDTraceModule::GenerateReports

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.cpp, строка 45 · function

```
void FChaosVDTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

Передаёт управление IModule::GenerateReports с аргументами Session, CmdLine, OutputDirectory. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает IModule::GenerateReports(Session, CmdLine, OutputDirectory)
```

<a id="sym-120407"></a>

## FChaosVDTraceModule::FChaosVDTraceModule

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.h, строка 10 · function

```
FChaosVDTraceModule::FChaosVDTraceModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-120408"></a>

## FChaosVDTraceModule::GetModuleInfo

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.h, строка 17 · prototype

```
void FChaosVDTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0121.md#sym-120403)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-120409"></a>

## FChaosVDTraceModule::OnAnalysisBegin

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.h, строка 18 · prototype

```
void FChaosVDTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0121.md#sym-120404)

<a id="sym-120410"></a>

## FChaosVDTraceModule::GetLoggers

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.h, строка 19 · prototype

```
void FChaosVDTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0121.md#sym-120405)

<a id="sym-120411"></a>

## FChaosVDTraceModule::GenerateReports

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.h, строка 20 · prototype

```
void FChaosVDTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0121.md#sym-120406)

<a id="sym-120412"></a>

## FChaosVDTraceModule::GetCommandLineArgument

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceModule.h, строка 21 · function

```
const TCHAR * FChaosVDTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "chaosvd". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("chaosvd")
```

<a id="sym-120413"></a>

## FChaosVDTraceProvider::FChaosVDTraceProvider

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 41 · function

```
FChaosVDTraceProvider::FChaosVDTraceProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 41–54

```
41 Инициализирует — : Session(InSession)
43 Объявляет — using namespace Chaos::VisualDebugger;
44 Записывает в NameTable значение MakeShared<FChaosVDSerializableNameTable>()
47 Записывает в HeaderData значение FChaosVDArchiveHeader::Current()
49 Если (UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
51   Записывает в bShouldTrimOutStartEmptyFrames значение Settings->bTrimEmptyFrames
52   Записывает в MaxGameFramesToQueueNum значение Settings->MaxGameThreadFramesToQueueNum
```

<a id="sym-120414"></a>

## FChaosVDTraceProvider::CreateRecordingInstanceForSession

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 56 · function

```
void FChaosVDTraceProvider::CreateRecordingInstanceForSession(const FString & InSessionName)
```

AST · строки 56–67

```
58 Если (bHasRecordingOverride)
60   Завершает вызов без значения
63 Вызывает DeleteRecordingInstanceForSession()
65 Записывает в InternalRecording значение MakeShared<FChaosVDRecording>()
66 Записывает в InternalRecording->SessionName значение InSessionName
```

<a id="sym-120415"></a>

## FChaosVDTraceProvider::SetExternalRecordingInstanceForSession

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 69 · function

```
void FChaosVDTraceProvider::SetExternalRecordingInstanceForSession(const TSharedRef<FChaosVDRecording> & InExternalCVDRecording)
```

AST · строки 69–79

```
71 Записывает в bHasRecordingOverride значение true
72 Если (InternalRecording)
74   Вызывает ensure(InternalRecording->IsEmpty())
76 Вызывает InExternalCVDRecording->AddAttributes(EChaosVDRecordingAttributes::Merged)
78 Записывает в InternalRecording значение InExternalCVDRecording
```

<a id="sym-120416"></a>

## FChaosVDTraceProvider::DeleteRecordingInstanceForSession

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 81 · function

```
void FChaosVDTraceProvider::DeleteRecordingInstanceForSession()
```

Передаёт управление InternalRecording.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает InternalRecording.Reset()
```

<a id="sym-120417"></a>

## FChaosVDTraceProvider::StartSolverFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 86 · function

```
void FChaosVDTraceProvider::StartSolverFrame(const int32 InSolverID,FChaosVDSolverFrameData && FrameData)
```

AST · строки 86–109

```
88 Если (!InternalRecording.IsValid())
90   Завершает вызов без значения
93 Объявляет — bool bIsInvalidSolverID = InSolverID == INDEX_NONE && !CurrentSolverFramesByID.IsEmpty();
95 Если (!ensure(!bIsInvalidSolverID))
97   Завершает вызов без значения
100 Если (FChaosVDSolverFrameData* SolveFrameData = CurrentSolverFramesByID.Find(InSolverID))
102   Вызывает InternalRecording->AddFrameForSolver(InSolverID, MoveTemp(*SolveFrameData))
103   Записывает в CurrentSolverFramesByID[InSolverID] значение FrameData
105 Иначе
107   Вызывает CurrentSolverFramesByID.Add(InSolverID, FrameData)
```

<a id="sym-120418"></a>

## FChaosVDTraceProvider::GetAvailablePendingSolverIDsAtGameFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 111 · function

```
void FChaosVDTraceProvider::GetAvailablePendingSolverIDsAtGameFrame(const TSharedRef<FChaosVDGameFrameData> & InProcessedGameFrameData,TArray<int32,TInlineAllocator<16>> & OutSolverIDs)
```

AST · строки 111–120

```
113 Перебор — for (const TPair<int32, FChaosVDSolverFrameData>& FrameDataWithSolverID : CurrentSolverFramesByID)
115   Если (FrameDataWithSolverID.Value.FrameCycle < InProcessedGameFrameData->FirstCycle)
117     Вызывает OutSolverIDs.Add(FrameDataWithSolverID.Key)
```

<a id="sym-120419"></a>

## FChaosVDTraceProvider::GenerateFormattedStringListFromSet

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 122 · function

```
FString FChaosVDTraceProvider::GenerateFormattedStringListFromSet(const TSet<FString> & StringsSet) const
```

AST · строки 122–133

```
124 Объявляет — FString FormattedString = TEXT("");
125 Перебор — for (const FString& ListEntry : StringsSet)
127   Вызывает FormattedString.Append(TEXT("- "))
128   Вызывает FormattedString.Append(ListEntry)
129   Вызывает FormattedString.Append(TEXT("\n"))
132 Возвращает MoveTemp(FormattedString)
```

<a id="sym-120420"></a>

## FChaosVDTraceProvider::RemapSolverID

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 135 · function

```
int32 FChaosVDTraceProvider::RemapSolverID(int32 SolverID)
```

AST · строки 135–159

```
137 Объявляет — int32 RemappedSolverID = SolverID;
141 Объявляет — FWriteScopeLock WriteLock(InternalRecording->RecordingDataLock);
143 Цикл с условием — while (InternalRecording->HasSolverID_AssumesLocked(RemappedSolverID))
145   Объявляет — constexpr int32 MaxValue = std::numeric_limits<int32>::max() -1;
146   Вызывает check(RemappedSolverID < MaxValue)
148   Записывает в RemappedSolverID значение InternalRecording->GetAvailableTrackIDForRemapping()
151 Вызывает InternalRecording->ReserveSolverID_AssumesLocked(RemappedSolverID)
154 Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%s] Remapped solver id from [%d] to [%d].", __func__, SolverID, RemappedSolverID)
156 Вызывает RemappedSolversIDs.Emplace(SolverID, RemappedSolverID)
158 Возвращает RemappedSolverID
```

<a id="sym-120421"></a>

## FChaosVDTraceProvider::GetRemappedSolverID

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 161 · function

```
int32 FChaosVDTraceProvider::GetRemappedSolverID(int32 SolverID)
```

AST · строки 161–176

```
163 Объявляет — int32 RemappedSolverID = SolverID;
165 Если (int32* SolverIDPtr = RemappedSolversIDs.Find(SolverID))
167   Записывает в RemappedSolverID значение *SolverIDPtr
169 Иначе
171   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%s] Failed to get remapped solver id [%d]. Data that references the invalid solver id will be ignored.", __func__, SolverID)
172   Записывает в RemappedSolverID значение INDEX_NONE
175 Возвращает RemappedSolverID
```

<a id="sym-120422"></a>

## FChaosVDTraceProvider::AddParticleMetadata

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 178 · function

```
void FChaosVDTraceProvider::AddParticleMetadata(uint64 MetadaId,const TSharedPtr<FChaosVDParticleMetadata> & InMetadata)
```

AST · строки 178–184

```
180 Если (!SerializedParticleMetadata.Contains(MetadaId))
182   Вызывает SerializedParticleMetadata.Add(MetadaId, InMetadata)
```

<a id="sym-120423"></a>

## FChaosVDTraceProvider::GetParticleMetadata

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 186 · function

```
TSharedPtr<FChaosVDParticleMetadata> FChaosVDTraceProvider::GetParticleMetadata(uint64 MetadataId)
```

AST · строки 186–191

```
188 Объявляет — TSharedPtr<FChaosVDParticleMetadata>* MetadataInstance = SerializedParticleMetadata.Find(MetadataId);
190 Возвращает MetadataInstance ? *MetadataInstance : nullptr
```

<a id="sym-120424"></a>

## FChaosVDTraceProvider::CreateGeometryArchiveContext

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 193 · function

```
void FChaosVDTraceProvider::CreateGeometryArchiveContext()
```

AST · строки 193–196

```
195 Записывает в GeometryArchiveContext значение MakeShared<Chaos::FChaosArchiveContext>()
```

<a id="sym-120425"></a>

## FChaosVDTraceProvider::CommitProcessedGameFramesToRecording

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 198 · function

```
void FChaosVDTraceProvider::CommitProcessedGameFramesToRecording()
```

AST · строки 198–245

```
200 Объявляет — TArray<int32, TInlineAllocator<16>> SolverIDs;
207 Если (CurrentGameFrameQueueSize > MaxGameFramesToQueueNum)
209   Объявляет — TSharedPtr<FChaosVDGameFrameData> ProcessedGameFrameData;
210   Вызывает DeQueueGameFrameForProcessing(ProcessedGameFrameData)
212   Если (StartLastCommitedFrameTimeSeconds == 0.0)
214     Записывает в StartLastCommitedFrameTimeSeconds значение FPlatformTime::Seconds()
217   Если (ProcessedGameFrameData.IsValid())
219     Вызывает InternalRecording->GetAvailableSolverIDsAtGameFrame(*ProcessedGameFrameData, SolverIDs)
223     Если (SolverIDs.IsEmpty())
225       Вызывает GetAvailablePendingSolverIDsAtGameFrame(ProcessedGameFrameData.ToSharedRef(), SolverIDs)
228     Объявляет — const bool bHasAnySolverData = !SolverIDs.IsEmpty();
229     Объявляет — const bool bHasAnyGameFrame = InternalRecording->GetAvailableGameFramesNumber() > 0;
231     Объявляет — bool bHasRelevantCVDData = true;
232     Если (bShouldTrimOutStartEmptyFrames)
234       Записывает в bHasRelevantCVDData значение bHasAnyGameFrame ? true : bHasAnySolverData
237     Если (bHasRelevantCVDData)
239       Вызывает InternalRecording->AddGameFrameData(*ProcessedGameFrameData)
244 Вызывает SolverIDs.Reset()
```

<a id="sym-120426"></a>

## FChaosVDTraceProvider::StartGameFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 247 · function

```
void FChaosVDTraceProvider::StartGameFrame(const TSharedPtr<FChaosVDGameFrameData> & InFrameData)
```

AST · строки 247–257

```
249 Если (!InternalRecording.IsValid() || bHasRecordingOverride)
251   Завершает вызов без значения
254 Вызывает CommitProcessedGameFramesToRecording()
256 Вызывает EnqueueGameFrameForProcessing(InFrameData)
```

<a id="sym-120427"></a>

## FChaosVDTraceProvider::GetCurrentSolverFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 259 · function

```
FChaosVDSolverFrameData * FChaosVDTraceProvider::GetCurrentSolverFrame(const int32 InSolverID)
```

AST · строки 259–277

```
263 Объявляет — bool bIsInvalidSolverID = InSolverID == INDEX_NONE && (!CurrentSolverFramesByID.IsEmpty() && RemappedGameThreadTrackID != INDEX_NONE);
265 Если (bIsInvalidSolverID)
267   Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%s] was called with an invalid solver ID. Data that references the invalid solver id will be ignored.", __func__)
268   Возвращает nullptr
271 Если (FChaosVDSolverFrameData* SolveFrameData = CurrentSolverFramesByID.Find(InSolverID))
273   Возвращает SolveFrameData
276 Возвращает nullptr
```

<a id="sym-120428"></a>

## FChaosVDTraceProvider::GetCurrentGameFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 279 · function

```
TWeakPtr<FChaosVDGameFrameData> FChaosVDTraceProvider::GetCurrentGameFrame()
```

AST · строки 279–298

```
281 Если (bHasRecordingOverride)
283   Если (FChaosVDSolverFrameData* FrameData = GetCurrentSolverFrame(GetCurrentGameThreadTrackID()))
285     Объявляет — TSharedPtr<FChaosVDGameFrameDataWrapper> GTFrameDataWrapper = FrameData->GetCustomData().GetData<FChaosVDGameFrameDataWrapper>();
286     Если (ensure(GTFrameDataWrapper))
288       Возвращает GTFrameDataWrapper->FrameData
292 Иначе
292   Если (TSharedPtr<FChaosVDGameFrameData> GTFrameData = CurrentGameFrame.Pin())
294     Возвращает GTFrameData
297 Возвращает nullptr
```

<a id="sym-120429"></a>

## FChaosVDTraceProvider::FindOrAddUnprocessedData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 300 · function

```
FChaosVDTraceProvider::FBinaryDataContainer & FChaosVDTraceProvider::FindOrAddUnprocessedData(const int32 DataID)
```

Границы Ctags · строки 300–313

```
302 Если (const TSharedPtr<FBinaryDataContainer>* UnprocessedData = UnprocessedDataByID.Find(DataID))
304   Вызывает check(UnprocessedData->IsValid())
305   Возвращает *UnprocessedData->Get()
307 Иначе
309   Объявляет — const TSharedPtr<FBinaryDataContainer> DataContainer = MakeShared<FBinaryDataContainer>(DataID);
310   Вызывает UnprocessedDataByID.Add(DataID, DataContainer)
311   Возвращает *DataContainer.Get()
```

<a id="sym-120430"></a>

## FChaosVDTraceProvider::RemoveUnprocessedData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 315 · function

```
void FChaosVDTraceProvider::RemoveUnprocessedData(const int32 DataID)
```

AST · строки 315–319

```
318 Вызывает ensure(UnprocessedDataByID.Remove(DataID) != 0)
```

<a id="sym-120431"></a>

## FChaosVDTraceProvider::ProcessBinaryData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 321 · function

```
bool FChaosVDTraceProvider::ProcessBinaryData(const int32 DataID)
```

AST · строки 321–408

```
323 Вызывает RegisterDefaultDataProcessorsIfNeeded()
325 Если (const TSharedPtr<FBinaryDataContainer>* UnprocessedDataPtr = UnprocessedDataByID.Find(DataID))
327   Объявляет — const TSharedPtr<FBinaryDataContainer> UnprocessedData = *UnprocessedDataPtr;
328   Если (UnprocessedData.IsValid())
330     Записывает в UnprocessedData->bIsReady значение true
332     Объявляет — const TArray<uint8>* RawData = nullptr;
333     Объявляет — TArray<uint8> UncompressedData;
334     Если (UnprocessedData->bIsCompressed)
336       Вызывает UncompressedData.Reserve(UnprocessedData->UncompressedSize)
337       Вызывает FOodleCompressedArray::DecompressToTArray(UncompressedData, UnprocessedData->RawData)
338       Записывает в RawData значение &UncompressedData
340     Иначе
342       Записывает в RawData значение &UnprocessedData->RawData
345     Если (TSharedPtr<FChaosVDDataProcessorBase>* DataProcessorPtrPtr = RegisteredDataProcessors.Find(UnprocessedData->TypeName))
347       Если (TSharedPtr<FChaosVDDataProcessorBase> DataProcessorPtr = *DataProcessorPtrPtr)
349         Если (DataProcessorPtr->ShouldAlwaysSkip())
351           Вызывает UE_LOGF(LogChaosVDEditor, Log, "[%ls] Silently skipping [%ls] — processor opted out via ShouldAlwaysSkip().", ANSI_TO_TCHAR(__FUNCTION__), *UnprocessedData->TypeName)
354           Вызывает UnprocessedDataByID.Remove(DataID)
355           Операция — DataProcessedSoFarCounter++
356           Возвращает true
360         Если (!DataProcessorPtr->IsBackwardsCompatible())
362           Объявляет — const UChaosVDGeneralSettings* GeneralSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>();
363           Если (GeneralSettings && GeneralSettings->bSafeLoadingMode)
366             Вызывает TypesSkippedInSafeMode.Add(UnprocessedData->TypeName)
367             Вызывает UE_LOGF(LogChaosVDEditor, Log, "[%ls] Skipping non-backwards-compatible data type [%ls]  - Safe Loading Mode is enabled. See CVD General Settings to change this.", ANSI_TO_TCHAR(__FUNCTION__), *UnprocessedData->TypeName)
370             Вызывает UnprocessedDataByID.Remove(DataID)
371             Операция — DataProcessedSoFarCounter++
372             Возвращает true
374           Иначе
377             Вызывает UnsafeTypesProcessed.Add(UnprocessedData->TypeName)
378             Вызывает UE_LOGF(LogChaosVDEditor, Log, "[%ls] Processing non-backwards-compatible data type [%ls] with Safe Loading Mode disabled. Enable Safe Loading Mode in CVD General Settings if CVD crashes unexpectedly.", ANSI_TO_TCHAR(__FUNCTION__), *UnprocessedData->TypeName)
384         Если (ensure(DataProcessorPtr->ProcessRawData(*RawData)))
386           Вызывает UnprocessedDataByID.Remove(DataID)
387           Операция — DataProcessedSoFarCounter++
388           Возвращает true
390         Иначе
392           Вызывает UE_LOGF(LogChaosVDEditor, Verbose, "[%ls] Failed to serialize Binary Data with ID [%d] | Type [%ls]", ANSI_TO_TCHAR(__FUNCTION__), DataID, *UnprocessedData->TypeName)
393           Вызывает TypesFailedToSerialize.Add(UnprocessedData->TypeName)
394           Операция — DataProcessedSoFarCounter++
398     Иначе
400       Вызывает MissingDataProcessors.Add(UnprocessedData->TypeName)
404   Вызывает UnprocessedDataByID.Remove(DataID)
407 Возвращает false
```

<a id="sym-120432"></a>

## FChaosVDTraceProvider::GetRecordingForSession

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 410 · function

```
TSharedPtr<FChaosVDRecording> FChaosVDTraceProvider::GetRecordingForSession() const
```

AST · строки 410–413

```
412 Возвращает InternalRecording
```

<a id="sym-120433"></a>

## FChaosVDTraceProvider::RegisterDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 415 · function

```
void FChaosVDTraceProvider::RegisterDataProcessor(TSharedPtr<FChaosVDDataProcessorBase> InDataProcessor)
```

AST · строки 415–418

```
417 Вызывает RegisteredDataProcessors.Add(InDataProcessor->GetCompatibleTypeName(), InDataProcessor)
```

<a id="sym-120434"></a>

## FChaosVDTraceProvider::HandleAnalysisComplete

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 420 · function

```
void FChaosVDTraceProvider::HandleAnalysisComplete()
```

AST · строки 420–481

```
422 Если (!MissingDataProcessors.IsEmpty())
424   Объявляет — FString MissingProcessorNameList = GenerateFormattedStringListFromSet(MissingDataProcessors);
426   Объявляет — FText MissingDataProcessorsMessage = FText::FormatOrdered(LOCTEXT("MissingDataProcessorMessage", "This recording was made with CVD extensions that are not supported in this version. \n\nAs a result, the following data types could not be read and will be ignored : \n\n {0}"), FText::FromString(MissingProcessorNameList));
428   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([MissingDataProcessorsMessage](float DeltaTime) { FMessageDialog::Open(EAppMsgCategory::Warning, EAppMsgType::Ok, MissingDataProcessorsMessage, LOCTEXT("MissingDataProcessorMessageTitle", "Partially unsupported CVD Recording")); return false; }))
435 Если (!TypesFailedToSerialize.IsEmpty())
437   Объявляет — FString FailedTypeList = GenerateFormattedStringListFromSet(TypesFailedToSerialize);
439   Объявляет — FText MissingDataProcessorsMessage = FText::FormatOrdered(LOCTEXT("FailedSerializationMessage", "The following data types were part of the recording, but they couldn't be read : \n\n {0} \n\n Visualization related to that data will not be shown."), FText::FromString(FailedTypeList));
441   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([MissingDataProcessorsMessage](float DeltaTime) { FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, MissingDataProcessorsMessage, LOCTEXT("FailedSerializationMessageTitle", "Failed to read data")); return false; }))
448 Вызывает ShowSafeModeSkippedDialog()
449 Вызывает ShowSerializeBinOnlyStrippedDialog()
450 Вызывает ShowUnsafeDataDialog()
451 Вызывает ShowNativeSerializationDialog()
453 Вызывает UnprocessedDataByID.Reset()
455 Вызывает UE_LOGF(LogChaosVDEditor, Log, "Trace Analysis complete for session [%ls] | Calculating data loaded stats...", Session.GetName())
457 Объявляет — static const FNumberFormattingOptions SizeFormattingOptions = FNumberFormattingOptions().SetMinimumFractionalDigits(2).SetMaximumFractionalDigits(2);
459 Объявляет — uint64 TotalBytes = 0;
460 Перебор — for (const TPair<FStringView, TSharedPtr<FChaosVDDataProcessorBase>>& DataProcessor : RegisteredDataProcessors)
462   Если (DataProcessor.Value)
464     Объявляет — uint64 ProcessedBytes = DataProcessor.Value->GetProcessedBytes();
465     Обновляет TotalBytes операцией += с ProcessedBytes
466     Вызывает UE_LOGF(LogChaosVDEditor, Log, "Data loaded for type [%ls]  => [%ls] ", DataProcessor.Key.IsEmpty() ? TEXT("Invalid") : DataProcessor.Key.GetData(), *FText::AsMemory(ProcessedBytes, &SizeFormattingOptions,nullptr, EMemoryUnitStandard::IEC).ToString())
470 Если (TSharedPtr<FChaosVDRecording> Recording = GetRecordingForSession())
472   Объявляет — double TotalTimeProcessingFrames = FPlatformTime::Seconds() - StartLastCommitedFrameTimeSeconds;
474   Объявляет — int32 NumOfGameFramesProcessed = Recording->GetAvailableGameFramesNumber();
475   Объявляет — double AvgTimePerFrameSeconds = TotalTimeProcessingFrames / NumOfGameFramesProcessed;
477   Вызывает UE_LOGF(LogChaosVDEditor, Log, " [%d] Game frames Processed at [%f] ms per frame on average", NumOfGameFramesProcessed, AvgTimePerFrameSeconds * 1000.0)
480 Вызывает UE_LOGF(LogChaosVDEditor, Log, "Total size of loaded data => [%ls]", *FText::AsMemory(TotalBytes, &SizeFormattingOptions,nullptr, EMemoryUnitStandard::IEC).ToString())
```

<a id="sym-120435"></a>

## FChaosVDTraceProvider::HandleAnalysisComplete::__anond468ecbf0102

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 429 · function

```
FChaosVDTraceProvider::HandleAnalysisComplete::__anond468ecbf0102(float DeltaTime)
```

Лямбда AST · строки 429–432

```
428 Захват лямбды — [MissingDataProcessorsMessage]
430 Вызывает FMessageDialog::Open(EAppMsgCategory::Warning, EAppMsgType::Ok, MissingDataProcessorsMessage, LOCTEXT("MissingDataProcessorMessageTitle", "Partially unsupported CVD Recording"))
431 Возвращает false
```

<a id="sym-120436"></a>

## FChaosVDTraceProvider::HandleAnalysisComplete::__anond468ecbf0202

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 442 · function

```
FChaosVDTraceProvider::HandleAnalysisComplete::__anond468ecbf0202(float DeltaTime)
```

Лямбда AST · строки 442–445

```
441 Захват лямбды — [MissingDataProcessorsMessage]
443 Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, MissingDataProcessorsMessage, LOCTEXT("FailedSerializationMessageTitle", "Failed to read data"))
444 Возвращает false
```

<a id="sym-120437"></a>

## FChaosVDTraceProvider::ShowSafeModeSkippedDialog

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 483 · function

```
void FChaosVDTraceProvider::ShowSafeModeSkippedDialog()
```

AST · строки 483–599

```
485 Если (TypesSkippedInSafeMode.IsEmpty())
487   Завершает вызов без значения
490 Объявляет — FChaosVDSettingsManager* SettingsManager = FChaosVDSettingsManager::TryGet();
491 Объявляет — UChaosVDGeneralSettings* Settings = SettingsManager ? SettingsManager->GetSettingsObject<UChaosVDGeneralSettings>() : nullptr;
492 Если (Settings && !Settings->bShowSafeModeSkippedWarning)
494   Завершает вызов без значения
497 Объявляет — using namespace Chaos::VisualDebugger;
499 Объявляет — const FChaosVDArchiveHeader CurrentHeader = FChaosVDArchiveHeader::Current();
500 Объявляет — const bool bVersionsMatch = HeaderData.EngineVersion.ExactMatch(CurrentHeader.EngineVersion);
501 Объявляет — const FString RecordedVersionString = HeaderData.EngineVersion.ToString();
502 Объявляет — const FString CurrentVersionString = CurrentHeader.EngineVersion.ToString();
504 Объявляет — const FText VersionNote = bVersionsMatch ? LOCTEXT("SafeModeVersionMatch", "Engine versions match exactly, but local source changes may still affect the binary layout.") : FText::FormatOrdered( LOCTEXT("SafeModeVersionMismatch", "Recorded with engine version {0}; current version is {1}. Binary format may have changed."), FText::FromString(RecordedVersionString), FText::FromString(CurrentVersionString));
511 Объявляет — FText Message = FText::FormatOrdered( LOCTEXT("SafeModeSkippedMessage", "Some data was skipped because Safe Loading Mode is enabled and the following types are not guaranteed to be backwards compatible:\n\n" "{0}\n\n" "{1}\n\n" "To load this data anyway, disable Safe Loading Mode in CVD General Settings (Project > Plugins > Chaos Visual Debugger > General).\n" "Note: doing so may cause a crash if the binary format has changed since the recording was made."), FText::FromString(GenerateFormattedStringListFromSet(TypesSkippedInSafeMode)), VersionNote);
521 Объявляет — TWeakObjectPtr<UChaosVDGeneralSettings> WeakSettings(Settings);
523 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([Message, WeakSettings](float) { TSharedPtr<bool> bSuppressInFuture = MakeShared<bool>(false); TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("SafeModeSkippedTitle", "Data Skipped - Safe Loading Mode Active")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false); DialogWindow->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(16.f, 16.f, 16.f, 8.f) [ SNew(STextBlock).Text(Message).WrapTextAt(500.f) ] + SVerticalBox::Slot().AutoHeight().Padding(16.f, 4.f) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([bSuppressInFuture](ECheckBoxState NewState) { *bSuppressInFuture = (NewState == ECheckBoxState::Unchecked); }) [ SNew(STextBlock).Text(LOCTEXT("SafeModeShowWarning", "Show this warning in future")) ] ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(16.f, 8.f, 16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("SafeModeCopyTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.f) .OnClicked_Lambda([Message]() -> FReply { FPlatformApplicationMisc::ClipboardCopy(*Message.ToString()); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SafeModeOK", "OK")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (*bSuppressInFuture) { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->bShowSafeModeSkippedWarning = false; CVDSettings->SaveConfig(); } } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] ); FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow()); return false; }))
```

<a id="sym-120438"></a>

## FChaosVDTraceProvider::ShowSafeModeSkippedDialog::__anond468ecbf0302

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 524 · function

```
FChaosVDTraceProvider::ShowSafeModeSkippedDialog::__anond468ecbf0302(float)
```

Лямбда AST · строки 524–598

```
523 Захват лямбды — [Message, WeakSettings]
525 Объявляет — TSharedPtr<bool> bSuppressInFuture = MakeShared<bool>(false);
527 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("SafeModeSkippedTitle", "Data Skipped - Safe Loading Mode Active")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false);
533 Вызывает DialogWindow->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(16.f, 16.f, 16.f, 8.f) [ SNew(STextBlock).Text(Message).WrapTextAt(500.f) ] + SVerticalBox::Slot().AutoHeight().Padding(16.f, 4.f) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([bSuppressInFuture](ECheckBoxState NewState) { *bSuppressInFuture = (NewState == ECheckBoxState::Unchecked); }) [ SNew(STextBlock).Text(LOCTEXT("SafeModeShowWarning", "Show this warning in future")) ] ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(16.f, 8.f, 16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("SafeModeCopyTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.f) .OnClicked_Lambda([Message]() -> FReply { FPlatformApplicationMisc::ClipboardCopy(*Message.ToString()); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SafeModeOK", "OK")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (*bSuppressInFuture) { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->bShowSafeModeSkippedWarning = false; CVDSettings->SaveConfig(); } } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] )
596 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow())
597 Возвращает false
```

<a id="sym-120439"></a>

## FChaosVDTraceProvider::ShowSafeModeSkippedDialog::__anond468ecbf0302::__anond468ecbf0402

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 544 · function

```
FChaosVDTraceProvider::ShowSafeModeSkippedDialog::__anond468ecbf0302::__anond468ecbf0402(ECheckBoxState NewState)
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — [bSuppressInFuture]
545 Записывает в *bSuppressInFuture значение (NewState == ECheckBoxState::Unchecked)
```

<a id="sym-120440"></a>

## FChaosVDTraceProvider::ShowSafeModeSkippedDialog::__anond468ecbf0302::__anond468ecbf0502

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 561 · function

```
FReply FChaosVDTraceProvider::ShowSafeModeSkippedDialog::__anond468ecbf0302::__anond468ecbf0502()
```

Лямбда AST · строки 561–564

```
560 Захват лямбды — [Message]
562 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Message.ToString())
563 Возвращает FReply::Handled()
```

<a id="sym-120441"></a>

## FChaosVDTraceProvider::ShowSafeModeSkippedDialog::__anond468ecbf0302::__anond468ecbf0602

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 577 · function

```
FReply FChaosVDTraceProvider::ShowSafeModeSkippedDialog::__anond468ecbf0302::__anond468ecbf0602()
```

Лямбда AST · строки 577–591

```
576 Захват лямбды — [DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]
578 Если (*bSuppressInFuture)
580   Если (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get())
582     Записывает в CVDSettings->bShowSafeModeSkippedWarning значение false
583     Вызывает CVDSettings->SaveConfig()
586 Если (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin())
588   Вызывает DialogWindowPinned->RequestDestroyWindow()
590 Возвращает FReply::Handled()
```

<a id="sym-120442"></a>

## FChaosVDTraceProvider::ShowUnsafeDataDialog

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 601 · function

```
void FChaosVDTraceProvider::ShowUnsafeDataDialog()
```

AST · строки 601–716

```
603 Если (UnsafeTypesProcessed.IsEmpty())
605   Завершает вызов без значения
608 Объявляет — FChaosVDSettingsManager* SettingsManager = FChaosVDSettingsManager::TryGet();
609 Объявляет — UChaosVDGeneralSettings* Settings = SettingsManager ? SettingsManager->GetSettingsObject<UChaosVDGeneralSettings>() : nullptr;
610 Если (Settings && !Settings->bShowUnsafeDataWarning)
612   Завершает вызов без значения
615 Объявляет — using namespace Chaos::VisualDebugger;
617 Объявляет — const FChaosVDArchiveHeader CurrentHeader = FChaosVDArchiveHeader::Current();
618 Объявляет — const bool bVersionsMatch = HeaderData.EngineVersion.ExactMatch(CurrentHeader.EngineVersion);
619 Объявляет — const FString RecordedVersionString = HeaderData.EngineVersion.ToString();
620 Объявляет — const FString CurrentVersionString = CurrentHeader.EngineVersion.ToString();
622 Объявляет — const FText VersionNote = bVersionsMatch ? LOCTEXT("UnsafeVersionMatch", "Engine versions match exactly. The risk of a crash is lower but not zero - local source changes may still affect the binary layout.") : FText::FormatOrdered( LOCTEXT("UnsafeVersionMismatch", "Recorded with engine version {0}; current version is {1}. The risk of a crash due to binary incompatibility is elevated."), FText::FromString(RecordedVersionString), FText::FromString(CurrentVersionString));
629 Объявляет — FText Message = FText::FormatOrdered( LOCTEXT("UnsafeModeProcessedMessage", "The following data types are not guaranteed to be backwards compatible and were loaded with Safe Loading Mode disabled:\n\n" "{0}\n\n" "{1}\n\n" "If CVD crashes unexpectedly while viewing this recording, enable Safe Loading Mode in CVD General Settings."), FText::FromString(GenerateFormattedStringListFromSet(UnsafeTypesProcessed)), VersionNote);
638 Объявляет — TWeakObjectPtr<UChaosVDGeneralSettings> WeakSettings(Settings);
640 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([Message, WeakSettings](float) { TSharedPtr<bool> bSuppressInFuture = MakeShared<bool>(false); TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("UnsafeModeProcessedTitle", "Non-Backwards-Compatible Data Loaded")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false); DialogWindow->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(16.f, 16.f, 16.f, 8.f) [ SNew(STextBlock).Text(Message).WrapTextAt(500.f) ] + SVerticalBox::Slot().AutoHeight().Padding(16.f, 4.f) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([bSuppressInFuture](ECheckBoxState NewState) { *bSuppressInFuture = (NewState == ECheckBoxState::Unchecked); }) [ SNew(STextBlock).Text(LOCTEXT("UnsafeModeShowWarning", "Show this warning in future")) ] ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(16.f, 8.f, 16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("UnsafeModeCopyTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.f) .OnClicked_Lambda([Message]() -> FReply { FPlatformApplicationMisc::ClipboardCopy(*Message.ToString()); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("UnsafeModeOK", "OK")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (*bSuppressInFuture) { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->bShowUnsafeDataWarning = false; CVDSettings->SaveConfig(); } } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] ); FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow()); return false; }))
```

<a id="sym-120443"></a>

## FChaosVDTraceProvider::ShowUnsafeDataDialog::__anond468ecbf0702

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 641 · function

```
FChaosVDTraceProvider::ShowUnsafeDataDialog::__anond468ecbf0702(float)
```

Лямбда AST · строки 641–715

```
640 Захват лямбды — [Message, WeakSettings]
642 Объявляет — TSharedPtr<bool> bSuppressInFuture = MakeShared<bool>(false);
644 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("UnsafeModeProcessedTitle", "Non-Backwards-Compatible Data Loaded")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false);
650 Вызывает DialogWindow->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(16.f, 16.f, 16.f, 8.f) [ SNew(STextBlock).Text(Message).WrapTextAt(500.f) ] + SVerticalBox::Slot().AutoHeight().Padding(16.f, 4.f) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([bSuppressInFuture](ECheckBoxState NewState) { *bSuppressInFuture = (NewState == ECheckBoxState::Unchecked); }) [ SNew(STextBlock).Text(LOCTEXT("UnsafeModeShowWarning", "Show this warning in future")) ] ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(16.f, 8.f, 16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("UnsafeModeCopyTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.f) .OnClicked_Lambda([Message]() -> FReply { FPlatformApplicationMisc::ClipboardCopy(*Message.ToString()); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("UnsafeModeOK", "OK")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (*bSuppressInFuture) { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->bShowUnsafeDataWarning = false; CVDSettings->SaveConfig(); } } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] )
713 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow())
714 Возвращает false
```

<a id="sym-120444"></a>

## FChaosVDTraceProvider::ShowUnsafeDataDialog::__anond468ecbf0702::__anond468ecbf0802

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 661 · function

```
FChaosVDTraceProvider::ShowUnsafeDataDialog::__anond468ecbf0702::__anond468ecbf0802(ECheckBoxState NewState)
```

Лямбда AST · строки 661–663

```
660 Захват лямбды — [bSuppressInFuture]
662 Записывает в *bSuppressInFuture значение (NewState == ECheckBoxState::Unchecked)
```

<a id="sym-120445"></a>

## FChaosVDTraceProvider::ShowUnsafeDataDialog::__anond468ecbf0702::__anond468ecbf0902

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 678 · function

```
FReply FChaosVDTraceProvider::ShowUnsafeDataDialog::__anond468ecbf0702::__anond468ecbf0902()
```

Лямбда AST · строки 678–681

```
677 Захват лямбды — [Message]
679 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Message.ToString())
680 Возвращает FReply::Handled()
```

<a id="sym-120446"></a>

## FChaosVDTraceProvider::ShowUnsafeDataDialog::__anond468ecbf0702::__anond468ecbf0a02

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 694 · function

```
FReply FChaosVDTraceProvider::ShowUnsafeDataDialog::__anond468ecbf0702::__anond468ecbf0a02()
```

Лямбда AST · строки 694–708

```
693 Захват лямбды — [DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]
695 Если (*bSuppressInFuture)
697   Если (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get())
699     Записывает в CVDSettings->bShowUnsafeDataWarning значение false
700     Вызывает CVDSettings->SaveConfig()
703 Если (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin())
705   Вызывает DialogWindowPinned->RequestDestroyWindow()
707 Возвращает FReply::Handled()
```

<a id="sym-120447"></a>

## FChaosVDTraceProvider::ShowNativeSerializationDialog

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 718 · function

```
void FChaosVDTraceProvider::ShowNativeSerializationDialog()
```

AST · строки 718–859

```
722 Объявляет — FChaosVDSettingsManager* SettingsManager = FChaosVDSettingsManager::TryGet();
723 Объявляет — UChaosVDGeneralSettings* Settings = SettingsManager ? SettingsManager->GetSettingsObject<UChaosVDGeneralSettings>() : nullptr;
724 Если (!Settings || Settings->ParticleExtraDataLoadingMode != EChaosVDParticleExtraDataLoadingMode::LoadAll || !Settings->bShowNativeSerializationWarning)
727   Завершает вызов без значения
730 Объявляет — TMap<FName, FName> AllNativeTypes;
731 Перебор — for (const TPair<FStringView, TSharedPtr<FChaosVDDataProcessorBase>>& DataProcessor : RegisteredDataProcessors)
733   Если (DataProcessor.Value)
735     Вызывает DataProcessor.Value->GetPostLoadNativeTypesWithChannels(AllNativeTypes)
739 Если (AllNativeTypes.IsEmpty())
741   Завершает вызов без значения
744 Объявляет — TSet<FString> FormattedTypes;
745 Перебор — for (const TPair<FName, FName>& Pair : AllNativeTypes)
747   Если (!Pair.Value.IsNone())
749     Вызывает FormattedTypes.Add(FText::FormatOrdered( LOCTEXT("NativeTypeWithChannel", "{0} (via {1} channel)"), FText::FromName(Pair.Key), FText::FromName(Pair.Value)).ToString())
754   Иначе
756     Вызывает FormattedTypes.Add(Pair.Key.ToString())
760 Объявляет — FText Message = FText::FormatOrdered( LOCTEXT("NativeSerializationWarning", "This recording contains particle extra data using native struct serialization " "for the following types:\n\n{0}\n\n" "Native serialization reads bytes at fixed offsets and displays exact recorded values " "-- but only when the struct layout matches the one at record time. If the layout has " "changed, the result may be a crash or silently corrupt values with no warning.\n\n" "Reflection-based entries (also present) are crash-safe but may show inaccurate values " "if struct properties were added, removed, or renamed since recording.\n\n" "Choose 'Reflection-Based Only' to strip native entries and avoid crash risk. " "Choose 'Load All' only if the recording and viewer binaries are known to match."), FText::FromString(GenerateFormattedStringListFromSet(FormattedTypes)));
773 Объявляет — TWeakObjectPtr<UChaosVDGeneralSettings> WeakSettings(Settings);
775 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([Message, WeakSettings](float) -> bool { TSharedPtr<bool> bSuppressInFuture = MakeShared<bool>(false); TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("NativeSerializationTitle", "Native-Serialized Extra Data Detected")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false); DialogWindow->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(16.f, 16.f, 16.f, 8.f) [ SNew(STextBlock).Text(Message).WrapTextAt(500.f) ] + SVerticalBox::Slot().AutoHeight().Padding(16.f, 4.f) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([bSuppressInFuture](ECheckBoxState State) { *bSuppressInFuture = (State == ECheckBoxState::Unchecked); }) [ SNew(STextBlock).Text(LOCTEXT("NativeSerializationShowWarning", "Show this warning in future")) ] ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(16.f, 8.f, 16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("NativeSerializationShowAll", "Load All")) .ToolTipText(LOCTEXT("NativeSerializationShowAllTip", "Display all extra data including native-serialized entries (may crash if struct layout changed).")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (*bSuppressInFuture) { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->bShowNativeSerializationWarning = false; CVDSettings->SaveConfig(); } } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("NativeSerializationSkip", "Reflection-Based Only")) .ToolTipText(LOCTEXT("NativeSerializationSkipTip", "Strip natively-serialized entries; only reflection-based (property-tagged) data is displayed (safe).")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->ParticleExtraDataLoadingMode = EChaosVDParticleExtraDataLoadingMode::SerializeBinOnly; if (*bSuppressInFuture) { CVDSettings->bShowNativeSerializationWarning = false; } CVDSettings->SaveConfig(); } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] ); FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow()); return false; }))
```

<a id="sym-120448"></a>

## FChaosVDTraceProvider::ShowNativeSerializationDialog::__anond468ecbf0b02

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 776 · function

```
bool FChaosVDTraceProvider::ShowNativeSerializationDialog::__anond468ecbf0b02(float)
```

Лямбда AST · строки 776–858

```
775 Захват лямбды — [Message, WeakSettings]
777 Объявляет — TSharedPtr<bool> bSuppressInFuture = MakeShared<bool>(false);
779 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("NativeSerializationTitle", "Native-Serialized Extra Data Detected")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false);
785 Вызывает DialogWindow->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(16.f, 16.f, 16.f, 8.f) [ SNew(STextBlock).Text(Message).WrapTextAt(500.f) ] + SVerticalBox::Slot().AutoHeight().Padding(16.f, 4.f) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([bSuppressInFuture](ECheckBoxState State) { *bSuppressInFuture = (State == ECheckBoxState::Unchecked); }) [ SNew(STextBlock).Text(LOCTEXT("NativeSerializationShowWarning", "Show this warning in future")) ] ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(16.f, 8.f, 16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("NativeSerializationShowAll", "Load All")) .ToolTipText(LOCTEXT("NativeSerializationShowAllTip", "Display all extra data including native-serialized entries (may crash if struct layout changed).")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (*bSuppressInFuture) { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->bShowNativeSerializationWarning = false; CVDSettings->SaveConfig(); } } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("NativeSerializationSkip", "Reflection-Based Only")) .ToolTipText(LOCTEXT("NativeSerializationSkipTip", "Strip natively-serialized entries; only reflection-based (property-tagged) data is displayed (safe).")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->ParticleExtraDataLoadingMode = EChaosVDParticleExtraDataLoadingMode::SerializeBinOnly; if (*bSuppressInFuture) { CVDSettings->bShowNativeSerializationWarning = false; } CVDSettings->SaveConfig(); } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] )
856 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow())
857 Возвращает false
```

<a id="sym-120449"></a>

## FChaosVDTraceProvider::ShowNativeSerializationDialog::__anond468ecbf0b02::__anond468ecbf0c02

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 796 · function

```
FChaosVDTraceProvider::ShowNativeSerializationDialog::__anond468ecbf0b02::__anond468ecbf0c02(ECheckBoxState State)
```

Лямбда AST · строки 796–798

```
795 Захват лямбды — [bSuppressInFuture]
797 Записывает в *bSuppressInFuture значение (State == ECheckBoxState::Unchecked)
```

<a id="sym-120450"></a>

## FChaosVDTraceProvider::ShowNativeSerializationDialog::__anond468ecbf0b02::__anond468ecbf0d02

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 813 · function

```
FReply FChaosVDTraceProvider::ShowNativeSerializationDialog::__anond468ecbf0b02::__anond468ecbf0d02()
```

Лямбда AST · строки 813–827

```
812 Захват лямбды — [DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]
814 Если (*bSuppressInFuture)
816   Если (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get())
818     Записывает в CVDSettings->bShowNativeSerializationWarning значение false
819     Вызывает CVDSettings->SaveConfig()
822 Если (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin())
824   Вызывает DialogWindowPinned->RequestDestroyWindow()
826 Возвращает FReply::Handled()
```

<a id="sym-120451"></a>

## FChaosVDTraceProvider::ShowNativeSerializationDialog::__anond468ecbf0b02::__anond468ecbf0e02

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 836 · function

```
FReply FChaosVDTraceProvider::ShowNativeSerializationDialog::__anond468ecbf0b02::__anond468ecbf0e02()
```

Лямбда AST · строки 836–851

```
835 Захват лямбды — [DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]
837 Если (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get())
839   Записывает в CVDSettings->ParticleExtraDataLoadingMode значение EChaosVDParticleExtraDataLoadingMode::SerializeBinOnly
840   Если (*bSuppressInFuture)
842     Записывает в CVDSettings->bShowNativeSerializationWarning значение false
844   Вызывает CVDSettings->SaveConfig()
846 Если (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin())
848   Вызывает DialogWindowPinned->RequestDestroyWindow()
850 Возвращает FReply::Handled()
```

<a id="sym-120452"></a>

## FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 861 · function

```
void FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog()
```

AST · строки 861–991

```
863 Объявляет — FChaosVDSettingsManager* SettingsManager = FChaosVDSettingsManager::TryGet();
864 Объявляет — UChaosVDGeneralSettings* Settings = SettingsManager ? SettingsManager->GetSettingsObject<UChaosVDGeneralSettings>() : nullptr;
865 Если (!Settings || Settings->ParticleExtraDataLoadingMode != EChaosVDParticleExtraDataLoadingMode::SerializeBinOnly || !Settings->bShowSafeModeSkippedWarning)
868   Завершает вызов без значения
871 Объявляет — TMap<FName, FName> AllNativeTypes;
872 Перебор — for (const TPair<FStringView, TSharedPtr<FChaosVDDataProcessorBase>>& DataProcessor : RegisteredDataProcessors)
874   Если (DataProcessor.Value)
876     Вызывает DataProcessor.Value->GetPostLoadNativeTypesWithChannels(AllNativeTypes)
880 Если (AllNativeTypes.IsEmpty())
882   Завершает вызов без значения
885 Объявляет — TSet<FString> FormattedTypes;
886 Перебор — for (const TPair<FName, FName>& Pair : AllNativeTypes)
888   Если (!Pair.Value.IsNone())
890     Вызывает FormattedTypes.Add(FText::FormatOrdered( LOCTEXT("NativeTypeWithChannel", "{0} (via {1} channel)"), FText::FromName(Pair.Key), FText::FromName(Pair.Value)).ToString())
895   Иначе
897     Вызывает FormattedTypes.Add(Pair.Key.ToString())
901 Объявляет — FText Message = FText::FormatOrdered( LOCTEXT("SerializeBinOnlyStrippedMessage", "The following particle extra data types were recorded with native struct serialization " "and have been stripped because Particle Extra Data Loading Mode is set to " "Reflection-Based Only:\n\n{0}\n\n" "These entries are not shown. Native serialization reads bytes at fixed offsets -- " "if the struct layout has changed since recording, loading them may crash or display " "corrupt values.\n\n" "To load them anyway, set Particle Extra Data Loading Mode to 'Load All' in CVD " "General Settings. Only do this when the recording and viewer binaries are known to match."), FText::FromString(GenerateFormattedStringListFromSet(FormattedTypes)));
913 Объявляет — TWeakObjectPtr<UChaosVDGeneralSettings> WeakSettings(Settings);
915 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([Message, WeakSettings](float) -> bool { TSharedPtr<bool> bSuppressInFuture = MakeShared<bool>(false); TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("SerializeBinOnlyStrippedTitle", "Native-Serialized Extra Data Stripped")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false); DialogWindow->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(16.f, 16.f, 16.f, 8.f) [ SNew(STextBlock).Text(Message).WrapTextAt(500.f) ] + SVerticalBox::Slot().AutoHeight().Padding(16.f, 4.f) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([bSuppressInFuture](ECheckBoxState NewState) { *bSuppressInFuture = (NewState == ECheckBoxState::Unchecked); }) [ SNew(STextBlock).Text(LOCTEXT("SerializeBinOnlyStrippedShowWarning", "Show this warning in future")) ] ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(16.f, 8.f, 16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("SerializeBinOnlyStrippedCopyTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.f) .OnClicked_Lambda([Message]() -> FReply { FPlatformApplicationMisc::ClipboardCopy(*Message.ToString()); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SerializeBinOnlyStrippedOK", "OK")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (*bSuppressInFuture) { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->bShowSafeModeSkippedWarning = false; CVDSettings->SaveConfig(); } } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] ); FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow()); return false; }))
```

<a id="sym-120453"></a>

## FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog::__anond468ecbf0f02

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 916 · function

```
bool FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog::__anond468ecbf0f02(float)
```

Лямбда AST · строки 916–990

```
915 Захват лямбды — [Message, WeakSettings]
917 Объявляет — TSharedPtr<bool> bSuppressInFuture = MakeShared<bool>(false);
919 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("SerializeBinOnlyStrippedTitle", "Native-Serialized Extra Data Stripped")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false);
925 Вызывает DialogWindow->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(16.f, 16.f, 16.f, 8.f) [ SNew(STextBlock).Text(Message).WrapTextAt(500.f) ] + SVerticalBox::Slot().AutoHeight().Padding(16.f, 4.f) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Checked) .OnCheckStateChanged_Lambda([bSuppressInFuture](ECheckBoxState NewState) { *bSuppressInFuture = (NewState == ECheckBoxState::Unchecked); }) [ SNew(STextBlock).Text(LOCTEXT("SerializeBinOnlyStrippedShowWarning", "Show this warning in future")) ] ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(16.f, 8.f, 16.f, 16.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("SerializeBinOnlyStrippedCopyTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.f) .OnClicked_Lambda([Message]() -> FReply { FPlatformApplicationMisc::ClipboardCopy(*Message.ToString()); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("SerializeBinOnlyStrippedOK", "OK")) .OnClicked_Lambda([DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]() -> FReply { if (*bSuppressInFuture) { if (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get()) { CVDSettings->bShowSafeModeSkippedWarning = false; CVDSettings->SaveConfig(); } } if (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin()) { DialogWindowPinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] )
988 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow, FSlateApplication::Get().GetActiveTopLevelWindow())
989 Возвращает false
```

<a id="sym-120454"></a>

## FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog::__anond468ecbf0f02::__anond468ecbf1002

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 936 · function

```
FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog::__anond468ecbf0f02::__anond468ecbf1002(ECheckBoxState NewState)
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — [bSuppressInFuture]
937 Записывает в *bSuppressInFuture значение (NewState == ECheckBoxState::Unchecked)
```

<a id="sym-120455"></a>

## FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog::__anond468ecbf0f02::__anond468ecbf1102

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 953 · function

```
FReply FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog::__anond468ecbf0f02::__anond468ecbf1102()
```

Лямбда AST · строки 953–956

```
952 Захват лямбды — [Message]
954 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Message.ToString())
955 Возвращает FReply::Handled()
```

<a id="sym-120456"></a>

## FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog::__anond468ecbf0f02::__anond468ecbf1202

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 969 · function

```
FReply FChaosVDTraceProvider::ShowSerializeBinOnlyStrippedDialog::__anond468ecbf0f02::__anond468ecbf1202()
```

Лямбда AST · строки 969–983

```
968 Захват лямбды — [DialogWindowWeak = TWeakPtr<SWindow>(DialogWindow), bSuppressInFuture, WeakSettings]
970 Если (*bSuppressInFuture)
972   Если (UChaosVDGeneralSettings* CVDSettings = WeakSettings.Get())
974     Записывает в CVDSettings->bShowSafeModeSkippedWarning значение false
975     Вызывает CVDSettings->SaveConfig()
978 Если (TSharedPtr<SWindow> DialogWindowPinned = DialogWindowWeak.Pin())
980   Вызывает DialogWindowPinned->RequestDestroyWindow()
982 Возвращает FReply::Handled()
```

<a id="sym-120457"></a>

## FChaosVDTraceProvider::GetCurrentSolverStageDataForCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 993 · function

```
FChaosVDFrameStageData * FChaosVDTraceProvider::GetCurrentSolverStageDataForCurrentFrame(int32 SolverID,EChaosVDSolverStageAccessorFlags Flags)
```

AST · строки 993–1028

```
995 Объявляет — auto CreateInBetweenSolverStage = [](FChaosVDSolverFrameData& InFrameData) { // Add an empty step. It will be filled out by the particle (and later on other objects/elements) events FChaosVDFrameStageData& SolverStageData = InFrameData.SolverSteps.AddDefaulted_GetRef(); SolverStageData.StepName = TEXT("Between Stage Data"); EnumAddFlags(SolverStageData.StageFlags, EChaosVDSolverStageFlags::Open); return &SolverStageData; };
1005 Если (FChaosVDSolverFrameData* FrameData = GetCurrentSolverFrame(SolverID))
1007   Если (FrameData->SolverSteps.Num() == 0)
1009     Если (EnumHasAnyFlags(Flags, EChaosVDSolverStageAccessorFlags::CreateNewIfEmpty))
1011       Возвращает CreateInBetweenSolverStage(*FrameData)
1015   Объявляет — FChaosVDFrameStageData& CurrentSolverStage = FrameData->SolverSteps.Last();
1016   Если (EnumHasAnyFlags(CurrentSolverStage.StageFlags, EChaosVDSolverStageFlags::Open))
1018     Возвращает &CurrentSolverStage
1021   Если (EnumHasAnyFlags(Flags, EChaosVDSolverStageAccessorFlags::CreateNewIfClosed))
1023     Возвращает CreateInBetweenSolverStage(*FrameData)
1027 Возвращает nullptr
```

<a id="sym-120458"></a>

## FChaosVDTraceProvider::GetCurrentSolverStageDataForCurrentFrame::__anond468ecbf1302

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 996 · function

```
FChaosVDTraceProvider::GetCurrentSolverStageDataForCurrentFrame::__anond468ecbf1302(FChaosVDSolverFrameData& InFrameData)
```

Лямбда AST · строки 996–1003

```
995 Захват лямбды — []
998 Объявляет — FChaosVDFrameStageData& SolverStageData = InFrameData.SolverSteps.AddDefaulted_GetRef();
999 Записывает в SolverStageData.StepName значение TEXT("Between Stage Data")
1000 Вызывает EnumAddFlags(SolverStageData.StageFlags, EChaosVDSolverStageFlags::Open)
1002 Возвращает &SolverStageData
```

<a id="sym-120459"></a>

## FChaosVDTraceProvider::RegisterDefaultDataProcessorsIfNeeded

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 1030 · function

```
void FChaosVDTraceProvider::RegisterDefaultDataProcessorsIfNeeded()
```

AST · строки 1030–1092

```
1032 Если (bDefaultDataProcessorsRegistered)
1034   Завершает вызов без значения
1037 Объявляет — TSharedPtr<FChaosVDTraceImplicitObjectProcessor> ImplicitObjectProcessor = MakeShared<FChaosVDTraceImplicitObjectProcessor>();
1038 Вызывает ImplicitObjectProcessor->SetTraceProvider(AsShared())
1039 Вызывает RegisterDataProcessor(ImplicitObjectProcessor)
1041 Объявляет — TSharedPtr<FChaosVDTraceParticleDataProcessor> ParticleDataProcessor = MakeShared<FChaosVDTraceParticleDataProcessor>();
1042 Вызывает ParticleDataProcessor->SetTraceProvider(AsShared())
1043 Вызывает RegisterDataProcessor(ParticleDataProcessor)
1045 Объявляет — TSharedPtr<FChaosVDMidPhaseDataProcessor> MidPhaseDataProcessor = MakeShared<FChaosVDMidPhaseDataProcessor>();
1046 Вызывает MidPhaseDataProcessor->SetTraceProvider(AsShared())
1047 Вызывает RegisterDataProcessor(MidPhaseDataProcessor)
1049 Объявляет — TSharedPtr<FChaosVDConstraintDataProcessor> ConstraintDataProcessor = MakeShared<FChaosVDConstraintDataProcessor>();
1050 Вызывает ConstraintDataProcessor->SetTraceProvider(AsShared())
1051 Вызывает RegisterDataProcessor(ConstraintDataProcessor)
1053 Объявляет — TSharedPtr<FChaosVDSceneQueryDataProcessor> SceneQueryDataProcessor = MakeShared<FChaosVDSceneQueryDataProcessor>();
1054 Вызывает SceneQueryDataProcessor->SetTraceProvider(AsShared())
1055 Вызывает RegisterDataProcessor(SceneQueryDataProcessor)
1057 Объявляет — TSharedPtr<FChaosVDSceneQueryVisitDataProcessor> SceneQueryVisitDataProcessor = MakeShared<FChaosVDSceneQueryVisitDataProcessor>();
1058 Вызывает SceneQueryVisitDataProcessor->SetTraceProvider(AsShared())
1059 Вызывает RegisterDataProcessor(SceneQueryVisitDataProcessor)
1061 Объявляет — TSharedPtr<FChaosVDSerializedNameEntryDataProcessor> NameEntryDataProcessor = MakeShared<FChaosVDSerializedNameEntryDataProcessor>();
1062 Вызывает NameEntryDataProcessor->SetTraceProvider(AsShared())
1063 Вызывает RegisterDataProcessor(NameEntryDataProcessor)
1065 Объявляет — TSharedPtr<FChaosVDJointConstraintDataProcessor> JointConstraintDataProcessor = MakeShared<FChaosVDJointConstraintDataProcessor>();
1066 Вызывает JointConstraintDataProcessor->SetTraceProvider(AsShared())
1067 Вызывает RegisterDataProcessor(JointConstraintDataProcessor)
1069 Объявляет — TSharedPtr<FChaosVDCharacterGroundConstraintDataProcessor> CharacterGroundConstraintDataProcessor = MakeShared<FChaosVDCharacterGroundConstraintDataProcessor>();
1070 Вызывает CharacterGroundConstraintDataProcessor->SetTraceProvider(AsShared())
1071 Вызывает RegisterDataProcessor(CharacterGroundConstraintDataProcessor)
1073 Объявляет — TSharedPtr<FChaosVDArchiveHeaderProcessor> ArchiveHeaderDataProcessor = MakeShared<FChaosVDArchiveHeaderProcessor>();
1074 Вызывает ArchiveHeaderDataProcessor->SetTraceProvider(AsShared())
1075 Вызывает RegisterDataProcessor(ArchiveHeaderDataProcessor)
1077 Объявляет — TSharedPtr<FChaosVDCollisionChannelsInfoDataProcessor> CollisionChannelsInfoDataProcessor = MakeShared<FChaosVDCollisionChannelsInfoDataProcessor>();
1078 Вызывает CollisionChannelsInfoDataProcessor->SetTraceProvider(AsShared())
1079 Вызывает RegisterDataProcessor(CollisionChannelsInfoDataProcessor)
1081 Объявляет — TSharedPtr<FChaosVDParticleMetadataProcessor> ParticleMetadataProcessor = MakeShared<FChaosVDParticleMetadataProcessor>();
1082 Вызывает ParticleMetadataProcessor->SetTraceProvider(AsShared())
1083 Вызывает RegisterDataProcessor(ParticleMetadataProcessor)
1085 Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([this](const TSharedRef<FChaosVDExtension>& Extension) { Extension->RegisterDataProcessorsInstancesForProvider(StaticCastSharedRef<FChaosVDTraceProvider>(AsShared())); return true; })
1091 Записывает в bDefaultDataProcessorsRegistered значение true
```

<a id="sym-120460"></a>

## FChaosVDTraceProvider::RegisterDefaultDataProcessorsIfNeeded::__anond468ecbf1402

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 1086 · function

```
FChaosVDTraceProvider::RegisterDefaultDataProcessorsIfNeeded::__anond468ecbf1402(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 1086–1089

```
1085 Захват лямбды — [this]
1087 Вызывает Extension->RegisterDataProcessorsInstancesForProvider(StaticCastSharedRef<FChaosVDTraceProvider>(AsShared()))
1088 Возвращает true
```

<a id="sym-120461"></a>

## FChaosVDTraceProvider::EnqueueGameFrameForProcessing

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 1094 · function

```
void FChaosVDTraceProvider::EnqueueGameFrameForProcessing(const TSharedPtr<FChaosVDGameFrameData> & FrameData)
```

AST · строки 1094–1099

```
1096 Записывает в CurrentGameFrame значение FrameData
1097 Вызывает CurrentGameFrameQueue.Enqueue(FrameData)
1098 Операция — CurrentGameFrameQueueSize++
```

<a id="sym-120462"></a>

## FChaosVDTraceProvider::DeQueueGameFrameForProcessing

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/ChaosVDTraceProvider.cpp, строка 1101 · function

```
void FChaosVDTraceProvider::DeQueueGameFrameForProcessing(TSharedPtr<FChaosVDGameFrameData> & OutFrameData)
```

AST · строки 1101–1105

```
1103 Вызывает CurrentGameFrameQueue.Dequeue(OutFrameData)
1104 Операция — CurrentGameFrameQueueSize--
```

<a id="sym-120463"></a>

## Chaos::VisualDebugger::Private::PopulateInnerVersionsSet

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDArchiveHeaderProcessor.cpp, строка 9 · function

```
void Chaos::VisualDebugger::Private::PopulateInnerVersionsSet(const FChaosVDArchiveHeader & InHeader,TSet<FGuid> & OutInnerVersionsKeys)
```

AST · строки 9–18

```
11 Объявляет — const FCustomVersionArray& CustomVersions = InHeader.CustomVersionContainer.GetAllVersions();
12 Вызывает OutInnerVersionsKeys.Reserve(CustomVersions.Num())
14 Вызывает Algo::Transform(CustomVersions, OutInnerVersionsKeys, [](const FCustomVersion& Version)-> FGuid { return Version.Key; })
```

<a id="sym-120464"></a>

## Chaos::VisualDebugger::Private::PopulateInnerVersionsSet::__anon7b877b6c0102

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDArchiveHeaderProcessor.cpp, строка 15 · function

```
FGuid Chaos::VisualDebugger::Private::PopulateInnerVersionsSet::__anon7b877b6c0102(const FCustomVersion& Version)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — []
16 Возвращает Version.Key
```

<a id="sym-120465"></a>

## Chaos::VisualDebugger::Private::IsCompatibleHeader

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDArchiveHeaderProcessor.cpp, строка 20 · function

```
bool Chaos::VisualDebugger::Private::IsCompatibleHeader(const FChaosVDArchiveHeader & InHeaderA,const FChaosVDArchiveHeader & InHeaderB)
```

AST · строки 20–35

```
23 Если (InHeaderA.EngineVersion.ExactMatch(InHeaderB.EngineVersion))
25   Объявляет — TSet<FGuid> VersionsASet;
26   Вызывает PopulateInnerVersionsSet(InHeaderA, VersionsASet)
28   Объявляет — TSet<FGuid> VersionsBSet;
29   Вызывает PopulateInnerVersionsSet(InHeaderB, VersionsBSet)
31   Возвращает VersionsASet.Num() == VersionsBSet.Num() && VersionsASet.Includes(VersionsBSet)
34 Возвращает false
```

<a id="sym-120466"></a>

## FChaosVDArchiveHeaderProcessor::FChaosVDArchiveHeaderProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDArchiveHeaderProcessor.cpp, строка 38 · function

```
FChaosVDArchiveHeaderProcessor::FChaosVDArchiveHeaderProcessor()
```

AST · строки 38–40

```
38 Инициализирует — : FChaosVDDataProcessorBase(Chaos::VisualDebugger::FChaosVDArchiveHeader::WrapperTypeName)
39 Пустое тело функции.
```

<a id="sym-120467"></a>

## FChaosVDArchiveHeaderProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDArchiveHeaderProcessor.cpp, строка 42 · function

```
bool FChaosVDArchiveHeaderProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 42–73

```
44 Объявляет — using namespace Chaos::VisualDebugger;
46 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
48 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
49 Если (!ensure(ProviderSharedPtr.IsValid()))
51   Возвращает false
54 Объявляет — FChaosVDArchiveHeader RecordedHeaderData;
55 Объявляет — const bool bSuccess = ReadDataFromBuffer(InData, RecordedHeaderData, ProviderSharedPtr.ToSharedRef());
60 Объявляет — constexpr int64 DataExpectedToBeProcessedAtThisPoint = 0;
65 Если (!ensure(ProviderSharedPtr->GetDataProcessedSoFarNum() == DataExpectedToBeProcessedAtThisPoint))
67   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%ls] Processed an archive header while the recording already had data loaded. That initially loaded data used the default header and serialization errors might have occured | This should not happen...", ANSI_TO_TCHAR(__FUNCTION__))
70 Вызывает ProviderSharedPtr->SetHeaderData(RecordedHeaderData)
72 Возвращает bSuccess
```

<a id="sym-120468"></a>

## FChaosVDArchiveHeaderProcessor::FChaosVDArchiveHeaderProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDArchiveHeaderProcessor.h, строка 12 · prototype

```
FChaosVDArchiveHeaderProcessor::FChaosVDArchiveHeaderProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120466)

<a id="sym-120469"></a>

## FChaosVDArchiveHeaderProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDArchiveHeaderProcessor.h, строка 14 · prototype

```
bool FChaosVDArchiveHeaderProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120467)

<a id="sym-120470"></a>

## FChaosVDCharacterGroundConstraintDataProcessor::FChaosVDCharacterGroundConstraintDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCharacterGroundConstraintDataProcessor.cpp, строка 9 · function

```
FChaosVDCharacterGroundConstraintDataProcessor::FChaosVDCharacterGroundConstraintDataProcessor()
```

AST · строки 9–12

```
10 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDCharacterGroundConstraint::WrapperTypeName)
11 Пустое тело функции.
```

<a id="sym-120471"></a>

## FChaosVDCharacterGroundConstraintDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCharacterGroundConstraintDataProcessor.cpp, строка 14 · function

```
bool FChaosVDCharacterGroundConstraintDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 14–38

```
16 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
18 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
19 Если (!ensure(ProviderSharedPtr.IsValid()))
21   Возвращает false
24 Объявляет — TSharedPtr<FChaosVDCharacterGroundConstraint> Constraint = MakeShared<FChaosVDCharacterGroundConstraint>();
25 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *Constraint, ProviderSharedPtr.ToSharedRef());
27 Если (bSuccess)
29   Записывает в Constraint->SolverID значение ProviderSharedPtr->GetRemappedSolverID(Constraint->SolverID)
31   Если (FChaosVDSolverFrameData* CurrentFrameData = ProviderSharedPtr->GetCurrentSolverFrame(Constraint->SolverID))
33     Вызывает CurrentFrameData->RecordedCharacterGroundConstraints.Add(Constraint)
37 Возвращает bSuccess
```

<a id="sym-120472"></a>

## FChaosVDCharacterGroundConstraintDataProcessor::FChaosVDCharacterGroundConstraintDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCharacterGroundConstraintDataProcessor.h, строка 17 · prototype

```
FChaosVDCharacterGroundConstraintDataProcessor::FChaosVDCharacterGroundConstraintDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120470)

<a id="sym-120473"></a>

## FChaosVDCharacterGroundConstraintDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCharacterGroundConstraintDataProcessor.h, строка 19 · prototype

```
bool FChaosVDCharacterGroundConstraintDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120471)

<a id="sym-120474"></a>

## FChaosVDCollisionChannelsInfoDataProcessor::FChaosVDCollisionChannelsInfoDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCollisionChannelsInfoDataProcessor.cpp, строка 9 · function

```
FChaosVDCollisionChannelsInfoDataProcessor::FChaosVDCollisionChannelsInfoDataProcessor()
```

AST · строки 9–12

```
9 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDCollisionChannelsInfoContainer::WrapperTypeName)
10 Пустое тело функции.
```

<a id="sym-120475"></a>

## FChaosVDCollisionChannelsInfoDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCollisionChannelsInfoDataProcessor.cpp, строка 14 · function

```
bool FChaosVDCollisionChannelsInfoDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 14–61

```
16 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
18 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
19 Если (!ensure(ProviderSharedPtr.IsValid()))
21   Возвращает false
24 Объявляет — const bool bNeedsLoadingOrderFixup = ProviderSharedPtr->GetDataProcessedSoFarNum() == 0;
26 Если (bNeedsLoadingOrderFixup)
31   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, WeakTraceProvider = ProviderSharedPtr.ToWeakPtr()](float DeltaTime) { TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = WeakTraceProvider.Pin(); if (ProviderSharedPtr) { if (!ProcessPendingCollisionChannelData(PendingCollisionChannelDataToProcess)) { UE_LOGF(LogChaosVDEditor, Warning, "[%s] Failed to process deferred collision channel data.", __func__); ProviderSharedPtr->TypesFailedToSerialize.Add(FString(CompatibleType)); } ProviderSharedPtr->DataProcessedSoFarCounter++; PendingCollisionChannelDataToProcess.Empty(); } return false; }))
50   Записывает в PendingCollisionChannelDataToProcess значение InData
51   Операция — ProviderSharedPtr->DataProcessedSoFarCounter--
53   Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%s] Deferring loading collision channel data to the next frame, because the archive header is not loaded yet.", __func__)
55   Возвращает true
57 Иначе
59   Возвращает ProcessPendingCollisionChannelData(InData)
```

<a id="sym-120476"></a>

## FChaosVDCollisionChannelsInfoDataProcessor::ProcessRawData::__anon6d068d1f0102

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCollisionChannelsInfoDataProcessor.cpp, строка 32 · function

```
FChaosVDCollisionChannelsInfoDataProcessor::ProcessRawData::__anon6d068d1f0102(float DeltaTime)
```

Лямбда AST · строки 32–48

```
31 Захват лямбды — [this, WeakTraceProvider = ProviderSharedPtr.ToWeakPtr()]
33 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = WeakTraceProvider.Pin();
35 Если (ProviderSharedPtr)
37   Если (!ProcessPendingCollisionChannelData(PendingCollisionChannelDataToProcess))
39     Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%s] Failed to process deferred collision channel data.", __func__)
40     Вызывает ProviderSharedPtr->TypesFailedToSerialize.Add(FString(CompatibleType))
43   Операция — ProviderSharedPtr->DataProcessedSoFarCounter++
44   Вызывает PendingCollisionChannelDataToProcess.Empty()
47 Возвращает false
```

<a id="sym-120477"></a>

## FChaosVDCollisionChannelsInfoDataProcessor::ProcessPendingCollisionChannelData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCollisionChannelsInfoDataProcessor.cpp, строка 63 · function

```
bool FChaosVDCollisionChannelsInfoDataProcessor::ProcessPendingCollisionChannelData(const TArray<uint8> & InData)
```

AST · строки 63–94

```
65 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
66 Объявляет — TSharedPtr<FChaosVDRecording> RecordingInstancePtr = ProviderSharedPtr ? ProviderSharedPtr->GetRecordingForSession() : nullptr;
67 Если (!ensure(ProviderSharedPtr))
69   Возвращает false
72 Объявляет — TSharedPtr<FChaosVDCollisionChannelsInfoContainer> CollisionChannelsData = MakeShared<FChaosVDCollisionChannelsInfoContainer>();
73 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *CollisionChannelsData, ProviderSharedPtr.ToSharedRef());
75 Если (bSuccess)
77   Если (RecordingInstancePtr->GetCollisionChannelsInfoContainer())
79     Объявляет — EChaosVDRecordingAttributes RecordingAttributes = RecordingInstancePtr->GetAttributes();
80     Если (EnumHasAnyFlags(RecordingAttributes, EChaosVDRecordingAttributes::Merged))
82       Вызывает UE_LOGF(LogChaosVDEditor, Warning, "[%s] Multiple Collision data channel in multi file mode is not supported yet. \n The collision channel data from the last loaded recording will be used. This is used for to decode collision channels ids into names, \n so as long the recordings are from the same build, this warning should not cause issues.", __func__)
84     Иначе
86       Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%s] Collision channel data already loaded. This should not happen. Was the collision data serialized twice?", __func__)
90   Вызывает ProviderSharedPtr->GetRecordingForSession()->SetCollisionChannelsInfoContainer(CollisionChannelsData)
93 Возвращает bSuccess
```

<a id="sym-120478"></a>

## FChaosVDCollisionChannelsInfoDataProcessor::FChaosVDCollisionChannelsInfoDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCollisionChannelsInfoDataProcessor.h, строка 14 · prototype

```
FChaosVDCollisionChannelsInfoDataProcessor::FChaosVDCollisionChannelsInfoDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120474)

<a id="sym-120479"></a>

## FChaosVDCollisionChannelsInfoDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCollisionChannelsInfoDataProcessor.h, строка 16 · prototype

```
bool FChaosVDCollisionChannelsInfoDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120475)

<a id="sym-120480"></a>

## FChaosVDCollisionChannelsInfoDataProcessor::ProcessPendingCollisionChannelData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDCollisionChannelsInfoDataProcessor.h, строка 20 · prototype

```
bool FChaosVDCollisionChannelsInfoDataProcessor::ProcessPendingCollisionChannelData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120477)

<a id="sym-120481"></a>

## FChaosVDConstraintDataProcessor::FChaosVDConstraintDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDConstraintDataProcessor.cpp, строка 10 · function

```
FChaosVDConstraintDataProcessor::FChaosVDConstraintDataProcessor()
```

AST · строки 10–12

```
10 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDConstraint::WrapperTypeName)
11 Пустое тело функции.
```

<a id="sym-120482"></a>

## FChaosVDConstraintDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDConstraintDataProcessor.cpp, строка 14 · function

```
bool FChaosVDConstraintDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 14–41

```
16 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
18 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
19 Если (!ensure(ProviderSharedPtr.IsValid()))
21   Возвращает false
24 Объявляет — FChaosVDConstraint RecordedConstraint;
25 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, RecordedConstraint, ProviderSharedPtr.ToSharedRef());
27 Если (bSuccess)
29   Записывает в RecordedConstraint.SolverID значение ProviderSharedPtr->GetRemappedSolverID(RecordedConstraint.SolverID)
31   Объявляет — FChaosVDFrameStageData* CurrentSolverStage = ProviderSharedPtr->GetCurrentSolverStageDataForCurrentFrame(RecordedConstraint.SolverID, EChaosVDSolverStageAccessorFlags::None);
33   Если (ensureMsgf(CurrentSolverStage, TEXT("A MidPhase was traced without a valid step scope")))
35     Вызывает AddConstraintToParticleIDMap(RecordedConstraint, RecordedConstraint.Particle0Index, *CurrentSolverStage)
36     Вызывает AddConstraintToParticleIDMap(RecordedConstraint, RecordedConstraint.Particle1Index, *CurrentSolverStage)
40 Возвращает bSuccess
```

<a id="sym-120483"></a>

## FChaosVDConstraintDataProcessor::AddConstraintToParticleIDMap

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDConstraintDataProcessor.cpp, строка 43 · function

```
void FChaosVDConstraintDataProcessor::AddConstraintToParticleIDMap(const FChaosVDConstraint & InConstraintData,int32 ParticleID,FChaosVDFrameStageData & InSolverStageData)
```

AST · строки 43–53

```
45 Если (TArray<FChaosVDConstraint>* ParticleConstraints = InSolverStageData.RecordedConstraintsByParticleID.Find(ParticleID))
47   Вызывает ParticleConstraints->Add(InConstraintData)
49 Иначе
51   Вызывает InSolverStageData.RecordedConstraintsByParticleID.Add(ParticleID, { InConstraintData })
```

<a id="sym-120484"></a>

## FChaosVDConstraintDataProcessor::FChaosVDConstraintDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDConstraintDataProcessor.h, строка 16 · prototype

```
FChaosVDConstraintDataProcessor::FChaosVDConstraintDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120481)

<a id="sym-120485"></a>

## FChaosVDConstraintDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDConstraintDataProcessor.h, строка 18 · prototype

```
bool FChaosVDConstraintDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120482)

<a id="sym-120486"></a>

## FChaosVDConstraintDataProcessor::AddConstraintToParticleIDMap

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDConstraintDataProcessor.h, строка 20 · prototype

```
void FChaosVDConstraintDataProcessor::AddConstraintToParticleIDMap(const FChaosVDConstraint & InConstraintData,int32 ParticleID,FChaosVDFrameStageData & InSolverStageData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120483)

<a id="sym-120487"></a>

## FChaosVDDataProcessorBase::~FChaosVDDataProcessorBase

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDDataProcessorBase.cpp, строка 5 · function

```
FChaosVDDataProcessorBase::~FChaosVDDataProcessorBase()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-120488"></a>

## FChaosVDDataProcessorBase::GetCompatibleTypeName

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDDataProcessorBase.cpp, строка 9 · function

```
FStringView FChaosVDDataProcessorBase::GetCompatibleTypeName() const
```

AST · строки 9–12

```
11 Возвращает CompatibleType
```

<a id="sym-120489"></a>

## FChaosVDDataProcessorBase::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDDataProcessorBase.cpp, строка 14 · function

```
bool FChaosVDDataProcessorBase::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 14–18

```
16 Обновляет ProcessedBytes операцией += с InData.Num()
17 Возвращает true
```

<a id="sym-120490"></a>

## FChaosVDDataProcessorBase::GetProcessedBytes

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDDataProcessorBase.cpp, строка 20 · function

```
uint64 FChaosVDDataProcessorBase::GetProcessedBytes() const
```

AST · строки 20–23

```
22 Возвращает ProcessedBytes
```

<a id="sym-120491"></a>

## FChaosVDDataProcessorBase::SetTraceProvider

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDDataProcessorBase.cpp, строка 25 · function

```
void FChaosVDDataProcessorBase::SetTraceProvider(const TSharedPtr<FChaosVDTraceProvider> & InProvider)
```

Выполняет присваивание TraceProvider из InProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в TraceProvider значение InProvider
```

<a id="sym-120492"></a>

## FChaosVDGenericDataProcessor::FChaosVDGenericDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDDataProcessorBase.cpp, строка 30 · function

```
FChaosVDGenericDataProcessor::FChaosVDGenericDataProcessor(FStringView InCompatibleType,const TFunction<bool (const TArray<uint8> &)> & InProcessDataCallback)
```

AST · строки 30–32

```
30 Инициализирует — : FChaosVDDataProcessorBase(InCompatibleType), ProcessDataCallback(InProcessDataCallback)
31 Пустое тело функции.
```

<a id="sym-120493"></a>

## FChaosVDGenericDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDDataProcessorBase.cpp, строка 34 · function

```
bool FChaosVDGenericDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 34–37

```
36 Возвращает FChaosVDDataProcessorBase::ProcessRawData(InData) && ProcessDataCallback && ProcessDataCallback(InData)
```

<a id="sym-120494"></a>

## FChaosVDJointConstraintDataProcessor::FChaosVDJointConstraintDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDJointConstraintDataProcessor.cpp, строка 9 · function

```
FChaosVDJointConstraintDataProcessor::FChaosVDJointConstraintDataProcessor()
```

AST · строки 9–12

```
10 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDJointConstraint::WrapperTypeName)
11 Пустое тело функции.
```

<a id="sym-120495"></a>

## FChaosVDJointConstraintDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDJointConstraintDataProcessor.cpp, строка 14 · function

```
bool FChaosVDJointConstraintDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 14–40

```
16 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
18 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
19 Если (!ensure(ProviderSharedPtr.IsValid()))
21   Возвращает false
24 Объявляет — TSharedPtr<FChaosVDJointConstraint> JointConstraint = MakeShared<FChaosVDJointConstraint>();
25 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *JointConstraint, ProviderSharedPtr.ToSharedRef());
27 Если (bSuccess)
29   Записывает в JointConstraint->SolverID значение ProviderSharedPtr->GetRemappedSolverID(JointConstraint->SolverID)
31   Объявляет — FChaosVDFrameStageData* CurrentSolverStage = ProviderSharedPtr->GetCurrentSolverStageDataForCurrentFrame(JointConstraint->SolverID, EChaosVDSolverStageAccessorFlags::None);
33   Если (ensureMsgf(CurrentSolverStage, TEXT("A Joint Constraint was traced without a valid step scope")))
35     Вызывает CurrentSolverStage->RecordedJointConstraints.Add(JointConstraint)
39 Возвращает bSuccess
```

<a id="sym-120496"></a>

## FChaosVDJointConstraintDataProcessor::FChaosVDJointConstraintDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDJointConstraintDataProcessor.h, строка 17 · prototype

```
FChaosVDJointConstraintDataProcessor::FChaosVDJointConstraintDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120494)

<a id="sym-120497"></a>

## FChaosVDJointConstraintDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDJointConstraintDataProcessor.h, строка 19 · prototype

```
bool FChaosVDJointConstraintDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120495)

<a id="sym-120498"></a>

## FChaosVDMidPhaseDataProcessor::FChaosVDMidPhaseDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDMidPhaseDataProcessor.cpp, строка 9 · function

```
FChaosVDMidPhaseDataProcessor::FChaosVDMidPhaseDataProcessor()
```

AST · строки 9–11

```
9 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDParticlePairMidPhase::WrapperTypeName)
10 Пустое тело функции.
```

<a id="sym-120499"></a>

## FChaosVDMidPhaseDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDMidPhaseDataProcessor.cpp, строка 13 · function

```
bool FChaosVDMidPhaseDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 13–43

```
15 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
17 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
18 Если (!ensure(ProviderSharedPtr.IsValid()))
20   Возвращает false
23 Объявляет — TSharedPtr<FChaosVDParticlePairMidPhase> MidPhase = MakeShared<FChaosVDParticlePairMidPhase>();
25 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *MidPhase, ProviderSharedPtr.ToSharedRef());
27 Если (bSuccess)
29   Записывает в MidPhase->SolverID значение ProviderSharedPtr->GetRemappedSolverID(MidPhase->SolverID)
31   Объявляет — FChaosVDFrameStageData* CurrentSolverStage = ProviderSharedPtr->GetCurrentSolverStageDataForCurrentFrame(MidPhase->SolverID, EChaosVDSolverStageAccessorFlags::None);
33   Если (ensureMsgf(CurrentSolverStage, TEXT("A MidPhase was traced without a valid step scope")))
35     Вызывает CurrentSolverStage->RecordedMidPhases.Add(MidPhase)
37     Вызывает AddMidPhaseToParticleIDMap(MidPhase, MidPhase->Particle0Idx, *CurrentSolverStage)
38     Вызывает AddMidPhaseToParticleIDMap(MidPhase, MidPhase->Particle1Idx, *CurrentSolverStage)
42 Возвращает bSuccess
```

<a id="sym-120500"></a>

## FChaosVDMidPhaseDataProcessor::AddMidPhaseToParticleIDMap

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDMidPhaseDataProcessor.cpp, строка 45 · function

```
void FChaosVDMidPhaseDataProcessor::AddMidPhaseToParticleIDMap(const TSharedPtr<FChaosVDParticlePairMidPhase> & MidPhaseData,int32 ParticleID,FChaosVDFrameStageData & InSolverStageData)
```

AST · строки 45–55

```
47 Если (TArray<TSharedPtr<FChaosVDParticlePairMidPhase>>* ParticleMidPhases = InSolverStageData.RecordedMidPhasesByParticleID.Find(ParticleID))
49   Вызывает ParticleMidPhases->Add(MidPhaseData)
51 Иначе
53   Вызывает InSolverStageData.RecordedMidPhasesByParticleID.Add(ParticleID, { MidPhaseData })
```

<a id="sym-120501"></a>

## FChaosVDMidPhaseDataProcessor::FChaosVDMidPhaseDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDMidPhaseDataProcessor.h, строка 17 · prototype

```
FChaosVDMidPhaseDataProcessor::FChaosVDMidPhaseDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120498)

<a id="sym-120502"></a>

## FChaosVDMidPhaseDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDMidPhaseDataProcessor.h, строка 19 · prototype

```
bool FChaosVDMidPhaseDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120499)

<a id="sym-120503"></a>

## FChaosVDMidPhaseDataProcessor::AddMidPhaseToParticleIDMap

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDMidPhaseDataProcessor.h, строка 21 · prototype

```
void FChaosVDMidPhaseDataProcessor::AddMidPhaseToParticleIDMap(const TSharedPtr<FChaosVDParticlePairMidPhase> & MidPhaseData,int32 ParticleID,FChaosVDFrameStageData & InSolverStageData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120500)

<a id="sym-120504"></a>

## FChaosVDParticleExtraDataProcessor::FChaosVDParticleExtraDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.cpp, строка 15 · function

```
FChaosVDParticleExtraDataProcessor::FChaosVDParticleExtraDataProcessor()
```

AST · строки 15–27

```
16 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDParticleExtraData::WrapperTypeName) , CachedLoadingMode(EChaosVDParticleExtraDataLoadingMode::SerializeBinOnly)
20 Записывает в bBackwardsCompatible значение false
22 Если (UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
24   Записывает в CachedLoadingMode значение Settings->ParticleExtraDataLoadingMode
25   Вызывает Settings->OnSettingsChanged().AddRaw(this, &FChaosVDParticleExtraDataProcessor::HandleSettingsChanged)
```

<a id="sym-120505"></a>

## FChaosVDParticleExtraDataProcessor::~FChaosVDParticleExtraDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.cpp, строка 29 · function

```
FChaosVDParticleExtraDataProcessor::~FChaosVDParticleExtraDataProcessor()
```

AST · строки 29–35

```
31 Если (UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
33   Вызывает Settings->OnSettingsChanged().RemoveAll(this)
```

<a id="sym-120506"></a>

## FChaosVDParticleExtraDataProcessor::HandleSettingsChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.cpp, строка 37 · function

```
void FChaosVDParticleExtraDataProcessor::HandleSettingsChanged(UObject * InSettings)
```

AST · строки 37–43

```
39 Если (const UChaosVDGeneralSettings* Settings = Cast<UChaosVDGeneralSettings>(InSettings))
41   Записывает в CachedLoadingMode значение Settings->ParticleExtraDataLoadingMode
```

<a id="sym-120507"></a>

## FChaosVDParticleExtraDataProcessor::ShouldAlwaysSkip

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.cpp, строка 45 · function

```
bool FChaosVDParticleExtraDataProcessor::ShouldAlwaysSkip() const
```

Результат определяет оператор == для левого операнда CachedLoadingMode и правого операнда EChaosVDParticleExtraDataLoadingMode::SkipAll.

AST · строки 45–48

```
47 Возвращает CachedLoadingMode == EChaosVDParticleExtraDataLoadingMode::SkipAll
```

<a id="sym-120508"></a>

## FChaosVDParticleExtraDataProcessor::IsBackwardsCompatible

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.cpp, строка 50 · function

```
bool FChaosVDParticleExtraDataProcessor::IsBackwardsCompatible() const
```

Результат определяет оператор == для левого операнда CachedLoadingMode и правого операнда EChaosVDParticleExtraDataLoadingMode::SerializeBinOnly.

AST · строки 50–56

```
55 Возвращает CachedLoadingMode == EChaosVDParticleExtraDataLoadingMode::SerializeBinOnly
```

<a id="sym-120509"></a>

## FChaosVDParticleExtraDataProcessor::GetPostLoadNativeTypesWithChannels

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.cpp, строка 58 · function

```
void FChaosVDParticleExtraDataProcessor::GetPostLoadNativeTypesWithChannels(TMap<FName,FName> & OutTypeToChannel) const
```

Передаёт управление OutTypeToChannel.Append с аргументами NativeTypesToChannel. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает OutTypeToChannel.Append(NativeTypesToChannel)
```

<a id="sym-120510"></a>

## FChaosVDParticleExtraDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.cpp, строка 63 · function

```
bool FChaosVDParticleExtraDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 63–119

```
65 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
67 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
68 Если (!ensure(ProviderSharedPtr.IsValid()))
70   Возвращает false
73 Объявляет — const TSharedPtr<FChaosVDParticleExtraData> ExtraData = MakeShared<FChaosVDParticleExtraData>();
74 Объявляет — const bool bSuccess = ReadDataFromBuffer(InData, *ExtraData, ProviderSharedPtr.ToSharedRef());
76 Если (bSuccess && ExtraData->HasValidData())
78   Если (FChaosVDSolverFrameData* SolverFrame = ProviderSharedPtr->GetCurrentSolverFrame(ExtraData->SolverID))
80     Если (TSharedPtr<FChaosVDParticleExtraDataContainer> Container = SolverFrame->GetCustomData().GetOrAddDefaultData<FChaosVDParticleExtraDataContainer>())
85       Если (!Container->NameTable)
87         Записывает в Container->NameTable значение ProviderSharedPtr->GetNameTableInstance()
90       Вызывает Container->DataBySolverAndParticleID.FindOrAdd(ExtraData->SolverID).Add(ExtraData->ParticleID, ExtraData)
92       Объявляет — const bool bFilterNative = CachedLoadingMode == EChaosVDParticleExtraDataLoadingMode::SerializeBinOnly;
94       Перебор — for (FChaosVDExtraDataCategory& Category : ExtraData->Categories)
97         Перебор — for (const FChaosVDExtraDataStructEntry& Entry : Category.Entries)
99           Если (Entry.SerializationMode == EChaosVDExtraDataSerializationMode::NativeSerialization)
101             Записывает в NativeTypesToChannel.FindOrAdd(Entry.StructTypePath) значение Category.SourceChannelId
102             Вызывает Container->NativeSerializedStructTypes.Add(Entry.StructTypePath)
106         Если (bFilterNative)
108           Вызывает Category.Entries.RemoveAll([](const FChaosVDExtraDataStructEntry& Entry) { return Entry.SerializationMode == EChaosVDExtraDataSerializationMode::NativeSerialization; })
118 Возвращает bSuccess
```

<a id="sym-120511"></a>

## FChaosVDParticleExtraDataProcessor::ProcessRawData::__anon0a2c61130102

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleExtraDataProcessor.cpp, строка 109 · function

```
FChaosVDParticleExtraDataProcessor::ProcessRawData::__anon0a2c61130102(const FChaosVDExtraDataStructEntry& Entry)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — []
110 Возвращает Entry.SerializationMode == EChaosVDExtraDataSerializationMode::NativeSerialization
```

<a id="sym-120512"></a>

## FChaosVDParticleMetadataProcessor::FChaosVDParticleMetadataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleMetadataProcessor.cpp, строка 5 · function

```
FChaosVDParticleMetadataProcessor::FChaosVDParticleMetadataProcessor()
```

AST · строки 5–7

```
5 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDParticleMetadata::WrapperTypeName)
6 Пустое тело функции.
```

<a id="sym-120513"></a>

## FChaosVDParticleMetadataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleMetadataProcessor.cpp, строка 9 · function

```
bool FChaosVDParticleMetadataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 9–28

```
11 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
13 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
14 Если (!ensure(ProviderSharedPtr.IsValid()))
16   Возвращает false
19 Объявляет — TSharedPtr<FChaosVDParticleMetadata> ParticleMetaData = MakeShared<FChaosVDParticleMetadata>();
20 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *ParticleMetaData, ProviderSharedPtr.ToSharedRef());
22 Если (bSuccess)
24   Вызывает ProviderSharedPtr->AddParticleMetadata(ParticleMetaData->MetadataID, ParticleMetaData)
27 Возвращает bSuccess
```

<a id="sym-120514"></a>

## FChaosVDParticleMetadataProcessor::~FChaosVDParticleMetadataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleMetadataProcessor.h, строка 13 · prototype

```
FChaosVDParticleMetadataProcessor::~FChaosVDParticleMetadataProcessor()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-120515"></a>

## FChaosVDParticleMetadataProcessor::FChaosVDParticleMetadataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleMetadataProcessor.h, строка 14 · prototype

```
FChaosVDParticleMetadataProcessor::FChaosVDParticleMetadataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120512)

<a id="sym-120516"></a>

## FChaosVDParticleMetadataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDParticleMetadataProcessor.h, строка 16 · prototype

```
bool FChaosVDParticleMetadataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120513)

<a id="sym-120517"></a>

## FChaosVDSceneQueryDataProcessor::FChaosVDSceneQueryDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSceneQueryDataProcessor.cpp, строка 12 · function

```
FChaosVDSceneQueryDataProcessor::FChaosVDSceneQueryDataProcessor()
```

AST · строки 12–14

```
12 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDQueryDataWrapper::WrapperTypeName)
13 Пустое тело функции.
```

<a id="sym-120518"></a>

## FChaosVDSceneQueryDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSceneQueryDataProcessor.cpp, строка 16 · function

```
bool FChaosVDSceneQueryDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 16–58

```
18 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
20 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
21 Если (!ensure(ProviderSharedPtr.IsValid()))
23   Возвращает false
26 Объявляет — const TSharedPtr<FChaosVDQueryDataWrapper> QueryData = MakeShared<FChaosVDQueryDataWrapper>();
27 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *QueryData, ProviderSharedPtr.ToSharedRef());
29 Если (bSuccess)
31   Если (TSharedPtr<FChaosVDGameFrameData> CurrentFrameData = ProviderSharedPtr->GetCurrentGameFrame().Pin())
33     Если (TSharedPtr<FChaosVDSceneQueriesDataContainer> SQDataContainer = CurrentFrameData->GetCustomDataHandler().GetOrAddDefaultData<FChaosVDSceneQueriesDataContainer>())
35       Записывает в QueryData->WorldSolverID значение ProviderSharedPtr->GetRemappedSolverID(QueryData->WorldSolverID)
38       Если (QueryData->ParentQueryID != INDEX_NONE)
40         Если (TMap<int32, TSharedPtr<FChaosVDQueryDataWrapper>>* ParentQueryDataByQueryIDPtr = SQDataContainer->RecordedSceneQueriesBySolverID.Find(QueryData->WorldSolverID))
42           Если (const TSharedPtr<FChaosVDQueryDataWrapper>* ParentQueryData = ParentQueryDataByQueryIDPtr->Find(QueryData->ParentQueryID))
44             Вызывает (*ParentQueryData)->SubQueriesIDs.Add(QueryData->ID)
49       Вызывает SQDataContainer->RecordedSceneQueriesByQueryID.Add(QueryData->ID, QueryData)
50       Вызывает SQDataContainer->RecordedSceneQueriesBySolverID.FindOrAdd(QueryData->WorldSolverID).Add(QueryData->ID, QueryData)
52       Вызывает CurrentFrameData->MarkDirty()
57 Возвращает bSuccess
```

<a id="sym-120519"></a>

## FChaosVDSceneQueryDataProcessor::FChaosVDSceneQueryDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSceneQueryDataProcessor.h, строка 13 · prototype

```
FChaosVDSceneQueryDataProcessor::FChaosVDSceneQueryDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120517)

<a id="sym-120520"></a>

## FChaosVDSceneQueryDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSceneQueryDataProcessor.h, строка 15 · prototype

```
bool FChaosVDSceneQueryDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120518)

<a id="sym-120521"></a>

## FChaosVDSceneQueryVisitDataProcessor::FChaosVDSceneQueryVisitDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSceneQueryVisitDataProcessor.cpp, строка 11 · function

```
FChaosVDSceneQueryVisitDataProcessor::FChaosVDSceneQueryVisitDataProcessor()
```

AST · строки 11–13

```
11 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDQueryVisitStep::WrapperTypeName)
12 Пустое тело функции.
```

<a id="sym-120522"></a>

## FChaosVDSceneQueryVisitDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSceneQueryVisitDataProcessor.cpp, строка 15 · function

```
bool FChaosVDSceneQueryVisitDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 15–63

```
17 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
19 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
20 Если (!ensure(ProviderSharedPtr.IsValid()))
22   Возвращает false
25 Объявляет — FChaosVDQueryVisitStep VisitStepData;
26 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, VisitStepData, ProviderSharedPtr.ToSharedRef());
28 Если (bSuccess)
30   Если (TSharedPtr<FChaosVDGameFrameData> CurrentFrameData = ProviderSharedPtr->GetCurrentGameFrame().Pin())
32     Если (TSharedPtr<FChaosVDSceneQueriesDataContainer> SQDataContainer = CurrentFrameData->GetCustomDataHandler().GetOrAddDefaultData<FChaosVDSceneQueriesDataContainer>())
34       Если (TSharedPtr<FChaosVDQueryDataWrapper>* QueryDataPtrPtr = SQDataContainer->RecordedSceneQueriesByQueryID.Find(VisitStepData.OwningQueryID))
36         Объявляет — TSharedPtr<FChaosVDQueryDataWrapper> QueryDataPtr = *QueryDataPtrPtr;
37         Если (QueryDataPtrPtr->IsValid())
42           Если (QueryDataPtr->Type == EChaosVDSceneQueryType::RayCast)
44             Записывает в VisitStepData.HitData.FaceNormal значение FVector::ZeroVector
47           Записывает в VisitStepData.SolverID_Editor значение QueryDataPtr->WorldSolverID
49           Если (VisitStepData.HitData.HasValidData())
52             Вызывает QueryDataPtr->Hits.Add(VisitStepData)
55           Вызывает QueryDataPtr->SQVisitData.Emplace(MoveTemp(VisitStepData))
62 Возвращает bSuccess
```

<a id="sym-120523"></a>

## FChaosVDSceneQueryVisitDataProcessor::FChaosVDSceneQueryVisitDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSceneQueryVisitDataProcessor.h, строка 12 · prototype

```
FChaosVDSceneQueryVisitDataProcessor::FChaosVDSceneQueryVisitDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120521)

<a id="sym-120524"></a>

## FChaosVDSceneQueryVisitDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSceneQueryVisitDataProcessor.h, строка 14 · prototype

```
bool FChaosVDSceneQueryVisitDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120522)

<a id="sym-120525"></a>

## FChaosVDSerializedNameEntryDataProcessor::FChaosVDSerializedNameEntryDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSerializedNameEntryDataProcessor.cpp, строка 10 · function

```
FChaosVDSerializedNameEntryDataProcessor::FChaosVDSerializedNameEntryDataProcessor()
```

AST · строки 10–13

```
11 Инициализирует — : FChaosVDDataProcessorBase(Chaos::VisualDebugger::FChaosVDSerializedNameEntry::WrapperTypeName)
12 Пустое тело функции.
```

<a id="sym-120526"></a>

## FChaosVDSerializedNameEntryDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSerializedNameEntryDataProcessor.cpp, строка 15 · function

```
bool FChaosVDSerializedNameEntryDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 15–43

```
17 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
19 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
20 Если (!ensure(ProviderSharedPtr.IsValid()))
22   Возвращает false
25 Объявляет — TSharedPtr<Chaos::VisualDebugger::FChaosVDSerializableNameTable> NameTableInstance = ProviderSharedPtr->GetNameTableInstance();
26 Если (!ensure(NameTableInstance.IsValid()))
28   Возвращает false
31 Объявляет — Chaos::VisualDebugger::FChaosVDSerializedNameEntry NameEntry;
33 Объявляет — FMemoryReader MemReader(InData);
35 Объявляет — const Chaos::VisualDebugger::FChaosVDArchiveHeader& RecordedHeader = ProviderSharedPtr->GetHeaderData();
36 Вызывает ApplyHeaderDataToArchive(MemReader, RecordedHeader)
38 Операция — MemReader << NameEntry
40 Вызывает NameTableInstance->AddNameToTable(NameEntry)
42 Возвращает true
```

<a id="sym-120527"></a>

## FChaosVDSerializedNameEntryDataProcessor::FChaosVDSerializedNameEntryDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSerializedNameEntryDataProcessor.h, строка 13 · prototype

```
FChaosVDSerializedNameEntryDataProcessor::FChaosVDSerializedNameEntryDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120525)

<a id="sym-120528"></a>

## FChaosVDSerializedNameEntryDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDSerializedNameEntryDataProcessor.h, строка 15 · prototype

```
bool FChaosVDSerializedNameEntryDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120526)

<a id="sym-120529"></a>

## FChaosVDTraceImplicitObjectProcessor::FChaosVDTraceImplicitObjectProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDTraceImplicitObjectProcessor.cpp, строка 14 · function

```
FChaosVDTraceImplicitObjectProcessor::FChaosVDTraceImplicitObjectProcessor()
```

AST · строки 14–16

```
14 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDImplicitObjectWrapper::WrapperTypeName)
15 Пустое тело функции.
```

<a id="sym-120530"></a>

## FChaosVDTraceImplicitObjectProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDTraceImplicitObjectProcessor.cpp, строка 18 · function

```
bool FChaosVDTraceImplicitObjectProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 18–41

```
20 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
22 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
23 Если (!ensure(ProviderSharedPtr.IsValid()))
25   Возвращает false
28 Объявляет — FChaosVDImplicitObjectWrapper WrappedGeometryData;
30 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer<FChaosVDImplicitObjectWrapper>(InData, WrappedGeometryData, ProviderSharedPtr.ToSharedRef());
32 Если (bSuccess)
34   Если (TSharedPtr<FChaosVDRecording> Recording = ProviderSharedPtr->GetRecordingForSession())
36     Вызывает Recording->AddImplicitObject(WrappedGeometryData.Hash, WrappedGeometryData.ImplicitObject)
40 Возвращает bSuccess
```

<a id="sym-120531"></a>

## FChaosVDTraceImplicitObjectProcessor::FChaosVDTraceImplicitObjectProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDTraceImplicitObjectProcessor.h, строка 13 · prototype

```
FChaosVDTraceImplicitObjectProcessor::FChaosVDTraceImplicitObjectProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120529)

<a id="sym-120532"></a>

## FChaosVDTraceImplicitObjectProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDTraceImplicitObjectProcessor.h, строка 15 · prototype

```
bool FChaosVDTraceImplicitObjectProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120530)

<a id="sym-120533"></a>

## FChaosVDTraceParticleDataProcessor::FChaosVDTraceParticleDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDTraceParticleDataProcessor.cpp, строка 12 · function

```
FChaosVDTraceParticleDataProcessor::FChaosVDTraceParticleDataProcessor()
```

AST · строки 12–14

```
12 Инициализирует — : FChaosVDDataProcessorBase(FChaosVDParticleDataWrapper::WrapperTypeName)
13 Пустое тело функции.
```

<a id="sym-120534"></a>

## FChaosVDTraceParticleDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDTraceParticleDataProcessor.cpp, строка 16 · function

```
bool FChaosVDTraceParticleDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 16–70

```
18 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
20 Объявляет — TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
21 Если (!ensure(ProviderSharedPtr.IsValid()))
23   Возвращает false
26 Объявляет — TSharedPtr<FChaosVDParticleDataWrapper> ParticleData = MakeShared<FChaosVDParticleDataWrapper>();
27 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *ParticleData, ProviderSharedPtr.ToSharedRef());
29 Если (bSuccess)
31   Объявляет — EChaosVDSolverStageAccessorFlags StageAccessorFlags = EChaosVDSolverStageAccessorFlags::CreateNewIfEmpty | EChaosVDSolverStageAccessorFlags::CreateNewIfClosed;
33   Записывает в ParticleData->SolverID значение ProviderSharedPtr->GetRemappedSolverID(ParticleData->SolverID)
35   Если (FChaosVDFrameStageData* CurrentSolverStage = ProviderSharedPtr->GetCurrentSolverStageDataForCurrentFrame(ParticleData->SolverID, StageAccessorFlags))
37     Объявляет — int32 NewParticleDataIndex = INDEX_NONE;
39     Если (ParticleData->HasLegacyDebugName())
41       Объявляет — const FString& DebugName = ParticleData->GetDebugName();
42       Записывает в ParticleData->MetadataId значение CityHash64(reinterpret_cast<const char*>(*DebugName), DebugName.Len() * sizeof(TCHAR))
44     Иначе
46       Вызывает ParticleData->SetMetadataInstance(ProviderSharedPtr->GetParticleMetadata(ParticleData->MetadataId))
52     Если (int32* ExistingParticleDataIndex = CurrentSolverStage->CurrentRecordedParticlesIndexes.Find(ParticleData->ParticleIndex))
54       Записывает в CurrentSolverStage->RecordedParticlesData[*ExistingParticleDataIndex] значение ParticleData
56     Иначе
58       Записывает в NewParticleDataIndex значение CurrentSolverStage->RecordedParticlesData.Add(ParticleData)
61     Если (NewParticleDataIndex != INDEX_NONE)
63       Вызывает CurrentSolverStage->CurrentRecordedParticlesIndexes.Add(ParticleData->ParticleIndex, NewParticleDataIndex)
69 Возвращает bSuccess
```

<a id="sym-120535"></a>

## FChaosVDTraceParticleDataProcessor::FChaosVDTraceParticleDataProcessor

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDTraceParticleDataProcessor.h, строка 13 · prototype

```
FChaosVDTraceParticleDataProcessor::FChaosVDTraceParticleDataProcessor()
```

[Разбор связанной реализации](symbols-0121.md#sym-120533)

<a id="sym-120536"></a>

## FChaosVDTraceParticleDataProcessor::ProcessRawData

Plugins/ChaosVD/Source/ChaosVD/Private/Trace/DataProcessors/ChaosVDTraceParticleDataProcessor.h, строка 15 · prototype

```
bool FChaosVDTraceParticleDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0121.md#sym-120534)

<a id="sym-120537"></a>

## Chaos::VisualDebugger::Menus::Private::GenerateSpinBoxMenuEntryWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 25 · function

```
TSharedRef<SWidget> Chaos::VisualDebugger::Menus::Private::GenerateSpinBoxMenuEntryWidget(const FText & ToolTipText,TNumericValue MinValue,TNumericValue MaxValue,typename SSpinBox<TNumericValue>::FOnValueChanged && ValueChangedDelegate,const TAttribute<TNumericValue> && ValueAttribute,const TAttribute<bool> && EnabledAttribute)
```

AST · строки 25–50

```
27 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew ( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<TNumericValue>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .ToolTipText(ToolTipText) .MinValue(MinValue) .MaxValue(MaxValue) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .Value(ValueAttribute) .OnValueChanged(ValueChangedDelegate) .IsEnabled(EnabledAttribute) ] ] ]
```

<a id="sym-120538"></a>

## Chaos::VisualDebugger::Menus::Private::CreateFramerateOverrideEntry

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 52 · function

```
FToolMenuEntry Chaos::VisualDebugger::Menus::Private::CreateFramerateOverrideEntry()
```

AST · строки 52–83

```
54 Возвращает FToolMenuEntry::InitDynamicEntry("DynamicFramerateOverride", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { TSharedPtr<SChaosVDPlaybackViewport> Viewport = StaticCastSharedPtr<SChaosVDPlaybackViewport>(UUnrealEdViewportToolbarContext::GetEditorViewport(Section.Context)); if (!Viewport) { return; } TAttribute<int32> ValueAttribute = TAttribute<int32>::CreateSP(Viewport.Get(), &SChaosVDPlaybackViewport::GetCurrentTargetFrameRateOverride); TAttribute<bool> EnabledAttribute = TAttribute<bool>::CreateSP(Viewport.Get(), &SChaosVDPlaybackViewport::IsUsingFrameRateOverride); SSpinBox<int32>::FOnValueChanged OnValueChanged = SSpinBox<int32>::FOnValueChanged::CreateSP(Viewport.Get(), &SChaosVDPlaybackViewport::SetCurrentTargetFrameRateOverride); constexpr int32 MinValue = 1; constexpr int32 MaxValue = 1000; Section.AddEntry(FToolMenuEntry::InitWidget( "FramerateOverride", GenerateSpinBoxMenuEntryWidget( LOCTEXT("FramerateOverrideTooltip", "Target framerate we should play the loaded recording at"), MinValue, MaxValue, MoveTemp(OnValueChanged), MoveTemp(ValueAttribute), MoveTemp(EnabledAttribute) ), LOCTEXT("FrameRateOverride", "Target Framerate") )); }))
```

<a id="sym-120539"></a>

## Chaos::VisualDebugger::Menus::Private::CreateFramerateOverrideEntry::__anon6d8b9e8f0102

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 55 · function

```
Chaos::VisualDebugger::Menus::Private::CreateFramerateOverrideEntry::__anon6d8b9e8f0102(FToolMenuSection& Section)
```

Лямбда AST · строки 55–82

```
54 Захват лямбды — []
56 Объявляет — TSharedPtr<SChaosVDPlaybackViewport> Viewport = StaticCastSharedPtr<SChaosVDPlaybackViewport>(UUnrealEdViewportToolbarContext::GetEditorViewport(Section.Context));
57 Если (!Viewport)
59   Завершает вызов без значения
62 Объявляет — TAttribute<int32> ValueAttribute = TAttribute<int32>::CreateSP(Viewport.Get(), &SChaosVDPlaybackViewport::GetCurrentTargetFrameRateOverride);
63 Объявляет — TAttribute<bool> EnabledAttribute = TAttribute<bool>::CreateSP(Viewport.Get(), &SChaosVDPlaybackViewport::IsUsingFrameRateOverride);
65 Объявляет — SSpinBox<int32>::FOnValueChanged OnValueChanged = SSpinBox<int32>::FOnValueChanged::CreateSP(Viewport.Get(), &SChaosVDPlaybackViewport::SetCurrentTargetFrameRateOverride);
67 Объявляет — constexpr int32 MinValue = 1;
68 Объявляет — constexpr int32 MaxValue = 1000;
70 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "FramerateOverride", GenerateSpinBoxMenuEntryWidget( LOCTEXT("FramerateOverrideTooltip", "Target framerate we should play the loaded recording at"), MinValue, MaxValue, MoveTemp(OnValueChanged), MoveTemp(ValueAttribute), MoveTemp(EnabledAttribute) ), LOCTEXT("FrameRateOverride", "Target Framerate") ))
```

<a id="sym-120540"></a>

## Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 85 · function

```
FToolMenuEntry Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry()
```

AST · строки 85–143

```
87 Возвращает FToolMenuEntry::InitDynamicEntry("DynamicTrackingDistance", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { TSharedPtr<SEditorViewport> Viewport = UUnrealEdViewportToolbarContext::GetEditorViewport(Section.Context); if (!Viewport) { return; } TSharedPtr<FChaosVDPlaybackViewportClient> Client = StaticCastSharedPtr<FChaosVDPlaybackViewportClient>(Viewport->GetViewportClient()); if (!Client) { return; } TAttribute<float> ValueAttribute = TAttribute<float>::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FChaosVDPlaybackViewportClient> Client = WeakClient.Pin()) { return Client->GetAutoTrackingViewDistance(); } return 0.0f; }); TAttribute<bool> EnabledAttribute = TAttribute<bool>::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FChaosVDPlaybackViewportClient> Client = WeakClient.Pin()) { return Client->IsAutoTrackingSelectedObject(); } return false; }); SSpinBox<float>::FOnValueChanged OnValueChanged = SSpinBox<float>::FOnValueChanged::CreateLambda([WeakClient = Client.ToWeakPtr()](float Value) { if (TSharedPtr<FChaosVDPlaybackViewportClient> Client = WeakClient.Pin()) { Client->SetAutoTrackingViewDistance(Value); } }); constexpr float MinValue = 1.0f; constexpr float MaxValue = 100000.0f; Section.AddEntry(FToolMenuEntry::InitWidget( "TrackingDistance", GenerateSpinBoxMenuEntryWidget( LOCTEXT("TrackingDistanceTooltip", "Distance from which we want to track the selected object"), MinValue, MaxValue, MoveTemp(OnValueChanged), MoveTemp(ValueAttribute), MoveTemp(EnabledAttribute) ), LOCTEXT("TrackingDistance", "Follow Distance") )); }))
```

<a id="sym-120541"></a>

## Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry::__anon6d8b9e8f0202

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 88 · function

```
Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry::__anon6d8b9e8f0202(FToolMenuSection& Section)
```

Лямбда AST · строки 88–142

```
87 Захват лямбды — []
89 Объявляет — TSharedPtr<SEditorViewport> Viewport = UUnrealEdViewportToolbarContext::GetEditorViewport(Section.Context);
90 Если (!Viewport)
92   Завершает вызов без значения
95 Объявляет — TSharedPtr<FChaosVDPlaybackViewportClient> Client = StaticCastSharedPtr<FChaosVDPlaybackViewportClient>(Viewport->GetViewportClient());
96 Если (!Client)
98   Завершает вызов без значения
101 Объявляет — TAttribute<float> ValueAttribute = TAttribute<float>::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FChaosVDPlaybackViewportClient> Client = WeakClient.Pin()) { return Client->GetAutoTrackingViewDistance(); } return 0.0f; });
110 Объявляет — TAttribute<bool> EnabledAttribute = TAttribute<bool>::CreateLambda([WeakClient = Client.ToWeakPtr()] { if (TSharedPtr<FChaosVDPlaybackViewportClient> Client = WeakClient.Pin()) { return Client->IsAutoTrackingSelectedObject(); } return false; });
119 Объявляет — SSpinBox<float>::FOnValueChanged OnValueChanged = SSpinBox<float>::FOnValueChanged::CreateLambda([WeakClient = Client.ToWeakPtr()](float Value) { if (TSharedPtr<FChaosVDPlaybackViewportClient> Client = WeakClient.Pin()) { Client->SetAutoTrackingViewDistance(Value); } });
127 Объявляет — constexpr float MinValue = 1.0f;
128 Объявляет — constexpr float MaxValue = 100000.0f;
130 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "TrackingDistance", GenerateSpinBoxMenuEntryWidget( LOCTEXT("TrackingDistanceTooltip", "Distance from which we want to track the selected object"), MinValue, MaxValue, MoveTemp(OnValueChanged), MoveTemp(ValueAttribute), MoveTemp(EnabledAttribute) ), LOCTEXT("TrackingDistance", "Follow Distance") ))
```

<a id="sym-120542"></a>

## Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry::__anon6d8b9e8f0202::__anon6d8b9e8f0302

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 102 · function

```
Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry::__anon6d8b9e8f0202::__anon6d8b9e8f0302
```

Лямбда AST · строки 102–108

```
101 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
103 Если (TSharedPtr<FChaosVDPlaybackViewportClient> Client = WeakClient.Pin())
105   Возвращает Client->GetAutoTrackingViewDistance()
107 Возвращает 0.0f
```

<a id="sym-120543"></a>

## Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry::__anon6d8b9e8f0202::__anon6d8b9e8f0402

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 111 · function

```
Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry::__anon6d8b9e8f0202::__anon6d8b9e8f0402
```

Лямбда AST · строки 111–117

```
110 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
112 Если (TSharedPtr<FChaosVDPlaybackViewportClient> Client = WeakClient.Pin())
114   Возвращает Client->IsAutoTrackingSelectedObject()
116 Возвращает false
```

<a id="sym-120544"></a>

## Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry::__anon6d8b9e8f0202::__anon6d8b9e8f0502

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 120 · function

```
Chaos::VisualDebugger::Menus::Private::CreateTrackingDistanceEntry::__anon6d8b9e8f0202::__anon6d8b9e8f0502(float Value)
```

Лямбда AST · строки 120–125

```
119 Захват лямбды — [WeakClient = Client.ToWeakPtr()]
121 Если (TSharedPtr<FChaosVDPlaybackViewportClient> Client = WeakClient.Pin())
123   Вызывает Client->SetAutoTrackingViewDistance(Value)
```

<a id="sym-120545"></a>

## Chaos::VisualDebugger::Menus::Private::CreateGoToLocationEntry

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 145 · function

```
FToolMenuEntry Chaos::VisualDebugger::Menus::Private::CreateGoToLocationEntry()
```

AST · строки 145–191

```
147 Возвращает FToolMenuEntry::InitDynamicEntry("DynamicGoToLocation", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { TSharedPtr<SChaosVDPlaybackViewport> Viewport = StaticCastSharedPtr<SChaosVDPlaybackViewport>(UUnrealEdViewportToolbarContext::GetEditorViewport(Section.Context)); if (!Viewport) { return; } TSharedRef<SWidget> Widget = SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew (SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SEditableText) .ToolTipText(LOCTEXT("GoToLocationTooltip", "Location to teleport to.")) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .OnTextCommitted(FOnTextCommitted::CreateLambda([WeakViewport = Viewport.ToWeakPtr()](const FText& InLocationAsText, ETextCommit::Type Type) { TSharedPtr<SChaosVDPlaybackViewport> Viewport = WeakViewport.Pin(); if (!Viewport || Type != ETextCommit::OnEnter) { return; } FVector Location; Location.InitFromString(InLocationAsText.ToString()); Viewport->GoToLocation(Location); })) ] ] ]; Section.AddEntry(FToolMenuEntry::InitWidget( "GoToLocation", Widget, LOCTEXT("GoToLocation", "Go to Location") )); }))
```

<a id="sym-120546"></a>

## Chaos::VisualDebugger::Menus::Private::CreateGoToLocationEntry::__anon6d8b9e8f0602

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 148 · function

```
Chaos::VisualDebugger::Menus::Private::CreateGoToLocationEntry::__anon6d8b9e8f0602(FToolMenuSection& Section)
```

Лямбда AST · строки 148–190

```
147 Захват лямбды — []
149 Объявляет — TSharedPtr<SChaosVDPlaybackViewport> Viewport = StaticCastSharedPtr<SChaosVDPlaybackViewport>(UUnrealEdViewportToolbarContext::GetEditorViewport(Section.Context));
150 Если (!Viewport)
152   Завершает вызов без значения
155 Объявляет — TSharedRef<SWidget> Widget = SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew (SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SEditableText) .ToolTipText(LOCTEXT("GoToLocationTooltip", "Location to teleport to.")) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .OnTextCommitted(FOnTextCommitted::CreateLambda([WeakViewport = Viewport.ToWeakPtr()](const FText& InLocationAsText, ETextCommit::Type Type) { TSharedPtr<SChaosVDPlaybackViewport> Viewport = WeakViewport.Pin(); if (!Viewport || Type != ETextCommit::OnEnter) { return; } FVector Location; Location.InitFromString(InLocationAsText.ToString()); Viewport->GoToLocation(Location); })) ] ] ];
185 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "GoToLocation", Widget, LOCTEXT("GoToLocation", "Go to Location") ))
```

<a id="sym-120547"></a>

## Chaos::VisualDebugger::Menus::Private::CreateGoToLocationEntry::__anon6d8b9e8f0602::__anon6d8b9e8f0702

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 170 · function

```
Chaos::VisualDebugger::Menus::Private::CreateGoToLocationEntry::__anon6d8b9e8f0602::__anon6d8b9e8f0702(const FText& InLocationAsText, ETextCommit::Type Type)
```

Лямбда AST · строки 170–180

```
169 Захват лямбды — [WeakViewport = Viewport.ToWeakPtr()]
171 Объявляет — TSharedPtr<SChaosVDPlaybackViewport> Viewport = WeakViewport.Pin();
172 Если (!Viewport || Type != ETextCommit::OnEnter)
174   Завершает вызов без значения
177 Объявляет — FVector Location;
178 Вызывает Location.InitFromString(InLocationAsText.ToString())
179 Вызывает Viewport->GoToLocation(Location)
```

<a id="sym-120548"></a>

## Chaos::VisualDebugger::Menus::CreateShowSubmenu

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 195 · function

```
FToolMenuEntry Chaos::VisualDebugger::Menus::CreateShowSubmenu()
```

AST · строки 195–229

```
197 Объявляет — FToolMenuEntry Entry = UE::UnrealEd::CreateShowSubmenu(FNewToolMenuDelegate::CreateLambda([](UToolMenu* ShowMenu) { FToolMenuSection& CommonFlags = ShowMenu->AddSection("CommonViewportFlags", LOCTEXT("ToolbarCommonViewportFlags", "Common Show Flags")); constexpr bool bOpenSubMenuOnClick = false; CommonFlags.AddSubMenu( "CommonViewportFlags", LOCTEXT("CommonShowFlagsMenuLabel", "Common Show Flags"), LOCTEXT("CommonShowFlagsMenuToolTip", "Set of flags to enable/disable specific viewport features"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { // Only include the flags that might be helpful. static const FShowFlagFilter ShowFlagFilter = FShowFlagFilter(FShowFlagFilter::ExcludeAllFlagsByDefault) .IncludeFlag(FEngineShowFlags::SF_AntiAliasing) .IncludeFlag(FEngineShowFlags::SF_Grid) .IncludeFlag(FEngineShowFlags::SF_Translucency) .IncludeFlag(FEngineShowFlags::SF_MeshEdges) .IncludeFlag(FEngineShowFlags::SF_HitProxies) .IncludeFlag(FEngineShowFlags::SF_Fog) .IncludeFlag(FEngineShowFlags::SF_Pivot); FShowFlagMenuCommands::Get().BuildShowFlagsMenu(Menu, ShowFlagFilter); }), bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")) ); }));
226 Записывает в Entry.ToolBarData.LabelOverride значение TAttribute<FText>()
228 Возвращает Entry
```

<a id="sym-120549"></a>

## Chaos::VisualDebugger::Menus::CreateShowSubmenu::__anon6d8b9e8f0802

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 198 · function

```
Chaos::VisualDebugger::Menus::CreateShowSubmenu::__anon6d8b9e8f0802(UToolMenu* ShowMenu)
```

Лямбда AST · строки 198–223

```
197 Захват лямбды — []
199 Объявляет — FToolMenuSection& CommonFlags = ShowMenu->AddSection("CommonViewportFlags", LOCTEXT("ToolbarCommonViewportFlags", "Common Show Flags"));
201 Объявляет — constexpr bool bOpenSubMenuOnClick = false;
202 Вызывает CommonFlags.AddSubMenu( "CommonViewportFlags", LOCTEXT("CommonShowFlagsMenuLabel", "Common Show Flags"), LOCTEXT("CommonShowFlagsMenuToolTip", "Set of flags to enable/disable specific viewport features"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { // Only include the flags that might be helpful. static const FShowFlagFilter ShowFlagFilter = FShowFlagFilter(FShowFlagFilter::ExcludeAllFlagsByDefault) .IncludeFlag(FEngineShowFlags::SF_AntiAliasing) .IncludeFlag(FEngineShowFlags::SF_Grid) .IncludeFlag(FEngineShowFlags::SF_Translucency) .IncludeFlag(FEngineShowFlags::SF_MeshEdges) .IncludeFlag(FEngineShowFlags::SF_HitProxies) .IncludeFlag(FEngineShowFlags::SF_Fog) .IncludeFlag(FEngineShowFlags::SF_Pivot); FShowFlagMenuCommands::Get().BuildShowFlagsMenu(Menu, ShowFlagFilter); }), bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")) )
```

<a id="sym-120550"></a>

## Chaos::VisualDebugger::Menus::CreateShowSubmenu::__anon6d8b9e8f0802::__anon6d8b9e8f0902

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 207 · function

```
Chaos::VisualDebugger::Menus::CreateShowSubmenu::__anon6d8b9e8f0802::__anon6d8b9e8f0902(UToolMenu* Menu)
```

Лямбда AST · строки 207–219

```
206 Захват лямбды — []
209 Объявляет — static const FShowFlagFilter ShowFlagFilter = FShowFlagFilter(FShowFlagFilter::ExcludeAllFlagsByDefault) .IncludeFlag(FEngineShowFlags::SF_AntiAliasing) .IncludeFlag(FEngineShowFlags::SF_Grid) .IncludeFlag(FEngineShowFlags::SF_Translucency) .IncludeFlag(FEngineShowFlags::SF_MeshEdges) .IncludeFlag(FEngineShowFlags::SF_HitProxies) .IncludeFlag(FEngineShowFlags::SF_Fog) .IncludeFlag(FEngineShowFlags::SF_Pivot);
218 Вызывает FShowFlagMenuCommands::Get().BuildShowFlagsMenu(Menu, ShowFlagFilter)
```

<a id="sym-120551"></a>

## Chaos::VisualDebugger::Menus::CreateSettingsSubmenu

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 231 · function

```
FToolMenuEntry Chaos::VisualDebugger::Menus::CreateSettingsSubmenu()
```

AST · строки 231–284

```
233 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu("Settings", LOCTEXT("SettingsMenuLabel", "Settings"), LOCTEXT("SettingsMenuTooltip", "Additional settings for this viewport."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { FToolMenuSection& OptionsSection = Menu->AddSection("ViewportOptions", LOCTEXT("ViewportOptionsMenuHeader", "Viewport Options")); { OptionsSection.AddSubMenu( "PlaybackFramerate", LOCTEXT("FrameRateOptionsMenuLabel", "Playback Framerate"), LOCTEXT("FrameRateOptionsMenuToolTip", "Options that control how CVD plays a recording."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { FToolMenuSection& Section = Menu->AddSection("Framerate", LOCTEXT("FramerateMenuHeader", "Framerate")); Section.AddMenuEntry(FChaosVDCommands::Get().OverridePlaybackFrameRate); Section.AddEntry(Private::CreateFramerateOverrideEntry()); }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("EditorViewport.ToggleFPS")) ); OptionsSection.AddSubMenu( "ObjectTracking", LOCTEXT("ObjectTrackingMenuLabel", "Object Tracking"), LOCTEXT("ObjectTrackingMenuToolTip", "Options that control how objects are tracked in the scene by the camera."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { FToolMenuSection& Section = Menu->AddSection("ObjectTracking", LOCTEXT("ObjectTrackingMenuHeader", "Object Tracking")); Section.AddMenuEntry(FChaosVDCommands::Get().ToggleFollowSelectedObject); Section.AddEntry(Private::CreateTrackingDistanceEntry()); }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("AnimViewportMenu.CameraFollow.Small")) ); OptionsSection.AddSeparator(NAME_None); OptionsSection.AddMenuEntry(FChaosVDCommands::Get().AllowTranslucentSelection); } FToolMenuSection& UtilsSection = Menu->AddSection("Utilities", LOCTEXT("ViewportUtilMenuHeader", "Utils")); { UtilsSection.AddEntry(Private::CreateGoToLocationEntry()); } }) );
280 Записывает в Entry.ToolBarData.LabelOverride значение FText::GetEmpty()
281 Записывает в Entry.Icon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewportToolBar.OptionsDropdown")
283 Возвращает Entry
```

<a id="sym-120552"></a>

## Chaos::VisualDebugger::Menus::CreateSettingsSubmenu::__anon6d8b9e8f0a02

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 237 · function

```
Chaos::VisualDebugger::Menus::CreateSettingsSubmenu::__anon6d8b9e8f0a02(UToolMenu* Menu)
```

Лямбда AST · строки 237–277

```
236 Захват лямбды — []
238 Объявляет — FToolMenuSection& OptionsSection = Menu->AddSection("ViewportOptions", LOCTEXT("ViewportOptionsMenuHeader", "Viewport Options"));
240 Вызывает OptionsSection.AddSubMenu( "PlaybackFramerate", LOCTEXT("FrameRateOptionsMenuLabel", "Playback Framerate"), LOCTEXT("FrameRateOptionsMenuToolTip", "Options that control how CVD plays a recording."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { FToolMenuSection& Section = Menu->AddSection("Framerate", LOCTEXT("FramerateMenuHeader", "Framerate")); Section.AddMenuEntry(FChaosVDCommands::Get().OverridePlaybackFrameRate); Section.AddEntry(Private::CreateFramerateOverrideEntry()); }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("EditorViewport.ToggleFPS")) )
254 Вызывает OptionsSection.AddSubMenu( "ObjectTracking", LOCTEXT("ObjectTrackingMenuLabel", "Object Tracking"), LOCTEXT("ObjectTrackingMenuToolTip", "Options that control how objects are tracked in the scene by the camera."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { FToolMenuSection& Section = Menu->AddSection("ObjectTracking", LOCTEXT("ObjectTrackingMenuHeader", "Object Tracking")); Section.AddMenuEntry(FChaosVDCommands::Get().ToggleFollowSelectedObject); Section.AddEntry(Private::CreateTrackingDistanceEntry()); }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("AnimViewportMenu.CameraFollow.Small")) )
268 Вызывает OptionsSection.AddSeparator(NAME_None)
270 Вызывает OptionsSection.AddMenuEntry(FChaosVDCommands::Get().AllowTranslucentSelection)
273 Объявляет — FToolMenuSection& UtilsSection = Menu->AddSection("Utilities", LOCTEXT("ViewportUtilMenuHeader", "Utils"));
275 Вызывает UtilsSection.AddEntry(Private::CreateGoToLocationEntry())
```

<a id="sym-120553"></a>

## Chaos::VisualDebugger::Menus::CreateSettingsSubmenu::__anon6d8b9e8f0a02::__anon6d8b9e8f0b02

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 245 · function

```
Chaos::VisualDebugger::Menus::CreateSettingsSubmenu::__anon6d8b9e8f0a02::__anon6d8b9e8f0b02(UToolMenu* Menu)
```

Лямбда AST · строки 245–249

```
244 Захват лямбды — []
246 Объявляет — FToolMenuSection& Section = Menu->AddSection("Framerate", LOCTEXT("FramerateMenuHeader", "Framerate"));
247 Вызывает Section.AddMenuEntry(FChaosVDCommands::Get().OverridePlaybackFrameRate)
248 Вызывает Section.AddEntry(Private::CreateFramerateOverrideEntry())
```

<a id="sym-120554"></a>

## Chaos::VisualDebugger::Menus::CreateSettingsSubmenu::__anon6d8b9e8f0a02::__anon6d8b9e8f0c02

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.cpp, строка 259 · function

```
Chaos::VisualDebugger::Menus::CreateSettingsSubmenu::__anon6d8b9e8f0a02::__anon6d8b9e8f0c02(UToolMenu* Menu)
```

Лямбда AST · строки 259–263

```
258 Захват лямбды — []
260 Объявляет — FToolMenuSection& Section = Menu->AddSection("ObjectTracking", LOCTEXT("ObjectTrackingMenuHeader", "Object Tracking"));
261 Вызывает Section.AddMenuEntry(FChaosVDCommands::Get().ToggleFollowSelectedObject)
262 Вызывает Section.AddEntry(Private::CreateTrackingDistanceEntry())
```

<a id="sym-120555"></a>

## Chaos::VisualDebugger::Menus::CreateShowSubmenu

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.h, строка 14 · prototype

```
FToolMenuEntry Chaos::VisualDebugger::Menus::CreateShowSubmenu()
```

[Разбор связанной реализации](symbols-0121.md#sym-120548)

<a id="sym-120556"></a>

## Chaos::VisualDebugger::Menus::CreateSettingsSubmenu

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDMenus.h, строка 16 · prototype

```
FToolMenuEntry Chaos::VisualDebugger::Menus::CreateSettingsSubmenu()
```

[Разбор связанной реализации](symbols-0121.md#sym-120551)

<a id="sym-120557"></a>

## Chaos::VisualDebugger::Utils::MakeStructDetailsViewForMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDUserInterfaceUtils.cpp, строка 13 · function

```
TSharedRef<IStructureDetailsView> Chaos::VisualDebugger::Utils::MakeStructDetailsViewForMenu()
```

Границы Ctags · строки 13–27

```
15 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
17 Объявляет — const FStructureDetailsViewArgs StructDetailsViewArgs;
18 Объявляет — FDetailsViewArgs DetailsViewArgs;
19 Записывает в DetailsViewArgs.bShowOptions значение false
20 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
21 Записывает в DetailsViewArgs.bAllowSearch значение false
22 Записывает в DetailsViewArgs.bShowScrollBar значение false
23 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
24 Записывает в DetailsViewArgs.ColumnWidth значение 1.0f
26 Возвращает PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs,StructDetailsViewArgs, nullptr)
```

<a id="sym-120558"></a>

## Chaos::VisualDebugger::Utils::MakeObjectDetailsViewForMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDUserInterfaceUtils.cpp, строка 29 · function

```
TSharedRef<IDetailsView> Chaos::VisualDebugger::Utils::MakeObjectDetailsViewForMenu()
```

Границы Ctags · строки 29–44

```
31 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
33 Объявляет — FDetailsViewArgs DetailsViewArgs;
34 Записывает в DetailsViewArgs.bShowOptions значение true
35 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
36 Записывает в DetailsViewArgs.bAllowSearch значение false
37 Записывает в DetailsViewArgs.bShowScrollBar значение false
38 Записывает в DetailsViewArgs.bShowObjectLabel значение false
39 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
40 Записывает в DetailsViewArgs.ColumnWidth значение 0.45f
41 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение true
43 Возвращает PropertyEditorModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-120559"></a>

## Chaos::VisualDebugger::Utils::CreateMenuEntryForObject

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDUserInterfaceUtils.cpp, строка 46 · function

```
void Chaos::VisualDebugger::Utils::CreateMenuEntryForObject(UToolMenu * Menu,UObject * Object,EChaosVDSaveSettingsOptions MenuEntryOptions)
```

Границы Ctags · строки 46–117

```
48 Если (!Menu)
50   Завершает вызов без значения
53 Если (!Object)
55   Объявляет — TSharedRef<SWidget> ErrorMessageWidget = SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(STextBlock) .Text(NSLOCTEXT("ChaosVisualDebugger", "CreateMenuEntryForObjectErrorMessage", "Failed to create menu for object. The provied object is null")) ];
62   Объявляет — FToolMenuEntry ErrorMenuEntry = FToolMenuEntry::InitWidget(TEXT("InvalidObject"), ErrorMessageWidget, FText::GetEmpty());
63   Вызывает Menu->AddMenuEntry(NAME_None, ErrorMenuEntry)
64   Завершает вызов без значения
67 Объявляет — TSharedRef<IDetailsView> DetailsView = MakeObjectDetailsViewForMenu();
68 Вызывает DetailsView->SetObject(Object)
69 Объявляет — FToolMenuEntry MenuEntry = FToolMenuEntry::InitWidget(Object->GetFName(), DetailsView, FText::GetEmpty());
70 Вызывает Menu->AddMenuEntry(NAME_None, MenuEntry)
72 Если (EnumHasAnyFlags(MenuEntryOptions, EChaosVDSaveSettingsOptions::ShowSaveButton | EChaosVDSaveSettingsOptions::ShowResetButton))
74   Вызывает Menu->AddMenuEntry(NAME_None,FToolMenuEntry::InitSeparator(NAME_None))
76   Если (EnumHasAnyFlags(MenuEntryOptions, EChaosVDSaveSettingsOptions::ShowSaveButton))
78     Объявляет — const FString SaveObjectButtonName = Object->GetName() + TEXT("SaveButton");
80     Объявляет — FToolMenuEntry SaveMenuEntry = FToolMenuEntry::InitMenuEntry(FName(SaveObjectButtonName), NSLOCTEXT("ChaosVisualDebugger","CreateMenuEntryForObjectSaveButtonLabel", "Save Settings"), NSLOCTEXT("ChaosVisualDebugger","CreateMenuEntryForObjectSaveButtonToolTip", "Saves the current settings into the Editor's configuration file"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("LevelEditor.Save")), FUIAction( FExecuteAction::CreateLambda([ObjectWeakPtr = TWeakObjectPtr(Object)]() { if (UObject* Object = ObjectWeakPtr.Get()) { constexpr bool bAllowCopyToDefaultObject = false; Object->SaveConfig(CPF_Config,nullptr, GConfig, bAllowCopyToDefaultObject); } })));
94     Вызывает Menu->AddMenuEntry(NAME_None, SaveMenuEntry)
97   Если (EnumHasAnyFlags(MenuEntryOptions, EChaosVDSaveSettingsOptions::ShowResetButton))
99     Объявляет — const FString ResetObjectButtonName = Object->GetName() + TEXT("Reset");
101     Объявляет — FToolMenuEntry ResetMenuEntry = FToolMenuEntry::InitMenuEntry(FName(ResetObjectButtonName), NSLOCTEXT("ChaosVisualDebugger","CreateMenuEntryForObjectResetButtonLabel", "Reset to defaults"), NSLOCTEXT("ChaosVisualDebugger","CreateMenuEntryForObjectResetButtonToolTip", "Reset this settings section to its defaults values and save it to the Editor's configuration file"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")), FUIAction( FExecuteAction::CreateLambda([ObjectWeakPtr = TWeakObjectPtr(Object)]() { if (UObject* Object =ObjectWeakPtr.Get()) { FChaosVDSettingsManager::Get().ResetSettings(Object->GetClass()); } })));
114     Вызывает Menu->AddMenuEntry(NAME_None, ResetMenuEntry)
```

<a id="sym-120560"></a>

## Chaos::VisualDebugger::Utils::CreateMenuEntryForObject::__anone9dd68a80102

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDUserInterfaceUtils.cpp, строка 86 · function

```
Chaos::VisualDebugger::Utils::CreateMenuEntryForObject::__anone9dd68a80102()
```

Лямбда AST · строки 86–92

```
85 Захват лямбды — [ObjectWeakPtr = TWeakObjectPtr(Object)]
87 Если (UObject* Object = ObjectWeakPtr.Get())
89   Объявляет — constexpr bool bAllowCopyToDefaultObject = false;
90   Вызывает Object->SaveConfig(CPF_Config,nullptr, GConfig, bAllowCopyToDefaultObject)
```

<a id="sym-120561"></a>

## Chaos::VisualDebugger::Utils::CreateMenuEntryForObject::__anone9dd68a80202

Plugins/ChaosVD/Source/ChaosVD/Private/Utils/ChaosVDUserInterfaceUtils.cpp, строка 107 · function

```
Chaos::VisualDebugger::Utils::CreateMenuEntryForObject::__anone9dd68a80202()
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [ObjectWeakPtr = TWeakObjectPtr(Object)]
108 Если (UObject* Object =ObjectWeakPtr.Get())
110   Вызывает FChaosVDSettingsManager::Get().ResetSettings(Object->GetClass())
```

<a id="sym-120562"></a>

## FChaosVDCharacterGroundConstraintVisualizationDataContext::IsVisualizationFlagEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.cpp, строка 23 · function

```
bool FChaosVDCharacterGroundConstraintVisualizationDataContext::IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags Flag) const
```

AST · строки 23–27

```
25 Объявляет — const EChaosVDCharacterGroundConstraintDataVisualizationFlags FlagsAsParticleFlags = static_cast<EChaosVDCharacterGroundConstraintDataVisualizationFlags>(VisualizationFlags);
26 Возвращает EnumHasAnyFlags(FlagsAsParticleFlags, Flag)
```

<a id="sym-120563"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::FChaosVDCharacterGroundConstraintDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.cpp, строка 29 · function

```
FChaosVDCharacterGroundConstraintDataComponentVisualizer::FChaosVDCharacterGroundConstraintDataComponentVisualizer()
```

AST · строки 29–33

```
31 Вызывает FChaosVDCharacterGroundConstraintDataComponentVisualizer::RegisterVisualizerMenus()
32 Записывает в InspectorTabID значение FChaosVDTabID::ConstraintsInspector
```

<a id="sym-120564"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.cpp, строка 35 · function

```
void FChaosVDCharacterGroundConstraintDataComponentVisualizer::RegisterVisualizerMenus()
```

AST · строки 35–47

```
37 Объявляет — FName MenuSection("CharacterGroundConstraintDataVisualization.Show");
38 Объявляет — FText MenuSectionLabel = LOCTEXT("CharacterConstraintDataVisualizationShowMenuLabel", "Character Ground Constraints Data Visualization");
39 Объявляет — FText FlagsMenuLabel = LOCTEXT("CharacterConstraintDataVisualizationFlagsMenuLabel", "Character Ground Constraints Data Flags");
40 Объявляет — FText FlagsMenuTooltip = LOCTEXT("CharacterConstraintDataVisualizationFlagsMenuToolTip", "Set of flags to enable/disable visibility of specific types of Character Constraints data");
41 Объявляет — FSlateIcon FlagsMenuIcon = FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("ClassIcon.Character"));
43 Объявляет — FText SettingsMenuLabel = LOCTEXT("CharacterConstraintDataVisualizationMenuLabel", "Character Ground Constraints Visualization Settings");
44 Объявляет — FText SettingsMenuTooltip = LOCTEXT("CharacterConstraintDataVisualizationMenuToolTip", "Options to change how the recorded Character Constraints data is debug drawn");
46 Вызывает CreateGenericVisualizerMenu<UChaosVDCharacterConstraintsVisualizationSettings, EChaosVDCharacterGroundConstraintDataVisualizationFlags>(Chaos::VisualDebugger::Menus::ShowMenuName, MenuSection, MenuSectionLabel, FlagsMenuLabel, FlagsMenuTooltip, FlagsMenuIcon, SettingsMenuLabel, SettingsMenuTooltip)
```

<a id="sym-120565"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.cpp, строка 49 · function

```
void FChaosVDCharacterGroundConstraintDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 49–122

```
51 Объявляет — const UChaosVDSolverCharacterGroundConstraintDataComponent* ConstraintDataComponent = Cast<UChaosVDSolverCharacterGroundConstraintDataComponent>(Component);
52 Если (!ConstraintDataComponent)
54   Завершает вызов без значения
57 Объявляет — AChaosVDSolverInfoActor* SolverInfoActor = Cast<AChaosVDSolverInfoActor>(Component->GetOwner());
58 Если (!SolverInfoActor)
60   Завершает вызов без значения
63 Если (!SolverInfoActor->IsVisible())
65   Завершает вызов без значения
68 Объявляет — const TSharedPtr<FChaosVDScene> CVDScene = SolverInfoActor->GetScene().Pin();
69 Если (!CVDScene)
71   Завершает вызов без значения
74 Объявляет — const TSharedPtr<FChaosVDRecording> CVDRecording = CVDScene->GetLoadedRecording();
75 Если (!CVDRecording)
77   Завершает вызов без значения
80 Объявляет — FChaosVDCharacterGroundConstraintVisualizationDataContext VisualizationContext;
81 Записывает в VisualizationContext.CVDScene значение CVDScene
82 Записывает в VisualizationContext.SpaceTransform значение SolverInfoActor->GetSimulationTransform()
83 Записывает в VisualizationContext.SolverInfoActor значение SolverInfoActor
85 Записывает в VisualizationContext.VisualizationFlags значение static_cast<uint32>(UChaosVDCharacterConstraintsVisualizationSettings::GetDataVisualizationFlags())
86 Записывает в VisualizationContext.DebugDrawSettings значение FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCharacterConstraintsVisualizationSettings>()
88 Если (!VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::EnableDraw))
90   Завершает вызов без значения
93 Объявляет — TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = CVDScene->GetSolverDataSelectionObject().Pin();
94 Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> SelectionHandle;
95 Если (SelectionObject)
97   Записывает в SelectionHandle значение SelectionObject->GetCurrentSelectionHandle()
101 Объявляет — const bool bDrawOnlySelected = VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::OnlyDrawSelected) && SelectionHandle && SelectionHandle->IsSelected();
102 Если (bDrawOnlySelected)
104   Если (FChaosVDCharacterGroundConstraint* Constraint = SelectionHandle->GetData<FChaosVDCharacterGroundConstraint>())
106     Записывает в VisualizationContext.DataSelectionHandle значение SelectionHandle
107     Вызывает DrawConstraint(Component, *Constraint, VisualizationContext, View, PDI)
110 Иначе
112   Перебор — for (const TSharedPtr<FChaosVDConstraintDataWrapperBase>& Constraint : ConstraintDataComponent->GetAllConstraints())
114     Операция — static_assert(std::is_base_of_v<FChaosVDConstraintDataWrapperBase, FChaosVDCharacterGroundConstraint>, "Only FChaosVDCharacterGroundConstraint is supported");
115     Если (FChaosVDCharacterGroundConstraint* CharacterGroundConstraint = static_cast<FChaosVDCharacterGroundConstraint*>(Constraint.Get()))
117       Записывает в VisualizationContext.DataSelectionHandle значение SelectionObject->MakeSelectionHandle(StaticCastSharedPtr<FChaosVDCharacterGroundConstraint>(Constraint))
118       Вызывает DrawConstraint(Component, *CharacterGroundConstraint, VisualizationContext, View, PDI)
```

<a id="sym-120566"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.cpp, строка 124 · function

```
bool FChaosVDCharacterGroundConstraintDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

AST · строки 124–127

```
126 Возвращает VisProxy.DataSelectionHandle && VisProxy.DataSelectionHandle->IsA<FChaosVDCharacterGroundConstraint>()
```

<a id="sym-120567"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::DrawConstraint

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.cpp, строка 129 · function

```
void FChaosVDCharacterGroundConstraintDataComponentVisualizer::DrawConstraint(const UActorComponent * Component,const FChaosVDCharacterGroundConstraint & InConstraintData,FChaosVDCharacterGroundConstraintVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 129–254

```
131 Объявляет — using namespace Chaos::VisualDebugger::Utils;
133 Если (!VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::DrawDisabled))
135   Если (InConstraintData.State.bDisabled)
137     Завершает вызов без значения
141 Если (!Component)
143   Завершает вызов без значения
146 Объявляет — const UChaosVDCharacterConstraintsVisualizationSettings* DebugDrawSettings = Cast<UChaosVDCharacterConstraintsVisualizationSettings>(VisualizationContext.DebugDrawSettings);
147 Если (!DebugDrawSettings)
149   Завершает вызов без значения
152 Если (!PDI)
154   Завершает вызов без значения
157 Если (!View)
159   Завершает вызов без значения
162 Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> CharacterParticleData = nullptr;
164 Если (TSharedPtr<FChaosVDSceneParticle> CharacterParticle = VisualizationContext.SolverInfoActor->GetParticleInstance(InConstraintData.CharacterParticleIndex))
166   Записывает в CharacterParticleData значение CharacterParticle->GetParticleData()
169 Если (!CharacterParticleData)
171   Завершает вызов без значения
174 Если (!CharacterParticleData->ParticleMassProps.HasValidData())
178   Завершает вызов без значения
181 Вызывает PDI->SetHitProxy(new HChaosVDComponentVisProxy(Component, VisualizationContext.DataSelectionHandle))
183 Объявляет — const float LineThickness = VisualizationContext.DataSelectionHandle && VisualizationContext.DataSelectionHandle->IsSelected() ? DebugDrawSettings->BaseLineThickness * 1.5f : DebugDrawSettings->BaseLineThickness;
185 Объявляет — const FVector CharacterPos = CharacterParticleData->ParticlePositionRotation.MX;
186 Объявляет — const FVector UpDir = InConstraintData.Settings.VerticalAxis;
188 Объявляет — const double GroundDistance = InConstraintData.Data.GroundDistance;
189 Объявляет — const double TargetHeight = InConstraintData.Settings.TargetHeight;
195 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::TargetDeltaPosition))
197   Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, CharacterPos, CharacterPos + InConstraintData.Data.TargetDeltaPosition, FText::GetEmpty(), FColor::Blue, DebugDrawSettings->DepthPriority, 0.5f * LineThickness)
200 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::TargetDeltaFacing))
202   Объявляет — const FVector Forward = CharacterParticleData->ParticlePositionRotation.MR * FVector::XAxisVector * DebugDrawSettings->GeneralScale * 10.0f;
203   Объявляет — const FVector TargetForward = FQuat(UpDir, InConstraintData.Data.TargetDeltaFacing) * Forward;
204   Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, CharacterPos, CharacterPos + Forward, FText::GetEmpty(), FColor::Silver, DebugDrawSettings->DepthPriority, 0.25f * LineThickness)
205   Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, CharacterPos, CharacterPos + TargetForward, FText::GetEmpty(), FColor::White, DebugDrawSettings->DepthPriority, 0.25f * LineThickness)
208 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::GroundQueryDistance))
210   Если (GroundDistance >= TargetHeight)
212     Если (GroundDistance <= 4.0f * TargetHeight)
214       Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, CharacterPos, CharacterPos - UpDir * TargetHeight, FColor::Green, FText::GetEmpty(), DebugDrawSettings->DepthPriority, LineThickness)
215       Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, CharacterPos - UpDir * TargetHeight, CharacterPos - UpDir * GroundDistance, FColor::Silver, FText::GetEmpty(), DebugDrawSettings->DepthPriority, LineThickness)
218   Иначе
220     Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, CharacterPos, CharacterPos - UpDir * GroundDistance, FColor::Green, FText::GetEmpty(), DebugDrawSettings->DepthPriority, LineThickness)
221     Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, CharacterPos - UpDir * GroundDistance, CharacterPos - UpDir * TargetHeight, FColor::Red, FText::GetEmpty(), DebugDrawSettings->DepthPriority, LineThickness)
225 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::GroundQueryNormal))
227   Если (GroundDistance < 4.0f * TargetHeight)
229     Объявляет — const FVector ScaledGroundNormal = 10.0f * InConstraintData.Data.GroundNormal * DebugDrawSettings->GeneralScale;
230     Объявляет — const FVector GroundPos = CharacterPos - UpDir * GroundDistance;
231     Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, GroundPos, GroundPos + ScaledGroundNormal, FText::GetEmpty(), FColor::Cyan, DebugDrawSettings->DepthPriority, 0.25f * LineThickness)
235 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::AppliedNormalForce))
237   Объявляет — const FVector NormalForce = DebugDrawSettings->ForceScale * InConstraintData.Data.GroundNormal.Dot(InConstraintData.State.SolverAppliedForce) * InConstraintData.Data.GroundNormal;
238   Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, CharacterPos, CharacterPos + NormalForce, FText::GetEmpty(), DebugDrawSettings->NormalForceColor, DebugDrawSettings->DepthPriority, LineThickness)
241 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::AppliedRadialForce))
243   Объявляет — const FVector RadialForce = DebugDrawSettings->ForceScale * (InConstraintData.State.SolverAppliedForce - InConstraintData.Data.GroundNormal.Dot(InConstraintData.State.SolverAppliedForce) * InConstraintData.Data.GroundNormal);
244   Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, CharacterPos, CharacterPos + RadialForce, FText::GetEmpty(), DebugDrawSettings->NormalForceColor, DebugDrawSettings->DepthPriority, LineThickness)
247 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags::AppliedTorque))
249   Объявляет — const FVector Torque = DebugDrawSettings->TorqueScale * InConstraintData.State.SolverAppliedTorque;
250   Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, CharacterPos, CharacterPos + Torque, FText::GetEmpty(), DebugDrawSettings->TorqueColor, DebugDrawSettings->DepthPriority, LineThickness)
253 Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-120568"></a>

## FChaosVDCharacterGroundConstraintVisualizationDataContext::IsVisualizationFlagEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.h, строка 21 · prototype

```
bool FChaosVDCharacterGroundConstraintVisualizationDataContext::IsVisualizationFlagEnabled(EChaosVDCharacterGroundConstraintDataVisualizationFlags Flag) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120562)

<a id="sym-120569"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::FChaosVDCharacterGroundConstraintDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.h, строка 30 · prototype

```
FChaosVDCharacterGroundConstraintDataComponentVisualizer::FChaosVDCharacterGroundConstraintDataComponentVisualizer()
```

[Разбор связанной реализации](symbols-0121.md#sym-120563)

<a id="sym-120570"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.h, строка 32 · prototype

```
void FChaosVDCharacterGroundConstraintDataComponentVisualizer::RegisterVisualizerMenus()
```

[Разбор связанной реализации](symbols-0121.md#sym-120564)

<a id="sym-120571"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.h, строка 34 · prototype

```
void FChaosVDCharacterGroundConstraintDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120565)

<a id="sym-120572"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.h, строка 36 · prototype

```
bool FChaosVDCharacterGroundConstraintDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

[Разбор связанной реализации](symbols-0121.md#sym-120566)

<a id="sym-120573"></a>

## FChaosVDCharacterGroundConstraintDataComponentVisualizer::DrawConstraint

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDCharacterGroundConstraintsDataComponentVisualizer.h, строка 40 · prototype

```
void FChaosVDCharacterGroundConstraintDataComponentVisualizer::DrawConstraint(const UActorComponent * Component,const FChaosVDCharacterGroundConstraint & InConstraintData,FChaosVDCharacterGroundConstraintVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120567)

<a id="sym-120574"></a>

## IMPLEMENT_HIT_PROXY

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDComponentVisualizerBase.cpp, строка 12 · function

```
IMPLEMENT_HIT_PROXY(HChaosVDComponentVisProxy,HComponentVisProxy)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 12–18

```
17 Возвращает false
```

<a id="sym-120575"></a>

## FChaosVDComponentVisualizerBase::VisProxyHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDComponentVisualizerBase.cpp, строка 20 · function

```
bool FChaosVDComponentVisualizerBase::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

AST · строки 20–51

```
22 Объявляет — const HChaosVDComponentVisProxy* ChaosVDHitProxy = HitProxyCast<HChaosVDComponentVisProxy>(VisProxy);
23 Если (ChaosVDHitProxy == nullptr)
25   Возвращает false
28 Если (!CanHandleClick(*ChaosVDHitProxy))
30   Возвращает false
33 Объявляет — const TSharedPtr<SChaosVDMainTab> MainTabToolkitHost = InViewportClient->GetModeTools() ? StaticCastSharedPtr<SChaosVDMainTab>(InViewportClient->GetModeTools()->GetToolkitHost()) : nullptr;
34 Если (!MainTabToolkitHost)
36   Возвращает false
39 Если (TSharedPtr<FChaosVDScene> CVDScene = MainTabToolkitHost->GetChaosVDEngineInstance()->GetCurrentScene())
42   Если (const TSharedPtr<FTabManager> TabManager = MainTabToolkitHost ? MainTabToolkitHost->GetTabManager() : nullptr)
44     Вызывает TabManager->TryInvokeTab(InspectorTabID)
47   Возвращает SelectVisualizedData(*ChaosVDHitProxy, CVDScene.ToSharedRef(), MainTabToolkitHost.ToSharedRef())
50 Возвращает false
```

<a id="sym-120576"></a>

## FChaosVDComponentVisualizerBase::SelectVisualizedData

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDComponentVisualizerBase.cpp, строка 53 · function

```
bool FChaosVDComponentVisualizerBase::SelectVisualizedData(const HChaosVDComponentVisProxy & VisProxy,const TSharedRef<FChaosVDScene> & InCVDScene,const TSharedRef<SChaosVDMainTab> & InMainTabToolkitHost)
```

AST · строки 53–63

```
55 Если (TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = InCVDScene->GetSolverDataSelectionObject().Pin())
57   Вызывает SelectionObject->SelectData(VisProxy.DataSelectionHandle)
59   Возвращает true
62 Возвращает false
```

<a id="sym-120577"></a>

## FChaosVDDebugDrawUtils::DrawArrowVector

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 27 · function

```
void FChaosVDDebugDrawUtils::DrawArrowVector(FPrimitiveDrawInterface * PDI,const FVector & StartLocation,const FVector & EndLocation,const FText & InDebugText,const FColor & Color,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 27–66

```
29 Если (!PDI)
31   Завершает вызов без значения
34 Если (!CanDebugDraw())
36   Завершает вызов без значения
39 Объявляет — const FVector LineVectorToDraw = EndLocation - StartLocation;
41 Объявляет — FVector ArrowDir;
42 Объявляет — float ArrowLength;
43 Вызывает LineVectorToDraw.ToDirectionAndLength(ArrowDir, ArrowLength)
45 Объявляет — FVector YAxis, ZAxis;
46 Вызывает ArrowDir.FindBestAxisVectors(YAxis,ZAxis)
47 Объявляет — const FMatrix ArrowTransformMatrix(ArrowDir, YAxis, ZAxis,StartLocation);
49 Объявляет — constexpr float MinTipOfArrowSize = 0.2f;
50 Объявляет — constexpr float MaxTipOfArrowSize = 10.0f;
51 Объявляет — constexpr float MaxVectorSizeForArrow = 100.0f;
53 Объявляет — const float ProportionalArrowSize = MaxTipOfArrowSize * (ArrowLength / MaxVectorSizeForArrow);
54 Объявляет — const float ArrowSize = FMath::Clamp(ProportionalArrowSize, MinTipOfArrowSize, MaxTipOfArrowSize);
56 Вызывает DrawDirectionalArrow(PDI, ArrowTransformMatrix, Color, ArrowLength, ArrowSize, static_cast<uint8>(DepthPriority), Thickness)
58 Вызывает IncreaseDebugDrawLineCounter()
60 Если (!InDebugText.IsEmpty())
63   Объявляет — const FVector TextWorldPosition = StartLocation + LineVectorToDraw * 0.5f;
64   Вызывает DrawText(InDebugText, TextWorldPosition , Color)
```

<a id="sym-120578"></a>

## FChaosVDDebugDrawUtils::DrawPoint

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 68 · function

```
void FChaosVDDebugDrawUtils::DrawPoint(FPrimitiveDrawInterface * PDI,const FVector & Location,const FText & InDebugText,const FColor & Color,float Size,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 68–91

```
70 Если (!PDI)
72   Завершает вызов без значения
75 Если (InDebugText.IsEmpty())
77   Завершает вызов без значения
80 Если (!CanDebugDraw())
82   Завершает вызов без значения
85 Вызывает PDI->DrawPoint(Location, Color, Size, static_cast<uint8>(DepthPriority))
87 Если (!InDebugText.IsEmpty())
89   Вызывает DrawText(InDebugText, Location, Color)
```

<a id="sym-120579"></a>

## FChaosVDDebugDrawUtils::DrawString

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 93 · function

```
void FChaosVDDebugDrawUtils::DrawString(FStringView StringToDraw,const FVector & Location,const FColor & Color,EChaosVDDebugDrawTextLocationMode LocationMode)
```

AST · строки 93–99

```
95 Если (!StringToDraw.IsEmpty())
97   Вызывает TextToDrawQueue.Enqueue({ FText::AsCultureInvariant(StringToDraw.GetData()), LocationMode, Location, Color })
```

<a id="sym-120580"></a>

## FChaosVDDebugDrawUtils::DrawText

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 101 · function

```
void FChaosVDDebugDrawUtils::DrawText(const FText & InText,const FVector & Location,const FColor & Color,EChaosVDDebugDrawTextLocationMode LocationMode)
```

AST · строки 101–107

```
103 Если (!InText.IsEmptyOrWhitespace())
105   Вызывает TextToDrawQueue.Enqueue({ InText, LocationMode, Location, Color })
```

<a id="sym-120581"></a>

## FChaosVDDebugDrawUtils::DrawOnScreenWarning

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 109 · function

```
void FChaosVDDebugDrawUtils::DrawOnScreenWarning(const FText & InText,const FColor & Color)
```

AST · строки 109–122

```
111 Если (!GEngine)
113   Завершает вызов без значения
116 Объявляет — static FVector WarningStartPosition = FVector(45.0, 40.0 ,0.0);
117 Объявляет — constexpr int32 LineSpaceY = 20;
118 Операция — CurrentWarningsBeingDrawn++
120 Объявляет — const FVector WarningPosition = WarningStartPosition + FVector(0.0, LineSpaceY * CurrentWarningsBeingDrawn,0.0);
121 Вызывает TextToDrawQueue.Enqueue({ InText, EChaosVDDebugDrawTextLocationMode::Screen, WarningPosition, Color })
```

<a id="sym-120582"></a>

## FChaosVDDebugDrawUtils::DrawCircle

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 124 · function

```
void FChaosVDDebugDrawUtils::DrawCircle(FPrimitiveDrawInterface * PDI,const FVector & Origin,float Radius,int32 Segments,const FColor & Color,float Thickness,const FVector & XAxis,const FVector & YAxis,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority)
```

AST · строки 124–160

```
126 Если (!PDI)
128   Завершает вызов без значения
131 Если (!CanDebugDraw())
133   Завершает вызов без значения
136 Объявляет — constexpr float DepthBias = 0.0f;
137 Объявляет — const bool bScreenSpace = Thickness > 0;
140 Записывает в Segments значение FMath::Max(Segments, 2)
141 Объявляет — const float AngleDelta = 2.0f * UE_PI / static_cast<float>(Segments);
142 Объявляет — FVector LastVertex = Origin + XAxis * Radius;
144 Вызывает PDI->AddReserveLines(static_cast<uint8>(DepthPriority), Segments, false, Thickness > SMALL_NUMBER)
146 Цикл — for (int32 SideIndex = 0; SideIndex < Segments; SideIndex++)
148   Объявляет — const float NextSideIndex = static_cast<float>(SideIndex + 1);
149   Объявляет — const FVector Vertex = Origin + (XAxis * FMath::Cos(AngleDelta * NextSideIndex) + YAxis * FMath::Sin(AngleDelta * NextSideIndex)) * Radius;
151   Вызывает PDI->DrawLine(LastVertex, Vertex, Color, static_cast<uint8>(DepthPriority), Thickness, DepthBias, bScreenSpace)
153   Записывает в LastVertex значение Vertex
156 Если (!InDebugText.IsEmpty())
158   Вызывает DrawText(InDebugText, Origin, Color)
```

<a id="sym-120583"></a>

## FChaosVDDebugDrawUtils::DrawBox

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 162 · function

```
void FChaosVDDebugDrawUtils::DrawBox(FPrimitiveDrawInterface * PDI,const FVector & InExtents,const FColor & InColor,const FTransform & InTransform,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 162–210

```
164 Если (!PDI)
166   Завершает вызов без значения
169 Если (!CanDebugDraw())
171   Завершает вызов без значения
174 Объявляет — constexpr int32 MaxBoxLines = 12;
176 Вызывает PDI->AddReserveLines(static_cast<uint8>(DepthPriority), MaxBoxLines, false, Thickness > SMALL_NUMBER)
179 Объявляет — static TPair<FVector, FVector> VertexOffsetDirectionFromOrigin[MaxBoxLines] = { {FVector(1,1,1), FVector(1,-1,1)}, {FVector(1,-1,1) ,FVector(-1,-1,1)}, {FVector(-1,-1,1), FVector(-1,1,1)}, {FVector(-1,1,1), FVector(1,1,1)}, {FVector(1,1,-1), FVector(1,-1,-1)}, {FVector(1, -1,-1), FVector(-1,-1,-1)}, {FVector(-1,-1,-1), FVector(-1,1,-1)}, {FVector(-1,1,-1), FVector(1,1,-1)}, {FVector(1,1,1), FVector(1,1,-1)}, {FVector(1,-1,1), FVector(1,-1,-1)}, {FVector(-1,-1,1), FVector(-1,-1,-1)}, {FVector(-1, 1,1), FVector(-1,1,-1)}, };
195 Объявляет — constexpr float DepthBias = 0.0f;
196 Объявляет — const bool bScreenSpace = Thickness > 0;
198 Цикл — for (int32 BoxLineIndex = 0; BoxLineIndex < MaxBoxLines; BoxLineIndex++)
200   Объявляет — FVector LineStart = InTransform.TransformPosition(InExtents * VertexOffsetDirectionFromOrigin[BoxLineIndex].Key);
201   Объявляет — FVector LineEnd = InTransform.TransformPosition(InExtents * VertexOffsetDirectionFromOrigin[BoxLineIndex].Value);
203   Вызывает PDI->DrawLine(LineStart, LineEnd, InColor, static_cast<uint8>(DepthPriority), Thickness,DepthBias, bScreenSpace)
206 Если (!InDebugText.IsEmpty())
208   Вызывает DrawText(InDebugText, InTransform.GetLocation(), InColor)
```

<a id="sym-120584"></a>

## FChaosVDDebugDrawUtils::DrawLine

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 212 · function

```
void FChaosVDDebugDrawUtils::DrawLine(FPrimitiveDrawInterface * PDI,const FVector & InStartPosition,const FVector & InEndPosition,const FColor & InColor,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 212–237

```
214 Если (!PDI)
216   Завершает вызов без значения
219 Если (!CanDebugDraw())
221   Завершает вызов без значения
224 Объявляет — constexpr float DepthBias = 0.0f;
225 Объявляет — const bool bScreenSpace = Thickness > 0;
227 Вызывает PDI->DrawLine(InStartPosition, InEndPosition, InColor, static_cast<uint8>(DepthPriority), Thickness, DepthBias, bScreenSpace)
229 Вызывает IncreaseDebugDrawLineCounter()
231 Если (!InDebugText.IsEmpty())
234   Объявляет — const FVector TextWorldPosition = InStartPosition + ((InEndPosition - InStartPosition) * 0.5f);
235   Вызывает DrawText(InDebugText, TextWorldPosition, InColor)
```

<a id="sym-120585"></a>

## FChaosVDDebugDrawUtils::DrawImplicitObject

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 239 · function

```
void FChaosVDDebugDrawUtils::DrawImplicitObject(FPrimitiveDrawInterface * PDI,const TSharedPtr<FChaosVDGeometryBuilder> & GeometryGenerator,const Chaos::FConstImplicitObjectPtr & ImplicitObject,const FTransform & InWorldTransform,const FColor & InColor,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 239–312

```
241 Если (!PDI)
243   Завершает вызов без значения
246 Если (!CanDebugDraw())
248   Завершает вызов без значения
251 Если (!ImplicitObject.IsValid())
253   Завершает вызов без значения
256 Объявляет — using namespace Chaos;
257 Объявляет — const EImplicitObjectType InnerType = GetInnerType(ImplicitObject->GetType());
259 Если (InnerType == ImplicitObjectType::Union || InnerType == ImplicitObjectType::UnionClustered)
261   Если (const FImplicitObjectUnion* Union = ImplicitObject->template AsA<FImplicitObjectUnion>())
263     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Union->GetObjects().Num(); ++ObjectIndex)
265       Объявляет — const FImplicitObjectPtr& UnionImplicit = Union->GetObjects()[ObjectIndex];
266       Вызывает DrawImplicitObject(PDI, GeometryGenerator, UnionImplicit.GetReference(), InWorldTransform, InColor, InDebugText, DepthPriority, Thickness)
270   Завершает вызов без значения
273 Если (InnerType == ImplicitObjectType::Transformed)
275   Если (const TImplicitObjectTransformed<FReal, 3>* Transformed = ImplicitObject->template GetObject<TImplicitObjectTransformed<FReal, 3>>())
277     Вызывает DrawImplicitObject(PDI, GeometryGenerator, Transformed->GetTransformedObject(), Transformed->GetTransform() * InWorldTransform, InColor, InDebugText, DepthPriority, Thickness)
280   Завершает вызов без значения
283 Объявляет — constexpr float SimpleShapesComplexityFactor = 0.5f;
285 Объявляет — FRigidTransform3 ExtractedTransform = InWorldTransform;
286 Объявляет — const bool bNeedsUnpack = GeometryGenerator->ImplicitObjectNeedsUnpacking(ImplicitObject);
287 Объявляет — const FImplicitObject* ImplicitObjectToProcess = bNeedsUnpack ? GeometryGenerator->UnpackImplicitObject(ImplicitObject, ExtractedTransform) : ImplicitObject.GetReference();
289 Если (const TSharedPtr<UE::Geometry::FMeshShapeGenerator> MeshGenerator = GeometryGenerator->CreateMeshGeneratorForImplicitObject(ImplicitObjectToProcess, SimpleShapesComplexityFactor))
291   Вызывает GeometryGenerator->AdjustedTransformForImplicit(ImplicitObject, ExtractedTransform)
292   Вызывает MeshGenerator->Generate()
294   Вызывает PDI->AddReserveLines(static_cast<uint8>(DepthPriority), MeshGenerator->Triangles.Num() * 3, false, Thickness > SMALL_NUMBER)
296   Перебор — for (const UE::Geometry::FIndex3i& Triangle : MeshGenerator->Triangles)
298     Объявляет — FVector VertexA = ExtractedTransform.TransformPosition(MeshGenerator->Vertices[Triangle.A]);
299     Объявляет — FVector VertexB = ExtractedTransform.TransformPosition(MeshGenerator->Vertices[Triangle.B]);
300     Объявляет — FVector VertexC = ExtractedTransform.TransformPosition(MeshGenerator->Vertices[Triangle.C]);
302     Вызывает DrawLine(PDI, VertexA, VertexB, InColor, FText::GetEmpty(), DepthPriority, Thickness)
303     Вызывает DrawLine(PDI, VertexB, VertexC, InColor, FText::GetEmpty(), DepthPriority, Thickness)
304     Вызывает DrawLine(PDI, VertexC, VertexA, InColor, FText::GetEmpty(), DepthPriority, Thickness)
308 Если (!InDebugText.IsEmpty())
310   Вызывает DrawText(InDebugText, InWorldTransform.GetLocation(), InColor)
```

<a id="sym-120586"></a>

## FChaosVDDebugDrawUtils::DrawSphere

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 314 · function

```
void FChaosVDDebugDrawUtils::DrawSphere(FPrimitiveDrawInterface * PDI,const FVector & Center,float Radius,int32 Segments,const FColor & InColor,const FText & InDebugText,ESceneDepthPriorityGroup DepthPriority,float Thickness)
```

AST · строки 314–361

```
319 Записывает в Segments значение FMath::Max(Segments, 4)
321 Объявляет — const float AngleInc = 2.f * UE_PI / static_cast<float>(Segments);
322 Объявляет — int32 NumSegmentsY = Segments;
323 Объявляет — float Latitude = AngleInc;
324 Объявляет — float SinY1 = 0.0f, CosY1 = 1.0f;
326 Вызывает PDI->AddReserveLines(static_cast<uint8>(DepthPriority), NumSegmentsY * Segments * 2, false, Thickness > SMALL_NUMBER)
327 Цикл с условием — while (NumSegmentsY--)
329   Объявляет — const float SinY2 = FMath::Sin(Latitude);
330   Объявляет — const float CosY2 = FMath::Cos(Latitude);
332   Объявляет — FVector Vertex1 = FVector(SinY1, 0.0f, CosY1) * Radius + Center;
333   Объявляет — FVector Vertex3 = FVector(SinY2, 0.0f, CosY2) * Radius + Center;
334   Объявляет — float Longitude = AngleInc;
336   Объявляет — int32 NumSegmentsX = Segments;
337   Цикл с условием — while (NumSegmentsX--)
339     Объявляет — const float SinX = FMath::Sin(Longitude);
340     Объявляет — const float CosX = FMath::Cos(Longitude);
342     Объявляет — const FVector Vertex2 = FVector((CosX * SinY1), (SinX * SinY1), CosY1) * Radius + Center;
343     Объявляет — const FVector Vertex4 = FVector((CosX * SinY2), (SinX * SinY2), CosY2) * Radius + Center;
345     Вызывает DrawLine(PDI, Vertex1, Vertex2, InColor, FText::GetEmpty(), DepthPriority, Thickness)
346     Вызывает DrawLine(PDI, Vertex1, Vertex3, InColor, FText::GetEmpty(), DepthPriority, Thickness)
348     Записывает в Vertex1 значение Vertex2
349     Записывает в Vertex3 значение Vertex4
350     Обновляет Longitude операцией += с AngleInc
352   Записывает в SinY1 значение SinY2
353   Записывает в CosY1 значение CosY2
354   Обновляет Latitude операцией += с AngleInc
357 Если (!InDebugText.IsEmpty())
359   Вызывает DrawText(InDebugText, Center, InColor)
```

<a id="sym-120587"></a>

## FChaosVDDebugDrawUtils::DrawCanvas

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 363 · function

```
void FChaosVDDebugDrawUtils::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 363–403

```
365 Если (!GEngine)
367   Завершает вызов без значения
370 Цикл с условием — while (!TextToDrawQueue.IsEmpty())
372   Объявляет — FChaosVDQueuedTextToDraw TextToDraw;
373   Если (TextToDrawQueue.Dequeue(TextToDraw))
375     Объявляет — FVector2D LocationToDraw;
376     Объявляет — bool bHasValidLocation = false;
377     Выбор ветви — switch (TextToDraw.LocationMode)
379       Ветка EChaosVDDebugDrawTextLocationMode::World
381         Записывает в bHasValidLocation значение View.ViewFrustum.IntersectPoint(TextToDraw.Location) && View.WorldToPixel(TextToDraw.Location, LocationToDraw)
382         Обновляет LocationToDraw операцией /= с View.Family->DebugDPIScale
383         Выходит из ближайшего цикла или switch — break;
385       Ветка EChaosVDDebugDrawTextLocationMode::Screen
387         Записывает в LocationToDraw значение FVector2D(TextToDraw.Location.X, TextToDraw.Location.Y)
388         Записывает в bHasValidLocation значение true
390       Ветка default
391         Выходит из ближайшего цикла или switch — break;
394     Если (bHasValidLocation)
396       Объявляет — FCanvasTextItem TextItem(LocationToDraw, TextToDraw.Text, GEngine->GetSmallFont(), TextToDraw.Color);
397       Записывает в TextItem.Scale значение FVector2D::UnitVector
398       Вызывает TextItem.EnableShadow(FLinearColor::Black)
399       Вызывает TextItem.Draw(&Canvas)
```

<a id="sym-120588"></a>

## FChaosVDDebugDrawUtils::CanDebugDraw

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 405 · function

```
bool FChaosVDDebugDrawUtils::CanDebugDraw()
```

Результат определяет оператор <= для левого операнда CurrentLinesDrawn и правого операнда MaxLinesToDrawPerFrame.

AST · строки 405–408

```
407 Возвращает CurrentLinesDrawn <= MaxLinesToDrawPerFrame
```

<a id="sym-120589"></a>

## FChaosVDDebugDrawUtils::DebugDrawFrameEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 410 · function

```
void FChaosVDDebugDrawUtils::DebugDrawFrameEnd()
```

AST · строки 410–415

```
412 Записывает в bIsShowingDebugDrawLimitWarning значение false
413 Записывает в CurrentLinesDrawn значение 0
414 Записывает в CurrentWarningsBeingDrawn значение 0
```

<a id="sym-120590"></a>

## FChaosVDDebugDrawUtils::IncreaseDebugDrawLineCounter

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 417 · function

```
void FChaosVDDebugDrawUtils::IncreaseDebugDrawLineCounter()
```

AST · строки 417–427

```
419 Операция — CurrentLinesDrawn++
421 Если (!CanDebugDraw() && !bIsShowingDebugDrawLimitWarning)
423   Записывает в bIsShowingDebugDrawLimitWarning значение true
425   Вызывает DrawOnScreenWarning(LOCTEXT("DebugDrawLimitWarning", "Max Debug Draw lines limit reached!. Try selecting fewer debug draw categories of focus the camera in a narrower area."), FColor::Yellow)
```

<a id="sym-120591"></a>

## Chaos::VisualDebugger::Utils::GenerateDebugTextForVector

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 429 · function

```
FString Chaos::VisualDebugger::Utils::GenerateDebugTextForVector(const FVector & InVector,const FString & VectorName,const FString & InVectorUnits)
```

Границы Ctags · строки 429–432

```
431 Возвращает FString::Format(TEXT("{5} : {0} {4} \n	|-- X : {1} {4} \n	|-- Y : {2} {4} \n	|-- Z : {3} {4}"), {InVector.Size(), InVector.X, InVector.Y, InVector.Z, InVectorUnits, VectorName })
```

<a id="sym-120592"></a>

## Chaos::VisualDebugger::Utils::CalculateSceneQueryShapeBounds

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDDebugDrawUtils.cpp, строка 434 · function

```
FBox Chaos::VisualDebugger::Utils::CalculateSceneQueryShapeBounds(const TSharedRef<FChaosVDQueryDataWrapper> & InSceneQueryData,const TSharedRef<FChaosVDRecording> InRecordedData)
```

Границы Ctags · строки 434–458

```
436 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
437 Объявляет — const FConstImplicitObjectPtr* InputShapePtrPtr = InRecordedData->GetGeometryMap().Find(InSceneQueryData->InputGeometryKey);
438 Объявляет — const FConstImplicitObjectPtr InputShapePtr = InputShapePtrPtr ? *InputShapePtrPtr : nullptr;
440 Если (InputShapePtr && InputShapePtr->HasBoundingBox())
442   Объявляет — FAABB3 StartBounds = InputShapePtr->CalculateTransformedBounds(FRigidTransform3(InSceneQueryData->StartLocation, InSceneQueryData->GeometryOrientation));
443   Обновляет BoundsBuilder операцией += с FBox(StartBounds.Min(), StartBounds.Max())
445   Если (InSceneQueryData->Type != EChaosVDSceneQueryType::Overlap)
447     Объявляет — FAABB3 EndBounds = InputShapePtr->CalculateTransformedBounds(FRigidTransform3(InSceneQueryData->EndLocation, InSceneQueryData->GeometryOrientation));
448     Обновляет BoundsBuilder операцией += с FBox(EndBounds.Min(), EndBounds.Max())
451 Иначе
453   Обновляет BoundsBuilder операцией += с InSceneQueryData->EndLocation
454   Обновляет BoundsBuilder операцией += с InSceneQueryData->StartLocation
457 Возвращает FBoxSphereBounds(BoundsBuilder).GetBox()
```

<a id="sym-120593"></a>

## Chaos::VisualDebugger::Utils::GetCoMWorldPosition

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 27 · function

```
FVector Chaos::VisualDebugger::Utils::GetCoMWorldPosition(const FChaosVDParticleDataWrapper & ParticleData)
```

AST · строки 27–35

```
29 Если (ensure(ParticleData.ParticlePositionRotation.HasValidData() && ParticleData.ParticleMassProps.HasValidData()))
31   Возвращает ParticleData.ParticlePositionRotation.MX + ParticleData.ParticlePositionRotation.MR.RotateVector(ParticleData.ParticleMassProps.MCenterOfMass)
34 Возвращает FVector::ZeroVector
```

<a id="sym-120594"></a>

## Chaos::VisualDebugger::Utils::GetCoMWorldRotation

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 37 · function

```
FQuat Chaos::VisualDebugger::Utils::GetCoMWorldRotation(const FChaosVDParticleDataWrapper & ParticleData)
```

AST · строки 37–45

```
39 Если (ensure(ParticleData.ParticlePositionRotation.HasValidData() && ParticleData.ParticleMassProps.HasValidData()))
41   Возвращает ParticleData.ParticlePositionRotation.MR * ParticleData.ParticleMassProps.MRotationOfMass
44 Возвращает FQuat::Identity
```

<a id="sym-120595"></a>

## Chaos::VisualDebugger::Utils::ParticleLocalToCoMLocal

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 47 · function

```
FVector Chaos::VisualDebugger::Utils::ParticleLocalToCoMLocal(const FChaosVDParticleDataWrapper & ParticleData,const FVector & Position)
```

AST · строки 47–55

```
49 Если (ensure(ParticleData.ParticleMassProps.HasValidData()))
51   Возвращает ParticleData.ParticleMassProps.MRotationOfMass.UnrotateVector(Position - ParticleData.ParticleMassProps.MCenterOfMass)
54 Возвращает FVector::ZeroVector
```

<a id="sym-120596"></a>

## Chaos::VisualDebugger::Utils::ParticleLocalToCoMLocal

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 57 · function

```
FQuat Chaos::VisualDebugger::Utils::ParticleLocalToCoMLocal(const FChaosVDParticleDataWrapper & ParticleData,const FQuat & Rotation)
```

AST · строки 57–65

```
59 Если (ensure(ParticleData.ParticleMassProps.HasValidData()))
61   Возвращает ParticleData.ParticleMassProps.MRotationOfMass.Inverse()* Rotation
64 Возвращает FQuat::Identity
```

<a id="sym-120597"></a>

## Chaos::VisualDebugger::Utils::ParticleLocalToCoMLocal

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 67 · function

```
FTransform Chaos::VisualDebugger::Utils::ParticleLocalToCoMLocal(const FChaosVDParticleDataWrapper & ParticleData,const FTransform & Transform)
```

AST · строки 67–70

```
69 Возвращает FTransform(ParticleLocalToCoMLocal(ParticleData, Transform.GetRotation()), ParticleLocalToCoMLocal(ParticleData, Transform.GetTranslation()))
```

<a id="sym-120598"></a>

## Chaos::VisualDebugger::Utils::CalculateConstraintSpace

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 72 · function

```
void Chaos::VisualDebugger::Utils::CalculateConstraintSpace(const FChaosVDParticleDataWrapper & ParticleData0,const FChaosVDParticleDataWrapper & ParticleData1,const FChaosVDJointConstraint & InJointConstraintData,FVector & OutX0,FMatrix33 & OutR0,FVector & OutX1,FMatrix33 & OutR1)
```

AST · строки 72–93

```
79 Объявляет — const FChaosVDParticleDataWrapper& ParticleDataToEvaluate0 = ParticleData1;
80 Объявляет — const FChaosVDParticleDataWrapper& ParticleDataToEvaluate1 = ParticleData0;
82 Объявляет — const FVector P0 = GetCoMWorldPosition(ParticleDataToEvaluate0);
83 Объявляет — const FRotation3 Q0 = GetCoMWorldRotation(ParticleDataToEvaluate0);
84 Объявляет — const FVector P1 = GetCoMWorldPosition(ParticleDataToEvaluate1);
85 Объявляет — const FRotation3 Q1 = GetCoMWorldRotation(ParticleDataToEvaluate1);
86 Объявляет — const FRigidTransform3& XL0 = ParticleLocalToCoMLocal(ParticleDataToEvaluate0, InJointConstraintData.JointSettings.ConnectorTransforms[1]);
87 Объявляет — const FRigidTransform3& XL1 = ParticleLocalToCoMLocal(ParticleDataToEvaluate1, InJointConstraintData.JointSettings.ConnectorTransforms[0]);
89 Записывает в OutX0 значение P0 + Q0 * XL0.GetTranslation()
90 Записывает в OutX1 значение P1 + Q1 * XL1.GetTranslation()
91 Записывает в OutR0 значение FRotation3(Q0 * XL0.GetRotation()).ToMatrix()
92 Записывает в OutR1 значение FRotation3(Q1 * XL1.GetRotation()).ToMatrix()
```

<a id="sym-120599"></a>

## Chaos::VisualDebugger::Utils::GenerateSelectionAwareDebugColor

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 96 · function

```
FColor Chaos::VisualDebugger::Utils::GenerateSelectionAwareDebugColor(FLinearColor InBaseColor,bool bIsSelected)
```

AST · строки 96–99

```
98 Возвращает bIsSelected ? InBaseColor.ToFColorSRGB() : (InBaseColor * 0.75f).ToFColorSRGB()
```

<a id="sym-120600"></a>

## Chaos::VisualDebugger::Utils::IsParticleSleepingOrDynamic

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 101 · function

```
bool Chaos::VisualDebugger::Utils::IsParticleSleepingOrDynamic(const FChaosVDParticleDataWrapper & ParticleData)
```

AST · строки 101–104

```
103 Возвращает ParticleData.ParticleDynamicsMisc.MObjectState == EChaosVDObjectStateType::Dynamic || ParticleData.ParticleDynamicsMisc.MObjectState == EChaosVDObjectStateType::Sleeping
```

<a id="sym-120601"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::FChaosVDJointConstraintsDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 107 · function

```
FChaosVDJointConstraintsDataComponentVisualizer::FChaosVDJointConstraintsDataComponentVisualizer()
```

AST · строки 107–112

```
109 Вызывает FChaosVDJointConstraintsDataComponentVisualizer::RegisterVisualizerMenus()
111 Записывает в InspectorTabID значение FChaosVDTabID::ConstraintsInspector
```

<a id="sym-120602"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 114 · function

```
void FChaosVDJointConstraintsDataComponentVisualizer::RegisterVisualizerMenus()
```

AST · строки 114–126

```
116 Объявляет — FName MenuSection("JointConstraintDataVisualization.Show");
117 Объявляет — FText MenuSectionLabel = LOCTEXT("JointConstraintDataVisualizationShowMenuLabel", "Joint Constraint Data Visualization");
118 Объявляет — FText FlagsMenuLabel = LOCTEXT("JointConstraintDataVisualizationFlagsMenuLabel", "Joint Constraints Data Flags");
119 Объявляет — FText FlagsMenuTooltip = LOCTEXT("JointConstraintDataVisualizationFlagsMenuToolTip", "Set of flags to enable/disable visibility of specific types of joint constraint data");
120 Объявляет — FSlateIcon FlagsMenuIcon = FSlateIcon(FChaosVDStyle::Get().GetStyleSetName(), TEXT("ConnectionIcon"));
122 Объявляет — FText SettingsMenuLabel = LOCTEXT("JointConstraintDataVisualizationMenuLabel", "Joint Constraint Visualization Settings");
123 Объявляет — FText SettingsMenuTooltip = LOCTEXT("JointConstraintDataVisualizationMenuToolTip", "Options to change how the recorded joint constraint data is debug drawn");
125 Вызывает CreateGenericVisualizerMenu<UChaosVDJointConstraintsVisualizationSettings, EChaosVDJointsDataVisualizationFlags>(Chaos::VisualDebugger::Menus::ShowMenuName, MenuSection, MenuSectionLabel, FlagsMenuLabel, FlagsMenuTooltip, FlagsMenuIcon, SettingsMenuLabel, SettingsMenuTooltip)
```

<a id="sym-120603"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 128 · function

```
void FChaosVDJointConstraintsDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 128–207

```
130 Объявляет — const UChaosVDSolverJointConstraintDataComponent* JointConstraintDataComponent = Cast<UChaosVDSolverJointConstraintDataComponent>(Component);
131 Если (!JointConstraintDataComponent)
133   Завершает вызов без значения
136 Объявляет — AChaosVDSolverInfoActor* SolverInfoActor = Cast<AChaosVDSolverInfoActor>(Component->GetOwner());
137 Если (!SolverInfoActor)
139   Завершает вызов без значения
142 Если (!SolverInfoActor->IsVisible())
144   Завершает вызов без значения
147 Объявляет — const TSharedPtr<FChaosVDScene> CVDScene = SolverInfoActor->GetScene().Pin();
148 Если (!CVDScene)
150   Завершает вызов без значения
153 Объявляет — const TSharedPtr<FChaosVDRecording> CVDRecording = CVDScene->GetLoadedRecording();
154 Если (!CVDRecording)
156   Завершает вызов без значения
159 Объявляет — FChaosVDJointVisualizationDataContext VisualizationContext;
160 Записывает в VisualizationContext.CVDScene значение CVDScene
161 Записывает в VisualizationContext.SpaceTransform значение SolverInfoActor->GetSimulationTransform()
162 Записывает в VisualizationContext.SolverInfoActor значение SolverInfoActor
164 Если (const UChaosVDJointConstraintsVisualizationSettings* EditorSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDJointConstraintsVisualizationSettings>())
166   Записывает в VisualizationContext.VisualizationFlags значение static_cast<uint32>(UChaosVDJointConstraintsVisualizationSettings::GetDataVisualizationFlags())
167   Записывает в VisualizationContext.bShowDebugText значение EditorSettings->bShowDebugText
168   Записывает в VisualizationContext.DebugDrawSettings значение EditorSettings
171 Если (!VisualizationContext.IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags::EnableDraw))
173   Завершает вызов без значения
176 Объявляет — TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = CVDScene->GetSolverDataSelectionObject().Pin();
177 Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> SelectionHandle;
178 Если (SelectionObject)
180   Записывает в SelectionHandle значение SelectionObject->GetCurrentSelectionHandle()
184 Объявляет — const bool bDrawOnlySelected = VisualizationContext.IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags::OnlyDrawSelected) && SelectionHandle && SelectionHandle->IsSelected();
185 Если (bDrawOnlySelected)
187   Если (FChaosVDJointConstraint* JointConstraintData = SelectionHandle->GetData<FChaosVDJointConstraint>())
189     Записывает в VisualizationContext.DataSelectionHandle значение SelectionHandle
190     Вызывает DrawJointConstraint(Component, *JointConstraintData, VisualizationContext, View, PDI)
193 Иначе
195   Перебор — for (const TSharedPtr<FChaosVDConstraintDataWrapperBase>& Constraint : JointConstraintDataComponent->GetAllConstraints())
197     Операция — static_assert(std::is_base_of_v<FChaosVDConstraintDataWrapperBase, FChaosVDJointConstraint>, "Only FChaosVDJointConstraint is supported");
199     Если (FChaosVDJointConstraint* JointConstraint = static_cast<FChaosVDJointConstraint*>(Constraint.Get()))
201       Записывает в VisualizationContext.DataSelectionHandle значение SelectionObject->MakeSelectionHandle(StaticCastSharedPtr<FChaosVDJointConstraint>(Constraint))
203       Вызывает DrawJointConstraint(Component, *JointConstraint, VisualizationContext, View, PDI)
```

<a id="sym-120604"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 209 · function

```
bool FChaosVDJointConstraintsDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

AST · строки 209–212

```
211 Возвращает VisProxy.DataSelectionHandle && VisProxy.DataSelectionHandle->IsA<FChaosVDJointConstraint>()
```

<a id="sym-120605"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::DebugDrawAllAxis

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 214 · function

```
void FChaosVDJointConstraintsDataComponentVisualizer::DebugDrawAllAxis(const FChaosVDJointConstraint & InJointConstraintData,FChaosVDJointVisualizationDataContext & VisualizationContext,FPrimitiveDrawInterface * PDI,const float LineThickness,const FVector & InPosition,const Chaos::FMatrix33 & InRotationMatrix,TConstArrayView<FLinearColor> AxisColors,bool bIsSelected)
```

AST · строки 214–220

```
216 Цикл — for(int32 AxisIndex = 0; AxisIndex < 3 ; AxisIndex++)
218   Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, InPosition, InPosition + VisualizationContext.DebugDrawSettings->GeneralScale * VisualizationContext.DebugDrawSettings->ConstraintAxisLength * VisualizationContext.SpaceTransform.TransformVector(InRotationMatrix.GetAxis(AxisIndex)), FText::GetEmpty(), Chaos::VisualDebugger::Utils::GenerateSelectionAwareDebugColor(AxisColors[AxisIndex], bIsSelected), VisualizationContext.DebugDrawSettings->DepthPriority, LineThickness * 0.2f)
```

<a id="sym-120606"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::DrawJointConstraint

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.cpp, строка 222 · function

```
void FChaosVDJointConstraintsDataComponentVisualizer::DrawJointConstraint(const UActorComponent * Component,const FChaosVDJointConstraint & InJointConstraintData,FChaosVDJointVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 222–400

```
224 Объявляет — using namespace Chaos::VisualDebugger::Utils;
226 Если (!VisualizationContext.IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags::DrawDisabled))
228   Если (InJointConstraintData.PhysicsThreadJointState.bDisabled)
230     Завершает вызов без значения
234 Если (!Component)
236   Завершает вызов без значения
239 Если (!VisualizationContext.DebugDrawSettings)
241   Завершает вызов без значения
244 Если (!PDI)
246   Завершает вызов без значения
249 Если (!View)
251   Завершает вызов без значения
254 Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData0 = nullptr;
255 Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData1 = nullptr;
257 Если (TSharedPtr<FChaosVDSceneParticle> Particle0 = VisualizationContext.SolverInfoActor->GetParticleInstance(InJointConstraintData.ParticleParIndexes[0]))
259   Записывает в ParticleData0 значение Particle0->GetParticleData()
262 Если (TSharedPtr<FChaosVDSceneParticle> Particle1 = VisualizationContext.SolverInfoActor->GetParticleInstance(InJointConstraintData.ParticleParIndexes[1]))
264   Записывает в ParticleData1 значение Particle1->GetParticleData()
267 Если (!ParticleData0 || !ParticleData1)
269   Завершает вызов без значения
272 Если (!VisualizationContext.IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags::DrawKinematic))
274   Если (!IsParticleSleepingOrDynamic(*ParticleData0) || !IsParticleSleepingOrDynamic(*ParticleData1))
276     Завершает вызов без значения
280 Если (!ParticleData0->ParticleMassProps.HasValidData() || !ParticleData1->ParticleMassProps.HasValidData())
284   Завершает вызов без значения
288 Объявляет — FVector DiameterSphereViewVector = ParticleData1->ParticlePositionRotation.MX - ParticleData0->ParticlePositionRotation.MX;
289 Объявляет — float ViewRadius = static_cast<float>(DiameterSphereViewVector.Size() * 0.5f);
290 Объявляет — FVector MiddleViewPoint = ParticleData0->ParticlePositionRotation.MX + DiameterSphereViewVector.GetSafeNormal() * ViewRadius;
292 Объявляет — bool bCurrentViewContainsBothLocations = View->ViewFrustum.IntersectSphere(MiddleViewPoint, ViewRadius);
293 Если (!bCurrentViewContainsBothLocations)
295   Завершает вызов без значения
298 Объявляет — bool bIsSelected = VisualizationContext.DataSelectionHandle && VisualizationContext.DataSelectionHandle->IsSelected();
300 Вызывает PDI->SetHitProxy(new HChaosVDComponentVisProxy(Component, VisualizationContext.DataSelectionHandle))
302 Объявляет — const float LineThickness = bIsSelected ? VisualizationContext.DebugDrawSettings->BaseLineThickness * 1.5f : VisualizationContext.DebugDrawSettings->BaseLineThickness;
304 Объявляет — FVector Pa = ParticleData1->ParticlePositionRotation.MX;
305 Объявляет — FVector Pb = ParticleData0->ParticlePositionRotation.MX;
306 Объявляет — FVector Ca = GetCoMWorldPosition(*ParticleData1);
307 Объявляет — FVector Cb = GetCoMWorldPosition(*ParticleData0);
308 Объявляет — FVector Xa, Xb;
309 Объявляет — Chaos::FMatrix33 Ra, Rb;
310 Вызывает CalculateConstraintSpace(*ParticleData0, *ParticleData1, InJointConstraintData, Xa, Ra, Xb, Rb)
312 Записывает в Pa значение VisualizationContext.SpaceTransform.TransformPosition(Pa)
313 Записывает в Pb значение VisualizationContext.SpaceTransform.TransformPosition(Pb)
314 Записывает в Ca значение VisualizationContext.SpaceTransform.TransformPosition(Ca)
315 Записывает в Cb значение VisualizationContext.SpaceTransform.TransformPosition(Cb)
316 Записывает в Xa значение VisualizationContext.SpaceTransform.TransformPosition(Xa)
317 Записывает в Xb значение VisualizationContext.SpaceTransform.TransformPosition(Xb)
319 Объявляет — const FLinearColor Red = FLinearColor::Red;
320 Объявляет — const FLinearColor Green = FLinearColor::Green;
321 Объявляет — const FLinearColor Blue = FLinearColor::Blue;
322 Объявляет — const FLinearColor Cyan = FLinearColor::FromSRGBColor(FColor::Cyan);
323 Объявляет — const FLinearColor Magenta = FLinearColor::FromSRGBColor(FColor::Magenta);
324 Объявляет — const FLinearColor Yellow = FLinearColor::Yellow;
325 Объявляет — const FLinearColor White = FLinearColor::White;
326 Объявляет — const FLinearColor Black = FLinearColor::Black;
328 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags::ActorConnector))
330   Объявляет — const float ConnectorThickness = 1.5f * LineThickness;
331   Объявляет — const double CoMSize = VisualizationContext.DebugDrawSettings->CenterOfMassSize;
333   Объявляет — FVector Sa = Pa;
334   Объявляет — const double Lena = (Xa - Pa).Size();
335   Если (Lena > UE_KINDA_SMALL_NUMBER)
337     Записывает в Sa значение FMath::Lerp(Pa, Xa, FMath::Clamp<double>(CoMSize / Lena, 0., 1.))
339   Объявляет — FVector Sb = Pb;
340   Объявляет — const double Lenb = (Xb - Pb).Size();
341   Если (Lenb > UE_KINDA_SMALL_NUMBER)
343     Записывает в Sb значение FMath::Lerp(Pb, Xb, FMath::Clamp<double>(CoMSize / Lena, 0., 1.))
346   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Pa, Sa, GenerateSelectionAwareDebugColor(White, bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, ConnectorThickness)
347   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Pb, Sb, GenerateSelectionAwareDebugColor(White,bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, ConnectorThickness)
348   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Sa, Xa, GenerateSelectionAwareDebugColor(Red, bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, ConnectorThickness)
349   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Sb, Xb, GenerateSelectionAwareDebugColor(Cyan, bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, ConnectorThickness)
352 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags::CenterOfMassConnector))
354   Объявляет — const float ConnectorThickness = 1.5f * LineThickness;
355   Объявляет — const double CoMSize = VisualizationContext.DebugDrawSettings->CenterOfMassSize;
357   Объявляет — FVector Sa = Ca;
358   Объявляет — const double Lena = (Xa - Ca).Size();
359   Если (Lena > UE_KINDA_SMALL_NUMBER)
361     Записывает в Sa значение FMath::Lerp(Ca, Xa, FMath::Clamp<double>(CoMSize / Lena, 0., 1.))
363   Объявляет — FVector Sb = Cb;
364   Объявляет — const double Lenb = (Xb - Cb).Size();
365   Если (Lenb > UE_KINDA_SMALL_NUMBER)
367     Записывает в Sb значение FMath::Lerp(Cb, Xb, FMath::Clamp<double>(CoMSize / Lena, 0., 1.))
370   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Ca, Sa, GenerateSelectionAwareDebugColor(Black, bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, ConnectorThickness)
371   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Cb, Sb, GenerateSelectionAwareDebugColor(Black, bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, ConnectorThickness)
372   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Sa, Xa, GenerateSelectionAwareDebugColor(Red, bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, ConnectorThickness)
373   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Sb, Xb, GenerateSelectionAwareDebugColor(Cyan, bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, ConnectorThickness)
376 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags::Stretch))
378   Объявляет — const float StretchThickness = 3.0f * LineThickness;
379   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Xa, Xb, GenerateSelectionAwareDebugColor(Magenta, bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, StretchThickness)
382 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags::Axes))
384   Объявляет — const FLinearColor AxisAColors[3] = {Red, Green, Blue};
385   Объявляет — const FLinearColor AxisBColors[3] = {Cyan, Magenta, Yellow};
386   Вызывает DebugDrawAllAxis(InJointConstraintData, VisualizationContext, PDI, LineThickness, Xa, Ra, AxisAColors, bIsSelected)
387   Вызывает DebugDrawAllAxis(InJointConstraintData, VisualizationContext, PDI, LineThickness, Xb, Rb, AxisBColors, bIsSelected)
391 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags::PushOut))
393   Объявляет — FLinearColor PushOutImpulseColor = FColor(0, 250, 250);
394   Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, Xa, Xa + VisualizationContext.DebugDrawSettings->LinearImpulseScale * VisualizationContext.SpaceTransform.TransformVectorNoScale(InJointConstraintData.PhysicsThreadJointState.LinearImpulse), GenerateSelectionAwareDebugColor(PushOutImpulseColor, bIsSelected), FText::GetEmpty(), VisualizationContext.DebugDrawSettings->DepthPriority, LineThickness)
399 Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-120607"></a>

## FChaosVDJointVisualizationDataContext::IsVisualizationFlagEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.h, строка 28 · function

```
bool FChaosVDJointVisualizationDataContext::IsVisualizationFlagEnabled(EChaosVDJointsDataVisualizationFlags Flag) const
```

AST · строки 28–32

```
30 Объявляет — const EChaosVDJointsDataVisualizationFlags FlagsAsParticleFlags = static_cast<EChaosVDJointsDataVisualizationFlags>(VisualizationFlags);
31 Возвращает EnumHasAnyFlags(FlagsAsParticleFlags, Flag)
```

<a id="sym-120608"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::FChaosVDJointConstraintsDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.h, строка 41 · prototype

```
FChaosVDJointConstraintsDataComponentVisualizer::FChaosVDJointConstraintsDataComponentVisualizer()
```

[Разбор связанной реализации](symbols-0121.md#sym-120601)

<a id="sym-120609"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.h, строка 43 · prototype

```
void FChaosVDJointConstraintsDataComponentVisualizer::RegisterVisualizerMenus()
```

[Разбор связанной реализации](symbols-0121.md#sym-120602)

<a id="sym-120610"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.h, строка 45 · prototype

```
void FChaosVDJointConstraintsDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120603)

<a id="sym-120611"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.h, строка 47 · prototype

```
bool FChaosVDJointConstraintsDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

[Разбор связанной реализации](symbols-0121.md#sym-120604)

<a id="sym-120612"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::DebugDrawAllAxis

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.h, строка 51 · prototype

```
void FChaosVDJointConstraintsDataComponentVisualizer::DebugDrawAllAxis(const FChaosVDJointConstraint & InJointConstraintData,FChaosVDJointVisualizationDataContext & VisualizationContext,FPrimitiveDrawInterface * PDI,const float LineThickness,const FVector & InPosition,const Chaos::FMatrix33 & InRotationMatrix,TConstArrayView<FLinearColor> AxisColors,bool bIsSelected)
```

[Разбор связанной реализации](symbols-0121.md#sym-120605)

<a id="sym-120613"></a>

## FChaosVDJointConstraintsDataComponentVisualizer::DrawJointConstraint

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDJointConstraintsDataComponentVisualizer.h, строка 52 · prototype

```
void FChaosVDJointConstraintsDataComponentVisualizer::DrawJointConstraint(const UActorComponent * Component,const FChaosVDJointConstraint & InJointConstraintData,FChaosVDJointVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120606)

<a id="sym-120614"></a>

## FChaosVDScopedParticleHitProxy::FChaosVDScopedParticleHitProxy

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 30 · function

```
FChaosVDScopedParticleHitProxy::FChaosVDScopedParticleHitProxy(FPrimitiveDrawInterface * PDI,HHitProxy * HitProxy)
```

AST · строки 30–37

```
32 Записывает в PDIPtr значение PDI
33 Если (PDIPtr)
35   Вызывает PDIPtr->SetHitProxy(HitProxy)
```

<a id="sym-120615"></a>

## FChaosVDScopedParticleHitProxy::~FChaosVDScopedParticleHitProxy

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 39 · function

```
FChaosVDScopedParticleHitProxy::~FChaosVDScopedParticleHitProxy()
```

AST · строки 39–45

```
41 Если (PDIPtr)
43   Вызывает PDIPtr->SetHitProxy(nullptr)
```

<a id="sym-120616"></a>

## FChaosVDParticleDataVisualizationContext::IsVisualizationFlagEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 50 · function

```
bool FChaosVDParticleDataVisualizationContext::IsVisualizationFlagEnabled(EChaosVDParticleDataVisualizationFlags Flag) const
```

AST · строки 50–54

```
52 Объявляет — const EChaosVDParticleDataVisualizationFlags FlagsAsParticleFlags = static_cast<EChaosVDParticleDataVisualizationFlags>(VisualizationFlags);
53 Возвращает EnumHasAnyFlags(FlagsAsParticleFlags, Flag)
```

<a id="sym-120617"></a>

## FChaosVDParticleDataComponentVisualizer::FChaosVDParticleDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 56 · function

```
FChaosVDParticleDataComponentVisualizer::FChaosVDParticleDataComponentVisualizer()
```

AST · строки 56–61

```
58 Вызывает FChaosVDParticleDataComponentVisualizer::RegisterVisualizerMenus()
60 Записывает в InspectorTabID значение FChaosVDTabID::DetailsPanel
```

<a id="sym-120618"></a>

## FChaosVDParticleDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 63 · function

```
void FChaosVDParticleDataComponentVisualizer::RegisterVisualizerMenus()
```

AST · строки 63–115

```
65 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
67 Если (!ensure(ToolMenus))
69   Завершает вызов без значения
72 Если (UToolMenu* Menu = ToolMenus->ExtendMenu(Chaos::VisualDebugger::Menus::ShowMenuName))
74   Объявляет — FToolMenuSection& Section = Menu->AddSection("ParticleVisualization.Show", LOCTEXT("ParticleVisualizationShowMenuLabel", "Particle Visualization"));
76   Объявляет — FNewToolMenuDelegate GeometryVisualizationFlagsMenuBuilder = FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { if (Menu) { TSharedRef<SWidget> VisualizationFlagsWidget = SNew(SChaosVDEnumFlagsMenu<EChaosVDGeometryVisibilityFlags>) .CurrentValue_Static(&UChaosVDParticleVisualizationSettings::GetGeometryVisualizationFlags) .OnEnumSelectionChanged_Lambda(&UChaosVDParticleVisualizationSettings::SetGeometryVisualizationFlags); Menu->AddMenuEntry(NAME_None, FToolMenuEntry::InitWidget("GeometryVisualizationFlags",VisualizationFlagsWidget,FText::GetEmpty())); } });
88   Объявляет — using namespace Chaos::VisualDebugger::Utils;
90   Объявляет — FNewToolMenuDelegate ParticleDataVisualizationFlagsMenuBuilder = FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { if (Menu) { TSharedRef<SWidget> VisualizationFlagsWidget = SNew(SChaosVDEnumFlagsMenu<EChaosVDParticleDataVisualizationFlags>) .CurrentValue_Static(&UChaosVDParticleVisualizationDebugDrawSettings::GetDataDebugDrawVisualizationFlags) .OnEnumSelectionChanged_Static(&UChaosVDParticleVisualizationDebugDrawSettings::SetDataDebugDrawVisualizationFlags) .IsFlagEnabled_Static(&ShouldSettingsObjectVisFlagBeEnabledInUI<UChaosVDParticleVisualizationDebugDrawSettings,EChaosVDParticleDataVisualizationFlags>); Menu->AddMenuEntry(NAME_None, FToolMenuEntry::InitWidget("ParticleDebugDrawDataVisualizationFlags", VisualizationFlagsWidget,FText::GetEmpty())); } });
103   Объявляет — FNewToolMenuDelegate GeometryVisualizationSettingsMenuBuilder = FNewToolMenuDelegate::CreateStatic(&CreateMenuEntryForSettingsObject<UChaosVDParticleVisualizationSettings>, EChaosVDSaveSettingsOptions::ShowResetButton);
104   Объявляет — FNewToolMenuDelegate ParticleDataVisualizationSettingsMenuBuilder = FNewToolMenuDelegate::CreateStatic(&CreateMenuEntryForSettingsObject<UChaosVDParticleVisualizationDebugDrawSettings>, EChaosVDSaveSettingsOptions::ShowResetButton);
105   Объявляет — FNewToolMenuDelegate ParticleColorizationMenuBuilder = FNewToolMenuDelegate::CreateStatic(&CreateMenuEntryForSettingsObject<UChaosVDParticleVisualizationColorSettings>, EChaosVDSaveSettingsOptions::ShowResetButton);
107   Объявляет — constexpr bool bOpenSubMenuOnClick = false;
109   Вызывает Section.AddSubMenu(TEXT("GeometryVisualizationFlags"), LOCTEXT("GeometryVisualizationFlagsMenuLabel", "Geometry Flags"), LOCTEXT("GeometryVisualizationFlagsMenuToolTip", "Set of flags to enable/disable visibility of specific types of geometry/particles"), GeometryVisualizationFlagsMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("ShowFlagsMenu.StaticMeshes")))
110   Вызывает Section.AddSubMenu(TEXT("GeometryVisualizationSettings"), LOCTEXT("GeometryVisualizationSettingsMenuLabel", "Geometry Visualization Settings"), LOCTEXT("GeometryVisualizationSettingsMenuToolTip", "Options to control how particle data is debug geometry is visualized"), GeometryVisualizationSettingsMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")))
111   Вызывает Section.AddSubMenu(TEXT("ParticleDataVisualizationFlags"), LOCTEXT("ParticleDataVisualizationFlagsMenuLabel", "Particle Data Flags"), LOCTEXT("ParticleDataVisualizationFlagsMenuToolTip", "Set of flags to enable/disable visualization of specific particle data as debug draw"), ParticleDataVisualizationFlagsMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("StaticMeshEditor.SetDrawAdditionalData")))
112   Вызывает Section.AddSubMenu(TEXT("ParticleDataVisualizationSettings"), LOCTEXT("ParticleDataVisualizationSettingsMenuLabel", "Particle Data Visualization Settings"), LOCTEXT("ParticleDataVisualizationSettingsMenuToolTip", "Options to control how particle data is debug drawn"), ParticleDataVisualizationSettingsMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbar.Settings")))
113   Вызывает Section.AddSubMenu(TEXT("ParticleColorizationFlags"), LOCTEXT("ParticleColorizationOptionsMenuLabel", "Particle Colorization"), LOCTEXT("Particle ColorizationMenuToolTip", "Changes what colors are used to draw the particles and its data"), ParticleColorizationMenuBuilder, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("ColorPicker.ColorThemes")))
```

<a id="sym-120619"></a>

## FChaosVDParticleDataComponentVisualizer::RegisterVisualizerMenus::__anoncdd0f3a60102

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 77 · function

```
FChaosVDParticleDataComponentVisualizer::RegisterVisualizerMenus::__anoncdd0f3a60102(UToolMenu* Menu)
```

Лямбда AST · строки 77–86

```
76 Захват лямбды — []
78 Если (Menu)
80   Объявляет — TSharedRef<SWidget> VisualizationFlagsWidget = SNew(SChaosVDEnumFlagsMenu<EChaosVDGeometryVisibilityFlags>) .CurrentValue_Static(&UChaosVDParticleVisualizationSettings::GetGeometryVisualizationFlags) .OnEnumSelectionChanged_Lambda(&UChaosVDParticleVisualizationSettings::SetGeometryVisualizationFlags);
84   Вызывает Menu->AddMenuEntry(NAME_None, FToolMenuEntry::InitWidget("GeometryVisualizationFlags",VisualizationFlagsWidget,FText::GetEmpty()))
```

<a id="sym-120620"></a>

## FChaosVDParticleDataComponentVisualizer::RegisterVisualizerMenus::__anoncdd0f3a60202

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 91 · function

```
FChaosVDParticleDataComponentVisualizer::RegisterVisualizerMenus::__anoncdd0f3a60202(UToolMenu* Menu)
```

Лямбда AST · строки 91–101

```
90 Захват лямбды — []
92 Если (Menu)
94   Объявляет — TSharedRef<SWidget> VisualizationFlagsWidget = SNew(SChaosVDEnumFlagsMenu<EChaosVDParticleDataVisualizationFlags>) .CurrentValue_Static(&UChaosVDParticleVisualizationDebugDrawSettings::GetDataDebugDrawVisualizationFlags) .OnEnumSelectionChanged_Static(&UChaosVDParticleVisualizationDebugDrawSettings::SetDataDebugDrawVisualizationFlags) .IsFlagEnabled_Static(&ShouldSettingsObjectVisFlagBeEnabledInUI<UChaosVDParticleVisualizationDebugDrawSettings,EChaosVDParticleDataVisualizationFlags>);
99   Вызывает Menu->AddMenuEntry(NAME_None, FToolMenuEntry::InitWidget("ParticleDebugDrawDataVisualizationFlags", VisualizationFlagsWidget,FText::GetEmpty()))
```

<a id="sym-120621"></a>

## FChaosVDParticleDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 117 · function

```
void FChaosVDParticleDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 117–190

```
119 Объявляет — const UChaosVDParticleVisualizationDebugDrawSettings* VisualizationSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDParticleVisualizationDebugDrawSettings>();
120 Если (!VisualizationSettings)
122   Завершает вызов без значения
125 Если (VisualizationSettings->GetDataDebugDrawVisualizationFlags() == EChaosVDParticleDataVisualizationFlags::None)
128   Завершает вызов без значения
131 Объявляет — const UChaosVDParticleDataComponent* ParticleDataComponent = Cast<UChaosVDParticleDataComponent>(Component);
132 Если (!ParticleDataComponent)
134   Завершает вызов без значения
137 Объявляет — AChaosVDSolverInfoActor* SolverDataActor = Cast<AChaosVDSolverInfoActor>(Component->GetOwner());
138 Если (!SolverDataActor)
140   Завершает вызов без значения
143 Если (!SolverDataActor->IsVisible())
145   Завершает вызов без значения
148 Объявляет — const TSharedPtr<FChaosVDScene> CVDScene = SolverDataActor->GetScene().Pin();
149 Если (!CVDScene)
151   Завершает вызов без значения
154 Объявляет — FChaosVDParticleDataVisualizationContext VisualizationContext;
155 Записывает в VisualizationContext.VisualizationFlags значение static_cast<uint32>(VisualizationSettings->GetDataDebugDrawVisualizationFlags())
156 Записывает в VisualizationContext.SpaceTransform значение SolverDataActor->GetSimulationTransform()
157 Записывает в VisualizationContext.CVDScene значение CVDScene
158 Записывает в VisualizationContext.GeometryGenerator значение CVDScene->GetGeometryGenerator()
159 Записывает в VisualizationContext.bShowDebugText значение VisualizationSettings->bShowDebugText
160 Записывает в VisualizationContext.DebugDrawSettings значение VisualizationSettings
161 Записывает в VisualizationContext.SolverDataSelectionObject значение CVDScene->GetSolverDataSelectionObject().Pin()
163 Если (!VisualizationContext.IsVisualizationFlagEnabled(EChaosVDParticleDataVisualizationFlags::EnableDraw))
165   Завершает вызов без значения
168 Объявляет — FChaosVDSceneParticle* SelectedParticle = ParticleDataComponent->GetSelectedParticle();
170 Если (VisualizationContext.IsVisualizationFlagEnabled(EChaosVDParticleDataVisualizationFlags::DrawDataOnlyForSelectedParticle))
172   Если (SelectedParticle)
174     Записывает в VisualizationContext.bIsSelectedData значение true
175     Вызывает DrawVisualizationForParticleData(Component, PDI, View, VisualizationContext, *SelectedParticle)
178 Иначе
180   Вызывает ParticleDataComponent->VisitAllParticleInstances([this, PDI, View, &VisualizationContext, Component, SelectedParticle](const TSharedRef<FChaosVDSceneParticle>& InParticleDataViewer) { FChaosVDSceneParticle& ParticleInstanceRef = InParticleDataViewer.Get(); VisualizationContext.bIsSelectedData = SelectedParticle && (SelectedParticle == &ParticleInstanceRef); DrawVisualizationForParticleData(Component, PDI, View, VisualizationContext, ParticleInstanceRef); // If we reach the debug draw limit for this frame, there is no need to continue processing particles return FChaosVDDebugDrawUtils::CanDebugDraw(); })
```

<a id="sym-120622"></a>

## FChaosVDParticleDataComponentVisualizer::DrawVisualization::__anoncdd0f3a60302

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 181 · function

```
FChaosVDParticleDataComponentVisualizer::DrawVisualization::__anoncdd0f3a60302(const TSharedRef<FChaosVDSceneParticle>& InParticleDataViewer)
```

Лямбда AST · строки 181–188

```
180 Захват лямбды — [this, PDI, View, &VisualizationContext, Component, SelectedParticle]
182 Объявляет — FChaosVDSceneParticle& ParticleInstanceRef = InParticleDataViewer.Get();
183 Записывает в VisualizationContext.bIsSelectedData значение SelectedParticle && (SelectedParticle == &ParticleInstanceRef)
184 Вызывает DrawVisualizationForParticleData(Component, PDI, View, VisualizationContext, ParticleInstanceRef)
187 Возвращает FChaosVDDebugDrawUtils::CanDebugDraw()
```

<a id="sym-120623"></a>

## FChaosVDParticleDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 192 · function

```
bool FChaosVDParticleDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

AST · строки 192–195

```
194 Возвращает VisProxy.DataSelectionHandle && VisProxy.DataSelectionHandle->IsA<FChaosVDParticleDataWrapper>()
```

<a id="sym-120624"></a>

## FChaosVDParticleDataComponentVisualizer::SelectVisualizedData

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 197 · function

```
bool FChaosVDParticleDataComponentVisualizer::SelectVisualizedData(const HChaosVDComponentVisProxy & VisProxy,const TSharedRef<FChaosVDScene> & InCVDScene,const TSharedRef<SChaosVDMainTab> & InMainTabToolkitHost)
```

AST · строки 197–223

```
199 Объявляет — bool bHandled = false;
200 Объявляет — const UChaosVDParticleDataComponent* ParticleDataComponent = Cast<UChaosVDParticleDataComponent>(VisProxy.Component.Get());
201 Если (!ParticleDataComponent)
203   Возвращает bHandled
206 Объявляет — AChaosVDSolverInfoActor* SolverDataActor = Cast<AChaosVDSolverInfoActor>(ParticleDataComponent->GetOwner());
207 Если (!SolverDataActor)
209   Возвращает bHandled
212 Если (TSharedPtr<const FChaosVDParticleDataWrapper> ParticleDataViewer = VisProxy.DataSelectionHandle ? VisProxy.DataSelectionHandle->GetDataAsShared<const FChaosVDParticleDataWrapper>() : nullptr)
214   Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
215   Если (TSharedPtr<FChaosVDSceneParticle> ParticleInstance = SolverDataActor->GetParticleInstance(ParticleDataViewer->ParticleIndex))
217     Вызывает InCVDScene->SetSelected(AcquireTypedElementHandleForStruct(ParticleInstance.Get(), true))
218     Записывает в bHandled значение true
222 Возвращает bHandled
```

<a id="sym-120625"></a>

## FChaosVDParticleDataComponentVisualizer::DrawParticleVector

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 225 · function

```
void FChaosVDParticleDataComponentVisualizer::DrawParticleVector(FPrimitiveDrawInterface * PDI,const FVector & StartLocation,const FVector & InVector,EChaosVDParticleDataVisualizationFlags VectorID,const FChaosVDParticleDataVisualizationContext & InVisualizationContext,float LineThickness)
```

AST · строки 225–239

```
227 Если (!InVisualizationContext.IsVisualizationFlagEnabled(VectorID))
229   Завершает вызов без значения
232 Если (!ensure(InVisualizationContext.DebugDrawSettings))
234   Завершает вызов без значения
237 Объявляет — const FString DebugText = InVisualizationContext.bShowDebugText ? Chaos::VisualDebugger::Utils::GenerateDebugTextForVector(InVector, UEnum::GetDisplayValueAsText(VectorID).ToString(), Chaos::VisualDebugger::ParticleDataUnitsStrings::GetUnitByID(VectorID)) : TEXT("");
238 Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, StartLocation, StartLocation + InVisualizationContext.DebugDrawSettings->GetScaleFortDataID(VectorID) * InVector, FText::AsCultureInvariant(DebugText), InVisualizationContext.DebugDrawSettings->ColorSettings.GetColorForDataID(VectorID, InVisualizationContext.bIsSelectedData), InVisualizationContext.DebugDrawSettings->DepthPriority, LineThickness)
```

<a id="sym-120626"></a>

## FChaosVDParticleDataComponentVisualizer::DrawVisualizationForParticleData

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 241 · function

```
void FChaosVDParticleDataComponentVisualizer::DrawVisualizationForParticleData(const UActorComponent * Component,FPrimitiveDrawInterface * PDI,const FSceneView * View,const FChaosVDParticleDataVisualizationContext & InVisualizationContext,const FChaosVDSceneParticle & InParticleInstance)
```

AST · строки 241–400

```
243 Объявляет — using namespace Chaos::VisualDebugger::ParticleDataUnitsStrings;
245 Если (!View)
247   Завершает вызов без значения
250 Если (!ensure(InVisualizationContext.DebugDrawSettings))
252   Завершает вызов без значения
255 Если (!ensure(InVisualizationContext.SolverDataSelectionObject))
257   Завершает вызов без значения
260 Если (!InParticleInstance.IsVisible())
262   Завершает вызов без значения
265 Объявляет — FBox ParticleBounds = InParticleInstance.GetBoundingBox();
267 Если (!View->ViewFrustum.IntersectBox(ParticleBounds.GetCenter(), ParticleBounds.GetExtent()))
270   Завершает вызов без значения
273 Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = InParticleInstance.GetParticleData();
275 Если (!ParticleData)
277   Завершает вызов без значения
280 Объявляет — const FVector& OwnerLocation = InVisualizationContext.SpaceTransform.TransformPosition(ParticleData->ParticlePositionRotation.MX);
282 Объявляет — const FQuat& OwnerRotation = InVisualizationContext.SpaceTransform.TransformRotation(ParticleData->ParticlePositionRotation.MR);
283 Объявляет — const FVector OwnerCoMLocation = InVisualizationContext.SpaceTransform.TransformPosition(ParticleData->ParticlePositionRotation.MX + (ParticleData->ParticlePositionRotation.MR * ParticleData->ParticleMassProps.MCenterOfMass));
285 Объявляет — FChaosVDScopedParticleHitProxy ScopedHitProxy(PDI, new HChaosVDComponentVisProxy(Component, InVisualizationContext.SolverDataSelectionObject->MakeSelectionHandle(ConstCastSharedPtr<FChaosVDParticleDataWrapper>(ParticleData))));
287 Объявляет — constexpr float DefaultLineThickness = 1.5f;
288 Объявляет — constexpr float SelectedLineThickness = 3.5f;
289 Объявляет — const float LineThickness = InVisualizationContext.bIsSelectedData ? SelectedLineThickness : DefaultLineThickness;
291 Если (InVisualizationContext.IsVisualizationFlagEnabled(EChaosVDParticleDataVisualizationFlags::Bounds))
293   Объявляет — FTransform Location;
294   Вызывает Location.SetLocation(ParticleBounds.GetCenter())
295   Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, ParticleBounds.GetExtent(), FColor::Red, Location, FText::GetEmpty(), InVisualizationContext.DebugDrawSettings->DepthPriority, LineThickness)
298 Если (InVisualizationContext.IsVisualizationFlagEnabled(EChaosVDParticleDataVisualizationFlags::InflatedBounds))
300   Объявляет — FBox ParticleInflatedBounds = InParticleInstance.GetInflatedBoundingBox();
301   Объявляет — bool bShowInflatedBounds = (ParticleInflatedBounds != ParticleBounds) || !InVisualizationContext.IsVisualizationFlagEnabled(EChaosVDParticleDataVisualizationFlags::Bounds);
302   Если (bShowInflatedBounds)
304     Объявляет — FTransform Location;
305     Вызывает Location.SetLocation(ParticleInflatedBounds.GetCenter())
306     Объявляет — FColor InflatedBoundsColour = FColor(0xC7, 0x6E, 0x10);
307     Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, ParticleInflatedBounds.GetExtent(), InflatedBoundsColour, Location, FText::GetEmpty(), InVisualizationContext.DebugDrawSettings->DepthPriority, LineThickness)
311 Если (ParticleData->ParticleVelocities.HasValidData())
313   Вызывает DrawParticleVector(PDI, OwnerCoMLocation, ParticleData->ParticleVelocities.MV,EChaosVDParticleDataVisualizationFlags::Velocity, InVisualizationContext, LineThickness)
314   Вызывает DrawParticleVector(PDI, OwnerCoMLocation, ParticleData->ParticleVelocities.MW,EChaosVDParticleDataVisualizationFlags::AngularVelocity, InVisualizationContext, LineThickness)
317 Если (ParticleData->ParticleDynamics.HasValidData())
319   Вызывает DrawParticleVector(PDI, OwnerCoMLocation, ParticleData->ParticleDynamics.MAcceleration,EChaosVDParticleDataVisualizationFlags::Acceleration, InVisualizationContext, LineThickness)
320   Вызывает DrawParticleVector(PDI, OwnerCoMLocation, ParticleData->ParticleDynamics.MAngularAcceleration,EChaosVDParticleDataVisualizationFlags::AngularAcceleration, InVisualizationContext, LineThickness)
321   Вызывает DrawParticleVector(PDI, OwnerCoMLocation, ParticleData->ParticleDynamics.MLinearImpulseVelocity,EChaosVDParticleDataVisualizationFlags::LinearImpulse, InVisualizationContext, LineThickness)
322   Вызывает DrawParticleVector(PDI, OwnerCoMLocation, ParticleData->ParticleDynamics.MAngularImpulseVelocity,EChaosVDParticleDataVisualizationFlags::AngularImpulse, InVisualizationContext, LineThickness)
325 Если (ParticleData->ParticleMassProps.HasValidData())
327   Если (InVisualizationContext.IsVisualizationFlagEnabled(EChaosVDParticleDataVisualizationFlags::CenterOfMass))
329     Если (const TSharedPtr<FChaosVDGeometryBuilder> GeometryGenerator = InVisualizationContext.GeometryGenerator.Pin())
331       Объявляет — FCollisionShape Sphere;
332       Вызывает Sphere.SetSphere(InVisualizationContext.DebugDrawSettings->CenterOfMassRadius)
333       Объявляет — const FPhysicsShapeAdapter SphereShapeAdapter(FQuat::Identity, Sphere);
335       Вызывает FChaosVDDebugDrawUtils::DrawImplicitObject(PDI, GeometryGenerator, &SphereShapeAdapter.GetGeometry(), FTransform(OwnerCoMLocation), InVisualizationContext.DebugDrawSettings->ColorSettings.GetColorForDataID(EChaosVDParticleDataVisualizationFlags::CenterOfMass, InVisualizationContext.bIsSelectedData), UEnum::GetDisplayValueAsText(EChaosVDParticleDataVisualizationFlags::CenterOfMass), InVisualizationContext.DebugDrawSettings->DepthPriority, LineThickness)
341 Если (ParticleData->ParticleCluster.HasValidData())
343   Если (InVisualizationContext.IsVisualizationFlagEnabled(EChaosVDParticleDataVisualizationFlags::ClusterConnectivityEdge))
345     Перебор — for (const FChaosVDConnectivityEdge& ConnectivityEdge : ParticleData->ParticleCluster.ConnectivityEdges)
347       Если (const TSharedPtr<FChaosVDScene> ScenePtr = InVisualizationContext.CVDScene.Pin())
349         Если (TSharedPtr<FChaosVDSceneParticle> SiblingParticle = ScenePtr->GetParticleInstance(InVisualizationContext.SolverID, ConnectivityEdge.SiblingParticleID))
351           Если (TSharedPtr<const FChaosVDParticleDataWrapper> SiblingParticleData = SiblingParticle->GetParticleData())
353             Объявляет — FColor DebugDrawColor = InVisualizationContext.DebugDrawSettings->ColorSettings.GetColorForDataID(EChaosVDParticleDataVisualizationFlags::ClusterConnectivityEdge, InVisualizationContext.bIsSelectedData);
354             Объявляет — FVector BoxExtents(2,2,2);
355             Объявляет — FTransform BoxTransform(OwnerRotation, OwnerLocation);
356             Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, BoxExtents, DebugDrawColor, BoxTransform, FText::GetEmpty(), InVisualizationContext.DebugDrawSettings->DepthPriority, LineThickness)
358             Объявляет — FVector SiblingParticleLocation = InVisualizationContext.SpaceTransform.TransformPosition(SiblingParticleData->ParticlePositionRotation.MX);
359             Вызывает FChaosVDDebugDrawUtils::DrawLine(PDI, OwnerLocation, SiblingParticleLocation, DebugDrawColor, FText::FormatOrdered(LOCTEXT("StrainDebugDraw","Strain {0}"), ConnectivityEdge.Strain), InVisualizationContext.DebugDrawSettings->DepthPriority, LineThickness)
368 Если (InVisualizationContext.DebugDrawSettings->bDrawTriMeshBVH)
370   Если (const TSharedPtr<FChaosVDInstancedMeshData> SelectedMeshInstance = InParticleInstance.GetSelectedMeshInstance().Pin())
372     Объявляет — const FChaosVDParticlePositionRotation& ParticlePositionRotation = InParticleInstance.GetParticleData()->ParticlePositionRotation;
373     Объявляет — FTransform Transform = FTransform::Identity;
374     Вызывает Transform.SetTranslation(ParticlePositionRotation.MX)
375     Вызывает Transform.SetRotation(ParticlePositionRotation.MR)
377     Объявляет — const TSharedRef<FChaosVDExtractedGeometryDataHandle>& GeometryHandle = SelectedMeshInstance->GetGeometryHandle();
378     Если (const Chaos::FImplicitObject* ImplicitObject = GeometryHandle->GetImplicitObject())
380       Если (const Chaos::TImplicitObjectScaled<Chaos::FTriangleMeshImplicitObject>* ScaledTriMesh = ImplicitObject->AsA<Chaos::TImplicitObjectScaled<Chaos::FTriangleMeshImplicitObject>>())
382         Объявляет — FChaosVDTrimeshBVHVisualizer TrimeshBVHVisualizer;
383         Объявляет — const FVector Scale = ScaledTriMesh->GetScale();
384         Вызывает Transform.SetScale3D(Scale)
385         Вызывает TrimeshBVHVisualizer.Draw(PDI, InVisualizationContext, Transform, *ScaledTriMesh->GetUnscaledObject())
387       Иначе
387         Если (const Chaos::TImplicitObjectInstanced<Chaos::FTriangleMeshImplicitObject>* InstancedTriMesh = ImplicitObject->AsA<Chaos::TImplicitObjectInstanced<Chaos::FTriangleMeshImplicitObject>>())
389           Объявляет — FChaosVDTrimeshBVHVisualizer TrimeshBVHVisualizer;
390           Вызывает TrimeshBVHVisualizer.Draw(PDI, InVisualizationContext, Transform, *InstancedTriMesh->GetInstancedObject())
392         Иначе
392           Если (const Chaos::FTriangleMeshImplicitObject* TriMesh = ImplicitObject->AsA<Chaos::FTriangleMeshImplicitObject>())
394             Объявляет — FChaosVDTrimeshBVHVisualizer TrimeshBVHVisualizer;
395             Вызывает TrimeshBVHVisualizer.Draw(PDI, InVisualizationContext, Transform, *TriMesh)
```

<a id="sym-120627"></a>

## FChaosVDTrimeshBVHVisualizer::Draw

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 402 · function

```
void FChaosVDTrimeshBVHVisualizer::Draw(FPrimitiveDrawInterface * PDI,const FChaosVDParticleDataVisualizationContext & InVisualizationContext,const FTransform & LocalToWorldTransform,const Chaos::FTriangleMeshImplicitObject & TriMesh) const
```

AST · строки 402–406

```
404 Объявляет — const int32 TargetLevel = InVisualizationContext.DebugDrawSettings->TriMeshBVHDrawLevel;
405 Вызывает DrawBVH(PDI, LocalToWorldTransform, TriMesh.GetBVH(), TargetLevel)
```

<a id="sym-120628"></a>

## FChaosVDTrimeshBVHVisualizer::DrawBVH

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 408 · function

```
void FChaosVDTrimeshBVHVisualizer::DrawBVH(FPrimitiveDrawInterface * PDI,const FTransform & LocalToWorldTransform,const Chaos::FTrimeshBVH & BVH,const int32 TargetLevel) const
```

AST · строки 408–423

```
410 Объявляет — const int32 RootIndex = 0;
412 Если (TargetLevel == 0)
414   Объявляет — Chaos::FAABB3 RootAabb = ToAabb(BVH.Nodes[RootIndex].Children.GetBounds(0));
415   Вызывает RootAabb.GrowToInclude(ToAabb(BVH.Nodes[RootIndex].Children.GetBounds(1)))
416   Вызывает DrawAabb(PDI, LocalToWorldTransform, RootAabb, 0)
418 Иначе
421   Вызывает DrawBVHLevel(PDI, LocalToWorldTransform, BVH, RootIndex, 1, TargetLevel)
```

<a id="sym-120629"></a>

## FChaosVDTrimeshBVHVisualizer::DrawBVHLevel

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 425 · function

```
void FChaosVDTrimeshBVHVisualizer::DrawBVHLevel(FPrimitiveDrawInterface * PDI,const FTransform & LocalToWorldTransform,const Chaos::FTrimeshBVH & BVH,const int32 NodeIndex,const int32 CurrentLevel,const int32 TargetLevel) const
```

AST · строки 425–446

```
427 Объявляет — const Chaos::FTrimeshBVH::FNode& Node = BVH.Nodes[NodeIndex];
429 Если (TargetLevel == -1 || TargetLevel == CurrentLevel)
431   Вызывает DrawAabb(PDI, LocalToWorldTransform, ToAabb(Node.Children.GetBounds(0)), CurrentLevel)
432   Вызывает DrawAabb(PDI, LocalToWorldTransform, ToAabb(Node.Children.GetBounds(1)), CurrentLevel)
434 Если (TargetLevel == -1 || CurrentLevel < TargetLevel)
436   Цикл — for (int32 ChildIndex = 0; ChildIndex < 2; ++ChildIndex)
438     Объявляет — const bool bIsLeaf = Node.Children.GetFaceCount(ChildIndex) != 0;
439     Если (!bIsLeaf)
441       Объявляет — const int32 ChildNodeIndex = Node.Children.GetChildOrFaceIndex(ChildIndex);
442       Вызывает DrawBVHLevel(PDI, LocalToWorldTransform, BVH, ChildNodeIndex, CurrentLevel + 1, TargetLevel)
```

<a id="sym-120630"></a>

## FChaosVDTrimeshBVHVisualizer::DrawAabb

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 448 · function

```
void FChaosVDTrimeshBVHVisualizer::DrawAabb(FPrimitiveDrawInterface * PDI,const FTransform & LocalToWorldTransform,const Chaos::FAABB3 & Aabb,const int32 ColorSeed) const
```

AST · строки 448–456

```
451 Объявляет — const FVector UnitHalfExtent(0.5f);
452 Объявляет — const FTransform LocalAabbTransform(FQuat::Identity, Aabb.GetCenter(), Aabb.Extents());
453 Объявляет — const FTransform WorldAabbTransform = LocalAabbTransform * LocalToWorldTransform;
454 Объявляет — const FColor Color = FColor::MakeRandomSeededColor(ColorSeed);
455 Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, UnitHalfExtent, Color, WorldAabbTransform, FText())
```

<a id="sym-120631"></a>

## FChaosVDTrimeshBVHVisualizer::ToAabb

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 458 · function

```
Chaos::FAABB3 FChaosVDTrimeshBVHVisualizer::ToAabb(const Chaos::FAABBVectorized & AabbVectorized) const
```

AST · строки 458–469

```
460 Объявляет — auto ToVector = [](VectorRegister4Float VectorRegister) { double Values[4]; VectorStore(VectorRegister, Values); return FVector(Values[0], Values[1], Values[2]); };
466 Объявляет — const FVector Min = ToVector(AabbVectorized.GetMin());
467 Объявляет — const FVector Max = ToVector(AabbVectorized.GetMax());
468 Возвращает Chaos::FAABB3(Min, Max)
```

<a id="sym-120632"></a>

## FChaosVDTrimeshBVHVisualizer::ToAabb::__anoncdd0f3a60402

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDParticleDataComponentVisualizer.cpp, строка 461 · function

```
FChaosVDTrimeshBVHVisualizer::ToAabb::__anoncdd0f3a60402(VectorRegister4Float VectorRegister)
```

Лямбда AST · строки 461–465

```
460 Захват лямбды — []
462 Объявляет — double Values[4];
463 Вызывает VectorStore(VectorRegister, Values)
464 Возвращает FVector(Values[0], Values[1], Values[2])
```

<a id="sym-120633"></a>

## FChaosVDSceneQueryDataComponentVisualizer::FChaosVDSceneQueryDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 29 · function

```
FChaosVDSceneQueryDataComponentVisualizer::FChaosVDSceneQueryDataComponentVisualizer()
```

AST · строки 29–34

```
31 Вызывает FChaosVDSceneQueryDataComponentVisualizer::RegisterVisualizerMenus()
33 Записывает в InspectorTabID значение FChaosVDTabID::SceneQueryDataDetails
```

<a id="sym-120634"></a>

## FChaosVDSceneQueryDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 36 · function

```
void FChaosVDSceneQueryDataComponentVisualizer::RegisterVisualizerMenus()
```

AST · строки 36–48

```
38 Объявляет — FName MenuSection("SceneQueryDataVisualization.Show");
39 Объявляет — FText MenuSectionLabel = LOCTEXT("SceneQueryDataShowMenuLabel", "Scene Query Data Visualization");
40 Объявляет — FText FlagsMenuLabel = LOCTEXT("SceneQueryDataFlagsMenuLabel", "Scene Query Data Flags");
41 Объявляет — FText FlagsMenuTooltip = LOCTEXT("SceneQueryDataFlagsMenuToolTip", "Set of flags to enable/disable visibility of specific types of scene query data");
42 Объявляет — FSlateIcon FlagsMenuIcon = FSlateIcon(FChaosVDStyle::Get().GetStyleSetName(), TEXT("SceneQueriesInspectorIcon"));
44 Объявляет — FText SettingsMenuLabel = LOCTEXT("SceneQuerySettingsMenuLabel", "Scene Query Visualization Settings");
45 Объявляет — FText SettingsMenuTooltip = LOCTEXT("SceneQuerySettingsMenuToolTip", "Options to change how the recorded scene query data is debug drawn");
47 Вызывает CreateGenericVisualizerMenu<UChaosVDSceneQueriesVisualizationSettings, EChaosVDSceneQueryVisualizationFlags>(Chaos::VisualDebugger::Menus::ShowMenuName, MenuSection, MenuSectionLabel, FlagsMenuLabel, FlagsMenuTooltip, FlagsMenuIcon, SettingsMenuLabel, SettingsMenuTooltip)
```

<a id="sym-120635"></a>

## FChaosVDSceneQueryDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 50 · function

```
bool FChaosVDSceneQueryDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

AST · строки 50–53

```
52 Возвращает VisProxy.DataSelectionHandle && VisProxy.DataSelectionHandle->IsA<FChaosVDQueryDataWrapper>()
```

<a id="sym-120636"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 55 · function

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 55–133

```
57 Объявляет — const UChaosVDSceneQueryDataComponent* SceneQueryDataComponent = Cast<UChaosVDSceneQueryDataComponent>(Component);
58 Если (!SceneQueryDataComponent)
60   Завершает вызов без значения
63 Объявляет — const AChaosVDSolverInfoActor* SolverInfoActor = Cast<AChaosVDSolverInfoActor>(SceneQueryDataComponent->GetOwner());
64 Если (!SolverInfoActor)
66   Завершает вызов без значения
69 Если (!SolverInfoActor->IsVisible())
71   Завершает вызов без значения
74 Объявляет — const TSharedPtr<FChaosVDScene> CVDScene = SolverInfoActor->GetScene().Pin();
75 Если (!CVDScene)
77   Завершает вызов без значения
80 Объявляет — const TSharedPtr<FChaosVDGeometryBuilder> GeometryGenerator = CVDScene->GetGeometryGenerator().Pin();
81 Если (!GeometryGenerator)
83   Завершает вызов без значения
86 Объявляет — const TSharedPtr<FChaosVDRecording> CVDRecording = CVDScene->GetLoadedRecording();
87 Если (!CVDRecording)
89   Завершает вызов без значения
92 Объявляет — TSharedPtr<FChaosVDSolverDataSelection> SolverDataSelectionObject = CVDScene->GetSolverDataSelectionObject().Pin();
93 Если (!ensure(SolverDataSelectionObject))
95   Завершает вызов без значения
98 Объявляет — UChaosVDSceneQueriesVisualizationSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDSceneQueriesVisualizationSettings>();
99 Если (!Settings)
101   Завершает вызов без значения
104 Объявляет — FChaosVDSceneQueryVisualizationDataContext VisualizationContext;
105 Записывает в VisualizationContext.CVDScene значение SolverInfoActor->GetScene()
106 Записывает в VisualizationContext.SpaceTransform значение FTransform::Identity
107 Записывает в VisualizationContext.GeometryGenerator значение GeometryGenerator
108 Записывает в VisualizationContext.SolverDataSelectionObject значение SolverDataSelectionObject
109 Записывает в VisualizationContext.VisualizationFlags значение static_cast<uint32>(UChaosVDSceneQueriesVisualizationSettings::GetDataVisualizationFlags())
110 Записывает в VisualizationContext.DebugDrawSettings значение Settings
112 Если (EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::EnableDraw, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags)))
116   Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> SelectionHandle = SolverDataSelectionObject->GetCurrentSelectionHandle();
117   Объявляет — const bool bHasSelectedQuery = SelectionHandle && SelectionHandle->IsA<FChaosVDQueryDataWrapper>();
118   Объявляет — const bool bOnlyDrawSelected = Settings->CurrentVisualizationMode == EChaosVDSQFrameVisualizationMode::PerSolverRecordingOrder || EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::OnlyDrawSelectedQuery, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags));
121   Если (bHasSelectedQuery && bOnlyDrawSelected)
123     Вызывает DrawSceneQuery(Component, View, PDI, CVDScene, CVDRecording, VisualizationContext, SelectionHandle->GetDataAsShared<FChaosVDQueryDataWrapper>())
125   Иначе
127     Перебор — for (const TSharedPtr<FChaosVDQueryDataWrapper>& Query : SceneQueryDataComponent->GetAllQueries())
129       Вызывает DrawSceneQuery(Component, View, PDI, CVDScene, CVDRecording, VisualizationContext, Query)
```

<a id="sym-120637"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawLineTraceQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 135 · function

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawLineTraceQuery(const UActorComponent * Component,const FChaosVDQueryDataWrapper & SceneQueryData,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 135–168

```
137 Объявляет — const UChaosVDSceneQueriesVisualizationSettings* DebugDrawSettings = Cast<UChaosVDSceneQueriesVisualizationSettings>(VisualizationContext.DebugDrawSettings);
138 Если (!DebugDrawSettings)
140   Завершает вызов без значения
143 Вызывает PDI->SetHitProxy(new HChaosVDComponentVisProxy(Component, VisualizationContext.DataSelectionHandle))
145 Объявляет — const FText DebugText = DebugDrawSettings->bShowText ? FText::FormatOrdered(LOCTEXT("LineTraceDebugDrawText", "Type: Line Trace \n Tag {1} \n Owner Tag {2}"), FText::AsCultureInvariant(SceneQueryData.CollisionQueryParams.TraceTag.ToString()), FText::AsCultureInvariant(SceneQueryData.CollisionQueryParams.OwnerTag.ToString())) : FText::GetEmpty();
148 Объявляет — FVector EndLocationToDraw;
149 Если (SceneQueryData.SQVisitData.IsValidIndex(SceneQueryData.CurrentVisitIndex))
151   Объявляет — const FChaosVDQueryVisitStep& SQVisitData = SceneQueryData.SQVisitData[SceneQueryData.CurrentVisitIndex];
152   Записывает в EndLocationToDraw значение SceneQueryData.StartLocation + SQVisitData.QueryFastData.Dir * SQVisitData.QueryFastData.CurrentLength
154 Иначе
157   Записывает в EndLocationToDraw значение SceneQueryData.EndLocation
160 Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, SceneQueryData.StartLocation, EndLocationToDraw, DebugText, VisualizationContext.DebugDrawColor, DebugDrawSettings->DepthPriority)
162 Вызывает PDI->SetHitProxy(nullptr)
164 Если (EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::DrawHits, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags)))
166   Вызывает DrawHits(Component, SceneQueryData, PDI, VisualizationContext.HitColor, VisualizationContext)
```

<a id="sym-120638"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawOverlapQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 170 · function

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawOverlapQuery(const UActorComponent * Component,const FChaosVDQueryDataWrapper & SceneQueryData,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 170–194

```
172 Объявляет — const UChaosVDSceneQueriesVisualizationSettings* DebugDrawSettings = Cast<UChaosVDSceneQueriesVisualizationSettings>(VisualizationContext.DebugDrawSettings);
173 Если (!DebugDrawSettings)
175   Завершает вызов без значения
178 Вызывает PDI->SetHitProxy(new HChaosVDComponentVisProxy(Component, VisualizationContext.DataSelectionHandle))
180 Объявляет — const Chaos::FConstImplicitObjectPtr InputShapePtr = VisualizationContext.InputGeometry;
181 Если (ensure(InputShapePtr))
183   Объявляет — const FText DebugText = DebugDrawSettings->bShowText ? FText::FormatOrdered(LOCTEXT("OverlapDebugDrawText", "Type: Overlap \n Tag {1} \n Owner Tag {2}"), FText::AsCultureInvariant(SceneQueryData.CollisionQueryParams.TraceTag.ToString()), FText::AsCultureInvariant(SceneQueryData.CollisionQueryParams.OwnerTag.ToString())) : FText::GetEmpty();
185   Вызывает FChaosVDDebugDrawUtils::DrawImplicitObject(PDI, VisualizationContext.GeometryGenerator.Pin(), InputShapePtr, FTransform(SceneQueryData.GeometryOrientation, SceneQueryData.StartLocation), VisualizationContext.DebugDrawColor, DebugText, DebugDrawSettings->DepthPriority)
188 Вызывает PDI->SetHitProxy(nullptr)
190 Если (EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::DrawHits, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags)))
192   Вызывает DrawHits(Component, SceneQueryData, PDI, VisualizationContext.HitColor, VisualizationContext)
```

<a id="sym-120639"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawSweepQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 196 · function

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawSweepQuery(const UActorComponent * Component,const FChaosVDQueryDataWrapper & SceneQueryData,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 196–237

```
198 Объявляет — const UChaosVDSceneQueriesVisualizationSettings* DebugDrawSettings = Cast<UChaosVDSceneQueriesVisualizationSettings>(VisualizationContext.DebugDrawSettings);
199 Если (!DebugDrawSettings)
201   Завершает вызов без значения
204 Вызывает PDI->SetHitProxy(new HChaosVDComponentVisProxy(Component, VisualizationContext.DataSelectionHandle))
206 Объявляет — const Chaos::FConstImplicitObjectPtr InputShapePtr = VisualizationContext.InputGeometry;
207 Если (ensure(InputShapePtr))
209   Вызывает FChaosVDDebugDrawUtils::DrawImplicitObject(PDI, VisualizationContext.GeometryGenerator.Pin(), InputShapePtr, FTransform(SceneQueryData.GeometryOrientation, SceneQueryData.StartLocation), VisualizationContext.DebugDrawColor, FText::GetEmpty(), DebugDrawSettings->DepthPriority)
211   Объявляет — FVector EndLocationToDraw;
212   Если (SceneQueryData.SQVisitData.IsValidIndex(SceneQueryData.CurrentVisitIndex))
214     Объявляет — const FChaosVDQueryVisitStep& SQVisitData = SceneQueryData.SQVisitData[SceneQueryData.CurrentVisitIndex];
215     Записывает в EndLocationToDraw значение SceneQueryData.StartLocation + SQVisitData.QueryFastData.Dir * SQVisitData.QueryFastData.CurrentLength
217   Иначе
220     Записывает в EndLocationToDraw значение SceneQueryData.EndLocation
223   Вызывает FChaosVDDebugDrawUtils::DrawImplicitObject(PDI, VisualizationContext.GeometryGenerator.Pin(), InputShapePtr, FTransform(SceneQueryData.GeometryOrientation, EndLocationToDraw), VisualizationContext.DebugDrawColor, FText::GetEmpty(), DebugDrawSettings->DepthPriority)
226 Вызывает PDI->SetHitProxy(nullptr)
228 Объявляет — const FText DebugText = DebugDrawSettings->bShowText ? FText::FormatOrdered(LOCTEXT("SweepDebugDrawText", "Type: Sweep \n Tag {1} \n Owner Tag {2}"), FText::AsCultureInvariant(SceneQueryData.CollisionQueryParams.TraceTag.ToString()), FText::AsCultureInvariant(SceneQueryData.CollisionQueryParams.OwnerTag.ToString())) : FText::GetEmpty();
231 Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, SceneQueryData.StartLocation, SceneQueryData.EndLocation, DebugText, VisualizationContext.DebugDrawColor, DebugDrawSettings->DepthPriority)
233 Если (EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::DrawHits, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags)))
235   Вызывает DrawHits(Component, SceneQueryData, PDI, VisualizationContext.HitColor, VisualizationContext)
```

<a id="sym-120640"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawHits

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 239 · function

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawHits(const UActorComponent * Component,const FChaosVDQueryDataWrapper & SceneQueryData,FPrimitiveDrawInterface * PDI,const FColor & InColor,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext)
```

AST · строки 239–301

```
241 Объявляет — const UChaosVDSceneQueriesVisualizationSettings* DebugDrawSettings = Cast<UChaosVDSceneQueriesVisualizationSettings>(VisualizationContext.DebugDrawSettings);
242 Если (!DebugDrawSettings)
244   Завершает вызов без значения
247 Цикл — for (int32 SQVisitIndex = 0; SQVisitIndex < SceneQueryData.SQVisitData.Num(); ++SQVisitIndex)
249   Объявляет — const FChaosVDQueryVisitStep& SQVisitData = SceneQueryData.SQVisitData[SQVisitIndex];
250   Если (!SQVisitData.HitData.HasValidData())
252     Переходит к следующей итерации — continue;
255   Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> HitSelectionHandle = VisualizationContext.SolverDataSelectionObject->MakeSelectionHandle(VisualizationContext.DataSelectionHandle->GetDataAsShared<FChaosVDQueryDataWrapper>());
257   Объявляет — FChaosVDSceneQuerySelectionContext ContextData;
258   Записывает в ContextData.SQVisitIndex значение SQVisitIndex
259   Вызывает HitSelectionHandle->SetHandleContext(MoveTemp(ContextData))
261   Вызывает PDI->SetHitProxy(new HChaosVDComponentVisProxy(Component, HitSelectionHandle))
263   Объявляет — const FText HitPointDebugText = DebugDrawSettings->bShowText ? FText::FormatOrdered(LOCTEXT("SceneQueryHitDebugText", "Distance {0} \n Face Index {1} \n "), SQVisitData.HitData.Distance, SQVisitData.HitData.FaceIdx) : FText::GetEmpty();
264   Объявляет — static FText HitFaceNormalDebugText = FText::AsCultureInvariant(TEXT("Hit Face Normal"));
265   Объявляет — static FText HitWorldNormalDebugText = FText::AsCultureInvariant(TEXT("Hit World Normal"));
267   Объявляет — const FMatrix Axes = FRotationMatrix::MakeFromX(SQVisitData.HitData.WorldNormal);
268   Объявляет — constexpr float Thickness = 5.0f;
269   Объявляет — constexpr float CircleRadius = 5.0f;
270   Объявляет — constexpr int32 CircleSegments = 12;
271   Объявляет — constexpr float NormalScale = 10.5f;
272   Вызывает FChaosVDDebugDrawUtils::DrawCircle(PDI, SQVisitData.HitData.WorldPosition, CircleRadius, CircleSegments, InColor, Thickness, Axes.GetUnitAxis(EAxis::Y), Axes.GetUnitAxis(EAxis::Z), HitPointDebugText, DebugDrawSettings->DepthPriority)
273   Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, SQVisitData.HitData.WorldPosition, SQVisitData.HitData.WorldPosition + SQVisitData.HitData.FaceNormal * NormalScale, DebugDrawSettings->bShowText ? HitFaceNormalDebugText : FText::GetEmpty(), (FLinearColor(InColor) * 0.65f).ToFColorSRGB(), DebugDrawSettings->DepthPriority)
276   Если (SceneQueryData.Type != EChaosVDSceneQueryType::RayCast)
278     Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, SQVisitData.HitData.WorldPosition, SQVisitData.HitData.WorldPosition + SQVisitData.HitData.WorldNormal * NormalScale, DebugDrawSettings->bShowText ? HitWorldNormalDebugText : FText::GetEmpty(), InColor, DebugDrawSettings->DepthPriority)
281   Если (TSharedPtr<FChaosVDSolverDataSelectionHandle> CurrentSelection = VisualizationContext.SolverDataSelectionObject->GetCurrentSelectionHandle())
283     Если (IsHitSelected(SQVisitIndex, CurrentSelection.ToSharedRef(), HitSelectionHandle.ToSharedRef()))
287       Объявляет — FTransform SelectionBoxTransform;
288       Вызывает SelectionBoxTransform.SetRotation(FRotationMatrix::MakeFromZ(SQVisitData.HitData.WorldNormal).ToQuat())
289       Вызывает SelectionBoxTransform.SetLocation(SQVisitData.HitData.WorldPosition)
292       Объявляет — constexpr float HitSelectionBoxSize = CircleRadius * 1.2f;
294       Объявляет — FVector SelectionBoxExtents(HitSelectionBoxSize,HitSelectionBoxSize,HitSelectionBoxSize);
295       Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, SelectionBoxExtents, FColor::Yellow, SelectionBoxTransform, FText::GetEmpty(), DebugDrawSettings->DepthPriority)
299   Вызывает PDI->SetHitProxy(nullptr)
```

<a id="sym-120641"></a>

## FChaosVDSceneQueryDataComponentVisualizer::HasEndLocation

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 303 · function

```
bool FChaosVDSceneQueryDataComponentVisualizer::HasEndLocation(const FChaosVDQueryDataWrapper & SceneQueryData) const
```

Результат определяет оператор != для левого операнда SceneQueryData.Type и правого операнда EChaosVDSceneQueryType::Sweep.

AST · строки 303–306

```
305 Возвращает SceneQueryData.Type != EChaosVDSceneQueryType::Sweep
```

<a id="sym-120642"></a>

## FChaosVDSceneQueryDataComponentVisualizer::IsHitSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 308 · function

```
bool FChaosVDSceneQueryDataComponentVisualizer::IsHitSelected(int32 SQVisitIndex,const TSharedRef<FChaosVDSolverDataSelectionHandle> & CurrentSelection,const TSharedRef<FChaosVDSolverDataSelectionHandle> & SQVisitSelectionHandle)
```

AST · строки 308–319

```
310 Если (SQVisitSelectionHandle->IsSelected())
312   Если (FChaosVDSceneQuerySelectionContext* SelectionContext = CurrentSelection->GetContextData<FChaosVDSceneQuerySelectionContext>())
314     Возвращает SelectionContext->SQVisitIndex == SQVisitIndex
318 Возвращает false
```

<a id="sym-120643"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawSceneQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.cpp, строка 321 · function

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawSceneQuery(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI,const TSharedPtr<FChaosVDScene> & CVDScene,const TSharedPtr<FChaosVDRecording> & CVDRecording,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext,const TSharedPtr<FChaosVDQueryDataWrapper> & Query)
```

AST · строки 321–389

```
324 Записывает в VisualizationContext.InputGeometry значение nullptr
325 Записывает в VisualizationContext.DataSelectionHandle значение nullptr
327 Если (!Query)
329   Завершает вызов без значения
332 Объявляет — const bool bHideEmptyQueries = EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::HideEmptyQueries, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags));
333 Если (bHideEmptyQueries && Query->SQVisitData.IsEmpty())
335   Завершает вызов без значения
338 Объявляет — const bool bHideSubQueries = EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::HideSubQueries, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags));
339 Если (bHideSubQueries && Query->ParentQueryID != INDEX_NONE)
341   Завершает вызов без значения
344 Объявляет — FBox QueryBounds = Chaos::VisualDebugger::Utils::CalculateSceneQueryShapeBounds(Query.ToSharedRef(), CVDRecording.ToSharedRef());
345 Если (!View->ViewFrustum.IntersectBox(QueryBounds.GetCenter(), QueryBounds.GetExtent()))
348   Завершает вызов без значения
351 Если (const Chaos::FConstImplicitObjectPtr* InputShapePtrPtr = CVDRecording->GetGeometryMap().Find(Query->InputGeometryKey))
353   Записывает в VisualizationContext.InputGeometry значение *InputShapePtrPtr
356 Записывает в VisualizationContext.DataSelectionHandle значение VisualizationContext.SolverDataSelectionObject->MakeSelectionHandle(Query)
357 Объявляет — bool bIsSelected = VisualizationContext.DataSelectionHandle && VisualizationContext.DataSelectionHandle->IsSelected();
358 Вызывает VisualizationContext.GenerateColor(Query->ID, bIsSelected)
360 Выбор ветви — switch (Query->Type)
362   Ветка EChaosVDSceneQueryType::RayCast
364     Если (EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::DrawLineTraceQueries, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags)))
366       Вызывает DrawLineTraceQuery(Component, *Query, VisualizationContext, View, PDI)
368     Выходит из ближайшего цикла или switch — break;
370   Ветка EChaosVDSceneQueryType::Overlap
372     Если (EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::DrawOverlapQueries, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags)))
374       Вызывает DrawOverlapQuery(Component, *Query, VisualizationContext, View, PDI)
376     Выходит из ближайшего цикла или switch — break;
378   Ветка EChaosVDSceneQueryType::Sweep
380     Если (EnumHasAnyFlags(EChaosVDSceneQueryVisualizationFlags::DrawSweepQueries, static_cast<EChaosVDSceneQueryVisualizationFlags>(VisualizationContext.VisualizationFlags)))
382       Вызывает DrawSweepQuery(Component, *Query, VisualizationContext, View, PDI)
384     Выходит из ближайшего цикла или switch — break;
386   Ветка default
387     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-120644"></a>

## FChaosVDSceneQueryVisualizationDataContext::GenerateColor

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 33 · function

```
void FChaosVDSceneQueryVisualizationDataContext::GenerateColor(int32 QueryID,bool bIsSelected)
```

AST · строки 33–39

```
35 Записывает в RandomSeededColor значение bIsSelected ? FLinearColor::White : FLinearColor::MakeRandomSeededColor(QueryID)
36 Записывает в DebugDrawColor значение RandomSeededColor.ToFColorSRGB()
37 Записывает в DebugDrawDarkerColor значение (RandomSeededColor * 0.85f).ToFColorSRGB()
38 Записывает в HitColor значение (RandomSeededColor * 1.2f).ToFColorSRGB()
```

<a id="sym-120645"></a>

## FChaosVDSceneQueryDataComponentVisualizer::FChaosVDSceneQueryDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 57 · prototype

```
FChaosVDSceneQueryDataComponentVisualizer::FChaosVDSceneQueryDataComponentVisualizer()
```

[Разбор связанной реализации](symbols-0121.md#sym-120633)

<a id="sym-120646"></a>

## FChaosVDSceneQueryDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 59 · prototype

```
void FChaosVDSceneQueryDataComponentVisualizer::RegisterVisualizerMenus()
```

[Разбор связанной реализации](symbols-0121.md#sym-120634)

<a id="sym-120647"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 61 · prototype

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120636)

<a id="sym-120648"></a>

## FChaosVDSceneQueryDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 64 · prototype

```
bool FChaosVDSceneQueryDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

[Разбор связанной реализации](symbols-0121.md#sym-120635)

<a id="sym-120649"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawLineTraceQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 68 · prototype

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawLineTraceQuery(const UActorComponent * Component,const FChaosVDQueryDataWrapper & SceneQueryData,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120637)

<a id="sym-120650"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawOverlapQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 69 · prototype

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawOverlapQuery(const UActorComponent * Component,const FChaosVDQueryDataWrapper & SceneQueryData,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120638)

<a id="sym-120651"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawSweepQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 70 · prototype

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawSweepQuery(const UActorComponent * Component,const FChaosVDQueryDataWrapper & SceneQueryData,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120639)

<a id="sym-120652"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawHits

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 71 · prototype

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawHits(const UActorComponent * Component,const FChaosVDQueryDataWrapper & SceneQueryData,FPrimitiveDrawInterface * PDI,const FColor & InColor,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext)
```

[Разбор связанной реализации](symbols-0121.md#sym-120640)

<a id="sym-120653"></a>

## FChaosVDSceneQueryDataComponentVisualizer::DrawSceneQuery

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 73 · prototype

```
void FChaosVDSceneQueryDataComponentVisualizer::DrawSceneQuery(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI,const TSharedPtr<FChaosVDScene> & CVDScene,const TSharedPtr<FChaosVDRecording> & CVDRecording,FChaosVDSceneQueryVisualizationDataContext & VisualizationContext,const TSharedPtr<FChaosVDQueryDataWrapper> & Query)
```

[Разбор связанной реализации](symbols-0121.md#sym-120643)

<a id="sym-120654"></a>

## FChaosVDSceneQueryDataComponentVisualizer::HasEndLocation

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 75 · prototype

```
bool FChaosVDSceneQueryDataComponentVisualizer::HasEndLocation(const FChaosVDQueryDataWrapper & SceneQueryData) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120641)

<a id="sym-120655"></a>

## FChaosVDSceneQueryDataComponentVisualizer::IsHitSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSceneQueryDataComponentVisualizer.h, строка 77 · prototype

```
bool FChaosVDSceneQueryDataComponentVisualizer::IsHitSelected(int32 SQVisitIndex,const TSharedRef<FChaosVDSolverDataSelectionHandle> & CurrentSelection,const TSharedRef<FChaosVDSolverDataSelectionHandle> & SQVisitSelectionHandle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120642)

<a id="sym-120656"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::FChaosVDSolverCollisionDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.cpp, строка 26 · function

```
FChaosVDSolverCollisionDataComponentVisualizer::FChaosVDSolverCollisionDataComponentVisualizer()
```

AST · строки 26–31

```
28 Вызывает FChaosVDSolverCollisionDataComponentVisualizer::RegisterVisualizerMenus()
30 Записывает в InspectorTabID значение FChaosVDTabID::CollisionDataDetails
```

<a id="sym-120657"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::~FChaosVDSolverCollisionDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.cpp, строка 33 · function

```
FChaosVDSolverCollisionDataComponentVisualizer::~FChaosVDSolverCollisionDataComponentVisualizer()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-120658"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.cpp, строка 37 · function

```
void FChaosVDSolverCollisionDataComponentVisualizer::RegisterVisualizerMenus()
```

AST · строки 37–49

```
39 Объявляет — FName MenuSection("CollisionDataVisualization.Show");
40 Объявляет — FText MenuSectionLabel = LOCTEXT("CollisionDataVisualizationShowMenuLabel", "Collision Data Visualization");
41 Объявляет — FText FlagsMenuLabel = LOCTEXT("CollisionVisualizationFlagsMenuLabel", "Collision Data Flags");
42 Объявляет — FText FlagsMenuTooltip = LOCTEXT("CollisionVisualizationFlagsMenuToolTip", "Set of flags to enable/disable visibility of specific types of collisionData");
43 Объявляет — FSlateIcon FlagsMenuIcon = FSlateIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("ShowFlagsMenu.Collision")));
45 Объявляет — FText SettingsMenuLabel = LOCTEXT("CollisionVisualizationSettingsMenuLabel", "Collision Visualization Settings");
46 Объявляет — FText SettingsMenuTooltip = LOCTEXT("CollisionVisualizationSettingsMenuToolTip", "Options to change how the recorded collision Data is debug drawn");
48 Вызывает CreateGenericVisualizerMenu<UChaosVDCollisionDataVisualizationSettings, EChaosVDCollisionVisualizationFlags>(Chaos::VisualDebugger::Menus::ShowMenuName, MenuSection, MenuSectionLabel, FlagsMenuLabel, FlagsMenuTooltip, FlagsMenuIcon, SettingsMenuLabel, SettingsMenuTooltip)
```

<a id="sym-120659"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::ShouldShowForSelectedSubcomponents

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.cpp, строка 51 · function

```
bool FChaosVDSolverCollisionDataComponentVisualizer::ShouldShowForSelectedSubcomponents(const UActorComponent * Component)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-120660"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.cpp, строка 56 · function

```
void FChaosVDSolverCollisionDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 56–114

```
58 Объявляет — const UChaosVDSolverCollisionDataComponent* CollisionDataComponent = Cast<UChaosVDSolverCollisionDataComponent>(Component);
59 Если (!CollisionDataComponent)
61   Завершает вызов без значения
64 Объявляет — AChaosVDSolverInfoActor* SolverInfoContainer = Cast<AChaosVDSolverInfoActor>(CollisionDataComponent->GetOwner());
65 Если (!SolverInfoContainer)
67   Завершает вызов без значения
70 Объявляет — UChaosVDParticleDataComponent* ParticleDataComponent = SolverInfoContainer->GetParticleDataComponent();
71 Если (!ParticleDataComponent)
73   Завершает вызов без значения
76 Если (!SolverInfoContainer->IsVisible())
78   Завершает вызов без значения
81 Объявляет — FChaosVDVisualizationContext VisualizationContext;
82 Записывает в VisualizationContext.SolverID значение SolverInfoContainer->GetSolverID()
83 Записывает в VisualizationContext.CVDScene значение SolverInfoContainer->GetScene()
84 Записывает в VisualizationContext.SpaceTransform значение SolverInfoContainer->GetSimulationTransform()
85 Записывает в VisualizationContext.VisualizationFlags значение static_cast<uint32>(UChaosVDCollisionDataVisualizationSettings::GetDataVisualizationFlags())
86 Записывает в VisualizationContext.DebugDrawSettings значение FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDCollisionDataVisualizationSettings>()
88 Если (!EnumHasAnyFlags(EChaosVDCollisionVisualizationFlags::EnableDraw, static_cast<EChaosVDCollisionVisualizationFlags>(VisualizationContext.VisualizationFlags)))
90   Завершает вызов без значения
93 Если (!EnumHasAnyFlags(EChaosVDCollisionVisualizationFlags::DrawDataOnlyForSelectedParticle, static_cast<EChaosVDCollisionVisualizationFlags>(VisualizationContext.VisualizationFlags)))
95   Перебор — for (const TSharedPtr<FChaosVDParticlePairMidPhase>& MidPhase : CollisionDataComponent->GetMidPhases())
97     Вызывает DrawMidPhaseData(Component, MidPhase, VisualizationContext, View, PDI)
100 Иначе
102   Вызывает ParticleDataComponent->VisitSelectedParticleData([this, PDI, View, &VisualizationContext, CollisionDataComponent](const TSharedPtr<const FChaosVDParticleDataWrapper>& InParticleDataViewer) { if (const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>>* ParticleMidPhases = CollisionDataComponent->GetMidPhasesForParticle(InParticleDataViewer->ParticleIndex, EChaosVDParticlePairSlot::Any)) { for (const TSharedPtr<FChaosVDParticlePairMidPhase>& MidPhase : *ParticleMidPhases) { DrawMidPhaseData(CollisionDataComponent, MidPhase, VisualizationContext, View, PDI); } } return true; })
```

<a id="sym-120661"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::DrawVisualization::__anon725287190102

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.cpp, строка 103 · function

```
FChaosVDSolverCollisionDataComponentVisualizer::DrawVisualization::__anon725287190102(const TSharedPtr<const FChaosVDParticleDataWrapper>& InParticleDataViewer)
```

Лямбда AST · строки 103–112

```
102 Захват лямбды — [this, PDI, View, &VisualizationContext, CollisionDataComponent]
104 Если (const TArray<TSharedPtr<FChaosVDParticlePairMidPhase>>* ParticleMidPhases = CollisionDataComponent->GetMidPhasesForParticle(InParticleDataViewer->ParticleIndex, EChaosVDParticlePairSlot::Any))
106   Перебор — for (const TSharedPtr<FChaosVDParticlePairMidPhase>& MidPhase : *ParticleMidPhases)
108     Вызывает DrawMidPhaseData(CollisionDataComponent, MidPhase, VisualizationContext, View, PDI)
111 Возвращает true
```

<a id="sym-120662"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.cpp, строка 116 · function

```
bool FChaosVDSolverCollisionDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

AST · строки 116–119

```
118 Возвращает VisProxy.DataSelectionHandle && VisProxy.DataSelectionHandle->IsA<FChaosVDParticlePairMidPhase>()
```

<a id="sym-120663"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::DrawMidPhaseData

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.cpp, строка 121 · function

```
void FChaosVDSolverCollisionDataComponentVisualizer::DrawMidPhaseData(const UActorComponent * Component,const TSharedPtr<FChaosVDParticlePairMidPhase> & MidPhase,const FChaosVDVisualizationContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 121–372

```
123 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = VisualizationContext.CVDScene.Pin();
124 Если (!ScenePtr.IsValid())
126   Завершает вызов без значения
129 Объявляет — const UChaosVDCollisionDataVisualizationSettings* DebugDrawSettings = Cast<UChaosVDCollisionDataVisualizationSettings>(VisualizationContext.DebugDrawSettings);
130 Если (!DebugDrawSettings)
132   Завершает вызов без значения
135 Если (MidPhase.IsValid())
137   Объявляет — TSharedPtr<FChaosVDSceneParticle> ParticleActor = ScenePtr->GetParticleInstance(VisualizationContext.SolverID, MidPhase->Particle0Idx);
138   Если (!ParticleActor)
140     Завершает вызов без значения
143   Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleDataViewer = ParticleActor->GetParticleData();
144   Если (!ensure(ParticleDataViewer))
146     Завершает вызов без значения
149   Объявляет — TSharedPtr<FChaosVDSolverDataSelection> SolverDataSelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin();
150   Если (!ensure(SolverDataSelectionObject))
152     Завершает вызов без значения
155   Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> CurrentSelection = SolverDataSelectionObject->GetCurrentSelectionHandle();
156   Объявляет — FChaosVDCollisionDataSelectionContext* CurrentSelectionContext = nullptr;
158   Если (CurrentSelection && CurrentSelection->IsA<FChaosVDParticlePairMidPhase>())
160     Записывает в CurrentSelectionContext значение CurrentSelection->GetContextData<FChaosVDCollisionDataSelectionContext>()
163   Объявляет — EChaosVDCollisionVisualizationFlags VisualizationFlags = static_cast<EChaosVDCollisionVisualizationFlags>(VisualizationContext.VisualizationFlags);
165   Перебор — for (FChaosVDConstraint& Constraint : MidPhase->Constraints)
167     Объявляет — int32 ContactIndex = INDEX_NONE;
168     Перебор — for (const FChaosVDManifoldPoint& ManifoldPoint : Constraint.ManifoldPoints)
170       Операция — ContactIndex++
172       Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> SelectionHandle = SolverDataSelectionObject->MakeSelectionHandle(MidPhase);
174       Объявляет — FChaosVDCollisionDataSelectionContext ContextData;
175       Записывает в ContextData.MidPhase значение MidPhase
176       Записывает в ContextData.ConstraintDataPtr значение &Constraint
177       Записывает в ContextData.ContactDataIndex значение ContactIndex
179       Вызывает SelectionHandle->SetHandleContext(MoveTemp(ContextData))
181       Объявляет — const bool bIsProbe = Constraint.bIsProbe;
182       Объявляет — const bool bIsActive = ManifoldPoint.bIsValid && (!ManifoldPoint.NetPushOut.IsNearlyZero() || !ManifoldPoint.NetImpulse.IsNearlyZero() || (!Constraint.bUseManifold && !Constraint.AccumulatedImpulse.IsNearlyZero()));
183       Если (!bIsActive && !EnumHasAnyFlags(VisualizationFlags, EChaosVDCollisionVisualizationFlags::DrawInactiveContacts))
185         Переходит к следующей итерации — continue;
188       Объявляет — const bool bPruned = ManifoldPoint.bDisabled;
190       Объявляет — TSharedPtr<FChaosVDSceneParticle> CVDParticleActor1 = ScenePtr->GetParticleInstance(VisualizationContext.SolverID, Constraint.Particle1Index);
191       Объявляет — TSharedPtr<FChaosVDSceneParticle> CVDParticleActor0 = ScenePtr->GetParticleInstance(VisualizationContext.SolverID, Constraint.Particle0Index);
192       Если (CVDParticleActor1 == nullptr || CVDParticleActor0 == nullptr)
194         Переходит к следующей итерации — continue;
197       Вызывает PDI->SetHitProxy(new HChaosVDComponentVisProxy(Component, SelectionHandle))
199       Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleDataActor1 = CVDParticleActor1->GetParticleData();
200       Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleDataActor0 = CVDParticleActor0->GetParticleData();
201       Объявляет — const FTransform WorldActorTransform1 = ParticleDataActor1 && ParticleDataActor1->ParticlePositionRotation.HasValidData() ? FTransform(ParticleDataActor1->ParticlePositionRotation.MR, ParticleDataActor1->ParticlePositionRotation.MX) : FTransform();
202       Объявляет — const FTransform WorldActorTransform0 = ParticleDataActor0 && ParticleDataActor0->ParticlePositionRotation.HasValidData() ? FTransform(ParticleDataActor0->ParticlePositionRotation.MR, ParticleDataActor0->ParticlePositionRotation.MX) : FTransform();
204       Объявляет — constexpr int32 ContactPlaneOwner = 1;
205       Объявляет — constexpr int32 ContactPointOwner = 1 - ContactPlaneOwner;
206       Объявляет — const FTransform& PlaneTransform = Constraint.ImplicitTransforms[1] * WorldActorTransform1;
207       Объявляет — const FTransform& PointTransform = Constraint.ImplicitTransforms[0] * WorldActorTransform0;
209       Объявляет — const FVector PlaneNormal = PlaneTransform.TransformVectorNoScale(FVector(ManifoldPoint.ContactPoint.ShapeContactNormal));
210       Объявляет — const FVector PointLocation = PointTransform.TransformPosition(FVector(ManifoldPoint.ContactPoint.ShapeContactPoints[ContactPointOwner]));
211       Объявляет — const FVector PlaneLocation = PlaneTransform.TransformPosition(FVector(ManifoldPoint.ContactPoint.ShapeContactPoints[ContactPlaneOwner]));
212       Объявляет — const FVector PointPlaneLocation = PointLocation - FVector::DotProduct(PointLocation - PlaneLocation, PlaneNormal) * PlaneNormal;
221       Объявляет — FColor DiscColor = FColor(250, 0, 0);
222       Объявляет — FColor PhiDiscColor = FColor(128, 128, 0);
223       Объявляет — FColor PlaneNormalColor = FColor(250, 0, 0);
224       Объявляет — FColor EdgeNormalColor = FColor(250, 150, 0);
225       Объявляет — FColor ImpulseColor = FColor(0, 0, 250);
226       Объявляет — FColor PushOutImpulseColor = FColor(0, 250, 250);
227       Объявляет — FColor InitialPhiColor = FColor(189, 195, 199);
228       Объявляет — float ContactLenScale = 1.0f;
231       Объявляет — constexpr float LinesThickness = 2.0f;
232       Объявляет — constexpr int32 CircleSegments = 16;
234       Если (ManifoldPoint.bInsideStaticFrictionCone)
236         Записывает в DiscColor значение FColor(150, 200, 0)
237         Записывает в PhiDiscColor значение FColor(150, 200, 0)
239       Если (bIsProbe)
241         Записывает в DiscColor значение FColor(50, 180, 180)
242         Записывает в PhiDiscColor значение FColor(50, 180, 180)
243         Записывает в PlaneNormalColor значение FColor(50, 180, 180)
244         Записывает в EdgeNormalColor значение FColor(50, 180, 130)
246       Иначе
246         Если (!bIsActive)
248           Записывает в DiscColor значение FColor(100, 100, 100)
249           Записывает в PhiDiscColor значение FColor(150, 150, 150)
250           Записывает в PlaneNormalColor значение FColor(100, 0, 0)
251           Записывает в EdgeNormalColor значение FColor(100, 80, 0)
252           Записывает в ContactLenScale значение 0.75
254       Если (bPruned)
256         Записывает в DiscColor значение FColor(50, 50, 50)
257         Записывает в PhiDiscColor значение FColor(50, 50, 50)
258         Записывает в PlaneNormalColor значение FColor(200, 0, 200)
259         Записывает в EdgeNormalColor значение FColor(200, 0, 200)
260         Записывает в ContactLenScale значение 0.5
263       Объявляет — const FVector WorldPointLocation = VisualizationContext.SpaceTransform.TransformPosition(PointLocation);
264       Объявляет — const FVector WorldPlaneLocation = VisualizationContext.SpaceTransform.TransformPosition(PlaneLocation);
265       Объявляет — const FVector WorldPointPlaneLocation = VisualizationContext.SpaceTransform.TransformPosition(PointPlaneLocation);
266       Объявляет — const FVector WorldPlaneNormal = VisualizationContext.SpaceTransform.TransformVectorNoScale(PlaneNormal);
268       Объявляет — const FMatrix Axes = FRotationMatrix::MakeFromX(WorldPlaneNormal);
270       Если (EnumHasAnyFlags(VisualizationFlags, EChaosVDCollisionVisualizationFlags::NetPushOut))
272         Если (ManifoldPoint.bIsValid && !ManifoldPoint.NetPushOut.IsNearlyZero())
274           Объявляет — const FText& DebugText = DebugDrawSettings->bShowDebugText ? UEnum::GetDisplayValueAsText(EChaosVDCollisionVisualizationFlags::NetPushOut) : FText::GetEmpty();
275           Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, WorldPointPlaneLocation, WorldPointPlaneLocation + VisualizationContext.SpaceTransform.TransformPosition(ManifoldPoint.NetPushOut), DebugText, PushOutImpulseColor, DebugDrawSettings->DepthPriority)
279       Если (EnumHasAnyFlags(VisualizationFlags, EChaosVDCollisionVisualizationFlags::NetImpulse))
281         Если (ManifoldPoint.bIsValid && !ManifoldPoint.NetImpulse.IsNearlyZero())
283           Объявляет — const FText& DebugText = DebugDrawSettings->bShowDebugText ? UEnum::GetDisplayValueAsText(EChaosVDCollisionVisualizationFlags::NetImpulse) : FText::GetEmpty();
284           Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, WorldPointPlaneLocation, WorldPointPlaneLocation + VisualizationContext.SpaceTransform.TransformPosition(ManifoldPoint.NetImpulse), DebugText, ImpulseColor, DebugDrawSettings->DepthPriority)
288       Если (EnumHasAnyFlags(VisualizationFlags, EChaosVDCollisionVisualizationFlags::ContactPoints))
290         Объявляет — static FText ContactPointsDebugBaseFText = UEnum::GetDisplayValueAsText(EChaosVDCollisionVisualizationFlags::ContactPoints);
291         Объявляет — static FText ManifoldPlaneDebugText = FText::FormatOrdered(LOCTEXT("ManifoldPlaneDebugText", "{0} | Manifold Plane"), ContactPointsDebugBaseFText);
292         Объявляет — static FText ManifoldPointDebugText = FText::FormatOrdered(LOCTEXT("ManifoldPointDebugText", "{0} | Manifold Point"), ContactPointsDebugBaseFText);
293         Объявляет — static FText ManifoldInitialPhiDebugText = FText::FormatOrdered(LOCTEXT("ManifoldInitialPhiDebugText", "{0} | Manifold Initial Phi"), ContactPointsDebugBaseFText);
295         Вызывает FChaosVDDebugDrawUtils::DrawCircle(PDI, WorldPlaneLocation, DebugDrawSettings->ContactCircleRadius, CircleSegments, DiscColor, LinesThickness, Axes.GetUnitAxis(EAxis::Y), Axes.GetUnitAxis(EAxis::Z), DebugDrawSettings->bShowDebugText ? ManifoldPlaneDebugText : FText::GetEmpty(), DebugDrawSettings->DepthPriority)
296         Вызывает FChaosVDDebugDrawUtils::DrawCircle(PDI, WorldPointLocation, 0.5f * DebugDrawSettings->ContactCircleRadius, CircleSegments, DiscColor, LinesThickness, Axes.GetUnitAxis(EAxis::Y), Axes.GetUnitAxis(EAxis::Z), DebugDrawSettings->bShowDebugText ? ManifoldPointDebugText : FText::GetEmpty(), DebugDrawSettings->DepthPriority)
297         Если (ManifoldPoint.InitialPhi != 0)
299           Вызывает FChaosVDDebugDrawUtils::DrawCircle(PDI, WorldPlaneLocation + ManifoldPoint.InitialPhi * WorldPlaneNormal, 0.25f * DebugDrawSettings->ContactCircleRadius, CircleSegments, InitialPhiColor, LinesThickness, Axes.GetUnitAxis(EAxis::Y), Axes.GetUnitAxis(EAxis::Z), DebugDrawSettings->bShowDebugText ? ManifoldInitialPhiDebugText : FText::GetEmpty(), DebugDrawSettings->DepthPriority)
304       Если (EnumHasAnyFlags(VisualizationFlags, EChaosVDCollisionVisualizationFlags::ContactNormal))
306         Объявляет — FColor NormalColor = ((ManifoldPoint.ContactPoint.ContactType != EChaosVDContactPointType::EdgeEdge) ? PlaneNormalColor : EdgeNormalColor);
307         Объявляет — const float Scale = DebugDrawSettings->ContactNormalScale * ContactLenScale;
308         Объявляет — const FText& DebugText = DebugDrawSettings->bShowDebugText ? UEnum::GetDisplayValueAsText(EChaosVDCollisionVisualizationFlags::ContactNormal) : FText::GetEmpty();
309         Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, WorldPlaneLocation, WorldPlaneLocation + WorldPlaneNormal * Scale, DebugText, NormalColor, DebugDrawSettings->DepthPriority)
312       Если (EnumHasAnyFlags(VisualizationFlags, EChaosVDCollisionVisualizationFlags::AccumulatedImpulse))
314         Если (!Constraint.AccumulatedImpulse.IsNearlyZero())
316           Объявляет — const FText& DebugText = DebugDrawSettings->bShowDebugText ? UEnum::GetDisplayValueAsText(EChaosVDCollisionVisualizationFlags::AccumulatedImpulse) : FText::GetEmpty();
317           Вызывает FChaosVDDebugDrawUtils::DrawArrowVector(PDI, WorldActorTransform0.GetLocation(), WorldActorTransform0.GetLocation() + Constraint.AccumulatedImpulse, DebugText, FColor::White, DebugDrawSettings->DepthPriority)
321       Если (EnumHasAnyFlags(VisualizationFlags, EChaosVDCollisionVisualizationFlags::ContactInfo))
323         Объявляет — FTransform Transform;
324         Вызывает Transform.SetRotation(FRotationMatrix::MakeFromZ(WorldPlaneNormal).ToQuat())
325         Вызывает Transform.SetLocation(WorldPlaneLocation)
327         Объявляет — FVector BoxExtents(DebugDrawSettings->ContactCircleRadius, DebugDrawSettings->ContactCircleRadius, 0.01f);
328         Объявляет — FColor Color;
330         Если (Constraint.bWasManifoldRestored)
332           Записывает в Color значение FColor::Blue
333           Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, BoxExtents, Color, Transform, FText::GetEmpty(), DebugDrawSettings->DepthPriority)
335         Иначе
335           Если (ManifoldPoint.bWasRestored)
337             Записывает в Color значение FColor::Purple
338             Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, BoxExtents, Color, Transform, FText::GetEmpty(), DebugDrawSettings->DepthPriority)
340           Иначе
340             Если (ManifoldPoint.bWasReplaced)
342               Записывает в Color значение FColor::Orange
343               Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, BoxExtents, Color, Transform, FText::GetEmpty(), DebugDrawSettings->DepthPriority)
346         Если (MidPhase->bIsSleeping)
349           Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, BoxExtents * 1.1f, FColor::Black, Transform, FText::GetEmpty(), DebugDrawSettings->DepthPriority)
353       Вызывает PDI->SetHitProxy(nullptr)
355       Если (CurrentSelectionContext && CurrentSelectionContext->ConstraintDataPtr == &Constraint && CurrentSelectionContext->ContactDataIndex == ContactIndex)
359         Объявляет — FTransform SelectionBoxTransform;
360         Вызывает SelectionBoxTransform.SetRotation(FRotationMatrix::MakeFromZ(WorldPlaneNormal).ToQuat())
361         Вызывает SelectionBoxTransform.SetLocation(WorldPlaneLocation)
364         Объявляет — const float ContactSelectionBoxSize = DebugDrawSettings->ContactCircleRadius * 1.5f;
366         Объявляет — FVector SelectionBoxExtents(ContactSelectionBoxSize,ContactSelectionBoxSize,ContactSelectionBoxSize);
367         Вызывает FChaosVDDebugDrawUtils::DrawBox(PDI, SelectionBoxExtents, FColor::Yellow, SelectionBoxTransform, FText::GetEmpty(), DebugDrawSettings->DepthPriority)
```

<a id="sym-120664"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::FChaosVDSolverCollisionDataComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.h, строка 31 · prototype

```
FChaosVDSolverCollisionDataComponentVisualizer::FChaosVDSolverCollisionDataComponentVisualizer()
```

[Разбор связанной реализации](symbols-0121.md#sym-120656)

<a id="sym-120665"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::RegisterVisualizerMenus

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.h, строка 34 · prototype

```
void FChaosVDSolverCollisionDataComponentVisualizer::RegisterVisualizerMenus()
```

[Разбор связанной реализации](symbols-0121.md#sym-120658)

<a id="sym-120666"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::ShouldShowForSelectedSubcomponents

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.h, строка 36 · prototype

```
bool FChaosVDSolverCollisionDataComponentVisualizer::ShouldShowForSelectedSubcomponents(const UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0121.md#sym-120659)

<a id="sym-120667"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::DrawVisualization

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.h, строка 37 · prototype

```
void FChaosVDSolverCollisionDataComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120660)

<a id="sym-120668"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::CanHandleClick

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.h, строка 39 · prototype

```
bool FChaosVDSolverCollisionDataComponentVisualizer::CanHandleClick(const HChaosVDComponentVisProxy & VisProxy)
```

[Разбор связанной реализации](symbols-0121.md#sym-120662)

<a id="sym-120669"></a>

## FChaosVDSolverCollisionDataComponentVisualizer::DrawMidPhaseData

Plugins/ChaosVD/Source/ChaosVD/Private/Visualizers/ChaosVDSolverCollisionDataComponentVisualizer.h, строка 42 · prototype

```
void FChaosVDSolverCollisionDataComponentVisualizer::DrawMidPhaseData(const UActorComponent * Component,const TSharedPtr<FChaosVDParticlePairMidPhase> & MidPhase,const FChaosVDVisualizationContext & VisualizationContext,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0121.md#sym-120663)

<a id="sym-120670"></a>

## FChaosVDRecordingControls::FChaosVDRecordingControls

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 21 · function

```
FChaosVDRecordingControls::FChaosVDRecordingControls(const TSharedRef<SChaosVDMainTab> & InMainTab,const TSharedRef<UE::TraceBasedDebuggers::FRemoteSessionsManager> & InRemoteSessionManager)
```

AST · строки 21–35

```
23 Инициализирует — : FRecordingControls(InMainTab->GetStatusBarName(), InRemoteSessionManager, Chaos::VD::DebuggerGuid, LogChaosVDEditor)
25 Ветка препроцессора — #if WITH_TRACE_BASED_DEBUGGERS
26   Записывает в TraceRelayTransportInstanceWeakPtr значение FChaosVDEngineEditorBridge::Get().GetTraceRelayTransportInstance()
29 Записывает в MainTabWeakPtr значение InMainTab
30 Записывает в CurrentLoadingMode значение EChaosVDLoadRecordedDataMode::SingleSource
32 Записывает в StartRecordingBrush значение FChaosVDStyle::Get().GetBrush("RecordIcon")
33 Записывает в StopRecordingBrush значение FChaosVDStyle::Get().GetBrush("StopIcon")
34 Записывает в RecordingSessionIcon значение FSlateIcon(FChaosVDStyle::GetStyleSetName(), FName("RecordIcon"), FName("RecordIcon"))
```

<a id="sym-120671"></a>

## FChaosVDRecordingControls::AddToMenuInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 37 · function

```
void FChaosVDRecordingControls::AddToMenuInternal(FToolMenuSection & InSection)
```

AST · строки 37–67

```
39 Объявляет — FToolMenuEntry& AdvancedRecordingOptionsEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "AdvancedRecordingOptions", SNew(SBox).Padding(1.0f, 0.0f) [ GenerateAdvancedRecordOptionsButton() ], FText::GetEmpty(), true, false ));
50 Записывает в AdvancedRecordingOptionsEntry.InsertPosition.Position значение EToolMenuInsertType::Before
51 Записывает в AdvancedRecordingOptionsEntry.InsertPosition.Name значение "RecordingTime"
53 Объявляет — FToolMenuEntry& DataChannelsEntry = InSection.AddEntry( FToolMenuEntry::InitWidget( "DataChannelsButton", SNew(SBox).Padding(4.0f, 0.0f) [ GenerateDataChannelsButton() ], FText::GetEmpty(), false, false ));
65 Записывает в DataChannelsEntry.InsertPosition.Position значение EToolMenuInsertType::Before
66 Записывает в DataChannelsEntry.InsertPosition.Name значение "RecordingTime"
```

<a id="sym-120672"></a>

## FChaosVDRecordingControls::OnGenerateTargetSessionSelectorInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 69 · function

```
void FChaosVDRecordingControls::OnGenerateTargetSessionSelectorInternal(FMenuBuilder & MenuBuilder)
```

AST · строки 69–117

```
71 Объявляет — using namespace UE::TraceBasedDebuggers;
72 Вызывает MenuBuilder.BeginSection("CVDRecordingWidgetTargetsMulti", LOCTEXT("CVDRecordingMultiTargetsMenu", "Multi Target"))
74 Объявляет — const FText AllRemoteTargetsLabel = LOCTEXT("AllRemoteOption", "All Remote");
75 Вызывает MenuBuilder.AddMenuEntry( AllRemoteTargetsLabel, LOCTEXT("MultiRemoteTargetTooltip", "Select this to act on all remote targets"), GetIconForSession(FRemoteSessionsManager::AllRemoteSessionsWrapperGUID), FUIAction(FExecuteAction::CreateSP(this, &FChaosVDRecordingControls::SelectTargetSession, FRemoteSessionsManager::AllRemoteSessionsWrapperGUID), FCanExecuteAction::CreateSP(this, &FChaosVDRecordingControls::CanSelectMultiSessionTarget, FRemoteSessionsManager::AllRemoteSessionsWrapperGUID), EUIActionRepeatMode::RepeatDisabled))
83 Объявляет — const FText AllRemoteServersTargetsLabel = LOCTEXT("AllRemoteServersOption", "All Remote Servers");
84 Вызывает MenuBuilder.AddMenuEntry( AllRemoteServersTargetsLabel, LOCTEXT("MultiRemoteServerTargetTooltip", "Select this to act on all remote server targets"), GetIconForSession(FRemoteSessionsManager::AllRemoteServersWrapperGUID), FUIAction(FExecuteAction::CreateSP(this, &FChaosVDRecordingControls::SelectTargetSession, FRemoteSessionsManager::AllRemoteServersWrapperGUID), FCanExecuteAction::CreateSP(this, &FChaosVDRecordingControls::CanSelectMultiSessionTarget, FRemoteSessionsManager::AllRemoteServersWrapperGUID), EUIActionRepeatMode::RepeatDisabled))
92 Объявляет — const FText AllRemoteClientsTargetsLabel = LOCTEXT("AllRemoteClientsOption", "All Remote Clients");
93 Вызывает MenuBuilder.AddMenuEntry( AllRemoteClientsTargetsLabel, LOCTEXT("MultiRemoteClientTargetTooltip", "Select this to act on all remote client targets"), GetIconForSession(FRemoteSessionsManager::AllRemoteClientsWrapperGUID), FUIAction(FExecuteAction::CreateSP(this, &FChaosVDRecordingControls::SelectTargetSession, FRemoteSessionsManager::AllRemoteClientsWrapperGUID), FCanExecuteAction::CreateSP(this, &FChaosVDRecordingControls::CanSelectMultiSessionTarget, FRemoteSessionsManager::AllRemoteClientsWrapperGUID), EUIActionRepeatMode::RepeatDisabled))
101 Объявляет — const FText AllTargets = LOCTEXT("AllTargetsOption", "All");
102 Вызывает MenuBuilder.AddMenuEntry( AllTargets, LOCTEXT("MultiAllTargetTooltip", "Select this to act on all targets, both Local and Remote"), GetIconForSession(FRemoteSessionsManager::AllSessionsWrapperGUID), FUIAction(FExecuteAction::CreateSP(this, &FChaosVDRecordingControls::SelectTargetSession, FRemoteSessionsManager::AllSessionsWrapperGUID), EUIActionRepeatMode::RepeatDisabled))
108 Вызывает MenuBuilder.AddMenuSeparator()
110 Объявляет — const FText CustomTargets = LOCTEXT("CustomTargetsOption", "Custom Selection");
111 Вызывает MenuBuilder.AddSubMenu(CustomTargets, LOCTEXT("MultiCustomTargetTooltip", "Select this to act on the specific targets you selected"), FNewMenuDelegate::CreateSP(this, &FChaosVDRecordingControls::GenerateCustomTargetsMenu) )
116 Вызывает MenuBuilder.EndSection()
```

<a id="sym-120673"></a>

## FChaosVDRecordingControls::GetSaveDirPath

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 119 · function

```
FString FChaosVDRecordingControls::GetSaveDirPath() const
```

AST · строки 119–126

```
121 Если (const TSharedPtr<UE::TraceBasedDebuggers::FTraceSessionsManager>& TraceSessionsManager = FChaosVDModule::Get().GetTraceSessionsManager())
123   Возвращает TraceSessionsManager->GetSaveDirPath()
125 Возвращает TEXT("")
```

<a id="sym-120674"></a>

## FChaosVDRecordingControls::GetMaxConnectionRetriesInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 128 · function

```
int32 FChaosVDRecordingControls::GetMaxConnectionRetriesInternal() const
```

AST · строки 128–138

```
130 Если (const UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
132   Возвращает Settings->MaxConnectionRetries
135 Объявляет — const int32 DefaultValue = FRecordingControls::GetMaxConnectionRetriesInternal();
136 Вызывает UE_LOGF(LogChaosVDEditor, Warning, "Failed to obtain setting object. Setting the retries attempts to connect to a session to %d as a fallback.", DefaultValue)
137 Возвращает DefaultValue
```

<a id="sym-120675"></a>

## FChaosVDRecordingControls::GetTransportModeOverrideForTargetTypeInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 140 · function

```
UE::TraceBasedDebuggers::ETraceTransportMode FChaosVDRecordingControls::GetTransportModeOverrideForTargetTypeInternal(const EBuildTargetType InBuildTarget) const
```

AST · строки 140–150

```
142 Если (const UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
144   Возвращает Settings->GetTransportModeForTargetType(InBuildTarget)
147 Объявляет — UE::TraceBasedDebuggers::ETraceTransportMode DefaultValue = FRecordingControls::GetTransportModeOverrideForTargetTypeInternal(InBuildTarget);
148 Вызывает UE_LOGF(LogChaosVDEditor, Warning, "Failed to obtain setting object. Setting the retries attempts to connect to a session to %ls as a fallback.", *UEnum::GetValueAsString(DefaultValue))
149 Возвращает DefaultValue
```

<a id="sym-120676"></a>

## FChaosVDRecordingControls::ConnectToLiveSession_RelayInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 152 · function

```
bool FChaosVDRecordingControls::ConnectToLiveSession_RelayInternal(const FGuid & InSessionId)
```

AST · строки 152–160

```
154 Если (const TSharedPtr<SChaosVDMainTab> MainTabSharedPtr = MainTabWeakPtr.Pin())
156   Возвращает MainTabSharedPtr->ConnectToLiveSession_Relay(InSessionId, CurrentLoadingMode)
159 Возвращает false
```

<a id="sym-120677"></a>

## FChaosVDRecordingControls::ConnectToLiveSession_DirectInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 162 · function

```
bool FChaosVDRecordingControls::ConnectToLiveSession_DirectInternal(const FGuid & InSessionId)
```

AST · строки 162–170

```
164 Если (const TSharedPtr<SChaosVDMainTab> MainTabSharedPtr = MainTabWeakPtr.Pin())
166   Возвращает MainTabSharedPtr->ConnectToLiveSession_Direct(InSessionId, CurrentLoadingMode)
169 Возвращает false
```

<a id="sym-120678"></a>

## FChaosVDRecordingControls::BuildStartRecordingParamsInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 172 · function

```
TNotNull<TUniquePtr<UE::TraceBasedDebuggers::FStartRecordingCommandMessage>> FChaosVDRecordingControls::BuildStartRecordingParamsInternal()
```

AST · строки 172–191

```
174 Объявляет — TNotNull<TUniquePtr<FChaosVDStartRecordingCommandMessage>> RecordingParams = MakeUnique<FChaosVDStartRecordingCommandMessage>();
176 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
177   Вызывает Chaos::VisualDebugger::FChaosVDDataChannelsManager::Get().EnumerateDataChannels([&RecordingParams](const TWeakPtr< Chaos::VisualDebugger::FChaosVDOptionalDataChannel>& Channel) { if (TSharedPtr< Chaos::VisualDebugger::FChaosVDOptionalDataChannel> LockedChannel = Channel.Pin()) { if (LockedChannel->IsChannelEnabled()) { RecordingParams->DataChannelsEnabledOverrideList.Add(LockedChannel->GetId().ToString()); } } return true; })
190 Возвращает RecordingParams
```

<a id="sym-120679"></a>

## FChaosVDRecordingControls::BuildStartRecordingParamsInternal::__anon28efac1e0102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 178 · function

```
FChaosVDRecordingControls::BuildStartRecordingParamsInternal::__anon28efac1e0102(const TWeakPtr< Chaos::VisualDebugger::FChaosVDOptionalDataChannel>& Channel)
```

Лямбда AST · строки 178–187

```
177 Захват лямбды — [&RecordingParams]
179 Если (TSharedPtr< Chaos::VisualDebugger::FChaosVDOptionalDataChannel> LockedChannel = Channel.Pin())
181   Если (LockedChannel->IsChannelEnabled())
183     Вызывает RecordingParams->DataChannelsEnabledOverrideList.Add(LockedChannel->GetId().ToString())
186 Возвращает true
```

<a id="sym-120680"></a>

## FChaosVDRecordingControls::SendStartRecordingCommandInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 193 · function

```
void FChaosVDRecordingControls::SendStartRecordingCommandInternal(const FMessageAddress & InAddress,TUniquePtr<UE::TraceBasedDebuggers::FStartRecordingCommandMessage> InStartRecordingCommand)
```

AST · строки 193–201

```
196 Если (const TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> SessionsManager = RemoteSessionManagerWeakPtr.Pin())
198   Объявляет — const FChaosVDStartRecordingCommandMessage* StartRecordingCommand = static_cast<FChaosVDStartRecordingCommandMessage*>(InStartRecordingCommand.Get());
199   Вызывает SessionsManager->SendCommand(InAddress, *StartRecordingCommand)
```

<a id="sym-120681"></a>

## FChaosVDRecordingControls::SendStopRecordingCommandInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 203 · function

```
void FChaosVDRecordingControls::SendStopRecordingCommandInternal(const FMessageAddress & InAddress)
```

AST · строки 203–209

```
205 Если (const TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> SessionsManager = RemoteSessionManagerWeakPtr.Pin())
207   Вызывает SessionsManager->SendCommand(InAddress, FChaosVDStopRecordingCommandMessage{})
```

<a id="sym-120682"></a>

## FChaosVDRecordingControls::IsRecordingAvailableForSessionInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 211 · function

```
bool FChaosVDRecordingControls::IsRecordingAvailableForSessionInternal(const TSharedRef<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo) const
```

AST · строки 211–222

```
214 Если (EnumHasAnyFlags(InSessionInfo->GetSessionTypeAttributes(), UE::TraceBasedDebuggers::ERemoteSessionAttributes::IsMultiSessionWrapper))
216   Объявляет — TSharedPtr<UE::TraceBasedDebuggers::FMultiSessionInfo> AsMultiSessionInfo = StaticCastSharedPtr<UE::TraceBasedDebuggers::FMultiSessionInfo>(InSessionInfo.ToSharedPtr());
218   Возвращает CanSelectMultiSessionTarget(InSessionInfo)
221 Возвращает true
```

<a id="sym-120683"></a>

## FChaosVDRecordingControls::OnToggleRecordingStateInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 224 · function

```
void FChaosVDRecordingControls::OnToggleRecordingStateInternal(const TSharedRef<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

AST · строки 224–234

```
226 Если (EnumHasAnyFlags(InSessionInfo->GetSessionTypeAttributes(), UE::TraceBasedDebuggers::ERemoteSessionAttributes::IsMultiSessionWrapper))
228   Вызывает ToggleMultiSessionSessionRecordingState(StaticCastSharedPtr<UE::TraceBasedDebuggers::FMultiSessionInfo>(InSessionInfo.ToSharedPtr()).ToSharedRef())
230 Иначе
232   Вызывает ToggleSingleSessionRecordingState(InSessionInfo)
```

<a id="sym-120684"></a>

## FChaosVDRecordingControls::CloseSessionByRemoteSessionIDInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 236 · function

```
void FChaosVDRecordingControls::CloseSessionByRemoteSessionIDInternal(const FGuid & InSessionId)
```

AST · строки 236–242

```
238 Если (const TSharedPtr<SChaosVDMainTab> MainTab = MainTabWeakPtr.Pin())
240   Вызывает MainTab->GetChaosVDEngineInstance()->CloseSessionByRemoteSessionID(InSessionId)
```

<a id="sym-120685"></a>

## FChaosVDRecordingControls::GetCurrentSessionDescriptorInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 244 · function

```
const UE::TraceBasedDebuggers::FTraceSessionDescriptor & FChaosVDRecordingControls::GetCurrentSessionDescriptorInternal()
```

Границы Ctags · строки 244–253

```
246 Если (const TSharedPtr<SChaosVDMainTab> MainTab = MainTabWeakPtr.Pin())
248   Возвращает MainTab->GetChaosVDEngineInstance()->GetTraceSessionDescriptors().Last()
251 Объявляет — static UE::TraceBasedDebuggers::FTraceSessionDescriptor InvalidDescriptor;
252 Возвращает InvalidDescriptor
```

<a id="sym-120686"></a>

## FChaosVDRecordingControls::GenerateAdvancedRecordOptionsButton

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 255 · function

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateAdvancedRecordOptionsButton()
```

AST · строки 255–264

```
257 Возвращает SNew(SComboButton) .ContentPadding(FMargin(6.0f, 0.0f)) .IsEnabled_Raw(this, &FChaosVDRecordingControls::IsRecordingToggleButtonEnabled) // This button needs to follow the enabled condition of the recording button .MenuPlacement(MenuPlacement_AboveAnchor).ComboButtonStyle(&FAppStyle::Get() .GetWidgetStyle<FComboButtonStyle>("ComboButton")) .OnGetMenuContent(this, &FChaosVDRecordingControls::GenerateAdvancedRecordOptionsMenu) .HasDownArrow(true)
```

<a id="sym-120687"></a>

## FChaosVDRecordingControls::GenerateAdvancedRecordOptionsMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 266 · function

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateAdvancedRecordOptionsMenu()
```

AST · строки 266–313

```
268 Объявляет — using namespace Chaos::VisualDebugger;
270 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
272 Объявляет — constexpr bool bSearchable = true;
273 Объявляет — constexpr bool bNoIndent = true;
275 Вызывает MenuBuilder.BeginSection("CVDRecordingWidget", LOCTEXT("CVDAdvancedRecordingMenu", "Advanced"))
278 Объявляет — FUIAction AutoStartPlaybackUIAction;
279 Записывает в AutoStartPlaybackUIAction.ExecuteAction значение FExecuteAction::CreateSP(this, &FChaosVDRecordingControls::ToggleAutoStartPlayback)
280 Записывает в AutoStartPlaybackUIAction.GetActionCheckState значение FGetActionCheckState::CreateStatic(&FUIAction::IsActionCheckedPassthrough, FIsActionChecked::CreateSP(this, &FChaosVDRecordingControls::IsAutoStartPlaybackEnabled))
282 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoStartPlaybackLabel", "Auto Start Playback"), LOCTEXT("AutoStartPlaybackToolTip", "If set to true, playback will start automatically as soon the recording is started and the connection is successfully established"), FSlateIcon(), AutoStartPlaybackUIAction, NAME_None, EUserInterfaceActionType::ToggleButton)
290 Объявляет — FUIAction SaveToDiskUIAction;
291 Записывает в SaveToDiskUIAction.ExecuteAction значение FExecuteAction::CreateSP(this, &FChaosVDRecordingControls::ToggleSaveTracesToDisk)
292 Записывает в SaveToDiskUIAction.GetActionCheckState значение FGetActionCheckState::CreateStatic(&FUIAction::IsActionCheckedPassthrough, FIsActionChecked::CreateSP(this, &FChaosVDRecordingControls::IsSaveTracesToDiskEnabled))
294 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoSaveToDiskLabel", "Save Recorded Data to Disk"), LOCTEXT("AutoSaveToDiskToolTip", "If set to true, any recorded data for the session will be saved automatically as soon it is recorded."), FSlateIcon(), SaveToDiskUIAction, NAME_None, EUserInterfaceActionType::ToggleButton)
301 Вызывает MenuBuilder.AddSeparator()
303 Вызывает MenuBuilder.AddWidget( GenerateLoadingModeSelector(), LOCTEXT("LoadingModeLabel", "Loading Mode"), bSearchable, bNoIndent, LOCTEXT("LoadingModeLabelTooltip", "Alters if the newly recorded data should unload previous loaded data (Single Source), or just add to it (Multi Source)"))
310 Вызывает MenuBuilder.EndSection()
312 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-120688"></a>

## FChaosVDRecordingControls::GenerateDataChannelsButton

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 315 · function

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateDataChannelsButton()
```

AST · строки 315–336

```
317 Возвращает SNew(SComboButton) .ContentPadding(FMargin(6.0f, 0.0f)) .IsEnabled_Raw(this, &FChaosVDRecordingControls::HasDataChannelsSupport) .MenuPlacement(MenuPlacement_AboveAnchor).ComboButtonStyle(&FAppStyle::Get() .GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &FChaosVDRecordingControls::GenerateDataChannelsMenu) .HasDownArrow(true) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("DataChannelsButton", "Data Channels")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DialogButtonText")) ] ]
```

<a id="sym-120689"></a>

## FChaosVDRecordingControls::GenerateLoadingModeSelector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 338 · function

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateLoadingModeSelector()
```

AST · строки 338–355

```
340 Объявляет — TAttribute<int32> GetCurrentValueAttribute;
341 Вызывает GetCurrentValueAttribute.BindSPLambda(this, [this]() { return static_cast<int32>(CurrentLoadingMode); })
346 Объявляет — SEnumComboBox::FOnEnumSelectionChanged EnumValueChangedDelegate = SEnumComboBox::FOnEnumSelectionChanged::CreateSPLambda(this, [this](int32 NewValue, ESelectInfo::Type SelectionType) { CurrentLoadingMode = static_cast<EChaosVDLoadRecordedDataMode>(NewValue); });
351 Возвращает SNew(SEnumComboBox, StaticEnum<EChaosVDLoadRecordedDataMode>()) .IsEnabled_Raw(this, &FChaosVDRecordingControls::CanChangeLoadingMode) .CurrentValue(GetCurrentValueAttribute) .OnEnumSelectionChanged(EnumValueChangedDelegate)
```

<a id="sym-120690"></a>

## FChaosVDRecordingControls::GenerateLoadingModeSelector::__anon28efac1e0202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 342 · function

```
FChaosVDRecordingControls::GenerateLoadingModeSelector::__anon28efac1e0202()
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [this]
343 Возвращает static_cast<int32>(CurrentLoadingMode)
```

<a id="sym-120691"></a>

## FChaosVDRecordingControls::GenerateLoadingModeSelector::__anon28efac1e0302

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 347 · function

```
FChaosVDRecordingControls::GenerateLoadingModeSelector::__anon28efac1e0302(int32 NewValue, ESelectInfo::Type SelectionType)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [this]
348 Записывает в CurrentLoadingMode значение static_cast<EChaosVDLoadRecordedDataMode>(NewValue)
```

<a id="sym-120692"></a>

## FChaosVDRecordingControls::GenerateDataChannelsMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 357 · function

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateDataChannelsMenu()
```

AST · строки 357–383

```
359 Объявляет — using namespace UE::TraceBasedDebuggers;
361 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
363 Вызывает MenuBuilder.BeginSection("CVDRecordingWidget", LOCTEXT("CVDRecordingMenuChannels", "Data Channels"))
365 Если (const FChaosVDSessionData* SessionData = GetChaosDataForCurrentSession())
367   Перебор — for (const TPair<FString, FChaosVDDataChannelState>& DataChannelStateWithName : SessionData->DataChannelsStatesByName)
369     Объявляет — FText ChannelNamesAsText = FText::AsCultureInvariant(DataChannelStateWithName.Key);
370     Вызывает MenuBuilder.AddMenuEntry( ChannelNamesAsText, FText::Format(LOCTEXT("ChannelDesc", "Enable/disable the {0} channel"), ChannelNamesAsText), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &FChaosVDRecordingControls::ToggleChannelEnabledState, DataChannelStateWithName.Key), FCanExecuteAction::CreateSP(this, &FChaosVDRecordingControls::CanChangeChannelEnabledState, DataChannelStateWithName.Key), FIsActionChecked::CreateSP(this, &FChaosVDRecordingControls::IsChannelEnabled, DataChannelStateWithName.Key)), NAME_None, EUserInterfaceActionType::ToggleButton)
380 Вызывает MenuBuilder.EndSection()
382 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-120693"></a>

## FChaosVDRecordingControls::ToggleChannelEnabledState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 385 · function

```
void FChaosVDRecordingControls::ToggleChannelEnabledState(FString ChannelName)
```

AST · строки 385–404

```
387 Объявляет — using namespace UE::TraceBasedDebuggers;
388 Объявляет — const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager();
389 Объявляет — const TSharedPtr<FSessionInfo> SessionInfo = GetCurrentSessionInfo();
390 Если (RemoteSessionManager && SessionInfo)
392   Если (FChaosVDSessionData* ChaosData = SessionInfo->GetDebuggerData<FChaosVDSessionData>())
394     Если (FChaosVDDataChannelState* ChannelState = ChaosData->DataChannelsStatesByName.Find(ChannelName))
396       Записывает в ChannelState->bWaitingUpdatedState значение true
397       Вызывает RemoteSessionManager->SendCommand(SessionInfo->Address, FChaosVDChannelStateChangeCommandMessage { FChaosVDDataChannelState{.ChannelName = ChannelState->ChannelName, .bIsEnabled = !ChannelState->bIsEnabled} })
```

<a id="sym-120694"></a>

## FChaosVDRecordingControls::IsChannelEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 406 · function

```
bool FChaosVDRecordingControls::IsChannelEnabled(FString ChannelName)
```

AST · строки 406–418

```
408 Объявляет — using namespace UE::TraceBasedDebuggers;
409 Если (const FChaosVDSessionData* ChaosData = GetChaosDataForCurrentSession())
411   Если (const FChaosVDDataChannelState* ChannelState = ChaosData->DataChannelsStatesByName.Find(ChannelName))
413     Возвращает ChannelState->bIsEnabled
417 Возвращает false
```

<a id="sym-120695"></a>

## FChaosVDRecordingControls::CanChangeChannelEnabledState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 420 · function

```
bool FChaosVDRecordingControls::CanChangeChannelEnabledState(FString ChannelName)
```

AST · строки 420–432

```
422 Объявляет — using namespace UE::TraceBasedDebuggers;
423 Если (const FChaosVDSessionData* ChaosData = GetChaosDataForCurrentSession())
425   Если (const FChaosVDDataChannelState* ChannelState = ChaosData->DataChannelsStatesByName.Find(ChannelName))
427     Возвращает ChannelState->bCanChangeChannelState && !ChannelState->bWaitingUpdatedState
431 Возвращает false
```

<a id="sym-120696"></a>

## FChaosVDRecordingControls::GenerateCustomTargetsMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 434 · function

```
void FChaosVDRecordingControls::GenerateCustomTargetsMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 434–460

```
436 Объявляет — using namespace UE::TraceBasedDebuggers;
437 Если (const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
439   Вызывает RemoteSessionManager->EnumerateActiveSessions([this, &MenuBuilder](const TSharedRef<FSessionInfo>& InSessionInfoRef) { if (EnumHasAnyFlags(InSessionInfoRef->GetSessionTypeAttributes(), ERemoteSessionAttributes::IsMultiSessionWrapper)) { return true; } const FText SessionNameAsText = FText::AsCultureInvariant(InSessionInfoRef->SessionName); MenuBuilder.AddMenuEntry( SessionNameAsText, FText::Format(LOCTEXT("MultiTargetItemTooltip", "Select {0} session as one of the current targets"), SessionNameAsText), GetIconForSession(InSessionInfoRef->InstanceId), FUIAction( FExecuteAction::CreateSP(this, &FChaosVDRecordingControls::ToggleSessionSelectionInCustomTarget, InSessionInfoRef->InstanceId), FCanExecuteAction::CreateSP(this, &FChaosVDRecordingControls::CanSelectInCustomTarget, InSessionInfoRef->InstanceId), FIsActionChecked::CreateSP(this, &FChaosVDRecordingControls::IsSessionPartOfCustomTargetSelection, InSessionInfoRef->InstanceId)), NAME_None, EUserInterfaceActionType::ToggleButton); return true; })
```

<a id="sym-120697"></a>

## FChaosVDRecordingControls::GenerateCustomTargetsMenu::__anon28efac1e0402

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 440 · function

```
FChaosVDRecordingControls::GenerateCustomTargetsMenu::__anon28efac1e0402(const TSharedRef<FSessionInfo>& InSessionInfoRef)
```

Лямбда AST · строки 440–458

```
439 Захват лямбды — [this, &MenuBuilder]
441 Если (EnumHasAnyFlags(InSessionInfoRef->GetSessionTypeAttributes(), ERemoteSessionAttributes::IsMultiSessionWrapper))
443   Возвращает true
446 Объявляет — const FText SessionNameAsText = FText::AsCultureInvariant(InSessionInfoRef->SessionName);
447 Вызывает MenuBuilder.AddMenuEntry( SessionNameAsText, FText::Format(LOCTEXT("MultiTargetItemTooltip", "Select {0} session as one of the current targets"), SessionNameAsText), GetIconForSession(InSessionInfoRef->InstanceId), FUIAction( FExecuteAction::CreateSP(this, &FChaosVDRecordingControls::ToggleSessionSelectionInCustomTarget, InSessionInfoRef->InstanceId), FCanExecuteAction::CreateSP(this, &FChaosVDRecordingControls::CanSelectInCustomTarget, InSessionInfoRef->InstanceId), FIsActionChecked::CreateSP(this, &FChaosVDRecordingControls::IsSessionPartOfCustomTargetSelection, InSessionInfoRef->InstanceId)), NAME_None, EUserInterfaceActionType::ToggleButton)
457 Возвращает true
```

<a id="sym-120698"></a>

## FChaosVDRecordingControls::IsSessionPartOfCustomTargetSelection

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 462 · function

```
bool FChaosVDRecordingControls::IsSessionPartOfCustomTargetSelection(FGuid SessionGuid)
```

AST · строки 462–474

```
464 Объявляет — using namespace UE::TraceBasedDebuggers;
465 Если (const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
467   Если (TSharedPtr<FMultiSessionInfo> CustomSessionTarget = StaticCastSharedPtr<FMultiSessionInfo>(RemoteSessionManager->GetSessionInfo(FRemoteSessionsManager::CustomSessionsWrapperGUID).Pin()))
469     Возвращает CustomSessionTarget->InnerSessionsByInstanceID.Find(SessionGuid) != nullptr
473 Возвращает false
```

<a id="sym-120699"></a>

## FChaosVDRecordingControls::ToggleSessionSelectionInCustomTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 476 · function

```
void FChaosVDRecordingControls::ToggleSessionSelectionInCustomTarget(FGuid SessionGuid)
```

AST · строки 476–495

```
478 Объявляет — using namespace UE::TraceBasedDebuggers;
479 Если (const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
481   Если (TSharedPtr<FMultiSessionInfo> CustomSessionTarget = StaticCastSharedPtr<FMultiSessionInfo>(RemoteSessionManager->GetSessionInfo(FRemoteSessionsManager::CustomSessionsWrapperGUID).Pin()))
483     Если (CustomSessionTarget->InnerSessionsByInstanceID.Find(SessionGuid) != nullptr)
485       Вызывает CustomSessionTarget->InnerSessionsByInstanceID.Remove(SessionGuid)
487     Иначе
489       Вызывает CustomSessionTarget->InnerSessionsByInstanceID.Add(SessionGuid, RemoteSessionManager->GetSessionInfo(SessionGuid))
492     Вызывает SelectTargetSession(FRemoteSessionsManager::CustomSessionsWrapperGUID)
```

<a id="sym-120700"></a>

## FChaosVDRecordingControls::CanSelectInCustomTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 497 · function

```
bool FChaosVDRecordingControls::CanSelectInCustomTarget(FGuid SessionGuid) const
```

AST · строки 497–509

```
499 Объявляет — using namespace UE::TraceBasedDebuggers;
500 Если (const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
502   Если (const TSharedPtr<FSessionInfo> CustomSessionTarget = RemoteSessionManager->GetSessionInfo(SessionGuid).Pin())
504     Возвращает CustomSessionTarget->ReadyState == ERemoteSessionReadyState::Ready
508 Возвращает false
```

<a id="sym-120701"></a>

## FChaosVDRecordingControls::CanSelectMultiSessionTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 511 · function

```
bool FChaosVDRecordingControls::CanSelectMultiSessionTarget(FGuid SessionGuid) const
```

AST · строки 511–523

```
513 Объявляет — using namespace UE::TraceBasedDebuggers;
514 Если (const TSharedPtr<FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
516   Если (const TSharedPtr<FSessionInfo> CustomSessionTarget = RemoteSessionManager->GetSessionInfo(SessionGuid).Pin())
518     Возвращает CanSelectMultiSessionTarget(CustomSessionTarget.ToSharedRef())
522 Возвращает false
```

<a id="sym-120702"></a>

## FChaosVDRecordingControls::CanSelectMultiSessionTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 525 · function

```
bool FChaosVDRecordingControls::CanSelectMultiSessionTarget(const TSharedRef<UE::TraceBasedDebuggers::FSessionInfo> & SessionInfoRef) const
```

AST · строки 525–535

```
527 Объявляет — using namespace UE::TraceBasedDebuggers;
528 Если (EnumHasAnyFlags(SessionInfoRef->GetSessionTypeAttributes(), ERemoteSessionAttributes::IsMultiSessionWrapper))
530   Объявляет — const TSharedRef<FMultiSessionInfo> AsMultiSessionInfo = StaticCastSharedRef<FMultiSessionInfo>(SessionInfoRef);
531   Возвращает !AsMultiSessionInfo->InnerSessionsByInstanceID.IsEmpty()
534 Возвращает false
```

<a id="sym-120703"></a>

## FChaosVDRecordingControls::ToggleAutoStartPlayback

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 537 · function

```
void FChaosVDRecordingControls::ToggleAutoStartPlayback()
```

AST · строки 537–546

```
539 Если (UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
541   Объявляет — FProperty* AutoStartProperty = FindFieldChecked<FProperty>(UChaosVDGeneralSettings::StaticClass(), "bAutoStartLiveSessionsPlayback");
542   Вызывает Settings->PreEditChange(AutoStartProperty)
543   Записывает в Settings->bAutoStartLiveSessionsPlayback значение !Settings->bAutoStartLiveSessionsPlayback
544   Вызывает Settings->PostEditChange()
```

<a id="sym-120704"></a>

## FChaosVDRecordingControls::IsAutoStartPlaybackEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 548 · function

```
bool FChaosVDRecordingControls::IsAutoStartPlaybackEnabled() const
```

AST · строки 548–552

```
550 Объявляет — const UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>();
551 Возвращает Settings ? Settings->bAutoStartLiveSessionsPlayback : false
```

<a id="sym-120705"></a>

## FChaosVDRecordingControls::ToggleSaveTracesToDisk

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 554 · function

```
void FChaosVDRecordingControls::ToggleSaveTracesToDisk()
```

AST · строки 554–563

```
556 Если (UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>())
558   Объявляет — FProperty* SaveToDiskProperty = FindFieldChecked<FProperty>(UChaosVDGeneralSettings::StaticClass(), "bSaveRecordingsToDisk");
559   Вызывает Settings->PreEditChange(SaveToDiskProperty)
560   Записывает в Settings->bSaveRecordingsToDisk значение !Settings->bSaveRecordingsToDisk
561   Вызывает Settings->PostEditChange()
```

<a id="sym-120706"></a>

## FChaosVDRecordingControls::IsSaveTracesToDiskEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 565 · function

```
bool FChaosVDRecordingControls::IsSaveTracesToDiskEnabled()
```

AST · строки 565–569

```
567 Объявляет — const UChaosVDGeneralSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDGeneralSettings>();
568 Возвращает Settings ? Settings->bSaveRecordingsToDisk : false
```

<a id="sym-120707"></a>

## FChaosVDRecordingControls::GetChaosDataForCurrentSession

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 571 · function

```
FChaosVDSessionData * FChaosVDRecordingControls::GetChaosDataForCurrentSession() const
```

AST · строки 571–578

```
573 Если (const TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> SessionInfo = GetCurrentSessionInfo())
575   Возвращает SessionInfo->GetDebuggerData<FChaosVDSessionData>()
577 Возвращает nullptr
```

<a id="sym-120708"></a>

## FChaosVDRecordingControls::HasDataChannelsSupport

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 580 · function

```
bool FChaosVDRecordingControls::HasDataChannelsSupport() const
```

AST · строки 580–587

```
582 Если (const FChaosVDSessionData* SessionData = GetChaosDataForCurrentSession())
584   Возвращает !SessionData->DataChannelsStatesByName.IsEmpty()
586 Возвращает false
```

<a id="sym-120709"></a>

## FChaosVDRecordingControls::CanChangeLoadingMode

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 589 · function

```
bool FChaosVDRecordingControls::CanChangeLoadingMode() const
```

AST · строки 589–607

```
591 Объявляет — using namespace UE::TraceBasedDebuggers;
592 Если (const TSharedPtr<FSessionInfo> CurrentSession = GetCurrentSessionInfo())
595   Если (EnumHasAnyFlags(CurrentSession->GetSessionTypeAttributes(), ERemoteSessionAttributes::IsMultiSessionWrapper))
597     Возвращает false
599   Иначе
599     Если (const TSharedPtr<SChaosVDMainTab> MainTabSharedPtr = MainTabWeakPtr.Pin())
602       Возвращает !MainTabSharedPtr->GetChaosVDEngineInstance()->GetTraceSessionDescriptors().IsEmpty()
606 Возвращает false
```

<a id="sym-120710"></a>

## FChaosVDRecordingControls::ToggleMultiSessionSessionRecordingState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 609 · function

```
void FChaosVDRecordingControls::ToggleMultiSessionSessionRecordingState(const TSharedRef<UE::TraceBasedDebuggers::FMultiSessionInfo> & InSessionInfoRef)
```

AST · строки 609–630

```
611 Объявляет — const TSharedPtr<SChaosVDMainTab> MainTabSharedPtr = MainTabWeakPtr.Pin();
612 Если (!ensure(MainTabSharedPtr))
614   Завершает вызов без значения
617 Объявляет — bool bNewRecordingState = !IsRecording();
619 Если (bNewRecordingState)
621   Записывает в CurrentLoadingMode значение EChaosVDLoadRecordedDataMode::MultiSource
622   Вызывает MainTabSharedPtr->GetChaosVDEngineInstance()->CloseActiveTraceSessions()
625 Вызывает InSessionInfoRef->EnumerateInnerSessions([this, bNewRecordingState](const TSharedRef<UE::TraceBasedDebuggers::FSessionInfo>& InInnerSessionRef) { SetSessionRecordingState(bNewRecordingState, InInnerSessionRef); return true; })
```

<a id="sym-120711"></a>

## FChaosVDRecordingControls::ToggleMultiSessionSessionRecordingState::__anon28efac1e0502

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.cpp, строка 626 · function

```
FChaosVDRecordingControls::ToggleMultiSessionSessionRecordingState::__anon28efac1e0502(const TSharedRef<UE::TraceBasedDebuggers::FSessionInfo>& InInnerSessionRef)
```

Лямбда AST · строки 626–629

```
625 Захват лямбды — [this, bNewRecordingState]
627 Вызывает SetSessionRecordingState(bNewRecordingState, InInnerSessionRef)
628 Возвращает true
```

<a id="sym-120712"></a>

## FChaosVDRecordingControls::FChaosVDRecordingControls

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 28 · prototype

```
FChaosVDRecordingControls::FChaosVDRecordingControls(const TSharedRef<SChaosVDMainTab> & InMainTab,const TSharedRef<UE::TraceBasedDebuggers::FRemoteSessionsManager> & InRemoteSessionManager)
```

[Разбор связанной реализации](symbols-0121.md#sym-120670)

<a id="sym-120713"></a>

## FChaosVDRecordingControls::AddToMenuInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 32 · prototype

```
void FChaosVDRecordingControls::AddToMenuInternal(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0121.md#sym-120671)

Комментарий исходника

```
~ Begin FRecordingControls interface
```

<a id="sym-120714"></a>

## FChaosVDRecordingControls::OnGenerateTargetSessionSelectorInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 33 · prototype

```
void FChaosVDRecordingControls::OnGenerateTargetSessionSelectorInternal(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120672)

<a id="sym-120715"></a>

## FChaosVDRecordingControls::GetSaveDirPath

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 34 · prototype

```
FString FChaosVDRecordingControls::GetSaveDirPath() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120673)

<a id="sym-120716"></a>

## FChaosVDRecordingControls::GetMaxConnectionRetriesInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 36 · prototype

```
int32 FChaosVDRecordingControls::GetMaxConnectionRetriesInternal() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120674)

<a id="sym-120717"></a>

## FChaosVDRecordingControls::GetTransportModeOverrideForTargetTypeInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 37 · prototype

```
UE::TraceBasedDebuggers::ETraceTransportMode FChaosVDRecordingControls::GetTransportModeOverrideForTargetTypeInternal(EBuildTargetType InBuildTarget) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120675)

<a id="sym-120718"></a>

## FChaosVDRecordingControls::ConnectToLiveSession_RelayInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 39 · prototype

```
bool FChaosVDRecordingControls::ConnectToLiveSession_RelayInternal(const FGuid & InSessionId)
```

[Разбор связанной реализации](symbols-0121.md#sym-120676)

<a id="sym-120719"></a>

## FChaosVDRecordingControls::ConnectToLiveSession_DirectInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 40 · prototype

```
bool FChaosVDRecordingControls::ConnectToLiveSession_DirectInternal(const FGuid & InSessionId)
```

[Разбор связанной реализации](symbols-0121.md#sym-120677)

<a id="sym-120720"></a>

## FChaosVDRecordingControls::BuildStartRecordingParamsInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 42 · prototype

```
TNotNull<TUniquePtr<UE::TraceBasedDebuggers::FStartRecordingCommandMessage>> FChaosVDRecordingControls::BuildStartRecordingParamsInternal()
```

[Разбор связанной реализации](symbols-0121.md#sym-120678)

<a id="sym-120721"></a>

## FChaosVDRecordingControls::SendStartRecordingCommandInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 43 · prototype

```
void FChaosVDRecordingControls::SendStartRecordingCommandInternal(const FMessageAddress & InAddress,TUniquePtr<UE::TraceBasedDebuggers::FStartRecordingCommandMessage> InStartRecordingCommand)
```

[Разбор связанной реализации](symbols-0121.md#sym-120680)

<a id="sym-120722"></a>

## FChaosVDRecordingControls::SendStopRecordingCommandInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 44 · prototype

```
void FChaosVDRecordingControls::SendStopRecordingCommandInternal(const FMessageAddress & InAddress)
```

[Разбор связанной реализации](symbols-0121.md#sym-120681)

<a id="sym-120723"></a>

## FChaosVDRecordingControls::IsRecordingAvailableForSessionInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 46 · prototype

```
bool FChaosVDRecordingControls::IsRecordingAvailableForSessionInternal(const TSharedRef<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120682)

<a id="sym-120724"></a>

## FChaosVDRecordingControls::OnToggleRecordingStateInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 47 · prototype

```
void FChaosVDRecordingControls::OnToggleRecordingStateInternal(const TSharedRef<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

[Разбор связанной реализации](symbols-0121.md#sym-120683)

<a id="sym-120725"></a>

## FChaosVDRecordingControls::CloseSessionByRemoteSessionIDInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 49 · prototype

```
void FChaosVDRecordingControls::CloseSessionByRemoteSessionIDInternal(const FGuid & InSessionId)
```

[Разбор связанной реализации](symbols-0121.md#sym-120684)

<a id="sym-120726"></a>

## FChaosVDRecordingControls::GetCurrentSessionDescriptorInternal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 51 · prototype

```
const UE::TraceBasedDebuggers::FTraceSessionDescriptor & FChaosVDRecordingControls::GetCurrentSessionDescriptorInternal()
```

[Разбор связанной реализации](symbols-0121.md#sym-120685)

<a id="sym-120727"></a>

## FChaosVDRecordingControls::GenerateDataChannelsMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 54 · prototype

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateDataChannelsMenu()
```

[Разбор связанной реализации](symbols-0121.md#sym-120692)

<a id="sym-120728"></a>

## FChaosVDRecordingControls::GenerateDataChannelsButton

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 55 · prototype

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateDataChannelsButton()
```

[Разбор связанной реализации](symbols-0121.md#sym-120688)

<a id="sym-120729"></a>

## FChaosVDRecordingControls::GenerateLoadingModeSelector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 56 · prototype

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateLoadingModeSelector()
```

[Разбор связанной реализации](symbols-0121.md#sym-120689)

<a id="sym-120730"></a>

## FChaosVDRecordingControls::GenerateAdvancedRecordOptionsButton

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 57 · prototype

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateAdvancedRecordOptionsButton()
```

[Разбор связанной реализации](symbols-0121.md#sym-120686)

<a id="sym-120731"></a>

## FChaosVDRecordingControls::GenerateAdvancedRecordOptionsMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 58 · prototype

```
TSharedRef<SWidget> FChaosVDRecordingControls::GenerateAdvancedRecordOptionsMenu()
```

[Разбор связанной реализации](symbols-0121.md#sym-120687)

<a id="sym-120732"></a>

## FChaosVDRecordingControls::ToggleChannelEnabledState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 60 · prototype

```
void FChaosVDRecordingControls::ToggleChannelEnabledState(FString ChannelName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120693)

<a id="sym-120733"></a>

## FChaosVDRecordingControls::IsChannelEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 61 · prototype

```
bool FChaosVDRecordingControls::IsChannelEnabled(FString ChannelName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120694)

<a id="sym-120734"></a>

## FChaosVDRecordingControls::CanChangeChannelEnabledState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 62 · prototype

```
bool FChaosVDRecordingControls::CanChangeChannelEnabledState(FString ChannelName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120695)

<a id="sym-120735"></a>

## FChaosVDRecordingControls::GenerateCustomTargetsMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 64 · prototype

```
void FChaosVDRecordingControls::GenerateCustomTargetsMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0121.md#sym-120696)

<a id="sym-120736"></a>

## FChaosVDRecordingControls::IsSessionPartOfCustomTargetSelection

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 66 · prototype

```
bool FChaosVDRecordingControls::IsSessionPartOfCustomTargetSelection(FGuid SessionGuid)
```

[Разбор связанной реализации](symbols-0121.md#sym-120698)

<a id="sym-120737"></a>

## FChaosVDRecordingControls::ToggleSessionSelectionInCustomTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 67 · prototype

```
void FChaosVDRecordingControls::ToggleSessionSelectionInCustomTarget(FGuid SessionGuid)
```

[Разбор связанной реализации](symbols-0121.md#sym-120699)

<a id="sym-120738"></a>

## FChaosVDRecordingControls::CanSelectInCustomTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 68 · prototype

```
bool FChaosVDRecordingControls::CanSelectInCustomTarget(FGuid SessionGuid) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120700)

<a id="sym-120739"></a>

## FChaosVDRecordingControls::CanSelectMultiSessionTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 70 · prototype

```
bool FChaosVDRecordingControls::CanSelectMultiSessionTarget(FGuid SessionGuid) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120701)

<a id="sym-120740"></a>

## FChaosVDRecordingControls::CanSelectMultiSessionTarget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 71 · prototype

```
bool FChaosVDRecordingControls::CanSelectMultiSessionTarget(const TSharedRef<UE::TraceBasedDebuggers::FSessionInfo> & SessionInfoRef) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120702)

<a id="sym-120741"></a>

## FChaosVDRecordingControls::ToggleAutoStartPlayback

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 73 · prototype

```
void FChaosVDRecordingControls::ToggleAutoStartPlayback()
```

[Разбор связанной реализации](symbols-0121.md#sym-120703)

<a id="sym-120742"></a>

## FChaosVDRecordingControls::IsAutoStartPlaybackEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 74 · prototype

```
bool FChaosVDRecordingControls::IsAutoStartPlaybackEnabled() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120704)

<a id="sym-120743"></a>

## FChaosVDRecordingControls::ToggleSaveTracesToDisk

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 75 · prototype

```
void FChaosVDRecordingControls::ToggleSaveTracesToDisk()
```

[Разбор связанной реализации](symbols-0121.md#sym-120705)

<a id="sym-120744"></a>

## FChaosVDRecordingControls::IsSaveTracesToDiskEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 76 · prototype

```
bool FChaosVDRecordingControls::IsSaveTracesToDiskEnabled()
```

[Разбор связанной реализации](symbols-0121.md#sym-120706)

<a id="sym-120745"></a>

## FChaosVDRecordingControls::GetChaosDataForCurrentSession

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 78 · prototype

```
FChaosVDSessionData * FChaosVDRecordingControls::GetChaosDataForCurrentSession() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120707)

<a id="sym-120746"></a>

## FChaosVDRecordingControls::HasDataChannelsSupport

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 80 · prototype

```
bool FChaosVDRecordingControls::HasDataChannelsSupport() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120708)

<a id="sym-120747"></a>

## FChaosVDRecordingControls::CanChangeLoadingMode

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 82 · prototype

```
bool FChaosVDRecordingControls::CanChangeLoadingMode() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120709)

<a id="sym-120748"></a>

## FChaosVDRecordingControls::ToggleMultiSessionSessionRecordingState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/ChaosVDRecordingControls.h, строка 84 · prototype

```
void FChaosVDRecordingControls::ToggleMultiSessionSessionRecordingState(const TSharedRef<UE::TraceBasedDebuggers::FMultiSessionInfo> & InSessionInfoRef)
```

[Разбор связанной реализации](symbols-0121.md#sym-120710)

<a id="sym-120749"></a>

## SChaosBrowseTraceFileSourceModal::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 18 · function

```
void SChaosBrowseTraceFileSourceModal::Construct(const FArguments & InArgs)
```

AST · строки 18–104

```
20 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SChaosVDBrowseFileModal_Title", "Open CVD file")) .SupportsMinimize(false) .SupportsMaximize(false) .UserResizeBorder(0) .ClientSize(FVector2D(350, 140)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5.0f, 10.0f, 5.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("OpenFileModalInnerTitle", "Select a folder and mode")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) ] ] +SVerticalBox::Slot() .Padding(5.0f, 0.0f, 5.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("OpenFromFileMode", "Loading Mode")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ GenerateConnectionModeWidget().ToSharedRef() ] ] +SVerticalBox::Slot() .Padding(5.0f, 0.0f, 5.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("OpenFromFileFolder", "Folder")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ GenerateSourceFolderWidget().ToSharedRef() ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(5) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OpenSelectedLocation", "Open Folder")) .OnClicked(this, &SChaosBrowseTraceFileSourceModal::OnOpenButtonClick) ] ])
```

<a id="sym-120750"></a>

## SChaosBrowseTraceFileSourceModal::GenerateConnectionModeWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 106 · function

```
TSharedPtr<SWidget> SChaosBrowseTraceFileSourceModal::GenerateConnectionModeWidget()
```

AST · строки 106–123

```
108 Объявляет — TAttribute<int32> GetCurrentMode;
109 Вызывает GetCurrentMode.BindSPLambda(this, [this]() { return static_cast<int32>(LoadingMode); })
114 Объявляет — SEnumComboBox::FOnEnumSelectionChanged ValueChangedDelegate;
115 Вызывает ValueChangedDelegate.BindSPLambda(this, [this](int32 NewValue, ESelectInfo::Type) { LoadingMode = static_cast<EChaosVDLoadRecordedDataMode>(NewValue); })
120 Возвращает SNew(SEnumComboBox, StaticEnum<EChaosVDLoadRecordedDataMode>()) .CurrentValue(GetCurrentMode) .OnEnumSelectionChanged(ValueChangedDelegate)
```

<a id="sym-120751"></a>

## SChaosBrowseTraceFileSourceModal::GenerateConnectionModeWidget::__anon605ec8e50102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 110 · function

```
SChaosBrowseTraceFileSourceModal::GenerateConnectionModeWidget::__anon605ec8e50102()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [this]
111 Возвращает static_cast<int32>(LoadingMode)
```

<a id="sym-120752"></a>

## SChaosBrowseTraceFileSourceModal::GenerateConnectionModeWidget::__anon605ec8e50202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 116 · function

```
SChaosBrowseTraceFileSourceModal::GenerateConnectionModeWidget::__anon605ec8e50202(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this]
117 Записывает в LoadingMode значение static_cast<EChaosVDLoadRecordedDataMode>(NewValue)
```

<a id="sym-120753"></a>

## SChaosBrowseTraceFileSourceModal::GenerateSourceFolderWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 125 · function

```
TSharedPtr<SWidget> SChaosBrowseTraceFileSourceModal::GenerateSourceFolderWidget()
```

AST · строки 125–142

```
127 Объявляет — TAttribute<int32> GetCurrentMode;
128 Вызывает GetCurrentMode.BindSPLambda(this, [this]() { return static_cast<int32>(UserSelectedResponse); })
133 Объявляет — SEnumComboBox::FOnEnumSelectionChanged ValueChangedDelegate;
134 Вызывает ValueChangedDelegate.BindSPLambda(this, [this](int32 NewValue, ESelectInfo::Type) { UserSelectedResponse = static_cast<EChaosVDBrowseFileModalResponse>(NewValue); })
139 Возвращает SNew(SEnumComboBox, StaticEnum<EChaosVDBrowseFileModalResponse>()) .CurrentValue(GetCurrentMode) .OnEnumSelectionChanged(ValueChangedDelegate)
```

<a id="sym-120754"></a>

## SChaosBrowseTraceFileSourceModal::GenerateSourceFolderWidget::__anon605ec8e50302

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 129 · function

```
SChaosBrowseTraceFileSourceModal::GenerateSourceFolderWidget::__anon605ec8e50302()
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [this]
130 Возвращает static_cast<int32>(UserSelectedResponse)
```

<a id="sym-120755"></a>

## SChaosBrowseTraceFileSourceModal::GenerateSourceFolderWidget::__anon605ec8e50402

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 135 · function

```
SChaosBrowseTraceFileSourceModal::GenerateSourceFolderWidget::__anon605ec8e50402(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [this]
136 Записывает в UserSelectedResponse значение static_cast<EChaosVDBrowseFileModalResponse>(NewValue)
```

<a id="sym-120756"></a>

## SChaosBrowseTraceFileSourceModal::ShowModal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 144 · function

```
EChaosVDBrowseFileModalResponse SChaosBrowseTraceFileSourceModal::ShowModal()
```

AST · строки 144–149

```
146 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
148 Возвращает bUserClickedOpen ? UserSelectedResponse : EChaosVDBrowseFileModalResponse::Cancel
```

<a id="sym-120757"></a>

## SChaosBrowseTraceFileSourceModal::OnOpenButtonClick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 151 · function

```
FReply SChaosBrowseTraceFileSourceModal::OnOpenButtonClick()
```

AST · строки 151–156

```
153 Записывает в bUserClickedOpen значение true
154 Вызывает RequestDestroyWindow()
155 Возвращает FReply::Handled()
```

<a id="sym-120758"></a>

## SChaosBrowseTraceFileSourceModal::OnCancelButtonClick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.cpp, строка 158 · function

```
FReply SChaosBrowseTraceFileSourceModal::OnCancelButtonClick()
```

AST · строки 158–164

```
160 Записывает в UserSelectedResponse значение EChaosVDBrowseFileModalResponse::Cancel
161 Вызывает RequestDestroyWindow()
163 Возвращает FReply::Handled()
```

<a id="sym-120759"></a>

## SChaosBrowseTraceFileSourceModal::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.h, строка 35 · function

```
SChaosBrowseTraceFileSourceModal::SLATE_BEGIN_ARGS(SChaosBrowseTraceFileSourceModal)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-120760"></a>

## SChaosBrowseTraceFileSourceModal::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.h, строка 39 · prototype

```
SChaosBrowseTraceFileSourceModal::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-120761"></a>

## SChaosBrowseTraceFileSourceModal::ShowModal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.h, строка 45 · prototype

```
EChaosVDBrowseFileModalResponse SChaosBrowseTraceFileSourceModal::ShowModal()
```

[Разбор связанной реализации](symbols-0121.md#sym-120756)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-120762"></a>

## SChaosBrowseTraceFileSourceModal::GetSelectedLoadingMode

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.h, строка 48 · function

```
EChaosVDLoadRecordedDataMode SChaosBrowseTraceFileSourceModal::GetSelectedLoadingMode() const
```

AST · строки 48–51

```
50 Возвращает LoadingMode
```

<a id="sym-120763"></a>

## SChaosBrowseTraceFileSourceModal::GenerateConnectionModeWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.h, строка 55 · prototype

```
TSharedPtr<SWidget> SChaosBrowseTraceFileSourceModal::GenerateConnectionModeWidget()
```

[Разбор связанной реализации](symbols-0121.md#sym-120750)

<a id="sym-120764"></a>

## SChaosBrowseTraceFileSourceModal::GenerateSourceFolderWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.h, строка 56 · prototype

```
TSharedPtr<SWidget> SChaosBrowseTraceFileSourceModal::GenerateSourceFolderWidget()
```

[Разбор связанной реализации](symbols-0121.md#sym-120753)

<a id="sym-120765"></a>

## SChaosBrowseTraceFileSourceModal::OnOpenButtonClick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.h, строка 58 · prototype

```
FReply SChaosBrowseTraceFileSourceModal::OnOpenButtonClick()
```

[Разбор связанной реализации](symbols-0121.md#sym-120757)

<a id="sym-120766"></a>

## SChaosBrowseTraceFileSourceModal::OnCancelButtonClick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosBrowseTraceFileSourceModal.h, строка 59 · prototype

```
FReply SChaosBrowseTraceFileSourceModal::OnCancelButtonClick()
```

[Разбор связанной реализации](symbols-0121.md#sym-120758)

<a id="sym-120767"></a>

## FCVDIPv4Address::FCVDIPv4Address

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 55 · function

```
FCVDIPv4Address::FCVDIPv4Address(uint8 InA,uint8 InB,uint8 InC,uint8 InD)
```

Границы Ctags · строки 55–67

```
67 Пустое тело функции.
```

<a id="sym-120768"></a>

## FCVDIPv4Address::FCVDIPv4Address

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 74 · function

```
FCVDIPv4Address::FCVDIPv4Address(uint32 InValue)
```

AST · строки 74–76

```
75 Инициализирует — : Value(InValue)
76 Пустое тело функции.
```

<a id="sym-120769"></a>

## FCVDIPv4Address::ToString

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 78 · function

```
FString FCVDIPv4Address::ToString() const
```

AST · строки 78–78

```
78 Возвращает FString::Printf(TEXT("%i.%i.%i.%i"), A, B, C, D)
```

<a id="sym-120770"></a>

## SChaosVDBrowseSessionsModal::~SChaosVDBrowseSessionsModal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 81 · function

```
SChaosVDBrowseSessionsModal::~SChaosVDBrowseSessionsModal()
```

AST · строки 81–90

```
83 Если (FSlateApplication::IsInitialized())
85   Если (ModalTickHandle.IsValid())
87     Вызывает FSlateApplication::Get().GetOnModalLoopTickEvent().Remove(ModalTickHandle)
```

<a id="sym-120771"></a>

## SChaosVDBrowseSessionsModal::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 92 · function

```
void SChaosVDBrowseSessionsModal::Construct(const FArguments & InArgs)
```

AST · строки 92–213

```
94 Записывает в CurrentTraceStoreAddress значение TEXT("127.0.0.1")
96 Записывает в ConnectionMode значение EChaosVDLoadRecordedDataMode::SingleSource
98 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SChaosVDBrowseSessionsModal_Title", "Live Session Browser")) .SupportsMinimize(false) .SupportsMaximize(false) .UserResizeBorder(0) .ClientSize(FVector2D(450, 145)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(5) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("TraceStoreAddress", "Trace Store Address")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(TraceStoreAddressWidget, SEditableTextBox) .Text(FText::AsCultureInvariant(CurrentTraceStoreAddress)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) .OnTextCommitted_Raw(this, &SChaosVDBrowseSessionsModal::OnTraceStoreAddressUpdated) ] ] +SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SelectedLiveSession", "Selected Live Session")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(NamePickerWidget, SChaosVDNameListPicker) .OnNameSleceted_Raw(this, &SChaosVDBrowseSessionsModal::HandleSessionNameSelected) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LiveConnectionMode", "Connection Mode")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ GenerateConnectionModeWidget().ToSharedRef() ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("ConnectToSession", "Connect to Session")) .IsEnabled_Raw(this, &SChaosVDBrowseSessionsModal::CanOpenSession) .OnClicked(this, &SChaosVDBrowseSessionsModal::OnButtonClick, EAppReturnType::Ok) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SChaosVDBrowseSessionsModal::OnButtonClick, EAppReturnType::Cancel) ] ] ])
207 Вызывает UpdateCurrentSessionInfoMap()
209 Если (FSlateApplication::IsInitialized())
211   Записывает в ModalTickHandle значение FSlateApplication::Get().GetOnModalLoopTickEvent().AddRaw(this, &SChaosVDBrowseSessionsModal::ModalTick)
```

<a id="sym-120772"></a>

## SChaosVDBrowseSessionsModal::GenerateConnectionModeWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 215 · function

```
TSharedPtr<SWidget> SChaosVDBrowseSessionsModal::GenerateConnectionModeWidget()
```

AST · строки 215–232

```
217 Объявляет — TAttribute<int32> GetCurrentMode;
218 Вызывает GetCurrentMode.BindSPLambda(this, [this]() { return static_cast<int32>(ConnectionMode); })
223 Объявляет — SEnumComboBox::FOnEnumSelectionChanged ValueChangedDelegate;
224 Вызывает ValueChangedDelegate.BindSPLambda(this, [this](int32 NewValue, ESelectInfo::Type) { ConnectionMode = static_cast<EChaosVDLoadRecordedDataMode>(NewValue); })
229 Возвращает SNew(SEnumComboBox, StaticEnum<EChaosVDLoadRecordedDataMode>()) .CurrentValue(GetCurrentMode) .OnEnumSelectionChanged(ValueChangedDelegate)
```

<a id="sym-120773"></a>

## SChaosVDBrowseSessionsModal::GenerateConnectionModeWidget::__anon89fb85d60302

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 219 · function

```
SChaosVDBrowseSessionsModal::GenerateConnectionModeWidget::__anon89fb85d60302()
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [this]
220 Возвращает static_cast<int32>(ConnectionMode)
```

<a id="sym-120774"></a>

## SChaosVDBrowseSessionsModal::GenerateConnectionModeWidget::__anon89fb85d60402

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 225 · function

```
SChaosVDBrowseSessionsModal::GenerateConnectionModeWidget::__anon89fb85d60402(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [this]
226 Записывает в ConnectionMode значение static_cast<EChaosVDLoadRecordedDataMode>(NewValue)
```

<a id="sym-120775"></a>

## SChaosVDBrowseSessionsModal::ShowModal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 234 · function

```
EAppReturnType::Type SChaosVDBrowseSessionsModal::ShowModal()
```

AST · строки 234–238

```
236 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
237 Возвращает UserResponse
```

<a id="sym-120776"></a>

## SChaosVDBrowseSessionsModal::GetSelectedTraceInfo

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 240 · function

```
FChaosVDTraceSessionInfo SChaosVDBrowseSessionsModal::GetSelectedTraceInfo()
```

AST с фрагментами · строки 240–259

```
242 Если (ensure(CurrentTraceSessionSelected.IsValid()))
244   Если (const FChaosVDTraceSessionInfo* SessionInfoPtr = CurrentSessionInfosMap.Find(CurrentTraceSessionSelected))
246     Возвращает *SessionInfoPtr
248   Иначе
250     Вызывает UE_LOGF(LogChaosVDEditor, Error, "Selected session [%ls] is no longer available", *CurrentTraceSessionSelected.ToString())
253 Иначе
255   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Selected session [%ls] is invalid", *CurrentTraceSessionSelected.ToString())
258 Возвращает FChaosVDTraceSessionInfo()
```

<a id="sym-120777"></a>

## SChaosVDBrowseSessionsModal::ModalTick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 261 · function

```
void SChaosVDBrowseSessionsModal::ModalTick(float InDeltaTime)
```

AST · строки 261–272

```
263 Обновляет AccumulatedTimeBetweenTicks операцией += с InDeltaTime
266 Объявляет — constexpr float PollingInterval = 1.0f;
267 Если (AccumulatedTimeBetweenTicks > PollingInterval)
269   Вызывает UpdateCurrentSessionInfoMap()
270   Записывает в AccumulatedTimeBetweenTicks значение 0.0f
```

<a id="sym-120778"></a>

## SChaosVDBrowseSessionsModal::CanOpenSession

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 274 · function

```
bool SChaosVDBrowseSessionsModal::CanOpenSession() const
```

AST · строки 274–277

```
276 Возвращает !CurrentTraceSessionSelected.IsNone()
```

<a id="sym-120779"></a>

## SChaosVDBrowseSessionsModal::UpdateCurrentSessionInfoMap

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 279 · function

```
void SChaosVDBrowseSessionsModal::UpdateCurrentSessionInfoMap()
```

AST с фрагментами · строки 279–315

```
281 Объявляет — using namespace UE::Trace;
282 Объявляет — const TUniquePtr<FStoreClient> StoreClient = FStoreClient::Create(*CurrentTraceStoreAddress);
284 Если (!StoreClient)
286   Вызывает UE_LOGF(LogChaosVDEditor, Error, "Failed to connect to trace store at [%ls]", *CurrentTraceStoreAddress)
290 Объявляет — const uint32 SessionCount = StoreClient->GetSessionCount();
291 Вызывает CurrentSessionInfosMap.Empty(SessionCount)
293 Цикл — for (uint32 SessionIndex = 0; SessionIndex < SessionCount; SessionIndex++)
295   Если (const FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfo(SessionIndex))
298     Объявляет — FCVDIPv4Address IP(SessionInfo->GetIpAddress());
300     Объявляет — FStringFormatOrderedArguments Args {IP.ToString(), FString::FromInt(SessionInfo->GetTraceId()), FString::FromInt(SessionIndex)};
301     Объявляет — FString SessionDisplayNameString = FString::Format(TEXT("IP: {0} + {1} + {2}"), Args);
303     Объявляет — FChaosVDTraceSessionInfo CVDSessionInfo { SessionInfo->GetTraceId(), SessionInfo->GetIpAddress(), SessionInfo->GetControlPort(), true };
305     Вызывает CurrentSessionInfosMap.Add(FName(SessionDisplayNameString), CVDSessionInfo)
309 Объявляет — TArray<TSharedPtr<FName>> NewNameList;
310 Вызывает NewNameList.Reserve(CurrentSessionInfosMap.Num())
312 Вызывает Algo::Transform(CurrentSessionInfosMap, NewNameList, [](const TPair<FName, FChaosVDTraceSessionInfo>& TransformData){ return MakeShared<FName>(TransformData.Key);})
314 Вызывает NamePickerWidget->UpdateNameList(MoveTemp(NewNameList))
```

<a id="sym-120780"></a>

## SChaosVDBrowseSessionsModal::UpdateCurrentSessionInfoMap::__anon89fb85d60502

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 312 · function

```
SChaosVDBrowseSessionsModal::UpdateCurrentSessionInfoMap::__anon89fb85d60502(const TPair<FName, FChaosVDTraceSessionInfo>& TransformData)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — []
312 Возвращает MakeShared<FName>(TransformData.Key)
```

<a id="sym-120781"></a>

## SChaosVDBrowseSessionsModal::OnButtonClick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 317 · function

```
FReply SChaosVDBrowseSessionsModal::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 317–322

```
319 Записывает в UserResponse значение ButtonID
320 Вызывает RequestDestroyWindow()
321 Возвращает FReply::Handled()
```

<a id="sym-120782"></a>

## SChaosVDBrowseSessionsModal::HandleSessionNameSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 324 · function

```
void SChaosVDBrowseSessionsModal::HandleSessionNameSelected(TSharedPtr<FName> SelectedName)
```

AST · строки 324–327

```
326 Записывает в CurrentTraceSessionSelected значение SelectedName.IsValid() ? *SelectedName : FName()
```

<a id="sym-120783"></a>

## SChaosVDBrowseSessionsModal::OnTraceStoreAddressUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.cpp, строка 329 · function

```
void SChaosVDBrowseSessionsModal::OnTraceStoreAddressUpdated(const FText & InText,ETextCommit::Type CommitType)
```

AST · строки 329–337

```
331 Если (CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::Default)
333   Записывает в CurrentTraceStoreAddress значение InText.ToString()
336 Вызывает UpdateCurrentSessionInfoMap()
```

<a id="sym-120784"></a>

## SChaosVDBrowseSessionsModal::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 34 · function

```
SChaosVDBrowseSessionsModal::SLATE_BEGIN_ARGS(SChaosVDBrowseSessionsModal)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-120785"></a>

## SChaosVDBrowseSessionsModal::~SChaosVDBrowseSessionsModal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 39 · prototype

```
SLATE_END_ARGS () SChaosVDBrowseSessionsModal::~SChaosVDBrowseSessionsModal()
```

Реализация для этой записи пока не установлена.

<a id="sym-120786"></a>

## SChaosVDBrowseSessionsModal::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 41 · prototype

```
void SChaosVDBrowseSessionsModal::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0121.md#sym-120771)

<a id="sym-120787"></a>

## SChaosVDBrowseSessionsModal::ShowModal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 44 · prototype

```
EAppReturnType::Type SChaosVDBrowseSessionsModal::ShowModal()
```

[Разбор связанной реализации](symbols-0121.md#sym-120775)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-120788"></a>

## SChaosVDBrowseSessionsModal::GetResponse

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 47 · function

```
EAppReturnType::Type SChaosVDBrowseSessionsModal::GetResponse() const
```

AST · строки 47–50

```
49 Возвращает UserResponse
```

<a id="sym-120789"></a>

## SChaosVDBrowseSessionsModal::GetSelectedTraceInfo

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 53 · prototype

```
FChaosVDTraceSessionInfo SChaosVDBrowseSessionsModal::GetSelectedTraceInfo()
```

[Разбор связанной реализации](symbols-0121.md#sym-120776)

Комментарий исходника

```
Returns information about the active trace session selected
```

<a id="sym-120790"></a>

## SChaosVDBrowseSessionsModal::GetSelectedTraceStoreAddress

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 56 · function

```
FString SChaosVDBrowseSessionsModal::GetSelectedTraceStoreAddress() const
```

AST · строки 56–59

```
58 Возвращает CurrentTraceStoreAddress
```

<a id="sym-120791"></a>

## SChaosVDBrowseSessionsModal::GetSelectedConnectionMode

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 62 · function

```
EChaosVDLoadRecordedDataMode SChaosVDBrowseSessionsModal::GetSelectedConnectionMode() const
```

AST · строки 62–65

```
64 Возвращает ConnectionMode
```

<a id="sym-120792"></a>

## SChaosVDBrowseSessionsModal::ModalTick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 67 · prototype

```
void SChaosVDBrowseSessionsModal::ModalTick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0121.md#sym-120777)

<a id="sym-120793"></a>

## SChaosVDBrowseSessionsModal::GenerateConnectionModeWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 71 · prototype

```
TSharedPtr<SWidget> SChaosVDBrowseSessionsModal::GenerateConnectionModeWidget()
```

[Разбор связанной реализации](symbols-0121.md#sym-120772)

<a id="sym-120794"></a>

## SChaosVDBrowseSessionsModal::CanOpenSession

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 73 · prototype

```
bool SChaosVDBrowseSessionsModal::CanOpenSession() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120778)

<a id="sym-120795"></a>

## SChaosVDBrowseSessionsModal::UpdateCurrentSessionInfoMap

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 75 · prototype

```
void SChaosVDBrowseSessionsModal::UpdateCurrentSessionInfoMap()
```

[Разбор связанной реализации](symbols-0121.md#sym-120779)

<a id="sym-120796"></a>

## SChaosVDBrowseSessionsModal::OnButtonClick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 77 · prototype

```
FReply SChaosVDBrowseSessionsModal::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-0121.md#sym-120781)

<a id="sym-120797"></a>

## SChaosVDBrowseSessionsModal::HandleSessionNameSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 79 · prototype

```
void SChaosVDBrowseSessionsModal::HandleSessionNameSelected(TSharedPtr<FName> SelectedName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120782)

<a id="sym-120798"></a>

## SChaosVDBrowseSessionsModal::OnTraceStoreAddressUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDBrowseSessionsModal.h, строка 81 · prototype

```
void SChaosVDBrowseSessionsModal::OnTraceStoreAddressUpdated(const FText & InText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0121.md#sym-120783)

<a id="sym-120799"></a>

## SChaosVDCollisionDataInspector::SetCollisionDataListToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 19 · function

```
void SChaosVDCollisionDataInspector::SetCollisionDataListToInspect(TConstArrayView<TSharedPtr<FChaosVDParticlePairMidPhase>> CollisionDataList)
```

AST · строки 19–61

```
21 Вызывает ClearInspector()
23 Если (CollisionDataList.IsEmpty())
25   Завершает вызов без значения
28 Объявляет — TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
29 Если (!ScenePtr.IsValid())
31   Завершает вызов без значения
34 Объявляет — TSharedPtr<FChaosVDSolverDataSelection> SolverDataSelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin();
36 Если (!SolverDataSelectionObject)
38   Завершает вызов без значения
41 Объявляет — TArray<TSharedPtr<FName>> NewCollisionDataEntriesNameList;
43 Перебор — for (const TSharedPtr<FChaosVDParticlePairMidPhase>& CollisionData : CollisionDataList)
45   Объявляет — TSharedPtr<FChaosVDSolverDataSelectionHandle> SelectionHandle = SolverDataSelectionObject->MakeSelectionHandle(CollisionData);
46   Если (TSharedPtr<FName> CollisionDataEntryName = GenerateNameForCollisionDataItem(SelectionHandle))
48     Вызывает CollisionDataByNameMap.Add(*CollisionDataEntryName, SelectionHandle)
49     Вызывает NewCollisionDataEntriesNameList.Add(CollisionDataEntryName)
51     Если (!CurrentDataSelectionHandle->IsValid())
53       Записывает в CurrentSelectedName значение CollisionDataEntryName
58 Вызывает CollisionDataAvailableList->UpdateNameList(MoveTemp(NewCollisionDataEntriesNameList))
59 Вызывает CollisionDataAvailableList->SelectName(CurrentSelectedName, ESelectInfo::OnMouseClick)
60 Записывает в bIsUpToDate значение true
```

<a id="sym-120800"></a>

## SChaosVDCollisionDataInspector::SetConstraintDataToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 63 · function

```
void SChaosVDCollisionDataInspector::SetConstraintDataToInspect(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle)
```

AST · строки 63–80

```
65 Вызывает ClearInspector()
67 Если (!InDataSelectionHandle || !InDataSelectionHandle->IsA<FChaosVDParticlePairMidPhase>())
69   Завершает вызов без значения
72 Записывает в CurrentDataSelectionHandle значение InDataSelectionHandle.ToSharedRef()
74 Записывает в CurrentSelectedName значение GenerateNameForCollisionDataItem(InDataSelectionHandle)
76 Вызывает CollisionDataByNameMap.Add(*CurrentSelectedName, InDataSelectionHandle)
78 Вызывает CollisionDataAvailableList->UpdateNameList({ CurrentSelectedName })
79 Вызывает CollisionDataAvailableList->SelectName(CurrentSelectedName, ESelectInfo::OnMouseClick)
```

<a id="sym-120801"></a>

## SChaosVDCollisionDataInspector::SetupWidgets

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 82 · function

```
void SChaosVDCollisionDataInspector::SetupWidgets()
```

AST · строки 82–87

```
84 Вызывает SChaosVDConstraintDataInspector::SetupWidgets()
86 Записывает в SecondaryCollisionDataDetailsPanel значение CreateCollisionDataDetailsView()
```

<a id="sym-120802"></a>

## SChaosVDCollisionDataInspector::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 89 · function

```
void SChaosVDCollisionDataInspector::HandleSceneUpdated()
```

AST · строки 89–102

```
91 Если (const TSharedPtr<FChaosVDSolverDataSelectionHandle>& SelectionHandle = GetCurrentDataBeingInspected())
93   Если (SelectionHandle->IsSelected() && SelectionHandle->GetData<FChaosVDParticlePairMidPhase>())
95     Записывает в bIsUpToDate значение false
97   Иначе
99     Вызывает ClearInspector()
```

<a id="sym-120803"></a>

## SChaosVDCollisionDataInspector::ClearInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 104 · function

```
void SChaosVDCollisionDataInspector::ClearInspector()
```

AST · строки 104–119

```
106 Вызывает CollisionDataByNameMap.Reset()
107 Вызывает CollisionDataAvailableList->UpdateNameList({})
109 Записывает в CurrentSelectedName значение nullptr
111 Записывает в bIsUpToDate значение true
113 Если (SecondaryCollisionDataDetailsPanel->GetStructureProvider())
115   Вызывает SecondaryCollisionDataDetailsPanel->SetStructureData(nullptr)
118 Вызывает SChaosVDConstraintDataInspector::ClearInspector()
```

<a id="sym-120804"></a>

## SChaosVDCollisionDataInspector::GenerateHeaderWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 121 · function

```
TSharedRef<SWidget> SChaosVDCollisionDataInspector::GenerateHeaderWidget(FMargin Margin)
```

AST · строки 121–131

```
123 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(Margin) .AutoHeight() [ SAssignNew(CollisionDataAvailableList, SChaosVDNameListPicker) .OnNameSleceted_Raw(this, &SChaosVDCollisionDataInspector::HandleCollisionDataEntryNameSelected) ]
```

<a id="sym-120805"></a>

## SChaosVDCollisionDataInspector::GenerateDetailsViewWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 133 · function

```
TSharedRef<SWidget> SChaosVDCollisionDataInspector::GenerateDetailsViewWidget(FMargin Margin)
```

AST · строки 133–146

```
135 Возвращает SNew(SScrollBox) +SScrollBox::Slot() .Padding(Margin) [ MainDataDetailsView->GetWidget().ToSharedRef() ] +SScrollBox::Slot() .Padding(Margin) [ SecondaryCollisionDataDetailsPanel->GetWidget().ToSharedRef() ]
```

<a id="sym-120806"></a>

## SChaosVDCollisionDataInspector::GetParticleName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 148 · function

```
FText SChaosVDCollisionDataInspector::GetParticleName(EChaosVDParticlePairIndex ParticleSlot,const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle) const
```

AST · строки 148–166

```
150 Объявляет — int32 OutSolverID = INDEX_NONE;
151 Объявляет — int32 OutParticleID = INDEX_NONE;
152 Вызывает GetParticleIDForSelectedData(InSelectionHandle, ParticleSlot, OutSolverID, OutParticleID)
154 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
156   Если (TSharedPtr<FChaosVDSceneParticle> ParticleActor = ScenePtr->GetParticleInstance(OutSolverID, OutParticleID))
158     Если (TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = ParticleActor->GetParticleData())
160       Возвращает FText::AsCultureInvariant(ParticleData->GetDebugName())
165 Возвращает FText::GetEmpty()
```

<a id="sym-120807"></a>

## SChaosVDCollisionDataInspector::GetParticleIDForSelectedData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 169 · function

```
void SChaosVDCollisionDataInspector::GetParticleIDForSelectedData(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle,EChaosVDParticlePairIndex ParticleSlot,int32 & OutSolverID,int32 & OutParticleID) const
```

AST · строки 169–195

```
171 Если (!InSelectionHandle)
173   Завершает вызов без значения
176 Если (const FChaosVDParticlePairMidPhase* MidPhasePtr = InSelectionHandle->GetData<FChaosVDParticlePairMidPhase>())
178   Объявляет — bool bHasConstraintData = false;
179   Если (FChaosVDCollisionDataSelectionContext* SelectionContext = InSelectionHandle->GetContextData<FChaosVDCollisionDataSelectionContext>())
181     Если (SelectionContext->ConstraintDataPtr)
183       Записывает в bHasConstraintData значение true
184       Записывает в OutParticleID значение ParticleSlot == EChaosVDParticlePairIndex::Index_0 ? SelectionContext->ConstraintDataPtr->Particle0Index : SelectionContext->ConstraintDataPtr->Particle1Index
188   Если (!bHasConstraintData)
190     Записывает в OutParticleID значение ParticleSlot == EChaosVDParticlePairIndex::Index_0 ? MidPhasePtr->Particle0Idx : MidPhasePtr->Particle1Idx
193   Записывает в OutSolverID значение MidPhasePtr->SolverID
```

<a id="sym-120808"></a>

## SChaosVDCollisionDataInspector::HandleCollisionDataEntryNameSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 197 · function

```
void SChaosVDCollisionDataInspector::HandleCollisionDataEntryNameSelected(TSharedPtr<FName> SelectedName)
```

AST · строки 197–243

```
199 Записывает в CurrentSelectedName значение SelectedName
201 Если (!CurrentSelectedName.IsValid())
203   Завершает вызов без значения
206 Записывает в CurrentDataSelectionHandle значение GetSelectionNameForName(SelectedName).ToSharedRef()
208 Если (CurrentDataSelectionHandle->IsValid())
210   Если (FChaosVDParticlePairMidPhase* MidPhasePtr = CurrentDataSelectionHandle->GetData<FChaosVDParticlePairMidPhase>())
212     Объявляет — bool bHasConstraintData = false;
213     Если (FChaosVDCollisionDataSelectionContext* SelectionContext = CurrentDataSelectionHandle->GetContextData<FChaosVDCollisionDataSelectionContext>())
215       Если (SelectionContext->ConstraintDataPtr)
217         Записывает в bHasConstraintData значение true
219         Объявляет — TSharedPtr<FStructOnScope> ConstraintView = MakeShared<FStructOnScope>(FChaosVDConstraint::StaticStruct(), reinterpret_cast<uint8*>(SelectionContext->ConstraintDataPtr));
220         Вызывает SecondaryCollisionDataDetailsPanel->SetStructureData(ConstraintView)
222         Если (SelectionContext->ConstraintDataPtr->ManifoldPoints.IsValidIndex(SelectionContext->ContactDataIndex))
224           Объявляет — const FChaosVDManifoldPoint* ContactPointData = &SelectionContext->ConstraintDataPtr->ManifoldPoints[SelectionContext->ContactDataIndex];
225           Объявляет — TSharedPtr<FStructOnScope> ContactViewView = MakeShared<FStructOnScope>(FChaosVDManifoldPoint::StaticStruct(), reinterpret_cast<uint8*>(const_cast<FChaosVDManifoldPoint*>(ContactPointData)));
226           Вызывает MainDataDetailsView->SetStructureData(ContactViewView)
228         Иначе
230           Вызывает MainDataDetailsView->SetStructureData(nullptr)
235     Если (!bHasConstraintData)
238       Объявляет — const TSharedPtr<FStructOnScope> MidPhaseView = MakeShared<FStructOnScope>(FChaosVDParticlePairMidPhase::StaticStruct(), reinterpret_cast<uint8*>(MidPhasePtr));
239       Вызывает MainDataDetailsView->SetStructureData(MidPhaseView)
```

<a id="sym-120809"></a>

## SChaosVDCollisionDataInspector::GenerateNameForCollisionDataItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 245 · function

```
TSharedRef<FName> SChaosVDCollisionDataInspector::GenerateNameForCollisionDataItem(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle) const
```

AST · строки 245–255

```
247 Объявляет — static TSharedPtr<FName> InvalidName = MakeShared<FName>(NAME_None);
248 Если (!InDataSelectionHandle)
250   Возвращает InvalidName.ToSharedRef()
253 Объявляет — const FText GeneratedName = FText::Format(LOCTEXT("CollisionItemDataTitle", "Particle Pair | [ {0} ] <-> [ {1} ] "), GetParticleName(EChaosVDParticlePairIndex::Index_0, InDataSelectionHandle), GetParticleName(EChaosVDParticlePairIndex::Index_1, InDataSelectionHandle));
254 Возвращает MakeShared<FName>(GeneratedName.ToString())
```

<a id="sym-120810"></a>

## SChaosVDCollisionDataInspector::CreateCollisionDataDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 257 · function

```
TSharedPtr<IStructureDetailsView> SChaosVDCollisionDataInspector::CreateCollisionDataDetailsView()
```

AST · строки 257–273

```
259 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = MainTabWeakPtr.Pin();
260 Если (!MainTabPtr)
262   Возвращает nullptr
265 Объявляет — FStructureDetailsViewArgs StructDetailsViewArgs;
266 Объявляет — FDetailsViewArgs DetailsViewArgs;
267 Записывает в DetailsViewArgs.bShowOptions значение false
268 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
269 Записывает в DetailsViewArgs.bAllowSearch значение false
270 Записывает в DetailsViewArgs.bShowScrollBar значение false
272 Возвращает MainTabPtr->CreateStructureDetailsView(DetailsViewArgs,StructDetailsViewArgs, nullptr)
```

<a id="sym-120811"></a>

## SChaosVDCollisionDataInspector::GetDetailsSectionVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 275 · function

```
EVisibility SChaosVDCollisionDataInspector::GetDetailsSectionVisibility() const
```

Выбирает возвращаемое выражение по условию CurrentSelectedName. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 275–278

```
277 Возвращает CurrentSelectedName ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-120812"></a>

## SChaosVDCollisionDataInspector::SelectParticleForCurrentSelectedData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 280 · function

```
FReply SChaosVDCollisionDataInspector::SelectParticleForCurrentSelectedData(EChaosVDParticlePairIndex ParticleSlot)
```

AST · строки 280–290

```
282 Объявляет — int32 OutParticleID = INDEX_NONE;
283 Объявляет — int32 OutSolverID = INDEX_NONE;
285 Вызывает GetParticleIDForSelectedData(GetCurrentDataBeingInspected(), ParticleSlot,OutSolverID,OutParticleID)
287 Вызывает SelectParticle(OutSolverID, OutParticleID)
289 Возвращает FReply::Handled()
```

<a id="sym-120813"></a>

## SChaosVDCollisionDataInspector::GetSelectionNameForName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 293 · function

```
TSharedPtr<FChaosVDSolverDataSelectionHandle> SChaosVDCollisionDataInspector::GetSelectionNameForName(const TSharedPtr<FName> & InName)
```

AST · строки 293–309

```
295 Если (!InName.IsValid())
297   Возвращает MakeShared<FChaosVDSolverDataSelectionHandle>()
300 Если (const TSharedPtr<FChaosVDSolverDataSelectionHandle>* SelectionHandlePtrPtr = CollisionDataByNameMap.Find(*InName))
302   Если (const TSharedPtr<FChaosVDSolverDataSelectionHandle>& SelectionHandlePtr = *SelectionHandlePtrPtr)
304     Возвращает SelectionHandlePtr
308 Возвращает MakeShared<FChaosVDSolverDataSelectionHandle>()
```

<a id="sym-120814"></a>

## SChaosVDCollisionDataInspector::GetCurrentDataBeingInspected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.cpp, строка 312 · function

```
const TSharedRef<FChaosVDSolverDataSelectionHandle> & SChaosVDCollisionDataInspector::GetCurrentDataBeingInspected() const
```

Границы Ctags · строки 312–315

```
314 Возвращает CurrentDataSelectionHandle
```

<a id="sym-120815"></a>

## SChaosVDCollisionDataInspector::SetCollisionDataListToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 21 · prototype

```
void SChaosVDCollisionDataInspector::SetCollisionDataListToInspect(TConstArrayView<TSharedPtr<FChaosVDParticlePairMidPhase>> CollisionDataList)
```

[Разбор связанной реализации](symbols-0121.md#sym-120799)

<a id="sym-120816"></a>

## SChaosVDCollisionDataInspector::SetConstraintDataToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 23 · prototype

```
void SChaosVDCollisionDataInspector::SetConstraintDataToInspect(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120800)

<a id="sym-120817"></a>

## SChaosVDCollisionDataInspector::SetupWidgets

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 26 · prototype

```
void SChaosVDCollisionDataInspector::SetupWidgets()
```

[Разбор связанной реализации](symbols-0121.md#sym-120801)

<a id="sym-120818"></a>

## SChaosVDCollisionDataInspector::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 27 · prototype

```
void SChaosVDCollisionDataInspector::HandleSceneUpdated()
```

[Разбор связанной реализации](symbols-0121.md#sym-120802)

<a id="sym-120819"></a>

## SChaosVDCollisionDataInspector::ClearInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 29 · prototype

```
void SChaosVDCollisionDataInspector::ClearInspector()
```

[Разбор связанной реализации](symbols-0121.md#sym-120803)

<a id="sym-120820"></a>

## SChaosVDCollisionDataInspector::GenerateHeaderWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 31 · prototype

```
TSharedRef<SWidget> SChaosVDCollisionDataInspector::GenerateHeaderWidget(FMargin Margin)
```

[Разбор связанной реализации](symbols-0121.md#sym-120804)

<a id="sym-120821"></a>

## SChaosVDCollisionDataInspector::GenerateDetailsViewWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 32 · prototype

```
TSharedRef<SWidget> SChaosVDCollisionDataInspector::GenerateDetailsViewWidget(FMargin Margin)
```

[Разбор связанной реализации](symbols-0121.md#sym-120805)

<a id="sym-120822"></a>

## SChaosVDCollisionDataInspector::GetParticleName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 34 · prototype

```
FText SChaosVDCollisionDataInspector::GetParticleName(EChaosVDParticlePairIndex ParticleSlot,const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120806)

<a id="sym-120823"></a>

## SChaosVDCollisionDataInspector::GetParticleIDForSelectedData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 36 · prototype

```
void SChaosVDCollisionDataInspector::GetParticleIDForSelectedData(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle,EChaosVDParticlePairIndex ParticleSlot,int32 & OutSolverID,int32 & OutParticleID) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120807)

<a id="sym-120824"></a>

## SChaosVDCollisionDataInspector::GetCurrentDataBeingInspected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 38 · prototype

```
const TSharedRef<FChaosVDSolverDataSelectionHandle> & SChaosVDCollisionDataInspector::GetCurrentDataBeingInspected() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120814)

<a id="sym-120825"></a>

## SChaosVDCollisionDataInspector::HandleCollisionDataEntryNameSelected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 40 · prototype

```
void SChaosVDCollisionDataInspector::HandleCollisionDataEntryNameSelected(TSharedPtr<FName> SelectedName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120808)

<a id="sym-120826"></a>

## SChaosVDCollisionDataInspector::GenerateNameForCollisionDataItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 42 · prototype

```
TSharedRef<FName> SChaosVDCollisionDataInspector::GenerateNameForCollisionDataItem(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120809)

<a id="sym-120827"></a>

## SChaosVDCollisionDataInspector::CreateCollisionDataDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 44 · prototype

```
TSharedPtr<IStructureDetailsView> SChaosVDCollisionDataInspector::CreateCollisionDataDetailsView()
```

[Разбор связанной реализации](symbols-0121.md#sym-120810)

<a id="sym-120828"></a>

## SChaosVDCollisionDataInspector::GetDetailsSectionVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 46 · prototype

```
EVisibility SChaosVDCollisionDataInspector::GetDetailsSectionVisibility() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120811)

<a id="sym-120829"></a>

## SChaosVDCollisionDataInspector::SelectParticleForCurrentSelectedData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 48 · prototype

```
FReply SChaosVDCollisionDataInspector::SelectParticleForCurrentSelectedData(EChaosVDParticlePairIndex ParticleSlot)
```

[Разбор связанной реализации](symbols-0121.md#sym-120812)

<a id="sym-120830"></a>

## SChaosVDCollisionDataInspector::GetSelectionNameForName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDCollisionDataInspector.h, строка 50 · prototype

```
TSharedPtr<FChaosVDSolverDataSelectionHandle> SChaosVDCollisionDataInspector::GetSelectionNameForName(const TSharedPtr<FName> & InName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120813)

<a id="sym-120831"></a>

## FReadOnlyCopyStructOnScope::FReadOnlyCopyStructOnScope

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 22 · function

```
FReadOnlyCopyStructOnScope::FReadOnlyCopyStructOnScope(const FStructOnScope & StructToCopy)
```

AST · строки 22–40

```
24 Если (const UStruct* ScriptStructPtr = StructToCopy.GetStruct())
26   Записывает в ScriptStruct значение ScriptStructPtr
27   Записывает в SampleStructMemory значение (uint8*)FMemory::Malloc(ScriptStructPtr->GetStructureSize() ? ScriptStructPtr->GetStructureSize() : 1, ScriptStructPtr->GetMinAlignment())
28   Вызывает ScriptStructPtr->InitializeStruct(SampleStructMemory)
29   Записывает в OwnsMemory значение true
31   Если (ensure(SampleStructMemory))
33     Объявляет — UScriptStruct* AsScript = Cast<UScriptStruct>(const_cast<UStruct*>(ScriptStructPtr));
34     Если (ensure(AsScript))
36       Вызывает AsScript->CopyScriptStruct(SampleStructMemory,StructToCopy.GetStructMemory())
```

<a id="sym-120832"></a>

## FReadOnlyCopyStructOnScope::UpdateFromOther

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 42 · function

```
void FReadOnlyCopyStructOnScope::UpdateFromOther(const FStructOnScope & StructToCopy)
```

AST · строки 42–56

```
44 Объявляет — const UStruct* StructPtr = StructToCopy.GetStruct();
45 Если (StructPtr && ensure(ScriptStruct == StructToCopy.GetStruct()))
47   Если (ensure(SampleStructMemory))
49     Объявляет — UScriptStruct* AsScript = Cast<UScriptStruct>(const_cast<UStruct*>(StructToCopy.GetStruct()));
50     Если (ensure(AsScript))
52       Вызывает AsScript->CopyScriptStruct(SampleStructMemory,StructToCopy.GetStructMemory())
```

<a id="sym-120833"></a>

## SChaosVDConstraintDataInspector::SChaosVDConstraintDataInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 58 · function

```
SChaosVDConstraintDataInspector::SChaosVDConstraintDataInspector()
```

AST · строки 58–60

```
58 Инициализирует — : CurrentDataSelectionHandle(MakeShared<FChaosVDSolverDataSelectionHandle>())
59 Пустое тело функции.
```

<a id="sym-120834"></a>

## SChaosVDConstraintDataInspector::~SChaosVDConstraintDataInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 62 · function

```
SChaosVDConstraintDataInspector::~SChaosVDConstraintDataInspector()
```

Передаёт управление UnregisterSceneEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает UnregisterSceneEvents()
```

<a id="sym-120835"></a>

## SChaosVDConstraintDataInspector::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 67 · function

```
void SChaosVDConstraintDataInspector::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDScene> & InScenePtr,const TSharedRef<SChaosVDMainTab> & InMainTab)
```

AST · строки 67–128

```
69 Записывает в SceneWeakPtr значение InScenePtr
70 Записывает в MainTabWeakPtr значение InMainTab
72 Вызывает RegisterSceneEvents()
74 Вызывает SetupWidgets()
76 Объявляет — constexpr float NoPadding = 0.0f;
77 Объявляет — constexpr float OuterBoxPadding = 2.0f;
78 Объявляет — constexpr float OuterInnerPadding = 5.0f;
79 Объявляет — constexpr float TagTitleBoxHorizontalPadding = 10.0f;
80 Объявляет — constexpr float TagTitleBoxVerticalPadding = 5.0f;
81 Объявляет — constexpr float InnerDetailsPanelsHorizontalPadding = 15.0f;
82 Объявляет — constexpr float InnerDetailsPanelsVerticalPadding = 15.0f;
84 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(OuterInnerPadding) [ GenerateHeaderWidget({}) ] +SVerticalBox::Slot() .AutoHeight() .Padding(OuterInnerPadding) [ SNew(SBox) .Visibility_Raw(this, &SChaosVDConstraintDataInspector::GetOutOfDateWarningVisibility) .Padding(OuterBoxPadding, OuterBoxPadding,OuterBoxPadding,NoPadding) [ SNew(SChaosVDWarningMessageBox) .WarningText(LOCTEXT("ConstraintDataOutOfDate", "Scene change detected!. Selected constraint data is out of date...")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(TagTitleBoxHorizontalPadding, TagTitleBoxVerticalPadding, TagTitleBoxHorizontalPadding, NoPadding) [ GenerateParticleSelectorButtons() ] +SVerticalBox::Slot() .Padding(TagTitleBoxHorizontalPadding, TagTitleBoxVerticalPadding, TagTitleBoxHorizontalPadding, NoPadding) .AutoHeight() [ SNew(STextBlock) .Visibility_Raw(this, &SChaosVDConstraintDataInspector::GetNothingSelectedMessageVisibility) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.BPMessageTextStyle") .Text(LOCTEXT("ConstraintDataNoSelectedMessage", "Select a Constraint in the viewport to see its details...")) .AutoWrapText(true) ] +SVerticalBox::Slot() .Padding(OuterInnerPadding) [ GenerateDetailsViewWidget({InnerDetailsPanelsHorizontalPadding,NoPadding,InnerDetailsPanelsHorizontalPadding,InnerDetailsPanelsVerticalPadding}) ] ]
```

<a id="sym-120836"></a>

## SChaosVDConstraintDataInspector::RegisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 130 · function

```
void SChaosVDConstraintDataInspector::RegisterSceneEvents()
```

AST · строки 130–140

```
132 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
134   Вызывает ScenePtr->OnSceneUpdated().AddRaw(this, &SChaosVDConstraintDataInspector::HandleSceneUpdated)
135   Если (TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
137     Вызывает SelectionObject->GetDataSelectionChangedDelegate().AddRaw(this, &SChaosVDConstraintDataInspector::SetConstraintDataToInspect)
```

<a id="sym-120837"></a>

## SChaosVDConstraintDataInspector::UnregisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 142 · function

```
void SChaosVDConstraintDataInspector::UnregisterSceneEvents() const
```

AST · строки 142–153

```
144 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
146   Вызывает ScenePtr->OnSceneUpdated().RemoveAll(this)
148   Если (TSharedPtr<FChaosVDSolverDataSelection> SelectionObject = ScenePtr->GetSolverDataSelectionObject().Pin())
150     Вызывает SelectionObject->GetDataSelectionChangedDelegate().RemoveAll(this)
```

<a id="sym-120838"></a>

## SChaosVDConstraintDataInspector::SetConstraintDataToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 155 · function

```
void SChaosVDConstraintDataInspector::SetConstraintDataToInspect(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle)
```

AST · строки 155–177

```
157 Если (InDataSelectionHandle && InDataSelectionHandle->IsA<FChaosVDConstraintDataWrapperBase>())
159   Записывает в CurrentDataSelectionHandle значение InDataSelectionHandle.ToSharedRef()
161   Если (HasCompatibleStructScopeView(InDataSelectionHandle.ToSharedRef()))
163     Вызывает DataBeingInspectedCopy->UpdateFromOther(*InDataSelectionHandle->GetDataAsStructScope())
165   Иначе
167     Записывает в DataBeingInspectedCopy значение MakeShared<FReadOnlyCopyStructOnScope>(*InDataSelectionHandle->GetDataAsStructScope())
168     Вызывает MainDataDetailsView->SetStructureData(DataBeingInspectedCopy)
171 Иначе
173   Вызывает ClearInspector()
176 Записывает в bIsUpToDate значение true
```

<a id="sym-120839"></a>

## SChaosVDConstraintDataInspector::SetupWidgets

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 179 · function

```
void SChaosVDConstraintDataInspector::SetupWidgets()
```

AST · строки 179–182

```
181 Записывает в MainDataDetailsView значение CreateDataDetailsView()
```

<a id="sym-120840"></a>

## SChaosVDConstraintDataInspector::GenerateDetailsViewWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 184 · function

```
TSharedRef<SWidget> SChaosVDConstraintDataInspector::GenerateDetailsViewWidget(FMargin Margin)
```

AST · строки 184–193

```
186 Возвращает SNew(SScrollBox) .Visibility_Raw(this, &SChaosVDConstraintDataInspector::GetDetailsSectionVisibility) +SScrollBox::Slot() .Padding(Margin.Left, Margin.Top, Margin.Right,Margin.Bottom) [ MainDataDetailsView->GetWidget().ToSharedRef() ]
```

<a id="sym-120841"></a>

## SChaosVDConstraintDataInspector::GenerateHeaderWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 195 · function

```
TSharedRef<SWidget> SChaosVDConstraintDataInspector::GenerateHeaderWidget(FMargin Margin)
```

AST · строки 195–199

```
197 Возвращает SNew(SBox) .Visibility(EVisibility::Collapsed)
```

<a id="sym-120842"></a>

## SChaosVDConstraintDataInspector::GetParticleName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 201 · function

```
FText SChaosVDConstraintDataInspector::GetParticleName(EChaosVDParticlePairIndex ParticleSlot) const
```

AST · строки 201–204

```
203 Возвращает GetParticleName(ParticleSlot, GetCurrentDataBeingInspected())
```

<a id="sym-120843"></a>

## SChaosVDConstraintDataInspector::GetParticleName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 206 · function

```
FText SChaosVDConstraintDataInspector::GetParticleName(const EChaosVDParticlePairIndex ParticleSlot,const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle) const
```

AST · строки 206–220

```
208 Объявляет — bool bHasValidSelection = InSelectionHandle && InSelectionHandle->IsValid();
209 Если (!bHasValidSelection)
211   Возвращает FText::GetEmpty()
214 Если (FChaosVDConstraintDataWrapperBase* ConstraintData = GetCurrentDataBeingInspected()->GetData<FChaosVDConstraintDataWrapperBase>())
216   Возвращает GetParticleName_Internal(ConstraintData->GetSolverID(), ConstraintData->GetParticleIDAtSlot(ParticleSlot))
219 Возвращает FText::GetEmpty()
```

<a id="sym-120844"></a>

## SChaosVDConstraintDataInspector::GenerateParticleSelectorButtons

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 222 · function

```
TSharedRef<SWidget> SChaosVDConstraintDataInspector::GenerateParticleSelectorButtons()
```

AST · строки 222–247

```
224 Возвращает SNew(SUniformGridPanel) .Visibility_Raw(this, &SChaosVDConstraintDataInspector::GetDetailsSectionVisibility) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("SelectParticle0", "Select Particle 0")) .ToolTipText_Raw(this, &SChaosVDConstraintDataInspector::GetParticleName, EChaosVDParticlePairIndex::Index_0) .OnClicked(this, &SChaosVDConstraintDataInspector::SelectParticleForCurrentSelectedData, EChaosVDParticlePairIndex::Index_0) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("SelectParticle1", "Select Particle 1")) .ToolTipText_Raw(this, &SChaosVDConstraintDataInspector::GetParticleName, EChaosVDParticlePairIndex::Index_1) .OnClicked(this, &SChaosVDConstraintDataInspector::SelectParticleForCurrentSelectedData, EChaosVDParticlePairIndex::Index_1) ]
```

<a id="sym-120845"></a>

## SChaosVDConstraintDataInspector::SelectParticleForCurrentSelectedData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 249 · function

```
FReply SChaosVDConstraintDataInspector::SelectParticleForCurrentSelectedData(EChaosVDParticlePairIndex ParticleSlot)
```

AST · строки 249–257

```
251 Если (FChaosVDConstraintDataWrapperBase* ConstraintData = GetConstraintDataFromSelectionHandle())
253   Вызывает SelectParticle(ConstraintData->GetSolverID(), ConstraintData->GetParticleIDAtSlot(ParticleSlot))
256 Возвращает FReply::Handled()
```

<a id="sym-120846"></a>

## SChaosVDConstraintDataInspector::HasCompatibleStructScopeView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 259 · function

```
bool SChaosVDConstraintDataInspector::HasCompatibleStructScopeView(const TSharedRef<FChaosVDSolverDataSelectionHandle> & InSelectionHandle) const
```

AST · строки 259–262

```
261 Возвращает DataBeingInspectedCopy && InSelectionHandle->GetDataAsStructScope() && DataBeingInspectedCopy->GetStruct() == InSelectionHandle->GetDataAsStructScope()->GetStruct()
```

<a id="sym-120847"></a>

## SChaosVDConstraintDataInspector::GetOutOfDateWarningVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 264 · function

```
EVisibility SChaosVDConstraintDataInspector::GetOutOfDateWarningVisibility() const
```

AST · строки 264–267

```
266 Возвращает !bIsUpToDate && GetCurrentDataBeingInspected()->IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-120848"></a>

## SChaosVDConstraintDataInspector::GetDetailsSectionVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 269 · function

```
EVisibility SChaosVDConstraintDataInspector::GetDetailsSectionVisibility() const
```

AST · строки 269–272

```
271 Возвращает GetCurrentDataBeingInspected()->IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-120849"></a>

## SChaosVDConstraintDataInspector::GetNothingSelectedMessageVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 274 · function

```
EVisibility SChaosVDConstraintDataInspector::GetNothingSelectedMessageVisibility() const
```

AST · строки 274–277

```
276 Возвращает GetCurrentDataBeingInspected()->IsValid() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-120850"></a>

## SChaosVDConstraintDataInspector::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 279 · function

```
void SChaosVDConstraintDataInspector::HandleSceneUpdated()
```

Выполняет присваивание bIsUpToDate из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–290

```
284 Записывает в bIsUpToDate значение false
```

<a id="sym-120851"></a>

## SChaosVDConstraintDataInspector::ClearInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 292 · function

```
void SChaosVDConstraintDataInspector::ClearInspector()
```

AST · строки 292–302

```
294 Записывает в DataBeingInspectedCopy значение nullptr
296 Если (MainDataDetailsView->GetStructureProvider())
298   Вызывает MainDataDetailsView->SetStructureData(nullptr)
301 Записывает в CurrentDataSelectionHandle значение MakeShared<FChaosVDSolverDataSelectionHandle>()
```

<a id="sym-120852"></a>

## SChaosVDConstraintDataInspector::GetParticleName_Internal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 304 · function

```
FText SChaosVDConstraintDataInspector::GetParticleName_Internal(int32 SolverID,int32 ParticleID) const
```

AST · строки 304–318

```
306 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
308   Если (TSharedPtr<FChaosVDSceneParticle> ParticleActor = ScenePtr->GetParticleInstance(SolverID, ParticleID))
310     Если (TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = ParticleActor->GetParticleData())
312       Возвращает FText::AsCultureInvariant(ParticleData->GetDebugName())
317 Возвращает FText::GetEmpty()
```

<a id="sym-120853"></a>

## SChaosVDConstraintDataInspector::SelectParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 320 · function

```
void SChaosVDConstraintDataInspector::SelectParticle(int32 SolverID,int32 ParticleID) const
```

AST · строки 320–330

```
322 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
324   Если (TSharedPtr<FChaosVDSceneParticle> ParticleActor = ScenePtr->GetParticleInstance(SolverID, ParticleID))
326     Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
327     Вызывает ScenePtr->SetSelected(AcquireTypedElementHandleForStruct(ParticleActor.Get(), true))
```

<a id="sym-120854"></a>

## SChaosVDConstraintDataInspector::GetConstraintDataFromSelectionHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 332 · function

```
FChaosVDConstraintDataWrapperBase * SChaosVDConstraintDataInspector::GetConstraintDataFromSelectionHandle() const
```

AST · строки 332–341

```
334 Объявляет — bool bHasValidSelection = GetCurrentDataBeingInspected()->IsValid();
335 Если (!bHasValidSelection)
337   Возвращает nullptr
340 Возвращает GetCurrentDataBeingInspected()->GetData<FChaosVDConstraintDataWrapperBase>()
```

<a id="sym-120855"></a>

## SChaosVDConstraintDataInspector::GetCurrentDataBeingInspected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 343 · function

```
const TSharedRef<FChaosVDSolverDataSelectionHandle> & SChaosVDConstraintDataInspector::GetCurrentDataBeingInspected() const
```

Границы Ctags · строки 343–346

```
345 Возвращает CurrentDataSelectionHandle
```

<a id="sym-120856"></a>

## SChaosVDConstraintDataInspector::CreateDataDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.cpp, строка 348 · function

```
TSharedPtr<IStructureDetailsView> SChaosVDConstraintDataInspector::CreateDataDetailsView() const
```

AST · строки 348–364

```
350 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = MainTabWeakPtr.Pin();
351 Если (!MainTabPtr)
353   Возвращает nullptr
356 Объявляет — const FStructureDetailsViewArgs StructDetailsViewArgs;
357 Объявляет — FDetailsViewArgs DetailsViewArgs;
358 Записывает в DetailsViewArgs.bShowOptions значение false
359 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
360 Записывает в DetailsViewArgs.bAllowSearch значение true
361 Записывает в DetailsViewArgs.bShowScrollBar значение false
363 Возвращает MainTabPtr->CreateStructureDetailsView(DetailsViewArgs, StructDetailsViewArgs, nullptr)
```

<a id="sym-120857"></a>

## FReadOnlyCopyStructOnScope::FReadOnlyCopyStructOnScope

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 24 · prototype

```
FReadOnlyCopyStructOnScope::FReadOnlyCopyStructOnScope(const FStructOnScope & StructToCopy)
```

[Разбор связанной реализации](symbols-0121.md#sym-120831)

<a id="sym-120858"></a>

## FReadOnlyCopyStructOnScope::UpdateFromOther

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 26 · prototype

```
void FReadOnlyCopyStructOnScope::UpdateFromOther(const FStructOnScope & StructToCopy)
```

[Разбор связанной реализации](symbols-0121.md#sym-120832)

<a id="sym-120859"></a>

## SChaosVDConstraintDataInspector::SChaosVDConstraintDataInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 32 · prototype

```
SChaosVDConstraintDataInspector::SChaosVDConstraintDataInspector()
```

[Разбор связанной реализации](symbols-0121.md#sym-120833)

<a id="sym-120860"></a>

## SChaosVDConstraintDataInspector::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 34 · function

```
SChaosVDConstraintDataInspector::SLATE_BEGIN_ARGS(SChaosVDConstraintDataInspector)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-120861"></a>

## SChaosVDConstraintDataInspector::~SChaosVDConstraintDataInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 40 · prototype

```
SLATE_END_ARGS () SChaosVDConstraintDataInspector::~SChaosVDConstraintDataInspector()
```

Реализация для этой записи пока не установлена.

<a id="sym-120862"></a>

## SChaosVDConstraintDataInspector::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 43 · prototype

```
void SChaosVDConstraintDataInspector::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDScene> & InScenePtr,const TSharedRef<SChaosVDMainTab> & InMainTab)
```

[Разбор связанной реализации](symbols-0121.md#sym-120835)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-120863"></a>

## SChaosVDConstraintDataInspector::SetConstraintDataToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 46 · prototype

```
void SChaosVDConstraintDataInspector::SetConstraintDataToInspect(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InDataSelectionHandle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120838)

Комментарий исходника

```
Sets a new query data to be inspected
```

<a id="sym-120864"></a>

## SChaosVDConstraintDataInspector::SetupWidgets

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 50 · prototype

```
void SChaosVDConstraintDataInspector::SetupWidgets()
```

[Разбор связанной реализации](symbols-0121.md#sym-120839)

<a id="sym-120865"></a>

## SChaosVDConstraintDataInspector::GenerateDetailsViewWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 52 · prototype

```
TSharedRef<SWidget> SChaosVDConstraintDataInspector::GenerateDetailsViewWidget(FMargin Margin)
```

[Разбор связанной реализации](symbols-0121.md#sym-120840)

<a id="sym-120866"></a>

## SChaosVDConstraintDataInspector::GenerateHeaderWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 53 · prototype

```
TSharedRef<SWidget> SChaosVDConstraintDataInspector::GenerateHeaderWidget(FMargin Margin)
```

[Разбор связанной реализации](symbols-0121.md#sym-120841)

<a id="sym-120867"></a>

## SChaosVDConstraintDataInspector::GetParticleName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 55 · prototype

```
FText SChaosVDConstraintDataInspector::GetParticleName(EChaosVDParticlePairIndex ParticleSlot) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120842)

<a id="sym-120868"></a>

## SChaosVDConstraintDataInspector::GetParticleName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 56 · prototype

```
FText SChaosVDConstraintDataInspector::GetParticleName(const EChaosVDParticlePairIndex ParticleSlot,const TSharedPtr<FChaosVDSolverDataSelectionHandle> & InSelectionHandle) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120843)

<a id="sym-120869"></a>

## SChaosVDConstraintDataInspector::CreateDataDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 58 · prototype

```
TSharedPtr<IStructureDetailsView> SChaosVDConstraintDataInspector::CreateDataDetailsView() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120856)

<a id="sym-120870"></a>

## SChaosVDConstraintDataInspector::GenerateParticleSelectorButtons

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 60 · prototype

```
TSharedRef<SWidget> SChaosVDConstraintDataInspector::GenerateParticleSelectorButtons()
```

[Разбор связанной реализации](symbols-0121.md#sym-120844)

<a id="sym-120871"></a>

## SChaosVDConstraintDataInspector::SelectParticleForCurrentSelectedData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 62 · prototype

```
FReply SChaosVDConstraintDataInspector::SelectParticleForCurrentSelectedData(EChaosVDParticlePairIndex ParticleSlot)
```

[Разбор связанной реализации](symbols-0121.md#sym-120845)

<a id="sym-120872"></a>

## SChaosVDConstraintDataInspector::HasCompatibleStructScopeView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 64 · prototype

```
bool SChaosVDConstraintDataInspector::HasCompatibleStructScopeView(const TSharedRef<FChaosVDSolverDataSelectionHandle> & InSelectionHandle) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120846)

<a id="sym-120873"></a>

## SChaosVDConstraintDataInspector::GetOutOfDateWarningVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 66 · prototype

```
EVisibility SChaosVDConstraintDataInspector::GetOutOfDateWarningVisibility() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120847)

<a id="sym-120874"></a>

## SChaosVDConstraintDataInspector::GetDetailsSectionVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 67 · prototype

```
EVisibility SChaosVDConstraintDataInspector::GetDetailsSectionVisibility() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120848)

<a id="sym-120875"></a>

## SChaosVDConstraintDataInspector::GetNothingSelectedMessageVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 68 · prototype

```
EVisibility SChaosVDConstraintDataInspector::GetNothingSelectedMessageVisibility() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120849)

<a id="sym-120876"></a>

## SChaosVDConstraintDataInspector::RegisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 70 · prototype

```
void SChaosVDConstraintDataInspector::RegisterSceneEvents()
```

[Разбор связанной реализации](symbols-0121.md#sym-120836)

<a id="sym-120877"></a>

## SChaosVDConstraintDataInspector::UnregisterSceneEvents

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 71 · prototype

```
void SChaosVDConstraintDataInspector::UnregisterSceneEvents() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120837)

<a id="sym-120878"></a>

## SChaosVDConstraintDataInspector::HandleSceneUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 73 · prototype

```
void SChaosVDConstraintDataInspector::HandleSceneUpdated()
```

[Разбор связанной реализации](symbols-0121.md#sym-120850)

<a id="sym-120879"></a>

## SChaosVDConstraintDataInspector::ClearInspector

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 75 · prototype

```
void SChaosVDConstraintDataInspector::ClearInspector()
```

[Разбор связанной реализации](symbols-0121.md#sym-120851)

<a id="sym-120880"></a>

## SChaosVDConstraintDataInspector::GetParticleName_Internal

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 77 · prototype

```
FText SChaosVDConstraintDataInspector::GetParticleName_Internal(int32 SolverID,int32 ParticleID) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120852)

<a id="sym-120881"></a>

## SChaosVDConstraintDataInspector::SelectParticle

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 79 · prototype

```
void SChaosVDConstraintDataInspector::SelectParticle(int32 SolverID,int32 ParticleID) const
```

[Разбор связанной реализации](symbols-0121.md#sym-120853)

<a id="sym-120882"></a>

## SChaosVDConstraintDataInspector::GetConstraintDataFromSelectionHandle

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 81 · prototype

```
FChaosVDConstraintDataWrapperBase * SChaosVDConstraintDataInspector::GetConstraintDataFromSelectionHandle() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120854)

<a id="sym-120883"></a>

## SChaosVDConstraintDataInspector::GetCurrentDataBeingInspected

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDConstraintDataInspector.h, строка 83 · prototype

```
const TSharedRef<FChaosVDSolverDataSelectionHandle> & SChaosVDConstraintDataInspector::GetCurrentDataBeingInspected() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120855)

<a id="sym-120884"></a>

## SChaosVDDetailsView::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDDetailsView.cpp, строка 8 · function

```
void SChaosVDDetailsView::Construct(const FArguments & InArgs,const TSharedRef<SChaosVDMainTab> & InMainTab)
```

AST · строки 8–38

```
10 Записывает в MainTabWeakPtr значение InMainTab
11 Записывает в DetailsView значение CreateObjectDetailsView()
12 Записывает в StructDetailsView значение CreateStructureDataDetailsView()
14 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SVerticalBox) .Visibility_Raw(this, &SChaosVDDetailsView::GetObjectDetailsVisibility) +SVerticalBox::Slot() .AutoHeight() +SVerticalBox::Slot() [ DetailsView.ToSharedRef() ] ] +SVerticalBox::Slot() [ SNew(SVerticalBox) .Visibility_Raw(this, &SChaosVDDetailsView::GetStructDetailsVisibility) +SVerticalBox::Slot() [ StructDetailsView->GetWidget().ToSharedRef() ] ] ]
```

<a id="sym-120885"></a>

## SChaosVDDetailsView::SetSelectedStruct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDDetailsView.cpp, строка 40 · function

```
void SChaosVDDetailsView::SetSelectedStruct(const TSharedPtr<FStructOnScope> & NewStruct)
```

AST · строки 40–47

```
43 Вызывает SetSelectedObject(nullptr)
45 Записывает в CurrentStructInView значение NewStruct
46 Вызывает StructDetailsView->SetStructureData(NewStruct)
```

<a id="sym-120886"></a>

## SChaosVDDetailsView::CreateObjectDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDDetailsView.cpp, строка 49 · function

```
TSharedPtr<IDetailsView> SChaosVDDetailsView::CreateObjectDetailsView()
```

AST · строки 49–67

```
51 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = MainTabWeakPtr.Pin();
52 Если (!MainTabPtr)
54   Возвращает nullptr
57 Объявляет — FDetailsViewArgs DetailsViewArgs;
58 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
59 Записывает в DetailsViewArgs.bLockable значение true
60 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
61 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
62 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение false
63 Записывает в DetailsViewArgs.bShowSectionSelector значение false
64 Записывает в DetailsViewArgs.bShowScrollBar значение true
66 Возвращает MainTabPtr->CreateDetailsView(DetailsViewArgs)
```

<a id="sym-120887"></a>

## SChaosVDDetailsView::CreateStructureDataDetailsView

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDDetailsView.cpp, строка 69 · function

```
TSharedPtr<IStructureDetailsView> SChaosVDDetailsView::CreateStructureDataDetailsView() const
```

AST · строки 69–85

```
71 Объявляет — TSharedPtr<SChaosVDMainTab> MainTabPtr = MainTabWeakPtr.Pin();
72 Если (!MainTabPtr)
74   Возвращает nullptr
77 Объявляет — const FStructureDetailsViewArgs StructDetailsViewArgs;
78 Объявляет — FDetailsViewArgs DetailsViewArgs;
79 Записывает в DetailsViewArgs.bShowOptions значение false
80 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
81 Записывает в DetailsViewArgs.bAllowSearch значение false
82 Записывает в DetailsViewArgs.bShowScrollBar значение true
84 Возвращает MainTabPtr->CreateStructureDetailsView(DetailsViewArgs,StructDetailsViewArgs, nullptr)
```

<a id="sym-120888"></a>

## SChaosVDDetailsView::GetStructDetailsVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDDetailsView.cpp, строка 87 · function

```
EVisibility SChaosVDDetailsView::GetStructDetailsVisibility() const
```

AST · строки 87–90

```
89 Возвращает CurrentStructInView.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-120889"></a>

## SChaosVDDetailsView::GetObjectDetailsVisibility

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDDetailsView.cpp, строка 92 · function

```
EVisibility SChaosVDDetailsView::GetObjectDetailsVisibility() const
```

AST · строки 92–95

```
94 Возвращает CurrentObjectInView.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-120890"></a>

## SChaosVDDetailsView::SetSelectedObject

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDDetailsView.cpp, строка 97 · function

```
void SChaosVDDetailsView::SetSelectedObject(UObject * NewObject)
```

AST · строки 97–111

```
100 Вызывает StructDetailsView->SetStructureData(nullptr)
101 Записывает в CurrentStructInView значение nullptr
103 Если (DetailsView->IsLocked())
105   Завершает вызов без значения
108 Записывает в CurrentObjectInView значение NewObject
110 Вызывает DetailsView->SetObject(NewObject, true)
```

<a id="sym-120891"></a>

## SChaosVDGameFramesPlaybackControls::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 5 · function

```
void SChaosVDGameFramesPlaybackControls::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDPlaybackController> & InPlaybackController)
```

AST · строки 5–24

```
7 Операция — this->ChildSlot [ SAssignNew(FramesTimelineWidget, SChaosVDTimelineWidget) .IsEnabled_Raw(this, &SChaosVDGameFramesPlaybackControls::CanPlayback) .IsPlaying_Raw(this, &SChaosVDGameFramesPlaybackControls::IsPlaying) .ButtonVisibilityFlags(EChaosVDTimelineElementIDFlags::AllPlayback) .OnFrameChanged_Raw(this, &SChaosVDGameFramesPlaybackControls::OnFrameSelectionUpdated) .OnButtonClicked(this, &SChaosVDGameFramesPlaybackControls::HandleFramePlaybackButtonClicked) .MinFrames_Raw(this, &SChaosVDGameFramesPlaybackControls::GetMinFrames) .MaxFrames_Raw(this, &SChaosVDGameFramesPlaybackControls::GetMaxFrames) .CurrentFrame_Raw(this, &SChaosVDGameFramesPlaybackControls::GetCurrentFrame) .ButtonEnabledFlags_Raw(this, &SChaosVDGameFramesPlaybackControls::GetElementEnabledFlags) .OnTimelineScrubStart(this, &SChaosVDGameFramesPlaybackControls::HandleTimelineScrubStart) .OnTimelineScrubEnd(this, &SChaosVDGameFramesPlaybackControls::HandleTimelineScrubEnd) ]
23 Вызывает RegisterNewController(InPlaybackController)
```

<a id="sym-120892"></a>

## SChaosVDGameFramesPlaybackControls::HandleTimelineScrubStart

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 26 · function

```
void SChaosVDGameFramesPlaybackControls::HandleTimelineScrubStart()
```

AST · строки 26–32

```
28 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
30   Вызывает PlaybackControllerPtr->SetScrubbingTimeline(true)
```

<a id="sym-120893"></a>

## SChaosVDGameFramesPlaybackControls::HandleTimelineScrubEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 34 · function

```
void SChaosVDGameFramesPlaybackControls::HandleTimelineScrubEnd()
```

AST · строки 34–40

```
36 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
38   Вызывает PlaybackControllerPtr->SetScrubbingTimeline(false)
```

<a id="sym-120894"></a>

## SChaosVDGameFramesPlaybackControls::OnFrameSelectionUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 42 · function

```
void SChaosVDGameFramesPlaybackControls::OnFrameSelectionUpdated(int32 NewFrameIndex)
```

AST · строки 42–50

```
44 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
46   Объявляет — constexpr int32 SolverStage = 0;
47   Вызывает PlaybackControllerPtr->TrySetActiveTrack(GameTrackInfoRef)
48   Вызывает PlaybackControllerPtr->GoToTrackFrameAndSync(GetInstigatorID(), EChaosVDTrackType::Game, FChaosVDPlaybackController::GameTrackID, NewFrameIndex, SolverStage)
```

<a id="sym-120895"></a>

## SChaosVDGameFramesPlaybackControls::RegisterNewController

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 52 · function

```
void SChaosVDGameFramesPlaybackControls::RegisterNewController(TWeakPtr<FChaosVDPlaybackController> NewController)
```

AST · строки 52–63

```
54 Вызывает FChaosVDPlaybackControllerObserver::RegisterNewController(NewController)
56 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
58   Если (TSharedPtr<FChaosVDTrackInfo> GameTrackInfoPtr = PlaybackControllerPtr->GetMutableTrackInfo(EChaosVDTrackType::Game, FChaosVDPlaybackController::GameTrackID))
60     Записывает в GameTrackInfoRef значение GameTrackInfoPtr.ToSharedRef()
```

<a id="sym-120896"></a>

## SChaosVDGameFramesPlaybackControls::HandleFramePlaybackButtonClicked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 65 · function

```
void SChaosVDGameFramesPlaybackControls::HandleFramePlaybackButtonClicked(EChaosVDPlaybackButtonsID ButtonID)
```

AST · строки 65–71

```
67 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
69   Вызывает PlaybackControllerPtr->HandleFramePlaybackControlInput(ButtonID, GameTrackInfoRef, GetInstigatorID())
```

<a id="sym-120897"></a>

## SChaosVDGameFramesPlaybackControls::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 73 · function

```
void SChaosVDGameFramesPlaybackControls::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InController)
```

AST · строки 73–82

```
75 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
77   Если (TSharedPtr<FChaosVDTrackInfo> GameTrackInfoPtr = PlaybackControllerPtr->GetMutableTrackInfo(EChaosVDTrackType::Game, FChaosVDPlaybackController::GameTrackID))
79     Записывает в GameTrackInfoRef значение GameTrackInfoPtr.ToSharedRef()
```

<a id="sym-120898"></a>

## SChaosVDGameFramesPlaybackControls::CanPlayback

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 84 · function

```
bool SChaosVDGameFramesPlaybackControls::CanPlayback() const
```

AST · строки 84–98

```
86 Объявляет — bool bCanControlPlayback = false;
87 Если (const TSharedPtr<FChaosVDPlaybackController> PlaybackControllerPtr = PlaybackController.Pin())
89   Если (PlaybackControllerPtr->IsRecordingLoaded() && GameTrackInfoRef->TrackType != EChaosVDTrackType::Invalid)
91     Объявляет — TSharedRef<FChaosVDTrackInfo> ActivePlaybackTrack = PlaybackControllerPtr->GetActiveTrackInfo();
92     Объявляет — bool bActiveTrackIsThisTrack = FChaosVDTrackInfo::AreSameTrack(ActivePlaybackTrack, GameTrackInfoRef);
93     Записывает в bCanControlPlayback значение bActiveTrackIsThisTrack || (!bActiveTrackIsThisTrack && !ActivePlaybackTrack->bIsPlaying)
97 Возвращает bCanControlPlayback
```

<a id="sym-120899"></a>

## SChaosVDGameFramesPlaybackControls::IsPlaying

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 100 · function

```
bool SChaosVDGameFramesPlaybackControls::IsPlaying() const
```

AST · строки 100–103

```
102 Возвращает GameTrackInfoRef->bIsPlaying
```

<a id="sym-120900"></a>

## SChaosVDGameFramesPlaybackControls::GetCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 105 · function

```
int32 SChaosVDGameFramesPlaybackControls::GetCurrentFrame() const
```

AST · строки 105–108

```
107 Возвращает GameTrackInfoRef->CurrentFrame >= 0 ? GameTrackInfoRef->CurrentFrame : 0
```

<a id="sym-120901"></a>

## SChaosVDGameFramesPlaybackControls::GetMinFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 110 · function

```
int32 SChaosVDGameFramesPlaybackControls::GetMinFrames() const
```

AST · строки 110–113

```
112 Возвращает 0
```

<a id="sym-120902"></a>

## SChaosVDGameFramesPlaybackControls::GetMaxFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 115 · function

```
int32 SChaosVDGameFramesPlaybackControls::GetMaxFrames() const
```

AST · строки 115–118

```
117 Возвращает GameTrackInfoRef->MaxFrames > 0 ? GameTrackInfoRef->MaxFrames - 1 : 0
```

<a id="sym-120903"></a>

## SChaosVDGameFramesPlaybackControls::GetElementEnabledFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.cpp, строка 120 · function

```
EChaosVDTimelineElementIDFlags SChaosVDGameFramesPlaybackControls::GetElementEnabledFlags() const
```

AST · строки 120–140

```
122 Объявляет — EChaosVDTimelineElementIDFlags EnabledButtonFlags = EChaosVDTimelineElementIDFlags::All;
123 Если (const TSharedPtr<FChaosVDPlaybackController> ControllerSharedPtr = PlaybackController.Pin())
125   Если (ControllerSharedPtr->IsPlayingLiveSession())
127     Объявляет — constexpr EChaosVDTimelineElementIDFlags PlaybackElementDisabledDuringLiveSession = EChaosVDTimelineElementIDFlags::Stop | EChaosVDTimelineElementIDFlags::Next | EChaosVDTimelineElementIDFlags::Prev;
128     Объявляет — constexpr EChaosVDTimelineElementIDFlags PlaybackElementDisabledDuringPausedLiveSession = EChaosVDTimelineElementIDFlags::Stop;
130     Вызывает EnumRemoveFlags(EnabledButtonFlags, IsPlaying() ? PlaybackElementDisabledDuringLiveSession : PlaybackElementDisabledDuringPausedLiveSession)
131     Возвращает EnabledButtonFlags
133   Иначе
135     Возвращает EnabledButtonFlags
139 Возвращает EnabledButtonFlags
```

<a id="sym-120904"></a>

## SChaosVDGameFramesPlaybackControls::SChaosVDGameFramesPlaybackControls

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 22 · function

```
SChaosVDGameFramesPlaybackControls::SChaosVDGameFramesPlaybackControls()
```

AST · строки 22–25

```
23 Инициализирует — : GameTrackInfoRef(MakeShared<FChaosVDTrackInfo>())
24 Пустое тело функции.
```

<a id="sym-120905"></a>

## SChaosVDGameFramesPlaybackControls::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 27 · function

```
SChaosVDGameFramesPlaybackControls::SLATE_BEGIN_ARGS(SChaosVDGameFramesPlaybackControls)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-120906"></a>

## SChaosVDGameFramesPlaybackControls::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 28 · prototype

```
SChaosVDGameFramesPlaybackControls::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-120907"></a>

## SChaosVDGameFramesPlaybackControls::OnFrameSelectionUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 33 · prototype

```
void SChaosVDGameFramesPlaybackControls::OnFrameSelectionUpdated(int32 NewFrameIndex)
```

[Разбор связанной реализации](symbols-0121.md#sym-120894)

<a id="sym-120908"></a>

## SChaosVDGameFramesPlaybackControls::RegisterNewController

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 35 · prototype

```
void SChaosVDGameFramesPlaybackControls::RegisterNewController(TWeakPtr<FChaosVDPlaybackController> NewController)
```

[Разбор связанной реализации](symbols-0121.md#sym-120895)

<a id="sym-120909"></a>

## SChaosVDGameFramesPlaybackControls::HandleFramePlaybackButtonClicked

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 37 · prototype

```
void SChaosVDGameFramesPlaybackControls::HandleFramePlaybackButtonClicked(EChaosVDPlaybackButtonsID ButtonID)
```

[Разбор связанной реализации](symbols-0121.md#sym-120896)

<a id="sym-120910"></a>

## SChaosVDGameFramesPlaybackControls::HandlePlaybackControllerDataUpdated

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 39 · prototype

```
void SChaosVDGameFramesPlaybackControls::HandlePlaybackControllerDataUpdated(TWeakPtr<FChaosVDPlaybackController> InController)
```

[Разбор связанной реализации](symbols-0121.md#sym-120897)

<a id="sym-120911"></a>

## SChaosVDGameFramesPlaybackControls::HandleTimelineScrubStart

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 41 · prototype

```
void SChaosVDGameFramesPlaybackControls::HandleTimelineScrubStart()
```

[Разбор связанной реализации](symbols-0121.md#sym-120892)

<a id="sym-120912"></a>

## SChaosVDGameFramesPlaybackControls::HandleTimelineScrubEnd

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 42 · prototype

```
void SChaosVDGameFramesPlaybackControls::HandleTimelineScrubEnd()
```

[Разбор связанной реализации](symbols-0121.md#sym-120893)

<a id="sym-120913"></a>

## SChaosVDGameFramesPlaybackControls::CanPlayback

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 44 · prototype

```
bool SChaosVDGameFramesPlaybackControls::CanPlayback() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120898)

<a id="sym-120914"></a>

## SChaosVDGameFramesPlaybackControls::IsPlaying

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 46 · prototype

```
bool SChaosVDGameFramesPlaybackControls::IsPlaying() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120899)

<a id="sym-120915"></a>

## SChaosVDGameFramesPlaybackControls::GetCurrentFrame

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 48 · prototype

```
int32 SChaosVDGameFramesPlaybackControls::GetCurrentFrame() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120900)

<a id="sym-120916"></a>

## SChaosVDGameFramesPlaybackControls::GetMinFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 49 · prototype

```
int32 SChaosVDGameFramesPlaybackControls::GetMinFrames() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120901)

<a id="sym-120917"></a>

## SChaosVDGameFramesPlaybackControls::GetMaxFrames

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 50 · prototype

```
int32 SChaosVDGameFramesPlaybackControls::GetMaxFrames() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120902)

<a id="sym-120918"></a>

## SChaosVDGameFramesPlaybackControls::GetElementEnabledFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGameFramesPlaybackControls.h, строка 51 · prototype

```
EChaosVDTimelineElementIDFlags SChaosVDGameFramesPlaybackControls::GetElementEnabledFlags() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120903)

<a id="sym-120919"></a>

## SChaosVDGeometryTree::SetDataToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 14 · function

```
void SChaosVDGeometryTree::SetDataToInspect(const FChaosVDSceneParticle * Particle)
```

AST · строки 14–19

```
16 Объявляет — bool bChangedParticle = SelectedParticle != Particle || !Particle;
17 Записывает в SelectedParticle значение Particle
18 Вызывает RefreshTreeData(bChangedParticle)
```

<a id="sym-120920"></a>

## SChaosVDGeometryTree::RefreshTreeData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 21 · function

```
void SChaosVDGeometryTree::RefreshTreeData(bool bRegenTree)
```

AST · строки 21–63

```
23 Если (bRegenTree)
25   Вызывает InternalGeometryTreeData.Reset()
27   Если (SelectedParticle)
29     Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
31       Объявляет — TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView> Root = SelectedParticle->GetRootImplicitView().Pin();
33       Объявляет — TSharedPtr<const FChaosVDParticleDataWrapper> ParticleData = SelectedParticle->GetParticleData();
34       Объявляет — Chaos::FConstImplicitObjectPtr RootGeometry = ScenePtr->GetUpdatedGeometry(ParticleData->GeometryHash);
36       Объявляет — TSharedPtr<FChaosVDGeometryTreeItem> NewTreeItem = MakeShared<FChaosVDGeometryTreeItem>();
37       Записывает в NewTreeItem->Name значение FText::FromString(SelectedParticle->GetDisplayName())
38       Записывает в NewTreeItem->Type значение Chaos::ImplicitObjectType::Unknown
41       Если (Root)
42         Вызывает GenerateTree(Root.Get(), NewTreeItem->Children)
44       Иначе
44         Если (RootGeometry)
45           Вызывает GenerateTree(RootGeometry, NewTreeItem->Children)
48       Вызывает InternalGeometryTreeData.Add(NewTreeItem)
52   Вызывает GeometryTreeWidget->SetTreeItemsSource(&InternalGeometryTreeData)
53   Вызывает ExpandAll(InternalGeometryTreeData)
55   Если (SelectedParticle && !SelectedParticle->GetSelectedMeshInstance().IsValid() && InternalGeometryTreeData.Num() > 0)
57     Вызывает GeometryTreeWidget->SetSelection(InternalGeometryTreeData[0])
61 Вызывает GeometryTreeWidget->RebuildList()
62 Вызывает GeometryTreeWidget->RequestTreeRefresh()
```

<a id="sym-120921"></a>

## SChaosVDGeometryTree::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 65 · function

```
void SChaosVDGeometryTree::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDScene> & InScenePtr)
```

AST · строки 65–123

```
67 Записывает в SceneWeakPtr значение InScenePtr
68 Записывает в GeometryItemSelectedDelegate значение InArgs._OnItemSelected
69 Записывает в GeometryItemFocusedDelegate значение InArgs._OnItemFocused
71 Объявляет — constexpr float BottomPadding = 2.0f;
72 Объявляет — constexpr float NoPadding = 0.0f;
73 Объявляет — constexpr float VerticalPadding = 0.0f;
75 Объявляет — static FMargin ColumnHeaderTextMargin(NoPadding, VerticalPadding);
77 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(NoPadding, NoPadding, NoPadding, BottomPadding) [ SAssignNew(GeometryTreeWidget, STreeView<TSharedPtr<FChaosVDGeometryTreeItem>>) .OnGenerateRow(this, &SChaosVDGeometryTree::GenerateGeometryDataRow) .OnSelectionChanged(this, &SChaosVDGeometryTree::GeometryTreeSelectionChanged) .OnGetChildren(this, &SChaosVDGeometryTree::OnGetChildrenForGeometryItem) .TreeItemsSource(&InternalGeometryTreeData) .OnMouseButtonDoubleClick(this, &SChaosVDGeometryTree::HandleFocusRequest) .SelectionMode(ESelectionMode::Type::Single) .HighlightParentNodesForSelection(true) .HeaderRow( SNew(SHeaderRow).Style(&FAppStyle::Get().GetWidgetStyle<FHeaderRowStyle>("PropertyTable.HeaderRow")) + SHeaderRow::Column(ColumnNames.Type) .SortMode(EColumnSortMode::None) .FillWidth(2) .HAlignCell(HAlign_Left) [ SNew(STextBlock) .Margin(ColumnHeaderTextMargin) .Text(LOCTEXT("ImplicitObjectTypeHeader", "Type")) ] + SHeaderRow::Column(ColumnNames.TraceType) .SortMode(EColumnSortMode::None) .FillWidth(1.5) .HAlignCell(HAlign_Left) [ SNew(STextBlock) .Margin(ColumnHeaderTextMargin) .Text(LOCTEXT("ImplicitObjectTraceTypeHeader", "Collision Trace Type")) ] + SHeaderRow::Column(ColumnNames.CollisionEnabled) .SortMode(EColumnSortMode::None) .FillWidth(1.5) .HAlignCell(HAlign_Left) [ SNew(STextBlock) .Margin(ColumnHeaderTextMargin) .Text(LOCTEXT("ImplicitObjectComplexityCollisionEnabled", "Collision Enabled")) ] ) ] ]
```

<a id="sym-120922"></a>

## SChaosVDGeometryTree::GenerateGeometryDataRow

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 125 · function

```
TSharedRef<ITableRow> SChaosVDGeometryTree::GenerateGeometryDataRow(TSharedPtr<FChaosVDGeometryTreeItem> GeometryData,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 125–143

```
127 Если (!GeometryData)
129   Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("SChaosVDGeometryHierarchyErrorMessage", "Failed to read data for solver.")) ] ]
141 Возвращает SNew(SChaosVDGeometryTreeRow, OwnerTable) .Item(GeometryData)
```

<a id="sym-120923"></a>

## SChaosVDGeometryTree::GeometryTreeSelectionChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 145 · function

```
void SChaosVDGeometryTree::GeometryTreeSelectionChanged(TSharedPtr<FChaosVDGeometryTreeItem> SelectedItem,ESelectInfo::Type Type)
```

AST · строки 145–149

```
147 Вызывает SelectItem(SelectedItem, Type)
148 Вызывает GeometryItemSelectedDelegate.ExecuteIfBound(SelectedItem, Type)
```

<a id="sym-120924"></a>

## SChaosVDGeometryTree::OnGetChildrenForGeometryItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 151 · function

```
void SChaosVDGeometryTree::OnGetChildrenForGeometryItem(TSharedPtr<FChaosVDGeometryTreeItem> GeomEntry,TArray<TSharedPtr<FChaosVDGeometryTreeItem>> & OutGeoms)
```

Передаёт управление OutGeoms.Append с аргументами GeomEntry->Children. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает OutGeoms.Append(GeomEntry->Children)
```

<a id="sym-120925"></a>

## SChaosVDGeometryTree::ExpandAll

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 156 · function

```
void SChaosVDGeometryTree::ExpandAll(const TArray<TSharedPtr<FChaosVDGeometryTreeItem>> & Items)
```

AST · строки 156–174

```
158 Перебор — for (const TSharedPtr<FChaosVDGeometryTreeItem>& Item : Items)
160   Если (SelectedParticle && SelectedParticle->GetSelectedMeshInstance().IsValid())
162     Если (TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView> View = Item->ItemWeakPtr.Pin())
164       Если (View->GetMeshData() == SelectedParticle->GetSelectedMeshInstance().Pin())
166         Вызывает GeometryTreeWidget->SetSelection(Item)
171   Вызывает GeometryTreeWidget->SetItemExpansion(Item, true)
172   Вызывает ExpandAll(Item->Children)
```

<a id="sym-120926"></a>

## SChaosVDGeometryTree::SelectItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 176 · function

```
void SChaosVDGeometryTree::SelectItem(const TSharedPtr<FChaosVDGeometryTreeItem> & ItemToSelect,ESelectInfo::Type Type)
```

AST · строки 176–205

```
178 Если (!ItemToSelect.IsValid() || Type == ESelectInfo::Direct)
180   Завершает вызов без значения
183 Если (const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin())
185   Объявляет — TSharedPtr<FChaosVDSceneParticle> ParticleInstance = ScenePtr->GetParticleInstance(SelectedParticle->GetParticleData()->SolverID, SelectedParticle->GetParticleData()->ParticleIndex);
187   Если (ParticleInstance)
189     Если (InternalGeometryTreeData.Num() > 0 && InternalGeometryTreeData[0] == ItemToSelect)
191       Вызывает Chaos::VisualDebugger::SelectParticleWithGeometryInstance(ScenePtr.ToSharedRef(), ParticleInstance.Get(), nullptr)
193     Иначе
195       Если (TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView> View = ItemToSelect->ItemWeakPtr.Pin())
197         Если (const TSharedPtr<FChaosVDInstancedMeshData> MeshDataHandle = View->GetMeshData())
199           Вызывает Chaos::VisualDebugger::SelectParticleWithGeometryInstance(ScenePtr.ToSharedRef(), ParticleInstance.Get(), MeshDataHandle)
```

<a id="sym-120927"></a>

## SChaosVDGeometryTree::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 207 · function

```
void SChaosVDGeometryTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 207–223

```
209 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
211 Если (SelectedParticle)
213   Объявляет — FChaosVDBaseSceneObject::EStreamingState NewParticleStreamingState = SelectedParticle->GetStreamingState();
216   Если (NewParticleStreamingState == FChaosVDBaseSceneObject::EStreamingState::Visible && ParticleStreamingState == FChaosVDBaseSceneObject::EStreamingState::Hidden)
218     Вызывает RefreshTreeData(true)
221   Записывает в ParticleStreamingState значение NewParticleStreamingState
```

<a id="sym-120928"></a>

## SChaosVDGeometryTree::HandleFocusRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 225 · function

```
void SChaosVDGeometryTree::HandleFocusRequest(TSharedPtr<FChaosVDGeometryTreeItem> InFocusedItem)
```

AST · строки 225–235

```
227 Вызывает GeometryItemFocusedDelegate.ExecuteIfBound(InFocusedItem)
228 Вызывает SelectItem(InFocusedItem, ESelectInfo::Type::Direct)
230 Объявляет — const TSharedPtr<FChaosVDScene> ScenePtr = SceneWeakPtr.Pin();
231 Если (ScenePtr && SelectedParticle)
233   Вызывает ScenePtr->OnFocusRequest().Broadcast(SelectedParticle->GetBoundingBox())
```

<a id="sym-120929"></a>

## SChaosVDGeometryTree::GenerateTree

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 237 · function

```
void SChaosVDGeometryTree::GenerateTree(Chaos::VD::FChaosVDImplicitObjectView * InLeafImplicitObject,TArray<TSharedPtr<FChaosVDGeometryTreeItem>> & Nodes)
```

AST · строки 237–275

```
239 Объявляет — using namespace Chaos;
241 Если (!InLeafImplicitObject)
243   Завершает вызов без значения
246 Объявляет — TSharedPtr<FChaosVDGeometryTreeItem> NewTreeItem = MakeShared<FChaosVDGeometryTreeItem>();
247 Записывает в NewTreeItem->Name значение FText::FromName(FImplicitObject::GetTypeName(InLeafImplicitObject->ImplicitObjectType))
248 Записывает в NewTreeItem->Type значение InLeafImplicitObject->ImplicitObjectType
250 Записывает в NewTreeItem->ItemWeakPtr значение InLeafImplicitObject->AsWeak()
252 Вызывает Nodes.Add(NewTreeItem)
254 Объявляет — TArray<TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView>>& Children = *InLeafImplicitObject->GetChildren();
256 Если (NewTreeItem->Type == Chaos::ImplicitObjectType::Transformed)
258   Если (Children.Num() == 1 && !(Children[0]->ImplicitObjectType == Chaos::ImplicitObjectType::Transformed))
260     Записывает в NewTreeItem->Name значение FText::FromString(FString(NewTreeItem->Name.ToString()).Append(" ").Append(FImplicitObject::GetTypeName(Children[0]->ImplicitObjectType).ToString()))
264 Если (InLeafImplicitObject->GetMeshData())
266   Объявляет — FChaosVDShapeCollisionData& Data = InLeafImplicitObject->GetMeshData()->GetGeometryCollisionData();
267   Записывает в NewTreeItem->CollisionEnabled значение UEnum::GetDisplayValueAsText(CollisionEnabledFromFlags(Data.bQueryCollision, Data.bSimCollision, Data.bIsProbe))
268   Записывает в NewTreeItem->TraceType значение UEnum::GetDisplayValueAsText(Data.CollisionTraceType)
271 Перебор — for (TSharedPtr<Chaos::VD::FChaosVDImplicitObjectView> Child : Children)
273   Вызывает GenerateTree(Child.Get(), NewTreeItem->Children)
```

<a id="sym-120930"></a>

## SChaosVDGeometryTree::GenerateTree

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.cpp, строка 277 · function

```
void SChaosVDGeometryTree::GenerateTree(const Chaos::FImplicitObject * InLeafImplicitObject,TArray<TSharedPtr<FChaosVDGeometryTreeItem>> & Nodes,int ShapeIndex)
```

AST · строки 277–346

```
279 Объявляет — using namespace Chaos;
281 Если (!InLeafImplicitObject || !SelectedParticle)
283   Завершает вызов без значения
286 Объявляет — TSharedPtr<FChaosVDGeometryTreeItem> NewTreeItem = MakeShared<FChaosVDGeometryTreeItem>();
287 Записывает в NewTreeItem->Name значение FText::FromName(InLeafImplicitObject->GetTypeName())
288 Записывает в NewTreeItem->Type значение GetInnerType(InLeafImplicitObject->GetType())
290 Вызывает Nodes.Add(NewTreeItem)
292 Объявляет — const EImplicitObjectType InnerType = GetInnerType(InLeafImplicitObject->GetType());
294 Если (InnerType == ImplicitObjectType::Union || InnerType == ImplicitObjectType::UnionClustered)
296   Если (const FImplicitObjectUnion* Union = InLeafImplicitObject->template AsA<FImplicitObjectUnion>())
298     Объявляет — const bool bIsRootUnion = ShapeIndex == 0;
299     Объявляет — const bool bIsCluster = InnerType == ImplicitObjectType::UnionClustered;
301     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < Union->GetObjects().Num(); ++ObjectIndex)
303       Объявляет — const FImplicitObjectPtr UnionImplicit = Union->GetObjects()[ObjectIndex];
305       Если (bIsRootUnion)
307         Если (bIsCluster)
311           Если (SelectedParticle->GetParticleData() && SelectedParticle->GetParticleData()->CollisionDataPerShape.Num() == 1)
313             Записывает в ShapeIndex значение 0
316         Иначе
318           Записывает в ShapeIndex значение ObjectIndex
322       Вызывает GenerateTree(UnionImplicit, NewTreeItem->Children, ShapeIndex)
326 Иначе
326   Если (InnerType == ImplicitObjectType::Transformed)
328     Если (const TImplicitObjectTransformed<FReal, 3>*Transformed = InLeafImplicitObject->template GetObject<TImplicitObjectTransformed<FReal, 3>>())
330       Если (Transformed->GetTransformedObject())
331         Записывает в NewTreeItem->Name значение FText::FromString(FString(NewTreeItem->Name.ToString()).Append(" ").Append(Transformed->GetTransformedObject()->GetTypeName().ToString()))
334       Вызывает GenerateTree(Transformed->GetTransformedObject(), NewTreeItem->Children, ShapeIndex)
337   Иначе
339     Если (SelectedParticle->GetParticleData() && SelectedParticle->GetParticleData()->CollisionDataPerShape.IsValidIndex(ShapeIndex))
341       Объявляет — const FChaosVDShapeCollisionData& Data = SelectedParticle->GetParticleData()->CollisionDataPerShape[ShapeIndex];
342       Записывает в NewTreeItem->TraceType значение UEnum::GetDisplayValueAsText(Data.CollisionTraceType)
343       Записывает в NewTreeItem->CollisionEnabled значение UEnum::GetDisplayValueAsText(CollisionEnabledFromFlags(Data.bQueryCollision, Data.bSimCollision, Data.bIsProbe))
```

<a id="sym-120931"></a>

## SChaosVDGeometryTree::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 41 · function

```
SChaosVDGeometryTree::SLATE_BEGIN_ARGS(SChaosVDGeometryTree)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-120932"></a>

## SChaosVDGeometryTree::SLATE_EVENT

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 42 · prototype

```
SChaosVDGeometryTree::SLATE_EVENT(FChaosVDGeometryTreeItemSelected,OnItemSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-120933"></a>

## SChaosVDGeometryTree::SelectItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 48 · prototype

```
void SChaosVDGeometryTree::SelectItem(const TSharedPtr<FChaosVDGeometryTreeItem> & ItemToSelect,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0121.md#sym-120926)

<a id="sym-120934"></a>

## SChaosVDGeometryTree::ExpandAll

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 50 · prototype

```
void SChaosVDGeometryTree::ExpandAll(const TArray<TSharedPtr<FChaosVDGeometryTreeItem>> & Items)
```

[Разбор связанной реализации](symbols-0121.md#sym-120925)

<a id="sym-120935"></a>

## SChaosVDGeometryTree::SetDataToInspect

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 52 · prototype

```
void SChaosVDGeometryTree::SetDataToInspect(const FChaosVDSceneParticle * Particle)
```

[Разбор связанной реализации](symbols-0121.md#sym-120919)

<a id="sym-120936"></a>

## SChaosVDGeometryTree::RefreshTreeData

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 54 · prototype

```
void SChaosVDGeometryTree::RefreshTreeData(bool bRegenTree)
```

[Разбор связанной реализации](symbols-0121.md#sym-120920)

<a id="sym-120937"></a>

## SChaosVDGeometryTree::Tick

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 56 · prototype

```
void SChaosVDGeometryTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0121.md#sym-120927)

<a id="sym-120938"></a>

## SChaosVDGeometryTree::HandleFocusRequest

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 60 · prototype

```
void SChaosVDGeometryTree::HandleFocusRequest(TSharedPtr<FChaosVDGeometryTreeItem> InFocusedItem)
```

[Разбор связанной реализации](symbols-0121.md#sym-120928)

<a id="sym-120939"></a>

## SChaosVDGeometryTree::GenerateGeometryDataRow

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 62 · prototype

```
TSharedRef<ITableRow> SChaosVDGeometryTree::GenerateGeometryDataRow(TSharedPtr<FChaosVDGeometryTreeItem> GeometryData,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0121.md#sym-120922)

<a id="sym-120940"></a>

## SChaosVDGeometryTree::GeometryTreeSelectionChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 64 · prototype

```
void SChaosVDGeometryTree::GeometryTreeSelectionChanged(TSharedPtr<FChaosVDGeometryTreeItem> SelectedItem,ESelectInfo::Type Type)
```

[Разбор связанной реализации](symbols-0121.md#sym-120923)

<a id="sym-120941"></a>

## SChaosVDGeometryTree::OnGetChildrenForGeometryItem

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 66 · prototype

```
void SChaosVDGeometryTree::OnGetChildrenForGeometryItem(TSharedPtr<FChaosVDGeometryTreeItem> GeomEntry,TArray<TSharedPtr<FChaosVDGeometryTreeItem>> & OutGeoms)
```

[Разбор связанной реализации](symbols-0121.md#sym-120924)

<a id="sym-120942"></a>

## SChaosVDGeometryTree::GenerateTree

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 68 · prototype

```
void SChaosVDGeometryTree::GenerateTree(Chaos::VD::FChaosVDImplicitObjectView * InLeafImplicitObject,TArray<TSharedPtr<FChaosVDGeometryTreeItem>> & Nodes)
```

[Разбор связанной реализации](symbols-0121.md#sym-120929)

<a id="sym-120943"></a>

## SChaosVDGeometryTree::GenerateTree

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTree.h, строка 70 · prototype

```
void SChaosVDGeometryTree::GenerateTree(const Chaos::FImplicitObject * InLeafImplicitObject,TArray<TSharedPtr<FChaosVDGeometryTreeItem>> & Nodes,int ShapeIndex=0)
```

[Разбор связанной реализации](symbols-0121.md#sym-120930)

<a id="sym-120944"></a>

## SChaosVDGeometryTreeRow::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.cpp, строка 15 · function

```
void SChaosVDGeometryTreeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 15–22

```
17 Записывает в Item значение InArgs._Item
18 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
21 Вызывает SMultiColumnTableRow<TSharedPtr<const FChaosVDGeometryTreeItem>>::Construct(Args, InOwnerTableView)
```

<a id="sym-120945"></a>

## SChaosVDGeometryTreeRow::GenerateWidgetForColumn

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.cpp, строка 24 · function

```
TSharedRef<SWidget> SChaosVDGeometryTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 24–72

```
26 Если (!Item)
28   Возвращает SNullWidget::NullWidget
31 Если (ColumnName == SChaosVDGeometryTree::ColumnNames.Type)
33   Объявляет — constexpr float NoPadding = 0.0f;
34   Объявляет — constexpr float ExpanderLeftPadding = 6.0f;
35   Объявляет — constexpr float ExpanderIndentAmount = 12.0f;
36   Возвращает SNew(SBox) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(ExpanderLeftPadding, NoPadding, NoPadding, NoPadding) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(ExpanderIndentAmount) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .IsEnabled(false) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SChaosVDGeometryTreeRow::GetTypeIcon) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ GenerateTextWidgetFromText(Item->Name) ] ]
61 Если (ColumnName == SChaosVDGeometryTree::ColumnNames.TraceType)
63   Возвращает GenerateTextWidgetFromText(Item->TraceType)
66 Если (ColumnName == SChaosVDGeometryTree::ColumnNames.CollisionEnabled)
68   Возвращает GenerateTextWidgetFromText(Item->CollisionEnabled)
71 Возвращает SNullWidget::NullWidget
```

<a id="sym-120946"></a>

## SChaosVDGeometryTreeRow::GetTypeIcon

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.cpp, строка 74 · function

```
const FSlateBrush * SChaosVDGeometryTreeRow::GetTypeIcon() const
```

AST · строки 74–122

```
76 Если (!Item)
78   Возвращает nullptr
81 Объявляет — Chaos::EImplicitObjectType Type = Item->Type;
83 Если (Item->Type == Chaos::ImplicitObjectType::Transformed && Item->Children.Num() == 1)
85   Записывает в Type значение Item->Children[0]->Type
88 Если (Type == Chaos::ImplicitObjectType::Box)
90   Возвращает FAppStyle::Get().GetBrush(TEXT("ClassIcon.Cube"))
92 Иначе
92   Если (Type == Chaos::ImplicitObjectType::Sphere)
94     Возвращает FAppStyle::Get().GetBrush(TEXT("ClassIcon.Sphere"))
96   Иначе
96     Если (Type == Chaos::ImplicitObjectType::TriangleMesh)
98       Возвращает FAppStyle::Get().GetBrush(TEXT("ClassIcon.StaticMesh"))
100     Иначе
100       Если (Type == Chaos::ImplicitObjectType::HeightField)
102         Возвращает FAppStyle::Get().GetBrush(TEXT("ClassIcon.Landscape"))
104       Иначе
104         Если (Type == Chaos::ImplicitObjectType::Capsule)
106           Возвращает FAppStyle::Get().GetBrush(TEXT("ClassIcon.TriggerCapsule"))
108         Иначе
108           Если (Type == Chaos::ImplicitObjectType::Convex)
110             Возвращает FAppStyle::Get().GetBrush(TEXT("ClassIcon.Cone"))
112           Иначе
112             Если (Type == Chaos::ImplicitObjectType::Union)
114               Возвращает FAppStyle::Get().GetBrush(TEXT("ClassIcon.GeometryCollection"))
116             Иначе
116               Если (Type == Chaos::ImplicitObjectType::Unknown)
118                 Возвращает FChaosVDStyle::Get().GetBrush(TEXT("RigidBodyIcon"))
121 Возвращает FAppStyle::Get().GetBrush(TEXT("ClassIcon.Sphere"))
```

<a id="sym-120947"></a>

## SChaosVDGeometryTreeRow::GenerateTextWidgetFromName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.cpp, строка 124 · function

```
TSharedRef<SWidget> SChaosVDGeometryTreeRow::GenerateTextWidgetFromName(FName Name)
```

AST · строки 124–127

```
126 Возвращает GenerateTextWidgetFromText(FText::FromName(Name))
```

<a id="sym-120948"></a>

## SChaosVDGeometryTreeRow::GenerateTextWidgetFromText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.cpp, строка 129 · function

```
TSharedRef<SWidget> SChaosVDGeometryTreeRow::GenerateTextWidgetFromText(const FText & Text)
```

AST · строки 129–138

```
131 Объявляет — constexpr float MarginLeft = 4.0f;
132 Объявляет — constexpr float NoMargin = 0.0f;
134 Возвращает SNew(STextBlock) .Margin(FMargin(MarginLeft, NoMargin, NoMargin, NoMargin)) .Text(Text) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis)
```

<a id="sym-120949"></a>

## SChaosVDGeometryTreeRow::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.h, строка 19 · function

```
SChaosVDGeometryTreeRow::SLATE_BEGIN_ARGS(SChaosVDGeometryTreeRow)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-120950"></a>

## SChaosVDGeometryTreeRow::SLATE_ARGUMENT

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.h, строка 22 · prototype

```
SChaosVDGeometryTreeRow::SLATE_ARGUMENT(TSharedPtr<FChaosVDGeometryTreeItem>,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-120951"></a>

## SChaosVDGeometryTreeRow::GenerateWidgetForColumn

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.h, строка 28 · prototype

```
TSharedRef<SWidget> SChaosVDGeometryTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120945)

<a id="sym-120952"></a>

## SChaosVDGeometryTreeRow::GenerateTextWidgetFromName

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.h, строка 32 · prototype

```
TSharedRef<SWidget> SChaosVDGeometryTreeRow::GenerateTextWidgetFromName(FName Name)
```

[Разбор связанной реализации](symbols-0121.md#sym-120947)

<a id="sym-120953"></a>

## SChaosVDGeometryTreeRow::GenerateTextWidgetFromText

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.h, строка 33 · prototype

```
TSharedRef<SWidget> SChaosVDGeometryTreeRow::GenerateTextWidgetFromText(const FText & Text)
```

[Разбор связанной реализации](symbols-0121.md#sym-120948)

<a id="sym-120954"></a>

## SChaosVDGeometryTreeRow::GetTypeIcon

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDGeometryTreeRow.h, строка 35 · prototype

```
const FSlateBrush * SChaosVDGeometryTreeRow::GetTypeIcon() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120946)

<a id="sym-120955"></a>

## SChaosVDLogBrowserToolbar::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 17 · function

```
void SChaosVDLogBrowserToolbar::Construct(const FArguments & InArgs,const TWeakPtr<SChaosVDRecordedLogBrowser> & InLogBrowserWeakPtr)
```

AST · строки 17–25

```
19 Записывает в LogBrowserInstanceWeakPtr значение InLogBrowserWeakPtr
21 Операция — ChildSlot [ GenerateMainToolbarWidget() ]
```

<a id="sym-120956"></a>

## SChaosVDLogBrowserToolbar::RegisterMainToolbarMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 27 · function

```
void SChaosVDLogBrowserToolbar::RegisterMainToolbarMenu()
```

AST · строки 27–50

```
29 Объявляет — const UToolMenus* ToolMenus = UToolMenus::Get();
30 Если (ToolMenus->IsMenuRegistered(SChaosVDRecordedLogBrowser::ToolBarName))
32   Завершает вызов без значения
35 Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(SChaosVDRecordedLogBrowser::ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
37 Объявляет — FToolMenuSection& MainSection = ToolBar->AddSection(TEXT("LogBrowser.Toolbar.FiltersSection"));
39 Вызывает MainSection.AddDynamicEntry(TEXT("MainSectionEntry"), FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& MenuSection) { const UChaosVDLogBrowserToolbarMenuContext* Context = MenuSection.FindContext<UChaosVDLogBrowserToolbarMenuContext>(); TSharedPtr<SChaosVDLogBrowserToolbar> ToolBarInstance = Context ? Context->ToolbarInstanceWeak.Pin() : nullptr; MenuSection.AddEntry(FToolMenuEntry::InitWidget("SearchBar", ToolBarInstance->GenerateSearchBarWidget(), FText::GetEmpty())); const FText FiltersMenuLabel = LOCTEXT("LogBrowserFiltersMenuLabel", "Filters"); constexpr bool bInOpenSubMenuOnClick = false; MenuSection.AddSubMenu(TEXT("Filters"), FiltersMenuLabel, LOCTEXT("LogBrowserFiltersSubMenuTooltip", "Hide logs based on their category"), FNewToolMenuDelegate::CreateSP(ToolBarInstance.ToSharedRef(), &SChaosVDLogBrowserToolbar::GenerateFiltersSubMenu, FiltersMenuLabel), bInOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Filter")); }))
```

<a id="sym-120957"></a>

## SChaosVDLogBrowserToolbar::RegisterMainToolbarMenu::__anond1c04e590102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 40 · function

```
SChaosVDLogBrowserToolbar::RegisterMainToolbarMenu::__anond1c04e590102(FToolMenuSection& MenuSection)
```

Лямбда AST · строки 40–49

```
39 Захват лямбды — []
41 Объявляет — const UChaosVDLogBrowserToolbarMenuContext* Context = MenuSection.FindContext<UChaosVDLogBrowserToolbarMenuContext>();
42 Объявляет — TSharedPtr<SChaosVDLogBrowserToolbar> ToolBarInstance = Context ? Context->ToolbarInstanceWeak.Pin() : nullptr;
44 Вызывает MenuSection.AddEntry(FToolMenuEntry::InitWidget("SearchBar", ToolBarInstance->GenerateSearchBarWidget(), FText::GetEmpty()))
46 Объявляет — const FText FiltersMenuLabel = LOCTEXT("LogBrowserFiltersMenuLabel", "Filters");
47 Объявляет — constexpr bool bInOpenSubMenuOnClick = false;
48 Вызывает MenuSection.AddSubMenu(TEXT("Filters"), FiltersMenuLabel, LOCTEXT("LogBrowserFiltersSubMenuTooltip", "Hide logs based on their category"), FNewToolMenuDelegate::CreateSP(ToolBarInstance.ToSharedRef(), &SChaosVDLogBrowserToolbar::GenerateFiltersSubMenu, FiltersMenuLabel), bInOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Filter"))
```

<a id="sym-120958"></a>

## SChaosVDLogBrowserToolbar::GenerateMainToolbarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 52 · function

```
TSharedRef<SWidget> SChaosVDLogBrowserToolbar::GenerateMainToolbarWidget()
```

AST · строки 52–64

```
54 Вызывает RegisterMainToolbarMenu()
56 Объявляет — FToolMenuContext MenuContext;
58 Объявляет — UChaosVDLogBrowserToolbarMenuContext* CommonContextObject = NewObject<UChaosVDLogBrowserToolbarMenuContext>();
59 Записывает в CommonContextObject->ToolbarInstanceWeak значение SharedThis(this)
61 Вызывает MenuContext.AddObject(CommonContextObject)
63 Возвращает UToolMenus::Get()->GenerateWidget(SChaosVDRecordedLogBrowser::ToolBarName, MenuContext)
```

<a id="sym-120959"></a>

## SChaosVDLogBrowserToolbar::GenerateSearchBarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 66 · function

```
TSharedRef<SWidget> SChaosVDLogBrowserToolbar::GenerateSearchBarWidget()
```

AST · строки 66–79

```
68 Объявляет — TSharedPtr<SWidget> SearchBox = SNew(SBox) .MinDesiredWidth(400.0f) [ SNew(SSearchBox) .HintText(FText::FromString(TEXT("Search by message, category or verbosity..."))) .OnTextChanged(this, &SChaosVDLogBrowserToolbar::HandleSearchTextChanged) .DelayChangeNotificationsWhileTyping(true) ];
78 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-120960"></a>

## SChaosVDLogBrowserToolbar::GenerateCategoriesSubMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 81 · function

```
void SChaosVDLogBrowserToolbar::GenerateCategoriesSubMenu(UToolMenu * Menu)
```

AST · строки 81–114

```
83 Объявляет — const UChaosVDLogBrowserToolbarMenuContext* Context = Menu ? Menu->FindContext<UChaosVDLogBrowserToolbarMenuContext>() : nullptr;
84 Объявляет — TSharedPtr<SChaosVDLogBrowserToolbar> ToolBarInstance = Context ? Context->ToolbarInstanceWeak.Pin() : nullptr;
86 Если (TSharedPtr<SChaosVDRecordedLogBrowser> LogBrowserInstance = ToolBarInstance ? ToolBarInstance->LogBrowserInstanceWeakPtr.Pin() : nullptr)
88   Объявляет — bool bHasCategories = false;
89   Вызывает LogBrowserInstance->EnumerateNonEmptyCategories([ToolBarInstance, Menu, &bHasCategories](const SChaosVDRecordedLogBrowser::FCategorizedItemsContainer& InCategoryContainer) { FText CategoryNameAsText = FText::FromName(InCategoryContainer.CategoryName); FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( NAME_None, CategoryNameAsText, FText::Format(LOCTEXT("LogCategoryTooltip", "Enable/disable the {0} category"), CategoryNameAsText), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(ToolBarInstance.ToSharedRef(), &SChaosVDLogBrowserToolbar::ToggleCategoryEnabledState, InCategoryContainer.CategoryName), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateSP(ToolBarInstance.ToSharedRef(), &SChaosVDLogBrowserToolbar::IsCategoryEnabled, InCategoryContainer.CategoryName)), EUserInterfaceActionType::ToggleButton); Menu->AddMenuEntry(NAME_None, Entry); bHasCategories = true; })
105   Если (!bHasCategories)
107     Объявляет — FText ErrorLabel = LOCTEXT("EmptyCategoryListLabel", "No Categories Available");
108     Объявляет — TSharedRef<SWidget> EmptyCategoriesWidget = SNew(STextBlock) .Margin(FMargin(4.0f,0.0f)) .Text(ErrorLabel);
111     Вызывает Menu->AddMenuEntry(NAME_Name, FToolMenuEntry::InitWidget(NAME_None, EmptyCategoriesWidget, FText::GetEmpty()))
```

<a id="sym-120961"></a>

## SChaosVDLogBrowserToolbar::GenerateCategoriesSubMenu::__anond1c04e590202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 90 · function

```
SChaosVDLogBrowserToolbar::GenerateCategoriesSubMenu::__anond1c04e590202(const SChaosVDRecordedLogBrowser::FCategorizedItemsContainer& InCategoryContainer)
```

Лямбда AST · строки 90–103

```
89 Захват лямбды — [ToolBarInstance, Menu, &bHasCategories]
91 Объявляет — FText CategoryNameAsText = FText::FromName(InCategoryContainer.CategoryName);
92 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitMenuEntry( NAME_None, CategoryNameAsText, FText::Format(LOCTEXT("LogCategoryTooltip", "Enable/disable the {0} category"), CategoryNameAsText), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(ToolBarInstance.ToSharedRef(), &SChaosVDLogBrowserToolbar::ToggleCategoryEnabledState, InCategoryContainer.CategoryName), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateSP(ToolBarInstance.ToSharedRef(), &SChaosVDLogBrowserToolbar::IsCategoryEnabled, InCategoryContainer.CategoryName)), EUserInterfaceActionType::ToggleButton);
100 Вызывает Menu->AddMenuEntry(NAME_None, Entry)
102 Записывает в bHasCategories значение true
```

<a id="sym-120962"></a>

## SChaosVDLogBrowserToolbar::GenerateCategoriesSubMenu::__anond1c04e590202::__anond1c04e590302

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 98 · function

```
SChaosVDLogBrowserToolbar::GenerateCategoriesSubMenu::__anond1c04e590202::__anond1c04e590302()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает true
```

<a id="sym-120963"></a>

## SChaosVDLogBrowserToolbar::GenerateFiltersSubMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 116 · function

```
void SChaosVDLogBrowserToolbar::GenerateFiltersSubMenu(UToolMenu * Menu,FText FiltersMenuLabel)
```

AST · строки 116–145

```
118 Объявляет — const UChaosVDLogBrowserToolbarMenuContext* Context = Menu ? Menu->FindContext<UChaosVDLogBrowserToolbarMenuContext>() : nullptr;
119 Объявляет — TSharedPtr<SChaosVDLogBrowserToolbar> ToolBarInstance = Context ? Context->ToolbarInstanceWeak.Pin() : nullptr;
121 Если (TSharedPtr<SChaosVDRecordedLogBrowser> LogBrowserInstance = ToolBarInstance ? ToolBarInstance->LogBrowserInstanceWeakPtr.Pin() : nullptr)
123   Объявляет — FToolMenuSection& Section = Menu->AddSection(TEXT("LogBrowser.Toolbar.Filters"), FiltersMenuLabel);
125   Вызывает Section.AddMenuEntry( NAME_None, LOCTEXT("LogBrowserShowAllCategories", "Show All"), LOCTEXT("LogBrowserShowAllCategories_Tooltip", "Filter the Recorded Output Log to show all categories"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(LogBrowserInstance.ToSharedRef(), &SChaosVDRecordedLogBrowser::ToggleShowAllCategories), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateSP(LogBrowserInstance.ToSharedRef(), &SChaosVDRecordedLogBrowser::GetShowAllCategories)), EUserInterfaceActionType::ToggleButton )
136   Вызывает Section.AddSubMenu(TEXT("LogBrowser.Toolbar.Filters.Categories"), LOCTEXT("LogBrowserFiltersSubMenuLabel", "Categories"), FText::GetEmpty(), FNewToolMenuDelegate::CreateSP(ToolBarInstance.ToSharedRef(), &SChaosVDLogBrowserToolbar::GenerateCategoriesSubMenu))
138   Объявляет — FToolMenuSection& VerbositySection = Menu->AddSection(TEXT("LogBrowser.Toolbar.Verbosity"), LOCTEXT("LogBrowserMenuVerbosityLabel", "Verbosity"));
139   Объявляет — TSharedRef<SWidget> VerbosityFlagsWidget = SNew(SChaosVDEnumFlagsMenu<EChaosVDLogVerbosityFlags>) .CurrentValue_Raw(ToolBarInstance.Get(), &SChaosVDLogBrowserToolbar::GetVerbosityFlags) .OnEnumSelectionChanged_Raw(ToolBarInstance.Get(), &SChaosVDLogBrowserToolbar::SetVerbosityFlags);
143   Вызывает VerbositySection.AddEntry(FToolMenuEntry::InitWidget("VerbosityFlags", VerbosityFlagsWidget, FText::GetEmpty()))
```

<a id="sym-120964"></a>

## SChaosVDLogBrowserToolbar::GenerateFiltersSubMenu::__anond1c04e590402

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 131 · function

```
SChaosVDLogBrowserToolbar::GenerateFiltersSubMenu::__anond1c04e590402
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — []
131 Возвращает true
```

<a id="sym-120965"></a>

## SChaosVDLogBrowserToolbar::ToggleCategoryEnabledState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 147 · function

```
void SChaosVDLogBrowserToolbar::ToggleCategoryEnabledState(FName CategoryName)
```

AST · строки 147–153

```
149 Если (const TSharedPtr<SChaosVDRecordedLogBrowser>& LogBrowserInstance = LogBrowserInstanceWeakPtr.Pin())
151   Вызывает LogBrowserInstance->ToggleCategoryEnabled(CategoryName)
```

<a id="sym-120966"></a>

## SChaosVDLogBrowserToolbar::IsCategoryEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 155 · function

```
bool SChaosVDLogBrowserToolbar::IsCategoryEnabled(FName CategoryName)
```

AST · строки 155–163

```
157 Если (const TSharedPtr<SChaosVDRecordedLogBrowser>& LogBrowserInstance = LogBrowserInstanceWeakPtr.Pin())
159   Возвращает LogBrowserInstance->IsCategoryEnabled(CategoryName)
162 Возвращает false
```

<a id="sym-120967"></a>

## SChaosVDLogBrowserToolbar::SetVerbosityFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 165 · function

```
void SChaosVDLogBrowserToolbar::SetVerbosityFlags(EChaosVDLogVerbosityFlags NewFlags)
```

AST · строки 165–171

```
167 Если (const TSharedPtr<SChaosVDRecordedLogBrowser>& LogBrowserInstance = LogBrowserInstanceWeakPtr.Pin())
169   Вызывает LogBrowserInstance->SetVerbosityFlags(NewFlags)
```

<a id="sym-120968"></a>

## SChaosVDLogBrowserToolbar::GetVerbosityFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 173 · function

```
EChaosVDLogVerbosityFlags SChaosVDLogBrowserToolbar::GetVerbosityFlags() const
```

AST · строки 173–181

```
175 Если (const TSharedPtr<SChaosVDRecordedLogBrowser>& LogBrowserInstance = LogBrowserInstanceWeakPtr.Pin())
177   Возвращает LogBrowserInstance->GetVerbosityFlags()
180 Возвращает EChaosVDLogVerbosityFlags::None
```

<a id="sym-120969"></a>

## SChaosVDLogBrowserToolbar::HandleSearchTextChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.cpp, строка 183 · function

```
void SChaosVDLogBrowserToolbar::HandleSearchTextChanged(const FText & Text)
```

AST · строки 183–189

```
185 Если (const TSharedPtr<SChaosVDRecordedLogBrowser>& LogBrowserInstance = LogBrowserInstanceWeakPtr.Pin())
187   Вызывает LogBrowserInstance->HandleSearchTextChanged(Text)
```

<a id="sym-120970"></a>

## SChaosVDLogBrowserToolbar::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 28 · function

```
SChaosVDLogBrowserToolbar::SLATE_BEGIN_ARGS(SChaosVDLogBrowserToolbar)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-120971"></a>

## SChaosVDLogBrowserToolbar::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 31 · prototype

```
SChaosVDLogBrowserToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-120972"></a>

## SChaosVDLogBrowserToolbar::RegisterMainToolbarMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 36 · prototype

```
void SChaosVDLogBrowserToolbar::RegisterMainToolbarMenu()
```

[Разбор связанной реализации](symbols-0121.md#sym-120956)

<a id="sym-120973"></a>

## SChaosVDLogBrowserToolbar::GenerateMainToolbarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 38 · prototype

```
TSharedRef<SWidget> SChaosVDLogBrowserToolbar::GenerateMainToolbarWidget()
```

[Разбор связанной реализации](symbols-0121.md#sym-120958)

<a id="sym-120974"></a>

## SChaosVDLogBrowserToolbar::GenerateSearchBarWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 39 · prototype

```
TSharedRef<SWidget> SChaosVDLogBrowserToolbar::GenerateSearchBarWidget()
```

[Разбор связанной реализации](symbols-0121.md#sym-120959)

<a id="sym-120975"></a>

## SChaosVDLogBrowserToolbar::GenerateCategoriesSubMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 41 · prototype

```
void SChaosVDLogBrowserToolbar::GenerateCategoriesSubMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-0121.md#sym-120960)

<a id="sym-120976"></a>

## SChaosVDLogBrowserToolbar::GenerateFiltersSubMenu

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 42 · prototype

```
void SChaosVDLogBrowserToolbar::GenerateFiltersSubMenu(UToolMenu * Menu,FText FiltersMenuLabel)
```

[Разбор связанной реализации](symbols-0121.md#sym-120963)

<a id="sym-120977"></a>

## SChaosVDLogBrowserToolbar::ToggleCategoryEnabledState

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 44 · prototype

```
void SChaosVDLogBrowserToolbar::ToggleCategoryEnabledState(FName CategoryName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120965)

<a id="sym-120978"></a>

## SChaosVDLogBrowserToolbar::IsCategoryEnabled

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 45 · prototype

```
bool SChaosVDLogBrowserToolbar::IsCategoryEnabled(FName CategoryName)
```

[Разбор связанной реализации](symbols-0121.md#sym-120966)

<a id="sym-120979"></a>

## SChaosVDLogBrowserToolbar::SetVerbosityFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 47 · prototype

```
void SChaosVDLogBrowserToolbar::SetVerbosityFlags(EChaosVDLogVerbosityFlags NewFlags)
```

[Разбор связанной реализации](symbols-0121.md#sym-120967)

<a id="sym-120980"></a>

## SChaosVDLogBrowserToolbar::GetVerbosityFlags

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 48 · prototype

```
EChaosVDLogVerbosityFlags SChaosVDLogBrowserToolbar::GetVerbosityFlags() const
```

[Разбор связанной реализации](symbols-0121.md#sym-120968)

<a id="sym-120981"></a>

## SChaosVDLogBrowserToolbar::HandleSearchTextChanged

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDLogBrowserToolbar.h, строка 52 · prototype

```
void SChaosVDLogBrowserToolbar::HandleSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0121.md#sym-120969)

<a id="sym-120982"></a>

## SChaosVDMainTab::Construct

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 86 · function

```
void SChaosVDMainTab::Construct(const FArguments & InArgs,TSharedPtr<FChaosVDEngine> InChaosVDEngine)
```

AST · строки 86–225

```
88 Записывает в ChaosVDEngine значение InChaosVDEngine
90 Записывает в EditorModeTools значение MakeShared<FChaosVDEditorModeTools>(InChaosVDEngine->GetCurrentScene())
92 Записывает в GlobalCommandList значение MakeShared<FUICommandList>()
94 Вызывает BindUICommands(GlobalCommandList.ToSharedRef())
96 Вызывает EditorModeTools->SetToolkitHost(StaticCastSharedRef<SChaosVDMainTab>(AsShared()))
97 Записывает в OwnerTab значение InArgs._OwnerTab
99 Вызывает RegisterComponentVisualizer(UChaosVDSolverCollisionDataComponent::StaticClass()->GetFName(), MakeShared<FChaosVDSolverCollisionDataComponentVisualizer>())
100 Вызывает RegisterComponentVisualizer(UChaosVDSceneQueryDataComponent::StaticClass()->GetFName(), MakeShared<FChaosVDSceneQueryDataComponentVisualizer>())
101 Вызывает RegisterComponentVisualizer(UChaosVDParticleDataComponent::StaticClass()->GetFName(), MakeShared<FChaosVDParticleDataComponentVisualizer>())
102 Вызывает RegisterComponentVisualizer(UChaosVDSolverJointConstraintDataComponent::StaticClass()->GetFName(), MakeShared<FChaosVDJointConstraintsDataComponentVisualizer>())
103 Вызывает RegisterComponentVisualizer(UChaosVDSolverCharacterGroundConstraintDataComponent::StaticClass()->GetFName(), MakeShared<FChaosVDCharacterGroundConstraintDataComponentVisualizer>())
105 Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([this](const TSharedRef<FChaosVDExtension>& Extension) { Extension->RegisterComponentVisualizers(StaticCastSharedRef<SChaosVDMainTab>(AsShared())); return true; })
111 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(InArgs._OwnerTab.ToSharedRef()).ToSharedPtr()
113 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateSP(this, &SChaosVDMainTab::HandlePersistLayout))
115 Вызывает RegisterTabSpawner<FChaosVDWorldOutlinerTab>(FChaosVDTabID::WorldOutliner)
116 Вызывает RegisterTabSpawner<FChaosVDObjectDetailsTab>(FChaosVDTabID::DetailsPanel)
117 Вызывает RegisterTabSpawner<FChaosVDOutputLogTab>(FChaosVDTabID::OutputLog)
118 Вызывает RegisterTabSpawner<FChaosVDPlaybackViewportTab>(FChaosVDTabID::PlaybackViewport)
119 Вызывает RegisterTabSpawner<FChaosVDSolversTracksTab>(FChaosVDTabID::SolversTrack)
120 Вызывает RegisterTabSpawner<FChaosVDCollisionDataDetailsTab>(FChaosVDTabID::CollisionDataDetails)
121 Вызывает RegisterTabSpawner<FChaosVDSceneQueryDataInspectorTab>(FChaosVDTabID::SceneQueryDataDetails)
122 Вызывает RegisterTabSpawner<FChaosVDConstraintDataInspectorTab>(FChaosVDTabID::ConstraintsInspector)
123 Вызывает RegisterTabSpawner<FChaosVDSceneQueryBrowserTab>(FChaosVDTabID::SceneQueryBrowser)
124 Вызывает RegisterTabSpawner<FChaosVDRecordedLogTab>(FChaosVDTabID::RecordedOutputLog)
126 Записывает в IndependentDetailsPanelManager значение MakeShared<FChaosVDIndependentDetailsPanelManager>(StaticCastSharedRef<SChaosVDMainTab>(AsShared()))
128 Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([this](const TSharedRef<FChaosVDExtension>& Extension) { Extension->RegisterCustomTabSpawners(StaticCastSharedRef<SChaosVDMainTab>(AsShared())); return true; })
134 Записывает в StatusBarID значение FName(FChaosVDTabID::StatusBar.ToString() + InChaosVDEngine->GetInstanceGuid().ToString())
136 Объявляет — TSharedPtr<SWidget> StatusBarWidget;
138 Если (UStatusBarSubsystem* StatusBarSubsystem = GEditor ? GEditor->GetEditorSubsystem<UStatusBarSubsystem>() : nullptr)
140   Объявляет — using namespace UE::Editor::Toolbars;
141   Объявляет — ECreateStatusBarOptions StatusBarOptions = ECreateStatusBarOptions::HideContentBrowser | ECreateStatusBarOptions::HideOutputLog| ECreateStatusBarOptions::HideSourceControl;
143   Записывает в StatusBarWidget значение StatusBarSubsystem->MakeStatusBarWidget(StatusBarID, TabManager->GetOwnerTab().ToSharedRef(), StatusBarOptions)
145   Вызывает ExtendStatusToolbar()
147 Иначе
151   Записывает в StatusBarWidget значение SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("MainTabStatusBarError", " There was an issue trying to get the status bar ready. The status bar will not be available")) ]
159   Вызывает UE_LOGF(LogChaosVDEditor, Error, "[%ls] Failed to obtain the status bar subsystem - The status bar will not be available", ANSI_TO_TCHAR(__FUNCTION__))
162 Вызывает GenerateMainWindowMenu()
164 Операция — ChildSlot [ // Row between the tab and main content SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // Create the Main Toolbar SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image(&FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar").BackgroundBrush) ] + SOverlay::Slot() [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) [ GenerateMainToolbarWidget() ] ] ] ] // Main Visual Debugger Interface content +SVerticalBox::Slot() .Padding(FMargin(0.0f,5.0f,0.0f,0.0f)) [ TabManager->RestoreFrom(FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, GenerateDefaultLayout()), TabManager->GetOwnerTab()->GetParentWindow()).ToSharedRef() ] +SVerticalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoHeight() [ StatusBarWidget.ToSharedRef() ] ]
207 Вызывает FChaosVDExtensionsManager::Get().OnExtensionRegistered().AddSP(this, &SChaosVDMainTab::HandlePostInitializationExtensionRegistered)
210 Вызывает TabManager->TryInvokeTab(FChaosVDTabID::SolversTrack)
211 Вызывает TabManager->TryInvokeTab(FChaosVDTabID::DetailsPanel)
213 Вызывает FChaosVDExtensionsManager::Get().EnumerateExtensions([this](const TSharedRef<FChaosVDExtension>& Extension) { Extension->PostMainTabInitialization(StaticCastSharedRef<SChaosVDMainTab>(AsShared())); return true; })
219 Вызывает SetUpDisableCPUThrottlingDelegate()
221 Если (TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
223   Вызывает RemoteSessionManager->StartSessionDiscovery(Chaos::VD::DebuggerGuid)
```

<a id="sym-120983"></a>

## SChaosVDMainTab::Construct::__anon67dc32fc0102

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 106 · function

```
SChaosVDMainTab::Construct::__anon67dc32fc0102(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — [this]
107 Вызывает Extension->RegisterComponentVisualizers(StaticCastSharedRef<SChaosVDMainTab>(AsShared()))
108 Возвращает true
```

<a id="sym-120984"></a>

## SChaosVDMainTab::Construct::__anon67dc32fc0202

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 129 · function

```
SChaosVDMainTab::Construct::__anon67dc32fc0202(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [this]
130 Вызывает Extension->RegisterCustomTabSpawners(StaticCastSharedRef<SChaosVDMainTab>(AsShared()))
131 Возвращает true
```

<a id="sym-120985"></a>

## SChaosVDMainTab::Construct::__anon67dc32fc0302

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 214 · function

```
SChaosVDMainTab::Construct::__anon67dc32fc0302(const TSharedRef<FChaosVDExtension>& Extension)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — [this]
215 Вызывает Extension->PostMainTabInitialization(StaticCastSharedRef<SChaosVDMainTab>(AsShared()))
216 Возвращает true
```

<a id="sym-120986"></a>

## SChaosVDMainTab::~SChaosVDMainTab

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 227 · function

```
SChaosVDMainTab::~SChaosVDMainTab()
```

AST · строки 227–244

```
229 Если (TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
231   Вызывает RemoteSessionManager->StopSessionDiscovery(Chaos::VD::DebuggerGuid)
234 Вызывает FChaosVDExtensionsManager::Get().OnExtensionRegistered().RemoveAll(this)
235 Вызывает CleanUpDisableCPUThrottlingDelegate()
237 Если (UToolMenus* ToolMenus = UToolMenus::Get())
239   Если (ToolMenus->IsMenuRegistered(MainMenuName))
241     Вызывает ToolMenus->RemoveMenu(MainMenuName)
```

<a id="sym-120987"></a>

## SChaosVDMainTab::AddViewportOverlayWidget

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 246 · function

```
void SChaosVDMainTab::AddViewportOverlayWidget(TSharedRef<SWidget> InOverlaidWidget,int32 ZOrder,TSharedPtr<IAssetViewport> InViewport)
```

AST · строки 246–262

```
248 Если (InViewport)
250   Вызывает InViewport->AddOverlayWidget(InOverlaidWidget, ZOrder)
251   Завершает вызов без значения
255 Объявляет — TSharedPtr<FChaosVDPlaybackViewportTab> PlaybackViewportTab = GetTabSpawnerInstance<FChaosVDPlaybackViewportTab>(FChaosVDTabID::PlaybackViewport).Pin();
256 Объявляет — TSharedPtr<SChaosVDPlaybackViewport> PlaybackViewportWidget = PlaybackViewportTab ? PlaybackViewportTab->GetPlaybackViewportWidget().Pin() : nullptr;
257 Если (PlaybackViewportWidget)
259   Вызывает PlaybackViewportWidget->AddViewportOverlayWidget(InOverlaidWidget, ZOrder)
```

<a id="sym-120988"></a>

## SChaosVDMainTab::ExtendMainToolbar

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 264 · function

```
void SChaosVDMainTab::ExtendMainToolbar()
```

AST · строки 264–281

```
266 Если (!RecordingControls)
268   Если (TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
270     Записывает в RecordingControls значение MakeShared<FChaosVDRecordingControls>(StaticCastSharedRef<SChaosVDMainTab>(AsShared()), RemoteSessionManager.ToSharedRef())
271     Вызывает RecordingControls->Initialize()
275 Если (RecordingControls)
277   Вызывает RecordingControls->AddToMenu(MainToolBarName)
280 Вызывает AddSettingsMenu()
```

<a id="sym-120989"></a>

## SChaosVDMainTab::ExtendStatusToolbar

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 283 · function

```
void SChaosVDMainTab::ExtendStatusToolbar()
```

AST · строки 283–302

```
285 Если (TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> RemoteSessionManager = FChaosVDEngineEditorBridge::Get().GetSessionsManager())
287   Объявляет — FName StatusBarToolbarID = FName(StatusBarID.ToString() + TEXT(".Toolbar"));
289   Если (UToolMenu* StatusToolBarMenu = UToolMenus::Get()->ExtendMenu(StatusBarToolbarID))
291     Объявляет — FToolMenuSection& ConnectionStatusSection = StatusToolBarMenu->AddSection("ConnectionStatus");
293     Объявляет — constexpr bool bNoIndent = true;
294     Объявляет — constexpr bool bSearchable = false;
295     Вызывает ConnectionStatusSection.AddEntry(FToolMenuEntry::InitWidget("ConnectionStatusBar" , SNew(UE::TraceBasedDebuggers::SConnectionStatusBar, Chaos::VD::DebuggerGuid, RemoteSessionManager.ToSharedRef()) , FText::GetEmpty() , bNoIndent , bSearchable))
```

<a id="sym-120990"></a>

## SChaosVDMainTab::BindUICommands

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 304 · function

```
void SChaosVDMainTab::BindUICommands(const TSharedRef<FUICommandList> & InGlobalUICommandsRef)
```

AST · строки 304–335

```
306 Объявляет — const FChaosVDCommands& Commands = FChaosVDCommands::Get();
308 Объявляет — FUIAction OpenFileAction;
309 Вызывает OpenFileAction.ExecuteAction.BindSPLambda(SharedThis(this), [this] { BrowseAndOpenChaosVDRecording(); })
313 Вызывает InGlobalUICommandsRef->MapAction(Commands.OpenFile, OpenFileAction)
315 Объявляет — FUIAction CombineOpenFilesAction;
316 Вызывает CombineOpenFilesAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDMainTab::CombineOpenSessions)
317 Вызывает CombineOpenFilesAction.CanExecuteAction.BindSP(GetChaosVDEngineInstance(), &FChaosVDEngine::CanCombineOpenSessions)
318 Вызывает InGlobalUICommandsRef->MapAction(Commands.CombineOpenFiles, CombineOpenFilesAction)
320 Объявляет — FUIAction BrowseLiveSessionsAction;
321 Вызывает BrowseLiveSessionsAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDMainTab::BrowseLiveSessionsFromTraceStore)
322 Вызывает InGlobalUICommandsRef->MapAction(Commands.BrowseLiveSessions, BrowseLiveSessionsAction)
324 Объявляет — FUIAction DisconnectFromLiveSessionAction;
325 Вызывает DisconnectFromLiveSessionAction.ExecuteAction.BindSP(SharedThis(this), &SChaosVDMainTab::HandleDisconnectSessionClicked)
326 Вызывает InGlobalUICommandsRef->MapAction(Commands.DisconnectFromLiveSession, DisconnectFromLiveSessionAction)
328 Объявляет — FUIAction OpenSceneQueryBrowserAction;
329 Вызывает OpenSceneQueryBrowserAction.ExecuteAction.BindSPLambda(SharedThis(this), [this]() { TabManager->TryInvokeTab(FChaosVDTabID::SceneQueryBrowser); })
334 Вызывает InGlobalUICommandsRef->MapAction(Commands.OpenSceneQueryBrowser, OpenSceneQueryBrowserAction)
```

<a id="sym-120991"></a>

## SChaosVDMainTab::BindUICommands::__anon67dc32fc0402

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 310 · function

```
SChaosVDMainTab::BindUICommands::__anon67dc32fc0402
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [this]
311 Вызывает BrowseAndOpenChaosVDRecording()
```

<a id="sym-120992"></a>

## SChaosVDMainTab::BindUICommands::__anon67dc32fc0502

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 330 · function

```
SChaosVDMainTab::BindUICommands::__anon67dc32fc0502()
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [this]
331 Вызывает TabManager->TryInvokeTab(FChaosVDTabID::SceneQueryBrowser)
```

<a id="sym-120993"></a>

## SChaosVDMainTab::BringToFront

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 337 · function

```
void SChaosVDMainTab::BringToFront()
```

AST · строки 337–346

```
339 Если (TabManager.IsValid())
341   Если (const TSharedPtr<SDockTab> TabPtr = OwnerTab.Pin())
343     Вызывает TabManager->DrawAttention(TabPtr.ToSharedRef())
```

<a id="sym-120994"></a>

## SChaosVDMainTab::OnToolkitHostingStarted

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 348 · function

```
void SChaosVDMainTab::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 348–350

```
349 Пустое тело функции.
```

<a id="sym-120995"></a>

## SChaosVDMainTab::OnToolkitHostingFinished

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 352 · function

```
void SChaosVDMainTab::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 352–354

```
353 Пустое тело функции.
```

<a id="sym-120996"></a>

## SChaosVDMainTab::GetWorld

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 356 · function

```
UWorld * SChaosVDMainTab::GetWorld() const
```

AST · строки 356–359

```
358 Возвращает GetChaosVDEngineInstance()->GetCurrentScene()->GetUnderlyingWorld()
```

<a id="sym-120997"></a>

## SChaosVDMainTab::GetScene

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 361 · function

```
TSharedPtr<FChaosVDScene> SChaosVDMainTab::GetScene()
```

AST · строки 361–364

```
363 Возвращает GetChaosVDEngineInstance()->GetCurrentScene()
```

<a id="sym-120998"></a>

## SChaosVDMainTab::GetEditorModeManager

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 366 · function

```
FEditorModeTools & SChaosVDMainTab::GetEditorModeManager() const
```

Границы Ctags с фрагментами · строки 366–370

```
368 Операция — check(EditorModeTools.IsValid()) return *EditorModeTools
```

<a id="sym-120999"></a>

## SChaosVDMainTab::FindComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 372 · function

```
TSharedPtr<FComponentVisualizer> SChaosVDMainTab::FindComponentVisualizer(UClass * ClassPtr)
```

AST · строки 372–382

```
374 Объявляет — TSharedPtr<FComponentVisualizer> Visualizer;
375 Цикл с условием — while (!Visualizer.IsValid() && (ClassPtr != nullptr) && (ClassPtr != UActorComponent::StaticClass()))
377   Записывает в Visualizer значение FindComponentVisualizer(ClassPtr->GetFName())
378   Записывает в ClassPtr значение ClassPtr->GetSuperClass()
381 Возвращает Visualizer
```

<a id="sym-121000"></a>

## SChaosVDMainTab::FindComponentVisualizer

Plugins/ChaosVD/Source/ChaosVD/Private/Widgets/SChaosVDMainTab.cpp, строка 384 · function

```
TSharedPtr<FComponentVisualizer> SChaosVDMainTab::FindComponentVisualizer(FName ClassName)
```

AST · строки 384–389

```
386 Объявляет — TSharedPtr<FComponentVisualizer>* FoundVisualizer = ComponentVisualizersMap.Find(ClassName);
388 Возвращает FoundVisualizer ? *FoundVisualizer : nullptr
```

