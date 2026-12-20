# Записи 1370001–1371000

[По модулям](README.md) · [Предыдущий том](symbols-1370.md) · [Следующий том](symbols-1372.md)

<a id="sym-1370001"></a>

## FStripDataFlags::IsDataNeededForCookingStripped

Source/Runtime/Engine/Public/EngineUtils.h, строка 968 · function

```
bool FStripDataFlags::IsDataNeededForCookingStripped() const
```

AST · строки 968–971

```
970 Возвращает (GlobalStripFlags & static_cast<uint8>(FStripDataFlags::EStrippedData::NeededForCooking)) != 0
```

<a id="sym-1370002"></a>

## FStripDataFlags::IsClassDataStripped

Source/Runtime/Engine/Public/EngineUtils.h, строка 979 · function

```
bool FStripDataFlags::IsClassDataStripped(uint8 InFlags) const
```

AST · строки 979–982

```
981 Возвращает (ClassStripFlags & InFlags) != 0
```

<a id="sym-1370003"></a>

## VirtualTextureUtils::CheckAndReportInvalidUsage

Source/Runtime/Engine/Public/EngineUtils.h, строка 989 · prototype

```
void VirtualTextureUtils::CheckAndReportInvalidUsage(const UObject * Owner,const FName & PropertyName,const UTexture * Texture)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326870)

Комментарий исходника

```
Function that will test if the passed in texture is VT. If so, print to Messagelog that the property does not support VT textures
```

<a id="sym-1370004"></a>

## TExternalDirtyActorsTracker::TExternalDirtyActorsTracker

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 25 · function

```
TExternalDirtyActorsTracker::TExternalDirtyActorsTracker(const ULevel * InLevel,typename StoreType::OwnerType * InOwner)
```

AST · строки 25–32

```
26 Инициализирует — : Level(InLevel) , Owner(InOwner)
29 Вызывает UPackage::PackageDirtyStateChangedEvent.AddRaw(this, &TExternalDirtyActorsTracker::OnPackageDirtyStateChanged)
30 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &TExternalDirtyActorsTracker::OnObjectsReplaced)
31 Вызывает FEditorDelegates::OnEditorActorReplaced.AddRaw(this, &TExternalDirtyActorsTracker::OnEditorActorReplaced)
```

<a id="sym-1370005"></a>

## TExternalDirtyActorsTracker::~TExternalDirtyActorsTracker

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 34 · function

```
TExternalDirtyActorsTracker::~TExternalDirtyActorsTracker()
```

AST · строки 34–39

```
36 Вызывает UPackage::PackageDirtyStateChangedEvent.RemoveAll(this)
37 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
38 Вызывает FEditorDelegates::OnEditorActorReplaced.RemoveAll(this)
```

<a id="sym-1370006"></a>

## TExternalDirtyActorsTracker::GetDirtyActors

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 41 · function

```
const MapType & TExternalDirtyActorsTracker::GetDirtyActors() const
```

Границы Ctags · строки 41–41

```
41 Возвращает DirtyActors
```

<a id="sym-1370007"></a>

## TExternalDirtyActorsTracker::OnAddDirtyActor

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 44 · function

```
bool TExternalDirtyActorsTracker::OnAddDirtyActor(const TWeakObjectPtr<AActor> InActor)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-1370008"></a>

## TExternalDirtyActorsTracker::OnRemoveInvalidDirtyActor

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 45 · function

```
void TExternalDirtyActorsTracker::OnRemoveInvalidDirtyActor(const TWeakObjectPtr<AActor> InActor,ValueType & InValue)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1370009"></a>

## TExternalDirtyActorsTracker::OnRemoveNonDirtyActor

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 46 · function

```
void TExternalDirtyActorsTracker::OnRemoveNonDirtyActor(const TWeakObjectPtr<AActor> InActor,ValueType & InValue)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1370010"></a>

## TExternalDirtyActorsTracker::OnPackageDirtyStateChanged

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 49 · function

```
void TExternalDirtyActorsTracker::OnPackageDirtyStateChanged(UPackage * InPackage)
```

AST · строки 49–82

```
51 Если (AActor* Actor = AActor::FindActorInPackage(InPackage))
53   Если (ULevel* OuterLevel = Actor->GetTypedOuter<ULevel>())
55     Если (OuterLevel == Level)
57       Если (InPackage->IsDirty())
59         Если (OnAddDirtyActor(Actor))
61           Вызывает DirtyActors.Add(Actor, StoreType::Store(Owner, Actor))
64       Иначе
66         Объявляет — ValueType Value;
67         Если (DirtyActors.RemoveAndCopyValue(Actor, Value))
69           Если (IsValid(Actor))
71             Вызывает OnRemoveNonDirtyActor(Actor, Value)
73           Иначе
75             Вызывает OnRemoveInvalidDirtyActor(Actor, Value)
```

<a id="sym-1370011"></a>

## TExternalDirtyActorsTracker::OnObjectsReplaced

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 84 · function

```
void TExternalDirtyActorsTracker::OnObjectsReplaced(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

AST · строки 84–96

```
86 Перебор — for (const TPair<UObject*, UObject*>& Itr : OldToNewObjectMap)
88   Если (AActor* OldActor = Cast<AActor>(Itr.Key))
90     Если (AActor* NewActor = Cast<AActor>(Itr.Value))
92       Вызывает OnEditorActorReplaced(OldActor, NewActor)
```

<a id="sym-1370012"></a>

## TExternalDirtyActorsTracker::OnEditorActorReplaced

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 98 · function

```
void TExternalDirtyActorsTracker::OnEditorActorReplaced(AActor * InOldActor,AActor * InNewActor)
```

AST · строки 98–105

```
100 Объявляет — ValueType ValueToCopy;
101 Если (DirtyActors.RemoveAndCopyValue(InOldActor, ValueToCopy))
103   Вызывает DirtyActors.Add(InNewActor, ValueToCopy)
```

<a id="sym-1370013"></a>

## TExternalDirtyActorsTracker::GetStatId

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 108 · function

```
TStatId TExternalDirtyActorsTracker::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает TStatId()
```

<a id="sym-1370014"></a>

## TExternalDirtyActorsTracker::Tick

Source/Runtime/Engine/Public/ExternalDirtyActorsTracker.h, строка 113 · function

```
void TExternalDirtyActorsTracker::Tick(float DeltaTime)
```

AST · строки 113–131

```
115 Цикл — for (typename MapType::TIterator DirtyActorIt(DirtyActors); DirtyActorIt; ++DirtyActorIt)
117   Если (DirtyActorIt.Key().IsValid())
119     Если (!DirtyActorIt.Key().Get()->GetPackage()->IsDirty())
121       Вызывает OnRemoveNonDirtyActor(DirtyActorIt.Key(), DirtyActorIt.Value())
122       Вызывает DirtyActorIt.RemoveCurrent()
125   Иначе
125     Если (!DirtyActorIt.Key().IsValid(true))
127       Вызывает OnRemoveInvalidDirtyActor(DirtyActorIt.Key(), DirtyActorIt.Value())
128       Вызывает DirtyActorIt.RemoveCurrent()
```

<a id="sym-1370015"></a>

## FExternalPackageHelper::FRenameExternalObjectsHelperContext::FRenameExternalObjectsHelperContext

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 30 · prototype

```
FExternalPackageHelper::FRenameExternalObjectsHelperContext::FRenameExternalObjectsHelperContext()
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1370016"></a>

## FExternalPackageHelper::FRenameExternalObjectsHelperContext::FRenameExternalObjectsHelperContext

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 31 · prototype

```
FExternalPackageHelper::FRenameExternalObjectsHelperContext::FRenameExternalObjectsHelperContext(FRenameExternalObjectsHelperContext &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1370017"></a>

## FExternalPackageHelper::FRenameExternalObjectsHelperContext::operator =

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 32 · prototype

```
FRenameExternalObjectsHelperContext & FExternalPackageHelper::FRenameExternalObjectsHelperContext::operator =(FRenameExternalObjectsHelperContext &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1370018"></a>

## FExternalPackageHelper::FRenameExternalObjectsHelperContext::FRenameExternalObjectsHelperContext

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 34 · prototype

```
FExternalPackageHelper::FRenameExternalObjectsHelperContext::FRenameExternalObjectsHelperContext(const UObject * SourceObject,ERenameFlags Flags)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326903)

<a id="sym-1370019"></a>

## FExternalPackageHelper::FRenameExternalObjectsHelperContext::~FRenameExternalObjectsHelperContext

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 35 · prototype

```
FExternalPackageHelper::FRenameExternalObjectsHelperContext::~FRenameExternalObjectsHelperContext()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326904)

<a id="sym-1370020"></a>

## FExternalPackageHelper::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 40 · prototype

```
FExternalPackageHelper::DECLARE_EVENT_TwoParams(FExternalPackageHelper,FOnObjectPackagingModeChanged,UObject *,bool)
```

Явное объявление · строки 40–40

```
Объявляет событие. Аргументы объявления — (FExternalPackageHelper,FOnObjectPackagingModeChanged,UObject *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1370021"></a>

## FExternalPackageHelper::CreateExternalPackage

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 50 · prototype

```
UPackage * FExternalPackageHelper::CreateExternalPackage(const UObject * InObjectOuter,const FString & InObjectPath,EPackageFlags InFlags=FExternalPackageHelper::GetDefaultExternalPackageFlags (),const UExternalDataLayerAsset * InExternalDataLayerAsset=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326908)

Комментарий исходника

```
Create an external package
@param InObjectOuter the object's outer
@param InObjectPath the fully qualified object path, in the format: 'Outermost.Outer.Name'
@param InFlags the package flags to apply
@return the created package
```

<a id="sym-1370022"></a>

## FExternalPackageHelper::GetDefaultExternalPackageFlags

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 53 · prototype

```
EPackageFlags FExternalPackageHelper::GetDefaultExternalPackageFlags()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326902)

Комментарий исходника

```
Returns default external package flags used to create external packages.
```

<a id="sym-1370023"></a>

## FExternalPackageHelper::SetPackagingMode

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 63 · prototype

```
void FExternalPackageHelper::SetPackagingMode(UObject * InObject,const UObject * InObjectOuter,bool bInIsPackageExternal,bool bInShouldDirty=true,EPackageFlags InExternalPackageFlags=FExternalPackageHelper::GetDefaultExternalPackageFlags ())
```

[Разбор связанной реализации](symbols-1327.md#sym-1326909)

Комментарий исходника

```
Set the object packaging mode.
@param InObject the object on which to change the packaging mode
@param InObjectOuter the object's outer
@param bInIsPackageExternal will set the object packaging mode to external if true, to internal otherwise
@param bInShouldDirty should dirty or not the object's outer package
@param InExternalPackageFlags the flags to apply to the external package if bInIsPackageExternal is true
```

<a id="sym-1370024"></a>

## FExternalPackageHelper::GetExternalObjectsPath

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 71 · prototype

```
FString FExternalPackageHelper::GetExternalObjectsPath(const FString & InOuterPackageName,const FString & InPackageShortName=FString ())
```

[Разбор связанной реализации](symbols-1327.md#sym-1326910)

Комментарий исходника

```
Get the path containing the external objects for this path
@param InOuterPackageName The package name to get the external objects path of
@param InPackageShortName Optional short name to use instead of the package short name
@return the path
```

<a id="sym-1370025"></a>

## FExternalPackageHelper::GetExternalObjectsPath

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 79 · prototype

```
FString FExternalPackageHelper::GetExternalObjectsPath(UPackage * InPackage,const FString & InPackageShortName=FString (),bool bTryUsingPackageLoadedPath=false)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326912)

Комментарий исходника

```
Get the path containing the external objects for this Outer
@param InPackage The package to get the external objects path of
@param InPackageShortName Optional short name to use instead of the package short name
@return the path
```

<a id="sym-1370026"></a>

## FExternalPackageHelper::GetExternalPackageName

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 88 · prototype

```
FString FExternalPackageHelper::GetExternalPackageName(const FString & InOuterPackageName,const FString & InObjectPath)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326913)

Комментарий исходника

```
Get the external package name for this object
@param InOuterPackageName The name of the package of that contains the outer of the object.
@param InObjectPath the fully qualified object path, in the format: 'Outermost.Outer.Name'
@return the package name
```

<a id="sym-1370027"></a>

## FExternalPackageHelper::LoadObjectsFromExternalPackages

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 94 · prototype

```
void FExternalPackageHelper::LoadObjectsFromExternalPackages(UObject * InOuter,TFunctionRef<void (T *)> Operation)
```

[Разбор связанной реализации](symbols-1371.md#sym-1370035)

Комментарий исходника

```
Loads objects from an external package
```

<a id="sym-1370028"></a>

## FExternalPackageHelper::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 105 · prototype

```
FExternalPackageHelper::FRIEND_ENUM_CLASS_FLAGS(EGetExternalSaveableObjectsFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1370029"></a>

## FExternalPackageHelper::GetExternalSaveableObjects

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 113 · prototype

```
void FExternalPackageHelper::GetExternalSaveableObjects(UObject * InOuter,TArray<UObject * > & OutObjects,EGetExternalSaveableObjectsFlags InFlags=EGetExternalSaveableObjectsFlags::CheckDirty)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326915)

Комментарий исходника

```
Get the saveable external objects that should be saved alongside this outer's package
@param InOuter		The external object's outer
@param OutObjects	The objects that should be saved
@param InFlags		Flags controlling behavior @see EGetExternalSaveableObjectsFlags
```

<a id="sym-1370030"></a>

## FExternalPackageHelper::GetObjectsExternalPackageFilePath

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 119 · prototype

```
TArray<FString> FExternalPackageHelper::GetObjectsExternalPackageFilePath(const TArray<const UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326916)

Комментарий исходника

```
Returns an array of external package file paths for the provided objects
@param InObjects		The objects to process
```

<a id="sym-1370031"></a>

## FExternalPackageHelper::CopyObjectsExternalPackageFilePathToClipboard

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 124 · prototype

```
void FExternalPackageHelper::CopyObjectsExternalPackageFilePathToClipboard(const TArray<const UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326917)

Комментарий исходника

```
Copies the file path of objects external package to the clipboard
```

<a id="sym-1370032"></a>

## FExternalPackageHelper::GetSortedAssets

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 129 · prototype

```
void FExternalPackageHelper::GetSortedAssets(const FARFilter & Filter,TArray<FAssetData> & OutAssets)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326918)

Комментарий исходника

```
Call AssetRegistry.GetAssets and sort the results for deterministic use in cooked data.
```

<a id="sym-1370033"></a>

## FExternalPackageHelper::DuplicateExternalPackages

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 134 · prototype

```
void FExternalPackageHelper::DuplicateExternalPackages(const UObject * InObject,FObjectDuplicationParameters & InDuplicationParameters,EActorPackagingScheme ActorPackagingScheme=EActorPackagingScheme::Reduced)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326906)

Комментарий исходника

```
Duplicates all ExternalPackage for any UObject outered to InObject (UObject themselves are handled by regular DuplicateObject behavior)
```

<a id="sym-1370034"></a>

## FExternalPackageHelper::GetExternalObjectPackageInstanceName

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 137 · prototype

```
FString FExternalPackageHelper::GetExternalObjectPackageInstanceName(const FString & OuterPackageName,const FString & ObjectPackageName)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326914)

Комментарий исходника

```
Get the external object package instance name.
```

<a id="sym-1370035"></a>

## FExternalPackageHelper::LoadObjectsFromExternalPackages

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 141 · function

```
void FExternalPackageHelper::LoadObjectsFromExternalPackages(UObject * InOuter,TFunctionRef<void (T *)> Operation)
```

AST · строки 141–275

```
143 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FExternalPackageHelper::LoadObjectsFromExternalPackages)
145 Вызывает check(InOuter)
146 Объявляет — UPackage* OutermostPackage = InOuter->IsA<UPackage>() ? CastChecked<UPackage>(InOuter) : InOuter->GetOutermostObject()->GetPackage();
147 Объявляет — const FString OutermostPackageName = !OutermostPackage->GetLoadedPath().IsEmpty() ? OutermostPackage->GetLoadedPath().GetPackageName() : OutermostPackage->GetName();
148 Объявляет — const IDataLayerInstanceProvider* DataLayerInstanceProvider = Cast<IDataLayerInstanceProvider>(InOuter);
149 Объявляет — const UExternalDataLayerAsset* ExternalDataLayerAsset = DataLayerInstanceProvider ? DataLayerInstanceProvider->GetRootExternalDataLayerAsset() : nullptr;
150 Объявляет — const FString RootPath = ExternalDataLayerAsset ? FExternalDataLayerHelper::GetExternalDataLayerLevelRootPath(ExternalDataLayerAsset, OutermostPackageName) : OutermostPackageName;
151 Объявляет — const FString ExternalObjectsPath = FExternalPackageHelper::GetExternalObjectsPath(RootPath);
152 Объявляет — TArray<FString> ObjectPackageNames;
155 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
156 Вызывает AssetRegistry.ScanSynchronous({ ExternalObjectsPath }, TArray<FString>())
159 Объявляет — TArray<FTopLevelAssetPath> ClassPaths;
160 Вызывает ClassPaths.Add(T::StaticClass()->GetClassPathName())
162 Если (T::StaticClass() != UObject::StaticClass())
164   Объявляет — TArray<UClass*> DerivedClasses;
165   Вызывает DerivedClasses.Add(T::StaticClass())
166   Вызывает GetDerivedClasses(T::StaticClass(), DerivedClasses)
168   Перебор — for(UClass* Class : DerivedClasses)
170     Объявляет — TArray<FCoreRedirectObjectName> PreviousRedirectedNames;
171     Вызывает FCoreRedirects::FindPreviousNames(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(Class->GetClassPathName()), PreviousRedirectedNames)
173     Перебор — for(const FCoreRedirectObjectName& PreviousRedirectedName : PreviousRedirectedNames)
175       Вызывает ClassPaths.Add(FTopLevelAssetPath(PreviousRedirectedName.PackageName, PreviousRedirectedName.ObjectName))
180 Объявляет — FARFilter Filter;
181 Записывает в Filter.bRecursivePaths значение true
182 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
183 Записывает в Filter.ClassPaths значение MoveTemp(ClassPaths)
184 Записывает в Filter.bRecursiveClasses значение true
185 Вызывает Filter.PackagePaths.Add(*ExternalObjectsPath)
186 Объявляет — TArray<FAssetData> Assets;
187 Вызывает GetSortedAssets(Filter, Assets)
189 Вызывает ObjectPackageNames.Reserve(Assets.Num())
190 Перебор — for (const FAssetData& Asset : Assets)
192   Вызывает ObjectPackageNames.Add(Asset.PackageName.ToString())
195 Объявляет — FLinkerInstancingContext InstancingContext;
196 Объявляет — TArray<UPackage*> InstancePackages;
198 Объявляет — UPackage* OuterPackage = InOuter->GetPackage();
199 Объявляет — FName PackageResourceName = OuterPackage->GetLoadedPath().GetPackageFName();
200 Объявляет — const bool bInstanced = !PackageResourceName.IsNone() && (PackageResourceName != OuterPackage->GetFName());
201 Если (bInstanced)
203   Объявляет — const FLinkerInstancingContext* OuterInstancingContext = nullptr;
204   Если (FLinkerLoad* OuterLinker = InOuter->GetLinker())
206     Записывает в OuterInstancingContext значение &OuterLinker->GetInstancingContext()
210   Объявляет — TSet<const UPackage*> OuterPackages;
211   Объявляет — UObject* ItObj = InOuter;
212   Цикл с условием — while (ItObj)
214     Объявляет — const UPackage* Package = ItObj->GetPackage();
215     Объявляет — bool bIsAlreadyInSet = false;
216     Вызывает OuterPackages.Add(Package, &bIsAlreadyInSet)
217     Если (!bIsAlreadyInSet)
219       Вызывает InstancingContext.AddPackageMapping(Package->GetLoadedPath().GetPackageFName(), Package->GetFName())
221     Записывает в ItObj значение ItObj->GetOuter()
224   Перебор — for (const FString& ObjectPackageName : ObjectPackageNames)
226     Объявляет — FName InstancedName;
228     Объявляет — FName ObjectPackageFName = *ObjectPackageName;
229     Если (OuterInstancingContext)
231       Записывает в InstancedName значение OuterInstancingContext->RemapPackage(ObjectPackageFName)
235     Если (InstancedName == ObjectPackageFName || InstancedName.IsNone())
237       Записывает в InstancedName значение *GetExternalObjectPackageInstanceName(OuterPackage->GetName(), ObjectPackageName)
240     Вызывает InstancingContext.AddPackageMapping(ObjectPackageFName, InstancedName)
243     Объявляет — UPackage* InstancePackage = CreatePackage(*InstancedName.ToString());
245     Если (OuterPackage->HasAnyFlags(RF_Transient))
247       Вызывает InstancePackage->SetFlags(RF_Transient)
249     Вызывает InstancePackages.Add(InstancePackage)
253 Объявляет — const ELoadFlags LoadFlags = InOuter->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor) ? LOAD_PackageForPIE : LOAD_None;
254 Цикл — for (int32 i = 0; i < ObjectPackageNames.Num(); i++)
256   Если (UPackage* Package = LoadPackage(bInstanced ? InstancePackages[i] : nullptr, *ObjectPackageNames[i], LoadFlags, nullptr, &InstancingContext))
258     Объявляет — T* LoadedObject = nullptr;
259     Вызывает ForEachObjectWithPackage(Package, [&LoadedObject](UObject* Object) { if (T* TypedObj = Cast<T>(Object)) { LoadedObject = TypedObj; return false; } return true; }, EGetObjectsFlags::IncludeNestedObjects, RF_NoFlags, EInternalObjectFlags::Unreachable)
269     Если (ensure(LoadedObject))
271       Вызывает Operation(LoadedObject)
```

<a id="sym-1370036"></a>

## FExternalPackageHelper::LoadObjectsFromExternalPackages::__anon39eb9bb00102

Source/Runtime/Engine/Public/ExternalPackageHelper.h, строка 260 · function

```
FExternalPackageHelper::LoadObjectsFromExternalPackages::__anon39eb9bb00102(UObject* Object)
```

Лямбда AST · строки 260–267

```
259 Захват лямбды — [&LoadedObject]
261 Если (T* TypedObj = Cast<T>(Object))
263   Записывает в LoadedObject значение TypedObj
264   Возвращает false
266 Возвращает true
```

<a id="sym-1370037"></a>

## FExternalTextureRegistry::FExternalTextureRegistry

Source/Runtime/Engine/Public/ExternalTexture.h, строка 23 · function

```
FExternalTextureRegistry::FExternalTextureRegistry()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1370038"></a>

## FExternalTextureRegistry::FExternalTextureEntry::FExternalTextureEntry

Source/Runtime/Engine/Public/ExternalTexture.h, строка 28 · function

```
FExternalTextureRegistry::FExternalTextureEntry::FExternalTextureEntry(FTextureRHIRef & InTextureRHI,FSamplerStateRHIRef & InSamplerStateRHI,const FLinearColor & InCoordinateScaleRotation,const FLinearColor & InCoordinateOffset)
```

AST · строки 28–33

```
29 Инициализирует — : TextureRHI(InTextureRHI) , SamplerStateRHI(InSamplerStateRHI) , CoordinateScaleRotation(InCoordinateScaleRotation) , CoordinateOffset(InCoordinateOffset)
33 Пустое тело функции.
```

<a id="sym-1370039"></a>

## FExternalTextureRegistry::RegisterExternalTexture

Source/Runtime/Engine/Public/ExternalTexture.h, строка 62 · prototype

```
void FExternalTextureRegistry::RegisterExternalTexture(const FGuid & InGuid,FTextureRHIRef & InTextureRHI,FSamplerStateRHIRef & InSamplerStateRHI,const FLinearColor & InCoordinateScaleRotation=FLinearColor (1,0,0,1),const FLinearColor & InCoordinateOffset=FLinearColor (0,0,0,0))
```

[Разбор связанной реализации](symbols-1327.md#sym-1326920)

Комментарий исходника

```
Register an external texture, its sampler state and coordinate scale/bias against a GUID.

@param InGuid The texture's unique identifier.
@param InTextureRHI The texture.
@param InSamplerStateRHI The texture's sampler state.
@param InCoordinateScaleRotation Texture coordinate scale and rotation parameters (optional; packed into color value).
@param InCoordinateOffset Texture coordinate offset (optional; packed into color value).
@see GetExternalTexture, UnregisterExternalTexture
```

<a id="sym-1370040"></a>

## FExternalTextureRegistry::UnregisterExternalTexture

Source/Runtime/Engine/Public/ExternalTexture.h, строка 70 · prototype

```
void FExternalTextureRegistry::UnregisterExternalTexture(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326921)

Комментарий исходника

```
Removes an external texture given a GUID.

@param InGuid The unique identifier of the texture to unregister.
@see RegisterExternalTexture
```

<a id="sym-1370041"></a>

## FExternalTextureRegistry::RemoveMaterialRenderProxyReference

Source/Runtime/Engine/Public/ExternalTexture.h, строка 78 · prototype

```
void FExternalTextureRegistry::RemoveMaterialRenderProxyReference(const FMaterialRenderProxy * MaterialRenderProxy)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326922)

Комментарий исходника

```
Removes the specified MaterialRenderProxy from the list of those using an external texture.

@param MaterialRenderProxy The material render proxy to remove.
@see GetExternalTexture, RegisterExternalTexture, UnregisterExternalTexture
```

<a id="sym-1370042"></a>

## FExternalTextureRegistry::GetExternalTexture

Source/Runtime/Engine/Public/ExternalTexture.h, строка 90 · prototype

```
bool FExternalTextureRegistry::GetExternalTexture(const FMaterialRenderProxy * MaterialRenderProxy,const FGuid & InGuid,FTextureRHIRef & OutTextureRHI,FSamplerStateRHIRef & OutSamplerStateRHI)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326923)

Комментарий исходника

```
Get the external texture with the specified identifier.

@param MaterialRenderProxy The material render proxy that is using the texture (will be registered).
@param InGuid The texture's unique identifier.
@param OutTextureRHI Will contain the external texture.
@param OutSamplerStateRHI Will contain the texture's sampler state.
@return true on success, false if the identifier was not found.
@see RegisterExternalTexture, UnregisterExternalTexture
```

<a id="sym-1370043"></a>

## FExternalTextureRegistry::GetExternalTextureCoordinateScaleRotation

Source/Runtime/Engine/Public/ExternalTexture.h, строка 100 · prototype

```
bool FExternalTextureRegistry::GetExternalTextureCoordinateScaleRotation(const FGuid & InGuid,FLinearColor & OutCoordinateScaleRotation)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326924)

Комментарий исходника

```
Looks up an external texture's coordinate scale rotation.

@param InGuid The texture's unique identifier.
@param OutCoordinateScaleRotation Will contain the texture's coordinate scale and rotation (packed into color value).
@return true on success, false if the identifier was not found.
@see GetExternalTextureCoordinateOffset
```

<a id="sym-1370044"></a>

## FExternalTextureRegistry::GetExternalTextureCoordinateOffset

Source/Runtime/Engine/Public/ExternalTexture.h, строка 110 · prototype

```
bool FExternalTextureRegistry::GetExternalTextureCoordinateOffset(const FGuid & InGuid,FLinearColor & OutCoordinateOffset)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326925)

Комментарий исходника

```
Looks up an texture coordinate offset for given a given GUID.

@param InGuid The texture's unique identifier.
@param OutCoordinateOffset Will contain the texture's coordinate offset (packed into color value).
@return true on success, false if the identifier was not found.
@see GetExternalTextureCoordinateScaleRotation
```

<a id="sym-1370045"></a>

## FExternalTextureRegistry::Get

Source/Runtime/Engine/Public/ExternalTexture.h, строка 119 · prototype

```
FExternalTextureRegistry & FExternalTextureRegistry::Get()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326919)

Комментарий исходника

```
Get the registry singleton instance.

@return External texture registry.
```

<a id="sym-1370046"></a>

## SupportsGPUParticles

Source/Runtime/Engine/Public/FXSystem.h, строка 100 · function

```
bool SupportsGPUParticles(EShaderPlatform Platform)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–103

```
102 Возвращает true
```

<a id="sym-1370047"></a>

## RHISupportsGPUParticles

Source/Runtime/Engine/Public/FXSystem.h, строка 111 · function

```
bool RHISupportsGPUParticles()
```

AST · строки 111–117

```
113 Возвращает FXConsoleVariables::bAllowGPUParticles && GSupportsWideMRT && GPixelFormats[PF_G32R32F].Supported && GSupportsTexture3D
```

<a id="sym-1370048"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Engine/Public/FXSystem.h, строка 121 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(FFXSystemInterface *,FCreateCustomFXSystemDelegate,ERHIFeatureLevel::Type,EShaderPlatform,FGPUSortManager *)
```

Явное объявление · строки 121–121

```
Объявляет одноадресный делегат. Аргументы объявления — (FFXSystemInterface *,FCreateCustomFXSystemDelegate,ERHIFeatureLevel::Type,EShaderPlatform,FGPUSortManager *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1370049"></a>

## FFXSystemInterface::FFXInterfaceDeletor::operator ()

Source/Runtime/Engine/Public/FXSystem.h, строка 134 · prototype

```
void FFXSystemInterface::FFXInterfaceDeletor::operator ()(FFXSystemInterface * ObjectToDelete) const
```

[Разбор связанной реализации](symbols-1342.md#sym-1341464)

<a id="sym-1370050"></a>

## FFXSystemInterface::Create

Source/Runtime/Engine/Public/FXSystem.h, строка 141 · prototype

```
TSharedRef<FFXSystemInterface> FFXSystemInterface::Create(ERHIFeatureLevel::Type InFeatureLevel,FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341466)

Комментарий исходника

```
Create an effects system instance.
```

<a id="sym-1370051"></a>

## FFXSystemInterface::MarkPendingKill

Source/Runtime/Engine/Public/FXSystem.h, строка 148 · prototype

```
void FFXSystemInterface::MarkPendingKill(FFXSystemInterface * FXSystem)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341469)

Комментарий исходника

```
Notify the effect system instance that it should release resources in preperation for destruction.
Once the interface is marked pending kill using the interface is undefined, as the scene (for example) may be invalid.
The destruction of the instance will happen later on the render thread, and may be much later due to shared references to the interface.
```

<a id="sym-1370052"></a>

## FFXSystemInterface::QueueDestroyGPUSimulation

Source/Runtime/Engine/Public/FXSystem.h, строка 153 · prototype

```
void FFXSystemInterface::QueueDestroyGPUSimulation(FFXSystemInterface * FXSystem)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341467)

Комментарий исходника

```
Queue Destroy the gpu simulation on the render thread
```

<a id="sym-1370053"></a>

## FFXSystemInterface::RegisterCustomFXSystem

Source/Runtime/Engine/Public/FXSystem.h, строка 158 · prototype

```
void FFXSystemInterface::RegisterCustomFXSystem(const FName & InterfaceName,const FCreateCustomFXSystemDelegate & InCreateDelegate)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341471)

Комментарий исходника

```
Register a custom FX system implementation.
```

<a id="sym-1370054"></a>

## FFXSystemInterface::UnregisterCustomFXSystem

Source/Runtime/Engine/Public/FXSystem.h, строка 163 · prototype

```
void FFXSystemInterface::UnregisterCustomFXSystem(const FName & InterfaceName)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341472)

Комментарий исходника

```
Unregister a custom FX system implementation.
```

<a id="sym-1370055"></a>

## FFXSystemInterface::GetInterface

Source/Runtime/Engine/Public/FXSystem.h, строка 168 · function

```
FFXSystemInterface * FFXSystemInterface::GetInterface(const FName & InName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 168–168

```
168 Возвращает nullptr
```

<a id="sym-1370056"></a>

## FFXSystemInterface::OnMarkPendingKill

Source/Runtime/Engine/Public/FXSystem.h, строка 174 · function

```
void FFXSystemInterface::OnMarkPendingKill()
```

Выполняет присваивание bIsPendingKill из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–174

```
174 Записывает в bIsPendingKill значение true
```

<a id="sym-1370057"></a>

## FFXSystemInterface::DestroyGPUSimulation

Source/Runtime/Engine/Public/FXSystem.h, строка 179 · function

```
void FFXSystemInterface::DestroyGPUSimulation()
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1370058"></a>

## FFXSystemInterface::Tick

Source/Runtime/Engine/Public/FXSystem.h, строка 185 · prototype

```
void FFXSystemInterface::Tick(UWorld * World,float DeltaSeconds)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370059"></a>

## FFXSystemInterface::Destroy

Source/Runtime/Engine/Public/FXSystem.h, строка 188 · prototype

```
void FFXSystemInterface::Destroy(FFXSystemInterface * FXSystem)
```

[Разбор связанной реализации](symbols-1342.md#sym-1341470)

<a id="sym-1370060"></a>

## FFXSystemInterface::OnDestroy

Source/Runtime/Engine/Public/FXSystem.h, строка 192 · function

```
void FFXSystemInterface::OnDestroy()
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1370061"></a>

## FFXSystemInterface::Suspend

Source/Runtime/Engine/Public/FXSystem.h, строка 200 · prototype

```
void FFXSystemInterface::Suspend()
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370062"></a>

## FFXSystemInterface::Resume

Source/Runtime/Engine/Public/FXSystem.h, строка 206 · prototype

```
void FFXSystemInterface::Resume()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370063"></a>

## FFXSystemInterface::DrawDebug

Source/Runtime/Engine/Public/FXSystem.h, строка 213 · prototype

```
void FFXSystemInterface::DrawDebug(FCanvas * Canvas)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370064"></a>

## FFXSystemInterface::ShouldDebugDraw_RenderThread

Source/Runtime/Engine/Public/FXSystem.h, строка 219 · function

```
bool FFXSystemInterface::ShouldDebugDraw_RenderThread() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 219–219

```
219 Возвращает false
```

<a id="sym-1370065"></a>

## FFXSystemInterface::DrawDebug_RenderThread

Source/Runtime/Engine/Public/FXSystem.h, строка 228 · function

```
void FFXSystemInterface::DrawDebug_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const struct FScreenPassRenderTarget & Output)
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-1370066"></a>

## FFXSystemInterface::DrawDebug_RenderThread

Source/Runtime/Engine/Public/FXSystem.h, строка 231 · function

```
void FFXSystemInterface::DrawDebug_RenderThread(FRDGBuilder & GraphBuilder,const FViewInfo & View,const struct FScreenPassRenderTarget & Output)
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-1370067"></a>

## FFXSystemInterface::DrawSceneDebug_RenderThread

Source/Runtime/Engine/Public/FXSystem.h, строка 236 · function

```
void FFXSystemInterface::DrawSceneDebug_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth)
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1370068"></a>

## FFXSystemInterface::DrawSceneDebug_RenderThread

Source/Runtime/Engine/Public/FXSystem.h, строка 239 · function

```
void FFXSystemInterface::DrawSceneDebug_RenderThread(FRDGBuilder & GraphBuilder,const FViewInfo & View,FRDGTextureRef SceneColor,FRDGTextureRef SceneDepth)
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-1370069"></a>

## FFXSystemInterface::AddVectorField

Source/Runtime/Engine/Public/FXSystem.h, строка 245 · prototype

```
void FFXSystemInterface::AddVectorField(UVectorFieldComponent * VectorFieldComponent)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370070"></a>

## FFXSystemInterface::RemoveVectorField

Source/Runtime/Engine/Public/FXSystem.h, строка 251 · prototype

```
void FFXSystemInterface::RemoveVectorField(UVectorFieldComponent * VectorFieldComponent)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370071"></a>

## FFXSystemInterface::UpdateVectorField

Source/Runtime/Engine/Public/FXSystem.h, строка 257 · prototype

```
void FFXSystemInterface::UpdateVectorField(UVectorFieldComponent * VectorFieldComponent)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370072"></a>

## FFXSystemInterface::PreInitViews

Source/Runtime/Engine/Public/FXSystem.h, строка 263 · prototype

```
void FFXSystemInterface::PreInitViews(FRDGBuilder & GraphBuilder,bool bAllowGPUParticleUpdate,const TArrayView<const FSceneViewFamily * > & ViewFamilies,const FSceneViewFamily * CurrentFamily)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370073"></a>

## FFXSystemInterface::PostInitViews

Source/Runtime/Engine/Public/FXSystem.h, строка 265 · prototype

```
void FFXSystemInterface::PostInitViews(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,bool bAllowGPUParticleUpdate)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370074"></a>

## FFXSystemInterface::PostInitViews

Source/Runtime/Engine/Public/FXSystem.h, строка 268 · function

```
void FFXSystemInterface::PostInitViews(FRDGBuilder & GraphBuilder,TConstArrayView<FViewInfo> Views,bool bAllowGPUParticleUpdate)
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1370075"></a>

## FFXSystemInterface::UsesGlobalDistanceField

Source/Runtime/Engine/Public/FXSystem.h, строка 270 · prototype

```
bool FFXSystemInterface::UsesGlobalDistanceField() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370076"></a>

## FFXSystemInterface::UsesDepthBuffer

Source/Runtime/Engine/Public/FXSystem.h, строка 272 · prototype

```
bool FFXSystemInterface::UsesDepthBuffer() const
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370077"></a>

## FFXSystemInterface::RequiresEarlyViewUniformBuffer

Source/Runtime/Engine/Public/FXSystem.h, строка 274 · prototype

```
bool FFXSystemInterface::RequiresEarlyViewUniformBuffer() const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370078"></a>

## FFXSystemInterface::RequiresRayTracingScene

Source/Runtime/Engine/Public/FXSystem.h, строка 276 · prototype

```
bool FFXSystemInterface::RequiresRayTracingScene() const
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370079"></a>

## FFXSystemInterface::PreRender

Source/Runtime/Engine/Public/FXSystem.h, строка 282 · prototype

```
void FFXSystemInterface::PreRender(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleUpdate)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370080"></a>

## FFXSystemInterface::PreRender

Source/Runtime/Engine/Public/FXSystem.h, строка 285 · function

```
void FFXSystemInterface::PreRender(FRDGBuilder & GraphBuilder,TConstArrayView<FViewInfo> Views,bool bAllowGPUParticleUpdate)
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-1370081"></a>

## FFXSystemInterface::PostRenderOpaque

Source/Runtime/Engine/Public/FXSystem.h, строка 290 · prototype

```
void FFXSystemInterface::PostRenderOpaque(FRDGBuilder & GraphBuilder,TConstStridedView<FSceneView> Views,FSceneUniformBuffer & SceneUniformBuffer,bool bAllowGPUParticleUpdate)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370082"></a>

## FFXSystemInterface::PostRenderOpaque

Source/Runtime/Engine/Public/FXSystem.h, строка 293 · function

```
void FFXSystemInterface::PostRenderOpaque(FRDGBuilder & GraphBuilder,TConstArrayView<FViewInfo> Views,bool bAllowGPUParticleUpdate)
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-1370083"></a>

## FFXSystemInterface::IsPendingKill

Source/Runtime/Engine/Public/FXSystem.h, строка 295 · function

```
bool FFXSystemInterface::IsPendingKill() const
```

AST · строки 295–295

```
295 Возвращает bIsPendingKill
```

<a id="sym-1370084"></a>

## FFXSystemInterface::GetGPUSortManager

Source/Runtime/Engine/Public/FXSystem.h, строка 298 · prototype

```
FGPUSortManager * FFXSystemInterface::GetGPUSortManager() const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370085"></a>

## FFXSystemInterface::SetSceneTexturesUniformBuffer

Source/Runtime/Engine/Public/FXSystem.h, строка 300 · function

```
void FFXSystemInterface::SetSceneTexturesUniformBuffer(const TUniformBufferRef<FSceneTextureUniformParameters> & InSceneTexturesUniformParams)
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1370086"></a>

## FFXSystemInterface::GetSceneInterface

Source/Runtime/Engine/Public/FXSystem.h, строка 302 · function

```
FSceneInterface * FFXSystemInterface::GetSceneInterface() const
```

AST · строки 302–302

```
302 Возвращает SceneInterface
```

<a id="sym-1370087"></a>

## FFXSystemInterface::SetSceneInterface

Source/Runtime/Engine/Public/FXSystem.h, строка 303 · function

```
void FFXSystemInterface::SetSceneInterface(FSceneInterface * InSceneInterface)
```

Выполняет присваивание SceneInterface из InSceneInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–303

```
303 Записывает в SceneInterface значение InSceneInterface
```

<a id="sym-1370088"></a>

## FFXSystemInterface::GetScene

Source/Runtime/Engine/Public/FXSystem.h, строка 305 · function

```
FScene * FFXSystemInterface::GetScene() const
```

AST · строки 305–305

```
305 Возвращает Scene
```

<a id="sym-1370089"></a>

## FFXSystemInterface::SetScene

Source/Runtime/Engine/Public/FXSystem.h, строка 306 · function

```
void FFXSystemInterface::SetScene(FScene * InScene)
```

Выполняет присваивание Scene из InScene. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–306

```
306 Записывает в Scene значение InScene
```

<a id="sym-1370090"></a>

## FFXSystemInterface::~FFXSystemInterface

Source/Runtime/Engine/Public/FXSystem.h, строка 313 · prototype

```
FFXSystemInterface::~FFXSystemInterface()
```

Явное объявление · строки 313–313

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370091"></a>

## BeginCreateGPUSpriteResources

Source/Runtime/Engine/Public/FXSystem.h, строка 335 · prototype

```
FGPUSpriteResources * BeginCreateGPUSpriteResources(const FGPUSpriteResourceData & InResourceData)
```

Комментарий исходника

```
Allocates memory to hold GPU sprite resources and begins the resource
initialization process.
@param InResourceData The data with which to create resources.
@returns a pointer to sprite resources.
```

<a id="sym-1370092"></a>

## BeginUpdateGPUSpriteResources

Source/Runtime/Engine/Public/FXSystem.h, строка 342 · prototype

```
void BeginUpdateGPUSpriteResources(FGPUSpriteResources * Resources,const FGPUSpriteResourceData & InResourceData)
```

Комментарий исходника

```
Updates GPU sprite resources.
@param Resources			Sprite resources to update.
@param InResourceData	Data with which to update resources.
```

<a id="sym-1370093"></a>

## BeginReleaseGPUSpriteResources

Source/Runtime/Engine/Public/FXSystem.h, строка 349 · prototype

```
void BeginReleaseGPUSpriteResources(FGPUSpriteResources * Resources)
```

Комментарий исходника

```
Begins the process of releasing GPU sprite resources. Memory will be freed
during this time and the pointer should be considered invalid after this call.
@param Resources The resources to be released.
```

<a id="sym-1370094"></a>

## UFieldNotificationLibrary::BroadcastFieldValueChanged

Source/Runtime/Engine/Public/FieldNotification/FieldNotificationLibrary.h, строка 27 · prototype

```
void UFieldNotificationLibrary::BroadcastFieldValueChanged(UObject * Object,FFieldNotificationId FieldId)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326927)

Комментарий исходника

```
Broadcast that the Field value changed.
```

<a id="sym-1370095"></a>

## UFieldNotificationLibrary::BroadcastFieldsValueChanged

Source/Runtime/Engine/Public/FieldNotification/FieldNotificationLibrary.h, строка 31 · prototype

```
void UFieldNotificationLibrary::BroadcastFieldsValueChanged(UObject * Object,TArray<FFieldNotificationId> FieldIds)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326928)

Комментарий исходника

```
Broadcast that a list of Field values changed.
```

<a id="sym-1370096"></a>

## UFieldNotificationLibrary::SetPropertyValueAndBroadcast

Source/Runtime/Engine/Public/FieldNotification/FieldNotificationLibrary.h, строка 34 · prototype

```
bool UFieldNotificationLibrary::SetPropertyValueAndBroadcast(bool NewValueByRef,const int32 & OldValue,const int32 & NewValue,UObject * Object,UObject * NetOwner,bool bHasLocalRepNotify,bool bShouldFlushDormancyOnSet,bool bIsNetProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1370097"></a>

## UFieldNotificationLibrary::SetPropertyValueAndBroadcastFields

Source/Runtime/Engine/Public/FieldNotification/FieldNotificationLibrary.h, строка 37 · prototype

```
bool UFieldNotificationLibrary::SetPropertyValueAndBroadcastFields(bool NewValueByRef,const int32 & OldValue,const int32 & NewValue,UObject * Object,UObject * NetOwner,bool bHasLocalRepNotify,bool bShouldFlushDormancyOnSet,bool bIsNetProperty,TArray<FFieldNotificationId> ExtraFieldIds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1370098"></a>

## UFieldNotificationLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Public/FieldNotification/FieldNotificationLibrary.h, строка 40 · prototype

```
UFieldNotificationLibrary::DECLARE_FUNCTION(execSetPropertyValueAndBroadcast)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1370099"></a>

## UFieldNotificationLibrary::DECLARE_FUNCTION

Source/Runtime/Engine/Public/FieldNotification/FieldNotificationLibrary.h, строка 41 · prototype

```
UFieldNotificationLibrary::DECLARE_FUNCTION(execSetPropertyValueAndBroadcastFields)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-1370100"></a>

## FFinalPostProcessSettings::FFinalPostProcessSettings

Source/Runtime/Engine/Public/FinalPostProcessSettings.h, строка 19 · function

```
FFinalPostProcessSettings::FFinalPostProcessSettings()
```

Границы Ctags · строки 19–36

```
32 Вызывает ContributingCubemaps.Reserve(8)
33 Вызывает ContributingLUTs.Reserve(8)
35 Вызывает SetLUT(0)
```

<a id="sym-1370101"></a>

## FFinalPostProcessSettings::FCubemapEntry::FCubemapEntry

Source/Runtime/Engine/Public/FinalPostProcessSettings.h, строка 45 · function

```
FFinalPostProcessSettings::FCubemapEntry::FCubemapEntry()
```

AST · строки 45–48

```
45 Инициализирует — : AmbientCubemapTintMulScaleValue(FLinearColor(0, 0, 0, 0)), AmbientCubemap(NULL)
48 Пустое тело функции.
```

<a id="sym-1370102"></a>

## FFinalPostProcessSettings::UpdateEntry

Source/Runtime/Engine/Public/FinalPostProcessSettings.h, строка 61 · function

```
void FFinalPostProcessSettings::UpdateEntry(const FCubemapEntry & Entry,float Weight)
```

AST · строки 61–97

```
63 Объявляет — bool Existing = false;
65 Цикл — for(int32 i = 0; ContributingCubemaps.IsValidIndex(i); ++i)
67   Объявляет — FCubemapEntry& Local = ContributingCubemaps[i];
69   Если (Local.AmbientCubemap == Entry.AmbientCubemap)
71     Записывает в Local.AmbientCubemapTintMulScaleValue значение FMath::Lerp(Local.AmbientCubemapTintMulScaleValue, Entry.AmbientCubemapTintMulScaleValue, Weight)
72     Записывает в Existing значение true
74   Иначе
76     Обновляет Local.AmbientCubemapTintMulScaleValue операцией *= с 1.0f - Weight
79   Если (Local.AmbientCubemapTintMulScaleValue.IsAlmostBlack())
81     Вызывает ContributingCubemaps.RemoveAt(i, EAllowShrinking::No)
82     Операция — i--
83     Переходит к следующей итерации — continue;
87 Если ( !Existing )
90   Объявляет — FCubemapEntry WeightedEntry = Entry;
91   Обновляет WeightedEntry.AmbientCubemapTintMulScaleValue операцией *= с Weight
92   Если (!WeightedEntry.AmbientCubemapTintMulScaleValue.IsAlmostBlack())
94     Вызывает ContributingCubemaps.Push(WeightedEntry)
```

<a id="sym-1370103"></a>

## FFinalPostProcessSettings::LerpTo

Source/Runtime/Engine/Public/FinalPostProcessSettings.h, строка 101 · function

```
void FFinalPostProcessSettings::LerpTo(UTexture * InTexture,float Weight)
```

AST · строки 101–126

```
103 Вызывает check(InTexture)
104 Вызывает check(Weight >= 0.0f && Weight <= 1.0f)
106 Если (Weight > 254.0f/255.0f || !ContributingLUTs.Num())
108   Вызывает SetLUT(InTexture)
109   Завершает вызов без значения
112 Цикл — for(uint32 i = 0; i < (uint32)ContributingLUTs.Num(); ++i)
114   Обновляет ContributingLUTs[i].Weight операцией *= с 1.0f - Weight
117 Объявляет — uint32 ExistingIndex = FindIndex(InTexture);
118 Если (ExistingIndex == 0xffffffff)
120   Вызывает PushLUT(InTexture, Weight)
122 Иначе
124   Обновляет ContributingLUTs[ExistingIndex].Weight операцией += с Weight
```

<a id="sym-1370104"></a>

## FFinalPostProcessSettings::PushLUT

Source/Runtime/Engine/Public/FinalPostProcessSettings.h, строка 133 · function

```
void FFinalPostProcessSettings::PushLUT(UTexture * Texture,float Weight)
```

AST · строки 133–143

```
135 Вызывает check(Weight >= 0.0f && Weight <= 1.0f)
137 Объявляет — FLUTBlenderEntry Entry;
139 Записывает в Entry.LUTTexture значение Texture
140 Записывает в Entry.Weight значение Weight
142 Вызывает ContributingLUTs.Add(Entry)
```

<a id="sym-1370105"></a>

## FFinalPostProcessSettings::FindIndex

Source/Runtime/Engine/Public/FinalPostProcessSettings.h, строка 146 · function

```
uint32 FFinalPostProcessSettings::FindIndex(UTexture * Tex) const
```

AST · строки 146–157

```
148 Цикл — for(uint32 i = 0; i < (uint32)ContributingLUTs.Num(); ++i)
150   Если (ContributingLUTs[i].LUTTexture == Tex)
152     Возвращает i
156 Возвращает 0xffffffff
```

<a id="sym-1370106"></a>

## FFinalPostProcessSettings::SetLUT

Source/Runtime/Engine/Public/FinalPostProcessSettings.h, строка 159 · function

```
void FFinalPostProcessSettings::SetLUT(UTexture * Texture)
```

AST · строки 159–165

```
162 Вызывает ContributingLUTs.Reset()
164 Вызывает PushLUT(Texture, 1.0f)
```

<a id="sym-1370107"></a>

## FFolder::FFolder

Source/Runtime/Engine/Public/Folder.h, строка 23 · function

```
FFolder::FFolder()
```

AST · строки 23–27

```
24 Инициализирует — : bPathInitialized(true) , Path(GetEmptyPath()) , RootObject(GetInvalidRootObject())
27 Пустое тело функции.
```

<a id="sym-1370108"></a>

## FFolder::FFolder

Source/Runtime/Engine/Public/Folder.h, строка 29 · function

```
FFolder::FFolder(const FRootObject & InRootObject,const FName & InPath=GetEmptyPath ())
```

AST · строки 29–49

```
30 Инициализирует — : bPathInitialized(true) , Path(InPath) , RootObject(InRootObject)
34 Если (Path != GetEmptyPath())
36   Объявляет — TStringBuilder<512> Result;
37   Объявляет — TArray<FString> Parts;
38   Вызывает Path.ToString().ParseIntoArray(Parts, TEXT("/"), true)
39   Перебор — for (FString& Part : Parts)
41     Если (Result.Len())
43       Обновляет Result операцией += с TEXT("/")
45     Обновляет Result операцией += с Part.TrimStartAndEnd()
47   Записывает в Path значение *Result
```

<a id="sym-1370109"></a>

## FFolder::FFolder

Source/Runtime/Engine/Public/Folder.h, строка 51 · function

```
FFolder::FFolder(const FRootObject & InRootObject,const FGuid & InActorFolderGuid)
```

AST · строки 51–58

```
52 Инициализирует — : bPathInitialized(false) , Path(NAME_None) , RootObject(InRootObject) , ActorFolderGuid(InActorFolderGuid)
57 Вызывает check(ActorFolderGuid.IsValid())
```

<a id="sym-1370110"></a>

## FFolder::GetRootObjectPtr

Source/Runtime/Engine/Public/Folder.h, строка 60 · function

```
UObject * FFolder::GetRootObjectPtr(const FRootObject & InRootObject)
```

Возвращает результат InRootObject.ResolveObjectPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает InRootObject.ResolveObjectPtr()
```

<a id="sym-1370111"></a>

## FFolder::IsRootObjectValid

Source/Runtime/Engine/Public/Folder.h, строка 65 · function

```
bool FFolder::IsRootObjectValid(const FRootObject & Key)
```

AST · строки 65–68

```
67 Возвращает Key != GetInvalidRootObject()
```

<a id="sym-1370112"></a>

## FFolder::GetEmptyPath

Source/Runtime/Engine/Public/Folder.h, строка 70 · function

```
FName FFolder::GetEmptyPath()
```

AST · строки 70–73

```
72 Возвращает NAME_None
```

<a id="sym-1370113"></a>

## FFolder::IsRootObjectValid

Source/Runtime/Engine/Public/Folder.h, строка 75 · function

```
bool FFolder::IsRootObjectValid() const
```

Возвращает результат FFolder::IsRootObjectValid с аргументами RootObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FFolder::IsRootObjectValid(RootObject)
```

<a id="sym-1370114"></a>

## FFolder::GetRootObjectAssociatedLevel

Source/Runtime/Engine/Public/Folder.h, строка 80 · function

```
ULevel * FFolder::GetRootObjectAssociatedLevel() const
```

Возвращает результат FFolder::GetRootObjectAssociatedLevel с аргументами RootObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FFolder::GetRootObjectAssociatedLevel(RootObject)
```

<a id="sym-1370115"></a>

## FFolder::IsRootObjectPersistentLevel

Source/Runtime/Engine/Public/Folder.h, строка 85 · function

```
bool FFolder::IsRootObjectPersistentLevel() const
```

Возвращает результат FFolder::IsRootObjectPersistentLevel с аргументами RootObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FFolder::IsRootObjectPersistentLevel(RootObject)
```

<a id="sym-1370116"></a>

## FFolder::IsValid

Source/Runtime/Engine/Public/Folder.h, строка 90 · function

```
bool FFolder::IsValid() const
```

Возвращает результат IsRootObjectValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает IsRootObjectValid()
```

<a id="sym-1370117"></a>

## FFolder::IsChildOf

Source/Runtime/Engine/Public/Folder.h, строка 95 · function

```
bool FFolder::IsChildOf(const FFolder & InParent) const
```

AST · строки 95–102

```
97 Если (RootObject != InParent.RootObject)
99   Возвращает false
101 Возвращает PathIsChildOf(GetPath(), InParent.GetPath())
```

<a id="sym-1370118"></a>

## FFolder::IsNone

Source/Runtime/Engine/Public/Folder.h, строка 104 · function

```
bool FFolder::IsNone() const
```

AST · строки 104–107

```
106 Возвращает GetPath().IsNone()
```

<a id="sym-1370119"></a>

## FFolder::GetRootObject

Source/Runtime/Engine/Public/Folder.h, строка 109 · function

```
const FRootObject & FFolder::GetRootObject() const
```

Границы Ctags · строки 109–112

```
111 Возвращает RootObject
```

<a id="sym-1370120"></a>

## FFolder::GetRootObjectPtr

Source/Runtime/Engine/Public/Folder.h, строка 114 · function

```
UObject * FFolder::GetRootObjectPtr() const
```

Возвращает результат FFolder::GetRootObjectPtr с аргументами RootObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FFolder::GetRootObjectPtr(RootObject)
```

<a id="sym-1370121"></a>

## FFolder::GetActorFolderGuid

Source/Runtime/Engine/Public/Folder.h, строка 119 · function

```
const FGuid & FFolder::GetActorFolderGuid() const
```

Границы Ctags · строки 119–122

```
121 Возвращает ActorFolderGuid
```

<a id="sym-1370122"></a>

## FFolder::GetLeafName

Source/Runtime/Engine/Public/Folder.h, строка 124 · function

```
FName FFolder::GetLeafName() const
```

AST · строки 124–137

```
126 Объявляет — FName PathLocal = GetPath();
127 Объявляет — FString PathString = PathLocal.ToString();
128 Объявляет — int32 LeafIndex = 0;
129 Если (PathString.FindLastChar('/', LeafIndex))
131   Возвращает FName(*PathString.RightChop(LeafIndex + 1))
133 Иначе
135   Возвращает PathLocal
```

<a id="sym-1370123"></a>

## FFolder::operator ==

Source/Runtime/Engine/Public/Folder.h, строка 139 · function

```
bool FFolder::operator ==(const FFolder & InOther) const
```

AST · строки 139–142

```
141 Возвращает (RootObject == InOther.RootObject) && (GetPath() == InOther.GetPath())
```

<a id="sym-1370124"></a>

## FFolder::operator !=

Source/Runtime/Engine/Public/Folder.h, строка 144 · function

```
bool FFolder::operator !=(const FFolder & InOther) const
```

AST · строки 144–147

```
146 Возвращает !operator==(InOther)
```

<a id="sym-1370125"></a>

## FFolder::ToString

Source/Runtime/Engine/Public/Folder.h, строка 149 · function

```
FString FFolder::ToString() const
```

AST · строки 149–152

```
151 Возвращает GetPath().ToString()
```

<a id="sym-1370126"></a>

## operator <<

Source/Runtime/Engine/Public/Folder.h, строка 154 · function

```
FArchive & operator <<(FArchive & Ar,FFolder & Folder)
```

Границы Ctags · строки 154–158

```
156 Вызывает check(!Ar.IsPersistent())
157 Возвращает Ar << Folder.bPathInitialized << Folder.Path << Folder.RootObject << Folder.ActorFolderGuid
```

<a id="sym-1370127"></a>

## FFolder::GetPath

Source/Runtime/Engine/Public/Folder.h, строка 160 · prototype

```
const FName FFolder::GetPath() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326943)

<a id="sym-1370128"></a>

## FFolder::GetParent

Source/Runtime/Engine/Public/Folder.h, строка 161 · prototype

```
FFolder FFolder::GetParent() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326944)

<a id="sym-1370129"></a>

## FFolder::GetActorFolder

Source/Runtime/Engine/Public/Folder.h, строка 162 · prototype

```
UActorFolder * FFolder::GetActorFolder() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326945)

<a id="sym-1370130"></a>

## FFolder::GetInvalidFolder

Source/Runtime/Engine/Public/Folder.h, строка 165 · prototype

```
const FFolder & FFolder::GetInvalidFolder()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326936)

Комментарий исходника

```
Helpers methods
```

<a id="sym-1370131"></a>

## FFolder::GetInvalidRootObject

Source/Runtime/Engine/Public/Folder.h, строка 166 · prototype

```
const FRootObject & FFolder::GetInvalidRootObject()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1376](symbols-1313.md#sym-1312299) · [строка 625](symbols-1364.md#sym-1363420)

<a id="sym-1370132"></a>

## FFolder::IsRootObjectPersistentLevel

Source/Runtime/Engine/Public/Folder.h, строка 167 · prototype

```
bool FFolder::IsRootObjectPersistentLevel(const FRootObject & Key)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326938)

<a id="sym-1370133"></a>

## FFolder::GetOptionalFolderRootObject

Source/Runtime/Engine/Public/Folder.h, строка 168 · prototype

```
TOptional<FRootObject> FFolder::GetOptionalFolderRootObject(const ULevel * InLevel)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1374](symbols-1313.md#sym-1312299) · [строка 79](symbols-1327.md#sym-1326941)

<a id="sym-1370134"></a>

## FFolder::GetRootObjectAssociatedLevel

Source/Runtime/Engine/Public/Folder.h, строка 169 · prototype

```
ULevel * FFolder::GetRootObjectAssociatedLevel(const FRootObject & Key)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326940)

<a id="sym-1370135"></a>

## FFolder::GetWorldRootFolder

Source/Runtime/Engine/Public/Folder.h, строка 170 · prototype

```
FFolder FFolder::GetWorldRootFolder(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326941)

<a id="sym-1370136"></a>

## FFolder::GetFolderPathsAndCommonRootObject

Source/Runtime/Engine/Public/Folder.h, строка 171 · prototype

```
bool FFolder::GetFolderPathsAndCommonRootObject(const TArray<FFolder> & InFolders,TArray<FName> & OutFolders,FRootObject & OutCommonRootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1370137"></a>

## FFolder::PathIsChildOf

Source/Runtime/Engine/Public/Folder.h, строка 174 · function

```
bool FFolder::PathIsChildOf(const FString & InPotentialChild,const FString & InParent) const
```

AST · строки 174–188

```
176 Объявляет — const int32 ParentLen = InParent.Len();
179 Если ((InPotentialChild.Len() > 0) && (ParentLen == 0))
181   Возвращает true
184 Возвращает InPotentialChild.Len() > ParentLen && InPotentialChild[ParentLen] == '/' && InPotentialChild.Left(ParentLen) == InParent
```

<a id="sym-1370138"></a>

## FFolder::PathIsChildOf

Source/Runtime/Engine/Public/Folder.h, строка 190 · function

```
bool FFolder::PathIsChildOf(const FName & InPotentialChild,const FName & InParent) const
```

AST · строки 190–193

```
192 Возвращает PathIsChildOf(InPotentialChild.ToString(), InParent.ToString())
```

<a id="sym-1370139"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Folder.h, строка 200 · function

```
uint32 GetTypeHash(const FFolder & InFolder)
```

AST · строки 200–203

```
202 Возвращает HashCombine(GetTypeHash(InFolder.GetPath()), GetTypeHash(InFolder.GetRootObject()))
```

<a id="sym-1370140"></a>

## BitonicSortGPUBuffers

Source/Runtime/Engine/Public/GPUBitonicSort.h, строка 23 · prototype

```
int32 BitonicSortGPUBuffers(FRHICommandList & RHICmdList,FGPUSortBuffers SortBuffers,int32 BufferIndex,int32 Count,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327030)

Комментарий исходника

```
Sort a buffer on the GPU using a bitonic merge sort.

@param RHICmdList    The command list used to issue dispatches.
@param SortBuffers   The buffer to sort including required views and a ping-pong location of appropriate size.
@param Count         How many items in the buffer need to be sorted.
@param FeatureLevel  The current feature level.
@returns The index of the buffer containing sorted results.
```

<a id="sym-1370141"></a>

## GPUSkinCacheNeedsDuplicatedVertices

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 67 · prototype

```
bool GPUSkinCacheNeedsDuplicatedVertices()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327046)

<a id="sym-1370142"></a>

## GPUSkinCacheStoreDuplicatedVertices

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 69 · prototype

```
bool GPUSkinCacheStoreDuplicatedVertices()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327047)

<a id="sym-1370143"></a>

## GetSkinCacheDefaultBehavior

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 71 · prototype

```
ESkinCacheDefaultBehavior GetSkinCacheDefaultBehavior()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327045)

<a id="sym-1370144"></a>

## operator <<

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 90 · function

```
FArchive & operator <<(FArchive & Ar,FClothSimulEntry & V)
```

Границы Ctags · строки 90–95

```
92 Операция — Ar << V.Position << V.Normal
94 Возвращает Ar
```

<a id="sym-1370145"></a>

## SHADER_PARAMETER

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 105 · prototype

```
FDynamicMeshBoundsShaderParameters, SHADER_PARAMETER(uint32,DynamicMeshBoundsMax)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1370146"></a>

## DynamicMeshBoundsModifyCompilationEnvironment

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 114 · prototype

```
void DynamicMeshBoundsModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327110)

Комментарий исходника

```
Set required shader defines for any shader using the dynamic mesh bounds (through FDynamicMeshBoundsShaderParameters),
without this the operations are compiled out as well as if r.SkinCache.DynamicMeshBounds is off.
```

<a id="sym-1370147"></a>

## DynamicMeshBoundsModifyCompilationEnvironment

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 117 · function

```
void DynamicMeshBoundsModifyCompilationEnvironment(FShaderCompilerEnvironment & OutEnvironment)
```

Границы Ctags · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1370148"></a>

## FGPUSkinCache::FGPUSkinCache

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 136 · function

```
FGPUSkinCache::FGPUSkinCache(ERHIFeatureLevel::Type InFeatureLevel,bool bInRequiresMemoryLimit,UWorld * InWorld)
```

AST · строки 136–138

```
137 Инициализирует — : FGPUSkinCache(InFeatureLevel, InWorld)
138 Пустое тело функции.
```

<a id="sym-1370149"></a>

## FGPUSkinCache::FGPUSkinCache

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 140 · prototype

```
FGPUSkinCache::FGPUSkinCache(ERHIFeatureLevel::Type InFeatureLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327113)

<a id="sym-1370150"></a>

## FGPUSkinCache::~FGPUSkinCache

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 141 · prototype

```
FGPUSkinCache::~FGPUSkinCache()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327114)

<a id="sym-1370151"></a>

## FGPUSkinCache::UpdateSkinWeightBuffer

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 143 · prototype

```
void FGPUSkinCache::UpdateSkinWeightBuffer(FGPUSkinCacheEntry * Entry)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327158)

<a id="sym-1370152"></a>

## FGPUSkinCache::SetEntryGPUSkin

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 144 · prototype

```
void FGPUSkinCache::SetEntryGPUSkin(FGPUSkinCacheEntry * Entry,FSkeletalMeshObject * Skin)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327159)

<a id="sym-1370153"></a>

## FGPUSkinCache::ProcessEntry

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 170 · prototype

```
void FGPUSkinCache::ProcessEntry(FRHICommandList & RHICmdList,const FProcessEntryInputs & Inputs,FGPUSkinCacheEntry * & InOutEntry)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327145)

<a id="sym-1370154"></a>

## FGPUSkinCache::Dequeue

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 173 · prototype

```
void FGPUSkinCache::Dequeue(FGPUSkinCacheEntry * SkinCacheEntry)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327150)

Комментарий исходника

```
Dequeue a skin cache entry from the pending skin cache dispatches
```

<a id="sym-1370155"></a>

## FGPUSkinCache::Release

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 174 · prototype

```
void FGPUSkinCache::Release(FGPUSkinCacheEntry * & SkinCacheEntry)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327151)

<a id="sym-1370156"></a>

## FGPUSkinCache::IsEntryValid

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 176 · prototype

```
bool FGPUSkinCache::IsEntryValid(FGPUSkinCacheEntry * SkinCacheEntry,int32 Section)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327153)

<a id="sym-1370157"></a>

## FGPUSkinCache::GetVisualizationDebugColor

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 177 · prototype

```
FColor FGPUSkinCache::GetVisualizationDebugColor(const FName & GPUSkinCacheVisualizationMode,FGPUSkinCacheEntry * Entry,FGPUSkinCacheEntry * RayTracingEntry,uint32 SectionIndex)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327165)

<a id="sym-1370158"></a>

## FGPUSkinCache::DrawVisualizationInfoText

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 178 · prototype

```
void FGPUSkinCache::DrawVisualizationInfoText(const FName & GPUSkinCacheVisualizationMode,FScreenMessageWriter & ScreenMessageWriter) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327166)

<a id="sym-1370159"></a>

## FGPUSkinCache::IsGPUSkinCacheEnabled

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 180 · prototype

```
bool FGPUSkinCache::IsGPUSkinCacheEnabled(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327146)

<a id="sym-1370160"></a>

## FGPUSkinCache::GetGPUSkinCacheRecomputeTangentsMode

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 181 · prototype

```
int32 FGPUSkinCache::GetGPUSkinCacheRecomputeTangentsMode(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327147)

<a id="sym-1370161"></a>

## FGPUSkinCache::IsGPUSkinCacheRayTracingSupported

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 182 · prototype

```
bool FGPUSkinCache::IsGPUSkinCacheRayTracingSupported(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327148)

<a id="sym-1370162"></a>

## FGPUSkinCache::GetPositionBuffer

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 184 · prototype

```
FRWBuffer * FGPUSkinCache::GetPositionBuffer(FRDGBuilder & GraphBuilder,FGPUSkinCacheEntry const * Entry,uint32 SectionIndex)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327155)

<a id="sym-1370163"></a>

## FGPUSkinCache::GetPreviousPositionBuffer

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 185 · prototype

```
FRWBuffer * FGPUSkinCache::GetPreviousPositionBuffer(FRDGBuilder & GraphBuilder,FGPUSkinCacheEntry const * Entry,uint32 SectionIndex)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327156)

<a id="sym-1370164"></a>

## FGPUSkinCache::GetTangentBuffer

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 186 · prototype

```
FRWBuffer * FGPUSkinCache::GetTangentBuffer(FRDGBuilder & GraphBuilder,FGPUSkinCacheEntry const * Entry,uint32 SectionIndex)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327157)

<a id="sym-1370165"></a>

## FGPUSkinCache::ProcessRayTracingGeometryToUpdate

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 189 · prototype

```
void FGPUSkinCache::ProcessRayTracingGeometryToUpdate(FRHICommandList & RHICmdList,FGPUSkinCacheEntry * SkinCacheEntry)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327149)

<a id="sym-1370166"></a>

## FGPUSkinCache::GetDispatchPipeline

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 192 · prototype

```
ERHIPipeline FGPUSkinCache::GetDispatchPipeline(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327130)

<a id="sym-1370167"></a>

## FGPUSkinCache::Dispatch

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 194 · prototype

```
UE::Tasks::FTask FGPUSkinCache::Dispatch(FRDGBuilder & GraphBuilder,const UE::Tasks::FTask & PrerequisitesTask,ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327134)

<a id="sym-1370168"></a>

## FGPUSkinCache::AddAsyncComputeSignal

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 196 · prototype

```
void FGPUSkinCache::AddAsyncComputeSignal(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327138)

<a id="sym-1370169"></a>

## FGPUSkinCache::AddAsyncComputeWait

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 197 · prototype

```
void FGPUSkinCache::AddAsyncComputeWait(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327140)

<a id="sym-1370170"></a>

## FGPUSkinCache::GetFeatureLevel

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 199 · function

```
ERHIFeatureLevel::Type FGPUSkinCache::GetFeatureLevel() const
```

AST · строки 199–202

```
201 Возвращает FeatureLevel
```

<a id="sym-1370171"></a>

## FGPUSkinCache::HasWork

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 204 · function

```
bool FGPUSkinCache::HasWork() const
```

AST · строки 204–207

```
206 Возвращает !BatchDispatches.IsEmpty()
```

<a id="sym-1370172"></a>

## FGPUSkinCache::DoDispatch

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 210 · function

```
void FGPUSkinCache::DoDispatch(FRHICommandList & RHICmdList)
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1370173"></a>

## FGPUSkinCache::GetUpdatedFrame

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 213 · function

```
uint32 FGPUSkinCache::GetUpdatedFrame(FGPUSkinCacheEntry const *,uint32)
```

AST · строки 213–213

```
213 Возвращает 0
```

<a id="sym-1370174"></a>

## FGPUSkinCache::GetExtraRequiredMemoryAndReset

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 216 · function

```
uint64 FGPUSkinCache::GetExtraRequiredMemoryAndReset()
```

AST · строки 216–216

```
216 Возвращает 0
```

<a id="sym-1370175"></a>

## FGPUSkinCache::ProcessEntry

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 219 · function

```
bool FGPUSkinCache::ProcessEntry(EGPUSkinCacheEntryMode Mode,FRHICommandList & RHICmdList,FGPUBaseSkinVertexFactory * VertexFactory,FGPUSkinPassthroughVertexFactory * TargetVertexFactory,const FSkelMeshRenderSection & BatchElement,FSkeletalMeshObject * Skin,const FMorphVertexBuffer * MorphVertexBuffer,const FSkeletalMeshVertexClothBuffer * ClothVertexBuffer,const FClothSimulData * SimData,const FMatrix44f & ClothToLocal,float ClothBlendWeight,FVector3f ClothScale,uint32 RevisionNumber,int32 Section,int32 LOD,bool & bRecreating,FGPUSkinCacheEntry * & InOutEntry)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 219–239

```
238 Возвращает false
```

<a id="sym-1370176"></a>

## FGPUSkinCache::AllocateDynamicMeshBoundsSlot

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 242 · prototype

```
int32 FGPUSkinCache::AllocateDynamicMeshBoundsSlot(int32 NumSlots)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327111)

Комментарий исходника

```
Allocates a new slot for dynamic bounds for a mesh with NumSlots sections.
```

<a id="sym-1370177"></a>

## FGPUSkinCache::ReleaseDynamicMeshBoundsSlot

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 245 · prototype

```
void FGPUSkinCache::ReleaseDynamicMeshBoundsSlot(int32 Offset,int32 NumSlots)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327112)

Комментарий исходника

```
Releases the dynamic mesh bounds slot associated with a mesh.
```

<a id="sym-1370178"></a>

## FGPUSkinCache::OnCVarUpdate

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 247 · prototype

```
void FGPUSkinCache::OnCVarUpdate()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327160)

<a id="sym-1370179"></a>

## FGPUSkinCache::DispatchPassSetup

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 275 · prototype

```
void FGPUSkinCache::DispatchPassSetup(FTaskData & TaskData)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327142)

<a id="sym-1370180"></a>

## FGPUSkinCache::DispatchPassExecute

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 276 · prototype

```
void FGPUSkinCache::DispatchPassExecute(FTaskData & TaskData)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327143)

<a id="sym-1370181"></a>

## FGPUSkinCache::TransitionBuffers

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 278 · prototype

```
void FGPUSkinCache::TransitionBuffers(FRHICommandList & RHICmdList,TArray<FSkinCacheRWBuffer * > & Buffers,ERHIAccess ToState)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327127)

<a id="sym-1370182"></a>

## FGPUSkinCache::TransitionBufferUAVs

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 279 · prototype

```
void FGPUSkinCache::TransitionBufferUAVs(FRHICommandList & RHICmdList,TArray<FRHITransitionInfo,FConcurrentLinearArrayAllocator> & Transitions,const TArray<FSkinCacheRWBuffer * > & InBuffers,TArray<FRHIUnorderedAccessView * > & OutUAVs)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327128)

<a id="sym-1370183"></a>

## FGPUSkinCache::TransitionBufferUAVs

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 280 · prototype

```
void FGPUSkinCache::TransitionBufferUAVs(FRHICommandList & RHICmdList,const TArray<FSkinCacheRWBuffer * > & InBuffers,TArray<FRHIUnorderedAccessView * > & OutUAVs)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327129)

<a id="sym-1370184"></a>

## FGPUSkinCache::DispatchUpdateSkinTangentsVertexPass

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 287 · prototype

```
void FGPUSkinCache::DispatchUpdateSkinTangentsVertexPass(FRHICommandList & RHICmdList,FGPUSkinCacheEntry * Entry,int32 SectionIndex,FSkinCacheRWBuffer * & StagingBuffer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327124)

<a id="sym-1370185"></a>

## FGPUSkinCache::DispatchUpdateSkinTangentsTrianglePass

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 288 · prototype

```
void FGPUSkinCache::DispatchUpdateSkinTangentsTrianglePass(FRHICommandList & RHICmdList,FGPUSkinCacheEntry * Entry,int32 SectionIndex,FSkinCacheRWBuffer * & StagingBuffer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327125)

<a id="sym-1370186"></a>

## FGPUSkinCache::Cleanup

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 290 · prototype

```
void FGPUSkinCache::Cleanup()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327115)

<a id="sym-1370187"></a>

## FGPUSkinCache::ReleaseSkinCacheEntry

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 291 · prototype

```
void FGPUSkinCache::ReleaseSkinCacheEntry(FGPUSkinCacheEntry * SkinCacheEntry)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327152)

<a id="sym-1370188"></a>

## FGPUSkinCache::InvalidateAllEntries

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 292 · prototype

```
void FGPUSkinCache::InvalidateAllEntries()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327154)

<a id="sym-1370189"></a>

## FGPUSkinCache::GetNextTransitionFence

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 306 · function

```
uint32 FGPUSkinCache::GetNextTransitionFence()
```

AST · строки 306–306

```
306 Возвращает ++TransitionFence
```

<a id="sym-1370190"></a>

## FGPUSkinCache::PrintMemorySummary

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 309 · prototype

```
void FGPUSkinCache::PrintMemorySummary() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327162)

<a id="sym-1370191"></a>

## FGPUSkinCache::GetSkeletalMeshObjectName

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 310 · prototype

```
FString FGPUSkinCache::GetSkeletalMeshObjectName(const FSkeletalMeshObject * GPUSkin) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327163)

<a id="sym-1370192"></a>

## FGPUSkinCache::GetSkeletalMeshObjectDebugName

Source/Runtime/Engine/Public/GPUSkinCache.h, строка 311 · prototype

```
FDebugName FGPUSkinCache::GetSkeletalMeshObjectDebugName(const FSkeletalMeshObject * GPUSkin) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327164)

<a id="sym-1370193"></a>

## FGPUSkinCacheVisualizationData::Initialize

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 35 · prototype

```
void FGPUSkinCacheVisualizationData::Initialize()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327169)

Комментарий исходника

```
Initialize the system.
```

<a id="sym-1370194"></a>

## FGPUSkinCacheVisualizationData::IsInitialized

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 38 · function

```
bool FGPUSkinCacheVisualizationData::IsInitialized() const
```

Возвращает результат bIsInitialized.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает bIsInitialized.load(std::memory_order_relaxed)
```

<a id="sym-1370195"></a>

## FGPUSkinCacheVisualizationData::IsActive

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 41 · prototype

```
bool FGPUSkinCacheVisualizationData::IsActive() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327172)

Комментарий исходника

```
Check if visualization is active.
```

<a id="sym-1370196"></a>

## FGPUSkinCacheVisualizationData::Update

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 44 · prototype

```
bool FGPUSkinCacheVisualizationData::Update(const FName & InViewMode)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327173)

Комментарий исходника

```
Update visualization state.
```

<a id="sym-1370197"></a>

## FGPUSkinCacheVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 47 · prototype

```
FText FGPUSkinCacheVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327175)

Комментарий исходника

```
Get the display name of a named mode from the available mode map. *
```

<a id="sym-1370198"></a>

## FGPUSkinCacheVisualizationData::GetModeType

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 49 · prototype

```
FModeType FGPUSkinCacheVisualizationData::GetModeType(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327176)

<a id="sym-1370199"></a>

## FGPUSkinCacheVisualizationData::GetModeMap

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 51 · function

```
const TModeMap & FGPUSkinCacheVisualizationData::GetModeMap() const
```

Границы Ctags · строки 51–54

```
53 Возвращает ModeMap
```

<a id="sym-1370200"></a>

## FGPUSkinCacheVisualizationData::GetActiveModeType

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 56 · function

```
FModeType FGPUSkinCacheVisualizationData::GetActiveModeType() const
```

AST · строки 56–59

```
58 Возвращает ActiveVisualizationModeType
```

<a id="sym-1370201"></a>

## FGPUSkinCacheVisualizationData::GetActiveModeName

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 61 · function

```
const FName & FGPUSkinCacheVisualizationData::GetActiveModeName() const
```

Границы Ctags · строки 61–64

```
63 Возвращает ActiveVisualizationModeName
```

<a id="sym-1370202"></a>

## FGPUSkinCacheVisualizationData::GetVisualizeConsoleCommandName

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 67 · function

```
const TCHAR * FGPUSkinCacheVisualizationData::GetVisualizeConsoleCommandName()
```

Возвращает результат TEXT с аргументами "r.SkinCache.Visualize". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TEXT("r.SkinCache.Visualize")
```

<a id="sym-1370203"></a>

## FGPUSkinCacheVisualizationData::ConfigureConsoleCommand

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 74 · prototype

```
void FGPUSkinCacheVisualizationData::ConfigureConsoleCommand()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327170)

Комментарий исходника

```
Internal helper function for creating the VirtualShadowMap visualization system console commands.
```

<a id="sym-1370204"></a>

## FGPUSkinCacheVisualizationData::AddVisualizationMode

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 76 · prototype

```
void FGPUSkinCacheVisualizationData::AddVisualizationMode(const TCHAR * ModeString,const FText & ModeText,const FText & ModeDesc,const FModeType ModeType)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327174)

<a id="sym-1370205"></a>

## FGPUSkinCacheVisualizationData::SetActiveMode

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 83 · prototype

```
void FGPUSkinCacheVisualizationData::SetActiveMode(FModeType ModeType,const FName & ModeName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327171)

<a id="sym-1370206"></a>

## GetGPUSkinCacheVisualizationData

Source/Runtime/Engine/Public/GPUSkinCacheVisualizationData.h, строка 101 · prototype

```
FGPUSkinCacheVisualizationData & GetGPUSkinCacheVisualizationData()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327177)

<a id="sym-1370207"></a>

## SkinningTools::GetRigidInfluenceIndex

Source/Runtime/Engine/Public/GPUSkinPublicDefs.h, строка 32 · function

```
int32 SkinningTools::GetRigidInfluenceIndex()
```

AST · строки 32–40

```
35 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
36   Возвращает 0
37   Ветка препроцессора — #else
38     Возвращает 3
```

<a id="sym-1370208"></a>

## FSharedPoolPolicyData::GetPoolBucketIndex

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 45 · prototype

```
uint32 FSharedPoolPolicyData::GetPoolBucketIndex(uint32 Size)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327181)

Комментарий исходника

```
Get the pool bucket index from the size
@param Size the number of bytes for the resource 
@returns The bucket index.
```

<a id="sym-1370209"></a>

## FSharedPoolPolicyData::GetPoolBucketSize

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 51 · prototype

```
uint32 FSharedPoolPolicyData::GetPoolBucketSize(uint32 Bucket)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327182)

Комментарий исходника

```
Get the pool bucket size from the index
@param Bucket the bucket index
@returns The bucket size.
```

<a id="sym-1370210"></a>

## FVertexBufferAndSRV::FVertexBufferAndSRV

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 61 · prototype

```
FVertexBufferAndSRV::FVertexBufferAndSRV()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370211"></a>

## FVertexBufferAndSRV::FVertexBufferAndSRV

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 63 · function

```
FVertexBufferAndSRV::FVertexBufferAndSRV(FVertexBufferAndSRV && RHS)
```

AST · строки 63–66

```
65 Записывает в *this значение MoveTemp(RHS)
```

<a id="sym-1370212"></a>

## FVertexBufferAndSRV::operator =

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 68 · function

```
FVertexBufferAndSRV & FVertexBufferAndSRV::operator =(FVertexBufferAndSRV && RHS)
```

Границы Ctags · строки 68–74

```
70 Записывает в VertexBufferRHI значение MoveTemp(RHS.VertexBufferRHI)
71 Записывает в VertexBufferSRV значение MoveTemp(RHS.VertexBufferSRV)
72 Записывает в Size значение RHS.Size
73 Возвращает *this
```

<a id="sym-1370213"></a>

## FVertexBufferAndSRV::FVertexBufferAndSRV

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 76 · function

```
FVertexBufferAndSRV::FVertexBufferAndSRV(const FVertexBufferAndSRV & RHS)
```

AST · строки 76–79

```
78 Записывает в *this значение RHS
```

<a id="sym-1370214"></a>

## FVertexBufferAndSRV::operator =

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 81 · function

```
FVertexBufferAndSRV & FVertexBufferAndSRV::operator =(const FVertexBufferAndSRV & RHS)
```

Границы Ctags · строки 81–87

```
83 Записывает в VertexBufferRHI значение RHS.VertexBufferRHI
84 Записывает в VertexBufferSRV значение RHS.VertexBufferSRV
85 Записывает в Size значение RHS.Size
86 Возвращает *this
```

<a id="sym-1370215"></a>

## FVertexBufferAndSRV::SafeRelease

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 89 · function

```
void FVertexBufferAndSRV::SafeRelease()
```

AST · строки 89–94

```
91 Вызывает VertexBufferRHI.SafeRelease()
92 Вызывает VertexBufferSRV.SafeRelease()
93 Записывает в Size значение 0
```

<a id="sym-1370216"></a>

## IsValidRef

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 106 · function

```
bool IsValidRef(const FVertexBufferAndSRV & Buffer)
```

AST · строки 106–109

```
108 Возвращает IsValidRef(Buffer.VertexBufferRHI) && IsValidRef(Buffer.VertexBufferSRV)
```

<a id="sym-1370217"></a>

## FBoneBufferPoolPolicy::CreateResource

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 125 · prototype

```
FVertexBufferAndSRV FBoneBufferPoolPolicy::CreateResource(FRHICommandListBase & RHICmdList,FSharedPoolPolicyData::CreationArguments Args)
```

Комментарий исходника

```
Creates the resource 
@param Args The buffer size in bytes.
```

<a id="sym-1370218"></a>

## FBoneBufferPoolPolicy::GetCreationArguments

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 131 · prototype

```
FSharedPoolPolicyData::CreationArguments FBoneBufferPoolPolicy::GetCreationArguments(const FVertexBufferAndSRV & Resource)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327184)

Комментарий исходника

```
Gets the arguments used to create resource
@param Resource The buffer to get data for.
@returns The arguments used to create the buffer.
```

<a id="sym-1370219"></a>

## FBoneBufferPoolPolicy::FreeResource

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 136 · prototype

```
void FBoneBufferPoolPolicy::FreeResource(const FVertexBufferAndSRV & Resource)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327185)

Комментарий исходника

```
Frees the resource
@param Resource The buffer to prepare for release from the pool permanently.
```

<a id="sym-1370220"></a>

## FBoneBufferPool::~FBoneBufferPool

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 144 · prototype

```
FBoneBufferPool::~FBoneBufferPool()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327187)

Комментарий исходника

```
Destructor
```

<a id="sym-1370221"></a>

## FBoneBufferPool::GetBufferSize

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 146 · prototype

```
uint32 FBoneBufferPool::GetBufferSize(uint32 NumBones)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327189)

<a id="sym-1370222"></a>

## FBoneBufferPool::GetStatId

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 149 · prototype

```
TStatId FBoneBufferPool::GetStatId() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327188)

<a id="sym-1370223"></a>

## FUnifiedBoneBuffer::FUnifiedBoneBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 156 · prototype

```
FUnifiedBoneBuffer::FUnifiedBoneBuffer(TConstArrayView<FBoneIndexType> BoneMap)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327194)

<a id="sym-1370224"></a>

## FUnifiedBoneBuffer::~FUnifiedBoneBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 157 · prototype

```
FUnifiedBoneBuffer::~FUnifiedBoneBuffer()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327195)

<a id="sym-1370225"></a>

## FUnifiedBoneBuffer::Allocate

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 159 · prototype

```
void FUnifiedBoneBuffer::Allocate(FRHICommandList & RHICmdList,bool bPrevious)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327196)

<a id="sym-1370226"></a>

## FUnifiedBoneBuffer::Update

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 161 · prototype

```
void FUnifiedBoneBuffer::Update(FRHICommandList & RHICmdList,const FName & AssetPathName,TConstArrayView<FMatrix44f> ReferenceToLocalMatrices,bool bPrevious)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327197)

<a id="sym-1370227"></a>

## FUnifiedBoneBuffer::FlipBuffers

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 163 · function

```
void FUnifiedBoneBuffer::FlipBuffers()
```

AST · строки 163–166

```
165 Записывает в CurrentIndex значение 1 - CurrentIndex
```

<a id="sym-1370228"></a>

## FUnifiedBoneBuffer::GetBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 168 · function

```
FVertexBufferAndSRV & FUnifiedBoneBuffer::GetBuffer(bool bPrevious)
```

Границы Ctags · строки 168–171

```
170 Возвращает Buffers[CurrentIndex ^ (uint32)bPrevious]
```

<a id="sym-1370229"></a>

## FUnifiedBoneBuffer::GetBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 173 · function

```
const FVertexBufferAndSRV & FUnifiedBoneBuffer::GetBuffer(bool bPrevious) const
```

Границы Ctags · строки 173–176

```
175 Возвращает Buffers[CurrentIndex ^ (uint32)bPrevious]
```

<a id="sym-1370230"></a>

## FUnifiedBoneBuffer::GetBoneMap

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 178 · function

```
TConstArrayView<FBoneIndexType> FUnifiedBoneBuffer::GetBoneMap() const
```

AST · строки 178–181

```
180 Возвращает BoneMap
```

<a id="sym-1370231"></a>

## FUnifiedBoneBuffer::GetNumBones

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 183 · function

```
uint32 FUnifiedBoneBuffer::GetNumBones() const
```

Возвращает результат BoneMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает BoneMap.Num()
```

<a id="sym-1370232"></a>

## FUnifiedBoneBuffer::GetBufferSize

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 188 · function

```
uint32 FUnifiedBoneBuffer::GetBufferSize() const
```

AST · строки 188–191

```
190 Возвращает BufferSize
```

<a id="sym-1370233"></a>

## FClothBufferPoolPolicy::CreateResource

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 207 · prototype

```
FVertexBufferAndSRV FClothBufferPoolPolicy::CreateResource(FRHICommandListBase & RHICmdList,FSharedPoolPolicyData::CreationArguments Args)
```

Комментарий исходника

```
Creates the resource 
@param Args The buffer size in bytes.
```

<a id="sym-1370234"></a>

## FClothBufferPool::~FClothBufferPool

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 215 · prototype

```
FClothBufferPool::~FClothBufferPool()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327190)

Комментарий исходника

```
Destructor
```

<a id="sym-1370235"></a>

## FClothBufferPool::GetStatId

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 218 · prototype

```
TStatId FClothBufferPool::GetStatId() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327191)

<a id="sym-1370236"></a>

## FGPUBaseSkinVertexFactory::FUpdateScope::FUpdateScope

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 271 · prototype

```
FGPUBaseSkinVertexFactory::FUpdateScope::FUpdateScope()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327264)

<a id="sym-1370237"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::FShaderDataType

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 280 · function

```
FGPUBaseSkinVertexFactory::FShaderDataType::FShaderDataType()
```

AST · строки 280–286

```
283 Записывает в MaxGPUSkinBones значение GetMaxGPUSkinBones()
284 Вызывает check(MaxGPUSkinBones <= GHardwareMaxGPUSkinBones)
285 Вызывает FMemory::Memset(&SkinningHeader, 0, sizeof(FSkinningHeader))
```

<a id="sym-1370238"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::AllocateBoneBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 288 · prototype

```
void FGPUBaseSkinVertexFactory::FShaderDataType::AllocateBoneBuffer(FRHICommandList & RHICmdList,uint32 BufferSize,FVertexBufferAndSRV & OutBoneBuffer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327198)

<a id="sym-1370239"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::UpdateBoneData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 290 · prototype

```
void FGPUBaseSkinVertexFactory::FShaderDataType::UpdateBoneData(FRHICommandList & RHICmdList,const FName & AssetPathName,TConstArrayView<FMatrix44f> ReferenceToLocalMatrices,TConstArrayView<FBoneIndexType> BoneMap,FRHIBuffer * VertexBufferRHI)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327200)

<a id="sym-1370240"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::ReleaseBoneData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 297 · prototype

```
void FGPUBaseSkinVertexFactory::FShaderDataType::ReleaseBoneData()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327199)

<a id="sym-1370241"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::HasBoneBufferForReading

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 299 · function

```
bool FGPUBaseSkinVertexFactory::FShaderDataType::HasBoneBufferForReading(bool bPrevious) const
```

AST · строки 299–308

```
301 Записывает в bPrevious значение GetPreviousForRead(bPrevious)
302 Объявляет — const FVertexBufferAndSRV* Output = &GetBoneBufferInternal(bPrevious);
303 Если (bPrevious && !Output->VertexBufferRHI.IsValid())
305   Записывает в Output значение &GetBoneBufferInternal(false)
307 Возвращает Output->VertexBufferRHI.IsValid()
```

<a id="sym-1370242"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::GetBoneBufferForReading

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 310 · function

```
const FVertexBufferAndSRV & FGPUBaseSkinVertexFactory::FShaderDataType::GetBoneBufferForReading(bool bPrevious) const
```

Границы Ctags · строки 310–326

```
312 Записывает в bPrevious значение GetPreviousForRead(bPrevious)
313 Объявляет — const FVertexBufferAndSRV* Output = &GetBoneBufferInternal(bPrevious);
315 Если (!Output->VertexBufferRHI.IsValid())
318   Вызывает checkf(bPrevious, TEXT("Trying to access current bone buffer for reading, but it is null. BoneBuffer[0] = %p, BoneBuffer[1] = %p, CurrentRevisionNumber = %u, PreviousRevisionNumber = %u"), BoneBuffer[0].VertexBufferRHI.GetReference(), BoneBuffer[1].VertexBufferRHI.GetReference(), CurrentRevisionNumber, PreviousRevisionNumber)
321   Записывает в Output значение &GetBoneBufferInternal(false)
322   Вызывает check(Output->VertexBufferRHI.IsValid())
325 Возвращает *Output
```

<a id="sym-1370243"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::GetBoneBufferForWriting

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 328 · function

```
FVertexBufferAndSRV & FGPUBaseSkinVertexFactory::FShaderDataType::GetBoneBufferForWriting(bool bPrevious)
```

Границы Ctags · строки 328–331

```
330 Возвращает const_cast<FVertexBufferAndSRV&>(GetBoneBufferInternal(bPrevious))
```

<a id="sym-1370244"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::SetRevisionNumbers

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 333 · function

```
void FGPUBaseSkinVertexFactory::FShaderDataType::SetRevisionNumbers(uint32 InCurrentRevisionNumber,uint32 InPreviousRevisionNumber)
```

AST · строки 333–338

```
335 Записывает в PreviousRevisionNumber значение InPreviousRevisionNumber != INDEX_NONE ? InPreviousRevisionNumber : CurrentRevisionNumber
336 Записывает в CurrentRevisionNumber значение InCurrentRevisionNumber
337 Записывает в CurrentBuffer значение 1 - CurrentBuffer
```

<a id="sym-1370245"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::GetRevisionNumber

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 340 · function

```
uint32 FGPUBaseSkinVertexFactory::FShaderDataType::GetRevisionNumber(bool bPrevious) const
```

Выбирает возвращаемое выражение по условию bPrevious. При истинном условии вычисляется PreviousRevisionNumber, при ложном — CurrentRevisionNumber.

AST · строки 340–343

```
342 Возвращает bPrevious ? PreviousRevisionNumber : CurrentRevisionNumber
```

<a id="sym-1370246"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::SetCurrentRevisionNumber

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 346 · function

```
void FGPUBaseSkinVertexFactory::FShaderDataType::SetCurrentRevisionNumber(uint32)
```

AST · строки 346–346

```
346 Пустое тело функции.
```

<a id="sym-1370247"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::GetPreviousForRead

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 371 · function

```
bool FGPUBaseSkinVertexFactory::FShaderDataType::GetPreviousForRead(bool bPrevious) const
```

AST · строки 371–376

```
375 Возвращает (CurrentRevisionNumber - PreviousRevisionNumber) <= 1 ? bPrevious : false
```

<a id="sym-1370248"></a>

## FGPUBaseSkinVertexFactory::FShaderDataType::GetBoneBufferInternal

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 378 · function

```
const FVertexBufferAndSRV & FGPUBaseSkinVertexFactory::FShaderDataType::GetBoneBufferInternal(bool bPrevious) const
```

Границы Ctags · строки 378–381

```
380 Возвращает BoneBuffer[CurrentBuffer ^ (uint32)bPrevious]
```

<a id="sym-1370249"></a>

## FGPUBaseSkinVertexFactory::FGPUBaseSkinVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 395 · prototype

```
FGPUBaseSkinVertexFactory::FGPUBaseSkinVertexFactory(const FInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327201)

<a id="sym-1370250"></a>

## FGPUBaseSkinVertexFactory::FGPUBaseSkinVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 398 · function

```
FGPUBaseSkinVertexFactory::FGPUBaseSkinVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,uint32 InNumBones,uint32 InNumVertices,uint32 InBaseVertexIndex,bool bInUsedForPassthroughVertexFactory)
```

AST · строки 398–407

```
399 Инициализирует — : FGPUBaseSkinVertexFactory(FInitializer { .FeatureLevel = InFeatureLevel , .NumBones = InNumBones , .NumVertices = InNumVertices , .BaseVertexIndex = InBaseVertexIndex , .bUsedForPassthroughVertexFactory = bInUsedForPassthroughVertexFactory })
407 Пустое тело функции.
```

<a id="sym-1370251"></a>

## FGPUBaseSkinVertexFactory::~FGPUBaseSkinVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 409 · prototype

```
FGPUBaseSkinVertexFactory::~FGPUBaseSkinVertexFactory()
```

Явное объявление · строки 409–409

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370252"></a>

## FGPUBaseSkinVertexFactory::GetShaderData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 412 · function

```
FShaderDataType & FGPUBaseSkinVertexFactory::GetShaderData()
```

Границы Ctags · строки 412–415

```
414 Возвращает ShaderData
```

<a id="sym-1370253"></a>

## FGPUBaseSkinVertexFactory::GetShaderData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 417 · function

```
const FShaderDataType & FGPUBaseSkinVertexFactory::GetShaderData() const
```

Границы Ctags · строки 417–420

```
419 Возвращает ShaderData
```

<a id="sym-1370254"></a>

## FGPUBaseSkinVertexFactory::SetData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 422 · prototype

```
void FGPUBaseSkinVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FGPUSkinDataType * InData)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327212)

<a id="sym-1370255"></a>

## FGPUBaseSkinVertexFactory::GetBoneBufferSize

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 424 · function

```
uint32 FGPUBaseSkinVertexFactory::GetBoneBufferSize() const
```

AST · строки 424–427

```
426 Возвращает BoneBufferSize
```

<a id="sym-1370256"></a>

## FGPUBaseSkinVertexFactory::GetNumBones

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 429 · function

```
uint32 FGPUBaseSkinVertexFactory::GetNumBones() const
```

AST · строки 429–432

```
431 Возвращает NumBones
```

<a id="sym-1370257"></a>

## FGPUBaseSkinVertexFactory::GetBoneOffset

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 434 · function

```
uint32 FGPUBaseSkinVertexFactory::GetBoneOffset() const
```

AST · строки 434–437

```
436 Возвращает BoneOffset
```

<a id="sym-1370258"></a>

## FGPUBaseSkinVertexFactory::GetNumVertices

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 439 · function

```
uint32 FGPUBaseSkinVertexFactory::GetNumVertices() const
```

AST · строки 439–442

```
441 Возвращает NumVertices
```

<a id="sym-1370259"></a>

## FGPUBaseSkinVertexFactory::GetBaseVertexIndex

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 444 · function

```
uint32 FGPUBaseSkinVertexFactory::GetBaseVertexIndex() const
```

AST · строки 444–447

```
446 Возвращает BaseVertexIndex
```

<a id="sym-1370260"></a>

## FGPUBaseSkinVertexFactory::GetMinimumPerPlatformMaxGPUSkinBonesValue

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 452 · prototype

```
int32 FGPUBaseSkinVertexFactory::GetMinimumPerPlatformMaxGPUSkinBonesValue()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327202)

Комментарий исходника

```
Return the smallest platform MaxGPUSkinBones value.
```

<a id="sym-1370261"></a>

## FGPUBaseSkinVertexFactory::GetMaxGPUSkinBones

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 453 · prototype

```
int32 FGPUBaseSkinVertexFactory::GetMaxGPUSkinBones(const class ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327203)

<a id="sym-1370262"></a>

## FGPUBaseSkinVertexFactory::UseUnlimitedBoneInfluences

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 457 · prototype

```
bool FGPUBaseSkinVertexFactory::UseUnlimitedBoneInfluences(uint32 MaxBoneInfluences,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327204)

<a id="sym-1370263"></a>

## FGPUBaseSkinVertexFactory::GetUnlimitedBoneInfluences

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 458 · prototype

```
bool FGPUBaseSkinVertexFactory::GetUnlimitedBoneInfluences(const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327205)

<a id="sym-1370264"></a>

## FGPUBaseSkinVertexFactory::GetBoneInfluenceLimitForAsset

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 469 · prototype

```
int32 FGPUBaseSkinVertexFactory::GetBoneInfluenceLimitForAsset(int32 AssetProvidedLimit,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327206)

Комментарий исходника

```
Returns the maximum number of bone influences that should be used for a skeletal mesh, given
the user-requested limit.

If the requested limit is 0, the limit will be determined from the project settings.

The return value is guaranteed to be greater than zero, but note that it may be higher than
the maximum supported bone influences.
```

<a id="sym-1370265"></a>

## FGPUBaseSkinVertexFactory::GetAlwaysUseDeformerForUnlimitedBoneInfluences

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 475 · prototype

```
bool FGPUBaseSkinVertexFactory::GetAlwaysUseDeformerForUnlimitedBoneInfluences(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327207)

Комментарий исходника

```
Returns true if mesh LODs with Unlimited Bone Influences must always be rendered using a
Mesh Deformer for the given shader platform.
```

<a id="sym-1370266"></a>

## FGPUBaseSkinVertexFactory::UpdateMorphState

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 478 · prototype

```
void FGPUBaseSkinVertexFactory::UpdateMorphState(FRHICommandListBase & RHICmdList,bool bUseMorphTarget)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327216)

Комментарий исходника

```
Morph vertex factory functions
```

<a id="sym-1370267"></a>

## FGPUBaseSkinVertexFactory::GetMorphVertexBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 479 · prototype

```
const class FMorphVertexBuffer * FGPUBaseSkinVertexFactory::GetMorphVertexBuffer(bool bPrevious) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327218)

<a id="sym-1370268"></a>

## FGPUBaseSkinVertexFactory::GetMorphVertexBufferUpdatedFrameNumber

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 480 · prototype

```
uint32 FGPUBaseSkinVertexFactory::GetMorphVertexBufferUpdatedFrameNumber() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327219)

<a id="sym-1370269"></a>

## FGPUBaseSkinVertexFactory::GetClothVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 483 · function

```
class:FGPUBaseSkinAPEXClothVertexFactory * FGPUBaseSkinVertexFactory::GetClothVertexFactory()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 483–483

```
483 Возвращает nullptr
```

<a id="sym-1370270"></a>

## FGPUBaseSkinVertexFactory::GetClothVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 484 · function

```
class:FGPUBaseSkinAPEXClothVertexFactory const * FGPUBaseSkinVertexFactory::GetClothVertexFactory() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 484–484

```
484 Возвращает nullptr
```

<a id="sym-1370271"></a>

## FGPUBaseSkinVertexFactory::GetBoneInfluenceType

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 486 · function

```
GPUSkinBoneInfluenceType FGPUBaseSkinVertexFactory::GetBoneInfluenceType() const
```

AST · строки 486–486

```
486 Возвращает DefaultBoneInfluence
```

<a id="sym-1370272"></a>

## FGPUBaseSkinVertexFactory::GetNumBoneInfluences

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 487 · function

```
uint32 FGPUBaseSkinVertexFactory::GetNumBoneInfluences() const
```

AST · строки 487–487

```
487 Возвращает Data.IsValid() ? Data->NumBoneInfluences : 0
```

<a id="sym-1370273"></a>

## FGPUBaseSkinVertexFactory::Use16BitBoneIndex

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 488 · function

```
bool FGPUBaseSkinVertexFactory::Use16BitBoneIndex() const
```

AST · строки 488–488

```
488 Возвращает Data.IsValid() ? Data->bUse16BitBoneIndex : false
```

<a id="sym-1370274"></a>

## FGPUBaseSkinVertexFactory::GetPositionsSRV

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 489 · function

```
const FShaderResourceViewRHIRef FGPUBaseSkinVertexFactory::GetPositionsSRV() const
```

AST · строки 489–489

```
489 Возвращает Data.IsValid() ? Data->PositionComponentSRV : nullptr
```

<a id="sym-1370275"></a>

## FGPUBaseSkinVertexFactory::GetTangentsSRV

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 490 · function

```
const FShaderResourceViewRHIRef FGPUBaseSkinVertexFactory::GetTangentsSRV() const
```

AST · строки 490–490

```
490 Возвращает Data.IsValid() ? Data->TangentsSRV : nullptr
```

<a id="sym-1370276"></a>

## FGPUBaseSkinVertexFactory::GetTextureCoordinatesSRV

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 491 · function

```
const FShaderResourceViewRHIRef FGPUBaseSkinVertexFactory::GetTextureCoordinatesSRV() const
```

AST · строки 491–491

```
491 Возвращает Data.IsValid() ? Data->TextureCoordinatesSRV : nullptr
```

<a id="sym-1370277"></a>

## FGPUBaseSkinVertexFactory::GetColorComponentsSRV

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 492 · function

```
const FShaderResourceViewRHIRef FGPUBaseSkinVertexFactory::GetColorComponentsSRV() const
```

AST · строки 492–492

```
492 Возвращает Data.IsValid() ? Data->ColorComponentsSRV : nullptr
```

<a id="sym-1370278"></a>

## FGPUBaseSkinVertexFactory::GetNumTexCoords

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 493 · function

```
uint32 FGPUBaseSkinVertexFactory::GetNumTexCoords() const
```

AST · строки 493–493

```
493 Возвращает Data.IsValid() ? Data->NumTexCoords : 0
```

<a id="sym-1370279"></a>

## FGPUBaseSkinVertexFactory::GetColorIndexMask

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 494 · function

```
const uint32 FGPUBaseSkinVertexFactory::GetColorIndexMask() const
```

AST · строки 494–494

```
494 Возвращает Data.IsValid() ? Data->ColorIndexMask : 0
```

<a id="sym-1370280"></a>

## FGPUBaseSkinVertexFactory::IsMorphTarget

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 495 · function

```
bool FGPUBaseSkinVertexFactory::IsMorphTarget() const
```

AST · строки 495–495

```
495 Возвращает Data.IsValid() ? Data->bMorphTarget : false
```

<a id="sym-1370281"></a>

## FGPUBaseSkinVertexFactory::GetTriangleSortingPositionSRV

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 497 · function

```
FShaderResourceViewRHIRef FGPUBaseSkinVertexFactory::GetTriangleSortingPositionSRV() const
```

Возвращает результат GetPositionsSRV без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает GetPositionsSRV()
```

<a id="sym-1370282"></a>

## FGPUBaseSkinVertexFactory::UpdateUniformBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 502 · prototype

```
void FGPUBaseSkinVertexFactory::UpdateUniformBuffer(FRHICommandListBase & RHICmdList,const FSkinningHeader * SkinningHeader,FRHIShaderResourceView * TransformDataBufferSRV)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327215)

<a id="sym-1370283"></a>

## FGPUBaseSkinVertexFactory::GetUniformBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 504 · function

```
FRHIUniformBuffer * FGPUBaseSkinVertexFactory::GetUniformBuffer() const
```

AST · строки 504–507

```
506 Возвращает UniformBuffer
```

<a id="sym-1370284"></a>

## FGPUBaseSkinVertexFactory::GetPositionStreamComponent

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 509 · function

```
const FVertexStreamComponent & FGPUBaseSkinVertexFactory::GetPositionStreamComponent() const
```

Границы Ctags · строки 509–513

```
511 Вызывает check(Data.IsValid() && Data->PositionComponent.VertexBuffer != nullptr)
512 Возвращает Data->PositionComponent
```

<a id="sym-1370285"></a>

## FGPUBaseSkinVertexFactory::GetTangentStreamComponent

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 515 · function

```
const FVertexStreamComponent & FGPUBaseSkinVertexFactory::GetTangentStreamComponent(int Index) const
```

Границы Ctags · строки 515–519

```
517 Вызывает check(Data.IsValid() && Data->TangentBasisComponents[Index].VertexBuffer != nullptr)
518 Возвращает Data->TangentBasisComponents[Index]
```

<a id="sym-1370286"></a>

## FGPUBaseSkinVertexFactory::CopyDataTypeForLocalVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 521 · prototype

```
void FGPUBaseSkinVertexFactory::CopyDataTypeForLocalVertexFactory(FLocalVertexFactory::FDataType & OutDestData) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327217)

<a id="sym-1370287"></a>

## FGPUBaseSkinVertexFactory::GetOverrideVertexStreams

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 523 · prototype

```
void FGPUBaseSkinVertexFactory::GetOverrideVertexStreams(FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327220)

<a id="sym-1370288"></a>

## FGPUBaseSkinVertexFactory::IsReadyForStaticMeshCaching

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 525 · function

```
bool FGPUBaseSkinVertexFactory::IsReadyForStaticMeshCaching() const
```

Результат определяет оператор != для левого операнда UniformBuffer и правого операнда nullptr.

AST · строки 525–525

```
525 Возвращает UniformBuffer != nullptr
```

<a id="sym-1370289"></a>

## FGPUBaseSkinVertexFactory::MarkUniformBufferDirty

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 527 · function

```
void FGPUBaseSkinVertexFactory::MarkUniformBufferDirty()
```

Выполняет присваивание bUniformBufferDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 527–530

```
529 Записывает в bUniformBufferDirty значение true
```

<a id="sym-1370290"></a>

## FGPUBaseSkinVertexFactory::IsUniformBufferValid

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 532 · function

```
bool FGPUBaseSkinVertexFactory::IsUniformBufferValid() const
```

Возвращает результат UniformBuffer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает UniformBuffer.IsValid()
```

<a id="sym-1370291"></a>

## FGPUBaseSkinVertexFactory::InitRHI

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 538 · prototype

```
void FGPUBaseSkinVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327213)

<a id="sym-1370292"></a>

## FGPUBaseSkinVertexFactory::ReleaseRHI

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 539 · prototype

```
void FGPUBaseSkinVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327214)

<a id="sym-1370293"></a>

## FGPUBaseSkinVertexFactory::AddVertexElements

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 546 · prototype

```
void FGPUBaseSkinVertexFactory::AddVertexElements(FVertexDeclarationElementList & OutElements)
```

Явное объявление · строки 546–546

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370294"></a>

## TGPUSkinVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 574 · prototype

```
TGPUSkinVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(TGPUSkinVertexFactory<BoneInfluenceType>)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-1370295"></a>

## TGPUSkinVertexFactory::TGPUSkinVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 577 · function

```
TGPUSkinVertexFactory::TGPUSkinVertexFactory(const FInitializer & Initializer)
```

AST · строки 577–579

```
578 Инициализирует — : FGPUBaseSkinVertexFactory(Initializer)
579 Пустое тело функции.
```

<a id="sym-1370296"></a>

## TGPUSkinVertexFactory::TGPUSkinVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 582 · function

```
TGPUSkinVertexFactory::TGPUSkinVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,uint32 InNumBones,uint32 InNumVertices,uint32 InBaseVertexIndex,bool bInUsedForPassthroughVertexFactory)
```

AST · строки 582–586

```
584 Инициализирует — : FGPUBaseSkinVertexFactory(InFeatureLevel, InNumBones, InNumVertices, InBaseVertexIndex, bInUsedForPassthroughVertexFactory)
586 Пустое тело функции.
```

<a id="sym-1370297"></a>

## TGPUSkinVertexFactory::GetBoneInfluenceType

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 588 · function

```
GPUSkinBoneInfluenceType TGPUSkinVertexFactory::GetBoneInfluenceType() const
```

AST · строки 588–591

```
590 Возвращает BoneInfluenceType
```

<a id="sym-1370298"></a>

## TGPUSkinVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 593 · prototype

```
void TGPUSkinVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327222)

<a id="sym-1370299"></a>

## TGPUSkinVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 594 · prototype

```
bool TGPUSkinVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327221)

<a id="sym-1370300"></a>

## TGPUSkinVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 596 · prototype

```
void TGPUSkinVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327223)

<a id="sym-1370301"></a>

## TGPUSkinVertexFactory::GetVertexElements

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 597 · prototype

```
void TGPUSkinVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,FGPUSkinDataType & GPUSkinData,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327225)

<a id="sym-1370302"></a>

## TGPUSkinVertexFactory::InitRHI

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 600 · prototype

```
void TGPUSkinVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327227)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1370303"></a>

## TGPUSkinVertexFactory::ReleaseRHI

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 601 · prototype

```
void TGPUSkinVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327228)

<a id="sym-1370304"></a>

## TGPUSkinVertexFactory::AddVertexElements

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 609 · prototype

```
void TGPUSkinVertexFactory::AddVertexElements(FVertexDeclarationElementList & OutElements)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327226)

Комментарий исходника

```
Add the decl elements for the streams
@param InData - type with stream components
@param OutElements - vertex decl list to modify
```

<a id="sym-1370305"></a>

## TGPUSkinVertexFactory::GetVertexElements

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 611 · prototype

```
void TGPUSkinVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,FGPUSkinDataType & GPUSkinData,FVertexDeclarationElementList & Elements,FVertexStreamList & InOutStreams,int32 & OutMorphDeltaStreamIndex)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327224)

<a id="sym-1370306"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::ClothShaderType

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 622 · function

```
FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::ClothShaderType()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 622–625

```
624 Вызывает Reset()
```

<a id="sym-1370307"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::UpdateClothSimulationData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 627 · prototype

```
void FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::UpdateClothSimulationData(FRHICommandList & RHICmdList,TConstArrayView<FVector3f> InSimulPositions,TConstArrayView<FVector3f> InSimulNormals,uint32 RevisionNumber,const FName & AssetPathName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327239)

<a id="sym-1370308"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::ReleaseClothSimulData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 634 · prototype

```
void FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::ReleaseClothSimulData()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327238)

<a id="sym-1370309"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::EnableDoubleBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 636 · function

```
void FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::EnableDoubleBuffer()
```

Выполняет присваивание bDoubleBuffer из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 636–636

```
636 Записывает в bDoubleBuffer значение true
```

<a id="sym-1370310"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::SetCurrentRevisionNumber

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 638 · prototype

```
void FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::SetCurrentRevisionNumber(uint32 RevisionNumber)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327240)

<a id="sym-1370311"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferForWriting

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 640 · prototype

```
FVertexBufferAndSRV & FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferForWriting()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327241)

<a id="sym-1370312"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::HasClothBufferForReading

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 641 · prototype

```
bool FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::HasClothBufferForReading(bool bPrevious) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327242)

<a id="sym-1370313"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferForReading

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 642 · prototype

```
const FVertexBufferAndSRV & FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferForReading(bool bPrevious) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327243)

<a id="sym-1370314"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothToLocalForWriting

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 644 · prototype

```
FMatrix44f & FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothToLocalForWriting()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327244)

<a id="sym-1370315"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothToLocalForReading

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 645 · prototype

```
const FMatrix44f & FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothToLocalForReading(bool bPrevious) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327245)

<a id="sym-1370316"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexInternal

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 661 · prototype

```
uint32 FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexInternal(bool bPrevious) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327246)

Комментарий исходника

```
Helper for GetClothBufferIndexForWriting and GetClothBufferIndexForReading
```

<a id="sym-1370317"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexForWriting

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 663 · prototype

```
uint32 FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexForWriting() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327247)

Комментарий исходника

```
Helper for GetClothBufferForWriting and GetClothToLocalForWriting
```

<a id="sym-1370318"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexForReading

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 665 · prototype

```
uint32 FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::GetClothBufferIndexForReading(bool bPrevious) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327248)

Комментарий исходника

```
Helper for GetClothBufferForReading and GetClothToLocalForReading
```

<a id="sym-1370319"></a>

## FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::Reset

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 683 · function

```
void FGPUBaseSkinAPEXClothVertexFactory::ClothShaderType::Reset()
```

AST · строки 683–693

```
685 Записывает в CurrentBuffer значение 0
686 Записывает в PreviousRevisionNumber значение 0
687 Записывает в CurrentRevisionNumber значение 0
689 Записывает в ClothToLocal[0] значение FMatrix44f::Identity
690 Записывает в ClothToLocal[1] значение FMatrix44f::Identity
692 Записывает в bDoubleBuffer значение false
```

<a id="sym-1370320"></a>

## FGPUBaseSkinAPEXClothVertexFactory::FGPUBaseSkinAPEXClothVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 696 · function

```
FGPUBaseSkinAPEXClothVertexFactory::FGPUBaseSkinAPEXClothVertexFactory(uint32 InNumInfluencesPerVertex)
```

Выполняет присваивание ClothShaderData.NumInfluencesPerVertex из InNumInfluencesPerVertex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 696–699

```
698 Записывает в ClothShaderData.NumInfluencesPerVertex значение InNumInfluencesPerVertex
```

<a id="sym-1370321"></a>

## FGPUBaseSkinAPEXClothVertexFactory::~FGPUBaseSkinAPEXClothVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 701 · function

```
FGPUBaseSkinAPEXClothVertexFactory::~FGPUBaseSkinAPEXClothVertexFactory()
```

AST · строки 701–701

```
701 Пустое тело функции.
```

<a id="sym-1370322"></a>

## FGPUBaseSkinAPEXClothVertexFactory::GetClothShaderData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 704 · function

```
ClothShaderType & FGPUBaseSkinAPEXClothVertexFactory::GetClothShaderData()
```

Границы Ctags · строки 704–707

```
706 Возвращает ClothShaderData
```

<a id="sym-1370323"></a>

## FGPUBaseSkinAPEXClothVertexFactory::GetClothShaderData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 709 · function

```
const ClothShaderType & FGPUBaseSkinAPEXClothVertexFactory::GetClothShaderData() const
```

Границы Ctags · строки 709–712

```
711 Возвращает ClothShaderData
```

<a id="sym-1370324"></a>

## FGPUBaseSkinAPEXClothVertexFactory::IsClothEnabled

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 714 · prototype

```
bool FGPUBaseSkinAPEXClothVertexFactory::IsClothEnabled(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327234)

<a id="sym-1370325"></a>

## FGPUBaseSkinAPEXClothVertexFactory::GetVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 716 · prototype

```
FGPUBaseSkinVertexFactory * FGPUBaseSkinAPEXClothVertexFactory::GetVertexFactory()
```

Явное объявление · строки 716–716

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370326"></a>

## FGPUBaseSkinAPEXClothVertexFactory::GetVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 717 · prototype

```
const FGPUBaseSkinVertexFactory * FGPUBaseSkinAPEXClothVertexFactory::GetVertexFactory() const
```

Явное объявление · строки 717–717

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370327"></a>

## FGPUBaseSkinAPEXClothVertexFactory::GetClothBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 720 · function

```
FShaderResourceViewRHIRef FGPUBaseSkinAPEXClothVertexFactory::GetClothBuffer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 720–720

```
720 Возвращает nullptr
```

<a id="sym-1370328"></a>

## FGPUBaseSkinAPEXClothVertexFactory::GetClothBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 721 · function

```
const FShaderResourceViewRHIRef FGPUBaseSkinAPEXClothVertexFactory::GetClothBuffer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 721–721

```
721 Возвращает nullptr
```

<a id="sym-1370329"></a>

## FGPUBaseSkinAPEXClothVertexFactory::GetClothIndexOffset

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 723 · function

```
uint32 FGPUBaseSkinAPEXClothVertexFactory::GetClothIndexOffset(uint32 VertexIndex,uint32 LODBias=0) const
```

AST · строки 723–723

```
723 Возвращает 0
```

<a id="sym-1370330"></a>

## TGPUSkinAPEXClothVertexFactory::DECLARE_VERTEX_FACTORY_TYPE

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 740 · prototype

```
TGPUSkinAPEXClothVertexFactory::DECLARE_VERTEX_FACTORY_TYPE(TGPUSkinAPEXClothVertexFactory<BoneInfluenceType>)
```

[Одноимённые определения макроса](macros.md#macro-385)

<a id="sym-1370331"></a>

## TGPUSkinAPEXClothVertexFactory::GetClothBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 745 · function

```
FShaderResourceViewRHIRef TGPUSkinAPEXClothVertexFactory::GetClothBuffer()
```

Выбирает возвращаемое выражение по условию ClothDataPtr. При истинном условии вычисляется ClothDataPtr->ClothBuffer, при ложном — nullptr.

AST · строки 745–748

```
747 Возвращает ClothDataPtr ? ClothDataPtr->ClothBuffer : nullptr
```

<a id="sym-1370332"></a>

## TGPUSkinAPEXClothVertexFactory::GetClothBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 750 · function

```
const FShaderResourceViewRHIRef TGPUSkinAPEXClothVertexFactory::GetClothBuffer() const
```

Выбирает возвращаемое выражение по условию ClothDataPtr. При истинном условии вычисляется ClothDataPtr->ClothBuffer, при ложном — nullptr.

AST · строки 750–753

```
752 Возвращает ClothDataPtr ? ClothDataPtr->ClothBuffer : nullptr
```

<a id="sym-1370333"></a>

## TGPUSkinAPEXClothVertexFactory::GetClothIndexOffset

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 755 · function

```
uint32 TGPUSkinAPEXClothVertexFactory::GetClothIndexOffset(uint32 VertexIndex,uint32 LODBias=0) const
```

AST · строки 755–770

```
757 Если (ClothDataPtr)
759   Перебор — for (const FClothBufferIndexMapping& Mapping : ClothDataPtr->ClothIndexMapping)
761     Если (Mapping.BaseVertexIndex == VertexIndex)
763       Возвращает Mapping.MappingOffset + Mapping.LODBiasStride * LODBias
768 Вызывает checkf(0, TEXT("Cloth Index Mapping not found for Vertex Index %u"), VertexIndex)
769 Возвращает 0
```

<a id="sym-1370334"></a>

## TGPUSkinAPEXClothVertexFactory::TGPUSkinAPEXClothVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 772 · function

```
TGPUSkinAPEXClothVertexFactory::TGPUSkinAPEXClothVertexFactory(const FGPUBaseSkinVertexFactory::FInitializer & Initializer,uint32 NumInfluencesPerVertex)
```

AST · строки 772–775

```
773 Инициализирует — : FGPUBaseSkinAPEXClothVertexFactory(NumInfluencesPerVertex) , TGPUSkinVertexFactory<BoneInfluenceType>(Initializer)
775 Пустое тело функции.
```

<a id="sym-1370335"></a>

## TGPUSkinAPEXClothVertexFactory::TGPUSkinAPEXClothVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 778 · function

```
TGPUSkinAPEXClothVertexFactory::TGPUSkinAPEXClothVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,uint32 InNumBones,uint32 InNumVertices,uint32 InBaseVertexIndex,uint32 InNumInfluencesPerVertex,bool bInUsedForPassthroughVertexFactory)
```

AST · строки 778–783

```
779 Инициализирует — : FGPUBaseSkinAPEXClothVertexFactory(InNumInfluencesPerVertex) PRAGMA_DISABLE_DEPRECATION_WARNINGS , TGPUSkinVertexFactory<BoneInfluenceType>(InFeatureLevel, InNumBones, InNumVertices, InBaseVertexIndex, bInUsedForPassthroughVertexFactory)
783 Пустое тело функции.
```

<a id="sym-1370336"></a>

## TGPUSkinAPEXClothVertexFactory::~TGPUSkinAPEXClothVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 789 · function

```
TGPUSkinAPEXClothVertexFactory::~TGPUSkinAPEXClothVertexFactory()
```

AST · строки 789–794

```
791 Вызывает checkf(!ClothDataPtr->ClothBuffer.IsValid(), TEXT("ClothBuffer RHI resource should have been released in ReleaseRHI"))
792 Операция — delete ClothDataPtr
793 Операция — (void)this->Data.Release()
```

<a id="sym-1370337"></a>

## TGPUSkinAPEXClothVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 796 · prototype

```
void TGPUSkinAPEXClothVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327249)

<a id="sym-1370338"></a>

## TGPUSkinAPEXClothVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 797 · prototype

```
bool TGPUSkinAPEXClothVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327250)

<a id="sym-1370339"></a>

## TGPUSkinAPEXClothVertexFactory::SetData

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 804 · prototype

```
void TGPUSkinAPEXClothVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FGPUSkinDataType * InData)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327251)

Комментарий исходника

```
An implementation of the interface used by TSynchronizedResource to 
update the resource with new data from the game thread.
@param	InData - new stream component data
```

<a id="sym-1370340"></a>

## TGPUSkinAPEXClothVertexFactory::GetVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 806 · function

```
FGPUBaseSkinVertexFactory * TGPUSkinAPEXClothVertexFactory::GetVertexFactory()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 806–809

```
808 Возвращает this
```

<a id="sym-1370341"></a>

## TGPUSkinAPEXClothVertexFactory::GetVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 811 · function

```
const FGPUBaseSkinVertexFactory * TGPUSkinAPEXClothVertexFactory::GetVertexFactory() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 811–814

```
813 Возвращает this
```

<a id="sym-1370342"></a>

## TGPUSkinAPEXClothVertexFactory::GetClothVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 816 · function

```
FGPUBaseSkinAPEXClothVertexFactory * TGPUSkinAPEXClothVertexFactory::GetClothVertexFactory()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 816–819

```
818 Возвращает this
```

<a id="sym-1370343"></a>

## TGPUSkinAPEXClothVertexFactory::GetClothVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 821 · function

```
FGPUBaseSkinAPEXClothVertexFactory const * TGPUSkinAPEXClothVertexFactory::GetClothVertexFactory() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 821–824

```
823 Возвращает this
```

<a id="sym-1370344"></a>

## TGPUSkinAPEXClothVertexFactory::InitRHI

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 832 · prototype

```
void TGPUSkinAPEXClothVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327252)

Комментарий исходника

```
Creates declarations for each of the vertex stream components and
initializes the device resource
```

<a id="sym-1370345"></a>

## TGPUSkinAPEXClothVertexFactory::ReleaseRHI

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 833 · prototype

```
void TGPUSkinAPEXClothVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327229)

<a id="sym-1370346"></a>

## FGPUSkinPassthroughVertexFactory::FGPUSkinPassthroughVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 884 · function

```
FGPUSkinPassthroughVertexFactory::FGPUSkinPassthroughVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,EVertexAttributeFlags InVertexAttributeMask)
```

AST · строки 884–886

```
885 Инициализирует — : FGPUSkinPassthroughVertexFactory(InFeatureLevel, InVertexAttributeMask, 0)
886 Пустое тело функции.
```

<a id="sym-1370347"></a>

## FGPUSkinPassthroughVertexFactory::FGPUSkinPassthroughVertexFactory

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 888 · prototype

```
FGPUSkinPassthroughVertexFactory::FGPUSkinPassthroughVertexFactory(ERHIFeatureLevel::Type InFeatureLevel,EVertexAttributeFlags InVertexAttributeMask,uint32 InNumVertices)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327254)

<a id="sym-1370348"></a>

## FGPUSkinPassthroughVertexFactory::FAddVertexAttributeDesc::FAddVertexAttributeDesc

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 893 · function

```
FGPUSkinPassthroughVertexFactory::FAddVertexAttributeDesc::FAddVertexAttributeDesc()
```

AST · строки 893–893

```
893 Инициализирует — : StreamBuffers(InPlace, nullptr), SRVs(InPlace, nullptr)
893 Пустое тело функции.
```

<a id="sym-1370349"></a>

## FGPUSkinPassthroughVertexFactory::ResetVertexAttributes

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 909 · prototype

```
void FGPUSkinPassthroughVertexFactory::ResetVertexAttributes(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327255)

Комментарий исходника

```
Reset all added vertex attributes and SRVs.
This doesn't reset the vertex factory itself. Call SetData() to do that.
```

<a id="sym-1370350"></a>

## FGPUSkinPassthroughVertexFactory::SetVertexAttributes

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 911 · prototype

```
void FGPUSkinPassthroughVertexFactory::SetVertexAttributes(FRHICommandListBase & RHICmdList,FGPUBaseSkinVertexFactory const * InSourceVertexFactory,FAddVertexAttributeDesc const & InDesc)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327262)

<a id="sym-1370351"></a>

## FGPUSkinPassthroughVertexFactory::SupportsPositionOnlyStream

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 914 · function

```
bool FGPUSkinPassthroughVertexFactory::SupportsPositionOnlyStream() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 914–914

```
914 Возвращает false
```

<a id="sym-1370352"></a>

## FGPUSkinPassthroughVertexFactory::SupportsPositionAndNormalOnlyStream

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 915 · function

```
bool FGPUSkinPassthroughVertexFactory::SupportsPositionAndNormalOnlyStream() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 915–915

```
915 Возвращает false
```

<a id="sym-1370353"></a>

## FGPUSkinPassthroughVertexFactory::GetOverrideVertexStreams

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 918 · prototype

```
void FGPUSkinPassthroughVertexFactory::GetOverrideVertexStreams(FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327263)

<a id="sym-1370354"></a>

## FGPUSkinPassthroughVertexFactory::GetTangentFormat

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 920 · function

```
EPixelFormat FGPUSkinPassthroughVertexFactory::GetTangentFormat() const
```

AST · строки 920–920

```
920 Возвращает TangentFormat
```

<a id="sym-1370355"></a>

## FGPUSkinPassthroughVertexFactory::GetNumVertices

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 922 · function

```
uint32 FGPUSkinPassthroughVertexFactory::GetNumVertices() const
```

AST · строки 922–922

```
922 Возвращает NumVertices
```

<a id="sym-1370356"></a>

## FGPUSkinPassthroughVertexFactory::GetVertexElements

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 924 · prototype

```
void FGPUSkinPassthroughVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,bool bSupportsManualVertexFetch,FDataType & Data,FVertexDeclarationElementList & Elements)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2491](symbols-1352.md#sym-1351637)

<a id="sym-1370357"></a>

## FGPUSkinPassthroughVertexFactory::InitRHI

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 930 · prototype

```
void FGPUSkinPassthroughVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327256)

<a id="sym-1370358"></a>

## FGPUSkinPassthroughVertexFactory::ReleaseRHI

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 931 · function

```
void FGPUSkinPassthroughVertexFactory::ReleaseRHI()
```

AST · строки 931–935

```
933 Вызывает LooseParametersUniformBuffer.SafeRelease()
934 Вызывает FLocalVertexFactory::ReleaseRHI()
```

<a id="sym-1370359"></a>

## FGPUSkinPassthroughVertexFactory::UpdateUniformBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 936 · prototype

```
void FGPUSkinPassthroughVertexFactory::UpdateUniformBuffer(FRHICommandListBase & RHICmdList,FGPUBaseSkinVertexFactory const * InSourceVertexFactory)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1645](symbols-1328.md#sym-1327262)

<a id="sym-1370360"></a>

## FGPUSkinPassthroughVertexFactory::UpdateLooseUniformBuffer

Source/Runtime/Engine/Public/GPUSkinVertexFactory.h, строка 937 · prototype

```
void FGPUSkinPassthroughVertexFactory::UpdateLooseUniformBuffer(FRHICommandListBase & RHICmdList,FGPUBaseSkinVertexFactory const * InSourceVertexFactory,uint32 InFrameNumber)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327261)

<a id="sym-1370361"></a>

## FGPUSortBuffers::FGPUSortBuffers

Source/Runtime/Engine/Public/GPUSort.h, строка 33 · function

```
FGPUSortBuffers::FGPUSortBuffers()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1370362"></a>

## GetGPUSortPassCount

Source/Runtime/Engine/Public/GPUSort.h, строка 41 · prototype

```
int32 GetGPUSortPassCount(uint32 KeyMask)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327312)

Комментарий исходника

```
Get the number of passes we will need to make in order to sort
```

<a id="sym-1370363"></a>

## SortGPUBuffers

Source/Runtime/Engine/Public/GPUSort.h, строка 52 · prototype

```
int32 SortGPUBuffers(FRHICommandList & RHICmdList,FGPUSortBuffers SortBuffers,int32 BufferIndex,uint32 KeyMask,int32 Count,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327313)

Комментарий исходника

```
Sort a buffer on the GPU.
@param SortBuffers - The buffer to sort including required views and a ping-
		pong location of appropriate size.
@param BufferIndex - Index of the buffer containing keys.
@param KeyMask - Bitmask indicating which key bits contain useful information.
@param Count - How many items in the buffer need to be sorted.
@returns The index of the buffer containing sorted results.
```

<a id="sym-1370364"></a>

## TestGPUSort

Source/Runtime/Engine/Public/GPUSort.h, строка 72 · prototype

```
void TestGPUSort(EGPUSortTest TestToRun,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327318)

Комментарий исходника

```
Test that GPU sorting works.
@param TestToRun - The test to run.
```

<a id="sym-1370365"></a>

## CopyUIntBufferToTargets

Source/Runtime/Engine/Public/GPUSortManager.h, строка 33 · prototype

```
void CopyUIntBufferToTargets(FRHICommandList & RHICmdList,ERHIFeatureLevel::Type FeatureLevel,FRHIShaderResourceView * SourceSRV,FRHIUnorderedAccessView * const * TargetUAVs,int32 * TargetSizes,int32 StartingOffset,int32 NumTargets)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327339)

Комментарий исходника

```
Copy one uint buffer into several overlapping targets.
Each target is expected to be bigger than the previous one, so that copy resumes where it left.
Ex : (ABCDEFGHIJK) -> (ABC--, ---DEFGHI-, ---------JK---)
This is essentially used to manage growable buffers in cases the
binding needs to be set before the final size required is known. 
In this scenario, the smaller buffers are temporary and only the final (biggest) buffer
becomes persistent, this is why it has apparently unused space at the beginning but
it will be used the next frame to hold all of the data.
Note that required calls to RHICmdList.Transition need to be handled before and after this function.

@param RHICmdList - The command list used to issue the dispatch.
@param FeatureLevel - The current feature level, used to access the global shadermap.
@param SourceSRV - The source uint buffer to be copied into the others.
@param TargetUAVs - The destination overlapping uint buffers.
@param TargetSizes - The copy size of each of the buffers. Once a buffer size is reached, the copy targets the next buffer.
@param StartingOffset - The starting position at which the copy starts. Applies for both the source and targets.
@param NumTargets - The number of elements in TargetUAVs and TargetSizes.
```

<a id="sym-1370366"></a>

## FParticleSortBuffers::SetBufferSize

Source/Runtime/Engine/Public/GPUSortManager.h, строка 42 · function

```
void FParticleSortBuffers::SetBufferSize(int32 InBufferSize)
```

Выполняет присваивание BufferSize из InBufferSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в BufferSize значение InBufferSize
```

<a id="sym-1370367"></a>

## FParticleSortBuffers::InitRHI

Source/Runtime/Engine/Public/GPUSortManager.h, строка 48 · prototype

```
void FParticleSortBuffers::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343008)

Комментарий исходника

```
Initialize RHI resources.
```

<a id="sym-1370368"></a>

## FParticleSortBuffers::ReleaseRHI

Source/Runtime/Engine/Public/GPUSortManager.h, строка 51 · prototype

```
void FParticleSortBuffers::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343009)

Комментарий исходника

```
Release RHI resources.
```

<a id="sym-1370369"></a>

## FParticleSortBuffers::GetKeyBufferUAV

Source/Runtime/Engine/Public/GPUSortManager.h, строка 54 · function

```
FRHIUnorderedAccessView * FParticleSortBuffers::GetKeyBufferUAV(int32 BufferIndex)
```

AST · строки 54–58

```
56 Вызывает check((BufferIndex & 0xFFFFFFFE) == 0)
57 Возвращает KeyBufferUAVs[BufferIndex]
```

<a id="sym-1370370"></a>

## FParticleSortBuffers::GetSortBuffers

Source/Runtime/Engine/Public/GPUSortManager.h, строка 61 · prototype

```
FGPUSortBuffers FParticleSortBuffers::GetSortBuffers()
```

[Разбор связанной реализации](symbols-1344.md#sym-1343010)

Комментарий исходника

```
Retrieve buffers needed to sort on the GPU.
```

<a id="sym-1370371"></a>

## FParticleSortBuffers::GetSortedVertexBufferRHI

Source/Runtime/Engine/Public/GPUSortManager.h, строка 64 · function

```
FRHIBuffer * FParticleSortBuffers::GetSortedVertexBufferRHI(int32 BufferIndex)
```

AST · строки 64–68

```
66 Вызывает check((BufferIndex & 0xFFFFFFFE) == 0)
67 Возвращает VertexBuffers[BufferIndex]
```

<a id="sym-1370372"></a>

## FParticleSortBuffers::GetSize

Source/Runtime/Engine/Public/GPUSortManager.h, строка 71 · function

```
int32 FParticleSortBuffers::GetSize()
```

AST · строки 71–71

```
71 Возвращает BufferSize
```

<a id="sym-1370373"></a>

## DECLARE_DELEGATE_SixParams

Source/Runtime/Engine/Public/GPUSortManager.h, строка 158 · prototype

```
EGPUSortFlags DECLARE_DELEGATE_SixParams(FGPUSortKeyGenDelegate,FRHICommandListImmediate &,int32,int32,EGPUSortFlags,FRHIUnorderedAccessView *,FRHIUnorderedAccessView *)
```

Явное объявление · строки 158–158

```
Объявляет одноадресный делегат. Аргументы объявления — (FGPUSortKeyGenDelegate,FRHICommandListImmediate &,int32,int32,EGPUSortFlags,FRHIUnorderedAccessView *,FRHIUnorderedAccessView *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:93  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-1370374"></a>

## FGPUSortManager::FKeyGenInfo::FKeyGenInfo

Source/Runtime/Engine/Public/GPUSortManager.h, строка 186 · prototype

```
FGPUSortManager::FKeyGenInfo::FKeyGenInfo(uint32 NumElements,bool bHighPrecisionKeys)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327340)

<a id="sym-1370375"></a>

## FGPUSortManager::FValueBuffer::FValueBuffer

Source/Runtime/Engine/Public/GPUSortManager.h, строка 239 · prototype

```
FGPUSortManager::FValueBuffer::FValueBuffer(FRHICommandListBase & RHICmdList,int32 InAllocatedCount,int32 InUsedCount,const FSettings & InSettings)
```

Комментарий исходника

```
Create a value buffer of a given size. The render resource are created immediately.

@param InAllocatedCount - The buffer size, allocated now.
@param InUsedCount - An initial used count, typically the used size of the previous buffer in FDynamicValueBuffer::ValueBuffers.
@param InSettings - The buffer allocation settings, in particular what data types are requires for SRV and UAV.
```

<a id="sym-1370376"></a>

## FGPUSortManager::FValueBuffer::~FValueBuffer

Source/Runtime/Engine/Public/GPUSortManager.h, строка 241 · function

```
FGPUSortManager::FValueBuffer::~FValueBuffer()
```

Передаёт управление ReleaseRHI без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–241

```
241 Вызывает ReleaseRHI()
```

<a id="sym-1370377"></a>

## FGPUSortManager::FValueBuffer::ReleaseRHI

Source/Runtime/Engine/Public/GPUSortManager.h, строка 244 · prototype

```
void FGPUSortManager::FValueBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327343)

Комментарий исходника

```
Release the render resources.
```

<a id="sym-1370378"></a>

## FGPUSortManager::FValueBuffer::Allocate

Source/Runtime/Engine/Public/GPUSortManager.h, строка 268 · prototype

```
void FGPUSortManager::FValueBuffer::Allocate(FAllocationInfo & OutInfo,int32 ValueCount,EGPUSortFlags Flags)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327342)

Комментарий исходника

```
Allocate some space into the buffer. The buffer needs to be big enough to hold the allocation.

@param OutInfo - The details about the allocation bindings.
@param ValueCount - The number of elements to add to the buffer.
@param Flags - Flag about what data format needs to be bound, see EGPUSortFlags::AnyValueFormat.
```

<a id="sym-1370379"></a>

## FGPUSortManager::FDynamicValueBuffer::~FDynamicValueBuffer

Source/Runtime/Engine/Public/GPUSortManager.h, строка 280 · function

```
FGPUSortManager::FDynamicValueBuffer::~FDynamicValueBuffer()
```

Передаёт управление ReleaseRHI без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–280

```
280 Вызывает ReleaseRHI()
```

<a id="sym-1370380"></a>

## FGPUSortManager::FDynamicValueBuffer::Allocate

Source/Runtime/Engine/Public/GPUSortManager.h, строка 302 · prototype

```
void FGPUSortManager::FDynamicValueBuffer::Allocate(FRHICommandListBase & RHICmdList,FAllocationInfo & OutInfo,const FSettings & InSettings,int32 ValueCount,EGPUSortFlags Flags)
```

Комментарий исходника

```
Allocate some space into the buffer for this frame.

@param OutInfo - The details about the allocation bindings.
@param InSettings - Buffer allocation settings.
@param ValueCount - The number of elements to add to the buffer.
@param Flags - Flag about what data format needs to be bound, see EGPUSortFlags::AnyValueFormat.
```

<a id="sym-1370381"></a>

## FGPUSortManager::FDynamicValueBuffer::SkrinkAndReset

Source/Runtime/Engine/Public/GPUSortManager.h, строка 312 · prototype

```
void FGPUSortManager::FDynamicValueBuffer::SkrinkAndReset(FRHICommandListBase & RHICmdList,const FSettings & InSettings)
```

Комментарий исходника

```
Shrinks the buffer after it has been used this frame if applicable.
Resets other data so that it can be reused on the next frame.
This includes releasing the smaller buffers that where allocated 
this frame if the buffer needed to be grown.

@param InSettings - Buffer allocation settings, in particular the number of frames required before actually shrinking.
```

<a id="sym-1370382"></a>

## FGPUSortManager::FDynamicValueBuffer::ReleaseRHI

Source/Runtime/Engine/Public/GPUSortManager.h, строка 315 · prototype

```
void FGPUSortManager::FDynamicValueBuffer::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327346)

Комментарий исходника

```
Release resources
```

<a id="sym-1370383"></a>

## FGPUSortManager::FDynamicValueBuffer::GetUsedCount

Source/Runtime/Engine/Public/GPUSortManager.h, строка 317 · function

```
int32 FGPUSortManager::FDynamicValueBuffer::GetUsedCount() const
```

AST · строки 317–317

```
317 Возвращает ValueBuffers.Num() ? ValueBuffers.Last().UsedCount : 0
```

<a id="sym-1370384"></a>

## FGPUSortManager::FDynamicValueBuffer::GetAllocatedCount

Source/Runtime/Engine/Public/GPUSortManager.h, строка 319 · function

```
int32 FGPUSortManager::FDynamicValueBuffer::GetAllocatedCount() const
```

AST · строки 319–319

```
319 Возвращает ValueBuffers.Num() ? ValueBuffers.Last().AllocatedCount : 0
```

<a id="sym-1370385"></a>

## FGPUSortManager::FSortBatch::UpdateProcessingOrder

Source/Runtime/Engine/Public/GPUSortManager.h, строка 369 · prototype

```
void FGPUSortManager::FSortBatch::UpdateProcessingOrder()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327347)

Комментарий исходника

```
Compute the processing order from the current value of Flags.
```

<a id="sym-1370386"></a>

## FGPUSortManager::FSortBatch::GenerateKeys

Source/Runtime/Engine/Public/GPUSortManager.h, строка 378 · prototype

```
void FGPUSortManager::FSortBatch::GenerateKeys(FRHICommandListImmediate & RHICmdList,const FCallbackArray & InCallbacks,EGPUSortFlags KeyGenLocation)
```

Комментарий исходника

```
Call each delegate registered in the FGPUSortManager so they setup their task data for each element they own in the batch. 

@param RHICmdList - The command list used to perform the task.
@param InCallbacks - The client system callbacks, from FGPUSortManager::Register().
@param KeyGenLocation - The location in the frame where we are generating keys (see EGPUSortFlags::AnyKeyGenLocation).
```

<a id="sym-1370387"></a>

## FGPUSortManager::FSortBatch::SortAndResolve

Source/Runtime/Engine/Public/GPUSortManager.h, строка 386 · prototype

```
void FGPUSortManager::FSortBatch::SortAndResolve(FRHICommandListImmediate & RHICmdList,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327349)

Комментарий исходника

```
Perform the GPU sort and resolve to all buffers referenced in FGPUSortManager::AddTask(), if the buffer grew in size.

@param RHICmdList - The command list used to perform the dispatches.
@param InFeatureLevel - The current feature level, used to access the global shadermap.
```

<a id="sym-1370388"></a>

## FGPUSortManager::FSortBatch::GetUsedValueCount

Source/Runtime/Engine/Public/GPUSortManager.h, строка 389 · function

```
int32 FGPUSortManager::FSortBatch::GetUsedValueCount() const
```

AST · строки 389–389

```
389 Возвращает DynamicValueBuffer ? DynamicValueBuffer->GetUsedCount() : 0
```

<a id="sym-1370389"></a>

## FGPUSortManager::FSortBatch::GetAllocatedValueCount

Source/Runtime/Engine/Public/GPUSortManager.h, строка 391 · function

```
int32 FGPUSortManager::FSortBatch::GetAllocatedValueCount() const
```

AST · строки 391–391

```
391 Возвращает DynamicValueBuffer ? DynamicValueBuffer->GetAllocatedCount() : 0
```

<a id="sym-1370390"></a>

## FGPUSortManager::FGPUSortManager

Source/Runtime/Engine/Public/GPUSortManager.h, строка 400 · prototype

```
FGPUSortManager::FGPUSortManager(ERHIFeatureLevel::Type InFeatureLevel)
```

Комментарий исходника

```
Creates the sort manager, this is when the settings are configured.
```

<a id="sym-1370391"></a>

## FGPUSortManager::~FGPUSortManager

Source/Runtime/Engine/Public/GPUSortManager.h, строка 402 · prototype

```
FGPUSortManager::~FGPUSortManager()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327356)

<a id="sym-1370392"></a>

## FGPUSortManager::Register

Source/Runtime/Engine/Public/GPUSortManager.h, строка 414 · prototype

```
void FGPUSortManager::Register(const FGPUSortKeyGenDelegate & CallbackDelegate,EGPUSortFlags UsedFlags,const FName & InName)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327357)

Комментарий исходника

```
Register a client system into the sort manager. Client systems are systems that will call AddTask().
Those systems need to register a callback, the possible used flags for their tasks and a name.
The callback is required because the initial content to perform GPU sorts is only configured long after
AddTask() gets called in the rendering loop.

@param CallbackDelegate - The callback that will be used to set the initial keys and values for each batch elements.
@param UsedFlags - The possibly used flags for each of the client system tasks, used to perform some optimizations.
@param InName - A name defining this client system, used for GPU markers.
```

<a id="sym-1370393"></a>

## FGPUSortManager::AddTask

Source/Runtime/Engine/Public/GPUSortManager.h, строка 425 · prototype

```
bool FGPUSortManager::AddTask(FRHICommandListBase & RHICmdList,FAllocationInfo & OutInfo,int32 ValueCount,EGPUSortFlags TaskFlags)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327358)

Комментарий исходника

```
Add a GPU sort task to process this frame. Tasks are expected to be created before OnPreRender() gets called.

@param OutInfo - The details about the allocation bindings, if success.
@param IndexCount - The number of values that need to be sorted by this task.
@param SortFlags - The sort task requirements.

Return true if the task was added to a batch, false otherwise, could be because GPU sorting is disabled.
```

<a id="sym-1370394"></a>

## FGPUSortManager::OnPreRender

Source/Runtime/Engine/Public/GPUSortManager.h, строка 436 · prototype

```
void FGPUSortManager::OnPreRender(class FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327361)

Комментарий исходника

```
Callback that needs to be called in the rendering loop, after calls to FFXSystemInterface::PreRender() are issued.
At this point, no other GPU sort tasks are allowed to be created through AddTask() as the sort batches
get finalized. At this point, any task with the EGPUSortFlags::SortAfterPreRender will possibly be done,
unless it also had the EGPUSortFlags::SortAfterPostRenderOpaque flag.
Tasks with EGPUSortFlags::KeyGenAfterPreRender get their client callbacks issued to set the initial keys and values. 

@param RHICmdList - The command list to be used.
```

<a id="sym-1370395"></a>

## FGPUSortManager::OnPostRenderOpaque

Source/Runtime/Engine/Public/GPUSortManager.h, строка 445 · prototype

```
void FGPUSortManager::OnPostRenderOpaque(class FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327364)

Комментарий исходника

```
Callback that needs to be called in the rendering loop, after calls to FFXSystemInterface::PostRenderOpaque() are issued.
Tasks with EGPUSortFlags::KeyGenAfterPostRenderOpaque get their client callbacks issued to set the initial keys and values. 
After this any sort task that hasn't been processed yet, in OnPreRender(), gets processed now.

@param RHICmdList - The command list to be used.
```

<a id="sym-1370396"></a>

## FGPUSortManager::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/GPUSortManager.h, строка 450 · prototype

```
FGPUSortManager::DECLARE_EVENT_OneParam(FGPUSortManager,FPostPreRenderEvent,FRHICommandListImmediate &)
```

Явное объявление · строки 450–450

```
Объявляет событие. Аргументы объявления — (FGPUSortManager,FPostPreRenderEvent,FRHICommandListImmediate &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1370397"></a>

## FGPUSortManager::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/GPUSortManager.h, строка 456 · prototype

```
FGPUSortManager::DECLARE_EVENT_OneParam(FGPUSortManager,FPostPostRenderEvent,FRHICommandListImmediate &)
```

Явное объявление · строки 456–456

```
Объявляет событие. Аргументы объявления — (FGPUSortManager,FPostPostRenderEvent,FRHICommandListImmediate &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1370398"></a>

## FGPUSortManager::HasEither

Source/Runtime/Engine/Public/GPUSortManager.h, строка 462 · prototype

```
bool FGPUSortManager::HasEither(EGPUSortFlags Flags,EGPUSortFlags A,EGPUSortFlags B)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327350)

Комментарий исходника

```
A helper to test that a flag has one and exactly one of A or B.
```

<a id="sym-1370399"></a>

## FGPUSortManager::GetBatchFlags

Source/Runtime/Engine/Public/GPUSortManager.h, строка 464 · prototype

```
EGPUSortFlags FGPUSortManager::GetBatchFlags(EGPUSortFlags TaskFlags)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327351)

Комментарий исходника

```
Create the initial batch flags from a task flags.
```

<a id="sym-1370400"></a>

## FGPUSortManager::CombineBatchFlags

Source/Runtime/Engine/Public/GPUSortManager.h, строка 466 · prototype

```
EGPUSortFlags FGPUSortManager::CombineBatchFlags(EGPUSortFlags BatchFlags,EGPUSortFlags TaskFlags)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327352)

Комментарий исходника

```
Update a batch flags after adding a task into it.
```

<a id="sym-1370401"></a>

## FGPUSortManager::TestBatchFlags

Source/Runtime/Engine/Public/GPUSortManager.h, строка 468 · prototype

```
bool FGPUSortManager::TestBatchFlags(EGPUSortFlags BatchFlags,EGPUSortFlags TaskFlags)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327353)

Комментарий исходника

```
Test whether a batch flags are compatible with a given task. Used to know if the task can be merged in the batch.
```

<a id="sym-1370402"></a>

## FGPUSortManager::GetPrecisionString

Source/Runtime/Engine/Public/GPUSortManager.h, строка 470 · prototype

```
TCHAR const (&)[1] FGPUSortManager::GetPrecisionString(EGPUSortFlags BatchFlags)
```

Комментарий исходника

```
Convert the precision flags into a string, used for GPU markers.
```

<a id="sym-1370403"></a>

## FGPUSortManager::GetDynamicValueBufferFromPool

Source/Runtime/Engine/Public/GPUSortManager.h, строка 488 · prototype

```
FDynamicValueBuffer * FGPUSortManager::GetDynamicValueBufferFromPool(EGPUSortFlags TaskFlags,int32 SortBatchId)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327366)

Комментарий исходника

```
Find an unused buffer to assign to a newly created FSortBatch. 
Although the sort batches are recreated every frame depending on what is being visible,
the buffers used to sort the indices and store the sorted results are persistent to some extent 
(see FBufferAllocationSettings which define the allocation and lifetime strategy).

Each persistent buffer being assigned to one frame batch, we try to rebind the same buffers to the same batches
by using the constraints being imposed on the batch through the sortflags. The reason to do so is that 
the allocation strategy for the buffer is meant to be optimal if the required buffer size is consistent between frames.
(the batch flags are linked to the emitters being grouped into it, and so is the batch sorted indices count)

@param TaskFlags - Some constraints being applied to the batch, using to help match the same buffers to the same batches between frames.
@param SortBatchId - The newly created batch index which will use the buffer this frame.

Return a buffer to store the sorted particle indices.
```

<a id="sym-1370404"></a>

## FGPUSortManager::FinalizeSortBatches

Source/Runtime/Engine/Public/GPUSortManager.h, строка 491 · prototype

```
void FGPUSortManager::FinalizeSortBatches()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327359)

Комментарий исходника

```
Setup the final sort flags and the processing order of all batches. Called after no other tasks will be added this frame.
```

<a id="sym-1370405"></a>

## FGPUSortManager::UpdateSortBuffersPool

Source/Runtime/Engine/Public/GPUSortManager.h, строка 493 · prototype

```
void FGPUSortManager::UpdateSortBuffersPool(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327360)

Комментарий исходника

```
Make sure there is enough GPU sort buffers to satisfy all batches created this frame. Free one used ones.
```

<a id="sym-1370406"></a>

## FGPUSortManager::ResetDynamicValuesBuffers

Source/Runtime/Engine/Public/GPUSortManager.h, строка 495 · prototype

```
void FGPUSortManager::ResetDynamicValuesBuffers(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327367)

Комментарий исходника

```
Resize (shrink) the DynamicValueBuffers and free the unused ones.
```

<a id="sym-1370407"></a>

## FGPUSortManager::ReleaseSortBuffers

Source/Runtime/Engine/Public/GPUSortManager.h, строка 497 · prototype

```
void FGPUSortManager::ReleaseSortBuffers()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327368)

Комментарий исходника

```
Delete all GPU sort buffers.
```

<a id="sym-1370408"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/GameDelegates.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FModifyCookDelegate,TConstArrayView<const ITargetPlatform * >,TArray<FName> &,TArray<FName> &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FModifyCookDelegate,TConstArrayView<const ITargetPlatform * >,TArray<FName> &,TArray<FName> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1370409"></a>

## DECLARE_DELEGATE_FourParams

Source/Runtime/Engine/Public/GameDelegates.h, строка 30 · prototype

```
DECLARE_DELEGATE_FourParams(FAssignLayerChunkDelegate,const FAssignLayerChunkMap *,const FString &,const int32,int32 &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FAssignLayerChunkDelegate,const FAssignLayerChunkMap *,const FString &,const int32,int32 &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1370410"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/GameDelegates.h, строка 33 · prototype

```
DECLARE_DELEGATE_ThreeParams(FExtendedSaveGameInfoDelegate,const TCHAR *,const EGameDelegates_SaveGame,FString &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FExtendedSaveGameInfoDelegate,const TCHAR *,const EGameDelegates_SaveGame,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1370411"></a>

## DECLARE_DELEGATE_FiveParams

Source/Runtime/Engine/Public/GameDelegates.h, строка 38 · prototype

```
DECLARE_DELEGATE_FiveParams(FWebServerActionDelegate,int32,const FString &,const FString &,const StringStringMap &,StringStringMap &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FWebServerActionDelegate,int32,const FString &,const FString &,const StringStringMap &,StringStringMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1370412"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/GameDelegates.h, строка 41 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FPreCommitMapChangeDelegate,const FString &,const FString &)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreCommitMapChangeDelegate,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1370413"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/GameDelegates.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPendingConnectionLostDelegate,const FUniqueNetIdRepl &)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FPendingConnectionLostDelegate,const FUniqueNetIdRepl &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1370414"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/GameDelegates.h, строка 46 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FHandleDisconnectDelegate,class UWorld *,class UNetDriver *)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FHandleDisconnectDelegate,class UWorld *,class UNetDriver *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1370415"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Engine/Public/GameDelegates.h, строка 49 · prototype

```
DECLARE_DELEGATE_RetVal(TUniquePtr<class ICookedEditorPackageManager>,FCookedEditorPackageManagerFactoryDelegate)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (TUniquePtr<class ICookedEditorPackageManager>,FCookedEditorPackageManagerFactoryDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1370416"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/GameDelegates.h, строка 52 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FViewTargetChangedDelegate,class APlayerController *,class AActor *,class AActor *)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FViewTargetChangedDelegate,class APlayerController *,class AActor *,class AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1370417"></a>

## FGameDelegates::Get

Source/Runtime/Engine/Public/GameDelegates.h, строка 69 · prototype

```
FGameDelegates & FGameDelegates::Get()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327369)

Комментарий исходника

```
Return a single FGameDelegates object
```

<a id="sym-1370418"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE_TYPED

Source/Runtime/Engine/Public/GameDelegates.h, строка 72 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE_TYPED(ExitCommandDelegate,FSimpleMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-404)

Комментарий исходника

```
Called when an exit command is received
```

<a id="sym-1370419"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE_TYPED

Source/Runtime/Engine/Public/GameDelegates.h, строка 75 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE_TYPED(EndPlayMapDelegate,FSimpleMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-404)

Комментарий исходника

```
Called when ending playing a map
```

<a id="sym-1370420"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE_TYPED

Source/Runtime/Engine/Public/GameDelegates.h, строка 78 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE_TYPED(PendingConnectionLostDelegate,FPendingConnectionLostDelegate)
```

[Одноимённые определения макроса](macros.md#macro-404)

Комментарий исходника

```
Called when a pending connection has been lost
```

<a id="sym-1370421"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE

Source/Runtime/Engine/Public/GameDelegates.h, строка 81 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE(PreCommitMapChangeDelegate)
```

[Одноимённые определения макроса](macros.md#macro-403)

Комментарий исходника

```
Called when pre/post committing a map change at runtime
```

<a id="sym-1370422"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE_TYPED

Source/Runtime/Engine/Public/GameDelegates.h, строка 82 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE_TYPED(PostCommitMapChangeDelegate,FSimpleMulticastDelegate)
```

[Одноимённые определения макроса](macros.md#macro-404)

<a id="sym-1370423"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE

Source/Runtime/Engine/Public/GameDelegates.h, строка 85 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE(HandleDisconnectDelegate)
```

[Одноимённые определения макроса](macros.md#macro-403)

Комментарий исходника

```
Called when a player is disconnecting due to network failure
```

<a id="sym-1370424"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE_TYPED

Source/Runtime/Engine/Public/GameDelegates.h, строка 88 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE_TYPED(ViewTargetChangedDelegate,FViewTargetChangedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-404)

Комментарий исходника

```
Called when a PlayerController view target changes.
```

<a id="sym-1370425"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE

Source/Runtime/Engine/Public/GameDelegates.h, строка 91 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE(AssignLayerChunkDelegate)
```

[Одноимённые определения макроса](macros.md#macro-403)

Комментарий исходника

```
Implement all delegates declared above
```

<a id="sym-1370426"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE

Source/Runtime/Engine/Public/GameDelegates.h, строка 92 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE(ExtendedSaveGameInfoDelegate)
```

[Одноимённые определения макроса](macros.md#macro-403)

<a id="sym-1370427"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE

Source/Runtime/Engine/Public/GameDelegates.h, строка 93 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE(WebServerActionDelegate)
```

[Одноимённые определения макроса](macros.md#macro-403)

<a id="sym-1370428"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE

Source/Runtime/Engine/Public/GameDelegates.h, строка 96 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE(ModifyCookDelegate)
```

[Одноимённые определения макроса](macros.md#macro-403)

Комментарий исходника

```
Called at start of CookByTheBook
```

<a id="sym-1370429"></a>

## FGameDelegates::DEFINE_GAME_DELEGATE

Source/Runtime/Engine/Public/GameDelegates.h, строка 98 · prototype

```
FGameDelegates::DEFINE_GAME_DELEGATE(CookedEditorPackageManagerFactoryDelegate)
```

[Одноимённые определения макроса](macros.md#macro-403)

<a id="sym-1370430"></a>

## UPlayerStateCountLimiterConfig::UPlayerStateCountLimiterConfig

Source/Runtime/Engine/Public/GameFramework/PlayerStateCountLimiterConfig.h, строка 23 · prototype

```
UPlayerStateCountLimiterConfig::UPlayerStateCountLimiterConfig()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327590)

<a id="sym-1370431"></a>

## FGameTime::FGameTime

Source/Runtime/Engine/Public/GameTime.h, строка 11 · function

```
FGameTime::FGameTime()
```

AST · строки 11–16

```
12 Инициализирует — : RealTimeSeconds(0.0) , WorldTimeSeconds(0.0) , DeltaRealTimeSeconds(0.0f) , DeltaWorldTimeSeconds(0.0f)
16 Пустое тело функции.
```

<a id="sym-1370432"></a>

## FGameTime::FGameTime

Source/Runtime/Engine/Public/GameTime.h, строка 18 · prototype

```
FGameTime::FGameTime(const FGameTime &)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370433"></a>

## FGameTime::operator =

Source/Runtime/Engine/Public/GameTime.h, строка 19 · prototype

```
FGameTime & FGameTime::operator =(const FGameTime &)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370434"></a>

## FGameTime::GetTimeSinceAppStart

Source/Runtime/Engine/Public/GameTime.h, строка 22 · prototype

```
FGameTime FGameTime::GetTimeSinceAppStart()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360850)

Комментарий исходника

```
Returns the game time since GStartTime.
```

<a id="sym-1370435"></a>

## FGameTime::CreateUndilated

Source/Runtime/Engine/Public/GameTime.h, строка 24 · function

```
FGameTime FGameTime::CreateUndilated(double InRealTimeSeconds,float InDeltaRealTimeSeconds)
```

Возвращает результат FGameTime::CreateDilated с аргументами InRealTimeSeconds, InDeltaRealTimeSeconds, InRealTimeSeconds, InDeltaRealTimeSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FGameTime::CreateDilated(InRealTimeSeconds, InDeltaRealTimeSeconds, InRealTimeSeconds, InDeltaRealTimeSeconds)
```

<a id="sym-1370436"></a>

## FGameTime::CreateDilated

Source/Runtime/Engine/Public/GameTime.h, строка 29 · function

```
FGameTime FGameTime::CreateDilated(double InRealTimeSeconds,float InDeltaRealTimeSeconds,double InWorldTimeSeconds,float InDeltaWorldTimeSeconds)
```

Возвращает результат FGameTime с аргументами InRealTimeSeconds, InDeltaRealTimeSeconds, InWorldTimeSeconds, InDeltaWorldTimeSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FGameTime(InRealTimeSeconds, InDeltaRealTimeSeconds, InWorldTimeSeconds, InDeltaWorldTimeSeconds)
```

<a id="sym-1370437"></a>

## FGameTime::GetRealTimeSeconds

Source/Runtime/Engine/Public/GameTime.h, строка 35 · function

```
double FGameTime::GetRealTimeSeconds() const
```

AST · строки 35–38

```
37 Возвращает RealTimeSeconds
```

<a id="sym-1370438"></a>

## FGameTime::GetDeltaRealTimeSeconds

Source/Runtime/Engine/Public/GameTime.h, строка 41 · function

```
float FGameTime::GetDeltaRealTimeSeconds() const
```

AST · строки 41–44

```
43 Возвращает DeltaRealTimeSeconds
```

<a id="sym-1370439"></a>

## FGameTime::GetWorldTimeSeconds

Source/Runtime/Engine/Public/GameTime.h, строка 47 · function

```
double FGameTime::GetWorldTimeSeconds() const
```

AST · строки 47–50

```
49 Возвращает WorldTimeSeconds
```

<a id="sym-1370440"></a>

## FGameTime::GetDeltaWorldTimeSeconds

Source/Runtime/Engine/Public/GameTime.h, строка 53 · function

```
float FGameTime::GetDeltaWorldTimeSeconds() const
```

AST · строки 53–56

```
55 Возвращает DeltaWorldTimeSeconds
```

<a id="sym-1370441"></a>

## FGameTime::GetTimeDilation

Source/Runtime/Engine/Public/GameTime.h, строка 59 · function

```
float FGameTime::GetTimeDilation() const
```

AST · строки 59–63

```
61 Вызывает ensure(DeltaRealTimeSeconds > 0.0f)
62 Возвращает DeltaWorldTimeSeconds / DeltaRealTimeSeconds
```

<a id="sym-1370442"></a>

## FGameTime::IsPaused

Source/Runtime/Engine/Public/GameTime.h, строка 66 · function

```
bool FGameTime::IsPaused() const
```

Результат определяет оператор == для левого операнда DeltaWorldTimeSeconds и правого операнда 0.0f.

AST · строки 66–69

```
68 Возвращает DeltaWorldTimeSeconds == 0.0f
```

<a id="sym-1370443"></a>

## FGameTime::FGameTime

Source/Runtime/Engine/Public/GameTime.h, строка 78 · function

```
FGameTime::FGameTime(double InRealTimeSeconds,float InDeltaRealTimeSeconds,double InWorldTimeSeconds,float InDeltaWorldTimeSeconds)
```

AST · строки 78–83

```
79 Инициализирует — : RealTimeSeconds(InRealTimeSeconds) , WorldTimeSeconds(InWorldTimeSeconds) , DeltaRealTimeSeconds(InDeltaRealTimeSeconds) , DeltaWorldTimeSeconds(InDeltaWorldTimeSeconds)
83 Пустое тело функции.
```

<a id="sym-1370444"></a>

## FGameplayViewportClient::InputChar

Source/Runtime/Engine/Public/GameplayViewportClient.h, строка 12 · prototype

```
bool FGameplayViewportClient::InputChar(FViewport * const Viewport,const int32 ControllerId,const TCHAR Character)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328632)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-1370445"></a>

## FGameplayViewportClient::IsFocused

Source/Runtime/Engine/Public/GameplayViewportClient.h, строка 13 · prototype

```
bool FGameplayViewportClient::IsFocused(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328633)

<a id="sym-1370446"></a>

## FGameplayViewportClient::RequiresHitProxyStorage

Source/Runtime/Engine/Public/GameplayViewportClient.h, строка 14 · prototype

```
bool FGameplayViewportClient::RequiresHitProxyStorage()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328634)

<a id="sym-1370447"></a>

## FGameplayViewportClient::ShouldDPIScaleSceneCanvas

Source/Runtime/Engine/Public/GameplayViewportClient.h, строка 15 · prototype

```
bool FGameplayViewportClient::ShouldDPIScaleSceneCanvas() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328635)

<a id="sym-1370448"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogQuadTree,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1370449"></a>

## TQuadTree::TQuadTree

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 16 · prototype

```
TQuadTree::TQuadTree()
```

[Разбор связанной реализации](symbols-1371.md#sym-1370475)

Комментарий исходника

```
DO NOT USE. This constructor is for internal usage only for hot-reload purposes.
```

<a id="sym-1370450"></a>

## TQuadTree::TQuadTree

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 18 · prototype

```
TQuadTree::TQuadTree(const FBox2D & InBox,float InMinimumQuadSize=100.f)
```

[Разбор связанной реализации](symbols-1371.md#sym-1370474)

<a id="sym-1370451"></a>

## TQuadTree::GetTreeBox

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 21 · function

```
const FBox2D & TQuadTree::GetTreeBox() const
```

Границы Ctags · строки 21–21

```
21 Возвращает TreeBox
```

<a id="sym-1370452"></a>

## TQuadTree::Insert

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 24 · prototype

```
void TQuadTree::Insert(const ElementType & Element,const FBox2D & Box,const TCHAR * DebugContext=nullptr)
```

[Разбор связанной реализации](symbols-1371.md#sym-1370478)

Комментарий исходника

```
Inserts an object of type ElementType with an associated 2D box of size Box (log n). Pass in a DebugContext so when an issue occurs the log can report what requested this insert.
```

<a id="sym-1370453"></a>

## TQuadTree::GetElements

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 28 · prototype

```
void TQuadTree::GetElements(const FBox2D & Box,TArray<ElementType,ElementAllocatorType> & ElementsOut) const
```

[Разбор связанной реализации](symbols-1371.md#sym-1370482)

Комментарий исходника

```
Given a 2D box, returns an array of elements within the box. There will not be any duplicates in the list.
```

<a id="sym-1370454"></a>

## TQuadTree::GetElements

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 33 · prototype

```
void TQuadTree::GetElements(const FBox2D & Box,CallbackType && Callback) const
```

[Разбор связанной реализации](symbols-1371.md#sym-1370484)

Комментарий исходника

```
Given a 2D box, iterates over intersecting elements and execute the callback for each.
  If Callback returns true, it will continue processing, if it returns false, iteration will end.
```

<a id="sym-1370455"></a>

## TQuadTree::Remove

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 36 · prototype

```
bool TQuadTree::Remove(const ElementType & Instance,const FBox2D & Box)
```

[Разбор связанной реализации](symbols-1371.md#sym-1370481)

Комментарий исходника

```
Removes an object of type ElementType with an associated 2D box of size Box (log n). Does not cleanup tree
```

<a id="sym-1370456"></a>

## TQuadTree::Duplicate

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 39 · prototype

```
void TQuadTree::Duplicate(TreeType & OutDuplicate) const
```

[Разбор связанной реализации](symbols-1371.md#sym-1370487)

Комментарий исходника

```
Does a deep copy of the tree by going through and re-creating the internal data. Cheaper than re-insertion as it should be linear instead of nlogn
```

<a id="sym-1370457"></a>

## TQuadTree::Empty

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 42 · prototype

```
void TQuadTree::Empty()
```

[Разбор связанной реализации](symbols-1371.md#sym-1370488)

Комментарий исходника

```
Removes all elements of the tree
```

<a id="sym-1370458"></a>

## TQuadTree::Serialize

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 44 · prototype

```
void TQuadTree::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1371.md#sym-1370473)

<a id="sym-1370459"></a>

## TQuadTree::TQuadTree

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 46 · prototype

```
TQuadTree::TQuadTree(const TQuadTree &)
```

[Разбор связанной реализации](symbols-1371.md#sym-1370471)

<a id="sym-1370460"></a>

## TQuadTree::operator =

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 47 · prototype

```
TQuadTree & TQuadTree::operator =(const TQuadTree & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1370461"></a>

## TQuadTree::~TQuadTree

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 49 · prototype

```
TQuadTree::~TQuadTree()
```

[Разбор связанной реализации](symbols-1371.md#sym-1370476)

<a id="sym-1370462"></a>

## TQuadTree::FNode::FNode

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 66 · function

```
TQuadTree::FNode::FNode()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1370463"></a>

## TQuadTree::FNode::FNode

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 68 · function

```
TQuadTree::FNode::FNode(const ElementType & InElement,const FBox2D & InBox)
```

AST · строки 68–71

```
69 Инициализирует — : Box(InBox) , Element(InElement)
71 Пустое тело функции.
```

<a id="sym-1370464"></a>

## TQuadTree::operator <<

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 73 · function

```
FArchive & TQuadTree::operator <<(FArchive & Ar,typename TQuadTree<ElementType,NodeCapacity>::FNode & Node)
```

Границы Ctags · строки 73–76

```
75 Возвращает Ar << Node.Box << Node.Element
```

<a id="sym-1370465"></a>

## TQuadTree::GetQuads

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 80 · prototype

```
int32 TQuadTree::GetQuads(const FBox2D & Box,TreeType * Quads[4]) const
```

[Разбор связанной реализации](symbols-1371.md#sym-1370486)

Комментарий исходника

```
Given a 2D box, return the subtrees that are touched. Returns 0 for leaves.
```

<a id="sym-1370466"></a>

## TQuadTree::Split

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 83 · prototype

```
void TQuadTree::Split()
```

[Разбор связанной реализации](symbols-1371.md#sym-1370477)

Комментарий исходника

```
Split the tree into 4 sub-trees
```

<a id="sym-1370467"></a>

## TQuadTree::GetIntersectingElements

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 87 · prototype

```
void TQuadTree::GetIntersectingElements(const FBox2D & Box,TArray<ElementType,ElementAllocatorType> & ElementsOut) const
```

[Разбор связанной реализации](symbols-1371.md#sym-1370483)

Комментарий исходника

```
Given a list of nodes, return which ones actually intersect the box
```

<a id="sym-1370468"></a>

## TQuadTree::GetIntersectingElements

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 91 · prototype

```
bool TQuadTree::GetIntersectingElements(const FBox2D & Box,CallbackType & Callback) const
```

[Разбор связанной реализации](symbols-1371.md#sym-1370485)

Комментарий исходника

```
Given a list of nodes, execute Callback for any elements that intersect the box
```

<a id="sym-1370469"></a>

## TQuadTree::RemoveNodeForElement

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 94 · prototype

```
bool TQuadTree::RemoveNodeForElement(const ElementType & Element)
```

[Разбор связанной реализации](symbols-1371.md#sym-1370480)

Комментарий исходника

```
Given a list of nodes, remove the node that contains the given element
```

<a id="sym-1370470"></a>

## TQuadTree::InsertElementRecursive

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 97 · prototype

```
void TQuadTree::InsertElementRecursive(const ElementType & Element,const FBox2D & Box,const TCHAR * DebugContext)
```

[Разбор связанной реализации](symbols-1371.md#sym-1370479)

Комментарий исходника

```
Internal recursive implementation of @see Insert
```

<a id="sym-1370471"></a>

## TQuadTree::TQuadTree

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 125 · function

```
TQuadTree::TQuadTree(const TQuadTree & Other)
```

Передаёт управление Other.Duplicate с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает Other.Duplicate(*this)
```

<a id="sym-1370472"></a>

## TQuadTree::operator =

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 131 · function

```
TQuadTree<ElementType,NodeCapacity> & TQuadTree::operator =(const TQuadTree & Other)
```

Границы Ctags · строки 131–135

```
133 Вызывает Other.Duplicate(*this)
134 Возвращает *this
```

<a id="sym-1370473"></a>

## TQuadTree::Serialize

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 138 · function

```
void TQuadTree::Serialize(FArchive & Ar)
```

AST · строки 138–161

```
140 Операция — Ar << Nodes
142 Объявляет — bool SubTreeFlags[4] = { SubTrees[0] != nullptr, SubTrees[1] != nullptr, SubTrees[2] != nullptr, SubTrees[3] != nullptr };
143 Операция — Ar << SubTreeFlags[0] << SubTreeFlags[1] << SubTreeFlags[2] << SubTreeFlags[3]
145 Цикл — for (int32 Idx = 0; Idx < 4; ++Idx)
147   Если (SubTreeFlags[Idx])
149     Если (Ar.IsLoading())
151       Записывает в SubTrees[Idx] значение new TreeType(FBox2D(), MinimumQuadSize)
154     Вызывает SubTrees[Idx]->Serialize(Ar)
158 Операция — Ar << TreeBox
159 Операция — Ar << Position
160 Операция — Ar << bInternal
```

<a id="sym-1370474"></a>

## TQuadTree::TQuadTree

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 164 · function

```
TQuadTree::TQuadTree(const FBox2D & Box,float InMinimumQuadSize)
```

AST · строки 164–171

```
165 Инициализирует — : TreeBox(Box) , Position(Box.GetCenter()) , MinimumQuadSize(InMinimumQuadSize) , bInternal(false)
170 Записывает в SubTrees[0] значение SubTrees[1] = SubTrees[2] = SubTrees[3] = nullptr
```

<a id="sym-1370475"></a>

## TQuadTree::TQuadTree

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 174 · function

```
TQuadTree::TQuadTree()
```

AST · строки 174–177

```
176 Вызывает EnsureRetrievingVTablePtrDuringCtor(TEXT("TQuadTree()"))
```

<a id="sym-1370476"></a>

## TQuadTree::~TQuadTree

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 180 · function

```
TQuadTree::~TQuadTree()
```

AST · строки 180–187

```
182 Перебор — for (TreeType* SubTree : SubTrees)
184   Операция — delete SubTree
185   Записывает в SubTree значение nullptr
```

<a id="sym-1370477"></a>

## TQuadTree::Split

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 190 · function

```
void TQuadTree::Split()
```

AST · строки 190–246

```
192 Вызывает check(bInternal == false)
194 Объявляет — const FVector2D Extent = TreeBox.GetExtent();
195 Объявляет — const FVector2D XExtent = FVector2D(Extent.X, 0.f);
196 Объявляет — const FVector2D YExtent = FVector2D(0.f, Extent.Y);
209 Объявляет — const FVector2D C = Position;
210 Объявляет — const FVector2D TM = C + YExtent;
211 Объявляет — const FVector2D ML = C - XExtent;
212 Объявляет — const FVector2D MR = C + XExtent;
213 Объявляет — const FVector2D BM = C - YExtent;
214 Объявляет — const FVector2D BL = TreeBox.Min;
215 Объявляет — const FVector2D TR = TreeBox.Max;
217 Записывает в SubTrees[TopLeft] значение new TreeType(FBox2D(ML, TM), MinimumQuadSize)
218 Записывает в SubTrees[TopRight] значение new TreeType(FBox2D(C, TR), MinimumQuadSize)
219 Записывает в SubTrees[BottomLeft] значение new TreeType(FBox2D(BL, C), MinimumQuadSize)
220 Записывает в SubTrees[BottomRight] значение new TreeType(FBox2D(BM, MR), MinimumQuadSize)
223 Записывает в bInternal значение true
227 Объявляет — TArray<FNode> OverlappingNodes;
228 Перебор — for (const FNode& Node : Nodes)
230   Объявляет — TreeType* Quads[4];
231   Объявляет — const int32 NumQuads = GetQuads(Node.Box, Quads);
232   Вызывает check(NumQuads > 0)
234   Если (NumQuads == 1)
236     Вызывает Quads[0]->Nodes.Add(Node)
238   Иначе
240     Вызывает OverlappingNodes.Add(Node)
245 Записывает в Nodes значение OverlappingNodes
```

<a id="sym-1370478"></a>

## TQuadTree::Insert

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 249 · function

```
void TQuadTree::Insert(const ElementType & Element,const FBox2D & Box,const TCHAR * DebugContext)
```

AST · строки 249–260

```
251 Ветка препроцессора — #if !UE_BUILD_SHIPPING
252   Если (!Box.Intersect(TreeBox))
255     Вызывает UE_LOGF(LogQuadTree, Warning, "[%ls] Adding element (%ls) that is outside the bounds of the quadtree root (%ls). Consider resizing.", DebugContext ? DebugContext : TEXT("Unknown Source"), *Box.ToString(), *TreeBox.ToString())
259 Вызывает InsertElementRecursive(Element, Box, DebugContext)
```

<a id="sym-1370479"></a>

## TQuadTree::InsertElementRecursive

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 263 · function

```
void TQuadTree::InsertElementRecursive(const ElementType & Element,const FBox2D & Box,const TCHAR * DebugContext)
```

AST · строки 263–304

```
265 Объявляет — TreeType* Quads[4];
266 Объявляет — const int32 NumQuads = GetQuads(Box, Quads);
267 Если (NumQuads == 0)
270   Вызывает check(!bInternal)
274   Объявляет — const bool bCanSplitTree = TreeBox.GetSize().SizeSquared() > FMath::Square(MinimumQuadSize);
275   Если (!bCanSplitTree || Nodes.Num() < NodeCapacity)
277     Вызывает Nodes.Add(FNode(Element, Box))
279     Если (!bCanSplitTree)
281       Вызывает UE_LOGF(LogQuadTree, Verbose, "[%ls] Minimum size %f reached for quadtree at %ls. Filling beyond capacity %d to %d", DebugContext ? DebugContext : TEXT("Unknown Source"), MinimumQuadSize, *Position.ToString(), NodeCapacity, Nodes.Num())
284   Иначе
287     Вызывает Split()
288     Вызывает InsertElementRecursive(Element, Box, DebugContext)
291 Иначе
291   Если (NumQuads == 1)
293     Вызывает check(bInternal)
296     Вызывает Quads[0]->InsertElementRecursive(Element, Box, DebugContext)
298   Иначе
301     Вызывает check(bInternal)
302     Вызывает Nodes.Add(FNode(Element, Box))
```

<a id="sym-1370480"></a>

## TQuadTree::RemoveNodeForElement

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 307 · function

```
bool TQuadTree::RemoveNodeForElement(const ElementType & Element)
```

AST · строки 307–326

```
309 Объявляет — int32 ElementIdx = INDEX_NONE;
310 Цикл — for (int32 NodeIdx = 0, NumNodes = Nodes.Num(); NodeIdx < NumNodes; ++NodeIdx)
312   Если (Nodes[NodeIdx].Element == Element)
314     Записывает в ElementIdx значение NodeIdx
315     Выходит из ближайшего цикла или switch — break;
319 Если (ElementIdx != INDEX_NONE)
321   Вызывает Nodes.RemoveAtSwap(ElementIdx, EAllowShrinking::No)
322   Возвращает true
325 Возвращает false
```

<a id="sym-1370481"></a>

## TQuadTree::Remove

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 329 · function

```
bool TQuadTree::Remove(const ElementType & Element,const FBox2D & Box)
```

AST · строки 329–346

```
331 Объявляет — bool bElementRemoved = false;
333 Объявляет — TreeType* Quads[4];
334 Объявляет — const int32 NumQuads = GetQuads(Box, Quads);
337 Записывает в bElementRemoved значение RemoveNodeForElement(Element)
340 Цикл — for (int32 QuadIndex = 0; QuadIndex < NumQuads && !bElementRemoved; QuadIndex++)
342   Записывает в bElementRemoved значение Quads[QuadIndex]->Remove(Element, Box)
345 Возвращает bElementRemoved
```

<a id="sym-1370482"></a>

## TQuadTree::GetElements

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 350 · function

```
void TQuadTree::GetElements(const FBox2D & Box,TArray<ElementType,ElementAllocatorType> & ElementsOut) const
```

AST · строки 350–363

```
352 Объявляет — TreeType* Quads[4];
353 Объявляет — const int32 NumQuads = GetQuads(Box, Quads);
356 Вызывает GetIntersectingElements(Box, ElementsOut)
359 Цикл — for (int32 QuadIndex = 0; QuadIndex < NumQuads; QuadIndex++)
361   Вызывает Quads[QuadIndex]->GetElements(Box, ElementsOut)
```

<a id="sym-1370483"></a>

## TQuadTree::GetIntersectingElements

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 367 · function

```
void TQuadTree::GetIntersectingElements(const FBox2D & Box,TArray<ElementType,ElementAllocatorType> & ElementsOut) const
```

AST · строки 367–379

```
369 Вызывает ElementsOut.Reserve(ElementsOut.Num() + Nodes.Num())
370 Перебор — for (const FNode& Node : Nodes)
372   Если (Box.Intersect(Node.Box))
375     Вызывает checkSlow(!ElementsOut.Contains(Node.Element))
376     Вызывает ElementsOut.Add(Node.Element)
```

<a id="sym-1370484"></a>

## TQuadTree::GetElements

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 383 · function

```
void TQuadTree::GetElements(const FBox2D & Box,CallbackType && Callback) const
```

AST · строки 383–399

```
385 Объявляет — TreeType* Quads[4];
386 Объявляет — const int32 NumQuads = GetQuads(Box, Quads);
389 Если (!GetIntersectingElements(Box, Callback))
391   Завершает вызов без значения
395 Цикл — for (int32 QuadIndex = 0; QuadIndex < NumQuads; QuadIndex++)
397   Вызывает Quads[QuadIndex]->GetElements(Box, Callback)
```

<a id="sym-1370485"></a>

## TQuadTree::GetIntersectingElements

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 403 · function

```
bool TQuadTree::GetIntersectingElements(const FBox2D & Box,CallbackType & Callback) const
```

AST · строки 403–416

```
405 Перебор — for (const FNode& Node : Nodes)
409   Если (Box.Intersect(Node.Box) && !Callback(Node.Element))
411     Возвращает false
415 Возвращает true
```

<a id="sym-1370486"></a>

## TQuadTree::GetQuads

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 419 · function

```
int32 TQuadTree::GetQuads(const FBox2D & Box,TreeType * Quads[4]) const
```

AST · строки 419–452

```
421 Объявляет — int32 QuadCount = 0;
422 Если (bInternal)
424   Объявляет — bool bNegX = Box.Min.X <= Position.X;
425   Объявляет — bool bNegY = Box.Min.Y <= Position.Y;
427   Объявляет — bool bPosX = Box.Max.X >= Position.X;
428   Объявляет — bool bPosY = Box.Max.Y >= Position.Y;
430   Если (bNegX && bNegY)
432     Записывает в Quads[QuadCount++] значение SubTrees[BottomLeft]
435   Если (bPosX && bNegY)
437     Записывает в Quads[QuadCount++] значение SubTrees[BottomRight]
440   Если (bNegX && bPosY)
442     Записывает в Quads[QuadCount++] значение SubTrees[TopLeft]
445   Если (bPosX && bPosY)
447     Записывает в Quads[QuadCount++] значение SubTrees[TopRight]
451 Возвращает QuadCount
```

<a id="sym-1370487"></a>

## TQuadTree::Duplicate

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 455 · function

```
void TQuadTree::Duplicate(TreeType & OutDuplicate) const
```

AST · строки 455–472

```
457 Цикл — for (int32 TreeIdx = 0; TreeIdx < 4; ++TreeIdx)
459   Если (TreeType* SubTree = SubTrees[TreeIdx])
461     Записывает в OutDuplicate.SubTrees[TreeIdx] значение new TreeType(FBox2D(0, 0), MinimumQuadSize)
462     Вызывает SubTree->Duplicate(*OutDuplicate.SubTrees[TreeIdx])
467 Записывает в OutDuplicate.Nodes значение Nodes
468 Записывает в OutDuplicate.TreeBox значение TreeBox
469 Записывает в OutDuplicate.Position значение Position
470 Записывает в OutDuplicate.MinimumQuadSize значение MinimumQuadSize
471 Записывает в OutDuplicate.bInternal значение bInternal
```

<a id="sym-1370488"></a>

## TQuadTree::Empty

Source/Runtime/Engine/Public/GenericQuadTree.h, строка 475 · function

```
void TQuadTree::Empty()
```

AST · строки 475–489

```
477 Цикл — for (int32 TreeIdx = 0; TreeIdx < 4; ++TreeIdx)
479   Если (TreeType* SubTree = SubTrees[TreeIdx])
481     Операция — delete SubTree
482     Записывает в SubTrees[TreeIdx] значение nullptr
487 Вызывает Nodes.Empty()
488 Записывает в bInternal значение false
```

<a id="sym-1370489"></a>

## FUtilVertex2D::FUtilVertex2D

Source/Runtime/Engine/Public/GeomTools.h, строка 35 · function

```
FUtilVertex2D::FUtilVertex2D()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1370490"></a>

## FUtilVertex2D::FUtilVertex2D

Source/Runtime/Engine/Public/GeomTools.h, строка 37 · function

```
FUtilVertex2D::FUtilVertex2D(const FVector2D & InPos)
```

AST · строки 37–39

```
38 Инициализирует — : Pos(InPos), Color(255,255,255,255), UV(0.f, 0.f), bInteriorEdge(false)
39 Пустое тело функции.
```

<a id="sym-1370491"></a>

## FUtilVertex2D::FUtilVertex2D

Source/Runtime/Engine/Public/GeomTools.h, строка 41 · function

```
FUtilVertex2D::FUtilVertex2D(const FVector2D & InPos,const FColor & InColor)
```

AST · строки 41–43

```
42 Инициализирует — : Pos(InPos), Color(InColor), UV(0.f, 0.f), bInteriorEdge(false)
43 Пустое тело функции.
```

<a id="sym-1370492"></a>

## FClipSMFace::CopyFace

Source/Runtime/Engine/Public/GeomTools.h, строка 93 · function

```
void FClipSMFace::CopyFace(const FClipSMFace & OtherFace)
```

AST · строки 93–96

```
95 Вызывает FMemory::Memcpy(this,&OtherFace,sizeof(FClipSMFace))
```

<a id="sym-1370493"></a>

## FClipSMTriangle::ComputeGradientsAndNormal

Source/Runtime/Engine/Public/GeomTools.h, строка 105 · prototype

```
void FClipSMTriangle::ComputeGradientsAndNormal()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328659)

Комментарий исходника

```
Compute the triangle's normal, and the gradients of the triangle's vertex attributes over XYZ.
```

<a id="sym-1370494"></a>

## FClipSMTriangle::FClipSMTriangle

Source/Runtime/Engine/Public/GeomTools.h, строка 107 · function

```
FClipSMTriangle::FClipSMTriangle(int32 Init)
```

AST · строки 107–110

```
109 Вызывает FMemory::Memzero(this, sizeof(FClipSMTriangle))
```

<a id="sym-1370495"></a>

## FClipSMPolygon::FClipSMPolygon

Source/Runtime/Engine/Public/GeomTools.h, строка 118 · function

```
FClipSMPolygon::FClipSMPolygon(int32 Init)
```

AST · строки 118–121

```
120 Вызывает FMemory::Memzero(this, sizeof(FClipSMPolygon))
```

<a id="sym-1370496"></a>

## FGeomTools::GetClippableStaticMeshTriangles

Source/Runtime/Engine/Public/GeomTools.h, строка 127 · prototype

```
void FGeomTools::GetClippableStaticMeshTriangles(TArray<FClipSMTriangle> & OutClippableTriangles,const UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328643)

Комментарий исходника

```
Extracts the triangles from a static-mesh as clippable triangles.
```

<a id="sym-1370497"></a>

## FGeomTools::ClipMeshWithPlane

Source/Runtime/Engine/Public/GeomTools.h, строка 130 · prototype

```
void FGeomTools::ClipMeshWithPlane(TArray<FClipSMTriangle> & OutTris,TArray<FUtilEdge3D> & OutClipEdges,const TArray<FClipSMTriangle> & InTriangles,const FPlane & Plane)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328644)

Комментарий исходника

```
Take the input mesh and cut it with supplied plane, creating new verts etc. Also outputs new edges created on the plane.
```

<a id="sym-1370498"></a>

## FGeomTools::ProjectEdges

Source/Runtime/Engine/Public/GeomTools.h, строка 133 · prototype

```
void FGeomTools::ProjectEdges(TArray<FUtilEdge2D> & Out2DEdges,FMatrix & ToWorld,const TArray<FUtilEdge3D> & In3DEdges,const FPlane & InPlane)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328645)

Комментарий исходника

```
Take a set of 3D Edges and project them onto the supplied plane. Also returns matrix use to convert them back into 3D edges.
```

<a id="sym-1370499"></a>

## FGeomTools::Buid2DPolysFromEdges

Source/Runtime/Engine/Public/GeomTools.h, строка 136 · prototype

```
void FGeomTools::Buid2DPolysFromEdges(TArray<FUtilPoly2D> & OutPolys,const TArray<FUtilEdge2D> & InEdges,const FColor & VertColor)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328648)

Комментарий исходника

```
Given a set of edges, find the set of closed polygons created by them.
```

<a id="sym-1370500"></a>

## FGeomTools::TriangulatePoly

Source/Runtime/Engine/Public/GeomTools.h, строка 141 · prototype

```
bool FGeomTools::TriangulatePoly(TArray<FClipSMTriangle> & OutTris,const FClipSMPolygon & InPoly,bool bKeepColinearVertices=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328653)

Комментарий исходника

```
Given a polygon, decompose into triangles and append to OutTris.
@return	true if the triangulation was successful.
```

<a id="sym-1370501"></a>

## FGeomTools::Transform2DPolygonToSMPolygon

Source/Runtime/Engine/Public/GeomTools.h, строка 144 · prototype

```
FClipSMPolygon FGeomTools::Transform2DPolygonToSMPolygon(const FUtilPoly2D & InTri,const FMatrix & InMatrix)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328654)

Комментарий исходника

```
Transform triangle from 2D to 3D static-mesh triangle.
```

<a id="sym-1370502"></a>

## FGeomTools::GeneratePlanarFitPolyUVs

Source/Runtime/Engine/Public/GeomTools.h, строка 147 · prototype

```
void FGeomTools::GeneratePlanarFitPolyUVs(FUtilPoly2D & Polygon)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328655)

Комментарий исходника

```
Does a simple planar map using the bounds of this 2D polygon.
```

<a id="sym-1370503"></a>

## FGeomTools::GeneratePlanarTilingPolyUVs

Source/Runtime/Engine/Public/GeomTools.h, строка 150 · prototype

```
void FGeomTools::GeneratePlanarTilingPolyUVs(FUtilPoly2D & Polygon,float TileSize)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328656)

Комментарий исходника

```
Applies tiling UVs to the verts of this polygon
```

<a id="sym-1370504"></a>

## FGeomTools::RemoveRedundantTriangles

Source/Runtime/Engine/Public/GeomTools.h, строка 153 · prototype

```
void FGeomTools::RemoveRedundantTriangles(TArray<FClipSMTriangle> & Tris)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328661)

Комментарий исходника

```
Given a set of triangles, remove those which share an edge and could be collapsed into one triangle.
```

<a id="sym-1370505"></a>

## FGeomTools::Split2DPolysWithPlane

Source/Runtime/Engine/Public/GeomTools.h, строка 156 · prototype

```
void FGeomTools::Split2DPolysWithPlane(FUtilPoly2DSet & PolySet,const FPlane & Plane,const FColor & ExteriorVertColor,const FColor & InteriorVertColor)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328665)

Комментарий исходника

```
Split 2D polygons with a 3D plane.
```

<a id="sym-1370506"></a>

## FGeomTools::VectorsOnSameSide

Source/Runtime/Engine/Public/GeomTools.h, строка 159 · prototype

```
bool FGeomTools::VectorsOnSameSide(const FVector3f & Vec,const FVector3f & A,const FVector3f & B,const float SameSideDotProductEpsilon=0.0f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328649)

Комментарий исходника

```
Given three direction vectors, indicates if A and B are on the same 'side' of Vec.
```

<a id="sym-1370507"></a>

## FGeomTools::PointInTriangle

Source/Runtime/Engine/Public/GeomTools.h, строка 162 · prototype

```
bool FGeomTools::PointInTriangle(const FVector3f & A,const FVector3f & B,const FVector3f & C,const FVector3f & P,const float InsideTriangleDotProductEpsilon=0.0f)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328650)

Комментарий исходника

```
Util to see if P lies within triangle created by A, B and C.
```

<a id="sym-1370508"></a>

## FGeomTools2D::CorrectPolygonWinding

Source/Runtime/Engine/Public/GeomTools.h, строка 173 · prototype

```
void FGeomTools2D::CorrectPolygonWinding(TArray<FVector2D> & OutVertices,const TArray<FVector2D> & Vertices,const bool bNegativeWinding)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328677)

Комментарий исходника

```
Corrects the polygon winding to match bNegativeWinding
Ie. If the vertex order doesn't match the winding, it is reversed
Returns empty array of points if num points < 3
```

<a id="sym-1370509"></a>

## FGeomTools2D::IsPolygonWindingCCW

Source/Runtime/Engine/Public/GeomTools.h, строка 177 · prototype

```
bool FGeomTools2D::IsPolygonWindingCCW(const TArray<FVector2D> & Points)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328666)

Комментарий исходника

```
Returns true if the points forming a polygon have CCW winding
Returns true if the polygon isn't valid
```

<a id="sym-1370510"></a>

## FGeomTools2D::IsPolygonWindingCCW

Source/Runtime/Engine/Public/GeomTools.h, строка 178 · prototype

```
bool FGeomTools2D::IsPolygonWindingCCW(const TArray<FIntPoint> & Points)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328667)

<a id="sym-1370511"></a>

## FGeomTools2D::ArePolygonsValid

Source/Runtime/Engine/Public/GeomTools.h, строка 181 · prototype

```
bool FGeomTools2D::ArePolygonsValid(const TArray<TArray<FVector2D>> & Polygons)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328678)

Комментарий исходника

```
Checks that these polygons can be successfully triangulated
```

<a id="sym-1370512"></a>

## FGeomTools2D::ReducePolygons

Source/Runtime/Engine/Public/GeomTools.h, строка 185 · prototype

```
TArray<TArray<FVector2D>> FGeomTools2D::ReducePolygons(const TArray<TArray<FVector2D>> & Polygons,const TArray<bool> & PolygonNegativeWinding)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328676)

Комментарий исходника

```
Merge additive and subtractive polygons, split them up into additive polygons
Assumes all polygons and overlapping polygons are valid, and the windings match the setting on the polygon
```

<a id="sym-1370513"></a>

## FGeomTools2D::TriangulatePoly

Source/Runtime/Engine/Public/GeomTools.h, строка 188 · prototype

```
bool FGeomTools2D::TriangulatePoly(TArray<FVector2D> & OutTris,const TArray<FVector2D> & PolygonVertices,bool bKeepColinearVertices=false)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328680)

Комментарий исходника

```
Triangulate a polygon. Check notes in implementation
```

<a id="sym-1370514"></a>

## FGeomTools2D::RemoveRedundantTriangles

Source/Runtime/Engine/Public/GeomTools.h, строка 191 · prototype

```
void FGeomTools2D::RemoveRedundantTriangles(TArray<FVector2D> & OutTriangles,const TArray<FVector2D> & InTriangles)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328681)

Комментарий исходника

```
2D version of RemoveRedundantTriangles from GeomTools
```

<a id="sym-1370515"></a>

## FGeomTools2D::GenerateConvexPolygonsFromTriangles

Source/Runtime/Engine/Public/GeomTools.h, строка 194 · prototype

```
void FGeomTools2D::GenerateConvexPolygonsFromTriangles(TArray<TArray<FVector2D>> & OutPolygons,const TArray<FVector2D> & InTriangles)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328682)

Комментарий исходника

```
Generate convex shapes
```

<a id="sym-1370516"></a>

## FGeomTools2D::GenerateConvexHullFromPoints

Source/Runtime/Engine/Public/GeomTools.h, строка 197 · prototype

```
void FGeomTools2D::GenerateConvexHullFromPoints(TArray<FVector2D> & OutConvexHull,TArray<FVector2D> & Points)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328683)

Комментарий исходника

```
Generate convex hull from points
```

<a id="sym-1370517"></a>

## FGeomTools2D::IsPointInPolygon

Source/Runtime/Engine/Public/GeomTools.h, строка 200 · prototype

```
bool FGeomTools2D::IsPointInPolygon(const FVector2D & TestPoint,const TArray<FVector2D> & PolygonPoints)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328684)

Комментарий исходника

```
Returns true if TestPoint is inside the polygon defined by PolygonPoints
```

<a id="sym-1370518"></a>

## FGeometryCacheVertexVertexFactory::FGeometryCacheVertexVertexFactory

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 80 · function

```
FGeometryCacheVertexVertexFactory::FGeometryCacheVertexVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 80–82

```
81 Инициализирует — : FVertexFactory(InFeatureLevel), PositionStreamIndex(-1), MotionBlurDataStreamIndex(-1)
82 Пустое тело функции.
```

<a id="sym-1370519"></a>

## FGeometryCacheVertexVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 104 · prototype

```
void FGeometryCacheVertexVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328694)

<a id="sym-1370520"></a>

## FGeometryCacheVertexVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 105 · prototype

```
bool FGeometryCacheVertexVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328707)

<a id="sym-1370521"></a>

## FGeometryCacheVertexVertexFactory::SetData

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 111 · prototype

```
void FGeometryCacheVertexVertexFactory::SetData(const FDataType & InData)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328695)

Комментарий исходника

```
An implementation of the interface used by TSynchronizedResource to update the resource with new data from the game thread.
```

<a id="sym-1370522"></a>

## FGeometryCacheVertexVertexFactory::SetData

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 113 · prototype

```
void FGeometryCacheVertexVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FDataType & InData)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328696)

<a id="sym-1370523"></a>

## FGeometryCacheVertexVertexFactory::CreateManualVertexFetchUniformBuffer

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 116 · prototype

```
void FGeometryCacheVertexVertexFactory::CreateManualVertexFetchUniformBuffer(const FVertexBuffer * PoistionBuffer,const FVertexBuffer * MotionBlurBuffer,FGeometryCacheVertexFactoryUserData & OutUserData) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328705)

<a id="sym-1370524"></a>

## FGeometryCacheVertexVertexFactory::CreateManualVertexFetchUniformBuffer

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 121 · prototype

```
void FGeometryCacheVertexVertexFactory::CreateManualVertexFetchUniformBuffer(FRHICommandListBase & RHICmdList,const FVertexBuffer * PoistionBuffer,const FVertexBuffer * MotionBlurBuffer,FGeometryCacheVertexFactoryUserData & OutUserData) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328706)

<a id="sym-1370525"></a>

## FGeometryCacheVertexVertexFactory::InitRHI

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 127 · prototype

```
void FGeometryCacheVertexVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328704)

<a id="sym-1370526"></a>

## FGeometryCacheVertexVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 129 · prototype

```
void FGeometryCacheVertexVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & OutElements)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328702)

<a id="sym-1370527"></a>

## FGeometryCacheVertexVertexFactory::GetVertexElements

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 130 · prototype

```
void FGeometryCacheVertexVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,FDataType & StreamComponentData,FVertexDeclarationElementList & OutElements)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328703)

<a id="sym-1370528"></a>

## FGeometryCacheVertexVertexFactory::GetVertexElements

Source/Runtime/Engine/Public/GeometryCacheVertexFactory.h, строка 136 · prototype

```
void FGeometryCacheVertexVertexFactory::GetVertexElements(ERHIFeatureLevel::Type FeatureLevel,EVertexInputStreamType InputStreamType,FDataType & StreamComponentData,FVertexDeclarationElementList & OutElements,FVertexStreamList & InOutStreams,int32 & OutPositionStreamIndex,int32 & OutMotionBlurDataStreamIndex)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328701)

<a id="sym-1370529"></a>

## FGeometryCollectionVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 34 · prototype

```
FGeometryCollectionVertexFactoryShaderParameters::DECLARE_TYPE_LAYOUT(FGeometryCollectionVertexFactoryShaderParameters,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-1370530"></a>

## FGeometryCollectionVertexFactoryShaderParameters::Bind

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 36 · function

```
void FGeometryCollectionVertexFactoryShaderParameters::Bind(const FShaderParameterMap & ParameterMap)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1370531"></a>

## FGeometryCollectionVertexFactoryShaderParameters::GetElementShaderBindings

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 40 · prototype

```
void FGeometryCollectionVertexFactoryShaderParameters::GetElementShaderBindings(const FSceneInterface * Scene,const FSceneView * View,const FMeshMaterialShader * Shader,const EVertexInputStreamType InputStreamType,ERHIFeatureLevel::Type FeatureLevel,const FVertexFactory * VertexFactory,const FMeshBatchElement & BatchElement,class FMeshDrawSingleShaderBindings & ShaderBindings,FVertexInputStreamArray & VertexStreams) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328720)

<a id="sym-1370532"></a>

## FGeometryCollectionVertexFactory::FGeometryCollectionVertexFactory

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 61 · function

```
FGeometryCollectionVertexFactory::FGeometryCollectionVertexFactory(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 61–65

```
62 Инициализирует — : FVertexFactory(InFeatureLevel) , LooseParameterUniformBuffer(nullptr)
64 Пустое тело функции.
```

<a id="sym-1370533"></a>

## FGeometryCollectionVertexFactory::ShouldCompilePermutation

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 78 · prototype

```
bool FGeometryCollectionVertexFactory::ShouldCompilePermutation(const FVertexFactoryShaderPermutationParameters & Parameters)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328713)

Комментарий исходника

```

Permutations are controlled by the material flag
```

<a id="sym-1370534"></a>

## FGeometryCollectionVertexFactory::ModifyCompilationEnvironment

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 84 · prototype

```
void FGeometryCollectionVertexFactory::ModifyCompilationEnvironment(const FVertexFactoryShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328714)

Комментарий исходника

```

Modify compile environment to enable instancing
@param OutEnvironment - shader compile environment to modify
```

<a id="sym-1370535"></a>

## FGeometryCollectionVertexFactory::ValidateCompiledResult

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 86 · prototype

```
void FGeometryCollectionVertexFactory::ValidateCompiledResult(const FVertexFactoryType * Type,EShaderPlatform Platform,const FShaderParameterMap & ParameterMap,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328715)

<a id="sym-1370536"></a>

## FGeometryCollectionVertexFactory::GetPSOPrecacheVertexFetchElements

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 88 · prototype

```
void FGeometryCollectionVertexFactory::GetPSOPrecacheVertexFetchElements(EVertexInputStreamType VertexInputStreamType,FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328716)

<a id="sym-1370537"></a>

## FGeometryCollectionVertexFactory::SetData

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 93 · function

```
void FGeometryCollectionVertexFactory::SetData(FRHICommandListBase & RHICmdList,const FDataType & InData)
```

AST · строки 93–97

```
95 Записывает в Data значение InData
96 Вызывает UpdateRHI(RHICmdList)
```

<a id="sym-1370538"></a>

## FGeometryCollectionVertexFactory::Copy

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 103 · function

```
void FGeometryCollectionVertexFactory::Copy(const FGeometryCollectionVertexFactory & Other)
```

AST · строки 103–113

```
105 Объявляет — FGeometryCollectionVertexFactory* VertexFactory = this;
106 Объявляет — const FDataType* DataCopy = &Other.Data;
107 Вызывает ENQUEUE_RENDER_COMMAND(FGeometryCollectionVertexFactoryCopyData)( [VertexFactory, DataCopy](FRHICommandListImmediate& RHICmdList) { VertexFactory->Data = *DataCopy; })
112 Вызывает BeginUpdateResourceRHI(this)
```

<a id="sym-1370539"></a>

## FGeometryCollectionVertexFactory::Copy::__anon048762570102

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 109 · function

```
FGeometryCollectionVertexFactory::Copy::__anon048762570102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [VertexFactory, DataCopy]
110 Записывает в VertexFactory->Data значение *DataCopy
```

<a id="sym-1370540"></a>

## FGeometryCollectionVertexFactory::InitRHI

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 116 · prototype

```
void FGeometryCollectionVertexFactory::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328717)

Комментарий исходника

```
FRenderResource interface.
```

<a id="sym-1370541"></a>

## FGeometryCollectionVertexFactory::ReleaseRHI

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 117 · prototype

```
void FGeometryCollectionVertexFactory::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328719)

<a id="sym-1370542"></a>

## FGeometryCollectionVertexFactory::GetPositionsSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 119 · function

```
FRHIShaderResourceView * FGeometryCollectionVertexFactory::GetPositionsSRV() const
```

AST · строки 119–122

```
121 Возвращает Data.PositionComponentSRV
```

<a id="sym-1370543"></a>

## FGeometryCollectionVertexFactory::GetTangentsSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 124 · function

```
FRHIShaderResourceView * FGeometryCollectionVertexFactory::GetTangentsSRV() const
```

AST · строки 124–127

```
126 Возвращает Data.TangentsSRV
```

<a id="sym-1370544"></a>

## FGeometryCollectionVertexFactory::GetTextureCoordinatesSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 129 · function

```
FRHIShaderResourceView * FGeometryCollectionVertexFactory::GetTextureCoordinatesSRV() const
```

AST · строки 129–132

```
131 Возвращает Data.TextureCoordinatesSRV
```

<a id="sym-1370545"></a>

## FGeometryCollectionVertexFactory::GetColorComponentsSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 134 · function

```
FRHIShaderResourceView * FGeometryCollectionVertexFactory::GetColorComponentsSRV() const
```

AST · строки 134–137

```
136 Возвращает Data.ColorComponentsSRV
```

<a id="sym-1370546"></a>

## FGeometryCollectionVertexFactory::GetColorIndexMask

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 139 · function

```
const uint32 FGeometryCollectionVertexFactory::GetColorIndexMask() const
```

AST · строки 139–142

```
141 Возвращает Data.ColorIndexMask
```

<a id="sym-1370547"></a>

## FGeometryCollectionVertexFactory::GetLightMapCoordinateIndex

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 144 · function

```
const int FGeometryCollectionVertexFactory::GetLightMapCoordinateIndex() const
```

AST · строки 144–147

```
146 Возвращает Data.LightMapCoordinateIndex
```

<a id="sym-1370548"></a>

## FGeometryCollectionVertexFactory::GetNumTexcoords

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 149 · function

```
const int FGeometryCollectionVertexFactory::GetNumTexcoords() const
```

AST · строки 149–152

```
151 Возвращает Data.NumTexCoords
```

<a id="sym-1370549"></a>

## FGeometryCollectionVertexFactory::GetUniformBuffer

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 154 · function

```
FRHIUniformBuffer * FGeometryCollectionVertexFactory::GetUniformBuffer() const
```

Возвращает результат UniformBuffer.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает UniformBuffer.GetReference()
```

<a id="sym-1370550"></a>

## FGeometryCollectionVertexFactory::GetLooseParameterBuffer

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 159 · function

```
FUniformBufferRHIRef FGeometryCollectionVertexFactory::GetLooseParameterBuffer() const
```

AST · строки 159–162

```
161 Возвращает LooseParameterUniformBuffer
```

<a id="sym-1370551"></a>

## FGeometryCollectionVertexFactory::SetBoneTransformSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 164 · function

```
void FGeometryCollectionVertexFactory::SetBoneTransformSRV(FRHIShaderResourceView * BoneTransformSRV)
```

Выполняет присваивание Data.BoneTransformSRV из BoneTransformSRV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–167

```
166 Записывает в Data.BoneTransformSRV значение BoneTransformSRV
```

<a id="sym-1370552"></a>

## FGeometryCollectionVertexFactory::GetBoneTransformSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 169 · function

```
FRHIShaderResourceView * FGeometryCollectionVertexFactory::GetBoneTransformSRV() const
```

AST · строки 169–172

```
171 Возвращает Data.BoneTransformSRV
```

<a id="sym-1370553"></a>

## FGeometryCollectionVertexFactory::SetBonePrevTransformSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 174 · function

```
void FGeometryCollectionVertexFactory::SetBonePrevTransformSRV(FRHIShaderResourceView * BonePrevTransformSRV)
```

Выполняет присваивание Data.BonePrevTransformSRV из BonePrevTransformSRV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в Data.BonePrevTransformSRV значение BonePrevTransformSRV
```

<a id="sym-1370554"></a>

## FGeometryCollectionVertexFactory::GetBonePrevTransformSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 179 · function

```
FRHIShaderResourceView * FGeometryCollectionVertexFactory::GetBonePrevTransformSRV() const
```

AST · строки 179–182

```
181 Возвращает Data.BonePrevTransformSRV
```

<a id="sym-1370555"></a>

## FGeometryCollectionVertexFactory::SetBoneMapSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 184 · function

```
void FGeometryCollectionVertexFactory::SetBoneMapSRV(FRHIShaderResourceView * BoneMapSRV)
```

Выполняет присваивание Data.BoneMapSRV из BoneMapSRV. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в Data.BoneMapSRV значение BoneMapSRV
```

<a id="sym-1370556"></a>

## FGeometryCollectionVertexFactory::GetBoneMapSRV

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 189 · function

```
FRHIShaderResourceView * FGeometryCollectionVertexFactory::GetBoneMapSRV() const
```

AST · строки 189–192

```
191 Возвращает Data.BoneMapSRV
```

<a id="sym-1370557"></a>

## FGeometryCollectionVertexFactory::UseShaderBoneTransform

Source/Runtime/Engine/Public/GeometryCollectionRendering.h, строка 196 · prototype

```
bool FGeometryCollectionVertexFactory::UseShaderBoneTransform(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328712)

<a id="sym-1370558"></a>

## FGestureRecognizer::FGestureRecognizer

Source/Runtime/Engine/Public/GestureRecognizer.h, строка 22 · function

```
FGestureRecognizer::FGestureRecognizer()
```

AST · строки 22–24

```
22 Инициализирует — : bIsReadyForPinch(false), AnchorDistanceSq(0.0f), StartAngle(0.0f), bIsReadyForFlick(false), FlickTime(0.0f), PreviousTouchCount(0)
24 Пустое тело функции.
```

<a id="sym-1370559"></a>

## FGestureRecognizer::DetectGestures

Source/Runtime/Engine/Public/GestureRecognizer.h, строка 27 · prototype

```
void FGestureRecognizer::DetectGestures(TArrayView<const UE::FTouchState> TouchStates,UPlayerInput * PlayerInput,float DeltaTime)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328723)

Комментарий исходника

```
Attempt to detect touch gestures
```

<a id="sym-1370560"></a>

## FGestureRecognizer::SetAnchorDistanceSquared

Source/Runtime/Engine/Public/GestureRecognizer.h, строка 30 · prototype

```
void FGestureRecognizer::SetAnchorDistanceSquared(const FVector2D FirstPoint,const FVector2D SecontPoint)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328724)

Комментарий исходника

```
Save the distance between the anchor points
```

<a id="sym-1370561"></a>

## FGestureRecognizer::HandleGesture

Source/Runtime/Engine/Public/GestureRecognizer.h, строка 34 · prototype

```
void FGestureRecognizer::HandleGesture(UPlayerInput * PlayerInput,FKey Gesture,bool bStarted,bool bEnded)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328725)

Комментарий исходника

```
Internal processing of gestures
```

<a id="sym-1370562"></a>

## FEdGraphEditAction::FEdGraphEditAction

Source/Runtime/Engine/Public/GraphEditAction.h, строка 39 · function

```
FEdGraphEditAction::FEdGraphEditAction()
```

AST · строки 39–43

```
40 Инициализирует — : Action(GRAPHACTION_Default) , Graph (NULL) , bUserInvoked(false)
43 Пустое тело функции.
```

<a id="sym-1370563"></a>

## FEdGraphEditAction::FEdGraphEditAction

Source/Runtime/Engine/Public/GraphEditAction.h, строка 45 · function

```
FEdGraphEditAction::FEdGraphEditAction(EEdGraphActionType InAction,class UEdGraph * InGraph,class UEdGraphNode * InNode,bool bInUserInvoked)
```

AST · строки 45–51

```
46 Инициализирует — : Action(InAction) , Graph(InGraph) , bUserInvoked(bInUserInvoked)
50 Вызывает Nodes.Add(InNode)
```

<a id="sym-1370564"></a>

## FGroomVisualizationData::FGroomVisualizationData

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 74 · function

```
FGroomVisualizationData::FGroomVisualizationData()
```

AST · строки 74–77

```
75 Инициализирует — : bIsInitialized(false)
76 Пустое тело функции.
```

<a id="sym-1370565"></a>

## FGroomVisualizationData::Initialize

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 80 · prototype

```
void FGroomVisualizationData::Initialize()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328732)

Комментарий исходника

```
Initialize the system.
```

<a id="sym-1370566"></a>

## FGroomVisualizationData::IsInitialized

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 83 · function

```
bool FGroomVisualizationData::IsInitialized() const
```

AST · строки 83–83

```
83 Возвращает bIsInitialized
```

<a id="sym-1370567"></a>

## FGroomVisualizationData::GetModeDisplayName

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 86 · prototype

```
FText FGroomVisualizationData::GetModeDisplayName(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328733)

Комментарий исходника

```
Get the display name of a named mode from the available mode map. *
```

<a id="sym-1370568"></a>

## FGroomVisualizationData::GetViewMode

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 88 · prototype

```
EGroomViewMode FGroomVisualizationData::GetViewMode(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328734)

<a id="sym-1370569"></a>

## FGroomVisualizationData::GetModeDefaultComposited

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 90 · prototype

```
bool FGroomVisualizationData::GetModeDefaultComposited(const FName & InModeName) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328735)

<a id="sym-1370570"></a>

## FGroomVisualizationData::GetModeMap

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 92 · function

```
const TModeMap & FGroomVisualizationData::GetModeMap() const
```

Границы Ctags · строки 92–95

```
94 Возвращает ModeMap
```

<a id="sym-1370571"></a>

## FGroomVisualizationData::GetVisualizeConsoleCommandName

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 98 · function

```
const TCHAR * FGroomVisualizationData::GetVisualizeConsoleCommandName()
```

Возвращает результат TEXT с аргументами "r.HairStrands.ViewMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TEXT("r.HairStrands.ViewMode")
```

<a id="sym-1370572"></a>

## GetGroomVisualizationData

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 118 · prototype

```
FGroomVisualizationData & GetGroomVisualizationData()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328736)

<a id="sym-1370573"></a>

## GetGroomViewMode

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 119 · prototype

```
EGroomViewMode GetGroomViewMode(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328728)

<a id="sym-1370574"></a>

## GetGroomViewModeName

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 120 · prototype

```
const TCHAR * GetGroomViewModeName(EGroomViewMode In)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328729)

<a id="sym-1370575"></a>

## IsGroomEnabled

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 121 · prototype

```
bool IsGroomEnabled()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328726)

<a id="sym-1370576"></a>

## SetGroomEnabled

Source/Runtime/Engine/Public/GroomVisualizationData.h, строка 122 · prototype

```
void SetGroomEnabled(bool In)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328727)

<a id="sym-1370577"></a>

## FGrowOnlySpanAllocator::FGrowOnlySpanAllocator

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 11 · function

```
FGrowOnlySpanAllocator::FGrowOnlySpanAllocator()
```

AST · строки 11–13

```
11 Инициализирует — : MaxSize(0)
13 Пустое тело функции.
```

<a id="sym-1370578"></a>

## FGrowOnlySpanAllocator::Allocate

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 16 · prototype

```
int32 FGrowOnlySpanAllocator::Allocate(int32 Num)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328737)

Комментарий исходника

```
Allocate a range.  Returns allocated StartOffset.
```

<a id="sym-1370579"></a>

## FGrowOnlySpanAllocator::Free

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 19 · prototype

```
void FGrowOnlySpanAllocator::Free(int32 BaseOffset,int32 Num)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328738)

Комментарий исходника

```
Free an already allocated range.
```

<a id="sym-1370580"></a>

## FGrowOnlySpanAllocator::GetSparselyAllocatedSize

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 21 · function

```
int32 FGrowOnlySpanAllocator::GetSparselyAllocatedSize() const
```

AST · строки 21–31

```
23 Объявляет — int32 AllocatedSize = MaxSize;
25 Цикл — for (int32 i = 0; i < FreeSpans.Num(); i++)
27   Обновляет AllocatedSize операцией -= с FreeSpans[i].Num
30 Возвращает AllocatedSize
```

<a id="sym-1370581"></a>

## FGrowOnlySpanAllocator::GetMaxSize

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 33 · function

```
int32 FGrowOnlySpanAllocator::GetMaxSize() const
```

AST · строки 33–36

```
35 Возвращает MaxSize
```

<a id="sym-1370582"></a>

## FGrowOnlySpanAllocator::GetNumFreeSpans

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 38 · function

```
int32 FGrowOnlySpanAllocator::GetNumFreeSpans() const
```

Возвращает результат FreeSpans.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FreeSpans.Num()
```

<a id="sym-1370583"></a>

## FGrowOnlySpanAllocator::IsFree

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 48 · function

```
bool FGrowOnlySpanAllocator::IsFree(int32 Index) const
```

AST · строки 48–65

```
51 Если (Index >= MaxSize)
53   Возвращает true
56 Перебор — for (const auto& FreeSpan : FreeSpans)
58   Если (Index >= FreeSpan.StartOffset && Index < FreeSpan.StartOffset + FreeSpan.Num)
60     Возвращает true
64 Возвращает false
```

<a id="sym-1370584"></a>

## FGrowOnlySpanAllocator::BeginDeferMerges

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 72 · prototype

```
void FGrowOnlySpanAllocator::BeginDeferMerges()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328739)

Комментарий исходника

```
Between these calls to Free just appends the allocation to the free list, rather than trying to merge with existing allocations.
At EndDeferMerges the free list is consolidated by sorting and merging all spans. This amortises the cost of the merge over many calls.
```

<a id="sym-1370585"></a>

## FGrowOnlySpanAllocator::EndDeferMerges

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 73 · prototype

```
void FGrowOnlySpanAllocator::EndDeferMerges()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328740)

<a id="sym-1370586"></a>

## FGrowOnlySpanAllocator::FLinearAllocation::FLinearAllocation

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 80 · function

```
FGrowOnlySpanAllocator::FLinearAllocation::FLinearAllocation(int32 InStartOffset,int32 InNum)
```

AST · строки 80–83

```
80 Инициализирует — : StartOffset(InStartOffset), Num(InNum)
83 Пустое тело функции.
```

<a id="sym-1370587"></a>

## FGrowOnlySpanAllocator::FLinearAllocation::Contains

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 88 · function

```
bool FGrowOnlySpanAllocator::FLinearAllocation::Contains(FLinearAllocation Other)
```

AST · строки 88–91

```
90 Возвращает StartOffset <= Other.StartOffset && (StartOffset + Num) >= (Other.StartOffset + Other.Num)
```

<a id="sym-1370588"></a>

## FGrowOnlySpanAllocator::FLinearAllocation::operator <

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 93 · function

```
bool FGrowOnlySpanAllocator::FLinearAllocation::operator <(const FLinearAllocation & Other) const
```

Результат определяет оператор < для левого операнда StartOffset и правого операнда Other.StartOffset.

AST · строки 93–96

```
95 Возвращает StartOffset < Other.StartOffset
```

<a id="sym-1370589"></a>

## FGrowOnlySpanAllocator::SearchFreeList

Source/Runtime/Engine/Public/GrowOnlySpanAllocator.h, строка 107 · prototype

```
int32 FGrowOnlySpanAllocator::SearchFreeList(int32 Num)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328741)

<a id="sym-1370590"></a>

## UHLODEngineSubsystem::Initialize

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 18 · prototype

```
void UHLODEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328742)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-1370591"></a>

## UHLODEngineSubsystem::Deinitialize

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 19 · prototype

```
void UHLODEngineSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328743)

<a id="sym-1370592"></a>

## UHLODEngineSubsystem::CleanupHLODs

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 26 · prototype

```
bool UHLODEngineSubsystem::CleanupHLODs(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328752)

Комментарий исходника

```
Cleanup invalid LOD actors in the given world
@return true if any cleanup was performed
```

<a id="sym-1370593"></a>

## UHLODEngineSubsystem::CleanupHLODs

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 32 · prototype

```
bool UHLODEngineSubsystem::CleanupHLODs(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328751)

Комментарий исходника

```
Cleanup invalid LOD actors in the given level
@return true if any cleanup was performed
```

<a id="sym-1370594"></a>

## UHLODEngineSubsystem::DisableHLODCleanupOnLoad

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 38 · prototype

```
void UHLODEngineSubsystem::DisableHLODCleanupOnLoad(bool bInDisableHLODCleanup)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328744)

Комментарий исходника

```
By default, invalid LODActors are cleared when loading maps
Use this method to change that behavior
```

<a id="sym-1370595"></a>

## UHLODEngineSubsystem::DisableHLODSpawningOnLoad

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 44 · prototype

```
void UHLODEngineSubsystem::DisableHLODSpawningOnLoad(bool bInDisableHLODSpawning)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328745)

Комментарий исходника

```
By default, when HLODs are saved to HLOD packages, they are spawned as transient on load
Use this method to disable spawning.
```

<a id="sym-1370596"></a>

## UHLODEngineSubsystem::OnSaveLODActorsToHLODPackagesChanged

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 47 · prototype

```
void UHLODEngineSubsystem::OnSaveLODActorsToHLODPackagesChanged()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328746)

Комментарий исходника

```
Should be called when the "Save LOD Actors to HLOD Packages" option is toggled.
```

<a id="sym-1370597"></a>

## UHLODEngineSubsystem::RecreateLODActorsForWorld

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 51 · prototype

```
void UHLODEngineSubsystem::RecreateLODActorsForWorld(UWorld * InWorld,const UWorld::InitializationValues InInitializationValues)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328749)

Комментарий исходника

```
Recreate LOD actors for all levels in the provided world.
```

<a id="sym-1370598"></a>

## UHLODEngineSubsystem::RecreateLODActorsForLevel

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 54 · prototype

```
void UHLODEngineSubsystem::RecreateLODActorsForLevel(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328750)

Комментарий исходника

```
Recreate LOD actors for the given level.
```

<a id="sym-1370599"></a>

## UHLODEngineSubsystem::OnPreSaveWorld

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 56 · prototype

```
void UHLODEngineSubsystem::OnPreSaveWorld(UWorld * InWorld,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328754)

<a id="sym-1370600"></a>

## UHLODEngineSubsystem::UnregisterRecreateLODActorsDelegates

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 58 · prototype

```
void UHLODEngineSubsystem::UnregisterRecreateLODActorsDelegates()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328747)

<a id="sym-1370601"></a>

## UHLODEngineSubsystem::RegisterRecreateLODActorsDelegates

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 59 · prototype

```
void UHLODEngineSubsystem::RegisterRecreateLODActorsDelegates()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328748)

<a id="sym-1370602"></a>

## UHLODEngineSubsystem::CleanupHLOD

Source/Runtime/Engine/Public/HLOD/HLODEngineSubsystem.h, строка 61 · prototype

```
bool UHLODEngineSubsystem::CleanupHLOD(class ALODActor * InLODActor)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328753)

<a id="sym-1370603"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/HLOD/HLODLevelExclusion.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(EHLODLevelExclusion)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1370604"></a>

## FHLODISMComponentDesc::FHLODISMComponentDesc

Source/Runtime/Engine/Public/HLOD/HLODProxyDesc.h, строка 22 · prototype

```
FHLODISMComponentDesc::FHLODISMComponentDesc()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370605"></a>

## FHLODISMComponentDesc::FHLODISMComponentDesc

Source/Runtime/Engine/Public/HLOD/HLODProxyDesc.h, строка 23 · prototype

```
FHLODISMComponentDesc::FHLODISMComponentDesc(const UInstancedStaticMeshComponent * InISMComponent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328759)

<a id="sym-1370606"></a>

## FHLODISMComponentDesc::operator ==

Source/Runtime/Engine/Public/HLOD/HLODProxyDesc.h, строка 25 · prototype

```
bool FHLODISMComponentDesc::operator ==(const FHLODISMComponentDesc & Other) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328760)

<a id="sym-1370607"></a>

## UHLODProxyDesc::ShouldUpdateDesc

Source/Runtime/Engine/Public/HLOD/HLODProxyDesc.h, строка 52 · prototype

```
bool UHLODProxyDesc::ShouldUpdateDesc(const ALODActor * InLODActor) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328763)

Комментарий исходника

```
Test whether this description should be updated.
```

<a id="sym-1370608"></a>

## UHLODProxyDesc::UpdateFromLODActor

Source/Runtime/Engine/Public/HLOD/HLODProxyDesc.h, строка 58 · prototype

```
bool UHLODProxyDesc::UpdateFromLODActor(const ALODActor * InLODActor)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328762)

Комментарий исходника

```
Update the HLODDesc using a LODActor
@return true if the description changed.
```

<a id="sym-1370609"></a>

## UHLODProxyDesc::SpawnLODActor

Source/Runtime/Engine/Public/HLOD/HLODProxyDesc.h, строка 61 · prototype

```
ALODActor * UHLODProxyDesc::SpawnLODActor(ULevel * InLevel) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328764)

Комментарий исходника

```
Spawn a LODActor from this description.
```

<a id="sym-1370610"></a>

## FHLODProxyMesh::FHLODProxyMesh

Source/Runtime/Engine/Public/HLOD/HLODProxyMesh.h, строка 17 · prototype

```
FHLODProxyMesh::FHLODProxyMesh()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328767)

<a id="sym-1370611"></a>

## FHLODProxyMesh::FHLODProxyMesh

Source/Runtime/Engine/Public/HLOD/HLODProxyMesh.h, строка 20 · prototype

```
FHLODProxyMesh::FHLODProxyMesh(UStaticMesh * InStaticMesh,const FName & InKey)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328769)

<a id="sym-1370612"></a>

## FHLODProxyMesh::FHLODProxyMesh

Source/Runtime/Engine/Public/HLOD/HLODProxyMesh.h, строка 22 · prototype

```
FHLODProxyMesh::FHLODProxyMesh(ALODActor * InLODActor,UStaticMesh * InStaticMesh,const FName & InKey)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328768)

<a id="sym-1370613"></a>

## FHLODProxyMesh::operator ==

Source/Runtime/Engine/Public/HLOD/HLODProxyMesh.h, строка 24 · prototype

```
bool FHLODProxyMesh::operator ==(const FHLODProxyMesh & InHLODProxyMesh) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328770)

<a id="sym-1370614"></a>

## FHLODProxyMesh::GetStaticMesh

Source/Runtime/Engine/Public/HLOD/HLODProxyMesh.h, строка 28 · prototype

```
const UStaticMesh * FHLODProxyMesh::GetStaticMesh() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328771)

Комментарий исходника

```
Get the mesh for this proxy mesh
```

<a id="sym-1370615"></a>

## FHLODProxyMesh::GetLODActor

Source/Runtime/Engine/Public/HLOD/HLODProxyMesh.h, строка 31 · prototype

```
const TLazyObjectPtr<ALODActor> & FHLODProxyMesh::GetLODActor() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328772)

Комментарий исходника

```
Get the actor for this proxy mesh
```

<a id="sym-1370616"></a>

## FHLODProxyMesh::GetKey

Source/Runtime/Engine/Public/HLOD/HLODProxyMesh.h, строка 34 · prototype

```
const FName & FHLODProxyMesh::GetKey() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328773)

Комментарий исходника

```
Get the key for this proxy mesh
```

<a id="sym-1370617"></a>

## FHierarchicalSimplification::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/HLOD/HLODSetup.h, строка 24 · prototype

```
FHierarchicalSimplification::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1370618"></a>

## FHierarchicalSimplification::FHierarchicalSimplification

Source/Runtime/Engine/Public/HLOD/HLODSetup.h, строка 79 · prototype

```
FHierarchicalSimplification::FHierarchicalSimplification()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328774)

<a id="sym-1370619"></a>

## FHierarchicalSimplification::Serialize

Source/Runtime/Engine/Public/HLOD/HLODSetup.h, строка 82 · prototype

```
bool FHierarchicalSimplification::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328775)

<a id="sym-1370620"></a>

## FHierarchicalSimplification::PostSerialize

Source/Runtime/Engine/Public/HLOD/HLODSetup.h, строка 85 · prototype

```
void FHierarchicalSimplification::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328776)

Комментарий исходника

```
Handles deprecated properties
```

<a id="sym-1370621"></a>

## FHierarchicalSimplification::GetSimplificationMethodMaterialSettings

Source/Runtime/Engine/Public/HLOD/HLODSetup.h, строка 89 · prototype

```
FMaterialProxySettings * FHierarchicalSimplification::GetSimplificationMethodMaterialSettings()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328777)

Комментарий исходника

```
Retrieve the correct material proxy settings based on the simplification method.
```

<a id="sym-1370622"></a>

## UHierarchicalLODSetup::UHierarchicalLODSetup

Source/Runtime/Engine/Public/HLOD/HLODSetup.h, строка 110 · prototype

```
UHierarchicalLODSetup::UHierarchicalLODSetup()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328778)

<a id="sym-1370623"></a>

## UHierarchicalLODSetup::PostEditChangeProperty

Source/Runtime/Engine/Public/HLOD/HLODSetup.h, строка 120 · prototype

```
void UHierarchicalLODSetup::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364244)

<a id="sym-1370624"></a>

## HModel::DECLARE_HIT_PROXY

Source/Runtime/Engine/Public/HModel.h, строка 23 · prototype

```
HModel::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1370625"></a>

## HModel::HModel

Source/Runtime/Engine/Public/HModel.h, строка 27 · function

```
HModel::HModel(UModelComponent * InComponent,UModel * InModel)
```

AST · строки 27–30

```
27 Инициализирует — : Component(InComponent), Model(InModel)
30 Пустое тело функции.
```

<a id="sym-1370626"></a>

## HModel::ResolveSurface

Source/Runtime/Engine/Public/HModel.h, строка 36 · prototype

```
bool HModel::ResolveSurface(const FSceneView * View,int32 X,int32 Y,uint32 & OutSurfaceIndex) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328819)

Комментарий исходника

```
Finds the surface at the given screen coordinates of a view family.
@return True if a surface was found.
```

<a id="sym-1370627"></a>

## HModel::AddReferencedObjects

Source/Runtime/Engine/Public/HModel.h, строка 39 · prototype

```
void HModel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328820)

Комментарий исходника

```
HHitProxy interface.
```

<a id="sym-1370628"></a>

## HModel::GetMouseCursor

Source/Runtime/Engine/Public/HModel.h, строка 40 · prototype

```
EMouseCursor::Type HModel::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328821)

<a id="sym-1370629"></a>

## HModel::GetModelComponent

Source/Runtime/Engine/Public/HModel.h, строка 43 · function

```
UModelComponent * HModel::GetModelComponent() const
```

AST · строки 43–43

```
43 Возвращает Component
```

<a id="sym-1370630"></a>

## HModel::GetModel

Source/Runtime/Engine/Public/HModel.h, строка 44 · function

```
UModel * HModel::GetModel() const
```

AST · строки 44–44

```
44 Возвращает Model
```

<a id="sym-1370631"></a>

## FHardwareInfo::RegisterHardwareInfo

Source/Runtime/Engine/Public/HardwareInfo.h, строка 25 · prototype

```
void FHardwareInfo::RegisterHardwareInfo(const FName SpecIdentifier,const FString & HardwareInfo)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328883)

Комментарий исходника

```
Register with the hardware info a detail which we may want to keep track of

@param SpecIdentifier - The piece of hardware information we are registering, must match the lookups above
@param HarwareInfo - The information we want to be associated with the input key.
```

<a id="sym-1370632"></a>

## FHardwareInfo::GetHardwareInfo

Source/Runtime/Engine/Public/HardwareInfo.h, строка 32 · prototype

```
FString FHardwareInfo::GetHardwareInfo(const FName SpecIdentifier)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328884)

Комментарий исходника

```
Get the hardware info detail you wanted to keep track of.

@param SpecIdentifier - The piece of hardware information we are registering, must match the lookups above
```

<a id="sym-1370633"></a>

## FHardwareInfo::GetHardwareDetailsString

Source/Runtime/Engine/Public/HardwareInfo.h, строка 39 · prototype

```
const FString FHardwareInfo::GetHardwareDetailsString()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328885)

Комментарий исходника

```
Get the full details of hardware information which has been registered in string format

@return The details of the hardware which were registered in a string format.
```

<a id="sym-1370634"></a>

## IHeterogeneousVolumeInterface::~IHeterogeneousVolumeInterface

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 14 · prototype

```
IHeterogeneousVolumeInterface::~IHeterogeneousVolumeInterface()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370635"></a>

## IHeterogeneousVolumeInterface::GetPrimitiveSceneProxy

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 15 · prototype

```
const FPrimitiveSceneProxy * IHeterogeneousVolumeInterface::GetPrimitiveSceneProxy() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370636"></a>

## IHeterogeneousVolumeInterface::GetBounds

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 18 · prototype

```
const FBoxSphereBounds & IHeterogeneousVolumeInterface::GetBounds() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370637"></a>

## IHeterogeneousVolumeInterface::GetLocalBounds

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 19 · prototype

```
const FBoxSphereBounds & IHeterogeneousVolumeInterface::GetLocalBounds() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370638"></a>

## IHeterogeneousVolumeInterface::GetLocalToWorld

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 20 · prototype

```
const FMatrix & IHeterogeneousVolumeInterface::GetLocalToWorld() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370639"></a>

## IHeterogeneousVolumeInterface::GetInstanceToLocal

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 23 · prototype

```
const FMatrix & IHeterogeneousVolumeInterface::GetInstanceToLocal() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370640"></a>

## IHeterogeneousVolumeInterface::GetInstanceToWorld

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 24 · prototype

```
const FMatrix IHeterogeneousVolumeInterface::GetInstanceToWorld() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370641"></a>

## IHeterogeneousVolumeInterface::GetVoxelResolution

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 27 · prototype

```
FIntVector IHeterogeneousVolumeInterface::GetVoxelResolution() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370642"></a>

## IHeterogeneousVolumeInterface::GetMinimumVoxelSize

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 28 · prototype

```
float IHeterogeneousVolumeInterface::GetMinimumVoxelSize() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370643"></a>

## IHeterogeneousVolumeInterface::IsPivotAtCentroid

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 29 · prototype

```
bool IHeterogeneousVolumeInterface::IsPivotAtCentroid() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370644"></a>

## IHeterogeneousVolumeInterface::GetStepFactor

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 32 · prototype

```
float IHeterogeneousVolumeInterface::GetStepFactor() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370645"></a>

## IHeterogeneousVolumeInterface::GetShadowStepFactor

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 33 · prototype

```
float IHeterogeneousVolumeInterface::GetShadowStepFactor() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370646"></a>

## IHeterogeneousVolumeInterface::GetShadowBiasFactor

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 34 · prototype

```
float IHeterogeneousVolumeInterface::GetShadowBiasFactor() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370647"></a>

## IHeterogeneousVolumeInterface::GetLightingDownsampleFactor

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 35 · prototype

```
float IHeterogeneousVolumeInterface::GetLightingDownsampleFactor() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370648"></a>

## IHeterogeneousVolumeInterface::GetMipBias

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 36 · prototype

```
float IHeterogeneousVolumeInterface::GetMipBias() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370649"></a>

## IHeterogeneousVolumeInterface::IsHoldout

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 39 · prototype

```
bool IHeterogeneousVolumeInterface::IsHoldout() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370650"></a>

## IHeterogeneousVolumeInterface::GetReadableName

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 42 · prototype

```
FString IHeterogeneousVolumeInterface::GetReadableName() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370651"></a>

## FHeterogeneousVolumeData::FHeterogeneousVolumeData

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 50 · function

```
FHeterogeneousVolumeData::FHeterogeneousVolumeData(const FPrimitiveSceneProxy * SceneProxy)
```

AST · строки 50–62

```
51 Инициализирует — : PrimitiveSceneProxy(SceneProxy) , InstanceToLocal(FMatrix::Identity) , VoxelResolution(FIntVector::ZeroValue) , MinimumVoxelSize(0.1f) , StepFactor(1.0f) , ShadowStepFactor(8.0f) , ShadowBiasFactor(0.0f) , LightingDownsampleFactor(1.0f) , MipBias(0.0f) , bPivotAtCentroid(false) , bHoldout(false)
62 Пустое тело функции.
```

<a id="sym-1370652"></a>

## FHeterogeneousVolumeData::FHeterogeneousVolumeData

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 64 · function

```
FHeterogeneousVolumeData::FHeterogeneousVolumeData(const FPrimitiveSceneProxy * SceneProxy,FString Name)
```

AST · строки 64–79

```
65 Инициализирует — : PrimitiveSceneProxy(SceneProxy) , InstanceToLocal(FMatrix::Identity) , VoxelResolution(FIntVector::ZeroValue) , MinimumVoxelSize(0.1f) , StepFactor(1.0f) , ShadowStepFactor(8.0f) , ShadowBiasFactor(0.0f) , LightingDownsampleFactor(1.0f) , MipBias(0.0f) , bPivotAtCentroid(false) , bHoldout(false) #if ACTOR_HAS_LABELS , ReadableName(Name)
79 Пустое тело функции.
```

<a id="sym-1370653"></a>

## FHeterogeneousVolumeData::~FHeterogeneousVolumeData

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 80 · prototype

```
FHeterogeneousVolumeData::~FHeterogeneousVolumeData()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370654"></a>

## FHeterogeneousVolumeData::GetPrimitiveSceneProxy

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 82 · function

```
const FPrimitiveSceneProxy * FHeterogeneousVolumeData::GetPrimitiveSceneProxy() const
```

AST · строки 82–82

```
82 Возвращает PrimitiveSceneProxy
```

<a id="sym-1370655"></a>

## FHeterogeneousVolumeData::GetBounds

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 85 · function

```
const FBoxSphereBounds & FHeterogeneousVolumeData::GetBounds() const
```

Возвращает результат PrimitiveSceneProxy->GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает PrimitiveSceneProxy->GetBounds()
```

<a id="sym-1370656"></a>

## FHeterogeneousVolumeData::GetLocalBounds

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 86 · function

```
const FBoxSphereBounds & FHeterogeneousVolumeData::GetLocalBounds() const
```

Возвращает результат PrimitiveSceneProxy->GetLocalBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–86

```
86 Возвращает PrimitiveSceneProxy->GetLocalBounds()
```

<a id="sym-1370657"></a>

## FHeterogeneousVolumeData::GetLocalToWorld

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 87 · function

```
const FMatrix & FHeterogeneousVolumeData::GetLocalToWorld() const
```

Возвращает результат PrimitiveSceneProxy->GetLocalToWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–87

```
87 Возвращает PrimitiveSceneProxy->GetLocalToWorld()
```

<a id="sym-1370658"></a>

## FHeterogeneousVolumeData::GetInstanceToLocal

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 88 · function

```
const FMatrix & FHeterogeneousVolumeData::GetInstanceToLocal() const
```

Границы Ctags · строки 88–88

```
88 Возвращает InstanceToLocal
```

<a id="sym-1370659"></a>

## FHeterogeneousVolumeData::GetInstanceToWorld

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 89 · function

```
const FMatrix FHeterogeneousVolumeData::GetInstanceToWorld() const
```

AST · строки 89–89

```
89 Возвращает InstanceToLocal * PrimitiveSceneProxy->GetLocalToWorld()
```

<a id="sym-1370660"></a>

## FHeterogeneousVolumeData::GetVoxelResolution

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 92 · function

```
FIntVector FHeterogeneousVolumeData::GetVoxelResolution() const
```

AST · строки 92–92

```
92 Возвращает VoxelResolution
```

<a id="sym-1370661"></a>

## FHeterogeneousVolumeData::GetMinimumVoxelSize

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 93 · function

```
float FHeterogeneousVolumeData::GetMinimumVoxelSize() const
```

AST · строки 93–93

```
93 Возвращает MinimumVoxelSize
```

<a id="sym-1370662"></a>

## FHeterogeneousVolumeData::IsPivotAtCentroid

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 94 · function

```
bool FHeterogeneousVolumeData::IsPivotAtCentroid() const
```

AST · строки 94–94

```
94 Возвращает bPivotAtCentroid
```

<a id="sym-1370663"></a>

## FHeterogeneousVolumeData::GetStepFactor

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 97 · function

```
float FHeterogeneousVolumeData::GetStepFactor() const
```

AST · строки 97–97

```
97 Возвращает StepFactor
```

<a id="sym-1370664"></a>

## FHeterogeneousVolumeData::GetShadowStepFactor

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 98 · function

```
float FHeterogeneousVolumeData::GetShadowStepFactor() const
```

AST · строки 98–98

```
98 Возвращает ShadowStepFactor
```

<a id="sym-1370665"></a>

## FHeterogeneousVolumeData::GetShadowBiasFactor

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 99 · function

```
float FHeterogeneousVolumeData::GetShadowBiasFactor() const
```

AST · строки 99–99

```
99 Возвращает ShadowBiasFactor
```

<a id="sym-1370666"></a>

## FHeterogeneousVolumeData::GetLightingDownsampleFactor

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 100 · function

```
float FHeterogeneousVolumeData::GetLightingDownsampleFactor() const
```

AST · строки 100–100

```
100 Возвращает LightingDownsampleFactor
```

<a id="sym-1370667"></a>

## FHeterogeneousVolumeData::GetMipBias

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 101 · function

```
float FHeterogeneousVolumeData::GetMipBias() const
```

AST · строки 101–101

```
101 Возвращает MipBias
```

<a id="sym-1370668"></a>

## FHeterogeneousVolumeData::IsHoldout

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 104 · function

```
bool FHeterogeneousVolumeData::IsHoldout() const
```

AST · строки 104–104

```
104 Возвращает bHoldout
```

<a id="sym-1370669"></a>

## FHeterogeneousVolumeData::GetReadableName

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 120 · function

```
FString FHeterogeneousVolumeData::GetReadableName() const
```

AST · строки 120–120

```
120 Возвращает ReadableName
```

<a id="sym-1370670"></a>

## FHeterogeneousVolumeData::GetReadableName

Source/Runtime/Engine/Public/HeterogeneousVolumeInterface.h, строка 122 · function

```
FString FHeterogeneousVolumeData::GetReadableName() const
```

AST · строки 122–122

```
122 Возвращает PrimitiveSceneProxy->GetResourceName().ToString()
```

<a id="sym-1370671"></a>

## FFoliageOcclusionResults::FFoliageOcclusionResults

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 26 · function

```
FFoliageOcclusionResults::FFoliageOcclusionResults(TArray<bool> * InResults,int32 InResultsStart,int32 InNumResults)
```

AST · строки 26–32

```
27 Инициализирует — : Results(*InResults) , ResultsStart(InResultsStart) , NumResults(InNumResults) , FrameNumberRenderThread(GFrameNumberRenderThread)
31 Пустое тело функции.
```

<a id="sym-1370672"></a>

## FHierarchicalStaticMeshSceneProxy::GetTypeHash

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 62 · prototype

```
SIZE_T FHierarchicalStaticMeshSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328902)

<a id="sym-1370673"></a>

## FHierarchicalStaticMeshSceneProxy::FHierarchicalStaticMeshSceneProxy

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 64 · prototype

```
FHierarchicalStaticMeshSceneProxy::FHierarchicalStaticMeshSceneProxy(UHierarchicalInstancedStaticMeshComponent * InComponent,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328903)

<a id="sym-1370674"></a>

## FHierarchicalStaticMeshSceneProxy::SetupOcclusion

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 66 · prototype

```
void FHierarchicalStaticMeshSceneProxy::SetupOcclusion(UHierarchicalInstancedStaticMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328904)

<a id="sym-1370675"></a>

## FHierarchicalStaticMeshSceneProxy::CreateRenderThreadResources

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 70 · prototype

```
void FHierarchicalStaticMeshSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328905)

<a id="sym-1370676"></a>

## FHierarchicalStaticMeshSceneProxy::GetViewRelevance

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 72 · prototype

```
FPrimitiveViewRelevance FHierarchicalStaticMeshSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328906)

<a id="sym-1370677"></a>

## FHierarchicalStaticMeshSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 74 · prototype

```
void FHierarchicalStaticMeshSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328921)

<a id="sym-1370678"></a>

## FHierarchicalStaticMeshSceneProxy::GetOcclusionQueries

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 76 · prototype

```
const TArray<FBoxSphereBounds> * FHierarchicalStaticMeshSceneProxy::GetOcclusionQueries(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328923)

<a id="sym-1370679"></a>

## FHierarchicalStaticMeshSceneProxy::AcceptOcclusionResults

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 78 · prototype

```
void FHierarchicalStaticMeshSceneProxy::AcceptOcclusionResults(const FSceneView * View,TArray<bool> * Results,int32 ResultsStart,int32 NumResults)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328922)

<a id="sym-1370680"></a>

## FHierarchicalStaticMeshSceneProxy::AllowInstanceCullingOcclusionQueries

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 80 · function

```
bool FHierarchicalStaticMeshSceneProxy::AllowInstanceCullingOcclusionQueries() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-1370681"></a>

## FHierarchicalStaticMeshSceneProxy::HasSubprimitiveOcclusionQueries

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 82 · function

```
bool FHierarchicalStaticMeshSceneProxy::HasSubprimitiveOcclusionQueries() const
```

Результат определяет оператор > для левого операнда FirstOcclusionNode и правого операнда 0.

AST · строки 82–85

```
84 Возвращает FirstOcclusionNode > 0
```

<a id="sym-1370682"></a>

## FHierarchicalStaticMeshSceneProxy::GetInstanceDrawDistanceMinMax

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 87 · prototype

```
bool FHierarchicalStaticMeshSceneProxy::GetInstanceDrawDistanceMinMax(FVector2f & OutDistanceMinMax) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328924)

<a id="sym-1370683"></a>

## FHierarchicalStaticMeshSceneProxy::DrawStaticElements

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 89 · prototype

```
void FHierarchicalStaticMeshSceneProxy::DrawStaticElements(FStaticPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328907)

<a id="sym-1370684"></a>

## FHierarchicalStaticMeshSceneProxy::ApplyWorldOffset

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 91 · prototype

```
void FHierarchicalStaticMeshSceneProxy::ApplyWorldOffset(FRHICommandListBase & RHICmdList,FVector InOffset)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328908)

<a id="sym-1370685"></a>

## FHierarchicalStaticMeshSceneProxy::FillDynamicMeshElements

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 93 · prototype

```
void FHierarchicalStaticMeshSceneProxy::FillDynamicMeshElements(const FSceneView * View,FMeshElementCollector & Collector,const FFoliageElementParams & ElementParams,const FFoliageRenderInstanceParams & Instances) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328920)

<a id="sym-1370686"></a>

## FHierarchicalStaticMeshSceneProxy::Traverse

Source/Runtime/Engine/Public/HierarchicalStaticMeshSceneProxy.h, строка 96 · prototype

```
void FHierarchicalStaticMeshSceneProxy::Traverse(const FFoliageCullInstanceParams & Params,int32 Index,int32 MinLOD,int32 MaxLOD,bool bFullyContained=false) const
```

[Разбор связанной реализации](symbols-1329.md#sym-1328919)

<a id="sym-1370687"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHighResScreenshot,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1370688"></a>

## FHighResScreenshotConfig::FHighResScreenshotConfig

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 40 · prototype

```
FHighResScreenshotConfig::FHighResScreenshotConfig()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328994)

<a id="sym-1370689"></a>

## FHighResScreenshotConfig::Init

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 43 · prototype

```
void FHighResScreenshotConfig::Init()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328995)

Комментарий исходника

```
Initialize the Image write queue necessary for asynchronously saving screenshots *
```

<a id="sym-1370690"></a>

## FHighResScreenshotConfig::PopulateImageTaskParams

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 46 · prototype

```
void FHighResScreenshotConfig::PopulateImageTaskParams(FImageWriteTask & InOutTask)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328996)

Комментарий исходника

```
Populate the specified task with parameters from the current high-res screenshot request
```

<a id="sym-1370691"></a>

## FHighResScreenshotConfig::ChangeViewport

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 49 · prototype

```
void FHighResScreenshotConfig::ChangeViewport(TWeakPtr<FSceneViewport> InViewport)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328997)

Комментарий исходника

```
Point the screenshot UI at a different viewport *
```

<a id="sym-1370692"></a>

## FHighResScreenshotConfig::ParseConsoleCommand

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 52 · prototype

```
bool FHighResScreenshotConfig::ParseConsoleCommand(const FString & InCmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1329.md#sym-1328998)

Комментарий исходника

```
Parse screenshot parameters from the supplied console command line *
```

<a id="sym-1370693"></a>

## FHighResScreenshotConfig::MergeMaskIntoAlpha

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 57 · prototype

```
bool FHighResScreenshotConfig::MergeMaskIntoAlpha(TArray<FColor> & InBitmap,const FIntRect & ViewRect)
```

[Разбор связанной реализации](symbols-1329.md#sym-1329000)

Комментарий исходника

```
Utility function for merging the mask buffer into the alpha channel of the supplied bitmap, if masking is enabled.
Returns true if the mask was written, and false otherwise.
```

<a id="sym-1370694"></a>

## FHighResScreenshotConfig::MergeMaskIntoAlpha

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 58 · prototype

```
bool FHighResScreenshotConfig::MergeMaskIntoAlpha(TArray<FLinearColor> & InBitmap,const FIntRect & ViewRect)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329001)

<a id="sym-1370695"></a>

## FHighResScreenshotConfig::SetHDRCapture

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 61 · prototype

```
void FHighResScreenshotConfig::SetHDRCapture(bool bCaptureHDRIN)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329002)

Комментарий исходника

```
Enable/disable HDR capable captures *
```

<a id="sym-1370696"></a>

## FHighResScreenshotConfig::SetForce128BitRendering

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 64 · prototype

```
void FHighResScreenshotConfig::SetForce128BitRendering(bool bForce)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329003)

Комментарий исходника

```
Enable/disable forcing 128-bit rendering pipeline for capture *
```

<a id="sym-1370697"></a>

## FHighResScreenshotConfig::SetResolution

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 67 · prototype

```
bool FHighResScreenshotConfig::SetResolution(uint32 ResolutionX,uint32 ResolutionY,float ResolutionScale=1.0f)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329004)

Комментарий исходника

```
Configure taking a high res screenshot
```

<a id="sym-1370698"></a>

## FHighResScreenshotConfig::SetFilename

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 70 · prototype

```
void FHighResScreenshotConfig::SetFilename(FString Filename)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329005)

Комментарий исходника

```
Configure screenshot filename
```

<a id="sym-1370699"></a>

## FHighResScreenshotConfig::SetMaskEnabled

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 73 · prototype

```
void FHighResScreenshotConfig::SetMaskEnabled(bool bShouldMaskBeEnabled)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329006)

Комментарий исходника

```
Configure screenshot mask is enabled
```

<a id="sym-1370700"></a>

## GetHighResScreenshotConfig

Source/Runtime/Engine/Public/HighResScreenshot.h, строка 76 · prototype

```
FHighResScreenshotConfig & GetHighResScreenshotConfig()
```

[Разбор связанной реализации](symbols-1329.md#sym-1328993)

<a id="sym-1370701"></a>

## HHitProxyType::HHitProxyType

Source/Runtime/Engine/Public/HitProxies.h, строка 40 · function

```
HHitProxyType::HHitProxyType(HHitProxyType * InParent,const TCHAR * InName)
```

AST · строки 40–43

```
40 Инициализирует — : Parent(InParent), Name(InName)
43 Пустое тело функции.
```

<a id="sym-1370702"></a>

## HHitProxyType::GetParent

Source/Runtime/Engine/Public/HitProxies.h, строка 44 · function

```
HHitProxyType * HHitProxyType::GetParent() const
```

AST · строки 44–44

```
44 Возвращает Parent
```

<a id="sym-1370703"></a>

## HHitProxyType::GetName

Source/Runtime/Engine/Public/HitProxies.h, строка 45 · function

```
const TCHAR * HHitProxyType::GetName() const
```

AST · строки 45–45

```
45 Возвращает Name
```

<a id="sym-1370704"></a>

## FHitProxyId::FHitProxyId

Source/Runtime/Engine/Public/HitProxies.h, строка 95 · function

```
FHitProxyId::FHitProxyId()
```

AST · строки 95–95

```
95 Инициализирует — : Index(INDEX_NONE)
95 Пустое тело функции.
```

<a id="sym-1370705"></a>

## FHitProxyId::FHitProxyId

Source/Runtime/Engine/Public/HitProxies.h, строка 98 · prototype

```
FHitProxyId::FHitProxyId(FColor Color)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329015)

Комментарий исходника

```
Color conversion constructor.
```

<a id="sym-1370706"></a>

## FHitProxyId::GetColor

Source/Runtime/Engine/Public/HitProxies.h, строка 103 · prototype

```
FColor FHitProxyId::GetColor() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329016)

Комментарий исходника

```
Maps the ID to a color which can be used to represent the ID.
```

<a id="sym-1370707"></a>

## operator ==

Source/Runtime/Engine/Public/HitProxies.h, строка 112 · function

```
bool operator ==(FHitProxyId X,FHitProxyId Y)
```

Результат определяет оператор == для левого операнда X.Index и правого операнда Y.Index.

AST · строки 112–115

```
114 Возвращает X.Index == Y.Index
```

<a id="sym-1370708"></a>

## operator !=

Source/Runtime/Engine/Public/HitProxies.h, строка 117 · function

```
bool operator !=(FHitProxyId X,FHitProxyId Y)
```

Результат определяет оператор != для левого операнда X.Index и правого операнда Y.Index.

AST · строки 117–120

```
119 Возвращает X.Index != Y.Index
```

<a id="sym-1370709"></a>

## FHitProxyId::FHitProxyId

Source/Runtime/Engine/Public/HitProxies.h, строка 125 · function

```
FHitProxyId::FHitProxyId(int32 InIndex)
```

AST · строки 125–125

```
125 Инициализирует — : Index(InIndex)
125 Пустое тело функции.
```

<a id="sym-1370710"></a>

## HHitProxy::DECLARE_HIT_PROXY_STATIC

Source/Runtime/Engine/Public/HitProxies.h, строка 139 · function

```
HHitProxy::DECLARE_HIT_PROXY_STATIC()
```

Возвращает результат StaticGetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–143

```
142 Возвращает StaticGetType()
```

<a id="sym-1370711"></a>

## HHitProxy::HHitProxy

Source/Runtime/Engine/Public/HitProxies.h, строка 155 · prototype

```
HHitProxy::HHitProxy(EHitProxyPriority InPriority=HPP_World)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329017)

<a id="sym-1370712"></a>

## HHitProxy::HHitProxy

Source/Runtime/Engine/Public/HitProxies.h, строка 156 · prototype

```
HHitProxy::HHitProxy(EHitProxyPriority InPriority,EHitProxyPriority InOrthoPriority)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329018)

<a id="sym-1370713"></a>

## HHitProxy::~HHitProxy

Source/Runtime/Engine/Public/HitProxies.h, строка 157 · prototype

```
HHitProxy::~HHitProxy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329019)

<a id="sym-1370714"></a>

## HHitProxy::AddReferencedObjects

Source/Runtime/Engine/Public/HitProxies.h, строка 158 · function

```
void HHitProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1370715"></a>

## HHitProxy::IsA

Source/Runtime/Engine/Public/HitProxies.h, строка 163 · prototype

```
bool HHitProxy::IsA(HHitProxyType * TestType) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329021)

Комментарий исходника

```
Determines whether the hit proxy is of the given type.
```

<a id="sym-1370716"></a>

## HHitProxy::GetMouseCursor

Source/Runtime/Engine/Public/HitProxies.h, строка 168 · prototype

```
EMouseCursor::Type HHitProxy::GetMouseCursor()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329022)

Комментарий исходника

```
Override to change the mouse based on what it is hovering over.
```

<a id="sym-1370717"></a>

## HHitProxy::AlwaysAllowsTranslucentPrimitives

Source/Runtime/Engine/Public/HitProxies.h, строка 177 · function

```
bool HHitProxy::AlwaysAllowsTranslucentPrimitives() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-1370718"></a>

## HHitProxy::GetElementHandle

Source/Runtime/Engine/Public/HitProxies.h, строка 185 · prototype

```
FTypedElementHandle HHitProxy::GetElementHandle() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329023)

Комментарий исходника

```
Get the element handle associated with this hit proxy, if any.
```

<a id="sym-1370719"></a>

## HHitProxy::InitHitProxy

Source/Runtime/Engine/Public/HitProxies.h, строка 188 · prototype

```
void HHitProxy::InitHitProxy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329020)

<a id="sym-1370720"></a>

## HitProxyCast

Source/Runtime/Engine/Public/HitProxies.h, строка 193 · function

```
DesiredType * HitProxyCast(HHitProxy * Src)
```

AST · строки 193–196

```
195 Возвращает ((Src != NULL) && (Src->IsA(DesiredType::StaticGetType()))) ? ((DesiredType*)Src) : NULL
```

<a id="sym-1370721"></a>

## HObject::DECLARE_HIT_PROXY

Source/Runtime/Engine/Public/HitProxies.h, строка 203 · prototype

```
HObject::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-1370722"></a>

## HObject::HObject

Source/Runtime/Engine/Public/HitProxies.h, строка 207 · function

```
HObject::HObject(UObject * InObject)
```

AST · строки 207–207

```
207 Инициализирует — : HHitProxy(HPP_UI), Object(InObject)
207 Пустое тело функции.
```

<a id="sym-1370723"></a>

## HObject::Serialize

Source/Runtime/Engine/Public/HitProxies.h, строка 208 · function

```
void HObject::Serialize(FArchive & Ar)
```

AST · строки 208–211

```
210 Операция — Ar << Object
```

<a id="sym-1370724"></a>

## FHitProxyConsumer::AddHitProxy

Source/Runtime/Engine/Public/HitProxies.h, строка 225 · prototype

```
void FHitProxyConsumer::AddHitProxy(HHitProxy * HitProxy)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370725"></a>

## IAssetCompilingManager::GetAssetTypeName

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 29 · prototype

```
FName IAssetCompilingManager::GetAssetTypeName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370726"></a>

## IAssetCompilingManager::GetAssetNameFormat

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 36 · prototype

```
FTextFormat IAssetCompilingManager::GetAssetNameFormat() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370727"></a>

## IAssetCompilingManager::GetDependentTypeNames

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 41 · prototype

```
TArrayView<FName> IAssetCompilingManager::GetDependentTypeNames() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370728"></a>

## IAssetCompilingManager::GetNumRemainingAssets

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 46 · prototype

```
int32 IAssetCompilingManager::GetNumRemainingAssets() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370729"></a>

## IAssetCompilingManager::FinishCompilationForObjects

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 51 · function

```
void IAssetCompilingManager::FinishCompilationForObjects(TArrayView<UObject * const> InObjects)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1370730"></a>

## IAssetCompilingManager::MarkCompilationAsCanceled

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 59 · function

```
void IAssetCompilingManager::MarkCompilationAsCanceled(TArrayView<UObject * const> InObjects)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1370731"></a>

## IAssetCompilingManager::FinishAllCompilation

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 64 · prototype

```
void IAssetCompilingManager::FinishAllCompilation()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370732"></a>

## IAssetCompilingManager::Shutdown

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 69 · prototype

```
void IAssetCompilingManager::Shutdown()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370733"></a>

## IAssetCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 77 · prototype

```
void IAssetCompilingManager::ProcessAsyncTasks(bool bLimitExecutionTime=false)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370734"></a>

## IAssetCompilingManager::ProcessAsyncTasks

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 82 · function

```
void IAssetCompilingManager::ProcessAsyncTasks(const AssetCompilation::FProcessAsyncTaskParams & Params)
```

Передаёт управление ProcessAsyncTasks с аргументами Params.bLimitExecutionTime. Сам вызов записан как отдельная инструкция.

AST · строки 82–86

```
85 Вызывает ProcessAsyncTasks(Params.bLimitExecutionTime)
```

<a id="sym-1370735"></a>

## IAssetCompilingManager::~IAssetCompilingManager

Source/Runtime/Engine/Public/IAssetCompilingManager.h, строка 88 · prototype

```
IAssetCompilingManager::~IAssetCompilingManager()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370736"></a>

## IAssetRegistryTagProviderInterface::ShouldAddCDOTagsToBlueprintClass

Source/Runtime/Engine/Public/IAssetRegistryTagProviderInterface.h, строка 25 · function

```
bool IAssetRegistryTagProviderInterface::ShouldAddCDOTagsToBlueprintClass() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1370737"></a>

## IDeviceProfileSelector::~IDeviceProfileSelector

Source/Runtime/Engine/Public/IDeviceProfileSelector.h, строка 20 · prototype

```
IDeviceProfileSelector::~IDeviceProfileSelector()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370738"></a>

## IDeviceProfileSelectorModule::IDeviceProfileSelectorModule

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 25 · function

```
IDeviceProfileSelectorModule::IDeviceProfileSelectorModule()
```

AST · строки 25–28

```
25 Инициализирует — : ConstrainedAspectRatio(0.0f), SafeZones(FVector4f::Zero())
28 Пустое тело функции.
```

<a id="sym-1370739"></a>

## IDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 35 · prototype

```
const FString IDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370740"></a>

## IDeviceProfileSelectorModule::ExportDeviceParametersToJson

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 42 · function

```
void IDeviceProfileSelectorModule::ExportDeviceParametersToJson(FString & FolderLocation,TArray<FString> & OutExportedFiles)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1370741"></a>

## IDeviceProfileSelectorModule::CanExportDeviceParametersToJson

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 48 · function

```
bool IDeviceProfileSelectorModule::CanExportDeviceParametersToJson()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1370742"></a>

## IDeviceProfileSelectorModule::IsJsonCompatible

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 53 · function

```
bool IDeviceProfileSelectorModule::IsJsonCompatible(const FString & JsonLocation)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1370743"></a>

## IDeviceProfileSelectorModule::GetDeviceParametersFromJson

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 60 · function

```
void IDeviceProfileSelectorModule::GetDeviceParametersFromJson(FString & JsonLocation,TMap<FString,FString> & OutDeviceParameters)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1370744"></a>

## IDeviceProfileSelectorModule::GetConstrainedAspectRatio

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 66 · function

```
float IDeviceProfileSelectorModule::GetConstrainedAspectRatio()
```

AST · строки 66–66

```
66 Возвращает ConstrainedAspectRatio
```

<a id="sym-1370745"></a>

## IDeviceProfileSelectorModule::GetSafeZones

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 72 · function

```
FVector4f IDeviceProfileSelectorModule::GetSafeZones()
```

AST · строки 72–72

```
72 Возвращает SafeZones
```

<a id="sym-1370746"></a>

## IDeviceProfileSelectorModule::CanGetDeviceParametersFromJson

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 78 · function

```
bool IDeviceProfileSelectorModule::CanGetDeviceParametersFromJson()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-1370747"></a>

## IDeviceProfileSelectorModule::GetPreviewShaderPlatform

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 83 · function

```
const EShaderPlatform IDeviceProfileSelectorModule::GetPreviewShaderPlatform()
```

AST · строки 83–83

```
83 Возвращает EShaderPlatform::SP_NumPlatforms
```

<a id="sym-1370748"></a>

## IDeviceProfileSelectorModule::GetDeviceProfileName

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 91 · function

```
const FString IDeviceProfileSelectorModule::GetDeviceProfileName()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает FString()
```

<a id="sym-1370749"></a>

## IDeviceProfileSelectorModule::SetSelectorProperties

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 97 · function

```
void IDeviceProfileSelectorModule::SetSelectorProperties(const TMap<FString,FString> & SelectorProperties)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1370750"></a>

## IDeviceProfileSelectorModule::GetSelectorPropertyValue

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 105 · function

```
bool IDeviceProfileSelectorModule::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT)
```

AST · строки 105–105

```
105 Вызывает PropertyValueOUT.Reset()
105 Возвращает false
```

<a id="sym-1370751"></a>

## IDeviceProfileSelectorModule::~IDeviceProfileSelectorModule

Source/Runtime/Engine/Public/IDeviceProfileSelectorModule.h, строка 110 · prototype

```
IDeviceProfileSelectorModule::~IDeviceProfileSelectorModule()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370752"></a>

## IPIEPreviewDeviceModule::GetRuntimeDeviceProfileName

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 12 · prototype

```
const FString IPIEPreviewDeviceModule::GetRuntimeDeviceProfileName()
```

Комментарий исходника

```
~ Begin IDeviceProfileSelectorModule Interface
```

<a id="sym-1370753"></a>

## IPIEPreviewDeviceModule::StartupModule

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 17 · prototype

```
void IPIEPreviewDeviceModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-1370754"></a>

## IPIEPreviewDeviceModule::ShutdownModule

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 18 · prototype

```
void IPIEPreviewDeviceModule::ShutdownModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1370755"></a>

## IPIEPreviewDeviceModule::~IPIEPreviewDeviceModule

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 24 · prototype

```
IPIEPreviewDeviceModule::~IPIEPreviewDeviceModule()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370756"></a>

## IPIEPreviewDeviceModule::GetPreviewPlatformName

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 31 · prototype

```
FName IPIEPreviewDeviceModule::GetPreviewPlatformName()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370757"></a>

## IPIEPreviewDeviceModule::CreatePIEPreviewDeviceWindow

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 36 · prototype

```
TSharedRef<SWindow> IPIEPreviewDeviceModule::CreatePIEPreviewDeviceWindow(FVector2D ClientSize,FText WindowTitle,EAutoCenter AutoCenterType,FVector2D ScreenPosition,TOptional<float> MaxWindowWidth,TOptional<float> MaxWindowHeight)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370758"></a>

## IPIEPreviewDeviceModule::OnWindowReady

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 41 · function

```
void IPIEPreviewDeviceModule::OnWindowReady(TSharedRef<SWindow> Window)
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1370759"></a>

## IPIEPreviewDeviceModule::ApplyPreviewDeviceState

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 46 · prototype

```
void IPIEPreviewDeviceModule::ApplyPreviewDeviceState()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370760"></a>

## IPIEPreviewDeviceModule::SetGameLayerManagerWidget

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 49 · function

```
void IPIEPreviewDeviceModule::SetGameLayerManagerWidget(TSharedPtr<class SGameLayerManager> GameLayerManager)
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1370761"></a>

## IPIEPreviewDeviceModule::SetPreviewDevice

Source/Runtime/Engine/Public/IPIEPreviewDeviceModule.h, строка 53 · prototype

```
void IPIEPreviewDeviceModule::SetPreviewDevice(const FString & DeviceName)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370762"></a>

## FISMComponentBatcher::FISMComponentBatcher

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 17 · function

```
FISMComponentBatcher::FISMComponentBatcher()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1370763"></a>

## FISMComponentBatcher::FISMComponentBatcher

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 21 · function

```
FISMComponentBatcher::FISMComponentBatcher(bool bInBuildMappingInfo)
```

AST · строки 21–24

```
22 Инициализирует — : bBuildMappingInfo(bInBuildMappingInfo)
23 Пустое тело функции.
```

<a id="sym-1370764"></a>

## FISMComponentBatcher::Add

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 30 · prototype

```
void FISMComponentBatcher::Add(const UActorComponent * InActorComponent)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329026)

Комментарий исходника

```
Add a single component to be batched
@param	InActorComponent	Component to be batched
```

<a id="sym-1370765"></a>

## FISMComponentBatcher::Add

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 37 · prototype

```
void FISMComponentBatcher::Add(const UActorComponent * InActorComponent,TFunctionRef<FTransform (const FTransform &)> InTransformFunc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329027)

Комментарий исходника

```
Add a single component to be batched
@param	InActorComponent	Component to be batched
@param	InTransformFunc		Function that takes the world space transform of an instance and modifies it. Must return a world space transform.
```

<a id="sym-1370766"></a>

## FISMComponentBatcher::Add

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 44 · prototype

```
void FISMComponentBatcher::Add(const UActorComponent * InComponent,TFunctionRef<bool (const FBox &)> InFilterFunc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329028)

Комментарий исходника

```
Add a single component to be batched
@param	InActorComponent	Component to be batched
@param	InFilterFunc		Function that can be used to filter out instances based on their world bounds.
```

<a id="sym-1370767"></a>

## FISMComponentBatcher::Add

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 52 · prototype

```
void FISMComponentBatcher::Add(const UActorComponent * InComponent,TFunctionRef<FTransform (const FTransform &)> InTransformFunc,TFunctionRef<bool (const FBox &)> InFilterFunc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329029)

Комментарий исходника

```
Add a single component to be batched
@param	InActorComponent	Component to be batched
@param	InTransformFunc		Function that takes the world space transform of an instance and modifies it. Must return a world space transform.
@param	InFilterFunc		Function that can be used to filter out instances based on their world bounds.
```

<a id="sym-1370768"></a>

## FISMComponentBatcher::Append

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 59 · function

```
void FISMComponentBatcher::Append(const TArray<TComponentClass * > & InComponents)
```

AST · строки 59–65

```
61 Перебор — for (const UActorComponent* InComponent : InComponents)
63   Вызывает Add(InComponent)
```

<a id="sym-1370769"></a>

## FISMComponentBatcher::Append

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 73 · function

```
void FISMComponentBatcher::Append(const TArray<TComponentClass * > & InComponents,TFunctionRef<FTransform (const FTransform &)> InTransformFunc)
```

AST · строки 73–79

```
75 Перебор — for (const UActorComponent* InComponent : InComponents)
77   Вызывает Add(InComponent, InTransformFunc)
```

<a id="sym-1370770"></a>

## FISMComponentBatcher::Append

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 87 · function

```
void FISMComponentBatcher::Append(const TArray<TComponentClass * > & InComponents,TFunctionRef<bool (const FBox &)> InFilterFunc)
```

AST · строки 87–93

```
89 Перебор — for (const UActorComponent* InComponent : InComponents)
91   Вызывает Add(InComponent, InFilterFunc)
```

<a id="sym-1370771"></a>

## FISMComponentBatcher::Append

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 102 · function

```
void FISMComponentBatcher::Append(const TArray<TComponentClass * > & InComponents,TFunctionRef<FTransform (const FTransform &)> InTransformFunc,TFunctionRef<bool (const FBox &)> InFilterFunc)
```

AST · строки 102–108

```
104 Перебор — for (const UActorComponent* InComponent : InComponents)
106   Вызывает Add(InComponent, InTransformFunc, InFilterFunc)
```

<a id="sym-1370772"></a>

## FISMComponentBatcher::GetNumInstances

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 113 · function

```
int32 FISMComponentBatcher::GetNumInstances() const
```

AST · строки 113–113

```
113 Возвращает NumInstances
```

<a id="sym-1370773"></a>

## FISMComponentBatcher::InitComponent

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 119 · prototype

```
void FISMComponentBatcher::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329031)

Комментарий исходника

```
Initialize the instances of the provided instanced static mesh component using the batched data stored in this class.
@param	ISMComponent	Instanced static mesh component which will be modified.
```

<a id="sym-1370774"></a>

## FISMComponentBatcher::InitComponent

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 125 · prototype

```
void FISMComponentBatcher::InitComponent(UInstancedSkinnedMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329032)

Комментарий исходника

```
Initialize the instances of the provided instanced skinned mesh component using the batched data stored in this class.
@param	ISMComponent	Instanced skinned mesh component which will be modified.
```

<a id="sym-1370775"></a>

## FISMComponentBatcher::GetHash

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 127 · function

```
uint32 FISMComponentBatcher::GetHash() const
```

AST · строки 127–134

```
129 Если (Hash == 0)
131   Вызывает ComputeHash()
133 Возвращает Hash
```

<a id="sym-1370776"></a>

## FISMComponentBatcher::GetComponentsToInstancesMap

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 150 · prototype

```
TArray<FComponentToInstancesMapping> FISMComponentBatcher::GetComponentsToInstancesMap()
```

Комментарий исходника

```
Retrieve the component to instances mapping.
Will only be populated if bBuildMappingInfo=true is provided to the batcher's constructor.
```

<a id="sym-1370777"></a>

## FISMComponentBatcher::AddInternal

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 153 · prototype

```
void FISMComponentBatcher::AddInternal(const UActorComponent * InComponent,TOptional<TFunctionRef<FTransform (const FTransform &)>> InTransformFunc,TOptional<TFunctionRef<bool (const FBox &)>> InFilterFunc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329030)

<a id="sym-1370778"></a>

## FISMComponentBatcher::ComputeHash

Source/Runtime/Engine/Public/ISMPartition/ISMComponentBatcher.h, строка 154 · prototype

```
void FISMComponentBatcher::ComputeHash() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329033)

<a id="sym-1370779"></a>

## FISMComponentInstance::FISMComponentInstance

Source/Runtime/Engine/Public/ISMPartition/ISMComponentData.h, строка 16 · function

```
GENERATED_USTRUCT_BODY () FISMComponentInstance::FISMComponentInstance(const int32 & InClientIndex,const int32 & InInstanceIndex,const int32 & InInstanceSubIndex)
```

AST · строки 16–22

```
17 Инициализирует — : ClientIndex(InClientIndex) , InstanceIndex(InInstanceIndex) , InstanceSubIndex(InInstanceSubIndex)
20 Пустое тело функции.
```

<a id="sym-1370780"></a>

## FISMComponentInstance::FISMComponentInstance

Source/Runtime/Engine/Public/ISMPartition/ISMComponentData.h, строка 24 · function

```
FISMComponentInstance::FISMComponentInstance()
```

AST · строки 24–30

```
25 Инициализирует — : ClientIndex(-1) , InstanceIndex(-1) , InstanceSubIndex(-1)
28 Пустое тело функции.
```

<a id="sym-1370781"></a>

## FISMClientInstance::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/ISMPartition/ISMComponentData.h, строка 49 · prototype

```
FISMClientInstance::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1370782"></a>

## FISMClientData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/ISMPartition/ISMComponentData.h, строка 60 · prototype

```
FISMClientData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1370783"></a>

## FISMComponentData::FISMComponentData

Source/Runtime/Engine/Public/ISMPartition/ISMComponentData.h, строка 73 · prototype

```
GENERATED_USTRUCT_BODY () FISMComponentData::FISMComponentData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1370784"></a>

## FISMComponentData::RegisterDelegates

Source/Runtime/Engine/Public/ISMPartition/ISMComponentData.h, строка 76 · prototype

```
void FISMComponentData::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329036)

<a id="sym-1370785"></a>

## FISMComponentData::UnregisterDelegates

Source/Runtime/Engine/Public/ISMPartition/ISMComponentData.h, строка 77 · prototype

```
void FISMComponentData::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329037)

<a id="sym-1370786"></a>

## FISMComponentData::HandleComponentMeshBoundsChanged

Source/Runtime/Engine/Public/ISMPartition/ISMComponentData.h, строка 78 · prototype

```
void FISMComponentData::HandleComponentMeshBoundsChanged(const FBoxSphereBounds & NewBounds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329038)

<a id="sym-1370787"></a>

## FISMComponentDescriptorBase::FISMComponentDescriptorBase

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 22 · prototype

```
FISMComponentDescriptorBase::FISMComponentDescriptorBase()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329039)

<a id="sym-1370788"></a>

## FISMComponentDescriptorBase::FISMComponentDescriptorBase

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 23 · prototype

```
FISMComponentDescriptorBase::FISMComponentDescriptorBase(ENoInit)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329040)

<a id="sym-1370789"></a>

## FISMComponentDescriptorBase::FISMComponentDescriptorBase

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 24 · prototype

```
FISMComponentDescriptorBase::FISMComponentDescriptorBase(const FISMComponentDescriptorBase &)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329041)

<a id="sym-1370790"></a>

## FISMComponentDescriptorBase::~FISMComponentDescriptorBase

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 25 · prototype

```
FISMComponentDescriptorBase::~FISMComponentDescriptorBase()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329042)

<a id="sym-1370791"></a>

## FISMComponentDescriptorBase::CreateComponent

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 27 · prototype

```
UInstancedStaticMeshComponent * FISMComponentDescriptorBase::CreateComponent(UObject * Outer,FName Name=NAME_None,EObjectFlags ObjectFlags=EObjectFlags::RF_NoFlags) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329072)

<a id="sym-1370792"></a>

## FISMComponentDescriptorBase::InitFrom

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 29 · prototype

```
void FISMComponentDescriptorBase::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329056)

<a id="sym-1370793"></a>

## FISMComponentDescriptorBase::ComputeHash

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 30 · prototype

```
uint32 FISMComponentDescriptorBase::ComputeHash() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329069)

<a id="sym-1370794"></a>

## FISMComponentDescriptorBase::InitComponent

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 31 · prototype

```
void FISMComponentDescriptorBase::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329073)

<a id="sym-1370795"></a>

## FISMComponentDescriptorBase::PostLoadFixup

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 33 · prototype

```
void FISMComponentDescriptorBase::PostLoadFixup(UObject * Loader)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329061)

<a id="sym-1370796"></a>

## FISMComponentDescriptorBase::operator !=

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 35 · prototype

```
bool FISMComponentDescriptorBase::operator !=(const FISMComponentDescriptorBase & Other) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329063)

<a id="sym-1370797"></a>

## FISMComponentDescriptorBase::operator ==

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 36 · prototype

```
bool FISMComponentDescriptorBase::operator ==(const FISMComponentDescriptorBase & Other) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329066)

<a id="sym-1370798"></a>

## FISMComponentDescriptorBase::DuplicateMaterialInterface

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 38 · prototype

```
UMaterialInterface * FISMComponentDescriptorBase::DuplicateMaterialInterface(const UMaterialInterface & InMaterialInterface,UObject & NewOuter)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329062)

<a id="sym-1370799"></a>

## GetTypeHash

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 40 · function

```
uint32 GetTypeHash(const FISMComponentDescriptorBase & Key)
```

Возвращает результат Key.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Key.GetTypeHash()
```

<a id="sym-1370800"></a>

## FISMComponentDescriptorBase::GetTypeHash

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 45 · function

```
uint32 FISMComponentDescriptorBase::GetTypeHash() const
```

AST · строки 45–52

```
47 Если (Hash == 0)
49   Вызывает ComputeHash()
51 Возвращает Hash
```

<a id="sym-1370801"></a>

## FISMComponentDescriptor::FISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 263 · prototype

```
FISMComponentDescriptor::FISMComponentDescriptor()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329043)

<a id="sym-1370802"></a>

## FISMComponentDescriptor::FISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 264 · prototype

```
FISMComponentDescriptor::FISMComponentDescriptor(const FISMComponentDescriptor &)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329047)

<a id="sym-1370803"></a>

## FISMComponentDescriptor::~FISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 265 · prototype

```
FISMComponentDescriptor::~FISMComponentDescriptor()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329048)

<a id="sym-1370804"></a>

## FISMComponentDescriptor::FISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 266 · prototype

```
FISMComponentDescriptor::FISMComponentDescriptor(const FSoftISMComponentDescriptor & Other)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329044)

<a id="sym-1370805"></a>

## FISMComponentDescriptor::CreateFrom

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 267 · prototype

```
FISMComponentDescriptor FISMComponentDescriptor::CreateFrom(const TSubclassOf<UStaticMeshComponent> & ComponentClass)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329055)

<a id="sym-1370806"></a>

## FISMComponentDescriptor::InitFrom

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 269 · prototype

```
void FISMComponentDescriptor::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329057)

<a id="sym-1370807"></a>

## FISMComponentDescriptor::ComputeHash

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 270 · prototype

```
uint32 FISMComponentDescriptor::ComputeHash() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329070)

<a id="sym-1370808"></a>

## FISMComponentDescriptor::InitComponent

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 271 · prototype

```
void FISMComponentDescriptor::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329074)

<a id="sym-1370809"></a>

## FISMComponentDescriptor::GetStaticMeshComponent

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 273 · function

```
TWeakObjectPtr<const UStaticMeshComponent> FISMComponentDescriptor::GetStaticMeshComponent() const
```

AST · строки 273–276

```
275 Возвращает StaticMeshComponent
```

<a id="sym-1370810"></a>

## FISMComponentDescriptor::operator !=

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 278 · prototype

```
bool FISMComponentDescriptor::operator !=(const FISMComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329064)

<a id="sym-1370811"></a>

## FISMComponentDescriptor::operator ==

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 279 · prototype

```
bool FISMComponentDescriptor::operator ==(const FISMComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329067)

<a id="sym-1370812"></a>

## operator <

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 281 · function

```
bool operator <(const FISMComponentDescriptor & Lhs,const FISMComponentDescriptor & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Hash и правого операнда Rhs.Hash.

AST · строки 281–284

```
283 Возвращает Lhs.Hash < Rhs.Hash
```

<a id="sym-1370813"></a>

## FSoftISMComponentDescriptor::FSoftISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 312 · prototype

```
FSoftISMComponentDescriptor::FSoftISMComponentDescriptor()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329049)

<a id="sym-1370814"></a>

## FSoftISMComponentDescriptor::~FSoftISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 313 · prototype

```
FSoftISMComponentDescriptor::~FSoftISMComponentDescriptor()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329054)

<a id="sym-1370815"></a>

## FSoftISMComponentDescriptor::FSoftISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 314 · prototype

```
FSoftISMComponentDescriptor::FSoftISMComponentDescriptor(const FISMComponentDescriptor & Other)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329050)

<a id="sym-1370816"></a>

## FSoftISMComponentDescriptor::FSoftISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 315 · prototype

```
FSoftISMComponentDescriptor::FSoftISMComponentDescriptor(const FSoftISMComponentDescriptor & Other)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329053)

<a id="sym-1370817"></a>

## FSoftISMComponentDescriptor::CreateFrom

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 316 · prototype

```
FSoftISMComponentDescriptor FSoftISMComponentDescriptor::CreateFrom(const TSubclassOf<UStaticMeshComponent> & ComponentClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1370818"></a>

## FSoftISMComponentDescriptor::InitFrom

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 318 · prototype

```
void FSoftISMComponentDescriptor::InitFrom(const UStaticMeshComponent * Component,bool bInitBodyInstance=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329058)

<a id="sym-1370819"></a>

## FSoftISMComponentDescriptor::ComputeHash

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 319 · prototype

```
uint32 FSoftISMComponentDescriptor::ComputeHash() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329071)

<a id="sym-1370820"></a>

## FSoftISMComponentDescriptor::InitComponent

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 320 · prototype

```
void FSoftISMComponentDescriptor::InitComponent(UInstancedStaticMeshComponent * ISMComponent) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329076)

<a id="sym-1370821"></a>

## FSoftISMComponentDescriptor::operator !=

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 322 · prototype

```
bool FSoftISMComponentDescriptor::operator !=(const FSoftISMComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329065)

<a id="sym-1370822"></a>

## FSoftISMComponentDescriptor::operator ==

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 323 · prototype

```
bool FSoftISMComponentDescriptor::operator ==(const FSoftISMComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329068)

<a id="sym-1370823"></a>

## operator <

Source/Runtime/Engine/Public/ISMPartition/ISMComponentDescriptor.h, строка 325 · function

```
bool operator <(const FSoftISMComponentDescriptor & Lhs,const FSoftISMComponentDescriptor & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Hash и правого операнда Rhs.Hash.

AST · строки 325–328

```
327 Возвращает Lhs.Hash < Rhs.Hash
```

<a id="sym-1370824"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogISMPartition,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1370825"></a>

## AISMPartitionActor::PreEditUndo

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 27 · prototype

```
void AISMPartitionActor::PreEditUndo()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329082)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-1370826"></a>

## AISMPartitionActor::PostEditUndo

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 28 · prototype

```
void AISMPartitionActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329083)

<a id="sym-1370827"></a>

## AISMPartitionActor::RegisterClient

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 31 · prototype

```
FISMClientHandle AISMPartitionActor::RegisterClient(const FGuid & ClientGuid)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329084)

<a id="sym-1370828"></a>

## AISMPartitionActor::UnregisterClient

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 32 · prototype

```
void AISMPartitionActor::UnregisterClient(FISMClientHandle & ClientHandle)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329085)

<a id="sym-1370829"></a>

## AISMPartitionActor::RegisterClientInstanceManager

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 34 · prototype

```
void AISMPartitionActor::RegisterClientInstanceManager(const FISMClientHandle & Handle,IISMPartitionInstanceManager * ClientInstanceManager)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329086)

<a id="sym-1370830"></a>

## AISMPartitionActor::RegisterClientInstanceManagerProvider

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 35 · prototype

```
void AISMPartitionActor::RegisterClientInstanceManagerProvider(const FISMClientHandle & Handle,IISMPartitionInstanceManagerProvider * ClientInstanceManagerProvider)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329087)

<a id="sym-1370831"></a>

## AISMPartitionActor::RegisterISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 37 · prototype

```
int32 AISMPartitionActor::RegisterISMComponentDescriptor(const FISMComponentDescriptor & Descriptor)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329088)

<a id="sym-1370832"></a>

## AISMPartitionActor::GetISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 38 · function

```
const FISMComponentDescriptor & AISMPartitionActor::GetISMComponentDescriptor(int32 DescriptorIndex) const
```

Возвращает результат индексирования Descriptors значением DescriptorIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Descriptors.

Границы Ctags · строки 38–38

```
38 Возвращает Descriptors[DescriptorIndex]
```

<a id="sym-1370833"></a>

## AISMPartitionActor::AddISMInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 40 · prototype

```
TArray<FSMInstanceId> AISMPartitionActor::AddISMInstance(const FISMClientHandle & Handle,const FTransform & InstanceTransform,const TSortedMap<int32,TArray<FTransform>> & InstanceDefinition)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329092)

<a id="sym-1370834"></a>

## AISMPartitionActor::RemoveISMInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 41 · prototype

```
void AISMPartitionActor::RemoveISMInstance(const FISMClientHandle & Handle,int32 InstanceIndex,bool * bOutIsEmpty=nullptr)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329103)

<a id="sym-1370835"></a>

## AISMPartitionActor::RemoveISMInstances

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 42 · prototype

```
void AISMPartitionActor::RemoveISMInstances(const FISMClientHandle & Handle)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329093)

<a id="sym-1370836"></a>

## AISMPartitionActor::SelectISMInstances

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 43 · prototype

```
void AISMPartitionActor::SelectISMInstances(const FISMClientHandle & Handle,bool bSelect,const TSet<int32> & Indices)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329104)

<a id="sym-1370837"></a>

## AISMPartitionActor::SetISMInstanceTransform

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 44 · prototype

```
void AISMPartitionActor::SetISMInstanceTransform(const FISMClientHandle & Handle,int32 InstanceIndex,const FTransform & NewTransform,bool bTeleport,const TSortedMap<int32,TArray<FTransform>> & InstanceDefinition)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329105)

<a id="sym-1370838"></a>

## AISMPartitionActor::GetISMInstanceIndex

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 45 · prototype

```
int32 AISMPartitionActor::GetISMInstanceIndex(const FISMClientHandle & Handle,const UInstancedStaticMeshComponent * ISMComponent,int32 ComponentIndex) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329107)

<a id="sym-1370839"></a>

## AISMPartitionActor::GetISMInstanceBounds

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 46 · prototype

```
FBox AISMPartitionActor::GetISMInstanceBounds(const FISMClientHandle & Handle,const TSet<int32> & Indices) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329108)

<a id="sym-1370840"></a>

## AISMPartitionActor::ReserveISMInstances

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 47 · prototype

```
void AISMPartitionActor::ReserveISMInstances(const FISMClientHandle & Handle,int32 AddedInstanceCount,const TSortedMap<int32,TArray<FTransform>> & InstanceDefinition)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329091)

<a id="sym-1370841"></a>

## AISMPartitionActor::IsISMComponent

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 49 · prototype

```
bool AISMPartitionActor::IsISMComponent(const UPrimitiveComponent * Component) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329106)

<a id="sym-1370842"></a>

## AISMPartitionActor::BeginUpdate

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 50 · prototype

```
void AISMPartitionActor::BeginUpdate()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329109)

<a id="sym-1370843"></a>

## AISMPartitionActor::EndUpdate

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 51 · prototype

```
void AISMPartitionActor::EndUpdate()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329110)

<a id="sym-1370844"></a>

## AISMPartitionActor::UpdateHISMTrees

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 52 · prototype

```
void AISMPartitionActor::UpdateHISMTrees(bool bAsync,bool bForce)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329111)

<a id="sym-1370845"></a>

## AISMPartitionActor::ForEachClientComponent

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 53 · prototype

```
void AISMPartitionActor::ForEachClientComponent(const FISMClientHandle & Handle,TFunctionRef<bool (UInstancedStaticMeshComponent *)> Callback) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329112)

<a id="sym-1370846"></a>

## AISMPartitionActor::ForEachClientSMInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 54 · prototype

```
void AISMPartitionActor::ForEachClientSMInstance(const FISMClientHandle & Handle,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329113)

<a id="sym-1370847"></a>

## AISMPartitionActor::ForEachClientSMInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 55 · prototype

```
void AISMPartitionActor::ForEachClientSMInstance(const FISMClientHandle & Handle,int32 InstanceIndex,TFunctionRef<bool (FSMInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329114)

<a id="sym-1370848"></a>

## AISMPartitionActor::OutputStats

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 56 · prototype

```
void AISMPartitionActor::OutputStats() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329081)

<a id="sym-1370849"></a>

## AISMPartitionActor::RemoveISMInstancesInternal

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 61 · prototype

```
void AISMPartitionActor::RemoveISMInstancesInternal(FISMComponentData & ComponentData,FISMClientData & OwnerData,int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329102)

<a id="sym-1370850"></a>

## AISMPartitionActor::InvalidateComponentLightingCache

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 63 · prototype

```
void AISMPartitionActor::InvalidateComponentLightingCache(FISMComponentData & ComponentData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329095)

<a id="sym-1370851"></a>

## AISMPartitionActor::AddInstanceToComponent

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 64 · prototype

```
int32 AISMPartitionActor::AddInstanceToComponent(FISMComponentData & ComponentData,const FTransform & WorldTransform)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329097)

<a id="sym-1370852"></a>

## AISMPartitionActor::UpdateInstanceTransform

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 65 · prototype

```
void AISMPartitionActor::UpdateInstanceTransform(FISMComponentData & ComponentData,int32 ComponentInstanceIndex,const FTransform & WorldTransform,bool bTeleport)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329098)

<a id="sym-1370853"></a>

## AISMPartitionActor::RemoveInstanceFromComponent

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 66 · prototype

```
void AISMPartitionActor::RemoveInstanceFromComponent(FISMComponentData & ComponentData,int32 ComponentInstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329096)

<a id="sym-1370854"></a>

## AISMPartitionActor::DestroyComponentIfEmpty

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 67 · prototype

```
bool AISMPartitionActor::DestroyComponentIfEmpty(FISMComponentDescriptor & Descriptor,FISMComponentData & ComponentData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329094)

<a id="sym-1370855"></a>

## AISMPartitionActor::ModifyComponent

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 68 · prototype

```
void AISMPartitionActor::ModifyComponent(FISMComponentData & ComponentData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329099)

<a id="sym-1370856"></a>

## AISMPartitionActor::CreateComponent

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 69 · prototype

```
void AISMPartitionActor::CreateComponent(const FISMComponentDescriptor & Descriptor,FISMComponentData & ComponentData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329100)

<a id="sym-1370857"></a>

## AISMPartitionActor::ModifyActor

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 70 · prototype

```
void AISMPartitionActor::ModifyActor()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329101)

<a id="sym-1370858"></a>

## AISMPartitionActor::GetSMInstanceDisplayName

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 75 · prototype

```
FText AISMPartitionActor::GetSMInstanceDisplayName(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329115)

Комментарий исходника

```
~ ISMInstanceManager interface
```

<a id="sym-1370859"></a>

## AISMPartitionActor::GetSMInstanceTooltip

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 76 · prototype

```
FText AISMPartitionActor::GetSMInstanceTooltip(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329116)

<a id="sym-1370860"></a>

## AISMPartitionActor::CanEditSMInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 77 · prototype

```
bool AISMPartitionActor::CanEditSMInstance(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329117)

<a id="sym-1370861"></a>

## AISMPartitionActor::CanMoveSMInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 78 · prototype

```
bool AISMPartitionActor::CanMoveSMInstance(const FSMInstanceId & InstanceId,const ETypedElementWorldType WorldType) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329118)

<a id="sym-1370862"></a>

## AISMPartitionActor::GetSMInstanceTransform

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 79 · prototype

```
bool AISMPartitionActor::GetSMInstanceTransform(const FSMInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329119)

<a id="sym-1370863"></a>

## AISMPartitionActor::SetSMInstanceTransform

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 80 · prototype

```
bool AISMPartitionActor::SetSMInstanceTransform(const FSMInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329120)

<a id="sym-1370864"></a>

## AISMPartitionActor::NotifySMInstanceMovementStarted

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 81 · prototype

```
void AISMPartitionActor::NotifySMInstanceMovementStarted(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329121)

<a id="sym-1370865"></a>

## AISMPartitionActor::NotifySMInstanceMovementOngoing

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 82 · prototype

```
void AISMPartitionActor::NotifySMInstanceMovementOngoing(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329122)

<a id="sym-1370866"></a>

## AISMPartitionActor::NotifySMInstanceMovementEnded

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 83 · prototype

```
void AISMPartitionActor::NotifySMInstanceMovementEnded(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329123)

<a id="sym-1370867"></a>

## AISMPartitionActor::NotifySMInstanceSelectionChanged

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 84 · prototype

```
void AISMPartitionActor::NotifySMInstanceSelectionChanged(const FSMInstanceId & InstanceId,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329124)

<a id="sym-1370868"></a>

## AISMPartitionActor::ForEachSMInstanceInSelectionGroup

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 85 · prototype

```
void AISMPartitionActor::ForEachSMInstanceInSelectionGroup(const FSMInstanceId & InstanceId,TFunctionRef<bool (FSMInstanceId)> Callback)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329125)

<a id="sym-1370869"></a>

## AISMPartitionActor::CanDeleteSMInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 86 · prototype

```
bool AISMPartitionActor::CanDeleteSMInstance(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329126)

<a id="sym-1370870"></a>

## AISMPartitionActor::DeleteSMInstances

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 87 · prototype

```
bool AISMPartitionActor::DeleteSMInstances(TArrayView<const FSMInstanceId> InstanceIds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329127)

<a id="sym-1370871"></a>

## AISMPartitionActor::CanDuplicateSMInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 88 · prototype

```
bool AISMPartitionActor::CanDuplicateSMInstance(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329128)

<a id="sym-1370872"></a>

## AISMPartitionActor::DuplicateSMInstances

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 89 · prototype

```
bool AISMPartitionActor::DuplicateSMInstances(TArrayView<const FSMInstanceId> InstanceIds,TArray<FSMInstanceId> & OutNewInstanceIds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329129)

<a id="sym-1370873"></a>

## AISMPartitionActor::GetISMPartitionInstanceManager

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 92 · prototype

```
FISMPartitionInstanceManager AISMPartitionActor::GetISMPartitionInstanceManager(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329130)

<a id="sym-1370874"></a>

## AISMPartitionActor::GetISMPartitionInstanceManagerChecked

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 93 · prototype

```
FISMPartitionInstanceManager AISMPartitionActor::GetISMPartitionInstanceManagerChecked(const FSMInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329131)

<a id="sym-1370875"></a>

## AISMPartitionActor::GetSMInstanceManager

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionActor.h, строка 98 · prototype

```
ISMInstanceManager * AISMPartitionActor::GetSMInstanceManager(const FSMInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329132)

Комментарий исходника

```
~ ISMInstanceManagerProvider interface
```

<a id="sym-1370876"></a>

## FISMClientHandle::FISMClientHandle

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 13 · prototype

```
FISMClientHandle::FISMClientHandle()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370877"></a>

## FISMClientHandle::IsValid

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 15 · function

```
bool FISMClientHandle::IsValid() const
```

AST · строки 15–15

```
15 Возвращает Index >= 0 && Guid.IsValid()
```

<a id="sym-1370878"></a>

## FISMClientHandle::operator bool

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 17 · function

```
FISMClientHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–20

```
19 Возвращает IsValid()
```

<a id="sym-1370879"></a>

## FISMClientHandle::operator ==

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 22 · function

```
bool FISMClientHandle::operator ==(const FISMClientHandle & InRHS) const
```

AST · строки 22–26

```
24 Возвращает Index == InRHS.Index && Guid == InRHS.Guid
```

<a id="sym-1370880"></a>

## FISMClientHandle::operator !=

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 28 · function

```
bool FISMClientHandle::operator !=(const FISMClientHandle & InRHS) const
```

AST · строки 28–31

```
30 Возвращает !(*this == InRHS)
```

<a id="sym-1370881"></a>

## FISMClientHandle::Serialize

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 33 · function

```
void FISMClientHandle::Serialize(FArchive & Ar)
```

AST · строки 33–37

```
35 Операция — Ar << Index
36 Операция — Ar << Guid
```

<a id="sym-1370882"></a>

## GetTypeHash

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 39 · function

```
uint32 GetTypeHash(const FISMClientHandle & InHandle)
```

Возвращает результат GetTypeHash с аргументами InHandle.Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает GetTypeHash(InHandle.Guid)
```

<a id="sym-1370883"></a>

## FISMClientHandle::FISMClientHandle

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 47 · function

```
FISMClientHandle::FISMClientHandle(int32 ClientIndex,FGuid ClientGuid)
```

AST · строки 47–52

```
48 Инициализирует — : Index(ClientIndex) , Guid(ClientGuid)
50 Пустое тело функции.
```

<a id="sym-1370884"></a>

## FISMClientInstanceId::operator bool

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 63 · function

```
FISMClientInstanceId::operator bool() const
```

Границы Ctags · строки 63–67

```
65 Возвращает Handle.IsValid() && Index != INDEX_NONE
```

<a id="sym-1370885"></a>

## FISMClientInstanceId::operator ==

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 69 · function

```
bool FISMClientInstanceId::operator ==(const FISMClientInstanceId & InRHS) const
```

AST · строки 69–73

```
71 Возвращает Handle == InRHS.Handle && Index == InRHS.Index
```

<a id="sym-1370886"></a>

## FISMClientInstanceId::operator !=

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 75 · function

```
bool FISMClientInstanceId::operator !=(const FISMClientInstanceId & InRHS) const
```

AST · строки 75–78

```
77 Возвращает !(*this == InRHS)
```

<a id="sym-1370887"></a>

## GetTypeHash

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionClient.h, строка 80 · function

```
uint32 GetTypeHash(const FISMClientInstanceId & InId)
```

AST · строки 80–83

```
82 Возвращает HashCombine(GetTypeHash(InId.Index), GetTypeHash(InId.Handle))
```

<a id="sym-1370888"></a>

## IISMPartitionInstanceManager::GetISMPartitionInstanceDisplayName

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 31 · function

```
FText IISMPartitionInstanceManager::GetISMPartitionInstanceDisplayName(const FISMClientInstanceId & InstanceId) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FText()
```

<a id="sym-1370889"></a>

## IISMPartitionInstanceManager::GetISMPartitionInstanceTooltip

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 39 · function

```
FText IISMPartitionInstanceManager::GetISMPartitionInstanceTooltip(const FISMClientInstanceId & InstanceId) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FText()
```

<a id="sym-1370890"></a>

## IISMPartitionInstanceManager::CanEditISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 48 · prototype

```
bool IISMPartitionInstanceManager::CanEditISMPartitionInstance(const FISMClientInstanceId & InstanceId) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370891"></a>

## IISMPartitionInstanceManager::CanMoveISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 54 · prototype

```
bool IISMPartitionInstanceManager::CanMoveISMPartitionInstance(const FISMClientInstanceId & InstanceId,const ETypedElementWorldType WorldType) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370892"></a>

## IISMPartitionInstanceManager::GetISMPartitionInstanceTransform

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 61 · prototype

```
bool IISMPartitionInstanceManager::GetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370893"></a>

## IISMPartitionInstanceManager::SetISMPartitionInstanceTransform

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 68 · prototype

```
bool IISMPartitionInstanceManager::SetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false,bool bTeleport=false)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370894"></a>

## IISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementStarted

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 74 · prototype

```
void IISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementStarted(const FISMClientInstanceId & InstanceId)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370895"></a>

## IISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementOngoing

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 80 · prototype

```
void IISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementOngoing(const FISMClientInstanceId & InstanceId)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370896"></a>

## IISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementEnded

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 86 · prototype

```
void IISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementEnded(const FISMClientInstanceId & InstanceId)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370897"></a>

## IISMPartitionInstanceManager::NotifyISMPartitionInstanceSelectionChanged

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 92 · prototype

```
void IISMPartitionInstanceManager::NotifyISMPartitionInstanceSelectionChanged(const FISMClientInstanceId & InstanceId,const bool bIsSelected)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370898"></a>

## IISMPartitionInstanceManager::CanDeleteISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 98 · function

```
bool IISMPartitionInstanceManager::CanDeleteISMPartitionInstance(const FISMClientInstanceId & InstanceId) const
```

Возвращает результат CanEditISMPartitionInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает CanEditISMPartitionInstance(InstanceId)
```

<a id="sym-1370899"></a>

## IISMPartitionInstanceManager::DeleteISMPartitionInstances

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 107 · prototype

```
bool IISMPartitionInstanceManager::DeleteISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370900"></a>

## IISMPartitionInstanceManager::CanDuplicateISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 113 · function

```
bool IISMPartitionInstanceManager::CanDuplicateISMPartitionInstance(const FISMClientInstanceId & InstanceId) const
```

Возвращает результат CanEditISMPartitionInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает CanEditISMPartitionInstance(InstanceId)
```

<a id="sym-1370901"></a>

## IISMPartitionInstanceManager::DuplicateISMPartitionInstances

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 122 · prototype

```
bool IISMPartitionInstanceManager::DuplicateISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds,TArray<FISMClientInstanceId> & OutNewInstanceIds)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370902"></a>

## IISMPartitionInstanceManagerProvider::GetISMPartitionInstanceManager

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 143 · prototype

```
IISMPartitionInstanceManager * IISMPartitionInstanceManagerProvider::GetISMPartitionInstanceManager(const FISMClientHandle & ClientHandle)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370903"></a>

## FISMPartitionInstanceManager::FISMPartitionInstanceManager

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 152 · prototype

```
FISMPartitionInstanceManager::FISMPartitionInstanceManager()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370904"></a>

## FISMPartitionInstanceManager::FISMPartitionInstanceManager

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 154 · function

```
FISMPartitionInstanceManager::FISMPartitionInstanceManager(const FISMClientInstanceId & InInstanceId,IISMPartitionInstanceManager * InInstanceManager)
```

AST · строки 154–158

```
155 Инициализирует — : InstanceId(InInstanceId) , InstanceManager(InInstanceManager)
157 Пустое тело функции.
```

<a id="sym-1370905"></a>

## FISMPartitionInstanceManager::operator bool

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 160 · function

```
FISMPartitionInstanceManager::operator bool() const
```

Границы Ctags · строки 160–164

```
162 Возвращает InstanceId && InstanceManager
```

<a id="sym-1370906"></a>

## FISMPartitionInstanceManager::operator ==

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 166 · function

```
bool FISMPartitionInstanceManager::operator ==(const FISMPartitionInstanceManager & InRHS) const
```

AST · строки 166–170

```
168 Возвращает InstanceId == InRHS.InstanceId && InstanceManager == InRHS.InstanceManager
```

<a id="sym-1370907"></a>

## FISMPartitionInstanceManager::operator !=

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 172 · function

```
bool FISMPartitionInstanceManager::operator !=(const FISMPartitionInstanceManager & InRHS) const
```

AST · строки 172–175

```
174 Возвращает !(*this == InRHS)
```

<a id="sym-1370908"></a>

## GetTypeHash

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 177 · function

```
uint32 GetTypeHash(const FISMPartitionInstanceManager & InId)
```

Возвращает результат GetTypeHash с аргументами InId.InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает GetTypeHash(InId.InstanceId)
```

<a id="sym-1370909"></a>

## FISMPartitionInstanceManager::GetInstanceId

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 182 · function

```
const FISMClientInstanceId & FISMPartitionInstanceManager::GetInstanceId() const
```

Границы Ctags · строки 182–182

```
182 Возвращает InstanceId
```

<a id="sym-1370910"></a>

## FISMPartitionInstanceManager::GetInstanceManager

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 183 · function

```
IISMPartitionInstanceManager * FISMPartitionInstanceManager::GetInstanceManager() const
```

AST · строки 183–183

```
183 Возвращает InstanceManager
```

<a id="sym-1370911"></a>

## FISMPartitionInstanceManager::GetISMPartitionInstanceDisplayName

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 186 · function

```
FText FISMPartitionInstanceManager::GetISMPartitionInstanceDisplayName() const
```

Возвращает результат InstanceManager->GetISMPartitionInstanceDisplayName с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает InstanceManager->GetISMPartitionInstanceDisplayName(InstanceId)
```

<a id="sym-1370912"></a>

## FISMPartitionInstanceManager::GetISMPartitionInstanceTooltip

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 187 · function

```
FText FISMPartitionInstanceManager::GetISMPartitionInstanceTooltip() const
```

Возвращает результат InstanceManager->GetISMPartitionInstanceTooltip с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает InstanceManager->GetISMPartitionInstanceTooltip(InstanceId)
```

<a id="sym-1370913"></a>

## FISMPartitionInstanceManager::CanEditISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 188 · function

```
bool FISMPartitionInstanceManager::CanEditISMPartitionInstance() const
```

Возвращает результат InstanceManager->CanEditISMPartitionInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает InstanceManager->CanEditISMPartitionInstance(InstanceId)
```

<a id="sym-1370914"></a>

## FISMPartitionInstanceManager::CanMoveISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 189 · function

```
bool FISMPartitionInstanceManager::CanMoveISMPartitionInstance(const ETypedElementWorldType WorldType) const
```

Возвращает результат InstanceManager->CanMoveISMPartitionInstance с аргументами InstanceId, WorldType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает InstanceManager->CanMoveISMPartitionInstance(InstanceId, WorldType)
```

<a id="sym-1370915"></a>

## FISMPartitionInstanceManager::GetISMPartitionInstanceTransform

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 190 · function

```
bool FISMPartitionInstanceManager::GetISMPartitionInstanceTransform(FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

Возвращает результат InstanceManager->GetISMPartitionInstanceTransform с аргументами InstanceId, OutInstanceTransform, bWorldSpace. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает InstanceManager->GetISMPartitionInstanceTransform(InstanceId, OutInstanceTransform, bWorldSpace)
```

<a id="sym-1370916"></a>

## FISMPartitionInstanceManager::SetISMPartitionInstanceTransform

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 191 · function

```
bool FISMPartitionInstanceManager::SetISMPartitionInstanceTransform(const FTransform & InstanceTransform,bool bWorldSpace=false,bool bTeleport=false) const
```

Возвращает результат InstanceManager->SetISMPartitionInstanceTransform с аргументами InstanceId, InstanceTransform, bWorldSpace, bTeleport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает InstanceManager->SetISMPartitionInstanceTransform(InstanceId, InstanceTransform, bWorldSpace, bTeleport)
```

<a id="sym-1370917"></a>

## FISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementStarted

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 192 · function

```
void FISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementStarted() const
```

Возвращает результат InstanceManager->NotifyISMPartitionInstanceMovementStarted с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает InstanceManager->NotifyISMPartitionInstanceMovementStarted(InstanceId)
```

<a id="sym-1370918"></a>

## FISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementOngoing

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 193 · function

```
void FISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementOngoing() const
```

Возвращает результат InstanceManager->NotifyISMPartitionInstanceMovementOngoing с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает InstanceManager->NotifyISMPartitionInstanceMovementOngoing(InstanceId)
```

<a id="sym-1370919"></a>

## FISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementEnded

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 194 · function

```
void FISMPartitionInstanceManager::NotifyISMPartitionInstanceMovementEnded() const
```

Возвращает результат InstanceManager->NotifyISMPartitionInstanceMovementEnded с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает InstanceManager->NotifyISMPartitionInstanceMovementEnded(InstanceId)
```

<a id="sym-1370920"></a>

## FISMPartitionInstanceManager::NotifyISMPartitionInstanceSelectionChanged

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 195 · function

```
void FISMPartitionInstanceManager::NotifyISMPartitionInstanceSelectionChanged(const bool bIsSelected) const
```

Возвращает результат InstanceManager->NotifyISMPartitionInstanceSelectionChanged с аргументами InstanceId, bIsSelected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает InstanceManager->NotifyISMPartitionInstanceSelectionChanged(InstanceId, bIsSelected)
```

<a id="sym-1370921"></a>

## FISMPartitionInstanceManager::CanDeleteISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 196 · function

```
bool FISMPartitionInstanceManager::CanDeleteISMPartitionInstance() const
```

Возвращает результат InstanceManager->CanDeleteISMPartitionInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает InstanceManager->CanDeleteISMPartitionInstance(InstanceId)
```

<a id="sym-1370922"></a>

## FISMPartitionInstanceManager::DeleteISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 197 · function

```
bool FISMPartitionInstanceManager::DeleteISMPartitionInstance() const
```

AST · строки 197–197

```
197 Возвращает InstanceManager->DeleteISMPartitionInstances(MakeArrayView(&InstanceId, 1))
```

<a id="sym-1370923"></a>

## FISMPartitionInstanceManager::CanDuplicateISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 198 · function

```
bool FISMPartitionInstanceManager::CanDuplicateISMPartitionInstance() const
```

Возвращает результат InstanceManager->CanDuplicateISMPartitionInstance с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает InstanceManager->CanDuplicateISMPartitionInstance(InstanceId)
```

<a id="sym-1370924"></a>

## FISMPartitionInstanceManager::DuplicateISMPartitionInstance

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 199 · function

```
bool FISMPartitionInstanceManager::DuplicateISMPartitionInstance(FISMClientInstanceId & OutNewInstanceId) const
```

AST · строки 199–208

```
201 Объявляет — TArray<FISMClientInstanceId> NewInstanceIds;
202 Если (InstanceManager->DuplicateISMPartitionInstances(MakeArrayView(&InstanceId, 1), NewInstanceIds))
204   Записывает в OutNewInstanceId значение NewInstanceIds[0]
205   Возвращает true
207 Возвращает false
```

<a id="sym-1370925"></a>

## FISMClientInstanceManagerData::Serialize

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 221 · function

```
bool FISMClientInstanceManagerData::Serialize(FArchive & Ar)
```

AST · строки 221–226

```
223 Вызывает SerializePtr(Ar, Manager)
224 Вызывает SerializePtr(Ar, ManagerProvider)
225 Возвращает true
```

<a id="sym-1370926"></a>

## FISMClientInstanceManagerData::SetInstanceManager

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 228 · function

```
void FISMClientInstanceManagerData::SetInstanceManager(IISMPartitionInstanceManager * InManager)
```

AST · строки 228–232

```
230 Записывает в Manager значение InManager
231 Записывает в ManagerProvider значение nullptr
```

<a id="sym-1370927"></a>

## FISMClientInstanceManagerData::SetInstanceManagerProvider

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 234 · function

```
void FISMClientInstanceManagerData::SetInstanceManagerProvider(IISMPartitionInstanceManagerProvider * InManagerProvider)
```

AST · строки 234–238

```
236 Записывает в Manager значение nullptr
237 Записывает в ManagerProvider значение InManagerProvider
```

<a id="sym-1370928"></a>

## FISMClientInstanceManagerData::ResolveInstanceManager

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 240 · function

```
IISMPartitionInstanceManager * FISMClientInstanceManagerData::ResolveInstanceManager(const FISMClientHandle & ClientHandle) const
```

AST · строки 240–245

```
242 Возвращает ManagerProvider ? ManagerProvider->GetISMPartitionInstanceManager(ClientHandle) : Manager
```

<a id="sym-1370929"></a>

## FISMClientInstanceManagerData::SerializePtr

Source/Runtime/Engine/Public/ISMPartition/ISMPartitionInstanceManager.h, строка 249 · function

```
void FISMClientInstanceManagerData::SerializePtr(FArchive & Ar,T * & Ptr)
```

AST · строки 249–307

```
251 Операция — enum class ERefType : uint8 { Null, Object, Raw, }
258 Если (Ar.IsSaving())
260   Если (UObject* Obj = Cast<UObject>(Ptr))
262     Объявляет — ERefType RefType = ERefType::Object;
263     Операция — Ar << RefType
265     Операция — Ar << Obj
267   Иначе
267     Если (Ptr && !Ar.IsPersistent())
269       Объявляет — ERefType RefType = ERefType::Raw;
270       Операция — Ar << RefType
272       Объявляет — uint64 PtrInt = (uint64)Ptr;
273       Операция — Ar << PtrInt
275     Иначе
277       Объявляет — ERefType RefType = ERefType::Null;
278       Операция — Ar << RefType
281 Иначе
281   Если (Ar.IsLoading())
283     Объявляет — ERefType RefType;
284     Операция — Ar << RefType
286     Выбор ветви — switch (RefType)
288       Ветка ERefType::Object
290         Объявляет — UObject* Obj = nullptr;
291         Операция — Ar << Obj
292         Записывает в Ptr значение Cast<T>(Obj)
294         Выходит из ближайшего цикла или switch — break;
295       Ветка ERefType::Raw
297         Объявляет — uint64 PtrInt = 0;
298         Операция — Ar << PtrInt
299         Записывает в Ptr значение (T*)PtrInt
301         Выходит из ближайшего цикла или switch — break;
302       Ветка default
303         Записывает в Ptr значение nullptr
304         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1370930"></a>

## FProceduralISMComponentDescriptor::FProceduralISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 28 · prototype

```
FProceduralISMComponentDescriptor::FProceduralISMComponentDescriptor()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329133)

<a id="sym-1370931"></a>

## FProceduralISMComponentDescriptor::~FProceduralISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 32 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FProceduralISMComponentDescriptor::~FProceduralISMComponentDescriptor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370932"></a>

## FProceduralISMComponentDescriptor::FProceduralISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 33 · prototype

```
FProceduralISMComponentDescriptor::FProceduralISMComponentDescriptor(const FProceduralISMComponentDescriptor &)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370933"></a>

## FProceduralISMComponentDescriptor::FProceduralISMComponentDescriptor

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 34 · prototype

```
FProceduralISMComponentDescriptor::FProceduralISMComponentDescriptor(FProceduralISMComponentDescriptor &&)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370934"></a>

## FProceduralISMComponentDescriptor::operator =

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 35 · prototype

```
FProceduralISMComponentDescriptor & FProceduralISMComponentDescriptor::operator =(const FProceduralISMComponentDescriptor &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1370935"></a>

## FProceduralISMComponentDescriptor::operator =

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 36 · prototype

```
FProceduralISMComponentDescriptor & FProceduralISMComponentDescriptor::operator =(FProceduralISMComponentDescriptor &&)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1370936"></a>

## FProceduralISMComponentDescriptor::operator =

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 39 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FProceduralISMComponentDescriptor & FProceduralISMComponentDescriptor::operator =(const FSoftISMComponentDescriptor & Other)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329134)

<a id="sym-1370937"></a>

## FProceduralISMComponentDescriptor::ComputeHash

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 41 · prototype

```
uint32 FProceduralISMComponentDescriptor::ComputeHash() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329137)

<a id="sym-1370938"></a>

## FProceduralISMComponentDescriptor::operator !=

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 43 · prototype

```
bool FProceduralISMComponentDescriptor::operator !=(const FProceduralISMComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329138)

<a id="sym-1370939"></a>

## FProceduralISMComponentDescriptor::operator ==

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 44 · prototype

```
bool FProceduralISMComponentDescriptor::operator ==(const FProceduralISMComponentDescriptor & Other) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329139)

<a id="sym-1370940"></a>

## GetTypeHash

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 46 · function

```
uint32 GetTypeHash(const FProceduralISMComponentDescriptor & Key)
```

Возвращает результат Key.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Key.GetTypeHash()
```

<a id="sym-1370941"></a>

## FProceduralISMComponentDescriptor::GetTypeHash

Source/Runtime/Engine/Public/ISMPartition/ProceduralISMComponentDescriptor.h, строка 51 · function

```
uint32 FProceduralISMComponentDescriptor::GetTypeHash() const
```

AST · строки 51–58

```
53 Если (Hash == 0)
55   Вызывает ComputeHash()
57 Возвращает Hash
```

<a id="sym-1370942"></a>

## IStereoLayers::FShapeWrapper::FShapeWrapper

Source/Runtime/Engine/Public/IStereoLayers.h, строка 24 · function

```
IStereoLayers::FShapeWrapper::FShapeWrapper(IStereoLayerShape * InWrapped)
```

AST · строки 24–26

```
25 Инициализирует — : Wrapped(InWrapped)
26 Пустое тело функции.
```

<a id="sym-1370943"></a>

## IStereoLayers::FShapeWrapper::FShapeWrapper

Source/Runtime/Engine/Public/IStereoLayers.h, строка 28 · function

```
IStereoLayers::FShapeWrapper::FShapeWrapper(const FShapeWrapper & In)
```

AST · строки 28–30

```
28 Инициализирует — : Wrapped(In.IsValid()?In.Wrapped->Clone():nullptr)
30 Пустое тело функции.
```

<a id="sym-1370944"></a>

## IStereoLayers::FShapeWrapper::FShapeWrapper

Source/Runtime/Engine/Public/IStereoLayers.h, строка 32 · function

```
IStereoLayers::FShapeWrapper::FShapeWrapper(FShapeWrapper && In)
```

AST · строки 32–35

```
34 Записывает в Wrapped значение MoveTemp(In.Wrapped)
```

<a id="sym-1370945"></a>

## IStereoLayers::FShapeWrapper::operator =

Source/Runtime/Engine/Public/IStereoLayers.h, строка 37 · function

```
FShapeWrapper & IStereoLayers::FShapeWrapper::operator =(IStereoLayerShape * InWrapped)
```

Границы Ctags · строки 37–41

```
39 Записывает в Wrapped значение TUniquePtr<IStereoLayerShape>(InWrapped)
40 Возвращает *this
```

<a id="sym-1370946"></a>

## IStereoLayers::FShapeWrapper::operator =

Source/Runtime/Engine/Public/IStereoLayers.h, строка 43 · function

```
FShapeWrapper & IStereoLayers::FShapeWrapper::operator =(const FShapeWrapper & In)
```

Границы Ctags · строки 43–46

```
45 Возвращает operator=(In.IsValid() ? In.Wrapped->Clone() : nullptr)
```

<a id="sym-1370947"></a>

## IStereoLayers::FShapeWrapper::operator =

Source/Runtime/Engine/Public/IStereoLayers.h, строка 48 · function

```
FShapeWrapper & IStereoLayers::FShapeWrapper::operator =(FShapeWrapper && In)
```

Границы Ctags · строки 48–52

```
50 Записывает в Wrapped значение MoveTemp(In.Wrapped)
51 Возвращает *this
```

<a id="sym-1370948"></a>

## IStereoLayers::FShapeWrapper::IsValid

Source/Runtime/Engine/Public/IStereoLayers.h, строка 54 · function

```
bool IStereoLayers::FShapeWrapper::IsValid() const
```

Возвращает результат Wrapped.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает Wrapped.IsValid()
```

<a id="sym-1370949"></a>

## IStereoLayers::FLayerDesc::FLayerDesc

Source/Runtime/Engine/Public/IStereoLayers.h, строка 92 · function

```
IStereoLayers::FLayerDesc::FLayerDesc()
```

AST · строки 92–95

```
93 Инициализирует — : Shape(new FQuadLayer())
94 Пустое тело функции.
```

<a id="sym-1370950"></a>

## IStereoLayers::FLayerDesc::FLayerDesc

Source/Runtime/Engine/Public/IStereoLayers.h, строка 97 · function

```
IStereoLayers::FLayerDesc::FLayerDesc(const IStereoLayerShape & InShape)
```

AST · строки 97–100

```
98 Инициализирует — : Shape(InShape.Clone())
99 Пустое тело функции.
```

<a id="sym-1370951"></a>

## IStereoLayers::FLayerDesc::FLayerDesc

Source/Runtime/Engine/Public/IStereoLayers.h, строка 102 · prototype

```
IStereoLayers::FLayerDesc::FLayerDesc(const FLayerDesc &)
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370952"></a>

## IStereoLayers::FLayerDesc::FLayerDesc

Source/Runtime/Engine/Public/IStereoLayers.h, строка 103 · prototype

```
IStereoLayers::FLayerDesc::FLayerDesc(FLayerDesc &&)
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370953"></a>

## IStereoLayers::FLayerDesc::operator =

Source/Runtime/Engine/Public/IStereoLayers.h, строка 104 · prototype

```
FLayerDesc & IStereoLayers::FLayerDesc::operator =(const FLayerDesc &)
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1370954"></a>

## IStereoLayers::FLayerDesc::operator =

Source/Runtime/Engine/Public/IStereoLayers.h, строка 105 · prototype

```
FLayerDesc & IStereoLayers::FLayerDesc::operator =(FLayerDesc &&)
```

Явное объявление · строки 105–105

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1370955"></a>

## IStereoLayers::FLayerDesc::HasValidTexture

Source/Runtime/Engine/Public/IStereoLayers.h, строка 107 · function

```
bool IStereoLayers::FLayerDesc::HasValidTexture() const
```

AST · строки 107–107

```
107 Возвращает (TextureObj.IsValid() && TextureObj->GetResource() != nullptr)
```

<a id="sym-1370956"></a>

## IStereoLayers::FLayerDesc::IsVisible

Source/Runtime/Engine/Public/IStereoLayers.h, строка 108 · function

```
bool IStereoLayers::FLayerDesc::IsVisible() const
```

AST · строки 108–108

```
108 Возвращает !(Flags & LAYER_FLAG_HIDDEN) && HasValidTexture()
```

<a id="sym-1370957"></a>

## IStereoLayers::FLayerDesc::HasShape

Source/Runtime/Engine/Public/IStereoLayers.h, строка 130 · function

```
bool IStereoLayers::FLayerDesc::HasShape() const
```

AST · строки 130–130

```
130 Возвращает ensure(Shape.IsValid()) && Shape.Wrapped->GetShapeName() == T::ShapeName
```

<a id="sym-1370958"></a>

## IStereoLayers::FLayerDesc::GetShape

Source/Runtime/Engine/Public/IStereoLayers.h, строка 133 · function

```
T & IStereoLayers::FLayerDesc::GetShape()
```

Границы Ctags · строки 133–133

```
133 Вызывает check(HasShape<T>())
133 Возвращает *static_cast<T*>(Shape.Wrapped.Get())
```

<a id="sym-1370959"></a>

## IStereoLayers::FLayerDesc::GetShape

Source/Runtime/Engine/Public/IStereoLayers.h, строка 134 · function

```
const T & IStereoLayers::FLayerDesc::GetShape() const
```

Границы Ctags · строки 134–134

```
134 Вызывает check(HasShape<T>())
134 Возвращает *static_cast<const T*>(Shape.Wrapped.Get())
```

<a id="sym-1370960"></a>

## IStereoLayers::FLayerDesc::SetShape

Source/Runtime/Engine/Public/IStereoLayers.h, строка 135 · function

```
void IStereoLayers::FLayerDesc::SetShape(InArgTypes &&...Args)
```

AST · строки 135–135

```
135 Записывает в Shape значение FShapeWrapper(new T(Forward<InArgTypes>(Args)...))
```

<a id="sym-1370961"></a>

## IStereoLayers::~IStereoLayers

Source/Runtime/Engine/Public/IStereoLayers.h, строка 155 · prototype

```
IStereoLayers::~IStereoLayers()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370962"></a>

## IStereoLayers::CreateLayer

Source/Runtime/Engine/Public/IStereoLayers.h, строка 163 · prototype

```
uint32 IStereoLayers::CreateLayer(const FLayerDesc & InLayerDesc)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370963"></a>

## IStereoLayers::DestroyLayer

Source/Runtime/Engine/Public/IStereoLayers.h, строка 170 · prototype

```
void IStereoLayers::DestroyLayer(uint32 LayerId)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370964"></a>

## IStereoLayers::PushLayerState

Source/Runtime/Engine/Public/IStereoLayers.h, строка 190 · function

```
void IStereoLayers::PushLayerState(bool bPreserve=false)
```

Границы Ctags · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1370965"></a>

## IStereoLayers::PopLayerState

Source/Runtime/Engine/Public/IStereoLayers.h, строка 197 · function

```
void IStereoLayers::PopLayerState()
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1370966"></a>

## IStereoLayers::SupportsLayerState

Source/Runtime/Engine/Public/IStereoLayers.h, строка 202 · function

```
bool IStereoLayers::SupportsLayerState()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 202–202

```
202 Возвращает false
```

<a id="sym-1370967"></a>

## IStereoLayers::HideBackgroundLayer

Source/Runtime/Engine/Public/IStereoLayers.h, строка 211 · function

```
void IStereoLayers::HideBackgroundLayer()
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1370968"></a>

## IStereoLayers::ShowBackgroundLayer

Source/Runtime/Engine/Public/IStereoLayers.h, строка 217 · function

```
void IStereoLayers::ShowBackgroundLayer()
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1370969"></a>

## IStereoLayers::IsBackgroundLayerVisible

Source/Runtime/Engine/Public/IStereoLayers.h, строка 223 · function

```
bool IStereoLayers::IsBackgroundLayerVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 223–223

```
223 Возвращает true
```

<a id="sym-1370970"></a>

## IStereoLayers::SetLayerDesc

Source/Runtime/Engine/Public/IStereoLayers.h, строка 231 · prototype

```
void IStereoLayers::SetLayerDesc(uint32 LayerId,const FLayerDesc & InLayerDesc)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370971"></a>

## IStereoLayers::GetLayerDesc

Source/Runtime/Engine/Public/IStereoLayers.h, строка 240 · prototype

```
bool IStereoLayers::GetLayerDesc(uint32 LayerId,FLayerDesc & OutLayerDesc)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370972"></a>

## IStereoLayers::FindLayerDesc

Source/Runtime/Engine/Public/IStereoLayers.h, строка 250 · function

```
const FLayerDesc * IStereoLayers::FindLayerDesc(uint32 LayerId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 250–253

```
252 Возвращает nullptr
```

<a id="sym-1370973"></a>

## IStereoLayers::MarkTextureForUpdate

Source/Runtime/Engine/Public/IStereoLayers.h, строка 260 · prototype

```
void IStereoLayers::MarkTextureForUpdate(uint32 LayerId)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370974"></a>

## IStereoLayers::UpdateSplashScreen

Source/Runtime/Engine/Public/IStereoLayers.h, строка 266 · function

```
void IStereoLayers::UpdateSplashScreen()
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1370975"></a>

## IStereoLayers::GetDebugLayerTextures_RenderThread

Source/Runtime/Engine/Public/IStereoLayers.h, строка 273 · function

```
TArray<FTextureRHIRef,TInlineAllocator<2>> IStereoLayers::GetDebugLayerTextures_RenderThread()
```

AST · строки 273–273

```
273 Возвращает {}
```

<a id="sym-1370976"></a>

## IStereoLayers::GetDebugCanvasLayerDesc

Source/Runtime/Engine/Public/IStereoLayers.h, строка 277 · prototype

```
FLayerDesc IStereoLayers::GetDebugCanvasLayerDesc(class UTextureRenderTarget2D * Texture)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329140)

<a id="sym-1370977"></a>

## IStereoLayersFlagsSupplier::GetModularFeatureName

Source/Runtime/Engine/Public/IStereoLayersFlagsSupplier.h, строка 11 · function

```
FName IStereoLayersFlagsSupplier::GetModularFeatureName()
```

AST · строки 11–15

```
13 Объявляет — static FName FeatureName = FName("StereoLayersFlagsSupplier");
14 Возвращает FeatureName
```

<a id="sym-1370978"></a>

## IStereoLayersFlagsSupplier::EnumerateFlags

Source/Runtime/Engine/Public/IStereoLayersFlagsSupplier.h, строка 30 · prototype

```
void IStereoLayersFlagsSupplier::EnumerateFlags(TSet<FName> & OutFlags)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370979"></a>

## ISubmixBufferListener::~ISubmixBufferListener

Source/Runtime/Engine/Public/ISubmixBufferListener.h, строка 15 · prototype

```
ISubmixBufferListener::~ISubmixBufferListener()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1370980"></a>

## ISubmixBufferListener::OnNewSubmixBuffer

Source/Runtime/Engine/Public/ISubmixBufferListener.h, строка 26 · prototype

```
void ISubmixBufferListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1370981"></a>

## ISubmixBufferListener::IsRenderingAudio

Source/Runtime/Engine/Public/ISubmixBufferListener.h, строка 36 · function

```
bool ISubmixBufferListener::IsRenderingAudio() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-1370982"></a>

## ISubmixBufferListener::GetListenerName

Source/Runtime/Engine/Public/ISubmixBufferListener.h, строка 41 · function

```
const FString & ISubmixBufferListener::GetListenerName() const
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FString UnsetName = "Unset";
44 Возвращает UnsetName
```

<a id="sym-1370983"></a>

## IViewportSelectableObject::IsSelectable

Source/Runtime/Engine/Public/IViewportSelectableObject.h, строка 25 · function

```
bool IViewportSelectableObject::IsSelectable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1370984"></a>

## FCreateTexture2DParameters::FCreateTexture2DParameters

Source/Runtime/Engine/Public/ImageUtils.h, строка 67 · function

```
FCreateTexture2DParameters::FCreateTexture2DParameters()
```

AST · строки 67–76

```
68 Инициализирует — : bUseAlpha(false), CompressionSettings(TC_Default), bDeferCompression(false), bSRGB(true), bVirtualTexture(false), MipGenSettings(TMGS_FromTextureGroup), TextureGroup(TEXTUREGROUP_MAX)
75 Пустое тело функции.
```

<a id="sym-1370985"></a>

## FImageUtils::LoadImage

Source/Runtime/Engine/Public/ImageUtils.h, строка 97 · prototype

```
bool FImageUtils::LoadImage(const TCHAR * Filename,FImage & OutImage)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329145)

Комментарий исходника

```
Load an image of any type supported by the ImageWrapper module

@param Filename				File name to load
@param OutImage				Filled with the loaded image, allocated as needed
```

<a id="sym-1370986"></a>

## FImageUtils::SaveImageByExtension

Source/Runtime/Engine/Public/ImageUtils.h, строка 109 · prototype

```
bool FImageUtils::SaveImageByExtension(const TCHAR * Filename,const FImageView & InImage,int32 Quality=0)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329146)

Комментарий исходника

```
Save an image.  Extension of Filename will be used for output image file format.
FImageView can be made from any surface pointer.

@param Filename				File name to save to, with extension to identify format
@param InImage				Image to save
@param Quality				Mainly for JPEG, but special values have some meaning for other formats

If Filename has no extension, an appropriate one is automatically generated based on image format.
```

<a id="sym-1370987"></a>

## FImageUtils::SaveImageAutoFormat

Source/Runtime/Engine/Public/ImageUtils.h, строка 120 · prototype

```
bool FImageUtils::SaveImageAutoFormat(const TCHAR * Filename,const FImageView & InImage,int32 Quality=0)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329144)

Комментарий исходника

```
Save an image.  Output format will be chosen automatically based on the Image pixel format
eg. EXR for float, PNG for BGRA8
extension will be added to file name

@param Filename				File name to save to, auto extension will be added
@param InImage				Image to save
@param Quality				Mainly for JPEG, but special values have some meaning for other formats
```

<a id="sym-1370988"></a>

## FImageUtils::CompressImage

Source/Runtime/Engine/Public/ImageUtils.h, строка 133 · prototype

```
bool FImageUtils::CompressImage(TArray64<uint8> & OutData,const TCHAR * ToFormatExtension,const FImageView & InImage,int32 Quality=0)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329148)

Комментарий исходника

```
"Compress" an image to a file format.  Here "Compress" really means put an image into file format binary.
Extension is used to identify file format, eg. png/jpeg/etc.
FImageView can be made from any surface pointer.

@param OutData				Filled with file format Image data
@param ToFormatExtension		can be a full name like "xxx.png" or just the extension like "png"
							ToFormatExtension == null is okay & means use default output format
@param InImage				Image to save
@param Quality				Mainly for JPEG, but special values have some meaning for other formats
```

<a id="sym-1370989"></a>

## FImageUtils::DecompressImage

Source/Runtime/Engine/Public/ImageUtils.h, строка 142 · prototype

```
bool FImageUtils::DecompressImage(const void * InCompressedData,int64 InCompressedSize,FImage & OutImage)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329147)

Комментарий исходника

```
"Decompress" an image to a file format.  Here "Compress" really means put an image into file format binary.

@param InCompressedData		File formatted image bits to unpack
@param InCompressedSize		Size of InCompressedData
@param OutImage				Filled with the decompressed image and allocated as needed
```

<a id="sym-1370990"></a>

## FImageUtils::ExportTextureSourceToDDS

Source/Runtime/Engine/Public/ImageUtils.h, строка 154 · prototype

```
bool FImageUtils::ExportTextureSourceToDDS(TArray64<uint8> & OutData,UTexture * Texture,int BlockIndex=0,int LayerIndex=0)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329149)

Комментарий исходника

```
Export Texture (2D,Array,Cube,CubeArray,Volume) to DDS
 reads from texture source, not platform data

@param OutData    Filled with DDS file format
@param Texture    Texture (2D,Array,Cube,CubeArray,Volume) to export
@param BlockIndex Block to export (optional)
@param LayerIndex Layer to export (optional)
```

<a id="sym-1370991"></a>

## FImageUtils::ExportRenderTargetToDDS

Source/Runtime/Engine/Public/ImageUtils.h, строка 164 · prototype

```
bool FImageUtils::ExportRenderTargetToDDS(TArray64<uint8> & OutData,UTextureRenderTarget * TexRT)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329150)

Комментарий исходника

```
Export Texture RenderTarget (2D,Array,Cube,CubeArray,Volume) to DDS
 reads from texture rendertarget RHI texture

@param OutData    Filled with DDS file format
@param TexRT    Texture RenderTarget (2D,Array,Cube,CubeArray,Volume) to export
```

<a id="sym-1370992"></a>

## FImageUtils::GetTexture2DSourceImage

Source/Runtime/Engine/Public/ImageUtils.h, строка 172 · prototype

```
bool FImageUtils::GetTexture2DSourceImage(UTexture2D * Texture,FImage & OutImage)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329178)

Комментарий исходника

```
if Texture source is available, get it as an FImage

@param Texture		Texture to get gets from
@param OutImage		Filled with the image copy and allocated as needed
```

<a id="sym-1370993"></a>

## FImageUtils::ImageResize

Source/Runtime/Engine/Public/ImageUtils.h, строка 192 · prototype

```
void FImageUtils::ImageResize(int32 SrcWidth,int32 SrcHeight,const TArray<FColor> & SrcData,int32 DstWidth,int32 DstHeight,TArray<FColor> & DstData,bool bResizeSRGBinLinearSpace,bool bForceOpaqueOutput=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329154)

Комментарий исходника

```
Resizes the given image using FImageCore::ResizeImage.
Destination array will be emptied and resized.

prefer FImageCore::ResizeImage instead.
prefer using FImage or FImageView not FColor arrays.

@param SrcWidth				Source image width.
@param SrcHeight				Source image height.
@param SrcData				Source image data.
@param DstWidth				Destination image width.
@param DstHeight				Destination image height.
@param DstData				Destination image data. (will be resized)
@param bResizeSRGBinLinearSpace			Convert sRGB to linear for gamma-correct resize.  Should be true if the Src is SRGB diffuse color; should be false for masks and normal maps.
@param bForceOpaqueOutput	Always output 255 for the alpha channel.  BEWARE defaults to true so alpha is killed by default.

BEWARE: the FColor variant of this function fills with opaque alpha by default.  The FLinearColor variant does not
```

<a id="sym-1370994"></a>

## FImageUtils::ImageResize

Source/Runtime/Engine/Public/ImageUtils.h, строка 212 · prototype

```
void FImageUtils::ImageResize(int32 SrcWidth,int32 SrcHeight,const TArrayView<const FColor> & SrcData,int32 DstWidth,int32 DstHeight,const TArrayView<FColor> & DstData,bool bResizeSRGBinLinearSpace,bool bForceOpaqueOutput=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329155)

Комментарий исходника

```
Resizes the given image using FImageCore::ResizeImage.
Accepts TArrayViews but requires that DstData be pre-sized appropriately

prefer FImageCore::ResizeImage instead.
prefer using FImage or FImageView not FColor arrays.

@param SrcWidth				Source image width.
@param SrcHeight				Source image height.
@param SrcData				Source image data.
@param DstWidth				Destination image width.
@param DstHeight				Destination image height.
@param DstData				Destination image data. (must already be sized to DstWidth*DstHeight)
@param bResizeSRGBinLinearSpace			Convert sRGB to linear for gamma-correct resize.  Should be true if the Src is SRGB diffuse color; should be false for masks and normal maps.
@param bForceOpaqueOutput	Always output 255 for the alpha channel.  BEWARE defaults to true so alpha is killed by default.

BEWARE: the FColor variant of this function fills with opaque alpha by default.  The FLinearColor variant does not
```

<a id="sym-1370995"></a>

## FImageUtils::ImageResize

Source/Runtime/Engine/Public/ImageUtils.h, строка 230 · prototype

```
void FImageUtils::ImageResize(int32 SrcWidth,int32 SrcHeight,const TArray64<FLinearColor> & SrcData,int32 DstWidth,int32 DstHeight,TArray64<FLinearColor> & DstData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329156)

Комментарий исходника

```
Resizes the given image using FImageCore::ResizeImage.
Destination array will be emptied and resized.

prefer FImageCore::ResizeImage instead.
prefer using FImage or FImageView not FColor arrays.

@param SrcWidth	Source image width.
@param SrcHeight	Source image height.
@param SrcData	Source image data.
@param DstWidth	Destination image width.
@param DstHeight Destination image height.
@param DstData	Destination image data. (will be resized)

BEWARE: the FColor variant of this function fills with opaque alpha by default.  The FLinearColor variant does not
```

<a id="sym-1370996"></a>

## FImageUtils::ImageResize

Source/Runtime/Engine/Public/ImageUtils.h, строка 248 · prototype

```
void FImageUtils::ImageResize(int32 SrcWidth,int32 SrcHeight,const TArrayView64<const FLinearColor> & SrcData,int32 DstWidth,int32 DstHeight,const TArrayView64<FLinearColor> & DstData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329157)

Комментарий исходника

```
Resizes the given image using FImageCore::ResizeImage.
Accepts TArrayViews but requires that DstData be pre-sized appropriately

prefer FImageCore::ResizeImage instead.
prefer using FImage or FImageView not FColor arrays.

@param SrcWidth	Source image width.
@param SrcHeight	Source image height.
@param SrcData	Source image data.
@param DstWidth	Destination image width.
@param DstHeight Destination image height.
@param DstData	Destination image data. (must already be sized to DstWidth*DstHeight)

BEWARE: the FColor variant of this function fills with opaque alpha by default.  The FLinearColor variant does not
```

<a id="sym-1370997"></a>

## FImageUtils::CreateTexture2D

Source/Runtime/Engine/Public/ImageUtils.h, строка 268 · prototype

```
UTexture2D * FImageUtils::CreateTexture2D(int32 SrcWidth,int32 SrcHeight,const TArray<FColor> & SrcData,UObject * Outer,const FString & Name,const EObjectFlags & Flags,const FCreateTexture2DParameters & InParams)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329158)

Комментарий исходника

```
Creates a 2D texture from a array of raw color data.

@param SrcWidth		Source image width.
@param SrcHeight		Source image height.
@param SrcData		Source image data.
@param Outer			Outer for the texture object.
@param Name			Name for the texture object.
@param Flags			Object flags for the texture object.
@param InParams		Params about how to set up the texture.
@return				Returns a pointer to the constructed 2D texture object.

this fills a TextureSource , and will then Build a Platform texture from that
can be used WITH_EDITOR only
contrast to CreateTexture2DFromImage

Prefer the more modern CreateTexture from FImage.
```

<a id="sym-1370998"></a>

## FImageUtils::CreateTexture

Source/Runtime/Engine/Public/ImageUtils.h, строка 281 · prototype

```
UTexture * FImageUtils::CreateTexture(ETextureClass TextureClass,const FImageView & Image,UObject * Outer,const FString & Name,EObjectFlags Flags=RF_NoFlags,bool DoPostEditChange=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329159)

Комментарий исходника

```
Creates a texture of any type from an Image
This is the modern preferred way to create a texture.

If you need to change the default settings, then use DoPostEditChange = false, and call PostEditChange() yourself after setting all properties.
Typically you may want to set LODGroup and CompressionSettings.

this fills the TextureSource , and will then Build a Platform texture from that
can be used WITH_EDITOR only
```

<a id="sym-1370999"></a>

## FImageUtils::CreateTexture2DFromImage

Source/Runtime/Engine/Public/ImageUtils.h, строка 292 · prototype

```
UTexture2D * FImageUtils::CreateTexture2DFromImage(const FImageView & Image)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329181)

Комментарий исходника

```
Creates a 2D texture from an FImage

@param Image			Image that will be copied into a Texture
@return				Returns a pointer to the constructed 2D texture object.

NOTE: this makes a Transient texture with the Image in the PlatformData
this is different than making a Texture via TextureSource.Init(Image)
```

<a id="sym-1371000"></a>

## FImageUtils::CropAndScaleImage

Source/Runtime/Engine/Public/ImageUtils.h, строка 305 · prototype

```
void FImageUtils::CropAndScaleImage(int32 SrcWidth,int32 SrcHeight,int32 DesiredWidth,int32 DesiredHeight,const TArray<FColor> & SrcData,TArray<FColor> & DstData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329160)

Комментарий исходника

```
Crops, and scales an image from a raw image array.

@param SrcWidth			Source image width.
@param SrcHeight			Source image height.
@param DesiredWidth		Desired Width.
@param DesiredHeight		Desired Height.
@param SrcData			Raw image array.
@param DstData			compressed image array.
```

