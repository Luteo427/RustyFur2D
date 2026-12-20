# Записи 1298001–1299000

[По модулям](README.md) · [Предыдущий том](symbols-1298.md) · [Следующий том](symbols-1300.md)

<a id="sym-1298001"></a>

## FStreamableHandleContextDataBase::AllocateClassTypeId

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 162 · prototype

```
TStreamableHandleContextDataTypeID FStreamableHandleContextDataBase::AllocateClassTypeId()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354500)

<a id="sym-1298002"></a>

## TStreamableHandleContextData::TStreamableHandleContextData

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 175 · function

```
TStreamableHandleContextData::TStreamableHandleContextData()
```

AST · строки 175–177

```
176 Инициализирует — : FStreamableHandleContextDataBase(GetClassTypeId())
177 Пустое тело функции.
```

<a id="sym-1298003"></a>

## TStreamableHandleContextData::GetClassTypeId

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 179 · function

```
TStreamableHandleContextDataTypeID TStreamableHandleContextData::GetClassTypeId()
```

AST · строки 179–192

```
186 Объявляет — TStreamableHandleContextDataTypeIDStorage& ClassTypeId = SubClassType::TypeIdCrossModuleStorage();
187 Если (ClassTypeId.Value == TStreamableHandleContextDataTypeIDInvalid)
189   Записывает в ClassTypeId.Value значение AllocateClassTypeId()
191 Возвращает ClassTypeId.Value
```

<a id="sym-1298004"></a>

## FStreamableHandle::HasLoadCompleted

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 203 · function

```
bool FStreamableHandle::HasLoadCompleted() const
```

AST · строки 203–206

```
205 Возвращает bLoadCompleted
```

<a id="sym-1298005"></a>

## FStreamableHandle::WasCanceled

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 209 · function

```
bool FStreamableHandle::WasCanceled() const
```

AST · строки 209–212

```
211 Возвращает bCanceled
```

<a id="sym-1298006"></a>

## FStreamableHandle::IsLoadingInProgress

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 215 · function

```
bool FStreamableHandle::IsLoadingInProgress() const
```

AST · строки 215–218

```
217 Возвращает !bLoadCompleted && !bCanceled
```

<a id="sym-1298007"></a>

## FStreamableHandle::IsActive

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 221 · function

```
bool FStreamableHandle::IsActive() const
```

AST · строки 221–224

```
223 Возвращает !bCanceled && !bReleased
```

<a id="sym-1298008"></a>

## FStreamableHandle::IsStalled

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 227 · function

```
bool FStreamableHandle::IsStalled() const
```

AST · строки 227–230

```
229 Возвращает bStalled
```

<a id="sym-1298009"></a>

## FStreamableHandle::IsCombinedHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 233 · function

```
bool FStreamableHandle::IsCombinedHandle() const
```

AST · строки 233–236

```
235 Возвращает bIsCombinedHandle
```

<a id="sym-1298010"></a>

## FStreamableHandle::IsUsingJustInTimeAsyncLoader

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 238 · function

```
bool FStreamableHandle::IsUsingJustInTimeAsyncLoader()
```

AST · строки 238–241

```
240 Возвращает bUseJustInTimeAsyncLoader
```

<a id="sym-1298011"></a>

## FStreamableHandle::HasError

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 244 · function

```
bool FStreamableHandle::HasError() const
```

Возвращает результат Error.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает Error.IsSet()
```

<a id="sym-1298012"></a>

## FStreamableHandle::GetError

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 250 · function

```
const TOptional<UE::UnifiedError::FError> & FStreamableHandle::GetError() const
```

Границы Ctags · строки 250–253

```
252 Возвращает Error
```

<a id="sym-1298013"></a>

## FStreamableHandle::GetDownloadCachePin

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 256 · function

```
FStreamableDownloadCachePin FStreamableHandle::GetDownloadCachePin() const
```

AST · строки 256–259

```
258 Возвращает DownloadCachePin
```

<a id="sym-1298014"></a>

## FStreamableHandle::GetDownloadCachePins

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 262 · prototype

```
TArray<FStreamableDownloadCachePin> FStreamableHandle::GetDownloadCachePins() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354520)

Комментарий исходника

```
Get download cache pins for this handle and all childern
```

<a id="sym-1298015"></a>

## FStreamableHandle::HasLoadCompletedOrStalled

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 265 · prototype

```
bool FStreamableHandle::HasLoadCompletedOrStalled() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354521)

Комментарий исходника

```
Returns true if we've done all the loading we can now, ie all handles are either completed or stalled
```

<a id="sym-1298016"></a>

## FStreamableHandle::SetDebugNameIfEmptyOrDefault

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 268 · prototype

```
void FStreamableHandle::SetDebugNameIfEmptyOrDefault(const FString & NewName)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354523)

Комментарий исходника

```
Allows user code to provide a more detailed name in the cases where a name is autogenerated or otherwise default.
```

<a id="sym-1298017"></a>

## FStreamableHandle::GetDebugName

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 271 · function

```
const FString & FStreamableHandle::GetDebugName() const
```

Границы Ctags · строки 271–274

```
273 Возвращает DebugName
```

<a id="sym-1298018"></a>

## FStreamableHandle::GetReferencerPackage

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 277 · function

```
FName FStreamableHandle::GetReferencerPackage() const
```

AST · строки 277–280

```
279 Возвращает ReferencerPackage
```

<a id="sym-1298019"></a>

## FStreamableHandle::GetRefencerPackageOp

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 281 · function

```
FName FStreamableHandle::GetRefencerPackageOp() const
```

AST · строки 281–284

```
283 Возвращает ReferencerPackageOp
```

<a id="sym-1298020"></a>

## FStreamableHandle::GetCookLoadType

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 287 · function

```
ECookLoadType FStreamableHandle::GetCookLoadType() const
```

AST · строки 287–290

```
289 Возвращает CookLoadType
```

<a id="sym-1298021"></a>

## FStreamableHandle::GetPriority

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 294 · function

```
TAsyncLoadPriority FStreamableHandle::GetPriority() const
```

AST · строки 294–297

```
296 Возвращает Priority
```

<a id="sym-1298022"></a>

## FStreamableHandle::SetPriority

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 304 · prototype

```
void FStreamableHandle::SetPriority(TAsyncLoadPriority InPriority)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354524)

Комментарий исходника

```
Set priority (useful to update remaining async loads to a different priority than the handle was created with).
This only takes affect when using just in time async loading.
@see bUseJustInTimeAsyncLoader
```

<a id="sym-1298023"></a>

## FStreamableHandle::GetDownloadPriority

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 307 · prototype

```
TOptional<FStreamableDownloadPriority> FStreamableHandle::GetDownloadPriority() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354525)

Комментарий исходника

```
Returns download priority. Only valid if a download has been requested and is not yet complete.
```

<a id="sym-1298024"></a>

## FStreamableHandle::SetDownloadPriority

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 313 · prototype

```
bool FStreamableHandle::SetDownloadPriority(FStreamableDownloadPriority Priority)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354526)

Комментарий исходника

```
Set download priority. Only valid if a download has been requested and is not yet complete. 
@return true if the priority could be set.
```

<a id="sym-1298025"></a>

## FStreamableHandle::ReleaseHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 320 · prototype

```
void FStreamableHandle::ReleaseHandle()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354535)

Комментарий исходника

```
Release this handle. This can be called from normal gameplay code to indicate that the loaded assets are no longer needed
This will be called implicitly if all shared pointers to this handle are destroyed
If called before the completion delegate, the release will be delayed until after completion
```

<a id="sym-1298026"></a>

## FStreamableHandle::CancelHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 327 · prototype

```
void FStreamableHandle::CancelHandle()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354534)

Комментарий исходника

```
Cancel a request, callable from within the manager or externally
This will immediately release the handle even if it is still in progress, and call the cancel callback if bound
This stops the completion callback from happening, even if it is in the delayed callback queue
```

<a id="sym-1298027"></a>

## FStreamableHandle::StartStalledHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 330 · prototype

```
void FStreamableHandle::StartStalledHandle()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354536)

Комментарий исходника

```
Tells a stalled handle to start its actual request.
```

<a id="sym-1298028"></a>

## FStreamableHandle::HasCompleteDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 333 · prototype

```
bool FStreamableHandle::HasCompleteDelegate() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354537)

Комментарий исходника

```
Check to see whether or not the Complete delegate is bound; useful for doing extra work before/without stomping the existing delegate.
```

<a id="sym-1298029"></a>

## FStreamableHandle::HasCancelDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 336 · prototype

```
bool FStreamableHandle::HasCancelDelegate() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354538)

Комментарий исходника

```
Check to see whether or not the Cancel delegate is bound; useful for doing extra work before/without stomping the existing delegate.
```

<a id="sym-1298030"></a>

## FStreamableHandle::HasUpdateDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 339 · prototype

```
bool FStreamableHandle::HasUpdateDelegate() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354539)

Комментарий исходника

```
Check to see whether or not the Update delegate is bound; useful for doing extra work before/without stomping the existing delegate.
```

<a id="sym-1298031"></a>

## FStreamableHandle::BindCompleteDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 342 · prototype

```
bool FStreamableHandle::BindCompleteDelegate(FStreamableDelegateWithHandle NewDelegate)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354513)

Комментарий исходника

```
Bind delegate that is called when load completes, only works if loading is in progress. This will overwrite any already bound delegate!
```

<a id="sym-1298032"></a>

## FStreamableHandle::BindCompleteDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 343 · prototype

```
bool FStreamableHandle::BindCompleteDelegate(FStreamableDelegate NewDelegate)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354514)

<a id="sym-1298033"></a>

## FStreamableHandle::BindCancelDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 346 · prototype

```
bool FStreamableHandle::BindCancelDelegate(FStreamableDelegateWithHandle NewDelegate)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354515)

Комментарий исходника

```
Bind delegate that is called if handle is canceled, only works if loading is in progress. This will overwrite any already bound delegate!
```

<a id="sym-1298034"></a>

## FStreamableHandle::BindCancelDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 347 · prototype

```
bool FStreamableHandle::BindCancelDelegate(FStreamableDelegate NewDelegate)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354516)

<a id="sym-1298035"></a>

## FStreamableHandle::BindUpdateDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 350 · prototype

```
bool FStreamableHandle::BindUpdateDelegate(FStreamableUpdateDelegate NewDelegate)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354517)

Комментарий исходника

```
Bind delegate that is called periodically as request updates, only works if loading is in progress. This will overwrite any already bound delegate!
```

<a id="sym-1298036"></a>

## FStreamableHandle::WaitUntilComplete

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 359 · prototype

```
EAsyncPackageState::Type FStreamableHandle::WaitUntilComplete(float Timeout=0.0f,bool bStartStalledHandles=true)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354518)

Комментарий исходника

```
Blocks until the requested assets have loaded. This pushes the requested asset to the top of the priority list,
but does not flush all async loading, usually resulting in faster completion than a LoadObject call

@param Timeout				Maximum time to wait, if this is 0 it will wait forever
@param StartStalledHandles	If true it will force all handles waiting on external resources to try and load right now
```

<a id="sym-1298037"></a>

## FStreamableHandle::GetRequestedAssets

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 367 · prototype

```
void FStreamableHandle::GetRequestedAssets(TArray<FSoftObjectPath> & AssetList,bool bIncludeChildren=true) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354527)

Комментарий исходника

```
Gets list of assets references this load was started with. This will be the paths before redirectors, and not all of these are guaranteed to be loaded 

@param AssetList  Output array for requested assets. Array is Reset before adding values.
@param bIncludeChildren Whether the child handles should be included in the search.
```

<a id="sym-1298038"></a>

## FStreamableHandle::GetLoadedAssets

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 370 · prototype

```
void FStreamableHandle::GetLoadedAssets(TArray<UObject * > & LoadedAssets) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354529)

Комментарий исходника

```
Adds all loaded assets if load has succeeded. Some entries will be null if loading failed
```

<a id="sym-1298039"></a>

## FStreamableHandle::GetLoadedAssets

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 374 · function

```
void FStreamableHandle::GetLoadedAssets(TArray<T * > & LoadedAssets) const
```

AST · строки 374–380

```
376 Вызывает ForEachLoadedAsset([&LoadedAssets](UObject* LoadedAsset) { LoadedAssets.Add(Cast<T>(LoadedAsset)); })
```

<a id="sym-1298040"></a>

## FStreamableHandle::GetLoadedAssets::__anoncbbaac100402

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 377 · function

```
FStreamableHandle::GetLoadedAssets::__anoncbbaac100402(UObject* LoadedAsset)
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [&LoadedAssets]
378 Вызывает LoadedAssets.Add(Cast<T>(LoadedAsset))
```

<a id="sym-1298041"></a>

## FStreamableHandle::GetLoadedAsset

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 383 · prototype

```
UObject * FStreamableHandle::GetLoadedAsset() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354528)

Комментарий исходника

```
Returns first asset in requested asset list, if it's been successfully loaded. This will fail if the asset failed to load
```

<a id="sym-1298042"></a>

## FStreamableHandle::GetLoadedAsset

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 387 · function

```
T * FStreamableHandle::GetLoadedAsset() const
```

AST · строки 387–391

```
389 Объявляет — UObject* LoadedAsset = GetLoadedAsset();
390 Возвращает Cast<T>(LoadedAsset)
```

<a id="sym-1298043"></a>

## FStreamableHandle::GetLoadedCount

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 394 · prototype

```
void FStreamableHandle::GetLoadedCount(int32 & LoadedCount,int32 & RequestedCount) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354531)

Комментарий исходника

```
Returns number of assets that have completed loading out of initial list, failed loads will count as loaded
```

<a id="sym-1298044"></a>

## FStreamableHandle::ForEachLoadedAsset

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 402 · prototype

```
void FStreamableHandle::ForEachLoadedAsset(CallableT Callable) const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298117)

Комментарий исходника

```
Invokes a callable for each loaded asset if load has succeeded. Some entries will be null if loading failed

@param Callable	Callable object
```

<a id="sym-1298045"></a>

## FStreamableHandle::GetProgress

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 405 · prototype

```
float FStreamableHandle::GetProgress(EStreamableProgressType Type=EStreamableProgressType::Load) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354532)

Комментарий исходника

```
Returns progress as a value between 0.0 and 1.0.
```

<a id="sym-1298046"></a>

## FStreamableHandle::GetLoadProgress

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 408 · function

```
float FStreamableHandle::GetLoadProgress() const
```

Возвращает результат GetProgress с аргументами EStreamableProgressType::Load. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–408

```
408 Возвращает GetProgress(EStreamableProgressType::Load)
```

<a id="sym-1298047"></a>

## FStreamableHandle::GetRelativeDownloadProgress

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 411 · function

```
float FStreamableHandle::GetRelativeDownloadProgress() const
```

Возвращает результат GetProgress с аргументами EStreamableProgressType::DownloadRelative. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает GetProgress(EStreamableProgressType::DownloadRelative)
```

<a id="sym-1298048"></a>

## FStreamableHandle::GetAbsoluteDownloadProgress

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 414 · function

```
float FStreamableHandle::GetAbsoluteDownloadProgress() const
```

Возвращает результат GetProgress с аргументами EStreamableProgressType::DownloadAbsolute. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает GetProgress(EStreamableProgressType::DownloadAbsolute)
```

<a id="sym-1298049"></a>

## FStreamableHandle::GetOwningManager

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 417 · prototype

```
struct:FStreamableManager * FStreamableHandle::GetOwningManager() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354533)

Комментарий исходника

```
Get the StreamableManager for this handle
```

<a id="sym-1298050"></a>

## FStreamableHandle::ExecuteDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 426 · prototype

```
void FStreamableHandle::ExecuteDelegate(const FStreamableDelegateWithHandle & Delegate,TSharedPtr<FStreamableHandle> AssociatedHandle=nullptr,const FStreamableDelegateWithHandle & CancelDelegate=FStreamableDelegateWithHandle ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354552)

Комментарий исходника

```
Calls a StreamableDelegate, this will add to the delayed callback queue depending on s.StreamableDelegateDelayFrames

@param Delegate			Primary delegate to execute
@param AssociatedHandle	Streamable handle associated with this delegate, may be null
@param CancelDelegate	If handle gets cancelled before primary delegate executes, this delegate will be called instead
```

<a id="sym-1298051"></a>

## FStreamableHandle::ExecuteDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 428 · prototype

```
void FStreamableHandle::ExecuteDelegate(FStreamableDelegateWithHandle && Delegate,TSharedPtr<FStreamableHandle> AssociatedHandle=nullptr,FStreamableDelegateWithHandle && CancelDelegate=FStreamableDelegateWithHandle ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354553)

Комментарий исходника

```
Overload taking the Delegate by rvalue. Using this will prevent any copies of FStreamableDelegate from being made if the callback is deferred.
```

<a id="sym-1298052"></a>

## FStreamableHandle::ExecuteDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 437 · prototype

```
void FStreamableHandle::ExecuteDelegate(const FStreamableDelegate & Delegate,TSharedPtr<FStreamableHandle> AssociatedHandle=nullptr,const FStreamableDelegate & CancelDelegate=FStreamableDelegate ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354554)

Комментарий исходника

```
Calls a StreamableDelegate, this will add to the delayed callback queue depending on s.StreamableDelegateDelayFrames

@param Delegate			Primary delegate to execute
@param AssociatedHandle	Streamable handle associated with this delegate, may be null
@param CancelDelegate	If handle gets cancelled before primary delegate executes, this delegate will be called instead
```

<a id="sym-1298053"></a>

## FStreamableHandle::ExecuteDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 439 · prototype

```
void FStreamableHandle::ExecuteDelegate(FStreamableDelegate && Delegate,TSharedPtr<FStreamableHandle> AssociatedHandle=nullptr,FStreamableDelegate && CancelDelegate=FStreamableDelegate ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354555)

Комментарий исходника

```
Overload taking the Delegate by rvalue. Using this will prevent any copies of FStreamableDelegate from being made if the callback is deferred.
```

<a id="sym-1298054"></a>

## FStreamableHandle::FindMatchingHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 449 · prototype

```
TSharedPtr<FStreamableHandle> FStreamableHandle::FindMatchingHandle(TFunction<bool (const FStreamableHandle &)> Predicate) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354556)

Комментарий исходника

```
Return a TSharedPtr of the first handle among this and descendants which satisfies the predicate.

@param Predicate	Conditional applied to each candidate handle
@return Either the first matching handle, or nullptr

@see GetOutermostHandle
```

<a id="sym-1298055"></a>

## FStreamableHandle::CreateCombinedHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 459 · prototype

```
TSharedPtr<FStreamableHandle> FStreamableHandle::CreateCombinedHandle(const TConstArrayView<TSharedPtr<FStreamableHandle>> & OtherHandles)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354557)

Комментарий исходника

```
Creates a new merged handle which contains this handle as well as any external handles.
No delegates are moved, and the new handle is returned for convenience. Parent handles no longer directly track `this`,
but will be correctly linked with the newly merged handle (and `this` handle is a child of the merged hande).

@param OtherHandles	Container of handles which should be merged with this handle
@return Either the new merged handle or nullptr when merging isn't feasible
```

<a id="sym-1298056"></a>

## FStreamableHandle::GetOutermostHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 467 · prototype

```
TSharedPtr<FStreamableHandle> FStreamableHandle::GetOutermostHandle()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354558)

Комментарий исходника

```
Crawls out to the outermost handle and returns it. Since we could have multiple Parent handles, we might have a tie. 
In cases of a tie, the eldest parent handle (so, lower indices) will win.

@return The single parent which is the most outer, or this if no Parent Handle
```

<a id="sym-1298057"></a>

## FStreamableHandle::FindOrAddContextData

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 475 · function

```
T & FStreamableHandle::FindOrAddContextData()
```

Границы Ctags · строки 475–487

```
477 Объявляет — TSharedPtr<T> FoundInternally = FindFirstContextDataOfType<T>();
478 Если (FoundInternally.IsValid())
480   Возвращает *FoundInternally.Get()
483 Объявляет — TSharedPtr<T> FreshlyAdded = MakeShared<T>();
484 Вызывает AddContextData(FreshlyAdded)
486 Возвращает *FreshlyAdded.Get()
```

<a id="sym-1298058"></a>

## FStreamableHandle::AddContextData

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 495 · function

```
void FStreamableHandle::AddContextData(const TSharedPtr<T> & NewData)
```

Передаёт управление AdditionalContextData.Add с аргументами NewData. Сам вызов записан как отдельная инструкция.

AST · строки 495–498

```
497 Вызывает AdditionalContextData.Add(NewData)
```

<a id="sym-1298059"></a>

## FStreamableHandle::FindFirstContextDataOfType

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 507 · function

```
TSharedPtr<T> FStreamableHandle::FindFirstContextDataOfType() const
```

AST · строки 507–518

```
509 Перебор — for (const TSharedPtr<FStreamableHandleContextDataBase>& InternalPtr : AdditionalContextData)
511   Если (InternalPtr.IsValid() && InternalPtr->IsType<T>())
513     Возвращает StaticCastSharedPtr<T>(InternalPtr)
517 Возвращает nullptr
```

<a id="sym-1298060"></a>

## FStreamableHandle::GetContextDataOfType

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 526 · function

```
TArray<TSharedPtr<T>> FStreamableHandle::GetContextDataOfType() const
```

AST · строки 526–539

```
528 Объявляет — TArray<TSharedPtr<T>> OfType;
530 Перебор — for (const TSharedPtr<FStreamableHandleContextDataBase>& InternalPtr : AdditionalContextData)
532   Если (InternalPtr.IsValid() && InternalPtr->IsType<T>())
534     Вызывает OfType.Add(StaticCastSharedPtr<T>(InternalPtr))
538 Возвращает OfType
```

<a id="sym-1298061"></a>

## FStreamableHandle::FPrivateToken::FPrivateToken

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 543 · prototype

```
FStreamableHandle::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 543–543

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1298062"></a>

## FStreamableHandle::FStreamableHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 544 · prototype

```
FStreamableHandle::FStreamableHandle()
```

Явное объявление · строки 544–544

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1298063"></a>

## FStreamableHandle::FStreamableHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 546 · prototype

```
FStreamableHandle::FStreamableHandle(FPrivateToken,UE::FSourceLocation && InLocation)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354512)

<a id="sym-1298064"></a>

## FStreamableHandle::~FStreamableHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 549 · prototype

```
FStreamableHandle::~FStreamableHandle()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354541)

Комментарий исходника

```
Destructor
```

<a id="sym-1298065"></a>

## FStreamableHandle::FStreamableHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 552 · prototype

```
FStreamableHandle::FStreamableHandle(const FStreamableHandle &)
```

Явное объявление · строки 552–552

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1298066"></a>

## FStreamableHandle::operator =

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 553 · prototype

```
FStreamableHandle & FStreamableHandle::operator =(const FStreamableHandle &)
```

Явное объявление · строки 553–553

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1298067"></a>

## FStreamableHandle::IsHandleNameEmptyOrDefault

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 566 · prototype

```
bool FStreamableHandle::IsHandleNameEmptyOrDefault() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354522)

Комментарий исходника

```
Called from self as part of SetDebugNameIfEmptyOrDefault
```

<a id="sym-1298068"></a>

## FStreamableHandle::CompleteLoad

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 569 · prototype

```
void FStreamableHandle::CompleteLoad()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354542)

Комментарий исходника

```
Called from manager to complete the request
```

<a id="sym-1298069"></a>

## FStreamableHandle::AsyncLoadCallbackWrapper

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 572 · prototype

```
void FStreamableHandle::AsyncLoadCallbackWrapper(const FName & PackageName,UPackage * LevelPackage,EAsyncLoadingResult::Type Result,FSoftObjectPath TargetName)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354550)

Комментарий исходника

```
Callback when async load finishes, it's here so we can use a shared pointer for callback safety
```

<a id="sym-1298070"></a>

## FStreamableHandle::NotifyParentsOfCompletion

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 575 · prototype

```
void FStreamableHandle::NotifyParentsOfCompletion()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354543)

Комментарий исходника

```
Notify all parents that a child completed loading
```

<a id="sym-1298071"></a>

## FStreamableHandle::NotifyParentsOfCancellation

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 578 · prototype

```
void FStreamableHandle::NotifyParentsOfCancellation()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354544)

Комментарий исходника

```
Notify all parents that a child was canceled
```

<a id="sym-1298072"></a>

## FStreamableHandle::UpdateCombinedHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 581 · prototype

```
void FStreamableHandle::UpdateCombinedHandle()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354545)

Комментарий исходника

```
Called on meta handle when a child handle has completed/canceled
```

<a id="sym-1298073"></a>

## FStreamableHandle::CallUpdateDelegate

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 584 · prototype

```
void FStreamableHandle::CallUpdateDelegate()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354546)

Комментарий исходника

```
Call to call the update delegate if bound, will propagate to parents
```

<a id="sym-1298074"></a>

## FStreamableHandle::UnbindDelegates

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 587 · prototype

```
void FStreamableHandle::UnbindDelegates()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354547)

Комментарий исходника

```
Unbind all of our delegates, called after a cancel/load
```

<a id="sym-1298075"></a>

## FStreamableHandle::SetError

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 590 · prototype

```
void FStreamableHandle::SetError(const UE::UnifiedError::FError & Error)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354548)

Комментарий исходника

```
Record any errors that occured with this handle
```

<a id="sym-1298076"></a>

## FStreamableHandle::SetErrorOnParents

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 591 · prototype

```
void FStreamableHandle::SetErrorOnParents(const UE::UnifiedError::FError & Error)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354549)

<a id="sym-1298077"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 689 · prototype

```
ENUM_CLASS_FLAGS(EStreamableManagerCombinedHandleOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1298078"></a>

## FStreamableManager::RequestAsyncLoad

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 756 · prototype

```
TSharedPtr<FStreamableHandle> FStreamableManager::RequestAsyncLoad(PathContainerType && TargetsToStream,FuncType && DelegateToCall=FStreamableDelegateWithHandle (),TAsyncLoadPriority Priority=DefaultAsyncLoadPriority,bool bManageActiveHandle=false,bool bStartStalled=false,FString DebugName=FString (),UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1299.md#sym-1298118)

Комментарий исходника

```
This is the primary streamable operation. Requests streaming of one or more target objects. When complete, a delegate function is called. Returns a Streamable Handle.

@param TargetsToStream		Assets to load off disk
@param DelegateToCall		[optional] Delegate to call when load finishes. Will be called on the next tick if asset is already loaded, or many seconds later
@param Priority				[optional] Priority to pass to the streaming system, higher priority will be loaded first
@param bManageActiveHandle	[optional] If true, the manager will keep the streamable handle active until explicitly released
@param bStartStalled			[optional] If true, the handle will start in a stalled state and will not attempt to actually async load until StartStalledHandle is called on it
@param DebugName				[optional] Name of this handle, either FString or anything that can construct FString
@param Location				[optional] Is not intended for direct use, the parameter catches call site source location. That location is used for debug tools output.
```

<a id="sym-1298079"></a>

## FStreamableManager::RequestAsyncLoad

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 772 · prototype

```
TSharedPtr<FStreamableHandle> FStreamableManager::RequestAsyncLoad(FStreamableAsyncLoadParams && Params,FString DebugName=FString (),UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354576)

Комментарий исходника

```
This is the primary streamable operation. Requests streaming of one or more target objects. When complete, a delegate function is called. Returns a Streamable Handle.

@param Params				Load Parameters
@param DebugName				[optional] Name of this handle, either FString or anything that can construct FString, will be reported in debug tools
@param Location				[optional] Is not intended for direct use, the parameter catches call site source location. That location is used for debug tools output.
```

<a id="sym-1298080"></a>

## FStreamableManager::RequestSyncLoad

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 786 · prototype

```
TSharedPtr<FStreamableHandle> FStreamableManager::RequestSyncLoad(PathContainerType && TargetsToStream,bool bManageActiveHandle=false,FString DebugName=FString (),UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1299.md#sym-1298119)

Комментарий исходника

```
Synchronously load a set of assets, and return a handle. This can be very slow and may stall the game thread for several seconds.

@param TargetsToStream		Assets to load off disk
@param bManageActiveHandle	[optional] If true, the manager will keep the streamable handle active until explicitly released
@param DebugName				[optional] Name of this handle, either FString or anything that can construct FString
@param Location				[optional] Is not intended for direct use, the parameter catches call site source location. That location is used for debug tools output.
```

<a id="sym-1298081"></a>

## FStreamableManager::LoadSynchronous

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 800 · prototype

```
UObject * FStreamableManager::LoadSynchronous(const FSoftObjectPath & Target,bool bManageActiveHandle=false,TSharedPtr<FStreamableHandle> * RequestHandlePointer=nullptr,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

Комментарий исходника

```
Synchronously load the referred asset and return the loaded object, or nullptr if it can't be found. This can be very slow and may stall the game thread for several seconds.

@param Target				Specific asset to load off disk
@param bManageActiveHandle	[optional] If true, the manager will keep the streamable handle active until explicitly released
@param RequestHandlePointer	[optional] If non-null, this will set the handle to the handle used to make this request. This useful for later releasing the handle
@param Location				[optional] Is not intended for direct use, the parameter catches call site source location. That location is used for debug tools output.
```

<a id="sym-1298082"></a>

## FStreamableManager::LoadSynchronous

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 808 · function

```
T * FStreamableManager::LoadSynchronous(const FSoftObjectPath & Target,bool bManageActiveHandle=false,TSharedPtr<FStreamableHandle> * RequestHandlePointer=nullptr,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 808–815

```
814 Возвращает Cast<T>(LoadSynchronous(Target, bManageActiveHandle, RequestHandlePointer, MoveTemp(Location)) )
```

<a id="sym-1298083"></a>

## FStreamableManager::LoadSynchronous

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 818 · function

```
T * FStreamableManager::LoadSynchronous(const TSoftObjectPtr<T> & Target,bool bManageActiveHandle=false,TSharedPtr<FStreamableHandle> * RequestHandlePointer=nullptr,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 818–825

```
824 Возвращает Cast<T>(LoadSynchronous(Target.ToSoftObjectPath(), bManageActiveHandle, RequestHandlePointer, MoveTemp(Location)))
```

<a id="sym-1298084"></a>

## FStreamableManager::LoadSynchronous

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 828 · function

```
TSubclassOf<T> FStreamableManager::LoadSynchronous(const TSoftClassPtr<T> & Target,bool bManageActiveHandle=false,TSharedPtr<FStreamableHandle> * RequestHandlePointer=nullptr,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

AST · строки 828–837

```
834 Объявляет — TSubclassOf<T> ReturnClass;
835 Записывает в ReturnClass значение Cast<UClass>(LoadSynchronous(Target.ToSoftObjectPath(), bManageActiveHandle, RequestHandlePointer, MoveTemp(Location)))
836 Возвращает ReturnClass
```

<a id="sym-1298085"></a>

## FStreamableManager::CreateCombinedHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 849 · prototype

```
TSharedPtr<FStreamableHandle> FStreamableManager::CreateCombinedHandle(TConstArrayView<TSharedPtr<FStreamableHandle>> ChildHandles,FString DebugName=FStreamableHandle::HandleDebugName_CombinedHandle,EStreamableManagerCombinedHandleOptions Options=EStreamableManagerCombinedHandleOptions::None,FStreamableAsyncLoadParams && Params=FStreamableAsyncLoadParams{},UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354589)

Комментарий исходника

```
Creates a combined handle, which will wait for other handles to complete before completing.
The child handles will be held as hard references as long as this handle is active.

@param ChildHandles			List of handles to wrap into this one
@param DebugName				[optional] Name of this handle, will be reported in debug tools
@param Options				[optional] Additional flags that let you specify how the combined handle will be constructed
@param Params				[optional] Load Parameters. TargetsToStream, Priority, bManageActiveHandle, bStartStalled and DownloadParams are ignored
@param Location				[optional] Is not intended for direct use, the parameter catches call site source location. That location is used for debug tools output.
```

<a id="sym-1298086"></a>

## FStreamableManager::CreateErrorHandle

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 867 · prototype

```
TSharedPtr<FStreamableHandle> FStreamableManager::CreateErrorHandle(UE::UnifiedError::FError && Error,FStreamableAsyncLoadParams && Params,FString DebugName=FStreamableHandle::HandleDebugName_CombinedHandle,UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-1355.md#sym-1354591)

Комментарий исходника

```
Creates a canceled handle with an error set. Does not do any loading. Does not manage the handle.
Useful in situations where a handle needs to be returned with an error without starting an actual load occuring.

@param Error					The error to set on the handle
@param Params				Load Parameters
@param DownloadParams		Additional Parameters to control downloading
@param DebugName				[optional] Name of this handle, will be reported in debug tools
@param Location				[optional] Is not intended for direct use, the parameter catches call site source location. That location is used for debug tools output.
```

<a id="sym-1298087"></a>

## FStreamableManager::GetActiveHandles

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 881 · prototype

```
bool FStreamableManager::GetActiveHandles(const FSoftObjectPath & Target,TArray<TSharedRef<FStreamableHandle>> & HandleList,bool bOnlyManagedHandles=false) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354592)

Комментарий исходника

```
Gets list of handles that are directly referencing this asset, returns true if any found.
Combined Handles will not be returned by this function.

@param Target					Asset to get active handles for 
@param HandleList				Fill in list of active handles
@param bOnlyManagedHandles		If true, only return handles that are managed by this manager, other active handles are skipped
```

<a id="sym-1298088"></a>

## FStreamableManager::AreAllAsyncLoadsComplete

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 884 · prototype

```
bool FStreamableManager::AreAllAsyncLoadsComplete() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354585)

Комментарий исходника

```
Returns true if all pending async loads have finished for all targets
```

<a id="sym-1298089"></a>

## FStreamableManager::IsAsyncLoadComplete

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 887 · prototype

```
bool FStreamableManager::IsAsyncLoadComplete(const FSoftObjectPath & Target) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354586)

Комментарий исходника

```
Returns true if all pending async loads have finished for this target
```

<a id="sym-1298090"></a>

## FStreamableManager::Unload

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 890 · prototype

```
void FStreamableManager::Unload(const FSoftObjectPath & Target)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354588)

Комментарий исходника

```
This will release any managed active handles pointing to the target soft object path, even if they include other requested assets in the same load
```

<a id="sym-1298091"></a>

## FStreamableManager::ResolveRedirects

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 893 · prototype

```
FSoftObjectPath FStreamableManager::ResolveRedirects(const FSoftObjectPath & Target) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354593)

Комментарий исходника

```
Checks for any redirectors that were previously loaded, and returns the redirected target if found. This will not handle redirects that it doesn't yet know about
```

<a id="sym-1298092"></a>

## FStreamableManager::GetManagerName

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 896 · prototype

```
const FString & FStreamableManager::GetManagerName() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354566)

Комментарий исходника

```
Returns the debug name for this manager
```

<a id="sym-1298093"></a>

## FStreamableManager::SetManagerName

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 899 · prototype

```
void FStreamableManager::SetManagerName(FString InName)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354567)

Комментарий исходника

```
Modifies the debug name of this manager, used for debugging GC references
```

<a id="sym-1298094"></a>

## FStreamableManager::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 902 · prototype

```
void FStreamableManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354565)

Комментарий исходника

```
Add referenced objects to stop them from GCing
```

<a id="sym-1298095"></a>

## FStreamableManager::GetReferencerName

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 903 · function

```
FString FStreamableManager::GetReferencerName() const
```

AST · строки 903–903

```
903 Возвращает ManagerName
```

<a id="sym-1298096"></a>

## FStreamableManager::GetReferencerPropertyName

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 904 · prototype

```
bool FStreamableManager::GetReferencerPropertyName(UObject * Object,FString & OutPropertyName) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354568)

<a id="sym-1298097"></a>

## FStreamableManager::FStreamableManager

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 906 · prototype

```
FStreamableManager::FStreamableManager()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354562)

<a id="sym-1298098"></a>

## FStreamableManager::~FStreamableManager

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 907 · prototype

```
FStreamableManager::~FStreamableManager()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354563)

<a id="sym-1298099"></a>

## FStreamableManager::FStreamableManager

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 910 · prototype

```
FStreamableManager::FStreamableManager(const FStreamableManager &)
```

Явное объявление · строки 910–910

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1298100"></a>

## FStreamableManager::operator =

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 911 · prototype

```
FStreamableManager & FStreamableManager::operator =(const FStreamableManager &)
```

Явное объявление · строки 911–911

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1298101"></a>

## FStreamableManager::RemoveReferencedAsset

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 916 · prototype

```
void FStreamableManager::RemoveReferencedAsset(const FSoftObjectPath & Target,TSharedRef<FStreamableHandle> Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354584)

<a id="sym-1298102"></a>

## FStreamableManager::StartHandleRequests

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 917 · prototype

```
void FStreamableManager::StartHandleRequests(TSharedRef<FStreamableHandle> Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354578)

<a id="sym-1298103"></a>

## FStreamableManager::GetAsyncLoadRequestIds

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 918 · prototype

```
TArray<int32> FStreamableManager::GetAsyncLoadRequestIds(TSharedRef<FStreamableHandle> Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354579)

<a id="sym-1298104"></a>

## FStreamableManager::FindInMemory

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 919 · prototype

```
void FStreamableManager::FindInMemory(FSoftObjectPath & InOutTarget,struct FStreamable * Existing,UPackage * Package=nullptr)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354581)

<a id="sym-1298105"></a>

## FStreamableManager::HandleLoadedRedirector

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 920 · prototype

```
FSoftObjectPath FStreamableManager::HandleLoadedRedirector(UObjectRedirector * LoadedRedirector,FSoftObjectPath RequestedPath,struct FStreamable * RequestedStreamable)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354594)

<a id="sym-1298106"></a>

## FStreamableManager::FindStreamable

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 921 · prototype

```
struct:FStreamable * FStreamableManager::FindStreamable(const FSoftObjectPath & Target) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354569)

<a id="sym-1298107"></a>

## FStreamableManager::StreamInternal

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 922 · prototype

```
struct:FStreamable * FStreamableManager::StreamInternal(const FSoftObjectPath & Target,TAsyncLoadPriority Priority,TSharedRef<FStreamableHandle> Handle,TSharedRef<IStreamableAsyncLoader> AsyncLoader)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354570)

<a id="sym-1298108"></a>

## FStreamableManager::CancelJITLoadsRecursively

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 924 · prototype

```
void FStreamableManager::CancelJITLoadsRecursively(TSharedRef<FStreamableHandle> Handle)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354574)

<a id="sym-1298109"></a>

## FStreamableManager::GetStreamed

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 926 · prototype

```
UObject * FStreamableManager::GetStreamed(const FSoftObjectPath & Target) const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354587)

<a id="sym-1298110"></a>

## FStreamableManager::CheckCompletedRequests

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 927 · prototype

```
void FStreamableManager::CheckCompletedRequests(const FSoftObjectPath & Target,struct FStreamable * Existing)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354583)

<a id="sym-1298111"></a>

## FStreamableManager::OnPreGarbageCollect

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 929 · prototype

```
void FStreamableManager::OnPreGarbageCollect()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354564)

<a id="sym-1298112"></a>

## FStreamableManager::AsyncLoadCallback

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 930 · prototype

```
void FStreamableManager::AsyncLoadCallback(FSoftObjectPath Request,UPackage * Package,const TOptional<UE::UnifiedError::FError> AsyncLoadError)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354582)

<a id="sym-1298113"></a>

## FStreamableManager::ShouldStripDebugName

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 932 · prototype

```
bool FStreamableManager::ShouldStripDebugName()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354575)

<a id="sym-1298114"></a>

## FStreamableManager::RequestSyncLoadInternal

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 933 · prototype

```
TSharedPtr<FStreamableHandle> FStreamableManager::RequestSyncLoadInternal(TArray<FSoftObjectPath> && TargetsToStream,bool bManageActiveHandle,FString && DebugName,UE::FSourceLocation && Location)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354577)

<a id="sym-1298115"></a>

## FStreamableManager::FRedirectedPath::FRedirectedPath

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 948 · function

```
FStreamableManager::FRedirectedPath::FRedirectedPath()
```

AST · строки 948–948

```
948 Инициализирует — : LoadedRedirector(nullptr)
948 Пустое тело функции.
```

<a id="sym-1298116"></a>

## FStreamableManager::FRedirectedPath::FRedirectedPath

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 949 · function

```
FStreamableManager::FRedirectedPath::FRedirectedPath(const FSoftObjectPath & InNewPath,UObjectRedirector * InLoadedRedirector)
```

AST · строки 949–949

```
949 Инициализирует — : NewPath(InNewPath),LoadedRedirector(InLoadedRedirector)
949 Пустое тело функции.
```

<a id="sym-1298117"></a>

## FStreamableHandle::ForEachLoadedAsset

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 968 · function

```
void FStreamableHandle::ForEachLoadedAsset(CallableT Callable) const
```

AST · строки 968–1002

```
970 Если (HasLoadCompleted())
972   Перебор — for (const FSoftObjectPath& Ref : RequestedAssets)
975     Если (IsActive())
977       Вызывает Invoke(Callable, OwningManager->GetStreamed(Ref))
979     Иначе
981       Вызывает Invoke(Callable, Ref.ResolveObject())
986   Перебор — for (const TSharedPtr<FStreamableHandle>& ChildHandle : ChildHandles)
988     Перебор — for (const FSoftObjectPath& Ref : ChildHandle->RequestedAssets)
991       Если (IsActive())
993         Вызывает Invoke(Callable, OwningManager->GetStreamed(Ref))
995       Иначе
997         Вызывает Invoke(Callable, Ref.ResolveObject())
```

<a id="sym-1298118"></a>

## FStreamableManager::RequestAsyncLoad

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 1005 · function

```
TSharedPtr<FStreamableHandle> FStreamableManager::RequestAsyncLoad(PathContainerType && TargetsToStream,FuncType && Callback,TAsyncLoadPriority Priority,bool bManageActiveHandle,bool bStartStalled,FString DebugName,UE::FSourceLocation Location)
```

AST · строки 1005–1049

```
1014 Объявляет — FStreamableAsyncLoadParams Params;
1015 Записывает в Params.TargetsToStream значение TArray<FSoftObjectPath>{ Forward<PathContainerType>(TargetsToStream) }
1017 Если (std::is_constructible_v<FStreamableDelegateWithHandle, FuncType>)
1019   Записывает в Params.OnComplete значение FStreamableDelegateWithHandle(Forward<FuncType>(Callback))
1021 Иначе
1021   Если (std::is_constructible_v<FStreamableDelegate, FuncType>)
1023     Записывает в Params.OnComplete значение UE::StreamableManager::Private::WrapDelegate( FStreamableDelegate(Forward<FuncType>(Callback)))
1026   Иначе
1026     Если (std::is_invocable_v<FuncType, TSharedPtr<FStreamableHandle>>)
1028       Записывает в Params.OnComplete значение FStreamableDelegateWithHandle::CreateLambda(Forward<FuncType>(Callback))
1030     Иначе
1030       Если (std::is_invocable_v<FuncType>)
1032         Записывает в Params.OnComplete значение UE::StreamableManager::Private::WrapDelegate( FStreamableDelegate::CreateLambda(Forward<FuncType>(Callback)))
1035       Иначе
1038         Операция — static_assert(UE::StreamableManager::Private::always_false_v<FuncType>, "Cannot bind callback");
1041 Записывает в Params.Priority значение Priority
1042 Записывает в Params.bManageActiveHandle значение bManageActiveHandle
1043 Записывает в Params.bStartStalled значение bStartStalled
1045 Возвращает RequestAsyncLoad( MoveTemp(Params), MoveTemp(DebugName), MoveTemp(Location))
```

<a id="sym-1298119"></a>

## FStreamableManager::RequestSyncLoad

Source/Runtime/Engine/Classes/Engine/StreamableManager.h, строка 1052 · function

```
TSharedPtr<FStreamableHandle> FStreamableManager::RequestSyncLoad(PathContainerType && TargetsToStream,bool bManageActiveHandle,FString DebugName,UE::FSourceLocation Location)
```

AST · строки 1052–1063

```
1058 Возвращает RequestSyncLoadInternal( TArray<FSoftObjectPath>{ Forward<PathContainerType>(TargetsToStream) }, bManageActiveHandle, MoveTemp(DebugName), MoveTemp(Location))
```

<a id="sym-1298120"></a>

## UStreamableRenderAsset::~UStreamableRenderAsset

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 45 · prototype

```
UStreamableRenderAsset::~UStreamableRenderAsset()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354597)

Комментарий исходника

```
Destructor
```

<a id="sym-1298121"></a>

## UStreamableRenderAsset::GetLODGroupForStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 48 · function

```
int32 UStreamableRenderAsset::GetLODGroupForStreaming() const
```

AST · строки 48–51

```
50 Возвращает 0
```

<a id="sym-1298122"></a>

## UStreamableRenderAsset::CalcCumulativeLODSize

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 53 · function

```
int32 UStreamableRenderAsset::CalcCumulativeLODSize(int32 NumLODs) const
```

AST · строки 53–57

```
55 Вызывает STREAMABLERENDERASSET_NODEFAULT(CalcCumulativeLODSize)
56 Возвращает -1
```

<a id="sym-1298123"></a>

## UStreamableRenderAsset::GetMipIoFilenameHash

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 59 · function

```
FIoFilenameHash UStreamableRenderAsset::GetMipIoFilenameHash(const int32 MipIndex) const
```

AST · строки 59–63

```
61 Вызывает STREAMABLERENDERASSET_NODEFAULT(GetMipIoFilenameHash)
62 Возвращает INVALID_IO_FILENAME_HASH
```

<a id="sym-1298124"></a>

## UStreamableRenderAsset::DoesMipDataExist

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 65 · function

```
bool UStreamableRenderAsset::DoesMipDataExist(const int32 MipIndex) const
```

AST · строки 65–69

```
67 Вызывает STREAMABLERENDERASSET_NODEFAULT(DoesMipDataExist)
68 Возвращает false
```

<a id="sym-1298125"></a>

## UStreamableRenderAsset::CancelPendingStreamingRequest

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 72 · prototype

```
void UStreamableRenderAsset::CancelPendingStreamingRequest()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354609)

Комментарий исходника

```
Tries to cancel a pending LOD change request. Requests cannot be canceled if they are in the finalization phase.
```

<a id="sym-1298126"></a>

## UStreamableRenderAsset::HasPendingInitOrStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 75 · prototype

```
bool UStreamableRenderAsset::HasPendingInitOrStreaming() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354610)

Комментарий исходника

```
Whether a stream in / out request is pending. Only one request can exists at anytime for a streamable asset. This also includes the resource initialization!
```

<a id="sym-1298127"></a>

## UStreamableRenderAsset::HasPendingInitOrStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 78 · function

```
bool UStreamableRenderAsset::HasPendingInitOrStreaming(bool) const
```

Возвращает результат HasPendingInitOrStreaming без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает HasPendingInitOrStreaming()
```

<a id="sym-1298128"></a>

## UStreamableRenderAsset::IsPendingStreamingRequestLocked

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 84 · prototype

```
bool UStreamableRenderAsset::IsPendingStreamingRequestLocked() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354611)

Комментарий исходника

```
Whether there is a pending update and it is locked within an update step. Used to prevent dealocks in SuspendRenderAssetStreaming().
```

<a id="sym-1298129"></a>

## UStreamableRenderAsset::StreamOut

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 92 · function

```
bool UStreamableRenderAsset::StreamOut(int32 NewMipCount)
```

AST · строки 92–96

```
94 Вызывает STREAMABLERENDERASSET_NODEFAULT(StreamOut)
95 Возвращает false
```

<a id="sym-1298130"></a>

## UStreamableRenderAsset::StreamIn

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 105 · function

```
bool UStreamableRenderAsset::StreamIn(int32 NewMipCount,bool bHighPrio)
```

AST · строки 105–109

```
107 Вызывает STREAMABLERENDERASSET_NODEFAULT(StreamIn)
108 Возвращает false
```

<a id="sym-1298131"></a>

## UStreamableRenderAsset::InvalidateLastRenderTimeForStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 115 · function

```
void UStreamableRenderAsset::InvalidateLastRenderTimeForStreaming()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1298132"></a>

## UStreamableRenderAsset::GetLastRenderTimeForStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 122 · function

```
float UStreamableRenderAsset::GetLastRenderTimeForStreaming() const
```

AST · строки 122–122

```
122 Возвращает FLT_MAX
```

<a id="sym-1298133"></a>

## UStreamableRenderAsset::ShouldMipLevelsBeForcedResident

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 129 · function

```
bool UStreamableRenderAsset::ShouldMipLevelsBeForcedResident() const
```

AST · строки 129–134

```
131 Возвращает bGlobalForceMipLevelsToBeResident || bForceMiplevelsToBeResident || ForceMipLevelsToBeResidentTimestamp >= FApp::GetCurrentTime()
```

<a id="sym-1298134"></a>

## UStreamableRenderAsset::RegisterMipLevelChangeCallback

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 144 · prototype

```
void UStreamableRenderAsset::RegisterMipLevelChangeCallback(IPrimitiveComponent * Component,int32 LODIdx,float TimeoutSecs,bool bOnStreamIn,FLODStreamingCallback && Callback)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354598)

Комментарий исходника

```
Register a callback to get notified when a certain mip or LOD is resident or evicted.
@param Component The context component
@param LODIdx The mip or LOD level to wait for
@param TimeoutSecs Timeout in seconds
@param bOnStreamIn Whether to get notified when the specified level is resident or evicted
@param Callback The callback to call
```

<a id="sym-1298135"></a>

## UStreamableRenderAsset::RegisterMipLevelChangeCallback

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 155 · prototype

```
void UStreamableRenderAsset::RegisterMipLevelChangeCallback(IPrimitiveComponent * Component,float TimeoutStartSecs,FLODStreamingCallback && CallbackStreamingStart,float TimeoutDoneSecs,FLODStreamingCallback && CallbackStreamingDone)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354599)

Комментарий исходника

```
Register a set of callbacks to get notified when new mips/LODs start streaming in and when streaming is complete.
If the target mips/LODs are already streamed in, CallbackStreamingDone is called immediately and CallbackStreamingStart is not called.
@param Component The context component
@param TimeoutStartSecs Timeout in seconds for streaming to start
@param CallbackStreamingStart The callback to call when the streamer begins changing LOD/mip target. This callback will not be called if the asset is not streamable, or is already streamed in
@param TimeoutDoneSecs Timeout in seconds for streaming to be done
@param CallbackStreamingDone The callback to call when the desired mip/LOD level has been streamed in or when the timeout period has elapsed. This callback will not be called if the start timeout has expired.
```

<a id="sym-1298136"></a>

## UStreamableRenderAsset::RemoveMipLevelChangeCallback

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 161 · prototype

```
void UStreamableRenderAsset::RemoveMipLevelChangeCallback(IPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354600)

Комментарий исходника

```
Remove mip level change callbacks registered by a component.
@param Component The context component
```

<a id="sym-1298137"></a>

## UStreamableRenderAsset::RemoveMipLevelChangeCallback

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 162 · prototype

```
void UStreamableRenderAsset::RemoveMipLevelChangeCallback(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354601)

<a id="sym-1298138"></a>

## UStreamableRenderAsset::RemoveAllMipLevelChangeCallbacks

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 167 · prototype

```
void UStreamableRenderAsset::RemoveAllMipLevelChangeCallbacks()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354602)

Комментарий исходника

```
Not thread safe and must be called on GT timeline but not necessarily on GT (e.g. ParallelFor called from GT).
```

<a id="sym-1298139"></a>

## UStreamableRenderAsset::TickMipLevelChangeCallbacks

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 173 · prototype

```
void UStreamableRenderAsset::TickMipLevelChangeCallbacks(TArray<UStreamableRenderAsset * > * DeferredTickCBAssets)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354603)

Комментарий исходника

```
Invoke registered mip level change callbacks.
@param DeferredTickCBAssets Non-null if not called on GT. An array that collects assets with CBs that need to be called later on GT
```

<a id="sym-1298140"></a>

## UStreamableRenderAsset::SetForceMipLevelsToBeResident

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 181 · prototype

```
void UStreamableRenderAsset::SetForceMipLevelsToBeResident(float Seconds,int32 CinematicLODGroupMask=0)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354608)

Комментарий исходника

```
Tells the streaming system that it should force all mip-levels to be resident for a number of seconds.
@param Seconds					Duration in seconds
@param CinematicTextureGroups	Bitfield indicating which texture groups that use extra high-resolution mips
```

<a id="sym-1298141"></a>

## UStreamableRenderAsset::GetCachedLODBias

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 188 · function

```
int32 UStreamableRenderAsset::GetCachedLODBias() const
```

AST · строки 188–191

```
190 Возвращает 0
```

<a id="sym-1298142"></a>

## UStreamableRenderAsset::GetStreamableResourceState

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 194 · function

```
const FStreamableRenderResourceState & UStreamableRenderAsset::GetStreamableResourceState() const
```

Границы Ctags · строки 194–197

```
196 Возвращает CachedSRRState
```

<a id="sym-1298143"></a>

## UStreamableRenderAsset::RenderResourceSupportsStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 200 · function

```
bool UStreamableRenderAsset::RenderResourceSupportsStreaming() const
```

AST · строки 200–200

```
200 Возвращает CachedSRRState.bSupportsStreaming && CachedSRRState.MaxNumLODs > CachedSRRState.NumNonStreamingLODs
```

<a id="sym-1298144"></a>

## UStreamableRenderAsset::GetCachedNumWantedLODs

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 204 · function

```
uint8 UStreamableRenderAsset::GetCachedNumWantedLODs() const
```

AST · строки 204–204

```
204 Возвращает CachedNumWantedLODs
```

<a id="sym-1298145"></a>

## UStreamableRenderAsset::IsStreamable

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 208 · function

```
bool UStreamableRenderAsset::IsStreamable() const
```

Результат определяет оператор != для левого операнда StreamingIndex и правого операнда INDEX_NONE.

AST · строки 208–208

```
208 Возвращает StreamingIndex != INDEX_NONE
```

<a id="sym-1298146"></a>

## UStreamableRenderAsset::LinkStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 211 · prototype

```
void UStreamableRenderAsset::LinkStreaming()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354612)

Комментарий исходника

```
Links texture to the texture streaming manager.
```

<a id="sym-1298147"></a>

## UStreamableRenderAsset::UnlinkStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 213 · prototype

```
void UStreamableRenderAsset::UnlinkStreaming()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354613)

Комментарий исходника

```
Unlinks texture from the texture streaming manager.
```

<a id="sym-1298148"></a>

## UStreamableRenderAsset::IsFullyStreamedIn

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 216 · prototype

```
bool UStreamableRenderAsset::IsFullyStreamedIn()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354614)

Комментарий исходника

```
Whether all miplevels of this texture have been fully streamed in, LOD settings permitting. Note that if optional mips are not mounted it will always return false.
```

<a id="sym-1298149"></a>

## UStreamableRenderAsset::GetStreamingIndex

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 218 · function

```
int32 UStreamableRenderAsset::GetStreamingIndex() const
```

AST · строки 218–218

```
218 Возвращает StreamingIndex
```

<a id="sym-1298150"></a>

## UStreamableRenderAsset::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 225 · prototype

```
UStreamableRenderAsset::FRIEND_ENUM_CLASS_FLAGS(ETickStreamingFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1298151"></a>

## UStreamableRenderAsset::WaitForPendingInitOrStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 228 · prototype

```
void UStreamableRenderAsset::WaitForPendingInitOrStreaming(ETickStreamingFlags Flags=ETickStreamingFlags::None)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354615)

Комментарий исходника

```
Wait for any pending operation (like InitResource and Streaming) to complete.
```

<a id="sym-1298152"></a>

## UStreamableRenderAsset::WaitForStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 231 · prototype

```
void UStreamableRenderAsset::WaitForStreaming(ETickStreamingFlags Flags=ETickStreamingFlags::None)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354616)

Комментарий исходника

```
Wait for any pending operation and make sure that the asset streamer has performed requested ops on this asset.
```

<a id="sym-1298153"></a>

## UStreamableRenderAsset::TickStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 233 · prototype

```
void UStreamableRenderAsset::TickStreaming(ETickStreamingFlags Flags=ETickStreamingFlags::None,TArray<UStreamableRenderAsset * > * DeferredTickCBAssets=nullptr)
```

[Разбор связанной реализации](symbols-1355.md#sym-1354607)

<a id="sym-1298154"></a>

## UStreamableRenderAsset::WaitForPendingInitOrStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 236 · function

```
void UStreamableRenderAsset::WaitForPendingInitOrStreaming(bool)
```

Передаёт управление WaitForPendingInitOrStreaming с аргументами ETickStreamingFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает WaitForPendingInitOrStreaming(ETickStreamingFlags::None)
```

<a id="sym-1298155"></a>

## UStreamableRenderAsset::WaitForPendingInitOrStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 242 · function

```
void UStreamableRenderAsset::WaitForPendingInitOrStreaming(bool,bool bSendCompletionEvents)
```

Передаёт управление WaitForPendingInitOrStreaming с аргументами bSendCompletionEvents ? ETickStreamingFlags::SendCompletionEvents : ETickStreamingFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 242–247

```
244 Вызывает WaitForPendingInitOrStreaming(bSendCompletionEvents ? ETickStreamingFlags::SendCompletionEvents : ETickStreamingFlags::None)
```

<a id="sym-1298156"></a>

## UStreamableRenderAsset::WaitForStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 250 · function

```
void UStreamableRenderAsset::WaitForStreaming(bool)
```

Передаёт управление WaitForStreaming с аргументами ETickStreamingFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает WaitForStreaming(ETickStreamingFlags::None)
```

<a id="sym-1298157"></a>

## UStreamableRenderAsset::WaitForStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 256 · function

```
void UStreamableRenderAsset::WaitForStreaming(bool,bool bSendCompletionEvents)
```

Передаёт управление WaitForStreaming с аргументами bSendCompletionEvents ? ETickStreamingFlags::SendCompletionEvents : ETickStreamingFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 256–261

```
258 Вызывает WaitForStreaming(bSendCompletionEvents ? ETickStreamingFlags::SendCompletionEvents : ETickStreamingFlags::None)
```

<a id="sym-1298158"></a>

## UStreamableRenderAsset::TickStreaming

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 264 · function

```
void UStreamableRenderAsset::TickStreaming(bool bSendCompletionEvents,TArray<UStreamableRenderAsset * > * DeferredTickCBAssets=nullptr)
```

Передаёт управление TickStreaming с аргументами bSendCompletionEvents ? ETickStreamingFlags::SendCompletionEvents : ETickStreamingFlags::None, DeferredTickCBAssets. Сам вызов записан как отдельная инструкция.

AST · строки 264–270

```
266 Вызывает TickStreaming(bSendCompletionEvents ? ETickStreamingFlags::SendCompletionEvents : ETickStreamingFlags::None, DeferredTickCBAssets)
```

<a id="sym-1298159"></a>

## UStreamableRenderAsset::GetRenderAssetType

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 272 · function

```
EStreamableRenderAssetType UStreamableRenderAsset::GetRenderAssetType() const
```

AST · строки 272–272

```
272 Возвращает EStreamableRenderAssetType::None
```

<a id="sym-1298160"></a>

## UStreamableRenderAsset::BeginDestroy

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 274 · prototype

```
void UStreamableRenderAsset::BeginDestroy()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354617)

<a id="sym-1298161"></a>

## UStreamableRenderAsset::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 275 · prototype

```
bool UStreamableRenderAsset::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1355.md#sym-1354620)

<a id="sym-1298162"></a>

## UStreamableRenderAsset::GetNoRefStreamingLODBias

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 277 · function

```
const FPerQualityLevelInt & UStreamableRenderAsset::GetNoRefStreamingLODBias() const
```

Границы Ctags · строки 277–280

```
279 Возвращает NoRefStreamingLODBias
```

<a id="sym-1298163"></a>

## UStreamableRenderAsset::SetNoRefStreamingLODBias

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 282 · function

```
void UStreamableRenderAsset::SetNoRefStreamingLODBias(FPerQualityLevelInt NewValue)
```

AST · строки 282–285

```
284 Записывает в NoRefStreamingLODBias значение MoveTemp(NewValue)
```

<a id="sym-1298164"></a>

## UStreamableRenderAsset::GetCurrentNoRefStreamingLODBias

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 287 · prototype

```
int32 UStreamableRenderAsset::GetCurrentNoRefStreamingLODBias() const
```

[Разбор связанной реализации](symbols-1355.md#sym-1354621)

<a id="sym-1298165"></a>

## UStreamableRenderAsset::HasPendingRenderResourceInitialization

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 292 · function

```
bool UStreamableRenderAsset::HasPendingRenderResourceInitialization() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 292–292

```
292 Возвращает false
```

<a id="sym-1298166"></a>

## UStreamableRenderAsset::HasPendingLODTransition

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 295 · function

```
bool UStreamableRenderAsset::HasPendingLODTransition() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 295–295

```
295 Возвращает false
```

<a id="sym-1298167"></a>

## UStreamableRenderAsset::FLODStreamingCallbackPayload::FLODStreamingCallbackPayload

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 308 · function

```
UStreamableRenderAsset::FLODStreamingCallbackPayload::FLODStreamingCallbackPayload(IPrimitiveComponent * InComponent,double InDeadlineDone,int32 ExpectedResidentMips,bool bInOnStreamIn,FLODStreamingCallback && InCallbackStreamingDone)
```

AST · строки 308–317

```
309 Инициализирует — : Component(InComponent) , DeadlineStart(InDeadlineDone) , DeadlineDone(InDeadlineDone) , ExpectedResidentMips(ExpectedResidentMips) , bOnStreamIn(bInOnStreamIn) , bIsExpectedResidentMipPayload(true) , CallbackStart() , CallbackDone(MoveTemp(InCallbackStreamingDone))
317 Пустое тело функции.
```

<a id="sym-1298168"></a>

## UStreamableRenderAsset::FLODStreamingCallbackPayload::FLODStreamingCallbackPayload

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 319 · function

```
UStreamableRenderAsset::FLODStreamingCallbackPayload::FLODStreamingCallbackPayload(IPrimitiveComponent * InComponent,double InDeadlineStart,FLODStreamingCallback && InCallbackStreamingStart,double InDeadlineDone,FLODStreamingCallback && InCallbackStreamingDone)
```

AST · строки 319–328

```
320 Инициализирует — : Component(InComponent) , DeadlineStart(InDeadlineStart) , DeadlineDone(InDeadlineDone) , ExpectedResidentMips() , bOnStreamIn() , bIsExpectedResidentMipPayload(false) , CallbackStart(MoveTemp(InCallbackStreamingStart)) , CallbackDone(MoveTemp(InCallbackStreamingDone))
328 Пустое тело функции.
```

<a id="sym-1298169"></a>

## UStreamableRenderAsset::GetSSAMAssetHandle

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 365 · function

```
FSSAMAssetHandle UStreamableRenderAsset::GetSSAMAssetHandle() const
```

AST · строки 365–368

```
367 Возвращает SSAMAssetHandle
```

<a id="sym-1298170"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/StreamableRenderAsset.h, строка 413 · prototype

```
ENUM_CLASS_FLAGS(UStreamableRenderAsset::ETickStreamingFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1298171"></a>

## FSubsurfaceProfileStruct::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 29 · prototype

```
FSubsurfaceProfileStruct::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1298172"></a>

## FSubsurfaceProfileStruct::FSubsurfaceProfileStruct

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 139 · function

```
FSubsurfaceProfileStruct::FSubsurfaceProfileStruct()
```

AST · строки 139–164

```
142 Записывает в ScatterRadius значение 1.2f
143 Записывает в SubsurfaceColor значение FLinearColor(0.48f, 0.41f, 0.28f)
144 Записывает в FalloffColor значение FLinearColor(1.0f, 0.37f, 0.3f)
145 Записывает в BoundaryColorBleed значение FLinearColor::White
146 Записывает в ExtinctionScale значение 1.0f
147 Записывает в ScatteringDistribution значение 0.93f
148 Записывает в NormalScale значение 0.08f
149 Записывает в IOR значение 1.55f
150 Записывает в Roughness0 значение 0.75f
151 Записывает в Roughness1 значение 1.30f
152 Записывает в LobeMix значение 0.85f
153 Записывает в bEnableBurley значение false
155 Записывает в SurfaceAlbedo значение FLinearColor(0.91058f,0.338275f,0.2718f)
156 Записывает в MeanFreePathColor значение FLinearColor(1.0f,0.1983f/2.229f,0.1607f/2.229f)
157 Записывает в MeanFreePathDistance значение 1.2f*2.229f
158 Записывает в WorldUnitScale значение 0.1f
159 Записывает в TransmissionTintColor значение FLinearColor(1.0f, 1.0f, 1.0f)
160 Записывает в Tint значение FLinearColor(1.0f, 1.0f, 1.0f)
161 Записывает в Implementation значение ESubsurfaceImplementationTechniqueHint::SIH_AFIS
162 Записывает в bEnableMeanFreePath значение false
163 Записывает в DistanceScale значение 1.0f
```

<a id="sym-1298173"></a>

## FSubsurfaceProfileStruct::Invalidate

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 166 · function

```
void FSubsurfaceProfileStruct::Invalidate()
```

AST · строки 166–169

```
168 Записывает в *this значение FSubsurfaceProfileStruct()
```

<a id="sym-1298174"></a>

## USubsurfaceProfile::BeginDestroy

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 188 · prototype

```
void USubsurfaceProfile::BeginDestroy()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348609)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1298175"></a>

## USubsurfaceProfile::PostDuplicate

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 189 · prototype

```
void USubsurfaceProfile::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348613)

<a id="sym-1298176"></a>

## USubsurfaceProfile::Serialize

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 190 · prototype

```
void USubsurfaceProfile::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348615)

<a id="sym-1298177"></a>

## USubsurfaceProfile::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 192 · prototype

```
void USubsurfaceProfile::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348611)

<a id="sym-1298178"></a>

## USubsurfaceProfile::PostLoad

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 196 · prototype

```
void USubsurfaceProfile::PostLoad()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348614)

Комментарий исходника

```
Upgrade parameters from Separable to Burley.
```

<a id="sym-1298179"></a>

## FSubsurfaceProfileTexture::FSubsurfaceProfileTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 205 · prototype

```
FSubsurfaceProfileTexture::FSubsurfaceProfileTexture()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348564)

Комментарий исходника

```
constructor
```

<a id="sym-1298180"></a>

## FSubsurfaceProfileTexture::~FSubsurfaceProfileTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 208 · prototype

```
FSubsurfaceProfileTexture::~FSubsurfaceProfileTexture()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348565)

Комментарий исходника

```
destructor
```

<a id="sym-1298181"></a>

## FSubsurfaceProfileTexture::AddOrUpdateProfile

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 212 · function

```
int32 FSubsurfaceProfileTexture::AddOrUpdateProfile(const FSubsurfaceProfileStruct Settings,const USubsurfaceProfile * Profile)
```

AST · строки 212–228

```
214 Вызывает check(Profile)
216 Объявляет — int32 AllocationId = FindAllocationId(Profile);
218 Если (AllocationId != -1)
220   Вызывает UpdateProfile(AllocationId, Settings)
222 Иначе
224   Записывает в AllocationId значение AddProfile(Settings, Profile)
227 Возвращает AllocationId
```

<a id="sym-1298182"></a>

## FSubsurfaceProfileTexture::AddProfile

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 233 · prototype

```
int32 FSubsurfaceProfileTexture::AddProfile(const FSubsurfaceProfileStruct Settings,const USubsurfaceProfile * InProfile)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348566)

Комментарий исходника

```
O(n) n is a small number
@param InProfile must not be 0, game thread pointer, do not dereference, only for comparison
@return AllocationId -1: no allocation, should be deallocated with DeallocateSubsurfaceProfile()
```

<a id="sym-1298183"></a>

## FSubsurfaceProfileTexture::RemoveProfile

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 236 · prototype

```
void FSubsurfaceProfileTexture::RemoveProfile(const USubsurfaceProfile * InProfile)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348567)

Комментарий исходника

```
O(n) to find the element, n is the SSProfile count and usually quite small
```

<a id="sym-1298184"></a>

## FSubsurfaceProfileTexture::UpdateProfile

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 239 · function

```
void FSubsurfaceProfileTexture::UpdateProfile(const FSubsurfaceProfileStruct Settings,const USubsurfaceProfile * Profile)
```

AST · строки 239–239

```
239 Объявляет — int32 AllocationId = FindAllocationId(Profile);
239 Вызывает UpdateProfile(AllocationId, Settings)
```

<a id="sym-1298185"></a>

## FSubsurfaceProfileTexture::UpdateProfile

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 242 · prototype

```
void FSubsurfaceProfileTexture::UpdateProfile(int32 AllocationId,const FSubsurfaceProfileStruct Settings)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348568)

Комментарий исходника

```
@param InProfile must not be 0, game thread pointer, do not dereference, only for comparison
```

<a id="sym-1298186"></a>

## FSubsurfaceProfileTexture::GetTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 245 · prototype

```
struct:IPooledRenderTarget * FSubsurfaceProfileTexture::GetTexture(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348570)

Комментарий исходника

```
@return can be 0 if there is no SubsurfaceProfile
```

<a id="sym-1298187"></a>

## FSubsurfaceProfileTexture::GetTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 246 · prototype

```
struct:IPooledRenderTarget * FSubsurfaceProfileTexture::GetTexture()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348569)

<a id="sym-1298188"></a>

## FSubsurfaceProfileTexture::GetSSProfilesPreIntegratedTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 248 · prototype

```
struct:IPooledRenderTarget * FSubsurfaceProfileTexture::GetSSProfilesPreIntegratedTexture(class FRDGBuilder & GraphBuilder,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348574)

<a id="sym-1298189"></a>

## FSubsurfaceProfileTexture::ReleaseRHI

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 254 · prototype

```
void FSubsurfaceProfileTexture::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348575)

Комментарий исходника

```
Release textures when device is lost/destroyed.
```

<a id="sym-1298190"></a>

## FSubsurfaceProfileTexture::Dump

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 257 · prototype

```
void FSubsurfaceProfileTexture::Dump()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348592)

Комментарий исходника

```
for debugging, can be removed
```

<a id="sym-1298191"></a>

## FSubsurfaceProfileTexture::GetEntryString

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 260 · prototype

```
bool FSubsurfaceProfileTexture::GetEntryString(uint32 Index,FString & Out) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348590)

Комментарий исходника

```
for debugging / VisualizeSSS
```

<a id="sym-1298192"></a>

## FSubsurfaceProfileTexture::FindAllocationId

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 264 · prototype

```
int32 FSubsurfaceProfileTexture::FindAllocationId(const USubsurfaceProfile * InProfile) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348591)

Комментарий исходника

```
@param InProfile must not be 0, game thread pointer, do not dereference, only for comparison
@return -1 if not found
```

<a id="sym-1298193"></a>

## FSubsurfaceProfileTexture::FSubsurfaceProfileEntry::FSubsurfaceProfileEntry

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 271 · function

```
FSubsurfaceProfileTexture::FSubsurfaceProfileEntry::FSubsurfaceProfileEntry(FSubsurfaceProfileStruct InSubsurfaceProfileStruct,const USubsurfaceProfile * InProfile)
```

AST · строки 271–275

```
272 Инициализирует — : Settings(InSubsurfaceProfileStruct) , Profile(InProfile)
274 Пустое тело функции.
```

<a id="sym-1298194"></a>

## FSubsurfaceProfileTexture::CreateTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 288 · prototype

```
void FSubsurfaceProfileTexture::CreateTexture(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348588)

Комментарий исходника

```
Could be optimized but should not happen too often (during level load or editor operations).
```

<a id="sym-1298195"></a>

## UpdateSubsurfaceProfileTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 304 · prototype

```
void UpdateSubsurfaceProfileTexture(class FRDGBuilder & GraphBuilder,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348599)

Комментарий исходника

```
Initializes or updates the contents of the subsurface profile texture.
```

<a id="sym-1298196"></a>

## GetSubsurfaceProfileTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 308 · prototype

```
FRHITexture * GetSubsurfaceProfileTexture()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348596)

Комментарий исходника

```
Returns the subsurface profile texture if it exists, or null.
```

<a id="sym-1298197"></a>

## GetSubsurfaceProfileTextureWithFallback

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 312 · prototype

```
FRHITexture * GetSubsurfaceProfileTextureWithFallback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348597)

Комментарий исходника

```
Returns the subsurface profile texture if it exists, or black.
```

<a id="sym-1298198"></a>

## GetSSProfilesPreIntegratedTextureWithFallback

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 316 · prototype

```
FRHITexture * GetSSProfilesPreIntegratedTextureWithFallback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348598)

Комментарий исходника

```
Returns the Preintegrated texture if it exists, or black.
```

<a id="sym-1298199"></a>

## GetSubsurfaceProfileParameterName

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 320 · prototype

```
FName GetSubsurfaceProfileParameterName()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348593)

Комментарий исходника

```
Returns the subsurface profile ID shader parameter name
```

<a id="sym-1298200"></a>

## GetSubsurfaceProfileId

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 324 · prototype

```
float GetSubsurfaceProfileId(const USubsurfaceProfile * In)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348595)

Комментарий исходника

```
Returns the subsurface profile ID for a given Sub-surface Profile object
```

<a id="sym-1298201"></a>

## CreateSubsurfaceProfileParameterName

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 328 · prototype

```
FName CreateSubsurfaceProfileParameterName(const USubsurfaceProfile * InProfile)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348594)

Комментарий исходника

```
Returns the shader parameter name for a Subsurface profile.
```

<a id="sym-1298202"></a>

## SubsurfaceProfile::UpdateSubsurfaceProfileTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 333 · prototype

```
void SubsurfaceProfile::UpdateSubsurfaceProfileTexture(class FRDGBuilder & GraphBuilder,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348607)

Комментарий исходника

```
Initializes or updates the contents of the subsurface profile texture.
```

<a id="sym-1298203"></a>

## SubsurfaceProfile::GetSubsurfaceProfileTexture

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 336 · prototype

```
FRHITexture * SubsurfaceProfile::GetSubsurfaceProfileTexture()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348604)

Комментарий исходника

```
Returns the subsurface profile texture if it exists, or null.
```

<a id="sym-1298204"></a>

## SubsurfaceProfile::GetSubsurfaceProfileTextureWithFallback

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 339 · prototype

```
FRHITexture * SubsurfaceProfile::GetSubsurfaceProfileTextureWithFallback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348605)

Комментарий исходника

```
Returns the subsurface profile texture if it exists, or black.
```

<a id="sym-1298205"></a>

## SubsurfaceProfile::GetSSProfilesPreIntegratedTextureWithFallback

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 342 · prototype

```
FRHITexture * SubsurfaceProfile::GetSSProfilesPreIntegratedTextureWithFallback()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348606)

Комментарий исходника

```
Returns the Preintegrated texture if it exists, or black.
```

<a id="sym-1298206"></a>

## SubsurfaceProfile::GetSubsurfaceProfileParameterName

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 345 · prototype

```
FName SubsurfaceProfile::GetSubsurfaceProfileParameterName()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348600)

Комментарий исходника

```
Returns the subsurface profile ID shader parameter name
```

<a id="sym-1298207"></a>

## SubsurfaceProfile::GetSubsurfaceProfileId

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 348 · prototype

```
float SubsurfaceProfile::GetSubsurfaceProfileId(const USubsurfaceProfile * In)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348603)

Комментарий исходника

```
Returns the subsurface profile ID for a given Sub-surface Profile object
```

<a id="sym-1298208"></a>

## SubsurfaceProfile::CreateSubsurfaceProfileParameterName

Source/Runtime/Engine/Classes/Engine/SubsurfaceProfile.h, строка 351 · prototype

```
FName SubsurfaceProfile::CreateSubsurfaceProfileParameterName(const USubsurfaceProfile * InProfile)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348602)

Комментарий исходника

```
Returns the shader parameter name for a Subsurface profile.
```

<a id="sym-1298209"></a>

## SubsurfaceScattering::BurleyNormalized::DiffusionProfile

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 12 · function

```
float SubsurfaceScattering::BurleyNormalized::DiffusionProfile(float RadiusInMm,float A,float S,float L)
```

AST · строки 12–26

```
14 Если (L <= 0.0f)
16   Возвращает 0.0f
19 Объявляет — const float Inv8Pi = 1.0f / (8 * UE_PI);
21 Объявляет — float D = 1.0f / S;
22 Объявляет — float R = RadiusInMm / L;
23 Объявляет — float NegRbyD = -R / D;
24 Объявляет — float RrDotR = A * FMath::Max((FMath::Exp(NegRbyD) + FMath::Exp(NegRbyD / 3.0f)) / (D * L) * Inv8Pi, 0.0f);
25 Возвращает RrDotR
```

<a id="sym-1298210"></a>

## SubsurfaceScattering::BurleyNormalized::TransmissionProfile

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 28 · function

```
float SubsurfaceScattering::BurleyNormalized::TransmissionProfile(float RadiusInMm,float A,float S,float L)
```

AST · строки 28–37

```
30 Если (L <= 0.0f)
32   Возвращает 0.0f
36 Возвращает 0.25f * A * (FMath::Exp(-S * RadiusInMm / L) + 3.0f * FMath::Exp(-S * RadiusInMm / (3.0f * L)))
```

<a id="sym-1298211"></a>

## SubsurfaceScattering::BurleyNormalized::DiffusionProfile

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 39 · function

```
FVector SubsurfaceScattering::BurleyNormalized::DiffusionProfile(float RadiusInMm,FLinearColor SurfaceAlbedo,FVector ScalingFactor,FLinearColor DiffuseMeanFreePathInMm)
```

AST · строки 39–44

```
41 Возвращает FVector(DiffusionProfile(RadiusInMm, SurfaceAlbedo.R, ScalingFactor.X, DiffuseMeanFreePathInMm.R), DiffusionProfile(RadiusInMm, SurfaceAlbedo.G, ScalingFactor.Y, DiffuseMeanFreePathInMm.G), DiffusionProfile(RadiusInMm, SurfaceAlbedo.B, ScalingFactor.Z, DiffuseMeanFreePathInMm.B))
```

<a id="sym-1298212"></a>

## SubsurfaceScattering::BurleyNormalized::TransmissionProfile

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 46 · function

```
FVector SubsurfaceScattering::BurleyNormalized::TransmissionProfile(float RadiusInMm,FLinearColor SurfaceAlbedo,FVector ScalingFactor,FLinearColor DiffuseMeanFreePathInMm)
```

AST · строки 46–51

```
48 Возвращает FVector(TransmissionProfile(RadiusInMm, SurfaceAlbedo.R, ScalingFactor.X, DiffuseMeanFreePathInMm.R), TransmissionProfile(RadiusInMm, SurfaceAlbedo.G, ScalingFactor.Y, DiffuseMeanFreePathInMm.G), TransmissionProfile(RadiusInMm, SurfaceAlbedo.B, ScalingFactor.Z, DiffuseMeanFreePathInMm.B))
```

<a id="sym-1298213"></a>

## SubsurfaceScattering::BurleyNormalized::GetPerpendicularScalingFactor

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 57 · function

```
float SubsurfaceScattering::BurleyNormalized::GetPerpendicularScalingFactor(float SurfaceAlbedo)
```

AST · строки 57–60

```
59 Возвращает 1.85f - SurfaceAlbedo + 7.0f * FMath::Pow(FMath::Abs(SurfaceAlbedo - 0.8f), 3.0f)
```

<a id="sym-1298214"></a>

## SubsurfaceScattering::BurleyNormalized::GetPerpendicularScalingFactor

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 62 · function

```
FVector SubsurfaceScattering::BurleyNormalized::GetPerpendicularScalingFactor(FLinearColor SurfaceAlbedo)
```

AST · строки 62–68

```
64 Возвращает FVector(GetPerpendicularScalingFactor(SurfaceAlbedo.R), GetPerpendicularScalingFactor(SurfaceAlbedo.G), GetPerpendicularScalingFactor(SurfaceAlbedo.B) )
```

<a id="sym-1298215"></a>

## SubsurfaceScattering::BurleyNormalized::GetDiffuseSurfaceScalingFactor

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 72 · function

```
float SubsurfaceScattering::BurleyNormalized::GetDiffuseSurfaceScalingFactor(float SurfaceAlbedo)
```

AST · строки 72–75

```
74 Возвращает 1.9f - SurfaceAlbedo + 3.5f * FMath::Pow(SurfaceAlbedo - 0.8f, 2.0f)
```

<a id="sym-1298216"></a>

## SubsurfaceScattering::BurleyNormalized::GetDiffuseSurfaceScalingFactor

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 77 · function

```
FVector SubsurfaceScattering::BurleyNormalized::GetDiffuseSurfaceScalingFactor(FLinearColor SurfaceAlbedo)
```

AST · строки 77–83

```
79 Возвращает FVector(GetDiffuseSurfaceScalingFactor(SurfaceAlbedo.R), GetDiffuseSurfaceScalingFactor(SurfaceAlbedo.G), GetDiffuseSurfaceScalingFactor(SurfaceAlbedo.B) )
```

<a id="sym-1298217"></a>

## SubsurfaceScattering::BurleyNormalized::GetSearchLightDiffuseScalingFactor

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 87 · function

```
float SubsurfaceScattering::BurleyNormalized::GetSearchLightDiffuseScalingFactor(float SurfaceAlbedo)
```

AST · строки 87–90

```
89 Возвращает 3.5f + 100.0f * FMath::Pow(SurfaceAlbedo - 0.33f, 4.0f)
```

<a id="sym-1298218"></a>

## SubsurfaceScattering::BurleyNormalized::GetSearchLightDiffuseScalingFactor

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 92 · function

```
FVector SubsurfaceScattering::BurleyNormalized::GetSearchLightDiffuseScalingFactor(FLinearColor SurfaceAlbedo)
```

AST · строки 92–98

```
94 Возвращает FVector(GetSearchLightDiffuseScalingFactor(SurfaceAlbedo.R), GetSearchLightDiffuseScalingFactor(SurfaceAlbedo.G), GetSearchLightDiffuseScalingFactor(SurfaceAlbedo.B) )
```

<a id="sym-1298219"></a>

## SubsurfaceScattering::BurleyNormalized::GetMeanFreePathFromDiffuseMeanFreePath

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 101 · function

```
FLinearColor SubsurfaceScattering::BurleyNormalized::GetMeanFreePathFromDiffuseMeanFreePath(FLinearColor SurfaceAlbedo,FLinearColor DiffuseMeanFreePath,float Dmfp2MfpMagicNumber=0.6f)
```

AST · строки 101–104

```
103 Возвращает DiffuseMeanFreePath * FLinearColor(GetPerpendicularScalingFactor(SurfaceAlbedo) / GetSearchLightDiffuseScalingFactor(SurfaceAlbedo)) * Dmfp2MfpMagicNumber
```

<a id="sym-1298220"></a>

## SubsurfaceScattering::BurleyNormalized::GetDiffuseMeanFreePathFromMeanFreePath

Source/Runtime/Engine/Classes/Engine/SubsurfaceScatteringMath.h, строка 106 · function

```
FLinearColor SubsurfaceScattering::BurleyNormalized::GetDiffuseMeanFreePathFromMeanFreePath(FLinearColor SurfaceAlbedo,FLinearColor MeanFreePath,float Dmfp2MfpMagicNumber=0.6f)
```

AST · строки 106–109

```
108 Возвращает MeanFreePath * FLinearColor(GetSearchLightDiffuseScalingFactor(SurfaceAlbedo) / (GetPerpendicularScalingFactor(SurfaceAlbedo) * Dmfp2MfpMagicNumber))
```

<a id="sym-1298221"></a>

## USystemTimeTimecodeProvider::USystemTimeTimecodeProvider

Source/Runtime/Engine/Classes/Engine/SystemTimeTimecodeProvider.h, строка 40 · prototype

```
USystemTimeTimecodeProvider::USystemTimeTimecodeProvider()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326774)

<a id="sym-1298222"></a>

## USystemTimeTimecodeProvider::GenerateFrameTimeFromSystemTime

Source/Runtime/Engine/Classes/Engine/SystemTimeTimecodeProvider.h, строка 43 · prototype

```
FFrameTime USystemTimeTimecodeProvider::GenerateFrameTimeFromSystemTime(FFrameRate Rate)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326775)

Комментарий исходника

```
Generate a frame time value, including subframe, using the system clock.
```

<a id="sym-1298223"></a>

## USystemTimeTimecodeProvider::GenerateTimecodeFromSystemTime

Source/Runtime/Engine/Classes/Engine/SystemTimeTimecodeProvider.h, строка 46 · prototype

```
FTimecode USystemTimeTimecodeProvider::GenerateTimecodeFromSystemTime(FFrameRate Rate)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326776)

Комментарий исходника

```
Generate a timecode value using the system clock.
```

<a id="sym-1298224"></a>

## USystemTimeTimecodeProvider::GenerateFrameTimeFromHighPerformanceClock

Source/Runtime/Engine/Classes/Engine/SystemTimeTimecodeProvider.h, строка 53 · prototype

```
FFrameTime USystemTimeTimecodeProvider::GenerateFrameTimeFromHighPerformanceClock(FFrameRate Rate)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326777)

Комментарий исходника

```
Generate a frame time value, including subframe, using the high performance clock
Using the high performance clock is faster but will make the value drift over time.
This is an optimized version. Prefer GenerateTimecodeFromSystemTime, if the value need to be accurate.
```

<a id="sym-1298225"></a>

## USystemTimeTimecodeProvider::GenerateTimecodeFromHighPerformanceClock

Source/Runtime/Engine/Classes/Engine/SystemTimeTimecodeProvider.h, строка 60 · prototype

```
FTimecode USystemTimeTimecodeProvider::GenerateTimecodeFromHighPerformanceClock(FFrameRate Rate)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326778)

Комментарий исходника

```
Generate a timecode value using the high performance clock
Using the high performance clock is faster but will make the value drift over time.
This is an optimized version. Prefer GenerateTimecodeFromSystemTime, if the value need to be accurate.
```

<a id="sym-1298226"></a>

## USystemTimeTimecodeProvider::GetQualifiedFrameTime

Source/Runtime/Engine/Classes/Engine/SystemTimeTimecodeProvider.h, строка 63 · prototype

```
FQualifiedFrameTime USystemTimeTimecodeProvider::GetQualifiedFrameTime() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326779)

Комментарий исходника

```
~ Begin UTimecodeProvider Interface
```

<a id="sym-1298227"></a>

## USystemTimeTimecodeProvider::GetSynchronizationState

Source/Runtime/Engine/Classes/Engine/SystemTimeTimecodeProvider.h, строка 65 · function

```
ETimecodeProviderSynchronizationState USystemTimeTimecodeProvider::GetSynchronizationState() const
```

AST · строки 65–68

```
67 Возвращает State
```

<a id="sym-1298228"></a>

## USystemTimeTimecodeProvider::Initialize

Source/Runtime/Engine/Classes/Engine/SystemTimeTimecodeProvider.h, строка 70 · function

```
bool USystemTimeTimecodeProvider::Initialize(class UEngine * InEngine)
```

AST · строки 70–74

```
72 Записывает в State значение ETimecodeProviderSynchronizationState::Synchronized
73 Возвращает true
```

<a id="sym-1298229"></a>

## USystemTimeTimecodeProvider::Shutdown

Source/Runtime/Engine/Classes/Engine/SystemTimeTimecodeProvider.h, строка 76 · function

```
void USystemTimeTimecodeProvider::Shutdown(class UEngine * InEngine)
```

Выполняет присваивание State из ETimecodeProviderSynchronizationState::Closed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в State значение ETimecodeProviderSynchronizationState::Closed
```

<a id="sym-1298230"></a>

## ATargetPoint::GetSpriteComponent

Source/Runtime/Engine/Classes/Engine/TargetPoint.h, строка 29 · prototype

```
class:UBillboardComponent * ATargetPoint::GetSpriteComponent() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356081)

Комментарий исходника

```
Returns SpriteComponent subobject *
```

<a id="sym-1298231"></a>

## ATargetPoint::GetArrowComponent

Source/Runtime/Engine/Classes/Engine/TargetPoint.h, строка 31 · prototype

```
class:UArrowComponent * ATargetPoint::GetArrowComponent() const
```

[Разбор связанной реализации](symbols-1357.md#sym-1356082)

Комментарий исходника

```
Returns ArrowComponent subobject *
```

<a id="sym-1298232"></a>

## ATextRenderActor::GetTextRender

Source/Runtime/Engine/Classes/Engine/TextRenderActor.h, строка 36 · function

```
class:UTextRenderComponent * ATextRenderActor::GetTextRender() const
```

AST · строки 36–36

```
36 Возвращает TextRender
```

<a id="sym-1298233"></a>

## ATextRenderActor::GetSpriteComponent

Source/Runtime/Engine/Classes/Engine/TextRenderActor.h, строка 39 · function

```
UBillboardComponent * ATextRenderActor::GetSpriteComponent() const
```

AST · строки 39–39

```
39 Возвращает SpriteComponent
```

<a id="sym-1298234"></a>

## FTextureSourceLayerColorInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 92 · prototype

```
FTextureSourceLayerColorInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1298235"></a>

## FTextureSourceBlock::FTextureSourceBlock

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 108 · prototype

```
GENERATED_USTRUCT_BODY () FTextureSourceBlock::FTextureSourceBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1298236"></a>

## FTextureSource::FTextureSource

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 138 · prototype

```
GENERATED_USTRUCT_BODY () FTextureSource::FTextureSource()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1298237"></a>

## FTextureSource::GetBytesPerPixel

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 141 · prototype

```
int64 FTextureSource::GetBytesPerPixel(ETextureSourceFormat Format)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357153)

Комментарий исходника

```
should match ERawImageFormat::GetBytesPerPixel
```

<a id="sym-1298238"></a>

## FTextureSource::IsHDR

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 143 · function

```
bool FTextureSource::IsHDR(ETextureSourceFormat Format)
```

Возвращает результат UE::TextureDefines::IsHDR с аргументами Format. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает UE::TextureDefines::IsHDR(Format)
```

<a id="sym-1298239"></a>

## FTextureSource::InitBlocked

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 156 · prototype

```
void FTextureSource::InitBlocked(const ETextureSourceFormat * InLayerFormats,const FTextureSourceBlock * InBlocks,int32 InNumLayers,int32 InNumBlocks,const uint8 ** InDataPerBlock)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357159)

<a id="sym-1298240"></a>

## FTextureSource::InitBlocked

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 162 · prototype

```
void FTextureSource::InitBlocked(const ETextureSourceFormat * InLayerFormats,const FTextureSourceBlock * InBlocks,int32 InNumLayers,int32 InNumBlocks,UE::Serialization::FEditorBulkData::FSharedBufferWithID NewData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357160)

<a id="sym-1298241"></a>

## FTextureSource::InitLayered

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 168 · prototype

```
void FTextureSource::InitLayered(int32 NewSizeX,int32 NewSizeY,int32 NewNumSlices,int32 NewNumLayers,int32 NewNumMips,const ETextureSourceFormat * NewLayerFormat,const uint8 * NewData=NULL)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357161)

<a id="sym-1298242"></a>

## FTextureSource::InitLayered

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 178 · prototype

```
void FTextureSource::InitLayered(int32 NewSizeX,int32 NewSizeY,int32 NewNumSlices,int32 NewNumLayers,int32 NewNumMips,const ETextureSourceFormat * NewLayerFormat,UE::Serialization::FEditorBulkData::FSharedBufferWithID NewData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357162)

<a id="sym-1298243"></a>

## FTextureSource::Init

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 197 · prototype

```
void FTextureSource::Init(int32 NewSizeX,int32 NewSizeY,int32 NewNumSlices,int32 NewNumMips,ETextureSourceFormat NewFormat,const uint8 * NewData=NULL)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357163)

Комментарий исходника

```
Initialize the source data with the given size, number of mips, and format.
@param NewSizeX - Width of the texture source data.
@param NewSizeY - Height of the texture source data.
@param NewNumSlices - The number of slices in the texture source data.
@param NewNumMips - The number of mips in the texture source data.
@param NewFormat - The format in which source data is stored.
@param NewData - [optional] The new source data.
```

<a id="sym-1298244"></a>

## FTextureSource::Init

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 219 · prototype

```
void FTextureSource::Init(const FImageView & Image)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357164)

Комментарий исходника

```
Init and copy in texture bits from Image

@param Image -  Image to initialize with

FImageView has gamma information too that is lost
TextureSource does not store gamma information (it's in the owning Texture)
this function does NOT set Texture->SRGB , you must do so!

Init() does UseHashAsGuid
Init() must be done inside PreEdit/PostEdit on the owning Texture
```

<a id="sym-1298245"></a>

## FTextureSource::Init

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 230 · prototype

```
void FTextureSource::Init(int32 NewSizeX,int32 NewSizeY,int32 NewNumSlices,int32 NewNumMips,ETextureSourceFormat NewFormat,UE::Serialization::FEditorBulkData::FSharedBufferWithID NewData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357165)

Комментарий исходника

```
Initialize the source data with the given size, number of mips, and format.
@param NewSizeX - Width of the texture source data.
@param NewSizeY - Height of the texture source data.
@param NewNumSlices - The number of slices in the texture source data.
@param NewNumMips - The number of mips in the texture source data.
@param NewFormat - The format in which source data is stored.
@param NewData - The new source data.
```

<a id="sym-1298246"></a>

## FTextureSource::Init2DWithMipChain

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 245 · prototype

```
void FTextureSource::Init2DWithMipChain(int32 NewSizeX,int32 NewSizeY,ETextureSourceFormat NewFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357166)

Комментарий исходника

```
Initializes the source data for a 2D texture with a full mip chain.
@param NewSizeX - Width of the texture source data.
@param NewSizeY - Height of the texture source data.
@param NewFormat - Format of the texture source data.
```

<a id="sym-1298247"></a>

## FTextureSource::InitLayered2DWithMipChain

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 251 · prototype

```
void FTextureSource::InitLayered2DWithMipChain(int32 NewSizeX,int32 NewSizeY,int32 NewNumLayers,const ETextureSourceFormat * NewFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357167)

<a id="sym-1298248"></a>

## FTextureSource::InitCubeWithMipChain

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 264 · prototype

```
void FTextureSource::InitCubeWithMipChain(int32 NewSizeX,int32 NewSizeY,ETextureSourceFormat NewFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357168)

Комментарий исходника

```
Initializes the source data for a cubemap with a full mip chain.
@param NewSizeX - Width of each cube map face.
@param NewSizeY - Height of each cube map face.
@param NewFormat - Format of the cube map source data.
```

<a id="sym-1298249"></a>

## FTextureSource::InitWithCompressedSourceData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 279 · prototype

```
void FTextureSource::InitWithCompressedSourceData(int32 NewSizeX,int32 NewSizeY,int32 NewNumMips,ETextureSourceFormat NewFormat,const TArrayView64<uint8> NewSourceData,ETextureSourceCompressionFormat NewSourceFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357169)

Комментарий исходника

```
Initialize the source data with the given size, number of mips, and format.
@param NewSizeX - Width of the texture source data.
@param NewSizeY - Height of the texture source data.
@param NewNumMips - The number of mips in the texture source data.
@param NewFormat - The format in which source data is stored.
@param NewSourceData -The new source data.
@param NewSourceFormat -The compression format of the new source data.
```

<a id="sym-1298250"></a>

## FTextureSource::InitWithCompressedSourceData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 297 · prototype

```
void FTextureSource::InitWithCompressedSourceData(int32 NewSizeX,int32 NewSizeY,int32 NewNumMips,ETextureSourceFormat NewFormat,UE::Serialization::FEditorBulkData::FSharedBufferWithID NewSourceData,ETextureSourceCompressionFormat NewSourceFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357170)

Комментарий исходника

```
Initialize the source data with the given size, number of mips, and format.
@param NewSizeX - Width of the texture source data.
@param NewSizeY - Height of the texture source data.
@param NewNumMips - The number of mips in the texture source data.
@param NewFormat - The format in which source data is stored.
@param NewSourceData -The new source data.
@param NewSourceFormat -The compression format of the new source data.
```

<a id="sym-1298251"></a>

## FTextureSource::CopyTornOff

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 307 · prototype

```
FTextureSource FTextureSource::CopyTornOff() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357171)

Комментарий исходника

```
Make a copy with a torn-off BulkData that has the same Guid used for DDC as this->BulkData
```

<a id="sym-1298252"></a>

## FTextureSource::Compress

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 310 · prototype

```
void FTextureSource::Compress()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357174)

Комментарий исходника

```
PNG Compresses the source art if possible or tells the bulk data to zlib compress when it saves out to disk.
```

<a id="sym-1298253"></a>

## FTextureSource::ForceGenerateGuid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 314 · prototype

```
void FTextureSource::ForceGenerateGuid()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357208)

Комментарий исходника

```
Force the GUID to change even if mip data has not been modified.
This should be avoided; typically let the data hash be used as guid to uniquely identify the data.
```

<a id="sym-1298254"></a>

## FTextureSource::LockMipReadOnly

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 319 · prototype

```
const uint8 * FTextureSource::LockMipReadOnly(int32 BlockIndex,int32 LayerIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357181)

Комментарий исходника

```
Lock a mip for reading.
```

<a id="sym-1298255"></a>

## FTextureSource::LockMip

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 323 · prototype

```
uint8 * FTextureSource::LockMip(int32 BlockIndex,int32 LayerIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357182)

Комментарий исходника

```
Lock a mip for editing.
Note that Lock/Unlock for edit automatically does UseHashAsGuid.
```

<a id="sym-1298256"></a>

## FTextureSource::UnlockMip

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 326 · prototype

```
void FTextureSource::UnlockMip(int32 BlockIndex,int32 LayerIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357184)

Комментарий исходника

```
Unlock a mip.
```

<a id="sym-1298257"></a>

## FTextureSource::GetMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 329 · prototype

```
bool FTextureSource::GetMipData(TArray64<uint8> & OutMipData,int32 BlockIndex,int32 LayerIndex,int32 MipIndex,class IImageWrapperModule * ImageWrapperModule=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357186)

Комментарий исходника

```
Retrieve a copy of the data for a particular mip.  Prefer GetMipImage.
```

<a id="sym-1298258"></a>

## FTextureSource::GetMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 332 · function

```
bool FTextureSource::GetMipData(TArray64<uint8> & OutMipData,int32 MipIndex,class IImageWrapperModule * ImageWrapperModule=nullptr)
```

Возвращает результат GetMipData с аргументами OutMipData, 0, 0, MipIndex, ImageWrapperModule. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает GetMipData(OutMipData, 0, 0, MipIndex, ImageWrapperModule)
```

<a id="sym-1298259"></a>

## FTextureSource::GetMipImage

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 338 · prototype

```
bool FTextureSource::GetMipImage(FImage & OutImage,int32 BlockIndex,int32 LayerIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357185)

Комментарий исходника

```
Retrieve a copy of the MipData as an FImage.  Uses LockMip.  Allocates OutImage and copies into it.
```

<a id="sym-1298260"></a>

## FTextureSource::GetMipImage

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 341 · function

```
bool FTextureSource::GetMipImage(FImage & OutImage,int32 MipIndex)
```

Возвращает результат GetMipImage с аргументами OutImage, 0, 0, MipIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает GetMipImage(OutImage, 0, 0, MipIndex)
```

<a id="sym-1298261"></a>

## FTextureSource::GetMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 347 · prototype

```
FMipData FTextureSource::GetMipData(class IImageWrapperModule * ImageWrapperModule)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357187)

Комментарий исходника

```
Returns a FMipData structure that wraps around the entire mip chain for read only operations. This is more efficient than calling the above method once per mip.
```

<a id="sym-1298262"></a>

## FTextureSource::GetMipImageInfo

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 351 · prototype

```
bool FTextureSource::GetMipImageInfo(FImageInfo & OutImageInfo,int32 BlockIndex,int32 LayerIndex,int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357188)

Комментарий исходника

```
Get ImageInfo of one mip.  Does not require locking the mips, or accessing the payload data.
Returns false if the requested indexes were out of bounds, true if successful and fills OutImageInfo. *
```

<a id="sym-1298263"></a>

## FTextureSource::CalcMipSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 355 · prototype

```
int64 FTextureSource::CalcMipSize(int32 BlockIndex,int32 LayerIndex,int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357189)

Комментарий исходника

```
Computes the size of a single mip in bytes.  Same size as the image in GetMipImageInfo.
See also: CalcMipOffset.
```

<a id="sym-1298264"></a>

## FTextureSource::CalcMipOffset

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 358 · prototype

```
int64 FTextureSource::CalcMipOffset(int32 BlockIndex,int32 LayerIndex,int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357215)

Комментарий исходника

```
Retrieve the size and offset for a source mip. The size includes all slices.
```

<a id="sym-1298265"></a>

## FTextureSource::GetBytesPerPixel

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 361 · prototype

```
int64 FTextureSource::GetBytesPerPixel(int32 LayerIndex=0) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357190)

Комментарий исходника

```
Computes the number of bytes per-pixel.
```

<a id="sym-1298266"></a>

## FTextureSource::IsPowerOfTwo

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 365 · function

```
bool FTextureSource::IsPowerOfTwo(int32 BlockIndex=0) const
```

Возвращает результат IsBlockPowerOfTwo с аргументами BlockIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–365

```
365 Возвращает IsBlockPowerOfTwo(BlockIndex)
```

<a id="sym-1298267"></a>

## FTextureSource::IsBlockPowerOfTwo

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 368 · prototype

```
bool FTextureSource::IsBlockPowerOfTwo(int32 BlockIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357191)

Комментарий исходника

```
Return true if the source XY size is power-of-2.  Does not check Z size for volumes.
```

<a id="sym-1298268"></a>

## FTextureSource::AreAllBlocksPowerOfTwo

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 369 · prototype

```
bool FTextureSource::AreAllBlocksPowerOfTwo() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357192)

<a id="sym-1298269"></a>

## FTextureSource::IsValid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 372 · prototype

```
bool FTextureSource::IsValid() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357193)

Комментарий исходника

```
Returns true if source art is available.
```

<a id="sym-1298270"></a>

## FTextureSource::GetBlock

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 375 · prototype

```
void FTextureSource::GetBlock(int32 Index,FTextureSourceBlock & OutBlock) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357194)

Комментарий исходника

```
Access the given block
```

<a id="sym-1298271"></a>

## FTextureSource::GetLogicalSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 378 · prototype

```
FIntPoint FTextureSource::GetLogicalSize() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357195)

Комментарий исходника

```
Logical size of the texture includes all blocks
```

<a id="sym-1298272"></a>

## FTextureSource::GetSizeInBlocks

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 381 · prototype

```
FIntPoint FTextureSource::GetSizeInBlocks() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357196)

Комментарий исходника

```
Size of texture in blocks
```

<a id="sym-1298273"></a>

## FTextureSource::GetTotalTopMipPixelCount

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 385 · prototype

```
int64 FTextureSource::GetTotalTopMipPixelCount() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357202)

Комментарий исходника

```
Total number of pixels in the top mip level over all blocks+layers.
This is the pixel count of the source data, not the size of the built virtual canvas.
```

<a id="sym-1298274"></a>

## FTextureSource::GetIdString

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 388 · prototype

```
FString FTextureSource::GetIdString() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357197)

Комментарий исходника

```
Returns the unique ID string for this source art.
```

<a id="sym-1298275"></a>

## FTextureSource::GetSourceCompressionAsString

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 391 · prototype

```
FString FTextureSource::GetSourceCompressionAsString() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357201)

Комментарий исходника

```
Returns the compression format of the source data in string format for use with the UI.
```

<a id="sym-1298276"></a>

## FTextureSource::GetSourceCompression

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 395 · function

```
ETextureSourceCompressionFormat FTextureSource::GetSourceCompression() const
```

AST · строки 395–395

```
395 Возвращает CompressionFormat
```

<a id="sym-1298277"></a>

## FTextureSource::IsSourceCompressed

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 396 · function

```
bool FTextureSource::IsSourceCompressed() const
```

AST · строки 396–396

```
396 Возвращает GetSourceCompression() != ETextureSourceCompressionFormat::TSCF_None
```

<a id="sym-1298278"></a>

## FTextureSource::RemoveCompression

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 397 · prototype

```
void FTextureSource::RemoveCompression()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357173)

<a id="sym-1298279"></a>

## FTextureSource::GetGammaSpace

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 400 · prototype

```
EGammaSpace FTextureSource::GetGammaSpace(int LayerIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357200)

Комментарий исходника

```
Get GammaSpace for this Source (asks owner)
```

<a id="sym-1298280"></a>

## FTextureSource::GetTextureClass

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 403 · prototype

```
ETextureClass FTextureSource::GetTextureClass() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357199)

Комментарий исходника

```
Get TextureClass for this Source (asks owner)
```

<a id="sym-1298281"></a>

## FTextureSource::GetMippedNumSlices

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 406 · prototype

```
int FTextureSource::GetMippedNumSlices(int NumSlices,int MipIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357198)

Комментарий исходника

```
Get mipped number of slices (volumes mip but arrays don't)
```

<a id="sym-1298282"></a>

## FTextureSource::ExportCustomProperties

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 409 · prototype

```
void FTextureSource::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357206)

Комментарий исходника

```
Support for copy/paste
```

<a id="sym-1298283"></a>

## FTextureSource::ImportCustomProperties

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 410 · prototype

```
void FTextureSource::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357207)

<a id="sym-1298284"></a>

## FTextureSource::GetPersistentId

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 413 · function

```
FGuid FTextureSource::GetPersistentId() const
```

Возвращает результат BulkData.GetIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–413

```
413 Возвращает BulkData.GetIdentifier()
```

<a id="sym-1298285"></a>

## FTextureSource::GetId

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 416 · prototype

```
FGuid FTextureSource::GetId() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357218)

Комментарий исходника

```
GetId() returns a hash of the Id member (data hash) and also the attributes of the Source.
( GetId does not just return Id ) *
```

<a id="sym-1298286"></a>

## FTextureSource::GetSizeX

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 417 · function

```
int64 FTextureSource::GetSizeX() const
```

AST · строки 417–417

```
417 Возвращает SizeX
```

<a id="sym-1298287"></a>

## FTextureSource::GetSizeY

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 418 · function

```
int64 FTextureSource::GetSizeY() const
```

AST · строки 418–418

```
418 Возвращает SizeY
```

<a id="sym-1298288"></a>

## FTextureSource::GetNumSlices

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 419 · function

```
int32 FTextureSource::GetNumSlices() const
```

AST · строки 419–419

```
419 Возвращает NumSlices
```

<a id="sym-1298289"></a>

## FTextureSource::GetNumMips

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 420 · function

```
int32 FTextureSource::GetNumMips() const
```

AST · строки 420–420

```
420 Возвращает NumMips
```

<a id="sym-1298290"></a>

## FTextureSource::GetNumLayers

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 421 · function

```
int32 FTextureSource::GetNumLayers() const
```

AST · строки 421–421

```
421 Возвращает NumLayers
```

<a id="sym-1298291"></a>

## FTextureSource::GetNumBlocks

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 422 · function

```
int32 FTextureSource::GetNumBlocks() const
```

AST · строки 422–422

```
422 Возвращает Blocks.Num() + 1
```

<a id="sym-1298292"></a>

## FTextureSource::GetFormat

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 423 · function

```
ETextureSourceFormat FTextureSource::GetFormat(int32 LayerIndex=0) const
```

AST · строки 423–423

```
423 Возвращает (LayerIndex == 0) ? Format : LayerFormat[LayerIndex]
```

<a id="sym-1298293"></a>

## FTextureSource::IsCubeOrCubeArray

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 427 · prototype

```
bool FTextureSource::IsCubeOrCubeArray() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357154)

Комментарий исходника

```
Warning: bLongLatCubemap is not correct.  LongLat Cubemaps often have bLongLatCubemap == false
bLongLatCubemap is sometimes set to true for cube arrays to disambiguate the case of 6 longlat cubemaps in an array
```

<a id="sym-1298294"></a>

## FTextureSource::IsVolume

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 428 · prototype

```
bool FTextureSource::IsVolume() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357155)

<a id="sym-1298295"></a>

## FTextureSource::IsLongLatCubemap

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 429 · prototype

```
bool FTextureSource::IsLongLatCubemap() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357156)

<a id="sym-1298296"></a>

## FTextureSource::GetVolumeSizeZ

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 431 · prototype

```
int FTextureSource::GetVolumeSizeZ() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357157)

Комментарий исходника

```
returns volume depth, or 1 if not a volume
```

<a id="sym-1298297"></a>

## FTextureSource::GetSizeOnDisk

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 434 · function

```
int64 FTextureSource::GetSizeOnDisk() const
```

Возвращает результат BulkData.GetPayloadSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает BulkData.GetPayloadSize()
```

<a id="sym-1298298"></a>

## FTextureSource::HasPayloadData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 435 · function

```
bool FTextureSource::HasPayloadData() const
```

Возвращает результат BulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–435

```
435 Возвращает BulkData.HasPayloadData()
```

<a id="sym-1298299"></a>

## FTextureSource::Reset

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 438 · prototype

```
void FTextureSource::Reset()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357209)

Комментарий исходника

```
Reset the source to empty, frees all memory.
```

<a id="sym-1298300"></a>

## FTextureSource::OperateOnLoadedBulkData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 441 · prototype

```
void FTextureSource::OperateOnLoadedBulkData(TFunctionRef<void (const FSharedBuffer & BulkDataBuffer)> Operation)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357220)

Комментарий исходника

```
Apply a visitor to the bulkdata : prefer GetBulkDataPayload() instead.
```

<a id="sym-1298301"></a>

## FTextureSource::GetBulkDataPayload

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 446 · prototype

```
FSharedBuffer FTextureSource::GetBulkDataPayload()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357219)

Комментарий исходника

```
GetBulkDataPayload returns the raw bulkdata memory in compressed form, not decompressed (use LockMip or GetMipData for that)
the shared buffer should be treated as read only!
to modify, make a copy and call Init() on the source with the changed copy
```

<a id="sym-1298302"></a>

## FTextureSource::IsBulkDataLoaded

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 451 · function

```
bool FTextureSource::IsBulkDataLoaded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 451–451

```
451 Возвращает true
```

<a id="sym-1298303"></a>

## FTextureSource::LoadBulkDataWithFileReader

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 454 · function

```
bool FTextureSource::LoadBulkDataWithFileReader()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 454–454

```
454 Возвращает true
```

<a id="sym-1298304"></a>

## FTextureSource::RemoveBulkData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 457 · function

```
void FTextureSource::RemoveBulkData()
```

AST · строки 457–457

```
457 Пустое тело функции.
```

<a id="sym-1298305"></a>

## FTextureSource::SetId

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 460 · prototype

```
void FTextureSource::SetId(const FGuid & InId,bool bInGuidIsHash)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357221)

Комментарий исходника

```
Sets the GUID to use, and whether that GUID is actually a hash of some data.
```

<a id="sym-1298306"></a>

## FTextureSource::CalcMipSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 462 · function

```
int64 FTextureSource::CalcMipSize(int32 MipIndex) const
```

Возвращает результат CalcMipSize с аргументами 0, 0, MipIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает CalcMipSize(0, 0, MipIndex)
```

<a id="sym-1298307"></a>

## FTextureSource::LockMipReadOnly

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 464 · function

```
const uint8 * FTextureSource::LockMipReadOnly(int32 MipIndex)
```

Возвращает результат LockMipReadOnly с аргументами 0, 0, MipIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает LockMipReadOnly(0, 0, MipIndex)
```

<a id="sym-1298308"></a>

## FTextureSource::LockMip

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 466 · function

```
uint8 * FTextureSource::LockMip(int32 MipIndex)
```

Возвращает результат LockMip с аргументами 0, 0, MipIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает LockMip(0, 0, MipIndex)
```

<a id="sym-1298309"></a>

## FTextureSource::UnlockMip

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 467 · function

```
void FTextureSource::UnlockMip(int32 MipIndex)
```

Передаёт управление UnlockMip с аргументами 0, 0, MipIndex. Сам вызов записан как отдельная инструкция.

AST · строки 467–467

```
467 Вызывает UnlockMip(0, 0, MipIndex)
```

<a id="sym-1298310"></a>

## FTextureSource::SetOwner

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 469 · function

```
void FTextureSource::SetOwner(UTexture * InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 469–469

```
469 Записывает в Owner значение InOwner
```

<a id="sym-1298311"></a>

## FTextureSource::FMipAllocation::FMipAllocation

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 474 · prototype

```
FTextureSource::FMipAllocation::FMipAllocation()
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1298312"></a>

## FTextureSource::FMipAllocation::FMipAllocation

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 476 · prototype

```
FTextureSource::FMipAllocation::FMipAllocation(FSharedBuffer SrcData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357256)

Комментарий исходника

```
Take a read only FSharedBuffer, will allocate a new buffer and copy from this if Read/Write access is requested
```

<a id="sym-1298313"></a>

## FTextureSource::FMipAllocation::FMipAllocation

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 482 · function

```
FTextureSource::FMipAllocation::FMipAllocation(const FMipAllocation &)
```

AST · строки 482–482

```
482 Пустое тело функции.
```

<a id="sym-1298314"></a>

## FTextureSource::FMipAllocation::operator =

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 483 · function

```
FMipAllocation & FTextureSource::FMipAllocation::operator =(const FMipAllocation &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 483–483

```
483 Возвращает *this
```

<a id="sym-1298315"></a>

## FTextureSource::FMipAllocation::FMipAllocation

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 486 · prototype

```
FTextureSource::FMipAllocation::FMipAllocation(FMipAllocation &&)
```

Комментарий исходника

```
We do allow rvalue assignment
```

<a id="sym-1298316"></a>

## FTextureSource::FMipAllocation::operator =

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 487 · prototype

```
FMipAllocation & FTextureSource::FMipAllocation::operator =(FMipAllocation &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1298317"></a>

## FTextureSource::FMipAllocation::~FMipAllocation

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 489 · prototype

```
FTextureSource::FMipAllocation::~FMipAllocation()
```

Явное объявление · строки 489–489

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1298318"></a>

## FTextureSource::FMipAllocation::Reset

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 492 · prototype

```
void FTextureSource::FMipAllocation::Reset()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357259)

Комментарий исходника

```
Release all currently owned data and return the object to the default state
```

<a id="sym-1298319"></a>

## FTextureSource::FMipAllocation::IsNull

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 495 · function

```
bool FTextureSource::FMipAllocation::IsNull() const
```

Возвращает результат ReadOnlyReference.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–495

```
495 Возвращает ReadOnlyReference.IsNull()
```

<a id="sym-1298320"></a>

## FTextureSource::FMipAllocation::GetSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 498 · function

```
int64 FTextureSource::FMipAllocation::GetSize() const
```

Возвращает результат ReadOnlyReference.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает ReadOnlyReference.GetSize()
```

<a id="sym-1298321"></a>

## FTextureSource::FMipAllocation::GetDataReadOnly

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 501 · function

```
const FSharedBuffer & FTextureSource::FMipAllocation::GetDataReadOnly() const
```

Границы Ctags · строки 501–501

```
501 Возвращает ReadOnlyReference
```

<a id="sym-1298322"></a>

## FTextureSource::FMipAllocation::GetDataReadWrite

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 504 · function

```
uint8 * FTextureSource::FMipAllocation::GetDataReadWrite()
```

AST · строки 504–504

```
504 Возвращает (uint8*)GetDataReadWriteView().GetData()
```

<a id="sym-1298323"></a>

## FTextureSource::FMipAllocation::GetDataReadWriteView

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 507 · prototype

```
FMutableMemoryView FTextureSource::FMipAllocation::GetDataReadWriteView()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357260)

Комментарий исходника

```
Returns a pointer that contains the current texture data and can be written to
```

<a id="sym-1298324"></a>

## FTextureSource::FMipAllocation::Release

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 510 · prototype

```
FSharedBuffer FTextureSource::FMipAllocation::Release()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357261)

Комментарий исходника

```
Returns the internal FSharedBuffer and relinquish ownership, used to transfer the data to virtualized bulkdata
```

<a id="sym-1298325"></a>

## FTextureSource::FMipAllocation::CreateReadWriteBuffer

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 513 · prototype

```
void FTextureSource::FMipAllocation::CreateReadWriteBuffer(const void * SrcData,int64 DataLength)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357262)

<a id="sym-1298326"></a>

## FTextureSource::FMipAllocation::FDeleterFree::operator ()

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 517 · function

```
void FTextureSource::FMipAllocation::FDeleterFree::operator ()(uint8 * Ptr) const
```

AST · строки 517–523

```
519 Если (Ptr)
521   Вызывает FMemory::Free(Ptr)
```

<a id="sym-1298327"></a>

## FTextureSource::FMipData::FMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 534 · function

```
FTextureSource::FMipData::FMipData(FMipData && Other)
```

AST · строки 534–538

```
535 Инициализирует — : TextureSource(Other.TextureSource)
537 Записывает в MipData значение MoveTemp(Other.MipData)
```

<a id="sym-1298328"></a>

## FTextureSource::FMipData::~FMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 540 · prototype

```
FTextureSource::FMipData::~FMipData()
```

Явное объявление · строки 540–540

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1298329"></a>

## FTextureSource::FMipData::FMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 543 · prototype

```
FTextureSource::FMipData::FMipData()
```

Явное объявление · строки 543–543

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1298330"></a>

## FTextureSource::FMipData::FMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 544 · prototype

```
FTextureSource::FMipData::FMipData(const FMipData &)
```

Явное объявление · строки 544–544

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1298331"></a>

## FTextureSource::FMipData::operator =

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 545 · prototype

```
FMipData & FTextureSource::FMipData::operator =(const FMipData &)
```

Явное объявление · строки 545–545

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1298332"></a>

## FTextureSource::FMipData::operator =

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 546 · prototype

```
FMipData & FTextureSource::FMipData::operator =(FMipData && Other)
```

Явное объявление · строки 546–546

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1298333"></a>

## FTextureSource::FMipData::GetMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 549 · prototype

```
bool FTextureSource::FMipData::GetMipData(TArray64<uint8> & OutMipData,int32 BlockIndex,int32 LayerIndex,int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357253)

Комментарий исходника

```
Get a copy of a given texture mip, to be stored in OutMipData
```

<a id="sym-1298334"></a>

## FTextureSource::FMipData::GetMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 558 · prototype

```
FSharedBuffer FTextureSource::FMipData::GetMipData(int32 BlockIndex,int32 LayerIndex,int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357255)

Комментарий исходника

```
Access the given texture mip in the form of a read only FSharedBuffer.
This method does not make a copy of the mip but instead returns a view.
The returned buffer will keep a ref count on the original full mip chain
allocation, so will remain valid even after the FMipData object has been 
destroyed.
```

<a id="sym-1298335"></a>

## FTextureSource::FMipData::GetMipDataWithInfo

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 559 · prototype

```
FSharedBuffer FTextureSource::FMipData::GetMipDataWithInfo(int32 InBlockIndex,int32 InLayerIndex,int32 InMipIndex,FImageInfo & OutMipImageInfo) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357254)

<a id="sym-1298336"></a>

## FTextureSource::FMipData::GetMipDataImageView

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 563 · function

```
FImageView FTextureSource::FMipData::GetMipDataImageView(int32 BlockIndex,int32 LayerIndex,int32 MipIndex) const
```

AST · строки 563–568

```
565 Объявляет — FImageInfo Info;
566 Объявляет — FSharedBuffer Buffer = GetMipDataWithInfo(BlockIndex,LayerIndex,MipIndex,Info);
567 Возвращает FImageView(Info,const_cast<void *>(Buffer.GetData()))
```

<a id="sym-1298337"></a>

## FTextureSource::FMipData::IsValid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 570 · function

```
bool FTextureSource::FMipData::IsValid() const
```

AST · строки 570–570

```
570 Возвращает !MipData.IsNull()
```

<a id="sym-1298338"></a>

## FTextureSource::FMipData::ResetData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 572 · function

```
void FTextureSource::FMipData::ResetData()
```

Передаёт управление MipData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 572–572

```
572 Вызывает MipData.Reset()
```

<a id="sym-1298339"></a>

## FTextureSource::FMipData::GetData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 574 · function

```
FSharedBuffer FTextureSource::FMipData::GetData() const
```

AST · строки 574–574

```
574 Возвращает MipData
```

<a id="sym-1298340"></a>

## FTextureSource::FMipData::FMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 580 · prototype

```
FTextureSource::FMipData::FMipData(const FTextureSource & InSource,FSharedBuffer InData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357252)

<a id="sym-1298341"></a>

## FTextureSource::FMipLock::FMipLock

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 595 · prototype

```
FTextureSource::FMipLock::FMipLock(ELockState InLockState,FTextureSource * InTextureSource,int32 InBlockIndex,int32 InLayerIndex,int32 InMipIndex)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357177)

Комментарий исходника

```
constructor locks the mip (can fail, check IsValid())
```

<a id="sym-1298342"></a>

## FTextureSource::FMipLock::FMipLock

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 596 · prototype

```
FTextureSource::FMipLock::FMipLock(ELockState InLockState,FTextureSource * InTextureSource,int32 InMipIndex)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357178)

<a id="sym-1298343"></a>

## FTextureSource::FMipLock::FMipLock

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 599 · prototype

```
FTextureSource::FMipLock::FMipLock(FMipLock &&)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357179)

Комментарий исходника

```
move constructor
```

<a id="sym-1298344"></a>

## FTextureSource::FMipLock::~FMipLock

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 602 · prototype

```
FTextureSource::FMipLock::~FMipLock()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357180)

Комментарий исходника

```
destructor unlocks
```

<a id="sym-1298345"></a>

## FTextureSource::FMipLock::GetRawData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 611 · function

```
const void * FTextureSource::FMipLock::GetRawData() const
```

AST · строки 611–615

```
613 Вызывает check( LockState != ELockState::None )
614 Возвращает Image.RawData
```

<a id="sym-1298346"></a>

## FTextureSource::FMipLock::GetMutableData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 616 · function

```
void * FTextureSource::FMipLock::GetMutableData() const
```

AST · строки 616–620

```
618 Вызывает check( LockState == ELockState::ReadWrite )
619 Возвращает Image.RawData
```

<a id="sym-1298347"></a>

## FTextureSource::FMipLock::GetDataSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 621 · function

```
int64 FTextureSource::FMipLock::GetDataSize() const
```

Возвращает результат Image.GetImageSizeBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–621

```
621 Возвращает Image.GetImageSizeBytes()
```

<a id="sym-1298348"></a>

## FTextureSource::FMipLock::IsValid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 623 · function

```
bool FTextureSource::FMipLock::IsValid() const
```

AST · строки 623–630

```
626 Объявляет — bool bNotNull = Image.RawData != nullptr;
627 Объявляет — bool bNotNone = LockState != ELockState::None;
628 Вызывает check( bNotNull == bNotNone )
629 Возвращает bNotNull
```

<a id="sym-1298349"></a>

## FTextureSource::FMipLock::FMipLock

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 635 · prototype

```
FTextureSource::FMipLock::FMipLock()
```

Явное объявление · строки 635–635

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1298350"></a>

## FTextureSource::FMipLock::FMipLock

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 636 · prototype

```
FTextureSource::FMipLock::FMipLock(const FMipLock &)
```

Явное объявление · строки 636–636

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1298351"></a>

## FTextureSource::FMipLock::operator =

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 637 · prototype

```
FMipLock & FTextureSource::FMipLock::operator =(const FMipLock &)
```

Явное объявление · строки 637–637

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1298352"></a>

## FTextureSource::FMipLock::operator =

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 638 · prototype

```
FMipLock & FTextureSource::FMipLock::operator =(FMipLock && Other)
```

Явное объявление · строки 638–638

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1298353"></a>

## FTextureSource::CheckTextureIsUnlocked

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 679 · prototype

```
void FTextureSource::CheckTextureIsUnlocked(const TCHAR * DebugMessage)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357176)

<a id="sym-1298354"></a>

## FTextureSource::LockMipInternal

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 686 · prototype

```
FMutableMemoryView FTextureSource::LockMipInternal(int32 BlockIndex,int32 LayerIndex,int32 MipIndex,ELockState RequestedLockState,FImageInfo & OutImageInfo)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357183)

Комментарий исходника

```
Internal implementation for locking the mip data, called by LockMipReadOnly or LockMip.
```

<a id="sym-1298355"></a>

## FTextureSource::Decompress

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 690 · prototype

```
FSharedBuffer FTextureSource::Decompress(class IImageWrapperModule * ImageWrapperModule=nullptr) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357175)

Комментарий исходника

```
ImageWrapperModule is not used
```

<a id="sym-1298356"></a>

## FTextureSource::TryDecompressData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 692 · prototype

```
FSharedBuffer FTextureSource::TryDecompressData() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357205)

Комментарий исходника

```
Attempt to decompress the source data from a compressed format. All failures will be logged and result in the method returning false
```

<a id="sym-1298357"></a>

## FTextureSource::DoUEDeltaTransform

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 696 · prototype

```
FSharedBuffer FTextureSource::DoUEDeltaTransform(FSharedBuffer InBuffer,bool bForward) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357203)

Комментарий исходника

```
Do TSCF_UEDELTA transform.  Returned buffer is same size as source.
DoUEDeltaTransform( DoUEDeltaTransform(Buffer,true), false) == Buffer
```

<a id="sym-1298358"></a>

## FTextureSource::CalcTotalSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 699 · prototype

```
int64 FTextureSource::CalcTotalSize() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357210)

Комментарий исходника

```
total size of source data in bytes
```

<a id="sym-1298359"></a>

## FTextureSource::CalcBlockSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 701 · prototype

```
int64 FTextureSource::CalcBlockSize(int32 BlockIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357211)

Комментарий исходника

```
size of block in bytes, over all layers
```

<a id="sym-1298360"></a>

## FTextureSource::CalcLayerSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 702 · prototype

```
int64 FTextureSource::CalcLayerSize(int32 BlockIndex,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357212)

<a id="sym-1298361"></a>

## FTextureSource::CalcBlockSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 703 · prototype

```
int64 FTextureSource::CalcBlockSize(const FTextureSourceBlock & Block) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357213)

<a id="sym-1298362"></a>

## FTextureSource::CalcLayerSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 704 · prototype

```
int64 FTextureSource::CalcLayerSize(const FTextureSourceBlock & Block,int32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357214)

<a id="sym-1298363"></a>

## FTextureSource::InitLayeredImpl

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 706 · prototype

```
void FTextureSource::InitLayeredImpl(int32 NewSizeX,int32 NewSizeY,int32 NewNumSlices,int32 NewNumLayers,int32 NewNumMips,const ETextureSourceFormat * NewLayerFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357270)

<a id="sym-1298364"></a>

## FTextureSource::InitBlockedImpl

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 714 · prototype

```
void FTextureSource::InitBlockedImpl(const ETextureSourceFormat * InLayerFormats,const FTextureSourceBlock * InBlocks,int32 InNumLayers,int32 InNumBlocks)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357271)

<a id="sym-1298365"></a>

## FTextureSource::EnsureBlocksAreSorted

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 719 · prototype

```
bool FTextureSource::EnsureBlocksAreSorted()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357273)

<a id="sym-1298366"></a>

## FTextureSource::UpdateChannelLinearMinMax

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 725 · prototype

```
bool FTextureSource::UpdateChannelLinearMinMax()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357269)

Комментарий исходника

```
UpdateChannelLinearMinMax runs FImageCore::ComputeChannelLinearMinMax on all blocks and layers (but only mip0), returns false
if the source was unable to be locked and leaves the channel minmax as unknown.
Compute just gets the values and leaves the cached minax in the Source untouched.
```

<a id="sym-1298367"></a>

## FTextureSource::ComputeChannelLinearMinMax

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 726 · prototype

```
bool FTextureSource::ComputeChannelLinearMinMax(int32 InLayerIndex,FLinearColor & OutMinColor,FLinearColor & OutMaxColor) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357263)

<a id="sym-1298368"></a>

## FTextureSource::GetLayerColorInfo

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 728 · prototype

```
void FTextureSource::GetLayerColorInfo(TArray<FTextureSourceLayerColorInfo> & OutLayerColorInfo) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357264)

<a id="sym-1298369"></a>

## FTextureSource::SetLayerColorInfo

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 729 · prototype

```
void FTextureSource::SetLayerColorInfo(const TArray<FTextureSourceLayerColorInfo> & InLayerColorInfo)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357265)

<a id="sym-1298370"></a>

## FTextureSource::ResetLayerColorInfo

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 730 · prototype

```
void FTextureSource::ResetLayerColorInfo()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357266)

<a id="sym-1298371"></a>

## FTextureSource::HasLayerColorInfo

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 731 · prototype

```
bool FTextureSource::HasLayerColorInfo() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357267)

<a id="sym-1298372"></a>

## FTextureSource::UpdateChannelMinMaxFromIncomingTextureData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 739 · prototype

```
bool FTextureSource::UpdateChannelMinMaxFromIncomingTextureData(FMemoryView InNewTextureData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357268)

Комментарий исходника

```
As per UpdateChannelLinearMinMax(), except acts on incoming new data rather than locking existing mips.
InNewTextureData must be uncompressed
UpdateChannelMinMaxFromIncomingTextureData does not use the BulkData or CompressionFormat on the TextureSource
but it does use the dimensions/blocks/etc. they must be set before calling this.
returns true/false for success/failure.
failure may occur if the size of InNewTextureData does not match the dimensions set in the Texturesource
```

<a id="sym-1298373"></a>

## FTextureSource::UseHashAsGuid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 743 · prototype

```
void FTextureSource::UseHashAsGuid()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357216)

Комментарий исходника

```
Uses a hash as the GUID, useful to prevent creating new GUIDs on load for legacy assets.
This is automatically done by Init() and Mip Lock/Unlock.  New textures should always have the data hash as Id.
```

<a id="sym-1298374"></a>

## FTextureSource::ReleaseSourceMemory

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 746 · function

```
void FTextureSource::ReleaseSourceMemory()
```

AST · строки 746–746

```
746 Пустое тело функции.
```

<a id="sym-1298375"></a>

## FTextureSource::HasHadBulkDataCleared

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 749 · function

```
bool FTextureSource::HasHadBulkDataCleared() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 749–749

```
749 Возвращает false
```

<a id="sym-1298376"></a>

## FOptTexturePlatformData::FOptTexturePlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 852 · function

```
FOptTexturePlatformData::FOptTexturePlatformData()
```

AST · строки 852–855

```
853 Инициализирует — : ExtData(0) , NumMipsInTail(0)
855 Пустое тело функции.
```

<a id="sym-1298377"></a>

## FOptTexturePlatformData::operator ==

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 857 · function

```
bool FOptTexturePlatformData::operator ==(FOptTexturePlatformData const & RHS) const
```

AST · строки 857–861

```
859 Возвращает ExtData == RHS.ExtData && NumMipsInTail == RHS.NumMipsInTail
```

<a id="sym-1298378"></a>

## FOptTexturePlatformData::operator !=

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 863 · function

```
bool FOptTexturePlatformData::operator !=(FOptTexturePlatformData const & RHS) const
```

AST · строки 863–866

```
865 Возвращает !(*this == RHS)
```

<a id="sym-1298379"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 868 · function

```
FArchive & operator <<(FArchive & Ar,FOptTexturePlatformData & Data)
```

Границы Ctags · строки 868–873

```
870 Операция — Ar << Data.ExtData
871 Операция — Ar << Data.NumMipsInTail
872 Возвращает Ar
```

<a id="sym-1298380"></a>

## FTexturePlatformData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 882 · prototype

```
FTexturePlatformData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1298381"></a>

## FTexturePlatformData::FStructuredDerivedDataKey::operator ==

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 974 · function

```
bool FTexturePlatformData::FStructuredDerivedDataKey::operator ==(const FStructuredDerivedDataKey & Other) const
```

AST · строки 974–982

```
976 Возвращает DecodeBuildDefinitionKey == Other.DecodeBuildDefinitionKey && TilingBuildDefinitionKey == Other.TilingBuildDefinitionKey && DeTilingBuildDefinitionKey == Other.DeTilingBuildDefinitionKey && BuildDefinitionKey == Other.BuildDefinitionKey && SourceGuid == Other.SourceGuid && CompositeSourceGuid == Other.CompositeSourceGuid
```

<a id="sym-1298382"></a>

## FTexturePlatformData::FStructuredDerivedDataKey::operator !=

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 984 · function

```
bool FTexturePlatformData::FStructuredDerivedDataKey::operator !=(const FStructuredDerivedDataKey & Other) const
```

AST · строки 984–992

```
986 Возвращает DecodeBuildDefinitionKey != Other.DecodeBuildDefinitionKey || DeTilingBuildDefinitionKey != Other.DeTilingBuildDefinitionKey || TilingBuildDefinitionKey != Other.TilingBuildDefinitionKey || BuildDefinitionKey != Other.BuildDefinitionKey || SourceGuid != Other.SourceGuid || CompositeSourceGuid != Other.CompositeSourceGuid
```

<a id="sym-1298383"></a>

## FTexturePlatformData::FTexturePlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1011 · prototype

```
FTexturePlatformData::FTexturePlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357562)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1298384"></a>

## FTexturePlatformData::~FTexturePlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1014 · prototype

```
FTexturePlatformData::~FTexturePlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357563)

Комментарий исходника

```
Destructor.
```

<a id="sym-1298385"></a>

## FTexturePlatformData::IsReadyForAsyncPostLoad

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1024 · prototype

```
bool FTexturePlatformData::IsReadyForAsyncPostLoad() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357564)

Комментарий исходника

```
Return whether TryLoadMips() would stall because async loaded mips are not yet available.
```

<a id="sym-1298386"></a>

## FTexturePlatformData::TryLoadMips

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1035 · prototype

```
bool FTexturePlatformData::TryLoadMips(int32 FirstMipToLoad,void ** OutMipData,FStringView DebugContext)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357565)

Комментарий исходника

```
Try to load mips from the derived data cache.
@param FirstMipToLoad - The first mip index to load.
@param OutMipData -	Must point to an array of pointers with at least
					Texture.Mips.Num() - FirstMipToLoad + 1 entries. Upon
					return those pointers will contain mip data.
@param DebugContext - A string used for debug tracking and logging. Usually Texture->GetPathName()
@returns true if all requested mips have been loaded.
```

<a id="sym-1298387"></a>

## FTexturePlatformData::TryLoadMipsWithSizes

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1036 · prototype

```
bool FTexturePlatformData::TryLoadMipsWithSizes(int32 FirstMipToLoad,void ** OutMipData,int64 * OutMipSize,FStringView DebugContext)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357566)

<a id="sym-1298388"></a>

## FTexturePlatformData::Serialize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1039 · prototype

```
void FTexturePlatformData::Serialize(FArchive & Ar,class UTexture * Owner)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357584)

Комментарий исходника

```
Serialization.
```

<a id="sym-1298389"></a>

## FTexturePlatformData::GetDerivedDataMipKeyString

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1042 · prototype

```
FString FTexturePlatformData::GetDerivedDataMipKeyString(int32 MipIndex,const FTexture2DMipMap & Mip) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357585)

<a id="sym-1298390"></a>

## FTexturePlatformData::MakeMipId

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1043 · prototype

```
UE::DerivedData::FValueId FTexturePlatformData::MakeMipId(int32 MipIndex)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357586)

<a id="sym-1298391"></a>

## FTexturePlatformData::SerializeCooked

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1054 · prototype

```
void FTexturePlatformData::SerializeCooked(FArchive & Ar,class UTexture * Owner,bool bStreamable,const bool bSerializeMipData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357587)

Комментарий исходника

```
Serialization for cooked builds.

@param Ar Archive to serialize with
@param Owner Owner texture
@param bStreamable set up serialization to stream some mips
@param bSerializeMipData if false, no mip bulk data will be serialized.  This should only be false when an alternate All Mip Data Provider is attached.
```

<a id="sym-1298392"></a>

## FTexturePlatformData::SetPackedData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1056 · function

```
void FTexturePlatformData::SetPackedData(int32 InNumSlices,bool bInHasOptData,bool bInCubeMap,bool bInHasCpuCopy)
```

AST · строки 1056–1059

```
1058 Записывает в PackedData значение (InNumSlices & BitMask_NumSlices) | (bInCubeMap ? BitMask_CubeMap : 0) | (bInHasOptData ? BitMask_HasOptData : 0) | (bInHasCpuCopy ? BitMask_HasCpuCopy : 0)
```

<a id="sym-1298393"></a>

## FTexturePlatformData::GetHasOptData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1061 · function

```
bool FTexturePlatformData::GetHasOptData() const
```

AST · строки 1061–1064

```
1063 Возвращает (PackedData & BitMask_HasOptData) == BitMask_HasOptData
```

<a id="sym-1298394"></a>

## FTexturePlatformData::SetOptData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1066 · function

```
void FTexturePlatformData::SetOptData(FOptTexturePlatformData Data)
```

AST · строки 1066–1073

```
1069 Объявляет — bool bHasOptData = Data != FOptTexturePlatformData();
1070 Записывает в PackedData значение (bHasOptData ? BitMask_HasOptData : 0) | (PackedData & (~BitMask_HasOptData))
1072 Записывает в OptData значение Data
```

<a id="sym-1298395"></a>

## FTexturePlatformData::GetHasCpuCopy

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1075 · function

```
bool FTexturePlatformData::GetHasCpuCopy() const
```

AST · строки 1075–1078

```
1077 Возвращает (PackedData & BitMask_HasCpuCopy) == BitMask_HasCpuCopy
```

<a id="sym-1298396"></a>

## FTexturePlatformData::SetHasCpuCopy

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1080 · function

```
void FTexturePlatformData::SetHasCpuCopy(bool bInHasCpuCopy)
```

AST · строки 1080–1083

```
1082 Записывает в PackedData значение (bInHasCpuCopy ? BitMask_HasCpuCopy : 0) | (PackedData & (~BitMask_HasCpuCopy))
```

<a id="sym-1298397"></a>

## FTexturePlatformData::IsCubemap

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1085 · function

```
bool FTexturePlatformData::IsCubemap() const
```

AST · строки 1085–1088

```
1087 Возвращает (PackedData & BitMask_CubeMap) == BitMask_CubeMap
```

<a id="sym-1298398"></a>

## FTexturePlatformData::SetIsCubemap

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1090 · function

```
void FTexturePlatformData::SetIsCubemap(bool bCubemap)
```

AST · строки 1090–1093

```
1092 Записывает в PackedData значение (bCubemap ? BitMask_CubeMap : 0) | (PackedData & (~BitMask_CubeMap))
```

<a id="sym-1298399"></a>

## FTexturePlatformData::GetNumSlices

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1095 · function

```
int32 FTexturePlatformData::GetNumSlices() const
```

AST · строки 1095–1098

```
1097 Возвращает (int32)(PackedData & BitMask_NumSlices)
```

<a id="sym-1298400"></a>

## FTexturePlatformData::SetNumSlices

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1100 · function

```
void FTexturePlatformData::SetNumSlices(int32 NumSlices)
```

AST · строки 1100–1103

```
1102 Записывает в PackedData значение (NumSlices & BitMask_NumSlices) | (PackedData & (~BitMask_NumSlices))
```

<a id="sym-1298401"></a>

## FTexturePlatformData::GetNumMipsInTail

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1105 · function

```
int32 FTexturePlatformData::GetNumMipsInTail() const
```

AST · строки 1105–1108

```
1107 Возвращает OptData.NumMipsInTail
```

<a id="sym-1298402"></a>

## FTexturePlatformData::GetExtData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1110 · function

```
int32 FTexturePlatformData::GetExtData() const
```

AST · строки 1110–1113

```
1112 Возвращает OptData.ExtData
```

<a id="sym-1298403"></a>

## FTexturePlatformData::Reset

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1117 · prototype

```
void FTexturePlatformData::Reset()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357543)

Комментарий исходника

```
Clears the data such that a new Cache() call can load new data in to the structure.
```

<a id="sym-1298404"></a>

## FTexturePlatformData::IsAsyncWorkComplete

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1119 · prototype

```
bool FTexturePlatformData::IsAsyncWorkComplete() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357541)

<a id="sym-1298405"></a>

## FTexturePlatformData::Cache

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1133 · prototype

```
void FTexturePlatformData::Cache(class UTexture & InTexture,const FTextureBuildSettings * InSettingsPerLayerFetchFirst,const FTextureBuildSettings * InSettingsPerLayerFetchOrBuild,const FTexturePlatformData::FTextureEncodeResultMetadata * OutResultMetadataPerLayerFetchFirst,const FTexturePlatformData::FTextureEncodeResultMetadata * OutResultMetadataPerLayerFetchOrBuild,uint32 InFlags,class ITextureCompressorModule * Compressor)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357538)

Комментарий исходника

```
Compresses the texture using the given compressor and adds the result to the DDC.
This might not be synchronous, and might be called from a worker thread!

If Compressor is 0, uses the default texture compressor module. Must be nonzero
if called from a worker thread.

InFlags are ETextureCacheFlags.
InSettingsPerLayerFetchFirst can be nullptr - if not, then the caceh will check if
the corresponding texture exists in the DDC before trying the FetchOrBuild settings.
FetchFirst is ignored if forcerebuild is passed as a flag.
InSettingsPerLayerFetchOrBuild is required. If a texture matching the settings exists
in the ddc, it is used, otherwise it is built.
```

<a id="sym-1298406"></a>

## FTexturePlatformData::FinishCache

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1141 · prototype

```
void FTexturePlatformData::FinishCache()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357542)

<a id="sym-1298407"></a>

## FTexturePlatformData::TryCancelCache

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1142 · prototype

```
bool FTexturePlatformData::TryCancelCache()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357539)

<a id="sym-1298408"></a>

## FTexturePlatformData::CancelCache

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1143 · prototype

```
void FTexturePlatformData::CancelCache()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357540)

<a id="sym-1298409"></a>

## FTexturePlatformData::TryInlineMipData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1144 · prototype

```
bool FTexturePlatformData::TryInlineMipData(int32 FirstMipToLoad=0,FStringView DebugContext=FStringView ())
```

[Разбор связанной реализации](symbols-1358.md#sym-1357559)

<a id="sym-1298410"></a>

## FTexturePlatformData::TouchStreamingMipDDCData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1145 · prototype

```
void FTexturePlatformData::TouchStreamingMipDDCData(int32 InMipCount,FStringView DebugContext)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357557)

<a id="sym-1298411"></a>

## FTexturePlatformData::LaunchEstimateOnDiskSizeTask

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1146 · prototype

```
TFuture<TTuple<uint64,uint64>> FTexturePlatformData::LaunchEstimateOnDiskSizeTask(FOodleDataCompression::ECompressor InOodleCompressor,FOodleDataCompression::ECompressionLevel InOodleCompressionLevel,uint32 InCompressionBlockSize,FStringView InDebugContext)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357555)

<a id="sym-1298412"></a>

## FTexturePlatformData::AreDerivedMipsAvailable

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1151 · prototype

```
bool FTexturePlatformData::AreDerivedMipsAvailable(FStringView Context) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357575)

<a id="sym-1298413"></a>

## FTexturePlatformData::AreDerivedVTChunksAvailable

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1152 · prototype

```
bool FTexturePlatformData::AreDerivedVTChunksAvailable(FStringView Context) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357577)

<a id="sym-1298414"></a>

## FTexturePlatformData::AreDerivedMipsAvailable

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1154 · prototype

```
bool FTexturePlatformData::AreDerivedMipsAvailable() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357579)

<a id="sym-1298415"></a>

## FTexturePlatformData::AreDerivedVTChunksAvailable

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1156 · prototype

```
bool FTexturePlatformData::AreDerivedVTChunksAvailable() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357580)

<a id="sym-1298416"></a>

## FTexturePlatformData::GetNumNonStreamingMips

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1160 · prototype

```
int32 FTexturePlatformData::GetNumNonStreamingMips(bool bIsStreamingPossible) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357568)

Комментарий исходника

```
Return the number of mips that are not streamable.
```

<a id="sym-1298417"></a>

## FTexturePlatformData::GetNumNonOptionalMips

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1162 · prototype

```
int32 FTexturePlatformData::GetNumNonOptionalMips() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357569)

Комментарий исходника

```
Return the number of mips that streamable but not optional.
```

<a id="sym-1298418"></a>

## FTexturePlatformData::CanBeLoaded

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1164 · prototype

```
bool FTexturePlatformData::CanBeLoaded() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357570)

Комментарий исходника

```
Return true if at least one mip can be loaded either from DDC or disk.
```

<a id="sym-1298419"></a>

## FTexturePlatformData::GetNumVTMips

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1167 · prototype

```
int32 FTexturePlatformData::GetNumVTMips() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357571)

Комментарий исходника

```
Only because we don't want to expose FVirtualTextureBuiltData
```

<a id="sym-1298420"></a>

## FTexturePlatformData::GetLayerPixelFormat

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1168 · prototype

```
EPixelFormat FTexturePlatformData::GetLayerPixelFormat(uint32 LayerIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357572)

<a id="sym-1298421"></a>

## FTexturePlatformData::GetPayloadSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1171 · prototype

```
int64 FTexturePlatformData::GetPayloadSize(int32 MipBias) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357573)

Комментарий исходника

```
Return the size of the texture pixel data in bytes, not including headers or alignment.
```

<a id="sym-1298422"></a>

## FTexturePlatformData::CanUseCookedDataPath

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1175 · prototype

```
bool FTexturePlatformData::CanUseCookedDataPath() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357574)

<a id="sym-1298423"></a>

## FTextureFormatSettings::FTextureFormatSettings

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1186 · function

```
GENERATED_USTRUCT_BODY () FTextureFormatSettings::FTextureFormatSettings()
```

AST · строки 1186–1193

```
1187 Инициализирует — : CompressionSettings(TC_Default) , CompressionNoAlpha(false) , CompressionForceAlpha(false) , CompressionNone(false) , CompressionYCoCg(false) , SRGB(false)
1193 Пустое тело функции.
```

<a id="sym-1298424"></a>

## FTextureFormatSettings::operator ==

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1195 · prototype

```
bool FTextureFormatSettings::operator ==(const FTextureFormatSettings & other) const
```

Явное объявление · строки 1195–1195

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1298425"></a>

## FTextureSourceColorSettings::FTextureSourceColorSettings

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1223 · prototype

```
GENERATED_USTRUCT_BODY () FTextureSourceColorSettings::FTextureSourceColorSettings()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1298426"></a>

## FTextureSourceColorSettings::UpdateColorSpaceChromaticities

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1255 · prototype

```
void FTextureSourceColorSettings::UpdateColorSpaceChromaticities()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357112)

Комментарий исходника

```
Update the chromaticity coordinates member variables based on the color space choice (unless custom).
```

<a id="sym-1298427"></a>

## UTexture::OutdatedKnownCompositeTextureDetected

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1445 · prototype

```
void UTexture::OutdatedKnownCompositeTextureDetected() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357110)

Комментарий исходника

```
Called when the CompositeTexture property gets overwritten without us knowing about it
```

<a id="sym-1298428"></a>

## UTexture::NotifyIfCompositeTextureChanged

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1446 · prototype

```
void UTexture::NotifyIfCompositeTextureChanged()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357111)

<a id="sym-1298429"></a>

## UTexture::SetCompositeTexture

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1449 · function

```
void UTexture::SetCompositeTexture(UTexture * InCompositeTexture)
```

AST · строки 1449–1455

```
1451 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CompositeTexture = InCompositeTexture;
1453 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NotifyIfCompositeTextureChanged();
```

<a id="sym-1298430"></a>

## UTexture::GetCompositeTexture

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1457 · function

```
UTexture * UTexture::GetCompositeTexture() const
```

AST с фрагментами · строки 1457–1469

```
1459 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // This should never happen and is a last resort, we should have caught the property overwrite well before we reach this code // but this can happen from legacy code that use reflection to set the property without using the new _InContainer functions // which will bypass the setter we put in place. if (KnownCompositeTexture != CompositeTexture)
1465 Вызывает OutdatedKnownCompositeTextureDetected()
1467 Возвращает CompositeTexture
1468 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1298431"></a>

## UTexture::AreDownscalePropertiesEditable

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1550 · function

```
bool UTexture::AreDownscalePropertiesEditable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1550–1550

```
1550 Возвращает false
```

<a id="sym-1298432"></a>

## UTexture::SetVirtualTextureStreaming

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1619 · prototype

```
void UTexture::SetVirtualTextureStreaming(bool bVirtualTextureStreaming)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357106)

<a id="sym-1298433"></a>

## UTexture::Blueprint_GetMemorySize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1640 · prototype

```
int64 UTexture::Blueprint_GetMemorySize() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357248)

Комментарий исходника

```
Gets the memory size of the texture, in bytes.
This is the size in GPU memory of the built platformdata, accounting for LODBias, etc.
Returns zero for error.
```

<a id="sym-1298434"></a>

## UTexture::Blueprint_GetTextureSourceDiskAndMemorySize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1649 · prototype

```
void UTexture::Blueprint_GetTextureSourceDiskAndMemorySize(int64 & OutDiskSize,int64 & OutMemorySize) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357249)

Комментарий исходника

```
Gets the memory size of the texture source top mip, in bytes, and the size on disk of the asset, which may be compressed.
Uses texture source, not available in runtime games.
Does not cause texture source to be loaded, queries cached values.
Returns zero for error.
```

<a id="sym-1298435"></a>

## UTexture::ComputeTextureSourceChannelMinMax

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1658 · prototype

```
bool UTexture::ComputeTextureSourceChannelMinMax(FLinearColor & OutColorMin,FLinearColor & OutColorMax) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357251)

Комментарий исходника

```
Scan the texture source pixels to compute the min & max values of the RGBA channels.
Uses texture source, not available in runtime games.
Causes texture source data to be loaded, is computed by scanning pixels when called.
Will set Min=Max=zero and return false on failure
```

<a id="sym-1298436"></a>

## UTexture::Blueprint_GetTextureSourceIdString

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1665 · prototype

```
bool UTexture::Blueprint_GetTextureSourceIdString(FString & OutTextureSourceId)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357250)

Комментарий исходника

```
Return the ID for the texture source.
If the source isn't valid or editor data isn't available, returns false.
```

<a id="sym-1298437"></a>

## UTexture::UTexture

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1695 · prototype

```
UTexture::UTexture(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357086)

<a id="sym-1298438"></a>

## UTexture::~UTexture

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1696 · prototype

```
UTexture::~UTexture()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357087)

<a id="sym-1298439"></a>

## UTexture::SetResource

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1699 · prototype

```
void UTexture::SetResource(FTextureResource * Resource)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357088)

Комментарий исходника

```
Set texture's resource, can be NULL
```

<a id="sym-1298440"></a>

## UTexture::GetResource

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1702 · prototype

```
FTextureResource * UTexture::GetResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357084)

Комментарий исходника

```
Get the texture's resource, can be NULL
```

<a id="sym-1298441"></a>

## UTexture::GetResource

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1705 · prototype

```
const FTextureResource * UTexture::GetResource() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357083)

Комментарий исходника

```
Get the const texture's resource, can be NULL
```

<a id="sym-1298442"></a>

## UTexture::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1714 · prototype

```
UTexture::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTextureSaved,class UTexture *)
```

Явное объявление · строки 1714–1714

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTextureSaved,class UTexture *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1298443"></a>

## UTexture::ExportCustomProperties

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1718 · prototype

```
void UTexture::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357094)

<a id="sym-1298444"></a>

## UTexture::ImportCustomProperties

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1719 · prototype

```
void UTexture::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357095)

<a id="sym-1298445"></a>

## UTexture::PostEditImport

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1720 · prototype

```
void UTexture::PostEditImport()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357096)

<a id="sym-1298446"></a>

## UTexture::GetTextureClass

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1723 · prototype

```
ETextureClass UTexture::GetTextureClass() const
```

Явное объявление · строки 1723–1723

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298447"></a>

## UTexture::ReleaseResource

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1728 · prototype

```
void UTexture::ReleaseResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357090)

Комментарий исходника

```
Resets the resource for the texture.
```

<a id="sym-1298448"></a>

## UTexture::UpdateResource

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1736 · function

```
void UTexture::UpdateResource()
```

Передаёт управление UpdateResourceWithParams с аргументами EUpdateResourceFlags::None. Сам вызов записан как отдельная инструкция.

AST · строки 1736–1736

```
1736 Вызывает UpdateResourceWithParams(EUpdateResourceFlags::None)
```

<a id="sym-1298449"></a>

## UTexture::UpdateResourceWithParams

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1753 · prototype

```
void UTexture::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357092)

Комментарий исходника

```
Creates a new resource for the texture, and updates any cached references to the resource. It is always
best practice to call BlockOnAnyAsyncBuild() before assuming the resource is ready if you need it immediately,
even if you use the Synchronous flag to ensure the texture compiler has finished with it.
```

<a id="sym-1298450"></a>

## UTexture::CreateResource

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1758 · prototype

```
class:FTextureResource * UTexture::CreateResource()
```

Явное объявление · строки 1758–1758

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298451"></a>

## UTexture::UpdateCachedLODBias

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1762 · function

```
void UTexture::UpdateCachedLODBias()
```

AST · строки 1762–1765

```
1763 Пустое тело функции.
```

<a id="sym-1298452"></a>

## UTexture::GetCachedLODBias

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1767 · function

```
int32 UTexture::GetCachedLODBias() const
```

Возвращает результат CalculateLODBias с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1767–1771

```
1770 Возвращает CalculateLODBias(true)
```

<a id="sym-1298453"></a>

## UTexture::CalculateLODBias

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1779 · prototype

```
int32 UTexture::CalculateLODBias(bool bWithCinematicMipBias) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357594)

Комментарий исходника

```
Calculate the combined LOD bias based on texture LOD group and LOD bias.
  CalculateLODBias(true) >= CalculateLODBias(false)
  CalculateLODBias(true) == CalculateLODBias(false) + NumCinematicMipLevels , except when a clamp was applied
@return	LOD bias
```

<a id="sym-1298454"></a>

## UTexture::GetMaterialType

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1784 · prototype

```
EMaterialValueType UTexture::GetMaterialType() const
```

Явное объявление · строки 1784–1784

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298455"></a>

## UTexture::IsCurrentlyVirtualTextured

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1792 · function

```
bool UTexture::IsCurrentlyVirtualTextured() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1792–1795

```
1794 Возвращает false
```

<a id="sym-1298456"></a>

## UTexture::HasRuntimeVariableSRGB

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1804 · function

```
bool UTexture::HasRuntimeVariableSRGB() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1804–1807

```
1806 Возвращает false
```

<a id="sym-1298457"></a>

## UTexture::GetTextureStreamingMethod

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1811 · prototype

```
ETextureStreamingMethod UTexture::GetTextureStreamingMethod() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357149)

Комментарий исходника

```
Returns the type of streaming the texture is currently using on the current platform. (None/Streamed/Virtual) *
```

<a id="sym-1298458"></a>

## UTexture::GetVirtualTextureBuildSettings

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1814 · prototype

```
void UTexture::GetVirtualTextureBuildSettings(struct FVirtualTextureBuildSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357607)

Комментарий исходника

```
Returns the virtual texture build settings.
```

<a id="sym-1298459"></a>

## UTexture::RequiresVirtualTexturing

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1819 · prototype

```
bool UTexture::RequiresVirtualTexturing() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357593)

Комментарий исходника

```
Returns true if this Texture cannot be built unless it has VT enabled.
Does not check the VirtualTextureStreaming bool on the texture, this is telling you if that bool must be true. *
```

<a id="sym-1298460"></a>

## UTexture::IsVirtualTexturingEnabled

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1824 · prototype

```
bool UTexture::IsVirtualTexturingEnabled(const ITargetPlatformSettings * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357098)

Комментарий исходника

```
Check the Project settings to see if VT is enabled.
Optionally also checks the TargetPlatform. *
```

<a id="sym-1298461"></a>

## UTexture::GetRunningPlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1830 · function

```
FTexturePlatformData ** UTexture::GetRunningPlatformData()
```

AST · строки 1830–1830

```
1830 Возвращает NULL
```

<a id="sym-1298462"></a>

## UTexture::GetCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1831 · function

```
TMap<FString,FTexturePlatformData * > * UTexture::GetCookedPlatformData()
```

AST · строки 1831–1831

```
1831 Возвращает NULL
```

<a id="sym-1298463"></a>

## UTexture::CleanupCachedRunningPlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1833 · prototype

```
void UTexture::CleanupCachedRunningPlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357608)

<a id="sym-1298464"></a>

## UTexture::GetBuiltTextureSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1839 · prototype

```
void UTexture::GetBuiltTextureSize(const ITargetPlatform * TargetPlatform,int32 & OutSizeX,int32 & OutSizeY,int32 & OutSizeZ) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357238)

Комментарий исходника

```
Get the dimensions of the largest mip of the texture when built for the target platform
  accounting for LODBias and other constraints
```

<a id="sym-1298465"></a>

## UTexture::GetBuiltTextureSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1840 · prototype

```
void UTexture::GetBuiltTextureSize(const class ITargetPlatformSettings * TargetPlatformSettings,const class ITargetPlatformControls * TargetPlatformControls,int32 & OutSizeX,int32 & OutSizeY,int32 & OutSizeZ) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357237)

<a id="sym-1298466"></a>

## UTexture::GetBuiltTextureSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1842 · function

```
void UTexture::GetBuiltTextureSize(const ITargetPlatform * TargetPlatform,int32 & OutSizeX,int32 & OutSizeY) const
```

AST · строки 1842–1846

```
1844 Объявляет — int32 IgnoredSizeZ;
1845 Вызывает GetBuiltTextureSize(TargetPlatform,OutSizeX,OutSizeY,IgnoredSizeZ)
```

<a id="sym-1298467"></a>

## UTexture::GetBuiltTextureSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1847 · function

```
void UTexture::GetBuiltTextureSize(const class ITargetPlatformSettings * TargetPlatformSettings,const class ITargetPlatformControls * TargetPlatformControls,int32 & OutSizeX,int32 & OutSizeY) const
```

AST · строки 1847–1851

```
1849 Объявляет — int32 IgnoredSizeZ;
1850 Вызывает GetBuiltTextureSize(TargetPlatformSettings,TargetPlatformControls,OutSizeX,OutSizeY,IgnoredSizeZ)
```

<a id="sym-1298468"></a>

## UTexture::Blueprint_GetBuiltTextureSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1858 · prototype

```
FVector3f UTexture::Blueprint_GetBuiltTextureSize()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357239)

Комментарий исходника

```
Get the dimensions of the largest mip of the texture when built, accounting for LODBias and other constraints
 Returns the 3d size when built for the current platform.  Does not cause texture to get built.
```

<a id="sym-1298469"></a>

## UTexture::SerializeCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1863 · prototype

```
void UTexture::SerializeCookedPlatformData(class FArchive & Ar,const bool bSerializeMipData=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357609)

Комментарий исходника

```
Serializes cooked platform data.
```

<a id="sym-1298470"></a>

## UTexture::AddAssetUserData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1866 · prototype

```
void UTexture::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357143)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1298471"></a>

## UTexture::RemoveUserDataOfClass

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1867 · prototype

```
void UTexture::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357145)

<a id="sym-1298472"></a>

## UTexture::GetAssetUserDataOfClass

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1868 · prototype

```
UAssetUserData * UTexture::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357144)

<a id="sym-1298473"></a>

## UTexture::GetAssetUserDataArray

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1869 · prototype

```
const TArray<UAssetUserData * > * UTexture::GetAssetUserDataArray() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357146)

<a id="sym-1298474"></a>

## UTexture::CachePlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1883 · prototype

```
void UTexture::CachePlatformData(bool bAsyncCache=false,bool bAllowAsyncBuild=false,bool bAllowAsyncLoading=false,class ITextureCompressorModule * Compressor=nullptr,bool bForceRebuild=false)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357596)

Комментарий исходника

```
Caches platform data for the texture.

@param bAsyncCache spawn a thread to cache the platform data 
@param bAllowAsyncBuild allow building the DDC file in the thread if missing.
@param bAllowAsyncLoading allow loading source data in the thread if missing (the data won't be reusable for later use though)
@param Compressor optional compressor as the texture compressor can not be retrieved from an async thread.

This is called optionally from worker threads via the FAsyncEncode class (LightMaps, ShadowMaps)
```

<a id="sym-1298475"></a>

## UTexture::CanBuildPlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1889 · prototype

```
bool UTexture::CanBuildPlatformData(const ITargetPlatformSettings * TargetPlatform=nullptr) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357595)

Комментарий исходника

```
Returns if it is possible to build this texture for a given TargetPlatform (or any).
This supercedes checking Source.IsValid()
When this returns false, CachePlatformData will not attempt to build or cache the PlatformData.
```

<a id="sym-1298476"></a>

## UTexture::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1894 · prototype

```
void UTexture::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357598)

Комментарий исходника

```
Begins caching platform data in the background for the platform requested
```

<a id="sym-1298477"></a>

## UTexture::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1901 · prototype

```
bool UTexture::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357601)

Комментарий исходника

```
Have we finished loading all the cooked platform data for the given platform.
Note that this return true when there's no more work to be done, which includes failure
due to errors. Never returning true will livelock the cook!
```

<a id="sym-1298478"></a>

## UTexture::ClearCachedCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1908 · prototype

```
void UTexture::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357599)

Комментарий исходника

```
Clears cached cooked platform data for specific platform

@param	TargetPlatform	target platform to cache platform specific data for
```

<a id="sym-1298479"></a>

## UTexture::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1915 · prototype

```
void UTexture::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357600)

Комментарий исходника

```
Clear all cached cooked platform data

@param	TargetPlatform	target platform to cache platform specific data for
```

<a id="sym-1298480"></a>

## UTexture::IsDefaultTexture

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1920 · prototype

```
bool UTexture::IsDefaultTexture() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357099)

Комментарий исходника

```
Returns true if the current texture is a default placeholder because compilation is still ongoing.
```

<a id="sym-1298481"></a>

## UTexture::BeginCachePlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1925 · prototype

```
void UTexture::BeginCachePlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357597)

Комментарий исходника

```
Begins caching platform data in the background.
```

<a id="sym-1298482"></a>

## UTexture::IsAsyncCacheComplete

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1930 · prototype

```
bool UTexture::IsAsyncCacheComplete() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357602)

Комментарий исходника

```
Returns true if all async caching has completed.
```

<a id="sym-1298483"></a>

## UTexture::FinishCachePlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1940 · prototype

```
void UTexture::FinishCachePlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357604)

Комментарий исходника

```
Blocks on async cache tasks and prepares platform data for use. This should only be called by the texture compilation manager.
If you call this manually when the texture has been registed in the texture compilation manager, it doesn't get cleared there
and you can end up crashing in FTextureCompilationManager::AddTextures.

If you need the texture resource after you've made modifications, you should wrap your changes in PreEditChange/PostEditChange,
then call BlockOnAnyAsyncBuild on your texture.
```

<a id="sym-1298484"></a>

## UTexture::ForceRebuildPlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1946 · prototype

```
void UTexture::ForceRebuildPlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357605)

Комментарий исходника

```
Forces platform data to be rebuilt. This function is specifically meant for getting the platform data during resource
creation when it's missing and has subtle caveats. You probably want to use UpdateResourceWithParams(EUpdateResourceFlags::ForceRebuild)!
```

<a id="sym-1298485"></a>

## UTexture::GetBuildRequiredMemory

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1952 · prototype

```
int64 UTexture::GetBuildRequiredMemory() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357226)

Комментарий исходника

```
Get an estimate of the peak amount of memory required to build this texture.
```

<a id="sym-1298486"></a>

## UTexture::MarkPlatformDataTransient

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1957 · prototype

```
void UTexture::MarkPlatformDataTransient()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357606)

Комментарий исходника

```
Marks platform data as transient. This optionally removes persistent or cached data associated with the platform.
```

<a id="sym-1298487"></a>

## UTexture::GetMaximumDimension

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1963 · prototype

```
uint32 UTexture::GetMaximumDimension() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357222)

Комментарий исходника

```
Return maximum dimension for this texture type (2d/cube/vol) in the current RHI
use GetMaximumDimensionOfNonVT for platform-independent max dim
```

<a id="sym-1298488"></a>

## UTexture::GetLayerFormatSettings

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1968 · prototype

```
void UTexture::GetLayerFormatSettings(int32 LayerIndex,FTextureFormatSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357224)

Комментарий исходника

```
Gets settings used to choose format for the given layer
```

<a id="sym-1298489"></a>

## UTexture::SetLayerFormatSettings

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1969 · prototype

```
void UTexture::SetLayerFormatSettings(int32 LayerIndex,const FTextureFormatSettings & InSettings)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357225)

<a id="sym-1298490"></a>

## UTexture::GetDefaultFormatSettings

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1971 · prototype

```
void UTexture::GetDefaultFormatSettings(FTextureFormatSettings & OutSettings) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357223)

<a id="sym-1298491"></a>

## UTexture::GetDesiredEncodeSpeed

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1973 · prototype

```
ETextureEncodeSpeed UTexture::GetDesiredEncodeSpeed() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357528)

<a id="sym-1298492"></a>

## UTexture::GetMinTextureSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1976 · prototype

```
int32 UTexture::GetMinTextureSize() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357529)

Комментарий исходника

```
Returns the minimum size that width/height/depth will be clamped to when generating this texture.
```

<a id="sym-1298493"></a>

## UTexture::GetMaxTextureSize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1978 · function

```
int32 UTexture::GetMaxTextureSize() const
```

AST · строки 1978–1978

```
1978 Возвращает MaxTextureSize
```

<a id="sym-1298494"></a>

## UTexture::ValidateSettingsAfterImportOrEdit

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1981 · prototype

```
void UTexture::ValidateSettingsAfterImportOrEdit(bool * pRequiresNotifyMaterials=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357104)

Комментарий исходника

```
Ensure settings are valid after import or edit; this is called by PostEditChange.
```

<a id="sym-1298495"></a>

## UTexture::UpdateOodleTextureSdkVersionToLatest

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1986 · prototype

```
void UTexture::UpdateOodleTextureSdkVersionToLatest(bool bDoPrePostEditChangeIfChanging=false)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357103)

Комментарий исходника

```
Change the Oodle Texture Sdk Version used to encode this texture to latest.
 You should do this any time the texture is modified, such as on reimport, since the bits are changing anyway.
```

<a id="sym-1298496"></a>

## UTexture::SetModernSettingsForNewOrChangedTexture

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 1993 · prototype

```
void UTexture::SetModernSettingsForNewOrChangedTexture()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357082)

Комментарий исходника

```
Set new default settings that are desired for textures.
These cannot be set in the constructor automatically to avoid changing old content.
When new textures are made, or the texture content changes, call this to update settings.
ApplyDefaultsForNewlyImportedTextures calls this, you don't need to call both.
```

<a id="sym-1298497"></a>

## UTexture::GetPlatformTextureFormatNamesWithPrefix

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2000 · prototype

```
void UTexture::GetPlatformTextureFormatNamesWithPrefix(const class ITargetPlatform * TargetPlatform,TArray<TArray<FName>> & OutFormats) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357244)

Комментарий исходника

```
Get TextureFormatName with platform remaps and conditional prefix
  this is the entry point API for getting the final texture format name
 OutFormats will be resized to the number of sub-flavors of the platform (typically just 1)
 OutFormats[i] gets an array of format names, one per layer
```

<a id="sym-1298498"></a>

## UTexture::GetGammaSpace

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2003 · function

```
EGammaSpace UTexture::GetGammaSpace() const
```

AST · строки 2003–2017

```
2007 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2010   Если ( SRGB && bUseLegacyGamma )
2012     Возвращает EGammaSpace::Pow22
2016 Возвращает SRGB ? EGammaSpace::sRGB : EGammaSpace::Linear
```

<a id="sym-1298499"></a>

## UTexture::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2020 · prototype

```
float UTexture::GetSurfaceWidth() const
```

Явное объявление · строки 2020–2020

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298500"></a>

## UTexture::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2023 · prototype

```
float UTexture::GetSurfaceHeight() const
```

Явное объявление · строки 2023–2023

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298501"></a>

## UTexture::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2026 · prototype

```
float UTexture::GetSurfaceDepth() const
```

Явное объявление · строки 2026–2026

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298502"></a>

## UTexture::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2029 · prototype

```
uint32 UTexture::GetSurfaceArraySize() const
```

Явное объявление · строки 2029–2029

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298503"></a>

## UTexture::GetTextureAddressX

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2031 · function

```
TextureAddress UTexture::GetTextureAddressX() const
```

AST · строки 2031–2031

```
2031 Возвращает TA_Wrap
```

<a id="sym-1298504"></a>

## UTexture::GetTextureAddressY

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2032 · function

```
TextureAddress UTexture::GetTextureAddressY() const
```

AST · строки 2032–2032

```
2032 Возвращает TA_Wrap
```

<a id="sym-1298505"></a>

## UTexture::GetTextureAddressZ

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2033 · function

```
TextureAddress UTexture::GetTextureAddressZ() const
```

AST · строки 2033–2033

```
2033 Возвращает TA_Wrap
```

<a id="sym-1298506"></a>

## UTexture::GetExternalTextureGuid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2038 · function

```
FGuid UTexture::GetExternalTextureGuid() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2038–2041

```
2040 Возвращает FGuid()
```

<a id="sym-1298507"></a>

## UTexture::IsCompiling

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2045 · function

```
bool UTexture::IsCompiling() const
```

Возвращает результат IsDefaultTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2045–2045

```
2045 Возвращает IsDefaultTexture()
```

<a id="sym-1298508"></a>

## UTexture::BlockOnAnyAsyncBuild

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2050 · prototype

```
void UTexture::BlockOnAnyAsyncBuild()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357100)

Комментарий исходника

```
if texture is currently in async build action or queue, block until it is done
note: Modify() and PreEditChange() do this.  You should usually be using PreEdit/PostEdit and not calling this directly.
```

<a id="sym-1298509"></a>

## UTexture::Modify

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2053 · prototype

```
bool UTexture::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357101)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1298510"></a>

## UTexture::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2054 · prototype

```
void UTexture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357105)

<a id="sym-1298511"></a>

## UTexture::CanEditChange

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2055 · prototype

```
bool UTexture::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357102)

<a id="sym-1298512"></a>

## UTexture::Serialize

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2057 · prototype

```
void UTexture::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357108)

<a id="sym-1298513"></a>

## UTexture::PostInitProperties

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2058 · prototype

```
void UTexture::PostInitProperties()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357113)

<a id="sym-1298514"></a>

## UTexture::PostLoad

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2059 · prototype

```
void UTexture::PostLoad()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357114)

<a id="sym-1298515"></a>

## UTexture::PreSave

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2060 · prototype

```
void UTexture::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357121)

<a id="sym-1298516"></a>

## UTexture::BeginDestroy

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2061 · prototype

```
void UTexture::BeginDestroy()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357116)

<a id="sym-1298517"></a>

## UTexture::IsReadyForFinishDestroy

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2062 · prototype

```
bool UTexture::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357117)

<a id="sym-1298518"></a>

## UTexture::FinishDestroy

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2063 · prototype

```
void UTexture::FinishDestroy()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357118)

<a id="sym-1298519"></a>

## UTexture::PostCDOContruct

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2064 · prototype

```
void UTexture::PostCDOContruct()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357141)

<a id="sym-1298520"></a>

## UTexture::AppendToClassSchema

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2066 · prototype

```
void UTexture::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357109)

<a id="sym-1298521"></a>

## UTexture::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2067 · prototype

```
void UTexture::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357123)

<a id="sym-1298522"></a>

## UTexture::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2069 · prototype

```
void UTexture::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357122)

<a id="sym-1298523"></a>

## UTexture::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2072 · prototype

```
void UTexture::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357124)

<a id="sym-1298524"></a>

## UTexture::IsPostLoadThreadSafe

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2074 · prototype

```
bool UTexture::IsPostLoadThreadSafe() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357097)

<a id="sym-1298525"></a>

## UTexture::GetLODGroupForStreaming

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2078 · function

```
int32 UTexture::GetLODGroupForStreaming() const
```

AST · строки 2078–2078

```
2078 Возвращает static_cast<int32>(LODGroup)
```

<a id="sym-1298526"></a>

## UTexture::GetRenderAssetType

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2079 · function

```
EStreamableRenderAssetType UTexture::GetRenderAssetType() const
```

AST · строки 2079–2079

```
2079 Возвращает EStreamableRenderAssetType::Texture
```

<a id="sym-1298527"></a>

## UTexture::GetMipIoFilenameHash

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2080 · prototype

```
FIoFilenameHash UTexture::GetMipIoFilenameHash(const int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357125)

<a id="sym-1298528"></a>

## UTexture::DoesMipDataExist

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2081 · prototype

```
bool UTexture::DoesMipDataExist(const int32 MipIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357126)

<a id="sym-1298529"></a>

## UTexture::HasPendingRenderResourceInitialization

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2082 · prototype

```
bool UTexture::HasPendingRenderResourceInitialization() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357127)

<a id="sym-1298530"></a>

## UTexture::InvalidateLastRenderTimeForStreaming

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2083 · prototype

```
void UTexture::InvalidateLastRenderTimeForStreaming()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357129)

<a id="sym-1298531"></a>

## UTexture::GetLastRenderTimeForStreaming

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2084 · prototype

```
float UTexture::GetLastRenderTimeForStreaming() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357128)

<a id="sym-1298532"></a>

## UTexture::ShouldMipLevelsBeForcedResident

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2085 · prototype

```
bool UTexture::ShouldMipLevelsBeForcedResident() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357130)

<a id="sym-1298533"></a>

## UTexture::CancelPendingTextureStreaming

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2092 · prototype

```
void UTexture::CancelPendingTextureStreaming()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357131)

Комментарий исходника

```
Cancels any pending texture streaming actions if possible.
Returns when no more async loading requests are in flight.
```

<a id="sym-1298534"></a>

## UTexture::GetAverageBrightness

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2102 · prototype

```
float UTexture::GetAverageBrightness(bool bIgnoreTrueBlack,bool bUseGrayscale)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357132)

Комментарий исходника

```
Gets the average brightness of the texture (in linear space)

@param	bIgnoreTrueBlack		If true, then pixels w/ 0,0,0 rgb values do not contribute.
@param	bUseGrayscale			If true, use gray scale else use the max color component.

@return	float					The average brightness of the texture
```

<a id="sym-1298535"></a>

## UTexture::GetTextureGroupString

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2105 · prototype

```
const TCHAR * UTexture::GetTextureGroupString(TextureGroup InGroup)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357133)

Комментарий исходника

```
@todo document
```

<a id="sym-1298536"></a>

## UTexture::GetMipGenSettingsString

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2108 · prototype

```
const TCHAR * UTexture::GetMipGenSettingsString(TextureMipGenSettings InEnum)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357134)

Комментарий исходника

```
@todo document
```

<a id="sym-1298537"></a>

## UTexture::GetMipGenSettingsFromString

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2111 · prototype

```
TextureMipGenSettings UTexture::GetMipGenSettingsFromString(const TCHAR * InStr,bool bTextureGroup)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357135)

Комментарий исходника

```
@param	bTextureGroup	true=TexturGroup, false=Texture otherwise
```

<a id="sym-1298538"></a>

## UTexture::ForceUpdateTextureStreaming

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2117 · prototype

```
bool UTexture::ForceUpdateTextureStreaming()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357142)

Комментарий исходника

```
Forces textures to recompute LOD settings and stream as needed.
@returns true if the settings were applied, false if they couldn't be applied immediately.
```

<a id="sym-1298539"></a>

## UTexture::HasHDRSource

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2124 · function

```
bool UTexture::HasHDRSource(int32 LayerIndex=0) const
```

AST · строки 2124–2131

```
2126 Ветка препроцессора — #if WITH_EDITOR
2127   Возвращает FTextureSource::IsHDR(Source.GetFormat(LayerIndex))
2128   Ветка препроцессора — #else
2129     Возвращает false
```

<a id="sym-1298540"></a>

## UTexture::IsNormalMap

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2135 · function

```
bool UTexture::IsNormalMap() const
```

AST · строки 2135–2138

```
2137 Возвращает (CompressionSettings == TC_Normalmap)
```

<a id="sym-1298541"></a>

## UTexture::IsUncompressed

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2141 · function

```
bool UTexture::IsUncompressed() const
```

Возвращает результат UE::TextureDefines::IsUncompressed с аргументами CompressionSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2141–2144

```
2143 Возвращает UE::TextureDefines::IsUncompressed(CompressionSettings)
```

<a id="sym-1298542"></a>

## UTexture::IsCookPlatformTilingDisabled

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2154 · prototype

```
bool UTexture::IsCookPlatformTilingDisabled(const ITargetPlatformSettings * TargetPlatformSettings) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357136)

Комментарий исходника

```
Checks whether this texture should be tiled to a platform-specific format during cook, or whether the bNotOfflineProcessed flag 
should be set to true at runtime because it has not been tiled at cook

@param  TargetPlatformSettings	The platform for which the texture is being cooked and texture group info will be extracted from. 
								If null, this info will be extracted from UDeviceProfileManager::Get().GetActiveProfile(), possibly at runtime
@return true if platform tiling during cook is disabled for this texture
```

<a id="sym-1298543"></a>

## UTexture::IsCookPlatformTilingDisabled

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2159 · prototype

```
bool UTexture::IsCookPlatformTilingDisabled(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357137)

Комментарий исходника

```
Legacy function to support the old API, will call IsCookPlatformTilingDisabled with ITargetPlatformSettings
```

<a id="sym-1298544"></a>

## UTexture::CalcTextureMemorySizeEnum

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2168 · function

```
uint32 UTexture::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

AST · строки 2168–2171

```
2170 Возвращает 0
```

<a id="sym-1298545"></a>

## UTexture::GetLightingGuid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2174 · function

```
const FGuid & UTexture::GetLightingGuid() const
```

Границы Ctags · строки 2174–2177

```
2176 Возвращает LightingGuid
```

<a id="sym-1298546"></a>

## UTexture::SetLightingGuid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2184 · function

```
void UTexture::SetLightingGuid()
```

AST · строки 2184–2191

```
2186 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2187   Записывает в LightingGuid значение BuildLightingGuid()
2188   Ветка препроцессора — #else
2189     Записывает в LightingGuid значение FGuid(0, 0, 0, 0)
```

<a id="sym-1298547"></a>

## UTexture::SetLightingGuid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2193 · function

```
void UTexture::SetLightingGuid(const FGuid & Guid)
```

Выполняет присваивание LightingGuid из Guid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2193–2196

```
2195 Записывает в LightingGuid значение Guid
```

<a id="sym-1298548"></a>

## UTexture::SetDeterministicLightingGuid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2201 · prototype

```
void UTexture::SetDeterministicLightingGuid()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357138)

Комментарий исходника

```
Generates a deterministic GUID for the texture based on the full name of the object.
Used to ensure that assets created during cook can be deterministic
```

<a id="sym-1298549"></a>

## UTexture::BuildLightingGuid

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2208 · prototype

```
FGuid UTexture::BuildLightingGuid()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357139)

Комментарий исходника

```
Creates a Guid for the texture based on the current texture values. Default version returns a new unique Guid.
Some subclasses override this to calculate it from a hash.
```

<a id="sym-1298550"></a>

## UTexture::BuildLightingGuidFromHash

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2210 · prototype

```
FGuid UTexture::BuildLightingGuidFromHash()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357537)

Комментарий исходника

```
Helper for subclasses that want to implement BuildLightingGuid from a deterministic hash of the texture.
```

<a id="sym-1298551"></a>

## UTexture::GetPixelFormatEnum

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2216 · prototype

```
class:UEnum * UTexture::GetPixelFormatEnum()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357140)

Комментарий исходника

```
Retrieves the pixel format enum for enum <-> string conversions.
```

<a id="sym-1298552"></a>

## UTexture::GetStaticMinTextureResidentMipCount

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2219 · function

```
int32 UTexture::GetStaticMinTextureResidentMipCount()
```

AST · строки 2219–2222

```
2221 Возвращает GMinTextureResidentMipCount
```

<a id="sym-1298553"></a>

## UTexture::SetMinTextureResidentMipCount

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2225 · prototype

```
void UTexture::SetMinTextureResidentMipCount(int32 InMinTextureResidentMipCount)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357611)

Комментарий исходника

```
Sets the minimum number of mips that must be resident in memory (cannot be streamed).
```

<a id="sym-1298554"></a>

## UTexture::IsPossibleToStream

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2229 · prototype

```
bool UTexture::IsPossibleToStream() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357147)

Комментарий исходника

```
Do the Texture properties make it a possible candidate for streaming.  Can be called by editor or runtime.
If true, does not mean it will actually be streamed, but if false will definitely not be streamed.
```

<a id="sym-1298555"></a>

## UTexture::IsCandidateForTextureStreamingOnPlatformDuringCook

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2234 · prototype

```
bool UTexture::IsCandidateForTextureStreamingOnPlatformDuringCook(const ITargetPlatform * InTargetPlatform) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357148)

Комментарий исходника

```
Called by ULevel::MarkNoStreamableTexturesPrimitiveComponents when cooking level.
Return false for VT.
```

<a id="sym-1298556"></a>

## UTexture::DownsizeImageUsingTextureSettings

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2241 · prototype

```
bool UTexture::DownsizeImageUsingTextureSettings(const ITargetPlatform * TargetPlatform,FImage & InOutImage,int32 TargetSize,int32 LayerIndex,bool & OutMadeChanges) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357612)

Комментарий исходника

```
Downsize the 2D Image with the build settings for the texture until all dimensions are <= TargetSize.
This downsizes using the mip generation system and so will only cut sizes in half. Return false
if a parameter is invalid. Returns true if the output is <= TargetSize, whether or not downsizing occurred.
```

<a id="sym-1298557"></a>

## UTexture::GetTargetPlatformBuildSettings

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2245 · prototype

```
void UTexture::GetTargetPlatformBuildSettings(const ITargetPlatform * TargetPlatform,TArray<TArray<FTextureBuildSettings>> & OutSettingsPerFormatPerLayer) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357613)

<a id="sym-1298558"></a>

## UTexture::GetMaximumDimensionOfNonVT

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2252 · prototype

```
int32 UTexture::GetMaximumDimensionOfNonVT()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357227)

Комментарий исходника

```
Get the largest allowed dimension of non-VT texture
this is not for the current RHI (which may have a lower limit), this is for a Texture in general
```

<a id="sym-1298559"></a>

## UTexture::TryCancelCachePlatformData

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2271 · prototype

```
bool UTexture::TryCancelCachePlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357603)

Комментарий исходника

```
Try to cancel any async tasks on PlatformData. 
 Returns true if there is no more async tasks pending, false otherwise.
```

<a id="sym-1298560"></a>

## UTexture::NotifyMaterials

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2274 · prototype

```
void UTexture::NotifyMaterials(const ENotifyMaterialsEffectOnShaders EffectOnShaders=ENotifyMaterialsEffectOnShaders::Default)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357247)

Комментарий исходника

```
Notify any loaded material instances that the texture has changed.
```

<a id="sym-1298561"></a>

## UTexture::BeginFinalReleaseResource

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2278 · prototype

```
void UTexture::BeginFinalReleaseResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357115)

<a id="sym-1298562"></a>

## UTexture::GetResourcePostInitState

Source/Runtime/Engine/Classes/Engine/Texture.h, строка 2288 · prototype

```
FStreamableRenderResourceState UTexture::GetResourcePostInitState(const FTexturePlatformData * PlatformData,bool bAllowStreaming,int32 MinRequestMipCount=0,int32 MaxMipCount=0,bool bSkipCanBeLoaded=false) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357150)

Комментарий исходника

```
Calculates the render resource initial state, expected to be used in InitResource() for derived classes implementing streaming.

@param	PlatformData - the asset platform data.
@param	bAllowStreaming - where streaming is allowed, might still be disabled based on asset settings.
@param	MaxMipCount - optional limitation on the max mip count.
@return  The state to be passed to FStreamableTextureResource.
```

<a id="sym-1298563"></a>

## UTexture2D::GetImportedSize

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 40 · prototype

```
FIntPoint UTexture2D::GetImportedSize() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357299)

<a id="sym-1298564"></a>

## UTexture2D::SetPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 83 · prototype

```
void UTexture2D::SetPlatformData(FTexturePlatformData * PlatformData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357281)

Комментарий исходника

```
Set the derived data for this texture on this platform.
```

<a id="sym-1298565"></a>

## UTexture2D::GetPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 85 · prototype

```
FTexturePlatformData * UTexture2D::GetPlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357283)

Комментарий исходника

```
Get the derived data for this texture on this platform.
```

<a id="sym-1298566"></a>

## UTexture2D::GetPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 87 · prototype

```
const FTexturePlatformData * UTexture2D::GetPlatformData() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357282)

Комментарий исходника

```
Get the const derived data for this texture on this platform.
```

<a id="sym-1298567"></a>

## UTexture2D::GetAllMipProvider

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 89 · function

```
UTextureAllMipDataProviderFactory * UTexture2D::GetAllMipProvider() const
```

AST · строки 89–92

```
91 Возвращает const_cast<UTexture2D*>(this)->GetAssetUserData<UTextureAllMipDataProviderFactory>()
```

<a id="sym-1298568"></a>

## UTexture2D::Serialize

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 110 · prototype

```
void UTexture2D::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357292)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1298569"></a>

## UTexture2D::PostLinkerChange

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 112 · prototype

```
void UTexture2D::PostLinkerChange()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357307)

<a id="sym-1298570"></a>

## UTexture2D::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 113 · prototype

```
void UTexture2D::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357296)

<a id="sym-1298571"></a>

## UTexture2D::IsDefaultTexture

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 114 · prototype

```
bool UTexture2D::IsDefaultTexture() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357294)

<a id="sym-1298572"></a>

## UTexture2D::BeginDestroy

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 116 · prototype

```
void UTexture2D::BeginDestroy()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357308)

<a id="sym-1298573"></a>

## UTexture2D::IsReadyForAsyncPostLoad

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 117 · prototype

```
bool UTexture2D::IsReadyForAsyncPostLoad() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357298)

<a id="sym-1298574"></a>

## UTexture2D::PostLoad

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 118 · prototype

```
void UTexture2D::PostLoad()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357300)

<a id="sym-1298575"></a>

## UTexture2D::PreSave

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 119 · prototype

```
void UTexture2D::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357301)

<a id="sym-1298576"></a>

## UTexture2D::OnCookEvent

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 121 · prototype

```
void UTexture2D::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357302)

<a id="sym-1298577"></a>

## UTexture2D::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 123 · prototype

```
void UTexture2D::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357304)

<a id="sym-1298578"></a>

## UTexture2D::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 125 · prototype

```
void UTexture2D::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357303)

<a id="sym-1298579"></a>

## UTexture2D::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 127 · prototype

```
void UTexture2D::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357305)

<a id="sym-1298580"></a>

## UTexture2D::GetDesc

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 129 · prototype

```
FString UTexture2D::GetDesc()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357309)

<a id="sym-1298581"></a>

## UTexture2D::GetTextureClass

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 133 · function

```
ETextureClass UTexture2D::GetTextureClass() const
```

AST · строки 133–133

```
133 Возвращает ETextureClass::TwoD
```

<a id="sym-1298582"></a>

## UTexture2D::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 134 · function

```
float UTexture2D::GetSurfaceWidth() const
```

AST · строки 134–134

```
134 Возвращает static_cast<float>(GetSizeX())
```

<a id="sym-1298583"></a>

## UTexture2D::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 135 · function

```
float UTexture2D::GetSurfaceHeight() const
```

AST · строки 135–135

```
135 Возвращает static_cast<float>(GetSizeY())
```

<a id="sym-1298584"></a>

## UTexture2D::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 136 · function

```
float UTexture2D::GetSurfaceDepth() const
```

AST · строки 136–136

```
136 Возвращает 0.0f
```

<a id="sym-1298585"></a>

## UTexture2D::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 137 · function

```
uint32 UTexture2D::GetSurfaceArraySize() const
```

AST · строки 137–137

```
137 Возвращает 0
```

<a id="sym-1298586"></a>

## UTexture2D::GetTextureAddressX

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 138 · function

```
TextureAddress UTexture2D::GetTextureAddressX() const
```

AST · строки 138–138

```
138 Возвращает AddressX
```

<a id="sym-1298587"></a>

## UTexture2D::GetTextureAddressY

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 139 · function

```
TextureAddress UTexture2D::GetTextureAddressY() const
```

AST · строки 139–139

```
139 Возвращает AddressY
```

<a id="sym-1298588"></a>

## UTexture2D::CreateResource

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 140 · prototype

```
FTextureResource * UTexture2D::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357316)

<a id="sym-1298589"></a>

## UTexture2D::GetMaterialType

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 141 · prototype

```
EMaterialValueType UTexture2D::GetMaterialType() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357317)

<a id="sym-1298590"></a>

## UTexture2D::UpdateResourceWithParams

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 142 · prototype

```
void UTexture2D::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357306)

<a id="sym-1298591"></a>

## UTexture2D::GetAverageBrightness

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 143 · prototype

```
float UTexture2D::GetAverageBrightness(bool bIgnoreTrueBlack,bool bUseGrayscale)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357297)

<a id="sym-1298592"></a>

## UTexture2D::GetRunningPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 144 · prototype

```
FTexturePlatformData ** UTexture2D::GetRunningPlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357280)

<a id="sym-1298593"></a>

## UTexture2D::GetCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 146 · function

```
TMap<FString,FTexturePlatformData * > * UTexture2D::GetCookedPlatformData()
```

Применяет унарный оператор & к CookedPlatformData и возвращает результат.

AST · строки 146–146

```
146 Возвращает &CookedPlatformData
```

<a id="sym-1298594"></a>

## UTexture2D::CalcCumulativeLODSize

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 151 · function

```
int32 UTexture2D::CalcCumulativeLODSize(int32 NumLODs) const
```

Возвращает результат CalcTextureMemorySize с аргументами NumLODs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает CalcTextureMemorySize(NumLODs)
```

<a id="sym-1298595"></a>

## UTexture2D::GetNumResidentMips

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 152 · prototype

```
int32 UTexture2D::GetNumResidentMips() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357293)

<a id="sym-1298596"></a>

## UTexture2D::StreamOut

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 153 · prototype

```
bool UTexture2D::StreamOut(int32 NewMipCount)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357358)

<a id="sym-1298597"></a>

## UTexture2D::StreamIn

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 154 · prototype

```
bool UTexture2D::StreamIn(int32 NewMipCount,bool bHighPrio)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357356)

<a id="sym-1298598"></a>

## UTexture2D::GetSizeX

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 158 · prototype

```
int32 UTexture2D::GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357284)

Комментарий исходника

```
Trivial accessors.
```

<a id="sym-1298599"></a>

## UTexture2D::GetSizeY

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 159 · prototype

```
int32 UTexture2D::GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357285)

<a id="sym-1298600"></a>

## UTexture2D::GetNumMips

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 160 · prototype

```
int32 UTexture2D::GetNumMips() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357286)

<a id="sym-1298601"></a>

## UTexture2D::GetPixelFormat

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 161 · prototype

```
EPixelFormat UTexture2D::GetPixelFormat(uint32 LayerIndex=0u) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357287)

<a id="sym-1298602"></a>

## UTexture2D::GetMipTailBaseIndex

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 162 · prototype

```
int32 UTexture2D::GetMipTailBaseIndex() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357288)

<a id="sym-1298603"></a>

## UTexture2D::GetPlatformMips

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 163 · prototype

```
const TIndirectArray<FTexture2DMipMap> & UTexture2D::GetPlatformMips() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357289)

<a id="sym-1298604"></a>

## UTexture2D::GetExtData

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 164 · prototype

```
int32 UTexture2D::GetExtData() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357290)

<a id="sym-1298605"></a>

## UTexture2D::GetNumMipsAllowed

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 180 · prototype

```
int32 UTexture2D::GetNumMipsAllowed(bool bIgnoreMinResidency) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357311)

Комментарий исходника

```
Calculates the maximum number of mips that will be in this texture after cooking
  (eg. after the "drop mip" lod bias is applied).
This function is not correct and should not be used. 

The cinematic mips will be considered as loadable, streaming enabled or not.
Note that in the cooking process, mips smaller than the min residency count
can be stripped out by the cooker.

@param bIgnoreMinResidency - Whether to ignore min residency limitations.
@return The maximum allowed number mips for this texture.
```

<a id="sym-1298606"></a>

## UTexture2D::GetMinTextureResidentMipCount

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 186 · function

```
int32 UTexture2D::GetMinTextureResidentMipCount() const
```

AST · строки 186–189

```
188 Возвращает FMath::Max(GMinTextureResidentMipCount, GetPlatformData() ? (int32)GetPlatformData()->GetNumMipsInTail() : 0)
```

<a id="sym-1298607"></a>

## UTexture2D::GetMipData

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 206 · prototype

```
void UTexture2D::GetMipData(int32 FirstMipToLoad,void ** OutMipData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357590)

Комментарий исходника

```
Get the PlatformData mip data starting with the specified mip index.

@param FirstMipToLoad - The first mip index to cache.
@param OutMipData -	Must point to an array of pointers with at least
					Mips.Num() - FirstMipToLoad + 1 entries. Upon
					return those pointers will contain mip data.

prefer TryLoadMipsWithSizes

todo: deprecate this API when possible
this API is also duplicated in Texture2DArray and TextureCube
unify and fix them all
also don't use "GetMipData" as that is the name used for TextureSource
```

<a id="sym-1298608"></a>

## UTexture2D::GetInitialMipData

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 223 · prototype

```
bool UTexture2D::GetInitialMipData(int32 InFirstMipToLoad,TArrayView<void * > OutMipData,TArrayView<int64> OutMipSize)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357591)

Комментарий исходника

```
Retrieve initial texel data for mips, starting from FirstMipToLoad, up to the last mip in the texture.
   This function will only return mips that are currently loaded, or available via derived data.
   THIS FUNCTION WILL FAIL if you include in the requested range a streaming mip that is NOT currently loaded.
   Also note that ALL mip bulk data buffers are discarded (either returned or freed).
   So... in short, this function should only ever be called once.

@param FirstMipToLoad - The first mip index to load.
@param OutMipData -	A pre-allocated array of pointers, that correspond to [FirstMipToLoad, .... LastMip]
					Upon successful return, each of those pointers will point to allocated memory containing the corresponding mip's data.
					Caller takes responsibility to free that memory.
@param OutMipSize -  A pre-allocated array of int64, that should be the same size as OutMipData (or zero size if caller does not require the sizes to be returned)
					Upon successful return, each element contains the size of the corresponding mip's data buffer.
@returns true if the requested mip data has been successfully returned.
```

<a id="sym-1298609"></a>

## UTexture2D::CalcTextureMemorySize

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 231 · prototype

```
int32 UTexture2D::CalcTextureMemorySize(int32 MipCount) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357310)

Комментарий исходника

```
Calculates the size of this texture in bytes if it had MipCount miplevels streamed in.

@param	MipCount	Number of mips to calculate size for, counting from the smallest 1x1 mip-level and up.
@return	Size of MipCount mips in bytes
```

<a id="sym-1298610"></a>

## UTexture2D::CalcTextureMemorySizeEnum

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 239 · prototype

```
uint32 UTexture2D::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357312)

Комментарий исходника

```
Calculates the size of this texture if it had MipCount miplevels streamed in.

@param	Enum	Which mips to calculate size for.
@return	Total size of all specified mips, in bytes
```

<a id="sym-1298611"></a>

## UTexture2D::GetSourceArtCRC

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 248 · prototype

```
bool UTexture2D::GetSourceArtCRC(uint32 & OutSourceCRC)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357313)

Комментарий исходника

```
Get the CRC of the source art pixels.

@param	[out]	OutSourceCRC		The CRC value of the source art pixels.

@return			bool				true if successful, false if failed (or no source art)
```

<a id="sym-1298612"></a>

## UTexture2D::HasSameSourceArt

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 257 · prototype

```
bool UTexture2D::HasSameSourceArt(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357314)

Комментарий исходника

```
See if the source art of the two textures matches...

@param		InTexture		The texture to compare it to

@return		bool			true if they matche, false if not
```

<a id="sym-1298613"></a>

## UTexture2D::HasAlphaChannel

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 262 · prototype

```
bool UTexture2D::HasAlphaChannel() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357315)

Комментарий исходника

```
Returns true if the runtime texture has an alpha channel that is not completely white.
```

<a id="sym-1298614"></a>

## UTexture2D::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 269 · prototype

```
void UTexture2D::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357318)

Комментарий исходника

```
Returns the size of the object/ resource for display to artists/ LDs in the Editor.

@return size of resource as to be displayed to artists/ LDs in the Editor.
```

<a id="sym-1298615"></a>

## UTexture2D::GetGlobalMipMapLODBias

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 274 · prototype

```
float UTexture2D::GetGlobalMipMapLODBias()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357330)

Комментарий исходника

```
Returns the global mip map bias applied as an offset for 2d textures.
```

<a id="sym-1298616"></a>

## UTexture2D::GetResourceMemSettings

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 286 · prototype

```
bool UTexture2D::GetResourceMemSettings(int32 FirstMipIdx,int32 & OutSizeX,int32 & OutSizeY,int32 & OutNumMips,uint32 & OutTexCreateFlags)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357291)

Комментарий исходника

```
Calculates and returns the corresponding ResourceMem parameters for this texture.

@param FirstMipIdx		Index of the largest mip-level stored within a seekfree (level) package
@param OutSizeX			[out] Width of the stored largest mip-level
@param OutSizeY			[out] Height of the stored largest mip-level
@param OutNumMips		[out] Number of stored mips
@param OutTexCreateFlags	[out] ETextureCreateFlags bit flags
@return					true if the texture should use a ResourceMem. If false, none of the out parameters will be filled in.
```

<a id="sym-1298617"></a>

## UTexture2D::__anon5788e9dc0102

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 298 · function

```
UTexture2D::__anon5788e9dc0102(uint8*, const FUpdateTextureRegion2D*)
```

Лямбда AST · строки 298–298

```
298 Захват лямбды — []
298 Пустое тело функции.
```

<a id="sym-1298618"></a>

## UTexture2D::UpdateTextureRegions

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 298 · prototype

```
void UTexture2D::UpdateTextureRegions(int32 MipIndex,uint32 NumRegions,const FUpdateTextureRegion2D * Regions,uint32 SrcPitch,uint32 SrcBpp,uint8 * SrcData,TFunction<void (uint8 * SrcData,const FUpdateTextureRegion2D * Regions)> DataCleanupFunc=[](uint8 *,const FUpdateTextureRegion2D *){})
```

[Разбор связанной реализации](symbols-1358.md#sym-1357326)

Комментарий исходника

```
Asynchronously update a set of regions of a texture with new data.
@param MipIndex - the mip number to update
@param NumRegions - number of regions to update
@param Regions - regions to update
@param SrcPitch - the pitch of the source data in bytes
@param SrcBpp - the size one pixel data in bytes
@param SrcData - the source data
@param DataCleanupFunc - a function that will be called to clean up the SrcData and Regions after the update.
```

<a id="sym-1298619"></a>

## UTexture2D::TemporarilyDisableStreaming

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 305 · prototype

```
void UTexture2D::TemporarilyDisableStreaming()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357329)

Комментарий исходника

```
Temporarily disable streaming so we update subregions of this texture without streaming clobbering it.
```

<a id="sym-1298620"></a>

## UTexture2D::PostEditUndo

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 309 · prototype

```
void UTexture2D::PostEditUndo()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357295)

Комментарий исходника

```
Called after an editor or undo operation is formed on texture
```

<a id="sym-1298621"></a>

## UTexture2D::GetCPUCopyTexture

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 329 · prototype

```
UTexture2D * UTexture2D::GetCPUCopyTexture()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357322)

Комментарий исходника

```
Creates and returns a 2d texture that holds the CPU copy. This is just so that we have something to show
in the editor for the cpu texture and should never be used at runtime or for game data. This function
stalls while the texture is encoding due to GetPlatformData, and will return nullptr if the texture
is not cpu accessible.

For game code access to the cpu copy image, use GetCPUCopy().
```

<a id="sym-1298622"></a>

## UTexture2D::AreDownscalePropertiesEditable

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 335 · function

```
bool UTexture2D::AreDownscalePropertiesEditable() const
```

AST · строки 335–335

```
335 Возвращает MipGenSettings == TMGS_NoMipmaps || MipGenSettings == TMGS_FromTextureGroup
```

<a id="sym-1298623"></a>

## UTexture2D::CreateTransient

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 342 · prototype

```
class:UTexture2D * UTexture2D::CreateTransient(int32 InSizeX,int32 InSizeY,EPixelFormat InFormat=PF_B8G8R8A8,const FName InName=NAME_None,TConstArrayView64<uint8> InImageData=TConstArrayView64<uint8> ())
```

[Разбор связанной реализации](symbols-1358.md#sym-1357320)

Комментарий исходника

```
creates and initializes a new Texture2D with the requested settings. The texture will have 1 mip level of the given size, optionally filled with the provided data.
```

<a id="sym-1298624"></a>

## UTexture2D::CreateTransientFromImage

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 345 · prototype

```
class:UTexture2D * UTexture2D::CreateTransientFromImage(const FImage * InImage,const FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357319)

Комментарий исходника

```
creates a new texture2d from the first slice of the given image. If the image format isn't supported a texture isn't created.
```

<a id="sym-1298625"></a>

## UTexture2D::GetCPUCopy

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 351 · prototype

```
FSharedImageConstRef UTexture2D::GetCPUCopy() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357323)

Комментарий исходника

```
If the texture has a cpu accessible copy, this returns that copy. It will wait for encoding in the editor,
but otherwise may return an invalid reference if the texture is not ready or doesn't have a cpu copy.
```

<a id="sym-1298626"></a>

## UTexture2D::Blueprint_GetCPUCopy

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 354 · prototype

```
FSharedImageConstRefBlueprint UTexture2D::Blueprint_GetCPUCopy() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357324)

<a id="sym-1298627"></a>

## UTexture2D::Blueprint_GetSizeX

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 361 · prototype

```
int32 UTexture2D::Blueprint_GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357321)

Комментарий исходника

```
Gets the X size of the texture, in pixels
```

<a id="sym-1298628"></a>

## UTexture2D::Blueprint_GetSizeY

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 367 · prototype

```
int32 UTexture2D::Blueprint_GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357325)

Комментарий исходника

```
Gets the Y size of the texture, in pixels
```

<a id="sym-1298629"></a>

## UTexture2D::RefreshSamplerStates

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 373 · prototype

```
void UTexture2D::RefreshSamplerStates()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357331)

Комментарий исходника

```
Update the offset for mip map lod bias.
This is added to any existing mip bias values.
```

<a id="sym-1298630"></a>

## UTexture2D::IsCurrentlyVirtualTextured

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 381 · prototype

```
bool UTexture2D::IsCurrentlyVirtualTextured() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357333)

Комментарий исходника

```
Returns if the texture is actually being rendered using virtual texturing right now.
Unlike the 'VirtualTextureStreaming' property which reflects the user's desired state
this reflects the actual current state on the renderer depending on the platform, VT
data being built, project settings, ....
```

<a id="sym-1298631"></a>

## UTexture2D::IsVirtualTexturedWithContinuousUpdate

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 386 · function

```
bool UTexture2D::IsVirtualTexturedWithContinuousUpdate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 386–386

```
386 Возвращает false
```

<a id="sym-1298632"></a>

## UTexture2D::IsVirtualTexturedWithSinglePhysicalSpace

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 392 · function

```
bool UTexture2D::IsVirtualTexturedWithSinglePhysicalSpace() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 392–392

```
392 Возвращает false
```

<a id="sym-1298633"></a>

## UTexture2D::IsVirtualTexturedWithSinglePhysicalPool

Source/Runtime/Engine/Classes/Engine/Texture2D.h, строка 399 · function

```
bool UTexture2D::IsVirtualTexturedWithSinglePhysicalPool() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 399–399

```
399 Возвращает false
```

<a id="sym-1298634"></a>

## UTexture2DArray::CreateTransient

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 52 · function

```
UTexture2DArray * UTexture2DArray::CreateTransient(int32 InSizeX,int32 InSizeY,int32 InArraySize,EPixelFormat InFormat,const FName InName)
```

AST · строки 52–86

```
54 Объявляет — UTexture2DArray* NewTexture = nullptr;
55 Если (InSizeX > 0 && InSizeY > 0 && InArraySize > 0 && (InSizeX % GPixelFormats[InFormat].BlockSizeX) == 0 && (InSizeY % GPixelFormats[InFormat].BlockSizeY) == 0)
59   Записывает в NewTexture значение NewObject<UTexture2DArray>( GetTransientPackage(), InName, RF_Transient )
65   Вызывает NewTexture->SetPlatformData(new FTexturePlatformData())
66   Записывает в NewTexture->GetPlatformData()->SizeX значение InSizeX
67   Записывает в NewTexture->GetPlatformData()->SizeY значение InSizeY
68   Вызывает NewTexture->GetPlatformData()->SetNumSlices(InArraySize)
69   Записывает в NewTexture->GetPlatformData()->PixelFormat значение InFormat
70   Записывает в NewTexture->bNotOfflineProcessed значение true
73   Объявляет — int32 NumBlocksX = InSizeX / GPixelFormats[InFormat].BlockSizeX;
74   Объявляет — int32 NumBlocksY = InSizeY / GPixelFormats[InFormat].BlockSizeY;
75   Объявляет — FTexture2DMipMap* Mip = new FTexture2DMipMap(InSizeX, InSizeY, InArraySize);
76   Вызывает NewTexture->GetPlatformData()->Mips.Add(Mip)
77   Вызывает Mip->BulkData.Lock(LOCK_READ_WRITE)
78   Вызывает Mip->BulkData.Realloc((int64)GPixelFormats[InFormat].BlockBytes * NumBlocksX * NumBlocksY * InArraySize)
79   Вызывает Mip->BulkData.Unlock()
81 Иначе
83   Вызывает UE_LOGF(LogTexture, Warning, "Invalid parameters specified for UTexture2DArray::CreateTransient()")
85 Возвращает NewTexture
```

<a id="sym-1298635"></a>

## GetDefaultTexture2DArray

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 91 · function

```
UTexture2DArray * GetDefaultTexture2DArray(const UTexture2DArray * Texture)
```

AST · строки 91–99

```
93 Объявляет — static TStrongObjectPtr<UTexture2DArray> CheckerboardTexture;
94 Если (!CheckerboardTexture.IsValid())
96   Вызывает CheckerboardTexture.Reset(FImageUtils::CreateCheckerboardTexture2DArray(FColor(200, 200, 200, 128), FColor(128, 128, 128, 128)))
98 Возвращает CheckerboardTexture.Get()
```

<a id="sym-1298636"></a>

## UTexture2DArray::UTexture2DArray

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 101 · function

```
UTexture2DArray::UTexture2DArray(const FObjectInitializer & ObjectInitializer)
```

AST · строки 101–109

```
102 Инициализирует — : Super(ObjectInitializer) , PrivatePlatformData(nullptr)
105 Ветка препроцессора — #if WITH_EDITORONLY_DATA
106   Записывает в SRGB значение true
107   Записывает в MipGenSettings значение TMGS_NoMipmaps
```

<a id="sym-1298637"></a>

## UTexture2DArray::GetRunningPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 111 · function

```
FTexturePlatformData ** UTexture2DArray::GetRunningPlatformData()
```

Применяет унарный оператор & к PrivatePlatformData и возвращает результат.

AST · строки 111–115

```
114 Возвращает &PrivatePlatformData
```

<a id="sym-1298638"></a>

## UTexture2DArray::SetPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 117 · function

```
void UTexture2DArray::SetPlatformData(FTexturePlatformData * InPlatformData)
```

AST · строки 117–126

```
119 Если (PrivatePlatformData)
121   Вызывает ReleaseResource()
122   Операция — delete PrivatePlatformData
125 Записывает в PrivatePlatformData значение InPlatformData
```

<a id="sym-1298639"></a>

## UTexture2DArray::GetPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 131 · function

```
const FTexturePlatformData * UTexture2DArray::GetPlatformData() const
```

AST · строки 131–149

```
133 Ветка препроцессора — #if WITH_EDITOR
134   Если (PrivatePlatformData && !PrivatePlatformData->IsAsyncWorkComplete())
136     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UTexture2DArray::GetPlatformDataStall)
137     Вызывает UE_LOGF(LogTexture, Log, "Call to GetPlatformData() is forcing a wait on data that is not yet ready.")
139     Объявляет — FText Msg = FText::Format(LOCTEXT("WaitOnTextureCompilation", "Waiting on texture compilation {0} ..."), FText::FromString(GetName()));
140     Объявляет — FScopedSlowTask Progress(1.f, Msg, true);
141     Вызывает Progress.MakeDialog(true)
142     Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
143     Вызывает PrivatePlatformData->FinishCache()
144     Вызывает AsyncCompilationHelpers::SaveStallStack(FPlatformTime::Cycles64() - StartTime)
148 Возвращает PrivatePlatformData
```

<a id="sym-1298640"></a>

## UTexture2DArray::GetPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 151 · function

```
FTexturePlatformData * UTexture2DArray::GetPlatformData()
```

AST · строки 151–156

```
154 Объявляет — const UTexture2DArray* ConstThis = this;
155 Возвращает const_cast<FTexturePlatformData*>(ConstThis->GetPlatformData())
```

<a id="sym-1298641"></a>

## UTexture2DArray::CreateResource

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 158 · function

```
FTextureResource * UTexture2DArray::CreateResource()
```

AST с фрагментами · строки 158–199

```
160 Ветка препроцессора — #if WITH_EDITOR
161   Если (PrivatePlatformData)
163     Если (PrivatePlatformData->IsAsyncWorkComplete())
167       Вызывает PrivatePlatformData->FinishCache()
169     Иначе
171       Вызывает FTextureCompilingManager::Get().AddTextures({ this })
172       Вызывает UnlinkStreaming()
173       Возвращает new FTexture2DArrayResource(this, (const FTexture2DArrayResource*)GetDefaultTexture2DArray(this)->GetResource())
178 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[GetPixelFormat()];
179 Если (GetNumMips() > 0 && FormatInfo.Supported)
181   Возвращает new FTexture2DArrayResource(this, GetResourcePostInitState(GetPlatformData(), GSupportsTexture2DArrayStreaming))
183 Ветка препроцессора — #if WITH_EDITORONLY_DATA
184   Объявляет — else if (!SourceTextures.Num())
187   Возвращает nullptr
190 Объявляет — else if (GetNumMips() == 0)
192 Вызывает UE_LOGF(LogTexture, Warning, "%ls contains no miplevels! Please delete.", *GetFullName())
194 Объявляет — else if (!FormatInfo.Supported)
196 Вызывает UE_LOGF(LogTexture, Warning, "%ls cannot be created, rhi does not support format %ls.", *GetFullName(), FormatInfo.Name)
198 Возвращает nullptr
```

<a id="sym-1298642"></a>

## UTexture2DArray::UpdateResourceWithParams

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 201 · function

```
void UTexture2DArray::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

AST · строки 201–220

```
203 Ветка препроцессора — #if WITH_EDITOR
204   Объявляет — bool bAsyncFlags = false;
206   Если (!EnumHasAnyFlags(InFlags, EUpdateResourceFlags::Synchronous) && FTextureCompilingManager::Get().IsAsyncCompilationAllowed(this))
209     Записывает в bAsyncFlags значение true
212   Вызывает CachePlatformData(bAsyncFlags, bAsyncFlags, bAsyncFlags, nullptr, EnumHasAnyFlags(InFlags, EUpdateResourceFlags::ForceRebuild))
215 Ветка препроцессора — #if WITH_EDITORONLY_DATA
216   Записывает в bSourceGeneratedFromSourceTexturesArray значение !Source.GetNumSlices() || SourceTextures.Num()
219 Вызывает Super::UpdateResourceWithParams(InFlags)
```

<a id="sym-1298643"></a>

## UTexture2DArray::CalcTextureMemorySize

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 222 · function

```
uint32 UTexture2DArray::CalcTextureMemorySize(int32 MipCount) const
```

AST · строки 222–256

```
224 Ветка препроцессора — #if WITH_EDITOR
225   Если (IsDefaultTexture())
227     Возвращает GetDefaultTexture2DArray(this)->CalcTextureMemorySize(MipCount)
231 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[GetPixelFormat()];
233 Объявляет — uint32 Size = 0;
234 Если (FormatInfo.Supported && GetPlatformData())
236   Объявляет — const EPixelFormat Format = GetPixelFormat();
237   Если (Format != PF_Unknown)
239     Объявляет — const ETextureCreateFlags Flags = (SRGB ? TexCreate_SRGB : TexCreate_None) | (bNotOfflineProcessed ? TexCreate_None : TexCreate_OfflineProcessed) | (bNoTiling ? TexCreate_NoTiling : TexCreate_None);
240     Объявляет — const int32 NumMips = GetNumMips();
241     Объявляет — const int32 FirstMip = FMath::Max(0, NumMips - MipCount);
244     Объявляет — const FIntPoint MipExtents = CalcMipMapExtent(GetSizeX(), GetSizeY(), Format, FirstMip);
246     Объявляет — const FRHITextureDesc Desc = FRHITextureCreateDesc::Create2DArray(TEXT("Temp"), MipExtents, GetArraySize(), Format) .SetNumMips(FMath::Max(1, MipCount)) .SetFlags(Flags) .SetExtData(GetPlatformData()->GetExtData());
252     Записывает в Size значение RHICalcTexturePlatformSize(Desc).Size
255 Возвращает Size
```

<a id="sym-1298644"></a>

## UTexture2DArray::CalcTextureMemorySizeEnum

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 258 · function

```
uint32 UTexture2DArray::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

AST · строки 258–270

```
260 Если (Enum == TMC_ResidentMips)
262   Возвращает CalcTextureMemorySize(GetNumResidentMips())
264 Иначе
264   Если (Enum == TMC_AllMipsBiased)
266     Возвращает CalcTextureMemorySize(GetNumMips() - GetCachedLODBias())
269 Возвращает CalcTextureMemorySize(GetNumMips())
```

<a id="sym-1298645"></a>

## UTexture2DArray::GetSizeX

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 277 · function

```
int32 UTexture2DArray::GetSizeX() const
```

AST · строки 277–290

```
279 Если (PrivatePlatformData)
281   Ветка препроцессора — #if WITH_EDITOR
282     Если (IsDefaultTexture())
284       Возвращает GetDefaultTexture2DArray(this)->GetSizeX()
287   Возвращает PrivatePlatformData->SizeX
289 Возвращает 0
```

<a id="sym-1298646"></a>

## UTexture2DArray::GetSizeY

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 292 · function

```
int32 UTexture2DArray::GetSizeY() const
```

AST · строки 292–305

```
294 Если (PrivatePlatformData)
296   Ветка препроцессора — #if WITH_EDITOR
297     Если (IsDefaultTexture())
299       Возвращает GetDefaultTexture2DArray(this)->GetSizeY()
302   Возвращает PrivatePlatformData->SizeY
304 Возвращает 0
```

<a id="sym-1298647"></a>

## UTexture2DArray::GetArraySize

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 307 · function

```
int32 UTexture2DArray::GetArraySize() const
```

AST · строки 307–320

```
309 Если (PrivatePlatformData)
311   Ветка препроцессора — #if WITH_EDITOR
312     Если (IsDefaultTexture())
314       Возвращает GetDefaultTexture2DArray(this)->GetArraySize()
317   Возвращает PrivatePlatformData->GetNumSlices()
319 Возвращает 0
```

<a id="sym-1298648"></a>

## UTexture2DArray::GetNumMips

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 322 · function

```
int32 UTexture2DArray::GetNumMips() const
```

AST · строки 322–335

```
324 Если (PrivatePlatformData)
326   Ветка препроцессора — #if WITH_EDITOR
327     Если (IsDefaultTexture())
329       Возвращает GetDefaultTexture2DArray(this)->GetNumMips()
332   Возвращает PrivatePlatformData->Mips.Num()
334 Возвращает 0
```

<a id="sym-1298649"></a>

## UTexture2DArray::GetPixelFormat

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 337 · function

```
EPixelFormat UTexture2DArray::GetPixelFormat() const
```

AST · строки 337–350

```
339 Если (PrivatePlatformData)
341   Ветка препроцессора — #if WITH_EDITOR
342     Если (IsDefaultTexture())
344       Возвращает GetDefaultTexture2DArray(this)->GetPixelFormat()
347   Возвращает PrivatePlatformData->PixelFormat
349 Возвращает PF_Unknown
```

<a id="sym-1298650"></a>

## UTexture2DArray::CheckArrayTexturesCompatibility

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 354 · function

```
bool UTexture2DArray::CheckArrayTexturesCompatibility()
```

AST · строки 354–365

```
356 Перебор — for (UTexture2D* SourceTexture : SourceTextures)
358   Если (!SourceTexture || !SourceTexture->Source.IsValid())
361     Возвращает false
364 Возвращает true
```

<a id="sym-1298651"></a>

## UTexture2DArray::UpdateSourceFromSourceTextures

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 368 · function

```
bool UTexture2DArray::UpdateSourceFromSourceTextures(bool bCreatingNewTexture)
```

AST · строки 368–499

```
370 Если (!CheckArrayTexturesCompatibility())
372   Возвращает false
375 Если (SourceTextures.Num() > 0)
377   Вызывает Modify()
379   Объявляет — int32 SizeX = SourceTextures[0]->Source.GetSizeX();
380   Объявляет — int32 SizeY = SourceTextures[0]->Source.GetSizeY();
381   Объявляет — ETextureSourceFormat Format = SourceTextures[0]->Source.Format;
382   Объявляет — bool bSRGB = SourceTextures[0]->Source.GetGammaSpace(0) == EGammaSpace::sRGB;
384   Объявляет — bool bMismatchedSize = false;
385   Объявляет — bool bMismatchedAspectRatio = false;
386   Объявляет — bool bMismatchedFormats = false;
387   Объявляет — bool bMismatchedGammaSpace = false;
389   Цикл — for (int32 SourceTextureIndex = 1; SourceTextureIndex < SourceTextures.Num(); ++SourceTextureIndex)
391     Если (SourceTextures[SourceTextureIndex]->Source.GetSizeX() != SizeX || SourceTextures[SourceTextureIndex]->Source.GetSizeY() != SizeY)
393       Записывает в bMismatchedSize значение true
394       Если (SourceTextures[SourceTextureIndex]->Source.GetSizeX() * SizeY != SourceTextures[SourceTextureIndex]->Source.GetSizeY() * SizeX)
396         Записывает в bMismatchedAspectRatio значение true
399       Записывает в SizeX значение FMath::Max(SizeX, SourceTextures[SourceTextureIndex]->Source.GetSizeX())
400       Записывает в SizeY значение FMath::Max(SizeY, SourceTextures[SourceTextureIndex]->Source.GetSizeY())
403     Если ((SourceTextures[SourceTextureIndex]->Source.GetGammaSpace(0) == EGammaSpace::sRGB) != bSRGB)
405       Записывает в bMismatchedGammaSpace значение true
406       Записывает в bSRGB значение false
407       Записывает в Format значение TSF_RGBA32F
410     Если (Format != SourceTextures[SourceTextureIndex]->Source.Format)
412       Записывает в bMismatchedFormats значение true
413       Записывает в Format значение FImageCoreUtils::GetCommonSourceFormat(Format, SourceTextures[SourceTextureIndex]->Source.Format)
417   Если (bMismatchedSize)
419     Вызывает UE_LOGF(LogTexture, Log, "Mismatched sizes of the source textures, resizing all the array elements to %dx%d%ls ...", SizeX, SizeY, bMismatchedAspectRatio ? TEXT(" (this will also affect aspect ratio of some source textures)") : TEXT(""))
423   Если (bMismatchedGammaSpace)
425     Вызывает UE_LOGF(LogTexture, Log, "Mismatched source gamma spaces, converting all to RGBA32F/Linear ...")
427   Иначе
427     Если (bMismatchedFormats)
429       Вызывает UE_LOGF(LogTexture, Log, "Mismatched source pixel formats, converting all to %ls/%ls ...", ERawImageFormat::GetName(FImageCoreUtils::ConvertToRawImageFormat(Format)), bSRGB ? TEXT("sRGB") : TEXT("Linear"))
433   Объявляет — int32 FormatDataSize = FTextureSource::GetBytesPerPixel(Format);
434   Объявляет — uint32 ArraySize = SourceTextures.Num();
437   Если (bCreatingNewTexture)
439     Записывает в CompressionSettings значение SourceTextures[0]->CompressionSettings
440     Записывает в MipGenSettings значение TMGS_NoMipmaps
441     Записывает в PowerOfTwoMode значение ETexturePowerOfTwoSetting::None
442     Записывает в LODGroup значение SourceTextures[0]->LODGroup
443     Записывает в NeverStream значение true
446   Записывает в SRGB значение bSRGB
450   Вызывает Source.Init(SizeX, SizeY, ArraySize, 1, Format)
452   Объявляет — uint8* DestMipData = Source.LockMip(0);
453   Объявляет — int64 MipSizeBytes = Source.CalcMipSize(0) / ArraySize;
455   Цикл — for (int32 SourceTexIndex = 0; SourceTexIndex < SourceTextures.Num(); ++SourceTexIndex)
457     Объявляет — FTextureSource& TextureSource = SourceTextures[SourceTexIndex]->Source;
458     Объявляет — void* DestSliceData = DestMipData + MipSizeBytes * SourceTexIndex;
459     Если (TextureSource.SizeX == SizeX && TextureSource.SizeY == SizeY && TextureSource.Format == Format)
461       Объявляет — const uint8* SourceData = TextureSource.LockMipReadOnly(0);
462       Вызывает check(TextureSource.CalcMipSize(0) == MipSizeBytes)
463       Вызывает FMemory::Memcpy(DestSliceData, SourceData, MipSizeBytes)
464       Вызывает TextureSource.UnlockMip(0)
466     Иначе
468       Объявляет — FImage SourceImage;
469       Вызывает SourceTextures[SourceTexIndex]->Source.GetMipImage(SourceImage, 0)
471       Если (TextureSource.Format != Format)
474         Объявляет — FImage ConvertedSourceImage;
475         Вызывает SourceImage.CopyTo(ConvertedSourceImage, FImageCoreUtils::ConvertToRawImageFormat(Format), bSRGB ? EGammaSpace::sRGB : EGammaSpace::Linear)
476         Вызывает ConvertedSourceImage.Swap(SourceImage)
479       Если (TextureSource.SizeX != SizeX || TextureSource.SizeY != SizeY)
481         Объявляет — FImage ResizedSourceImage;
482         Вызывает SourceImage.ResizeTo(ResizedSourceImage, SizeX, SizeY, SourceImage.Format, SourceImage.GammaSpace)
483         Вызывает ResizedSourceImage.Swap(SourceImage)
486       Вызывает check(SourceImage.RawData.Num() == MipSizeBytes)
487       Вызывает FMemory::Memcpy(DestSliceData, SourceImage.RawData.GetData(), MipSizeBytes)
491   Вызывает Source.UnlockMip(0)
493   Вызывает ValidateSettingsAfterImportOrEdit()
494   Вызывает SetLightingGuid()
495   Вызывает UpdateResource()
498 Возвращает true
```

<a id="sym-1298652"></a>

## UTexture2DArray::InvalidateTextureSource

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 501 · function

```
void UTexture2DArray::InvalidateTextureSource()
```

AST · строки 501–511

```
503 Вызывает Modify()
505 Вызывает SetPlatformData(nullptr)
507 Записывает в Source значение FTextureSource()
508 Вызывает Source.SetOwner(this)
510 Вызывает UpdateResource()
```

<a id="sym-1298653"></a>

## UTexture2DArray::Serialize

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 514 · function

```
void UTexture2DArray::Serialize(FArchive & Ar)
```

AST · строки 514–528

```
516 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("UTexture2DArray::Serialize"), STAT_Texture2DArray_Serialize, STATGROUP_LoadTime)
518 Вызывает Super::Serialize(Ar)
520 Объявляет — FStripDataFlags StripFlags(Ar);
521 Объявляет — bool bCooked = Ar.IsCooking();
522 Операция — Ar << bCooked
524 Если (bCooked || Ar.IsCooking())
526   Вызывает SerializeCookedPlatformData(Ar)
```

<a id="sym-1298654"></a>

## UTexture2DArray::PostLoad

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 530 · function

```
void UTexture2DArray::PostLoad()
```

AST · строки 530–550

```
532 Ветка препроцессора — #if WITH_EDITOR
533   Если (FApp::CanEverRender())
535     Если (FTextureCompilingManager::Get().IsAsyncCompilationAllowed(this))
537       Вызывает BeginCachePlatformData()
539     Иначе
541       Вызывает FinishCachePlatformData()
545 Ветка препроцессора — #if WITH_EDITORONLY_DATA
546   Записывает в bSourceGeneratedFromSourceTexturesArray значение !Source.GetNumSlices() || SourceTextures.Num()
549 Вызывает Super::PostLoad()
```

<a id="sym-1298655"></a>

## UTexture2DArray::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 552 · function

```
void UTexture2DArray::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 552–557

```
554 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
555 Вызывает Super::GetAssetRegistryTags(OutTags)
556 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1298656"></a>

## UTexture2DArray::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 559 · function

```
void UTexture2DArray::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 559–575

```
561 Ветка препроцессора — #if WITH_EDITOR
562   Объявляет — int32 SizeX = Source.GetSizeX();
563   Объявляет — int32 SizeY = Source.GetSizeY();
564   Объявляет — int32 ArraySize = Source.GetNumSlices();
565   Ветка препроцессора — #else
566     Объявляет — int32 SizeX = 0;
567     Объявляет — int32 SizeY = 0;
568     Объявляет — int32 ArraySize = 0;
570 Объявляет — const FString Dimensions = FString::Printf(TEXT("%dx%d*%d"), SizeX, SizeY, ArraySize);
571 Вызывает Context.AddTag(FAssetRegistryTag("Dimensions", Dimensions, FAssetRegistryTag::TT_Dimensional))
572 Вызывает Context.AddTag(FAssetRegistryTag("Format", GPixelFormats[GetPixelFormat()].Name, FAssetRegistryTag::TT_Alphabetical))
574 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1298657"></a>

## UTexture2DArray::GetDesc

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 577 · function

```
FString UTexture2DArray::GetDesc()
```

AST · строки 577–585

```
579 Возвращает FString::Printf(TEXT("Array: %dx%d*%d [%s]"), GetSizeX(), GetSizeY(), GetArraySize(), GPixelFormats[GetPixelFormat()].Name )
```

<a id="sym-1298658"></a>

## UTexture2DArray::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 587 · function

```
void UTexture2DArray::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 587–591

```
589 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
590 Вызывает CumulativeResourceSize.AddUnknownMemoryBytes(CalcTextureMemorySizeEnum(TMC_ResidentMips))
```

<a id="sym-1298659"></a>

## UTexture2DArray::IsDefaultTexture

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 595 · function

```
bool UTexture2DArray::IsDefaultTexture() const
```

AST · строки 595–598

```
597 Возвращает (PrivatePlatformData && !PrivatePlatformData->IsAsyncWorkComplete()) || (GetResource() && GetResource()->IsProxy())
```

<a id="sym-1298660"></a>

## UTexture2DArray::GetMaximumDimension

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 600 · function

```
uint32 UTexture2DArray::GetMaximumDimension() const
```

Возвращает результат GetMax2DTextureDimension без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–604

```
602 Возвращает GetMax2DTextureDimension()
```

<a id="sym-1298661"></a>

## UTexture2DArray::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 606 · function

```
void UTexture2DArray::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 606–655

```
608 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
610 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture2DArray, SourceTextures))
613   Цикл — for (int i=0;i<SourceTextures.Num();i++)
615     Объявляет — UTexture2D * SourceTexture = SourceTextures[i];
616     Если (SourceTexture && !SourceTexture->Source.IsValid())
618       Вызывает UE_LOGF(LogTexture, Warning, "Texture has no Source, cannot be used [%ls]", *SourceTexture->GetFullName())
619       Записывает в SourceTextures[i] значение nullptr
624   Если (SourceTextures.Num() == 0)
626     Вызывает InvalidateTextureSource()
629   Иначе
629     Если (SourceTextures.Num() == 1)
631       Вызывает UpdateSourceFromSourceTextures(true)
634     Иначе
634       Если (UpdateSourceFromSourceTextures(false) == false)
636         Объявляет — int32 ChangedIndex = PropertyChangedEvent.GetArrayIndex(PropertyName.ToString());
637         Объявляет — int32 LastIndex = SourceTextures.Num() - 1;
640         Если (SourceTextures[LastIndex] != nullptr && ChangedIndex == LastIndex)
642           Вызывает SourceTextures.RemoveAt(LastIndex)
647 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture2DArray, AddressX) || PropertyName == GET_MEMBER_NAME_CHECKED(UTexture2DArray, AddressY) || PropertyName == GET_MEMBER_NAME_CHECKED(UTexture2DArray, AddressZ))
651   Вызывает UpdateResource()
654 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1298662"></a>

## UTexture2DArray::StreamOut

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 659 · function

```
bool UTexture2DArray::StreamOut(int32 NewMipCount)
```

AST · строки 659–669

```
661 Объявляет — FTexture2DArrayResource* Texture2DArrayResource = GetResource() ? GetResource()->GetTexture2DArrayResource() : nullptr;
662 Если (!HasPendingInitOrStreaming() && CachedSRRState.StreamOut(NewMipCount) && ensure(Texture2DArrayResource))
664   Объявляет — FTextureMipAllocator* MipAllocator = new FTexture2DArrayMipAllocator_Reallocate(this);
665   Записывает в PendingUpdate значение new FTextureStreamOut(this, MipAllocator)
666   Возвращает !PendingUpdate->IsCancelled()
668 Возвращает false
```

<a id="sym-1298663"></a>

## UTexture2DArray::StreamIn

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 671 · function

```
bool UTexture2DArray::StreamIn(int32 NewMipCount,bool bHighPrio)
```

AST с фрагментами · строки 671–708

```
673 Объявляет — FTexture2DArrayResource* Texture2DArrayResource = GetResource() ? GetResource()->GetTexture2DArrayResource() : nullptr;
674 Если (!HasPendingInitOrStreaming() && CachedSRRState.StreamIn(NewMipCount) && ensure(Texture2DArrayResource))
676   Объявляет — FTextureMipDataProvider* CustomMipDataProvider = nullptr;
677   Перебор — for (UAssetUserData* UserData : AssetUserData)
679     Объявляет — UTextureMipDataProviderFactory* CustomMipDataProviderFactory = Cast<UTextureMipDataProviderFactory>(UserData);
680     Если (CustomMipDataProviderFactory)
682       Записывает в CustomMipDataProvider значение CustomMipDataProviderFactory->AllocateMipDataProvider(this)
683       Если (CustomMipDataProvider)
685         Выходит из ближайшего цикла или switch — break;
690   Объявляет — FTextureMipAllocator* MipAllocator = new FTexture2DArrayMipAllocator_Reallocate(this);
691   Объявляет — FTextureMipDataProvider* DefaultMipDataProvider = nullptr;
693   Ветка препроцессора — #if WITH_EDITORONLY_DATA
694     Если (FPlatformProperties::HasEditorOnlyData() && !GetOutermost()->bIsCookedForEditor)
696       Записывает в DefaultMipDataProvider значение new FTexture2DArrayMipDataProvider_DDC(this)
698     Фрагмент с неоднозначным синтаксисом — else
701   Записывает в DefaultMipDataProvider значение new FTexture2DArrayMipDataProvider_IO(this, bHighPrio)
704   Записывает в PendingUpdate значение new FTextureStreamIn(this, MipAllocator, CustomMipDataProvider, DefaultMipDataProvider)
705   Возвращает !PendingUpdate->IsCancelled()
707 Возвращает false
```

<a id="sym-1298664"></a>

## UTexture2DArray::GetNumResidentMips

Source/Runtime/Engine/Classes/Engine/Texture2DArray.cpp, строка 711 · function

```
int32 UTexture2DArray::GetNumResidentMips() const
```

AST · строки 711–725

```
713 Если (GetResource())
715   Если (CachedSRRState.IsValid())
717     Возвращает CachedSRRState.NumResidentLODs
719   Иначе
721     Возвращает GetResource()->GetCurrentMipCount()
724 Возвращает 0
```

<a id="sym-1298665"></a>

## UTexture2DArray::SetPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 24 · prototype

```
void UTexture2DArray::SetPlatformData(FTexturePlatformData * PlatformData)
```

[Разбор связанной реализации](symbols-1299.md#sym-1298638)

Комментарий исходника

```
Set the derived data for this texture on this platform.
```

<a id="sym-1298666"></a>

## UTexture2DArray::GetPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 26 · prototype

```
FTexturePlatformData * UTexture2DArray::GetPlatformData()
```

[Разбор связанной реализации](symbols-1299.md#sym-1298640)

Комментарий исходника

```
Get the derived data for this texture on this platform.
```

<a id="sym-1298667"></a>

## UTexture2DArray::GetPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 28 · prototype

```
const FTexturePlatformData * UTexture2DArray::GetPlatformData() const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298639)

Комментарий исходника

```
Get the const derived data for this texture on this platform.
```

<a id="sym-1298668"></a>

## UTexture2DArray::GetSizeX

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 34 · prototype

```
int32 UTexture2DArray::GetSizeX() const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298645)

<a id="sym-1298669"></a>

## UTexture2DArray::GetSizeY

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 35 · prototype

```
int32 UTexture2DArray::GetSizeY() const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298646)

<a id="sym-1298670"></a>

## UTexture2DArray::GetArraySize

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 36 · prototype

```
int32 UTexture2DArray::GetArraySize() const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298647)

<a id="sym-1298671"></a>

## UTexture2DArray::GetNumMips

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 37 · prototype

```
int32 UTexture2DArray::GetNumMips() const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298648)

<a id="sym-1298672"></a>

## UTexture2DArray::GetPixelFormat

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 38 · prototype

```
EPixelFormat UTexture2DArray::GetPixelFormat() const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298649)

<a id="sym-1298673"></a>

## UTexture2DArray::GetMipData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 45 · prototype

```
bool UTexture2DArray::GetMipData(int32 InFirstMipToLoad,TArray<FUniqueBuffer,TInlineAllocator<MAX_TEXTURE_MIP_COUNT>> & OutMipData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357588)

Комментарий исходника

```
Makes a copy of the mip chain for the texture array starting with InFirstMipToLoad.

 In the editor this can potentially wait for texture builds to complete.
```

<a id="sym-1298674"></a>

## UTexture2DArray::GetTextureClass

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 48 · function

```
ETextureClass UTexture2DArray::GetTextureClass() const
```

AST · строки 48–48

```
48 Возвращает ETextureClass::Array
```

<a id="sym-1298675"></a>

## UTexture2DArray::Serialize

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 49 · prototype

```
void UTexture2DArray::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1299.md#sym-1298653)

<a id="sym-1298676"></a>

## UTexture2DArray::PostLoad

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 50 · prototype

```
void UTexture2DArray::PostLoad()
```

[Разбор связанной реализации](symbols-1299.md#sym-1298654)

<a id="sym-1298677"></a>

## UTexture2DArray::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 51 · prototype

```
void UTexture2DArray::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298656)

<a id="sym-1298678"></a>

## UTexture2DArray::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 53 · prototype

```
void UTexture2DArray::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298655)

<a id="sym-1298679"></a>

## UTexture2DArray::GetDesc

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 54 · prototype

```
FString UTexture2DArray::GetDesc()
```

[Разбор связанной реализации](symbols-1299.md#sym-1298657)

<a id="sym-1298680"></a>

## UTexture2DArray::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 55 · prototype

```
void UTexture2DArray::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1299.md#sym-1298658)

<a id="sym-1298681"></a>

## UTexture2DArray::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 56 · function

```
float UTexture2DArray::GetSurfaceWidth() const
```

AST · строки 56–56

```
56 Возвращает static_cast<float>(GetSizeX())
```

<a id="sym-1298682"></a>

## UTexture2DArray::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 57 · function

```
float UTexture2DArray::GetSurfaceHeight() const
```

AST · строки 57–57

```
57 Возвращает static_cast<float>(GetSizeY())
```

<a id="sym-1298683"></a>

## UTexture2DArray::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 58 · function

```
float UTexture2DArray::GetSurfaceDepth() const
```

AST · строки 58–58

```
58 Возвращает 0.0f
```

<a id="sym-1298684"></a>

## UTexture2DArray::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 59 · function

```
uint32 UTexture2DArray::GetSurfaceArraySize() const
```

Возвращает результат GetArraySize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает GetArraySize()
```

<a id="sym-1298685"></a>

## UTexture2DArray::GetTextureAddressX

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 60 · function

```
TextureAddress UTexture2DArray::GetTextureAddressX() const
```

AST · строки 60–60

```
60 Возвращает AddressX
```

<a id="sym-1298686"></a>

## UTexture2DArray::GetTextureAddressY

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 61 · function

```
TextureAddress UTexture2DArray::GetTextureAddressY() const
```

AST · строки 61–61

```
61 Возвращает AddressY
```

<a id="sym-1298687"></a>

## UTexture2DArray::GetTextureAddressZ

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 62 · function

```
TextureAddress UTexture2DArray::GetTextureAddressZ() const
```

AST · строки 62–62

```
62 Возвращает AddressZ
```

<a id="sym-1298688"></a>

## UTexture2DArray::CreateResource

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 63 · prototype

```
FTextureResource * UTexture2DArray::CreateResource()
```

[Разбор связанной реализации](symbols-1299.md#sym-1298641)

<a id="sym-1298689"></a>

## UTexture2DArray::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 65 · prototype

```
void UTexture2DArray::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1299.md#sym-1298661)

<a id="sym-1298690"></a>

## UTexture2DArray::UpdateSourceFromSourceTextures

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 66 · prototype

```
bool UTexture2DArray::UpdateSourceFromSourceTextures(bool bCreatingNewTexture=true)
```

[Разбор связанной реализации](symbols-1299.md#sym-1298651)

<a id="sym-1298691"></a>

## UTexture2DArray::InvalidateTextureSource

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 67 · prototype

```
void UTexture2DArray::InvalidateTextureSource()
```

[Разбор связанной реализации](symbols-1299.md#sym-1298652)

<a id="sym-1298692"></a>

## UTexture2DArray::CheckArrayTexturesCompatibility

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 68 · prototype

```
bool UTexture2DArray::CheckArrayTexturesCompatibility()
```

[Разбор связанной реализации](symbols-1299.md#sym-1298650)

<a id="sym-1298693"></a>

## UTexture2DArray::UpdateResourceWithParams

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 70 · prototype

```
void UTexture2DArray::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

[Разбор связанной реализации](symbols-1299.md#sym-1298642)

<a id="sym-1298694"></a>

## UTexture2DArray::GetMaterialType

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 71 · function

```
EMaterialValueType UTexture2DArray::GetMaterialType() const
```

AST · строки 71–71

```
71 Возвращает MCT_Texture2DArray
```

<a id="sym-1298695"></a>

## UTexture2DArray::GetRunningPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 72 · prototype

```
FTexturePlatformData ** UTexture2DArray::GetRunningPlatformData()
```

[Разбор связанной реализации](symbols-1299.md#sym-1298637)

<a id="sym-1298696"></a>

## UTexture2DArray::IsDefaultTexture

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 74 · prototype

```
bool UTexture2DArray::IsDefaultTexture() const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298659)

<a id="sym-1298697"></a>

## UTexture2DArray::GetCookedPlatformData

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 75 · function

```
TMap<FString,FTexturePlatformData * > * UTexture2DArray::GetCookedPlatformData()
```

Применяет унарный оператор & к CookedPlatformData и возвращает результат.

AST · строки 75–75

```
75 Возвращает &CookedPlatformData
```

<a id="sym-1298698"></a>

## UTexture2DArray::CreateTransient

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 107 · prototype

```
class:UTexture2DArray * UTexture2DArray::CreateTransient(int32 InSizeX,int32 InSizeY,int32 InArraySize,EPixelFormat InFormat=PF_B8G8R8A8,const FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-1299.md#sym-1298634)

Комментарий исходника

```
Creates and initializes a new Texture2DArray with the requested settings
```

<a id="sym-1298699"></a>

## UTexture2DArray::CalcTextureMemorySize

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 115 · prototype

```
uint32 UTexture2DArray::CalcTextureMemorySize(int32 MipCount) const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298643)

Комментарий исходника

```
Calculates the size of this texture in bytes if it had MipCount mip-levels streamed in.

@param	MipCount Number of mips to calculate size for, counting from the smallest 1x1 mip-level and up.
@return	Size of MipCount mips in bytes
```

<a id="sym-1298700"></a>

## UTexture2DArray::CalcTextureMemorySizeEnum

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 123 · prototype

```
uint32 UTexture2DArray::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298644)

Комментарий исходника

```
Calculates the size of this texture if it had MipCount mip levels streamed in.

@param	Enum which mips to calculate size for.
@return	Total size of all specified mips, in bytes
```

<a id="sym-1298701"></a>

## UTexture2DArray::GetMaximumDimension

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 129 · prototype

```
uint32 UTexture2DArray::GetMaximumDimension() const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298660)

Комментарий исходника

```
Return maximum dimension for this texture type.
```

<a id="sym-1298702"></a>

## UTexture2DArray::CalcCumulativeLODSize

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 134 · function

```
int32 UTexture2DArray::CalcCumulativeLODSize(int32 NumLODs) const
```

Возвращает результат CalcTextureMemorySize с аргументами NumLODs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает CalcTextureMemorySize(NumLODs)
```

<a id="sym-1298703"></a>

## UTexture2DArray::GetNumResidentMips

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 135 · prototype

```
int32 UTexture2DArray::GetNumResidentMips() const
```

[Разбор связанной реализации](symbols-1299.md#sym-1298664)

<a id="sym-1298704"></a>

## UTexture2DArray::StreamOut

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 136 · prototype

```
bool UTexture2DArray::StreamOut(int32 NewMipCount)
```

[Разбор связанной реализации](symbols-1299.md#sym-1298662)

<a id="sym-1298705"></a>

## UTexture2DArray::StreamIn

Source/Runtime/Engine/Classes/Engine/Texture2DArray.h, строка 137 · prototype

```
bool UTexture2DArray::StreamIn(int32 NewMipCount,bool bHighPrio)
```

[Разбор связанной реализации](symbols-1299.md#sym-1298663)

<a id="sym-1298706"></a>

## FTexture2DDynamicCreateInfo::FTexture2DDynamicCreateInfo

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 16 · function

```
FTexture2DDynamicCreateInfo::FTexture2DDynamicCreateInfo(EPixelFormat InFormat=PF_B8G8R8A8,bool InIsResolveTarget=false,bool InSRGB=true,TextureFilter InFilter=TF_Default,ESamplerAddressMode InSamplerAddressMode=AM_Wrap)
```

AST · строки 16–22

```
17 Инициализирует — : Format(InFormat) , bIsResolveTarget(InIsResolveTarget) , bSRGB(InSRGB) , Filter(InFilter) , SamplerAddressMode(InSamplerAddressMode)
22 Пустое тело функции.
```

<a id="sym-1298707"></a>

## UTexture2DDynamic::GetTextureClass

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 59 · function

```
ETextureClass UTexture2DDynamic::GetTextureClass() const
```

AST · строки 59–59

```
59 Возвращает ETextureClass::TwoDDynamic
```

<a id="sym-1298708"></a>

## UTexture2DDynamic::CreateResource

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 60 · prototype

```
FTextureResource * UTexture2DDynamic::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357368)

<a id="sym-1298709"></a>

## UTexture2DDynamic::GetMaterialType

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 61 · function

```
EMaterialValueType UTexture2DDynamic::GetMaterialType() const
```

AST · строки 61–61

```
61 Возвращает MCT_Texture2D
```

<a id="sym-1298710"></a>

## UTexture2DDynamic::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 62 · prototype

```
float UTexture2DDynamic::GetSurfaceWidth() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357369)

<a id="sym-1298711"></a>

## UTexture2DDynamic::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 63 · prototype

```
float UTexture2DDynamic::GetSurfaceHeight() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357370)

<a id="sym-1298712"></a>

## UTexture2DDynamic::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 64 · function

```
float UTexture2DDynamic::GetSurfaceDepth() const
```

AST · строки 64–64

```
64 Возвращает 0
```

<a id="sym-1298713"></a>

## UTexture2DDynamic::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 65 · function

```
uint32 UTexture2DDynamic::GetSurfaceArraySize() const
```

AST · строки 65–65

```
65 Возвращает 0
```

<a id="sym-1298714"></a>

## UTexture2DDynamic::Init

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 76 · prototype

```
void UTexture2DDynamic::Init(int32 InSizeX,int32 InSizeY,EPixelFormat InFormat=PF_B8G8R8A8,bool InIsResolveTarget=false)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357367)

Комментарий исходника

```
Initializes the texture with 1 mip-level and creates the render resource.

@param InSizeX			- Width of the texture, in texels
@param InSizeY			- Height of the texture, in texels
@param InFormat			- Format of the texture, defaults to PF_B8G8R8A8
@param InIsResolveTarget	- Whether the texture can be used as a resolve target
```

<a id="sym-1298715"></a>

## UTexture2DDynamic::Create

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 79 · prototype

```
UTexture2DDynamic * UTexture2DDynamic::Create(int32 InSizeX,int32 InSizeY,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357371)

<a id="sym-1298716"></a>

## UTexture2DDynamic::Create

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 82 · prototype

```
UTexture2DDynamic * UTexture2DDynamic::Create(int32 InSizeX,int32 InSizeY,EPixelFormat InFormat,bool InIsResolveTarget)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357372)

<a id="sym-1298717"></a>

## UTexture2DDynamic::Create

Source/Runtime/Engine/Classes/Engine/Texture2DDynamic.h, строка 85 · prototype

```
UTexture2DDynamic * UTexture2DDynamic::Create(int32 InSizeX,int32 InSizeY,const FTexture2DDynamicCreateInfo & InCreateInfo=FTexture2DDynamicCreateInfo ())
```

[Разбор связанной реализации](symbols-1358.md#sym-1357373)

Комментарий исходника

```
Creates and initializes a new Texture2DDynamic with the requested settings
```

<a id="sym-1298718"></a>

## UTextureAllMipDataProviderFactory::GetInitialMipData

Source/Runtime/Engine/Classes/Engine/TextureAllMipDataProviderFactory.h, строка 47 · prototype

```
bool UTextureAllMipDataProviderFactory::GetInitialMipData(int32 FirstMipToLoad,TArrayView<void * > OutMipData,TArrayView<int64> OutMipSize,FStringView DebugContext)
```

Явное объявление · строки 47–47

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298719"></a>

## UTextureAllMipDataProviderFactory::GetResourcePostInitState

Source/Runtime/Engine/Classes/Engine/TextureAllMipDataProviderFactory.h, строка 53 · prototype

```
FStreamableRenderResourceState UTextureAllMipDataProviderFactory::GetResourcePostInitState(const UTexture * Owner,bool bAllowStreaming)
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298720"></a>

## FTextureCollectionResource::FTextureCollectionResource

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 15 · prototype

```
FTextureCollectionResource::FTextureCollectionResource(UTextureCollection * InParent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357374)

<a id="sym-1298721"></a>

## FBindlessTextureCollectionResource::FBindlessTextureCollectionResource

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 26 · prototype

```
FBindlessTextureCollectionResource::FBindlessTextureCollectionResource(UTextureCollection * InParent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357375)

<a id="sym-1298722"></a>

## FBindlessTextureCollectionResource::~FBindlessTextureCollectionResource

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 27 · prototype

```
FBindlessTextureCollectionResource::~FBindlessTextureCollectionResource()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1298723"></a>

## FBindlessTextureCollectionResource::InitRHI

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 30 · prototype

```
void FBindlessTextureCollectionResource::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357376)

Комментарий исходника

```
FRenderResource Interface
```

<a id="sym-1298724"></a>

## FBindlessTextureCollectionResource::ReleaseRHI

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 31 · prototype

```
void FBindlessTextureCollectionResource::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357377)

<a id="sym-1298725"></a>

## FBindlessTextureCollectionResource::GetResourceCollectionRHI

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 34 · function

```
FRHIResourceCollection * FBindlessTextureCollectionResource::GetResourceCollectionRHI() const
```

AST · строки 34–38

```
36 Вызывает check(ResourceCollectionRHI)
37 Возвращает ResourceCollectionRHI.GetReference()
```

<a id="sym-1298726"></a>

## UTextureCollection::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 56 · prototype

```
void UTextureCollection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357379)

<a id="sym-1298727"></a>

## UTextureCollection::PostLoad

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 58 · prototype

```
void UTextureCollection::PostLoad()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357380)

<a id="sym-1298728"></a>

## UTextureCollection::SetResource

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 61 · prototype

```
void UTextureCollection::SetResource(FTextureCollectionResource * InResource)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357381)

<a id="sym-1298729"></a>

## UTextureCollection::GetResource

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 62 · prototype

```
FTextureCollectionResource * UTextureCollection::GetResource() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357383)

<a id="sym-1298730"></a>

## UTextureCollection::GetResource

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 63 · prototype

```
FTextureCollectionResource * UTextureCollection::GetResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357384)

<a id="sym-1298731"></a>

## UTextureCollection::CreateResource

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 65 · prototype

```
FTextureCollectionResource * UTextureCollection::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357385)

<a id="sym-1298732"></a>

## UTextureCollection::ReleaseResource

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 66 · prototype

```
void UTextureCollection::ReleaseResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357386)

<a id="sym-1298733"></a>

## UTextureCollection::UpdateResource

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 67 · prototype

```
void UTextureCollection::UpdateResource(bool bNotifyMaterials=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357388)

<a id="sym-1298734"></a>

## UTextureCollection::IsVirtualCollection

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 69 · function

```
bool UTextureCollection::IsVirtualCollection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-1298735"></a>

## UTextureCollection::NotifyMaterials

Source/Runtime/Engine/Classes/Engine/TextureCollection.h, строка 73 · prototype

```
void UTextureCollection::NotifyMaterials()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357378)

<a id="sym-1298736"></a>

## UTextureCube::SetPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 23 · prototype

```
void UTextureCube::SetPlatformData(FTexturePlatformData * PlatformData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357442)

Комментарий исходника

```
Set the derived data for this texture on this platform.
```

<a id="sym-1298737"></a>

## UTextureCube::GetPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 25 · prototype

```
FTexturePlatformData * UTextureCube::GetPlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357444)

Комментарий исходника

```
Get the derived data for this texture on this platform.
```

<a id="sym-1298738"></a>

## UTextureCube::GetPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 27 · prototype

```
const FTexturePlatformData * UTextureCube::GetPlatformData() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357443)

Комментарий исходника

```
Get the const derived data for this texture on this platform.
```

<a id="sym-1298739"></a>

## UTextureCube::~UTextureCube

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 35 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UTextureCube::~UTextureCube()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1298740"></a>

## UTextureCube::Serialize

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 39 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UTextureCube::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357445)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1298741"></a>

## UTextureCube::PostLoad

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 40 · prototype

```
void UTextureCube::PostLoad()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357446)

<a id="sym-1298742"></a>

## UTextureCube::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 41 · prototype

```
void UTextureCube::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357448)

<a id="sym-1298743"></a>

## UTextureCube::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 43 · prototype

```
void UTextureCube::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357447)

<a id="sym-1298744"></a>

## UTextureCube::GetDesc

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 44 · prototype

```
FString UTextureCube::GetDesc()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357450)

<a id="sym-1298745"></a>

## UTextureCube::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 45 · prototype

```
void UTextureCube::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357469)

<a id="sym-1298746"></a>

## UTextureCube::NeedsLoadForTargetPlatform

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 46 · prototype

```
bool UTextureCube::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357470)

<a id="sym-1298747"></a>

## UTextureCube::GetSizeX

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 49 · prototype

```
int32 UTextureCube::GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357453)

<a id="sym-1298748"></a>

## UTextureCube::GetSizeY

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 50 · prototype

```
int32 UTextureCube::GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357454)

<a id="sym-1298749"></a>

## UTextureCube::GetNumMips

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 51 · prototype

```
int32 UTextureCube::GetNumMips() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357455)

<a id="sym-1298750"></a>

## UTextureCube::GetPixelFormat

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 52 · prototype

```
EPixelFormat UTextureCube::GetPixelFormat() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357456)

<a id="sym-1298751"></a>

## UTextureCube::GetMipData

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 61 · prototype

```
void UTextureCube::GetMipData(int32 FirstMipToLoad,void ** OutMipData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357592)

Комментарий исходника

```
Get mip data starting with the specified mip index.
@param FirstMipToLoad - The first mip index to cache.
@param OutMipData -	Must point to an array of pointers with at least
					Mips.Num() - FirstMipToLoad + 1 entries. Upon
					return those pointers will contain mip data.
```

<a id="sym-1298752"></a>

## UTextureCube::GetTextureClass

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 64 · function

```
ETextureClass UTextureCube::GetTextureClass() const
```

AST · строки 64–64

```
64 Возвращает ETextureClass::Cube
```

<a id="sym-1298753"></a>

## UTextureCube::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 65 · function

```
float UTextureCube::GetSurfaceWidth() const
```

AST · строки 65–65

```
65 Возвращает (float)GetSizeX()
```

<a id="sym-1298754"></a>

## UTextureCube::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 66 · function

```
float UTextureCube::GetSurfaceHeight() const
```

AST · строки 66–66

```
66 Возвращает (float)GetSizeY()
```

<a id="sym-1298755"></a>

## UTextureCube::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 67 · function

```
float UTextureCube::GetSurfaceDepth() const
```

AST · строки 67–67

```
67 Возвращает 0
```

<a id="sym-1298756"></a>

## UTextureCube::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 68 · function

```
uint32 UTextureCube::GetSurfaceArraySize() const
```

AST · строки 68–68

```
68 Возвращает 6
```

<a id="sym-1298757"></a>

## UTextureCube::CreateResource

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 69 · prototype

```
FTextureResource * UTextureCube::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357468)

<a id="sym-1298758"></a>

## UTextureCube::UpdateResourceWithParams

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 70 · prototype

```
void UTextureCube::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357449)

<a id="sym-1298759"></a>

## UTextureCube::GetMaterialType

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 71 · function

```
EMaterialValueType UTextureCube::GetMaterialType() const
```

AST · строки 71–71

```
71 Возвращает MCT_TextureCube
```

<a id="sym-1298760"></a>

## UTextureCube::GetRunningPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 72 · prototype

```
FTexturePlatformData ** UTextureCube::GetRunningPlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357441)

<a id="sym-1298761"></a>

## UTextureCube::IsDefaultTexture

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 75 · prototype

```
bool UTextureCube::IsDefaultTexture() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357471)

<a id="sym-1298762"></a>

## UTextureCube::GetCookedPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 76 · function

```
TMap<FString,FTexturePlatformData * > * UTextureCube::GetCookedPlatformData()
```

Применяет унарный оператор & к CookedPlatformData и возвращает результат.

AST · строки 76–76

```
76 Возвращает &CookedPlatformData
```

<a id="sym-1298763"></a>

## UTextureCube::CreateTransient

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 81 · prototype

```
class:UTextureCube * UTextureCube::CreateTransient(int32 InSizeX,int32 InSizeY,EPixelFormat InFormat=PF_B8G8R8A8,const FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357438)

Комментарий исходника

```
Creates and initializes a new TextureCube with the requested settings
```

<a id="sym-1298764"></a>

## UTextureCube::CalcTextureMemorySize

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 89 · prototype

```
uint32 UTextureCube::CalcTextureMemorySize(int32 MipCount) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357451)

Комментарий исходника

```
Calculates the size of this texture in bytes if it had MipCount miplevels streamed in.

@param	MipCount	Number of mips to calculate size for, counting from the smallest 1x1 mip-level and up.
@return	Size of MipCount mips in bytes
```

<a id="sym-1298765"></a>

## UTextureCube::CalcTextureMemorySizeEnum

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 97 · prototype

```
uint32 UTextureCube::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357452)

Комментарий исходника

```
Calculates the size of this texture if it had MipCount miplevels streamed in.

@param	Enum	Which mips to calculate size for.
@return	Total size of all specified mips, in bytes
```

<a id="sym-1298766"></a>

## UTextureCube::GetMaximumDimension

Source/Runtime/Engine/Classes/Engine/TextureCube.h, строка 103 · prototype

```
uint32 UTextureCube::GetMaximumDimension() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357472)

Комментарий исходника

```
Return maximum dimension for this texture type.
```

<a id="sym-1298767"></a>

## UTextureCubeArray::SetPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 20 · prototype

```
void UTextureCubeArray::SetPlatformData(FTexturePlatformData * PlatformData)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357489)

Комментарий исходника

```
Set the derived data for this texture on this platform.
```

<a id="sym-1298768"></a>

## UTextureCubeArray::GetPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 22 · prototype

```
FTexturePlatformData * UTextureCubeArray::GetPlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357491)

Комментарий исходника

```
Get the derived data for this texture on this platform.
```

<a id="sym-1298769"></a>

## UTextureCubeArray::GetPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 24 · prototype

```
const FTexturePlatformData * UTextureCubeArray::GetPlatformData() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357490)

Комментарий исходника

```
Get the const derived data for this texture on this platform.
```

<a id="sym-1298770"></a>

## UTextureCubeArray::GetSizeX

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 30 · prototype

```
int32 UTextureCubeArray::GetSizeX() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357496)

<a id="sym-1298771"></a>

## UTextureCubeArray::GetSizeY

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 31 · prototype

```
int32 UTextureCubeArray::GetSizeY() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357497)

<a id="sym-1298772"></a>

## UTextureCubeArray::GetNumSlices

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 32 · prototype

```
int32 UTextureCubeArray::GetNumSlices() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357498)

<a id="sym-1298773"></a>

## UTextureCubeArray::GetNumMips

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 33 · prototype

```
int32 UTextureCubeArray::GetNumMips() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357499)

<a id="sym-1298774"></a>

## UTextureCubeArray::GetPixelFormat

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 34 · prototype

```
EPixelFormat UTextureCubeArray::GetPixelFormat() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357500)

<a id="sym-1298775"></a>

## UTextureCubeArray::GetTextureClass

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 37 · function

```
ETextureClass UTextureCubeArray::GetTextureClass() const
```

AST · строки 37–37

```
37 Возвращает ETextureClass::CubeArray
```

<a id="sym-1298776"></a>

## UTextureCubeArray::Serialize

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 38 · prototype

```
void UTextureCubeArray::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357505)

<a id="sym-1298777"></a>

## UTextureCubeArray::PostLoad

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 39 · prototype

```
void UTextureCubeArray::PostLoad()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357506)

<a id="sym-1298778"></a>

## UTextureCubeArray::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 40 · prototype

```
void UTextureCubeArray::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357508)

<a id="sym-1298779"></a>

## UTextureCubeArray::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 42 · prototype

```
void UTextureCubeArray::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357507)

<a id="sym-1298780"></a>

## UTextureCubeArray::GetDesc

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 43 · prototype

```
FString UTextureCubeArray::GetDesc()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357509)

<a id="sym-1298781"></a>

## UTextureCubeArray::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 44 · prototype

```
void UTextureCubeArray::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357510)

<a id="sym-1298782"></a>

## UTextureCubeArray::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 45 · function

```
float UTextureCubeArray::GetSurfaceWidth() const
```

AST · строки 45–45

```
45 Возвращает static_cast<float>(GetSizeX())
```

<a id="sym-1298783"></a>

## UTextureCubeArray::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 46 · function

```
float UTextureCubeArray::GetSurfaceHeight() const
```

AST · строки 46–46

```
46 Возвращает static_cast<float>(GetSizeY())
```

<a id="sym-1298784"></a>

## UTextureCubeArray::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 47 · function

```
float UTextureCubeArray::GetSurfaceDepth() const
```

AST · строки 47–47

```
47 Возвращает 0.0f
```

<a id="sym-1298785"></a>

## UTextureCubeArray::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 48 · function

```
uint32 UTextureCubeArray::GetSurfaceArraySize() const
```

Возвращает результат GetNumSlices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает GetNumSlices()
```

<a id="sym-1298786"></a>

## UTextureCubeArray::CreateResource

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 49 · prototype

```
FTextureResource * UTextureCubeArray::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357492)

<a id="sym-1298787"></a>

## UTextureCubeArray::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 51 · prototype

```
void UTextureCubeArray::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357513)

<a id="sym-1298788"></a>

## UTextureCubeArray::UpdateSourceFromSourceTextures

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 52 · prototype

```
bool UTextureCubeArray::UpdateSourceFromSourceTextures(bool bCreatingNewTexture=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357503)

<a id="sym-1298789"></a>

## UTextureCubeArray::InvalidateTextureSource

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 53 · prototype

```
void UTextureCubeArray::InvalidateTextureSource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357504)

<a id="sym-1298790"></a>

## UTextureCubeArray::CheckArrayTexturesCompatibility

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 54 · prototype

```
bool UTextureCubeArray::CheckArrayTexturesCompatibility()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357501)

<a id="sym-1298791"></a>

## UTextureCubeArray::CheckLastTextureCompatibility

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 55 · prototype

```
bool UTextureCubeArray::CheckLastTextureCompatibility()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357502)

<a id="sym-1298792"></a>

## UTextureCubeArray::UpdateResourceWithParams

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 57 · prototype

```
void UTextureCubeArray::UpdateResourceWithParams(EUpdateResourceFlags InFlags)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357493)

<a id="sym-1298793"></a>

## UTextureCubeArray::GetMaterialType

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 58 · function

```
EMaterialValueType UTextureCubeArray::GetMaterialType() const
```

AST · строки 58–58

```
58 Возвращает MCT_TextureCubeArray
```

<a id="sym-1298794"></a>

## UTextureCubeArray::GetRunningPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 59 · prototype

```
FTexturePlatformData ** UTextureCubeArray::GetRunningPlatformData()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357488)

<a id="sym-1298795"></a>

## UTextureCubeArray::IsDefaultTexture

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 61 · prototype

```
bool UTextureCubeArray::IsDefaultTexture() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357511)

<a id="sym-1298796"></a>

## UTextureCubeArray::GetCookedPlatformData

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 62 · function

```
TMap<FString,FTexturePlatformData * > * UTextureCubeArray::GetCookedPlatformData()
```

Применяет унарный оператор & к CookedPlatformData и возвращает результат.

AST · строки 62–62

```
62 Возвращает &CookedPlatformData
```

<a id="sym-1298797"></a>

## UTextureCubeArray::CreateTransient

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 82 · prototype

```
class:UTextureCubeArray * UTextureCubeArray::CreateTransient(int32 InSizeX,int32 InSizeY,int32 InArraySize,EPixelFormat InFormat=PF_B8G8R8A8,const FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357485)

Комментарий исходника

```
Creates and initializes a new TextureCubeArray with the requested settings
```

<a id="sym-1298798"></a>

## UTextureCubeArray::CalcTextureMemorySize

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 90 · prototype

```
uint32 UTextureCubeArray::CalcTextureMemorySize(int32 MipCount) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357494)

Комментарий исходника

```
Calculates the size of this texture in bytes if it had MipCount mip-levels streamed in.

@param	MipCount Number of mips to calculate size for, counting from the smallest 1x1 mip-level and up.
@return	Size of MipCount mips in bytes
```

<a id="sym-1298799"></a>

## UTextureCubeArray::CalcTextureMemorySizeEnum

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 98 · prototype

```
uint32 UTextureCubeArray::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357495)

Комментарий исходника

```
Calculates the size of this texture if it had MipCount mip levels streamed in.

@param	Enum which mips to calculate size for.
@return	Total size of all specified mips, in bytes
```

<a id="sym-1298800"></a>

## UTextureCubeArray::GetMaximumDimension

Source/Runtime/Engine/Classes/Engine/TextureCubeArray.h, строка 104 · prototype

```
uint32 UTextureCubeArray::GetMaximumDimension() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357512)

Комментарий исходника

```
Return maximum dimension for this texture type.
```

<a id="sym-1298801"></a>

## FTextureSourceFormatInfo::FTextureSourceFormatInfo

Source/Runtime/Engine/Classes/Engine/TextureDefines.h, строка 377 · prototype

```
FTextureSourceFormatInfo::FTextureSourceFormatInfo()
```

Явное объявление · строки 377–377

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1298802"></a>

## FTextureSourceFormatInfo::FTextureSourceFormatInfo

Source/Runtime/Engine/Classes/Engine/TextureDefines.h, строка 378 · prototype

```
FTextureSourceFormatInfo::FTextureSourceFormatInfo(ETextureSourceFormat InTextureSourceFormat,EPixelFormat InPixelFormat,const TCHAR * InName,int32 InNumComponents,int32 InBytesPerPixel)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348672)

<a id="sym-1298803"></a>

## UE::TextureDefines::IsHDR

Source/Runtime/Engine/Classes/Engine/TextureDefines.h, строка 541 · function

```
bool UE::TextureDefines::IsHDR(ETextureSourceFormat Format)
```

AST · строки 541–544

```
543 Возвращает (Format == TSF_BGRE8 || Format == TSF_RGBA16F || Format == TSF_RGBA32F || Format == TSF_R16F || Format == TSF_R32F)
```

<a id="sym-1298804"></a>

## UE::TextureDefines::IsHDR

Source/Runtime/Engine/Classes/Engine/TextureDefines.h, строка 546 · function

```
bool UE::TextureDefines::IsHDR(TextureCompressionSettings CompressionSettings)
```

AST · строки 546–559

```
548 Выбор ветви — switch(CompressionSettings)
550   Ветка TC_HDR
551   Ветка TC_HDR_F32
552   Ветка TC_HDR_Compressed
553   Ветка TC_HalfFloat
554   Ветка TC_SingleFloat
555     Возвращает true
556   Ветка default
557     Возвращает false
```

<a id="sym-1298805"></a>

## UE::TextureDefines::IsUncompressed

Source/Runtime/Engine/Classes/Engine/TextureDefines.h, строка 561 · function

```
bool UE::TextureDefines::IsUncompressed(TextureCompressionSettings CompressionSettings)
```

AST · строки 561–573

```
563 Возвращает (CompressionSettings == TC_Grayscale || CompressionSettings == TC_Displacementmap || CompressionSettings == TC_VectorDisplacementmap || CompressionSettings == TC_HDR || CompressionSettings == TC_HDR_F32 || CompressionSettings == TC_EditorIcon || CompressionSettings == TC_DistanceFieldFont || CompressionSettings == TC_HalfFloat || CompressionSettings == TC_SingleFloat )
```

<a id="sym-1298806"></a>

## UE::TextureDefines::ShouldUseGreyScaleEditorVisualization

Source/Runtime/Engine/Classes/Engine/TextureDefines.h, строка 575 · function

```
bool UE::TextureDefines::ShouldUseGreyScaleEditorVisualization(TextureCompressionSettings CompressionSettings)
```

AST · строки 575–586

```
578 Возвращает (CompressionSettings == TC_Grayscale || CompressionSettings == TC_Alpha || CompressionSettings == TC_Displacementmap || CompressionSettings == TC_DistanceFieldFont )
```

<a id="sym-1298807"></a>

## FTextureLODGroup::FTextureLODGroup

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 21 · function

```
GENERATED_USTRUCT_BODY () FTextureLODGroup::FTextureLODGroup()
```

Передаёт управление SetupGroup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает SetupGroup()
```

<a id="sym-1298808"></a>

## FTextureLODGroup::SetupGroup

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 143 · prototype

```
void FTextureLODGroup::SetupGroup()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357750)

<a id="sym-1298809"></a>

## FTextureLODGroup::operator ==

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 145 · prototype

```
bool FTextureLODGroup::operator ==(const FTextureLODGroup & Other) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357751)

<a id="sym-1298810"></a>

## FTextureLODGroup::ComputeMaxSizesForQualityLevels

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 147 · prototype

```
void FTextureLODGroup::ComputeMaxSizesForQualityLevels(int32 OutMaxSizes[4]) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357752)

<a id="sym-1298811"></a>

## UTextureLODSettings::CalculateLODBias

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 168 · prototype

```
int32 UTextureLODSettings::CalculateLODBias(const UTexture * Texture,bool bIncCinematicMips=true) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357756)

Комментарий исходника

```
Calculates and returns the LOD bias based on texture LOD group, LOD bias and minimum/maximum size.

@param	Texture				Texture object to calculate LOD bias for.
@param	bIncCinematicMips	If true, cinematic mips will also be included in consideration
@return	LOD bias
```

<a id="sym-1298812"></a>

## UTextureLODSettings::CalculateLODBias

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 185 · prototype

```
int32 UTextureLODSettings::CalculateLODBias(int32 Width,int32 Height,int32 MinSize,int32 MaxSize,int32 LODGroup,int32 LODBias,int32 NumCinematicMipLevels,TextureMipGenSettings MipGenSetting,bool bVirtualTexture,bool bCurrentlyStreamableTexture=false) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357757)

Комментарий исходника

```
Calculates and returns the LOD bias based on the information provided.

@param	Width						Width of the texture
@param	Height						Height of the texture
@param	MinSize						Min size to clamp width or height of the texture
@param	MaxSize						Max size to clamp width or height of the texture
@param	LODGroup					Which LOD group the texture belongs to
@param	LODBias						LOD bias to include in the calculation
@param	NumCinematicMipLevels		The texture cinematic mip levels to include in the calculation
@param	MipGenSetting				Mip generation setting
@param	bVirtualTexture				If VT is enabled (in this case group's max LOD is ignored)
@param	bCurrentlyStreamableTexture	If texture is currently streamable (if it's not, then quality levels don't apply to it)
@return	LOD bias
```

<a id="sym-1298813"></a>

## UTextureLODSettings::CalculateLODBias

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 188 · function

```
int32 UTextureLODSettings::CalculateLODBias(int32 Width,int32 Height,int32 MaxSize,int32 LODGroup,int32 LODBias,int32 NumCinematicMipLevels,TextureMipGenSettings MipGenSetting,bool bVirtualTexture,bool bCurrentlyStreamableTexture=false) const
```

Возвращает результат CalculateLODBias с аргументами Width, Height, 0, MaxSize, LODGroup, LODBias, NumCinematicMipLevels, MipGenSetting, bVirtualTexture, bCurrentlyStreamableTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает CalculateLODBias(Width, Height, 0, MaxSize, LODGroup, LODBias, NumCinematicMipLevels, MipGenSetting, bVirtualTexture, bCurrentlyStreamableTexture)
```

<a id="sym-1298814"></a>

## UTextureLODSettings::CalculateNumOptionalMips

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 200 · prototype

```
int32 UTextureLODSettings::CalculateNumOptionalMips(int32 LODGroup,const int32 Width,const int32 Height,const int32 NumMips,const int32 MinMipToInline,TextureMipGenSettings InMipGenSetting) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357758)

Комментарий исходника

```
Calculate num optional mips

@param	LODGroup					Which LOD group the texture belongs to
@param	MipGenSetting				Mip generation setting
@return	Num optional mips counted from higest mip
```

<a id="sym-1298815"></a>

## UTextureLODSettings::GetMipGenSettings

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 203 · prototype

```
void UTextureLODSettings::GetMipGenSettings(const UTexture & Texture,TextureMipGenSettings & OutMipGenSettings,float & OutSharpen,uint32 & OutKernelSize,bool & bOutDownsampleWithAverage,bool & bOutSharpenWithoutColorShift,bool & bOutBorderColorBlack) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357761)

<a id="sym-1298816"></a>

## UTextureLODSettings::GetDownscaleOptions

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 204 · prototype

```
void UTextureLODSettings::GetDownscaleOptions(const UTexture & Texture,const ITargetPlatform & CurrentPlatform,float & Downscale,ETextureDownscaleOptions & DownscaleOptions) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357762)

<a id="sym-1298817"></a>

## UTextureLODSettings::GetSamplerFilter

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 214 · prototype

```
ETextureSamplerFilter UTextureLODSettings::GetSamplerFilter(const UTexture * Texture) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357764)

Комментарий исходника

```
Returns the filter state that should be used for the passed in texture, taking
into account other system settings.

@param	Texture		Texture to retrieve filter state for, must not be 0
@return	Filter sampler state for passed in texture
```

<a id="sym-1298818"></a>

## UTextureLODSettings::GetSamplerFilter

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 216 · prototype

```
ETextureSamplerFilter UTextureLODSettings::GetSamplerFilter(int32 InLODGroup) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357765)

<a id="sym-1298819"></a>

## UTextureLODSettings::GetMipLoadOptions

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 224 · prototype

```
ETextureMipLoadOptions UTextureLODSettings::GetMipLoadOptions(const UTexture * Texture) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357766)

Комментарий исходника

```
Returns the mip load options of a texture.

@param	Texture		Texture to retrieve the mip load option, must not be 0
@return	The mip load option
```

<a id="sym-1298820"></a>

## UTextureLODSettings::GetTextureMipGenSettings

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 232 · prototype

```
const TextureMipGenSettings UTextureLODSettings::GetTextureMipGenSettings(int32 InLODGroup) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357763)

Комментарий исходника

```
Returns the LODGroup mip gen settings

@param	InLODGroup		The LOD Group ID 
@return	TextureMipGenSettings for lod group
```

<a id="sym-1298821"></a>

## UTextureLODSettings::GetTextureGroupNames

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 240 · prototype

```
TArray<FString> UTextureLODSettings::GetTextureGroupNames()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357754)

Комментарий исходника

```
Returns the texture group names, sorted like enum.

@return array of texture group names
```

<a id="sym-1298822"></a>

## UTextureLODSettings::GetTextureLODGroup

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 248 · prototype

```
FTextureLODGroup & UTextureLODSettings::GetTextureLODGroup(TextureGroup GroupIndex)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357759)

Комментарий исходника

```
TextureLODGroups access with bounds check

@param   GroupIndex      usually from Texture.LODGroup
@return                  A handle to the indexed LOD group.
```

<a id="sym-1298823"></a>

## UTextureLODSettings::GetTextureLODGroup

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 256 · prototype

```
const FTextureLODGroup & UTextureLODSettings::GetTextureLODGroup(TextureGroup GroupIndex) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357760)

Комментарий исходника

```
TextureLODGroups access with bounds check

@param   GroupIndex      usually from Texture.LODGroup
@return                  A handle to the indexed LOD group.
```

<a id="sym-1298824"></a>

## UTextureLODSettings::SetupLODGroup

Source/Runtime/Engine/Classes/Engine/TextureLODSettings.h, строка 259 · prototype

```
void UTextureLODSettings::SetupLODGroup(int32 GroupId)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357755)

<a id="sym-1298825"></a>

## UTextureLightProfile::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/TextureLightProfile.h, строка 16 · prototype

```
void UTextureLightProfile::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357770)

<a id="sym-1298826"></a>

## UTextureMipDataProviderFactory::AllocateMipDataProvider

Source/Runtime/Engine/Classes/Engine/TextureMipDataProviderFactory.h, строка 35 · function

```
FTextureMipDataProvider * UTextureMipDataProviderFactory::AllocateMipDataProvider(UTexture * Asset)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–35

```
35 Возвращает nullptr
```

<a id="sym-1298827"></a>

## UTextureMipDataProviderFactory::WillProvideMipDataWithoutDisk

Source/Runtime/Engine/Classes/Engine/TextureMipDataProviderFactory.h, строка 41 · function

```
bool UTextureMipDataProviderFactory::WillProvideMipDataWithoutDisk() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1298828"></a>

## UTextureMipDataProviderFactory::ShouldAllowPlatformTiling

Source/Runtime/Engine/Classes/Engine/TextureMipDataProviderFactory.h, строка 46 · function

```
bool UTextureMipDataProviderFactory::ShouldAllowPlatformTiling(const UTexture * Owner) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1298829"></a>

## UTextureRenderTarget::GetRenderTargetResource

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 42 · prototype

```
class:FTextureRenderTargetResource * UTextureRenderTarget::GetRenderTargetResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357772)

Комментарий исходника

```
Render thread: Access the render target resource for this texture target object
@return pointer to resource or NULL if not initialized
```

<a id="sym-1298830"></a>

## UTextureRenderTarget::GameThread_GetRenderTargetResource

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 49 · prototype

```
class:FTextureRenderTargetResource * UTextureRenderTarget::GameThread_GetRenderTargetResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357773)

Комментарий исходника

```
Returns a pointer to the (game thread managed) render target resource.  Note that you're not allowed
to deferenced this pointer on the game thread, you can only pass the pointer around and check for NULLness
@return pointer to resource
```

<a id="sym-1298831"></a>

## UTextureRenderTarget::GetTextureClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 53 · function

```
ETextureClass UTextureRenderTarget::GetTextureClass() const
```

AST · строки 53–53

```
53 Возвращает ETextureClass::RenderTarget
```

<a id="sym-1298832"></a>

## UTextureRenderTarget::CreateResource

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 54 · prototype

```
class:FTextureResource * UTextureRenderTarget::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357774)

<a id="sym-1298833"></a>

## UTextureRenderTarget::GetMaterialType

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 55 · prototype

```
EMaterialValueType UTextureRenderTarget::GetMaterialType() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357775)

<a id="sym-1298834"></a>

## UTextureRenderTarget::CanConvertToTexture

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 65 · prototype

```
bool UTextureRenderTarget::CanConvertToTexture(ETextureSourceFormat & OutTextureSourceFormat,EPixelFormat & OutPixelFormat,FText * OutErrorMessage=nullptr) const
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298835"></a>

## UTextureRenderTarget::CanConvertToTexture

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 72 · prototype

```
bool UTextureRenderTarget::CanConvertToTexture(FText * OutErrorMessage=nullptr) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357776)

Комментарий исходника

```
Validates that the UTextureRenderTarget can be converted to a UTexture (e.g. supported format, valid size, etc.)
@param OutErrorMessage - (Optional) If passed, will contain an error message in case conversion is impossible
@return True if render target can be converted to a texture
```

<a id="sym-1298836"></a>

## UTextureRenderTarget::GetTextureUClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 77 · prototype

```
TSubclassOf<UTexture> UTextureRenderTarget::GetTextureUClass() const
```

Явное объявление · строки 77–77

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298837"></a>

## UTextureRenderTarget::GetReadPixelsFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 92 · prototype

```
ERawImageFormat::Type UTextureRenderTarget::GetReadPixelsFormat(EPixelFormat PF,bool bIsVolume)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357779)

Комментарий исходника

```
get the variant of ReadPixels call that should be used
either BGRA8,RGBA32F,or RGBA16F
for FColor,FLinearColor, or Float16
```

<a id="sym-1298838"></a>

## UTextureRenderTarget::__anon62459aed0102

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 106 · function

```
UTextureRenderTarget::__anon62459aed0102(UTexture*)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Пустое тело функции.
```

<a id="sym-1298839"></a>

## UTextureRenderTarget::UpdateTexture

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 107 · prototype

```
bool UTextureRenderTarget::UpdateTexture(UTexture * InTexture,EConstructTextureFlags InFlags=CTF_Default,const TArray<uint8> * InAlphaOverride=nullptr,FOnTextureChangingDelegate InOnTextureChangingDelegate=OnTextureChangingDefault,FText * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357780)

<a id="sym-1298840"></a>

## UTextureRenderTarget::ConstructTexture

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 119 · prototype

```
UTexture * UTextureRenderTarget::ConstructTexture(UObject * InOuter,const FString & InNewTextureName,EObjectFlags InObjectFlags=RF_NoFlags,EConstructTextureFlags InFlags=CTF_Default,const TArray<uint8> * InAlphaOverride=nullptr,FText * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357781)

Комментарий исходника

```
Utility for creating a new UTexture from a UTextureRenderTarget. The method can fail if conversion is impossible
@param InOuter - Outer to use when constructing the new UTexture.
@param InNewTextureName - Name of new UTexture object.
@param InObjectFlags - Flags to apply to the new UTexture object
@param InFlags - Various control flags for operation (see EConstructTextureFlags)
@param InAlphaOverride - (Optional) the values here will become the alpha values in the resulting texture (8 bits alpha, regardless of the texture's format)
@param OutErrorMessage - (Optional) Error message in case of failure
@return New UTexture object.
```

<a id="sym-1298841"></a>

## UTextureRenderTarget::ValidateTextureFormatForConversionToTextureInternal

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget.h, строка 123 · prototype

```
ETextureSourceFormat UTextureRenderTarget::ValidateTextureFormatForConversionToTextureInternal(EPixelFormat InFormat,const TArrayView<const EPixelFormat> & InCompatibleFormats,FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357777)

<a id="sym-1298842"></a>

## GetPixelFormatFromRenderTargetFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 46 · function

```
EPixelFormat GetPixelFormatFromRenderTargetFormat(ETextureRenderTargetFormat RTFormat)
```

AST · строки 46–67

```
48 Выбор ветви — switch (RTFormat)
50   Ветка RTF_R8
50     Возвращает PF_G8
51   Ветка RTF_RG8
51     Возвращает PF_R8G8
52   Ветка RTF_RGBA8
52     Возвращает PF_B8G8R8A8
53   Ветка RTF_RGBA8_SRGB
53     Возвращает PF_B8G8R8A8
55   Ветка RTF_R16f
55     Возвращает PF_R16F
56   Ветка RTF_RG16f
56     Возвращает PF_G16R16F
57   Ветка RTF_RGBA16f
57     Возвращает PF_FloatRGBA
59   Ветка RTF_R32f
59     Возвращает PF_R32_FLOAT
60   Ветка RTF_RG32f
60     Возвращает PF_G32R32F
61   Ветка RTF_RGBA32f
61     Возвращает PF_A32B32G32R32F
62   Ветка RTF_RGB10A2
62     Возвращает PF_A2B10G10R10
65 Вызывает ensureMsgf(false, TEXT("Unhandled ETextureRenderTargetFormat entry %u"), (uint32)RTFormat)
66 Возвращает PF_Unknown
```

<a id="sym-1298843"></a>

## GetNumFromRenderTargetSampleCount

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 80 · function

```
int32 GetNumFromRenderTargetSampleCount(ETextureRenderTargetSampleCount InSampleCount)
```

AST · строки 80–93

```
82 Выбор ветви — switch (InSampleCount)
84   Ветка ETextureRenderTargetSampleCount::RTSC_1
84     Возвращает 1 << 0
85   Ветка ETextureRenderTargetSampleCount::RTSC_2
85     Возвращает 1 << 1
86   Ветка ETextureRenderTargetSampleCount::RTSC_4
86     Возвращает 1 << 2
87   Ветка ETextureRenderTargetSampleCount::RTSC_8
87     Возвращает 1 << 3
89   Ветка default
90     Вызывает ensureMsgf(false, TEXT("Unhandled ETextureRenderTargetSampleCount entry %u"), (uint32)InSampleCount)
91     Возвращает 1
```

<a id="sym-1298844"></a>

## UTextureRenderTarget2D::InitCustomFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 183 · prototype

```
void UTextureRenderTarget2D::InitCustomFormat(uint32 InSizeX,uint32 InSizeY,EPixelFormat InOverrideFormat,bool bInForceLinearGamma)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357800)

Комментарий исходника

```
Initialize the settings needed to create a render target texture
and create its resource
@param	InSizeX - width of the texture
@param	InSizeY - height of the texture
@param	InFormat - format of the texture
@param	bInForceLinearGame - forces render target to use linear gamma space
```

<a id="sym-1298845"></a>

## UTextureRenderTarget2D::InitAutoFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 186 · prototype

```
void UTextureRenderTarget2D::InitAutoFormat(uint32 InSizeX,uint32 InSizeY)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357801)

Комментарий исходника

```
Initializes the render target, the format will be derived from the value of bHDR.
```

<a id="sym-1298846"></a>

## UTextureRenderTarget2D::ResizeTarget

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 189 · prototype

```
void UTextureRenderTarget2D::ResizeTarget(uint32 InSizeX,uint32 InSizeY)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357802)

Комментарий исходника

```
Resizes the render target without recreating the FTextureResource.  Will not flush commands unless the render target resource doesnt exist
```

<a id="sym-1298847"></a>

## UTextureRenderTarget2D::ConstructTexture2D

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 200 · prototype

```
UTexture2D * UTextureRenderTarget2D::ConstructTexture2D(UObject * InOuter,const FString & InNewTextureName,EObjectFlags InObjectFlags,uint32 InFlags=CTF_Default,TArray<uint8> * InAlphaOverride=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357811)

Комментарий исходника

```
Utility for creating a new UTexture2D from a UTextureRenderTarget2D
@param InOuter - Outer to use when constructing the new UTexture2D.
@param InNewTextureName - Name of new UTexture2D object.
@param InObjectFlags - Flags to apply to the new UTexture2D object
@param InFlags - Various control flags for operation (see EConstructTextureFlags)
@param InAlphaOverride - If specified, the values here will become the alpha values in the resulting texture
@return New UTexture2D object.
```

<a id="sym-1298848"></a>

## UTextureRenderTarget2D::GetTextureFormatForConversionToTexture2D

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 203 · prototype

```
ETextureSourceFormat UTextureRenderTarget2D::GetTextureFormatForConversionToTexture2D() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357812)

<a id="sym-1298849"></a>

## UTextureRenderTarget2D::CanConvertToTexture

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 206 · prototype

```
bool UTextureRenderTarget2D::CanConvertToTexture(ETextureSourceFormat & OutTextureSourceFormat,EPixelFormat & OutPixelFormat,FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357814)

Комментарий исходника

```
~ Begin UTextureRenderTarget Interface
```

<a id="sym-1298850"></a>

## UTextureRenderTarget2D::GetTextureUClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 207 · prototype

```
TSubclassOf<UTexture> UTextureRenderTarget2D::GetTextureUClass() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357813)

<a id="sym-1298851"></a>

## UTextureRenderTarget2D::GetFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 208 · prototype

```
EPixelFormat UTextureRenderTarget2D::GetFormat() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357794)

<a id="sym-1298852"></a>

## UTextureRenderTarget2D::IsSRGB

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 209 · prototype

```
bool UTextureRenderTarget2D::IsSRGB() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357795)

<a id="sym-1298853"></a>

## UTextureRenderTarget2D::GetDisplayGamma

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 210 · prototype

```
float UTextureRenderTarget2D::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357829)

<a id="sym-1298854"></a>

## UTextureRenderTarget2D::GetRenderTargetTextureClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 211 · function

```
ETextureClass UTextureRenderTarget2D::GetRenderTargetTextureClass() const
```

AST · строки 211–211

```
211 Возвращает ETextureClass::TwoD
```

<a id="sym-1298855"></a>

## UTextureRenderTarget2D::UpdateTexture2D

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 222 · prototype

```
void UTextureRenderTarget2D::UpdateTexture2D(UTexture2D * InTexture2D,ETextureSourceFormat InTextureFormat,uint32 Flags=CTF_Default,TArray<uint8> * AlphaOverride=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357815)

Комментарий исходника

```
Utility for updating an existing UTexture2D from a TextureRenderTarget2D
@param InTexture2D					Texture which will contain the content of this render target after the call.
@param InTextureFormat				Format in which the texture should be stored.
@param Flags				Optional	Various control flags for operation (see EConstructTextureFlags)
@param AlphaOverride		Optional	If non-null, the values here will become the alpha values in the resulting texture
```

<a id="sym-1298856"></a>

## UTextureRenderTarget2D::DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 233 · prototype

```
UTextureRenderTarget2D::DECLARE_DELEGATE_OneParam(FTextureChangingDelegate,UTexture2D *)
```

Явное объявление · строки 233–233

```
Объявляет одноадресный делегат. Аргументы объявления — (FTextureChangingDelegate,UTexture2D *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1298857"></a>

## UTextureRenderTarget2D::UpdateTexture2D

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 237 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UTextureRenderTarget2D::UpdateTexture2D(UTexture2D * InTexture2D,ETextureSourceFormat InTextureFormat,uint32 Flags,TArray<uint8> * AlphaOverride,FTextureChangingDelegate TextureChangingDelegate)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357816)

<a id="sym-1298858"></a>

## UTextureRenderTarget2D::UpdateResourceImmediate

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 244 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UTextureRenderTarget2D::UpdateResourceImmediate(bool bClearRenderTarget=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357804)

Комментарий исходника

```
Updates (resolves) the render target texture immediately.
Optionally clears the contents of the render target to green.
```

<a id="sym-1298859"></a>

## UTextureRenderTarget2D::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 247 · function

```
float UTextureRenderTarget2D::GetSurfaceWidth() const
```

AST · строки 247–247

```
247 Возвращает (float)SizeX
```

<a id="sym-1298860"></a>

## UTextureRenderTarget2D::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 248 · function

```
float UTextureRenderTarget2D::GetSurfaceHeight() const
```

AST · строки 248–248

```
248 Возвращает (float)SizeY
```

<a id="sym-1298861"></a>

## UTextureRenderTarget2D::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 249 · function

```
float UTextureRenderTarget2D::GetSurfaceDepth() const
```

AST · строки 249–249

```
249 Возвращает 0
```

<a id="sym-1298862"></a>

## UTextureRenderTarget2D::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 250 · function

```
uint32 UTextureRenderTarget2D::GetSurfaceArraySize() const
```

AST · строки 250–250

```
250 Возвращает 0
```

<a id="sym-1298863"></a>

## UTextureRenderTarget2D::CreateResource

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 251 · prototype

```
FTextureResource * UTextureRenderTarget2D::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357796)

<a id="sym-1298864"></a>

## UTextureRenderTarget2D::GetMaterialType

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 252 · prototype

```
EMaterialValueType UTextureRenderTarget2D::GetMaterialType() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357798)

<a id="sym-1298865"></a>

## UTextureRenderTarget2D::CalcTextureMemorySizeEnum

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 253 · prototype

```
uint32 UTextureRenderTarget2D::CalcTextureMemorySizeEnum(ETextureMipCount Enum) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357797)

<a id="sym-1298866"></a>

## UTextureRenderTarget2D::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 258 · prototype

```
void UTextureRenderTarget2D::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357806)

<a id="sym-1298867"></a>

## UTextureRenderTarget2D::Serialize

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 260 · prototype

```
void UTextureRenderTarget2D::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357807)

<a id="sym-1298868"></a>

## UTextureRenderTarget2D::PostLoad

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 261 · prototype

```
void UTextureRenderTarget2D::PostLoad()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357808)

<a id="sym-1298869"></a>

## UTextureRenderTarget2D::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 262 · prototype

```
void UTextureRenderTarget2D::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357799)

<a id="sym-1298870"></a>

## UTextureRenderTarget2D::GetDesc

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 263 · prototype

```
FString UTextureRenderTarget2D::GetDesc()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357809)

<a id="sym-1298871"></a>

## UTextureRenderTarget2D::GetNumMips

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 266 · function

```
int32 UTextureRenderTarget2D::GetNumMips() const
```

AST · строки 266–269

```
268 Возвращает NumMips
```

<a id="sym-1298872"></a>

## UTextureRenderTarget2D::GetSampleCount

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2D.h, строка 271 · prototype

```
ETextureRenderTargetSampleCount UTextureRenderTarget2D::GetSampleCount() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357810)

<a id="sym-1298873"></a>

## UTextureRenderTarget2DArray::Init

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 67 · prototype

```
void UTextureRenderTarget2DArray::Init(uint32 InSizeX,uint32 InSizeY,uint32 InSlices,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357834)

Комментарий исходника

```
Initialize the settings needed to create a render target texture and create its resource
@param	InSizeX - width of the texture
@param	InSizeY - height of the texture
@param	InSlices - slices of the texture
@param	InFormat - format of the texture
```

<a id="sym-1298874"></a>

## UTextureRenderTarget2DArray::InitAutoFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 70 · prototype

```
void UTextureRenderTarget2DArray::InitAutoFormat(uint32 InSizeX,uint32 InSizeY,uint32 InSlices)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357835)

Комментарий исходника

```
Initializes the render target, the format will be derived from the value of bHDR.
```

<a id="sym-1298875"></a>

## UTextureRenderTarget2DArray::UpdateResourceImmediate

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 72 · prototype

```
void UTextureRenderTarget2DArray::UpdateResourceImmediate(bool bClearRenderTarget)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357836)

<a id="sym-1298876"></a>

## UTextureRenderTarget2DArray::ConstructTexture2DArray

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 83 · prototype

```
class:UTexture2DArray * UTextureRenderTarget2DArray::ConstructTexture2DArray(UObject * InOuter,const FString & InNewTextureName,EObjectFlags InObjectFlags,uint32 InFlags=CTF_Default,TArray<uint8> * InAlphaOverride=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357846)

Комментарий исходника

```
Utility for creating a new UTexture2DArray from a UTextureRenderTarget2DArray
@param InOuter - Outer to use when constructing the new UTexture2DArray.
@param InNewTextureName - Name of new UTexture2DArray object.
@param InObjectFlags - Flags to apply to the new UTexture2DArray object
@param InFlags - Various control flags for operation (see EConstructTextureFlags)
@param InAlphaOverride - If specified, the values here will become the alpha values in the resulting texture
@return New UTexture2DArray object.
```

<a id="sym-1298877"></a>

## UTextureRenderTarget2DArray::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 86 · function

```
float UTextureRenderTarget2DArray::GetSurfaceWidth() const
```

AST · строки 86–86

```
86 Возвращает static_cast<float>(SizeX)
```

<a id="sym-1298878"></a>

## UTextureRenderTarget2DArray::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 87 · function

```
float UTextureRenderTarget2DArray::GetSurfaceHeight() const
```

AST · строки 87–87

```
87 Возвращает static_cast<float>(SizeY)
```

<a id="sym-1298879"></a>

## UTextureRenderTarget2DArray::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 88 · function

```
float UTextureRenderTarget2DArray::GetSurfaceDepth() const
```

AST · строки 88–88

```
88 Возвращает 0.0f
```

<a id="sym-1298880"></a>

## UTextureRenderTarget2DArray::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 89 · function

```
uint32 UTextureRenderTarget2DArray::GetSurfaceArraySize() const
```

AST · строки 89–89

```
89 Возвращает Slices
```

<a id="sym-1298881"></a>

## UTextureRenderTarget2DArray::CreateResource

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 90 · prototype

```
FTextureResource * UTextureRenderTarget2DArray::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357839)

<a id="sym-1298882"></a>

## UTextureRenderTarget2DArray::GetMaterialType

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 91 · prototype

```
EMaterialValueType UTextureRenderTarget2DArray::GetMaterialType() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357840)

<a id="sym-1298883"></a>

## UTextureRenderTarget2DArray::GetNumMips

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 94 · function

```
int32 UTextureRenderTarget2DArray::GetNumMips() const
```

AST · строки 94–97

```
96 Возвращает 1
```

<a id="sym-1298884"></a>

## UTextureRenderTarget2DArray::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 100 · prototype

```
void UTextureRenderTarget2DArray::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357841)

<a id="sym-1298885"></a>

## UTextureRenderTarget2DArray::PostLoad

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 102 · prototype

```
void UTextureRenderTarget2DArray::PostLoad()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357842)

<a id="sym-1298886"></a>

## UTextureRenderTarget2DArray::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 103 · prototype

```
void UTextureRenderTarget2DArray::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357838)

<a id="sym-1298887"></a>

## UTextureRenderTarget2DArray::GetDesc

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 104 · prototype

```
FString UTextureRenderTarget2DArray::GetDesc()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357843)

<a id="sym-1298888"></a>

## UTextureRenderTarget2DArray::CanConvertToTexture

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 108 · prototype

```
bool UTextureRenderTarget2DArray::CanConvertToTexture(ETextureSourceFormat & OutTextureSourceFormat,EPixelFormat & OutPixelFormat,FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357845)

Комментарий исходника

```
~ Begin UTextureRenderTarget Interface
```

<a id="sym-1298889"></a>

## UTextureRenderTarget2DArray::GetTextureUClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 109 · prototype

```
TSubclassOf<UTexture> UTextureRenderTarget2DArray::GetTextureUClass() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357844)

<a id="sym-1298890"></a>

## UTextureRenderTarget2DArray::GetFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 110 · prototype

```
EPixelFormat UTextureRenderTarget2DArray::GetFormat() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357832)

<a id="sym-1298891"></a>

## UTextureRenderTarget2DArray::IsSRGB

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 111 · prototype

```
bool UTextureRenderTarget2DArray::IsSRGB() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357833)

<a id="sym-1298892"></a>

## UTextureRenderTarget2DArray::GetDisplayGamma

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 112 · prototype

```
float UTextureRenderTarget2DArray::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357853)

<a id="sym-1298893"></a>

## UTextureRenderTarget2DArray::GetRenderTargetTextureClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTarget2DArray.h, строка 113 · function

```
ETextureClass UTextureRenderTarget2DArray::GetRenderTargetTextureClass() const
```

AST · строки 113–113

```
113 Возвращает ETextureClass::Array
```

<a id="sym-1298894"></a>

## UTextureRenderTargetCube::Init

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 66 · prototype

```
void UTextureRenderTargetCube::Init(uint32 InSizeX,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357860)

Комментарий исходника

```
Initialize the settings needed to create a render target texture
and create its resource
@param	InSizeX - width of the texture
@param	InFormat - format of the texture
```

<a id="sym-1298895"></a>

## UTextureRenderTargetCube::InitAutoFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 69 · prototype

```
void UTextureRenderTargetCube::InitAutoFormat(uint32 InSizeX)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357861)

Комментарий исходника

```
Initializes the render target, the format will be derived from the value of bHDR.
```

<a id="sym-1298896"></a>

## UTextureRenderTargetCube::UpdateResourceImmediate

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 71 · prototype

```
void UTextureRenderTargetCube::UpdateResourceImmediate(bool bClearRenderTarget=true)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357862)

<a id="sym-1298897"></a>

## UTextureRenderTargetCube::ConstructTextureCube

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 82 · prototype

```
class:UTextureCube * UTextureRenderTargetCube::ConstructTextureCube(UObject * InOuter,const FString & InNewTextureName,EObjectFlags InObjectFlags,uint32 InFlags=CTF_Default,TArray<uint8> * InAlphaOverride=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357872)

Комментарий исходника

```
Utility for creating a new UTextureCube from a UTextureRenderTargetCube
@param InOuter - Outer to use when constructing the new UTextureCube.
@param InNewTextureName - Name of new UTextureCube object.
@param InObjectFlags - Flags to apply to the new UTextureCube object
@param InFlags - Various control flags for operation (see EConstructTextureFlags)
@param InAlphaOverride - If specified, the values here will become the alpha values in the resulting texture
@return New UTextureCube object.
```

<a id="sym-1298898"></a>

## UTextureRenderTargetCube::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 85 · function

```
float UTextureRenderTargetCube::GetSurfaceWidth() const
```

AST · строки 85–85

```
85 Возвращает static_cast<float>(SizeX)
```

<a id="sym-1298899"></a>

## UTextureRenderTargetCube::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 88 · function

```
float UTextureRenderTargetCube::GetSurfaceHeight() const
```

AST · строки 88–88

```
88 Возвращает static_cast<float>(SizeX)
```

<a id="sym-1298900"></a>

## UTextureRenderTargetCube::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 89 · function

```
float UTextureRenderTargetCube::GetSurfaceDepth() const
```

AST · строки 89–89

```
89 Возвращает 0.0f
```

<a id="sym-1298901"></a>

## UTextureRenderTargetCube::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 90 · function

```
uint32 UTextureRenderTargetCube::GetSurfaceArraySize() const
```

AST · строки 90–90

```
90 Возвращает 6
```

<a id="sym-1298902"></a>

## UTextureRenderTargetCube::CreateResource

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 91 · prototype

```
FTextureResource * UTextureRenderTargetCube::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357865)

<a id="sym-1298903"></a>

## UTextureRenderTargetCube::GetMaterialType

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 92 · prototype

```
EMaterialValueType UTextureRenderTargetCube::GetMaterialType() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357866)

<a id="sym-1298904"></a>

## UTextureRenderTargetCube::GetNumMips

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 95 · function

```
int32 UTextureRenderTargetCube::GetNumMips() const
```

AST · строки 95–98

```
97 Возвращает NumMips
```

<a id="sym-1298905"></a>

## UTextureRenderTargetCube::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 101 · prototype

```
void UTextureRenderTargetCube::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357867)

<a id="sym-1298906"></a>

## UTextureRenderTargetCube::PostLoad

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 103 · prototype

```
void UTextureRenderTargetCube::PostLoad()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357868)

<a id="sym-1298907"></a>

## UTextureRenderTargetCube::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 104 · prototype

```
void UTextureRenderTargetCube::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357864)

<a id="sym-1298908"></a>

## UTextureRenderTargetCube::GetDesc

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 105 · prototype

```
FString UTextureRenderTargetCube::GetDesc()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357869)

<a id="sym-1298909"></a>

## UTextureRenderTargetCube::CanConvertToTexture

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 109 · prototype

```
bool UTextureRenderTargetCube::CanConvertToTexture(ETextureSourceFormat & OutTextureSourceFormat,EPixelFormat & OutPixelFormat,FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357871)

Комментарий исходника

```
~ Begin UTextureRenderTarget Interface
```

<a id="sym-1298910"></a>

## UTextureRenderTargetCube::GetTextureUClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 110 · prototype

```
TSubclassOf<UTexture> UTextureRenderTargetCube::GetTextureUClass() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357870)

<a id="sym-1298911"></a>

## UTextureRenderTargetCube::GetFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 111 · prototype

```
EPixelFormat UTextureRenderTargetCube::GetFormat() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357858)

<a id="sym-1298912"></a>

## UTextureRenderTargetCube::IsSRGB

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 112 · prototype

```
bool UTextureRenderTargetCube::IsSRGB() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357859)

<a id="sym-1298913"></a>

## UTextureRenderTargetCube::GetDisplayGamma

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 113 · prototype

```
float UTextureRenderTargetCube::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357879)

<a id="sym-1298914"></a>

## UTextureRenderTargetCube::GetRenderTargetTextureClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetCube.h, строка 114 · function

```
ETextureClass UTextureRenderTargetCube::GetRenderTargetTextureClass() const
```

AST · строки 114–114

```
114 Возвращает ETextureClass::Cube
```

<a id="sym-1298915"></a>

## UTextureRenderTargetVolume::Init

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 66 · prototype

```
void UTextureRenderTargetVolume::Init(uint32 InSizeX,uint32 InSizeY,uint32 InSizeZ,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357886)

Комментарий исходника

```
Initialize the settings needed to create a render target texture
and create its resource
@param	InSizeX - width of the texture
@param	InFormat - format of the texture
```

<a id="sym-1298916"></a>

## UTextureRenderTargetVolume::InitAutoFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 69 · prototype

```
void UTextureRenderTargetVolume::InitAutoFormat(uint32 InSizeX,uint32 InSizeY,uint32 InSizeZ)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357887)

Комментарий исходника

```
Initializes the render target, the format will be derived from the value of bHDR.
```

<a id="sym-1298917"></a>

## UTextureRenderTargetVolume::UpdateResourceImmediate

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 71 · prototype

```
void UTextureRenderTargetVolume::UpdateResourceImmediate(bool bClearRenderTarget)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357888)

<a id="sym-1298918"></a>

## UTextureRenderTargetVolume::ConstructTextureVolume

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 82 · prototype

```
class:UVolumeTexture * UTextureRenderTargetVolume::ConstructTextureVolume(UObject * InOuter,const FString & InNewTextureName,EObjectFlags InObjectFlags,uint32 InFlags=CTF_Default,TArray<uint8> * InAlphaOverride=nullptr)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357898)

Комментарий исходника

```
Utility for creating a new UVolumeTexture from a UTextureRenderTargetVolume
@param InOuter - Outer to use when constructing the new UVolumeTexture.
@param InNewTextureName - Name of new UVolumeTexture object.
@param InObjectFlags - Flags to apply to the new UVolumeTexture object
@param InFlags - Various control flags for operation (see EConstructTextureFlags)
@param InAlphaOverride - If specified, the values here will become the alpha values in the resulting texture
@return New UVolumeTexture object.
```

<a id="sym-1298919"></a>

## UTextureRenderTargetVolume::GetSurfaceWidth

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 85 · function

```
float UTextureRenderTargetVolume::GetSurfaceWidth() const
```

AST · строки 85–85

```
85 Возвращает static_cast<float>(SizeX)
```

<a id="sym-1298920"></a>

## UTextureRenderTargetVolume::GetSurfaceHeight

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 86 · function

```
float UTextureRenderTargetVolume::GetSurfaceHeight() const
```

AST · строки 86–86

```
86 Возвращает static_cast<float>(SizeY)
```

<a id="sym-1298921"></a>

## UTextureRenderTargetVolume::GetSurfaceDepth

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 87 · function

```
float UTextureRenderTargetVolume::GetSurfaceDepth() const
```

AST · строки 87–87

```
87 Возвращает static_cast<float>(SizeZ)
```

<a id="sym-1298922"></a>

## UTextureRenderTargetVolume::GetSurfaceArraySize

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 88 · function

```
uint32 UTextureRenderTargetVolume::GetSurfaceArraySize() const
```

AST · строки 88–88

```
88 Возвращает 0
```

<a id="sym-1298923"></a>

## UTextureRenderTargetVolume::CreateResource

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 89 · prototype

```
FTextureResource * UTextureRenderTargetVolume::CreateResource()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357891)

<a id="sym-1298924"></a>

## UTextureRenderTargetVolume::GetMaterialType

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 90 · prototype

```
EMaterialValueType UTextureRenderTargetVolume::GetMaterialType() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357892)

<a id="sym-1298925"></a>

## UTextureRenderTargetVolume::GetNumMips

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 93 · function

```
int32 UTextureRenderTargetVolume::GetNumMips() const
```

AST · строки 93–96

```
95 Возвращает 1
```

<a id="sym-1298926"></a>

## UTextureRenderTargetVolume::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 99 · prototype

```
void UTextureRenderTargetVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357893)

<a id="sym-1298927"></a>

## UTextureRenderTargetVolume::PostLoad

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 101 · prototype

```
void UTextureRenderTargetVolume::PostLoad()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357894)

<a id="sym-1298928"></a>

## UTextureRenderTargetVolume::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 102 · prototype

```
void UTextureRenderTargetVolume::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1358.md#sym-1357890)

<a id="sym-1298929"></a>

## UTextureRenderTargetVolume::GetDesc

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 103 · prototype

```
FString UTextureRenderTargetVolume::GetDesc()
```

[Разбор связанной реализации](symbols-1358.md#sym-1357895)

<a id="sym-1298930"></a>

## UTextureRenderTargetVolume::CanConvertToTexture

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 107 · prototype

```
bool UTextureRenderTargetVolume::CanConvertToTexture(ETextureSourceFormat & OutTextureSourceFormat,EPixelFormat & OutPixelFormat,FText * OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357897)

Комментарий исходника

```
~ Begin UTextureRenderTarget Interface
```

<a id="sym-1298931"></a>

## UTextureRenderTargetVolume::GetTextureUClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 108 · prototype

```
TSubclassOf<UTexture> UTextureRenderTargetVolume::GetTextureUClass() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357896)

<a id="sym-1298932"></a>

## UTextureRenderTargetVolume::GetFormat

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 109 · prototype

```
EPixelFormat UTextureRenderTargetVolume::GetFormat() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357884)

<a id="sym-1298933"></a>

## UTextureRenderTargetVolume::IsSRGB

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 110 · prototype

```
bool UTextureRenderTargetVolume::IsSRGB() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357885)

<a id="sym-1298934"></a>

## UTextureRenderTargetVolume::GetDisplayGamma

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 111 · prototype

```
float UTextureRenderTargetVolume::GetDisplayGamma() const
```

[Разбор связанной реализации](symbols-1358.md#sym-1357906)

<a id="sym-1298935"></a>

## UTextureRenderTargetVolume::GetRenderTargetTextureClass

Source/Runtime/Engine/Classes/Engine/TextureRenderTargetVolume.h, строка 112 · function

```
ETextureClass UTextureRenderTargetVolume::GetRenderTargetTextureClass() const
```

AST · строки 112–112

```
112 Возвращает ETextureClass::Volume
```

<a id="sym-1298936"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(TextureStreamingBuild,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1298937"></a>

## FStreamingRenderAssetPrimitiveInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 38 · prototype

```
FStreamingRenderAssetPrimitiveInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1298938"></a>

## FStreamingRenderAssetPrimitiveInfo::FStreamingRenderAssetPrimitiveInfo

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 72 · function

```
FStreamingRenderAssetPrimitiveInfo::FStreamingRenderAssetPrimitiveInfo()
```

AST · строки 72–80

```
72 Инициализирует — : RenderAsset(nullptr), Bounds(ForceInit), TexelFactor(1.0f), PackedRelativeBox(0), bAllowInvalidTexelFactorWhenUnregistered(false), bAffectedByComponentScale(true)
79 Пустое тело функции.
```

<a id="sym-1298939"></a>

## FStreamingRenderAssetPrimitiveInfo::FStreamingRenderAssetPrimitiveInfo

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 82 · function

```
FStreamingRenderAssetPrimitiveInfo::FStreamingRenderAssetPrimitiveInfo(UStreamableRenderAsset * InAsset,const FBoxSphereBounds & InBounds,float InTexelFactor,uint32 InPackedRelativeBox=0,bool bInAllowInvalidTexelFactorWhenUnregistered=false,bool bInAffectedByComponentScale=true)
```

AST · строки 82–96

```
88 Инициализирует — : RenderAsset(InAsset), Bounds(InBounds), TexelFactor(InTexelFactor), PackedRelativeBox(InPackedRelativeBox), bAllowInvalidTexelFactorWhenUnregistered(bInAllowInvalidTexelFactorWhenUnregistered), bAffectedByComponentScale(bInAffectedByComponentScale)
95 Пустое тело функции.
```

<a id="sym-1298940"></a>

## FStreamingRenderAssetPrimitiveInfo::CanBeStreamedByDistance

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 98 · function

```
bool FStreamingRenderAssetPrimitiveInfo::CanBeStreamedByDistance(bool bOwningCompRegistered) const
```

AST · строки 98–103

```
100 Возвращает (TexelFactor > UE_SMALL_NUMBER || (!bOwningCompRegistered && bAllowInvalidTexelFactorWhenUnregistered)) && (Bounds.SphereRadius > UE_SMALL_NUMBER || !bOwningCompRegistered) && ensure(FMath::IsFinite(TexelFactor))
```

<a id="sym-1298941"></a>

## ITextureStreamingContainer::InitializeTextureStreamingContainer

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 115 · prototype

```
void ITextureStreamingContainer::InitializeTextureStreamingContainer(uint32 InPackedTextureStreamingQualityLevelFeatureLevel)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1298942"></a>

## ITextureStreamingContainer::RegisterStreamableTexture

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 116 · prototype

```
uint16 ITextureStreamingContainer::RegisterStreamableTexture(UTexture * InTexture)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1298943"></a>

## ITextureStreamingContainer::GetStreamableTexture

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 117 · function

```
bool ITextureStreamingContainer::GetStreamableTexture(uint16 InTextureIndex,FString & OutTextureName,FGuid & OutTextureGuid) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–117

```
117 Возвращает false
```

<a id="sym-1298944"></a>

## FStreamingTextureBuildInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 130 · prototype

```
FStreamingTextureBuildInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1298945"></a>

## FStreamingTextureBuildInfo::FStreamingTextureBuildInfo

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 156 · function

```
FStreamingTextureBuildInfo::FStreamingTextureBuildInfo()
```

AST · строки 156–161

```
156 Инициализирует — : PackedRelativeBox(0), TextureLevelIndex(0), TexelFactor(0)
160 Пустое тело функции.
```

<a id="sym-1298946"></a>

## FStreamingTextureBuildInfo::PackFrom

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 171 · prototype

```
void FStreamingTextureBuildInfo::PackFrom(ITextureStreamingContainer * TextureStreamingContainer,const FBoxSphereBounds & RefBounds,const FStreamingRenderAssetPrimitiveInfo & Info)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355911)

Комментарий исходника

```
Set this struct to match the unpacked params.

@param	TextureStreamingContainer	[in,out]	Contains the list of registered streamable textures referred by components.
@param	RefBounds					[in]		The reference bounds used to compute the packed relative box.
@param	Info						[in]		The unpacked params.
```

<a id="sym-1298947"></a>

## FStreamingTextureBuildInfo::ComputeHash

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 174 · prototype

```
uint32 FStreamingTextureBuildInfo::ComputeHash() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355912)

Комментарий исходника

```
Returns hash of content.
```

<a id="sym-1298948"></a>

## FPrimitiveMaterialInfo::FPrimitiveMaterialInfo

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 189 · function

```
FPrimitiveMaterialInfo::FPrimitiveMaterialInfo()
```

AST · строки 189–189

```
189 Инициализирует — : Material(nullptr), UVChannelData(nullptr), PackedRelativeBox(0)
189 Пустое тело функции.
```

<a id="sym-1298949"></a>

## FPrimitiveMaterialInfo::IsValid

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 200 · function

```
bool FPrimitiveMaterialInfo::IsValid() const
```

AST · строки 200–200

```
200 Возвращает Material && UVChannelData && PackedRelativeBox != 0
```

<a id="sym-1298950"></a>

## FStreamingTextureLevelContext::FTextureBoundState::FTextureBoundState

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 241 · function

```
FStreamingTextureLevelContext::FTextureBoundState::FTextureBoundState()
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1298951"></a>

## FStreamingTextureLevelContext::FTextureBoundState::FTextureBoundState

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 243 · function

```
FStreamingTextureLevelContext::FTextureBoundState::FTextureBoundState(UTexture * InTexture)
```

AST · строки 243–243

```
243 Инициализирует — : BuildDataTimestamp(0), BuildDataIndex(0), Texture(InTexture)
243 Пустое тело функции.
```

<a id="sym-1298952"></a>

## FStreamingTextureLevelContext::GetBuildDataIndexRef

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 264 · prototype

```
int32 * FStreamingTextureLevelContext::GetBuildDataIndexRef(UTexture * Texture,bool bForceUpdate=false)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355923)

<a id="sym-1298953"></a>

## FStreamingTextureLevelContext::UpdateQualityAndFeatureLevel

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 265 · prototype

```
void FStreamingTextureLevelContext::UpdateQualityAndFeatureLevel(EMaterialQualityLevel::Type InQualityLevel,ERHIFeatureLevel::Type InFeatureLevel,const ULevel * InLevel=nullptr)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355918)

<a id="sym-1298954"></a>

## FStreamingTextureLevelContext::FStreamingTextureLevelContext

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 270 · prototype

```
FStreamingTextureLevelContext::FStreamingTextureLevelContext(EMaterialQualityLevel::Type InQualityLevel,const ULevel * InLevel=nullptr,const TMap<FGuid,int32> * InTextureGuidToLevelIndex=nullptr)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355916)

Комментарий исходника

```
Needs InLevel to use precomputed data from
```

<a id="sym-1298955"></a>

## FStreamingTextureLevelContext::FStreamingTextureLevelContext

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 271 · prototype

```
FStreamingTextureLevelContext::FStreamingTextureLevelContext(EMaterialQualityLevel::Type InQualityLevel,ERHIFeatureLevel::Type InFeatureLevel,bool InUseRelativeBoxes)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355915)

<a id="sym-1298956"></a>

## FStreamingTextureLevelContext::FStreamingTextureLevelContext

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 272 · prototype

```
FStreamingTextureLevelContext::FStreamingTextureLevelContext(EMaterialQualityLevel::Type InQualityLevel,const UPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355913)

<a id="sym-1298957"></a>

## FStreamingTextureLevelContext::FStreamingTextureLevelContext

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 273 · prototype

```
FStreamingTextureLevelContext::FStreamingTextureLevelContext(EMaterialQualityLevel::Type InQualityLevel,const IPrimitiveComponent * Primitive)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355914)

<a id="sym-1298958"></a>

## FStreamingTextureLevelContext::~FStreamingTextureLevelContext

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 274 · prototype

```
FStreamingTextureLevelContext::~FStreamingTextureLevelContext()
```

[Разбор связанной реализации](symbols-1356.md#sym-1355921)

<a id="sym-1298959"></a>

## FStreamingTextureLevelContext::SetForceNoUseBuiltData

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 276 · function

```
void FStreamingTextureLevelContext::SetForceNoUseBuiltData(bool bValue)
```

Выполняет присваивание bForceNoUseBuiltData из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–276

```
276 Записывает в bForceNoUseBuiltData значение bValue
```

<a id="sym-1298960"></a>

## FStreamingTextureLevelContext::GetStreamingRenderAssetInfoWithNULLRemoval

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 278 · prototype

```
TArray<FStreamingRenderAssetPrimitiveInfo> FStreamingTextureLevelContext::GetStreamingRenderAssetInfoWithNULLRemoval(const IPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355919)

<a id="sym-1298961"></a>

## FStreamingTextureLevelContext::UpdateContext

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 280 · prototype

```
void FStreamingTextureLevelContext::UpdateContext(EMaterialQualityLevel::Type InQualityLevel,const ULevel * InLevel,const TMap<FGuid,int32> * InTextureGuidToLevelIndex)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355917)

<a id="sym-1298962"></a>

## FStreamingTextureLevelContext::BindBuildData

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 281 · prototype

```
void FStreamingTextureLevelContext::BindBuildData(const TArray<FStreamingTextureBuildInfo> * PreBuiltData)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355922)

<a id="sym-1298963"></a>

## FStreamingTextureLevelContext::ProcessMaterial

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 282 · prototype

```
void FStreamingTextureLevelContext::ProcessMaterial(const FBoxSphereBounds & ComponentBounds,const FPrimitiveMaterialInfo & MaterialData,float ComponentScaling,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingTextures,bool bIsComponentBuildDataValid=false)
```

[Разбор связанной реализации](symbols-1356.md#sym-1355924)

<a id="sym-1298964"></a>

## FStreamingTextureLevelContext::ProcessMaterial

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 284 · function

```
void FStreamingTextureLevelContext::ProcessMaterial(const FBoxSphereBounds & ComponentBounds,const FPrimitiveMaterialInfo & MaterialData,float ComponentScaling,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingTextures,bool bIsComponentBuildDataValid,const UPrimitiveComponent * DebugComponent)
```

Передаёт управление ProcessMaterial с аргументами ComponentBounds, MaterialData, ComponentScaling, OutStreamingTextures, bIsComponentBuildDataValid. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает ProcessMaterial(ComponentBounds, MaterialData, ComponentScaling, OutStreamingTextures, bIsComponentBuildDataValid)
```

<a id="sym-1298965"></a>

## FStreamingTextureLevelContext::CanUseTextureStreamingBuiltData

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 289 · prototype

```
bool FStreamingTextureLevelContext::CanUseTextureStreamingBuiltData() const
```

[Разбор связанной реализации](symbols-1356.md#sym-1355920)

<a id="sym-1298966"></a>

## FStreamingTextureLevelContext::GetQualityLevel

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 291 · function

```
EMaterialQualityLevel::Type FStreamingTextureLevelContext::GetQualityLevel()
```

AST · строки 291–291

```
291 Возвращает QualityLevel
```

<a id="sym-1298967"></a>

## FStreamingTextureLevelContext::GetFeatureLevel

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 292 · function

```
ERHIFeatureLevel::Type FStreamingTextureLevelContext::GetFeatureLevel()
```

AST · строки 292–292

```
292 Возвращает FeatureLevel
```

<a id="sym-1298968"></a>

## BuildActorTextureStreamingData

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 321 · prototype

```
void BuildActorTextureStreamingData(AActor * InActor,EMaterialQualityLevel::Type InQualityLevel,ERHIFeatureLevel::Type InFeatureLevel)
```

Комментарий исходника

```
Build the texture streaming component data for an actor and save common data in a UActorTextureStreamingBuildDataComponent.
```

<a id="sym-1298969"></a>

## BuildLevelTextureStreamingComponentDataFromActors

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 324 · prototype

```
bool BuildLevelTextureStreamingComponentDataFromActors(ULevel * InLevel)
```

Комментарий исходника

```
Build the texture streaming component data for a level based on actor's UActorTextureStreamingBuildDataComponent.
```

<a id="sym-1298970"></a>

## GetTextureIsStreamable

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 327 · prototype

```
bool GetTextureIsStreamable(const UTexture & Texture)
```

Комментарий исходника

```
Resolves whether a texture is streamable independent of compression speed, and avoids unnecessary build settings generation work.
```

<a id="sym-1298971"></a>

## GetTextureIsStreamableOnPlatform

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 330 · prototype

```
bool GetTextureIsStreamableOnPlatform(const UTexture & Texture,const ITargetPlatform & TargetPlatform)
```

Комментарий исходника

```
Resolves whether a texture is streamable on the given platform, independent of compression speed, and avoids unnecessary build settings generation work.
```

<a id="sym-1298972"></a>

## BuildTextureStreamingComponentData

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 334 · prototype

```
bool BuildTextureStreamingComponentData(UWorld * InWorld,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,bool bFullRebuild,FSlowTask & BuildTextureStreamingTask)
```

Комментарий исходника

```
Build the shaders required for the texture streaming build. Returns whether or not the action was successful.
```

<a id="sym-1298973"></a>

## CheckTextureStreamingBuildValidity

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 337 · prototype

```
void CheckTextureStreamingBuildValidity(UWorld * InWorld)
```

Комментарий исходника

```
Check if the lighting build is dirty. Updates the needs rebuild status of the level and world.
```

<a id="sym-1298974"></a>

## PackRelativeBox

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 339 · prototype

```
uint32 PackRelativeBox(const FVector & RefOrigin,const FVector & RefExtent,const FVector & Origin,const FVector & Extent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1298975"></a>

## PackRelativeBox

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 340 · prototype

```
uint32 PackRelativeBox(const FBox & RefBox,const FBox & Box)
```

Реализация для этой записи пока не установлена.

<a id="sym-1298976"></a>

## UnpackRelativeBox

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 341 · prototype

```
void UnpackRelativeBox(const FBoxSphereBounds & InRefBounds,uint32 InPackedRelBox,FBoxSphereBounds & OutBounds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1298977"></a>

## ResetAverageRequiredTexturePoolSize

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 347 · prototype

```
void ResetAverageRequiredTexturePoolSize()
```

Комментарий исходника

```
Reset the history of the value returned by GetAverageRequiredTexturePoolSize()
```

<a id="sym-1298978"></a>

## GetAverageRequiredTexturePoolSize

Source/Runtime/Engine/Classes/Engine/TextureStreamingTypes.h, строка 357 · prototype

```
int64 GetAverageRequiredTexturePoolSize()
```

Комментарий исходника

```
Returns the average value of the required texture pool "r.streaming.PoolSize" since engine start or since the last ResetAverageRequiredTexturePoolSize().
This value gives the perfect value for "r.streaming.PoolSize" so that the streamer would always have enough memory to stream in everything.
The requirements are different depending on whether GPoolSizeVRAMPercentage > 0 or not.
When GPoolSizeVRAMPercentage > 0, the non streaming mips are not accounted in the required pool size since StreamingPool = Min(TexturePool, GPoolSizeVRAMPercentage * VRAM - RenderTargets - NonStreamingTexture)
This means that the StreamingPool = TexturePool, unless there is not enough VRAM
Otherwise, when GPoolSizeVRAMPercentage == 0, StreamingPool = TexturePool - NonStreamingTexture. In which case "r.streaming.PoolSize" must account for the size of NonStreamingTexture
```

<a id="sym-1298979"></a>

## UTimecodeProvider::FetchTimecode

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 57 · function

```
bool UTimecodeProvider::FetchTimecode(FQualifiedFrameTime & OutFrameTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-1298980"></a>

## UTimecodeProvider::FetchAndUpdate

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 64 · function

```
void UTimecodeProvider::FetchAndUpdate()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1298981"></a>

## UTimecodeProvider::GetQualifiedFrameTime

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 71 · prototype

```
FQualifiedFrameTime UTimecodeProvider::GetQualifiedFrameTime() const
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298982"></a>

## UTimecodeProvider::GetDelayedQualifiedFrameTime

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 78 · prototype

```
FQualifiedFrameTime UTimecodeProvider::GetDelayedQualifiedFrameTime() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326781)

Комментарий исходника

```
Return current frame time with FrameDelay applied.
Only assume valid when GetSynchronizationState() returns Synchronized.
```

<a id="sym-1298983"></a>

## UTimecodeProvider::GetTimecode

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 82 · prototype

```
FTimecode UTimecodeProvider::GetTimecode() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326782)

Комментарий исходника

```
Return the frame time converted into a timecode value.
```

<a id="sym-1298984"></a>

## UTimecodeProvider::GetDelayedTimecode

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 86 · prototype

```
FTimecode UTimecodeProvider::GetDelayedTimecode() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326783)

Комментарий исходника

```
Return the delayed frame time converted into a timecode value.
```

<a id="sym-1298985"></a>

## UTimecodeProvider::GetFrameRate

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 90 · function

```
FFrameRate UTimecodeProvider::GetFrameRate() const
```

AST · строки 90–90

```
90 Возвращает GetQualifiedFrameTime().Rate
```

<a id="sym-1298986"></a>

## UTimecodeProvider::GetSynchronizationState

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 94 · prototype

```
ETimecodeProviderSynchronizationState UTimecodeProvider::GetSynchronizationState() const
```

Явное объявление · строки 94–94

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298987"></a>

## UTimecodeProvider::Initialize

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 98 · prototype

```
bool UTimecodeProvider::Initialize(class UEngine * InEngine)
```

Явное объявление · строки 98–98

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298988"></a>

## UTimecodeProvider::Shutdown

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 101 · prototype

```
void UTimecodeProvider::Shutdown(class UEngine * InEngine)
```

Явное объявление · строки 101–101

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1298989"></a>

## UTimecodeProvider::SupportsAutoDetected

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 104 · function

```
bool UTimecodeProvider::SupportsAutoDetected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–107

```
106 Возвращает false
```

<a id="sym-1298990"></a>

## UTimecodeProvider::SetIsAutoDetected

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 110 · function

```
void UTimecodeProvider::SetIsAutoDetected(bool bInIsAutoDetected)
```

AST · строки 110–112

```
111 Пустое тело функции.
```

<a id="sym-1298991"></a>

## UTimecodeProvider::IsAutoDetected

Source/Runtime/Engine/Classes/Engine/TimecodeProvider.h, строка 115 · function

```
bool UTimecodeProvider::IsAutoDetected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-1298992"></a>

## FTTTrackBase::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 27 · prototype

```
FTTTrackBase::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1298993"></a>

## FTTTrackBase::operator ==

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 48 · prototype

```
bool FTTTrackBase::operator ==(const FTTTrackBase & T2) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358200)

Комментарий исходника

```
Determine if Tracks are the same
```

<a id="sym-1298994"></a>

## FTTTrackBase::FTTTrackBase

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 50 · function

```
FTTTrackBase::FTTTrackBase()
```

AST · строки 50–57

```
51 Инициализирует — : TrackName(NAME_None) , bIsExternalCurve(false) #if WITH_EDITORONLY_DATA , bIsExpanded(true) , bIsCurveViewSynchronized(true)
57 Пустое тело функции.
```

<a id="sym-1298995"></a>

## FTTTrackBase::~FTTTrackBase

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 59 · prototype

```
FTTTrackBase::~FTTTrackBase()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1298996"></a>

## FTTTrackBase::GetTrackName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 61 · function

```
FName FTTTrackBase::GetTrackName() const
```

AST · строки 61–61

```
61 Возвращает TrackName
```

<a id="sym-1298997"></a>

## FTTTrackBase::SetTrackName

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 62 · prototype

```
void FTTTrackBase::SetTrackName(FName NewTrackName,UTimelineTemplate * OwningTimeline)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358197)

<a id="sym-1298998"></a>

## FTTTrackId::FTTTrackId

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 70 · function

```
GENERATED_USTRUCT_BODY () FTTTrackId::FTTTrackId(int32 InType,int32 InIndex)
```

AST · строки 70–73

```
71 Инициализирует — : TrackType(InType) , TrackIndex(InIndex)
73 Пустое тело функции.
```

<a id="sym-1298999"></a>

## FTTTrackId::FTTTrackId

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 75 · function

```
FTTTrackId::FTTTrackId()
```

AST · строки 75–77

```
76 Инициализирует — : FTTTrackId(0, 0)
77 Пустое тело функции.
```

<a id="sym-1299000"></a>

## FTTEventTrack::operator ==

Source/Runtime/Engine/Classes/Engine/TimelineTemplate.h, строка 101 · prototype

```
bool FTTEventTrack::operator ==(const FTTEventTrack & T2) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358201)

Комментарий исходника

```
Determine if Tracks are the same
```

