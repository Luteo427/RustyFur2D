# Записи 1174001–1175000

[По модулям](README.md) · [Предыдущий том](symbols-1174.md) · [Следующий том](symbols-1176.md)

<a id="sym-1174001"></a>

## UE::VersePathRegistry::FVersePathRegistry::OnRegistryUpdated

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 176 · prototype

```
FOnVersePathRegistryUpdated & UE::VersePathRegistry::FVersePathRegistry::OnRegistryUpdated()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174065)

Комментарий исходника

```
Broadcasts the changes to the registry after each call to FVersePathRegistry::Append().
Listeners can safely read from the registry during a broadcast, but write operations will deadlock.
```

<a id="sym-1174002"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanConstruct

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 182 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::CanConstruct(const FStringView ContextVersePath,const FStringView TargetVersePath) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176875)

Комментарий исходника

```
Determines if the type at the target path is constructable from within the context path.
If either the context or target are not registered, false is returned.
```

<a id="sym-1174003"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanConstruct

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 188 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::CanConstruct(const FPathHandle ContextHandle,const FPathHandle TargetHandle) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176876)

Комментарий исходника

```
Determines if the type at the target path is constructable from within the context path.
If either the context or target handles are invalid, false is returned.
```

<a id="sym-1174004"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanRead

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 194 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::CanRead(const FStringView ContextVersePath,const FStringView TargetVersePath) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176879)

Комментарий исходника

```
Determines if the target path is readable from the context path.
If either the context or target are not registered, false is returned.
```

<a id="sym-1174005"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanRead

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 200 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::CanRead(const FPathHandle ContextHandle,const FPathHandle TargetHandle) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176880)

Комментарий исходника

```
Determines if the target path is readable from the context path.
If either the context or target handles are invalid, false is returned.
```

<a id="sym-1174006"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanWrite

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 206 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::CanWrite(const FStringView ContextVersePath,const FStringView TargetVersePath) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176877)

Комментарий исходника

```
Determines if the target path is writable from the context path. 
If either the context or target are not registered, false is returned.
```

<a id="sym-1174007"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanWrite

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 212 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::CanWrite(const FPathHandle ContextHandle,const FPathHandle TargetHandle) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176878)

Комментарий исходника

```
Determines if the target path is writable from the context path.
If either the context or target handles are invalid, false is returned.
```

<a id="sym-1174008"></a>

## UE::VersePathRegistry::FVersePathRegistry::TryGetPathData

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 215 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::TryGetPathData(const FStringView VersePath,FPathData & OutPathData) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176894)

Комментарий исходника

```
Returns a copy of the registered FPathData for the provided path. If the path is not registered, false is returned.
```

<a id="sym-1174009"></a>

## UE::VersePathRegistry::FVersePathRegistry::TryGetPathData

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 218 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::TryGetPathData(const FPathHandle Handle,FPathData & OutPathData) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176895)

Комментарий исходника

```
Returns a copy of the registered FPathData for the provided handle. If the handle is not valid, false is returned.
```

<a id="sym-1174010"></a>

## UE::VersePathRegistry::FVersePathRegistry::FindPath

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 221 · prototype

```
FPathHandle UE::VersePathRegistry::FVersePathRegistry::FindPath(const FStringView VersePath) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176896)

Комментарий исходника

```
Returns handle for the provided verse path. Otherwise FPathHandle::Null is returned.
```

<a id="sym-1174011"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsValidHandle

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 224 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::IsValidHandle(FPathHandle Handle) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174072)

Комментарий исходника

```
Returns whether the provided handle is valid for use in the registry.
```

<a id="sym-1174012"></a>

## UE::VersePathRegistry::FVersePathRegistry::Num

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 227 · prototype

```
int32 UE::VersePathRegistry::FVersePathRegistry::Num() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174066)

Комментарий исходника

```
Returns the number of paths registered with the registry.
```

<a id="sym-1174013"></a>

## UE::VersePathRegistry::FVersePathRegistry::Dump

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 234 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::Dump(const FStringView DumpPath={},bool bPrintChildren=true,TUniquePtr<FArchive> Ar=nullptr) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176905)

Комментарий исходника

```
Logs the string representation of the provided path in the registry. If no path is provided,
all paths are dumped. Provided paths can optionally specify if child paths should also be dumped (default, true).
An archive can be provided to write the results to the archive rather than to the console.
```

<a id="sym-1174014"></a>

## UE::VersePathRegistry::FVersePathRegistry::Empty

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 237 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::Empty()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176912)

Комментарий исходника

```
Removes all registered paths
```

<a id="sym-1174015"></a>

## UE::VersePathRegistry::FVersePathRegistry::ForEachPath

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 243 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::ForEachPath(TFunctionRef<void (FPathHandle,const FPathData &)> Visitor) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176904)

Комментарий исходника

```
Invokes Visitor(FPathHandle, const FPathData&) for every path currently registered in the registry.
The visitor is called under a read lock, so it must not perform any write operations on the registry.
```

<a id="sym-1174016"></a>

## UE::VersePathRegistry::FVersePathRegistry::Append

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 260 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::Append(FRegistryBuilder & Builder,FRegistryEvents * OutEvents=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176902)

Комментарий исходника

```
Appends the paths from the provided builder into the registry. Paths in the builder that are in the
registry already are overwritten, causing all paths under the overwritten path to be removed. The builder can
append to existing nodes in the registry by referring to those paths via FPathHandle directly. Overwritten paths are
marked as UpdatedPaths in the FRegistryEvents if provided. Similarly, any removed paths or newly added paths are recorded
in the FRegistryEvents as well.
```

<a id="sym-1174017"></a>

## UE::VersePathRegistry::FVersePathRegistry::FindOrAddPath

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 263 · prototype

```
FPathHandle UE::VersePathRegistry::FVersePathRegistry::FindOrAddPath(const FStringView Path,bool * bAlreadyExisted=nullptr)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176892)

Комментарий исходника

```
Finds or adds a handle for the provided verse path.
```

<a id="sym-1174018"></a>

## UE::VersePathRegistry::FVersePathRegistry::NormalizeVersePath

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 270 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::NormalizeVersePath(TStringBuilderBase<CharType> & Builder,const FStringView VersePath) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176891)

Комментарий исходника

```
Normalizes provided paths to ensure they meet the expectations of the registry's path to path handle mapping.
```

<a id="sym-1174019"></a>

## UE::VersePathRegistry::FVersePathRegistry::TryGetContextAndTargetIndicesNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 276 · prototype

```
const bool UE::VersePathRegistry::FVersePathRegistry::TryGetContextAndTargetIndicesNoLock(const FStringView ContextVersePath,const FStringView TargetVersePath,uint32 & OutContextIndex,uint32 & OutTargetIndex) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176874)

Комментарий исходника

```
Converts verse paths to their FPathHandle index if the paths are valid. If either path is invalid, returns false, otherwise true.
```

<a id="sym-1174020"></a>

## UE::VersePathRegistry::FVersePathRegistry::CanAccessNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 288 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::CanAccessNoLock(const uint32 ContextIndex,const uint32 TargetIndex,EAccessType AccessType) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176881)

<a id="sym-1174021"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsModuleSameOrChildOfNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 291 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::IsModuleSameOrChildOfNoLock(const uint32 ContextIndex,const uint32 TargetIndex) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176890)

Комментарий исходника

```
Is the target module the same or a child of the context module (e.g. is target /A/B/C a child of context /A/B).
```

<a id="sym-1174022"></a>

## UE::VersePathRegistry::FVersePathRegistry::GetModuleNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 294 · prototype

```
uint32 UE::VersePathRegistry::FVersePathRegistry::GetModuleNoLock(const uint32 Index) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176884)

Комментарий исходника

```
Walk up the parent chain looking for the nearest module.
```

<a id="sym-1174023"></a>

## UE::VersePathRegistry::FVersePathRegistry::GetScopeClassOrInterfaceNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 297 · prototype

```
uint32 UE::VersePathRegistry::FVersePathRegistry::GetScopeClassOrInterfaceNoLock(const uint32 Index) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176885)

Комментарий исходника

```
Walk up the parent chain looking for the nearest class or interface
```

<a id="sym-1174024"></a>

## UE::VersePathRegistry::FVersePathRegistry::GetLogicalScopeNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 303 · prototype

```
uint32 UE::VersePathRegistry::FVersePathRegistry::GetLogicalScopeNoLock(const uint32 Index) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176886)

Комментарий исходника

```
Return the index for the path that represents the logical scope for Index.
If Index points to a path that is already a logical scope, Index is returned, otherwise the parent scope is returned.
```

<a id="sym-1174025"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsClassNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 306 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::IsClassNoLock(uint32 ContextIndex,uint32 TargetIndex) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176887)

Комментарий исходника

```
Is Context the same class or a child class of Target.
```

<a id="sym-1174026"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsInterfaceNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 309 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::IsInterfaceNoLock(uint32 ContextIndex,uint32 TargetIndex) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176888)

Комментарий исходника

```
Is Context the same interface or a child interface of Target.
```

<a id="sym-1174027"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsInterfaceImplementorNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 312 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::IsInterfaceImplementorNoLock(uint32 ContextIndex,uint32 TargetIndex) const
```

[Разбор связанной реализации](symbols-1177.md#sym-1176889)

Комментарий исходника

```
Does path at ContextIndex implement the interface at TargetIndex.
```

<a id="sym-1174028"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsValidHandleNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 318 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::IsValidHandleNoLock(FPathHandle Handle) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174071)

Комментарий исходника

```
Returns whether the provided handle is valid for use in the registry.
```

<a id="sym-1174029"></a>

## UE::VersePathRegistry::FVersePathRegistry::ShrinkNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 321 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::ShrinkNoLock()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174068)

Комментарий исходника

```
Shrinks the registry's internal storage to the smallest storage required for the elements being stored.
```

<a id="sym-1174030"></a>

## UE::VersePathRegistry::FVersePathRegistry::AllocateHandleNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 324 · prototype

```
FPathHandle UE::VersePathRegistry::FVersePathRegistry::AllocateHandleNoLock()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174069)

Комментарий исходника

```
Allocates a FPathHandle. Thread-safety must be handled by the caller.
```

<a id="sym-1174031"></a>

## UE::VersePathRegistry::FVersePathRegistry::FreeHandleNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 327 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::FreeHandleNoLock(const uint32 Index)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174070)

Комментарий исходника

```
Frees an allocated FPathHandle for recycling. Thread-safety must be handled by the caller.
```

<a id="sym-1174032"></a>

## UE::VersePathRegistry::FVersePathRegistry::FindPathNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 330 · prototype

```
FPathHandle UE::VersePathRegistry::FVersePathRegistry::FindPathNoLock(const FStringView VersePath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174067)

Комментарий исходника

```
Returns the handle for the provided verse path. Thread-safety must be handled by the caller.
```

<a id="sym-1174033"></a>

## UE::VersePathRegistry::FVersePathRegistry::FixupAddedPathInternalReferencesNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 333 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::FixupAddedPathInternalReferencesNoLock(const FRegistryBuilder & Builder,FPathHandle AddedHandle)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176897)

Комментарий исходника

```
When adding paths from a builder, any internal references via path string are set to the equivalent handle reference from the registry.
```

<a id="sym-1174034"></a>

## UE::VersePathRegistry::FVersePathRegistry::FixupInternalReferencesNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 336 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::FixupInternalReferencesNoLock(const uint32 IndexToFixup,const TMap<FPathHandle,FPathHandle> & UpdatedHandles)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176898)

Комментарий исходника

```
After manipulating the registry, call this method to correct internal FPathHandle references that may have become stale.
```

<a id="sym-1174035"></a>

## UE::VersePathRegistry::FVersePathRegistry::AddSubtreeNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 341 · prototype

```
uint32 UE::VersePathRegistry::FVersePathRegistry::AddSubtreeNoLock(const FRegistryBuilder & Builder,const FSetElementId BuilderParentId,TMap<FString,TPair<FPathHandle,FPathHandle>> & PathToUpdatedHandles,TArray<FPathHandle> & AddedHandles)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176900)

Комментарий исходника

```
Adds the path in the builder at the BuilderRootIndex and all paths in the builder that have a parent chain that leads back to BuilderRootIndex
to the registry. If provided, all new paths are added to the OutEvents.AddedPaths list, and paths that were removed knowing they will later be
added are added as the pair key in the PathToUpdateHandles map. Returns the index of the newly added root of the subtree (which is not necessarily a registry root)
```

<a id="sym-1174036"></a>

## UE::VersePathRegistry::FVersePathRegistry::RemoveSubtreeNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 350 · prototype

```
bool UE::VersePathRegistry::FVersePathRegistry::RemoveSubtreeNoLock(const uint32 Parent,TMap<FString,TPair<FPathHandle,FPathHandle>> & PathToUpdatedHandles,TMap<FPathHandle,FString> & RemovedHandlesToPath)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176899)

Комментарий исходника

```
Removes the path at index Parent and all paths that have a FPathData.Parent chain that leads back to Parent from the registry. 
If provided, removed nodes will be appended to the OutEvents.RemovedPaths list, and the old handle for nodes that 
we know will be removed and later replaced will be added as the pair key in the PathToUpdateHandles map.
Returns true when the Parent was removed.
```

<a id="sym-1174037"></a>

## UE::VersePathRegistry::FVersePathRegistry::CollectPackageRoots

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 355 · prototype

```
void UE::VersePathRegistry::FVersePathRegistry::CollectPackageRoots(const FRegistryBuilder & Builder,TSet<uint32> & OutPackageRoots)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176901)

Комментарий исходника

```
Collects all modules and all roots of non-module sub-trees (e.g. a class but not its data members).
```

<a id="sym-1174038"></a>

## UE::VersePathRegistry::FRegistryBuilder::FRegistryBuilder

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 400 · prototype

```
UE::VersePathRegistry::FRegistryBuilder::FRegistryBuilder()
```

Явное объявление · строки 400–400

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1174039"></a>

## UE::VersePathRegistry::FRegistryBuilder::FRegistryBuilder

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 401 · prototype

```
UE::VersePathRegistry::FRegistryBuilder::FRegistryBuilder(const FStringView InPackageName)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176915)

<a id="sym-1174040"></a>

## UE::VersePathRegistry::FRegistryBuilder::RegisterPath

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 404 · prototype

```
bool UE::VersePathRegistry::FRegistryBuilder::RegisterPath(const FPathDesc & PathDesc)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176919)

Комментарий исходника

```
Registers a path description with the builder. Overwrites any previously registered description with the same path.
```

<a id="sym-1174041"></a>

## UE::VersePathRegistry::FRegistryBuilder::Find

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 407 · prototype

```
bool UE::VersePathRegistry::FRegistryBuilder::Find(const FStringView VersePath,FPathDesc & OutPathDesc) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174073)

Комментарий исходника

```
Returns true and populates OutPathDesc if the provided verse path has been registered.
```

<a id="sym-1174042"></a>

## UE::VersePathRegistry::FRegistryBuilder::FindChecked

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 410 · prototype

```
const FPathDesc & UE::VersePathRegistry::FRegistryBuilder::FindChecked(const FStringView VersePath) const
```

Комментарий исходника

```
Returns the FPathDesc for the provided verse path. The path must exist.
```

<a id="sym-1174043"></a>

## UE::VersePathRegistry::FRegistryBuilder::Contains

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 413 · prototype

```
bool UE::VersePathRegistry::FRegistryBuilder::Contains(const FStringView VersePath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174075)

Комментарий исходника

```
Returns true if the provided verse path has been registered with the builder. Returns false otherwise.
```

<a id="sym-1174044"></a>

## UE::VersePathRegistry::FRegistryBuilder::Reserve

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 415 · prototype

```
void UE::VersePathRegistry::FRegistryBuilder::Reserve(const int32 Num)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174076)

<a id="sym-1174045"></a>

## UE::VersePathRegistry::FRegistryBuilder::Num

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 418 · prototype

```
int32 UE::VersePathRegistry::FRegistryBuilder::Num() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174077)

Комментарий исходника

```
Returns the number of paths registered with the builder.
```

<a id="sym-1174046"></a>

## UE::VersePathRegistry::FRegistryBuilder::Empty

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 421 · prototype

```
void UE::VersePathRegistry::FRegistryBuilder::Empty()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174078)

Комментарий исходника

```
Removes all registered paths from the builder
```

<a id="sym-1174047"></a>

## UE::VersePathRegistry::FRegistryBuilder::GetPackageName

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 424 · prototype

```
const FString & UE::VersePathRegistry::FRegistryBuilder::GetPackageName() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174079)

Комментарий исходника

```
Returns the package name of the registry builder, indicating the source package used to generate the builder paths.
```

<a id="sym-1174048"></a>

## UE::VersePathRegistry::FRegistryBuilder::SetPackageName

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 427 · prototype

```
void UE::VersePathRegistry::FRegistryBuilder::SetPackageName(const FString & InPackageName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174080)

Комментарий исходника

```
Sets the package name of the registry builder, indicating the source package used to generate the builder paths.
```

<a id="sym-1174049"></a>

## UE::VersePathRegistry::FRegistryBuilder::ValidatePath

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 430 · prototype

```
bool UE::VersePathRegistry::FRegistryBuilder::ValidatePath(const FPathDesc & PathDesc)
```

[Разбор связанной реализации](symbols-1177.md#sym-1176916)

<a id="sym-1174050"></a>

## UE::VersePathRegistry::FRegistryBuilder::BuildHierarchy

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 431 · prototype

```
void UE::VersePathRegistry::FRegistryBuilder::BuildHierarchy()
```

[Разбор связанной реализации](symbols-1177.md#sym-1176918)

<a id="sym-1174051"></a>

## UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::GetSetKey

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 440 · function

```
const FString & UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::GetSetKey(const FPathDesc & Element)
```

Границы Ctags · строки 440–443

```
442 Возвращает Element.Path
```

<a id="sym-1174052"></a>

## UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::Matches

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 445 · function

```
bool UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1174053"></a>

## UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::Matches

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 450 · function

```
bool UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::Matches(const FString & A,const FStringView B)
```

Возвращает результат B.Equals с аргументами A, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает B.Equals(A, ESearchCase::CaseSensitive)
```

<a id="sym-1174054"></a>

## UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::GetKeyHash

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 455 · function

```
uint32 UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::GetKeyHash(const FString & Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает GetTypeHash(Key)
```

<a id="sym-1174055"></a>

## UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::GetKeyHash

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 460 · function

```
uint32 UE::VersePathRegistry::FRegistryBuilder::FPathDescKeyFuncs::GetKeyHash(const FStringView Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает GetTypeHash(Key)
```

<a id="sym-1174056"></a>

## UE::VersePathRegistry::FRegistryBuilder::FSetElementIdFuncs::GetSetKey

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 468 · function

```
FSetElementId UE::VersePathRegistry::FRegistryBuilder::FSetElementIdFuncs::GetSetKey(FSetElementId Element)
```

AST · строки 468–471

```
470 Возвращает Element
```

<a id="sym-1174057"></a>

## UE::VersePathRegistry::FRegistryBuilder::FSetElementIdFuncs::Matches

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 473 · function

```
bool UE::VersePathRegistry::FRegistryBuilder::FSetElementIdFuncs::Matches(FSetElementId A,FSetElementId B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 473–476

```
475 Возвращает A == B
```

<a id="sym-1174058"></a>

## UE::VersePathRegistry::FRegistryBuilder::FSetElementIdFuncs::GetKeyHash

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 478 · function

```
uint32 UE::VersePathRegistry::FRegistryBuilder::FSetElementIdFuncs::GetKeyHash(FSetElementId Key)
```

AST · строки 478–481

```
480 Возвращает GetTypeHash(Key.AsInteger())
```

<a id="sym-1174059"></a>

## UE::VersePathRegistry::FRegistryBuilder::FSetElementIdMapFuncs::GetSetKey

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 486 · function

```
FSetElementId UE::VersePathRegistry::FRegistryBuilder::FSetElementIdMapFuncs::GetSetKey(TPair<FSetElementId,TSet<FSetElementId,FSetElementIdFuncs>> Element)
```

AST · строки 486–489

```
488 Возвращает Element.Key
```

<a id="sym-1174060"></a>

## UE::VersePathRegistry::FRegistryBuilder::FSetElementIdMapFuncs::Matches

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 491 · function

```
bool UE::VersePathRegistry::FRegistryBuilder::FSetElementIdMapFuncs::Matches(FSetElementId A,FSetElementId B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 491–494

```
493 Возвращает A == B
```

<a id="sym-1174061"></a>

## UE::VersePathRegistry::FRegistryBuilder::FSetElementIdMapFuncs::GetKeyHash

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 496 · function

```
uint32 UE::VersePathRegistry::FRegistryBuilder::FSetElementIdMapFuncs::GetKeyHash(FSetElementId Key)
```

AST · строки 496–499

```
498 Возвращает GetTypeHash(Key.AsInteger())
```

<a id="sym-1174062"></a>

## UE::VersePathRegistry::FPathHandle::IsNull

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 512 · function

```
bool UE::VersePathRegistry::FPathHandle::IsNull() const
```

AST · строки 512–515

```
514 Возвращает Index == Null.Index && (Generation & GenerationMask) == Null.Generation
```

<a id="sym-1174063"></a>

## UE::VersePathRegistry::FPathData::IsVar

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 517 · function

```
bool UE::VersePathRegistry::FPathData::IsVar() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EFlags::Var. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает EnumHasAnyFlags(Flags, EFlags::Var)
```

<a id="sym-1174064"></a>

## UE::VersePathRegistry::FPathData::IsAbstract

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 522 · function

```
bool UE::VersePathRegistry::FPathData::IsAbstract() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, EFlags::Abstract. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает EnumHasAnyFlags(Flags, EFlags::Abstract)
```

<a id="sym-1174065"></a>

## UE::VersePathRegistry::FVersePathRegistry::OnRegistryUpdated

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 527 · function

```
FOnVersePathRegistryUpdated & UE::VersePathRegistry::FVersePathRegistry::OnRegistryUpdated()
```

Границы Ctags · строки 527–530

```
529 Возвращает OnRegistryUpdatedEvent
```

<a id="sym-1174066"></a>

## UE::VersePathRegistry::FVersePathRegistry::Num

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 532 · function

```
int32 UE::VersePathRegistry::FVersePathRegistry::Num() const
```

AST · строки 532–536

```
534 Объявляет — UE::TReadScopeLock _(Lock);
535 Возвращает PathToPathDataIndex.Num()
```

<a id="sym-1174067"></a>

## UE::VersePathRegistry::FVersePathRegistry::FindPathNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 538 · function

```
FPathHandle UE::VersePathRegistry::FVersePathRegistry::FindPathNoLock(const FStringView VersePath) const
```

AST · строки 538–547

```
540 Объявляет — const uint32 Hash = GetTypeHash(VersePath);
541 Объявляет — const uint32* Index = PathToPathDataIndex.FindByHash(Hash, VersePath);
542 Если (Index)
544   Возвращает { *Index, PathDatas[*Index].Generation}
546 Возвращает FPathHandle::Null
```

<a id="sym-1174068"></a>

## UE::VersePathRegistry::FVersePathRegistry::ShrinkNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 549 · function

```
void UE::VersePathRegistry::FVersePathRegistry::ShrinkNoLock()
```

AST · строки 549–555

```
551 Вызывает PathToPathDataIndex.Shrink()
552 Вызывает PathDatas.Shrink()
553 Вызывает Roots.Shrink()
554 Вызывает FreeList.Shrink()
```

<a id="sym-1174069"></a>

## UE::VersePathRegistry::FVersePathRegistry::AllocateHandleNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 557 · function

```
FPathHandle UE::VersePathRegistry::FVersePathRegistry::AllocateHandleNoLock()
```

AST · строки 557–571

```
559 Объявляет — uint32 Index;
560 Если (!FreeList.IsEmpty())
562   Записывает в Index значение FreeList.Last()
563   Вызывает FreeList.Pop()
565 Иначе
567   Записывает в Index значение PathDatas.Num()
568   Вызывает PathDatas.AddDefaulted()
570 Возвращает { Index, PathDatas[Index].Generation}
```

<a id="sym-1174070"></a>

## UE::VersePathRegistry::FVersePathRegistry::FreeHandleNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 573 · function

```
void UE::VersePathRegistry::FVersePathRegistry::FreeHandleNoLock(const uint32 Index)
```

AST · строки 573–579

```
575 Вызывает check(Index < (uint32)PathDatas.Num())
576 Вызывает check((PathDatas[Index].Generation & FPathHandle::GenerationMask) + 1 < FPathHandle::GenerationMask)
577 Операция — PathDatas[Index].Generation++
578 Вызывает FreeList.Push(Index)
```

<a id="sym-1174071"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsValidHandleNoLock

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 581 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::IsValidHandleNoLock(FPathHandle Handle) const
```

AST · строки 581–596

```
583 Объявляет — const uint32 Index = Handle.Index;
584 Если (Index == FPathHandle::Null.Index || Index >= (uint32)PathDatas.Num())
586   Возвращает false
589 Объявляет — const uint32 Generation = Handle.Generation & FPathHandle::GenerationMask;
590 Объявляет — const uint32 ActualGeneration = PathDatas[Index].Generation;
591 Если (Generation != ActualGeneration)
593   Возвращает false
595 Возвращает true
```

<a id="sym-1174072"></a>

## UE::VersePathRegistry::FVersePathRegistry::IsValidHandle

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 598 · function

```
bool UE::VersePathRegistry::FVersePathRegistry::IsValidHandle(FPathHandle Handle) const
```

AST · строки 598–602

```
600 Объявляет — UE::TReadScopeLock _(Lock);
601 Возвращает IsValidHandleNoLock(Handle)
```

<a id="sym-1174073"></a>

## UE::VersePathRegistry::FRegistryBuilder::Find

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 604 · function

```
bool UE::VersePathRegistry::FRegistryBuilder::Find(const FStringView VersePath,FPathDesc & OutPathDesc) const
```

AST · строки 604–613

```
606 Объявляет — const uint32 Hash = GetTypeHash(VersePath);
607 Если (const FPathDesc* PathDesc = PathDescs.FindByHash(Hash, VersePath))
609   Записывает в OutPathDesc значение *PathDesc
610   Возвращает true
612 Возвращает false
```

<a id="sym-1174074"></a>

## UE::VersePathRegistry::FRegistryBuilder::FindChecked

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 615 · function

```
const FRegistryBuilder::FPathDesc & UE::VersePathRegistry::FRegistryBuilder::FindChecked(const FStringView VersePath) const
```

Границы Ctags · строки 615–620

```
617 Объявляет — const FPathDesc* PathDesc = PathDescs.FindByHash(GetTypeHash(VersePath), VersePath);
618 Вызывает check(PathDesc)
619 Возвращает *PathDesc
```

<a id="sym-1174075"></a>

## UE::VersePathRegistry::FRegistryBuilder::Contains

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 622 · function

```
bool UE::VersePathRegistry::FRegistryBuilder::Contains(const FStringView VersePath) const
```

AST · строки 622–625

```
624 Возвращает PathDescs.ContainsByHash(GetTypeHash(VersePath), VersePath)
```

<a id="sym-1174076"></a>

## UE::VersePathRegistry::FRegistryBuilder::Reserve

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 627 · function

```
void UE::VersePathRegistry::FRegistryBuilder::Reserve(const int32 Num)
```

Передаёт управление PathDescs.Reserve с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 627–630

```
629 Вызывает PathDescs.Reserve(Num)
```

<a id="sym-1174077"></a>

## UE::VersePathRegistry::FRegistryBuilder::Num

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 632 · function

```
int32 UE::VersePathRegistry::FRegistryBuilder::Num() const
```

Возвращает результат PathDescs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает PathDescs.Num()
```

<a id="sym-1174078"></a>

## UE::VersePathRegistry::FRegistryBuilder::Empty

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 637 · function

```
void UE::VersePathRegistry::FRegistryBuilder::Empty()
```

AST · строки 637–643

```
639 Вызывает PathDescs.Empty()
640 Вызывает Roots.Empty()
641 Вызывает ParentToChildren.Empty()
642 Записывает в bRebuildHierarchy значение false
```

<a id="sym-1174079"></a>

## UE::VersePathRegistry::FRegistryBuilder::GetPackageName

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 645 · function

```
const FString & UE::VersePathRegistry::FRegistryBuilder::GetPackageName() const
```

Границы Ctags · строки 645–648

```
647 Возвращает PackageName
```

<a id="sym-1174080"></a>

## UE::VersePathRegistry::FRegistryBuilder::SetPackageName

Source/Runtime/AssetRegistry/Internal/Verse/VersePathRegistry.h, строка 650 · function

```
void UE::VersePathRegistry::FRegistryBuilder::SetPackageName(const FString & InPackageName)
```

Выполняет присваивание PackageName из InPackageName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 650–653

```
652 Записывает в PackageName значение InPackageName
```

<a id="sym-1174081"></a>

## UE::AssetRegistry::Premade::IsEnabled

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 41 · function

```
bool UE::AssetRegistry::Premade::IsEnabled()
```

AST · строки 41–56

```
43 Объявляет — bool PlatformRequiresCookedData = FPlatformProperties::RequiresCookedData() && (IsRunningGame() || IsRunningDedicatedServer());
45 Ветка препроцессора — #if WITH_EDITOR && !ASSETREGISTRY_FORCE_PREMADE_REGISTRY_IN_EDITOR
46   Объявляет — bool bUsePremadeInEditor = false;
47   Если (FCommandLine::IsInitialized())
49     Записывает в bUsePremadeInEditor значение FParse::Param(FCommandLine::Get(), TEXT("EnablePremadeAssetRegistry"))
51   Ветка препроцессора — #else
52     Объявляет — constexpr bool bUsePremadeInEditor = WITH_EDITOR;
55 Возвращает PlatformRequiresCookedData || bUsePremadeInEditor
```

<a id="sym-1174082"></a>

## UE::AssetRegistry::Premade::CanLoadAsync

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 58 · function

```
bool UE::AssetRegistry::Premade::CanLoadAsync()
```

AST · строки 58–62

```
61 Возвращает FPlatformProcess::SupportsMultithreading() && FTaskGraphInterface::IsRunning()
```

<a id="sym-1174083"></a>

## UE::AssetRegistry::Premade::GetLoadOptions

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 64 · function

```
FAssetRegistryLoadOptions UE::AssetRegistry::Premade::GetLoadOptions()
```

AST · строки 64–73

```
66 Объявляет — FAssetRegistryLoadOptions Options;
69 Записывает в Options.bMountPointsRequireSeparateAllocationBlocks значение UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabledByConfig()
72 Возвращает Options
```

<a id="sym-1174084"></a>

## UE::AssetRegistry::Premade::GetPriorityPaths

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 76 · function

```
TArray<FString,TInlineAllocator<2>> UE::AssetRegistry::Premade::GetPriorityPaths()
```

AST · строки 76–84

```
78 Объявляет — TArray<FString, TInlineAllocator<2>> Paths;
79 Ветка препроцессора — #if WITH_EDITOR
80   Вызывает Paths.Add(FPaths::Combine(FPaths::ProjectDir(), TEXT("EditorClientAssetRegistry.bin")))
82 Вызывает Paths.Add(FPaths::Combine(FPaths::ProjectDir(), TEXT("AssetRegistry.bin")))
83 Возвращает Paths
```

<a id="sym-1174085"></a>

## UE::AssetRegistry::Premade::FPreloader::FPreloader

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 86 · function

```
UE::AssetRegistry::Premade::FPreloader::FPreloader()
```

AST с фрагментами · строки 86–115

```
90 Фрагмент с неоднозначным синтаксисом — bool PremadeCanBeEnabled =
91 Ветка препроцессора — #if WITH_EDITOR
92   Операция — true
93   Ветка препроцессора — #else
94     Вызывает UE::AssetRegistry::Premade::IsEnabled()
97 Если (PremadeCanBeEnabled)
100   Ветка препроцессора — #if STATS
101     Объявляет — constexpr EDelayedRegisterRunPhase DelayedInitializeRunPhase = EDelayedRegisterRunPhase::StatSystemReady;
102     Ветка препроцессора — #else
103       Объявляет — constexpr EDelayedRegisterRunPhase DelayedInitializeRunPhase = EDelayedRegisterRunPhase::TaskGraphSystemReady;
105   Вызывает OnTaskGraphReady.Emplace(DelayedInitializeRunPhase, [this]() { if (UE::AssetRegistry::Premade::IsEnabled()) { LoadState = EState::NotFound; DelayedInitialize(); } })
```

<a id="sym-1174086"></a>

## UE::AssetRegistry::Premade::FPreloader::FPreloader::__anonf31417250102

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 107 · function

```
UE::AssetRegistry::Premade::FPreloader::FPreloader::__anonf31417250102()
```

Лямбда AST · строки 107–113

```
106 Захват лямбды — [this]
108 Если (UE::AssetRegistry::Premade::IsEnabled())
110   Записывает в LoadState значение EState::NotFound
111   Вызывает DelayedInitialize()
```

<a id="sym-1174087"></a>

## UE::AssetRegistry::Premade::FPreloader::~FPreloader

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 117 · function

```
UE::AssetRegistry::Premade::FPreloader::~FPreloader()
```

Передаёт управление Shutdown с аргументами true /* bFromGlobalDestructor */. Сам вызов записан как отдельная инструкция.

AST · строки 117–122

```
121 Вызывает Shutdown(true /* bFromGlobalDestructor */)
```

<a id="sym-1174088"></a>

## UE::AssetRegistry::Premade::FPreloader::Consume

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 124 · function

```
bool UE::AssetRegistry::Premade::FPreloader::Consume(FConsumeFunction && ConsumeFunction)
```

AST · строки 124–129

```
126 Объявляет — EConsumeResult Result = ConsumeInternal(MoveTemp(ConsumeFunction), FConsumeFunction());
127 Вызывает check(Result != EConsumeResult::Deferred)
128 Возвращает Result == EConsumeResult::Succeeded
```

<a id="sym-1174089"></a>

## UE::AssetRegistry::Premade::FPreloader::ConsumeOrDefer

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 131 · function

```
FPreloader::EConsumeResult UE::AssetRegistry::Premade::FPreloader::ConsumeOrDefer(FConsumeFunction && ConsumeSynchronous,FConsumeFunction && ConsumeAsynchronous)
```

AST · строки 131–135

```
134 Возвращает ConsumeInternal(MoveTemp(ConsumeSynchronous), MoveTemp(ConsumeAsynchronous))
```

<a id="sym-1174090"></a>

## UE::AssetRegistry::Premade::FPreloader::TrySetPath

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 137 · function

```
bool UE::AssetRegistry::Premade::FPreloader::TrySetPath()
```

AST · строки 137–148

```
139 Перебор — for (FString& LocalPath : GetPriorityPaths())
141   Если (IFileManager::Get().FileExists(*LocalPath))
143     Записывает в ARPath значение MoveTemp(LocalPath)
144     Возвращает true
147 Возвращает false
```

<a id="sym-1174091"></a>

## UE::AssetRegistry::Premade::FPreloader::TrySetPath

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 150 · function

```
bool UE::AssetRegistry::Premade::FPreloader::TrySetPath(const IPakFile & Pak)
```

AST · строки 150–161

```
152 Перебор — for (FString& LocalPath : GetPriorityPaths())
154   Если (Pak.PakContains(LocalPath))
156     Записывает в ARPath значение MoveTemp(LocalPath)
157     Возвращает true
160 Возвращает false
```

<a id="sym-1174092"></a>

## UE::AssetRegistry::Premade::FPreloader::TryLoad

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 163 · function

```
ELoadResult UE::AssetRegistry::Premade::FPreloader::TryLoad()
```

AST · строки 163–194

```
165 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCookedAssetRegistryPreloader::TryLoad)
166 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
167 Вызывает checkf(!ARPath.IsEmpty(), TEXT("TryLoad must not be called until after TrySetPath has succeeded."))
169 Объявляет — FAssetRegistryLoadOptions Options = UE::AssetRegistry::Premade::GetLoadOptions();
170 Объявляет — const int32 ThreadReduction = 2;
171 Объявляет — int32 MaxWorkers = CanLoadAsync() ? FPlatformMisc::NumberOfCoresIncludingHyperthreads() - ThreadReduction : 0;
172 Записывает в Options.ParallelWorkers значение FMath::Clamp(MaxWorkers, 0, 16)
174 Объявляет — TUniquePtr<FArchive> FileArchive = UE::AssetRegistry::Impl::OpenReadStateFileArchive(ARPath);
175 Если (!FileArchive)
177   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Premade AssetRegistry path %ls existed but was unreadable.", *ARPath)
178   Записывает в LoadResult значение ELoadResult::FailedToLoad
179   Возвращает LoadResult
181 Объявляет — FAssetRegistryLoadResults LoadResults;
182 Если (!Payload.ARState.Load(*FileArchive, Options, LoadResults))
184   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Premade AssetRegistry path %ls existed but failed to load.", *ARPath)
185   Записывает в LoadResult значение ELoadResult::FailedToLoad
186   Возвращает LoadResult
188 Записывает в Payload.StateFilePath значение ARPath
189 Записывает в Payload.StoreUsedByState значение MoveTemp(LoadResults.Store)
191 Вызывает UE_LOGF(LogAssetRegistry, Log, "Premade AssetRegistry loaded from '%ls'.", *ARPath)
192 Записывает в LoadResult значение ELoadResult::Succeeded
193 Возвращает LoadResult
```

<a id="sym-1174093"></a>

## UE::AssetRegistry::Premade::FPreloader::DelayedInitialize

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 196 · function

```
void UE::AssetRegistry::Premade::FPreloader::DelayedInitialize()
```

AST · строки 196–237

```
198 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCookedAssetRegistryPreloader::DelayedInitialize)
201 Если (!CanLoadAsync())
203   Записывает в LoadState значение EState::LoadSynchronous
204   Завершает вызов без значения
208 Записывает в PreloadReady значение FPlatformProcess::GetSynchEventFromPool(true /* bIsManualReset */)
209 Вызывает PreloadReady->Trigger()
211 Если (TrySetPath())
213   Объявляет — FScopeLock Lock(&StateLock);
214   Вызывает KickPreloadOrDelayIfConfigNotReady()
216 Иначе
219   Записывает в LoadState значение EState::NotFound
222   Записывает в PakMountedDelegate значение FCoreDelegates::GetOnPakFileMounted2().AddLambda([this](const IPakFile& Pak) { FScopeLock Lock(&StateLock); if (LoadState == EState::NotFound && TrySetPath(Pak)) { KickPreloadOrDelayIfConfigNotReady(); // Remove the callback from OnPakFileMounted2 to avoid wasting time in all future PakFile mounts // Do not access any of the lambda captures after the call to Remove, because deallocating the // DelegateHandle also deallocates our lambda captures FDelegateHandle LocalPakMountedDelegate = PakMountedDelegate; PakMountedDelegate.Reset(); FCoreDelegates::GetOnPakFileMounted2().Remove(LocalPakMountedDelegate); } })
```

<a id="sym-1174094"></a>

## UE::AssetRegistry::Premade::FPreloader::DelayedInitialize::__anonf31417250202

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 223 · function

```
UE::AssetRegistry::Premade::FPreloader::DelayedInitialize::__anonf31417250202(const IPakFile& Pak)
```

Лямбда AST · строки 223–235

```
222 Захват лямбды — [this]
224 Объявляет — FScopeLock Lock(&StateLock);
225 Если (LoadState == EState::NotFound && TrySetPath(Pak))
227   Вызывает KickPreloadOrDelayIfConfigNotReady()
231   Объявляет — FDelegateHandle LocalPakMountedDelegate = PakMountedDelegate;
232   Вызывает PakMountedDelegate.Reset()
233   Вызывает FCoreDelegates::GetOnPakFileMounted2().Remove(LocalPakMountedDelegate)
```

<a id="sym-1174095"></a>

## UE::AssetRegistry::Premade::FPreloader::KickPreloadOrDelayIfConfigNotReady

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 239 · function

```
void UE::AssetRegistry::Premade::FPreloader::KickPreloadOrDelayIfConfigNotReady()
```

AST · строки 239–261

```
244 Вызывает check(!ARPath.IsEmpty())
245 Если (GConfig)
247   Вызывает KickPreload()
249 Иначе
251   Записывает в LoadState значение EState::ConfigNotReady
252   Вызывает FCoreDelegates::TSConfigReadyForUse().AddLambda([this]() { FScopeLock Lock(&StateLock); if (LoadState == EState::ConfigNotReady) { KickPreload(); } })
```

<a id="sym-1174096"></a>

## UE::AssetRegistry::Premade::FPreloader::KickPreloadOrDelayIfConfigNotReady::__anonf31417250302

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 253 · function

```
UE::AssetRegistry::Premade::FPreloader::KickPreloadOrDelayIfConfigNotReady::__anonf31417250302()
```

Лямбда AST · строки 253–259

```
252 Захват лямбды — [this]
254 Объявляет — FScopeLock Lock(&StateLock);
255 Если (LoadState == EState::ConfigNotReady)
257   Вызывает KickPreload()
```

<a id="sym-1174097"></a>

## UE::AssetRegistry::Premade::FPreloader::KickPreload

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 263 · function

```
void UE::AssetRegistry::Premade::FPreloader::KickPreload()
```

AST с фрагментами · строки 263–272

```
265 Вызывает CSV_TRACE_REGION_BEGIN(TEXT("Preload"), TEXT("AssetRegistry"))
266 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCookedAssetRegistryPreloader::KickPreload)
268 Вызывает check((LoadState == EState::NotFound || LoadState == EState::ConfigNotReady) && !ARPath.IsEmpty())
269 Записывает в LoadState значение EState::Loading
270 Вызывает PreloadReady->Reset()
271 Вызывает Async(EAsyncExecution::TaskGraph, [this]() { TryLoadAsync(); })
```

<a id="sym-1174098"></a>

## UE::AssetRegistry::Premade::FPreloader::KickPreload::__anonf31417250402

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 271 · function

```
UE::AssetRegistry::Premade::FPreloader::KickPreload::__anonf31417250402()
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [this]
271 Вызывает TryLoadAsync()
```

<a id="sym-1174099"></a>

## UE::AssetRegistry::Premade::FPreloader::TryLoadAsync

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 274 · function

```
void UE::AssetRegistry::Premade::FPreloader::TryLoadAsync()
```

AST · строки 274–306

```
279 Объявляет — ELoadResult LocalResult = TryLoad();
281 Вызывает PreloadReady->Trigger()
283 Объявляет — FConsumeFunction LocalConsumeCallback;
285 Объявляет — FScopeLock Lock(&StateLock);
287 Если (LoadState == EState::Loading)
289   Записывает в LoadState значение EState::Loaded
290   Если (ConsumeCallback)
292     Записывает в LocalConsumeCallback значение MoveTemp(ConsumeCallback)
293     Вызывает ConsumeCallback.Reset()
294     Записывает в LoadState значение EState::Consumed
299 Если (LocalConsumeCallback)
303   Вызывает LocalConsumeCallback(LocalResult, MoveTemp(Payload))
304   Вызывает Shutdown()
```

<a id="sym-1174100"></a>

## UE::AssetRegistry::Premade::FPreloader::ConsumeInternal

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 308 · function

```
FPreloader::EConsumeResult UE::AssetRegistry::Premade::FPreloader::ConsumeInternal(FConsumeFunction && ConsumeSynchronous,FConsumeFunction && ConsumeAsynchronous)
```

AST · строки 308–360

```
311 Вызывает SCOPED_BOOT_TIMING("FCookedAssetRegistryPreloader::Consume")
313 Объявляет — FScopeLock Lock(&StateLock);
315 Если (LoadState == EState::WillNeverPreload || LoadState == EState::Consumed || ConsumeCallback)
317   Вызывает Lock.Unlock()
318   Объявляет — ELoadResult LocalResult = (LoadState == EState::Consumed || ConsumeCallback) ? ELoadResult::AlreadyConsumed : ELoadResult::Inactive;
319   Вызывает ConsumeSynchronous(LocalResult, UE::AssetRegistry::Impl::FAssetProviderInitData())
320   Возвращает EConsumeResult::Failed
323 Если (LoadState == EState::LoadSynchronous)
325   Объявляет — ELoadResult LocalResult = TrySetPath() ? TryLoad() : ELoadResult::NotFound;
326   Записывает в LoadState значение EState::Consumed
327   Вызывает Lock.Unlock()
328   Вызывает ConsumeSynchronous(LocalResult, MoveTemp(Payload))
329   Вызывает Shutdown()
330   Возвращает LocalResult == ELoadResult::Succeeded ? EConsumeResult::Succeeded : EConsumeResult::Failed
334 Вызывает FCoreDelegates::GetOnPakFileMounted2().Remove(PakMountedDelegate)
335 Вызывает PakMountedDelegate.Reset()
337 Если (ConsumeAsynchronous && LoadState == EState::Loading)
340   Записывает в ConsumeCallback значение MoveTemp(ConsumeAsynchronous)
341   Возвращает EConsumeResult::Deferred
345 Вызывает SCOPED_BOOT_TIMING("BlockingConsume")
347 Вызывает PreloadReady->Wait()
351 Вызывает check(LoadState == EState::Loaded || LoadState == EState::Loading || LoadState == EState::NotFound || LoadState == EState::ConfigNotReady)
352 Объявляет — ELoadResult LocalResult = (LoadState == EState::NotFound || LoadState == EState::ConfigNotReady) ? ELoadResult::NotFound : LoadResult;
353 Записывает в LoadState значение EState::Consumed
356 Вызывает Lock.Unlock()
357 Вызывает ConsumeSynchronous(LocalResult, MoveTemp(Payload))
358 Вызывает Shutdown()
359 Возвращает LocalResult == ELoadResult::Succeeded ? EConsumeResult::Succeeded : EConsumeResult::Failed
```

<a id="sym-1174101"></a>

## UE::AssetRegistry::Premade::FPreloader::Shutdown

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 362 · function

```
void UE::AssetRegistry::Premade::FPreloader::Shutdown(bool bFromGlobalDestructor)
```

AST с фрагментами · строки 362–378

```
364 Вызывает OnTaskGraphReady.Reset()
365 Если (PreloadReady)
369   Если (!bFromGlobalDestructor)
371     Вызывает FPlatformProcess::ReturnSynchEventToPool(PreloadReady)
373   Записывает в PreloadReady значение nullptr
375 Вызывает ARPath.Reset()
376 Вызывает Payload.Reset()
377 Вызывает CSV_TRACE_REGION_END(TEXT("Preload"), TEXT("AssetRegistry"))
```

<a id="sym-1174102"></a>

## UE::AssetRegistry::Premade::FAsyncConsumer::~FAsyncConsumer

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 380 · function

```
UE::AssetRegistry::Premade::FAsyncConsumer::~FAsyncConsumer()
```

AST · строки 380–387

```
382 Если (Consumed)
384   Вызывает FPlatformProcess::ReturnSynchEventToPool(Consumed)
385   Записывает в Consumed значение nullptr
```

<a id="sym-1174103"></a>

## UE::AssetRegistry::Premade::FAsyncConsumer::PrepareForConsume

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 389 · function

```
void UE::AssetRegistry::Premade::FAsyncConsumer::PrepareForConsume()
```

AST · строки 389–395

```
392 Вызывает check(!Consumed)
393 Записывает в Consumed значение FPlatformProcess::GetSynchEventFromPool(true /* bIsManualReset */)
394 Операция — ++ReferenceCount
```

<a id="sym-1174104"></a>

## UE::AssetRegistry::Premade::FAsyncConsumer::Wait

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 397 · function

```
void UE::AssetRegistry::Premade::FAsyncConsumer::Wait(UE::AssetRegistry::FInterfaceWriteScopeLock & ScopeLock)
```

AST с фрагментами · строки 397–422

```
400 Если (ReferenceCount == 0)
402   Завершает вызов без значения
404 Операция — ++ReferenceCount
408 Вызывает ScopeLock.Lock.WriteUnlock()
409 Операция — ON_SCOPE_EXIT{ ScopeLock.Lock.WriteLock(); }
410 Вызывает check(Consumed != nullptr)
411 Вызывает Consumed->Wait()
414 Операция — --ReferenceCount
415 Если (ReferenceCount == 0)
418   Вызывает check(Consumed != nullptr)
419   Вызывает FPlatformProcess::ReturnSynchEventToPool(Consumed)
420   Записывает в Consumed значение nullptr
```

<a id="sym-1174105"></a>

## UE::AssetRegistry::Premade::FAsyncConsumer::Consume

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 424 · function

```
void UE::AssetRegistry::Premade::FAsyncConsumer::Consume(UAssetRegistryImpl & UARI,UE::AssetRegistry::Impl::FEventContext & EventContext,UE::AssetRegistry::Impl::FActiveMountEvents & ActiveMountEvents,UE::AssetRegistry::FInterfaceWriteScopeLock & ProofOfWriteLock,ELoadResult LoadResult,UE::AssetRegistry::Impl::FAssetProviderInitData && StateInitData)
```

AST · строки 424–442

```
430 Вызывает UARI.GuardedData.LoadPremadeAssetRegistry(UARI, EventContext, ActiveMountEvents, ProofOfWriteLock, LoadResult, MoveTemp(StateInitData))
432 Вызывает check(ReferenceCount >= 1)
433 Вызывает check(Consumed != nullptr)
434 Вызывает Consumed->Trigger()
435 Операция — --ReferenceCount
436 Если (ReferenceCount == 0)
439   Вызывает FPlatformProcess::ReturnSynchEventToPool(Consumed)
440   Записывает в Consumed значение nullptr
```

<a id="sym-1174106"></a>

## UE::AssetRegistry::Impl::OpenReadStateFileArchive

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 449 · function

```
TUniquePtr<FArchive> UE::AssetRegistry::Impl::OpenReadStateFileArchive(FStringView FilePath,uint32 BufferSize)
```

AST с фрагментами · строки 449–489

```
451 Объявляет — TStringBuilder<512> FilePathSZ(InPlace, FilePath);
452 Объявляет — TUniquePtr<IFileHandle> FileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenRead(*FilePathSZ));
453 Если (!FileHandle)
455   Возвращает TUniquePtr<FArchive>()
457 Объявляет — int64 FileSize = FileHandle->Size();
458 Если (FileSize <= 0)
460   Возвращает TUniquePtr<FArchive>()
462 Если (BufferSize == 0 || FileSize <= static_cast<int64>(BufferSize))
469   Объявляет — uint8* Data = static_cast<uint8*>(FMemory::Malloc(FileSize));
470   Операция — ON_SCOPE_EXIT { if (Data) { FMemory::Free(Data); } }
477   Если (!FileHandle->Read(Data, FileSize))
479     Возвращает TUniquePtr<FArchive>()
481   Объявляет — TUniquePtr<FArchive> Result(new FLargeMemoryReader(Data, FileSize, ELargeMemoryReaderFlags::TakeOwnership));
482   Записывает в Data значение nullptr
483   Возвращает Result
485 Иначе
487   Возвращает MakeUnique<FArchiveFileReaderGeneric>(FileHandle.Release(), *FilePathSZ, FileSize, BufferSize)
```

<a id="sym-1174107"></a>

## UE::AssetRegistry::Impl::FAssetProviderInitData::FAssetProviderInitData

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 491 · function

```
UE::AssetRegistry::Impl::FAssetProviderInitData::FAssetProviderInitData(FAssetProviderInitData && Other)
```

AST · строки 491–494

```
493 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1174108"></a>

## UE::AssetRegistry::Impl::FAssetProviderInitData::operator =

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 496 · function

```
FAssetProviderInitData & UE::AssetRegistry::Impl::FAssetProviderInitData::operator =(FAssetProviderInitData && Other)
```

Границы Ctags · строки 496–503

```
498 Записывает в ARState значение MoveTemp(Other.ARState)
499 Записывает в StateFilePath значение MoveTemp(Other.StateFilePath)
500 Записывает в StoreUsedByState значение MoveTemp(Other.StoreUsedByState)
501 Вызывает Other.Reset()
502 Возвращает *this
```

<a id="sym-1174109"></a>

## UE::AssetRegistry::Impl::FAssetProviderInitData::Reset

Source/Runtime/AssetRegistry/Private/ARLoader.cpp, строка 505 · function

```
void UE::AssetRegistry::Impl::FAssetProviderInitData::Reset()
```

AST · строки 505–510

```
507 Вызывает ARState.Reset()
508 Вызывает StateFilePath.Empty()
509 Записывает в StoreUsedByState значение FixedTagPrivate::FWeakStorePtr()
```

<a id="sym-1174110"></a>

## UE::AssetRegistry::Impl::FAssetProviderInitData::FAssetProviderInitData

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 49 · prototype

```
UE::AssetRegistry::Impl::FAssetProviderInitData::FAssetProviderInitData()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1174111"></a>

## UE::AssetRegistry::Impl::FAssetProviderInitData::FAssetProviderInitData

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 50 · prototype

```
UE::AssetRegistry::Impl::FAssetProviderInitData::FAssetProviderInitData(const FAssetProviderInitData & Other)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1174112"></a>

## UE::AssetRegistry::Impl::FAssetProviderInitData::FAssetProviderInitData

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 51 · prototype

```
UE::AssetRegistry::Impl::FAssetProviderInitData::FAssetProviderInitData(FAssetProviderInitData && Other)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174107)

<a id="sym-1174113"></a>

## UE::AssetRegistry::Impl::FAssetProviderInitData::operator =

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 52 · prototype

```
FAssetProviderInitData & UE::AssetRegistry::Impl::FAssetProviderInitData::operator =(const FAssetProviderInitData & Other)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1174114"></a>

## UE::AssetRegistry::Impl::FAssetProviderInitData::operator =

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 53 · prototype

```
FAssetProviderInitData & UE::AssetRegistry::Impl::FAssetProviderInitData::operator =(FAssetProviderInitData && Other)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174108)

<a id="sym-1174115"></a>

## UE::AssetRegistry::Impl::FAssetProviderInitData::Reset

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 54 · prototype

```
void UE::AssetRegistry::Impl::FAssetProviderInitData::Reset()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174109)

<a id="sym-1174116"></a>

## UE::AssetRegistry::Premade::FPreloader::FPreloader

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 89 · prototype

```
UE::AssetRegistry::Premade::FPreloader::FPreloader()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174085)

<a id="sym-1174117"></a>

## UE::AssetRegistry::Premade::FPreloader::~FPreloader

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 90 · prototype

```
UE::AssetRegistry::Premade::FPreloader::~FPreloader()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174087)

<a id="sym-1174118"></a>

## UE::AssetRegistry::Premade::FPreloader::Consume

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 98 · prototype

```
bool UE::AssetRegistry::Premade::FPreloader::Consume(FConsumeFunction && ConsumeFunction)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174088)

Комментарий исходника

```
Block on any pending async load, load if synchronous, and call ConsumeFunction with the results before returning.
If Consume has been called previously, the current ConsumeFunction is ignored and this call returns false.

@return Whether the load succeeded (this information is also passed to the ConsumeFunction).
```

<a id="sym-1174119"></a>

## UE::AssetRegistry::Premade::FPreloader::ConsumeOrDefer

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 109 · prototype

```
EConsumeResult UE::AssetRegistry::Premade::FPreloader::ConsumeOrDefer(FConsumeFunction && ConsumeSynchronous,FConsumeFunction && ConsumeAsynchronous)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174089)

Комментарий исходника

```
If a load is pending, store ConsumeAsynchronous for later calling and return EConsumeResult::Deferred.
If load is complete, or failed, or needs to run synchronously, load if necessary and call ConsumeSynchronous with results before returning.
Note if this function returns EConsumeResult::Deferred, the ConsumeAsynchronous will be called from another thread,
possibly before this call returns.
If Consume has been called previously, this call is ignored and returns EConsumeResult::Failed.

@return Whether the load succeeded (this information is also passed to the ConsumeFunction).
```

<a id="sym-1174120"></a>

## UE::AssetRegistry::Premade::FPreloader::TrySetPath

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 124 · prototype

```
bool UE::AssetRegistry::Premade::FPreloader::TrySetPath()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174090)

<a id="sym-1174121"></a>

## UE::AssetRegistry::Premade::FPreloader::TrySetPath

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 125 · prototype

```
bool UE::AssetRegistry::Premade::FPreloader::TrySetPath(const IPakFile & Pak)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174091)

<a id="sym-1174122"></a>

## UE::AssetRegistry::Premade::FPreloader::TryLoad

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 126 · prototype

```
ELoadResult UE::AssetRegistry::Premade::FPreloader::TryLoad()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174092)

<a id="sym-1174123"></a>

## UE::AssetRegistry::Premade::FPreloader::DelayedInitialize

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 127 · prototype

```
void UE::AssetRegistry::Premade::FPreloader::DelayedInitialize()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174093)

<a id="sym-1174124"></a>

## UE::AssetRegistry::Premade::FPreloader::KickPreloadOrDelayIfConfigNotReady

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 128 · prototype

```
void UE::AssetRegistry::Premade::FPreloader::KickPreloadOrDelayIfConfigNotReady()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174095)

<a id="sym-1174125"></a>

## UE::AssetRegistry::Premade::FPreloader::KickPreload

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 129 · prototype

```
void UE::AssetRegistry::Premade::FPreloader::KickPreload()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174097)

<a id="sym-1174126"></a>

## UE::AssetRegistry::Premade::FPreloader::TryLoadAsync

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 130 · prototype

```
void UE::AssetRegistry::Premade::FPreloader::TryLoadAsync()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174099)

<a id="sym-1174127"></a>

## UE::AssetRegistry::Premade::FPreloader::ConsumeInternal

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 131 · prototype

```
EConsumeResult UE::AssetRegistry::Premade::FPreloader::ConsumeInternal(FConsumeFunction && ConsumeSynchronous,FConsumeFunction && ConsumeAsynchronous)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174100)

<a id="sym-1174128"></a>

## UE::AssetRegistry::Premade::FPreloader::Shutdown

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 133 · prototype

```
void UE::AssetRegistry::Premade::FPreloader::Shutdown(bool bFromGlobalDestructor=false)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174101)

Комментарий исходника

```
Called when the Preloader has no further work to do, to free resources early since destruction occurs at end of process.
```

<a id="sym-1174129"></a>

## UE::AssetRegistry::Premade::IsEnabled

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 168 · prototype

```
bool UE::AssetRegistry::Premade::IsEnabled()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174081)

Комментарий исходника

```
Returns whether the given executable configuration supports AssetRegistry Preloading. Called before Main.
```

<a id="sym-1174130"></a>

## UE::AssetRegistry::Premade::CanLoadAsync

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 169 · prototype

```
bool UE::AssetRegistry::Premade::CanLoadAsync()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174082)

<a id="sym-1174131"></a>

## UE::AssetRegistry::Premade::GetLoadOptions

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 171 · prototype

```
FAssetRegistryLoadOptions UE::AssetRegistry::Premade::GetLoadOptions()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174083)

Комментарий исходника

```
Returns the LoadOptions used to load the premade AssetRegistry.bin.
```

<a id="sym-1174132"></a>

## UE::AssetRegistry::Premade::FAsyncConsumer::~FAsyncConsumer

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 181 · prototype

```
UE::AssetRegistry::Premade::FAsyncConsumer::~FAsyncConsumer()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174102)

<a id="sym-1174133"></a>

## UE::AssetRegistry::Premade::FAsyncConsumer::PrepareForConsume

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 183 · prototype

```
void UE::AssetRegistry::Premade::FAsyncConsumer::PrepareForConsume()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174103)

Комментарий исходника

```
Sets the Consumer into need-to-wait mode; Wait will block until Consume is called.
```

<a id="sym-1174134"></a>

## UE::AssetRegistry::Premade::FAsyncConsumer::Wait

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 189 · prototype

```
void UE::AssetRegistry::Premade::FAsyncConsumer::Wait(FInterfaceWriteScopeLock & ScopeLock)
```

Комментарий исходника

```
Does not return until after the Premade AssetRegistryState has been added into the target AssetRegistry, or it has
been decided not to be used. For performance reasons, this must be called within the WriteScopeLock, and the caller
must handle the possibility that it leaves and reenters the lock.
```

<a id="sym-1174135"></a>

## UE::AssetRegistry::Premade::FAsyncConsumer::Consume

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 191 · prototype

```
void UE::AssetRegistry::Premade::FAsyncConsumer::Consume(UAssetRegistryImpl & UARI,UE::AssetRegistry::Impl::FEventContext & EventContext,UE::AssetRegistry::Impl::FActiveMountEvents & ActiveMountEventContext,UE::AssetRegistry::FInterfaceWriteScopeLock & ProofOfWriteLock,ELoadResult LoadResult,UE::AssetRegistry::Impl::FAssetProviderInitData && StateInitData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174105)

Комментарий исходника

```
Callback from the async thread to consume the Premade ARState
```

<a id="sym-1174136"></a>

## UE::AssetRegistry::Impl::OpenReadStateFileArchive

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 214 · prototype

```
TUniquePtr<FArchive> UE::AssetRegistry::Impl::OpenReadStateFileArchive(FStringView FilePath,uint32 BufferSize=0)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174106)

Комментарий исходника

```
Open the given AssetRegistry.bin file using the performant archive we use for loading it.
If BufferSize == 0 or is greater than filesize, reads the entire file into an in-memory archive.
```

<a id="sym-1174137"></a>

## UE::AssetRegistry::Impl::FActiveMountEvents::AddCompletion

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 238 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountEvents::AddCompletion(TFunction<void (bool bCanceled)> InOnComplete,bool bInCanceled)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174186)

Комментарий исходника

```
Add a completion callback from ActiveMountsLoadAsync or ActiveMountsUnloadAsync, and the value of its
bCanceled parameter.
```

<a id="sym-1174138"></a>

## UE::AssetRegistry::Impl::FActiveMountEvents::AddIdle

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 240 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountEvents::AddIdle(TFunction<void ()> InOnIdle)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174187)

Комментарий исходника

```
Add an OnIdle callback from ActiveMountsReportWhenIdle.
```

<a id="sym-1174139"></a>

## UE::AssetRegistry::Impl::FActiveMountEvents::Broadcast

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 242 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountEvents::Broadcast()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174188)

Комментарий исходника

```
Send all of the added events. Must be called outside of the AssetRegistry's locks.
```

<a id="sym-1174140"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitializeConfig

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 276 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitializeConfig()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174192)

Комментарий исходника

```
Called during AssetRegistry initialization. Reads configuration settings such as enable flags and creates the
full FActiveMountsLoader if enabled.
```

<a id="sym-1174141"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Shutdown

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 281 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Shutdown(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174193)

Комментарий исходника

```
Called during AssetRegistry shutdown. Signals any active ActiveMountsLoader threads to terminate, waits for
them, and shuts down the ActiveMountsLoader.
```

<a id="sym-1174142"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabled

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 283 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabled()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174189)

Комментарий исходника

```
Report whether the full ActiveMountsLoader is currently enabled.
```

<a id="sym-1174143"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::LoadAsync

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 286 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::LoadAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints,TFunction<void (bool bCanceled)> && OnComplete)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174198)

Комментарий исходника

```
@see IAssetRegistry::ActiveMountsLoadAsync. Calls OnComplete(bCanceled=true) immediately if disabled.
```

<a id="sym-1174144"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::ReloadAllAsync

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 290 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::ReloadAllAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void (bool bCanceled)> && OnComplete)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174199)

Комментарий исходника

```
@see IAssetRegistry::ActiveMountsReloadAllAsync. Calls OnComplete(bCanceled=true) immediately if disabled.
```

<a id="sym-1174145"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnloadAsync

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 293 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnloadAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints,TFunction<void (bool bCanceled)> && OnComplete)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174200)

Комментарий исходника

```
@see IAssetRegistry::ActiveMountsUnloadAsync. Calls OnComplete(bCanceled=true) immediately if disabled.
```

<a id="sym-1174146"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnloadAllUnmountedAsync

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 297 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnloadAllUnmountedAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void (bool bCanceled)> && OnComplete)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174201)

Комментарий исходника

```
@see IAssetRegistry::ActiveMountsUnloadAllUnmountedAsync. Calls OnComplete(bCanceled=true) immediately if disabled.
```

<a id="sym-1174147"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsLoaded

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 300 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsLoaded(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174202)

Комментарий исходника

```
@see IAssetRegistry::ActiveMountsIsLoaded.
```

<a id="sym-1174148"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsInProgress

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 303 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsInProgress(UAssetRegistryImpl & UARI)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174203)

Комментарий исходника

```
@see IAssetRegistry::ActiveMountsIsInProgress.
```

<a id="sym-1174149"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::ReportWhenIdle

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 305 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::ReportWhenIdle(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void ()> OnIdle)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174204)

Комментарий исходника

```
@see IAssetRegistry::ActiveMountsReportWhenIdle.
```

<a id="sym-1174150"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnActiveMountsInitialize

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 308 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnActiveMountsInitialize(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174205)

Комментарий исходника

```
@see IAssetRegistry::ActiveMountsInitialize.
```

<a id="sym-1174151"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::TryRegisterAssetProviderAndAppendStateOutsideARLock

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 311 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::TryRegisterAssetProviderAndAppendStateOutsideARLock(UAssetRegistryImpl & UARI,FEventContext & AREventContext,FActiveMountEvents & EventContext,FStringView InStateFilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174206)

Комментарий исходника

```
@see IAssetRegistry::ActiveMountsRegisterAndLoadFilePathSynchronous.
```

<a id="sym-1174152"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::TryLoadStateAndRegisterAssetProvider

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 318 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::TryLoadStateAndRegisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock,FPakPlatformFile * PakPlatformFile,FStringView InStateFilePath,FAssetRegistryState & OutLoadedState)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174207)

Комментарий исходника

```
Called by internal AssetRegistry code to load and register the AssetRegistry files for built-in plugins, called
immediately after the initial premade AssetRegistry is loaded. If successful, this function also triggers
the immediate registration of the premade AssetRegistry.
```

<a id="sym-1174153"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnregisterAssetProvider

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 326 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnregisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FStringView InStateFilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174208)

Комментарий исходника

```
Deactivate a file as an AssetProvider, clearing the data about it from memory. AssetDatas in MountPoints
provided by the AssetProvider can no longer be unloaded or reloaded (until the AssetProvider is registered
again). Invalid to call on the premade initial provider.
```

<a id="sym-1174154"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderReport

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 334 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderReport(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FAssetProviderInitData & StateInitData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174209)

Комментарий исходника

```
Called when the premade AssetRegistryState has finished loading and is added to the AssetRegistry. We do not
yet try to identify the MountPoints used by the AssetDatas within the AssetRegistryState, because identifying
them might rely on the registration of MountPoints with FPackageName and some projects might not be immediately
ready for that. This function just stores the filename and marks that the AssetProvider exists.
```

<a id="sym-1174155"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderOnReadyForRegister

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 340 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderOnReadyForRegister(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,EInitialProviderRegisterReason Reason)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174210)

Комментарий исходника

```
Called when ActiveMountsInitialize or some other event signals that we are ready to identify MountPoints within
the initial provider. Just sets a flag, takes no other action.
```

<a id="sym-1174156"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderConditionalRegister

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 346 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderConditionalRegister(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FAssetRegistryState & InitialProviderState)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174211)

Комментарий исходника

```
Checks whether InitialProviderReport and InitialProviderOnReadyForRegister have both been called and if so
parses the initial provider's AssetRegistry state to identify its MountPoints.
```

<a id="sym-1174157"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnMountPointsMounted

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 353 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnMountPointsMounted(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174212)

Комментарий исходника

```
Called when FPackageName reports one or more OnMountPointMounted; triggers the automatic async batched reloading
of AssetDatas for the MountPoint, if autounload is enabled.
```

<a id="sym-1174158"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnMountPointsDismounted

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 359 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnMountPointsDismounted(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174213)

Комментарий исходника

```
Called when FPackageName reports one or more OnMountPointDismounted; triggers the automatic async batched
unloading of AssetDatas for the MountPoint, if autounload is enabled.
```

<a id="sym-1174159"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabledByConfig

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 368 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabledByConfig()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174190)

Комментарий исходника

```
Report whether the configuration settings specify that the full ActiveMountsLoader should be enabled. Should only
be used during InitializeConfig or by functions that need to execute before it, such as
UE::AssetRegistry::Premade::FPreloader.
```

<a id="sym-1174160"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::LockIfEnabled

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 375 · prototype

```
FActiveMountsLoader * UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::LockIfEnabled()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174194)

Комментарий исходника

```
Called by all public functions, even when the full ActiveMountsLoader is enabled. When disabled, operates as
cheaply as possible, does not lock, and returns nullptr. When enabled, locks and returns a pointer to
this->Inner.
```

<a id="sym-1174161"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Lock

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 377 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Lock()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174195)

Комментарий исходника

```
Lock ActiveMountsLock, the lock that must be entered around any full ActiveMountsLoader functions.
```

<a id="sym-1174162"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Unlock

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 379 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Unlock()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174196)

Комментарий исходника

```
Unlock ActiveMountsLock.
```

<a id="sym-1174163"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::GetRegistrationLock

Source/Runtime/AssetRegistry/Private/ARLoader.h, строка 384 · prototype

```
TSharedPtr<UE::FRecursiveMutex> UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::GetRegistrationLock()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174197)

Комментарий исходника

```
Return the lock that must be entered around AssetDataProvider register/deregister functions. Returns
nullptr if full ActiveMountsLoader is not enabled.
```

<a id="sym-1174164"></a>

## UE::AssetRegistry::Private::FRWLockWithPriority::WriteLock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 34 · function

```
void UE::AssetRegistry::Private::FRWLockWithPriority::WriteLock()
```

Передаёт управление Mutex.WriteLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Mutex.WriteLock()
```

<a id="sym-1174165"></a>

## UE::AssetRegistry::Private::FRWLockWithPriority::TryWriteLock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 39 · function

```
bool UE::AssetRegistry::Private::FRWLockWithPriority::TryWriteLock()
```

Возвращает результат Mutex.TryWriteLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Mutex.TryWriteLock()
```

<a id="sym-1174166"></a>

## UE::AssetRegistry::Private::FRWLockWithPriority::WriteUnlock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 44 · function

```
void UE::AssetRegistry::Private::FRWLockWithPriority::WriteUnlock()
```

Передаёт управление Mutex.WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Mutex.WriteUnlock()
```

<a id="sym-1174167"></a>

## UE::AssetRegistry::Private::FRWLockWithPriority::ReadLock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 49 · function

```
void UE::AssetRegistry::Private::FRWLockWithPriority::ReadLock()
```

Передаёт управление Mutex.ReadLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Mutex.ReadLock()
```

<a id="sym-1174168"></a>

## UE::AssetRegistry::Private::FRWLockWithPriority::TryReadLock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 54 · function

```
bool UE::AssetRegistry::Private::FRWLockWithPriority::TryReadLock()
```

Возвращает результат Mutex.TryReadLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Mutex.TryReadLock()
```

<a id="sym-1174169"></a>

## UE::AssetRegistry::Private::FRWLockWithPriority::ReadUnlock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 59 · function

```
void UE::AssetRegistry::Private::FRWLockWithPriority::ReadUnlock()
```

Передаёт управление Mutex.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Mutex.ReadUnlock()
```

<a id="sym-1174170"></a>

## UE::AssetRegistry::Private::FRWLockWithPriority::HasWaiters

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 64 · function

```
bool UE::AssetRegistry::Private::FRWLockWithPriority::HasWaiters() const
```

AST с фрагментами · строки 64–72

```
66 Объявляет — bool Result;
67 Операция — UE_AUTORTFM_OPEN { Result = HighPriorityWaitersCount.load(std::memory_order_relaxed) > 0; }
71 Возвращает Result
```

<a id="sym-1174171"></a>

## UE::AssetRegistry::Private::TTracingReadScopeLock::UE_NONCOPYABLE

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 87 · prototype

```
UE::AssetRegistry::Private::TTracingReadScopeLock::UE_NONCOPYABLE(TTracingReadScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1174172"></a>

## UE::AssetRegistry::Private::TTracingReadScopeLock::TTracingReadScopeLock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 89 · function

```
UE_NODISCARD_CTOR UE::AssetRegistry::Private::TTracingReadScopeLock::TTracingReadScopeLock(MutexType & InMutex)
```

Границы Ctags · строки 89–98

```
92 Вызывает check(Mutex)
93 Если (!Mutex->TryReadLock())
95   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InterfaceReadLockContention)
96   Вызывает Mutex->ReadLock()
```

<a id="sym-1174173"></a>

## UE::AssetRegistry::Private::TTracingReadScopeLock::~TTracingReadScopeLock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 100 · function

```
UE::AssetRegistry::Private::TTracingReadScopeLock::~TTracingReadScopeLock()
```

Передаёт управление ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает ReadUnlock()
```

<a id="sym-1174174"></a>

## UE::AssetRegistry::Private::TTracingReadScopeLock::ReadUnlock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 105 · function

```
void UE::AssetRegistry::Private::TTracingReadScopeLock::ReadUnlock()
```

AST · строки 105–112

```
107 Если (Mutex)
109   Вызывает Mutex->ReadUnlock()
110   Записывает в Mutex значение nullptr
```

<a id="sym-1174175"></a>

## UE::AssetRegistry::Private::TTracingWriteScopeLock::UE_NONCOPYABLE

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 122 · prototype

```
UE::AssetRegistry::Private::TTracingWriteScopeLock::UE_NONCOPYABLE(TTracingWriteScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1174176"></a>

## UE::AssetRegistry::Private::TTracingWriteScopeLock::TTracingWriteScopeLock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 124 · function

```
UE_NODISCARD_CTOR UE::AssetRegistry::Private::TTracingWriteScopeLock::TTracingWriteScopeLock(MutexType & InMutex)
```

Границы Ctags · строки 124–133

```
127 Вызывает check(Mutex)
128 Если (!Mutex->TryWriteLock())
130   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InterfaceWriteLockContention)
131   Вызывает Mutex->WriteLock()
```

<a id="sym-1174177"></a>

## UE::AssetRegistry::Private::TTracingWriteScopeLock::~TTracingWriteScopeLock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 135 · function

```
UE::AssetRegistry::Private::TTracingWriteScopeLock::~TTracingWriteScopeLock()
```

Передаёт управление WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает WriteUnlock()
```

<a id="sym-1174178"></a>

## UE::AssetRegistry::Private::TTracingWriteScopeLock::WriteUnlock

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 140 · function

```
void UE::AssetRegistry::Private::TTracingWriteScopeLock::WriteUnlock()
```

AST · строки 140–147

```
142 Если (Mutex)
144   Вызывает Mutex->WriteUnlock()
145   Записывает в Mutex значение nullptr
```

<a id="sym-1174179"></a>

## UE::AssetRegistry::FScopedHighPriorityWaitTracker::FScopedHighPriorityWaitTracker

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 168 · function

```
UE::AssetRegistry::FScopedHighPriorityWaitTracker::FScopedHighPriorityWaitTracker(std::atomic<int32> * InCounter,Private::ELockPriority InPriority)
```

AST с фрагментами · строки 168–182

```
169 Инициализирует — : Counter((InPriority == Private::PriorityHigh) ? InCounter : nullptr)
171 Если (Counter)
173   Операция — UE_AUTORTFM_OPEN { Counter->fetch_add(1, std::memory_order_relaxed); }
177   Вызывает AutoRTFM::PushOnAbortHandler(this, [this] { Counter->fetch_sub(1, std::memory_order_relaxed); })
```

<a id="sym-1174180"></a>

## UE::AssetRegistry::FScopedHighPriorityWaitTracker::FScopedHighPriorityWaitTracker::__anon71e411a80102

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 178 · function

```
UE::AssetRegistry::FScopedHighPriorityWaitTracker::FScopedHighPriorityWaitTracker::__anon71e411a80102
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [this]
179 Вызывает Counter->fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1174181"></a>

## UE::AssetRegistry::FScopedHighPriorityWaitTracker::~FScopedHighPriorityWaitTracker

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 184 · function

```
UE::AssetRegistry::FScopedHighPriorityWaitTracker::~FScopedHighPriorityWaitTracker()
```

AST с фрагментами · строки 184–194

```
186 Если (Counter)
188   Операция — UE_AUTORTFM_OPEN { Counter->fetch_sub(1, std::memory_order_relaxed); }
192   Вызывает AutoRTFM::PopOnAbortHandler(this)
```

<a id="sym-1174182"></a>

## UE::AssetRegistry::TRWScopeLockWithPriority::TRWScopeLockWithPriority

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 210 · function

```
UE_NODISCARD_CTOR UE::AssetRegistry::TRWScopeLockWithPriority::TRWScopeLockWithPriority(Private::FRWLockWithPriority & InLock,Private::ELockPriority InPriority=Private::PriorityHigh)
```

Границы Ctags · строки 210–217

```
215 Объявляет — FScopedHighPriorityWaitTracker Tracker(&Lock.HighPriorityWaitersCount, Priority);
216 Вызывает GuardWrapper.Emplace(Lock)
```

<a id="sym-1174183"></a>

## UE::AssetRegistry::FRWScopeLockWithPriority::FRWScopeLockWithPriority

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 227 · function

```
UE_NODISCARD_CTOR UE::AssetRegistry::FRWScopeLockWithPriority::FRWScopeLockWithPriority(Private::FRWLockWithPriority & InLockObject,FRWScopeLockType InLockType,Private::ELockPriority InPriority=Private::PriorityHigh)
```

Границы Ctags · строки 227–235

```
233 Объявляет — FScopedHighPriorityWaitTracker Tracker(&Lock.HighPriorityWaitersCount, Priority);
234 Вызывает GuardWrapper.Emplace(Lock, LockType)
```

<a id="sym-1174184"></a>

## UE::AssetRegistry::FRWScopeLockWithPriority::ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION

Source/Runtime/AssetRegistry/Private/ARTypes.h, строка 241 · function

```
void UE::AssetRegistry::FRWScopeLockWithPriority::ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
```

AST · строки 241–252

```
243 Если (LockType == SLT_ReadOnly)
245   Вызывает GuardWrapper.Reset()
247   Объявляет — FScopedHighPriorityWaitTracker Tracker(&Lock.HighPriorityWaitersCount, Priority);
248   Вызывает GuardWrapper.Emplace(Lock, SLT_Write)
250   Записывает в LockType значение SLT_Write
```

<a id="sym-1174185"></a>

## UE::AssetRegistry::Impl::ConditionalShrinkUsuallyEmptyContainer

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 32 · function

```
void UE::AssetRegistry::Impl::ConditionalShrinkUsuallyEmptyContainer(ContainerType & Container)
```

AST · строки 32–39

```
34 Если (Container.Num() == 0 || (Container.Max() > 8 && Container.Max() > 2 * Container.Num()))
37   Вызывает Container.Shrink()
```

<a id="sym-1174186"></a>

## UE::AssetRegistry::Impl::FActiveMountEvents::AddCompletion

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 41 · function

```
void UE::AssetRegistry::Impl::FActiveMountEvents::AddCompletion(TFunction<void (bool bCanceled)> InOnComplete,bool bInCanceled)
```

AST · строки 41–48

```
43 Если (!InOnComplete)
45   Завершает вызов без значения
47 Вызывает CompletionEvents.Add(FCompletionData{ MoveTemp(InOnComplete), bInCanceled })
```

<a id="sym-1174187"></a>

## UE::AssetRegistry::Impl::FActiveMountEvents::AddIdle

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 50 · function

```
void UE::AssetRegistry::Impl::FActiveMountEvents::AddIdle(TFunction<void ()> InOnIdle)
```

AST · строки 50–57

```
52 Если (!InOnIdle)
54   Завершает вызов без значения
56 Вызывает IdleCallbacks.Add(MoveTemp(InOnIdle))
```

<a id="sym-1174188"></a>

## UE::AssetRegistry::Impl::FActiveMountEvents::Broadcast

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 59 · function

```
void UE::AssetRegistry::Impl::FActiveMountEvents::Broadcast()
```

AST · строки 59–73

```
61 Перебор — for (FCompletionData& Data : CompletionEvents)
63   Вызывает check(Data.OnComplete)
64   Вызывает Data.OnComplete(Data.bCanceled)
66 Вызывает CompletionEvents.Empty()
67 Перебор — for (TFunction<void()>& OnIdle : IdleCallbacks)
69   Вызывает check(OnIdle)
70   Вызывает OnIdle()
72 Вызывает IdleCallbacks.Empty()
```

<a id="sym-1174189"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabled

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 75 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabled()
```

AST · строки 75–78

```
77 Возвращает Inner.load(std::memory_order_relaxed) != nullptr
```

<a id="sym-1174190"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabledByConfig

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 80 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabledByConfig()
```

AST · строки 80–99

```
82 Объявляет — static bool bEnabled = []() { bool bLocalEnabled = false; if (FPlatformProperties::RequiresCookedData() && IsRunningGame() && !IsRunningDedicatedServer()) { if (!FParse::Bool(FCommandLine::Get(), TEXT("-ActiveMountsLoading="), bLocalEnabled)) { // We need the value from Config to calculate the proper value, so assert that GConfig is // available by the time we first call IsEnabledByConfig. check(GConfig); GConfig->GetBool(TEXT("AssetRegistry"), TEXT("bActiveMountsLoadingEnabled_Client"), bLocalEnabled, GEngineIni); } } return bLocalEnabled; }();
98 Возвращает bEnabled
```

<a id="sym-1174191"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabledByConfig::__anon10ceafb40102

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 83 · function

```
UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsEnabledByConfig::__anon10ceafb40102()
```

Лямбда AST · строки 83–97

```
82 Захват лямбды — []
84 Объявляет — bool bLocalEnabled = false;
85 Если (FPlatformProperties::RequiresCookedData() && IsRunningGame() && !IsRunningDedicatedServer())
87   Если (!FParse::Bool(FCommandLine::Get(), TEXT("-ActiveMountsLoading="), bLocalEnabled))
91     Вызывает check(GConfig)
92     Вызывает GConfig->GetBool(TEXT("AssetRegistry"), TEXT("bActiveMountsLoadingEnabled_Client"), bLocalEnabled, GEngineIni)
96 Возвращает bLocalEnabled
```

<a id="sym-1174192"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitializeConfig

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 101 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitializeConfig()
```

AST с фрагментами · строки 101–131

```
103 Если (!IsEnabledByConfig())
105   Вызывает UE_LOGFMT(LogAssetRegistry, Log, "ActiveMountsLoading is disabled.")
106   Завершает вызов без значения
109 Объявляет — bool bAutoUnload = false;
110 Если (!FParse::Bool(FCommandLine::Get(), TEXT("-ActiveMountsLoadingAuto="), bAutoUnload))
112   Вызывает check(GConfig)
113   Вызывает GConfig->GetBool(TEXT("AssetRegistry"), TEXT("bActiveMountsLoadingAuto_Client"), bAutoUnload, GEngineIni)
117 Вызывает Lock()
118 Операция — ON_SCOPE_EXIT { Unlock(); }
123 Если (!Inner.load(std::memory_order_relaxed))
125   Вызывает UE_LOGFMT(LogAssetRegistry, Log, "ActiveMountsLoading is enabled.")
126   Объявляет — FActiveMountsLoader* LocalInner = new FActiveMountsLoader();
127   Записывает в LocalInner->RegistrationLock значение MakeShared<UE::FRecursiveMutex>()
128   Записывает в LocalInner->bAutoUnload значение bAutoUnload
129   Вызывает Inner.store(LocalInner, std::memory_order_relaxed)
```

<a id="sym-1174193"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Shutdown

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 133 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Shutdown(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext)
```

AST с фрагментами · строки 133–164

```
135 Объявляет — TArray<UE::Tasks::FTask> WaitOnAsync;
136 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
138   Операция — ON_SCOPE_EXIT { Unlock(); }
142   Вызывает LocalInner->StartShutdown(UARI, EventContext, WaitOnAsync)
144 Иначе
146   Завершает вызов без значения
151 Вызывает UE::Tasks::Wait(WaitOnAsync)
153 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
155   Операция — ON_SCOPE_EXIT { Unlock(); }
160   Вызывает LocalInner->FinishShutdown(UARI, EventContext)
161   Операция — delete LocalInner
162   Вызывает Inner.store(nullptr, std::memory_order_relaxed)
```

<a id="sym-1174194"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::LockIfEnabled

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 166 · function

```
FActiveMountsLoader * UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::LockIfEnabled()
```

AST · строки 166–181

```
168 Если (!Inner.load(std::memory_order_relaxed))
170   Возвращает nullptr
172 Вызывает ActiveMountsLock.Lock()
173 Объявляет — FActiveMountsLoader* LocalInner = Inner.load(std::memory_order_relaxed);
174 Если (!LocalInner)
176   Вызывает ActiveMountsLock.Unlock()
177   Возвращает nullptr
180 Возвращает LocalInner
```

<a id="sym-1174195"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Lock

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 183 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Lock()
```

Передаёт управление ActiveMountsLock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает ActiveMountsLock.Lock()
```

<a id="sym-1174196"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Unlock

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 188 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::Unlock()
```

Передаёт управление ActiveMountsLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает ActiveMountsLock.Unlock()
```

<a id="sym-1174197"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::GetRegistrationLock

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 193 · function

```
TSharedPtr<UE::FRecursiveMutex> UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::GetRegistrationLock()
```

AST с фрагментами · строки 193–207

```
195 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
197   Операция — ON_SCOPE_EXIT { Unlock(); }
201   Если (!LocalInner->bShutdown)
203     Возвращает LocalInner->RegistrationLock
206 Возвращает TSharedPtr<UE::FRecursiveMutex>()
```

<a id="sym-1174198"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::LoadAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 209 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::LoadAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints,TFunction<void (bool bCanceled)> && OnComplete)
```

AST с фрагментами · строки 209–226

```
213 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
215   Операция — ON_SCOPE_EXIT { Unlock(); }
219   Если (!LocalInner->bShutdown)
221     Вызывает LocalInner->LoadAsync(UARI, EventContext, InMountPoints, MoveTemp(OnComplete))
222     Завершает вызов без значения
225 Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), true /* bCanceled */)
```

<a id="sym-1174199"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::ReloadAllAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 228 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::ReloadAllAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void (bool bCanceled)> && OnComplete)
```

AST с фрагментами · строки 228–244

```
231 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
233   Операция — ON_SCOPE_EXIT { Unlock(); }
237   Если (!LocalInner->bShutdown)
239     Вызывает LocalInner->ReloadAllAsync(UARI, EventContext, MoveTemp(OnComplete))
240     Завершает вызов без значения
243 Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), true /* bCanceled */)
```

<a id="sym-1174200"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnloadAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 246 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnloadAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints,TFunction<void (bool bCanceled)> && OnComplete)
```

AST с фрагментами · строки 246–263

```
250 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
252   Операция — ON_SCOPE_EXIT { Unlock(); }
256   Если (!LocalInner->bShutdown)
258     Вызывает LocalInner->UnloadAsync(UARI, EventContext, InMountPoints, MoveTemp(OnComplete))
259     Завершает вызов без значения
262 Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), true /* bCanceled */)
```

<a id="sym-1174201"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnloadAllUnmountedAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 265 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnloadAllUnmountedAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void (bool bCanceled)> && OnComplete)
```

AST с фрагментами · строки 265–281

```
268 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
270   Операция — ON_SCOPE_EXIT { Unlock(); }
274   Если (!LocalInner->bShutdown)
276     Вызывает LocalInner->UnloadAllUnmountedAsync(UARI, EventContext, MoveTemp(OnComplete))
277     Завершает вызов без значения
280 Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), true /* bCanceled */)
```

<a id="sym-1174202"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsLoaded

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 283 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsLoaded(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

AST с фрагментами · строки 283–298

```
286 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
288   Операция — ON_SCOPE_EXIT { Unlock(); }
292   Если (!LocalInner->bShutdown)
294     Возвращает LocalInner->IsLoaded(UARI, EventContext, MountPoint)
297 Возвращает false
```

<a id="sym-1174203"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsInProgress

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 300 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::IsInProgress(UAssetRegistryImpl & UARI)
```

AST с фрагментами · строки 300–314

```
302 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
304   Операция — ON_SCOPE_EXIT { Unlock(); }
308   Если (!LocalInner->bShutdown)
310     Возвращает LocalInner->IsInProgress(UARI)
313 Возвращает false
```

<a id="sym-1174204"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::ReportWhenIdle

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 316 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::ReportWhenIdle(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void ()> OnIdle)
```

AST с фрагментами · строки 316–335

```
319 Если (!OnIdle)
321   Завершает вызов без значения
323 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
325   Операция — ON_SCOPE_EXIT { Unlock(); }
329   Если (!LocalInner->bShutdown)
331     Возвращает LocalInner->ReportWhenIdle(UARI, EventContext, MoveTemp(OnIdle))
334 Вызывает EventContext.AddIdle(MoveTemp(OnIdle))
```

<a id="sym-1174205"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnActiveMountsInitialize

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 337 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnActiveMountsInitialize(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock)
```

AST с фрагментами · строки 337–351

```
340 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
342   Операция — ON_SCOPE_EXIT { Unlock(); }
346   Если (!LocalInner->bShutdown)
348     Вызывает LocalInner->OnActiveMountsInitialize(UARI, EventContext, ProofOfWriteLock)
```

<a id="sym-1174206"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::TryRegisterAssetProviderAndAppendStateOutsideARLock

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 353 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::TryRegisterAssetProviderAndAppendStateOutsideARLock(UAssetRegistryImpl & UARI,FEventContext & AREventContext,FActiveMountEvents & EventContext,FStringView InStateFilePath)
```

AST с фрагментами · строки 353–387

```
356 Объявляет — FString StateFilePath = UE::AssetRegistry::CreateStandardFilename(InStateFilePath);
357 Объявляет — TSharedPtr<UE::FRecursiveMutex> RegistrationLock = GetRegistrationLock();
358 Если (RegistrationLock)
360   Объявляет — UE::TUniqueLock RegistrationScopeLock(*RegistrationLock);
361   Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
363     Операция — ON_SCOPE_EXIT { Unlock(); }
367     Если (!LocalInner->bShutdown)
369       Возвращает LocalInner->TryRegisterAssetProviderAndAppendStateOutsideARLock(UARI, AREventContext, EventContext, StateFilePath)
375 Объявляет — TUniquePtr<FArchive> FileArchive = OpenReadStateFileArchive(StateFilePath);
376 Если (!FileArchive)
378   Возвращает false
380 Объявляет — FAssetRegistryState StateToAppend;
381 Если (!StateToAppend.Load(*FileArchive, UE::AssetRegistry::Premade::GetLoadOptions()))
383   Возвращает false
385 Вызывает UARI.AppendState(StateToAppend)
386 Возвращает true
```

<a id="sym-1174207"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::TryLoadStateAndRegisterAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 389 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::TryLoadStateAndRegisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock,FPakPlatformFile * PakPlatformFile,FStringView InStateFilePath,FAssetRegistryState & OutLoadedState)
```

AST с фрагментами · строки 389–426

```
393 Объявляет — FString StateFilePath = UE::AssetRegistry::CreateStandardFilename(InStateFilePath);
394 Объявляет — TSharedPtr<UE::FRecursiveMutex> RegistrationLock = GetRegistrationLock();
395 Если (RegistrationLock)
397   Объявляет — UE::TUniqueLock RegistrationScopeLock(*RegistrationLock);
398   Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
400     Операция — ON_SCOPE_EXIT { Unlock(); }
404     Если (!LocalInner->bShutdown)
406       Возвращает LocalInner->TryLoadStateAndRegisterAssetProvider(UARI, EventContext, ProofOfWriteLock, PakPlatformFile, StateFilePath, OutLoadedState)
413 Объявляет — bool bFileExists = PakPlatformFile != nullptr ? PakPlatformFile->FindFileInPakFiles(*StateFilePath) : IFileManager::Get().FileExists(*StateFilePath);
416 Если (!bFileExists)
418   Возвращает false
420 Объявляет — TUniquePtr<FArchive> FileArchive = OpenReadStateFileArchive(StateFilePath);
421 Если (!FileArchive)
423   Возвращает false
425 Возвращает OutLoadedState.Load(*FileArchive, UE::AssetRegistry::Premade::GetLoadOptions())
```

<a id="sym-1174208"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnregisterAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 428 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::UnregisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FStringView InStateFilePath)
```

AST с фрагментами · строки 428–470

```
431 Объявляет — FString StateFilePath = UE::AssetRegistry::CreateStandardFilename(InStateFilePath);
432 Объявляет — TSharedPtr<UE::FRecursiveMutex> RegistrationLock = GetRegistrationLock();
433 Если (RegistrationLock)
435   Объявляет — UE::TUniqueLock RegistrationScopeLock(*RegistrationLock);
436   Объявляет — TArray<UE::Tasks::FTask> WaitOnAsync;
437   Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
439     Операция — ON_SCOPE_EXIT { Unlock(); }
443     Если (!LocalInner->bShutdown)
445       Если (!LocalInner->TryStartUnregisterAssetProvider(UARI, EventContext, WaitOnAsync, StateFilePath))
447         Завершает вызов без значения
455   Вызывает UE::Tasks::Wait(WaitOnAsync)
457   Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
459     Операция — ON_SCOPE_EXIT { Unlock(); }
464     Если (!LocalInner->bShutdown)
466       Вызывает LocalInner->FinishUnregisterAssetProvider(UARI, EventContext, StateFilePath)
```

<a id="sym-1174209"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderReport

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 472 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderReport(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FAssetProviderInitData & StateInitData)
```

AST с фрагментами · строки 472–486

```
475 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
477   Операция — ON_SCOPE_EXIT { Unlock(); }
481   Если (!LocalInner->bShutdown)
483     Вызывает LocalInner->InitialProviderReport(UARI, EventContext, StateInitData)
```

<a id="sym-1174210"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderOnReadyForRegister

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 488 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderOnReadyForRegister(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,EInitialProviderRegisterReason Reason)
```

AST с фрагментами · строки 488–502

```
491 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
493   Операция — ON_SCOPE_EXIT { Unlock(); }
497   Если (!LocalInner->bShutdown)
499     Вызывает LocalInner->InitialProviderOnReadyForRegister(UARI, EventContext, Reason)
```

<a id="sym-1174211"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderConditionalRegister

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 504 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::InitialProviderConditionalRegister(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FAssetRegistryState & InitialProviderState)
```

AST с фрагментами · строки 504–518

```
507 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
509   Операция — ON_SCOPE_EXIT { Unlock(); }
513   Если (!LocalInner->bShutdown)
515     Вызывает LocalInner->InitialProviderConditionalRegister(UARI, EventContext, InitialProviderState)
```

<a id="sym-1174212"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnMountPointsMounted

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 520 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnMountPointsMounted(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints)
```

AST с фрагментами · строки 520–534

```
523 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
525   Операция — ON_SCOPE_EXIT { Unlock(); }
529   Если (!LocalInner->bShutdown)
531     Вызывает LocalInner->OnMountPointsMounted(UARI, EventContext, InMountPoints)
```

<a id="sym-1174213"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnMountPointsDismounted

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 536 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoaderWrapper::OnMountPointsDismounted(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints)
```

AST с фрагментами · строки 536–551

```
540 Если (FActiveMountsLoader* LocalInner = LockIfEnabled(); LocalInner)
542   Операция — ON_SCOPE_EXIT { Unlock(); }
546   Если (!LocalInner->bShutdown)
548     Вызывает LocalInner->OnMountPointsDismounted(UARI, EventContext, ProofOfWriteLock, InMountPoints)
```

<a id="sym-1174214"></a>

## UE::AssetRegistry::Impl::FAssetProvider::FAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 553 · function

```
UE::AssetRegistry::Impl::FAssetProvider::FAssetProvider(FStringView InFilePath)
```

AST · строки 553–556

```
554 Инициализирует — : FilePath(InFilePath)
555 Пустое тело функции.
```

<a id="sym-1174215"></a>

## UE::AssetRegistry::Impl::FAssetProvider::GetFilePath

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 558 · function

```
FStringView UE::AssetRegistry::Impl::FAssetProvider::GetFilePath() const
```

AST · строки 558–561

```
560 Возвращает FilePath
```

<a id="sym-1174216"></a>

## UE::AssetRegistry::Impl::FAssetProvider::IsInitialProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 563 · function

```
bool UE::AssetRegistry::Impl::FAssetProvider::IsInitialProvider() const
```

AST · строки 563–566

```
565 Возвращает bInitialProvider
```

<a id="sym-1174217"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetIsInitialProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 568 · function

```
void UE::AssetRegistry::Impl::FAssetProvider::SetIsInitialProvider(bool bValue)
```

Выполняет присваивание bInitialProvider из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 568–571

```
570 Записывает в bInitialProvider значение bValue
```

<a id="sym-1174218"></a>

## UE::AssetRegistry::Impl::FAssetProvider::GetStore

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 573 · function

```
const FixedTagPrivate::FWeakStorePtr & UE::AssetRegistry::Impl::FAssetProvider::GetStore() const
```

Границы Ctags · строки 573–576

```
575 Возвращает Store
```

<a id="sym-1174219"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetStore

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 578 · function

```
void UE::AssetRegistry::Impl::FAssetProvider::SetStore(FixedTagPrivate::FWeakStorePtr InStore)
```

AST · строки 578–581

```
580 Записывает в Store значение MoveTemp(InStore)
```

<a id="sym-1174220"></a>

## UE::AssetRegistry::Impl::FAssetProvider::GetLoadRefCountPtr

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 583 · function

```
uint32 & UE::AssetRegistry::Impl::FAssetProvider::GetLoadRefCountPtr()
```

Границы Ctags · строки 583–586

```
585 Возвращает LoadRefCount
```

<a id="sym-1174221"></a>

## UE::AssetRegistry::Impl::FAssetProvider::GetLoadTask

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 588 · function

```
UE::Tasks::FTask & UE::AssetRegistry::Impl::FAssetProvider::GetLoadTask()
```

Границы Ctags · строки 588–591

```
590 Возвращает LoadTask
```

<a id="sym-1174222"></a>

## UE::AssetRegistry::Impl::FAssetProvider::IsShutdown

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 593 · function

```
bool UE::AssetRegistry::Impl::FAssetProvider::IsShutdown() const
```

AST · строки 593–596

```
595 Возвращает bShutdown
```

<a id="sym-1174223"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetIsShutdown

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 598 · function

```
void UE::AssetRegistry::Impl::FAssetProvider::SetIsShutdown(bool bValue)
```

Выполняет присваивание bShutdown из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 598–601

```
600 Записывает в bShutdown значение bValue
```

<a id="sym-1174224"></a>

## UE::AssetRegistry::Impl::FAssetProvider::HasMissingMountPoints

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 603 · function

```
bool UE::AssetRegistry::Impl::FAssetProvider::HasMissingMountPoints() const
```

AST · строки 603–606

```
605 Возвращает bHasMissingMountPoints
```

<a id="sym-1174225"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetHasMissingMountPoints

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 608 · function

```
void UE::AssetRegistry::Impl::FAssetProvider::SetHasMissingMountPoints(bool bValue)
```

Выполняет присваивание bHasMissingMountPoints из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 608–611

```
610 Записывает в bHasMissingMountPoints значение bValue
```

<a id="sym-1174226"></a>

## UE::AssetRegistry::Impl::FAssetProvider::IsErrorNoUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 613 · function

```
bool UE::AssetRegistry::Impl::FAssetProvider::IsErrorNoUnload() const
```

AST · строки 613–616

```
615 Возвращает bErrorNoUnload
```

<a id="sym-1174227"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetIsErrorNoUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 618 · function

```
void UE::AssetRegistry::Impl::FAssetProvider::SetIsErrorNoUnload(bool bValue)
```

Выполняет присваивание bErrorNoUnload из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 618–621

```
620 Записывает в bErrorNoUnload значение bValue
```

<a id="sym-1174228"></a>

## UE::AssetRegistry::Impl::FAssetProviderSetKey::FAssetProviderSetKey

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 623 · function

```
UE::AssetRegistry::Impl::FAssetProviderSetKey::FAssetProviderSetKey(TUniquePtr<FAssetProvider> && InAssetProvider)
```

AST · строки 623–626

```
624 Инициализирует — : AssetProvider(MoveTemp(InAssetProvider))
625 Пустое тело функции.
```

<a id="sym-1174229"></a>

## UE::AssetRegistry::Impl::FAssetProviderSetKey::operator ==

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 628 · function

```
bool UE::AssetRegistry::Impl::FAssetProviderSetKey::operator ==(const FAssetProviderSetKey & Other) const
```

AST · строки 628–631

```
630 Возвращает AssetProvider.Get() == Other.AssetProvider.Get()
```

<a id="sym-1174230"></a>

## UE::AssetRegistry::Impl::FAssetProviderSetKey::operator ==

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 633 · function

```
bool UE::AssetRegistry::Impl::FAssetProviderSetKey::operator ==(FStringView OtherProviderFilePath) const
```

AST · строки 633–636

```
635 Возвращает AssetProvider->GetFilePath().Equals(OtherProviderFilePath, ESearchCase::IgnoreCase)
```

<a id="sym-1174231"></a>

## UE::AssetRegistry::Impl::FAssetProviderSetKey::GetAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 638 · function

```
FAssetProvider & UE::AssetRegistry::Impl::FAssetProviderSetKey::GetAssetProvider() const
```

Границы Ctags · строки 638–641

```
640 Возвращает *AssetProvider
```

<a id="sym-1174232"></a>

## UE::AssetRegistry::Impl::GetTypeHash

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 643 · function

```
uint32 UE::AssetRegistry::Impl::GetTypeHash(const FAssetProviderSetKey & Key)
```

AST · строки 643–646

```
645 Возвращает GetTypeHash(Key.GetAssetProvider().GetFilePath())
```

<a id="sym-1174233"></a>

## UE::AssetRegistry::Impl::FMountPointData::FMountPointData

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 648 · function

```
UE::AssetRegistry::Impl::FMountPointData::FMountPointData(TRefCountPtr<UE::PackageName::IMountPoint> InMountPoint,EMountState InInitialState)
```

AST · строки 648–653

```
649 Инициализирует — : MountPoint(MoveTemp(InMountPoint))
651 Вызывает SetCurrentState(InInitialState)
652 Вызывает SetTargetState(InInitialState)
```

<a id="sym-1174234"></a>

## UE::AssetRegistry::Impl::FMountPointData::operator ==

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 655 · function

```
bool UE::AssetRegistry::Impl::FMountPointData::operator ==(const FMountPointData & Other) const
```

AST · строки 655–658

```
657 Возвращает MountPoint.GetReference() == Other.MountPoint.GetReference()
```

<a id="sym-1174235"></a>

## UE::AssetRegistry::Impl::FMountPointData::operator ==

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 660 · function

```
bool UE::AssetRegistry::Impl::FMountPointData::operator ==(UE::PackageName::IMountPoint * InMountPoint) const
```

AST · строки 660–663

```
662 Возвращает MountPoint.GetReference() == InMountPoint
```

<a id="sym-1174236"></a>

## UE::AssetRegistry::Impl::GetTypeHash

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 665 · function

```
uint32 UE::AssetRegistry::Impl::GetTypeHash(const FMountPointData & Key)
```

AST · строки 665–668

```
667 Возвращает ::GetTypeHash(Key.GetMountPoint().GetReference())
```

<a id="sym-1174237"></a>

## UE::AssetRegistry::Impl::FMountPointData::GetMountPoint

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 670 · function

```
const TRefCountPtr<UE::PackageName::IMountPoint> & UE::AssetRegistry::Impl::FMountPointData::GetMountPoint() const
```

Границы Ctags · строки 670–673

```
672 Возвращает MountPoint
```

<a id="sym-1174238"></a>

## UE::AssetRegistry::Impl::FMountPointData::GetAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 675 · function

```
FAssetProvider * UE::AssetRegistry::Impl::FMountPointData::GetAssetProvider() const
```

AST · строки 675–678

```
677 Возвращает AssetProvider
```

<a id="sym-1174239"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 680 · function

```
void UE::AssetRegistry::Impl::FMountPointData::SetAssetProvider(FAssetProvider * InAssetProvider)
```

Выполняет присваивание AssetProvider из InAssetProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 680–683

```
682 Записывает в AssetProvider значение InAssetProvider
```

<a id="sym-1174240"></a>

## UE::AssetRegistry::Impl::FMountPointData::GetCurrentState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 685 · function

```
EMountState UE::AssetRegistry::Impl::FMountPointData::GetCurrentState() const
```

AST · строки 685–688

```
687 Возвращает static_cast<EMountState>(CurrentStateBits)
```

<a id="sym-1174241"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetCurrentState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 690 · function

```
void UE::AssetRegistry::Impl::FMountPointData::SetCurrentState(EMountState InState)
```

AST · строки 690–693

```
692 Записывает в CurrentStateBits значение static_cast<uint32>(InState)
```

<a id="sym-1174242"></a>

## UE::AssetRegistry::Impl::FMountPointData::GetTargetState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 695 · function

```
EMountState UE::AssetRegistry::Impl::FMountPointData::GetTargetState() const
```

AST · строки 695–698

```
697 Возвращает static_cast<EMountState>(TargetStateBits)
```

<a id="sym-1174243"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetTargetState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 700 · function

```
void UE::AssetRegistry::Impl::FMountPointData::SetTargetState(EMountState InState)
```

AST · строки 700–703

```
702 Записывает в TargetStateBits значение static_cast<uint32>(InState)
```

<a id="sym-1174244"></a>

## UE::AssetRegistry::Impl::FMountPointData::IsErrorNoUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 705 · function

```
bool UE::AssetRegistry::Impl::FMountPointData::IsErrorNoUnload() const
```

Результат определяет оператор != для левого операнда ErrorNoUnloadBit и правого операнда 0.

AST · строки 705–708

```
707 Возвращает ErrorNoUnloadBit != 0
```

<a id="sym-1174245"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetIsErrorNoUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 710 · function

```
void UE::AssetRegistry::Impl::FMountPointData::SetIsErrorNoUnload(bool bValue)
```

AST · строки 710–713

```
712 Записывает в ErrorNoUnloadBit значение bValue ? 1 : 0
```

<a id="sym-1174246"></a>

## UE::AssetRegistry::Impl::FMountPointData::IsMultiSegmentName

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 715 · function

```
bool UE::AssetRegistry::Impl::FMountPointData::IsMultiSegmentName() const
```

Результат определяет оператор != для левого операнда MultiSegmentNameBit и правого операнда 0.

AST · строки 715–718

```
717 Возвращает MultiSegmentNameBit != 0
```

<a id="sym-1174247"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetIsMultiSegmentName

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 720 · function

```
void UE::AssetRegistry::Impl::FMountPointData::SetIsMultiSegmentName(bool bValue)
```

AST · строки 720–723

```
722 Записывает в MultiSegmentNameBit значение bValue ? 1 : 0
```

<a id="sym-1174248"></a>

## UE::AssetRegistry::Impl::FMountPointData::IsParentOrChild

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 725 · function

```
bool UE::AssetRegistry::Impl::FMountPointData::IsParentOrChild() const
```

Результат определяет оператор != для левого операнда IsParentOrChildBit и правого операнда 0.

AST · строки 725–728

```
727 Возвращает IsParentOrChildBit != 0
```

<a id="sym-1174249"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetIsParentOrChild

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 730 · function

```
void UE::AssetRegistry::Impl::FMountPointData::SetIsParentOrChild(bool bValue)
```

AST · строки 730–733

```
732 Записывает в IsParentOrChildBit значение bValue ? 1 : 0
```

<a id="sym-1174250"></a>

## UE::AssetRegistry::Impl::FMountPointData::HasMultipleProviders

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 735 · function

```
bool UE::AssetRegistry::Impl::FMountPointData::HasMultipleProviders() const
```

Результат определяет оператор != для левого операнда HasMultipleProvidersBit и правого операнда 0.

AST · строки 735–738

```
737 Возвращает HasMultipleProvidersBit != 0
```

<a id="sym-1174251"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetHasMultipleProviders

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 740 · function

```
void UE::AssetRegistry::Impl::FMountPointData::SetHasMultipleProviders(bool bValue)
```

AST · строки 740–743

```
742 Записывает в HasMultipleProvidersBit значение bValue ? 1 : 0
```

<a id="sym-1174252"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::StartShutdown

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 745 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::StartShutdown(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TArray<UE::Tasks::FTask> & OutWaitOnAsync)
```

AST · строки 745–769

```
750 Если (!bShutdown)
753   Записывает в bShutdown значение true
757 Если (UnloadTask.IsValid())
759   Вызывает OutWaitOnAsync.Add(UnloadTask)
761 Перебор — for (FAssetProviderSetKey& SetKey : AssetProviders)
763   Объявляет — UE::Tasks::FTask& LoadTask = SetKey.GetAssetProvider().GetLoadTask();
764   Если (LoadTask.IsValid())
766     Вызывает OutWaitOnAsync.Add(LoadTask)
```

<a id="sym-1174253"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::FinishShutdown

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 771 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::FinishShutdown(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext)
```

AST · строки 771–815

```
773 Объявляет — using namespace UE::PackageName;
774 Операция — using FSubscriberArray = TArray<TRefCountPtr<FMountLoadEventSubscriber>>;
777 Вызывает check(!UnloadTask.IsValid())
778 Перебор — for (TPair<TRefCountPtr<IMountPoint>, FSubscriberArray>& LoadPair : LoadSubscribers)
780   Перебор — for (TRefCountPtr<FMountLoadEventSubscriber>& Subscriber : LoadPair.Value)
782     Вызывает EventContext.AddCompletion(MoveTemp(Subscriber->OnComplete), true /* bWasCanceled */)
783     Вызывает Subscriber.SafeRelease()
786 Вызывает LoadSubscribers.Empty()
787 Перебор — for (TPair<TRefCountPtr<IMountPoint>, FSubscriberArray>& UnloadPair : UnloadSubscribers)
789   Перебор — for (TRefCountPtr<FMountLoadEventSubscriber>& Subscriber : UnloadPair.Value)
791     Вызывает EventContext.AddCompletion(MoveTemp(Subscriber->OnComplete), true /* bWasCanceled */)
792     Вызывает Subscriber.SafeRelease()
795 Вызывает UnloadSubscribers.Empty()
796 Перебор — for (TFunction<void()>& OnIdle : OnIdleSubscribers)
798   Вызывает EventContext.AddIdle(MoveTemp(OnIdle))
800 Вызывает OnIdleSubscribers.Empty()
805 Вызывает MountPoints.Empty()
806 Ветка препроцессора — #if DO_CHECK
807   Перебор — for (FAssetProviderSetKey& SetKey : AssetProviders)
809     Объявляет — FAssetProvider& AssetProvider = SetKey.GetAssetProvider();
811     Вызывает check(!AssetProvider.GetLoadTask().IsValid())
814 Вызывает AssetProviders.Empty()
```

<a id="sym-1174254"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::LoadAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 817 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::LoadAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints,TFunction<void (bool bCanceled)> && OnComplete)
```

AST · строки 817–930

```
821 Объявляет — using namespace UE::PackageName;
823 Если (!bLoaderIsActive)
829   Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), false /* bCanceled */)
830   Завершает вызов без значения
833 Объявляет — TArray<TRefCountPtr<IMountPoint>> WaitForCompletionMounts;
834 Объявляет — TArray<TRefCountPtr<IMountPoint>> TriggerMounts;
835 Перебор — for (const TRefCountPtr<IMountPoint>& MountPoint : InMountPoints)
837   Если (MountPoint == nullptr)
839     Переходит к следующей итерации — continue;
842   Объявляет — FMountPointData* MountPointData = FindMountPointData(MountPoint.GetReference());
843   Если (!MountPointData)
845     Переходит к следующей итерации — continue;
847   Объявляет — FAssetProvider* AssetProvider = MountPointData->GetAssetProvider();
848   Если (!AssetProvider || AssetProvider->IsShutdown())
850     Переходит к следующей итерации — continue;
853   Если (MountPointData->GetCurrentState() != EMountState::Loaded)
855     Если (MountPointData->GetTargetState() != EMountState::Loaded)
857       Вызывает TriggerMounts.Add(MountPoint)
859     Если (OnComplete)
861       Вызывает WaitForCompletionMounts.Add(MountPoint)
866 Если (OnComplete)
871   Если (WaitForCompletionMounts.IsEmpty())
874     Вызывает check(TriggerMounts.IsEmpty())
875     Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), false /* bCanceled */)
877   Иначе
879     Объявляет — TRefCountPtr<FMountLoadEventSubscriber> Subscriber = MakeRefCount<FMountLoadEventSubscriber>();
880     Записывает в Subscriber->OnComplete значение MoveTemp(OnComplete)
881     Записывает в Subscriber->RemainingCount значение WaitForCompletionMounts.Num()
882     Записывает в Subscriber->bIsLoadSubscriber значение true
883     Перебор — for (TRefCountPtr<IMountPoint>& WaitMount : WaitForCompletionMounts)
885       Вызывает LoadSubscribers.FindOrAdd(MoveTemp(WaitMount)).Add(Subscriber)
887     Вызывает WaitForCompletionMounts.Empty()
891 Перебор — for (const TRefCountPtr<IMountPoint>& TriggerMount : TriggerMounts)
893   Объявляет — FMountPointData* TriggerData = FindMountPointData(TriggerMount.GetReference());
894   Вызывает check(TriggerData)
898   Вызывает check(TriggerData->GetTargetState() == EMountState::Unloaded)
899   Выбор ветви — switch (TriggerData->GetCurrentState())
901     Ветка EMountState::Unloaded
902       Вызывает TriggerData->SetTargetState(EMountState::Loaded)
903       Вызывает TriggerData->SetCurrentState(EMountState::Loading)
904       Вызывает check(TriggerData->GetAssetProvider())
905       Вызывает AddRefMountPointLoad(UARI, TriggerData)
906       Выходит из ближайшего цикла или switch — break;
907     Ветка EMountState::Loading
912       Вызывает TriggerData->SetTargetState(EMountState::Loaded)
913       Вызывает NotifyMountPointUnloadComplete(EventContext, TriggerMount, true /* bCanceled */)
914       Выходит из ближайшего цикла или switch — break;
915     Ветка EMountState::Loaded
916       Вызывает check(false)
917       Выходит из ближайшего цикла или switch — break;
918     Ветка EMountState::Unloading
922       Вызывает TriggerData->SetTargetState(EMountState::Loaded)
923       Вызывает NotifyMountPointUnloadComplete(EventContext, TriggerMount, true /* bCanceled */)
924       Выходит из ближайшего цикла или switch — break;
925     Ветка default
926       Вызывает checkNoEntry()
927       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1174255"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ReloadAllAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 932 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ReloadAllAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void (bool bCanceled)> && OnComplete)
```

AST · строки 932–964

```
935 Если (!bLoaderIsActive)
938   Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), false /* bCanceled */)
939   Завершает вызов без значения
942 Объявляет — TArray<TRefCountPtr<UE::PackageName::IMountPoint>> MountPointsToLoad;
943 Перебор — for (FMountPointData& MountData : MountPoints)
945   Объявляет — FAssetProvider* AssetProvider = MountData.GetAssetProvider();
946   Если (!AssetProvider || AssetProvider->IsShutdown())
948     Переходит к следующей итерации — continue;
956   Если (MountData.GetCurrentState() != EMountState::Loaded || MountData.GetTargetState() != EMountState::Loaded)
959     Объявляет — const TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint = MountData.GetMountPoint();
960     Вызывает MountPointsToLoad.Add(MountPoint)
963 Вызывает LoadAsync(UARI, EventContext, MountPointsToLoad, MoveTemp(OnComplete))
```

<a id="sym-1174256"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::UnloadAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 966 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::UnloadAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints,TFunction<void (bool bCanceled)> && OnComplete)
```

AST · строки 966–1080

```
970 Объявляет — using namespace UE::PackageName;
972 Если (!bLoaderIsActive)
974   Вызывает ensureMsgf(false, TEXT("UnloadAsync called before ActiveMountsInitialized. The unload call will be ignored."))
975   Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), true /* bCanceled */)
976   Завершает вызов без значения
979 Объявляет — TArray<TRefCountPtr<IMountPoint>> WaitForCompletionMounts;
980 Объявляет — TArray<TRefCountPtr<IMountPoint>> TriggerMounts;
981 Перебор — for (const TRefCountPtr<IMountPoint>& MountPoint : InMountPoints)
983   Если (MountPoint == nullptr)
985     Переходит к следующей итерации — continue;
988   Объявляет — FMountPointData* MountPointData = FindMountPointData(MountPoint.GetReference());
989   Если (!MountPointData)
991     Переходит к следующей итерации — continue;
993   Объявляет — FAssetProvider* AssetProvider = MountPointData->GetAssetProvider();
994   Если (!AssetProvider || AssetProvider->IsShutdown())
996     Переходит к следующей итерации — continue;
998   Если (MountPointData->IsErrorNoUnload() || AssetProvider->IsErrorNoUnload())
1000     Переходит к следующей итерации — continue;
1003   Если (MountPointData->GetCurrentState() != EMountState::Unloaded)
1005     Если (MountPointData->GetTargetState() != EMountState::Unloaded)
1007       Вызывает TriggerMounts.Add(MountPoint)
1009     Если (OnComplete)
1011       Вызывает WaitForCompletionMounts.Add(MountPoint)
1016 Если (OnComplete)
1021   Если (WaitForCompletionMounts.IsEmpty())
1024     Вызывает check(TriggerMounts.IsEmpty())
1025     Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), false /* bCanceled */)
1027   Иначе
1029     Объявляет — TRefCountPtr<FMountLoadEventSubscriber> Subscriber = MakeRefCount<FMountLoadEventSubscriber>();
1030     Записывает в Subscriber->OnComplete значение MoveTemp(OnComplete)
1031     Записывает в Subscriber->RemainingCount значение WaitForCompletionMounts.Num()
1032     Записывает в Subscriber->bIsLoadSubscriber значение false
1033     Перебор — for (TRefCountPtr<IMountPoint>& WaitMount : WaitForCompletionMounts)
1035       Вызывает UnloadSubscribers.FindOrAdd(MoveTemp(WaitMount)).Add(Subscriber)
1037     Вызывает WaitForCompletionMounts.Empty()
1041 Перебор — for (const TRefCountPtr<IMountPoint>& TriggerMount : TriggerMounts)
1043   Объявляет — FMountPointData* TriggerData = FindMountPointData(TriggerMount.GetReference());
1044   Вызывает check(TriggerData)
1048   Вызывает check(TriggerData->GetTargetState() == EMountState::Loaded)
1049   Выбор ветви — switch (TriggerData->GetCurrentState())
1051     Ветка EMountState::Unloaded
1052       Вызывает check(false)
1053       Выходит из ближайшего цикла или switch — break;
1054     Ветка EMountState::Loading
1058       Вызывает TriggerData->SetTargetState(EMountState::Unloaded)
1059       Вызывает NotifyMountPointLoadComplete(EventContext, TriggerMount, true /* bCanceled */)
1060       Выходит из ближайшего цикла или switch — break;
1061     Ветка EMountState::Loaded
1062       Вызывает TriggerData->SetTargetState(EMountState::Unloaded)
1063       Вызывает TriggerData->SetCurrentState(EMountState::Unloading)
1064       Вызывает check(TriggerData->GetAssetProvider())
1065       Вызывает AddRefMountPointUnload(UARI, TriggerData)
1066       Выходит из ближайшего цикла или switch — break;
1067     Ветка EMountState::Unloading
1072       Вызывает TriggerData->SetTargetState(EMountState::Unloaded)
1073       Вызывает NotifyMountPointLoadComplete(EventContext, TriggerMount, true /* bCanceled */)
1074       Выходит из ближайшего цикла или switch — break;
1075     Ветка default
1076       Вызывает checkNoEntry()
1077       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1174257"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::UnloadAllUnmountedAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1082 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::UnloadAllUnmountedAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void (bool bCanceled)> && OnComplete)
```

AST · строки 1082–1113

```
1085 Если (!bLoaderIsActive)
1087   Вызывает ensureMsgf(false, TEXT("UnloadAllUnmountedAsync called before ActiveMountsInitialized. The unload call will be ignored."))
1088   Вызывает EventContext.AddCompletion(MoveTemp(OnComplete), true /* bCanceled */)
1089   Завершает вызов без значения
1092 Объявляет — TArray<TRefCountPtr<UE::PackageName::IMountPoint>> MountPointsToUnload;
1093 Перебор — for (FMountPointData& MountData : MountPoints)
1095   Объявляет — FAssetProvider* AssetProvider = MountData.GetAssetProvider();
1096   Если (!AssetProvider || AssetProvider->IsShutdown())
1098     Переходит к следующей итерации — continue;
1100   Если (MountData.IsErrorNoUnload() || AssetProvider->IsErrorNoUnload())
1102     Переходит к следующей итерации — continue;
1104   Объявляет — const TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint = MountData.GetMountPoint();
1107   Если (!MountPoint->IsMounted())
1109     Вызывает MountPointsToUnload.Add(MountPoint)
1112 Вызывает UnloadAsync(UARI, EventContext, MountPointsToUnload, MoveTemp(OnComplete))
```

<a id="sym-1174258"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::IsLoaded

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1115 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::IsLoaded(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

AST · строки 1115–1125

```
1118 Объявляет — FMountPointData* MountData = MountPoints.FindByHash( GetTypeHash(MountPoint.GetReference()), MountPoint.GetReference());
1120 Если (!MountData)
1122   Возвращает false
1124 Возвращает MountData->GetCurrentState() == EMountState::Loaded
```

<a id="sym-1174259"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::IsInProgress

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1127 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::IsInProgress(UAssetRegistryImpl & UARI)
```

AST · строки 1127–1142

```
1129 Если (UnloadTask.IsValid())
1131   Возвращает true
1133 Перебор — for (FAssetProviderSetKey& SetKey : AssetProviders)
1135   Объявляет — FAssetProvider& AssetProvider = SetKey.GetAssetProvider();
1136   Если (AssetProvider.GetLoadTask().IsValid())
1138     Возвращает true
1141 Возвращает false
```

<a id="sym-1174260"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ReportWhenIdle

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1144 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ReportWhenIdle(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void ()> OnIdle)
```

AST · строки 1144–1153

```
1147 Если (!IsInProgress(UARI))
1149   Вызывает EventContext.AddIdle(OnIdle)
1150   Завершает вызов без значения
1152 Вызывает OnIdleSubscribers.Add(MoveTemp(OnIdle))
```

<a id="sym-1174261"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::OnActiveMountsInitialize

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1155 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::OnActiveMountsInitialize(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock)
```

AST · строки 1155–1168

```
1158 Если (bLoaderIsActive)
1160   Завершает вызов без значения
1163 Вызывает InitialProviderOnReadyForRegister(UARI, EventContext, EInitialProviderRegisterReason::ActiveMountsInitialize)
1165 Вызывает InitialProviderConditionalRegister(UARI, EventContext, UARI.GuardedData.State)
1166 Записывает в bLoaderIsActive значение true
1167 Вызывает UE_LOGFMT(LogAssetRegistry, Log, "ActiveMountsInitialize called. AssetRegistry data unloading is now available.")
```

<a id="sym-1174262"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::TryRegisterAssetProviderAndAppendStateOutsideARLock

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1170 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::TryRegisterAssetProviderAndAppendStateOutsideARLock(UAssetRegistryImpl & UARI,FEventContext & AREventContext,FActiveMountEvents & EventContext,FStringView StateFilePath)
```

AST с фрагментами · строки 1170–1269

```
1173 Объявляет — FAssetProviderSetKey* ExistingSetKey = AssetProviders.FindByHash(GetTypeHash(StateFilePath), StateFilePath);
1174 Если (ExistingSetKey)
1180   Вызывает check(!ExistingSetKey->GetAssetProvider().IsShutdown())
1181   Возвращает true
1185 Объявляет — FAssetRegistryState StateToAppend;
1186 Объявляет — FAssetRegistryLoadResults LoadResults;
1187 Объявляет — FActiveMountsLoader* pNewValueOfThis;
1189 Вызывает UARI.ActiveMountsLoader.Unlock()
1190 Операция — ON_SCOPE_EXIT { UARI.ActiveMountsLoader.Lock(); }
1195 Объявляет — TUniquePtr<FArchive> FileArchive = OpenReadStateFileArchive(StateFilePath);
1196 Если (!FileArchive)
1198   Возвращает false
1201 Объявляет — FAssetRegistryLoadOptions LoadOptions = UE::AssetRegistry::Premade::GetLoadOptions();
1202 Вызывает check(LoadOptions.bMountPointsRequireSeparateAllocationBlocks == true)
1203 Если (!StateToAppend.Load(*FileArchive, LoadOptions, LoadResults))
1205   Возвращает false
1213 Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(UARI.InterfaceLock);
1217 Объявляет — UE::TScopeLock InnerScopeLockOfActiveMountsLock(UARI.ActiveMountsLoader.ActiveMountsLock);
1221 Записывает в pNewValueOfThis значение UARI.ActiveMountsLoader.Inner.load(std::memory_order_relaxed)
1222 Если (!pNewValueOfThis || pNewValueOfThis->bShutdown)
1224   Возвращает false
1226 Если (ExistingSetKey = AssetProviders.FindByHash(GetTypeHash(StateFilePath), StateFilePath); ExistingSetKey)
1228   Вызывает check(!ExistingSetKey->GetAssetProvider().IsShutdown())
1229   Возвращает true
1233 Вызывает InitialProviderOnReadyForRegister(UARI, EventContext, EInitialProviderRegisterReason::AppendState)
1234 Вызывает InitialProviderConditionalRegister(UARI, EventContext, UARI.GuardedData.State)
1241 Вызывает UARI.GuardedData.AppendState(AREventContext, StateToAppend, EAppendMode::Append, /*bEmitAssetEvents*/ true)
1247 Записывает в pNewValueOfThis значение UARI.ActiveMountsLoader.Inner.load(std::memory_order_relaxed)
1248 Если (!pNewValueOfThis || pNewValueOfThis->bShutdown)
1250   Возвращает false
1252 Если (ExistingSetKey = AssetProviders.FindByHash(GetTypeHash(StateFilePath), StateFilePath); ExistingSetKey)
1254   Вызывает check(!ExistingSetKey->GetAssetProvider().IsShutdown())
1255   Возвращает true
1258 Объявляет — TUniquePtr<FAssetProvider> AssetProviderPtr(new FAssetProvider(StateFilePath));
1259 Объявляет — FAssetProvider& AssetProvider = *AssetProviderPtr;
1260 Вызывает AssetProvider.SetStore(LoadResults.Store)
1261 Объявляет — bool bAlreadyExisted;
1262 Вызывает AssetProviders.Add(FAssetProviderSetKey(MoveTemp(AssetProviderPtr)), &bAlreadyExisted)
1265 Вызывает check(!bAlreadyExisted)
1267 Вызывает ParseInitialState(AssetProvider, StateToAppend)
1268 Возвращает true
```

<a id="sym-1174263"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::TryLoadStateAndRegisterAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1271 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::TryLoadStateAndRegisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock,FPakPlatformFile * PakPlatformFile,FStringView StateFilePath,FAssetRegistryState & OutLoadedState)
```

AST · строки 1271–1335

```
1283 Объявляет — TStringBuilder<256> FilePathStr(InPlace, StateFilePath);
1284 Объявляет — bool bFileExists = PakPlatformFile != nullptr ? PakPlatformFile->FindFileInPakFiles(*FilePathStr) : IFileManager::Get().FileExists(*FilePathStr);
1287 Если (!bFileExists)
1289   Возвращает false
1291 Объявляет — TUniquePtr<FArchive> FileArchive = OpenReadStateFileArchive(StateFilePath);
1292 Если (!FileArchive)
1294   Возвращает false
1297 Объявляет — FAssetRegistryLoadOptions LoadOptions = UE::AssetRegistry::Premade::GetLoadOptions();
1298 Вызывает check(LoadOptions.bMountPointsRequireSeparateAllocationBlocks == true)
1299 Объявляет — FAssetRegistryLoadResults LoadResults;
1300 Если (!OutLoadedState.Load(*FileArchive, LoadOptions, LoadResults))
1302   Возвращает false
1305 Объявляет — FAssetProviderSetKey* ExistingSetKey = AssetProviders.FindByHash(GetTypeHash(StateFilePath), StateFilePath);
1306 Если (ExistingSetKey)
1308   Объявляет — FAssetProvider& ExistingAssetProvider = ExistingSetKey->GetAssetProvider();
1313   Вызывает check(!ExistingAssetProvider.IsShutdown())
1314   Возвращает true
1317 Объявляет — TUniquePtr<FAssetProvider> AssetProviderPtr(new FAssetProvider(StateFilePath));
1318 Объявляет — FAssetProvider& AssetProvider = *AssetProviderPtr;
1319 Вызывает AssetProvider.SetStore(LoadResults.Store)
1320 Объявляет — bool bAlreadyExisted;
1321 Вызывает AssetProviders.Add(FAssetProviderSetKey(MoveTemp(AssetProviderPtr)), &bAlreadyExisted)
1324 Вызывает check(!bAlreadyExisted)
1326 Вызывает ParseInitialState(AssetProvider, OutLoadedState)
1331 Вызывает InitialProviderOnReadyForRegister(UARI, EventContext, EInitialProviderRegisterReason::AppendState)
1332 Вызывает InitialProviderConditionalRegister(UARI, EventContext, UARI.GuardedData.State)
1334 Возвращает true
```

<a id="sym-1174264"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::TryStartUnregisterAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1337 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::TryStartUnregisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TArray<UE::Tasks::FTask> & OutWaitOnAsync,FStringView StateFilePath)
```

AST с фрагментами · строки 1337–1366

```
1340 Объявляет — FAssetProviderSetKey* SetKey = AssetProviders.FindByHash(GetTypeHash(StateFilePath), StateFilePath);
1341 Если (!SetKey)
1343   Возвращает false
1345 Объявляет — FAssetProvider& AssetProvider = SetKey->GetAssetProvider();
1346 Если (AssetProvider.IsInitialProvider())
1348   Вызывает ensureMsgf(false, TEXT("ActiveMounts received a request to unregister an AssetProvider, but the filepath is the global premade AssetRegistry, which is not unregisterable. ") TEXT("Ignoring the unregister request. FilePath = %s"), *FString(StateFilePath))
1351   Возвращает false
1358 Вызывает check(!AssetProvider.IsShutdown())
1359 Вызывает AssetProvider.SetIsShutdown(true)
1361 Если (AssetProvider.GetLoadTask().IsValid())
1363   Вызывает OutWaitOnAsync.Add(AssetProvider.GetLoadTask())
1365 Возвращает true
```

<a id="sym-1174265"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::FinishUnregisterAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1368 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::FinishUnregisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FStringView StateFilePath)
```

AST · строки 1368–1404

```
1371 Объявляет — FAssetProviderSetKey* SetKey = AssetProviders.FindByHash(GetTypeHash(StateFilePath), StateFilePath);
1376 Вызывает check(SetKey)
1377 Объявляет — FAssetProvider& AssetProvider = SetKey->GetAssetProvider();
1379 Цикл — for (TSet<FMountPointData>::TIterator Iter(MountPoints); Iter; ++Iter)
1381   Объявляет — FMountPointData& MountData = *Iter;
1382   Если (MountData.GetAssetProvider() == &AssetProvider)
1384     Вызывает NotifyMountPointLoadComplete(EventContext, MountData.GetMountPoint(), true /* bCanceled */)
1385     Вызывает NotifyMountPointUnloadComplete(EventContext, MountData.GetMountPoint(), true /* bCanceled */)
1387     Если (MountData.HasMultipleProviders())
1389       Вызывает MountData.SetAssetProvider(nullptr)
1391     Иначе
1393       Вызывает Iter.RemoveCurrent()
1394       Переходит к следующей итерации — continue;
1398 Вызывает MountPoints.Shrink()
1399 Вызывает LoadSubscribers.Shrink()
1400 Вызывает UnloadSubscribers.Shrink()
1402 Вызывает AssetProviders.Remove(*SetKey)
1403 Вызывает AssetProviders.Shrink()
```

<a id="sym-1174266"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderReport

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1406 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderReport(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FAssetProviderInitData & StateInitData)
```

AST · строки 1406–1429

```
1409 Если (bInitialProviderReported)
1411   Завершает вызов без значения
1413 Записывает в bInitialProviderReported значение true
1414 Объявляет — FString StateFilePath = UE::AssetRegistry::CreateStandardFilename(StateInitData.StateFilePath);
1415 Объявляет — TUniquePtr<FAssetProvider> AssetProviderPtr(new FAssetProvider(StateFilePath));
1416 Объявляет — FAssetProvider& AssetProvider = *AssetProviderPtr;
1417 Вызывает AssetProvider.SetStore(StateInitData.StoreUsedByState)
1419 Объявляет — bool bAlreadyExisted = false;
1420 Вызывает AssetProviders.Add(FAssetProviderSetKey(MoveTemp(AssetProviderPtr)), &bAlreadyExisted)
1421 Если (bAlreadyExisted)
1423   Вызывает UE_LOGFMT(LogAssetRegistry, Warning, "Premade Assetregistry uses a filename that was already used in another call to AppendState. " "The earlier call prematurely registered it, and AssetRegistry data for assets without MountPoints currently known " "in FPackageName at the time of its earlier registration will remain loaded for the entire process.")
1426   Завершает вызов без значения
1428 Вызывает AssetProvider.SetIsInitialProvider(true)
```

<a id="sym-1174267"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderOnReadyForRegister

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1431 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderOnReadyForRegister(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,EInitialProviderRegisterReason Reason)
```

AST · строки 1431–1459

```
1434 Если (bInitialProviderReadyForRegister)
1436   Завершает вызов без значения
1439 Выбор ветви — switch (Reason)
1441   Ветка EInitialProviderRegisterReason::ActiveMountsInitialize
1443     Выходит из ближайшего цикла или switch — break;
1444   Ветка EInitialProviderRegisterReason::EarlierState
1445     Вызывает UE_LOGFMT(LogAssetRegistry, Error, "Assets were added to the AssetRegistry before LoadPremadeAssetRegistry was called. " "We will prematurely register the premade AssetRegistry with ActiveMountsLoader. " "AssetRegistry data for assets without MountPoints currently known in FPackageName will remain loaded for the entire process.")
1449     Выходит из ближайшего цикла или switch — break;
1450   Ветка EInitialProviderRegisterReason::AppendState
1451     Вызывает UE_LOGFMT(LogAssetRegistry, Log, "AppendState was called with another AssetRegistry before ActiveMountsInitialize was called. Triggering ActiveMountsInitialize.")
1453     Выходит из ближайшего цикла или switch — break;
1454   Ветка default
1455     Вызывает checkNoEntry()
1456     Выходит из ближайшего цикла или switch — break;
1458 Записывает в bInitialProviderReadyForRegister значение true
```

<a id="sym-1174268"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderConditionalRegister

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1461 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderConditionalRegister(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FAssetRegistryState & InitialProviderState)
```

AST · строки 1461–1480

```
1464 Если (bInitialProviderRegistered || !bInitialProviderReported || !bInitialProviderReadyForRegister)
1467   Завершает вызов без значения
1470 Перебор — for (FAssetProviderSetKey& SetKey : AssetProviders)
1472   Объявляет — FAssetProvider& AssetProvider = SetKey.GetAssetProvider();
1473   Если (AssetProvider.IsInitialProvider())
1475     Вызывает ParseInitialState(AssetProvider, InitialProviderState)
1476     Выходит из ближайшего цикла или switch — break;
1479 Записывает в bInitialProviderRegistered значение true
```

<a id="sym-1174269"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::OnMountPointsMounted

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1482 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::OnMountPointsMounted(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints)
```

AST · строки 1482–1493

```
1485 Если (InMountPoints.IsEmpty())
1487   Завершает вызов без значения
1489 Если (bLoaderIsActive && bAutoUnload && bAutoUnloadInitialUnloadTriggered)
1491   Вызывает LoadAsync(UARI, EventContext, InMountPoints, TFunction<void(bool bCanceled)>())
```

<a id="sym-1174270"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::OnMountPointsDismounted

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1495 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::OnMountPointsDismounted(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints)
```

AST · строки 1495–1518

```
1499 Если (InMountPoints.IsEmpty())
1501   Завершает вызов без значения
1503 Если (bAutoUnload)
1505   Если (!bAutoUnloadInitialUnloadTriggered)
1508     Вызывает OnActiveMountsInitialize(UARI, EventContext, ProofOfWriteLock)
1510     Вызывает UnloadAllUnmountedAsync(UARI, EventContext, TFunction<void(bool bCanceled)>())
1511     Записывает в bAutoUnloadInitialUnloadTriggered значение true
1514 Если (bLoaderIsActive && bAutoUnload)
1516   Вызывает UnloadAsync(UARI, EventContext, InMountPoints, TFunction<void(bool bCanceled)>())
```

<a id="sym-1174271"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ParseInitialState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1520 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ParseInitialState(FAssetProvider & AssetProvider,const FAssetRegistryState & State)
```

AST · строки 1520–1661

```
1522 Объявляет — using namespace UE::PackageName;
1526 Объявляет — TDirectoryTree<TRefCountPtr<IMountPoint>> UsedMountPoints;
1527 Объявляет — TStringBuilder<256> PathStr;
1528 Объявляет — TSet<FString> UnmountedRoots;
1529 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
1531 Вызывает State.EnumerateAllPaths([&PathStr, &UsedMountPoints, &UnmountedRoots, &AssetProvider, &PluginManager](FName PathName) { PathStr.Reset(); PathStr << PathName; if (PathStr.Len() > 0 && !FStringView(PathStr).EndsWith('/')) { PathStr << '/'; } FStringView MountPointRoot = FPackageName::SplitPackageNameRoot(PathStr, nullptr, FPackageName::EPathFormatFlags::MountPointSlashes); if (MountPointRoot.IsEmpty()) { // Invalid PathName, we don't allow unloading these and don't allow adding them to mount points. UE_LOGFMT(LogAssetRegistry, Warning, "ActiveMountsLoader found an invalid path in a cooked AssetRegistry. AssetRegistry data for assets in this path will always remain loaded. " "AssetRegistryFile: '{AssetRegistryFile}', Path: '{Path}'.", *FString(AssetProvider.GetFilePath()), *PathStr); return; } TRefCountPtr<IMountPoint>* MountPointPtr = UsedMountPoints.FindClosestValue(PathStr); if (!MountPointPtr) { TRefCountPtr<IMountPoint> MountPoint = FPackageName::FindMountPointByChildLongPackageName(PathStr); if (!MountPoint) { // Look for a plugin matching the MountPointRoot, if one exists, add it as an unmounted mountpoint. // Get "PluginName" from "/PluginName/" by trimming 1 from begin and end. FStringView PluginName = MountPointRoot.Mid(1, MountPointRoot.Len() - 2); TSharedPtr<IPlugin> Plugin = PluginManager.FindPlugin(PluginName); if (Plugin) { MountPoint = FPackageName::FindOrAddMountPoint(MountPointRoot, Plugin->GetContentDir()); } } if (MountPoint) { UsedMountPoints.FindOrAdd(MountPoint->GetLongPackageName()) = MoveTemp(MountPoint); } else { if (!UnmountedRoots.FindByHash(GetTypeHash(MountPointRoot), MountPointRoot)) { if (!AssetProvider.HasMissingMountPoints()) { UE_LOGFMT(LogAssetRegistry, Warning, "ActiveMountsLoader found paths in an unrecognized mountpoint in a cooked AssetRegistry. AssetRegistry data for assets in this path will always remain loaded. " "AssetRegistryFile: '{AssetRegistryFile}', Path: '{Path}'.", *FString(AssetProvider.GetFilePath()), *PathStr); } UnmountedRoots.Add(FString(MountPointRoot)); } } } })
1588 Если (!UnmountedRoots.IsEmpty())
1594   Вызывает AssetProvider.SetHasMissingMountPoints(true)
1598 Перебор — for (const TPair<FStringView, TRefCountPtr<IMountPoint>>& Pair : UsedMountPoints)
1600   Объявляет — IMountPoint* MountPoint = Pair.Value.GetReference();
1601   Объявляет — FMountPointData& MountData = FindOrAddMountPointData(MountPoint, EMountState::Loaded);
1603   Если (MountData.GetAssetProvider() != nullptr || MountData.HasMultipleProviders())
1605     Если (!MountData.HasMultipleProviders())
1607       Вызывает MountData.SetHasMultipleProviders(true)
1608       Вызывает MountData.SetIsErrorNoUnload(true)
1609       Вызывает UE_LOGFMT(LogAssetRegistry, Error, "ActiveMountsLoader found assets under MountPoint present in multiple cooked AssetRegistries. " "Unloading is not yet supported when assets are present in multiple registries. " "Assets from this MountPoint will no longer be unloadable. " "MountPoint: '{MountPoint}', AssetRegistryFile1: '{AssetRegistryFile1}', AssetRegistryFile2: '{AssetRegistryFile2}'.", *FString(MountData.GetMountPoint()->GetLongPackageName()), *FString(MountData.GetAssetProvider()->GetFilePath()), *FString(AssetProvider.GetFilePath()))
1618     Переходит к следующей итерации — continue;
1620   Вызывает MountData.SetAssetProvider(&AssetProvider)
1624   Объявляет — SIZE_T NumSlashes = Algo::Count(MountPoint->GetLongPackageName(), '/');
1625   Если (NumSlashes > 2)
1627     Вызывает MountData.SetIsMultiSegmentName(true)
1632 Перебор — for (const TPair<FStringView, TRefCountPtr<IMountPoint>>& Pair : UsedMountPoints)
1634   Объявляет — IMountPoint* Parent = Pair.Value.GetReference();
1635   Объявляет — TRefCountPtr<IMountPoint>* Closest = UsedMountPoints.FindClosestValue(Parent->GetLongPackageName());
1636   Если (Closest && Closest->GetReference() != Parent)
1638     Объявляет — IMountPoint* Child = Closest->GetReference();
1641     Объявляет — FMountPointData* ParentData = FindMountPointData(Parent);
1642     Объявляет — FMountPointData* ChildData = FindMountPointData(Child);
1643     Вызывает check(ParentData)
1644     Вызывает check(ChildData)
1645     Если (!ParentData->IsParentOrChild() || !ChildData->IsParentOrChild())
1647       Вызывает ParentData->SetIsParentOrChild(true)
1648       Вызывает ParentData->SetIsErrorNoUnload(true)
1649       Вызывает ChildData->SetIsParentOrChild(true)
1650       Вызывает ChildData->SetIsErrorNoUnload(true)
1651       Вызывает UE_LOGFMT(LogAssetRegistry, Warning, "ActiveMountsLoader found assets in cooked AssetRegistry that use a parent and child MountPoint. " "We do not yet efficiently support unloading and reloading assets when parent and child mount points are present, so we are disabling unload of any assets in these mountpoints. " "AssetRegistryFile: '{AssetRegistryFile}', MountPoint1: '{MountPoint1}', MountPoint2: '{MountPoint2}'.", *FString(AssetProvider.GetFilePath()), *FString(Parent->GetLongPackageName()), *FString(Child->GetLongPackageName()))
```

<a id="sym-1174272"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ParseInitialState::__anon10ceafb40202

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1532 · function

```
UE::AssetRegistry::Impl::FActiveMountsLoader::ParseInitialState::__anon10ceafb40202(FName PathName)
```

Лямбда AST · строки 1532–1586

```
1531 Захват лямбды — [&PathStr, &UsedMountPoints, &UnmountedRoots, &AssetProvider, &PluginManager]
1533 Вызывает PathStr.Reset()
1534 Операция — PathStr << PathName
1535 Если (PathStr.Len() > 0 && !FStringView(PathStr).EndsWith('/'))
1537   Операция — PathStr << '/'
1539 Объявляет — FStringView MountPointRoot = FPackageName::SplitPackageNameRoot(PathStr, nullptr, FPackageName::EPathFormatFlags::MountPointSlashes);
1541 Если (MountPointRoot.IsEmpty())
1544   Вызывает UE_LOGFMT(LogAssetRegistry, Warning, "ActiveMountsLoader found an invalid path in a cooked AssetRegistry. AssetRegistry data for assets in this path will always remain loaded. " "AssetRegistryFile: '{AssetRegistryFile}', Path: '{Path}'.", *FString(AssetProvider.GetFilePath()), *PathStr)
1548   Завершает вызов без значения
1550 Объявляет — TRefCountPtr<IMountPoint>* MountPointPtr = UsedMountPoints.FindClosestValue(PathStr);
1551 Если (!MountPointPtr)
1553   Объявляет — TRefCountPtr<IMountPoint> MountPoint = FPackageName::FindMountPointByChildLongPackageName(PathStr);
1555   Если (!MountPoint)
1559     Объявляет — FStringView PluginName = MountPointRoot.Mid(1, MountPointRoot.Len() - 2);
1560     Объявляет — TSharedPtr<IPlugin> Plugin = PluginManager.FindPlugin(PluginName);
1561     Если (Plugin)
1563       Записывает в MountPoint значение FPackageName::FindOrAddMountPoint(MountPointRoot, Plugin->GetContentDir())
1567   Если (MountPoint)
1569     Записывает в UsedMountPoints.FindOrAdd(MountPoint->GetLongPackageName()) значение MoveTemp(MountPoint)
1571   Иначе
1573     Если (!UnmountedRoots.FindByHash(GetTypeHash(MountPointRoot), MountPointRoot))
1575       Если (!AssetProvider.HasMissingMountPoints())
1577         Вызывает UE_LOGFMT(LogAssetRegistry, Warning, "ActiveMountsLoader found paths in an unrecognized mountpoint in a cooked AssetRegistry. AssetRegistry data for assets in this path will always remain loaded. " "AssetRegistryFile: '{AssetRegistryFile}', Path: '{Path}'.", *FString(AssetProvider.GetFilePath()), *PathStr)
1582       Вызывает UnmountedRoots.Add(FString(MountPointRoot))
```

<a id="sym-1174273"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::FindOrAddMountPointData

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1663 · function

```
FMountPointData & UE::AssetRegistry::Impl::FActiveMountsLoader::FindOrAddMountPointData(UE::PackageName::IMountPoint * MountPoint,EMountState InitialState)
```

Границы Ctags · строки 1663–1680

```
1666 Объявляет — using namespace UE::PackageName;
1670 Вызывает check(MountPoint != nullptr)
1672 Объявляет — FMountPointData* MountPointData = MountPoints.FindByHash(GetTypeHash(MountPoint), MountPoint);
1673 Если (MountPointData)
1675   Возвращает *MountPointData
1678 Объявляет — FSetElementId Id = MountPoints.Add(FMountPointData(TRefCountPtr<IMountPoint>(MountPoint), InitialState));
1679 Возвращает MountPoints[Id]
```

<a id="sym-1174274"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::FindMountPointData

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1682 · function

```
FMountPointData * UE::AssetRegistry::Impl::FActiveMountsLoader::FindMountPointData(UE::PackageName::IMountPoint * MountPoint)
```

AST · строки 1682–1685

```
1684 Возвращает MountPoints.FindByHash(GetTypeHash(MountPoint), MountPoint)
```

<a id="sym-1174275"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::NotifyMountPointLoadComplete

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1687 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::NotifyMountPointLoadComplete(FActiveMountEvents & EventContext,const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint,bool bCanceled)
```

AST с фрагментами · строки 1687–1715

```
1690 Объявляет — TArray<TRefCountPtr<FMountLoadEventSubscriber>> Subscribers;
1691 Если (LoadSubscribers.RemoveAndCopyValue(MountPoint, Subscribers))
1693   Перебор — for (TRefCountPtr<FMountLoadEventSubscriber>& Subscriber : Subscribers)
1695     Вызывает check(Subscriber)
1696     Если (Subscriber->RemainingCount <= 0 || !Subscriber->bIsLoadSubscriber)
1698       Вызывает ensureMsgf(false, TEXT("ActiveMounts found an invalid MountLoadEventSubscriber registered in LoadSubscribers. ") TEXT("We will not send the notification and this may cause a softlock. ") TEXT("MountPoint = %s, RemainingCount = %d, bIsLoadSubscriber = %s, bWasCanceled = %s"), *FString(MountPoint->GetLongPackageName()), Subscriber->RemainingCount, *::LexToString(Subscriber->bIsLoadSubscriber), *::LexToString(Subscriber->bWasCanceled))
1704       Переходит к следующей итерации — continue;
1706     Обновляет Subscriber->bWasCanceled операцией |= с bCanceled
1707     Операция — Subscriber->RemainingCount--
1708     Если (Subscriber->RemainingCount == 0)
1710       Вызывает EventContext.AddCompletion(MoveTemp(Subscriber->OnComplete), Subscriber->bWasCanceled)
1713   Вызывает ConditionalShrinkUsuallyEmptyContainer(LoadSubscribers)
```

<a id="sym-1174276"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::NotifyMountPointUnloadComplete

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1717 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::NotifyMountPointUnloadComplete(FActiveMountEvents & EventContext,const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint,bool bCanceled)
```

AST с фрагментами · строки 1717–1745

```
1720 Объявляет — TArray<TRefCountPtr<FMountLoadEventSubscriber>> Subscribers;
1721 Если (UnloadSubscribers.RemoveAndCopyValue(MountPoint, Subscribers))
1723   Перебор — for (TRefCountPtr<FMountLoadEventSubscriber>& Subscriber : Subscribers)
1725     Вызывает check(Subscriber)
1726     Если (Subscriber->RemainingCount <= 0 || Subscriber->bIsLoadSubscriber)
1728       Вызывает ensureMsgf(false, TEXT("ActiveMounts found an invalid MountLoadEventSubscriber registered in UnloadSubscribers. ") TEXT("We will not send the notification and this may cause a softlock. ") TEXT("MountPoint = %s, RemainingCount = %d, bIsLoadSubscriber = %s, bWasCanceled = %s"), *FString(MountPoint->GetLongPackageName()), Subscriber->RemainingCount, *::LexToString(Subscriber->bIsLoadSubscriber), *::LexToString(Subscriber->bWasCanceled))
1734       Переходит к следующей итерации — continue;
1736     Обновляет Subscriber->bWasCanceled операцией |= с bCanceled
1737     Операция — Subscriber->RemainingCount--
1738     Если (Subscriber->RemainingCount == 0)
1740       Вызывает EventContext.AddCompletion(MoveTemp(Subscriber->OnComplete), Subscriber->bWasCanceled)
1743   Вызывает ConditionalShrinkUsuallyEmptyContainer(UnloadSubscribers)
```

<a id="sym-1174277"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ConditionalNotifyIdle

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1747 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ConditionalNotifyIdle(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext)
```

AST · строки 1747–1762

```
1749 Если (OnIdleSubscribers.IsEmpty())
1751   Завершает вызов без значения
1753 Если (IsInProgress(UARI))
1755   Завершает вызов без значения
1757 Перебор — for (TFunction<void()>& OnIdle : OnIdleSubscribers)
1759   Вызывает EventContext.AddIdle(MoveTemp(OnIdle))
1761 Вызывает OnIdleSubscribers.Empty()
```

<a id="sym-1174278"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointLoad

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1764 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointLoad(UAssetRegistryImpl & UARI,FMountPointData * MountPointData)
```

AST · строки 1764–1781

```
1767 Вызывает check(MountPointData && MountPointData->GetAssetProvider())
1768 Объявляет — FAssetProvider* AssetProvider = MountPointData->GetAssetProvider();
1769 Операция — AssetProvider->GetLoadRefCountPtr()++
1770 Объявляет — UE::Tasks::FTask& LoadTask = AssetProvider->GetLoadTask();
1771 Если (LoadTask.IsValid())
1774   Завершает вызов без значения
1777 Записывает в LoadTask значение UE::Tasks::Launch(TEXT("ActiveMountsLoad"), [&UARI, this, AssetProvider]() { RunAssetProviderLoadTask(UARI, *AssetProvider); })
```

<a id="sym-1174279"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointLoad::__anon10ceafb40302

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1778 · function

```
UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointLoad::__anon10ceafb40302()
```

Лямбда AST · строки 1778–1780

```
1777 Захват лямбды — [&UARI, this, AssetProvider]
1779 Вызывает RunAssetProviderLoadTask(UARI, *AssetProvider)
```

<a id="sym-1174280"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ReleaseMountPointLoad

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1783 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ReleaseMountPointLoad(UAssetRegistryImpl & UARI,FMountPointData * MountPointData)
```

AST · строки 1783–1790

```
1786 Вызывает check(MountPointData && MountPointData->GetAssetProvider())
1787 Операция — MountPointData->GetAssetProvider()->GetLoadRefCountPtr()--
```

<a id="sym-1174281"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1792 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointUnload(UAssetRegistryImpl & UARI,FMountPointData * MountPointData)
```

AST · строки 1792–1806

```
1795 Вызывает check(MountPointData && MountPointData->GetAssetProvider())
1796 Операция — MountPointUnloadRefCount++
1797 Если (UnloadTask.IsValid())
1800   Завершает вызов без значения
1802 Записывает в UnloadTask значение UE::Tasks::Launch(TEXT("ActiveMountsUnload"), [&UARI, this]() { RunMountPointUnloadTask(UARI); })
```

<a id="sym-1174282"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointUnload::__anon10ceafb40402

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1803 · function

```
UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointUnload::__anon10ceafb40402()
```

Лямбда AST · строки 1803–1805

```
1802 Захват лямбды — [&UARI, this]
1804 Вызывает RunMountPointUnloadTask(UARI)
```

<a id="sym-1174283"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ReleaseMountPointUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1808 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ReleaseMountPointUnload(UAssetRegistryImpl & UARI,FMountPointData * MountPointData)
```

AST · строки 1808–1815

```
1811 Вызывает check(MountPointData)
1812 Операция — MountPointUnloadRefCount--
```

<a id="sym-1174284"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1817 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask(UAssetRegistryImpl & UARI,FAssetProvider & AssetProvider)
```

AST с фрагментами · строки 1817–2092

```
1819 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
1820 Объявляет — FActiveMountEvents OnIdleEvents;
1821 Операция — ON_SCOPE_EXIT { OnIdleEvents.Broadcast(); }
1826 Объявляет — auto MarkAsyncThreadComplete = [this, &AssetProvider, &UARI, &OnIdleEvents]() { // Caller must call only while within the ActiveMounts critical section, to avoid a softlock race // where the main thread sees that the AsyncTask still exists and does not schedule another one, // but the AsyncTask is shutting down and does not plan to check for further work to do. AssetProvider.GetLoadTask() = UE::Tasks::FTask(); ConditionalNotifyIdle(UARI, OnIdleEvents); };
1838 Цикл — for (int32 NumIterations = 0; /* Loop is terminated by break statements inside a lock */; ++NumIterations)
1840   Объявляет — FString StateFilePath;
1841   Объявляет — TArray<TRefCountPtr<UE::PackageName::IMountPoint>> MountPointsToLoad;
1842   Объявляет — bool bHasMultiSegmentPath = false;
1844   Объявляет — FActiveMountsLoader* pNewThis = UARI.ActiveMountsLoader.LockIfEnabled();
1848   Вызывает check(pNewThis)
1849   Операция — ON_SCOPE_EXIT { UARI.ActiveMountsLoader.Unlock(); }
1855   Если (bShutdown || AssetProvider.IsShutdown())
1857     Вызывает MarkAsyncThreadComplete()
1858     Завершает вызов без значения
1862   Если (AssetProvider.GetLoadRefCountPtr() == 0)
1864     Вызывает MarkAsyncThreadComplete()
1865     Завершает вызов без значения
1870   Если (NumIterations > 0)
1872     Записывает в AssetProvider.GetLoadTask() значение UE::Tasks::Launch(TEXT("ActiveMountsLoad"), [&UARI, this, AssetProvider=&AssetProvider]() { RunAssetProviderLoadTask(UARI, *AssetProvider); })
1877     Завершает вызов без значения
1880   Записывает в StateFilePath значение AssetProvider.GetFilePath()
1886   Объявляет — constexpr uint32 BufferSize = 10 * 1024 * 1024;
1887   Объявляет — TUniquePtr<FArchive> FileArchive = OpenReadStateFileArchive(StateFilePath, BufferSize);
1888   Объявляет — FixedTagPrivate::FWeakStorePtr Store;
1892   Объявляет — FActiveMountsLoader* pNewThis = UARI.ActiveMountsLoader.LockIfEnabled();
1894   Вызывает check(pNewThis)
1895   Операция — ON_SCOPE_EXIT { UARI.ActiveMountsLoader.Unlock(); }
1901   Если (bShutdown || AssetProvider.IsShutdown())
1903     Вызывает MarkAsyncThreadComplete()
1904     Завершает вызов без значения
1908   Если (AssetProvider.GetLoadRefCountPtr() == 0)
1910     Вызывает MarkAsyncThreadComplete()
1911     Завершает вызов без значения
1914   Вызывает MountPointsToLoad.Reserve(AssetProvider.GetLoadRefCountPtr())
1915   Перебор — for (FMountPointData& MountData : MountPoints)
1917     Если (MountData.GetCurrentState() == EMountState::Loading && MountData.GetAssetProvider() == &AssetProvider)
1920       Вызывает MountPointsToLoad.Add(MountData.GetMountPoint())
1921       Обновляет bHasMultiSegmentPath операцией |= с MountData.IsMultiSegmentName()
1924   Если (MountPointsToLoad.Num() == 0)
1928     Вызывает UE_LOGFMT(LogAssetRegistry, Error, "ActiveMounts: Some MountPoint left the loading state without dropping its refcount on the AssetProvider. " "AssetRegistryFile: {AssetRegistryFile}.", *StateFilePath)
1932     Вызывает MarkAsyncThreadComplete()
1933     Завершает вызов без значения
1935   Записывает в Store значение AssetProvider.GetStore()
1939   Объявляет — TFunction<bool(FName PackageName)> KeepFunction;
1940   Объявляет — TDirectoryTree<bool> KeepTree;
1941   Объявляет — TSet<FString> KeepSet;
1942   Если (!bHasMultiSegmentPath)
1944     Перебор — for (TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : MountPointsToLoad)
1946       Вызывает KeepSet.Add(FString(MountPoint->GetLongPackageName()))
1948     Записывает в KeepFunction значение [&KeepSet](FName PackageName) -> bool { TStringBuilder<256> PathStr(InPlace, PackageName); // We have put MountPoint with slashes - /MountPoint/ - in our set, so get slashes for lookup. FStringView MountPointRoot = FPackageName::SplitPackageNameRoot(PathStr, nullptr, FPackageName::EPathFormatFlags::MountPointSlashes); if (MountPointRoot.IsEmpty()) { // We never unload these (we log an error during initial parsing that we keep them loaded) // so we do not need to reload them now. return false; } return KeepSet.ContainsByHash(GetTypeHash(MountPointRoot), MountPointRoot); }
1963   Иначе
1968     Перебор — for (TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : MountPointsToLoad)
1970       Записывает в KeepTree.FindOrAdd(MountPoint->GetLongPackageName()) значение true
1972     Записывает в KeepFunction значение [&KeepTree](FName PackageName) -> bool { TStringBuilder<256> PathStr(InPlace, PackageName); FStringView ParentDir = FPathViews::GetPath(PathStr); if (ParentDir.IsEmpty()) { // We never unload these (we log an error during initial parsing that we keep them loaded) // so we do not need to reload them now. return false; } return KeepTree.ContainsPathOrParent(ParentDir); }
1986   Объявляет — bool bLoadSuccessful = false;
1987   Объявляет — FAssetRegistryState StateToAppend;
1988   Объявляет — FAssetRegistryLoadOptions LoadOptions = UE::AssetRegistry::Premade::GetLoadOptions();
1989   Вызывает check(LoadOptions.bMountPointsRequireSeparateAllocationBlocks == true)
1990   Записывает в LoadOptions.ShouldKeepPackage значение MoveTemp(KeepFunction)
1991   Записывает в LoadOptions.Store значение MoveTemp(Store)
1992   Объявляет — FAssetRegistryLoadResults LoadResults;
1994   Если (FileArchive)
1996     Записывает в bLoadSuccessful значение StateToAppend.Load(*FileArchive, LoadOptions, LoadResults)
1999   Если (bLoadSuccessful)
2001     Объявляет — FEventContext AREventContext;
2003     Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(UARI.InterfaceLock);
2008     Вызывает UARI.GuardedData.ConsumeState(AREventContext, MoveTemp(StateToAppend), /*bEmitAssetEvents*/ true)
2010     Вызывает UARI.Broadcast(AREventContext)
2014   Объявляет — FActiveMountEvents EventContext;
2016   Объявляет — FActiveMountsLoader* pNewThis = UARI.ActiveMountsLoader.LockIfEnabled();
2018   Вызывает check(pNewThis)
2019   Операция — ON_SCOPE_EXIT { UARI.ActiveMountsLoader.Unlock(); }
2025   Если (bShutdown || AssetProvider.IsShutdown())
2027     Вызывает MarkAsyncThreadComplete()
2028     Завершает вызов без значения
2031   Если (bLoadSuccessful)
2035     Вызывает AssetProvider.SetStore(LoadResults.Store)
2037   Иначе
2039     Вызывает UE_LOGFMT(LogAssetRegistry, Error, "ActiveMounts: Failed to reload AssetRegistry data from a cooked AssetRegistry after some of its mountpoints were unloaded and then reloaded. " "The assets will be missing from the AssetRegistry, for all of the MountPoints in the cooked AssetRegistry that were previously unloaded. " "AssetRegistryFile: '{AssetRegistryFile}', example missing MountPoint: '{MountPoint}'.", *StateFilePath, *FString(MountPointsToLoad[0]->GetLongPackageName()))
2046   Вызывает UE_LOGFMT(LogAssetRegistry, Log, "ActiveMountsLoading reloaded AssetRegistry data for {NumMountPoints} MountPoints.", MountPointsToLoad.Num())
2049   Перебор — for (TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : MountPointsToLoad)
2054     Объявляет — FMountPointData* MountData = MountPoints.FindByHash(GetTypeHash(MountPoint), MountPoint);
2055     Если (!MountData || MountData->GetAssetProvider() == nullptr)
2058       Переходит к следующей итерации — continue;
2061     Если (MountData->GetCurrentState() != EMountState::Loading)
2063       Вызывает UE_LOGFMT(LogAssetRegistry, Error, "ActiveMounts: Failed to reload AssetRegistry data for mountpoint because the mountpoint unexpectedly changed loading state while we were loading it. " "The assets in the MountPoint might now be be missing from the AssetRegistry. " "AssetRegistryFile: '{StateFilePath}', MountPoint: '{MountPoint}', CurrentState: '{CurrentState}.'", *StateFilePath, *FString(MountPoint->GetLongPackageName()), int(MountData->GetCurrentState()))
2068       Переходит к следующей итерации — continue;
2073     Вызывает MountData->SetCurrentState(EMountState::Loaded)
2074     Вызывает ReleaseMountPointLoad(UARI, MountData)
2075     Вызывает NotifyMountPointLoadComplete(EventContext, MountPoint, false /* bCanceled */)
2080     Если (MountData->GetTargetState() != EMountState::Loaded)
2083       Вызывает check(MountData->GetTargetState() == EMountState::Unloaded)
2084       Вызывает MountData->SetCurrentState(EMountState::Unloading)
2085       Вызывает check(MountData->GetAssetProvider())
2086       Вызывает AddRefMountPointUnload(UARI, MountData)
2090   Вызывает EventContext.Broadcast()
```

<a id="sym-1174285"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask::__anon10ceafb40502

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1827 · function

```
UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask::__anon10ceafb40502()
```

Лямбда AST · строки 1827–1833

```
1826 Захват лямбды — [this, &AssetProvider, &UARI, &OnIdleEvents]
1831 Записывает в AssetProvider.GetLoadTask() значение UE::Tasks::FTask()
1832 Вызывает ConditionalNotifyIdle(UARI, OnIdleEvents)
```

<a id="sym-1174286"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask::__anon10ceafb40602

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1873 · function

```
UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask::__anon10ceafb40602()
```

Лямбда AST · строки 1873–1875

```
1872 Захват лямбды — [&UARI, this, AssetProvider=&AssetProvider]
1874 Вызывает RunAssetProviderLoadTask(UARI, *AssetProvider)
```

<a id="sym-1174287"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask::__anon10ceafb40702

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1949 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask::__anon10ceafb40702(FName PackageName)
```

Лямбда AST · строки 1949–1961

```
1948 Захват лямбды — [&KeepSet]
1950 Объявляет — TStringBuilder<256> PathStr(InPlace, PackageName);
1952 Объявляет — FStringView MountPointRoot = FPackageName::SplitPackageNameRoot(PathStr, nullptr, FPackageName::EPathFormatFlags::MountPointSlashes);
1954 Если (MountPointRoot.IsEmpty())
1958   Возвращает false
1960 Возвращает KeepSet.ContainsByHash(GetTypeHash(MountPointRoot), MountPointRoot)
```

<a id="sym-1174288"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask::__anon10ceafb40802

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 1973 · function

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask::__anon10ceafb40802(FName PackageName)
```

Лямбда AST · строки 1973–1983

```
1972 Захват лямбды — [&KeepTree]
1974 Объявляет — TStringBuilder<256> PathStr(InPlace, PackageName);
1975 Объявляет — FStringView ParentDir = FPathViews::GetPath(PathStr);
1976 Если (ParentDir.IsEmpty())
1980   Возвращает false
1982 Возвращает KeepTree.ContainsPathOrParent(ParentDir)
```

<a id="sym-1174289"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunMountPointUnloadTask

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 2094 · function

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::RunMountPointUnloadTask(UAssetRegistryImpl & UARI)
```

AST с фрагментами · строки 2094–2244

```
2096 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
2097 Объявляет — FActiveMountEvents OnIdleEvents;
2098 Операция — ON_SCOPE_EXIT { OnIdleEvents.Broadcast(); }
2103 Объявляет — auto MarkAsyncThreadComplete = [this, &UARI, &OnIdleEvents]() { // Caller must call only while within the ActiveMounts critical section, to avoid a softlock race // where the main thread sees that the AsyncTask still exists and does not schedule another one, // but the AsyncTask is shutting down and does not plan to check for further work to do. UnloadTask = UE::Tasks::FTask(); ConditionalNotifyIdle(UARI, OnIdleEvents); };
2115 Цикл — for (int32 NumIterations = 0; /* Loop is terminated by break statements inside a lock */ ; ++NumIterations)
2117   Объявляет — TArray<TRefCountPtr<UE::PackageName::IMountPoint>> MountPointsToUnload;
2119   Объявляет — FActiveMountsLoader* pNewThis = UARI.ActiveMountsLoader.LockIfEnabled();
2123   Вызывает check(pNewThis)
2124   Операция — ON_SCOPE_EXIT { UARI.ActiveMountsLoader.Unlock(); }
2130   Если (bShutdown)
2132     Вызывает MarkAsyncThreadComplete()
2133     Завершает вызов без значения
2137   Если (MountPointUnloadRefCount == 0)
2139     Вызывает MarkAsyncThreadComplete()
2140     Завершает вызов без значения
2145   Если (NumIterations > 0)
2147     Записывает в UnloadTask значение UE::Tasks::Launch(TEXT("ActiveMountsUnload"), [&UARI, this]() { RunMountPointUnloadTask(UARI); })
2152     Завершает вызов без значения
2155   Вызывает MountPointsToUnload.Reserve(MountPointUnloadRefCount)
2156   Перебор — for (FMountPointData& MountData : MountPoints)
2158     Если (MountData.GetCurrentState() == EMountState::Unloading && MountData.GetAssetProvider() != nullptr)
2161       Вызывает MountPointsToUnload.Add(MountData.GetMountPoint())
2164   Если (MountPointsToUnload.Num() == 0)
2168     Вызывает UE_LOGFMT(LogAssetRegistry, Error, "ActiveMounts: Some MountPoint left the unloading state without dropping its MountPointUnloadRefCount.")
2170     Вызывает MarkAsyncThreadComplete()
2171     Завершает вызов без значения
2176   Объявляет — FEventContext AREventContext;
2178   Объявляет — UE::AssetRegistry::FInterfaceWriteScopeLock InterfaceScopeLock(UARI.InterfaceLock);
2179   Вызывает UARI.GuardedData.UnloadMountPoints(AREventContext, MountPointsToUnload)
2181   Вызывает UARI.Broadcast(AREventContext)
2184   Объявляет — FActiveMountEvents EventContext;
2186   Объявляет — FActiveMountsLoader* pNewThis = UARI.ActiveMountsLoader.LockIfEnabled();
2188   Вызывает check(pNewThis)
2189   Операция — ON_SCOPE_EXIT { UARI.ActiveMountsLoader.Unlock(); }
2195   Если (bShutdown)
2197     Вызывает MarkAsyncThreadComplete()
2198     Завершает вызов без значения
2201   Вызывает UE_LOGFMT(LogAssetRegistry, Log, "ActiveMountsLoading unloaded AssetRegistry data for {NumMountPoints} MountPoints.", MountPointsToUnload.Num())
2204   Перебор — for (TRefCountPtr<UE::PackageName::IMountPoint>& MountPoint : MountPointsToUnload)
2209     Объявляет — FMountPointData* MountData = MountPoints.FindByHash(GetTypeHash(MountPoint), MountPoint);
2210     Если (!MountData || MountData->GetAssetProvider() == nullptr)
2213       Переходит к следующей итерации — continue;
2215     Если (MountData->GetCurrentState() != EMountState::Unloading)
2217       Вызывает UE_LOGFMT(LogAssetRegistry, Error, "ActiveMounts: Failed to unload AssetRegistry data for mountpoint because the mountpoint unexpectedly changed unloading state while we were unloading it. " "The assets in the MountPoint might now be be missing from the AssetRegistry. " "MountPoint: '{MountPoint}', CurrentState: '{CurrentState}'.", *FString(MountPoint->GetLongPackageName()), int(MountData->GetCurrentState()))
2222       Переходит к следующей итерации — continue;
2225     Вызывает MountData->SetCurrentState(EMountState::Unloaded)
2226     Вызывает ReleaseMountPointUnload(UARI, MountData)
2227     Вызывает NotifyMountPointUnloadComplete(EventContext, MountPoint, false /* bCanceled */)
2232     Если (MountData->GetTargetState() != EMountState::Unloaded)
2235       Вызывает check(MountData->GetTargetState() == EMountState::Loaded)
2236       Вызывает MountData->SetCurrentState(EMountState::Loading)
2237       Вызывает check(MountData->GetAssetProvider())
2238       Вызывает AddRefMountPointLoad(UARI, MountData)
2242   Вызывает EventContext.Broadcast()
```

<a id="sym-1174290"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunMountPointUnloadTask::__anon10ceafb40902

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 2104 · function

```
UE::AssetRegistry::Impl::FActiveMountsLoader::RunMountPointUnloadTask::__anon10ceafb40902()
```

Лямбда AST · строки 2104–2110

```
2103 Захват лямбды — [this, &UARI, &OnIdleEvents]
2108 Записывает в UnloadTask значение UE::Tasks::FTask()
2109 Вызывает ConditionalNotifyIdle(UARI, OnIdleEvents)
```

<a id="sym-1174291"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunMountPointUnloadTask::__anon10ceafb40a02

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.cpp, строка 2148 · function

```
UE::AssetRegistry::Impl::FActiveMountsLoader::RunMountPointUnloadTask::__anon10ceafb40a02()
```

Лямбда AST · строки 2148–2150

```
2147 Захват лямбды — [&UARI, this]
2149 Вызывает RunMountPointUnloadTask(UARI)
```

<a id="sym-1174292"></a>

## UE::AssetRegistry::Impl::FAssetProvider::FAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 40 · prototype

```
UE::AssetRegistry::Impl::FAssetProvider::FAssetProvider(FStringView InFilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174214)

<a id="sym-1174293"></a>

## UE::AssetRegistry::Impl::FAssetProvider::GetFilePath

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 43 · prototype

```
FStringView UE::AssetRegistry::Impl::FAssetProvider::GetFilePath() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174215)

Комментарий исходника

```
Return this provider's AssetRegistry.bin filepath that can be deserialized from disk to load the AssetDatas.
```

<a id="sym-1174294"></a>

## UE::AssetRegistry::Impl::FAssetProvider::IsInitialProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 49 · prototype

```
bool UE::AssetRegistry::Impl::FAssetProvider::IsInitialProvider() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174216)

Комментарий исходника

```
Report whether this provider is global AssetRegistry's premade AssetRegistry. That AssetRegistry is notable
because it is the first and the largest, and we have special handling to manage it performantly. It can not be
unregistered.
```

<a id="sym-1174295"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetIsInitialProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 50 · prototype

```
void UE::AssetRegistry::Impl::FAssetProvider::SetIsInitialProvider(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174217)

<a id="sym-1174296"></a>

## UE::AssetRegistry::Impl::FAssetProvider::GetStore

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 60 · prototype

```
const FixedTagPrivate::FWeakStorePtr & UE::AssetRegistry::Impl::FAssetProvider::GetStore() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174218)

Комментарий исходника

```
Return a weak pointer to the opaque FixedTagPrivate::FStore that was created or referenced by
FAssetRegistryState::Load when this provider was last deserialized from disk. FStore holds deduplicated
FAssetData.TagsAndValues data for all AssetDatas in the AssetRegistryState. We record this FStore and pass it
into the FAssetRegistryState::Load when we reload, which then reuses it rather than creating a new one. Other
than passing it into FAssetRegistryState::Load, we do not interpret it. The pointer is weak and will be
set to null if all AssetDatas using it are dismounted, in which case it will be recreated during Load.
```

<a id="sym-1174297"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetStore

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 61 · prototype

```
void UE::AssetRegistry::Impl::FAssetProvider::SetStore(FixedTagPrivate::FWeakStorePtr InStore)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174219)

<a id="sym-1174298"></a>

## UE::AssetRegistry::Impl::FAssetProvider::GetLoadRefCountPtr

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 67 · prototype

```
uint32 & UE::AssetRegistry::Impl::FAssetProvider::GetLoadRefCountPtr()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174220)

Комментарий исходника

```
A count of how many FMountPoints have been requested to reload and not yet reloaded. Used to manage the
async task that loads them. This value contractually equals the number of FMountPointDatas associated with this
AssetProvider that are in the loading state.
```

<a id="sym-1174299"></a>

## UE::AssetRegistry::Impl::FAssetProvider::GetLoadTask

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 72 · prototype

```
UE::Tasks::FTask & UE::AssetRegistry::Impl::FAssetProvider::GetLoadTask()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174221)

Комментарий исходника

```
Return a mutable reference to the LoadTask; we create it on demand if not yet created and it will keep running
until it finds no more work to do and exits. When the task exits it clears this reference to itself.
```

<a id="sym-1174300"></a>

## UE::AssetRegistry::Impl::FAssetProvider::IsShutdown

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 79 · prototype

```
bool UE::AssetRegistry::Impl::FAssetProvider::IsShutdown() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174222)

Комментарий исходника

```
Whether this AssetProvider is shutting down, which happens when it is unregistered by the game project
to save on memory, or when the ActiveMountsLoader is shutting down. This field is used to block new activity while
we wait for async tasks to shutdown.
```

<a id="sym-1174301"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetIsShutdown

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 80 · prototype

```
void UE::AssetRegistry::Impl::FAssetProvider::SetIsShutdown(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174223)

<a id="sym-1174302"></a>

## UE::AssetRegistry::Impl::FAssetProvider::HasMissingMountPoints

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 86 · prototype

```
bool UE::AssetRegistry::Impl::FAssetProvider::HasMissingMountPoints() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174224)

Комментарий исходника

```
Information discovered during parsing of this provider's AssetRegistryState: true if there are
AssetDatas in this provider for which we could not find the FPackageName::IMountPoint and therefore cannot
unload/reload.
```

<a id="sym-1174303"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetHasMissingMountPoints

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 87 · prototype

```
void UE::AssetRegistry::Impl::FAssetProvider::SetHasMissingMountPoints(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174225)

<a id="sym-1174304"></a>

## UE::AssetRegistry::Impl::FAssetProvider::IsErrorNoUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 92 · prototype

```
bool UE::AssetRegistry::Impl::FAssetProvider::IsErrorNoUnload() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174226)

Комментарий исходника

```
Whether this AssetProvider encountered an error on load of its AssetRegistryState and therefore we
should not unload AssetDatas in any of its MountPoints.
```

<a id="sym-1174305"></a>

## UE::AssetRegistry::Impl::FAssetProvider::SetIsErrorNoUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 93 · prototype

```
void UE::AssetRegistry::Impl::FAssetProvider::SetIsErrorNoUnload(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174227)

<a id="sym-1174306"></a>

## UE::AssetRegistry::Impl::FAssetProviderSetKey::FAssetProviderSetKey

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 114 · prototype

```
UE::AssetRegistry::Impl::FAssetProviderSetKey::FAssetProviderSetKey(TUniquePtr<FAssetProvider> && InAssetProvider)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174228)

<a id="sym-1174307"></a>

## UE::AssetRegistry::Impl::FAssetProviderSetKey::operator ==

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 116 · prototype

```
bool UE::AssetRegistry::Impl::FAssetProviderSetKey::operator ==(const FAssetProviderSetKey & Other) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174229)

<a id="sym-1174308"></a>

## UE::AssetRegistry::Impl::FAssetProviderSetKey::operator ==

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 117 · prototype

```
bool UE::AssetRegistry::Impl::FAssetProviderSetKey::operator ==(FStringView OtherProviderFilePath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174230)

<a id="sym-1174309"></a>

## UE::AssetRegistry::Impl::FAssetProviderSetKey::GetAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 119 · prototype

```
FAssetProvider & UE::AssetRegistry::Impl::FAssetProviderSetKey::GetAssetProvider() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174231)

<a id="sym-1174310"></a>

## UE::AssetRegistry::Impl::GetTypeHash

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 124 · prototype

```
uint32 UE::AssetRegistry::Impl::GetTypeHash(const FAssetProviderSetKey & Key)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174232)

<a id="sym-1174311"></a>

## UE::AssetRegistry::Impl::FMountPointData::FMountPointData

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 134 · prototype

```
UE::AssetRegistry::Impl::FMountPointData::FMountPointData(TRefCountPtr<UE::PackageName::IMountPoint> InMountPoint,EMountState InInitialState)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174233)

<a id="sym-1174312"></a>

## UE::AssetRegistry::Impl::FMountPointData::operator ==

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 136 · prototype

```
bool UE::AssetRegistry::Impl::FMountPointData::operator ==(const FMountPointData & Other) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174234)

<a id="sym-1174313"></a>

## UE::AssetRegistry::Impl::FMountPointData::operator ==

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 137 · prototype

```
bool UE::AssetRegistry::Impl::FMountPointData::operator ==(UE::PackageName::IMountPoint * MountPoint) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174235)

<a id="sym-1174314"></a>

## UE::AssetRegistry::Impl::FMountPointData::GetMountPoint

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 139 · prototype

```
const TRefCountPtr<UE::PackageName::IMountPoint> & UE::AssetRegistry::Impl::FMountPointData::GetMountPoint() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174237)

<a id="sym-1174315"></a>

## UE::AssetRegistry::Impl::FMountPointData::GetAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 140 · prototype

```
FAssetProvider * UE::AssetRegistry::Impl::FMountPointData::GetAssetProvider() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174238)

<a id="sym-1174316"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 141 · prototype

```
void UE::AssetRegistry::Impl::FMountPointData::SetAssetProvider(FAssetProvider * InAssetProvider)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174239)

<a id="sym-1174317"></a>

## UE::AssetRegistry::Impl::FMountPointData::GetCurrentState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 146 · prototype

```
EMountState UE::AssetRegistry::Impl::FMountPointData::GetCurrentState() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174240)

Комментарий исходника

```
The current state of the MountPoints unload/reload. This only changes when a request changes it into a transition
state or when a completed unload/reload changes it back to a stable state.
```

<a id="sym-1174318"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetCurrentState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 147 · prototype

```
void UE::AssetRegistry::Impl::FMountPointData::SetCurrentState(EMountState InState)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174241)

<a id="sym-1174319"></a>

## UE::AssetRegistry::Impl::FMountPointData::GetTargetState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 152 · prototype

```
EMountState UE::AssetRegistry::Impl::FMountPointData::GetTargetState() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174242)

Комментарий исходника

```
The currently requested unloaded or loaded state of the MountPoint. We track this requested state so that we
can handle new requests that override old requests that are still in progress.
```

<a id="sym-1174320"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetTargetState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 153 · prototype

```
void UE::AssetRegistry::Impl::FMountPointData::SetTargetState(EMountState InState)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174243)

<a id="sym-1174321"></a>

## UE::AssetRegistry::Impl::FMountPointData::IsErrorNoUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 160 · prototype

```
bool UE::AssetRegistry::Impl::FMountPointData::IsErrorNoUnload() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174244)

Комментарий исходника

```
Whether this MountPoint encountered an error on load of (any of) its associated AssetProviders and therefore we
should not unload AssetDatas under it. Notably, being associated with multiple AssetProviders is an error
itself; @see HasMultipleProviders.
```

<a id="sym-1174322"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetIsErrorNoUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 161 · prototype

```
void UE::AssetRegistry::Impl::FMountPointData::SetIsErrorNoUnload(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174245)

<a id="sym-1174323"></a>

## UE::AssetRegistry::Impl::FMountPointData::IsMultiSegmentName

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 166 · prototype

```
bool UE::AssetRegistry::Impl::FMountPointData::IsMultiSegmentName() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174246)

Комментарий исходника

```
Whether this MountPoint has a multisegment IMountPoint->GetLongPackageName(), such as /Game/Weapons/, and so
requires more expensive calculations to determine whether a given AssetData LongPackageName is under it.
```

<a id="sym-1174324"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetIsMultiSegmentName

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 167 · prototype

```
void UE::AssetRegistry::Impl::FMountPointData::SetIsMultiSegmentName(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174247)

<a id="sym-1174325"></a>

## UE::AssetRegistry::Impl::FMountPointData::IsParentOrChild

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 173 · prototype

```
bool UE::AssetRegistry::Impl::FMountPointData::IsParentOrChild() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174248)

Комментарий исходника

```
Whether this MountPoint is a either a child or parent of another existing IMountPoint (e.g. /Game/Weapons/ is
a child of /Game/, and /Game/ is a parent of /Game/Weapons/) and so we don't currently support unload AssetDatas
under it.
```

<a id="sym-1174326"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetIsParentOrChild

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 174 · prototype

```
void UE::AssetRegistry::Impl::FMountPointData::SetIsParentOrChild(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174249)

<a id="sym-1174327"></a>

## UE::AssetRegistry::Impl::FMountPointData::HasMultipleProviders

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 180 · prototype

```
bool UE::AssetRegistry::Impl::FMountPointData::HasMultipleProviders() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174250)

Комментарий исходника

```
Whether AssetDatas under this MountPoint exist in multiple AssetProviders, and therefore we should not unload
AssetDatas under it. We do not currently support MountPoints in multiple AssetProviders because we want to save
memory by avoiding tracking multiple providers.
```

<a id="sym-1174328"></a>

## UE::AssetRegistry::Impl::FMountPointData::SetHasMultipleProviders

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 181 · prototype

```
void UE::AssetRegistry::Impl::FMountPointData::SetHasMultipleProviders(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174251)

<a id="sym-1174329"></a>

## UE::AssetRegistry::Impl::GetTypeHash

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 193 · prototype

```
uint32 UE::AssetRegistry::Impl::GetTypeHash(const FMountPointData & Key)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174236)

<a id="sym-1174330"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::StartShutdown

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 232 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::StartShutdown(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TArray<UE::Tasks::FTask> & OutWaitOnAsync)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174252)

Комментарий исходника

```
Called by FActiveMountsLoaderWrapper::Shutdown. Signals threads to shutdown and reports all EventRefs that
must be waited on for those threads to terminate. Followed by a call to FinishShutdown after waiting.
```

<a id="sym-1174331"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::FinishShutdown

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 238 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::FinishShutdown(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174253)

Комментарий исходника

```
Called by FActiveMountsLoaderWrapper::Shutdown after waiting on EventRefs from StartShutdown. Clears all
internal data, FActiveMountsLoader can now be deleted.
```

<a id="sym-1174332"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::LoadAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 240 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::LoadAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints,TFunction<void (bool bCanceled)> && OnComplete)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174254)

<a id="sym-1174333"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ReloadAllAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 243 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ReloadAllAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void (bool bCanceled)> && OnComplete)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174255)

<a id="sym-1174334"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::UnloadAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 245 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::UnloadAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints,TFunction<void (bool bCanceled)> && OnComplete)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174256)

<a id="sym-1174335"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::UnloadAllUnmountedAsync

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 248 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::UnloadAllUnmountedAsync(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void (bool bCanceled)> && OnComplete)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174257)

<a id="sym-1174336"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::IsLoaded

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 250 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::IsLoaded(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174258)

<a id="sym-1174337"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::IsInProgress

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 252 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::IsInProgress(UAssetRegistryImpl & UARI)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174259)

<a id="sym-1174338"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ReportWhenIdle

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 253 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ReportWhenIdle(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TFunction<void ()> OnIdle)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174260)

<a id="sym-1174339"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::OnActiveMountsInitialize

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 255 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::OnActiveMountsInitialize(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174261)

<a id="sym-1174340"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::TryRegisterAssetProviderAndAppendStateOutsideARLock

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 257 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::TryRegisterAssetProviderAndAppendStateOutsideARLock(UAssetRegistryImpl & UARI,FEventContext & AREventContext,FActiveMountEvents & EventContext,FStringView StateFilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174262)

<a id="sym-1174341"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::TryLoadStateAndRegisterAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 259 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::TryLoadStateAndRegisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock,FPakPlatformFile * PakPlatformFile,FStringView StateFilePath,FAssetRegistryState & OutLoadedState)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174263)

<a id="sym-1174342"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::TryStartUnregisterAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 268 · prototype

```
bool UE::AssetRegistry::Impl::FActiveMountsLoader::TryStartUnregisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TArray<UE::Tasks::FTask> & OutWaitOnAsync,FStringView StateFilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174264)

Комментарий исходника

```
Called by FActiveMountsLoaderWrapper::UnregisterAssetProvider. Signals the AssetProvider's load thread to
shutdown if it exists and reports the EventRefs that must be waited on for it to terminate.
Followed by a call to FinishUnregisterAssetProvider after waiting. Returns false if the AssetProvider does
not exist; FinishUnregisterAssetProvider should not be called in that case.
```

<a id="sym-1174343"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::FinishUnregisterAssetProvider

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 274 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::FinishUnregisterAssetProvider(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FStringView StateFilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174265)

Комментарий исходника

```
Called by FActiveMountsLoaderWrapper::UnregisterAssetProvider after waiting on EventRefs from StartShutdown.
Clears the AssetProvider's data and the data of any MountPoints it owned.
```

<a id="sym-1174344"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderReport

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 277 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderReport(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FAssetProviderInitData & StateInitData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174266)

<a id="sym-1174345"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderOnReadyForRegister

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 279 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderOnReadyForRegister(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,EInitialProviderRegisterReason Reason)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174267)

<a id="sym-1174346"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderConditionalRegister

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 281 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::InitialProviderConditionalRegister(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FAssetRegistryState & AppendedState)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174268)

<a id="sym-1174347"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::OnMountPointsMounted

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 284 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::OnMountPointsMounted(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174269)

<a id="sym-1174348"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::OnMountPointsDismounted

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 286 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::OnMountPointsDismounted(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext,FInterfaceWriteScopeLock & ProofOfWriteLock,TConstArrayView<TRefCountPtr<UE::PackageName::IMountPoint>> InMountPoints)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174270)

<a id="sym-1174349"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ParseInitialState

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 295 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ParseInitialState(FAssetProvider & AssetProvider,const FAssetRegistryState & State)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174271)

Комментарий исходника

```
Inspect all of the AssetDatas in the AssetRegistryState loaded by an AssetProvider to find which MountPoints
should be associated with it.
```

<a id="sym-1174350"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::FindOrAddMountPointData

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 296 · prototype

```
FMountPointData & UE::AssetRegistry::Impl::FActiveMountsLoader::FindOrAddMountPointData(UE::PackageName::IMountPoint * MountPoint,EMountState InitialState)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174273)

<a id="sym-1174351"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::FindMountPointData

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 297 · prototype

```
FMountPointData * UE::AssetRegistry::Impl::FActiveMountsLoader::FindMountPointData(UE::PackageName::IMountPoint * MountPoint)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174274)

<a id="sym-1174352"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::NotifyMountPointLoadComplete

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 298 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::NotifyMountPointLoadComplete(FActiveMountEvents & EventContext,const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint,bool bCanceled)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174275)

<a id="sym-1174353"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::NotifyMountPointUnloadComplete

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 300 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::NotifyMountPointUnloadComplete(FActiveMountEvents & EventContext,const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint,bool bCanceled)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174276)

<a id="sym-1174354"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ConditionalNotifyIdle

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 302 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ConditionalNotifyIdle(UAssetRegistryImpl & UARI,FActiveMountEvents & EventContext)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174277)

<a id="sym-1174355"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointLoad

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 303 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointLoad(UAssetRegistryImpl & UARI,FMountPointData * MountPointData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174278)

<a id="sym-1174356"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ReleaseMountPointLoad

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 304 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ReleaseMountPointLoad(UAssetRegistryImpl & UARI,FMountPointData * MountPointData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174280)

<a id="sym-1174357"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 305 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::AddRefMountPointUnload(UAssetRegistryImpl & UARI,FMountPointData * MountPointData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174281)

<a id="sym-1174358"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::ReleaseMountPointUnload

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 306 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::ReleaseMountPointUnload(UAssetRegistryImpl & UARI,FMountPointData * MountPointData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174283)

<a id="sym-1174359"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 308 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::RunAssetProviderLoadTask(UAssetRegistryImpl & UARI,FAssetProvider & AssetProvider)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174284)

Комментарий исходника

```
The DoTask function for an AssetProvider's LoadTask for any requested MountPoint loads in it.
```

<a id="sym-1174360"></a>

## UE::AssetRegistry::Impl::FActiveMountsLoader::RunMountPointUnloadTask

Source/Runtime/AssetRegistry/Private/ActiveMountsLoader.h, строка 310 · prototype

```
void UE::AssetRegistry::Impl::FActiveMountsLoader::RunMountPointUnloadTask(UAssetRegistryImpl & UARI)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174289)

Комментарий исходника

```
The DoTask function for the UnloadTask for any requested MountPoint unloads.
```

<a id="sym-1174361"></a>

## UE::AssetDataGather::Private::LexFromString

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 73 · function

```
void UE::AssetDataGather::Private::LexFromString(EFeatureEnabledReadWrite & OutValue,FStringView Text)
```

AST · строки 73–151

```
75 Вызывает Text.TrimStartAndEndInline()
77 Если (Text.Equals(TEXTVIEW("NeverWriteNeverRead"), ESearchCase::IgnoreCase) || Text.Equals(TEXTVIEW("Never"), ESearchCase::IgnoreCase))
80   Записывает в OutValue значение EFeatureEnabledReadWrite::NeverWriteNeverRead
81   Завершает вызов без значения
83 Если (Text.Equals(TEXTVIEW("NeverWriteDefaultRead"), ESearchCase::IgnoreCase))
85   Записывает в OutValue значение EFeatureEnabledReadWrite::NeverWriteDefaultRead
86   Завершает вызов без значения
88 Если (Text.Equals(TEXTVIEW("NeverWriteAlwaysRead"), ESearchCase::IgnoreCase))
90   Записывает в OutValue значение EFeatureEnabledReadWrite::NeverWriteAlwaysRead
91   Завершает вызов без значения
94 Если (Text.Equals(TEXTVIEW("DefaultWriteNeverRead"), ESearchCase::IgnoreCase))
96   Записывает в OutValue значение EFeatureEnabledReadWrite::DefaultWriteNeverRead
97   Завершает вызов без значения
99 Если (Text.Equals(TEXTVIEW("DefaultWriteDefaultRead"), ESearchCase::IgnoreCase) || Text.Equals(TEXTVIEW("Default"), ESearchCase::IgnoreCase))
102   Записывает в OutValue значение EFeatureEnabledReadWrite::DefaultWriteDefaultRead
103   Завершает вызов без значения
105 Если (Text.Equals(TEXTVIEW("DefaultWriteAlwaysRead"), ESearchCase::IgnoreCase))
107   Записывает в OutValue значение EFeatureEnabledReadWrite::DefaultWriteAlwaysRead
108   Завершает вызов без значения
111 Если (Text.Equals(TEXTVIEW("AlwaysWriteNeverRead"), ESearchCase::IgnoreCase))
113   Записывает в OutValue значение EFeatureEnabledReadWrite::AlwaysWriteNeverRead
114   Завершает вызов без значения
116 Если (Text.Equals(TEXTVIEW("AlwaysWriteDefaultRead"), ESearchCase::IgnoreCase) || Text.Equals(TEXTVIEW("AlwaysWrite"), ESearchCase::IgnoreCase))
119   Записывает в OutValue значение EFeatureEnabledReadWrite::AlwaysWriteDefaultRead
120   Завершает вызов без значения
122 Если (Text.Equals(TEXTVIEW("AlwaysWriteAlwaysRead"), ESearchCase::IgnoreCase))
124   Записывает в OutValue значение EFeatureEnabledReadWrite::AlwaysWriteAlwaysRead
125   Завершает вызов без значения
127 Если (Text.Equals(TEXTVIEW("false"), ESearchCase::IgnoreCase) || Text.Equals(TEXTVIEW("f"), ESearchCase::IgnoreCase) || Text.Equals(TEXTVIEW("off"), ESearchCase::IgnoreCase) || Text.Equals(TEXTVIEW("0"), ESearchCase::IgnoreCase))
132   Записывает в OutValue значение EFeatureEnabledReadWrite::NeverWriteNeverRead
133   Завершает вызов без значения
135 Если (Text.Equals(TEXTVIEW("true"), ESearchCase::IgnoreCase) || Text.Equals(TEXTVIEW("t"), ESearchCase::IgnoreCase) || Text.Equals(TEXTVIEW("on"), ESearchCase::IgnoreCase))
139   Записывает в OutValue значение EFeatureEnabledReadWrite::DefaultWriteDefaultRead
140   Завершает вызов без значения
142 Объявляет — uint32 IntValue = 0;
143 Вызывает LexFromString(IntValue, Text)
144 Если (IntValue != 0)
146   Записывает в OutValue значение EFeatureEnabledReadWrite::DefaultWriteDefaultRead
147   Завершает вызов без значения
149 Записывает в OutValue значение EFeatureEnabledReadWrite::Invalid
150 Завершает вызов без значения
```

<a id="sym-1174362"></a>

## UE::AssetDataGather::Private::GetEditorGameScanModeFromConfig

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 153 · function

```
EEditorGameScanMode UE::AssetDataGather::Private::GetEditorGameScanModeFromConfig()
```

AST · строки 153–182

```
155 Ветка препроцессора — #if WITH_EDITOR
156   Объявляет — FString EditorGameScansAR = "Sync";
157   Объявляет — EEditorGameScanMode Result = EEditorGameScanMode::Sync;
159   Вызывает GConfig->GetString(TEXT("AssetRegistry"), TEXT("EditorGameScansAR"), EditorGameScansAR, GEngineIni)
160   Если (EditorGameScansAR.Equals(TEXT("Async"), ESearchCase::IgnoreCase))
162     Записывает в Result значение EEditorGameScanMode::Async
164   Иначе
164     Если (EditorGameScansAR.Equals(TEXT("False"), ESearchCase::IgnoreCase))
166       Записывает в Result значение EEditorGameScanMode::None
168     Иначе
168       Если (EditorGameScansAR.Equals(TEXT("True"), ESearchCase::IgnoreCase))
170         Записывает в Result значение EEditorGameScanMode::Sync
172       Иначе
174         Вызывает ensureMsgf(EditorGameScansAR.Equals(TEXT("Sync"), ESearchCase::IgnoreCase), TEXT("Valid values for EditorGameScansAR are: true|false|sync|async. Received %s"), *EditorGameScansAR)
178   Возвращает Result
179   Ветка препроцессора — #else
180     Возвращает EEditorGameScanMode::None
```

<a id="sym-1174363"></a>

## UE::AssetDataGather::Private::FGatherSettings::Initialize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 184 · function

```
void UE::AssetDataGather::Private::FGatherSettings::Initialize()
```

AST с фрагментами · строки 184–332

```
186 Если (bInitialized)
188   Завершает вызов без значения
190 Записывает в bInitialized значение true
191 Если (!FParse::Value(FCommandLine::Get(), TEXT("AssetRegistryCacheRootFolder="), AssetRegistryCacheRootFolder))
193   Записывает в AssetRegistryCacheRootFolder значение FPaths::ProjectIntermediateDir()
195 Записывает в bForceDependsGathering значение FParse::Param(FCommandLine::Get(), TEXT("ForceDependsGathering"))
196 Ветка препроцессора — #if WITH_EDITOR
197   Записывает в bGatherDependsData значение bForceDependsGathering || !FParse::Param(FCommandLine::Get(), TEXT("NoDependsGathering"))
198   Ветка препроцессора — #else
199     Записывает в bGatherDependsData значение bForceDependsGathering
201 Объявляет — bool bNoAssetRegistryCache = FParse::Param(FCommandLine::Get(), TEXT("NoAssetRegistryCache"));
202 Объявляет — bool bNoAssetRegistryDiscoveryCache = bNoAssetRegistryCache || FParse::Param(FCommandLine::Get(), TEXT("NoAssetRegistryDiscoveryCache"));
203 Объявляет — bool bNoAssetRegistryCacheRead = FParse::Param(FCommandLine::Get(), TEXT("NoAssetRegistryCacheRead"));
204 Объявляет — uint32 MultiprocessId = UE::GetMultiprocessId();
205 Объявляет — bool bMultiprocess = MultiprocessId > 0 || FParse::Param(FCommandLine::Get(), TEXT("multiprocess"));
206 Объявляет — bool bNoAssetRegistryCacheWrite = FParse::Param(FCommandLine::Get(), TEXT("NoAssetRegistryCacheWrite")) // Don't write in multiprocess because we will collide writing the cache files || bMultiprocess // Cooked game/server and editor -game do not need to write the cache; they get it from editor or cooking || !GIsEditor;
211 Записывает в bGatherCacheReadEnabled значение !bNoAssetRegistryCache && !bNoAssetRegistryCacheRead
212 Записывает в bGatherCacheWriteEnabled значение !bNoAssetRegistryCache && !bNoAssetRegistryCacheWrite
214 Если (IsInGameThread())
219   Вызывает static_cast<void>(FTelemetryRouter::Get())
222 Объявляет — bool bPlatformSupportsDiscoveryCacheInvalidation = FPlatformFileManager::Get().GetPlatformPhysical().FileJournalIsAvailable();
224 Объявляет — bool bSkipInvalidate = FParse::Param(FCommandLine::Get(), TEXT("AssetRegistryCacheSkipInvalidate"));
225 Объявляет — EFeatureEnabledReadWrite DiscoverySetting = EFeatureEnabledReadWrite::Invalid;
226 Объявляет — FString AssetRegistryDiscoveryCacheStr = "Default";
227 Вызывает GConfig->GetString(TEXT("AssetRegistry"), TEXT("AssetRegistryDiscoveryCache"), AssetRegistryDiscoveryCacheStr, GEngineIni)
229 Вызывает FParse::Value(FCommandLine::Get(), TEXT("AssetRegistryDiscoveryCache="), AssetRegistryDiscoveryCacheStr)
230 Вызывает LexFromString(DiscoverySetting, AssetRegistryDiscoveryCacheStr)
231 Если (DiscoverySetting == EFeatureEnabledReadWrite::Invalid)
233   Вызывает UE_LOGF(LogAssetRegistry, Error, "Invalid text \"%ls\" for Engine.ini:[AssetRegistry]:AssetRegistryDiscoveryCache. Expected \"Never\", \"Default\", or \"AlwaysWrite\".", *AssetRegistryDiscoveryCacheStr)
236   Записывает в DiscoverySetting значение EFeatureEnabledReadWrite::DefaultWriteDefaultRead
238 Если (bNoAssetRegistryDiscoveryCache)
240   Записывает в DiscoverySetting значение EFeatureEnabledReadWrite::NeverWriteNeverRead
242 Если (bNoAssetRegistryCacheRead)
244   Записывает в DiscoverySetting значение (DiscoverySetting & ~EFeatureEnabledReadWrite::ReadMask) | EFeatureEnabledReadWrite::NeverRead
246 Если (bNoAssetRegistryCacheWrite)
248   Записывает в DiscoverySetting значение (DiscoverySetting & ~EFeatureEnabledReadWrite::WriteMask) | EFeatureEnabledReadWrite::NeverWrite
250 Если (bSkipInvalidate)
252   Если ((DiscoverySetting & EFeatureEnabledReadWrite::WriteMask) == EFeatureEnabledReadWrite::DefaultWrite)
254     Записывает в DiscoverySetting значение (DiscoverySetting & ~EFeatureEnabledReadWrite::WriteMask) | EFeatureEnabledReadWrite::AlwaysWrite
256   Если ((DiscoverySetting & EFeatureEnabledReadWrite::ReadMask) == EFeatureEnabledReadWrite::DefaultRead)
258     Записывает в DiscoverySetting значение (DiscoverySetting & ~EFeatureEnabledReadWrite::ReadMask) | EFeatureEnabledReadWrite::AlwaysRead
261 Иначе
261   Если (!bPlatformSupportsDiscoveryCacheInvalidation)
264     Если ((DiscoverySetting & EFeatureEnabledReadWrite::WriteMask) == EFeatureEnabledReadWrite::DefaultWrite)
266       Записывает в DiscoverySetting значение (DiscoverySetting& ~EFeatureEnabledReadWrite::WriteMask) | EFeatureEnabledReadWrite::NeverWrite
268     Если ((DiscoverySetting & EFeatureEnabledReadWrite::ReadMask) == EFeatureEnabledReadWrite::DefaultRead)
270       Записывает в DiscoverySetting значение (DiscoverySetting& ~EFeatureEnabledReadWrite::ReadMask) | EFeatureEnabledReadWrite::NeverRead
273 Записывает в bDiscoveryCacheReadEnabled значение (DiscoverySetting & EFeatureEnabledReadWrite::ReadMask) != EFeatureEnabledReadWrite::NeverRead
274 Записывает в bDiscoveryCacheInvalidateEnabled значение (DiscoverySetting & EFeatureEnabledReadWrite::ReadMask) != EFeatureEnabledReadWrite::AlwaysRead
275 Выбор ветви — switch (DiscoverySetting & EFeatureEnabledReadWrite::WriteMask)
277   Ветка EFeatureEnabledReadWrite::NeverWrite
278     Записывает в DiscoveryCacheWriteEnabled значение EFeatureEnabled::Never
279     Выходит из ближайшего цикла или switch — break;
280   Ветка EFeatureEnabledReadWrite::DefaultWrite
281     Записывает в DiscoveryCacheWriteEnabled значение EFeatureEnabled::IfPlatformSupported
282     Выходит из ближайшего цикла или switch — break;
283   Ветка EFeatureEnabledReadWrite::AlwaysWrite
284     Записывает в DiscoveryCacheWriteEnabled значение EFeatureEnabled::Always
285     Выходит из ближайшего цикла или switch — break;
286   Ветка default
287     Вызывает checkNoEntry()
288     Записывает в DiscoveryCacheWriteEnabled значение EFeatureEnabled::Never
289     Выходит из ближайшего цикла или switch — break;
292 Записывает в EditorGameScanMode значение GetEditorGameScanModeFromConfig()
296 Обновляет bAsyncEnabled операцией = (!IsRunningGame() && !IsRunningDedicatedServer()) #if с WITH_EDITOR || (EditorGameScanMode == EEditorGameScanMode::Async)
302 Ветка препроцессора — #if WITH_EDITOR || !UE_BUILD_SHIPPING
303   Объявляет — bool bCommandlineSynchronous;
304   Если (FParse::Bool(FCommandLine::Get(), TEXT("AssetGatherSync="), bCommandlineSynchronous))
306     Записывает в bAsyncEnabled значение !bCommandlineSynchronous
309 Если (bAsyncEnabled && (!FPlatformProcess::SupportsMultithreading() || !FTaskGraphInterface::IsRunning()))
311   Записывает в bAsyncEnabled значение false
312   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Requested asynchronous asset data gather, but threading support is disabled. Performing a synchronous gather instead!")
315 Объявляет — const TCHAR* CacheBaseName = bGatherDependsData ? TEXT("CachedAssetRegistry") : TEXT("CachedAssetRegistryNoDeps");
316 Записывает в LegacyCacheBaseFilename значение AssetRegistryCacheRootFolder / CacheBaseName
317 Записывает в CacheBaseFilename значение GetCacheDirectory() / CacheBaseName
318 Ветка препроцессора — #if UE_EDITOR // See note on FPreloader for why we only allow preloading if UE_EDITOR
319   Записывает в bPreloadGatherCache значение bAsyncEnabled && UE::AssetRegistry::ShouldSearchAllAssetsAtStart()
320   Ветка препроцессора — #else
321     Записывает в bPreloadGatherCache значение false
324 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-ARDiscoverThreads="), FGatherSettings::GARDiscoverThreads)
325 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-ARDiscoverMinBatchSize="), FGatherSettings::GARDiscoverMinBatchSize)
326 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-ARGatherThreads="), FGatherSettings::GARGatherThreads)
327 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-ARGatherCacheParallelism="), FGatherSettings::GARGatherCacheParallelism)
328 Записывает в FGatherSettings::GARDiscoverThreads значение FMath::Max(0, FGatherSettings::GARDiscoverThreads)
329 Записывает в FGatherSettings::GARDiscoverMinBatchSize значение FMath::Max(1, FGatherSettings::GARDiscoverMinBatchSize)
330 Записывает в FGatherSettings::GARGatherThreads значение FMath::Max(0, FGatherSettings::GARGatherThreads)
331 Записывает в FGatherSettings::GARGatherCacheParallelism значение FMath::Max(1, FGatherSettings::GARGatherCacheParallelism)
```

<a id="sym-1174364"></a>

## UE::AssetDataGather::Private::IsOldStyleShardBinaryName

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 337 · function

```
bool UE::AssetDataGather::Private::IsOldStyleShardBinaryName(FStringView BaseName)
```

AST · строки 337–366

```
341 Объявляет — int32 FirstUnderscore = INDEX_NONE;
342 Если (!BaseName.FindChar(TEXT('_'), FirstUnderscore))
344   Возвращает false
347 Объявляет — FStringView AfterFirst = BaseName.Mid(FirstUnderscore + 1);
348 Объявляет — int32 SecondUnderscore = INDEX_NONE;
349 Если (AfterFirst.FindChar(TEXT('_'), SecondUnderscore))
351   Возвращает false
354 Если (AfterFirst.IsEmpty())
356   Возвращает false
358 Перебор — for (TCHAR C : AfterFirst)
360   Если (!FChar::IsDigit(C))
362     Возвращает false
365 Возвращает true
```

<a id="sym-1174365"></a>

## UE::AssetDataGather::Private::ReadCacheRefFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 369 · function

```
FString UE::AssetDataGather::Private::ReadCacheRefFile(const FString & RefPath)
```

AST · строки 369–378

```
371 Объявляет — FString Content;
372 Если (!FFileHelper::LoadFileToString(Content, *RefPath, FFileHelper::EHashOptions::None, FILEREAD_Silent))
374   Возвращает FString()
376 Вызывает Content.TrimStartAndEndInline()
377 Возвращает Content
```

<a id="sym-1174366"></a>

## UE::AssetDataGather::Private::WriteCacheRefFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 381 · function

```
bool UE::AssetDataGather::Private::WriteCacheRefFile(const FString & RefPath,const FString & BinaryRelName)
```

AST · строки 381–396

```
383 Объявляет — const FString TempPath = RefPath + TEXT(".tmp");
384 Если (!FFileHelper::SaveStringToFile(BinaryRelName, *TempPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
386   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Failed to write cache ref file %ls", *TempPath)
387   Возвращает false
389 Если (!IFileManager::Get().Move(*RefPath, *TempPath))
391   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Failed to rename cache ref file %ls -> %ls", *TempPath, *RefPath)
392   Вызывает IFileManager::Get().Delete(*TempPath, false, false, true)
393   Возвращает false
395 Возвращает true
```

<a id="sym-1174367"></a>

## UE::AssetDataGather::Private::MakeShardBinaryFilename

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 400 · function

```
FString UE::AssetDataGather::Private::MakeShardBinaryFilename(const FString & CacheBaseFilename,int32 Shard)
```

AST · строки 400–405

```
402 Возвращает FString::Printf(TEXT("%s_%d_%s.bin"), *CacheBaseFilename, Shard, *FGuid::NewGuid().ToString(EGuidFormats::Digits))
```

<a id="sym-1174368"></a>

## UE::AssetDataGather::Private::GetShardRefFilename

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 408 · function

```
FString UE::AssetDataGather::Private::GetShardRefFilename(const FString & CacheBaseFilename,int32 Shard)
```

AST · строки 408–411

```
410 Возвращает FString::Printf(TEXT("%s_%d.ref"), *CacheBaseFilename, Shard)
```

<a id="sym-1174369"></a>

## UE::AssetDataGather::Private::CleanupOrphanedCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 415 · function

```
void UE::AssetDataGather::Private::CleanupOrphanedCacheFiles(const FString & CacheBaseFilename,ECacheCleanupContext Context)
```

AST · строки 415–539

```
417 Объявляет — const FString Directory = FPaths::GetPath(CacheBaseFilename);
420 Объявляет — TArray<FString> RefFilenames;
421 Вызывает IFileManager::Get().FindFiles(RefFilenames, *(CacheBaseFilename + TEXT("_*.ref")), true, false)
423 Объявляет — TSet<FString> ReferencedBinaryNames;
424 Перебор — for (const FString& RefFilename : RefFilenames)
426   Объявляет — FString BinaryRelName = ReadCacheRefFile(Directory / RefFilename);
427   Если (!BinaryRelName.IsEmpty())
429     Вызывает ReferencedBinaryNames.Add(BinaryRelName.ToLower())
433 Вызывает UE_LOGF(LogAssetRegistry, Display, "CleanupOrphanedCacheFiles (%ls): %d .ref files found, %d referenced binaries", Context == ECacheCleanupContext::PreLoad ? TEXT("PreLoad") : TEXT("PostWrite"), RefFilenames.Num(), ReferencedBinaryNames.Num())
438 Объявляет — TArray<FString> TmpFiles;
439 Вызывает IFileManager::Get().FindFiles(TmpFiles, *(CacheBaseFilename + TEXT("_*.tmp")), true, false)
440 Перебор — for (const FString& TmpFilename : TmpFiles)
442   Вызывает IFileManager::Get().Delete(*(Directory / TmpFilename), false, false, true)
446 Объявляет — TArray<FString> AllBinaries;
447 Вызывает IFileManager::Get().FindFiles(AllBinaries, *(CacheBaseFilename + TEXT("_*.bin")), true, false)
449 Объявляет — int32 DeletedCount = 0;
450 Объявляет — int32 SkippedReferencedCount = 0;
451 Объявляет — int32 SkippedOldStyleCount = 0;
452 Объявляет — int32 FailedDeleteCount = 0;
454 Перебор — for (const FString& BinaryFilename : AllBinaries)
457   Если (ReferencedBinaryNames.Contains(BinaryFilename.ToLower()))
459     Вызывает UE_LOGF(LogAssetRegistry, Verbose, "  %ls: kept (referenced by .ref)", *BinaryFilename)
460     Операция — ++SkippedReferencedCount
461     Переходит к следующей итерации — continue;
464   Объявляет — FStringView BaseName = FPathViews::GetBaseFilename(FStringView(BinaryFilename));
465   Если (IsOldStyleShardBinaryName(BaseName))
467     Если (Context == ECacheCleanupContext::PreLoad)
470       Вызывает UE_LOGF(LogAssetRegistry, Verbose, "  %ls: kept (old-style, needed for migration fallback)", *BinaryFilename)
471       Операция — ++SkippedOldStyleCount
472       Переходит к следующей итерации — continue;
478   Если (IFileManager::Get().Delete(*(Directory / BinaryFilename), false, false, true))
480     Вызывает UE_LOGF(LogAssetRegistry, Display, "  %ls: deleted (orphaned, unreferenced by any .ref)", *BinaryFilename)
481     Операция — ++DeletedCount
483   Иначе
485     Операция — ++FailedDeleteCount
486     Вызывает UE_LOGF(LogAssetRegistry, Display, "  %ls: delete failed (orphaned but still in use)", *BinaryFilename)
492 Вызывает UE_LOGF(LogAssetRegistry, Display, "CleanupOrphanedCacheFiles: %d total binaries, %d referenced (kept), %d old-style pre-migration (kept), %d orphans deleted, %d orphans locked (kept)", AllBinaries.Num(), SkippedReferencedCount, SkippedOldStyleCount, DeletedCount, FailedDeleteCount)
499 Объявляет — const FString& LegacyBase = GGatherSettings.GetLegacyCacheBaseFilename();
500 Если (!LegacyBase.IsEmpty() && LegacyBase != CacheBaseFilename)
502   Объявляет — const FString LegacyDir = FPaths::GetPath(LegacyBase);
503   Объявляет — TArray<FString> LegacyBinaries;
504   Вызывает IFileManager::Get().FindFiles(LegacyBinaries, *(LegacyBase + TEXT("_*.bin")), true, false)
506   Если (LegacyBinaries.Num() > 0)
508     Объявляет — bool bShouldDeleteLegacy = (Context == ECacheCleanupContext::PostWrite) || (RefFilenames.Num() > 0);
509     Если (bShouldDeleteLegacy)
511       Объявляет — int32 LegacyDeletedCount = 0;
512       Объявляет — int32 LegacyFailedCount = 0;
513       Перебор — for (const FString& LegacyBin : LegacyBinaries)
515         Если (IFileManager::Get().Delete(*(LegacyDir / LegacyBin), false, false, true))
517           Операция — ++LegacyDeletedCount
519         Иначе
521           Операция — ++LegacyFailedCount
524       Вызывает UE_LOGF(LogAssetRegistry, Display, "CleanupOrphanedCacheFiles: legacy location %ls: %d deleted, %d locked (kept)", *LegacyDir, LegacyDeletedCount, LegacyFailedCount)
528     Иначе
530       Вызывает UE_LOGF(LogAssetRegistry, Display, "CleanupOrphanedCacheFiles: legacy location %ls: %d files kept (no .ref files yet, needed for migration fallback)", *LegacyDir, LegacyBinaries.Num())
537   Вызывает IFileManager::Get().Delete(*(LegacyBase + TEXT(".bin")), false, false, true)
```

<a id="sym-1174370"></a>

## UE::AssetDataGather::Private::FGatherSettings::FindShardedCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 541 · function

```
TArray<FString> UE::AssetDataGather::Private::FGatherSettings::FindShardedCacheFiles() const
```

AST · строки 541–609

```
543 Объявляет — const FString Directory = FPaths::GetPath(GetCacheBaseFilename());
544 Объявляет — TArray<FString> Result;
547 Объявляет — TArray<FString> RefFilenames;
548 Вызывает IFileManager::Get().FindFiles(RefFilenames, *(GetCacheBaseFilename() + TEXT("_*.ref")), true, false)
550 Объявляет — TSet<int32> HandledShards;
551 Перебор — for (const FString& RefFilename : RefFilenames)
553   Объявляет — const FString RefPath = Directory / RefFilename;
554   Объявляет — const FString BinaryRelName = ReadCacheRefFile(RefPath);
555   Если (BinaryRelName.IsEmpty())
557     Вызывает UE_LOGF(LogAssetRegistry, Warning, "Cache ref file is empty or unreadable: %ls", *RefPath)
558     Переходит к следующей итерации — continue;
560   Объявляет — const FString BinaryPath = Directory / BinaryRelName;
561   Если (!IFileManager::Get().FileExists(*BinaryPath))
563     Вызывает UE_LOGF(LogAssetRegistry, Warning, "Cache ref file %ls points to missing binary %ls, shard will be regenerated", *RefPath, *BinaryPath)
566     Переходит к следующей итерации — continue;
568   Вызывает Result.Add(BinaryPath)
571   Объявляет — FStringView RefBase = FPathViews::GetBaseFilename(FStringView(RefFilename));
572   Объявляет — int32 LastUnderscore = INDEX_NONE;
573   Вызывает RefBase.FindLastChar(TEXT('_'), LastUnderscore)
574   Если (LastUnderscore != INDEX_NONE)
576     Объявляет — int32 ShardNum = 0;
577     Вызывает LexFromString(ShardNum, RefBase.Mid(LastUnderscore + 1))
578     Вызывает HandledShards.Add(ShardNum)
583 Объявляет — int32 MigrationCount = 0;
584 Объявляет — TArray<FString> OldStyleBinaries;
585 Вызывает IFileManager::Get().FindFiles(OldStyleBinaries, *(GetCacheBaseFilename() + TEXT("_*.bin")), true, false)
586 Перебор — for (const FString& BinaryFilename : OldStyleBinaries)
588   Объявляет — FStringView BaseName = FPathViews::GetBaseFilename(FStringView(BinaryFilename));
589   Если (!IsOldStyleShardBinaryName(BaseName))
591     Переходит к следующей итерации — continue;
593   Объявляет — int32 LastUnderscore = INDEX_NONE;
594   Вызывает BaseName.FindLastChar(TEXT('_'), LastUnderscore)
595   Объявляет — int32 ShardNum = 0;
596   Вызывает LexFromString(ShardNum, BaseName.Mid(LastUnderscore + 1))
597   Если (!HandledShards.Contains(ShardNum))
599     Вызывает UE_LOGF(LogAssetRegistry, Display, "FindShardedCacheFiles: migration fallback for shard %d -> %ls", ShardNum, *BinaryFilename)
600     Вызывает Result.Add(Directory / BinaryFilename)
601     Операция — ++MigrationCount
605 Вызывает UE_LOGF(LogAssetRegistry, Display, "FindShardedCacheFiles: %d via .ref, %d via migration fallback, %d total", Result.Num() - MigrationCount, MigrationCount, Result.Num())
608 Возвращает Result
```

<a id="sym-1174371"></a>

## UE::AssetDataGather::Private::FGatherSettings::FindLegacyShardedCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 611 · function

```
TArray<FString> UE::AssetDataGather::Private::FGatherSettings::FindLegacyShardedCacheFiles() const
```

AST · строки 611–624

```
613 Объявляет — TArray<FString> CachePaths;
614 Вызывает IFileManager::Get().FindFiles(CachePaths, *(GetLegacyCacheBaseFilename() + TEXT("_*.bin")), /* Files */ true, /* Directories */ false)
615 Если (CachePaths.Num())
617   Объявляет — FString Directory = FPaths::GetPath(GetLegacyCacheBaseFilename());
618   Перебор — for (FString& Path : CachePaths)
620     Записывает в Path значение Directory / Path
623 Возвращает CachePaths
```

<a id="sym-1174372"></a>

## UE::AssetDataGather::Private::TryLockSystemWideCacheFilesWrites

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 633 · function

```
UE::FPlatformSystemWideMutex UE::AssetDataGather::Private::TryLockSystemWideCacheFilesWrites()
```

AST · строки 633–639

```
635 Вызывает check(GGatherSettings.IsInitialized())
636 Объявляет — TStringBuilder<256> Builder;
637 Вызывает Builder.Append(*FPaths::Combine(*GGatherSettings.GetAssetRegistryCacheRootFolder(), TEXT("AssetRegistryCacheLock")))
638 Возвращает UE::FPlatformSystemWideMutex(Builder.ToString())
```

<a id="sym-1174373"></a>

## UE::AssetDataGather::Private::FCachePayload::Reset

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 649 · function

```
void UE::AssetDataGather::Private::FCachePayload::Reset()
```

AST · строки 649–655

```
651 Вызывает PackageNames.Reset()
652 Вызывает AssetDatas.Reset()
653 Записывает в NumAssets значение 0
654 Записывает в bSucceeded значение false
```

<a id="sym-1174374"></a>

## UE::AssetDataGather::Private::SerializeCacheSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 658 · prototype

```
void UE::AssetDataGather::Private::SerializeCacheSave(FAssetRegistryWriter & Ar,const TArray<TPair<FName,FDiskCachedAssetData * >> & AssetsToSave)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174650)

<a id="sym-1174375"></a>

## UE::AssetDataGather::Private::SerializeCacheLoad

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 659 · prototype

```
FCachePayload UE::AssetDataGather::Private::SerializeCacheLoad(FAssetRegistryReader & Ar)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174651)

<a id="sym-1174376"></a>

## UE::AssetDataGather::Private::LoadCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 660 · prototype

```
TArray<FCachePayload> UE::AssetDataGather::Private::LoadCacheFiles(TConstArrayView<FString> CacheFilenames,bool bCacheWriteEnabled)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174652)

<a id="sym-1174377"></a>

## UE::AssetDataGather::Private::DeleteCacheFilesWithinLock

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 661 · prototype

```
void UE::AssetDataGather::Private::DeleteCacheFilesWithinLock()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174658)

<a id="sym-1174378"></a>

## UE::AssetDataGather::Private::AssignStringWithoutShrinking

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 664 · function

```
void UE::AssetDataGather::Private::AssignStringWithoutShrinking(FString & InOutResult,FStringView Value)
```

AST · строки 664–677

```
666 Объявляет — TArray<TCHAR, FString::AllocatorType>& Result = InOutResult.GetCharArray();
667 Если (Value.IsEmpty())
669   Вызывает Result.Reset()
671 Иначе
673   Вызывает Result.SetNumUninitialized(Value.Len() + 1, EAllowShrinking::No)
674   Вызывает FMemory::Memcpy(Result.GetData(), Value.GetData(), Value.Len() * sizeof(Value[0]))
675   Записывает в Result[Value.Len()] значение '\0'
```

<a id="sym-1174379"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 679 · function

```
UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData(FStringView InLocalAbsPath,FStringView InLongPackageName,FStringView InRelPath,const FDateTime & InPackageTimestamp,bool InIsReadOnly,EGatherableFileType InType)
```

AST · строки 679–688

```
681 Инициализирует — : LocalAbsPath(InLocalAbsPath) , LongPackageName(InLongPackageName) , RelPath(InRelPath) , PackageTimestamp(InPackageTimestamp) , bIsReadOnly(InIsReadOnly) , Type(InType)
687 Пустое тело функции.
```

<a id="sym-1174380"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 690 · function

```
UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData(FStringView InLocalAbsPath,FStringView InLongPackageName,FStringView InRelPath,EGatherableFileType InType)
```

AST · строки 690–698

```
692 Инициализирует — : LocalAbsPath(InLocalAbsPath) , LongPackageName(InLongPackageName) , RelPath(InRelPath) , bIsReadOnly(false) , Type(InType)
697 Пустое тело функции.
```

<a id="sym-1174381"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::Assign

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 700 · function

```
void UE::AssetDataGather::Private::FDiscoveredPathData::Assign(FStringView InLocalAbsPath,FStringView InLongPackageName,FStringView InRelPath,EGatherableFileType InType)
```

AST · строки 700–707

```
703 Вызывает AssignStringWithoutShrinking(LocalAbsPath, InLocalAbsPath)
704 Вызывает AssignStringWithoutShrinking(LongPackageName, InLongPackageName)
705 Вызывает AssignStringWithoutShrinking(RelPath, InRelPath)
706 Записывает в Type значение InType
```

<a id="sym-1174382"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::Assign

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 709 · function

```
void UE::AssetDataGather::Private::FDiscoveredPathData::Assign(FStringView InLocalAbsPath,FStringView InLongPackageName,FStringView InRelPath,const FDateTime & InPackageTimestamp,bool InIsReadOnly,EGatherableFileType InType)
```

AST · строки 709–715

```
712 Вызывает Assign(InLocalAbsPath, InLongPackageName, InRelPath, InType)
713 Записывает в PackageTimestamp значение InPackageTimestamp
714 Записывает в bIsReadOnly значение InIsReadOnly
```

<a id="sym-1174383"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 717 · function

```
SIZE_T UE::AssetDataGather::Private::FDiscoveredPathData::GetAllocatedSize() const
```

AST · строки 717–720

```
719 Возвращает LocalAbsPath.GetAllocatedSize() + LongPackageName.GetAllocatedSize() + RelPath.GetAllocatedSize()
```

<a id="sym-1174384"></a>

## UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 722 · function

```
UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData(FStringView InLocalAbsPath,FStringView InLongPackageName,const FDateTime & InPackageTimestamp,bool InIsReadOnly,EGatherableFileType InType)
```

AST · строки 722–730

```
724 Инициализирует — : LocalAbsPath(InLocalAbsPath) , LongPackageName(InLongPackageName) , PackageTimestamp(InPackageTimestamp) , bIsReadOnly(InIsReadOnly) , Type(InType)
729 Пустое тело функции.
```

<a id="sym-1174385"></a>

## UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 732 · function

```
UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData(const FDiscoveredPathData & DiscoveredData)
```

AST · строки 732–736

```
733 Инициализирует — : FGatheredPathData(DiscoveredData.LocalAbsPath, DiscoveredData.LongPackageName, DiscoveredData.PackageTimestamp, DiscoveredData.bIsReadOnly, DiscoveredData.Type)
735 Пустое тело функции.
```

<a id="sym-1174386"></a>

## UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 738 · function

```
UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData(FDiscoveredPathData && DiscoveredData)
```

AST · строки 738–745

```
739 Инициализирует — : LocalAbsPath(MoveTemp(DiscoveredData.LocalAbsPath)) , LongPackageName(MoveTemp(DiscoveredData.LongPackageName)) , PackageTimestamp(MoveTemp(DiscoveredData.PackageTimestamp)) , bIsReadOnly(DiscoveredData.bIsReadOnly) , Type(DiscoveredData.Type)
744 Пустое тело функции.
```

<a id="sym-1174387"></a>

## UE::AssetDataGather::Private::FGatheredPathData::Assign

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 747 · function

```
void UE::AssetDataGather::Private::FGatheredPathData::Assign(FStringView InLocalAbsPath,FStringView InLongPackageName,const FDateTime & InPackageTimestamp,bool InIsReadOnly,EGatherableFileType InType)
```

AST · строки 747–755

```
750 Вызывает AssignStringWithoutShrinking(LocalAbsPath, InLocalAbsPath)
751 Вызывает AssignStringWithoutShrinking(LongPackageName, InLongPackageName)
752 Записывает в PackageTimestamp значение InPackageTimestamp
753 Записывает в bIsReadOnly значение InIsReadOnly
754 Записывает в Type значение InType
```

<a id="sym-1174388"></a>

## UE::AssetDataGather::Private::FGatheredPathData::Assign

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 757 · function

```
void UE::AssetDataGather::Private::FGatheredPathData::Assign(const FDiscoveredPathData & DiscoveredData)
```

Передаёт управление Assign с аргументами DiscoveredData.LocalAbsPath, DiscoveredData.LongPackageName, DiscoveredData.PackageTimestamp, DiscoveredData.bIsReadOnly, DiscoveredData.Type. Сам вызов записан как отдельная инструкция.

AST · строки 757–761

```
759 Вызывает Assign(DiscoveredData.LocalAbsPath, DiscoveredData.LongPackageName, DiscoveredData.PackageTimestamp, DiscoveredData.bIsReadOnly, DiscoveredData.Type)
```

<a id="sym-1174389"></a>

## UE::AssetDataGather::Private::FGatheredPathData::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 763 · function

```
SIZE_T UE::AssetDataGather::Private::FGatheredPathData::GetAllocatedSize() const
```

AST · строки 763–766

```
765 Возвращает LocalAbsPath.GetAllocatedSize() + LongPackageName.GetAllocatedSize()
```

<a id="sym-1174390"></a>

## UE::AssetDataGather::Private::FScanDir::FScanDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 768 · function

```
UE::AssetDataGather::Private::FScanDir::FScanDir(FMountDir & InMountDir,FScanDir * InParent,FStringView InRelPath)
```

AST · строки 768–775

```
769 Инициализирует — : MountDir(&InMountDir) , Parent(InParent) , RelPath(InRelPath)
773 Объявляет — FAssetDataDiscovery& Discovery = InMountDir.GetDiscovery();
774 Вызывает Discovery.NumDirectoriesToScan.Increment()
```

<a id="sym-1174391"></a>

## UE::AssetDataGather::Private::FScanDir::~FScanDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 777 · function

```
UE::AssetDataGather::Private::FScanDir::~FScanDir()
```

Передаёт управление check с аргументами !MountDir. Сам вызов записан как отдельная инструкция.

AST · строки 777–781

```
780 Вызывает check(!MountDir)
```

<a id="sym-1174392"></a>

## UE::AssetDataGather::Private::FScanDir::Shutdown

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 783 · function

```
void UE::AssetDataGather::Private::FScanDir::Shutdown()
```

AST · строки 783–809

```
785 Если (!MountDir)
788   Завершает вызов без значения
792 Перебор — for (TRefCountPtr<FScanDir>& ScanDir : SubDirs)
795   Вызывает ScanDir->Shutdown()
796   Вызывает ScanDir.SafeRelease()
798 Вызывает SubDirs.Empty()
801 Если (!bIsComplete)
803   Вызывает MountDir->GetDiscovery().NumDirectoriesToScan.Decrement()
807 Записывает в MountDir значение nullptr
808 Записывает в Parent значение nullptr
```

<a id="sym-1174393"></a>

## UE::AssetDataGather::Private::FScanDir::IsValid

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 811 · function

```
bool UE::AssetDataGather::Private::FScanDir::IsValid() const
```

Результат определяет оператор != для левого операнда MountDir и правого операнда nullptr.

AST · строки 811–814

```
813 Возвращает MountDir != nullptr
```

<a id="sym-1174394"></a>

## UE::AssetDataGather::Private::FScanDir::GetMountDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 816 · function

```
FMountDir * UE::AssetDataGather::Private::FScanDir::GetMountDir() const
```

AST · строки 816–819

```
818 Возвращает MountDir
```

<a id="sym-1174395"></a>

## UE::AssetDataGather::Private::FScanDir::GetRelPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 821 · function

```
FStringView UE::AssetDataGather::Private::FScanDir::GetRelPath() const
```

AST · строки 821–824

```
823 Возвращает RelPath
```

<a id="sym-1174396"></a>

## UE::AssetDataGather::Private::FScanDir::AppendLocalAbsPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 826 · function

```
void UE::AssetDataGather::Private::FScanDir::AppendLocalAbsPath(FStringBuilderBase & OutFullPath) const
```

AST · строки 826–844

```
828 Если (!MountDir)
830   Завершает вызов без значения
833 Если (Parent)
835   Вызывает Parent->AppendLocalAbsPath(OutFullPath)
836   Вызывает FPathViews::AppendPath(OutFullPath, RelPath)
838 Иначе
841   Вызывает check(RelPath.IsEmpty())
842   Операция — OutFullPath << MountDir->GetLocalAbsPath()
```

<a id="sym-1174397"></a>

## UE::AssetDataGather::Private::FScanDir::GetLocalAbsPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 846 · function

```
FString UE::AssetDataGather::Private::FScanDir::GetLocalAbsPath() const
```

AST · строки 846–851

```
848 Объявляет — TStringBuilder<128> Result;
849 Вызывает AppendLocalAbsPath(Result)
850 Возвращает FString(Result)
```

<a id="sym-1174398"></a>

## UE::AssetDataGather::Private::FScanDir::AppendMountRelPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 853 · function

```
void UE::AssetDataGather::Private::FScanDir::AppendMountRelPath(FStringBuilderBase & OutRelPath) const
```

AST · строки 853–870

```
855 Если (!MountDir)
857   Завершает вызов без значения
860 Если (Parent)
862   Вызывает Parent->AppendMountRelPath(OutRelPath)
863   Вызывает FPathViews::AppendPath(OutRelPath, RelPath)
865 Иначе
868   Вызывает check(RelPath.IsEmpty())
```

<a id="sym-1174399"></a>

## UE::AssetDataGather::Private::FScanDir::GetMountRelPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 872 · function

```
FString UE::AssetDataGather::Private::FScanDir::GetMountRelPath() const
```

AST · строки 872–877

```
874 Объявляет — TStringBuilder<128> Result;
875 Вызывает AppendMountRelPath(Result)
876 Возвращает FString(Result)
```

<a id="sym-1174400"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 879 · function

```
bool UE::AssetDataGather::Private::FScanDir::FInherited::IsMonitored() const
```

Границы Ctags · строки 879–882

```
881 Возвращает IsOnAllowList() && !IsOnDenyList()
```

<a id="sym-1174401"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::IsOnDenyList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 884 · function

```
bool UE::AssetDataGather::Private::FScanDir::FInherited::IsOnDenyList() const
```

Границы Ctags · строки 884–887

```
886 Возвращает bMatchesDenyList && !bIgnoreDenyList
```

<a id="sym-1174402"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::IsOnAllowList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 889 · function

```
bool UE::AssetDataGather::Private::FScanDir::FInherited::IsOnAllowList() const
```

Границы Ctags · строки 889–892

```
891 Возвращает bIsOnAllowList
```

<a id="sym-1174403"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::HasSetting

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 894 · function

```
bool UE::AssetDataGather::Private::FScanDir::FInherited::HasSetting() const
```

Границы Ctags · строки 894–897

```
896 Возвращает bIsOnAllowList || bMatchesDenyList || bIgnoreDenyList
```

<a id="sym-1174404"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::FInherited

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 899 · function

```
UE::AssetDataGather::Private::FScanDir::FInherited::FInherited(const FInherited & Parent,const FInherited & Child)
```

Границы Ctags · строки 899–904

```
903 Пустое тело функции.
```

<a id="sym-1174405"></a>

## UE::AssetDataGather::Private::FScanDir::GetMonitorData

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 906 · function

```
void UE::AssetDataGather::Private::FScanDir::GetMonitorData(FStringView InRelPath,const FInherited & ParentData,FInherited & OutData) const
```

AST · строки 906–932

```
908 Если (!MountDir)
910   Записывает в OutData значение FInherited()
911   Завершает вызов без значения
914 Объявляет — FInherited Accumulated(ParentData, DirectData);
916 Объявляет — const FScanDir* SubDir = nullptr;
917 Объявляет — FStringView FirstComponent;
918 Объявляет — FStringView RemainingPath;
919 Если (!InRelPath.IsEmpty())
921   Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, RemainingPath)
922   Записывает в SubDir значение FindSubDir(FirstComponent)
924 Если (!SubDir)
926   Записывает в OutData значение Accumulated
928 Иначе
930   Вызывает SubDir->GetMonitorData(RemainingPath, Accumulated, OutData)
```

<a id="sym-1174406"></a>

## UE::AssetDataGather::Private::FScanDir::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 934 · function

```
bool UE::AssetDataGather::Private::FScanDir::IsMonitored(const FInherited & ParentData) const
```

AST · строки 934–942

```
936 Если (!MountDir)
938   Возвращает false
940 Объявляет — FInherited Accumulated(ParentData, DirectData);
941 Возвращает Accumulated.IsMonitored()
```

<a id="sym-1174407"></a>

## UE::AssetDataGather::Private::FScanDir::ShouldScan

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 944 · function

```
bool UE::AssetDataGather::Private::FScanDir::ShouldScan(const FInherited & ParentData) const
```

AST · строки 944–947

```
946 Возвращает !bHasScanned && IsMonitored(ParentData)
```

<a id="sym-1174408"></a>

## UE::AssetDataGather::Private::FScanDir::HasScanned

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 949 · function

```
bool UE::AssetDataGather::Private::FScanDir::HasScanned() const
```

AST · строки 949–952

```
951 Возвращает bHasScanned
```

<a id="sym-1174409"></a>

## UE::AssetDataGather::Private::FScanDir::IsComplete

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 954 · function

```
bool UE::AssetDataGather::Private::FScanDir::IsComplete() const
```

AST · строки 954–957

```
956 Возвращает bIsComplete
```

<a id="sym-1174410"></a>

## UE::AssetDataGather::Private::FScanDir::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 959 · function

```
SIZE_T UE::AssetDataGather::Private::FScanDir::GetAllocatedSize() const
```

AST · строки 959–975

```
961 Объявляет — SIZE_T Result = 0;
962 Обновляет Result операцией += с SubDirs.GetAllocatedSize()
963 Перебор — for (const TRefCountPtr<FScanDir>& Value : SubDirs)
965   Обновляет Result операцией += с sizeof(*Value)
966   Обновляет Result операцией += с Value->GetAllocatedSize()
968 Обновляет Result операцией += с AlreadyScannedFiles.GetAllocatedSize()
969 Перебор — for (const FString& Value : AlreadyScannedFiles)
971   Обновляет Result операцией += с Value.GetAllocatedSize()
973 Обновляет Result операцией += с RelPath.GetAllocatedSize()
974 Возвращает Result
```

<a id="sym-1174411"></a>

## UE::AssetDataGather::Private::FScanDir::GetControllingDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 977 · function

```
FScanDir * UE::AssetDataGather::Private::FScanDir::GetControllingDir(FStringView InRelPath,bool bIsDirectory,const FInherited & ParentData,FInherited & OutData,FString & OutRelPath)
```

AST · строки 977–1028

```
980 Вызывает check(IsValid())
982 Объявляет — FInherited Accumulated(ParentData, DirectData);
983 Если (InRelPath.IsEmpty())
985   Если (!bIsDirectory)
987     Вызывает UE_LOGF(LogAssetRegistry, Warning, "GetControllingDir called on %ls with !bIsDirectory, but we have it recorded as a directory. Returning null.", *GetLocalAbsPath())
988     Записывает в OutData значение FInherited()
989     Вызывает OutRelPath.Reset()
990     Возвращает nullptr
992   Иначе
994     Записывает в OutData значение Accumulated
995     Записывает в OutRelPath значение InRelPath
996     Возвращает this
1000 Объявляет — FStringView FirstComponent;
1001 Объявляет — FStringView RemainingPath;
1002 Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, RemainingPath)
1003 Если (RemainingPath.IsEmpty() && !bIsDirectory)
1005   Записывает в OutData значение Accumulated
1006   Записывает в OutRelPath значение InRelPath
1007   Возвращает this
1009 Иначе
1011   Объявляет — FScanDir* SubDir = nullptr;
1012   Если (ShouldScan(ParentData))
1014     Записывает в SubDir значение &FindOrAddSubDir(FirstComponent)
1016   Иначе
1018     Записывает в SubDir значение FindSubDir(FirstComponent)
1019     Если (!SubDir)
1021       Записывает в OutData значение Accumulated
1022       Записывает в OutRelPath значение InRelPath
1023       Возвращает this
1026   Возвращает SubDir->GetControllingDir(RemainingPath, bIsDirectory, Accumulated, OutData, OutRelPath)
```

<a id="sym-1174412"></a>

## UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1030 · function

```
void UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties(FPathExistence & QueryPath,FStringView InRelPath,FInherited & ParentData,const FSetPathProperties & InProperties,FScanDirAndParentData & OutControllingDir,FStringView & OutControllingDirRelPath,bool & bInOutMadeChanges)
```

AST · строки 1030–1237

```
1036 Вызывает check(IsValid())
1038 Если (InRelPath.IsEmpty())
1041   Если (InProperties.IsOnAllowList.IsSet() && DirectData.bIsOnAllowList != *InProperties.IsOnAllowList)
1043     Записывает в bInOutMadeChanges значение true
1044     Вызывает SetComplete(false)
1045     Если (bScanInFlight)
1047       Записывает в bScanInFlightInvalidated значение true
1049     Записывает в DirectData.bIsOnAllowList значение *InProperties.IsOnAllowList
1051     Если (DirectData.bIsOnAllowList)
1056       Вызывает ForEachDescendent([](FScanDir& ScanDir) { ScanDir.DirectData.bIsOnAllowList = false; ScanDir.SetComplete(false); })
1062     Иначе
1065       Вызывает ForEachDescendent([](FScanDir& ScanDir) { if (ScanDir.bScanInFlight) { ScanDir.bScanInFlightInvalidated = true; } })
1074   Если ((InProperties.MatchesDenyList.IsSet() && DirectData.bMatchesDenyList != *InProperties.MatchesDenyList) || (InProperties.IgnoreDenyList.IsSet() && DirectData.bIgnoreDenyList != *InProperties.IgnoreDenyList))
1077     Записывает в bInOutMadeChanges значение true
1078     Вызывает SetComplete(false)
1079     Если (InProperties.MatchesDenyList.IsSet())
1081       Записывает в DirectData.bMatchesDenyList значение *InProperties.MatchesDenyList
1083     Если (InProperties.IgnoreDenyList.IsSet())
1085       Записывает в DirectData.bIgnoreDenyList значение *InProperties.IgnoreDenyList
1087     Объявляет — bool bIgnoreDenyList = false;
1088     Объявляет — bool bMatchesDenyList = false;
1089     Цикл — for (FScanDir* Current = this; Current; Current = Current->Parent)
1091       Записывает в bIgnoreDenyList значение bIgnoreDenyList || Current->DirectData.bIgnoreDenyList
1092       Записывает в bMatchesDenyList значение bMatchesDenyList || Current->DirectData.bMatchesDenyList
1094     Объявляет — bool bIsOnDenyList = bMatchesDenyList && !bIgnoreDenyList;
1098     Если (bIsOnDenyList && bScanInFlight)
1100       Записывает в bScanInFlightInvalidated значение true
1102     Вызывает ForEachDescendent([&bIsOnDenyList](FScanDir& ScanDir) { if (bIsOnDenyList && ScanDir.bScanInFlight) { ScanDir.bScanInFlightInvalidated = true; } ScanDir.SetComplete(false); })
1111   Если (InProperties.HasScanned.IsSet())
1113     Записывает в bInOutMadeChanges значение true
1114     Вызывает SetComplete(false)
1115     Объявляет — bool bNewValue = *InProperties.HasScanned;
1116     Объявляет — auto SetProperties = [bNewValue](FScanDir& ScanDir) { if (ScanDir.bScanInFlight) { ScanDir.bScanInFlightInvalidated = true; } ScanDir.bHasScanned = bNewValue; ScanDir.AlreadyScannedFiles.Reset(); };
1125     Вызывает SetProperties(*this)
1126     Вызывает ForEachDescendent(SetProperties)
1129   Записывает в OutControllingDir.ScanDir значение this
1130   Записывает в OutControllingDir.ParentData значение ParentData
1131   Записывает в OutControllingDirRelPath значение FStringView()
1132   Завершает вызов без значения
1134 Иначе
1136   Объявляет — TOptional<FSetPathProperties> ModifiedProperties;
1137   Объявляет — const FSetPathProperties* Properties = &InProperties;
1138   Если (Properties->IsOnAllowList.IsSet() && DirectData.bIsOnAllowList)
1141     Записывает в ModifiedProperties значение *Properties
1142     Вызывает ModifiedProperties->IsOnAllowList.Reset()
1143     Записывает в Properties значение &ModifiedProperties.GetValue()
1146   Объявляет — FStringView FirstComponent;
1147   Объявляет — FStringView Remainder;
1148   Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, Remainder)
1150   Объявляет — FInherited ParentDataForSubDir(ParentData, DirectData);
1152   Объявляет — FScanDir* SubDir = nullptr;
1153   Если (bHasScanned && (!Properties->HasScanned.IsSet() || *Properties->HasScanned == true) && (!Properties->IsOnAllowList.IsSet() || *Properties->IsOnAllowList == ParentDataForSubDir.bIsOnAllowList) && (!Properties->IgnoreDenyList.IsSet() || *Properties->IgnoreDenyList == ParentDataForSubDir.bIgnoreDenyList) && (!Properties->MatchesDenyList.IsSet() || *Properties->MatchesDenyList == ParentDataForSubDir.bMatchesDenyList) )
1166     Записывает в SubDir значение FindSubDir(FirstComponent)
1167     Если (!SubDir)
1169       Записывает в OutControllingDir.ScanDir значение this
1170       Записывает в OutControllingDir.ParentData значение ParentData
1171       Записывает в OutControllingDirRelPath значение InRelPath
1172       Завершает вызов без значения
1175   Иначе
1177     Записывает в SubDir значение FindSubDir(FirstComponent)
1178     Если (!SubDir)
1180       Если (!QueryPath.HasExistenceData())
1182         Вызывает QueryPath.LoadExistenceData()
1186         Объявляет — FString ThisDirAbsPath = GetLocalAbsPath();
1189         Вызывает ensure(FPathViews::TryMakeChildPathRelativeTo(QueryPath.GetLocalAbsPath(), ThisDirAbsPath, InRelPath))
1190         Вызывает FPathViews::SplitFirstComponent(InRelPath, FirstComponent, Remainder)
1198       Если (QueryPath.GetType() == FPathExistence::EType::MissingParentDir || (Remainder.IsEmpty() && QueryPath.GetType() != FPathExistence::EType::Directory))
1201         Записывает в OutControllingDir.ScanDir значение this
1202         Записывает в OutControllingDir.ParentData значение ParentData
1203         Записывает в OutControllingDirRelPath значение InRelPath
1204         Завершает вызов без значения
1207       Записывает в SubDir значение &FindOrAddSubDir(FirstComponent)
1216       Если (this->bHasScanned)
1218         Если (SubDir->IsMonitored(ParentDataForSubDir))
1220           Записывает в SubDir->bHasScanned значение true
1223       Записывает в bInOutMadeChanges значение true
1224       Вызывает SetComplete(false)
1228   Вызывает SubDir->TrySetDirectoryProperties(QueryPath, Remainder, ParentDataForSubDir, *Properties, OutControllingDir, OutControllingDirRelPath, bInOutMadeChanges)
1230   Если (OutControllingDir.ScanDir && !OutControllingDir.ScanDir->IsComplete())
1232     Записывает в bInOutMadeChanges значение true
1233     Вызывает SetComplete(false)
1235   Завершает вызов без значения
```

<a id="sym-1174413"></a>

## UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties::__anone94915670102

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1057 · function

```
UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties::__anone94915670102(FScanDir& ScanDir)
```

Лямбда AST · строки 1057–1060

```
1056 Захват лямбды — []
1058 Записывает в ScanDir.DirectData.bIsOnAllowList значение false
1059 Вызывает ScanDir.SetComplete(false)
```

<a id="sym-1174414"></a>

## UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties::__anone94915670202

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1066 · function

```
UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties::__anone94915670202(FScanDir& ScanDir)
```

Лямбда AST · строки 1066–1071

```
1065 Захват лямбды — []
1067 Если (ScanDir.bScanInFlight)
1069   Записывает в ScanDir.bScanInFlightInvalidated значение true
```

<a id="sym-1174415"></a>

## UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties::__anone94915670302

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1103 · function

```
UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties::__anone94915670302(FScanDir& ScanDir)
```

Лямбда AST · строки 1103–1109

```
1102 Захват лямбды — [&bIsOnDenyList]
1104 Если (bIsOnDenyList && ScanDir.bScanInFlight)
1106   Записывает в ScanDir.bScanInFlightInvalidated значение true
1108 Вызывает ScanDir.SetComplete(false)
```

<a id="sym-1174416"></a>

## UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties::__anone94915670402

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1117 · function

```
UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties::__anone94915670402(FScanDir& ScanDir)
```

Лямбда AST · строки 1117–1124

```
1116 Захват лямбды — [bNewValue]
1118 Если (ScanDir.bScanInFlight)
1120   Записывает в ScanDir.bScanInFlightInvalidated значение true
1122 Записывает в ScanDir.bHasScanned значение bNewValue
1123 Вызывает ScanDir.AlreadyScannedFiles.Reset()
```

<a id="sym-1174417"></a>

## UE::AssetDataGather::Private::FScanDir::MarkFileAlreadyScanned

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1239 · function

```
void UE::AssetDataGather::Private::FScanDir::MarkFileAlreadyScanned(FStringView BaseName)
```

AST · строки 1239–1254

```
1241 Если (bHasScanned)
1243   Завершает вызов без значения
1245 Вызывает check(FPathViews::IsPathLeaf(BaseName))
1246 Перебор — for (const FString& AlreadyScannedFile : AlreadyScannedFiles)
1248   Если (FStringView(AlreadyScannedFile).Equals(BaseName, ESearchCase::IgnoreCase))
1250     Завершает вызов без значения
1253 Вызывает AlreadyScannedFiles.Emplace(BaseName)
```

<a id="sym-1174418"></a>

## UE::AssetDataGather::Private::FScanDir::SetScanResults

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1256 · function

```
void UE::AssetDataGather::Private::FScanDir::SetScanResults(FStringView LocalAbsPath,const FInherited & ParentData,TArrayView<FDiscoveredPathData> & InOutSubDirs,TArrayView<FDiscoveredPathData> & InOutFiles)
```

AST · строки 1256–1312

```
1258 Вызывает SetComplete(false)
1259 Вызывает check(!bScanInFlightInvalidated)
1260 Вызывает check(MountDir)
1262 Если (!ensure(!bHasScanned))
1264   Завершает вызов без значения
1266 Объявляет — FInherited Accumulated(ParentData, DirectData);
1269 Цикл — for (int32 Index = 0; Index < InOutSubDirs.Num(); )
1271   Объявляет — FDiscoveredPathData& SubDirPath = InOutSubDirs[Index];
1272   Объявляет — FScanDir& SubScanDir = FindOrAddSubDir(SubDirPath.RelPath);
1273   Объявляет — bool bReportResult = SubScanDir.IsMonitored(Accumulated);
1274   Если (!bReportResult)
1276     Вызывает Swap(SubDirPath, InOutSubDirs.Last())
1277     Записывает в InOutSubDirs значение InOutSubDirs.Slice(0, InOutSubDirs.Num() - 1)
1279   Иначе
1281     Операция — ++Index
1286 Если (InOutFiles.Num())
1288   Объявляет — auto IsAlreadyScanned = [this, &LocalAbsPath](const FDiscoveredPathData& InFile) { return Algo::AnyOf(AlreadyScannedFiles, [&InFile](const FString& AlreadyScannedFileRelPath) { return FPathViews::Equals(AlreadyScannedFileRelPath, InFile.RelPath); }); };
1292   Объявляет — bool bScanAll = AlreadyScannedFiles.Num() == 0;
1293   Цикл — for (int32 Index = 0; Index < InOutFiles.Num(); )
1295     Объявляет — FDiscoveredPathData& InFile = InOutFiles[Index];
1296     Если (!bScanAll && IsAlreadyScanned(InFile))
1299       Вызывает Swap(InFile, InOutFiles.Last())
1300       Записывает в InOutFiles значение InOutFiles.Slice(0, InOutFiles.Num() - 1)
1302     Иначе
1304       Операция — ++Index
1308 Вызывает AlreadyScannedFiles.Empty()
1310 Вызывает MountDir->SetHasStartedScanning()
1311 Записывает в bHasScanned значение true
```

<a id="sym-1174419"></a>

## UE::AssetDataGather::Private::FScanDir::SetScanResults::__anone94915670502

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1289 · function

```
UE::AssetDataGather::Private::FScanDir::SetScanResults::__anone94915670502(const FDiscoveredPathData& InFile)
```

Лямбда AST · строки 1289–1291

```
1288 Захват лямбды — [this, &LocalAbsPath]
1290 Возвращает Algo::AnyOf(AlreadyScannedFiles, [&InFile](const FString& AlreadyScannedFileRelPath) { return FPathViews::Equals(AlreadyScannedFileRelPath, InFile.RelPath); })
```

<a id="sym-1174420"></a>

## UE::AssetDataGather::Private::FScanDir::SetScanResults::__anone94915670502::__anone94915670602

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1290 · function

```
UE::AssetDataGather::Private::FScanDir::SetScanResults::__anone94915670502::__anone94915670602(const FString& AlreadyScannedFileRelPath)
```

Лямбда AST · строки 1290–1290

```
1290 Захват лямбды — [&InFile]
1290 Возвращает FPathViews::Equals(AlreadyScannedFileRelPath, InFile.RelPath)
```

<a id="sym-1174421"></a>

## UE::AssetDataGather::Private::FScanDir::Update

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1314 · function

```
void UE::AssetDataGather::Private::FScanDir::Update(TArray<FScanDirAndParentData> & OutScanRequests,const FScanDir::FInherited & ParentData)
```

AST · строки 1314–1354

```
1316 Вызывает check(MountDir)
1317 Если (bIsComplete)
1319   Завершает вызов без значения
1322 Объявляет — bool bScanThis = ShouldScan(ParentData);
1323 Если (bScanThis)
1325   Вызывает OutScanRequests.Add(FScanDirAndParentData{ this, ParentData })
1328 Объявляет — bool bAllSubDirsComplete = true;
1329 Если (SubDirs.Num())
1331   Объявляет — FInherited ParentDataForSubDirs(ParentData, DirectData);
1332   Объявляет — TArray<TRefCountPtr<FScanDir>> CopySubDirs = SubDirs;
1333   Перебор — for (const TRefCountPtr<FScanDir>& SubDir : CopySubDirs)
1335     Если (SubDir->bIsComplete)
1337       Переходит к следующей итерации — continue;
1339     Объявляет — int32 PreviousCount = OutScanRequests.Num();
1340     Вызывает SubDir->Update(OutScanRequests, ParentDataForSubDirs)
1341     Объявляет — bool bSubDirComplete = SubDir->IsComplete();
1342     Вызывает check(OutScanRequests.Num() > PreviousCount || bSubDirComplete)
1343     Обновляет bAllSubDirsComplete операцией &= с bSubDirComplete
1347 Если (bScanThis || !bAllSubDirsComplete)
1349   Завершает вызов без значения
1352 Вызывает SetComplete(true)
```

<a id="sym-1174422"></a>

## UE::AssetDataGather::Private::FScanDir::GetFirstIncompleteScanDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1356 · function

```
FScanDir * UE::AssetDataGather::Private::FScanDir::GetFirstIncompleteScanDir()
```

AST · строки 1356–1371

```
1358 Перебор — for (const TRefCountPtr<FScanDir>& SubDir : SubDirs)
1360   Объявляет — FScanDir* Result = SubDir->GetFirstIncompleteScanDir();
1361   Если (Result)
1363     Возвращает Result
1366 Если (!bIsComplete)
1368   Возвращает this
1370 Возвращает nullptr
```

<a id="sym-1174423"></a>

## UE::AssetDataGather::Private::FScanDir::IsScanInFlight

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1373 · function

```
bool UE::AssetDataGather::Private::FScanDir::IsScanInFlight() const
```

AST · строки 1373–1376

```
1375 Возвращает bScanInFlight
```

<a id="sym-1174424"></a>

## UE::AssetDataGather::Private::FScanDir::SetScanInFlight

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1378 · function

```
void UE::AssetDataGather::Private::FScanDir::SetScanInFlight(bool bInScanInFlight)
```

Выполняет присваивание bScanInFlight из bInScanInFlight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1378–1381

```
1380 Записывает в bScanInFlight значение bInScanInFlight
```

<a id="sym-1174425"></a>

## UE::AssetDataGather::Private::FScanDir::IsScanInFlightInvalidated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1383 · function

```
bool UE::AssetDataGather::Private::FScanDir::IsScanInFlightInvalidated() const
```

AST · строки 1383–1386

```
1385 Возвращает bScanInFlightInvalidated
```

<a id="sym-1174426"></a>

## UE::AssetDataGather::Private::FScanDir::SetScanInFlightInvalidated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1388 · function

```
void UE::AssetDataGather::Private::FScanDir::SetScanInFlightInvalidated(bool bInvalidated)
```

Выполняет присваивание bScanInFlightInvalidated из bInvalidated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1388–1391

```
1390 Записывает в bScanInFlightInvalidated значение bInvalidated
```

<a id="sym-1174427"></a>

## UE::AssetDataGather::Private::FScanDir::MarkDirty

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1393 · function

```
void UE::AssetDataGather::Private::FScanDir::MarkDirty(bool bMarkDescendents)
```

AST · строки 1393–1405

```
1395 Если (bMarkDescendents)
1397   Вызывает ForEachDescendent([](FScanDir& Descendent) { Descendent.SetComplete(false); })
1399 Объявляет — FScanDir* Current = this;
1400 Цикл с условием — while (Current)
1402   Вызывает Current->SetComplete(false)
1403   Записывает в Current значение Current->Parent
```

<a id="sym-1174428"></a>

## UE::AssetDataGather::Private::FScanDir::MarkDirty::__anone94915670702

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1397 · function

```
UE::AssetDataGather::Private::FScanDir::MarkDirty::__anone94915670702(FScanDir& Descendent)
```

Лямбда AST · строки 1397–1397

```
1397 Захват лямбды — []
1397 Вызывает Descendent.SetComplete(false)
```

<a id="sym-1174429"></a>

## UE::AssetDataGather::Private::FScanDir::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1407 · function

```
void UE::AssetDataGather::Private::FScanDir::Shrink()
```

AST · строки 1407–1412

```
1409 Вызывает ForEachSubDir([](FScanDir& SubDir) {SubDir.Shrink(); })
1410 Вызывает SubDirs.Shrink()
1411 Вызывает AlreadyScannedFiles.Shrink()
```

<a id="sym-1174430"></a>

## UE::AssetDataGather::Private::FScanDir::Shrink::__anone94915670802

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1409 · function

```
UE::AssetDataGather::Private::FScanDir::Shrink::__anone94915670802(FScanDir& SubDir)
```

Лямбда AST · строки 1409–1409

```
1409 Захват лямбды — []
1409 Вызывает SubDir.Shrink()
```

<a id="sym-1174431"></a>

## UE::AssetDataGather::Private::FScanDir::SetComplete

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1415 · function

```
void UE::AssetDataGather::Private::FScanDir::SetComplete(bool bInIsComplete)
```

AST · строки 1415–1447

```
1417 Если (!MountDir || bIsComplete == bInIsComplete)
1419   Завершает вызов без значения
1422 Записывает в bIsComplete значение bInIsComplete
1423 Если (bIsComplete)
1425   Вызывает MountDir->GetDiscovery().NumDirectoriesToScan.Decrement()
1429   Если ((Parent != nullptr && Parent->bHasScanned) && !HasPersistentSettings() && SubDirs.IsEmpty())
1431     Вызывает Parent->RemoveSubDir(GetRelPath())
1433     Завершает вызов без значения
1436 Иначе
1438   Объявляет — FAssetDataDiscovery& Discovery = MountDir->GetDiscovery();
1444   Вызывает Discovery.SetIsIdle(false)
1445   Вызывает Discovery.NumDirectoriesToScan.Increment()
```

<a id="sym-1174432"></a>

## UE::AssetDataGather::Private::FScanDir::HasPersistentSettings

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1449 · function

```
bool UE::AssetDataGather::Private::FScanDir::HasPersistentSettings() const
```

Возвращает результат DirectData.HasSetting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1449–1452

```
1451 Возвращает DirectData.HasSetting()
```

<a id="sym-1174433"></a>

## UE::AssetDataGather::Private::FScanDir::FindSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1454 · function

```
FScanDir * UE::AssetDataGather::Private::FScanDir::FindSubDir(FStringView SubDirBaseName)
```

AST · строки 1454–1465

```
1456 Объявляет — int32 Index = FindLowerBoundSubDir(SubDirBaseName);
1457 Если (Index == SubDirs.Num() || !FPathViews::Equals(SubDirs[Index]->GetRelPath(), SubDirBaseName))
1459   Возвращает nullptr
1461 Иначе
1463   Возвращает SubDirs[Index].GetReference()
```

<a id="sym-1174434"></a>

## UE::AssetDataGather::Private::FScanDir::FindSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1467 · function

```
const FScanDir * UE::AssetDataGather::Private::FScanDir::FindSubDir(FStringView SubDirBaseName) const
```

AST · строки 1467–1470

```
1469 Возвращает const_cast<FScanDir*>(this)->FindSubDir(SubDirBaseName)
```

<a id="sym-1174435"></a>

## UE::AssetDataGather::Private::FScanDir::FindOrAddSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1472 · function

```
FScanDir & UE::AssetDataGather::Private::FScanDir::FindOrAddSubDir(FStringView SubDirBaseName)
```

Границы Ctags · строки 1472–1486

```
1475 Вызывает check(MountDir != nullptr)
1477 Объявляет — int32 Index = FindLowerBoundSubDir(SubDirBaseName);
1478 Если (Index == SubDirs.Num() || !FPathViews::Equals(SubDirs[Index]->GetRelPath(), SubDirBaseName))
1480   Возвращает *SubDirs.EmplaceAt_GetRef(Index, new FScanDir(*MountDir, this, SubDirBaseName))
1482 Иначе
1484   Возвращает *SubDirs[Index]
```

<a id="sym-1174436"></a>

## UE::AssetDataGather::Private::FScanDir::RemoveSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1488 · function

```
void UE::AssetDataGather::Private::FScanDir::RemoveSubDir(FStringView SubDirBaseName)
```

AST · строки 1488–1497

```
1490 Объявляет — int32 Index = FindLowerBoundSubDir(SubDirBaseName);
1491 Если (Index < SubDirs.Num() && FPathViews::Equals(SubDirs[Index]->GetRelPath(), SubDirBaseName))
1494   Вызывает SubDirs[Index]->Shutdown()
1495   Вызывает SubDirs.RemoveAt(Index)
```

<a id="sym-1174437"></a>

## UE::AssetDataGather::Private::FScanDir::FindLowerBoundSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1499 · function

```
int32 UE::AssetDataGather::Private::FScanDir::FindLowerBoundSubDir(FStringView SubDirBaseName)
```

AST · строки 1499–1507

```
1501 Возвращает Algo::LowerBound(SubDirs, SubDirBaseName, [](const TRefCountPtr<FScanDir>& SubDir, FStringView BaseName) { return FPathViews::Less(SubDir->GetRelPath(), BaseName); } )
```

<a id="sym-1174438"></a>

## UE::AssetDataGather::Private::FScanDir::FindLowerBoundSubDir::__anone94915670902

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1503 · function

```
UE::AssetDataGather::Private::FScanDir::FindLowerBoundSubDir::__anone94915670902(const TRefCountPtr<FScanDir>& SubDir, FStringView BaseName)
```

Лямбда AST · строки 1503–1505

```
1502 Захват лямбды — []
1504 Возвращает FPathViews::Less(SubDir->GetRelPath(), BaseName)
```

<a id="sym-1174439"></a>

## UE::AssetDataGather::Private::FScanDir::ForEachSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1510 · function

```
void UE::AssetDataGather::Private::FScanDir::ForEachSubDir(const CallbackType & Callback)
```

AST · строки 1510–1516

```
1512 Перебор — for (TRefCountPtr<FScanDir>& Ptr : SubDirs)
1514   Вызывает Callback(*Ptr)
```

<a id="sym-1174440"></a>

## UE::AssetDataGather::Private::FScanDir::ForEachDescendent

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1520 · function

```
void UE::AssetDataGather::Private::FScanDir::ForEachDescendent(const CallbackType & Callback)
```

AST · строки 1520–1538

```
1522 Объявляет — TArray<TPair<FScanDir*, int32>, TInlineAllocator<10>> Stack;
1523 Вызывает Stack.Add(TPair<FScanDir*, int32>(this, 0))
1524 Цикл с условием — while (Stack.Num())
1526   Объявляет — TPair<FScanDir*, int32>& Top = Stack.Last();
1527   Объявляет — FScanDir* ParentOnStack = Top.Get<0>();
1528   Объявляет — int32& NextIndex = Top.Get<1>();
1529   Если (NextIndex == ParentOnStack->SubDirs.Num())
1531     Вызывает Stack.SetNum(Stack.Num() - 1, EAllowShrinking::No)
1532     Переходит к следующей итерации — continue;
1534   Объявляет — FScanDir* Child = ParentOnStack->SubDirs[NextIndex++];
1535   Вызывает Callback(*Child)
1536   Вызывает Stack.Add(TPair<FScanDir*, int32>(Child, 0))
```

<a id="sym-1174441"></a>

## UE::AssetDataGather::Private::FMountDir::FMountDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1540 · function

```
UE::AssetDataGather::Private::FMountDir::FMountDir(FAssetDataDiscovery & InDiscovery,FStringView InLocalAbsPath,FStringView InLongPackageName)
```

AST · строки 1540–1547

```
1541 Инициализирует — : LocalAbsPath(InLocalAbsPath) , LongPackageName(InLongPackageName) , Discovery(InDiscovery)
1545 Записывает в Root значение new FScanDir(*this, nullptr, FStringView())
1546 Вызывает UpdateDenyList()
```

<a id="sym-1174442"></a>

## UE::AssetDataGather::Private::FMountDir::~FMountDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1549 · function

```
UE::AssetDataGather::Private::FMountDir::~FMountDir()
```

AST · строки 1549–1554

```
1552 Вызывает Root->Shutdown()
1553 Вызывает Root.SafeRelease()
```

<a id="sym-1174443"></a>

## UE::AssetDataGather::Private::FMountDir::GetLocalAbsPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1556 · function

```
FStringView UE::AssetDataGather::Private::FMountDir::GetLocalAbsPath() const
```

AST · строки 1556–1559

```
1558 Возвращает LocalAbsPath
```

<a id="sym-1174444"></a>

## UE::AssetDataGather::Private::FMountDir::GetLongPackageName

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1561 · function

```
FStringView UE::AssetDataGather::Private::FMountDir::GetLongPackageName() const
```

AST · строки 1561–1564

```
1563 Возвращает LongPackageName
```

<a id="sym-1174445"></a>

## UE::AssetDataGather::Private::FMountDir::GetDiscovery

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1566 · function

```
FAssetDataDiscovery & UE::AssetDataGather::Private::FMountDir::GetDiscovery() const
```

Границы Ctags · строки 1566–1569

```
1568 Возвращает Discovery
```

<a id="sym-1174446"></a>

## UE::AssetDataGather::Private::FMountDir::GetControllingDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1571 · function

```
FScanDir * UE::AssetDataGather::Private::FMountDir::GetControllingDir(FStringView InLocalAbsPath,bool bIsDirectory,FScanDir::FInherited & OutData,FString & OutRelPath)
```

AST · строки 1571–1581

```
1574 Объявляет — FStringView RemainingPath;
1575 Если (!FPathViews::TryMakeChildPathRelativeTo(InLocalAbsPath, GetLocalAbsPath(), RemainingPath))
1577   Возвращает nullptr
1579 Возвращает Root->GetControllingDir(RemainingPath, bIsDirectory, FScanDir::FInherited() /* ParentData */, OutData, OutRelPath)
```

<a id="sym-1174447"></a>

## UE::AssetDataGather::Private::FMountDir::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1583 · function

```
SIZE_T UE::AssetDataGather::Private::FMountDir::GetAllocatedSize() const
```

AST · строки 1583–1599

```
1585 Объявляет — SIZE_T Result = sizeof(*Root);
1586 Обновляет Result операцией += с Root->GetAllocatedSize()
1587 Обновляет Result операцией += с ChildMountPaths.GetAllocatedSize()
1588 Перебор — for (const FString& Value : ChildMountPaths)
1590   Обновляет Result операцией += с Value.GetAllocatedSize()
1592 Обновляет Result операцией += с LongPackageName.GetAllocatedSize()
1593 Обновляет Result операцией += с RelPathsDenyList.GetAllocatedSize()
1594 Перебор — for (const FString& Value : RelPathsDenyList)
1596   Обновляет Result операцией += с Value.GetAllocatedSize()
1598 Возвращает Result
```

<a id="sym-1174448"></a>

## UE::AssetDataGather::Private::FMountDir::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1601 · function

```
void UE::AssetDataGather::Private::FMountDir::Shrink()
```

AST · строки 1601–1606

```
1603 Вызывает Root->Shrink()
1604 Вызывает ChildMountPaths.Shrink()
1605 Вызывает RelPathsDenyList.Shrink()
```

<a id="sym-1174449"></a>

## UE::AssetDataGather::Private::FMountDir::IsComplete

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1608 · function

```
bool UE::AssetDataGather::Private::FMountDir::IsComplete() const
```

Возвращает результат Root->IsComplete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1608–1611

```
1610 Возвращает Root->IsComplete()
```

<a id="sym-1174450"></a>

## UE::AssetDataGather::Private::FMountDir::GetMonitorData

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1613 · function

```
void UE::AssetDataGather::Private::FMountDir::GetMonitorData(FStringView InLocalAbsPath,FScanDir::FInherited & OutData) const
```

AST · строки 1613–1623

```
1615 Объявляет — FStringView QueryRelPath;
1616 Если (!ensure(FPathViews::TryMakeChildPathRelativeTo(InLocalAbsPath, GetLocalAbsPath(), QueryRelPath)))
1618   Записывает в OutData значение FScanDir::FInherited()
1619   Завершает вызов без значения
1622 Возвращает Root->GetMonitorData(QueryRelPath, FScanDir::FInherited() /* ParentData */, OutData)
```

<a id="sym-1174451"></a>

## UE::AssetDataGather::Private::FMountDir::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1625 · function

```
bool UE::AssetDataGather::Private::FMountDir::IsMonitored(FStringView InLocalAbsPath) const
```

AST · строки 1625–1630

```
1627 Объявляет — FScanDir::FInherited MonitorData;
1628 Вызывает GetMonitorData(InLocalAbsPath, MonitorData)
1629 Возвращает MonitorData.IsMonitored()
```

<a id="sym-1174452"></a>

## UE::AssetDataGather::Private::FMountDir::TrySetDirectoryProperties

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1632 · function

```
void UE::AssetDataGather::Private::FMountDir::TrySetDirectoryProperties(FPathExistence & QueryPath,const FSetPathProperties & InProperties,FScanDirAndParentData * OutControllingDir,FStringView * OutControllingDirRelPath,bool * bOutMadeChanges)
```

AST · строки 1632–1686

```
1635 Если (OutControllingDir)
1637   Вызывает OutControllingDir->ScanDir.SafeRelease()
1638   Записывает в OutControllingDir->ParentData значение FScanDir::FInherited()
1640 Если (OutControllingDirRelPath)
1642   Записывает в *OutControllingDirRelPath значение FStringView()
1644 Если (bOutMadeChanges)
1646   Записывает в *bOutMadeChanges значение false
1649 Объявляет — FStringView RelPath;
1650 Если (!ensure(FPathViews::TryMakeChildPathRelativeTo(QueryPath.GetLocalAbsPath(), GetLocalAbsPath(), RelPath)))
1652   Завершает вызов без значения
1654 Если (InProperties.IgnoreDenyList.IsSet())
1656   Если (!ensure(!IsChildMountPath(RelPath)))
1662     Объявляет — FSetPathProperties NewProperties(InProperties);
1663     Вызывает NewProperties.IgnoreDenyList.Reset()
1664     Возвращает TrySetDirectoryProperties(QueryPath, NewProperties, OutControllingDir, OutControllingDirRelPath, bOutMadeChanges)
1668 Объявляет — FScanDirAndParentData PlaceHolderOutControllingDir;
1669 Объявляет — FStringView PlaceholderOutControllingDirRelPath;
1670 Объявляет — bool bPlaceholderOutMadeChanges = false;
1671 Если (!OutControllingDir)
1673   Записывает в OutControllingDir значение &PlaceHolderOutControllingDir
1675 Если (!OutControllingDirRelPath)
1677   Записывает в OutControllingDirRelPath значение &PlaceholderOutControllingDirRelPath
1679 Если (!bOutMadeChanges)
1681   Записывает в bOutMadeChanges значение &bPlaceholderOutMadeChanges
1683 Объявляет — FScanDir::FInherited ParentData;
1684 Вызывает Root->TrySetDirectoryProperties(QueryPath, RelPath, ParentData, InProperties, *OutControllingDir, *OutControllingDirRelPath, *bOutMadeChanges)
```

<a id="sym-1174453"></a>

## UE::AssetDataGather::Private::FMountDir::UpdateDenyList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1688 · function

```
void UE::AssetDataGather::Private::FMountDir::UpdateDenyList()
```

AST · строки 1688–1765

```
1690 Объявляет — TSet<FString> RemovedDenyLists;
1691 Перебор — for (const FString& Old : RelPathsDenyList)
1693   Вызывает RemovedDenyLists.Add(Old)
1696 Вызывает RelPathsDenyList.Empty(Discovery.MountRelativePathsDenyList.Num())
1697 Перебор — for (const FString& DenyListEntry : Discovery.LongPackageNamesDenyList)
1699   Объявляет — FStringView MountRelPath;
1700   Если (FPathViews::TryMakeChildPathRelativeTo(DenyListEntry, LongPackageName, MountRelPath))
1703     Вызывает RelPathsDenyList.Emplace(MountRelPath)
1706 Перебор — for (const FString& MountRelPath : Discovery.MountRelativePathsDenyList)
1708   Вызывает RelPathsDenyList.Emplace(MountRelPath)
1710 Перебор — for (const FString& ChildPath : ChildMountPaths)
1712   Вызывает RelPathsDenyList.Emplace(ChildPath)
1715 Объявляет — TSet<FString> AddedDenyListPaths;
1716 Перебор — for (const FString& New : RelPathsDenyList)
1718   Если (!RemovedDenyLists.Remove(New))
1720     Вызывает AddedDenyListPaths.Add(New)
1724 Объявляет — TStringBuilder<256> AbsPathDenyList;
1725 Объявляет — IFileManager& FileManager = IFileManager::Get();
1726 Объявляет — FSetPathProperties ChangeDenyList;
1727 Объявляет — FScanDir::FInherited ParentData;
1728 Записывает в ChangeDenyList.MatchesDenyList значение true
1729 Перебор — for (const FString& RelPath : AddedDenyListPaths)
1731   Вызывает AbsPathDenyList.Reset()
1732   Операция — AbsPathDenyList << LocalAbsPath
1733   Вызывает FPathViews::AppendPath(AbsPathDenyList, RelPath)
1734   Если (FileManager.DirectoryExists(AbsPathDenyList.ToString()))
1736     Объявляет — FScanDirAndParentData UnusedControllingDir;
1737     Объявляет — FStringView UnusedControllingDirRelPath;
1738     Объявляет — bool bUnusedMadeChanges = false;
1740     Объявляет — FPathExistence QueryPath(AbsPathDenyList);
1741     Вызывает QueryPath.SetConfirmedExists(true)
1743     Вызывает Root->TrySetDirectoryProperties(QueryPath, RelPath, ParentData, ChangeDenyList, UnusedControllingDir, UnusedControllingDirRelPath, bUnusedMadeChanges)
1747 Записывает в ChangeDenyList.MatchesDenyList значение false
1748 Перебор — for (const FString& RelPath : RemovedDenyLists)
1750   Объявляет — FScanDirAndParentData UnusedControllingDir;
1751   Объявляет — FStringView UnusedControllingDirRelPath;
1752   Объявляет — bool bUnusedMadeChanges = false;
1754   Вызывает AbsPathDenyList.Reset()
1755   Операция — AbsPathDenyList << LocalAbsPath
1756   Вызывает FPathViews::AppendPath(AbsPathDenyList, RelPath)
1760   Объявляет — FPathExistence QueryPath(AbsPathDenyList);
1762   Вызывает Root->TrySetDirectoryProperties(QueryPath, RelPath, ParentData, ChangeDenyList, UnusedControllingDir, UnusedControllingDirRelPath, bUnusedMadeChanges)
```

<a id="sym-1174454"></a>

## UE::AssetDataGather::Private::FMountDir::Update

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1767 · function

```
void UE::AssetDataGather::Private::FMountDir::Update(TArray<FScanDirAndParentData> & OutScanRequests)
```

AST · строки 1767–1771

```
1769 Объявляет — FScanDir::FInherited ParentData = FScanDir::FInherited();
1770 Вызывает Root->Update(OutScanRequests, ParentData)
```

<a id="sym-1174455"></a>

## UE::AssetDataGather::Private::FMountDir::GetFirstIncompleteScanDir

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1773 · function

```
FScanDir * UE::AssetDataGather::Private::FMountDir::GetFirstIncompleteScanDir()
```

Возвращает результат Root->GetFirstIncompleteScanDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1773–1776

```
1775 Возвращает Root->GetFirstIncompleteScanDir()
```

<a id="sym-1174456"></a>

## UE::AssetDataGather::Private::FMountDir::SetHasStartedScanning

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1778 · function

```
void UE::AssetDataGather::Private::FMountDir::SetHasStartedScanning()
```

Выполняет присваивание bHasStartedScanning из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1778–1781

```
1780 Записывает в bHasStartedScanning значение true
```

<a id="sym-1174457"></a>

## UE::AssetDataGather::Private::FMountDir::AddChildMount

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1783 · function

```
void UE::AssetDataGather::Private::FMountDir::AddChildMount(FMountDir * ChildMount)
```

AST · строки 1783–1804

```
1785 Если (!ChildMount)
1787   Завершает вызов без значения
1789 Объявляет — FStringView RelPath;
1790 Если (!FPathViews::TryMakeChildPathRelativeTo(ChildMount->GetLocalAbsPath(), LocalAbsPath, RelPath))
1792   Завершает вызов без значения
1794 Вызывает AddChildMountPath(RelPath)
1795 Если (bHasStartedScanning)
1797   Вызывает UE_LOGF(LogAssetRegistry, Warning, "AssetDataGatherer directory %.*ls has already started scanning when a new mountpoint was added under it at %.*ls. " "Assets in the new mount point may exist twice in the AssetRegistry under two different package names.", LocalAbsPath.Len(), *LocalAbsPath, ChildMount->LocalAbsPath.Len(), *ChildMount->LocalAbsPath)
1802 Вызывает UpdateDenyList()
1803 Вызывает MarkDirty(RelPath)
```

<a id="sym-1174458"></a>

## UE::AssetDataGather::Private::FMountDir::RemoveChildMount

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1806 · function

```
void UE::AssetDataGather::Private::FMountDir::RemoveChildMount(FMountDir * ChildMount)
```

AST · строки 1806–1830

```
1808 Если (!ChildMount)
1810   Завершает вызов без значения
1812 Объявляет — FStringView RelPath;
1813 Если (!FPathViews::TryMakeChildPathRelativeTo(ChildMount->GetLocalAbsPath(), LocalAbsPath, RelPath))
1815   Завершает вызов без значения
1817 Если (!RemoveChildMountPath(RelPath))
1819   Завершает вызов без значения
1821 Если (ChildMount->bHasStartedScanning)
1823   Вызывает UE_LOGF(LogAssetRegistry, Warning, "AssetDataGatherer directory %.*ls has already started scanning when it was removed and merged into its parent mount at %.*ls. " "Assets in the new mount point may exist twice in the AssetRegistry under two different package names.", ChildMount->LocalAbsPath.Len(), *ChildMount->LocalAbsPath, LocalAbsPath.Len(), *LocalAbsPath)
1828 Вызывает UpdateDenyList()
1829 Вызывает MarkDirty(RelPath)
```

<a id="sym-1174459"></a>

## UE::AssetDataGather::Private::FMountDir::OnDestroyClearChildMounts

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1832 · function

```
void UE::AssetDataGather::Private::FMountDir::OnDestroyClearChildMounts()
```

Передаёт управление ChildMountPaths.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1832–1835

```
1834 Вызывает ChildMountPaths.Empty()
```

<a id="sym-1174460"></a>

## UE::AssetDataGather::Private::FMountDir::SetParentMount

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1837 · function

```
void UE::AssetDataGather::Private::FMountDir::SetParentMount(FMountDir * Parent)
```

Выполняет присваивание ParentMount из Parent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1837–1840

```
1839 Записывает в ParentMount значение Parent
```

<a id="sym-1174461"></a>

## UE::AssetDataGather::Private::FMountDir::GetParentMount

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1842 · function

```
FMountDir * UE::AssetDataGather::Private::FMountDir::GetParentMount() const
```

AST · строки 1842–1845

```
1844 Возвращает ParentMount
```

<a id="sym-1174462"></a>

## UE::AssetDataGather::Private::FMountDir::GetChildMounts

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1847 · function

```
TArray<FMountDir * > UE::AssetDataGather::Private::FMountDir::GetChildMounts() const
```

AST · строки 1847–1863

```
1850 Объявляет — TArray<FMountDir*> Result;
1851 Перебор — for (const FString& ChildPath : ChildMountPaths)
1853   Объявляет — TStringBuilder<256> ChildAbsPath;
1854   Операция — ChildAbsPath << LocalAbsPath
1855   Вызывает FPathViews::AppendPath(ChildAbsPath, ChildPath)
1856   Объявляет — FMountDir* ChildMount = Discovery.FindMountPoint(ChildAbsPath);
1857   Если (ensure(ChildMount))
1859     Вызывает Result.Add(ChildMount)
1862 Возвращает Result
```

<a id="sym-1174463"></a>

## UE::AssetDataGather::Private::FMountDir::MarkDirty

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1865 · function

```
void UE::AssetDataGather::Private::FMountDir::MarkDirty(FStringView MountRelPath)
```

AST · строки 1865–1879

```
1867 Объявляет — FScanDir::FInherited UnusedMonitorData;
1868 Объявляет — FString ControlRelPath;
1869 Объявляет — FScanDir* ScanDir = Root->GetControllingDir(MountRelPath, true /* bIsDirectory */, FScanDir::FInherited() /* ParentData */, UnusedMonitorData, ControlRelPath);
1871 Если (ScanDir)
1876   Объявляет — bool bDirtyAllDescendents = ControlRelPath.IsEmpty();
1877   Вызывает ScanDir->MarkDirty(bDirtyAllDescendents)
```

<a id="sym-1174464"></a>

## UE::AssetDataGather::Private::FMountDir::AddChildMountPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1881 · function

```
void UE::AssetDataGather::Private::FMountDir::AddChildMountPath(FStringView MountRelPath)
```

AST · строки 1881–1888

```
1883 Объявляет — FString* ExistingPath = ChildMountPaths.FindByPredicate([&MountRelPath](const FString& ChildPath) { return FPathViews::Equals(ChildPath, MountRelPath); });
1884 Если (!ExistingPath)
1886   Вызывает ChildMountPaths.Emplace(MountRelPath)
```

<a id="sym-1174465"></a>

## UE::AssetDataGather::Private::FMountDir::AddChildMountPath::__anone94915670a02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1883 · function

```
UE::AssetDataGather::Private::FMountDir::AddChildMountPath::__anone94915670a02(const FString& ChildPath)
```

Лямбда AST · строки 1883–1883

```
1883 Захват лямбды — [&MountRelPath]
1883 Возвращает FPathViews::Equals(ChildPath, MountRelPath)
```

<a id="sym-1174466"></a>

## UE::AssetDataGather::Private::FMountDir::RemoveChildMountPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1890 · function

```
bool UE::AssetDataGather::Private::FMountDir::RemoveChildMountPath(FStringView MountRelPath)
```

AST · строки 1890–1893

```
1892 Возвращает ChildMountPaths.RemoveAllSwap([MountRelPath](const FString& ChildPath) { return FPathViews::Equals(ChildPath, MountRelPath); }) != 0
```

<a id="sym-1174467"></a>

## UE::AssetDataGather::Private::FMountDir::RemoveChildMountPath::__anone94915670b02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1892 · function

```
UE::AssetDataGather::Private::FMountDir::RemoveChildMountPath::__anone94915670b02(const FString& ChildPath)
```

Лямбда AST · строки 1892–1892

```
1892 Захват лямбды — [MountRelPath]
1892 Возвращает FPathViews::Equals(ChildPath, MountRelPath)
```

<a id="sym-1174468"></a>

## UE::AssetDataGather::Private::FMountDir::IsChildMountPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1895 · function

```
bool UE::AssetDataGather::Private::FMountDir::IsChildMountPath(FStringView MountRelPath) const
```

AST · строки 1895–1905

```
1897 Перебор — for (const FString& ChildPath : ChildMountPaths)
1899   Если (FPathViews::IsParentPathOf(ChildPath, MountRelPath))
1901     Возвращает true
1904 Возвращает false
```

<a id="sym-1174469"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FAssetDataDiscovery

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1908 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::FAssetDataDiscovery()
```

AST · строки 1908–1927

```
1909 Инициализирует — : LongPackageNamesDenyList() , MountRelativePathsDenyList() , Thread(nullptr) , bIsIdle(false) , IsStopped(0) , IsPaused(0) , NumDirectoriesToScan(0)
1917 Вызывает GGatherSettings.Initialize()
1918 Записывает в bAsyncEnabled значение GGatherSettings.IsAsyncEnabled()
1920 Если (FConfigFile* EngineIni = GConfig->FindConfigFile(GEngineIni))
1922   Вызывает EngineIni->GetArray(TEXT("AssetRegistry"), TEXT("BlacklistPackagePathScanFilters"), LongPackageNamesDenyList)
1923   Вызывает EngineIni->GetArray(TEXT("AssetRegistry"), TEXT("BlacklistContentSubPathScanFilters"), MountRelativePathsDenyList)
1926 Вызывает PriorityDataUpdated->Trigger()
```

<a id="sym-1174470"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::~FAssetDataDiscovery

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1929 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::~FAssetDataDiscovery()
```

AST · строки 1929–1939

```
1931 Вызывает EnsureCompletion()
1933 Перебор — for (TUniquePtr<FMountDir>& MountDir : MountDirs)
1935   Вызывает MountDir->SetParentMount(nullptr)
1936   Вызывает MountDir->OnDestroyClearChildMounts()
1938 Вызывает MountDirs.Empty()
```

<a id="sym-1174471"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::StartAsync

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1941 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::StartAsync()
```

AST · строки 1941–1948

```
1943 Если (bAsyncEnabled && !Thread)
1945   Записывает в Thread значение FRunnableThread::Create(this, TEXT("FAssetDataDiscovery"), 0, TPri_BelowNormal)
1946   Вызывает checkf(Thread, TEXT("Failed to create asset data discovery thread"))
```

<a id="sym-1174472"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsSynchronous

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1950 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsSynchronous() const
```

Результат определяет оператор == для левого операнда Thread и правого операнда nullptr.

AST · строки 1950–1953

```
1952 Возвращает Thread == nullptr
```

<a id="sym-1174473"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Init

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1955 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1955–1958

```
1957 Возвращает true
```

<a id="sym-1174474"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Run

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 1960 · function

```
uint32 UE::AssetDataGather::Private::FAssetDataDiscovery::Run()
```

AST · строки 1960–2002

```
1962 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
1963 Объявляет — constexpr float IdleSleepTime = 0.1f;
1965 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(TreeLock)
1966 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
1967 Цикл с условием — while (!IsStopped)
1969   Объявляет — bool bTickOwner = false;
1970   Цикл с условием — while (!IsStopped && !bIsIdle && !IsPaused)
1972     Если (!bTickOwner)
1974       Если (TickOwner.TryTakeOwnership(TreeLock))
1976         Записывает в bTickOwner значение true
1979     Если (bTickOwner)
1981       Вызывает TickInternal(true /* bTickAll */)
1983     Иначе
1985       Вызывает FPlatformProcess::Sleep(IdleSleepTime)
1988   Если (bTickOwner)
1990     Вызывает TickOwner.ReleaseOwnershipChecked(TreeLock)
1991     Записывает в bTickOwner значение false
1994   Цикл с условием — while (!IsStopped && (IsPaused || bIsIdle))
1998     Вызывает FPlatformProcess::Sleep(IdleSleepTime)
2001 Возвращает 0
```

<a id="sym-1174475"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FScopedPause::FScopedPause

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2004 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::FScopedPause::FScopedPause(const FAssetDataDiscovery & InOwner)
```

Границы Ctags · строки 2004–2017

```
2007 Если (!Owner.IsSynchronous())
2009   Операция — Owner.IsPaused++
2011 Цикл с условием — while (!Owner.TickOwner.TryTakeOwnership(Owner.TreeLock))
2013   Вызывает check(!Owner.TickOwner.IsOwnedByCurrentThread())
2014   Объявляет — constexpr float BlockingSleepTime = 0.001f;
2015   Вызывает FPlatformProcess::Sleep(BlockingSleepTime)
```

<a id="sym-1174476"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FScopedPause::~FScopedPause

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2019 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::FScopedPause::~FScopedPause()
```

Границы Ctags · строки 2019–2027

```
2021 Вызывает Owner.TickOwner.ReleaseOwnershipChecked(Owner.TreeLock)
2022 Если (!Owner.IsSynchronous())
2024   Вызывает check(Owner.IsPaused > 0)
2025   Операция — Owner.IsPaused--
```

<a id="sym-1174477"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Stop

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2029 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::Stop()
```

AST · строки 2029–2032

```
2031 Операция — IsStopped++
```

<a id="sym-1174478"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Exit

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2034 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::Exit()
```

AST · строки 2034–2036

```
2035 Пустое тело функции.
```

<a id="sym-1174479"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::EnsureCompletion

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2038 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::EnsureCompletion()
```

AST · строки 2038–2048

```
2040 Вызывает Stop()
2042 Если (Thread != nullptr)
2044   Вызывает Thread->WaitForCompletion()
2045   Операция — delete Thread
2046   Записывает в Thread значение nullptr
```

<a id="sym-1174480"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnInitialSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2050 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnInitialSearchCompleted()
```

AST · строки 2050–2054

```
2052 Вызывает Cache.SaveCache()
2053 Вызывает Cache.Shutdown()
```

<a id="sym-1174481"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnAdditionalMountSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2056 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnAdditionalMountSearchCompleted()
```

AST · строки 2056–2060

```
2057 Пустое тело функции.
```

<a id="sym-1174482"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2062 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal(bool bTickAll)
```

AST с фрагментами · строки 2062–2540

```
2064 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
2065 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
2066 Вызывает check(TickOwner.IsOwnedByCurrentThread())
2068 Если (!Cache.IsInitialized())
2070   Вызывает Cache.LoadAndUpdateCache()
2073 Объявляет — TArray<FScanDirAndParentData> ScanRequests;
2074 Объявляет — TStringBuilder<128> DirMountRelPath;
2076 Объявляет — int32 LocalNumCachedDirectories = 0;
2077 Объявляет — int32 DirToScanDatasNum = 0;
2078 Объявляет — bool bUpdatedPriorityData = false;
2079 Объявляет — double TickStartTime = FPlatformTime::Seconds();
2080 Операция — ON_SCOPE_EXIT { if (TickStartTime >= 0.) { CurrentDiscoveryTime += FPlatformTime::Seconds() - TickStartTime; TickStartTime = -1.; } }
2088 Цикл — for (;;)
2091   Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
2094   Объявляет — int32 NumScanned = 0;
2095   Если (DirToScanDatasNum > 0)
2097     Перебор — for (FDirToScanData& Data : TArrayView<FDirToScanData>(DirToScanDatas.GetData(), DirToScanDatasNum))
2099       Если (Data.bScanned)
2101         Операция — ++NumScanned
2102         Объявляет — TArrayView<FDiscoveredPathData> LocalSubDirs(Data.IteratedSubDirs.GetData(), Data.NumIteratedDirs);
2103         Объявляет — TArrayView<FDiscoveredPathData> LocalDiscoveredFiles(Data.IteratedFiles.GetData(), Data.NumIteratedFiles);
2104         Если (!Data.ScanDir->IsValid())
2108         Иначе
2108           Если (Data.ScanDir->IsScanInFlightInvalidated())
2112             Вызывает Data.ScanDir->SetScanInFlightInvalidated(false)
2113             Вызывает UE_LOGF(LogAssetRegistry, Display, "ScanDir %ls has been invalidated (Current State: %ls). Will not scan.", *Data.ScanDir->GetLocalAbsPath(), (Data.ScanDir->IsValid() ? TEXT("valid") : TEXT("invalid")))
2115           Иначе
2117             Вызывает Data.ScanDir->SetScanResults(Data.DirLocalAbsPath, Data.ParentData, LocalSubDirs, LocalDiscoveredFiles)
2118             Если (!LocalSubDirs.IsEmpty() || !LocalDiscoveredFiles.IsEmpty())
2120               Вызывает AddDiscovered(Data.DirLocalAbsPath, Data.DirLongPackageName, LocalSubDirs, LocalDiscoveredFiles)
2123         Вызывает Data.ScanDir->SetScanInFlight(false)
2124         Вызывает Data.ScanDir.SafeRelease()
2129     Объявляет — int32 LocalNumUncachedDirectories = NumScanned - LocalNumCachedDirectories;
2130     Записывает в DirToScanDatasNum значение 0
2132     Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
2133     Обновляет NumCachedDirectories операцией += с LocalNumCachedDirectories
2134     Обновляет NumUncachedDirectories операцией += с LocalNumUncachedDirectories
2136     Записывает в LocalNumCachedDirectories значение 0
2137     Записывает в LocalNumUncachedDirectories значение 0
2141   Объявляет — auto AddScanRequest = [this, &DirToScanDatasNum, &DirMountRelPath](FScanDirAndParentData&& ScanRequest) { if (DirToScanDatas.Num() <= DirToScanDatasNum) { // We increment DirToScanDatasNum one at a time so DirToScanDatas.Num() should always be >= to it. check(DirToScanDatas.Num() == DirToScanDatasNum); DirToScanDatas.Emplace(); } FScanDir* ScanDir = ScanRequest.ScanDir.GetReference(); FDirToScanData& ScanData = DirToScanDatas[DirToScanDatasNum++]; ScanData.Reset(); DirMountRelPath.Reset(); ScanDir->SetScanInFlight(true); FMountDir* MountDir = ScanDir->GetMountDir(); check(MountDir); ScanDir->AppendMountRelPath(DirMountRelPath); ScanData.DirLocalAbsPath << MountDir->GetLocalAbsPath(); FPathViews::AppendPath(ScanData.DirLocalAbsPath, DirMountRelPath); ScanData.DirLongPackageName << MountDir->GetLongPackageName(); FPathViews::AppendPath(ScanData.DirLongPackageName, DirMountRelPath); // The DirLocalAbsPath and DirLongPackageName need to be normalized. They are already mostly // normalized, but might have a redundant terminating separator while (FPathViews::HasRedundantTerminatingSeparator(ScanData.DirLocalAbsPath)) { ScanData.DirLocalAbsPath.RemoveSuffix(1); } while (FPathViews::HasRedundantTerminatingSeparator(ScanData.DirLongPackageName)) { ScanData.DirLongPackageName.RemoveSuffix(1); } ScanData.ScanDir = MoveTemp(ScanRequest.ScanDir); ScanData.ParentData = MoveTemp(ScanRequest.ParentData); };
2175   Объявляет — bool bExitAfterPriorityUpdate = !bTickAll && bUpdatedPriorityData;
2176   Если (!PriorityScanDirs.IsEmpty())
2178     Вызывает ScanRequests.Reset()
2179     Цикл — for (int32 PriorityIndex = 0; PriorityIndex < PriorityScanDirs.Num(); ++PriorityIndex)
2181       Объявляет — FPriorityScanDirData& PriorityData = PriorityScanDirs[PriorityIndex];
2182       Объявляет — int32 OriginalScanRequestsNum = ScanRequests.Num();
2183       Если (PriorityData.ScanDir->IsValid() && !PriorityData.ScanDir->IsComplete())
2185         Вызывает PriorityData.ScanDir->Update(ScanRequests, PriorityData.ParentData)
2187       Если (PriorityData.ScanDir->IsComplete())
2190         Вызывает check(ScanRequests.Num() == OriginalScanRequestsNum)
2191         Если (PriorityData.bReleaseWhenComplete)
2193           Записывает в PriorityData.bReleaseWhenComplete значение false
2194           Вызывает check(PriorityData.RequestCount > 0)
2195           Операция — PriorityData.RequestCount--
2196           Если (PriorityData.RequestCount == 0)
2198             Вызывает PriorityScanDirs.RemoveAtSwap(PriorityIndex)
2199             Операция — --PriorityIndex
2201           Переходит к следующей итерации — continue;
2206     Если (!bExitAfterPriorityUpdate)
2210       Вызывает Algo::Sort(ScanRequests, [](const FScanDirAndParentData & A, const FScanDirAndParentData& B) { return A.ScanDir.GetReference() < B.ScanDir.GetReference(); })
2215       Вызывает ScanRequests.SetNum(Algo::Unique(ScanRequests, [](const FScanDirAndParentData& A, const FScanDirAndParentData& B) { return A.ScanDir.GetReference() == B.ScanDir.GetReference(); }))
2221       Перебор — for (FScanDirAndParentData& ScanRequest : ScanRequests)
2223         Вызывает AddScanRequest(MoveTemp(ScanRequest))
2226     Вызывает ScanRequests.Reset()
2228   Если (bUpdatedPriorityData)
2230     Вызывает PriorityDataUpdated->Trigger()
2232   Если (bExitAfterPriorityUpdate)
2234     Завершает вызов без значения
2236   Записывает в bPriorityDirty значение false
2237   Записывает в bUpdatedPriorityData значение DirToScanDatasNum > 0
2239   Если (bTickAll && DirToScanDatasNum == 0)
2241     Вызывает ScanRequests.Reset()
2242     Вызывает UpdateAll(ScanRequests)
2243     Перебор — for (FScanDirAndParentData& ScanRequest : ScanRequests)
2245       Вызывает AddScanRequest(MoveTemp(ScanRequest))
2247     Вызывает ScanRequests.Reset()
2250   Если (DirToScanDatasNum == 0)
2252     Если (!bTickAll)
2254       Завершает вызов без значения
2257     Объявляет — int32 LocalNumDirectoriesToScan = NumDirectoriesToScan.GetValue();
2258     Если (LocalNumDirectoriesToScan != 0)
2261       Объявляет — FScanDir* Incomplete = nullptr;
2262       Перебор — for (TUniquePtr<FMountDir>& MountDir : MountDirs)
2264         Записывает в Incomplete значение MountDir->GetFirstIncompleteScanDir()
2265         Если (Incomplete)
2267           Выходит из ближайшего цикла или switch — break;
2270       Вызывает UE_LOGF(LogAssetRegistry, Warning, "FAssetDataDiscovery::SetIsIdle(true) called when NumDirectoriesToScan == %d.\n" "First incomplete scandir: %ls", LocalNumDirectoriesToScan, Incomplete ? *Incomplete->GetLocalAbsPath() : TEXT("<NoneFound>"))
2272     Вызывает SetIsIdle(true, TickStartTime)
2273     Завершает вызов без значения
2275   Вызывает SetIsIdle(false)
2281   Цикл — for (int32 DirToScanDatasIndex = 0; DirToScanDatasIndex < DirToScanDatasNum; ++DirToScanDatasIndex)
2283     Объявляет — FDirToScanData& Data = DirToScanDatas[DirToScanDatasIndex];
2284     Объявляет — FCachedDirScanDir* PathData = Cache.FindDir(Data.DirLocalAbsPath);
2285     Если (!PathData || !PathData->bCacheValid)
2287       Переходит к следующей итерации — continue;
2289     Записывает в Data.bScanned значение true
2290     Операция — ++LocalNumCachedDirectories
2292     Перебор — for (const FString& RelPath : PathData->SubDirRelPaths)
2296       Если (!FPackageName::DoesPackageNameContainInvalidCharacters(RelPath))
2298         Объявляет — int32 DirLongPackageRootNameLen = Data.DirLongPackageName.Len();
2299         Объявляет — int32 DirLocalAbsPathLen = Data.DirLocalAbsPath.Len();
2300         Операция — ON_SCOPE_EXIT { Data.DirLongPackageName.RemoveSuffix(Data.DirLongPackageName.Len() - DirLongPackageRootNameLen)
2303         Вызывает Data.DirLocalAbsPath.RemoveSuffix(Data.DirLocalAbsPath.Len() - DirLocalAbsPathLen)
2304       Операция — ;
2306       Вызывает FPathViews::AppendPath(Data.DirLongPackageName, RelPath)
2307       Вызывает FPathViews::AppendPath(Data.DirLocalAbsPath, RelPath)
2308       Если (Data.IteratedSubDirs.Num() < Data.NumIteratedDirs + 1)
2310         Вызывает check(Data.IteratedSubDirs.Num() == Data.NumIteratedDirs)
2311         Вызывает Data.IteratedSubDirs.Emplace()
2313       Вызывает Data.IteratedSubDirs[Data.NumIteratedDirs++].Assign(Data.DirLocalAbsPath, Data.DirLongPackageName, RelPath, EGatherableFileType::Directory)
2317   Перебор — for (const FCachedDirScanFile& FileData : PathData->Files)
2319     Объявляет — FStringView RelPath(FileData.RelPath);
2321     Объявляет — EGatherableFileType FileType = GetFileType(RelPath);
2324     Если (FileType != EGatherableFileType::Invalid)
2326       Объявляет — FStringView BaseName = FPathViews::GetBaseFilename(RelPath);
2327       Если (!DoesPathContainInvalidCharacters(FileType, BaseName))
2329         Объявляет — int32 DirLongPackageRootNameLen = Data.DirLongPackageName.Len();
2330         Объявляет — int32 DirLocalAbsPathLen = Data.DirLocalAbsPath.Len();
2331         Операция — ON_SCOPE_EXIT { Data.DirLongPackageName.RemoveSuffix(Data.DirLongPackageName.Len() - DirLongPackageRootNameLen)
2334         Вызывает Data.DirLocalAbsPath.RemoveSuffix(Data.DirLocalAbsPath.Len() - DirLocalAbsPathLen)
2335       Операция — ;
2337       Если (Data.IteratedFiles.Num() < Data.NumIteratedFiles + 1)
2339         Вызывает check(Data.IteratedFiles.Num() == Data.NumIteratedFiles)
2340         Вызывает Data.IteratedFiles.Emplace()
2342       Вызывает FPathViews::AppendPath(Data.DirLongPackageName, BaseName)
2343       Вызывает FPathViews::AppendPath(Data.DirLocalAbsPath, RelPath)
2344       Вызывает Data.IteratedFiles[Data.NumIteratedFiles++].Assign(Data.DirLocalAbsPath, Data.DirLongPackageName, RelPath, FileData.ModificationTime, !!FileData.bIsReadOnly, FileType)
```

<a id="sym-1174483"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670c02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2142 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670c02(FScanDirAndParentData&& ScanRequest)
```

Лямбда AST · строки 2142–2173

```
2141 Захват лямбды — [this, &DirToScanDatasNum, &DirMountRelPath]
2143 Если (DirToScanDatas.Num() <= DirToScanDatasNum)
2146   Вызывает check(DirToScanDatas.Num() == DirToScanDatasNum)
2147   Вызывает DirToScanDatas.Emplace()
2149 Объявляет — FScanDir* ScanDir = ScanRequest.ScanDir.GetReference();
2150 Объявляет — FDirToScanData& ScanData = DirToScanDatas[DirToScanDatasNum++];
2151 Вызывает ScanData.Reset()
2152 Вызывает DirMountRelPath.Reset()
2153 Вызывает ScanDir->SetScanInFlight(true)
2154 Объявляет — FMountDir* MountDir = ScanDir->GetMountDir();
2155 Вызывает check(MountDir)
2156 Вызывает ScanDir->AppendMountRelPath(DirMountRelPath)
2157 Операция — ScanData.DirLocalAbsPath << MountDir->GetLocalAbsPath()
2158 Вызывает FPathViews::AppendPath(ScanData.DirLocalAbsPath, DirMountRelPath)
2159 Операция — ScanData.DirLongPackageName << MountDir->GetLongPackageName()
2160 Вызывает FPathViews::AppendPath(ScanData.DirLongPackageName, DirMountRelPath)
2163 Цикл с условием — while (FPathViews::HasRedundantTerminatingSeparator(ScanData.DirLocalAbsPath))
2165   Вызывает ScanData.DirLocalAbsPath.RemoveSuffix(1)
2167 Цикл с условием — while (FPathViews::HasRedundantTerminatingSeparator(ScanData.DirLongPackageName))
2169   Вызывает ScanData.DirLongPackageName.RemoveSuffix(1)
2171 Записывает в ScanData.ScanDir значение MoveTemp(ScanRequest.ScanDir)
2172 Записывает в ScanData.ParentData значение MoveTemp(ScanRequest.ParentData)
```

<a id="sym-1174484"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670d02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2212 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670d02(const FScanDirAndParentData & A, const FScanDirAndParentData& B)
```

Лямбда AST · строки 2212–2214

```
2211 Захват лямбды — []
2213 Возвращает A.ScanDir.GetReference() < B.ScanDir.GetReference()
```

<a id="sym-1174485"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670e02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2217 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670e02(const FScanDirAndParentData& A, const FScanDirAndParentData& B)
```

Лямбда AST · строки 2217–2219

```
2216 Захват лямбды — []
2218 Возвращает A.ScanDir.GetReference() == B.ScanDir.GetReference()
```

<a id="sym-1174486"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2377 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02(FDirToScanBuffer& ScanBuffer, int32 DirToScanDatasIndex)
```

Лямбда AST с фрагментами · строки 2377–2533

```
2376 Захват лямбды — [this]
2378 Объявляет — FDirToScanData& Data = DirToScanDatas[DirToScanDatasIndex];
2379 Если (Data.bScanned)
2381   Завершает вызов без значения
2383 Если (ScanBuffer.bAbort)
2385   Завершает вызов без значения
2387 Если (bPriorityDirty.load(std::memory_order_relaxed))
2389   Записывает в ScanBuffer.bAbort значение true
2390   Завершает вызов без значения
2393 Объявляет — FCachedDirScanDir CacheDataToAdd;
2394 Объявляет — auto ProcessIterData = [this, &Data, &CacheDataToAdd] (const TCHAR* IterFilename, bool bIsDirectory, const FDateTime& ModificationTime, bool bIsReadOnly, FFileJournalFileHandle JournalHandle, bool bIsReparsePoint) { FStringView LocalAbsPath(IterFilename); FStringView RelPath; FString Buffer; if (!FPathViews::TryMakeChildPathRelativeTo(IterFilename, Data.DirLocalAbsPath, RelPath)) { // Try again with the path converted to the absolute path format that we passed in; some // IFileManagers can send relative paths to the visitor even though the search path is absolute Buffer = FPaths::ConvertRelativePathToFull(FString(IterFilename)); LocalAbsPath = Buffer; if (!FPathViews::TryMakeChildPathRelativeTo(Buffer, Data.DirLocalAbsPath, RelPath)) { UE_LOGF(LogAssetRegistry, Warning, "IterateDirectory returned unexpected result %ls which is not a child of the requested path %ls.", IterFilename, Data.DirLocalAbsPath.ToString()); return true; } } if (FPathViews::GetPathLeaf(RelPath).Len() != RelPath.Len()) { UE_LOGF(LogAssetRegistry, Warning, "IterateDirectory returned unexpected result %ls which is not a direct child of the requested path %ls.", IterFilename, Data.DirLocalAbsPath.ToString()); return true; } int32 DirLongPackageRootNameLen = Data.DirLongPackageName.Len(); ON_SCOPE_EXIT { Data.DirLongPackageName.RemoveSuffix(Data.DirLongPackageName.Len() - DirLongPackageRootNameLen); }; if (bIsDirectory) { if (Cache.IsWriteEnabled() != EFeatureEnabled::Never) { CacheDataToAdd.SubDirRelPaths.Add(FString(RelPath)); Cache.QueueAdd(FString(LocalAbsPath), JournalHandle, bIsReparsePoint); } FPathViews::AppendPath(Data.DirLongPackageName, RelPath); // Don't enter directories that contain invalid packagepath characters (including '.';
					// extensions are not valid in content directories because '.' is not valid in a packagepath)
					if (!FPackageName::DoesPackageNameContainInvalidCharacters(RelPath))
					{
						if (Data.IteratedSubDirs.Num() < Data.NumIteratedDirs + 1)
						{
							check(Data.IteratedSubDirs.Num() == Data.NumIteratedDirs);
							Data.IteratedSubDirs.Emplace();
						}
						Data.IteratedSubDirs[Data.NumIteratedDirs++].Assign(LocalAbsPath, Data.DirLongPackageName, RelPath,
							EGatherableFileType::Directory);
					}
				}
				else
				{
					if (Cache.IsWriteEnabled() != EFeatureEnabled::Never)
					{
						FCachedDirScanFile& FileData = CacheDataToAdd.Files.Emplace_GetRef();
						FileData.RelPath = FString(RelPath);
						FileData.ModificationTime = ModificationTime;
						FileData.bIsReadOnly = bIsReadOnly;
					}
					EGatherableFileType FileType = GetFileType(RelPath);
					// Don't record files that contain invalid packagepath characters (not counting their extension) // or that do not end with a recognized extension if (FileType != EGatherableFileType::Invalid) { FStringView BaseName = FPathViews::GetBaseFilename(RelPath); if (!DoesPathContainInvalidCharacters(FileType, BaseName)) { if (Data.IteratedFiles.Num() < Data.NumIteratedFiles + 1) { check(Data.IteratedFiles.Num() == Data.NumIteratedFiles); Data.IteratedFiles.Emplace(); } FPathViews::AppendPath(Data.DirLongPackageName, BaseName); Data.IteratedFiles[Data.NumIteratedFiles++].Assign(LocalAbsPath, Data.DirLongPackageName, RelPath, ModificationTime, bIsReadOnly, FileType); } } } return true; };
2480 Объявляет — bool bIteratedDirectory = false;
2481 Если (Cache.IsWriteEnabled() != EFeatureEnabled::Never)
2484   Если (FPlatformFileManager::Get().GetPlatformFile().FileJournalIterateDirectory(Data.DirLocalAbsPath.ToString(), [&ProcessIterData] (const TCHAR* IterFilename, const FFileJournalData& IterData) { return ProcessIterData(IterFilename, IterData.bIsDirectory, IterData.ModificationTime, IterData.bIsReadOnly, IterData.JournalHandle, IterData.bIsReparsePoint); }))
2491     Записывает в bIteratedDirectory значение true
2492     Вызывает Cache.QueueAdd(FString(Data.DirLocalAbsPath), MoveTemp(CacheDataToAdd))
2494   Иначе
2497     Объявляет — static std::atomic<bool> bRunOnce = false;
2498     Если (bRunOnce)
2501       Объявляет — FString OutError;
2502       Если (!FPlatformFileManager::Get().GetPlatformFile().FileJournalIterateDirectory(Data.DirLocalAbsPath.ToString(), [] (const TCHAR* IterFilename, const FFileJournalData& IterData) { return true; // if it doesnt return true it acts as a failure for this function }, &OutError))
2509         Записывает в bRunOnce значение true
2511         Вызывает UE_LOGF(LogAssetRegistry, Warning, "Failed to FileJournalIterateDirectory, failing to cache this directory due to:\n  %ls", *OutError)
2513         Объявляет — UE::Telemetry::AssetRegistry::FFileJournalErrorTelemetry Telemetry;
2514         Записывает в Telemetry.Directory значение Data.DirLocalAbsPath.ToString()
2515         Записывает в Telemetry.ErrorString значение OutError
2516         Вызывает FTelemetryRouter::Get().ProvideTelemetry(Telemetry)
2522 Если (!bIteratedDirectory)
2524   Вызывает IFileManager::Get().IterateDirectoryStat(Data.DirLocalAbsPath.ToString(), [&ProcessIterData] (const TCHAR* IterFilename, const FFileStatData& IterData) { return ProcessIterData(IterFilename, IterData.bIsDirectory, IterData.ModificationTime, IterData.bIsReadOnly, FFileJournalFileHandle(), false /* bIsReparsePoint */); })
2532 Записывает в Data.bScanned значение true
```

<a id="sym-1174487"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02::__anone94915671002

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2396 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02::__anone94915671002(const TCHAR* IterFilename, bool bIsDirectory, const FDateTime& ModificationTime, bool bIsReadOnly, FFileJournalFileHandle JournalHandle, bool bIsReparsePoint)
```

Лямбда AST с фрагментами · строки 2396–2478

```
2394 Захват лямбды — [this, &Data, &CacheDataToAdd]
2397 Объявляет — FStringView LocalAbsPath(IterFilename);
2398 Объявляет — FStringView RelPath;
2399 Объявляет — FString Buffer;
2400 Если (!FPathViews::TryMakeChildPathRelativeTo(IterFilename, Data.DirLocalAbsPath, RelPath))
2404   Записывает в Buffer значение FPaths::ConvertRelativePathToFull(FString(IterFilename))
2405   Записывает в LocalAbsPath значение Buffer
2406   Если (!FPathViews::TryMakeChildPathRelativeTo(Buffer, Data.DirLocalAbsPath, RelPath))
2408     Вызывает UE_LOGF(LogAssetRegistry, Warning, "IterateDirectory returned unexpected result %ls which is not a child of the requested path %ls.", IterFilename, Data.DirLocalAbsPath.ToString())
2411     Возвращает true
2414 Если (FPathViews::GetPathLeaf(RelPath).Len() != RelPath.Len())
2416   Вызывает UE_LOGF(LogAssetRegistry, Warning, "IterateDirectory returned unexpected result %ls which is not a direct child of the requested path %ls.", IterFilename, Data.DirLocalAbsPath.ToString())
2419   Возвращает true
2421 Объявляет — int32 DirLongPackageRootNameLen = Data.DirLongPackageName.Len();
2422 Операция — ON_SCOPE_EXIT { Data.DirLongPackageName.RemoveSuffix(Data.DirLongPackageName.Len() - DirLongPackageRootNameLen); }
2427 Если (bIsDirectory)
2429   Если (Cache.IsWriteEnabled() != EFeatureEnabled::Never)
2431     Вызывает CacheDataToAdd.SubDirRelPaths.Add(FString(RelPath))
2432     Вызывает Cache.QueueAdd(FString(LocalAbsPath), JournalHandle, bIsReparsePoint)
2435   Вызывает FPathViews::AppendPath(Data.DirLongPackageName, RelPath)
2438   Если (!FPackageName::DoesPackageNameContainInvalidCharacters(RelPath))
2440     Если (Data.IteratedSubDirs.Num() < Data.NumIteratedDirs + 1)
2442       Вызывает check(Data.IteratedSubDirs.Num() == Data.NumIteratedDirs)
2443       Вызывает Data.IteratedSubDirs.Emplace()
2445     Вызывает Data.IteratedSubDirs[Data.NumIteratedDirs++].Assign(LocalAbsPath, Data.DirLongPackageName, RelPath, EGatherableFileType::Directory)
2449 Иначе
2451   Если (Cache.IsWriteEnabled() != EFeatureEnabled::Never)
2453     Объявляет — FCachedDirScanFile& FileData = CacheDataToAdd.Files.Emplace_GetRef();
2454     Записывает в FileData.RelPath значение FString(RelPath)
2455     Записывает в FileData.ModificationTime значение ModificationTime
2456     Записывает в FileData.bIsReadOnly значение bIsReadOnly
2458   Объявляет — EGatherableFileType FileType = GetFileType(RelPath);
2461   Если (FileType != EGatherableFileType::Invalid)
2463     Объявляет — FStringView BaseName = FPathViews::GetBaseFilename(RelPath);
2464     Если (!DoesPathContainInvalidCharacters(FileType, BaseName))
2466       Если (Data.IteratedFiles.Num() < Data.NumIteratedFiles + 1)
2468         Вызывает check(Data.IteratedFiles.Num() == Data.NumIteratedFiles)
2469         Вызывает Data.IteratedFiles.Emplace()
2471       Вызывает FPathViews::AppendPath(Data.DirLongPackageName, BaseName)
2472       Вызывает Data.IteratedFiles[Data.NumIteratedFiles++].Assign(LocalAbsPath, Data.DirLongPackageName, RelPath, ModificationTime, bIsReadOnly, FileType)
2477 Возвращает true
```

<a id="sym-1174488"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02::__anone94915671102

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2487 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02::__anone94915671102(const TCHAR* IterFilename, const FFileJournalData& IterData)
```

Лямбда AST · строки 2487–2489

```
2485 Захват лямбды — [&ProcessIterData]
2488 Возвращает ProcessIterData(IterFilename, IterData.bIsDirectory, IterData.ModificationTime, IterData.bIsReadOnly, IterData.JournalHandle, IterData.bIsReparsePoint)
```

<a id="sym-1174489"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02::__anone94915671202

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2505 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02::__anone94915671202(const TCHAR* IterFilename, const FFileJournalData& IterData)
```

Лямбда AST · строки 2505–2507

```
2503 Захват лямбды — []
2506 Возвращает true
```

<a id="sym-1174490"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02::__anone94915671302

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2527 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::TickInternal::__anone94915670f02::__anone94915671302(const TCHAR* IterFilename, const FFileStatData& IterData)
```

Лямбда AST · строки 2527–2529

```
2525 Захват лямбды — [&ProcessIterData]
2528 Возвращает ProcessIterData(IterFilename, IterData.bIsDirectory, IterData.ModificationTime, IterData.bIsReadOnly, FFileJournalFileHandle(), false /* bIsReparsePoint */)
```

<a id="sym-1174491"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::UpdateAll

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2542 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::UpdateAll(TArray<FScanDirAndParentData> & OutScanRequests)
```

AST · строки 2542–2555

```
2544 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
2545 Перебор — for (TUniquePtr<FMountDir>& MountDirOwner : MountDirs)
2547   Объявляет — FMountDir* MountDir = MountDirOwner.Get();
2548   Если (MountDir->IsComplete())
2550     Переходит к следующей итерации — continue;
2553   Вызывает MountDir->Update(OutScanRequests)
```

<a id="sym-1174492"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::SetIsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2557 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::SetIsIdle(bool bInIsIdle)
```

AST · строки 2557–2561

```
2559 Объявляет — double TickStartTime = -1.;
2560 Вызывает SetIsIdle(bInIsIdle, TickStartTime)
```

<a id="sym-1174493"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::SetIsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2563 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::SetIsIdle(bool bInIsIdle,double & TickStartTime)
```

AST · строки 2563–2603

```
2565 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
2569 Если (bIsIdle == bInIsIdle)
2571   Завершает вызов без значения
2573 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
2574 Записывает в bIsIdle значение bInIsIdle
2575 Если (!IsSynchronous())
2577   Если (bIsIdle)
2579     Если (TickStartTime >= 0.)
2581       Обновляет CurrentDiscoveryTime операцией += с FPlatformTime::Seconds() - TickStartTime
2582       Записывает в TickStartTime значение -1.
2585     Обновляет CumulativeDiscoveryTime операцией += с static_cast<float>(CurrentDiscoveryTime)
2586     Обновляет CumulativeDiscoveredFiles операцией += с NumDiscoveredFiles
2587     Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Discovery took %0.4f seconds to add %d files, Cumulative=%0.4f seconds to add %d.", CurrentDiscoveryTime, NumDiscoveredFiles, CumulativeDiscoveryTime, CumulativeDiscoveredFiles)
2590     Записывает в CurrentDiscoveryTime значение 0.
2592   Иначе
2594     Записывает в NumDiscoveredFiles значение 0
2598 Если (bIsIdle)
2600   Вызывает check(TickOwner.IsOwnedByCurrentThread())
2601   Вызывает Shrink()
```

<a id="sym-1174494"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::GetAndTrimSearchResults

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2605 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::GetAndTrimSearchResults(bool & bOutIsComplete,TArray<FString> & OutDiscoveredPaths,FFilesToSearch & OutFilesToSearch,int32 & OutNumPathsToSearch)
```

AST · строки 2605–2632

```
2607 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
2609 Вызывает OutDiscoveredPaths.Append(MoveTemp(DiscoveredDirectories))
2610 Вызывает DiscoveredDirectories.Reset()
2612 Перебор — for (FDirectoryResult& DirectoryResult : DiscoveredFiles)
2614   Вызывает OutFilesToSearch.AddFiles(MoveTemp(DirectoryResult.Files))
2616 Вызывает DiscoveredFiles.Reset()
2617 Перебор — for (FGatheredPathData& FileResult : DiscoveredSingleFiles)
2621   Вызывает OutFilesToSearch.AddPriorityFile(MoveTemp(FileResult))
2623 Вызывает DiscoveredSingleFiles.Reset()
2625 Записывает в OutNumPathsToSearch значение NumDirectoriesToScan.GetValue()
2626 Записывает в bOutIsComplete значение bIsIdle
2627 Если (bIsIdle && OutNumPathsToSearch != 0)
2629   Вызывает UE_LOGF(LogAssetRegistry, Warning, "FAssetDataDiscovery::GetAndTrimSearchResults is returning bIsIdle=true while OutNumPathsToSearch=%d.", OutNumPathsToSearch)
```

<a id="sym-1174495"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::GetDiagnostics

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2634 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::GetDiagnostics(float & OutCumulativeDiscoveryTime,int32 & OutNumCachedDirectories,int32 & OutNumUncachedDirectories)
```

AST · строки 2634–2641

```
2637 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
2638 Записывает в OutCumulativeDiscoveryTime значение CumulativeDiscoveryTime
2639 Записывает в OutNumCachedDirectories значение NumCachedDirectories
2640 Записывает в OutNumUncachedDirectories значение NumUncachedDirectories
```

<a id="sym-1174496"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::WaitForIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2644 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::WaitForIdle(double EndTimeSeconds)
```

AST · строки 2644–2686

```
2646 Если (bIsIdle)
2648   Завершает вызов без значения
2650 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(TreeLock)
2651 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
2653 Объявляет — constexpr float IdleSleepTime = 0.1f;
2654 Объявляет — bool bTickOwner = false;
2655 Цикл с условием — while (!bIsIdle)
2657   Если (!bTickOwner)
2659     Записывает в bTickOwner значение TickOwner.TryTakeOwnership(TreeLock)
2661   Если (bTickOwner)
2663     Вызывает TickInternal(true /* bTickAll */)
2665   Иначе
2667     Объявляет — float SleepTime = IdleSleepTime;
2668     Если (EndTimeSeconds > 0)
2670       Записывает в SleepTime значение FMath::Min(SleepTime, static_cast<float>(EndTimeSeconds - FPlatformTime::Seconds()))
2672     Если (SleepTime > 0.f)
2674       Вызывает FPlatformProcess::Sleep(SleepTime)
2677   Если (EndTimeSeconds > 0 && FPlatformTime::Seconds() > EndTimeSeconds)
2679     Выходит из ближайшего цикла или switch — break;
2682 Если (bTickOwner)
2684   Вызывает TickOwner.ReleaseOwnershipChecked(TreeLock)
```

<a id="sym-1174497"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2688 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsIdle() const
```

AST · строки 2688–2691

```
2690 Возвращает bIsIdle
```

<a id="sym-1174498"></a>

## UE::AssetDataGather::Private::FPathExistence::FPathExistence

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2693 · function

```
UE::AssetDataGather::Private::FPathExistence::FPathExistence(FStringView InLocalAbsPath)
```

AST · строки 2693–2696

```
2694 Инициализирует — :LocalAbsPath(InLocalAbsPath)
2695 Пустое тело функции.
```

<a id="sym-1174499"></a>

## UE::AssetDataGather::Private::FPathExistence::GetLocalAbsPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2698 · function

```
const FString & UE::AssetDataGather::Private::FPathExistence::GetLocalAbsPath() const
```

Границы Ctags · строки 2698–2701

```
2700 Возвращает LocalAbsPath
```

<a id="sym-1174500"></a>

## UE::AssetDataGather::Private::FPathExistence::GetLowestExistingPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2703 · function

```
FStringView UE::AssetDataGather::Private::FPathExistence::GetLowestExistingPath()
```

AST · строки 2703–2715

```
2705 Вызывает LoadExistenceData()
2706 Выбор ветви — switch (PathType)
2708   Ветка EType::MissingButDirExists
2709     Возвращает FPathViews::GetPath(LocalAbsPath)
2710   Ветка EType::MissingParentDir
2711     Возвращает FStringView()
2712   Ветка default
2713     Возвращает LocalAbsPath
```

<a id="sym-1174501"></a>

## UE::AssetDataGather::Private::FPathExistence::GetType

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2717 · function

```
FPathExistence::EType UE::AssetDataGather::Private::FPathExistence::GetType()
```

AST · строки 2717–2721

```
2719 Вызывает LoadExistenceData()
2720 Возвращает PathType
```

<a id="sym-1174502"></a>

## UE::AssetDataGather::Private::FPathExistence::GetModificationTime

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2723 · function

```
FDateTime UE::AssetDataGather::Private::FPathExistence::GetModificationTime()
```

AST · строки 2723–2727

```
2725 Вызывает LoadExistenceData()
2726 Возвращает ModificationTime
```

<a id="sym-1174503"></a>

## UE::AssetDataGather::Private::FPathExistence::IsReadOnly

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2729 · function

```
bool UE::AssetDataGather::Private::FPathExistence::IsReadOnly()
```

AST · строки 2729–2733

```
2731 Вызывает LoadExistenceData()
2732 Возвращает bIsReadOnly
```

<a id="sym-1174504"></a>

## UE::AssetDataGather::Private::TryFixSymlinkCapitalization

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2735 · function

```
bool UE::AssetDataGather::Private::TryFixSymlinkCapitalization(FString & LocalAbsPath,FString & CorrectedCapitalization)
```

AST · строки 2735–2771

```
2738 Объявляет — FString Path = FString(FPathViews::GetPath(LocalAbsPath));
2739 Цикл с условием — while (!Path.IsEmpty() && !IFileManager::Get().IsSymlink(*Path))
2741   Записывает в Path значение FString(FPathViews::GetPath(Path))
2745 Если (Path.IsEmpty())
2747   Возвращает false
2750 Объявляет — FStringView LocalAbsPathAfterJunction(LocalAbsPath);
2751 Записывает в LocalAbsPathAfterJunction значение LocalAbsPathAfterJunction.RightChop(Path.Len())
2753 Объявляет — FStringView CorrectedCapitalizationAfterJunction(CorrectedCapitalization);
2754 Записывает в CorrectedCapitalizationAfterJunction значение CorrectedCapitalizationAfterJunction.RightChop(CorrectedCapitalizationAfterJunction.Len() - LocalAbsPathAfterJunction.Len())
2757 Если (!LocalAbsPathAfterJunction.Equals(CorrectedCapitalizationAfterJunction, ESearchCase::IgnoreCase))
2760   Возвращает false
2763 Объявляет — int LocalAbsPathIt = LocalAbsPath.Len() - 1;
2764 Объявляет — int CorrectedCapitalizationIt = CorrectedCapitalization.Len() - 1;
2765 Цикл — for (int i = 0; i < LocalAbsPathAfterJunction.Len(); ++i)
2767   Записывает в LocalAbsPath[LocalAbsPathIt--] значение CorrectedCapitalization[CorrectedCapitalizationIt--]
2770 Возвращает true
```

<a id="sym-1174505"></a>

## UE::AssetDataGather::Private::FPathExistence::LoadExistenceData

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2773 · function

```
void UE::AssetDataGather::Private::FPathExistence::LoadExistenceData()
```

AST · строки 2773–2834

```
2775 Если (bHasExistenceData)
2777   Завершает вызов без значения
2779 Объявляет — FFileStatData StatData = IFileManager::Get().GetStatData(*LocalAbsPath);
2780 Если (StatData.bIsValid)
2782   Объявляет — FString CorrectedCapitalization = IFileManager::Get().GetFilenameOnDisk(*LocalAbsPath);
2783   Если (LocalAbsPath == CorrectedCapitalization)
2785     Записывает в LocalAbsPath значение MoveTemp(CorrectedCapitalization)
2787   Иначе
2789     Если (!TryFixSymlinkCapitalization(LocalAbsPath, CorrectedCapitalization))
2791       Вызывает UE_LOGF(LogAssetRegistry, Warning, "FPathExistence failed to gather correct capitalization from disk for %ls, because GetFilenameOnDisk returned non-matching filename '%ls'.", *LocalAbsPath, *CorrectedCapitalization)
2797   Записывает в ModificationTime значение StatData.ModificationTime
2798   Записывает в bIsReadOnly значение StatData.bIsReadOnly
2799   Записывает в PathType значение StatData.bIsDirectory ? EType::Directory : EType::File
2801 Иначе
2803   Объявляет — FString ParentPath, BaseName, Extension;
2804   Вызывает FPaths::Split(LocalAbsPath, ParentPath, BaseName, Extension)
2805   Записывает в StatData значение IFileManager::Get().GetStatData(*ParentPath)
2806   Если (StatData.bIsValid && StatData.bIsDirectory)
2808     Объявляет — FString CorrectedCapitalization = IFileManager::Get().GetFilenameOnDisk(*ParentPath);
2809     Записывает в CorrectedCapitalization значение FPaths::Combine(CorrectedCapitalization, BaseName) + (!Extension.IsEmpty() ? TEXT(".") : TEXT("")) + Extension
2811     Если (LocalAbsPath == CorrectedCapitalization)
2813       Записывает в LocalAbsPath значение MoveTemp(CorrectedCapitalization)
2815     Иначе
2817       Если (!TryFixSymlinkCapitalization(LocalAbsPath, CorrectedCapitalization))
2819         Вызывает UE_LOGF(LogAssetRegistry, Warning, "FPathExistence failed to gather correct capitalization from disk for %ls, because GetFilenameOnDisk returned non-matching filename '%ls'.", *LocalAbsPath, *CorrectedCapitalization)
2824     Записывает в PathType значение EType::MissingButDirExists
2826   Иначе
2828     Записывает в PathType значение EType::MissingParentDir
2830   Записывает в bIsReadOnly значение false
2833 Записывает в bHasExistenceData значение true
```

<a id="sym-1174506"></a>

## UE::AssetDataGather::Private::FPathExistence::HasExistenceData

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2836 · function

```
bool UE::AssetDataGather::Private::FPathExistence::HasExistenceData() const
```

AST · строки 2836–2839

```
2838 Возвращает bHasExistenceData
```

<a id="sym-1174507"></a>

## UE::AssetDataGather::Private::FPathExistence::SetConfirmedExists

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2841 · function

```
void UE::AssetDataGather::Private::FPathExistence::SetConfirmedExists(bool bValue)
```

Выполняет присваивание bHasExistenceData из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2841–2844

```
2843 Записывает в bHasExistenceData значение bValue
```

<a id="sym-1174508"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2846 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait(TArrayView<FPathExistence> QueryPaths,bool bAddToAllowList,bool bForceRescan,bool bIgnoreDenyListScanFilters)
```

AST · строки 2846–3106

```
2849 Операция — struct FScanDirAndQueryPath { TRefCountPtr<FScanDir> ScanDir; bool bScanEntireTree = false; }
2854 Объявляет — TArray<FScanDirAndQueryPath> DirsToScan;
2855 Объявляет — bool bTickOwner = false;
2857 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
2858 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
2859 Перебор — for (FPathExistence& QueryPath : QueryPaths)
2866   Объявляет — FMountDir* MountDir = FindContainingMountPoint(QueryPath.GetLocalAbsPath());
2867   Если (!MountDir)
2869     Вызывает UE_LOGF(LogAssetRegistry, Log, "SetPropertiesAndWait called on %ls which is not in a mounted directory. Call will be ignored.", *QueryPath.GetLocalAbsPath())
2871     Переходит к следующей итерации — continue;
2874   Объявляет — FSetPathProperties Properties;
2875   Если (bAddToAllowList)
2877     Записывает в Properties.IsOnAllowList значение bAddToAllowList
2879   Если (bForceRescan)
2881     Записывает в Properties.HasScanned значение false
2883   Если (bIgnoreDenyListScanFilters)
2885     Записывает в Properties.IgnoreDenyList значение true
2887   Объявляет — FScanDirAndParentData ControlDirData;
2888   Объявляет — FStringView RelPathFromControlDirView;
2889   Объявляет — bool bMadeChanges;
2890   Вызывает MountDir->TrySetDirectoryProperties(QueryPath, Properties, &ControlDirData, &RelPathFromControlDirView, &bMadeChanges)
2891   Если (bMadeChanges)
2893     Вызывает SetIsIdle(false)
2896   Объявляет — TRefCountPtr<FScanDir>& ScanDir = ControlDirData.ScanDir;
2897   Объявляет — FScanDir::FInherited MonitorData;
2898   Объявляет — bool bIsAllowedInThisCall = false;
2899   Объявляет — bool bIsDeniedInThisCall = false;
2900   Объявляет — bool bIsMonitoredInThisCall = false;
2901   Если (ScanDir)
2903     Вызывает ScanDir->GetMonitorData(FStringView(), ControlDirData.ParentData, MonitorData)
2904     Записывает в bIsAllowedInThisCall значение MonitorData.IsOnAllowList() || bAddToAllowList
2905     Записывает в bIsDeniedInThisCall значение MonitorData.IsOnDenyList() && !bIgnoreDenyListScanFilters
2906     Записывает в bIsMonitoredInThisCall значение bIsAllowedInThisCall && !bIsDeniedInThisCall
2908   Если (!ScanDir || !bIsMonitoredInThisCall)
2910     Вызывает UE_LOGF(LogAssetRegistry, Verbose, "SetPropertiesAndWait called on %ls which is not monitored. Call will be ignored.", *QueryPath.GetLocalAbsPath())
2912     Переходит к следующей итерации — continue;
2915   Если (!bForceRescan && ScanDir->IsComplete() && !QueryPath.HasExistenceData())
2940     Переходит к следующей итерации — continue;
2944   Объявляет — FString RelPathFromControlDir(RelPathFromControlDirView);
2952   Объявляет — FPathExistence::EType PathType = QueryPath.GetType();
2953   Если (PathType == FPathExistence::EType::MissingParentDir)
2957     Вызывает UE_LOGF(LogAssetRegistry, Verbose, "SetPropertiesAndWait called on non-existent path %ls. Call will be ignored.", *QueryPath.GetLocalAbsPath())
2959     Переходит к следующей итерации — continue;
2962   Объявляет — bool bSearchPathIsDirectory = PathType == FPathExistence::EType::Directory || PathType == FPathExistence::EType::MissingButDirExists;
2963   Если (bSearchPathIsDirectory)
2965     Если (ScanDir->IsComplete())
2972       Переходит к следующей итерации — continue;
2980     Если ((PathType == FPathExistence::EType::Directory && !RelPathFromControlDir.IsEmpty()) || (PathType == FPathExistence::EType::MissingButDirExists && UE::String::FindFirstOfAnyChar(RelPathFromControlDir, { '/', '\\' }) != INDEX_NONE))
2984       Переходит к следующей итерации — continue;
2987     Объявляет — FScanDirAndQueryPath& ScanQuery = DirsToScan.Emplace_GetRef();
2988     Записывает в ScanQuery.ScanDir значение ScanDir
2989     Записывает в ScanQuery.bScanEntireTree значение PathType == FPathExistence::EType::Directory
2990     Объявляет — FPriorityScanDirData* PriorityData = PriorityScanDirs.FindByPredicate( [&ScanDir](const FPriorityScanDirData& ScanDirData) { return ScanDirData.ScanDir == ScanDir; });
2992     Если (!PriorityData)
2994       Записывает в PriorityData значение &PriorityScanDirs.Add_GetRef(FPriorityScanDirData{ ScanDir })
2996     Операция — ++PriorityData->RequestCount
2997     Записывает в PriorityData->ParentData значение ControlDirData.ParentData
2999   Иначе
3001     Вызывает check(PathType == FPathExistence::EType::File)
3002     Объявляет — bool bAlreadyScanned = ScanDir->HasScanned() && MonitorData.IsMonitored();
3003     Если (!bAlreadyScanned || bForceRescan)
3005       Объявляет — FStringView RelPathFromParentDir = FPathViews::GetCleanFilename(RelPathFromControlDir);
3006       Объявляет — EGatherableFileType FileType = GetFileType(RelPathFromParentDir);
3007       Если (FileType != EGatherableFileType::Invalid)
3009         Объявляет — FStringView FileRelPathNoExt = FPathViews::GetBaseFilenameWithPath(RelPathFromControlDir);
3010         Если (!DoesPathContainInvalidCharacters(FileType, FileRelPathNoExt))
3012           Объявляет — TStringBuilder<256> LongPackageName;
3013           Операция — LongPackageName << MountDir->GetLongPackageName()
3014           Вызывает FPathViews::AppendPath(LongPackageName, ScanDir->GetMountRelPath())
3015           Вызывает FPathViews::AppendPath(LongPackageName, FileRelPathNoExt)
3016           Вызывает AddDiscoveredFile(FDiscoveredPathData(QueryPath.GetLocalAbsPath(), LongPackageName, RelPathFromParentDir, QueryPath.GetModificationTime(), QueryPath.IsReadOnly(), FileType))
3018           Если (FPathViews::IsPathLeaf(RelPathFromControlDir) && !ScanDir->HasScanned())
3020             Вызывает SetIsIdle(false)
3021             Вызывает ScanDir->MarkFileAlreadyScanned(RelPathFromControlDir)
3029 Если (!DirsToScan.IsEmpty())
3031   Записывает в bPriorityDirty значение true
3032   Вызывает PriorityDataUpdated->Reset()
3033   Записывает в bTickOwner значение TickOwner.TryTakeOwnership(TreeScopeLock)
3037 Цикл с условием — while (!DirsToScan.IsEmpty())
3039   Если (bTickOwner)
3041     Вызывает TickInternal(false /* bTickAll */)
3043   Иначе
3045     Объявляет — constexpr uint32 WaitTimeMilliseconds = 100;
3046     Вызывает PriorityDataUpdated->Wait(WaitTimeMilliseconds)
3050   Объявляет — FGathererScopeLock LoopTreeScopeLock(&TreeLock);
3051   Цикл — for (int32 Index = 0; Index < DirsToScan.Num(); ++Index)
3053     Объявляет — FScanDirAndQueryPath& ScanQuery = DirsToScan[Index];
3054     Объявляет — FScanDir* ScanDir = ScanQuery.ScanDir.GetReference();
3055     Объявляет — auto RemoveCurrent = [&DirsToScan, &Index, ScanDir, this]() { DirsToScan.RemoveAtSwap(Index); int32 PriorityDataIndex = PriorityScanDirs.IndexOfByPredicate( [ScanDir](const FPriorityScanDirData& ScanDirData) { return ScanDirData.ScanDir.GetReference() == ScanDir; }); check(PriorityDataIndex != INDEX_NONE); // Nothing should be able to remove it until we remove our RequestCount FPriorityScanDirData& PriorityData = PriorityScanDirs[PriorityDataIndex]; check(PriorityData.RequestCount > 0); --PriorityData.RequestCount; if (PriorityData.RequestCount == 0) { PriorityScanDirs.RemoveAtSwap(PriorityDataIndex); } };
3071     Если (!ScanDir->IsValid())
3073       Вызывает RemoveCurrent()
3074       Переходит к следующей итерации — continue;
3076     Если (ScanDir->IsComplete() || (!ScanQuery.bScanEntireTree && ScanDir->HasScanned()))
3078       Вызывает RemoveCurrent()
3079       Переходит к следующей итерации — continue;
3081     Иначе
3081       Если (!ensureMsgf(!bIsIdle, TEXT("It should not be possible for the Discovery to go idle while there is an incomplete ScanDir.")))
3083         Вызывает RemoveCurrent()
3084         Переходит к следующей итерации — continue;
3088   Если (DirsToScan.IsEmpty())
3090     Если (bTickOwner)
3092       Вызывает TickOwner.ReleaseOwnershipChecked(LoopTreeScopeLock)
3093       Записывает в bTickOwner значение false
3096   Иначе
3098     Вызывает PriorityDataUpdated->Reset()
3099     Если (!bTickOwner)
3101       Записывает в bTickOwner значение TickOwner.TryTakeOwnership(LoopTreeScopeLock)
```

<a id="sym-1174509"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait::__anone94915671402

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 2991 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait::__anone94915671402(const FPriorityScanDirData& ScanDirData)
```

Лямбда AST · строки 2991–2991

```
2991 Захват лямбды — [&ScanDir]
2991 Возвращает ScanDirData.ScanDir == ScanDir
```

<a id="sym-1174510"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait::__anone94915671502

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3056 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait::__anone94915671502()
```

Лямбда AST · строки 3056–3069

```
3055 Захват лямбды — [&DirsToScan, &Index, ScanDir, this]
3057 Вызывает DirsToScan.RemoveAtSwap(Index)
3058 Объявляет — int32 PriorityDataIndex = PriorityScanDirs.IndexOfByPredicate( [ScanDir](const FPriorityScanDirData& ScanDirData) { return ScanDirData.ScanDir.GetReference() == ScanDir; });
3061 Вызывает check(PriorityDataIndex != INDEX_NONE)
3062 Объявляет — FPriorityScanDirData& PriorityData = PriorityScanDirs[PriorityDataIndex];
3063 Вызывает check(PriorityData.RequestCount > 0)
3064 Операция — --PriorityData.RequestCount
3065 Если (PriorityData.RequestCount == 0)
3067   Вызывает PriorityScanDirs.RemoveAtSwap(PriorityDataIndex)
```

<a id="sym-1174511"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait::__anone94915671502::__anone94915671602

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3059 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::SetPropertiesAndWait::__anone94915671502::__anone94915671602(const FPriorityScanDirData& ScanDirData)
```

Лямбда AST · строки 3059–3059

```
3059 Захват лямбды — [ScanDir]
3059 Возвращает ScanDirData.ScanDir.GetReference() == ScanDir
```

<a id="sym-1174512"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::PrioritizeSearchPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3108 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::PrioritizeSearchPath(const FString & LocalAbsPath,EPriority Priority)
```

AST · строки 3108–3141

```
3110 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3111 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3112 Вызывает SetIsIdle(false)
3113 Объявляет — FMountDir* MountDir = FindContainingMountPoint(LocalAbsPath);
3114 Если (!MountDir)
3116   Вызывает UE_LOGF(LogAssetRegistry, Warning, "FAssetDataGatherer::PrioritizeSearchPath called on unmounted path %.*ls. Call will be ignored.", LocalAbsPath.Len(), *LocalAbsPath)
3118   Завершает вызов без значения
3121 Объявляет — FSetPathProperties EmptyProperties;
3122 Объявляет — FScanDirAndParentData ScanDirAndParent;
3123 Объявляет — FPathExistence QueryPath(LocalAbsPath);
3124 Вызывает MountDir->TrySetDirectoryProperties(QueryPath, EmptyProperties, &ScanDirAndParent)
3125 Объявляет — FScanDir* ScanDir = ScanDirAndParent.ScanDir.GetReference();
3126 Если (ScanDir && ScanDir->IsValid() && !ScanDir->IsComplete())
3128   Объявляет — FPriorityScanDirData* PriorityData = PriorityScanDirs.FindByPredicate( [&ScanDir](const FPriorityScanDirData& ScanDirData) { return ScanDirData.ScanDir.GetReference() == ScanDir; });
3130   Если (!PriorityData)
3132     Записывает в PriorityData значение &PriorityScanDirs.Add_GetRef(FPriorityScanDirData{ ScanDir })
3134   Если (!PriorityData->bReleaseWhenComplete)
3136     Записывает в PriorityData->bReleaseWhenComplete значение true
3137     Операция — ++PriorityData->RequestCount
3139   Записывает в PriorityData->ParentData значение ScanDirAndParent.ParentData
```

<a id="sym-1174513"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::PrioritizeSearchPath::__anone94915671702

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3129 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::PrioritizeSearchPath::__anone94915671702(const FPriorityScanDirData& ScanDirData)
```

Лямбда AST · строки 3129–3129

```
3129 Захват лямбды — [&ScanDir]
3129 Возвращает ScanDirData.ScanDir.GetReference() == ScanDir
```

<a id="sym-1174514"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TrySetDirectoryProperties

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3143 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::TrySetDirectoryProperties(const FString & LocalAbsPath,const FSetPathProperties & InProperties,bool bConfirmedExists)
```

AST · строки 3143–3155

```
3146 Если (!InProperties.IsSet())
3148   Завершает вызов без значения
3150 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3151 Объявляет — FPathExistence QueryPath(LocalAbsPath);
3152 Вызывает QueryPath.SetConfirmedExists(bConfirmedExists)
3153 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3154 Вызывает TrySetDirectoryPropertiesInternal(QueryPath, InProperties)
```

<a id="sym-1174515"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::TrySetDirectoryPropertiesInternal

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3157 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::TrySetDirectoryPropertiesInternal(FPathExistence & QueryPath,const FSetPathProperties & InProperties)
```

AST · строки 3157–3177

```
3160 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3161 Объявляет — FMountDir* MountDir = FindContainingMountPoint(QueryPath.GetLocalAbsPath());
3162 Если (!MountDir)
3164   Вызывает UE_LOGF(LogAssetRegistry, Warning, "FAssetDataGatherer::SetDirectoryProperties called on unmounted path %ls. Call will be ignored.", *QueryPath.GetLocalAbsPath())
3167   Завершает вызов без значения
3170 Объявляет — bool bMadeChanges;
3171 Вызывает MountDir->TrySetDirectoryProperties(QueryPath, InProperties, nullptr /* OutControllingDir */, nullptr /* OutControllingDirRelPath */, &bMadeChanges)
3173 Если (bMadeChanges)
3175   Вызывает SetIsIdle(false)
```

<a id="sym-1174516"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsOnAllowList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3179 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsOnAllowList(FStringView LocalAbsPath) const
```

AST · строки 3179–3191

```
3181 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3182 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3183 Объявляет — const FMountDir* MountDir = FindContainingMountPoint(LocalAbsPath);
3184 Если (!MountDir)
3186   Возвращает false
3188 Объявляет — FScanDir::FInherited MonitorData;
3189 Вызывает MountDir->GetMonitorData(LocalAbsPath, MonitorData)
3190 Возвращает MonitorData.IsOnAllowList()
```

<a id="sym-1174517"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsOnDenyList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3193 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsOnDenyList(FStringView LocalAbsPath) const
```

AST · строки 3193–3205

```
3195 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3196 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3197 Объявляет — const FMountDir* MountDir = FindContainingMountPoint(LocalAbsPath);
3198 Если (!MountDir)
3200   Возвращает false
3202 Объявляет — FScanDir::FInherited MonitorData;
3203 Вызывает MountDir->GetMonitorData(LocalAbsPath, MonitorData)
3204 Возвращает MonitorData.IsOnDenyList()
```

<a id="sym-1174518"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3207 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsMonitored(FStringView LocalAbsPath) const
```

AST · строки 3207–3213

```
3209 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3210 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3211 Объявляет — const FMountDir* MountDir = FindContainingMountPoint(LocalAbsPath);
3212 Возвращает MountDir && MountDir->IsMonitored(LocalAbsPath)
```

<a id="sym-1174519"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsCacheWriteEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3215 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsCacheWriteEnabled() const
```

AST · строки 3215–3219

```
3218 Возвращает Cache.IsInitialized() && Cache.IsWriteEnabled() != EFeatureEnabled::Never
```

<a id="sym-1174520"></a>

## UE::AssetDataGather::Private::GetArrayRecursiveAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3222 · function

```
SIZE_T UE::AssetDataGather::Private::GetArrayRecursiveAllocatedSize(const ContainerType & Container)
```

AST · строки 3222–3230

```
3224 Объявляет — SIZE_T Result = Container.GetAllocatedSize();
3225 Перебор — for (const auto& Value : Container)
3227   Обновляет Result операцией += с Value.GetAllocatedSize()
3229 Возвращает Result
```

<a id="sym-1174521"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3232 · function

```
SIZE_T UE::AssetDataGather::Private::FAssetDataDiscovery::GetAllocatedSize() const
```

AST · строки 3232–3263

```
3234 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(TreeLock)
3235 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3236 Вызывает check(!TickOwner.IsOwnedByCurrentThread())
3237 Объявляет — FScopedPause ScopedPause(*this);
3238 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3239 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
3241 Объявляет — SIZE_T Result = 0;
3242 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(LongPackageNamesDenyList)
3243 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(MountRelativePathsDenyList)
3244 Если (Thread)
3247   Обновляет Result операцией += с sizeof(*Thread)
3250 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(DiscoveredDirectories)
3251 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(DiscoveredFiles)
3252 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(DiscoveredSingleFiles)
3254 Обновляет Result операцией += с MountDirs.GetAllocatedSize()
3255 Перебор — for (const TUniquePtr<FMountDir>& Value : MountDirs)
3257   Обновляет Result операцией += с sizeof(*Value)
3258   Обновляет Result операцией += с Value->GetAllocatedSize()
3260 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(DirToScanDatas)
3261 Обновляет Result операцией += с DirToScanBuffers.GetAllocatedSize()
3262 Возвращает Result
```

<a id="sym-1174522"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanData::Reset

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3265 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanData::Reset()
```

Границы Ctags · строки 3265–3272

```
3267 Вызывает DirLocalAbsPath.Reset()
3268 Вызывает DirLongPackageName.Reset()
3269 Записывает в NumIteratedDirs значение 0
3270 Записывает в NumIteratedFiles значение 0
3271 Записывает в bScanned значение false
```

<a id="sym-1174523"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanData::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3274 · function

```
SIZE_T UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanData::GetAllocatedSize() const
```

Границы Ctags · строки 3274–3282

```
3276 Объявляет — SIZE_T Result = 0;
3277 Обновляет Result операцией += с DirLocalAbsPath.GetAllocatedSize()
3278 Обновляет Result операцией += с DirLongPackageName.GetAllocatedSize()
3279 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(IteratedSubDirs)
3280 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(IteratedFiles)
3281 Возвращает Result
```

<a id="sym-1174524"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanBuffer::Reset

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3284 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::FDirToScanBuffer::Reset()
```

Выполняет присваивание bAbort из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 3284–3287

```
3286 Записывает в bAbort значение false
```

<a id="sym-1174525"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirectoryResult::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3289 · function

```
SIZE_T UE::AssetDataGather::Private::FAssetDataDiscovery::FDirectoryResult::GetAllocatedSize() const
```

Границы Ctags · строки 3289–3292

```
3291 Возвращает DirAbsPath.GetAllocatedSize() + Files.GetAllocatedSize()
```

<a id="sym-1174526"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3294 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::Shrink()
```

AST · строки 3294–3309

```
3296 Вызывает check(TickOwner.IsOwnedByCurrentThread())
3297 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3298 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(ResultsLock)
3299 Вызывает DiscoveredDirectories.Shrink()
3300 Вызывает DiscoveredFiles.Shrink()
3301 Вызывает DiscoveredSingleFiles.Shrink()
3302 Вызывает MountDirs.Shrink()
3303 Перебор — for (TUniquePtr<FMountDir>& MountDir : MountDirs)
3305   Вызывает MountDir->Shrink()
3307 Вызывает DirToScanDatas.Empty()
3308 Вызывает DirToScanBuffers.Empty()
```

<a id="sym-1174527"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::AddMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3311 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::AddMountPoint(const FString & LocalAbsPath,FStringView LongPackageName,bool & bOutAlreadyExisted)
```

AST · строки 3311–3320

```
3313 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3314 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3315 Вызывает AddMountPointInternal(LocalAbsPath, LongPackageName, bOutAlreadyExisted)
3316 Если (!bOutAlreadyExisted)
3318   Вызывает SetIsIdle(false)
```

<a id="sym-1174528"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::AddMountPointInternal

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3322 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::AddMountPointInternal(const FString & LocalAbsPath,FStringView LongPackageName,bool & bOutAlreadyExisted)
```

AST · строки 3322–3372

```
3324 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3326 Записывает в bOutAlreadyExisted значение false
3327 Если (FMountDir* ExistingMount = FindMountPoint(LocalAbsPath))
3329   Записывает в bOutAlreadyExisted значение true
3330   Завершает вызов без значения
3333 Объявляет — TArray<FMountDir*> ChildMounts;
3334 Объявляет — FMountDir* ParentMount = nullptr;
3335 Перебор — for (TUniquePtr<FMountDir>& ExistingMount : MountDirs)
3337   Если (FPathViews::IsParentPathOf(ExistingMount->GetLocalAbsPath(), LocalAbsPath))
3340     Записывает в ParentMount значение ExistingMount.Get()
3342   Иначе
3342     Если (FPathViews::IsParentPathOf(LocalAbsPath, ExistingMount->GetLocalAbsPath()))
3346       Объявляет — FMountDir* ExistingParentMount = ExistingMount->GetParentMount();
3347       Если (!ExistingParentMount || ExistingParentMount == ParentMount)
3349         Вызывает ChildMounts.Add(ExistingMount.Get())
3353 Вызывает SetIsIdle(false)
3355 Объявляет — FMountDir& Mount = FindOrAddMountPoint(LocalAbsPath, LongPackageName);
3356 Если (ParentMount)
3358   Объявляет — FStringView RelPath;
3359   Вызывает verify(FPathViews::TryMakeChildPathRelativeTo(LocalAbsPath, ParentMount->GetLocalAbsPath(), RelPath))
3360   Вызывает ParentMount->AddChildMount(&Mount)
3361   Вызывает Mount.SetParentMount(ParentMount)
3362   Перебор — for (FMountDir* ChildMount : ChildMounts)
3364     Вызывает ParentMount->RemoveChildMount(ChildMount)
3367 Перебор — for (FMountDir* ChildMount : ChildMounts)
3369   Вызывает Mount.AddChildMount(ChildMount)
3370   Вызывает ChildMount->SetParentMount(&Mount)
```

<a id="sym-1174529"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::RemoveMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3374 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::RemoveMountPoint(const FString & LocalAbsPath)
```

AST · строки 3374–3380

```
3376 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3377 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3378 Вызывает SetIsIdle(false)
3379 Вызывает RemoveMountPointInternal(LocalAbsPath)
```

<a id="sym-1174530"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::RemoveMountPointInternal

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3382 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::RemoveMountPointInternal(const FString & LocalAbsPath)
```

AST · строки 3382–3410

```
3384 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3385 Объявляет — int32 ExistingIndex = FindLowerBoundMountPoint(LocalAbsPath);
3386 Если (ExistingIndex == MountDirs.Num() || !FPathViews::Equals(MountDirs[ExistingIndex]->GetLocalAbsPath(), LocalAbsPath))
3388   Завершает вызов без значения
3390 Объявляет — TUniquePtr<FMountDir> Mount = MoveTemp(MountDirs[ExistingIndex]);
3391 Вызывает MountDirs.RemoveAt(ExistingIndex)
3392 Объявляет — FMountDir* ParentMount = Mount->GetParentMount();
3394 Если (ParentMount)
3396   Перебор — for (FMountDir* ChildMount : Mount->GetChildMounts())
3398     Вызывает ParentMount->AddChildMount(ChildMount)
3399     Вызывает ChildMount->SetParentMount(ParentMount)
3401   Вызывает ParentMount->RemoveChildMount(Mount.Get())
3403 Иначе
3405   Перебор — for (FMountDir* ChildMount : Mount->GetChildMounts())
3407     Вызывает ChildMount->SetParentMount(nullptr)
```

<a id="sym-1174531"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnDirectoryCreated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3412 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnDirectoryCreated(FStringView LocalAbsPath)
```

AST · строки 3412–3443

```
3414 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3415 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3416 Объявляет — FMountDir* MountDir = FindContainingMountPoint(LocalAbsPath);
3417 Если (!MountDir || !MountDir->IsMonitored(LocalAbsPath))
3419   Завершает вызов без значения
3422 Объявляет — FStringView MountRelPath;
3423 Вызывает verify(FPathViews::TryMakeChildPathRelativeTo(LocalAbsPath, MountDir->GetLocalAbsPath(), MountRelPath))
3424 Объявляет — TStringBuilder<128> LongPackageName;
3425 Операция — LongPackageName << MountDir->GetLongPackageName()
3426 Вызывает FPathViews::AppendPath(LongPackageName, MountRelPath)
3427 Если (FPackageName::DoesPackageNameContainInvalidCharacters(LongPackageName))
3429   Завершает вызов без значения
3432 Объявляет — FDiscoveredPathData DirData;
3433 Записывает в DirData.LocalAbsPath значение LocalAbsPath
3434 Записывает в DirData.LongPackageName значение LongPackageName
3435 Записывает в DirData.RelPath значение FPathViews::GetCleanFilename(MountRelPath)
3441 Вызывает SetIsIdle(false)
3442 Вызывает AddDiscovered(DirData.LocalAbsPath, DirData.LongPackageName, TConstArrayView<FDiscoveredPathData>(&DirData, 1), TConstArrayView<FDiscoveredPathData>())
```

<a id="sym-1174532"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnFilesCreated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3445 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnFilesCreated(TConstArrayView<FString> LocalAbsPaths)
```

AST · строки 3445–3454

```
3447 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
3448 Объявляет — FGathererScopeLock TreeScopeLock(&TreeLock);
3449 Вызывает SetIsIdle(false)
3450 Перебор — for (const FString& LocalAbsPath : LocalAbsPaths)
3452   Вызывает OnFileCreated(LocalAbsPath)
```

<a id="sym-1174533"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::OnFileCreated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3456 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::OnFileCreated(const FString & LocalAbsPath)
```

AST · строки 3456–3500

```
3458 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3460 Объявляет — FMountDir* MountDir = FindContainingMountPoint(LocalAbsPath);
3461 Если (!MountDir)
3464   Завершает вызов без значения
3466 Объявляет — FFileStatData StatData = IFileManager::Get().GetStatData(*LocalAbsPath);
3467 Если (!StatData.bIsValid || StatData.bIsDirectory)
3470   Завершает вызов без значения
3473 Объявляет — FString FileRelPath;
3474 Объявляет — FScanDir::FInherited MonitorData;
3475 Объявляет — FScanDir* ScanDir = MountDir->GetControllingDir(LocalAbsPath, false /* bIsDirectory */, MonitorData, FileRelPath);
3476 Если (!ScanDir || !MonitorData.IsMonitored())
3479   Завершает вызов без значения
3482 Объявляет — FStringView RelPathFromParentDir = FPathViews::GetCleanFilename(FileRelPath);
3483 Объявляет — EGatherableFileType FileType = GetFileType(RelPathFromParentDir);
3484 Если (FileType != EGatherableFileType::Invalid)
3486   Объявляет — FStringView FileRelPathNoExt = FPathViews::GetBaseFilenameWithPath(FileRelPath);
3487   Если (!DoesPathContainInvalidCharacters(FileType, FileRelPathNoExt))
3489     Объявляет — TStringBuilder<256> LongPackageName;
3490     Операция — LongPackageName << MountDir->GetLongPackageName()
3491     Вызывает FPathViews::AppendPath(LongPackageName, ScanDir->GetMountRelPath())
3492     Вызывает FPathViews::AppendPath(LongPackageName, FileRelPathNoExt)
3493     Вызывает AddDiscoveredFile(FDiscoveredPathData(LocalAbsPath, LongPackageName, RelPathFromParentDir, StatData.ModificationTime, StatData.bIsReadOnly, FileType))
3494     Если (FPathViews::IsPathLeaf(FileRelPath))
3496       Вызывает ScanDir->MarkFileAlreadyScanned(FileRelPath)
```

<a id="sym-1174534"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindContainingMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3502 · function

```
FMountDir * UE::AssetDataGather::Private::FAssetDataDiscovery::FindContainingMountPoint(FStringView LocalAbsPath)
```

AST · строки 3502–3530

```
3504 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3505 Объявляет — int32 Index = FindLowerBoundMountPoint(LocalAbsPath);
3507 Если (Index < MountDirs.Num() && FPathViews::Equals(MountDirs[Index]->GetLocalAbsPath(), LocalAbsPath))
3509   Возвращает MountDirs[Index].Get()
3517 Если (Index > 0)
3519   Объявляет — FMountDir* Previous = MountDirs[Index - 1].Get();
3520   Цикл с условием — while (Previous)
3522     Если (FPathViews::IsParentPathOf(Previous->GetLocalAbsPath(), LocalAbsPath))
3524       Возвращает Previous
3526     Записывает в Previous значение Previous->GetParentMount()
3529 Возвращает nullptr
```

<a id="sym-1174535"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindContainingMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3532 · function

```
const FMountDir * UE::AssetDataGather::Private::FAssetDataDiscovery::FindContainingMountPoint(FStringView LocalAbsPath) const
```

AST · строки 3532–3536

```
3534 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3535 Возвращает const_cast<FAssetDataDiscovery*>(this)->FindContainingMountPoint(LocalAbsPath)
```

<a id="sym-1174536"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3538 · function

```
FMountDir * UE::AssetDataGather::Private::FAssetDataDiscovery::FindMountPoint(FStringView LocalAbsPath)
```

AST · строки 3538–3547

```
3540 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3541 Объявляет — int32 Index = FindLowerBoundMountPoint(LocalAbsPath);
3542 Если (Index != MountDirs.Num() && FPathViews::Equals(MountDirs[Index]->GetLocalAbsPath(), LocalAbsPath))
3544   Возвращает MountDirs[Index].Get()
3546 Возвращает nullptr
```

<a id="sym-1174537"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindOrAddMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3549 · function

```
FMountDir & UE::AssetDataGather::Private::FAssetDataDiscovery::FindOrAddMountPoint(FStringView LocalAbsPath,FStringView LongPackageName)
```

Границы Ctags · строки 3549–3559

```
3551 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3552 Объявляет — int32 Index = FindLowerBoundMountPoint(LocalAbsPath);
3553 Если (Index != MountDirs.Num() && FPathViews::Equals(MountDirs[Index]->GetLocalAbsPath(), LocalAbsPath))
3556   Возвращает *MountDirs[Index]
3558 Возвращает *MountDirs.EmplaceAt_GetRef(Index, new FMountDir(*this, LocalAbsPath, LongPackageName))
```

<a id="sym-1174538"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindLowerBoundMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3561 · function

```
int32 UE::AssetDataGather::Private::FAssetDataDiscovery::FindLowerBoundMountPoint(FStringView LocalAbsPath) const
```

AST · строки 3561–3569

```
3563 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TreeLock)
3564 Возвращает Algo::LowerBound(MountDirs, LocalAbsPath, [](const TUniquePtr<FMountDir>& MountDir, FStringView LocalAbsPath) { return FPathViews::Less(MountDir->GetLocalAbsPath(), LocalAbsPath); } )
```

<a id="sym-1174539"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FindLowerBoundMountPoint::__anone94915671802

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3565 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::FindLowerBoundMountPoint::__anone94915671802(const TUniquePtr<FMountDir>& MountDir, FStringView LocalAbsPath)
```

Лямбда AST · строки 3565–3567

```
3564 Захват лямбды — []
3566 Возвращает FPathViews::Less(MountDir->GetLocalAbsPath(), LocalAbsPath)
```

<a id="sym-1174540"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::AddDiscovered

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3571 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::AddDiscovered(FStringView DirAbsPath,FStringView DirPackagePath,TConstArrayView<FDiscoveredPathData> SubDirs,TConstArrayView<FDiscoveredPathData> Files)
```

AST · строки 3571–3596

```
3575 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
3577 Если (UE::AssetDataGather::Private::bIgnoreEmptyDirectories)
3580   Вызывает DiscoveredDirectories.Add(FString(DirPackagePath))
3582 Иначе
3585   Перебор — for (const FDiscoveredPathData& SubDir : SubDirs)
3587     Вызывает DiscoveredDirectories.Add(FString(SubDir.LongPackageName))
3591 Если (Files.Num())
3593   Вызывает DiscoveredFiles.Emplace(DirAbsPath, Files)
3594   Обновляет NumDiscoveredFiles операцией += с Files.Num()
```

<a id="sym-1174541"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::AddDiscoveredFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3598 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::AddDiscoveredFile(FDiscoveredPathData && File)
```

AST · строки 3598–3603

```
3600 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
3601 Вызывает DiscoveredSingleFiles.Emplace(MoveTemp(File))
3602 Операция — NumDiscoveredFiles++
```

<a id="sym-1174542"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::GetFileType

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3605 · function

```
EGatherableFileType UE::AssetDataGather::Private::FAssetDataDiscovery::GetFileType(FStringView FilePath)
```

AST · строки 3605–3623

```
3607 Если (FPackageName::IsPackageFilename(FilePath))
3609   Возвращает EGatherableFileType::PackageFile
3611 Иначе
3611   Если (FilePath.EndsWith(TEXT(".verse")))
3613     Возвращает EGatherableFileType::VerseFile
3615   Иначе
3615     Если (FilePath.EndsWith(TEXT(".vmodule")))
3617       Возвращает EGatherableFileType::VerseModule
3619     Иначе
3621       Возвращает EGatherableFileType::Invalid
```

<a id="sym-1174543"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FDirectoryResult::FDirectoryResult

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3625 · function

```
UE::AssetDataGather::Private::FAssetDataDiscovery::FDirectoryResult::FDirectoryResult(FStringView InDirAbsPath,TConstArrayView<FDiscoveredPathData> InFiles)
```

Границы Ctags · строки 3625–3634

```
3628 Вызывает Files.Reserve(InFiles.Num())
3629 Перебор — for (const FDiscoveredPathData& DiscoveredFile : InFiles)
3631   Вызывает Files.Emplace(DiscoveredFile)
```

<a id="sym-1174544"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::FMemoryViewReader

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3644 · prototype

```
UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::FMemoryViewReader()
```

Явное объявление · строки 3644–3644

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1174545"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::FMemoryViewReader

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3645 · function

```
UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::FMemoryViewReader(FMemoryView Data)
```

AST · строки 3645–3645

```
3645 Инициализирует — : Remaining(Data), TotalSize(Data.GetSize())
3645 Пустое тело функции.
```

<a id="sym-1174546"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::GetRemainingSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3647 · function

```
uint64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::GetRemainingSize() const
```

Возвращает результат Remaining.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3647–3647

```
3647 Возвращает Remaining.GetSize()
```

<a id="sym-1174547"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::GetTotalSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3648 · function

```
uint64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::GetTotalSize() const
```

AST · строки 3648–3648

```
3648 Возвращает TotalSize
```

<a id="sym-1174548"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::Tell

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3649 · function

```
uint64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::Tell() const
```

AST · строки 3649–3649

```
3649 Возвращает TotalSize - Remaining.GetSize()
```

<a id="sym-1174549"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::Load

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3651 · function

```
FMemoryView UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::Load(uint64 Size)
```

AST · строки 3651–3657

```
3653 Вызывает check(Size <= Remaining.GetSize())
3654 Объявляет — FMemoryView Out(Remaining.GetData(), Size);
3655 Обновляет Remaining операцией += с Size
3656 Возвращает Out
```

<a id="sym-1174550"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::Load

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3659 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::Load(FMutableMemoryView Out)
```

AST · строки 3659–3666

```
3661 Объявляет — FMemoryView In = Load(Out.GetSize());
3662 Если (In.GetSize())
3664   Вызывает FMemory::Memcpy(Out.GetData(), In.GetData(), In.GetSize())
```

<a id="sym-1174551"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::Load

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3669 · function

```
T UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::Load()
```

AST · строки 3669–3674

```
3671 Операция — static_assert(std::is_integral_v<T>, "Only integer loading supported");
3672 Операция — static_assert(PLATFORM_LITTLE_ENDIAN, "Byte-swapping not implemented");
3673 Возвращает FPlatformMemory::ReadUnaligned<T>(Load(sizeof(T)).GetData())
```

<a id="sym-1174552"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::TryLoad

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3677 · function

```
TOptional<T> UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FMemoryViewReader::TryLoad()
```

AST · строки 3677–3680

```
3679 Возвращает sizeof(T) <= Remaining.GetSize() ? Load<T>() : TOptional<T>()
```

<a id="sym-1174553"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::LoadBlockHeader

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3698 · function

```
TOptional<FBlockHeader> UE::AssetDataGather::Private::AssetRegistryBackwardCompat::LoadBlockHeader(FMemoryView Data)
```

AST · строки 3698–3715

```
3700 Вызывает check(Data.GetSize() == sizeof(FBlockHeader))
3702 Объявляет — FMemoryViewReader Reader(Data);
3703 Объявляет — FBlockHeader Header;
3704 Записывает в Header.Magic значение Reader.Load<uint32>()
3705 Записывает в Header.Size значение Reader.Load<uint32>()
3706 Записывает в Header.Checksum значение Reader.Load<uint64>()
3708 Если (Header.Magic != BlockMagic)
3710   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Wrong block magic (0x%x)", Header.Magic)
3711   Возвращает {}
3714 Возвращает Header
```

<a id="sym-1174554"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::CalculateBlockChecksum

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3717 · function

```
uint64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::CalculateBlockChecksum(FMemoryView Data)
```

AST · строки 3717–3720

```
3719 Возвращает INTEL_ORDER64(FXxHash64::HashBuffer(Data).Hash)
```

<a id="sym-1174555"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::FBlock

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3732 · function

```
UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::FBlock(uint32 Size)
```

Передаёт управление Reset с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 3732–3732

```
3732 Вызывает Reset(Size)
```

<a id="sym-1174556"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::~FBlock

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3733 · function

```
UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::~FBlock()
```

Передаёт управление FMemory::Free с аргументами Begin. Сам вызов записан как отдельная инструкция.

AST · строки 3733–3733

```
3733 Вызывает FMemory::Free(Begin)
```

<a id="sym-1174557"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetCapacity

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3734 · function

```
uint64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetCapacity() const
```

AST · строки 3734–3734

```
3734 Возвращает End - Begin
```

<a id="sym-1174558"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetUsedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3735 · function

```
uint64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetUsedSize() const
```

AST · строки 3735–3735

```
3735 Возвращает Cursor - Begin
```

<a id="sym-1174559"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetRemainingSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3736 · function

```
uint64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetRemainingSize() const
```

AST · строки 3736–3736

```
3736 Возвращает End - Cursor
```

<a id="sym-1174560"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetUsed

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3737 · function

```
FMutableMemoryView UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetUsed() const
```

AST · строки 3737–3737

```
3737 Возвращает {Begin, GetUsedSize()}
```

<a id="sym-1174561"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetRemaining

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3738 · function

```
FMutableMemoryView UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::GetRemaining() const
```

AST · строки 3738–3738

```
3738 Возвращает {Cursor, GetRemainingSize()}
```

<a id="sym-1174562"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::Reset

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3740 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::Reset(uint32 Size)
```

AST · строки 3740–3752

```
3742 Если (GetCapacity() < Size)
3744   Вызывает FMemory::Free(Begin)
3745   Записывает в Begin значение (uint8*)FMemory::Malloc(Size)
3750 Записывает в End значение Begin + Size
3751 Записывает в Cursor значение Begin
```

<a id="sym-1174563"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::Write

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3754 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::Write(FMemoryView In)
```

AST · строки 3754–3762

```
3756 Вызывает check(GetRemainingSize() >= In.GetSize())
3757 Если (In.GetSize())
3759   Вызывает FMemory::Memcpy(Cursor, In.GetData(), In.GetSize())
3761 Обновляет Cursor операцией += с In.GetSize()
```

<a id="sym-1174564"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::Read

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3764 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FBlock::Read(FMutableMemoryView Out)
```

AST · строки 3764–3772

```
3766 Вызывает check(GetRemainingSize() >= Out.GetSize())
3767 Если (Out.GetSize())
3769   Вызывает FMemory::Memcpy(Out.GetData(), Cursor, Out.GetSize())
3771 Обновляет Cursor операцией += с Out.GetSize()
```

<a id="sym-1174565"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::SaveBlock

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3777 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::SaveBlock()
```

AST · строки 3777–3788

```
3779 Объявляет — FBlockHeader Header;
3780 Записывает в Header.Magic значение BlockMagic
3781 Записывает в Header.Size значение IntCastChecked<uint32>(Block.GetUsedSize())
3782 Записывает в Header.Checksum значение CalculateBlockChecksum(Block.GetUsed())
3783 Операция — InnerArchive << Header.Magic << Header.Size << Header.Checksum
3785 Вызывает InnerArchive.Serialize(Block.Begin, Header.Size)
3787 Записывает в Block.Cursor значение Block.Begin
```

<a id="sym-1174566"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::LoadBlock

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3790 · function

```
bool UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::LoadBlock()
```

AST · строки 3790–3823

```
3792 Вызывает check(Block.GetRemainingSize() == 0)
3794 Объявляет — uint8 HeaderData[sizeof(FBlockHeader)];
3795 Вызывает InnerArchive.Serialize(HeaderData, sizeof(HeaderData))
3796 Если (InnerArchive.IsError())
3798   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Couldn't read block header")
3799   Возвращает false
3802 Если (TOptional<FBlockHeader> Header = LoadBlockHeader(MakeMemoryView(HeaderData)))
3804   Вызывает Block.Reset(Header->Size)
3806   Вызывает InnerArchive.Serialize(Block.Begin, Header->Size)
3808   Если (InnerArchive.IsError())
3810     Вызывает UE_LOGF(LogAssetRegistry, Warning, "Couldn't read block data")
3811     Возвращает false
3813   Иначе
3813     Если (CalculateBlockChecksum(Block.GetRemaining()) != Header->Checksum)
3815       Вызывает UE_LOGF(LogAssetRegistry, Warning, "Wrong block checksum")
3816       Возвращает false
3819   Возвращает true
3822 Возвращает false
```

<a id="sym-1174567"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FChecksumArchiveBase

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3826 · function

```
UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::FChecksumArchiveBase(FArchive & Inner)
```

AST · строки 3826–3829

```
3827 Инициализирует — : FArchiveProxy(Inner) , Block(IsLoading() ? 0 : SaveBlockSize)
3829 Пустое тело функции.
```

<a id="sym-1174568"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::~FChecksumArchiveBase

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3832 · function

```
UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::~FChecksumArchiveBase()
```

AST · строки 3832–3838

```
3834 Если (!IsLoading() && Block.GetUsedSize() > 0)
3836   Вызывает SaveBlock()
```

<a id="sym-1174569"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::GetCurrentBlock

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3839 · function

```
const FBlock & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::GetCurrentBlock() const
```

Границы Ctags · строки 3839–3842

```
3841 Возвращает Block
```

<a id="sym-1174570"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::Save

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3844 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::Save(FMemoryView Data)
```

AST · строки 3844–3854

```
3846 Цикл — for (uint64 Size = Block.GetRemainingSize(); Size < Data.GetSize(); Size = Block.GetRemainingSize())
3848   Вызывает Block.Write(Data.Left(Size))
3849   Обновляет Data операцией += с Size
3850   Вызывает SaveBlock()
3853 Вызывает Block.Write(Data)
```

<a id="sym-1174571"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::Load

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3856 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::Load(FMutableMemoryView Data)
```

AST · строки 3856–3877

```
3858 Если (IsError())
3860   Завершает вызов без значения
3863 Цикл — for (uint64 Size = Block.GetRemainingSize(); Size < Data.GetSize(); Size = Block.GetRemainingSize())
3865   Вызывает Block.Read(Data.Left(Size))
3866   Обновляет Data операцией += с Size
3868   Если (!LoadBlock())
3870     Вызывает UE_LOGF(LogAssetRegistry, Warning, "Integrity check failed, '%ls' cache will be discarded", *InnerArchive.GetArchiveName())
3871     Вызывает SetError()
3872     Завершает вызов без значения
3876 Вызывает Block.Read(Data)
```

<a id="sym-1174572"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3882 · function

```
FArchive & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<(FText & Value)
```

Границы Ctags · строки 3882–3882

```
3882 Возвращает FArchive::operator<<(Value)
```

<a id="sym-1174573"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::SerializeBits

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3883 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::SerializeBits(void * Bits,int64 LengthBits)
```

Передаёт управление FArchive::SerializeBits с аргументами Bits, LengthBits. Сам вызов записан как отдельная инструкция.

AST · строки 3883–3883

```
3883 Вызывает FArchive::SerializeBits(Bits, LengthBits)
```

<a id="sym-1174574"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::SerializeInt

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3884 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::SerializeInt(uint32 & Value,uint32 Max)
```

Передаёт управление FArchive::SerializeInt с аргументами Value, Max. Сам вызов записан как отдельная инструкция.

AST · строки 3884–3884

```
3884 Вызывает FArchive::SerializeInt(Value, Max)
```

<a id="sym-1174575"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::SerializeIntPacked

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3885 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::SerializeIntPacked(uint32 & Value)
```

Передаёт управление FArchive::SerializeIntPacked с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 3885–3885

```
3885 Вызывает FArchive::SerializeIntPacked(Value)
```

<a id="sym-1174576"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3890 · function

```
FArchive & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<(FName & Value)
```

Границы Ctags · строки 3890–3890

```
3890 Вызывает unimplemented()
3890 Возвращает *this
```

<a id="sym-1174577"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3891 · function

```
FArchive & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<(UObject * & Value)
```

Границы Ctags · строки 3891–3891

```
3891 Вызывает unimplemented()
3891 Возвращает *this
```

<a id="sym-1174578"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3892 · function

```
FArchive & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 3892–3892

```
3892 Вызывает unimplemented()
3892 Возвращает *this
```

<a id="sym-1174579"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3893 · function

```
FArchive & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 3893–3893

```
3893 Вызывает unimplemented()
3893 Возвращает *this
```

<a id="sym-1174580"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3894 · function

```
FArchive & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 3894–3894

```
3894 Вызывает unimplemented()
3894 Возвращает *this
```

<a id="sym-1174581"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3895 · function

```
FArchive & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 3895–3895

```
3895 Вызывает unimplemented()
3895 Возвращает *this
```

<a id="sym-1174582"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3896 · function

```
FArchive & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 3896–3896

```
3896 Вызывает unimplemented()
3896 Возвращает *this
```

<a id="sym-1174583"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3897 · function

```
FArchive & UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::operator <<(FField * & Value)
```

Границы Ctags · строки 3897–3897

```
3897 Вызывает unimplemented()
3897 Возвращает *this
```

<a id="sym-1174584"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::Seek

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3899 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveBase::Seek(int64 InPos)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3899–3899

```
3899 Вызывает unimplemented()
```

<a id="sym-1174585"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveReader::Serialize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3906 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveReader::Serialize(void * V,int64 Len)
```

AST · строки 3906–3906

```
3906 Вызывает Load(FMutableMemoryView(V, Len))
```

<a id="sym-1174586"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveReader::Tell

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3907 · function

```
int64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumArchiveReader::Tell()
```

AST · строки 3907–3907

```
3907 Возвращает InnerArchive.Tell() - GetCurrentBlock().GetRemainingSize()
```

<a id="sym-1174587"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::FChecksumViewReader

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3914 · function

```
UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::FChecksumViewReader(FMemoryViewReader && Reader,FStringView InFileName)
```

AST · строки 3914–3919

```
3915 Инициализирует — : RemainingBlocks(MoveTemp(Reader)) , FileName(InFileName)
3918 Вызывает SetIsLoading(true)
```

<a id="sym-1174588"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::Seek

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3926 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::Seek(int64)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3926–3926

```
3926 Вызывает unimplemented()
```

<a id="sym-1174589"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::Tell

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3927 · function

```
int64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::Tell()
```

AST · строки 3927–3927

```
3927 Возвращает RemainingBlocks.Tell() - CurrentBlock.GetRemainingSize()
```

<a id="sym-1174590"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::TotalSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3928 · function

```
int64 UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::TotalSize()
```

Возвращает результат RemainingBlocks.GetTotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3928–3928

```
3928 Возвращает RemainingBlocks.GetTotalSize()
```

<a id="sym-1174591"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::Serialize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3930 · function

```
void UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::Serialize(void * V,int64 Len)
```

AST · строки 3930–3957

```
3932 Объявляет — FMutableMemoryView Out(V, Len);
3934 Цикл с условием — while (CurrentBlock.GetRemainingSize() < Out.GetSize())
3936   Если (IsError())
3938     Завершает вызов без значения
3941   Объявляет — FMutableMemoryView OutSlice(Out.GetData(), CurrentBlock.GetRemainingSize());
3942   Обновляет Out операцией += с OutSlice.GetSize()
3943   Вызывает CurrentBlock.Load(OutSlice)
3944   Вызывает check(CurrentBlock.GetRemainingSize() == 0)
3946   Объявляет — TOptional<FMemoryView> NextBlock = LoadNextBlock(RemainingBlocks);
3947   Если (!NextBlock)
3949     Вызывает UE_LOGF(LogAssetRegistry, Warning, "Integrity check failed, '%ls' cache will be discarded", *FileName)
3950     Вызывает SetError()
3951     Завершает вызов без значения
3953   Записывает в CurrentBlock значение *NextBlock
3956 Вызывает CurrentBlock.Load(Out)
```

<a id="sym-1174592"></a>

## UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::LoadNextBlock

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 3959 · function

```
FORCENOINLINE TOptional<FMemoryView> UE::AssetDataGather::Private::AssetRegistryBackwardCompat::FChecksumViewReader::LoadNextBlock(FMemoryViewReader & In)
```

AST · строки 3959–3986

```
3961 Если (In.GetRemainingSize() < sizeof(FBlockHeader))
3963   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Couldn't read block header")
3964   Возвращает {}
3967 Если (TOptional<FBlockHeader> Header = LoadBlockHeader(In.Load(sizeof(FBlockHeader))))
3969   Если (Header->Size > In.GetRemainingSize())
3971     Вызывает UE_LOGF(LogAssetRegistry, Warning, "Incomplete block")
3972     Возвращает {}
3975   Объявляет — FMemoryView Block = In.Load(Header->Size);
3976   Если (CalculateBlockChecksum(Block) != Header->Checksum)
3978     Вызывает UE_LOGF(LogAssetRegistry, Warning, "Wrong block checksum")
3979     Возвращает {}
3982   Возвращает Block
3985 Возвращает {}
```

<a id="sym-1174593"></a>

## UE::AssetDataGather::Private::FPreloader::__anone94915671902

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4007 · function

```
UE::AssetDataGather::Private::FPreloader::__anone94915671902()
```

Лямбда AST · строки 4007–4007

```
4007 Захват лямбды — [this]
4007 Вызывает DelayedInitialize()
```

<a id="sym-1174594"></a>

## UE::AssetDataGather::Private::FPreloader::FPreloader

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4004 · function

```
UE::AssetDataGather::Private::FPreloader::FPreloader()
```

AST · строки 4004–4009

```
4007 Инициализирует — :FDelayedAutoRegisterHelper(EDelayedRegisterRunPhase::IniSystemReady, [this]() { DelayedInitialize(); })
4008 Пустое тело функции.
```

<a id="sym-1174595"></a>

## UE::AssetDataGather::Private::FPreloader::~FPreloader

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4011 · function

```
UE::AssetDataGather::Private::FPreloader::~FPreloader()
```

AST · строки 4011–4017

```
4012 Пустое тело функции.
```

<a id="sym-1174596"></a>

## UE::AssetDataGather::Private::FPreloader::Consume

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4019 · function

```
TArray<FCachePayload> UE::AssetDataGather::Private::FPreloader::Consume()
```

AST · строки 4019–4030

```
4021 Вызывает check(bInitialized)
4022 Если (bConsumedGatherCache)
4024   Возвращает {}
4026 Записывает в bConsumedGatherCache значение true
4027 Вызывает PreloadReady.Wait()
4028 Вызывает PreloadReady.Reset()
4029 Возвращает MoveTemp(GatherCachePayloads)
```

<a id="sym-1174597"></a>

## UE::AssetDataGather::Private::FPreloader::ConsumeDiscovery

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4032 · function

```
TUniquePtr<FAssetDataDiscovery> UE::AssetDataGather::Private::FPreloader::ConsumeDiscovery()
```

AST · строки 4032–4041

```
4034 Вызывает check(bInitialized)
4035 Если (bConsumedDiscoveryCache)
4037   Возвращает nullptr
4039 Записывает в bConsumedDiscoveryCache значение true
4040 Возвращает MoveTemp(Discovery)
```

<a id="sym-1174598"></a>

## UE::AssetDataGather::Private::FPreloader::DelayedInitialize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4045 · function

```
void UE::AssetDataGather::Private::FPreloader::DelayedInitialize()
```

AST · строки 4045–4073

```
4047 Вызывает GGatherSettings.Initialize()
4049 Записывает в bCacheWriteEnabled значение GGatherSettings.IsGatherCacheWriteEnabled()
4051 Если (GGatherSettings.IsPreloadDiscoveryCache())
4053   Записывает в Discovery значение MakeUnique<FAssetDataDiscovery>()
4054   Вызывает Discovery->StartAsync()
4056 Если (GGatherSettings.IsPreloadGatherCache())
4058   Объявляет — TArray<FString> CachePaths = GGatherSettings.FindShardedCacheFiles();
4059   Если (CachePaths.IsEmpty())
4061     Записывает в CachePaths значение GGatherSettings.FindLegacyShardedCacheFiles()
4062     Если (CachePaths.Num())
4064       Вызывает UE_LOGF(LogAssetRegistry, Display, "Preload: found %d legacy cache files for migration", CachePaths.Num())
4067   Если (CachePaths.Num())
4069     Записывает в PreloadReady значение Async(EAsyncExecution::TaskGraph, [this, CachePaths=MoveTemp(CachePaths)]() { LoadAsync(CachePaths); })
4072 Записывает в bInitialized значение true
```

<a id="sym-1174599"></a>

## UE::AssetDataGather::Private::FPreloader::DelayedInitialize::__anone94915671a02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4069 · function

```
UE::AssetDataGather::Private::FPreloader::DelayedInitialize::__anone94915671a02()
```

Лямбда AST · строки 4069–4069

```
4069 Захват лямбды — [this, CachePaths=MoveTemp(CachePaths)]
4069 Вызывает LoadAsync(CachePaths)
```

<a id="sym-1174600"></a>

## UE::AssetDataGather::Private::FPreloader::LoadAsync

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4075 · function

```
void UE::AssetDataGather::Private::FPreloader::LoadAsync(const TArray<FString> & Paths)
```

AST · строки 4075–4080

```
4077 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4078 Вызывает CleanupOrphanedCacheFiles(GGatherSettings.GetCacheBaseFilename(), ECacheCleanupContext::PreLoad)
4079 Записывает в GatherCachePayloads значение LoadCacheFiles(Paths, bCacheWriteEnabled)
```

<a id="sym-1174601"></a>

## GetNumberOfReadTaskThreadsToAllow

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4095 · function

```
int32 GetNumberOfReadTaskThreadsToAllow()
```

AST · строки 4095–4109

```
4097 Объявляет — using namespace UE::AssetDataGather::Private;
4098 Вызывает GGatherSettings.Initialize()
4104 Объявляет — const int32 MaxReadThreads = FPlatformMisc::NumberOfCores();
4105 Объявляет — const int32 DefaultNumReadThreads = MaxReadThreads / 2;
4106 Объявляет — const int32 NumReadThreads = FGatherSettings::GARGatherThreads <= 0 ? DefaultNumReadThreads : FGatherSettings::GARGatherThreads;
4107 Объявляет — const int32 MinReadThreads = 1;
4108 Возвращает FMath::Min(MaxReadThreads, FMath::Max(MinReadThreads, NumReadThreads))
```

<a id="sym-1174602"></a>

## FAssetDataGatherer::FAssetDataGatherer

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4111 · function

```
FAssetDataGatherer::FAssetDataGatherer(UAssetRegistryImpl & InRegistryImpl)
```

AST с фрагментами · строки 4111–4164

```
4112 Инициализирует — : AssetRegistry(InRegistryImpl) , Thread(nullptr) , bAsyncEnabled(false) , GatherStartTime(FDateTime::Now()) , IsStopped(0) , IsGatheringPaused(0) , IsProcessingPaused(0) , DelayedSaveAsyncCacheStartTime(0.0) , CurrentSearchTime(0.) , LastCacheWriteTime(0.0) , bHasLoadedCache(false) , bDiscoveryIsComplete(false) , bIsComplete(false) , bIsIdle(false) , bFirstTickAfterIdle(true) , bFinishedInitialDiscovery(false) , bIsInitialSearchCompleted(false) , bIsAdditionalMountSearchInProgress(false) , bGatherOnGameThreadOnly(false) , LastCacheSaveNumUncachedAssetFiles(0) , bIsSavingAsyncCache(false) , bFlushedRetryFiles(false)
4135 Объявляет — using namespace UE::AssetDataGather::Private;
4137 Вызывает GGatherSettings.Initialize()
4139 Объявляет — constexpr bool bEditorExecutable = WITH_EDITOR;
4140 Записывает в bGatherAssetPackageData значение bEditorExecutable || GGatherSettings.IsForceDependsGathering()
4141 Записывает в bGatherDependsData значение GGatherSettings.IsGatherDependsData()
4142 Записывает в bCacheReadEnabled значение GGatherSettings.IsGatherCacheReadEnabled()
4143 Записывает в bCacheWriteEnabled значение GGatherSettings.IsGatherCacheWriteEnabled()
4144 Записывает в bAsyncEnabled значение GGatherSettings.IsAsyncEnabled()
4145 Записывает в LastCacheWriteTime значение FPlatformTime::Seconds()
4148 Записывает в bSynchronousTick значение true
4150 Ветка препроцессора — #if UE_EDITOR
4152   Если (TUniquePtr<FAssetDataDiscovery> PreloadedDiscovery = GPreloader.ConsumeDiscovery())
4154     Записывает в Discovery значение MoveTemp(PreloadedDiscovery)
4156   Фрагмент с неоднозначным синтаксисом — else
4159 Записывает в Discovery значение MakeUnique<UE::AssetDataGather::Private::FAssetDataDiscovery>()
4162 Записывает в FilesToSearch значение MakeUnique<UE::AssetDataGather::Private::FFilesToSearch>()
4163 Записывает в FileReadScheduler значение MakeUnique<FFileReadScheduler>(GetNumberOfReadTaskThreadsToAllow(), bGatherAssetPackageData, bGatherDependsData)
```

<a id="sym-1174603"></a>

## FAssetDataGatherer::~FAssetDataGatherer

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4166 · function

```
FAssetDataGatherer::~FAssetDataGatherer()
```

AST · строки 4166–4188

```
4168 Вызывает EnsureCompletion()
4169 Вызывает NewCachedAssetDataMap.Empty()
4170 Вызывает DiskCachedAssetDataMap.Empty()
4172 Перебор — for (FDiskCachedAssetData* AssetData : NewCachedAssetData)
4174   Операция — delete AssetData
4176 Вызывает NewCachedAssetData.Empty()
4177 Перебор — for (TPair<int32, FDiskCachedAssetData*>& BlockData : DiskCachedAssetBlocks)
4179   Операция — delete[] BlockData.Get<1>()
4181 Вызывает DiskCachedAssetBlocks.Empty()
4185 Вызывает UE::AssetDataGather::Private::CleanupOrphanedCacheFiles( UE::AssetDataGather::Private::GGatherSettings.GetCacheBaseFilename(), UE::AssetDataGather::Private::ECacheCleanupContext::PostWrite)
```

<a id="sym-1174604"></a>

## FAssetDataGatherer::UpdateCacheForSaving

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4190 · function

```
void FAssetDataGatherer::UpdateCacheForSaving()
```

AST · строки 4190–4226

```
4193 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(UpdateCacheForSaving)
```

<a id="sym-1174605"></a>

## FAssetDataGatherer::UpdateCacheForSaving::__anone94915671b02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4206 · function

```
FAssetDataGatherer::UpdateCacheForSaving::__anone94915671b02(int Index)
```

Лямбда AST · строки 4206–4213

```
4205 Захват лямбды — [&AssetRegistryState , &AssetNames, this]
4207 Объявляет — FName AssetName = AssetNames[Index];
4208 Объявляет — FDiskCachedAssetData* CachedData = NewCachedAssetDataMap[AssetName];
4209 Если (FDependsNode* Node = AssetRegistryState.FindDependsNode(AssetName))
4211   Записывает в CachedData->DependencyData.DependsNodeReservations значение FDependsNodeReservations(*Node)
```

<a id="sym-1174606"></a>

## FAssetDataGatherer::UpdateCacheForSaving::__anone94915671c02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4217 · function

```
FAssetDataGatherer::UpdateCacheForSaving::__anone94915671c02(int Index)
```

Лямбда AST · строки 4217–4224

```
4216 Захват лямбды — [&AssetRegistryState, &AssetNames, this]
4218 Объявляет — FName AssetName = AssetNames[Index];
4219 Объявляет — FDiskCachedAssetData* CachedData = DiskCachedAssetDataMap[AssetName];
4220 Если (FDependsNode* Node = AssetRegistryState.FindDependsNode(AssetName))
4222   Записывает в CachedData->DependencyData.DependsNodeReservations значение FDependsNodeReservations(*Node)
```

<a id="sym-1174607"></a>

## FAssetDataGatherer::OnInitialSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4228 · function

```
void FAssetDataGatherer::OnInitialSearchCompleted()
```

AST · строки 4228–4238

```
4230 Если (Discovery)
4232   Вызывает Discovery->OnInitialSearchCompleted()
4235 Вызывает RequestAsyncCacheSave()
4236 Вызывает bIsInitialSearchCompleted.store(true, std::memory_order_relaxed)
4237 Вызывает FileReadScheduler->FreeReadTaskLoaders()
```

<a id="sym-1174608"></a>

## FAssetDataGatherer::OnAdditionalMountSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4240 · function

```
void FAssetDataGatherer::OnAdditionalMountSearchCompleted()
```

AST · строки 4240–4253

```
4242 Если (Discovery)
4244   Вызывает Discovery->OnAdditionalMountSearchCompleted()
4250 Вызывает RequestDelayedAsyncCacheSave()
4251 Вызывает bIsAdditionalMountSearchInProgress.store(false, std::memory_order_relaxed)
4252 Вызывает FileReadScheduler->FreeReadTaskLoaders()
```

<a id="sym-1174609"></a>

## FAssetDataGatherer::StartAsync

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4255 · function

```
void FAssetDataGatherer::StartAsync()
```

AST · строки 4255–4264

```
4257 Если (bAsyncEnabled && !Thread)
4259   Записывает в bSynchronousTick значение false
4260   Записывает в Thread значение FRunnableThread::Create(this, TEXT("FAssetDataGatherer"), 0, TPri_BelowNormal)
4261   Вызывает checkf(Thread, TEXT("Failed to create asset data gatherer thread"))
4262   Вызывает Discovery->StartAsync()
```

<a id="sym-1174610"></a>

## FAssetDataGatherer::Init

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4266 · function

```
bool FAssetDataGatherer::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4266–4269

```
4268 Возвращает true
```

<a id="sym-1174611"></a>

## FAssetDataGatherer::Run

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4271 · function

```
uint32 FAssetDataGatherer::Run()
```

AST · строки 4271–4320

```
4273 Объявляет — constexpr float IdleSleepTime = 0.1f;
4274 Объявляет — constexpr float PausedSleepTime = 0.005f;
4275 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
4277 Цикл с условием — while (!IsStopped || IsCacheSaveReady())
4279   Объявляет — bool bShouldRequestAssetRegistryTick = false;
4280   Объявляет — ETickResult TickResult = InnerTickLoop(false /* bInSynchronousTick */, true /* bContributeToCacheSave */, -1. /* EndTimeSeconds */, &bShouldRequestAssetRegistryTick);
4283   Если (bShouldRequestAssetRegistryTick)
4285     Вызывает TryTickOnBackgroundThread()
4288   Объявляет — bool bLocalIdle = false;
4289   Цикл с условием — while (ShouldBackgroundGatherThreadPauseGathering(bLocalIdle))
4291     Объявляет — UE::AssetRegistry::Impl::EGatherStatus Status = UE::AssetRegistry::Impl::EGatherStatus::Complete;
4292     Если (bLocalIdle)
4294       Записывает в Status значение TryTickOnBackgroundThread()
4298     Если ((Status != UE::AssetRegistry::Impl::EGatherStatus::TickActiveGatherActive) && (Status != UE::AssetRegistry::Impl::EGatherStatus::TickActiveGatherIdle))
4301       Объявляет — const bool bInitialSearchCompleted = bIsInitialSearchCompleted.load(std::memory_order_relaxed);
4302       Объявляет — const bool bAdditionalMountSearchInProgress = bIsAdditionalMountSearchInProgress.load(std::memory_order_relaxed);
4303       Объявляет — const bool bShouldLog = !bInitialSearchCompleted || bAdditionalMountSearchInProgress;
4305       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR_CONDITIONAL("FAssetDataGatherer Sleep", bShouldLog)
4306       Вызывает FPlatformProcess::Sleep(bLocalIdle ? IdleSleepTime : PausedSleepTime)
4309     Если (TickResult == ETickResult::PollDiscovery)
4311       Объявляет — using namespace UE::AssetDataGather::Private;
4315       Вызывает FPlatformProcess::Sleep(FGatherSettings::PollDiscoveryPeriodSeconds)
4319 Возвращает 0
```

<a id="sym-1174612"></a>

## FAssetDataGatherer::InnerTickLoop

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4322 · function

```
FAssetDataGatherer::ETickResult FAssetDataGatherer::InnerTickLoop(bool bInSynchronousTick,bool bContributeToCacheSave,double EndTimeSeconds,bool * bShouldRequestAssetRegistryTick)
```

AST · строки 4322–4405

```
4325 Объявляет — using namespace UE::AssetDataGather::Private;
4326 Объявляет — ETickResult Result = ETickResult::KeepTicking;
4330 Записывает в bContributeToCacheSave значение !bInSynchronousTick || (IsSynchronous() && bContributeToCacheSave)
4332 Объявляет — bool bShouldSaveCache = false;
4333 Объявляет — TArray<TPair<FName, FDiskCachedAssetData*>> AssetsToSave;
4335 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
4336 Объявляет — FGathererScopeLock RunScopeLock(&TickLock);
4337 Объявляет — TGuardValue<bool> ScopeSynchronousTick(bSynchronousTick, bInSynchronousTick);
4338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetDataGatherer::Tick)
4339 Объявляет — double TickStartTime = FPlatformTime::Seconds();
4340 Объявляет — bool bPollDiscovery = true;
4341 Объявляет — double LastPollTimeSeconds = 0;
4343 Цикл — for (;;)
4345   Объявляет — ETickResult TickResult = TickInternal(TickStartTime, bPollDiscovery, bShouldRequestAssetRegistryTick);
4346   Если (EndTimeSeconds > 0. && FPlatformTime::Seconds() > EndTimeSeconds)
4348     Записывает в Result значение ETickResult::Interrupt
4349     Выходит из ближайшего цикла или switch — break;
4351   Если (IsStopped || (!bInSynchronousTick && IsGatheringPaused))
4353     Записывает в Result значение ETickResult::Idle
4354     Выходит из ближайшего цикла или switch — break;
4356   Если (TickResult != ETickResult::KeepTicking && TickResult != ETickResult::PollDiscovery)
4358     Записывает в Result значение TickResult
4359     Выходит из ближайшего цикла или switch — break;
4361   Объявляет — double CurrentTimeSeconds = FPlatformTime::Seconds();
4362   Если (bPollDiscovery)
4364     Записывает в LastPollTimeSeconds значение CurrentTimeSeconds
4366   Если (TickResult == ETickResult::KeepTicking)
4369     Объявляет — float TimeSinceLastPoll = static_cast<float>(CurrentTimeSeconds - LastPollTimeSeconds);
4370     Записывает в bPollDiscovery значение TimeSinceLastPoll > FGatherSettings::PollDiscoveryPeriodSeconds
4372   Иначе
4375     Если (!bPollDiscovery)
4377       Записывает в bPollDiscovery значение true
4379     Иначе
4384       Записывает в Result значение ETickResult::PollDiscovery
4385       Выходит из ближайшего цикла или switch — break;
4389 Если (TickStartTime >= 0.)
4391   Обновляет CurrentSearchTime операцией += с FPlatformTime::Seconds() - TickStartTime
4392   Записывает в TickStartTime значение 0.
4395 Если (bContributeToCacheSave)
4397   Вызывает TryReserveSaveCache(bShouldSaveCache, AssetsToSave)
4400 Если (bShouldSaveCache)
4402   Вызывает TrySaveCacheFile(AssetsToSave, true /*bRequestSaveOnFailure*/)
4404 Возвращает Result
```

<a id="sym-1174613"></a>

## FAssetDataGatherer::ShouldBackgroundGatherThreadPauseGathering

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4407 · function

```
bool FAssetDataGatherer::ShouldBackgroundGatherThreadPauseGathering(bool & bOutGathererIsIdle)
```

AST · строки 4407–4412

```
4409 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
4410 Записывает в bOutGathererIsIdle значение bIsIdle
4411 Возвращает !IsStopped && !IsCacheSaveReady() && (IsGatheringPaused || bIsIdle)
```

<a id="sym-1174614"></a>

## FAssetDataGatherer::TryTickOnBackgroundThread

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4414 · function

```
UE::AssetRegistry::Impl::EGatherStatus FAssetDataGatherer::TryTickOnBackgroundThread()
```

AST · строки 4414–4429

```
4418 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(TickLock)
4419 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
4421 Объявляет — UE::AssetRegistry::Impl::EGatherStatus Status = UE::AssetRegistry::Impl::EGatherStatus::Complete;
4422 Если (!IsGatherOnGameThreadOnly() && (IsProcessingPaused.load(std::memory_order_relaxed) == 0))
4424   Объявляет — IAssetRegistry& Registry = IAssetRegistry::GetChecked();
4425   Записывает в Status значение Cast<UAssetRegistryImpl>(&Registry)->TickOnBackgroundThread()
4428 Возвращает Status
```

<a id="sym-1174615"></a>

## FAssetDataGatherer::TrySaveCacheFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4431 · function

```
bool FAssetDataGatherer::TrySaveCacheFile(const TArray<TPair<FName,FDiskCachedAssetData * >> & AssetsToSave,bool bRequestSaveOnFailure)
```

AST с фрагментами · строки 4431–4602

```
4433 Объявляет — using namespace UE::AssetDataGather::Private;
4434 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Save Cache")
4436 Объявляет — const int32 MaxShards = FPlatformMisc::NumberOfCores();
4437 Объявляет — constexpr int32 CacheShardAssetCount = FGatherSettings::CacheShardAssetCount;
4438 Объявляет — const int32 CacheShards = FMath::RoundUpToPowerOfTwo(FMath::Min((AssetsToSave.Num() + CacheShardAssetCount-1) / CacheShardAssetCount, MaxShards));
4439 Объявляет — const int32 ShardMask = CacheShards - 1;
4440 Объявляет — std::atomic<int64> TotalCacheSize{0};
4441 Объявляет — bool bSuccess = true;
4442 Объявляет — FString CorruptTagText;
4443 Объявляет — bool bCorruptTagDetected = false;
4445 Объявляет — TArray<TArray<TPair<FName, FDiskCachedAssetData*>>> DataPerShard;
4448 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Build Shards")
4449 Вызывает DataPerShard.AddDefaulted(CacheShards)
4450 Перебор — for (TArray<TPair<FName, FDiskCachedAssetData*>>& ShardData : DataPerShard)
4452   Вызывает ShardData.Reserve(AssetsToSave.Num() / CacheShards)
4454 Объявляет — TStringBuilder<256> Buffer;
4455 Перебор — for (const TPair<FName, FDiskCachedAssetData*>& Entry : AssetsToSave)
4457   Вызывает Buffer.Reset()
4458   Операция — Buffer << Entry.Key
4461   Цикл — for (int32 i = 0; i < Buffer.Len(); ++i)
4463     Записывает в Buffer.GetData()[i] значение FChar::ToLower(Buffer.GetData()[i])
4465   Объявляет — uint64 Hash = CityHash64((const char*)Buffer.GetData(), Buffer.Len() * sizeof(TCHAR));
4466   Объявляет — int32 Index = (Hash & ShardMask);
4467   Вызывает DataPerShard[Index].Add(Entry)
4471   Перебор — for (const FAssetData& AssetData : Entry.Value->AssetDataList)
4473     Если (bCorruptTagDetected)
4475       Выходит из ближайшего цикла или switch — break;
4478     Перебор — for (const TPair<FName, FAssetTagValueRef>& TagAndValue : AssetData.TagsAndValues)
4480       Если (TagAndValue.Value.GetStorageString().IsEmpty())
4482         Записывает в bCorruptTagDetected значение true
4483         Записывает в CorruptTagText значение FString::Printf( TEXT("AssetRegistry corruption detected: the TagValue on an AssetData is empty string, which is invalid. ") TEXT("The existing cache will be deleted and the new cache save will be skipped.") TEXT("\n\tAsset: '%s'") TEXT("\n\tKey: '%s', Value: '%s', IsSet: %s, IsFixed: %s"), *AssetData.ToSoftObjectPath().ToString(), *TagAndValue.Key.ToString(), *TagAndValue.Value.GetStorageString(), *LexToString(TagAndValue.Value.IsSet()), *LexToString(TagAndValue.Value.IsFixed()))
4490         Выходит из ближайшего цикла или switch — break;
4499 Объявляет — double LocalLastCacheWriteTime;
4501 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
4502 Записывает в LocalLastCacheWriteTime значение LastCacheWriteTime
4504 Объявляет — double CurrentTime = FPlatformTime::Seconds();
4505 Объявляет — constexpr float WaitTimeBeforeReopen = 0.5f;
4506 Если (CurrentTime < LocalLastCacheWriteTime + WaitTimeBeforeReopen)
4508   Вызывает FPlatformProcess::Sleep(static_cast<float>(LocalLastCacheWriteTime + WaitTimeBeforeReopen - CurrentTime))
4511 Ветка препроцессора — #if CACHEFILE_SYSTEMWIDE_WRITELOCK
4515   Объявляет — UE::FPlatformSystemWideMutex CacheFilesLock = TryLockSystemWideCacheFilesWrites();
4516   Если (!CacheFilesLock.IsValid())
4518     Записывает в bSuccess значение false
4519     Если (bRequestSaveOnFailure && !IsStopped.load(std::memory_order_relaxed))
4521       Вызывает RequestAsyncCacheSave()
4525   Фрагмент с неоднозначным синтаксисом — else
4528 Если (ensureMsgf(!bCorruptTagDetected, TEXT("%s"), *CorruptTagText))
4530   Вызывает IFileManager::Get().MakeDirectory(*GGatherSettings.GetCacheDirectory(), true)
4533   Вызывает ParallelFor(CacheShards, [this, &TotalCacheSize, &DataPerShard](int32 Shard) { TArray<TPair<FName, FDiskCachedAssetData*>>& ShardData = DataPerShard[Shard]; FString BinaryFilename = MakeShardBinaryFilename(GGatherSettings.GetCacheBaseFilename(), Shard); int64 CacheSize = SaveCacheFileInternal(BinaryFilename, ShardData); if (CacheSize > 0) { FString RefFilename = GetShardRefFilename(GGatherSettings.GetCacheBaseFilename(), Shard); if (WriteCacheRefFile(RefFilename, FPaths::GetCleanFilename(BinaryFilename))) { TotalCacheSize += CacheSize; } else { // .ref update failed; delete the orphaned binary so it doesn't accumulate. // The previous .ref still points to a valid (older) binary for this shard. IFileManager::Get().Delete(*BinaryFilename, false, false, true); } } }, EParallelForFlags::BackgroundPriority)
4554   Вызывает UE_LOGF(LogAssetRegistry, Display, "Asset registry cache written as %.1f MiB to %ls_*.ref", static_cast<float>(TotalCacheSize) / 1024.f / 1024.f, *GGatherSettings.GetCacheBaseFilename())
4559   Объявляет — const FString CacheDirectory = FPaths::GetPath(GGatherSettings.GetCacheBaseFilename());
4560   Объявляет — TArray<FString> ExistingRefFiles;
4561   Вызывает IFileManager::Get().FindFiles(ExistingRefFiles, *(GGatherSettings.GetCacheBaseFilename() + TEXT("_*.ref")), true, false)
4562   Перебор — for (const FString& RefFilename : ExistingRefFiles)
4564     Объявляет — FStringView BaseName = FPathViews::GetBaseFilename(FStringView(RefFilename));
4565     Если (int32 Index; BaseName.FindLastChar('_', Index))
4567       Объявляет — int32 ShardNum = 0;
4568       Вызывает LexFromString(ShardNum, BaseName.Mid(Index + 1))
4569       Если (ShardNum >= CacheShards)
4571         Вызывает IFileManager::Get().Delete(*(CacheDirectory / RefFilename), false, false, true)
4579 Иначе
4582   Вызывает UE::AssetDataGather::Private::DeleteCacheFilesWithinLock()
4584   Записывает в bSuccess значение true
4588 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
4589 Записывает в LastCacheWriteTime значение FPlatformTime::Seconds()
4594 Вызывает CleanupOrphanedCacheFiles(GGatherSettings.GetCacheBaseFilename(), ECacheCleanupContext::PostWrite)
4596 Объявляет — FScopedGatheringPause ScopedPause(*this);
4597 Объявляет — FGathererScopeLock TickScopeLock(&TickLock);
4598 Вызывает check(bIsSavingAsyncCache)
4599 Записывает в bIsSavingAsyncCache значение false
4601 Возвращает bSuccess
```

<a id="sym-1174616"></a>

## FAssetDataGatherer::TrySaveCacheFile::__anone94915671d02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4534 · function

```
FAssetDataGatherer::TrySaveCacheFile::__anone94915671d02(int32 Shard)
```

Лямбда AST · строки 4534–4552

```
4533 Захват лямбды — [this, &TotalCacheSize, &DataPerShard]
4535 Объявляет — TArray<TPair<FName, FDiskCachedAssetData*>>& ShardData = DataPerShard[Shard];
4536 Объявляет — FString BinaryFilename = MakeShardBinaryFilename(GGatherSettings.GetCacheBaseFilename(), Shard);
4537 Объявляет — int64 CacheSize = SaveCacheFileInternal(BinaryFilename, ShardData);
4538 Если (CacheSize > 0)
4540   Объявляет — FString RefFilename = GetShardRefFilename(GGatherSettings.GetCacheBaseFilename(), Shard);
4541   Если (WriteCacheRefFile(RefFilename, FPaths::GetCleanFilename(BinaryFilename)))
4543     Обновляет TotalCacheSize операцией += с CacheSize
4545   Иначе
4549     Вызывает IFileManager::Get().Delete(*BinaryFilename, false, false, true)
```

<a id="sym-1174617"></a>

## FAssetDataGatherer::FScopedGatheringPause::FScopedGatheringPause

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4604 · function

```
FAssetDataGatherer::FScopedGatheringPause::FScopedGatheringPause(const FAssetDataGatherer & InOwner)
```

Границы Ctags · строки 4604–4611

```
4607 Если (!Owner.IsSynchronous())
4609   Операция — Owner.IsGatheringPaused++
```

<a id="sym-1174618"></a>

## FAssetDataGatherer::FScopedGatheringPause::~FScopedGatheringPause

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4613 · function

```
FAssetDataGatherer::FScopedGatheringPause::~FScopedGatheringPause()
```

Границы Ctags с фрагментами · строки 4613–4620

```
4615 Если (!Owner.IsSynchronous())
4617   Операция — check(Owner.IsGatheringPaused > 0) Owner.IsGatheringPaused--
```

<a id="sym-1174619"></a>

## FAssetDataGatherer::Stop

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4622 · function

```
void FAssetDataGatherer::Stop()
```

AST · строки 4622–4626

```
4624 Вызывает Discovery->Stop()
4625 Операция — IsStopped++
```

<a id="sym-1174620"></a>

## FAssetDataGatherer::Exit

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4628 · function

```
void FAssetDataGatherer::Exit()
```

AST · строки 4628–4630

```
4629 Пустое тело функции.
```

<a id="sym-1174621"></a>

## FAssetDataGatherer::IsAsyncEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4632 · function

```
bool FAssetDataGatherer::IsAsyncEnabled() const
```

AST · строки 4632–4635

```
4634 Возвращает bAsyncEnabled
```

<a id="sym-1174622"></a>

## FAssetDataGatherer::IsSynchronous

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4637 · function

```
bool FAssetDataGatherer::IsSynchronous() const
```

Результат определяет оператор == для левого операнда Thread и правого операнда nullptr.

AST · строки 4637–4640

```
4639 Возвращает Thread == nullptr
```

<a id="sym-1174623"></a>

## FAssetDataGatherer::EnsureCompletion

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4642 · function

```
void FAssetDataGatherer::EnsureCompletion()
```

AST · строки 4642–4654

```
4644 Вызывает Discovery->EnsureCompletion()
4646 Вызывает Stop()
4648 Если (Thread != nullptr)
4650   Вызывает Thread->WaitForCompletion()
4651   Операция — delete Thread
4652   Записывает в Thread значение nullptr
```

<a id="sym-1174624"></a>

## FAssetDataGatherer::TickInternal

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 4656 · function

```
FAssetDataGatherer::ETickResult FAssetDataGatherer::TickInternal(double & TickStartTime,bool bPollDiscovery,bool * bShouldRequestAssetRegistryTick)
```

AST с фрагментами · строки 4656–5091

```
4658 Объявляет — using namespace UE::AssetDataGather::Private;
4659 Объявляет — using namespace UE::Tasks;
4661 Операция — typedef TInlineAllocator<FGatherSettings::ExpectedMaxBatchSize> FBatchInlineAllocator;
4663 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TickLock)
4664 Объявляет — TArray<FGatheredPathData, FBatchInlineAllocator> LocalFilesToSearch;
4665 Объявляет — TArray<TUniquePtr<FAssetData>, FBatchInlineAllocator> LocalAssetResults;
4666 Объявляет — TArray<TUniquePtr<FAssetData>, FBatchInlineAllocator> LocalAssetResultsForGameThread;
4667 Объявляет — TArray<FPackageDependencyData, FBatchInlineAllocator> LocalDependencyResults;
4668 Объявляет — TArray<FPackageDependencyData, FBatchInlineAllocator> LocalDependencyResultsForGameThread;
4669 Объявляет — TArray<FString, FBatchInlineAllocator> LocalCookedPackageNamesWithoutAssetDataResults;
4670 Объявляет — TArray<FName, FBatchInlineAllocator> LocalVerseResults;
4671 Объявляет — TArray<FString, FBatchInlineAllocator> LocalBlockedResults;
4672 Объявляет — TArray<FString> LocalPriorityDirectories;
4673 Объявляет — FWaitBatchDirectorySet LocalWaitBatchDirectories;
4674 Объявляет — bool bLoadCache = false;
4675 Объявляет — bool bLocalIsCacheWriteEnabled = false;
4676 Объявляет — double LocalLastCacheWriteTime = 0.0;
4677 Объявляет — ETickResult TickResult = ETickResult::KeepTicking;
4678 Если (bShouldRequestAssetRegistryTick)
4680   Записывает в *bShouldRequestAssetRegistryTick значение false
4684 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
4686 Если (bFirstTickAfterIdle)
4688   Записывает в bFirstTickAfterIdle значение false
4689   Записывает в LastCacheWriteTime значение FPlatformTime::Seconds()
4692 Если (bPollDiscovery)
4694   Вызывает IngestDiscoveryResults()
4696 Если (IsEngineStartupModuleLoadingComplete() && !bFlushedRetryFiles)
4698   Записывает в bFlushedRetryFiles значение true
4699   Вызывает FilesToSearch->RetryLaterRetryFiles()
4702 Если (FilesToSearch->GetNumAvailable() == 0 && NumUncachedAssetFilesOutstanding == 0)
4704   Если (WaitBatchDirectories.IsSet())
4706     Вызывает WaitBatchDirectories.Reset()
4707     Записывает в TickResult значение ETickResult::Interrupt
4710   Если (bDiscoveryIsComplete)
4712     Если (TickResult == ETickResult::KeepTicking)
4714       Записывает в TickResult значение ETickResult::Idle
4716     Объявляет — const bool bWasInitialDiscoveryFinished = bFinishedInitialDiscovery;
4717     Вызывает SetIsIdle(true, TickStartTime)
4719   Иначе
4719     Если (TickResult == ETickResult::KeepTicking)
4721       Записывает в TickResult значение ETickResult::PollDiscovery
4724   Возвращает TickResult
4727 Если (WaitBatchDirectories.IsSet())
4729   Если (WaitBatchDirectories->IsEmpty())
4733     Вызывает WaitBatchDirectories.Reset()
4734     Возвращает ETickResult::Interrupt
4739   Записывает в LocalWaitBatchDirectories значение *WaitBatchDirectories
4741 Вызывает DependencyResults.Reserve(FilesToSearch->GetNumAvailable() + DependencyResults.Num())
4742 Вызывает FilesToSearch->PopFront(LocalFilesToSearch, FilesToSearch->GetNumAvailable())
4743 Вызывает FilesToSearch->PopPriorityDirectories(LocalPriorityDirectories)
4745 Если (bCacheReadEnabled && !bHasLoadedCache)
4747   Записывает в bLoadCache значение true
4749 Записывает в LocalLastCacheWriteTime значение LastCacheWriteTime
4751 Записывает в bLocalIsCacheWriteEnabled значение bCacheWriteEnabled
4754 Если (bLoadCache)
4756   Объявляет — double CacheLoadStartTime = FPlatformTime::Seconds();
4757   Объявляет — TArray<FCachePayload> Payloads;
4758   Объявляет — bool bGatherCacheWriteEnabled = false;
4759   Ветка препроцессора — #if UE_EDITOR
4760     Записывает в bGatherCacheWriteEnabled значение GGatherSettings.IsGatherCacheWriteEnabled()
4761     Если (GGatherSettings.IsPreloadGatherCache())
4763       Записывает в Payloads значение GPreloader.Consume()
4765     Фрагмент с неоднозначным синтаксисом — else
4768   Вызывает CleanupOrphanedCacheFiles(GGatherSettings.GetCacheBaseFilename(), ECacheCleanupContext::PreLoad)
4769   Объявляет — TArray<FString> CachePaths = GGatherSettings.FindShardedCacheFiles();
4770   Если (CachePaths.IsEmpty())
4772     Записывает в CachePaths значение GGatherSettings.FindLegacyShardedCacheFiles()
4773     Если (CachePaths.Num())
4775       Вызывает UE_LOGF(LogAssetRegistry, Display, "Found %d legacy cache files for migration from %ls", CachePaths.Num(), *GGatherSettings.GetLegacyCacheBaseFilename())
4779   Записывает в Payloads значение LoadCacheFiles(CachePaths, bGatherCacheWriteEnabled)
4781   Вызывает ConsumeCacheFiles(MoveTemp(Payloads))
4782   Вызывает UE_LOGF(LogAssetRegistry, Display, "AssetDataGatherer spent %.3fs loading caches from %ls.", FPlatformTime::Seconds() - CacheLoadStartTime, *GGatherSettings.GetCacheDirectory())
4785   Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
4786   Записывает в bHasLoadedCache значение true
4791   Записывает в LastCacheWriteTime значение FPlatformTime::Seconds()
4792   Записывает в LocalLastCacheWriteTime значение LastCacheWriteTime
4795 Объявляет — int32 NewCachedAssetFiles = 0;
4796 Объявляет — int32 NewUncachedAssetFiles = 0;
4797 Объявляет — int32 NewOutstandingReads = 0;
4798 Объявляет — int32 NumReadContextsToProcess = 0;
4801 Перебор — for (FGatheredPathData& AssetFileData : LocalFilesToSearch)
4804   Если (UE::AssetDataGather::Private::IsVerseFile(AssetFileData.Type))
4807     Вызывает LocalVerseResults.Emplace(WriteToString<256>(AssetFileData.LongPackageName, FPathViews::GetExtension(AssetFileData.LocalAbsPath, true)))
4808     Переходит к следующей итерации — continue;
4811   Если (AssetFileData.Type != EGatherableFileType::PackageFile)
4813     Вызывает ensureMsgf(false, TEXT("Encountered unrecognized gathered asset %s!"), *AssetFileData.LongPackageName)
4814     Переходит к следующей итерации — continue;
4817   Объявляет — const FName PackageName = *AssetFileData.LongPackageName;
4819   Объявляет — FDiskCachedAssetData** DiskCachedAssetDataPtr = DiskCachedAssetDataMap.Find(PackageName);
4820   Объявляет — FDiskCachedAssetData* DiskCachedAssetData = DiskCachedAssetDataPtr ? *DiskCachedAssetDataPtr : nullptr;
4821   Если (DiskCachedAssetData)
4824     Объявляет — const FDateTime& CachedTimestamp = DiskCachedAssetData->ModificationTime;
4825     Если (AssetFileData.PackageTimestamp != CachedTimestamp)
4827       Записывает в DiskCachedAssetData значение nullptr
4829     Иначе
4829       Если ((!DiskCachedAssetData->DependencyData.PackageName.IsEqual(PackageName, ENameCase::CaseSensitive) && DiskCachedAssetData->DependencyData.PackageName != NAME_None) || DiskCachedAssetData->Extension != FName(FPathViews::GetExtension(AssetFileData.LocalAbsPath)))
4832         Вызывает UE_LOGF(LogAssetRegistry, Display, "Cached dependency data for package '%ls' is invalid. Discarding cached data.", *PackageName.ToString())
4833         Записывает в DiskCachedAssetData значение nullptr
4838   Если (bBlockPackagesWithMarkOfTheWeb && DiskCachedAssetData && DiskCachedAssetData->HasMarkOfTheWeb == UE::AssetRegistry::Private::EOptionalBool::Unset)
4841     Записывает в DiskCachedAssetData значение nullptr
4844   Если (DiskCachedAssetData)
4847     Если (bBlockPackagesWithMarkOfTheWeb && DiskCachedAssetData->HasMarkOfTheWeb == UE::AssetRegistry::Private::EOptionalBool::True)
4852       Записывает в DiskCachedAssetData->HasMarkOfTheWeb значение BoolToOptionalBool( IPlatformFile::GetPlatformPhysical().HasMarkOfTheWeb(AssetFileData.LocalAbsPath))
4854       Если (DiskCachedAssetData->HasMarkOfTheWeb == UE::AssetRegistry::Private::EOptionalBool::True)
4856         Вызывает LocalBlockedResults.Add(AssetFileData.LocalAbsPath)
4858       Переходит к следующей итерации — continue;
4862     Операция — ++NewCachedAssetFiles
4867     Записывает в DiskCachedAssetData->DependencyData.bHasPackageData значение bGatherAssetPackageData
4868     Записывает в DiskCachedAssetData->DependencyData.bHasDependencyData значение bGatherDependsData
4870     Объявляет — bool MustBeHandledByGameThread = false;
4888     Объявляет — TArray<TUniquePtr<FAssetData>, FBatchInlineAllocator>& TargetAssetResults = MustBeHandledByGameThread ? LocalAssetResultsForGameThread : LocalAssetResults;
4889     Объявляет — TArray<FPackageDependencyData, FBatchInlineAllocator>& TargetDependencyResults = MustBeHandledByGameThread ? LocalDependencyResultsForGameThread : LocalDependencyResults;
4891     Вызывает TargetAssetResults.Reserve(TargetAssetResults.Num() + DiskCachedAssetData->AssetDataList.Num())
4892     Перебор — for (const FAssetData& AssetData : DiskCachedAssetData->AssetDataList)
4894       Вызывает TargetAssetResults.Add(MakeUnique<FAssetData>(AssetData))
4896     Объявляет — FPackageDependencyData& DependencyData = TargetDependencyResults.Add_GetRef(DiskCachedAssetData->DependencyData);
4897     Вызывает DependencyData.PackageData.SetIsReadOnly(AssetFileData.bIsReadOnly)
4899     Вызывает AddToCache(PackageName, DiskCachedAssetData)
4901   Иначе
4904     Вызывает FileReadScheduler->AddFile(PackageName, MoveTemp(AssetFileData))
4905     Операция — NewOutstandingReads++
4913 Объявляет — bool bInWaitBatch = !LocalWaitBatchDirectories.IsEmpty();
4914 Вызывает FileReadScheduler->WaitOnDirectoriesAndUpdateWaitList(LocalWaitBatchDirectories)
4917 Вызывает FileReadScheduler->Schedule(LocalPriorityDirectories)
4919 Если (bSynchronousTick)
4923   Вызывает FileReadScheduler->Wait(FTimespan::FromMilliseconds(100.0))
4927 Объявляет — TArray<TUniquePtr<FReadContext>> CompletedReadContexts;
4928 Вызывает FileReadScheduler->CollectCompletedReads(CompletedReadContexts)
4932 Если (bShouldRequestAssetRegistryTick)
4934   Записывает в *bShouldRequestAssetRegistryTick значение !bInWaitBatch && !CompletedReadContexts.IsEmpty()
4938 Перебор — for (TUniquePtr<FReadContext>& ReadContext : CompletedReadContexts)
4940   Если (ReadContext->bCanceled)
4942     Записывает в ReadContext->DirectoryReadTaskData->bHasCanceledRead значение true
4944   Иначе
4944     Если (ReadContext->bResult)
4947       Объявляет — bool bCachePackage = bLocalIsCacheWriteEnabled && ReadContext->CookedPackageNamesWithoutAssetData.Num() == 0 && ensure(ReadContext->AssetFileData.Type == EGatherableFileType::PackageFile);
4950       Если (bCachePackage)
4952         Перебор — for (const FAssetData* AssetData : ReadContext->AssetDataFromFile)
4954           Если (!!(AssetData->PackageFlags & PKG_FilterEditorOnly))
4956             Записывает в bCachePackage значение false
4957             Выходит из ближайшего цикла или switch — break;
4963       Если (bCachePackage)
4966         Объявляет — FDiskCachedAssetData* NewData = new FDiskCachedAssetData(ReadContext->AssetFileData.PackageTimestamp, GatherStartTime, ReadContext->Extension);
4968         Вызывает NewData->AssetDataList.Reserve(ReadContext->AssetDataFromFile.Num())
4969         Перебор — for (const FAssetData* BackgroundAssetData : ReadContext->AssetDataFromFile)
4971           Вызывает NewData->AssetDataList.Add(*BackgroundAssetData)
4974         Записывает в NewData->DependencyData значение ReadContext->DependencyData
4975         Записывает в NewData->HasMarkOfTheWeb значение ReadContext->HasMarkOfTheWeb
4977         Вызывает NewCachedAssetData.Add(NewData)
4978         Вызывает AddToCache(ReadContext->PackageName, NewData)
4981       Объявляет — bool bPackageBlocked = bBlockPackagesWithMarkOfTheWeb && ReadContext->HasMarkOfTheWeb == UE::AssetRegistry::Private::EOptionalBool::True;
4983       Если (bPackageBlocked)
4987         Вызывает LocalBlockedResults.Add(ReadContext->AssetFileData.LocalAbsPath)
4989       Иначе
4991         Операция — ++NewUncachedAssetFiles
4993         Вызывает LocalCookedPackageNamesWithoutAssetDataResults.Append(MoveTemp(ReadContext->CookedPackageNamesWithoutAssetData))
4995         Объявляет — bool MustBeHandledByGameThread = false;
5013         Объявляет — TArray<TUniquePtr<FAssetData>, FBatchInlineAllocator>& TargetAssetResults = MustBeHandledByGameThread ? LocalAssetResultsForGameThread : LocalAssetResults;
5015         Объявляет — TArray<FPackageDependencyData, FBatchInlineAllocator>& TargetDependencyResults = MustBeHandledByGameThread ? LocalDependencyResultsForGameThread : LocalDependencyResults;
5019         Вызывает TargetAssetResults.Append(MoveTemp(ReadContext->AssetDataFromFile))
5020         Объявляет — FPackageDependencyData& DependencyData = TargetDependencyResults.Add_GetRef(MoveTemp(ReadContext->DependencyData));
5021         Вызывает DependencyData.PackageData.SetIsReadOnly(ReadContext->AssetFileData.bIsReadOnly)
5027 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5030 Вызывает AssetResults.Append(MoveTemp(LocalAssetResults))
5031 Вызывает AssetResultsForGameThread.Append(MoveTemp(LocalAssetResultsForGameThread))
5032 Вызывает DependencyResults.Append(MoveTemp(LocalDependencyResults))
5033 Вызывает DependencyResultsForGameThread.Append(MoveTemp(LocalDependencyResultsForGameThread))
5034 Вызывает CookedPackageNamesWithoutAssetDataResults.Append(MoveTemp(LocalCookedPackageNamesWithoutAssetDataResults))
5035 Вызывает VerseResults.Append(MoveTemp(LocalVerseResults))
5036 Вызывает BlockedResults.Append(MoveTemp(LocalBlockedResults))
5038 Обновляет NumUncachedAssetFiles операцией += с NewUncachedAssetFiles
5039 Обновляет NumCachedAssetFiles операцией += с NewCachedAssetFiles
5040 Обновляет NumUncachedAssetFilesOutstanding операцией += с NewOutstandingReads - CompletedReadContexts.Num()
5044 Цикл с условием — while (!CompletedReadContexts.IsEmpty())
5046   Объявляет — TUniquePtr<FReadContext> ReadContext = CompletedReadContexts.Pop(EAllowShrinking::No);
5049   Если (ReadContext->DirectoryReadTaskData->OutstandingReads == 1)
5051     Объявляет — FString Directory = FPaths::GetPath(ReadContext->AssetFileData.LocalAbsPath);
5052     Вызывает check(!Directory.IsEmpty())
5056     Если (bInWaitBatch && !ReadContext->DirectoryReadTaskData->bHasCanceledRead)
5058       Вызывает LocalWaitBatchDirectories.Remove(Directory)
5060     Вызывает FileReadScheduler->RemoveScheduledDirectory(MoveTemp(Directory))
5063   Если (ReadContext->bCanceled)
5065     Вызывает FilesToSearch->AddFileAgainAfterTimeout(MoveTemp(ReadContext->AssetFileData))
5067   Иначе
5067     Если (ReadContext->bCanAttemptAssetRetry)
5070       Вызывает FilesToSearch->AddFileForLaterRetry(MoveTemp(ReadContext->AssetFileData))
5074 Если (bInWaitBatch)
5078   Записывает в WaitBatchDirectories значение MoveTemp(LocalWaitBatchDirectories)
5081 Объявляет — const int32 NumAssetsReadSinceLastCacheWrite = NumUncachedAssetFiles - LastCacheSaveNumUncachedAssetFiles;
5082 Если (bCacheWriteEnabled && !bIsSavingAsyncCache && FPlatformTime::Seconds() - LocalLastCacheWriteTime >= FGatherSettings::MinSecondsToElapseBeforeCacheWrite && NumAssetsReadSinceLastCacheWrite >= FGatherSettings::MinAssetReadsBeforeCacheWrite)
5086   Вызывает RequestAsyncCacheSave()
5087   Записывает в TickResult значение ETickResult::Interrupt
5090 Возвращает TickResult
```

<a id="sym-1174625"></a>

## FAssetDataGatherer::IngestDiscoveryResults

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5093 · function

```
void FAssetDataGatherer::IngestDiscoveryResults()
```

AST · строки 5093–5098

```
5095 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TickLock)
5096 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(ResultsLock)
5097 Вызывает Discovery->GetAndTrimSearchResults(bDiscoveryIsComplete, DiscoveredPaths, *FilesToSearch, NumPathsToSearchAtLastSyncPoint)
```

<a id="sym-1174626"></a>

## FAssetDataGatherer::ReadAssetFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5100 · function

```
bool FAssetDataGatherer::ReadAssetFile(const FString & AssetLongPackageName,const FString & AssetFilename,TArray<FAssetData * > & AssetDataList,FPackageDependencyData & DependencyData,TArray<FString> & CookedPackageNamesWithoutAssetData,bool & OutCanRetry) const
```

AST · строки 5100–5134

```
5102 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetDataGatherer::ReadAssetFile)
5103 Записывает в OutCanRetry значение false
5104 Вызывает AssetDataList.Reset()
5106 Объявляет — FPackageReader PackageReader;
5108 Объявляет — FPackageReader::EOpenPackageResult OpenPackageResult;
5109 Если (!PackageReader.OpenPackageFile(AssetLongPackageName, AssetFilename, &OpenPackageResult))
5113   Объявляет — const bool bAllowRetry = !IsEngineStartupModuleLoadingComplete();
5114   Если (OpenPackageResult == FPackageReader::EOpenPackageResult::CustomVersionMissing)
5116     Записывает в OutCanRetry значение bAllowRetry
5117     Если (!bAllowRetry)
5119       Вызывает UE_LOGF(LogAssetRegistry, Display, "Package %ls uses an unknown custom version and cannot be loaded for the AssetRegistry", *AssetFilename)
5122   Иначе
5124     Записывает в OutCanRetry значение false
5126   Возвращает false
5128 Иначе
5130   Возвращает ReadAssetFile(PackageReader, AssetDataList, DependencyData, CookedPackageNamesWithoutAssetData, (bGatherAssetPackageData ? FPackageReader::EReadOptions::PackageData : FPackageReader::EReadOptions::None) | (bGatherDependsData ? FPackageReader::EReadOptions::Dependencies : FPackageReader::EReadOptions::None))
```

<a id="sym-1174627"></a>

## FAssetDataGatherer::ReadAssetFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5136 · function

```
bool FAssetDataGatherer::ReadAssetFile(FPackageReader & PackageReader,TArray<FAssetData * > & AssetDataList,FPackageDependencyData & DependencyData,TArray<FString> & CookedPackageNamesWithoutAssetData,FPackageReader::EReadOptions Options)
```

AST · строки 5136–5176

```
5139 Объявляет — bool bOutIsCookedWithoutAssetData;
5140 Если (!PackageReader.ReadAssetRegistryData(AssetDataList, bOutIsCookedWithoutAssetData))
5142   Возвращает false
5144 Если (bOutIsCookedWithoutAssetData)
5146   Вызывает CookedPackageNamesWithoutAssetData.Add(PackageReader.GetLongPackageName())
5149 Если (!PackageReader.ReadDependencyData(DependencyData, Options))
5151   Возвращает false
5154 Если (PackageReader.UEVer() >= VER_UE4_ASSETREGISTRY_DEPENDENCYFLAGS && PackageReader.UEVer() < VER_UE4_CORRECT_LICENSEE_FLAG)
5156   Если (EnumHasAnyFlags(Options, FPackageReader::EReadOptions::Dependencies))
5164     Объявляет — FTopLevelAssetPath RedirectorClassPathName = UE::AssetRegistry::GetClassPathObjectRedirector();
5165     Если (Algo::AnyOf(AssetDataList, [RedirectorClassPathName](FAssetData* AssetData) { return AssetData->AssetClassPath == RedirectorClassPathName; }))
5167       Перебор — for (FPackageDependencyData::FPackageDependency& Dependency : DependencyData.PackageDependencies)
5169         Обновляет Dependency.Property операцией |= с UE::AssetRegistry::EDependencyProperty::Game
5175 Возвращает true
```

<a id="sym-1174628"></a>

## FAssetDataGatherer::ReadAssetFile::__anone94915671e02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5165 · function

```
FAssetDataGatherer::ReadAssetFile::__anone94915671e02(FAssetData* AssetData)
```

Лямбда AST · строки 5165–5165

```
5165 Захват лямбды — [RedirectorClassPathName]
5165 Возвращает AssetData->AssetClassPath == RedirectorClassPathName
```

<a id="sym-1174629"></a>

## FAssetDataGatherer::AddToCache

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5178 · function

```
void FAssetDataGatherer::AddToCache(FName PackageName,FDiskCachedAssetData * DiskCachedAssetData)
```

AST · строки 5178–5197

```
5180 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TickLock)
5181 Объявляет — FDiskCachedAssetData*& ValueInMap = NewCachedAssetDataMap.FindOrAdd(PackageName, DiskCachedAssetData);
5182 Если (ValueInMap != DiskCachedAssetData)
5186   Если (DiskCachedAssetData->Extension != ValueInMap->Extension)
5192     Вызывает UE_LOGF(LogAssetRegistry, Display, "Multiple files exist with the same package name %ls but different extensions (%ls and %ls). " "This is invalid and will cause errors; merge or rename or delete one of the files.", *PackageName.ToString(), *ValueInMap->Extension.ToString(), *DiskCachedAssetData->Extension.ToString())
5195   Записывает в ValueInMap значение DiskCachedAssetData
```

<a id="sym-1174630"></a>

## FAssetDataGatherer::GetAndTrimSearchResults

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5199 · function

```
void FAssetDataGatherer::GetAndTrimSearchResults(UE::AssetDataGather::FResults & InOutResults,UE::AssetDataGather::FResultContext & OutContext)
```

AST · строки 5199–5256

```
5202 Объявляет — auto MoveAppendRangeToRingBuffer = [](auto& InOutRingBuffer, auto& InArray) { InOutRingBuffer.MoveAppendRange(InArray.GetData(), InArray.Num()); InArray.Reset(); };
5209 Вызывает GetPackageResults(InOutResults)
5211 Объявляет — bool bNeedsShrink = false;
5213 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5215 Вызывает MoveAppendRangeToRingBuffer(InOutResults.Paths, DiscoveredPaths)
5218 Вызывает MoveAppendRangeToRingBuffer(InOutResults.CookedPackageNamesWithoutAssetData, CookedPackageNamesWithoutAssetDataResults)
5219 Вызывает MoveAppendRangeToRingBuffer(InOutResults.VerseFiles, VerseResults)
5221 Вызывает InOutResults.BlockedFiles.Append(MoveTemp(BlockedResults))
5222 Вызывает BlockedResults.Reset()
5224 Вызывает OutContext.SearchTimes.Append(MoveTemp(SearchTimes))
5225 Вызывает SearchTimes.Reset()
5227 Записывает в OutContext.NumFilesToSearch значение FilesToSearch->Num() + NumUncachedAssetFilesOutstanding
5228 Записывает в OutContext.NumPathsToSearch значение NumPathsToSearchAtLastSyncPoint
5229 Записывает в OutContext.bIsDiscoveringFiles значение !bDiscoveryIsComplete
5232 Объявляет — bool bLocalIsComplete = bIsIdle && FilesToSearch->Num() == 0;
5233 Если (bLocalIsComplete && !bIsComplete)
5235   Записывает в bIsComplete значение true
5236   Записывает в bNeedsShrink значение true
5238 Записывает в OutContext.bIsSearching значение !bLocalIsComplete
5239 Записывает в OutContext.bAbleToProgress значение !bIsIdle
5242 Если (bNeedsShrink)
5244   Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(TickLock)
5245   Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
5246   Объявляет — FScopedGatheringPause ScopedPause(*this);
5247   Объявляет — FGathererScopeLock RunScopeLock(&TickLock);
5248   Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5249   Вызывает Shrink()
5252 Если (GatheredResultsEvent.IsBound())
5254   Вызывает GatheredResultsEvent.Broadcast(InOutResults)
```

<a id="sym-1174631"></a>

## FAssetDataGatherer::GetAndTrimSearchResults::__anone94915671f02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5203 · function

```
FAssetDataGatherer::GetAndTrimSearchResults::__anone94915671f02(auto& InOutRingBuffer, auto& InArray)
```

Лямбда AST · строки 5203–5206

```
5202 Захват лямбды — []
5204 Вызывает InOutRingBuffer.MoveAppendRange(InArray.GetData(), InArray.Num())
5205 Вызывает InArray.Reset()
```

<a id="sym-1174632"></a>

## FAssetDataGatherer::GetDiagnostics

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5258 · function

```
FAssetGatherDiagnostics FAssetDataGatherer::GetDiagnostics()
```

AST · строки 5258–5268

```
5260 Объявляет — FAssetGatherDiagnostics Diag;
5261 Вызывает Discovery->GetDiagnostics(Diag.DiscoveryTimeSeconds, Diag.NumCachedDirectories, Diag.NumUncachedDirectories)
5262 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5263 Записывает в Diag.GatherTimeSeconds значение CumulativeGatherTime
5264 Записывает в Diag.NumCachedAssetFiles значение NumCachedAssetFiles
5265 Записывает в Diag.NumUncachedAssetFiles значение NumUncachedAssetFiles
5266 Записывает в Diag.WallTimeSeconds значение static_cast<float>((FDateTime::Now() - GatherStartTime).GetTotalSeconds())
5267 Возвращает Diag
```

<a id="sym-1174633"></a>

## FAssetDataGatherer::GetPackageResults

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5270 · function

```
void FAssetDataGatherer::GetPackageResults(UE::AssetDataGather::FResults & InOutResults)
```

AST · строки 5270–5296

```
5272 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5274 Перебор — for (TUniquePtr<FAssetData>& AssetData : AssetResults)
5276   Вызывает InOutResults.Assets.Add(AssetData->PackageName, MoveTemp(AssetData))
5278 Вызывает AssetResults.Reset()
5279 Перебор — for (TUniquePtr<FAssetData>& AssetData : AssetResultsForGameThread)
5281   Вызывает InOutResults.AssetsForGameThread.Add(AssetData->PackageName, MoveTemp(AssetData))
5283 Вызывает AssetResultsForGameThread.Reset()
5284 Перебор — for (FPackageDependencyData& DependencyData : DependencyResults)
5286   Объявляет — FName PackageName = DependencyData.PackageName;
5287   Вызывает InOutResults.Dependencies.Add(PackageName, MoveTemp(DependencyData))
5289 Вызывает DependencyResults.Reset()
5290 Перебор — for (FPackageDependencyData& DependencyData : DependencyResultsForGameThread)
5292   Объявляет — FName PackageName = DependencyData.PackageName;
5293   Вызывает InOutResults.DependenciesForGameThread.Add(PackageName, MoveTemp(DependencyData))
5295 Вызывает DependencyResultsForGameThread.Reset()
```

<a id="sym-1174634"></a>

## FAssetDataGatherer::WaitOnPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5298 · function

```
void FAssetDataGatherer::WaitOnPath(FStringView InPath)
```

AST · строки 5298–5312

```
5301 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5302 Если (bIsIdle)
5304   Завершает вызов без значения
5307 Объявляет — FString LocalAbsPath = NormalizeLocalPath(InPath);
5308 Объявляет — UE::AssetDataGather::Private::FPathExistence QueryPath(LocalAbsPath);
5309 Вызывает Discovery->SetPropertiesAndWait(TArrayView<UE::AssetDataGather::Private::FPathExistence>(&QueryPath, 1), false /* bAddToAllowList */, false /* bForceRescan */, false /* bIgnoreDenyListScanFilters */)
5311 Вызывает WaitOnPathsInternal(TArrayView<UE::AssetDataGather::Private::FPathExistence>(&QueryPath, 1))
```

<a id="sym-1174635"></a>

## FAssetDataGatherer::ClearCache

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5314 · function

```
void FAssetDataGatherer::ClearCache()
```

AST · строки 5314–5379

```
5316 Объявляет — bool bOtherThreadIsSavingAsyncCache = false;
5317 Объявляет — bool bWasCacheEnabled = false;
5318 Объявляет — bool bShouldSaveCache = false;
5319 Объявляет — TArray<TPair<FName, FDiskCachedAssetData*>> AssetsToSave;
5321 Объявляет — FGathererScopeLock TickScopeLock(&TickLock);
5323 Вызывает TryReserveSaveCache(bShouldSaveCache, AssetsToSave)
5325 Записывает в bWasCacheEnabled значение bCacheWriteEnabled || bCacheReadEnabled
5326 Записывает в bCacheWriteEnabled значение false
5327 Записывает в bCacheReadEnabled значение false
5328 Записывает в bOtherThreadIsSavingAsyncCache значение bIsSavingAsyncCache && !bShouldSaveCache
5331 Если (!bWasCacheEnabled)
5333   Завершает вызов без значения
5339 Цикл с условием — while (bOtherThreadIsSavingAsyncCache)
5341   Объявляет — constexpr float WaitForSaveCompleteTime = .001f;
5342   Вызывает FPlatformProcess::Sleep(WaitForSaveCompleteTime)
5343   Объявляет — FGathererScopeLock TickScopeLock(&TickLock);
5344   Записывает в bOtherThreadIsSavingAsyncCache значение bIsSavingAsyncCache
5347 Если (bShouldSaveCache)
5350   Вызывает TrySaveCacheFile(AssetsToSave)
5354 Объявляет — FGathererScopeLock TickScopeLock(&TickLock);
5358 Вызывает check(!bIsSavingAsyncCache)
5359 Вызывает NewCachedAssetDataMap.Empty()
5360 Вызывает DiskCachedAssetDataMap.Empty()
5362 Перебор — for (FDiskCachedAssetData* AssetData : NewCachedAssetData)
5364   Операция — delete AssetData
5366 Вызывает NewCachedAssetData.Empty()
5367 Перебор — for (TPair<int32, FDiskCachedAssetData*>& BlockData : DiskCachedAssetBlocks)
5369   Операция — delete[] BlockData.Get<1>()
5371 Вызывает DiskCachedAssetBlocks.Empty()
5376 Вызывает UE::AssetDataGather::Private::CleanupOrphanedCacheFiles( UE::AssetDataGather::Private::GGatherSettings.GetCacheBaseFilename(), UE::AssetDataGather::Private::ECacheCleanupContext::PostWrite)
```

<a id="sym-1174636"></a>

## FAssetDataGatherer::ScanPathsSynchronous

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5381 · function

```
void FAssetDataGatherer::ScanPathsSynchronous(const TArray<FString> & InLocalPaths,bool bForceRescan,bool bIgnoreDenyListScanFilters)
```

AST · строки 5381–5399

```
5384 Объявляет — TArray<UE::AssetDataGather::Private::FPathExistence> QueryPaths;
5385 Вызывает QueryPaths.Reserve(InLocalPaths.Num())
5386 Перебор — for (const FString& LocalPath : InLocalPaths)
5388   Вызывает QueryPaths.Add(UE::AssetDataGather::Private::FPathExistence(NormalizeLocalPath(LocalPath)))
5391 Вызывает Discovery->SetPropertiesAndWait(QueryPaths, true /* bAddToAllowList */, bForceRescan, bIgnoreDenyListScanFilters)
5394 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5395 Вызывает SetIsIdle(false)
5398 Вызывает WaitOnPathsInternal(QueryPaths)
```

<a id="sym-1174637"></a>

## FAssetDataGatherer::WaitOnPathsInternal

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5401 · function

```
void FAssetDataGatherer::WaitOnPathsInternal(TArrayView<UE::AssetDataGather::Private::FPathExistence> QueryPaths)
```

AST · строки 5401–5459

```
5403 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
5406 Объявляет — FScopedGatheringPause ScopedPause(*this);
5407 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
5409 Объявляет — FGathererScopeLock TickScopeLock(&TickLock);
5413 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5414 Вызывает IngestDiscoveryResults()
5418 Если (!WaitBatchDirectories.IsSet())
5420   Вызывает WaitBatchDirectories.Emplace()
5423 Перебор — for (UE::AssetDataGather::Private::FPathExistence& PathExistence : QueryPaths)
5425   Объявляет — using namespace UE::AssetDataGather::Private;
5426   Объявляет — FString WaitDir = PathExistence.GetLocalAbsPath();
5427   Объявляет — const bool bIsDirectory = PathExistence.GetType() == UE::AssetDataGather::Private::FPathExistence::Directory;
5428   Если (!bIsDirectory)
5430     Объявляет — FStringView DirectoryPath = FPathViews::GetPath(WaitDir);
5431     Вызывает WaitDir.LeftInline(DirectoryPath.Len())
5434   Объявляет — FWaitBatchDirectory* WaitBatchDirectory = WaitBatchDirectories->Find(WaitDir);
5435   Если (WaitBatchDirectory)
5438     Записывает в WaitBatchDirectory->bIsRecursive значение bIsDirectory
5440   Иначе
5442     Вызывает WaitBatchDirectories->Add(FWaitBatchDirectory(MoveTemp(WaitDir), bIsDirectory /*bIsRecursive*/))
5449 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetDataGatherer::Tick)
5450 Цикл — for (;;)
5452   Вызывает InnerTickLoop(true /* bInSynchronousTick */, true /* bContributeToCacheSave */, -1. /* EndTimeSeconds */)
5453   Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5454   Если (!WaitBatchDirectories.IsSet())
5456     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1174638"></a>

## FAssetDataGatherer::WaitForIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5461 · function

```
void FAssetDataGatherer::WaitForIdle(float TimeoutSeconds)
```

AST · строки 5461–5507

```
5464 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5465 Если (bIsIdle)
5467   Завершает вызов без значения
5470 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAssetDataGatherer::WaitForIdle")
5471 Вызывает LLM_SCOPE(ELLMTag::AssetRegistry)
5473 Объявляет — double EndTimeSeconds = -1.;
5474 Если (TimeoutSeconds >= 0.0f)
5476   Записывает в EndTimeSeconds значение FPlatformTime::Seconds() + TimeoutSeconds
5478 Если (Discovery->IsSynchronous())
5480   Вызывает Discovery->WaitForIdle(EndTimeSeconds)
5481   Если (EndTimeSeconds > 0. && FPlatformTime::Seconds() > EndTimeSeconds)
5483     Завершает вызов без значения
5487 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
5490 Объявляет — FScopedGatheringPause ScopedPause(*this);
5492 Цикл — for (;;)
5494   Вызывает InnerTickLoop(true /* bInSynchronousTick */, IsSynchronous() /* bContributeToCacheSave */, EndTimeSeconds)
5495   Если (EndTimeSeconds > 0 && FPlatformTime::Seconds() > EndTimeSeconds)
5497     Выходит из ближайшего цикла или switch — break;
5499   Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5500   Если (bIsIdle)
5504     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1174639"></a>

## FAssetDataGatherer::IsComplete

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5509 · function

```
bool FAssetDataGatherer::IsComplete() const
```

AST · строки 5509–5513

```
5511 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5512 Возвращает bIsComplete
```

<a id="sym-1174640"></a>

## FAssetDataGatherer::HasSerializedDiscoveryCache

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5515 · function

```
bool FAssetDataGatherer::HasSerializedDiscoveryCache() const
```

AST · строки 5515–5520

```
5517 Объявляет — using namespace UE::AssetDataGather::Private;
5518 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5519 Возвращает bDiscoveryIsComplete && Discovery->IsCacheWriteEnabled()
```

<a id="sym-1174641"></a>

## FAssetDataGatherer::SetInitialPluginsLoaded

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5522 · function

```
void FAssetDataGatherer::SetInitialPluginsLoaded()
```

AST · строки 5522–5526

```
5524 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5525 Вызывает SetIsIdle(false)
```

<a id="sym-1174642"></a>

## FAssetDataGatherer::IsGatheringDependencies

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5528 · function

```
bool FAssetDataGatherer::IsGatheringDependencies() const
```

AST · строки 5528–5531

```
5530 Возвращает bGatherDependsData
```

<a id="sym-1174643"></a>

## FAssetDataGatherer::IsCacheReadEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5533 · function

```
bool FAssetDataGatherer::IsCacheReadEnabled() const
```

AST · строки 5533–5536

```
5535 Возвращает bCacheReadEnabled
```

<a id="sym-1174644"></a>

## FAssetDataGatherer::IsCacheWriteEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5538 · function

```
bool FAssetDataGatherer::IsCacheWriteEnabled() const
```

AST · строки 5538–5541

```
5540 Возвращает bCacheWriteEnabled
```

<a id="sym-1174645"></a>

## FAssetDataGatherer::ConsumeCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5543 · function

```
void FAssetDataGatherer::ConsumeCacheFiles(TArray<UE::AssetDataGather::Private::FCachePayload> Payloads)
```

AST · строки 5543–5574

```
5545 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TickLock)
5546 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
5548 Объявляет — int32 Count = 0;
5549 Перебор — for (UE::AssetDataGather::Private::FCachePayload& Payload : Payloads)
5551   Обновляет Count операцией += с Payload.NumAssets
5554 Если (Count == 0)
5556   Завершает вызов без значения
5559 Вызывает DiskCachedAssetDataMap.Reserve(DiskCachedAssetDataMap.Num() + Count)
5560 Перебор — for (UE::AssetDataGather::Private::FCachePayload& Payload : Payloads)
5562   Цикл — for (int32 AssetIndex = 0; AssetIndex < Payload.NumAssets; ++AssetIndex)
5564     Вызывает DiskCachedAssetDataMap.Add(*(Payload.PackageNames.Get() + AssetIndex), (Payload.AssetDatas.Get() + AssetIndex))
5567   Вызывает DiskCachedAssetBlocks.Emplace(Payload.NumAssets, Payload.AssetDatas.Release())
5568   Вызывает Payload.Reset()
5571 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5572 Вызывает DependencyResults.Reserve(DiskCachedAssetDataMap.Num())
5573 Вызывает AssetResults.Reserve(DiskCachedAssetDataMap.Num())
```

<a id="sym-1174646"></a>

## FAssetDataGatherer::IsCacheSaveReady

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5576 · function

```
bool FAssetDataGatherer::IsCacheSaveReady() const
```

AST · строки 5576–5593

```
5578 Объявляет — using namespace UE::AssetDataGather::Private;
5580 Объявляет — double SaveAsyncCacheStartTime = 0.0;
5581 Если (bIsSavingAsyncCache || !IsCacheSaveRequested(&SaveAsyncCacheStartTime))
5583   Возвращает false
5586 Если (!IsStopped.load(std::memory_order_relaxed) && (FPlatformTime::Seconds() - SaveAsyncCacheStartTime) < FGatherSettings::MinSecondsToElapseBeforeCacheWrite)
5590   Возвращает false
5592 Возвращает true
```

<a id="sym-1174647"></a>

## FAssetDataGatherer::TryReserveSaveCache

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5595 · function

```
void FAssetDataGatherer::TryReserveSaveCache(bool & bOutShouldSave,TArray<TPair<FName,FDiskCachedAssetData * >> & AssetsToSave)
```

AST · строки 5595–5617

```
5597 Записывает в bOutShouldSave значение false
5598 Если (!IsCacheSaveReady())
5600   Завершает вызов без значения
5602 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TickLock)
5603 Объявляет — int32 LocalNumUncachedAssetFiles;
5605 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
5606 Записывает в bOutShouldSave значение bCacheWriteEnabled
5607 Записывает в LocalNumUncachedAssetFiles значение NumUncachedAssetFiles
5609 Если (bOutShouldSave)
5611   Вызывает GetCacheAssetsToSave(AssetsToSave)
5612   Записывает в bIsSavingAsyncCache значение true
5613   Записывает в LastCacheSaveNumUncachedAssetFiles значение LocalNumUncachedAssetFiles
5616 Вызывает ClearRequestAsyncCacheSave()
```

<a id="sym-1174648"></a>

## FAssetDataGatherer::GetCacheAssetsToSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5619 · function

```
void FAssetDataGatherer::GetCacheAssetsToSave(TArray<TPair<FName,FDiskCachedAssetData * >> & OutAssetsToSave)
```

AST · строки 5619–5645

```
5621 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TickLock)
5623 Вызывает OutAssetsToSave.Reset()
5624 Вызывает OutAssetsToSave.Reserve(FMath::Max(NewCachedAssetDataMap.Num(), DiskCachedAssetDataMap.Num()))
5625 Перебор — for (const TPair<FName, FDiskCachedAssetData*>& Pair : NewCachedAssetDataMap)
5627   Вызывает OutAssetsToSave.Add(Pair)
5630 Перебор — for (const TPair<FName, FDiskCachedAssetData*>& Pair : DiskCachedAssetDataMap)
5632   Объявляет — using namespace UE::AssetDataGather::Private;
5633   Если (NewCachedAssetDataMap.Contains(Pair.Key))
5635     Переходит к следующей итерации — continue;
5637   Объявляет — FTimespan Age = GatherStartTime - Pair.Value->LastGatheredTime;
5640   Если (!bFinishedInitialDiscovery || Age < FGatherSettings::CachePruneAge)
5642     Вызывает OutAssetsToSave.Add(Pair)
```

<a id="sym-1174649"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5647 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,SaveCacheFile,NoSync)
```

Границы Ctags · строки 5647–5705

```
5654 Если (CacheFilename.IsEmpty())
5656   Возвращает 0
5658 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(TickLock)
5659 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
5660 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
5661   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, SaveCacheFile, CpuChannel) << SaveCacheFile.Path(*CacheFilename) << SaveCacheFile.Count(AssetsToSave.Num())
5667 Объявляет — FString CacheFilenameStr(CacheFilename);
5668 Объявляет — FString TempFilename = CacheFilenameStr + TEXT(".tmp");
5669 Объявляет — TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileWriter(*TempFilename, 0));
5670 Если (FileAr)
5673   Объявляет — UE::THashingArchiveProxy<FBlake3> FileArHash(*FileAr);
5675   Объявляет — using namespace UE::AssetDataGather::Private;
5676   Объявляет — uint64 CurrentVersion = FGatherSettings::CurrentVersion;
5677   Операция — FileArHash << CurrentVersion
5679   Ветка препроцессора — #if ALLOW_NAME_BATCH_SAVING
5683     Объявляет — FAssetRegistryWriter Ar(FAssetRegistryWriterOptions(), FileArHash);
5684     Вызывает UE::AssetDataGather::Private::SerializeCacheSave(Ar, AssetsToSave)
5686     Ветка препроцессора — #else
5687       Операция — static_assert(false, "Cannot save asset registry cache in this configuration");
5690   Объявляет — FBlake3Hash Hash = FileArHash.GetHash();
5691   Вызывает FileAr->Serialize(&Hash, sizeof(Hash))
5694   Объявляет — int64 CacheSize = FileAr->TotalSize();
5696   Вызывает FileAr.Reset()
5697   Вызывает IFileManager::Get().Move(*CacheFilenameStr, *TempFilename)
5698   Возвращает CacheSize
5700 Иначе
5702   Вызывает UE_LOGF(LogAssetRegistry, Error, "Failed to open file for write %ls", *TempFilename)
5703   Возвращает 0
```

<a id="sym-1174650"></a>

## UE::AssetDataGather::Private::SerializeCacheSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5710 · function

```
void UE::AssetDataGather::Private::SerializeCacheSave(FAssetRegistryWriter & Ar,const TArray<TPair<FName,FDiskCachedAssetData * >> & AssetsToSave)
```

AST · строки 5710–5730

```
5712 Ветка препроцессора — #if ALLOW_NAME_BATCH_SAVING
5713   Объявляет — double SerializeStartTime = FPlatformTime::Seconds();
5716   Объявляет — int32 LocalNumAssets = AssetsToSave.Num();
5717   Операция — Ar << LocalNumAssets
5719   Перебор — for (const TPair<FName, FDiskCachedAssetData*>& Pair : AssetsToSave)
5721     Объявляет — FName AssetName = Pair.Key;
5722     Операция — Ar << AssetName
5724     Объявляет — FDiskCachedAssetData* CachedData = Pair.Value;
5725     Вызывает CachedData->SerializeForCache(Ar)
5728   Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Asset data gatherer serialized in %0.6f seconds", FPlatformTime::Seconds() - SerializeStartTime)
```

<a id="sym-1174651"></a>

## UE::AssetDataGather::Private::SerializeCacheLoad

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5732 · function

```
FCachePayload UE::AssetDataGather::Private::SerializeCacheLoad(FAssetRegistryReader & Ar)
```

AST с фрагментами · строки 5732–5787

```
5734 Объявляет — double SerializeStartTime = FPlatformTime::Seconds();
5735 Операция — ON_SCOPE_EXIT { UE_LOGF(LogAssetRegistry, Verbose, "Asset data gatherer serialized in %0.6f seconds", FPlatformTime::Seconds() - SerializeStartTime); }
5741 Объявляет — int32 LocalNumAssets = 0;
5742 Операция — Ar << LocalNumAssets
5744 Объявляет — const int32 MinAssetEntrySize = sizeof(int32);
5745 Объявляет — const int64 MaxPossibleNumAssets = (Ar.TotalSize() - Ar.Tell()) / MinAssetEntrySize;
5746 Если (Ar.IsError() || LocalNumAssets < 0 || MaxPossibleNumAssets < LocalNumAssets)
5748   Вызывает Ar.SetError()
5749   Возвращает FCachePayload()
5752 Если (LocalNumAssets == 0)
5754   Объявляет — FCachePayload Payload = FCachePayload();
5755   Записывает в Payload.bSucceeded значение true
5756   Возвращает Payload
5759 Объявляет — FSoftObjectPathSerializationScope SerializationScope(NAME_None, NAME_None, ESoftObjectPathCollectType::NonPackage, ESoftObjectPathSerializeType::AlwaysSerialize);
5762 Объявляет — TUniquePtr<FName[]> PackageNameBlock(new FName[LocalNumAssets]);
5763 Объявляет — TUniquePtr<FDiskCachedAssetData[]> AssetDataBlock(new FDiskCachedAssetData[LocalNumAssets]);
5764 Цикл — for (int32 AssetIndex = 0; AssetIndex < LocalNumAssets; ++AssetIndex)
5768   Операция — Ar << *(PackageNameBlock.Get() + AssetIndex)
5769   Вызывает (AssetDataBlock.Get() + AssetIndex)->SerializeForCache(Ar)
5770   Если (Ar.IsError())
5773     Выходит из ближайшего цикла или switch — break;
5777 Если (Ar.IsError())
5779   Возвращает FCachePayload()
5781 Объявляет — FCachePayload Result;
5782 Записывает в Result.PackageNames значение MoveTemp(PackageNameBlock)
5783 Записывает в Result.AssetDatas значение MoveTemp(AssetDataBlock)
5784 Записывает в Result.NumAssets значение LocalNumAssets
5785 Записывает в Result.bSucceeded значение true
5786 Возвращает Result
```

<a id="sym-1174652"></a>

## UE::AssetDataGather::Private::LoadCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5789 · function

```
TArray<FCachePayload> UE::AssetDataGather::Private::LoadCacheFiles(TConstArrayView<FString> InCacheFilenames,bool bCacheWriteEnabled)
```

AST с фрагментами · строки 5789–6008

```
5791 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadCacheFiles)
5792 Объявляет — TArray<FCachePayload> Results;
5793 Если (UNLIKELY(InCacheFilenames.IsEmpty()))
5795   Возвращает MoveTemp(Results)
5797 Вызывает Results.AddDefaulted(InCacheFilenames.Num())
5801 Объявляет — static bool bNoAssetRegistryMemoryMapping = FParse::Param(FCommandLine::Get(), TEXT("NoAssetRegistryMemoryMapping"));
5802 Если (bNoAssetRegistryMemoryMapping)
5804   Записывает в UE::AssetDataGather::Private::bMemoryMappedCacheFiles значение false
5807 Вызывает UE_LOGF(LogAssetRegistry, Display, "LoadCacheFiles: loading %d cache files, memory-mapping=%ls", InCacheFilenames.Num(), UE::AssetDataGather::Private::bMemoryMappedCacheFiles ? TEXT("enabled") : TEXT("disabled"))
5811 Объявляет — auto DoLoad = [](FArchive& FilemappedReader, TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> BackingFile, FAssetRegistryVersion::Type VersionToRead = FAssetRegistryVersion::LatestVersion) { // We are already using AsyncTasks for our own ParallelFor, passing non-zero NumAsyncWorkers into // FAssetRegistryReader will cause our current task to block waiting for another task to run // the name batch loading. That can cause a deadlock due to running out of task threads // if we don't have a large number of threads, so disable the parallelism. constexpr int32 NumAsyncWorkers = 0; // The discovery cache always includes editor-only data. FAssetRegistryHeader Header; Header.Version = VersionToRead; Header.bFilterEditorOnlyData = false; FAssetRegistryReader RegistryReader(FilemappedReader, UE::AssetDataGather::Private::bMemoryMappedCacheFiles ? BackingFile : nullptr, FixedTagPrivate::FWeakStorePtr(), NumAsyncWorkers, Header); return RegistryReader.IsError() ? FCachePayload() : SerializeCacheLoad(RegistryReader); };
5830 Объявляет — auto VerifyIntegrity = [](FArchive* Ar) { // same size as in FMD5Hash::HashFileFromArchive constexpr int32 kLocalScratchSize = 64 * 1024; TArray<uint8> LocalScratch; LocalScratch.SetNumUninitialized(kLocalScratchSize); // we're going to hash all the file except the last N bytes which hold the hash we need to compare constexpr int32 kHashSize = sizeof(FBlake3Hash); const int64 SizeToHash = Ar->TotalSize() - kHashSize; if (SizeToHash > 0) { int64 Position = 0; FBlake3Hash ComputedHash = [&]() { THashingArchiveProxy<FBlake3> HashingAr(*Ar); // Read in BufferSize chunks while (Position < SizeToHash) { const auto ReadNum = FMath::Min(SizeToHash - Position, (int64)LocalScratch.Num()); HashingAr.Serialize(LocalScratch.GetData(), ReadNum); Position += ReadNum; }; return HashingAr.GetHash(); }(); int64 HashToRead = Ar->TotalSize() - Position; if (HashToRead == sizeof(ComputedHash)) { FBlake3Hash ReadHash; Ar->Serialize(&ReadHash, sizeof(ReadHash)); Ar->Seek(0); // return to the beginning so if verification succeeds, we can proceed to read the file as usual return (ReadHash == ComputedHash); } } return false; };
5872 Если (FPlatformProperties::SupportsMemoryMappedFiles())
5874   Объявляет — const int32 NumTasks = InCacheFilenames.Num();
5875   Объявляет — const int32 MaxNumThreads = FGatherSettings::GARGatherCacheParallelism;
5876   Объявляет — const int32 MinBatchSize = FMath::DivideAndRoundUp(NumTasks, MaxNumThreads);
5878   Вызывает ParallelFor(TEXT("AssetDataGatherer::LoadCacheFiles"), NumTasks, MinBatchSize, [&DoLoad, &InCacheFilenames, &Results, &VerifyIntegrity](int32 Index) { const FString& CacheFilename = InCacheFilenames[Index]; FCachePayload Payload; bool bVerifiedOk = false; // First, verify the file and refuse to read if hashes do not agree // We do it before memory mapping the file to avoid bringing into the process memory areas of the file // that we do not expect to touch, and would have to explicitly evict later. TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*CacheFilename)); if (Ar) { bVerifiedOk = VerifyIntegrity(Ar.Get()); } // now read the file if it is valid if (bVerifiedOk) { TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> File = MakeShared<UE::AssetRegistry::FMemoryMappedFile>(*CacheFilename); // we already know (from the verification) that Ar is non-empty uint64 Version; *Ar << Version; if (Version == FGatherSettings::CurrentVersion) { Payload = DoLoad(*Ar, File); UE_CLOGF(Payload.bSucceeded, LogAssetRegistry, Display, "Asset registry cache read as %.1f MiB from %ls (memory-mapped=%ls)", static_cast<float>(Ar->TotalSize()) / 1024.f / 1024.f, *CacheFilename, UE::AssetDataGather::Private::bMemoryMappedCacheFiles ? TEXT("yes") : TEXT("no")); UE_CLOGF(!Payload.bSucceeded, LogAssetRegistry, Warning, "There was an error loading the asset registry cache from %ls.", *CacheFilename); } else { // We do not support backwards compatibility after FAssetRegistryVersion::MemoryMappedTagDataStore UE_LOGF(LogAssetRegistry, Display, "Asset registry older version (%" UINT64_FMT ") cache is too old to read; discarding %ls and regathering its data.", Version, *CacheFilename); } } else // check if it was a past version { Ar.Reset(); TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> File = MakeShared<UE::AssetRegistry::FMemoryMappedFile>(*CacheFilename); if (File) { AssetRegistryBackwardCompat::FMemoryViewReader FileReader(File->GetWholeFileView()); TOptional<uint64> VersionOpt = FileReader.TryLoad<uint64>(); // all later versions should have a valid integrity hash, so if we're here with a later version archive, it is genuinely corrupted and this is not a compat issue.
					if (VersionOpt.IsSet() && static_cast<FAssetRegistryVersion::Type>(VersionOpt.GetValue()) < FAssetRegistryVersion::MemoryMappedTagDataStore)
					{
						FAssetRegistryVersion::Type Version = static_cast<FAssetRegistryVersion::Type>(VersionOpt.GetValue());
						// For a cooked editor, we don't support any older caches #if UE_EDITOR && !UE_IS_COOKED_EDITOR // For uncooked editor, we only support backwards compatibility for a single version if (Version >= FAssetRegistryVersion::ManageDependenciesCookRule) { AssetRegistryBackwardCompat::FChecksumViewReader ChecksummingReader(MoveTemp(FileReader), *CacheFilename); Payload = DoLoad(ChecksummingReader, nullptr, Version); // cannot pass the mmaped file, as we cannot map the data in old format UE_CLOGF(Payload.bSucceeded, LogAssetRegistry, Display, "Asset registry older version (%d) cache read as %.1f MiB from %ls (memory-mapped=no, old format).", Version, static_cast<float>(FileReader.GetTotalSize()) / 1024.f / 1024.f, *CacheFilename); UE_CLOGF(!Payload.bSucceeded, LogAssetRegistry, Warning, "There was an error loading the asset registry cache in old format (version %d) from %ls.", Version, *CacheFilename); } else #endif // UE_EDITOR && !UE_IS_COOKED_EDITOR { UE_LOGF(LogAssetRegistry, Display, "Asset registry older version (%d) cache is too old to read; discarding %ls and regathering its data.", Version, *CacheFilename); } } else { UE_LOGF(LogAssetRegistry, Warning, "Corrupted AssetRegistry cache file %ls", *CacheFilename ); } } } Results[Index] = MoveTemp(Payload); }, EParallelForFlags::BackgroundPriority)
5972 Иначе
5974   Вызывает ParallelFor(InCacheFilenames.Num(), [&DoLoad, &InCacheFilenames, &Results, &VerifyIntegrity](int32 Index) { const FString& CacheFilename = InCacheFilenames[Index]; FCachePayload Payload; TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileReader(*CacheFilename, FILEREAD_Silent)); // old archive versions (predating the hash) may fail verification, but this path only supports current version anyway if (FileAr && !FileAr->IsError() && FileAr->TotalSize() > sizeof(uint64) && VerifyIntegrity(FileAr.Get())) { uint64 Version = 0; *FileAr << Version; if (Version == FGatherSettings::CurrentVersion) { Payload = DoLoad(*FileAr, nullptr); UE_CLOGF(Payload.bSucceeded, LogAssetRegistry, Display, "Asset registry cache read as %.1f MiB from %ls (memory-mapped=no, platform unsupported)", static_cast<float>(FileAr->TotalSize()) / 1024.f / 1024.f, *CacheFilename); UE_CLOGF(!Payload.bSucceeded, LogAssetRegistry, Warning, "There was an error loading the asset registry cache from %ls.", *CacheFilename); } else { UE_LOGF(LogAssetRegistry, Display, "Asset registry older version (%" UINT64_FMT ") cache is too old to read; discarding %ls and regathering its data.", Version, *CacheFilename); } } Results[Index] = MoveTemp(Payload); }, EParallelForFlags::BackgroundPriority)
6007 Возвращает MoveTemp(Results)
```

<a id="sym-1174653"></a>

## UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672002

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5812 · function

```
UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672002(FArchive& FilemappedReader, TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> BackingFile, FAssetRegistryVersion::Type VersionToRead = FAssetRegistryVersion::LatestVersion)
```

Лямбда AST · строки 5812–5828

```
5811 Захват лямбды — []
5817 Объявляет — constexpr int32 NumAsyncWorkers = 0;
5820 Объявляет — FAssetRegistryHeader Header;
5821 Записывает в Header.Version значение VersionToRead
5822 Записывает в Header.bFilterEditorOnlyData значение false
5824 Объявляет — FAssetRegistryReader RegistryReader(FilemappedReader, UE::AssetDataGather::Private::bMemoryMappedCacheFiles ? BackingFile : nullptr, FixedTagPrivate::FWeakStorePtr(), NumAsyncWorkers, Header);
5827 Возвращает RegistryReader.IsError() ? FCachePayload() : SerializeCacheLoad(RegistryReader)
```

<a id="sym-1174654"></a>

## UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672102

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5831 · function

```
UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672102(FArchive* Ar)
```

Лямбда AST · строки 5831–5870

```
5830 Захват лямбды — []
5833 Объявляет — constexpr int32 kLocalScratchSize = 64 * 1024;
5834 Объявляет — TArray<uint8> LocalScratch;
5835 Вызывает LocalScratch.SetNumUninitialized(kLocalScratchSize)
5838 Объявляет — constexpr int32 kHashSize = sizeof(FBlake3Hash);
5839 Объявляет — const int64 SizeToHash = Ar->TotalSize() - kHashSize;
5841 Если (SizeToHash > 0)
5843   Объявляет — int64 Position = 0;
5844   Объявляет — FBlake3Hash ComputedHash = [&]() { THashingArchiveProxy<FBlake3> HashingAr(*Ar); // Read in BufferSize chunks while (Position < SizeToHash) { const auto ReadNum = FMath::Min(SizeToHash - Position, (int64)LocalScratch.Num()); HashingAr.Serialize(LocalScratch.GetData(), ReadNum); Position += ReadNum; }; return HashingAr.GetHash(); }();
5859   Объявляет — int64 HashToRead = Ar->TotalSize() - Position;
5860   Если (HashToRead == sizeof(ComputedHash))
5862     Объявляет — FBlake3Hash ReadHash;
5863     Вызывает Ar->Serialize(&ReadHash, sizeof(ReadHash))
5864     Вызывает Ar->Seek(0)
5865     Возвращает (ReadHash == ComputedHash)
5869 Возвращает false
```

<a id="sym-1174655"></a>

## UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672102::__anone94915672202

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5845 · function

```
UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672102::__anone94915672202()
```

Лямбда AST · строки 5845–5857

```
5844 Захват лямбды — [&]
5846 Объявляет — THashingArchiveProxy<FBlake3> HashingAr(*Ar);
5848 Цикл с условием — while (Position < SizeToHash)
5850   Объявляет — const auto ReadNum = FMath::Min(SizeToHash - Position, (int64)LocalScratch.Num());
5851   Вызывает HashingAr.Serialize(LocalScratch.GetData(), ReadNum)
5853   Обновляет Position операцией += с ReadNum
5854 Операция — ;
5856 Возвращает HashingAr.GetHash()
```

<a id="sym-1174656"></a>

## UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672302

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5880 · function

```
UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672302(int32 Index)
```

Лямбда AST с фрагментами · строки 5880–5970

```
5879 Захват лямбды — [&DoLoad, &InCacheFilenames, &Results, &VerifyIntegrity]
5881 Объявляет — const FString& CacheFilename = InCacheFilenames[Index];
5883 Объявляет — FCachePayload Payload;
5884 Объявляет — bool bVerifiedOk = false;
5889 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*CacheFilename));
5890 Если (Ar)
5892   Записывает в bVerifiedOk значение VerifyIntegrity(Ar.Get())
5896 Если (bVerifiedOk)
5898   Объявляет — TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> File = MakeShared<UE::AssetRegistry::FMemoryMappedFile>(*CacheFilename);
5901   Объявляет — uint64 Version;
5902   Операция — *Ar << Version
5904   Если (Version == FGatherSettings::CurrentVersion)
5906     Записывает в Payload значение DoLoad(*Ar, File)
5907     Вызывает UE_CLOGF(Payload.bSucceeded, LogAssetRegistry, Display, "Asset registry cache read as %.1f MiB from %ls (memory-mapped=%ls)", static_cast<float>(Ar->TotalSize()) / 1024.f / 1024.f, *CacheFilename, UE::AssetDataGather::Private::bMemoryMappedCacheFiles ? TEXT("yes") : TEXT("no"))
5911     Вызывает UE_CLOGF(!Payload.bSucceeded, LogAssetRegistry, Warning, "There was an error loading the asset registry cache from %ls.", *CacheFilename)
5915   Иначе
5918     Вызывает UE_LOGF(LogAssetRegistry, Display, "Asset registry older version (%" UINT64_FMT ") cache is too old to read; discarding %ls and regathering its data.", Version, *CacheFilename)
5923 Иначе
5925   Вызывает Ar.Reset()
5927   Объявляет — TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> File = MakeShared<UE::AssetRegistry::FMemoryMappedFile>(*CacheFilename);
5928   Если (File)
5930     Объявляет — AssetRegistryBackwardCompat::FMemoryViewReader FileReader(File->GetWholeFileView());
5931     Объявляет — TOptional<uint64> VersionOpt = FileReader.TryLoad<uint64>();
5933     Если (VersionOpt.IsSet() && static_cast<FAssetRegistryVersion::Type>(VersionOpt.GetValue()) < FAssetRegistryVersion::MemoryMappedTagDataStore)
5935       Объявляет — FAssetRegistryVersion::Type Version = static_cast<FAssetRegistryVersion::Type>(VersionOpt.GetValue());
5937       Ветка препроцессора — #if UE_EDITOR && !UE_IS_COOKED_EDITOR
5939         Если (Version >= FAssetRegistryVersion::ManageDependenciesCookRule)
5941           Объявляет — AssetRegistryBackwardCompat::FChecksumViewReader ChecksummingReader(MoveTemp(FileReader), *CacheFilename);
5942           Записывает в Payload значение DoLoad(ChecksummingReader, nullptr, Version)
5943           Вызывает UE_CLOGF(Payload.bSucceeded, LogAssetRegistry, Display, "Asset registry older version (%d) cache read as %.1f MiB from %ls (memory-mapped=no, old format).", Version, static_cast<float>(FileReader.GetTotalSize()) / 1024.f / 1024.f, *CacheFilename)
5947           Вызывает UE_CLOGF(!Payload.bSucceeded, LogAssetRegistry, Warning, "There was an error loading the asset registry cache in old format (version %d) from %ls.", Version, *CacheFilename)
5952         Фрагмент с неоднозначным синтаксисом — else
5955       Вызывает UE_LOGF(LogAssetRegistry, Display, "Asset registry older version (%d) cache is too old to read; discarding %ls and regathering its data.", Version, *CacheFilename)
5960     Иначе
5962       Вызывает UE_LOGF(LogAssetRegistry, Warning, "Corrupted AssetRegistry cache file %ls", *CacheFilename )
5968 Записывает в Results[Index] значение MoveTemp(Payload)
```

<a id="sym-1174657"></a>

## UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672402

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 5975 · function

```
UE::AssetDataGather::Private::LoadCacheFiles::__anone94915672402(int32 Index)
```

Лямбда AST с фрагментами · строки 5975–6004

```
5974 Захват лямбды — [&DoLoad, &InCacheFilenames, &Results, &VerifyIntegrity]
5976 Объявляет — const FString& CacheFilename = InCacheFilenames[Index];
5978 Объявляет — FCachePayload Payload;
5979 Объявляет — TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileReader(*CacheFilename, FILEREAD_Silent));
5981 Если (FileAr && !FileAr->IsError() && FileAr->TotalSize() > sizeof(uint64) && VerifyIntegrity(FileAr.Get()))
5983   Объявляет — uint64 Version = 0;
5984   Операция — *FileAr << Version
5985   Если (Version == FGatherSettings::CurrentVersion)
5987     Записывает в Payload значение DoLoad(*FileAr, nullptr)
5988     Вызывает UE_CLOGF(Payload.bSucceeded, LogAssetRegistry, Display, "Asset registry cache read as %.1f MiB from %ls (memory-mapped=no, platform unsupported)", static_cast<float>(FileAr->TotalSize()) / 1024.f / 1024.f, *CacheFilename)
5991     Вызывает UE_CLOGF(!Payload.bSucceeded, LogAssetRegistry, Warning, "There was an error loading the asset registry cache from %ls.", *CacheFilename)
5995   Иначе
5997     Вызывает UE_LOGF(LogAssetRegistry, Display, "Asset registry older version (%" UINT64_FMT ") cache is too old to read; discarding %ls and regathering its data.", Version, *CacheFilename)
6003 Записывает в Results[Index] значение MoveTemp(Payload)
```

<a id="sym-1174658"></a>

## UE::AssetDataGather::Private::DeleteCacheFilesWithinLock

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6010 · function

```
void UE::AssetDataGather::Private::DeleteCacheFilesWithinLock()
```

AST · строки 6010–6043

```
6013 Объявляет — TArray<FString> CacheFiles = GGatherSettings.FindShardedCacheFiles();
6014 Перебор — for (const FString& CacheFile : CacheFiles)
6016   Вызывает IFileManager::Get().Delete(*CacheFile)
6020 Объявляет — const FString CacheBase = GGatherSettings.GetCacheBaseFilename();
6021 Объявляет — const FString Directory = FPaths::GetPath(CacheBase);
6023 Объявляет — TArray<FString> RefFiles;
6024 Вызывает IFileManager::Get().FindFiles(RefFiles, *(CacheBase + TEXT("_*.ref")), true, false)
6025 Перебор — for (const FString& RefFile : RefFiles)
6027   Вызывает IFileManager::Get().Delete(*(Directory / RefFile))
6030 Объявляет — TArray<FString> AllBinaries;
6031 Вызывает IFileManager::Get().FindFiles(AllBinaries, *(CacheBase + TEXT("_*.bin")), true, false)
6032 Перебор — for (const FString& BinaryFile : AllBinaries)
6034   Вызывает IFileManager::Get().Delete(*(Directory / BinaryFile))
6038 Объявляет — TArray<FString> LegacyCacheFiles = GGatherSettings.FindLegacyShardedCacheFiles();
6039 Перебор — for (const FString& LegacyCacheFile : LegacyCacheFiles)
6041   Вызывает IFileManager::Get().Delete(*LegacyCacheFile)
```

<a id="sym-1174659"></a>

## FAssetDataGatherer::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6047 · function

```
SIZE_T FAssetDataGatherer::GetAllocatedSize() const
```

AST · строки 6047–6109

```
6049 Объявляет — using namespace UE::AssetDataGather::Private;
6050 Объявляет — auto GetArrayRecursiveAllocatedSize = [](auto Container) { SIZE_T Result = Container.GetAllocatedSize(); for (const auto& Value : Container) { Result += Value.GetAllocatedSize(); } return Result; };
6060 Объявляет — SIZE_T Result = 0;
6061 Если (Thread)
6064   Обновляет Result операцией += с sizeof(*Thread)
6067 Обновляет Result операцией += с sizeof(*Discovery) + Discovery->GetAllocatedSize()
6069 Объявляет — FScopedGatheringPause ScopedPause(*this);
6070 Вызывает CHECK_IS_NOT_LOCKED_CURRENT_THREAD(ResultsLock)
6071 Объявляет — FGathererScopeLock TickScopeLock(&TickLock);
6072 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
6074 Обновляет Result операцией += с sizeof(*FilesToSearch) + FilesToSearch->GetAllocatedSize()
6076 Обновляет Result операцией += с AssetResults.GetAllocatedSize()
6077 Объявляет — FAssetDataTagMapSharedView::FMemoryCounter TagMemoryUsage;
6078 Перебор — for (const TUniquePtr<FAssetData>& Value : AssetResults)
6080   Обновляет Result операцией += с sizeof(*Value)
6081   Вызывает TagMemoryUsage.Include(Value->TagsAndValues)
6083 Обновляет Result операцией += с FAssetData::GetChunkArrayRegistryAllocatedSize()
6084 Обновляет Result операцией += с TagMemoryUsage.GetFixedSize() + TagMemoryUsage.GetLooseSize()
6086 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(DependencyResults)
6087 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(CookedPackageNamesWithoutAssetDataResults)
6088 Обновляет Result операцией += с VerseResults.GetAllocatedSize()
6089 Обновляет Result операцией += с BlockedResults.GetAllocatedSize()
6090 Обновляет Result операцией += с SearchTimes.GetAllocatedSize()
6091 Обновляет Result операцией += с GetArrayRecursiveAllocatedSize(DiscoveredPaths)
6092 Обновляет Result операцией += с GGatherSettings.GetCacheBaseFilename().GetAllocatedSize()
6094 Обновляет Result операцией += с NewCachedAssetData.GetAllocatedSize()
6095 Перебор — for (const FDiskCachedAssetData* Value : NewCachedAssetData)
6097   Обновляет Result операцией += с sizeof(*Value)
6098   Обновляет Result операцией += с Value->GetAllocatedSize()
6100 Обновляет Result операцией += с DiskCachedAssetBlocks.GetAllocatedSize()
6101 Перебор — for (const TPair<int32, FDiskCachedAssetData*>& ArrayData : DiskCachedAssetBlocks)
6103   Обновляет Result операцией += с ArrayData.Get<0>() * sizeof(FDiskCachedAssetData)
6105 Обновляет Result операцией += с DiskCachedAssetDataMap.GetAllocatedSize()
6106 Обновляет Result операцией += с NewCachedAssetDataMap.GetAllocatedSize()
6108 Возвращает Result
```

<a id="sym-1174660"></a>

## FAssetDataGatherer::GetAllocatedSize::__anone94915672502

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6051 · function

```
FAssetDataGatherer::GetAllocatedSize::__anone94915672502(auto Container)
```

Лямбда AST · строки 6051–6058

```
6050 Захват лямбды — []
6052 Объявляет — SIZE_T Result = Container.GetAllocatedSize();
6053 Перебор — for (const auto& Value : Container)
6055   Обновляет Result операцией += с Value.GetAllocatedSize()
6057 Возвращает Result
```

<a id="sym-1174661"></a>

## FAssetDataGatherer::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6111 · function

```
void FAssetDataGatherer::Shrink()
```

AST · строки 6111–6124

```
6113 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(TickLock)
6114 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(ResultsLock)
6115 Вызывает FilesToSearch->Shrink()
6116 Вызывает AssetResults.Shrink()
6117 Вызывает DependencyResults.Shrink()
6118 Вызывает CookedPackageNamesWithoutAssetDataResults.Shrink()
6119 Вызывает VerseResults.Shrink()
6120 Вызывает BlockedResults.Shrink()
6121 Вызывает SearchTimes.Shrink()
6122 Вызывает DiscoveredPaths.Shrink()
6123 Вызывает FileReadScheduler->Shrink()
```

<a id="sym-1174662"></a>

## FAssetDataGatherer::AddMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6126 · function

```
void FAssetDataGatherer::AddMountPoint(FStringView LocalPath,FStringView LongPackageName)
```

AST · строки 6126–6136

```
6128 Объявляет — bool bAlreadyExisted = false;
6129 Вызывает Discovery->AddMountPoint(NormalizeLocalPath(LocalPath), NormalizeLongPackageName(LongPackageName), bAlreadyExisted)
6131 Если (!bAlreadyExisted)
6133   Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
6134   Вызывает SetIsIdle(false)
```

<a id="sym-1174663"></a>

## FAssetDataGatherer::RemoveMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6138 · function

```
void FAssetDataGatherer::RemoveMountPoint(FStringView LocalPath)
```

AST · строки 6138–6141

```
6140 Вызывает Discovery->RemoveMountPoint(NormalizeLocalPath(LocalPath))
```

<a id="sym-1174664"></a>

## FAssetDataGatherer::AddRequiredMountPoints

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6143 · function

```
void FAssetDataGatherer::AddRequiredMountPoints(TArrayView<FString> LocalPaths)
```

AST · строки 6143–6164

```
6145 Объявляет — TStringBuilder<128> MountPackageName;
6146 Объявляет — TStringBuilder<128> MountFilePath;
6147 Объявляет — TStringBuilder<128> RelPath;
6148 Объявляет — bool bAllExisted = true;
6149 Перебор — for (const FString& LocalPath : LocalPaths)
6151   Если (FPackageName::TryGetMountPointForPath(LocalPath, MountPackageName, MountFilePath, RelPath))
6153     Объявляет — bool bAlreadyExisted = false;
6154     Вызывает Discovery->AddMountPoint(NormalizeLocalPath(MountFilePath), NormalizeLongPackageName(MountPackageName), bAlreadyExisted)
6155     Записывает в bAllExisted значение bAllExisted && bAlreadyExisted
6159 Если (!bAllExisted)
6161   Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
6162   Вызывает SetIsIdle(false)
```

<a id="sym-1174665"></a>

## FAssetDataGatherer::OnDirectoryCreated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6166 · function

```
void FAssetDataGatherer::OnDirectoryCreated(FStringView LocalPath)
```

AST · строки 6166–6173

```
6168 Вызывает Discovery->OnDirectoryCreated(NormalizeLocalPath(LocalPath))
6170 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
6171 Вызывает SetIsIdle(false)
```

<a id="sym-1174666"></a>

## FAssetDataGatherer::OnFilesCreated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6175 · function

```
void FAssetDataGatherer::OnFilesCreated(TConstArrayView<FString> LocalPaths)
```

AST · строки 6175–6188

```
6177 Объявляет — TArray<FString> LocalAbsPaths;
6178 Вызывает LocalAbsPaths.Reserve(LocalPaths.Num())
6179 Перебор — for (const FString& LocalPath : LocalPaths)
6181   Вызывает LocalAbsPaths.Add(NormalizeLocalPath(LocalPath))
6183 Вызывает Discovery->OnFilesCreated(LocalAbsPaths)
6185 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
6186 Вызывает SetIsIdle(false)
```

<a id="sym-1174667"></a>

## FAssetDataGatherer::PrioritizeSearchPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6190 · function

```
void FAssetDataGatherer::PrioritizeSearchPath(const FString & PathToPrioritize)
```

AST · строки 6190–6214

```
6192 Объявляет — using namespace UE::AssetDataGather::Private;
6194 Объявляет — FString LocalFilenamePathToPrioritize;
6195 Если (FPackageName::TryConvertLongPackageNameToFilename(PathToPrioritize, LocalFilenamePathToPrioritize))
6197   Записывает в LocalFilenamePathToPrioritize значение NormalizeLocalPath(LocalFilenamePathToPrioritize)
6198   Если (LocalFilenamePathToPrioritize.Len() == 0)
6200     Завершает вызов без значения
6202   Объявляет — EPriority Priority = EPriority::High;
6203   Вызывает Discovery->PrioritizeSearchPath(LocalFilenamePathToPrioritize, Priority)
6206   Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
6207   Вызывает SetIsIdle(false)
6208   Объявляет — int32 NumPrioritizedPaths;
6209   Объявляет — UE::AssetDataGather::Private::FPathExistence QueryPath(LocalFilenamePathToPrioritize);
6210   Вызывает SortPathsByPriority(TArrayView<UE::AssetDataGather::Private::FPathExistence>(&QueryPath, 1), Priority, NumPrioritizedPaths)
```

<a id="sym-1174668"></a>

## FAssetDataGatherer::SetDirectoryProperties

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6216 · function

```
void FAssetDataGatherer::SetDirectoryProperties(FStringView LocalPath,const UE::AssetDataGather::Private::FSetPathProperties & InProperties)
```

AST · строки 6216–6230

```
6218 Объявляет — FString LocalAbsPath = NormalizeLocalPath(LocalPath);
6219 Если (LocalAbsPath.Len() == 0)
6221   Завершает вызов без значения
6224 Вызывает Discovery->TrySetDirectoryProperties(LocalAbsPath, InProperties, false)
6227 Объявляет — FGathererScopeLock ResultsScopeLock(&ResultsLock);
6228 Вызывает SetIsIdle(false)
```

<a id="sym-1174669"></a>

## FAssetDataGatherer::SortPathsByPriority

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6232 · function

```
void FAssetDataGatherer::SortPathsByPriority(TArrayView<UE::AssetDataGather::Private::FPathExistence> LocalAbsPathsToPrioritize,UE::AssetDataGather::Private::EPriority Priority,int32 & OutNumPaths)
```

AST · строки 6232–6244

```
6236 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(ResultsLock)
6237 Объявляет — using namespace UE::AssetDataGather::Private;
6239 Перебор — for (UE::AssetDataGather::Private::FPathExistence& QueryPath : LocalAbsPathsToPrioritize)
6241   Вызывает FilesToSearch->PrioritizePath(QueryPath, Priority)
6243 Записывает в OutNumPaths значение FilesToSearch->NumBlockingFiles()
```

<a id="sym-1174670"></a>

## FAssetDataGatherer::SetIsOnAllowList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6246 · function

```
void FAssetDataGatherer::SetIsOnAllowList(FStringView LocalPath,bool bIsAllowed)
```

AST · строки 6246–6253

```
6248 Объявляет — using namespace UE::AssetDataGather::Private;
6250 Объявляет — FSetPathProperties Properties;
6251 Записывает в Properties.IsOnAllowList значение bIsAllowed
6252 Вызывает SetDirectoryProperties(LocalPath, Properties)
```

<a id="sym-1174671"></a>

## FAssetDataGatherer::IsOnAllowList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6255 · function

```
bool FAssetDataGatherer::IsOnAllowList(FStringView LocalPath) const
```

AST · строки 6255–6258

```
6257 Возвращает Discovery->IsOnAllowList(NormalizeLocalPath(LocalPath))
```

<a id="sym-1174672"></a>

## FAssetDataGatherer::IsOnDenyList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6260 · function

```
bool FAssetDataGatherer::IsOnDenyList(FStringView LocalPath) const
```

AST · строки 6260–6263

```
6262 Возвращает Discovery->IsOnDenyList(NormalizeLocalPath(LocalPath))
```

<a id="sym-1174673"></a>

## FAssetDataGatherer::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6265 · function

```
bool FAssetDataGatherer::IsMonitored(FStringView LocalPath) const
```

AST · строки 6265–6268

```
6267 Возвращает Discovery->IsMonitored(NormalizeLocalPath(LocalPath))
```

<a id="sym-1174674"></a>

## FAssetDataGatherer::IsVerseFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6273 · function

```
bool FAssetDataGatherer::IsVerseFile(FStringView FilePath)
```

AST · строки 6273–6283

```
6275 Перебор — for (const TCHAR* Extension : VerseExtensions)
6277   Если (FilePath.EndsWith(Extension))
6279     Возвращает true
6282 Возвращает false
```

<a id="sym-1174675"></a>

## FAssetDataGatherer::GetVerseFileExtensions

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6285 · function

```
TConstArrayView<const TCHAR * > FAssetDataGatherer::GetVerseFileExtensions()
```

AST · строки 6285–6288

```
6287 Возвращает TConstArrayView<const TCHAR*>(VerseExtensions, UE_ARRAY_COUNT(VerseExtensions))
```

<a id="sym-1174676"></a>

## FAssetDataGatherer::SetIsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6290 · function

```
void FAssetDataGatherer::SetIsIdle(bool bInIsIdle)
```

AST · строки 6290–6294

```
6292 Объявляет — double TickStartTime = -1.;
6293 Вызывает SetIsIdle(bInIsIdle, TickStartTime)
```

<a id="sym-1174677"></a>

## FAssetDataGatherer::SetIsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6296 · function

```
void FAssetDataGatherer::SetIsIdle(bool bInIsIdle,double & TickStartTime)
```

AST · строки 6296–6333

```
6298 Вызывает CHECK_IS_LOCKED_CURRENT_THREAD(ResultsLock)
6299 Если (bInIsIdle == bIsIdle)
6301   Завершает вызов без значения
6304 Записывает в bIsIdle значение bInIsIdle
6305 Если (bIsIdle)
6308   Если (TickStartTime >= 0.)
6310     Обновляет CurrentSearchTime операцией += с FPlatformTime::Seconds() - TickStartTime
6311     Записывает в TickStartTime значение -1.
6316   Если (!bFinishedInitialDiscovery && IsEngineStartupModuleLoadingComplete())
6318     Записывает в bFinishedInitialDiscovery значение true
6320     Вызывает UE_LOGF(LogAssetRegistry, Verbose, "Initial scan took %0.6f seconds (found %d cached assets, and loaded %d)", (float)CurrentSearchTime, NumCachedAssetFiles, NumUncachedAssetFiles)
6323   Вызывает SearchTimes.Add(CurrentSearchTime)
6324   Обновляет CumulativeGatherTime операцией += с static_cast<float>(CurrentSearchTime)
6325   Записывает в CurrentSearchTime значение 0.
6327 Иначе
6329   Записывает в bIsComplete значение false
6330   Записывает в bDiscoveryIsComplete значение false
6331   Записывает в bFirstTickAfterIdle значение true
```

<a id="sym-1174678"></a>

## FAssetDataGatherer::NormalizeLocalPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6335 · function

```
FString FAssetDataGatherer::NormalizeLocalPath(FStringView LocalPath)
```

AST · строки 6335–6344

```
6337 Объявляет — FString LocalAbsPath(LocalPath);
6338 Записывает в LocalAbsPath значение FPaths::ConvertRelativePathToFull(MoveTemp(LocalAbsPath))
6339 Цикл с условием — while (FPathViews::HasRedundantTerminatingSeparator(LocalAbsPath))
6341   Вызывает LocalAbsPath.LeftChopInline(1)
6343 Возвращает LocalAbsPath
```

<a id="sym-1174679"></a>

## FAssetDataGatherer::NormalizeLongPackageName

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6346 · function

```
FStringView FAssetDataGatherer::NormalizeLongPackageName(FStringView LongPackageName)
```

AST · строки 6346–6354

```
6349 Если (LongPackageName.EndsWith(TEXT('/')))
6351   Записывает в LongPackageName значение LongPackageName.LeftChop(1)
6353 Возвращает LongPackageName
```

<a id="sym-1174680"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::FFileReadScheduler

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6359 · function

```
UE::AssetDataGather::Private::FFileReadScheduler::FFileReadScheduler(int32 InNumReadThreads,bool InGatherAssetPackageData,bool InGatherDependsData)
```

AST · строки 6359–6366

```
6360 Инициализирует — : ReadConcurrencyLimiter(InNumReadThreads, UE::Tasks::ETaskPriority::BackgroundLow) , NumReadTaskThreads(InNumReadThreads) , bGatherAssetPackageData(InGatherAssetPackageData) , bGatherDependsData(InGatherDependsData)
6365 Записывает в ScheduledDirectories значение MakeUnique<TDirectoryTree<TSharedPtr<FDirectoryReadTaskData>>>()
```

<a id="sym-1174681"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::~FFileReadScheduler

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6368 · function

```
UE::AssetDataGather::Private::FFileReadScheduler::~FFileReadScheduler()
```

AST · строки 6368–6375

```
6371 Вызывает ReadConcurrencyLimiter.Wait()
6374 Вызывает FreeReadTaskLoaders()
```

<a id="sym-1174682"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::FreeReadTaskLoaders

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6377 · function

```
void UE::AssetDataGather::Private::FFileReadScheduler::FreeReadTaskLoaders()
```

AST · строки 6377–6385

```
6379 Объявляет — TArray<FNonBufferingReadOnlyArchive*> Loaders;
6380 Вызывает ReadTaskLoaderFreeList.PopAll(Loaders)
6381 Перебор — for (FNonBufferingReadOnlyArchive* Loader : Loaders)
6383   Операция — delete Loader
```

<a id="sym-1174683"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::ProcessReadContexts

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6387 · function

```
void UE::AssetDataGather::Private::FFileReadScheduler::ProcessReadContexts(TArray<TUniquePtr<UE::AssetDataGather::Private::FReadContext>> && ReadContexts,bool bIsTimeSliced)
```

AST · строки 6387–6494

```
6389 Объявляет — using namespace UE::AssetDataGather::Private;
6390 Объявляет — using namespace UE::Tasks;
6392 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAssetDataGatherer::ReadDirectoryAssetFiles)
6395 Объявляет — bool bIsPhysicalPlatformFile = &IPlatformFile::GetPlatformPhysical() == &FPlatformFileManager::Get().GetPlatformFile();
6396 Объявляет — double StartTime = FPlatformTime::Seconds();
6397 Объявляет — const double TimeLimit = 1.0;
6398 Объявляет — int32 MinBatchSize = 32;
6399 Объявляет — int32 Iteration = 0;
6401 Объявляет — FNonBufferingReadOnlyArchive* Loader = nullptr;
6402 Если (bIsPhysicalPlatformFile)
6404   Записывает в Loader значение ReadTaskLoaderFreeList.Pop()
6405   Если (!Loader)
6407     Объявляет — const int64 BufferSize = 1024 * 1024;
6408     Записывает в Loader значение new FNonBufferingReadOnlyArchive(BufferSize)
6412 Цикл — for (int32 i = 0; i < ReadContexts.Num(); ++i)
6414   Если (bIsTimeSliced && Iteration++ > MinBatchSize)
6416     Если ((FPlatformTime::Seconds() - StartTime) >= TimeLimit)
6418       Цикл — for (int32 j = i; j < ReadContexts.Num(); ++j)
6420         Объявляет — TUniquePtr<FReadContext>& ReadContext = ReadContexts[j];
6421         Записывает в ReadContext->bCanceled значение true
6422         Вызывает ReadyReadContexts.Enqueue(MoveTemp(ReadContext))
6424       Выходит из ближайшего цикла или switch — break;
6426     Записывает в Iteration значение 0
6429   Объявляет — TUniquePtr<FReadContext>& ReadContext = ReadContexts[i];
6430   Объявляет — FPackageReader::EOpenPackageResult OpenPackageResult;
6431   Объявляет — FPackageReader PackageReader;
6432   Объявляет — auto ProcessPackageFile = [this](FPackageReader& PackageReader, FPackageReader::EOpenPackageResult OpenPackageResult, TUniquePtr<FReadContext>& ReadContext) { if (OpenPackageResult != FPackageReader::EOpenPackageResult::Success) { // If we're missing a custom version, we might be able to load this package later once the module containing that version is loaded... // - Attempting a retry is only useful when engine startup module is not yet complete and therefore more plugins are expected. const bool bAllowRetry = !IsEngineStartupModuleLoadingComplete(); if (OpenPackageResult == FPackageReader::EOpenPackageResult::CustomVersionMissing) { ReadContext->bCanAttemptAssetRetry = bAllowRetry; if (!bAllowRetry) { UE_LOGF(LogAssetRegistry, Display, "Package %ls uses an unknown custom version and cannot be loaded for the AssetRegistry", *ReadContext->AssetFileData.LocalAbsPath); } } else { ReadContext->bCanAttemptAssetRetry = false; } ReadContext->bResult = false; } else { ReadContext->bResult = FAssetDataGatherer::ReadAssetFile(PackageReader, ReadContext->AssetDataFromFile, ReadContext->DependencyData, ReadContext->CookedPackageNamesWithoutAssetData, (bGatherAssetPackageData ? FPackageReader::EReadOptions::PackageData : FPackageReader::EReadOptions::None) | (bGatherDependsData ? FPackageReader::EReadOptions::Dependencies : FPackageReader::EReadOptions::None)); } if (ReadContext->bResult && bBlockPackagesWithMarkOfTheWeb) { ReadContext->HasMarkOfTheWeb = BoolToOptionalBool( IPlatformFile::GetPlatformPhysical().HasMarkOfTheWeb(ReadContext->AssetFileData.LocalAbsPath)); } };
6468   Если (!bIsPhysicalPlatformFile)
6470     Вызывает PackageReader.OpenPackageFile(ReadContext->AssetFileData.LongPackageName, ReadContext->AssetFileData.LocalAbsPath, &OpenPackageResult)
6472     Вызывает ProcessPackageFile(PackageReader, OpenPackageResult, ReadContext)
6474   Иначе
6474     Если (Loader->OpenFile(*ReadContext->AssetFileData.LocalAbsPath))
6476       Вызывает PackageReader.OpenPackageFile(Loader, ReadContext->AssetFileData.LongPackageName, &OpenPackageResult)
6477       Вызывает ProcessPackageFile(PackageReader, OpenPackageResult, ReadContext)
6478       Вызывает Loader->Close()
6480     Иначе
6482       Вызывает UE_LOGF(LogAssetRegistry, Warning, "Package %ls could not be opened during gathering. Package will be ignored.", *ReadContext->AssetFileData.LocalAbsPath)
6484       Записывает в ReadContext->bResult значение false
6487   Вызывает ReadyReadContexts.Enqueue(MoveTemp(ReadContext))
6490 Если (bIsPhysicalPlatformFile)
6492   Вызывает ReadTaskLoaderFreeList.Push(Loader)
```

<a id="sym-1174684"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::ProcessReadContexts::__anone94915672602

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6433 · function

```
UE::AssetDataGather::Private::FFileReadScheduler::ProcessReadContexts::__anone94915672602(FPackageReader& PackageReader, FPackageReader::EOpenPackageResult OpenPackageResult, TUniquePtr<FReadContext>& ReadContext)
```

Лямбда AST · строки 6433–6466

```
6432 Захват лямбды — [this]
6434 Если (OpenPackageResult != FPackageReader::EOpenPackageResult::Success)
6438   Объявляет — const bool bAllowRetry = !IsEngineStartupModuleLoadingComplete();
6439   Если (OpenPackageResult == FPackageReader::EOpenPackageResult::CustomVersionMissing)
6441     Записывает в ReadContext->bCanAttemptAssetRetry значение bAllowRetry
6442     Если (!bAllowRetry)
6444       Вызывает UE_LOGF(LogAssetRegistry, Display, "Package %ls uses an unknown custom version and cannot be loaded for the AssetRegistry", *ReadContext->AssetFileData.LocalAbsPath)
6447   Иначе
6449     Записывает в ReadContext->bCanAttemptAssetRetry значение false
6451   Записывает в ReadContext->bResult значение false
6453 Иначе
6455   Записывает в ReadContext->bResult значение FAssetDataGatherer::ReadAssetFile(PackageReader, ReadContext->AssetDataFromFile, ReadContext->DependencyData, ReadContext->CookedPackageNamesWithoutAssetData, (bGatherAssetPackageData ? FPackageReader::EReadOptions::PackageData : FPackageReader::EReadOptions::None) | (bGatherDependsData ? FPackageReader::EReadOptions::Dependencies : FPackageReader::EReadOptions::None))
6461 Если (ReadContext->bResult && bBlockPackagesWithMarkOfTheWeb)
6463   Записывает в ReadContext->HasMarkOfTheWeb значение BoolToOptionalBool( IPlatformFile::GetPlatformPhysical().HasMarkOfTheWeb(ReadContext->AssetFileData.LocalAbsPath))
```

<a id="sym-1174685"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::AddFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6496 · function

```
void UE::AssetDataGather::Private::FFileReadScheduler::AddFile(const FName PackageName,FGatheredPathData && AssetFileData)
```

AST · строки 6496–6513

```
6498 Объявляет — FString DirectoryPath = FPaths::GetPath(AssetFileData.LocalAbsPath);
6499 Вызывает check(!AssetFileData.LocalAbsPath.IsEmpty())
6500 Вызывает check(!DirectoryPath.IsEmpty())
6502 Объявляет — bool bAlreadyExisted = false;
6503 Объявляет — TSharedPtr<FDirectoryReadTaskData>& DirectoryReadTaskData = ScheduledDirectories->FindOrAdd(DirectoryPath, &bAlreadyExisted);
6504 Если (!bAlreadyExisted)
6506   Вызывает check(!DirectoryReadTaskData.IsValid())
6507   Записывает в DirectoryReadTaskData значение MakeShared<FDirectoryReadTaskData>()
6510 Объявляет — TArray<TUniquePtr<FReadContext>>& ReadContextsToProcess = DirectoryReadsToSchedule.FindOrAdd(DirectoryPath);
6511 Вызывает ReadContextsToProcess.Emplace(new FReadContext(PackageName, FName(FPathViews::GetExtension(AssetFileData.LocalAbsPath)), MoveTemp(AssetFileData), DirectoryReadTaskData))
```

<a id="sym-1174686"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::ScheduleDirectory

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6515 · function

```
void UE::AssetDataGather::Private::FFileReadScheduler::ScheduleDirectory(UE::Tasks::FTaskConcurrencyLimiter & TaskLimiter,const FString & DirectoryPath,TArray<TUniquePtr<FReadContext>> && ReadContexts,bool bUnblockImmediately)
```

AST · строки 6515–6562

```
6518 Объявляет — using namespace UE::Tasks;
6519 Объявляет — TSharedPtr<FDirectoryReadTaskData>* DirectoryReadTaskData = ScheduledDirectories->Find(DirectoryPath);
6520 Если (!DirectoryReadTaskData)
6522   Завершает вызов без значения
6524 Вызывает check(DirectoryReadTaskData->IsValid())
6526 Объявляет — FTask NewReadTask;
6527 Объявляет — FTask ExistingTask = (*DirectoryReadTaskData)->LastScheduledReadTask;
6528 Если (!ReadContexts.IsEmpty())
6534   Записывает в NewReadTask значение Launch(TEXT("ReadDirectoryAssetFiles"), [this, ReadContexts = MoveTemp(ReadContexts)]() mutable { ProcessReadContexts(MoveTemp(ReadContexts), true /*bIsTimeSliced*/); }, UE::Tasks::Prerequisites(ExistingTask, (*DirectoryReadTaskData)->UnblockRead), bUnblockImmediately ? LowLevelTasks::ETaskPriority::BackgroundNormal : LowLevelTasks::ETaskPriority::BackgroundLow)
6540   Записывает в (*DirectoryReadTaskData)->LastScheduledReadTask значение NewReadTask
6543 Если (bUnblockImmediately)
6547   Вызывает (*DirectoryReadTaskData)->UnblockRead.Trigger()
6549 Иначе
6549   Если (NewReadTask.IsValid())
6555     Вызывает TaskLimiter.Push(TEXT("TriggerReadDirectoryAssetFiles"), [DirectoryReadTaskData = *DirectoryReadTaskData, ReadTask = NewReadTask](int32) { DirectoryReadTaskData->UnblockRead.Trigger(); ReadTask.Wait(); })
```

<a id="sym-1174687"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::ScheduleDirectory::__anone94915672702

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6536 · function

```
UE::AssetDataGather::Private::FFileReadScheduler::ScheduleDirectory::__anone94915672702()
```

Лямбда AST · строки 6536–6538

```
6535 Захват лямбды — [this, ReadContexts = MoveTemp(ReadContexts)]
6537 Вызывает ProcessReadContexts(MoveTemp(ReadContexts), true /*bIsTimeSliced*/)
```

<a id="sym-1174688"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::ScheduleDirectory::__anone94915672802

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6557 · function

```
UE::AssetDataGather::Private::FFileReadScheduler::ScheduleDirectory::__anone94915672802(int32)
```

Лямбда AST · строки 6557–6560

```
6556 Захват лямбды — [DirectoryReadTaskData = *DirectoryReadTaskData, ReadTask = NewReadTask]
6558 Вызывает DirectoryReadTaskData->UnblockRead.Trigger()
6559 Вызывает ReadTask.Wait()
```

<a id="sym-1174689"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::Wait

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6564 · function

```
bool UE::AssetDataGather::Private::FFileReadScheduler::Wait(FTimespan Timeout)
```

Возвращает результат ReadConcurrencyLimiter.Wait с аргументами Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6564–6567

```
6566 Возвращает ReadConcurrencyLimiter.Wait(Timeout)
```

<a id="sym-1174690"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::WaitOnDirectoriesAndUpdateWaitList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6569 · function

```
void UE::AssetDataGather::Private::FFileReadScheduler::WaitOnDirectoriesAndUpdateWaitList(FWaitBatchDirectorySet & WaitBatchDirectories)
```

AST с фрагментами · строки 6569–6636

```
6571 Объявляет — using namespace UE::Tasks;
6573 Если (WaitBatchDirectories.IsEmpty())
6575   Завершает вызов без значения
6578 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFileReadScheduler::WaitOnDirectoriesAndUpdateWaitList)
6580 Объявляет — FWaitBatchDirectorySet NewWaitBatchDirectories(WaitBatchDirectories);
6581 Перебор — for (FWaitBatchDirectory& WaitBatchDirectory : WaitBatchDirectories)
6583   Если (!WaitBatchDirectory.bIsRecursive)
6585     Переходит к следующей итерации — continue;
6588   Объявляет — TArray<FString> ChildDirectories;
6589   Если (ScheduledDirectories->TryGetChildren(WaitBatchDirectory.Path, ChildDirectories, EDirectoryTreeGetFlags::ImpliedParent | EDirectoryTreeGetFlags::Recursive) && !ChildDirectories.IsEmpty())
6592     Объявляет — TStringBuilder<512> AbsChildPath;
6593     Перебор — for (FString& ChildDir : ChildDirectories)
6595       Вызывает AbsChildPath.Reset()
6596       Вызывает AbsChildPath.Append(FPaths::Combine(WaitBatchDirectory.Path, ChildDir))
6597       Вызывает NewWaitBatchDirectories.Add(FWaitBatchDirectory(AbsChildPath, false /*bIsRecursive*/))
6602 Объявляет — FWaitBatchDirectorySet EmptyWaitBatchDirectories;
6603 Объявляет — FTaskConcurrencyLimiter WaitBatchLimiter(NumReadTaskThreads, LowLevelTasks::ETaskPriority::BackgroundHigh);
6604 Перебор — for (FWaitBatchDirectory& WaitBatchDirectory : NewWaitBatchDirectories)
6607   Объявляет — TArray<TUniquePtr<FReadContext>> UnscheduledReadContexts;
6608   Если (DirectoryReadsToSchedule.RemoveAndCopyValue(WaitBatchDirectory.Path, UnscheduledReadContexts) && !UnscheduledReadContexts.IsEmpty())
6610     Вызывает ScheduleDirectory(WaitBatchLimiter, WaitBatchDirectory.Path, MoveTemp(UnscheduledReadContexts), false /*bUnblockImmediately*/)
6613   Иначе
6613     Если (TSharedPtr<FDirectoryReadTaskData>* DirectoryReadTaskData = ScheduledDirectories->Find(WaitBatchDirectory.Path))
6615       Вызывает check(DirectoryReadTaskData->IsValid())
6618       Вызывает WaitBatchLimiter.Push(TEXT("WaitBatchTriggerReadDirectoryAssetFiles"), [DirectoryReadTaskData = *DirectoryReadTaskData, ReadTask = (*DirectoryReadTaskData)->LastScheduledReadTask](int32) { DirectoryReadTaskData->UnblockRead.Trigger(); ReadTask.Wait(); })
6625     Иначе
6629       Вызывает EmptyWaitBatchDirectories.Add(FWaitBatchDirectory(WaitBatchDirectory.Path, false /*bIsRecursive*/))
6632 Вызывает WaitBatchLimiter.Wait()
6635 Записывает в WaitBatchDirectories значение NewWaitBatchDirectories.Difference(EmptyWaitBatchDirectories)
```

<a id="sym-1174691"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::WaitOnDirectoriesAndUpdateWaitList::__anone94915672902

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6620 · function

```
UE::AssetDataGather::Private::FFileReadScheduler::WaitOnDirectoriesAndUpdateWaitList::__anone94915672902(int32)
```

Лямбда AST · строки 6620–6623

```
6619 Захват лямбды — [DirectoryReadTaskData = *DirectoryReadTaskData, ReadTask = (*DirectoryReadTaskData)->LastScheduledReadTask]
6621 Вызывает DirectoryReadTaskData->UnblockRead.Trigger()
6622 Вызывает ReadTask.Wait()
```

<a id="sym-1174692"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::Schedule

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6638 · function

```
void UE::AssetDataGather::Private::FFileReadScheduler::Schedule(const TArray<FString> & PriorityDirectories)
```

AST · строки 6638–6661

```
6640 Перебор — for (const FString& PriorityDirectory : PriorityDirectories)
6642   Объявляет — TArray<TUniquePtr<FReadContext>> ReadContexts;
6643   Если (DirectoryReadsToSchedule.RemoveAndCopyValue(PriorityDirectory, ReadContexts))
6645     Вызывает ScheduleDirectory(ReadConcurrencyLimiter, PriorityDirectory, MoveTemp(ReadContexts), true /*bUnblockImmediately*/)
6647   Иначе
6647     Если (ScheduledDirectories->Find(PriorityDirectory))
6649       Вызывает ScheduleDirectory(ReadConcurrencyLimiter, PriorityDirectory, {}, true /* bUnblockImmediately */)
6654 Перебор — for (TPair<FString, TArray<TUniquePtr<FReadContext>>>& Pair : DirectoryReadsToSchedule)
6656   Объявляет — const FString& Directory = Pair.Key;
6657   Объявляет — TArray<TUniquePtr<FReadContext>> ReadContexts = MoveTemp(Pair.Value);
6658   Вызывает ScheduleDirectory(ReadConcurrencyLimiter, Directory, MoveTemp(ReadContexts), false /*bUnblockImmediately*/)
6660 Вызывает DirectoryReadsToSchedule.Empty()
```

<a id="sym-1174693"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::CollectCompletedReads

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6663 · function

```
void UE::AssetDataGather::Private::FFileReadScheduler::CollectCompletedReads(TArray<TUniquePtr<FReadContext>> & OutCompletedReadContexts)
```

AST · строки 6663–6670

```
6665 Объявляет — TUniquePtr<FReadContext> Context;
6666 Цикл с условием — while (ReadyReadContexts.Dequeue(Context))
6668   Вызывает OutCompletedReadContexts.Add(MoveTemp(Context))
```

<a id="sym-1174694"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::RemoveScheduledDirectory

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6672 · function

```
void UE::AssetDataGather::Private::FFileReadScheduler::RemoveScheduledDirectory(const FString & Directory)
```

Передаёт управление ScheduledDirectories->Remove с аргументами Directory. Сам вызов записан как отдельная инструкция.

AST · строки 6672–6675

```
6674 Вызывает ScheduledDirectories->Remove(Directory)
```

<a id="sym-1174695"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6677 · function

```
void UE::AssetDataGather::Private::FFileReadScheduler::Shrink()
```

AST · строки 6677–6681

```
6679 Вызывает ScheduledDirectories->Shrink()
6680 Вызывает DirectoryReadsToSchedule.Shrink()
```

<a id="sym-1174696"></a>

## UE::AssetDataGather::Private::FFilesToSearch::AddPriorityFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6683 · function

```
void UE::AssetDataGather::Private::FFilesToSearch::AddPriorityFile(FGatheredPathData && FilePath)
```

AST · строки 6683–6687

```
6685 Операция — ++AvailableFilesNum
6686 Вызывает BlockingFiles.Add(MoveTemp(FilePath))
```

<a id="sym-1174697"></a>

## UE::AssetDataGather::Private::FFilesToSearch::AddFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6689 · function

```
void UE::AssetDataGather::Private::FFilesToSearch::AddFiles(TArray<FGatheredPathData> && FilePaths)
```

AST · строки 6689–6698

```
6691 Если (FilePaths.Num() == 0)
6693   Завершает вызов без значения
6696 Обновляет AvailableFilesNum операцией += с FilePaths.Num()
6697 Вызывает NormalPriorityFiles.MoveAppendRange(FilePaths.GetData(), FilePaths.Num())
```

<a id="sym-1174698"></a>

## UE::AssetDataGather::Private::FFilesToSearch::AddFileAgainAfterTimeout

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6700 · function

```
void UE::AssetDataGather::Private::FFilesToSearch::AddFileAgainAfterTimeout(FGatheredPathData && FilePath)
```

AST · строки 6700–6704

```
6702 Операция — ++AvailableFilesNum
6703 Вызывает BlockingFiles.AddFront(MoveTemp(FilePath))
```

<a id="sym-1174699"></a>

## UE::AssetDataGather::Private::FFilesToSearch::AddFileForLaterRetry

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6706 · function

```
void UE::AssetDataGather::Private::FFilesToSearch::AddFileForLaterRetry(FGatheredPathData && FilePath)
```

Передаёт управление LaterRetryFiles.Add с аргументами FilePath. Сам вызов записан как отдельная инструкция.

AST · строки 6706–6709

```
6708 Вызывает LaterRetryFiles.Add(FilePath)
```

<a id="sym-1174700"></a>

## UE::AssetDataGather::Private::FFilesToSearch::RetryLaterRetryFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6711 · function

```
void UE::AssetDataGather::Private::FFilesToSearch::RetryLaterRetryFiles()
```

AST · строки 6711–6719

```
6713 Цикл с условием — while (!LaterRetryFiles.IsEmpty())
6715   Объявляет — FGatheredPathData FilePath = LaterRetryFiles.PopFrontValue();
6716   Операция — ++AvailableFilesNum
6717   Вызывает NormalPriorityFiles.Add(MoveTemp(FilePath))
```

<a id="sym-1174701"></a>

## UE::AssetDataGather::Private::FFilesToSearch::PopFront

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6722 · function

```
void UE::AssetDataGather::Private::FFilesToSearch::PopFront(TArray<FGatheredPathData,AllocatorType> & Out,int32 NumToPop)
```

AST · строки 6722–6737

```
6724 Объявляет — int32 InitialNumToPop = NumToPop;
6725 Цикл с условием — while (NumToPop > 0 && !BlockingFiles.IsEmpty())
6727   Вызывает Out.Add(BlockingFiles.PopFrontValue())
6728   Операция — --NumToPop
6730 Цикл с условием — while (NumToPop > 0 && !NormalPriorityFiles.IsEmpty())
6732   Вызывает Out.Add(NormalPriorityFiles.PopFrontValue())
6733   Операция — --NumToPop
6735 Обновляет AvailableFilesNum операцией += с NumToPop - InitialNumToPop
6736 Вызывает check(AvailableFilesNum >= 0)
```

<a id="sym-1174702"></a>

## UE::AssetDataGather::Private::FFilesToSearch::PrioritizePath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6739 · function

```
void UE::AssetDataGather::Private::FFilesToSearch::PrioritizePath(FPathExistence & QueryPath,EPriority Priority)
```

AST · строки 6739–6762

```
6742 Вызывает RetryLaterRetryFiles()
6744 Если (Priority > EPriority::Blocking)
6751   Завершает вызов без значения
6754 Объявляет — FString PriorityDirectory = QueryPath.GetLocalAbsPath();
6755 Объявляет — const bool bIsDirectory = QueryPath.GetType() == UE::AssetDataGather::Private::FPathExistence::Directory;
6756 Если (!bIsDirectory)
6758   Объявляет — FStringView DirectoryPath = FPathViews::GetPath(PriorityDirectory);
6759   Вызывает PriorityDirectory.LeftInline(DirectoryPath.Len())
6761 Вызывает PriorityDirectories.Add(PriorityDirectory)
```

<a id="sym-1174703"></a>

## UE::AssetDataGather::Private::FFilesToSearch::PopPriorityDirectories

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6764 · function

```
void UE::AssetDataGather::Private::FFilesToSearch::PopPriorityDirectories(TArray<FString> & OutPriorityDirectories)
```

AST · строки 6764–6770

```
6766 Цикл с условием — while (!PriorityDirectories.IsEmpty())
6768   Вызывает OutPriorityDirectories.Add(PriorityDirectories.PopFrontValue())
```

<a id="sym-1174704"></a>

## UE::AssetDataGather::Private::FFilesToSearch::NumBlockingFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6772 · function

```
int32 UE::AssetDataGather::Private::FFilesToSearch::NumBlockingFiles() const
```

Возвращает результат BlockingFiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6772–6775

```
6774 Возвращает BlockingFiles.Num()
```

<a id="sym-1174705"></a>

## UE::AssetDataGather::Private::FFilesToSearch::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6777 · function

```
void UE::AssetDataGather::Private::FFilesToSearch::Shrink()
```

AST · строки 6777–6802

```
6780 Объявляет — TRingBuffer<UE::AssetDataGather::Private::FGatheredPathData> Buffer;
6782 Вызывает Buffer.Empty(NormalPriorityFiles.Num())
6783 Перебор — for (UE::AssetDataGather::Private::FGatheredPathData& File : NormalPriorityFiles)
6785   Вызывает Buffer.Add(MoveTemp(File))
6787 Вызывает Swap(Buffer, NormalPriorityFiles)
6789 Вызывает Buffer.Empty(BlockingFiles.Num())
6790 Перебор — for (UE::AssetDataGather::Private::FGatheredPathData& File : BlockingFiles)
6792   Вызывает Buffer.Add(MoveTemp(File))
6794 Вызывает Swap(Buffer, BlockingFiles)
6796 Вызывает Buffer.Empty(LaterRetryFiles.Num())
6797 Перебор — for (UE::AssetDataGather::Private::FGatheredPathData& File : LaterRetryFiles)
6799   Вызывает Buffer.Add(MoveTemp(File))
6801 Вызывает Swap(Buffer, LaterRetryFiles)
```

<a id="sym-1174706"></a>

## UE::AssetDataGather::Private::FFilesToSearch::Num

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6804 · function

```
int32 UE::AssetDataGather::Private::FFilesToSearch::Num() const
```

AST · строки 6804–6807

```
6806 Возвращает AvailableFilesNum + LaterRetryFiles.Num()
```

<a id="sym-1174707"></a>

## UE::AssetDataGather::Private::FFilesToSearch::GetNumAvailable

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6809 · function

```
int32 UE::AssetDataGather::Private::FFilesToSearch::GetNumAvailable() const
```

AST · строки 6809–6812

```
6811 Возвращает AvailableFilesNum
```

<a id="sym-1174708"></a>

## UE::AssetDataGather::Private::FFilesToSearch::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6814 · function

```
SIZE_T UE::AssetDataGather::Private::FFilesToSearch::GetAllocatedSize() const
```

AST · строки 6814–6833

```
6816 Объявляет — SIZE_T Size = 0;
6817 Обновляет Size операцией += с NormalPriorityFiles.GetAllocatedSize()
6818 Перебор — for (const FGatheredPathData& PathData : NormalPriorityFiles)
6820   Обновляет Size операцией += с PathData.GetAllocatedSize()
6822 Обновляет Size операцией += с BlockingFiles.GetAllocatedSize()
6823 Перебор — for (const FGatheredPathData& PathData : BlockingFiles)
6825   Обновляет Size операцией += с PathData.GetAllocatedSize()
6827 Обновляет Size операцией += с LaterRetryFiles.GetAllocatedSize()
6828 Перебор — for (const FGatheredPathData& PathData : LaterRetryFiles)
6830   Обновляет Size операцией += с PathData.GetAllocatedSize()
6832 Возвращает Size
```

<a id="sym-1174709"></a>

## UE::AssetDataGather::Private::IsVerseFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6835 · function

```
bool UE::AssetDataGather::Private::IsVerseFile(const EGatherableFileType FileType)
```

AST · строки 6835–6838

```
6837 Возвращает (FileType == EGatherableFileType::VerseFile) | (FileType == EGatherableFileType::VerseModule)
```

<a id="sym-1174710"></a>

## UE::AssetDataGather::Private::DoesPathContainInvalidCharacters

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6840 · function

```
bool UE::AssetDataGather::Private::DoesPathContainInvalidCharacters(const EGatherableFileType FileType,FStringView FilePath)
```

AST · строки 6840–6890

```
6842 Если (FilePath.IsEmpty())
6844   Возвращает true
6854 Если (FileType == EGatherableFileType::VerseFile)
6856   Цикл — for (const TCHAR* InvalidCharacters = INVALID_LONGPACKAGE_CHARACTERS; *InvalidCharacters; ++InvalidCharacters)
6858     Если (*InvalidCharacters == '.')
6860       Переходит к следующей итерации — continue;
6862     Объявляет — int32 OutIndex;
6863     Если (FilePath.FindChar(*InvalidCharacters, OutIndex))
6865       Возвращает true
6868   Возвращает false
6870 Иначе
6870   Если (FileType == EGatherableFileType::VerseModule)
6872     Если (!FChar::IsAlpha(FilePath[0]) && FilePath[0] != '_')
6874       Возвращает true
6877     Перебор — for (const auto& Char : FilePath)
6879       Если (!FChar::IsAlnum(Char) && Char != '_')
6881         Возвращает true
6884     Возвращает false
6886   Иначе
6888     Возвращает FPackageName::DoesPackageNameContainInvalidCharacters(FilePath)
```

<a id="sym-1174711"></a>

## FCacheRefFileLifecycleTest::RunTest

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6904 · function

```
bool FCacheRefFileLifecycleTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 6904–7013

```
6906 Объявляет — using namespace UE::AssetDataGather::Private;
6909 Объявляет — const FString TempDir = FPaths::ProjectIntermediateDir() / FString::Printf(TEXT("CacheRefLifecycleTest_%s"), *FGuid::NewGuid().ToString());
6910 Вызывает IFileManager::Get().MakeDirectory(*TempDir, true)
6911 Операция — ON_SCOPE_EXIT { IFileManager::Get().DeleteDirectory(*TempDir, false, true); }
6916 Объявляет — const FString CacheBase = TempDir / TEXT("TestCache");
6919 Объявляет — auto WriteCacheBinary = [this](const FString& TargetPath, const TArray<TPair<FName, FDiskCachedAssetData*>>& Assets) -> bool { const FString TempPath = TargetPath + TEXT(".tmp"); { TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileWriter(*TempPath, 0)); if (!FileAr) { AddError(FString::Printf(TEXT("Failed to create file writer for %s"), *TempPath)); return false; } UE::THashingArchiveProxy<FBlake3> HashAr(*FileAr); uint64 Version = FGatherSettings::CurrentVersion; HashAr << Version; { FAssetRegistryWriter Writer(FAssetRegistryWriterOptions(), HashAr); UE::AssetDataGather::Private::SerializeCacheSave(Writer, Assets); } FBlake3Hash Hash = HashAr.GetHash(); FileAr->Serialize(&Hash, sizeof(Hash)); } return IFileManager::Get().Move(*TargetPath, *TempPath); };
6943 Объявляет — auto CountBinFiles = [&CacheBase]() -> int32 { TArray<FString> Files; IFileManager::Get().FindFiles(Files, *(CacheBase + TEXT("_*.bin")), true, false); return Files.Num(); };
6951 Объявляет — auto CountRefFiles = [&CacheBase]() -> int32 { TArray<FString> Files; IFileManager::Get().FindFiles(Files, *(CacheBase + TEXT("_*.ref")), true, false); return Files.Num(); };
6959 Объявляет — FDiskCachedAssetData AssetA(FDateTime::Now(), FDateTime::Now(), FName(TEXT("uasset")));
6960 Объявляет — FDiskCachedAssetData AssetB(FDateTime::Now(), FDateTime::Now(), FName(TEXT("uasset")));
6962 Объявляет — TArray<TPair<FName, FDiskCachedAssetData*>> TestAssets;
6963 Вызывает TestAssets.Emplace(FName(TEXT("/Test/PackageA")), &AssetA)
6964 Вызывает TestAssets.Emplace(FName(TEXT("/Test/PackageB")), &AssetB)
6967 Объявляет — const FString BinaryPathA = MakeShardBinaryFilename(CacheBase, 0);
6968 Вызывает TestTrue(TEXT("Write binary A"), WriteCacheBinary(BinaryPathA, TestAssets))
6970 Объявляет — const FString RefPath = GetShardRefFilename(CacheBase, 0);
6971 Вызывает WriteCacheRefFile(RefPath, FPaths::GetCleanFilename(BinaryPathA))
6973 Вызывает TestEqual(TEXT("Step 2: 1 .bin file"), CountBinFiles(), 1)
6974 Вызывает TestEqual(TEXT("Step 2: 1 .ref file"), CountRefFiles(), 1)
6975 Вызывает TestEqual(TEXT("Step 2: .ref points to A"), ReadCacheRefFile(RefPath), FPaths::GetCleanFilename(BinaryPathA))
6979 Объявляет — TArray<FCachePayload> Payloads = LoadCacheFiles({BinaryPathA}, false);
6980 Вызывает TestEqual(TEXT("Step 3: LoadCacheFiles returned 1 payload"), Payloads.Num(), 1)
6981 Вызывает TestTrue(TEXT("Step 3: Load succeeded"), Payloads[0].bSucceeded)
6982 Вызывает TestEqual(TEXT("Step 3: 2 assets loaded"), Payloads[0].NumAssets, 2)
6986 Объявляет — const FString BinaryPathB = MakeShardBinaryFilename(CacheBase, 0);
6987 Вызывает TestTrue(TEXT("Write binary B"), WriteCacheBinary(BinaryPathB, TestAssets))
6988 Вызывает WriteCacheRefFile(RefPath, FPaths::GetCleanFilename(BinaryPathB))
6991 Вызывает TestEqual(TEXT("Step 5: 2 .bin files"), CountBinFiles(), 2)
6992 Вызывает TestEqual(TEXT("Step 5: 1 .ref file"), CountRefFiles(), 1)
6993 Вызывает TestEqual(TEXT("Step 5: .ref points to B"), ReadCacheRefFile(RefPath), FPaths::GetCleanFilename(BinaryPathB))
6996 Объявляет — const FString BinaryPathC = MakeShardBinaryFilename(CacheBase, 0);
6997 Вызывает TestTrue(TEXT("Write binary C"), WriteCacheBinary(BinaryPathC, TestAssets))
6998 Вызывает WriteCacheRefFile(RefPath, FPaths::GetCleanFilename(BinaryPathC))
7000 Вызывает TestEqual(TEXT("Step 6: 3 .bin files"), CountBinFiles(), 3)
7003 Вызывает CleanupOrphanedCacheFiles(CacheBase, ECacheCleanupContext::PostWrite)
7005 Вызывает TestEqual(TEXT("Step 7: 1 .bin file remains"), CountBinFiles(), 1)
7006 Вызывает TestEqual(TEXT("Step 7: 1 .ref file remains"), CountRefFiles(), 1)
7007 Вызывает TestTrue(TEXT("Step 7: Binary C still exists"), IFileManager::Get().FileExists(*BinaryPathC))
7008 Вызывает TestFalse(TEXT("Step 7: Binary A deleted (orphan)"), IFileManager::Get().FileExists(*BinaryPathA))
7009 Вызывает TestFalse(TEXT("Step 7: Binary B deleted (orphan)"), IFileManager::Get().FileExists(*BinaryPathB))
7010 Вызывает TestEqual(TEXT("Step 7: .ref points to C"), ReadCacheRefFile(RefPath), FPaths::GetCleanFilename(BinaryPathC))
7012 Возвращает true
```

<a id="sym-1174712"></a>

## FCacheRefFileLifecycleTest::RunTest::__anone94915672a02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6920 · function

```
bool FCacheRefFileLifecycleTest::RunTest::__anone94915672a02(const FString& TargetPath, const TArray<TPair<FName, FDiskCachedAssetData*>>& Assets)
```

Лямбда AST · строки 6920–6940

```
6919 Захват лямбды — [this]
6921 Объявляет — const FString TempPath = TargetPath + TEXT(".tmp");
6923 Объявляет — TUniquePtr<FArchive> FileAr(IFileManager::Get().CreateFileWriter(*TempPath, 0));
6924 Если (!FileAr)
6926   Вызывает AddError(FString::Printf(TEXT("Failed to create file writer for %s"), *TempPath))
6927   Возвращает false
6929 Объявляет — UE::THashingArchiveProxy<FBlake3> HashAr(*FileAr);
6930 Объявляет — uint64 Version = FGatherSettings::CurrentVersion;
6931 Операция — HashAr << Version
6933 Объявляет — FAssetRegistryWriter Writer(FAssetRegistryWriterOptions(), HashAr);
6934 Вызывает UE::AssetDataGather::Private::SerializeCacheSave(Writer, Assets)
6936 Объявляет — FBlake3Hash Hash = HashAr.GetHash();
6937 Вызывает FileAr->Serialize(&Hash, sizeof(Hash))
6939 Возвращает IFileManager::Get().Move(*TargetPath, *TempPath)
```

<a id="sym-1174713"></a>

## FCacheRefFileLifecycleTest::RunTest::__anone94915672b02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6944 · function

```
int32 FCacheRefFileLifecycleTest::RunTest::__anone94915672b02()
```

Лямбда AST · строки 6944–6948

```
6943 Захват лямбды — [&CacheBase]
6945 Объявляет — TArray<FString> Files;
6946 Вызывает IFileManager::Get().FindFiles(Files, *(CacheBase + TEXT("_*.bin")), true, false)
6947 Возвращает Files.Num()
```

<a id="sym-1174714"></a>

## FCacheRefFileLifecycleTest::RunTest::__anone94915672c02

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.cpp, строка 6952 · function

```
int32 FCacheRefFileLifecycleTest::RunTest::__anone94915672c02()
```

Лямбда AST · строки 6952–6956

```
6951 Захват лямбды — [&CacheBase]
6953 Объявляет — TArray<FString> Files;
6954 Вызывает IFileManager::Get().FindFiles(Files, *(CacheBase + TEXT("_*.ref")), true, false)
6955 Возвращает Files.Num()
```

<a id="sym-1174715"></a>

## UE::AssetDataGather::Private::FWaitBatchDirectory::FWaitBatchDirectory

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 52 · function

```
UE::AssetDataGather::Private::FWaitBatchDirectory::FWaitBatchDirectory(const FStringView InPath,const bool InIsRecursive)
```

AST · строки 52–56

```
53 Инициализирует — : Path(InPath) , bIsRecursive(InIsRecursive)
55 Пустое тело функции.
```

<a id="sym-1174716"></a>

## UE::AssetDataGather::Private::GetTypeHash

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 58 · function

```
int32 UE::AssetDataGather::Private::GetTypeHash(const FWaitBatchDirectory & WaitBatchDirectory)
```

Возвращает результат GetTypeHash с аргументами WaitBatchDirectory.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает GetTypeHash(WaitBatchDirectory.Path)
```

<a id="sym-1174717"></a>

## UE::AssetDataGather::Private::FWaitBatchDirectorySetFuncs::GetSetKey

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 69 · function

```
const FString & UE::AssetDataGather::Private::FWaitBatchDirectorySetFuncs::GetSetKey(const FWaitBatchDirectory & Element)
```

Границы Ctags · строки 69–72

```
71 Возвращает Element.Path
```

<a id="sym-1174718"></a>

## UE::AssetDataGather::Private::FWaitBatchDirectorySetFuncs::Matches

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 73 · function

```
bool UE::AssetDataGather::Private::FWaitBatchDirectorySetFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1174719"></a>

## UE::AssetDataGather::Private::FWaitBatchDirectorySetFuncs::GetKeyHash

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 77 · function

```
uint32 UE::AssetDataGather::Private::FWaitBatchDirectorySetFuncs::GetKeyHash(const FString & Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает GetTypeHash(Key)
```

<a id="sym-1174720"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 100 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FGatheredResultsEvent,const UE::AssetDataGather::FResults &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1174721"></a>

## UE::AssetDataGather::FResults::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 135 · function

```
SIZE_T UE::AssetDataGather::FResults::GetAllocatedSize() const
```

AST · строки 135–140

```
137 Возвращает Assets.GetAllocatedSize() + AssetsForGameThread.GetAllocatedSize() + Paths.GetAllocatedSize() + Dependencies.GetAllocatedSize() + DependenciesForGameThread.GetAllocatedSize() + CookedPackageNamesWithoutAssetData.GetAllocatedSize() + VerseFiles.GetAllocatedSize() + BlockedFiles.GetAllocatedSize()
```

<a id="sym-1174722"></a>

## UE::AssetDataGather::FResults::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 141 · function

```
void UE::AssetDataGather::FResults::Shrink()
```

AST · строки 141–151

```
143 Вызывает Assets.Shrink()
144 Вызывает AssetsForGameThread.Shrink()
145 Вызывает Paths.Trim()
146 Вызывает Dependencies.Shrink()
147 Вызывает DependenciesForGameThread.Shrink()
148 Вызывает CookedPackageNamesWithoutAssetData.Trim()
149 Вызывает VerseFiles.Trim()
150 Вызывает BlockedFiles.Shrink()
```

<a id="sym-1174723"></a>

## FAssetDataGatherer::FAssetDataGatherer

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 177 · prototype

```
FAssetDataGatherer::FAssetDataGatherer(UAssetRegistryImpl & InRegistryImpl)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174602)

<a id="sym-1174724"></a>

## FAssetDataGatherer::~FAssetDataGatherer

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 178 · prototype

```
FAssetDataGatherer::~FAssetDataGatherer()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174603)

<a id="sym-1174725"></a>

## FAssetDataGatherer::UpdateCacheForSaving

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 184 · prototype

```
void FAssetDataGatherer::UpdateCacheForSaving()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174604)

Комментарий исходника

```
Update the the Gatherer's cache using in-memory state information before serializing. 
This method must be called while owning the InterfaceLock.
```

<a id="sym-1174726"></a>

## FAssetDataGatherer::OnInitialSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 185 · prototype

```
void FAssetDataGatherer::OnInitialSearchCompleted()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174607)

<a id="sym-1174727"></a>

## FAssetDataGatherer::OnAdditionalMountSearchCompleted

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 186 · prototype

```
void FAssetDataGatherer::OnAdditionalMountSearchCompleted()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174608)

<a id="sym-1174728"></a>

## FAssetDataGatherer::RequestAsyncCacheSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 188 · prototype

```
void FAssetDataGatherer::RequestAsyncCacheSave()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174799)

Комментарий исходника

```
Requests a save of the cache as soon as possible.
```

<a id="sym-1174729"></a>

## FAssetDataGatherer::RequestDelayedAsyncCacheSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 190 · prototype

```
void FAssetDataGatherer::RequestDelayedAsyncCacheSave()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174800)

Комментарий исходника

```
Requests a delayed save of the cache. If a delayed save has already been requested, the delayed save timer is not reset.
```

<a id="sym-1174730"></a>

## FAssetDataGatherer::ClearRequestAsyncCacheSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 192 · prototype

```
void FAssetDataGatherer::ClearRequestAsyncCacheSave()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174801)

Комментарий исходника

```
Removes any existing request to save the cache.
```

<a id="sym-1174731"></a>

## FAssetDataGatherer::IsCacheSaveRequested

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 198 · prototype

```
bool FAssetDataGatherer::IsCacheSaveRequested(double * OutSaveRequestTime=nullptr) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174798)

Комментарий исходника

```
Returns true if an immediate or delayed save has been requested. 
Sets OutSaveRequestTime to the time the save was requested (value may 
be negative to indicate a save should occur immediately), zero otherwise.
```

<a id="sym-1174732"></a>

## FAssetDataGatherer::IsCacheSaveReady

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 203 · prototype

```
bool FAssetDataGatherer::IsCacheSaveReady() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174646)

Комментарий исходника

```
Returns true when a save has been requested and is ready to be handled. Delayed save requests are ready once
FGatherSettings::MinSecondsToElapseBeforeCacheWrite seconds have elapsed since the time of the save request.
```

<a id="sym-1174733"></a>

## FAssetDataGatherer::StartAsync

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 208 · prototype

```
void FAssetDataGatherer::StartAsync()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174609)

Комментарий исходника

```
Start the async thread, if this Gatherer was created async. Does nothing if not async or already started.
```

<a id="sym-1174734"></a>

## FAssetDataGatherer::Init

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 211 · prototype

```
bool FAssetDataGatherer::Init()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174610)

Комментарий исходника

```
FRunnable implementation
```

<a id="sym-1174735"></a>

## FAssetDataGatherer::Run

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 212 · prototype

```
uint32 FAssetDataGatherer::Run()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174611)

<a id="sym-1174736"></a>

## FAssetDataGatherer::Stop

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 213 · prototype

```
void FAssetDataGatherer::Stop()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174619)

<a id="sym-1174737"></a>

## FAssetDataGatherer::Exit

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 214 · prototype

```
void FAssetDataGatherer::Exit()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174620)

<a id="sym-1174738"></a>

## FAssetDataGatherer::IsAsyncEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 216 · prototype

```
bool FAssetDataGatherer::IsAsyncEnabled() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174621)

<a id="sym-1174739"></a>

## FAssetDataGatherer::IsSynchronous

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 217 · prototype

```
bool FAssetDataGatherer::IsSynchronous() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174622)

<a id="sym-1174740"></a>

## FAssetDataGatherer::EnsureCompletion

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 219 · prototype

```
void FAssetDataGatherer::EnsureCompletion()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174623)

Комментарий исходника

```
Signals to end the thread and waits for it to close before returning
```

<a id="sym-1174741"></a>

## FAssetDataGatherer::GetGatheredResultsEvent

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 222 · prototype

```
FGatheredResultsEvent & FAssetDataGatherer::GetGatheredResultsEvent()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174802)

Комментарий исходника

```
Returns reference to delegate invoked when search results have been gathered in GetAndTrimSearchResults.
```

<a id="sym-1174742"></a>

## FAssetDataGatherer::GetAndTrimSearchResults

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 225 · prototype

```
void FAssetDataGatherer::GetAndTrimSearchResults(UE::AssetDataGather::FResults & InOutResults,UE::AssetDataGather::FResultContext & OutContext)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174630)

Комментарий исходника

```
Gets search results from the data gatherer.
```

<a id="sym-1174743"></a>

## FAssetDataGatherer::GetDiagnostics

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 228 · prototype

```
FAssetGatherDiagnostics FAssetDataGatherer::GetDiagnostics()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174632)

Комментарий исходника

```
Get diagnostics for telemetry or logging.
```

<a id="sym-1174744"></a>

## FAssetDataGatherer::GetPackageResults

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 230 · prototype

```
void FAssetDataGatherer::GetPackageResults(UE::AssetDataGather::FResults & InOutResults)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174633)

Комментарий исходника

```
Gets just the Assets, AssetsForGameThread, Dependencies, and DependenciesForGameThread from the data gatherer.
```

<a id="sym-1174745"></a>

## FAssetDataGatherer::WaitOnPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 235 · prototype

```
void FAssetDataGatherer::WaitOnPath(FStringView LocalPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174634)

Комментарий исходника

```
Wait for all monitored assets under the given path to be added to search results.
Returns immediately if the given path is not monitored.
```

<a id="sym-1174746"></a>

## FAssetDataGatherer::ClearCache

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 241 · prototype

```
void FAssetDataGatherer::ClearCache()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174635)

Комментарий исходника

```
Saves the current cache state to disk, then empties the caches holding data read from disk and new data to be 
written to disk. Disables further caching. Used to save memory when cooking after the scan is complete.
Saving is best-effort and may fail if the cache files are open for read on the system.
```

<a id="sym-1174747"></a>

## FAssetDataGatherer::ScanPathsSynchronous

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 248 · prototype

```
void FAssetDataGatherer::ScanPathsSynchronous(const TArray<FString> & InPaths,bool bForceRescan,bool bIgnoreDenyListScanFilters)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174636)

Комментарий исходника

```
Add a set of paths to the allow list, optionally force rescanning and ignore deny list on them,
and wait for all assets in the paths to be added to search results.
Wait time is minimized by prioritizing the paths and transferring async scanning to the current thread.
```

<a id="sym-1174748"></a>

## FAssetDataGatherer::WaitForIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 250 · prototype

```
void FAssetDataGatherer::WaitForIdle(float TimeoutSeconds=-1.0f)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174638)

Комментарий исходника

```
Wait for all monitored assets to be added to search results.
```

<a id="sym-1174749"></a>

## FAssetDataGatherer::IsComplete

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 256 · prototype

```
bool FAssetDataGatherer::IsComplete() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174639)

Комментарий исходника

```
Report whether all monitored assets have been added to search results, AND these results have been gathered
through a GetAndTrimSearchResults call.
This function can be used to check whether there is any work to be done on the gatherer.
```

<a id="sym-1174750"></a>

## FAssetDataGatherer::HasSerializedDiscoveryCache

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 260 · prototype

```
bool FAssetDataGatherer::HasSerializedDiscoveryCache() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174640)

Комментарий исходника

```
Returns true if the asset registry has written out the discovery cache after discovery has completed. 
This function will return false if discovery is not yet complete, discovery caching isn't supported by the current platform 
or cache writing has been disabled such as when using -NoAssetRegistryCacheWrite.
```

<a id="sym-1174751"></a>

## FAssetDataGatherer::SetInitialPluginsLoaded

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 265 · prototype

```
void FAssetDataGatherer::SetInitialPluginsLoaded()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174641)

Комментарий исходника

```
Set after initial plugins have loaded and we should not retry failed loads with missing custom versions.
```

<a id="sym-1174752"></a>

## FAssetDataGatherer::IsGatheringDependencies

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 267 · prototype

```
bool FAssetDataGatherer::IsGatheringDependencies() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174642)

Комментарий исходника

```
Report whether the gatherer is configured to load depends data in addition to asset data.
```

<a id="sym-1174753"></a>

## FAssetDataGatherer::IsCacheReadEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 269 · prototype

```
bool FAssetDataGatherer::IsCacheReadEnabled() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174643)

Комментарий исходника

```
Return whether the current process enables reading AssetDataGatherer cache files.
```

<a id="sym-1174754"></a>

## FAssetDataGatherer::IsCacheWriteEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 271 · prototype

```
bool FAssetDataGatherer::IsCacheWriteEnabled() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174644)

Комментарий исходника

```
Return whether the current process enables writing AssetDataGatherer cache files.
```

<a id="sym-1174755"></a>

## FAssetDataGatherer::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 273 · prototype

```
SIZE_T FAssetDataGatherer::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174659)

Комментарий исходника

```
Return the memory used by the gatherer. Used for performance metrics.
```

<a id="sym-1174756"></a>

## FAssetDataGatherer::AddMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 279 · prototype

```
void FAssetDataGatherer::AddMountPoint(FStringView LocalPath,FStringView LongPackageName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174662)

Комментарий исходника

```
Add a mountpoint to the gatherer after it has been registered with FPackageName .
```

<a id="sym-1174757"></a>

## FAssetDataGatherer::RemoveMountPoint

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 281 · prototype

```
void FAssetDataGatherer::RemoveMountPoint(FStringView LocalPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174663)

Комментарий исходника

```
Remove a previously added mountpoint.
```

<a id="sym-1174758"></a>

## FAssetDataGatherer::AddRequiredMountPoints

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 283 · prototype

```
void FAssetDataGatherer::AddRequiredMountPoints(TArrayView<FString> LocalPaths)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174664)

Комментарий исходника

```
Add MountPoints in LocalPaths to the gatherer.
```

<a id="sym-1174759"></a>

## FAssetDataGatherer::OnDirectoryCreated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 289 · prototype

```
void FAssetDataGatherer::OnDirectoryCreated(FStringView LocalPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174665)

Комментарий исходника

```
Called from DirectoryWatcher. Update the directory for reporting in future search results.
```

<a id="sym-1174760"></a>

## FAssetDataGatherer::OnFilesCreated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 291 · prototype

```
void FAssetDataGatherer::OnFilesCreated(TConstArrayView<FString> LocalPaths)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174666)

Комментарий исходника

```
Called from DirectoryWatcher. Update the files for reporting in future search results.
```

<a id="sym-1174761"></a>

## FAssetDataGatherer::PrioritizeSearchPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 293 · prototype

```
void FAssetDataGatherer::PrioritizeSearchPath(const FString & PathToPrioritize)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174667)

Комментарий исходника

```
Mark a file or directory to be scanned before unprioritized assets.
```

<a id="sym-1174762"></a>

## FAssetDataGatherer::SetIsOnAllowList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 303 · prototype

```
void FAssetDataGatherer::SetIsOnAllowList(FStringView LocalPath,bool bIsAllowed)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174670)

Комментарий исходника

```
Mark whether a given path is in the scanning allow list.

By default no paths are scanned; adding a path to the allow list causes it and its subdirectories to be scanned.
Note that the deny list (InLongPackageNameDenyList) overrides the allow list.
Allow list settings are recursive. Attempting to mark a path as allowed if a parent path is on the allow list
will have no effect. This means the scenario ((1) add allow list A (2) add allow list A/Child (3) remove allow
list A) will therefore not result in A/Child being allowed.
```

<a id="sym-1174763"></a>

## FAssetDataGatherer::IsOnAllowList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 305 · prototype

```
bool FAssetDataGatherer::IsOnAllowList(FStringView LocalPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174671)

Комментарий исходника

```
Report whether the path is in the allow list. Only paths in AllowList AND not in DenyList will be scanned.
```

<a id="sym-1174764"></a>

## FAssetDataGatherer::IsOnDenyList

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 307 · prototype

```
bool FAssetDataGatherer::IsOnDenyList(FStringView LocalPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174672)

Комментарий исходника

```
Report whether the path is in the deny list. Paths in DenyList are not scanned.
```

<a id="sym-1174765"></a>

## FAssetDataGatherer::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 309 · prototype

```
bool FAssetDataGatherer::IsMonitored(FStringView LocalPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174673)

Комментарий исходника

```
Report whether the path is both in the allow list and not in the deny list.
```

<a id="sym-1174766"></a>

## FAssetDataGatherer::IsVerseFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 312 · prototype

```
bool FAssetDataGatherer::IsVerseFile(FStringView FilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174674)

Комментарий исходника

```
Determine, based on the file extension, if the given file path is a Verse file
```

<a id="sym-1174767"></a>

## FAssetDataGatherer::GetVerseFileExtensions

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 314 · prototype

```
TConstArrayView<const TCHAR * > FAssetDataGatherer::GetVerseFileExtensions()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174675)

Комментарий исходника

```
Return the list of extensions that indicate verse files.
```

<a id="sym-1174768"></a>

## FAssetDataGatherer::ReadAssetFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 325 · prototype

```
bool FAssetDataGatherer::ReadAssetFile(FPackageReader & PackageReader,TArray<FAssetData * > & AssetDataList,FPackageDependencyData & DependencyData,TArray<FString> & CookedPackagesToLoadUponDiscovery,FPackageReader::EReadOptions Options)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174627)

Комментарий исходника

```
Reads FAssetData information out of a previously initialized package reader

@param PackageReader the previously opened package reader
@param AssetDataList the FAssetData for every asset found in the file
@param DependencyData the FPackageDependencyData for every asset found in the file
@param CookedPackagesToLoadUponDiscovery the list of cooked packages to be loaded if any
@param Options Which bits of data to read
```

<a id="sym-1174769"></a>

## FAssetDataGatherer::PauseProcessing

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 332 · function

```
void FAssetDataGatherer::PauseProcessing()
```

Передаёт управление IsProcessingPaused.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 332–332

```
332 Вызывает IsProcessingPaused.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1174770"></a>

## FAssetDataGatherer::ResumeProcessing

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 333 · function

```
void FAssetDataGatherer::ResumeProcessing()
```

Передаёт управление IsProcessingPaused.fetch_sub с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 333–333

```
333 Вызывает IsProcessingPaused.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1174771"></a>

## FAssetDataGatherer::IsProcessingPauseRequested

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 334 · function

```
bool FAssetDataGatherer::IsProcessingPauseRequested() const
```

AST · строки 334–334

```
334 Возвращает IsProcessingPaused.load(std::memory_order_relaxed) != 0
```

<a id="sym-1174772"></a>

## FAssetDataGatherer::SetGatherOnGameThreadOnly

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 336 · prototype

```
void FAssetDataGatherer::SetGatherOnGameThreadOnly(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174803)

<a id="sym-1174773"></a>

## FAssetDataGatherer::IsGatherOnGameThreadOnly

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 337 · prototype

```
bool FAssetDataGatherer::IsGatherOnGameThreadOnly() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174804)

<a id="sym-1174774"></a>

## FAssetDataGatherer::SetIsAdditionalMountSearchInProgress

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 342 · prototype

```
void FAssetDataGatherer::SetIsAdditionalMountSearchInProgress(bool bIsInProgress)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174805)

Комментарий исходника

```
Mark that the gatherer is in the process of handling an additional search.
```

<a id="sym-1174775"></a>

## FAssetDataGatherer::InnerTickLoop

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 356 · prototype

```
ETickResult FAssetDataGatherer::InnerTickLoop(bool bInSynchronousTick,bool bContributeToCacheSave,double EndTimeSeconds,bool * bShouldRequestAssetRegistryTick=nullptr)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174612)

Комментарий исходника

```
Helper function to run the tick in a loop-within-a-loop to minimize critical section entry, and to move expensive
operations out of the critical section
```

<a id="sym-1174776"></a>

## FAssetDataGatherer::TickInternal

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 361 · prototype

```
ETickResult FAssetDataGatherer::TickInternal(double & TickStartTime,bool bPollDiscovery,bool * bShouldRequestAssetRegistryTick=nullptr)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174624)

Комментарий исходника

```
Tick function to pump scanning and push results into the search results structure. May be called from devoted
thread or inline from synchronous functions on other threads.
```

<a id="sym-1174777"></a>

## FAssetDataGatherer::TryTickOnBackgroundThread

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 366 · prototype

```
UE::AssetRegistry::Impl::EGatherStatus FAssetDataGatherer::TryTickOnBackgroundThread()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174614)

Комментарий исходника

```
Conditionally Ticks the AssetRegistry from the background thread returning the result of gathering. Return the new status of the
AssetRegistry's gather. If the background thread should not currently perfom ticking, EGatherStatus::Complete is returned.
```

<a id="sym-1174778"></a>

## FAssetDataGatherer::ShouldBackgroundGatherThreadPauseGathering

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 369 · prototype

```
bool FAssetDataGatherer::ShouldBackgroundGatherThreadPauseGathering(bool & bOutGathererIsIdle)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174613)

Комментарий исходника

```
Called outside the TickLock or ResultLock; it takes the ResultLock internally.
```

<a id="sym-1174779"></a>

## FAssetDataGatherer::IngestDiscoveryResults

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 372 · prototype

```
void FAssetDataGatherer::IngestDiscoveryResults()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174625)

Комментарий исходника

```
Add any new package files from the background directory scan to our work list *
```

<a id="sym-1174780"></a>

## FAssetDataGatherer::OnFileCreated

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 375 · prototype

```
void FAssetDataGatherer::OnFileCreated(FStringView LocalPath)
```

Комментарий исходника

```
Helper for OnFilesCreated. Update the file for reporting in future search results.
```

<a id="sym-1174781"></a>

## FAssetDataGatherer::SetDirectoryProperties

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 382 · prototype

```
void FAssetDataGatherer::SetDirectoryProperties(FStringView LocalPath,const UE::AssetDataGather::Private::FSetPathProperties & Properties)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174668)

Комментарий исходника

```
Set a selection of directory-scanning properties on a given LocalPath.
This function is used when multiple properties need to be set on the path and we want to avoid redundant
tree-traversal costs.
```

<a id="sym-1174782"></a>

## FAssetDataGatherer::WaitOnPathsInternal

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 388 · prototype

```
void FAssetDataGatherer::WaitOnPathsInternal(TArrayView<UE::AssetDataGather::Private::FPathExistence> QueryPaths)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174637)

Комментарий исходника

```
Wait for all monitored assets under the given path to be added to search results.
Returns immediately if the given path are not monitored.
```

<a id="sym-1174783"></a>

## FAssetDataGatherer::SortPathsByPriority

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 391 · prototype

```
void FAssetDataGatherer::SortPathsByPriority(TArrayView<UE::AssetDataGather::Private::FPathExistence> QueryPaths,UE::AssetDataGather::Private::EPriority Priority,int32 & OutNumPaths)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174669)

Комментарий исходника

```
Sort the pending list of filepaths so that assets under the given directory/filename are processed first.
```

<a id="sym-1174784"></a>

## FAssetDataGatherer::ReadAssetFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 405 · prototype

```
bool FAssetDataGatherer::ReadAssetFile(const FString & AssetLongPackageName,const FString & AssetFilename,TArray<FAssetData * > & AssetDataList,FPackageDependencyData & DependencyData,TArray<FString> & CookedPackagesToLoadUponDiscovery,bool & OutCanRetry) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174626)

Комментарий исходника

```
Reads FAssetData information out of a file

@param AssetLongPackageName the package name of the file to read
@param AssetFilename the local path of the file to read
@param AssetDataList the FAssetData for every asset found in the file
@param DependencyData the FPackageDependencyData for every asset found in the file
@param CookedPackagesToLoadUponDiscovery the list of cooked packages to be loaded if any
@param OutCanRetry Set to true if this file failed to load, but might be loadable later (due to missing modules)

@return true if the file was successfully read
```

<a id="sym-1174785"></a>

## FAssetDataGatherer::ConsumeCacheFiles

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 410 · prototype

```
void FAssetDataGatherer::ConsumeCacheFiles(TArray<UE::AssetDataGather::Private::FCachePayload> Payloads)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174645)

Комментарий исходника

```
Add the given AssetDatas into DiskCachedAssetDataMap and DiskCachedAssetBlocks.
```

<a id="sym-1174786"></a>

## FAssetDataGatherer::TryReserveSaveCache

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 415 · prototype

```
void FAssetDataGatherer::TryReserveSaveCache(bool & bOutShouldSave,TArray<TPair<FName,FDiskCachedAssetData * >> & AssetsToSave)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174647)

Комментарий исходника

```
If a cache save has been triggered, get the cache filename and pointers to all elements that
should be saved, for later saving outside of the critical section.
```

<a id="sym-1174787"></a>

## FAssetDataGatherer::TrySaveCacheFile

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 421 · prototype

```
bool FAssetDataGatherer::TrySaveCacheFile(const TArray<TPair<FName,FDiskCachedAssetData * >> & AssetsToSave,bool bRequestSaveOnFailure=false)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174615)

Комментарий исходника

```
Tries to save the cache file for the assetdatas read from package headers, possibly sharded into multiple files. 
If the save fails, bRequestSaveOnFailure specifies whether a save will be requested again to be handled in a future gatherer tick.
Returns whether the save was successful or not.
```

<a id="sym-1174788"></a>

## FAssetDataGatherer::SaveCacheFileInternal

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 428 · prototype

```
int64 FAssetDataGatherer::SaveCacheFileInternal(const FString & CacheFilename,const TArray<TPair<FName,FDiskCachedAssetData * >> & AssetsToSave)
```

Комментарий исходника

```
If the CacheFilename/AssetsToSave are non empty, save the cache file. 
This function reads the read-only-after-creation data from each FDiskCachedAssetData*, but otherwise does not use
data from this Gatherer and so can be run outside any critical section.
Returns the size of the saved file, or 0 if nothing was saved for any reason.
```

<a id="sym-1174789"></a>

## FAssetDataGatherer::GetCacheAssetsToSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 434 · prototype

```
void FAssetDataGatherer::GetCacheAssetsToSave(TArray<TPair<FName,FDiskCachedAssetData * >> & OutAssetsToSave)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174648)

Комментарий исходника

```
Get the list of FDiskCachedAssetData* for saving into the cache.
Includes both assets that were loaded in the gatherer and assets which were loaded from the cache and have not been pruned.
```

<a id="sym-1174790"></a>

## FAssetDataGatherer::AddToCache

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 437 · prototype

```
void FAssetDataGatherer::AddToCache(FName PackageName,FDiskCachedAssetData * DiskCachedAssetData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174629)

Комментарий исходника

```
Adds the given pair into NewCachedAssetDataMap. Detects collisions for multiple files with the same PackageName
```

<a id="sym-1174791"></a>

## FAssetDataGatherer::SetIsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 443 · prototype

```
void FAssetDataGatherer::SetIsIdle(bool IsIdle)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174676)

Комментарий исходника

```
Mark that the gatherer has become idle or has become active. Called from tick function and configuration functions
when they note a possible state change. Caller is responsible for holding the ResultsLock.
```

<a id="sym-1174792"></a>

## FAssetDataGatherer::SetIsIdle

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 444 · prototype

```
void FAssetDataGatherer::SetIsIdle(bool IsIdle,double & TickStartTime)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174677)

<a id="sym-1174793"></a>

## FAssetDataGatherer::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 447 · prototype

```
void FAssetDataGatherer::Shrink()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174661)

Комментарий исходника

```
Minimize memory usage in the buffers used during gathering.
```

<a id="sym-1174794"></a>

## FAssetDataGatherer::FScopedGatheringPause::FScopedGatheringPause

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 452 · prototype

```
FAssetDataGatherer::FScopedGatheringPause::FScopedGatheringPause(const FAssetDataGatherer & InOwner)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174617)

<a id="sym-1174795"></a>

## FAssetDataGatherer::FScopedGatheringPause::~FScopedGatheringPause

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 453 · prototype

```
FAssetDataGatherer::FScopedGatheringPause::~FScopedGatheringPause()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174618)

<a id="sym-1174796"></a>

## FAssetDataGatherer::NormalizeLocalPath

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 458 · prototype

```
FString FAssetDataGatherer::NormalizeLocalPath(FStringView LocalPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174678)

Комментарий исходника

```
Convert the LocalPath into our normalized version.
```

<a id="sym-1174797"></a>

## FAssetDataGatherer::NormalizeLongPackageName

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 460 · prototype

```
FStringView FAssetDataGatherer::NormalizeLongPackageName(FStringView LongPackageName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174679)

Комментарий исходника

```
Convert the LongPackageName into our normalized version.
```

<a id="sym-1174798"></a>

## FAssetDataGatherer::IsCacheSaveRequested

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 628 · function

```
bool FAssetDataGatherer::IsCacheSaveRequested(double * OutSaveRequestTime) const
```

AST · строки 628–636

```
630 Объявляет — double LocalSaveAsyncCacheStartTime = DelayedSaveAsyncCacheStartTime.load(std::memory_order_relaxed);
631 Если (OutSaveRequestTime)
633   Записывает в *OutSaveRequestTime значение LocalSaveAsyncCacheStartTime
635 Возвращает LocalSaveAsyncCacheStartTime != 0.0
```

<a id="sym-1174799"></a>

## FAssetDataGatherer::RequestAsyncCacheSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 638 · function

```
void FAssetDataGatherer::RequestAsyncCacheSave()
```

Передаёт управление DelayedSaveAsyncCacheStartTime.store с аргументами -UE_DOUBLE_BIG_NUMBER, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 638–641

```
640 Вызывает DelayedSaveAsyncCacheStartTime.store(-UE_DOUBLE_BIG_NUMBER, std::memory_order_relaxed)
```

<a id="sym-1174800"></a>

## FAssetDataGatherer::RequestDelayedAsyncCacheSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 643 · function

```
void FAssetDataGatherer::RequestDelayedAsyncCacheSave()
```

AST · строки 643–649

```
645 Если (DelayedSaveAsyncCacheStartTime.load(std::memory_order_relaxed) == 0.0)
647   Вызывает DelayedSaveAsyncCacheStartTime.store(FPlatformTime::Seconds(), std::memory_order_relaxed)
```

<a id="sym-1174801"></a>

## FAssetDataGatherer::ClearRequestAsyncCacheSave

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 651 · function

```
void FAssetDataGatherer::ClearRequestAsyncCacheSave()
```

Передаёт управление DelayedSaveAsyncCacheStartTime.store с аргументами 0.0, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 651–654

```
653 Вызывает DelayedSaveAsyncCacheStartTime.store(0.0, std::memory_order_relaxed)
```

<a id="sym-1174802"></a>

## FAssetDataGatherer::GetGatheredResultsEvent

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 656 · function

```
FGatheredResultsEvent & FAssetDataGatherer::GetGatheredResultsEvent()
```

Границы Ctags · строки 656–659

```
658 Возвращает GatheredResultsEvent
```

<a id="sym-1174803"></a>

## FAssetDataGatherer::SetGatherOnGameThreadOnly

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 661 · function

```
void FAssetDataGatherer::SetGatherOnGameThreadOnly(bool bValue)
```

Передаёт управление bGatherOnGameThreadOnly.store с аргументами bValue, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 661–664

```
663 Вызывает bGatherOnGameThreadOnly.store(bValue, std::memory_order_relaxed)
```

<a id="sym-1174804"></a>

## FAssetDataGatherer::IsGatherOnGameThreadOnly

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 666 · function

```
bool FAssetDataGatherer::IsGatherOnGameThreadOnly() const
```

Возвращает результат bGatherOnGameThreadOnly.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает bGatherOnGameThreadOnly.load(std::memory_order_relaxed)
```

<a id="sym-1174805"></a>

## FAssetDataGatherer::SetIsAdditionalMountSearchInProgress

Source/Runtime/AssetRegistry/Private/AssetDataGatherer.h, строка 671 · function

```
void FAssetDataGatherer::SetIsAdditionalMountSearchInProgress(bool bIsInProgress)
```

Передаёт управление bIsAdditionalMountSearchInProgress.store с аргументами bIsInProgress, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает bIsAdditionalMountSearchInProgress.store(bIsInProgress, std::memory_order_relaxed)
```

<a id="sym-1174806"></a>

## operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 22 · function

```
FArchive & operator <<(FArchive & Ar,FFileJournalFileHandle & H)
```

Границы Ctags · строки 22–26

```
24 Вызывает Ar.Serialize(H.Bytes, sizeof(H.Bytes))
25 Возвращает Ar
```

<a id="sym-1174807"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::GetCacheFileName

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 36 · function

```
FString UE::AssetDataGather::Private::FAssetDataDiscoveryCache::GetCacheFileName() const
```

AST · строки 36–40

```
38 Возвращает FPaths::Combine(GGatherSettings.GetAssetRegistryCacheRootFolder(), TEXT("CachedAssetRegistryDiscovery.bin"))
```

<a id="sym-1174808"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::LoadAndUpdateCache

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 42 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::LoadAndUpdateCache()
```

AST · строки 42–248

```
44 Если (bInitialized)
46   Завершает вызов без значения
48 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AssetDataGatherLoadDiscoveryCache)
49 Записывает в bInitialized значение true
51 Записывает в WriteEnabled значение GGatherSettings.IsDiscoveryCacheWriteEnabled()
52 Вызывает CachedVolumes.Empty()
53 Если (!GGatherSettings.IsDiscoveryCacheReadEnabled() && WriteEnabled == EFeatureEnabled::Never)
55   Завершает вызов без значения
58 Объявляет — FString TestError;
59 Объявляет — FFileJournalId TestJournalId;
60 Объявляет — FFileJournalEntryHandle TestLatestJournalEntry;
61 Объявляет — FString ProjectDir = FPaths::ProjectDir();
62 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
63 Объявляет — FString TestVolumeName = PlatformFile.FileJournalGetVolumeName(ProjectDir);
64 Объявляет — EFileJournalResult TestResult = PlatformFile.FileJournalGetLatestEntry(*TestVolumeName, TestJournalId, TestLatestJournalEntry, &TestError);
66 Объявляет — bool bPlatformSupported = TestResult == EFileJournalResult::Success;
68 Если (bPlatformSupported)
72   Объявляет — FFileJournalData TestData = PlatformFile.FileJournalGetFileData(*FPaths::ConvertRelativePathToFull(ProjectDir), &TestError);
73   Если (!TestData.bIsValid)
75     Записывает в bPlatformSupported значение false
77     Объявляет — UE::Telemetry::AssetRegistry::FFileJournalErrorTelemetry Telemetry;
78     Записывает в Telemetry.Directory значение FPaths::ConvertRelativePathToFull(ProjectDir)
79     Записывает в Telemetry.ErrorString значение TestError
80     Вызывает FTelemetryRouter::Get().ProvideTelemetry(Telemetry)
84 Объявляет — bool bInvalidateEnabled = GGatherSettings.IsDiscoveryCacheInvalidateEnabled();
85 Объявляет — bool bReadEnabled = GGatherSettings.IsDiscoveryCacheReadEnabled() && (bPlatformSupported || !bInvalidateEnabled);
87 Если (WriteEnabled == EFeatureEnabled::IfPlatformSupported && !bPlatformSupported)
89   Записывает в WriteEnabled значение EFeatureEnabled::Never
92 Если ((!bReadEnabled && GGatherSettings.IsDiscoveryCacheReadEnabled()) || (WriteEnabled == EFeatureEnabled::Never && GGatherSettings.IsDiscoveryCacheWriteEnabled() != EFeatureEnabled::Never))
95   Объявляет — const TCHAR* MissingOperation = (!bReadEnabled && WriteEnabled == EFeatureEnabled::Never) ? TEXT("read or written") : (!bReadEnabled ? TEXT("read") : TEXT("written"));
97   Вызывает UE_LOGF(LogAssetRegistry, Display, "PlatformFileJournal is not available on volume '%ls' of project directory '%ls', so AssetDiscovery cache will not be %ls. Unavailability reason:\n\t%ls", *TestVolumeName, *FPaths::ConvertRelativePathToFull(ProjectDir), MissingOperation, *TestError)
101   Объявляет — UE::Telemetry::AssetRegistry::FFileJournalErrorTelemetry Telemetry;
102   Записывает в Telemetry.Directory значение FPaths::ConvertRelativePathToFull(ProjectDir)
103   Записывает в Telemetry.ErrorString значение TestError
104   Вызывает FTelemetryRouter::Get().ProvideTelemetry(Telemetry)
107 Если (!bReadEnabled)
109   Завершает вызов без значения
112 Объявляет — bool bReadSucceeded = TryReadCacheFile();
113 Если (!bReadSucceeded)
115   Завершает вызов без значения
118 Если (!bInvalidateEnabled)
120   Завершает вызов без значения
123 Объявляет — bool bReportCacheErrorDiagnostics = false;
124 Перебор — for (TPair<FString, FCachedVolumeInfo>& VolumePair : CachedVolumes)
126   Объявляет — FString& VolumeName = VolumePair.Key;
127   Объявляет — FCachedVolumeInfo& VolumeInfo = VolumePair.Value;
129   Объявляет — TMap<FFileJournalFileHandle, FString> KnownDirectories;
130   Объявляет — TSet<FString> ModifiedDirectories;
131   Цикл — for (TMap<FString, FCachedDirScanDir>::TIterator DirIter(VolumeInfo.Dirs); DirIter; ++DirIter)
133     Объявляет — FString& DirName = DirIter->Key;
134     Объявляет — FCachedDirScanDir& DirData = DirIter->Value;
137     Если (DirData.bCacheValid)
139       Если (DirData.JournalHandle != FileJournalFileHandleInvalid)
141         Вызывает KnownDirectories.Add(DirData.JournalHandle, DirName)
143       Иначе
148         Записывает в DirData.bCacheValid значение false
153   Объявляет — EFileJournalResult ReadModifiedResult = EFileJournalResult::Success;
154   Объявляет — bool bReadModifiedSucceeded = false;
155   Если (!VolumeInfo.bJournalAvailable)
157     Вызывает UE_LOGF(LogAssetRegistry, Warning, "PlatformFileJournal is not available on volume '%ls'. AssetRegistry discovery of files on this volume will be uncached. Unavailability reason:\n\t%ls", *VolumeName, *VolumeInfo.LastError)
161     Объявляет — UE::Telemetry::AssetRegistry::FFileJournalErrorTelemetry MissingJournalTelemetry;
162     Записывает в MissingJournalTelemetry.Directory значение VolumeName
163     Записывает в MissingJournalTelemetry.ErrorString значение VolumeInfo.LastError
164     Вызывает FTelemetryRouter::Get().ProvideTelemetry(MissingJournalTelemetry)
166   Иначе
168     Объявляет — EFileJournalResult Result = PlatformFile.FileJournalReadModified(*VolumeInfo.VolumeName, VolumeInfo.JournalId, VolumeInfo.NextJournalEntryToScan, KnownDirectories, ModifiedDirectories, VolumeInfo.NextJournalEntryToScan, &VolumeInfo.LastError);
171     Выбор ветви — switch (Result)
173       Ветка EFileJournalResult::Success
174         Записывает в bReadModifiedSucceeded значение true
175         Выходит из ближайшего цикла или switch — break;
176       Ветка EFileJournalResult::JournalWrapped
178         Вызывает UE_LOGF(LogAssetRegistry, Display, "PlatformFileJournal journal has wrapped for volume '%ls'. AssetRegistry discovery of files on this volume will be uncached. Notes on wrapping:" "\r\n%ls", *VolumeName, *VolumeInfo.LastError)
182         Объявляет — UE::Telemetry::AssetRegistry::FFileJournalWrappedTelemetry WrappedJournalTelemetry;
183         Записывает в WrappedJournalTelemetry.VolumeName значение VolumeName
184         Записывает в WrappedJournalTelemetry.JournalMaximumSize значение VolumeInfo.JournalMaximumSize
185         Вызывает FTelemetryRouter::Get().ProvideTelemetry(WrappedJournalTelemetry)
186         Выходит из ближайшего цикла или switch — break;
188       Ветка default
190         Вызывает UE_LOGF(LogAssetRegistry, Warning, "PlatformFileJournal is not available for volume '%ls'. AssetRegistry discovery of files on this volume will be uncached. Unavailability reason:" "\n\t%ls", *VolumeName, *VolumeInfo.LastError)
193         Записывает в bReportCacheErrorDiagnostics значение true
195         Объявляет — UE::Telemetry::AssetRegistry::FFileJournalErrorTelemetry MissingJournalTelemetry;
196         Записывает в MissingJournalTelemetry.Directory значение VolumeName
197         Записывает в MissingJournalTelemetry.ErrorString значение VolumeInfo.LastError
198         Вызывает FTelemetryRouter::Get().ProvideTelemetry(MissingJournalTelemetry)
199         Выходит из ближайшего цикла или switch — break;
204   Если (!bReadModifiedSucceeded)
206     Записывает в VolumeInfo.JournalId значение VolumeInfo.JournalIdOnDisk
207     Записывает в VolumeInfo.NextJournalEntryToScan значение VolumeInfo.NextJournalEntryOnDisk
208     Вызывает VolumeInfo.Dirs.Empty()
210   Иначе
212     Перебор — for (const FString& ModifiedDirectory : ModifiedDirectories)
214       Объявляет — FCachedDirScanDir* DirData = VolumeInfo.Dirs.Find(ModifiedDirectory);
215       Если (DirData)
219         Записывает в DirData->bCacheValid значение false
226         Записывает в DirData->JournalHandle значение FileJournalFileHandleInvalid
232 Если (bReportCacheErrorDiagnostics)
234   Ветка препроцессора — #if WITH_EDITOR
236     Объявляет — FString CachePath = GetCacheFileName();
237     Объявляет — FStringView CacheDir, CacheFileName, CacheExtension;
238     Вызывает FPathViews::Split(CachePath, CacheDir, CacheFileName, CacheExtension)
239     Объявляет — FString NewCacheFileName = FString::Printf(TEXT("%.*s-%s.%.*s"), CacheFileName.Len(), CacheFileName.GetData(), *FDateTime::Now().ToString(), CacheExtension.Len(), CacheExtension.GetData());
240     Объявляет — FString NewCachePath = FPaths::Combine(CacheDir, NewCacheFileName);
241     Вызывает UE_LOGF(LogAssetRegistry, Warning, "Saving a copy of %ls to %ls for debug diagnostics.", *CachePath, *NewCachePath)
242     Если (!IFileManager::Get().Move(*NewCachePath, *CachePath, true /*Replace*/, true /*EvenIfReadOnly*/))
244       Вызывает UE_LOGF(LogAssetRegistry, Warning, "Failed creating a copy of %ls at %ls", *CachePath, *NewCachePath)
```

<a id="sym-1174809"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SaveCache

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 250 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SaveCache()
```

AST · строки 250–276

```
252 Если (WriteEnabled == EFeatureEnabled::Never)
254   Завершает вызов без значения
257 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AssetDataGatherSaveDiscoveryCache)
258 Перебор — for (TPair<FString, FCachedVolumeInfo>& VolumePair : CachedVolumes)
260   Вызывает VolumePair.Value.PreSave()
263 Объявляет — FString Filename = GetCacheFileName();
265 Объявляет — FLargeMemoryWriter Writer;
266 Вызывает SerializeWriteCacheFile(Writer)
267 Объявляет — FCompressedBuffer Compressed = FCompressedBuffer::Compress(FSharedBuffer::MakeView(Writer.GetView()));
269 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*Filename));
270 Если (!Ar)
272   Вызывает UE_LOGF(LogAssetRegistry, Warning, "Could not write to DiscoveryCacheFile %ls.", *Filename)
273   Завершает вызов без значения
275 Вызывает Compressed.Save(*Ar)
```

<a id="sym-1174810"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::TryReadCacheFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 278 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscoveryCache::TryReadCacheFile()
```

AST · строки 278–350

```
280 Объявляет — FSharedBuffer RawBuffer;
281 Объявляет — bool bCacheValid = true;
282 Объявляет — bool bCacheCorrupt = false;
283 Объявляет — bool bCacheVersionMismatch = false;
284 Объявляет — FString Filename = GetCacheFileName();
286 Объявляет — TUniquePtr<FArchive> CompressedFileArchive(IFileManager::Get().CreateFileReader(*Filename));
287 Если (!CompressedFileArchive || CompressedFileArchive->TotalSize() == 0)
289   Записывает в bCacheValid значение false
291 Иначе
293   Объявляет — FCompressedBufferReader CompressedBuffer(*CompressedFileArchive);
294   Если (CompressedBuffer.GetRawSize() == 0)
296     Записывает в bCacheValid значение false
297     Записывает в bCacheCorrupt значение true
299   Иначе
301     Записывает в RawBuffer значение CompressedBuffer.Decompress()
302     Если (RawBuffer.GetSize() != CompressedBuffer.GetRawSize())
304       Записывает в bCacheValid значение false
305       Записывает в bCacheCorrupt значение true
310 Если (bCacheValid)
312   Объявляет — FMemoryReaderView Ar(RawBuffer.GetView());
313   Вызывает SerializeReadCacheFile(Ar, bCacheVersionMismatch)
314   Если (Ar.IsError())
316     Записывает в bCacheValid значение false
317     Записывает в bCacheCorrupt значение true
321 Если (!bCacheValid)
323   Если (bCacheVersionMismatch)
325     Вызывает UE_LOGF(LogAssetRegistry, Display, "Version mismatch for AssetDiscovery cache %ls. AssetRegistry discovery of files will be uncached.", *Filename)
329   Иначе
329     Если (bCacheCorrupt)
331       Вызывает UE_LOGF(LogAssetRegistry, Warning, "Corrupt AssetDiscovery cache %ls. AssetRegistry discovery of files will be uncached.", *Filename)
335     Иначе
337       Вызывает UE_LOGF(LogAssetRegistry, Display, "No AssetDiscovery cache present at %ls. AssetRegistry discovery of files will be uncached.", *Filename)
341   Вызывает CachedVolumes.Empty()
342   Возвращает false
345 Перебор — for (TPair<FString, FCachedVolumeInfo>& Pair : CachedVolumes)
347   Вызывает Pair.Value.InitializePlatformData()
349 Возвращает true
```

<a id="sym-1174811"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SerializeReadCacheFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 352 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SerializeReadCacheFile(FArchive & Ar,bool & bOutCacheVersionMismatch)
```

AST · строки 352–365

```
354 Объявляет — FGuid Version;
355 Операция — Ar << Version
356 Записывает в bOutCacheVersionMismatch значение Version != AssetDataGathererConstants::DiscoveryCacheVersion
357 Если (bOutCacheVersionMismatch)
359   Вызывает Ar.SetError()
360   Завершает вызов без значения
363 Вызывает CachedVolumes.Empty()
364 Операция — Ar << CachedVolumes
```

<a id="sym-1174812"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SerializeWriteCacheFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 367 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SerializeWriteCacheFile(FArchive & Ar)
```

AST · строки 367–372

```
369 Объявляет — FGuid Version = AssetDataGathererConstants::DiscoveryCacheVersion;
370 Операция — Ar << Version
371 Операция — Ar << CachedVolumes
```

<a id="sym-1174813"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::Shutdown

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 374 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::Shutdown()
```

AST · строки 374–389

```
376 Записывает в WriteEnabled значение EFeatureEnabled::Never
378 Вызывает CachedVolumes.Empty()
379 Цикл с условием — while (!ScanQueueDirFullDatas.IsEmpty())
381   Объявляет — TPair<FString, FCachedDirScanDir> Pair;
382   Вызывает ScanQueueDirFullDatas.Dequeue(Pair)
384 Цикл с условием — while (!ScanQueueDirHandles.IsEmpty())
386   Объявляет — FDiscoveredSubDirData SubDirData;
387   Вызывает ScanQueueDirHandles.Dequeue(SubDirData)
```

<a id="sym-1174814"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddVolume

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 391 · function

```
FCachedVolumeInfo & UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddVolume(FStringView PathOrVolumeName)
```

Границы Ctags · строки 391–404

```
393 Объявляет — FStringView VolumeNameView;
394 Объявляет — FStringView Remainder;
395 Вызывает FPathViews::SplitVolumeSpecifier(PathOrVolumeName, VolumeNameView, Remainder)
396 Объявляет — FString VolumeName(VolumeNameView);
397 Если (VolumeName.IsEmpty())
399   Записывает в VolumeName значение GEmptyVolumeName
401 Объявляет — FCachedVolumeInfo& Volume = CachedVolumes.FindOrAdd(VolumeName);
402 Вызывает Volume.ConditionalConstruct(VolumeName)
403 Возвращает Volume
```

<a id="sym-1174815"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 406 · function

```
FCachedDirScanDir & UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddDir(FStringView Path,FCachedVolumeInfo ** OutVolume)
```

Границы Ctags · строки 406–414

```
408 Объявляет — FCachedVolumeInfo& Volume = FindOrAddVolume(Path);
409 Если (OutVolume)
411   Записывает в *OutVolume значение &Volume
413 Возвращает Volume.FindOrAddDir(Path)
```

<a id="sym-1174816"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::RemoveDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 416 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::RemoveDir(FStringView Path)
```

AST · строки 416–428

```
418 Объявляет — FStringView VolumeNameView;
419 Объявляет — FStringView Remainder;
420 Вызывает FPathViews::SplitVolumeSpecifier(Path, VolumeNameView, Remainder)
421 Объявляет — FString VolumeName(VolumeNameView);
422 Объявляет — FCachedVolumeInfo* Info = CachedVolumes.Find(VolumeName);
423 Если (!Info)
425   Завершает вызов без значения
427 Вызывает Info->RemoveDirs({ FString(Path) })
```

<a id="sym-1174817"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindVolume

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 430 · function

```
FCachedVolumeInfo * UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindVolume(FStringView PathOrVolumeName)
```

AST · строки 430–438

```
432 Объявляет — FStringView VolumeNameView;
433 Объявляет — FStringView Remainder;
434 Вызывает FPathViews::SplitVolumeSpecifier(PathOrVolumeName, VolumeNameView, Remainder)
435 Объявляет — FString VolumeName(VolumeNameView);
437 Возвращает CachedVolumes.Find(VolumeName)
```

<a id="sym-1174818"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 440 · function

```
FCachedDirScanDir * UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindDir(FStringView Path,FCachedVolumeInfo ** OutVolume)
```

AST · строки 440–452

```
442 Объявляет — FCachedVolumeInfo* Volume = FindVolume(Path);
443 Если (OutVolume)
445   Записывает в *OutVolume значение Volume
447 Если (!Volume)
449   Возвращает nullptr
451 Возвращает Volume->FindDir(Path)
```

<a id="sym-1174819"></a>

## UE::AssetDataGather::Private::FindOrAddIsReparsePointRecursive

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 454 · function

```
bool UE::AssetDataGather::Private::FindOrAddIsReparsePointRecursive(FStringView DirName,FCachedVolumeInfo & Volume,bool & bOutAdded)
```

AST · строки 454–496

```
456 Записывает в bOutAdded значение false
457 Если (DirName.IsEmpty())
459   Возвращает false
464 Объявляет — FCachedDirScanDir* Existing = &Volume.FindOrAddDir(DirName, bOutAdded);
466 Если (!Existing->bIsInsideReparsePoint.IsSet())
471   Если (!Existing->bIsReparsePoint.IsSet())
473     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
474     Записывает в Existing->bIsReparsePoint значение PlatformFile.IsSymlink(DirName.GetData()) == ESymlinkResult::Symlink
478   Если (Existing->bIsReparsePoint.GetValue())
480     Записывает в Existing->bIsInsideReparsePoint значение true
481     Возвращает true
484   Объявляет — bool bAddedDuringRecursion = false;
485   Объявляет — bool bIsInsideReparsePoint = FindOrAddIsReparsePointRecursive(FPaths::GetPath(DirName.GetData()), Volume, bAddedDuringRecursion);
487   Если (bAddedDuringRecursion)
489     Записывает в bOutAdded значение true
490     Записывает в Existing значение Volume.FindDir(DirName)
492   Записывает в Existing->bIsInsideReparsePoint значение bIsInsideReparsePoint
495 Возвращает Existing->bIsInsideReparsePoint.GetValue()
```

<a id="sym-1174820"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddIsReparsePoint

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 498 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddIsReparsePoint(FStringView DirName,FCachedVolumeInfo & Volume)
```

AST · строки 498–502

```
500 Объявляет — bool bOutAdded = false;
501 Возвращает FindOrAddIsReparsePointRecursive(DirName, Volume, bOutAdded)
```

<a id="sym-1174821"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueConsume

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 504 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueConsume()
```

AST · строки 504–578

```
506 Если (WriteEnabled == EFeatureEnabled::Never)
508   Завершает вызов без значения
510 Объявляет — FDiscoveredSubDirData SubDirData;
511 Цикл с условием — while (ScanQueueDirHandles.Dequeue(SubDirData))
513   Объявляет — FString& DirName = SubDirData.DirNameAbsPath;
514   Объявляет — FCachedVolumeInfo& Volume = FindOrAddVolume(DirName);
515   Если (!Volume.bJournalAvailable && WriteEnabled != EFeatureEnabled::Always)
517     Переходит к следующей итерации — continue;
519   Объявляет — FCachedDirScanDir& Existing = Volume.FindOrAddDir(DirName);
520   Записывает в Existing.JournalHandle значение MoveTemp(SubDirData.JournalHandle)
521   Записывает в Existing.bIsReparsePoint значение SubDirData.bIsReparsePoint
524 Объявляет — TPair<FString, FCachedDirScanDir> ScanDirPair;
525 Цикл с условием — while (ScanQueueDirFullDatas.Dequeue(ScanDirPair))
527   Объявляет — FString& DirName = ScanDirPair.Key;
528   Объявляет — FCachedDirScanDir& ScanDir = ScanDirPair.Value;
529   Объявляет — FCachedVolumeInfo& Volume = FindOrAddVolume(DirName);
530   Если (FindOrAddIsReparsePoint(DirName, Volume))
532     Переходит к следующей итерации — continue;
534   Если (!Volume.bJournalAvailable && WriteEnabled != EFeatureEnabled::Always)
536     Переходит к следующей итерации — continue;
539   Объявляет — FCachedDirScanDir& Existing = Volume.FindOrAddDir(DirName);
542   Если (!Existing.SubDirRelPaths.IsEmpty())
544     Объявляет — TSet<FString> StillExisting(ScanDir.SubDirRelPaths);
545     Перебор — for (FString& OldRelPath : Existing.SubDirRelPaths)
547       Если (!StillExisting.Contains(OldRelPath))
549         Вызывает Volume.DirsToRemove.Add(FPaths::Combine(DirName, OldRelPath))
556   Если (ScanDir.JournalHandle == FileJournalFileHandleInvalid)
558     Если (Existing.JournalHandle != FileJournalFileHandleInvalid)
560       Записывает в ScanDir.JournalHandle значение Existing.JournalHandle
562     Иначе
564       Объявляет — FFileJournalData PlatformData = FPlatformFileManager::Get().GetPlatformFile().FileJournalGetFileData(*DirName);
566       Записывает в ScanDir.JournalHandle значение PlatformData.JournalHandle
571   Записывает в ScanDir.bIsReparsePoint значение Existing.bIsReparsePoint
572   Записывает в ScanDir.bIsInsideReparsePoint значение Existing.bIsInsideReparsePoint
574   Записывает в ScanDir.bCacheValid значение ScanDir.JournalHandle != FileJournalFileHandleInvalid
576   Записывает в Existing значение MoveTemp(ScanDir)
```

<a id="sym-1174822"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueAdd

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 580 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueAdd(FString DirName,FCachedDirScanDir DirData)
```

AST · строки 580–587

```
582 Если (WriteEnabled == EFeatureEnabled::Never)
584   Завершает вызов без значения
586 Вызывает ScanQueueDirFullDatas.Enqueue(TPair<FString, FCachedDirScanDir>(MoveTemp(DirName), MoveTemp(DirData)))
```

<a id="sym-1174823"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueAdd

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 589 · function

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueAdd(FString DirName,FFileJournalFileHandle JournalHandle,bool bIsReparsePoint)
```

AST · строки 589–596

```
591 Если (WriteEnabled == EFeatureEnabled::Never)
593   Завершает вызов без значения
595 Вызывает ScanQueueDirHandles.Enqueue(FDiscoveredSubDirData{MoveTemp(DirName), MoveTemp(JournalHandle), bIsReparsePoint})
```

<a id="sym-1174824"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::ConditionalConstruct

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 598 · function

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::ConditionalConstruct(const FString & InVolumeName)
```

AST · строки 598–606

```
600 Если (!VolumeName.IsEmpty())
602   Завершает вызов без значения
604 Записывает в VolumeName значение InVolumeName
605 Вызывает InitializePlatformData()
```

<a id="sym-1174825"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::PreSave

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 608 · function

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::PreSave()
```

AST · строки 608–612

```
610 Вызывает RemoveDirs(MoveTemp(DirsToRemove))
611 Вызывает RemoveInvalidDirs()
```

<a id="sym-1174826"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::InitializePlatformData

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 614 · function

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::InitializePlatformData()
```

AST · строки 614–638

```
616 Если (VolumeName.IsEmpty() || VolumeName == GEmptyVolumeName)
618   Записывает в bJournalAvailable значение false
619   Записывает в JournalMaximumSize значение 0
620   Записывает в JournalIdOnDisk значение FileJournalIdInvalid
621   Записывает в NextJournalEntryOnDisk значение FileJournalEntryHandleInvalid
622   Записывает в JournalId значение FileJournalIdInvalid
623   Записывает в NextJournalEntryToScan значение FileJournalEntryHandleInvalid
625 Иначе
627   Объявляет — EFileJournalResult Result = FPlatformFileManager::Get().GetPlatformFile().FileJournalGetLatestEntry( *VolumeName, JournalIdOnDisk, NextJournalEntryOnDisk, &LastError);
629   Записывает в bJournalAvailable значение Result == EFileJournalResult::Success
630   Записывает в JournalMaximumSize значение bJournalAvailable ? FPlatformFileManager::Get().GetPlatformFile().FileJournalGetMaximumSize(*VolumeName) : 0
631   Если (NextJournalEntryToScan == FileJournalEntryHandleInvalid)
633     Записывает в JournalId значение JournalIdOnDisk
634     Вызывает check(!bJournalAvailable || NextJournalEntryOnDisk != FileJournalEntryHandleInvalid)
635     Записывает в NextJournalEntryToScan значение NextJournalEntryOnDisk
```

<a id="sym-1174827"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::FindOrAddDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 640 · function

```
FCachedDirScanDir & UE::AssetDataGather::Private::FCachedVolumeInfo::FindOrAddDir(FStringView InPath)
```

Границы Ctags · строки 640–644

```
642 Объявляет — bool bAdded = false;
643 Возвращает FindOrAddDir(InPath, bAdded)
```

<a id="sym-1174828"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::FindOrAddDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 646 · function

```
FCachedDirScanDir & UE::AssetDataGather::Private::FCachedVolumeInfo::FindOrAddDir(FStringView InPath,bool & bOutAdded)
```

Границы Ctags · строки 646–656

```
648 Объявляет — uint32 PathHash = GetTypeHash(InPath);
649 Объявляет — FCachedDirScanDir* ScanDir = Dirs.FindByHash(PathHash, InPath);
650 Записывает в bOutAdded значение ScanDir == nullptr
651 Если (bOutAdded)
653   Записывает в ScanDir значение &Dirs.AddByHash(PathHash, FString(InPath))
655 Возвращает *ScanDir
```

<a id="sym-1174829"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::RemoveDirs

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 658 · function

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::RemoveDirs(TArray<FString> && InPaths)
```

AST · строки 658–674

```
661 Цикл с условием — while (!InPaths.IsEmpty())
663   Объявляет — FString RemoveDir = InPaths.Pop(EAllowShrinking::No);
664   Объявляет — FCachedDirScanDir DirData;
665   Если (Dirs.RemoveAndCopyValue(RemoveDir, DirData))
667     Перебор — for (FString& RelPath : DirData.SubDirRelPaths)
669       Вызывает InPaths.Add(FPaths::Combine(RemoveDir, RelPath))
673 Вызывает InPaths.Empty()
```

<a id="sym-1174830"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::RemoveInvalidDirs

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 676 · function

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::RemoveInvalidDirs()
```

AST · строки 676–686

```
678 Цикл — for (TMap<FString, FCachedDirScanDir>::TIterator It = Dirs.CreateIterator(); It; ++It)
680   Объявляет — const FCachedDirScanDir& ScanDir = It->Value;
681   Если (!ScanDir.bCacheValid || ScanDir.JournalHandle == FileJournalFileHandleInvalid)
683     Вызывает It.RemoveCurrent()
```

<a id="sym-1174831"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::FindDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 688 · function

```
FCachedDirScanDir * UE::AssetDataGather::Private::FCachedVolumeInfo::FindDir(FStringView Path)
```

AST · строки 688–692

```
690 Объявляет — uint32 PathHash = GetTypeHash(Path);
691 Возвращает Dirs.FindByHash(PathHash, Path)
```

<a id="sym-1174832"></a>

## UE::AssetDataGather::Private::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 694 · function

```
FArchive & UE::AssetDataGather::Private::operator <<(FArchive & Ar,FCachedVolumeInfo & Data)
```

Границы Ctags · строки 694–701

```
696 Операция — Ar << Data.Dirs
697 Операция — Ar << Data.VolumeName
698 Операция — Ar << Data.JournalId
699 Операция — Ar << Data.NextJournalEntryToScan
700 Возвращает Ar
```

<a id="sym-1174833"></a>

## UE::AssetDataGather::Private::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 703 · function

```
FArchive & UE::AssetDataGather::Private::operator <<(FArchive & Ar,FCachedDirScanDir & Data)
```

Границы Ctags · строки 703–710

```
705 Операция — Ar << Data.JournalHandle
706 Операция — Ar << Data.SubDirRelPaths
707 Операция — Ar << Data.Files
708 Операция — Ar << Data.bCacheValid
709 Возвращает Ar
```

<a id="sym-1174834"></a>

## UE::AssetDataGather::Private::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.cpp, строка 712 · function

```
FArchive & UE::AssetDataGather::Private::operator <<(FArchive & Ar,FCachedDirScanFile & Data)
```

Границы Ctags · строки 712–718

```
714 Операция — Ar << Data.RelPath
715 Операция — Ar << Data.ModificationTime
716 Операция — Ar << Data.bIsReadOnly
717 Возвращает Ar
```

<a id="sym-1174835"></a>

## UE::AssetDataGather::Private::ENUM_CLASS_FLAGS

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 48 · prototype

```
UE::AssetDataGather::Private::ENUM_CLASS_FLAGS(EFeatureEnabledReadWrite)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1174836"></a>

## UE::AssetDataGather::Private::LexFromString

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 49 · prototype

```
void UE::AssetDataGather::Private::LexFromString(EFeatureEnabledReadWrite & OutValue,FStringView Text)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174361)

<a id="sym-1174837"></a>

## UE::AssetDataGather::Private::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 58 · prototype

```
FArchive & UE::AssetDataGather::Private::operator <<(FArchive & Ar,FCachedDirScanFile & Data)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174834)

<a id="sym-1174838"></a>

## UE::AssetDataGather::Private::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 79 · prototype

```
FArchive & UE::AssetDataGather::Private::operator <<(FArchive & Ar,FCachedDirScanDir & Data)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174833)

<a id="sym-1174839"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::ConditionalConstruct

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 93 · prototype

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::ConditionalConstruct(const FString & InVolumeName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174824)

<a id="sym-1174840"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::PreSave

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 94 · prototype

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::PreSave()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174825)

<a id="sym-1174841"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::InitializePlatformData

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 95 · prototype

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::InitializePlatformData()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174826)

<a id="sym-1174842"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::FindOrAddDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 98 · prototype

```
FCachedDirScanDir & UE::AssetDataGather::Private::FCachedVolumeInfo::FindOrAddDir(FStringView InPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174827)

Комментарий исходника

```
Assumes Path has already been normalized.
```

<a id="sym-1174843"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::FindOrAddDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 99 · prototype

```
FCachedDirScanDir & UE::AssetDataGather::Private::FCachedVolumeInfo::FindOrAddDir(FStringView InPath,bool & bOutAdded)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174828)

<a id="sym-1174844"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::RemoveDirs

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 100 · prototype

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::RemoveDirs(TArray<FString> && InPaths)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174829)

<a id="sym-1174845"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::RemoveInvalidDirs

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 101 · prototype

```
void UE::AssetDataGather::Private::FCachedVolumeInfo::RemoveInvalidDirs()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174830)

<a id="sym-1174846"></a>

## UE::AssetDataGather::Private::FCachedVolumeInfo::FindDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 103 · prototype

```
FCachedDirScanDir * UE::AssetDataGather::Private::FCachedVolumeInfo::FindDir(FStringView Path)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174831)

Комментарий исходника

```
Assumes Path has already been normalized.
```

<a id="sym-1174847"></a>

## UE::AssetDataGather::Private::operator <<

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 120 · prototype

```
FArchive & UE::AssetDataGather::Private::operator <<(FArchive & Ar,FCachedVolumeInfo & Data)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174832)

<a id="sym-1174848"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::GetCacheFileName

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 134 · prototype

```
FString UE::AssetDataGather::Private::FAssetDataDiscoveryCache::GetCacheFileName() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174807)

<a id="sym-1174849"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::IsInitialized

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 136 · function

```
bool UE::AssetDataGather::Private::FAssetDataDiscoveryCache::IsInitialized() const
```

AST · строки 136–136

```
136 Возвращает bInitialized
```

<a id="sym-1174850"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::IsWriteEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 137 · function

```
EFeatureEnabled UE::AssetDataGather::Private::FAssetDataDiscoveryCache::IsWriteEnabled() const
```

AST · строки 137–137

```
137 Возвращает WriteEnabled
```

<a id="sym-1174851"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::Shutdown

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 138 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::Shutdown()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174813)

<a id="sym-1174852"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::LoadAndUpdateCache

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 140 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::LoadAndUpdateCache()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174808)

<a id="sym-1174853"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SaveCache

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 141 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SaveCache()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174809)

<a id="sym-1174854"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddVolume

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 143 · prototype

```
FCachedVolumeInfo & UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddVolume(FStringView PathOrVolumeName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174814)

<a id="sym-1174855"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 145 · prototype

```
FCachedDirScanDir & UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddDir(FStringView Path,FCachedVolumeInfo ** OutVolume=nullptr)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174815)

Комментарий исходника

```
Assumes Path has already been normalized.
```

<a id="sym-1174856"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::RemoveDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 146 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::RemoveDir(FStringView Path)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174816)

<a id="sym-1174857"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindVolume

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 148 · prototype

```
FCachedVolumeInfo * UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindVolume(FStringView PathOrVolumeName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174817)

<a id="sym-1174858"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 150 · prototype

```
FCachedDirScanDir * UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindDir(FStringView Path,FCachedVolumeInfo ** OutVolume=nullptr)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174818)

Комментарий исходника

```
Assumes Path has already been normalized.
```

<a id="sym-1174859"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueConsume

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 152 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueConsume()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174821)

<a id="sym-1174860"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueAdd

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 153 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueAdd(FString DirName,FCachedDirScanDir DirData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174822)

<a id="sym-1174861"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueAdd

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 154 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::QueueAdd(FString DirName,FFileJournalFileHandle JournalHandle,bool bIsReparsePoint)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174823)

<a id="sym-1174862"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::TryReadCacheFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 157 · prototype

```
bool UE::AssetDataGather::Private::FAssetDataDiscoveryCache::TryReadCacheFile()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174810)

<a id="sym-1174863"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SerializeReadCacheFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 158 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SerializeReadCacheFile(FArchive & Ar,bool & bOutCacheVersionMismatch)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174811)

<a id="sym-1174864"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SerializeWriteCacheFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 159 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscoveryCache::SerializeWriteCacheFile(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174812)

<a id="sym-1174865"></a>

## UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddIsReparsePoint

Source/Runtime/AssetRegistry/Private/AssetDataGathererDiscoveryCache.h, строка 161 · prototype

```
bool UE::AssetDataGather::Private::FAssetDataDiscoveryCache::FindOrAddIsReparsePoint(FStringView DirName,FCachedVolumeInfo & CachedVolume)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174820)

<a id="sym-1174866"></a>

## UE::AssetDataGather::Private::FSetPathProperties::IsSet

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 58 · function

```
bool UE::AssetDataGather::Private::FSetPathProperties::IsSet() const
```

AST · строки 58–62

```
60 Возвращает IsOnAllowList.IsSet() | HasScanned.IsSet() | MatchesDenyList.IsSet() | //-V792 IgnoreDenyList.IsSet()
```

<a id="sym-1174867"></a>

## UE::AssetDataGather::Private::IsVerseFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 75 · prototype

```
bool UE::AssetDataGather::Private::IsVerseFile(const EGatherableFileType FileType)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174709)

<a id="sym-1174868"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 93 · prototype

```
UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1174869"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 94 · prototype

```
UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData(FStringView InLocalAbsPath,FStringView InLongPackageName,FStringView InRelPath,const FDateTime & InPackageTimestamp,bool InIsReadonly,EGatherableFileType InType)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174379)

<a id="sym-1174870"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 96 · prototype

```
UE::AssetDataGather::Private::FDiscoveredPathData::FDiscoveredPathData(FStringView InLocalAbsPath,FStringView InLongPackageName,FStringView InRelPath,EGatherableFileType InType)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174380)

<a id="sym-1174871"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::Assign

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 98 · prototype

```
void UE::AssetDataGather::Private::FDiscoveredPathData::Assign(FStringView InLocalAbsPath,FStringView InLongPackageName,FStringView InRelPath,const FDateTime & InPackageTimestamp,bool InIsReadOnly,EGatherableFileType InType)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174382)

<a id="sym-1174872"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::Assign

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 100 · prototype

```
void UE::AssetDataGather::Private::FDiscoveredPathData::Assign(FStringView InLocalAbsPath,FStringView InLongPackageName,FStringView InRelPath,EGatherableFileType InType)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174381)

<a id="sym-1174873"></a>

## UE::AssetDataGather::Private::FDiscoveredPathData::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 104 · prototype

```
SIZE_T UE::AssetDataGather::Private::FDiscoveredPathData::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174383)

Комментарий исходника

```
Return the total amount of heap memory used by the gatherer (including not-yet-claimed search results).
```

<a id="sym-1174874"></a>

## UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 121 · prototype

```
UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1174875"></a>

## UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 122 · prototype

```
UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData(FStringView InLocalAbsPath,FStringView InLongPackageName,const FDateTime & InPackageTimestamp,bool InIsReadOnly,EGatherableFileType InType)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174384)

<a id="sym-1174876"></a>

## UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 124 · prototype

```
UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData(const FDiscoveredPathData & DiscoveredData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174385)

<a id="sym-1174877"></a>

## UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 125 · prototype

```
UE::AssetDataGather::Private::FGatheredPathData::FGatheredPathData(FDiscoveredPathData && DiscoveredData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174386)

<a id="sym-1174878"></a>

## UE::AssetDataGather::Private::FGatheredPathData::Assign

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 126 · prototype

```
void UE::AssetDataGather::Private::FGatheredPathData::Assign(FStringView InLocalAbsPath,FStringView InLongPackageName,const FDateTime & InPackageTimestamp,bool InIsReadOnly,EGatherableFileType InType)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174387)

<a id="sym-1174879"></a>

## UE::AssetDataGather::Private::FGatheredPathData::Assign

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 128 · prototype

```
void UE::AssetDataGather::Private::FGatheredPathData::Assign(const FDiscoveredPathData & DiscoveredData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174388)

<a id="sym-1174880"></a>

## UE::AssetDataGather::Private::FGatheredPathData::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 134 · prototype

```
SIZE_T UE::AssetDataGather::Private::FGatheredPathData::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174389)

Комментарий исходника

```
Return the total amount of heap memory used by the gatherer (including not-yet-claimed search results).
Used for performance metrics.
```

<a id="sym-1174881"></a>

## UE::AssetDataGather::Private::FDirectoryReadTaskData::FDirectoryReadTaskData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 140 · function

```
UE::AssetDataGather::Private::FDirectoryReadTaskData::FDirectoryReadTaskData()
```

AST · строки 140–144

```
141 Инициализирует — : UnblockRead(TEXT("UnblockingDirectoryReadTaskEvent")) , LastScheduledReadTask()
143 Пустое тело функции.
```

<a id="sym-1174882"></a>

## UE::AssetDataGather::Private::FDirectoryReadTaskData::~FDirectoryReadTaskData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 146 · function

```
UE::AssetDataGather::Private::FDirectoryReadTaskData::~FDirectoryReadTaskData()
```

AST · строки 146–153

```
151 Вызывает check(UnblockRead.IsCompleted())
152 Вызывает check(OutstandingReads == 0)
```

<a id="sym-1174883"></a>

## UE::AssetDataGather::Private::FReadContext::FReadContext

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 177 · function

```
UE::AssetDataGather::Private::FReadContext::FReadContext(FName InPackageName,FName InExtension,FGatheredPathData && InAssetFileData,TSharedPtr<FDirectoryReadTaskData> InDirectoryReadTaskData)
```

AST · строки 177–188

```
179 Инициализирует — : PackageName(InPackageName) , Extension(InExtension) , AssetFileData(MoveTemp(InAssetFileData)) , DirectoryReadTaskData(MoveTemp(InDirectoryReadTaskData))
184 Вызывает check(!AssetFileData.LocalAbsPath.IsEmpty())
185 Вызывает check(DirectoryReadTaskData.IsValid())
186 Вызывает check(DirectoryReadTaskData->OutstandingReads >= 0)
187 Операция — DirectoryReadTaskData->OutstandingReads++
```

<a id="sym-1174884"></a>

## UE::AssetDataGather::Private::FReadContext::~FReadContext

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 190 · function

```
UE::AssetDataGather::Private::FReadContext::~FReadContext()
```

AST · строки 190–195

```
192 Вызывает check(DirectoryReadTaskData.IsValid())
193 Вызывает check(DirectoryReadTaskData->OutstandingReads > 0)
194 Операция — DirectoryReadTaskData->OutstandingReads--
```

<a id="sym-1174885"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::FFileReadScheduler

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 202 · prototype

```
UE::AssetDataGather::Private::FFileReadScheduler::FFileReadScheduler(int32 InNumReadThreads,bool InGatherAssetPackageData,bool InGatherDependsData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174680)

<a id="sym-1174886"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::~FFileReadScheduler

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 203 · prototype

```
UE::AssetDataGather::Private::FFileReadScheduler::~FFileReadScheduler()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174681)

<a id="sym-1174887"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::IsAssetPackageDataGatherEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 206 · prototype

```
bool UE::AssetDataGather::Private::FFileReadScheduler::IsAssetPackageDataGatherEnabled() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175078)

Комментарий исходника

```
Returns true if AssetPackageData should be gathered. Constant during threading.
```

<a id="sym-1174888"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::IsDependsDataGatherEnabled

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 208 · prototype

```
bool UE::AssetDataGather::Private::FFileReadScheduler::IsDependsDataGatherEnabled() const
```

[Разбор связанной реализации](symbols-1176.md#sym-1175079)

Комментарий исходника

```
Returns true if dependency data should be gathered. Constant during threading.
```

<a id="sym-1174889"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::AddFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 210 · prototype

```
void UE::AssetDataGather::Private::FFileReadScheduler::AddFile(const FName PackageName,FGatheredPathData && AssetData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174685)

Комментарий исходника

```
Add file to be scheduled for reading asynchronously.
```

<a id="sym-1174890"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::Wait

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 215 · prototype

```
bool UE::AssetDataGather::Private::FFileReadScheduler::Wait(FTimespan Timeout=FTimespan::MaxValue ())
```

[Разбор связанной реализации](symbols-1175.md#sym-1174689)

Комментарий исходника

```
Waits for all scheduled directories to be completed or until the given timeout is elapsed (default: wait for all directories).
Returns true if all scheduled directories have been completed, false otherwise.
```

<a id="sym-1174891"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::WaitOnDirectoriesAndUpdateWaitList

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 220 · prototype

```
void UE::AssetDataGather::Private::FFileReadScheduler::WaitOnDirectoriesAndUpdateWaitList(FWaitBatchDirectorySet & WaitBatchDirectories)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174690)

Комментарий исходника

```
Schedule immediately and waits for all reads for the directories listed in WaitBatchDirectories. The 
list will be updated with all child directories waited on if the passed in directory was listed as recursive.
```

<a id="sym-1174892"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::Schedule

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 226 · prototype

```
void UE::AssetDataGather::Private::FFileReadScheduler::Schedule(const TArray<FString> & PriorityDirectories)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174692)

Комментарий исходника

```
Schedules all added files since the last call to Schedule to be picked up by the task system such that up to NumReadTaskThreads 
normal priority tasks may be in-flight at once. Existing or newly added directories in the given list of PriorityDirectories 
will be scheduled immediately and not bound by the schedulers NumReadTaskThreads limit.
```

<a id="sym-1174893"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::CollectCompletedReads

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 231 · prototype

```
void UE::AssetDataGather::Private::FFileReadScheduler::CollectCompletedReads(TArray<TUniquePtr<FReadContext>> & OutReadyContexts)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174693)

Комментарий исходника

```
Populates the provided array with all completed reads (completed means read context is no longer
being processed. One must still check for success/failure/cancellation).
```

<a id="sym-1174894"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::RemoveScheduledDirectory

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 236 · prototype

```
void UE::AssetDataGather::Private::FFileReadScheduler::RemoveScheduledDirectory(const FString & Directory)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174694)

Комментарий исходника

```
Removes a scheduled directory from the scheduler. When all added files for a directory have been scheduled and completed, the 
directory should be removed to avoid overhead should a wait batch directory attempt to wait on the empty, still scheduled, directory.
```

<a id="sym-1174895"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::ProcessReadContexts

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 242 · prototype

```
void UE::AssetDataGather::Private::FFileReadScheduler::ProcessReadContexts(TArray<TUniquePtr<UE::AssetDataGather::Private::FReadContext>> && ReadContexts,bool bIsTimeSliced)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174683)

Комментарий исходника

```
Reads and stores gather results for asset files in the provided array. If time slicing is used
this method may exit before all read contexts are processed, and if so, will mark unprocessed
read contexts as cancelled so they may be rescheduled in another gatherer tick.
```

<a id="sym-1174896"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::FreeReadTaskLoaders

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 247 · prototype

```
void UE::AssetDataGather::Private::FFileReadScheduler::FreeReadTaskLoaders()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174682)

Комментарий исходника

```
Releases all allocated read task loaders created during gathering.
Must be called while gathering is not in progress.
```

<a id="sym-1174897"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 249 · prototype

```
void UE::AssetDataGather::Private::FFileReadScheduler::Shrink()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174695)

Комментарий исходника

```
Frees unnecessary allocations the scheduler may have accrued.
```

<a id="sym-1174898"></a>

## UE::AssetDataGather::Private::FFileReadScheduler::ScheduleDirectory

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 255 · prototype

```
void UE::AssetDataGather::Private::FFileReadScheduler::ScheduleDirectory(UE::Tasks::FTaskConcurrencyLimiter & TaskLimiter,const FString & DirectoryPath,TArray<TUniquePtr<FReadContext>> && ReadContexts,bool bUnblockImmediately)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174686)

Комментарий исходника

```
Schedules the specified directory and read contexts for reading inside of the provided Task Limiter. 
If bUnblockImmediately is true, the limiter is not used.
```

<a id="sym-1174899"></a>

## UE::AssetDataGather::Private::FFilesToSearch::AddPriorityFile

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 288 · prototype

```
void UE::AssetDataGather::Private::FFilesToSearch::AddPriorityFile(FGatheredPathData && FilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174696)

Комментарий исходника

```
Add the given FilePath as a single file with blocking priority.
```

<a id="sym-1174900"></a>

## UE::AssetDataGather::Private::FFilesToSearch::AddFiles

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 290 · prototype

```
void UE::AssetDataGather::Private::FFilesToSearch::AddFiles(TArray<FGatheredPathData> && FilePaths)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174697)

Комментарий исходника

```
Add the given FilePaths with normal priority.
```

<a id="sym-1174901"></a>

## UE::AssetDataGather::Private::FFilesToSearch::AddFileAgainAfterTimeout

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 292 · prototype

```
void UE::AssetDataGather::Private::FFilesToSearch::AddFileAgainAfterTimeout(FGatheredPathData && FilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174698)

Комментарий исходника

```
Re-add a file from PopFront that we didn't have time to process.
```

<a id="sym-1174902"></a>

## UE::AssetDataGather::Private::FFilesToSearch::AddFileForLaterRetry

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 297 · prototype

```
void UE::AssetDataGather::Private::FFilesToSearch::AddFileForLaterRetry(FGatheredPathData && FilePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174699)

Комментарий исходника

```
Re-add a file from PopFront that uses a not-yet-loaded class for later retry.
Later retry files are not returned from PopFront until RetryLaterRetryFiles is called.
```

<a id="sym-1174903"></a>

## UE::AssetDataGather::Private::FFilesToSearch::RetryLaterRetryFiles

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 299 · prototype

```
void UE::AssetDataGather::Private::FFilesToSearch::RetryLaterRetryFiles()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174700)

Комментарий исходника

```
Move all of the LaterRetry files into the main list so that they are once again visible to PopFront.
```

<a id="sym-1174904"></a>

## UE::AssetDataGather::Private::FFilesToSearch::PopFront

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 303 · prototype

```
void UE::AssetDataGather::Private::FFilesToSearch::PopFront(TArray<FGatheredPathData,AllocatorType> & Out,int32 NumToPop)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174701)

Комментарий исходника

```
In coarse priority order, pop the given number of files out of the container.
```

<a id="sym-1174905"></a>

## UE::AssetDataGather::Private::FFilesToSearch::PrioritizePath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 309 · prototype

```
void UE::AssetDataGather::Private::FFilesToSearch::PrioritizePath(FPathExistence & QueryPath,EPriority Priority)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174702)

Комментарий исходника

```
Search the container for all files at or under the given path and set their priority.
Path might be a directory name or a file BaseNameWithPath, or a file BaseNameWithPath.Extension.
```

<a id="sym-1174906"></a>

## UE::AssetDataGather::Private::FFilesToSearch::PopPriorityDirectories

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 311 · prototype

```
void UE::AssetDataGather::Private::FFilesToSearch::PopPriorityDirectories(TArray<FString> & OutPriorityDirectories)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174703)

<a id="sym-1174907"></a>

## UE::AssetDataGather::Private::FFilesToSearch::NumBlockingFiles

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 314 · prototype

```
int32 UE::AssetDataGather::Private::FFilesToSearch::NumBlockingFiles() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174704)

Комментарий исходника

```
How many files with blocking priority are in the container.
```

<a id="sym-1174908"></a>

## UE::AssetDataGather::Private::FFilesToSearch::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 317 · prototype

```
void UE::AssetDataGather::Private::FFilesToSearch::Shrink()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174705)

Комментарий исходника

```
Reduce memory used in buffers.
```

<a id="sym-1174909"></a>

## UE::AssetDataGather::Private::FFilesToSearch::Num

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 319 · prototype

```
int32 UE::AssetDataGather::Private::FFilesToSearch::Num() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174706)

Комментарий исходника

```
How many files are in the container, including unavailable files.
```

<a id="sym-1174910"></a>

## UE::AssetDataGather::Private::FFilesToSearch::GetNumAvailable

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 321 · prototype

```
int32 UE::AssetDataGather::Private::FFilesToSearch::GetNumAvailable() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174707)

Комментарий исходника

```
How many files are returnable from PopFront.
```

<a id="sym-1174911"></a>

## UE::AssetDataGather::Private::FFilesToSearch::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 323 · prototype

```
SIZE_T UE::AssetDataGather::Private::FFilesToSearch::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174708)

Комментарий исходника

```
How much memory is used by the container, not counting sizeof(*this).
```

<a id="sym-1174912"></a>

## UE::AssetDataGather::Private::FPathExistence::FPathExistence

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 345 · prototype

```
UE::AssetDataGather::Private::FPathExistence::FPathExistence(FStringView InLocalAbsPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174498)

<a id="sym-1174913"></a>

## UE::AssetDataGather::Private::FPathExistence::GetLocalAbsPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 346 · prototype

```
const FString & UE::AssetDataGather::Private::FPathExistence::GetLocalAbsPath() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174499)

<a id="sym-1174914"></a>

## UE::AssetDataGather::Private::FPathExistence::GetType

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 347 · prototype

```
EType UE::AssetDataGather::Private::FPathExistence::GetType()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174501)

<a id="sym-1174915"></a>

## UE::AssetDataGather::Private::FPathExistence::GetModificationTime

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 348 · prototype

```
FDateTime UE::AssetDataGather::Private::FPathExistence::GetModificationTime()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174502)

<a id="sym-1174916"></a>

## UE::AssetDataGather::Private::FPathExistence::IsReadOnly

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 349 · prototype

```
bool UE::AssetDataGather::Private::FPathExistence::IsReadOnly()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174503)

<a id="sym-1174917"></a>

## UE::AssetDataGather::Private::FPathExistence::GetLowestExistingPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 352 · prototype

```
FStringView UE::AssetDataGather::Private::FPathExistence::GetLowestExistingPath()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174500)

Комментарий исходника

```
If the path is a directory or file, return the path. Otherwise return the parent directory, if it exists.
```

<a id="sym-1174918"></a>

## UE::AssetDataGather::Private::FPathExistence::LoadExistenceData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 355 · prototype

```
void UE::AssetDataGather::Private::FPathExistence::LoadExistenceData()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174505)

Комментарий исходника

```
Issue the file system query if not already done.
```

<a id="sym-1174919"></a>

## UE::AssetDataGather::Private::FPathExistence::HasExistenceData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 356 · prototype

```
bool UE::AssetDataGather::Private::FPathExistence::HasExistenceData() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174506)

<a id="sym-1174920"></a>

## UE::AssetDataGather::Private::FPathExistence::SetConfirmedExists

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 357 · prototype

```
void UE::AssetDataGather::Private::FPathExistence::SetConfirmedExists(bool bValue)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174507)

<a id="sym-1174921"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::FInherited

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 380 · prototype

```
UE::AssetDataGather::Private::FScanDir::FInherited::FInherited()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1174922"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 389 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::FInherited::IsMonitored() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174400)

<a id="sym-1174923"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::IsOnDenyList

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 390 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::FInherited::IsOnDenyList() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174401)

<a id="sym-1174924"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::IsOnAllowList

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 391 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::FInherited::IsOnAllowList() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174402)

<a id="sym-1174925"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::HasSetting

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 392 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::FInherited::HasSetting() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174403)

<a id="sym-1174926"></a>

## UE::AssetDataGather::Private::FScanDir::FInherited::FInherited

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 393 · prototype

```
UE::AssetDataGather::Private::FScanDir::FInherited::FInherited(const FInherited & Parent,const FInherited & Child)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174404)

<a id="sym-1174927"></a>

## UE::AssetDataGather::Private::FScanDir::FScanDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 396 · prototype

```
UE::AssetDataGather::Private::FScanDir::FScanDir(FMountDir & InMountDir,FScanDir * InParent,FStringView RelPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174390)

<a id="sym-1174928"></a>

## UE::AssetDataGather::Private::FScanDir::~FScanDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 397 · prototype

```
UE::AssetDataGather::Private::FScanDir::~FScanDir()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174391)

<a id="sym-1174929"></a>

## UE::AssetDataGather::Private::FScanDir::Shutdown

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 403 · prototype

```
void UE::AssetDataGather::Private::FScanDir::Shutdown()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174392)

Комментарий исходника

```
Marks that this ScanDir is no longer in use and clear its data. The ScanDir will remain allocated until all threads
have dropped their reference to it.
```

<a id="sym-1174930"></a>

## UE::AssetDataGather::Private::FScanDir::IsValid

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 406 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::IsValid() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174393)

Комментарий исходника

```
Check whether this ScanDir is alive; it may have been marked for destruction and cleared on another thread.
```

<a id="sym-1174931"></a>

## UE::AssetDataGather::Private::FScanDir::GetMountDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 408 · prototype

```
FMountDir * UE::AssetDataGather::Private::FScanDir::GetMountDir() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174394)

<a id="sym-1174932"></a>

## UE::AssetDataGather::Private::FScanDir::GetRelPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 411 · prototype

```
FStringView UE::AssetDataGather::Private::FScanDir::GetRelPath() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174395)

Комментарий исходника

```
Get this ScanDir's RelPath from its Parent
```

<a id="sym-1174933"></a>

## UE::AssetDataGather::Private::FScanDir::AppendLocalAbsPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 414 · prototype

```
void UE::AssetDataGather::Private::FScanDir::AppendLocalAbsPath(FStringBuilderBase & OutFullPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174396)

Комментарий исходника

```
Calculate this ScanDir's full absolute path by accumulating RelPaths from parents and append it.
```

<a id="sym-1174934"></a>

## UE::AssetDataGather::Private::FScanDir::GetLocalAbsPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 416 · prototype

```
FString UE::AssetDataGather::Private::FScanDir::GetLocalAbsPath() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174397)

Комментарий исходника

```
Calculate this ScanDir's full absolute path by accumulating RelPaths from parents and return it as a string.
```

<a id="sym-1174935"></a>

## UE::AssetDataGather::Private::FScanDir::AppendMountRelPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 418 · prototype

```
void UE::AssetDataGather::Private::FScanDir::AppendMountRelPath(FStringBuilderBase & OutRelPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174398)

Комментарий исходника

```
Calculate the relative path from the MountPoint to this ScanDir and append it to OutRelPath.
```

<a id="sym-1174936"></a>

## UE::AssetDataGather::Private::FScanDir::GetMountRelPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 420 · prototype

```
FString UE::AssetDataGather::Private::FScanDir::GetMountRelPath() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174399)

Комментарий исходника

```
Calculate the relative path from the MountPoint to this ScanDir and return it as a string.
```

<a id="sym-1174937"></a>

## UE::AssetDataGather::Private::FScanDir::GetMonitorData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 426 · prototype

```
void UE::AssetDataGather::Private::FScanDir::GetMonitorData(FStringView InRelPath,const FInherited & ParentData,FInherited & OutData) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174405)

Комментарий исходника

```
Report whether the given RelPath is allow listed and not deny listed, based on parent data and
on the discovered settings on Stem ScanDirs between *this and the leaf path.
```

<a id="sym-1174938"></a>

## UE::AssetDataGather::Private::FScanDir::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 428 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::IsMonitored(const FInherited & ParentData) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174406)

Комментарий исходника

```
Return whether this scandir is allow listed and not deny listed and hence needs to be or has been scanned.
```

<a id="sym-1174939"></a>

## UE::AssetDataGather::Private::FScanDir::ShouldScan

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 431 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::ShouldScan(const FInherited & ParentData) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174407)

Комментарий исходника

```
Report whether this ScanDir will be scanned in the current or future Tick.
```

<a id="sym-1174940"></a>

## UE::AssetDataGather::Private::FScanDir::HasScanned

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 433 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::HasScanned() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174408)

Комментарий исходника

```
Report whether this ScanDir has been scanned.
```

<a id="sym-1174941"></a>

## UE::AssetDataGather::Private::FScanDir::IsComplete

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 435 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::IsComplete() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174409)

Комментарий исходника

```
Report whether this ScanDir is complete: has scanned or should not scan, and all subdirs have completed.
```

<a id="sym-1174942"></a>

## UE::AssetDataGather::Private::FScanDir::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 438 · prototype

```
SIZE_T UE::AssetDataGather::Private::FScanDir::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174410)

Комментарий исходника

```
Return the memory used by the tree under this ScanDir; excludes sizeof(*this).
```

<a id="sym-1174943"></a>

## UE::AssetDataGather::Private::FScanDir::GetControllingDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 444 · prototype

```
FScanDir * UE::AssetDataGather::Private::FScanDir::GetControllingDir(FStringView InRelPath,bool bIsDirectory,const FInherited & ParentData,FInherited & OutData,FString & OutRelPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174411)

Комментарий исходника

```
Find the Direct parent of InRelPath, or a fallback. Will return null only if !bIsDirectory and InRelPath is empty.
The fallback is returned if InRelPath has already completed and been deleted, or if InRelPath is not monitored.
The fallback is the lowest existing parent directory of InRelPath.
```

<a id="sym-1174944"></a>

## UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 451 · prototype

```
void UE::AssetDataGather::Private::FScanDir::TrySetDirectoryProperties(FPathExistence & QueryPath,FStringView InRelPath,FInherited & ParentData,const FSetPathProperties & InProperties,FScanDirAndParentData & OutControllingDir,FStringView & OutControllingDirRelPath,bool & bInOutMadeChanges)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174412)

Комментарий исходника

```
Set values of fields on the given directory indicated by InRelPath for all properties existing on InProperties.
@param bInOutMadeChanges Set to true if any changes are made. Caller is responsible for initializing to false.
```

<a id="sym-1174945"></a>

## UE::AssetDataGather::Private::FScanDir::MarkFileAlreadyScanned

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 458 · prototype

```
void UE::AssetDataGather::Private::FScanDir::MarkFileAlreadyScanned(FStringView BaseName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174417)

Комментарий исходника

```
Mark that the given file has already been scanned, so that it will not be double reporting in the upcoming
directory scan, if one is upcoming.
```

<a id="sym-1174946"></a>

## UE::AssetDataGather::Private::FScanDir::SetScanResults

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 464 · prototype

```
void UE::AssetDataGather::Private::FScanDir::SetScanResults(FStringView LocalAbsPath,const FInherited & ParentData,TArrayView<FDiscoveredPathData> & InOutSubDirs,TArrayView<FDiscoveredPathData> & InOutFiles)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174418)

Комментарий исходника

```
Called from the Tick; handle the list of subdirs and files that were found from IterateDirectoryStat called
on this ScanDir, reporting discovered files and updating status variables.
```

<a id="sym-1174947"></a>

## UE::AssetDataGather::Private::FScanDir::Update

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 470 · prototype

```
void UE::AssetDataGather::Private::FScanDir::Update(TArray<FScanDirAndParentData> & OutScanRequests,const FScanDir::FInherited & ParentData)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174421)

Комментарий исходника

```
Update the completion state of this ScanDir and all ScanDirs under it based on each dir's scan status and its
child dirs' completion state. Add any ScanDirs that need to be scanned to OutScanRequests.
```

<a id="sym-1174948"></a>

## UE::AssetDataGather::Private::FScanDir::GetFirstIncompleteScanDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 472 · prototype

```
FScanDir * UE::AssetDataGather::Private::FScanDir::GetFirstIncompleteScanDir()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174422)

<a id="sym-1174949"></a>

## UE::AssetDataGather::Private::FScanDir::IsScanInFlight

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 475 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::IsScanInFlight() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174423)

Комментарий исходника

```
Thread-synchronization helper - return true if the Tick thread is in the middle of scanning this directory.
```

<a id="sym-1174950"></a>

## UE::AssetDataGather::Private::FScanDir::SetScanInFlight

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 477 · prototype

```
void UE::AssetDataGather::Private::FScanDir::SetScanInFlight(bool bInScanInFlight)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174424)

Комментарий исходника

```
Thread-synchronization helper - set that the Tick thread is starting/done with the scan of this directory.
```

<a id="sym-1174951"></a>

## UE::AssetDataGather::Private::FScanDir::IsScanInFlightInvalidated

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 482 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::IsScanInFlightInvalidated() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174425)

Комментарий исходника

```
Thread-synchronization helper - report whether a non tick thread has marked that this directory is changed or
invalidated and the scan should be thrown out.
```

<a id="sym-1174952"></a>

## UE::AssetDataGather::Private::FScanDir::SetScanInFlightInvalidated

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 487 · prototype

```
void UE::AssetDataGather::Private::FScanDir::SetScanInFlightInvalidated(bool bInValidated)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174426)

Комментарий исходника

```
Thread-synchronization helper - set that the current ongoing scan is invalidated, or clear the marker from
the tick thread once it has been consumed.
```

<a id="sym-1174953"></a>

## UE::AssetDataGather::Private::FScanDir::MarkDirty

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 490 · prototype

```
void UE::AssetDataGather::Private::FScanDir::MarkDirty(bool bMarkDescendents)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174427)

Комментарий исходника

```
Set completion flags on this and its parents (and optionally its descendents) so that it will be updated again.
```

<a id="sym-1174954"></a>

## UE::AssetDataGather::Private::FScanDir::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 493 · prototype

```
void UE::AssetDataGather::Private::FScanDir::Shrink()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174429)

Комментарий исходника

```
Minimize data in internal buffers.
```

<a id="sym-1174955"></a>

## UE::AssetDataGather::Private::FScanDir::SetComplete

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 502 · prototype

```
void UE::AssetDataGather::Private::FScanDir::SetComplete(bool bInIsComplete)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174431)

Комментарий исходника

```
Setting to complete marks that this directory has been scanned, and all of its subdirectories have scanned
as well, so it can be skipped when it or its parent is waited on. Setting back to incomplete can occur when a
AssetDataGatherer client wants to rescan the directory.
```

<a id="sym-1174956"></a>

## UE::AssetDataGather::Private::FScanDir::HasPersistentSettings

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 507 · prototype

```
bool UE::AssetDataGather::Private::FScanDir::HasPersistentSettings() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174432)

Комментарий исходника

```
Return whether this ScanDir has direct settings (allow list, deny list, etc) that we need to preserve on it
even if has finished scanning.
```

<a id="sym-1174957"></a>

## UE::AssetDataGather::Private::FScanDir::FindSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 510 · prototype

```
FScanDir * UE::AssetDataGather::Private::FScanDir::FindSubDir(FStringView SubDirBaseName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174433)

Комментарий исходника

```
Find the ScanDir subdirectory for the given basename, or return nullptr.
```

<a id="sym-1174958"></a>

## UE::AssetDataGather::Private::FScanDir::FindSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 511 · prototype

```
const FScanDir * UE::AssetDataGather::Private::FScanDir::FindSubDir(FStringView SubDirBaseName) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174434)

<a id="sym-1174959"></a>

## UE::AssetDataGather::Private::FScanDir::FindOrAddSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 513 · prototype

```
FScanDir & UE::AssetDataGather::Private::FScanDir::FindOrAddSubDir(FStringView SubDirBaseName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174435)

Комментарий исходника

```
Find the ScanDir subdirectory for the given basename, and add it if it does not exist.
```

<a id="sym-1174960"></a>

## UE::AssetDataGather::Private::FScanDir::RemoveSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 518 · prototype

```
void UE::AssetDataGather::Private::FScanDir::RemoveSubDir(FStringView SubDirBaseName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174436)

Комментарий исходника

```
Find the ScanDir subdirectory for the given basename, and if it exists, Shutdown and remove it from SubDirs,
which will eventually delete it.
```

<a id="sym-1174961"></a>

## UE::AssetDataGather::Private::FScanDir::FindLowerBoundSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 521 · prototype

```
int32 UE::AssetDataGather::Private::FScanDir::FindLowerBoundSubDir(FStringView SubDirBaseName)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174437)

Комментарий исходника

```
Find the index of the subdir with the given Relative path.
```

<a id="sym-1174962"></a>

## UE::AssetDataGather::Private::FScanDir::ForEachSubDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 524 · prototype

```
void UE::AssetDataGather::Private::FScanDir::ForEachSubDir(const CallbackType & Callback)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174439)

Комментарий исходника

```
Call the given lambda void(FScanDir&) on each existing SubDir.
```

<a id="sym-1174963"></a>

## UE::AssetDataGather::Private::FScanDir::ForEachDescendent

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 530 · prototype

```
void UE::AssetDataGather::Private::FScanDir::ForEachDescendent(const CallbackType & Callback)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174440)

Комментарий исходника

```
Call the given lambda void(FScanDir&) on each present-in-memory descedent ScanDir of this.
Does not look for directories on disk, only the ones that have already been created in memory.
Depth-first-search traversal, called on parents before children.
```

<a id="sym-1174964"></a>

## UE::AssetDataGather::Private::FMountDir::FMountDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 567 · prototype

```
UE::AssetDataGather::Private::FMountDir::FMountDir(FAssetDataDiscovery & InDiscovery,FStringView LocalAbsPath,FStringView PackagePath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174441)

<a id="sym-1174965"></a>

## UE::AssetDataGather::Private::FMountDir::~FMountDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 568 · prototype

```
UE::AssetDataGather::Private::FMountDir::~FMountDir()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174442)

<a id="sym-1174966"></a>

## UE::AssetDataGather::Private::FMountDir::GetLocalAbsPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 571 · prototype

```
FStringView UE::AssetDataGather::Private::FMountDir::GetLocalAbsPath() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174443)

Комментарий исходника

```
The local path from FPackageName, absolute d:\root\Engine\Content rather relative ../../../Engine/Content.
```

<a id="sym-1174967"></a>

## UE::AssetDataGather::Private::FMountDir::GetLongPackageName

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 573 · prototype

```
FStringView UE::AssetDataGather::Private::FMountDir::GetLongPackageName() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174444)

Комментарий исходника

```
The package path from FPackageName.
```

<a id="sym-1174968"></a>

## UE::AssetDataGather::Private::FMountDir::GetDiscovery

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 576 · prototype

```
FAssetDataDiscovery & UE::AssetDataGather::Private::FMountDir::GetDiscovery() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174445)

Комментарий исходника

```
Return the FAssetDataDiscovery that owns this FMountDir.
```

<a id="sym-1174969"></a>

## UE::AssetDataGather::Private::FMountDir::GetControllingDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 579 · prototype

```
FScanDir * UE::AssetDataGather::Private::FMountDir::GetControllingDir(FStringView LocalAbsPath,bool bIsDirectory,FScanDir::FInherited & OutParentData,FString & OutRelPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174446)

Комментарий исходника

```
Find the direct parent of InRelPath, or the lowest fallback. See FScanDir::GetControllingDir.
```

<a id="sym-1174970"></a>

## UE::AssetDataGather::Private::FMountDir::GetAllocatedSize

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 582 · prototype

```
SIZE_T UE::AssetDataGather::Private::FMountDir::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174447)

Комментарий исходника

```
Return the memory used by the tree under this MountDir, except that sizeof(*this) is excluded.
```

<a id="sym-1174971"></a>

## UE::AssetDataGather::Private::FMountDir::IsComplete

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 585 · prototype

```
bool UE::AssetDataGather::Private::FMountDir::IsComplete() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174449)

Комментарий исходника

```
Report whether this MountDir is complete: all ScanDirs under it either have scanned or should not scan.
```

<a id="sym-1174972"></a>

## UE::AssetDataGather::Private::FMountDir::GetMonitorData

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 588 · prototype

```
void UE::AssetDataGather::Private::FMountDir::GetMonitorData(FStringView InLocalAbsPath,FScanDir::FInherited & OutData) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174450)

Комментарий исходника

```
Report the collapsed data for the scandir - allow list, deny list, etc. Returns false data for non child paths.
```

<a id="sym-1174973"></a>

## UE::AssetDataGather::Private::FMountDir::IsMonitored

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 593 · prototype

```
bool UE::AssetDataGather::Private::FMountDir::IsMonitored(FStringView InLocalAbsPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174451)

Комментарий исходника

```
Return whether the given path is a child path of *this and is allow listed and is not deny listed, which means
it will be or has been scanned.
```

<a id="sym-1174974"></a>

## UE::AssetDataGather::Private::FMountDir::TrySetDirectoryProperties

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 598 · prototype

```
void UE::AssetDataGather::Private::FMountDir::TrySetDirectoryProperties(FPathExistence & QueryPath,const FSetPathProperties & InProperties,FScanDirAndParentData * OutControllingDir=nullptr,FStringView * OutControllingDirRelPath=nullptr,bool * bOutMadeChanges=nullptr)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174452)

Комментарий исходника

```
Set values of fields on the given directory for all of the properties existing on InProperties.
```

<a id="sym-1174975"></a>

## UE::AssetDataGather::Private::FMountDir::Update

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 603 · prototype

```
void UE::AssetDataGather::Private::FMountDir::Update(TArray<FScanDirAndParentData> & OutScanRequests)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174454)

Комментарий исходника

```
Update all incomplete ScanDirs under this MountDir and add any that need to be scanned to OutScanRequests.
```

<a id="sym-1174976"></a>

## UE::AssetDataGather::Private::FMountDir::GetFirstIncompleteScanDir

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 605 · prototype

```
FScanDir * UE::AssetDataGather::Private::FMountDir::GetFirstIncompleteScanDir()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174455)

<a id="sym-1174977"></a>

## UE::AssetDataGather::Private::FMountDir::SetHasStartedScanning

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 608 · prototype

```
void UE::AssetDataGather::Private::FMountDir::SetHasStartedScanning()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174456)

Комментарий исходника

```
Record a directory under the MountDir has been scanned, used to detect if configuration occurs after scanning.
```

<a id="sym-1174978"></a>

## UE::AssetDataGather::Private::FMountDir::Shrink

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 610 · prototype

```
void UE::AssetDataGather::Private::FMountDir::Shrink()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174448)

Комментарий исходника

```
Minimize data in internal buffers.
```

<a id="sym-1174979"></a>

## UE::AssetDataGather::Private::FMountDir::AddChildMount

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 613 · prototype

```
void UE::AssetDataGather::Private::FMountDir::AddChildMount(FMountDir * ChildMount)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174457)

Комментарий исходника

```
Record that the MountDir is rooted at a childpath of this. The childpath will not be scanned by this.
```

<a id="sym-1174980"></a>

## UE::AssetDataGather::Private::FMountDir::RemoveChildMount

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 615 · prototype

```
void UE::AssetDataGather::Private::FMountDir::RemoveChildMount(FMountDir * ChildMount)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174458)

Комментарий исходника

```
Mark that a childpath MountDir is being deleted and the childpath should be scanned again by this.
```

<a id="sym-1174981"></a>

## UE::AssetDataGather::Private::FMountDir::OnDestroyClearChildMounts

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 620 · prototype

```
void UE::AssetDataGather::Private::FMountDir::OnDestroyClearChildMounts()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174459)

Комментарий исходника

```
Remove all childmounts. Does not handle properly updating the MountDir to reown those paths;
this is used during destruction all MountDirs.
```

<a id="sym-1174982"></a>

## UE::AssetDataGather::Private::FMountDir::SetParentMount

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 625 · prototype

```
void UE::AssetDataGather::Private::FMountDir::SetParentMount(FMountDir * ParentMount)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174460)

Комментарий исходника

```
Record the backpointer to the parent mountdir that this mountdir's path is a child path of,
or null if the parent no longer exists.
```

<a id="sym-1174983"></a>

## UE::AssetDataGather::Private::FMountDir::GetParentMount

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 627 · prototype

```
FMountDir * UE::AssetDataGather::Private::FMountDir::GetParentMount() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174461)

Комментарий исходника

```
Return the parent MountDir.
```

<a id="sym-1174984"></a>

## UE::AssetDataGather::Private::FMountDir::GetChildMounts

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 629 · prototype

```
TArray<FMountDir * > UE::AssetDataGather::Private::FMountDir::GetChildMounts() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174462)

Комментарий исходника

```
Return the MountDirs that have been recorded as ChildMounts.
```

<a id="sym-1174985"></a>

## UE::AssetDataGather::Private::FMountDir::UpdateDenyList

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 633 · prototype

```
void UE::AssetDataGather::Private::FMountDir::UpdateDenyList()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174453)

Комментарий исходника

```
Inspect the Discovery's DenyLists and add the ones applicable to this into this MountDir's set of DenyLists.
```

<a id="sym-1174986"></a>

## UE::AssetDataGather::Private::FMountDir::MarkDirty

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 635 · prototype

```
void UE::AssetDataGather::Private::FMountDir::MarkDirty(FStringView MountRelPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174463)

Комментарий исходника

```
Mark that given path needs to be reconsidered by Update.
```

<a id="sym-1174987"></a>

## UE::AssetDataGather::Private::FMountDir::AddChildMountPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 638 · prototype

```
void UE::AssetDataGather::Private::FMountDir::AddChildMountPath(FStringView MountRelPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174464)

Комментарий исходника

```
Add a ChildMountPath, which indicates that another MountPoint owns that path and this Mount should not scan it.
```

<a id="sym-1174988"></a>

## UE::AssetDataGather::Private::FMountDir::RemoveChildMountPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 640 · prototype

```
bool UE::AssetDataGather::Private::FMountDir::RemoveChildMountPath(FStringView MountRelPath)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174466)

Комментарий исходника

```
Remove a ChildMountPath, return whether there was a match to be removed.
```

<a id="sym-1174989"></a>

## UE::AssetDataGather::Private::FMountDir::IsChildMountPath

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 642 · prototype

```
bool UE::AssetDataGather::Private::FMountDir::IsChildMountPath(FStringView MountRelPath) const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174468)

Комментарий исходника

```
Report whether the given Path is equal to or a child of an existing ChildMountPath.
```

<a id="sym-1174990"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::FAssetDataDiscovery

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 676 · prototype

```
UE::AssetDataGather::Private::FAssetDataDiscovery::FAssetDataDiscovery()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174469)

<a id="sym-1174991"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::~FAssetDataDiscovery

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 677 · prototype

```
UE::AssetDataGather::Private::FAssetDataDiscovery::~FAssetDataDiscovery()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174470)

<a id="sym-1174992"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::StartAsync

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 683 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::StartAsync()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174471)

Комментарий исходника

```
Start the async thread, if this Gatherer was created async. Does nothing if not async or already started.
```

<a id="sym-1174993"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Init

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 686 · prototype

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::Init()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174473)

Комментарий исходника

```
FRunnable implementation
```

<a id="sym-1174994"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Run

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 687 · prototype

```
uint32 UE::AssetDataGather::Private::FAssetDataDiscovery::Run()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174474)

<a id="sym-1174995"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Stop

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 688 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::Stop()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174477)

<a id="sym-1174996"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::Exit

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 689 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::Exit()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174478)

<a id="sym-1174997"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::EnsureCompletion

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 692 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::EnsureCompletion()
```

[Разбор связанной реализации](symbols-1175.md#sym-1174479)

Комментарий исходника

```
Signals to end the thread and waits for it to close before returning
```

<a id="sym-1174998"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::IsSynchronous

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 694 · prototype

```
bool UE::AssetDataGather::Private::FAssetDataDiscovery::IsSynchronous() const
```

[Разбор связанной реализации](symbols-1175.md#sym-1174472)

<a id="sym-1174999"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::GetAndTrimSearchResults

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 698 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::GetAndTrimSearchResults(bool & bOutIsComplete,TArray<FString> & OutDiscoveredPaths,FFilesToSearch & OutFilesToSearch,int32 & OutNumPathsToSearch)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174494)

Комментарий исходника

```
Gets search results from the file discovery.
```

<a id="sym-1175000"></a>

## UE::AssetDataGather::Private::FAssetDataDiscovery::GetDiagnostics

Source/Runtime/AssetRegistry/Private/AssetDataGathererPrivate.h, строка 701 · prototype

```
void UE::AssetDataGather::Private::FAssetDataDiscovery::GetDiagnostics(float & OutCumulativeDiscoveryTime,int32 & OutNumCachedDirectories,int32 & OutNumUncachedDirectories)
```

[Разбор связанной реализации](symbols-1175.md#sym-1174495)

Комментарий исходника

```
Get diagnostics for telemetry or logging.
```

