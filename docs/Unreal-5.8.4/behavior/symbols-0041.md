# Записи 40001–41000

[По модулям](README.md) · [Предыдущий том](symbols-0040.md) · [Следующий том](symbols-0042.md)

<a id="sym-40001"></a>

## URigHierarchy::ResetTransformStack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4628 · prototype

```
void URigHierarchy::ResetTransformStack()
```

[Разбор связанной реализации](symbols-0036.md#sym-35954)

Комментарий исходника

```
Clears the undo / redo stack of this hierarchy
```

<a id="sym-40002"></a>

## URigHierarchy::StorePoseForTrace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4633 · prototype

```
void URigHierarchy::StorePoseForTrace(const FString & InPrefix)
```

[Разбор связанной реализации](symbols-0036.md#sym-35955)

Комментарий исходника

```
Stores the current pose for tracing
```

<a id="sym-40003"></a>

## URigHierarchy::CheckTraceFormatIfRequired

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4638 · prototype

```
void URigHierarchy::CheckTraceFormatIfRequired()
```

[Разбор связанной реализации](symbols-0036.md#sym-35956)

Комментарий исходника

```
Updates the format for trace floating point numbers
```

<a id="sym-40004"></a>

## URigHierarchy::DumpTransformStackToFile

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4643 · prototype

```
void URigHierarchy::DumpTransformStackToFile(FString * OutFilePath=nullptr)
```

[Разбор связанной реализации](symbols-0036.md#sym-35958)

Комментарий исходника

```
Dumps the content of the transform stack to a string
```

<a id="sym-40005"></a>

## URigHierarchy::TraceFrames

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4648 · prototype

```
void URigHierarchy::TraceFrames(int32 InNumFramesToTrace)
```

[Разбор связанной реализации](symbols-0036.md#sym-35959)

Комментарий исходника

```
Tells this hierarchy to trace a series of frames
```

<a id="sym-40006"></a>

## URigHierarchy::IsSelected

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4659 · prototype

```
bool URigHierarchy::IsSelected(const FRigBaseElement * InElement) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35960)

Комментарий исходника

```
Returns true if a given element is selected
@param InElement The element to check
@return true if a given element is selected
```

<a id="sym-40007"></a>

## URigHierarchy::IsComponentSelected

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4666 · prototype

```
bool URigHierarchy::IsComponentSelected(const FRigBaseComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35961)

Комментарий исходника

```
Returns true if a given component is selected
@param InComponent The component to check
@return true if a given component is selected
```

<a id="sym-40008"></a>

## URigHierarchy::EnsureCachedChildrenAreCurrent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4673 · prototype

```
void URigHierarchy::EnsureCachedChildrenAreCurrent() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35962)

Комментарий исходника

```
Updates the transient cached children table if the topology version is out of date with the one
stored with the cached table.
@return Returns true if a change was performed
```

<a id="sym-40009"></a>

## URigHierarchy::UpdateCachedChildren

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4675 · prototype

```
void URigHierarchy::UpdateCachedChildren()
```

[Разбор связанной реализации](symbols-0036.md#sym-35963)

<a id="sym-40010"></a>

## URigHierarchy::PreprocessParentElementKeyForSpaceSwitching

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4680 · prototype

```
FRigElementKey URigHierarchy::PreprocessParentElementKeyForSpaceSwitching(const FRigElementKey & InChildKey,const FRigElementKey & InParentKey) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35966)

Комментарий исходника

```
Corrects a parent element key for space switching
```

<a id="sym-40011"></a>

## URigHierarchy::MakeElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4685 · prototype

```
FRigBaseElement * URigHierarchy::MakeElement(ERigElementType InElementType,int32 InCount=1,int32 * OutStructureSize=nullptr)
```

[Разбор связанной реализации](symbols-0036.md#sym-35967)

Комментарий исходника

```
Helper function to create an element for a given type
```

<a id="sym-40012"></a>

## URigHierarchy::DestroyElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4690 · prototype

```
void URigHierarchy::DestroyElement(FRigBaseElement * & InElement,bool bDestroyComponents=true,bool bDestroyElementStorage=true,bool bDestroyMetadata=true)
```

[Разбор связанной реализации](symbols-0036.md#sym-35968)

Комментарий исходника

```
Helper function to destroy an element
```

<a id="sym-40013"></a>

## URigHierarchy::NewElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4696 · function

```
ElementType * URigHierarchy::NewElement(int32 Num=1,bool bAllocateStorage=false,bool bUpdateAllElementsStorage=false)
```

AST · строки 4696–4716

```
4698 Объявляет — ElementType* NewElements = nullptr;
4699 Если (Num > 0)
4701   Записывает в NewElements значение static_cast<ElementType*>(FMemory::Malloc(sizeof(ElementType) * Num))
4702   Цикл — for (int32 Index = 0; Index < Num; Index++)
4704     Операция — new(&NewElements[Index]) ElementType(this)
4706   Записывает в NewElements[0].OwnedInstances значение Num
4707   Если (bAllocateStorage)
4709     Цикл — for (int32 Index = 0; Index < Num; Index++)
4711       Вызывает AllocateDefaultElementStorage(&NewElements[Index], bUpdateAllElementsStorage)
4715 Возвращает NewElements
```

<a id="sym-40014"></a>

## URigHierarchy::MakeComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4718 · prototype

```
FRigBaseComponent * URigHierarchy::MakeComponent(const UScriptStruct * InComponentStruct,const FName & InName,FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0036.md#sym-35969)

<a id="sym-40015"></a>

## URigHierarchy::DestroyComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4723 · prototype

```
void URigHierarchy::DestroyComponent(FRigBaseComponent * & InComponent)
```

[Разбор связанной реализации](symbols-0036.md#sym-35970)

Комментарий исходника

```
Helper function to destroy a component
```

<a id="sym-40016"></a>

## URigHierarchy::DestroyComponents

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4728 · prototype

```
void URigHierarchy::DestroyComponents(FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0036.md#sym-35971)

Комментарий исходника

```
Helper function to destroy all components of an element
```

<a id="sym-40017"></a>

## URigHierarchy::ShrinkComponentStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4733 · prototype

```
void URigHierarchy::ShrinkComponentStorage()
```

[Разбор связанной реализации](symbols-0036.md#sym-35972)

Комментарий исходника

```
Helper function to shrink component memory
```

<a id="sym-40018"></a>

## URigHierarchy::NewComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4739 · function

```
ComponentType * URigHierarchy::NewComponent(const FName & InName,FRigBaseElement * InElement)
```

AST · строки 4739–4742

```
4741 Возвращает MakeComponent(ComponentType::StaticStruct(), InName, InElement)
```

<a id="sym-40019"></a>

## URigHierarchy::PropagateDirtyFlags

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4750 · prototype

```
void URigHierarchy::PropagateDirtyFlags(FRigTransformElement * InTransformElement,bool bInitial,bool bAffectChildren,bool bComputeOpposed=true,bool bMarkDirty=true) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35975)

Комментарий исходника

```
Marks all affected elements of a given element as dirty
@param InTransformElement The element that has changed
@param bInitial If true the initial transform will be dirtied
@param bAffectChildren If set to false children will not move (maintain global).
```

<a id="sym-40020"></a>

## URigHierarchy::EnsureCacheValidity

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4757 · function

```
void URigHierarchy::EnsureCacheValidity() const
```

AST · строки 4757–4766

```
4759 Ветка препроцессора — #if WITH_EDITOR
4760   Если (bEnableCacheValidityCheck)
4762     Объявляет — URigHierarchy* MutableThis = (URigHierarchy*)this;
4763     Вызывает MutableThis->EnsureCacheValidityImpl()
```

<a id="sym-40021"></a>

## URigHierarchy::CleanupInvalidCaches

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4771 · prototype

```
void URigHierarchy::CleanupInvalidCaches()
```

[Разбор связанной реализации](symbols-0036.md#sym-35976)

Комментарий исходника

```
Cleans up caches after load
```

<a id="sym-40022"></a>

## URigHierarchy::GetMessageFromDependencyChain

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4775 · prototype

```
FString URigHierarchy::GetMessageFromDependencyChain(const FRigHierarchyDependencyChain & InDependencyChain) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36021)

Комментарий исходника

```
helper function to convert a dependency chain into a message string.
```

<a id="sym-40023"></a>

## URigHierarchy::FMetadataStorage::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4832 · prototype

```
void URigHierarchy::FMetadataStorage::Reset()
```

[Разбор связанной реализации](symbols-0036.md#sym-35978)

<a id="sym-40024"></a>

## URigHierarchy::FMetadataStorage::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4833 · prototype

```
void URigHierarchy::FMetadataStorage::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0036.md#sym-35979)

<a id="sym-40025"></a>

## URigHierarchy::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4835 · function

```
FArchive & URigHierarchy::operator <<(FArchive & Ar,FMetadataStorage & Storage)
```

Границы Ctags · строки 4835–4839

```
4837 Вызывает Storage.Serialize(Ar)
4838 Возвращает Ar
```

<a id="sym-40026"></a>

## URigHierarchy::AllocateDefaultElementStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4873 · prototype

```
void URigHierarchy::AllocateDefaultElementStorage(FRigBaseElement * InElement,bool bUpdateAllElements)
```

[Разбор связанной реализации](symbols-0036.md#sym-35980)

Комментарий исходника

```
Allocates the default element storage for an element
```

<a id="sym-40027"></a>

## URigHierarchy::DeallocateElementStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4876 · prototype

```
void URigHierarchy::DeallocateElementStorage(FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0036.md#sym-35981)

Комментарий исходника

```
Deallocates the default element storage for an element
```

<a id="sym-40028"></a>

## URigHierarchy::UpdateElementStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4879 · prototype

```
void URigHierarchy::UpdateElementStorage()
```

[Разбор связанной реализации](symbols-0036.md#sym-35982)

Комментарий исходника

```
Updates all storage pointers of the elements for poses and dirty states
```

<a id="sym-40029"></a>

## URigHierarchy::SortElementStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4884 · prototype

```
bool URigHierarchy::SortElementStorage()
```

[Разбор связанной реализации](symbols-0036.md#sym-35983)

Комментарий исходника

```
Orders the element storage by storing first initial, then current,
within each first local, then global, and within each of those lists
we'll place bones, nulls, controls etc in that order
```

<a id="sym-40030"></a>

## URigHierarchy::ShrinkElementStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4887 · prototype

```
bool URigHierarchy::ShrinkElementStorage()
```

[Разбор связанной реализации](symbols-0036.md#sym-35988)

Комментарий исходника

```
Compacts the element storage
```

<a id="sym-40031"></a>

## URigHierarchy::ForEachTransformElementStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4890 · prototype

```
void URigHierarchy::ForEachTransformElementStorage(TFunction<void (FRigTransformElement *,ERigTransformType::Type,ERigTransformStorageType::Type,FRigComputedTransform *,FRigTransformDirtyState *)> InCallback)
```

[Разбор связанной реализации](symbols-0036.md#sym-35990)

Комментарий исходника

```
Helper function to iterate all transform element storage
```

<a id="sym-40032"></a>

## URigHierarchy::GetElementTransformStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4893 · prototype

```
TTuple<FRigComputedTransform *,FRigTransformDirtyState * > URigHierarchy::GetElementTransformStorage(const FRigElementKeyAndIndex & InKey,ERigTransformType::Type InTransformType,ERigTransformStorageType::Type InStorageType=ERigTransformStorageType::Pose)
```

[Разбор связанной реализации](symbols-0036.md#sym-35991)

Комментарий исходника

```
Returns the computed transform and dirty state for a given element
```

<a id="sym-40033"></a>

## URigHierarchy::GetElementStorageRange

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4900 · prototype

```
TOptional<TTuple<int32,int32>> URigHierarchy::GetElementStorageRange(ERigTransformType::Type InTransformType) const
```

[Разбор связанной реализации](symbols-0036.md#sym-35992)

Комментарий исходника

```
Returns the range of the element transform / dirty state storage for a given
transform type. this is only valid if the element storage has been sorted.
```

<a id="sym-40034"></a>

## URigHierarchy::SetTransformStackIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4971 · prototype

```
bool URigHierarchy::SetTransformStackIndex(int32 InTransformStackIndex)
```

[Разбор связанной реализации](symbols-0036.md#sym-35893)

Комментарий исходника

```
Sets the transform stack index - which in turns performs a series of undos / redos
@param InTransformStackIndex The new index for the transform stack
```

<a id="sym-40035"></a>

## URigHierarchy::PushTransformToStack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4976 · prototype

```
void URigHierarchy::PushTransformToStack(const FRigElementKey & InKey,ERigTransformStackEntryType InEntryType,ERigTransformType::Type InTransformType,const FTransform & InOldTransform,const FTransform & InNewTransform,bool bAffectChildren,bool bModify)
```

[Разбор связанной реализации](symbols-0037.md#sym-36016)

Комментарий исходника

```
Stores a transform on the stack
```

<a id="sym-40036"></a>

## URigHierarchy::PushCurveToStack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4988 · prototype

```
void URigHierarchy::PushCurveToStack(const FRigElementKey & InKey,float InOldCurveValue,float InNewCurveValue,bool bInOldIsCurveValueSet,bool bInNewIsCurveValueSet,bool bModify)
```

[Разбор связанной реализации](symbols-0037.md#sym-36017)

Комментарий исходника

```
Stores a curve value on the stack
```

<a id="sym-40037"></a>

## URigHierarchy::ApplyTransformFromStack

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 4999 · prototype

```
bool URigHierarchy::ApplyTransformFromStack(const FRigTransformStackEntry & InEntry,bool bUndo)
```

[Разбор связанной реализации](symbols-0037.md#sym-36018)

Комментарий исходника

```
Restores a transform on the stack
```

<a id="sym-40038"></a>

## URigHierarchy::ComputeAllTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5004 · prototype

```
void URigHierarchy::ComputeAllTransforms()
```

[Разбор связанной реализации](symbols-0037.md#sym-36019)

Комментарий исходника

```
Computes all parts of the pose
```

<a id="sym-40039"></a>

## URigHierarchy::NotifyPostUndoSelectionChanges

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5008 · prototype

```
void URigHierarchy::NotifyPostUndoSelectionChanges()
```

[Разбор связанной реализации](symbols-0037.md#sym-36020)

Комментарий исходника

```
Compares the selection changes made by between the last PreEditUndo and PostEditUndo calls and calls Notify to inform listening systems.
```

<a id="sym-40040"></a>

## URigHierarchy::FRigHierarchyListener::FRigHierarchyListener

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5076 · function

```
URigHierarchy::FRigHierarchyListener::FRigHierarchyListener()
```

AST · строки 5076–5080

```
5077 Инициализирует — : Hierarchy(nullptr) , bShouldReactToInitialChanges(true) , bShouldReactToCurrentChanges(true)
5080 Пустое тело функции.
```

<a id="sym-40041"></a>

## URigHierarchy::FRigHierarchyListener::ShouldReactToChange

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5082 · function

```
bool URigHierarchy::FRigHierarchyListener::ShouldReactToChange(ERigTransformType::Type InTransformType) const
```

AST · строки 5082–5097

```
5084 Если (Hierarchy.IsValid())
5086   Если (ERigTransformType::IsInitial(InTransformType))
5088     Возвращает bShouldReactToInitialChanges
5091   Если (ERigTransformType::IsCurrent(InTransformType))
5093     Возвращает bShouldReactToCurrentChanges
5096 Возвращает false
```

<a id="sym-40042"></a>

## URigHierarchy::RigElementTypeToFlatIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5125 · function

```
int32 URigHierarchy::RigElementTypeToFlatIndex(ERigElementType InElementType)
```

AST · строки 5125–5165

```
5127 Выбор ветви — switch(InElementType)
5129   Ветка ERigElementType::Bone
5131     Возвращает 0
5133   Ветка ERigElementType::Null
5135     Возвращает 1
5137   Ветка ERigElementType::Control
5139     Возвращает 2
5141   Ветка ERigElementType::Curve
5143     Возвращает 3
5145   Ветка ERigElementType::Reference
5147     Возвращает 4
5149   Ветка ERigElementType::Connector
5151     Возвращает 5
5153   Ветка ERigElementType::Socket
5155     Возвращает 6
5157   Ветка ERigElementType::All
5158   Ветка default
5160     Выходит из ближайшего цикла или switch — break;
5164 Возвращает INDEX_NONE
```

<a id="sym-40043"></a>

## URigHierarchy::FlatIndexToRigElementType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5167 · function

```
ERigElementType URigHierarchy::FlatIndexToRigElementType(int32 InIndex)
```

AST · строки 5167–5206

```
5169 Выбор ветви — switch(InIndex)
5171   Ветка 0
5173     Возвращает ERigElementType::Bone
5175   Ветка 1
5177     Возвращает ERigElementType::Null
5179   Ветка 2
5181     Возвращает ERigElementType::Control
5183   Ветка 3
5185     Возвращает ERigElementType::Curve
5187   Ветка 4
5189     Возвращает ERigElementType::Reference
5191   Ветка 5
5193     Возвращает ERigElementType::Connector
5195   Ветка 6
5197     Возвращает ERigElementType::Socket
5199   Ветка default
5201     Выходит из ближайшего цикла или switch — break;
5205 Возвращает ERigElementType::None
```

<a id="sym-40044"></a>

## URigHierarchy::ElementToFlatIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5209 · function

```
int32 URigHierarchy::ElementToFlatIndex()
```

AST · строки 5209–5245

```
5211 Операция — static_assert(std::is_convertible_v<ElementType, FRigBaseElement>, "ElementType can only be a FRigBaseElement type.");
5213 Если (std::is_same_v<ElementType, FRigBoneElement>)
5215   Возвращает 0
5217 Иначе
5217   Если (std::is_same_v<ElementType, FRigNullElement>)
5219     Возвращает 1
5221   Иначе
5221     Если (std::is_same_v<ElementType, FRigControlElement>)
5223       Возвращает 2
5225     Иначе
5225       Если (std::is_same_v<ElementType, FRigCurveElement>)
5227         Возвращает 3
5229       Иначе
5229         Если (std::is_same_v<ElementType, FRigReferenceElement>)
5231           Возвращает 4
5233         Иначе
5233           Если (std::is_same_v<ElementType, FRigConnectorElement>)
5235             Возвращает 5
5237           Иначе
5237             Если (std::is_same_v<ElementType, FRigSocketElement>)
5239               Возвращает 6
5241             Иначе
5243               Возвращает INDEX_NONE
```

<a id="sym-40045"></a>

## URigHierarchy::FindCachedCollection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5249 · function

```
const FRigElementKeyCollection * URigHierarchy::FindCachedCollection(uint32 InHash) const
```

Возвращает результат KeyCollectionCache.Find с аргументами InHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5249–5252

```
5251 Возвращает KeyCollectionCache.Find(InHash)
```

<a id="sym-40046"></a>

## URigHierarchy::FindOrAddCachedCollection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5254 · function

```
FRigElementKeyCollection & URigHierarchy::FindOrAddCachedCollection(uint32 InHash) const
```

Возвращает результат KeyCollectionCache.FindOrAdd с аргументами InHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5254–5257

```
5256 Возвращает KeyCollectionCache.FindOrAdd(InHash)
```

<a id="sym-40047"></a>

## URigHierarchy::AddCachedCollection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5259 · function

```
void URigHierarchy::AddCachedCollection(uint32 InHash,const FRigElementKeyCollection & InCollection) const
```

Передаёт управление KeyCollectionCache.Add с аргументами InHash, InCollection. Сам вызов записан как отдельная инструкция.

AST · строки 5259–5262

```
5261 Вызывает KeyCollectionCache.Add(InHash, InCollection)
```

<a id="sym-40048"></a>

## URigHierarchy::GetWorldTransformForReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5268 · prototype

```
FTransform URigHierarchy::GetWorldTransformForReference(const FRigVMExecuteContext * InContext,const FRigElementKey & InKey,bool bInitial)
```

[Разбор связанной реализации](symbols-0037.md#sym-36027)

<a id="sym-40049"></a>

## URigHierarchy::GetWeightForLerp

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5270 · function

```
float URigHierarchy::GetWeightForLerp(const float WeightA,const float WeightB)
```

AST · строки 5270–5281

```
5272 Объявляет — float Weight = 0.f;
5273 Объявляет — const float ClampedWeightA = FMath::Max(WeightA, 0.f);
5274 Объявляет — const float ClampedWeightB = FMath::Max(WeightB, 0.f);
5275 Объявляет — const float OverallWeight = ClampedWeightA + ClampedWeightB;
5276 Если (OverallWeight > SMALL_NUMBER)
5278   Записывает в Weight значение ClampedWeightB / OverallWeight
5280 Возвращает Weight
```

<a id="sym-40050"></a>

## URigHierarchy::FConstraintIndex::FConstraintIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5289 · function

```
URigHierarchy::FConstraintIndex::FConstraintIndex()
```

AST · строки 5289–5293

```
5290 Инициализирует — : Location(INDEX_NONE) , Rotation(INDEX_NONE) , Scale(INDEX_NONE)
5293 Пустое тело функции.
```

<a id="sym-40051"></a>

## URigHierarchy::FConstraintIndex::FConstraintIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5295 · function

```
URigHierarchy::FConstraintIndex::FConstraintIndex(int32 InIndex)
```

AST · строки 5295–5299

```
5296 Инициализирует — : Location(InIndex) , Rotation(InIndex) , Scale(InIndex)
5299 Пустое тело функции.
```

<a id="sym-40052"></a>

## URigHierarchy::ComputeLocalControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5302 · prototype

```
FTransform URigHierarchy::ComputeLocalControlValue(FRigControlElement * ControlElement,const FTransform & InGlobalTransform,ERigTransformType::Type InTransformType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36028)

<a id="sym-40053"></a>

## URigHierarchy::SolveParentConstraints

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5307 · prototype

```
FTransform URigHierarchy::SolveParentConstraints(const FRigElementParentConstraintArray & InConstraints,const ERigTransformType::Type InTransformType,const FTransform & InLocalOffsetTransform,bool bApplyLocalOffsetTransform,const FTransform & InLocalPoseTransform,bool bApplyLocalPoseTransform) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36029)

<a id="sym-40054"></a>

## URigHierarchy::InverseSolveParentConstraints

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5315 · prototype

```
FTransform URigHierarchy::InverseSolveParentConstraints(const FTransform & InGlobalTransform,const FRigElementParentConstraintArray & InConstraints,const ERigTransformType::Type InTransformType,const FTransform & InLocalOffsetTransform) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36030)

<a id="sym-40055"></a>

## URigHierarchy::LazilyComputeParentConstraint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5321 · prototype

```
FTransform URigHierarchy::LazilyComputeParentConstraint(const FRigElementParentConstraintArray & Constraints,int32 InIndex,const ERigTransformType::Type InTransformType,const FTransform & InLocalOffsetTransform,bool bApplyLocalOffsetTransform,const FTransform & InLocalPoseTransform,bool bApplyLocalPoseTransform) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36031)

<a id="sym-40056"></a>

## URigHierarchy::ComputeParentConstraintIndices

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5330 · prototype

```
void URigHierarchy::ComputeParentConstraintIndices(const FRigElementParentConstraintArray & InConstraints,ERigTransformType::Type InTransformType,FConstraintIndex & OutFirstConstraint,FConstraintIndex & OutSecondConstraint,FConstraintIndex & OutNumConstraintsAffecting,FRigElementWeight & OutTotalWeight)
```

[Разбор связанной реализации](symbols-0037.md#sym-36032)

<a id="sym-40057"></a>

## URigHierarchy::IntegrateParentConstraintVector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5339 · prototype

```
void URigHierarchy::IntegrateParentConstraintVector(FVector & OutVector,const FTransform & InTransform,float InWeight,bool bIsLocation)
```

[Разбор связанной реализации](symbols-0037.md#sym-36033)

<a id="sym-40058"></a>

## URigHierarchy::IntegrateParentConstraintQuat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5345 · prototype

```
void URigHierarchy::IntegrateParentConstraintQuat(int32 & OutNumMixedRotations,FQuat & OutFirstRotation,FQuat & OutMixedRotation,const FTransform & InTransform,float InWeight)
```

[Разбор связанной реализации](symbols-0037.md#sym-36034)

<a id="sym-40059"></a>

## URigHierarchy::ControlSettingsToPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5353 · prototype

```
TArray<FString> URigHierarchy::ControlSettingsToPythonCommands(const FRigControlSettings & Settings,const FString & NameSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36035)

<a id="sym-40060"></a>

## URigHierarchy::ConnectorSettingsToPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5354 · prototype

```
TArray<FString> URigHierarchy::ConnectorSettingsToPythonCommands(const FRigConnectorSettings & Settings,const FString & NameSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36036)

<a id="sym-40061"></a>

## URigHierarchy::GetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5358 · function

```
const T & URigHierarchy::GetMetadata(const FRigElementKey & InItem,ERigMetadataType InType,const FRigName & InMetadataName,const T & DefaultValue) const
```

Границы Ctags · строки 5358–5361

```
5360 Возвращает GetMetadata<T>(Find(InItem), InType, InMetadataName, DefaultValue)
```

<a id="sym-40062"></a>

## URigHierarchy::GetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5364 · function

```
const T & URigHierarchy::GetMetadata(const FRigBaseElement * InElement,ERigMetadataType InType,const FRigName & InMetadataName,const T & DefaultValue) const
```

Границы Ctags · строки 5364–5374

```
5366 Если (InElement)
5368   Если (const FRigBaseMetadata* Metadata = FindMetadataForElement(InElement, InMetadataName, InType))
5370     Возвращает *static_cast<const T*>(Metadata->GetValueData())
5373 Возвращает DefaultValue
```

<a id="sym-40063"></a>

## URigHierarchy::GetArrayMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5377 · function

```
const TArray<T> & URigHierarchy::GetArrayMetadata(const FRigElementKey & InItem,ERigMetadataType InType,const FRigName & InMetadataName) const
```

Границы Ctags · строки 5377–5380

```
5379 Возвращает GetArrayMetadata<T>(Find(InItem), InType, InMetadataName)
```

<a id="sym-40064"></a>

## URigHierarchy::GetArrayMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5383 · function

```
const TArray<T> & URigHierarchy::GetArrayMetadata(const FRigBaseElement * InElement,ERigMetadataType InType,const FRigName & InMetadataName) const
```

Границы Ctags · строки 5383–5387

```
5385 Объявляет — static const TArray<T> EmptyArray;
5386 Возвращает GetMetadata<TArray<T>>(InElement, InType, InMetadataName, EmptyArray)
```

<a id="sym-40065"></a>

## URigHierarchy::SetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5390 · function

```
bool URigHierarchy::SetMetadata(const FRigElementKey & InItem,ERigMetadataType InType,const FRigName & InMetadataName,const T & InValue)
```

AST · строки 5390–5393

```
5392 Возвращает SetMetadata<T>(Find(InItem), InType, InMetadataName, InValue)
```

<a id="sym-40066"></a>

## URigHierarchy::SetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5396 · function

```
bool URigHierarchy::SetMetadata(FRigBaseElement * InElement,ERigMetadataType InType,const FRigName & InMetadataName,const T & InValue)
```

AST · строки 5396–5407

```
5398 Если (InElement)
5400   Объявляет — constexpr bool bNotify = true;
5401   Если (FRigBaseMetadata* Metadata = GetMetadataForElement(InElement, InMetadataName, InType, bNotify))
5403     Возвращает Metadata->SetValueData(&InValue, sizeof(T))
5406 Возвращает false
```

<a id="sym-40067"></a>

## URigHierarchy::SetArrayMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5410 · function

```
bool URigHierarchy::SetArrayMetadata(const FRigElementKey & InItem,ERigMetadataType InType,const FRigName & InMetadataName,const TArray<T> & InValue)
```

AST · строки 5410–5413

```
5412 Возвращает SetMetadata<TArray<T>>(Find(InItem), InType, InMetadataName, InValue)
```

<a id="sym-40068"></a>

## URigHierarchy::SetArrayMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5416 · function

```
bool URigHierarchy::SetArrayMetadata(FRigBaseElement * InElement,ERigMetadataType InType,const FRigName & InMetadataName,const TArray<T> & InValue)
```

AST · строки 5416–5419

```
5418 Возвращает SetMetadata<TArray<T>>(InElement, InType, InMetadataName, InValue)
```

<a id="sym-40069"></a>

## URigHierarchy::PropagateMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5423 · prototype

```
void URigHierarchy::PropagateMetadata(const FRigElementKey & InKey,const FName & InName,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0036.md#sym-35993)

<a id="sym-40070"></a>

## URigHierarchy::PropagateMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5424 · prototype

```
void URigHierarchy::PropagateMetadata(const FRigBaseElement * InElement,const FName & InName,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0036.md#sym-35994)

<a id="sym-40071"></a>

## URigHierarchy::CopyMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5427 · prototype

```
TMap<FRigElementKey,URigHierarchy::FMetadataStorage> URigHierarchy::CopyMetadata() const
```

[Разбор связанной реализации](symbols-0036.md#sym-35996)

<a id="sym-40072"></a>

## URigHierarchy::SetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5428 · prototype

```
bool URigHierarchy::SetMetadata(const TMap<FRigElementKey,URigHierarchy::FMetadataStorage> & InMetadata)
```

[Разбор связанной реализации](symbols-0036.md#sym-35997)

<a id="sym-40073"></a>

## URigHierarchy::OnMetadataChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5432 · prototype

```
void URigHierarchy::OnMetadataChanged(const FRigElementKey & InKey,const FName & InName)
```

[Разбор связанной реализации](symbols-0036.md#sym-35998)

<a id="sym-40074"></a>

## URigHierarchy::OnMetadataTagChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5433 · prototype

```
void URigHierarchy::OnMetadataTagChanged(const FRigElementKey & InKey,const FName & InTag,bool bAdded)
```

[Разбор связанной реализации](symbols-0036.md#sym-35999)

<a id="sym-40075"></a>

## URigHierarchy::GetMetadataForElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5440 · prototype

```
FRigBaseMetadata * URigHierarchy::GetMetadataForElement(FRigBaseElement * InElement,const FName & InName,ERigMetadataType InType,bool bInNotify)
```

[Разбор связанной реализации](symbols-0036.md#sym-36000)

Комментарий исходника

```
Returns a metadata ptr to the given element's metadata. If the meta data, with the same name, doesn't exist already a new entry
is created for that element. If the name matches but the type differs, the existing metadata is destroyed and a new one with the
matching type is created instead.
```

<a id="sym-40076"></a>

## URigHierarchy::FindMetadataForElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5445 · prototype

```
FRigBaseMetadata * URigHierarchy::FindMetadataForElement(const FRigBaseElement * InElement,const FName & InName,ERigMetadataType InType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36001)

Комментарий исходника

```
Attempts to find element's metadata of the given name and type. If either the element doesnt exist, the name doesn't exist or the
type doesn't match, then \c nullptr is returned.
```

<a id="sym-40077"></a>

## URigHierarchy::FindMetadataForElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5446 · prototype

```
const FRigBaseMetadata * URigHierarchy::FindMetadataForElement(const FRigBaseElement * InElement,const FName & InName,ERigMetadataType InType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36002)

<a id="sym-40078"></a>

## URigHierarchy::HasMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5450 · prototype

```
bool URigHierarchy::HasMetadata(const FRigBaseElement * InElement) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36003)

Комментарий исходника

```
Attempts to find if the element has any metadata.
```

<a id="sym-40079"></a>

## URigHierarchy::RemoveMetadataForElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5455 · prototype

```
bool URigHierarchy::RemoveMetadataForElement(FRigBaseElement * InElement,const FName & InName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36004)

Комментарий исходника

```
Removes the named meta data for the given element, regardless of type. If the element doesn't exist, or it doesn't have any
metadata of the given name, this function does nothing and returns \c false.
```

<a id="sym-40080"></a>

## URigHierarchy::RemoveAllMetadataForElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5456 · prototype

```
bool URigHierarchy::RemoveAllMetadataForElement(FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0037.md#sym-36005)

<a id="sym-40081"></a>

## URigHierarchy::RemoveAllMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5457 · prototype

```
bool URigHierarchy::RemoveAllMetadata()
```

[Разбор связанной реализации](symbols-0037.md#sym-36006)

<a id="sym-40082"></a>

## URigHierarchy::CopyAllMetadataFromElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5459 · prototype

```
void URigHierarchy::CopyAllMetadataFromElement(FRigBaseElement * InTargetElement,const FRigBaseElement * InSourceElement)
```

[Разбор связанной реализации](symbols-0037.md#sym-36008)

<a id="sym-40083"></a>

## URigHierarchy::UsesPreferredEulerAngles

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5476 · function

```
bool URigHierarchy::UsesPreferredEulerAngles() const
```

AST · строки 5476–5476

```
5476 Возвращает bUsePreferredEulerAngles
```

<a id="sym-40084"></a>

## URigHierarchy::EnsureCacheValidityImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5480 · prototype

```
void URigHierarchy::EnsureCacheValidityImpl()
```

[Разбор связанной реализации](symbols-0037.md#sym-36009)

<a id="sym-40085"></a>

## URigHierarchy::GetUniqueName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5482 · prototype

```
FName URigHierarchy::GetUniqueName(const FName & InName,TFunction<bool (const FName &)> IsNameAvailablePredicate)
```

[Разбор связанной реализации](symbols-0037.md#sym-36012)

<a id="sym-40086"></a>

## URigHierarchy::GetPoseVersion

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5498 · function

```
int32 URigHierarchy::GetPoseVersion(int32 InIndex) const
```

AST · строки 5498–5509

```
5500 Если (InIndex > INDEX_NONE)
5502   Если (!PoseVersionPerElement.IsValidIndex(InIndex))
5504     Вызывает PoseVersionPerElement.SetNumZeroed(InIndex + 1)
5506   Возвращает PoseVersionPerElement[InIndex]
5508 Возвращает INDEX_NONE
```

<a id="sym-40087"></a>

## URigHierarchy::IncrementPoseVersion

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5511 · function

```
void URigHierarchy::IncrementPoseVersion(int32 InIndex) const
```

AST · строки 5511–5519

```
5515 Если (PoseVersionPerElement.IsValidIndex(InIndex))
5517   Операция — PoseVersionPerElement[InIndex]++
```

<a id="sym-40088"></a>

## URigHierarchy::UpdateVisibilityOnProxyControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5523 · prototype

```
void URigHierarchy::UpdateVisibilityOnProxyControls()
```

[Разбор связанной реализации](symbols-0037.md#sym-36013)

<a id="sym-40089"></a>

## URigHierarchy::GetTransformTypeStrings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5525 · prototype

```
const TArray<FString> & URigHierarchy::GetTransformTypeStrings()
```

[Разбор связанной реализации](symbols-0037.md#sym-36015)

<a id="sym-40090"></a>

## URigHierarchy::FQueuedNotification::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5533 · function

```
bool URigHierarchy::FQueuedNotification::operator ==(const FQueuedNotification & InOther) const
```

AST · строки 5533–5536

```
5535 Возвращает Type == InOther.Type && Key == InOther.Key && ComponentName == InOther.ComponentName
```

<a id="sym-40091"></a>

## URigHierarchy::QueueNotification

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5540 · prototype

```
void URigHierarchy::QueueNotification(ERigHierarchyNotification InNotification,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0036.md#sym-35912)

<a id="sym-40092"></a>

## URigHierarchy::SendQueuedNotifications

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5541 · prototype

```
void URigHierarchy::SendQueuedNotifications()
```

[Разбор связанной реализации](symbols-0036.md#sym-35913)

<a id="sym-40093"></a>

## URigHierarchy::Reset_Impl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5542 · prototype

```
void URigHierarchy::Reset_Impl(bool bResetElements)
```

[Разбор связанной реализации](symbols-0036.md#sym-35722)

<a id="sym-40094"></a>

## URigHierarchy::ForEachListeningHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5544 · prototype

```
void URigHierarchy::ForEachListeningHierarchy(TFunctionRef<void (const FRigHierarchyListener &)> PerListeningHierarchyFunction)
```

[Разбор связанной реализации](symbols-0036.md#sym-35724)

<a id="sym-40095"></a>

## URigHierarchy::PatchElementKeyInLookup

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5549 · prototype

```
FRigElementKey URigHierarchy::PatchElementKeyInLookup(const FRigElementKey & InKey,const TMap<FRigHierarchyModulePath,FName> * InModulePathToName=nullptr) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36037)

<a id="sym-40096"></a>

## URigHierarchy::PatchElementMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5550 · prototype

```
void URigHierarchy::PatchElementMetadata(const TMap<FRigHierarchyModulePath,FName> & InModulePathToName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36038)

<a id="sym-40097"></a>

## URigHierarchy::PatchModularRigComponentKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5551 · prototype

```
void URigHierarchy::PatchModularRigComponentKeys(const TMap<FRigHierarchyModulePath,FName> & InModulePathToName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36039)

<a id="sym-40098"></a>

## URigHierarchy::PatchZeroWeightAnimationChannels

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5552 · prototype

```
void URigHierarchy::PatchZeroWeightAnimationChannels()
```

[Разбор связанной реализации](symbols-0037.md#sym-36040)

<a id="sym-40099"></a>

## URigHierarchy::ConvertElementsToKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5555 · function

```
void URigHierarchy::ConvertElementsToKeys(RangeType InElements,TArray<FRigElementKey> & OutKeys)
```

AST · строки 5555–5562

```
5557 Вызывает OutKeys.Reserve(OutKeys.Num() + InElements.Num())
5558 Перебор — for (const typename RangeType::ElementType Element: InElements)
5560   Вызывает OutKeys.Add(Element->Key)
```

<a id="sym-40100"></a>

## URigHierarchy::ConvertElementsToIndices

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5565 · function

```
void URigHierarchy::ConvertElementsToIndices(RangeType InElements,TArray<int32> & OutIndices)
```

AST · строки 5565–5572

```
5567 Вызывает OutIndices.Reserve(OutIndices.Num() + InElements.Num())
5568 Перебор — for (const typename RangeType::ElementType Element: InElements)
5570   Вызывает OutIndices.Add(Element->Index)
```

<a id="sym-40101"></a>

## URigHierarchy::ConvertElements

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5575 · function

```
void URigHierarchy::ConvertElements(RangeType InElements,TArray<ElementType * > & OutElements,bool bFilterNull=true)
```

AST · строки 5575–5586

```
5577 Вызывает OutElements.Reserve(OutElements.Num() + InElements.Num())
5578 Перебор — for (const typename RangeType::ElementType Element: InElements)
5580   Объявляет — ElementType* CastElement = Cast<ElementType>(Element);
5581   Если (CastElement || bFilterNull)
5583     Вызывает OutElements.Add(CastElement)
```

<a id="sym-40102"></a>

## URigHierarchy::ConvertElementsToKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5589 · function

```
TArray<FRigElementKey> URigHierarchy::ConvertElementsToKeys(RangeType InElements)
```

AST · строки 5589–5594

```
5591 Объявляет — TArray<FRigElementKey> ElementKeys;
5592 Вызывает ConvertElementsToKeys(InElements, ElementKeys)
5593 Возвращает ElementKeys
```

<a id="sym-40103"></a>

## URigHierarchy::ConvertElementsToIndices

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5597 · function

```
TArray<int32> URigHierarchy::ConvertElementsToIndices(RangeType InElements)
```

AST · строки 5597–5602

```
5599 Объявляет — TArray<int32> ElementIndices;
5600 Вызывает ConvertElementsToIndices(InElements, ElementIndices)
5601 Возвращает ElementIndices
```

<a id="sym-40104"></a>

## URigHierarchy::ConvertElements

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5605 · function

```
TArray<ElementType * > URigHierarchy::ConvertElements(RangeType InElements,bool bFilterNull=true)
```

AST · строки 5605–5610

```
5607 Объявляет — TArray<ElementType*> OutElements;
5608 Вызывает ConvertElements<ElementType, RangeType>(InElements, OutElements, bFilterNull)
5609 Возвращает OutElements
```

<a id="sym-40105"></a>

## FRigHierarchyInteractionBracket::FRigHierarchyInteractionBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5653 · function

```
FRigHierarchyInteractionBracket::FRigHierarchyInteractionBracket(URigHierarchy * InHierarchy)
```

AST · строки 5653–5658

```
5654 Инициализирует — : Hierarchy(InHierarchy)
5656 Вызывает check(Hierarchy)
5657 Вызывает Hierarchy->Notify(ERigHierarchyNotification::InteractionBracketOpened, {})
```

<a id="sym-40106"></a>

## FRigHierarchyInteractionBracket::~FRigHierarchyInteractionBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5660 · function

```
FRigHierarchyInteractionBracket::~FRigHierarchyInteractionBracket()
```

Передаёт управление Hierarchy->Notify с аргументами ERigHierarchyNotification::InteractionBracketClosed, {}. Сам вызов записан как отдельная инструкция.

AST · строки 5660–5663

```
5662 Вызывает Hierarchy->Notify(ERigHierarchyNotification::InteractionBracketClosed, {})
```

<a id="sym-40107"></a>

## FRigHierarchyEnableControllerBracket::FRigHierarchyEnableControllerBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5673 · function

```
FRigHierarchyEnableControllerBracket::FRigHierarchyEnableControllerBracket(URigHierarchy * InHierarchy,bool bEnable)
```

AST · строки 5673–5676

```
5674 Инициализирует — : GuardIsControllerAvailable(InHierarchy->bIsControllerAvailable, bEnable)
5675 Пустое тело функции.
```

<a id="sym-40108"></a>

## FRigHierarchyExecuteContextBracket::FRigHierarchyExecuteContextBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5697 · function

```
FRigHierarchyExecuteContextBracket::FRigHierarchyExecuteContextBracket(URigHierarchy * InHierarchy,const FRigVMExtendedExecuteContext * InContext)
```

AST · строки 5697–5703

```
5698 Инициализирует — : Hierarchy(InHierarchy) , PreviousContext(InHierarchy->ExecuteContext)
5701 Вызывает Hierarchy->ExecuteContextLock.Lock()
5702 Записывает в Hierarchy->ExecuteContext значение InContext
```

<a id="sym-40109"></a>

## FRigHierarchyExecuteContextBracket::~FRigHierarchyExecuteContextBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5705 · function

```
FRigHierarchyExecuteContextBracket::~FRigHierarchyExecuteContextBracket()
```

AST · строки 5705–5710

```
5707 Записывает в Hierarchy->ExecuteContext значение PreviousContext
5708 Вызывает Hierarchy->SendQueuedNotifications()
5709 Вызывает Hierarchy->ExecuteContextLock.Unlock()
```

<a id="sym-40110"></a>

## FRigHierarchyValidityBracket::FRigHierarchyValidityBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5723 · function

```
FRigHierarchyValidityBracket::FRigHierarchyValidityBracket(URigHierarchy * InHierarchy)
```

AST · строки 5723–5733

```
5724 Инициализирует — : bPreviousValue(false) , HierarchyPtr()
5727 Если (InHierarchy)
5729   Записывает в bPreviousValue значение InHierarchy->bEnableCacheValidityCheck
5730   Записывает в InHierarchy->bEnableCacheValidityCheck значение false
5731   Записывает в HierarchyPtr значение InHierarchy
```

<a id="sym-40111"></a>

## FRigHierarchyValidityBracket::~FRigHierarchyValidityBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5735 · function

```
FRigHierarchyValidityBracket::~FRigHierarchyValidityBracket()
```

AST · строки 5735–5743

```
5737 Если (HierarchyPtr.IsValid())
5739   Объявляет — URigHierarchy* Hierarchy = HierarchyPtr.Get();
5740   Записывает в Hierarchy->bEnableCacheValidityCheck значение bPreviousValue
5741   Вызывает Hierarchy->EnsureCacheValidity()
```

<a id="sym-40112"></a>

## FRigHierarchyGlobalValidityBracket::FRigHierarchyGlobalValidityBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5754 · function

```
FRigHierarchyGlobalValidityBracket::FRigHierarchyGlobalValidityBracket(bool bEnable=true)
```

AST · строки 5754–5758

```
5755 Инициализирует — : bPreviousValue(URigHierarchy::bEnableValidityCheckbyDefault)
5757 Записывает в URigHierarchy::bEnableValidityCheckbyDefault значение true
```

<a id="sym-40113"></a>

## FRigHierarchyGlobalValidityBracket::~FRigHierarchyGlobalValidityBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5760 · function

```
FRigHierarchyGlobalValidityBracket::~FRigHierarchyGlobalValidityBracket()
```

Выполняет присваивание URigHierarchy::bEnableValidityCheckbyDefault из bPreviousValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5760–5763

```
5762 Записывает в URigHierarchy::bEnableValidityCheckbyDefault значение bPreviousValue
```

<a id="sym-40114"></a>

## FRigHierarchyRedirectorGuard::FRigHierarchyRedirectorGuard

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5773 · function

```
FRigHierarchyRedirectorGuard::FRigHierarchyRedirectorGuard(URigHierarchy * InHierarchy,FRigElementKeyRedirector & InRedirector)
```

AST · строки 5773–5776

```
5774 Инициализирует — : Guard(InHierarchy->ElementKeyRedirector, &InRedirector)
5775 Пустое тело функции.
```

<a id="sym-40115"></a>

## FRigHierarchyRedirectorGuard::FRigHierarchyRedirectorGuard

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5778 · prototype

```
FRigHierarchyRedirectorGuard::FRigHierarchyRedirectorGuard(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0037.md#sym-36043)

<a id="sym-40116"></a>

## URigHierarchy::GetControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5785 · function

```
FVector2D URigHierarchy::GetControlValue(FRigControlElement * InControlElement,ERigControlValueType InValueType) const
```

AST · строки 5785–5789

```
5787 Объявляет — const FVector3f Value = GetControlValue(InControlElement, InValueType).Get<FVector3f>();
5788 Возвращает FVector2D(Value.X, Value.Y)
```

<a id="sym-40117"></a>

## URigHierarchy::SetControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5792 · function

```
void URigHierarchy::SetControlValue(int32 InElementIndex,const FVector2D & InValue,ERigControlValueType InValueType,bool bSetupUndo)
```

AST · строки 5792–5795

```
5794 Возвращает SetControlValue(InElementIndex, FRigControlValue::Make<FVector3f>(FVector3f(InValue.X, InValue.Y, 0.f)), InValueType, bSetupUndo)
```

<a id="sym-40118"></a>

## FRigHierarchyListenerGuard::FRigHierarchyListenerGuard

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5802 · function

```
FRigHierarchyListenerGuard::FRigHierarchyListenerGuard(URigHierarchy * InHierarchy,bool bInEnableInitialChanges,bool bInEnableCurrentChanges,URigHierarchy * InListeningHierarchy=nullptr)
```

AST · строки 5802–5846

```
5807 Инициализирует — : Hierarchy(InHierarchy) , bEnableInitialChanges(bInEnableInitialChanges) , bEnableCurrentChanges(bInEnableCurrentChanges) , ListeningHierarchy(InListeningHierarchy)
5812 Вызывает check(Hierarchy)
5814 Если (ListeningHierarchy == nullptr)
5816   Вызывает InitialFlags.AddUninitialized(Hierarchy->ListeningHierarchies.Num())
5817   Вызывает CurrentFlags.AddUninitialized(Hierarchy->ListeningHierarchies.Num())
5819   Цикл — for(int32 Index = 0; Index < Hierarchy->ListeningHierarchies.Num(); Index++)
5821     Объявляет — URigHierarchy::FRigHierarchyListener& Listener = Hierarchy->ListeningHierarchies[Index];
5822     Записывает в InitialFlags[Index] значение Listener.bShouldReactToInitialChanges
5823     Записывает в CurrentFlags[Index] значение Listener.bShouldReactToCurrentChanges
5825     Записывает в Listener.bShouldReactToInitialChanges значение bInEnableInitialChanges
5826     Записывает в Listener.bShouldReactToCurrentChanges значение bInEnableCurrentChanges
5829 Иначе
5831   Цикл — for(int32 Index = 0; Index < Hierarchy->ListeningHierarchies.Num(); Index++)
5833     Объявляет — URigHierarchy::FRigHierarchyListener& Listener = Hierarchy->ListeningHierarchies[Index];
5835     Если (Listener.Hierarchy.Get() == ListeningHierarchy)
5837       Вызывает InitialFlags.Add(Listener.bShouldReactToInitialChanges)
5838       Вызывает CurrentFlags.Add(Listener.bShouldReactToCurrentChanges)
5840       Записывает в Listener.bShouldReactToInitialChanges значение bInEnableInitialChanges
5841       Записывает в Listener.bShouldReactToCurrentChanges значение bInEnableCurrentChanges
5842       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-40119"></a>

## FRigHierarchyListenerGuard::~FRigHierarchyListenerGuard

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5848 · function

```
FRigHierarchyListenerGuard::~FRigHierarchyListenerGuard()
```

AST · строки 5848–5879

```
5850 Если (ListeningHierarchy == nullptr)
5852   Вызывает check(Hierarchy->ListeningHierarchies.Num() == InitialFlags.Num())
5853   Вызывает check(Hierarchy->ListeningHierarchies.Num() == CurrentFlags.Num())
5855   Цикл — for(int32 Index = 0; Index < Hierarchy->ListeningHierarchies.Num(); Index++)
5857     Объявляет — URigHierarchy::FRigHierarchyListener& Listener = Hierarchy->ListeningHierarchies[Index];
5858     Записывает в Listener.bShouldReactToInitialChanges значение InitialFlags[Index]
5859     Записывает в Listener.bShouldReactToCurrentChanges значение CurrentFlags[Index]
5862 Иначе
5864   Цикл — for(int32 Index = 0; Index < Hierarchy->ListeningHierarchies.Num(); Index++)
5866     Объявляет — URigHierarchy::FRigHierarchyListener& Listener = Hierarchy->ListeningHierarchies[Index];
5868     Если (Listener.Hierarchy.Get() == ListeningHierarchy)
5870       Вызывает check(InitialFlags.Num() == 1)
5871       Вызывает check(CurrentFlags.Num() == 1)
5873       Записывает в Listener.bShouldReactToInitialChanges значение InitialFlags[0]
5874       Записывает в Listener.bShouldReactToCurrentChanges значение CurrentFlags[0]
5875       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-40120"></a>

## IRigHierarchyProvider::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5905 · prototype

```
URigHierarchy * IRigHierarchyProvider::GetHierarchy() const
```

Явное объявление · строки 5905–5905

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-40121"></a>

## FRigHierarchyMemoryWriter::FRigHierarchyMemoryWriter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5911 · prototype

```
FRigHierarchyMemoryWriter::FRigHierarchyMemoryWriter()
```

Явное объявление · строки 5911–5911

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-40122"></a>

## FRigHierarchyMemoryWriter::FRigHierarchyMemoryWriter

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5912 · prototype

```
FRigHierarchyMemoryWriter::FRigHierarchyMemoryWriter(TArray<uint8> & InOutBuffer,TArray<FName> & InOutNames,bool bIsPersistent=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36044)

<a id="sym-40123"></a>

## FRigHierarchyMemoryWriter::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5914 · prototype

```
FArchive & FRigHierarchyMemoryWriter::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-0037.md#sym-36045)

<a id="sym-40124"></a>

## FRigHierarchyMemoryWriter::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5915 · prototype

```
FArchive & FRigHierarchyMemoryWriter::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-0037.md#sym-36046)

<a id="sym-40125"></a>

## FRigHierarchyMemoryReader::FRigHierarchyMemoryReader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5925 · prototype

```
FRigHierarchyMemoryReader::FRigHierarchyMemoryReader()
```

Явное объявление · строки 5925–5925

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-40126"></a>

## FRigHierarchyMemoryReader::FRigHierarchyMemoryReader

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5926 · prototype

```
FRigHierarchyMemoryReader::FRigHierarchyMemoryReader(TArray<uint8> & InOutBuffer,TArray<FName> & InOutNames,bool bIsPersistent=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36047)

<a id="sym-40127"></a>

## FRigHierarchyMemoryReader::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5928 · prototype

```
FArchive & FRigHierarchyMemoryReader::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-0037.md#sym-36048)

<a id="sym-40128"></a>

## FRigHierarchyMemoryReader::operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5929 · prototype

```
FArchive & FRigHierarchyMemoryReader::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-0037.md#sym-36049)

<a id="sym-40129"></a>

## FRigHierarchyNameSpaceWarningBracket::FRigHierarchyNameSpaceWarningBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchy.h, строка 5937 · function

```
FRigHierarchyNameSpaceWarningBracket::FRigHierarchyNameSpaceWarningBracket(URigHierarchy * InHierarchy)
```

AST · строки 5937–5940

```
5938 Инициализирует — : TGuardValue<bool>(InHierarchy->bSuspendNameSpaceKeyWarnings, true)
5939 Пустое тело функции.
```

<a id="sym-40130"></a>

## FCachedRigElement::FCachedRigElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 23 · function

```
FCachedRigElement::FCachedRigElement()
```

AST · строки 23–28

```
24 Инициализирует — : Key() , Index(UINT16_MAX) , ContainerVersion(INDEX_NONE) , Element(nullptr)
28 Пустое тело функции.
```

<a id="sym-40131"></a>

## FCachedRigElement::FCachedRigElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 30 · function

```
FCachedRigElement::FCachedRigElement(const FRigElementKey & InKey,const URigHierarchy * InHierarchy,bool bForceStoreKey=false)
```

AST · строки 30–41

```
31 Инициализирует — : Key() , Index(UINT16_MAX) , ContainerVersion(INDEX_NONE) , Element(nullptr)
36 Вызывает UpdateCache(InKey, InHierarchy)
37 Если (bForceStoreKey)
39   Записывает в Key значение InKey
```

<a id="sym-40132"></a>

## FCachedRigElement::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 43 · function

```
bool FCachedRigElement::IsValid() const
```

AST · строки 43–46

```
45 Возвращает GetIndex() != INDEX_NONE && Key.IsValid()
```

<a id="sym-40133"></a>

## FCachedRigElement::Invalidate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 48 · function

```
void FCachedRigElement::Invalidate()
```

AST · строки 48–53

```
50 Записывает в Index значение UINT16_MAX
51 Записывает в ContainerVersion значение INDEX_NONE
52 Записывает в Element значение nullptr
```

<a id="sym-40134"></a>

## FCachedRigElement::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 55 · function

```
void FCachedRigElement::Reset()
```

AST · строки 55–61

```
57 Записывает в Key значение FRigElementKey()
58 Записывает в Index значение UINT16_MAX
59 Записывает в ContainerVersion значение INDEX_NONE
60 Записывает в Element значение nullptr
```

<a id="sym-40135"></a>

## FCachedRigElement::operator bool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 63 · function

```
FCachedRigElement::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–66

```
65 Возвращает IsValid()
```

<a id="sym-40136"></a>

## FCachedRigElement::operator int32

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 68 · function

```
FCachedRigElement::operator int32() const
```

Возвращает результат GetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–71

```
70 Возвращает GetIndex()
```

<a id="sym-40137"></a>

## FCachedRigElement::operator FRigElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 73 · function

```
FCachedRigElement::operator FRigElementKey() const
```

Границы Ctags · строки 73–76

```
75 Возвращает Key
```

<a id="sym-40138"></a>

## FCachedRigElement::GetIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 78 · function

```
int32 FCachedRigElement::GetIndex() const
```

AST · строки 78–85

```
80 Если (Index == UINT16_MAX)
82   Возвращает INDEX_NONE
84 Возвращает (int32)Index
```

<a id="sym-40139"></a>

## FCachedRigElement::GetKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 87 · function

```
const FRigElementKey & FCachedRigElement::GetKey() const
```

Границы Ctags · строки 87–90

```
89 Возвращает Key
```

<a id="sym-40140"></a>

## FCachedRigElement::GetResolvedKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 92 · prototype

```
UE_API const FRigElementKey & FCachedRigElement::GetResolvedKey() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36050)

<a id="sym-40141"></a>

## FCachedRigElement::GetElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 94 · function

```
const FRigBaseElement * FCachedRigElement::GetElement() const
```

AST · строки 94–97

```
96 Возвращает Element
```

<a id="sym-40142"></a>

## FCachedRigElement::GetElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 99 · function

```
const FRigBaseElement * FCachedRigElement::GetElement(const URigHierarchy * InHierarchy)
```

AST · строки 99–106

```
101 Если (UpdateCache(InHierarchy))
103   Возвращает Element
105 Возвращает nullptr
```

<a id="sym-40143"></a>

## FCachedRigElement::UpdateCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 108 · prototype

```
UE_API bool FCachedRigElement::UpdateCache(const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36051)

<a id="sym-40144"></a>

## FCachedRigElement::UpdateCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 110 · prototype

```
UE_API bool FCachedRigElement::UpdateCache(const FRigElementKey & InKey,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36052)

<a id="sym-40145"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 112 · function

```
uint32 GetTypeHash(const FCachedRigElement & Cache)
```

AST · строки 112–115

```
114 Возвращает GetTypeHash(Cache.Key) * 13 + (uint32)Cache.Index
```

<a id="sym-40146"></a>

## FCachedRigElement::IsIdentical

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 117 · prototype

```
UE_API bool FCachedRigElement::IsIdentical(const FRigElementKey & InKey,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36053)

<a id="sym-40147"></a>

## FCachedRigElement::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 119 · function

```
bool FCachedRigElement::operator ==(const FCachedRigElement & Other) const
```

AST · строки 119–122

```
121 Возвращает Index == Other.Index && Key == Other.Key
```

<a id="sym-40148"></a>

## FCachedRigElement::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 124 · function

```
bool FCachedRigElement::operator !=(const FCachedRigElement & Other) const
```

AST · строки 124–127

```
126 Возвращает Index != Other.Index || Key != Other.Key
```

<a id="sym-40149"></a>

## FCachedRigElement::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 129 · function

```
bool FCachedRigElement::operator ==(const FRigElementKey & Other) const
```

Результат определяет оператор == для левого операнда Key и правого операнда Other.

AST · строки 129–132

```
131 Возвращает Key == Other
```

<a id="sym-40150"></a>

## FCachedRigElement::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 134 · function

```
bool FCachedRigElement::operator !=(const FRigElementKey & Other) const
```

Результат определяет оператор != для левого операнда Key и правого операнда Other.

AST · строки 134–137

```
136 Возвращает Key != Other
```

<a id="sym-40151"></a>

## FCachedRigElement::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 139 · function

```
bool FCachedRigElement::operator ==(const int32 & Other) const
```

AST · строки 139–142

```
141 Возвращает GetIndex() == Other
```

<a id="sym-40152"></a>

## FCachedRigElement::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 144 · function

```
bool FCachedRigElement::operator !=(const int32 & Other) const
```

AST · строки 144–147

```
146 Возвращает GetIndex() != Other
```

<a id="sym-40153"></a>

## FCachedRigElement::operator <

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 149 · function

```
bool FCachedRigElement::operator <(const FCachedRigElement & Other) const
```

AST · строки 149–156

```
151 Если (Key < Other.Key)
153   Возвращает true
155 Возвращает Index < Other.Index
```

<a id="sym-40154"></a>

## FCachedRigElement::operator >

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 158 · function

```
bool FCachedRigElement::operator >(const FCachedRigElement & Other) const
```

AST · строки 158–165

```
160 Если (Key > Other.Key)
162   Возвращает true
164 Возвращает Index > Other.Index
```

<a id="sym-40155"></a>

## FCachedRigElement::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 169 · prototype

```
UE_API void FCachedRigElement::Set(const FRigBaseElement * InElement,int32 InTopologyHashVersion=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0037.md#sym-36054)

<a id="sym-40156"></a>

## FCachedRigComponent::FCachedRigComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 192 · function

```
FCachedRigComponent::FCachedRigComponent()
```

AST · строки 192–197

```
193 Инициализирует — : CachedElement() , Name(NAME_None) , Index(UINT16_MAX) , Component(nullptr)
197 Пустое тело функции.
```

<a id="sym-40157"></a>

## FCachedRigComponent::FCachedRigComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 199 · function

```
FCachedRigComponent::FCachedRigComponent(const FRigElementKey & InKey,const FName & InName,const URigHierarchy * InHierarchy,bool bForceStoreName=false)
```

AST · строки 199–210

```
200 Инициализирует — : CachedElement(InKey, InHierarchy, bForceStoreName) , Name(NAME_None) , Index(UINT16_MAX) , Component(nullptr)
205 Вызывает UpdateCache(InKey, InName, InHierarchy)
206 Если (bForceStoreName)
208   Записывает в Name значение InName
```

<a id="sym-40158"></a>

## FCachedRigComponent::FCachedRigComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 212 · function

```
FCachedRigComponent::FCachedRigComponent(const FRigComponentKey & InKey,const URigHierarchy * InHierarchy,bool bForceStoreName=false)
```

AST · строки 212–223

```
213 Инициализирует — : CachedElement(InKey.ElementKey, InHierarchy, bForceStoreName) , Name(NAME_None) , Index(UINT16_MAX) , Component(nullptr)
218 Вызывает UpdateCache(InKey, InHierarchy)
219 Если (bForceStoreName)
221   Записывает в Name значение InKey.Name
```

<a id="sym-40159"></a>

## FCachedRigComponent::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 225 · function

```
bool FCachedRigComponent::IsValid() const
```

AST · строки 225–228

```
227 Возвращает GetIndex() != INDEX_NONE && CachedElement.IsValid()
```

<a id="sym-40160"></a>

## FCachedRigComponent::Invalidate

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 230 · function

```
void FCachedRigComponent::Invalidate()
```

AST · строки 230–235

```
232 Вызывает CachedElement.Invalidate()
233 Записывает в Index значение UINT16_MAX
234 Записывает в Component значение nullptr
```

<a id="sym-40161"></a>

## FCachedRigComponent::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 237 · function

```
void FCachedRigComponent::Reset()
```

AST · строки 237–243

```
239 Вызывает CachedElement.Reset()
240 Записывает в Index значение UINT16_MAX
241 Записывает в Name значение NAME_None
242 Записывает в Component значение nullptr
```

<a id="sym-40162"></a>

## FCachedRigComponent::operator bool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 245 · function

```
FCachedRigComponent::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 245–248

```
247 Возвращает IsValid()
```

<a id="sym-40163"></a>

## FCachedRigComponent::operator int32

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 250 · function

```
FCachedRigComponent::operator int32() const
```

Возвращает результат GetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 250–253

```
252 Возвращает GetIndex()
```

<a id="sym-40164"></a>

## FCachedRigComponent::GetIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 255 · function

```
int32 FCachedRigComponent::GetIndex() const
```

AST · строки 255–262

```
257 Если (Index == UINT16_MAX)
259   Возвращает INDEX_NONE
261 Возвращает (int32)Index
```

<a id="sym-40165"></a>

## FCachedRigComponent::GetElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 264 · function

```
const FRigElementKey & FCachedRigComponent::GetElementKey() const
```

Возвращает результат CachedElement.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–267

```
266 Возвращает CachedElement.GetKey()
```

<a id="sym-40166"></a>

## FCachedRigComponent::GetResolvedElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 269 · prototype

```
UE_API const FRigElementKey & FCachedRigComponent::GetResolvedElementKey() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36055)

<a id="sym-40167"></a>

## FCachedRigComponent::GetComponentKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 271 · function

```
FRigComponentKey FCachedRigComponent::GetComponentKey() const
```

AST · строки 271–274

```
273 Возвращает FRigComponentKey(GetElementKey(), GetName())
```

<a id="sym-40168"></a>

## FCachedRigComponent::GetResolvedComponentKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 276 · function

```
FRigComponentKey FCachedRigComponent::GetResolvedComponentKey() const
```

AST · строки 276–279

```
278 Возвращает FRigComponentKey(GetResolvedElementKey(), GetName())
```

<a id="sym-40169"></a>

## FCachedRigComponent::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 281 · function

```
const FName & FCachedRigComponent::GetName() const
```

Границы Ctags · строки 281–284

```
283 Возвращает Name
```

<a id="sym-40170"></a>

## FCachedRigComponent::GetElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 286 · function

```
const FRigBaseElement * FCachedRigComponent::GetElement() const
```

Возвращает результат CachedElement.GetElement без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает CachedElement.GetElement()
```

<a id="sym-40171"></a>

## FCachedRigComponent::GetElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 291 · function

```
const FRigBaseElement * FCachedRigComponent::GetElement(const URigHierarchy * InHierarchy)
```

Возвращает результат CachedElement.GetElement с аргументами InHierarchy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает CachedElement.GetElement(InHierarchy)
```

<a id="sym-40172"></a>

## FCachedRigComponent::GetComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 296 · function

```
const FRigBaseComponent * FCachedRigComponent::GetComponent() const
```

AST · строки 296–299

```
298 Возвращает Component
```

<a id="sym-40173"></a>

## FCachedRigComponent::GetComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 301 · function

```
const FRigBaseComponent * FCachedRigComponent::GetComponent(const URigHierarchy * InHierarchy)
```

AST · строки 301–308

```
303 Если (UpdateCache(InHierarchy))
305   Возвращает Component
307 Возвращает nullptr
```

<a id="sym-40174"></a>

## FCachedRigComponent::UpdateCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 310 · prototype

```
UE_API bool FCachedRigComponent::UpdateCache(const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36056)

<a id="sym-40175"></a>

## FCachedRigComponent::UpdateCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 312 · prototype

```
UE_API bool FCachedRigComponent::UpdateCache(const FRigElementKey & InKey,const FName & InName,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36057)

<a id="sym-40176"></a>

## FCachedRigComponent::UpdateCache

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 314 · prototype

```
UE_API bool FCachedRigComponent::UpdateCache(const FRigComponentKey & InKey,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36058)

<a id="sym-40177"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 316 · function

```
uint32 GetTypeHash(const FCachedRigComponent & CachedComponent)
```

AST · строки 316–319

```
318 Возвращает GetTypeHash(CachedComponent.CachedElement) * 17 + (uint32)CachedComponent.Index
```

<a id="sym-40178"></a>

## FCachedRigComponent::IsIdentical

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 321 · prototype

```
UE_API bool FCachedRigComponent::IsIdentical(const FRigElementKey & InKey,const FName & InName,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36059)

<a id="sym-40179"></a>

## FCachedRigComponent::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 323 · function

```
bool FCachedRigComponent::operator ==(const FCachedRigComponent & Other) const
```

AST · строки 323–326

```
325 Возвращает Index == Other.Index && CachedElement == Other.CachedElement
```

<a id="sym-40180"></a>

## FCachedRigComponent::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 328 · function

```
bool FCachedRigComponent::operator !=(const FCachedRigComponent & Other) const
```

AST · строки 328–331

```
330 Возвращает Index != Other.Index || CachedElement != Other.CachedElement
```

<a id="sym-40181"></a>

## FCachedRigComponent::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 333 · function

```
bool FCachedRigComponent::operator ==(const int32 & Other) const
```

AST · строки 333–336

```
335 Возвращает GetIndex() == Other
```

<a id="sym-40182"></a>

## FCachedRigComponent::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 338 · function

```
bool FCachedRigComponent::operator !=(const int32 & Other) const
```

AST · строки 338–341

```
340 Возвращает GetIndex() != Other
```

<a id="sym-40183"></a>

## FCachedRigComponent::operator <

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 343 · function

```
bool FCachedRigComponent::operator <(const FCachedRigComponent & Other) const
```

AST · строки 343–350

```
345 Если (CachedElement < Other.CachedElement)
347   Возвращает true
349 Возвращает Index < Other.Index
```

<a id="sym-40184"></a>

## FCachedRigComponent::operator >

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 352 · function

```
bool FCachedRigComponent::operator >(const FCachedRigComponent & Other) const
```

AST · строки 352–359

```
354 Если (CachedElement > Other.CachedElement)
356   Возвращает true
358 Возвращает Index > Other.Index
```

<a id="sym-40185"></a>

## FRigElementKeyRedirector::FRigElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 379 · function

```
FRigElementKeyRedirector::FRigElementKeyRedirector()
```

AST · строки 379–382

```
380 Инициализирует — : InternalKeyToExternalKey() , Hash(UINT32_MAX)
382 Пустое тело функции.
```

<a id="sym-40186"></a>

## FRigElementKeyRedirector::FRigElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 391 · prototype

```
UE_API FRigElementKeyRedirector::FRigElementKeyRedirector(const FKeyMap & InMap,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36060)

<a id="sym-40187"></a>

## FRigElementKeyRedirector::FRigElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 392 · prototype

```
UE_API FRigElementKeyRedirector::FRigElementKeyRedirector(const TMap<FRigElementKey,FRigElementKeyCollection> & InMap,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36061)

<a id="sym-40188"></a>

## FRigElementKeyRedirector::FRigElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 393 · prototype

```
UE_API FRigElementKeyRedirector::FRigElementKeyRedirector(const FRigElementKeyRedirector & InOther,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36062)

<a id="sym-40189"></a>

## FRigElementKeyRedirector::FRigElementKeyRedirector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 394 · prototype

```
UE_API FRigElementKeyRedirector::FRigElementKeyRedirector(const FModularRigConnections & InOther,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36063)

<a id="sym-40190"></a>

## FRigElementKeyRedirector::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 396 · function

```
bool FRigElementKeyRedirector::Contains(const FRigElementKey & InKey) const
```

Возвращает результат InternalKeyToExternalKey.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает InternalKeyToExternalKey.Contains(InKey)
```

<a id="sym-40191"></a>

## FRigElementKeyRedirector::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 397 · function

```
const FCachedKeyArray * FRigElementKeyRedirector::Find(const FRigElementKey & InKey) const
```

Возвращает результат InternalKeyToExternalKey.Find с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–397

```
397 Возвращает InternalKeyToExternalKey.Find(InKey)
```

<a id="sym-40192"></a>

## FRigElementKeyRedirector::FindExternalKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 398 · function

```
const FKeyArray * FRigElementKeyRedirector::FindExternalKey(const FRigElementKey & InKey) const
```

Возвращает результат ExternalKeys.Find с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–398

```
398 Возвращает ExternalKeys.Find(InKey)
```

<a id="sym-40193"></a>

## FRigElementKeyRedirector::Find

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 399 · function

```
FCachedKeyArray * FRigElementKeyRedirector::Find(const FRigElementKey & InKey)
```

Возвращает результат InternalKeyToExternalKey.Find с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–399

```
399 Возвращает InternalKeyToExternalKey.Find(InKey)
```

<a id="sym-40194"></a>

## FRigElementKeyRedirector::FindReverse

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 400 · prototype

```
UE_API const FRigElementKey * FRigElementKeyRedirector::FindReverse(const FRigElementKey & InKey) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36064)

<a id="sym-40195"></a>

## FRigElementKeyRedirector::GetHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 401 · function

```
uint32 FRigElementKeyRedirector::GetHash() const
```

AST · строки 401–401

```
401 Возвращает Hash
```

<a id="sym-40196"></a>

## FRigElementKeyRedirector::Convert

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 403 · prototype

```
UE_API FKeyArray FRigElementKeyRedirector::Convert(const FCachedKeyArray & InCachedKeys)
```

[Разбор связанной реализации](symbols-0037.md#sym-36066)

<a id="sym-40197"></a>

## FRigElementKeyRedirector::Convert

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 404 · prototype

```
UE_API FKeyArray FRigElementKeyRedirector::Convert(const TArray<FRigElementKey> & InKeys)
```

[Разбор связанной реализации](symbols-0037.md#sym-36067)

<a id="sym-40198"></a>

## FRigElementKeyRedirector::Convert

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 405 · prototype

```
UE_API FCachedKeyArray FRigElementKeyRedirector::Convert(const FKeyArray & InKeys,const URigHierarchy * InHierarchy,bool bForceStoreKey=false,bool bOnlyValidItems=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36068)

<a id="sym-40199"></a>

## FRigElementKeyRedirector::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 409 · prototype

```
UE_API void FRigElementKeyRedirector::Add(const FRigElementKey & InSource,const FKeyArray & InTargets,const URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36065)

<a id="sym-40200"></a>

## FRigElementKeyRedirector::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyCache.h, строка 412 · function

```
bool FRigElementKeyRedirector::IsValid(const T & InKeys)
```

AST · строки 412–426

```
414 Если (InKeys.IsEmpty())
416   Возвращает false
418 Перебор — for(const FRigElementKey& Key : InKeys)
420   Если (!Key.IsValid())
422     Возвращает false
425 Возвращает true
```

<a id="sym-40201"></a>

## FRigComponentState::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 48 · prototype

```
UE_API bool FRigComponentState::IsValid() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36069)

<a id="sym-40202"></a>

## FRigComponentState::GetComponentStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 49 · prototype

```
UE_API const UScriptStruct * FRigComponentState::GetComponentStruct() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36070)

<a id="sym-40203"></a>

## FRigComponentState::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 51 · prototype

```
UE_API bool FRigComponentState::operator ==(const FRigComponentState & InOther) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36071)

<a id="sym-40204"></a>

## FRigBaseComponent::FRigBaseComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 69 · prototype

```
FRigBaseComponent::FRigBaseComponent()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40205"></a>

## FRigBaseComponent::~FRigBaseComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 70 · prototype

```
UE_API FRigBaseComponent::~FRigBaseComponent()
```

[Разбор связанной реализации](symbols-0037.md#sym-36072)

<a id="sym-40206"></a>

## FRigBaseComponent::FRigBaseComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 72 · function

```
FRigBaseComponent::FRigBaseComponent(const FRigBaseComponent & InOther)
```

AST · строки 72–75

```
74 Записывает в *this значение InOther
```

<a id="sym-40207"></a>

## FRigBaseComponent::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 77 · function

```
FRigBaseComponent & FRigBaseComponent::operator =(const FRigBaseComponent & InOther)
```

Границы Ctags · строки 77–88

```
80 Записывает в Key значение InOther.Key
81 Вызывает CachedNameString.Reset()
82 Записывает в IndexInElement значение InOther.IndexInElement
83 Записывает в IndexInHierarchy значение InOther.IndexInHierarchy
84 Записывает в CreatedAtInstructionIndex значение InOther.CreatedAtInstructionIndex
85 Записывает в SpawnIndex значение InOther.SpawnIndex
86 Записывает в bSelected значение InOther.bSelected
87 Возвращает *this
```

<a id="sym-40208"></a>

## FRigBaseComponent::GetDefaultComponentName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 91 · prototype

```
UE_API FName FRigBaseComponent::GetDefaultComponentName() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36073)

Комментарий исходника

```
returns the default name to use when instantiating the component.
```

<a id="sym-40209"></a>

## FRigBaseComponent::CanBeRenamed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 94 · function

```
bool FRigBaseComponent::CanBeRenamed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-40210"></a>

## FRigBaseComponent::IsSingleton

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 97 · function

```
bool FRigBaseComponent::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-40211"></a>

## FRigBaseComponent::CanBeAddedTo

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 102 · function

```
bool FRigBaseComponent::CanBeAddedTo(const FRigElementKey & InElementKey,const URigHierarchy * InHierarchy,FString * OutFailureReason=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-40212"></a>

## FRigBaseComponent::OnAddedToHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 105 · function

```
void FRigBaseComponent::OnAddedToHierarchy(URigHierarchy * InHierarchy,URigHierarchyController * InController)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-40213"></a>

## FRigBaseComponent::GetIconForUI

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 108 · prototype

```
UE_API const FSlateIcon & FRigBaseComponent::GetIconForUI() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36074)

Комментарий исходника

```
return the icon to use for this component in the UI
```

<a id="sym-40214"></a>

## FRigBaseComponent::GetColorForUI

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 111 · prototype

```
UE_API FSlateColor FRigBaseComponent::GetColorForUI() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36075)

Комментарий исходника

```
returns the color to use for this component in the UI
```

<a id="sym-40215"></a>

## FRigBaseComponent::OnRigHierarchyKeyChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 114 · function

```
void FRigBaseComponent::OnRigHierarchyKeyChanged(const FRigHierarchyKey & InOldKey,const FRigHierarchyKey & InNewKey)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-40216"></a>

## FRigBaseComponent::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 118 · function

```
bool FRigBaseComponent::IsClassOf(const FRigBaseComponent * InComponent)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–121

```
120 Возвращает true
```

<a id="sym-40217"></a>

## FRigBaseComponent::GetScriptStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 137 · function

```
UScriptStruct * FRigBaseComponent::GetScriptStruct() const
```

Возвращает результат FRigBaseComponent::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает FRigBaseComponent::StaticStruct()
```

<a id="sym-40218"></a>

## FRigBaseComponent::GetAllComponentScriptStructs

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 139 · prototype

```
UE_API TArray<UScriptStruct * > FRigBaseComponent::GetAllComponentScriptStructs(bool bSorted=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36076)

<a id="sym-40219"></a>

## FRigBaseComponent::GetKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 141 · function

```
const FRigComponentKey & FRigBaseComponent::GetKey() const
```

Границы Ctags · строки 141–141

```
141 Возвращает Key
```

<a id="sym-40220"></a>

## FRigBaseComponent::GetFName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 142 · function

```
const FName & FRigBaseComponent::GetFName() const
```

Границы Ctags · строки 142–142

```
142 Возвращает Key.Name
```

<a id="sym-40221"></a>

## FRigBaseComponent::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 143 · function

```
const FString & FRigBaseComponent::GetName() const
```

Границы Ctags · строки 143–150

```
145 Если (CachedNameString.IsEmpty() && !Key.Name.IsNone())
147   Записывает в CachedNameString значение Key.Name.ToString()
149 Возвращает CachedNameString
```

<a id="sym-40222"></a>

## FRigBaseComponent::IsTopLevel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 151 · function

```
bool FRigBaseComponent::IsTopLevel() const
```

Возвращает результат Key.IsTopLevel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает Key.IsTopLevel()
```

<a id="sym-40223"></a>

## FRigBaseComponent::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 156 · function

```
const FName & FRigBaseComponent::GetDisplayName() const
```

Возвращает результат GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 156–156

```
156 Возвращает GetFName()
```

<a id="sym-40224"></a>

## FRigBaseComponent::GetIndexInElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 157 · function

```
int32 FRigBaseComponent::GetIndexInElement() const
```

AST · строки 157–157

```
157 Возвращает IndexInElement
```

<a id="sym-40225"></a>

## FRigBaseComponent::GetIndexInHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 158 · function

```
int32 FRigBaseComponent::GetIndexInHierarchy() const
```

AST · строки 158–158

```
158 Возвращает IndexInHierarchy
```

<a id="sym-40226"></a>

## FRigBaseComponent::IsSelected

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 159 · function

```
bool FRigBaseComponent::IsSelected() const
```

AST · строки 159–159

```
159 Возвращает bSelected
```

<a id="sym-40227"></a>

## FRigBaseComponent::GetCreatedAtInstructionIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 160 · function

```
int32 FRigBaseComponent::GetCreatedAtInstructionIndex() const
```

AST · строки 160–160

```
160 Возвращает CreatedAtInstructionIndex
```

<a id="sym-40228"></a>

## FRigBaseComponent::GetSpawnIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 161 · function

```
int32 FRigBaseComponent::GetSpawnIndex() const
```

AST · строки 161–161

```
161 Возвращает SpawnIndex
```

<a id="sym-40229"></a>

## FRigBaseComponent::IsProcedural

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 162 · function

```
bool FRigBaseComponent::IsProcedural() const
```

Результат определяет оператор != для левого операнда CreatedAtInstructionIndex и правого операнда INDEX_NONE.

AST · строки 162–162

```
162 Возвращает CreatedAtInstructionIndex != INDEX_NONE
```

<a id="sym-40230"></a>

## FRigBaseComponent::GetElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 163 · function

```
const FRigElementKey & FRigBaseComponent::GetElementKey() const
```

Границы Ctags · строки 163–163

```
163 Возвращает Key.ElementKey
```

<a id="sym-40231"></a>

## FRigBaseComponent::GetElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 164 · function

```
const FRigBaseElement * FRigBaseComponent::GetElement() const
```

AST · строки 164–164

```
164 Возвращает Element
```

<a id="sym-40232"></a>

## FRigBaseComponent::GetElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 165 · function

```
FRigBaseElement * FRigBaseComponent::GetElement()
```

AST · строки 165–165

```
165 Возвращает Element
```

<a id="sym-40233"></a>

## FRigBaseComponent::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 167 · prototype

```
UE_API bool FRigBaseComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36078)

<a id="sym-40234"></a>

## FRigBaseComponent::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 168 · prototype

```
UE_API void FRigBaseComponent::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36079)

<a id="sym-40235"></a>

## FRigBaseComponent::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 169 · prototype

```
UE_API void FRigBaseComponent::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36080)

<a id="sym-40236"></a>

## FRigBaseComponent::GetState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 171 · prototype

```
UE_API FRigComponentState FRigBaseComponent::GetState() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36081)

<a id="sym-40237"></a>

## FRigBaseComponent::SetState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 172 · prototype

```
UE_API bool FRigBaseComponent::SetState(const FRigComponentState & InState)
```

[Разбор связанной реализации](symbols-0037.md#sym-36082)

<a id="sym-40238"></a>

## FRigBaseComponent::GetContentAsText

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 174 · prototype

```
UE_API FString FRigBaseComponent::GetContentAsText() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36083)

<a id="sym-40239"></a>

## FRigBaseComponent::IsA

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 176 · function

```
bool FRigBaseComponent::IsA(const UScriptStruct * InScriptStruct) const
```

AST · строки 176–179

```
178 Возвращает GetScriptStruct()->IsChildOf(InScriptStruct)
```

<a id="sym-40240"></a>

## FRigBaseComponent::IsA

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 182 · function

```
bool FRigBaseComponent::IsA() const
```

Возвращает результат T::IsClassOf с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает T::IsClassOf(this)
```

<a id="sym-40241"></a>

## Cast

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 185 · function

```
const T * Cast(const FRigBaseComponent * InComponent)
```

AST · строки 185–195

```
187 Если (InComponent)
189   Если (InComponent->IsA<T>())
191     Возвращает static_cast<const T*>(InComponent)
194 Возвращает nullptr
```

<a id="sym-40242"></a>

## Cast

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 198 · function

```
T * Cast(FRigBaseComponent * InComponent)
```

AST · строки 198–208

```
200 Если (InComponent)
202   Если (InComponent->IsA<T>())
204     Возвращает static_cast<T*>(InComponent)
207 Возвращает nullptr
```

<a id="sym-40243"></a>

## CastChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 211 · function

```
const T * CastChecked(const FRigBaseComponent * InComponent)
```

AST · строки 211–216

```
213 Объявляет — const T* Component = Cast<T>(InComponent);
214 Вызывает check(Component)
215 Возвращает Component
```

<a id="sym-40244"></a>

## CastChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyComponents.h, строка 219 · function

```
T * CastChecked(FRigBaseComponent * InComponent)
```

AST · строки 219–224

```
221 Объявляет — T* Component = Cast<T>(InComponent);
222 Вызывает check(Component)
223 Возвращает Component
```

<a id="sym-40245"></a>

## FRigHierarchyContainer::FRigHierarchyContainer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyContainer.h, строка 28 · prototype

```
UE_API FRigHierarchyContainer::FRigHierarchyContainer()
```

[Разбор связанной реализации](symbols-0037.md#sym-36084)

<a id="sym-40246"></a>

## FRigHierarchyContainer::FRigHierarchyContainer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyContainer.h, строка 29 · prototype

```
UE_API FRigHierarchyContainer::FRigHierarchyContainer(const FRigHierarchyContainer & InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36085)

<a id="sym-40247"></a>

## FRigHierarchyContainer::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyContainer.h, строка 30 · prototype

```
UE_API FRigHierarchyContainer & FRigHierarchyContainer::operator =(const FRigHierarchyContainer & InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36086)

<a id="sym-40248"></a>

## FRigHierarchyContainer::ImportFromText

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyContainer.h, строка 46 · prototype

```
UE_API TArray<FRigElementKey> FRigHierarchyContainer::ImportFromText(const FRigHierarchyCopyPasteContent & InData)
```

[Разбор связанной реализации](symbols-0037.md#sym-36089)

<a id="sym-40249"></a>

## URigHierarchyController::URigHierarchyController

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 22 · function

```
URigHierarchyController::URigHierarchyController()
```

AST · строки 22–29

```
23 Инициализирует — : bReportWarningsAndErrors(true) , bSuspendAllNotifications(false) , bSuspendSelectionNotifications(false) , bSuspendPythonPrinting(false) , bSuspendParentCycleCheck(false) , CurrentInstructionIndex(INDEX_NONE)
29 Пустое тело функции.
```

<a id="sym-40250"></a>

## URigHierarchyController::~URigHierarchyController

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 31 · prototype

```
UE_API URigHierarchyController::~URigHierarchyController()
```

[Разбор связанной реализации](symbols-0037.md#sym-36092)

<a id="sym-40251"></a>

## URigHierarchyController::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 34 · prototype

```
UE_API void URigHierarchyController::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36093)

Комментарий исходника

```
UObject interface
```

<a id="sym-40252"></a>

## URigHierarchyController::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 38 · prototype

```
UE_API URigHierarchy * URigHierarchyController::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36094)

Комментарий исходника

```
Returns the hierarchy currently linked to this controller
```

<a id="sym-40253"></a>

## URigHierarchyController::SetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 42 · prototype

```
UE_API void URigHierarchyController::SetHierarchy(URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0037.md#sym-36095)

Комментарий исходника

```
Sets the hierarchy currently linked to this controller
```

<a id="sym-40254"></a>

## URigHierarchyController::SelectElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 53 · prototype

```
UE_API bool URigHierarchyController::SelectElement(FRigElementKey InKey,bool bSelect=true,bool bClearSelection=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36096)

Комментарий исходника

```
Selects or deselects an element in the hierarchy
@param InKey The key of the element to select
@param bSelect If set to false the element will be deselected
@param bClearSelection If this is true the selection will be cleared
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return Returns true if the selection was applied
```

<a id="sym-40255"></a>

## URigHierarchyController::DeselectElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 61 · function

```
bool URigHierarchyController::DeselectElement(FRigElementKey InKey)
```

Возвращает результат SelectElement с аргументами InKey, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает SelectElement(InKey, false)
```

<a id="sym-40256"></a>

## URigHierarchyController::SelectComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 75 · prototype

```
UE_API bool URigHierarchyController::SelectComponent(FRigComponentKey InKey,bool bSelect=true,bool bClearSelection=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36097)

Комментарий исходника

```
Selects or deselects a component in the hierarchy
@param InKey The key of the component to select
@param bSelect If set to false the component will be deselected
@param bClearSelection If this is true the selection will be cleared
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return Returns true if the selection was applied
```

<a id="sym-40257"></a>

## URigHierarchyController::DeselectComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 83 · function

```
bool URigHierarchyController::DeselectComponent(FRigComponentKey InKey)
```

Возвращает результат SelectComponent с аргументами InKey, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает SelectComponent(InKey, false)
```

<a id="sym-40258"></a>

## URigHierarchyController::SelectHierarchyKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 97 · prototype

```
UE_API bool URigHierarchyController::SelectHierarchyKey(FRigHierarchyKey InKey,bool bSelect=true,bool bClearSelection=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36098)

Комментарий исходника

```
Selects or deselects a component or an element in the hierarchy
@param InKey The key of the component or an element to select
@param bSelect If set to false the component or an element will be deselected
@param bClearSelection If this is true the selection will be cleared
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return Returns true if the selection was applied
```

<a id="sym-40259"></a>

## URigHierarchyController::DeselectHierarchyKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 106 · function

```
bool URigHierarchyController::DeselectHierarchyKey(FRigHierarchyKey InKey,bool bSetupUndo=false)
```

Возвращает результат SelectHierarchyKey с аргументами InKey, false, false, bSetupUndo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает SelectHierarchyKey(InKey, false, false, bSetupUndo)
```

<a id="sym-40260"></a>

## URigHierarchyController::SetSelection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 119 · prototype

```
UE_API bool URigHierarchyController::SetSelection(const TArray<FRigElementKey> & InKeys,bool bPrintPythonCommand=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36099)

Комментарий исходника

```
Sets the selection based on a list of element keys
@param InKeys The array of keys of the elements to select
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return Returns true if the selection was applied
```

<a id="sym-40261"></a>

## URigHierarchyController::SetComponentSelection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 128 · prototype

```
UE_API bool URigHierarchyController::SetComponentSelection(const TArray<FRigComponentKey> & InKeys,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36100)

Комментарий исходника

```
Sets the selection based on a list of component keys
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@param InKeys The array of keys of the component to select
@return Returns true if the selection was applied
```

<a id="sym-40262"></a>

## URigHierarchyController::SetHierarchySelection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 138 · prototype

```
UE_API bool URigHierarchyController::SetHierarchySelection(const TArray<FRigHierarchyKey> & InKeys,bool bPrintPythonCommand=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36101)

Комментарий исходника

```
Sets the selection based on a list of component keys
@param InKeys The array of keys of the component to select
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return Returns true if the selection was applied
```

<a id="sym-40263"></a>

## URigHierarchyController::ClearSelection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 146 · function

```
bool URigHierarchyController::ClearSelection(bool bSetupUndo=false)
```

AST · строки 146–149

```
148 Возвращает SetSelection(TArray<FRigElementKey>(), false, bSetupUndo)
```

<a id="sym-40264"></a>

## URigHierarchyController::AddBone

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 163 · prototype

```
UE_API FRigElementKey URigHierarchyController::AddBone(FName InName,FRigElementKey InParent,FTransform InTransform,bool bTransformInGlobal=true,ERigBoneType InBoneType=ERigBoneType::User,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36106)

Комментарий исходника

```
Adds a bone to the hierarchy
@param InName The suggested name of the new bone - will eventually be corrected by the namespace
@param InParent The (optional) parent of the new bone. If you don't need a parent, pass FRigElementKey()
@param InTransform The transform for the new bone - either in local or global space, based on bTransformInGlobal
@param bTransformInGlobal Set this to true if the Transform passed is expressed in global space, false for local space.
@param InBoneType The type of bone to add. This can be used to differentiate between imported bones and user defined bones.
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return The key for the newly created bone.
```

<a id="sym-40265"></a>

## URigHierarchyController::AddNull

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 176 · prototype

```
UE_API FRigElementKey URigHierarchyController::AddNull(FName InName,FRigElementKey InParent,FTransform InTransform,bool bTransformInGlobal=true,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36107)

Комментарий исходника

```
Adds a null to the hierarchy
@param InName The suggested name of the new null - will eventually be corrected by the namespace
@param InParent The (optional) parent of the new null. If you don't need a parent, pass FRigElementKey()
@param InTransform The transform for the new null - either in local or global null, based on bTransformInGlobal
@param bTransformInGlobal Set this to true if the Transform passed is expressed in global null, false for local null.
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return The key for the newly created null.
```

<a id="sym-40266"></a>

## URigHierarchyController::AddControl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 190 · prototype

```
UE_API FRigElementKey URigHierarchyController::AddControl(FName InName,FRigElementKey InParent,FRigControlSettings InSettings,FRigControlValue InValue,FTransform InOffsetTransform=FTransform::Identity,FTransform InShapeTransform=FTransform::Identity,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36108)

Комментарий исходника

```
Adds a control to the hierarchy
@param InName The suggested name of the new control - will eventually be corrected by the namespace
@param InParent The (optional) parent of the new control. If you don't need a parent, pass FRigElementKey()
@param InSettings All of the control's settings
@param InValue The value to use for the control
@param InOffsetTransform The transform to use for the offset
@param InShapeTransform The transform to use for the shape
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return The key for the newly created control.
```

<a id="sym-40267"></a>

## URigHierarchyController::AddControl_ForBlueprint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 211 · function

```
FRigElementKey URigHierarchyController::AddControl_ForBlueprint(FName InName,FRigElementKey InParent,FRigControlSettings InSettings,FRigControlValue InValue,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

Возвращает результат AddControl с аргументами InName, InParent, InSettings, InValue, FTransform::Identity, FTransform::Identity, bSetupUndo, bPrintPythonCommand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–221

```
220 Возвращает AddControl(InName, InParent, InSettings, InValue, FTransform::Identity, FTransform::Identity, bSetupUndo, bPrintPythonCommand)
```

<a id="sym-40268"></a>

## URigHierarchyController::AddAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 232 · prototype

```
UE_API FRigElementKey URigHierarchyController::AddAnimationChannel(FName InName,FRigElementKey InParentControl,FRigControlSettings InSettings,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36109)

Комментарий исходника

```
Adds a control to the hierarchy
@param InName The suggested name of the new animation channel - will eventually be corrected by the namespace
@param InParentControl The parent of the new animation channel.
@param InSettings All of the animation channel's settings
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return The key for the newly created animation channel.
```

<a id="sym-40269"></a>

## URigHierarchyController::AddAnimationChannel_ForBlueprint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 249 · function

```
FRigElementKey URigHierarchyController::AddAnimationChannel_ForBlueprint(FName InName,FRigElementKey InParentControl,FRigControlSettings InSettings,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

Возвращает результат AddAnimationChannel с аргументами InName, InParentControl, InSettings, bSetupUndo, bPrintPythonCommand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–258

```
257 Возвращает AddAnimationChannel(InName, InParentControl, InSettings, bSetupUndo, bPrintPythonCommand)
```

<a id="sym-40270"></a>

## URigHierarchyController::AddCurve

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 269 · prototype

```
UE_API FRigElementKey URigHierarchyController::AddCurve(FName InName,float InValue=0.f,bool bSetupUndo=true,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36110)

Комментарий исходника

```
Adds a curve to the hierarchy
@param InName The suggested name of the new curve - will eventually be corrected by the namespace
@param InValue The value to use for the curve
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return The key for the newly created curve.
```

<a id="sym-40271"></a>

## URigHierarchyController::AddReference

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 284 · prototype

```
UE_API FRigElementKey URigHierarchyController::AddReference(FName InName,FRigElementKey InParent,FRigReferenceGetWorldTransformDelegate InDelegate,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36111)

Комментарий исходника

```
Adds an reference to the hierarchy
@param InName The suggested name of the new reference - will eventually be corrected by the namespace
@param InParent The (optional) parent of the new reference. If you don't need a parent, pass FRigElementKey()
@param InDelegate The delegate to use to pull the local transform
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The key for the newly created reference.
```

<a id="sym-40272"></a>

## URigHierarchyController::AddConnector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 299 · prototype

```
UE_API FRigElementKey URigHierarchyController::AddConnector(FName InName,FRigConnectorSettings InSettings=FRigConnectorSettings (),bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36112)

Комментарий исходника

```
Adds a connector to the hierarchy
@param InName The suggested name of the new connector - will eventually be corrected by the namespace
@param InSettings All of the connector's settings
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return The key for the newly created bone.
```

<a id="sym-40273"></a>

## URigHierarchyController::AddSocket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 314 · prototype

```
UE_API FRigElementKey URigHierarchyController::AddSocket(FName InName,FRigElementKey InParent,FTransform InTransform,bool bTransformInGlobal=true,const FLinearColor & InColor=FLinearColor::White,const FString & InDescription=TEXT (""),bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36113)

Комментарий исходника

```
Adds a socket to the hierarchy
@param InName The suggested name of the new socket - will eventually be corrected by the namespace
@param InParent The (optional) parent of the new null. If you don't need a parent, pass FRigElementKey()
@param InTransform The transform for the new socket - either in local or global space, based on bTransformInGlobal
@param bTransformInGlobal Set this to true if the Transform passed is expressed in global space, false for local space.
@param InColor The color of the socket
@param InDescription The description of the socket
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return The key for the newly created bone.
```

<a id="sym-40274"></a>

## URigHierarchyController::AddDefaultRootSocket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 320 · prototype

```
UE_API FRigElementKey URigHierarchyController::AddDefaultRootSocket()
```

[Разбор связанной реализации](symbols-0037.md#sym-36114)

Комментарий исходника

```
Adds a socket to the first determined root bone the hierarchy
@return The key for the newly created bone (or an invalid key).
```

<a id="sym-40275"></a>

## URigHierarchyController::GetControlSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 327 · prototype

```
UE_API FRigControlSettings URigHierarchyController::GetControlSettings(FRigElementKey InKey) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36116)

Комментарий исходника

```
Returns the control settings of a given control
@param InKey The key of the control to receive the settings for
@return The settings of the given control
```

<a id="sym-40276"></a>

## URigHierarchyController::SetControlSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 336 · prototype

```
UE_API bool URigHierarchyController::SetControlSettings(FRigElementKey InKey,FRigControlSettings InSettings,bool bSetupUndo=false) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36117)

Комментарий исходника

```
Sets a control's settings given a control key
@param InKey The key of the control to set the settings for
@param InSettings The settings to set
@return Returns true if the settings have been set correctly
```

<a id="sym-40277"></a>

## URigHierarchyController::AddComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 349 · prototype

```
UE_API FRigComponentKey URigHierarchyController::AddComponent(UScriptStruct * InComponentStruct,FName InName,FRigElementKey InElement,FString InContent=TEXT (""),bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36118)

Комментарий исходника

```
Adds a component to the hierarchy
@param InComponentStruct The script struct of the component to add
@param InName The suggested name of the new component.
@param InElement The element the component will be added to.
@param InContent The (optional) serialized text default for the component
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return The name of the newly created component
```

<a id="sym-40278"></a>

## URigHierarchyController::RemoveComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 359 · prototype

```
UE_API bool URigHierarchyController::RemoveComponent(FRigComponentKey InComponent,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36119)

Комментарий исходника

```
Removes a component from the hierarchy
@param InComponent The component to remove
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return True if the component was removed successfully
```

<a id="sym-40279"></a>

## URigHierarchyController::RenameComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 371 · prototype

```
UE_API FRigComponentKey URigHierarchyController::RenameComponent(FRigComponentKey InComponent,FName InName,bool bSetupUndo=false,bool bPrintPythonCommand=false,bool bClearSelection=true)
```

[Разбор связанной реализации](symbols-0037.md#sym-36120)

Комментарий исходника

```
Renames an existing component in the hierarchy
@param InComponent The key of the component to rename
@param InName The new name to set for the component
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@param bClearSelection True if the selection should be cleared after a rename
@return Returns the new key used for the component
```

<a id="sym-40280"></a>

## URigHierarchyController::ReparentComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 381 · prototype

```
UE_API FRigComponentKey URigHierarchyController::ReparentComponent(FRigComponentKey InComponentKey,FRigElementKey InParentElementKey,bool bSetupUndo=false,bool bPrintPythonCommand=false,bool bClearSelection=true)
```

[Разбор связанной реализации](symbols-0037.md#sym-36121)

Комментарий исходника

```
Reparents an existing component in the hierarchy
@param InComponentKey The component key to reparent
@param InParentElementKey The new element key to reparent to
@param bClearSelection True if the selection should be cleared after a reparenting
@return Returns the new component key if successful or an invalid key if unsuccessful
```

<a id="sym-40281"></a>

## URigHierarchyController::SetComponentContent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 392 · prototype

```
UE_API bool URigHierarchyController::SetComponentContent(FRigComponentKey InComponent,const FString & InContent,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36122)

Комментарий исходника

```
Updates the content of a component in the hierarchy
@param InComponent The component to change the content for
@param InContent The serialized text default for the component
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return True if the component was updated correctly
```

<a id="sym-40282"></a>

## URigHierarchyController::SetComponentState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 401 · prototype

```
UE_API bool URigHierarchyController::SetComponentState(FRigComponentKey InComponent,const FRigComponentState & InState,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36123)

Комментарий исходника

```
Updates the state of a component in the hierarchy
@param InComponent The component to change the content for
@param InState The serialized state of the component
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return True if the component was updated correctly
```

<a id="sym-40283"></a>

## URigHierarchyController::ImportBones

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 413 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportBones(const FReferenceSkeleton & InSkeleton,const FName & InNameSpace,bool bReplaceExistingBones=true,bool bRemoveObsoleteBones=true,bool bSelectBones=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36125)

Комментарий исходника

```
Imports an existing skeleton to the hierarchy
@param InSkeleton The skeleton to import
@param InNameSpace The namespace to prefix the bone names with
@param bReplaceExistingBones If true existing bones will be removed
@param bRemoveObsoleteBones If true bones non-existent in the skeleton will be removed from the hierarchy
@param bSelectBones If true the bones will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40284"></a>

## URigHierarchyController::ImportBones

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 431 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportBones(USkeletalMesh * InSkeletalMesh,const FName & InNameSpace,bool bReplaceExistingBones=true,bool bRemoveObsoleteBones=true,bool bSelectBones=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36124)

Комментарий исходника

```
Imports an existing skeleton to the hierarchy, restricting the bone list to the ones that exist in the provided Skeletal Mesh
@param InSkeletalMesh The skeletal mesh asset to import
@param InNameSpace The namespace to prefix the bone names with
@param bReplaceExistingBones If true existing bones will be removed
@param bRemoveObsoleteBones If true bones non-existent in the skeleton will be removed from the hierarchy
@param bSelectBones If true the bones will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40285"></a>

## URigHierarchyController::ImportBones

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 449 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportBones(const TArray<FMeshBoneInfo> & BoneInfos,const TArray<FTransform> & BoneTransforms,const FName & InNameSpace,bool bReplaceExistingBones=true,bool bRemoveObsoleteBones=true,bool bSelectBones=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36126)

Комментарий исходника

```
Imports the provided bone list to the hierarchy
@param BoneInfos The array of MeshBoneInfos to use as source. Bones with name set to NAME_Mone are bones that have been excluded.
@param BoneTransforms The transforms to initialize the hierarchy elements
@param bReplaceExistingBones If true existing bones will be removed
@param bRemoveObsoleteBones If true bones non-existent in the skeleton will be removed from the hierarchy
@param bSelectBones If true the bones will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40286"></a>

## URigHierarchyController::ImportBones

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 470 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportBones(USkeleton * InSkeleton,FName InNameSpace=NAME_None,bool bReplaceExistingBones=true,bool bRemoveObsoleteBones=true,bool bSelectBones=false,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36128)

Комментарий исходника

```
Imports an existing skeleton to the hierarchy
@param InSkeleton The skeleton to import
@param InNameSpace The namespace to prefix the bone names with
@param bReplaceExistingBones If true existing bones will be removed
@param bRemoveObsoleteBones If true bones non-existent in the skeleton will be removed from the hierarchy
@param bSelectBones If true the bones will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return The keys of the imported elements
```

<a id="sym-40287"></a>

## URigHierarchyController::ImportBonesFromSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 490 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportBonesFromSkeletalMesh(USkeletalMesh * InSkeletalMesh,const FName & InNameSpace,bool bReplaceExistingBones=true,bool bRemoveObsoleteBones=true,bool bSelectBones=false,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36129)

Комментарий исходника

```
Imports an existing skeleton to the hierarchy, restricting the bone list to the ones that exist in the provided Skeletal Mesh
@param InSkeletalMesh The skeletal mesh asset to import
@param InNameSpace The namespace to prefix the bone names with
@param bReplaceExistingBones If true existing bones will be removed
@param bRemoveObsoleteBones If true bones non-existent in the skeleton will be removed from the hierarchy
@param bSelectBones If true the bones will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40288"></a>

## URigHierarchyController::ImportSocketsFromSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 510 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportSocketsFromSkeletalMesh(USkeletalMesh * InSkeletalMesh,const FName & InNameSpace,bool bReplaceExistingSockets=true,bool bRemoveObsoleteSockets=true,bool bSelectSockets=false,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36130)

Комментарий исходника

```
Imports the sockets from existing skeleton to the hierarchy as nulls
@param InSkeletalMesh The skeletal mesh asset to import
@param InNameSpace The namespace to prefix the socket names with
@param bReplaceExistingSockets If true existing sockets will be removed
@param bRemoveObsoleteSockets If true sockets non-existent in the skeleton will be removed from the hierarchy
@param bSelectSockets If true the sockets will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40289"></a>

## URigHierarchyController::ImportBonesFromAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 531 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportBonesFromAsset(FString InAssetPath,FName InNameSpace=NAME_None,bool bReplaceExistingBones=true,bool bRemoveObsoleteBones=true,bool bSelectBones=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36131)

Комментарий исходника

```
Imports an existing skeleton to the hierarchy
@param InAssetPath The path to the uasset to import from
@param InNameSpace The namespace to prefix the bone names with
@param bReplaceExistingBones If true existing bones will be removed
@param bRemoveObsoleteBones If true bones non-existent in the skeleton will be removed from the hierarchy
@param bSelectBones If true the bones will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40290"></a>

## URigHierarchyController::ImportCurves

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 547 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportCurves(UAnimCurveMetaData * InAnimCurvesMetadata,FName InNameSpace=NAME_None,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36137)

Комментарий исходника

```
Imports all curves from an anim curve metadata object to the hierarchy
@param InAnimCurvesMetadata The anim curve metadata object to import the curves from
@param InNameSpace The namespace to prefix the bone names with
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40291"></a>

## URigHierarchyController::ImportCurves

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 561 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportCurves(USkeleton * InSkeleton,FName InNameSpace=NAME_None,bool bSelectCurves=false,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36139)

Комментарий исходника

```
Imports all curves from a skeleton to the hierarchy
@param InSkeleton The skeleton to import the curves from
@param InNameSpace The namespace to prefix the bone names with
@param bSelectCurves If true the curves will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40292"></a>

## URigHierarchyController::ImportCurvesFromSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 577 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportCurvesFromSkeletalMesh(USkeletalMesh * InSkeletalMesh,FName InNameSpace=NAME_None,bool bSelectCurves=false,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36140)

Комментарий исходника

```
Imports all curves from a skeletalmesh to the hierarchy
@param InSkeletalMesh The skeletalmesh to import the curves from
@param InNameSpace The namespace to prefix the bone names with
@param bSelectCurves If true the curves will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40293"></a>

## URigHierarchyController::ImportCurvesFromAsset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 594 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportCurvesFromAsset(FString InAssetPath,FName InNameSpace=NAME_None,bool bSelectCurves=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36132)

Комментарий исходника

```
Imports all curves from a skeleton to the hierarchy
@param InAssetPath The path to the uasset to import from
@param InNameSpace The namespace to prefix the bone names with
@param bSelectCurves If true the curves will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40294"></a>

## URigHierarchyController::ImportPreviewSkeletalMesh

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 610 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportPreviewSkeletalMesh(USkeletalMesh * InSkeletalMesh,bool bReplaceExistingBones=true,bool bRemoveObsoleteBones=true,bool bSelectBones=false,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36133)

Комментарий исходника

```
Imports all bones from a preview skeletal mesh. Used for rig modules and their preview skeleton
@param bReplaceExistingBones If true existing bones will be removed
@param bRemoveObsoleteBones If true bones non-existent in the skeleton will be removed from the hierarchy
@param bSelectBones If true the bones will be selected upon import
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return The keys of the imported elements
```

<a id="sym-40295"></a>

## URigHierarchyController::ExportSelectionToText

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 621 · prototype

```
UE_API FString URigHierarchyController::ExportSelectionToText() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36141)

Комментарий исходника

```
Exports the selected items to text
@return The text representation of the selected items
```

<a id="sym-40296"></a>

## URigHierarchyController::ExportToText

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 629 · prototype

```
UE_API FString URigHierarchyController::ExportToText(TArray<FRigElementKey> InKeys) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36142)

Комментарий исходника

```
Exports a list of items to text
@param InKeys The keys to export to text
@return The text representation of the requested elements
```

<a id="sym-40297"></a>

## URigHierarchyController::ImportFromText

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 640 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportFromText(FString InContent,bool bReplaceExistingElements=false,bool bSelectNewElements=true,bool bSetupUndo=false,bool bPrintPythonCommands=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36143)

Комментарий исходника

```
Imports the content of a text buffer to the hierarchy
@param InContent The string buffer representing the content to import
@param bReplaceExistingElements If set to true existing items will be replaced / updated with the content in the buffer
@param bSelectNewElements If set to true the new elements will be selected
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommands If set to true a python command equivalent to this call will be printed out
```

<a id="sym-40298"></a>

## URigHierarchyController::ImportFromText

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 647 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportFromText(FString InContent,ERigElementType InAllowedTypes,bool bReplaceExistingElements=false,bool bSelectNewElements=true,bool bSetupUndo=false,bool bPrintPythonCommands=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36144)

<a id="sym-40299"></a>

## URigHierarchyController::ImportFromHierarchyContainer

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 660 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::ImportFromHierarchyContainer(const FRigHierarchyContainer & InContainer,bool bIsCopyAndPaste)
```

[Разбор связанной реализации](symbols-0037.md#sym-36146)

Комментарий исходника

```
Imports the content of a RigHierachyContainer (the hierarchy v1 pre 5.0)
This is used for backwards compatbility only during load and does not support undo.
@param InContainer The input hierarchy container
```

<a id="sym-40300"></a>

## URigHierarchyController::RemoveElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 670 · prototype

```
UE_API bool URigHierarchyController::RemoveElement(FRigElementKey InElement,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36165)

Комментарий исходника

```
Removes an existing element from the hierarchy
@param InElement The key of the element to remove
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40301"></a>

## URigHierarchyController::RenameElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 682 · prototype

```
UE_API FRigElementKey URigHierarchyController::RenameElement(FRigElementKey InElement,FName InName,bool bSetupUndo=false,bool bPrintPythonCommand=false,bool bClearSelection=true)
```

[Разбор связанной реализации](symbols-0037.md#sym-36168)

Комментарий исходника

```
Renames an existing element in the hierarchy
@param InElement The key of the element to rename
@param InName The new name to set for the element
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@param bClearSelection True if the selection should be cleared after a rename
@return Returns the new element key used for the element
```

<a id="sym-40302"></a>

## URigHierarchyController::ReorderElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 693 · prototype

```
UE_API bool URigHierarchyController::ReorderElement(FRigElementKey InElement,int32 InIndex,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36169)

Комментарий исходника

```
Changes the element's index within its default parent (or the top level)
@param InElement The key of the element to rename
@param InIndex The new index of the element to take within its default parent (or the top level)
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if the element has been reordered accordingly
```

<a id="sym-40303"></a>

## URigHierarchyController::SetDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 705 · prototype

```
UE_API FName URigHierarchyController::SetDisplayName(FRigElementKey InControl,FName InDisplayName,bool bRenameElement=false,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36170)

Комментарий исходника

```
Sets the display name on a control
@param InControl The key of the control to change the display name for
@param InDisplayName The new display name to set for the control
@param bRenameElement True if the control should also be renamed
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns the new display name used for the control
```

<a id="sym-40304"></a>

## URigHierarchyController::AddParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 718 · prototype

```
UE_API bool URigHierarchyController::AddParent(FRigElementKey InChild,FRigElementKey InParent,float InWeight=0.f,bool bMaintainGlobalTransform=true,FName InDisplayLabel=NAME_None,bool bSetupUndo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36176)

Комментарий исходника

```
Adds a new parent to an element. For elements that allow only one parent the parent will be replaced (Same as ::SetParent).
@param InChild The key of the element to add the parent for
@param InParent The key of the new parent to add
@param InWeight The initial weight to give to the parent
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@param InDisplayLabel The optional display label to use for the parent constraint / space.
@param bSetupUndo If set to true the stack will record the change for undo / redo
@return Returns true if successful.
```

<a id="sym-40305"></a>

## URigHierarchyController::AddParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 730 · prototype

```
UE_API bool URigHierarchyController::AddParent(FRigBaseElement * InChild,FRigBaseElement * InParent,float InWeight=0.f,bool bMaintainGlobalTransform=true,bool bRemoveAllParents=false,const FName & InDisplayLabel=NAME_None)
```

[Разбор связанной реализации](symbols-0037.md#sym-36177)

Комментарий исходника

```
Adds a new parent to an element. For elements that allow only one parent the parent will be replaced (Same as ::SetParent).
@param InChild The element to add the parent for
@param InParent The new parent to add
@param InWeight The initial weight to give to the parent
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@param bRemoveAllParents If set to true all parents of the child will be removed first.
@param InDisplayLabel The optional display label to use for the parent constraint / space.
@return Returns true if successful.
```

<a id="sym-40306"></a>

## URigHierarchyController::RemoveParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 742 · prototype

```
UE_API bool URigHierarchyController::RemoveParent(FRigElementKey InChild,FRigElementKey InParent,bool bMaintainGlobalTransform=true,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36178)

Комментарий исходника

```
Removes an existing parent from an element in the hierarchy. For elements that allow only one parent the element will be unparented (same as ::RemoveAllParents)
@param InChild The key of the element to remove the parent for
@param InParent The key of the parent to remove
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40307"></a>

## URigHierarchyController::RemoveAllParents

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 753 · prototype

```
UE_API bool URigHierarchyController::RemoveAllParents(FRigElementKey InChild,bool bMaintainGlobalTransform=true,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36180)

Комментарий исходника

```
Removes all parents from an element in the hierarchy.
@param InChild The key of the element to remove all parents for
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40308"></a>

## URigHierarchyController::SetParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 765 · prototype

```
UE_API bool URigHierarchyController::SetParent(FRigElementKey InChild,FRigElementKey InParent,bool bMaintainGlobalTransform=true,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36182)

Комментарий исходника

```
Sets a new parent to an element. For elements that allow more than one parent the parent list will be replaced.
@param InChild The key of the element to set the parent for
@param InParent The key of the new parent to set
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40309"></a>

## URigHierarchyController::AddAvailableSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 777 · prototype

```
UE_API bool URigHierarchyController::AddAvailableSpace(FRigElementKey InControl,FRigElementKey InSpace,FName InDisplayLabel=NAME_None,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36183)

Комментарий исходника

```
Adds a new available space to the given control
@param InControl The control to add the available space for
@param InSpace The space to add to the available spaces list
@param InDisplayLabel The optional display label to use for this space
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40310"></a>

## URigHierarchyController::AddAvailableSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 786 · prototype

```
UE_API bool URigHierarchyController::AddAvailableSpace(FRigControlElement * InControlElement,const FRigTransformElement * InSpaceElement,const FName & InDisplayLabel=NAME_None)
```

[Разбор связанной реализации](symbols-0037.md#sym-36192)

Комментарий исходника

```
Adds a new available space to the given control
@param InControlElement The control element to add the available space for
@param InSpaceElement The space element to add to the available spaces list
@param InDisplayLabel The optional display label to use for the space
@return Returns true if successful.
```

<a id="sym-40311"></a>

## URigHierarchyController::RemoveAvailableSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 797 · prototype

```
UE_API bool URigHierarchyController::RemoveAvailableSpace(FRigElementKey InControl,FRigElementKey InSpace,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36184)

Комментарий исходника

```
Removes an available space from the given control
@param InControl The control to remove the available space from
@param InSpace The space to remove from the available spaces list
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40312"></a>

## URigHierarchyController::SetAvailableSpaceIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 809 · prototype

```
UE_API bool URigHierarchyController::SetAvailableSpaceIndex(FRigElementKey InControl,FRigElementKey InSpace,int32 InIndex,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36185)

Комментарий исходника

```
Reorders an available space for the given control
@param InControl The control to reorder the host for
@param InSpace The space to set the new index for
@param InIndex The new index of the available space
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40313"></a>

## URigHierarchyController::SetAvailableSpaceLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 821 · prototype

```
UE_API bool URigHierarchyController::SetAvailableSpaceLabel(FRigElementKey InControl,FRigElementKey InSpace,FName InDisplayLabel,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36186)

Комментарий исходника

```
Updates the label on an available space
@param InControl The control to reorder the host for
@param InSpace The space to set the new index for
@param InDisplayLabel The new label of the available space
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40314"></a>

## URigHierarchyController::AddChannelHost

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 833 · prototype

```
UE_API bool URigHierarchyController::AddChannelHost(FRigElementKey InChannel,FRigElementKey InHost,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36187)

Комментарий исходника

```
Adds a new channel host to the animation channel
@note This is just an overload of AddAvailableSpace for readability
@param InChannel The animation channel to add the channel host for
@param InHost The host to add to the channel to
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40315"></a>

## URigHierarchyController::RemoveChannelHost

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 845 · prototype

```
UE_API bool URigHierarchyController::RemoveChannelHost(FRigElementKey InChannel,FRigElementKey InHost,bool bSetupUndo=false,bool bPrintPythonCommand=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36188)

Комментарий исходника

```
Removes an channel host from the animation channel
@note This is just an overload of RemoveAvailableSpace for readability
@param InChannel The animation channel to remove the channel host from
@param InHost The host to remove from the channel from
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommand If set to true a python command equivalent to this call will be printed out
@return Returns true if successful.
```

<a id="sym-40316"></a>

## URigHierarchyController::DuplicateElements

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 856 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::DuplicateElements(TArray<FRigElementKey> InKeys,bool bSelectNewElements=true,bool bSetupUndo=false,bool bPrintPythonCommands=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36189)

Комментарий исходника

```
Duplicate the given elements
@param InKeys The keys of the elements to duplicate
@param bSelectNewElements If set to true the new elements will be selected
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommands If set to true a python command equivalent to this call will be printed out
@return The keys of the 4d items
```

<a id="sym-40317"></a>

## URigHierarchyController::MirrorElements

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 868 · prototype

```
UE_API TArray<FRigElementKey> URigHierarchyController::MirrorElements(TArray<FRigElementKey> InKeys,FRigVMMirrorSettings InSettings,bool bSelectNewElements=true,bool bSetupUndo=false,bool bPrintPythonCommands=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36190)

Комментарий исходника

```
Mirrors the given elements
@param InKeys The keys of the elements to mirror
@param InSettings The settings to use for the mirror operation
@param bSelectNewElements If set to true the new elements will be selected
@param bSetupUndo If set to true the stack will record the change for undo / redo
@param bPrintPythonCommands If set to true a python command equivalent to this call will be printed out
@return The keys of the mirrored items
```

<a id="sym-40318"></a>

## URigHierarchyController::OnModified

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 875 · function

```
FRigHierarchyModifiedEvent & URigHierarchyController::OnModified()
```

Границы Ctags · строки 875–875

```
875 Возвращает ModifiedEvent
```

<a id="sym-40319"></a>

## URigHierarchyController::ReportWarning

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 881 · prototype

```
UE_API void URigHierarchyController::ReportWarning(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36198)

Комментарий исходника

```
Reports a warning to the console. This does nothing if bReportWarningsAndErrors is false.
@param InMessage The warning message to report.
```

<a id="sym-40320"></a>

## URigHierarchyController::ReportError

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 887 · prototype

```
UE_API void URigHierarchyController::ReportError(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36199)

Комментарий исходника

```
Reports an error to the console. This does nothing if bReportWarningsAndErrors is false.
@param InMessage The error message to report.
```

<a id="sym-40321"></a>

## URigHierarchyController::ReportAndNotifyError

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 893 · prototype

```
UE_API void URigHierarchyController::ReportAndNotifyError(const FString & InMessage) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36200)

Комментарий исходника

```
Reports an error to the console and logs a notification to the UI. This does nothing if bReportWarningsAndErrors is false.
@param InMessage The error message to report / notify.
```

<a id="sym-40322"></a>

## URigHierarchyController::ReportWarningf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 896 · function

```
void URigHierarchyController::ReportWarningf(::UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 896–899

```
898 Вызывает ReportWarning(FString::Printf(Fmt, Args...))
```

<a id="sym-40323"></a>

## URigHierarchyController::ReportErrorf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 902 · function

```
void URigHierarchyController::ReportErrorf(::UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 902–905

```
904 Вызывает ReportError(FString::Printf(Fmt, Args...))
```

<a id="sym-40324"></a>

## URigHierarchyController::ReportAndNotifyErrorf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 908 · function

```
void URigHierarchyController::ReportAndNotifyErrorf(::UE::Core::TCheckedFormatString<FString::FmtCharType,Types...> Fmt,Types...Args) const
```

AST · строки 908–911

```
910 Вызывает ReportAndNotifyError(FString::Printf(Fmt, Args...))
```

<a id="sym-40325"></a>

## URigHierarchyController::GetSuspendNotificationsFlag

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 919 · function

```
bool & URigHierarchyController::GetSuspendNotificationsFlag()
```

Границы Ctags · строки 919–919

```
919 Возвращает bSuspendAllNotifications
```

<a id="sym-40326"></a>

## URigHierarchyController::GeneratePythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 923 · prototype

```
UE_API TArray<FString> URigHierarchyController::GeneratePythonCommands()
```

[Разбор связанной реализации](symbols-0037.md#sym-36147)

<a id="sym-40327"></a>

## URigHierarchyController::GetAddElementPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 925 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetAddElementPythonCommands(FRigBaseElement * Element) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36149)

<a id="sym-40328"></a>

## URigHierarchyController::GetAddBonePythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 927 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetAddBonePythonCommands(FRigBoneElement * Bone) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36150)

<a id="sym-40329"></a>

## URigHierarchyController::GetAddNullPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 929 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetAddNullPythonCommands(FRigNullElement * Null) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36151)

<a id="sym-40330"></a>

## URigHierarchyController::GetAddControlPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 931 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetAddControlPythonCommands(FRigControlElement * Control) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36152)

<a id="sym-40331"></a>

## URigHierarchyController::GetAddCurvePythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 933 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetAddCurvePythonCommands(FRigCurveElement * Curve) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36153)

<a id="sym-40332"></a>

## URigHierarchyController::GetAddConnectorPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 935 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetAddConnectorPythonCommands(FRigConnectorElement * Connector) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36154)

<a id="sym-40333"></a>

## URigHierarchyController::GetAddSocketPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 937 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetAddSocketPythonCommands(FRigSocketElement * Socket) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36155)

<a id="sym-40334"></a>

## URigHierarchyController::GetSetControlValuePythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 939 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetSetControlValuePythonCommands(const FRigControlElement * Control,const FRigControlValue & Value,const ERigControlValueType & Type) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36156)

<a id="sym-40335"></a>

## URigHierarchyController::GetSetControlOffsetTransformPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 941 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetSetControlOffsetTransformPythonCommands(const FRigControlElement * Control,const FTransform & Offset,bool bInitial=false,bool bAffectChildren=true) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36157)

<a id="sym-40336"></a>

## URigHierarchyController::GetSetControlShapeTransformPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 943 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetSetControlShapeTransformPythonCommands(const FRigControlElement * Control,const FTransform & Transform,bool bInitial=false) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36158)

<a id="sym-40337"></a>

## URigHierarchyController::GetAddComponentPythonCommands

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 945 · prototype

```
UE_API TArray<FString> URigHierarchyController::GetAddComponentPythonCommands(const FRigBaseComponent * Component) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36159)

<a id="sym-40338"></a>

## URigHierarchyController::Notify

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 951 · prototype

```
UE_API void URigHierarchyController::Notify(ERigHierarchyNotification InNotifType,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0037.md#sym-36160)

<a id="sym-40339"></a>

## URigHierarchyController::HandleHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 952 · prototype

```
UE_API void URigHierarchyController::HandleHierarchyModified(ERigHierarchyNotification InNotifType,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36161)

<a id="sym-40340"></a>

## URigHierarchyController::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 958 · prototype

```
UE_API bool URigHierarchyController::IsValid() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36162)

Комментарий исходника

```
Returns true if this controller is valid / linked to a valid hierarchy.
@return Returns true if this controller is valid / linked to a valid hierarchy.
```

<a id="sym-40341"></a>

## URigHierarchyController::GetSafeNewName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 971 · prototype

```
UE_API FName URigHierarchyController::GetSafeNewName(const FName & InDesiredName,ERigElementType InElementType,bool bAllowNameSpace=true) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36163)

Комментарий исходника

```
Determine a safe new name for an element. If a name is passed which contains a namespace
(for example "MyNameSpace:Control") we'll remove the namespace and just use the short name
prefixed with the current namespace (for example: "MyOtherNameSpace:Control"). Name clashes
will be resolved for the full name. So two modules with two different namespaces can have
elements with the same short name (for example "MyModuleA:Control" and "MyModuleB:Control").
@param InDesiredName The name provided by the user
@param InElementType The kind of element we are about to create
@param bAllowNameSpace If true the name won't be changed for namespaces
@return The safe name of the element to create.
```

<a id="sym-40342"></a>

## URigHierarchyController::AddElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 981 · prototype

```
UE_API int32 URigHierarchyController::AddElement(FRigBaseElement * InElementToAdd,FRigBaseElement * InFirstParent,bool bMaintainGlobalTransform,const FName & InDesiredName=NAME_None)
```

[Разбор связанной реализации](symbols-0037.md#sym-36164)

Комментарий исходника

```
Adds a new element to the hierarchy
@param InElementToAdd The new element to add to the hierarchy 
@param InFirstParent The (optional) parent of the new bone. If you don't need a parent, pass nullptr
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@param InDesiredName The original desired name
@return The index of the newly added element
```

<a id="sym-40343"></a>

## URigHierarchyController::RemoveElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 988 · prototype

```
UE_API bool URigHierarchyController::RemoveElement(FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0037.md#sym-36166)

Комментарий исходника

```
Removes an existing element from the hierarchy.
@param InElement The element to remove
@return Returns true if successful.
```

<a id="sym-40344"></a>

## URigHierarchyController::RenameElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 997 · prototype

```
UE_API bool URigHierarchyController::RenameElement(FRigBaseElement * InElement,const FName & InName,bool bClearSelection=true,bool bSetupUndoRedo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36171)

Комментарий исходника

```
Renames an existing element in the hierarchy
@param InElement The element to rename
@param InName The new name to set for the element
@param bClearSelection True if the selection should be cleared after a rename
@return Returns true if successful.
```

<a id="sym-40345"></a>

## URigHierarchyController::RenameComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1006 · prototype

```
UE_API bool URigHierarchyController::RenameComponent(FRigBaseComponent * InComponent,const FName & InName,bool bClearSelection=true,bool bSetupUndoRedo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36172)

Комментарий исходника

```
Renames an existing component in the hierarchy
@param InComponent The component to rename
@param InName The new name to set for the component
@param bClearSelection True if the selection should be cleared after a rename
@return Returns true if successful.
```

<a id="sym-40346"></a>

## URigHierarchyController::ReparentComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1015 · prototype

```
UE_API bool URigHierarchyController::ReparentComponent(FRigBaseComponent * InComponent,FRigBaseElement * InParentElement,bool bClearSelection=true,bool bSetupUndoRedo=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36173)

Комментарий исходника

```
Reparents an existing component in the hierarchy
@param InComponent The component to reparent
@param InParentElement The new element to reparent to
@param bClearSelection True if the selection should be cleared after a reparenting
@return Returns true if successful.
```

<a id="sym-40347"></a>

## URigHierarchyController::ReorderElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1023 · prototype

```
UE_API bool URigHierarchyController::ReorderElement(FRigBaseElement * InElement,int32 InIndex)
```

[Разбор связанной реализации](symbols-0037.md#sym-36174)

Комментарий исходника

```
Changes the element's index within its default parent (or the top level)
@param InElement The key of the element to rename
@param InIndex The new index of the element to take within its default parent (or the top level)
@return Returns true if the element has been reordered accordingly
```

<a id="sym-40348"></a>

## URigHierarchyController::SetDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1032 · prototype

```
UE_API FName URigHierarchyController::SetDisplayName(FRigControlElement * InControlElement,const FName & InDisplayName,bool bRenameElement=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36175)

Комментарий исходника

```
Sets the display name on a control
@param InControlElement The element to change the display name for
@param InDisplayName The new display name to set for the control
@param bRenameElement True if the control should also be renamed
@return Returns true if successful.
```

<a id="sym-40349"></a>

## URigHierarchyController::RemoveParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1041 · prototype

```
UE_API bool URigHierarchyController::RemoveParent(FRigBaseElement * InChild,FRigBaseElement * InParent,bool bMaintainGlobalTransform=true)
```

[Разбор связанной реализации](symbols-0037.md#sym-36179)

Комментарий исходника

```
Removes an existing parent from an element in the hierarchy. For elements that allow only one parent the element will be unparented (same as ::RemoveAllParents)
@param InChild The element to remove the parent for
@param InParent The parent to remove
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@return Returns true if successful.
```

<a id="sym-40350"></a>

## URigHierarchyController::RemoveAllParents

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1049 · prototype

```
UE_API bool URigHierarchyController::RemoveAllParents(FRigBaseElement * InChild,bool bMaintainGlobalTransform=true)
```

[Разбор связанной реализации](symbols-0037.md#sym-36181)

Комментарий исходника

```
Removes all parents from an element in the hierarchy.
@param InChild The element to remove all parents for
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@return Returns true if successful.
```

<a id="sym-40351"></a>

## URigHierarchyController::SetParent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1058 · prototype

```
UE_API bool URigHierarchyController::SetParent(FRigBaseElement * InChild,FRigBaseElement * InParent,bool bMaintainGlobalTransform=true)
```

[Разбор связанной реализации](symbols-0037.md#sym-36191)

Комментарий исходника

```
Sets a new parent to an element. For elements that allow more than one parent the parent list will be replaced.
@param InChild The element to set the parent for
@param InParent The new parent to set
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@return Returns true if successful.
```

<a id="sym-40352"></a>

## URigHierarchyController::RemoveAvailableSpace

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1066 · prototype

```
UE_API bool URigHierarchyController::RemoveAvailableSpace(FRigControlElement * InControlElement,const FRigTransformElement * InSpaceElement)
```

[Разбор связанной реализации](symbols-0037.md#sym-36193)

Комментарий исходника

```
Removes an available space from the given control
@param InControlElement The control element to remove the available space from
@param InSpaceElement The space element to remove from the available spaces list
@return Returns true if successful.
```

<a id="sym-40353"></a>

## URigHierarchyController::SetAvailableSpaceIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1075 · prototype

```
UE_API bool URigHierarchyController::SetAvailableSpaceIndex(FRigControlElement * InControlElement,const FRigTransformElement * InSpaceElement,int32 InIndex)
```

[Разбор связанной реализации](symbols-0037.md#sym-36194)

Комментарий исходника

```
Reorders an available space for the given control
@param InControlElement The control element to remove the available space from
@param InSpaceElement The space element to remove from the available spaces list
@param InIndex The new index of the available space
@return Returns true if successful.
```

<a id="sym-40354"></a>

## URigHierarchyController::SetAvailableSpaceLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1084 · prototype

```
UE_API bool URigHierarchyController::SetAvailableSpaceLabel(FRigControlElement * InControlElement,const FRigTransformElement * InSpaceElement,const FName & InDisplayLabel)
```

[Разбор связанной реализации](symbols-0037.md#sym-36195)

Комментарий исходника

```
Updates the label on an available space
@param InControlElement The control to reorder the host for
@param InSpaceElement The space to set the new index for
@param InDisplayLabel The new label of the available space
@return Returns true if successful.
```

<a id="sym-40355"></a>

## URigHierarchyController::AddElementToDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1093 · prototype

```
UE_API void URigHierarchyController::AddElementToDirty(FRigBaseElement * InParent,FRigBaseElement * InElementToAdd,int32 InHierarchyDistance=1) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36196)

Комментарий исходника

```
Adds a new element to the dirty list of the given parent.
This function is recursive and will affect all parents in the tree.
@param InParent The parent element to change the dirty list for
@param InElementToAdd The child element to add to the dirty list
@param InHierarchyDistance The distance of number of elements in the hierarchy
```

<a id="sym-40356"></a>

## URigHierarchyController::RemoveElementToDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1101 · prototype

```
UE_API void URigHierarchyController::RemoveElementToDirty(FRigBaseElement * InParent,FRigBaseElement * InElementToRemove) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36197)

Комментарий исходника

```
Remove an existing element to the dirty list of the given parent.
This function is recursive and will affect all parents in the tree.
@param InParent The parent element to change the dirty list for
@param InElementToRemove The child element to remove from the dirty list
```

<a id="sym-40357"></a>

## URigHierarchyController::GetSkeletalMeshFromAssetPath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1104 · prototype

```
UE_API USkeletalMesh * URigHierarchyController::GetSkeletalMeshFromAssetPath(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0037.md#sym-36134)

<a id="sym-40358"></a>

## URigHierarchyController::GetSkeletonFromAssetPath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1105 · prototype

```
UE_API USkeleton * URigHierarchyController::GetSkeletonFromAssetPath(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0037.md#sym-36135)

<a id="sym-40359"></a>

## URigHierarchyController::UpdateComponentsOnHierarchyKeyChange

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1108 · prototype

```
UE_API void URigHierarchyController::UpdateComponentsOnHierarchyKeyChange(const TArray<TPair<FRigHierarchyKey,FRigHierarchyKey>> & InKeyMap,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0037.md#sym-36136)

<a id="sym-40360"></a>

## URigHierarchyController::AddTransformElementInternal

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1119 · prototype

```
UE_API void URigHierarchyController::AddTransformElementInternal(FRigTransformElement * InNewElement,FRigBaseElement * InParent,const FTransform & InInitialTransform,const bool bTransformInGlobal,const bool bMaintainGlobalTransform,const FName InName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36167)

Комментарий исходника

```
Adds a newly created transform element to the hierarchy
@param InNewElement The new transform element previously created.
@param InParent The (optional) parent of the new transform element (this can be null).
@param InInitialTransform The initial transform for the new element - either in local or global space, based on bTransformInGlobal.
@param bTransformInGlobal Set this to true if the Transform passed is expressed in global space, false for local space.
@param bMaintainGlobalTransform If set to true the child will stay in the same place spatially, otherwise it will maintain it's local transform (and potential move).
@param InName The original desired name.
```

<a id="sym-40361"></a>

## URigHierarchyController::MakeElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1153 · function

```
T * URigHierarchyController::MakeElement(bool bAllocateStorage=false,bool bUpdateAllElementsStorage=false)
```

AST · строки 1153–1158

```
1155 Объявляет — T* Element = GetHierarchy()->NewElement<T>(1, bAllocateStorage, bUpdateAllElementsStorage);
1156 Записывает в Element->CreatedAtInstructionIndex значение CurrentInstructionIndex
1157 Возвращает Element
```

<a id="sym-40362"></a>

## FRigHierarchyControllerInstructionBracket::FRigHierarchyControllerInstructionBracket

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyController.h, строка 1171 · function

```
FRigHierarchyControllerInstructionBracket::FRigHierarchyControllerInstructionBracket(URigHierarchyController * InController,int32 InInstructionIndex)
```

AST · строки 1171–1174

```
1172 Инициализирует — : TGuardValue<int32>(InController->CurrentInstructionIndex, InInstructionIndex)
1173 Пустое тело функции.
```

<a id="sym-40363"></a>

## FRigNotificationSubject::FRigNotificationSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 128 · prototype

```
FRigNotificationSubject::FRigNotificationSubject()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40364"></a>

## FRigNotificationSubject::FRigNotificationSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 130 · function

```
FRigNotificationSubject::FRigNotificationSubject(const FRigBaseElement * InElement)
```

AST · строки 130–133

```
131 Инициализирует — : Element(InElement) , Component(nullptr)
133 Пустое тело функции.
```

<a id="sym-40365"></a>

## FRigNotificationSubject::FRigNotificationSubject

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 135 · function

```
FRigNotificationSubject::FRigNotificationSubject(const FRigBaseComponent * InComponent)
```

AST · строки 135–138

```
136 Инициализирует — : Element(nullptr) , Component(InComponent)
138 Пустое тело функции.
```

<a id="sym-40366"></a>

## FRigHierarchySerializationSettings::FRigHierarchySerializationSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 165 · prototype

```
UE_API FRigHierarchySerializationSettings::FRigHierarchySerializationSettings(const FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0037.md#sym-36201)

<a id="sym-40367"></a>

## FRigHierarchySerializationSettings::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 173 · prototype

```
UE_API void FRigHierarchySerializationSettings::Save(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0037.md#sym-36202)

<a id="sym-40368"></a>

## FRigHierarchySerializationSettings::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 174 · prototype

```
UE_API void FRigHierarchySerializationSettings::Load(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0037.md#sym-36203)

<a id="sym-40369"></a>

## FRigControlLimitEnabled::FRigControlLimitEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 258 · function

```
FRigControlLimitEnabled::FRigControlLimitEnabled()
```

AST · строки 258–261

```
259 Инициализирует — : bMinimum(false) , bMaximum(false)
261 Пустое тело функции.
```

<a id="sym-40370"></a>

## FRigControlLimitEnabled::FRigControlLimitEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 263 · function

```
FRigControlLimitEnabled::FRigControlLimitEnabled(bool InValue)
```

AST · строки 263–268

```
264 Инициализирует — : bMinimum(false) , bMaximum(false)
267 Вызывает Set(InValue)
```

<a id="sym-40371"></a>

## FRigControlLimitEnabled::FRigControlLimitEnabled

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 270 · function

```
FRigControlLimitEnabled::FRigControlLimitEnabled(bool InMinimum,bool InMaximum)
```

AST · строки 270–275

```
271 Инициализирует — : bMinimum(false) , bMaximum(false)
274 Вызывает Set(InMinimum, InMaximum)
```

<a id="sym-40372"></a>

## FRigControlLimitEnabled::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 277 · function

```
FRigControlLimitEnabled & FRigControlLimitEnabled::Set(bool InValue)
```

Возвращает результат Set с аргументами InValue, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 277–280

```
279 Возвращает Set(InValue, InValue)
```

<a id="sym-40373"></a>

## FRigControlLimitEnabled::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 282 · function

```
FRigControlLimitEnabled & FRigControlLimitEnabled::Set(bool InMinimum,bool InMaximum)
```

Границы Ctags · строки 282–287

```
284 Записывает в bMinimum значение InMinimum
285 Записывает в bMaximum значение InMaximum
286 Возвращает *this
```

<a id="sym-40374"></a>

## FRigControlLimitEnabled::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 289 · prototype

```
UE_API void FRigControlLimitEnabled::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36204)

<a id="sym-40375"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 290 · function

```
FArchive & operator <<(FArchive & Ar,FRigControlLimitEnabled & P)
```

Границы Ctags · строки 290–294

```
292 Вызывает P.Serialize(Ar)
293 Возвращает Ar
```

<a id="sym-40376"></a>

## FRigControlLimitEnabled::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 296 · function

```
bool FRigControlLimitEnabled::operator ==(const FRigControlLimitEnabled & Other) const
```

AST · строки 296–299

```
298 Возвращает bMinimum == Other.bMinimum && bMaximum == Other.bMaximum
```

<a id="sym-40377"></a>

## FRigControlLimitEnabled::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 301 · function

```
bool FRigControlLimitEnabled::operator !=(const FRigControlLimitEnabled & Other) const
```

AST · строки 301–304

```
303 Возвращает bMinimum != Other.bMinimum || bMaximum != Other.bMaximum
```

<a id="sym-40378"></a>

## FRigControlLimitEnabled::IsOn

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 306 · function

```
bool FRigControlLimitEnabled::IsOn() const
```

AST · строки 306–306

```
306 Возвращает bMinimum || bMaximum
```

<a id="sym-40379"></a>

## FRigControlLimitEnabled::IsOff

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 307 · function

```
bool FRigControlLimitEnabled::IsOff() const
```

AST · строки 307–307

```
307 Возвращает !bMinimum && !bMaximum
```

<a id="sym-40380"></a>

## FRigControlLimitEnabled::GetForValueType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 308 · prototype

```
UE_API bool FRigControlLimitEnabled::GetForValueType(ERigControlValueType InValueType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36205)

<a id="sym-40381"></a>

## FRigControlLimitEnabled::SetForValueType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 309 · prototype

```
UE_API void FRigControlLimitEnabled::SetForValueType(ERigControlValueType InValueType,bool InValue)
```

[Разбор связанной реализации](symbols-0037.md#sym-36206)

<a id="sym-40382"></a>

## FRigControlLimitEnabled::Apply

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 312 · function

```
T FRigControlLimitEnabled::Apply(const T & InValue,const T & InMinimum,const T & InMaximum) const
```

AST · строки 312–337

```
314 Если (IsOff())
316   Возвращает InValue
319 Если (bMinimum && bMaximum)
321   Если (InMinimum < InMaximum)
323     Возвращает FMath::Clamp<T>(InValue, InMinimum, InMaximum)
325   Иначе
327     Возвращает FMath::Clamp<T>(InValue, InMaximum, InMinimum)
331 Если (bMinimum)
333   Возвращает FMath::Max<T>(InValue, InMinimum)
336 Возвращает FMath::Min<T>(InValue, InMaximum)
```

<a id="sym-40383"></a>

## FRigControlValueStorage::FRigControlValueStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 353 · function

```
FRigControlValueStorage::FRigControlValueStorage()
```

AST · строки 353–356

```
355 Вызывает FMemory::Memzero(this, sizeof(FRigControlValueStorage))
```

<a id="sym-40384"></a>

## FRigControlValue::FRigControlValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 465 · function

```
FRigControlValue::FRigControlValue()
```

AST · строки 465–471

```
466 Инициализирует — : FloatStorage() #if WITH_EDITORONLY_DATA , Storage_DEPRECATED(FTransform::Identity)
470 Пустое тело функции.
```

<a id="sym-40385"></a>

## FRigControlValue::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 473 · function

```
bool FRigControlValue::IsValid() const
```

AST · строки 473–476

```
475 Возвращает FloatStorage.bValid
```

<a id="sym-40386"></a>

## FRigControlValue::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 479 · function

```
T FRigControlValue::Get() const
```

AST · строки 479–482

```
481 Возвращает GetRef<T>()
```

<a id="sym-40387"></a>

## FRigControlValue::GetRef

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 485 · function

```
T & FRigControlValue::GetRef()
```

Границы Ctags · строки 485–489

```
487 Записывает в FloatStorage.bValid значение true
488 Возвращает *(T*)&FloatStorage
```

<a id="sym-40388"></a>

## FRigControlValue::GetRef

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 492 · function

```
const T & FRigControlValue::GetRef() const
```

Границы Ctags · строки 492–495

```
494 Возвращает *(T*)&FloatStorage
```

<a id="sym-40389"></a>

## FRigControlValue::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 498 · function

```
void FRigControlValue::Set(T InValue)
```

AST · строки 498–501

```
500 Записывает в GetRef<T>() значение InValue
```

<a id="sym-40390"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 504 · function

```
FString FRigControlValue::ToString() const
```

AST · строки 504–509

```
506 Объявляет — FString Result;
507 Вызывает TBaseStructure<T>::Get()->ExportText(Result, &GetRef<T>(), nullptr, nullptr, PPF_None, nullptr)
508 Возвращает Result
```

<a id="sym-40391"></a>

## FRigControlValue::SetFromString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 512 · function

```
T FRigControlValue::SetFromString(const FString & InString)
```

AST · строки 512–518

```
514 Объявляет — T Value;
515 Вызывает TBaseStructure<T>::Get()->ImportText(*InString, &Value, nullptr, PPF_None, nullptr, TBaseStructure<T>::Get()->GetName())
516 Вызывает Set<T>(Value)
517 Возвращает Value
```

<a id="sym-40392"></a>

## FRigControlValue::ToPythonString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 522 · function

```
FString FRigControlValue::ToPythonString(ERigControlType InControlType) const
```

AST · строки 522–573

```
524 Объявляет — FString ValueStr;
526 Выбор ветви — switch (InControlType)
528   Ветка ERigControlType::Bool
528     Записывает в ValueStr значение FString::Printf(TEXT("unreal.RigHierarchy.make_control_value_from_bool(%s)"), Get<bool>() ? TEXT("True") : TEXT("False"))
528     Выходит из ближайшего цикла или switch — break;
529   Ветка ERigControlType::Float
530   Ветка ERigControlType::ScaleFloat
531     Записывает в ValueStr значение FString::Printf(TEXT("unreal.RigHierarchy.make_control_value_from_float(%.6f)"), Get<float>())
531     Выходит из ближайшего цикла или switch — break;
532   Ветка ERigControlType::Integer
532     Записывает в ValueStr значение FString::Printf(TEXT("unreal.RigHierarchy.make_control_value_from_int(%d)"), Get<int>())
532     Выходит из ближайшего цикла или switch — break;
533   Ветка ERigControlType::Position
534   Ветка ERigControlType::Scale
535     Записывает в ValueStr значение FString::Printf(TEXT("unreal.RigHierarchy.make_control_value_from_vector(unreal.Vector(%.6f, %.6f, %.6f))"), Get<FVector3f>().X, Get<FVector3f>().Y, Get<FVector3f>().Z)
536     Выходит из ближайшего цикла или switch — break;
537   Ветка ERigControlType::Rotator
537     Записывает в ValueStr значение FString::Printf(TEXT("unreal.RigHierarchy.make_control_value_from_rotator(unreal.Rotator(pitch=%.6f, roll=%.6f, yaw=%.6f))"), Get<FVector3f>().X, Get<FVector3f>().Z, Get<FVector3f>().Y)
538     Выходит из ближайшего цикла или switch — break;
539   Ветка ERigControlType::Transform
539     Записывает в ValueStr значение FString::Printf(TEXT("unreal.RigHierarchy.make_control_value_from_euler_transform(unreal.EulerTransform(location=[%.6f,%.6f,%.6f],rotation=[%.6f,%.6f,%.6f],scale=[%.6f,%.6f,%.6f]))"), Get<FTransform_Float>().TranslationX, Get<FTransform_Float>().TranslationY, Get<FTransform_Float>().TranslationZ, Get<FTransform_Float>().GetRotation().Rotator().Pitch, Get<FTransform_Float>().GetRotation().Rotator().Yaw, Get<FTransform_Float>().GetRotation().Rotator().Roll, Get<FTransform_Float>().ScaleX, Get<FTransform_Float>().ScaleY, Get<FTransform_Float>().ScaleZ)
548     Выходит из ближайшего цикла или switch — break;
549   Ветка ERigControlType::EulerTransform
549     Записывает в ValueStr значение FString::Printf(TEXT("unreal.RigHierarchy.make_control_value_from_euler_transform(unreal.EulerTransform(location=[%.6f,%.6f,%.6f],rotation=[%.6f,%.6f,%.6f],scale=[%.6f,%.6f,%.6f]))"), Get<FEulerTransform_Float>().TranslationX, Get<FEulerTransform_Float>().TranslationY, Get<FEulerTransform_Float>().TranslationZ, Get<FEulerTransform_Float>().RotationPitch, Get<FEulerTransform_Float>().RotationYaw, Get<FEulerTransform_Float>().RotationRoll, Get<FEulerTransform_Float>().ScaleX, Get<FEulerTransform_Float>().ScaleY, Get<FEulerTransform_Float>().ScaleZ)
558     Выходит из ближайшего цикла или switch — break;
559   Ветка ERigControlType::Vector2D
559     Записывает в ValueStr значение FString::Printf(TEXT("unreal.RigHierarchy.make_control_value_from_vector2d(unreal.Vector2D(%.6f, %.6f))"), Get<FVector3f>().X, Get<FVector3f>().Y)
560     Выходит из ближайшего цикла или switch — break;
561   Ветка ERigControlType::TransformNoScale
561     Записывает в ValueStr значение FString::Printf(TEXT("unreal.RigHierarchy.make_control_value_from_euler_transform(unreal.EulerTransform(location=[%.6f,%.6f,%.6f],rotation=[%.6f,%.6f,%.6f],scale=[%.6f,%.6f,%.6f]))"), FEulerTransform(Get<FTransformNoScale_Float>().ToTransform().ToFTransform()).Location.X, FEulerTransform(Get<FTransformNoScale_Float>().ToTransform().ToFTransform()).Location.Y, FEulerTransform(Get<FTransformNoScale_Float>().ToTransform().ToFTransform()).Location.Z, FEulerTransform(Get<FTransformNoScale_Float>().ToTransform().ToFTransform()).Rotation.Euler().X, FEulerTransform(Get<FTransformNoScale_Float>().ToTransform().ToFTransform()).Rotation.Euler().Y, FEulerTransform(Get<FTransformNoScale_Float>().ToTransform().ToFTransform()).Rotation.Euler().Z, 1.f, 1.f, 1.f)
568     Выходит из ближайшего цикла или switch — break;
569   Ветка default
569     Вызывает ensure(false)
572 Возвращает ValueStr
```

<a id="sym-40393"></a>

## FRigControlValue::Make

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 576 · function

```
FRigControlValue FRigControlValue::Make(T InValue)
```

AST · строки 576–581

```
578 Объявляет — FRigControlValue Value;
579 Вызывает Value.Set<T>(InValue)
580 Возвращает Value
```

<a id="sym-40394"></a>

## FRigControlValue::GetAsTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 583 · function

```
FTransform FRigControlValue::GetAsTransform(ERigControlType InControlType,ERigControlAxis InPrimaryAxis) const
```

AST · строки 583–712

```
585 Объявляет — FTransform Transform = FTransform::Identity;
586 Выбор ветви — switch (InControlType)
588   Ветка ERigControlType::Bool
590     Вызывает Transform.SetLocation(FVector(Get<bool>() ? 1.f : 0.f, 0.f, 0.f))
591     Выходит из ближайшего цикла или switch — break;
593   Ветка ERigControlType::Float
595     Объявляет — const float ValueToGet = Get<float>();
596     Выбор ветви — switch (InPrimaryAxis)
598       Ветка ERigControlAxis::X
600         Вызывает Transform.SetLocation(FVector(ValueToGet, 0.f, 0.f))
601         Выходит из ближайшего цикла или switch — break;
603       Ветка ERigControlAxis::Y
605         Вызывает Transform.SetLocation(FVector(0.f, ValueToGet, 0.f))
606         Выходит из ближайшего цикла или switch — break;
608       Ветка ERigControlAxis::Z
610         Вызывает Transform.SetLocation(FVector(0.f, 0.f, ValueToGet))
611         Выходит из ближайшего цикла или switch — break;
614     Выходит из ближайшего цикла или switch — break;
616   Ветка ERigControlType::ScaleFloat
618     Объявляет — const float ValueToGet = Get<float>();
619     Объявляет — const FVector ScaleVector(ValueToGet, ValueToGet, ValueToGet);
620     Вызывает Transform.SetScale3D(ScaleVector)
621     Выходит из ближайшего цикла или switch — break;
623   Ветка ERigControlType::Integer
625     Объявляет — const int32 ValueToGet = Get<int32>();
626     Выбор ветви — switch (InPrimaryAxis)
628       Ветка ERigControlAxis::X
630         Вызывает Transform.SetLocation(FVector((float)ValueToGet, 0.f, 0.f))
631         Выходит из ближайшего цикла или switch — break;
633       Ветка ERigControlAxis::Y
635         Вызывает Transform.SetLocation(FVector(0.f, (float)ValueToGet, 0.f))
636         Выходит из ближайшего цикла или switch — break;
638       Ветка ERigControlAxis::Z
640         Вызывает Transform.SetLocation(FVector(0.f, 0.f, (float)ValueToGet))
641         Выходит из ближайшего цикла или switch — break;
644     Выходит из ближайшего цикла или switch — break;
646   Ветка ERigControlType::Vector2D
648     Объявляет — const FVector3f ValueToGet = Get<FVector3f>();
649     Выбор ветви — switch (InPrimaryAxis)
651       Ветка ERigControlAxis::X
653         Вызывает Transform.SetLocation(FVector(0.f, ValueToGet.X, ValueToGet.Y))
654         Выходит из ближайшего цикла или switch — break;
656       Ветка ERigControlAxis::Y
658         Вызывает Transform.SetLocation(FVector(ValueToGet.X, 0.f, ValueToGet.Y))
659         Выходит из ближайшего цикла или switch — break;
661       Ветка ERigControlAxis::Z
663         Вызывает Transform.SetLocation(FVector(ValueToGet.X, ValueToGet.Y, 0.f))
664         Выходит из ближайшего цикла или switch — break;
667     Выходит из ближайшего цикла или switch — break;
669   Ветка ERigControlType::Position
671     Вызывает Transform.SetLocation((FVector)Get<FVector3f>())
672     Выходит из ближайшего цикла или switch — break;
674   Ветка ERigControlType::Scale
676     Вызывает Transform.SetScale3D((FVector)Get<FVector3f>())
677     Выходит из ближайшего цикла или switch — break;
679   Ветка ERigControlType::Rotator
681     Объявляет — const FVector3f RotatorAxes = Get<FVector3f>();
682     Вызывает Transform.SetRotation(FQuat(FRotator::MakeFromEuler((FVector)RotatorAxes)))
683     Выходит из ближайшего цикла или switch — break;
685   Ветка ERigControlType::Transform
687     Записывает в Transform значение Get<FTransform_Float>().ToTransform()
688     Вызывает Transform.NormalizeRotation()
689     Выходит из ближайшего цикла или switch — break;
691   Ветка ERigControlType::TransformNoScale
693     Объявляет — const FTransformNoScale TransformNoScale = Get<FTransformNoScale_Float>().ToTransform();
694     Записывает в Transform значение TransformNoScale
695     Вызывает Transform.NormalizeRotation()
696     Выходит из ближайшего цикла или switch — break;
698   Ветка ERigControlType::EulerTransform
700     Объявляет — const FEulerTransform EulerTransform = Get<FEulerTransform_Float>().ToTransform();
701     Записывает в Transform значение FTransform(EulerTransform.ToFTransform())
702     Вызывает Transform.NormalizeRotation()
703     Выходит из ближайшего цикла или switch — break;
705   Ветка default
707     Вызывает ensure(false)
708     Выходит из ближайшего цикла или switch — break;
711 Возвращает Transform
```

<a id="sym-40395"></a>

## FRigControlValue::SetFromTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 714 · function

```
void FRigControlValue::SetFromTransform(const FTransform & InTransform,ERigControlType InControlType,ERigControlAxis InPrimaryAxis)
```

AST · строки 714–856

```
716 Выбор ветви — switch (InControlType)
718   Ветка ERigControlType::Bool
720     Вызывает Set<bool>(InTransform.GetLocation().X > SMALL_NUMBER)
721     Выходит из ближайшего цикла или switch — break;
723   Ветка ERigControlType::Float
725     Выбор ветви — switch (InPrimaryAxis)
727       Ветка ERigControlAxis::X
729         Вызывает Set<float>(InTransform.GetLocation().X)
730         Выходит из ближайшего цикла или switch — break;
732       Ветка ERigControlAxis::Y
734         Вызывает Set<float>(InTransform.GetLocation().Y)
735         Выходит из ближайшего цикла или switch — break;
737       Ветка ERigControlAxis::Z
739         Вызывает Set<float>(InTransform.GetLocation().Z)
740         Выходит из ближайшего цикла или switch — break;
743     Выходит из ближайшего цикла или switch — break;
745   Ветка ERigControlType::ScaleFloat
747     Вызывает Set<float>(InTransform.GetScale3D().X)
748     Выходит из ближайшего цикла или switch — break;
750   Ветка ERigControlType::Integer
752     Выбор ветви — switch (InPrimaryAxis)
754       Ветка ERigControlAxis::X
756         Вызывает Set<int32>((int32)InTransform.GetLocation().X)
757         Выходит из ближайшего цикла или switch — break;
759       Ветка ERigControlAxis::Y
761         Вызывает Set<int32>((int32)InTransform.GetLocation().Y)
762         Выходит из ближайшего цикла или switch — break;
764       Ветка ERigControlAxis::Z
766         Вызывает Set<int32>((int32)InTransform.GetLocation().Z)
767         Выходит из ближайшего цикла или switch — break;
770     Выходит из ближайшего цикла или switch — break;
772   Ветка ERigControlType::Vector2D
774     Объявляет — const FVector Location = InTransform.GetLocation();
775     Выбор ветви — switch (InPrimaryAxis)
777       Ветка ERigControlAxis::X
779         Вызывает Set<FVector3f>(FVector3f(Location.Y, Location.Z, 0.f))
780         Выходит из ближайшего цикла или switch — break;
782       Ветка ERigControlAxis::Y
784         Вызывает Set<FVector3f>(FVector3f(Location.X, Location.Z, 0.f))
785         Выходит из ближайшего цикла или switch — break;
787       Ветка ERigControlAxis::Z
789         Вызывает Set<FVector3f>(FVector3f(Location.X, Location.Y, 0.f))
790         Выходит из ближайшего цикла или switch — break;
793     Выходит из ближайшего цикла или switch — break;
795   Ветка ERigControlType::Position
797     Вызывает Set<FVector3f>((FVector3f)InTransform.GetLocation())
798     Выходит из ближайшего цикла или switch — break;
800   Ветка ERigControlType::Scale
802     Вызывает Set<FVector3f>((FVector3f)InTransform.GetScale3D())
803     Выходит из ближайшего цикла или switch — break;
805   Ветка ERigControlType::Rotator
808     Объявляет — FRotator CurrentRotator = FRotator::MakeFromEuler((FVector)Get<FVector3f>());
809     Объявляет — FRotator CurrentRotWind, CurrentRotRem;
810     Вызывает CurrentRotator.GetWindingAndRemainder(CurrentRotWind, CurrentRotRem)
813     Объявляет — const FRotator NewRotator = FRotator(InTransform.GetRotation());
814     Объявляет — FRotator DeltaRot = NewRotator - CurrentRotRem;
815     Вызывает DeltaRot.Normalize()
818     Записывает в CurrentRotator значение CurrentRotator + DeltaRot
819     Вызывает Set<FVector3f>((FVector3f)CurrentRotator.Euler())
820     Выходит из ближайшего цикла или switch — break;
822   Ветка ERigControlType::Transform
824     Вызывает Set<FTransform_Float>(InTransform)
825     Выходит из ближайшего цикла или switch — break;
827   Ветка ERigControlType::TransformNoScale
829     Объявляет — const FTransformNoScale NoScale = InTransform;
830     Вызывает Set<FTransformNoScale_Float>(NoScale)
831     Выходит из ближайшего цикла или switch — break;
833   Ветка ERigControlType::EulerTransform
836     Объявляет — FEulerTransform NewTransform(InTransform);
838     Объявляет — const FEulerTransform CurrentEulerTransform = Get<FEulerTransform_Float>().ToTransform();
839     Объявляет — FRotator CurrentWinding;
840     Объявляет — FRotator CurrentRotRemainder;
841     Вызывает CurrentEulerTransform.Rotation.GetWindingAndRemainder(CurrentWinding, CurrentRotRemainder)
842     Объявляет — const FRotator NewRotator = InTransform.GetRotation().Rotator();
843     Объявляет — FRotator DeltaRot = NewRotator - CurrentRotRemainder;
844     Вызывает DeltaRot.Normalize()
845     Объявляет — const FRotator NewRotation(CurrentEulerTransform.Rotation + DeltaRot);
846     Записывает в NewTransform.Rotation значение NewRotation
847     Вызывает Set<FEulerTransform_Float>(NewTransform)
848     Выходит из ближайшего цикла или switch — break;
850   Ветка default
852     Вызывает ensure(false)
853     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-40396"></a>

## FRigControlValue::ApplyLimits

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 858 · function

```
void FRigControlValue::ApplyLimits(const TArray<FRigControlLimitEnabled> & LimitEnabled,ERigControlType InControlType,const FRigControlValue & InMinimumValue,const FRigControlValue & InMaximumValue)
```

AST · строки 858–1075

```
864 Если (LimitEnabled.IsEmpty())
866   Завершает вызов без значения
869 Выбор ветви — switch(InControlType)
871   Ветка ERigControlType::Float
872   Ветка ERigControlType::ScaleFloat
874     Если (LimitEnabled[0].IsOn())
876       Объявляет — float& ValueRef = GetRef<float>();
877       Записывает в ValueRef значение LimitEnabled[0].Apply<float>(ValueRef, InMinimumValue.Get<float>(), InMaximumValue.Get<float>())
879     Выходит из ближайшего цикла или switch — break;
881   Ветка ERigControlType::Integer
883     Если (LimitEnabled[0].IsOn())
885       Объявляет — int32& ValueRef = GetRef<int32>();
886       Записывает в ValueRef значение LimitEnabled[0].Apply<int32>(ValueRef, InMinimumValue.Get<int32>(), InMaximumValue.Get<int32>())
888     Выходит из ближайшего цикла или switch — break;
890   Ветка ERigControlType::Vector2D
892     Если (LimitEnabled.Num() < 2)
894       Завершает вызов без значения
896     Если (LimitEnabled[0].IsOn() || LimitEnabled[1].IsOn())
898       Объявляет — FVector3f& ValueRef = GetRef<FVector3f>();
899       Объявляет — const FVector3f& Min = InMinimumValue.GetRef<FVector3f>();
900       Объявляет — const FVector3f& Max = InMaximumValue.GetRef<FVector3f>();
901       Записывает в ValueRef.X значение LimitEnabled[0].Apply<float>(ValueRef.X, Min.X, Max.X)
902       Записывает в ValueRef.Y значение LimitEnabled[1].Apply<float>(ValueRef.Y, Min.Y, Max.Y)
904     Выходит из ближайшего цикла или switch — break;
906   Ветка ERigControlType::Position
908     Если (LimitEnabled.Num() < 3)
910       Завершает вызов без значения
912     Если (LimitEnabled[0].IsOn() || LimitEnabled[1].IsOn() || LimitEnabled[2].IsOn())
914       Объявляет — FVector3f& ValueRef = GetRef<FVector3f>();
915       Объявляет — const FVector3f& Min = InMinimumValue.GetRef<FVector3f>();
916       Объявляет — const FVector3f& Max = InMaximumValue.GetRef<FVector3f>();
917       Записывает в ValueRef.X значение LimitEnabled[0].Apply<float>(ValueRef.X, Min.X, Max.X)
918       Записывает в ValueRef.Y значение LimitEnabled[1].Apply<float>(ValueRef.Y, Min.Y, Max.Y)
919       Записывает в ValueRef.Z значение LimitEnabled[2].Apply<float>(ValueRef.Z, Min.Z, Max.Z)
921     Выходит из ближайшего цикла или switch — break;
923   Ветка ERigControlType::Scale
925     Если (LimitEnabled.Num() < 3)
927       Завершает вызов без значения
929     Если (LimitEnabled[0].IsOn() || LimitEnabled[1].IsOn() || LimitEnabled[2].IsOn())
931       Объявляет — FVector3f& ValueRef = GetRef<FVector3f>();
932       Объявляет — const FVector3f& Min = InMinimumValue.GetRef<FVector3f>();
933       Объявляет — const FVector3f& Max = InMaximumValue.GetRef<FVector3f>();
934       Записывает в ValueRef.X значение LimitEnabled[0].Apply<float>(ValueRef.X, Min.X, Max.X)
935       Записывает в ValueRef.Y значение LimitEnabled[1].Apply<float>(ValueRef.Y, Min.Y, Max.Y)
936       Записывает в ValueRef.Z значение LimitEnabled[2].Apply<float>(ValueRef.Z, Min.Z, Max.Z)
938     Выходит из ближайшего цикла или switch — break;
940   Ветка ERigControlType::Rotator
942     Если (LimitEnabled.Num() < 3)
944       Завершает вызов без значения
946     Если (LimitEnabled[0].IsOn() || LimitEnabled[1].IsOn() || LimitEnabled[2].IsOn())
948       Объявляет — FVector3f& ValueRef = GetRef<FVector3f>();
949       Объявляет — const FVector3f& Min = InMinimumValue.GetRef<FVector3f>();
950       Объявляет — const FVector3f& Max = InMaximumValue.GetRef<FVector3f>();
951       Записывает в ValueRef.X значение LimitEnabled[0].Apply<float>(ValueRef.X, Min.X, Max.X)
952       Записывает в ValueRef.Y значение LimitEnabled[1].Apply<float>(ValueRef.Y, Min.Y, Max.Y)
953       Записывает в ValueRef.Z значение LimitEnabled[2].Apply<float>(ValueRef.Z, Min.Z, Max.Z)
955     Выходит из ближайшего цикла или switch — break;
957   Ветка ERigControlType::Transform
959     Если (LimitEnabled.Num() < 9)
961       Завершает вызов без значения
964     Объявляет — FTransform_Float& ValueRef = GetRef<FTransform_Float>();
965     Объявляет — const FTransform Min = InMinimumValue.GetRef<FTransform_Float>().ToTransform();
966     Объявляет — const FTransform Max = InMaximumValue.GetRef<FTransform_Float>().ToTransform();
968     Если (LimitEnabled[0].IsOn() || LimitEnabled[1].IsOn() || LimitEnabled[2].IsOn())
970       Записывает в ValueRef.TranslationX значение LimitEnabled[0].Apply<float>(ValueRef.TranslationX, Min.GetLocation().X, Max.GetLocation().X)
971       Записывает в ValueRef.TranslationY значение LimitEnabled[1].Apply<float>(ValueRef.TranslationY, Min.GetLocation().Y, Max.GetLocation().Y)
972       Записывает в ValueRef.TranslationZ значение LimitEnabled[2].Apply<float>(ValueRef.TranslationZ, Min.GetLocation().Z, Max.GetLocation().Z)
974     Если (LimitEnabled[3].IsOn() || LimitEnabled[4].IsOn() || LimitEnabled[5].IsOn())
976       Объявляет — const FRotator Rotator = FQuat(ValueRef.RotationX, ValueRef.RotationY, ValueRef.RotationZ, ValueRef.RotationW).Rotator();
977       Объявляет — const FRotator MinRotator = Min.GetRotation().Rotator();
978       Объявляет — const FRotator MaxRotator = Max.GetRotation().Rotator();
980       Объявляет — FRotator LimitedRotator = Rotator;
981       Записывает в LimitedRotator.Pitch значение LimitEnabled[3].Apply<float>(LimitedRotator.Pitch, MinRotator.Pitch, MaxRotator.Pitch)
982       Записывает в LimitedRotator.Yaw значение LimitEnabled[4].Apply<float>(LimitedRotator.Yaw, MinRotator.Yaw, MaxRotator.Yaw)
983       Записывает в LimitedRotator.Roll значение LimitEnabled[5].Apply<float>(LimitedRotator.Roll, MinRotator.Roll, MaxRotator.Roll)
985       Объявляет — FQuat LimitedQuat(LimitedRotator);
987       Записывает в ValueRef.RotationX значение LimitedQuat.X
988       Записывает в ValueRef.RotationY значение LimitedQuat.Y
989       Записывает в ValueRef.RotationZ значение LimitedQuat.Z
990       Записывает в ValueRef.RotationW значение LimitedQuat.W
992     Если (LimitEnabled[6].IsOn() || LimitEnabled[7].IsOn() || LimitEnabled[8].IsOn())
994       Записывает в ValueRef.ScaleX значение LimitEnabled[6].Apply<float>(ValueRef.ScaleX, Min.GetScale3D().X, Max.GetScale3D().X)
995       Записывает в ValueRef.ScaleY значение LimitEnabled[7].Apply<float>(ValueRef.ScaleY, Min.GetScale3D().Y, Max.GetScale3D().Y)
996       Записывает в ValueRef.ScaleZ значение LimitEnabled[8].Apply<float>(ValueRef.ScaleZ, Min.GetScale3D().Z, Max.GetScale3D().Z)
998     Выходит из ближайшего цикла или switch — break;
1000   Ветка ERigControlType::TransformNoScale
1002     Если (LimitEnabled.Num() < 6)
1004       Завершает вызов без значения
1007     Объявляет — FTransformNoScale_Float& ValueRef = GetRef<FTransformNoScale_Float>();
1008     Объявляет — const FTransformNoScale Min = InMinimumValue.GetRef<FTransformNoScale_Float>().ToTransform();
1009     Объявляет — const FTransformNoScale Max = InMaximumValue.GetRef<FTransformNoScale_Float>().ToTransform();
1011     Если (LimitEnabled[0].IsOn() || LimitEnabled[1].IsOn() || LimitEnabled[2].IsOn())
1013       Записывает в ValueRef.TranslationX значение LimitEnabled[0].Apply<float>(ValueRef.TranslationX, Min.Location.X, Max.Location.X)
1014       Записывает в ValueRef.TranslationY значение LimitEnabled[1].Apply<float>(ValueRef.TranslationY, Min.Location.Y, Max.Location.Y)
1015       Записывает в ValueRef.TranslationZ значение LimitEnabled[2].Apply<float>(ValueRef.TranslationZ, Min.Location.Z, Max.Location.Z)
1017     Если (LimitEnabled[3].IsOn() || LimitEnabled[4].IsOn() || LimitEnabled[5].IsOn())
1019       Объявляет — const FRotator Rotator = FQuat(ValueRef.RotationX, ValueRef.RotationY, ValueRef.RotationZ, ValueRef.RotationW).Rotator();
1020       Объявляет — const FRotator MinRotator = Min.Rotation.Rotator();
1021       Объявляет — const FRotator MaxRotator = Max.Rotation.Rotator();
1023       Объявляет — FRotator LimitedRotator = Rotator;
1024       Записывает в LimitedRotator.Pitch значение LimitEnabled[3].Apply<float>(LimitedRotator.Pitch, MinRotator.Pitch, MaxRotator.Pitch)
1025       Записывает в LimitedRotator.Yaw значение LimitEnabled[4].Apply<float>(LimitedRotator.Yaw, MinRotator.Yaw, MaxRotator.Yaw)
1026       Записывает в LimitedRotator.Roll значение LimitEnabled[5].Apply<float>(LimitedRotator.Roll, MinRotator.Roll, MaxRotator.Roll)
1028       Объявляет — FQuat LimitedQuat(LimitedRotator);
1030       Записывает в ValueRef.RotationX значение LimitedQuat.X
1031       Записывает в ValueRef.RotationY значение LimitedQuat.Y
1032       Записывает в ValueRef.RotationZ значение LimitedQuat.Z
1033       Записывает в ValueRef.RotationW значение LimitedQuat.W
1035     Выходит из ближайшего цикла или switch — break;
1038   Ветка ERigControlType::EulerTransform
1040     Если (LimitEnabled.Num() < 9)
1042       Завершает вызов без значения
1045     Объявляет — FEulerTransform_Float& ValueRef = GetRef<FEulerTransform_Float>();
1046     Объявляет — const FEulerTransform_Float& Min = InMinimumValue.GetRef<FEulerTransform_Float>();
1047     Объявляет — const FEulerTransform_Float& Max = InMaximumValue.GetRef<FEulerTransform_Float>();
1049     Если (LimitEnabled[0].IsOn() || LimitEnabled[1].IsOn() || LimitEnabled[2].IsOn())
1051       Записывает в ValueRef.TranslationX значение LimitEnabled[0].Apply<float>(ValueRef.TranslationX, Min.TranslationX, Max.TranslationX)
1052       Записывает в ValueRef.TranslationY значение LimitEnabled[1].Apply<float>(ValueRef.TranslationY, Min.TranslationY, Max.TranslationY)
1053       Записывает в ValueRef.TranslationZ значение LimitEnabled[2].Apply<float>(ValueRef.TranslationZ, Min.TranslationZ, Max.TranslationZ)
1055     Если (LimitEnabled[3].IsOn() || LimitEnabled[4].IsOn() || LimitEnabled[5].IsOn())
1057       Записывает в ValueRef.RotationPitch значение LimitEnabled[3].Apply<float>(ValueRef.RotationPitch, Min.RotationPitch, Max.RotationPitch)
1058       Записывает в ValueRef.RotationYaw значение LimitEnabled[4].Apply<float>(ValueRef.RotationYaw, Min.RotationYaw, Max.RotationYaw)
1059       Записывает в ValueRef.RotationRoll значение LimitEnabled[5].Apply<float>(ValueRef.RotationRoll, Min.RotationRoll, Max.RotationRoll)
1061     Если (LimitEnabled[6].IsOn() || LimitEnabled[7].IsOn() || LimitEnabled[8].IsOn())
1063       Записывает в ValueRef.ScaleX значение LimitEnabled[6].Apply<float>(ValueRef.ScaleX, Min.ScaleX, Max.ScaleX)
1064       Записывает в ValueRef.ScaleY значение LimitEnabled[7].Apply<float>(ValueRef.ScaleY, Min.ScaleY, Max.ScaleY)
1065       Записывает в ValueRef.ScaleZ значение LimitEnabled[8].Apply<float>(ValueRef.ScaleZ, Min.ScaleZ, Max.ScaleZ)
1067     Выходит из ближайшего цикла или switch — break;
1069   Ветка ERigControlType::Bool
1070   Ветка default
1072     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-40397"></a>

## FRigControlValue::FTransform_Float::FTransform_Float

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1096 · function

```
FRigControlValue::FTransform_Float::FTransform_Float()
```

AST · строки 1096–1099

```
1098 Записывает в *this значение FTransform_Float(FTransform::Identity)
```

<a id="sym-40398"></a>

## FRigControlValue::FTransform_Float::FTransform_Float

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1101 · function

```
FRigControlValue::FTransform_Float::FTransform_Float(const FTransform & InTransform)
```

AST · строки 1101–1116

```
1103 Записывает в RotationX значение InTransform.GetRotation().X
1104 Записывает в RotationY значение InTransform.GetRotation().Y
1105 Записывает в RotationZ значение InTransform.GetRotation().Z
1106 Записывает в RotationW значение InTransform.GetRotation().W
1107 Записывает в TranslationX значение InTransform.GetTranslation().X
1108 Записывает в TranslationY значение InTransform.GetTranslation().Y
1109 Записывает в TranslationZ значение InTransform.GetTranslation().Z
1110 Записывает в ScaleX значение InTransform.GetScale3D().X
1111 Записывает в ScaleY значение InTransform.GetScale3D().Y
1112 Записывает в ScaleZ значение InTransform.GetScale3D().Z
1113 Ветка препроцессора — #if ENABLE_VECTORIZED_TRANSFORM
1114   Записывает в TranslationW значение ScaleW = 0.f
```

<a id="sym-40399"></a>

## FRigControlValue::FTransform_Float::ToTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1118 · function

```
FTransform FRigControlValue::FTransform_Float::ToTransform() const
```

AST · строки 1118–1125

```
1120 Объявляет — FTransform Transform;
1121 Вызывает Transform.SetRotation(FQuat(RotationX, RotationY, RotationZ, RotationW))
1122 Вызывает Transform.SetTranslation(FVector(TranslationX, TranslationY, TranslationZ))
1123 Вызывает Transform.SetScale3D(FVector(ScaleX, ScaleY, ScaleZ))
1124 Возвращает Transform
```

<a id="sym-40400"></a>

## FRigControlValue::FTransform_Float::GetTranslation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1127 · function

```
FVector3f FRigControlValue::FTransform_Float::GetTranslation() const
```

Возвращает результат FVector3f с аргументами TranslationX, TranslationY, TranslationZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1127–1127

```
1127 Возвращает FVector3f(TranslationX, TranslationY, TranslationZ)
```

<a id="sym-40401"></a>

## FRigControlValue::FTransform_Float::GetRotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1128 · function

```
FQuat FRigControlValue::FTransform_Float::GetRotation() const
```

Возвращает результат FQuat с аргументами RotationX, RotationY, RotationZ, RotationW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1128

```
1128 Возвращает FQuat(RotationX, RotationY, RotationZ, RotationW)
```

<a id="sym-40402"></a>

## FRigControlValue::FTransform_Float::GetScale3D

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1129 · function

```
FVector3f FRigControlValue::FTransform_Float::GetScale3D() const
```

Возвращает результат FVector3f с аргументами ScaleX, ScaleY, ScaleZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1129–1129

```
1129 Возвращает FVector3f(ScaleX, ScaleY, ScaleZ)
```

<a id="sym-40403"></a>

## FRigControlValue::FTransformNoScale_Float::FTransformNoScale_Float

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1145 · function

```
FRigControlValue::FTransformNoScale_Float::FTransformNoScale_Float()
```

AST · строки 1145–1148

```
1147 Записывает в *this значение FTransformNoScale_Float(FTransformNoScale::Identity)
```

<a id="sym-40404"></a>

## FRigControlValue::FTransformNoScale_Float::FTransformNoScale_Float

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1150 · function

```
FRigControlValue::FTransformNoScale_Float::FTransformNoScale_Float(const FTransformNoScale & InTransform)
```

AST · строки 1150–1162

```
1152 Записывает в RotationX значение InTransform.Rotation.X
1153 Записывает в RotationY значение InTransform.Rotation.Y
1154 Записывает в RotationZ значение InTransform.Rotation.Z
1155 Записывает в RotationW значение InTransform.Rotation.W
1156 Записывает в TranslationX значение InTransform.Location.X
1157 Записывает в TranslationY значение InTransform.Location.Y
1158 Записывает в TranslationZ значение InTransform.Location.Z
1159 Ветка препроцессора — #if ENABLE_VECTORIZED_TRANSFORM
1160   Записывает в TranslationW значение 0.f
```

<a id="sym-40405"></a>

## FRigControlValue::FTransformNoScale_Float::ToTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1164 · function

```
FTransformNoScale FRigControlValue::FTransformNoScale_Float::ToTransform() const
```

AST · строки 1164–1170

```
1166 Объявляет — FTransformNoScale Transform;
1167 Записывает в Transform.Rotation значение FQuat(RotationX, RotationY, RotationZ, RotationW)
1168 Записывает в Transform.Location значение FVector(TranslationX, TranslationY, TranslationZ)
1169 Возвращает Transform
```

<a id="sym-40406"></a>

## FRigControlValue::FTransformNoScale_Float::GetTranslation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1172 · function

```
FVector3f FRigControlValue::FTransformNoScale_Float::GetTranslation() const
```

Возвращает результат FVector3f с аргументами TranslationX, TranslationY, TranslationZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1172–1172

```
1172 Возвращает FVector3f(TranslationX, TranslationY, TranslationZ)
```

<a id="sym-40407"></a>

## FRigControlValue::FTransformNoScale_Float::GetRotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1173 · function

```
FQuat FRigControlValue::FTransformNoScale_Float::GetRotation() const
```

Возвращает результат FQuat с аргументами RotationX, RotationY, RotationZ, RotationW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1173–1173

```
1173 Возвращает FQuat(RotationX, RotationY, RotationZ, RotationW)
```

<a id="sym-40408"></a>

## FRigControlValue::FEulerTransform_Float::FEulerTransform_Float

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1188 · function

```
FRigControlValue::FEulerTransform_Float::FEulerTransform_Float()
```

AST · строки 1188–1191

```
1190 Записывает в *this значение FEulerTransform_Float(FEulerTransform::Identity)
```

<a id="sym-40409"></a>

## FRigControlValue::FEulerTransform_Float::FEulerTransform_Float

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1193 · function

```
FRigControlValue::FEulerTransform_Float::FEulerTransform_Float(const FEulerTransform & InTransform)
```

AST · строки 1193–1204

```
1195 Записывает в RotationPitch значение InTransform.Rotation.Pitch
1196 Записывает в RotationYaw значение InTransform.Rotation.Yaw
1197 Записывает в RotationRoll значение InTransform.Rotation.Roll
1198 Записывает в TranslationX значение InTransform.Location.X
1199 Записывает в TranslationY значение InTransform.Location.Y
1200 Записывает в TranslationZ значение InTransform.Location.Z
1201 Записывает в ScaleX значение InTransform.Scale.X
1202 Записывает в ScaleY значение InTransform.Scale.Y
1203 Записывает в ScaleZ значение InTransform.Scale.Z
```

<a id="sym-40410"></a>

## FRigControlValue::FEulerTransform_Float::ToTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1206 · function

```
FEulerTransform FRigControlValue::FEulerTransform_Float::ToTransform() const
```

AST · строки 1206–1213

```
1208 Объявляет — FEulerTransform Transform;
1209 Записывает в Transform.Rotation значение FRotator(RotationPitch, RotationYaw, RotationRoll)
1210 Записывает в Transform.Location значение FVector(TranslationX, TranslationY, TranslationZ)
1211 Записывает в Transform.Scale значение FVector(ScaleX, ScaleY, ScaleZ)
1212 Возвращает Transform
```

<a id="sym-40411"></a>

## FRigControlValue::FEulerTransform_Float::GetTranslation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1215 · function

```
FVector3f FRigControlValue::FEulerTransform_Float::GetTranslation() const
```

Возвращает результат FVector3f с аргументами TranslationX, TranslationY, TranslationZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1215

```
1215 Возвращает FVector3f(TranslationX, TranslationY, TranslationZ)
```

<a id="sym-40412"></a>

## FRigControlValue::FEulerTransform_Float::GetRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1216 · function

```
FRotator FRigControlValue::FEulerTransform_Float::GetRotator() const
```

Возвращает результат FRotator с аргументами RotationPitch, RotationYaw, RotationRoll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1216–1216

```
1216 Возвращает FRotator(RotationPitch, RotationYaw, RotationRoll)
```

<a id="sym-40413"></a>

## FRigControlValue::FEulerTransform_Float::GetScale3D

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1217 · function

```
FVector3f FRigControlValue::FEulerTransform_Float::GetScale3D() const
```

Возвращает результат FVector3f с аргументами ScaleX, ScaleY, ScaleZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1217–1217

```
1217 Возвращает FVector3f(ScaleX, ScaleY, ScaleZ)
```

<a id="sym-40414"></a>

## FRigControlValue::Make

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1238 · function

```
FRigControlValue FRigControlValue::Make(FVector2D InValue)
```

AST · строки 1238–1241

```
1240 Возвращает Make<FVector3f>(FVector3f(InValue.X, InValue.Y, 0.f))
```

<a id="sym-40415"></a>

## FRigControlValue::Make

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1244 · function

```
FRigControlValue FRigControlValue::Make(FVector InValue)
```

AST · строки 1244–1247

```
1246 Возвращает Make<FVector3f>((FVector3f)InValue)
```

<a id="sym-40416"></a>

## FRigControlValue::Make

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1250 · function

```
FRigControlValue FRigControlValue::Make(FRotator InValue)
```

AST · строки 1250–1253

```
1252 Возвращает Make<FVector3f>((FVector3f)InValue.Euler())
```

<a id="sym-40417"></a>

## FRigControlValue::Make

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1256 · function

```
FRigControlValue FRigControlValue::Make(FTransform InValue)
```

AST · строки 1256–1259

```
1258 Возвращает Make<FTransform_Float>(InValue)
```

<a id="sym-40418"></a>

## FRigControlValue::Make

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1262 · function

```
FRigControlValue FRigControlValue::Make(FTransformNoScale InValue)
```

AST · строки 1262–1265

```
1264 Возвращает Make<FTransformNoScale_Float>(InValue)
```

<a id="sym-40419"></a>

## FRigControlValue::Make

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1268 · function

```
FRigControlValue FRigControlValue::Make(FEulerTransform InValue)
```

AST · строки 1268–1271

```
1270 Возвращает Make<FEulerTransform_Float>(InValue)
```

<a id="sym-40420"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1274 · function

```
FString FRigControlValue::ToString() const
```

Границы Ctags · строки 1274–1280

```
1276 Объявляет — const bool Value = Get<bool>();
1277 Объявляет — static const TCHAR* True = TEXT("True");
1278 Объявляет — static const TCHAR* False = TEXT("False");
1279 Возвращает Value ? True : False
```

<a id="sym-40421"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1283 · function

```
FString FRigControlValue::ToString() const
```

Границы Ctags · строки 1283–1287

```
1285 Объявляет — const int32 Value = Get<int32>();
1286 Возвращает FString::FromInt(Value)
```

<a id="sym-40422"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1290 · function

```
FString FRigControlValue::ToString() const
```

Границы Ctags · строки 1290–1294

```
1292 Объявляет — const float Value = Get<float>();
1293 Возвращает FString::SanitizeFloat(Value)
```

<a id="sym-40423"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1297 · function

```
FString FRigControlValue::ToString() const
```

Границы Ctags · строки 1297–1303

```
1299 Объявляет — FVector3f Value = GetRef<FVector3f>();
1300 Объявляет — FString Result;
1301 Вызывает TBaseStructure<FVector>::Get()->ExportText(Result, &Value, nullptr, nullptr, PPF_None, nullptr)
1302 Возвращает Result
```

<a id="sym-40424"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1306 · function

```
FString FRigControlValue::ToString() const
```

Границы Ctags · строки 1306–1313

```
1308 Объявляет — const FVector3f Value = GetRef<FVector3f>();
1309 Объявляет — FVector2D Value2D(Value.X, Value.Y);
1310 Объявляет — FString Result;
1311 Вызывает TBaseStructure<FVector2D>::Get()->ExportText(Result, &Value2D, nullptr, nullptr, PPF_None, nullptr)
1312 Возвращает Result
```

<a id="sym-40425"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1316 · function

```
FString FRigControlValue::ToString() const
```

Границы Ctags · строки 1316–1322

```
1318 Объявляет — FRotator Value = FRotator::MakeFromEuler((FVector)GetRef<FVector3f>());
1319 Объявляет — FString Result;
1320 Вызывает TBaseStructure<FRotator>::Get()->ExportText(Result, &Value, nullptr, nullptr, PPF_None, nullptr)
1321 Возвращает Result
```

<a id="sym-40426"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1325 · function

```
FString FRigControlValue::ToString() const
```

Границы Ctags · строки 1325–1331

```
1327 Объявляет — FTransform Value = GetRef<FTransform_Float>().ToTransform();
1328 Объявляет — FString Result;
1329 Вызывает TBaseStructure<FTransform>::Get()->ExportText(Result, &Value, nullptr, nullptr, PPF_None, nullptr)
1330 Возвращает Result
```

<a id="sym-40427"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1334 · function

```
FString FRigControlValue::ToString() const
```

Границы Ctags · строки 1334–1340

```
1336 Объявляет — FTransformNoScale Value = GetRef<FTransformNoScale_Float>().ToTransform();
1337 Объявляет — FString Result;
1338 Вызывает TBaseStructure<FTransformNoScale>::Get()->ExportText(Result, &Value, nullptr, nullptr, PPF_None, nullptr)
1339 Возвращает Result
```

<a id="sym-40428"></a>

## FRigControlValue::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1343 · function

```
FString FRigControlValue::ToString() const
```

Границы Ctags · строки 1343–1349

```
1345 Объявляет — FEulerTransform Value = GetRef<FEulerTransform_Float>().ToTransform();
1346 Объявляет — FString Result;
1347 Вызывает TBaseStructure<FEulerTransform>::Get()->ExportText(Result, &Value, nullptr, nullptr, PPF_None, nullptr)
1348 Возвращает Result
```

<a id="sym-40429"></a>

## FRigControlValue::SetFromString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1352 · function

```
FVector FRigControlValue::SetFromString(const FString & InString)
```

Границы Ctags · строки 1352–1358

```
1354 Объявляет — FVector Value;
1355 Вызывает TBaseStructure<FVector>::Get()->ImportText(*InString, &Value, nullptr, PPF_None, nullptr, TBaseStructure<FVector>::Get()->GetName())
1356 Вызывает Set<FVector3f>((FVector3f)Value)
1357 Возвращает Value
```

<a id="sym-40430"></a>

## FRigControlValue::SetFromString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1361 · function

```
FQuat FRigControlValue::SetFromString(const FString & InString)
```

Границы Ctags · строки 1361–1367

```
1363 Объявляет — FQuat Value;
1364 Вызывает TBaseStructure<FQuat>::Get()->ImportText(*InString, &Value, nullptr, PPF_None, nullptr, TBaseStructure<FQuat>::Get()->GetName())
1365 Вызывает Set<FVector3f>((FVector3f)Value.Rotator().Euler())
1366 Возвращает Value
```

<a id="sym-40431"></a>

## FRigControlValue::SetFromString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1370 · function

```
FRotator FRigControlValue::SetFromString(const FString & InString)
```

Границы Ctags · строки 1370–1376

```
1372 Объявляет — FRotator Value;
1373 Вызывает TBaseStructure<FRotator>::Get()->ImportText(*InString, &Value, nullptr, PPF_None, nullptr, TBaseStructure<FRotator>::Get()->GetName())
1374 Вызывает Set<FVector3f>((FVector3f)Value.Euler())
1375 Возвращает Value
```

<a id="sym-40432"></a>

## FRigControlValue::SetFromString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1379 · function

```
FTransform FRigControlValue::SetFromString(const FString & InString)
```

Границы Ctags · строки 1379–1385

```
1381 Объявляет — FTransform Value;
1382 Вызывает TBaseStructure<FTransform>::Get()->ImportText(*InString, &Value, nullptr, PPF_None, nullptr, TBaseStructure<FTransform>::Get()->GetName())
1383 Вызывает Set<FTransform_Float>(Value)
1384 Возвращает Value
```

<a id="sym-40433"></a>

## FRigControlValue::SetFromString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1388 · function

```
FTransformNoScale FRigControlValue::SetFromString(const FString & InString)
```

Границы Ctags · строки 1388–1394

```
1390 Объявляет — FTransformNoScale Value;
1391 Вызывает TBaseStructure<FTransformNoScale>::Get()->ImportText(*InString, &Value, nullptr, PPF_None, nullptr, TBaseStructure<FTransformNoScale>::Get()->GetName())
1392 Вызывает Set<FTransformNoScale_Float>(Value)
1393 Возвращает Value
```

<a id="sym-40434"></a>

## FRigControlValue::SetFromString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1397 · function

```
FEulerTransform FRigControlValue::SetFromString(const FString & InString)
```

Границы Ctags · строки 1397–1403

```
1399 Объявляет — FEulerTransform Value;
1400 Вызывает TBaseStructure<FEulerTransform>::Get()->ImportText(*InString, &Value, nullptr, PPF_None, nullptr, TBaseStructure<FEulerTransform>::Get()->GetName())
1401 Вызывает Set<FEulerTransform_Float>(Value)
1402 Возвращает Value
```

<a id="sym-40435"></a>

## FRigControlModifiedContext::FRigControlModifiedContext

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1457 · function

```
FRigControlModifiedContext::FRigControlModifiedContext()
```

AST · строки 1457–1462

```
1458 Инициализирует — : SetKey(EControlRigSetKey::DoNotCare) , KeyMask((uint32)EControlRigContextChannelToKey::AllTransform) , LocalTime(FLT_MAX) , EventName(NAME_None)
1462 Пустое тело функции.
```

<a id="sym-40436"></a>

## FRigControlModifiedContext::FRigControlModifiedContext

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1464 · function

```
FRigControlModifiedContext::FRigControlModifiedContext(EControlRigSetKey InSetKey)
```

AST · строки 1464–1469

```
1465 Инициализирует — : SetKey(InSetKey) , KeyMask((uint32)EControlRigContextChannelToKey::AllTransform) , LocalTime(FLT_MAX) , EventName(NAME_None)
1469 Пустое тело функции.
```

<a id="sym-40437"></a>

## FRigControlModifiedContext::FRigControlModifiedContext

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1471 · function

```
FRigControlModifiedContext::FRigControlModifiedContext(EControlRigSetKey InSetKey,float InLocalTime,const FName & InEventName=NAME_None,EControlRigContextChannelToKey InKeyMask=EControlRigContextChannelToKey::AllTransform)
```

AST · строки 1471–1476

```
1472 Инициализирует — : SetKey(InSetKey) , KeyMask((uint32)InKeyMask) , LocalTime(InLocalTime) , EventName(InEventName)
1476 Пустое тело функции.
```

<a id="sym-40438"></a>

## FRigHierarchyModulePath::FRigHierarchyModulePath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1492 · function

```
FRigHierarchyModulePath::FRigHierarchyModulePath()
```

AST · строки 1492–1494

```
1493 Инициализирует — : ModulePath()
1494 Пустое тело функции.
```

<a id="sym-40439"></a>

## FRigHierarchyModulePath::FRigHierarchyModulePath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1496 · function

```
FRigHierarchyModulePath::FRigHierarchyModulePath(const FString & InModulePath)
```

AST · строки 1496–1498

```
1497 Инициализирует — : ModulePath(InModulePath)
1498 Пустое тело функции.
```

<a id="sym-40440"></a>

## FRigHierarchyModulePath::FRigHierarchyModulePath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1500 · function

```
FRigHierarchyModulePath::FRigHierarchyModulePath(const FName & InModulePathFName)
```

AST · строки 1500–1502

```
1501 Инициализирует — : ModulePath(InModulePathFName.IsNone() ? FString() : InModulePathFName.ToString())
1502 Пустое тело функции.
```

<a id="sym-40441"></a>

## FRigHierarchyModulePath::FRigHierarchyModulePath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1504 · function

```
FRigHierarchyModulePath::FRigHierarchyModulePath(const TCHAR * InModulePath)
```

AST · строки 1504–1506

```
1505 Инициализирует — : ModulePath(InModulePath)
1506 Пустое тело функции.
```

<a id="sym-40442"></a>

## FRigHierarchyModulePath::FRigHierarchyModulePath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1509 · function

```
FRigHierarchyModulePath::FRigHierarchyModulePath(const StringTypeA & InModuleName,const StringTypeB & InElementName)
```

AST · строки 1509–1513

```
1510 Инициализирует — : ModulePath()
1512 Записывает в *this значение Join(InModuleName, InElementName)
```

<a id="sym-40443"></a>

## FRigHierarchyModulePath::IsEmpty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1515 · function

```
bool FRigHierarchyModulePath::IsEmpty() const
```

Возвращает результат ModulePath.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1515–1518

```
1517 Возвращает ModulePath.IsEmpty()
```

<a id="sym-40444"></a>

## FRigHierarchyModulePath::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1520 · prototype

```
UE_API bool FRigHierarchyModulePath::IsValid() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36207)

<a id="sym-40445"></a>

## FRigHierarchyModulePath::UsesNameSpaceFormat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1521 · prototype

```
UE_API bool FRigHierarchyModulePath::UsesNameSpaceFormat() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36208)

<a id="sym-40446"></a>

## FRigHierarchyModulePath::UsesModuleNameFormat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1522 · prototype

```
UE_API bool FRigHierarchyModulePath::UsesModuleNameFormat() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36209)

<a id="sym-40447"></a>

## FRigHierarchyModulePath::operator const FString&

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1524 · function

```
FRigHierarchyModulePath::operator const FString&() const
```

Границы Ctags · строки 1524–1527

```
1526 Возвращает ModulePath
```

<a id="sym-40448"></a>

## FRigHierarchyModulePath::GetPath

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1529 · function

```
const FString & FRigHierarchyModulePath::GetPath() const
```

Границы Ctags · строки 1529–1532

```
1531 Возвращает ModulePath
```

<a id="sym-40449"></a>

## FRigHierarchyModulePath::GetPathFName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1534 · prototype

```
UE_API FName FRigHierarchyModulePath::GetPathFName() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36210)

<a id="sym-40450"></a>

## FRigHierarchyModulePath::GetModuleName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1536 · prototype

```
UE_API FStringView FRigHierarchyModulePath::GetModuleName() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36211)

<a id="sym-40451"></a>

## FRigHierarchyModulePath::GetModuleNameString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1537 · prototype

```
UE_API const FString & FRigHierarchyModulePath::GetModuleNameString() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36212)

<a id="sym-40452"></a>

## FRigHierarchyModulePath::GetModuleFName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1538 · prototype

```
UE_API const FName & FRigHierarchyModulePath::GetModuleFName() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36213)

<a id="sym-40453"></a>

## FRigHierarchyModulePath::GetModulePrefix

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1539 · prototype

```
UE_API FStringView FRigHierarchyModulePath::GetModulePrefix() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36214)

<a id="sym-40454"></a>

## FRigHierarchyModulePath::GetModulePrefixString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1540 · prototype

```
UE_API FString FRigHierarchyModulePath::GetModulePrefixString() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36215)

<a id="sym-40455"></a>

## FRigHierarchyModulePath::GetElementName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1541 · prototype

```
UE_API FStringView FRigHierarchyModulePath::GetElementName() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36216)

<a id="sym-40456"></a>

## FRigHierarchyModulePath::GetElementNameString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1542 · prototype

```
UE_API const FString & FRigHierarchyModulePath::GetElementNameString() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36217)

<a id="sym-40457"></a>

## FRigHierarchyModulePath::GetElementFName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1543 · prototype

```
UE_API const FName & FRigHierarchyModulePath::GetElementFName() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36218)

<a id="sym-40458"></a>

## FRigHierarchyModulePath::HasModuleName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1546 · function

```
bool FRigHierarchyModulePath::HasModuleName(const StringType & InModuleNameString) const
```

AST · строки 1546–1549

```
1548 Возвращает GetModuleName().Equals(InModuleNameString, ESearchCase::IgnoreCase)
```

<a id="sym-40459"></a>

## FRigHierarchyModulePath::HasElementName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1552 · function

```
bool FRigHierarchyModulePath::HasElementName(const StringType & InElementNameString) const
```

AST · строки 1552–1555

```
1554 Возвращает GetElementName().Equals(InElementNameString, ESearchCase::IgnoreCase)
```

<a id="sym-40460"></a>

## FRigHierarchyModulePath::SetModuleName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1558 · function

```
bool FRigHierarchyModulePath::SetModuleName(const StringType & InModuleNameString)
```

AST · строки 1558–1566

```
1560 Если (!HasModuleName(InModuleNameString))
1562   Записывает в *this значение Join(InModuleNameString, GetElementNameString())
1563   Возвращает true
1565 Возвращает false
```

<a id="sym-40461"></a>

## FRigHierarchyModulePath::SetElementName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1569 · function

```
bool FRigHierarchyModulePath::SetElementName(const StringType & InElementNameString)
```

AST · строки 1569–1577

```
1571 Если (!HasElementName(InElementNameString))
1573   Записывает в *this значение Join(GetModuleNameString(), InElementNameString)
1574   Возвращает true
1576 Возвращает false
```

<a id="sym-40462"></a>

## FRigHierarchyModulePath::ReplaceModuleNameInline

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1580 · function

```
bool FRigHierarchyModulePath::ReplaceModuleNameInline(const StringType & InOldModuleName,const StringType & InNewModuleName)
```

AST · строки 1580–1588

```
1582 Если (HasModuleName(InOldModuleName))
1584   Записывает в *this значение Join(InNewModuleName, GetElementNameString())
1585   Возвращает true
1587 Возвращает false
```

<a id="sym-40463"></a>

## FRigHierarchyModulePath::ReplaceModuleName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1591 · function

```
FRigHierarchyModulePath FRigHierarchyModulePath::ReplaceModuleName(const StringType & InOldModuleName,const StringType & InNewModuleName) const
```

AST · строки 1591–1596

```
1593 Объявляет — FRigHierarchyModulePath Result = *this;
1594 Вызывает Result.ReplaceModuleNameInline<StringType>(InOldModuleName, InNewModuleName)
1595 Возвращает Result
```

<a id="sym-40464"></a>

## FRigHierarchyModulePath::ReplaceModuleName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1599 · function

```
FRigHierarchyModulePath FRigHierarchyModulePath::ReplaceModuleName(const StringType & InNewModuleName) const
```

AST · строки 1599–1604

```
1601 Объявляет — FRigHierarchyModulePath Result = *this;
1602 Вызывает Result.SetModuleName(InNewModuleName)
1603 Возвращает Result
```

<a id="sym-40465"></a>

## FRigHierarchyModulePath::ReplaceElementNameInline

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1607 · function

```
bool FRigHierarchyModulePath::ReplaceElementNameInline(const StringType & InOldElementName,const StringType & InNewElementName)
```

AST · строки 1607–1615

```
1609 Если (HasElementName(InOldElementName))
1611   Записывает в *this значение Join(GetModuleNameString(), InNewElementName)
1612   Возвращает true
1614 Возвращает false
```

<a id="sym-40466"></a>

## FRigHierarchyModulePath::ReplaceElementName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1618 · function

```
FRigHierarchyModulePath FRigHierarchyModulePath::ReplaceElementName(const StringType & InOldElementName,const StringType & InNewElementName) const
```

AST · строки 1618–1623

```
1620 Объявляет — FRigHierarchyModulePath Result = *this;
1621 Вызывает Result.ReplaceElementNameInline(InOldElementName, InNewElementName)
1622 Возвращает Result
```

<a id="sym-40467"></a>

## FRigHierarchyModulePath::ReplaceElementName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1626 · function

```
FRigHierarchyModulePath FRigHierarchyModulePath::ReplaceElementName(const StringType & InNewElementName) const
```

AST · строки 1626–1631

```
1628 Объявляет — FRigHierarchyModulePath Result = *this;
1629 Вызывает Result.SetElementName(InNewElementName)
1630 Возвращает Result
```

<a id="sym-40468"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1633 · function

```
uint32 GetTypeHash(const FRigHierarchyModulePath & InModulePath)
```

AST · строки 1633–1636

```
1635 Возвращает GetTypeHash(InModulePath.ModulePath.ToLower())
```

<a id="sym-40469"></a>

## FRigHierarchyModulePath::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1638 · function

```
bool FRigHierarchyModulePath::operator ==(const FRigHierarchyModulePath & InOther) const
```

AST · строки 1638–1641

```
1640 Возвращает ModulePath.ToLower() == InOther.ModulePath.ToLower()
```

<a id="sym-40470"></a>

## FRigHierarchyModulePath::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1643 · function

```
bool FRigHierarchyModulePath::operator ==(const FString & InOther) const
```

AST · строки 1643–1646

```
1645 Возвращает ModulePath.ToLower() == InOther.ToLower()
```

<a id="sym-40471"></a>

## FRigHierarchyModulePath::Split

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1648 · prototype

```
UE_API bool FRigHierarchyModulePath::Split(FStringView * OutModuleName,FStringView * OutElementName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36221)

<a id="sym-40472"></a>

## FRigHierarchyModulePath::Split

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1649 · prototype

```
UE_API bool FRigHierarchyModulePath::Split(FString * OutModuleName,FString * OutElementName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36222)

<a id="sym-40473"></a>

## FRigHierarchyModulePath::ConvertToModuleNameFormat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1651 · prototype

```
UE_API FRigHierarchyModulePath FRigHierarchyModulePath::ConvertToModuleNameFormat(const TMap<FRigHierarchyModulePath,FName> * InModulePathToModuleName=nullptr) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36223)

<a id="sym-40474"></a>

## FRigHierarchyModulePath::ConvertToModuleNameFormatInline

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1652 · prototype

```
UE_API bool FRigHierarchyModulePath::ConvertToModuleNameFormatInline(const TMap<FRigHierarchyModulePath,FName> * InModulePathToModuleName=nullptr)
```

[Разбор связанной реализации](symbols-0037.md#sym-36224)

<a id="sym-40475"></a>

## FRigHierarchyModulePath::Join

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1661 · prototype

```
UE_API FRigHierarchyModulePath FRigHierarchyModulePath::Join(const FString & InModuleName,const FString & InElementName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36219)

<a id="sym-40476"></a>

## FRigHierarchyModulePath::Join

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1662 · prototype

```
UE_API FRigHierarchyModulePath FRigHierarchyModulePath::Join(const FName & InModuleFName,const FName & InElementFName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36220)

<a id="sym-40477"></a>

## FRigHierarchyModulePath::HasModuleName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1674 · function

```
bool FRigHierarchyModulePath::HasModuleName(const FName & InModuleFName) const
```

Границы Ctags · строки 1674–1681

```
1676 Если (InModuleFName.IsNone())
1678   Возвращает false
1680 Возвращает GetModuleFName() == InModuleFName
```

<a id="sym-40478"></a>

## FRigHierarchyModulePath::HasElementName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1684 · function

```
bool FRigHierarchyModulePath::HasElementName(const FName & InElementFName) const
```

Границы Ctags · строки 1684–1691

```
1686 Если (InElementFName.IsNone())
1688   Возвращает false
1690 Возвращает GetElementFName() == InElementFName
```

<a id="sym-40479"></a>

## FRigHierarchyModulePath::SetModuleName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1694 · function

```
bool FRigHierarchyModulePath::SetModuleName(const FName & InModuleFName)
```

Границы Ctags · строки 1694–1702

```
1696 Если (!HasModuleName(InModuleFName))
1698   Записывает в *this значение Join(InModuleFName, GetElementFName())
1699   Возвращает true
1701 Возвращает false
```

<a id="sym-40480"></a>

## FRigHierarchyModulePath::SetElementName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1705 · function

```
bool FRigHierarchyModulePath::SetElementName(const FName & InElementFName)
```

Границы Ctags · строки 1705–1713

```
1707 Если (!HasElementName(InElementFName))
1709   Записывает в *this значение Join(GetModuleFName(), InElementFName)
1710   Возвращает true
1712 Возвращает false
```

<a id="sym-40481"></a>

## FRigHierarchyModulePath::ReplaceModuleNameInline

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1716 · function

```
bool FRigHierarchyModulePath::ReplaceModuleNameInline(const FName & InOldModuleFName,const FName & InNewModuleFName)
```

Границы Ctags · строки 1716–1724

```
1718 Если (HasModuleName(InOldModuleFName))
1720   Записывает в *this значение Join(InNewModuleFName, GetElementFName())
1721   Возвращает true
1723 Возвращает false
```

<a id="sym-40482"></a>

## FRigHierarchyModulePath::ReplaceElementNameInline

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1727 · function

```
bool FRigHierarchyModulePath::ReplaceElementNameInline(const FName & InOldElementFName,const FName & InNewElementFName)
```

Границы Ctags · строки 1727–1735

```
1729 Если (HasElementName(InOldElementFName))
1731   Записывает в *this значение Join(GetModuleFName(), InNewElementFName)
1732   Возвращает true
1734 Возвращает false
```

<a id="sym-40483"></a>

## FRigElementTypeHelper::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1742 · function

```
uint32 FRigElementTypeHelper::Add(uint32 InMasks,ERigElementType InType)
```

AST · строки 1742–1745

```
1744 Возвращает InMasks & (uint32)InType
```

<a id="sym-40484"></a>

## FRigElementTypeHelper::Remove

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1747 · function

```
uint32 FRigElementTypeHelper::Remove(uint32 InMasks,ERigElementType InType)
```

AST · строки 1747–1750

```
1749 Возвращает InMasks & ~((uint32)InType)
```

<a id="sym-40485"></a>

## FRigElementTypeHelper::ToMask

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1752 · function

```
uint32 FRigElementTypeHelper::ToMask(ERigElementType InType)
```

AST · строки 1752–1755

```
1754 Возвращает (uint32)InType
```

<a id="sym-40486"></a>

## FRigElementTypeHelper::DoesHave

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1757 · function

```
bool FRigElementTypeHelper::DoesHave(uint32 InMasks,ERigElementType InType)
```

AST · строки 1757–1760

```
1759 Возвращает (InMasks & (uint32)InType) != 0
```

<a id="sym-40487"></a>

## FRigElementKey::FRigElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1776 · function

```
FRigElementKey::FRigElementKey(const ERigElementType InType=ERigElementType::None)
```

AST · строки 1776–1779

```
1777 Инициализирует — : Type(InType) , Name(NAME_None)
1779 Пустое тело функции.
```

<a id="sym-40488"></a>

## FRigElementKey::FRigElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1781 · function

```
FRigElementKey::FRigElementKey(const FName & InName,const ERigElementType InType)
```

AST · строки 1781–1784

```
1782 Инициализирует — : Type(InType) , Name(InName)
1784 Пустое тело функции.
```

<a id="sym-40489"></a>

## FRigElementKey::FRigElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1786 · function

```
FRigElementKey::FRigElementKey(const FString & InKeyString)
```

AST · строки 1786–1796

```
1788 Объявляет — FString TypeStr, NameStr;
1789 Вызывает verify(InKeyString.Split(TEXT("("), &TypeStr, &NameStr))
1790 Вызывает NameStr.RemoveFromEnd(TEXT(")"))
1791 Записывает в Name значение *NameStr
1793 Объявляет — const UEnum* ElementTypeEnum = StaticEnum<ERigElementType>();
1794 Записывает в Type значение (ERigElementType)ElementTypeEnum->GetValueByName(*TypeStr)
1795 Вызывает check(Type > ERigElementType::None && Type < ERigElementType::All)
```

<a id="sym-40490"></a>

## FRigElementKey::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1798 · prototype

```
UE_API void FRigElementKey::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36225)

<a id="sym-40491"></a>

## FRigElementKey::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1799 · prototype

```
UE_API void FRigElementKey::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36226)

<a id="sym-40492"></a>

## FRigElementKey::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1800 · prototype

```
UE_API void FRigElementKey::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36227)

<a id="sym-40493"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1801 · function

```
FArchive & operator <<(FArchive & Ar,FRigElementKey & P)
```

Границы Ctags · строки 1801–1805

```
1803 Вызывает P.Serialize(Ar)
1804 Возвращает Ar
```

<a id="sym-40494"></a>

## FRigElementKey::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1807 · function

```
bool FRigElementKey::IsValid() const
```

AST · строки 1807–1810

```
1809 Возвращает Name.IsValid() && Name != NAME_None && Type != ERigElementType::None
```

<a id="sym-40495"></a>

## FRigElementKey::operator bool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1812 · function

```
FRigElementKey::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1812–1815

```
1814 Возвращает IsValid()
```

<a id="sym-40496"></a>

## FRigElementKey::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1817 · function

```
void FRigElementKey::Reset()
```

AST · строки 1817–1821

```
1819 Записывает в Type значение ERigElementType::Curve
1820 Записывает в Name значение NAME_None
```

<a id="sym-40497"></a>

## FRigElementKey::IsTypeOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1823 · function

```
bool FRigElementKey::IsTypeOf(ERigElementType InElementType) const
```

AST · строки 1823–1826

```
1825 Возвращает ((uint8)InElementType & (uint8)Type) == (uint8)Type
```

<a id="sym-40498"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1828 · function

```
uint32 GetTypeHash(const FRigElementKey & Key)
```

AST · строки 1828–1831

```
1830 Возвращает GetTypeHash(Key.Name) * 10 + (uint32)Key.Type
```

<a id="sym-40499"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1833 · function

```
uint32 GetTypeHash(const TArrayView<const FRigElementKey> & Keys)
```

AST · строки 1833–1841

```
1835 Объявляет — uint32 Hash = (uint32)(Keys.Num() * 17 + 3);
1836 Перебор — for (const FRigElementKey& Key : Keys)
1838   Обновляет Hash операцией += с GetTypeHash(Key)
1840 Возвращает Hash
```

<a id="sym-40500"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1843 · function

```
uint32 GetTypeHash(const TArray<FRigElementKey> & Keys)
```

AST · строки 1843–1846

```
1845 Возвращает GetTypeHash(TArrayView<const FRigElementKey>(Keys.GetData(), Keys.Num()))
```

<a id="sym-40501"></a>

## FRigElementKey::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1848 · function

```
bool FRigElementKey::operator ==(const FRigElementKey & Other) const
```

AST · строки 1848–1851

```
1850 Возвращает Name == Other.Name && Type == Other.Type
```

<a id="sym-40502"></a>

## FRigElementKey::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1853 · function

```
bool FRigElementKey::operator !=(const FRigElementKey & Other) const
```

AST · строки 1853–1856

```
1855 Возвращает Name != Other.Name || Type != Other.Type
```

<a id="sym-40503"></a>

## FRigElementKey::operator <

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1858 · function

```
bool FRigElementKey::operator <(const FRigElementKey & Other) const
```

AST · строки 1858–1865

```
1860 Если (Type < Other.Type)
1862   Возвращает true
1864 Возвращает Name.LexicalLess(Other.Name)
```

<a id="sym-40504"></a>

## FRigElementKey::operator >

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1867 · function

```
bool FRigElementKey::operator >(const FRigElementKey & Other) const
```

AST · строки 1867–1874

```
1869 Если (Type > Other.Type)
1871   Возвращает true
1873 Возвращает Other.Name.LexicalLess(Name)
```

<a id="sym-40505"></a>

## FRigElementKey::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1876 · function

```
FString FRigElementKey::ToString() const
```

AST · строки 1876–1911

```
1878 Выбор ветви — switch (Type)
1880   Ветка ERigElementType::Bone
1882     Возвращает FString::Printf(TEXT("Bone(%s)"), *Name.ToString())
1884   Ветка ERigElementType::Null
1886     Возвращает FString::Printf(TEXT("Null(%s)"), *Name.ToString())
1888   Ветка ERigElementType::Control
1890     Возвращает FString::Printf(TEXT("Control(%s)"), *Name.ToString())
1892   Ветка ERigElementType::Curve
1894     Возвращает FString::Printf(TEXT("Curve(%s)"), *Name.ToString())
1896   Ветка ERigElementType::Reference
1898     Возвращает FString::Printf(TEXT("Reference(%s)"), *Name.ToString())
1900   Ветка ERigElementType::Connector
1902     Возвращает FString::Printf(TEXT("Connector(%s)"), *Name.ToString())
1904   Ветка ERigElementType::Socket
1906     Возвращает FString::Printf(TEXT("Socket(%s)"), *Name.ToString())
1910 Возвращает FString()
```

<a id="sym-40506"></a>

## FRigElementKey::ToPythonString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1913 · prototype

```
UE_API FString FRigElementKey::ToPythonString() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36228)

<a id="sym-40507"></a>

## FRigElementKey::ConvertToModuleNameFormat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1915 · prototype

```
UE_API FRigElementKey FRigElementKey::ConvertToModuleNameFormat(const TMap<FRigHierarchyModulePath,FName> * InModulePathToModuleName=nullptr) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36229)

<a id="sym-40508"></a>

## FRigElementKey::ConvertToModuleNameFormatInline

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1916 · prototype

```
UE_API bool FRigElementKey::ConvertToModuleNameFormatInline(const TMap<FRigHierarchyModulePath,FName> * InModulePathToModuleName=nullptr)
```

[Разбор связанной реализации](symbols-0037.md#sym-36230)

<a id="sym-40509"></a>

## FRigComponentKey::FRigComponentKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1933 · function

```
FRigComponentKey::FRigComponentKey()
```

AST · строки 1933–1937

```
1934 Инициализирует — : ElementKey() , Name(NAME_None)
1936 Пустое тело функции.
```

<a id="sym-40510"></a>

## FRigComponentKey::FRigComponentKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1939 · function

```
FRigComponentKey::FRigComponentKey(const FRigElementKey & InElementKey,const FName & InName)
```

AST · строки 1939–1942

```
1940 Инициализирует — : ElementKey(InElementKey) , Name(InName)
1942 Пустое тело функции.
```

<a id="sym-40511"></a>

## FRigComponentKey::FRigComponentKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1944 · function

```
FRigComponentKey::FRigComponentKey(const FString & InKeyString)
```

AST · строки 1944–1953

```
1946 Объявляет — FString KeyString = InKeyString;
1947 Вызывает KeyString.RemoveFromStart(TEXT("Component("))
1948 Вызывает KeyString.RemoveFromEnd(TEXT(")"))
1949 Объявляет — FString NameStr, ElementKeyStr;
1950 Вызывает verify(KeyString.Split(TEXT(","), &NameStr, &ElementKeyStr))
1951 Записывает в Name значение *NameStr
1952 Записывает в ElementKey значение FRigElementKey(ElementKeyStr)
```

<a id="sym-40512"></a>

## FRigComponentKey::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1955 · prototype

```
UE_API void FRigComponentKey::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36231)

<a id="sym-40513"></a>

## FRigComponentKey::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1956 · prototype

```
UE_API void FRigComponentKey::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36232)

<a id="sym-40514"></a>

## FRigComponentKey::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1957 · prototype

```
UE_API void FRigComponentKey::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36233)

<a id="sym-40515"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1958 · function

```
FArchive & operator <<(FArchive & Ar,FRigComponentKey & P)
```

Границы Ctags · строки 1958–1962

```
1960 Вызывает P.Serialize(Ar)
1961 Возвращает Ar
```

<a id="sym-40516"></a>

## FRigComponentKey::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1964 · prototype

```
UE_API bool FRigComponentKey::IsValid() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36234)

<a id="sym-40517"></a>

## FRigComponentKey::operator bool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1966 · function

```
FRigComponentKey::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1966–1969

```
1968 Возвращает IsValid()
```

<a id="sym-40518"></a>

## FRigComponentKey::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1971 · function

```
void FRigComponentKey::Reset()
```

AST · строки 1971–1975

```
1973 Вызывает ElementKey.Reset()
1974 Записывает в Name значение NAME_None
```

<a id="sym-40519"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1977 · function

```
uint32 GetTypeHash(const FRigComponentKey & Key)
```

AST · строки 1977–1980

```
1979 Возвращает GetTypeHash(Key.Name) * 15 + GetTypeHash(Key.ElementKey)
```

<a id="sym-40520"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1982 · function

```
uint32 GetTypeHash(const TArrayView<const FRigComponentKey> & Keys)
```

AST · строки 1982–1990

```
1984 Объявляет — uint32 Hash = (uint32)(Keys.Num() * 17 + 3);
1985 Перебор — for (const FRigComponentKey& Key : Keys)
1987   Обновляет Hash операцией += с GetTypeHash(Key)
1989 Возвращает Hash
```

<a id="sym-40521"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1992 · function

```
uint32 GetTypeHash(const TArray<FRigComponentKey> & Keys)
```

AST · строки 1992–1995

```
1994 Возвращает GetTypeHash(TArrayView<const FRigComponentKey>(Keys.GetData(), Keys.Num()))
```

<a id="sym-40522"></a>

## FRigComponentKey::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 1997 · function

```
bool FRigComponentKey::operator ==(const FRigComponentKey & Other) const
```

AST · строки 1997–2000

```
1999 Возвращает Name == Other.Name && ElementKey == Other.ElementKey
```

<a id="sym-40523"></a>

## FRigComponentKey::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2002 · function

```
bool FRigComponentKey::operator !=(const FRigComponentKey & Other) const
```

AST · строки 2002–2005

```
2004 Возвращает Name != Other.Name || ElementKey != Other.ElementKey
```

<a id="sym-40524"></a>

## FRigComponentKey::operator <

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2007 · function

```
bool FRigComponentKey::operator <(const FRigComponentKey & Other) const
```

AST · строки 2007–2014

```
2009 Если (ElementKey < Other.ElementKey)
2011   Возвращает true
2013 Возвращает Name.LexicalLess(Other.Name)
```

<a id="sym-40525"></a>

## FRigComponentKey::operator >

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2016 · function

```
bool FRigComponentKey::operator >(const FRigComponentKey & Other) const
```

AST · строки 2016–2023

```
2018 Если (ElementKey > Other.ElementKey)
2020   Возвращает true
2022 Возвращает Other.Name.LexicalLess(Name)
```

<a id="sym-40526"></a>

## FRigComponentKey::ToString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2025 · function

```
FString FRigComponentKey::ToString() const
```

AST · строки 2025–2028

```
2027 Возвращает FString::Printf(TEXT("Component(%s,%s)"), *Name.ToString(), *ElementKey.ToString())
```

<a id="sym-40527"></a>

## FRigComponentKey::ToPythonString

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2030 · prototype

```
UE_API FString FRigComponentKey::ToPythonString() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36235)

<a id="sym-40528"></a>

## FRigComponentKey::IsTopLevel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2032 · prototype

```
UE_API bool FRigComponentKey::IsTopLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-40529"></a>

## FRigComponentKey::ConvertToModuleNameFormat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2034 · prototype

```
UE_API FRigComponentKey FRigComponentKey::ConvertToModuleNameFormat(const TMap<FRigHierarchyModulePath,FName> * InModulePathToModuleName=nullptr) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36236)

<a id="sym-40530"></a>

## FRigComponentKey::ConvertToModuleNameFormatInline

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2035 · prototype

```
UE_API bool FRigComponentKey::ConvertToModuleNameFormatInline(const TMap<FRigHierarchyModulePath,FName> * InModulePathToModuleName=nullptr)
```

[Разбор связанной реализации](symbols-0037.md#sym-36237)

<a id="sym-40531"></a>

## FRigHierarchyKey::FRigHierarchyKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2044 · function

```
FRigHierarchyKey::FRigHierarchyKey()
```

AST · строки 2044–2046

```
2045 Пустое тело функции.
```

<a id="sym-40532"></a>

## FRigHierarchyKey::FRigHierarchyKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2048 · function

```
FRigHierarchyKey::FRigHierarchyKey(const FRigElementKey & InElementKey,bool bForce=false)
```

AST · строки 2048–2054

```
2050 Если (InElementKey.IsValid() || bForce)
2052   Записывает в Element значение InElementKey
```

<a id="sym-40533"></a>

## FRigHierarchyKey::FRigHierarchyKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2056 · function

```
FRigHierarchyKey::FRigHierarchyKey(const FRigComponentKey & InComponentKey,bool bForce=false)
```

AST · строки 2056–2062

```
2058 Если (InComponentKey.IsValid() || bForce)
2060   Записывает в Component значение InComponentKey
```

<a id="sym-40534"></a>

## FRigHierarchyKey::IsElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2064 · function

```
bool FRigHierarchyKey::IsElement() const
```

Возвращает результат Element.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2064–2064

```
2064 Возвращает Element.IsSet()
```

<a id="sym-40535"></a>

## FRigHierarchyKey::IsComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2065 · function

```
bool FRigHierarchyKey::IsComponent() const
```

Возвращает результат Component.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2065–2065

```
2065 Возвращает Component.IsSet()
```

<a id="sym-40536"></a>

## FRigHierarchyKey::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2066 · function

```
bool FRigHierarchyKey::IsValid() const
```

AST · строки 2066–2069

```
2068 Возвращает IsElement() || IsComponent()
```

<a id="sym-40537"></a>

## FRigHierarchyKey::GetFName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2071 · prototype

```
UE_API const FName & FRigHierarchyKey::GetFName() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36238)

<a id="sym-40538"></a>

## FRigHierarchyKey::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2073 · function

```
FString FRigHierarchyKey::GetName() const
```

AST · строки 2073–2076

```
2075 Возвращает GetFName().ToString()
```

<a id="sym-40539"></a>

## FRigHierarchyKey::SetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2078 · function

```
void FRigHierarchyKey::SetName(const FName & InName)
```

AST · строки 2078–2088

```
2080 Если (IsElement())
2082   Записывает в Element.GetValue().Name значение InName
2084 Если (IsComponent())
2086   Записывает в Component.GetValue().Name значение InName
```

<a id="sym-40540"></a>

## FRigHierarchyKey::GetElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2090 · function

```
const FRigElementKey & FRigHierarchyKey::GetElement() const
```

Границы Ctags · строки 2090–2102

```
2092 Если (IsElement())
2094   Возвращает Element.GetValue()
2096 Если (IsComponent())
2098   Возвращает Component.GetValue().ElementKey
2100 Объявляет — static const FRigElementKey InvalidKey;
2101 Возвращает InvalidKey
```

<a id="sym-40541"></a>

## FRigHierarchyKey::GetComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2104 · function

```
const FRigComponentKey & FRigHierarchyKey::GetComponent() const
```

Границы Ctags · строки 2104–2112

```
2106 Если (IsComponent())
2108   Возвращает Component.GetValue()
2110 Объявляет — static const FRigComponentKey InvalidComponent;
2111 Возвращает InvalidComponent
```

<a id="sym-40542"></a>

## FRigHierarchyKey::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2114 · function

```
bool FRigHierarchyKey::operator ==(const FRigHierarchyKey & InOther) const
```

AST · строки 2114–2130

```
2116 Если (IsElement() != InOther.IsElement() || IsComponent() != InOther.IsComponent())
2119   Возвращает false
2121 Если (IsElement())
2123   Возвращает Element == InOther.Element
2125 Если (IsComponent())
2127   Возвращает Component == InOther.Component
2129 Возвращает true
```

<a id="sym-40543"></a>

## FRigHierarchyKey::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2132 · function

```
bool FRigHierarchyKey::operator ==(const FRigElementKey & InOther) const
```

AST · строки 2132–2139

```
2134 Если (IsElement())
2136   Возвращает Element == InOther
2138 Возвращает false
```

<a id="sym-40544"></a>

## FRigHierarchyKey::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2141 · function

```
bool FRigHierarchyKey::operator ==(const FRigComponentKey & InOther) const
```

AST · строки 2141–2148

```
2143 Если (IsComponent())
2145   Возвращает Component == InOther
2147 Возвращает false
```

<a id="sym-40545"></a>

## FRigHierarchyKey::operator <

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2150 · function

```
bool FRigHierarchyKey::operator <(const FRigHierarchyKey & Other) const
```

AST · строки 2150–2169

```
2152 Если (IsElement() && Other.IsComponent())
2154   Возвращает false
2156 Если (IsComponent() && Other.IsElement())
2158   Возвращает true
2160 Если (IsComponent() && Other.IsComponent())
2162   Возвращает GetComponent() < Other.GetComponent()
2164 Если (IsElement() && Other.IsElement())
2166   Возвращает GetElement() < Other.GetElement()
2168 Возвращает false
```

<a id="sym-40546"></a>

## FRigHierarchyKey::operator >

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2171 · function

```
bool FRigHierarchyKey::operator >(const FRigHierarchyKey & Other) const
```

AST · строки 2171–2174

```
2173 Возвращает !(*this < Other)
```

<a id="sym-40547"></a>

## FRigHierarchyKey::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2176 · prototype

```
UE_API void FRigHierarchyKey::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36239)

<a id="sym-40548"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2177 · function

```
FArchive & operator <<(FArchive & Ar,FRigHierarchyKey & P)
```

Границы Ctags · строки 2177–2181

```
2179 Вызывает P.Serialize(Ar)
2180 Возвращает Ar
```

<a id="sym-40549"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2183 · function

```
uint32 GetTypeHash(const FRigHierarchyKey & InKey)
```

AST · строки 2183–2194

```
2185 Если (InKey.IsElement())
2187   Возвращает GetTypeHash(InKey.GetElement())
2189 Если (InKey.IsComponent())
2191   Возвращает GetTypeHash(InKey.GetComponent())
2193 Возвращает 0
```

<a id="sym-40550"></a>

## FRigElementKeyAndIndex::FRigElementKeyAndIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2209 · function

```
FRigElementKeyAndIndex::FRigElementKeyAndIndex()
```

AST · строки 2209–2213

```
2210 Инициализирует — : Key(InvalidKey) , Index(InvalidIndex)
2212 Пустое тело функции.
```

<a id="sym-40551"></a>

## FRigElementKeyAndIndex::FRigElementKeyAndIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2215 · prototype

```
UE_API FRigElementKeyAndIndex::FRigElementKeyAndIndex(const FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0037.md#sym-36240)

<a id="sym-40552"></a>

## FRigElementKeyAndIndex::FRigElementKeyAndIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2217 · function

```
FRigElementKeyAndIndex::FRigElementKeyAndIndex(const FRigElementKey & InKey,const int32 & InIndex)
```

AST · строки 2217–2221

```
2218 Инициализирует — : Key(InKey) , Index(InIndex)
2220 Пустое тело функции.
```

<a id="sym-40553"></a>

## FRigElementKeyAndIndex::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2223 · function

```
bool FRigElementKeyAndIndex::IsValid() const
```

AST · строки 2223–2226

```
2225 Возвращает Key.IsValid() && Index != INDEX_NONE
```

<a id="sym-40554"></a>

## FRigElementKeyAndIndex::operator int32

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2228 · function

```
FRigElementKeyAndIndex::operator int32() const
```

Границы Ctags · строки 2228–2231

```
2230 Возвращает Index
```

<a id="sym-40555"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2233 · function

```
uint32 GetTypeHash(const FRigElementKeyAndIndex & InKeyAndIndex)
```

Возвращает результат GetTypeHash с аргументами InKeyAndIndex.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2233–2236

```
2235 Возвращает GetTypeHash(InKeyAndIndex.Index)
```

<a id="sym-40556"></a>

## FRigElementKeyCollection::FRigElementKeyCollection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2247 · function

```
FRigElementKeyCollection::FRigElementKeyCollection()
```

AST · строки 2247–2249

```
2248 Пустое тело функции.
```

<a id="sym-40557"></a>

## FRigElementKeyCollection::FRigElementKeyCollection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2251 · function

```
FRigElementKeyCollection::FRigElementKeyCollection(const TArray<FRigElementKey> & InKeys)
```

AST · строки 2251–2254

```
2252 Инициализирует — : Keys(InKeys)
2253 Пустое тело функции.
```

<a id="sym-40558"></a>

## FRigElementKeyCollection::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2257 · function

```
void FRigElementKeyCollection::Reset()
```

Передаёт управление Keys.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2257–2260

```
2259 Вызывает Keys.Reset()
```

<a id="sym-40559"></a>

## FRigElementKeyCollection::Empty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2263 · function

```
void FRigElementKeyCollection::Empty()
```

Передаёт управление Keys.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2263–2266

```
2265 Вызывает Keys.Empty()
```

<a id="sym-40560"></a>

## FRigElementKeyCollection::IsValidIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2269 · function

```
bool FRigElementKeyCollection::IsValidIndex(int32 InIndex) const
```

Возвращает результат Keys.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2269–2272

```
2271 Возвращает Keys.IsValidIndex(InIndex)
```

<a id="sym-40561"></a>

## FRigElementKeyCollection::Num

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2275 · function

```
int32 FRigElementKeyCollection::Num() const
```

Возвращает результат Keys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2275–2275

```
2275 Возвращает Keys.Num()
```

<a id="sym-40562"></a>

## FRigElementKeyCollection::IsEmpty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2278 · function

```
bool FRigElementKeyCollection::IsEmpty() const
```

AST · строки 2278–2281

```
2280 Возвращает Num() == 0
```

<a id="sym-40563"></a>

## FRigElementKeyCollection::First

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2284 · function

```
const FRigElementKey & FRigElementKeyCollection::First() const
```

Возвращает результат индексирования Keys значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Keys.

Границы Ctags · строки 2284–2287

```
2286 Возвращает Keys[0]
```

<a id="sym-40564"></a>

## FRigElementKeyCollection::First

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2290 · function

```
FRigElementKey & FRigElementKeyCollection::First()
```

Возвращает результат индексирования Keys значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Keys.

Границы Ctags · строки 2290–2293

```
2292 Возвращает Keys[0]
```

<a id="sym-40565"></a>

## FRigElementKeyCollection::Last

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2296 · function

```
const FRigElementKey & FRigElementKeyCollection::Last() const
```

Возвращает результат Keys.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2296–2299

```
2298 Возвращает Keys.Last()
```

<a id="sym-40566"></a>

## FRigElementKeyCollection::Last

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2302 · function

```
FRigElementKey & FRigElementKeyCollection::Last()
```

Возвращает результат Keys.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2302–2305

```
2304 Возвращает Keys.Last()
```

<a id="sym-40567"></a>

## FRigElementKeyCollection::Add

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2307 · function

```
int32 FRigElementKeyCollection::Add(const FRigElementKey & InKey)
```

Возвращает результат Keys.Add с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2307–2310

```
2309 Возвращает Keys.Add(InKey)
```

<a id="sym-40568"></a>

## FRigElementKeyCollection::AddUnique

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2312 · function

```
int32 FRigElementKeyCollection::AddUnique(const FRigElementKey & InKey)
```

Возвращает результат Keys.AddUnique с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2312–2315

```
2314 Возвращает Keys.AddUnique(InKey)
```

<a id="sym-40569"></a>

## FRigElementKeyCollection::Contains

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2317 · function

```
bool FRigElementKeyCollection::Contains(const FRigElementKey & InKey) const
```

Возвращает результат Keys.Contains с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2317–2320

```
2319 Возвращает Keys.Contains(InKey)
```

<a id="sym-40570"></a>

## FRigElementKeyCollection::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2323 · function

```
const FRigElementKey & FRigElementKeyCollection::operator [](int32 InIndex) const
```

Возвращает результат индексирования Keys значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Keys.

Границы Ctags · строки 2323–2326

```
2325 Возвращает Keys[InIndex]
```

<a id="sym-40571"></a>

## FRigElementKeyCollection::GetKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2328 · function

```
const TArray<FRigElementKey> & FRigElementKeyCollection::GetKeys() const
```

Границы Ctags · строки 2328–2331

```
2330 Возвращает Keys
```

<a id="sym-40572"></a>

## FRigElementKeyCollection::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2333 · function

```
TArray<FRigElementKey>::RangedForIteratorType FRigElementKeyCollection::begin()
```

Возвращает результат Keys.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2333–2333

```
2333 Возвращает Keys.begin()
```

<a id="sym-40573"></a>

## FRigElementKeyCollection::begin

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2334 · function

```
TArray<FRigElementKey>::RangedForConstIteratorType FRigElementKeyCollection::begin() const
```

Возвращает результат Keys.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2334–2334

```
2334 Возвращает Keys.begin()
```

<a id="sym-40574"></a>

## FRigElementKeyCollection::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2335 · function

```
TArray<FRigElementKey>::RangedForIteratorType FRigElementKeyCollection::end()
```

Возвращает результат Keys.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2335–2335

```
2335 Возвращает Keys.end()
```

<a id="sym-40575"></a>

## FRigElementKeyCollection::end

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2336 · function

```
TArray<FRigElementKey>::RangedForConstIteratorType FRigElementKeyCollection::end() const
```

Возвращает результат Keys.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2336–2336

```
2336 Возвращает Keys.end()
```

<a id="sym-40576"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2338 · function

```
uint32 GetTypeHash(const FRigElementKeyCollection & Collection)
```

AST · строки 2338–2341

```
2340 Возвращает GetTypeHash(Collection.GetKeys())
```

<a id="sym-40577"></a>

## FRigElementKeyCollection::MakeFromChildren

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2344 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::MakeFromChildren(URigHierarchy * InHierarchy,const FRigElementKey & InParentKey,bool bRecursive=true,bool bIncludeParent=false,uint8 InElementTypes=(uint8)ERigElementType::All)
```

[Разбор связанной реализации](symbols-0037.md#sym-36241)

Комментарий исходника

```
creates a collection containing all of the children of a given
```

<a id="sym-40578"></a>

## FRigElementKeyCollection::MakeFromName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2352 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::MakeFromName(URigHierarchy * InHierarchy,const FName & InPartialName,uint8 InElementTypes=(uint8)ERigElementType::All)
```

[Разбор связанной реализации](symbols-0037.md#sym-36242)

Комментарий исходника

```
creates a collection containing all of the elements with a given name
```

<a id="sym-40579"></a>

## FRigElementKeyCollection::MakeFromChain

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2358 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::MakeFromChain(URigHierarchy * InHierarchy,const FRigElementKey & InFirstItem,const FRigElementKey & InLastItem,bool bReverse=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36245)

Комментарий исходника

```
creates a collection containing an item chain
```

<a id="sym-40580"></a>

## FRigElementKeyCollection::MakeFromCompleteHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2365 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::MakeFromCompleteHierarchy(URigHierarchy * InHierarchy,uint8 InElementTypes=(uint8)ERigElementType::All)
```

[Разбор связанной реализации](symbols-0037.md#sym-36246)

Комментарий исходника

```
creates a collection containing all keys of a hierarchy
```

<a id="sym-40581"></a>

## FRigElementKeyCollection::MakeUnion

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2370 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::MakeUnion(const FRigElementKeyCollection & A,const FRigElementKeyCollection & B,bool bAllowDuplicates=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36247)

Комментарий исходника

```
returns the union between two collections
```

<a id="sym-40582"></a>

## FRigElementKeyCollection::MakeIntersection

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2373 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::MakeIntersection(const FRigElementKeyCollection & A,const FRigElementKeyCollection & B)
```

[Разбор связанной реализации](symbols-0037.md#sym-36248)

Комментарий исходника

```
returns the intersection between two collections
```

<a id="sym-40583"></a>

## FRigElementKeyCollection::MakeDifference

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2376 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::MakeDifference(const FRigElementKeyCollection & A,const FRigElementKeyCollection & B)
```

[Разбор связанной реализации](symbols-0037.md#sym-36249)

Комментарий исходника

```
returns the difference between two collections
```

<a id="sym-40584"></a>

## FRigElementKeyCollection::MakeReversed

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2379 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::MakeReversed(const FRigElementKeyCollection & InCollection)
```

[Разбор связанной реализации](symbols-0037.md#sym-36250)

Комментарий исходника

```
returns the collection in the reverse order
```

<a id="sym-40585"></a>

## FRigElementKeyCollection::FilterByType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2382 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::FilterByType(uint8 InElementTypes) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36251)

Комментарий исходника

```
filters a collection by element type
```

<a id="sym-40586"></a>

## FRigElementKeyCollection::FilterByName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2385 · prototype

```
UE_API FRigElementKeyCollection FRigElementKeyCollection::FilterByName(const FName & InPartialName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36252)

Комментарий исходника

```
filters a collection by name
```

<a id="sym-40587"></a>

## FRigElement::FRigElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2396 · function

```
FRigElement::FRigElement()
```

AST · строки 2396–2399

```
2397 Инициализирует — : Name(NAME_None) , Index(INDEX_NONE)
2399 Пустое тело функции.
```

<a id="sym-40588"></a>

## FRigElement::~FRigElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2400 · prototype

```
FRigElement::~FRigElement()
```

Явное объявление · строки 2400–2400

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40589"></a>

## FRigElement::GetElementType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2408 · function

```
ERigElementType FRigElement::GetElementType() const
```

AST · строки 2408–2411

```
2410 Возвращает ERigElementType::None
```

<a id="sym-40590"></a>

## FRigElement::GetElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2413 · function

```
FRigElementKey FRigElement::GetElementKey() const
```

AST · строки 2413–2416

```
2415 Возвращает FRigElementKey(Name, GetElementType())
```

<a id="sym-40591"></a>

## FRigEventContext::FRigEventContext

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2424 · function

```
FRigEventContext::FRigEventContext()
```

AST · строки 2424–2430

```
2425 Инициализирует — : Event(ERigEvent::None) , SourceEventName(NAME_None) , Key() , LocalTime(0.f) , Payload(nullptr)
2430 Пустое тело функции.
```

<a id="sym-40592"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2439 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FRigEventDelegate,URigHierarchy *,const FRigEventContext &)
```

Явное объявление · строки 2439–2439

```
Объявляет многоадресный делегат. Аргументы объявления — (FRigEventDelegate,URigHierarchy *,const FRigEventContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-40593"></a>

## FRigElementResolveResult::FRigElementResolveResult

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2460 · function

```
FRigElementResolveResult::FRigElementResolveResult()
```

AST · строки 2460–2463

```
2461 Инициализирует — : State(ERigElementResolveState::Unknown)
2462 Пустое тело функции.
```

<a id="sym-40594"></a>

## FRigElementResolveResult::FRigElementResolveResult

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2465 · function

```
FRigElementResolveResult::FRigElementResolveResult(const FRigElementKey & InKey,ERigElementResolveState InState=ERigElementResolveState::PossibleTarget,const FText & InMessage=FText ())
```

AST · строки 2465–2470

```
2466 Инициализирует — : Key(InKey) , State(InState) , Message(InMessage)
2469 Пустое тело функции.
```

<a id="sym-40595"></a>

## FRigElementResolveResult::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2472 · prototype

```
UE_API bool FRigElementResolveResult::IsValid() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36254)

<a id="sym-40596"></a>

## FRigElementResolveResult::GetKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2473 · function

```
const FRigElementKey & FRigElementResolveResult::GetKey() const
```

Границы Ctags · строки 2473–2476

```
2475 Возвращает Key
```

<a id="sym-40597"></a>

## FRigElementResolveResult::GetState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2477 · function

```
const ERigElementResolveState & FRigElementResolveResult::GetState() const
```

Границы Ctags · строки 2477–2480

```
2479 Возвращает State
```

<a id="sym-40598"></a>

## FRigElementResolveResult::GetMessage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2481 · function

```
const FText & FRigElementResolveResult::GetMessage() const
```

Границы Ctags · строки 2481–2484

```
2483 Возвращает Message
```

<a id="sym-40599"></a>

## FRigElementResolveResult::SetInvalidTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2485 · prototype

```
UE_API void FRigElementResolveResult::SetInvalidTarget(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36255)

<a id="sym-40600"></a>

## FRigElementResolveResult::SetPossibleTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2486 · prototype

```
UE_API void FRigElementResolveResult::SetPossibleTarget(const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-0037.md#sym-36256)

<a id="sym-40601"></a>

## FRigElementResolveResult::SetDefaultTarget

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2487 · prototype

```
UE_API void FRigElementResolveResult::SetDefaultTarget(const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-0037.md#sym-36257)

<a id="sym-40602"></a>

## FModularRigResolveResult::FModularRigResolveResult

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2521 · function

```
FModularRigResolveResult::FModularRigResolveResult()
```

AST · строки 2521–2524

```
2522 Инициализирует — : State(EModularRigResolveState::Success)
2523 Пустое тело функции.
```

<a id="sym-40603"></a>

## FModularRigResolveResult::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2526 · prototype

```
UE_API bool FModularRigResolveResult::IsValid() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36258)

<a id="sym-40604"></a>

## FModularRigResolveResult::GetConnectorKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2528 · function

```
const FRigElementKey & FModularRigResolveResult::GetConnectorKey() const
```

Границы Ctags · строки 2528–2531

```
2530 Возвращает Connector
```

<a id="sym-40605"></a>

## FModularRigResolveResult::GetState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2533 · function

```
EModularRigResolveState FModularRigResolveResult::GetState() const
```

AST · строки 2533–2536

```
2535 Возвращает State
```

<a id="sym-40606"></a>

## FModularRigResolveResult::GetMessage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2538 · function

```
const FText & FModularRigResolveResult::GetMessage() const
```

Границы Ctags · строки 2538–2541

```
2540 Возвращает Message
```

<a id="sym-40607"></a>

## FModularRigResolveResult::GetMatches

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2543 · function

```
const TArray<FRigElementResolveResult> & FModularRigResolveResult::GetMatches() const
```

Границы Ctags · строки 2543–2546

```
2545 Возвращает Matches
```

<a id="sym-40608"></a>

## FModularRigResolveResult::GetExcluded

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2548 · function

```
const TArray<FRigElementResolveResult> & FModularRigResolveResult::GetExcluded() const
```

Границы Ctags · строки 2548–2551

```
2550 Возвращает Excluded
```

<a id="sym-40609"></a>

## FModularRigResolveResult::ContainsMatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2553 · prototype

```
UE_API bool FModularRigResolveResult::ContainsMatch(const FRigElementKey & InKey,FString * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36259)

<a id="sym-40610"></a>

## FModularRigResolveResult::FindMatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2554 · prototype

```
UE_API const FRigElementResolveResult * FModularRigResolveResult::FindMatch(const FRigElementKey & InKey) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36262)

<a id="sym-40611"></a>

## FModularRigResolveResult::GetDefaultMatch

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyDefines.h, строка 2555 · prototype

```
UE_API const FRigElementResolveResult * FModularRigResolveResult::GetDefaultMatch() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36264)

<a id="sym-40612"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(FTransform,FRigReferenceGetWorldTransformDelegate,const FRigVMExecuteContext *,const FRigElementKey &,bool)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FTransform,FRigReferenceGetWorldTransformDelegate,const FRigVMExecuteContext *,const FRigElementKey &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-40613"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FRigElementMetadataChangedDelegate,const FRigElementKey &,const FName &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigElementMetadataChangedDelegate,const FRigElementKey &,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-40614"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 21 · prototype

```
DECLARE_DELEGATE_ThreeParams(FRigElementMetadataTagChangedDelegate,const FRigElementKey &,const FName &,bool)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigElementMetadataTagChangedDelegate,const FRigElementKey &,const FName &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-40615"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(FTransform,FRigReferenceGetWorldTransformDelegate,const FRigVMExecuteContext *,const FRigElementKey &,bool)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FTransform,FRigReferenceGetWorldTransformDelegate,const FRigVMExecuteContext *,const FRigElementKey &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-40616"></a>

## ERigTransformType::SwapCurrentAndInitial

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 67 · function

```
ERigTransformType::Type ERigTransformType::SwapCurrentAndInitial(const Type InTransformType)
```

AST · строки 67–89

```
69 Выбор ветви — switch(InTransformType)
71   Ветка CurrentLocal
73     Возвращает InitialLocal
75   Ветка CurrentGlobal
77     Возвращает InitialGlobal
79   Ветка InitialLocal
81     Возвращает CurrentLocal
83   Ветка default
85     Выходит из ближайшего цикла или switch — break;
88 Возвращает CurrentGlobal
```

<a id="sym-40617"></a>

## ERigTransformType::SwapLocalAndGlobal

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 91 · function

```
Type ERigTransformType::SwapLocalAndGlobal(const Type InTransformType)
```

AST · строки 91–113

```
93 Выбор ветви — switch(InTransformType)
95   Ветка CurrentLocal
97     Возвращает CurrentGlobal
99   Ветка CurrentGlobal
101     Возвращает CurrentLocal
103   Ветка InitialLocal
105     Возвращает InitialGlobal
107   Ветка default
109     Выходит из ближайшего цикла или switch — break;
112 Возвращает InitialLocal
```

<a id="sym-40618"></a>

## ERigTransformType::MakeLocal

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 115 · function

```
Type ERigTransformType::MakeLocal(const Type InTransformType)
```

AST · строки 115–130

```
117 Выбор ветви — switch(InTransformType)
119   Ветка CurrentLocal
120   Ветка CurrentGlobal
122     Возвращает CurrentLocal
124   Ветка default
126     Выходит из ближайшего цикла или switch — break;
129 Возвращает InitialLocal
```

<a id="sym-40619"></a>

## ERigTransformType::MakeGlobal

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 132 · function

```
Type ERigTransformType::MakeGlobal(const Type InTransformType)
```

AST · строки 132–147

```
134 Выбор ветви — switch(InTransformType)
136   Ветка CurrentLocal
137   Ветка CurrentGlobal
139     Возвращает CurrentGlobal
141   Ветка default
143     Выходит из ближайшего цикла или switch — break;
146 Возвращает InitialGlobal
```

<a id="sym-40620"></a>

## ERigTransformType::MakeInitial

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 149 · function

```
Type ERigTransformType::MakeInitial(const Type InTransformType)
```

AST · строки 149–164

```
151 Выбор ветви — switch(InTransformType)
153   Ветка CurrentLocal
154   Ветка InitialLocal
156     Возвращает InitialLocal
158   Ветка default
160     Выходит из ближайшего цикла или switch — break;
163 Возвращает InitialGlobal
```

<a id="sym-40621"></a>

## ERigTransformType::MakeCurrent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 166 · function

```
Type ERigTransformType::MakeCurrent(const Type InTransformType)
```

AST · строки 166–181

```
168 Выбор ветви — switch(InTransformType)
170   Ветка CurrentLocal
171   Ветка InitialLocal
173     Возвращает CurrentLocal
175   Ветка default
177     Выходит из ближайшего цикла или switch — break;
180 Возвращает CurrentGlobal
```

<a id="sym-40622"></a>

## ERigTransformType::IsLocal

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 183 · function

```
bool ERigTransformType::IsLocal(const Type InTransformType)
```

AST · строки 183–198

```
185 Выбор ветви — switch(InTransformType)
187   Ветка CurrentLocal
188   Ветка InitialLocal
190     Возвращает true
192   Ветка default
194     Выходит из ближайшего цикла или switch — break;
197 Возвращает false
```

<a id="sym-40623"></a>

## ERigTransformType::IsGlobal

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 200 · function

```
bool ERigTransformType::IsGlobal(const Type InTransformType)
```

AST · строки 200–215

```
202 Выбор ветви — switch(InTransformType)
204   Ветка CurrentGlobal
205   Ветка InitialGlobal
207     Возвращает true
207     Операция — ;
209   Ветка default
211     Выходит из ближайшего цикла или switch — break;
214 Возвращает false
```

<a id="sym-40624"></a>

## ERigTransformType::IsInitial

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 217 · function

```
bool ERigTransformType::IsInitial(const Type InTransformType)
```

AST · строки 217–232

```
219 Выбор ветви — switch(InTransformType)
221   Ветка InitialLocal
222   Ветка InitialGlobal
224     Возвращает true
226   Ветка default
228     Выходит из ближайшего цикла или switch — break;
231 Возвращает false
```

<a id="sym-40625"></a>

## ERigTransformType::IsCurrent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 234 · function

```
bool ERigTransformType::IsCurrent(const Type InTransformType)
```

AST · строки 234–249

```
236 Выбор ветви — switch(InTransformType)
238   Ветка CurrentLocal
239   Ветка CurrentGlobal
241     Возвращает true
243   Ветка default
245     Выходит из ближайшего цикла или switch — break;
248 Возвращает false
```

<a id="sym-40626"></a>

## FRigCompactTransform::FRigCompactTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 267 · prototype

```
UE_API FRigCompactTransform::FRigCompactTransform(FTransform & InTransform)
```

[Разбор связанной реализации](symbols-0037.md#sym-36287)

<a id="sym-40627"></a>

## FRigCompactTransform::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 288 · prototype

```
UE_API void FRigCompactTransform::Serialize(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings,ERepresentation * OutRepresentation=nullptr)
```

[Разбор связанной реализации](symbols-0037.md#sym-36288)

<a id="sym-40628"></a>

## FRigCompactTransform::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 289 · prototype

```
UE_API void FRigCompactTransform::Save(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings,ERepresentation * OutRepresentation=nullptr)
```

[Разбор связанной реализации](symbols-0037.md#sym-36289)

<a id="sym-40629"></a>

## FRigCompactTransform::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 290 · prototype

```
UE_API void FRigCompactTransform::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings,ERepresentation * OutRepresentation=nullptr)
```

[Разбор связанной реализации](symbols-0037.md#sym-36290)

<a id="sym-40630"></a>

## FRigTransformDirtyState::FRigTransformDirtyState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 304 · function

```
FRigTransformDirtyState::FRigTransformDirtyState()
```

AST · строки 304–308

```
305 Инициализирует — : StorageIndex(INDEX_NONE) , Storage(nullptr)
307 Пустое тело функции.
```

<a id="sym-40631"></a>

## FRigTransformDirtyState::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 310 · prototype

```
UE_API const bool & FRigTransformDirtyState::Get() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36291)

<a id="sym-40632"></a>

## FRigTransformDirtyState::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 311 · prototype

```
UE_API bool & FRigTransformDirtyState::Get()
```

[Разбор связанной реализации](symbols-0037.md#sym-36292)

<a id="sym-40633"></a>

## FRigTransformDirtyState::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 312 · prototype

```
UE_API bool FRigTransformDirtyState::Set(bool InDirty)
```

[Разбор связанной реализации](symbols-0037.md#sym-36293)

<a id="sym-40634"></a>

## FRigTransformDirtyState::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 313 · prototype

```
UE_API FRigTransformDirtyState & FRigTransformDirtyState::operator =(const FRigTransformDirtyState & InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36294)

<a id="sym-40635"></a>

## FRigTransformDirtyState::GetStorageIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 315 · function

```
int32 FRigTransformDirtyState::GetStorageIndex() const
```

AST · строки 315–318

```
317 Возвращает StorageIndex
```

<a id="sym-40636"></a>

## FRigTransformDirtyState::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 322 · prototype

```
UE_API void FRigTransformDirtyState::LinkStorage(const TArrayView<bool> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36295)

<a id="sym-40637"></a>

## FRigTransformDirtyState::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 323 · prototype

```
UE_API void FRigTransformDirtyState::UnlinkStorage(FRigReusableElementStorage<bool> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36296)

<a id="sym-40638"></a>

## FRigLocalAndGlobalDirtyState::FRigLocalAndGlobalDirtyState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 343 · function

```
FRigLocalAndGlobalDirtyState::FRigLocalAndGlobalDirtyState()
```

AST · строки 343–345

```
344 Пустое тело функции.
```

<a id="sym-40639"></a>

## FRigLocalAndGlobalDirtyState::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 347 · prototype

```
UE_API FRigLocalAndGlobalDirtyState & FRigLocalAndGlobalDirtyState::operator =(const FRigLocalAndGlobalDirtyState & InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36297)

<a id="sym-40640"></a>

## FRigLocalAndGlobalDirtyState::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 357 · prototype

```
UE_API void FRigLocalAndGlobalDirtyState::LinkStorage(const TArrayView<bool> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36298)

<a id="sym-40641"></a>

## FRigLocalAndGlobalDirtyState::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 358 · prototype

```
UE_API void FRigLocalAndGlobalDirtyState::UnlinkStorage(FRigReusableElementStorage<bool> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36299)

<a id="sym-40642"></a>

## FRigCurrentAndInitialDirtyState::FRigCurrentAndInitialDirtyState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 370 · function

```
FRigCurrentAndInitialDirtyState::FRigCurrentAndInitialDirtyState()
```

AST · строки 370–372

```
371 Пустое тело функции.
```

<a id="sym-40643"></a>

## FRigCurrentAndInitialDirtyState::GetDirtyFlag

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 374 · function

```
bool & FRigCurrentAndInitialDirtyState::GetDirtyFlag(const ERigTransformType::Type InTransformType)
```

Границы Ctags · строки 374–390

```
376 Выбор ветви — switch (InTransformType)
378   Ветка ERigTransformType::CurrentLocal
379     Возвращает Current.Local.Get()
381   Ветка ERigTransformType::CurrentGlobal
382     Возвращает Current.Global.Get()
384   Ветка ERigTransformType::InitialLocal
385     Возвращает Initial.Local.Get()
387   Ветка default
388     Возвращает Initial.Global.Get()
```

<a id="sym-40644"></a>

## FRigCurrentAndInitialDirtyState::GetDirtyFlag

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 392 · function

```
const bool & FRigCurrentAndInitialDirtyState::GetDirtyFlag(const ERigTransformType::Type InTransformType) const
```

Границы Ctags · строки 392–408

```
394 Выбор ветви — switch (InTransformType)
396   Ветка ERigTransformType::CurrentLocal
397     Возвращает Current.Local.Get()
399   Ветка ERigTransformType::CurrentGlobal
400     Возвращает Current.Global.Get()
402   Ветка ERigTransformType::InitialLocal
403     Возвращает Initial.Local.Get()
405   Ветка default
406     Возвращает Initial.Global.Get()
```

<a id="sym-40645"></a>

## FRigCurrentAndInitialDirtyState::IsDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 410 · function

```
bool FRigCurrentAndInitialDirtyState::IsDirty(const ERigTransformType::Type InTransformType) const
```

Возвращает результат GetDirtyFlag с аргументами InTransformType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает GetDirtyFlag(InTransformType)
```

<a id="sym-40646"></a>

## FRigCurrentAndInitialDirtyState::MarkDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 415 · function

```
void FRigCurrentAndInitialDirtyState::MarkDirty(const ERigTransformType::Type InTransformType)
```

AST · строки 415–419

```
417 Вызывает ensure(!(GetDirtyFlag(ERigTransformType::SwapLocalAndGlobal(InTransformType))))
418 Записывает в GetDirtyFlag(InTransformType) значение true
```

<a id="sym-40647"></a>

## FRigCurrentAndInitialDirtyState::MarkClean

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 421 · function

```
void FRigCurrentAndInitialDirtyState::MarkClean(const ERigTransformType::Type InTransformType)
```

AST · строки 421–424

```
423 Записывает в GetDirtyFlag(InTransformType) значение false
```

<a id="sym-40648"></a>

## FRigCurrentAndInitialDirtyState::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 426 · prototype

```
UE_API FRigCurrentAndInitialDirtyState & FRigCurrentAndInitialDirtyState::operator =(const FRigCurrentAndInitialDirtyState & InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36300)

<a id="sym-40649"></a>

## FRigCurrentAndInitialDirtyState::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 436 · prototype

```
UE_API void FRigCurrentAndInitialDirtyState::LinkStorage(const TArrayView<bool> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36301)

<a id="sym-40650"></a>

## FRigCurrentAndInitialDirtyState::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 437 · prototype

```
UE_API void FRigCurrentAndInitialDirtyState::UnlinkStorage(FRigReusableElementStorage<bool> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36302)

<a id="sym-40651"></a>

## FRigComputedTransform::FRigComputedTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 452 · function

```
FRigComputedTransform::FRigComputedTransform()
```

AST · строки 452–455

```
453 Инициализирует — : StorageIndex(INDEX_NONE) , Storage(nullptr)
455 Пустое тело функции.
```

<a id="sym-40652"></a>

## FRigComputedTransform::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 457 · prototype

```
UE_API void FRigComputedTransform::Save(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings,const FRigTransformDirtyState & InDirtyState)
```

[Разбор связанной реализации](symbols-0037.md#sym-36303)

<a id="sym-40653"></a>

## FRigComputedTransform::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 458 · prototype

```
UE_API void FRigComputedTransform::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings,FRigTransformDirtyState & InDirtyState)
```

[Разбор связанной реализации](symbols-0037.md#sym-36304)

<a id="sym-40654"></a>

## FRigComputedTransform::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 460 · prototype

```
UE_API const FTransform & FRigComputedTransform::Get() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36305)

<a id="sym-40655"></a>

## FRigComputedTransform::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 462 · function

```
void FRigComputedTransform::Set(const FTransform & InTransform)
```

AST · строки 462–474

```
464 Ветка препроцессора — #if WITH_EDITOR
465   Вызывает ensure(InTransform.GetRotation().IsNormalized())
470 Если (Storage)
472   Записывает в *Storage значение InTransform
```

<a id="sym-40656"></a>

## FRigComputedTransform::Equals

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 476 · function

```
bool FRigComputedTransform::Equals(const FTransform & A,const FTransform & B,const float InTolerance=0.0001f)
```

AST · строки 476–481

```
478 Возвращает (A.GetTranslation() - B.GetTranslation()).IsNearlyZero(InTolerance) && A.GetRotation().Equals(B.GetRotation(), InTolerance) && (A.GetScale3D() - B.GetScale3D()).IsNearlyZero(InTolerance)
```

<a id="sym-40657"></a>

## FRigComputedTransform::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 483 · function

```
bool FRigComputedTransform::operator ==(const FRigComputedTransform & Other) const
```

AST · строки 483–486

```
485 Возвращает Equals(Get(), Other.Get())
```

<a id="sym-40658"></a>

## FRigComputedTransform::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 488 · prototype

```
UE_API FRigComputedTransform & FRigComputedTransform::operator =(const FRigComputedTransform & InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36306)

<a id="sym-40659"></a>

## FRigComputedTransform::GetStorageIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 490 · function

```
int32 FRigComputedTransform::GetStorageIndex() const
```

AST · строки 490–493

```
492 Возвращает StorageIndex
```

<a id="sym-40660"></a>

## FRigComputedTransform::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 497 · prototype

```
UE_API void FRigComputedTransform::LinkStorage(const TArrayView<FTransform> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36307)

<a id="sym-40661"></a>

## FRigComputedTransform::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 498 · prototype

```
UE_API void FRigComputedTransform::UnlinkStorage(FRigReusableElementStorage<FTransform> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36308)

<a id="sym-40662"></a>

## FRigLocalAndGlobalTransform::FRigLocalAndGlobalTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 518 · function

```
FRigLocalAndGlobalTransform::FRigLocalAndGlobalTransform()
```

AST · строки 518–521

```
519 Инициализирует — : Local() , Global()
521 Пустое тело функции.
```

<a id="sym-40663"></a>

## FRigLocalAndGlobalTransform::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 523 · prototype

```
UE_API void FRigLocalAndGlobalTransform::Save(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings,const FRigLocalAndGlobalDirtyState & InDirtyState)
```

[Разбор связанной реализации](symbols-0037.md#sym-36309)

<a id="sym-40664"></a>

## FRigLocalAndGlobalTransform::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 524 · prototype

```
UE_API void FRigLocalAndGlobalTransform::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings,FRigLocalAndGlobalDirtyState & OutDirtyState)
```

[Разбор связанной реализации](symbols-0037.md#sym-36310)

<a id="sym-40665"></a>

## FRigLocalAndGlobalTransform::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 526 · prototype

```
UE_API FRigLocalAndGlobalTransform & FRigLocalAndGlobalTransform::operator =(const FRigLocalAndGlobalTransform & InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36311)

<a id="sym-40666"></a>

## FRigLocalAndGlobalTransform::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 536 · prototype

```
UE_API void FRigLocalAndGlobalTransform::LinkStorage(const TArrayView<FTransform> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36312)

<a id="sym-40667"></a>

## FRigLocalAndGlobalTransform::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 537 · prototype

```
UE_API void FRigLocalAndGlobalTransform::UnlinkStorage(FRigReusableElementStorage<FTransform> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36313)

<a id="sym-40668"></a>

## FRigCurrentAndInitialTransform::FRigCurrentAndInitialTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 549 · function

```
FRigCurrentAndInitialTransform::FRigCurrentAndInitialTransform()
```

AST · строки 549–552

```
550 Инициализирует — : Current() , Initial()
552 Пустое тело функции.
```

<a id="sym-40669"></a>

## FRigCurrentAndInitialTransform::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 554 · function

```
const FRigComputedTransform & FRigCurrentAndInitialTransform::operator [](const ERigTransformType::Type InTransformType) const
```

Границы Ctags · строки 554–576

```
556 Выбор ветви — switch(InTransformType)
558   Ветка ERigTransformType::CurrentLocal
560     Возвращает Current.Local
562   Ветка ERigTransformType::CurrentGlobal
564     Возвращает Current.Global
566   Ветка ERigTransformType::InitialLocal
568     Возвращает Initial.Local
570   Ветка default
572     Выходит из ближайшего цикла или switch — break;
575 Возвращает Initial.Global
```

<a id="sym-40670"></a>

## FRigCurrentAndInitialTransform::operator []

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 578 · function

```
FRigComputedTransform & FRigCurrentAndInitialTransform::operator [](const ERigTransformType::Type InTransformType)
```

Границы Ctags · строки 578–600

```
580 Выбор ветви — switch(InTransformType)
582   Ветка ERigTransformType::CurrentLocal
584     Возвращает Current.Local
586   Ветка ERigTransformType::CurrentGlobal
588     Возвращает Current.Global
590   Ветка ERigTransformType::InitialLocal
592     Возвращает Initial.Local
594   Ветка default
596     Выходит из ближайшего цикла или switch — break;
599 Возвращает Initial.Global
```

<a id="sym-40671"></a>

## FRigCurrentAndInitialTransform::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 602 · function

```
const FTransform & FRigCurrentAndInitialTransform::Get(const ERigTransformType::Type InTransformType) const
```

Границы Ctags · строки 602–605

```
604 Возвращает operator[](InTransformType).Get()
```

<a id="sym-40672"></a>

## FRigCurrentAndInitialTransform::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 607 · function

```
void FRigCurrentAndInitialTransform::Set(const ERigTransformType::Type InTransformType,const FTransform & InTransform)
```

AST с фрагментами · строки 607–610

```
609 Фрагмент с неоднозначным синтаксисом — operator[](InTransformType).
609 Вызывает Set(InTransform)
```

<a id="sym-40673"></a>

## FRigCurrentAndInitialTransform::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 612 · prototype

```
UE_API void FRigCurrentAndInitialTransform::Save(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings,const FRigCurrentAndInitialDirtyState & InDirtyState)
```

[Разбор связанной реализации](symbols-0037.md#sym-36314)

<a id="sym-40674"></a>

## FRigCurrentAndInitialTransform::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 613 · prototype

```
UE_API void FRigCurrentAndInitialTransform::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings,FRigCurrentAndInitialDirtyState & OutDirtyState)
```

[Разбор связанной реализации](symbols-0037.md#sym-36315)

<a id="sym-40675"></a>

## FRigCurrentAndInitialTransform::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 615 · function

```
bool FRigCurrentAndInitialTransform::operator ==(const FRigCurrentAndInitialTransform & Other) const
```

AST · строки 615–621

```
617 Возвращает Current.Local == Other.Current.Local && Current.Global == Other.Current.Global && Initial.Local == Other.Initial.Local && Initial.Global == Other.Initial.Global
```

<a id="sym-40676"></a>

## FRigCurrentAndInitialTransform::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 623 · prototype

```
UE_API FRigCurrentAndInitialTransform & FRigCurrentAndInitialTransform::operator =(const FRigCurrentAndInitialTransform & InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36316)

<a id="sym-40677"></a>

## FRigCurrentAndInitialTransform::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 633 · prototype

```
UE_API void FRigCurrentAndInitialTransform::LinkStorage(const TArrayView<FTransform> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36317)

<a id="sym-40678"></a>

## FRigCurrentAndInitialTransform::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 634 · prototype

```
UE_API void FRigCurrentAndInitialTransform::UnlinkStorage(FRigReusableElementStorage<FTransform> & InStorage)
```

[Разбор связанной реализации](symbols-0037.md#sym-36318)

<a id="sym-40679"></a>

## FRigPreferredEulerAngles::FRigPreferredEulerAngles

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 649 · function

```
FRigPreferredEulerAngles::FRigPreferredEulerAngles()
```

AST · строки 649–653

```
650 Инициализирует — : RotationOrder(DefaultRotationOrder) // default for rotator , Current(FVector::ZeroVector) , Initial(FVector::ZeroVector)
653 Пустое тело функции.
```

<a id="sym-40680"></a>

## FRigPreferredEulerAngles::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 655 · prototype

```
UE_API void FRigPreferredEulerAngles::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36319)

<a id="sym-40681"></a>

## FRigPreferredEulerAngles::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 656 · prototype

```
UE_API void FRigPreferredEulerAngles::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36320)

<a id="sym-40682"></a>

## FRigPreferredEulerAngles::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 658 · function

```
bool FRigPreferredEulerAngles::operator ==(const FRigPreferredEulerAngles & Other) const
```

AST · строки 658–663

```
660 Возвращает RotationOrder == Other.RotationOrder && Current == Other.Current && Initial == Other.Initial
```

<a id="sym-40683"></a>

## FRigPreferredEulerAngles::Reset

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 665 · prototype

```
UE_API void FRigPreferredEulerAngles::Reset()
```

[Разбор связанной реализации](symbols-0037.md#sym-36321)

<a id="sym-40684"></a>

## FRigPreferredEulerAngles::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 666 · function

```
FVector & FRigPreferredEulerAngles::Get(bool bInitial=false)
```

Выбирает возвращаемое выражение по условию bInitial. При истинном условии вычисляется Initial, при ложном — Current.

Границы Ctags · строки 666–666

```
666 Возвращает bInitial ? Initial : Current
```

<a id="sym-40685"></a>

## FRigPreferredEulerAngles::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 667 · function

```
const FVector & FRigPreferredEulerAngles::Get(bool bInitial=false) const
```

Выбирает возвращаемое выражение по условию bInitial. При истинном условии вычисляется Initial, при ложном — Current.

Границы Ctags · строки 667–667

```
667 Возвращает bInitial ? Initial : Current
```

<a id="sym-40686"></a>

## FRigPreferredEulerAngles::GetRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 668 · prototype

```
UE_API FRotator FRigPreferredEulerAngles::GetRotator(bool bInitial=false) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36322)

<a id="sym-40687"></a>

## FRigPreferredEulerAngles::SetRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 669 · prototype

```
UE_API FRotator FRigPreferredEulerAngles::SetRotator(const FRotator & InValue,bool bInitial=false,bool bFixEulerFlips=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36323)

<a id="sym-40688"></a>

## FRigPreferredEulerAngles::GetAngles

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 670 · prototype

```
UE_API FVector FRigPreferredEulerAngles::GetAngles(bool bInitial=false,EEulerRotationOrder InRotationOrder=DefaultRotationOrder) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36324)

<a id="sym-40689"></a>

## FRigPreferredEulerAngles::SetAngles

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 671 · prototype

```
UE_API void FRigPreferredEulerAngles::SetAngles(const FVector & InValue,bool bInitial=false,EEulerRotationOrder InRotationOrder=DefaultRotationOrder,bool bFixEulerFlips=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36325)

<a id="sym-40690"></a>

## FRigPreferredEulerAngles::SetRotationOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 672 · prototype

```
UE_API void FRigPreferredEulerAngles::SetRotationOrder(EEulerRotationOrder InRotationOrder)
```

[Разбор связанной реализации](symbols-0037.md#sym-36326)

<a id="sym-40691"></a>

## FRigPreferredEulerAngles::GetRotatorFromQuat

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 675 · prototype

```
UE_API FRotator FRigPreferredEulerAngles::GetRotatorFromQuat(const FQuat & InQuat) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36327)

<a id="sym-40692"></a>

## FRigPreferredEulerAngles::GetQuatFromRotator

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 676 · prototype

```
UE_API FQuat FRigPreferredEulerAngles::GetQuatFromRotator(const FRotator & InRotator) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36328)

<a id="sym-40693"></a>

## FRigElementHandle::FRigElementHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 699 · function

```
FRigElementHandle::FRigElementHandle()
```

AST · строки 699–702

```
700 Инициализирует — : Hierarchy(nullptr) , Key()
702 Пустое тело функции.
```

<a id="sym-40694"></a>

## FRigElementHandle::FRigElementHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 704 · prototype

```
UE_API FRigElementHandle::FRigElementHandle(URigHierarchy * InHierarchy,const FRigElementKey & InKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36329)

<a id="sym-40695"></a>

## FRigElementHandle::FRigElementHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 705 · prototype

```
UE_API FRigElementHandle::FRigElementHandle(URigHierarchy * InHierarchy,const FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0037.md#sym-36330)

<a id="sym-40696"></a>

## FRigElementHandle::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 707 · function

```
bool FRigElementHandle::IsValid() const
```

AST · строки 707–707

```
707 Возвращает Get() != nullptr
```

<a id="sym-40697"></a>

## FRigElementHandle::operator bool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 708 · function

```
FRigElementHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 708–708

```
708 Возвращает IsValid()
```

<a id="sym-40698"></a>

## FRigElementHandle::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 710 · function

```
const URigHierarchy * FRigElementHandle::GetHierarchy() const
```

Возвращает результат Hierarchy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–710

```
710 Возвращает Hierarchy.Get()
```

<a id="sym-40699"></a>

## FRigElementHandle::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 711 · function

```
URigHierarchy * FRigElementHandle::GetHierarchy()
```

Возвращает результат Hierarchy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–711

```
711 Возвращает Hierarchy.Get()
```

<a id="sym-40700"></a>

## FRigElementHandle::GetKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 712 · function

```
const FRigElementKey & FRigElementHandle::GetKey() const
```

Границы Ctags · строки 712–712

```
712 Возвращает Key
```

<a id="sym-40701"></a>

## FRigElementHandle::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 714 · prototype

```
UE_API const FRigBaseElement * FRigElementHandle::Get() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36331)

<a id="sym-40702"></a>

## FRigElementHandle::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 715 · prototype

```
UE_API FRigBaseElement * FRigElementHandle::Get()
```

[Разбор связанной реализации](symbols-0037.md#sym-36332)

<a id="sym-40703"></a>

## FRigElementHandle::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 718 · function

```
T * FRigElementHandle::Get()
```

AST · строки 718–721

```
720 Возвращает Cast<T>(Get())
```

<a id="sym-40704"></a>

## FRigElementHandle::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 724 · function

```
const T * FRigElementHandle::Get() const
```

AST · строки 724–727

```
726 Возвращает Cast<T>(Get())
```

<a id="sym-40705"></a>

## FRigElementHandle::GetChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 730 · function

```
T * FRigElementHandle::GetChecked()
```

AST · строки 730–733

```
732 Возвращает CastChecked<T>(Get())
```

<a id="sym-40706"></a>

## FRigElementHandle::GetChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 736 · function

```
const T * FRigElementHandle::GetChecked() const
```

AST · строки 736–739

```
738 Возвращает CastChecked<T>(Get())
```

<a id="sym-40707"></a>

## FRigComponentHandle::FRigComponentHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 751 · function

```
FRigComponentHandle::FRigComponentHandle()
```

AST · строки 751–754

```
752 Инициализирует — : Key()
753 Пустое тело функции.
```

<a id="sym-40708"></a>

## FRigComponentHandle::FRigComponentHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 756 · prototype

```
UE_API FRigComponentHandle::FRigComponentHandle(URigHierarchy * InHierarchy,const FRigComponentKey & InKey)
```

[Разбор связанной реализации](symbols-0037.md#sym-36333)

<a id="sym-40709"></a>

## FRigComponentHandle::FRigComponentHandle

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 757 · prototype

```
UE_API FRigComponentHandle::FRigComponentHandle(URigHierarchy * InHierarchy,const FRigBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0037.md#sym-36334)

<a id="sym-40710"></a>

## FRigComponentHandle::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 759 · function

```
bool FRigComponentHandle::IsValid() const
```

AST · строки 759–759

```
759 Возвращает Get() != nullptr
```

<a id="sym-40711"></a>

## FRigComponentHandle::operator bool

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 760 · function

```
FRigComponentHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 760–760

```
760 Возвращает IsValid()
```

<a id="sym-40712"></a>

## FRigComponentHandle::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 762 · function

```
const URigHierarchy * FRigComponentHandle::GetHierarchy() const
```

Возвращает результат Hierarchy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 762–762

```
762 Возвращает Hierarchy.Get()
```

<a id="sym-40713"></a>

## FRigComponentHandle::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 763 · function

```
URigHierarchy * FRigComponentHandle::GetHierarchy()
```

Возвращает результат Hierarchy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 763–763

```
763 Возвращает Hierarchy.Get()
```

<a id="sym-40714"></a>

## FRigComponentHandle::GetElementKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 764 · function

```
const FRigElementKey & FRigComponentHandle::GetElementKey() const
```

Границы Ctags · строки 764–764

```
764 Возвращает Key.ElementKey
```

<a id="sym-40715"></a>

## FRigComponentHandle::GetComponentKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 765 · function

```
const FRigComponentKey & FRigComponentHandle::GetComponentKey() const
```

Границы Ctags · строки 765–765

```
765 Возвращает Key
```

<a id="sym-40716"></a>

## FRigComponentHandle::GetComponentName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 766 · function

```
const FName & FRigComponentHandle::GetComponentName() const
```

Границы Ctags · строки 766–766

```
766 Возвращает Key.Name
```

<a id="sym-40717"></a>

## FRigComponentHandle::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 768 · prototype

```
UE_API const FRigBaseComponent * FRigComponentHandle::Get() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36335)

<a id="sym-40718"></a>

## FRigComponentHandle::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 769 · prototype

```
UE_API FRigBaseComponent * FRigComponentHandle::Get()
```

[Разбор связанной реализации](symbols-0037.md#sym-36336)

<a id="sym-40719"></a>

## FRigComponentHandle::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 772 · function

```
T * FRigComponentHandle::Get()
```

AST · строки 772–775

```
774 Возвращает Cast<T>(Get())
```

<a id="sym-40720"></a>

## FRigComponentHandle::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 778 · function

```
const T * FRigComponentHandle::Get() const
```

AST · строки 778–781

```
780 Возвращает Cast<T>(Get())
```

<a id="sym-40721"></a>

## FRigComponentHandle::GetChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 784 · function

```
T * FRigComponentHandle::GetChecked()
```

AST · строки 784–787

```
786 Возвращает CastChecked<T>(Get())
```

<a id="sym-40722"></a>

## FRigComponentHandle::GetChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 790 · function

```
const T * FRigComponentHandle::GetChecked() const
```

AST · строки 790–793

```
792 Возвращает CastChecked<T>(Get())
```

<a id="sym-40723"></a>

## FRigBaseElement::FRigBaseElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 827 · prototype

```
FRigBaseElement::FRigBaseElement()
```

Явное объявление · строки 827–827

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40724"></a>

## FRigBaseElement::~FRigBaseElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 828 · prototype

```
UE_API FRigBaseElement::~FRigBaseElement()
```

[Разбор связанной реализации](symbols-0037.md#sym-36266)

<a id="sym-40725"></a>

## FRigBaseElement::FRigBaseElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 830 · function

```
FRigBaseElement::FRigBaseElement(const FRigBaseElement & InOther)
```

AST · строки 830–833

```
832 Записывает в *this значение InOther
```

<a id="sym-40726"></a>

## FRigBaseElement::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 835 · function

```
FRigBaseElement & FRigBaseElement::operator =(const FRigBaseElement & InOther)
```

Границы Ctags · строки 835–848

```
841 Записывает в Key значение InOther.Key
842 Вызывает CachedNameString.Reset()
843 Записывает в Index значение InOther.Index
844 Записывает в SubIndex значение InOther.SubIndex
845 Записывает в CreatedAtInstructionIndex значение InOther.CreatedAtInstructionIndex
846 Записывает в bSelected значение InOther.bSelected
847 Возвращает *this
```

<a id="sym-40727"></a>

## FRigBaseElement::GetElementTypeIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 850 · function

```
int32 FRigBaseElement::GetElementTypeIndex() const
```

AST · строки 850–850

```
850 Возвращает ElementTypeIndex
```

<a id="sym-40728"></a>

## FRigBaseElement::GetElementTypeCount

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 851 · function

```
int32 FRigBaseElement::GetElementTypeCount()
```

AST · строки 851–851

```
851 Возвращает EElementIndex::Max
```

<a id="sym-40729"></a>

## FRigBaseElement::FRigBaseElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 855 · function

```
FRigBaseElement::FRigBaseElement(URigHierarchy * InOwner,ERigElementType InElementType)
```

AST · строки 855–859

```
856 Инициализирует — : Owner(InOwner) , Key(InElementType)
858 Пустое тело функции.
```

<a id="sym-40730"></a>

## FRigBaseElement::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 861 · function

```
bool FRigBaseElement::IsClassOf(const FRigBaseElement * InElement)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 861–864

```
863 Возвращает true
```

<a id="sym-40731"></a>

## FRigBaseElement::GetScriptStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 906 · function

```
UScriptStruct * FRigBaseElement::GetScriptStruct() const
```

Возвращает результат FRigBaseElement::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–906

```
906 Возвращает FRigBaseElement::StaticStruct()
```

<a id="sym-40732"></a>

## FRigBaseElement::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 907 · prototype

```
UE_API void FRigBaseElement::Serialize(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36267)

<a id="sym-40733"></a>

## FRigBaseElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 908 · prototype

```
UE_API void FRigBaseElement::Save(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36268)

<a id="sym-40734"></a>

## FRigBaseElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 909 · prototype

```
UE_API void FRigBaseElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36269)

<a id="sym-40735"></a>

## FRigBaseElement::GetFName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 911 · function

```
const FName & FRigBaseElement::GetFName() const
```

Границы Ctags · строки 911–911

```
911 Возвращает Key.Name
```

<a id="sym-40736"></a>

## FRigBaseElement::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 912 · function

```
const FString & FRigBaseElement::GetName() const
```

Границы Ctags · строки 912–919

```
914 Если (CachedNameString.IsEmpty() && !Key.Name.IsNone())
916   Записывает в CachedNameString значение Key.Name.ToString()
918 Возвращает CachedNameString
```

<a id="sym-40737"></a>

## FRigBaseElement::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 920 · function

```
const FName & FRigBaseElement::GetDisplayName() const
```

Возвращает результат GetFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 920–920

```
920 Возвращает GetFName()
```

<a id="sym-40738"></a>

## FRigBaseElement::GetType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 921 · function

```
ERigElementType FRigBaseElement::GetType() const
```

AST · строки 921–921

```
921 Возвращает Key.Type
```

<a id="sym-40739"></a>

## FRigBaseElement::GetKey

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 922 · function

```
const FRigElementKey & FRigBaseElement::GetKey() const
```

Границы Ctags · строки 922–922

```
922 Возвращает Key
```

<a id="sym-40740"></a>

## FRigBaseElement::GetKeyAndIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 923 · function

```
FRigElementKeyAndIndex FRigBaseElement::GetKeyAndIndex() const
```

AST · строки 923–923

```
923 Возвращает {Key, Index}
```

<a id="sym-40741"></a>

## FRigBaseElement::GetIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 924 · function

```
int32 FRigBaseElement::GetIndex() const
```

AST · строки 924–924

```
924 Возвращает Index
```

<a id="sym-40742"></a>

## FRigBaseElement::GetSubIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 925 · function

```
int32 FRigBaseElement::GetSubIndex() const
```

AST · строки 925–925

```
925 Возвращает SubIndex
```

<a id="sym-40743"></a>

## FRigBaseElement::IsSelected

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 926 · function

```
bool FRigBaseElement::IsSelected() const
```

AST · строки 926–926

```
926 Возвращает bSelected
```

<a id="sym-40744"></a>

## FRigBaseElement::GetCreatedAtInstructionIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 927 · function

```
int32 FRigBaseElement::GetCreatedAtInstructionIndex() const
```

AST · строки 927–927

```
927 Возвращает CreatedAtInstructionIndex
```

<a id="sym-40745"></a>

## FRigBaseElement::GetSpawnIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 928 · function

```
int32 FRigBaseElement::GetSpawnIndex() const
```

AST · строки 928–928

```
928 Возвращает SpawnIndex
```

<a id="sym-40746"></a>

## FRigBaseElement::IsProcedural

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 929 · function

```
bool FRigBaseElement::IsProcedural() const
```

Результат определяет оператор != для левого операнда CreatedAtInstructionIndex и правого операнда INDEX_NONE.

AST · строки 929–929

```
929 Возвращает CreatedAtInstructionIndex != INDEX_NONE
```

<a id="sym-40747"></a>

## FRigBaseElement::GetOwner

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 930 · function

```
const URigHierarchy * FRigBaseElement::GetOwner() const
```

AST · строки 930–930

```
930 Возвращает Owner
```

<a id="sym-40748"></a>

## FRigBaseElement::GetOwner

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 931 · function

```
URigHierarchy * FRigBaseElement::GetOwner()
```

AST · строки 931–931

```
931 Возвращает Owner
```

<a id="sym-40749"></a>

## FRigBaseElement::GetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 934 · prototype

```
UE_API FRigBaseMetadata * FRigBaseElement::GetMetadata(const FName & InName,ERigMetadataType InType=ERigMetadataType::Invalid)
```

[Разбор связанной реализации](symbols-0037.md#sym-36270)

Комментарий исходника

```
Metadata
```

<a id="sym-40750"></a>

## FRigBaseElement::GetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 935 · prototype

```
UE_API const FRigBaseMetadata * FRigBaseElement::GetMetadata(const FName & InName,ERigMetadataType InType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36271)

<a id="sym-40751"></a>

## FRigBaseElement::SetMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 936 · prototype

```
UE_API bool FRigBaseElement::SetMetadata(const FName & InName,ERigMetadataType InType,const void * InData,int32 InSize)
```

[Разбор связанной реализации](symbols-0037.md#sym-36272)

<a id="sym-40752"></a>

## FRigBaseElement::SetupValidMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 937 · prototype

```
UE_API FRigBaseMetadata * FRigBaseElement::SetupValidMetadata(const FName & InName,ERigMetadataType InType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36273)

<a id="sym-40753"></a>

## FRigBaseElement::RemoveMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 938 · prototype

```
UE_API bool FRigBaseElement::RemoveMetadata(const FName & InName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36274)

<a id="sym-40754"></a>

## FRigBaseElement::RemoveAllMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 939 · prototype

```
UE_API bool FRigBaseElement::RemoveAllMetadata()
```

[Разбор связанной реализации](symbols-0037.md#sym-36275)

<a id="sym-40755"></a>

## FRigBaseElement::NotifyMetadataTagChanged

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 941 · prototype

```
UE_API void FRigBaseElement::NotifyMetadataTagChanged(const FName & InTag,bool bAdded)
```

[Разбор связанной реализации](symbols-0037.md#sym-36276)

<a id="sym-40756"></a>

## FRigBaseElement::NumComponents

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 944 · prototype

```
UE_API int32 FRigBaseElement::NumComponents() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36277)

Комментарий исходника

```
Components
```

<a id="sym-40757"></a>

## FRigBaseElement::GetComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 945 · prototype

```
UE_API const FRigBaseComponent * FRigBaseElement::GetComponent(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36278)

<a id="sym-40758"></a>

## FRigBaseElement::GetComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 946 · prototype

```
UE_API FRigBaseComponent * FRigBaseElement::GetComponent(int32 InIndex)
```

[Разбор связанной реализации](symbols-0037.md#sym-36279)

<a id="sym-40759"></a>

## FRigBaseElement::FindComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 947 · prototype

```
UE_API const FRigBaseComponent * FRigBaseElement::FindComponent(const FName & InName) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36280)

<a id="sym-40760"></a>

## FRigBaseElement::FindComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 948 · prototype

```
UE_API FRigBaseComponent * FRigBaseElement::FindComponent(const FName & InName)
```

[Разбор связанной реализации](symbols-0037.md#sym-36281)

<a id="sym-40761"></a>

## FRigBaseElement::GetFirstComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 949 · prototype

```
UE_API const FRigBaseComponent * FRigBaseElement::GetFirstComponent(const UScriptStruct * InComponentStruct) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36282)

<a id="sym-40762"></a>

## FRigBaseElement::GetFirstComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 950 · prototype

```
UE_API FRigBaseComponent * FRigBaseElement::GetFirstComponent(const UScriptStruct * InComponentStruct)
```

[Разбор связанной реализации](symbols-0037.md#sym-36283)

<a id="sym-40763"></a>

## FRigBaseElement::GetComponentKeys

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 951 · prototype

```
UE_API TArray<FRigComponentKey> FRigBaseElement::GetComponentKeys() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36284)

<a id="sym-40764"></a>

## FRigBaseElement::GetFirstComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 954 · function

```
const T * FRigBaseElement::GetFirstComponent() const
```

AST · строки 954–957

```
956 Возвращает Cast<T>(GetFirstComponent(T::StaticStruct()))
```

<a id="sym-40765"></a>

## FRigBaseElement::GetFirstComponent

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 960 · function

```
T * FRigBaseElement::GetFirstComponent()
```

AST · строки 960–963

```
962 Возвращает Cast<T>(GetFirstComponent(T::StaticStruct()))
```

<a id="sym-40766"></a>

## FRigBaseElement::GetNumTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 965 · function

```
int32 FRigBaseElement::GetNumTransforms() const
```

AST · строки 965–965

```
965 Возвращает 0
```

<a id="sym-40767"></a>

## FRigBaseElement::GetNumCurves

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 966 · function

```
int32 FRigBaseElement::GetNumCurves() const
```

AST · строки 966–966

```
966 Возвращает 0
```

<a id="sym-40768"></a>

## FRigBaseElement::IsA

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 968 · function

```
bool FRigBaseElement::IsA(const UScriptStruct * InScriptStruct) const
```

AST · строки 968–971

```
970 Возвращает GetScriptStruct()->IsChildOf(InScriptStruct)
```

<a id="sym-40769"></a>

## FRigBaseElement::IsA

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 974 · function

```
bool FRigBaseElement::IsA() const
```

Возвращает результат T::IsClassOf с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–974

```
974 Возвращает T::IsClassOf(this)
```

<a id="sym-40770"></a>

## FRigBaseElement::IsTypeOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 976 · function

```
bool FRigBaseElement::IsTypeOf(ERigElementType InElementType) const
```

Возвращает результат Key.IsTypeOf с аргументами InElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 976–979

```
978 Возвращает Key.IsTypeOf(InElementType)
```

<a id="sym-40771"></a>

## Cast

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 982 · function

```
const T * Cast(const FRigBaseElement * InElement)
```

AST · строки 982–992

```
984 Если (InElement)
986   Если (InElement->IsA<T>())
988     Возвращает static_cast<const T*>(InElement)
991 Возвращает nullptr
```

<a id="sym-40772"></a>

## Cast

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 995 · function

```
T * Cast(FRigBaseElement * InElement)
```

AST · строки 995–1005

```
997 Если (InElement)
999   Если (InElement->IsA<T>())
1001     Возвращает static_cast<T*>(InElement)
1004 Возвращает nullptr
```

<a id="sym-40773"></a>

## CastChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1008 · function

```
const T * CastChecked(const FRigBaseElement * InElement)
```

AST · строки 1008–1013

```
1010 Объявляет — const T* Element = Cast<T>(InElement);
1011 Вызывает check(Element)
1012 Возвращает Element
```

<a id="sym-40774"></a>

## CastChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1016 · function

```
T * CastChecked(FRigBaseElement * InElement)
```

AST · строки 1016–1021

```
1018 Объявляет — T* Element = Cast<T>(InElement);
1019 Вызывает check(Element)
1020 Возвращает Element
```

<a id="sym-40775"></a>

## FRigBaseElement::CopyPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1023 · function

```
void FRigBaseElement::CopyPose(FRigBaseElement * InOther,bool bCurrent,bool bInitial,bool bWeights)
```

AST · строки 1023–1023

```
1023 Пустое тело функции.
```

<a id="sym-40776"></a>

## FRigBaseElement::InitializeFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1028 · prototype

```
UE_API void FRigBaseElement::InitializeFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36285)

Комментарий исходника

```
Used to initialize this base element during URigHierarchy::CopyHierarchy. Once all elements are
initialized, the sub-class data copying is done using CopyFrom.
```

<a id="sym-40777"></a>

## FRigBaseElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1031 · prototype

```
UE_API void FRigBaseElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36286)

Комментарий исходника

```
helper function to be called as part of URigHierarchy::CopyHierarchy
```

<a id="sym-40778"></a>

## FRigBaseElement::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1033 · function

```
void FRigBaseElement::LinkStorage(const TArrayView<FTransform> & InTransforms,const TArrayView<bool> & InDirtyStates,const TArrayView<float> & InCurves)
```

AST · строки 1033–1033

```
1033 Пустое тело функции.
```

<a id="sym-40779"></a>

## FRigBaseElement::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1034 · function

```
void FRigBaseElement::UnlinkStorage(FRigReusableElementStorage<FTransform> & InTransforms,FRigReusableElementStorage<bool> & InDirtyStates,FRigReusableElementStorage<float> & InCurves)
```

AST · строки 1034–1034

```
1034 Пустое тело функции.
```

<a id="sym-40780"></a>

## FRigTransformElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1047 · prototype

```
FRigTransformElement::DECLARE_RIG_ELEMENT_METHODS(FRigTransformElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40781"></a>

## FRigTransformElement::FRigTransformElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1051 · prototype

```
FRigTransformElement::FRigTransformElement()
```

Явное объявление · строки 1051–1051

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40782"></a>

## FRigTransformElement::FRigTransformElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1052 · function

```
FRigTransformElement::FRigTransformElement(const FRigTransformElement & InOther)
```

AST · строки 1052–1055

```
1054 Записывает в *this значение InOther
```

<a id="sym-40783"></a>

## FRigTransformElement::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1056 · function

```
FRigTransformElement & FRigTransformElement::operator =(const FRigTransformElement & InOther)
```

Границы Ctags · строки 1056–1062

```
1058 Вызывает Super::operator=(InOther)
1059 Записывает в GetTransform() значение InOther.GetTransform()
1060 Записывает в GetDirtyState() значение InOther.GetDirtyState()
1061 Возвращает *this
```

<a id="sym-40784"></a>

## FRigTransformElement::~FRigTransformElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1063 · prototype

```
FRigTransformElement::~FRigTransformElement()
```

Явное объявление · строки 1063–1063

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40785"></a>

## FRigTransformElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1065 · prototype

```
UE_API void FRigTransformElement::Save(FArchive & A,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36337)

<a id="sym-40786"></a>

## FRigTransformElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1066 · prototype

```
UE_API void FRigTransformElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36338)

<a id="sym-40787"></a>

## FRigTransformElement::CopyPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1068 · prototype

```
UE_API void FRigTransformElement::CopyPose(FRigBaseElement * InOther,bool bCurrent,bool bInitial,bool bWeights)
```

[Разбор связанной реализации](symbols-0037.md#sym-36339)

<a id="sym-40788"></a>

## FRigTransformElement::GetNumTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1071 · function

```
int32 FRigTransformElement::GetNumTransforms() const
```

AST · строки 1071–1071

```
1071 Возвращает 4
```

<a id="sym-40789"></a>

## FRigTransformElement::GetTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1073 · prototype

```
UE_API const FRigCurrentAndInitialTransform & FRigTransformElement::GetTransform() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36340)

<a id="sym-40790"></a>

## FRigTransformElement::GetTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1074 · prototype

```
UE_API FRigCurrentAndInitialTransform & FRigTransformElement::GetTransform()
```

[Разбор связанной реализации](symbols-0037.md#sym-36341)

<a id="sym-40791"></a>

## FRigTransformElement::GetDirtyState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1075 · prototype

```
UE_API const FRigCurrentAndInitialDirtyState & FRigTransformElement::GetDirtyState() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36342)

<a id="sym-40792"></a>

## FRigTransformElement::GetDirtyState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1076 · prototype

```
UE_API FRigCurrentAndInitialDirtyState & FRigTransformElement::GetDirtyState()
```

[Разбор связанной реализации](symbols-0037.md#sym-36343)

<a id="sym-40793"></a>

## FRigTransformElement::IsElementDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1078 · prototype

```
UE_API bool FRigTransformElement::IsElementDirty(ERigTransformType::Type InTransformType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36344)

<a id="sym-40794"></a>

## FRigTransformElement::MarkElementDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1079 · prototype

```
UE_API void FRigTransformElement::MarkElementDirty(ERigTransformType::Type InTransformType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36345)

<a id="sym-40795"></a>

## FRigTransformElement::FRigTransformElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1083 · function

```
FRigTransformElement::FRigTransformElement(URigHierarchy * InOwner,const ERigElementType InType)
```

AST · строки 1083–1085

```
1083 Инициализирует — : FRigBaseElement(InOwner, InType)
1085 Пустое тело функции.
```

<a id="sym-40796"></a>

## FRigTransformElement::FElementToDirty::FElementToDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1095 · function

```
FRigTransformElement::FElementToDirty::FElementToDirty()
```

AST · строки 1095–1098

```
1096 Инициализирует — : Element(nullptr) , HierarchyDistance(INDEX_NONE)
1098 Пустое тело функции.
```

<a id="sym-40797"></a>

## FRigTransformElement::FElementToDirty::FElementToDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1100 · function

```
FRigTransformElement::FElementToDirty::FElementToDirty(FRigTransformElement * InElement,int32 InHierarchyDistance=INDEX_NONE)
```

AST · строки 1100–1103

```
1101 Инициализирует — : Element(InElement) , HierarchyDistance(InHierarchyDistance)
1103 Пустое тело функции.
```

<a id="sym-40798"></a>

## FRigTransformElement::FElementToDirty::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1105 · function

```
bool FRigTransformElement::FElementToDirty::operator ==(const FElementToDirty & Other) const
```

Результат определяет оператор == для левого операнда Element и правого операнда Other.Element.

AST · строки 1105–1108

```
1107 Возвращает Element == Other.Element
```

<a id="sym-40799"></a>

## FRigTransformElement::FElementToDirty::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1110 · function

```
bool FRigTransformElement::FElementToDirty::operator !=(const FElementToDirty & Other) const
```

Результат определяет оператор != для левого операнда Element и правого операнда Other.Element.

AST · строки 1110–1113

```
1112 Возвращает Element != Other.Element
```

<a id="sym-40800"></a>

## FRigTransformElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1123 · prototype

```
UE_API void FRigTransformElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36346)

<a id="sym-40801"></a>

## FRigTransformElement::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1125 · prototype

```
UE_API void FRigTransformElement::LinkStorage(const TArrayView<FTransform> & InTransforms,const TArrayView<bool> & InDirtyStates,const TArrayView<float> & InCurves)
```

[Разбор связанной реализации](symbols-0037.md#sym-36347)

<a id="sym-40802"></a>

## FRigTransformElement::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1126 · prototype

```
UE_API void FRigTransformElement::UnlinkStorage(FRigReusableElementStorage<FTransform> & InTransforms,FRigReusableElementStorage<bool> & InDirtyStates,FRigReusableElementStorage<float> & InCurves)
```

[Разбор связанной реализации](symbols-0037.md#sym-36348)

<a id="sym-40803"></a>

## FRigSingleParentElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1138 · prototype

```
FRigSingleParentElement::DECLARE_RIG_ELEMENT_METHODS(FRigSingleParentElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40804"></a>

## FRigSingleParentElement::FRigSingleParentElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1142 · prototype

```
FRigSingleParentElement::FRigSingleParentElement()
```

Явное объявление · строки 1142–1142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40805"></a>

## FRigSingleParentElement::~FRigSingleParentElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1143 · prototype

```
FRigSingleParentElement::~FRigSingleParentElement()
```

Явное объявление · строки 1143–1143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40806"></a>

## FRigSingleParentElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1145 · prototype

```
UE_API void FRigSingleParentElement::Save(FArchive & A,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36349)

<a id="sym-40807"></a>

## FRigSingleParentElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1146 · prototype

```
UE_API void FRigSingleParentElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36350)

<a id="sym-40808"></a>

## FRigSingleParentElement::FRigSingleParentElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1151 · function

```
FRigSingleParentElement::FRigSingleParentElement(URigHierarchy * InOwner,ERigElementType InType)
```

AST · строки 1151–1153

```
1152 Инициализирует — : FRigTransformElement(InOwner, InType)
1153 Пустое тело функции.
```

<a id="sym-40809"></a>

## FRigSingleParentElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1155 · prototype

```
UE_API void FRigSingleParentElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36351)

<a id="sym-40810"></a>

## FRigElementWeight::FRigElementWeight

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1176 · function

```
FRigElementWeight::FRigElementWeight()
```

AST · строки 1176–1180

```
1177 Инициализирует — : Location(1.f) , Rotation(1.f) , Scale(1.f)
1180 Пустое тело функции.
```

<a id="sym-40811"></a>

## FRigElementWeight::FRigElementWeight

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1182 · function

```
FRigElementWeight::FRigElementWeight(float InWeight)
```

AST · строки 1182–1186

```
1183 Инициализирует — : Location(InWeight) , Rotation(InWeight) , Scale(InWeight)
1186 Пустое тело функции.
```

<a id="sym-40812"></a>

## FRigElementWeight::FRigElementWeight

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1188 · function

```
FRigElementWeight::FRigElementWeight(float InLocation,float InRotation,float InScale)
```

AST · строки 1188–1192

```
1189 Инициализирует — : Location(InLocation) , Rotation(InRotation) , Scale(InScale)
1192 Пустое тело функции.
```

<a id="sym-40813"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1194 · function

```
FArchive & operator <<(FArchive & Ar,FRigElementWeight & Weight)
```

Границы Ctags · строки 1194–1200

```
1196 Операция — Ar << Weight.Location
1197 Операция — Ar << Weight.Rotation
1198 Операция — Ar << Weight.Scale
1199 Возвращает Ar
```

<a id="sym-40814"></a>

## FRigElementWeight::AffectsLocation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1202 · function

```
bool FRigElementWeight::AffectsLocation() const
```

Результат определяет оператор > для левого операнда Location и правого операнда SMALL_NUMBER.

AST · строки 1202–1205

```
1204 Возвращает Location > SMALL_NUMBER
```

<a id="sym-40815"></a>

## FRigElementWeight::AffectsRotation

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1207 · function

```
bool FRigElementWeight::AffectsRotation() const
```

Результат определяет оператор > для левого операнда Rotation и правого операнда SMALL_NUMBER.

AST · строки 1207–1210

```
1209 Возвращает Rotation > SMALL_NUMBER
```

<a id="sym-40816"></a>

## FRigElementWeight::AffectsScale

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1212 · function

```
bool FRigElementWeight::AffectsScale() const
```

Результат определяет оператор > для левого операнда Scale и правого операнда SMALL_NUMBER.

AST · строки 1212–1215

```
1214 Возвращает Scale > SMALL_NUMBER
```

<a id="sym-40817"></a>

## FRigElementWeight::IsAlmostZero

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1217 · function

```
bool FRigElementWeight::IsAlmostZero() const
```

AST · строки 1217–1220

```
1219 Возвращает !AffectsLocation() && !AffectsRotation() && !AffectsScale()
```

<a id="sym-40818"></a>

## operator *

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1222 · function

```
FRigElementWeight operator *(FRigElementWeight InWeight,float InScale)
```

Возвращает результат FRigElementWeight с аргументами InWeight.Location * InScale, InWeight.Rotation * InScale, InWeight.Scale * InScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1222–1225

```
1224 Возвращает FRigElementWeight(InWeight.Location * InScale, InWeight.Rotation * InScale, InWeight.Scale * InScale)
```

<a id="sym-40819"></a>

## operator *

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1227 · function

```
FRigElementWeight operator *(float InScale,FRigElementWeight InWeight)
```

Возвращает результат FRigElementWeight с аргументами InWeight.Location * InScale, InWeight.Rotation * InScale, InWeight.Scale * InScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1227–1230

```
1229 Возвращает FRigElementWeight(InWeight.Location * InScale, InWeight.Rotation * InScale, InWeight.Scale * InScale)
```

<a id="sym-40820"></a>

## FRigElementParentConstraint::FRigElementParentConstraint

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1245 · function

```
FRigElementParentConstraint::FRigElementParentConstraint()
```

AST · строки 1245–1251

```
1246 Инициализирует — : ParentElement(nullptr) , DisplayLabel(NAME_None)
1249 Записывает в Cache значение FTransform::Identity
1250 Записывает в bCacheIsDirty значение true
```

<a id="sym-40821"></a>

## FRigElementParentConstraint::GetWeight

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1253 · function

```
const FRigElementWeight & FRigElementParentConstraint::GetWeight(bool bInitial=false) const
```

Выбирает возвращаемое выражение по условию bInitial. При истинном условии вычисляется InitialWeight, при ложном — Weight.

Границы Ctags · строки 1253–1256

```
1255 Возвращает bInitial ? InitialWeight : Weight
```

<a id="sym-40822"></a>

## FRigElementParentConstraint::CopyPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1258 · function

```
void FRigElementParentConstraint::CopyPose(const FRigElementParentConstraint & InOther,bool bCurrent,bool bInitial)
```

AST · строки 1258–1269

```
1260 Если (bCurrent)
1262   Записывает в Weight значение InOther.Weight
1264 Если (bInitial)
1266   Записывает в InitialWeight значение InOther.InitialWeight
1268 Записывает в bCacheIsDirty значение true
```

<a id="sym-40823"></a>

## FRigMultiParentElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1282 · prototype

```
FRigMultiParentElement::DECLARE_RIG_ELEMENT_METHODS(FRigMultiParentElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40824"></a>

## FRigMultiParentElement::FRigMultiParentElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1286 · prototype

```
FRigMultiParentElement::FRigMultiParentElement()
```

Явное объявление · строки 1286–1286

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40825"></a>

## FRigMultiParentElement::~FRigMultiParentElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1287 · prototype

```
FRigMultiParentElement::~FRigMultiParentElement()
```

Явное объявление · строки 1287–1287

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40826"></a>

## FRigMultiParentElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1289 · prototype

```
UE_API void FRigMultiParentElement::Save(FArchive & A,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36352)

<a id="sym-40827"></a>

## FRigMultiParentElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1290 · prototype

```
UE_API void FRigMultiParentElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36353)

<a id="sym-40828"></a>

## FRigMultiParentElement::CopyPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1292 · prototype

```
UE_API void FRigMultiParentElement::CopyPose(FRigBaseElement * InOther,bool bCurrent,bool bInitial,bool bWeights)
```

[Разбор связанной реализации](symbols-0037.md#sym-36355)

<a id="sym-40829"></a>

## FRigMultiParentElement::IsElementDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1294 · prototype

```
UE_API bool FRigMultiParentElement::IsElementDirty(ERigTransformType::Type InTransformType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36357)

<a id="sym-40830"></a>

## FRigMultiParentElement::MarkElementDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1295 · prototype

```
UE_API void FRigMultiParentElement::MarkElementDirty(ERigTransformType::Type InTransformType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36358)

<a id="sym-40831"></a>

## FRigMultiParentElement::FRigMultiParentElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1301 · function

```
FRigMultiParentElement::FRigMultiParentElement(URigHierarchy * InOwner,const ERigElementType InType)
```

AST · строки 1301–1303

```
1302 Инициализирует — : FRigTransformElement(InOwner, InType)
1303 Пустое тело функции.
```

<a id="sym-40832"></a>

## FRigMultiParentElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1305 · prototype

```
UE_API void FRigMultiParentElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36354)

<a id="sym-40833"></a>

## FRigBoneElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1320 · prototype

```
FRigBoneElement::DECLARE_RIG_ELEMENT_METHODS(FRigBoneElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40834"></a>

## FRigBoneElement::FRigBoneElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1327 · function

```
FRigBoneElement::FRigBoneElement()
```

AST · строки 1327–1329

```
1328 Инициализирует — : FRigBoneElement(nullptr)
1329 Пустое тело функции.
```

<a id="sym-40835"></a>

## FRigBoneElement::FRigBoneElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1330 · function

```
FRigBoneElement::FRigBoneElement(const FRigBoneElement & InOther)
```

AST · строки 1330–1333

```
1332 Записывает в *this значение InOther
```

<a id="sym-40836"></a>

## FRigBoneElement::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1334 · function

```
FRigBoneElement & FRigBoneElement::operator =(const FRigBoneElement & InOther)
```

Границы Ctags · строки 1334–1338

```
1336 Записывает в BoneType значение InOther.BoneType
1337 Возвращает *this
```

<a id="sym-40837"></a>

## FRigBoneElement::~FRigBoneElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1340 · prototype

```
FRigBoneElement::~FRigBoneElement()
```

Явное объявление · строки 1340–1340

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40838"></a>

## FRigBoneElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1342 · prototype

```
UE_API void FRigBoneElement::Save(FArchive & A,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36359)

<a id="sym-40839"></a>

## FRigBoneElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1343 · prototype

```
UE_API void FRigBoneElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36360)

<a id="sym-40840"></a>

## FRigBoneElement::FRigBoneElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1346 · function

```
FRigBoneElement::FRigBoneElement(URigHierarchy * InOwner)
```

AST · строки 1346–1348

```
1347 Инициализирует — : FRigSingleParentElement(InOwner, ERigElementType::Bone)
1348 Пустое тело функции.
```

<a id="sym-40841"></a>

## FRigBoneElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1350 · prototype

```
UE_API void FRigBoneElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36361)

<a id="sym-40842"></a>

## FRigNullElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1362 · prototype

```
FRigNullElement::DECLARE_RIG_ELEMENT_METHODS(FRigNullElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40843"></a>

## FRigNullElement::FRigNullElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1366 · function

```
FRigNullElement::FRigNullElement()
```

AST · строки 1366–1368

```
1367 Инициализирует — : FRigNullElement(nullptr)
1368 Пустое тело функции.
```

<a id="sym-40844"></a>

## FRigNullElement::~FRigNullElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1370 · prototype

```
FRigNullElement::~FRigNullElement()
```

Явное объявление · строки 1370–1370

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40845"></a>

## FRigNullElement::FRigNullElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1373 · function

```
FRigNullElement::FRigNullElement(URigHierarchy * InOwner)
```

AST · строки 1373–1375

```
1374 Инициализирует — : FRigMultiParentElement(InOwner, ERigElementType::Null)
1375 Пустое тело функции.
```

<a id="sym-40846"></a>

## FRigElementKeyWithLabel::FRigElementKeyWithLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1386 · function

```
FRigElementKeyWithLabel::FRigElementKeyWithLabel()
```

AST · строки 1386–1390

```
1387 Инициализирует — : Key() , Label(NAME_None)
1389 Пустое тело функции.
```

<a id="sym-40847"></a>

## FRigElementKeyWithLabel::FRigElementKeyWithLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1392 · function

```
FRigElementKeyWithLabel::FRigElementKeyWithLabel(const FRigElementKey & InKey,const FName & InLabel=NAME_None)
```

AST · строки 1392–1396

```
1393 Инициализирует — : Key(InKey) , Label(InLabel)
1395 Пустое тело функции.
```

<a id="sym-40848"></a>

## FRigElementKeyWithLabel::GetLabel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1404 · function

```
const FName & FRigElementKeyWithLabel::GetLabel() const
```

Границы Ctags · строки 1404–1407

```
1406 Возвращает Label.IsNone() ? Key.Name : Label
```

<a id="sym-40849"></a>

## GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1409 · function

```
uint32 GetTypeHash(const FRigElementKeyWithLabel & InKeyWithLabel)
```

Возвращает результат GetTypeHash с аргументами InKeyWithLabel.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1409–1412

```
1411 Возвращает GetTypeHash(InKeyWithLabel.Key)
```

<a id="sym-40850"></a>

## FRigElementKeyWithLabel::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1414 · function

```
bool FRigElementKeyWithLabel::operator ==(const FRigElementKeyWithLabel & InOther) const
```

AST · строки 1414–1417

```
1416 Возвращает InOther.Key == Key && InOther.Label == Label
```

<a id="sym-40851"></a>

## FRigElementKeyWithLabel::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1419 · function

```
bool FRigElementKeyWithLabel::operator ==(const FRigElementKey & InOther) const
```

Результат определяет оператор == для левого операнда InOther и правого операнда Key.

AST · строки 1419–1422

```
1421 Возвращает InOther == Key
```

<a id="sym-40852"></a>

## operator <<

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1424 · function

```
FArchive & operator <<(FArchive & Ar,FRigElementKeyWithLabel & KeyWithLabel)
```

Границы Ctags · строки 1424–1429

```
1426 Операция — Ar << KeyWithLabel.Key
1427 Операция — Ar << KeyWithLabel.Label
1428 Возвращает Ar
```

<a id="sym-40853"></a>

## FRigControlSettings::FRigControlSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1463 · prototype

```
UE_API FRigControlSettings::FRigControlSettings()
```

[Разбор связанной реализации](symbols-0037.md#sym-36362)

<a id="sym-40854"></a>

## FRigControlSettings::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1465 · prototype

```
UE_API void FRigControlSettings::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36363)

<a id="sym-40855"></a>

## FRigControlSettings::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1466 · prototype

```
UE_API void FRigControlSettings::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36364)

<a id="sym-40856"></a>

## FRigControlSettings::GetRotationOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1580 · function

```
TOptional<EEulerRotationOrder> FRigControlSettings::GetRotationOrder() const
```

AST · строки 1580–1588

```
1582 Объявляет — TOptional<EEulerRotationOrder> RotationOrder;
1583 Если (bUsePreferredRotationOrder)
1585   Записывает в RotationOrder значение PreferredRotationOrder
1587 Возвращает RotationOrder
```

<a id="sym-40857"></a>

## FRigControlSettings::SetRotationOrder

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1593 · function

```
void FRigControlSettings::SetRotationOrder(const TOptional<EEulerRotationOrder> & EulerRotation)
```

AST · строки 1593–1604

```
1595 Если (EulerRotation.IsSet())
1597   Записывает в bUsePreferredRotationOrder значение true
1598   Записывает в PreferredRotationOrder значение EulerRotation.GetValue()
1600 Иначе
1602   Записывает в bUsePreferredRotationOrder значение false
```

<a id="sym-40858"></a>

## FRigControlSettings::ApplyLimits

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1623 · function

```
void FRigControlSettings::ApplyLimits(FRigControlValue & InOutValue) const
```

Передаёт управление InOutValue.ApplyLimits с аргументами LimitEnabled, ControlType, MinimumValue, MaximumValue. Сам вызов записан как отдельная инструкция.

AST · строки 1623–1626

```
1625 Вызывает InOutValue.ApplyLimits(LimitEnabled, ControlType, MinimumValue, MaximumValue)
```

<a id="sym-40859"></a>

## FRigControlSettings::ApplyLimits

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1629 · function

```
void FRigControlSettings::ApplyLimits(FTransform & InOutValue) const
```

AST · строки 1629–1635

```
1631 Объявляет — FRigControlValue Value;
1632 Вызывает Value.SetFromTransform(InOutValue, ControlType, PrimaryAxis)
1633 Вызывает ApplyLimits(Value)
1634 Записывает в InOutValue значение Value.GetAsTransform(ControlType, PrimaryAxis)
```

<a id="sym-40860"></a>

## FRigControlSettings::GetIdentityValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1637 · function

```
FRigControlValue FRigControlSettings::GetIdentityValue() const
```

AST · строки 1637–1642

```
1639 Объявляет — FRigControlValue Value;
1640 Вызывает Value.SetFromTransform(FTransform::Identity, ControlType, PrimaryAxis)
1641 Возвращает Value
```

<a id="sym-40861"></a>

## FRigControlSettings::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1644 · prototype

```
UE_API bool FRigControlSettings::operator ==(const FRigControlSettings & InOther) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36366)

<a id="sym-40862"></a>

## FRigControlSettings::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1646 · function

```
bool FRigControlSettings::operator !=(const FRigControlSettings & InOther) const
```

AST · строки 1646–1649

```
1648 Возвращает !(*this == InOther)
```

<a id="sym-40863"></a>

## FRigControlSettings::SetupLimitArrayForType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1651 · prototype

```
UE_API void FRigControlSettings::SetupLimitArrayForType(bool bLimitTranslation=false,bool bLimitRotation=false,bool bLimitScale=false)
```

[Разбор связанной реализации](symbols-0037.md#sym-36367)

<a id="sym-40864"></a>

## FRigControlSettings::IsAnimatable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1653 · function

```
bool FRigControlSettings::IsAnimatable() const
```

AST · строки 1653–1657

```
1655 Возвращает (AnimationType == ERigControlAnimationType::AnimationControl) || (AnimationType == ERigControlAnimationType::AnimationChannel)
```

<a id="sym-40865"></a>

## FRigControlSettings::ShouldBeGrouped

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1659 · function

```
bool FRigControlSettings::ShouldBeGrouped() const
```

AST · строки 1659–1662

```
1661 Возвращает IsAnimatable() && bGroupWithParentControl
```

<a id="sym-40866"></a>

## FRigControlSettings::SupportsShape

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1664 · function

```
bool FRigControlSettings::SupportsShape() const
```

AST · строки 1664–1668

```
1666 Возвращает (AnimationType != ERigControlAnimationType::AnimationChannel) && (ControlType != ERigControlType::Bool)
```

<a id="sym-40867"></a>

## FRigControlSettings::IsVisible

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1670 · function

```
bool FRigControlSettings::IsVisible() const
```

AST · строки 1670–1673

```
1672 Возвращает SupportsShape() && bShapeVisible
```

<a id="sym-40868"></a>

## FRigControlSettings::SetVisible

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1675 · function

```
bool FRigControlSettings::SetVisible(bool bVisible,bool bForce=false)
```

AST · строки 1675–1697

```
1677 Если (!bForce)
1679   Если (AnimationType == ERigControlAnimationType::ProxyControl)
1681     Если (ShapeVisibility == ERigControlVisibility::BasedOnSelection)
1683       Возвращает false
1688 Если (SupportsShape())
1690   Если (bShapeVisible == bVisible)
1692     Возвращает false
1694   Записывает в bShapeVisible значение bVisible
1696 Возвращает SupportsShape()
```

<a id="sym-40869"></a>

## FRigControlSettings::IsSelectable

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1699 · function

```
bool FRigControlSettings::IsSelectable(bool bRespectVisibility=true) const
```

AST · строки 1699–1704

```
1701 Возвращает (AnimationType == ERigControlAnimationType::AnimationControl || AnimationType == ERigControlAnimationType::ProxyControl) && (IsVisible() || !bRespectVisibility)
```

<a id="sym-40870"></a>

## FRigControlSettings::SetAnimationTypeFromDeprecatedData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1706 · function

```
void FRigControlSettings::SetAnimationTypeFromDeprecatedData(bool bAnimatable,bool bShapeEnabled)
```

AST · строки 1706–1723

```
1708 Если (bAnimatable)
1710   Если (bShapeEnabled && (ControlType != ERigControlType::Bool))
1712     Записывает в AnimationType значение ERigControlAnimationType::AnimationControl
1714   Иначе
1716     Записывает в AnimationType значение ERigControlAnimationType::AnimationChannel
1719 Иначе
1721   Записывает в AnimationType значение ERigControlAnimationType::ProxyControl
```

<a id="sym-40871"></a>

## FRigControlElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1732 · prototype

```
FRigControlElement::DECLARE_RIG_ELEMENT_METHODS(FRigControlElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40872"></a>

## FRigControlElement::GetNumTransforms

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1741 · function

```
int32 FRigControlElement::GetNumTransforms() const
```

AST · строки 1741–1741

```
1741 Возвращает 12
```

<a id="sym-40873"></a>

## FRigControlElement::GetOffsetTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1743 · prototype

```
UE_API const FRigCurrentAndInitialTransform & FRigControlElement::GetOffsetTransform() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36368)

<a id="sym-40874"></a>

## FRigControlElement::GetOffsetTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1744 · prototype

```
UE_API FRigCurrentAndInitialTransform & FRigControlElement::GetOffsetTransform()
```

[Разбор связанной реализации](symbols-0037.md#sym-36369)

<a id="sym-40875"></a>

## FRigControlElement::GetOffsetDirtyState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1745 · prototype

```
UE_API const FRigCurrentAndInitialDirtyState & FRigControlElement::GetOffsetDirtyState() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36370)

<a id="sym-40876"></a>

## FRigControlElement::GetOffsetDirtyState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1746 · prototype

```
UE_API FRigCurrentAndInitialDirtyState & FRigControlElement::GetOffsetDirtyState()
```

[Разбор связанной реализации](symbols-0037.md#sym-36371)

<a id="sym-40877"></a>

## FRigControlElement::GetShapeTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1747 · prototype

```
UE_API const FRigCurrentAndInitialTransform & FRigControlElement::GetShapeTransform() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36372)

<a id="sym-40878"></a>

## FRigControlElement::GetShapeTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1748 · prototype

```
UE_API FRigCurrentAndInitialTransform & FRigControlElement::GetShapeTransform()
```

[Разбор связанной реализации](symbols-0037.md#sym-36373)

<a id="sym-40879"></a>

## FRigControlElement::GetShapeDirtyState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1749 · prototype

```
UE_API const FRigCurrentAndInitialDirtyState & FRigControlElement::GetShapeDirtyState() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36374)

<a id="sym-40880"></a>

## FRigControlElement::GetShapeDirtyState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1750 · prototype

```
UE_API FRigCurrentAndInitialDirtyState & FRigControlElement::GetShapeDirtyState()
```

[Разбор связанной реализации](symbols-0037.md#sym-36375)

<a id="sym-40881"></a>

## FRigControlElement::FRigControlElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1755 · function

```
FRigControlElement::FRigControlElement()
```

AST · строки 1755–1757

```
1756 Инициализирует — : FRigControlElement(nullptr)
1757 Пустое тело функции.
```

<a id="sym-40882"></a>

## FRigControlElement::FRigControlElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1759 · function

```
FRigControlElement::FRigControlElement(const FRigControlElement & InOther)
```

AST · строки 1759–1762

```
1761 Записывает в *this значение InOther
```

<a id="sym-40883"></a>

## FRigControlElement::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1764 · function

```
FRigControlElement & FRigControlElement::operator =(const FRigControlElement & InOther)
```

Границы Ctags · строки 1764–1772

```
1766 Вызывает Super::operator=(InOther)
1767 Записывает в Settings значение InOther.Settings
1768 Записывает в GetOffsetTransform() значение InOther.GetOffsetTransform()
1769 Записывает в GetShapeTransform() значение InOther.GetShapeTransform()
1770 Записывает в PreferredEulerAngles значение InOther.PreferredEulerAngles
1771 Возвращает *this
```

<a id="sym-40884"></a>

## FRigControlElement::~FRigControlElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1774 · prototype

```
FRigControlElement::~FRigControlElement()
```

Явное объявление · строки 1774–1774

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40885"></a>

## FRigControlElement::GetDisplayName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1776 · function

```
const FName & FRigControlElement::GetDisplayName() const
```

Границы Ctags · строки 1776–1783

```
1778 Если (!Settings.DisplayName.IsNone())
1780   Возвращает Settings.DisplayName
1782 Возвращает FRigMultiParentElement::GetDisplayName()
```

<a id="sym-40886"></a>

## FRigControlElement::IsAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1785 · function

```
bool FRigControlElement::IsAnimationChannel() const
```

Результат определяет оператор == для левого операнда Settings.AnimationType и правого операнда ERigControlAnimationType::AnimationChannel.

AST · строки 1785–1785

```
1785 Возвращает Settings.AnimationType == ERigControlAnimationType::AnimationChannel
```

<a id="sym-40887"></a>

## FRigControlElement::CanDriveControls

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1787 · function

```
bool FRigControlElement::CanDriveControls() const
```

AST · строки 1787–1787

```
1787 Возвращает Settings.AnimationType == ERigControlAnimationType::ProxyControl || Settings.AnimationType == ERigControlAnimationType::AnimationControl
```

<a id="sym-40888"></a>

## FRigControlElement::CanTreatAsAdditive

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1789 · function

```
bool FRigControlElement::CanTreatAsAdditive() const
```

AST · строки 1789–1804

```
1791 Если (Settings.ControlType == ERigControlType::Bool)
1793   Возвращает false
1795 Если (Settings.ControlType == ERigControlType::Integer && Settings.ControlEnum != nullptr)
1797   Возвращает false
1799 Если (Settings.AnimationType == ERigControlAnimationType::ProxyControl)
1801   Возвращает false
1803 Возвращает true
```

<a id="sym-40889"></a>

## FRigControlElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1806 · prototype

```
UE_API void FRigControlElement::Save(FArchive & A,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36376)

<a id="sym-40890"></a>

## FRigControlElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1807 · prototype

```
UE_API void FRigControlElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36377)

<a id="sym-40891"></a>

## FRigControlElement::CopyPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1809 · prototype

```
UE_API void FRigControlElement::CopyPose(FRigBaseElement * InOther,bool bCurrent,bool bInitial,bool bWeights)
```

[Разбор связанной реализации](symbols-0037.md#sym-36379)

<a id="sym-40892"></a>

## FRigControlElement::IsElementDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1811 · prototype

```
UE_API bool FRigControlElement::IsElementDirty(ERigTransformType::Type InTransformType) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36380)

<a id="sym-40893"></a>

## FRigControlElement::MarkElementDirty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1812 · prototype

```
UE_API void FRigControlElement::MarkElementDirty(ERigTransformType::Type InTransformType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36381)

<a id="sym-40894"></a>

## FRigControlElement::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1816 · prototype

```
UE_API void FRigControlElement::LinkStorage(const TArrayView<FTransform> & InTransforms,const TArrayView<bool> & InDirtyStates,const TArrayView<float> & InCurves)
```

[Разбор связанной реализации](symbols-0037.md#sym-36382)

<a id="sym-40895"></a>

## FRigControlElement::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1817 · prototype

```
UE_API void FRigControlElement::UnlinkStorage(FRigReusableElementStorage<FTransform> & InTransforms,FRigReusableElementStorage<bool> & InDirtyStates,FRigReusableElementStorage<float> & InCurves)
```

[Разбор связанной реализации](symbols-0037.md#sym-36383)

<a id="sym-40896"></a>

## FRigControlElement::FRigControlElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1820 · function

```
FRigControlElement::FRigControlElement(URigHierarchy * InOwner)
```

AST · строки 1820–1822

```
1821 Инициализирует — : FRigMultiParentElement(InOwner, ERigElementType::Control)
1822 Пустое тело функции.
```

<a id="sym-40897"></a>

## FRigControlElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1824 · prototype

```
UE_API void FRigControlElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36378)

<a id="sym-40898"></a>

## FRigCurveElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1844 · prototype

```
FRigCurveElement::DECLARE_RIG_ELEMENT_METHODS(FRigCurveElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40899"></a>

## FRigCurveElement::FRigCurveElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1848 · function

```
FRigCurveElement::FRigCurveElement()
```

AST · строки 1848–1850

```
1849 Инициализирует — : FRigCurveElement(nullptr)
1850 Пустое тело функции.
```

<a id="sym-40900"></a>

## FRigCurveElement::~FRigCurveElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1852 · prototype

```
FRigCurveElement::~FRigCurveElement()
```

Явное объявление · строки 1852–1852

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40901"></a>

## FRigCurveElement::GetNumCurves

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1854 · function

```
int32 FRigCurveElement::GetNumCurves() const
```

AST · строки 1854–1854

```
1854 Возвращает 1
```

<a id="sym-40902"></a>

## FRigCurveElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1856 · prototype

```
UE_API void FRigCurveElement::Save(FArchive & A,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36384)

<a id="sym-40903"></a>

## FRigCurveElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1857 · prototype

```
UE_API void FRigCurveElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36385)

<a id="sym-40904"></a>

## FRigCurveElement::CopyPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1859 · prototype

```
UE_API void FRigCurveElement::CopyPose(FRigBaseElement * InOther,bool bCurrent,bool bInitial,bool bWeights)
```

[Разбор связанной реализации](symbols-0037.md#sym-36386)

<a id="sym-40905"></a>

## FRigCurveElement::Get

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1861 · prototype

```
UE_API const float & FRigCurveElement::Get() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36387)

<a id="sym-40906"></a>

## FRigCurveElement::Set

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1862 · prototype

```
UE_API void FRigCurveElement::Set(const float & InValue,bool InValueIsSet=true)
```

[Разбор связанной реализации](symbols-0037.md#sym-36388)

<a id="sym-40907"></a>

## FRigCurveElement::IsValueSet

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1864 · function

```
bool FRigCurveElement::IsValueSet() const
```

AST · строки 1864–1864

```
1864 Возвращает bIsValueSet
```

<a id="sym-40908"></a>

## FRigCurveElement::GetStorageIndex

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1866 · function

```
int32 FRigCurveElement::GetStorageIndex() const
```

AST · строки 1866–1869

```
1868 Возвращает StorageIndex
```

<a id="sym-40909"></a>

## FRigCurveElement::LinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1873 · prototype

```
UE_API void FRigCurveElement::LinkStorage(const TArrayView<FTransform> & InTransforms,const TArrayView<bool> & InDirtyStates,const TArrayView<float> & InCurves)
```

[Разбор связанной реализации](symbols-0037.md#sym-36389)

<a id="sym-40910"></a>

## FRigCurveElement::UnlinkStorage

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1874 · prototype

```
UE_API void FRigCurveElement::UnlinkStorage(FRigReusableElementStorage<FTransform> & InTransforms,FRigReusableElementStorage<bool> & InDirtyStates,FRigReusableElementStorage<float> & InCurves)
```

[Разбор связанной реализации](symbols-0037.md#sym-36390)

<a id="sym-40911"></a>

## FRigCurveElement::FRigCurveElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1877 · function

```
FRigCurveElement::FRigCurveElement(URigHierarchy * InOwner)
```

AST · строки 1877–1879

```
1878 Инициализирует — : FRigBaseElement(InOwner, ERigElementType::Curve)
1879 Пустое тело функции.
```

<a id="sym-40912"></a>

## FRigCurveElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1881 · prototype

```
UE_API void FRigCurveElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36391)

<a id="sym-40913"></a>

## FRigReferenceElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1904 · prototype

```
FRigReferenceElement::DECLARE_RIG_ELEMENT_METHODS(FRigReferenceElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40914"></a>

## FRigReferenceElement::FRigReferenceElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1908 · function

```
FRigReferenceElement::FRigReferenceElement()
```

AST · строки 1908–1910

```
1909 Инициализирует — : FRigReferenceElement(nullptr)
1910 Пустое тело функции.
```

<a id="sym-40915"></a>

## FRigReferenceElement::~FRigReferenceElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1912 · prototype

```
FRigReferenceElement::~FRigReferenceElement()
```

Явное объявление · строки 1912–1912

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40916"></a>

## FRigReferenceElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1914 · prototype

```
UE_API void FRigReferenceElement::Save(FArchive & A,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36392)

<a id="sym-40917"></a>

## FRigReferenceElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1915 · prototype

```
UE_API void FRigReferenceElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36393)

<a id="sym-40918"></a>

## FRigReferenceElement::GetReferenceWorldTransform

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1917 · prototype

```
UE_API FTransform FRigReferenceElement::GetReferenceWorldTransform(const FRigVMExecuteContext * InContext,bool bInitial) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36395)

<a id="sym-40919"></a>

## FRigReferenceElement::CopyPose

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1919 · prototype

```
UE_API void FRigReferenceElement::CopyPose(FRigBaseElement * InOther,bool bCurrent,bool bInitial,bool bWeights)
```

[Разбор связанной реализации](symbols-0037.md#sym-36396)

<a id="sym-40920"></a>

## FRigReferenceElement::FRigReferenceElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1922 · function

```
FRigReferenceElement::FRigReferenceElement(URigHierarchy * InOwner)
```

AST · строки 1922–1924

```
1923 Инициализирует — : FRigSingleParentElement(InOwner, ERigElementType::Reference)
1924 Пустое тело функции.
```

<a id="sym-40921"></a>

## FRigReferenceElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1928 · prototype

```
UE_API void FRigReferenceElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36394)

<a id="sym-40922"></a>

## FRigConnectorSettings::FRigConnectorSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1948 · prototype

```
UE_API FRigConnectorSettings::FRigConnectorSettings()
```

[Разбор связанной реализации](symbols-0037.md#sym-36397)

<a id="sym-40923"></a>

## FRigConnectorSettings::DefaultSettings

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1949 · prototype

```
UE_API FRigConnectorSettings FRigConnectorSettings::DefaultSettings()
```

[Разбор связанной реализации](symbols-0037.md#sym-36398)

<a id="sym-40924"></a>

## FRigConnectorSettings::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1951 · prototype

```
UE_API void FRigConnectorSettings::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36399)

<a id="sym-40925"></a>

## FRigConnectorSettings::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1952 · prototype

```
UE_API void FRigConnectorSettings::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36400)

<a id="sym-40926"></a>

## FRigConnectorSettings::operator ==

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1975 · prototype

```
UE_API bool FRigConnectorSettings::operator ==(const FRigConnectorSettings & InOther) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36401)

<a id="sym-40927"></a>

## FRigConnectorSettings::operator !=

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1977 · function

```
bool FRigConnectorSettings::operator !=(const FRigConnectorSettings & InOther) const
```

AST · строки 1977–1980

```
1979 Возвращает !(*this == InOther)
```

<a id="sym-40928"></a>

## FRigConnectorSettings::AddRule

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1983 · function

```
int32 FRigConnectorSettings::AddRule(const T & InRule)
```

Возвращает результат Rules.Emplace с аргументами &InRule. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1983–1986

```
1985 Возвращает Rules.Emplace(&InRule)
```

<a id="sym-40929"></a>

## FRigConnectorSettings::GetRulesHash

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1988 · prototype

```
UE_API uint32 FRigConnectorSettings::GetRulesHash() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36402)

<a id="sym-40930"></a>

## FRigConnectorState::FRigConnectorState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 1996 · function

```
FRigConnectorState::FRigConnectorState()
```

AST · строки 1996–1998

```
1997 Инициализирует — : Name(NAME_None)
1998 Пустое тело функции.
```

<a id="sym-40931"></a>

## FRigConnectorElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2014 · prototype

```
FRigConnectorElement::DECLARE_RIG_ELEMENT_METHODS(FRigConnectorElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40932"></a>

## FRigConnectorElement::FRigConnectorElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2021 · function

```
FRigConnectorElement::FRigConnectorElement()
```

AST · строки 2021–2023

```
2022 Инициализирует — : FRigConnectorElement(nullptr)
2023 Пустое тело функции.
```

<a id="sym-40933"></a>

## FRigConnectorElement::FRigConnectorElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2024 · function

```
FRigConnectorElement::FRigConnectorElement(const FRigConnectorElement & InOther)
```

AST · строки 2024–2027

```
2026 Записывает в *this значение InOther
```

<a id="sym-40934"></a>

## FRigConnectorElement::operator =

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2028 · function

```
FRigConnectorElement & FRigConnectorElement::operator =(const FRigConnectorElement & InOther)
```

Границы Ctags · строки 2028–2033

```
2030 Вызывает Super::operator=(InOther)
2031 Записывает в Settings значение InOther.Settings
2032 Возвращает *this
```

<a id="sym-40935"></a>

## FRigConnectorElement::~FRigConnectorElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2035 · prototype

```
FRigConnectorElement::~FRigConnectorElement()
```

Явное объявление · строки 2035–2035

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40936"></a>

## FRigConnectorElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2037 · prototype

```
UE_API void FRigConnectorElement::Save(FArchive & A,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36404)

<a id="sym-40937"></a>

## FRigConnectorElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2038 · prototype

```
UE_API void FRigConnectorElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36405)

<a id="sym-40938"></a>

## FRigConnectorElement::GetConnectorState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2040 · prototype

```
UE_API FRigConnectorState FRigConnectorElement::GetConnectorState(const URigHierarchy * InHierarchy) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36406)

<a id="sym-40939"></a>

## FRigConnectorElement::IsPrimary

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2042 · function

```
bool FRigConnectorElement::IsPrimary() const
```

Результат определяет оператор == для левого операнда Settings.Type и правого операнда EConnectorType::Primary.

AST · строки 2042–2042

```
2042 Возвращает Settings.Type == EConnectorType::Primary
```

<a id="sym-40940"></a>

## FRigConnectorElement::IsSecondary

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2043 · function

```
bool FRigConnectorElement::IsSecondary() const
```

Результат определяет оператор == для левого операнда Settings.Type и правого операнда EConnectorType::Secondary.

AST · строки 2043–2043

```
2043 Возвращает Settings.Type == EConnectorType::Secondary
```

<a id="sym-40941"></a>

## FRigConnectorElement::IsOptional

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2044 · function

```
bool FRigConnectorElement::IsOptional() const
```

AST · строки 2044–2044

```
2044 Возвращает IsSecondary() && Settings.bOptional
```

<a id="sym-40942"></a>

## FRigConnectorElement::IsArrayConnector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2045 · function

```
bool FRigConnectorElement::IsArrayConnector() const
```

AST · строки 2045–2045

```
2045 Возвращает IsSecondary() && Settings.bIsArray
```

<a id="sym-40943"></a>

## FRigConnectorElement::IsPostConstructionConnector

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2046 · function

```
bool FRigConnectorElement::IsPostConstructionConnector() const
```

AST · строки 2046–2046

```
2046 Возвращает IsSecondary() && Settings.bPostConstruction
```

<a id="sym-40944"></a>

## FRigConnectorElement::FRigConnectorElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2049 · function

```
FRigConnectorElement::FRigConnectorElement(URigHierarchy * InOwner)
```

AST · строки 2049–2051

```
2050 Инициализирует — : FRigBaseElement(InOwner, ERigElementType::Connector)
2051 Пустое тело функции.
```

<a id="sym-40945"></a>

## FRigConnectorElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2053 · prototype

```
UE_API void FRigConnectorElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36407)

<a id="sym-40946"></a>

## FRigSocketState::FRigSocketState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2064 · prototype

```
UE_API FRigSocketState::FRigSocketState()
```

[Разбор связанной реализации](symbols-0037.md#sym-36408)

<a id="sym-40947"></a>

## FRigSocketElement::DECLARE_RIG_ELEMENT_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2086 · prototype

```
FRigSocketElement::DECLARE_RIG_ELEMENT_METHODS(FRigSocketElement)
```

[Одноимённые определения макроса](macros.md#macro-359)

<a id="sym-40948"></a>

## FRigSocketElement::FRigSocketElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2094 · function

```
FRigSocketElement::FRigSocketElement()
```

AST · строки 2094–2096

```
2095 Инициализирует — : FRigSocketElement(nullptr)
2096 Пустое тело функции.
```

<a id="sym-40949"></a>

## FRigSocketElement::~FRigSocketElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2098 · prototype

```
FRigSocketElement::~FRigSocketElement()
```

Явное объявление · строки 2098–2098

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40950"></a>

## FRigSocketElement::Save

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2100 · prototype

```
UE_API void FRigSocketElement::Save(FArchive & A,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36409)

<a id="sym-40951"></a>

## FRigSocketElement::Load

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2101 · prototype

```
UE_API void FRigSocketElement::Load(FArchive & Ar,const FRigHierarchySerializationSettings & InSettings)
```

[Разбор связанной реализации](symbols-0037.md#sym-36410)

<a id="sym-40952"></a>

## FRigSocketElement::GetSocketState

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2103 · prototype

```
UE_API FRigSocketState FRigSocketElement::GetSocketState(const URigHierarchy * InHierarchy) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36411)

<a id="sym-40953"></a>

## FRigSocketElement::GetColor

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2105 · prototype

```
UE_API FLinearColor FRigSocketElement::GetColor(const URigHierarchy * InHierarchy) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36412)

<a id="sym-40954"></a>

## FRigSocketElement::SetColor

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2106 · prototype

```
UE_API void FRigSocketElement::SetColor(const FLinearColor & InColor,URigHierarchy * InHierarchy,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0037.md#sym-36413)

<a id="sym-40955"></a>

## FRigSocketElement::GetDescription

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2108 · prototype

```
UE_API FString FRigSocketElement::GetDescription(const URigHierarchy * InHierarchy) const
```

[Разбор связанной реализации](symbols-0037.md#sym-36414)

<a id="sym-40956"></a>

## FRigSocketElement::SetDescription

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2109 · prototype

```
UE_API void FRigSocketElement::SetDescription(const FString & InDescription,URigHierarchy * InHierarchy,bool bNotify=true)
```

[Разбор связанной реализации](symbols-0037.md#sym-36415)

<a id="sym-40957"></a>

## FRigSocketElement::FRigSocketElement

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2112 · function

```
FRigSocketElement::FRigSocketElement(URigHierarchy * InOwner)
```

AST · строки 2112–2114

```
2113 Инициализирует — : FRigSingleParentElement(InOwner, ERigElementType::Socket)
2114 Пустое тело функции.
```

<a id="sym-40958"></a>

## FRigSocketElement::CopyFrom

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2116 · prototype

```
UE_API void FRigSocketElement::CopyFrom(const FRigBaseElement * InOther)
```

[Разбор связанной реализации](symbols-0037.md#sym-36416)

<a id="sym-40959"></a>

## FRigHierarchyCopyPasteContentPerElement::GENERATED_USTRUCT_BODY

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2126 · prototype

```
FRigHierarchyCopyPasteContentPerElement::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-40960"></a>

## FRigHierarchyCopyPasteContent::GENERATED_USTRUCT_BODY

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyElements.h, строка 2150 · prototype

```
FRigHierarchyCopyPasteContent::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-40961"></a>

## FRigBaseMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 51 · function

```
bool FRigBaseMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–54

```
53 Возвращает true
```

<a id="sym-40962"></a>

## FRigBaseMetadata::~FRigBaseMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 57 · prototype

```
FRigBaseMetadata::~FRigBaseMetadata()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-40963"></a>

## FRigBaseMetadata::GetMetadataStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 59 · prototype

```
UE_API UScriptStruct * FRigBaseMetadata::GetMetadataStruct() const
```

[Разбор связанной реализации](symbols-0037.md#sym-36417)

<a id="sym-40964"></a>

## FRigBaseMetadata::Serialize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 60 · prototype

```
UE_API void FRigBaseMetadata::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0037.md#sym-36421)

<a id="sym-40965"></a>

## FRigBaseMetadata::IsValid

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 62 · function

```
bool FRigBaseMetadata::IsValid() const
```

AST · строки 62–62

```
62 Возвращает GetType() != ERigMetadataType::Invalid
```

<a id="sym-40966"></a>

## FRigBaseMetadata::GetName

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 63 · function

```
const FName & FRigBaseMetadata::GetName() const
```

Границы Ctags · строки 63–63

```
63 Возвращает Name
```

<a id="sym-40967"></a>

## FRigBaseMetadata::GetType

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 64 · function

```
ERigMetadataType FRigBaseMetadata::GetType() const
```

AST · строки 64–64

```
64 Возвращает Type
```

<a id="sym-40968"></a>

## FRigBaseMetadata::IsArray

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 65 · function

```
bool FRigBaseMetadata::IsArray() const
```

AST · строки 65–68

```
67 Возвращает GetValueProperty()->IsA<FArrayProperty>()
```

<a id="sym-40969"></a>

## FRigBaseMetadata::GetValueData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 69 · function

```
const void * FRigBaseMetadata::GetValueData() const
```

AST · строки 69–72

```
71 Возвращает GetValueProperty()->ContainerPtrToValuePtr<void>(this)
```

<a id="sym-40970"></a>

## FRigBaseMetadata::GetValueSize

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 73 · function

```
int32 FRigBaseMetadata::GetValueSize() const
```

AST · строки 73–76

```
75 Возвращает GetValueProperty()->GetElementSize()
```

<a id="sym-40971"></a>

## FRigBaseMetadata::SetValueData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 77 · function

```
bool FRigBaseMetadata::SetValueData(const void * InData,int32 InSize)
```

AST · строки 77–87

```
79 Если (InData)
81   Если (InSize == GetValueSize())
83     Возвращает SetValueDataImpl(InData)
86 Возвращает false
```

<a id="sym-40972"></a>

## FRigBaseMetadata::IsA

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 90 · function

```
bool FRigBaseMetadata::IsA() const
```

Возвращает результат T::IsClassOf с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает T::IsClassOf(this)
```

<a id="sym-40973"></a>

## Cast

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 93 · function

```
const T * Cast(const FRigBaseMetadata * InMetadata)
```

AST · строки 93–103

```
95 Если (InMetadata)
97   Если (InMetadata->IsA<T>())
99     Возвращает static_cast<const T*>(InMetadata)
102 Возвращает nullptr
```

<a id="sym-40974"></a>

## Cast

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 106 · function

```
T * Cast(FRigBaseMetadata * InMetadata)
```

AST · строки 106–116

```
108 Если (InMetadata)
110   Если (InMetadata->IsA<T>())
112     Возвращает static_cast<T*>(InMetadata)
115 Возвращает nullptr
```

<a id="sym-40975"></a>

## CastChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 119 · function

```
const T * CastChecked(const FRigBaseMetadata * InMetadata)
```

AST · строки 119–124

```
121 Объявляет — const T* CastElement = Cast<T>(InMetadata);
122 Вызывает check(CastElement)
123 Возвращает CastElement
```

<a id="sym-40976"></a>

## CastChecked

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 127 · function

```
T * CastChecked(FRigBaseMetadata * InMetadata)
```

AST · строки 127–132

```
129 Объявляет — T* CastElement = Cast<T>(InMetadata);
130 Вызывает check(CastElement)
131 Возвращает CastElement
```

<a id="sym-40977"></a>

## FRigBaseMetadata::GetMetadataStruct

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 136 · prototype

```
UE_API UScriptStruct * FRigBaseMetadata::GetMetadataStruct(const ERigMetadataType & InType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36418)

<a id="sym-40978"></a>

## FRigBaseMetadata::MakeMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 137 · prototype

```
UE_API FRigBaseMetadata * FRigBaseMetadata::MakeMetadata(const FName & InName,ERigMetadataType InType)
```

[Разбор связанной реализации](symbols-0037.md#sym-36419)

<a id="sym-40979"></a>

## FRigBaseMetadata::DestroyMetadata

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 138 · prototype

```
UE_API void FRigBaseMetadata::DestroyMetadata(FRigBaseMetadata ** Metadata)
```

[Разбор связанной реализации](symbols-0037.md#sym-36420)

<a id="sym-40980"></a>

## FRigBaseMetadata::GetValueProperty

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 140 · function

```
const FProperty * FRigBaseMetadata::GetValueProperty() const
```

AST · строки 140–148

```
142 Если (ValueProperty == nullptr)
144   Объявляет — static constexpr TCHAR ValueName[] = TEXT("Value");
145   Записывает в ValueProperty значение GetMetadataStruct()->FindPropertyByName(ValueName)
147 Возвращает ValueProperty
```

<a id="sym-40981"></a>

## FRigBaseMetadata::GetValueData

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 150 · function

```
void * FRigBaseMetadata::GetValueData()
```

AST · строки 150–153

```
152 Возвращает GetValueProperty()->ContainerPtrToValuePtr<void>(this)
```

<a id="sym-40982"></a>

## FRigBaseMetadata::SetValueDataImpl

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 155 · function

```
bool FRigBaseMetadata::SetValueDataImpl(const void * InData)
```

AST · строки 155–164

```
157 Объявляет — const FProperty* Property = GetValueProperty();
158 Если (!Property->Identical(GetValueData(), InData))
160   Вызывает Property->CopyCompleteValue(GetValueData(), InData)
161   Возвращает true
163 Возвращает false
```

<a id="sym-40983"></a>

## FRigBoolMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 179 · function

```
FRigBoolMetadata::DECLARE_RIG_METADATA_METHODS(FRigBoolMetadata)
```

Границы Ctags · строки 179–185

```
183 Вызывает Super::Serialize(Ar)
184 Операция — Ar << Value
```

<a id="sym-40984"></a>

## FRigBoolMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 186 · function

```
const bool & FRigBoolMetadata::GetValue() const
```

Границы Ctags · строки 186–186

```
186 Возвращает Value
```

<a id="sym-40985"></a>

## FRigBoolMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 187 · function

```
bool & FRigBoolMetadata::GetValue()
```

Границы Ctags · строки 187–187

```
187 Возвращает Value
```

<a id="sym-40986"></a>

## FRigBoolMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 188 · function

```
bool FRigBoolMetadata::SetValue(const bool & InValue)
```

AST · строки 188–188

```
188 Возвращает SetValueData(&InValue, sizeof(bool))
```

<a id="sym-40987"></a>

## FRigBoolMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 190 · function

```
bool FRigBoolMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 190–193

```
192 Возвращает InMetadata->GetType() == ERigMetadataType::Bool
```

<a id="sym-40988"></a>

## FRigBoolArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 205 · function

```
FRigBoolArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigBoolArrayMetadata)
```

Границы Ctags · строки 205–211

```
209 Вызывает Super::Serialize(Ar)
210 Операция — Ar << Value
```

<a id="sym-40989"></a>

## FRigBoolArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 212 · function

```
const TArray<bool> & FRigBoolArrayMetadata::GetValue() const
```

Границы Ctags · строки 212–212

```
212 Возвращает Value
```

<a id="sym-40990"></a>

## FRigBoolArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 213 · function

```
TArray<bool> & FRigBoolArrayMetadata::GetValue()
```

Границы Ctags · строки 213–213

```
213 Возвращает Value
```

<a id="sym-40991"></a>

## FRigBoolArrayMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 214 · function

```
bool FRigBoolArrayMetadata::SetValue(const TArray<bool> & InValue)
```

AST · строки 214–214

```
214 Возвращает SetValueData(&InValue, sizeof(TArray<bool>))
```

<a id="sym-40992"></a>

## FRigBoolArrayMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 216 · function

```
bool FRigBoolArrayMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 216–219

```
218 Возвращает InMetadata->GetType() == ERigMetadataType::BoolArray
```

<a id="sym-40993"></a>

## FRigFloatMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 233 · function

```
FRigFloatMetadata::DECLARE_RIG_METADATA_METHODS(FRigFloatMetadata)
```

Границы Ctags · строки 233–239

```
237 Вызывает Super::Serialize(Ar)
238 Операция — Ar << Value
```

<a id="sym-40994"></a>

## FRigFloatMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 240 · function

```
const float & FRigFloatMetadata::GetValue() const
```

Границы Ctags · строки 240–240

```
240 Возвращает Value
```

<a id="sym-40995"></a>

## FRigFloatMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 241 · function

```
float & FRigFloatMetadata::GetValue()
```

Границы Ctags · строки 241–241

```
241 Возвращает Value
```

<a id="sym-40996"></a>

## FRigFloatMetadata::SetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 242 · function

```
bool FRigFloatMetadata::SetValue(const float & InValue)
```

AST · строки 242–242

```
242 Возвращает SetValueData(&InValue, sizeof(float))
```

<a id="sym-40997"></a>

## FRigFloatMetadata::IsClassOf

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 244 · function

```
bool FRigFloatMetadata::IsClassOf(const FRigBaseMetadata * InMetadata)
```

AST · строки 244–247

```
246 Возвращает InMetadata->GetType() == ERigMetadataType::Float
```

<a id="sym-40998"></a>

## FRigFloatArrayMetadata::DECLARE_RIG_METADATA_METHODS

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 261 · function

```
FRigFloatArrayMetadata::DECLARE_RIG_METADATA_METHODS(FRigFloatArrayMetadata)
```

Границы Ctags · строки 261–267

```
265 Вызывает Super::Serialize(Ar)
266 Операция — Ar << Value
```

<a id="sym-40999"></a>

## FRigFloatArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 268 · function

```
const TArray<float> & FRigFloatArrayMetadata::GetValue() const
```

Границы Ctags · строки 268–268

```
268 Возвращает Value
```

<a id="sym-41000"></a>

## FRigFloatArrayMetadata::GetValue

Plugins/Animation/ControlRig/Source/ControlRig/Public/Rigs/RigHierarchyMetadata.h, строка 269 · function

```
TArray<float> & FRigFloatArrayMetadata::GetValue()
```

Границы Ctags · строки 269–269

```
269 Возвращает Value
```

