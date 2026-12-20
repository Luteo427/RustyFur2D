# Записи 1429001–1430000

[По модулям](README.md) · [Предыдущий том](symbols-1429.md) · [Следующий том](symbols-1431.md)

<a id="sym-1429001"></a>

## FFoliageTypeObject::GetInstance

Source/Runtime/Foliage/Private/FoliageTypeObject.cpp, строка 42 · function

```
const UFoliageType * FFoliageTypeObject::GetInstance() const
```

AST · строки 42–45

```
44 Возвращает TypeInstance
```

<a id="sym-1429002"></a>

## FFoliageTypeObject::ContainsValidInstance

Source/Runtime/Foliage/Private/FoliageTypeObject.cpp, строка 47 · function

```
bool FFoliageTypeObject::ContainsValidInstance() const
```

Результат определяет оператор != для левого операнда TypeInstance и правого операнда nullptr.

AST · строки 47–50

```
49 Возвращает TypeInstance != nullptr
```

<a id="sym-1429003"></a>

## FFoliageTypeObject::HasFoliageType

Source/Runtime/Foliage/Private/FoliageTypeObject.cpp, строка 52 · function

```
bool FFoliageTypeObject::HasFoliageType() const
```

Результат определяет оператор != для левого операнда FoliageTypeObject и правого операнда nullptr.

AST · строки 52–55

```
54 Возвращает FoliageTypeObject != nullptr
```

<a id="sym-1429004"></a>

## FFoliageTypeObject::IsDirty

Source/Runtime/Foliage/Private/FoliageTypeObject.cpp, строка 57 · function

```
bool FFoliageTypeObject::IsDirty() const
```

AST · строки 57–61

```
60 Возвращает (!TypeInstance || TypeInstance->ChangeCount != TypeInstance->GetClass()->GetDefaultObject<UFoliageType>()->ChangeCount)
```

<a id="sym-1429005"></a>

## FFoliageTypeObject::SetClean

Source/Runtime/Foliage/Private/FoliageTypeObject.cpp, строка 63 · function

```
void FFoliageTypeObject::SetClean()
```

AST · строки 63–69

```
65 Если (TypeInstance)
67   Записывает в TypeInstance->ChangeCount значение TypeInstance->GetClass()->GetDefaultObject<UFoliageType>()->ChangeCount
```

<a id="sym-1429006"></a>

## FFoliageTypeObject::PostSerialize

Source/Runtime/Foliage/Private/FoliageTypeObject.cpp, строка 72 · function

```
void FFoliageTypeObject::PostSerialize(const FArchive & Ar)
```

AST · строки 72–82

```
74 Если (Ar.UEVer() < VER_UE4_FOLIAGE_WITH_ASSET_OR_CLASS)
77   Если (Type_DEPRECATED)
79     Записывает в FoliageTypeObject значение Type_DEPRECATED->ClassGeneratedBy
```

<a id="sym-1429007"></a>

## UGrassInstancedStaticMeshComponent::SupportsWorldPositionOffsetVelocity

Source/Runtime/Foliage/Private/GrassInstancedStaticMeshComponent.cpp, строка 15 · function

```
bool UGrassInstancedStaticMeshComponent::SupportsWorldPositionOffsetVelocity() const
```

AST · строки 15–18

```
17 Возвращает CVarEnableGrassInstancedWPOVelocity.GetValueOnAnyThread() && Super::SupportsWorldPositionOffsetVelocity()
```

<a id="sym-1429008"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 70 · prototype

```
DEFINE_LOG_CATEGORY(LogInstancedFoliage)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1429009"></a>

## FoliageElementUtil::FoliageInstanceElementsEnabled

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 103 · function

```
bool FoliageElementUtil::FoliageInstanceElementsEnabled()
```

AST · строки 103–106

```
105 Возвращает SMInstanceElementDataUtil::SMInstanceElementsEnabled() && GEnableFoliageInstanceElements != 0
```

<a id="sym-1429010"></a>

## FFoliageStaticMesh::FFoliageStaticMesh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 115 · function

```
FFoliageStaticMesh::FFoliageStaticMesh(FFoliageInfo * Info,UHierarchicalInstancedStaticMeshComponent * InComponent)
```

AST · строки 115–125

```
116 Инициализирует — : FFoliageImpl(Info) , Component(InComponent) #if WITH_EDITOR , UpdateDepth(0) , bPreviousValue(false) , bInvalidateLightingCache(false)
123 Пустое тело функции.
```

<a id="sym-1429011"></a>

## FFoliageStaticMesh::~FFoliageStaticMesh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 127 · prototype

```
FFoliageStaticMesh::~FFoliageStaticMesh()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429102)

<a id="sym-1429012"></a>

## FFoliageStaticMesh::AddReferencedObjects

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 137 · prototype

```
void FFoliageStaticMesh::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429103)

<a id="sym-1429013"></a>

## FFoliageStaticMesh::Serialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 138 · prototype

```
void FFoliageStaticMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429104)

<a id="sym-1429014"></a>

## FFoliageStaticMesh::IsInitialized

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 141 · function

```
bool FFoliageStaticMesh::IsInitialized() const
```

Результат определяет оператор != для левого операнда Component и правого операнда nullptr.

AST · строки 141–141

```
141 Возвращает Component != nullptr
```

<a id="sym-1429015"></a>

## FFoliageStaticMesh::Initialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 142 · prototype

```
void FFoliageStaticMesh::Initialize(const UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429109)

<a id="sym-1429016"></a>

## FFoliageStaticMesh::Uninitialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 143 · prototype

```
void FFoliageStaticMesh::Uninitialize()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429110)

<a id="sym-1429017"></a>

## FFoliageStaticMesh::Reapply

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 144 · prototype

```
void FFoliageStaticMesh::Reapply(const UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429142)

<a id="sym-1429018"></a>

## FFoliageStaticMesh::GetInstanceCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 145 · prototype

```
int32 FFoliageStaticMesh::GetInstanceCount() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429111)

<a id="sym-1429019"></a>

## FFoliageStaticMesh::PreAddInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 146 · prototype

```
void FFoliageStaticMesh::PreAddInstances(const UFoliageType * FoliageType,int32 Count)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429112)

<a id="sym-1429020"></a>

## FFoliageStaticMesh::AddInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 147 · prototype

```
void FFoliageStaticMesh::AddInstance(const FFoliageInstance & NewInstance)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429113)

<a id="sym-1429021"></a>

## FFoliageStaticMesh::RemoveInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 148 · prototype

```
void FFoliageStaticMesh::RemoveInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429114)

<a id="sym-1429022"></a>

## FFoliageStaticMesh::SetInstanceWorldTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 149 · prototype

```
void FFoliageStaticMesh::SetInstanceWorldTransform(int32 InstanceIndex,const FTransform & Transform,bool bTeleport)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429115)

<a id="sym-1429023"></a>

## FFoliageStaticMesh::GetInstanceWorldTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 150 · prototype

```
FTransform FFoliageStaticMesh::GetInstanceWorldTransform(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429116)

<a id="sym-1429024"></a>

## FFoliageStaticMesh::PostUpdateInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 151 · prototype

```
void FFoliageStaticMesh::PostUpdateInstances()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429117)

<a id="sym-1429025"></a>

## FFoliageStaticMesh::IsOwnedComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 152 · prototype

```
bool FFoliageStaticMesh::IsOwnedComponent(const UPrimitiveComponent * PrimitiveComponent) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429118)

<a id="sym-1429026"></a>

## FFoliageStaticMesh::SelectAllInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 154 · prototype

```
void FFoliageStaticMesh::SelectAllInstances(bool bSelect)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429119)

<a id="sym-1429027"></a>

## FFoliageStaticMesh::SelectInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 155 · prototype

```
void FFoliageStaticMesh::SelectInstance(bool bSelect,int32 Index)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429120)

<a id="sym-1429028"></a>

## FFoliageStaticMesh::SelectInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 156 · prototype

```
void FFoliageStaticMesh::SelectInstances(bool bSelect,const TSet<int32> & SelectedIndices)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429121)

<a id="sym-1429029"></a>

## FFoliageStaticMesh::GetInstanceIndexFrom

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 157 · prototype

```
int32 FFoliageStaticMesh::GetInstanceIndexFrom(const UPrimitiveComponent * PrimitiveComponent,int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429122)

<a id="sym-1429030"></a>

## FFoliageStaticMesh::GetSelectionBoundingBox

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 158 · prototype

```
FBox FFoliageStaticMesh::GetSelectionBoundingBox(const TSet<int32> & SelectedIndices) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429123)

<a id="sym-1429031"></a>

## FFoliageStaticMesh::ApplySelection

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 159 · prototype

```
void FFoliageStaticMesh::ApplySelection(bool bApply,const TSet<int32> & SelectedIndices)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429124)

<a id="sym-1429032"></a>

## FFoliageStaticMesh::ClearSelection

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 160 · prototype

```
void FFoliageStaticMesh::ClearSelection(const TSet<int32> & SelectedIndices)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429125)

<a id="sym-1429033"></a>

## FFoliageStaticMesh::ForEachSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 162 · prototype

```
void FFoliageStaticMesh::ForEachSMInstance(TFunctionRef<bool (FSMInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429126)

<a id="sym-1429034"></a>

## FFoliageStaticMesh::ForEachSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 163 · prototype

```
void FFoliageStaticMesh::ForEachSMInstance(int32 InstanceIndex,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429127)

<a id="sym-1429035"></a>

## FFoliageStaticMesh::BeginUpdate

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 165 · prototype

```
void FFoliageStaticMesh::BeginUpdate()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429128)

<a id="sym-1429036"></a>

## FFoliageStaticMesh::EndUpdate

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 166 · prototype

```
void FFoliageStaticMesh::EndUpdate()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429129)

<a id="sym-1429037"></a>

## FFoliageStaticMesh::Refresh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 167 · prototype

```
void FFoliageStaticMesh::Refresh(bool Async,bool Force)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429130)

<a id="sym-1429038"></a>

## FFoliageStaticMesh::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 168 · prototype

```
void FFoliageStaticMesh::OnHiddenEditorViewMaskChanged(uint64 InHiddenEditorViews)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429131)

<a id="sym-1429039"></a>

## FFoliageStaticMesh::PreEditUndo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 169 · prototype

```
void FFoliageStaticMesh::PreEditUndo(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429132)

<a id="sym-1429040"></a>

## FFoliageStaticMesh::PostEditUndo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 170 · prototype

```
void FFoliageStaticMesh::PostEditUndo(FFoliageInfo * InInfo,UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429133)

<a id="sym-1429041"></a>

## FFoliageStaticMesh::NotifyFoliageTypeWillChange

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 171 · prototype

```
void FFoliageStaticMesh::NotifyFoliageTypeWillChange(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429134)

<a id="sym-1429042"></a>

## FFoliageStaticMesh::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 172 · prototype

```
bool FFoliageStaticMesh::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429135)

<a id="sym-1429043"></a>

## FFoliageStaticMesh::EnterEditMode

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 173 · prototype

```
void FFoliageStaticMesh::EnterEditMode()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429136)

<a id="sym-1429044"></a>

## FFoliageStaticMesh::ExitEditMode

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 174 · prototype

```
void FFoliageStaticMesh::ExitEditMode()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429137)

<a id="sym-1429045"></a>

## FFoliageStaticMesh::HandleComponentMeshBoundsChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 176 · prototype

```
void FFoliageStaticMesh::HandleComponentMeshBoundsChanged(const FBoxSphereBounds & NewBounds)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429139)

<a id="sym-1429046"></a>

## FFoliageStaticMesh::GetOverlappingSphereCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 179 · prototype

```
int32 FFoliageStaticMesh::GetOverlappingSphereCount(const FSphere & Sphere) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429105)

<a id="sym-1429047"></a>

## FFoliageStaticMesh::GetOverlappingBoxCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 180 · prototype

```
int32 FFoliageStaticMesh::GetOverlappingBoxCount(const FBox & Box) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429106)

<a id="sym-1429048"></a>

## FFoliageStaticMesh::GetOverlappingBoxTransforms

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 181 · prototype

```
void FFoliageStaticMesh::GetOverlappingBoxTransforms(const FBox & Box,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429107)

<a id="sym-1429049"></a>

## FFoliageStaticMesh::GetOverlappingMeshCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 182 · prototype

```
void FFoliageStaticMesh::GetOverlappingMeshCount(const FSphere & Sphere,TMap<UStaticMesh *,int32> & OutCounts) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429108)

<a id="sym-1429050"></a>

## FFoliageStaticMesh::UpdateComponentSettings

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 184 · prototype

```
void FFoliageStaticMesh::UpdateComponentSettings(const UFoliageType_InstancedStaticMesh * InSettings)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429141)

<a id="sym-1429051"></a>

## FFoliageStaticMesh::CheckComponentClass

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 186 · prototype

```
void FFoliageStaticMesh::CheckComponentClass(const UFoliageType_InstancedStaticMesh * InSettings)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429140)

Комментарий исходника

```
Recreate the component if the FoliageType's ComponentClass doesn't match the Component's class
```

<a id="sym-1429052"></a>

## FFoliageStaticMesh::CreateNewComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 187 · prototype

```
void FFoliageStaticMesh::CreateNewComponent(const UFoliageType * InSettings)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429138)

<a id="sym-1429053"></a>

## FFoliageStaticMesh::CanEditSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 191 · prototype

```
bool FFoliageStaticMesh::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429146)

Комментарий исходника

```
~ ISMInstanceManager interface
```

<a id="sym-1429054"></a>

## FFoliageStaticMesh::CanMoveSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 192 · prototype

```
bool FFoliageStaticMesh::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType WorldType) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429147)

<a id="sym-1429055"></a>

## FFoliageStaticMesh::GetSMInstanceTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 193 · prototype

```
bool FFoliageStaticMesh::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429148)

<a id="sym-1429056"></a>

## FFoliageStaticMesh::SetSMInstanceTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 194 · prototype

```
bool FFoliageStaticMesh::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429149)

<a id="sym-1429057"></a>

## FFoliageStaticMesh::NotifySMInstanceMovementStarted

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 195 · prototype

```
void FFoliageStaticMesh::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429150)

<a id="sym-1429058"></a>

## FFoliageStaticMesh::NotifySMInstanceMovementOngoing

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 196 · prototype

```
void FFoliageStaticMesh::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429151)

<a id="sym-1429059"></a>

## FFoliageStaticMesh::NotifySMInstanceMovementEnded

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 197 · prototype

```
void FFoliageStaticMesh::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429152)

<a id="sym-1429060"></a>

## FFoliageStaticMesh::NotifySMInstanceSelectionChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 198 · prototype

```
void FFoliageStaticMesh::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429153)

<a id="sym-1429061"></a>

## FFoliageStaticMesh::DeleteSMInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 199 · prototype

```
bool FFoliageStaticMesh::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429154)

<a id="sym-1429062"></a>

## FFoliageStaticMesh::DuplicateSMInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 200 · prototype

```
bool FFoliageStaticMesh::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429155)

<a id="sym-1429063"></a>

## FFoliageStaticMesh::SMInstanceIdToFoliageInstanceId

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 203 · prototype

```
FFoliageInstanceId FFoliageStaticMesh::SMInstanceIdToFoliageInstanceId(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429143)

<a id="sym-1429064"></a>

## FFoliageStaticMesh::SMInstanceIdsToFoliageInstanceIds

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 204 · prototype

```
TArray<FFoliageInstanceId> FFoliageStaticMesh::SMInstanceIdsToFoliageInstanceIds(TArrayView<const FSMInstanceId> InstanceIds) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429144)

<a id="sym-1429065"></a>

## FoliageUtil::GetCullDistance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 210 · function

```
FInt32Interval FoliageUtil::GetCullDistance(const UFoliageType * FoliageType,float CullDistanceScale)
```

AST · строки 210–218

```
212 Если (!FoliageType->bEnableCullDistanceScaling)
214   Возвращает FoliageType->CullDistance
217 Возвращает FInt32Interval(static_cast<int32>(FoliageType->CullDistance.Min * CullDistanceScale), static_cast<int32>(FoliageType->CullDistance.Max * CullDistanceScale))
```

<a id="sym-1429066"></a>

## FoliageUtil::UpdateComponentCullDistance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 220 · function

```
void FoliageUtil::UpdateComponentCullDistance(const UFoliageType * FoliageType,UHierarchicalInstancedStaticMeshComponent * Component,float CullDistanceScale)
```

AST · строки 220–225

```
222 Объявляет — const FInt32Interval ScaledCullDistance = GetCullDistance(FoliageType, CullDistanceScale);
224 Вызывает Component->SetCullDistances(ScaledCullDistance.Min, ScaledCullDistance.Max)
```

<a id="sym-1429067"></a>

## FoliageUtil::CVarSinkFunction

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 228 · function

```
void FoliageUtil::CVarSinkFunction()
```

AST · строки 228–257

```
230 Объявляет — static float CachedCullDistanceScale = 1.0f;
231 Объявляет — float CullDistanceScale = CVarFoliageCullDistanceScale.GetValueOnGameThread();
233 Если (CullDistanceScale != CachedCullDistanceScale)
235   Записывает в CachedCullDistanceScale значение CullDistanceScale
236   Записывает в CullDistanceScale значение FMath::Clamp(CullDistanceScale, 0.0f, 1.0f)
238   Перебор — for (const AInstancedFoliageActor* IFA : TObjectRange<AInstancedFoliageActor>(RF_ClassDefaultObject | RF_ArchetypeObject, true, EInternalObjectFlags::Garbage))
240     Перебор — for (const TPair<UFoliageType*, TUniqueObj<FFoliageInfo>>& Pair : IFA->GetFoliageInfos())
242       Если (Pair.Key && Pair.Key->bEnableCullDistanceScaling)
244         Если (Pair.Value->Type == EFoliageImplType::StaticMesh)
246           Объявляет — FFoliageStaticMesh* FoliageStaticMesh = StaticCast<FFoliageStaticMesh*>(Pair.Value->Implementation.Get());
248           Если (FoliageStaticMesh->Component != nullptr)
250             Вызывает FoliageUtil::UpdateComponentCullDistance(Pair.Key, FoliageStaticMesh->Component, CullDistanceScale)
```

<a id="sym-1429068"></a>

## FoliageUtil::CVarSink

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 259 · prototype

```
FAutoConsoleVariableSink FoliageUtil::CVarSink(FConsoleCommandDelegate::CreateStatic (& CVarSinkFunction))
```

Реализация для этой записи пока не установлена.

<a id="sym-1429069"></a>

## FFoliagePlacementUtil::GetRandomSeedForPosition

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 266 · function

```
int32 FFoliagePlacementUtil::GetRandomSeedForPosition(const FVector2D & Position)
```

AST · строки 266–273

```
269 Объявляет — int64 Xcm = FMath::RoundToInt(Position.X);
270 Объявляет — int64 Ycm = FMath::RoundToInt(Position.Y);
272 Возвращает HashCombine(GetTypeHash(Xcm), GetTypeHash(Ycm))
```

<a id="sym-1429070"></a>

## operator <<

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 277 · function

```
FArchive & operator <<(FArchive & Ar,FFoliageInstance_Deprecated & Instance)
```

Границы Ctags · строки 277–313

```
279 Операция — Ar << Instance.Base
280 Операция — Ar << Instance.Location
281 Операция — Ar << Instance.Rotation
282 Операция — Ar << Instance.DrawScale3D
284 Если (Ar.CustomVer(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageUsingHierarchicalISMC)
286   Объявляет — int32 OldClusterIndex;
287   Операция — Ar << OldClusterIndex
288   Операция — Ar << Instance.PreAlignRotation
289   Операция — Ar << Instance.Flags
291   Если (OldClusterIndex == INDEX_NONE)
294     Обновляет Instance.Flags операцией |= с FOLIAGE_InstanceDeleted
297 Иначе
299   Операция — Ar << Instance.PreAlignRotation
300   Операция — Ar << Instance.Flags
303 Операция — Ar << Instance.ZOffset
305 Ветка препроцессора — #if WITH_EDITORONLY_DATA
306   Если (!Ar.ArIsFilterEditorOnly && Ar.CustomVer(FFoliageCustomVersion::GUID) >= FFoliageCustomVersion::ProceduralGuid)
308     Операция — Ar << Instance.ProceduralGuid
312 Возвращает Ar
```

<a id="sym-1429071"></a>

## operator <<

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 318 · function

```
FArchive & operator <<(FArchive & Ar,FFoliageInstance & Instance)
```

Границы Ctags · строки 318–330

```
320 Операция — Ar << Instance.Location
321 Операция — Ar << Instance.Rotation
322 Операция — Ar << Instance.DrawScale3D
323 Операция — Ar << Instance.PreAlignRotation
324 Операция — Ar << Instance.ProceduralGuid
325 Операция — Ar << Instance.Flags
326 Операция — Ar << Instance.ZOffset
327 Операция — Ar << Instance.BaseId
329 Возвращает Ar
```

<a id="sym-1429072"></a>

## ConvertDeprecatedFoliageMeshes

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 332 · function

```
void ConvertDeprecatedFoliageMeshes(AInstancedFoliageActor * IFA,const TMap<UFoliageType *,TUniqueObj<FFoliageMeshInfo_Deprecated>> & FoliageMeshesDeprecated,const TMap<UFoliageType *,TUniqueObj<FFoliageInfo>> & FoliageInfos)
```

AST · строки 332–371

```
337 Ветка препроцессора — #if WITH_EDITORONLY_DATA
338   Перебор — for (auto Pair : FoliageMeshesDeprecated)
340     Объявляет — auto& FoliageMesh = IFA->AddFoliageInfo(Pair.Key);
341     Объявляет — const auto& FoliageMeshDeprecated = Pair.Value;
344     Записывает в FoliageMesh->Type значение EFoliageImplType::StaticMesh
345     Вызывает FoliageMesh->Implementation.Reset(new FFoliageStaticMesh(&FoliageMesh.Get(), FoliageMeshDeprecated->Component))
346     Записывает в FoliageMesh->FoliageTypeUpdateGuid значение FoliageMeshDeprecated->FoliageTypeUpdateGuid
348     Вызывает FoliageMesh->Instances.Reserve(FoliageMeshDeprecated->Instances.Num())
350     Перебор — for (const FFoliageInstance_Deprecated& DeprecatedInstance : FoliageMeshDeprecated->Instances)
352       Объявляет — FFoliageInstance Instance;
353       Записывает в static_cast<FFoliageInstancePlacementInfo&>(Instance) значение DeprecatedInstance
354       Записывает в Instance.BaseId значение IFA->InstanceBaseCache.AddInstanceBaseId(DeprecatedInstance.Base)
355       Записывает в Instance.ProceduralGuid значение DeprecatedInstance.ProceduralGuid
357       Вызывает FoliageMesh->Instances.Add(Instance)
362   Вызывает check(IFA->InstanceBaseCache.InstanceBaseLevelMap.Num() <= 1)
364   Вызывает IFA->InstanceBaseCache.InstanceBaseLevelMap.Empty()
365   Объявляет — auto& BaseList = IFA->InstanceBaseCache.InstanceBaseLevelMap.Add(TSoftObjectPtr<UWorld>(Cast<UWorld>(IFA->GetLevel()->GetOuter())));
366   Перебор — for (auto& BaseInfoPair : IFA->InstanceBaseCache.InstanceBaseMap)
368     Вызывает BaseList.Add(BaseInfoPair.Value.BasePtr)
```

<a id="sym-1429073"></a>

## ConvertDeprecated2FoliageMeshes

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 373 · function

```
void ConvertDeprecated2FoliageMeshes(AInstancedFoliageActor * IFA,const TMap<UFoliageType *,TUniqueObj<FFoliageMeshInfo_Deprecated2>> & FoliageMeshesDeprecated,const TMap<UFoliageType *,TUniqueObj<FFoliageInfo>> & FoliageInfos)
```

AST · строки 373–417

```
378 Ветка препроцессора — #if WITH_EDITORONLY_DATA
379   Перебор — for (auto Pair : FoliageMeshesDeprecated)
381     Объявляет — UFoliageType* FoliageType = Pair.Key;
382     Объявляет — TUniqueObj<FFoliageMeshInfo_Deprecated2>& FoliageMeshDeprecated = Pair.Value;
384     Если (!FoliageType)
386       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(IFA)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_FoliageMissingFoliageType", "Foliage instances for a missing foliage type have been removed."))) ->AddToken(FMapErrorToken::Create(FMapErrors::FoliageMissingStaticMesh))
391       Если (FoliageMeshDeprecated->Component)
393         Вызывает FoliageMeshDeprecated->Component->SetFlags(RF_Transactional)
394         Вызывает FoliageMeshDeprecated->Component->Modify()
395         Вызывает FoliageMeshDeprecated->Component->DestroyComponent()
396         Записывает в FoliageMeshDeprecated->Component значение nullptr
399       Переходит к следующей итерации — continue;
402     Объявляет — auto& FoliageMesh = IFA->AddFoliageInfo(Pair.Key);
405     Записывает в FoliageMesh->Type значение EFoliageImplType::StaticMesh
406     Вызывает FoliageMesh->Implementation.Reset(new FFoliageStaticMesh(&FoliageMesh.Get(), FoliageMeshDeprecated->Component))
407     Записывает в FoliageMesh->FoliageTypeUpdateGuid значение FoliageMeshDeprecated->FoliageTypeUpdateGuid
409     Вызывает FoliageMesh->Instances.Reserve(FoliageMeshDeprecated->Instances.Num())
411     Перебор — for (const FFoliageInstance& Instance : FoliageMeshDeprecated->Instances)
413       Вызывает FoliageMesh->Instances.Add(Instance)
```

<a id="sym-1429074"></a>

## operator <<

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 431 · function

```
FArchive & operator <<(FArchive & Ar,FFoliageInstanceCluster_Deprecated & OldCluster)
```

Границы Ctags · строки 431–447

```
433 Вызывает check(Ar.CustomVer(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageUsingHierarchicalISMC)
435 Операция — Ar << OldCluster.Bounds
436 Операция — Ar << OldCluster.ClusterComponent
438 Ветка препроцессора — #if WITH_EDITORONLY_DATA
439   Если (!Ar.ArIsFilterEditorOnly || Ar.UEVer() < VER_UE4_FOLIAGE_SETTINGS_TYPE)
442     Операция — Ar << OldCluster.InstanceIndices
446 Возвращает Ar
```

<a id="sym-1429075"></a>

## operator <<

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 450 · function

```
FArchive & operator <<(FArchive & Ar,FFoliageMeshInfo_Deprecated & MeshInfo)
```

Границы Ctags · строки 450–476

```
452 Если (Ar.CustomVer(FFoliageCustomVersion::GUID) >= FFoliageCustomVersion::FoliageUsingHierarchicalISMC)
454   Операция — Ar << MeshInfo.Component
456 Иначе
458   Объявляет — TArray<FFoliageInstanceCluster_Deprecated> OldInstanceClusters;
459   Операция — Ar << OldInstanceClusters
462 Ветка препроцессора — #if WITH_EDITORONLY_DATA
463   Если ((!Ar.ArIsFilterEditorOnly || Ar.UEVer() < VER_UE4_FOLIAGE_SETTINGS_TYPE) && (!(Ar.GetPortFlags() & PPF_DuplicateForPIE)))
466     Операция — Ar << MeshInfo.Instances
469   Если (!Ar.ArIsFilterEditorOnly && Ar.CustomVer(FFoliageCustomVersion::GUID) >= FFoliageCustomVersion::AddedFoliageTypeUpdateGuid)
471     Операция — Ar << MeshInfo.FoliageTypeUpdateGuid
475 Возвращает Ar
```

<a id="sym-1429076"></a>

## FFoliageMeshInfo_Deprecated2::FFoliageMeshInfo_Deprecated2

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 478 · function

```
FFoliageMeshInfo_Deprecated2::FFoliageMeshInfo_Deprecated2()
```

AST · строки 478–480

```
479 Инициализирует — : Component(nullptr)
480 Пустое тело функции.
```

<a id="sym-1429077"></a>

## operator <<

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 482 · function

```
FArchive & operator <<(FArchive & Ar,FFoliageMeshInfo_Deprecated2 & MeshInfo)
```

Границы Ctags · строки 482–492

```
484 Операция — Ar << MeshInfo.Component
486 Ветка препроцессора — #if WITH_EDITORONLY_DATA
487   Операция — Ar << MeshInfo.Instances
488   Операция — Ar << MeshInfo.FoliageTypeUpdateGuid
491 Возвращает Ar
```

<a id="sym-1429078"></a>

## operator <<

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 494 · function

```
FArchive & operator <<(FArchive & Ar,FFoliageInfo & Info)
```

Границы Ctags · строки 494–534

```
496 Операция — Ar << Info.Type
497 Если (Ar.IsLoading() || (Ar.IsTransacting() && !Info.Implementation.IsValid()))
499   Вызывает Info.CreateImplementation(Info.Type)
502 Если (Info.Implementation)
504   Вызывает Info.Implementation->Serialize(Ar)
507 Ветка препроцессора — #if WITH_EDITORONLY_DATA
508   Если (!Ar.ArIsFilterEditorOnly && !(Ar.GetPortFlags() & PPF_DuplicateForPIE))
510     Если (Ar.IsTransacting())
512       Вызывает Info.Instances.BulkSerialize(Ar, Ar.UEVer() < EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
514     Иначе
516       Операция — Ar << Info.Instances
520   Если (!Ar.ArIsFilterEditorOnly)
522     Операция — Ar << Info.FoliageTypeUpdateGuid
526   Если (Ar.IsTransacting())
528     Операция — Ar << Info.ComponentHash
529     Операция — Ar << Info.SelectedIndices
533 Возвращает Ar
```

<a id="sym-1429079"></a>

## FFoliageDensityFalloff::FFoliageDensityFalloff

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 540 · function

```
FFoliageDensityFalloff::FFoliageDensityFalloff()
```

AST · строки 540–545

```
542 Объявляет — FRichCurve* FalloffRichCurve = FalloffCurve.GetRichCurve();
543 Вызывает FalloffRichCurve->AddKey(0.f, 1.f)
544 Вызывает FalloffRichCurve->AddKey(1.f, 0.f)
```

<a id="sym-1429080"></a>

## FFoliageDensityFalloff::IsInstanceFiltered

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 547 · function

```
bool FFoliageDensityFalloff::IsInstanceFiltered(const FVector2D & InstancePosition,const FVector2D & Origin,FVector::FReal MaxDistance) const
```

AST · строки 547–559

```
549 Объявляет — float KeepPointProbability = GetDensityFalloffValue(InstancePosition, Origin, MaxDistance);
550 Вызывает check(KeepPointProbability >= 0.f && KeepPointProbability <= 1.f)
551 Если (KeepPointProbability < 1.f)
553   Объявляет — int32 PointSeed = FFoliagePlacementUtil::GetRandomSeedForPosition(InstancePosition);
554   Объявляет — FRandomStream LocalRandomStream(PointSeed);
555   Объявляет — float Rand = LocalRandomStream.FRand();
556   Возвращает (Rand > KeepPointProbability)
558 Возвращает false
```

<a id="sym-1429081"></a>

## FFoliageDensityFalloff::GetDensityFalloffValue

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 561 · function

```
float FFoliageDensityFalloff::GetDensityFalloffValue(const FVector2D & Position,const FVector2D & Origin,FVector::FReal MaxDistance) const
```

AST · строки 561–574

```
563 Объявляет — float KeepPointProbability = 1.f;
564 Если (bUseFalloffCurve)
566   Объявляет — FVector::FReal Distance = FVector2D::Distance(Position, Origin);
567   Объявляет — float NormalizedDistance = static_cast<float>(MaxDistance > 0.f ? (Distance / MaxDistance) : 1.f);
568   Если (NormalizedDistance > 1.f)
569     Записывает в NormalizedDistance значение 1.f
570   Объявляет — const FRichCurve* FalloffRichCurve = FalloffCurve.GetRichCurveConst();
571   Записывает в KeepPointProbability значение FMath::Clamp(FalloffRichCurve->Eval(NormalizedDistance), 0.f, 1.f)
573 Возвращает KeepPointProbability
```

<a id="sym-1429082"></a>

## UFoliageType::UFoliageType

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 580 · function

```
UFoliageType::UFoliageType(const FObjectInitializer & ObjectInitializer)
```

AST · строки 580–697

```
581 Инициализирует — : Super(ObjectInitializer)
583 Записывает в Density значение 100.0f
584 Записывает в Radius значение 0.0f
585 Записывает в AlignToNormal значение true
586 Записывает в RandomYaw значение true
587 Записывает в Scaling значение EFoliageScaling::Uniform
588 Записывает в ScaleX.Min значение 1.0f
589 Записывает в ScaleY.Min значение 1.0f
590 Записывает в ScaleZ.Min значение 1.0f
591 Записывает в ScaleX.Max значение 1.0f
592 Записывает в ScaleY.Max значение 1.0f
593 Записывает в ScaleZ.Max значение 1.0f
594 Записывает в AlignMaxAngle значение 0.0f
595 Записывает в RandomPitchAngle значение 0.0f
596 Записывает в GroundSlopeAngle.Min значение 0.0f
597 Записывает в GroundSlopeAngle.Max значение 45.0f
598 Записывает в Height.Min значение -262144.0f
599 Записывает в Height.Max значение 262144.0f
600 Записывает в ZOffset.Min значение 0.0f
601 Записывает в ZOffset.Max значение 0.0f
602 Записывает в CullDistance.Min значение 0
603 Записывает в CullDistance.Max значение 0
604 Записывает в bEnableStaticLighting_DEPRECATED значение true
605 Записывает в MinimumLayerWeight значение 0.5f
606 Записывает в AverageNormal значение false
607 Записывает в AverageNormalSingleComponent значение true
608 Записывает в AverageNormalSampleCount значение 10
609 Ветка препроцессора — #if WITH_EDITORONLY_DATA
610   Записывает в IsSelected значение false
612 Записывает в DensityAdjustmentFactor значение 1.0f
613 Записывает в CollisionWithWorld значение false
614 Записывает в CollisionScale значение FVector(0.9f, 0.9f, 0.9f)
616 Записывает в Mobility значение EComponentMobility::Static
617 Записывает в CastShadow значение true
618 Записывает в bCastDynamicShadow значение true
619 Записывает в bCastStaticShadow значение true
620 Записывает в bCastContactShadow значение true
621 Записывает в bAffectDynamicIndirectLighting значение true
623 Записывает в bAffectDistanceFieldLighting значение false
624 Записывает в bCastShadowAsTwoSided значение false
625 Записывает в bReceivesDecals значение false
627 Записывает в TranslucencySortPriority значение 0
629 Записывает в bOverrideLightMapRes значение false
630 Записывает в OverriddenLightMapRes значение 8
631 Записывает в bUseAsOccluder значение false
632 Записывает в bVisibleInRayTracing значение true
633 Записывает в bVisibleInReflections значение true
634 Записывает в bEvaluateWorldPositionOffset значение true
635 Записывает в WorldPositionOffsetDisableDistance значение 0
636 Записывает в NanitePixelProgrammableDistance значение 0.f
638 Записывает в ShadowCacheInvalidationBehavior значение EShadowCacheInvalidationBehavior::Auto
640 Вызывает BodyInstance.SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
643 Записывает в AverageSpreadDistance значение 50
644 Записывает в SpreadVariance значение 150
645 Записывает в bCanGrowInShade значение false
646 Записывает в bSpawnsInShade значение false
647 Записывает в SeedsPerStep значение 3
648 Записывает в OverlapPriority значение 0.f
649 Записывает в NumSteps значение 3
650 Записывает в ProceduralScale значение FFloatInterval(1.f, 3.f)
651 Записывает в ChangeCount значение 0
652 Записывает в InitialSeedDensity значение 1.f
653 Записывает в CollisionRadius значение 100.f
654 Записывает в ShadeRadius значение 100.f
655 Записывает в MaxInitialAge значение 0.f
656 Записывает в MaxAge значение 10.f
658 Объявляет — FRichCurve* Curve = ScaleCurve.GetRichCurve();
659 Вызывает Curve->AddKey(0.f, 0.f)
660 Вызывает Curve->AddKey(1.f, 1.f)
662 Если (!IsTemplate())
664   Записывает в UpdateGuid значение FGuid::NewGuid()
666 Ветка препроцессора — #if WITH_EDITORONLY_DATA
667   Записывает в HiddenEditorViews значение 0
669 Записывает в bEnableDensityScaling значение false
670 Записывает в bEnableDiscardOnLoad значение false
671 Записывает в bEnableCullDistanceScaling значение false
673 Ветка препроцессора — #if WITH_EDITORONLY_DATA
674   Записывает в bIncludeInHLOD значение true
677 Ветка препроцессора — #if WITH_EDITORONLY_DATA
679   Записывает в ScaleMinX_DEPRECATED значение 1.0f
680   Записывает в ScaleMinY_DEPRECATED значение 1.0f
681   Записывает в ScaleMinZ_DEPRECATED значение 1.0f
682   Записывает в ScaleMaxX_DEPRECATED значение 1.0f
683   Записывает в ScaleMaxY_DEPRECATED значение 1.0f
684   Записывает в ScaleMaxZ_DEPRECATED значение 1.0f
685   Записывает в HeightMin_DEPRECATED значение -262144.0f
686   Записывает в HeightMax_DEPRECATED значение 262144.0f
687   Записывает в ZOffsetMin_DEPRECATED значение 0.0f
688   Записывает в ZOffsetMax_DEPRECATED значение 0.0f
689   Записывает в UniformScale_DEPRECATED значение true
690   Записывает в GroundSlope_DEPRECATED значение 45.0f
693   Записывает в MinScale_DEPRECATED значение 1.f
694   Записывает в MaxScale_DEPRECATED значение 3.f
```

<a id="sym-1429083"></a>

## UFoliageType::Serialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 699 · function

```
void UFoliageType::Serialize(FArchive & Ar)
```

AST · строки 699–802

```
701 Вызывает Super::Serialize(Ar)
703 Вызывает Ar.UsingCustomVersion(FFoliageCustomVersion::GUID)
704 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
707 Если (Ar.IsLoading() && Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE) && VertexColorMask_DEPRECATED != FOLIAGEVERTEXCOLORMASK_Disabled)
709   Объявляет — FFoliageVertexColorChannelMask* Mask = nullptr;
710   Выбор ветви — switch (VertexColorMask_DEPRECATED)
712     Ветка FOLIAGEVERTEXCOLORMASK_Red
713       Записывает в Mask значение &VertexColorMaskByChannel[(uint8)EVertexColorMaskChannel::Red]
714       Выходит из ближайшего цикла или switch — break;
716     Ветка FOLIAGEVERTEXCOLORMASK_Green
717       Записывает в Mask значение &VertexColorMaskByChannel[(uint8)EVertexColorMaskChannel::Green]
718       Выходит из ближайшего цикла или switch — break;
720     Ветка FOLIAGEVERTEXCOLORMASK_Blue
721       Записывает в Mask значение &VertexColorMaskByChannel[(uint8)EVertexColorMaskChannel::Blue]
722       Выходит из ближайшего цикла или switch — break;
724     Ветка FOLIAGEVERTEXCOLORMASK_Alpha
725       Записывает в Mask значение &VertexColorMaskByChannel[(uint8)EVertexColorMaskChannel::Alpha]
726       Выходит из ближайшего цикла или switch — break;
729   Если (Mask != nullptr)
731     Записывает в Mask->UseMask значение true
732     Записывает в Mask->MaskThreshold значение VertexColorMaskThreshold_DEPRECATED
733     Записывает в Mask->InvertMask значение VertexColorMaskInvert_DEPRECATED
735     Записывает в VertexColorMask_DEPRECATED значение FOLIAGEVERTEXCOLORMASK_Disabled
739 Если (LandscapeLayer_DEPRECATED != NAME_None && LandscapeLayers.Num() == 0)
741   Вызывает LandscapeLayers.Add(LandscapeLayer_DEPRECATED)
742   Записывает в LandscapeLayer_DEPRECATED значение NAME_None
745 Если (Ar.IsLoading() && GetLinkerCustomVersion(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::AddedMobility)
747   Записывает в Mobility значение bEnableStaticLighting_DEPRECATED ? EComponentMobility::Static : EComponentMobility::Movable
751 Если (Ar.IsLoading() && GetLinkerCustomVersion(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageDiscardOnLoad)
753   Записывает в bEnableDiscardOnLoad значение bEnableDensityScaling
756 Ветка препроцессора — #if WITH_EDITORONLY_DATA
757   Если (Ar.IsLoading())
759     Если (Ar.CustomVer(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageTypeCustomization)
761       Записывает в ScaleX.Min значение ScaleMinX_DEPRECATED
762       Записывает в ScaleX.Max значение ScaleMaxX_DEPRECATED
764       Записывает в ScaleY.Min значение ScaleMinY_DEPRECATED
765       Записывает в ScaleY.Max значение ScaleMaxY_DEPRECATED
767       Записывает в ScaleZ.Min значение ScaleMinZ_DEPRECATED
768       Записывает в ScaleZ.Max значение ScaleMaxZ_DEPRECATED
770       Записывает в Height.Min значение HeightMin_DEPRECATED
771       Записывает в Height.Max значение HeightMax_DEPRECATED
773       Записывает в ZOffset.Min значение ZOffsetMin_DEPRECATED
774       Записывает в ZOffset.Max значение ZOffsetMax_DEPRECATED
776       Записывает в CullDistance.Min значение StartCullDistance_DEPRECATED
777       Записывает в CullDistance.Max значение EndCullDistance_DEPRECATED
780     Если (Ar.CustomVer(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageTypeCustomizationScaling)
782       Записывает в Scaling значение UniformScale_DEPRECATED ? EFoliageScaling::Uniform : EFoliageScaling::Free
784       Записывает в GroundSlopeAngle.Min значение MinGroundSlope_DEPRECATED
785       Записывает в GroundSlopeAngle.Max значение GroundSlope_DEPRECATED
788     Если (Ar.CustomVer(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageTypeProceduralScaleAndShade)
790       Записывает в bCanGrowInShade значение bSpawnsInShade
792       Записывает в ProceduralScale.Min значение MinScale_DEPRECATED
793       Записывает в ProceduralScale.Max значение MaxScale_DEPRECATED
796     Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::FoliageTypeIncludeInHLOD)
798       Записывает в bIncludeInHLOD значение false
```

<a id="sym-1429084"></a>

## UFoliageType::PostLoad

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 804 · function

```
void UFoliageType::PostLoad()
```

AST · строки 804–813

```
806 Вызывает Super::PostLoad()
808 Если (!IsTemplate())
810   Вызывает BodyInstance.FixupData(this)
```

<a id="sym-1429085"></a>

## UFoliageType::IsNotAssetOrBlueprint

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 815 · function

```
bool UFoliageType::IsNotAssetOrBlueprint() const
```

AST · строки 815–818

```
817 Возвращает IsAsset() == false && GetClass()->IsNative()
```

<a id="sym-1429086"></a>

## UFoliageType::GetRandomScale

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 821 · function

```
FVector3f UFoliageType::GetRandomScale() const
```

AST · строки 821–861

```
823 Объявляет — FVector3f Result(1.0f);
824 Объявляет — float LockRand = 0.0f;
826 Выбор ветви — switch (Scaling)
828   Ветка EFoliageScaling::Uniform
829     Записывает в Result.X значение ScaleX.Interpolate(FMath::FRand())
830     Записывает в Result.Y значение Result.X
831     Записывает в Result.Z значение Result.X
832     Выходит из ближайшего цикла или switch — break;
834   Ветка EFoliageScaling::Free
835     Записывает в Result.X значение ScaleX.Interpolate(FMath::FRand())
836     Записывает в Result.Y значение ScaleY.Interpolate(FMath::FRand())
837     Записывает в Result.Z значение ScaleZ.Interpolate(FMath::FRand())
838     Выходит из ближайшего цикла или switch — break;
840   Ветка EFoliageScaling::LockXY
841     Записывает в LockRand значение FMath::FRand()
842     Записывает в Result.X значение ScaleX.Interpolate(LockRand)
843     Записывает в Result.Y значение ScaleY.Interpolate(LockRand)
844     Записывает в Result.Z значение ScaleZ.Interpolate(FMath::FRand())
845     Выходит из ближайшего цикла или switch — break;
847   Ветка EFoliageScaling::LockXZ
848     Записывает в LockRand значение FMath::FRand()
849     Записывает в Result.X значение ScaleX.Interpolate(LockRand)
850     Записывает в Result.Y значение ScaleY.Interpolate(FMath::FRand())
851     Записывает в Result.Z значение ScaleZ.Interpolate(LockRand)
853   Ветка EFoliageScaling::LockYZ
854     Записывает в LockRand значение FMath::FRand()
855     Записывает в Result.X значение ScaleX.Interpolate(FMath::FRand())
856     Записывает в Result.Y значение ScaleY.Interpolate(LockRand)
857     Записывает в Result.Z значение ScaleZ.Interpolate(LockRand)
860 Возвращает Result
```

<a id="sym-1429087"></a>

## UFoliageType_InstancedStaticMesh::UFoliageType_InstancedStaticMesh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 863 · function

```
UFoliageType_InstancedStaticMesh::UFoliageType_InstancedStaticMesh(const FObjectInitializer & ObjectInitializer)
```

AST · строки 863–869

```
864 Инициализирует — : Super(ObjectInitializer)
866 Записывает в Mesh значение nullptr
867 Записывает в ComponentClass значение UFoliageInstancedStaticMeshComponent::StaticClass()
868 Записывает в CustomNavigableGeometry значение EHasCustomNavigableGeometry::Yes
```

<a id="sym-1429088"></a>

## UFoliageType_InstancedStaticMesh::GetSource

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 871 · function

```
UObject * UFoliageType_InstancedStaticMesh::GetSource() const
```

AST · строки 871–874

```
873 Возвращает Cast<UObject>(GetStaticMesh())
```

<a id="sym-1429089"></a>

## UFoliageType_InstancedStaticMesh::SetSource

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 877 · function

```
void UFoliageType_InstancedStaticMesh::SetSource(UObject * InSource)
```

AST · строки 877–882

```
879 Объявляет — UStaticMesh* InMesh = Cast<UStaticMesh>(InSource);
880 Вызывает check(InSource == nullptr || InMesh != nullptr)
881 Вызывает SetStaticMesh(InMesh)
```

<a id="sym-1429090"></a>

## UFoliageType_InstancedStaticMesh::UpdateBounds

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 884 · function

```
void UFoliageType_InstancedStaticMesh::UpdateBounds()
```

AST · строки 884–917

```
886 Если (Mesh == nullptr)
888   Завершает вызов без значения
891 Записывает в MeshBounds значение Mesh->GetBounds()
894 Объявляет — FBox LowBound = MeshBounds.GetBox();
895 Записывает в LowBound.Max.Z значение LowBound.Min.Z + (LowBound.Max.Z - LowBound.Min.Z) * 0.1f
897 Объявляет — float MinX = FLT_MAX, MaxX = FLT_MIN, MinY = FLT_MAX, MaxY = FLT_MIN;
898 Записывает в LowBoundOriginRadius значение FVector::ZeroVector
900 Если (Mesh->GetRenderData())
902   Объявляет — FPositionVertexBuffer& PositionVertexBuffer = Mesh->GetRenderData()->LODResources[0].VertexBuffers.PositionVertexBuffer;
903   Цикл — for (uint32 Index = 0; Index < PositionVertexBuffer.GetNumVertices(); ++Index)
905     Объявляет — const FVector3f& Pos = PositionVertexBuffer.VertexPosition(Index);
906     Если (Pos.Z < LowBound.Max.Z)
908       Записывает в MinX значение FMath::Min(MinX, Pos.X)
909       Записывает в MinY значение FMath::Min(MinY, Pos.Y)
910       Записывает в MaxX значение FMath::Max(MaxX, Pos.X)
911       Записывает в MaxY значение FMath::Max(MaxY, Pos.Y)
916 Записывает в LowBoundOriginRadius значение FVector((MinX + MaxX), (MinY + MaxY), FMath::Sqrt(FMath::Square(MaxX - MinX) + FMath::Square(MaxY - MinY))) * 0.5f
```

<a id="sym-1429091"></a>

## UFoliageType_Actor::UFoliageType_Actor

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 920 · function

```
UFoliageType_Actor::UFoliageType_Actor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 920–927

```
921 Инициализирует — : Super(ObjectInitializer)
923 Записывает в Density значение 10
924 Записывает в Radius значение 500
925 Записывает в bShouldAttachToBaseComponent значение true
926 Записывает в StaticMeshOnlyComponentClass значение UFoliageInstancedStaticMeshComponent::StaticClass()
```

<a id="sym-1429092"></a>

## UFoliageType_Actor::UpdateBounds

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 930 · function

```
void UFoliageType_Actor::UpdateBounds()
```

AST · строки 930–979

```
932 Если (ActorClass == nullptr)
934   Завершает вызов без значения
937 Объявляет — FPreviewScene PreviewScene;
938 Объявляет — FActorSpawnParameters SpawnInfo;
939 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
940 Записывает в SpawnInfo.bNoFail значение true
941 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
942 Объявляет — AActor* PreviewActor = PreviewScene.GetWorld()->SpawnActor<AActor>(ActorClass, SpawnInfo);
943 Если (PreviewActor == nullptr)
945   Завершает вызов без значения
948 Вызывает PreviewActor->SetActorEnableCollision(false)
951 Объявляет — FBoxSphereBounds::Builder MeshBoundsBuilder;
952 Если (PreviewActor != nullptr && PreviewActor->GetRootComponent())
954   Объявляет — TArray<USceneComponent*> PreviewComponents;
955   Вызывает PreviewActor->GetRootComponent()->GetChildrenComponents(true, PreviewComponents)
956   Вызывает PreviewComponents.Add(PreviewActor->GetRootComponent())
958   Перебор — for (USceneComponent* PreviewComponent : PreviewComponents)
960     Если (!(PreviewComponent->bIsEditorOnly || PreviewComponent->bHiddenInGame))
962       Обновляет MeshBoundsBuilder операцией += с PreviewComponent->Bounds
966 Записывает в MeshBounds значение MeshBoundsBuilder
968 Объявляет — FBox LowBound = MeshBounds.GetBox();
969 Записывает в LowBound.Max.Z значение LowBound.Min.Z + (LowBound.Max.Z - LowBound.Min.Z) * 0.1f
971 Объявляет — FVector::FReal MinX = LowBound.Min.X, MaxX = LowBound.Max.X, MinY = LowBound.Min.Y, MaxY = LowBound.Max.Y;
972 Записывает в LowBoundOriginRadius значение FVector::ZeroVector
976 Записывает в LowBoundOriginRadius значение FVector((MinX + MaxX), (MinY + MaxY), FMath::Sqrt(FMath::Square(MaxX - MinX) + FMath::Square(MaxY - MinY))) * 0.5f
978 Вызывает PreviewActor->Destroy()
```

<a id="sym-1429093"></a>

## UFoliageType::GetMaxRadius

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 982 · function

```
float UFoliageType::GetMaxRadius() const
```

Возвращает результат FMath::Max с аргументами CollisionRadius, ShadeRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–985

```
984 Возвращает FMath::Max(CollisionRadius, ShadeRadius)
```

<a id="sym-1429094"></a>

## UFoliageType::GetScaleForAge

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 987 · function

```
float UFoliageType::GetScaleForAge(const float Age) const
```

AST · строки 987–993

```
989 Объявляет — const FRichCurve* Curve = ScaleCurve.GetRichCurveConst();
990 Объявляет — const float Time = FMath::Clamp(MaxAge == 0 ? 1.f : Age / MaxAge, 0.f, 1.f);
991 Объявляет — const float Scale = Curve->Eval(Time);
992 Возвращает ProceduralScale.Min + ProceduralScale.Size() * Scale
```

<a id="sym-1429095"></a>

## UFoliageType::GetInitAge

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 995 · function

```
float UFoliageType::GetInitAge(FRandomStream & RandomStream) const
```

AST · строки 995–998

```
997 Возвращает MaxInitialAge * RandomStream.GetFraction()
```

<a id="sym-1429096"></a>

## UFoliageType::GetNextAge

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1000 · function

```
float UFoliageType::GetNextAge(const float CurrentAge,const int32 InNumSteps) const
```

AST · строки 1000–1017

```
1002 Объявляет — float NewAge = CurrentAge;
1003 Цикл — for (int32 Count = 0; Count < InNumSteps; ++Count)
1005   Объявляет — const float GrowAge = NewAge + 1;
1006   Если (GrowAge <= MaxAge)
1008     Записывает в NewAge значение GrowAge
1010   Иначе
1012     Выходит из ближайшего цикла или switch — break;
1016 Возвращает NewAge
```

<a id="sym-1429097"></a>

## UFoliageType::GetSpawnsInShade

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1019 · function

```
bool UFoliageType::GetSpawnsInShade() const
```

AST · строки 1019–1022

```
1021 Возвращает bCanGrowInShade && bSpawnsInShade
```

<a id="sym-1429098"></a>

## UFoliageType::PostEditChangeProperty

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1025 · function

```
void UFoliageType::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1025–1052

```
1027 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1030 Записывает в OverriddenLightMapRes значение OverriddenLightMapRes > 4 ? OverriddenLightMapRes + 3 & ~3 : 4
1031 Операция — ++ChangeCount
1033 Записывает в UpdateGuid значение FGuid::NewGuid()
1035 Объявляет — const bool bSourceChanged = IsSourcePropertyChange(PropertyChangedEvent.Property);
1036 Если (bSourceChanged)
1038   Вызывает UpdateBounds()
1042 Если (IsFoliageReallocationRequiredForPropertyChange(PropertyChangedEvent.Property))
1044   Цикл — for (TObjectIterator<AInstancedFoliageActor> It(RF_ClassDefaultObject, /** bIncludeDerivedClasses */ true, /** InternalExcludeFalgs */ EInternalObjectFlags::Garbage); It; ++It)
1046     Если (It->GetWorld() != nullptr)
1048       Вызывает It->NotifyFoliageTypeChanged(this, bSourceChanged)
```

<a id="sym-1429099"></a>

## UFoliageType::PreEditChange

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1054 · function

```
void UFoliageType::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 1054–1065

```
1056 Вызывает Super::PreEditChange(PropertyAboutToChange)
1058 Если (IsSourcePropertyChange(PropertyAboutToChange))
1060   Цикл — for (TObjectIterator<AInstancedFoliageActor> It(RF_ClassDefaultObject, /** bIncludeDerivedClasses */ true, /** InternalExcludeFalgs */ EInternalObjectFlags::Garbage); It; ++It)
1062     Вызывает It->NotifyFoliageTypeWillChange(this)
```

<a id="sym-1429100"></a>

## UFoliageType::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1067 · function

```
void UFoliageType::OnHiddenEditorViewMaskChanged(UWorld * InWorld)
```

AST · строки 1067–1077

```
1069 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
1071   Объявляет — FFoliageInfo* Info = It->FindInfo(this);
1072   Если (Info != nullptr)
1074     Вызывает Info->OnHiddenEditorViewMaskChanged(HiddenEditorViews)
```

<a id="sym-1429101"></a>

## UFoliageType::GetDisplayFName

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1079 · function

```
FName UFoliageType::GetDisplayFName() const
```

AST · строки 1079–1097

```
1081 Объявляет — FName DisplayFName;
1083 Если (IsAsset())
1085   Записывает в DisplayFName значение GetFName()
1087 Иначе
1087   Если (UBlueprint* FoliageTypeBP = Cast<UBlueprint>(GetClass()->ClassGeneratedBy))
1089     Записывает в DisplayFName значение FoliageTypeBP->GetFName()
1091   Иначе
1091     Если (UObject* Source = GetSource())
1093       Записывает в DisplayFName значение Source->GetFName()
1096 Возвращает DisplayFName
```

<a id="sym-1429102"></a>

## FFoliageStaticMesh::~FFoliageStaticMesh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1104 · function

```
FFoliageStaticMesh::~FFoliageStaticMesh()
```

AST · строки 1104–1115

```
1106 Ветка препроцессора — #if WITH_EDITOR
1107   Если (Component != nullptr)
1109     Если (Component->GetStaticMesh() != nullptr)
1111       Вызывает Component->GetStaticMesh()->GetOnExtendedBoundsChanged().RemoveAll(this)
```

<a id="sym-1429103"></a>

## FFoliageStaticMesh::AddReferencedObjects

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1117 · function

```
void FFoliageStaticMesh::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1117–1123

```
1119 Если (Component != nullptr)
1121   Вызывает Collector.AddReferencedObject(Component, InThis)
```

<a id="sym-1429104"></a>

## FFoliageStaticMesh::Serialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1125 · function

```
void FFoliageStaticMesh::Serialize(FArchive & Ar)
```

AST · строки 1125–1128

```
1127 Операция — Ar << Component
```

<a id="sym-1429105"></a>

## FFoliageStaticMesh::GetOverlappingSphereCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1130 · function

```
int32 FFoliageStaticMesh::GetOverlappingSphereCount(const FSphere & Sphere) const
```

AST · строки 1130–1137

```
1132 Если (Component && Component->IsTreeFullyBuilt())
1134   Возвращает Component->GetOverlappingSphereCount(Sphere)
1136 Возвращает 0
```

<a id="sym-1429106"></a>

## FFoliageStaticMesh::GetOverlappingBoxCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1139 · function

```
int32 FFoliageStaticMesh::GetOverlappingBoxCount(const FBox & Box) const
```

AST · строки 1139–1146

```
1141 Если (Component && Component->IsTreeFullyBuilt())
1143   Возвращает Component->GetOverlappingBoxCount(Box)
1145 Возвращает 0
```

<a id="sym-1429107"></a>

## FFoliageStaticMesh::GetOverlappingBoxTransforms

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1147 · function

```
void FFoliageStaticMesh::GetOverlappingBoxTransforms(const FBox & Box,TArray<FTransform> & OutTransforms) const
```

AST · строки 1147–1153

```
1149 Если (Component && Component->IsTreeFullyBuilt())
1151   Вызывает Component->GetOverlappingBoxTransforms(Box, OutTransforms)
```

<a id="sym-1429108"></a>

## FFoliageStaticMesh::GetOverlappingMeshCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1154 · function

```
void FFoliageStaticMesh::GetOverlappingMeshCount(const FSphere & Sphere,TMap<UStaticMesh *,int32> & OutCounts) const
```

AST · строки 1154–1163

```
1156 Объявляет — int32 Count = GetOverlappingSphereCount(Sphere);
1157 Если (Count > 0)
1159   Объявляет — UStaticMesh* const Mesh = Component->GetStaticMesh();
1160   Объявляет — int32& StoredCount = OutCounts.FindOrAdd(Mesh);
1161   Обновляет StoredCount операцией += с Count
```

<a id="sym-1429109"></a>

## FFoliageStaticMesh::Initialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1166 · function

```
void FFoliageStaticMesh::Initialize(const UFoliageType * FoliageType)
```

Передаёт управление CreateNewComponent с аргументами FoliageType. Сам вызов записан как отдельная инструкция.

AST · строки 1166–1169

```
1168 Вызывает CreateNewComponent(FoliageType)
```

<a id="sym-1429110"></a>

## FFoliageStaticMesh::Uninitialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1171 · function

```
void FFoliageStaticMesh::Uninitialize()
```

AST · строки 1171–1186

```
1173 Если (Component != nullptr)
1175   Если (Component->GetStaticMesh() != nullptr)
1177     Вызывает Component->GetStaticMesh()->GetOnExtendedBoundsChanged().RemoveAll(this)
1180   Вызывает Component->ClearInstances()
1181   Вызывает Component->SetFlags(RF_Transactional)
1182   Вызывает Component->Modify()
1183   Вызывает Component->DestroyComponent()
1184   Записывает в Component значение nullptr
```

<a id="sym-1429111"></a>

## FFoliageStaticMesh::GetInstanceCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1188 · function

```
int32 FFoliageStaticMesh::GetInstanceCount() const
```

AST · строки 1188–1196

```
1190 Если (Component != nullptr)
1192   Возвращает Component->GetInstanceCount()
1195 Возвращает 0
```

<a id="sym-1429112"></a>

## FFoliageStaticMesh::PreAddInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1198 · function

```
void FFoliageStaticMesh::PreAddInstances(const UFoliageType * FoliageType,int32 Count)
```

AST · строки 1198–1214

```
1200 Если (!IsInitialized())
1202   Вызывает Initialize(FoliageType)
1203   Вызывает check(IsInitialized())
1205 Иначе
1207   Вызывает Component->InvalidateLightingCache()
1210 Если (Count)
1212   Вызывает Component->PreAllocateInstancesMemory(Count)
```

<a id="sym-1429113"></a>

## FFoliageStaticMesh::AddInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1216 · function

```
void FFoliageStaticMesh::AddInstance(const FFoliageInstance & NewInstance)
```

AST · строки 1216–1221

```
1218 Вызывает check(Component)
1219 Вызывает Component->AddInstance(NewInstance.GetInstanceWorldTransform(), /*bWorldSpace*/true)
1220 Записывает в bInvalidateLightingCache значение true
```

<a id="sym-1429114"></a>

## FFoliageStaticMesh::RemoveInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1223 · function

```
void FFoliageStaticMesh::RemoveInstance(int32 InstanceIndex)
```

AST · строки 1223–1236

```
1225 Вызывает check(Component)
1226 Вызывает Component->RemoveInstance(InstanceIndex)
1228 Если (UpdateDepth > 0)
1230   Записывает в bInvalidateLightingCache значение true
1232 Иначе
1234   Вызывает Component->InvalidateLightingCache()
```

<a id="sym-1429115"></a>

## FFoliageStaticMesh::SetInstanceWorldTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1238 · function

```
void FFoliageStaticMesh::SetInstanceWorldTransform(int32 InstanceIndex,const FTransform & Transform,bool bTeleport)
```

AST · строки 1238–1243

```
1240 Вызывает check(Component)
1241 Вызывает Component->UpdateInstanceTransform(InstanceIndex, Transform, true, true, bTeleport)
1242 Записывает в bInvalidateLightingCache значение true
```

<a id="sym-1429116"></a>

## FFoliageStaticMesh::GetInstanceWorldTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1245 · function

```
FTransform FFoliageStaticMesh::GetInstanceWorldTransform(int32 InstanceIndex) const
```

AST · строки 1245–1248

```
1247 Возвращает FTransform(Component->PerInstanceSMData[InstanceIndex].Transform) * Component->GetComponentToWorld()
```

<a id="sym-1429117"></a>

## FFoliageStaticMesh::PostUpdateInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1250 · function

```
void FFoliageStaticMesh::PostUpdateInstances()
```

AST · строки 1250–1255

```
1252 Вызывает check(Component)
1253 Вызывает Component->InvalidateLightingCache()
1254 Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1429118"></a>

## FFoliageStaticMesh::IsOwnedComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1257 · function

```
bool FFoliageStaticMesh::IsOwnedComponent(const UPrimitiveComponent * PrimitiveComponent) const
```

Результат определяет оператор == для левого операнда Component и правого операнда PrimitiveComponent.

AST · строки 1257–1260

```
1259 Возвращает Component == PrimitiveComponent
```

<a id="sym-1429119"></a>

## FFoliageStaticMesh::SelectAllInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1262 · function

```
void FFoliageStaticMesh::SelectAllInstances(bool bSelect)
```

AST · строки 1262–1267

```
1264 Вызывает check(Component)
1265 Вызывает Component->SelectInstance(bSelect, 0, Component->GetInstanceCount())
1266 Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1429120"></a>

## FFoliageStaticMesh::SelectInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1269 · function

```
void FFoliageStaticMesh::SelectInstance(bool bSelect,int32 Index)
```

AST · строки 1269–1274

```
1271 Вызывает check(Component)
1272 Вызывает Component->SelectInstance(bSelect, Index)
1273 Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1429121"></a>

## FFoliageStaticMesh::SelectInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1276 · function

```
void FFoliageStaticMesh::SelectInstances(bool bSelect,const TSet<int32> & SelectedIndices)
```

AST · строки 1276–1284

```
1278 Вызывает check(Component)
1279 Перебор — for (int32 i : SelectedIndices)
1281   Вызывает Component->SelectInstance(bSelect, i)
1283 Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1429122"></a>

## FFoliageStaticMesh::GetInstanceIndexFrom

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1286 · function

```
int32 FFoliageStaticMesh::GetInstanceIndexFrom(const UPrimitiveComponent * PrimitiveComponent,int32 ComponentIndex) const
```

AST · строки 1286–1294

```
1288 Если (IsOwnedComponent(PrimitiveComponent))
1290   Возвращает ComponentIndex
1293 Возвращает INDEX_NONE
```

<a id="sym-1429123"></a>

## FFoliageStaticMesh::GetSelectionBoundingBox

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1296 · function

```
FBox FFoliageStaticMesh::GetSelectionBoundingBox(const TSet<int32> & SelectedIndices) const
```

AST · строки 1296–1306

```
1298 Объявляет — FBox BoundingBox(EForceInit::ForceInit);
1299 Перебор — for (int32 i : SelectedIndices)
1301   Объявляет — FTransform InstanceWorldTransform;
1302   Вызывает Component->GetInstanceTransform(i, InstanceWorldTransform, true)
1303   Обновляет BoundingBox операцией += с Component->GetStaticMesh()->GetBoundingBox().TransformBy(InstanceWorldTransform)
1305 Возвращает BoundingBox
```

<a id="sym-1429124"></a>

## FFoliageStaticMesh::ApplySelection

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1308 · function

```
void FFoliageStaticMesh::ApplySelection(bool bApply,const TSet<int32> & SelectedIndices)
```

AST · строки 1308–1324

```
1310 Если (Component && (bApply || Component->SelectedInstances.Num() > 0))
1312   Вызывает Component->ClearInstanceSelection()
1314   Если (bApply)
1316     Перебор — for (int32 i : SelectedIndices)
1318       Вызывает Component->SelectInstance(true, i, 1)
1322   Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1429125"></a>

## FFoliageStaticMesh::ClearSelection

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1326 · function

```
void FFoliageStaticMesh::ClearSelection(const TSet<int32> & SelectedIndices)
```

AST · строки 1326–1331

```
1328 Вызывает check(Component)
1329 Вызывает Component->ClearInstanceSelection()
1330 Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1429126"></a>

## FFoliageStaticMesh::ForEachSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1333 · function

```
void FFoliageStaticMesh::ForEachSMInstance(TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 1333–1345

```
1335 Если (Component)
1337   Цикл — for (int32 InstanceIndex = 0; Info->Instances.Num(); ++InstanceIndex)
1339     Если (!Callback(FSMInstanceId{ Component, InstanceIndex }))
1341       Завершает вызов без значения
```

<a id="sym-1429127"></a>

## FFoliageStaticMesh::ForEachSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1347 · function

```
void FFoliageStaticMesh::ForEachSMInstance(int32 InstanceIndex,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 1347–1353

```
1349 Если (Component && Info->Instances.IsValidIndex(InstanceIndex))
1351   Вызывает Callback(FSMInstanceId{ Component, InstanceIndex })
```

<a id="sym-1429128"></a>

## FFoliageStaticMesh::BeginUpdate

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1355 · function

```
void FFoliageStaticMesh::BeginUpdate()
```

AST · строки 1355–1371

```
1357 Если (UpdateDepth == 0)
1359   Если (Component)
1361     Записывает в bPreviousValue значение Component->bAutoRebuildTreeOnInstanceChanges
1362     Записывает в Component->bAutoRebuildTreeOnInstanceChanges значение false
1364   Иначе
1367     Записывает в bPreviousValue значение true
1370 Операция — ++UpdateDepth
```

<a id="sym-1429129"></a>

## FFoliageStaticMesh::EndUpdate

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1373 · function

```
void FFoliageStaticMesh::EndUpdate()
```

AST · строки 1373–1388

```
1375 Вызывает check(UpdateDepth > 0)
1376 Операция — --UpdateDepth
1378 Если (UpdateDepth == 0 && Component)
1380   Записывает в Component->bAutoRebuildTreeOnInstanceChanges значение bPreviousValue
1382   Если (bInvalidateLightingCache)
1384     Вызывает Component->InvalidateLightingCache()
1385     Записывает в bInvalidateLightingCache значение false
```

<a id="sym-1429130"></a>

## FFoliageStaticMesh::Refresh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1390 · function

```
void FFoliageStaticMesh::Refresh(bool Async,bool Force)
```

AST · строки 1390–1396

```
1392 Если (Component != nullptr)
1394   Вызывает Component->BuildTreeIfOutdated(Async, Force)
```

<a id="sym-1429131"></a>

## FFoliageStaticMesh::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1398 · function

```
void FFoliageStaticMesh::OnHiddenEditorViewMaskChanged(uint64 InHiddenEditorViews)
```

AST · строки 1398–1407

```
1400 Объявляет — UFoliageInstancedStaticMeshComponent* FoliageComponent = Cast<UFoliageInstancedStaticMeshComponent>(Component);
1402 Если (FoliageComponent && FoliageComponent->FoliageHiddenEditorViews != InHiddenEditorViews)
1404   Записывает в FoliageComponent->FoliageHiddenEditorViews значение InHiddenEditorViews
1405   Вызывает FoliageComponent->MarkRenderStateDirty()
```

<a id="sym-1429132"></a>

## FFoliageStaticMesh::PreEditUndo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1409 · function

```
void FFoliageStaticMesh::PreEditUndo(UFoliageType * FoliageType)
```

AST · строки 1409–1418

```
1411 Если (UFoliageType_InstancedStaticMesh* FoliageType_InstancedStaticMesh = Cast<UFoliageType_InstancedStaticMesh>(FoliageType))
1413   Если (FoliageType_InstancedStaticMesh->GetStaticMesh() != nullptr)
1415     Вызывает FoliageType_InstancedStaticMesh->GetStaticMesh()->GetOnExtendedBoundsChanged().RemoveAll(this)
```

<a id="sym-1429133"></a>

## FFoliageStaticMesh::PostEditUndo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1420 · function

```
void FFoliageStaticMesh::PostEditUndo(FFoliageInfo * InInfo,UFoliageType * FoliageType)
```

AST · строки 1420–1433

```
1422 Вызывает FFoliageImpl::PostEditUndo(InInfo, FoliageType)
1423 Если (UFoliageType_InstancedStaticMesh* FoliageType_InstancedStaticMesh = Cast<UFoliageType_InstancedStaticMesh>(FoliageType))
1425   Если (Component != nullptr && FoliageType_InstancedStaticMesh->GetStaticMesh() != nullptr)
1427     Вызывает FoliageType_InstancedStaticMesh->GetStaticMesh()->GetOnExtendedBoundsChanged().AddRaw(this, &FFoliageStaticMesh::HandleComponentMeshBoundsChanged)
1430   Вызывает CheckComponentClass(FoliageType_InstancedStaticMesh)
1431   Вызывает Reapply(FoliageType)
```

<a id="sym-1429134"></a>

## FFoliageStaticMesh::NotifyFoliageTypeWillChange

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1435 · function

```
void FFoliageStaticMesh::NotifyFoliageTypeWillChange(UFoliageType * FoliageType)
```

AST · строки 1435–1447

```
1437 Если (Component != nullptr)
1439   Если (UFoliageType_InstancedStaticMesh* FoliageType_InstancedStaticMesh = Cast<UFoliageType_InstancedStaticMesh>(FoliageType))
1441     Если (FoliageType_InstancedStaticMesh->GetStaticMesh() != nullptr)
1443       Вызывает FoliageType_InstancedStaticMesh->GetStaticMesh()->GetOnExtendedBoundsChanged().RemoveAll(this)
```

<a id="sym-1429135"></a>

## FFoliageStaticMesh::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1449 · function

```
bool FFoliageStaticMesh::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

AST · строки 1449–1469

```
1451 Объявляет — UFoliageType_InstancedStaticMesh* FoliageType_InstancedStaticMesh = Cast<UFoliageType_InstancedStaticMesh>(FoliageType);
1452 Вызывает check(FoliageType_InstancedStaticMesh)
1453 Вызывает CheckComponentClass(FoliageType_InstancedStaticMesh)
1454 Вызывает UpdateComponentSettings(FoliageType_InstancedStaticMesh)
1456 Если (bSourceChanged && Component != nullptr && Component->GetStaticMesh() != nullptr)
1459   Если (FoliageType_InstancedStaticMesh->GetStaticMesh() != nullptr)
1461     Вызывает Component->GetStaticMesh()->GetOnExtendedBoundsChanged().AddRaw(this, &FFoliageStaticMesh::HandleComponentMeshBoundsChanged)
1464     Вызывает Component->BuildTreeIfOutdated(true, false)
1468 Возвращает false
```

<a id="sym-1429136"></a>

## FFoliageStaticMesh::EnterEditMode

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1471 · function

```
void FFoliageStaticMesh::EnterEditMode()
```

AST · строки 1471–1487

```
1473 Если (Component == nullptr)
1475   Завершает вызов без значения
1478 Если (Component->GetStaticMesh() != nullptr)
1480   Вызывает Component->GetStaticMesh()->GetOnExtendedBoundsChanged().AddRaw(this, &FFoliageStaticMesh::HandleComponentMeshBoundsChanged)
1482   Вызывает Component->BuildTreeIfOutdated(true, false)
1485 Записывает в Component->bCanEnableDensityScaling значение false
1486 Вызывает Component->UpdateDensityScaling()
```

<a id="sym-1429137"></a>

## FFoliageStaticMesh::ExitEditMode

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1489 · function

```
void FFoliageStaticMesh::ExitEditMode()
```

AST · строки 1489–1503

```
1491 Если (Component == nullptr)
1493   Завершает вызов без значения
1496 Если (Component->GetStaticMesh() != nullptr)
1498   Вызывает Component->GetStaticMesh()->GetOnExtendedBoundsChanged().RemoveAll(this)
1501 Записывает в Component->bCanEnableDensityScaling значение true
1502 Вызывает Component->UpdateDensityScaling()
```

<a id="sym-1429138"></a>

## FFoliageStaticMesh::CreateNewComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1505 · function

```
void FFoliageStaticMesh::CreateNewComponent(const UFoliageType * InSettings)
```

AST · строки 1505–1552

```
1507 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageCreateComponent)
1509 Вызывает check(!Component)
1510 Объявляет — const UFoliageType_InstancedStaticMesh* FoliageType_InstancedStaticMesh = Cast<UFoliageType_InstancedStaticMesh>(InSettings);
1512 Объявляет — UClass* ComponentClass = FoliageType_InstancedStaticMesh->GetComponentClass();
1513 Если (ComponentClass == nullptr)
1515   Записывает в ComponentClass значение UFoliageInstancedStaticMeshComponent::StaticClass()
1518 Объявляет — AInstancedFoliageActor* IFA = GetIFA();
1519 Объявляет — UFoliageInstancedStaticMeshComponent* FoliageComponent = NewObject<UFoliageInstancedStaticMeshComponent>(IFA, ComponentClass, NAME_None, RF_Transactional);
1520 Вызывает IFA->AddInstanceComponent(FoliageComponent)
1522 Вызывает check(FoliageType_InstancedStaticMesh)
1524 Записывает в Component значение FoliageComponent
1525 Вызывает Component->SetStaticMesh(FoliageType_InstancedStaticMesh->GetStaticMesh())
1526 Записывает в Component->bSelectable значение true
1527 Записывает в Component->bHasPerInstanceHitProxies значение true
1529 Если (Component->GetStaticMesh() != nullptr)
1531   Вызывает Component->GetStaticMesh()->GetOnExtendedBoundsChanged().AddRaw(this, &FFoliageStaticMesh::HandleComponentMeshBoundsChanged)
1534 Записывает в FoliageComponent->FoliageHiddenEditorViews значение InSettings->HiddenEditorViews
1536 Вызывает UpdateComponentSettings(FoliageType_InstancedStaticMesh)
1538 Вызывает Component->SetupAttachment(IFA->GetRootComponent())
1540 Если (IFA->GetRootComponent()->IsRegistered())
1542   Вызывает Component->RegisterComponent()
1546 Вызывает Component->SetWorldTransform(IFA->GetRootComponent()->GetComponentTransform())
1549 Вызывает Component->Modify()
1551 Вызывает Component->ClearFlags(RF_Transactional)
```

<a id="sym-1429139"></a>

## FFoliageStaticMesh::HandleComponentMeshBoundsChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1554 · function

```
void FFoliageStaticMesh::HandleComponentMeshBoundsChanged(const FBoxSphereBounds & NewBounds)
```

AST · строки 1554–1560

```
1556 Если (Component != nullptr)
1558   Вызывает Component->BuildTreeIfOutdated(true, false)
```

<a id="sym-1429140"></a>

## FFoliageStaticMesh::CheckComponentClass

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1562 · function

```
void FFoliageStaticMesh::CheckComponentClass(const UFoliageType_InstancedStaticMesh * InSettings)
```

AST · строки 1562–1587

```
1564 Если (Component)
1566   Объявляет — UClass* ComponentClass = InSettings->GetComponentClass();
1567   Если (ComponentClass == nullptr)
1569     Записывает в ComponentClass значение UFoliageInstancedStaticMeshComponent::StaticClass()
1572   Если (ComponentClass != Component->GetClass())
1574     Объявляет — AInstancedFoliageActor* IFA = GetIFA();
1575     Вызывает IFA->Modify()
1578     Вызывает Uninitialize()
1581     Вызывает Initialize(InSettings)
1584     Вызывает Reapply(InSettings)
```

<a id="sym-1429141"></a>

## FFoliageStaticMesh::UpdateComponentSettings

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1589 · function

```
void FFoliageStaticMesh::UpdateComponentSettings(const UFoliageType_InstancedStaticMesh * InSettings)
```

AST · строки 1589–1836

```
1591 Если (Component)
1593   Объявляет — bool bNeedsMarkRenderStateDirty = false;
1594   Объявляет — bool bNeedsInvalidateLightingCache = false;
1596   Объявляет — const UFoliageType_InstancedStaticMesh* FoliageType = InSettings;
1597   Если (InSettings->GetClass()->ClassGeneratedBy)
1600     Записывает в FoliageType значение InSettings->GetClass()->GetDefaultObject<UFoliageType_InstancedStaticMesh>()
1603   Если (Component->GetStaticMesh() != FoliageType->GetStaticMesh())
1605     Вызывает Component->SetStaticMesh(FoliageType->GetStaticMesh())
1607     Записывает в bNeedsInvalidateLightingCache значение true
1608     Записывает в bNeedsMarkRenderStateDirty значение true
1611   Если (Component->Mobility != FoliageType->Mobility)
1613     Вызывает Component->SetMobility(FoliageType->Mobility)
1614     Записывает в bNeedsMarkRenderStateDirty значение true
1615     Записывает в bNeedsInvalidateLightingCache значение true
1618   Объявляет — const float FoliageCullDistanceScale = FMath::Clamp(CVarFoliageCullDistanceScale.GetValueOnGameThread(), 0.0f, 1.0f);
1619   Вызывает FoliageUtil::UpdateComponentCullDistance(FoliageType, Component, FoliageCullDistanceScale)
1621   Если (Component->CastShadow != FoliageType->CastShadow)
1623     Записывает в Component->CastShadow значение FoliageType->CastShadow
1624     Записывает в bNeedsMarkRenderStateDirty значение true
1625     Записывает в bNeedsInvalidateLightingCache значение true
1627   Если (Component->bCastDynamicShadow != FoliageType->bCastDynamicShadow)
1629     Записывает в Component->bCastDynamicShadow значение FoliageType->bCastDynamicShadow
1630     Записывает в bNeedsMarkRenderStateDirty значение true
1631     Записывает в bNeedsInvalidateLightingCache значение true
1633   Если (Component->bCastStaticShadow != FoliageType->bCastStaticShadow)
1635     Записывает в Component->bCastStaticShadow значение FoliageType->bCastStaticShadow
1636     Записывает в bNeedsMarkRenderStateDirty значение true
1637     Записывает в bNeedsInvalidateLightingCache значение true
1639   Если (Component->bCastContactShadow != FoliageType->bCastContactShadow)
1641     Записывает в Component->bCastContactShadow значение FoliageType->bCastContactShadow
1642     Записывает в bNeedsMarkRenderStateDirty значение true
1643     Записывает в bNeedsInvalidateLightingCache значение true
1645   Если (Component->ShadowCacheInvalidationBehavior != FoliageType->ShadowCacheInvalidationBehavior)
1647     Записывает в Component->ShadowCacheInvalidationBehavior значение FoliageType->ShadowCacheInvalidationBehavior
1648     Записывает в bNeedsMarkRenderStateDirty значение true
1650   Если (Component->RuntimeVirtualTextures != FoliageType->RuntimeVirtualTextures)
1652     Записывает в Component->RuntimeVirtualTextures значение FoliageType->RuntimeVirtualTextures
1653     Записывает в bNeedsMarkRenderStateDirty значение true
1655   Если (Component->VirtualTextureRenderPassType != FoliageType->VirtualTextureRenderPassType)
1657     Записывает в Component->VirtualTextureRenderPassType значение FoliageType->VirtualTextureRenderPassType
1658     Записывает в bNeedsMarkRenderStateDirty значение true
1660   Если (Component->VirtualTextureCullMips != FoliageType->VirtualTextureCullMips)
1662     Записывает в Component->VirtualTextureCullMips значение static_cast<int8>(FoliageType->VirtualTextureCullMips)
1663     Записывает в bNeedsMarkRenderStateDirty значение true
1665   Если (Component->TranslucencySortPriority != FoliageType->TranslucencySortPriority)
1667     Записывает в Component->TranslucencySortPriority значение FoliageType->TranslucencySortPriority
1668     Записывает в bNeedsMarkRenderStateDirty значение true
1670   Если (Component->bAffectDynamicIndirectLighting != FoliageType->bAffectDynamicIndirectLighting)
1672     Записывает в Component->bAffectDynamicIndirectLighting значение FoliageType->bAffectDynamicIndirectLighting
1673     Записывает в bNeedsMarkRenderStateDirty значение true
1674     Записывает в bNeedsInvalidateLightingCache значение true
1676   Если (Component->bAffectDistanceFieldLighting != FoliageType->bAffectDistanceFieldLighting)
1678     Записывает в Component->bAffectDistanceFieldLighting значение FoliageType->bAffectDistanceFieldLighting
1679     Записывает в bNeedsMarkRenderStateDirty значение true
1680     Записывает в bNeedsInvalidateLightingCache значение true
1682   Если (Component->bCastShadowAsTwoSided != FoliageType->bCastShadowAsTwoSided)
1684     Записывает в Component->bCastShadowAsTwoSided значение FoliageType->bCastShadowAsTwoSided
1685     Записывает в bNeedsMarkRenderStateDirty значение true
1686     Записывает в bNeedsInvalidateLightingCache значение true
1688   Если (Component->bReceivesDecals != FoliageType->bReceivesDecals)
1690     Записывает в Component->bReceivesDecals значение FoliageType->bReceivesDecals
1691     Записывает в bNeedsMarkRenderStateDirty значение true
1692     Записывает в bNeedsInvalidateLightingCache значение true
1694   Если (Component->bOverrideLightMapRes != FoliageType->bOverrideLightMapRes)
1696     Записывает в Component->bOverrideLightMapRes значение FoliageType->bOverrideLightMapRes
1697     Записывает в bNeedsMarkRenderStateDirty значение true
1698     Записывает в bNeedsInvalidateLightingCache значение true
1700   Если (Component->OverriddenLightMapRes != FoliageType->OverriddenLightMapRes)
1702     Записывает в Component->OverriddenLightMapRes значение FoliageType->OverriddenLightMapRes
1703     Записывает в bNeedsMarkRenderStateDirty значение true
1704     Записывает в bNeedsInvalidateLightingCache значение true
1706   Если (Component->GetLightmapType() != FoliageType->LightmapType)
1708     Вызывает Component->SetLightmapType(FoliageType->LightmapType)
1709     Записывает в bNeedsMarkRenderStateDirty значение true
1710     Записывает в bNeedsInvalidateLightingCache значение true
1712   Если (Component->bUseAsOccluder != FoliageType->bUseAsOccluder)
1714     Записывает в Component->bUseAsOccluder значение FoliageType->bUseAsOccluder
1715     Записывает в bNeedsMarkRenderStateDirty значение true
1717   Если (Component->bVisibleInRayTracing != FoliageType->bVisibleInRayTracing)
1719     Записывает в Component->bVisibleInRayTracing значение FoliageType->bVisibleInRayTracing
1720     Записывает в bNeedsMarkRenderStateDirty значение true
1722   Если (Component->bVisibleInReflections != FoliageType->bVisibleInReflections)
1724     Записывает в Component->bVisibleInReflections значение FoliageType->bVisibleInReflections
1725     Записывает в bNeedsMarkRenderStateDirty значение true
1727   Если (Component->bEvaluateWorldPositionOffset != FoliageType->bEvaluateWorldPositionOffset)
1729     Записывает в Component->bEvaluateWorldPositionOffset значение FoliageType->bEvaluateWorldPositionOffset
1730     Записывает в bNeedsMarkRenderStateDirty значение true
1732   Если (Component->bEvaluateWorldPositionOffsetInRayTracing != FoliageType->bEvaluateWorldPositionOffset)
1734     Записывает в Component->bEvaluateWorldPositionOffsetInRayTracing значение FoliageType->bEvaluateWorldPositionOffset
1735     Записывает в bNeedsMarkRenderStateDirty значение true
1737   Если (Component->WorldPositionOffsetDisableDistance != FoliageType->WorldPositionOffsetDisableDistance)
1739     Записывает в Component->WorldPositionOffsetDisableDistance значение FoliageType->WorldPositionOffsetDisableDistance
1740     Записывает в bNeedsMarkRenderStateDirty значение true
1743   Если (Component->NanitePixelProgrammableDistance != FoliageType->NanitePixelProgrammableDistance)
1745     Записывает в Component->NanitePixelProgrammableDistance значение FoliageType->NanitePixelProgrammableDistance
1746     Записывает в bNeedsMarkRenderStateDirty значение true
1750   Если (Component->bEnableDensityScaling != FoliageType->bEnableDensityScaling)
1752     Записывает в Component->bEnableDensityScaling значение FoliageType->bEnableDensityScaling
1754     Вызывает Component->UpdateDensityScaling()
1756     Записывает в bNeedsMarkRenderStateDirty значение true
1759   Если (GetLightingChannelMaskForStruct(Component->LightingChannels) != GetLightingChannelMaskForStruct(FoliageType->LightingChannels))
1761     Записывает в Component->LightingChannels значение FoliageType->LightingChannels
1762     Записывает в bNeedsMarkRenderStateDirty значение true
1765   Объявляет — UFoliageInstancedStaticMeshComponent* FoliageComponent = Cast<UFoliageInstancedStaticMeshComponent>(Component);
1767   Если (FoliageComponent && FoliageComponent->FoliageHiddenEditorViews != InSettings->HiddenEditorViews)
1769     Записывает в FoliageComponent->FoliageHiddenEditorViews значение InSettings->HiddenEditorViews
1770     Записывает в bNeedsMarkRenderStateDirty значение true
1773   Если (Component->bRenderCustomDepth != FoliageType->bRenderCustomDepth)
1775     Записывает в Component->bRenderCustomDepth значение FoliageType->bRenderCustomDepth
1776     Записывает в bNeedsMarkRenderStateDirty значение true
1779   Если (Component->CustomDepthStencilWriteMask != FoliageType->CustomDepthStencilWriteMask)
1781     Записывает в Component->CustomDepthStencilWriteMask значение FoliageType->CustomDepthStencilWriteMask
1782     Записывает в bNeedsMarkRenderStateDirty значение true
1785   Если (Component->CustomDepthStencilValue != FoliageType->CustomDepthStencilValue)
1787     Записывает в Component->CustomDepthStencilValue значение FoliageType->CustomDepthStencilValue
1788     Записывает в bNeedsMarkRenderStateDirty значение true
1791   Если (Component->bEnableAutoLODGeneration != FoliageType->bIncludeInHLOD)
1793     Записывает в Component->bEnableAutoLODGeneration значение FoliageType->bIncludeInHLOD
1794     Записывает в bNeedsMarkRenderStateDirty значение true
1797   Объявляет — const UFoliageType_InstancedStaticMesh* FoliageType_ISM = Cast<UFoliageType_InstancedStaticMesh>(FoliageType);
1798   Если (FoliageType_ISM)
1801     Если (Component->OverrideMaterials.Num() != FoliageType_ISM->OverrideMaterials.Num())
1803       Записывает в Component->OverrideMaterials значение FoliageType_ISM->OverrideMaterials
1804       Записывает в bNeedsMarkRenderStateDirty значение true
1805       Записывает в bNeedsInvalidateLightingCache значение true
1807     Иначе
1809       Цикл — for (int32 Index = 0; Index < FoliageType_ISM->OverrideMaterials.Num(); Index++)
1811         Если (Component->OverrideMaterials[Index] != FoliageType_ISM->OverrideMaterials[Index])
1813           Записывает в Component->OverrideMaterials значение FoliageType_ISM->OverrideMaterials
1814           Записывает в bNeedsMarkRenderStateDirty значение true
1815           Записывает в bNeedsInvalidateLightingCache значение true
1816           Выходит из ближайшего цикла или switch — break;
1822   Вызывает Component->BodyInstance.CopyBodyInstancePropertiesFrom(&FoliageType->BodyInstance)
1824   Вызывает Component->SetCustomNavigableGeometry(FoliageType->CustomNavigableGeometry)
1826   Если (bNeedsInvalidateLightingCache)
1828     Вызывает Component->InvalidateLightingCache()
1831   Если (bNeedsMarkRenderStateDirty)
1833     Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-1429142"></a>

## FFoliageStaticMesh::Reapply

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1838 · function

```
void FFoliageStaticMesh::Reapply(const UFoliageType * FoliageType)
```

AST · строки 1838–1896

```
1840 Если (Component)
1843   Вызывает Component->ClearFlags(RF_Transactional)
1845   Объявляет — const bool bWasRegistered = Component->IsRegistered();
1846   Вызывает Component->UnregisterComponent()
1848   Записывает в Component->bAutoRebuildTreeOnInstanceChanges значение false
1851   Объявляет — const int32 NumInstancesToUpdate = FMath::Min(Component->GetInstanceCount(), Info->Instances.Num());
1852   Если (Component->GetInstanceCount() < Info->Instances.Num())
1855     Объявляет — TArray<FTransform> InstanceTransforms;
1856     Вызывает Algo::Transform(MakeArrayView(Info->Instances.GetData() + Component->GetInstanceCount(), Info->Instances.Num() - Component->GetInstanceCount()), InstanceTransforms, &FFoliageInstance::GetInstanceWorldTransform)
1857     Вызывает Component->AddInstances(InstanceTransforms, /*bShouldReturnIndices*/false, /*bWorldSpace*/true)
1859   Иначе
1859     Если (Component->GetInstanceCount() > Info->Instances.Num())
1862       Объявляет — TArray<int32> InstancesToRemove;
1863       Цикл — for (int32 InstanceIndex = Info->Instances.Num(); InstanceIndex < Component->GetInstanceCount(); ++InstanceIndex)
1865         Вызывает InstancesToRemove.Add(InstanceIndex)
1867       Вызывает Component->RemoveInstances(InstancesToRemove)
1869   Вызывает check(Component->GetInstanceCount() == Info->Instances.Num())
1870   Если (NumInstancesToUpdate > 0)
1873     Объявляет — TArray<FTransform> InstanceTransforms;
1874     Вызывает Algo::Transform(MakeArrayView(Info->Instances.GetData(), NumInstancesToUpdate), InstanceTransforms, &FFoliageInstance::GetInstanceWorldTransform)
1875     Вызывает Component->BatchUpdateInstancesTransforms(0, InstanceTransforms, /*bWorldSpace*/true, /*bMarkRenderStateDirty*/true, /*bTeleport*/true)
1878   Записывает в Component->bAutoRebuildTreeOnInstanceChanges значение true
1879   Вызывает Component->BuildTreeIfOutdated(true, true)
1882   Вызывает Component->ClearInstanceSelection()
1883   Если (Info->SelectedIndices.Num())
1885     Перебор — for (int32 i : Info->SelectedIndices)
1887       Вызывает Component->SelectInstance(true, i, 1)
1891   Если (bWasRegistered)
1893     Вызывает Component->RegisterComponent()
```

<a id="sym-1429143"></a>

## FFoliageStaticMesh::SMInstanceIdToFoliageInstanceId

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1898 · function

```
FFoliageInstanceId FFoliageStaticMesh::SMInstanceIdToFoliageInstanceId(const FSMInstanceId & InstanceId) const
```

AST · строки 1898–1902

```
1900 Вызывает check(InstanceId.ISMComponent == Component)
1901 Возвращает FFoliageInstanceId{ Info, InstanceId.InstanceIndex }
```

<a id="sym-1429144"></a>

## FFoliageStaticMesh::SMInstanceIdsToFoliageInstanceIds

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1904 · function

```
TArray<FFoliageInstanceId> FFoliageStaticMesh::SMInstanceIdsToFoliageInstanceIds(TArrayView<const FSMInstanceId> InstanceIds) const
```

AST · строки 1904–1913

```
1906 Объявляет — TArray<FFoliageInstanceId> FoliageInstanceIds;
1907 Вызывает FoliageInstanceIds.Reserve(InstanceIds.Num())
1908 Перебор — for (const FSMInstanceId& InstanceId : InstanceIds)
1910   Вызывает FoliageInstanceIds.Add(SMInstanceIdToFoliageInstanceId(InstanceId))
1912 Возвращает FoliageInstanceIds
```

<a id="sym-1429145"></a>

## FFoliageImpl::GetIFA

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1915 · function

```
AInstancedFoliageActor * FFoliageImpl::GetIFA() const
```

AST · строки 1915–1918

```
1917 Возвращает Info->IFA
```

<a id="sym-1429146"></a>

## FFoliageStaticMesh::CanEditSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1922 · function

```
bool FFoliageStaticMesh::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

AST · строки 1922–1930

```
1924 Ветка препроцессора — #if WITH_EDITOR
1925   Объявляет — const FFoliageInstanceId FoliageInstanceId = SMInstanceIdToFoliageInstanceId(InstanceId);
1926   Возвращает GetIFA()->CanEditFoliageInstance(FoliageInstanceId)
1927   Ветка препроцессора — #else
1928     Возвращает false
```

<a id="sym-1429147"></a>

## FFoliageStaticMesh::CanMoveSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1932 · function

```
bool FFoliageStaticMesh::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType WorldType) const
```

AST · строки 1932–1940

```
1934 Ветка препроцессора — #if WITH_EDITOR
1935   Объявляет — const FFoliageInstanceId FoliageInstanceId = SMInstanceIdToFoliageInstanceId(InstanceId);
1936   Возвращает GetIFA()->CanMoveFoliageInstance(FoliageInstanceId, WorldType)
1937   Ветка препроцессора — #else
1938     Возвращает false
```

<a id="sym-1429148"></a>

## FFoliageStaticMesh::GetSMInstanceTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1942 · function

```
bool FFoliageStaticMesh::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 1942–1950

```
1944 Ветка препроцессора — #if WITH_EDITOR
1945   Объявляет — const FFoliageInstanceId FoliageInstanceId = SMInstanceIdToFoliageInstanceId(InstanceId);
1946   Возвращает GetIFA()->GetFoliageInstanceTransform(FoliageInstanceId, OutInstanceTransform, bWorldSpace)
1947   Ветка препроцессора — #else
1948     Возвращает false
```

<a id="sym-1429149"></a>

## FFoliageStaticMesh::SetSMInstanceTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1952 · function

```
bool FFoliageStaticMesh::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 1952–1960

```
1954 Ветка препроцессора — #if WITH_EDITOR
1955   Объявляет — const FFoliageInstanceId FoliageInstanceId = SMInstanceIdToFoliageInstanceId(InstanceId);
1956   Возвращает GetIFA()->SetFoliageInstanceTransform(FoliageInstanceId, InstanceTransform, bWorldSpace, bTeleport)
1957   Ветка препроцессора — #else
1958     Возвращает false
```

<a id="sym-1429150"></a>

## FFoliageStaticMesh::NotifySMInstanceMovementStarted

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1962 · function

```
void FFoliageStaticMesh::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

AST · строки 1962–1968

```
1964 Ветка препроцессора — #if WITH_EDITOR
1965   Объявляет — const FFoliageInstanceId FoliageInstanceId = SMInstanceIdToFoliageInstanceId(InstanceId);
1966   Вызывает GetIFA()->NotifyFoliageInstanceMovementStarted(FoliageInstanceId)
```

<a id="sym-1429151"></a>

## FFoliageStaticMesh::NotifySMInstanceMovementOngoing

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1970 · function

```
void FFoliageStaticMesh::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

AST · строки 1970–1976

```
1972 Ветка препроцессора — #if WITH_EDITOR
1973   Объявляет — const FFoliageInstanceId FoliageInstanceId = SMInstanceIdToFoliageInstanceId(InstanceId);
1974   Вызывает GetIFA()->NotifyFoliageInstanceMovementOngoing(FoliageInstanceId)
```

<a id="sym-1429152"></a>

## FFoliageStaticMesh::NotifySMInstanceMovementEnded

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1978 · function

```
void FFoliageStaticMesh::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

AST · строки 1978–1984

```
1980 Ветка препроцессора — #if WITH_EDITOR
1981   Объявляет — const FFoliageInstanceId FoliageInstanceId = SMInstanceIdToFoliageInstanceId(InstanceId);
1982   Вызывает GetIFA()->NotifyFoliageInstanceMovementEnded(FoliageInstanceId)
```

<a id="sym-1429153"></a>

## FFoliageStaticMesh::NotifySMInstanceSelectionChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1986 · function

```
void FFoliageStaticMesh::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

AST · строки 1986–1992

```
1988 Ветка препроцессора — #if WITH_EDITOR
1989   Объявляет — const FFoliageInstanceId FoliageInstanceId = SMInstanceIdToFoliageInstanceId(InstanceId);
1990   Вызывает GetIFA()->NotifyFoliageInstanceSelectionChanged(FoliageInstanceId, bIsSelected)
```

<a id="sym-1429154"></a>

## FFoliageStaticMesh::DeleteSMInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 1994 · function

```
bool FFoliageStaticMesh::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

AST · строки 1994–2002

```
1996 Ветка препроцессора — #if WITH_EDITOR
1997   Объявляет — const TArray<FFoliageInstanceId> FoliageInstanceIds = SMInstanceIdsToFoliageInstanceIds(InstanceIds);
1998   Возвращает GetIFA()->DeleteFoliageInstances(FoliageInstanceIds)
1999   Ветка препроцессора — #else
2000     Возвращает false
```

<a id="sym-1429155"></a>

## FFoliageStaticMesh::DuplicateSMInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2004 · function

```
bool FFoliageStaticMesh::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

AST · строки 2004–2022

```
2006 Ветка препроцессора — #if WITH_EDITOR
2007   Объявляет — const TArray<FFoliageInstanceId> FoliageInstanceIds = SMInstanceIdsToFoliageInstanceIds(InstanceIds);
2009   Объявляет — TArray<FFoliageInstanceId> NewFoliageInstanceIds;
2010   Объявляет — const bool bDidDuplicate = GetIFA()->DuplicateFoliageInstances(FoliageInstanceIds, NewFoliageInstanceIds);
2012   Вызывает OutNewInstanceIds.Reset(NewFoliageInstanceIds.Num())
2013   Перебор — for (const FFoliageInstanceId& NewFoliageInstanceId : NewFoliageInstanceIds)
2015     Вызывает OutNewInstanceIds.Add(FSMInstanceId{ NewFoliageInstanceId.Info->GetComponent(), NewFoliageInstanceId.Index })
2018   Возвращает bDidDuplicate
2019   Ветка препроцессора — #else
2020     Возвращает false
```

<a id="sym-1429156"></a>

## FFoliageInfo::FFoliageInfo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2027 · function

```
FFoliageInfo::FFoliageInfo()
```

AST · строки 2027–2034

```
2028 Инициализирует — : Type(EFoliageImplType::StaticMesh) #if WITH_EDITORONLY_DATA , IFA(nullptr) // This will cover cases of running in editor or as editor with -game. We do not want this during cooking. , InstanceHash(GIsEditor || IsRunningGame() ? new FFoliageInstanceHash() : nullptr)
2034 Пустое тело функции.
```

<a id="sym-1429157"></a>

## FFoliageInfo::~FFoliageInfo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2036 · function

```
FFoliageInfo::~FFoliageInfo()
```

AST · строки 2036–2037

```
2037 Пустое тело функции.
```

<a id="sym-1429158"></a>

## FFoliageInfo::GetComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2039 · function

```
UHierarchicalInstancedStaticMeshComponent * FFoliageInfo::GetComponent() const
```

AST · строки 2039–2048

```
2041 Если (Type == EFoliageImplType::StaticMesh && Implementation.IsValid())
2043   Объявляет — FFoliageStaticMesh* FoliageStaticMesh = StaticCast<FFoliageStaticMesh*>(Implementation.Get());
2044   Возвращает FoliageStaticMesh->Component
2047 Возвращает nullptr
```

<a id="sym-1429159"></a>

## FFoliageInfo::AddReferencedObjects

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2050 · function

```
void FFoliageInfo::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 2050–2056

```
2052 Если (Implementation.IsValid())
2054   Вызывает Implementation->AddReferencedObjects(InThis, Collector)
```

<a id="sym-1429160"></a>

## FFoliageInfo::PostSerialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2058 · function

```
void FFoliageInfo::PostSerialize(FArchive & Ar)
```

AST · строки 2058–2064

```
2060 Если (Implementation)
2062   Вызывает Implementation->PostSerialize(Ar)
```

<a id="sym-1429161"></a>

## FFoliageInfo::PostLoad

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2066 · function

```
void FFoliageInfo::PostLoad()
```

AST · строки 2066–2072

```
2068 Если (Implementation)
2070   Вызывает Implementation->PostLoad()
```

<a id="sym-1429162"></a>

## FFoliageInfo::CreateImplementation

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2074 · function

```
void FFoliageInfo::CreateImplementation(EFoliageImplType InType)
```

AST · строки 2074–2093

```
2076 Вызывает check(InType != EFoliageImplType::Unknown)
2077 Вызывает check(!Implementation.IsValid())
2079 Записывает в Type значение InType
2081 Если (Type == EFoliageImplType::StaticMesh)
2083   Вызывает Implementation.Reset(new FFoliageStaticMesh(this, nullptr))
2085 Иначе
2085   Если (Type == EFoliageImplType::Actor)
2087     Вызывает Implementation.Reset(new FFoliageActor(this))
2089   Иначе
2089     Если (Type == EFoliageImplType::ISMActor)
2091       Вызывает Implementation.Reset(new FFoliageISMActor(this))
```

<a id="sym-1429163"></a>

## FFoliageInfo::GetOverlappingSphereCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2095 · function

```
int32 FFoliageInfo::GetOverlappingSphereCount(const FSphere & Sphere) const
```

AST · строки 2095–2103

```
2097 Если (Implementation.IsValid())
2099   Возвращает Implementation->GetOverlappingSphereCount(Sphere)
2102 Возвращает 0
```

<a id="sym-1429164"></a>

## FFoliageInfo::GetOverlappingBoxCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2105 · function

```
int32 FFoliageInfo::GetOverlappingBoxCount(const FBox & Box) const
```

AST · строки 2105–2113

```
2107 Если (Implementation.IsValid())
2109   Возвращает Implementation->GetOverlappingBoxCount(Box)
2112 Возвращает 0
```

<a id="sym-1429165"></a>

## FFoliageInfo::GetOverlappingBoxTransforms

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2115 · function

```
void FFoliageInfo::GetOverlappingBoxTransforms(const FBox & Box,TArray<FTransform> & OutTransforms) const
```

AST · строки 2115–2121

```
2117 Если (Implementation.IsValid())
2119   Вызывает Implementation->GetOverlappingBoxTransforms(Box, OutTransforms)
```

<a id="sym-1429166"></a>

## FFoliageInfo::GetOverlappingMeshCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2123 · function

```
void FFoliageInfo::GetOverlappingMeshCount(const FSphere & Sphere,TMap<UStaticMesh *,int32> & OutCounts) const
```

AST · строки 2123–2129

```
2125 Если (Implementation.IsValid())
2127   Вызывает Implementation->GetOverlappingMeshCount(Sphere, OutCounts)
```

<a id="sym-1429167"></a>

## FFoliageInfo::GetImplementationType

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2132 · function

```
EFoliageImplType FFoliageInfo::GetImplementationType(const UFoliageType * FoliageType) const
```

AST · строки 2132–2152

```
2134 Если (FoliageType->IsA<UFoliageType_InstancedStaticMesh>())
2136   Возвращает EFoliageImplType::StaticMesh
2138 Иначе
2138   Если (FoliageType->IsA<UFoliageType_Actor>())
2140     Объявляет — const UFoliageType_Actor* ActorFoliageType = Cast<UFoliageType_Actor>(FoliageType);
2141     Если (ActorFoliageType->bStaticMeshOnly)
2143       Возвращает EFoliageImplType::ISMActor
2145     Иначе
2147       Возвращает EFoliageImplType::Actor
2151 Возвращает EFoliageImplType::Unknown
```

<a id="sym-1429168"></a>

## FFoliageInfo::CreateImplementation

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2154 · function

```
void FFoliageInfo::CreateImplementation(const UFoliageType * FoliageType)
```

AST · строки 2154–2159

```
2156 Вызывает check(!Implementation.IsValid())
2158 Вызывает CreateImplementation(GetImplementationType(FoliageType))
```

<a id="sym-1429169"></a>

## FFoliageInfo::Initialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2161 · function

```
void FFoliageInfo::Initialize(const UFoliageType * FoliageType)
```

AST · строки 2161–2166

```
2163 Вызывает check(!IsInitialized())
2164 Вызывает check(Implementation.IsValid())
2165 Вызывает Implementation->Initialize(FoliageType)
```

<a id="sym-1429170"></a>

## FFoliageInfo::Uninitialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2168 · function

```
void FFoliageInfo::Uninitialize()
```

AST · строки 2168–2173

```
2170 Вызывает check(IsInitialized())
2171 Вызывает FoliageTypeUpdateGuid.Invalidate()
2172 Вызывает Implementation->Uninitialize()
```

<a id="sym-1429171"></a>

## FFoliageInfo::IsInitialized

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2175 · function

```
bool FFoliageInfo::IsInitialized() const
```

AST · строки 2175–2178

```
2177 Возвращает Implementation.IsValid() && Implementation->IsInitialized()
```

<a id="sym-1429172"></a>

## FFoliageInfo::NotifyFoliageTypeWillChange

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2180 · function

```
void FFoliageInfo::NotifyFoliageTypeWillChange(UFoliageType * FoliageType)
```

Передаёт управление Implementation->NotifyFoliageTypeWillChange с аргументами FoliageType. Сам вызов записан как отдельная инструкция.

AST · строки 2180–2183

```
2182 Вызывает Implementation->NotifyFoliageTypeWillChange(FoliageType)
```

<a id="sym-1429173"></a>

## FFoliageInfo::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2185 · function

```
void FFoliageInfo::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

AST · строки 2185–2192

```
2187 Записывает в FoliageTypeUpdateGuid значение FoliageType->UpdateGuid
2188 Если (Implementation->NotifyFoliageTypeChanged(FoliageType, bSourceChanged))
2190   Вызывает ReallocateClusters(FoliageType)
```

<a id="sym-1429174"></a>

## FFoliageInfo::CheckValid

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2194 · function

```
void FFoliageInfo::CheckValid()
```

AST · строки 2194–2232

```
2196 Ветка препроцессора — #if DO_FOLIAGE_CHECK
2197   Объявляет — int32 ClusterTotal = 0;
2198   Объявляет — int32 ComponentTotal = 0;
2200   Вызывает check(Instances.Num() == Implementation->GetInstanceCount())
2202   Вызывает InstanceHash->CheckInstanceCount(Instances.Num())
2204   Объявляет — int32 ComponentHashTotal = 0;
2205   Перебор — for (const auto& Pair : ComponentHash)
2207     Обновляет ComponentHashTotal операцией += с Pair.Value.Num()
2209   Вызывает check(ComponentHashTotal == Instances.Num())
2211   Ветка препроцессора — #if FOLIAGE_CHECK_TRANSFORM
2213     Объявляет — int32 MismatchCount = 0;
2214     Цикл — for (int32 i = 0; i < Instances.Num(); ++i)
2216       Объявляет — FTransform InstanceToWorldEd = Instances[i].GetInstanceWorldTransform();
2217       Объявляет — FTransform InstanceToWorldImpl = Implementation->GetInstanceWorldTransform(i);
2219       Если (!InstanceToWorldEd.Equals(InstanceToWorldImpl))
2221         Операция — MismatchCount++
2225     Если (MismatchCount != 0)
2227       Вызывает UE_LOGF(LogInstancedFoliage, Log, "transform mismatch: %d", MismatchCount)
```

<a id="sym-1429175"></a>

## FFoliageInfo::ForEachSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2234 · function

```
void FFoliageInfo::ForEachSMInstance(TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 2234–2240

```
2236 Если (Implementation)
2238   Вызывает Implementation->ForEachSMInstance(Callback)
```

<a id="sym-1429176"></a>

## FFoliageInfo::ForEachSMInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2242 · function

```
void FFoliageInfo::ForEachSMInstance(int32 InstanceIndex,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 2242–2248

```
2244 Если (Implementation)
2246   Вызывает Implementation->ForEachSMInstance(InstanceIndex, Callback)
```

<a id="sym-1429177"></a>

## FFoliageInfo::ClearSelection

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2252 · function

```
void FFoliageInfo::ClearSelection()
```

AST · строки 2252–2259

```
2254 Если (Instances.Num() > 0)
2256   Вызывает Implementation->ClearSelection(SelectedIndices)
2257   Вызывает SelectedIndices.Empty()
```

<a id="sym-1429178"></a>

## FFoliageInfo::SetRandomSeed

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2261 · function

```
void FFoliageInfo::SetRandomSeed(int32 seed)
```

AST · строки 2261–2268

```
2263 Если (Type == EFoliageImplType::StaticMesh)
2265   Объявляет — FFoliageStaticMesh* FoliageStaticMesh = StaticCast<FFoliageStaticMesh*>(Implementation.Get());
2266   Записывает в FoliageStaticMesh->Component->InstancingRandomSeed значение 1
```

<a id="sym-1429179"></a>

## FFoliageInfo::SetInstanceWorldTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2270 · function

```
void FFoliageInfo::SetInstanceWorldTransform(int32 InstanceIndex,const FTransform & Transform,bool bTeleport)
```

Передаёт управление Implementation->SetInstanceWorldTransform с аргументами InstanceIndex, Transform, bTeleport. Сам вызов записан как отдельная инструкция.

AST · строки 2270–2273

```
2272 Вызывает Implementation->SetInstanceWorldTransform(InstanceIndex, Transform, bTeleport)
```

<a id="sym-1429180"></a>

## FFoliageInfo::AddInstanceImpl

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2275 · function

```
void FFoliageInfo::AddInstanceImpl(const FFoliageInstance & InNewInstance,FFoliageInfo::FAddImplementationFunc ImplementationFunc)
```

AST · строки 2275–2293

```
2278 Объявляет — int32 InstanceIndex = Instances.Add(InNewInstance);
2279 Объявляет — FFoliageInstance& AddedInstance = Instances[InstanceIndex];
2281 Записывает в AddedInstance.BaseId значение IFA->InstanceBaseCache.AddInstanceBaseId(ShouldAttachToBaseComponent()? InNewInstance.BaseComponent : nullptr)
2282 Если (AddedInstance.BaseId == FFoliageInstanceBaseCache::InvalidBaseId)
2284   Записывает в AddedInstance.BaseComponent значение nullptr
2288 Вызывает AddToBaseHash(InstanceIndex)
2289 Вызывает InstanceHash->InsertInstance(AddedInstance.Location, InstanceIndex)
2292 Вызывает ImplementationFunc(Implementation.Get(), IFA, AddedInstance)
```

<a id="sym-1429181"></a>

## FFoliageInfo::AddInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2295 · function

```
void FFoliageInfo::AddInstances(const UFoliageType * InSettings,const TArray<const FFoliageInstance * > & InNewInstances)
```

AST · строки 2295–2298

```
2297 Вызывает AddInstancesImpl(InSettings, InNewInstances, [](FFoliageImpl* Impl, AInstancedFoliageActor* LocalIFA, const FFoliageInstance& LocalInstance) { Impl->AddInstance(LocalInstance); })
```

<a id="sym-1429182"></a>

## FFoliageInfo::AddInstances::__anon902e9e490102

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2297 · function

```
FFoliageInfo::AddInstances::__anon902e9e490102(FFoliageImpl* Impl, AInstancedFoliageActor* LocalIFA, const FFoliageInstance& LocalInstance)
```

Лямбда AST · строки 2297–2297

```
2297 Захват лямбды — []
2297 Вызывает Impl->AddInstance(LocalInstance)
```

<a id="sym-1429183"></a>

## FFoliageInfo::ReserveAdditionalInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2300 · function

```
void FFoliageInfo::ReserveAdditionalInstances(const UFoliageType * InSettings,uint32 ReserveNum)
```

AST · строки 2300–2304

```
2302 Вызывает Instances.Reserve(Instances.Num() + ReserveNum)
2303 Вызывает Implementation->PreAddInstances(InSettings, ReserveNum)
```

<a id="sym-1429184"></a>

## FFoliageInfo::AddInstancesImpl

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2306 · function

```
void FFoliageInfo::AddInstancesImpl(const UFoliageType * InSettings,const TArray<const FFoliageInstance * > & InNewInstances,FFoliageInfo::FAddImplementationFunc ImplementationFunc)
```

AST · строки 2306–2326

```
2308 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageAddInstance)
2310 Вызывает IFA->Modify()
2312 Вызывает Implementation->PreAddInstances(InSettings, InNewInstances.Num())
2314 Вызывает Implementation->BeginUpdate()
2316 Вызывает Instances.Reserve(Instances.Num() + InNewInstances.Num())
2318 Перебор — for (const FFoliageInstance* Instance : InNewInstances)
2320   Вызывает AddInstanceImpl(*Instance, ImplementationFunc)
2323 Вызывает CheckValid()
2325 Вызывает Implementation->EndUpdate()
```

<a id="sym-1429185"></a>

## FFoliageInfo::AddInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2328 · function

```
void FFoliageInfo::AddInstance(const UFoliageType * InSettings,const FFoliageInstance & InNewInstance,UActorComponent * InBaseComponent)
```

AST · строки 2328–2337

```
2330 Объявляет — FFoliageInstance Instance = InNewInstance;
2331 Записывает в Instance.BaseId значение IFA->InstanceBaseCache.AddInstanceBaseId(ShouldAttachToBaseComponent() ? InBaseComponent : nullptr)
2332 Если (Instance.BaseId == FFoliageInstanceBaseCache::InvalidBaseId)
2334   Записывает в Instance.BaseComponent значение nullptr
2336 Вызывает AddInstance(InSettings, Instance)
```

<a id="sym-1429186"></a>

## FFoliageInfo::AddInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2339 · function

```
void FFoliageInfo::AddInstance(const UFoliageType * InSettings,const FFoliageInstance & InNewInstance)
```

Передаёт управление AddInstances с аргументами InSettings, { &InNewInstance }. Сам вызов записан как отдельная инструкция.

AST · строки 2339–2342

```
2341 Вызывает AddInstances(InSettings, { &InNewInstance })
```

<a id="sym-1429187"></a>

## FFoliageInfo::MoveInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2344 · function

```
void FFoliageInfo::MoveInstances(AInstancedFoliageActor * InToIFA,const TSet<int32> & InInstancesToMove,bool bKeepSelection)
```

AST · строки 2344–2415

```
2346 Объявляет — const UFoliageType* FoliageType = IFA->FindFoliageType(this);
2347 Вызывает check(FoliageType)
2349 Вызывает IFA->Modify()
2351 Объявляет — FFoliageInfo* OutFoliageInfo = nullptr;
2352 Объявляет — UFoliageType* ToFoliageType = nullptr;
2353 Если (InToIFA)
2355   Вызывает InToIFA->Modify()
2356   Записывает в ToFoliageType значение InToIFA->AddFoliageType(FoliageType, &OutFoliageInfo)
2359 Объявляет — TArray<int32> NewSelectedIndices;
2361 Операция — struct FFoliageMoveInstance : FFoliageInstance { FFoliageMoveInstance(const FFoliageInstance& InInstance, UActorComponent* InBaseComponent) : FFoliageInstance(InInstance) { BaseComponent = InBaseComponent; } UObject* InstanceImplementation = nullptr; }
2371 Объявляет — TArray<int32> InstancesToMove = InInstancesToMove.Array();
2372 Объявляет — TMap<int32, FFoliageMoveInstance> MoveData;
2373 Вызывает MoveData.Reserve(InInstancesToMove.Num())
2375 Перебор — for (int32 InstanceIndex : InInstancesToMove)
2377   Вызывает MoveData.Add(InstanceIndex, FFoliageMoveInstance(Instances[InstanceIndex], IFA->GetBaseComponentFromBaseId(Instances[InstanceIndex].BaseId)))
2378   Если (bKeepSelection && OutFoliageInfo && SelectedIndices.Contains(InstanceIndex))
2380     Вызывает NewSelectedIndices.Add(OutFoliageInfo->Instances.Num() + MoveData.Num() - 1)
2384 Вызывает RemoveInstancesImpl(InstancesToMove, true, [&MoveData](FFoliageImpl* Impl, int32 Index) { Impl->MoveInstance(Index, MoveData[Index].InstanceImplementation); })
2389 Объявляет — TArray<const FFoliageInstance*> NewInstances;
2390 Вызывает NewInstances.Reserve(MoveData.Num())
2391 Вызывает Algo::Transform(MoveData, NewInstances, [](const TPair<int32, FFoliageMoveInstance>& Pair) { return &Pair.Value; })
2396 Если (InToIFA)
2398   Объявляет — int32 AddedIndex = 0;
2400   Вызывает OutFoliageInfo->AddInstancesImpl(ToFoliageType, NewInstances, [&](FFoliageImpl* Impl, AInstancedFoliageActor* LocalIFA, const FFoliageInstance& LocalInstance) { const FFoliageMoveInstance* MoveInstance = StaticCast<const FFoliageMoveInstance*>(NewInstances[AddedIndex]); Impl->AddExistingInstance(LocalInstance, MoveInstance->InstanceImplementation); AddedIndex++; })
2407   Вызывает OutFoliageInfo->Refresh(true, true)
2410   Если (NewSelectedIndices.Num())
2412     Вызывает OutFoliageInfo->SelectInstances(true, NewSelectedIndices)
```

<a id="sym-1429188"></a>

## FFoliageInfo::MoveInstances::FFoliageMoveInstance::FFoliageMoveInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2363 · function

```
FFoliageInfo::MoveInstances::FFoliageMoveInstance::FFoliageMoveInstance(const FFoliageInstance & InInstance,UActorComponent * InBaseComponent)
```

AST · строки 2363–2367

```
2364 Инициализирует — : FFoliageInstance(InInstance)
2366 Записывает в BaseComponent значение InBaseComponent
```

<a id="sym-1429189"></a>

## FFoliageInfo::MoveInstances::__anon902e9e490202

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2385 · function

```
FFoliageInfo::MoveInstances::__anon902e9e490202(FFoliageImpl* Impl, int32 Index)
```

Лямбда AST · строки 2385–2387

```
2384 Захват лямбды — [&MoveData]
2386 Вызывает Impl->MoveInstance(Index, MoveData[Index].InstanceImplementation)
```

<a id="sym-1429190"></a>

## FFoliageInfo::MoveInstances::__anon902e9e490302

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2392 · function

```
FFoliageInfo::MoveInstances::__anon902e9e490302(const TPair<int32, FFoliageMoveInstance>& Pair)
```

Лямбда AST · строки 2392–2394

```
2391 Захват лямбды — []
2393 Возвращает &Pair.Value
```

<a id="sym-1429191"></a>

## FFoliageInfo::MoveInstances::__anon902e9e490402

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2401 · function

```
FFoliageInfo::MoveInstances::__anon902e9e490402(FFoliageImpl* Impl, AInstancedFoliageActor* LocalIFA, const FFoliageInstance& LocalInstance)
```

Лямбда AST · строки 2401–2405

```
2400 Захват лямбды — [&]
2402 Объявляет — const FFoliageMoveInstance* MoveInstance = StaticCast<const FFoliageMoveInstance*>(NewInstances[AddedIndex]);
2403 Вызывает Impl->AddExistingInstance(LocalInstance, MoveInstance->InstanceImplementation)
2404 Операция — AddedIndex++
```

<a id="sym-1429192"></a>

## FFoliageInfo::RemoveInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2417 · function

```
void FFoliageInfo::RemoveInstances(TArrayView<const int32> InInstancesToRemove,bool RebuildFoliageTree)
```

AST · строки 2417–2420

```
2419 Вызывает RemoveInstancesImpl(InInstancesToRemove, RebuildFoliageTree, [](FFoliageImpl* Impl, int32 Index) { Impl->RemoveInstance(Index); })
```

<a id="sym-1429193"></a>

## FFoliageInfo::RemoveInstances::__anon902e9e490502

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2419 · function

```
FFoliageInfo::RemoveInstances::__anon902e9e490502(FFoliageImpl* Impl, int32 Index)
```

Лямбда AST · строки 2419–2419

```
2419 Захват лямбды — []
2419 Вызывает Impl->RemoveInstance(Index)
```

<a id="sym-1429194"></a>

## FFoliageInfo::RemoveInstancesImpl

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2422 · function

```
void FFoliageInfo::RemoveInstancesImpl(TArrayView<const int32> InInstancesToRemove,bool RebuildFoliageTree,FFoliageInfo::FRemoveImplementationFunc ImplementationFunc)
```

AST · строки 2422–2511

```
2424 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageRemoveInstance)
2426 Если (InInstancesToRemove.Num() <= 0)
2428   Завершает вызов без значения
2431 Вызывает check(IsInitialized())
2432 Вызывает IFA->Modify()
2434 Вызывает Implementation->BeginUpdate()
2436 Объявляет — TSet<int32> InstancesToRemove;
2437 Вызывает InstancesToRemove.Reserve(InInstancesToRemove.Num())
2438 Перебор — for (int32 InstanceToRemove : InInstancesToRemove)
2440   Вызывает InstancesToRemove.Add(InstanceToRemove)
2443 Цикл с условием — while (InstancesToRemove.Num() > 0)
2446   Объявляет — auto It = InstancesToRemove.CreateConstIterator();
2447   Объявляет — int32 InstanceIndex = *It;
2448   Объявляет — int32 InstanceIndexToRemove = InstanceIndex;
2450   Объявляет — FFoliageInstance& Instance = Instances[InstanceIndex];
2453   Вызывает RemoveFromBaseHash(InstanceIndex)
2454   Вызывает InstanceHash->RemoveInstance(Instance.Location, InstanceIndex)
2457   Вызывает ImplementationFunc(Implementation.Get(), InstanceIndex)
2460   Вызывает SelectedIndices.Remove(InstanceIndex)
2463   Вызывает Instances.RemoveAtSwap(InstanceIndex, EAllowShrinking::No)
2466   Если (InstanceIndex != Instances.Num() && Instances.Num() > 0)
2469     Объявляет — FFoliageInstance& SwappedInstance = Instances[InstanceIndex];
2470     Вызывает InstanceHash->RemoveInstance(SwappedInstance.Location, Instances.Num())
2471     Вызывает InstanceHash->InsertInstance(SwappedInstance.Location, InstanceIndex)
2474     Объявляет — auto* InstanceSet = ComponentHash.Find(SwappedInstance.BaseId);
2475     Если (InstanceSet)
2477       Вызывает InstanceSet->Remove(Instances.Num())
2478       Вызывает InstanceSet->Add(InstanceIndex)
2482     Если (SelectedIndices.Contains(Instances.Num()))
2484       Вызывает SelectedIndices.Remove(Instances.Num())
2485       Вызывает SelectedIndices.Add(InstanceIndex)
2489     Если (InstancesToRemove.Contains(Instances.Num()))
2493       Записывает в InstanceIndexToRemove значение Instances.Num()
2498   Вызывает InstancesToRemove.Remove(InstanceIndexToRemove)
2501 Вызывает Instances.Shrink()
2503 Вызывает Implementation->EndUpdate()
2505 Если (RebuildFoliageTree)
2507   Вызывает Refresh(true, true)
2510 Вызывает CheckValid()
```

<a id="sym-1429195"></a>

## FFoliageInfo::PreMoveInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2513 · function

```
void FFoliageInfo::PreMoveInstances(TArrayView<const int32> InInstancesMoved)
```

AST · строки 2513–2526

```
2516 Перебор — for (int32 InstanceIndex : InInstancesMoved)
2518   Вызывает checkf(!MovingInstances.Contains(InstanceIndex), TEXT("PreMoveInstances has already been called for index %d!"), InstanceIndex)
2519   Вызывает MovingInstances.Add(InstanceIndex)
2521   Объявляет — const FFoliageInstance& Instance = Instances[InstanceIndex];
2522   Вызывает InstanceHash->RemoveInstance(Instance.Location, InstanceIndex)
2525 Вызывает Implementation->PreMoveInstances(InInstancesMoved)
```

<a id="sym-1429196"></a>

## FFoliageInfo::PostUpdateInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2528 · function

```
void FFoliageInfo::PostUpdateInstances(TArrayView<const int32> InInstancesUpdated,bool bReAddToHash,bool InUpdateSelection)
```

AST · строки 2528–2562

```
2530 Если (InInstancesUpdated.Num())
2532   Объявляет — TSet<int32> UpdateSelectedIndices;
2533   Вызывает UpdateSelectedIndices.Reserve(InInstancesUpdated.Num())
2534   Перебор — for (int32 InstanceIndex : InInstancesUpdated)
2536     Объявляет — const FFoliageInstance& Instance = Instances[InstanceIndex];
2538     Объявляет — FTransform InstanceToWorld = Instance.GetInstanceWorldTransform();
2540     Вызывает Implementation->SetInstanceWorldTransform(InstanceIndex, InstanceToWorld, true)
2543     Если (bReAddToHash)
2545       Вызывает InstanceHash->InsertInstance(Instance.Location, InstanceIndex)
2549     Если (InUpdateSelection)
2551       Вызывает UpdateSelectedIndices.Add(InstanceIndex)
2555   Если (UpdateSelectedIndices.Num() > 0)
2557     Вызывает Implementation->SelectInstances(true, UpdateSelectedIndices)
2560   Вызывает Implementation->PostUpdateInstances()
```

<a id="sym-1429197"></a>

## FFoliageInfo::PostMoveInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2564 · function

```
void FFoliageInfo::PostMoveInstances(TArrayView<const int32> InInstancesMoved,bool bFinished)
```

AST · строки 2564–2574

```
2566 Вызывает PostUpdateInstances(InInstancesMoved, /*bReAddToHash*/true, /*UpdateSelection*/true)
2567 Вызывает Implementation->PostMoveInstances(InInstancesMoved, bFinished)
2569 Перебор — for (int32 InstanceIndex : InInstancesMoved)
2571   Вызывает checkf(MovingInstances.Contains(InstanceIndex), TEXT("PostMoveInstances has already been called for index %d, or a call to PreMoveInstances is missing!"), InstanceIndex)
2572   Вызывает MovingInstances.Remove(InstanceIndex)
```

<a id="sym-1429198"></a>

## FFoliageInfo::DuplicateInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2576 · function

```
void FFoliageInfo::DuplicateInstances(UFoliageType * InSettings,TArrayView<const int32> InInstancesToDuplicate)
```

AST · строки 2576–2588

```
2578 Вызывает Implementation->BeginUpdate()
2580 Перебор — for (int32 InstanceIndex : InInstancesToDuplicate)
2582   Объявляет — const FFoliageInstance TempInstance = Instances[InstanceIndex];
2583   Вызывает AddInstance(InSettings, TempInstance)
2586 Вызывает Implementation->EndUpdate()
2587 Вызывает Refresh(true, true)
```

<a id="sym-1429199"></a>

## FFoliageInfo::GetPlacedInstanceCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2591 · function

```
int32 FFoliageInfo::GetPlacedInstanceCount() const
```

AST · строки 2591–2604

```
2593 Объявляет — int32 PlacedInstanceCount = 0;
2595 Цикл — for (int32 i = 0; i < Instances.Num(); ++i)
2597   Если (!Instances[i].ProceduralGuid.IsValid())
2599     Операция — ++PlacedInstanceCount
2603 Возвращает PlacedInstanceCount
```

<a id="sym-1429200"></a>

## FFoliageInfo::AddToBaseHash

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2606 · function

```
void FFoliageInfo::AddToBaseHash(int32 InstanceIndex)
```

AST · строки 2606–2610

```
2608 Объявляет — FFoliageInstance& Instance = Instances[InstanceIndex];
2609 Вызывает ComponentHash.FindOrAdd(Instance.BaseId).Add(InstanceIndex)
```

<a id="sym-1429201"></a>

## FFoliageInfo::RemoveFromBaseHash

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2612 · function

```
void FFoliageInfo::RemoveFromBaseHash(int32 InstanceIndex)
```

AST · строки 2612–2627

```
2614 Объявляет — FFoliageInstance& Instance = Instances[InstanceIndex];
2617 Объявляет — auto* InstanceSet = ComponentHash.Find(Instance.BaseId);
2618 Если (InstanceSet)
2620   Вызывает InstanceSet->Remove(InstanceIndex)
2621   Если (InstanceSet->Num() == 0)
2624     Вызывает ComponentHash.Remove(Instance.BaseId)
```

<a id="sym-1429202"></a>

## FFoliageInfo::RecomputeHash

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2629 · function

```
void FFoliageInfo::RecomputeHash()
```

AST · строки 2629–2644

```
2631 Вызывает ComponentHash.Empty()
2632 Вызывает InstanceHash->Empty()
2633 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Instances.Num(); InstanceIdx++)
2636   Если (!ShouldAttachToBaseComponent())
2638     Записывает в Instances[InstanceIdx].BaseId значение FFoliageInstanceBaseCache::InvalidBaseId
2639     Записывает в Instances[InstanceIdx].BaseComponent значение nullptr
2641   Вызывает AddToBaseHash(InstanceIdx)
2642   Вызывает InstanceHash->InsertInstance(Instances[InstanceIdx].Location, InstanceIdx)
```

<a id="sym-1429203"></a>

## FFoliageInfo::ReallocateClusters

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2647 · function

```
void FFoliageInfo::ReallocateClusters(UFoliageType * InSettings)
```

AST · строки 2647–2683

```
2650 Если (Implementation.IsValid() && Implementation->IsInitialized())
2652   Вызывает Implementation->Uninitialize()
2654 Вызывает Implementation.Reset()
2655 Вызывает CreateImplementation(InSettings)
2658 Объявляет — TArray<FFoliageInstance> OldInstances;
2659 Вызывает Exchange(Instances, OldInstances)
2660 Вызывает InstanceHash->Empty()
2661 Вызывает ComponentHash.Empty()
2662 Вызывает SelectedIndices.Empty()
2665 Записывает в FoliageTypeUpdateGuid значение InSettings->UpdateGuid
2668 Объявляет — TArray<const FFoliageInstance*> InstancesToReAdd;
2669 Вызывает InstancesToReAdd.Reserve(OldInstances.Num())
2671 Перебор — for (FFoliageInstance& Instance : OldInstances)
2673   Если ((Instance.Flags & FOLIAGE_InstanceDeleted) == 0)
2675     Вызывает InstancesToReAdd.Add(&Instance)
2680 Вызывает AddInstances(InSettings, InstancesToReAdd)
2682 Вызывает Refresh(true, true)
```

<a id="sym-1429204"></a>

## FFoliageInfo::GetInstancesInsideBounds

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2685 · function

```
void FFoliageInfo::GetInstancesInsideBounds(const FBox & Box,TArray<int32> & OutInstances) const
```

AST · строки 2685–2695

```
2687 Объявляет — auto TempInstances = InstanceHash->GetInstancesOverlappingBox(Box);
2688 Перебор — for (int32 Idx : TempInstances)
2690   Если (Box.IsInsideOrOn(Instances[Idx].Location))
2692     Вызывает OutInstances.Add(Idx)
```

<a id="sym-1429205"></a>

## FFoliageInfo::GetInstancesInsideSphere

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2697 · function

```
void FFoliageInfo::GetInstancesInsideSphere(const FSphere & Sphere,TArray<int32> & OutInstances) const
```

AST · строки 2697–2707

```
2699 Объявляет — auto TempInstances = InstanceHash->GetInstancesOverlappingBox(FBox::BuildAABB(Sphere.Center, FVector(Sphere.W)));
2700 Перебор — for (int32 Idx : TempInstances)
2702   Если (FSphere(Instances[Idx].Location, 0.f).IsInside(Sphere))
2704     Вызывает OutInstances.Add(Idx)
```

<a id="sym-1429206"></a>

## FFoliageInfo::GetInstanceAtLocation

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2709 · function

```
void FFoliageInfo::GetInstanceAtLocation(const FVector & Location,int32 & OutInstance,bool & bOutSucess) const
```

AST · строки 2709–2728

```
2711 Объявляет — auto TempInstances = InstanceHash->GetInstancesOverlappingBox(FBox::BuildAABB(Location, FVector(KINDA_SMALL_NUMBER)));
2713 Объявляет — FVector::FReal ShortestDistance = MAX_dbl;
2714 Записывает в OutInstance значение -1
2716 Перебор — for (int32 Idx : TempInstances)
2718   Объявляет — FVector InstanceLocation = Instances[Idx].Location;
2719   Объявляет — FVector::FReal DistanceSquared = FVector::DistSquared(InstanceLocation, Location);
2720   Если (DistanceSquared < ShortestDistance)
2722     Записывает в ShortestDistance значение DistanceSquared
2723     Записывает в OutInstance значение Idx
2727 Записывает в bOutSucess значение OutInstance != -1
```

<a id="sym-1429207"></a>

## FFoliageInfo::CheckForOverlappingSphere

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2731 · function

```
bool FFoliageInfo::CheckForOverlappingSphere(const FSphere & Sphere) const
```

AST · строки 2731–2735

```
2733 Объявляет — TArrayView<const FFoliageInstance> InstancesView = Instances;
2734 Возвращает InstanceHash->IsAnyInstanceInSphere([InstancesView](int32 Index) -> FVector { return InstancesView[Index].Location; }, Sphere.Center, Sphere.W)
```

<a id="sym-1429208"></a>

## FFoliageInfo::CheckForOverlappingSphere::__anon902e9e490602

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2734 · function

```
FVector FFoliageInfo::CheckForOverlappingSphere::__anon902e9e490602(int32 Index)
```

Лямбда AST · строки 2734–2734

```
2734 Захват лямбды — [InstancesView]
2734 Возвращает InstancesView[Index].Location
```

<a id="sym-1429209"></a>

## FFoliageInfo::CheckForOverlappingInstanceExcluding

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2738 · function

```
bool FFoliageInfo::CheckForOverlappingInstanceExcluding(int32 TestInstanceIdx,float Radius,TSet<int32> & ExcludeInstances) const
```

AST · строки 2738–2751

```
2740 Объявляет — FSphere Sphere(Instances[TestInstanceIdx].Location, Radius);
2742 Объявляет — auto TempInstances = InstanceHash->GetInstancesOverlappingBox(FBox::BuildAABB(Sphere.Center, FVector(Sphere.W)));
2743 Перебор — for (int32 Idx : TempInstances)
2745   Если (Idx != TestInstanceIdx && !ExcludeInstances.Contains(Idx) && FSphere(Instances[Idx].Location, 0.f).IsInside(Sphere))
2747     Возвращает true
2750 Возвращает false
```

<a id="sym-1429210"></a>

## FFoliageInfo::SelectInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2753 · function

```
void FFoliageInfo::SelectInstances(bool bSelect)
```

AST · строки 2753–2776

```
2755 Если (Implementation->IsInitialized())
2757   Вызывает IFA->Modify(false)
2759   Если (bSelect)
2761     Вызывает SelectedIndices.Reserve(Instances.Num())
2763     Цикл — for (int32 i = 0; i < Instances.Num(); ++i)
2765       Вызывает SelectedIndices.Add(i)
2768     Вызывает Implementation->SelectAllInstances(true)
2770   Иначе
2772     Вызывает Implementation->ClearSelection(SelectedIndices)
2773     Вызывает SelectedIndices.Empty()
```

<a id="sym-1429211"></a>

## FFoliageInfo::GetSelectionBoundingBox

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2778 · function

```
FBox FFoliageInfo::GetSelectionBoundingBox() const
```

AST · строки 2778–2786

```
2780 Если (Implementation->IsInitialized())
2782   Возвращает Implementation->GetSelectionBoundingBox(SelectedIndices)
2785 Возвращает FBox(EForceInit::ForceInit)
```

<a id="sym-1429212"></a>

## FFoliageInfo::SelectInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2788 · function

```
void FFoliageInfo::SelectInstances(bool bSelect,TArrayView<const int32> InInstances)
```

AST · строки 2788–2820

```
2790 Если (InInstances.Num())
2792   Объявляет — TSet<int32> ModifiedSelection;
2793   Вызывает ModifiedSelection.Reserve(InInstances.Num())
2794   Вызывает check(Implementation->IsInitialized())
2795   Если (IFA)
2797     Вызывает IFA->Modify(false)
2799   Если (bSelect)
2801     Вызывает SelectedIndices.Reserve(InInstances.Num())
2803     Перебор — for (int32 i : InInstances)
2805       Вызывает SelectedIndices.Add(i)
2806       Вызывает ModifiedSelection.Add(i)
2809   Иначе
2811     Перебор — for (int32 i : InInstances)
2813       Вызывает SelectedIndices.Remove(i)
2814       Вызывает ModifiedSelection.Add(i)
2818   Вызывает Implementation->SelectInstances(bSelect, ModifiedSelection)
```

<a id="sym-1429213"></a>

## FFoliageInfo::Refresh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2822 · function

```
void FFoliageInfo::Refresh(bool Async,bool Force)
```

AST с фрагментами · строки 2822–2826

```
2824 Вызывает check(Implementation.IsValid())
2825 Вызывает Implementation->Refresh(Async, Force)
```

<a id="sym-1429214"></a>

## FFoliageInfo::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2828 · function

```
void FFoliageInfo::OnHiddenEditorViewMaskChanged(uint64 InHiddenEditorViews)
```

Передаёт управление Implementation->OnHiddenEditorViewMaskChanged с аргументами InHiddenEditorViews. Сам вызов записан как отдельная инструкция.

AST · строки 2828–2831

```
2830 Вызывает Implementation->OnHiddenEditorViewMaskChanged(InHiddenEditorViews)
```

<a id="sym-1429215"></a>

## FFoliageInfo::PreEditUndo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2833 · function

```
void FFoliageInfo::PreEditUndo(UFoliageType * FoliageType)
```

Передаёт управление Implementation->PreEditUndo с аргументами FoliageType. Сам вызов записан как отдельная инструкция.

AST · строки 2833–2836

```
2835 Вызывает Implementation->PreEditUndo(FoliageType)
```

<a id="sym-1429216"></a>

## FFoliageInfo::PostEditUndo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2838 · function

```
void FFoliageInfo::PostEditUndo(UFoliageType * FoliageType)
```

AST · строки 2838–2849

```
2840 Вызывает Implementation->PostEditUndo(this, FoliageType)
2844 Вызывает InstanceHash->Empty()
2845 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Instances.Num(); InstanceIdx++)
2847   Вызывает InstanceHash->InsertInstance(Instances[InstanceIdx].Location, InstanceIdx)
```

<a id="sym-1429217"></a>

## FFoliageInfo::EnterEditMode

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2851 · function

```
void FFoliageInfo::EnterEditMode()
```

Передаёт управление Implementation->EnterEditMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2851–2854

```
2853 Вызывает Implementation->EnterEditMode()
```

<a id="sym-1429218"></a>

## FFoliageInfo::ExitEditMode

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2856 · function

```
void FFoliageInfo::ExitEditMode()
```

Передаёт управление Implementation->ExitEditMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2856–2859

```
2858 Вызывает Implementation->ExitEditMode()
```

<a id="sym-1429219"></a>

## FFoliageInfo::RemoveBaseComponentOnInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2861 · function

```
void FFoliageInfo::RemoveBaseComponentOnInstances()
```

AST · строки 2861–2870

```
2863 Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Instances.Num(); InstanceIdx++)
2865   Вызывает RemoveFromBaseHash(InstanceIdx)
2866   Записывает в Instances[InstanceIdx].BaseId значение FFoliageInstanceBaseCache::InvalidBaseId
2867   Записывает в Instances[InstanceIdx].BaseComponent значение nullptr
2868   Вызывает AddToBaseHash(InstanceIdx)
```

<a id="sym-1429220"></a>

## FFoliageInfo::IncludeActor

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2872 · function

```
void FFoliageInfo::IncludeActor(const UFoliageType * FoliageType,AActor * InActor)
```

AST · строки 2872–2900

```
2874 Если (Type == EFoliageImplType::Actor)
2876   Если (FFoliageActor* FoliageActor = StaticCast<FFoliageActor*>(Implementation.Get()))
2878     Объявляет — FFoliageInstance NewInstance;
2879     Записывает в NewInstance.BaseComponent значение nullptr
2880     Записывает в NewInstance.BaseId значение FFoliageInstanceBaseCache::InvalidBaseId
2882     Записывает в NewInstance.DrawScale3D значение (FVector3f)InActor->GetActorScale3D()
2883     Объявляет — FTransform Transform = InActor->GetTransform();
2884     Записывает в NewInstance.Location значение Transform.GetLocation()
2885     Записывает в NewInstance.Rotation значение FRotator(Transform.GetRotation())
2886     Записывает в NewInstance.PreAlignRotation значение NewInstance.Rotation
2888     Объявляет — int32 Index = Instances.Add(NewInstance);
2889     Вызывает InstanceHash->InsertInstance(NewInstance.Location, Index)
2891     Если (FoliageActor->FindIndex(InActor) == INDEX_NONE)
2893       Вызывает FoliageActor->PreAddInstances(FoliageType, 1)
2894       Вызывает FoliageActor->ActorInstances.Add(InActor)
2895       Вызывает InActor->Modify()
2896       Вызывает FFoliageHelper::SetIsOwnedByFoliage(InActor)
```

<a id="sym-1429221"></a>

## FFoliageInfo::ExcludeActors

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2902 · function

```
void FFoliageInfo::ExcludeActors()
```

AST · строки 2902–2923

```
2904 Если (Type == EFoliageImplType::Actor)
2906   Если (FFoliageActor* FoliageActor = StaticCast<FFoliageActor*>(Implementation.Get()))
2908     Вызывает SelectedIndices.Empty()
2909     Вызывает Instances.Empty()
2910     Вызывает InstanceHash->Empty()
2911     Вызывает ComponentHash.Empty()
2912     Перебор — for (AActor* Actor : FoliageActor->ActorInstances)
2914       Если (Actor != nullptr)
2916         Вызывает Actor->Modify()
2917         Вызывает FFoliageHelper::SetIsOwnedByFoliage(Actor, false)
2920     Вызывает FoliageActor->ActorInstances.Empty()
```

<a id="sym-1429222"></a>

## FFoliageInfo::GetInstancesOverlappingBox

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2925 · function

```
TArray<int32> FFoliageInfo::GetInstancesOverlappingBox(const FBox & Box) const
```

Возвращает результат InstanceHash->GetInstancesOverlappingBox с аргументами Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2925–2928

```
2927 Возвращает InstanceHash->GetInstancesOverlappingBox(Box)
```

<a id="sym-1429223"></a>

## FFoliageInfo::GetApproximatedInstanceBounds

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2930 · function

```
FBox FFoliageInfo::GetApproximatedInstanceBounds() const
```

Возвращает результат InstanceHash->GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2930–2933

```
2932 Возвращает InstanceHash->GetBounds()
```

<a id="sym-1429224"></a>

## AInstancedFoliageActor::AInstancedFoliageActor

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2939 · function

```
AInstancedFoliageActor::AInstancedFoliageActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 2939–2944

```
2940 Инициализирует — : Super(ObjectInitializer)
2942 Вызывает SetActorEnableCollision(true)
2943 Записывает в PrimaryActorTick.bCanEverTick значение false
```

<a id="sym-1429225"></a>

## AInstancedFoliageActor::GetInstancedFoliageActorForCurrentLevel

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2946 · function

```
AInstancedFoliageActor * AInstancedFoliageActor::GetInstancedFoliageActorForCurrentLevel(const UWorld * InWorld,bool bCreateIfNone)
```

AST · строки 2946–2949

```
2948 Возвращает GetInstancedFoliageActorForLevel(InWorld->GetCurrentLevel(), bCreateIfNone)
```

<a id="sym-1429226"></a>

## AInstancedFoliageActor::GetInstancedFoliageActorForLevel

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2951 · function

```
AInstancedFoliageActor * AInstancedFoliageActor::GetInstancedFoliageActorForLevel(ULevel * InLevel,bool bCreateIfNone)
```

AST · строки 2951–2970

```
2953 Объявляет — AInstancedFoliageActor* IFA = nullptr;
2954 Если (InLevel)
2957   Вызывает ensure(InLevel->GetWorld()->GetSubsystem<UActorPartitionSubsystem>()->IsLevelPartition())
2958   Записывает в IFA значение InLevel->InstancedFoliageActor.Get()
2960   Если (!IFA && bCreateIfNone)
2962     Объявляет — FActorSpawnParameters SpawnParams;
2963     Записывает в SpawnParams.OverrideLevel значение InLevel
2964     Записывает в IFA значение InLevel->GetWorld()->SpawnActor<AInstancedFoliageActor>(SpawnParams)
2965     Записывает в InLevel->InstancedFoliageActor значение IFA
2969 Возвращает IFA
```

<a id="sym-1429227"></a>

## AInstancedFoliageActor::GetOverlappingSphereCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2973 · function

```
int32 AInstancedFoliageActor::GetOverlappingSphereCount(const UFoliageType * FoliageType,const FSphere & Sphere) const
```

AST · строки 2973–2981

```
2975 Если (const FFoliageInfo* Info = FindInfo(FoliageType))
2977   Возвращает Info->GetOverlappingSphereCount(Sphere)
2980 Возвращает 0
```

<a id="sym-1429228"></a>

## AInstancedFoliageActor::GetOverlappingBoxCount

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2984 · function

```
int32 AInstancedFoliageActor::GetOverlappingBoxCount(const UFoliageType * FoliageType,const FBox & Box) const
```

AST · строки 2984–2992

```
2986 Если (const FFoliageInfo* Info = FindInfo(FoliageType))
2988   Возвращает Info->GetOverlappingBoxCount(Box)
2991 Возвращает 0
```

<a id="sym-1429229"></a>

## AInstancedFoliageActor::GetOverlappingBoxTransforms

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 2995 · function

```
void AInstancedFoliageActor::GetOverlappingBoxTransforms(const UFoliageType * FoliageType,const FBox & Box,TArray<FTransform> & OutTransforms) const
```

AST · строки 2995–3001

```
2997 Если (const FFoliageInfo* Info = FindInfo(FoliageType))
2999   Вызывает Info->GetOverlappingBoxTransforms(Box, OutTransforms)
```

<a id="sym-1429230"></a>

## AInstancedFoliageActor::GetOverlappingMeshCounts

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3003 · function

```
void AInstancedFoliageActor::GetOverlappingMeshCounts(const FSphere & Sphere,TMap<UStaticMesh *,int32> & OutCounts) const
```

AST · строки 3003–3014

```
3005 Перебор — for (auto& Pair : FoliageInfos)
3007   Объявляет — FFoliageInfo const* Info = &*Pair.Value;
3009   Если (Info)
3011     Вызывает Info->GetOverlappingMeshCount(Sphere, OutCounts)
```

<a id="sym-1429231"></a>

## AInstancedFoliageActor::ForEachFoliageInfo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3016 · function

```
bool AInstancedFoliageActor::ForEachFoliageInfo(TFunctionRef<bool (UFoliageType * FoliageType,FFoliageInfo & FoliageInfo)> InOperation)
```

AST · строки 3016–3027

```
3018 Перебор — for (auto& Pair : FoliageInfos)
3020   Если (!InOperation(Pair.Key, Pair.Value.Get()))
3022     Возвращает false
3026 Возвращает true
```

<a id="sym-1429232"></a>

## AInstancedFoliageActor::AddFoliageInfo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3029 · function

```
TUniqueObj<FFoliageInfo> & AInstancedFoliageActor::AddFoliageInfo(UFoliageType * FoliageType)
```

Границы Ctags · строки 3029–3037

```
3031 Объявляет — TUniqueObj<FFoliageInfo>& NewFoliageInfo = FoliageInfos.Add(FoliageType);
3032 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3033   Записывает в NewFoliageInfo->IFA значение this
3034   Записывает в NewFoliageInfo->FoliageTypeUpdateGuid значение FoliageType->UpdateGuid
3036 Возвращает NewFoliageInfo
```

<a id="sym-1429233"></a>

## AInstancedFoliageActor::AddFoliageInfo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3039 · function

```
TUniqueObj<FFoliageInfo> & AInstancedFoliageActor::AddFoliageInfo(UFoliageType * FoliageType,TUniqueObj<FFoliageInfo> && FoliageInfo)
```

Границы Ctags · строки 3039–3047

```
3041 Объявляет — TUniqueObj<FFoliageInfo>& NewFoliageInfo = FoliageInfos.Add(FoliageType, MoveTemp(FoliageInfo));
3042 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3043   Записывает в NewFoliageInfo->IFA значение this
3044   Записывает в NewFoliageInfo->FoliageTypeUpdateGuid значение FoliageType->UpdateGuid
3046 Возвращает NewFoliageInfo
```

<a id="sym-1429234"></a>

## AInstancedFoliageActor::RemoveFoliageInfoAndCopyValue

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3049 · function

```
bool AInstancedFoliageActor::RemoveFoliageInfoAndCopyValue(UFoliageType * FoliageType,TUniqueObj<FFoliageInfo> & OutFoliageInfo)
```

Возвращает результат FoliageInfos.RemoveAndCopyValue с аргументами FoliageType, OutFoliageInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3049–3052

```
3051 Возвращает FoliageInfos.RemoveAndCopyValue(FoliageType, OutFoliageInfo)
```

<a id="sym-1429235"></a>

## AInstancedFoliageActor::GetLocalFoliageTypeForSource

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3054 · function

```
UFoliageType * AInstancedFoliageActor::GetLocalFoliageTypeForSource(const UObject * InSource,FFoliageInfo ** OutMeshInfo)
```

AST · строки 3054–3078

```
3056 Объявляет — UFoliageType* ReturnType = nullptr;
3057 Объявляет — FFoliageInfo* Info = nullptr;
3059 Перебор — for (auto& Pair : FoliageInfos)
3061   Объявляет — UFoliageType* FoliageType = Pair.Key;
3064   Если (FoliageType && FoliageType->GetSource() == InSource && !FoliageType->IsAsset() && FoliageType->GetClass()->IsNative())
3066     Записывает в ReturnType значение FoliageType
3067     Записывает в Info значение &*Pair.Value
3068     Выходит из ближайшего цикла или switch — break;
3072 Если (OutMeshInfo)
3074   Записывает в *OutMeshInfo значение Info
3077 Возвращает ReturnType
```

<a id="sym-1429236"></a>

## AInstancedFoliageActor::GetAllFoliageTypesForSource

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3080 · function

```
void AInstancedFoliageActor::GetAllFoliageTypesForSource(const UObject * InSource,TArray<const UFoliageType * > & OutFoliageTypes)
```

AST · строки 3080–3090

```
3082 Перебор — for (auto& Pair : FoliageInfos)
3084   Объявляет — UFoliageType* FoliageType = Pair.Key;
3085   Если (FoliageType && FoliageType->GetSource() == InSource)
3087     Вызывает OutFoliageTypes.Add(FoliageType)
```

<a id="sym-1429237"></a>

## AInstancedFoliageActor::FindFoliageTypeOfClass

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3093 · function

```
FFoliageInfo * AInstancedFoliageActor::FindFoliageTypeOfClass(TSubclassOf<UFoliageType_InstancedStaticMesh> Class)
```

AST · строки 3093–3108

```
3095 Объявляет — FFoliageInfo* Info = nullptr;
3097 Перебор — for (auto& Pair : FoliageInfos)
3099   Объявляет — UFoliageType* FoliageType = Pair.Key;
3100   Если (FoliageType && FoliageType->GetClass() == Class)
3102     Записывает в Info значение &Pair.Value.Get()
3103     Выходит из ближайшего цикла или switch — break;
3107 Возвращает Info
```

<a id="sym-1429238"></a>

## AInstancedFoliageActor::FindInfo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3110 · function

```
FFoliageInfo * AInstancedFoliageActor::FindInfo(const UFoliageType * InType)
```

AST · строки 3110–3115

```
3112 Объявляет — TUniqueObj<FFoliageInfo>* InfoEntry = FoliageInfos.Find(InType);
3113 Объявляет — FFoliageInfo* Info = InfoEntry ? &InfoEntry->Get() : nullptr;
3114 Возвращает Info
```

<a id="sym-1429239"></a>

## AInstancedFoliageActor::FindInfo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3117 · function

```
const FFoliageInfo * AInstancedFoliageActor::FindInfo(const UFoliageType * InType) const
```

AST · строки 3117–3122

```
3119 Объявляет — const TUniqueObj<FFoliageInfo>* InfoEntry = FoliageInfos.Find(InType);
3120 Объявляет — const FFoliageInfo* Info = InfoEntry ? &InfoEntry->Get() : nullptr;
3121 Возвращает Info
```

<a id="sym-1429240"></a>

## AInstancedFoliageActor::Get

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3126 · function

```
AInstancedFoliageActor * AInstancedFoliageActor::Get(UWorld * InWorld,bool bCreateIfNone,ULevel * InLevelHint,const FVector & InLocationHint)
```

AST · строки 3126–3140

```
3128 Объявляет — UActorPartitionSubsystem* ActorPartitionSubsystem = InWorld->GetSubsystem<UActorPartitionSubsystem>();
3130 Возвращает Cast<AInstancedFoliageActor>( ActorPartitionSubsystem->GetActor( FActorPartitionGetParams( AInstancedFoliageActor::StaticClass(), bCreateIfNone, InLevelHint, InLocationHint ) ) )
```

<a id="sym-1429241"></a>

## AInstancedFoliageActor::GetDefault

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3143 · function

```
AInstancedFoliageActor * AInstancedFoliageActor::GetDefault(UWorld * InWorld)
```

AST · строки 3143–3181

```
3145 Объявляет — AInstancedFoliageActor* IFA = nullptr;
3146 Объявляет — ULevel* CurrentLevel = InWorld ? InWorld->GetCurrentLevel() : nullptr;
3147 Если (CurrentLevel)
3149   Записывает в IFA значение CurrentLevel->InstancedFoliageActor.Get()
3150   Если (!IFA)
3152     Объявляет — const bool bIsLevelPartition = CurrentLevel->GetWorld()->GetSubsystem<UActorPartitionSubsystem>()->IsLevelPartition();
3154     Если (bIsLevelPartition)
3156       Перебор — for (AActor* ExistingActor : CurrentLevel->Actors)
3158         Записывает в IFA значение Cast<AInstancedFoliageActor>(ExistingActor)
3159         Если (IFA)
3161           Записывает в CurrentLevel->InstancedFoliageActor значение IFA
3162           Возвращает IFA
3167     Объявляет — FActorSpawnParameters SpawnParams;
3168     Записывает в SpawnParams.ObjectFlags значение RF_Transactional
3169     Если (!bIsLevelPartition)
3171       Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
3173     Записывает в SpawnParams.OverrideLevel значение CurrentLevel
3174     Записывает в SpawnParams.bCreateActorPackage значение true
3175     Записывает в IFA значение InWorld->SpawnActor<AInstancedFoliageActor>(SpawnParams)
3176     Записывает в CurrentLevel->InstancedFoliageActor значение IFA
3180 Возвращает IFA
```

<a id="sym-1429242"></a>

## AInstancedFoliageActor::MoveInstancesForMovedOwnedActors

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3183 · function

```
void AInstancedFoliageActor::MoveInstancesForMovedOwnedActors(AActor * InActor)
```

AST · строки 3183–3220

```
3187 Если (FLevelUtils::IsApplyingLevelTransform())
3189   Завершает вызов без значения
3192 Перебор — for (auto& Pair : FoliageInfos)
3195   Если (Pair.Value->MovingInstances.Num() > 0)
3197     Переходит к следующей итерации — continue;
3200   Если (Pair.Key->IsA<UFoliageType_Actor>() && Pair.Value->Type == EFoliageImplType::Actor)
3202     Если (FFoliageActor* FoliageActor = StaticCast<FFoliageActor*>(Pair.Value->Implementation.Get()))
3205       Объявляет — const int32 ActorIndex = FoliageActor->FindIndex(InActor);
3206       Если (ActorIndex != INDEX_NONE)
3208         Объявляет — AInstancedFoliageActor* TargetIFA = AInstancedFoliageActor::Get(GetWorld(), true, GetLevel(), InActor->GetActorLocation());
3209         Вызывает FoliageActor->UpdateInstanceFromActor(ActorIndex, *Pair.Value)
3210         Если (TargetIFA != this)
3213           Вызывает Pair.Value->MoveInstances(TargetIFA, { ActorIndex }, true)
3215         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1429243"></a>

## FoliagePartitioningUtils::Update

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3224 · function

```
void FoliagePartitioningUtils::Update(AInstancedFoliageActor * SourceIFA,FFoliageInfo & FoliageInfo,TFunctionRef<TSet<int32> * ()> GetInstanceSet)
```

AST · строки 3224–3262

```
3226 Объявляет — UActorPartitionSubsystem* ActorPartitionSubsystem = SourceIFA->GetWorld()->GetSubsystem<UActorPartitionSubsystem>();
3227 Если (FoliageInfo.Type == EFoliageImplType::Actor && ActorPartitionSubsystem->IsLevelPartition())
3229   Завершает вызов без значения
3232 Объявляет — bool bMovedInstances = true;
3233 Объявляет — AInstancedFoliageActor* TargetIFA = nullptr;
3235 Объявляет — TSet<int32>* InstanceSet = GetInstanceSet();
3236 Цикл с условием — while (InstanceSet && InstanceSet->Num() > 0 && bMovedInstances)
3238   Записывает в TargetIFA значение nullptr
3239   Записывает в bMovedInstances значение false
3240   Объявляет — TSet<int32> InstancesToMove;
3242   Перебор — for (int32 InstanceIdx : *InstanceSet)
3244     Объявляет — FFoliageInstance& Instance = FoliageInfo.Instances[InstanceIdx];
3245     Объявляет — AInstancedFoliageActor* NewIFA = AInstancedFoliageActor::Get(SourceIFA->GetWorld(), true, SourceIFA->GetLevel(), Instance.Location);
3246     Если ((TargetIFA == nullptr || TargetIFA == NewIFA) && NewIFA != SourceIFA)
3248       Записывает в TargetIFA значение NewIFA
3249       Вызывает InstancesToMove.Add(InstanceIdx)
3253   Если (InstancesToMove.Num())
3256     Вызывает FoliageInfo.MoveInstances(TargetIFA, InstancesToMove, true)
3257     Записывает в bMovedInstances значение true
3260   Записывает в InstanceSet значение GetInstanceSet()
```

<a id="sym-1429244"></a>

## AInstancedFoliageActor::MoveSelectedInstancesToActorEditorContext

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3265 · function

```
void AInstancedFoliageActor::MoveSelectedInstancesToActorEditorContext(UWorld * InWorld)
```

AST · строки 3265–3276

```
3267 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
3269   Объявляет — AInstancedFoliageActor* IFA = *It;
3270   Вызывает IFA->ForEachFoliageInfo([IFA](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { FoliagePartitioningUtils::Update(IFA, FoliageInfo, [&]() { return &FoliageInfo.SelectedIndices; }); return true; // continue iteration })
```

<a id="sym-1429245"></a>

## AInstancedFoliageActor::MoveSelectedInstancesToActorEditorContext::__anon902e9e490702

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3271 · function

```
AInstancedFoliageActor::MoveSelectedInstancesToActorEditorContext::__anon902e9e490702(UFoliageType* FoliageType, FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 3271–3274

```
3270 Захват лямбды — [IFA]
3272 Вызывает FoliagePartitioningUtils::Update(IFA, FoliageInfo, [&]() { return &FoliageInfo.SelectedIndices; })
3273 Возвращает true
```

<a id="sym-1429246"></a>

## AInstancedFoliageActor::MoveSelectedInstancesToActorEditorContext::__anon902e9e490702::__anon902e9e490802

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3272 · function

```
AInstancedFoliageActor::MoveSelectedInstancesToActorEditorContext::__anon902e9e490702::__anon902e9e490802()
```

Лямбда AST · строки 3272–3272

```
3272 Захват лямбды — [&]
3272 Возвращает &FoliageInfo.SelectedIndices
```

<a id="sym-1429247"></a>

## AInstancedFoliageActor::UpdateInstancePartitioning

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3278 · function

```
void AInstancedFoliageActor::UpdateInstancePartitioning(UWorld * InWorld)
```

AST · строки 3278–3290

```
3280 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
3282   Объявляет — AInstancedFoliageActor* IFA = *It;
3283   Объявляет — FScopedActorEditorContextFromActor Context(IFA);
3284   Вызывает IFA->ForEachFoliageInfo([IFA](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { FoliagePartitioningUtils::Update(IFA, FoliageInfo, [&]() { return &FoliageInfo.SelectedIndices; }); return true; // continue iteration })
```

<a id="sym-1429248"></a>

## AInstancedFoliageActor::UpdateInstancePartitioning::__anon902e9e490902

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3285 · function

```
AInstancedFoliageActor::UpdateInstancePartitioning::__anon902e9e490902(UFoliageType* FoliageType, FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 3285–3288

```
3284 Захват лямбды — [IFA]
3286 Вызывает FoliagePartitioningUtils::Update(IFA, FoliageInfo, [&]() { return &FoliageInfo.SelectedIndices; })
3287 Возвращает true
```

<a id="sym-1429249"></a>

## AInstancedFoliageActor::UpdateInstancePartitioning::__anon902e9e490902::__anon902e9e490a02

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3286 · function

```
AInstancedFoliageActor::UpdateInstancePartitioning::__anon902e9e490902::__anon902e9e490a02()
```

Лямбда AST · строки 3286–3286

```
3286 Захват лямбды — [&]
3286 Возвращает &FoliageInfo.SelectedIndices
```

<a id="sym-1429250"></a>

## AInstancedFoliageActor::UpdateInstancePartitioningForMovedComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3292 · function

```
void AInstancedFoliageActor::UpdateInstancePartitioningForMovedComponent(UActorComponent * InComponent)
```

AST · строки 3292–3308

```
3294 Объявляет — const auto BaseId = InstanceBaseCache.GetInstanceBaseId(InComponent);
3295 Если (BaseId == FFoliageInstanceBaseCache::InvalidBaseId)
3297   Завершает вызов без значения
3301 Объявляет — FScopedActorEditorContextFromActor Context(this);
3302 Перебор — for (auto& Pair : FoliageInfos)
3304   Объявляет — FFoliageInfo& Info = *Pair.Value;
3305   Вызывает FoliagePartitioningUtils::Update(this, Info, [&]() { return Info.ComponentHash.Find(BaseId); })
```

<a id="sym-1429251"></a>

## AInstancedFoliageActor::UpdateInstancePartitioningForMovedComponent::__anon902e9e490b02

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3305 · function

```
AInstancedFoliageActor::UpdateInstancePartitioningForMovedComponent::__anon902e9e490b02()
```

Лямбда AST · строки 3305–3305

```
3305 Захват лямбды — [&]
3305 Возвращает Info.ComponentHash.Find(BaseId)
```

<a id="sym-1429252"></a>

## AInstancedFoliageActor::MoveInstancesForMovedComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3310 · function

```
bool AInstancedFoliageActor::MoveInstancesForMovedComponent(UActorComponent * InComponent)
```

AST · строки 3310–3386

```
3314 Если (FLevelUtils::IsApplyingLevelTransform())
3316   Возвращает false
3319 Объявляет — const auto BaseId = InstanceBaseCache.GetInstanceBaseId(InComponent);
3320 Если (BaseId == FFoliageInstanceBaseCache::InvalidBaseId)
3322   Возвращает false
3325 Объявляет — const auto CurrentBaseInfo = InstanceBaseCache.GetInstanceBaseInfo(BaseId);
3328 Если (!CurrentBaseInfo.BasePtr.IsValid())
3330   Возвращает false
3333 Объявляет — bool bFirst = true;
3334 Объявляет — const auto NewBaseInfo = InstanceBaseCache.UpdateInstanceBaseInfoTransform(InComponent);
3336 Объявляет — FMatrix DeltaTransform = FTranslationMatrix(-CurrentBaseInfo.CachedLocation) * FInverseRotationMatrix(CurrentBaseInfo.CachedRotation) * FScaleMatrix(NewBaseInfo.CachedDrawScale / CurrentBaseInfo.CachedDrawScale) * FRotationMatrix(NewBaseInfo.CachedRotation) * FTranslationMatrix(NewBaseInfo.CachedLocation);
3343 Перебор — for (auto& Pair : FoliageInfos)
3345   Объявляет — FFoliageInfo& Info = *Pair.Value;
3346   Объявляет — const auto* InstanceSet = Info.ComponentHash.Find(BaseId);
3347   Если (InstanceSet && InstanceSet->Num())
3349     Если (bFirst)
3351       Записывает в bFirst значение false
3352       Вызывает Modify()
3355     Вызывает Info.Implementation->BeginUpdate()
3357     Перебор — for (int32 InstanceIndex : *InstanceSet)
3359       Объявляет — FFoliageInstance& Instance = Info.Instances[InstanceIndex];
3361       Вызывает Info.InstanceHash->RemoveInstance(Instance.Location, InstanceIndex)
3364       Объявляет — FMatrix NewTransform = FRotationMatrix(Instance.Rotation) * FTranslationMatrix(Instance.Location) * DeltaTransform;
3370       Записывает в Instance.Location значение NewTransform.GetOrigin()
3371       Записывает в Instance.Rotation значение NewTransform.Rotator()
3374       Вызывает Info.Implementation->SetInstanceWorldTransform(InstanceIndex, Instance.GetInstanceWorldTransform(), true)
3377       Вызывает Info.InstanceHash->InsertInstance(Instance.Location, InstanceIndex)
3380     Вызывает Info.Implementation->EndUpdate()
3381     Вызывает Info.Refresh(true, false)
3385 Возвращает true
```

<a id="sym-1429253"></a>

## AInstancedFoliageActor::DeleteInstancesForComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3388 · function

```
void AInstancedFoliageActor::DeleteInstancesForComponent(UActorComponent * InComponent)
```

AST · строки 3388–3406

```
3390 Объявляет — const auto BaseId = InstanceBaseCache.GetInstanceBaseId(InComponent);
3392 Если (BaseId == FFoliageInstanceBaseCache::InvalidBaseId)
3394   Завершает вызов без значения
3397 Перебор — for (auto& Pair : FoliageInfos)
3399   Объявляет — FFoliageInfo& Info = *Pair.Value;
3400   Объявляет — const auto* InstanceSet = Info.ComponentHash.Find(BaseId);
3401   Если (InstanceSet)
3403     Вызывает Info.RemoveInstances(InstanceSet->Array(), true)
```

<a id="sym-1429254"></a>

## AInstancedFoliageActor::DeleteInstancesForComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3408 · function

```
void AInstancedFoliageActor::DeleteInstancesForComponent(UActorComponent * InComponent,const UFoliageType * FoliageType)
```

AST · строки 3408–3426

```
3410 Объявляет — const auto BaseId = InstanceBaseCache.GetInstanceBaseId(InComponent);
3412 Если (BaseId == FFoliageInstanceBaseCache::InvalidBaseId)
3414   Завершает вызов без значения
3417 Объявляет — FFoliageInfo* Info = FindInfo(FoliageType);
3418 Если (Info)
3420   Объявляет — const auto* InstanceSet = Info->ComponentHash.Find(BaseId);
3421   Если (InstanceSet)
3423     Вызывает Info->RemoveInstances(InstanceSet->Array(), true)
```

<a id="sym-1429255"></a>

## AInstancedFoliageActor::DeleteInstancesForComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3428 · function

```
void AInstancedFoliageActor::DeleteInstancesForComponent(UWorld * InWorld,UActorComponent * InComponent)
```

AST · строки 3428–3436

```
3430 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
3432   Объявляет — AInstancedFoliageActor* IFA = (*It);
3433   Вызывает IFA->Modify()
3434   Вызывает IFA->DeleteInstancesForComponent(InComponent)
```

<a id="sym-1429256"></a>

## AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponentInternal

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3438 · function

```
bool AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponentInternal(const FGuid & InProceduralGuid,bool bInRebuildTree,bool bInDeleteAll)
```

AST · строки 3438–3465

```
3440 Объявляет — bool bRemovedInstances = false;
3441 Вызывает BeginUpdate()
3442 Перебор — for (auto& Pair : FoliageInfos)
3444   Объявляет — FFoliageInfo& Info = *Pair.Value;
3445   Объявляет — TArray<int32> InstancesToRemove;
3446   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Info.Instances.Num(); InstanceIdx++)
3448     Если ((Info.Instances[InstanceIdx].ProceduralGuid == InProceduralGuid) || (bInDeleteAll && Info.Instances[InstanceIdx].ProceduralGuid.IsValid()))
3450       Вызывает InstancesToRemove.Add(InstanceIdx)
3454   Если (InstancesToRemove.Num())
3456     Вызывает Info.RemoveInstances(InstancesToRemove, bInRebuildTree)
3457     Записывает в bRemovedInstances значение true
3460 Вызывает EndUpdate()
3462 Вызывает FFoliageInstanceBaseCache::CompactInstanceBaseCache(this)
3464 Возвращает bRemovedInstances
```

<a id="sym-1429257"></a>

## AInstancedFoliageActor::DeleteInstancesForAllProceduralFoliageComponents

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3467 · function

```
bool AInstancedFoliageActor::DeleteInstancesForAllProceduralFoliageComponents(bool bInRebuildTree)
```

AST · строки 3467–3470

```
3469 Возвращает DeleteInstancesForProceduralFoliageComponentInternal(FGuid(), bInRebuildTree, true)
```

<a id="sym-1429258"></a>

## AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3472 · function

```
bool AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponent(const UProceduralFoliageComponent * InProceduralFoliageComponent,bool bInRebuildTree)
```

AST · строки 3472–3475

```
3474 Возвращает DeleteInstancesForProceduralFoliageComponent(InProceduralFoliageComponent->GetProceduralGuid(), bInRebuildTree)
```

<a id="sym-1429259"></a>

## AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3477 · function

```
bool AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponent(const FGuid & InProceduralGuid,bool bInRebuildTree)
```

Возвращает результат DeleteInstancesForProceduralFoliageComponentInternal с аргументами InProceduralGuid, bInRebuildTree, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3477–3480

```
3479 Возвращает DeleteInstancesForProceduralFoliageComponentInternal(InProceduralGuid, bInRebuildTree, false)
```

<a id="sym-1429260"></a>

## AInstancedFoliageActor::ContainsInstancesFromProceduralFoliageComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3482 · function

```
bool AInstancedFoliageActor::ContainsInstancesFromProceduralFoliageComponent(const UProceduralFoliageComponent * InProceduralFoliageComponent)
```

AST · строки 3482–3485

```
3484 Возвращает ContainsInstancesFromProceduralFoliageComponent(InProceduralFoliageComponent->GetProceduralGuid())
```

<a id="sym-1429261"></a>

## AInstancedFoliageActor::ContainsInstancesFromProceduralFoliageComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3487 · function

```
bool AInstancedFoliageActor::ContainsInstancesFromProceduralFoliageComponent(const FGuid & InProceduralGuid)
```

AST · строки 3487–3504

```
3489 Перебор — for (auto& Pair : FoliageInfos)
3491   Объявляет — FFoliageInfo& Info = *Pair.Value;
3492   Объявляет — TArray<int32> InstancesToRemove;
3493   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Info.Instances.Num(); InstanceIdx++)
3495     Если (Info.Instances[InstanceIdx].ProceduralGuid == InProceduralGuid)
3498       Возвращает true
3503 Возвращает false
```

<a id="sym-1429262"></a>

## AInstancedFoliageActor::MoveInstancesForComponentToCurrentLevel

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3506 · function

```
void AInstancedFoliageActor::MoveInstancesForComponentToCurrentLevel(UActorComponent * InComponent)
```

AST · строки 3506–3510

```
3508 Объявляет — UWorld* InWorld = InComponent->GetWorld();
3509 Вызывает MoveInstancesForComponentToLevel(InComponent, InWorld->GetCurrentLevel())
```

<a id="sym-1429263"></a>

## AInstancedFoliageActor::MoveInstancesForComponentToLevel

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3512 · function

```
void AInstancedFoliageActor::MoveInstancesForComponentToLevel(UActorComponent * InComponent,ULevel * TargetLevel)
```

AST · строки 3512–3559

```
3514 Если (!HasFoliageAttached(InComponent))
3517   Завершает вызов без значения
3521 Объявляет — AInstancedFoliageActor* NewIFA = AInstancedFoliageActor::GetInstancedFoliageActorForLevel(TargetLevel, true);
3522 Вызывает NewIFA->Modify()
3524 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InComponent->GetWorld()); It; ++It)
3526   Объявляет — AInstancedFoliageActor* IFA = (*It);
3528   Объявляет — const auto SourceBaseId = IFA->InstanceBaseCache.GetInstanceBaseId(InComponent);
3529   Если (SourceBaseId != FFoliageInstanceBaseCache::InvalidBaseId && IFA != NewIFA)
3531     Вызывает IFA->Modify()
3533     Перебор — for (auto& Pair : IFA->FoliageInfos)
3535       Объявляет — FFoliageInfo& Info = *Pair.Value;
3536       Объявляет — UFoliageType* FoliageType = Pair.Key;
3538       Объявляет — const auto* InstanceSet = Info.ComponentHash.Find(SourceBaseId);
3539       Если (InstanceSet)
3542         Объявляет — FFoliageInfo* TargetMeshInfo = nullptr;
3543         Объявляет — UFoliageType* TargetFoliageType = NewIFA->AddFoliageType(FoliageType, &TargetMeshInfo);
3546         Перебор — for (int32 InstanceIndex : *InstanceSet)
3548           Вызывает TargetMeshInfo->AddInstance(TargetFoliageType, Info.Instances[InstanceIndex], InComponent)
3551         Вызывает TargetMeshInfo->Refresh(true, true)
3554         Вызывает Info.RemoveInstances(InstanceSet->Array(), true)
```

<a id="sym-1429264"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3561 · function

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UPrimitiveComponent * InOldComponent,const FBox & InBoxWithInstancesToMove,UPrimitiveComponent * InNewComponent)
```

AST · строки 3561–3567

```
3563 Вызывает MoveInstancesToNewComponent(InOldComponent, InNewComponent, [InBoxWithInstancesToMove](const FFoliageInfo& FoliageInfo) { return FoliageInfo.GetInstancesOverlappingBox(InBoxWithInstancesToMove); })
```

<a id="sym-1429265"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent::__anon902e9e490c02

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3564 · function

```
AInstancedFoliageActor::MoveInstancesToNewComponent::__anon902e9e490c02(const FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 3564–3566

```
3563 Захват лямбды — [InBoxWithInstancesToMove]
3565 Возвращает FoliageInfo.GetInstancesOverlappingBox(InBoxWithInstancesToMove)
```

<a id="sym-1429266"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3569 · function

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UPrimitiveComponent * InOldComponent,UPrimitiveComponent * InNewComponent)
```

AST · строки 3569–3581

```
3571 Вызывает MoveInstancesToNewComponent(InOldComponent, InNewComponent, [](const FFoliageInfo& FoliageInfo) { TArray<int32> InstanceIndices; InstanceIndices.SetNum(FoliageInfo.Instances.Num()); for (int32 InstanceIndex = 0; InstanceIndex < FoliageInfo.Instances.Num(); ++InstanceIndex) { InstanceIndices[InstanceIndex] = InstanceIndex; } return MoveTemp(InstanceIndices); })
```

<a id="sym-1429267"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent::__anon902e9e490d02

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3572 · function

```
AInstancedFoliageActor::MoveInstancesToNewComponent::__anon902e9e490d02(const FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 3572–3580

```
3571 Захват лямбды — []
3573 Объявляет — TArray<int32> InstanceIndices;
3574 Вызывает InstanceIndices.SetNum(FoliageInfo.Instances.Num())
3575 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < FoliageInfo.Instances.Num(); ++InstanceIndex)
3577   Записывает в InstanceIndices[InstanceIndex] значение InstanceIndex
3579 Возвращает MoveTemp(InstanceIndices)
```

<a id="sym-1429268"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3583 · function

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UPrimitiveComponent * InOldComponent,UPrimitiveComponent * InNewComponent,TFunctionRef<TArray<int32> (const FFoliageInfo &)> GetInstancesToMoveFunc)
```

AST · строки 3583–3688

```
3585 Объявляет — const auto OldBaseId = InstanceBaseCache.GetInstanceBaseId(InOldComponent);
3586 Если (OldBaseId == FFoliageInstanceBaseCache::InvalidBaseId)
3589   Завершает вызов без значения
3592 Объявляет — ULevel* IFALevel = InNewComponent->GetOwner()->GetLevel();
3593 Объявляет — UWorld* IFAWorld = IFALevel->GetWorld();
3595 Объявляет — TArray<int32> InstancesToDelete;
3596 Объявляет — TSet<int32> InstancesToUpdateBase;
3597 Объявляет — TMap<AInstancedFoliageActor*, TArray<FFoliageInstance*>> PerIFAInstancesToMove;
3600 Объявляет — bool bModified = false;
3601 Объявляет — FScopedActorEditorContextFromActor Context(this);
3603 Перебор — for (auto& Pair : FoliageInfos)
3605   Объявляет — FFoliageInfo& Info = *Pair.Value;
3607   Объявляет — TSet<int32>* OldInstanceSet = Info.ComponentHash.Find(OldBaseId);
3608   Если (OldInstanceSet && OldInstanceSet->Num())
3610     Объявляет — FFoliageInstanceBaseId NewBaseId = FFoliageInstanceBaseCache::InvalidBaseId;
3611     Объявляет — TArray<int32> PotentialInstances = GetInstancesToMoveFunc(Info);
3614     Вызывает PerIFAInstancesToMove.Reset()
3615     Вызывает InstancesToUpdateBase.Reset()
3616     Вызывает InstancesToDelete.Reset(PotentialInstances.Num())
3619     Перебор — for (int32 InstanceIndex : PotentialInstances)
3621       Если (Info.Instances.IsValidIndex(InstanceIndex) && OldInstanceSet->Contains(InstanceIndex))
3623         Объявляет — FFoliageInstance& InstanceToMove = Info.Instances[InstanceIndex];
3624         Объявляет — const bool bCreate = true;
3625         Если (AInstancedFoliageActor* TargetIFA = AInstancedFoliageActor::Get(IFAWorld, bCreate, IFALevel, InstanceToMove.Location))
3628           Если (!bModified)
3630             Вызывает Modify()
3631             Записывает в bModified значение true
3635           Если (this == TargetIFA)
3637             Если (NewBaseId == FFoliageInstanceBaseCache::InvalidBaseId)
3639               Записывает в NewBaseId значение InstanceBaseCache.AddInstanceBaseId(InNewComponent)
3641             Записывает в InstanceToMove.BaseComponent значение InNewComponent
3642             Записывает в InstanceToMove.BaseId значение NewBaseId
3643             Вызывает InstancesToUpdateBase.Add(InstanceIndex)
3644             Вызывает OldInstanceSet->Remove(InstanceIndex)
3646           Иначе
3648             Объявляет — TArray<FFoliageInstance*>& InstancesToMove = PerIFAInstancesToMove.FindOrAdd(TargetIFA);
3649             Вызывает InstancesToMove.Add(&InstanceToMove)
3650             Вызывает InstancesToDelete.Add(InstanceIndex)
3657     Перебор — for (auto& IFAPair : PerIFAInstancesToMove)
3659       Объявляет — AInstancedFoliageActor* TargetIFA = IFAPair.Key;
3660       Вызывает TargetIFA->Modify()
3661       Объявляет — FFoliageInfo* TargetMeshInfo = nullptr;
3662       Объявляет — UFoliageType* TargetFoliageType = TargetIFA->AddFoliageType(Pair.Key, &TargetMeshInfo);
3663       Перебор — for (FFoliageInstance* InstanceToMove : IFAPair.Value)
3665         Вызывает TargetMeshInfo->AddInstance(TargetFoliageType, *InstanceToMove, InNewComponent)
3667       Вызывает TargetMeshInfo->Refresh(true, true)
3671     Если (!OldInstanceSet->Num())
3673       Вызывает Info.ComponentHash.Remove(OldBaseId)
3676     Если (InstancesToUpdateBase.Num())
3678       Вызывает check(NewBaseId != FFoliageInstanceBaseCache::InvalidBaseId)
3679       Вызывает Info.ComponentHash.Add(NewBaseId, InstancesToUpdateBase)
3682     Если (InstancesToDelete.Num())
3684       Вызывает Info.RemoveInstances(InstancesToDelete, true)
```

<a id="sym-1429269"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3690 · function

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UWorld * InWorld,UPrimitiveComponent * InOldComponent,UPrimitiveComponent * InNewComponent)
```

AST · строки 3690–3697

```
3692 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
3694   Объявляет — AInstancedFoliageActor* IFA = (*It);
3695   Вызывает IFA->MoveInstancesToNewComponent(InOldComponent, InNewComponent)
```

<a id="sym-1429270"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3699 · function

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UWorld * InWorld,UPrimitiveComponent * InOldComponent,const FBox & InBoxWithInstancesToMove,UPrimitiveComponent * InNewComponent)
```

AST · строки 3699–3706

```
3701 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
3703   Объявляет — AInstancedFoliageActor* IFA = (*It);
3704   Вызывает IFA->MoveInstancesToNewComponent(InOldComponent, InBoxWithInstancesToMove, InNewComponent)
```

<a id="sym-1429271"></a>

## AInstancedFoliageActor::MoveInstancesToLevel

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3708 · function

```
void AInstancedFoliageActor::MoveInstancesToLevel(ULevel * InTargetLevel,TSet<int32> & InInstanceList,FFoliageInfo * InCurrentMeshInfo,UFoliageType * InFoliageType,bool bSelect)
```

AST · строки 3708–3717

```
3710 Если (InTargetLevel == GetLevel())
3712   Завершает вызов без значения
3715 Объявляет — AInstancedFoliageActor* TargetIFA = GetInstancedFoliageActorForLevel(InTargetLevel, /*bCreateIfNone*/ true);
3716 Вызывает InCurrentMeshInfo->MoveInstances(TargetIFA, InInstanceList, bSelect)
```

<a id="sym-1429272"></a>

## AInstancedFoliageActor::MoveSelectedInstancesToLevel

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3719 · function

```
void AInstancedFoliageActor::MoveSelectedInstancesToLevel(ULevel * InTargetLevel)
```

AST · строки 3719–3733

```
3721 Если (InTargetLevel == GetLevel() || !HasSelectedInstances())
3723   Завершает вызов без значения
3726 Перебор — for (auto& Pair : FoliageInfos)
3728   Объявляет — FFoliageInfo& Info = *Pair.Value;
3729   Объявляет — UFoliageType* FoliageType = Pair.Key;
3731   Вызывает MoveInstancesToLevel(InTargetLevel, Info.SelectedIndices, &Info, FoliageType)
```

<a id="sym-1429273"></a>

## AInstancedFoliageActor::MoveAllInstancesToLevel

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3735 · function

```
void AInstancedFoliageActor::MoveAllInstancesToLevel(ULevel * InTargetLevel)
```

AST · строки 3735–3756

```
3737 Если (InTargetLevel == GetLevel())
3739   Завершает вызов без значения
3742 Перебор — for (auto& Pair : FoliageInfos)
3744   Объявляет — FFoliageInfo& Info = *Pair.Value;
3745   Объявляет — UFoliageType* FoliageType = Pair.Key;
3747   Объявляет — TSet<int32> instancesList;
3749   Цикл — for (int32 i = 0; i < Info.Instances.Num(); ++i)
3751     Вызывает instancesList.Add(i)
3754   Вызывает MoveInstancesToLevel(InTargetLevel, instancesList, &Info, FoliageType)
```

<a id="sym-1429274"></a>

## AInstancedFoliageActor::GetInstancesForComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3758 · function

```
TMap<UFoliageType *,TArray<const FFoliageInstancePlacementInfo * >> AInstancedFoliageActor::GetInstancesForComponent(UActorComponent * InComponent)
```

AST · строки 3758–3784

```
3760 Объявляет — TMap<UFoliageType*, TArray<const FFoliageInstancePlacementInfo*>> Result;
3761 Объявляет — const auto BaseId = InstanceBaseCache.GetInstanceBaseId(InComponent);
3763 Если (BaseId != FFoliageInstanceBaseCache::InvalidBaseId)
3765   Перебор — for (auto& Pair : FoliageInfos)
3767     Объявляет — const FFoliageInfo& Info = *Pair.Value;
3768     Объявляет — const auto* InstanceSet = Info.ComponentHash.Find(BaseId);
3769     Если (InstanceSet)
3771       Объявляет — TArray<const FFoliageInstancePlacementInfo*>& Array = Result.Add(Pair.Key, TArray<const FFoliageInstancePlacementInfo*>());
3772       Вызывает Array.Empty(InstanceSet->Num())
3774       Перебор — for (int32 InstanceIndex : *InstanceSet)
3776         Объявляет — const FFoliageInstancePlacementInfo* Instance = &Info.Instances[InstanceIndex];
3777         Вызывает Array.Add(Instance)
3783 Возвращает Result
```

<a id="sym-1429275"></a>

## AInstancedFoliageActor::FindOrAddMesh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3786 · function

```
FFoliageInfo * AInstancedFoliageActor::FindOrAddMesh(UFoliageType * InType)
```

AST · строки 3786–3791

```
3788 Объявляет — TUniqueObj<FFoliageInfo>* MeshInfoEntry = FoliageInfos.Find(InType);
3789 Объявляет — FFoliageInfo* Info = MeshInfoEntry ? &MeshInfoEntry->Get() : AddMesh(InType);
3790 Возвращает Info
```

<a id="sym-1429276"></a>

## AInstancedFoliageActor::AddFoliageType

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3793 · function

```
UFoliageType * AInstancedFoliageActor::AddFoliageType(const UFoliageType * InType,FFoliageInfo ** OutInfo)
```

AST · строки 3793–3852

```
3795 Объявляет — FFoliageInfo* Info = nullptr;
3796 Объявляет — UFoliageType* FoliageType = const_cast<UFoliageType*>(InType);
3798 Если (FoliageType->GetOuter() == this || FoliageType->IsAsset())
3800   Объявляет — auto ExistingMeshInfo = FoliageInfos.Find(FoliageType);
3801   Если (!ExistingMeshInfo)
3803     Вызывает Modify()
3804     Записывает в Info значение &AddFoliageInfo(FoliageType).Get()
3806   Иначе
3808     Записывает в Info значение &ExistingMeshInfo->Get()
3811 Иначе
3811   Если (FoliageType->GetClass()->ClassGeneratedBy)
3814     Объявляет — FFoliageInfo* ExistingMeshInfo = FindFoliageTypeOfClass(FoliageType->GetClass());
3815     Если (!ExistingMeshInfo)
3817       Вызывает Modify()
3818       Записывает в FoliageType значение DuplicateObject<UFoliageType>(InType, this)
3819       Записывает в Info значение &AddFoliageInfo(FoliageType).Get()
3821     Иначе
3823       Записывает в Info значение ExistingMeshInfo
3826   Иначе
3830     Записывает в FoliageType значение GetLocalFoliageTypeForSource(FoliageType->GetSource(), &Info)
3831     Если (FoliageType == nullptr)
3833       Вызывает Modify()
3834       Записывает в FoliageType значение DuplicateObject<UFoliageType>(InType, this)
3835       Записывает в Info значение &AddFoliageInfo(FoliageType).Get()
3839 Если (Info &&!Info->Implementation.IsValid())
3841   Вызывает Info->CreateImplementation(FoliageType)
3842   Вызывает check(Info->Implementation.IsValid())
3845 Если (OutInfo)
3847   Записывает в *OutInfo значение Info
3851 Возвращает FoliageType
```

<a id="sym-1429277"></a>

## AInstancedFoliageActor::AddMesh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3854 · function

```
FFoliageInfo * AInstancedFoliageActor::AddMesh(UStaticMesh * InMesh,UFoliageType ** OutSettings,const UFoliageType_InstancedStaticMesh * DefaultSettings)
```

AST с фрагментами · строки 3854–3890

```
3861 Вызывает check(!GetWorld()->IsPartitionedWorld())
3863 Вызывает check(GetLocalFoliageTypeForSource(InMesh) == nullptr)
3865 Вызывает MarkPackageDirty()
3867 Объявляет — UFoliageType_InstancedStaticMesh* Settings = nullptr;
3868 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3869   Если (DefaultSettings)
3872     Объявляет — FObjectDuplicationParameters DuplicationParameters(const_cast<UFoliageType_InstancedStaticMesh*>(DefaultSettings), this);
3873     Записывает в DuplicationParameters.ApplyFlags значение RF_Transactional
3874     Записывает в Settings значение CastChecked<UFoliageType_InstancedStaticMesh>(StaticDuplicateObjectEx(DuplicationParameters))
3876   Фрагмент с неоднозначным синтаксисом — else
3879 Записывает в Settings значение NewObject<UFoliageType_InstancedStaticMesh>(this, NAME_None, RF_Transactional)
3881 Вызывает Settings->SetStaticMesh(InMesh)
3882 Объявляет — FFoliageInfo* Info = AddMesh(Settings);
3884 Если (OutSettings)
3886   Записывает в *OutSettings значение Settings
3889 Возвращает Info
```

<a id="sym-1429278"></a>

## AInstancedFoliageActor::AddMesh

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3892 · function

```
FFoliageInfo * AInstancedFoliageActor::AddMesh(UFoliageType * InType)
```

AST · строки 3892–3909

```
3894 Вызывает check(!GetWorld()->IsPartitionedWorld() || InType->IsAsset())
3896 Вызывает check(FoliageInfos.Find(InType) == nullptr)
3898 Вызывает Modify()
3900 Объявляет — FFoliageInfo* Info = &*AddFoliageInfo(InType);
3901 Если (!Info->Implementation.IsValid())
3903   Вызывает Info->CreateImplementation(InType)
3905 Записывает в Info->FoliageTypeUpdateGuid значение InType->UpdateGuid
3906 Записывает в InType->IsSelected значение true
3908 Возвращает Info
```

<a id="sym-1429279"></a>

## AInstancedFoliageActor::RemoveFoliageType

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3911 · function

```
void AInstancedFoliageActor::RemoveFoliageType(UFoliageType ** InFoliageTypes,int32 Num)
```

AST · строки 3911–3933

```
3913 Вызывает Modify()
3914 Вызывает UnregisterAllComponents()
3917 Цикл — for (int32 FoliageTypeIdx = 0; FoliageTypeIdx < Num; ++FoliageTypeIdx)
3919   Объявляет — const UFoliageType* FoliageType = InFoliageTypes[FoliageTypeIdx];
3920   Объявляет — FFoliageInfo* Info = FindInfo(FoliageType);
3921   Если (Info)
3923     Если (Info->IsInitialized())
3925       Вызывает Info->Uninitialize()
3928     Вызывает FoliageInfos.Remove(FoliageType)
3932 Вызывает RegisterAllComponents()
```

<a id="sym-1429280"></a>

## AInstancedFoliageActor::ClearSelection

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3935 · function

```
void AInstancedFoliageActor::ClearSelection()
```

AST · строки 3935–3946

```
3937 Цикл — for (TActorIterator<AInstancedFoliageActor> It(GetWorld()); It; ++It)
3939   Объявляет — AInstancedFoliageActor* IFA = *It;
3940   Перебор — for (auto& Pair : IFA->FoliageInfos)
3942     Объявляет — FFoliageInfo& Info = *Pair.Value;
3943     Вызывает Info.ClearSelection()
```

<a id="sym-1429281"></a>

## AInstancedFoliageActor::SelectInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3948 · function

```
void AInstancedFoliageActor::SelectInstance(UInstancedStaticMeshComponent * InComponent,int32 InComponentInstanceIndex,bool bToggle)
```

AST · строки 3948–3996

```
3950 Вызывает Modify(false)
3953 Если (!bToggle)
3955   Вызывает ClearSelection()
3958 Если (InComponent)
3960   Объявляет — UFoliageType* Type = nullptr;
3961   Объявляет — FFoliageInfo* Info = nullptr;
3962   Объявляет — int32 InstanceIndex = INDEX_NONE;
3964   Перебор — for (auto& Pair : FoliageInfos)
3966     Записывает в InstanceIndex значение Pair.Value->Implementation->GetInstanceIndexFrom(InComponent, InComponentInstanceIndex)
3967     Если (InstanceIndex != INDEX_NONE)
3969       Записывает в Type значение Pair.Key
3970       Записывает в Info значение &Pair.Value.Get()
3971       Выходит из ближайшего цикла или switch — break;
3975   Если (Info)
3977     Объявляет — bool bIsSelected = Info->SelectedIndices.Contains(InstanceIndex);
3980     Вызывает Info->Implementation->SelectInstance(false, InstanceIndex)
3982     Если (bIsSelected)
3984       Вызывает Info->SelectedIndices.Remove(InstanceIndex)
3987     Если (!bToggle || !bIsSelected)
3990       Вызывает Info->Implementation->SelectInstance(true, InstanceIndex)
3992       Вызывает Info->SelectedIndices.Add(InstanceIndex)
```

<a id="sym-1429282"></a>

## AInstancedFoliageActor::SelectInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 3998 · function

```
bool AInstancedFoliageActor::SelectInstance(AActor * InActor,bool bToggle)
```

AST · строки 3998–4053

```
4000 Если (InActor)
4002   Объявляет — UFoliageType* Type = nullptr;
4003   Объявляет — FFoliageInfo* Info = nullptr;
4004   Объявляет — FFoliageActor* FoliageActor = nullptr;
4005   Объявляет — int32 index = INDEX_NONE;
4007   Перебор — for (auto& Pair : FoliageInfos)
4009     Если (Pair.Value->Type == EFoliageImplType::Actor)
4011       Объявляет — FFoliageActor* CurrentFoliageActor = StaticCast<FFoliageActor*>(Pair.Value->Implementation.Get());
4012       Записывает в index значение CurrentFoliageActor->FindIndex(InActor)
4013       Если (index != INDEX_NONE)
4015         Записывает в Info значение &Pair.Value.Get()
4016         Записывает в FoliageActor значение CurrentFoliageActor
4017         Выходит из ближайшего цикла или switch — break;
4022   Если (!Info)
4024     Возвращает false
4027   Вызывает Modify(false)
4030   Если (!bToggle)
4032     Вызывает ClearSelection()
4035   Объявляет — bool bIsSelected = Info->SelectedIndices.Contains(index);
4037   Вызывает FoliageActor->SelectInstance(false, index)
4039   Если (bIsSelected)
4041     Вызывает Info->SelectedIndices.Remove(index)
4044   Если (!bToggle || !bIsSelected)
4047     Вызывает FoliageActor->SelectInstance(true, index)
4049     Вызывает Info->SelectedIndices.Add(index)
4052 Возвращает true
```

<a id="sym-1429283"></a>

## AInstancedFoliageActor::GetSelectionBoundingBox

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4055 · function

```
FBox AInstancedFoliageActor::GetSelectionBoundingBox() const
```

AST · строки 4055–4066

```
4057 Объявляет — FBox SelectionBoundingBox(EForceInit::ForceInit);
4059 Перебор — for (auto& Pair : FoliageInfos)
4061   Объявляет — const FFoliageInfo* Info = &Pair.Value.Get();
4062   Обновляет SelectionBoundingBox операцией += с Info->GetSelectionBoundingBox()
4065 Возвращает SelectionBoundingBox
```

<a id="sym-1429284"></a>

## AInstancedFoliageActor::HasSelectedInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4068 · function

```
bool AInstancedFoliageActor::HasSelectedInstances() const
```

AST · строки 4068–4079

```
4070 Перебор — for (const auto& Pair : FoliageInfos)
4072   Если (Pair.Value->SelectedIndices.Num() > 0)
4074     Возвращает true
4078 Возвращает false
```

<a id="sym-1429285"></a>

## AInstancedFoliageActor::FindFoliageType

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4081 · function

```
const UFoliageType * AInstancedFoliageActor::FindFoliageType(const FFoliageInfo * InFoliageInfo) const
```

AST · строки 4081–4092

```
4083 Перебор — for (auto& Pair : FoliageInfos)
4085   Если (&Pair.Value.Get() == InFoliageInfo)
4087     Возвращает Pair.Key
4091 Возвращает nullptr
```

<a id="sym-1429286"></a>

## AInstancedFoliageActor::GetAllInstancesFoliageType

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4094 · function

```
TMap<UFoliageType *,FFoliageInfo * > AInstancedFoliageActor::GetAllInstancesFoliageType()
```

AST · строки 4094–4104

```
4096 Объявляет — TMap<UFoliageType*, FFoliageInfo*> InstanceFoliageTypes;
4098 Перебор — for (auto& Pair : FoliageInfos)
4100   Вызывает InstanceFoliageTypes.Add(Pair.Key, &Pair.Value.Get())
4103 Возвращает InstanceFoliageTypes
```

<a id="sym-1429287"></a>

## AInstancedFoliageActor::GetSelectedInstancesFoliageType

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4106 · function

```
TMap<UFoliageType *,FFoliageInfo * > AInstancedFoliageActor::GetSelectedInstancesFoliageType()
```

AST · строки 4106–4119

```
4108 Объявляет — TMap<UFoliageType*, FFoliageInfo*> SelectedInstanceFoliageTypes;
4110 Перебор — for (auto& Pair : FoliageInfos)
4112   Если (Pair.Value->SelectedIndices.Num() > 0)
4114     Вызывает SelectedInstanceFoliageTypes.Add(Pair.Key, &Pair.Value.Get())
4118 Возвращает SelectedInstanceFoliageTypes
```

<a id="sym-1429288"></a>

## AInstancedFoliageActor::Destroyed

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4121 · function

```
void AInstancedFoliageActor::Destroyed()
```

AST · строки 4121–4150

```
4123 Если (GIsEditor && !GetWorld()->IsGameWorld())
4125   Перебор — for (auto& Pair : FoliageInfos)
4127     Если (Pair.Value->Type == EFoliageImplType::StaticMesh)
4129       Объявляет — FFoliageStaticMesh* FoliageStaticMesh = StaticCast<FFoliageStaticMesh*>(Pair.Value->Implementation.Get());
4130       Объявляет — UHierarchicalInstancedStaticMeshComponent* Component = FoliageStaticMesh->Component;
4132       Если (Component)
4134         Вызывает Component->ClearInstances()
4136         Вызывает Component->SetFlags(RF_Transactional)
4137         Вызывает Component->Modify()
4140     Иначе
4140       Если (Pair.Value->Type == EFoliageImplType::Actor)
4142         Объявляет — FFoliageActor* FoliageActor = StaticCast<FFoliageActor*>(Pair.Value->Implementation.Get());
4143         Вызывает FoliageActor->DestroyActors(false)
4146   Вызывает FoliageInfos.Empty()
4149 Вызывает Super::Destroyed()
```

<a id="sym-1429289"></a>

## AInstancedFoliageActor::PreEditUndo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4152 · function

```
void AInstancedFoliageActor::PreEditUndo()
```

AST · строки 4152–4163

```
4154 Вызывает Super::PreEditUndo()
4157 Перебор — for (auto& Pair : FoliageInfos)
4159   Объявляет — FFoliageInfo& Info = *Pair.Value;
4161   Вызывает Info.PreEditUndo(Pair.Key)
```

<a id="sym-1429290"></a>

## AInstancedFoliageActor::PostEditUndo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4165 · function

```
void AInstancedFoliageActor::PostEditUndo()
```

AST · строки 4165–4182

```
4167 Вызывает Super::PostEditUndo()
4169 Вызывает FlushRenderingCommands()
4171 Вызывает InstanceBaseCache.UpdateInstanceBaseCachedTransforms()
4173 Вызывает BeginUpdate()
4175 Перебор — for (auto& Pair : FoliageInfos)
4177   Объявляет — FFoliageInfo& Info = *Pair.Value;
4179   Вызывает Info.PostEditUndo(Pair.Key)
4181 Вызывает EndUpdate()
```

<a id="sym-1429291"></a>

## AInstancedFoliageActor::PostDuplicate

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4184 · function

```
void AInstancedFoliageActor::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 4184–4201

```
4186 Вызывает Super::PostDuplicate(bDuplicateForPIE)
4188 Если (!bDuplicateForPIE)
4191   Перебор — for (auto& Pair : FoliageInfos)
4193     Объявляет — FFoliageInfo& Info = *Pair.Value;
4194     Записывает в Info.IFA значение this
4195     Если (FFoliageImpl* Impl = Info.Implementation.Get())
4197       Записывает в Impl->Info значение &Info
```

<a id="sym-1429292"></a>

## AInstancedFoliageActor::ShouldExport

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4203 · function

```
bool AInstancedFoliageActor::ShouldExport()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4203–4208

```
4207 Возвращает false
```

<a id="sym-1429293"></a>

## AInstancedFoliageActor::ShouldImport

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4210 · function

```
bool AInstancedFoliageActor::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4210–4213

```
4212 Возвращает false
```

<a id="sym-1429294"></a>

## AInstancedFoliageActor::ApplySelection

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4215 · function

```
void AInstancedFoliageActor::ApplySelection(bool bApply)
```

AST · строки 4215–4223

```
4217 Перебор — for (auto& Pair : FoliageInfos)
4219   Объявляет — FFoliageInfo& Info = *Pair.Value;
4221   Вызывает Info.Implementation->ApplySelection(bApply, Info.SelectedIndices)
```

<a id="sym-1429295"></a>

## AInstancedFoliageActor::GetSelectionLocation

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4225 · function

```
bool AInstancedFoliageActor::GetSelectionLocation(FBox & OutBox) const
```

AST · строки 4225–4240

```
4228 Объявляет — bool bHasSelection = false;
4229 Перебор — for (const auto& Pair : FoliageInfos)
4231   Объявляет — const FFoliageInfo& Info = Pair.Value.Get();
4232   Перебор — for(int32 InstanceIdx : Info.SelectedIndices)
4234     Обновляет OutBox операцией += с Info.Instances[InstanceIdx].Location
4235     Записывает в bHasSelection значение true
4239 Возвращает bHasSelection
```

<a id="sym-1429296"></a>

## AInstancedFoliageActor::HasFoliageAttached

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4242 · function

```
bool AInstancedFoliageActor::HasFoliageAttached(UActorComponent * InComponent)
```

AST · строки 4242–4254

```
4244 Цикл — for (TActorIterator<AInstancedFoliageActor> It(InComponent->GetWorld()); It; ++It)
4246   Объявляет — AInstancedFoliageActor* IFA = (*It);
4247   Если (IFA->InstanceBaseCache.GetInstanceBaseId(InComponent) != FFoliageInstanceBaseCache::InvalidBaseId)
4249     Возвращает true
4253 Возвращает false
```

<a id="sym-1429297"></a>

## AInstancedFoliageActor::MapRebuild

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4257 · function

```
void AInstancedFoliageActor::MapRebuild()
```

AST · строки 4257–4336

```
4263 Вызывает CleanupDeletedFoliageType()
4265 Объявляет — TMap<UFoliageType*, TArray<FFoliageInstance>> NewInstances;
4266 Объявляет — TArray<UModelComponent*> RemovedModelComponents;
4267 Объявляет — UWorld* World = GetWorld();
4268 Вызывает check(World)
4271 Перебор — for (auto& Pair : FoliageInfos)
4274   Объявляет — FFoliageInfo const& Info = *Pair.Value;
4275   Объявляет — UFoliageType* Settings = Pair.Key;
4276   Вызывает check(Settings)
4278   Перебор — for (auto& ComponentFoliagePair : Info.ComponentHash)
4281     Объявляет — auto BaseComponentPtr = InstanceBaseCache.GetInstanceBasePtr(ComponentFoliagePair.Key);
4282     Объявляет — UModelComponent* TargetComponent = Cast<UModelComponent>(BaseComponentPtr.Get());
4285     Если (TargetComponent && Cast<ABrush>(TargetComponent->GetOuter()) == nullptr)
4288       Вызывает RemovedModelComponents.Add(TargetComponent)
4291       Перебор — for (int32 InstanceIdx : ComponentFoliagePair.Value)
4294         Вызывает check(Info.Instances.IsValidIndex(InstanceIdx))
4295         Объявляет — FFoliageInstance const& Instance = Info.Instances[InstanceIdx];
4297         Объявляет — FFoliageInstance NewInstance = Instance;
4299         Объявляет — FTransform InstanceToWorld = Instance.GetInstanceWorldTransform();
4300         Объявляет — FVector Down(-FVector::UpVector);
4301         Объявляет — FVector Start(InstanceToWorld.TransformPosition(FVector::UpVector));
4302         Объявляет — FVector End(InstanceToWorld.TransformPosition(Down));
4304         Объявляет — FHitResult Result;
4305         Объявляет — bool bHit = World->LineTraceSingleByObjectType(Result, Start, End, FCollisionObjectQueryParams(ECC_WorldStatic), FCollisionQueryParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(), true));
4307         Если (bHit && Result.Component.IsValid() && Result.Component->IsA(UModelComponent::StaticClass()))
4309           Записывает в NewInstance.BaseId значение InstanceBaseCache.AddInstanceBaseId(Result.Component.Get())
4310           Вызывает NewInstances.FindOrAdd(Settings).Add(NewInstance)
4318 Перебор — for (UModelComponent* Component : RemovedModelComponents)
4320   Вызывает DeleteInstancesForComponent(Component)
4324 Перебор — for (auto& NewInstancePair : NewInstances)
4326   Объявляет — UFoliageType* Settings = NewInstancePair.Key;
4327   Вызывает check(Settings)
4328   Объявляет — FFoliageInfo& Info = *FindOrAddMesh(Settings);
4329   Перебор — for (FFoliageInstance& Instance : NewInstancePair.Value)
4331     Вызывает Info.AddInstance(Settings, Instance)
4334   Вызывает Info.Refresh(true, true)
```

<a id="sym-1429298"></a>

## operator <<

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4346 · function

```
FArchive & operator <<(FArchive & Ar,FFoliageMeshInfo_Old & MeshInfo)
```

Границы Ctags · строки 4346–4353

```
4348 Операция — Ar << MeshInfo.InstanceClusters
4349 Операция — Ar << MeshInfo.Instances
4350 Операция — Ar << MeshInfo.Settings
4352 Возвращает Ar
```

<a id="sym-1429299"></a>

## AInstancedFoliageActor::Serialize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4355 · function

```
void AInstancedFoliageActor::Serialize(FArchive & Ar)
```

AST · строки 4355–4448

```
4357 Вызывает LLM_SCOPE_BYNAME(TEXT("Foliage"))
4358 Вызывает Super::Serialize(Ar)
4360 Вызывает Ar.UsingCustomVersion(FFoliageCustomVersion::GUID)
4362 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4363   Если (!Ar.ArIsFilterEditorOnly && Ar.CustomVer(FFoliageCustomVersion::GUID) >= FFoliageCustomVersion::CrossLevelBase)
4365     Операция — Ar << InstanceBaseCache
4369 Если (Ar.UEVer() < VER_UE4_FOLIAGE_SETTINGS_TYPE)
4371   Ветка препроцессора — #if WITH_EDITORONLY_DATA
4372     Объявляет — TMap<UFoliageType*, TUniqueObj<FFoliageMeshInfo_Deprecated>> FoliageMeshesDeprecated;
4373     Объявляет — TMap<UStaticMesh*, FFoliageMeshInfo_Old> OldFoliageMeshes;
4374     Операция — Ar << OldFoliageMeshes
4375     Перебор — for (auto& OldMeshInfo : OldFoliageMeshes)
4377       Объявляет — FFoliageMeshInfo_Deprecated NewMeshInfo;
4379       Записывает в NewMeshInfo.Instances значение MoveTemp(OldMeshInfo.Value.Instances)
4381       Объявляет — UFoliageType_InstancedStaticMesh* FoliageType = OldMeshInfo.Value.Settings;
4382       Если (FoliageType == nullptr)
4385         Записывает в FoliageType значение NewObject<UFoliageType_InstancedStaticMesh>(this)
4388       Если (FoliageType->Mesh == nullptr)
4390         Вызывает FoliageType->Modify()
4391         Записывает в FoliageType->Mesh значение OldMeshInfo.Key
4393       Иначе
4393         Если (FoliageType->Mesh != OldMeshInfo.Key)
4396           Записывает в FoliageType значение (UFoliageType_InstancedStaticMesh*)StaticDuplicateObject(FoliageType, this, NAME_None, RF_AllFlags & ~(RF_Standalone | RF_Public))
4397           Записывает в FoliageType->Mesh значение OldMeshInfo.Key
4399       Записывает в NewMeshInfo.FoliageTypeUpdateGuid значение FoliageType->UpdateGuid
4400       Вызывает FoliageMeshes_Deprecated.Add(FoliageType, TUniqueObj<FFoliageMeshInfo_Deprecated>(MoveTemp(NewMeshInfo)))
4404 Иначе
4406   Если (Ar.CustomVer(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::CrossLevelBase)
4408     Ветка препроцессора — #if WITH_EDITORONLY_DATA
4409       Операция — Ar << FoliageMeshes_Deprecated
4412   Иначе
4412     Если (Ar.CustomVer(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageActorSupport)
4414       Ветка препроцессора — #if WITH_EDITORONLY_DATA
4415         Операция — Ar << FoliageMeshes_Deprecated2
4418     Иначе
4420       Операция — Ar << FoliageInfos
4425 Если (Ar.CustomVer(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageUsingHierarchicalISMC)
4427   Перебор — for (UActorComponent* Component : GetComponents())
4429     Если (Cast<UInstancedStaticMeshComponent>(Component))
4431       Записывает в Component->bAutoRegister значение false
4436 Перебор — for (auto& Pair : FoliageInfos)
4438   Объявляет — FFoliageInfo& Info = *Pair.Value;
4439   Ветка препроцессора — #if WITH_EDITORONLY_DATA
4440     Если (Ar.IsLoading())
4443       Записывает в Info.IFA значение this
4446   Вызывает Info.PostSerialize(Ar)
```

<a id="sym-1429300"></a>

## AInstancedFoliageActor::GetBaseComponentFromBaseId

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4451 · function

```
UActorComponent * AInstancedFoliageActor::GetBaseComponentFromBaseId(const FFoliageInstanceBaseId & BaseId) const
```

AST · строки 4451–4454

```
4453 Возвращает InstanceBaseCache.GetInstanceBasePtr(BaseId).Get()
```

<a id="sym-1429301"></a>

## AInstancedFoliageActor::EnterEditMode

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4459 · function

```
void AInstancedFoliageActor::EnterEditMode()
```

AST · строки 4459–4465

```
4461 Перебор — for (auto& FoliageMesh : FoliageInfos)
4463   Вызывает FoliageMesh.Value->EnterEditMode()
```

<a id="sym-1429302"></a>

## AInstancedFoliageActor::ExitEditMode

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4467 · function

```
void AInstancedFoliageActor::ExitEditMode()
```

AST · строки 4467–4473

```
4469 Перебор — for (auto& FoliageMesh : FoliageInfos)
4471   Вызывает FoliageMesh.Value->ExitEditMode()
```

<a id="sym-1429303"></a>

## AInstancedFoliageActor::PostInitProperties

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4475 · function

```
void AInstancedFoliageActor::PostInitProperties()
```

AST · строки 4475–4486

```
4477 Вызывает Super::PostInitProperties()
4479 Если (!IsTemplate())
4481   Если (HasAnyFlags(RF_NeedPostLoad) || GetOuter()->HasAnyFlags(RF_NeedPostLoad))
```

<a id="sym-1429304"></a>

## AInstancedFoliageActor::BeginDestroy

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4488 · function

```
void AInstancedFoliageActor::BeginDestroy()
```

AST · строки 4488–4496

```
4490 Вызывает Super::BeginDestroy()
4492 Если (!IsTemplate())
4494   Вызывает FoliageInfos.Empty()
```

<a id="sym-1429305"></a>

## AInstancedFoliageActor::IsListedInSceneOutliner

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4498 · function

```
bool AInstancedFoliageActor::IsListedInSceneOutliner() const
```

AST · строки 4498–4502

```
4501 Возвращает !HasAnyFlags(RF_Transient)
```

<a id="sym-1429306"></a>

## AInstancedFoliageActor::PostLoad

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4506 · function

```
void AInstancedFoliageActor::PostLoad()
```

AST с фрагментами · строки 4506–4885

```
4508 Вызывает Super::PostLoad()
4510 Объявляет — ULevel* OwningLevel = GetLevel();
4514 Если (OwningLevel && !OwningLevel->bIsPartitioned && !OwningLevel->IsWorldPartitionRuntimeCell() && !APartitionActor::IsPartitioned(this))
4516   Если (!OwningLevel->InstancedFoliageActor.IsValid())
4518     Записывает в OwningLevel->InstancedFoliageActor значение this
4520   Иначе
4522     Объявляет — FFormatNamedArguments Arguments;
4523     Вызывает Arguments.Add(TEXT("Level"), FText::FromString(*OwningLevel->GetOutermost()->GetName()))
4524     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_DuplicateInstancedFoliageActor", "Level {Level} has an unexpected duplicate Instanced Foliage Actor."), Arguments)))
4527     Ветка препроцессора — #if WITH_EDITOR
4528       Операция — ->AddToken(FActionToken::Create(LOCTEXT("MapCheck_FixDuplicateInstancedFoliageActor", "Fix"), LOCTEXT("MapCheck_FixDuplicateInstancedFoliageActor_Desc", "Click to consolidate foliage into the main foliage actor."), FOnActionTokenExecuted::CreateUObject(OwningLevel->InstancedFoliageActor.Get(), &AInstancedFoliageActor::RepairDuplicateIFA, this), true))
4532     Операция — ;
4533     Вызывает FMessageLog("MapCheck").Open(EMessageSeverity::Warning)
4537 Ветка препроцессора — #if WITH_EDITOR
4538   Если (GIsEditor)
4540     Если (GetLinkerCustomVersion(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::CrossLevelBase)
4542       Вызывает ConvertDeprecatedFoliageMeshes(this, FoliageMeshes_Deprecated, ObjectPtrDecay(FoliageInfos))
4543       Вызывает FoliageMeshes_Deprecated.Empty()
4545     Иначе
4545       Если (GetLinkerCustomVersion(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageActorSupport)
4547         Вызывает ConvertDeprecated2FoliageMeshes(this, FoliageMeshes_Deprecated2, ObjectPtrDecay(FoliageInfos))
4548         Вызывает FoliageMeshes_Deprecated2.Empty()
4552     Если (FoliageInfos.Contains(nullptr))
4554       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_FoliageMissingStaticMesh", "Foliage instances for a missing static mesh have been removed."))) ->AddToken(FMapErrorToken::Create(FMapErrors::FoliageMissingStaticMesh))
4559       Объявляет — TUniqueObj<FFoliageInfo> FoliageInfo;
4560       Цикл с условием — while (FoliageInfos.RemoveAndCopyValue(nullptr, FoliageInfo))
4562         Если (FoliageInfo->IsInitialized())
4564           Вызывает FoliageInfo->Uninitialize()
4570     Объявляет — TArray<UFoliageType*> FoliageTypeToRemove;
4572     Перебор — for (auto& Pair : FoliageInfos)
4575       Объявляет — FFoliageInfo& Info = *Pair.Value;
4577       Записывает в Info.IFA значение this
4579       Объявляет — UFoliageType* FoliageType = Pair.Key;
4582       Объявляет — UObject* Source = FoliageType->GetSource();
4583       Если (Source)
4585         Вызывает Source->ConditionalPostLoad()
4588       Если (Info.Instances.Num() && !Info.IsInitialized())
4590         Объявляет — FFormatNamedArguments Arguments;
4591         Если (Source)
4593           Вызывает Arguments.Add(TEXT("MeshName"), FText::FromString(Source->GetName()))
4595         Иначе
4597           Вызывает Arguments.Add(TEXT("MeshName"), FText::FromString(TEXT("None")))
4600         Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("MapCheck_Message_FoliageMissingComponent", "Foliage in this map is missing a component for static mesh {MeshName}. This has been repaired."), Arguments))) ->AddToken(FMapErrorToken::Create(FMapErrors::FoliageMissingClusterComponent))
4605         Вызывает Info.ReallocateClusters(Pair.Key)
4608       Вызывает Info.RecomputeHash()
4611       Если (GetLinkerCustomVersion(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageUsingHierarchicalISMC)
4613         Вызывает Info.ReallocateClusters(Pair.Key)
4616       Если (GetLinkerCustomVersion(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::HierarchicalISMCNonTransactional)
4618         Если (ensure(Info.Type == EFoliageImplType::StaticMesh))
4620           Объявляет — FFoliageStaticMesh* FoliageStaticMesh = StaticCast<FFoliageStaticMesh*>(Info.Implementation.Get());
4621           Если (FoliageStaticMesh->Component)
4623             Вызывает FoliageStaticMesh->Component->ClearFlags(RF_Transactional)
4629       Если (FoliageType->IsNotAssetOrBlueprint() && FoliageType->GetSource() == nullptr)
4632         Вызывает FoliageTypeToRemove.Add(FoliageType)
4634         Переходит к следующей итерации — continue;
4638       Если (GetLinkerCustomVersion(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageUsingFoliageISMC)
4640         Если (ensure(Info.Type == EFoliageImplType::StaticMesh))
4642           Объявляет — FFoliageStaticMesh* FoliageStaticMesh = StaticCast<FFoliageStaticMesh*>(Info.Implementation.Get());
4643           Объявляет — UFoliageType_InstancedStaticMesh* FoliageType_InstancedStaticMesh = Cast<UFoliageType_InstancedStaticMesh>(FoliageType);
4644           Вызывает FoliageStaticMesh->CheckComponentClass(FoliageType_InstancedStaticMesh)
4648       Если (GetLinkerCustomVersion(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageActorSupportNoWeakPtr)
4650         Если (Info.Type == EFoliageImplType::Actor)
4652           Объявляет — FFoliageActor* FoliageActor = StaticCast<FFoliageActor*>(Info.Implementation.Get());
4653           Перебор — for (const TWeakObjectPtr<AActor>& ActorPtr : FoliageActor->ActorInstances_Deprecated)
4655             Вызывает FoliageActor->ActorInstances.Add(ActorPtr.Get())
4657           Вызывает FoliageActor->ActorInstances_Deprecated.Empty()
4664       Если (GetLinkerCustomVersion(FFoliageCustomVersion::GUID) < FFoliageCustomVersion::FoliageRepairInstancesWithLevelTransform)
4666         Если (Info.Type == EFoliageImplType::StaticMesh)
4668           Объявляет — FFoliageStaticMesh* FoliageStaticMesh = StaticCast<FFoliageStaticMesh*>(Info.Implementation.Get());
4669           Если (FoliageStaticMesh->Component && (Info.Instances.Num() == FoliageStaticMesh->Component->PerInstanceSMData.Num()))
4671             Если (USceneComponent* IFARootComponent = this->GetRootComponent())
4673               Вызывает IFARootComponent->UpdateComponentToWorld()
4674               Объявляет — FTransform IFATransform = this->GetActorTransform();
4675               Вызывает Info.InstanceHash->Empty()
4676               Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Info.Instances.Num(); InstanceIdx++)
4678                 Объявляет — FFoliageInstance& Instance = Info.Instances[InstanceIdx];
4679                 Объявляет — FTransform Transform = FTransform(FoliageStaticMesh->Component->PerInstanceSMData[InstanceIdx].Transform)*IFATransform;
4680                 Записывает в Instance.Location значение Transform.GetTranslation()
4681                 Записывает в Instance.Rotation значение Transform.GetRotation().Rotator()
4683                 Вызывает Info.InstanceHash->InsertInstance(Instance.Location, InstanceIdx)
4688         Иначе
4688           Если (Info.Type == EFoliageImplType::Actor)
4690             Объявляет — FFoliageActor* FoliageActor = StaticCast<FFoliageActor*>(Info.Implementation.Get());
4691             Если (Info.Instances.Num() == FoliageActor->ActorInstances.Num())
4693               Вызывает Info.InstanceHash->Empty()
4694               Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Info.Instances.Num(); InstanceIdx++)
4696                 Объявляет — FFoliageInstance& Instance = Info.Instances[InstanceIdx];
4697                 Если (AActor* Actor = FoliageActor->ActorInstances[InstanceIdx])
4699                   Вызывает Actor->ConditionalPostLoad()
4700                   Если (USceneComponent* ActorRootComponent = Actor->GetRootComponent())
4702                     Вызывает ActorRootComponent->UpdateComponentToWorld()
4703                     Объявляет — FTransform Transform = Actor->GetActorTransform();
4704                     Записывает в Instance.Location значение Transform.GetTranslation()
4705                     Записывает в Instance.Rotation значение Transform.GetRotation().Rotator()
4709                 Вызывает Info.InstanceHash->InsertInstance(Instance.Location, InstanceIdx)
4716       Если (Info.Type == EFoliageImplType::StaticMesh)
4718         Объявляет — UFoliageType_InstancedStaticMesh* FoliageType_InstancedStaticMesh = Cast<UFoliageType_InstancedStaticMesh>(FoliageType);
4719         Если (UStaticMesh* FoliageTypeStaticMesh = FoliageType_InstancedStaticMesh->GetStaticMesh())
4721           Объявляет — FFoliageStaticMesh* FoliageStaticMesh = StaticCast<FFoliageStaticMesh*>(Info.Implementation.Get());
4722           Если (UHierarchicalInstancedStaticMeshComponent* HISMComponent = FoliageStaticMesh->Component)
4724             Вызывает HISMComponent->ConditionalPostLoad()
4725             Объявляет — UStaticMesh* ComponentStaticMesh = HISMComponent->GetStaticMesh();
4726             Если (ComponentStaticMesh != FoliageTypeStaticMesh)
4728               Вызывает HISMComponent->SetStaticMesh(FoliageTypeStaticMesh)
4735     Объявляет — UWorld* World = GetWorld();
4736     Если (World && World->bIsWorldInitialized)
4738       Вызывает DetectFoliageTypeChangeAndUpdate()
4741     Ветка препроцессора — #if WITH_EDITORONLY_DATA
4742       Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::FoliageLazyObjPtrToSoftObjPtr)
4744         Цикл — for (auto Iter = InstanceBaseCache.InstanceBaseMap.CreateIterator(); Iter; ++Iter)
4746           Объявляет — TPair<FFoliageInstanceBaseId, FFoliageInstanceBaseInfo>& Pair = *Iter;
4747           Объявляет — FFoliageInstanceBaseInfo& BaseInfo = Pair.Value;
4748           Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UActorComponent* Component = BaseInfo.BasePtr_DEPRECATED.Get();
4750           Вызывает BaseInfo.BasePtr_DEPRECATED.Reset()
4751           Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Component != nullptr)
4755           Записывает в BaseInfo.BasePtr значение Component
4757           Если (!InstanceBaseCache.InstanceBaseInvMap.Contains(BaseInfo.BasePtr))
4759             Вызывает InstanceBaseCache.InstanceBaseInvMap.Add(BaseInfo.BasePtr, Pair.Key)
4762           Операция — else { Iter.RemoveCurrent()
4766           Объявляет — const FFoliageInstanceBasePtr* BaseInfoPtr = InstanceBaseCache.InstanceBaseInvMap.FindKey(Pair.Key);
4768           Если (BaseInfoPtr != nullptr && BaseInfoPtr->Get() == nullptr)
4770             Вызывает InstanceBaseCache.InstanceBaseInvMap.Remove(*BaseInfoPtr)
4775       Вызывает InstanceBaseCache.InstanceBaseMap.Compact()
4776       Вызывает InstanceBaseCache.InstanceBaseInvMap.Compact()
4778       Перебор — for (auto& Pair : InstanceBaseCache.InstanceBaseLevelMap_DEPRECATED)
4780         Объявляет — TArray<FFoliageInstanceBasePtr_DEPRECATED>& BaseInfo_DEPRECATED = Pair.Value;
4781         Объявляет — TArray<FFoliageInstanceBasePtr> BaseInfo;
4783         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (FFoliageInstanceBasePtr_DEPRECATED& BasePtr_DEPRECATED : BaseInfo_DEPRECATED)
4786         Объявляет — UActorComponent* Component = BasePtr_DEPRECATED.Get();
4787         Вызывает BasePtr_DEPRECATED.Reset()
4788         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Component != nullptr)
4792         Вызывает BaseInfo.Add(Component)
4796         Вызывает InstanceBaseCache.InstanceBaseLevelMap.Add(Pair.Key, BaseInfo)
4799       Вызывает InstanceBaseCache.InstanceBaseLevelMap_DEPRECATED.Empty()
4803   Вызывает FFoliageInstanceBaseCache::CompactInstanceBaseCache(this)
4807 Перебор — for (UFoliageType* FoliageType : FoliageTypeToRemove)
4809   Вызывает OnFoliageTypeMeshChangedEvent.Broadcast(FoliageType)
4810   Вызывает RemoveFoliageType(&FoliageType, 1)
```

<a id="sym-1429307"></a>

## AInstancedFoliageActor::DeclareConstructClasses

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4888 · function

```
void AInstancedFoliageActor::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 4888–4892

```
4890 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
4891 Вызывает OutConstructClasses.Add(FTopLevelAssetPath(UFoliageInstancedStaticMeshComponent::StaticClass()))
```

<a id="sym-1429308"></a>

## AInstancedFoliageActor::RepairDuplicateIFA

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4897 · function

```
void AInstancedFoliageActor::RepairDuplicateIFA(AInstancedFoliageActor * DuplicateIFA)
```

AST · строки 4897–4921

```
4899 Перебор — for (auto& Pair : DuplicateIFA->FoliageInfos)
4901   Объявляет — UFoliageType* DupeFoliageType = Pair.Key;
4902   Объявляет — FFoliageInfo& DupeMeshInfo = *Pair.Value;
4905   Объявляет — FFoliageInfo* TargetMeshInfo = nullptr;
4906   Объявляет — UFoliageType* TargetFoliageType = AddFoliageType(DupeFoliageType, &TargetMeshInfo);
4909   Перебор — for (FFoliageInstance& Instance : DupeMeshInfo.Instances)
4911     Если ((Instance.Flags & FOLIAGE_InstanceDeleted) == 0)
4913       Вызывает TargetMeshInfo->AddInstance(TargetFoliageType, Instance)
4917   Вызывает TargetMeshInfo->Refresh(true, true)
4920 Вызывает GetWorld()->DestroyActor(DuplicateIFA)
```

<a id="sym-1429309"></a>

## AInstancedFoliageActor::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4923 · function

```
void AInstancedFoliageActor::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

AST · строки 4923–4942

```
4925 Объявляет — FFoliageInfo* TypeInfo = FindInfo(FoliageType);
4927 Если (TypeInfo)
4929   Вызывает TypeInfo->NotifyFoliageTypeChanged(FoliageType, bSourceChanged)
4931   Если (bSourceChanged)
4934     Вызывает OnFoliageTypeMeshChangedEvent.Broadcast(FoliageType)
4936     Если (FoliageType->IsNotAssetOrBlueprint() && FoliageType->GetSource() == nullptr)
4938       Вызывает RemoveFoliageType(&FoliageType, 1)
```

<a id="sym-1429310"></a>

## AInstancedFoliageActor::RemoveBaseComponentOnFoliageTypeInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4944 · function

```
void AInstancedFoliageActor::RemoveBaseComponentOnFoliageTypeInstances(UFoliageType * FoliageType)
```

AST · строки 4944–4952

```
4946 Объявляет — FFoliageInfo* TypeInfo = FindInfo(FoliageType);
4948 Если (TypeInfo)
4950   Вызывает TypeInfo->RemoveBaseComponentOnInstances()
```

<a id="sym-1429311"></a>

## AInstancedFoliageActor::AddInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4954 · function

```
void AInstancedFoliageActor::AddInstances(UObject * WorldContextObject,UFoliageType * InFoliageType,const TArray<FTransform> & InTransforms)
```

AST · строки 4954–4984

```
4956 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
4957 Если (World)
4959   Объявляет — TMap<AInstancedFoliageActor*, TArray<const FFoliageInstance*>> InstancesToAdd;
4960   Объявляет — TArray<FFoliageInstance> FoliageInstances;
4961   Вызывает FoliageInstances.Reserve(InTransforms.Num())
4963   Перебор — for (const FTransform& InstanceTransfo : InTransforms)
4965     Объявляет — AInstancedFoliageActor* IFA = AInstancedFoliageActor::Get(World, true, World->PersistentLevel, InstanceTransfo.GetLocation());
4966     Объявляет — FFoliageInstance FoliageInstance;
4967     Записывает в FoliageInstance.Location значение InstanceTransfo.GetLocation()
4968     Записывает в FoliageInstance.Rotation значение InstanceTransfo.GetRotation().Rotator()
4969     Записывает в FoliageInstance.DrawScale3D значение (FVector3f)InstanceTransfo.GetScale3D()
4971     Вызывает FoliageInstances.Add(FoliageInstance)
4972     Вызывает InstancesToAdd.FindOrAdd(IFA).Add(&FoliageInstances[FoliageInstances.Num() - 1])
4975   Перебор — for (const auto& Pair : InstancesToAdd)
4977     Объявляет — FFoliageInfo* TypeInfo = nullptr;
4978     Если (UFoliageType* FoliageType = Pair.Key->AddFoliageType(InFoliageType, &TypeInfo))
4980       Вызывает TypeInfo->AddInstances(FoliageType, Pair.Value)
```

<a id="sym-1429312"></a>

## AInstancedFoliageActor::RemoveAllInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4986 · function

```
void AInstancedFoliageActor::RemoveAllInstances(UObject * WorldContextObject,UFoliageType * InFoliageType)
```

AST · строки 4986–4997

```
4988 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
4989 Если (World)
4991   Цикл — for (TActorIterator<AInstancedFoliageActor> It(World); It; ++It)
4993     Объявляет — AInstancedFoliageActor* IFA = (*It);
4994     Вызывает IFA->RemoveFoliageType(&InFoliageType, 1)
```

<a id="sym-1429313"></a>

## AInstancedFoliageActor::NotifyFoliageTypeWillChange

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 4999 · function

```
void AInstancedFoliageActor::NotifyFoliageTypeWillChange(UFoliageType * FoliageType)
```

AST · строки 4999–5008

```
5001 Объявляет — FFoliageInfo* TypeInfo = FindInfo(FoliageType);
5004 Если (TypeInfo)
5006   Вызывает TypeInfo->NotifyFoliageTypeWillChange(FoliageType)
```

<a id="sym-1429314"></a>

## AInstancedFoliageActor::UpdateFoliageActorInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5010 · function

```
void AInstancedFoliageActor::UpdateFoliageActorInstance(AActor * InActor)
```

AST · строки 5010–5038

```
5012 Вызывает check(FFoliageHelper::IsOwnedByFoliage(InActor))
5014 Объявляет — TSet<int32> InstanceToMove;
5015 Объявляет — FFoliageInfo* OldFoliageInfo = nullptr;
5016 Объявляет — UFoliageType* FoliageType = nullptr;
5018 Перебор — for (auto& Pair : FoliageInfos)
5020   Если (Pair.Value->Type == EFoliageImplType::Actor)
5022     Объявляет — FFoliageActor* FoliageActor = StaticCast<FFoliageActor*>(Pair.Value->Implementation.Get());
5023     Объявляет — int32 Index = FoliageActor->FindIndex(InActor);
5024     Если (Index != INDEX_NONE)
5026       Вызывает InstanceToMove.Add(Index)
5027       Записывает в OldFoliageInfo значение &Pair.Value.Get()
5028       Записывает в FoliageType значение Pair.Key
5029       Выходит из ближайшего цикла или switch — break;
5034 Если (InstanceToMove.Num() > 0)
5036   Вызывает MoveInstancesToLevel(InActor->GetLevel(), InstanceToMove, OldFoliageInfo, FoliageType, true)
```

<a id="sym-1429315"></a>

## AInstancedFoliageActor::DeleteFoliageActorInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5040 · function

```
void AInstancedFoliageActor::DeleteFoliageActorInstance(AActor * InActor)
```

AST · строки 5040–5074

```
5042 Вызывает check(FFoliageHelper::IsOwnedByFoliage(InActor))
5044 Перебор — for (auto& Pair : FoliageInfos)
5046   Объявляет — FFoliageInfo& Info = *Pair.Value;
5047   Объявляет — UFoliageType* FoliageType = Pair.Key;
5049   Если (Info.Type == EFoliageImplType::Actor)
5051     Если (FFoliageActor* FoliageActor = StaticCast<FFoliageActor*>(Info.Implementation.Get()))
5053       Объявляет — TArray<int32> InstancesToRemove;
5055       Вызывает FoliageActor->GetInvalidInstances(InstancesToRemove)
5057       Объявляет — int32 Index = FoliageActor->FindIndex(InActor);
5058       Если (Index != INDEX_NONE)
5060         Вызывает InstancesToRemove.Add(Index)
5063       Если (InstancesToRemove.Num() > 0)
5065         Вызывает Info.RemoveInstances(InstancesToRemove, false)
5066         Если (InstanceCountChanged.IsBound())
5068           Вызывает InstanceCountChanged.Broadcast(FoliageType)
```

<a id="sym-1429316"></a>

## AInstancedFoliageActor::DetectFoliageTypeChangeAndUpdate

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5077 · function

```
void AInstancedFoliageActor::DetectFoliageTypeChangeAndUpdate()
```

AST · строки 5077–5124

```
5079 Перебор — for (auto& Pair : FoliageInfos)
5082   Объявляет — FFoliageInfo& Info = *Pair.Value;
5083   Объявляет — UFoliageType* FoliageType = Pair.Key;
5085   Если (Info.FoliageTypeUpdateGuid != FoliageType->UpdateGuid)
5087     Если (Info.FoliageTypeUpdateGuid.IsValid())
5090       Если (Info.Type == EFoliageImplType::StaticMesh)
5092         Объявляет — FFoliageStaticMesh* FoliageStaticMesh = StaticCast<FFoliageStaticMesh*>(Info.Implementation.Get());
5093         Объявляет — UFoliageType_InstancedStaticMesh* FoliageType_InstancedStaticMesh = Cast<UFoliageType_InstancedStaticMesh>(FoliageType);
5094         Вызывает FoliageStaticMesh->CheckComponentClass(FoliageType_InstancedStaticMesh)
5095         Вызывает FoliageStaticMesh->UpdateComponentSettings(FoliageType_InstancedStaticMesh)
5098       Иначе
5101         Объявляет — UWorld* World = GetWorld();
5102         Если (World && !World->IsGameWorld())
5104           Вызывает Info.Implementation->NotifyFoliageTypeWillChange(FoliageType)
5106           Объявляет — EFoliageImplType CurrentType = Info.GetImplementationType(FoliageType);
5107           Если (Info.Type != Info.GetImplementationType(FoliageType))
5109             Вызывает Info.Implementation->Uninitialize()
5110             Вызывает Info.Implementation.Reset()
5111             Вызывает Info.CreateImplementation(CurrentType)
5112             Вызывает Info.Implementation->Reapply(FoliageType)
5114           Иначе
5116             Вызывает Info.Implementation->NotifyFoliageTypeChanged(FoliageType, false)
5121     Записывает в Info.FoliageTypeUpdateGuid значение FoliageType->UpdateGuid
```

<a id="sym-1429317"></a>

## AInstancedFoliageActor::GetDefaultGridSize

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5126 · function

```
uint32 AInstancedFoliageActor::GetDefaultGridSize(UWorld * InWorld) const
```

AST · строки 5126–5129

```
5128 Возвращает InWorld->GetWorldSettings()->InstancedFoliageGridSize
```

<a id="sym-1429318"></a>

## AInstancedFoliageActor::ShouldIncludeGridSizeInName

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5131 · function

```
bool AInstancedFoliageActor::ShouldIncludeGridSizeInName(UWorld * InWorld,const FActorPartitionIdentifier & InIdentifier) const
```

AST · строки 5131–5134

```
5133 Возвращает InWorld->GetWorldSettings()->bIncludeGridSizeInNameForFoliageActors
```

<a id="sym-1429319"></a>

## AInstancedFoliageActor::PostApplyLevelTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5136 · function

```
void AInstancedFoliageActor::PostApplyLevelTransform(const FTransform & InTransform)
```

AST · строки 5136–5157

```
5138 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5139   Вызывает check(GIsEditor)
5140   Вызывает InstanceBaseCache.UpdateInstanceBaseCachedTransforms()
5141   Перебор — for (auto& Pair : FoliageInfos)
5143     Объявляет — FFoliageInfo& Info = *Pair.Value;
5144     Вызывает Info.InstanceHash->Empty()
5145     Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Info.Instances.Num(); InstanceIdx++)
5147       Объявляет — FFoliageInstance& Instance = Info.Instances[InstanceIdx];
5148       Объявляет — FTransform OldTransform(Instance.Rotation, Instance.Location);
5149       Объявляет — FTransform NewTransform = OldTransform * InTransform;
5150       Записывает в Instance.Location значение NewTransform.GetTranslation()
5151       Записывает в Instance.Rotation значение NewTransform.Rotator()
5153       Вызывает Info.InstanceHash->InsertInstance(Instance.Location, InstanceIdx)
```

<a id="sym-1429320"></a>

## AInstancedFoliageActor::PostApplyLevelOffset

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5159 · function

```
void AInstancedFoliageActor::PostApplyLevelOffset(const FVector & InOffset,bool bWorldShift)
```

AST · строки 5159–5177

```
5161 Вызывает check(GIsEditor)
5162 Перебор — for (auto& Pair : FoliageInfos)
5164   Объявляет — FFoliageInfo& Info = *Pair.Value;
5166   Вызывает InstanceBaseCache.UpdateInstanceBaseCachedTransforms()
5168   Вызывает Info.InstanceHash->Empty()
5169   Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Info.Instances.Num(); InstanceIdx++)
5171     Объявляет — FFoliageInstance& Instance = Info.Instances[InstanceIdx];
5172     Обновляет Instance.Location операцией += с InOffset
5174     Вызывает Info.InstanceHash->InsertInstance(Instance.Location, InstanceIdx)
```

<a id="sym-1429321"></a>

## AInstancedFoliageActor::CleanupDeletedFoliageType

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5180 · function

```
void AInstancedFoliageActor::CleanupDeletedFoliageType()
```

AST · строки 5180–5201

```
5182 Цикл — for (auto It = FoliageInfos.CreateIterator(); It; ++It)
5184   Если (It->Key == nullptr)
5186     Объявляет — FFoliageInfo& Info = *It->Value;
5187     Объявляет — TArray<int32> InstancesToRemove;
5188     Цикл — for (int32 InstanceIdx = 0; InstanceIdx < Info.Instances.Num(); InstanceIdx++)
5190       Вызывает InstancesToRemove.Add(InstanceIdx)
5193     Если (InstancesToRemove.Num())
5195       Вызывает Info.RemoveInstances(InstancesToRemove, true)
5198     Вызывает It.RemoveCurrent()
```

<a id="sym-1429322"></a>

## AInstancedFoliageActor::AddReferencedObjects

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5208 · function

```
void AInstancedFoliageActor::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 5208–5221

```
5210 Объявляет — AInstancedFoliageActor* This = CastChecked<AInstancedFoliageActor>(InThis);
5212 Перебор — for (auto& Pair : This->FoliageInfos)
5214   Вызывает Collector.AddReferencedObject(Pair.Key, This)
5215   Объявляет — FFoliageInfo& Info = *Pair.Value;
5217   Вызывает Info.AddReferencedObjects(This, Collector)
5220 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-1429323"></a>

## AInstancedFoliageActor::FoliageTrace

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5224 · function

```
bool AInstancedFoliageActor::FoliageTrace(const UWorld * InWorld,FHitResult & OutHit,const FDesiredFoliageInstance & DesiredInstance,FName InTraceTag,bool InbReturnFaceIndex,const FFoliageTraceFilterFunc & FilterFunc,bool bAverageNormal)
```

AST · строки 5224–5430

```
5226 Вызывает SCOPE_CYCLE_COUNTER(STAT_FoliageTrace)
5228 Объявляет — FCollisionQueryParams QueryParams(InTraceTag, SCENE_QUERY_STAT_ONLY(IFA_FoliageTrace), true);
5229 Записывает в QueryParams.bReturnFaceIndex значение InbReturnFaceIndex
5234 Объявляет — const FVector Dir = (DesiredInstance.EndTrace - DesiredInstance.StartTrace).GetSafeNormal();
5235 Объявляет — const FVector StartTrace = DesiredInstance.StartTrace - (Dir * DesiredInstance.TraceRadius);
5237 Объявляет — TArray<FHitResult> Hits;
5238 Объявляет — FCollisionShape SphereShape;
5239 Вызывает SphereShape.SetSphere(DesiredInstance.TraceRadius)
5240 Вызывает InWorld->SweepMultiByObjectType(Hits, StartTrace, DesiredInstance.EndTrace, FQuat::Identity, FCollisionObjectQueryParams(ECC_WorldStatic), SphereShape, QueryParams)
5241 Объявляет — auto ValidateHit = [&DesiredInstance, &FilterFunc](const FHitResult& Hit, FHitResult& OutHit, bool& bOutDiscardHit, bool& bOutInsideProceduralVolumeOrArentUsingOne) { bOutDiscardHit = false; bOutInsideProceduralVolumeOrArentUsingOne = false; const FActorInstanceHandle& HitObjectHandle = Hit.HitObjectHandle; // don't place procedural foliage inside an AProceduralFoliageBlockingVolume
		// this test is first because two of the tests below would otherwise cause the trace to ignore AProceduralFoliageBlockingVolume
		if (DesiredInstance.PlacementMode == EFoliagePlacementMode::Procedural)
		{
			if (const AProceduralFoliageBlockingVolume* ProceduralFoliageBlockingVolume = HitObjectHandle.FetchActor<AProceduralFoliageBlockingVolume>())
			{
				const AProceduralFoliageVolume* ProceduralFoliageVolume = ProceduralFoliageBlockingVolume->ProceduralFoliageVolume;
				if (ProceduralFoliageVolume == nullptr || ProceduralFoliageVolume->ProceduralComponent == nullptr || ProceduralFoliageVolume->ProceduralComponent->GetProceduralGuid() == DesiredInstance.ProceduralGuid)
				{
					if (!ProceduralFoliageBlockingVolume->DensityFalloff.bUseFalloffCurve)
					{
						return false;
					}
					else if (UBrushComponent* Brush = ProceduralFoliageBlockingVolume->GetBrushComponent())
					{
						FBox ActorVolumeBounds = Brush->Bounds.GetBox();
						FVector2D ActorVolumeLocation = FVector2D(ActorVolumeBounds.GetCenter());
						const FVector::FReal ActorVolumeMaxExtent = FVector2D(ActorVolumeBounds.GetExtent()).GetMax();

						const FVector2D Origin(ProceduralFoliageBlockingVolume->GetActorTransform().GetLocation());
						if (ProceduralFoliageBlockingVolume->DensityFalloff.IsInstanceFiltered(FVector2D(Hit.ImpactPoint), ActorVolumeLocation, ActorVolumeMaxExtent))
						{
							return false;
						}
					}
				}
			}
			else if (HitObjectHandle.IsValid() && HitObjectHandle.DoesRepresentClass(AProceduralFoliageVolume::StaticClass())) //we never want to collide with our spawning volume
			{
				bOutDiscardHit = true;
				return true;
			}
		}

		const UPrimitiveComponent* HitComponent = Hit.GetComponent();
		
		if (HitComponent)
		{
			// In the editor traces can hit "No Collision" type actors, so ugh. (ignore these)
			if (!HitComponent->IsQueryCollisionEnabled() || HitComponent->GetCollisionResponseToChannel(ECC_WorldStatic) != ECR_Block)
			{
				bOutDiscardHit = true;
				return true;
			}

			// Don't place foliage on invisible walls / triggers / volumes if (HitComponent->IsA<UBrushComponent>()) { bOutDiscardHit = true; return true; } } // Don't place foliage on itself
		const AActor* HitActor = Hit.HitObjectHandle.FetchActor();
		const AInstancedFoliageActor* IFA = Cast<AInstancedFoliageActor>(HitActor);

		if (HitActor)
		{
			check(HitComponent);

			// Don't place foliage on hidden actors. if (HitActor->IsTemporarilyHiddenInEditor()) { bOutDiscardHit = true; return true; } // Don't place foliage on itself.
			if (!IFA && FFoliageHelper::IsOwnedByFoliage(HitActor))
			{
				IFA = HitActor->GetLevel()->InstancedFoliageActor.Get();
				if (IFA == nullptr)
				{
					bOutDiscardHit = true;
					return true;
				}

				if (const FFoliageInfo* FoundMeshInfo = IFA->FindInfo(DesiredInstance.FoliageType))
				{
					if (FoundMeshInfo->Implementation->IsOwnedComponent(HitComponent))
					{
						bOutDiscardHit = true;
						return true;
					}
				}
			}
		}

		if (FilterFunc && FilterFunc(HitComponent) == false)
		{
			// supplied filter does not like this component, so keep iterating
			bOutDiscardHit = true;
			return true;
		}

		bOutInsideProceduralVolumeOrArentUsingOne = true;
		if (DesiredInstance.PlacementMode == EFoliagePlacementMode::Procedural && DesiredInstance.ProceduralVolumeBodyInstance)
		{
			// We have a procedural volume, so lets make sure we are inside it.
			bOutInsideProceduralVolumeOrArentUsingOne = DesiredInstance.ProceduralVolumeBodyInstance->OverlapTest(Hit.ImpactPoint, FQuat::Identity, FCollisionShape::MakeSphere(1.f));	//make sphere of 1cm radius to test if we're in the procedural volume } OutHit = Hit; // When placing foliage on other foliage, we need to return the base component of the other foliage, not the foliage component, so that it moves correctly if (IFA) { for (auto& Pair : IFA->FoliageInfos) { const FFoliageInfo& Info = *Pair.Value; int32 InstanceIndex = Info.Implementation->GetInstanceIndexFrom(HitComponent, Hit.Item); if (InstanceIndex != INDEX_NONE) { OutHit.Component = CastChecked<UPrimitiveComponent>(IFA->InstanceBaseCache.GetInstanceBasePtr(Info.Instances[InstanceIndex].BaseId).Get(), ECastCheckedType::NullAllowed); break; } } // The foliage we are snapping on doesn't have a valid base if (!OutHit.Component.IsValid()) { bOutDiscardHit = true; } } return true; };
5376 Перебор — for (const FHitResult& Hit : Hits)
5378   Объявляет — bool bOutDiscardHit = false;
5379   Объявляет — bool bOutInsideProceduralVolumeOrArentUsingOne = false;
5380   Если (!ValidateHit(Hit, OutHit, bOutDiscardHit, bOutInsideProceduralVolumeOrArentUsingOne))
5382     Возвращает false
5385   Если (bOutDiscardHit)
5387     Переходит к следующей итерации — continue;
5390   Если (bAverageNormal && DesiredInstance.FoliageType && DesiredInstance.FoliageType->AverageNormal)
5392     Объявляет — int32 PointSeed = FFoliagePlacementUtil::GetRandomSeedForPosition(FVector2D(Hit.Location));
5393     Объявляет — FRandomStream LocalRandomStream(PointSeed);
5394     Объявляет — TArray<FHitResult> NormalHits;
5395     Объявляет — FVector CumulativeNormal = OutHit.ImpactNormal;
5396     Объявляет — FHitResult OutNormalHit;
5397     Объявляет — bool bSingleComponent = DesiredInstance.FoliageType->AverageNormalSingleComponent;
5398     Цикл — for (int32 i = 0; i < DesiredInstance.FoliageType->AverageNormalSampleCount; ++i)
5400       Объявляет — const FVector::FReal Angle = LocalRandomStream.FRandRange(0, PI * 2.f);
5401       Объявляет — const FVector::FReal SqrtRadius = FMath::Sqrt(LocalRandomStream.FRand()) * DesiredInstance.FoliageType->LowBoundOriginRadius.Z;
5402       Объявляет — FVector Offset(SqrtRadius * FMath::Cos(Angle), SqrtRadius* FMath::Sin(Angle), 0.f);
5403       Вызывает NormalHits.Reset()
5404       Если (InWorld->LineTraceMultiByObjectType(NormalHits, StartTrace + Offset, DesiredInstance.EndTrace + Offset, FCollisionObjectQueryParams(ECC_WorldStatic), QueryParams))
5406         Перебор — for (const FHitResult& NormalHit : NormalHits)
5408           Объявляет — bool bOutDiscardNormalHit = false;
5409           Объявляет — bool bIgnoredParam = false;
5411           Если (ValidateHit(NormalHit, OutNormalHit, bOutDiscardNormalHit, bIgnoredParam))
5413             Если (!bOutDiscardNormalHit && (!bSingleComponent || OutNormalHit.Component == OutHit.Component))
5415               Обновляет CumulativeNormal операцией += с OutNormalHit.ImpactNormal
5416               Выходит из ближайшего цикла или switch — break;
5423     Записывает в OutHit.ImpactNormal значение CumulativeNormal.GetSafeNormal()
5426   Возвращает bOutInsideProceduralVolumeOrArentUsingOne
5429 Возвращает false
```

<a id="sym-1429324"></a>

## AInstancedFoliageActor::FoliageTrace::__anon902e9e490e02

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5242 · function

```
AInstancedFoliageActor::FoliageTrace::__anon902e9e490e02(const FHitResult& Hit, FHitResult& OutHit, bool& bOutDiscardHit, bool& bOutInsideProceduralVolumeOrArentUsingOne)
```

Лямбда AST · строки 5242–5374

```
5241 Захват лямбды — [&DesiredInstance, &FilterFunc]
5243 Записывает в bOutDiscardHit значение false
5244 Записывает в bOutInsideProceduralVolumeOrArentUsingOne значение false
5245 Объявляет — const FActorInstanceHandle& HitObjectHandle = Hit.HitObjectHandle;
5249 Если (DesiredInstance.PlacementMode == EFoliagePlacementMode::Procedural)
5251   Если (const AProceduralFoliageBlockingVolume* ProceduralFoliageBlockingVolume = HitObjectHandle.FetchActor<AProceduralFoliageBlockingVolume>())
5253     Объявляет — const AProceduralFoliageVolume* ProceduralFoliageVolume = ProceduralFoliageBlockingVolume->ProceduralFoliageVolume;
5254     Если (ProceduralFoliageVolume == nullptr || ProceduralFoliageVolume->ProceduralComponent == nullptr || ProceduralFoliageVolume->ProceduralComponent->GetProceduralGuid() == DesiredInstance.ProceduralGuid)
5256       Если (!ProceduralFoliageBlockingVolume->DensityFalloff.bUseFalloffCurve)
5258         Возвращает false
5260       Иначе
5260         Если (UBrushComponent* Brush = ProceduralFoliageBlockingVolume->GetBrushComponent())
5262           Объявляет — FBox ActorVolumeBounds = Brush->Bounds.GetBox();
5263           Объявляет — FVector2D ActorVolumeLocation = FVector2D(ActorVolumeBounds.GetCenter());
5264           Объявляет — const FVector::FReal ActorVolumeMaxExtent = FVector2D(ActorVolumeBounds.GetExtent()).GetMax();
5266           Объявляет — const FVector2D Origin(ProceduralFoliageBlockingVolume->GetActorTransform().GetLocation());
5267           Если (ProceduralFoliageBlockingVolume->DensityFalloff.IsInstanceFiltered(FVector2D(Hit.ImpactPoint), ActorVolumeLocation, ActorVolumeMaxExtent))
5269             Возвращает false
5274   Иначе
5274     Если (HitObjectHandle.IsValid() && HitObjectHandle.DoesRepresentClass(AProceduralFoliageVolume::StaticClass()))
5276       Записывает в bOutDiscardHit значение true
5277       Возвращает true
5281 Объявляет — const UPrimitiveComponent* HitComponent = Hit.GetComponent();
5283 Если (HitComponent)
5286   Если (!HitComponent->IsQueryCollisionEnabled() || HitComponent->GetCollisionResponseToChannel(ECC_WorldStatic) != ECR_Block)
5288     Записывает в bOutDiscardHit значение true
5289     Возвращает true
5293   Если (HitComponent->IsA<UBrushComponent>())
5295     Записывает в bOutDiscardHit значение true
5296     Возвращает true
5301 Объявляет — const AActor* HitActor = Hit.HitObjectHandle.FetchActor();
5302 Объявляет — const AInstancedFoliageActor* IFA = Cast<AInstancedFoliageActor>(HitActor);
5304 Если (HitActor)
5306   Вызывает check(HitComponent)
5309   Если (HitActor->IsTemporarilyHiddenInEditor())
5311     Записывает в bOutDiscardHit значение true
5312     Возвращает true
5316   Если (!IFA && FFoliageHelper::IsOwnedByFoliage(HitActor))
5318     Записывает в IFA значение HitActor->GetLevel()->InstancedFoliageActor.Get()
5319     Если (IFA == nullptr)
5321       Записывает в bOutDiscardHit значение true
5322       Возвращает true
5325     Если (const FFoliageInfo* FoundMeshInfo = IFA->FindInfo(DesiredInstance.FoliageType))
5327       Если (FoundMeshInfo->Implementation->IsOwnedComponent(HitComponent))
5329         Записывает в bOutDiscardHit значение true
5330         Возвращает true
5336 Если (FilterFunc && FilterFunc(HitComponent) == false)
5339   Записывает в bOutDiscardHit значение true
5340   Возвращает true
5343 Записывает в bOutInsideProceduralVolumeOrArentUsingOne значение true
5344 Если (DesiredInstance.PlacementMode == EFoliagePlacementMode::Procedural && DesiredInstance.ProceduralVolumeBodyInstance)
5347   Записывает в bOutInsideProceduralVolumeOrArentUsingOne значение DesiredInstance.ProceduralVolumeBodyInstance->OverlapTest(Hit.ImpactPoint, FQuat::Identity, FCollisionShape::MakeSphere(1.f))
5350 Записывает в OutHit значение Hit
5353 Если (IFA)
5355   Перебор — for (auto& Pair : IFA->FoliageInfos)
5357     Объявляет — const FFoliageInfo& Info = *Pair.Value;
5358     Объявляет — int32 InstanceIndex = Info.Implementation->GetInstanceIndexFrom(HitComponent, Hit.Item);
5359     Если (InstanceIndex != INDEX_NONE)
5361       Записывает в OutHit.Component значение CastChecked<UPrimitiveComponent>(IFA->InstanceBaseCache.GetInstanceBasePtr(Info.Instances[InstanceIndex].BaseId).Get(), ECastCheckedType::NullAllowed)
5362       Выходит из ближайшего цикла или switch — break;
5367   Если (!OutHit.Component.IsValid())
5369     Записывает в bOutDiscardHit значение true
5373 Возвращает true
```

<a id="sym-1429325"></a>

## AInstancedFoliageActor::CheckCollisionWithWorld

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5432 · function

```
bool AInstancedFoliageActor::CheckCollisionWithWorld(const UWorld * InWorld,const UFoliageType * Settings,const FFoliageInstance & Inst,const FVector & HitNormal,const FVector & HitLocation,UPrimitiveComponent * HitComponent)
```

AST · строки 5432–5495

```
5434 Если (!Settings->CollisionWithWorld)
5436   Возвращает true
5439 Объявляет — FTransform OriginalTransform = Inst.GetInstanceWorldTransform();
5440 Вызывает OriginalTransform.SetRotation(FQuat::Identity)
5442 Объявляет — FMatrix InstTransformNoRotation = OriginalTransform.ToMatrixWithScale();
5443 Записывает в OriginalTransform значение Inst.GetInstanceWorldTransform()
5446 Объявляет — const int32 SamplePositionCount = 4;
5448 Объявляет — FVector LocalSamplePos[SamplePositionCount] = { FVector(Settings->LowBoundOriginRadius.Z, 0, 0), FVector(-Settings->LowBoundOriginRadius.Z, 0, 0), FVector(0, Settings->LowBoundOriginRadius.Z, 0), FVector(0, -Settings->LowBoundOriginRadius.Z, 0) };
5455 Цикл — for (uint32 i = 0; i < SamplePositionCount; ++i)
5457   Объявляет — FVector SamplePos = InstTransformNoRotation.TransformPosition(Settings->LowBoundOriginRadius + LocalSamplePos[i]);
5458   Объявляет — FVector::FReal WorldRadius = (Settings->LowBoundOriginRadius.Z + Settings->LowBoundOriginRadius.Z)*FMath::Max(Inst.DrawScale3D.X, Inst.DrawScale3D.Y);
5459   Объявляет — FVector NormalVector = Settings->AlignToNormal ? HitNormal : OriginalTransform.GetRotation().GetUpVector();
5465   Объявляет — FHitResult Hit;
5466   Если (AInstancedFoliageActor::FoliageTrace(InWorld, Hit, FDesiredFoliageInstance(SamplePos, SamplePos - NormalVector*WorldRadius, Settings)))
5468     Объявляет — FVector LocalHit = OriginalTransform.InverseTransformPosition(Hit.Location);
5470     Если (LocalHit.Z - Inst.ZOffset < Settings->LowBoundOriginRadius.Z && Hit.Component.Get() == HitComponent)
5473       Переходит к следующей итерации — continue;
5479   Возвращает false
5483 Объявляет — FBoxSphereBounds LocalBound(Settings->MeshBounds.GetBox());
5484 Объявляет — FBoxSphereBounds WorldBound = LocalBound.TransformBy(OriginalTransform);
5486 Объявляет — static FName NAME_FoliageCollisionWithWorld = FName("FoliageCollisionWithWorld");
5487 Если (InWorld->OverlapBlockingTestByChannel(WorldBound.Origin, FQuat(Inst.Rotation), ECC_WorldStatic, FCollisionShape::MakeBox(LocalBound.BoxExtent * (FVector)Inst.DrawScale3D * Settings->CollisionScale), FCollisionQueryParams(NAME_FoliageCollisionWithWorld, false, HitComponent != nullptr ? HitComponent->GetOwner() : nullptr)))
5489   Возвращает false
5494 Возвращает true
```

<a id="sym-1429326"></a>

## FPotentialInstance::FPotentialInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5497 · function

```
FPotentialInstance::FPotentialInstance(FVector InHitLocation,FVector InHitNormal,UPrimitiveComponent * InHitComponent,float InHitWeight,const FDesiredFoliageInstance & InDesiredInstance)
```

AST · строки 5497–5504

```
5498 Инициализирует — : HitLocation(InHitLocation) , HitNormal(InHitNormal) , HitComponent(InHitComponent) , HitWeight(InHitWeight) , DesiredInstance(InDesiredInstance)
5503 Пустое тело функции.
```

<a id="sym-1429327"></a>

## FPotentialInstance::PlaceInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5506 · function

```
bool FPotentialInstance::PlaceInstance(const UWorld * InWorld,const UFoliageType * Settings,FFoliageInstance & Inst,bool bSkipCollision)
```

AST · строки 5506–5568

```
5508 Если (DesiredInstance.PlacementMode != EFoliagePlacementMode::Procedural)
5510   Записывает в Inst.DrawScale3D значение Settings->GetRandomScale()
5511   Записывает в Inst.ZOffset значение Settings->ZOffset.Interpolate(FMath::FRand())
5513 Иначе
5516   Записывает в Inst.DrawScale3D значение FVector3f(Settings->GetScaleForAge(DesiredInstance.Age))
5519   Объявляет — FRandomStream LocalRandomStream(FFoliagePlacementUtil::GetRandomSeedForPosition(FVector2D(Inst.Location)));
5520   Записывает в Inst.ZOffset значение Settings->ZOffset.Interpolate(LocalRandomStream.FRand())
5523 Записывает в Inst.Location значение HitLocation
5525 Если (DesiredInstance.PlacementMode != EFoliagePlacementMode::Procedural)
5528   Записывает в Inst.Rotation значение FRotator(FMath::FRand() * Settings->RandomPitchAngle, 0.f, 0.f)
5530   Если (Settings->RandomYaw)
5532     Записывает в Inst.Rotation.Yaw значение FMath::FRand() * 360.f
5534   Иначе
5536     Обновляет Inst.Flags операцией |= с FOLIAGE_NoRandomYaw
5539 Иначе
5541   Записывает в Inst.Rotation значение DesiredInstance.Rotation.Rotator()
5542   Обновляет Inst.Flags операцией |= с FOLIAGE_NoRandomYaw
5546 Если (Settings->AlignToNormal)
5548   Вызывает Inst.AlignToNormal(HitNormal, Settings->AlignMaxAngle)
5552 Если (FMath::Abs(Inst.ZOffset) > KINDA_SMALL_NUMBER)
5554   Записывает в Inst.Location значение Inst.GetInstanceWorldTransform().TransformPosition(FVector(0, 0, Inst.ZOffset))
5557 Объявляет — UModelComponent* ModelComponent = Cast<UModelComponent>(HitComponent);
5558 Если (ModelComponent)
5560   Объявляет — ABrush* BrushActor = ModelComponent->GetModel()->FindBrush((FVector3f)HitLocation);
5561   Если (BrushActor)
5563     Записывает в HitComponent значение BrushActor->GetBrushComponent()
5567 Возвращает bSkipCollision || AInstancedFoliageActor::CheckCollisionWithWorld(InWorld, Settings, Inst, HitNormal, HitLocation, HitComponent)
```

<a id="sym-1429328"></a>

## AInstancedFoliageActor::InternalTakeRadialDamage

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5571 · function

```
float AInstancedFoliageActor::InternalTakeRadialDamage(float Damage,struct FRadialDamageEvent const & RadialDamageEvent,class AController * EventInstigator,AActor * DamageCauser)
```

AST · строки 5571–5575

```
5574 Возвращает Damage
```

<a id="sym-1429329"></a>

## AInstancedFoliageActor::CanEditFoliageInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5578 · function

```
bool AInstancedFoliageActor::CanEditFoliageInstance(const FFoliageInstanceId & InstanceId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5578–5581

```
5580 Возвращает true
```

<a id="sym-1429330"></a>

## AInstancedFoliageActor::CanMoveFoliageInstance

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5583 · function

```
bool AInstancedFoliageActor::CanMoveFoliageInstance(const FFoliageInstanceId & InstanceId,const ETypedElementWorldType WorldType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5583–5586

```
5585 Возвращает true
```

<a id="sym-1429331"></a>

## AInstancedFoliageActor::GetFoliageInstanceTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5588 · function

```
bool AInstancedFoliageActor::GetFoliageInstanceTransform(const FFoliageInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 5588–5597

```
5590 Объявляет — const FFoliageInstance& FoliageInstance = InstanceId.GetInstanceChecked();
5591 Записывает в OutInstanceTransform значение FoliageInstance.GetInstanceWorldTransform()
5592 Если (!bWorldSpace)
5594   Записывает в OutInstanceTransform значение OutInstanceTransform.GetRelativeTransform(GetActorTransform())
5596 Возвращает true
```

<a id="sym-1429332"></a>

## AInstancedFoliageActor::SetFoliageInstanceTransform

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5599 · function

```
bool AInstancedFoliageActor::SetFoliageInstanceTransform(const FFoliageInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace,bool bTeleport)
```

AST · строки 5599–5620

```
5601 Вызывает Modify()
5603 Объявляет — const bool bNeedsLocalMove = !InstanceId.Info->MovingInstances.Contains(InstanceId.Index);
5604 Если (bNeedsLocalMove)
5606   Вызывает HandleFoliageInstancePreMove(InstanceId)
5609 Объявляет — FTransform WorldTransform = bWorldSpace ? InstanceTransform : InstanceTransform * GetActorTransform();
5610 Объявляет — FFoliageInstance& FoliageInstance = InstanceId.GetInstanceChecked();
5611 Вызывает FoliageInstance.SetInstanceWorldTransform(WorldTransform)
5612 Вызывает InstanceId.Info->SetInstanceWorldTransform(InstanceId.Index, WorldTransform, bTeleport)
5614 Если (bNeedsLocalMove)
5616   Вызывает HandleFoliageInstancePostMove(InstanceId)
5619 Возвращает true
```

<a id="sym-1429333"></a>

## AInstancedFoliageActor::NotifyFoliageInstanceMovementStarted

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5622 · function

```
void AInstancedFoliageActor::NotifyFoliageInstanceMovementStarted(const FFoliageInstanceId & InstanceId)
```

Передаёт управление HandleFoliageInstancePreMove с аргументами InstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 5622–5625

```
5624 Вызывает HandleFoliageInstancePreMove(InstanceId)
```

<a id="sym-1429334"></a>

## AInstancedFoliageActor::NotifyFoliageInstanceMovementOngoing

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5627 · function

```
void AInstancedFoliageActor::NotifyFoliageInstanceMovementOngoing(const FFoliageInstanceId & InstanceId)
```

AST · строки 5627–5631

```
5629 Вызывает InstanceId.Info->PostMoveInstances(MakeArrayView(&InstanceId.Index, 1), /*bFinished*/false)
5630 Вызывает InstanceId.Info->PreMoveInstances(MakeArrayView(&InstanceId.Index, 1))
```

<a id="sym-1429335"></a>

## AInstancedFoliageActor::NotifyFoliageInstanceMovementEnded

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5633 · function

```
void AInstancedFoliageActor::NotifyFoliageInstanceMovementEnded(const FFoliageInstanceId & InstanceId)
```

Передаёт управление HandleFoliageInstancePostMove с аргументами InstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 5633–5636

```
5635 Вызывает HandleFoliageInstancePostMove(InstanceId)
```

<a id="sym-1429336"></a>

## AInstancedFoliageActor::NotifyFoliageInstanceSelectionChanged

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5638 · function

```
void AInstancedFoliageActor::NotifyFoliageInstanceSelectionChanged(const FFoliageInstanceId & InstanceId,const bool bIsSelected)
```

AST · строки 5638–5641

```
5640 Вызывает InstanceId.Info->SelectInstances(bIsSelected, MakeArrayView(&InstanceId.Index, 1))
```

<a id="sym-1429337"></a>

## AInstancedFoliageActor::DeleteFoliageInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5643 · function

```
bool AInstancedFoliageActor::DeleteFoliageInstances(TArrayView<const FFoliageInstanceId> InstanceIds)
```

AST · строки 5643–5661

```
5645 Объявляет — TMap<FFoliageInfo*, TArray<int32>> FoliageInfoToIndices;
5646 Перебор — for (const FFoliageInstanceId& InstanceId : InstanceIds)
5648   Объявляет — TArray<int32>& FoliageInstanceIndices = FoliageInfoToIndices.FindOrAdd(InstanceId.Info);
5649   Вызывает FoliageInstanceIndices.Add(InstanceId.Index)
5652 Перебор — for (const TPair<FFoliageInfo*, TArray<int32>>& FoliageInfoPair : FoliageInfoToIndices)
5654   Объявляет — FFoliageInfo* FoliageInfo = FoliageInfoPair.Key;
5655   Объявляет — const TArray<int32>& FoliageInstanceIndices = FoliageInfoPair.Value;
5657   Вызывает FoliageInfo->RemoveInstances(FoliageInstanceIndices, /*bRebuildFoliageTree*/true)
5660 Возвращает true
```

<a id="sym-1429338"></a>

## AInstancedFoliageActor::DuplicateFoliageInstances

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5663 · function

```
bool AInstancedFoliageActor::DuplicateFoliageInstances(TArrayView<const FFoliageInstanceId> InstanceIds,TArray<FFoliageInstanceId> & OutNewInstanceIds)
```

AST · строки 5663–5700

```
5665 Операция — struct FDuplicateFoliageInstanceData { UFoliageType* FoliageType = nullptr; TArray<int32> InstanceIndices; }
5671 Объявляет — TMap<FFoliageInfo*, FDuplicateFoliageInstanceData> FoliageInfoToDuplicationData;
5672 Перебор — for (const FFoliageInstanceId& InstanceId : InstanceIds)
5674   Объявляет — UFoliageType* FoliageType = GetFoliageTypeForInfo(InstanceId.Info);
5675   Вызывает check(FoliageType)
5677   Объявляет — FDuplicateFoliageInstanceData& DuplicationData = FoliageInfoToDuplicationData.FindOrAdd(InstanceId.Info);
5678   Записывает в DuplicationData.FoliageType значение FoliageType
5679   Вызывает DuplicationData.InstanceIndices.Add(InstanceId.Index)
5682 Вызывает OutNewInstanceIds.Reset(InstanceIds.Num())
5683 Перебор — for (const TPair<FFoliageInfo*, FDuplicateFoliageInstanceData>& FoliageInfoPair : FoliageInfoToDuplicationData)
5685   Объявляет — FFoliageInfo* FoliageInfo = FoliageInfoPair.Key;
5686   Объявляет — const FDuplicateFoliageInstanceData& DuplicationData = FoliageInfoPair.Value;
5688   Объявляет — const int32 PrevNumInstances = FoliageInfo->Instances.Num();
5689   Вызывает FoliageInfo->DuplicateInstances(DuplicationData.FoliageType, DuplicationData.InstanceIndices)
5690   Вызывает check(FoliageInfo->Instances.Num() == PrevNumInstances + DuplicationData.InstanceIndices.Num())
5692   Вызывает OutNewInstanceIds.Reserve(OutNewInstanceIds.Num() + DuplicationData.InstanceIndices.Num())
5693   Цикл — for (int32 InstanceIndex = PrevNumInstances; InstanceIndex < FoliageInfo->Instances.Num(); ++InstanceIndex)
5695     Вызывает OutNewInstanceIds.Add(FFoliageInstanceId{ FoliageInfo, InstanceIndex })
5699 Возвращает true
```

<a id="sym-1429339"></a>

## AInstancedFoliageActor::HandleFoliageInstancePreMove

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5702 · function

```
void AInstancedFoliageActor::HandleFoliageInstancePreMove(const FFoliageInstanceId & InstanceId)
```

AST · строки 5702–5705

```
5704 Вызывает InstanceId.Info->PreMoveInstances(MakeArrayView(&InstanceId.Index, 1))
```

<a id="sym-1429340"></a>

## AInstancedFoliageActor::HandleFoliageInstancePostMove

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5707 · function

```
void AInstancedFoliageActor::HandleFoliageInstancePostMove(const FFoliageInstanceId & InstanceId)
```

AST · строки 5707–5761

```
5709 Вызывает InstanceId.Info->PostMoveInstances(MakeArrayView(&InstanceId.Index, 1), /*bFinished*/true)
5714 Объявляет — FScopedActorEditorContextFromActor Context(this);
5715 Объявляет — const FFoliageInstance& FoliageInstance = InstanceId.GetInstanceChecked();
5716 Объявляет — AInstancedFoliageActor* TargetIFA = AInstancedFoliageActor::Get(GetWorld(), /*bCreateIfNone*/true, GetLevel(), FoliageInstance.Location);
5717 Если (TargetIFA != this)
5721   Объявляет — TArray<FSMInstanceId> NewSMInstanceIds;
5722   Если (TargetIFA)
5724     Вызывает TargetIFA->Modify()
5726     Объявляет — UFoliageType* FoliageType = GetFoliageTypeForInfo(InstanceId.Info);
5727     Вызывает check(FoliageType)
5729     Объявляет — FFoliageInfo* NewFoliageInfo = nullptr;
5730     Объявляет — UFoliageType* NewFoliageType = TargetIFA->AddFoliageType(FoliageType, &NewFoliageInfo);
5732     Вызывает NewFoliageInfo->AddInstance(NewFoliageType, FoliageInstance, GetBaseComponentFromBaseId(FoliageInstance.BaseId))
5733     Вызывает NewFoliageInfo->Refresh(true, true)
5735     Вызывает NewFoliageInfo->ForEachSMInstance(NewFoliageInfo->Instances.Num() - 1, [&NewSMInstanceIds](FSMInstanceId NewSMInstanceId) { NewSMInstanceIds.Add(NewSMInstanceId); return true; })
5744   Объявляет — TMap<FSMInstanceId, FSMInstanceId> ReplacementSMInstanceIds;
5746   Объявляет — int32 SMInstanceIdIndex = 0;
5747   Вызывает InstanceId.Info->ForEachSMInstance(InstanceId.Index, [&NewSMInstanceIds, &ReplacementSMInstanceIds, &SMInstanceIdIndex](FSMInstanceId OldSMInstanceId) { ReplacementSMInstanceIds.Add(OldSMInstanceId, NewSMInstanceIds.IsValidIndex(SMInstanceIdIndex) ? NewSMInstanceIds[SMInstanceIdIndex] : FSMInstanceId()); ++SMInstanceIdIndex; return true; })
5754   Вызывает UEngineElementsLibrary::ReplaceEditorSMInstanceElementHandles(ReplacementSMInstanceIds)
5758   Вызывает InstanceId.Info->RemoveInstances(MakeArrayView(&InstanceId.Index, 1), /*bRebuildFoliageTree*/true)
```

<a id="sym-1429341"></a>

## AInstancedFoliageActor::HandleFoliageInstancePostMove::__anon902e9e490f02

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5736 · function

```
AInstancedFoliageActor::HandleFoliageInstancePostMove::__anon902e9e490f02(FSMInstanceId NewSMInstanceId)
```

Лямбда AST · строки 5736–5739

```
5735 Захват лямбды — [&NewSMInstanceIds]
5737 Вызывает NewSMInstanceIds.Add(NewSMInstanceId)
5738 Возвращает true
```

<a id="sym-1429342"></a>

## AInstancedFoliageActor::HandleFoliageInstancePostMove::__anon902e9e491002

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5748 · function

```
AInstancedFoliageActor::HandleFoliageInstancePostMove::__anon902e9e491002(FSMInstanceId OldSMInstanceId)
```

Лямбда AST · строки 5748–5752

```
5747 Захват лямбды — [&NewSMInstanceIds, &ReplacementSMInstanceIds, &SMInstanceIdIndex]
5749 Вызывает ReplacementSMInstanceIds.Add(OldSMInstanceId, NewSMInstanceIds.IsValidIndex(SMInstanceIdIndex) ? NewSMInstanceIds[SMInstanceIdIndex] : FSMInstanceId())
5750 Операция — ++SMInstanceIdIndex
5751 Возвращает true
```

<a id="sym-1429343"></a>

## AInstancedFoliageActor::GetFoliageTypeForInfo

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5763 · function

```
UFoliageType * AInstancedFoliageActor::GetFoliageTypeForInfo(const FFoliageInfo * FoliageInfo) const
```

AST · строки 5763–5773

```
5765 Перебор — for (auto& Pair : FoliageInfos)
5767   Если (&Pair.Value.Get() == FoliageInfo)
5769     Возвращает Pair.Key
5772 Возвращает nullptr
```

<a id="sym-1429344"></a>

## AInstancedFoliageActor::GetSMInstanceManager

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5776 · function

```
ISMInstanceManager * AInstancedFoliageActor::GetSMInstanceManager(const FSMInstanceId & InstanceId)
```

AST · строки 5776–5794

```
5778 Если (!GIsEditor || !FoliageElementUtil::FoliageInstanceElementsEnabled())
5780   Возвращает nullptr
5783 Ветка препроцессора — #if WITH_EDITOR
5784   Перебор — for (auto& Pair : FoliageInfos)
5786     Если (Pair.Value->Type == EFoliageImplType::StaticMesh && Pair.Value->Implementation->IsOwnedComponent(InstanceId.ISMComponent))
5788       Возвращает static_cast<FFoliageStaticMesh*>(Pair.Value->Implementation.Get())
5793 Возвращает Super::GetSMInstanceManager(InstanceId)
```

<a id="sym-1429345"></a>

## UFoliageInstancedStaticMeshComponent::UFoliageInstancedStaticMeshComponent

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5796 · function

```
UFoliageInstancedStaticMeshComponent::UFoliageInstancedStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5796–5810

```
5797 Инициализирует — : Super(ObjectInitializer) , bEnableDiscardOnLoad(false)
5805 Записывает в bUseTranslatedInstanceSpace значение true
5807 Записывает в bEnableAutoLODGeneration значение false
5809 Записывает в ViewRelevanceType значение EHISMViewRelevanceType::Foliage
```

<a id="sym-1429346"></a>

## UFoliageInstancedStaticMeshComponent::PreEditChange

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5813 · function

```
void UFoliageInstancedStaticMeshComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 5813–5823

```
5820 Вызывает SetFlags(RF_Transactional)
5821 Вызывает Super::PreEditChange(PropertyAboutToChange)
5822 Вызывает ClearFlags(RF_Transactional)
```

<a id="sym-1429347"></a>

## UFoliageInstancedStaticMeshComponent::ReceiveComponentDamage

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5826 · function

```
void UFoliageInstancedStaticMeshComponent::ReceiveComponentDamage(float DamageAmount,FDamageEvent const & DamageEvent,AController * EventInstigator,AActor * DamageCauser)
```

AST · строки 5826–5870

```
5828 Вызывает Super::ReceiveComponentDamage(DamageAmount, DamageEvent, EventInstigator, DamageCauser)
5830 Если (DamageAmount != 0.f)
5832   Объявляет — UDamageType const* const DamageTypeCDO = DamageEvent.DamageTypeClass ? DamageEvent.DamageTypeClass->GetDefaultObject<UDamageType>() : GetDefault<UDamageType>();
5833   Если (DamageEvent.IsOfType(FPointDamageEvent::ClassID))
5836     Объявляет — FPointDamageEvent* const PointDamageEvent = (FPointDamageEvent*)&DamageEvent;
5837     Если (PerInstanceSMData.IsValidIndex(PointDamageEvent->HitInfo.Item))
5839       Вызывает OnInstanceTakePointDamage.Broadcast(PointDamageEvent->HitInfo.Item, DamageAmount, EventInstigator, PointDamageEvent->HitInfo.ImpactPoint, PointDamageEvent->ShotDirection, DamageTypeCDO, DamageCauser)
5842   Иначе
5842     Если (DamageEvent.IsOfType(FRadialDamageEvent::ClassID))
5845       Объявляет — FRadialDamageEvent* const RadialDamageEvent = (FRadialDamageEvent*)&DamageEvent;
5847       Объявляет — float MaxRadius = RadialDamageEvent->Params.GetMaxRadius();
5848       Объявляет — TArray<int32> Instances = GetInstancesOverlappingSphere(RadialDamageEvent->Origin, MaxRadius, true);
5850       Если (Instances.Num())
5852         Объявляет — FVector LocalOrigin = GetComponentToWorld().Inverse().TransformPosition(RadialDamageEvent->Origin);
5853         Объявляет — FVector::FReal Scale = GetComponentScale().X;
5855         Объявляет — TArray<float> Damages;
5856         Вызывает Damages.Empty(Instances.Num())
5858         Перебор — for (int32 InstanceIndex : Instances)
5861           Объявляет — float DistanceFromOrigin = static_cast<float>((PerInstanceSMData[InstanceIndex].Transform.GetOrigin() - LocalOrigin).Size() * Scale);
5862           Вызывает Damages.Add(RadialDamageEvent->Params.GetDamageScale(DistanceFromOrigin))
5866         Вызывает OnInstanceTakeRadialDamage.Broadcast(Instances, Damages, EventInstigator, RadialDamageEvent->Origin, MaxRadius, DamageTypeCDO, DamageCauser)
```

<a id="sym-1429348"></a>

## UFoliageInstancedStaticMeshComponent::GetHiddenEditorViews

Source/Runtime/Foliage/Private/InstancedFoliage.cpp, строка 5874 · function

```
uint64 UFoliageInstancedStaticMeshComponent::GetHiddenEditorViews() const
```

AST · строки 5874–5877

```
5876 Возвращает FoliageHiddenEditorViews
```

<a id="sym-1429349"></a>

## UGrassInstancedStaticMeshComponent::UGrassInstancedStaticMeshComponent

Source/Runtime/Foliage/Private/InstancedGrass.cpp, строка 9 · function

```
UGrassInstancedStaticMeshComponent::UGrassInstancedStaticMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
9 Инициализирует — : Super(ObjectInitializer)
12 Записывает в ViewRelevanceType значение EHISMViewRelevanceType::Grass
14 Вызывает PrimitiveInstanceDataManager.SetMode(FPrimitiveInstanceDataManager::EMode::ExternalLegacyData)
```

<a id="sym-1429350"></a>

## UGrassInstancedStaticMeshComponent::BuildTreeAnyThread

Source/Runtime/Foliage/Private/InstancedGrass.cpp, строка 17 · function

```
void UGrassInstancedStaticMeshComponent::BuildTreeAnyThread(TArray<FMatrix> & InstanceTransforms,TArray<float> & InstanceCustomDataFloats,int32 NumCustomDataFloats,const FBox & MeshBox,TArray<FClusterNode> & OutClusterTree,TArray<int32> & OutSortedInstances,TArray<int32> & OutInstanceReorderTable,int32 & OutOcclusionLayerNum,int32 MaxInstancesPerLeaf,bool InGenerateInstanceScalingRange)
```

AST · строки 17–43

```
30 Вызывает check(MaxInstancesPerLeaf > 0)
33 Объявляет — float DensityScaling = 1.0f;
34 Объявляет — int32 InstancingRandomSeed = 1;
36 Объявляет — FClusterBuilder Builder(InstanceTransforms, InstanceCustomDataFloats, NumCustomDataFloats, MeshBox, MaxInstancesPerLeaf, DensityScaling, InstancingRandomSeed, InGenerateInstanceScalingRange);
37 Вызывает Builder.BuildTree()
38 Записывает в OutOcclusionLayerNum значение Builder.Result->OutOcclusionLayerNum
40 Записывает в OutClusterTree значение MoveTemp(Builder.Result->Nodes)
41 Записывает в OutInstanceReorderTable значение MoveTemp(Builder.Result->InstanceReorderTable)
42 Записывает в OutSortedInstances значение MoveTemp(Builder.Result->SortedInstances)
```

<a id="sym-1429351"></a>

## UGrassInstancedStaticMeshComponent::AcceptPrebuiltTree

Source/Runtime/Foliage/Private/InstancedGrass.cpp, строка 45 · function

```
void UGrassInstancedStaticMeshComponent::AcceptPrebuiltTree(TArray<FClusterNode> & InClusterTree,int32 InOcclusionLayerNumNodes,int32 InNumBuiltRenderInstances,FStaticMeshInstanceData * InSharedInstanceBufferData)
```

AST · строки 45–92

```
47 Вызывает checkSlow(IsInGameThread())
49 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UGrassInstancedStaticMeshComponent_AcceptPrebuiltTree)
52 Вызывает check(!PerInstanceSMData.Num())
54 Записывает в NumBuiltInstances значение 0
55 Записывает в TranslatedInstanceSpaceOrigin значение FVector::Zero()
56 Записывает в NumBuiltRenderInstances значение InNumBuiltRenderInstances
57 Вызывает check(NumBuiltRenderInstances)
58 Вызывает UnbuiltInstanceBounds.Init()
59 Вызывает UnbuiltInstanceBoundsList.Empty()
60 Записывает в ClusterTreePtr значение MakeShareable(new TArray<FClusterNode>)
61 Вызывает InstanceReorderTable.Empty()
62 Вызывает SortedInstances.Empty()
63 Записывает в OcclusionLayerNumNodes значение InOcclusionLayerNumNodes
64 Записывает в BuiltInstanceBounds значение GetClusterTreeBounds(InClusterTree, FVector::Zero())
65 Записывает в InstanceCountToRender значение InNumBuiltRenderInstances
68 Объявляет — const bool bMeshIsValid = // make sure we have instances NumBuiltRenderInstances > 0 && // make sure we have an actual staticmesh GetStaticMesh() && GetStaticMesh()->HasValidRenderData();
75 Если (bMeshIsValid)
77   Записывает в *ClusterTreePtr значение MoveTemp(InClusterTree)
79   Вызывает PostBuildStats()
82 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UGrassInstancedStaticMeshComponent_AcceptPrebuiltTree_Mark)
84 Вызывает check(PerInstanceSMData.Num() == 0 || InSharedInstanceBufferData->GetNumInstances() == PerInstanceSMData.Num())
86 Объявляет — TUniquePtr<FStaticMeshInstanceData> BuiltInstanceData = MakeUnique<FStaticMeshInstanceData>();
88 Вызывает Swap(*BuiltInstanceData, *InSharedInstanceBufferData)
89 Вызывает PrimitiveInstanceDataManager.MarkForRebuildFromLegacy(MoveTemp(BuiltInstanceData), InstanceReorderTable, TArray<TRefCountPtr<HHitProxy>>())
91 Вызывает MarkRenderStateDirty()
```

<a id="sym-1429352"></a>

## UGrassInstancedStaticMeshComponent::BuildTree

Source/Runtime/Foliage/Private/InstancedGrass.cpp, строка 94 · function

```
void UGrassInstancedStaticMeshComponent::BuildTree()
```

AST · строки 94–97

```
95 Пустое тело функции.
```

<a id="sym-1429353"></a>

## UGrassInstancedStaticMeshComponent::BuildTreeAsync

Source/Runtime/Foliage/Private/InstancedGrass.cpp, строка 99 · function

```
void UGrassInstancedStaticMeshComponent::BuildTreeAsync()
```

AST · строки 99–102

```
100 Пустое тело функции.
```

<a id="sym-1429354"></a>

## UGrassInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Foliage/Private/InstancedGrass.cpp, строка 105 · function

```
void UGrassInstancedStaticMeshComponent::BuildComponentInstanceData(ERHIFeatureLevel::Type FeatureLevel,FInstanceUpdateComponentDesc & OutData)
```

AST · строки 105–108

```
107 Возвращает BuildComponentInstanceData(GetFeatureLevelShaderPlatform_Checked(FeatureLevel), OutData)
```

<a id="sym-1429355"></a>

## UGrassInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Foliage/Private/InstancedGrass.cpp, строка 110 · function

```
void UGrassInstancedStaticMeshComponent::BuildComponentInstanceData(EShaderPlatform InShaderPlatform,FInstanceUpdateComponentDesc & OutData)
```

AST · строки 110–139

```
112 Записывает в OutData.PrimitiveLocalToWorld значение GetRenderMatrix()
113 Записывает в OutData.PrimitiveMaterialDesc значение GetUsedMaterialPropertyDesc(InShaderPlatform)
114 Записывает в OutData.Flags значение MakeInstanceDataFlags(OutData.PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceRandom, OutData.PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceCustomData)
115 Записывает в OutData.Flags.bHasPerInstanceDynamicData значение false
116 Записывает в OutData.StaticMeshBounds значение GetStaticMesh()->GetBounds()
117 Записывает в OutData.NumProxyInstances значение InstanceCountToRender
118 Записывает в OutData.NumSourceInstances значение 0
119 Записывает в OutData.NumCustomDataFloats значение NumCustomDataFloats
121 Ветка препроцессора — #if WITH_EDITOR
123   Записывает в OutData.Flags.bHasPerInstanceEditorData значение false
125 Записывает в OutData.BuildChangeSet значение [&](FISMInstanceUpdateChangeSet &ChangeSet) { // Cancel update as there is no source data check(ChangeSet.GetTransformDelta().IsEmpty()); check(ChangeSet.GetCustomDataDelta().IsEmpty()); BuildInstanceDataDeltaChangeSetCommon(ChangeSet); check(GetTranslatedInstanceSpaceOrigin().IsNearlyZero()); check(PerInstanceSMData.IsEmpty()); check(PerInstancePrevTransform.IsEmpty()); // The reorder table is always empty in this path because the HISM is populated in AcceptPrebuiltTree using instances in the already sorted order. check(InstanceReorderTable.IsEmpty()); check(ChangeSet.LegacyInstanceReorderTable.IsEmpty()); }
```

<a id="sym-1429356"></a>

## UGrassInstancedStaticMeshComponent::BuildComponentInstanceData::__anon3c3d02520102

Source/Runtime/Foliage/Private/InstancedGrass.cpp, строка 126 · function

```
UGrassInstancedStaticMeshComponent::BuildComponentInstanceData::__anon3c3d02520102(FISMInstanceUpdateChangeSet &ChangeSet)
```

Лямбда AST · строки 126–138

```
125 Захват лямбды — [&]
128 Вызывает check(ChangeSet.GetTransformDelta().IsEmpty())
129 Вызывает check(ChangeSet.GetCustomDataDelta().IsEmpty())
131 Вызывает BuildInstanceDataDeltaChangeSetCommon(ChangeSet)
132 Вызывает check(GetTranslatedInstanceSpaceOrigin().IsNearlyZero())
133 Вызывает check(PerInstanceSMData.IsEmpty())
134 Вызывает check(PerInstancePrevTransform.IsEmpty())
136 Вызывает check(InstanceReorderTable.IsEmpty())
137 Вызывает check(ChangeSet.LegacyInstanceReorderTable.IsEmpty())
```

<a id="sym-1429357"></a>

## AInteractiveFoliageActor::AInteractiveFoliageActor

Source/Runtime/Foliage/Private/InteractiveFoliageActor.cpp, строка 10 · function

```
AInteractiveFoliageActor::AInteractiveFoliageActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–40

```
11 Инициализирует — : Super(ObjectInitializer .SetDefaultSubobjectClass<UInteractiveFoliageComponent>("StaticMeshComponent0"))
15 Объявляет — UInteractiveFoliageComponent* FoliageMeshComponent = CastChecked<UInteractiveFoliageComponent>(GetStaticMeshComponent());
16 Вызывает FoliageMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
17 Записывает в FoliageMeshComponent->Mobility значение EComponentMobility::Static
19 Записывает в CapsuleComponent значение CreateDefaultSubobject<UCapsuleComponent>(TEXT("CollisionCylinder"))
20 Вызывает CapsuleComponent->InitCapsuleSize(60.0f, 200.0f)
21 Объявляет — static FName CollisionProfileName("OverlapAllDynamic");
22 Вызывает CapsuleComponent->SetCollisionProfileName(CollisionProfileName)
23 Записывает в CapsuleComponent->Mobility значение EComponentMobility::Static
25 Записывает в RootComponent значение CapsuleComponent
27 Записывает в PrimaryActorTick.bCanEverTick значение true
28 Вызывает SetCanBeDamaged(true)
29 Записывает в bCollideWhenPlacing значение true
30 Записывает в SpawnCollisionHandlingMethod значение ESpawnActorCollisionHandlingMethod::AdjustIfPossibleButDontSpawnIfColliding
31 Записывает в FoliageDamageImpulseScale значение 20.0f
32 Записывает в FoliageTouchImpulseScale значение 10.0f
33 Записывает в FoliageStiffness значение 10.0f
34 Записывает в FoliageStiffnessQuadratic значение 0.3f
35 Записывает в FoliageDamping значение 2.0f
36 Записывает в MaxDamageImpulse значение 100000.0f
37 Записывает в MaxTouchImpulse значение 1000.0f
38 Записывает в MaxForce значение 100000.0f
39 Записывает в Mass значение 1.0f
```

<a id="sym-1429358"></a>

## UInteractiveFoliageComponent::CreateSceneProxy

Source/Runtime/Foliage/Private/InteractiveFoliageComponent.h, строка 23 · prototype

```
FPrimitiveSceneProxy * UInteractiveFoliageComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428865)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-1429359"></a>

## UInteractiveFoliageComponent::DestroyRenderState_Concurrent

Source/Runtime/Foliage/Private/InteractiveFoliageComponent.h, строка 27 · prototype

```
void UInteractiveFoliageComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428866)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1429360"></a>

## AProceduralFoliageBlockingVolume::AProceduralFoliageBlockingVolume

Source/Runtime/Foliage/Private/ProceduralFoliageBlockingVolume.cpp, строка 10 · function

```
AProceduralFoliageBlockingVolume::AProceduralFoliageBlockingVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–20

```
11 Инициализирует — : Super(ObjectInitializer)
13 Если (UBrushComponent* MyBrushComponent = GetBrushComponent())
15   Вызывает MyBrushComponent->SetCollisionObjectType(ECC_WorldStatic)
16   Вызывает MyBrushComponent->SetCollisionResponseToAllChannels(ECR_Ignore)
19 Записывает в bIsEditorOnlyActor значение true
```

<a id="sym-1429361"></a>

## FProceduralFoliageBroadphase::FProceduralFoliageBroadphase

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 6 · function

```
FProceduralFoliageBroadphase::FProceduralFoliageBroadphase(float TileSize,float MinimumQuadTreeSize)
```

AST · строки 6–9

```
7 Инициализирует — : QuadTree(FBox2D(FVector2D(-TileSize * 2.f, -TileSize * 2.f), FVector2D(TileSize * 2.f, TileSize * 2.f)), MinimumQuadTreeSize)
8 Пустое тело функции.
```

<a id="sym-1429362"></a>

## FProceduralFoliageBroadphase::FProceduralFoliageBroadphase

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 11 · function

```
FProceduralFoliageBroadphase::FProceduralFoliageBroadphase(const FProceduralFoliageBroadphase & OtherBroadphase)
```

AST · строки 11–15

```
12 Инициализирует — : QuadTree(FBox2D(FVector2D(0, 0), FVector2D(0, 0)))
14 Вызывает OtherBroadphase.QuadTree.Duplicate(QuadTree)
```

<a id="sym-1429363"></a>

## FProceduralFoliageBroadphase::operator =

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 18 · prototype

```
FProceduralFoliageBroadphase & FProceduralFoliageBroadphase::operator =(const FProceduralFoliageBroadphase & OtherBroadphase)
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1429364"></a>

## FProceduralFoliageBroadphase::Empty

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 20 · function

```
void FProceduralFoliageBroadphase::Empty()
```

Передаёт управление QuadTree.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает QuadTree.Empty()
```

<a id="sym-1429365"></a>

## GetMaxAABB

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 26 · function

```
FBox2D GetMaxAABB(FProceduralFoliageInstance * Instance)
```

AST · строки 26–33

```
28 Объявляет — const float Radius = Instance->GetMaxRadius();
29 Объявляет — const FVector2D Location(Instance->Location);
30 Объявляет — const FVector2D Offset(Radius, Radius);
31 Объявляет — const FBox2D AABB(Location - Offset, Location + Offset);
32 Возвращает AABB
```

<a id="sym-1429366"></a>

## FProceduralFoliageBroadphase::TestAgainstAABB

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 35 · function

```
bool FProceduralFoliageBroadphase::TestAgainstAABB(FProceduralFoliageInstance * Instance)
```

AST · строки 35–39

```
37 Объявляет — const FBox2D MaxAABB = GetMaxAABB(Instance);
38 Возвращает MaxAABB.Intersect(QuadTree.GetTreeBox())
```

<a id="sym-1429367"></a>

## FProceduralFoliageBroadphase::Insert

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 41 · function

```
void FProceduralFoliageBroadphase::Insert(FProceduralFoliageInstance * Instance)
```

AST · строки 41–45

```
43 Объявляет — const FBox2D MaxAABB = GetMaxAABB(Instance);
44 Вызывает QuadTree.Insert(Instance, MaxAABB)
```

<a id="sym-1429368"></a>

## CircleOverlap

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 47 · function

```
bool CircleOverlap(const FVector & ALocation,float ARadius,const FVector & BLocation,float BRadius)
```

AST · строки 47–50

```
49 Возвращает (ALocation - BLocation).SizeSquared2D() <= (ARadius + BRadius)*(ARadius + BRadius)
```

<a id="sym-1429369"></a>

## FProceduralFoliageBroadphase::GetOverlaps

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 52 · function

```
bool FProceduralFoliageBroadphase::GetOverlaps(FProceduralFoliageInstance * Instance,TArray<FProceduralFoliageOverlap> & Overlaps) const
```

AST · строки 52–79

```
54 Объявляет — const float AShadeRadius = Instance->GetShadeRadius();
55 Объявляет — const float ACollisionRadius = Instance->GetCollisionRadius();
57 Объявляет — TArray<FProceduralFoliageInstance*> PossibleOverlaps;
58 Объявляет — const FBox2D AABB = GetMaxAABB(Instance);
59 Вызывает QuadTree.GetElements(AABB, PossibleOverlaps)
60 Вызывает Overlaps.Reserve(Overlaps.Num() + PossibleOverlaps.Num())
62 Перебор — for (FProceduralFoliageInstance* Overlap : PossibleOverlaps)
64   Если (Overlap != Instance)
67     Объявляет — bool bCollisionOverlap = CircleOverlap(Instance->Location, ACollisionRadius, Overlap->Location, Overlap->GetCollisionRadius());
68     Объявляет — bool bShadeOverlap = CircleOverlap(Instance->Location, AShadeRadius, Overlap->Location, Overlap->GetShadeRadius());
70     Если (bCollisionOverlap || bShadeOverlap)
72       Операция — new (Overlaps)FProceduralFoliageOverlap(Instance, Overlap, bCollisionOverlap ? ESimulationOverlap::CollisionOverlap : ESimulationOverlap::ShadeOverlap)
78 Возвращает Overlaps.Num() > 0
```

<a id="sym-1429370"></a>

## FProceduralFoliageBroadphase::Remove

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 81 · function

```
void FProceduralFoliageBroadphase::Remove(FProceduralFoliageInstance * Instance)
```

AST · строки 81–86

```
83 Объявляет — const FBox2D AABB = GetMaxAABB(Instance);
84 Объявляет — const bool bRemoved = QuadTree.Remove(Instance, AABB);
85 Вызывает check(bRemoved)
```

<a id="sym-1429371"></a>

## FProceduralFoliageBroadphase::GetInstancesInBox

Source/Runtime/Foliage/Private/ProceduralFoliageBroadphase.cpp, строка 88 · function

```
void FProceduralFoliageBroadphase::GetInstancesInBox(const FBox2D & Box,TArray<FProceduralFoliageInstance * > & Instances) const
```

Передаёт управление QuadTree.GetElements с аргументами Box, Instances. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает QuadTree.GetElements(Box, Instances)
```

<a id="sym-1429372"></a>

## UProceduralFoliageComponent::UProceduralFoliageComponent

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 26 · function

```
UProceduralFoliageComponent::UProceduralFoliageComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–42

```
27 Инициализирует — : Super(ObjectInitializer)
29 Записывает в TileOverlap значение 0.f
30 Если (!IsTemplate())
32   Записывает в ProceduralGuid значение FGuid::NewGuid()
34 Ветка препроцессора — #if WITH_EDITORONLY_DATA
35   Записывает в bAllowLandscape значение true
36   Записывает в bAllowBSP значение true
37   Записывает в bAllowStaticMesh значение true
38   Записывает в bAllowTranslucent значение false
39   Записывает в bAllowFoliage значение false
40   Записывает в bShowDebugTiles значение false
```

<a id="sym-1429373"></a>

## GetTileRegion

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 44 · function

```
FBox2D GetTileRegion(const int32 X,const int32 Y,const float InnerSize,const float Overlap)
```

AST · строки 44–53

```
48 Объявляет — const float BottomLeftX = X == 0 ? -Overlap : Overlap;
49 Объявляет — const float BottomLeftY = Y == 0 ? -Overlap : Overlap;
50 Объявляет — FBox2D Region(FVector2D(BottomLeftX, BottomLeftY), FVector2D(InnerSize + Overlap, InnerSize + Overlap));
52 Возвращает Region
```

<a id="sym-1429374"></a>

## UProceduralFoliageComponent::GetBounds

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 55 · function

```
FBox UProceduralFoliageComponent::GetBounds() const
```

AST · строки 55–74

```
57 Объявляет — UBrushComponent* Brush = SpawningVolume ? SpawningVolume->GetBrushComponent() : nullptr;
58 Если (Brush)
60   Возвращает Brush->Bounds.GetBox()
62 Иначе
64   Объявляет — AActor* LocalOwner = GetOwner();
65   Объявляет — ULevel* Level = LocalOwner ? LocalOwner->GetLevel() : nullptr;
66   Объявляет — ALevelBounds* LevelBoundsActor = Level ? Level->LevelBoundsActor.Get() : nullptr;
67   Если (LevelBoundsActor)
69     Возвращает LevelBoundsActor->GetComponentsBoundingBox(false)
73 Возвращает FBox(ForceInitToZero)
```

<a id="sym-1429375"></a>

## UProceduralFoliageComponent::GetBoundsBodyInstance

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 76 · function

```
FBodyInstance * UProceduralFoliageComponent::GetBoundsBodyInstance() const
```

AST · строки 76–85

```
78 Объявляет — UBrushComponent* Brush = SpawningVolume ? SpawningVolume->GetBrushComponent() : nullptr;
79 Если (Brush)
81   Возвращает Brush->GetBodyInstance()
84 Возвращает nullptr
```

<a id="sym-1429376"></a>

## UProceduralFoliageComponent::GetGenerateProceduralContentParams

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 87 · function

```
UProceduralFoliageComponent::FGenerateProceduralContentParams UProceduralFoliageComponent::GetGenerateProceduralContentParams() const
```

AST · строки 87–97

```
89 Объявляет — FGenerateProceduralContentParams Params;
90 Записывает в Params.Bounds значение GetBounds()
91 Записывает в Params.FoliageSpawner значение FoliageSpawner
92 Записывает в Params.ProceduralGuid значение GetProceduralGuid()
93 Записывает в Params.TileOverlap значение TileOverlap
94 Записывает в Params.ProceduralVolumeInstance значение GetBoundsBodyInstance()
96 Возвращает Params
```

<a id="sym-1429377"></a>

## UProceduralFoliageComponent::GetTileLayout

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 99 · function

```
void UProceduralFoliageComponent::GetTileLayout(const FGenerateProceduralContentParams & InParams,FTileLayout & OutTileLayout)
```

AST · строки 99–118

```
101 Если (InParams.Bounds.IsValid)
104   Объявляет — const FVector MinPosition = InParams.Bounds.Min + InParams.TileOverlap;
105   Записывает в OutTileLayout.BottomLeftX значение FMath::FloorToInt(FloatCastChecked<float>(MinPosition.X / InParams.FoliageSpawner->TileSize, UE::LWC::DefaultFloatPrecision))
106   Записывает в OutTileLayout.BottomLeftY значение FMath::FloorToInt(FloatCastChecked<float>(MinPosition.Y / InParams.FoliageSpawner->TileSize, UE::LWC::DefaultFloatPrecision))
109   Объявляет — const FVector MaxPosition = InParams.Bounds.Max - InParams.TileOverlap;
110   Объявляет — const int32 MaxXIdx = FMath::FloorToInt(FloatCastChecked<float>(MaxPosition.X / InParams.FoliageSpawner->TileSize, UE::LWC::DefaultFloatPrecision));
111   Объявляет — const int32 MaxYIdx = FMath::FloorToInt(FloatCastChecked<float>(MaxPosition.Y / InParams.FoliageSpawner->TileSize, UE::LWC::DefaultFloatPrecision));
113   Записывает в OutTileLayout.NumTilesX значение (MaxXIdx - OutTileLayout.BottomLeftX) + 1
114   Записывает в OutTileLayout.NumTilesY значение (MaxYIdx - OutTileLayout.BottomLeftY) + 1
116   Записывает в OutTileLayout.HalfHeight значение InParams.Bounds.GetExtent().Z
```

<a id="sym-1429378"></a>

## UProceduralFoliageComponent::GetTileLayout

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 120 · function

```
void UProceduralFoliageComponent::GetTileLayout(FTileLayout & OutTileLayout) const
```

AST · строки 120–123

```
122 Вызывает GetTileLayout(GetGenerateProceduralContentParams(), OutTileLayout)
```

<a id="sym-1429379"></a>

## UProceduralFoliageComponent::LoadSimulatedRegion

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 126 · function

```
void UProceduralFoliageComponent::LoadSimulatedRegion()
```

AST · строки 126–135

```
128 Если (GetOwner()->Implements<UWorldPartitionActorLoaderInterface>())
130   Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(GetOwner())->GetLoaderAdapter())
132     Вызывает LoaderAdapter->Load()
```

<a id="sym-1429380"></a>

## UProceduralFoliageComponent::UnloadSimulatedRegion

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 137 · function

```
void UProceduralFoliageComponent::UnloadSimulatedRegion()
```

AST · строки 137–146

```
139 Если (GetOwner()->Implements<UWorldPartitionActorLoaderInterface>())
141   Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(GetOwner())->GetLoaderAdapter())
143     Вызывает LoaderAdapter->Unload()
```

<a id="sym-1429381"></a>

## UProceduralFoliageComponent::IsSimulatedRegionLoaded

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 148 · function

```
bool UProceduralFoliageComponent::IsSimulatedRegionLoaded()
```

AST · строки 148–158

```
150 Если (GetOwner()->Implements<UWorldPartitionActorLoaderInterface>())
152   Если (IWorldPartitionActorLoaderInterface::ILoaderAdapter* LoaderAdapter = Cast<IWorldPartitionActorLoaderInterface>(GetOwner())->GetLoaderAdapter())
154     Возвращает LoaderAdapter->IsLoaded()
157 Возвращает true
```

<a id="sym-1429382"></a>

## UProceduralFoliageComponent::GetWorldPosition

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 161 · function

```
FVector UProceduralFoliageComponent::GetWorldPosition() const
```

AST · строки 161–164

```
163 Возвращает GetWorldPosition(GetGenerateProceduralContentParams())
```

<a id="sym-1429383"></a>

## UProceduralFoliageComponent::GetWorldPosition

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 166 · function

```
FVector UProceduralFoliageComponent::GetWorldPosition(const FGenerateProceduralContentParams & InParams)
```

AST · строки 166–178

```
168 Если (!InParams.Bounds.IsValid || InParams.FoliageSpawner == nullptr)
170   Возвращает FVector::ZeroVector
173 Объявляет — FTileLayout TileLayout;
174 Вызывает GetTileLayout(InParams, TileLayout)
176 Объявляет — const float TileSize = InParams.FoliageSpawner->TileSize;
177 Возвращает FVector(TileLayout.BottomLeftX * TileSize, TileLayout.BottomLeftY * TileSize, InParams.Bounds.GetCenter().Z)
```

<a id="sym-1429384"></a>

## UProceduralFoliageComponent::GenerateProceduralContent

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 180 · function

```
bool UProceduralFoliageComponent::GenerateProceduralContent(TArray<FDesiredFoliageInstance> & OutInstances)
```

AST · строки 180–188

```
182 Ветка препроцессора — #if WITH_EDITOR
183   Вызывает LoadSimulatedRegion()
184   Возвращает GenerateProceduralContent(GetGenerateProceduralContentParams(), OutInstances)
185   Ветка препроцессора — #else
186     Возвращает false
```

<a id="sym-1429385"></a>

## UProceduralFoliageComponent::GenerateProceduralContent

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 190 · function

```
bool UProceduralFoliageComponent::GenerateProceduralContent(const FGenerateProceduralContentParams & InParams,TArray<FDesiredFoliageInstance> & OutInstances)
```

AST · строки 190–342

```
192 Ветка препроцессора — #if WITH_EDITOR
193   Если (InParams.FoliageSpawner)
196     Объявляет — FThreadSafeCounter LastCancel;
197     Объявляет — const int32 LastCanelInit = LastCancel.GetValue();
198     Объявляет — FThreadSafeCounter* LastCancelPtr = &LastCancel;
201     Объявляет — const float TileOverlap = InParams.TileOverlap;
202     Объявляет — const float TileSize = InParams.FoliageSpawner->TileSize;
203     Объявляет — const FVector WorldPosition = GetWorldPosition(InParams);
204     Объявляет — FVector2D GenerateLocation = FVector2D(InParams.Bounds.GetCenter());
205     Объявляет — const FVector::FReal GenerateMaxExtent = FVector2D(InParams.Bounds.GetExtent()).GetMax();
206     Объявляет — FTileLayout TileLayout;
207     Вызывает GetTileLayout(InParams, TileLayout)
209     Вызывает InParams.FoliageSpawner->Simulate()
211     Объявляет — TArray<TFuture< TArray<FDesiredFoliageInstance>* >> Futures;
212     Цикл — for (int32 X = 0; X < TileLayout.NumTilesX; ++X)
214       Цикл — for (int32 Y = 0; Y < TileLayout.NumTilesY; ++Y)
217         Объявляет — const UProceduralFoliageTile* Tile = InParams.FoliageSpawner->GetRandomTile(X + TileLayout.BottomLeftX, Y + TileLayout.BottomLeftY);
218         Если (Tile == nullptr)
221           Возвращает false
225         Объявляет — const UProceduralFoliageTile* RightTile = (X + 1 < TileLayout.NumTilesX) ? InParams.FoliageSpawner->GetRandomTile(X + TileLayout.BottomLeftX + 1, Y + TileLayout.BottomLeftY) : nullptr;
226         Объявляет — const UProceduralFoliageTile* TopTile = (Y + 1 < TileLayout.NumTilesY) ? InParams.FoliageSpawner->GetRandomTile(X + TileLayout.BottomLeftX, Y + TileLayout.BottomLeftY + 1) : nullptr;
227         Объявляет — const UProceduralFoliageTile* TopRightTile = (RightTile && TopTile) ? InParams.FoliageSpawner->GetRandomTile(X + TileLayout.BottomLeftX + 1, Y + TileLayout.BottomLeftY + 1) : nullptr;
230         Объявляет — UProceduralFoliageTile* CompositeTile = InParams.FoliageSpawner->CreateTempTile();
232         Вызывает Futures.Add(Async(EAsyncExecution::ThreadPool, [=]() { if (LastCancelPtr->GetValue() != LastCanelInit) { // The counter has changed since we began, meaning the user canceled the operation return new TArray<FDesiredFoliageInstance>(); } //@todo proc foliage: Determine the composite contents of the tile (including overlaps) without copying everything to a temp tile // Copy the base tile contents const FBox2D BaseTile = GetTileRegion(X, Y, TileSize, InParams.TileOverlap); Tile->CopyInstancesToTile(CompositeTile, BaseTile, FTransform::Identity, TileOverlap); if (RightTile) { // Add instances from the right overlapping tile const FBox2D RightBox(FVector2D(0.f, BaseTile.Min.Y), FVector2D(TileOverlap, BaseTile.Max.Y)); const FTransform RightTM(FVector(TileSize, 0.f, 0.f)); RightTile->CopyInstancesToTile(CompositeTile, RightBox, RightTM, TileOverlap); } if (TopTile) { // Add instances from the top overlapping tile const FBox2D TopBox(FVector2D(BaseTile.Min.X, -TileOverlap), FVector2D(BaseTile.Max.X, TileOverlap)); const FTransform TopTM(FVector(0.f, TileSize, 0.f)); TopTile->CopyInstancesToTile(CompositeTile, TopBox, TopTM, TileOverlap); } if (TopRightTile) { // Add instances from the top-right overlapping tile const FBox2D TopRightBox(FVector2D(-TileOverlap, -TileOverlap), FVector2D(TileOverlap, TileOverlap)); const FTransform TopRightTM(FVector(TileSize, TileSize, 0.f)); TopRightTile->CopyInstancesToTile(CompositeTile, TopRightBox, TopRightTM, TileOverlap); } const FVector OrientedOffset = FVector(X, Y, 0.f) * TileSize; const FTransform TileTM(OrientedOffset + WorldPosition); TArray<FDesiredFoliageInstance>* DesiredInstances = new TArray<FDesiredFoliageInstance>(); CompositeTile->ExtractDesiredInstances(*DesiredInstances, TileTM, GenerateLocation, GenerateMaxExtent, InParams.ProceduralGuid, TileLayout.HalfHeight, InParams.ProceduralVolumeInstance, true); return DesiredInstances; }) )
284     Объявляет — const FText StatusMessage = LOCTEXT("PlaceProceduralFoliage", "Placing ProceduralFoliage...");
285     Объявляет — const FText CancelMessage = LOCTEXT("PlaceProceduralFoliageCancel", "Canceling ProceduralFoliage...");
286     Вызывает GWarn->BeginSlowTask(StatusMessage, true, true)
289     Объявляет — int32 FutureIdx = 0;
290     Объявляет — bool bCancelled = false;
291     Объявляет — uint32 OutInstanceGrowth = 0;
292     Цикл — for (int X = 0; X < TileLayout.NumTilesX; ++X)
294       Цикл — for (int Y = 0; Y < TileLayout.NumTilesY; ++Y)
296         Объявляет — bool bFirstTime = true;
297         Цикл с условием — while (Futures[FutureIdx].WaitFor(FTimespan::FromMilliseconds(100.0)) == false || bFirstTime)
299           Если (GWarn->ReceivedUserCancel() && bCancelled == false)
302             Вызывает LastCancel.Increment()
303             Записывает в bCancelled значение true
306           Если (bCancelled)
308             Вызывает GWarn->StatusUpdate(Y + X * TileLayout.NumTilesY, TileLayout.NumTilesX * TileLayout.NumTilesY, CancelMessage)
310           Иначе
312             Вызывает GWarn->StatusUpdate(Y + X * TileLayout.NumTilesY, TileLayout.NumTilesX * TileLayout.NumTilesY, StatusMessage)
315           Записывает в bFirstTime значение false
318         Объявляет — TArray<FDesiredFoliageInstance>* DesiredInstances = Futures[FutureIdx++].Get();
319         Обновляет OutInstanceGrowth операцией += с DesiredInstances->Num()
323     Вызывает OutInstances.Reserve(OutInstances.Num() + OutInstanceGrowth)
324     Записывает в FutureIdx значение 0
325     Цикл — for (int X = 0; X < TileLayout.NumTilesX; ++X)
327       Цикл — for (int Y = 0; Y < TileLayout.NumTilesY; ++Y)
329         Объявляет — TArray<FDesiredFoliageInstance>* DesiredInstances = Futures[FutureIdx++].Get();
330         Вызывает OutInstances.Append(MoveTemp(*DesiredInstances))
331         Операция — delete DesiredInstances
335     Вызывает GWarn->EndSlowTask()
337     Возвращает !bCancelled
340 Возвращает false
```

<a id="sym-1429386"></a>

## UProceduralFoliageComponent::GenerateProceduralContent::__anon00cf11740102

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 233 · function

```
UProceduralFoliageComponent::GenerateProceduralContent::__anon00cf11740102()
```

Лямбда AST · строки 233–279

```
232 Захват лямбды — [=]
234 Если (LastCancelPtr->GetValue() != LastCanelInit)
237   Возвращает new TArray<FDesiredFoliageInstance>()
243 Объявляет — const FBox2D BaseTile = GetTileRegion(X, Y, TileSize, InParams.TileOverlap);
244 Вызывает Tile->CopyInstancesToTile(CompositeTile, BaseTile, FTransform::Identity, TileOverlap)
247 Если (RightTile)
250   Объявляет — const FBox2D RightBox(FVector2D(0.f, BaseTile.Min.Y), FVector2D(TileOverlap, BaseTile.Max.Y));
251   Объявляет — const FTransform RightTM(FVector(TileSize, 0.f, 0.f));
252   Вызывает RightTile->CopyInstancesToTile(CompositeTile, RightBox, RightTM, TileOverlap)
255 Если (TopTile)
258   Объявляет — const FBox2D TopBox(FVector2D(BaseTile.Min.X, -TileOverlap), FVector2D(BaseTile.Max.X, TileOverlap));
259   Объявляет — const FTransform TopTM(FVector(0.f, TileSize, 0.f));
260   Вызывает TopTile->CopyInstancesToTile(CompositeTile, TopBox, TopTM, TileOverlap)
263 Если (TopRightTile)
266   Объявляет — const FBox2D TopRightBox(FVector2D(-TileOverlap, -TileOverlap), FVector2D(TileOverlap, TileOverlap));
267   Объявляет — const FTransform TopRightTM(FVector(TileSize, TileSize, 0.f));
268   Вызывает TopRightTile->CopyInstancesToTile(CompositeTile, TopRightBox, TopRightTM, TileOverlap)
271 Объявляет — const FVector OrientedOffset = FVector(X, Y, 0.f) * TileSize;
272 Объявляет — const FTransform TileTM(OrientedOffset + WorldPosition);
274 Объявляет — TArray<FDesiredFoliageInstance>* DesiredInstances = new TArray<FDesiredFoliageInstance>();
275 Вызывает CompositeTile->ExtractDesiredInstances(*DesiredInstances, TileTM, GenerateLocation, GenerateMaxExtent, InParams.ProceduralGuid, TileLayout.HalfHeight, InParams.ProceduralVolumeInstance, true)
277 Возвращает DesiredInstances
```

<a id="sym-1429387"></a>

## UProceduralFoliageComponent::PostEditImport

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 344 · function

```
void UProceduralFoliageComponent::PostEditImport()
```

AST · строки 344–348

```
347 Записывает в ProceduralGuid значение FGuid::NewGuid()
```

<a id="sym-1429388"></a>

## UProceduralFoliageComponent::ResimulateProceduralFoliage

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 350 · function

```
bool UProceduralFoliageComponent::ResimulateProceduralFoliage(TFunctionRef<void (const TArray<FDesiredFoliageInstance> &)> AddInstancesFunc)
```

AST · строки 350–377

```
352 Ветка препроцессора — #if WITH_EDITOR
353   Если (FoliageSpawner)
355     Объявляет — TArray<FDesiredFoliageInstance> DesiredFoliageInstances;
356     Если (GenerateProceduralContent(DesiredFoliageInstances))
358       Если (DesiredFoliageInstances.Num() > 0)
362         Вызывает RemoveProceduralContent(false)
367         Вызывает AddInstancesFunc(DesiredFoliageInstances)
371       Возвращает true
376 Возвращает false
```

<a id="sym-1429389"></a>

## UProceduralFoliageComponent::RemoveProceduralContent

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 379 · function

```
void UProceduralFoliageComponent::RemoveProceduralContent(bool bInRebuildTree)
```

AST · строки 379–385

```
381 Ветка препроцессора — #if WITH_EDITOR
382   Объявляет — TSet<AInstancedFoliageActor*> OutModifiedActors;
383   Вызывает RemoveProceduralContent(GetWorld(), GetProceduralGuid(), bInRebuildTree, OutModifiedActors)
```

<a id="sym-1429390"></a>

## UProceduralFoliageComponent::RemoveProceduralContent

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 387 · function

```
void UProceduralFoliageComponent::RemoveProceduralContent(UWorld * InWorld,const FGuid & InProceduralGuid,bool bInRebuildTree,TSet<AInstancedFoliageActor * > & OutModifiedActors)
```

AST · строки 387–398

```
389 Ветка препроцессора — #if WITH_EDITOR
390   Цикл — for (TActorIterator<AInstancedFoliageActor> It(InWorld); It; ++It)
392     Если ((*It)->DeleteInstancesForProceduralFoliageComponent(InProceduralGuid, bInRebuildTree))
394       Вызывает OutModifiedActors.Add(*It)
```

<a id="sym-1429391"></a>

## UProceduralFoliageComponent::HasSpawnedAnyInstances

Source/Runtime/Foliage/Private/ProceduralFoliageComponent.cpp, строка 400 · function

```
bool UProceduralFoliageComponent::HasSpawnedAnyInstances()
```

AST · строки 400–412

```
402 Ветка препроцессора — #if WITH_EDITOR
403   Цикл — for (TActorIterator<AInstancedFoliageActor> It(GetWorld()); It; ++It)
405     Если ((*It)->ContainsInstancesFromProceduralFoliageComponent(this))
407       Возвращает true
411 Возвращает false
```

<a id="sym-1429392"></a>

## FProceduralFoliageCustomVersion::FProceduralFoliageCustomVersion

Source/Runtime/Foliage/Private/ProceduralFoliageCustomVersion.h, строка 26 · function

```
FProceduralFoliageCustomVersion::FProceduralFoliageCustomVersion()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1429393"></a>

## FProceduralFoliageInstance::FProceduralFoliageInstance

Source/Runtime/Foliage/Private/ProceduralFoliageInstance.cpp, строка 8 · function

```
FProceduralFoliageInstance::FProceduralFoliageInstance()
```

AST · строки 8–19

```
9 Инициализирует — : Rotation(ForceInit) , Location(ForceInit) , Age(0) , Normal(ForceInit) , Scale(1) , Type(nullptr) , BaseComponent(nullptr) , bBlocker(false) , bAlive(true)
18 Пустое тело функции.
```

<a id="sym-1429394"></a>

## GetLessFit

Source/Runtime/Foliage/Private/ProceduralFoliageInstance.cpp, строка 21 · function

```
FProceduralFoliageInstance * GetLessFit(FProceduralFoliageInstance * A,FProceduralFoliageInstance * B)
```

AST · строки 21–43

```
24 Если (A->bBlocker)
24   Возвращает B
25 Если (B->bBlocker)
25   Возвращает A
28 Если (A->Type->OverlapPriority == B->Type->OverlapPriority)
30   Если (A->Age == B->Age)
32     Возвращает A->Scale < B->Scale ? A : B
34   Иначе
36     Возвращает A->Age < B->Age ? A : B
39 Иначе
41   Возвращает A->Type->OverlapPriority < B->Type->OverlapPriority ? A : B
```

<a id="sym-1429395"></a>

## FProceduralFoliageInstance::Domination

Source/Runtime/Foliage/Private/ProceduralFoliageInstance.cpp, строка 46 · function

```
FProceduralFoliageInstance * FProceduralFoliageInstance::Domination(FProceduralFoliageInstance * A,FProceduralFoliageInstance * B,ESimulationOverlap::Type OverlapType)
```

AST · строки 46–59

```
48 Объявляет — const UFoliageType* AType = A->Type;
49 Объявляет — const UFoliageType* BType = B->Type;
51 Объявляет — FProceduralFoliageInstance* Dominated = GetLessFit(A, B);
53 Если (OverlapType == ESimulationOverlap::ShadeOverlap && Dominated->Type->bCanGrowInShade)
55   Возвращает nullptr
58 Возвращает Dominated
```

<a id="sym-1429396"></a>

## FProceduralFoliageInstance::GetMaxRadius

Source/Runtime/Foliage/Private/ProceduralFoliageInstance.cpp, строка 61 · function

```
float FProceduralFoliageInstance::GetMaxRadius() const
```

AST · строки 61–66

```
63 Объявляет — const float CollisionRadius = GetCollisionRadius();
64 Объявляет — const float ShadeRadius = GetShadeRadius();
65 Возвращает FMath::Max(CollisionRadius, ShadeRadius)
```

<a id="sym-1429397"></a>

## FProceduralFoliageInstance::GetShadeRadius

Source/Runtime/Foliage/Private/ProceduralFoliageInstance.cpp, строка 68 · function

```
float FProceduralFoliageInstance::GetShadeRadius() const
```

AST · строки 68–72

```
70 Объявляет — const float ShadeRadius = Type->ShadeRadius * Scale;
71 Возвращает ShadeRadius
```

<a id="sym-1429398"></a>

## FProceduralFoliageInstance::GetCollisionRadius

Source/Runtime/Foliage/Private/ProceduralFoliageInstance.cpp, строка 74 · function

```
float FProceduralFoliageInstance::GetCollisionRadius() const
```

AST · строки 74–78

```
76 Объявляет — const float CollisionRadius = Type->CollisionRadius * Scale;
77 Возвращает CollisionRadius
```

<a id="sym-1429399"></a>

## FProceduralFoliageInstance::TerminateInstance

Source/Runtime/Foliage/Private/ProceduralFoliageInstance.cpp, строка 80 · function

```
void FProceduralFoliageInstance::TerminateInstance()
```

Выполняет присваивание bAlive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в bAlive значение false
```

<a id="sym-1429400"></a>

## UProceduralFoliageSpawner::UProceduralFoliageSpawner

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 14 · function

```
UProceduralFoliageSpawner::UProceduralFoliageSpawner(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в TileSize значение 10000
18 Записывает в MinimumQuadTreeSize значение 100.f
19 Записывает в NumUniqueTiles значение 10
20 Записывает в RandomSeed значение 42
```

<a id="sym-1429401"></a>

## UProceduralFoliageSpawner::CreateTempTile

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 23 · function

```
UProceduralFoliageTile * UProceduralFoliageSpawner::CreateTempTile()
```

AST · строки 23–29

```
25 Объявляет — UProceduralFoliageTile* TmpTile = NewObject<UProceduralFoliageTile>(this);
26 Вызывает TmpTile->InitSimulation(this, 0)
28 Возвращает TmpTile
```

<a id="sym-1429402"></a>

## UProceduralFoliageSpawner::CreateProceduralFoliageInstances

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 31 · function

```
void UProceduralFoliageSpawner::CreateProceduralFoliageInstances()
```

AST · строки 31–38

```
33 Перебор — for (FFoliageTypeObject& FoliageTypeObject : FoliageTypes)
36   Вызывает FoliageTypeObject.RefreshInstance()
```

<a id="sym-1429403"></a>

## UProceduralFoliageSpawner::SetClean

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 40 · function

```
void UProceduralFoliageSpawner::SetClean()
```

AST · строки 40–46

```
42 Перебор — for (FFoliageTypeObject& FoliageTypeObject : FoliageTypes)
44   Вызывает FoliageTypeObject.SetClean()
```

<a id="sym-1429404"></a>

## UProceduralFoliageSpawner::Serialize

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 52 · function

```
void UProceduralFoliageSpawner::Serialize(FArchive & Ar)
```

AST · строки 52–57

```
54 Вызывает Super::Serialize(Ar)
56 Вызывает Ar.UsingCustomVersion(FProceduralFoliageCustomVersion::GUID)
```

<a id="sym-1429405"></a>

## UProceduralFoliageSpawner::Empty

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 59 · function

```
void UProceduralFoliageSpawner::Empty()
```

AST · строки 59–70

```
61 Перебор — for (TWeakObjectPtr<UProceduralFoliageTile>& WeakTile : PrecomputedTiles)
63   Если (UProceduralFoliageTile* Tile = WeakTile.Get())
65     Вызывает Tile->Empty()
69 Вызывает PrecomputedTiles.Empty()
```

<a id="sym-1429406"></a>

## UProceduralFoliageSpawner::GetRandomTile

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 72 · function

```
const UProceduralFoliageTile * UProceduralFoliageSpawner::GetRandomTile(int32 X,int32 Y)
```

AST · строки 72–91

```
74 Если (PrecomputedTiles.Num())
77   Объявляет — FRandomStream HashStream;
79   Вызывает HashStream.Initialize(X)
80   Объявляет — const float XRand = HashStream.FRand();
82   Вызывает HashStream.Initialize(Y)
83   Объявляет — const float YRand = HashStream.FRand();
85   Объявляет — const int32 RandomNumber = static_cast<int32>(static_cast<float>(RAND_MAX) * XRand / (YRand + 0.01));
86   Объявляет — const int32 Idx = FMath::Clamp(RandomNumber % PrecomputedTiles.Num(), 0, PrecomputedTiles.Num() - 1);
87   Возвращает PrecomputedTiles[Idx].Get()
90 Возвращает nullptr
```

<a id="sym-1429407"></a>

## UProceduralFoliageSpawner::Simulate

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 93 · function

```
void UProceduralFoliageSpawner::Simulate(int32 NumSteps)
```

AST · строки 93–152

```
95 Вызывает RandomStream.Initialize(RandomSeed)
96 Вызывает CreateProceduralFoliageInstances()
98 Вызывает LastCancel.Increment()
100 Вызывает PrecomputedTiles.Empty()
101 Объявляет — TArray<TFuture< UProceduralFoliageTile* >> Futures;
103 Цикл — for (int i = 0; i < NumUniqueTiles; ++i)
105   Объявляет — UProceduralFoliageTile* NewTile = NewObject<UProceduralFoliageTile>(this);
106   Объявляет — const int32 RandomNumber = GetRandomNumber();
107   Объявляет — const int32 LastCancelInit = LastCancel.GetValue();
109   Вызывает Futures.Add(Async(EAsyncExecution::ThreadPool, [this, NewTile, RandomNumber, NumSteps, LastCancelInit]() { NewTile->Simulate(this, RandomNumber, NumSteps, LastCancelInit); return NewTile; }))
116 Объявляет — const FText StatusMessage = LOCTEXT("SimulateProceduralFoliage", "Simulate ProceduralFoliage...");
117 Вызывает GWarn->BeginSlowTask(StatusMessage, true, true)
119 Объявляет — const int32 TotalTasks = Futures.Num();
121 Объявляет — bool bCancelled = false;
123 Цикл — for (int32 FutureIdx = 0; FutureIdx < Futures.Num(); ++FutureIdx)
126   Цикл с условием — while (Futures[FutureIdx].WaitFor(FTimespan::FromMilliseconds(100.0)) == false)
128     Вызывает GWarn->StatusUpdate(FutureIdx, TotalTasks, LOCTEXT("SimulateProceduralFoliage", "Simulate ProceduralFoliage..."))
130     Если (GWarn->ReceivedUserCancel() && bCancelled == false)
133       Вызывает LastCancel.Increment()
134       Записывает в bCancelled значение true
139   Вызывает PrecomputedTiles.Add(Futures[FutureIdx].Get())
142 Вызывает GWarn->EndSlowTask()
144 Если (bCancelled)
146   Вызывает PrecomputedTiles.Empty()
148 Иначе
150   Вызывает SetClean()
```

<a id="sym-1429408"></a>

## UProceduralFoliageSpawner::Simulate::__anon52e1f5010102

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 110 · function

```
UProceduralFoliageSpawner::Simulate::__anon52e1f5010102()
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [this, NewTile, RandomNumber, NumSteps, LastCancelInit]
111 Вызывает NewTile->Simulate(this, RandomNumber, NumSteps, LastCancelInit)
112 Возвращает NewTile
```

<a id="sym-1429409"></a>

## UProceduralFoliageSpawner::GetRandomNumber

Source/Runtime/Foliage/Private/ProceduralFoliageSpawner.cpp, строка 154 · function

```
int32 UProceduralFoliageSpawner::GetRandomNumber()
```

AST · строки 154–157

```
156 Возвращает static_cast<int32>(RandomStream.FRand() * float(RAND_MAX))
```

<a id="sym-1429410"></a>

## UProceduralFoliageTile::UProceduralFoliageTile

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 12 · function

```
UProceduralFoliageTile::UProceduralFoliageTile(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1429411"></a>

## UProceduralFoliageTile::HandleOverlaps

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 18 · function

```
bool UProceduralFoliageTile::HandleOverlaps(FProceduralFoliageInstance * Instance)
```

AST · строки 18–60

```
24 Объявляет — bool bSurvived = true;
25 Объявляет — TArray<FProceduralFoliageOverlap> Overlaps;
26 Вызывает Broadphase.GetOverlaps(Instance, Overlaps)
29 Перебор — for (const FProceduralFoliageOverlap& Overlap : Overlaps)
31   Объявляет — FProceduralFoliageInstance* Dominated = FProceduralFoliageInstance::Domination(Overlap.A, Overlap.B, Overlap.OverlapType);
32   Если (Dominated == Instance)
34     Записывает в bSurvived значение false
35     Выходит из ближайшего цикла или switch — break;
39 Если (bSurvived)
41   Перебор — for (const FProceduralFoliageOverlap& Overlap : Overlaps)
43     Если (FProceduralFoliageInstance* Dominated = FProceduralFoliageInstance::Domination(Overlap.A, Overlap.B, Overlap.OverlapType))
46       Вызывает check(Dominated != Instance)
49       Вызывает MarkPendingRemoval(Dominated)
53 Иначе
56   Вызывает MarkPendingRemoval(Instance)
59 Возвращает bSurvived
```

<a id="sym-1429412"></a>

## UProceduralFoliageTile::NewSeed

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 62 · function

```
FProceduralFoliageInstance * UProceduralFoliageTile::NewSeed(const FVector & Location,float Scale,const UFoliageType * Type,float InAge,bool bBlocker)
```

AST · строки 62–96

```
64 Объявляет — const float InitRadius = Type->GetMaxRadius() * Scale;
66 Объявляет — FProceduralFoliageInstance* NewInst = new FProceduralFoliageInstance();
67 Записывает в NewInst->Location значение Location
70 Объявляет — FRandomStream LocalStream = RandomStream;
71 Вызывает RandomStream.GetUnsignedInt()
73 Объявляет — FRotator Rotation = {0,0,0};
74 Записывает в Rotation.Yaw значение LocalStream.FRandRange(0, Type->RandomYaw ? 360 : 0)
75 Записывает в Rotation.Pitch значение LocalStream.FRandRange(0, Type->RandomPitchAngle)
76 Записывает в NewInst->Rotation значение FQuat(Rotation)
77 Записывает в NewInst->Age значение InAge
78 Записывает в NewInst->Type значение Type
79 Записывает в NewInst->Normal значение FVector(0, 0, 1)
80 Записывает в NewInst->Scale значение Scale
81 Записывает в NewInst->bBlocker значение bBlocker
84 Объявляет — bool bSucceedsAgainstAABBCheck = Broadphase.TestAgainstAABB(NewInst);
85 Если (bSucceedsAgainstAABBCheck)
88   Вызывает Broadphase.Insert(NewInst)
89   Объявляет — const bool bSurvived = HandleOverlaps(NewInst);
90   Возвращает bSurvived ? NewInst : nullptr
92 Иначе
94   Возвращает nullptr
```

<a id="sym-1429413"></a>

## GetSeedMinDistance

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 98 · function

```
float GetSeedMinDistance(const FProceduralFoliageInstance * Instance,const float NewInstanceAge,const int32 SimulationStep)
```

AST · строки 98–112

```
100 Объявляет — const UFoliageType* Type = Instance->Type;
101 Объявляет — const int32 StepsLeft = static_cast<int32>(Type->MaxAge - SimulationStep);
102 Объявляет — const float InstanceMaxAge = Type->GetNextAge(Instance->Age, StepsLeft);
103 Объявляет — const float NewInstanceMaxAge = Type->GetNextAge(NewInstanceAge, StepsLeft);
105 Объявляет — const float InstanceMaxScale = Type->GetScaleForAge(InstanceMaxAge);
106 Объявляет — const float NewInstanceMaxScale = Type->GetScaleForAge(NewInstanceMaxAge);
108 Объявляет — const float InstanceMaxRadius = InstanceMaxScale * Type->GetMaxRadius();
109 Объявляет — const float NewInstanceMaxRadius = NewInstanceMaxScale * Type->GetMaxRadius();
111 Возвращает InstanceMaxRadius + NewInstanceMaxRadius
```

<a id="sym-1429414"></a>

## UProceduralFoliageTile::GetRandomGaussian

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 115 · function

```
float UProceduralFoliageTile::GetRandomGaussian()
```

AST · строки 115–123

```
117 Объявляет — const float Rand1 = FMath::Max<float>(RandomStream.FRand(), SMALL_NUMBER);
118 Объявляет — const float Rand2 = FMath::Max<float>(RandomStream.FRand(), SMALL_NUMBER);
119 Объявляет — const float SqrtLn = FMath::Sqrt(-2.f * FMath::Loge(Rand1));
120 Объявляет — const float Rand2TwoPi = Rand2 * 2.f * PI;
121 Объявляет — const float Z1 = SqrtLn * FMath::Cos(Rand2TwoPi);
122 Возвращает Z1
```

<a id="sym-1429415"></a>

## UProceduralFoliageTile::GetSeedOffset

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 125 · function

```
FVector UProceduralFoliageTile::GetSeedOffset(const UFoliageType * Type,float MinDistance)
```

AST · строки 125–137

```
128 Объявляет — const float MaxZScore = 1.64f;
129 Объявляет — const float Z1 = GetRandomGaussian();
130 Объявляет — const float Z1Clamped = FMath::Clamp(Z1, -MaxZScore, MaxZScore);
131 Объявляет — const float VariationDistance = Z1Clamped * Type->SpreadVariance / MaxZScore;
132 Объявляет — const float AverageDistance = MinDistance + Type->AverageSpreadDistance;
134 Объявляет — const float RandRad = FMath::Max<float>(RandomStream.FRand(), SMALL_NUMBER) * PI * 2.f;
135 Объявляет — const FVector Dir = FVector(FMath::Cos(RandRad), FMath::Sin(RandRad), 0);
136 Возвращает Dir * (AverageDistance + VariationDistance)
```

<a id="sym-1429416"></a>

## UProceduralFoliageTile::AgeSeeds

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 139 · function

```
void UProceduralFoliageTile::AgeSeeds()
```

AST · строки 139–174

```
141 Объявляет — TArray<FProceduralFoliageInstance*> NewSeeds;
142 Перебор — for (FProceduralFoliageInstance* Instance : InstancesSet)
144   Если (UserCancelled())
144     Завершает вызов без значения
145   Если (Instance->IsAlive())
147     Объявляет — const UFoliageType* Type = Instance->Type;
148     Если (SimulationStep <= Type->NumSteps && Type->GetSpawnsInShade() == bSimulateOnlyInShade)
150       Объявляет — const float CurrentAge = Instance->Age;
151       Объявляет — const float NewAge = Type->GetNextAge(Instance->Age, 1);
152       Объявляет — const float NewScale = Type->GetScaleForAge(NewAge);
154       Объявляет — const FVector Location = Instance->Location;
157       Вызывает MarkPendingRemoval(Instance)
158       Если (FProceduralFoliageInstance* Inst = NewSeed(Location, NewScale, Type, NewAge))
160         Вызывает NewSeeds.Add(Inst)
167 Перебор — for (FProceduralFoliageInstance* Seed : NewSeeds)
169   Вызывает InstancesSet.Add(Seed)
173 Вызывает FlushPendingRemovals()
```

<a id="sym-1429417"></a>

## UProceduralFoliageTile::SpreadSeeds

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 176 · function

```
void UProceduralFoliageTile::SpreadSeeds(TArray<FProceduralFoliageInstance * > & NewSeeds)
```

AST · строки 176–211

```
178 Перебор — for (FProceduralFoliageInstance* Inst : InstancesSet)
180   Если (UserCancelled())
180     Завершает вызов без значения
181   Если (Inst->IsAlive() == false)
185     Переходит к следующей итерации — continue;
188   Объявляет — const UFoliageType* Type = Inst->Type;
190   Если (SimulationStep <= Type->NumSteps && Type->GetSpawnsInShade() == bSimulateOnlyInShade)
192     Цикл — for (int32 i = 0; i < Type->SeedsPerStep; ++i)
195       Объявляет — const float NewAge = Type->GetInitAge(RandomStream);
196       Объявляет — const float NewScale = Type->GetScaleForAge(NewAge);
197       Объявляет — const float MinDistanceToClear = GetSeedMinDistance(Inst, NewAge, SimulationStep);
198       Объявляет — const FVector GlobalOffset = GetSeedOffset(Type, MinDistanceToClear);
200       Если (GlobalOffset.SizeSquared2D() + SMALL_NUMBER > MinDistanceToClear*MinDistanceToClear)
202         Объявляет — const FVector NewLocation = GlobalOffset + Inst->Location;
203         Если (FProceduralFoliageInstance* NewInstance = NewSeed(NewLocation, NewScale, Type, NewAge))
205           Вызывает NewSeeds.Add(NewInstance)
```

<a id="sym-1429418"></a>

## UProceduralFoliageTile::AddRandomSeeds

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 213 · function

```
void UProceduralFoliageTile::AddRandomSeeds(TArray<FProceduralFoliageInstance * > & OutInstances)
```

AST · строки 213–330

```
215 Объявляет — const float SizeTenM2 = ( FoliageSpawner->TileSize * FoliageSpawner->TileSize ) / ( 1000.f * 1000.f );
217 Объявляет — TMap<int32,float> MaxShadeRadii;
218 Объявляет — TMap<int32, float> MaxCollisionRadii;
219 Объявляет — TMap<const UFoliageType*, int32> SeedsLeftMap;
220 Объявляет — TMap<const UFoliageType*, FRandomStream> RandomStreamPerType;
222 Объявляет — TArray<const UFoliageType*> TypesToSeed;
224 Перебор — for (const FFoliageTypeObject& FoliageTypeObject : FoliageSpawner->GetFoliageTypes())
226   Если (UserCancelled())
226     Завершает вызов без значения
227   Объявляет — const UFoliageType* TypeInstance = FoliageTypeObject.GetInstance();
228   Если (TypeInstance && TypeInstance->GetSpawnsInShade() == bSimulateOnlyInShade)
231     Объявляет — const int32 NumSeeds = FMath::RoundToInt(TypeInstance->GetSeedDensitySquared() * SizeTenM2);
232     Вызывает SeedsLeftMap.Add(TypeInstance, NumSeeds)
233     Если (NumSeeds > 0)
235       Вызывает TypesToSeed.Add(TypeInstance)
240     Вызывает RandomStreamPerType.Add(TypeInstance, FRandomStream(TypeInstance->DistributionSeed + FoliageSpawner->RandomSeed + RandomSeed))
244     Объявляет — const int32 DistributionSeed = TypeInstance->DistributionSeed;
245     Объявляет — const float MaxScale = TypeInstance->GetScaleForAge(TypeInstance->MaxAge);
246     Объявляет — const float TypeMaxCollisionRadius = MaxScale * TypeInstance->CollisionRadius;
247     Если (float* MaxRadius = MaxCollisionRadii.Find(DistributionSeed))
249       Записывает в *MaxRadius значение FMath::Max(*MaxRadius, TypeMaxCollisionRadius)
251     Иначе
253       Вызывает MaxCollisionRadii.Add(DistributionSeed, TypeMaxCollisionRadius)
256     Объявляет — const float TypeMaxShadeRadius = MaxScale * TypeInstance->ShadeRadius;
257     Если (float* MaxRadius = MaxShadeRadii.Find(DistributionSeed))
259       Записывает в *MaxRadius значение FMath::Max(*MaxRadius, TypeMaxShadeRadius)
261     Иначе
263       Вызывает MaxShadeRadii.Add(DistributionSeed, TypeMaxShadeRadius)
270 Объявляет — int32 TypeIdx = -1;
271 Объявляет — const int32 NumTypes = TypesToSeed.Num();
272 Объявляет — int32 TypesLeftToSeed = NumTypes;
273 Объявляет — const int32 LastShadeCastingIndex = InstancesArray.Num() - 1;
274 Цикл с условием — while (TypesLeftToSeed > 0)
276   Если (UserCancelled())
276     Завершает вызов без значения
277   Записывает в TypeIdx значение (TypeIdx + 1) % NumTypes
279   Если (const UFoliageType* Type = TypesToSeed[TypeIdx])
281     Объявляет — int32& SeedsLeft = SeedsLeftMap.FindChecked(Type);
282     Если (SeedsLeft == 0)
284       Переходит к следующей итерации — continue;
287     Объявляет — const float NewAge = Type->GetInitAge(RandomStream);
288     Объявляет — const float Scale = Type->GetScaleForAge(NewAge);
290     Объявляет — FRandomStream& TypeRandomStream = RandomStreamPerType.FindChecked(Type);
291     Объявляет — FVector::FReal InitX = 0.f;
292     Объявляет — FVector::FReal InitY = 0.f;
293     Объявляет — float NeededRadius = 0.f;
295     Если (bSimulateOnlyInShade && LastShadeCastingIndex >= 0)
297       Объявляет — const int32 InstanceSpawnerIdx = TypeRandomStream.RandRange(0, LastShadeCastingIndex);
298       Объявляет — const FProceduralFoliageInstance& Spawner = InstancesArray[InstanceSpawnerIdx];
299       Записывает в InitX значение Spawner.Location.X
300       Записывает в InitY значение Spawner.Location.Y
301       Записывает в NeededRadius значение Spawner.GetCollisionRadius() * (Scale + Spawner.Type->GetScaleForAge(Spawner.Age))
303     Иначе
305       Записывает в InitX значение TypeRandomStream.FRandRange(0, FoliageSpawner->TileSize)
306       Записывает в InitY значение TypeRandomStream.FRandRange(0, FoliageSpawner->TileSize)
307       Записывает в NeededRadius значение MaxShadeRadii.FindRef(Type->DistributionSeed)
310     Объявляет — const FVector::FReal Rad = RandomStream.FRandRange(0, PI*2.f);
313     Объявляет — const FVector GlobalOffset = (RandomStream.FRandRange(0, Type->MaxInitialSeedOffset) + NeededRadius) * FVector(FMath::Cos(Rad), FMath::Sin(Rad), 0.f);
315     Объявляет — const FVector::FReal X = InitX + GlobalOffset.X;
316     Объявляет — const FVector::FReal Y = InitY + GlobalOffset.Y;
318     Если (FProceduralFoliageInstance* NewInst = NewSeed(FVector(X, Y, 0.f), Scale, Type, NewAge))
320       Вызывает OutInstances.Add(NewInst)
323     Операция — --SeedsLeft
324     Если (SeedsLeft == 0)
326       Операция — --TypesLeftToSeed
```

<a id="sym-1429419"></a>

## UProceduralFoliageTile::MarkPendingRemoval

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 332 · function

```
void UProceduralFoliageTile::MarkPendingRemoval(FProceduralFoliageInstance * ToRemove)
```

AST · строки 332–340

```
334 Если (ToRemove->IsAlive())
336   Вызывает Broadphase.Remove(ToRemove)
337   Вызывает ToRemove->TerminateInstance()
338   Вызывает PendingRemovals.Add(ToRemove)
```

<a id="sym-1429420"></a>

## UProceduralFoliageTile::RemoveInstances

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 342 · function

```
void UProceduralFoliageTile::RemoveInstances()
```

AST · строки 342–351

```
344 Перебор — for (FProceduralFoliageInstance* Inst : InstancesSet)
346   Вызывает MarkPendingRemoval(Inst)
349 Вызывает InstancesArray.Empty()
350 Вызывает FlushPendingRemovals()
```

<a id="sym-1429421"></a>

## UProceduralFoliageTile::InstancesToArray

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 353 · function

```
void UProceduralFoliageTile::InstancesToArray()
```

AST · строки 353–364

```
355 Вызывает InstancesArray.Empty(InstancesSet.Num())
356 Перебор — for (FProceduralFoliageInstance* FromInst : InstancesSet)
359   Если (FromInst->bBlocker == false)
361     Операция — new(InstancesArray)FProceduralFoliageInstance(*FromInst)
```

<a id="sym-1429422"></a>

## UProceduralFoliageTile::RemoveInstance

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 366 · function

```
void UProceduralFoliageTile::RemoveInstance(FProceduralFoliageInstance * ToRemove)
```

AST · строки 366–376

```
368 Если (ToRemove->IsAlive())
370   Вызывает Broadphase.Remove(ToRemove)
371   Вызывает ToRemove->TerminateInstance()
374 Вызывает InstancesSet.Remove(ToRemove)
375 Операция — delete ToRemove
```

<a id="sym-1429423"></a>

## UProceduralFoliageTile::FlushPendingRemovals

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 378 · function

```
void UProceduralFoliageTile::FlushPendingRemovals()
```

AST · строки 378–386

```
380 Перебор — for (FProceduralFoliageInstance* ToRemove : PendingRemovals)
382   Вызывает RemoveInstance(ToRemove)
385 Вызывает PendingRemovals.Empty()
```

<a id="sym-1429424"></a>

## UProceduralFoliageTile::InitSimulation

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 388 · function

```
void UProceduralFoliageTile::InitSimulation(const UProceduralFoliageSpawner * InFoliageSpawner,const int32 InRandomSeed)
```

AST · строки 388–395

```
390 Записывает в RandomSeed значение InRandomSeed
391 Вызывает RandomStream.Initialize(RandomSeed)
392 Записывает в FoliageSpawner значение InFoliageSpawner
393 Записывает в SimulationStep значение 0
394 Записывает в Broadphase значение FProceduralFoliageBroadphase(FoliageSpawner->TileSize, FoliageSpawner->MinimumQuadTreeSize)
```

<a id="sym-1429425"></a>

## UProceduralFoliageTile::UserCancelled

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 397 · function

```
bool UProceduralFoliageTile::UserCancelled() const
```

AST · строки 397–400

```
399 Возвращает FoliageSpawner->LastCancel.GetValue() != LastCancel
```

<a id="sym-1429426"></a>

## UProceduralFoliageTile::StepSimulation

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 403 · function

```
void UProceduralFoliageTile::StepSimulation()
```

AST · строки 403–420

```
405 Если (UserCancelled())
405   Завершает вызов без значения
406 Объявляет — TArray<FProceduralFoliageInstance*> NewInstances;
407 Если (SimulationStep == 0)
409   Вызывает AddRandomSeeds(NewInstances)
411 Иначе
413   Вызывает AgeSeeds()
414   Вызывает SpreadSeeds(NewInstances)
417 Вызывает InstancesSet.Append(NewInstances)
419 Вызывает FlushPendingRemovals()
```

<a id="sym-1429427"></a>

## UProceduralFoliageTile::RunSimulation

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 422 · function

```
void UProceduralFoliageTile::RunSimulation(const int32 MaxNumSteps,bool bOnlyInShade)
```

AST · строки 422–449

```
424 Объявляет — int32 MaxSteps = 0;
426 Перебор — for (const FFoliageTypeObject& FoliageTypeObject : FoliageSpawner->GetFoliageTypes())
428   Объявляет — const UFoliageType* TypeInstance = FoliageTypeObject.GetInstance();
429   Если (TypeInstance && TypeInstance->GetSpawnsInShade() == bOnlyInShade)
431     Записывает в MaxSteps значение FMath::Max(MaxSteps, TypeInstance->NumSteps + 1)
435 Если (MaxNumSteps >= 0)
437   Записывает в MaxSteps значение FMath::Min(MaxSteps, MaxNumSteps)
440 Записывает в SimulationStep значение 0
441 Записывает в bSimulateOnlyInShade значение bOnlyInShade
442 Цикл — for (int32 Step = 0; Step < MaxSteps; ++Step)
444   Вызывает StepSimulation()
445   Операция — ++SimulationStep
448 Вызывает InstancesToArray()
```

<a id="sym-1429428"></a>

## UProceduralFoliageTile::Simulate

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 451 · function

```
void UProceduralFoliageTile::Simulate(const UProceduralFoliageSpawner * InFoliageSpawner,const int32 InRandomSeed,const int32 MaxNumSteps,const int32 InLastCancel)
```

AST · строки 451–458

```
453 Записывает в LastCancel значение InLastCancel
454 Вызывает InitSimulation(InFoliageSpawner, InRandomSeed)
456 Вызывает RunSimulation(MaxNumSteps, false)
457 Вызывает RunSimulation(MaxNumSteps, true)
```

<a id="sym-1429429"></a>

## UProceduralFoliageTile::BeginDestroy

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 461 · function

```
void UProceduralFoliageTile::BeginDestroy()
```

AST · строки 461–465

```
463 Вызывает Super::BeginDestroy()
464 Вызывает RemoveInstances()
```

<a id="sym-1429430"></a>

## UProceduralFoliageTile::ExtractDesiredInstances

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 467 · function

```
void UProceduralFoliageTile::ExtractDesiredInstances(TArray<FDesiredFoliageInstance> & OutInstances,const FTransform & WorldTM,const FVector2D & ActorVolumeLocation,FVector::FReal ActorVolumeMaxExtent,const FGuid & ProceduralGuid,const FVector::FReal HalfHeight,const FBodyInstance * VolumeBodyInstance,bool bEmptyTileInfo)
```

AST · строки 467–501

```
469 Вызывает InstancesToArray()
471 Объявляет — const FCollisionQueryParams Params(NAME_None, FCollisionQueryParams::GetUnknownStatId(), true);
472 Объявляет — FHitResult Hit;
474 Вызывает OutInstances.Reserve(InstancesSet.Num())
475 Перебор — for (const FProceduralFoliageInstance& Instance : InstancesArray)
477   Объявляет — FVector StartRay = Instance.Location + WorldTM.GetLocation();
478   Обновляет StartRay.Z операцией += с HalfHeight
479   Объявляет — FVector EndRay = StartRay;
480   Обновляет EndRay.Z операцией -= с (HalfHeight*2.f + 10.f)
483   Объявляет — FVector2D Position(StartRay);
484   Если (Instance.Type->DensityFalloff.IsInstanceFiltered(Position, ActorVolumeLocation, ActorVolumeMaxExtent))
486     Переходит к следующей итерации — continue;
489   Объявляет — FDesiredFoliageInstance* DesiredInst = new (OutInstances)FDesiredFoliageInstance(StartRay, EndRay, Instance.Type, Instance.GetMaxRadius());
490   Записывает в DesiredInst->Rotation значение Instance.Rotation
491   Записывает в DesiredInst->ProceduralGuid значение ProceduralGuid
492   Записывает в DesiredInst->Age значение Instance.Age
493   Записывает в DesiredInst->ProceduralVolumeBodyInstance значение VolumeBodyInstance
494   Записывает в DesiredInst->PlacementMode значение EFoliagePlacementMode::Procedural
497 Если (bEmptyTileInfo)
499   Вызывает Empty()
```

<a id="sym-1429431"></a>

## UProceduralFoliageTile::CopyInstancesToTile

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 503 · function

```
void UProceduralFoliageTile::CopyInstancesToTile(UProceduralFoliageTile * ToTile,const FBox2D & LocalAABB,const FTransform & RelativeTM,const float Overlap) const
```

AST · строки 503–515

```
507 Объявляет — TArray<FProceduralFoliageInstance*> InstancesIncludingOverlap;
508 Объявляет — const FBox2D OuterLocalAABB(LocalAABB.Min, LocalAABB.Max + Overlap);
511 Вызывает GetInstancesInAABB(OuterLocalAABB, InstancesIncludingOverlap)
514 Вызывает ToTile->AddInstances(InstancesIncludingOverlap, RelativeTM, LocalAABB)
```

<a id="sym-1429432"></a>

## UProceduralFoliageTile::Empty

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 517 · function

```
void UProceduralFoliageTile::Empty()
```

AST · строки 517–529

```
519 Вызывает Broadphase.Empty()
520 Вызывает InstancesArray.Empty()
522 Перебор — for (FProceduralFoliageInstance* Inst : InstancesSet)
524   Операция — delete Inst
527 Вызывает InstancesSet.Empty()
528 Вызывает PendingRemovals.Empty()
```

<a id="sym-1429433"></a>

## UProceduralFoliageTile::GetResourceSizeEx

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 531 · function

```
void UProceduralFoliageTile::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 531–541

```
533 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
535 Перебор — for (FProceduralFoliageInstance* Inst : InstancesSet)
537   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(sizeof(FProceduralFoliageInstance))
```

<a id="sym-1429434"></a>

## UProceduralFoliageTile::GetInstancesInAABB

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 544 · function

```
void UProceduralFoliageTile::GetInstancesInAABB(const FBox2D & LocalAABB,TArray<FProceduralFoliageInstance * > & OutInstances,bool bFullyContainedOnly) const
```

AST · строки 544–567

```
546 Объявляет — TArray<FProceduralFoliageInstance*> InstancesInAABB;
547 Вызывает Broadphase.GetInstancesInBox(LocalAABB, InstancesInAABB)
549 Вызывает OutInstances.Reserve(OutInstances.Num() + InstancesInAABB.Num())
550 Перебор — for (FProceduralFoliageInstance* Inst : InstancesInAABB)
552   Объявляет — const float Rad = Inst->GetMaxRadius();
553   Объявляет — const FVector& Location = Inst->Location;
555   Если (!bFullyContainedOnly || (Location.X - Rad >= LocalAABB.Min.X && Location.X + Rad <= LocalAABB.Max.X && Location.Y - Rad >= LocalAABB.Min.Y && Location.Y + Rad <= LocalAABB.Max.Y))
557     Вызывает OutInstances.Add(Inst)
563 Вызывает OutInstances.Sort([](const FProceduralFoliageInstance& A, const FProceduralFoliageInstance& B) { return (B.Location.X == A.Location.X) ? (B.Location.Y > A.Location.Y) : (B.Location.X > A.Location.X); })
```

<a id="sym-1429435"></a>

## UProceduralFoliageTile::GetInstancesInAABB::__anon2bb3c26f0102

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 564 · function

```
UProceduralFoliageTile::GetInstancesInAABB::__anon2bb3c26f0102(const FProceduralFoliageInstance& A, const FProceduralFoliageInstance& B)
```

Лямбда AST · строки 564–566

```
563 Захват лямбды — []
565 Возвращает (B.Location.X == A.Location.X) ? (B.Location.Y > A.Location.Y) : (B.Location.X > A.Location.X)
```

<a id="sym-1429436"></a>

## UProceduralFoliageTile::AddInstances

Source/Runtime/Foliage/Private/ProceduralFoliageTile.cpp, строка 569 · function

```
void UProceduralFoliageTile::AddInstances(const TArray<FProceduralFoliageInstance * > & NewInstances,const FTransform & RelativeTM,const FBox2D & InnerLocalAABB)
```

AST · строки 569–593

```
571 Перебор — for (const FProceduralFoliageInstance* Inst : NewInstances)
574   Объявляет — const FVector& Location = Inst->Location;
575   Объявляет — const float Radius = Inst->GetMaxRadius();
580   Объявляет — const bool bIsOutsideInnerLocalAABB = Location.X + Radius <= InnerLocalAABB.Min.X || Location.X - Radius > InnerLocalAABB.Max.X || Location.Y + Radius <= InnerLocalAABB.Min.Y || Location.Y - Radius > InnerLocalAABB.Max.Y;
585   Объявляет — const FVector NewLocation = RelativeTM.TransformPosition(Inst->Location);
586   Если (FProceduralFoliageInstance* NewInst = NewSeed(NewLocation, Inst->Scale, Inst->Type, Inst->Age, bIsOutsideInnerLocalAABB))
588     Вызывает InstancesSet.Add(NewInst)
592 Вызывает FlushPendingRemovals()
```

<a id="sym-1429437"></a>

## AProceduralFoliageVolume::AProceduralFoliageVolume

Source/Runtime/Foliage/Private/ProceduralFoliageVolume.cpp, строка 12 · function

```
AProceduralFoliageVolume::AProceduralFoliageVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–27

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в ProceduralComponent значение ObjectInitializer.CreateDefaultSubobject<UProceduralFoliageComponent>(this, TEXT("ProceduralFoliageComponent"))
16 Вызывает ProceduralComponent->SetSpawningVolume(this)
18 Если (UBrushComponent* MyBrushComponent = GetBrushComponent())
20   Вызывает MyBrushComponent->SetCollisionObjectType(ECC_WorldStatic)
21   Вызывает MyBrushComponent->SetCollisionResponseToAllChannels(ECR_Ignore)
25   Вызывает MyBrushComponent->SetGenerateOverlapEvents(false)
```

<a id="sym-1429438"></a>

## AProceduralFoliageVolume::PostRegisterAllComponents

Source/Runtime/Foliage/Private/ProceduralFoliageVolume.cpp, строка 30 · function

```
void AProceduralFoliageVolume::PostRegisterAllComponents()
```

AST · строки 30–38

```
32 Вызывает Super::PostRegisterAllComponents()
34 Если (!GetWorld()->IsGameWorld() && GetWorld()->IsPartitionedWorld() && !WorldPartitionActorLoader)
36   Записывает в WorldPartitionActorLoader значение new FLoaderAdapterActor(this)
```

<a id="sym-1429439"></a>

## AProceduralFoliageVolume::BeginDestroy

Source/Runtime/Foliage/Private/ProceduralFoliageVolume.cpp, строка 40 · function

```
void AProceduralFoliageVolume::BeginDestroy()
```

AST · строки 40–49

```
42 Если (WorldPartitionActorLoader)
44   Операция — delete WorldPartitionActorLoader
45   Записывает в WorldPartitionActorLoader значение nullptr
48 Вызывает Super::BeginDestroy()
```

<a id="sym-1429440"></a>

## AProceduralFoliageVolume::GetLoaderAdapter

Source/Runtime/Foliage/Private/ProceduralFoliageVolume.cpp, строка 51 · function

```
IWorldPartitionActorLoaderInterface::ILoaderAdapter * AProceduralFoliageVolume::GetLoaderAdapter()
```

AST · строки 51–54

```
53 Возвращает WorldPartitionActorLoader
```

<a id="sym-1429441"></a>

## AProceduralFoliageVolume::PostEditImport

Source/Runtime/Foliage/Private/ProceduralFoliageVolume.cpp, строка 56 · function

```
void AProceduralFoliageVolume::PostEditImport()
```

Передаёт управление ProceduralComponent->SetSpawningVolume с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 56–60

```
59 Вызывает ProceduralComponent->SetSpawningVolume(this)
```

<a id="sym-1429442"></a>

## AProceduralFoliageVolume::GetReferencedContentObjects

Source/Runtime/Foliage/Private/ProceduralFoliageVolume.cpp, строка 62 · function

```
bool AProceduralFoliageVolume::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 62–71

```
64 Вызывает Super::GetReferencedContentObjects(Objects)
66 Если (ProceduralComponent && ProceduralComponent->FoliageSpawner)
68   Вызывает Objects.Add(ProceduralComponent->FoliageSpawner)
70 Возвращает true
```

<a id="sym-1429443"></a>

## FFoliageHelper::GetFoliageActorInstanceTag

Source/Runtime/Foliage/Public/FoliageHelper.h, строка 15 · function

```
FName FFoliageHelper::GetFoliageActorInstanceTag()
```

AST · строки 15–19

```
17 Объявляет — static FName NAME_FoliageActorInstanceTag("FoliageActorInstance");
18 Возвращает NAME_FoliageActorInstanceTag
```

<a id="sym-1429444"></a>

## FFoliageHelper::SetIsOwnedByFoliage

Source/Runtime/Foliage/Public/FoliageHelper.h, строка 21 · function

```
void FFoliageHelper::SetIsOwnedByFoliage(AActor * InActor,bool bOwned=true)
```

AST · строки 21–35

```
23 Если (InActor)
25   Объявляет — FSetActorHiddenInSceneOutliner SetHidden(InActor, bOwned);
26   Если (bOwned)
28     Вызывает InActor->Tags.AddUnique(GetFoliageActorInstanceTag())
30   Иначе
32     Вызывает InActor->Tags.Remove(GetFoliageActorInstanceTag())
```

<a id="sym-1429445"></a>

## FFoliageHelper::IsOwnedByFoliage

Source/Runtime/Foliage/Public/FoliageHelper.h, строка 37 · function

```
bool FFoliageHelper::IsOwnedByFoliage(const AActor * InActor)
```

AST · строки 37–40

```
39 Возвращает InActor && InActor->ActorHasTag(GetFoliageActorInstanceTag())
```

<a id="sym-1429446"></a>

## FFoliageInstanceBaseInfo::FFoliageInstanceBaseInfo

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 26 · prototype

```
FFoliageInstanceBaseInfo::FFoliageInstanceBaseInfo()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428977)

Комментарий исходника

```
tors
```

<a id="sym-1429447"></a>

## FFoliageInstanceBaseInfo::FFoliageInstanceBaseInfo

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 27 · prototype

```
FFoliageInstanceBaseInfo::FFoliageInstanceBaseInfo(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428978)

<a id="sym-1429448"></a>

## FFoliageInstanceBaseInfo::UpdateLocationFromComponent

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 30 · prototype

```
void FFoliageInstanceBaseInfo::UpdateLocationFromComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428979)

Комментарий исходника

```
Cache the location and rotation from the actor
```

<a id="sym-1429449"></a>

## FFoliageInstanceBaseCache::FFoliageInstanceBaseCache

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 47 · prototype

```
FFoliageInstanceBaseCache::FFoliageInstanceBaseCache()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428981)

<a id="sym-1429450"></a>

## FFoliageInstanceBaseCache::AddInstanceBaseId

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 50 · prototype

```
FFoliageInstanceBaseId FFoliageInstanceBaseCache::AddInstanceBaseId(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428983)

Комментарий исходника

```
Adds new base to cache and/or returns existing base Id
```

<a id="sym-1429451"></a>

## FFoliageInstanceBaseCache::GetInstanceBaseId

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 53 · prototype

```
FFoliageInstanceBaseId FFoliageInstanceBaseCache::GetInstanceBaseId(UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428984)

Комментарий исходника

```
Returns Id for a registered base component, invalid Id otherwise
```

<a id="sym-1429452"></a>

## FFoliageInstanceBaseCache::GetInstanceBaseId

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 56 · prototype

```
FFoliageInstanceBaseId FFoliageInstanceBaseCache::GetInstanceBaseId(const FFoliageInstanceBasePtr & BasePtr) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428985)

Комментарий исходника

```
Returns Id for a registered base component, invalid Id otherwise
```

<a id="sym-1429453"></a>

## FFoliageInstanceBaseCache::GetInstanceBasePtr

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 59 · prototype

```
FFoliageInstanceBasePtr FFoliageInstanceBaseCache::GetInstanceBasePtr(FFoliageInstanceBaseId BaseId) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428986)

Комментарий исходника

```
Returns registered base component for specified Id, null otherwise
```

<a id="sym-1429454"></a>

## FFoliageInstanceBaseCache::GetInstanceBaseInfo

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 62 · prototype

```
FFoliageInstanceBaseInfo FFoliageInstanceBaseCache::GetInstanceBaseInfo(FFoliageInstanceBaseId BaseId) const
```

[Разбор связанной реализации](symbols-1429.md#sym-1428987)

Комментарий исходника

```
Returns base info for registered Id
```

<a id="sym-1429455"></a>

## FFoliageInstanceBaseCache::UpdateInstanceBaseInfoTransform

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 65 · prototype

```
FFoliageInstanceBaseInfo FFoliageInstanceBaseCache::UpdateInstanceBaseInfoTransform(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428988)

Комментарий исходника

```
Updates base info for a specified base component and returns updated info
```

<a id="sym-1429456"></a>

## FFoliageInstanceBaseCache::CompactInstanceBaseCache

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 68 · prototype

```
void FFoliageInstanceBaseCache::CompactInstanceBaseCache(AInstancedFoliageActor * IFA)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428989)

Комментарий исходника

```
Compacts cross-level references, removing dead links
```

<a id="sym-1429457"></a>

## FFoliageInstanceBaseCache::UpdateInstanceBaseCachedTransforms

Source/Runtime/Foliage/Public/FoliageInstanceBase.h, строка 71 · prototype

```
void FFoliageInstanceBaseCache::UpdateInstanceBaseCachedTransforms()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428990)

Комментарий исходника

```
Refreshes base component transforms cache
```

<a id="sym-1429458"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_SevenParams

Source/Runtime/Foliage/Public/FoliageInstancedStaticMeshComponent.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_SevenParams(FInstancePointDamageSignature,int32,InstanceIndex,float,Damage,class AController *,InstigatedBy,FVector,HitLocation,FVector,ShotFromDirection,const class UDamageType *,DamageType,AActor *,DamageCauser)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstancePointDamageSignature,int32,InstanceIndex,float,Damage,class AController *,InstigatedBy,FVector,HitLocation,FVector,ShotFromDirection,const class UDamageType *,DamageType,AActor *,DamageCauser). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:107  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name, Param7Type Param7Name))
```

<a id="sym-1429459"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_SevenParams

Source/Runtime/Foliage/Public/FoliageInstancedStaticMeshComponent.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_SevenParams(FInstanceRadialDamageSignature,const TArray<int32> &,Instances,const TArray<float> &,Damages,class AController *,InstigatedBy,FVector,Origin,float,MaxRadius,const class UDamageType *,DamageType,AActor *,DamageCauser)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstanceRadialDamageSignature,const TArray<int32> &,Instances,const TArray<float> &,Damages,class AController *,InstigatedBy,FVector,Origin,float,MaxRadius,const class UDamageType *,DamageType,AActor *,DamageCauser). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:107  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name, Param6Type Param6Name, Param7Type Param7Name))
```

<a id="sym-1429460"></a>

## UFoliageInstancedStaticMeshComponent::ReceiveComponentDamage

Source/Runtime/Foliage/Public/FoliageInstancedStaticMeshComponent.h, строка 39 · prototype

```
void UFoliageInstancedStaticMeshComponent::ReceiveComponentDamage(float DamageAmount,FDamageEvent const & DamageEvent,AController * EventInstigator,AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429347)

<a id="sym-1429461"></a>

## UFoliageInstancedStaticMeshComponent::GetHiddenEditorViews

Source/Runtime/Foliage/Public/FoliageInstancedStaticMeshComponent.h, строка 43 · prototype

```
uint64 UFoliageInstancedStaticMeshComponent::GetHiddenEditorViews() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429348)

<a id="sym-1429462"></a>

## UFoliageInstancedStaticMeshComponent::PreEditChange

Source/Runtime/Foliage/Public/FoliageInstancedStaticMeshComponent.h, строка 44 · prototype

```
void UFoliageInstancedStaticMeshComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429346)

<a id="sym-1429463"></a>

## UFoliageInstancedStaticMeshComponent::SetGenerationGuid

Source/Runtime/Foliage/Public/FoliageInstancedStaticMeshComponent.h, строка 48 · function

```
void UFoliageInstancedStaticMeshComponent::SetGenerationGuid(const FGuid & InGuid)
```

Выполняет присваивание GenerationGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в GenerationGuid значение InGuid
```

<a id="sym-1429464"></a>

## UFoliageInstancedStaticMeshComponent::GetGenerationGuid

Source/Runtime/Foliage/Public/FoliageInstancedStaticMeshComponent.h, строка 49 · function

```
const FGuid & UFoliageInstancedStaticMeshComponent::GetGenerationGuid() const
```

Границы Ctags · строки 49–49

```
49 Возвращает GenerationGuid
```

<a id="sym-1429465"></a>

## IFoliageEditModuleBase::MoveSelectedFoliageToLevel

Source/Runtime/Foliage/Public/FoliageModule.h, строка 20 · prototype

```
void IFoliageEditModuleBase::MoveSelectedFoliageToLevel(ULevel * InTargetLevel)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429466"></a>

## IFoliageEditModuleBase::UpdateMeshList

Source/Runtime/Foliage/Public/FoliageModule.h, строка 22 · prototype

```
void IFoliageEditModuleBase::UpdateMeshList()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429467"></a>

## IFoliageEditModuleBase::CanMoveSelectedFoliageToLevel

Source/Runtime/Foliage/Public/FoliageModule.h, строка 23 · prototype

```
bool IFoliageEditModuleBase::CanMoveSelectedFoliageToLevel(ULevel * InTargetLevel) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429468"></a>

## IFoliageEditModuleBase::ShouldIgnoreComponentForBaseID

Source/Runtime/Foliage/Public/FoliageModule.h, строка 25 · prototype

```
bool IFoliageEditModuleBase::ShouldIgnoreComponentForBaseID(UActorComponent * InComponent) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429469"></a>

## IFoliageEditModuleBase::RegisterComponentBaseIDClassToIgnore

Source/Runtime/Foliage/Public/FoliageModule.h, строка 26 · prototype

```
void IFoliageEditModuleBase::RegisterComponentBaseIDClassToIgnore(TSubclassOf<UActorComponent> InClassToIgnore)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429470"></a>

## IFoliageEditModuleBase::UnregisterComponentBaseIDClassToIgnore

Source/Runtime/Foliage/Public/FoliageModule.h, строка 27 · prototype

```
void IFoliageEditModuleBase::UnregisterComponentBaseIDClassToIgnore(TSubclassOf<UActorComponent> InClassToUnregister)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429471"></a>

## IFoliageEditModuleBase::Get

Source/Runtime/Foliage/Public/FoliageModule.h, строка 29 · prototype

```
IFoliageEditModuleBase * IFoliageEditModuleBase::Get()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428992)

<a id="sym-1429472"></a>

## IFoliageEditModuleBase::SetFoliageEditModulePtr

Source/Runtime/Foliage/Public/FoliageModule.h, строка 35 · prototype

```
void IFoliageEditModuleBase::SetFoliageEditModulePtr(IFoliageEditModuleBase * InFoliageEditModulePtr)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428993)

<a id="sym-1429473"></a>

## UFoliageStatistics::FoliageOverlappingSphereCount

Source/Runtime/Foliage/Public/FoliageStatistics.h, строка 27 · prototype

```
int32 UFoliageStatistics::FoliageOverlappingSphereCount(UObject * WorldContextObject,const UStaticMesh * StaticMesh,FVector CenterPosition,float Radius)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428995)

Комментарий исходника

```
Counts how many foliage instances overlap a given sphere

@param	Mesh			The static mesh we are interested in counting
@param	CenterPosition	The center position of the sphere
@param	Radius			The radius of the sphere.

return number of foliage instances with their mesh set to Mesh that overlap the sphere
```

<a id="sym-1429474"></a>

## UFoliageStatistics::FoliageOverlappingBoxCount

Source/Runtime/Foliage/Public/FoliageStatistics.h, строка 35 · prototype

```
int32 UFoliageStatistics::FoliageOverlappingBoxCount(UObject * WorldContextObject,const UStaticMesh * StaticMesh,FBox Box)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428996)

Комментарий исходника

```
Gets the number of instances overlapping a provided box
@param StaticMesh Mesh to count
@param Box Box to overlap
```

<a id="sym-1429475"></a>

## UFoliageStatistics::FoliageOverlappingBoxTransforms

Source/Runtime/Foliage/Public/FoliageStatistics.h, строка 44 · prototype

```
void UFoliageStatistics::FoliageOverlappingBoxTransforms(UObject * WorldContextObject,const UStaticMesh * StaticMesh,FBox Box,TArray<FTransform> & OutTransforms)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428997)

Комментарий исходника

```
Get the transform of every instance overlapping the provided FBox
@param StaticMesh Mesh to get instances of
@param Box Box to use for overlap
@param OutTransforms Array to populate with transforms
```

<a id="sym-1429476"></a>

## UFoliageStatistics::FoliageOverlappingMeshCounts_Debug

Source/Runtime/Foliage/Public/FoliageStatistics.h, строка 53 · prototype

```
void UFoliageStatistics::FoliageOverlappingMeshCounts_Debug(UObject * WorldContextObject,FVector CenterPosition,float Radius,TMap<UStaticMesh *,int32> & OutMeshCounts)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428998)

Комментарий исходника

```
DEBUG FUNCTION: This is not fast, use only for debug/development.
 Gets an instance count for each unique mesh type overlapping the given sphere.
 @param	CenterPosition	The center position of the sphere
 @param	Radius			The radius of the sphere.
@param OutMeshCounts	Map of Meshes to instance counts
```

<a id="sym-1429477"></a>

## FFoliageVertexColorChannelMask::GENERATED_USTRUCT_BODY

Source/Runtime/Foliage/Public/FoliageType.h, строка 41 · prototype

```
FFoliageVertexColorChannelMask::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1429478"></a>

## FFoliageVertexColorChannelMask::FFoliageVertexColorChannelMask

Source/Runtime/Foliage/Public/FoliageType.h, строка 60 · function

```
FFoliageVertexColorChannelMask::FFoliageVertexColorChannelMask()
```

AST · строки 60–64

```
61 Инициализирует — : UseMask(false) , MaskThreshold(0.5f) , InvertMask(false)
64 Пустое тело функции.
```

<a id="sym-1429479"></a>

## FFoliageDensityFalloff::FFoliageDensityFalloff

Source/Runtime/Foliage/Public/FoliageType.h, строка 87 · prototype

```
GENERATED_USTRUCT_BODY () FFoliageDensityFalloff::FFoliageDensityFalloff()
```

Реализация для этой записи пока не установлена.

<a id="sym-1429480"></a>

## FFoliageDensityFalloff::IsInstanceFiltered

Source/Runtime/Foliage/Public/FoliageType.h, строка 100 · prototype

```
bool FFoliageDensityFalloff::IsInstanceFiltered(const FVector2D & Position,const FVector2D & Origin,FVector::FReal MaxDistance) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429080)

<a id="sym-1429481"></a>

## FFoliageDensityFalloff::GetDensityFalloffValue

Source/Runtime/Foliage/Public/FoliageType.h, строка 101 · prototype

```
float FFoliageDensityFalloff::GetDensityFalloffValue(const FVector2D & Position,const FVector2D & Origin,FVector::FReal MaxDistance) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429081)

<a id="sym-1429482"></a>

## UFoliageType::GetSource

Source/Runtime/Foliage/Public/FoliageType.h, строка 110 · prototype

```
UObject * UFoliageType::GetSource() const
```

Явное объявление · строки 110–110

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1429483"></a>

## UFoliageType::Serialize

Source/Runtime/Foliage/Public/FoliageType.h, строка 112 · prototype

```
void UFoliageType::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429083)

<a id="sym-1429484"></a>

## UFoliageType::PostLoad

Source/Runtime/Foliage/Public/FoliageType.h, строка 113 · prototype

```
void UFoliageType::PostLoad()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429084)

<a id="sym-1429485"></a>

## UFoliageType::IsNotAssetOrBlueprint

Source/Runtime/Foliage/Public/FoliageType.h, строка 115 · prototype

```
bool UFoliageType::IsNotAssetOrBlueprint() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429085)

<a id="sym-1429486"></a>

## UFoliageType::GetRandomScale

Source/Runtime/Foliage/Public/FoliageType.h, строка 116 · prototype

```
FVector3f UFoliageType::GetRandomScale() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429086)

<a id="sym-1429487"></a>

## UFoliageType::GetDefaultNewAssetName

Source/Runtime/Foliage/Public/FoliageType.h, строка 119 · function

```
FString UFoliageType::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewFoliage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает TEXT("NewFoliage")
```

<a id="sym-1429488"></a>

## UFoliageType::SetSource

Source/Runtime/Foliage/Public/FoliageType.h, строка 124 · prototype

```
void UFoliageType::SetSource(UObject * InSource)
```

Явное объявление · строки 124–124

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1429489"></a>

## UFoliageType::UpdateBounds

Source/Runtime/Foliage/Public/FoliageType.h, строка 125 · function

```
void UFoliageType::UpdateBounds()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1429490"></a>

## UFoliageType::IsFoliageReallocationRequiredForPropertyChange

Source/Runtime/Foliage/Public/FoliageType.h, строка 127 · function

```
bool UFoliageType::IsFoliageReallocationRequiredForPropertyChange(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–127

```
127 Возвращает true
```

<a id="sym-1429491"></a>

## UFoliageType::PreEditChange

Source/Runtime/Foliage/Public/FoliageType.h, строка 129 · prototype

```
void UFoliageType::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429099)

<a id="sym-1429492"></a>

## UFoliageType::PostEditChangeProperty

Source/Runtime/Foliage/Public/FoliageType.h, строка 130 · prototype

```
void UFoliageType::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429098)

<a id="sym-1429493"></a>

## UFoliageType::IsSourcePropertyChange

Source/Runtime/Foliage/Public/FoliageType.h, строка 131 · function

```
bool UFoliageType::IsSourcePropertyChange(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-1429494"></a>

## UFoliageType::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Public/FoliageType.h, строка 134 · prototype

```
void UFoliageType::OnHiddenEditorViewMaskChanged(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429100)

Комментарий исходника

```
Notifies all relevant foliage actors that HiddenEditorView mask has been changed
```

<a id="sym-1429495"></a>

## UFoliageType::GetDisplayFName

Source/Runtime/Foliage/Public/FoliageType.h, строка 137 · prototype

```
FName UFoliageType::GetDisplayFName() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429101)

Комментарий исходника

```
Nice and clean name for user interface
```

<a id="sym-1429496"></a>

## UFoliageType::GetRadius

Source/Runtime/Foliage/Public/FoliageType.h, строка 421 · function

```
float UFoliageType::GetRadius(bool bInSingleInstanceMode) const
```

AST · строки 421–421

```
421 Возвращает bInSingleInstanceMode && bSingleInstanceModeOverrideRadius ? SingleInstanceModeRadius : Radius
```

<a id="sym-1429497"></a>

## UFoliageType::GetSeedDensitySquared

Source/Runtime/Foliage/Public/FoliageType.h, строка 425 · function

```
float UFoliageType::GetSeedDensitySquared() const
```

AST · строки 425–425

```
425 Возвращает InitialSeedDensity * InitialSeedDensity
```

<a id="sym-1429498"></a>

## UFoliageType::GetMaxRadius

Source/Runtime/Foliage/Public/FoliageType.h, строка 426 · prototype

```
float UFoliageType::GetMaxRadius() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429093)

<a id="sym-1429499"></a>

## UFoliageType::GetScaleForAge

Source/Runtime/Foliage/Public/FoliageType.h, строка 427 · prototype

```
float UFoliageType::GetScaleForAge(const float Age) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429094)

<a id="sym-1429500"></a>

## UFoliageType::GetInitAge

Source/Runtime/Foliage/Public/FoliageType.h, строка 428 · prototype

```
float UFoliageType::GetInitAge(FRandomStream & RandomStream) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429095)

<a id="sym-1429501"></a>

## UFoliageType::GetNextAge

Source/Runtime/Foliage/Public/FoliageType.h, строка 429 · prototype

```
float UFoliageType::GetNextAge(const float CurrentAge,const int32 NumSteps) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429096)

<a id="sym-1429502"></a>

## UFoliageType::GetSpawnsInShade

Source/Runtime/Foliage/Public/FoliageType.h, строка 430 · prototype

```
bool UFoliageType::GetSpawnsInShade() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429097)

<a id="sym-1429503"></a>

## FFoliageTypeObject::FFoliageTypeObject

Source/Runtime/Foliage/Public/FoliageTypeObject.h, строка 18 · function

```
GENERATED_USTRUCT_BODY () FFoliageTypeObject::FFoliageTypeObject()
```

AST · строки 18–19

```
19 Инициализирует — : FoliageTypeObject(nullptr), TypeInstance(nullptr), bIsAsset(false)
19 Пустое тело функции.
```

<a id="sym-1429504"></a>

## FFoliageTypeObject::RefreshInstance

Source/Runtime/Foliage/Public/FoliageTypeObject.h, строка 22 · prototype

```
void FFoliageTypeObject::RefreshInstance()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428999)

Комментарий исходника

```
Refreshes the type instance based on the assigned object. Intended to be called after some change is made.
```

<a id="sym-1429505"></a>

## FFoliageTypeObject::GetInstance

Source/Runtime/Foliage/Public/FoliageTypeObject.h, строка 25 · prototype

```
const UFoliageType * FFoliageTypeObject::GetInstance()
```

[Разбор связанной реализации](symbols-1429.md#sym-1429000)

Комментарий исходника

```
Gets the instance of this foliage type. Creates the instance if needed.
```

<a id="sym-1429506"></a>

## FFoliageTypeObject::GetInstance

Source/Runtime/Foliage/Public/FoliageTypeObject.h, строка 28 · prototype

```
const UFoliageType * FFoliageTypeObject::GetInstance() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429001)

Комментарий исходника

```
Gets the instance of this foliage type.
```

<a id="sym-1429507"></a>

## FFoliageTypeObject::ContainsValidInstance

Source/Runtime/Foliage/Public/FoliageTypeObject.h, строка 31 · prototype

```
bool FFoliageTypeObject::ContainsValidInstance() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429002)

Комментарий исходника

```
@return Whether this would return a valid instance
```

<a id="sym-1429508"></a>

## FFoliageTypeObject::HasFoliageType

Source/Runtime/Foliage/Public/FoliageTypeObject.h, строка 34 · prototype

```
bool FFoliageTypeObject::HasFoliageType() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429003)

Комментарий исходника

```
@return Whether any foliage type is assigned at all
```

<a id="sym-1429509"></a>

## FFoliageTypeObject::IsDirty

Source/Runtime/Foliage/Public/FoliageTypeObject.h, строка 36 · prototype

```
bool FFoliageTypeObject::IsDirty() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429004)

<a id="sym-1429510"></a>

## FFoliageTypeObject::SetClean

Source/Runtime/Foliage/Public/FoliageTypeObject.h, строка 37 · prototype

```
void FFoliageTypeObject::SetClean()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429005)

<a id="sym-1429511"></a>

## FFoliageTypeObject::PostSerialize

Source/Runtime/Foliage/Public/FoliageTypeObject.h, строка 40 · prototype

```
void FFoliageTypeObject::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429006)

<a id="sym-1429512"></a>

## UFoliageType_Actor::GetSource

Source/Runtime/Foliage/Public/FoliageType_Actor.h, строка 27 · function

```
UObject * UFoliageType_Actor::GetSource() const
```

AST · строки 27–27

```
27 Возвращает ActorClass
```

<a id="sym-1429513"></a>

## UFoliageType_Actor::GetDefaultNewAssetName

Source/Runtime/Foliage/Public/FoliageType_Actor.h, строка 30 · function

```
FString UFoliageType_Actor::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewActorFoliage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TEXT("NewActorFoliage")
```

<a id="sym-1429514"></a>

## UFoliageType_Actor::UpdateBounds

Source/Runtime/Foliage/Public/FoliageType_Actor.h, строка 35 · prototype

```
void UFoliageType_Actor::UpdateBounds()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429092)

<a id="sym-1429515"></a>

## UFoliageType_Actor::IsSourcePropertyChange

Source/Runtime/Foliage/Public/FoliageType_Actor.h, строка 36 · function

```
bool UFoliageType_Actor::IsSourcePropertyChange(const FProperty * Property) const
```

AST · строки 36–39

```
38 Возвращает Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFoliageType_Actor, ActorClass)
```

<a id="sym-1429516"></a>

## UFoliageType_Actor::SetSource

Source/Runtime/Foliage/Public/FoliageType_Actor.h, строка 40 · function

```
void UFoliageType_Actor::SetSource(UObject * InSource)
```

AST · строки 40–44

```
42 Записывает в ActorClass значение Cast<UClass>(InSource)
43 Вызывает UpdateBounds()
```

<a id="sym-1429517"></a>

## UFoliageType_InstancedStaticMesh::GetStaticMesh

Source/Runtime/Foliage/Public/FoliageType_InstancedStaticMesh.h, строка 31 · function

```
UStaticMesh * UFoliageType_InstancedStaticMesh::GetStaticMesh() const
```

AST · строки 31–34

```
33 Возвращает Mesh
```

<a id="sym-1429518"></a>

## UFoliageType_InstancedStaticMesh::GetComponentClass

Source/Runtime/Foliage/Public/FoliageType_InstancedStaticMesh.h, строка 36 · function

```
UClass * UFoliageType_InstancedStaticMesh::GetComponentClass() const
```

AST · строки 36–39

```
38 Возвращает *ComponentClass
```

<a id="sym-1429519"></a>

## UFoliageType_InstancedStaticMesh::GetSource

Source/Runtime/Foliage/Public/FoliageType_InstancedStaticMesh.h, строка 41 · prototype

```
UObject * UFoliageType_InstancedStaticMesh::GetSource() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429088)

<a id="sym-1429520"></a>

## UFoliageType_InstancedStaticMesh::GetDefaultNewAssetName

Source/Runtime/Foliage/Public/FoliageType_InstancedStaticMesh.h, строка 44 · function

```
FString UFoliageType_InstancedStaticMesh::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewInstancedStaticMeshFoliage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает TEXT("NewInstancedStaticMeshFoliage")
```

<a id="sym-1429521"></a>

## UFoliageType_InstancedStaticMesh::UpdateBounds

Source/Runtime/Foliage/Public/FoliageType_InstancedStaticMesh.h, строка 49 · prototype

```
void UFoliageType_InstancedStaticMesh::UpdateBounds()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429090)

<a id="sym-1429522"></a>

## UFoliageType_InstancedStaticMesh::IsSourcePropertyChange

Source/Runtime/Foliage/Public/FoliageType_InstancedStaticMesh.h, строка 50 · function

```
bool UFoliageType_InstancedStaticMesh::IsSourcePropertyChange(const FProperty * Property) const
```

AST · строки 50–53

```
52 Возвращает Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFoliageType_InstancedStaticMesh, Mesh)
```

<a id="sym-1429523"></a>

## UFoliageType_InstancedStaticMesh::SetSource

Source/Runtime/Foliage/Public/FoliageType_InstancedStaticMesh.h, строка 54 · prototype

```
void UFoliageType_InstancedStaticMesh::SetSource(UObject * InSource)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429089)

<a id="sym-1429524"></a>

## UFoliageType_InstancedStaticMesh::SetStaticMesh

Source/Runtime/Foliage/Public/FoliageType_InstancedStaticMesh.h, строка 56 · function

```
void UFoliageType_InstancedStaticMesh::SetStaticMesh(UStaticMesh * InStaticMesh)
```

AST · строки 56–60

```
58 Записывает в Mesh значение InStaticMesh
59 Вызывает UpdateBounds()
```

<a id="sym-1429525"></a>

## UGrassInstancedStaticMeshComponent::BuildTreeAnyThread

Source/Runtime/Foliage/Public/GrassInstancedStaticMeshComponent.h, строка 15 · prototype

```
void UGrassInstancedStaticMeshComponent::BuildTreeAnyThread(TArray<FMatrix> & InstanceTransforms,TArray<float> & InstanceCustomDataFloats,int32 NumCustomDataFloats,const FBox & MeshBox,TArray<FClusterNode> & OutClusterTree,TArray<int32> & OutSortedInstances,TArray<int32> & OutInstanceReorderTable,int32 & OutOcclusionLayerNum,int32 MaxInstancesPerLeaf,bool InGenerateInstanceScalingRange)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429350)

<a id="sym-1429526"></a>

## UGrassInstancedStaticMeshComponent::AcceptPrebuiltTree

Source/Runtime/Foliage/Public/GrassInstancedStaticMeshComponent.h, строка 17 · prototype

```
void UGrassInstancedStaticMeshComponent::AcceptPrebuiltTree(TArray<FClusterNode> & InClusterTree,int32 InOcclusionLayerNumNodes,int32 InNumBuiltRenderInstances,FStaticMeshInstanceData * InSharedInstanceBufferData)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429351)

<a id="sym-1429527"></a>

## UGrassInstancedStaticMeshComponent::SupportsWorldPositionOffsetVelocity

Source/Runtime/Foliage/Public/GrassInstancedStaticMeshComponent.h, строка 19 · prototype

```
bool UGrassInstancedStaticMeshComponent::SupportsWorldPositionOffsetVelocity() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429007)

<a id="sym-1429528"></a>

## UGrassInstancedStaticMeshComponent::GetNumRenderInstances

Source/Runtime/Foliage/Public/GrassInstancedStaticMeshComponent.h, строка 21 · function

```
int32 UGrassInstancedStaticMeshComponent::GetNumRenderInstances() const
```

AST · строки 21–21

```
21 Возвращает NumBuiltRenderInstances
```

<a id="sym-1429529"></a>

## UGrassInstancedStaticMeshComponent::BuildTree

Source/Runtime/Foliage/Public/GrassInstancedStaticMeshComponent.h, строка 24 · prototype

```
void UGrassInstancedStaticMeshComponent::BuildTree()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429352)

<a id="sym-1429530"></a>

## UGrassInstancedStaticMeshComponent::BuildTreeAsync

Source/Runtime/Foliage/Public/GrassInstancedStaticMeshComponent.h, строка 25 · prototype

```
void UGrassInstancedStaticMeshComponent::BuildTreeAsync()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429353)

<a id="sym-1429531"></a>

## UGrassInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Foliage/Public/GrassInstancedStaticMeshComponent.h, строка 27 · prototype

```
void UGrassInstancedStaticMeshComponent::BuildComponentInstanceData(ERHIFeatureLevel::Type FeatureLevel,FInstanceUpdateComponentDesc & OutData)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429354)

<a id="sym-1429532"></a>

## UGrassInstancedStaticMeshComponent::BuildComponentInstanceData

Source/Runtime/Foliage/Public/GrassInstancedStaticMeshComponent.h, строка 28 · prototype

```
void UGrassInstancedStaticMeshComponent::BuildComponentInstanceData(EShaderPlatform InShaderPlatform,FInstanceUpdateComponentDesc & OutData)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429355)

<a id="sym-1429533"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInstancedFoliage,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1429534"></a>

## FoliageElementUtil::FoliageInstanceElementsEnabled

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 32 · prototype

```
bool FoliageElementUtil::FoliageInstanceElementsEnabled()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429009)

<a id="sym-1429535"></a>

## FFoliageInstancePlacementInfo::FFoliageInstancePlacementInfo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 58 · function

```
FFoliageInstancePlacementInfo::FFoliageInstancePlacementInfo()
```

AST · строки 58–65

```
59 Инициализирует — : Location(0.f, 0.f, 0.f) , Rotation(0, 0, 0) , PreAlignRotation(0, 0, 0) , DrawScale3D(1.f, 1.f, 1.f) , ZOffset(0.f) , Flags(0)
65 Пустое тело функции.
```

<a id="sym-1429536"></a>

## FFoliageInstance::FFoliageInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 90 · function

```
FFoliageInstance::FFoliageInstance()
```

AST · строки 90–93

```
91 Инициализирует — : BaseId(0) , BaseComponent(nullptr)
93 Пустое тело функции.
```

<a id="sym-1429537"></a>

## FFoliageInstance::GetInstanceWorldTransform

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 97 · function

```
FTransform FFoliageInstance::GetInstanceWorldTransform() const
```

AST · строки 97–100

```
99 Возвращает FTransform(Rotation, Location, FVector(DrawScale3D))
```

<a id="sym-1429538"></a>

## FFoliageInstance::SetInstanceWorldTransform

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 102 · function

```
void FFoliageInstance::SetInstanceWorldTransform(const FTransform & Transform)
```

AST · строки 102–107

```
104 Записывает в Location значение Transform.GetTranslation()
105 Записывает в Rotation значение Transform.Rotator()
106 Записывает в DrawScale3D значение FVector3f(Transform.GetScale3D())
```

<a id="sym-1429539"></a>

## FFoliageInstance::AlignToNormal

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 109 · function

```
void FFoliageInstance::AlignToNormal(const FVector & InNormal,float AlignMaxAngle=0.f)
```

AST · строки 109–135

```
111 Обновляет Flags операцией |= с FOLIAGE_AlignToNormal
113 Объявляет — FRotator AlignRotation = InNormal.Rotation();
115 Обновляет AlignRotation.Pitch операцией -= с 90.f
117 Записывает в AlignRotation.Pitch значение FRotator::NormalizeAxis(AlignRotation.Pitch)
120 Если (AlignMaxAngle > 0.f)
122   Объявляет — int32 MaxPitch = static_cast<int32>(AlignMaxAngle);
123   Если (AlignRotation.Pitch > MaxPitch)
125     Записывает в AlignRotation.Pitch значение MaxPitch
127   Иначе
127     Если (AlignRotation.Pitch < -MaxPitch)
129       Записывает в AlignRotation.Pitch значение -MaxPitch
133 Записывает в PreAlignRotation значение Rotation
134 Записывает в Rotation значение FRotator(FQuat(AlignRotation) * FQuat(Rotation))
```

<a id="sym-1429540"></a>

## FFoliageMeshInfo_Deprecated::FFoliageMeshInfo_Deprecated

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 150 · function

```
FFoliageMeshInfo_Deprecated::FFoliageMeshInfo_Deprecated()
```

AST · строки 150–153

```
151 Инициализирует — : Component(nullptr)
152 Пустое тело функции.
```

<a id="sym-1429541"></a>

## FFoliageMeshInfo_Deprecated2::FFoliageMeshInfo_Deprecated2

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 174 · prototype

```
FFoliageMeshInfo_Deprecated2::FFoliageMeshInfo_Deprecated2()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429076)

<a id="sym-1429542"></a>

## FFoliageImpl::FFoliageImpl

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 197 · function

```
FFoliageImpl::FFoliageImpl(FFoliageInfo * InInfo)
```

Границы Ctags · строки 197–201

```
201 Пустое тело функции.
```

<a id="sym-1429543"></a>

## FFoliageImpl::~FFoliageImpl

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 202 · prototype

```
FFoliageImpl::~FFoliageImpl()
```

Явное объявление · строки 202–202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1429544"></a>

## FFoliageImpl::AddReferencedObjects

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 204 · function

```
void FFoliageImpl::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1429545"></a>

## FFoliageImpl::Serialize

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 205 · prototype

```
void FFoliageImpl::Serialize(FArchive & Ar)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429546"></a>

## FFoliageImpl::PostSerialize

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 206 · function

```
void FFoliageImpl::PostSerialize(FArchive & Ar)
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-1429547"></a>

## FFoliageImpl::PostLoad

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 207 · function

```
void FFoliageImpl::PostLoad()
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1429548"></a>

## FFoliageImpl::IsInitialized

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 215 · prototype

```
bool FFoliageImpl::IsInitialized() const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429549"></a>

## FFoliageImpl::Initialize

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 216 · prototype

```
void FFoliageImpl::Initialize(const UFoliageType * FoliageType)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429550"></a>

## FFoliageImpl::Uninitialize

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 217 · prototype

```
void FFoliageImpl::Uninitialize()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429551"></a>

## FFoliageImpl::Reapply

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 218 · prototype

```
void FFoliageImpl::Reapply(const UFoliageType * FoliageType)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429552"></a>

## FFoliageImpl::GetInstanceCount

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 219 · prototype

```
int32 FFoliageImpl::GetInstanceCount() const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429553"></a>

## FFoliageImpl::PreAddInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 220 · prototype

```
void FFoliageImpl::PreAddInstances(const UFoliageType * FoliageType,int32 Count)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429554"></a>

## FFoliageImpl::AddInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 221 · prototype

```
void FFoliageImpl::AddInstance(const FFoliageInstance & NewInstance)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429555"></a>

## FFoliageImpl::RemoveInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 222 · prototype

```
void FFoliageImpl::RemoveInstance(int32 InstanceIndex)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429556"></a>

## FFoliageImpl::MoveInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 223 · function

```
void FFoliageImpl::MoveInstance(int32 InstanceIndex,UObject * & OutInstanceImplementation)
```

Передаёт управление RemoveInstance с аргументами InstanceIndex. Сам вызов записан как отдельная инструкция.

AST · строки 223–223

```
223 Вызывает RemoveInstance(InstanceIndex)
```

<a id="sym-1429557"></a>

## FFoliageImpl::AddExistingInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 224 · function

```
void FFoliageImpl::AddExistingInstance(const FFoliageInstance & ExistingInstance,UObject * InstanceImplementation)
```

Передаёт управление AddInstance с аргументами ExistingInstance. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает AddInstance(ExistingInstance)
```

<a id="sym-1429558"></a>

## FFoliageImpl::SetInstanceWorldTransform

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 225 · prototype

```
void FFoliageImpl::SetInstanceWorldTransform(int32 InstanceIndex,const FTransform & Transform,bool bTeleport)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429559"></a>

## FFoliageImpl::GetInstanceWorldTransform

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 226 · prototype

```
FTransform FFoliageImpl::GetInstanceWorldTransform(int32 InstanceIndex) const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429560"></a>

## FFoliageImpl::PostUpdateInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 227 · function

```
void FFoliageImpl::PostUpdateInstances()
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1429561"></a>

## FFoliageImpl::PreMoveInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 228 · function

```
void FFoliageImpl::PreMoveInstances(TArrayView<const int32> InInstancesMoved)
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-1429562"></a>

## FFoliageImpl::PostMoveInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 229 · function

```
void FFoliageImpl::PostMoveInstances(TArrayView<const int32> InInstancesMoved,bool bFinished)
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-1429563"></a>

## FFoliageImpl::IsOwnedComponent

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 230 · prototype

```
bool FFoliageImpl::IsOwnedComponent(const UPrimitiveComponent * PrimitiveComponent) const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429564"></a>

## FFoliageImpl::SelectAllInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 232 · prototype

```
void FFoliageImpl::SelectAllInstances(bool bSelect)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429565"></a>

## FFoliageImpl::SelectInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 233 · prototype

```
void FFoliageImpl::SelectInstance(bool bSelect,int32 Index)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429566"></a>

## FFoliageImpl::SelectInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 234 · prototype

```
void FFoliageImpl::SelectInstances(bool bSelect,const TSet<int32> & SelectedIndices)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429567"></a>

## FFoliageImpl::GetInstanceIndexFrom

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 235 · prototype

```
int32 FFoliageImpl::GetInstanceIndexFrom(const UPrimitiveComponent * PrimitiveComponent,int32 ComponentIndex) const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429568"></a>

## FFoliageImpl::GetSelectionBoundingBox

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 236 · prototype

```
FBox FFoliageImpl::GetSelectionBoundingBox(const TSet<int32> & SelectedIndices) const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429569"></a>

## FFoliageImpl::ApplySelection

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 237 · prototype

```
void FFoliageImpl::ApplySelection(bool bApply,const TSet<int32> & SelectedIndices)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429570"></a>

## FFoliageImpl::ClearSelection

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 238 · prototype

```
void FFoliageImpl::ClearSelection(const TSet<int32> & SelectedIndices)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429571"></a>

## FFoliageImpl::ForEachSMInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 240 · function

```
void FFoliageImpl::ForEachSMInstance(TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-1429572"></a>

## FFoliageImpl::ForEachSMInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 241 · function

```
void FFoliageImpl::ForEachSMInstance(int32 InstanceIndex,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1429573"></a>

## FFoliageImpl::BeginUpdate

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 243 · function

```
void FFoliageImpl::BeginUpdate()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1429574"></a>

## FFoliageImpl::EndUpdate

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 244 · function

```
void FFoliageImpl::EndUpdate()
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-1429575"></a>

## FFoliageImpl::Refresh

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 245 · function

```
void FFoliageImpl::Refresh(bool Async,bool Force)
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1429576"></a>

## FFoliageImpl::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 246 · prototype

```
void FFoliageImpl::OnHiddenEditorViewMaskChanged(uint64 InHiddenEditorViews)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429577"></a>

## FFoliageImpl::PreEditUndo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 247 · function

```
void FFoliageImpl::PreEditUndo(UFoliageType * FoliageType)
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1429578"></a>

## FFoliageImpl::PostEditUndo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 248 · function

```
void FFoliageImpl::PostEditUndo(FFoliageInfo * InInfo,UFoliageType * FoliageType)
```

Выполняет присваивание Info из InInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–248

```
248 Записывает в Info значение InInfo
```

<a id="sym-1429579"></a>

## FFoliageImpl::NotifyFoliageTypeWillChange

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 249 · function

```
void FFoliageImpl::NotifyFoliageTypeWillChange(UFoliageType * FoliageType)
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1429580"></a>

## FFoliageImpl::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 252 · prototype

```
bool FFoliageImpl::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1429581"></a>

## FFoliageImpl::EnterEditMode

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 253 · function

```
void FFoliageImpl::EnterEditMode()
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-1429582"></a>

## FFoliageImpl::ExitEditMode

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 254 · function

```
void FFoliageImpl::ExitEditMode()
```

AST · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1429583"></a>

## FFoliageImpl::ShouldAttachToBaseComponent

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 255 · function

```
bool FFoliageImpl::ShouldAttachToBaseComponent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 255–255

```
255 Возвращает true
```

<a id="sym-1429584"></a>

## FFoliageImpl::GetIFA

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 257 · prototype

```
AInstancedFoliageActor * FFoliageImpl::GetIFA() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429145)

<a id="sym-1429585"></a>

## FFoliageImpl::GetInfo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 258 · function

```
FFoliageInfo * FFoliageImpl::GetInfo() const
```

AST · строки 258–258

```
258 Вызывает check(Info)
258 Возвращает Info
```

<a id="sym-1429586"></a>

## FFoliageImpl::GetOverlappingSphereCount

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 261 · function

```
int32 FFoliageImpl::GetOverlappingSphereCount(const FSphere & Sphere) const
```

AST · строки 261–261

```
261 Возвращает 0
```

<a id="sym-1429587"></a>

## FFoliageImpl::GetOverlappingBoxCount

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 262 · function

```
int32 FFoliageImpl::GetOverlappingBoxCount(const FBox & Box) const
```

AST · строки 262–262

```
262 Возвращает 0
```

<a id="sym-1429588"></a>

## FFoliageImpl::GetOverlappingBoxTransforms

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 263 · function

```
void FFoliageImpl::GetOverlappingBoxTransforms(const FBox & Box,TArray<FTransform> & OutTransforms) const
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1429589"></a>

## FFoliageImpl::GetOverlappingMeshCount

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 264 · function

```
void FFoliageImpl::GetOverlappingMeshCount(const FSphere & Sphere,TMap<UStaticMesh *,int32> & OutCounts) const
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1429590"></a>

## FFoliageInfo::FFoliageInfo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 298 · prototype

```
FFoliageInfo::FFoliageInfo()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429156)

<a id="sym-1429591"></a>

## FFoliageInfo::~FFoliageInfo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 299 · prototype

```
FFoliageInfo::~FFoliageInfo()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429157)

<a id="sym-1429592"></a>

## FFoliageInfo::FFoliageInfo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 301 · prototype

```
FFoliageInfo::FFoliageInfo(FFoliageInfo && Other)
```

Явное объявление · строки 301–301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1429593"></a>

## FFoliageInfo::operator =

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 302 · prototype

```
FFoliageInfo & FFoliageInfo::operator =(FFoliageInfo && Other)
```

Явное объявление · строки 302–302

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1429594"></a>

## FFoliageInfo::GetComponent

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 305 · prototype

```
UHierarchicalInstancedStaticMeshComponent * FFoliageInfo::GetComponent() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429158)

Комментарий исходника

```
Will only return a valid component in the case of non-actor foliage
```

<a id="sym-1429595"></a>

## FFoliageInfo::AddReferencedObjects

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 307 · prototype

```
void FFoliageInfo::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429159)

<a id="sym-1429596"></a>

## FFoliageInfo::PostSerialize

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 308 · prototype

```
void FFoliageInfo::PostSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429160)

<a id="sym-1429597"></a>

## FFoliageInfo::PostLoad

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 309 · prototype

```
void FFoliageInfo::PostLoad()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429161)

<a id="sym-1429598"></a>

## FFoliageInfo::CreateImplementation

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 311 · prototype

```
void FFoliageInfo::CreateImplementation(EFoliageImplType InType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429162)

<a id="sym-1429599"></a>

## FFoliageInfo::Initialize

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 312 · prototype

```
void FFoliageInfo::Initialize(const UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429169)

<a id="sym-1429600"></a>

## FFoliageInfo::Uninitialize

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 313 · prototype

```
void FFoliageInfo::Uninitialize()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429170)

<a id="sym-1429601"></a>

## FFoliageInfo::IsInitialized

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 314 · prototype

```
bool FFoliageInfo::IsInitialized() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429171)

<a id="sym-1429602"></a>

## FFoliageInfo::GetOverlappingSphereCount

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 316 · prototype

```
int32 FFoliageInfo::GetOverlappingSphereCount(const FSphere & Sphere) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429163)

<a id="sym-1429603"></a>

## FFoliageInfo::GetOverlappingBoxCount

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 317 · prototype

```
int32 FFoliageInfo::GetOverlappingBoxCount(const FBox & Box) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429164)

<a id="sym-1429604"></a>

## FFoliageInfo::GetOverlappingBoxTransforms

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 318 · prototype

```
void FFoliageInfo::GetOverlappingBoxTransforms(const FBox & Box,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429165)

<a id="sym-1429605"></a>

## FFoliageInfo::GetOverlappingMeshCount

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 319 · prototype

```
void FFoliageInfo::GetOverlappingMeshCount(const FSphere & Sphere,TMap<UStaticMesh *,int32> & OutCounts) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429166)

<a id="sym-1429606"></a>

## FFoliageInfo::GetImplementationType

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 323 · prototype

```
EFoliageImplType FFoliageInfo::GetImplementationType(const UFoliageType * FoliageType) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429167)

<a id="sym-1429607"></a>

## FFoliageInfo::CreateImplementation

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 324 · prototype

```
void FFoliageInfo::CreateImplementation(const UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429168)

<a id="sym-1429608"></a>

## FFoliageInfo::NotifyFoliageTypeWillChange

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 325 · prototype

```
void FFoliageInfo::NotifyFoliageTypeWillChange(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429172)

<a id="sym-1429609"></a>

## FFoliageInfo::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 326 · prototype

```
void FFoliageInfo::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429173)

<a id="sym-1429610"></a>

## FFoliageInfo::ClearSelection

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 328 · prototype

```
void FFoliageInfo::ClearSelection()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429177)

<a id="sym-1429611"></a>

## FFoliageInfo::SetInstanceWorldTransform

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 330 · prototype

```
void FFoliageInfo::SetInstanceWorldTransform(int32 InstanceIndex,const FTransform & Transform,bool bTeleport)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429179)

<a id="sym-1429612"></a>

## FFoliageInfo::SetRandomSeed

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 332 · prototype

```
void FFoliageInfo::SetRandomSeed(int32 seed)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429178)

<a id="sym-1429613"></a>

## FFoliageInfo::AddInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 333 · prototype

```
void FFoliageInfo::AddInstance(const UFoliageType * InSettings,const FFoliageInstance & InNewInstance)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429186)

<a id="sym-1429614"></a>

## FFoliageInfo::AddInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 334 · prototype

```
void FFoliageInfo::AddInstance(const UFoliageType * InSettings,const FFoliageInstance & InNewInstance,UActorComponent * InBaseComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429185)

<a id="sym-1429615"></a>

## FFoliageInfo::AddInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 335 · prototype

```
void FFoliageInfo::AddInstances(const UFoliageType * InSettings,const TArray<const FFoliageInstance * > & InNewInstances)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429181)

<a id="sym-1429616"></a>

## FFoliageInfo::ReserveAdditionalInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 336 · prototype

```
void FFoliageInfo::ReserveAdditionalInstances(const UFoliageType * InSettings,uint32 ReserveNum)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429183)

<a id="sym-1429617"></a>

## FFoliageInfo::RemoveInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 338 · prototype

```
void FFoliageInfo::RemoveInstances(TArrayView<const int32> InInstancesToRemove,bool RebuildFoliageTree)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429192)

<a id="sym-1429618"></a>

## FFoliageInfo::MoveInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 340 · prototype

```
void FFoliageInfo::MoveInstances(AInstancedFoliageActor * InToIFA,const TSet<int32> & InInstancesToMove,bool bKeepSelection)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429187)

<a id="sym-1429619"></a>

## FFoliageInfo::PreMoveInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 343 · prototype

```
void FFoliageInfo::PreMoveInstances(TArrayView<const int32> InInstancesMoved)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429195)

Комментарий исходника

```
Apply changes in the FoliageType to the component
```

<a id="sym-1429620"></a>

## FFoliageInfo::PostMoveInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 344 · prototype

```
void FFoliageInfo::PostMoveInstances(TArrayView<const int32> InInstancesMoved,bool bFinished=false)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429197)

<a id="sym-1429621"></a>

## FFoliageInfo::PostUpdateInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 345 · prototype

```
void FFoliageInfo::PostUpdateInstances(TArrayView<const int32>,bool bReAddToHash=false,bool InUpdateSelection=false)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429196)

<a id="sym-1429622"></a>

## FFoliageInfo::DuplicateInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 346 · prototype

```
void FFoliageInfo::DuplicateInstances(UFoliageType * InSettings,TArrayView<const int32> InInstancesToDuplicate)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429198)

<a id="sym-1429623"></a>

## FFoliageInfo::GetInstancesInsideBounds

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 347 · prototype

```
void FFoliageInfo::GetInstancesInsideBounds(const FBox & Box,TArray<int32> & OutInstances) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429204)

<a id="sym-1429624"></a>

## FFoliageInfo::GetInstancesInsideSphere

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 348 · prototype

```
void FFoliageInfo::GetInstancesInsideSphere(const FSphere & Sphere,TArray<int32> & OutInstances) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429205)

<a id="sym-1429625"></a>

## FFoliageInfo::GetInstanceAtLocation

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 349 · prototype

```
void FFoliageInfo::GetInstanceAtLocation(const FVector & Location,int32 & OutInstance,bool & bOutSucess) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429206)

<a id="sym-1429626"></a>

## FFoliageInfo::CheckForOverlappingSphere

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 350 · prototype

```
bool FFoliageInfo::CheckForOverlappingSphere(const FSphere & Sphere) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429207)

<a id="sym-1429627"></a>

## FFoliageInfo::CheckForOverlappingInstanceExcluding

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 351 · prototype

```
bool FFoliageInfo::CheckForOverlappingInstanceExcluding(int32 TestInstanceIdx,float Radius,TSet<int32> & ExcludeInstances) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429209)

<a id="sym-1429628"></a>

## FFoliageInfo::GetInstancesOverlappingBox

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 352 · prototype

```
TArray<int32> FFoliageInfo::GetInstancesOverlappingBox(const FBox & Box) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429222)

<a id="sym-1429629"></a>

## FFoliageInfo::ReallocateClusters

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 355 · prototype

```
void FFoliageInfo::ReallocateClusters(UFoliageType * InSettings)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429203)

Комментарий исходника

```
Destroy existing clusters and reassign all instances to new clusters
```

<a id="sym-1429630"></a>

## FFoliageInfo::SelectInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 357 · prototype

```
void FFoliageInfo::SelectInstances(bool bSelect,TArrayView<const int32> Instances)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429212)

<a id="sym-1429631"></a>

## FFoliageInfo::SelectInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 359 · prototype

```
void FFoliageInfo::SelectInstances(bool bSelect)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429210)

<a id="sym-1429632"></a>

## FFoliageInfo::GetSelectionBoundingBox

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 361 · prototype

```
FBox FFoliageInfo::GetSelectionBoundingBox() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429211)

<a id="sym-1429633"></a>

## FFoliageInfo::GetPlacedInstanceCount

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 364 · prototype

```
int32 FFoliageInfo::GetPlacedInstanceCount() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429199)

Комментарий исходника

```
Get the number of placed instances
```

<a id="sym-1429634"></a>

## FFoliageInfo::AddToBaseHash

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 366 · prototype

```
void FFoliageInfo::AddToBaseHash(int32 InstanceIdx)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429200)

<a id="sym-1429635"></a>

## FFoliageInfo::RemoveFromBaseHash

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 367 · prototype

```
void FFoliageInfo::RemoveFromBaseHash(int32 InstanceIdx)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429201)

<a id="sym-1429636"></a>

## FFoliageInfo::RecomputeHash

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 368 · prototype

```
void FFoliageInfo::RecomputeHash()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429202)

<a id="sym-1429637"></a>

## FFoliageInfo::ShouldAttachToBaseComponent

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 369 · function

```
bool FFoliageInfo::ShouldAttachToBaseComponent() const
```

Возвращает результат Implementation->ShouldAttachToBaseComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–369

```
369 Возвращает Implementation->ShouldAttachToBaseComponent()
```

<a id="sym-1429638"></a>

## FFoliageInfo::CheckValid

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 372 · prototype

```
void FFoliageInfo::CheckValid()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429174)

Комментарий исходника

```
For debugging. Validate state after editing.
```

<a id="sym-1429639"></a>

## FFoliageInfo::ForEachSMInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 374 · prototype

```
void FFoliageInfo::ForEachSMInstance(TFunctionRef<bool (FSMInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429175)

<a id="sym-1429640"></a>

## FFoliageInfo::ForEachSMInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 375 · prototype

```
void FFoliageInfo::ForEachSMInstance(int32 InstanceIndex,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429176)

<a id="sym-1429641"></a>

## FFoliageInfo::Refresh

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 377 · prototype

```
void FFoliageInfo::Refresh(bool Async,bool Force)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429213)

<a id="sym-1429642"></a>

## FFoliageInfo::OnHiddenEditorViewMaskChanged

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 378 · prototype

```
void FFoliageInfo::OnHiddenEditorViewMaskChanged(uint64 InHiddenEditorViews)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429214)

<a id="sym-1429643"></a>

## FFoliageInfo::PostEditUndo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 379 · prototype

```
void FFoliageInfo::PostEditUndo(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429216)

<a id="sym-1429644"></a>

## FFoliageInfo::PreEditUndo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 380 · prototype

```
void FFoliageInfo::PreEditUndo(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429215)

<a id="sym-1429645"></a>

## FFoliageInfo::EnterEditMode

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 381 · prototype

```
void FFoliageInfo::EnterEditMode()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429217)

<a id="sym-1429646"></a>

## FFoliageInfo::ExitEditMode

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 382 · prototype

```
void FFoliageInfo::ExitEditMode()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429218)

<a id="sym-1429647"></a>

## FFoliageInfo::RemoveBaseComponentOnInstances

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 384 · prototype

```
void FFoliageInfo::RemoveBaseComponentOnInstances()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429219)

<a id="sym-1429648"></a>

## FFoliageInfo::IncludeActor

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 385 · prototype

```
void FFoliageInfo::IncludeActor(const UFoliageType * FoliageType,AActor * InActor)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429220)

<a id="sym-1429649"></a>

## FFoliageInfo::ExcludeActors

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 386 · prototype

```
void FFoliageInfo::ExcludeActors()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429221)

<a id="sym-1429650"></a>

## FFoliageInfo::GetApproximatedInstanceBounds

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 388 · prototype

```
FBox FFoliageInfo::GetApproximatedInstanceBounds() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429223)

<a id="sym-1429651"></a>

## FFoliageInfo::FFoliageInfo

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 394 · prototype

```
FFoliageInfo::FFoliageInfo(const FFoliageInfo &)
```

Явное объявление · строки 394–394

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1429652"></a>

## FFoliageInfo::operator =

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 395 · prototype

```
FFoliageInfo & FFoliageInfo::operator =(const FFoliageInfo &)
```

Явное объявление · строки 395–395

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1429653"></a>

## FFoliageInfo::AddInstancesImpl

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 399 · prototype

```
void FFoliageInfo::AddInstancesImpl(const UFoliageType * InSettings,const TArray<const FFoliageInstance * > & InNewInstances,FFoliageInfo::FAddImplementationFunc ImplementationFunc)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429184)

<a id="sym-1429654"></a>

## FFoliageInfo::AddInstanceImpl

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 400 · prototype

```
void FFoliageInfo::AddInstanceImpl(const FFoliageInstance & InNewInstance,FAddImplementationFunc ImplementationFunc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2320](symbols-1430.md#sym-1429184)

<a id="sym-1429655"></a>

## FFoliageInfo::RemoveInstancesImpl

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 403 · prototype

```
void FFoliageInfo::RemoveInstancesImpl(TArrayView<const int32> InInstancesToRemove,bool RebuildFoliageTree,FRemoveImplementationFunc ImplementationFunc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2384](symbols-1430.md#sym-1429187) · [строка 2419](symbols-1430.md#sym-1429192)

<a id="sym-1429656"></a>

## FFoliageInstanceId::operator bool

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 408 · function

```
FFoliageInstanceId::operator bool() const
```

Границы Ctags · строки 408–412

```
410 Возвращает Info != nullptr && Index != INDEX_NONE
```

<a id="sym-1429657"></a>

## FFoliageInstanceId::operator ==

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 414 · function

```
bool FFoliageInstanceId::operator ==(const FFoliageInstanceId & InRHS) const
```

AST · строки 414–418

```
416 Возвращает Info == InRHS.Info && Index == InRHS.Index
```

<a id="sym-1429658"></a>

## FFoliageInstanceId::operator !=

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 420 · function

```
bool FFoliageInstanceId::operator !=(const FFoliageInstanceId & InRHS) const
```

AST · строки 420–423

```
422 Возвращает !(*this == InRHS)
```

<a id="sym-1429659"></a>

## FFoliageInstanceId::GetInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 426 · function

```
FFoliageInstance * FFoliageInstanceId::GetInstance() const
```

AST · строки 426–431

```
428 Возвращает (Info && Info->Instances.IsValidIndex(Index)) ? &Info->Instances[Index] : nullptr
```

<a id="sym-1429660"></a>

## FFoliageInstanceId::GetInstanceChecked

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 433 · function

```
FFoliageInstance & FFoliageInstanceId::GetInstanceChecked() const
```

Границы Ctags · строки 433–438

```
435 Объявляет — FFoliageInstance* Instance = GetInstance();
436 Вызывает check(Instance)
437 Возвращает *Instance
```

<a id="sym-1429661"></a>

## GetTypeHash

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 441 · function

```
uint32 GetTypeHash(const FFoliageInstanceId & InId)
```

AST · строки 441–444

```
443 Возвращает HashCombine(GetTypeHash(InId.Index), GetTypeHash(InId.Info))
```

<a id="sym-1429662"></a>

## FDesiredFoliageInstance::FDesiredFoliageInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 464 · function

```
FDesiredFoliageInstance::FDesiredFoliageInstance()
```

AST · строки 464–474

```
465 Инициализирует — : FoliageType(nullptr) , StartTrace(ForceInit) , EndTrace(ForceInit) , Rotation(ForceInit) , TraceRadius(0.f) , Age(0.f) , PlacementMode(EFoliagePlacementMode::Manual)
472 Пустое тело функции.
```

<a id="sym-1429663"></a>

## FDesiredFoliageInstance::FDesiredFoliageInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 476 · function

```
FDesiredFoliageInstance::FDesiredFoliageInstance(const FVector & InStartTrace,const FVector & InEndTrace,const UFoliageType * InFoliageType,const float InTraceRadius=0.f)
```

AST · строки 476–485

```
477 Инициализирует — : FoliageType(InFoliageType) , StartTrace(InStartTrace) , EndTrace(InEndTrace) , Rotation(ForceInit) , TraceRadius(InTraceRadius) , Age(0.f) , PlacementMode(EFoliagePlacementMode::Manual)
484 Пустое тело функции.
```

<a id="sym-1429664"></a>

## FPotentialInstance::FPotentialInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 508 · prototype

```
FPotentialInstance::FPotentialInstance(FVector InHitLocation,FVector InHitNormal,UPrimitiveComponent * InHitComponent,float InHitWeight,const FDesiredFoliageInstance & InDesiredInstance=FDesiredFoliageInstance ())
```

[Разбор связанной реализации](symbols-1430.md#sym-1429326)

<a id="sym-1429665"></a>

## FPotentialInstance::PlaceInstance

Source/Runtime/Foliage/Public/InstancedFoliage.h, строка 509 · prototype

```
bool FPotentialInstance::PlaceInstance(const UWorld * InWorld,const UFoliageType * Settings,FFoliageInstance & Inst,bool bSkipCollision=false)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429327)

<a id="sym-1429666"></a>

## AInstancedFoliageActor::GetBaseComponentFromBaseId

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 37 · prototype

```
UActorComponent * AInstancedFoliageActor::GetBaseComponentFromBaseId(const FFoliageInstanceBaseId & BaseId) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429300)

<a id="sym-1429667"></a>

## AInstancedFoliageActor::ForEachFoliageInfo

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 46 · prototype

```
bool AInstancedFoliageActor::ForEachFoliageInfo(TFunctionRef<bool (UFoliageType * FoliageType,FFoliageInfo & FoliageInfo)> InOperation)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429231)

<a id="sym-1429668"></a>

## AInstancedFoliageActor::GetFoliageInfos

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 47 · function

```
const TMap<UFoliageType *,TUniqueObj<FFoliageInfo>> & AInstancedFoliageActor::GetFoliageInfos() const
```

Возвращает результат ObjectPtrDecay с аргументами FoliageInfos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–47

```
47 Возвращает ObjectPtrDecay(FoliageInfos)
```

<a id="sym-1429669"></a>

## AInstancedFoliageActor::AddFoliageInfo

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 48 · prototype

```
TUniqueObj<FFoliageInfo> & AInstancedFoliageActor::AddFoliageInfo(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429232)

<a id="sym-1429670"></a>

## AInstancedFoliageActor::AddFoliageInfo

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 49 · prototype

```
TUniqueObj<FFoliageInfo> & AInstancedFoliageActor::AddFoliageInfo(UFoliageType * FoliageType,TUniqueObj<FFoliageInfo> && FoliageInfo)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429233)

<a id="sym-1429671"></a>

## AInstancedFoliageActor::RemoveFoliageInfoAndCopyValue

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 50 · prototype

```
bool AInstancedFoliageActor::RemoveFoliageInfoAndCopyValue(UFoliageType * FoliageType,TUniqueObj<FFoliageInfo> & OutFoliageInfo)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429234)

<a id="sym-1429672"></a>

## AInstancedFoliageActor::Serialize

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 53 · prototype

```
void AInstancedFoliageActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429299)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1429673"></a>

## AInstancedFoliageActor::PostLoad

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 54 · prototype

```
void AInstancedFoliageActor::PostLoad()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429306)

<a id="sym-1429674"></a>

## AInstancedFoliageActor::DeclareConstructClasses

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 56 · prototype

```
void AInstancedFoliageActor::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429307)

<a id="sym-1429675"></a>

## AInstancedFoliageActor::AddReferencedObjects

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 59 · prototype

```
void AInstancedFoliageActor::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429322)

<a id="sym-1429676"></a>

## AInstancedFoliageActor::RerunConstructionScripts

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 65 · function

```
void AInstancedFoliageActor::RerunConstructionScripts()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1429677"></a>

## AInstancedFoliageActor::IsLevelBoundsRelevant

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 67 · function

```
bool AInstancedFoliageActor::IsLevelBoundsRelevant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1429678"></a>

## AInstancedFoliageActor::CanDeleteSelectedActor

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 71 · function

```
bool AInstancedFoliageActor::CanDeleteSelectedActor(FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1429679"></a>

## AInstancedFoliageActor::CanEditFoliageInstance

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 72 · prototype

```
bool AInstancedFoliageActor::CanEditFoliageInstance(const FFoliageInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429329)

<a id="sym-1429680"></a>

## AInstancedFoliageActor::CanMoveFoliageInstance

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 73 · prototype

```
bool AInstancedFoliageActor::CanMoveFoliageInstance(const FFoliageInstanceId & InstanceId,const ETypedElementWorldType WorldType) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429330)

<a id="sym-1429681"></a>

## AInstancedFoliageActor::GetFoliageInstanceTransform

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 74 · prototype

```
bool AInstancedFoliageActor::GetFoliageInstanceTransform(const FFoliageInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429331)

<a id="sym-1429682"></a>

## AInstancedFoliageActor::SetFoliageInstanceTransform

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 75 · prototype

```
bool AInstancedFoliageActor::SetFoliageInstanceTransform(const FFoliageInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace,bool bTeleport)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429332)

<a id="sym-1429683"></a>

## AInstancedFoliageActor::NotifyFoliageInstanceMovementStarted

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 76 · prototype

```
void AInstancedFoliageActor::NotifyFoliageInstanceMovementStarted(const FFoliageInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429333)

<a id="sym-1429684"></a>

## AInstancedFoliageActor::NotifyFoliageInstanceMovementOngoing

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 77 · prototype

```
void AInstancedFoliageActor::NotifyFoliageInstanceMovementOngoing(const FFoliageInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429334)

<a id="sym-1429685"></a>

## AInstancedFoliageActor::NotifyFoliageInstanceMovementEnded

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 78 · prototype

```
void AInstancedFoliageActor::NotifyFoliageInstanceMovementEnded(const FFoliageInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429335)

<a id="sym-1429686"></a>

## AInstancedFoliageActor::NotifyFoliageInstanceSelectionChanged

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 79 · prototype

```
void AInstancedFoliageActor::NotifyFoliageInstanceSelectionChanged(const FFoliageInstanceId & InstanceId,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429336)

<a id="sym-1429687"></a>

## AInstancedFoliageActor::DeleteFoliageInstances

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 80 · prototype

```
bool AInstancedFoliageActor::DeleteFoliageInstances(TArrayView<const FFoliageInstanceId> InstanceIds)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429337)

<a id="sym-1429688"></a>

## AInstancedFoliageActor::DuplicateFoliageInstances

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 81 · prototype

```
bool AInstancedFoliageActor::DuplicateFoliageInstances(TArrayView<const FFoliageInstanceId> InstanceIds,TArray<FFoliageInstanceId> & OutNewInstanceIds)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429338)

<a id="sym-1429689"></a>

## AInstancedFoliageActor::GetFoliageTypeForInfo

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 83 · prototype

```
UFoliageType * AInstancedFoliageActor::GetFoliageTypeForInfo(const FFoliageInfo * FoliageInfo) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429343)

<a id="sym-1429690"></a>

## AInstancedFoliageActor::HandleFoliageInstancePreMove

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 88 · prototype

```
void AInstancedFoliageActor::HandleFoliageInstancePreMove(const FFoliageInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429339)

<a id="sym-1429691"></a>

## AInstancedFoliageActor::HandleFoliageInstancePostMove

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 89 · prototype

```
void AInstancedFoliageActor::HandleFoliageInstancePostMove(const FFoliageInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429340)

<a id="sym-1429692"></a>

## AInstancedFoliageActor::GetSMInstanceManager

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 93 · prototype

```
ISMInstanceManager * AInstancedFoliageActor::GetSMInstanceManager(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429344)

Комментарий исходника

```
~ ISMInstanceManagerProvider interface
```

<a id="sym-1429693"></a>

## AInstancedFoliageActor::InternalTakeRadialDamage

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 96 · prototype

```
float AInstancedFoliageActor::InternalTakeRadialDamage(float Damage,struct FRadialDamageEvent const & RadialDamageEvent,class AController * EventInstigator,AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429328)

Комментарий исходника

```
Default InternalTakeRadialDamage behavior finds and scales damage for the closest component which isn't appropriate for foliage.
```

<a id="sym-1429694"></a>

## AInstancedFoliageActor::EnterEditMode

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 100 · prototype

```
void AInstancedFoliageActor::EnterEditMode()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429301)

<a id="sym-1429695"></a>

## AInstancedFoliageActor::ExitEditMode

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 101 · prototype

```
void AInstancedFoliageActor::ExitEditMode()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429302)

<a id="sym-1429696"></a>

## AInstancedFoliageActor::PostInitProperties

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 103 · prototype

```
void AInstancedFoliageActor::PostInitProperties()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429303)

<a id="sym-1429697"></a>

## AInstancedFoliageActor::BeginDestroy

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 104 · prototype

```
void AInstancedFoliageActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429304)

<a id="sym-1429698"></a>

## AInstancedFoliageActor::Destroyed

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 105 · prototype

```
void AInstancedFoliageActor::Destroyed()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429288)

<a id="sym-1429699"></a>

## AInstancedFoliageActor::IsListedInSceneOutliner

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 106 · prototype

```
bool AInstancedFoliageActor::IsListedInSceneOutliner() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429305)

<a id="sym-1429700"></a>

## AInstancedFoliageActor::CleanupDeletedFoliageType

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 108 · prototype

```
void AInstancedFoliageActor::CleanupDeletedFoliageType()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429321)

<a id="sym-1429701"></a>

## AInstancedFoliageActor::DetectFoliageTypeChangeAndUpdate

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 109 · prototype

```
void AInstancedFoliageActor::DetectFoliageTypeChangeAndUpdate()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429316)

<a id="sym-1429702"></a>

## AInstancedFoliageActor::GetDefaultGridSize

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 111 · prototype

```
uint32 AInstancedFoliageActor::GetDefaultGridSize(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429317)

<a id="sym-1429703"></a>

## AInstancedFoliageActor::ShouldIncludeGridSizeInName

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 112 · prototype

```
bool AInstancedFoliageActor::ShouldIncludeGridSizeInName(UWorld * InWorld,const FActorPartitionIdentifier & InIdentifier) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429318)

<a id="sym-1429704"></a>

## AInstancedFoliageActor::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 115 · prototype

```
AInstancedFoliageActor::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSelectionChanged,bool,const TArray<AActor * > &)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged,bool,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1429705"></a>

## AInstancedFoliageActor::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 118 · prototype

```
AInstancedFoliageActor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnInstanceCoundChanged,const UFoliageType *)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInstanceCoundChanged,const UFoliageType *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1429706"></a>

## AInstancedFoliageActor::GetLocalFoliageTypeForSource

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 125 · prototype

```
UFoliageType * AInstancedFoliageActor::GetLocalFoliageTypeForSource(const UObject * InSource,FFoliageInfo ** OutMeshInfo=nullptr)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429235)

Комментарий исходника

```
Performs a reverse lookup from a source object to a local foliage type (i.e. the foliage type owned exclusively by this IFA)
```

<a id="sym-1429707"></a>

## AInstancedFoliageActor::GetAllFoliageTypesForSource

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 128 · prototype

```
void AInstancedFoliageActor::GetAllFoliageTypesForSource(const UObject * InSource,TArray<const UFoliageType * > & OutFoliageTypes)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429236)

Комментарий исходника

```
Performs a reverse lookup from a source object to all the foliage types that are currently using that object (includes assets and blueprint classes)
```

<a id="sym-1429708"></a>

## AInstancedFoliageActor::FindFoliageTypeOfClass

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 130 · prototype

```
FFoliageInfo * AInstancedFoliageActor::FindFoliageTypeOfClass(TSubclassOf<UFoliageType_InstancedStaticMesh> Class)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429237)

<a id="sym-1429709"></a>

## AInstancedFoliageActor::GetOverlappingSphereCount

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 133 · prototype

```
int32 AInstancedFoliageActor::GetOverlappingSphereCount(const UFoliageType * FoliageType,const FSphere & Sphere) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429227)

Комментарий исходника

```
Finds the number of instances overlapping with the sphere.
```

<a id="sym-1429710"></a>

## AInstancedFoliageActor::GetOverlappingBoxCount

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 135 · prototype

```
int32 AInstancedFoliageActor::GetOverlappingBoxCount(const UFoliageType * FoliageType,const FBox & Box) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429228)

Комментарий исходника

```
Finds the number of instances overlapping with the box.
```

<a id="sym-1429711"></a>

## AInstancedFoliageActor::GetOverlappingBoxTransforms

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 137 · prototype

```
void AInstancedFoliageActor::GetOverlappingBoxTransforms(const UFoliageType * FoliageType,const FBox & Box,TArray<FTransform> & OutTransforms) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429229)

Комментарий исходника

```
Finds all instances in the provided box and get their transforms
```

<a id="sym-1429712"></a>

## AInstancedFoliageActor::GetOverlappingMeshCounts

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 140 · prototype

```
void AInstancedFoliageActor::GetOverlappingMeshCounts(const FSphere & Sphere,TMap<UStaticMesh *,int32> & OutCounts) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429230)

Комментарий исходника

```
Perf Warnin: potentially slow! Dev-only use recommended.
Returns list of meshes and counts for all nearby instances. OutCounts accumulates between runs.
```

<a id="sym-1429713"></a>

## AInstancedFoliageActor::FindInfo

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 143 · prototype

```
FFoliageInfo * AInstancedFoliageActor::FindInfo(const UFoliageType * InType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429238)

Комментарий исходника

```
Finds a mesh entry
```

<a id="sym-1429714"></a>

## AInstancedFoliageActor::FindInfo

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 146 · prototype

```
const FFoliageInfo * AInstancedFoliageActor::FindInfo(const UFoliageType * InType) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429239)

Комментарий исходника

```
Finds a mesh entry
```

<a id="sym-1429715"></a>

## AInstancedFoliageActor::GetInstancedFoliageActorForCurrentLevel

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 155 · prototype

```
AInstancedFoliageActor * AInstancedFoliageActor::GetInstancedFoliageActorForCurrentLevel(const UWorld * InWorld,bool bCreateIfNone=false)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429225)

Комментарий исходника

```
Get the instanced foliage actor for the current streaming level.

@param InWorld						World to create the foliage instance in
@param bCreateIfNone					Create if doesnt already exist
returns								pointer to foliage object instance
```

<a id="sym-1429716"></a>

## AInstancedFoliageActor::GetInstancedFoliageActorForLevel

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 164 · prototype

```
AInstancedFoliageActor * AInstancedFoliageActor::GetInstancedFoliageActorForLevel(ULevel * Level,bool bCreateIfNone=false)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429226)

Комментарий исходника

```
Get the instanced foliage actor for the specified streaming level.
@param InLevel						Level to create the foliage instance in
@param bCreateIfNone					Create if doesnt already exist
returns								pointer to foliage object instance
```

<a id="sym-1429717"></a>

## AInstancedFoliageActor::Get

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 174 · prototype

```
AInstancedFoliageActor * AInstancedFoliageActor::Get(UWorld * InWorld,bool bCreateIfNone,ULevel * InLevelHint=nullptr,const FVector & InLocationHint=FVector (ForceInitToZero))
```

[Разбор связанной реализации](symbols-1430.md#sym-1429240)

Комментарий исходника

```
Get the instanced foliage actor for the specified params
@param InWorld						World to create the foliage instance in
@param bCreateIfNone					Create if doesnt already exist
@param InLevelHint					Level hint for foliage instance creation
@param InLocationHint				Location hint for foliage instance creation
```

<a id="sym-1429718"></a>

## AInstancedFoliageActor::GetDefault

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 176 · prototype

```
AInstancedFoliageActor * AInstancedFoliageActor::GetDefault(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429241)

<a id="sym-1429719"></a>

## AInstancedFoliageActor::UpdateInstancePartitioning

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 178 · prototype

```
void AInstancedFoliageActor::UpdateInstancePartitioning(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429247)

<a id="sym-1429720"></a>

## AInstancedFoliageActor::MoveSelectedInstancesToActorEditorContext

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 179 · prototype

```
void AInstancedFoliageActor::MoveSelectedInstancesToActorEditorContext(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429244)

<a id="sym-1429721"></a>

## AInstancedFoliageActor::FoliageTrace

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 181 · prototype

```
bool AInstancedFoliageActor::FoliageTrace(const UWorld * InWorld,FHitResult & OutHit,const FDesiredFoliageInstance & DesiredInstance,FName InTraceTag=NAME_None,bool InbReturnFaceIndex=false,const FFoliageTraceFilterFunc & FilterFunc=FFoliageTraceFilterFunc (),bool bAverageNormal=false)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429323)

<a id="sym-1429722"></a>

## AInstancedFoliageActor::CheckCollisionWithWorld

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 182 · prototype

```
bool AInstancedFoliageActor::CheckCollisionWithWorld(const UWorld * InWorld,const UFoliageType * Settings,const FFoliageInstance & Inst,const FVector & HitNormal,const FVector & HitLocation,UPrimitiveComponent * HitComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429325)

<a id="sym-1429723"></a>

## AInstancedFoliageActor::PreEditUndo

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 184 · prototype

```
void AInstancedFoliageActor::PreEditUndo()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429289)

<a id="sym-1429724"></a>

## AInstancedFoliageActor::PostEditUndo

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 185 · prototype

```
void AInstancedFoliageActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429290)

<a id="sym-1429725"></a>

## AInstancedFoliageActor::PostDuplicate

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 186 · prototype

```
void AInstancedFoliageActor::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429291)

<a id="sym-1429726"></a>

## AInstancedFoliageActor::ShouldExport

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 187 · prototype

```
bool AInstancedFoliageActor::ShouldExport()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429292)

<a id="sym-1429727"></a>

## AInstancedFoliageActor::ShouldImport

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 188 · prototype

```
bool AInstancedFoliageActor::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429293)

<a id="sym-1429728"></a>

## AInstancedFoliageActor::MapRebuild

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 191 · prototype

```
void AInstancedFoliageActor::MapRebuild()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429297)

Комментарий исходника

```
Called in response to BSP rebuilds to migrate foliage from obsolete to new components.
```

<a id="sym-1429729"></a>

## AInstancedFoliageActor::MoveInstancesForComponentToCurrentLevel

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 194 · prototype

```
void AInstancedFoliageActor::MoveInstancesForComponentToCurrentLevel(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429262)

Комментарий исходника

```
Moves instances based on the specified component to the current streaming level
```

<a id="sym-1429730"></a>

## AInstancedFoliageActor::MoveInstancesForComponentToLevel

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 195 · prototype

```
void AInstancedFoliageActor::MoveInstancesForComponentToLevel(UActorComponent * InComponent,ULevel * TargetLevel)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429263)

<a id="sym-1429731"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 199 · prototype

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UPrimitiveComponent * InOldComponent,UPrimitiveComponent * InNewComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429266)

Комментарий исходника

```
Change all instances based on one component to a new component (possible in another level).
The instances keep the same world locations
```

<a id="sym-1429732"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 200 · prototype

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UPrimitiveComponent * InOldComponent,const FBox & InBoxWithInstancesToMove,UPrimitiveComponent * InNewComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429264)

<a id="sym-1429733"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 201 · prototype

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UWorld * InWorld,UPrimitiveComponent * InOldComponent,const FBox & InBoxWithInstancesToMove,UPrimitiveComponent * InNewComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429270)

<a id="sym-1429734"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 202 · prototype

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UWorld * InWorld,UPrimitiveComponent * InOldComponent,UPrimitiveComponent * InNewComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429269)

<a id="sym-1429735"></a>

## AInstancedFoliageActor::MoveSelectedInstancesToLevel

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 205 · prototype

```
void AInstancedFoliageActor::MoveSelectedInstancesToLevel(ULevel * InTargetLevel)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429272)

Комментарий исходника

```
Move selected instances to a foliage actor in target level
```

<a id="sym-1429736"></a>

## AInstancedFoliageActor::MoveAllInstancesToLevel

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 208 · prototype

```
void AInstancedFoliageActor::MoveAllInstancesToLevel(ULevel * InTargetLevel)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429273)

Комментарий исходника

```
Move all instances to a foliage actor in target level
```

<a id="sym-1429737"></a>

## AInstancedFoliageActor::MoveInstancesToLevel

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 211 · prototype

```
void AInstancedFoliageActor::MoveInstancesToLevel(ULevel * InTargetLevel,TSet<int32> & InInstanceList,FFoliageInfo * InCurrentMeshInfo,UFoliageType * InFoliageType,bool bSelect=false)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429271)

Комментарий исходника

```
Move instances to a foliage actor in target level
```

<a id="sym-1429738"></a>

## AInstancedFoliageActor::GetInstancesForComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 214 · prototype

```
TMap<UFoliageType *,TArray<const FFoliageInstancePlacementInfo * >> AInstancedFoliageActor::GetInstancesForComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429274)

Комментарий исходника

```
Returns a map of Static Meshes and their placed instances attached to a component.
```

<a id="sym-1429739"></a>

## AInstancedFoliageActor::DeleteInstancesForComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 217 · prototype

```
void AInstancedFoliageActor::DeleteInstancesForComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429253)

Комментарий исходника

```
Deletes the instances attached to a component
```

<a id="sym-1429740"></a>

## AInstancedFoliageActor::DeleteInstancesForComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 218 · prototype

```
void AInstancedFoliageActor::DeleteInstancesForComponent(UActorComponent * InComponent,const UFoliageType * InFoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429254)

<a id="sym-1429741"></a>

## AInstancedFoliageActor::DeleteInstancesForComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 221 · prototype

```
void AInstancedFoliageActor::DeleteInstancesForComponent(UWorld * InWorld,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429255)

Комментарий исходника

```
Deletes the instances attached to a component, traverses all foliage actors in the world
```

<a id="sym-1429742"></a>

## AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 224 · prototype

```
bool AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponent(const UProceduralFoliageComponent * InProceduralFoliageComponent,bool bInRebuildTree)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429258)

Комментарий исходника

```
Deletes the instances spawned by a procedural component
```

<a id="sym-1429743"></a>

## AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 225 · prototype

```
bool AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponent(const FGuid & InProceduralGuid,bool bInRebuildTree)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429259)

<a id="sym-1429744"></a>

## AInstancedFoliageActor::DeleteInstancesForAllProceduralFoliageComponents

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 226 · prototype

```
bool AInstancedFoliageActor::DeleteInstancesForAllProceduralFoliageComponents(bool bInRebuildTree)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429257)

<a id="sym-1429745"></a>

## AInstancedFoliageActor::ContainsInstancesFromProceduralFoliageComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 229 · prototype

```
bool AInstancedFoliageActor::ContainsInstancesFromProceduralFoliageComponent(const UProceduralFoliageComponent * InProceduralFoliageComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429260)

Комментарий исходника

```
@return True if any instances exist that were spawned by the given procedural component
```

<a id="sym-1429746"></a>

## AInstancedFoliageActor::ContainsInstancesFromProceduralFoliageComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 230 · prototype

```
bool AInstancedFoliageActor::ContainsInstancesFromProceduralFoliageComponent(const FGuid & InProceduralGuid)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429261)

<a id="sym-1429747"></a>

## AInstancedFoliageActor::FindOrAddMesh

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 233 · prototype

```
FFoliageInfo * AInstancedFoliageActor::FindOrAddMesh(UFoliageType * InType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429275)

Комментарий исходника

```
Finds a mesh entry or adds it if it doesn't already exist
```

<a id="sym-1429748"></a>

## AInstancedFoliageActor::AddFoliageType

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 235 · prototype

```
UFoliageType * AInstancedFoliageActor::AddFoliageType(const UFoliageType * InType,FFoliageInfo ** OutInfo=nullptr)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429276)

<a id="sym-1429749"></a>

## AInstancedFoliageActor::AddMesh

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 237 · prototype

```
FFoliageInfo * AInstancedFoliageActor::AddMesh(UStaticMesh * InMesh,UFoliageType ** OutSettings=nullptr,const UFoliageType_InstancedStaticMesh * DefaultSettings=nullptr)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429277)

Комментарий исходника

```
Add a new static mesh.
```

<a id="sym-1429750"></a>

## AInstancedFoliageActor::AddMesh

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 238 · prototype

```
FFoliageInfo * AInstancedFoliageActor::AddMesh(UFoliageType * InType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429278)

<a id="sym-1429751"></a>

## AInstancedFoliageActor::RemoveFoliageType

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 241 · prototype

```
void AInstancedFoliageActor::RemoveFoliageType(UFoliageType ** InFoliageType,int32 Num)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429279)

Комментарий исходника

```
Remove the FoliageType from the list, and all its instances.
```

<a id="sym-1429752"></a>

## AInstancedFoliageActor::SelectInstance

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 244 · prototype

```
void AInstancedFoliageActor::SelectInstance(UInstancedStaticMeshComponent * InComponent,int32 InComponentInstanceIndex,bool bToggle)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429281)

Комментарий исходника

```
Select an individual instance.
```

<a id="sym-1429753"></a>

## AInstancedFoliageActor::SelectInstance

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 247 · prototype

```
bool AInstancedFoliageActor::SelectInstance(AActor * InActor,bool bToggle)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429282)

Комментарий исходника

```
Select an individual instance.
```

<a id="sym-1429754"></a>

## AInstancedFoliageActor::GetSelectionBoundingBox

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 250 · prototype

```
FBox AInstancedFoliageActor::GetSelectionBoundingBox() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429283)

Комментарий исходника

```
Get the bounds of all selected instances
```

<a id="sym-1429755"></a>

## AInstancedFoliageActor::HasSelectedInstances

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 253 · prototype

```
bool AInstancedFoliageActor::HasSelectedInstances() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429284)

Комментарий исходника

```
Whether actor has selected instances
```

<a id="sym-1429756"></a>

## AInstancedFoliageActor::GetSelectedInstancesFoliageType

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 256 · prototype

```
TMap<UFoliageType *,FFoliageInfo * > AInstancedFoliageActor::GetSelectedInstancesFoliageType()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429287)

Комментарий исходника

```
Will return all the foliage type used by currently selected instances
```

<a id="sym-1429757"></a>

## AInstancedFoliageActor::FindFoliageType

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 259 · prototype

```
const UFoliageType * AInstancedFoliageActor::FindFoliageType(const FFoliageInfo * InFoliageInfo) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429285)

Комментарий исходника

```
Returns FoliageType associated to this FoliageInfo
```

<a id="sym-1429758"></a>

## AInstancedFoliageActor::GetAllInstancesFoliageType

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 262 · prototype

```
TMap<UFoliageType *,FFoliageInfo * > AInstancedFoliageActor::GetAllInstancesFoliageType()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429286)

Комментарий исходника

```
Will return all the foliage type used
```

<a id="sym-1429759"></a>

## AInstancedFoliageActor::ApplySelection

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 265 · prototype

```
void AInstancedFoliageActor::ApplySelection(bool bApply)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429294)

Комментарий исходника

```
Propagate the selected instances to the actual foliage implementation
```

<a id="sym-1429760"></a>

## AInstancedFoliageActor::GetSelectionLocation

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 268 · prototype

```
bool AInstancedFoliageActor::GetSelectionLocation(FBox & OutLocation) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429295)

Комментарий исходника

```
Returns the location for the widget
```

<a id="sym-1429761"></a>

## AInstancedFoliageActor::HasFoliageAttached

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 271 · prototype

```
bool AInstancedFoliageActor::HasFoliageAttached(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429296)

Комментарий исходника

```
Whether there any foliage instances painted on specified component
```

<a id="sym-1429762"></a>

## AInstancedFoliageActor::NotifyFoliageTypeChanged

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 274 · prototype

```
void AInstancedFoliageActor::NotifyFoliageTypeChanged(UFoliageType * FoliageType,bool bSourceChanged)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429309)

Комментарий исходника

```
Called to notify InstancedFoliageActor that a UFoliageType has been modified
```

<a id="sym-1429763"></a>

## AInstancedFoliageActor::NotifyFoliageTypeWillChange

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 275 · prototype

```
void AInstancedFoliageActor::NotifyFoliageTypeWillChange(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429313)

<a id="sym-1429764"></a>

## AInstancedFoliageActor::DECLARE_EVENT_OneParam

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 277 · prototype

```
AInstancedFoliageActor::DECLARE_EVENT_OneParam(AInstancedFoliageActor,FOnFoliageTypeMeshChanged,UFoliageType *)
```

Явное объявление · строки 277–277

```
Объявляет событие. Аргументы объявления — (AInstancedFoliageActor,FOnFoliageTypeMeshChanged,UFoliageType *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1429765"></a>

## AInstancedFoliageActor::OnFoliageTypeMeshChanged

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 278 · function

```
FOnFoliageTypeMeshChanged & AInstancedFoliageActor::OnFoliageTypeMeshChanged()
```

Границы Ctags · строки 278–278

```
278 Возвращает OnFoliageTypeMeshChangedEvent
```

<a id="sym-1429766"></a>

## AInstancedFoliageActor::RepairDuplicateIFA

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 281 · prototype

```
void AInstancedFoliageActor::RepairDuplicateIFA(AInstancedFoliageActor * InDuplicateIFA)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429308)

Комментарий исходника

```
Fix up a duplicate IFA
```

<a id="sym-1429767"></a>

## AInstancedFoliageActor::RemoveBaseComponentOnFoliageTypeInstances

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 283 · prototype

```
void AInstancedFoliageActor::RemoveBaseComponentOnFoliageTypeInstances(UFoliageType * FoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429310)

<a id="sym-1429768"></a>

## AInstancedFoliageActor::AddInstances

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 286 · prototype

```
void AInstancedFoliageActor::AddInstances(UObject * WorldContextObject,UFoliageType * InFoliageType,const TArray<FTransform> & InTransforms)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429311)

<a id="sym-1429769"></a>

## AInstancedFoliageActor::RemoveAllInstances

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 289 · prototype

```
void AInstancedFoliageActor::RemoveAllInstances(UObject * WorldContextObject,UFoliageType * InFoliageType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429312)

<a id="sym-1429770"></a>

## AInstancedFoliageActor::ClearSelection

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 300 · prototype

```
void AInstancedFoliageActor::ClearSelection()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429280)

<a id="sym-1429771"></a>

## AInstancedFoliageActor::MoveInstancesToNewComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 301 · prototype

```
void AInstancedFoliageActor::MoveInstancesToNewComponent(UPrimitiveComponent * InOldComponent,UPrimitiveComponent * InNewComponent,TFunctionRef<TArray<int32> (const FFoliageInfo &)> GetInstancesToMoveFunc)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429268)

<a id="sym-1429772"></a>

## AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponentInternal

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 302 · prototype

```
bool AInstancedFoliageActor::DeleteInstancesForProceduralFoliageComponentInternal(const FGuid & InProceduralGuid,bool bInRebuildTree,bool bInDeleteAll)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429256)

<a id="sym-1429773"></a>

## AInstancedFoliageActor::MoveInstancesForMovedComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 305 · prototype

```
bool AInstancedFoliageActor::MoveInstancesForMovedComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429252)

<a id="sym-1429774"></a>

## AInstancedFoliageActor::UpdateInstancePartitioningForMovedComponent

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 306 · prototype

```
void AInstancedFoliageActor::UpdateInstancePartitioningForMovedComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429250)

<a id="sym-1429775"></a>

## AInstancedFoliageActor::MoveInstancesForMovedOwnedActors

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 308 · prototype

```
void AInstancedFoliageActor::MoveInstancesForMovedOwnedActors(AActor * InActor)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429242)

<a id="sym-1429776"></a>

## AInstancedFoliageActor::UpdateFoliageActorInstance

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 310 · prototype

```
void AInstancedFoliageActor::UpdateFoliageActorInstance(AActor * InActor)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429314)

<a id="sym-1429777"></a>

## AInstancedFoliageActor::DeleteFoliageActorInstance

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 311 · prototype

```
void AInstancedFoliageActor::DeleteFoliageActorInstance(AActor * InActor)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429315)

<a id="sym-1429778"></a>

## AInstancedFoliageActor::PostApplyLevelOffset

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 313 · prototype

```
void AInstancedFoliageActor::PostApplyLevelOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429320)

<a id="sym-1429779"></a>

## AInstancedFoliageActor::PostApplyLevelTransform

Source/Runtime/Foliage/Public/InstancedFoliageActor.h, строка 314 · prototype

```
void AInstancedFoliageActor::PostApplyLevelTransform(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429319)

<a id="sym-1429780"></a>

## FFoliageCustomVersion::FFoliageCustomVersion

Source/Runtime/Foliage/Public/InstancedFoliageCustomVersion.h, строка 55 · function

```
FFoliageCustomVersion::FFoliageCustomVersion()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1429781"></a>

## AInteractiveFoliageActor::SetupCollisionCylinder

Source/Runtime/Foliage/Public/InteractiveFoliageActor.h, строка 89 · prototype

```
void AInteractiveFoliageActor::SetupCollisionCylinder()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428869)

Комментарий исходника

```
@todo document
```

<a id="sym-1429782"></a>

## AInteractiveFoliageActor::CapsuleTouched

Source/Runtime/Foliage/Public/InteractiveFoliageActor.h, строка 93 · prototype

```
void AInteractiveFoliageActor::CapsuleTouched(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & OverlapInfo)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428868)

Комментарий исходника

```
Called when capsule is touched
```

<a id="sym-1429783"></a>

## AInteractiveFoliageActor::Tick

Source/Runtime/Foliage/Public/InteractiveFoliageActor.h, строка 96 · prototype

```
void AInteractiveFoliageActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428870)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1429784"></a>

## AInteractiveFoliageActor::PostActorCreated

Source/Runtime/Foliage/Public/InteractiveFoliageActor.h, строка 97 · prototype

```
void AInteractiveFoliageActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428871)

<a id="sym-1429785"></a>

## AInteractiveFoliageActor::TakeDamage

Source/Runtime/Foliage/Public/InteractiveFoliageActor.h, строка 98 · prototype

```
float AInteractiveFoliageActor::TakeDamage(float DamageAmount,struct FDamageEvent const & DamageEvent,class AController * EventInstigator,class AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1429.md#sym-1428867)

<a id="sym-1429786"></a>

## AInteractiveFoliageActor::PostLoad

Source/Runtime/Foliage/Public/InteractiveFoliageActor.h, строка 102 · prototype

```
void AInteractiveFoliageActor::PostLoad()
```

[Разбор связанной реализации](symbols-1429.md#sym-1428872)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1429787"></a>

## FProceduralFoliageBroadphase::FProceduralFoliageBroadphase

Source/Runtime/Foliage/Public/ProceduralFoliageBroadphase.h, строка 12 · prototype

```
FProceduralFoliageBroadphase::FProceduralFoliageBroadphase(float TileSize=0.f,float MinimumQuadTreeSize=100.f)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429361)

<a id="sym-1429788"></a>

## FProceduralFoliageBroadphase::FProceduralFoliageBroadphase

Source/Runtime/Foliage/Public/ProceduralFoliageBroadphase.h, строка 13 · prototype

```
FProceduralFoliageBroadphase::FProceduralFoliageBroadphase(const FProceduralFoliageBroadphase & OtherBroadphase)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429362)

<a id="sym-1429789"></a>

## FProceduralFoliageBroadphase::operator =

Source/Runtime/Foliage/Public/ProceduralFoliageBroadphase.h, строка 14 · prototype

```
FProceduralFoliageBroadphase & FProceduralFoliageBroadphase::operator =(const FProceduralFoliageBroadphase & OtherBroadphase)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429363)

<a id="sym-1429790"></a>

## FProceduralFoliageBroadphase::TestAgainstAABB

Source/Runtime/Foliage/Public/ProceduralFoliageBroadphase.h, строка 16 · prototype

```
bool FProceduralFoliageBroadphase::TestAgainstAABB(FProceduralFoliageInstance * Instance)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429366)

<a id="sym-1429791"></a>

## FProceduralFoliageBroadphase::Insert

Source/Runtime/Foliage/Public/ProceduralFoliageBroadphase.h, строка 17 · prototype

```
void FProceduralFoliageBroadphase::Insert(FProceduralFoliageInstance * Instance)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429367)

<a id="sym-1429792"></a>

## FProceduralFoliageBroadphase::GetOverlaps

Source/Runtime/Foliage/Public/ProceduralFoliageBroadphase.h, строка 18 · prototype

```
bool FProceduralFoliageBroadphase::GetOverlaps(FProceduralFoliageInstance * Instance,TArray<FProceduralFoliageOverlap> & Overlaps) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429369)

<a id="sym-1429793"></a>

## FProceduralFoliageBroadphase::GetInstancesInBox

Source/Runtime/Foliage/Public/ProceduralFoliageBroadphase.h, строка 19 · prototype

```
void FProceduralFoliageBroadphase::GetInstancesInBox(const FBox2D & Box,TArray<FProceduralFoliageInstance * > & Instances) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429371)

<a id="sym-1429794"></a>

## FProceduralFoliageBroadphase::Remove

Source/Runtime/Foliage/Public/ProceduralFoliageBroadphase.h, строка 20 · prototype

```
void FProceduralFoliageBroadphase::Remove(FProceduralFoliageInstance * Instance)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429370)

<a id="sym-1429795"></a>

## FProceduralFoliageBroadphase::Empty

Source/Runtime/Foliage/Public/ProceduralFoliageBroadphase.h, строка 21 · prototype

```
void FProceduralFoliageBroadphase::Empty()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429364)

<a id="sym-1429796"></a>

## FTileLayout::FTileLayout

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 20 · function

```
FTileLayout::FTileLayout()
```

AST · строки 20–23

```
21 Инициализирует — : BottomLeftX(0), BottomLeftY(0), NumTilesX(0), NumTilesY(0), HalfHeight(0.f)
22 Пустое тело функции.
```

<a id="sym-1429797"></a>

## UProceduralFoliageComponent::FGenerateProceduralContentParams::FGenerateProceduralContentParams

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 84 · function

```
UProceduralFoliageComponent::FGenerateProceduralContentParams::FGenerateProceduralContentParams()
```

AST · строки 84–90

```
85 Инициализирует — : FoliageSpawner(nullptr) , Bounds(EForceInit::ForceInit) , TileOverlap(0.f) , ProceduralVolumeInstance(nullptr)
89 Пустое тело функции.
```

<a id="sym-1429798"></a>

## UProceduralFoliageComponent::PostEditImport

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 100 · prototype

```
void UProceduralFoliageComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429387)

Комментарий исходника

```
UObject interface
```

<a id="sym-1429799"></a>

## UProceduralFoliageComponent::GetGenerateProceduralContentParams

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 105 · prototype

```
FGenerateProceduralContentParams UProceduralFoliageComponent::GetGenerateProceduralContentParams() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429376)

Комментарий исходника

```
Returns a params struct based on this component properties.
```

<a id="sym-1429800"></a>

## UProceduralFoliageComponent::ResimulateProceduralFoliage

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 111 · prototype

```
bool UProceduralFoliageComponent::ResimulateProceduralFoliage(TFunctionRef<void (const TArray<FDesiredFoliageInstance> &)> AddInstancesFunc)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429388)

Комментарий исходника

```
Runs the procedural foliage simulation, removes the old result, creates instances with the new result
@return True if the simulation succeeded
```

<a id="sym-1429801"></a>

## UProceduralFoliageComponent::GenerateProceduralContent

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 117 · prototype

```
bool UProceduralFoliageComponent::GenerateProceduralContent(TArray<FDesiredFoliageInstance> & OutInstances)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429384)

Комментарий исходника

```
Runs the procedural foliage simulation to generate a list of desired instances to spawn.
@return True if the simulation succeeded
```

<a id="sym-1429802"></a>

## UProceduralFoliageComponent::GenerateProceduralContent

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 118 · prototype

```
bool UProceduralFoliageComponent::GenerateProceduralContent(const FGenerateProceduralContentParams & InParams,TArray<FDesiredFoliageInstance> & OutInstances)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429385)

<a id="sym-1429803"></a>

## UProceduralFoliageComponent::RemoveProceduralContent

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 121 · prototype

```
void UProceduralFoliageComponent::RemoveProceduralContent(bool bInRebuildTree=true)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429389)

Комментарий исходника

```
Removes all spawned foliage instances in the level that were spawned by this component
```

<a id="sym-1429804"></a>

## UProceduralFoliageComponent::RemoveProceduralContent

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 122 · prototype

```
void UProceduralFoliageComponent::RemoveProceduralContent(UWorld * InWorld,const FGuid & InProceduralGuid,bool bInRebuildTree,TSet<AInstancedFoliageActor * > & OutModifiedActors)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429390)

<a id="sym-1429805"></a>

## UProceduralFoliageComponent::HasSpawnedAnyInstances

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 125 · prototype

```
bool UProceduralFoliageComponent::HasSpawnedAnyInstances()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429391)

Комментарий исходника

```
@return True if any foliage instances in the level were spawned by this component
```

<a id="sym-1429806"></a>

## UProceduralFoliageComponent::GetWorldPosition

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 128 · prototype

```
FVector UProceduralFoliageComponent::GetWorldPosition() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429382)

Комментарий исходника

```
@return The position in world space of the bottom-left corner of the bottom-left-most active tile
```

<a id="sym-1429807"></a>

## UProceduralFoliageComponent::GetWorldPosition

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 129 · prototype

```
FVector UProceduralFoliageComponent::GetWorldPosition(const FGenerateProceduralContentParams & Param)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429383)

<a id="sym-1429808"></a>

## UProceduralFoliageComponent::GetBounds

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 132 · prototype

```
FBox UProceduralFoliageComponent::GetBounds() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429374)

Комментарий исходника

```
@return The bounds of area encompassed by the simulation
```

<a id="sym-1429809"></a>

## UProceduralFoliageComponent::GetBoundsBodyInstance

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 135 · prototype

```
FBodyInstance * UProceduralFoliageComponent::GetBoundsBodyInstance() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429375)

Комментарий исходника

```
@return The body instanced used for bounds checking
```

<a id="sym-1429810"></a>

## UProceduralFoliageComponent::GetTileLayout

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 138 · prototype

```
void UProceduralFoliageComponent::GetTileLayout(FTileLayout & OutTileLayout) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429378)

Комментарий исходника

```
Determines the basic layout of the tiles used in the simulation
```

<a id="sym-1429811"></a>

## UProceduralFoliageComponent::GetTileLayout

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 139 · prototype

```
void UProceduralFoliageComponent::GetTileLayout(const FGenerateProceduralContentParams & Params,FTileLayout & OutTileLayout)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429377)

<a id="sym-1429812"></a>

## UProceduralFoliageComponent::SetSpawningVolume

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 141 · function

```
void UProceduralFoliageComponent::SetSpawningVolume(AVolume * InSpawningVolume)
```

Выполняет присваивание SpawningVolume из InSpawningVolume. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в SpawningVolume значение InSpawningVolume
```

<a id="sym-1429813"></a>

## UProceduralFoliageComponent::GetProceduralGuid

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 142 · function

```
const FGuid & UProceduralFoliageComponent::GetProceduralGuid() const
```

Границы Ctags · строки 142–142

```
142 Возвращает ProceduralGuid
```

<a id="sym-1429814"></a>

## UProceduralFoliageComponent::LoadSimulatedRegion

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 145 · prototype

```
void UProceduralFoliageComponent::LoadSimulatedRegion()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429379)

<a id="sym-1429815"></a>

## UProceduralFoliageComponent::UnloadSimulatedRegion

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 146 · prototype

```
void UProceduralFoliageComponent::UnloadSimulatedRegion()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429380)

<a id="sym-1429816"></a>

## UProceduralFoliageComponent::IsSimulatedRegionLoaded

Source/Runtime/Foliage/Public/ProceduralFoliageComponent.h, строка 147 · prototype

```
bool UProceduralFoliageComponent::IsSimulatedRegionLoaded()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429381)

<a id="sym-1429817"></a>

## FProceduralFoliageOverlap::FProceduralFoliageOverlap

Source/Runtime/Foliage/Public/ProceduralFoliageInstance.h, строка 46 · function

```
FProceduralFoliageOverlap::FProceduralFoliageOverlap(FProceduralFoliageInstance * InA,FProceduralFoliageInstance * InB,ESimulationOverlap::Type InType)
```

AST · строки 46–50

```
47 Инициализирует — : A(InA) , B(InB) , OverlapType(InType)
50 Пустое тело функции.
```

<a id="sym-1429818"></a>

## FProceduralFoliageInstance::FProceduralFoliageInstance

Source/Runtime/Foliage/Public/ProceduralFoliageInstance.h, строка 62 · prototype

```
GENERATED_USTRUCT_BODY () FProceduralFoliageInstance::FProceduralFoliageInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1429819"></a>

## FProceduralFoliageInstance::Domination

Source/Runtime/Foliage/Public/ProceduralFoliageInstance.h, строка 64 · prototype

```
FProceduralFoliageInstance * FProceduralFoliageInstance::Domination(FProceduralFoliageInstance * A,FProceduralFoliageInstance * B,ESimulationOverlap::Type OverlapType)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429395)

<a id="sym-1429820"></a>

## FProceduralFoliageInstance::GetMaxRadius

Source/Runtime/Foliage/Public/ProceduralFoliageInstance.h, строка 66 · prototype

```
float FProceduralFoliageInstance::GetMaxRadius() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429396)

<a id="sym-1429821"></a>

## FProceduralFoliageInstance::GetShadeRadius

Source/Runtime/Foliage/Public/ProceduralFoliageInstance.h, строка 67 · prototype

```
float FProceduralFoliageInstance::GetShadeRadius() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429397)

<a id="sym-1429822"></a>

## FProceduralFoliageInstance::GetCollisionRadius

Source/Runtime/Foliage/Public/ProceduralFoliageInstance.h, строка 68 · prototype

```
float FProceduralFoliageInstance::GetCollisionRadius() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429398)

<a id="sym-1429823"></a>

## FProceduralFoliageInstance::IsAlive

Source/Runtime/Foliage/Public/ProceduralFoliageInstance.h, строка 70 · function

```
bool FProceduralFoliageInstance::IsAlive() const
```

AST · строки 70–70

```
70 Возвращает bAlive
```

<a id="sym-1429824"></a>

## FProceduralFoliageInstance::TerminateInstance

Source/Runtime/Foliage/Public/ProceduralFoliageInstance.h, строка 72 · prototype

```
void FProceduralFoliageInstance::TerminateInstance()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429399)

<a id="sym-1429825"></a>

## UProceduralFoliageSpawner::Simulate

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 57 · prototype

```
void UProceduralFoliageSpawner::Simulate(int32 NumSteps=-1)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429407)

<a id="sym-1429826"></a>

## UProceduralFoliageSpawner::Empty

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 58 · prototype

```
void UProceduralFoliageSpawner::Empty()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429405)

<a id="sym-1429827"></a>

## UProceduralFoliageSpawner::GetRandomNumber

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 60 · prototype

```
int32 UProceduralFoliageSpawner::GetRandomNumber()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429409)

<a id="sym-1429828"></a>

## UProceduralFoliageSpawner::GetFoliageTypes

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 62 · function

```
const TArray<FFoliageTypeObject> & UProceduralFoliageSpawner::GetFoliageTypes() const
```

Границы Ctags · строки 62–62

```
62 Возвращает FoliageTypes
```

<a id="sym-1429829"></a>

## UProceduralFoliageSpawner::UsesOverrideFoliageTerrainMaterials

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 64 · function

```
bool UProceduralFoliageSpawner::UsesOverrideFoliageTerrainMaterials() const
```

AST · строки 64–64

```
64 Возвращает bUseOverrideFoliageTerrainMaterials
```

<a id="sym-1429830"></a>

## UProceduralFoliageSpawner::GetFoliageTerrainMaterials

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 66 · function

```
const TArray<TSoftObjectPtr<UMaterialInterface>> & UProceduralFoliageSpawner::GetFoliageTerrainMaterials() const
```

Границы Ctags · строки 66–66

```
66 Возвращает OverrideFoliageTerrainMaterials
```

<a id="sym-1429831"></a>

## UProceduralFoliageSpawner::GetInstancesToSpawn

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 69 · prototype

```
void UProceduralFoliageSpawner::GetInstancesToSpawn(TArray<FProceduralFoliageInstance> & OutInstances,const FVector & Min=FVector (-FLT_MAX,-FLT_MAX,-FLT_MAX),const FVector & Max=FVector (FLT_MAX,FLT_MAX,FLT_MAX)) const
```

Комментарий исходника

```
Returns the instances that need to spawn for a given min,max region
```

<a id="sym-1429832"></a>

## UProceduralFoliageSpawner::Serialize

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 71 · prototype

```
void UProceduralFoliageSpawner::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429404)

<a id="sym-1429833"></a>

## UProceduralFoliageSpawner::GetRandomTile

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 74 · prototype

```
const UProceduralFoliageTile * UProceduralFoliageSpawner::GetRandomTile(int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429406)

Комментарий исходника

```
Takes a tile index and returns a random tile associated with that index.
```

<a id="sym-1429834"></a>

## UProceduralFoliageSpawner::CreateTempTile

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 77 · prototype

```
UProceduralFoliageTile * UProceduralFoliageSpawner::CreateTempTile()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429401)

Комментарий исходника

```
Creates a temporary empty tile with the appropriate settings created for it.
```

<a id="sym-1429835"></a>

## UProceduralFoliageSpawner::CreateProceduralFoliageInstances

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 80 · prototype

```
void UProceduralFoliageSpawner::CreateProceduralFoliageInstances()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429402)

<a id="sym-1429836"></a>

## UProceduralFoliageSpawner::SetClean

Source/Runtime/Foliage/Public/ProceduralFoliageSpawner.h, строка 82 · prototype

```
void UProceduralFoliageSpawner::SetClean()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429403)

<a id="sym-1429837"></a>

## UProceduralFoliageTile::Simulate

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 40 · prototype

```
void UProceduralFoliageTile::Simulate(const UProceduralFoliageSpawner * InFoliageSpawner,const int32 RandomSeed,const int32 MaxNumSteps,const int32 InLastCancel)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429428)

Комментарий исходника

```
Procedurally determine the placement of foliage instances.
@param InFoliageSpawner the foliage spawner containing the various foliage types to simulate
@param RandomSeed For seeding (in the RNG sense) the random dispersion of seeds (in the foliage sense)
@param MaxNumSteps The maximum number of steps to run the simulation
```

<a id="sym-1429838"></a>

## UProceduralFoliageTile::ExtractDesiredInstances

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 45 · prototype

```
void UProceduralFoliageTile::ExtractDesiredInstances(TArray<FDesiredFoliageInstance> & OutDesiredInstances,const FTransform & WorldTM,const FVector2D & ActorVolumeLocation,FVector::FReal ActorVolumeMaxExtent,const FGuid & ProceduralGuid,const FVector::FReal HalfHeight,const FBodyInstance * VolumeBodyInstance,bool bEmptyTileInfo=true)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429430)

Комментарий исходника

```
Extracts information on each instance that should be spawned based on the simulation.
```

<a id="sym-1429839"></a>

## UProceduralFoliageTile::CopyInstancesToTile

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 54 · prototype

```
void UProceduralFoliageTile::CopyInstancesToTile(UProceduralFoliageTile * ToTile,const FBox2D & LocalAABB,const FTransform & RelativeTM,const float Overlap) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429431)

Комментарий исходника

```
Copies instances within this tile to another
@param ToTile The tile to copy instances to
@param LocalAABB The region (in local space) to copy instances from
@param RelativeTM The transform of the destination tile relative to this tile
@param Overlap The amount by which the tiles are overlapping
```

<a id="sym-1429840"></a>

## UProceduralFoliageTile::RemoveInstance

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 60 · prototype

```
void UProceduralFoliageTile::RemoveInstance(FProceduralFoliageInstance * Inst)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429422)

Комментарий исходника

```
Removes a single instance from the tile
@param Inst The instance to remove
```

<a id="sym-1429841"></a>

## UProceduralFoliageTile::RemoveInstances

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 63 · prototype

```
void UProceduralFoliageTile::RemoveInstances()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429420)

Комментарий исходника

```
Removes all instances from the tile
```

<a id="sym-1429842"></a>

## UProceduralFoliageTile::Empty

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 66 · prototype

```
void UProceduralFoliageTile::Empty()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429432)

Комментарий исходника

```
Empty arrays and sets
```

<a id="sym-1429843"></a>

## UProceduralFoliageTile::InitSimulation

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 69 · prototype

```
void UProceduralFoliageTile::InitSimulation(const UProceduralFoliageSpawner * InFoliageSpawner,const int32 InRandomSeed)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429424)

Комментарий исходника

```
Initializes the tile for simulation. Called automatically by Simulate, so only bother to call if the tile won't actually simulate.
```

<a id="sym-1429844"></a>

## UProceduralFoliageTile::GetResourceSizeEx

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 72 · prototype

```
void UProceduralFoliageTile::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429433)

Комментарий исходника

```
UObject interface
```

<a id="sym-1429845"></a>

## UProceduralFoliageTile::BeginDestroy

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 73 · prototype

```
void UProceduralFoliageTile::BeginDestroy()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429429)

<a id="sym-1429846"></a>

## UProceduralFoliageTile::GetInstancesInAABB

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 85 · prototype

```
void UProceduralFoliageTile::GetInstancesInAABB(const FBox2D & LocalAABB,TArray<FProceduralFoliageInstance * > & OutInstances,bool bFullyContainedOnly=true) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429434)

Комментарий исходника

```
Finds all the instances within an AABB. The instances are returned in the space local to the AABB.
That is, an instance in the bottom left AABB will have a coordinate of (0,0).

@param LocalAABB The AABB to get instances within
@param OutInstances Contains the instances within the specified AABB
@param bFullyContainedOnly If true, will only get instances that are fully contained within the AABB
```

<a id="sym-1429847"></a>

## UProceduralFoliageTile::AddInstances

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 93 · prototype

```
void UProceduralFoliageTile::AddInstances(const TArray<FProceduralFoliageInstance * > & NewInstances,const FTransform & ToLocalTM,const FBox2D & InnerLocalAABB)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429436)

Комментарий исходника

```
Adds procedural instances to the tile from some external source.
@param The new instances to add to the tile
@param ToLocalTM Used to transform the new instances to this tile's local space
@param InnerLocalAABB New instances outside this region will be tracked for blocking purposes only (and never spawned)
```

<a id="sym-1429848"></a>

## UProceduralFoliageTile::InstancesToArray

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 96 · prototype

```
void UProceduralFoliageTile::InstancesToArray()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429421)

Комментарий исходника

```
Fills the InstancesArray by iterating through the contents of the InstancesSet
```

<a id="sym-1429849"></a>

## UProceduralFoliageTile::RunSimulation

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 101 · prototype

```
void UProceduralFoliageTile::RunSimulation(const int32 MaxNumSteps,bool bOnlyInShade)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429427)

Комментарий исходника

```
Run the simulation for the appropriate number of steps. 
@param bOnlyInShade Whether the simulation should run exclusively within existing shade from other instances
```

<a id="sym-1429850"></a>

## UProceduralFoliageTile::StepSimulation

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 104 · prototype

```
void UProceduralFoliageTile::StepSimulation()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429426)

Комментарий исходника

```
Advance the simulation by a step (think of a step as a generation)
```

<a id="sym-1429851"></a>

## UProceduralFoliageTile::AddRandomSeeds

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 107 · prototype

```
void UProceduralFoliageTile::AddRandomSeeds(TArray<FProceduralFoliageInstance * > & OutInstances)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429418)

Комментарий исходника

```
Randomly seed the next step of the simulation
```

<a id="sym-1429852"></a>

## UProceduralFoliageTile::HandleOverlaps

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 110 · prototype

```
bool UProceduralFoliageTile::HandleOverlaps(FProceduralFoliageInstance * Instance)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429411)

Комментарий исходника

```
Determines whether the instance will survive all the overlaps, and then kills the appropriate instances. Returns true if the instance survives
```

<a id="sym-1429853"></a>

## UProceduralFoliageTile::NewSeed

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 113 · prototype

```
FProceduralFoliageInstance * UProceduralFoliageTile::NewSeed(const FVector & Location,float Scale,const UFoliageType * Type,float InAge,bool bBlocker=false)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429412)

Комментарий исходника

```
Attempts to create a new instance and resolves any overlaps. Returns the new instance if successful for calling code to add to Instances
```

<a id="sym-1429854"></a>

## UProceduralFoliageTile::SpreadSeeds

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 115 · prototype

```
void UProceduralFoliageTile::SpreadSeeds(TArray<FProceduralFoliageInstance * > & NewSeeds)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429417)

<a id="sym-1429855"></a>

## UProceduralFoliageTile::AgeSeeds

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 116 · prototype

```
void UProceduralFoliageTile::AgeSeeds()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429416)

<a id="sym-1429856"></a>

## UProceduralFoliageTile::MarkPendingRemoval

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 118 · prototype

```
void UProceduralFoliageTile::MarkPendingRemoval(FProceduralFoliageInstance * ToRemove)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429419)

<a id="sym-1429857"></a>

## UProceduralFoliageTile::FlushPendingRemovals

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 119 · prototype

```
void UProceduralFoliageTile::FlushPendingRemovals()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429423)

<a id="sym-1429858"></a>

## UProceduralFoliageTile::UserCancelled

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 121 · prototype

```
bool UProceduralFoliageTile::UserCancelled() const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429425)

<a id="sym-1429859"></a>

## UProceduralFoliageTile::GetRandomGaussian

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 144 · prototype

```
float UProceduralFoliageTile::GetRandomGaussian()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429414)

<a id="sym-1429860"></a>

## UProceduralFoliageTile::GetSeedOffset

Source/Runtime/Foliage/Public/ProceduralFoliageTile.h, строка 145 · prototype

```
FVector UProceduralFoliageTile::GetSeedOffset(const UFoliageType * Type,float MinDistance)
```

[Разбор связанной реализации](symbols-1430.md#sym-1429415)

<a id="sym-1429861"></a>

## AProceduralFoliageVolume::PostRegisterAllComponents

Source/Runtime/Foliage/Public/ProceduralFoliageVolume.h, строка 24 · prototype

```
void AProceduralFoliageVolume::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429438)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1429862"></a>

## AProceduralFoliageVolume::BeginDestroy

Source/Runtime/Foliage/Public/ProceduralFoliageVolume.h, строка 28 · prototype

```
void AProceduralFoliageVolume::BeginDestroy()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429439)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1429863"></a>

## AProceduralFoliageVolume::PostEditImport

Source/Runtime/Foliage/Public/ProceduralFoliageVolume.h, строка 29 · prototype

```
void AProceduralFoliageVolume::PostEditImport()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429441)

<a id="sym-1429864"></a>

## AProceduralFoliageVolume::GetReferencedContentObjects

Source/Runtime/Foliage/Public/ProceduralFoliageVolume.h, строка 32 · prototype

```
bool AProceduralFoliageVolume::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1430.md#sym-1429442)

<a id="sym-1429865"></a>

## AProceduralFoliageVolume::GetLoaderAdapter

Source/Runtime/Foliage/Public/ProceduralFoliageVolume.h, строка 35 · prototype

```
ILoaderAdapter * AProceduralFoliageVolume::GetLoaderAdapter()
```

[Разбор связанной реализации](symbols-1430.md#sym-1429440)

Комментарий исходника

```
~ Begin IWorldPartitionActorLoaderInterface interface
```

<a id="sym-1429866"></a>

## FFriendsAndChatModule::StartupModule

Source/Runtime/FriendsAndChat/Private/FriendsAndChatModule.cpp, строка 19 · function

```
void FFriendsAndChatModule::StartupModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1429867"></a>

## FFriendsAndChatModule::ShutdownModule

Source/Runtime/FriendsAndChat/Private/FriendsAndChatModule.cpp, строка 23 · function

```
void FFriendsAndChatModule::ShutdownModule()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1429868"></a>

## FFriendsAndChatModule::ShutdownStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatModule.cpp, строка 27 · function

```
void FFriendsAndChatModule::ShutdownStyle()
```

Передаёт управление FFriendsAndChatModuleStyle::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FFriendsAndChatModuleStyle::Shutdown()
```

<a id="sym-1429869"></a>

## IMPLEMENT_MODULE

Source/Runtime/FriendsAndChat/Private/FriendsAndChatModule.cpp, строка 34 · prototype

```
IMPLEMENT_MODULE(FFriendsAndChatModule,FriendsAndChat)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1429870"></a>

## FFriendsAndChatStyle::SetSmallFriendsFontStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 9 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetSmallFriendsFontStyle(const FFriendsFontStyle & FontStyle)
```

Границы Ctags · строки 9–13

```
11 Записывает в FriendsSmallFontStyle значение FontStyle
12 Возвращает *this
```

<a id="sym-1429871"></a>

## FFriendsAndChatStyle::SetNormalFriendsFontStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 15 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetNormalFriendsFontStyle(const FFriendsFontStyle & FontStyle)
```

Границы Ctags · строки 15–19

```
17 Записывает в FriendsNormalFontStyle значение FontStyle
18 Возвращает *this
```

<a id="sym-1429872"></a>

## FFriendsAndChatStyle::SetLargeFriendsFontStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 21 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetLargeFriendsFontStyle(const FFriendsFontStyle & FontStyle)
```

Границы Ctags · строки 21–25

```
23 Записывает в FriendsLargeFontStyle значение FontStyle
24 Возвращает *this
```

<a id="sym-1429873"></a>

## FFriendsAndChatStyle::SetChatFontStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 27 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetChatFontStyle(const FFriendsFontStyle & FontStyle)
```

Границы Ctags · строки 27–31

```
29 Записывает в ChatFontStyle значение FontStyle
30 Возвращает *this
```

<a id="sym-1429874"></a>

## FFriendsAndChatStyle::SetFriendsListStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 33 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetFriendsListStyle(const FFriendsListStyle & InFriendsListStyle)
```

Границы Ctags · строки 33–37

```
35 Записывает в FriendsListStyle значение InFriendsListStyle
36 Возвращает *this
```

<a id="sym-1429875"></a>

## FFriendsAndChatStyle::SetCheckBoxStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 39 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetCheckBoxStyle(const FCheckBoxStyle & InCheckBoxStyle)
```

Границы Ctags · строки 39–43

```
41 Записывает в CheckBoxStyle значение InCheckBoxStyle
42 Возвращает *this
```

<a id="sym-1429876"></a>

## FFriendsAndChatStyle::SetRadioBoxStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 45 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetRadioBoxStyle(const FCheckBoxStyle & InRadioBoxStyle)
```

Границы Ctags · строки 45–49

```
47 Записывает в RadioBoxStyle значение InRadioBoxStyle
48 Возвращает *this
```

<a id="sym-1429877"></a>

## FFriendsAndChatStyle::SetFriendsChatStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 51 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetFriendsChatStyle(const FFriendsChatStyle & InFriendsChatStyle)
```

Границы Ctags · строки 51–55

```
53 Записывает в FriendsChatStyle значение InFriendsChatStyle
54 Возвращает *this
```

<a id="sym-1429878"></a>

## FFriendsAndChatStyle::SetFriendsChatChromeStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 57 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetFriendsChatChromeStyle(const FFriendsChatChromeStyle & InFriendsChatChromeStyle)
```

Границы Ctags · строки 57–61

```
59 Записывает в FriendsChatChromeStyle значение InFriendsChatChromeStyle
60 Возвращает *this
```

<a id="sym-1429879"></a>

## FFriendsAndChatStyle::SetFriendsMarkupStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 63 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetFriendsMarkupStyle(const FFriendsMarkupStyle & InFriendsMarkupStyle)
```

Границы Ctags · строки 63–67

```
65 Записывает в FriendsMarkupStyle значение InFriendsMarkupStyle
66 Возвращает *this
```

<a id="sym-1429880"></a>

## FFriendsAndChatStyle::SetScrollbarStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 69 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetScrollbarStyle(const FScrollBarStyle & InScrollBarStyle)
```

Границы Ctags · строки 69–73

```
71 Записывает в ScrollBarStyle значение InScrollBarStyle
72 Возвращает *this
```

<a id="sym-1429881"></a>

## FFriendsAndChatStyle::SetActionButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 75 · function

```
FFriendsAndChatStyle & FFriendsAndChatStyle::SetActionButtonStyle(const FButtonStyle & ButtonStyle)
```

Границы Ctags · строки 75–79

```
77 Записывает в ActionButtonStyle значение ButtonStyle
78 Возвращает *this
```

<a id="sym-1429882"></a>

## FFriendsAndChatStyle::GetDefault

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 81 · function

```
const FFriendsAndChatStyle & FFriendsAndChatStyle::GetDefault()
```

Границы Ctags · строки 81–85

```
83 Объявляет — static FFriendsAndChatStyle Default;
84 Возвращает Default
```

<a id="sym-1429883"></a>

## FFriendsAndChatModuleStyle::Initialize

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 92 · function

```
void FFriendsAndChatModuleStyle::Initialize(FFriendsAndChatStyle FriendStyle)
```

AST · строки 92–99

```
94 Если ( !FriendsAndChatModuleStyleInstance.IsValid() )
96   Записывает в FriendsAndChatModuleStyleInstance значение Create(FriendStyle)
97   Вызывает FSlateStyleRegistry::RegisterSlateStyle( *FriendsAndChatModuleStyleInstance )
```

<a id="sym-1429884"></a>

## FFriendsAndChatModuleStyle::Shutdown

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 101 · function

```
void FFriendsAndChatModuleStyle::Shutdown()
```

AST · строки 101–109

```
103 Если ( FriendsAndChatModuleStyleInstance.IsValid() )
105   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *FriendsAndChatModuleStyleInstance )
106   Вызывает ensure( FriendsAndChatModuleStyleInstance.IsUnique() )
107   Вызывает FriendsAndChatModuleStyleInstance.Reset()
```

<a id="sym-1429885"></a>

## FFriendsAndChatModuleStyle::GetStyleSetName

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 111 · function

```
FName FFriendsAndChatModuleStyle::GetStyleSetName()
```

AST · строки 111–115

```
113 Объявляет — static FName StyleSetName("FriendsAndChat");
114 Возвращает StyleSetName
```

<a id="sym-1429886"></a>

## FFriendsAndChatModuleStyle::Create

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 117 · function

```
TSharedRef<FSlateStyleSet> FFriendsAndChatModuleStyle::Create(FFriendsAndChatStyle FriendStyle)
```

AST · строки 117–401

```
119 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("FriendsAndChatStyle"));
121 Объявляет — const FButtonStyle UserNameButton = FButtonStyle() .SetNormal(FSlateNoResource()) .SetPressed(FSlateNoResource()) .SetHovered(FSlateNoResource());
126 Объявляет — FTextBlockStyle DefaultText;
127 Объявляет — FTextBlockStyle FontStyle;
128 Объявляет — FHyperlinkStyle HyperlinkStyle;
133 Записывает в DefaultText значение FTextBlockStyle(FriendStyle.FriendsChatStyle.TextStyle) .SetFont(FriendStyle.ChatFontStyle.FriendsFontSmallBold)
136 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(DefaultText) .SetPadding(FMargin(0.0f))
141 Вызывает Style->Set("UserNameTextStyle.DefaultHyperlinkSmall", HyperlinkStyle)
142 Вызывает Style->Set("UserNameTextStyle.DefaultSmall", DefaultText)
145 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.GlobalHyperlinkChatColor)
148 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
153 Вызывает Style->Set("UserNameTextStyle.GlobalHyperlinkSmall", HyperlinkStyle)
154 Вызывает Style->Set("UserNameTextStyle.GlobalTextStyleSmall", FontStyle)
157 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.FounderHyperlinkChatColor)
160 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
165 Вызывает Style->Set("UserNameTextStyle.FounderHyperlinkSmall", HyperlinkStyle)
166 Вызывает Style->Set("UserNameTextStyle.FounderTextStyleSmall", FontStyle)
169 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.GameHyperlinkChatColor)
172 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
177 Вызывает Style->Set("UserNameTextStyle.GameHyperlinkSmall", HyperlinkStyle)
178 Вызывает Style->Set("UserNameTextStyle.GameTextStyleSmall", FontStyle)
181 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.TeamHyperlinkChatColor)
184 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
189 Вызывает Style->Set("UserNameTextStyle.TeamHyperlinkSmall", HyperlinkStyle)
190 Вызывает Style->Set("UserNameTextStyle.TeamTextStyleSmall", FontStyle)
193 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.PartyHyperlinkChatColor)
196 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
201 Вызывает Style->Set("UserNameTextStyle.PartyHyperlinkSmall", HyperlinkStyle)
202 Вызывает Style->Set("UserNameTextStyle.PartyTextStyleSmall", FontStyle)
205 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.WhisperHyperlinkChatColor)
208 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
213 Вызывает Style->Set("UserNameTextStyle.WhisperlinkSmall", HyperlinkStyle)
214 Вызывает Style->Set("UserNameTextStyle.WhisperTextStyleSmall", FontStyle)
217 Вызывает Style->Set("MessageBreak", FTextBlockStyle(DefaultText) .SetFont(FSlateFontInfo( FriendStyle.FriendsNormalFontStyle.FriendsFontSmall.FontObject, 6, FriendStyle.FriendsNormalFontStyle.FriendsFontSmall.TypefaceFontName )))
229 Записывает в DefaultText значение FTextBlockStyle(FriendStyle.FriendsChatStyle.TextStyle) .SetFont(FriendStyle.ChatFontStyle.FriendsFontNormalBold)
232 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(DefaultText) .SetPadding(FMargin(0.0f))
237 Вызывает Style->Set("UserNameTextStyle.DefaultHyperlink", HyperlinkStyle)
238 Вызывает Style->Set("UserNameTextStyle.Default", DefaultText)
241 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.GlobalHyperlinkChatColor)
244 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
249 Вызывает Style->Set("UserNameTextStyle.GlobalHyperlink", HyperlinkStyle)
250 Вызывает Style->Set("UserNameTextStyle.GlobalTextStyle", FontStyle)
253 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.FounderHyperlinkChatColor)
256 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
261 Вызывает Style->Set("UserNameTextStyle.FounderHyperlink", HyperlinkStyle)
262 Вызывает Style->Set("UserNameTextStyle.FounderTextStyle", FontStyle)
265 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.GameHyperlinkChatColor)
268 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
273 Вызывает Style->Set("UserNameTextStyle.GameHyperlink", HyperlinkStyle)
274 Вызывает Style->Set("UserNameTextStyle.GameTextStyle", FontStyle)
277 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.TeamHyperlinkChatColor)
280 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
285 Вызывает Style->Set("UserNameTextStyle.TeamHyperlink", HyperlinkStyle)
286 Вызывает Style->Set("UserNameTextStyle.TeamTextStyle", FontStyle)
289 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.PartyHyperlinkChatColor)
292 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
297 Вызывает Style->Set("UserNameTextStyle.PartyHyperlink", HyperlinkStyle)
298 Вызывает Style->Set("UserNameTextStyle.PartyTextStyle", FontStyle)
301 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.WhisperHyperlinkChatColor)
304 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
309 Вызывает Style->Set("UserNameTextStyle.Whisperlink", HyperlinkStyle)
310 Вызывает Style->Set("UserNameTextStyle.WhisperTextStyle", FontStyle)
316 Записывает в DefaultText значение FTextBlockStyle(FriendStyle.FriendsChatStyle.TextStyle) .SetFont(FriendStyle.ChatFontStyle.FriendsFontLargeBold)
319 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(DefaultText) .SetPadding(FMargin(0.0f))
324 Вызывает Style->Set("UserNameTextStyle.DefaultHyperlinkLarge", HyperlinkStyle)
325 Вызывает Style->Set("UserNameTextStyle.DefaultLarge", DefaultText)
328 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.GlobalHyperlinkChatColor)
331 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
336 Вызывает Style->Set("UserNameTextStyle.GlobalHyperlinkLarge", HyperlinkStyle)
337 Вызывает Style->Set("UserNameTextStyle.GlobalTextStyleLarge", FontStyle)
340 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.FounderHyperlinkChatColor)
343 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
348 Вызывает Style->Set("UserNameTextStyle.FounderHyperlinkLarge", HyperlinkStyle)
349 Вызывает Style->Set("UserNameTextStyle.FounderTextStyleLarge", FontStyle)
352 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.GameHyperlinkChatColor)
355 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
360 Вызывает Style->Set("UserNameTextStyle.GameHyperlinkLarge", HyperlinkStyle)
361 Вызывает Style->Set("UserNameTextStyle.GameTextStyleLarge", FontStyle)
364 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.TeamHyperlinkChatColor)
367 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
372 Вызывает Style->Set("UserNameTextStyle.TeamHyperlinkLarge", HyperlinkStyle)
373 Вызывает Style->Set("UserNameTextStyle.TeamTextStyleLarge", FontStyle)
376 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.PartyHyperlinkChatColor)
379 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
384 Вызывает Style->Set("UserNameTextStyle.PartyHyperlinkLarge", HyperlinkStyle)
385 Вызывает Style->Set("UserNameTextStyle.PartyTextStyleLarge", FontStyle)
388 Записывает в FontStyle значение FTextBlockStyle(DefaultText) .SetColorAndOpacity(FriendStyle.FriendsChatStyle.WhisperHyperlinkChatColor)
391 Записывает в HyperlinkStyle значение FHyperlinkStyle() .SetUnderlineStyle(UserNameButton) .SetTextStyle(FontStyle) .SetPadding(FMargin(0.0f))
396 Вызывает Style->Set("UserNameTextStyle.WhisperlinkLarge", HyperlinkStyle)
397 Вызывает Style->Set("UserNameTextStyle.WhisperTextStyleLarge", FontStyle)
400 Возвращает Style
```

<a id="sym-1429887"></a>

## FFriendsAndChatModuleStyle::ReloadTextures

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 403 · function

```
void FFriendsAndChatModuleStyle::ReloadTextures()
```

AST · строки 403–406

```
405 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-1429888"></a>

## FFriendsAndChatModuleStyle::Get

Source/Runtime/FriendsAndChat/Private/FriendsAndChatStyle.cpp, строка 408 · function

```
const ISlateStyle & FFriendsAndChatModuleStyle::Get()
```

Границы Ctags · строки 408–411

```
410 Возвращает *FriendsAndChatModuleStyleInstance
```

<a id="sym-1429889"></a>

## FFriendsChatChromeStyle::GetDefault

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 7 · function

```
const FFriendsChatChromeStyle & FFriendsChatChromeStyle::GetDefault()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FFriendsChatChromeStyle Default;
10 Возвращает Default
```

<a id="sym-1429890"></a>

## FFriendsChatChromeStyle::SetChatBackgroundBrush

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 14 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChatBackgroundBrush(const FSlateBrush & Value)
```

Границы Ctags · строки 14–18

```
16 Записывает в ChatBackgroundBrush значение Value
17 Возвращает *this
```

<a id="sym-1429891"></a>

## FFriendsChatChromeStyle::SetChatEntryBackgroundBrush

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 20 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChatEntryBackgroundBrush(const FSlateBrush & Value)
```

Границы Ctags · строки 20–24

```
22 Записывает в ChatEntryBackgroundBrush значение Value
23 Возвращает *this
```

<a id="sym-1429892"></a>

## FFriendsChatChromeStyle::SetChannelBackgroundBrush

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 26 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChannelBackgroundBrush(const FSlateBrush & Value)
```

Границы Ctags · строки 26–30

```
28 Записывает в ChannelBackgroundBrush значение Value
29 Возвращает *this
```

<a id="sym-1429893"></a>

## FFriendsChatChromeStyle::SetChatEntryBackgroundColor

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 32 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChatEntryBackgroundColor(const FLinearColor & Value)
```

Границы Ctags · строки 32–36

```
34 Записывает в ChatEntryBackgroundColor значение Value
35 Возвращает *this
```

<a id="sym-1429894"></a>

## FFriendsChatChromeStyle::SetTabBackgroundBrush

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 38 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetTabBackgroundBrush(const FSlateBrush & Value)
```

Границы Ctags · строки 38–42

```
40 Записывает в TabBackgroundBrush значение Value
41 Возвращает *this
```

<a id="sym-1429895"></a>

## FFriendsChatChromeStyle::SetNoneActiveTabColor

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 44 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetNoneActiveTabColor(const FLinearColor & Value)
```

Границы Ctags · строки 44–48

```
46 Записывает в NoneActiveTabColor значение Value
47 Возвращает *this
```

<a id="sym-1429896"></a>

## FFriendsChatChromeStyle::SetTabFontColor

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 50 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetTabFontColor(const FLinearColor & Value)
```

Границы Ctags · строки 50–54

```
52 Записывает в TabFontColor значение Value
53 Возвращает *this
```

<a id="sym-1429897"></a>

## FFriendsChatChromeStyle::SetTabFontColorInverted

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 56 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetTabFontColorInverted(const FLinearColor & Value)
```

Границы Ctags · строки 56–60

```
58 Записывает в TabFontColorInverted значение Value
59 Возвращает *this
```

<a id="sym-1429898"></a>

## FFriendsChatChromeStyle::SetTabWidth

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 63 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetTabWidth(float Value)
```

Границы Ctags · строки 63–67

```
65 Записывает в TabWidth значение Value
66 Возвращает *this
```

<a id="sym-1429899"></a>

## FFriendsChatChromeStyle::SetTabPadding

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 69 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetTabPadding(const FMargin & Value)
```

Границы Ctags · строки 69–73

```
71 Записывает в TabPadding значение Value
72 Возвращает *this
```

<a id="sym-1429900"></a>

## FFriendsChatChromeStyle::SetChatWindowPadding

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 75 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChatWindowPadding(const FMargin & Value)
```

Границы Ctags · строки 75–79

```
77 Записывает в ChatWindowPadding значение Value
78 Возвращает *this
```

<a id="sym-1429901"></a>

## FFriendsChatChromeStyle::SetChatWindowToEntryMargin

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 82 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChatWindowToEntryMargin(const FMargin & Value)
```

Границы Ctags · строки 82–86

```
84 Записывает в ChatWindowToEntryMargin значение Value
85 Возвращает *this
```

<a id="sym-1429902"></a>

## FFriendsChatChromeStyle::SetChatChannelPadding

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 88 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChatChannelPadding(const FMargin & Value)
```

Границы Ctags · строки 88–92

```
90 Записывает в ChatChannelPadding значение Value
91 Возвращает *this
```

<a id="sym-1429903"></a>

## FFriendsChatChromeStyle::SetChatEntryPadding

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 95 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChatEntryPadding(const FMargin & Value)
```

Границы Ctags · строки 95–99

```
97 Записывает в ChatEntryPadding значение Value
98 Возвращает *this
```

<a id="sym-1429904"></a>

## FFriendsChatChromeStyle::SetChatBackgroundColor

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 101 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChatBackgroundColor(const FLinearColor & Value)
```

Границы Ctags · строки 101–105

```
103 Записывает в ChatBackgroundColor значение Value
104 Возвращает *this
```

<a id="sym-1429905"></a>

## FFriendsChatChromeStyle::SetChatMenuBackgroundBrush

Source/Runtime/FriendsAndChat/Private/FriendsChatChromeStyle.cpp, строка 107 · function

```
FFriendsChatChromeStyle & FFriendsChatChromeStyle::SetChatMenuBackgroundBrush(const FSlateBrush & Value)
```

Границы Ctags · строки 107–111

```
109 Записывает в ChatMenuBackgroundBrush значение Value
110 Возвращает *this
```

<a id="sym-1429906"></a>

## FFriendsChatStyle::GetDefault

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 7 · function

```
const FFriendsChatStyle & FFriendsChatStyle::GetDefault()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FFriendsChatStyle Default;
10 Возвращает Default
```

<a id="sym-1429907"></a>

## FFriendsChatStyle::SetTextStyle

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 13 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetTextStyle(const FTextBlockStyle & InTextStle)
```

Границы Ctags · строки 13–17

```
15 Записывает в TextStyle значение InTextStle
16 Возвращает *this
```

<a id="sym-1429908"></a>

## FFriendsChatStyle::SetTimeStampTextStyle

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 19 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetTimeStampTextStyle(const FTextBlockStyle & InTextStle)
```

Границы Ctags · строки 19–23

```
21 Записывает в TimeStampTextStyle значение InTextStle
22 Возвращает *this
```

<a id="sym-1429909"></a>

## FFriendsChatStyle::SetTimestampOpacity

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 25 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetTimestampOpacity(float Value)
```

Границы Ctags · строки 25–29

```
27 Записывает в TimeStampOpacity значение Value
28 Возвращает *this
```

<a id="sym-1429910"></a>

## FFriendsChatStyle::SetDefaultChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 31 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetDefaultChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 31–35

```
33 Записывает в DefaultChatColor значение InFontColor
34 Возвращает *this
```

<a id="sym-1429911"></a>

## FFriendsChatStyle::SetGlobalChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 37 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetGlobalChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 37–41

```
39 Записывает в GlobalChatColor значение InFontColor
40 Возвращает *this
```

<a id="sym-1429912"></a>

## FFriendsChatStyle::SetFounderChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 43 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetFounderChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 43–47

```
45 Записывает в FounderChatColor значение InFontColor
46 Возвращает *this
```

<a id="sym-1429913"></a>

## FFriendsChatStyle::SetWhisplerChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 49 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetWhisplerChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 49–53

```
51 Записывает в WhisperChatColor значение InFontColor
52 Возвращает *this
```

<a id="sym-1429914"></a>

## FFriendsChatStyle::SetGameChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 55 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetGameChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 55–59

```
57 Записывает в GameChatColor значение InFontColor
58 Возвращает *this
```

<a id="sym-1429915"></a>

## FFriendsChatStyle::SetTeamChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 61 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetTeamChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 61–65

```
63 Записывает в TeamChatColor значение InFontColor
64 Возвращает *this
```

<a id="sym-1429916"></a>

## FFriendsChatStyle::SetPartyChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 67 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetPartyChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 67–71

```
69 Записывает в PartyChatColor значение InFontColor
70 Возвращает *this
```

<a id="sym-1429917"></a>

## FFriendsChatStyle::SetAdminChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 73 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetAdminChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 73–77

```
75 Записывает в AdminChatColor значение InFontColor
76 Возвращает *this
```

<a id="sym-1429918"></a>

## FFriendsChatStyle::SetGameAdminChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 79 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetGameAdminChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 79–83

```
81 Записывает в GameAdminChatColor значение InFontColor
82 Возвращает *this
```

<a id="sym-1429919"></a>

## FFriendsChatStyle::SetAddedItemChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 85 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetAddedItemChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 85–89

```
87 Записывает в AddedItemChatColor значение InFontColor
88 Возвращает *this
```

<a id="sym-1429920"></a>

## FFriendsChatStyle::SetCompletedItemChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 91 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetCompletedItemChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 91–95

```
93 Записывает в CompletedItemChatColor значение InFontColor
94 Возвращает *this
```

<a id="sym-1429921"></a>

## FFriendsChatStyle::SetDiscardedItemChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 97 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetDiscardedItemChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 97–101

```
99 Записывает в DiscardedItemChatColor значение InFontColor
100 Возвращает *this
```

<a id="sym-1429922"></a>

## FFriendsChatStyle::SetWhisplerHyperlinkChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 103 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetWhisplerHyperlinkChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 103–107

```
105 Записывает в WhisperHyperlinkChatColor значение InFontColor
106 Возвращает *this
```

<a id="sym-1429923"></a>

## FFriendsChatStyle::SetGlobalHyperlinkChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 109 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetGlobalHyperlinkChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 109–113

```
111 Записывает в GlobalHyperlinkChatColor значение InFontColor
112 Возвращает *this
```

<a id="sym-1429924"></a>

## FFriendsChatStyle::SetFounderHyperlinkChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 115 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetFounderHyperlinkChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 115–119

```
117 Записывает в FounderHyperlinkChatColor значение InFontColor
118 Возвращает *this
```

<a id="sym-1429925"></a>

## FFriendsChatStyle::SetGameHyperlinkChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 121 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetGameHyperlinkChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 121–125

```
123 Записывает в GameHyperlinkChatColor значение InFontColor
124 Возвращает *this
```

<a id="sym-1429926"></a>

## FFriendsChatStyle::SetTeamHyperlinkChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 127 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetTeamHyperlinkChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 127–131

```
129 Записывает в TeamHyperlinkChatColor значение InFontColor
130 Возвращает *this
```

<a id="sym-1429927"></a>

## FFriendsChatStyle::SetPartyHyperlinkChatColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 133 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetPartyHyperlinkChatColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 133–137

```
135 Записывает в PartyHyperlinkChatColor значение InFontColor
136 Возвращает *this
```

<a id="sym-1429928"></a>

## FFriendsChatStyle::SetEnemyColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 139 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetEnemyColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 139–143

```
141 Записывает в EnemyColor значение InFontColor
142 Возвращает *this
```

<a id="sym-1429929"></a>

## FFriendsChatStyle::SetFriendlyColor

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 145 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetFriendlyColor(const FLinearColor & InFontColor)
```

Границы Ctags · строки 145–149

```
147 Записывает в FriendlyColor значение InFontColor
148 Возвращает *this
```

<a id="sym-1429930"></a>

## FFriendsChatStyle::SetChatEntryTextStyle

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 151 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetChatEntryTextStyle(const FEditableTextBoxStyle & InEditableTextStyle)
```

Границы Ctags · строки 151–155

```
153 Записывает в ChatEntryTextStyle значение InEditableTextStyle
154 Возвращает *this
```

<a id="sym-1429931"></a>

## FFriendsChatStyle::SetChatDisplayTextStyle

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 157 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetChatDisplayTextStyle(const FEditableTextBoxStyle & InEditableTextStyle)
```

Границы Ctags · строки 157–161

```
159 Записывает в ChatDisplayTextStyle значение InEditableTextStyle
160 Возвращает *this
```

<a id="sym-1429932"></a>

## FFriendsChatStyle::SetScrollBorderStyle

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 163 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetScrollBorderStyle(const FScrollBoxStyle & InScrollBorderStyle)
```

Границы Ctags · строки 163–167

```
165 Записывает в ScrollBorderStyle значение InScrollBorderStyle
166 Возвращает *this
```

<a id="sym-1429933"></a>

## FFriendsChatStyle::SetMessageNotificationBrush

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 169 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetMessageNotificationBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 169–173

```
171 Записывает в MessageNotificationBrush значение Brush
172 Возвращает *this
```

<a id="sym-1429934"></a>

## FFriendsChatStyle::SetChatChannelPadding

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 175 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetChatChannelPadding(const FMargin & Value)
```

Границы Ctags · строки 175–179

```
177 Записывает в ChatEntryPadding значение Value
178 Возвращает *this
```

<a id="sym-1429935"></a>

## FFriendsChatStyle::SetChatEntryHeight

Source/Runtime/FriendsAndChat/Private/FriendsChatStyle.cpp, строка 181 · function

```
FFriendsChatStyle & FFriendsChatStyle::SetChatEntryHeight(float Value)
```

Границы Ctags · строки 181–185

```
183 Записывает в ChatEntryHeight значение Value
184 Возвращает *this
```

<a id="sym-1429936"></a>

## FFriendsComboStyle::GetDefault

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 7 · function

```
const FFriendsComboStyle & FFriendsComboStyle::GetDefault()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FFriendsComboStyle Default;
10 Возвращает Default
```

<a id="sym-1429937"></a>

## FFriendsComboStyle::SetComboItemButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 13 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetComboItemButtonStyle(const FButtonStyle & ButtonStyle)
```

Границы Ctags · строки 13–17

```
15 Записывает в ComboItemButtonStyle значение ButtonStyle
16 Возвращает *this
```

<a id="sym-1429938"></a>

## FFriendsComboStyle::SetComboItemTextColorNormal

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 19 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetComboItemTextColorNormal(const FLinearColor & InColor)
```

Границы Ctags · строки 19–23

```
21 Записывает в ComboItemTextColorNormal значение InColor
22 Возвращает *this
```

<a id="sym-1429939"></a>

## FFriendsComboStyle::SetComboItemTextColorInverted

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 25 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetComboItemTextColorInverted(const FLinearColor & InColor)
```

Границы Ctags · строки 25–29

```
27 Записывает в ComboItemTextColorInverted значение InColor
28 Возвращает *this
```

<a id="sym-1429940"></a>

## FFriendsComboStyle::SetComboItemTextStyle

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 31 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetComboItemTextStyle(const FTextBlockStyle & InTextStyle)
```

Границы Ctags · строки 31–35

```
33 Записывает в ComboItemTextStyle значение InTextStyle
34 Возвращает *this
```

<a id="sym-1429941"></a>

## FFriendsComboStyle::SetFriendsComboTextStyle

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 37 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetFriendsComboTextStyle(const FTextBlockStyle & InTextStyle)
```

Границы Ctags · строки 37–41

```
39 Записывает в FriendsComboTextStyle значение InTextStyle
40 Возвращает *this
```

<a id="sym-1429942"></a>

## FFriendsComboStyle::SetStatusButtonSize

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 43 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetStatusButtonSize(const FVector2D & InStatusButtonSize)
```

Границы Ctags · строки 43–47

```
45 Записывает в StatusButtonSize значение InStatusButtonSize
46 Возвращает *this
```

<a id="sym-1429943"></a>

## FFriendsComboStyle::SetActionComboButtonSize

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 49 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetActionComboButtonSize(const FVector2D & InActionComboButtonSize)
```

Границы Ctags · строки 49–53

```
51 Записывает в ActionComboButtonSize значение InActionComboButtonSize
52 Возвращает *this
```

<a id="sym-1429944"></a>

## FFriendsComboStyle::SetActionComboButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 55 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetActionComboButtonStyle(const FComboButtonStyle & InActionComboButtonStyle)
```

Границы Ctags · строки 55–59

```
57 Записывает в ActionComboButtonStyle значение InActionComboButtonStyle
58 Возвращает *this
```

<a id="sym-1429945"></a>

## FFriendsComboStyle::SetActionComboButtonTextStyle

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 61 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetActionComboButtonTextStyle(const FTextBlockStyle & InActionComboButtonTextStyle)
```

Границы Ctags · строки 61–65

```
63 Записывает в ActionComboButtonTextStyle значение InActionComboButtonTextStyle
64 Возвращает *this
```

<a id="sym-1429946"></a>

## FFriendsComboStyle::SetComboMenuPadding

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 67 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetComboMenuPadding(const FMargin & InPadding)
```

Границы Ctags · строки 67–71

```
69 Записывает в ComboMenuPadding значение InPadding
70 Возвращает *this
```

<a id="sym-1429947"></a>

## FFriendsComboStyle::SetComboItemPadding

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 73 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetComboItemPadding(const FMargin & InPadding)
```

Границы Ctags · строки 73–77

```
75 Записывает в ComboItemPadding значение InPadding
76 Возвращает *this
```

<a id="sym-1429948"></a>

## FFriendsComboStyle::SetComboItemContentPadding

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 79 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetComboItemContentPadding(const FMargin & InPadding)
```

Границы Ctags · строки 79–83

```
81 Записывает в ComboItemContentPadding значение InPadding
82 Возвращает *this
```

<a id="sym-1429949"></a>

## FFriendsComboStyle::SetFriendComboBackgroundLeftBrush

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 86 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetFriendComboBackgroundLeftBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 86–90

```
88 Записывает в FriendComboBackgroundLeftBrush значение BrushStyle
89 Возвращает *this
```

<a id="sym-1429950"></a>

## FFriendsComboStyle::SetFriendComboBackgroundRightBrush

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 93 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetFriendComboBackgroundRightBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 93–97

```
95 Записывает в FriendComboBackgroundRightBrush значение BrushStyle
96 Возвращает *this
```

<a id="sym-1429951"></a>

## FFriendsComboStyle::SetFriendComboBackgroundLeftFlippedBrush

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 100 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetFriendComboBackgroundLeftFlippedBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 100–104

```
102 Записывает в FriendComboBackgroundLeftFlippedBrush значение BrushStyle
103 Возвращает *this
```

<a id="sym-1429952"></a>

## FFriendsComboStyle::SetFriendComboBackgroundRightFlippedBrush

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 107 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetFriendComboBackgroundRightFlippedBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 107–111

```
109 Записывает в FriendComboBackgroundRightFlippedBrush значение BrushStyle
110 Возвращает *this
```

<a id="sym-1429953"></a>

## FFriendsComboStyle::SetFriendsListComboButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsComboStyle.cpp, строка 113 · function

```
FFriendsComboStyle & FFriendsComboStyle::SetFriendsListComboButtonStyle(const FComboButtonStyle & ButtonStyle)
```

Границы Ctags · строки 113–117

```
115 Записывает в FriendListComboButtonStyle значение ButtonStyle
116 Возвращает *this
```

<a id="sym-1429954"></a>

## FFriendsFontStyle::GetDefault

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 7 · function

```
const FFriendsFontStyle & FFriendsFontStyle::GetDefault()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FFriendsFontStyle Default;
10 Возвращает Default
```

<a id="sym-1429955"></a>

## FFriendsFontStyle::SetFontSmall

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 13 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetFontSmall(const FSlateFontInfo & FontStyle)
```

Границы Ctags · строки 13–17

```
15 Записывает в FriendsFontSmall значение FontStyle
16 Возвращает *this
```

<a id="sym-1429956"></a>

## FFriendsFontStyle::SetFontSmallBold

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 19 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetFontSmallBold(const FSlateFontInfo & FontStyle)
```

Границы Ctags · строки 19–23

```
21 Записывает в FriendsFontSmallBold значение FontStyle
22 Возвращает *this
```

<a id="sym-1429957"></a>

## FFriendsFontStyle::SetFontNormal

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 25 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetFontNormal(const FSlateFontInfo & FontStyle)
```

Границы Ctags · строки 25–29

```
27 Записывает в FriendsFontNormal значение FontStyle
28 Возвращает *this
```

<a id="sym-1429958"></a>

## FFriendsFontStyle::SetFontNormalBold

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 31 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetFontNormalBold(const FSlateFontInfo & FontStyle)
```

Границы Ctags · строки 31–35

```
33 Записывает в FriendsFontNormalBold значение FontStyle
34 Возвращает *this
```

<a id="sym-1429959"></a>

## FFriendsFontStyle::SetFontLarge

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 37 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetFontLarge(const FSlateFontInfo & FontStyle)
```

Границы Ctags · строки 37–41

```
39 Записывает в FriendsFontLarge значение FontStyle
40 Возвращает *this
```

<a id="sym-1429960"></a>

## FFriendsFontStyle::SetFontLargeBold

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 43 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetFontLargeBold(const FSlateFontInfo & FontStyle)
```

Границы Ctags · строки 43–47

```
45 Записывает в FriendsFontLargeBold значение FontStyle
46 Возвращает *this
```

<a id="sym-1429961"></a>

## FFriendsFontStyle::SetChatFont

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 49 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetChatFont(const FSlateFontInfo & FontStyle)
```

Границы Ctags · строки 49–53

```
51 Записывает в FriendsChatFont значение FontStyle
52 Возвращает *this
```

<a id="sym-1429962"></a>

## FFriendsFontStyle::SetDefaultFontColor

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 55 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetDefaultFontColor(const FLinearColor & FontColor)
```

Границы Ctags · строки 55–59

```
57 Записывает в DefaultFontColor значение FontColor
58 Возвращает *this
```

<a id="sym-1429963"></a>

## FFriendsFontStyle::SetInvertedFontColor

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 61 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetInvertedFontColor(const FLinearColor & FontColor)
```

Границы Ctags · строки 61–65

```
63 Записывает в InvertedFontColor значение FontColor
64 Возвращает *this
```

<a id="sym-1429964"></a>

## FFriendsFontStyle::SetDefaultDullFontColor

Source/Runtime/FriendsAndChat/Private/FriendsFontStyle.cpp, строка 67 · function

```
FFriendsFontStyle & FFriendsFontStyle::SetDefaultDullFontColor(const FLinearColor & FontColor)
```

Границы Ctags · строки 67–71

```
69 Записывает в DefaultDullFontColor значение FontColor
70 Возвращает *this
```

<a id="sym-1429965"></a>

## FFriendsListStyle::GetDefault

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 7 · function

```
const FFriendsListStyle & FFriendsListStyle::GetDefault()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FFriendsListStyle Default;
10 Возвращает Default
```

<a id="sym-1429966"></a>

## FFriendsListStyle::SetGlobalChatButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 13 · function

```
FFriendsListStyle & FFriendsListStyle::SetGlobalChatButtonStyle(const FButtonStyle & ButtonStyle)
```

Границы Ctags · строки 13–17

```
15 Записывает в GlobalChatButtonStyle значение ButtonStyle
16 Возвращает *this
```

<a id="sym-1429967"></a>

## FFriendsListStyle::SetGlobalChatIcon

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 19 · function

```
FFriendsListStyle & FFriendsListStyle::SetGlobalChatIcon(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 19–23

```
21 Записывает в GlobalChatIcon значение BrushStyle
22 Возвращает *this
```

<a id="sym-1429968"></a>

## FFriendsListStyle::SetFriendItemButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 25 · function

```
FFriendsListStyle & FFriendsListStyle::SetFriendItemButtonStyle(const FButtonStyle & ButtonStyle)
```

Границы Ctags · строки 25–29

```
27 Записывает в FriendItemButtonStyle значение ButtonStyle
28 Возвращает *this
```

<a id="sym-1429969"></a>

## FFriendsListStyle::SetConfirmButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 32 · function

```
FFriendsListStyle & FFriendsListStyle::SetConfirmButtonStyle(const FButtonStyle & ButtonStyle)
```

Границы Ctags · строки 32–36

```
34 Записывает в ConfirmButtonStyle значение ButtonStyle
35 Возвращает *this
```

<a id="sym-1429970"></a>

## FFriendsListStyle::SetCancelButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 39 · function

```
FFriendsListStyle & FFriendsListStyle::SetCancelButtonStyle(const FButtonStyle & ButtonStyle)
```

Границы Ctags · строки 39–43

```
41 Записывает в CancelButtonStyle значение ButtonStyle
42 Возвращает *this
```

<a id="sym-1429971"></a>

## FFriendsListStyle::SetButtonContentColor

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 46 · function

```
FFriendsListStyle & FFriendsListStyle::SetButtonContentColor(const FSlateColor & InColor)
```

Границы Ctags · строки 46–50

```
48 Записывает в ButtonContentColor значение InColor
49 Возвращает *this
```

<a id="sym-1429972"></a>

## FFriendsListStyle::SetButtonHoverContentColor

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 52 · function

```
FFriendsListStyle & FFriendsListStyle::SetButtonHoverContentColor(const FSlateColor & InColor)
```

Границы Ctags · строки 52–56

```
54 Записывает в ButtonHoverContentColor значение InColor
55 Возвращает *this
```

<a id="sym-1429973"></a>

## FFriendsListStyle::SetActionMenuArrowBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 58 · function

```
FFriendsListStyle & FFriendsListStyle::SetActionMenuArrowBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 58–62

```
60 Записывает в ActionMenuArrowBrush значение BrushStyle
61 Возвращает *this
```

<a id="sym-1429974"></a>

## FFriendsListStyle::SetToolTipArrowBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 64 · function

```
FFriendsListStyle & FFriendsListStyle::SetToolTipArrowBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 64–68

```
66 Записывает в ToolTipArrowBrush значение BrushStyle
67 Возвращает *this
```

<a id="sym-1429975"></a>

## FFriendsListStyle::SetBackButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 70 · function

```
FFriendsListStyle & FFriendsListStyle::SetBackButtonStyle(const FButtonStyle & ButtonStyle)
```

Границы Ctags · строки 70–74

```
72 Записывает в BackButtonStyle значение ButtonStyle
73 Возвращает *this
```

<a id="sym-1429976"></a>

## FFriendsListStyle::SetHeaderButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 76 · function

```
FFriendsListStyle & FFriendsListStyle::SetHeaderButtonStyle(const FButtonStyle & ButtonStyle)
```

Границы Ctags · строки 76–80

```
78 Записывает в HeaderButtonStyle значение ButtonStyle
79 Возвращает *this
```

<a id="sym-1429977"></a>

## FFriendsListStyle::SetFriendListActionButtonStyle

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 83 · function

```
FFriendsListStyle & FFriendsListStyle::SetFriendListActionButtonStyle(const FButtonStyle & ButtonStyle)
```

Границы Ctags · строки 83–87

```
85 Записывает в FriendListActionButtonStyle значение ButtonStyle
86 Возвращает *this
```

<a id="sym-1429978"></a>

## FFriendsListStyle::SetAddFriendButtonContentBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 90 · function

```
FFriendsListStyle & FFriendsListStyle::SetAddFriendButtonContentBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 90–94

```
92 Записывает в AddFriendButtonContentBrush значение BrushStyle
93 Возвращает *this
```

<a id="sym-1429979"></a>

## FFriendsListStyle::SetStatusIconBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 96 · function

```
FFriendsListStyle & FFriendsListStyle::SetStatusIconBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 96–100

```
98 Записывает в StatusIconBrush значение BrushStyle
99 Возвращает *this
```

<a id="sym-1429980"></a>

## FFriendsListStyle::SetPCIconBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 102 · function

```
FFriendsListStyle & FFriendsListStyle::SetPCIconBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 102–106

```
104 Записывает в PCIconBrush значение BrushStyle
105 Возвращает *this
```

<a id="sym-1429981"></a>

## FFriendsListStyle::SetConsoleIconBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 108 · function

```
FFriendsListStyle & FFriendsListStyle::SetConsoleIconBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 108–112

```
110 Записывает в ConsoleIconBrush значение BrushStyle
111 Возвращает *this
```

<a id="sym-1429982"></a>

## FFriendsListStyle::SetEpicIconBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 114 · function

```
FFriendsListStyle & FFriendsListStyle::SetEpicIconBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 114–118

```
116 Записывает в EpicIconBrush значение BrushStyle
117 Возвращает *this
```

<a id="sym-1429983"></a>

## FFriendsListStyle::SetFriendImageBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 122 · function

```
FFriendsListStyle & FFriendsListStyle::SetFriendImageBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 122–126

```
124 Записывает в FriendImageBrush значение BrushStyle
125 Возвращает *this
```

<a id="sym-1429984"></a>

## FFriendsListStyle::SetOfflineBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 129 · function

```
FFriendsListStyle & FFriendsListStyle::SetOfflineBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 129–133

```
131 Записывает в OfflineBrush значение BrushStyle
132 Возвращает *this
```

<a id="sym-1429985"></a>

## FFriendsListStyle::SetOnlineBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 136 · function

```
FFriendsListStyle & FFriendsListStyle::SetOnlineBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 136–140

```
138 Записывает в OnlineBrush значение BrushStyle
139 Возвращает *this
```

<a id="sym-1429986"></a>

## FFriendsListStyle::SetAwayBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 143 · function

```
FFriendsListStyle & FFriendsListStyle::SetAwayBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 143–147

```
145 Записывает в AwayBrush значение BrushStyle
146 Возвращает *this
```

<a id="sym-1429987"></a>

## FFriendsListStyle::SetSpectateBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 150 · function

```
FFriendsListStyle & FFriendsListStyle::SetSpectateBrush(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 150–154

```
152 Записывает в SpectateBrush значение BrushStyle
153 Возвращает *this
```

<a id="sym-1429988"></a>

## FFriendsListStyle::SetFriendContainerBackground

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 157 · function

```
FFriendsListStyle & FFriendsListStyle::SetFriendContainerBackground(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 157–161

```
159 Записывает в FriendsContainerBackground значение BrushStyle
160 Возвращает *this
```

<a id="sym-1429989"></a>

## FFriendsListStyle::SetFriendsListBackground

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 163 · function

```
FFriendsListStyle & FFriendsListStyle::SetFriendsListBackground(const FSlateBrush & BrushStyle)
```

Границы Ctags · строки 163–167

```
165 Записывает в FriendsListBackground значение BrushStyle
166 Возвращает *this
```

<a id="sym-1429990"></a>

## FFriendsListStyle::SetAddFriendEditableTextStyle

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 169 · function

```
FFriendsListStyle & FFriendsListStyle::SetAddFriendEditableTextStyle(const FEditableTextBoxStyle & TextStyle)
```

Границы Ctags · строки 169–173

```
171 Записывает в AddFriendEditableTextStyle значение TextStyle
172 Возвращает *this
```

<a id="sym-1429991"></a>

## FFriendsListStyle::SetUserPresenceImageSize

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 175 · function

```
FFriendsListStyle & FFriendsListStyle::SetUserPresenceImageSize(const FVector2D & Size)
```

Границы Ctags · строки 175–179

```
177 Записывает в UserPresenceImageSize значение Size
178 Возвращает *this
```

<a id="sym-1429992"></a>

## FFriendsListStyle::SetBackBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 181 · function

```
FFriendsListStyle & FFriendsListStyle::SetBackBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 181–185

```
183 Записывает в BackBrush значение Brush
184 Возвращает *this
```

<a id="sym-1429993"></a>

## FFriendsListStyle::SetSelectedOptionBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 187 · function

```
FFriendsListStyle & FFriendsListStyle::SetSelectedOptionBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 187–191

```
189 Записывает в SelectedOptionBrush значение Brush
190 Возвращает *this
```

<a id="sym-1429994"></a>

## FFriendsListStyle::SetSettingsBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 193 · function

```
FFriendsListStyle & FFriendsListStyle::SetSettingsBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 193–197

```
195 Записывает в SettingsBrush значение Brush
196 Возвращает *this
```

<a id="sym-1429995"></a>

## FFriendsListStyle::SetSeperatorBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 199 · function

```
FFriendsListStyle & FFriendsListStyle::SetSeperatorBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 199–203

```
201 Записывает в SeperatorBrush значение Brush
202 Возвращает *this
```

<a id="sym-1429996"></a>

## FFriendsListStyle::SetPresenceSeperatorBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 205 · function

```
FFriendsListStyle & FFriendsListStyle::SetPresenceSeperatorBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 205–209

```
207 Записывает в PresenceSeperatorBrush значение Brush
208 Возвращает *this
```

<a id="sym-1429997"></a>

## FFriendsListStyle::SetFontSizeBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 211 · function

```
FFriendsListStyle & FFriendsListStyle::SetFontSizeBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 211–215

```
213 Записывает в FontSizeBrush значение Brush
214 Возвращает *this
```

<a id="sym-1429998"></a>

## FFriendsListStyle::SetSearchBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 217 · function

```
FFriendsListStyle & FFriendsListStyle::SetSearchBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 217–221

```
219 Записывает в SearchBrush значение Brush
220 Возвращает *this
```

<a id="sym-1429999"></a>

## FFriendsListStyle::SetClanDetailsBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 223 · function

```
FFriendsListStyle & FFriendsListStyle::SetClanDetailsBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 223–227

```
225 Записывает в ClanDetailsBrush значение Brush
226 Возвращает *this
```

<a id="sym-1430000"></a>

## FFriendsListStyle::SetClanMembersBrush

Source/Runtime/FriendsAndChat/Private/FriendsListStyle.cpp, строка 229 · function

```
FFriendsListStyle & FFriendsListStyle::SetClanMembersBrush(const FSlateBrush & Brush)
```

Границы Ctags · строки 229–233

```
231 Записывает в ClanMembersBrush значение Brush
232 Возвращает *this
```

