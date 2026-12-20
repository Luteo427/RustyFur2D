# Записи 1123001–1124000

[По модулям](README.md) · [Предыдущий том](symbols-1123.md) · [Следующий том](symbols-1125.md)

<a id="sym-1123001"></a>

## UE::Cook::FPackageRemoteResult::GetExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 84 · prototype

```
TConstArrayView<FName> UE::Cook::FPackageRemoteResult::GetExternalActorDependencies() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123027)

<a id="sym-1123002"></a>

## UE::Cook::FPackageRemoteResult::GetUserRefCount

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 90 · prototype

```
int32 & UE::Cook::FPackageRemoteResult::GetUserRefCount()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123028)

Комментарий исходника

```
A non-atomic RefCount that can be used for storage of a refcount by the user (e.g. CookWorkerClient)
If used from multiple threads, the user must access it only within the user's external critical section.
```

<a id="sym-1123003"></a>

## UE::Cook::FPackageRemoteResult::FAsyncMessage::FAsyncMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 96 · prototype

```
UE::Cook::FPackageRemoteResult::FAsyncMessage::FAsyncMessage()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1123004"></a>

## UE::Cook::FPackageRemoteResult::FAsyncMessage::FAsyncMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 97 · prototype

```
UE::Cook::FPackageRemoteResult::FAsyncMessage::FAsyncMessage(FAsyncMessage &&)
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1123005"></a>

## UE::Cook::FPackageRemoteResult::FAsyncMessage::FAsyncMessage

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 98 · prototype

```
UE::Cook::FPackageRemoteResult::FAsyncMessage::FAsyncMessage(const FAsyncMessage &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1123006"></a>

## UE::Cook::FPackageRemoteResult::FinalizeAsyncMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 120 · prototype

```
void UE::Cook::FPackageRemoteResult::FinalizeAsyncMessages()
```

[Разбор связанной реализации](symbols-1123.md#sym-1122966)

Комментарий исходника

```
If any async messages have been stored, subscribe to their Futures to pull their resultant messages
and trigger this struct's ComplectionFuture when they are all done.
```

<a id="sym-1123007"></a>

## UE::Cook::FPackageResultsMessage::Write

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 149 · prototype

```
void UE::Cook::FPackageResultsMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1123.md#sym-1122969)

<a id="sym-1123008"></a>

## UE::Cook::FPackageResultsMessage::TryRead

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 150 · prototype

```
bool UE::Cook::FPackageResultsMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122971)

<a id="sym-1123009"></a>

## UE::Cook::FPackageResultsMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 151 · prototype

```
FGuid UE::Cook::FPackageResultsMessage::GetMessageType() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123029)

<a id="sym-1123010"></a>

## UE::Cook::FPackageResultsMessage::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 152 · function

```
const TCHAR * UE::Cook::FPackageResultsMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "PackageResultsMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает TEXT("PackageResultsMessage")
```

<a id="sym-1123011"></a>

## UE::Cook::FPackageResultsMessage::WriteMessagesArray

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 163 · prototype

```
void UE::Cook::FPackageResultsMessage::WriteMessagesArray(FCbWriter & Writer,TConstArrayView<UE::CompactBinaryTCP::FMarshalledMessage> InMessages)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122970)

<a id="sym-1123012"></a>

## UE::Cook::FPackageResultsMessage::TryReadMessagesArray

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 165 · prototype

```
bool UE::Cook::FPackageResultsMessage::TryReadMessagesArray(FCbObjectView ObjectWithMessageField,TArray<UE::CompactBinaryTCP::FMarshalledMessage> & InMessages)
```

[Разбор связанной реализации](symbols-1123.md#sym-1122972)

<a id="sym-1123013"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::GetPlatform

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 174 · function

```
const ITargetPlatform * UE::Cook::FPackageRemoteResult::FPlatformResult::GetPlatform() const
```

Границы Ctags · строки 174–177

```
176 Возвращает Platform
```

<a id="sym-1123014"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::SetPlatform

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 179 · function

```
void UE::Cook::FPackageRemoteResult::FPlatformResult::SetPlatform(const ITargetPlatform * InPlatform)
```

Выполняет присваивание Platform из InPlatform. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 179–182

```
181 Записывает в Platform значение InPlatform
```

<a id="sym-1123015"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::GetMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 185 · function

```
TConstArrayView<UE::CompactBinaryTCP::FMarshalledMessage> UE::Cook::FPackageRemoteResult::FPlatformResult::GetMessages() const
```

Границы Ctags · строки 185–188

```
187 Возвращает Messages
```

<a id="sym-1123016"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::WasCommitted

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 190 · function

```
bool UE::Cook::FPackageRemoteResult::FPlatformResult::WasCommitted() const
```

Границы Ctags · строки 190–193

```
192 Возвращает bWasCommitted
```

<a id="sym-1123017"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::SetWasCommitted

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 195 · function

```
void UE::Cook::FPackageRemoteResult::FPlatformResult::SetWasCommitted(bool bValue)
```

Выполняет присваивание bWasCommitted из bValue. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 195–198

```
197 Записывает в bWasCommitted значение bValue
```

<a id="sym-1123018"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::GetCookResults

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 200 · function

```
ECookResult UE::Cook::FPackageRemoteResult::FPlatformResult::GetCookResults() const
```

Границы Ctags · строки 200–203

```
202 Возвращает CookResults
```

<a id="sym-1123019"></a>

## UE::Cook::FPackageRemoteResult::FPlatformResult::SetCookResults

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 205 · function

```
void UE::Cook::FPackageRemoteResult::FPlatformResult::SetCookResults(ECookResult Value)
```

Выполняет присваивание CookResults из Value. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 205–208

```
207 Записывает в CookResults значение Value
```

<a id="sym-1123020"></a>

## UE::Cook::FPackageRemoteResult::GetPackageName

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 210 · function

```
FName UE::Cook::FPackageRemoteResult::GetPackageName() const
```

AST · строки 210–213

```
212 Возвращает PackageName
```

<a id="sym-1123021"></a>

## UE::Cook::FPackageRemoteResult::SetPackageName

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 215 · function

```
void UE::Cook::FPackageRemoteResult::SetPackageName(FName InPackageName)
```

Выполняет присваивание PackageName из InPackageName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в PackageName значение InPackageName
```

<a id="sym-1123022"></a>

## UE::Cook::FPackageRemoteResult::GetSuppressCookReason

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 220 · function

```
ESuppressCookReason UE::Cook::FPackageRemoteResult::GetSuppressCookReason() const
```

AST · строки 220–223

```
222 Возвращает SuppressCookReason
```

<a id="sym-1123023"></a>

## UE::Cook::FPackageRemoteResult::SetSuppressCookReason

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 225 · function

```
void UE::Cook::FPackageRemoteResult::SetSuppressCookReason(ESuppressCookReason InSuppressCookReason)
```

Выполняет присваивание SuppressCookReason из InSuppressCookReason. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–228

```
227 Записывает в SuppressCookReason значение InSuppressCookReason
```

<a id="sym-1123024"></a>

## UE::Cook::FPackageRemoteResult::GetMessages

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 230 · function

```
TConstArrayView<UE::CompactBinaryTCP::FMarshalledMessage> UE::Cook::FPackageRemoteResult::GetMessages() const
```

AST · строки 230–233

```
232 Возвращает Messages
```

<a id="sym-1123025"></a>

## UE::Cook::FPackageRemoteResult::GetPlatforms

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 235 · function

```
TArray<FPackageRemoteResult::FPlatformResult,TInlineAllocator<1>> & UE::Cook::FPackageRemoteResult::GetPlatforms()
```

Границы Ctags · строки 235–238

```
237 Возвращает Platforms
```

<a id="sym-1123026"></a>

## UE::Cook::FPackageRemoteResult::SetExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 240 · function

```
void UE::Cook::FPackageRemoteResult::SetExternalActorDependencies(TArray<FName> && InExternalActorDependencies)
```

AST · строки 240–243

```
242 Записывает в ExternalActorDependencies значение MoveTemp(InExternalActorDependencies)
```

<a id="sym-1123027"></a>

## UE::Cook::FPackageRemoteResult::GetExternalActorDependencies

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 245 · function

```
TConstArrayView<FName> UE::Cook::FPackageRemoteResult::GetExternalActorDependencies() const
```

AST · строки 245–248

```
247 Возвращает ExternalActorDependencies
```

<a id="sym-1123028"></a>

## UE::Cook::FPackageRemoteResult::GetUserRefCount

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 250 · function

```
int32 & UE::Cook::FPackageRemoteResult::GetUserRefCount()
```

Границы Ctags · строки 250–253

```
252 Возвращает UserRefCount
```

<a id="sym-1123029"></a>

## UE::Cook::FPackageResultsMessage::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/PackageResultsMessage.h, строка 255 · function

```
FGuid UE::Cook::FPackageResultsMessage::GetMessageType() const
```

AST · строки 255–258

```
257 Возвращает MessageType
```

<a id="sym-1123030"></a>

## UE::Cook::FThreadSafeUnsolicitedPackagesList::AddCookedPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 19 · function

```
void UE::Cook::FThreadSafeUnsolicitedPackagesList::AddCookedPackage(const FFilePlatformRequest & PlatformRequest)
```

AST · строки 19–23

```
21 Объявляет — FScopeLock S(&SyncObject);
22 Вызывает CookedPackages.Add(PlatformRequest)
```

<a id="sym-1123031"></a>

## UE::Cook::FThreadSafeUnsolicitedPackagesList::GetPackagesForPlatformAndRemove

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 25 · function

```
void UE::Cook::FThreadSafeUnsolicitedPackagesList::GetPackagesForPlatformAndRemove(const ITargetPlatform * Platform,TArray<FName> & PackageNames)
```

AST · строки 25–45

```
27 Объявляет — FScopeLock _(&SyncObject);
29 Цикл — for (int I = CookedPackages.Num() - 1; I >= 0; --I)
31   Объявляет — FFilePlatformRequest& Request = CookedPackages[I];
33   Если (Request.GetPlatforms().Contains(Platform))
36     Вызывает Request.RemovePlatform(Platform)
37     Вызывает PackageNames.Emplace(Request.GetFilename())
39     Если (Request.GetPlatforms().Num() == 0)
41       Вызывает CookedPackages.RemoveAt(I)
```

<a id="sym-1123032"></a>

## UE::Cook::FThreadSafeUnsolicitedPackagesList::Empty

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 47 · function

```
void UE::Cook::FThreadSafeUnsolicitedPackagesList::Empty()
```

AST · строки 47–51

```
49 Объявляет — FScopeLock _(&SyncObject);
50 Вызывает CookedPackages.Empty()
```

<a id="sym-1123033"></a>

## UE::Cook::FPackageTracker::FPackageTracker

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 53 · function

```
UE::Cook::FPackageTracker::FPackageTracker(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 53–57

```
54 Инициализирует — :COTFS(InCOTFS)
56 Записывает в ActiveInstances значение new FPackageStreamInstancedPackageContainer()
```

<a id="sym-1123034"></a>

## UE::Cook::FPackageTracker::~FPackageTracker

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 59 · function

```
UE::Cook::FPackageTracker::~FPackageTracker()
```

Передаёт управление Unsubscribe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Unsubscribe()
```

<a id="sym-1123035"></a>

## UE::Cook::FPackageTracker::Unsubscribe

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 64 · function

```
void UE::Cook::FPackageTracker::Unsubscribe()
```

AST · строки 64–75

```
66 Если (!bSubscribed)
68   Завершает вызов без значения
71 Записывает в bSubscribed значение false
72 Вызывает GUObjectArray.RemoveUObjectDeleteListener(this)
73 Вызывает GUObjectArray.RemoveUObjectCreateListener(this)
74 Вызывает FCoreUObjectDelegates::OnEndLoadPackage.RemoveAll(this)
```

<a id="sym-1123036"></a>

## UE::Cook::FPackageTracker::InitializeTracking

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 77 · function

```
void UE::Cook::FPackageTracker::InitializeTracking(TSet<FName> & OutStartupPackages)
```

AST · строки 77–117

```
79 Вызывает check(!bTrackingInitialized)
81 Вызывает LLM_SCOPE_BYTAG(Cooker)
83 Объявляет — FWriteScopeLock ScopeLock(Lock);
85 Объявляет — TMap<FName, UE::Cook::FInstigator> MapOfNewPackages;
86 Вызывает FCookLoadScope::GetCookerStartupPackages(MapOfNewPackages)
88 Вызывает GUObjectArray.AddUObjectDeleteListener(this)
89 Вызывает GUObjectArray.AddUObjectCreateListener(this)
90 Вызывает FCoreUObjectDelegates::OnEndLoadPackage.AddRaw(this, &FPackageTracker::OnEndLoadPackage)
92 Записывает в bSubscribed значение true
94 Записывает в bTrackingInitialized значение true
96 Вызывает PackageStream.Reserve(MapOfNewPackages.Num())
97 Вызывает OutStartupPackages.Empty(MapOfNewPackages.Num())
98 Перебор — for (TPair<FName, UE::Cook::FInstigator>& Pair : MapOfNewPackages)
100   Выбор ветви — switch (Pair.Value.Category)
102     Ветка UE::Cook::EInstigator::StartupPackage
103     Ветка UE::Cook::EInstigator::StartupPackageCookLoadScope
104       Вызывает OutStartupPackages.Add(Pair.Key)
105       Выходит из ближайшего цикла или switch — break;
106     Ветка UE::Cook::EInstigator::EditorOnlyLoad
107     Ветка default
108       Выходит из ближайшего цикла или switch — break;
110   Вызывает PackageStream.Add({ Pair.Key, MoveTemp(Pair.Value), EPackageStreamEvent::PackageLoad })
113 Цикл — for (TObjectIterator<UPackage> Iter; Iter; ++Iter)
115   Вызывает LoadedPackages.Add(*Iter)
```

<a id="sym-1123037"></a>

## UE::Cook::FPackageTracker::GetPackageStream

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 119 · function

```
TArray<FPackageStreamEvent> UE::Cook::FPackageTracker::GetPackageStream()
```

AST · строки 119–127

```
121 Вызывает check(bTrackingInitialized)
123 Объявляет — FWriteScopeLock ScopeLock(Lock);
124 Объявляет — TArray<FPackageStreamEvent> Result = MoveTemp(PackageStream);
125 Вызывает PackageStream.Reset()
126 Возвращает Result
```

<a id="sym-1123038"></a>

## UE::Cook::FPackageTracker::NotifyUObjectCreated

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 129 · function

```
void UE::Cook::FPackageTracker::NotifyUObjectCreated(const class UObjectBase * Object,int32 Index)
```

AST · строки 129–142

```
131 Если (Object->GetClass() == UPackage::StaticClass())
133   Объявляет — UPackage* Package = const_cast<UPackage*>(static_cast<const UPackage*>(Object));
134   Если (Package->GetOuter() == nullptr)
136     Вызывает OnCreatePackage(Package->GetFName())
138     Объявляет — FWriteScopeLock ScopeLock(Lock);
139     Вызывает LoadedPackages.Add(Package)
```

<a id="sym-1123039"></a>

## UE::Cook::FPackageTracker::GetPackageCreationInstigator

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 144 · function

```
FInstigator UE::Cook::FPackageTracker::GetPackageCreationInstigator() const
```

AST · строки 144–167

```
146 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
147   Объявляет — PackageAccessTracking_Private::FTrackedData* AccumulatedScopeData = PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData();
149   Объявляет — FName ReferencerName(AccumulatedScopeData ? AccumulatedScopeData->PackageName : NAME_None);
150   Ветка препроцессора — #else
151     Объявляет — FName ReferencerName(NAME_None);
153 Объявляет — EInstigator InstigatorType;
154 Выбор ветви — switch (FCookLoadScope::GetCurrentValue())
156   Ветка ECookLoadType::EditorOnly
157     Записывает в InstigatorType значение EInstigator::EditorOnlyLoad
158     Выходит из ближайшего цикла или switch — break;
159   Ветка ECookLoadType::UsedInGame
160     Записывает в InstigatorType значение EInstigator::SaveTimeSoftDependency
161     Выходит из ближайшего цикла или switch — break;
162   Ветка default
163     Записывает в InstigatorType значение EInstigator::Unsolicited
164     Выходит из ближайшего цикла или switch — break;
166 Возвращает FInstigator(InstigatorType, ReferencerName)
```

<a id="sym-1123040"></a>

## UE::Cook::FPackageTracker::OnCreatePackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 169 · function

```
void UE::Cook::FPackageTracker::OnCreatePackage(FName PackageName)
```

AST · строки 169–194

```
171 Вызывает LLM_SCOPE_BYTAG(Cooker)
172 Ветка препроцессора — #if ENABLE_COOK_STATS
173   Операция — ++DetailedCookStats::NumDetectedLoads
175 Объявляет — FInstigator Instigator = GetPackageCreationInstigator();
176 Если (Instigator.Category == EInstigator::Unsolicited && COTFS.bHiddenDependenciesDebug)
178   Вызывает COTFS.OnDiscoveredPackageDebug(PackageName, Instigator)
181 Объявляет — FWriteScopeLock ScopeLock(Lock);
182 Если (ExpectedNeverLoadPackages.Contains(PackageName))
184   Вызывает UE_LOGF(LogCook, Verbose, "SoftGC PoorPerformance: Reloaded package %ls.", *WriteToString<256>(PackageName))
192 Вызывает ActivePackageInstigators.FindOrAdd(PackageName, Instigator)
193 Вызывает PackageStream.Add({ PackageName, MoveTemp(Instigator), EPackageStreamEvent::PackageLoad })
```

<a id="sym-1123041"></a>

## UE::Cook::FPackageTracker::NotifyUObjectDeleted

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 196 · function

```
void UE::Cook::FPackageTracker::NotifyUObjectDeleted(const class UObjectBase * ObjectBase,int32 Index)
```

AST · строки 196–210

```
198 Если (ObjectBase->GetClass() == UPackage::StaticClass())
200   Объявляет — UPackage* Package = const_cast<UPackage*>(static_cast<const UPackage*>(ObjectBase));
202   Объявляет — FWriteScopeLock ScopeLock(Lock);
203   Вызывает LoadedPackages.Remove(Package)
205 Если (!bCollectingGarbage)
207   Объявляет — const UObject* Object = static_cast<const UObject*>(ObjectBase);
208   Вызывает COTFS.PackageDatas->CachedCookedPlatformDataObjectsOnDestroyedOutsideOfGC(Object)
```

<a id="sym-1123042"></a>

## UE::Cook::FPackageTracker::OnUObjectArrayShutdown

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 212 · function

```
void UE::Cook::FPackageTracker::OnUObjectArrayShutdown()
```

Передаёт управление Unsubscribe без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает Unsubscribe()
```

<a id="sym-1123043"></a>

## UE::Cook::FPackageTracker::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 217 · function

```
void UE::Cook::FPackageTracker::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

Передаёт управление RemapMapKeys с аргументами PlatformSpecificNeverCookPackages, Remap. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает RemapMapKeys(PlatformSpecificNeverCookPackages, Remap)
```

<a id="sym-1123044"></a>

## UE::Cook::FPackageTracker::OnEndLoadPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 222 · function

```
void UE::Cook::FPackageTracker::OnEndLoadPackage(const FEndLoadPackageContext & Context)
```

AST · строки 222–327

```
224 Объявляет — using namespace UE::AssetRegistry;
235 Объявляет — TArray<TRefCountPtr<FPackageStreamInstancedPackage>, TInlineAllocator<10>> LoadedInstances;
236 Перебор — for (UPackage* Package : Context.LoadedPackages)
238   Объявляет — FName PackageName = Package->GetFName();
239   Объявляет — FName LoadedName = Package->GetLoadedPath().GetPackageFName();
240   Если (PackageName == LoadedName || LoadedName.IsNone())
242     Переходит к следующей итерации — continue;
245   Объявляет — FInstigator Instigator(EInstigator::Unsolicited);
247   Объявляет — FWriteScopeLock ScopeLock(Lock);
248   Объявляет — FInstigator* ActiveInstigator = ActivePackageInstigators.Find(PackageName);
249   Если (ActiveInstigator)
251     Записывает в Instigator значение *ActiveInstigator
255   Объявляет — TArray<FAssetDependency> PackageDependencies;
256   Вызывает COTFS.AssetRegistry->GetDependencies(FAssetIdentifier(LoadedName), PackageDependencies, EDependencyCategory::Package, EDependencyQuery::Hard)
259   Объявляет — FWriteScopeLock ActiveInstancesScopeLock(ActiveInstances->Lock);
260   Объявляет — FPackageStreamInstancedPackage*& Existing = ActiveInstances->Map.FindOrAdd(PackageName, nullptr);
261   Если (Existing)
263     Если (Existing->LoadedName != LoadedName)
265       Вызывает UE_LOGF(LogCook, Error, "OnBeginLoadPackage was called twice for the same package with two different LoadedPaths. Ignoring the second call. PackageName: %ls. LoadedPath1: %ls. LoadedPath2: %ls.", *PackageName.ToString(), *Existing->LoadedName.ToString(), *LoadedName.ToString())
268       Переходит к следующей итерации — continue;
270     Вызывает LoadedInstances.Emplace(Existing)
271     Переходит к следующей итерации — continue;
274   Объявляет — TRefCountPtr<FPackageStreamInstancedPackage> InstancedPackage = new FPackageStreamInstancedPackage(*ActiveInstances);
275   Записывает в Existing значение InstancedPackage.GetReference()
277   Записывает в InstancedPackage->PackageName значение PackageName
278   Записывает в InstancedPackage->LoadedName значение LoadedName
279   Записывает в InstancedPackage->Instigator значение MoveTemp(Instigator)
280   Вызывает InstancedPackage->Dependencies.Reserve(PackageDependencies.Num())
281   Перебор — for (FAssetDependency& PackageDependency : PackageDependencies)
283     Вызывает InstancedPackage->Dependencies.Add(PackageDependency.AssetId.PackageName, PackageDependency.Properties)
286   Вызывает LoadedInstances.Emplace(MoveTemp(InstancedPackage))
289 Если (LoadedInstances.IsEmpty())
294   Объявляет — FWriteScopeLock ScopeLock(Lock);
295   Вызывает ActivePackageInstigators.Reset()
297 Иначе
303   Объявляет — TMap<FName, TOptional<TMap<FName, EDependencyProperty>>> DependenciesOfNonInstancedReferencers;
304   Объявляет — FReadScopeLock ActiveInstancesScopeLock(ActiveInstances->Lock);
305   Перебор — for (TRefCountPtr<FPackageStreamInstancedPackage>& InstancedPackage : LoadedInstances)
307     Объявляет — TSet<FPackageStreamInstancedPackage*> Visited;
308     Вызывает InstancedPackage->FlattenReferencer(ActiveInstancesScopeLock, Visited, DependenciesOfNonInstancedReferencers, *this)
317   Объявляет — FWriteScopeLock ScopeLock(Lock);
318   Перебор — for (TRefCountPtr<FPackageStreamInstancedPackage>& Instance : LoadedInstances)
320     Вызывает PackageStream.Add({ Instance->PackageName, FInstigator(), EPackageStreamEvent::InstancedPackageEndLoad, TRefCountPtr<const FPackageStreamInstancedPackage>(Instance.GetReference()) })
325   Вызывает ActivePackageInstigators.Reset()
```

<a id="sym-1123045"></a>

## UE::Cook::FPackageTracker::FindInstancedPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 329 · function

```
TRefCountPtr<const FPackageStreamInstancedPackage> UE::Cook::FPackageTracker::FindInstancedPackage(FName PackageName)
```

AST · строки 329–334

```
331 Объявляет — FWriteScopeLock ActiveInstancesScopeLock(ActiveInstances->Lock);
332 Объявляет — FPackageStreamInstancedPackage** Existing = ActiveInstances->Map.Find(PackageName);
333 Возвращает TRefCountPtr<const FPackageStreamInstancedPackage>(Existing ? *Existing : nullptr)
```

<a id="sym-1123046"></a>

## UE::Cook::FPackageTracker::MergeReferenceCategories

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 336 · function

```
EInstigator UE::Cook::FPackageTracker::MergeReferenceCategories(EInstigator Parent,EInstigator Child)
```

AST · строки 336–357

```
339 Выбор ветви — switch (Parent)
341   Ветка EInstigator::EditorOnlyLoad
341     Операция — [[fallthrough]];
342   Ветка EInstigator::HardEditorOnlyDependency
343     Возвращает Parent
344   Ветка EInstigator::Unsolicited
345     Выбор ветви — switch (Child)
347       Ветка EInstigator::EditorOnlyLoad
347         Операция — [[fallthrough]];
348       Ветка EInstigator::HardEditorOnlyDependency
349         Возвращает Child
350       Ветка default
352         Возвращает Parent
354   Ветка default
355     Возвращает Child
```

<a id="sym-1123047"></a>

## UE::Cook::FPackageStreamInstancedPackage::FPackageStreamInstancedPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 359 · function

```
UE::Cook::FPackageStreamInstancedPackage::FPackageStreamInstancedPackage(FPackageStreamInstancedPackageContainer & InContainer)
```

AST · строки 359–362

```
360 Инициализирует — : Container(&InContainer)
361 Пустое тело функции.
```

<a id="sym-1123048"></a>

## UE::Cook::FPackageStreamInstancedPackage::~FPackageStreamInstancedPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 364 · function

```
UE::Cook::FPackageStreamInstancedPackage::~FPackageStreamInstancedPackage()
```

AST · строки 364–371

```
367 Объявляет — FWriteScopeLock ActiveInstancesScopeLock(Container->Lock);
368 Вызывает Container->Map.Remove(PackageName)
370 Вызывает Container.SafeRelease()
```

<a id="sym-1123049"></a>

## UE::Cook::FPackageStreamInstancedPackage::FlattenReferencer

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.cpp, строка 373 · function

```
void UE::Cook::FPackageStreamInstancedPackage::FlattenReferencer(FReadScopeLock & CalledInsideActiveInstancesLock,TSet<FPackageStreamInstancedPackage * > & Visited,TMap<FName,TOptional<TMap<FName,UE::AssetRegistry::EDependencyProperty>>> & DependenciesOfNonInstancedReferencers,FPackageTracker & PackageTracker)
```

AST · строки 373–468

```
378 Объявляет — using namespace UE::AssetRegistry;
380 Объявляет — bool bAlreadyVisited;
381 Вызывает Visited.Add(this, &bAlreadyVisited)
382 Если (bAlreadyVisited)
384   Вызывает UE_LOGF(LogCook, Error, "Cycle detected in InstancedPackage referencers. PackageName == %ls", *PackageName.ToString())
386   Завершает вызов без значения
388 Если (Instigator.Referencer.IsNone())
390   Завершает вызов без значения
396 Объявляет — FPackageStreamInstancedPackage** ReferencerPtr = Container->Map.Find(Instigator.Referencer);
397 Объявляет — FPackageStreamInstancedPackage* Referencer = ReferencerPtr ? *ReferencerPtr : nullptr;
398 Объявляет — TMap<FName, UE::AssetRegistry::EDependencyProperty>* ReferencerDependencies = nullptr;
399 Если (ReferencerPtr)
403   Записывает в ReferencerDependencies значение &Referencer->Dependencies
405 Иначе
407   Объявляет — TOptional<TMap<FName, UE::AssetRegistry::EDependencyProperty>>& ExistingDependencies = DependenciesOfNonInstancedReferencers.FindOrAdd(Instigator.Referencer);
409   Если (!ExistingDependencies)
411     Объявляет — TArray<FAssetDependency> PackageDependencies;
412     Вызывает IAssetRegistry::GetChecked().GetDependencies(FAssetIdentifier(Instigator.Referencer), PackageDependencies, EDependencyCategory::Package, EDependencyQuery::Hard)
414     Вызывает ExistingDependencies.Emplace()
415     Перебор — for (FAssetDependency& PackageDependency : PackageDependencies)
417       Вызывает ExistingDependencies->Add(PackageDependency.AssetId.PackageName, PackageDependency.Properties)
420   Записывает в ReferencerDependencies значение &(*ExistingDependencies)
428 Если (Instigator.Category != EInstigator::ForceExplorableSaveTimeSoftDependency && PackageTracker.NeverCookPackageList.Contains(LoadedName))
431   Объявляет — TStringBuilder<256> PackageNameStr(InPlace, LoadedName);
432   Если (INDEX_NONE != UE::String::FindFirst(PackageNameStr, ULevel::GetExternalActorsFolderName(), ESearchCase::IgnoreCase) || INDEX_NONE != UE::String::FindFirst(PackageNameStr, FPackagePath::GetExternalObjectsFolderName(), ESearchCase::IgnoreCase))
440     Записывает в Instigator.Category значение EInstigator::ForceExplorableSaveTimeSoftDependency
444 Если (Instigator.Category == EInstigator::Unsolicited)
446   Объявляет — const EDependencyProperty* DependencyProperty = ReferencerDependencies->Find(LoadedName);
447   Если (DependencyProperty)
449     Записывает в Instigator.Category значение EnumHasAnyFlags(*DependencyProperty, EDependencyProperty::Game) ? EInstigator::HardDependency : EInstigator::EditorOnlyLoad
453 Если (!ReferencerPtr)
457   Завершает вызов без значения
462 Вызывает Referencer->FlattenReferencer(CalledInsideActiveInstancesLock, Visited, DependenciesOfNonInstancedReferencers, PackageTracker)
465 Записывает в Instigator.Referencer значение Referencer->Instigator.Referencer
466 Записывает в Instigator.Category значение FPackageTracker::MergeReferenceCategories( Referencer->Instigator.Category, Instigator.Category)
```

<a id="sym-1123050"></a>

## UE::Cook::FThreadSafeQueue::Enqueue

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 41 · function

```
void UE::Cook::FThreadSafeQueue::Enqueue(const Type & Item)
```

AST · строки 41–45

```
43 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
44 Вызывает Items.Add(Item)
```

<a id="sym-1123051"></a>

## UE::Cook::FThreadSafeQueue::Enqueue

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 47 · function

```
void UE::Cook::FThreadSafeQueue::Enqueue(Type && Item)
```

AST · строки 47–51

```
49 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
50 Вызывает Items.Add(MoveTempIfPossible(Item))
```

<a id="sym-1123052"></a>

## UE::Cook::FThreadSafeQueue::EnqueueUnique

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 53 · function

```
void UE::Cook::FThreadSafeQueue::EnqueueUnique(const Type & Item)
```

AST · строки 53–64

```
55 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
56 Перебор — for (const Type& Existing : Items)
58   Если (Existing == Item)
60     Завершает вызов без значения
63 Вызывает Items.PushBack(Item)
```

<a id="sym-1123053"></a>

## UE::Cook::FThreadSafeQueue::Dequeue

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 66 · function

```
bool UE::Cook::FThreadSafeQueue::Dequeue(Type * Result)
```

AST · строки 66–75

```
68 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
69 Если (Items.Num())
71   Записывает в *Result значение Items.PopFrontValue()
72   Возвращает true
74 Возвращает false
```

<a id="sym-1123054"></a>

## UE::Cook::FThreadSafeQueue::DequeueAll

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 77 · function

```
void UE::Cook::FThreadSafeQueue::DequeueAll(TArray<Type> & Results)
```

AST · строки 77–85

```
79 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
80 Вызывает Results.Reserve(Results.Num() + Items.Num())
81 Цикл с условием — while (!Items.IsEmpty())
83   Вызывает Results.Add(Items.PopFrontValue())
```

<a id="sym-1123055"></a>

## UE::Cook::FThreadSafeQueue::HasItems

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 87 · function

```
bool UE::Cook::FThreadSafeQueue::HasItems() const
```

AST · строки 87–91

```
89 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
90 Возвращает Items.Num() > 0
```

<a id="sym-1123056"></a>

## UE::Cook::FThreadSafeQueue::Remove

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 93 · function

```
void UE::Cook::FThreadSafeQueue::Remove(const Type & Item)
```

AST · строки 93–97

```
95 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
96 Вызывает Items.Remove(Item)
```

<a id="sym-1123057"></a>

## UE::Cook::FThreadSafeQueue::CopyItems

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 99 · function

```
void UE::Cook::FThreadSafeQueue::CopyItems(const TArray<Type> & InItems) const
```

AST · строки 99–107

```
101 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
102 Вызывает Items.Empty(InItems.Num())
103 Перебор — for (const Type& Item : InItems)
105   Вызывает Items.PushBack(Item)
```

<a id="sym-1123058"></a>

## UE::Cook::FThreadSafeQueue::Num

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 109 · function

```
int UE::Cook::FThreadSafeQueue::Num() const
```

AST · строки 109–113

```
111 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
112 Возвращает Items.Num()
```

<a id="sym-1123059"></a>

## UE::Cook::FThreadSafeQueue::Empty

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 115 · function

```
void UE::Cook::FThreadSafeQueue::Empty()
```

AST · строки 115–119

```
117 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
118 Вызывает Items.Empty()
```

<a id="sym-1123060"></a>

## UE::Cook::FThreadSafeSet::Add

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 129 · function

```
void UE::Cook::FThreadSafeSet::Add(T InValue)
```

AST · строки 129–133

```
131 Объявляет — FScopeLock SetLock(&SetCritical);
132 Вызывает InnerSet.Add(InValue)
```

<a id="sym-1123061"></a>

## UE::Cook::FThreadSafeSet::AddUnique

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 134 · function

```
bool UE::Cook::FThreadSafeSet::AddUnique(T InValue)
```

AST · строки 134–143

```
136 Объявляет — FScopeLock SetLock(&SetCritical);
137 Если (!InnerSet.Contains(InValue))
139   Вызывает InnerSet.Add(InValue)
140   Возвращает true
142 Возвращает false
```

<a id="sym-1123062"></a>

## UE::Cook::FThreadSafeSet::Contains

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 144 · function

```
bool UE::Cook::FThreadSafeSet::Contains(T InValue)
```

AST · строки 144–148

```
146 Объявляет — FScopeLock SetLock(&SetCritical);
147 Возвращает InnerSet.Contains(InValue)
```

<a id="sym-1123063"></a>

## UE::Cook::FThreadSafeSet::Remove

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 149 · function

```
void UE::Cook::FThreadSafeSet::Remove(T InValue)
```

AST · строки 149–153

```
151 Объявляет — FScopeLock SetLock(&SetCritical);
152 Вызывает InnerSet.Remove(InValue)
```

<a id="sym-1123064"></a>

## UE::Cook::FThreadSafeSet::Empty

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 154 · function

```
void UE::Cook::FThreadSafeSet::Empty()
```

AST · строки 154–158

```
156 Объявляет — FScopeLock SetLock(&SetCritical);
157 Вызывает InnerSet.Empty()
```

<a id="sym-1123065"></a>

## UE::Cook::FThreadSafeSet::GetValues

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 160 · function

```
void UE::Cook::FThreadSafeSet::GetValues(TSet<T> & OutSet)
```

AST · строки 160–164

```
162 Объявляет — FScopeLock SetLock(&SetCritical);
163 Вызывает OutSet.Append(InnerSet)
```

<a id="sym-1123066"></a>

## UE::Cook::FThreadSafeUnsolicitedPackagesList::AddCookedPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 169 · prototype

```
void UE::Cook::FThreadSafeUnsolicitedPackagesList::AddCookedPackage(const FFilePlatformRequest & PlatformRequest)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123030)

<a id="sym-1123067"></a>

## UE::Cook::FThreadSafeUnsolicitedPackagesList::GetPackagesForPlatformAndRemove

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 170 · prototype

```
void UE::Cook::FThreadSafeUnsolicitedPackagesList::GetPackagesForPlatformAndRemove(const ITargetPlatform * Platform,TArray<FName> & PackageNames)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123031)

<a id="sym-1123068"></a>

## UE::Cook::FThreadSafeUnsolicitedPackagesList::Empty

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 171 · prototype

```
void UE::Cook::FThreadSafeUnsolicitedPackagesList::Empty()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123032)

<a id="sym-1123069"></a>

## UE::Cook::FPackageStreamInstancedPackage::~FPackageStreamInstancedPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 196 · prototype

```
UE::Cook::FPackageStreamInstancedPackage::~FPackageStreamInstancedPackage()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123048)

Комментарий исходника

```
FPackageStreamInstancedPackages are only createable by FPackageTracker, and they
are registered with PackageTracker in a map lookup by name to raw pointer. They
remove themselves from the map when they are destructed.
```

<a id="sym-1123070"></a>

## UE::Cook::FPackageStreamInstancedPackage::FPackageStreamInstancedPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 204 · prototype

```
UE::Cook::FPackageStreamInstancedPackage::FPackageStreamInstancedPackage(FPackageStreamInstancedPackageContainer & InContainer)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123047)

<a id="sym-1123071"></a>

## UE::Cook::FPackageStreamInstancedPackage::FlattenReferencer

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 209 · prototype

```
void UE::Cook::FPackageStreamInstancedPackage::FlattenReferencer(FReadScopeLock & CalledInsideActiveInstancesLock,TSet<FPackageStreamInstancedPackage * > & Visited,TMap<FName,TOptional<TMap<FName,UE::AssetRegistry::EDependencyProperty>>> & DependenciesOfNonInstancedReferencers,FPackageTracker & PackageTracker)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123049)

Комментарий исходника

```
Set the Referencer to the first ancestor in the referencer chain that is non-instanced. Recursively called
on the parent referencers in between this and the ancestor.
```

<a id="sym-1123072"></a>

## UE::Cook::FPackageTracker::FPackageTracker

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 250 · prototype

```
UE::Cook::FPackageTracker::FPackageTracker(UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123033)

<a id="sym-1123073"></a>

## UE::Cook::FPackageTracker::~FPackageTracker

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 251 · prototype

```
UE::Cook::FPackageTracker::~FPackageTracker()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123034)

<a id="sym-1123074"></a>

## UE::Cook::FPackageTracker::InitializeTracking

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 253 · prototype

```
void UE::Cook::FPackageTracker::InitializeTracking(TSet<FName> & OutStartupPackages)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123036)

<a id="sym-1123075"></a>

## UE::Cook::FPackageTracker::GetPackageStream

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 256 · prototype

```
TArray<FPackageStreamEvent> UE::Cook::FPackageTracker::GetPackageStream()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123037)

Комментарий исходника

```
Returns all packages that have been loaded since the last time GetNewPackages was called
```

<a id="sym-1123076"></a>

## UE::Cook::FPackageTracker::FindInstancedPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 257 · prototype

```
TRefCountPtr<const FPackageStreamInstancedPackage> UE::Cook::FPackageTracker::FindInstancedPackage(FName PackageName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123045)

<a id="sym-1123077"></a>

## UE::Cook::FPackageTracker::NotifyUObjectCreated

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 259 · prototype

```
void UE::Cook::FPackageTracker::NotifyUObjectCreated(const class UObjectBase * Object,int32 Index)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123038)

<a id="sym-1123078"></a>

## UE::Cook::FPackageTracker::NotifyUObjectDeleted

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 260 · prototype

```
void UE::Cook::FPackageTracker::NotifyUObjectDeleted(const class UObjectBase * Object,int32 Index)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123041)

<a id="sym-1123079"></a>

## UE::Cook::FPackageTracker::OnUObjectArrayShutdown

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 261 · prototype

```
void UE::Cook::FPackageTracker::OnUObjectArrayShutdown()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123042)

<a id="sym-1123080"></a>

## UE::Cook::FPackageTracker::OnEndLoadPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 263 · prototype

```
void UE::Cook::FPackageTracker::OnEndLoadPackage(const FEndLoadPackageContext & Context)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123044)

<a id="sym-1123081"></a>

## UE::Cook::FPackageTracker::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 266 · prototype

```
void UE::Cook::FPackageTracker::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123043)

Комментарий исходника

```
Swap all ITargetPlatform* stored on this instance according to the mapping in @param Remap.
```

<a id="sym-1123082"></a>

## UE::Cook::FPackageTracker::ForEachLoadedPackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 280 · function

```
void UE::Cook::FPackageTracker::ForEachLoadedPackage(FunctionType Function)
```

AST · строки 280–287

```
282 Объявляет — FReadScopeLock ScopeLock(Lock);
283 Перебор — for (UPackage* Package : LoadedPackages)
285   Вызывает Function(Package)
```

<a id="sym-1123083"></a>

## UE::Cook::FPackageTracker::NumLoadedPackages

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 288 · function

```
int32 UE::Cook::FPackageTracker::NumLoadedPackages()
```

AST · строки 288–292

```
290 Объявляет — FReadScopeLock ScopeLock(Lock);
291 Возвращает LoadedPackages.Num()
```

<a id="sym-1123084"></a>

## UE::Cook::FPackageTracker::AddExpectedNeverLoadPackages

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 293 · function

```
void UE::Cook::FPackageTracker::AddExpectedNeverLoadPackages(const TSet<FName> & PackageNames)
```

AST · строки 293–297

```
295 Объявляет — FWriteScopeLock ScopeLock(Lock);
296 Вызывает ExpectedNeverLoadPackages.Append(PackageNames)
```

<a id="sym-1123085"></a>

## UE::Cook::FPackageTracker::ClearExpectedNeverLoadPackages

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 298 · function

```
void UE::Cook::FPackageTracker::ClearExpectedNeverLoadPackages()
```

AST · строки 298–302

```
300 Объявляет — FWriteScopeLock ScopeLock(Lock);
301 Вызывает ExpectedNeverLoadPackages.Empty()
```

<a id="sym-1123086"></a>

## UE::Cook::FPackageTracker::GetAllocatedSize

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 304 · function

```
SIZE_T UE::Cook::FPackageTracker::GetAllocatedSize() const
```

AST · строки 304–312

```
306 Объявляет — FReadScopeLock ActiveInstancesScopeLock(ActiveInstances->Lock);
307 Возвращает LoadedPackages.GetAllocatedSize() + ExpectedNeverLoadPackages.GetAllocatedSize() + PackageStream.GetAllocatedSize() + sizeof(*ActiveInstances) + ActiveInstances->Map.GetAllocatedSize() + ActiveInstances->Map.Num()*sizeof(FPackageStreamInstancedPackage)
```

<a id="sym-1123087"></a>

## UE::Cook::FPackageTracker::SetCollectingGarbage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 314 · function

```
void UE::Cook::FPackageTracker::SetCollectingGarbage(bool bInCollectingGarbage)
```

Выполняет присваивание bCollectingGarbage из bInCollectingGarbage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 314–317

```
316 Записывает в bCollectingGarbage значение bInCollectingGarbage
```

<a id="sym-1123088"></a>

## UE::Cook::FPackageTracker::MergeReferenceCategories

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 326 · prototype

```
EInstigator UE::Cook::FPackageTracker::MergeReferenceCategories(EInstigator Parent,EInstigator Child)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123046)

Комментарий исходника

```
When package A loads B loads C, and we don't want to tell the cooker about B (because it is e.g. an
insetanced package), we need to calculate the reason that A loaded C by merging the reason A loaded B with
the reason B loaded C. The PackageTracker sets EInstigator types to represent those reasons, and this function
does the merging of a parent and child EInstigators to get the merged reason that the GrandParent loads the
Child.
```

<a id="sym-1123089"></a>

## UE::Cook::FPackageTracker::Unsubscribe

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 329 · prototype

```
void UE::Cook::FPackageTracker::Unsubscribe()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123035)

<a id="sym-1123090"></a>

## UE::Cook::FPackageTracker::OnCreatePackage

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 330 · prototype

```
void UE::Cook::FPackageTracker::OnCreatePackage(FName LoadedPackageName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123040)

<a id="sym-1123091"></a>

## UE::Cook::FPackageTracker::GetPackageCreationInstigator

Source/Editor/UnrealEd/Private/Cooker/PackageTracker.h, строка 331 · prototype

```
FInstigator UE::Cook::FPackageTracker::GetPackageCreationInstigator() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123039)

<a id="sym-1123092"></a>

## GenerateAutogenShaderHeadersForAllShaderFormats

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 59 · function

```
void GenerateAutogenShaderHeadersForAllShaderFormats(const TArray<ITargetPlatform * > & Platforms)
```

AST · строки 59–71

```
61 Перебор — for (const ITargetPlatform* Platform : Platforms)
63   Объявляет — TArray<FName> ShaderPlatformNameArray;
64   Вызывает Platform->GetAllTargetedShaderFormats(ShaderPlatformNameArray)
66   Перебор — for (const FName& ShaderPlatformName : ShaderPlatformNameArray)
68     Вызывает FShaderCompileUtilities::GenerateBrdfHeaders(ShaderPlatformName)
```

<a id="sym-1123093"></a>

## UCookOnTheFlyServer::IsUsingShaderCodeLibrary

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 73 · function

```
bool UCookOnTheFlyServer::IsUsingShaderCodeLibrary() const
```

AST · строки 73–77

```
75 Объявляет — const UProjectPackagingSettings* const PackagingSettings = GetDefault<UProjectPackagingSettings>();
76 Возвращает IsDirectorCookByTheBook() && AllowShaderCompiling() && PackagingSettings->bShareMaterialShaderCode
```

<a id="sym-1123094"></a>

## UE::Cook::TickShaderCompilingManager

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 82 · function

```
void UE::Cook::TickShaderCompilingManager(UE::Cook::FTickStackData & StackData)
```

AST · строки 82–86

```
84 Вызывает UE_SCOPED_COOKTIMER_AND_DURATION(CookByTheBook_ShaderProcessAsync, DetailedCookStats::TickLoopShaderProcessAsyncResultsTimeSec)
85 Вызывает GShaderCompilingManager->ProcessAsyncResults(StackData.Timer.GetActionTimeSlice(), false)
```

<a id="sym-1123095"></a>

## UCookOnTheFlyServer::TickRecompileShaderRequestsPrivate

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 90 · function

```
void UCookOnTheFlyServer::TickRecompileShaderRequestsPrivate(UE::Cook::FTickStackData & StackData)
```

AST · строки 90–117

```
92 Объявляет — using namespace UE::Cook;
95 Объявляет — FRecompileShaderRequest RecompileShaderRequest;
96 Объявляет — bool bProcessedRequests = false;
97 Если (PackageTracker->RecompileRequests.Dequeue(&RecompileShaderRequest))
99   Если (RecompileShaderRequest.RecompileArguments.CommandType != ODSCRecompileCommand::ResetMaterialCache)
101     Вызывает RecompileShadersForRemote(RecompileShaderRequest.RecompileArguments, GetSandboxDirectory(RecompileShaderRequest.RecompileArguments.PlatformName))
104   Вызывает RecompileShaderRequest.CompletionCallback()
105   Записывает в bProcessedRequests значение true
107 Если (PackageTracker->RecompileRequests.HasItems())
109   Вызывает RecompileRequestsPollable->Trigger(*this)
112 Если (bProcessedRequests)
115   Обновляет StackData.ResultFlags операцией |= с COSR_RequiresGC | COSR_RequiresGC_Periodic | COSR_YieldTick
```

<a id="sym-1123096"></a>

## UE::Cook::CVarControl::UpdateShaderCookingCVars

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 122 · function

```
void UE::Cook::CVarControl::UpdateShaderCookingCVars(ITargetPlatformManagerModule * TPM,int32 CookTimeCVarControl,const ITargetPlatform * Platform,FName PlatformName)
```

AST · строки 122–140

```
126 Если (CookTimeCVarControl != 0)
128   Если (Platform != TPM->GetRunningTargetPlatform())
131     Объявляет — TArray<FName> ShaderFormats;
132     Вызывает Platform->GetAllTargetedShaderFormats(ShaderFormats)
133     Перебор — for (FName SF : ShaderFormats)
135       Объявляет — EShaderPlatform SP = ShaderFormatNameToShaderPlatform(SF);
136       Вызывает ConsoleVariablePlatformMapping::RegisterShaderPlatformToPlatformMapping((int)SP, PlatformName)
```

<a id="sym-1123097"></a>

## UCookOnTheFlyServer::SaveGlobalShaderMapFiles

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 145 · function

```
void UCookOnTheFlyServer::SaveGlobalShaderMapFiles(const TArrayView<const ITargetPlatform * const> & Platforms,ODSCRecompileCommand RecompileCommand)
```

AST · строки 145–162

```
147 Вызывает LLM_SCOPE(ELLMTag::Shaders)
148 Вызывает check(!IsCookingDLC())
149 Вызывает check(IsInGameThread())
150 Перебор — for (const ITargetPlatform* TargetPlatform : Platforms)
152   Объявляет — const FString& PlatformName = TargetPlatform->PlatformName();
153   Вызывает UE_LOGF(LogCook, Display, "Compiling global%ls shaders for platform '%ls'", RecompileCommand == ODSCRecompileCommand::Changed ? TEXT(" changed") : TEXT(""), *PlatformName)
156   Объявляет — TArray<uint8> GlobalShaderMap;
157   Объявляет — FShaderRecompileData RecompileData(PlatformName, SP_NumPlatforms, RecompileCommand, nullptr, nullptr, &GlobalShaderMap);
158   Записывает в RecompileData.ODSCCustomLoadMaterial значение &UE::Cook::FODSCClientData::FindMaterial
160   Вызывает RecompileShadersForRemote(RecompileData, GetSandboxDirectory(PlatformName))
```

<a id="sym-1123098"></a>

## UE::Cook::FShaderLibraryCollector::ClientTick

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 169 · function

```
void UE::Cook::FShaderLibraryCollector::ClientTick(FMPCollectorClientTickContext & Context)
```

AST с фрагментами · строки 169–199

```
171 Объявляет — constexpr int32 NumLoopsPerWarning = 100;
172 Цикл — for (int32 NumMessages = 0; ; ++NumMessages)
177   Объявляет — const int64 MaximumSize = UE::CompactBinaryTCP::MaxOSPacketSize / 2;
179   Объявляет — bool bHasData;
180   Объявляет — bool bRanOutOfRoom;
181   Объявляет — FCbWriter Writer;
182   Вызывает Writer.BeginObject()
183   Вызывает Writer.SetName(RootObjectID)
184   Вызывает FShaderLibraryCooker::CopyToCompactBinaryAndClear(Writer, bHasData, bRanOutOfRoom, MaximumSize)
185   Если (bHasData)
187     Вызывает Writer.EndObject()
188     Вызывает Context.AddMessage(Writer.Save().AsObject())
190   Если (!bRanOutOfRoom)
192     Выходит из ближайшего цикла или switch — break;
194   Если (NumMessages > 0 && NumMessages % NumLoopsPerWarning == 0)
196     Вызывает UE_LOGF(LogCook, Warning, "FShaderLibraryCollector::ClientTick has an unexpectedly high number of loops. Infinite loop?")
```

<a id="sym-1123099"></a>

## UE::Cook::FShaderLibraryCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 201 · function

```
void UE::Cook::FShaderLibraryCollector::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

AST · строки 201–206

```
203 Объявляет — bool bSuccessful = FShaderLibraryCooker::AppendFromCompactBinary(Message[RootObjectID]);
204 Вызывает UE_CLOGF(!bSuccessful, LogCook, Error, "Corrupt message received from CookWorker when replicating ShaderLibrary. Shaders will be missing from the cook.")
```

<a id="sym-1123100"></a>

## UE::Cook::FShaderLibraryCookArtifact::FShaderLibraryCookArtifact

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 210 · function

```
UE::Cook::FShaderLibraryCookArtifact::FShaderLibraryCookArtifact(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 210–213

```
211 Инициализирует — : COTFS(InCOTFS)
212 Пустое тело функции.
```

<a id="sym-1123101"></a>

## UE::Cook::FShaderLibraryCookArtifact::GetArtifactName

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 215 · function

```
FString UE::Cook::FShaderLibraryCookArtifact::GetArtifactName() const
```

AST · строки 215–218

```
217 Возвращает TEXT_ShaderLibrary
```

<a id="sym-1123102"></a>

## UE::Cook::FShaderLibraryCookArtifact::OnFullRecook

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 220 · function

```
void UE::Cook::FShaderLibraryCookArtifact::OnFullRecook(const ITargetPlatform * TargetPlatform)
```

Передаёт управление CleanIntermediateFiles с аргументами TargetPlatform. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает CleanIntermediateFiles(TargetPlatform)
```

<a id="sym-1123103"></a>

## UE::Cook::FShaderLibraryCookArtifact::CleanIntermediateFiles

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 225 · function

```
void UE::Cook::FShaderLibraryCookArtifact::CleanIntermediateFiles(const ITargetPlatform * TargetPlatform)
```

AST · строки 225–233

```
227 Объявляет — TArray<FName> ShaderFormats;
228 Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
229 Если (ShaderFormats.Num() > 0)
231   Вызывает FShaderLibraryCooker::CleanDirectories(ShaderFormats)
```

<a id="sym-1123104"></a>

## UE::Cook::FShaderLibraryCookArtifact::UpdateOplogPackages

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 235 · function

```
void UE::Cook::FShaderLibraryCookArtifact::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

Передаёт управление FShaderLibraryCooker::UpdateOplogPackages с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает FShaderLibraryCooker::UpdateOplogPackages(Context)
```

<a id="sym-1123105"></a>

## UCookOnTheFlyServer::RegisterShaderLibraryIncrementalCookArtifact

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 242 · function

```
void UCookOnTheFlyServer::RegisterShaderLibraryIncrementalCookArtifact(FBeginCookContext & BeginContext)
```

AST · строки 242–250

```
244 Вызывает UE_SCOPED_COOKTIMER(RegisterShaderLibraryIncrementalCookArtifact)
245 Если (IsCookWorkerMode() || !IsUsingShaderCodeLibrary())
247   Завершает вызов без значения
249 Вызывает RegisterArtifact(new UE::Cook::FShaderLibraryCookArtifact(*this))
```

<a id="sym-1123106"></a>

## UCookOnTheFlyServer::BeginCookStartShaderCodeLibrary

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 252 · function

```
void UCookOnTheFlyServer::BeginCookStartShaderCodeLibrary(FBeginCookContext & BeginContext)
```

AST · строки 252–322

```
254 Вызывает UE_SCOPED_COOKTIMER(BeginCookStartShaderCodeLibrary)
255 Объявляет — const UProjectPackagingSettings* const PackagingSettings = GetDefault<UProjectPackagingSettings>();
256 Если (IsUsingShaderCodeLibrary())
258   Вызывает FShaderLibraryCooker::InitForCooking(PackagingSettings->bSharedMaterialNativeLibraries, AllContextArtifactReader.Get())
260   Объявляет — bool bAllPlatformsNeedStableKeys = false;
262   Вызывает GConfig->GetBool(TEXT("DevOptions.Shaders"), TEXT("NeedsShaderStableKeys"), bAllPlatformsNeedStableKeys, GEngineIni)
263   Вызывает GConfig->GetBool(TEXT("DevOptions.Shaders"), TEXT("bNeedsShaderStableKeys"), bAllPlatformsNeedStableKeys, GEngineIni)
267   Объявляет — bool bAllowShaderStableKeysInDLC = false;
268   Вызывает GConfig->GetBool(TEXT("DevOptions.Shaders"), TEXT("bAllowShaderStableKeysInDLC"), bAllowShaderStableKeysInDLC, GEngineIni)
269   Записывает в bAllPlatformsNeedStableKeys значение bAllPlatformsNeedStableKeys && (!IsCookingDLC() || bAllowShaderStableKeysInDLC)
271   Перебор — for (const ITargetPlatform* TargetPlatform : BeginContext.TargetPlatforms)
275     Объявляет — bool bNeedShaderStableKeys = bAllPlatformsNeedStableKeys;
276     Объявляет — FConfigFile PlatformIniFile;
277     Вызывает FConfigCacheIni::LoadLocalIniFile(PlatformIniFile, TEXT("Engine"), true, *TargetPlatform->IniPlatformName())
278     Вызывает PlatformIniFile.GetBool(TEXT("DevOptions.Shaders"), TEXT("NeedsShaderStableKeys"), bNeedShaderStableKeys)
279     Вызывает PlatformIniFile.GetBool(TEXT("DevOptions.Shaders"), TEXT("bNeedsShaderStableKeys"), bNeedShaderStableKeys)
281     Объявляет — bool bNeedsDeterministicOrder = PackagingSettings->bDeterministicShaderCodeOrder;
282     Объявляет — FConfigFile PlatformGameIniFile;
283     Вызывает FConfigCacheIni::LoadLocalIniFile(PlatformGameIniFile, TEXT("Game"), true, *TargetPlatform->IniPlatformName())
284     Вызывает PlatformGameIniFile.GetBool(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("bDeterministicShaderCodeOrder"), bNeedsDeterministicOrder)
286     Объявляет — TArray<FName> ShaderFormats;
287     Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
288     Объявляет — TArray<FShaderLibraryCooker::FShaderFormatDescriptor> ShaderFormatsWithStableKeys;
289     Перебор — for (FName& Format : ShaderFormats)
291       Объявляет — FShaderLibraryCooker::FShaderFormatDescriptor NewDesc;
292       Записывает в NewDesc.ShaderFormat значение Format
293       Записывает в NewDesc.bNeedsStableKeys значение bNeedShaderStableKeys
294       Записывает в NewDesc.bNeedsDeterministicOrder значение bNeedsDeterministicOrder
295       Вызывает ShaderFormatsWithStableKeys.Push(NewDesc)
298     Если (ShaderFormats.Num() > 0)
300       Вызывает FShaderLibraryCooker::CookShaderFormats(ShaderFormatsWithStableKeys)
304   Если (CookDirector)
306     Вызывает CookDirector->Register(new UE::Cook::FShaderLibraryCollector())
308   Иначе
308     Если (CookWorkerClient)
310       Вызывает CookWorkerClient->Register(new UE::Cook::FShaderLibraryCollector())
314 Если (CookDirector)
316   Вызывает CookDirector->Register(new FShaderStatsAggregator(FShaderStatsAggregator::EMode::Director))
318 Иначе
318   Если (CookWorkerClient)
320     Вызывает CookWorkerClient->Register(new FShaderStatsAggregator(FShaderStatsAggregator::EMode::Worker))
```

<a id="sym-1123107"></a>

## UCookOnTheFlyServer::BeginCookFinishShaderCodeLibrary

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 324 · function

```
void UCookOnTheFlyServer::BeginCookFinishShaderCodeLibrary(FBeginCookContext & BeginContext)
```

AST · строки 324–352

```
326 Вызывает UE_SCOPED_COOKTIMER(BeginCookFinishShaderCodeLibrary)
327 Вызывает check(IsDirectorCookByTheBook())
331 Объявляет — bool bIsCookWorker = IsCookWorkerMode();
332 Если (!bIsCookWorker)
334   Вызывает GenerateAutogenShaderHeadersForAllShaderFormats(BeginContext.TargetPlatforms)
338 Если (!bIsCookWorker && !IsCookingDLC() && !EnumHasAnyFlags(CookByTheBookOptions->StartupOptions, ECookByTheBookOptions::ForceDisableSaveGlobalShaders))
340   Вызывает OpenGlobalShaderLibrary()
343   Вызывает SaveGlobalShaderMapFiles(BeginContext.TargetPlatforms, ODSCRecompileCommand::Changed)
345   Вызывает SaveAndCloseGlobalShaderLibrary()
349 Объявляет — FString LibraryName = GetProjectShaderLibraryName();
350 Вызывает check(!LibraryName.IsEmpty())
351 Вызывает OpenShaderLibrary(LibraryName)
```

<a id="sym-1123108"></a>

## UCookOnTheFlyServer::RegisterShaderChunkDataGenerator

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 354 · function

```
void UCookOnTheFlyServer::RegisterShaderChunkDataGenerator()
```

AST · строки 354–365

```
356 Вызывает check(!IsCookWorkerMode())
358 Объявляет — FString LibraryName = GetProjectShaderLibraryName();
359 Перебор — for (const ITargetPlatform* TargetPlatform : PlatformManager->GetSessionPlatforms())
361   Объявляет — FAssetRegistryGenerator& RegistryGenerator = *(PlatformManager->GetPlatformData(TargetPlatform)->RegistryGenerator);
362   Вызывает RegistryGenerator.RegisterChunkDataGenerator(MakeShared<FShaderLibraryChunkDataGenerator>(*this, TargetPlatform))
363   Вызывает RegistryGenerator.RegisterChunkDataGenerator(MakeShared<FPipelineCacheChunkDataGenerator>(TargetPlatform, LibraryName))
```

<a id="sym-1123109"></a>

## UCookOnTheFlyServer::GetProjectShaderLibraryName

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 367 · function

```
FString UCookOnTheFlyServer::GetProjectShaderLibraryName() const
```

AST · строки 367–392

```
369 Объявляет — static FString ShaderLibraryName = [this]() { FString OverrideShaderLibraryName; if (FParse::Value(FCommandLine::Get(), TEXT("OverrideShaderLibraryName="), OverrideShaderLibraryName)) { return OverrideShaderLibraryName; } if (!IsCookingDLC()) { FString Result = FApp::GetProjectName(); if (Result.IsEmpty()) { Result = TEXT("UnrealGame"); } return Result; } else { return CookByTheBookOptions->DlcName; } }();
391 Возвращает ShaderLibraryName
```

<a id="sym-1123110"></a>

## UCookOnTheFlyServer::GetProjectShaderLibraryName::__anon025806bd0102

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 370 · function

```
UCookOnTheFlyServer::GetProjectShaderLibraryName::__anon025806bd0102()
```

Лямбда AST · строки 370–390

```
369 Захват лямбды — [this]
371 Объявляет — FString OverrideShaderLibraryName;
372 Если (FParse::Value(FCommandLine::Get(), TEXT("OverrideShaderLibraryName="), OverrideShaderLibraryName))
374   Возвращает OverrideShaderLibraryName
377 Если (!IsCookingDLC())
379   Объявляет — FString Result = FApp::GetProjectName();
380   Если (Result.IsEmpty())
382     Записывает в Result значение TEXT("UnrealGame")
384   Возвращает Result
386 Иначе
388   Возвращает CookByTheBookOptions->DlcName
```

<a id="sym-1123111"></a>

## GenerateShaderCodeLibraryName

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 394 · function

```
FString GenerateShaderCodeLibraryName(const FString & Name,bool bIsLegacyIterativeSharedBuild)
```

AST · строки 394–398

```
396 Объявляет — FString ActualName = (!bIsLegacyIterativeSharedBuild) ? Name : Name + TEXT("_SC");
397 Возвращает ActualName
```

<a id="sym-1123112"></a>

## UCookOnTheFlyServer::OpenGlobalShaderLibrary

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 400 · function

```
void UCookOnTheFlyServer::OpenGlobalShaderLibrary()
```

AST · строки 400–411

```
402 Объявляет — const bool bCacheShaderLibraries = IsUsingShaderCodeLibrary();
403 Если (bCacheShaderLibraries)
405   Объявляет — const TCHAR* GlobalShaderLibName = TEXT("Global");
406   Объявляет — FString ActualName = GenerateShaderCodeLibraryName(GlobalShaderLibName, IsCookFlagSet(ECookInitializationFlags::LegacyIterativeSharedBuild));
409   Вызывает FShaderLibraryCooker::BeginCookingLibrary(ActualName)
```

<a id="sym-1123113"></a>

## UCookOnTheFlyServer::OpenShaderLibrary

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 413 · function

```
void UCookOnTheFlyServer::OpenShaderLibrary(FString const & Name)
```

AST · строки 413–423

```
415 Объявляет — const bool bCacheShaderLibraries = IsUsingShaderCodeLibrary();
416 Если (bCacheShaderLibraries)
418   Объявляет — FString ActualName = GenerateShaderCodeLibraryName(Name, IsCookFlagSet(ECookInitializationFlags::LegacyIterativeSharedBuild));
421   Вызывает FShaderLibraryCooker::BeginCookingLibrary(ActualName)
```

<a id="sym-1123114"></a>

## UCookOnTheFlyServer::CreatePipelineCache

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 425 · function

```
void UCookOnTheFlyServer::CreatePipelineCache(const ITargetPlatform * TargetPlatform,const FString & LibraryName)
```

AST · строки 425–562

```
428 Объявляет — const FString TargetPlatformName = TargetPlatform->PlatformName();
429 Объявляет — TArray<FString>* SCLCSVPaths = OutSCLCSVPaths.Find(FName(TargetPlatformName));
430 Если (SCLCSVPaths && SCLCSVPaths->Num())
432   Объявляет — TArray<FName> ShaderFormats;
433   Вызывает TargetPlatform->GetAllTargetedShaderFormats(ShaderFormats)
434   Перебор — for (FName ShaderFormat : ShaderFormats)
436     Объявляет — const FString StablePCDir = FPaths::ProjectDir() / TEXT("Build") / TargetPlatform->IniPlatformName() / TEXT("PipelineCaches");
438     Объявляет — const FString StablePCBinary = StablePCDir / FString::Printf(TEXT("*%s_%s.spc"), *LibraryName, *ShaderFormat.ToString());
440     Объявляет — bool bBinaryStablePipelineCacheFilesFound = [&StablePCBinary]() { TArray<FString> ExpandedFiles; IFileManager::Get().FindFilesRecursive(ExpandedFiles, *FPaths::GetPath(StablePCBinary), *FPaths::GetCleanFilename(StablePCBinary), true, false, false); return ExpandedFiles.Num() > 0; }();
448     Объявляет — const FString StablePCTextual = StablePCDir / FString::Printf(TEXT("*%s_%s.stablepc.csv"), *LibraryName, *ShaderFormat.ToString());
449     Объявляет — const FString StablePCTextualCompressed = StablePCTextual + TEXT(".compressed");
451     Объявляет — bool bTextualStablePipelineCacheFilesFound = [&StablePCTextual, &StablePCTextualCompressed]() { TArray<FString> ExpandedFiles; IFileManager::Get().FindFilesRecursive(ExpandedFiles, *FPaths::GetPath(StablePCTextual), *FPaths::GetCleanFilename(StablePCTextual), true, false, false); IFileManager::Get().FindFilesRecursive(ExpandedFiles, *FPaths::GetPath(StablePCTextualCompressed), *FPaths::GetCleanFilename(StablePCTextualCompressed), true, false, false); return ExpandedFiles.Num() > 0; }();
460     Объявляет — static const IConsoleVariable* CVarIncludeComputePSOsDuringCook = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ShaderPipelineCacheTools.IncludeComputePSODuringCook"));
461     Объявляет — const bool bIncludeComputePSOsDuringCook = CVarIncludeComputePSOsDuringCook && CVarIncludeComputePSOsDuringCook->GetInt() >= 1;
462     Если (!bBinaryStablePipelineCacheFilesFound && !bTextualStablePipelineCacheFilesFound && !bIncludeComputePSOsDuringCook)
464       Вызывает UE_LOGF(LogCook, Display, "---- NOT Running UShaderPipelineCacheToolsCommandlet for platform %ls  shader format %ls, no files found at %ls, and either no stable keys or not including compute PSOs during the cook", *TargetPlatformName, *ShaderFormat.ToString(), *StablePCDir)
466     Иначе
468       Вызывает UE_LOGF(LogCook, Display, "---- Running UShaderPipelineCacheToolsCommandlet for platform %ls  shader format %ls", *TargetPlatformName, *ShaderFormat.ToString())
470       Объявляет — const FString OutFilename = FString::Printf(TEXT("%s_%s.stable.upipelinecache"), *LibraryName, *ShaderFormat.ToString());
471       Объявляет — const FString PCUncookedPath = FPaths::ProjectDir() / TEXT("Content") / TEXT("PipelineCaches") / TargetPlatform->IniPlatformName() / OutFilename;
473       Если (IFileManager::Get().FileExists(*PCUncookedPath))
475         Вызывает UE_LOGF(LogCook, Warning, "Deleting %ls, cooked data doesn't belong here.", *PCUncookedPath)
476         Вызывает IFileManager::Get().Delete(*PCUncookedPath, false, true)
479       Объявляет — const FString PCCookedPath = ConvertToFullSandboxPath(*PCUncookedPath, true);
480       Объявляет — const FString PCPath = PCCookedPath.Replace(TEXT("[Platform]"), *TargetPlatformName);
483       Объявляет — FString Args(TEXT("build "));
484       Если (bBinaryStablePipelineCacheFilesFound)
486         Обновляет Args операцией += с TEXT("\"")
487         Обновляет Args операцией += с StablePCBinary
488         Обновляет Args операцией += с TEXT("\" ")
490       Если (bTextualStablePipelineCacheFilesFound)
492         Обновляет Args операцией += с TEXT("\"")
493         Обновляет Args операцией += с StablePCTextual
494         Обновляет Args операцией += с TEXT("\" ")
497       Объявляет — int32 NumMatched = 0;
498       Цикл — for (int32 Index = 0; Index < SCLCSVPaths->Num(); Index++)
500         Если (!(*SCLCSVPaths)[Index].Contains(ShaderFormat.ToString()))
502           Переходит к следующей итерации — continue;
504         Операция — NumMatched++
505         Обновляет Args операцией += с TEXT(" ")
506         Обновляет Args операцией += с TEXT("\"")
507         Обновляет Args операцией += с (*SCLCSVPaths)[Index]
508         Обновляет Args операцией += с TEXT("\"")
510       Если (!NumMatched)
512         Вызывает UE_LOGF(LogCook, Warning, "Shader format %ls for platform %ls had stable pipeline cache files, but no stable keys files.", *ShaderFormat.ToString(), *TargetPlatformName)
513         Цикл — for (int32 Index = 0; Index < SCLCSVPaths->Num(); Index++)
515           Вызывает UE_LOGF(LogCook, Warning, "    stable keys file: %ls", *((*SCLCSVPaths)[Index]))
517         Переходит к следующей итерации — continue;
520       Обновляет Args операцией += с TEXT(" -chunkinfodir=\"")
521       Обновляет Args операцией += с ConvertToFullSandboxPath(FPaths::ProjectDir() / TEXT("Content"), true).Replace(TEXT("[Platform]"), *TargetPlatformName)
522       Обновляет Args операцией += с TEXT("\" ")
523       Обновляет Args операцией += с TEXT(" -library=")
524       Обновляет Args операцией += с LibraryName
525       Обновляет Args операцией += с TEXT(" ")
526       Обновляет Args операцией += с TEXT(" -platform=")
527       Обновляет Args операцией += с TargetPlatformName
528       Обновляет Args операцией += с TEXT(" ")
529       Обновляет Args операцией += с TEXT("\"")
530       Обновляет Args операцией += с PCPath
531       Обновляет Args операцией += с TEXT("\"")
532       Вызывает UE_LOGF(LogCook, Display, "  With Args: %ls", *Args)
534       Объявляет — int32 Result = UShaderPipelineCacheToolsCommandlet::StaticMain(Args);
536       Если (Result)
538         Вызывает LogCookerMessage(FString::Printf(TEXT("UShaderPipelineCacheToolsCommandlet failed %d"), Result), EMessageSeverity::Error)
540       Иначе
542         Вызывает UE_LOGF(LogCook, Display, "---- Done running UShaderPipelineCacheToolsCommandlet for platform %ls", *TargetPlatformName)
545         Если (IFileManager::Get().FileExists(*PCPath))
547           Объявляет — const FString RootPipelineCacheMetadataPath = GetMetadataDirectory() / TEXT("PipelineCaches");
548           Объявляет — const FString PipelineCacheMetadataPathSB = ConvertToFullSandboxPath(*RootPipelineCacheMetadataPath, true);
549           Объявляет — const FString PipelineCacheMetadataPath = PipelineCacheMetadataPathSB.Replace(TEXT("[Platform]"), *TargetPlatform->PlatformName());
550           Объявляет — const FString PipelineCacheMetadataFileName = PipelineCacheMetadataPath / OutFilename;
552           Вызывает UE_LOGF(LogCook, Display, "Copying the binary PSO cache file %ls to %ls.", *PCPath, *PipelineCacheMetadataFileName)
553           Если (IFileManager::Get().Copy(*PipelineCacheMetadataFileName, *PCPath) != COPY_OK)
555             Вызывает UE_LOGF(LogCook, Warning, "Failed to copy the binary PSO cache file %ls to %ls.", *PCPath, *PipelineCacheMetadataFileName)
```

<a id="sym-1123115"></a>

## UCookOnTheFlyServer::CreatePipelineCache::__anon025806bd0202

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 441 · function

```
UCookOnTheFlyServer::CreatePipelineCache::__anon025806bd0202()
```

Лямбда AST · строки 441–445

```
440 Захват лямбды — [&StablePCBinary]
442 Объявляет — TArray<FString> ExpandedFiles;
443 Вызывает IFileManager::Get().FindFilesRecursive(ExpandedFiles, *FPaths::GetPath(StablePCBinary), *FPaths::GetCleanFilename(StablePCBinary), true, false, false)
444 Возвращает ExpandedFiles.Num() > 0
```

<a id="sym-1123116"></a>

## UCookOnTheFlyServer::CreatePipelineCache::__anon025806bd0302

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 452 · function

```
UCookOnTheFlyServer::CreatePipelineCache::__anon025806bd0302()
```

Лямбда AST · строки 452–457

```
451 Захват лямбды — [&StablePCTextual, &StablePCTextualCompressed]
453 Объявляет — TArray<FString> ExpandedFiles;
454 Вызывает IFileManager::Get().FindFilesRecursive(ExpandedFiles, *FPaths::GetPath(StablePCTextual), *FPaths::GetCleanFilename(StablePCTextual), true, false, false)
455 Вызывает IFileManager::Get().FindFilesRecursive(ExpandedFiles, *FPaths::GetPath(StablePCTextualCompressed), *FPaths::GetCleanFilename(StablePCTextualCompressed), true, false, false)
456 Возвращает ExpandedFiles.Num() > 0
```

<a id="sym-1123117"></a>

## UCookOnTheFlyServer::SaveAndCloseGlobalShaderLibrary

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 564 · function

```
void UCookOnTheFlyServer::SaveAndCloseGlobalShaderLibrary()
```

AST · строки 564–581

```
566 Объявляет — const bool bCacheShaderLibraries = IsUsingShaderCodeLibrary();
567 Если (bCacheShaderLibraries)
569   Объявляет — const TCHAR* GlobalShaderLibName = TEXT("Global");
570   Объявляет — FString ActualName = GenerateShaderCodeLibraryName(GlobalShaderLibName, IsCookFlagSet(ECookInitializationFlags::LegacyIterativeSharedBuild));
573   Перебор — for (const ITargetPlatform* TargetPlatform : PlatformManager->GetSessionPlatforms())
575     Вызывает FinishPopulateShaderLibrary(TargetPlatform, GlobalShaderLibName, false /* bInitializeReferenceTracking */)
576     Вызывает SaveShaderLibrary(TargetPlatform, GlobalShaderLibName)
579   Вызывает FShaderLibraryCooker::EndCookingLibrary(ActualName)
```

<a id="sym-1123118"></a>

## UCookOnTheFlyServer::GetShaderLibraryPaths

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 583 · function

```
void UCookOnTheFlyServer::GetShaderLibraryPaths(const ITargetPlatform * TargetPlatform,FString & OutShaderCodeDir,FString & OutMetaDataPath,bool bUseProjectDirForDLC)
```

AST · строки 583–592

```
587 Объявляет — const FString BasePath = (!IsCookingDLC() || bUseProjectDirForDLC) ? FPaths::ProjectContentDir() : GetContentDirectoryForDLC();
588 Записывает в OutShaderCodeDir значение ConvertToFullSandboxPath(*BasePath, true, TargetPlatform->PlatformName())
590 Объявляет — const FString RootMetaDataPath = GetMetadataDirectory() / TEXT("PipelineCaches");
591 Записывает в OutMetaDataPath значение ConvertToFullSandboxPath(*RootMetaDataPath, true, *TargetPlatform->PlatformName())
```

<a id="sym-1123119"></a>

## UCookOnTheFlyServer::FinishPopulateShaderLibrary

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 594 · function

```
void UCookOnTheFlyServer::FinishPopulateShaderLibrary(const ITargetPlatform * TargetPlatform,const FString & Name,bool bInitializeReferenceTracking)
```

AST · строки 594–601

```
596 Объявляет — FString ShaderCodeDir;
597 Объявляет — FString MetaDataPath;
598 Вызывает GetShaderLibraryPaths(TargetPlatform, ShaderCodeDir, MetaDataPath)
600 Вызывает FShaderLibraryCooker::FinishPopulateShaderLibrary(TargetPlatform, Name, ShaderCodeDir, MetaDataPath, bInitializeReferenceTracking)
```

<a id="sym-1123120"></a>

## UCookOnTheFlyServer::PruneShaderLibrary

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 603 · function

```
void UCookOnTheFlyServer::PruneShaderLibrary(const ITargetPlatform * TargetPlatform,const FString & Name)
```

Передаёт управление FShaderLibraryCooker::PruneShaderLibrary с аргументами TargetPlatform, Name. Сам вызов записан как отдельная инструкция.

AST · строки 603–606

```
605 Вызывает FShaderLibraryCooker::PruneShaderLibrary(TargetPlatform, Name)
```

<a id="sym-1123121"></a>

## UCookOnTheFlyServer::SaveShaderLibrary

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 608 · function

```
void UCookOnTheFlyServer::SaveShaderLibrary(const ITargetPlatform * TargetPlatform,const FString & Name)
```

AST · строки 608–633

```
610 Объявляет — FString ShaderCodeDir;
611 Объявляет — FString MetaDataPath;
612 Вызывает GetShaderLibraryPaths(TargetPlatform, ShaderCodeDir, MetaDataPath)
614 Объявляет — TArray<FString>& PlatformSCLCSVPaths = OutSCLCSVPaths.FindOrAdd(FName(TargetPlatform->PlatformName()));
615 Объявляет — FString ErrorString;
616 Объявляет — bool bHasData;
617 Объявляет — UE::Cook::EPackagingSystem PackagingSystem = IsUsingIoStore() ? UE::Cook::EPackagingSystem::IoStore : UE::Cook::EPackagingSystem::Loose;
619 Если (!FShaderLibraryCooker::SaveShaderLibraryWithoutChunking(TargetPlatform, Name, ShaderCodeDir, MetaDataPath, PlatformSCLCSVPaths, PackagingSystem, ErrorString, bHasData))
623   Вызывает LogCookerMessage(FString::Printf(TEXT("%s"), *ErrorString), EMessageSeverity::Error)
625 Иначе
625   Если (bHasData)
627     Перебор — for (const FString& Item : PlatformSCLCSVPaths)
629       Вызывает UE_LOGF(LogCook, Display, "Saved scl.csv %ls for platform %ls, %lld bytes", *Item, *TargetPlatform->PlatformName(), IFileManager::Get().FileSize(*Item))
```

<a id="sym-1123122"></a>

## UCookOnTheFlyServer::ShutdownShaderLibraryCookerAndCompilers

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 635 · function

```
void UCookOnTheFlyServer::ShutdownShaderLibraryCookerAndCompilers(const FString & ProjectShaderLibraryName)
```

AST · строки 635–642

```
637 Объявляет — FString ActualLibraryName = GenerateShaderCodeLibraryName(ProjectShaderLibraryName, IsCookFlagSet(ECookInitializationFlags::LegacyIterativeSharedBuild));
639 Вызывает FShaderLibraryCooker::EndCookingLibrary(ActualLibraryName)
640 Вызывает FShaderLibraryCooker::Shutdown()
641 Вызывает ShutdownShaderCompilers(PlatformManager->GetSessionPlatforms())
```

<a id="sym-1123123"></a>

## UCookOnTheFlyServer::DumpShaderTypeStats

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 644 · function

```
void UCookOnTheFlyServer::DumpShaderTypeStats(const ITargetPlatform * TargetPlatform,const FString & PlatformNameString)
```

AST · строки 644–668

```
646 Объявляет — using namespace UE::Cook;
648 Объявляет — auto GetCookStatus = [this, TargetPlatform] (FName AssetName, bool& bOutImplemented, bool& bOutReferenced, bool& bOutRecooked) { bOutImplemented = true; bOutReferenced = false; bOutRecooked = false; FPackageData* PackageData = PackageDatas->FindPackageDataByPackageName(AssetName); if (!PackageData) { return; } FPackagePlatformData& PlatformData = PackageData->FindOrAddPlatformData(TargetPlatform); bOutReferenced = PlatformData.IsCookSucceeded(); bOutRecooked = !PlatformData.IsIncrementallySkipped(); };
664 Вызывает FShaderLibraryCooker::DumpShaderTypeStats( GShaderCompilingManager->GetAbsoluteShaderDebugInfoDirectory(), ConvertToFullSandboxPath(GetMetadataDirectory(), true, PlatformNameString), GetCookStatus)
```

<a id="sym-1123124"></a>

## UCookOnTheFlyServer::DumpShaderTypeStats::__anon025806bd0402

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 650 · function

```
UCookOnTheFlyServer::DumpShaderTypeStats::__anon025806bd0402(FName AssetName, bool& bOutImplemented, bool& bOutReferenced, bool& bOutRecooked)
```

Лямбда AST · строки 650–663

```
648 Захват лямбды — [this, TargetPlatform]
651 Записывает в bOutImplemented значение true
652 Записывает в bOutReferenced значение false
653 Записывает в bOutRecooked значение false
655 Объявляет — FPackageData* PackageData = PackageDatas->FindPackageDataByPackageName(AssetName);
656 Если (!PackageData)
658   Завершает вызов без значения
660 Объявляет — FPackagePlatformData& PlatformData = PackageData->FindOrAddPlatformData(TargetPlatform);
661 Записывает в bOutReferenced значение PlatformData.IsCookSucceeded()
662 Записывает в bOutRecooked значение !PlatformData.IsIncrementallySkipped()
```

<a id="sym-1123125"></a>

## UCookOnTheFlyServer::RecompileChangedShaders

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.cpp, строка 670 · function

```
bool UCookOnTheFlyServer::RecompileChangedShaders(const TArray<const ITargetPlatform * > & TargetPlatforms)
```

AST · строки 670–678

```
672 Объявляет — bool bShadersRecompiled = false;
673 Перебор — for (const ITargetPlatform* TargetPlatform : TargetPlatforms)
675   Обновляет bShadersRecompiled операцией |= с RecompileChangedShadersForPlatform(TargetPlatform->PlatformName())
677 Возвращает bShadersRecompiled
```

<a id="sym-1123126"></a>

## UE::Cook::TickShaderCompilingManager

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 21 · prototype

```
void UE::Cook::TickShaderCompilingManager(UE::Cook::FTickStackData & StackData)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123094)

<a id="sym-1123127"></a>

## UE::Cook::FShaderLibraryCollector::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 27 · prototype

```
FGuid UE::Cook::FShaderLibraryCollector::GetMessageType() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123137)

<a id="sym-1123128"></a>

## UE::Cook::FShaderLibraryCollector::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 28 · prototype

```
const TCHAR * UE::Cook::FShaderLibraryCollector::GetDebugName() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123138)

<a id="sym-1123129"></a>

## UE::Cook::FShaderLibraryCollector::ClientTick

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 30 · prototype

```
void UE::Cook::FShaderLibraryCollector::ClientTick(FMPCollectorClientTickContext & Context)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123098)

<a id="sym-1123130"></a>

## UE::Cook::FShaderLibraryCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 31 · prototype

```
void UE::Cook::FShaderLibraryCollector::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123099)

<a id="sym-1123131"></a>

## UE::Cook::FShaderLibraryCookArtifact::FShaderLibraryCookArtifact

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 41 · prototype

```
UE::Cook::FShaderLibraryCookArtifact::FShaderLibraryCookArtifact(UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123100)

<a id="sym-1123132"></a>

## UE::Cook::FShaderLibraryCookArtifact::GetArtifactName

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 42 · prototype

```
FString UE::Cook::FShaderLibraryCookArtifact::GetArtifactName() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123101)

<a id="sym-1123133"></a>

## UE::Cook::FShaderLibraryCookArtifact::OnFullRecook

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 43 · prototype

```
void UE::Cook::FShaderLibraryCookArtifact::OnFullRecook(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123102)

<a id="sym-1123134"></a>

## UE::Cook::FShaderLibraryCookArtifact::UpdateOplogPackages

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 44 · prototype

```
void UE::Cook::FShaderLibraryCookArtifact::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123104)

<a id="sym-1123135"></a>

## UE::Cook::FShaderLibraryCookArtifact::CleanIntermediateFiles

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 46 · prototype

```
void UE::Cook::FShaderLibraryCookArtifact::CleanIntermediateFiles(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123103)

<a id="sym-1123136"></a>

## UE::Cook::CVarControl::UpdateShaderCookingCVars

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 57 · prototype

```
void UE::Cook::CVarControl::UpdateShaderCookingCVars(ITargetPlatformManagerModule * TPM,int32 CookTimeCVarControl,const ITargetPlatform * Platform,FName PlatformName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123096)

<a id="sym-1123137"></a>

## UE::Cook::FShaderLibraryCollector::GetMessageType

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 70 · function

```
FGuid UE::Cook::FShaderLibraryCollector::GetMessageType() const
```

AST · строки 70–73

```
72 Возвращает MessageType
```

<a id="sym-1123138"></a>

## UE::Cook::FShaderLibraryCollector::GetDebugName

Source/Editor/UnrealEd/Private/Cooker/ShaderLibraryCooking.h, строка 75 · function

```
const TCHAR * UE::Cook::FShaderLibraryCollector::GetDebugName() const
```

Возвращает результат TEXT с аргументами "FShaderLibraryCollector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает TEXT("FShaderLibraryCollector")
```

<a id="sym-1123139"></a>

## UE::Cook::FStallDetector::IsStalled

Source/Editor/UnrealEd/Private/Cooker/StallDetector.cpp, строка 13 · function

```
bool UE::Cook::FStallDetector::IsStalled(int32 NewPackageCooked,int32 NewPackageInProgress)
```

AST · строки 13–33

```
16 Вызывает StalledPackageCooked.Update(NewPackageCooked)
17 Если (StalledPackageCooked.StalledIterationCount < UE::Cook::StalledIterationLimitPackageCooked)
19   Возвращает false
23 Вызывает StalledPackageInProgress.Update(NewPackageInProgress)
26 Если (StalledPackageInProgress.StalledIterationCount < UE::Cook::StalledIterationLimitPackageInProgress || StalledPackageInProgress.Value == 0)
28   Возвращает false
32 Возвращает true
```

<a id="sym-1123140"></a>

## UE::Cook::FStallDetector::IsStalled

Source/Editor/UnrealEd/Private/Cooker/StallDetector.h, строка 17 · prototype

```
bool UE::Cook::FStallDetector::IsStalled(int32 NewPackageCooked,int32 NewPackageInProgress)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123139)

<a id="sym-1123141"></a>

## UE::Cook::FStalledIterationCounter::FStalledIterationCounter

Source/Editor/UnrealEd/Private/Cooker/StalledIterationCounter.cpp, строка 8 · function

```
UE::Cook::FStalledIterationCounter::FStalledIterationCounter()
```

AST · строки 8–11

```
9 Инициализирует — : Value(0) , StalledIterationCount(0)
11 Пустое тело функции.
```

<a id="sym-1123142"></a>

## UE::Cook::FStalledIterationCounter::Update

Source/Editor/UnrealEd/Private/Cooker/StalledIterationCounter.cpp, строка 13 · function

```
void UE::Cook::FStalledIterationCounter::Update(int32 NewValue)
```

AST · строки 13–22

```
15 Если (Value != NewValue)
17   Записывает в Value значение NewValue
18   Записывает в StalledIterationCount значение 0
21 Операция — ++StalledIterationCount
```

<a id="sym-1123143"></a>

## UE::Cook::FStalledIterationCounter::FStalledIterationCounter

Source/Editor/UnrealEd/Private/Cooker/StalledIterationCounter.h, строка 16 · prototype

```
UE::Cook::FStalledIterationCounter::FStalledIterationCounter()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123141)

<a id="sym-1123144"></a>

## UE::Cook::FStalledIterationCounter::Update

Source/Editor/UnrealEd/Private/Cooker/StalledIterationCounter.h, строка 17 · prototype

```
void UE::Cook::FStalledIterationCounter::Update(int32 NewValue)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123142)

<a id="sym-1123145"></a>

## TTypedBlockAllocatorBase::SetMinBlockSize

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 33 · prototype

```
void TTypedBlockAllocatorBase::SetMinBlockSize(int32 BlockSize)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123175)

Комментарий исходника

```
Set the MinimumBlockSize. Default is 1024. All new blocks will be this size or larger.
```

<a id="sym-1123146"></a>

## TTypedBlockAllocatorBase::GetMinBlockSize

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 34 · prototype

```
int32 TTypedBlockAllocatorBase::GetMinBlockSize() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123176)

<a id="sym-1123147"></a>

## TTypedBlockAllocatorBase::SetMaxBlockSize

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 40 · prototype

```
void TTypedBlockAllocatorBase::SetMaxBlockSize(int32 BlockSize)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123177)

Комментарий исходника

```
Set the MaximumBlockSize. Default is 65536. New blocks added by Alloc will be this size or
less (ignored if MaximumBlockSize < MinimumBlockSize). Blocks added by Reserve are not
limited by MaximumBlockSize.
```

<a id="sym-1123148"></a>

## TTypedBlockAllocatorBase::GetMaxBlockSize

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 41 · prototype

```
int32 TTypedBlockAllocatorBase::GetMaxBlockSize() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123178)

<a id="sym-1123149"></a>

## TTypedBlockAllocatorBase::Alloc

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 44 · prototype

```
ElementType * TTypedBlockAllocatorBase::Alloc()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123179)

Комментарий исходника

```
Return the memory for an Element without calling a constructor.
```

<a id="sym-1123150"></a>

## TTypedBlockAllocatorBase::Free

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 49 · prototype

```
void TTypedBlockAllocatorBase::Free(ElementType * Element)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123181)

Комментарий исходника

```
Make the memory for an Element returned from Alloc or Construct available again to Alloc.
Does not call the ElementType destructor. Does not return the memory to the inner allocator.
```

<a id="sym-1123151"></a>

## TTypedBlockAllocatorBase::NewElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 52 · prototype

```
ElementType * TTypedBlockAllocatorBase::NewElement(ArgsType &&...Args)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123182)

Комментарий исходника

```
Allocate an Element and call constructor with the given arguments.
```

<a id="sym-1123152"></a>

## TTypedBlockAllocatorBase::DeleteElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 54 · prototype

```
void TTypedBlockAllocatorBase::DeleteElement(ElementType * Element)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123183)

Комментарий исходника

```
Call destructor on the given element and call Free on its memory.
```

<a id="sym-1123153"></a>

## TTypedBlockAllocatorBase::EnumerateAllocations

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 61 · prototype

```
void TTypedBlockAllocatorBase::EnumerateAllocations(CallbackType && Callback)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123185)

Комментарий исходника

```
Call the given Callback on every element that has been returned from Alloc. Not valid to call if any
elements have been Freed because it is too expensive to prevent calling the Callback on the freed elements.
```

<a id="sym-1123154"></a>

## TTypedBlockAllocatorBase::ReserveDelta

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 71 · prototype

```
void TTypedBlockAllocatorBase::ReserveDelta(int32 AllocationCount,int32 InMaxBlockSize=0)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123187)

Комментарий исходника

```
Allocate enough memory from the inner allocator to ensure that AllocationCount more calls to Alloc can be made
without further calls to the inner allocator.

@param AllocationCount The number of future calls to Alloc that should reserved.
@param InMaxBlockSize If non-zero, the maximum capacity of any Blocks allocated by ReserveDelta.
       If zero, MaxBlockSize is used.
```

<a id="sym-1123155"></a>

## TTypedBlockAllocatorBase::Empty

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 77 · prototype

```
void TTypedBlockAllocatorBase::Empty()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123189)

Комментарий исходника

```
Release all allocated memory. For performance, Empty does not require that allocations have been destructed
or freed; caller is responsible for calling any necessary ElementType destructors and for dropping all
references to the allocated ElementTypes.
```

<a id="sym-1123156"></a>

## TTypedBlockAllocatorBase::FAllocationBlock::FAllocationBlock

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 82 · prototype

```
TTypedBlockAllocatorBase::FAllocationBlock::FAllocationBlock(int32 InCapacity)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123191)

<a id="sym-1123157"></a>

## TTypedBlockAllocatorBase::BaseAlloc

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 89 · prototype

```
ElementType * TTypedBlockAllocatorBase::BaseAlloc()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123180)

<a id="sym-1123158"></a>

## TTypedBlockAllocatorBase::BaseEnumerateAllocations

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 91 · prototype

```
void TTypedBlockAllocatorBase::BaseEnumerateAllocations(CallbackType && Callback)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123186)

<a id="sym-1123159"></a>

## TTypedBlockAllocatorBase::BaseReserveDelta

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 92 · prototype

```
void TTypedBlockAllocatorBase::BaseReserveDelta(int32 AllocationCount,int32 InMaxBlockSize,int32 NumAvailableOnFreeList)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123188)

<a id="sym-1123160"></a>

## TTypedBlockAllocatorBase::BaseEmpty

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 93 · prototype

```
void TTypedBlockAllocatorBase::BaseEmpty()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123190)

<a id="sym-1123161"></a>

## TTypedBlockAllocatorBase::CallDestructorInternal

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 94 · prototype

```
void TTypedBlockAllocatorBase::CallDestructorInternal(ElementType * Element)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123184)

<a id="sym-1123162"></a>

## TTypedBlockAllocatorFreeList::Alloc

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 117 · prototype

```
ElementType * TTypedBlockAllocatorFreeList::Alloc()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123192)

<a id="sym-1123163"></a>

## TTypedBlockAllocatorFreeList::Free

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 118 · prototype

```
void TTypedBlockAllocatorFreeList::Free(ElementType * Element)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123193)

<a id="sym-1123164"></a>

## TTypedBlockAllocatorFreeList::NewElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 119 · prototype

```
ElementType * TTypedBlockAllocatorFreeList::NewElement(ArgsType &&...Args)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123194)

<a id="sym-1123165"></a>

## TTypedBlockAllocatorFreeList::DeleteElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 120 · prototype

```
void TTypedBlockAllocatorFreeList::DeleteElement(ElementType * Element)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123195)

<a id="sym-1123166"></a>

## TTypedBlockAllocatorFreeList::ReserveDelta

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 121 · prototype

```
void TTypedBlockAllocatorFreeList::ReserveDelta(int32 AllocationCount,int32 InMaxBlockSize=0)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123196)

<a id="sym-1123167"></a>

## TTypedBlockAllocatorFreeList::Empty

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 122 · prototype

```
void TTypedBlockAllocatorFreeList::Empty()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123197)

<a id="sym-1123168"></a>

## TTypedBlockAllocatorResetList::~TTypedBlockAllocatorResetList

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 149 · prototype

```
TTypedBlockAllocatorResetList::~TTypedBlockAllocatorResetList()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123198)

<a id="sym-1123169"></a>

## TTypedBlockAllocatorResetList::Free

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 151 · prototype

```
void TTypedBlockAllocatorResetList::Free(ElementType * Element)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123201)

<a id="sym-1123170"></a>

## TTypedBlockAllocatorResetList::NewElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 152 · prototype

```
ElementType * TTypedBlockAllocatorResetList::NewElement(ArgsType &&...Args)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123202)

<a id="sym-1123171"></a>

## TTypedBlockAllocatorResetList::ReserveDelta

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 153 · prototype

```
void TTypedBlockAllocatorResetList::ReserveDelta(int32 AllocationCount,int32 InMaxBlockSize=0)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123203)

<a id="sym-1123172"></a>

## TTypedBlockAllocatorResetList::Empty

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 154 · prototype

```
void TTypedBlockAllocatorResetList::Empty()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123204)

<a id="sym-1123173"></a>

## TTypedBlockAllocatorResetList::Alloc

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 157 · prototype

```
ElementType * TTypedBlockAllocatorResetList::Alloc()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123199)

<a id="sym-1123174"></a>

## TTypedBlockAllocatorResetList::ReallocFreeList

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 159 · prototype

```
void TTypedBlockAllocatorResetList::ReallocFreeList(int32 NewCapacity)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123200)

<a id="sym-1123175"></a>

## TTypedBlockAllocatorBase::SetMinBlockSize

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 177 · function

```
void TTypedBlockAllocatorBase::SetMinBlockSize(int32 BlockSize)
```

AST · строки 177–181

```
179 Вызывает check(BlockSize >= 0)
180 Записывает в MinBlockSize значение FMath::Max(BlockSize, 1)
```

<a id="sym-1123176"></a>

## TTypedBlockAllocatorBase::GetMinBlockSize

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 184 · function

```
int32 TTypedBlockAllocatorBase::GetMinBlockSize() const
```

AST · строки 184–187

```
186 Возвращает MinBlockSize
```

<a id="sym-1123177"></a>

## TTypedBlockAllocatorBase::SetMaxBlockSize

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 190 · function

```
void TTypedBlockAllocatorBase::SetMaxBlockSize(int32 BlockSize)
```

AST · строки 190–194

```
192 Вызывает check(BlockSize >= 0)
193 Записывает в MaxBlockSize значение BlockSize
```

<a id="sym-1123178"></a>

## TTypedBlockAllocatorBase::GetMaxBlockSize

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 197 · function

```
int32 TTypedBlockAllocatorBase::GetMaxBlockSize() const
```

AST · строки 197–200

```
199 Возвращает MaxBlockSize
```

<a id="sym-1123179"></a>

## TTypedBlockAllocatorBase::Alloc

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 203 · function

```
ElementType * TTypedBlockAllocatorBase::Alloc()
```

Возвращает результат BaseAlloc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает BaseAlloc()
```

<a id="sym-1123180"></a>

## TTypedBlockAllocatorBase::BaseAlloc

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 209 · function

```
ElementType * TTypedBlockAllocatorBase::BaseAlloc()
```

AST · строки 209–239

```
211 Объявляет — ElementType* Result = nullptr;
212 Объявляет — FAllocationBlock* Block = nullptr;
213 Цикл — for (; NextBlock < Blocks.Num(); ++NextBlock)
215   Если (Blocks[NextBlock].NextIndex < Blocks[NextBlock].Capacity)
217     Записывает в Block значение &Blocks[NextBlock]
218     Выходит из ближайшего цикла или switch — break;
222 Если (!Block)
224   Вызывает check(NextBlock == Blocks.Num())
226   Объявляет — int32 BlockCapacity = FMath::Max(NumAllocations, MinBlockSize);
227   Если (MaxBlockSize > MinBlockSize)
229     Записывает в BlockCapacity значение FMath::Min(BlockCapacity, MaxBlockSize)
231   Записывает в Block значение &Blocks.Emplace_GetRef(BlockCapacity)
234 Записывает в Result значение Block->Elements[Block->NextIndex].GetTypedPtr()
235 Операция — ++Block->NextIndex
236 Операция — ++NumAllocations
238 Возвращает Result
```

<a id="sym-1123181"></a>

## TTypedBlockAllocatorBase::Free

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 242 · function

```
void TTypedBlockAllocatorBase::Free(ElementType * Element)
```

AST · строки 242–248

```
244 Вызывает check(NumAllocations > 0)
245 Операция — --NumAllocations
246 Операция — ++NumFreed
```

<a id="sym-1123182"></a>

## TTypedBlockAllocatorBase::NewElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 252 · function

```
ElementType * TTypedBlockAllocatorBase::NewElement(ArgsType &&...Args)
```

AST · строки 252–255

```
254 Возвращает new(Alloc()) ElementType(Forward<ArgsType>(Args)...)
```

<a id="sym-1123183"></a>

## TTypedBlockAllocatorBase::DeleteElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 258 · function

```
void TTypedBlockAllocatorBase::DeleteElement(ElementType * Element)
```

AST · строки 258–262

```
260 Вызывает CallDestructorInternal(Element)
261 Вызывает Free(Element)
```

<a id="sym-1123184"></a>

## TTypedBlockAllocatorBase::CallDestructorInternal

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 265 · function

```
void TTypedBlockAllocatorBase::CallDestructorInternal(ElementType * Element)
```

AST с фрагментами · строки 265–272

```
269 Операция — typedef ElementType TTypedBlockAllocatorDestructElementType;
270 Вызывает ((TTypedBlockAllocatorDestructElementType*)Element)-> TTypedBlockAllocatorDestructElementType::~TTypedBlockAllocatorDestructElementType()
```

<a id="sym-1123185"></a>

## TTypedBlockAllocatorBase::EnumerateAllocations

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 276 · function

```
void TTypedBlockAllocatorBase::EnumerateAllocations(CallbackType && Callback)
```

AST · строки 276–280

```
278 Вызывает checkf(NumFreed == 0, TEXT("It is invalid to call EnumerateAllocations after calling Free or Destruct."))
279 Вызывает BaseEnumerateAllocations(Forward<CallbackType>(Callback))
```

<a id="sym-1123186"></a>

## TTypedBlockAllocatorBase::BaseEnumerateAllocations

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 284 · function

```
void TTypedBlockAllocatorBase::BaseEnumerateAllocations(CallbackType && Callback)
```

AST · строки 284–295

```
286 Перебор — for (const FAllocationBlock& Block : Blocks)
288   Перебор — for (TTypeCompatibleBytes<ElementType>& Bytes : TArrayView<TTypeCompatibleBytes<ElementType>>(Block.Elements.Get(), Block.NextIndex))
291     Объявляет — ElementType* Element = Bytes.GetTypedPtr();
292     Вызывает Callback(Element)
```

<a id="sym-1123187"></a>

## TTypedBlockAllocatorBase::ReserveDelta

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 298 · function

```
void TTypedBlockAllocatorBase::ReserveDelta(int32 AllocationCount,int32 InMaxBlockSize)
```

Передаёт управление BaseReserveDelta с аргументами AllocationCount, InMaxBlockSize, 0. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает BaseReserveDelta(AllocationCount, InMaxBlockSize, 0)
```

<a id="sym-1123188"></a>

## TTypedBlockAllocatorBase::BaseReserveDelta

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 304 · function

```
void TTypedBlockAllocatorBase::BaseReserveDelta(int32 AllocationCount,int32 InMaxBlockSize,int32 NumAvailableOnFreeList)
```

AST · строки 304–344

```
307 Объявляет — int32 DeltaAllocationCount = AllocationCount - NumAvailableOnFreeList;
308 Перебор — for (const FAllocationBlock& Block : TConstArrayView<FAllocationBlock>(Blocks).RightChop(NextBlock))
310   Обновляет DeltaAllocationCount операцией -= с Block.Capacity - Block.NextIndex
312 Если (InMaxBlockSize == 0)
314   Записывает в InMaxBlockSize значение MaxBlockSize
316 Если (DeltaAllocationCount <= 0)
318   Завершает вызов без значения
324 Объявляет — int32 BlockCapacity = FMath::Max(DeltaAllocationCount, NumAllocations);
325 Записывает в BlockCapacity значение FMath::Max(BlockCapacity, MinBlockSize)
326 Если (InMaxBlockSize > MinBlockSize)
328   Записывает в BlockCapacity значение FMath::Min(BlockCapacity, InMaxBlockSize)
330 Вызывает Blocks.Emplace(BlockCapacity)
331 Обновляет DeltaAllocationCount операцией -= с BlockCapacity
333 Если (DeltaAllocationCount > 0)
336   Вызывает check(InMaxBlockSize > MinBlockSize)
337   Записывает в BlockCapacity значение InMaxBlockSize
338   Цикл с условием — while (DeltaAllocationCount > 0)
340     Вызывает Blocks.Emplace(BlockCapacity)
341     Обновляет DeltaAllocationCount операцией -= с BlockCapacity
```

<a id="sym-1123189"></a>

## TTypedBlockAllocatorBase::Empty

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 347 · function

```
void TTypedBlockAllocatorBase::Empty()
```

Передаёт управление BaseEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает BaseEmpty()
```

<a id="sym-1123190"></a>

## TTypedBlockAllocatorBase::BaseEmpty

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 353 · function

```
void TTypedBlockAllocatorBase::BaseEmpty()
```

AST · строки 353–359

```
355 Вызывает Blocks.Empty()
356 Записывает в NextBlock значение 0
357 Записывает в NumAllocations значение 0
358 Записывает в NumFreed значение 0
```

<a id="sym-1123191"></a>

## TTypedBlockAllocatorBase::FAllocationBlock::FAllocationBlock

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 362 · function

```
TTypedBlockAllocatorBase::FAllocationBlock::FAllocationBlock(int32 InCapacity)
```

Границы Ctags · строки 362–367

```
366 Пустое тело функции.
```

<a id="sym-1123192"></a>

## TTypedBlockAllocatorFreeList::Alloc

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 370 · function

```
ElementType * TTypedBlockAllocatorFreeList::Alloc()
```

AST · строки 370–383

```
372 Объявляет — ElementType* Result = nullptr;
373 Если (NumFreed > 0)
375   Вызывает check(FreeList)
376   Записывает в Result значение FreeList
377   Записывает в FreeList значение *reinterpret_cast<ElementType**>(FreeList)
378   Операция — ++NumAllocations
379   Операция — --NumFreed
380   Возвращает Result
382 Возвращает BaseAlloc()
```

<a id="sym-1123193"></a>

## TTypedBlockAllocatorFreeList::Free

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 386 · function

```
void TTypedBlockAllocatorFreeList::Free(ElementType * Element)
```

AST · строки 386–399

```
388 Если (sizeof(ElementType) <= sizeof(ElementType*))
390   Операция — static_assert(sizeof(ElementType) >= sizeof(ElementType*), "The FreeList is implemented by storing pointers within each freed element. To use the FreeList, elementsize must be >= pointer size.");
393 Вызывает check(NumAllocations > 0)
395 Записывает в *reinterpret_cast<ElementType**>(Element) значение FreeList
396 Записывает в FreeList значение Element
397 Операция — --NumAllocations
398 Операция — ++NumFreed
```

<a id="sym-1123194"></a>

## TTypedBlockAllocatorFreeList::NewElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 403 · function

```
ElementType * TTypedBlockAllocatorFreeList::NewElement(ArgsType &&...Args)
```

AST · строки 403–406

```
405 Возвращает new(Alloc()) ElementType(Forward<ArgsType>(Args)...)
```

<a id="sym-1123195"></a>

## TTypedBlockAllocatorFreeList::DeleteElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 409 · function

```
void TTypedBlockAllocatorFreeList::DeleteElement(ElementType * Element)
```

AST · строки 409–413

```
411 Вызывает CallDestructorInternal(Element)
412 Вызывает Free(Element)
```

<a id="sym-1123196"></a>

## TTypedBlockAllocatorFreeList::ReserveDelta

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 416 · function

```
void TTypedBlockAllocatorFreeList::ReserveDelta(int32 AllocationCount,int32 InMaxBlockSize)
```

Передаёт управление BaseReserveDelta с аргументами AllocationCount, InMaxBlockSize, NumFreed. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает BaseReserveDelta(AllocationCount, InMaxBlockSize, NumFreed)
```

<a id="sym-1123197"></a>

## TTypedBlockAllocatorFreeList::Empty

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 422 · function

```
void TTypedBlockAllocatorFreeList::Empty()
```

AST · строки 422–426

```
424 Вызывает BaseEmpty()
425 Записывает в FreeList значение nullptr
```

<a id="sym-1123198"></a>

## TTypedBlockAllocatorResetList::~TTypedBlockAllocatorResetList

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 430 · function

```
TTypedBlockAllocatorResetList::~TTypedBlockAllocatorResetList()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает Empty()
```

<a id="sym-1123199"></a>

## TTypedBlockAllocatorResetList::Alloc

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 436 · function

```
ElementType * TTypedBlockAllocatorResetList::Alloc()
```

AST · строки 436–451

```
438 Объявляет — ElementType* Result = nullptr;
439 Если (NumFreed > 0)
441   Вызывает check(FreeList)
442   Записывает в Result значение FreeList[--NumFreed]
443   Если (8 < NumFreed && NumFreed*2 < CapacityFreed)
445     Вызывает ReallocFreeList(NumFreed * 3 / 2)
447   Операция — ++NumAllocations
448   Возвращает Result
450 Возвращает BaseAlloc()
```

<a id="sym-1123200"></a>

## TTypedBlockAllocatorResetList::ReallocFreeList

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 454 · function

```
void TTypedBlockAllocatorResetList::ReallocFreeList(int32 NewCapacity)
```

AST · строки 454–460

```
456 Объявляет — TUniquePtr<ElementType* []> Copy = MakeUnique<ElementType* []>(NewCapacity);
457 Вызывает FMemory::Memcpy(Copy.Get(), FreeList.Get(), NumFreed * sizeof(ElementType*))
458 Записывает в FreeList значение MoveTemp(Copy)
459 Записывает в CapacityFreed значение NewCapacity
```

<a id="sym-1123201"></a>

## TTypedBlockAllocatorResetList::Free

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 463 · function

```
void TTypedBlockAllocatorResetList::Free(ElementType * Element)
```

AST · строки 463–472

```
465 Вызывает check(NumAllocations > 0)
466 Если (CapacityFreed == NumFreed)
468   Вызывает ReallocFreeList(NumFreed < 8 ? 8 : NumFreed * 3 / 2)
470 Записывает в FreeList[NumFreed++] значение Element
471 Операция — --NumAllocations
```

<a id="sym-1123202"></a>

## TTypedBlockAllocatorResetList::NewElement

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 476 · function

```
ElementType * TTypedBlockAllocatorResetList::NewElement(ArgsType &&...Args)
```

AST · строки 476–479

```
478 Возвращает new(Alloc()) ElementType(Forward<ArgsType>(Args)...)
```

<a id="sym-1123203"></a>

## TTypedBlockAllocatorResetList::ReserveDelta

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 482 · function

```
void TTypedBlockAllocatorResetList::ReserveDelta(int32 AllocationCount,int32 InMaxBlockSize)
```

Передаёт управление BaseReserveDelta с аргументами AllocationCount, InMaxBlockSize, NumFreed. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает BaseReserveDelta(AllocationCount, InMaxBlockSize, NumFreed)
```

<a id="sym-1123204"></a>

## TTypedBlockAllocatorResetList::Empty

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 488 · function

```
void TTypedBlockAllocatorResetList::Empty()
```

AST · строки 488–497

```
490 Вызывает BaseEnumerateAllocations([this](ElementType* Element) { CallDestructorInternal(Element); })
494 Вызывает BaseEmpty()
495 Вызывает FreeList.Reset()
496 Записывает в CapacityFreed значение 0
```

<a id="sym-1123205"></a>

## TTypedBlockAllocatorResetList::Empty::__anoneac166fe0102

Source/Editor/UnrealEd/Private/Cooker/TypedBlockAllocator.h, строка 491 · function

```
TTypedBlockAllocatorResetList::Empty::__anoneac166fe0102(ElementType* Element)
```

Лямбда AST · строки 491–493

```
490 Захват лямбды — [this]
492 Вызывает CallDestructorInternal(Element)
```

<a id="sym-1123206"></a>

## UE::Cook::GetExternalObjectsForPackageValidation

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 46 · function

```
TArray<FAssetData> UE::Cook::GetExternalObjectsForPackageValidation(const FName PackageName,const bool bIncludeActorPackages)
```

AST · строки 46–60

```
48 Объявляет — TArray<FAssetData> ExternalObjects;
49 Если (bIncludeActorPackages)
51   Объявляет — const FString ExternalActorsPathForWorld = ULevel::GetExternalActorsPath(PackageName.ToString());
52   Вызывает IAssetRegistry::GetChecked().GetAssetsByPath(*ExternalActorsPathForWorld, ExternalObjects, /*bRecursive*/true, /*bIncludeOnlyOnDiskAssets*/true)
54 Если (TArray<FAssetData> AssetsWithPackageAsOuter = UAssetRegistryHelpers::GetAssetsWithOuterForPaths({ PackageName }, PackageName, EAssetsWithOuterForPathsFlags::RecursivePaths | EAssetsWithOuterForPathsFlags::IncludeOnlyOnDiskAsset); !AssetsWithPackageAsOuter.IsEmpty())
57   Вызывает ExternalObjects.Append(MoveTemp(AssetsWithPackageAsOuter))
59 Возвращает ExternalObjects
```

<a id="sym-1123207"></a>

## UE::Cook::FValidationCookArtifact::FValidationCookArtifact

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 62 · function

```
UE::Cook::FValidationCookArtifact::FValidationCookArtifact(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 62–77

```
63 Инициализирует — : COTFS(InCOTFS) , CurrentBuildVersion(FApp::GetBuildVersion()) , bIsIncrementalExternalPackageValidationEnabled(Private::bIncrementalExternalPackageValidationEnabled)
68 Если (bIsIncrementalExternalPackageValidationEnabled && (COTFS.GetProcessType() != UE::Cook::EProcessType::SingleProcess || COTFS.GetCookType() != UE::Cook::ECookType::ByTheBook))
70   Вызывает UE_LOGF(LogCook, Warning, "Incremental external package validation was requested, but it is only supported by single-process cook-by-the-book cooks. Incremental external package validation will be disabled for this cook.")
71   Записывает в bIsIncrementalExternalPackageValidationEnabled значение false
74 Ветка препроцессора — #if ENABLE_COOK_STATS
75   Вызывает FCookStatsManager::CookStatsCallbacks.AddRaw(this, &FValidationCookArtifact::LogCookStats)
```

<a id="sym-1123208"></a>

## UE::Cook::FValidationCookArtifact::~FValidationCookArtifact

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 79 · function

```
UE::Cook::FValidationCookArtifact::~FValidationCookArtifact()
```

AST · строки 79–84

```
81 Ветка препроцессора — #if ENABLE_COOK_STATS
82   Вызывает FCookStatsManager::CookStatsCallbacks.RemoveAll(this)
```

<a id="sym-1123209"></a>

## UE::Cook::FValidationCookArtifact::GetArtifactName

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 86 · function

```
FString UE::Cook::FValidationCookArtifact::GetArtifactName() const
```

Возвращает результат TEXT с аргументами "validation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает TEXT("validation")
```

<a id="sym-1123210"></a>

## UE::Cook::FValidationCookArtifact::CalculateCurrentSettings

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 91 · function

```
FConfigFile UE::Cook::FValidationCookArtifact::CalculateCurrentSettings(ICookInfo & CookInfo,const ITargetPlatform * TargetPlatform)
```

AST · строки 91–104

```
94 Объявляет — FArtifactData& PlatformArtifactData = PerPlatformData.Add(TargetPlatform);
95 Записывает в PlatformArtifactData.Filename значение FPaths::Combine(CookInfo.GetCookMetadataOutputFolder(TargetPlatform), TEXTVIEW("ValidationCookArtifact.json"))
97 Ветка препроцессора — #if ENABLE_COOK_STATS
98   Вызывает PerPlatformMetrics.Add(TargetPlatform)
103 Возвращает FConfigFile()
```

<a id="sym-1123211"></a>

## UE::Cook::FValidationCookArtifact::CompareSettings

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 106 · function

```
void UE::Cook::FValidationCookArtifact::CompareSettings(UE::Cook::Artifact::FCompareSettingsContext & Context)
```

AST · строки 106–133

```
108 Объявляет — const ITargetPlatform* TargetPlatform = Context.GetTargetPlatform();
109 Объявляет — FArtifactData& PlatformArtifactData = PerPlatformData.FindChecked(TargetPlatform);
113 Если (LoadCookArtifactFile(Context, PlatformArtifactData))
115   Вызывает UE_LOGF(LogCook, Display, "CookArtifact '%ls' loaded.", *PlatformArtifactData.Filename)
118 Если (IsAssetValidationEnabledForCook())
120   Если (Private::bIncrementalValidationRequiresSameBuildVersion && PlatformArtifactData.LastAssetValidationBuildVersion != CurrentBuildVersion)
122     Вызывает UE_LOGF(LogCook, Display, "CookArtifact '%ls' invalidated cook because IncrementalValidationRequiresSameBuildVersion is true and LastAssetValidationBuildVersion != CurrentBuildVersion (old: '%ls', new: '%ls').", *PlatformArtifactData.Filename, *PlatformArtifactData.LastAssetValidationBuildVersion, *CurrentBuildVersion)
124     Вызывает Context.RequestFullRecook(true)
125     Завершает вызов без значения
128   Если (!bIsIncrementalExternalPackageValidationEnabled)
130     Вызывает PlatformArtifactData.PackageValidationCache.Empty()
```

<a id="sym-1123212"></a>

## UE::Cook::FValidationCookArtifact::OnInvalidate

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 135 · function

```
void UE::Cook::FValidationCookArtifact::OnInvalidate(const ITargetPlatform * TargetPlatform)
```

Передаёт управление InvalidateCache с аргументами TargetPlatform. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает InvalidateCache(TargetPlatform)
```

<a id="sym-1123213"></a>

## UE::Cook::FValidationCookArtifact::OnFullRecook

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 140 · function

```
void UE::Cook::FValidationCookArtifact::OnFullRecook(const ITargetPlatform * TargetPlatform)
```

Передаёт управление InvalidateCache с аргументами TargetPlatform. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает InvalidateCache(TargetPlatform)
```

<a id="sym-1123214"></a>

## UE::Cook::FValidationCookArtifact::UpdateOplogPackages

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 145 · function

```
void UE::Cook::FValidationCookArtifact::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

AST · строки 145–196

```
147 Объявляет — const ITargetPlatform* TargetPlatform = Context.GetTargetPlatform();
148 Объявляет — FArtifactData& PlatformArtifactData = PerPlatformData.FindChecked(TargetPlatform);
152 Объявляет — const TMap<FName, UE::Cook::Artifact::FOplogPackageData>& OplogPackages = Context.GetOplogPackages();
153 Цикл — for (auto It = PlatformArtifactData.PackageValidationCache.CreateIterator(); It; ++It)
155   Если (!OplogPackages.Contains(It->Key))
158     Вызывает It.RemoveCurrent()
159     Переходит к следующей итерации — continue;
162 Ветка препроцессора — #if ENABLE_COOK_STATS
163   Если (IsAssetValidationEnabledForCook())
165     Объявляет — FPackageValidationMetrics& PlatformMetrics = PerPlatformMetrics.FindChecked(TargetPlatform);
166     Перебор — for (const TTuple<FName, UE::Cook::Artifact::FOplogPackageData>& OplogPackagePair : OplogPackages)
171       Если (OplogPackagePair.Value.WasIncrementallySkipped() && !FPackageName::IsVersePackage(FNameBuilder(OplogPackagePair.Key)))
173         Объявляет — const int32 NumExternalPackages = GetExternalObjectsForPackageValidation(OplogPackagePair.Key).Num();
174         Обновляет PlatformMetrics.NumTotalPackages операцией += с NumExternalPackages + 1
175         Обновляет PlatformMetrics.NumPackagesSkipped операцией += с NumExternalPackages + 1
183 Если (IsAssetValidationEnabledForCook())
185   Записывает в PlatformArtifactData.LastAssetValidationBuildVersion значение CurrentBuildVersion
188 Если (SaveCookArtifactFile(PlatformArtifactData))
190   Вызывает UE_LOGF(LogCook, Display, "CookArtifact '%ls' saved.", *PlatformArtifactData.Filename)
192 Иначе
194   Вызывает UE_LOGF(LogCook, Warning, "CookArtifact '%ls' failed to save.", *PlatformArtifactData.Filename)
```

<a id="sym-1123215"></a>

## UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 198 · function

```
void UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate(const FName PackageName,TArray<FAssetData> & InOutExternalPackages,const bool bUpdateCache)
```

AST · строки 198–337

```
200 Если (PerPlatformData.IsEmpty())
202   Завершает вызов без значения
205 Объявляет — auto TrackValidationMetrics = [this, InitialNumExternalPackages = InOutExternalPackages.Num(), &InOutExternalPackages]() { #if ENABLE_COOK_STATS const int32 NumSkippedExternalPackages = InitialNumExternalPackages - InOutExternalPackages.Num(); for (TTuple<const ITargetPlatform*, FPackageValidationMetrics>& PerPlatformMetricsPair : PerPlatformMetrics) { FPackageValidationMetrics& PlatformMetrics = PerPlatformMetricsPair.Value; PlatformMetrics.NumTotalPackages += InitialNumExternalPackages + 1; // +1 for the main package PlatformMetrics.NumPackagesSkipped += NumSkippedExternalPackages; PlatformMetrics.NumPackagesModifiedOrUncached += InOutExternalPackages.Num() + 1; // +1 for the main package } #endif };
220 Если (!bIsIncrementalExternalPackageValidationEnabled)
222   Вызывает TrackValidationMetrics()
223   Завершает вызов без значения
227 Объявляет — TMap<FName, FIoHash> NewExternalPackageHashes;
228 Если (InOutExternalPackages.Num() > 0)
230   Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::EditorOnly);
231   Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
233   Объявляет — auto ComputeExternalPackageValidationHash = [&AssetRegistry](const FName PackageName, const FAssetPackageData& PackageData) -> FIoHash { FBlake3 Hasher; // Include the package saved hash { const FIoHash SavedHash = PackageData.GetPackageSavedHash(); Hasher.Update(MakeMemoryView(SavedHash.GetBytes(), sizeof(FIoHash::ByteArray))); } // Include the schema hash of each imported class to detect property layout changes without a resave { TArray<FName> ImportedClasses = PackageData.ImportedClasses; ImportedClasses.Sort(FNameLexicalLess()); // Sort for determinism for (const FName ClassName : ImportedClasses) { FNameBuilder ClassNameStr(ClassName); // Note: This only includes C++ and Verse classes, as BP classes will be handled via the dependency code below (without needing to load them) if (FPackageName::IsScriptPackage(ClassNameStr.ToView()) || FPackageName::IsVersePackage(ClassNameStr.ToView())) { if (const UClass* ImportedClass = LoadObject<UClass>(nullptr, ClassNameStr.ToView())) { const FBlake3Hash& SchemaHash = ImportedClass->GetSchemaHash(/*bSkipEditorOnly*/false); Hasher.Update(MakeMemoryView(SchemaHash.GetBytes(), sizeof(FBlake3Hash))); } } } } // Include the saved hash of each direct hard package dependency to detect changes in referenced assets { TArray<FName> Dependencies; if (AssetRegistry.GetDependencies(PackageName, Dependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard)) { Dependencies.Sort(FNameLexicalLess()); // Sort for determinism for (const FName Dependency : Dependencies) { FNameBuilder DependencyStr(Dependency); // Skip C++ and Verse packages, as they were handled via the class imports above if (!FPackageName::IsScriptPackage(DependencyStr.ToView()) && !FPackageName::IsVersePackage(DependencyStr.ToView())) { if (FAssetPackageData DependencyPackageData; AssetRegistry.TryGetAssetPackageData(Dependency, DependencyPackageData) == AssetRegistry::EExists::Exists) { const FIoHash DependencySavedHash = DependencyPackageData.GetPackageSavedHash(); Hasher.Update(MakeMemoryView(DependencySavedHash.GetBytes(), sizeof(FIoHash::ByteArray))); } } } } } return FIoHash(Hasher.Finalize()); };
291   Перебор — for (const FAssetData& ExternalPackage : InOutExternalPackages)
294     Объявляет — FAssetPackageData ExternalPackageData;
295     Если (AssetRegistry.TryGetAssetPackageData(ExternalPackage.PackageName, ExternalPackageData) == AssetRegistry::EExists::Exists)
297       Вызывает NewExternalPackageHashes.Add(ExternalPackage.PackageName, ComputeExternalPackageValidationHash(ExternalPackage.PackageName, ExternalPackageData))
304 Если (InOutExternalPackages.Num() > 0)
306   Объявляет — FArtifactData& PlatformArtifactData = PerPlatformData.begin()->Value;
307   Если (const TMap<FName, FIoHash>* ExternalPackageHashes = PlatformArtifactData.PackageValidationCache.Find(PackageName))
309     Вызывает InOutExternalPackages.RemoveAll( [&NewExternalPackageHashes, ExternalPackageHashes](const FAssetData& ExternalPackage) { const FIoHash* CurrentHash = NewExternalPackageHashes.Find(ExternalPackage.PackageName); const FIoHash* PreviousHash = ExternalPackageHashes->Find(ExternalPackage.PackageName); return CurrentHash && PreviousHash && *CurrentHash == *PreviousHash && !CurrentHash->IsZero(); })
319 Вызывает TrackValidationMetrics()
322 Если (bUpdateCache)
324   Перебор — for (TTuple<const ITargetPlatform*, FArtifactData>& PerPlatformDataPair : PerPlatformData)
326     Если (NewExternalPackageHashes.IsEmpty())
329       Вызывает PerPlatformDataPair.Value.PackageValidationCache.Remove(PackageName)
331     Иначе
333       Вызывает PerPlatformDataPair.Value.PackageValidationCache.Add(PackageName, NewExternalPackageHashes)
```

<a id="sym-1123216"></a>

## UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate::__anon6f5acb0c0102

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 207 · function

```
UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate::__anon6f5acb0c0102()
```

Лямбда AST · строки 207–218

```
206 Захват лямбды — [this, InitialNumExternalPackages = InOutExternalPackages.Num(), &InOutExternalPackages]
208 Ветка препроцессора — #if ENABLE_COOK_STATS
209   Объявляет — const int32 NumSkippedExternalPackages = InitialNumExternalPackages - InOutExternalPackages.Num();
210   Перебор — for (TTuple<const ITargetPlatform*, FPackageValidationMetrics>& PerPlatformMetricsPair : PerPlatformMetrics)
212     Объявляет — FPackageValidationMetrics& PlatformMetrics = PerPlatformMetricsPair.Value;
213     Обновляет PlatformMetrics.NumTotalPackages операцией += с InitialNumExternalPackages + 1
214     Обновляет PlatformMetrics.NumPackagesSkipped операцией += с NumSkippedExternalPackages
215     Обновляет PlatformMetrics.NumPackagesModifiedOrUncached операцией += с InOutExternalPackages.Num() + 1
```

<a id="sym-1123217"></a>

## UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate::__anon6f5acb0c0202

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 235 · function

```
FIoHash UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate::__anon6f5acb0c0202(const FName PackageName, const FAssetPackageData& PackageData)
```

Лямбда AST · строки 235–289

```
234 Захват лямбды — [&AssetRegistry]
236 Объявляет — FBlake3 Hasher;
240 Объявляет — const FIoHash SavedHash = PackageData.GetPackageSavedHash();
241 Вызывает Hasher.Update(MakeMemoryView(SavedHash.GetBytes(), sizeof(FIoHash::ByteArray)))
246 Объявляет — TArray<FName> ImportedClasses = PackageData.ImportedClasses;
247 Вызывает ImportedClasses.Sort(FNameLexicalLess())
248 Перебор — for (const FName ClassName : ImportedClasses)
250   Объявляет — FNameBuilder ClassNameStr(ClassName);
253   Если (FPackageName::IsScriptPackage(ClassNameStr.ToView()) || FPackageName::IsVersePackage(ClassNameStr.ToView()))
255     Если (const UClass* ImportedClass = LoadObject<UClass>(nullptr, ClassNameStr.ToView()))
257       Объявляет — const FBlake3Hash& SchemaHash = ImportedClass->GetSchemaHash(/*bSkipEditorOnly*/false);
258       Вызывает Hasher.Update(MakeMemoryView(SchemaHash.GetBytes(), sizeof(FBlake3Hash)))
266 Объявляет — TArray<FName> Dependencies;
267 Если (AssetRegistry.GetDependencies(PackageName, Dependencies, UE::AssetRegistry::EDependencyCategory::Package, UE::AssetRegistry::EDependencyQuery::Hard))
269   Вызывает Dependencies.Sort(FNameLexicalLess())
270   Перебор — for (const FName Dependency : Dependencies)
272     Объявляет — FNameBuilder DependencyStr(Dependency);
275     Если (!FPackageName::IsScriptPackage(DependencyStr.ToView()) && !FPackageName::IsVersePackage(DependencyStr.ToView()))
277       Если (FAssetPackageData DependencyPackageData; AssetRegistry.TryGetAssetPackageData(Dependency, DependencyPackageData) == AssetRegistry::EExists::Exists)
280         Объявляет — const FIoHash DependencySavedHash = DependencyPackageData.GetPackageSavedHash();
281         Вызывает Hasher.Update(MakeMemoryView(DependencySavedHash.GetBytes(), sizeof(FIoHash::ByteArray)))
288 Возвращает FIoHash(Hasher.Finalize())
```

<a id="sym-1123218"></a>

## UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate::__anon6f5acb0c0302

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 311 · function

```
UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate::__anon6f5acb0c0302(const FAssetData& ExternalPackage)
```

Лямбда AST · строки 311–315

```
310 Захват лямбды — [&NewExternalPackageHashes, ExternalPackageHashes]
312 Объявляет — const FIoHash* CurrentHash = NewExternalPackageHashes.Find(ExternalPackage.PackageName);
313 Объявляет — const FIoHash* PreviousHash = ExternalPackageHashes->Find(ExternalPackage.PackageName);
314 Возвращает CurrentHash && PreviousHash && *CurrentHash == *PreviousHash && !CurrentHash->IsZero()
```

<a id="sym-1123219"></a>

## UE::Cook::FValidationCookArtifact::MarkPackageRequiresFullValidation

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 339 · function

```
void UE::Cook::FValidationCookArtifact::MarkPackageRequiresFullValidation(const FName PackageName)
```

AST · строки 339–345

```
341 Перебор — for (TTuple<const ITargetPlatform*, FArtifactData>& PerPlatformDataPair : PerPlatformData)
343   Вызывает PerPlatformDataPair.Value.PackageValidationCache.Remove(PackageName)
```

<a id="sym-1123220"></a>

## UE::Cook::FValidationCookArtifact::IsAssetValidationEnabledForCook

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 347 · function

```
bool UE::Cook::FValidationCookArtifact::IsAssetValidationEnabledForCook() const
```

AST · строки 347–350

```
349 Возвращает EnumHasAnyFlags(COTFS.GetCookValidationOptions(), UE::Cook::ECookValidationOptions::RunAssetValidation)
```

<a id="sym-1123221"></a>

## UE::Cook::FValidationCookArtifact::InvalidateCache

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 352 · function

```
void UE::Cook::FValidationCookArtifact::InvalidateCache(const ITargetPlatform * TargetPlatform)
```

AST · строки 352–357

```
354 Объявляет — FArtifactData& PlatformArtifactData = PerPlatformData.FindChecked(TargetPlatform);
355 Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*PlatformArtifactData.Filename)
356 Вызывает PlatformArtifactData.PackageValidationCache.Reset()
```

<a id="sym-1123222"></a>

## UE::Cook::FValidationCookArtifact::LoadCookArtifactFile

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 359 · function

```
bool UE::Cook::FValidationCookArtifact::LoadCookArtifactFile(UE::Cook::Artifact::FCompareSettingsContext & Context,FArtifactData & PlatformArtifactData)
```

AST · строки 359–434

```
361 Объявляет — TUniquePtr<FArchive> Reader(Context.GetArtifactReader().CreateFileReader(*PlatformArtifactData.Filename));
362 Если (!Reader)
364   Возвращает false
367 Объявляет — FString PlatformArtifactJsonString;
368 Если (!FFileHelper::LoadFileToString(PlatformArtifactJsonString, *Reader.Get()))
370   Возвращает false
373 Объявляет — TValueOrError<UE::Json::FDocument, UE::Json::FParseError> PlatformArtifactJsonDocument = UE::Json::ParseInPlace(PlatformArtifactJsonString);
374 Если (PlatformArtifactJsonDocument.HasError())
376   Возвращает false
379 Объявляет — TOptional<UE::Json::FConstObject> PlatformArtifactJsonRootObject = UE::Json::GetRootObject(PlatformArtifactJsonDocument.GetValue());
380 Если (!PlatformArtifactJsonRootObject.IsSet())
382   Возвращает false
386 Если (TOptional<UE::Json::FConstObject> PackageValidationCacheJsonObject = UE::Json::GetObjectField(PlatformArtifactJsonRootObject.GetValue(), Private::JsonKey_PackageValidationCache))
388   Перебор — for (const UE::Json::FMember& PackageCacheJsonEntry : PackageValidationCacheJsonObject.GetValue())
390     Если (!PackageCacheJsonEntry.value.IsObject())
392       Переходит к следующей итерации — continue;
395     Объявляет — const FString PackageName = FString(UE::Json::ValueAsStringView(PackageCacheJsonEntry.name));
396     Объявляет — const FString ExternalActorsPrefix = ULevel::GetExternalActorsPath(PackageName) / TEXT("");
397     Объявляет — const FString ExternalPackagesPrefix = PackageName / TEXT("");
399     Объявляет — TMap<FName, FIoHash>& ExternalPackageHashes = PlatformArtifactData.PackageValidationCache.Add(*PackageName);
402     Объявляет — auto ReadHashesIntoMap = [&ExternalPackageHashes](const UE::Json::FConstObject& ContainerObject, const TCHAR* JsonKey, const FString& Prefix) { if (TOptional<UE::Json::FConstObject> HashesJsonObject = UE::Json::GetObjectField(ContainerObject, JsonKey)) { for (const UE::Json::FMember& HashJsonEntry : HashesJsonObject.GetValue()) { if (HashJsonEntry.value.IsString()) { // Re-add the prefix stripped off during save FString Path = FString(UE::Json::ValueAsStringView(HashJsonEntry.name)); if (Path.Len() > 0 && Path[0] != TEXT('/')) { Path.InsertAt(0, Prefix); } ExternalPackageHashes.Add(*Path, FIoHash(UE::Json::ValueAsStringView(HashJsonEntry.value))); } } } };
422     Вызывает ReadHashesIntoMap(PackageCacheJsonEntry.value.GetObject(), Private::JsonKey_ExternalActors, ExternalActorsPrefix)
423     Вызывает ReadHashesIntoMap(PackageCacheJsonEntry.value.GetObject(), Private::JsonKey_ExternalPackages, ExternalPackagesPrefix)
428 Если (TOptional<FStringView> LastAssetValidationBuildVersionJsonString = UE::Json::GetStringField(PlatformArtifactJsonRootObject.GetValue(), Private::JsonKey_LastAssetValidationBuildVersion))
430   Записывает в PlatformArtifactData.LastAssetValidationBuildVersion значение LastAssetValidationBuildVersionJsonString.GetValue()
433 Возвращает true
```

<a id="sym-1123223"></a>

## UE::Cook::FValidationCookArtifact::LoadCookArtifactFile::__anon6f5acb0c0402

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 404 · function

```
UE::Cook::FValidationCookArtifact::LoadCookArtifactFile::__anon6f5acb0c0402(const UE::Json::FConstObject& ContainerObject, const TCHAR* JsonKey, const FString& Prefix)
```

Лямбда AST · строки 404–421

```
403 Захват лямбды — [&ExternalPackageHashes]
405 Если (TOptional<UE::Json::FConstObject> HashesJsonObject = UE::Json::GetObjectField(ContainerObject, JsonKey))
407   Перебор — for (const UE::Json::FMember& HashJsonEntry : HashesJsonObject.GetValue())
409     Если (HashJsonEntry.value.IsString())
412       Объявляет — FString Path = FString(UE::Json::ValueAsStringView(HashJsonEntry.name));
413       Если (Path.Len() > 0 && Path[0] != TEXT('/'))
415         Вызывает Path.InsertAt(0, Prefix)
417       Вызывает ExternalPackageHashes.Add(*Path, FIoHash(UE::Json::ValueAsStringView(HashJsonEntry.value)))
```

<a id="sym-1123224"></a>

## UE::Cook::FValidationCookArtifact::SaveCookArtifactFile

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 436 · function

```
bool UE::Cook::FValidationCookArtifact::SaveCookArtifactFile(FArtifactData & PlatformArtifactData)
```

AST · строки 436–516

```
438 Объявляет — UE::Json::FDocument PlatformArtifactJsonDocument(rapidjson::kObjectType);
440 Объявляет — UE::Json::FObject PlatformArtifactJsonRootObject = PlatformArtifactJsonDocument.GetObject();
441 Объявляет — UE::Json::FAllocator& PlatformArtifactJsonAllocator = PlatformArtifactJsonDocument.GetAllocator();
445 Объявляет — UE::Json::FValue PackageValidationCacheJsonObject(rapidjson::kObjectType);
446 Вызывает PlatformArtifactData.PackageValidationCache.KeySort(FNameLexicalLess())
447 Перебор — for (TTuple<FName, TMap<FName, FIoHash>>& PackageValidationCachePair : PlatformArtifactData.PackageValidationCache)
449   Объявляет — const FString PackageName = PackageValidationCachePair.Key.ToString();
450   Объявляет — const FString ExternalActorsPrefix = ULevel::GetExternalActorsPath(PackageName) / TEXT("");
451   Объявляет — const FString ExternalPackagesPrefix = PackageName / TEXT("");
455   Объявляет — UE::Json::FValue ExternalActorsJsonObject(rapidjson::kObjectType);
456   Объявляет — UE::Json::FValue ExternalPackagesJsonObject(rapidjson::kObjectType);
458   Вызывает PackageValidationCachePair.Value.KeySort(FNameLexicalLess())
459   Перебор — for (const TTuple<FName, FIoHash>& ExternalPackageHashesPair : PackageValidationCachePair.Value)
461     Объявляет — FNameBuilder PathBuilder(ExternalPackageHashesPair.Key);
462     Объявляет — FStringView Path = PathBuilder.ToView();
464     Объявляет — UE::Json::FValue* TargetJsonObject = &ExternalPackagesJsonObject;
465     Если (Path.StartsWith(ExternalActorsPrefix))
467       Вызывает Path.RemovePrefix(ExternalActorsPrefix.Len())
468       Записывает в TargetJsonObject значение &ExternalActorsJsonObject
470     Иначе
470       Если (Path.StartsWith(ExternalPackagesPrefix))
472         Вызывает Path.RemovePrefix(ExternalPackagesPrefix.Len())
475     Вызывает TargetJsonObject->AddMember( UE::Json::MakeStringValue(Path, PlatformArtifactJsonAllocator), UE::Json::MakeStringValue(LexToString(ExternalPackageHashesPair.Value), PlatformArtifactJsonAllocator), PlatformArtifactJsonAllocator)
481   Объявляет — UE::Json::FValue PackageEntryJsonObject(rapidjson::kObjectType);
482   Если (ExternalActorsJsonObject.MemberCount() > 0)
484     Вызывает PackageEntryJsonObject.AddMember(UE::Json::MakeStringRef(Private::JsonKey_ExternalActors), MoveTemp(ExternalActorsJsonObject), PlatformArtifactJsonAllocator)
486   Если (ExternalPackagesJsonObject.MemberCount() > 0)
488     Вызывает PackageEntryJsonObject.AddMember(UE::Json::MakeStringRef(Private::JsonKey_ExternalPackages), MoveTemp(ExternalPackagesJsonObject), PlatformArtifactJsonAllocator)
491   Вызывает PackageValidationCacheJsonObject.AddMember( UE::Json::MakeStringValue(FNameBuilder(PackageValidationCachePair.Key).ToView(), PlatformArtifactJsonAllocator), MoveTemp(PackageEntryJsonObject), PlatformArtifactJsonAllocator)
496 Вызывает PlatformArtifactJsonRootObject.AddMember( UE::Json::MakeStringRef(Private::JsonKey_PackageValidationCache), MoveTemp(PackageValidationCacheJsonObject), PlatformArtifactJsonAllocator)
503 Вызывает PlatformArtifactJsonRootObject.AddMember( UE::Json::MakeStringRef(Private::JsonKey_LastAssetValidationBuildVersion), UE::Json::MakeStringValue(PlatformArtifactData.LastAssetValidationBuildVersion, PlatformArtifactJsonAllocator), PlatformArtifactJsonAllocator)
509 Объявляет — const FString PlatformArtifactJsonString = UE::Json::WritePretty(PlatformArtifactJsonDocument);
510 Если (!FFileHelper::SaveStringToFile(PlatformArtifactJsonString, *PlatformArtifactData.Filename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
512   Возвращает false
515 Возвращает true
```

<a id="sym-1123225"></a>

## UE::Cook::FValidationCookArtifact::LogCookStats

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 519 · function

```
void UE::Cook::FValidationCookArtifact::LogCookStats(FCookStatsManager::AddStatFuncRef AddStat) const
```

AST · строки 519–546

```
521 Если (!IsAssetValidationEnabledForCook() || PerPlatformMetrics.Num() == 0)
523   Завершает вызов без значения
527 Объявляет — const FPackageValidationMetrics& PlatformMetrics = PerPlatformMetrics.begin()->Value;
529 Объявляет — UE::Json::FDocument JsonDocument(rapidjson::kObjectType);
531 Объявляет — UE::Json::FObject JsonRootObject = JsonDocument.GetObject();
532 Объявляет — UE::Json::FAllocator& JsonAllocator = JsonDocument.GetAllocator();
534 Объявляет — auto AddMetric = [&JsonRootObject, &JsonAllocator](FStringView Key, int32 Value) { JsonRootObject.AddMember(UE::Json::MakeStringRef(Key), Value, JsonAllocator); };
540 Вызывает AddMetric(TEXTVIEW("num_total"), PlatformMetrics.NumTotalPackages)
541 Вызывает AddMetric(TEXTVIEW("num_skipped"), PlatformMetrics.NumPackagesSkipped)
542 Вызывает AddMetric(TEXTVIEW("num_modified_or_uncached"), PlatformMetrics.NumPackagesModifiedOrUncached)
545 Вызывает AddStat(TEXT("Validation"), FCookStatsManager::CreateKeyValueArray(TEXT("Metrics"), UE::Json::WriteCompact(JsonDocument)))
```

<a id="sym-1123226"></a>

## UE::Cook::FValidationCookArtifact::LogCookStats::__anon6f5acb0c0502

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.cpp, строка 536 · function

```
UE::Cook::FValidationCookArtifact::LogCookStats::__anon6f5acb0c0502(FStringView Key, int32 Value)
```

Лямбда AST · строки 536–538

```
535 Захват лямбды — [&JsonRootObject, &JsonAllocator]
537 Вызывает JsonRootObject.AddMember(UE::Json::MakeStringRef(Key), Value, JsonAllocator)
```

<a id="sym-1123227"></a>

## UE::Cook::GetExternalObjectsForPackageValidation

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 18 · prototype

```
TArray<FAssetData> UE::Cook::GetExternalObjectsForPackageValidation(const FName PackageName,const bool bIncludeActorPackages=true)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123206)

Комментарий исходника

```
Given a package, get all the external objects that should be validated alongside it.
```

<a id="sym-1123228"></a>

## UE::Cook::FValidationCookArtifact::FValidationCookArtifact

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 29 · prototype

```
UE::Cook::FValidationCookArtifact::FValidationCookArtifact(UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123207)

<a id="sym-1123229"></a>

## UE::Cook::FValidationCookArtifact::~FValidationCookArtifact

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 30 · prototype

```
UE::Cook::FValidationCookArtifact::~FValidationCookArtifact()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123208)

<a id="sym-1123230"></a>

## UE::Cook::FValidationCookArtifact::GetArtifactName

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 32 · prototype

```
FString UE::Cook::FValidationCookArtifact::GetArtifactName() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123209)

<a id="sym-1123231"></a>

## UE::Cook::FValidationCookArtifact::CalculateCurrentSettings

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 33 · prototype

```
FConfigFile UE::Cook::FValidationCookArtifact::CalculateCurrentSettings(ICookInfo & CookInfo,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123210)

<a id="sym-1123232"></a>

## UE::Cook::FValidationCookArtifact::CompareSettings

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 34 · prototype

```
void UE::Cook::FValidationCookArtifact::CompareSettings(UE::Cook::Artifact::FCompareSettingsContext & Context)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123211)

<a id="sym-1123233"></a>

## UE::Cook::FValidationCookArtifact::OnInvalidate

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 35 · prototype

```
void UE::Cook::FValidationCookArtifact::OnInvalidate(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123212)

<a id="sym-1123234"></a>

## UE::Cook::FValidationCookArtifact::OnFullRecook

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 36 · prototype

```
void UE::Cook::FValidationCookArtifact::OnFullRecook(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123213)

<a id="sym-1123235"></a>

## UE::Cook::FValidationCookArtifact::UpdateOplogPackages

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 37 · prototype

```
void UE::Cook::FValidationCookArtifact::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123214)

<a id="sym-1123236"></a>

## UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 47 · prototype

```
void UE::Cook::FValidationCookArtifact::FilterExternalPackagesToValidate(const FName PackageName,TArray<FAssetData> & InOutExternalPackages,const bool bUpdateCache=true)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123215)

Комментарий исходника

```
Given the complete set of external packages (external actors and non-external-actor packages) associated with the given package,
filter the set down to only those that need validation.

@param PackageName				The name of the package being validated.
@param InOutExternalPackages		The combined set of external actors and non-external-actor packages to filter.
@param bUpdateCache				If set, update the cache with the current hashes, so the next call uses them as the baseline for comparison.
```

<a id="sym-1123237"></a>

## UE::Cook::FValidationCookArtifact::MarkPackageRequiresFullValidation

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 52 · prototype

```
void UE::Cook::FValidationCookArtifact::MarkPackageRequiresFullValidation(const FName PackageName)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123219)

Комментарий исходника

```
Clear any incremental validation state for the given package (eg, if it failed validation).
```

<a id="sym-1123238"></a>

## UE::Cook::FValidationCookArtifact::IsAssetValidationEnabledForCook

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 55 · prototype

```
bool UE::Cook::FValidationCookArtifact::IsAssetValidationEnabledForCook() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123220)

<a id="sym-1123239"></a>

## UE::Cook::FValidationCookArtifact::InvalidateCache

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 57 · prototype

```
void UE::Cook::FValidationCookArtifact::InvalidateCache(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123221)

<a id="sym-1123240"></a>

## UE::Cook::FValidationCookArtifact::LoadCookArtifactFile

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 71 · prototype

```
bool UE::Cook::FValidationCookArtifact::LoadCookArtifactFile(UE::Cook::Artifact::FCompareSettingsContext & Context,FArtifactData & PlatformArtifactData)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123222)

<a id="sym-1123241"></a>

## UE::Cook::FValidationCookArtifact::SaveCookArtifactFile

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 72 · prototype

```
bool UE::Cook::FValidationCookArtifact::SaveCookArtifactFile(FArtifactData & PlatformArtifactData)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123224)

<a id="sym-1123242"></a>

## UE::Cook::FValidationCookArtifact::LogCookStats

Source/Editor/UnrealEd/Private/Cooker/ValidationCookArtifact.h, строка 75 · prototype

```
void UE::Cook::FValidationCookArtifact::LogCookStats(FCookStatsManager::AddStatFuncRef AddStat) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123225)

<a id="sym-1123243"></a>

## UE::Cook::FWorkerRequestsLocal::HasExternalRequests

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 21 · function

```
bool UE::Cook::FWorkerRequestsLocal::HasExternalRequests() const
```

Возвращает результат ExternalRequests.HasRequests без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает ExternalRequests.HasRequests()
```

<a id="sym-1123244"></a>

## UE::Cook::FWorkerRequestsLocal::GetNumExternalRequests

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 26 · function

```
int32 UE::Cook::FWorkerRequestsLocal::GetNumExternalRequests() const
```

Возвращает результат ExternalRequests.GetNumRequests без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает ExternalRequests.GetNumRequests()
```

<a id="sym-1123245"></a>

## UE::Cook::FWorkerRequestsLocal::DequeueNextCluster

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 31 · function

```
EExternalRequestType UE::Cook::FWorkerRequestsLocal::DequeueNextCluster(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutBuildRequests)
```

Возвращает результат ExternalRequests.DequeueNextCluster с аргументами OutCallbacks, OutBuildRequests. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–35

```
34 Возвращает ExternalRequests.DequeueNextCluster(OutCallbacks, OutBuildRequests)
```

<a id="sym-1123246"></a>

## UE::Cook::FWorkerRequestsLocal::DequeueSchedulerCallbacks

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 37 · function

```
bool UE::Cook::FWorkerRequestsLocal::DequeueSchedulerCallbacks(TArray<FSchedulerCallback> & OutCallbacks)
```

Возвращает результат ExternalRequests.DequeueCallbacks с аргументами OutCallbacks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает ExternalRequests.DequeueCallbacks(OutCallbacks)
```

<a id="sym-1123247"></a>

## UE::Cook::FWorkerRequestsLocal::DequeueAllExternal

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 42 · function

```
void UE::Cook::FWorkerRequestsLocal::DequeueAllExternal(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutCookRequests)
```

Передаёт управление ExternalRequests.DequeueAll с аргументами OutCallbacks, OutCookRequests. Сам вызов записан как отдельная инструкция.

AST · строки 42–46

```
45 Вызывает ExternalRequests.DequeueAll(OutCallbacks, OutCookRequests)
```

<a id="sym-1123248"></a>

## UE::Cook::FWorkerRequestsLocal::QueueDiscoveredPackage

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 48 · function

```
void UE::Cook::FWorkerRequestsLocal::QueueDiscoveredPackage(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,FInstigator && Instigator,FDiscoveredPlatformSet && ReachablePlatforms,EUrgency Urgency,FGenerationHelper * ParentGenerationHelper)
```

AST · строки 48–56

```
54 Операция — (void)ParentGenerationHelper
55 Вызывает COTFS.QueueDiscoveredPackageOnDirector(PackageData, MoveTemp(Instigator), MoveTemp(ReachablePlatforms), Urgency)
```

<a id="sym-1123249"></a>

## UE::Cook::FWorkerRequestsLocal::EndQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 58 · function

```
void UE::Cook::FWorkerRequestsLocal::EndQueueGeneratedPackages(UCookOnTheFlyServer & COTFS,FGenerationHelper & GenerationHelper)
```

AST · строки 58–62

```
61 Вызывает GenerationHelper.EndQueueGeneratedPackagesOnDirector(COTFS, FWorkerId::Local())
```

<a id="sym-1123250"></a>

## UE::Cook::FWorkerRequestsLocal::AddStartCookByTheBookRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 64 · function

```
void UE::Cook::FWorkerRequestsLocal::AddStartCookByTheBookRequest(FFilePlatformRequest && Request)
```

AST · строки 64–67

```
66 Вызывает ExternalRequests.EnqueueUnique(MoveTemp(Request))
```

<a id="sym-1123251"></a>

## UE::Cook::FWorkerRequestsLocal::InitializeCookOnTheFly

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 69 · function

```
void UE::Cook::FWorkerRequestsLocal::InitializeCookOnTheFly()
```

AST · строки 69–72

```
71 Вызывает ExternalRequests.CookRequestEvent.Reset(FPlatformProcess::GetSynchEventFromPool())
```

<a id="sym-1123252"></a>

## UE::Cook::FWorkerRequestsLocal::AddCookOnTheFlyRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 74 · function

```
void UE::Cook::FWorkerRequestsLocal::AddCookOnTheFlyRequest(FFilePlatformRequest && Request)
```

AST · строки 74–81

```
76 Вызывает ExternalRequests.EnqueueUnique(MoveTemp(Request), true /* bForceFrontOfQueue */)
77 Если (ExternalRequests.CookRequestEvent)
79   Вызывает ExternalRequests.CookRequestEvent->Trigger()
```

<a id="sym-1123253"></a>

## UE::Cook::FWorkerRequestsLocal::AddCookOnTheFlyCallback

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 83 · function

```
void UE::Cook::FWorkerRequestsLocal::AddCookOnTheFlyCallback(FSchedulerCallback && Callback)
```

AST · строки 83–90

```
85 Вызывает ExternalRequests.AddCallback(MoveTemp(Callback))
86 Если (ExternalRequests.CookRequestEvent)
88   Вызывает ExternalRequests.CookRequestEvent->Trigger()
```

<a id="sym-1123254"></a>

## UE::Cook::FWorkerRequestsLocal::WaitForCookOnTheFlyEvents

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 92 · function

```
void UE::Cook::FWorkerRequestsLocal::WaitForCookOnTheFlyEvents(int TimeoutMs)
```

AST · строки 92–98

```
94 Если (ExternalRequests.CookRequestEvent)
96   Вызывает ExternalRequests.CookRequestEvent->Wait(TimeoutMs, true /* bIgnoreThreadIdleStats */)
```

<a id="sym-1123255"></a>

## UE::Cook::FWorkerRequestsLocal::AddEditorActionCallback

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 100 · function

```
void UE::Cook::FWorkerRequestsLocal::AddEditorActionCallback(FSchedulerCallback && Callback)
```

AST · строки 100–103

```
102 Вызывает ExternalRequests.AddCallback(MoveTemp(Callback))
```

<a id="sym-1123256"></a>

## UE::Cook::FWorkerRequestsLocal::AddPublicInterfaceRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 105 · function

```
void UE::Cook::FWorkerRequestsLocal::AddPublicInterfaceRequest(FFilePlatformRequest && Request,bool bForceFrontOfQueue)
```

AST · строки 105–108

```
107 Вызывает ExternalRequests.EnqueueUnique(MoveTemp(Request), bForceFrontOfQueue)
```

<a id="sym-1123257"></a>

## UE::Cook::FWorkerRequestsLocal::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 110 · function

```
void UE::Cook::FWorkerRequestsLocal::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

Передаёт управление ExternalRequests.RemapTargetPlatforms с аргументами Remap. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает ExternalRequests.RemapTargetPlatforms(Remap)
```

<a id="sym-1123258"></a>

## UE::Cook::FWorkerRequestsLocal::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 115 · function

```
void UE::Cook::FWorkerRequestsLocal::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

Передаёт управление ExternalRequests.OnRemoveSessionPlatform с аргументами TargetPlatform. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает ExternalRequests.OnRemoveSessionPlatform(TargetPlatform)
```

<a id="sym-1123259"></a>

## UE::Cook::FWorkerRequestsLocal::ReportDemotion

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 120 · function

```
void UE::Cook::FWorkerRequestsLocal::ReportDemotion(UE::Cook::FPackageData & PackageData,ESuppressCookReason Reason)
```

AST · строки 120–122

```
121 Пустое тело функции.
```

<a id="sym-1123260"></a>

## UE::Cook::FWorkerRequestsLocal::ReportPromoteToSaveComplete

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 124 · function

```
void UE::Cook::FWorkerRequestsLocal::ReportPromoteToSaveComplete(UE::Cook::FPackageData & PackageData)
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-1123261"></a>

## UE::Cook::FWorkerRequestsLocal::GetInitializeConfigSettings

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 128 · function

```
void UE::Cook::FWorkerRequestsLocal::GetInitializeConfigSettings(UCookOnTheFlyServer & COTFS,const FString & OutputDirectoryOverride,UE::Cook::FInitializeConfigSettings & Settings)
```

Передаёт управление Settings.LoadLocal с аргументами OutputDirectoryOverride. Сам вызов записан как отдельная инструкция.

AST · строки 128–132

```
131 Вызывает Settings.LoadLocal(OutputDirectoryOverride)
```

<a id="sym-1123262"></a>

## UE::Cook::FWorkerRequestsLocal::GetBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 134 · function

```
void UE::Cook::FWorkerRequestsLocal::GetBeginCookConfigSettings(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext,UE::Cook::FBeginCookConfigSettings & Settings)
```

Передаёт управление Settings.LoadLocal с аргументами BeginContext. Сам вызов записан как отдельная инструкция.

AST · строки 134–138

```
137 Вызывает Settings.LoadLocal(BeginContext)
```

<a id="sym-1123263"></a>

## UE::Cook::FWorkerRequestsLocal::GetBeginCookIncrementalFlags

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 140 · function

```
void UE::Cook::FWorkerRequestsLocal::GetBeginCookIncrementalFlags(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext)
```

Передаёт управление BeginContext.COTFS.LoadBeginCookIncrementalFlagsLocal с аргументами BeginContext. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает BeginContext.COTFS.LoadBeginCookIncrementalFlagsLocal(BeginContext)
```

<a id="sym-1123264"></a>

## UE::Cook::FWorkerRequestsLocal::GetDirectorCookMode

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 145 · function

```
ECookMode::Type UE::Cook::FWorkerRequestsLocal::GetDirectorCookMode(UCookOnTheFlyServer & COTFS)
```

Возвращает результат COTFS.GetCookMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает COTFS.GetCookMode()
```

<a id="sym-1123265"></a>

## UE::Cook::FWorkerRequestsLocal::LogAllRequestedFiles

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.cpp, строка 150 · function

```
void UE::Cook::FWorkerRequestsLocal::LogAllRequestedFiles()
```

Передаёт управление ExternalRequests.LogAllRequestedFiles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает ExternalRequests.LogAllRequestedFiles()
```

<a id="sym-1123266"></a>

## UE::Cook::FWorkerRequestsLocal::HasExternalRequests

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 26 · prototype

```
bool UE::Cook::FWorkerRequestsLocal::HasExternalRequests() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123243)

<a id="sym-1123267"></a>

## UE::Cook::FWorkerRequestsLocal::GetNumExternalRequests

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 27 · prototype

```
int32 UE::Cook::FWorkerRequestsLocal::GetNumExternalRequests() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123244)

<a id="sym-1123268"></a>

## UE::Cook::FWorkerRequestsLocal::DequeueNextCluster

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 28 · prototype

```
EExternalRequestType UE::Cook::FWorkerRequestsLocal::DequeueNextCluster(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutBuildRequests)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123245)

<a id="sym-1123269"></a>

## UE::Cook::FWorkerRequestsLocal::DequeueSchedulerCallbacks

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 30 · prototype

```
bool UE::Cook::FWorkerRequestsLocal::DequeueSchedulerCallbacks(TArray<FSchedulerCallback> & OutCallbacks)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123246)

<a id="sym-1123270"></a>

## UE::Cook::FWorkerRequestsLocal::DequeueAllExternal

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 31 · prototype

```
void UE::Cook::FWorkerRequestsLocal::DequeueAllExternal(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutCookRequests)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123247)

<a id="sym-1123271"></a>

## UE::Cook::FWorkerRequestsLocal::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 33 · prototype

```
void UE::Cook::FWorkerRequestsLocal::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123257)

<a id="sym-1123272"></a>

## UE::Cook::FWorkerRequestsLocal::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 34 · prototype

```
void UE::Cook::FWorkerRequestsLocal::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123258)

<a id="sym-1123273"></a>

## UE::Cook::FWorkerRequestsLocal::QueueDiscoveredPackage

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 35 · prototype

```
void UE::Cook::FWorkerRequestsLocal::QueueDiscoveredPackage(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,FInstigator && Instigator,FDiscoveredPlatformSet && ReachablePlatforms,EUrgency Urgency,FGenerationHelper * ParentGenerationHelper)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123248)

<a id="sym-1123274"></a>

## UE::Cook::FWorkerRequestsLocal::EndQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 38 · prototype

```
void UE::Cook::FWorkerRequestsLocal::EndQueueGeneratedPackages(UCookOnTheFlyServer & COTFS,FGenerationHelper & GenerationHelper)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123249)

<a id="sym-1123275"></a>

## UE::Cook::FWorkerRequestsLocal::AddStartCookByTheBookRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 39 · prototype

```
void UE::Cook::FWorkerRequestsLocal::AddStartCookByTheBookRequest(FFilePlatformRequest && Request)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123250)

<a id="sym-1123276"></a>

## UE::Cook::FWorkerRequestsLocal::InitializeCookOnTheFly

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 40 · prototype

```
void UE::Cook::FWorkerRequestsLocal::InitializeCookOnTheFly()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123251)

<a id="sym-1123277"></a>

## UE::Cook::FWorkerRequestsLocal::AddCookOnTheFlyRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 41 · prototype

```
void UE::Cook::FWorkerRequestsLocal::AddCookOnTheFlyRequest(FFilePlatformRequest && Request)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123252)

<a id="sym-1123278"></a>

## UE::Cook::FWorkerRequestsLocal::AddCookOnTheFlyCallback

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 42 · prototype

```
void UE::Cook::FWorkerRequestsLocal::AddCookOnTheFlyCallback(FSchedulerCallback && Callback)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123253)

<a id="sym-1123279"></a>

## UE::Cook::FWorkerRequestsLocal::WaitForCookOnTheFlyEvents

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 43 · prototype

```
void UE::Cook::FWorkerRequestsLocal::WaitForCookOnTheFlyEvents(int TimeoutMs)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123254)

<a id="sym-1123280"></a>

## UE::Cook::FWorkerRequestsLocal::AddEditorActionCallback

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 44 · prototype

```
void UE::Cook::FWorkerRequestsLocal::AddEditorActionCallback(FSchedulerCallback && Callback)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123255)

<a id="sym-1123281"></a>

## UE::Cook::FWorkerRequestsLocal::AddPublicInterfaceRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 45 · prototype

```
void UE::Cook::FWorkerRequestsLocal::AddPublicInterfaceRequest(FFilePlatformRequest && Request,bool bForceFrontOfQueue)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123256)

<a id="sym-1123282"></a>

## UE::Cook::FWorkerRequestsLocal::ReportDemotion

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 47 · prototype

```
void UE::Cook::FWorkerRequestsLocal::ReportDemotion(UE::Cook::FPackageData & PackageData,ESuppressCookReason Reason)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123259)

<a id="sym-1123283"></a>

## UE::Cook::FWorkerRequestsLocal::ReportPromoteToSaveComplete

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 48 · prototype

```
void UE::Cook::FWorkerRequestsLocal::ReportPromoteToSaveComplete(UE::Cook::FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123260)

<a id="sym-1123284"></a>

## UE::Cook::FWorkerRequestsLocal::GetInitializeConfigSettings

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 49 · prototype

```
void UE::Cook::FWorkerRequestsLocal::GetInitializeConfigSettings(UCookOnTheFlyServer & COTFS,const FString & OutputOverrideDirectory,UE::Cook::FInitializeConfigSettings & Settings)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123261)

<a id="sym-1123285"></a>

## UE::Cook::FWorkerRequestsLocal::GetBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 51 · prototype

```
void UE::Cook::FWorkerRequestsLocal::GetBeginCookConfigSettings(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext,UE::Cook::FBeginCookConfigSettings & Settings)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123262)

<a id="sym-1123286"></a>

## UE::Cook::FWorkerRequestsLocal::GetBeginCookIncrementalFlags

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 53 · prototype

```
void UE::Cook::FWorkerRequestsLocal::GetBeginCookIncrementalFlags(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123263)

<a id="sym-1123287"></a>

## UE::Cook::FWorkerRequestsLocal::GetDirectorCookMode

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 54 · prototype

```
ECookMode::Type UE::Cook::FWorkerRequestsLocal::GetDirectorCookMode(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123264)

<a id="sym-1123288"></a>

## UE::Cook::FWorkerRequestsLocal::LogAllRequestedFiles

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsLocal.h, строка 56 · prototype

```
void UE::Cook::FWorkerRequestsLocal::LogAllRequestedFiles()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123265)

<a id="sym-1123289"></a>

## UE::Cook::FWorkerRequestsRemote::FWorkerRequestsRemote

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 25 · function

```
UE::Cook::FWorkerRequestsRemote::FWorkerRequestsRemote(UCookOnTheFlyServer & InCOTFS)
```

AST · строки 25–28

```
26 Инициализирует — : CookWorkerClient(*InCOTFS.CookWorkerClient)
27 Пустое тело функции.
```

<a id="sym-1123290"></a>

## UE::Cook::FWorkerRequestsRemote::HasExternalRequests

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 30 · function

```
bool UE::Cook::FWorkerRequestsRemote::HasExternalRequests() const
```

Возвращает результат ExternalRequests.HasRequests без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает ExternalRequests.HasRequests()
```

<a id="sym-1123291"></a>

## UE::Cook::FWorkerRequestsRemote::GetNumExternalRequests

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 35 · function

```
int32 UE::Cook::FWorkerRequestsRemote::GetNumExternalRequests() const
```

Возвращает результат ExternalRequests.GetNumRequests без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ExternalRequests.GetNumRequests()
```

<a id="sym-1123292"></a>

## UE::Cook::FWorkerRequestsRemote::DequeueNextCluster

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 40 · function

```
EExternalRequestType UE::Cook::FWorkerRequestsRemote::DequeueNextCluster(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutBuildRequests)
```

Возвращает результат ExternalRequests.DequeueNextCluster с аргументами OutCallbacks, OutBuildRequests. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–44

```
43 Возвращает ExternalRequests.DequeueNextCluster(OutCallbacks, OutBuildRequests)
```

<a id="sym-1123293"></a>

## UE::Cook::FWorkerRequestsRemote::DequeueSchedulerCallbacks

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 46 · function

```
bool UE::Cook::FWorkerRequestsRemote::DequeueSchedulerCallbacks(TArray<FSchedulerCallback> & OutCallbacks)
```

Возвращает результат ExternalRequests.DequeueCallbacks с аргументами OutCallbacks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает ExternalRequests.DequeueCallbacks(OutCallbacks)
```

<a id="sym-1123294"></a>

## UE::Cook::FWorkerRequestsRemote::DequeueAllExternal

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 51 · function

```
void UE::Cook::FWorkerRequestsRemote::DequeueAllExternal(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutCookRequests)
```

Передаёт управление ExternalRequests.DequeueAll с аргументами OutCallbacks, OutCookRequests. Сам вызов записан как отдельная инструкция.

AST · строки 51–55

```
54 Вызывает ExternalRequests.DequeueAll(OutCallbacks, OutCookRequests)
```

<a id="sym-1123295"></a>

## UE::Cook::FWorkerRequestsRemote::QueueDiscoveredPackage

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 57 · function

```
void UE::Cook::FWorkerRequestsRemote::QueueDiscoveredPackage(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,FInstigator && Instigator,FDiscoveredPlatformSet && ReachablePlatforms,EUrgency Urgency,FGenerationHelper * ParentGenerationHelper)
```

AST · строки 57–63

```
61 Вызывает CookWorkerClient.ReportDiscoveredPackage(PackageData, MoveTemp(Instigator), MoveTemp(ReachablePlatforms), ParentGenerationHelper, Urgency)
```

<a id="sym-1123296"></a>

## UE::Cook::FWorkerRequestsRemote::EndQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 65 · function

```
void UE::Cook::FWorkerRequestsRemote::EndQueueGeneratedPackages(UCookOnTheFlyServer & COTFS,FGenerationHelper & GenerationHelper)
```

Передаёт управление CookWorkerClient.ReportGeneratorQueuedGeneratedPackages с аргументами GenerationHelper. Сам вызов записан как отдельная инструкция.

AST · строки 65–69

```
68 Вызывает CookWorkerClient.ReportGeneratorQueuedGeneratedPackages(GenerationHelper)
```

<a id="sym-1123297"></a>

## UE::Cook::FWorkerRequestsRemote::AddStartCookByTheBookRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 71 · function

```
void UE::Cook::FWorkerRequestsRemote::AddStartCookByTheBookRequest(FFilePlatformRequest && Request)
```

AST · строки 71–74

```
73 Вызывает LogCalledCookByTheBookError(TEXT("AddStartCookByTheBookRequest"))
```

<a id="sym-1123298"></a>

## UE::Cook::FWorkerRequestsRemote::InitializeCookOnTheFly

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 76 · function

```
void UE::Cook::FWorkerRequestsRemote::InitializeCookOnTheFly()
```

AST · строки 76–79

```
78 Вызывает LogCalledCookOnTheFlyError(TEXT("InitializeCookOnTheFly"))
```

<a id="sym-1123299"></a>

## UE::Cook::FWorkerRequestsRemote::AddCookOnTheFlyRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 81 · function

```
void UE::Cook::FWorkerRequestsRemote::AddCookOnTheFlyRequest(FFilePlatformRequest && Request)
```

AST · строки 81–84

```
83 Вызывает LogCalledCookOnTheFlyError(TEXT("AddCookOnTheFlyRequest"))
```

<a id="sym-1123300"></a>

## UE::Cook::FWorkerRequestsRemote::AddCookOnTheFlyCallback

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 86 · function

```
void UE::Cook::FWorkerRequestsRemote::AddCookOnTheFlyCallback(FSchedulerCallback && Callback)
```

AST · строки 86–89

```
88 Вызывает LogCalledCookOnTheFlyError(TEXT("AddCookOnTheFlyCallback"))
```

<a id="sym-1123301"></a>

## UE::Cook::FWorkerRequestsRemote::WaitForCookOnTheFlyEvents

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 91 · function

```
void UE::Cook::FWorkerRequestsRemote::WaitForCookOnTheFlyEvents(int TimeoutMs)
```

AST · строки 91–94

```
93 Вызывает LogCalledCookOnTheFlyError(TEXT("WaitForCookOnTheFlyEvents"))
```

<a id="sym-1123302"></a>

## UE::Cook::FWorkerRequestsRemote::AddEditorActionCallback

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 96 · function

```
void UE::Cook::FWorkerRequestsRemote::AddEditorActionCallback(FSchedulerCallback && Callback)
```

AST · строки 96–99

```
98 Вызывает LogCalledEditorActionError(TEXT("AddEditorActionCallback"))
```

<a id="sym-1123303"></a>

## UE::Cook::FWorkerRequestsRemote::AddPublicInterfaceRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 101 · function

```
void UE::Cook::FWorkerRequestsRemote::AddPublicInterfaceRequest(FFilePlatformRequest && Request,bool bForceFrontOfQueue)
```

AST · строки 101–104

```
103 Вызывает LogCalledPublicInterfaceError(TEXT("AddPublicInterfaceRequest"))
```

<a id="sym-1123304"></a>

## UE::Cook::FWorkerRequestsRemote::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 106 · function

```
void UE::Cook::FWorkerRequestsRemote::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

Передаёт управление ExternalRequests.RemapTargetPlatforms с аргументами Remap. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает ExternalRequests.RemapTargetPlatforms(Remap)
```

<a id="sym-1123305"></a>

## UE::Cook::FWorkerRequestsRemote::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 111 · function

```
void UE::Cook::FWorkerRequestsRemote::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

Передаёт управление ExternalRequests.OnRemoveSessionPlatform с аргументами TargetPlatform. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает ExternalRequests.OnRemoveSessionPlatform(TargetPlatform)
```

<a id="sym-1123306"></a>

## UE::Cook::FWorkerRequestsRemote::ReportDemotion

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 116 · function

```
void UE::Cook::FWorkerRequestsRemote::ReportDemotion(UE::Cook::FPackageData & PackageData,ESuppressCookReason Reason)
```

Передаёт управление CookWorkerClient.ReportDemotion с аргументами PackageData, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает CookWorkerClient.ReportDemotion(PackageData, Reason)
```

<a id="sym-1123307"></a>

## UE::Cook::FWorkerRequestsRemote::ReportPromoteToSaveComplete

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 121 · function

```
void UE::Cook::FWorkerRequestsRemote::ReportPromoteToSaveComplete(UE::Cook::FPackageData & PackageData)
```

Передаёт управление CookWorkerClient.ReportPromoteToSaveComplete с аргументами PackageData. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает CookWorkerClient.ReportPromoteToSaveComplete(PackageData)
```

<a id="sym-1123308"></a>

## UE::Cook::FWorkerRequestsRemote::GetInitializeConfigSettings

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 126 · function

```
void UE::Cook::FWorkerRequestsRemote::GetInitializeConfigSettings(UCookOnTheFlyServer & COTFS,const FString & OutputDirectoryOverride,UE::Cook::FInitializeConfigSettings & Settings)
```

AST · строки 126–130

```
129 Записывает в Settings значение CookWorkerClient.ConsumeInitializeConfigSettings()
```

<a id="sym-1123309"></a>

## UE::Cook::FWorkerRequestsRemote::GetBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 132 · function

```
void UE::Cook::FWorkerRequestsRemote::GetBeginCookConfigSettings(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext,UE::Cook::FBeginCookConfigSettings & Settings)
```

AST · строки 132–136

```
135 Записывает в Settings значение CookWorkerClient.ConsumeBeginCookConfigSettings()
```

<a id="sym-1123310"></a>

## UE::Cook::FWorkerRequestsRemote::GetBeginCookIncrementalFlags

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 138 · function

```
void UE::Cook::FWorkerRequestsRemote::GetBeginCookIncrementalFlags(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext)
```

AST · строки 138–166

```
140 Объявляет — const FBeginCookContextForWorker& DirectorBeginContext = CookWorkerClient.GetBeginCookContext();
142 Перебор — for (FBeginCookContextPlatform& PlatformContext : BeginContext.PlatformContexts)
144   Объявляет — const ITargetPlatform* TargetPlatform = PlatformContext.TargetPlatform;
145   Объявляет — const FBeginCookContextForWorkerPlatform* DirectorPlatformContext = Algo::FindByPredicate( DirectorBeginContext.PlatformContexts, [TargetPlatform](const FBeginCookContextForWorkerPlatform& Platform) { return Platform.TargetPlatform == TargetPlatform; });
150   Вызывает checkf(DirectorPlatformContext, TEXT("Director sent TargetPlatform %s, but this platform is not found in the DirectorBeginContext."), *TargetPlatform->PlatformName())
154   Объявляет — UE::Cook::FPlatformData* PlatformData = PlatformContext.PlatformData;
155   Вызывает PlatformContext.CookArtifactsCurrentSettings.Empty()
156   Записывает в PlatformContext.bHasMemoryResults значение false
157   Записывает в PlatformContext.bFullBuild значение DirectorPlatformContext->bFullBuild
158   Записывает в PlatformContext.bClearMemoryResults значение false
159   Записывает в PlatformContext.bPopulateMemoryResultsFromDiskResults значение false
160   Записывает в PlatformContext.bLegacyIterativeSharedBuild значение false
161   Записывает в PlatformContext.bWorkerOnSharedSandbox значение true
162   Записывает в PlatformData->bFullBuild значение PlatformContext.bFullBuild
163   Записывает в PlatformData->bLegacyIterativeSharedBuild значение PlatformContext.bLegacyIterativeSharedBuild
164   Записывает в PlatformData->bWorkerOnSharedSandbox значение PlatformContext.bWorkerOnSharedSandbox
```

<a id="sym-1123311"></a>

## UE::Cook::FWorkerRequestsRemote::GetBeginCookIncrementalFlags::__anon717fe5890102

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 147 · function

```
UE::Cook::FWorkerRequestsRemote::GetBeginCookIncrementalFlags::__anon717fe5890102(const FBeginCookContextForWorkerPlatform& Platform)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [TargetPlatform]
148 Возвращает Platform.TargetPlatform == TargetPlatform
```

<a id="sym-1123312"></a>

## UE::Cook::FWorkerRequestsRemote::GetDirectorCookMode

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 168 · function

```
ECookMode::Type UE::Cook::FWorkerRequestsRemote::GetDirectorCookMode(UCookOnTheFlyServer & COTFS)
```

Возвращает результат CookWorkerClient.GetDirectorCookMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает CookWorkerClient.GetDirectorCookMode()
```

<a id="sym-1123313"></a>

## UE::Cook::FWorkerRequestsRemote::LogCalledCookByTheBookError

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 173 · function

```
void UE::Cook::FWorkerRequestsRemote::LogCalledCookByTheBookError(const TCHAR * FunctionName) const
```

AST · строки 173–178

```
175 Вызывает check(FunctionName)
176 Вызывает UE_LOGF(LogCook, Error, "Calling %ls (a CookByTheBook function) is not allowed in a CookWorker.", FunctionName)
```

<a id="sym-1123314"></a>

## UE::Cook::FWorkerRequestsRemote::LogCalledCookOnTheFlyError

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 180 · function

```
void UE::Cook::FWorkerRequestsRemote::LogCalledCookOnTheFlyError(const TCHAR * FunctionName) const
```

AST · строки 180–184

```
182 Вызывает check(FunctionName)
183 Вызывает UE_LOGF(LogCook, Error, "Calling %ls (a CookOnTheFly function) is not allowed in a CookWorker.", FunctionName)
```

<a id="sym-1123315"></a>

## UE::Cook::FWorkerRequestsRemote::LogCalledPublicInterfaceError

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 186 · function

```
void UE::Cook::FWorkerRequestsRemote::LogCalledPublicInterfaceError(const TCHAR * FunctionName) const
```

AST · строки 186–192

```
188 Вызывает check(FunctionName)
189 Вызывает UE_LOGF(LogCook, Error, "Calling %ls (a CookOnTheFlyServer public interface function) is not allowed in a CookWorker.", FunctionName)
```

<a id="sym-1123316"></a>

## UE::Cook::FWorkerRequestsRemote::LogCalledEditorActionError

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 194 · function

```
void UE::Cook::FWorkerRequestsRemote::LogCalledEditorActionError(const TCHAR * FunctionName) const
```

AST · строки 194–199

```
196 Вызывает check(FunctionName)
197 Вызывает UE_LOGF(LogCook, Error, "Calling %ls (an editor-mode-only function) is not allowed in a CookWorker.", FunctionName)
```

<a id="sym-1123317"></a>

## UE::Cook::FWorkerRequestsRemote::LogAllRequestedFiles

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.cpp, строка 201 · function

```
void UE::Cook::FWorkerRequestsRemote::LogAllRequestedFiles()
```

Передаёт управление ExternalRequests.LogAllRequestedFiles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает ExternalRequests.LogAllRequestedFiles()
```

<a id="sym-1123318"></a>

## UE::Cook::FWorkerRequestsRemote::FWorkerRequestsRemote

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 32 · prototype

```
UE::Cook::FWorkerRequestsRemote::FWorkerRequestsRemote(UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123289)

<a id="sym-1123319"></a>

## UE::Cook::FWorkerRequestsRemote::HasExternalRequests

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 34 · prototype

```
bool UE::Cook::FWorkerRequestsRemote::HasExternalRequests() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123290)

<a id="sym-1123320"></a>

## UE::Cook::FWorkerRequestsRemote::GetNumExternalRequests

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 35 · prototype

```
int32 UE::Cook::FWorkerRequestsRemote::GetNumExternalRequests() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123291)

<a id="sym-1123321"></a>

## UE::Cook::FWorkerRequestsRemote::DequeueNextCluster

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 36 · prototype

```
EExternalRequestType UE::Cook::FWorkerRequestsRemote::DequeueNextCluster(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutBuildRequests)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123292)

<a id="sym-1123322"></a>

## UE::Cook::FWorkerRequestsRemote::DequeueSchedulerCallbacks

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 38 · prototype

```
bool UE::Cook::FWorkerRequestsRemote::DequeueSchedulerCallbacks(TArray<FSchedulerCallback> & OutCallbacks)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123293)

<a id="sym-1123323"></a>

## UE::Cook::FWorkerRequestsRemote::DequeueAllExternal

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 39 · prototype

```
void UE::Cook::FWorkerRequestsRemote::DequeueAllExternal(TArray<FSchedulerCallback> & OutCallbacks,TArray<FFilePlatformRequest> & OutCookRequests)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123294)

<a id="sym-1123324"></a>

## UE::Cook::FWorkerRequestsRemote::RemapTargetPlatforms

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 41 · prototype

```
void UE::Cook::FWorkerRequestsRemote::RemapTargetPlatforms(const TMap<ITargetPlatform *,ITargetPlatform * > & Remap)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123304)

<a id="sym-1123325"></a>

## UE::Cook::FWorkerRequestsRemote::OnRemoveSessionPlatform

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 42 · prototype

```
void UE::Cook::FWorkerRequestsRemote::OnRemoveSessionPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123305)

<a id="sym-1123326"></a>

## UE::Cook::FWorkerRequestsRemote::QueueDiscoveredPackage

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 43 · prototype

```
void UE::Cook::FWorkerRequestsRemote::QueueDiscoveredPackage(UCookOnTheFlyServer & COTFS,FPackageData & PackageData,FInstigator && Instigator,FDiscoveredPlatformSet && ReachablePlatforms,EUrgency Urgency,FGenerationHelper * ParentGenerationHelper)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123295)

<a id="sym-1123327"></a>

## UE::Cook::FWorkerRequestsRemote::EndQueueGeneratedPackages

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 46 · prototype

```
void UE::Cook::FWorkerRequestsRemote::EndQueueGeneratedPackages(UCookOnTheFlyServer & COTFS,FGenerationHelper & GenerationHelper)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123296)

<a id="sym-1123328"></a>

## UE::Cook::FWorkerRequestsRemote::AddStartCookByTheBookRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 47 · prototype

```
void UE::Cook::FWorkerRequestsRemote::AddStartCookByTheBookRequest(FFilePlatformRequest && Request)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123297)

<a id="sym-1123329"></a>

## UE::Cook::FWorkerRequestsRemote::InitializeCookOnTheFly

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 48 · prototype

```
void UE::Cook::FWorkerRequestsRemote::InitializeCookOnTheFly()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123298)

<a id="sym-1123330"></a>

## UE::Cook::FWorkerRequestsRemote::AddCookOnTheFlyRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 49 · prototype

```
void UE::Cook::FWorkerRequestsRemote::AddCookOnTheFlyRequest(FFilePlatformRequest && Request)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123299)

<a id="sym-1123331"></a>

## UE::Cook::FWorkerRequestsRemote::AddCookOnTheFlyCallback

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 50 · prototype

```
void UE::Cook::FWorkerRequestsRemote::AddCookOnTheFlyCallback(FSchedulerCallback && Callback)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123300)

<a id="sym-1123332"></a>

## UE::Cook::FWorkerRequestsRemote::WaitForCookOnTheFlyEvents

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 51 · prototype

```
void UE::Cook::FWorkerRequestsRemote::WaitForCookOnTheFlyEvents(int TimeoutMs)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123301)

<a id="sym-1123333"></a>

## UE::Cook::FWorkerRequestsRemote::AddEditorActionCallback

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 52 · prototype

```
void UE::Cook::FWorkerRequestsRemote::AddEditorActionCallback(FSchedulerCallback && Callback)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123302)

<a id="sym-1123334"></a>

## UE::Cook::FWorkerRequestsRemote::AddPublicInterfaceRequest

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 53 · prototype

```
void UE::Cook::FWorkerRequestsRemote::AddPublicInterfaceRequest(FFilePlatformRequest && Request,bool bForceFrontOfQueue)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123303)

<a id="sym-1123335"></a>

## UE::Cook::FWorkerRequestsRemote::ReportDemotion

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 55 · prototype

```
void UE::Cook::FWorkerRequestsRemote::ReportDemotion(UE::Cook::FPackageData & PackageData,ESuppressCookReason Reason)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123306)

<a id="sym-1123336"></a>

## UE::Cook::FWorkerRequestsRemote::ReportPromoteToSaveComplete

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 56 · prototype

```
void UE::Cook::FWorkerRequestsRemote::ReportPromoteToSaveComplete(UE::Cook::FPackageData & PackageData)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123307)

<a id="sym-1123337"></a>

## UE::Cook::FWorkerRequestsRemote::GetInitializeConfigSettings

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 57 · prototype

```
void UE::Cook::FWorkerRequestsRemote::GetInitializeConfigSettings(UCookOnTheFlyServer & COTFS,const FString & OutputOverrideDirectory,UE::Cook::FInitializeConfigSettings & Settings)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123308)

<a id="sym-1123338"></a>

## UE::Cook::FWorkerRequestsRemote::GetBeginCookConfigSettings

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 59 · prototype

```
void UE::Cook::FWorkerRequestsRemote::GetBeginCookConfigSettings(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext,UE::Cook::FBeginCookConfigSettings & Settings)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123309)

<a id="sym-1123339"></a>

## UE::Cook::FWorkerRequestsRemote::GetBeginCookIncrementalFlags

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 61 · prototype

```
void UE::Cook::FWorkerRequestsRemote::GetBeginCookIncrementalFlags(UCookOnTheFlyServer & COTFS,FBeginCookContext & BeginContext)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123310)

<a id="sym-1123340"></a>

## UE::Cook::FWorkerRequestsRemote::GetDirectorCookMode

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 62 · prototype

```
ECookMode::Type UE::Cook::FWorkerRequestsRemote::GetDirectorCookMode(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123312)

<a id="sym-1123341"></a>

## UE::Cook::FWorkerRequestsRemote::LogAllRequestedFiles

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 64 · prototype

```
void UE::Cook::FWorkerRequestsRemote::LogAllRequestedFiles()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123317)

<a id="sym-1123342"></a>

## UE::Cook::FWorkerRequestsRemote::LogCalledCookByTheBookError

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 67 · prototype

```
void UE::Cook::FWorkerRequestsRemote::LogCalledCookByTheBookError(const TCHAR * FunctionName) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123313)

<a id="sym-1123343"></a>

## UE::Cook::FWorkerRequestsRemote::LogCalledCookOnTheFlyError

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 68 · prototype

```
void UE::Cook::FWorkerRequestsRemote::LogCalledCookOnTheFlyError(const TCHAR * FunctionName) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123314)

<a id="sym-1123344"></a>

## UE::Cook::FWorkerRequestsRemote::LogCalledPublicInterfaceError

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 69 · prototype

```
void UE::Cook::FWorkerRequestsRemote::LogCalledPublicInterfaceError(const TCHAR * FunctionName) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123315)

<a id="sym-1123345"></a>

## UE::Cook::FWorkerRequestsRemote::LogCalledEditorActionError

Source/Editor/UnrealEd/Private/Cooker/WorkerRequestsRemote.h, строка 70 · prototype

```
void UE::Cook::FWorkerRequestsRemote::LogCalledEditorActionError(const TCHAR * FunctionName) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123316)

<a id="sym-1123346"></a>

## SCreditsScreen::Construct

Source/Editor/UnrealEd/Private/CreditsScreen.cpp, строка 35 · function

```
void SCreditsScreen::Construct(const FArguments & InArgs)
```

AST · строки 35–94

```
37 Записывает в PreviousScrollPosition значение 0.0f
38 Записывает в ScrollPixelsPerSecond значение 50.0f
39 Записывает в bIsPlaying значение true
41 Записывает в ActiveTimerHandle значение RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SCreditsScreen::RollCredits ) )
43 Объявляет — const FString Version = FEngineVersion::Current().ToString(FEngineBuildSettings::IsPerforceBuild() ? EVersionComponent::Branch : EVersionComponent::Patch);
45 Объявляет — FString CreditsText;
46 Вызывает FFileHelper::LoadFileToString(CreditsText, *( FPaths::EngineContentDir() + TEXT("Editor/Credits.rt") ))
47 Вызывает CreditsText.ReplaceInline(TEXT("%VERSION%"), *Version)
49 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ScrollBox, SScrollBox) .Style( FAppStyle::Get(), "ScrollBox" ) .OnUserScrolled(this, &SCreditsScreen::HandleUserScrolled) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SRichTextBlock) .Text(FText::FromString(CreditsText)) .TextStyle(FAppStyle::Get(), "Credits.Normal") .DecoratorStyleSet(&FAppStyle::Get()) .Justification(ETextJustify::Center) + SRichTextBlock::HyperlinkDecorator(TEXT("browser"), this, &SCreditsScreen::OnBrowserLinkClicked) ] ] ] + SOverlay::Slot() .VAlign(VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Credits.Button") .OnClicked(this, &SCreditsScreen::HandleTogglePlayPause) [ SNew(SImage) .Image(this, &SCreditsScreen::GetTogglePlayPauseBrush) ] ] ] ]
```

<a id="sym-1123347"></a>

## SCreditsScreen::RollCredits

Source/Editor/UnrealEd/Private/CreditsScreen.cpp, строка 96 · function

```
EActiveTimerReturnType SCreditsScreen::RollCredits(double InCurrentTime,float InDeltaTime)
```

AST · строки 96–103

```
98 Объявляет — float NewPixelOffset = ( ScrollPixelsPerSecond * InDeltaTime );
99 Вызывает ScrollBox->SetScrollOffset( ScrollBox->GetScrollOffset() + NewPixelOffset )
100 Записывает в PreviousScrollPosition значение ScrollBox->GetScrollOffset()
102 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1123348"></a>

## SCreditsScreen::HandleTogglePlayPause

Source/Editor/UnrealEd/Private/CreditsScreen.cpp, строка 105 · function

```
FReply SCreditsScreen::HandleTogglePlayPause()
```

AST · строки 105–125

```
107 Если ( bIsPlaying )
109   Записывает в bIsPlaying значение false
110   Если ( ActiveTimerHandle.IsValid() )
112     Вызывает UnRegisterActiveTimer( ActiveTimerHandle.Pin().ToSharedRef() )
115 Иначе
117   Записывает в bIsPlaying значение true
118   Если ( !ActiveTimerHandle.IsValid() )
120     Записывает в ActiveTimerHandle значение RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SCreditsScreen::RollCredits ) )
124 Возвращает FReply::Handled()
```

<a id="sym-1123349"></a>

## SCreditsScreen::HandleUserScrolled

Source/Editor/UnrealEd/Private/CreditsScreen.cpp, строка 127 · function

```
void SCreditsScreen::HandleUserScrolled(float ScrollOffset)
```

AST · строки 127–140

```
130 Если ( bIsPlaying && ScrollOffset < PreviousScrollPosition )
132   Записывает в bIsPlaying значение false
133   Если ( ActiveTimerHandle.IsValid() )
135     Вызывает UnRegisterActiveTimer( ActiveTimerHandle.Pin().ToSharedRef() )
139 Записывает в PreviousScrollPosition значение ScrollOffset
```

<a id="sym-1123350"></a>

## SCreditsScreen::GetTogglePlayPauseBrush

Source/Editor/UnrealEd/Private/CreditsScreen.cpp, строка 142 · function

```
const FSlateBrush * SCreditsScreen::GetTogglePlayPauseBrush() const
```

AST · строки 142–155

```
144 Объявляет — static FName PauseIcon(TEXT("Credits.Pause"));
145 Объявляет — static FName PlayIcon(TEXT("Credits.Play"));
147 Если ( bIsPlaying )
149   Возвращает FAppStyle::GetBrush(PauseIcon)
151 Иначе
153   Возвращает FAppStyle::GetBrush(PlayIcon)
```

<a id="sym-1123351"></a>

## SCreditsScreen::OnBrowserLinkClicked

Source/Editor/UnrealEd/Private/CreditsScreen.cpp, строка 157 · function

```
void SCreditsScreen::OnBrowserLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 157–165

```
159 Объявляет — const FString* url = Metadata.Find(TEXT("href"));
161 Если ( url != NULL )
163   Вызывает FPlatformProcess::LaunchURL(**url, NULL, NULL)
```

<a id="sym-1123352"></a>

## FCurveTableEditorUtils::FCurveTableEditorManager::Get

Source/Editor/UnrealEd/Private/CurveTableEditorUtils.cpp, строка 9 · function

```
FCurveTableEditorUtils::FCurveTableEditorManager & FCurveTableEditorUtils::FCurveTableEditorManager::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static TSharedRef< FCurveTableEditorManager > EditorManager(new FCurveTableEditorManager());
12 Возвращает *EditorManager
```

<a id="sym-1123353"></a>

## FCurveTableEditorUtils::BroadcastPreChange

Source/Editor/UnrealEd/Private/CurveTableEditorUtils.cpp, строка 15 · function

```
void FCurveTableEditorUtils::BroadcastPreChange(UCurveTable * CurveTable,ECurveTableChangeInfo Info)
```

AST · строки 15–18

```
17 Вызывает FCurveTableEditorManager::Get().PreChange(CurveTable, Info)
```

<a id="sym-1123354"></a>

## FCurveTableEditorUtils::BroadcastPostChange

Source/Editor/UnrealEd/Private/CurveTableEditorUtils.cpp, строка 20 · function

```
void FCurveTableEditorUtils::BroadcastPostChange(UCurveTable * CurveTable,ECurveTableChangeInfo Info)
```

AST · строки 20–23

```
22 Вызывает FCurveTableEditorManager::Get().PostChange(CurveTable, Info)
```

<a id="sym-1123355"></a>

## SDataTableStructComboBox::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 35 · prototype

```
SDataTableStructComboBox::DECLARE_DELEGATE_OneParam(FOnFillComboBoxStrings,TArray<TSharedPtr<FString>> &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFillComboBoxStrings,TArray<TSharedPtr<FString>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1123356"></a>

## SDataTableStructComboBox::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 37 · function

```
SDataTableStructComboBox::SLATE_BEGIN_ARGS(SDataTableStructComboBox)
```

AST · строки 37–49

```
38 Инициализирует — : _Content() , _ComboBoxStyle(&FCoreStyle::Get().GetWidgetStyle< FComboBoxStyle >("ComboBox")) , _ButtonStyle(nullptr) , _ItemStyle(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")) , _ContentPadding(_ComboBoxStyle->ContentPadding) , _ForegroundColor(FSlateColor::UseStyle()) , _OnStructSelected() , _InitiallySelectedItem(nullptr) , _Method() , _MaxListHeight(450.0f) , _HasDownArrow(true)
49 Пустое тело функции.
```

<a id="sym-1123357"></a>

## SDataTableStructComboBox::SLATE_DEFAULT_SLOT

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 52 · prototype

```
SDataTableStructComboBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-1123358"></a>

## SDataTableStructComboBox::ClearSelection

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 92 · prototype

```
void SDataTableStructComboBox::ClearSelection()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123372)

<a id="sym-1123359"></a>

## SDataTableStructComboBox::SetSelectedItem

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 94 · prototype

```
void SDataTableStructComboBox::SetSelectedItem(TSharedPtr<FString> InSelectedItem)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123373)

<a id="sym-1123360"></a>

## SDataTableStructComboBox::GetSelectedItem

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 97 · prototype

```
TSharedPtr<FString> SDataTableStructComboBox::GetSelectedItem()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123374)

Комментарий исходника

```
@return the item currently selected by the combo box.
```

<a id="sym-1123361"></a>

## SDataTableStructComboBox::RefreshOptions

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 104 · prototype

```
void SDataTableStructComboBox::RefreshOptions()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123377)

Комментарий исходника

```
Requests a list refresh after updating options
Call SetSelectedItem to update the selected item if required
@see SetSelectedItem
```

<a id="sym-1123362"></a>

## SDataTableStructComboBox::FindAssetDataForString

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 107 · prototype

```
const FAssetData * SDataTableStructComboBox::FindAssetDataForString(TSharedPtr<FString> StringOption) const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123378)

Комментарий исходника

```
Returns the asset data for a specific string, or null if not found
```

<a id="sym-1123363"></a>

## SDataTableStructComboBox::GetOrLoadStruct

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 110 · prototype

```
UScriptStruct * SDataTableStructComboBox::GetOrLoadStruct(const FAssetData * AssetData)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123379)

Комментарий исходника

```
Returns struct from AssetData, possibly loading it
```

<a id="sym-1123364"></a>

## SDataTableStructComboBox::GenerateMenuItemRow

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 115 · prototype

```
TSharedRef<ITableRow> SDataTableStructComboBox::GenerateMenuItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123380)

Комментарий исходника

```
Generate a row for the InItem in the combo box's list (passed in as OwnerTable). Do this by calling the user-specified OnGenerateWidget
```

<a id="sym-1123365"></a>

## SDataTableStructComboBox::OnMenuOpenChanged

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 118 · prototype

```
void SDataTableStructComboBox::OnMenuOpenChanged(bool bOpen)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123381)

Комментарий исходника

```
Called if the menu is closed
```

<a id="sym-1123366"></a>

## SDataTableStructComboBox::OnSelectionChanged_Internal

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 121 · prototype

```
void SDataTableStructComboBox::OnSelectionChanged_Internal(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123383)

Комментарий исходника

```
Invoked when the selection in the list changes
```

<a id="sym-1123367"></a>

## SDataTableStructComboBox::OnSearchTextChanged

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 124 · prototype

```
void SDataTableStructComboBox::OnSearchTextChanged(const FText & ChangedText)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123384)

Комментарий исходника

```
Invoked when the search text changes
```

<a id="sym-1123368"></a>

## SDataTableStructComboBox::GetSelectedText

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 127 · prototype

```
FText SDataTableStructComboBox::GetSelectedText() const
```

[Разбор связанной реализации](symbols-1124.md#sym-1123375)

Комментарий исходника

```
Text to display inside box
```

<a id="sym-1123369"></a>

## SDataTableStructComboBox::GetTooltipText

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 130 · prototype

```
FText SDataTableStructComboBox::GetTooltipText(TSharedPtr<FString> StringOption)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123376)

Комментарий исходника

```
Show tooltip text for a specific option
```

<a id="sym-1123370"></a>

## SDataTableStructComboBox::OnButtonClicked

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 133 · prototype

```
FReply SDataTableStructComboBox::OnButtonClicked()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123385)

Комментарий исходника

```
Handle clicking on the content menu
```

<a id="sym-1123371"></a>

## SDataTableStructComboBox::Construct

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 158 · function

```
void SDataTableStructComboBox::Construct(const FArguments & InArgs)
```

AST · строки 158–239

```
160 Вызывает check(InArgs._ComboBoxStyle)
162 Записывает в ItemStyle значение InArgs._ItemStyle
164 Записывает в MenuRowPadding значение InArgs._ComboBoxStyle->MenuRowPadding
167 Объявляет — const FComboButtonStyle& OurComboButtonStyle = InArgs._ComboBoxStyle->ComboButtonStyle;
168 Объявляет — const FButtonStyle* const OurButtonStyle = InArgs._ButtonStyle ? InArgs._ButtonStyle : &OurComboButtonStyle.ButtonStyle;
170 Записывает в this->OnStructSelected значение InArgs._OnStructSelected
172 Записывает в CustomScrollbar значение InArgs._CustomScrollbar
174 Объявляет — TSharedRef<SWidget> ComboBoxMenuContent = SNew(SBox) .MaxDesiredHeight(InArgs._MaxListHeight) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(this->SearchField, SEditableTextBox) .HintText(LOCTEXT("Search", "Search")) .OnTextChanged(this, &SDataTableStructComboBox::OnSearchTextChanged) ] + SVerticalBox::Slot() [ SAssignNew(this->ComboListView, SComboListType) .ListItemsSource(&CurrentOptions) .OnGenerateRow(this, &SDataTableStructComboBox::GenerateMenuItemRow) .OnSelectionChanged(this, &SDataTableStructComboBox::OnSelectionChanged_Internal) .SelectionMode(ESelectionMode::Single) .ExternalScrollbar(InArgs._CustomScrollbar) ] ];
199 Объявляет — TSharedPtr<SWidget> ButtonContent = InArgs._Content.Widget;
200 Если (InArgs._Content.Widget == SNullWidget::NullWidget)
202   Вызывает SAssignNew(ButtonContent, STextBlock) .Text(this, &SDataTableStructComboBox::GetSelectedText)
206 Вызывает SComboButton::Construct(SComboButton::FArguments() .ComboButtonStyle(&OurComboButtonStyle) .ButtonStyle(OurButtonStyle) .Method(InArgs._Method) .ButtonContent() [ ButtonContent.ToSharedRef() ] .MenuContent() [ ComboBoxMenuContent ] .HasDownArrow(InArgs._HasDownArrow) .ContentPadding(InArgs._ContentPadding) .ForegroundColor(InArgs._ForegroundColor) .OnMenuOpenChanged(this, &SDataTableStructComboBox::OnMenuOpenChanged) .IsFocusable(true) )
227 Вызывает SetMenuContentWidgetToFocus(SearchField)
230 Вызывает RefreshOptions()
234 Записывает в SelectedItem значение InArgs._InitiallySelectedItem
235 Если (TListTypeTraits<TSharedPtr<FString>>::IsPtrValid(SelectedItem))
237   Вызывает ComboListView->Private_SetItemSelection(SelectedItem, true)
```

<a id="sym-1123372"></a>

## SDataTableStructComboBox::ClearSelection

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 241 · function

```
void SDataTableStructComboBox::ClearSelection()
```

Передаёт управление ComboListView->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает ComboListView->ClearSelection()
```

<a id="sym-1123373"></a>

## SDataTableStructComboBox::SetSelectedItem

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 246 · function

```
void SDataTableStructComboBox::SetSelectedItem(TSharedPtr<FString> InSelectedItem)
```

AST · строки 246–256

```
248 Если (TListTypeTraits<TSharedPtr<FString>>::IsPtrValid(InSelectedItem))
250   Вызывает ComboListView->SetSelection(InSelectedItem)
252 Иначе
254   Вызывает ComboListView->ClearSelection()
```

<a id="sym-1123374"></a>

## SDataTableStructComboBox::GetSelectedItem

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 258 · function

```
TSharedPtr<FString> SDataTableStructComboBox::GetSelectedItem()
```

AST · строки 258–261

```
260 Возвращает SelectedItem
```

<a id="sym-1123375"></a>

## SDataTableStructComboBox::GetSelectedText

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 263 · function

```
FText SDataTableStructComboBox::GetSelectedText() const
```

AST · строки 263–271

```
265 Если (SelectedItem.IsValid())
267   Возвращает FText::FromString(*SelectedItem)
270 Возвращает FText::GetEmpty()
```

<a id="sym-1123376"></a>

## SDataTableStructComboBox::GetTooltipText

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 273 · function

```
FText SDataTableStructComboBox::GetTooltipText(TSharedPtr<FString> StringOption)
```

AST · строки 273–282

```
275 Объявляет — const FAssetData* FoundAsset = FindAssetDataForString(StringOption);
277 Если (FoundAsset)
279   Возвращает FText::FromString(FoundAsset->PackageName.ToString())
281 Возвращает FText::GetEmpty()
```

<a id="sym-1123377"></a>

## SDataTableStructComboBox::RefreshOptions

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 284 · function

```
void SDataTableStructComboBox::RefreshOptions()
```

AST · строки 284–301

```
286 Если (PossibleStructs.Num() == 0)
288   Вызывает FDataTableEditorUtils::GetPossibleStructAssetData(PossibleStructs)
290   Вызывает CurrentOptions.Reset()
291   Перебор — for (const FAssetData& FoundStruct : PossibleStructs)
293     Вызывает CurrentOptions.Add(MakeShareable(new FString(FoundStruct.AssetName.ToString())))
297 Если (!ComboListView->IsPendingRefresh())
299   Вызывает ComboListView->RequestListRefresh()
```

<a id="sym-1123378"></a>

## SDataTableStructComboBox::FindAssetDataForString

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 303 · function

```
const FAssetData * SDataTableStructComboBox::FindAssetDataForString(TSharedPtr<FString> StringOption) const
```

AST · строки 303–314

```
305 Вызывает check(CurrentOptions.Num() == PossibleStructs.Num())
306 Цикл — for (int32 i = 0; i < CurrentOptions.Num(); i++)
308   Если (StringOption == CurrentOptions[i])
310     Возвращает &PossibleStructs[i]
313 Возвращает nullptr
```

<a id="sym-1123379"></a>

## SDataTableStructComboBox::GetOrLoadStruct

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 316 · function

```
UScriptStruct * SDataTableStructComboBox::GetOrLoadStruct(const FAssetData * AssetData)
```

AST · строки 316–324

```
318 Если (!AssetData)
320   Возвращает nullptr
323 Возвращает Cast<UScriptStruct>(AssetData->GetAsset())
```

<a id="sym-1123380"></a>

## SDataTableStructComboBox::GenerateMenuItemRow

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 326 · function

```
TSharedRef<ITableRow> SDataTableStructComboBox::GenerateMenuItemRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 326–349

```
328 Объявляет — FString SearchToken = SearchField->GetText().ToString().ToLower();
329 Объявляет — EVisibility WidgetVisibility = EVisibility::Visible;
330 Если (!SearchToken.IsEmpty())
332   Если (InItem->ToLower().Find(SearchToken) < 0)
334     Записывает в WidgetVisibility значение EVisibility::Collapsed
338 Объявляет — TAttribute<FText> OnGetToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SDataTableStructComboBox::GetTooltipText, InItem));
340 Возвращает SNew(SComboRow<TSharedPtr<FString>>, OwnerTable) .Style(ItemStyle) .Visibility(WidgetVisibility) .Padding(MenuRowPadding) [ SNew(STextBlock) .Text(FText::FromString(*InItem)) .ToolTipText(OnGetToolTip) ]
```

<a id="sym-1123381"></a>

## SDataTableStructComboBox::OnMenuOpenChanged

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 351 · function

```
void SDataTableStructComboBox::OnMenuOpenChanged(bool bOpen)
```

AST · строки 351–371

```
353 Если (bOpen == false)
355   Если (TListTypeTraits<TSharedPtr<FString>>::IsPtrValid(SelectedItem))
358     Вызывает ComboListView->SetSelection(SelectedItem, ESelectInfo::OnNavigation)
359     Вызывает ComboListView->RequestScrollIntoView(SelectedItem, 0)
363   Объявляет — TSharedRef<SWidget> ThisRef = AsShared();
364   Вызывает FSlateApplication::Get().ForEachUser([&ThisRef](FSlateUser& User) { if (User.HasFocusedDescendants(ThisRef)) { User.SetFocus(ThisRef, EFocusCause::SetDirectly); } })
```

<a id="sym-1123382"></a>

## SDataTableStructComboBox::OnMenuOpenChanged::__anon9e5aea4f0102

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 364 · function

```
SDataTableStructComboBox::OnMenuOpenChanged::__anon9e5aea4f0102(FSlateUser& User)
```

Лямбда AST · строки 364–369

```
364 Захват лямбды — [&ThisRef]
365 Если (User.HasFocusedDescendants(ThisRef))
367   Вызывает User.SetFocus(ThisRef, EFocusCause::SetDirectly)
```

<a id="sym-1123383"></a>

## SDataTableStructComboBox::OnSelectionChanged_Internal

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 373 · function

```
void SDataTableStructComboBox::OnSelectionChanged_Internal(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 373–391

```
376 Если (SelectInfo != ESelectInfo::OnNavigation)
379   Если (ProposedSelection != SelectedItem)
381     Записывает в SelectedItem значение ProposedSelection
383     Объявляет — UScriptStruct* SelectedStruct = GetOrLoadStruct(FindAssetDataForString(SelectedItem));
385     Вызывает OnStructSelected.ExecuteIfBound(SelectedStruct)
389   Вызывает this->SetIsOpen(false)
```

<a id="sym-1123384"></a>

## SDataTableStructComboBox::OnSearchTextChanged

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 393 · function

```
void SDataTableStructComboBox::OnSearchTextChanged(const FText & ChangedText)
```

AST · строки 393–419

```
395 Объявляет — FString SearchToken = ChangedText.ToString().ToLower();
396 Цикл — for (int32 i = 0; i < CurrentOptions.Num(); i++)
398   Объявляет — TSharedPtr<ITableRow> Row = ComboListView->WidgetFromItem(CurrentOptions[i]);
399   Если (Row)
401     Если (SearchToken.IsEmpty())
403       Вызывает Row->AsWidget()->SetVisibility(EVisibility::Visible)
405     Иначе
405       Если (CurrentOptions[i]->ToLower().Find(SearchToken) >= 0)
407         Вызывает Row->AsWidget()->SetVisibility(EVisibility::Visible)
409       Иначе
411         Вызывает Row->AsWidget()->SetVisibility(EVisibility::Collapsed)
416 Вызывает ComboListView->RequestListRefresh()
418 Записывает в SelectedItem значение TSharedPtr< FString >()
```

<a id="sym-1123385"></a>

## SDataTableStructComboBox::OnButtonClicked

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 421 · function

```
FReply SDataTableStructComboBox::OnButtonClicked()
```

AST · строки 421–440

```
424 Если (this->IsOpen())
427   Объявляет — TArray<TSharedPtr<FString>> SelectedItems = ComboListView->GetSelectedItems();
428   Если (SelectedItems.Num() > 0)
430     Вызывает OnSelectionChanged_Internal(SelectedItems[0], ESelectInfo::Direct)
433 Иначе
435   Вызывает SearchField->SetText(FText::GetEmpty())
436   Вызывает RefreshOptions()
439 Возвращает SComboButton::OnButtonClicked()
```

<a id="sym-1123386"></a>

## FDataTableEditorUtils::MakeRowStructureComboBox

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 444 · function

```
TSharedRef<SWidget> FDataTableEditorUtils::MakeRowStructureComboBox(FOnDataTableStructSelected OnSelected)
```

AST · строки 444–450

```
446 Объявляет — TSharedRef<SDataTableStructComboBox> ComboBox = SNew(SDataTableStructComboBox) .OnStructSelected(OnSelected);
449 Возвращает ComboBox
```

<a id="sym-1123387"></a>

## FDataTableEditorUtils::FDataTableEditorManager::Get

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 452 · function

```
FDataTableEditorUtils::FDataTableEditorManager & FDataTableEditorUtils::FDataTableEditorManager::Get()
```

Границы Ctags · строки 452–456

```
454 Объявляет — static TSharedRef< FDataTableEditorManager > EditorManager(new FDataTableEditorManager());
455 Возвращает *EditorManager
```

<a id="sym-1123388"></a>

## FDataTableEditorUtils::RemoveRow

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 458 · function

```
bool FDataTableEditorUtils::RemoveRow(UDataTable * DataTable,FName Name)
```

AST · строки 458–478

```
460 Объявляет — bool bResult = false;
461 Если (DataTable && DataTable->RowStruct)
463   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveDataTableRow", "Remove Data Table Row"));
465   Вызывает BroadcastPreChange(DataTable, EDataTableChangeInfo::RowList)
466   Вызывает DataTable->Modify()
467   Объявляет — uint8* RowData = nullptr;
468   Объявляет — const bool bRemoved = DataTable->GetNonConstRowMap().RemoveAndCopyValueStable(Name, RowData);
469   Если (bRemoved && RowData)
471     Вызывает DataTable->RowStruct->DestroyStruct(RowData)
472     Вызывает FMemory::Free(RowData)
473     Записывает в bResult значение true
475   Вызывает BroadcastPostChange(DataTable, EDataTableChangeInfo::RowList)
477 Возвращает bResult
```

<a id="sym-1123389"></a>

## FDataTableEditorUtils::AddRow

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 480 · function

```
uint8 * FDataTableEditorUtils::AddRow(UDataTable * DataTable,FName RowName)
```

AST · строки 480–501

```
482 Если (!DataTable || (RowName == NAME_None) || (DataTable->GetRowMap().Find(RowName) != nullptr) || !DataTable->RowStruct)
484   Возвращает nullptr
487 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddDataTableRow", "Add Data Table Row"));
489 Вызывает BroadcastPreChange(DataTable, EDataTableChangeInfo::RowList)
490 Вызывает DataTable->Modify()
492 Объявляет — uint8* RowData = (uint8*)FMemory::Malloc(DataTable->RowStruct->GetStructureSize());
493 Вызывает DataTable->RowStruct->InitializeStruct(RowData)
497 Вызывает DataTable->AddRowInternal(RowName, RowData)
498 Вызывает DataTable->HandleDataTableChanged(RowName)
499 Вызывает BroadcastPostChange(DataTable, EDataTableChangeInfo::RowList)
500 Возвращает RowData
```

<a id="sym-1123390"></a>

## FDataTableEditorUtils::AddRowAboveOrBelowSelection

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 503 · function

```
uint8 * FDataTableEditorUtils::AddRowAboveOrBelowSelection(UDataTable * DataTable,const FName & RowName,const FName & NewRowName,ERowInsertionPosition InsertPosition)
```

AST · строки 503–560

```
505 Если (!DataTable || (NewRowName == NAME_None) || (DataTable->GetRowMap().Find(NewRowName) != nullptr) || !DataTable->RowStruct)
507   Возвращает nullptr
510 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddDataTableRowAboveBelow", "Add Data Table Row Above or Below"));
512 Объявляет — TArray<FName> OrderedRowNames;
513 Вызывает DataTable->GetRowMap().GenerateKeyArray(OrderedRowNames)
515 Объявляет — int32 CurrentRowIndex = OrderedRowNames.IndexOfByKey(RowName);
516 Если (CurrentRowIndex == INDEX_NONE)
518   Возвращает nullptr
521 Если (InsertPosition == ERowInsertionPosition::Below)
523   Обновляет CurrentRowIndex операцией += с 1
526 Вызывает OrderedRowNames.Insert(NewRowName, CurrentRowIndex)
529 Объявляет — TMap<FName, int32> NamesToNewIndex;
530 Цикл — for (int32 NameIndex = 0; NameIndex < OrderedRowNames.Num(); ++NameIndex)
532   Вызывает NamesToNewIndex.Add(OrderedRowNames[NameIndex], NameIndex)
536 Вызывает BroadcastPreChange(DataTable, EDataTableChangeInfo::RowList)
538 Вызывает DataTable->Modify()
541 Объявляет — uint8* RowData = (uint8*)FMemory::Malloc(DataTable->RowStruct->GetStructureSize());
544 Вызывает DataTable->RowStruct->InitializeStruct(RowData)
547 Вызывает DataTable->AddRowInternal(NewRowName, RowData)
550 Вызывает DataTable->GetNonConstRowMap().KeySort([&NamesToNewIndex](const FName& One, const FName& Two) -> bool { const int32 OneIndex = NamesToNewIndex.FindRef(One); const int32 TwoIndex = NamesToNewIndex.FindRef(Two); return OneIndex < TwoIndex; })
557 Вызывает BroadcastPostChange(DataTable, EDataTableChangeInfo::RowList)
559 Возвращает RowData
```

<a id="sym-1123391"></a>

## FDataTableEditorUtils::AddRowAboveOrBelowSelection::__anon9e5aea4f0202

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 551 · function

```
bool FDataTableEditorUtils::AddRowAboveOrBelowSelection::__anon9e5aea4f0202(const FName& One, const FName& Two)
```

Лямбда AST · строки 551–555

```
550 Захват лямбды — [&NamesToNewIndex]
552 Объявляет — const int32 OneIndex = NamesToNewIndex.FindRef(One);
553 Объявляет — const int32 TwoIndex = NamesToNewIndex.FindRef(Two);
554 Возвращает OneIndex < TwoIndex
```

<a id="sym-1123392"></a>

## FDataTableEditorUtils::DuplicateRow

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 563 · function

```
uint8 * FDataTableEditorUtils::DuplicateRow(UDataTable * DataTable,FName SourceRowName,FName RowName)
```

AST · строки 563–586

```
565 Если (!DataTable || (SourceRowName == NAME_None) || !DataTable->RowMap.Contains(SourceRowName) || DataTable->RowMap.Contains(RowName) || !DataTable->RowStruct)
567   Возвращает NULL
570 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateDataTableRow", "Duplicate Data Table Row"));
572 Вызывает BroadcastPreChange(DataTable, EDataTableChangeInfo::RowList)
573 Вызывает DataTable->Modify()
576 Объявляет — uint8* OldRowData = *DataTable->RowMap.Find(SourceRowName);
577 Объявляет — uint8* NewRowData = (uint8*)FMemory::Malloc(DataTable->RowStruct->GetStructureSize());
579 Вызывает DataTable->RowStruct->InitializeStruct(NewRowData)
580 Вызывает DataTable->RowStruct->CopyScriptStruct(NewRowData, OldRowData)
583 Вызывает DataTable->RowMap.Add(RowName, NewRowData)
584 Вызывает BroadcastPostChange(DataTable, EDataTableChangeInfo::RowList)
585 Возвращает NewRowData
```

<a id="sym-1123393"></a>

## FDataTableEditorUtils::RenameRow

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 588 · function

```
bool FDataTableEditorUtils::RenameRow(UDataTable * DataTable,FName OldName,FName NewName)
```

AST · строки 588–609

```
590 Объявляет — bool bResult = false;
591 Если (DataTable)
593   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameDataTableRow", "Rename Data Table Row"));
595   Вызывает BroadcastPreChange(DataTable, EDataTableChangeInfo::RowList)
596   Вызывает DataTable->Modify()
598   Объявляет — uint8* RowData = nullptr;
599   Объявляет — const bool bValidnewName = (NewName != NAME_None) && !DataTable->GetRowMap().Find(NewName);
600   Объявляет — const bool bRemoved = bValidnewName && DataTable->GetNonConstRowMap().RemoveAndCopyValue(OldName, RowData);
601   Если (bRemoved)
603     Записывает в DataTable->GetNonConstRowMap().FindOrAdd(NewName) значение RowData
604     Записывает в bResult значение true
606   Вызывает BroadcastPostChange(DataTable, EDataTableChangeInfo::RowList)
608 Возвращает bResult
```

<a id="sym-1123394"></a>

## FDataTableEditorUtils::MoveRow

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 611 · function

```
bool FDataTableEditorUtils::MoveRow(UDataTable * DataTable,FName RowName,ERowMoveDirection Direction,int32 NumRowsToMoveBy)
```

AST · строки 611–685

```
613 Если (!DataTable)
615   Возвращает false
622 Объявляет — TArray<FName> OrderedRowNames;
623 Вызывает DataTable->GetRowMap().GenerateKeyArray(OrderedRowNames)
625 Объявляет — const int32 CurrentRowIndex = OrderedRowNames.IndexOfByKey(RowName);
626 Если (CurrentRowIndex == INDEX_NONE)
628   Возвращает false
632 Объявляет — int32 NewRowIndex = INDEX_NONE;
633 Выбор ветви — switch(Direction)
635   Ветка ERowMoveDirection::Up
636     Записывает в NewRowIndex значение FMath::Clamp(CurrentRowIndex - NumRowsToMoveBy, 0, OrderedRowNames.Num() - 1)
637     Выходит из ближайшего цикла или switch — break;
639   Ветка ERowMoveDirection::Down
640     Записывает в NewRowIndex значение FMath::Clamp(CurrentRowIndex + NumRowsToMoveBy, 0, OrderedRowNames.Num() - 1)
641     Выходит из ближайшего цикла или switch — break;
643   Ветка default
644     Выходит из ближайшего цикла или switch — break;
647 Если (NewRowIndex == INDEX_NONE)
649   Возвращает false
652 Если (CurrentRowIndex == NewRowIndex)
655   Возвращает true
659 Вызывает OrderedRowNames.RemoveAt(CurrentRowIndex, EAllowShrinking::No)
660 Вызывает OrderedRowNames.Insert(RowName, NewRowIndex)
663 Объявляет — TMap<FName, int32> NamesToNewIndex;
664 Цикл — for (int32 NameIndex = 0; NameIndex < OrderedRowNames.Num(); ++NameIndex)
666   Вызывает NamesToNewIndex.Add(OrderedRowNames[NameIndex], NameIndex)
669 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveDataTableRow", "Move Data Table Row"));
671 Вызывает BroadcastPreChange(DataTable, EDataTableChangeInfo::RowList)
672 Вызывает DataTable->Modify()
675 Вызывает DataTable->GetNonConstRowMap().KeySort([&NamesToNewIndex](const FName& One, const FName& Two) -> bool { const int32 OneIndex = NamesToNewIndex.FindRef(One); const int32 TwoIndex = NamesToNewIndex.FindRef(Two); return OneIndex < TwoIndex; })
682 Вызывает BroadcastPostChange(DataTable, EDataTableChangeInfo::RowList)
684 Возвращает true
```

<a id="sym-1123395"></a>

## FDataTableEditorUtils::MoveRow::__anon9e5aea4f0302

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 676 · function

```
bool FDataTableEditorUtils::MoveRow::__anon9e5aea4f0302(const FName& One, const FName& Two)
```

Лямбда AST · строки 676–680

```
675 Захват лямбды — [&NamesToNewIndex]
677 Объявляет — const int32 OneIndex = NamesToNewIndex.FindRef(One);
678 Объявляет — const int32 TwoIndex = NamesToNewIndex.FindRef(Two);
679 Возвращает OneIndex < TwoIndex
```

<a id="sym-1123396"></a>

## FDataTableEditorUtils::SelectRow

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 687 · function

```
bool FDataTableEditorUtils::SelectRow(const UDataTable * DataTable,FName RowName)
```

AST · строки 687–694

```
689 Перебор — for (auto Listener : FDataTableEditorManager::Get().GetListeners())
691   Вызывает static_cast<INotifyOnDataTableChanged*>(Listener)->SelectionChange(DataTable, RowName)
693 Возвращает true
```

<a id="sym-1123397"></a>

## FDataTableEditorUtils::DiffersFromDefault

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 696 · function

```
bool FDataTableEditorUtils::DiffersFromDefault(UDataTable * DataTable,FName RowName)
```

AST · строки 696–711

```
698 Объявляет — bool bDiffers = false;
700 Если (DataTable && DataTable->GetRowMap().Contains(RowName))
702   Объявляет — uint8* RowData = DataTable->GetRowMap()[RowName];
704   Если (const UUserDefinedStruct* UDStruct = Cast<const UUserDefinedStruct>(DataTable->RowStruct))
706     Возвращает !UDStruct->CompareScriptStruct(RowData, UDStruct->GetDefaultInstance(), PPF_None)
710 Возвращает bDiffers
```

<a id="sym-1123398"></a>

## FDataTableEditorUtils::ResetToDefault

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 713 · function

```
bool FDataTableEditorUtils::ResetToDefault(UDataTable * DataTable,FName RowName)
```

AST · строки 713–736

```
715 Объявляет — bool bResult = false;
717 Если (DataTable && DataTable->GetRowMap().Contains(RowName))
719   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetDataTableRowToDefault", "Reset Data Table Row to Default Values"));
721   Вызывает BroadcastPreChange(DataTable, EDataTableChangeInfo::RowData)
722   Вызывает DataTable->Modify()
724   Объявляет — uint8* RowData = DataTable->GetRowMap()[RowName];
726   Если (const UUserDefinedStruct* UDStruct = Cast<const UUserDefinedStruct>(DataTable->RowStruct))
728     Вызывает UDStruct->InitializeDefaultValue(RowData)
729     Записывает в bResult значение true
732   Вызывает BroadcastPostChange(DataTable, EDataTableChangeInfo::RowData)
735 Возвращает bResult
```

<a id="sym-1123399"></a>

## FDataTableEditorUtils::BroadcastPreChange

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 738 · function

```
void FDataTableEditorUtils::BroadcastPreChange(UDataTable * DataTable,EDataTableChangeInfo Info)
```

AST · строки 738–741

```
740 Вызывает FDataTableEditorManager::Get().PreChange(DataTable, Info)
```

<a id="sym-1123400"></a>

## FDataTableEditorUtils::BroadcastPostChange

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 743 · function

```
void FDataTableEditorUtils::BroadcastPostChange(UDataTable * DataTable,EDataTableChangeInfo Info)
```

AST · строки 743–754

```
745 Если (DataTable && (EDataTableChangeInfo::RowList == Info))
747   Цикл — for (TObjectIterator<UK2Node_GetDataTableRow> It(RF_Transient | RF_ClassDefaultObject, /** bIncludeDerivedClasses */ true, /** InternalExcludeFlags */ EInternalObjectFlags::Garbage); It; ++It)
749     Вызывает It->OnDataTableRowListChanged(DataTable)
752 Вызывает FDataTableEditorManager::Get().PostChange(DataTable, Info)
753 Вызывает DataTable->OnDataTableChanged().Broadcast()
```

<a id="sym-1123401"></a>

## FDataTableEditorUtils::CacheDataTableForEditing

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 756 · function

```
void FDataTableEditorUtils::CacheDataTableForEditing(const UDataTable * DataTable,TArray<FDataTableEditorColumnHeaderDataPtr> & OutAvailableColumns,TArray<FDataTableEditorRowListViewDataPtr> & OutAvailableRows)
```

AST · строки 756–766

```
758 Если (!DataTable || !DataTable->RowStruct)
760   Вызывает OutAvailableColumns.Empty()
761   Вызывает OutAvailableRows.Empty()
762   Завершает вызов без значения
765 Вызывает CacheDataForEditing(DataTable->RowStruct, DataTable->GetRowMap(), OutAvailableColumns, OutAvailableRows)
```

<a id="sym-1123402"></a>

## FDataTableEditorUtils::CacheDataForEditing

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 768 · function

```
void FDataTableEditorUtils::CacheDataForEditing(const UScriptStruct * RowStruct,const TMap<FName,uint8 * > & RowMap,TArray<FDataTableEditorColumnHeaderDataPtr> & OutAvailableColumns,TArray<FDataTableEditorRowListViewDataPtr> & OutAvailableRows)
```

AST · строки 768–866

```
770 Объявляет — TArray<FDataTableEditorColumnHeaderDataPtr> OldColumns = OutAvailableColumns;
771 Объявляет — TArray<FDataTableEditorRowListViewDataPtr> OldRows = OutAvailableRows;
774 Объявляет — TArray<const FProperty*> StructProps;
775 Цикл — for (TFieldIterator<const FProperty> It(RowStruct); It; ++It)
777   Объявляет — const FProperty* Prop = *It;
778   Вызывает check(Prop)
779   Если (!Prop->HasAnyPropertyFlags(CPF_Deprecated) && !Prop->HasMetaData(FName(TEXT("HideFromDataTableEditorColumn"))))
781     Вызывает StructProps.Add(Prop)
785 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
786 Объявляет — const FTextBlockStyle& CellTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("DataTableEditor.CellText");
787 Объявляет — static const float CellPadding = 10.0f;
790 Вызывает OutAvailableColumns.Reset(StructProps.Num())
791 Цикл — for (int32 Index = 0; Index < StructProps.Num(); ++Index)
793   Объявляет — const FProperty* Prop = StructProps[Index];
794   Объявляет — const FText PropertyDisplayName = DataTableUtils::GetPropertyDisplayName(Prop, FName::NameToDisplayString(Prop->GetName(), Prop->IsA<FBoolProperty>()));
796   Объявляет — FDataTableEditorColumnHeaderDataPtr CachedColumnData;
799   Если (Index >= OldColumns.Num() || OldColumns[Index]->ColumnId != Prop->GetFName() || !OldColumns[Index]->DisplayName.EqualTo(PropertyDisplayName))
801     Записывает в CachedColumnData значение MakeShareable(new FDataTableEditorColumnHeaderData())
802     Записывает в CachedColumnData->ColumnId значение Prop->GetFName()
803     Записывает в CachedColumnData->DisplayName значение PropertyDisplayName
804     Записывает в CachedColumnData->Property значение Prop
806   Иначе
808     Записывает в CachedColumnData значение OldColumns[Index]
811     Записывает в CachedColumnData->Property значение Prop
814   Записывает в CachedColumnData->DesiredColumnWidth значение static_cast<float>(FontMeasure->Measure(CachedColumnData->DisplayName, CellTextStyle.Font).X + CellPadding)
816   Вызывает OutAvailableColumns.Add(CachedColumnData)
820 Вызывает OutAvailableRows.Reset(RowMap.Num())
821 Объявляет — int32 Index = 0;
822 Цикл — for (auto RowIt = RowMap.CreateConstIterator(); RowIt; ++RowIt, ++Index)
824   Объявляет — FText RowName = FText::FromName(RowIt->Key);
825   Объявляет — FDataTableEditorRowListViewDataPtr CachedRowData;
828   Если (Index >= OldRows.Num() || OldRows[Index]->RowId != RowIt->Key || !OldRows[Index]->DisplayName.EqualTo(RowName))
830     Записывает в CachedRowData значение MakeShareable(new FDataTableEditorRowListViewData())
831     Записывает в CachedRowData->RowId значение RowIt->Key
832     Записывает в CachedRowData->DisplayName значение RowName
833     Вызывает CachedRowData->CellData.Reserve(StructProps.Num())
835   Иначе
837     Записывает в CachedRowData значение OldRows[Index]
838     Вызывает CachedRowData->CellData.Reset(StructProps.Num())
841   Записывает в CachedRowData->DesiredRowHeight значение FontMeasure->GetMaxCharacterHeight(CellTextStyle.Font)
842   Записывает в CachedRowData->RowNum значение Index + 1
846   Объявляет — const uint8* RowData = RowIt.Value();
847   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < StructProps.Num(); ++ColumnIndex)
849     Объявляет — const FProperty* Prop = StructProps[ColumnIndex];
850     Объявляет — FDataTableEditorColumnHeaderDataPtr CachedColumnData = OutAvailableColumns[ColumnIndex];
852     Объявляет — const FText CellText = DataTableUtils::GetPropertyValueAsText(Prop, RowData);
853     Вызывает CachedRowData->CellData.Add(CellText)
855     Объявляет — const FVector2D CellTextSize = FontMeasure->Measure(CellText, CellTextStyle.Font);
857     Записывает в CachedRowData->DesiredRowHeight значение static_cast<float>(FMath::Max(CachedRowData->DesiredRowHeight, CellTextSize.Y))
859     Объявляет — const float CellWidth = static_cast<float>(CellTextSize.X + CellPadding);
860     Записывает в CachedColumnData->DesiredColumnWidth значение FMath::Max(CachedColumnData->DesiredColumnWidth, CellWidth)
864   Вызывает OutAvailableRows.Add(CachedRowData)
```

<a id="sym-1123403"></a>

## FDataTableEditorUtils::GetPossibleStructs

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 868 · function

```
TArray<UScriptStruct * > FDataTableEditorUtils::GetPossibleStructs()
```

AST · строки 868–885

```
870 Объявляет — TArray< UScriptStruct* > RowStructs;
873 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
875   Объявляет — UScriptStruct* Struct = *It;
876   Если (IsValidTableStruct(Struct))
878     Вызывает RowStructs.Add(Struct)
882 Вызывает RowStructs.Sort()
884 Возвращает RowStructs
```

<a id="sym-1123404"></a>

## FDataTableEditorUtils::GetPossibleStructAssetData

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 887 · function

```
void FDataTableEditorUtils::GetPossibleStructAssetData(TArray<FAssetData> & StructAssets)
```

AST · строки 887–916

```
889 Вызывает StructAssets.Reset()
892 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
894   Объявляет — UScriptStruct* Struct = *It;
895   Если (IsValidTableStruct(Struct))
897     Вызывает StructAssets.Add(FAssetData(Struct))
902 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
903 Объявляет — TArray<FAssetData> AssetData;
904 Вызывает AssetRegistryModule.Get().GetAssetsByClass(UUserDefinedStruct::StaticClass()->GetClassPathName(), AssetData)
906 Цикл — for (int32 AssetIndex = 0; AssetIndex < AssetData.Num(); ++AssetIndex)
908   Объявляет — const FAssetData& Asset = AssetData[AssetIndex];
909   Если (Asset.IsValid() && !Asset.IsAssetLoaded())
911     Вызывает StructAssets.Add(Asset)
915 Вызывает StructAssets.Sort([](const FAssetData& A, const FAssetData& B) { return A.AssetName.LexicalLess(B.AssetName); })
```

<a id="sym-1123405"></a>

## FDataTableEditorUtils::GetPossibleStructAssetData::__anon9e5aea4f0402

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 915 · function

```
FDataTableEditorUtils::GetPossibleStructAssetData::__anon9e5aea4f0402(const FAssetData& A, const FAssetData& B)
```

Лямбда AST · строки 915–915

```
915 Захват лямбды — []
915 Возвращает A.AssetName.LexicalLess(B.AssetName)
```

<a id="sym-1123406"></a>

## FDataTableEditorUtils::IsValidTableStruct

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 918 · function

```
bool FDataTableEditorUtils::IsValidTableStruct(const UScriptStruct * Struct)
```

AST · строки 918–928

```
920 Объявляет — const UScriptStruct* TableRowStruct = FTableRowBase::StaticStruct();
923 Объявляет — const bool bBasedOnTableRowBase = TableRowStruct && Struct->IsChildOf(TableRowStruct) && (Struct != TableRowStruct);
924 Объявляет — const bool bUDStruct = Struct->IsA<UUserDefinedStruct>();
925 Объявляет — const bool bValidStruct = (Struct->GetOutermost() != GetTransientPackage());
927 Возвращает (bBasedOnTableRowBase || bUDStruct) && bValidStruct
```

<a id="sym-1123407"></a>

## FDataTableEditorUtils::AddSearchForReferencesContextMenu

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 930 · function

```
void FDataTableEditorUtils::AddSearchForReferencesContextMenu(FDetailWidgetRow & RowNameDetailWidget,FExecuteAction SearchForReferencesAction)
```

AST · строки 930–939

```
932 Если (SearchForReferencesAction.IsBound() && FEditorDelegates::OnOpenReferenceViewer.IsBound())
934   Вызывает RowNameDetailWidget.AddCustomContextMenuAction(FUIAction(SearchForReferencesAction), NSLOCTEXT("FDataTableRowUtils", "FDataTableRowUtils_SearchForReferences", "Find Row References"), NSLOCTEXT("FDataTableRowUtils", "FDataTableRowUtils_SearchForReferencesTooltip", "Find assets that reference this Row"), FSlateIcon())
```

<a id="sym-1123408"></a>

## FDataTableEditorUtils::GetHandleShortDescription

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 941 · function

```
FText FDataTableEditorUtils::GetHandleShortDescription(const UObject * TableAsset,FName RowName)
```

AST · строки 941–983

```
943 Объявляет — FText TableNameText = LOCTEXT("Description_None", "None");
944 Объявляет — FText RowNameText = TableNameText;
945 Объявляет — const int32 MaxChars = 15;
946 Объявляет — FString More = TEXT("...");
948 Если (!TableAsset && RowName.IsNone())
951   Возвращает TableNameText
954 Если (TableAsset)
956   Объявляет — FString TempString = TableAsset->GetName();
959   Если (TempString.Len() > MaxChars)
961     Вызывает TempString.LeftInline(MaxChars - More.Len())
962     Вызывает TempString.Append(More)
965   Записывает в TableNameText значение FText::AsCultureInvariant(TempString)
968 Если (!RowName.IsNone())
970   Объявляет — FString TempString = RowName.ToString();
973   Если (TempString.Len() > MaxChars)
975     Вызывает TempString.RightInline(MaxChars - More.Len())
976     Вызывает TempString.InsertAt(0, More)
979   Записывает в RowNameText значение FText::AsCultureInvariant(TempString)
982 Возвращает FText::Format(LOCTEXT("HandlePreviewFormat", "{0}[{1}]"), TableNameText, RowNameText)
```

<a id="sym-1123409"></a>

## FDataTableEditorUtils::GetRowTypeInfoTooltipText

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 985 · function

```
FText FDataTableEditorUtils::GetRowTypeInfoTooltipText(FDataTableEditorColumnHeaderDataPtr ColumnHeaderDataPtr)
```

AST · строки 985–1016

```
987 Если (ColumnHeaderDataPtr.IsValid())
989   Объявляет — const FProperty* Property = ColumnHeaderDataPtr->Property;
990   Если (Property)
992     Объявляет — const FFieldClass* PropertyClass = Property->GetClass();
993     Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(Property);
994     Если (StructProp)
996       Объявляет — FString TypeName = FName::NameToDisplayString(Property->GetCPPType(), Property->IsA<FBoolProperty>());
997       Если (TypeName.Len())
1000         Если (TypeName.StartsWith("F", ESearchCase::CaseSensitive) && TypeName.Len() > 1 && FChar::IsUpper(TypeName.GetCharArray()[1]))
1002           Вызывает TypeName.RemoveFromStart("F")
1004         Возвращает FText::FromString(TypeName)
1007     Если (PropertyClass)
1009       Возвращает FText::FromString(PropertyClass->GetDescription())
1015 Возвращает FText::GetEmpty()
```

<a id="sym-1123410"></a>

## FDataTableEditorUtils::GetRowTypeTooltipDocExcerptName

Source/Editor/UnrealEd/Private/DataTableEditorUtils.cpp, строка 1018 · function

```
FString FDataTableEditorUtils::GetRowTypeTooltipDocExcerptName(FDataTableEditorColumnHeaderDataPtr ColumnHeaderDataPtr)
```

AST · строки 1018–1062

```
1020 Если (ColumnHeaderDataPtr.IsValid())
1022   Объявляет — const FProperty* Property = ColumnHeaderDataPtr->Property;
1023   Если (Property)
1025     Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(Property);
1026     Если (StructProp)
1028       Если (StructProp->Struct == TBaseStructure<FSoftObjectPath>::Get())
1030         Возвращает "SoftObject"
1032       Если (StructProp->Struct == TBaseStructure<FSoftClassPath>::Get())
1034         Возвращает "SoftClass"
1036       Объявляет — FString TypeName = FName::NameToDisplayString(Property->GetCPPType(), Property->IsA<FBoolProperty>());
1037       Если (TypeName.Len())
1040         Если (TypeName.StartsWith("F", ESearchCase::CaseSensitive) && TypeName.Len() > 1 && FChar::IsUpper(TypeName.GetCharArray()[1]))
1042           Вызывает TypeName.RemoveFromStart("F")
1044         Возвращает TypeName
1047     Объявляет — const FFieldClass* PropertyClass = Property->GetClass();
1048     Если (PropertyClass)
1050       Если (PropertyClass == FStrProperty::StaticClass())
1052         Возвращает "String"
1054       Объявляет — FString PropertyClassName = PropertyClass->GetName();
1055       Вызывает PropertyClassName.RemoveFromEnd("Property")
1056       Возвращает PropertyClassName
1061 Возвращает ""
```

<a id="sym-1123411"></a>

## FDebugToolExec::EditObject

Source/Editor/UnrealEd/Private/DebugToolExec.cpp, строка 38 · function

```
void FDebugToolExec::EditObject(UObject * Object,bool bShouldShowNonEditable)
```

AST · строки 38–81

```
40 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
42   Записывает в GDisallowNetworkTravel значение true
45 Операция — struct Local { /** Delegate to show all properties */ static bool IsPropertyVisible( const FPropertyAndParent& PropertyAndParent, bool bInShouldShowNonEditable ) { return bInShouldShowNonEditable; } }
54 Объявляет — FDetailsViewArgs Args;
55 Записывает в Args.bHideSelectionTip значение true
57 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
58 Объявляет — TSharedPtr<IDetailsView> DetailsView = PropertyModule.CreateDetailView(Args);
59 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateStatic(&Local::IsPropertyVisible, bShouldShowNonEditable))
60 Вызывает DetailsView->SetObject(Object)
63 Вызывает FSlateApplication::Get().AddWindow ( SNew(SWindow) .ClientSize(FVector2D(400,600)) .Title( FText::FromString( Object->GetName() ) ) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) [ DetailsView.ToSharedRef() ] ] ] )
```

<a id="sym-1123412"></a>

## FDebugToolExec::EditObject::Local::IsPropertyVisible

Source/Editor/UnrealEd/Private/DebugToolExec.cpp, строка 48 · function

```
bool FDebugToolExec::EditObject::Local::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent,bool bInShouldShowNonEditable)
```

AST · строки 48–51

```
50 Возвращает bInShouldShowNonEditable
```

<a id="sym-1123413"></a>

## FDebugToolExec::Exec_Editor

Source/Editor/UnrealEd/Private/DebugToolExec.cpp, строка 90 · function

```
bool FDebugToolExec::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 90–302

```
93 Ветка препроцессора — #if UE_BUILD_SHIPPING || UE_BUILD_TEST
94   Если (GEngine->GetNetMode(InWorld) != NM_Standalone || (GEngine->GetWorldContextFromWorldChecked(InWorld).PendingNetGame != NULL))
96     Возвращает 0
99   Фрагмент с неоднозначным синтаксисом — else
101 Если ( FParse::Command(&Cmd,TEXT("EDITDEFAULT")) )
104   Если (!GIsEditor)
106     Объявляет — UClass* Class = nullptr;
107     Объявляет — FString ClassName;
108     Если (FParse::Value(Cmd, TEXT("CLASS="), ClassName))
110       Записывает в Class значение FindFirstObject<UClass>(*ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("parsing FDebugToolExec class"))
112     Иначе
112       Если (FParse::Token(Cmd, ClassName, true))
114         Записывает в Class значение FindFirstObject<UClass>(*ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("parsing FDebugToolExec class"))
117     Если (Class)
119       Вызывает EditObject(Class->GetDefaultObject(), true)
121     Иначе
123       Вызывает Ar.Logf( TEXT("Missing class") )
126   Возвращает 1
128 Иначе
128   Если (FParse::Command(&Cmd,TEXT("EDITOBJECT")))
130     Объявляет — UClass* SearchClass = nullptr;
131     Объявляет — UObject* FoundObj = nullptr;
132     Объявляет — FString ClassName;
134     Если (FParse::Value(Cmd, TEXT("CLASS="), ClassName))
136       Записывает в SearchClass значение FindFirstObject<UClass>(*ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("parsing FDebugToolExec class"))
138     Если (SearchClass)
141       Цикл — for (FThreadSafeObjectIterator It(SearchClass); It && FoundObj == NULL; ++It)
143         Если (IsValid(*It) && !It->IsTemplate())
145           Записывает в FoundObj значение *It
150     Иначе
152       Объявляет — FName searchName;
153       Объявляет — FString SearchPathName;
154       Если ( FParse::Value(Cmd, TEXT("NAME="), searchName) )
157         Цикл — for( TObjectIterator<UObject> It; It && FoundObj == NULL; ++It )
159           Если (It->GetFName() == searchName)
161             Записывает в FoundObj значение *It
165       Иначе
165         Если ( FParse::Token(Cmd,SearchPathName, true) )
167           Записывает в FoundObj значение FindFirstObject<UObject>(*SearchPathName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("parsing FDebugToolExec object"))
172     Если (FoundObj != NULL)
175       Если (!GIsEditor || (!FoundObj->IsTemplate() && FoundObj->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor)))
177         Вызывает EditObject(FoundObj, true)
180     Иначе
182       Вызывает Ar.Logf(TEXT("Target not found"))
184     Возвращает 1
186   Иначе
186     Если (FParse::Command(&Cmd,TEXT("EDITARCHETYPE")))
188       Объявляет — UObject* foundObj = NULL;
190       Объявляет — FString SearchPathName;
191       Если (FParse::Token(Cmd, SearchPathName, true))
193         Записывает в foundObj значение FindFirstObject<UObject>(*SearchPathName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("EDITARCHETYPE"))
197       Если (foundObj != NULL)
200         Если (!GIsEditor || (!foundObj->IsTemplate() && foundObj->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor)))
202           Вызывает EditObject(foundObj, false)
205       Иначе
207         Вызывает Ar.Logf(TEXT("Target not found"))
209       Возвращает 1
212     Иначе
212       Если ( FParse::Command(&Cmd,TEXT("EDITACTOR")) )
214         Объявляет — UClass* Class = nullptr;
215         Объявляет — AActor* Found = nullptr;
216         Объявляет — FString ClassName;
218         Если (FParse::Command(&Cmd, TEXT("TRACE")))
220           Объявляет — APlayerController* PlayerController = InWorld->GetGameInstance() ? InWorld->GetGameInstance()->GetFirstLocalPlayerController() : nullptr;
221           Если (PlayerController != nullptr)
224             Объявляет — FVector PlayerLocation;
225             Объявляет — FRotator PlayerRotation;
226             Вызывает PlayerController->GetPlayerViewPoint(PlayerLocation, PlayerRotation)
227             Объявляет — FHitResult Hit(1.0f);
228             Вызывает PlayerController->GetWorld()->LineTraceSingleByChannel(Hit, PlayerLocation, PlayerLocation + PlayerRotation.Vector() * 10000.f, ECC_Pawn, FCollisionQueryParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(), true, PlayerController->GetPawn()))
229             Записывает в Found значение Hit.GetHitObjectHandle().FetchActor()
233         Иначе
233           Если (FParse::Value(Cmd, TEXT("CLASS="), ClassName))
235             Записывает в Class значение FindFirstObject<UClass>(*ClassName, EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("parsing FDebugToolExec class"))
236             Если (Class)
238               Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
241               Объявляет — FVector PlayerLocation(0.0f);
242               Объявляет — APlayerController* PlayerController = InWorld->GetGameInstance() ? InWorld->GetGameInstance()->GetFirstLocalPlayerController() : nullptr;
243               Если (PlayerController != NULL)
245                 Объявляет — FRotator DummyRotation;
246                 Вызывает PlayerController->GetPlayerViewPoint(PlayerLocation, DummyRotation)
249               Объявляет — float MinDist = FLT_MAX;
250               Цикл — for (TActorIterator<AActor> It(InWorld, Class); It; ++It)
252                 Если (IsValid(*It))
254                   Объявляет — const double Dist = (PlayerController && It->GetRootComponent()) ? FVector::Dist(It->GetActorLocation(), PlayerLocation) : 0.f;
255                   Если (Dist < MinDist)
257                     Записывает в MinDist значение Dist
258                     Записывает в Found значение *It
265           Иначе
267             Объявляет — FName ActorName;
268             Если ( FParse::Value( Cmd, TEXT("NAME="), ActorName ) )
271               Цикл — for( FActorIterator It(InWorld); It; ++It )
273                 Если ( It->GetFName() == ActorName )
275                   Записывает в Found значение *It
276                   Выходит из ближайшего цикла или switch — break;
283         Если ( Found )
286           Если (!GIsEditor || (!Found->IsTemplate() && Found->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor)))
288             Вызывает EditObject(Found, true)
291         Иначе
293           Вызывает Ar.Logf( TEXT("Target not found") )
296         Возвращает 1
298       Иначе
300         Возвращает 0
```

<a id="sym-1123414"></a>

## UE::DerivedData::DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 52 · prototype

```
UE::DerivedData::DEFINE_LOG_CATEGORY_STATIC(LogDerivedDataBuildLocalExecutor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1123415"></a>

## UE::DerivedData::FLocalBuildWorkerExecutor::FLocalBuildWorkerExecutor

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 63 · function

```
UE::DerivedData::FLocalBuildWorkerExecutor::FLocalBuildWorkerExecutor()
```

AST · строки 63–78

```
66 Если (GetMultiprocessId() == 0)
68   Объявляет — TStringBuilder<256> DeleteRoot(InPlace, SandboxRoot, '.', FGuid::NewGuid());
69   Если (IFileManager::Get().DirectoryExists(*SandboxRoot))
71     Вызывает UE_LOGFMT(LogDerivedDataBuildLocalExecutor, Display, "Deleting existing local execution state from '{SandboxRoot}'.", *SandboxRoot)
72     Вызывает IFileManager::Get().Move(*DeleteRoot, *SandboxRoot)
73     Вызывает IFileManager::Get().DeleteDirectory(*DeleteRoot, /*bRequireExists*/ false, /*bTree*/ true)
77 Вызывает IModularFeatures::Get().RegisterModularFeature(IBuildWorkerExecutor::FeatureName, this)
```

<a id="sym-1123416"></a>

## UE::DerivedData::FLocalBuildWorkerExecutor::~FLocalBuildWorkerExecutor

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 80 · function

```
UE::DerivedData::FLocalBuildWorkerExecutor::~FLocalBuildWorkerExecutor()
```

AST · строки 80–83

```
82 Вызывает IModularFeatures::Get().UnregisterModularFeature(IBuildWorkerExecutor::FeatureName, this)
```

<a id="sym-1123417"></a>

## UE::DerivedData::FLocalBuildWorkerExecutor::Build

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 85 · function

```
void UE::DerivedData::FLocalBuildWorkerExecutor::Build(const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,const FBuildWorker & Worker,IBuild & BuildSystem,IRequestOwner & Owner,FOnBuildWorkerActionComplete && OnComplete)
```

AST · строки 85–288

```
97 Объявляет — TArray<FUtf8StringView> MissingInputs;
99 Вызывает Action.IterateInputs([&Inputs, &MissingInputs](FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize) { if (Inputs.IsNull() || Inputs.Get().FindInput(Key).IsNull()) { MissingInputs.Emplace(Key); } })
107 Если (!MissingInputs.IsEmpty())
110   Возвращает OnComplete({Action.GetKey(), {}, MissingInputs, EStatus::Ok})
121 Объявляет — TStringBuilder<256> WorkerPath;
122 Если (!ManifestWorker(Worker, WorkerPath))
124   Возвращает OnComplete({Action.GetKey(), {}, {}, EStatus::Error})
126 Вызывает FPathViews::Append(WorkerPath, Worker.GetPath())
129 Объявляет — TStringBuilder<256> BuildRoot;
131 Объявляет — static std::atomic<int32> SerialNo = 0;
132 Объявляет — const int32 BuildSerialNo = ++SerialNo;
133 Объявляет — TStringBuilder<8> OuterDir, InnerDir;
134 Вызывает OuterDir.Appendf(TEXT("%02d%04d"), GetMultiprocessId(), BuildSerialNo / 10000)
135 Вызывает InnerDir.Appendf(TEXT("%04d"), BuildSerialNo % 10000)
136 Вызывает FPathViews::Append(BuildRoot, SandboxRoot, TEXTVIEW("Builds"), OuterDir, InnerDir)
140 Если (!Inputs.IsNull())
142   Объявляет — std::atomic<bool> bOk = true;
143   Вызывает Inputs.Get().IterateInputs([&BuildRoot, &Action, &Worker, &bOk](FUtf8StringView Key, const FCompressedBuffer& Buffer) { TStringBuilder<256> Path; FPathViews::Append(Path, BuildRoot, TEXT("Inputs"), FIoHash(Buffer.GetRawHash())); if (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*Path, FILEWRITE_Silent)}) { Buffer.Save(*Ar); } else { UE_LOGFMT(LogDerivedDataBuildLocalExecutor, Warning, "Failed to open '{Path}' to write input for build worker {WorkerName} for '{Name}'.", Path, Worker.GetName(), Action.GetName()); bOk = false; } })
159   Если (!bOk)
161     Возвращает OnComplete({Action.GetKey(), {}, {}, EStatus::Error})
167 Объявляет — TStringBuilder<256> Path;
168 Вызывает FPathViews::Append(Path, BuildRoot, TEXT("Build.action"))
169 Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*Path, FILEWRITE_Silent)})
171   Объявляет — FCbWriter Writer;
172   Вызывает Action.Save(Writer)
173   Вызывает Writer.Save(*Ar)
175 Иначе
177   Вызывает UE_LOGFMT(LogDerivedDataBuildLocalExecutor, Warning, "Failed to open '{Path}' to write action for build worker {WorkerName} for '{Name}'.", Path, Worker.GetName(), Action.GetName())
180   Возвращает OnComplete({Action.GetKey(), {}, {}, EStatus::Error})
188 Объявляет — const bool bLaunchDetached = false;
189 Объявляет — const bool bLaunchHidden = false;
190 Объявляет — const bool bLaunchReallyHidden = false;
191 Объявляет — uint32 ProcessID = 0;
192 Объявляет — const int PriorityModifier = 0;
193 Объявляет — const TCHAR* WorkingDirectory = *BuildRoot;
194 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc( *WorkerPath, TEXT("-Build=Build.action"), bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, WorkingDirectory, nullptr, nullptr);
206 Вызывает FPlatformProcess::WaitForProc(ProcHandle)
208 Объявляет — int32 ExitCode = -1;
209 Если (!FPlatformProcess::GetProcReturnCode(ProcHandle, &ExitCode) || ExitCode != 0)
211   Вызывает UE_LOGFMT(LogDerivedDataBuildLocalExecutor, Warning, "Worker {WorkerName} exited with code {ExitCode} for '{Name}' at '{BuildRoot}' with worker '{WorkerPath}'.", Worker.GetName(), ExitCode, Action.GetName(), BuildRoot, WorkerPath)
214   Возвращает OnComplete({Action.GetKey(), {}, {}, EStatus::Error})
218 Объявляет — FOptionalBuildOutput RemoteBuildOutput;
220 Объявляет — TStringBuilder<256> Path;
221 Вызывает FPathViews::Append(Path, BuildRoot, TEXT("Build.output"))
222 Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileReader(*Path, FILEREAD_Silent)})
224   Объявляет — FCbObject BuildOutput = LoadCompactBinary(*Ar).AsObject();
225   Если (Ar->IsError())
227     Вызывает UE_LOGFMT(LogDerivedDataBuildLocalExecutor, Warning, "Worker {WorkerName} build output '{Path}' is not valid compact binary for '{Name}' at '{BuildRoot}' with worker '{WorkerPath}'.", Worker.GetName(), Path, Action.GetName(), BuildRoot, WorkerPath)
230     Возвращает OnComplete({Action.GetKey(), {}, {}, EStatus::Error})
232   Записывает в RemoteBuildOutput значение FBuildOutput::Load(Action.GetName(), Action.GetFunction(), BuildOutput)
234 Если (RemoteBuildOutput.IsNull())
236   Вызывает UE_LOGFMT(LogDerivedDataBuildLocalExecutor, Warning, "Worker {WorkerName} is missing build output '{Path}' for '{Name}' at '{BuildRoot}' with worker '{WorkerPath}'.", Worker.GetName(), Path, Action.GetName(), BuildRoot, WorkerPath)
239   Возвращает OnComplete({Action.GetKey(), {}, {}, EStatus::Error})
244 Объявляет — FBuildOutputBuilder OutputBuilder = BuildSystem.CreateOutput(Action.GetName(), Action.GetFunction());
245 Перебор — for (const FValueWithId& Value : RemoteBuildOutput.Get().GetValues())
247   Если (EnumHasAnyFlags(Policy.GetValuePolicy(Value.GetId()), EBuildPolicy::SkipData))
249     Вызывает OutputBuilder.AddValue(Value.GetId(), Value)
251   Иначе
253     Объявляет — FCompressedBuffer OutputData;
255     Объявляет — TStringBuilder<128> Path;
256     Вызывает FPathViews::Append(Path, BuildRoot, TEXT("Outputs"), FIoHash(Value.GetRawHash()))
257     Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileReader(*Path, FILEREAD_Silent)})
259       Записывает в OutputData значение FCompressedBuffer::Load(*Ar)
262     Если (OutputData.IsNull())
264       Вызывает UE_LOGFMT(LogDerivedDataBuildLocalExecutor, Warning, "Worker {WorkerName} is missing build output data '{Path}' for '{Name}' at '{BuildRoot}' with worker '{WorkerPath}'.", Worker.GetName(), Path, Action.GetName(), BuildRoot, WorkerPath)
267       Возвращает OnComplete({Action.GetKey(), {}, {}, EStatus::Error})
270     Если (OutputData.GetRawHash() != Value.GetRawHash() || OutputData.GetRawSize() != Value.GetRawSize())
272       Вызывает UE_LOGFMT(LogDerivedDataBuildLocalExecutor, Warning, "Worker {WorkerName} has mismatched build output data at '{Path}' for '{Name}' at '{BuildRoot}' with worker '{WorkerPath}'. " "Expected hash {ExpectedHash} and size {ExpectedSize}. " "Received hash {ReceivedHash} and size {ReceivedSize}.", Worker.GetName(), Path, Action.GetName(), BuildRoot, WorkerPath, Value.GetRawHash(), Value.GetRawSize(), OutputData.GetRawHash(), OutputData.GetRawSize())
279       Возвращает OnComplete({Action.GetKey(), {}, {}, EStatus::Error})
282     Вызывает OutputBuilder.AddValue(Value.GetId(), FValue(MoveTemp(OutputData)))
286 Объявляет — FBuildOutput BuildOutput = OutputBuilder.Build();
287 Возвращает OnComplete({Action.GetKey(), BuildOutput, {}, EStatus::Ok})
```

<a id="sym-1123418"></a>

## UE::DerivedData::FLocalBuildWorkerExecutor::Build::__anon06a4ff3c0102

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 100 · function

```
UE::DerivedData::FLocalBuildWorkerExecutor::Build::__anon06a4ff3c0102(FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 100–105

```
99 Захват лямбды — [&Inputs, &MissingInputs]
101 Если (Inputs.IsNull() || Inputs.Get().FindInput(Key).IsNull())
103   Вызывает MissingInputs.Emplace(Key)
```

<a id="sym-1123419"></a>

## UE::DerivedData::FLocalBuildWorkerExecutor::Build::__anon06a4ff3c0202

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 144 · function

```
UE::DerivedData::FLocalBuildWorkerExecutor::Build::__anon06a4ff3c0202(FUtf8StringView Key, const FCompressedBuffer& Buffer)
```

Лямбда AST · строки 144–158

```
143 Захват лямбды — [&BuildRoot, &Action, &Worker, &bOk]
145 Объявляет — TStringBuilder<256> Path;
146 Вызывает FPathViews::Append(Path, BuildRoot, TEXT("Inputs"), FIoHash(Buffer.GetRawHash()))
147 Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*Path, FILEWRITE_Silent)})
149   Вызывает Buffer.Save(*Ar)
151 Иначе
153   Вызывает UE_LOGFMT(LogDerivedDataBuildLocalExecutor, Warning, "Failed to open '{Path}' to write input for build worker {WorkerName} for '{Name}'.", Path, Worker.GetName(), Action.GetName())
156   Записывает в bOk значение false
```

<a id="sym-1123420"></a>

## UE::DerivedData::FLocalBuildWorkerExecutor::ManifestWorker

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 290 · function

```
bool UE::DerivedData::FLocalBuildWorkerExecutor::ManifestWorker(const FBuildWorker & Worker,FStringBuilderBase & OutPath)
```

AST с фрагментами · строки 290–339

```
292 Вызывает OutPath.Reset()
293 Вызывает FPathViews::Append(OutPath, SandboxRoot, TEXTVIEW("Workers"), Worker.GetKey().Hash)
296 Объявляет — IFileManager& FileManager = IFileManager::Get();
297 Если (FileManager.DirectoryExists(*OutPath))
299   Возвращает true
304 Объявляет — bool bWaitForManifest = false;
305 Объявляет — FManifestWorkerState* State;
307 Объявляет — TUniqueLock Lock(ManifestingWorkersMutex);
308 Объявляет — TUniquePtr<FManifestWorkerState>& StatePtr = ManifestingWorkers.FindOrAdd(Worker.GetKey());
309 Если (StatePtr)
311   Записывает в bWaitForManifest значение true
313 Иначе
315   Записывает в StatePtr значение MakeUnique<FManifestWorkerState>()
317 Записывает в State значение StatePtr.Get()
318 Операция — ++State->RefCount
320 Операция — ON_SCOPE_EXIT { TUniqueLock Lock(ManifestingWorkersMutex)
323 Если (--State->RefCount == 0)
325   Вызывает ManifestingWorkers.Remove(Worker.GetKey())
```

<a id="sym-1123421"></a>

## UE::DerivedData::FLocalBuildWorkerExecutor::GetHostPlatforms

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 341 · function

```
TConstArrayView<FUtf8StringView> UE::DerivedData::FLocalBuildWorkerExecutor::GetHostPlatforms() const
```

AST · строки 341–345

```
343 Объявляет — static constexpr FUtf8StringView HostPlatforms[]{UTF8TEXTVIEW("Win64")};
344 Возвращает HostPlatforms
```

<a id="sym-1123422"></a>

## UE::DerivedData::FLocalBuildWorkerExecutor::DumpStats

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 347 · function

```
void UE::DerivedData::FLocalBuildWorkerExecutor::DumpStats()
```

AST · строки 347–349

```
348 Пустое тело функции.
```

<a id="sym-1123423"></a>

## InitDerivedDataBuildLocalExecutor

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 368 · function

```
void InitDerivedDataBuildLocalExecutor()
```

AST · строки 368–374

```
370 Если (!GLocalBuildWorkerExecutor.IsSet())
372   Вызывает GLocalBuildWorkerExecutor.Emplace()
```

<a id="sym-1123424"></a>

## DumpDerivedDataBuildLocalExecutorStats

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.cpp, строка 376 · function

```
void DumpDerivedDataBuildLocalExecutorStats()
```

AST · строки 376–384

```
378 Объявляет — static bool bHasRun = false;
379 Если (GLocalBuildWorkerExecutor.IsSet() && !bHasRun)
381   Записывает в bHasRun значение true
382   Вызывает GLocalBuildWorkerExecutor->DumpStats()
```

<a id="sym-1123425"></a>

## InitDerivedDataBuildLocalExecutor

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.h, строка 5 · prototype

```
void InitDerivedDataBuildLocalExecutor()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123423)

<a id="sym-1123426"></a>

## DumpDerivedDataBuildLocalExecutorStats

Source/Editor/UnrealEd/Private/DerivedDataBuildLocalExecutor.h, строка 6 · prototype

```
void DumpDerivedDataBuildLocalExecutorStats()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123424)

<a id="sym-1123427"></a>

## UE::DerivedData::DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 40 · prototype

```
UE::DerivedData::DEFINE_LOG_CATEGORY_STATIC(LogDerivedDataBuildRemoteExecutor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1123428"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::FRemoteBuildExecutionRequest

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 62 · prototype

```
UE::DerivedData::FRemoteBuildExecutionRequest::FRemoteBuildExecutionRequest(FRemoteBuildWorkerExecutor & InExecutor,const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,const FBuildWorker & Worker,IBuild & BuildSystem,IRequestOwner & Owner,FOnBuildWorkerActionComplete && OnComplete)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123467)

<a id="sym-1123429"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::SetPriority

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 75 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::SetPriority(EPriority Priority)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1123430"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::Cancel

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 79 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::Cancel()
```

AST · строки 79–83

```
81 Вызывает bCancelPending.store(true, std::memory_order_relaxed)
82 Вызывает Wait()
```

<a id="sym-1123431"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::Wait

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 85 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::Wait()
```

Передаёт управление CompletionEvent->Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает CompletionEvent->Wait()
```

<a id="sym-1123432"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 128 · prototype

```
FCbObject UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor(const FBuildWorker & Worker,const int TimeoutSeconds)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123470)

Комментарий исходника

```
General utility methods
```

<a id="sym-1123433"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PrepareActionForPost

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 129 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PrepareActionForPost()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123490)

<a id="sym-1123434"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::ProcessCancellation

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 131 · prototype

```
bool UE::DerivedData::FRemoteBuildExecutionRequest::ProcessCancellation()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123475)

<a id="sym-1123435"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::IsResultOk

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 132 · prototype

```
bool UE::DerivedData::FRemoteBuildExecutionRequest::IsResultOk(const UE::Zen::FZenHttpRequest::Result & Result,const TCHAR * OperationDesc)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123477)

<a id="sym-1123436"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::IsResponseOk

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 133 · prototype

```
bool UE::DerivedData::FRemoteBuildExecutionRequest::IsResponseOk(const int ResponseCode,const TCHAR * OperationDesc)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123479)

<a id="sym-1123437"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::DetermineIfWorkerExists_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 136 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::DetermineIfWorkerExists_Async()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123481)

Комментарий исходника

```
Async steps
```

<a id="sym-1123438"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerObject_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 137 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerObject_Async()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123483)

<a id="sym-1123439"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 138 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123485)

<a id="sym-1123440"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostActionObject_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 139 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PostActionObject_Async()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123491)

<a id="sym-1123441"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostActionPackage_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 140 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PostActionPackage_Async()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123493)

<a id="sym-1123442"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::GetResultPackage_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 141 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::GetResultPackage_Async()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123496)

<a id="sym-1123443"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::QueueGetResultPackage

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 143 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::QueueGetResultPackage()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123498)

<a id="sym-1123444"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnWorkerExistsDetermined

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 146 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnWorkerExistsDetermined(const UE::Zen::FZenHttpRequest::Result & Result)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123501)

Комментарий исходника

```
Post-step flow
```

<a id="sym-1123445"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnPostWorkerObjectComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 147 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnPostWorkerObjectComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123502)

<a id="sym-1123446"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnPostWorkerPackageComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 148 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnPostWorkerPackageComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123503)

<a id="sym-1123447"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnPostActionObjectComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 149 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnPostActionObjectComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123504)

<a id="sym-1123448"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnPostActionPackageComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 150 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnPostActionPackageComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123505)

<a id="sym-1123449"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 151 · prototype

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123506)

<a id="sym-1123450"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::FRemoteBuildWorkerExecutor

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 157 · function

```
UE::DerivedData::FRemoteBuildWorkerExecutor::FRemoteBuildWorkerExecutor()
```

AST · строки 157–197

```
158 Инициализирует — : GlobalExecutionTimeoutSeconds(-1) , bEnabled(false)
161 Вызывает check(IsInGameThread())
162 Вызывает check(GConfig && GConfig->IsReadyForUse())
164 Объявляет — bool bConfigEnabled = false;
165 Вызывает GConfig->GetBool(TEXT("DerivedDataBuildRemoteExecutor"), TEXT("bEnabled"), bConfigEnabled, GEngineIni)
166 Вызывает GConfig->GetBool(TEXT("DerivedDataBuildRemoteExecutor"), TEXT("bContentNegotiationEnabled"), bContentNegotiationEnabled, GEngineIni)
167 Вызывает GConfig->GetInt(TEXT("DerivedDataBuildRemoteExecutor"), TEXT("GlobalExecutionTimeoutSeconds"), GlobalExecutionTimeoutSeconds, GEngineIni)
169 Если (bConfigEnabled || FParse::Param(FCommandLine::Get(), TEXT("DDC2RemoteExecution")))
171   Записывает в ScopeZenService значение MakeUnique<UE::Zen::FScopeZenService>()
172   Объявляет — UE::Zen::FZenServiceInstance& ZenServiceInstance = ScopeZenService->GetInstance();
173   Если (ZenServiceInstance.IsServiceRunning())
176     Записывает в ProcessingThreadEvent значение FPlatformProcess::GetSynchEventFromPool(/* bIsManualReset = */ false)
177     Записывает в ProcessingThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("FRemoteBuildWorkerExecutor"), 0, TPri_BelowNormal))
178     Записывает в bEnabled значение ProcessingThread.IsValid()
181   Если (bEnabled)
183     Записывает в RequestPool значение MakeUnique<UE::Zen::FZenHttpRequestPool>(ZenServiceInstance.GetEndpoint())
184     Вызывает IModularFeatures::Get().RegisterModularFeature(IBuildWorkerExecutor::FeatureName, this)
186   Иначе
188     Записывает в bProcessingThreadRunning значение false
189     Вызывает ProcessingThreadEvent->Trigger()
190     Вызывает ProcessingThread->WaitForCompletion()
191     Вызывает ScopeZenService.Reset()
192     Вызывает ProcessingThread.Reset()
193     Вызывает FPlatformProcess::ReturnSynchEventToPool(ProcessingThreadEvent)
```

<a id="sym-1123451"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::~FRemoteBuildWorkerExecutor

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 199 · function

```
UE::DerivedData::FRemoteBuildWorkerExecutor::~FRemoteBuildWorkerExecutor()
```

AST · строки 199–209

```
201 Если (bEnabled)
203   Вызывает IModularFeatures::Get().UnregisterModularFeature(IBuildWorkerExecutor::FeatureName, this)
204   Записывает в bProcessingThreadRunning значение false
205   Вызывает ProcessingThreadEvent->Trigger()
206   Вызывает ProcessingThread->WaitForCompletion()
207   Вызывает FPlatformProcess::ReturnSynchEventToPool(ProcessingThreadEvent)
```

<a id="sym-1123452"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::Build

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 211 · function

```
void UE::DerivedData::FRemoteBuildWorkerExecutor::Build(const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,const FBuildWorker & Worker,IBuild & BuildSystem,IRequestOwner & Owner,FOnBuildWorkerActionComplete && OnComplete)
```

AST · строки 211–249

```
221 Объявляет — TArray<FUtf8StringView> MissingInputs;
222 Объявляет — uint64 TotalInputSize = 0;
223 Объявляет — uint64 TotalMissingInputSize = 0;
225 Вызывает Action.IterateInputs([&MissingInputs, &Inputs, &TotalInputSize, &TotalMissingInputSize] (FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize) { if (Inputs.IsNull() || Inputs.Get().FindInput(Key).IsNull()) { MissingInputs.Emplace(Key); TotalMissingInputSize += RawSize; } TotalInputSize += RawSize; })
235 Если (!LimitingHeuristics.PassesPreResolveRequirements(TotalInputSize, TotalMissingInputSize))
237   Вызывает OnComplete({Action.GetKey(), {}, {}, EStatus::Error})
238   Завершает вызов без значения
241 Если (!MissingInputs.IsEmpty())
243   Вызывает OnComplete({Action.GetKey(), {}, MissingInputs, EStatus::Ok})
244   Завершает вызов без значения
248 Операция — new FRemoteBuildExecutionRequest(*this, Action, Inputs, Policy, Worker, BuildSystem, Owner, MoveTemp(OnComplete))
```

<a id="sym-1123453"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::Build::__anon48b727bd0102

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 226 · function

```
UE::DerivedData::FRemoteBuildWorkerExecutor::Build::__anon48b727bd0102(FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 226–233

```
225 Захват лямбды — [&MissingInputs, &Inputs, &TotalInputSize, &TotalMissingInputSize]
227 Если (Inputs.IsNull() || Inputs.Get().FindInput(Key).IsNull())
229   Вызывает MissingInputs.Emplace(Key)
230   Обновляет TotalMissingInputSize операцией += с RawSize
232 Обновляет TotalInputSize операцией += с RawSize
```

<a id="sym-1123454"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::GetHostPlatforms

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 251 · function

```
TConstArrayView<FUtf8StringView> UE::DerivedData::FRemoteBuildWorkerExecutor::GetHostPlatforms() const
```

AST · строки 251–255

```
253 Объявляет — static constexpr FUtf8StringView HostPlatforms[]{UTF8TEXTVIEW("Win64"), UTF8TEXTVIEW("Linux"), UTF8TEXTVIEW("Mac")};
254 Возвращает HostPlatforms
```

<a id="sym-1123455"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::DumpStats

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 257 · function

```
void UE::DerivedData::FRemoteBuildWorkerExecutor::DumpStats()
```

AST · строки 257–265

```
259 Если (Stats.TotalRemoteBuilds.load() == 0)
261   Завершает вызов без значения
264 Вызывает Stats.Dump()
```

<a id="sym-1123456"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::Run

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 267 · function

```
uint32 UE::DerivedData::FRemoteBuildWorkerExecutor::Run()
```

AST · строки 267–284

```
269 Записывает в bProcessingThreadRunning значение true
270 Цикл с условием — while (bProcessingThreadRunning)
272   Вызывает ProcessingThreadEvent->Wait()
273   Объявляет — TUniqueFunction<void(bool)> Function;
274   Цикл с условием — while (PendingRequests.Dequeue(Function))
276     Вызывает Function(true)
278   Если (bProcessingThreadRunning)
280     Вызывает FPlatformProcess::Sleep(1.0f)
283 Возвращает 0
```

<a id="sym-1123457"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::Stop

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 286 · function

```
void UE::DerivedData::FRemoteBuildWorkerExecutor::Stop()
```

Выполняет присваивание bProcessingThreadRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в bProcessingThreadRunning значение false
```

<a id="sym-1123458"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::Exit

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 291 · function

```
void UE::DerivedData::FRemoteBuildWorkerExecutor::Exit()
```

AST · строки 291–298

```
293 Объявляет — TUniqueFunction<void(bool)> Function;
294 Цикл с условием — while (PendingRequests.Dequeue(Function))
296   Вызывает Function(false)
```

<a id="sym-1123459"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::AddResultWaitRequest

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 300 · function

```
void UE::DerivedData::FRemoteBuildWorkerExecutor::AddResultWaitRequest(TUniqueFunction<void (bool)> && Function)
```

AST · строки 300–304

```
302 Вызывает PendingRequests.Enqueue(MoveTemp(Function))
303 Вызывает ProcessingThreadEvent->Trigger()
```

<a id="sym-1123460"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::IsContentNegotiationEnabled

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 306 · function

```
bool UE::DerivedData::FRemoteBuildWorkerExecutor::IsContentNegotiationEnabled() const
```

AST · строки 306–309

```
308 Возвращает bContentNegotiationEnabled
```

<a id="sym-1123461"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::FStats::FBlobStat::AddBlob

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 325 · function

```
void UE::DerivedData::FRemoteBuildWorkerExecutor::FStats::FBlobStat::AddBlob(uint64 InBytes)
```

AST · строки 325–329

```
327 Вызывает Quantity.fetch_add(1, std::memory_order_relaxed)
328 Вызывает Bytes.fetch_add(InBytes, std::memory_order_relaxed)
```

<a id="sym-1123462"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::FStats::Dump

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 339 · function

```
void UE::DerivedData::FRemoteBuildWorkerExecutor::FStats::Dump()
```

AST с фрагментами · строки 339–360

```
341 Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Display, "")
342 Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Display, "DDC Remote Execution Stats")
343 Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Display, "==========================")
344 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Total remote builds"), TotalRemoteBuilds.load())
345 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Successful remote builds"), TotalSuccessfulRemoteBuilds.load())
346 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Timed out remote builds"), TotalTimedOutRemoteBuilds.load())
348 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Uploaded worker objects (quantity)"), TotalWorkerObjectsUploaded.Quantity.load())
349 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Uploaded worker objects (KB)"), TotalWorkerObjectsUploaded.Bytes.load()/1024)
350 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Uploaded worker packages (quantity)"), TotalWorkerPackagesUploaded.Quantity.load())
351 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Uploaded worker packages (KB)"), TotalWorkerPackagesUploaded.Bytes.load() / 1024)
353 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Uploaded action objects (quantity)"), TotalActionObjectsUploaded.Quantity.load())
354 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Uploaded action objects (KB)"), TotalActionObjectsUploaded.Bytes.load() / 1024)
355 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Uploaded action packages (quantity)"), TotalActionPackagesUploaded.Quantity.load())
356 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Uploaded action packages (KB)"), TotalActionPackagesUploaded.Bytes.load() / 1024)
358 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Downloaded packages (quantity)"), TotalPackagesDownloaded.Quantity.load())
359 Вызывает UE_LOG(LogDerivedDataBuildRemoteExecutor, Display, TEXT("%-36s=%10") UINT64_FMT, TEXT("Downloaded packages (KB)"), TotalPackagesDownloaded.Bytes.load() / 1024)
```

<a id="sym-1123463"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::FLimitingHeuristics::FLimitingHeuristics

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 367 · function

```
UE::DerivedData::FRemoteBuildWorkerExecutor::FLimitingHeuristics::FLimitingHeuristics()
```

AST · строки 367–408

```
369 Вызывает check(IsInGameThread())
370 Вызывает check(GConfig && GConfig->IsReadyForUse())
371 Объявляет — const TCHAR* Section = TEXT("DerivedDataBuildRemoteExecutor.LimitingHeuristics");
372 Вызывает GConfig->GetBool(Section, TEXT("bEnableLimits"), bEnableLimits, GEngineIni)
374 Объявляет — int32 SignedMaxTotalRemoteBuilds{MAX_int32};
375 Вызывает GConfig->GetInt(Section, TEXT("MaxTotalRemoteBuilds"), SignedMaxTotalRemoteBuilds, GEngineIni)
376 Если ((SignedMaxTotalRemoteBuilds >= 0) && (SignedMaxTotalRemoteBuilds < MAX_int32))
378   Записывает в MaxTotalRemoteBuilds значение (uint64)SignedMaxTotalRemoteBuilds
381 Объявляет — int32 SignedMaxInFlightRemoteBuilds{MAX_int32};
382 Вызывает GConfig->GetInt(Section, TEXT("MaxInFlightRemoteBuilds"), SignedMaxInFlightRemoteBuilds, GEngineIni)
383 Если ((SignedMaxInFlightRemoteBuilds >= 0) && (SignedMaxInFlightRemoteBuilds < MAX_int32))
385   Записывает в MaxInFlightRemoteBuilds значение (uint32)SignedMaxInFlightRemoteBuilds
388 Объявляет — int32 SignedMinInputSizeForRemoteBuilds{0};
389 Вызывает GConfig->GetInt(Section, TEXT("MinInputSizeForRemoteBuilds"), SignedMinInputSizeForRemoteBuilds, GEngineIni)
390 Если ((SignedMinInputSizeForRemoteBuilds >= 0) && (SignedMinInputSizeForRemoteBuilds < MAX_int32))
392   Записывает в MinInputSizeForRemoteBuilds значение (uint64)SignedMinInputSizeForRemoteBuilds
395 Объявляет — int32 SignedMaxInputSizeForRemoteBuilds{MAX_int32};
396 Вызывает GConfig->GetInt(Section, TEXT("MaxInputSizeForRemoteBuilds"), SignedMaxInputSizeForRemoteBuilds, GEngineIni)
397 Если ((SignedMaxInputSizeForRemoteBuilds >= 0) && (SignedMaxInputSizeForRemoteBuilds < MAX_int32))
399   Записывает в MaxInputSizeForRemoteBuilds значение (uint64)SignedMaxInputSizeForRemoteBuilds
402 Объявляет — int32 SignedMaxMissingInputSizeForRemoteBuilds{MAX_int32};
403 Вызывает GConfig->GetInt(Section, TEXT("MaxMissingInputSizeForRemoteBuilds"), SignedMaxMissingInputSizeForRemoteBuilds, GEngineIni)
404 Если ((SignedMaxMissingInputSizeForRemoteBuilds >= 0) && (SignedMaxMissingInputSizeForRemoteBuilds < MAX_int32))
406   Записывает в MaxMissingInputSizeForRemoteBuilds значение (uint64)SignedMaxMissingInputSizeForRemoteBuilds
```

<a id="sym-1123464"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::FLimitingHeuristics::PassesPreResolveRequirements

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 410 · function

```
bool UE::DerivedData::FRemoteBuildWorkerExecutor::FLimitingHeuristics::PassesPreResolveRequirements(uint64 InputSize,uint64 MissingInputSize)
```

AST · строки 410–433

```
412 Если (!bEnableLimits)
414   Возвращает true
417 Если (InputSize < MinInputSizeForRemoteBuilds)
419   Возвращает false
422 Если (InputSize > MaxInputSizeForRemoteBuilds)
424   Возвращает false
427 Если (MissingInputSize > MaxMissingInputSizeForRemoteBuilds)
429   Возвращает false
432 Возвращает true
```

<a id="sym-1123465"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::FLimitingHeuristics::TryStartNewBuild

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 435 · function

```
bool UE::DerivedData::FRemoteBuildWorkerExecutor::FLimitingHeuristics::TryStartNewBuild(FStats & InStats)
```

AST · строки 435–456

```
437 Если (!bEnableLimits)
439   Возвращает true
442 Если ((InStats.TotalRemoteBuilds.fetch_add(1, std::memory_order_relaxed) >= MaxTotalRemoteBuilds))
444   Вызывает InStats.TotalRemoteBuilds.fetch_sub(1, std::memory_order_relaxed)
445   Возвращает false
448 Если ((InStats.InFlightRemoteBuilds.fetch_add(1, std::memory_order_relaxed) >= MaxInFlightRemoteBuilds))
450   Вызывает InStats.TotalRemoteBuilds.fetch_sub(1, std::memory_order_relaxed)
451   Вызывает InStats.InFlightRemoteBuilds.fetch_sub(1, std::memory_order_relaxed)
452   Возвращает false
455 Возвращает true
```

<a id="sym-1123466"></a>

## UE::DerivedData::FRemoteBuildWorkerExecutor::FLimitingHeuristics::FinishBuild

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 458 · function

```
void UE::DerivedData::FRemoteBuildWorkerExecutor::FLimitingHeuristics::FinishBuild(FStats & InStats)
```

Передаёт управление InStats.InFlightRemoteBuilds.fetch_sub с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 458–461

```
460 Вызывает InStats.InFlightRemoteBuilds.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1123467"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::FRemoteBuildExecutionRequest

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 487 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::FRemoteBuildExecutionRequest(FRemoteBuildWorkerExecutor & InExecutor,const FBuildAction & Action,const FOptionalBuildInputs & Inputs,const FBuildPolicy & Policy,const FBuildWorker & Worker,IBuild & BuildSystem,IRequestOwner & Owner,FOnBuildWorkerActionComplete && OnComplete)
```

AST · строки 487–517

```
496 Инициализирует — : State{Action, Inputs, Worker, BuildSystem, Owner, Policy} , CompletionCallback(MoveTemp(OnComplete)) , Executor(InExecutor) , bCancelPending(false) , bHeuristicBuildStarted(false)
502 Вызывает Owner.Begin(this)
504 Если (!Executor.LimitingHeuristics.TryStartNewBuild(Executor.Stats))
506   Вызывает State.Owner.End(this, [this] { CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Error }); CompletionEvent->Trigger(); })
511   Завершает вызов без значения
514 Записывает в bHeuristicBuildStarted значение true
516 Вызывает DetermineIfWorkerExists_Async()
```

<a id="sym-1123468"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::FRemoteBuildExecutionRequest::__anon48b727bd0202

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 507 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::FRemoteBuildExecutionRequest::__anon48b727bd0202
```

Лямбда AST · строки 507–510

```
506 Захват лямбды — [this]
508 Вызывает CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Error })
509 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1123469"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::~FRemoteBuildExecutionRequest

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 519 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::~FRemoteBuildExecutionRequest()
```

AST · строки 519–525

```
521 Если (bHeuristicBuildStarted)
523   Вызывает Executor.LimitingHeuristics.FinishBuild(Executor.Stats)
```

<a id="sym-1123470"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 527 · function

```
FCbObject UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor(const FBuildWorker & Worker,const int TimeoutSeconds)
```

AST · строки 527–586

```
529 Объявляет — FCbWriter WorkerDescriptor;
530 Вызывает WorkerDescriptor.BeginObject()
532 Вызывает WorkerDescriptor.AddString(ANSITEXTVIEW("name"), Worker.GetName())
533 Вызывает WorkerDescriptor.AddString(ANSITEXTVIEW("path"), Worker.GetPath())
534 Вызывает WorkerDescriptor.AddString(ANSITEXTVIEW("host"), Worker.GetHostPlatform())
535 Вызывает WorkerDescriptor.AddUuid(ANSITEXTVIEW("buildsystem_version"), Worker.GetBuildSystemVersion())
536 Вызывает WorkerDescriptor.AddInteger(ANSITEXTVIEW("timeout"), TimeoutSeconds)
537 Вызывает WorkerDescriptor.AddInteger(ANSITEXTVIEW("cores"), 1)
540 Вызывает WorkerDescriptor.BeginArray(ANSITEXTVIEW("environment"))
541 Вызывает Worker.IterateEnvironment([&WorkerDescriptor](FUtf8StringView Name, FUtf8StringView Value) { WorkerDescriptor.AddString(WriteToUtf8String<256>(Name, "=", Value)); })
545 Вызывает WorkerDescriptor.EndArray()
547 Вызывает WorkerDescriptor.BeginArray(ANSITEXTVIEW("executables"))
548 Вызывает Worker.IterateExecutables([&WorkerDescriptor](FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize) { WorkerDescriptor.BeginObject(); WorkerDescriptor.AddString(ANSITEXTVIEW("name"), Key); WorkerDescriptor.AddBinaryAttachment(ANSITEXTVIEW("hash"), RawHash); WorkerDescriptor.AddInteger(ANSITEXTVIEW("size"), RawSize); WorkerDescriptor.EndObject(); })
556 Вызывает WorkerDescriptor.EndArray()
558 Вызывает WorkerDescriptor.BeginArray("files")
559 Вызывает Worker.IterateFiles([&WorkerDescriptor](FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize) { WorkerDescriptor.BeginObject(); WorkerDescriptor.AddString(ANSITEXTVIEW("name"), Key); WorkerDescriptor.AddBinaryAttachment(ANSITEXTVIEW("hash"), RawHash); WorkerDescriptor.AddInteger(ANSITEXTVIEW("size"), RawSize); WorkerDescriptor.EndObject(); })
567 Вызывает WorkerDescriptor.EndArray()
569 Вызывает WorkerDescriptor.BeginArray(ANSITEXTVIEW("dirs"))
570 Вызывает WorkerDescriptor.AddString(WriteToString<256>("Engine/Binaries/", Worker.GetHostPlatform()))
571 Вызывает WorkerDescriptor.EndArray()
573 Вызывает WorkerDescriptor.BeginArray(ANSITEXTVIEW("functions"))
574 Вызывает Worker.IterateFunctions([&WorkerDescriptor](FUtf8StringView Name, const FGuid& Version) { WorkerDescriptor.BeginObject(); WorkerDescriptor.AddString(ANSITEXTVIEW("name"), Name); WorkerDescriptor.AddUuid(ANSITEXTVIEW("version"), Version); WorkerDescriptor.EndObject(); })
581 Вызывает WorkerDescriptor.EndArray()
583 Вызывает WorkerDescriptor.EndObject()
585 Возвращает WorkerDescriptor.Save().AsObject()
```

<a id="sym-1123471"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor::__anon48b727bd0302

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 542 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor::__anon48b727bd0302(FUtf8StringView Name, FUtf8StringView Value)
```

Лямбда AST · строки 542–544

```
541 Захват лямбды — [&WorkerDescriptor]
543 Вызывает WorkerDescriptor.AddString(WriteToUtf8String<256>(Name, "=", Value))
```

<a id="sym-1123472"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor::__anon48b727bd0402

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 549 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor::__anon48b727bd0402(FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 549–555

```
548 Захват лямбды — [&WorkerDescriptor]
550 Вызывает WorkerDescriptor.BeginObject()
551 Вызывает WorkerDescriptor.AddString(ANSITEXTVIEW("name"), Key)
552 Вызывает WorkerDescriptor.AddBinaryAttachment(ANSITEXTVIEW("hash"), RawHash)
553 Вызывает WorkerDescriptor.AddInteger(ANSITEXTVIEW("size"), RawSize)
554 Вызывает WorkerDescriptor.EndObject()
```

<a id="sym-1123473"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor::__anon48b727bd0502

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 560 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor::__anon48b727bd0502(FUtf8StringView Key, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 560–566

```
559 Захват лямбды — [&WorkerDescriptor]
561 Вызывает WorkerDescriptor.BeginObject()
562 Вызывает WorkerDescriptor.AddString(ANSITEXTVIEW("name"), Key)
563 Вызывает WorkerDescriptor.AddBinaryAttachment(ANSITEXTVIEW("hash"), RawHash)
564 Вызывает WorkerDescriptor.AddInteger(ANSITEXTVIEW("size"), RawSize)
565 Вызывает WorkerDescriptor.EndObject()
```

<a id="sym-1123474"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor::__anon48b727bd0602

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 575 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::BuildWorkerDescriptor::__anon48b727bd0602(FUtf8StringView Name, const FGuid& Version)
```

Лямбда AST · строки 575–580

```
574 Захват лямбды — [&WorkerDescriptor]
576 Вызывает WorkerDescriptor.BeginObject()
577 Вызывает WorkerDescriptor.AddString(ANSITEXTVIEW("name"), Name)
578 Вызывает WorkerDescriptor.AddUuid(ANSITEXTVIEW("version"), Version)
579 Вызывает WorkerDescriptor.EndObject()
```

<a id="sym-1123475"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::ProcessCancellation

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 588 · function

```
bool UE::DerivedData::FRemoteBuildExecutionRequest::ProcessCancellation()
```

AST · строки 588–600

```
590 Если (bCancelPending.load(std::memory_order_relaxed))
592   Вызывает State.Owner.End(this, [this] { CompletionCallback({State.BuildAction.GetKey(), {}, {}, EStatus::Canceled}); CompletionEvent->Trigger(); })
597   Возвращает true
599 Возвращает false
```

<a id="sym-1123476"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::ProcessCancellation::__anon48b727bd0702

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 593 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::ProcessCancellation::__anon48b727bd0702
```

Лямбда AST · строки 593–596

```
592 Захват лямбды — [this]
594 Вызывает CompletionCallback({State.BuildAction.GetKey(), {}, {}, EStatus::Canceled})
595 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1123477"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::IsResultOk

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 602 · function

```
bool UE::DerivedData::FRemoteBuildExecutionRequest::IsResultOk(const UE::Zen::FZenHttpRequest::Result & Result,const TCHAR * OperationDesc)
```

AST · строки 602–616

```
604 Если (Result == Zen::FZenHttpRequest::Result::Failed)
606   Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "Remote execution system error: operation '%ls' produced a failed result!", OperationDesc)
608   Вызывает State.Owner.End(this, [this] { CompletionCallback({State.BuildAction.GetKey(), {}, {}, EStatus::Error}); CompletionEvent->Trigger(); })
613   Возвращает false
615 Возвращает true
```

<a id="sym-1123478"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::IsResultOk::__anon48b727bd0802

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 609 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::IsResultOk::__anon48b727bd0802
```

Лямбда AST · строки 609–612

```
608 Захват лямбды — [this]
610 Вызывает CompletionCallback({State.BuildAction.GetKey(), {}, {}, EStatus::Error})
611 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1123479"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::IsResponseOk

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 618 · function

```
bool UE::DerivedData::FRemoteBuildExecutionRequest::IsResponseOk(const int ResponseCode,const TCHAR * OperationDesc)
```

AST · строки 618–632

```
620 Если (!UE::Zen::IsSuccessCode(ResponseCode))
622   Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "Remote execution system error: operation '%ls' produced an error result (%d)!", OperationDesc, ResponseCode)
624   Вызывает State.Owner.End(this, [this] { CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Error }); CompletionEvent->Trigger(); })
629   Возвращает false
631 Возвращает true
```

<a id="sym-1123480"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::IsResponseOk::__anon48b727bd0902

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 625 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::IsResponseOk::__anon48b727bd0902
```

Лямбда AST · строки 625–628

```
624 Захват лямбды — [this]
626 Вызывает CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Error })
627 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1123481"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::DetermineIfWorkerExists_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 634 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::DetermineIfWorkerExists_Async()
```

AST · строки 634–652

```
636 Вызывает UE::Tasks::Launch(TEXT("FRemoteBuildExecutionRequest::GetWorkerExists"), [this] { State.WorkerDescriptor = BuildWorkerDescriptor(State.BuildWorker, Executor.GlobalExecutionTimeoutSeconds); State.WorkerDescriptionId = State.WorkerDescriptor.GetHash(); TStringBuilder<128> WorkerUri; WorkerUri.Append("/compute/workers/"); WorkerUri << State.WorkerDescriptionId; UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false); State.Result = Request->PerformBlockingDownload(WorkerUri, nullptr, Zen::EContentType::CbObject); State.ResponseCode = Request->GetResponseCode(); OnWorkerExistsDetermined(State.Result); } )
```

<a id="sym-1123482"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::DetermineIfWorkerExists_Async::__anon48b727bd0a02

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 637 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::DetermineIfWorkerExists_Async::__anon48b727bd0a02
```

Лямбда AST · строки 637–650

```
636 Захват лямбды — [this]
638 Записывает в State.WorkerDescriptor значение BuildWorkerDescriptor(State.BuildWorker, Executor.GlobalExecutionTimeoutSeconds)
639 Записывает в State.WorkerDescriptionId значение State.WorkerDescriptor.GetHash()
641 Объявляет — TStringBuilder<128> WorkerUri;
642 Вызывает WorkerUri.Append("/compute/workers/")
643 Операция — WorkerUri << State.WorkerDescriptionId
645 Объявляет — UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false);
646 Записывает в State.Result значение Request->PerformBlockingDownload(WorkerUri, nullptr, Zen::EContentType::CbObject)
647 Записывает в State.ResponseCode значение Request->GetResponseCode()
649 Вызывает OnWorkerExistsDetermined(State.Result)
```

<a id="sym-1123483"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerObject_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 654 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerObject_Async()
```

AST · строки 654–684

```
656 Вызывает UE::Tasks::Launch(TEXT("FRemoteBuildExecutionRequest::PostWorkerObject"), [this] { TStringBuilder<128> WorkerUri; WorkerUri.Append("/compute/workers/"); WorkerUri << State.WorkerDescriptionId; Executor.Stats.TotalWorkerObjectsUploaded.AddBlob(State.WorkerDescriptor.GetSize()); State.NeedHashes.Empty(); UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false); State.Result = Request->PerformBlockingPost(WorkerUri, State.WorkerDescriptor); State.ResponseCode = Request->GetResponseCode(); if (Request->GetResponseCode() == 404) { FCbObjectView Response = Request->GetResponseAsObject(); FCbArrayView NeedArray = Response["need"].AsArrayView(); for (auto& It : NeedArray) { State.NeedHashes.Add(It.AsHash()); } } OnPostWorkerObjectComplete(State.Result); } )
```

<a id="sym-1123484"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerObject_Async::__anon48b727bd0b02

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 657 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerObject_Async::__anon48b727bd0b02
```

Лямбда AST · строки 657–682

```
656 Захват лямбды — [this]
658 Объявляет — TStringBuilder<128> WorkerUri;
659 Вызывает WorkerUri.Append("/compute/workers/")
660 Операция — WorkerUri << State.WorkerDescriptionId
662 Вызывает Executor.Stats.TotalWorkerObjectsUploaded.AddBlob(State.WorkerDescriptor.GetSize())
664 Вызывает State.NeedHashes.Empty()
666 Объявляет — UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false);
667 Записывает в State.Result значение Request->PerformBlockingPost(WorkerUri, State.WorkerDescriptor)
668 Записывает в State.ResponseCode значение Request->GetResponseCode()
670 Если (Request->GetResponseCode() == 404)
672   Объявляет — FCbObjectView Response = Request->GetResponseAsObject();
673   Объявляет — FCbArrayView NeedArray = Response["need"].AsArrayView();
675   Перебор — for (auto& It : NeedArray)
677     Вызывает State.NeedHashes.Add(It.AsHash())
681 Вызывает OnPostWorkerObjectComplete(State.Result)
```

<a id="sym-1123485"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 686 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async()
```

AST · строки 686–747

```
688 Вызывает UE::Tasks::Launch(TEXT("FRemoteBuildExecutionRequest::PostWorkerPackage"), [this] { TStringBuilder<128> WorkerUri; WorkerUri.Append("/compute/workers/"); WorkerUri << State.WorkerDescriptionId; uint64_t AttachmentBytes{}; FCbPackage Package; { TSet<FIoHash> WorkerFileHashes; State.BuildWorker.IterateExecutables([NeedHashes = State.NeedHashes, &WorkerFileHashes](FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize) { if (NeedHashes.Contains(RawHash)) { WorkerFileHashes.Emplace(RawHash); } }); State.BuildWorker.IterateFiles([NeedHashes = State.NeedHashes, &WorkerFileHashes](FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize) { if (NeedHashes.Contains(RawHash)) { WorkerFileHashes.Emplace(RawHash); } }); if (State.NeedHashes.Num() != WorkerFileHashes.Num()) { UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "Remote execution system error: build input file missing!"); State.Result = UE::Zen::FZenHttpRequest::Result::Failed; State.ResponseCode = 0; OnPostWorkerPackageComplete(State.Result); return; } FRequestOwner BlockingOwner(EPriority::Blocking); State.BuildWorker.Resolve(WorkerFileHashes.Array(), BlockingOwner, [&Package, &AttachmentBytes](FBuildWorkerResolvedParams&& Params) { for (const FCompressedBuffer& Buffer : Params.Files) { Package.AddAttachment(FCbAttachment{ Buffer }); AttachmentBytes += Buffer.GetCompressedSize(); } }); BlockingOwner.Wait(); } Package.SetObject(State.WorkerDescriptor); Executor.Stats.TotalWorkerPackagesUploaded.AddBlob(AttachmentBytes + State.WorkerDescriptor.GetSize()); UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false); State.Result = Request->PerformBlockingPostPackage(WorkerUri, Package); State.ResponseCode = Request->GetResponseCode(); OnPostWorkerPackageComplete(State.Result); } )
```

<a id="sym-1123486"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async::__anon48b727bd0c02

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 689 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async::__anon48b727bd0c02
```

Лямбда AST · строки 689–745

```
688 Захват лямбды — [this]
690 Объявляет — TStringBuilder<128> WorkerUri;
691 Вызывает WorkerUri.Append("/compute/workers/")
692 Операция — WorkerUri << State.WorkerDescriptionId
694 Объявляет — uint64_t AttachmentBytes{};
695 Объявляет — FCbPackage Package;
698 Объявляет — TSet<FIoHash> WorkerFileHashes;
699 Вызывает State.BuildWorker.IterateExecutables([NeedHashes = State.NeedHashes, &WorkerFileHashes](FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize) { if (NeedHashes.Contains(RawHash)) { WorkerFileHashes.Emplace(RawHash); } })
707 Вызывает State.BuildWorker.IterateFiles([NeedHashes = State.NeedHashes, &WorkerFileHashes](FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize) { if (NeedHashes.Contains(RawHash)) { WorkerFileHashes.Emplace(RawHash); } })
715 Если (State.NeedHashes.Num() != WorkerFileHashes.Num())
717   Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "Remote execution system error: build input file missing!")
718   Записывает в State.Result значение UE::Zen::FZenHttpRequest::Result::Failed
719   Записывает в State.ResponseCode значение 0
720   Вызывает OnPostWorkerPackageComplete(State.Result)
721   Завершает вызов без значения
724 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
725 Вызывает State.BuildWorker.Resolve(WorkerFileHashes.Array(), BlockingOwner, [&Package, &AttachmentBytes](FBuildWorkerResolvedParams&& Params) { for (const FCompressedBuffer& Buffer : Params.Files) { Package.AddAttachment(FCbAttachment{ Buffer }); AttachmentBytes += Buffer.GetCompressedSize(); } })
733 Вызывает BlockingOwner.Wait()
736 Вызывает Package.SetObject(State.WorkerDescriptor)
738 Вызывает Executor.Stats.TotalWorkerPackagesUploaded.AddBlob(AttachmentBytes + State.WorkerDescriptor.GetSize())
740 Объявляет — UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false);
741 Записывает в State.Result значение Request->PerformBlockingPostPackage(WorkerUri, Package)
742 Записывает в State.ResponseCode значение Request->GetResponseCode()
744 Вызывает OnPostWorkerPackageComplete(State.Result)
```

<a id="sym-1123487"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async::__anon48b727bd0c02::__anon48b727bd0d02

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 700 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async::__anon48b727bd0c02::__anon48b727bd0d02(FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 700–705

```
699 Захват лямбды — [NeedHashes = State.NeedHashes, &WorkerFileHashes]
701 Если (NeedHashes.Contains(RawHash))
703   Вызывает WorkerFileHashes.Emplace(RawHash)
```

<a id="sym-1123488"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async::__anon48b727bd0c02::__anon48b727bd0e02

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 708 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async::__anon48b727bd0c02::__anon48b727bd0e02(FUtf8StringView Path, const FIoHash& RawHash, uint64 RawSize)
```

Лямбда AST · строки 708–713

```
707 Захват лямбды — [NeedHashes = State.NeedHashes, &WorkerFileHashes]
709 Если (NeedHashes.Contains(RawHash))
711   Вызывает WorkerFileHashes.Emplace(RawHash)
```

<a id="sym-1123489"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async::__anon48b727bd0c02::__anon48b727bd0f02

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 726 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::PostWorkerPackage_Async::__anon48b727bd0c02::__anon48b727bd0f02(FBuildWorkerResolvedParams&& Params)
```

Лямбда AST · строки 726–732

```
725 Захват лямбды — [&Package, &AttachmentBytes]
727 Перебор — for (const FCompressedBuffer& Buffer : Params.Files)
729   Вызывает Package.AddAttachment(FCbAttachment{ Buffer })
730   Обновляет AttachmentBytes операцией += с Buffer.GetCompressedSize()
```

<a id="sym-1123490"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PrepareActionForPost

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 749 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PrepareActionForPost()
```

AST · строки 749–758

```
751 Если (!State.Action)
753   Объявляет — FCbWriter BuildActionWriter;
754   Вызывает State.BuildAction.Save(BuildActionWriter)
755   Записывает в State.Action значение BuildActionWriter.Save().AsObject()
756   Записывает в State.ActionId значение State.Action.GetHash()
```

<a id="sym-1123491"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostActionObject_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 760 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PostActionObject_Async()
```

AST · строки 760–793

```
762 Вызывает UE::Tasks::Launch(TEXT("FRemoteBuildExecutionRequest::PostActionObject"), [this] { PrepareActionForPost(); TStringBuilder<128> ActionUri; ActionUri.Append("/compute/jobs/"); ActionUri << State.WorkerDescriptionId; ActionUri << "?priority=" << (uint8)State.Owner.GetPriority(); State.NeedHashes.Empty(); Executor.Stats.TotalActionObjectsUploaded.AddBlob(State.Action.GetSize()); UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false); State.Result = Request->PerformBlockingPost(ActionUri, State.Action); State.ResponseCode = Request->GetResponseCode(); if (Request->GetResponseCode() == 404) { FCbObjectView Response = Request->GetResponseAsObject(); FCbArrayView NeedArray = Response["need"].AsArrayView(); for (auto& It : NeedArray) { State.NeedHashes.Add(It.AsHash()); } } OnPostActionObjectComplete(State.Result); } )
```

<a id="sym-1123492"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostActionObject_Async::__anon48b727bd1002

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 763 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::PostActionObject_Async::__anon48b727bd1002
```

Лямбда AST · строки 763–791

```
762 Захват лямбды — [this]
764 Вызывает PrepareActionForPost()
766 Объявляет — TStringBuilder<128> ActionUri;
767 Вызывает ActionUri.Append("/compute/jobs/")
768 Операция — ActionUri << State.WorkerDescriptionId
769 Операция — ActionUri << "?priority=" << (uint8)State.Owner.GetPriority()
771 Вызывает State.NeedHashes.Empty()
773 Вызывает Executor.Stats.TotalActionObjectsUploaded.AddBlob(State.Action.GetSize())
775 Объявляет — UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false);
776 Записывает в State.Result значение Request->PerformBlockingPost(ActionUri, State.Action)
777 Записывает в State.ResponseCode значение Request->GetResponseCode()
779 Если (Request->GetResponseCode() == 404)
781   Объявляет — FCbObjectView Response = Request->GetResponseAsObject();
782   Объявляет — FCbArrayView NeedArray = Response["need"].AsArrayView();
784   Перебор — for (auto& It : NeedArray)
786     Вызывает State.NeedHashes.Add(It.AsHash())
790 Вызывает OnPostActionObjectComplete(State.Result)
```

<a id="sym-1123493"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostActionPackage_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 795 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::PostActionPackage_Async()
```

AST · строки 795–842

```
797 Вызывает UE::Tasks::Launch(TEXT("FRemoteBuildExecutionRequest::PostActionPackage"), [this] { PrepareActionForPost(); uint64_t AttachmentBytes{}; FCbPackage ActionPackage; // It's valid for NeedHashes to be empty, in the case we go ahead and skip // the initial "needs" probe because the inputs are very small so we may // as well go ahead and send all of them at once without prior negotiation. State.BuildInputs.Get().IterateInputs([NeedHashes = State.NeedHashes, &ActionPackage, &AttachmentBytes](FUtf8StringView Key, const FCompressedBuffer& Buffer) { if (NeedHashes.IsEmpty() || NeedHashes.Contains(Buffer.GetRawHash())) { ActionPackage.AddAttachment(FCbAttachment{ Buffer }); AttachmentBytes += Buffer.GetCompressedSize(); } }); if (!State.NeedHashes.IsEmpty() && (State.NeedHashes.Num() != ActionPackage.GetAttachments().Num())) { UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "Remote execution system error: build input attachment missing!"); State.Result = UE::Zen::FZenHttpRequest::Result::Failed; State.ResponseCode = 0; OnPostActionPackageComplete(State.Result); return; } ActionPackage.SetObject(State.Action); TStringBuilder<128> ActionUri; ActionUri.Append("/compute/jobs/"); ActionUri << State.WorkerDescriptionId; ActionUri << "?priority=" << (uint8)State.Owner.GetPriority(); Executor.Stats.TotalActionPackagesUploaded.AddBlob(AttachmentBytes + State.Action.GetSize()); UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false); State.Result = Request->PerformBlockingPostPackage(ActionUri, ActionPackage); State.ResponseCode = Request->GetResponseCode(); OnPostActionPackageComplete(State.Result); } )
```

<a id="sym-1123494"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostActionPackage_Async::__anon48b727bd1102

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 798 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::PostActionPackage_Async::__anon48b727bd1102
```

Лямбда AST · строки 798–840

```
797 Захват лямбды — [this]
799 Вызывает PrepareActionForPost()
801 Объявляет — uint64_t AttachmentBytes{};
802 Объявляет — FCbPackage ActionPackage;
808 Вызывает State.BuildInputs.Get().IterateInputs([NeedHashes = State.NeedHashes, &ActionPackage, &AttachmentBytes](FUtf8StringView Key, const FCompressedBuffer& Buffer) { if (NeedHashes.IsEmpty() || NeedHashes.Contains(Buffer.GetRawHash())) { ActionPackage.AddAttachment(FCbAttachment{ Buffer }); AttachmentBytes += Buffer.GetCompressedSize(); } })
817 Если (!State.NeedHashes.IsEmpty() && (State.NeedHashes.Num() != ActionPackage.GetAttachments().Num()))
819   Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "Remote execution system error: build input attachment missing!")
820   Записывает в State.Result значение UE::Zen::FZenHttpRequest::Result::Failed
821   Записывает в State.ResponseCode значение 0
822   Вызывает OnPostActionPackageComplete(State.Result)
823   Завершает вызов без значения
826 Вызывает ActionPackage.SetObject(State.Action)
828 Объявляет — TStringBuilder<128> ActionUri;
829 Вызывает ActionUri.Append("/compute/jobs/")
830 Операция — ActionUri << State.WorkerDescriptionId
831 Операция — ActionUri << "?priority=" << (uint8)State.Owner.GetPriority()
833 Вызывает Executor.Stats.TotalActionPackagesUploaded.AddBlob(AttachmentBytes + State.Action.GetSize())
835 Объявляет — UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false);
836 Записывает в State.Result значение Request->PerformBlockingPostPackage(ActionUri, ActionPackage)
837 Записывает в State.ResponseCode значение Request->GetResponseCode()
839 Вызывает OnPostActionPackageComplete(State.Result)
```

<a id="sym-1123495"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::PostActionPackage_Async::__anon48b727bd1102::__anon48b727bd1202

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 809 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::PostActionPackage_Async::__anon48b727bd1102::__anon48b727bd1202(FUtf8StringView Key, const FCompressedBuffer& Buffer)
```

Лямбда AST · строки 809–815

```
808 Захват лямбды — [NeedHashes = State.NeedHashes, &ActionPackage, &AttachmentBytes]
810 Если (NeedHashes.IsEmpty() || NeedHashes.Contains(Buffer.GetRawHash()))
812   Вызывает ActionPackage.AddAttachment(FCbAttachment{ Buffer })
813   Обновляет AttachmentBytes операцией += с Buffer.GetCompressedSize()
```

<a id="sym-1123496"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::GetResultPackage_Async

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 844 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::GetResultPackage_Async()
```

AST · строки 844–872

```
846 Вызывает UE::Tasks::Launch(TEXT("FRemoteBuildExecutionRequest::GetResultPackage"), [this] { TStringBuilder<128> JobGetUri; JobGetUri.Append("/compute/jobs/"); JobGetUri << State.WorkerDescriptionId; JobGetUri << "/"; JobGetUri << State.ActionId; UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false); State.Result = Request->PerformBlockingDownload(JobGetUri.ToString(), nullptr, UE::Zen::EContentType::CbPackage); State.ResponseCode = Request->GetResponseCode(); if (State.ResponseCode == 200) { Executor.Stats.TotalPackagesDownloaded.AddBlob(Request->GetResponseBuffer().Num()); State.ResultPackage = Request->GetResponseAsPackage(); } else if (State.ResponseCode == 404) { Executor.Stats.TotalTimedOutRemoteBuilds.fetch_add(1, std::memory_order_relaxed); UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "result package missing (uri: %ls)", *JobGetUri); } OnGetResultPackageComplete(State.Result); } )
```

<a id="sym-1123497"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::GetResultPackage_Async::__anon48b727bd1302

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 847 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::GetResultPackage_Async::__anon48b727bd1302
```

Лямбда AST · строки 847–870

```
846 Захват лямбды — [this]
848 Объявляет — TStringBuilder<128> JobGetUri;
849 Вызывает JobGetUri.Append("/compute/jobs/")
850 Операция — JobGetUri << State.WorkerDescriptionId
851 Операция — JobGetUri << "/"
852 Операция — JobGetUri << State.ActionId
854 Объявляет — UE::Zen::FZenScopedRequestPtr Request(Executor.RequestPool.Get(), false);
855 Записывает в State.Result значение Request->PerformBlockingDownload(JobGetUri.ToString(), nullptr, UE::Zen::EContentType::CbPackage)
856 Записывает в State.ResponseCode значение Request->GetResponseCode()
857 Если (State.ResponseCode == 200)
859   Вызывает Executor.Stats.TotalPackagesDownloaded.AddBlob(Request->GetResponseBuffer().Num())
860   Записывает в State.ResultPackage значение Request->GetResponseAsPackage()
862 Иначе
862   Если (State.ResponseCode == 404)
864     Вызывает Executor.Stats.TotalTimedOutRemoteBuilds.fetch_add(1, std::memory_order_relaxed)
866     Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "result package missing (uri: %ls)", *JobGetUri)
869 Вызывает OnGetResultPackageComplete(State.Result)
```

<a id="sym-1123498"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::QueueGetResultPackage

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 874 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::QueueGetResultPackage()
```

AST · строки 874–891

```
876 Объявляет — auto Callback = [this](const bool Continue) mutable { if (!Continue) { State.Owner.End(this, [this] { CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Canceled }); CompletionEvent->Trigger(); }); return; } GetResultPackage_Async(); };
890 Вызывает Executor.AddResultWaitRequest(MoveTemp(Callback))
```

<a id="sym-1123499"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::QueueGetResultPackage::__anon48b727bd1402

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 877 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::QueueGetResultPackage::__anon48b727bd1402(const bool Continue)
```

Лямбда AST · строки 877–888

```
876 Захват лямбды — [this]
878 Если (!Continue)
880   Вызывает State.Owner.End(this, [this] { CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Canceled }); CompletionEvent->Trigger(); })
885   Завершает вызов без значения
887 Вызывает GetResultPackage_Async()
```

<a id="sym-1123500"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::QueueGetResultPackage::__anon48b727bd1402::__anon48b727bd1502

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 881 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::QueueGetResultPackage::__anon48b727bd1402::__anon48b727bd1502
```

Лямбда AST · строки 881–884

```
880 Захват лямбды — [this]
882 Вызывает CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Canceled })
883 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1123501"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnWorkerExistsDetermined

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 893 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnWorkerExistsDetermined(const UE::Zen::FZenHttpRequest::Result & Result)
```

AST · строки 893–929

```
895 Если (ProcessCancellation())
897   Завершает вызов без значения
900 Если (!IsResultOk(Result, TEXT("GetWorkerExists")))
902   Завершает вызов без значения
905 Если (State.ResponseCode == 404)
908   Вызывает PostWorkerObject_Async()
909   Завершает вызов без значения
912 Если (!IsResponseOk(State.ResponseCode, TEXT("GetWorkerExists")))
914   Завершает вызов без значения
918 Если (Executor.IsContentNegotiationEnabled())
920   Вызывает PostActionObject_Async()
922 Иначе
927   Вызывает PostActionPackage_Async()
```

<a id="sym-1123502"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnPostWorkerObjectComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 931 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnPostWorkerObjectComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

AST · строки 931–957

```
933 Если (ProcessCancellation())
935   Завершает вызов без значения
938 Если (!IsResultOk(Result, TEXT("PostWorkerObject")))
940   Завершает вызов без значения
943 Если (State.ResponseCode == 404)
946   Вызывает PostWorkerPackage_Async()
947   Завершает вызов без значения
950 Если (!IsResponseOk(State.ResponseCode, TEXT("PostWorkerObject")))
952   Завершает вызов без значения
956 Вызывает PostActionObject_Async()
```

<a id="sym-1123503"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnPostWorkerPackageComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 958 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnPostWorkerPackageComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

AST · строки 958–972

```
960 Если (ProcessCancellation())
962   Завершает вызов без значения
965 Если (!IsResultOk(Result, TEXT("PostWorkerPackage")) || !IsResponseOk(State.ResponseCode, TEXT("PostWorkerPackage")))
967   Завершает вызов без значения
971 Вызывает PostActionObject_Async()
```

<a id="sym-1123504"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnPostActionObjectComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 974 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnPostActionObjectComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

AST · строки 974–1000

```
976 Если (ProcessCancellation())
978   Завершает вызов без значения
981 Если (!IsResultOk(Result, TEXT("PostActionObject")))
983   Завершает вызов без значения
986 Если (State.ResponseCode == 404)
989   Вызывает PostActionPackage_Async()
990   Завершает вызов без значения
993 Если (!IsResponseOk(State.ResponseCode, TEXT("PostActionObject")))
995   Завершает вызов без значения
999 Вызывает QueueGetResultPackage()
```

<a id="sym-1123505"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnPostActionPackageComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 1002 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnPostActionPackageComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

AST · строки 1002–1016

```
1004 Если (ProcessCancellation())
1006   Завершает вызов без значения
1009 Если (!IsResultOk(Result, TEXT("PostActionPackage")) || !IsResponseOk(State.ResponseCode, TEXT("PostActionPackage")))
1011   Завершает вызов без значения
1015 Вызывает QueueGetResultPackage()
```

<a id="sym-1123506"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 1018 · function

```
void UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete(const UE::Zen::FZenHttpRequest::Result & Result)
```

AST · строки 1018–1101

```
1020 Если (ProcessCancellation())
1022   Завершает вызов без значения
1025 Если (!IsResultOk(Result, TEXT("GetResultPackage")))
1027   Завершает вызов без значения
1030 Если (State.ResponseCode == 202 /* Accepted */)
1033   Вызывает QueueGetResultPackage()
1034   Завершает вызов без значения
1037 Если (!IsResponseOk(State.ResponseCode, TEXT("GetResultPackage")))
1039   Завершает вызов без значения
1044 Объявляет — FOptionalBuildOutput RemoteBuildOutput = FBuildOutput::Load(State.BuildAction.GetName(), State.BuildAction.GetFunction(), State.ResultPackage.GetObject());
1046 Если (RemoteBuildOutput.IsNull())
1048   Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "Remote execution system error: build output blob missing!")
1049   Вызывает State.Owner.End(this, [this] { CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Error }); CompletionEvent->Trigger(); })
1054   Завершает вызов без значения
1057 Объявляет — FBuildOutputBuilder OutputBuilder = State.BuildSystem.CreateOutput(State.BuildAction.GetName(), State.BuildAction.GetFunction());
1059 Перебор — for (const FBuildOutputMessage& Message : RemoteBuildOutput.Get().GetMessages())
1061   Вызывает OutputBuilder.AddMessage(Message)
1064 Перебор — for (const FBuildOutputLog& Log : RemoteBuildOutput.Get().GetLogs())
1066   Вызывает OutputBuilder.AddLog(Log)
1069 Перебор — for (const FValueWithId& Value : RemoteBuildOutput.Get().GetValues())
1071   Объявляет — FCompressedBuffer BufferForValue;
1073   Если (const FCbAttachment* Attachment = State.ResultPackage.FindAttachment(Value.GetRawHash()))
1075     Записывает в BufferForValue значение Attachment->AsCompressedBinary()
1078   Если (BufferForValue.IsNull())
1080     Вызывает UE_LOGF(LogDerivedDataBuildRemoteExecutor, Warning, "Remote execution system error: payload blob missing!")
1081     Вызывает State.Owner.End(this, [this] { CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Error }); CompletionEvent->Trigger(); })
1086     Завершает вызов без значения
1089   Вызывает OutputBuilder.AddValue(Value.GetId(), FValue(MoveTemp(BufferForValue)))
1092 Объявляет — FBuildOutput BuildOutput = OutputBuilder.Build();
1094 Вызывает Executor.Stats.TotalSuccessfulRemoteBuilds.fetch_add(1, std::memory_order_relaxed)
1096 Вызывает State.Owner.End(this, [this, &BuildOutput]() mutable { CompletionCallback({ State.BuildAction.GetKey(), MoveTemp(BuildOutput), {}, EStatus::Ok }); CompletionEvent->Trigger(); })
```

<a id="sym-1123507"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete::__anon48b727bd1602

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 1050 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete::__anon48b727bd1602
```

Лямбда AST · строки 1050–1053

```
1049 Захват лямбды — [this]
1051 Вызывает CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Error })
1052 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1123508"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete::__anon48b727bd1702

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 1082 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete::__anon48b727bd1702
```

Лямбда AST · строки 1082–1085

```
1081 Захват лямбды — [this]
1083 Вызывает CompletionCallback({ State.BuildAction.GetKey(), {}, {}, EStatus::Error })
1084 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1123509"></a>

## UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete::__anon48b727bd1802

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 1097 · function

```
UE::DerivedData::FRemoteBuildExecutionRequest::OnGetResultPackageComplete::__anon48b727bd1802()
```

Лямбда AST · строки 1097–1100

```
1096 Захват лямбды — [this, &BuildOutput]
1098 Вызывает CompletionCallback({ State.BuildAction.GetKey(), MoveTemp(BuildOutput), {}, EStatus::Ok })
1099 Вызывает CompletionEvent->Trigger()
```

<a id="sym-1123510"></a>

## InitDerivedDataBuildRemoteExecutor

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 1107 · function

```
void InitDerivedDataBuildRemoteExecutor()
```

AST · строки 1107–1113

```
1109 Если (!GRemoteBuildWorkerExecutor.IsSet())
1111   Вызывает GRemoteBuildWorkerExecutor.Emplace()
```

<a id="sym-1123511"></a>

## DumpDerivedDataBuildRemoteExecutorStats

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.cpp, строка 1115 · function

```
void DumpDerivedDataBuildRemoteExecutorStats()
```

AST · строки 1115–1123

```
1117 Объявляет — static bool bHasRun = false;
1118 Если (GRemoteBuildWorkerExecutor.IsSet() && !bHasRun)
1120   Записывает в bHasRun значение true
1121   Вызывает GRemoteBuildWorkerExecutor->DumpStats()
```

<a id="sym-1123512"></a>

## InitDerivedDataBuildRemoteExecutor

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.h, строка 5 · prototype

```
void InitDerivedDataBuildRemoteExecutor()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123510)

<a id="sym-1123513"></a>

## DumpDerivedDataBuildRemoteExecutorStats

Source/Editor/UnrealEd/Private/DerivedDataBuildRemoteExecutor.h, строка 6 · prototype

```
void DumpDerivedDataBuildRemoteExecutorStats()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123511)

<a id="sym-1123514"></a>

## InitDerivedDataBuildWorkers

Source/Editor/UnrealEd/Private/DerivedDataBuildWorkers.cpp, строка 17 · function

```
void InitDerivedDataBuildWorkers()
```

AST · строки 17–23

```
19 Если (!GBuildWorkers.IsSet())
21   Вызывает GBuildWorkers.Emplace()
```

<a id="sym-1123515"></a>

## ShutdownDerivedDataBuildWorkers

Source/Editor/UnrealEd/Private/DerivedDataBuildWorkers.cpp, строка 25 · function

```
void ShutdownDerivedDataBuildWorkers()
```

Передаёт управление GBuildWorkers.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает GBuildWorkers.Reset()
```

<a id="sym-1123516"></a>

## InitDerivedDataBuildWorkers

Source/Editor/UnrealEd/Private/DerivedDataBuildWorkers.h, строка 5 · prototype

```
void InitDerivedDataBuildWorkers()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123514)

<a id="sym-1123517"></a>

## ShutdownDerivedDataBuildWorkers

Source/Editor/UnrealEd/Private/DerivedDataBuildWorkers.h, строка 7 · prototype

```
void ShutdownDerivedDataBuildWorkers()
```

[Разбор связанной реализации](symbols-1124.md#sym-1123515)

<a id="sym-1123518"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDialogs,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1123519"></a>

## SChoiceDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 45 · function

```
SChoiceDialog::SLATE_BEGIN_ARGS(SChoiceDialog)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1123520"></a>

## SChoiceDialog::SLATE_ARGUMENT

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 46 · function

```
SChoiceDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

Границы Ctags с фрагментами · строки 46–244

```
56 Записывает в ParentWindow значение InArgs._ParentWindow
57 Записывает в Response значение EAppReturnType::Cancel
58 Записывает в MessageType значение InArgs._MessageType
60 Объявляет — FSlateFontInfo MessageFont( FAppStyle::GetFontStyle("StandardDialog.LargeFont"));
61 Записывает в MyMessage значение InArgs._Message
63 Объявляет — TSharedPtr<SUniformGridPanel> ButtonBox;
65 Объявляет — const FSlateBrush* IconBrush = FDialogUtils::GetMessageCategoryIcon(InArgs._MessageCategory);
67 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(16.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) .MaxHeight(550) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .HAlign(HAlign_Left) [ SNew(SImage) .DesiredSizeOverride(FVector2D(24.f, 24.f)) .Image(IconBrush) ] +SHorizontalBox::Slot() .Padding(16.f, 0.f, 0.f, 0.f) [ SNew(SScrollBox) + SScrollBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(MyMessage) .Font(MessageFont) .WrapTextAt(InArgs._WrapMessageAt) ] ] ] +SVerticalBox::Slot() .Padding(0.f, 32.f, 0.f, 0.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SChoiceDialog::HandleCopyMessageButtonClicked) .ToolTipText(NSLOCTEXT("SChoiceDialog", "CopyMessageTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.f) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(16.f, 0.f, 0.f, 0.f)) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SChoiceDialog::OnCheckboxClicked) .Visibility(this, &SChoiceDialog::GetCheckboxVisibility) .ToolTipText(NSLOCTEXT("SChoiceDialog", "ApplyToAllTooltip", "Make your choice of Yes or No apply to all remaining items in the current operation")) [ SNew(STextBlock) .WrapTextAt(615.0f) .Text(NSLOCTEXT("SChoiceDialog", "ApplyToAllLabel", "Apply to All")) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew( ButtonBox, SUniformGridPanel ) .SlotPadding(FMargin(8.f, 0.f, 0.f, 0.f)) .MinDesiredSlotWidth(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotHeight")) ] ] ] ]
164 Объявляет — TSharedPtr<SButton> PrimaryButton;
165 Объявляет — int32 SlotIndex = 0;
167 Операция — #define ADD_SLOT(Button)\ ButtonBox->AddSlot(SlotIndex++,0)\ [\ SNew( SButton )\ .VAlign(VAlign_Center)\ .HAlign(HAlign_Center)\ .Text( EAppReturnTypeToText(EAppReturnType::Button) )\ .OnClicked( this, &SChoiceDialog::HandleButtonClicked, EAppReturnType::Button )\ ];
177 Операция — #define ADD_SLOT_PRIMARY(Button)\ ButtonBox->AddSlot(SlotIndex++,0)\ [\ SAssignNew( PrimaryButton, SButton )\ .VAlign(VAlign_Center)\ .HAlign(HAlign_Center)\ .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton"))\ .Text( EAppReturnTypeToText(EAppReturnType::Button) )\ .OnClicked( this, &SChoiceDialog::HandleButtonClicked, EAppReturnType::Button )\ ];
189 Выбор ветви — switch ( MessageType )
191   Ветка EAppMsgType::Ok
192     Вызывает ADD_SLOT_PRIMARY(Ok)
194   Ветка EAppMsgType::YesNo
195     Вызывает ADD_SLOT_PRIMARY(Yes)
196     Вызывает ADD_SLOT(No)
198   Ветка EAppMsgType::OkCancel
199     Вызывает ADD_SLOT_PRIMARY(Ok)
200     Вызывает ADD_SLOT(Cancel)
202   Ветка EAppMsgType::YesNoCancel
203     Вызывает ADD_SLOT_PRIMARY(Yes)
204     Вызывает ADD_SLOT(No)
205     Вызывает ADD_SLOT(Cancel)
207   Ветка EAppMsgType::CancelRetryContinue
208     Вызывает ADD_SLOT_PRIMARY(Continue)
209     Вызывает ADD_SLOT(Retry)
210     Вызывает ADD_SLOT(Cancel)
212   Ветка EAppMsgType::YesNoYesAllNoAll
213     Вызывает ADD_SLOT_PRIMARY(Yes)
214     Вызывает ADD_SLOT(No)
216   Ветка EAppMsgType::YesNoYesAllNoAllCancel
217     Вызывает ADD_SLOT_PRIMARY(Yes)
218     Вызывает ADD_SLOT(No)
219     Вызывает ADD_SLOT(Cancel)
221   Ветка EAppMsgType::YesNoYesAll
222     Вызывает ADD_SLOT_PRIMARY(Yes)
223     Вызывает ADD_SLOT(No)
224     Вызывает ADD_SLOT(YesAll)
226   Ветка default
227     Вызывает UE_LOGF(LogDialogs, Fatal, "Invalid Message Type")
231 Если (ensure(PrimaryButton.IsValid()))
234   Вызывает ParentWindow->SetWidgetToFocusOnActivate(PrimaryButton)
236 Иначе
239   Вызывает ParentWindow->SetWidgetToFocusOnActivate(SharedThis(this))
242 Операция — #undef ADD_SLOT
243 Операция — #undef ADD_SLOT_PRIMARY
```

<a id="sym-1123521"></a>

## SChoiceDialog::GetResponse

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 248 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION EAppReturnType::Type SChoiceDialog::GetResponse()
```

AST · строки 248–251

```
250 Возвращает Response
```

<a id="sym-1123522"></a>

## SChoiceDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 253 · function

```
FReply SChoiceDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 253–270

```
256 Если ( InKeyEvent.GetKey() == EKeys::Escape )
258   Возвращает HandleButtonClicked(EAppReturnType::Cancel)
261 Если (InKeyEvent.GetKey() == EKeys::C && InKeyEvent.IsControlDown())
263   Вызывает CopyMessageToClipboard()
265   Возвращает FReply::Handled()
269 Возвращает FReply::Unhandled()
```

<a id="sym-1123523"></a>

## SChoiceDialog::SupportsKeyboardFocus

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 273 · function

```
bool SChoiceDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 273–276

```
275 Возвращает true
```

<a id="sym-1123524"></a>

## SChoiceDialog::EAppReturnTypeToText

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 279 · function

```
FText SChoiceDialog::EAppReturnTypeToText(EAppReturnType::Type ReturnType)
```

AST · строки 279–302

```
281 Выбор ветви — switch(ReturnType)
283   Ветка EAppReturnType::No
284     Возвращает FDialogButtonTexts::Get().No
285   Ветка EAppReturnType::Yes
286     Возвращает FDialogButtonTexts::Get().Yes
287   Ветка EAppReturnType::YesAll
288     Возвращает FDialogButtonTexts::Get().YesAll
289   Ветка EAppReturnType::NoAll
290     Возвращает FDialogButtonTexts::Get().NoAll
291   Ветка EAppReturnType::Cancel
292     Возвращает FDialogButtonTexts::Get().Cancel
293   Ветка EAppReturnType::Ok
294     Возвращает FDialogButtonTexts::Get().Ok
295   Ветка EAppReturnType::Retry
296     Возвращает FDialogButtonTexts::Get().Retry
297   Ветка EAppReturnType::Continue
298     Возвращает FDialogButtonTexts::Get().Continue
299   Ветка default
300     Возвращает LOCTEXT("MissingType", "MISSING RETURN TYPE")
```

<a id="sym-1123525"></a>

## SChoiceDialog::CopyMessageToClipboard

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 309 · function

```
void SChoiceDialog::CopyMessageToClipboard()
```

AST · строки 309–312

```
311 Вызывает FPlatformApplicationMisc::ClipboardCopy( *MyMessage.Get().ToString() )
```

<a id="sym-1123526"></a>

## SChoiceDialog::HandleButtonClicked

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 318 · function

```
FReply SChoiceDialog::HandleButtonClicked(EAppReturnType::Type InResponse)
```

AST · строки 318–340

```
320 Записывает в Response значение InResponse
321 Если ((MessageType == EAppMsgType::YesNoYesAllNoAll || MessageType == EAppMsgType::YesNoYesAllNoAllCancel) && bApplyToAllChecked)
324   Если (Response == EAppReturnType::Yes)
326     Записывает в Response значение EAppReturnType::YesAll
328   Иначе
328     Если (Response == EAppReturnType::No)
330       Записывает в Response значение EAppReturnType::NoAll
334 Вызывает ResultCallback.ExecuteIfBound(ParentWindow.ToSharedRef(), Response)
337 Вызывает ParentWindow->RequestDestroyWindow()
339 Возвращает FReply::Handled()
```

<a id="sym-1123527"></a>

## SChoiceDialog::HandleCopyMessageButtonClicked

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 343 · function

```
FReply SChoiceDialog::HandleCopyMessageButtonClicked()
```

AST · строки 343–347

```
345 Вызывает CopyMessageToClipboard()
346 Возвращает FReply::Handled()
```

<a id="sym-1123528"></a>

## SChoiceDialog::OnCheckboxClicked

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 350 · function

```
void SChoiceDialog::OnCheckboxClicked(ECheckBoxState InNewState)
```

AST · строки 350–353

```
352 Записывает в bApplyToAllChecked значение InNewState == ECheckBoxState::Checked
```

<a id="sym-1123529"></a>

## SChoiceDialog::GetCheckboxVisibility

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 356 · function

```
EVisibility SChoiceDialog::GetCheckboxVisibility() const
```

AST · строки 356–363

```
358 Если (MessageType == EAppMsgType::YesNoYesAllNoAll || MessageType == EAppMsgType::YesNoYesAllNoAllCancel)
360   Возвращает EVisibility::Visible
362 Возвращает EVisibility::Hidden
```

<a id="sym-1123530"></a>

## CreateMsgDlgWindow

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 379 · function

```
void CreateMsgDlgWindow(TSharedPtr<SWindow> & OutWindow,TSharedPtr<SChoiceDialog> & OutDialog,EAppMsgCategory InMessageCategory,EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle,FOnMsgDlgResult ResultCallback=NULL)
```

AST · строки 379–398

```
382 Записывает в OutWindow значение SNew(SWindow) .Title(InTitle) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false).SupportsMaximize(false)
388 Записывает в OutDialog значение SNew(SChoiceDialog) .ParentWindow(OutWindow) .Message(InMessage) .WrapMessageAt(512.0f) .MessageCategory(InMessageCategory) .MessageType(InMessageType)
395 Записывает в OutDialog->ResultCallback значение ResultCallback
397 Вызывает OutWindow->SetContent(OutDialog.ToSharedRef())
```

<a id="sym-1123531"></a>

## OpenMessageDialog_Internal

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 400 · function

```
EAppReturnType::Type OpenMessageDialog_Internal(EAppMsgCategory InMessageCategory,EAppMsgType::Type InMessageType,EAppReturnType::Type InDefaultValue,const FText & InMessage,const FText & InTitle)
```

AST · строки 400–420

```
402 Объявляет — EAppReturnType::Type Response = InDefaultValue;
403 Если (FApp::IsUnattended() == true || GIsRunningUnattendedScript)
405   Вызывает UE_LOGF(LogDialogs, Log, "Message Dialog was triggered in unattended script mode without a default value. %d will be used.", (int32)InDefaultValue)
407 Иначе
409   Объявляет — TSharedPtr<SWindow> MsgWindow = NULL;
410   Объявляет — TSharedPtr<SChoiceDialog> MsgDialog = NULL;
412   Вызывает CreateMsgDlgWindow(MsgWindow, MsgDialog, InMessageCategory, InMessageType, InMessage, InTitle)
414   Вызывает GEditor->EditorAddModalWindow(MsgWindow.ToSharedRef())
416   Записывает в Response значение MsgDialog->GetResponse()
419 Возвращает Response
```

<a id="sym-1123532"></a>

## OpenMessageDialog_Internal

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 422 · function

```
EAppReturnType::Type OpenMessageDialog_Internal(EAppMsgCategory InMessageCategory,EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle)
```

AST · строки 422–465

```
424 Объявляет — EAppReturnType::Type DefaultValue = EAppReturnType::Yes;
425 Выбор ветви — switch (InMessageType)
427   Ветка EAppMsgType::Ok
428     Записывает в DefaultValue значение EAppReturnType::Ok
429     Выходит из ближайшего цикла или switch — break;
430   Ветка EAppMsgType::YesNo
431     Записывает в DefaultValue значение EAppReturnType::No
432     Выходит из ближайшего цикла или switch — break;
433   Ветка EAppMsgType::OkCancel
434     Записывает в DefaultValue значение EAppReturnType::Cancel
435     Выходит из ближайшего цикла или switch — break;
436   Ветка EAppMsgType::YesNoCancel
437     Записывает в DefaultValue значение EAppReturnType::Cancel
438     Выходит из ближайшего цикла или switch — break;
439   Ветка EAppMsgType::CancelRetryContinue
440     Записывает в DefaultValue значение EAppReturnType::Cancel
441     Выходит из ближайшего цикла или switch — break;
442   Ветка EAppMsgType::YesNoYesAllNoAll
443     Записывает в DefaultValue значение EAppReturnType::No
444     Выходит из ближайшего цикла или switch — break;
445   Ветка EAppMsgType::YesNoYesAllNoAllCancel
446   Ветка default
447     Записывает в DefaultValue значение EAppReturnType::Yes
448     Выходит из ближайшего цикла или switch — break;
451 Если (GIsRunningUnattendedScript && InMessageType != EAppMsgType::Ok)
453   Вызывает UE_LOGF(LogDialogs, Error, "Message Dialog was triggered in unattended script mode without a default value. %d will be used.", (int32)DefaultValue)
454   Если (FPlatformMisc::IsDebuggerPresent())
456     Вызывает UE_DEBUG_BREAK()
458   Иначе
460     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Error)
464 Возвращает OpenMessageDialog_Internal(InMessageCategory, InMessageType, DefaultValue, InMessage, InTitle)
```

<a id="sym-1123533"></a>

## OpenMsgDlgInt

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 467 · function

```
EAppReturnType::Type OpenMsgDlgInt(EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle)
```

Возвращает результат OpenMessageDialog_Internal с аргументами EAppMsgCategory::Warning, InMessageType, InMessage, InTitle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает OpenMessageDialog_Internal(EAppMsgCategory::Warning, InMessageType, InMessage, InTitle)
```

<a id="sym-1123534"></a>

## OpenMsgDlgInt

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 472 · function

```
EAppReturnType::Type OpenMsgDlgInt(EAppMsgType::Type InMessageType,EAppReturnType::Type InDefaultValue,const FText & InMessage,const FText & InTitle)
```

Возвращает результат OpenMessageDialog_Internal с аргументами EAppMsgCategory::Warning, InMessageType, InDefaultValue, InMessage, InTitle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает OpenMessageDialog_Internal(EAppMsgCategory::Warning, InMessageType, InDefaultValue, InMessage, InTitle)
```

<a id="sym-1123535"></a>

## OpenMsgDlgInt_NonModal

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 477 · function

```
TSharedRef<SWindow> OpenMsgDlgInt_NonModal(EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle,FOnMsgDlgResult ResultCallback)
```

AST · строки 477–488

```
480 Объявляет — TSharedPtr<SWindow> MsgWindow = NULL;
481 Объявляет — TSharedPtr<SChoiceDialog> MsgDialog = NULL;
483 Вызывает CreateMsgDlgWindow(MsgWindow, MsgDialog, EAppMsgCategory::Warning, InMessageType, InMessage, InTitle, ResultCallback)
485 Вызывает FSlateApplication::Get().AddWindow(MsgWindow.ToSharedRef())
487 Возвращает MsgWindow.ToSharedRef()
```

<a id="sym-1123536"></a>

## SModalDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 493 · function

```
SModalDialog::SLATE_BEGIN_ARGS(SModalDialog)
```

AST · строки 493–493

```
493 Пустое тело функции.
```

<a id="sym-1123537"></a>

## SModalDialog::SLATE_ARGUMENT

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 494 · function

```
SModalDialog::SLATE_ARGUMENT(FText,Message)
```

Границы Ctags · строки 494–536

```
499 Записывает в MyMessage значение InArgs._Message
500 Операция — this->ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) .Padding(5.0f) [ SNew( STextBlock ) .WrapTextAt(615.0f) // 400.0f .Text( MyMessage ) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SButton ) .Text( NSLOCTEXT("UnrealEd", "Yes", "Yes") ) .OnClicked( this, &SModalDialog::OnYesClicked ) .ContentPadding(7.0f) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew( SButton ) .Text( NSLOCTEXT("UnrealEd", "No", "No") ) .OnClicked( this, &SModalDialog::OnNoClicked ) .ContentPadding(7.0f) ] ] ]
```

<a id="sym-1123538"></a>

## SModalDialog::SModalDialog

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 539 · function

```
SModalDialog::SModalDialog()
```

AST · строки 539–542

```
540 Инициализирует — : bUserResponse( false )
541 Пустое тело функции.
```

<a id="sym-1123539"></a>

## SModalDialog::SetWindow

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 544 · function

```
void SModalDialog::SetWindow(TSharedPtr<SWindow> InWindow)
```

Выполняет присваивание MyWindow из InWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 544–547

```
546 Записывает в MyWindow значение InWindow
```

<a id="sym-1123540"></a>

## SModalDialog::GetResponse

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 549 · function

```
bool SModalDialog::GetResponse() const
```

AST · строки 549–549

```
549 Возвращает bUserResponse
```

<a id="sym-1123541"></a>

## SModalDialog::SupportsKeyboardFocus

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 550 · function

```
bool SModalDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 550–550

```
550 Возвращает true
```

<a id="sym-1123542"></a>

## SModalDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 552 · function

```
FReply SModalDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 552–560

```
554 Если (InKeyEvent.GetKey() == EKeys::C && InKeyEvent.IsControlDown())
556   Вызывает FPlatformApplicationMisc::ClipboardCopy( *MyMessage.Get().ToString() )
557   Возвращает FReply::Handled()
559 Возвращает FReply::Unhandled()
```

<a id="sym-1123543"></a>

## SModalDialog::OnYesClicked

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 564 · function

```
FReply SModalDialog::OnYesClicked()
```

AST · строки 564–569

```
566 Записывает в bUserResponse значение true
567 Вызывает MyWindow->RequestDestroyWindow()
568 Возвращает FReply::Handled()
```

<a id="sym-1123544"></a>

## SModalDialog::OnNoClicked

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 571 · function

```
FReply SModalDialog::OnNoClicked()
```

AST · строки 571–576

```
573 Записывает в bUserResponse значение false
574 Вызывает MyWindow->RequestDestroyWindow()
575 Возвращает FReply::Handled()
```

<a id="sym-1123545"></a>

## SModalDialogWithCheckbox::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 592 · function

```
SModalDialogWithCheckbox::SLATE_BEGIN_ARGS(SModalDialogWithCheckbox)
```

AST · строки 592–595

```
593 Инициализирует — : _bHasCancelButton(false) , _WrapMessageAt(512.0f)
595 Пустое тело функции.
```

<a id="sym-1123546"></a>

## SModalDialogWithCheckbox::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 597 · function

```
SModalDialogWithCheckbox::SLATE_ATTRIBUTE(FText,Message)
```

Границы Ctags · строки 597–686

```
628 Записывает в bCheckboxResult значение InArgs._bDefaultCheckValue
629 Записывает в MyWindow значение InArgs._ParentWindow.Get()
630 Записывает в MyMessage значение InArgs._Message
631 Записывает в MyCheckboxMessage значение InArgs._CheckboxMessage
633 Объявляет — FSlateFontInfo MessageFont( FAppStyle::GetFontStyle("StandardDialog.LargeFont"));
635 Операция — ChildSlot [ SNew(SBorder) .Padding(16.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) .Padding(0) .MaxHeight(550) [ SNew( SScrollBox ) + SScrollBox::Slot() [ SNew(SHorizontalBox) // warning image +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew( SImage ) .Image(InArgs._Image) ] // main warning message +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(16.f, 0.f, 0.f, 0.f)) [ SNew( STextBlock ) .WrapTextAt(InArgs._WrapMessageAt) .Text(MyMessage) .Font(MessageFont) ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(FMargin(0.f, 32.f, 0.f, 0.f)) [ ConstructConditionalInternals(InArgs) ] ] ]
```

<a id="sym-1123547"></a>

## SModalDialogWithCheckbox::ConstructConditionalInternals

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 695 · function

```
TSharedRef<SHorizontalBox> SModalDialogWithCheckbox::ConstructConditionalInternals(const FArguments & InArgs)
```

AST · строки 695–748

```
697 Объявляет — TSharedPtr<SPrimaryButton> PrimaryButton;
698 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
701 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .FillWidth(1.0) [ SNew(SCheckBox) .IsChecked(InArgs._bDefaultCheckValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SModalDialogWithCheckbox::OnCheckboxClicked) .Visibility(this, &SModalDialogWithCheckbox::GetCheckboxVisibility) [ SNew( STextBlock ) .WrapTextAt(615.0f) .Text( MyCheckboxMessage ) ] ]
715 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .Padding(FMargin(16.f, 0.f, 0.f, 0.f)) // currently hardcoded until we adjust StandardDialog.SlotPadding .AutoWidth() [ SAssignNew(PrimaryButton, SPrimaryButton) .Text(InArgs._ConfirmText) .OnClicked(this, &SModalDialogWithCheckbox::OnConfirmClicked) ]
727 Если (InArgs._bHasCancelButton)
730   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Right) .Padding(FMargin(8.f, 0.f, 0.f, 0.f)) // currently hardcoded until we adjust StandardDialog.SlotPadding .AutoWidth() [ SNew( SButton ) .Text( InArgs._CancelText ) .OnClicked( this, &SModalDialogWithCheckbox::OnCancelClicked ) ]
742 Если (ensure(MyWindow.Pin()))
744   Вызывает MyWindow.Pin()->SetWidgetToFocusOnActivate(PrimaryButton)
747 Возвращает HorizontalBox
```

<a id="sym-1123548"></a>

## SModalDialogWithCheckbox::SModalDialogWithCheckbox

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 750 · function

```
SModalDialogWithCheckbox::SModalDialogWithCheckbox()
```

AST · строки 750–754

```
751 Инициализирует — : bUserResponse(false) , bCheckboxResult(false)
753 Пустое тело функции.
```

<a id="sym-1123549"></a>

## SModalDialogWithCheckbox::GetResponse

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 757 · function

```
bool SModalDialogWithCheckbox::GetResponse() const
```

AST · строки 757–757

```
757 Возвращает bUserResponse
```

<a id="sym-1123550"></a>

## SModalDialogWithCheckbox::GetCheckBoxState

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 760 · function

```
bool SModalDialogWithCheckbox::GetCheckBoxState() const
```

AST · строки 760–760

```
760 Возвращает bCheckboxResult
```

<a id="sym-1123551"></a>

## SModalDialogWithCheckbox::SupportsKeyboardFocus

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 763 · function

```
bool SModalDialogWithCheckbox::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 763–766

```
765 Возвращает true
```

<a id="sym-1123552"></a>

## SModalDialogWithCheckbox::OnKeyDown

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 769 · function

```
FReply SModalDialogWithCheckbox::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 769–784

```
772 Если ( InKeyEvent.GetKey() == EKeys::Escape )
774   Возвращает OnCancelClicked()
777 Если (InKeyEvent.GetKey() == EKeys::C && InKeyEvent.IsControlDown())
779   Вызывает FPlatformApplicationMisc::ClipboardCopy( *MyMessage.Get().ToString() )
780   Возвращает FReply::Handled()
783 Возвращает FReply::Unhandled()
```

<a id="sym-1123553"></a>

## SModalDialogWithCheckbox::OnConfirmClicked

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 789 · function

```
FReply SModalDialogWithCheckbox::OnConfirmClicked()
```

AST · строки 789–794

```
791 Записывает в bUserResponse значение true
792 Вызывает MyWindow.Pin()->RequestDestroyWindow()
793 Возвращает FReply::Handled()
```

<a id="sym-1123554"></a>

## SModalDialogWithCheckbox::OnCancelClicked

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 797 · function

```
FReply SModalDialogWithCheckbox::OnCancelClicked()
```

AST · строки 797–802

```
799 Записывает в bUserResponse значение false
800 Вызывает MyWindow.Pin()->RequestDestroyWindow()
801 Возвращает FReply::Handled()
```

<a id="sym-1123555"></a>

## SModalDialogWithCheckbox::OnCheckboxClicked

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 805 · function

```
void SModalDialogWithCheckbox::OnCheckboxClicked(ECheckBoxState InNewState)
```

AST · строки 805–808

```
807 Записывает в bCheckboxResult значение InNewState == ECheckBoxState::Checked
```

<a id="sym-1123556"></a>

## SModalDialogWithCheckbox::GetCheckboxVisibility

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 811 · function

```
EVisibility SModalDialogWithCheckbox::GetCheckboxVisibility() const
```

AST · строки 811–814

```
813 Возвращает (MyCheckboxMessage.Get().IsEmpty() ? EVisibility::Hidden : EVisibility::Visible)
```

<a id="sym-1123557"></a>

## SuppressableWarningDialogGetSessionKey

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 831 · function

```
FString SuppressableWarningDialogGetSessionKey(const FString & IniSettingName,const FString & IniSettingFileName)
```

AST · строки 831–834

```
833 Возвращает IniSettingFileName + TEXT("_") + IniSettingName
```

<a id="sym-1123558"></a>

## FSuppressableWarningDialog::FSuppressableWarningDialog

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 836 · function

```
FSuppressableWarningDialog::FSuppressableWarningDialog(const FSetupInfo & Info)
```

AST с фрагментами · строки 836–895

```
839 Вызывает checkf(!Info.ConfirmText.IsEmpty(), TEXT("All warnings should have ConfirmText set!"))
841 Объявляет — const static FString ConfigSection = TEXT("SuppressableDialogs");
843 Объявляет — bool bShouldSuppressDialog = false;
846 Записывает в IniSettingName значение Info.IniSettingName
847 Записывает в IniSettingFileName значение Info.IniSettingFileName
848 Записывает в Prompt значение Info.Message
849 Записывает в ResponseIniSettingName значение Info.IniSettingName + TEXT("_ConfirmResponse")
852 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
858 Операция — else { DialogMode = Info.DialogMode
```

<a id="sym-1123559"></a>

## FSuppressableWarningDialog::ShowModal

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 897 · function

```
FSuppressableWarningDialog::EResult FSuppressableWarningDialog::ShowModal() const
```

AST · строки 897–968

```
899 Объявляет — const FString ConfigSection = TEXT("SuppressableDialogs");
901 Объявляет — bool bShouldSuppressDialog = false;
904 Если (DialogMode == EMode::DontPersistSuppressionAcrossSessions)
906   Записывает в bShouldSuppressDialog значение SuppressedInTheSession.Contains(SuppressableWarningDialogGetSessionKey(IniSettingName, IniSettingFileName))
908 Иначе
910   Вызывает GConfig->GetBool( *ConfigSection, *IniSettingName, bShouldSuppressDialog, IniSettingFileName )
913 Объявляет — EResult RetCode = Suppressed;
914 Если ( !bShouldSuppressDialog )
916   Вызывает GEditor->EditorAddModalWindow(ModalWindow.ToSharedRef())
917   Записывает в RetCode значение (MessageBox->GetResponse()) ? Confirm : Cancel
920   Записывает в bShouldSuppressDialog значение MessageBox->GetCheckBoxState()
922   Если ( RetCode == Confirm )
924     Если (DialogMode == EMode::DontPersistSuppressionAcrossSessions)
926       Если (bShouldSuppressDialog)
928         Вызывает SuppressedInTheSession.Add(SuppressableWarningDialogGetSessionKey(IniSettingName, IniSettingFileName))
931     Иначе
933       Вызывает GConfig->SetBool(*ConfigSection, *IniSettingName, bShouldSuppressDialog, IniSettingFileName)
935       Если (DialogMode == EMode::PersistUserResponse)
937         Вызывает GConfig->SetBool(*ConfigSection, *ResponseIniSettingName, true, IniSettingFileName)
939       Вызывает GConfig->Flush(false, IniSettingFileName)
942   Иначе
944     Если (DialogMode == EMode::PersistUserResponse)
946       Вызывает GConfig->SetBool(*ConfigSection, *IniSettingName, bShouldSuppressDialog, IniSettingFileName)
947       Вызывает GConfig->SetBool(*ConfigSection, *ResponseIniSettingName, false, IniSettingFileName)
948       Вызывает GConfig->Flush(false, IniSettingFileName)
952 Иначе
955   Вызывает UE_LOGF(LogDialogs, Warning, "Suppressed: %ls", *Prompt.ToString())
957   Если (DialogMode == EMode::PersistUserResponse)
960     Объявляет — bool bWasConfirmed = false;
961     Вызывает GConfig->GetBool(*ConfigSection, *ResponseIniSettingName, bWasConfirmed, IniSettingFileName)
963     Записывает в RetCode значение bWasConfirmed ? Confirm : Cancel
967 Возвращает RetCode
```

<a id="sym-1123560"></a>

## PromptUserForDirectory

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 970 · function

```
bool PromptUserForDirectory(FString & OutDirectory,const FString & Message,const FString & DefaultPath)
```

AST · строки 970–990

```
972 Объявляет — bool bFolderSelected = false;
973 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
974 Если ( DesktopPlatform )
976   Объявляет — FString FolderName;
977   Записывает в bFolderSelected значение DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Message, DefaultPath, FolderName )
984   Если ( bFolderSelected )
986     Записывает в OutDirectory значение FolderName
989 Возвращает bFolderSelected
```

<a id="sym-1123561"></a>

## PromptUserIfExistingObject

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 992 · function

```
bool PromptUserIfExistingObject(const FString & Name,const FString & Package,const FString & Group,UPackage * & Pkg)
```

Возвращает результат PromptUserIfExistingObject с аргументами Name, Package, Pkg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–995

```
994 Возвращает PromptUserIfExistingObject(Name, Package, Pkg)
```

<a id="sym-1123562"></a>

## PromptUserIfExistingObject

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 997 · function

```
bool PromptUserIfExistingObject(const FString & Name,const FString & Package,UPackage * & Pkg)
```

AST · строки 997–1050

```
999 Объявляет — FString QualifiedName = Package + TEXT(".");
1000 Обновляет QualifiedName операцией += с Name
1003 Объявляет — UObject* ExistingObject = StaticFindObject( UObject::StaticClass(), nullptr, *QualifiedName );
1004 Если ( ExistingObject != nullptr )
1008   Объявляет — TSharedRef<SMessageDialog> ConfirmDialog = SNew(SMessageDialog) .Icon(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) .Title(FText(NSLOCTEXT("UnrealEd", "ReplaceExistingObjectInPackageConfirmation_Title", "Overwrite Existing Object"))) .Message(FText::Format(NSLOCTEXT("UnrealEd", "ReplaceExistingObjectInPackageConfirmation_Message", "An object already exists with this name.\n\n\tName: {0}\n\tClass: {1}\n\tAsset path: {2}\n\nOverwrite the existing object?"), FText::FromString(Name), FText::FromString(ExistingObject->GetClass()->GetName()), FText::FromString(Package))) .Buttons({ SCustomDialog::FButton(NSLOCTEXT("UnrealEd", "ReplaceExistingObjectInPackageConfirmation_ButtonOverwrite", "Overwrite")).SetPrimary(true), SCustomDialog::FButton(NSLOCTEXT("UnrealEd", "ReplaceExistingObjectInPackageConfirmation_ButtonCancel", "Cancel")), }) .ContentMinWidth(300.0f);
1020   Объявляет — uint32 ConfirmationResult = ConfirmDialog->ShowModal();
1022   Объявляет — bool bWantReplace = ConfirmationResult == 0;
1024   Если ( bWantReplace )
1028     Если (ObjectTools::DeleteSingleObject( ExistingObject ))
1031       Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS )
1034       Записывает в Pkg значение CreatePackage(*Package)
1036     Иначе
1039       Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( NSLOCTEXT("DlgNewGeneric", "ContentBrowser_CannotDeleteExistingAsset", "The new asset wasn't created due to a problem while attempting\nto delete the existing '{0}' asset."), FText::FromString( Name ) ) )
1040       Возвращает false
1043   Иначе
1046     Возвращает false
1049 Возвращает true
```

<a id="sym-1123563"></a>

## SGenericDialogWidget::Construct

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 1052 · function

```
void SGenericDialogWidget::Construct(const FArguments & InArgs)
```

AST · строки 1052–1093

```
1054 Объявляет — TSharedPtr<SWidget> ContentWidget;
1055 Если (InArgs._UseScrollBox)
1057   Записывает в ContentWidget значение SNew(SBox) .MaxDesiredHeight(static_cast<float>(InArgs._ScrollBoxMaxHeight)) [ SNew(SScrollBox) +SScrollBox::Slot() [ InArgs._Content.Widget ] ]
1068 Иначе
1070   Записывает в ContentWidget значение InArgs._Content.Widget
1073 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ ContentWidget.ToSharedRef() ] +SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() .Padding(0.f, 2.f, 0.f, 0.f) [ SNew(SButton) .Text( NSLOCTEXT("UnrealEd", "OK", "OK") ) .OnClicked(this, &SGenericDialogWidget::OnOK_Clicked) ] ]
1092 Записывает в OkPressedDelegate значение InArgs._OnOkPressed
```

<a id="sym-1123564"></a>

## SGenericDialogWidget::OpenDialog

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 1095 · function

```
void SGenericDialogWidget::OpenDialog(const FText & InDialogTitle,const TSharedRef<SWidget> & DisplayContent,const FArguments & InArgs,bool bAsModalDialog)
```

AST · строки 1095–1130

```
1097 Объявляет — TSharedPtr< SWindow > Window;
1098 Объявляет — TSharedPtr< SGenericDialogWidget > GenericDialogWidget;
1100 Записывает в Window значение SNew(SWindow) .Title(InDialogTitle) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew( SBorder ) .Padding( 4.f ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ SAssignNew(GenericDialogWidget, SGenericDialogWidget) .UseScrollBox(InArgs._UseScrollBox) .ScrollBoxMaxHeight(InArgs._ScrollBoxMaxHeight) .OnOkPressed(InArgs._OnOkPressed) [ DisplayContent ] ] ]
1120 Вызывает GenericDialogWidget->SetWindow(Window)
1122 Если (bAsModalDialog)
1124   Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
1126 Иначе
1128   Вызывает FSlateApplication::Get().AddWindow( Window.ToSharedRef() )
```

<a id="sym-1123565"></a>

## SGenericDialogWidget::OnOK_Clicked

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 1132 · function

```
FReply SGenericDialogWidget::OnOK_Clicked(void)
```

AST · строки 1132–1139

```
1134 Вызывает OkPressedDelegate.ExecuteIfBound()
1136 Вызывает MyWindow.Pin()->RequestDestroyWindow()
1138 Возвращает FReply::Handled()
```

<a id="sym-1123566"></a>

## UE::Private::CreateModalDialogWindow

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 1141 · function

```
TSharedRef<SWindow> UE::Private::CreateModalDialogWindow(const FText & InTitle,TSharedRef<SWidget> Contents,ESizingRule Sizing,FVector2D MinDimensions)
```

Границы Ctags · строки 1141–1166

```
1148 Возвращает SNew(SWindow) .Title(InTitle) .SizingRule(Sizing) .MinWidth(MinDimensions.X) .MinHeight(MinDimensions.Y) .ClientSize(MinDimensions) .SupportsMaximize(false) .SupportsMinimize(false) .HasCloseButton(false) [ SNew(SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ MoveTemp(Contents) ] ]
```

<a id="sym-1123567"></a>

## UE::Private::ShowModalDialogWindow

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 1168 · function

```
void UE::Private::ShowModalDialogWindow(TSharedRef<SWindow> Window)
```

Передаёт управление GEditor->EditorAddModalWindow с аргументами Window. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1168–1171

```
1170 Вызывает GEditor->EditorAddModalWindow(Window)
```

<a id="sym-1123568"></a>

## UE::Private::ShowNonModalDialogWindow

Source/Editor/UnrealEd/Private/Dialogs/Dialogs.cpp, строка 1173 · function

```
void UE::Private::ShowNonModalDialogWindow(TSharedRef<SWindow> Window)
```

Границы Ctags · строки 1173–1184

```
1175 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
1176 Если (MainFrameModule.GetParentWindow().IsValid())
1178   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window, MainFrameModule.GetParentWindow().ToSharedRef())
1180 Иначе
1182   Вызывает FSlateApplication::Get().AddWindow(Window)
```

<a id="sym-1123569"></a>

## OpenMessageDialog_Internal

Source/Editor/UnrealEd/Private/Dialogs/DialogsPrivate.h, строка 17 · prototype

```
EAppReturnType::Type OpenMessageDialog_Internal(EAppMsgCategory InMessageCategory,EAppMsgType::Type InMessageType,const FText & InMessage,const FText & InTitle)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123532)

Комментарий исходника

```
Opens a modal/blocking message box dialog (with an additional 'copy message text' button), and returns the result immediately
For internal use only, use FMessageDialog::Open() instead.

@param InMessageCategory	The category of message box to display (ie, which icon to use)
@param InMessageType		The type of message box to display (e.g. 'ok', or 'yes'/'no' etc.)
@param InMessage			The message to display in the message box
@param InTitle			The title to display for the message box
@return					Returns the result of the user input
```

<a id="sym-1123570"></a>

## SDlgMoveAsset::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 32 · function

```
SDlgMoveAsset::SLATE_BEGIN_ARGS(SDlgMoveAsset)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1123571"></a>

## SDlgMoveAsset::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 36 · function

```
SDlgMoveAsset::SLATE_ATTRIBUTE(FString,AssetPackage)
```

Границы Ctags · строки 36–191

```
56 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
57 Вызывает ParentWindow->SetWidgetToFocusOnActivate(SharedThis(this))
60 Записывает в AssetPackage значение InArgs._AssetPackage.Get()
61 Записывает в AssetGroup значение InArgs._AssetGroup.Get()
62 Записывает в AssetName значение InArgs._AssetName.Get()
66 Записывает в bLegacyOrMapPackage значение InArgs._bUseLegacyMapPackage.Get()
68 Объявляет — EVisibility LegacyOrMapPackageVisibility = EVisibility::Collapsed;
69 Объявляет — FText LegacyOrMapPackagePathText = NSLOCTEXT("ModalDialogs", "SDlgMoveAsset_Path", "Path");
71 Если (bLegacyOrMapPackage)
74   Записывает в LegacyOrMapPackageVisibility значение EVisibility::Visible
75   Записывает в LegacyOrMapPackagePathText значение NSLOCTEXT("ModalDialogs", "SDlgMoveAsset_Package", "Package")
78 Операция — ChildSlot [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ SNew(SVerticalBox) // Add user input block +SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(3.0f) [ SNew(SGridPanel) +SGridPanel::Slot(0,0) .Padding(0,0,10,5) [ SNew(STextBlock) .Text(LegacyOrMapPackagePathText) ] // This box will not be editable if the package is a map or legacy. +SGridPanel::Slot(1,0) .Padding(0,0,0,5) [ SNew(SEditableTextBox) .Text( FText::FromString(AssetPackage) ) .OnTextCommitted(this, &SDlgMoveAsset::OnPathChange) .IsEnabled(!bLegacyOrMapPackage) .MinDesiredWidth(250) ] // The visibility of the following components is conditional upon // the package being legacy or a map package. +SGridPanel::Slot(0,1) .Padding(0,0,10,5) [ SNew(STextBlock) .Text(NSLOCTEXT("ModalDialogs", "SDlgMoveAsset_Group", "Group")) .Visibility(LegacyOrMapPackageVisibility) ] +SGridPanel::Slot(1,1) .Padding(0,0,0,5) [ SNew(SEditableTextBox) .Text(FText::FromString(AssetGroup)) .OnTextCommitted(this, &SDlgMoveAsset::OnGroupChange) .MinDesiredWidth(250) .Visibility(LegacyOrMapPackageVisibility) ] +SGridPanel::Slot(0,2) .Padding(0,0,10,0) [ SNew(STextBlock) .Text(NSLOCTEXT("ModalDialogs", "SDlgMoveAsset_Name", "Name")) .Visibility(LegacyOrMapPackageVisibility) ] +SGridPanel::Slot(1,2) [ SNew(SEditableTextBox) .Text(FText::FromString(AssetName)) .OnTextCommitted(this, &SDlgMoveAsset::OnNameChange) .MinDesiredWidth(250) .Visibility(LegacyOrMapPackageVisibility) ] ] ] // Add Ok, Ok to all and Cancel buttons. +SVerticalBox::Slot() .AutoHeight() .Padding(5) .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text( NSLOCTEXT("ModalDialogs", "SDlgMoveAsset_OK", "OK") ) .OnClicked( this, &SDlgMoveAsset::OnButtonClick, FDlgMoveAsset::OK ) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text( NSLOCTEXT("ModalDialogs", "SDlgMoveAsset_OKToAll", "OK to All") ) .OnClicked( this, &SDlgMoveAsset::OnButtonClick, FDlgMoveAsset::OKToAll ) ] +SUniformGridPanel::Slot(2,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text( NSLOCTEXT("ModalDialogs", "SDlgMoveAsset_Cancel", "Cancel") ) .OnClicked( this, &SDlgMoveAsset::OnButtonClick, FDlgMoveAsset::Cancel ) ] ] ] ]
```

<a id="sym-1123572"></a>

## SDlgMoveAsset::SDlgMoveAsset

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 193 · function

```
SDlgMoveAsset::SDlgMoveAsset()
```

AST · строки 193–197

```
194 Инициализирует — : bUserResponse(FDlgMoveAsset::Cancel) , bLegacyOrMapPackage(false)
196 Пустое тело функции.
```

<a id="sym-1123573"></a>

## SDlgMoveAsset::GetUserResponse

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 203 · function

```
FDlgMoveAsset::EResult SDlgMoveAsset::GetUserResponse() const
```

AST · строки 203–206

```
205 Возвращает bUserResponse
```

<a id="sym-1123574"></a>

## SDlgMoveAsset::GetNewPackage

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 209 · function

```
FString SDlgMoveAsset::GetNewPackage() const
```

AST · строки 209–212

```
211 Возвращает AssetPackage
```

<a id="sym-1123575"></a>

## SDlgMoveAsset::GetNewGroup

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 215 · function

```
FString SDlgMoveAsset::GetNewGroup() const
```

AST · строки 215–218

```
217 Возвращает AssetGroup
```

<a id="sym-1123576"></a>

## SDlgMoveAsset::GetNewName

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 221 · function

```
FString SDlgMoveAsset::GetNewName() const
```

AST · строки 221–224

```
223 Возвращает AssetName
```

<a id="sym-1123577"></a>

## SDlgMoveAsset::SupportsKeyboardFocus

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 227 · function

```
bool SDlgMoveAsset::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 227–230

```
229 Возвращает true
```

<a id="sym-1123578"></a>

## SDlgMoveAsset::OnKeyDown

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 233 · function

```
FReply SDlgMoveAsset::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 233–242

```
236 Если ( InKeyEvent.GetKey() == EKeys::Escape )
238   Возвращает OnButtonClick(FDlgMoveAsset::Cancel)
241 Возвращает FReply::Unhandled()
```

<a id="sym-1123579"></a>

## SDlgMoveAsset::OnButtonClick

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 251 · function

```
FReply SDlgMoveAsset::OnButtonClick(FDlgMoveAsset::EResult ButtonID)
```

AST · строки 251–266

```
253 Вызывает ParentWindow->RequestDestroyWindow()
254 Записывает в bUserResponse значение ButtonID
256 Если (ButtonID != FDlgMoveAsset::Cancel)
258   Если (!ValidatePackage())
261     Записывает в bUserResponse значение FDlgMoveAsset::Cancel
265 Возвращает FReply::Handled()
```

<a id="sym-1123580"></a>

## SDlgMoveAsset::OnPathChange

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 269 · function

```
void SDlgMoveAsset::OnPathChange(const FText & NewPackage,ETextCommit::Type CommitInfo)
```

AST · строки 269–272

```
271 Записывает в AssetPackage значение NewPackage.ToString()
```

<a id="sym-1123581"></a>

## SDlgMoveAsset::OnGroupChange

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 275 · function

```
void SDlgMoveAsset::OnGroupChange(const FText & NewGroup,ETextCommit::Type CommitInfo)
```

AST · строки 275–278

```
277 Записывает в AssetGroup значение NewGroup.ToString()
```

<a id="sym-1123582"></a>

## SDlgMoveAsset::OnNameChange

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 281 · function

```
void SDlgMoveAsset::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

AST · строки 281–284

```
283 Записывает в AssetName значение NewName.ToString()
```

<a id="sym-1123583"></a>

## SDlgMoveAsset::ValidatePackage

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 287 · function

```
bool SDlgMoveAsset::ValidatePackage()
```

AST · строки 287–306

```
289 Если ( !bLegacyOrMapPackage )
292   Записывает в AssetGroup значение TEXT("")
293   Записывает в AssetName значение FPackageName::GetLongPackageAssetName(AssetPackage)
296 Объявляет — FText Reason;
297 Если ( !FPackageName::IsValidLongPackageName( AssetPackage, false, &Reason ) || !FName(*AssetGroup).IsValidGroupName( Reason, true ) || !FName(*AssetName).IsValidObjectName( Reason ) )
301   Вызывает FMessageDialog::Open( EAppMsgType::Ok, Reason )
302   Возвращает 0
305 Возвращает true
```

<a id="sym-1123584"></a>

## FDlgMoveAsset::FDlgMoveAsset

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 326 · function

```
FDlgMoveAsset::FDlgMoveAsset(bool bInLegacyOrMapPackage,const FString & InPackage,const FString & InGroup,const FString & InName,const FText & InTitle)
```

AST · строки 326–357

```
328 Если (FSlateApplication::IsInitialized())
330   Записывает в MoveAssetWindow значение SNew(SWindow) .Title(InTitle) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule( ESizingRule::Autosized )
335   Объявляет — FString CurrentAssetPackage, CurrentAssetGroup;
337   Если (!bInLegacyOrMapPackage)
339     Записывает в CurrentAssetGroup значение TEXT("")
340     Записывает в CurrentAssetPackage значение FPackageName::GetLongPackagePath(InPackage) + TEXT("/") + InName
342   Иначе
344     Записывает в CurrentAssetPackage значение InPackage
345     Записывает в CurrentAssetGroup значение InGroup
348   Записывает в MoveAssetWidget значение SNew(SDlgMoveAsset) .AssetName(InName) .AssetGroup(CurrentAssetGroup) .AssetPackage(CurrentAssetPackage) .bUseLegacyMapPackage(bInLegacyOrMapPackage) .ParentWindow(MoveAssetWindow)
355   Вызывает MoveAssetWindow->SetContent( MoveAssetWidget.ToSharedRef() )
```

<a id="sym-1123585"></a>

## FDlgMoveAsset::ShowModal

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 359 · function

```
FDlgMoveAsset::EResult FDlgMoveAsset::ShowModal()
```

AST · строки 359–363

```
361 Вызывает GEditor->EditorAddModalWindow(MoveAssetWindow.ToSharedRef())
362 Возвращает (EResult)MoveAssetWidget->GetUserResponse()
```

<a id="sym-1123586"></a>

## FDlgMoveAsset::GetNewPackage

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 365 · function

```
FString FDlgMoveAsset::GetNewPackage() const
```

AST · строки 365–370

```
367 Вызывает check(MoveAssetWidget.IsValid())
368 Возвращает MoveAssetWidget->GetNewPackage()
```

<a id="sym-1123587"></a>

## FDlgMoveAsset::GetNewGroup

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 372 · function

```
FString FDlgMoveAsset::GetNewGroup() const
```

AST · строки 372–376

```
374 Вызывает check(MoveAssetWidget.IsValid())
375 Возвращает MoveAssetWidget->GetNewGroup()
```

<a id="sym-1123588"></a>

## FDlgMoveAsset::GetNewName

Source/Editor/UnrealEd/Private/Dialogs/DlgMoveAssets.cpp, строка 378 · function

```
FString FDlgMoveAsset::GetNewName() const
```

AST · строки 378–382

```
380 Вызывает check(MoveAssetWidget.IsValid())
381 Возвращает MoveAssetWidget->GetNewName()
```

<a id="sym-1123589"></a>

## SDlgPickAssetPath::Construct

Source/Editor/UnrealEd/Private/Dialogs/DlgPickAssetPath.cpp, строка 20 · function

```
void SDlgPickAssetPath::Construct(const FArguments & InArgs)
```

AST · строки 20–112

```
22 Записывает в AssetPath значение FText::FromString(FPackageName::GetLongPackagePath(InArgs._DefaultAssetPath.ToString()))
23 Записывает в AssetName значение FText::FromString(FPackageName::GetLongPackageAssetName(InArgs._DefaultAssetPath.ToString()))
25 Объявляет — FPathPickerConfig PathPickerConfig;
26 Записывает в PathPickerConfig.DefaultPath значение AssetPath.ToString()
27 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SDlgPickAssetPath::OnPathChange)
28 Записывает в PathPickerConfig.bAddDefaultPath значение true
29 Записывает в PathPickerConfig.bAllowClassesFolder значение true
30 Записывает в PathPickerConfig.bAllowReadOnlyFolders значение InArgs._AllowReadOnlyFolders
31 Записывает в PathPickerConfig.bCanShowDevelopersFolder значение InArgs._CanShowDevelopersFolder
32 Записывает в PathPickerConfig.bShowViewOptions значение InArgs._ShowViewOptions
34 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
36 Вызывает SWindow::Construct(SWindow::FArguments() .Title(InArgs._Title) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450,450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2,2,2,4) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) .Padding(3.0f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 10, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Name", "Name")) ] +SHorizontalBox::Slot() [ SNew(SEditableTextBox) .Text(AssetName) .OnTextCommitted(this, &SDlgPickAssetPath::OnNameChange) .MinDesiredWidth(250) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8.f, 16.f) [ SNew(SUniformGridPanel) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) +SUniformGridPanel::Slot(0,0) [ SNew(SPrimaryButton) .Text(LOCTEXT("Save", "Save")) .OnClicked(this, &SDlgPickAssetPath::OnButtonClick, EAppReturnType::Ok) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SDlgPickAssetPath::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-1123590"></a>

## SDlgPickAssetPath::OnNameChange

Source/Editor/UnrealEd/Private/Dialogs/DlgPickAssetPath.cpp, строка 114 · function

```
void SDlgPickAssetPath::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

Выполняет присваивание AssetName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в AssetName значение NewName
```

<a id="sym-1123591"></a>

## SDlgPickAssetPath::OnPathChange

Source/Editor/UnrealEd/Private/Dialogs/DlgPickAssetPath.cpp, строка 119 · function

```
void SDlgPickAssetPath::OnPathChange(const FString & NewPath)
```

AST · строки 119–122

```
121 Записывает в AssetPath значение FText::FromString(NewPath)
```

<a id="sym-1123592"></a>

## SDlgPickAssetPath::OnButtonClick

Source/Editor/UnrealEd/Private/Dialogs/DlgPickAssetPath.cpp, строка 124 · function

```
FReply SDlgPickAssetPath::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 124–140

```
126 Записывает в UserResponse значение ButtonID
128 Если (ButtonID == EAppReturnType::Cancel || ValidatePackage())
131   Вызывает RequestDestroyWindow()
133 Иначе
136   Записывает в UserResponse значение EAppReturnType::Cancel
139 Возвращает FReply::Handled()
```

<a id="sym-1123593"></a>

## SDlgPickAssetPath::ValidatePackage

Source/Editor/UnrealEd/Private/Dialogs/DlgPickAssetPath.cpp, строка 143 · function

```
bool SDlgPickAssetPath::ValidatePackage()
```

AST · строки 143–160

```
145 Объявляет — FText Reason;
146 Если (!FPackageName::IsValidLongPackageName(GetFullAssetPath().ToString(), false, &Reason) || !FName(*AssetName.ToString()).IsValidObjectName(Reason))
149   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Reason )
150   Возвращает false
153 Если (FPackageName::DoesPackageExist(GetFullAssetPath().ToString()) || FindObject<UObject>(NULL, *(AssetPath.ToString() + "/" + AssetName.ToString() + "." + AssetName.ToString())) != NULL)
155   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("AssetAlreadyExists", "Asset {0} already exists."), GetFullAssetPath()))
156   Возвращает false
159 Возвращает true
```

<a id="sym-1123594"></a>

## SDlgPickAssetPath::ShowModal

Source/Editor/UnrealEd/Private/Dialogs/DlgPickAssetPath.cpp, строка 162 · function

```
EAppReturnType::Type SDlgPickAssetPath::ShowModal()
```

AST · строки 162–166

```
164 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
165 Возвращает UserResponse
```

<a id="sym-1123595"></a>

## SDlgPickAssetPath::GetAssetPath

Source/Editor/UnrealEd/Private/Dialogs/DlgPickAssetPath.cpp, строка 168 · function

```
const FText & SDlgPickAssetPath::GetAssetPath()
```

Границы Ctags · строки 168–171

```
170 Возвращает AssetPath
```

<a id="sym-1123596"></a>

## SDlgPickAssetPath::GetAssetName

Source/Editor/UnrealEd/Private/Dialogs/DlgPickAssetPath.cpp, строка 173 · function

```
const FText & SDlgPickAssetPath::GetAssetName()
```

Границы Ctags · строки 173–176

```
175 Возвращает AssetName
```

<a id="sym-1123597"></a>

## SDlgPickAssetPath::GetFullAssetPath

Source/Editor/UnrealEd/Private/Dialogs/DlgPickAssetPath.cpp, строка 178 · function

```
FText SDlgPickAssetPath::GetFullAssetPath()
```

AST · строки 178–181

```
180 Возвращает FText::FromString(AssetPath.ToString() + "/" + AssetName.ToString())
```

<a id="sym-1123598"></a>

## SDlgPickPath::Construct

Source/Editor/UnrealEd/Private/Dialogs/DlgPickPath.cpp, строка 17 · function

```
void SDlgPickPath::Construct(const FArguments & InArgs)
```

AST · строки 17–84

```
19 Записывает в Path значение FText::FromString(FPackageName::GetLongPackagePath(InArgs._DefaultPath.ToString()))
21 Объявляет — FPathPickerConfig PathPickerConfig;
22 Записывает в PathPickerConfig.DefaultPath значение Path.ToString()
23 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SDlgPickPath::OnPathChange)
24 Записывает в PathPickerConfig.bAddDefaultPath значение true
25 Записывает в PathPickerConfig.bAllowReadOnlyFolders значение InArgs._AllowReadOnlyFolders
26 Записывает в PathPickerConfig.bCanShowDevelopersFolder значение InArgs._CanShowDevelopersFolder
27 Записывает в PathPickerConfig.bShowViewOptions значение InArgs._ShowViewOptions
29 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
31 Вызывает SWindow::Construct(SWindow::FArguments() .Title(InArgs._Title) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450,450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2,2,2,4) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) .Padding(3.0f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SDlgPickPath::OnButtonClick, EAppReturnType::Ok) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SDlgPickPath::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-1123599"></a>

## SDlgPickPath::OnPathChange

Source/Editor/UnrealEd/Private/Dialogs/DlgPickPath.cpp, строка 86 · function

```
void SDlgPickPath::OnPathChange(const FString & NewPath)
```

AST · строки 86–89

```
88 Записывает в Path значение FText::FromString(NewPath)
```

<a id="sym-1123600"></a>

## SDlgPickPath::OnButtonClick

Source/Editor/UnrealEd/Private/Dialogs/DlgPickPath.cpp, строка 91 · function

```
FReply SDlgPickPath::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 91–102

```
93 Записывает в UserResponse значение ButtonID
95 Если (ButtonID == EAppReturnType::Cancel || ValidatePath())
98   Вызывает RequestDestroyWindow()
101 Возвращает FReply::Handled()
```

<a id="sym-1123601"></a>

## SDlgPickPath::ValidatePath

Source/Editor/UnrealEd/Private/Dialogs/DlgPickPath.cpp, строка 105 · function

```
bool SDlgPickPath::ValidatePath()
```

AST · строки 105–115

```
107 Объявляет — FText Reason;
108 Если (Path.IsEmpty())
110   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NoPathChooseError", "You must select a path."))
111   Возвращает false
114 Возвращает true
```

<a id="sym-1123602"></a>

## SDlgPickPath::ShowModal

Source/Editor/UnrealEd/Private/Dialogs/DlgPickPath.cpp, строка 117 · function

```
EAppReturnType::Type SDlgPickPath::ShowModal()
```

AST · строки 117–121

```
119 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
120 Возвращает UserResponse
```

<a id="sym-1123603"></a>

## SDlgPickPath::GetPath

Source/Editor/UnrealEd/Private/Dialogs/DlgPickPath.cpp, строка 123 · function

```
const FText & SDlgPickPath::GetPath()
```

Границы Ctags · строки 123–126

```
125 Возвращает Path
```

<a id="sym-1123604"></a>

## FArchiveGenerateReferenceGraph::FArchiveGenerateReferenceGraph

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 23 · function

```
FArchiveGenerateReferenceGraph::FArchiveGenerateReferenceGraph(FReferenceGraph & OutGraph)
```

AST · строки 23–52

```
24 Инициализирует — : CurrentObject(NULL), ObjectGraph(OutGraph)
28 Записывает в ArIsObjectReferenceCollector значение true
29 Записывает в ArIgnoreOuterRef значение true
32 Цикл — for( FThreadSafeObjectIterator It; It; ++It )
34   Объявляет — UObject* Object = *It;
37   Если ( !Object->HasAnyFlags( RF_Transient ) && IsValid(Object) )
42     Если ( !VisitedObjects.Find( Object ) && !Object->IsA( AActor::StaticClass() ) )
45       Записывает в CurrentObject значение Object
47       Вызывает VisitedObjects.Add( Object )
48       Вызывает Object->Serialize( *this )
```

<a id="sym-1123605"></a>

## FArchiveGenerateReferenceGraph::operator <<

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 54 · function

```
FArchive & FArchiveGenerateReferenceGraph::operator <<(UObject * & Object)
```

Границы Ctags · строки 54–106

```
57 Объявляет — const bool bValidObject = IsValid(Object) && // Object should be valid !Object->HasAnyFlags( RF_Transient ) && // Should not be transient (Cast<UClass>(Object) == NULL);
62 Если ( bValidObject )
65   Объявляет — FReferenceGraphNode* ReferencedNode = ObjectGraph.FindRef( Object );
66   Если ( ReferencedNode == NULL )
69     Записывает в ReferencedNode значение ObjectGraph.Add( Object, new FReferenceGraphNode( Object ) )
73   Объявляет — FReferenceGraphNode* ReferencerNode = ObjectGraph.FindRef( CurrentObject );
74   Если ( ReferencerNode == NULL )
77     Записывает в ReferencerNode значение ObjectGraph.Add( CurrentObject, new FReferenceGraphNode( CurrentObject ) )
81   Если ( Object != CurrentObject )
85     Вызывает ReferencedNode->Links.Add( ReferencerNode )
88   Если ( !VisitedObjects.Find( Object ) && !Object->IsA( AActor::StaticClass() ) )
93     Объявляет — UObject* PrevObject = CurrentObject;
95     Записывает в CurrentObject значение Object
97     Вызывает VisitedObjects.Add( Object )
99     Вызывает Object->Serialize( *this )
101     Записывает в CurrentObject значение PrevObject
105 Возвращает *this
```

<a id="sym-1123606"></a>

## ReferenceTreeView::Helpers::SelectObjectInEditor

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 113 · function

```
void ReferenceTreeView::Helpers::SelectObjectInEditor(UObject * InObjectToSelect)
```

AST · строки 113–134

```
115 Объявляет — AActor* Actor = Cast<AActor>( InObjectToSelect );
116 Если ( Actor )
119   Если ( !Actor->HasAnyFlags(RF_ClassDefaultObject) )
122     Вызывает GEditor->SelectNone( false, true )
123     Вызывает GEditor->SelectActor( Actor, true, true, true )
124     Вызывает GEditor->MoveViewportCamerasToActor( *Actor, true )
127 Иначе
130   Объявляет — TArray<UObject*> ObjectsToSync;
131   Вызывает ObjectsToSync.Add(InObjectToSelect)
132   Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
```

<a id="sym-1123607"></a>

## FReferenceTreeDataContainer::FReferenceTreeDataContainer

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 144 · function

```
FReferenceTreeDataContainer::FReferenceTreeDataContainer(UObject * InObject)
```

AST · строки 144–145

```
144 Инициализирует — : Object(InObject)
145 Пустое тело функции.
```

<a id="sym-1123608"></a>

## FReferenceTreeDataContainer::GetToolTipText

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 147 · function

```
FText FReferenceTreeDataContainer::GetToolTipText() const
```

AST · строки 147–159

```
149 Если (IAssetTools::Get().ShowingContentVersePath())
151   Объявляет — UE::Core::FVersePath VersePath = Object->GetVersePath();
152   Если (VersePath.IsValid())
154     Возвращает FText::FromString(MoveTemp(VersePath).ToString())
158 Возвращает FText::FromString(Object->GetPathName())
```

<a id="sym-1123609"></a>

## SReferenceTreeRow::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 169 · function

```
SReferenceTreeRow::SLATE_BEGIN_ARGS(SReferenceTreeRow)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1123610"></a>

## SReferenceTreeRow::SLATE_ARGUMENT

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 170 · function

```
SReferenceTreeRow::SLATE_ARGUMENT(FReferenceTreeItemPtr,Item)
```

Границы Ctags · строки 170–210

```
181 Записывает в Item значение InArgs._Item
183 Объявляет — FFormatNamedArguments Args;
184 Вызывает Args.Add( TEXT("ClassName"), FText::FromString( Item->Object->GetClass()->GetName() ) )
185 Вызывает Args.Add( TEXT("ObjectName"), FText::FromString( Item->Object->GetName() ) )
187 Операция — this->ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text( FText::Format( NSLOCTEXT("ReferenceTree", "ReferenceTree_Object/ClassTitle", "{ClassName}({ObjectName})"), Args ) ) ] ]
205 Вызывает STableRow< FReferenceTreeItemPtr >::ConstructInternal( STableRow::FArguments() .ShowSelection(true), InOwnerTableView )
```

<a id="sym-1123611"></a>

## SReferenceTreeRow::OnMouseButtonDoubleClick

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 214 · function

```
FReply SReferenceTreeRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 214–223

```
217 Если ( Item->Object )
219   Вызывает ReferenceTreeView::Helpers::SelectObjectInEditor( Item->Object )
222 Возвращает FReply::Handled()
```

<a id="sym-1123612"></a>

## SReferenceTree::OpenDialog

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 232 · function

```
void SReferenceTree::OpenDialog(UObject * InObject)
```

AST · строки 232–261

```
234 Если (SingletonInstance.IsValid())
236   Вызывает SingletonInstance.Pin()->RequestDestroyWindow()
239 Объявляет — TSharedPtr< SWindow > Window;
240 Объявляет — TSharedPtr< SReferenceTree > ReferenceTreeWidget;
242 Записывает в Window значение SNew(SWindow) .Title(NSLOCTEXT("ReferenceTree", "ReferenceTree_Title", "Reference Tree")) .ClientSize(FVector2D(300.0f, 400.0f)) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew( SBorder ) .Padding( 4.f ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ SAssignNew(ReferenceTreeWidget, SReferenceTree) .Object(InObject) ] ]
256 Вызывает ReferenceTreeWidget->SetWindow(Window)
258 Записывает в SingletonInstance значение Window
260 Вызывает FSlateApplication::Get().AddWindow( Window.ToSharedRef() )
```

<a id="sym-1123613"></a>

## SReferenceTree::Construct

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 263 · function

```
void SReferenceTree::Construct(const FArguments & InArgs)
```

AST · строки 263–328

```
265 Записывает в bShowScriptRefs значение false
267 Объявляет — TSharedRef< SHeaderRow > HeaderRowWidget = SNew( SHeaderRow ) .Visibility( EVisibility::Collapsed ) // Quality label column +SHeaderRow::Column( ColumnID_ReferenceLabel ) .DefaultLabel( NSLOCTEXT("SoundWaveOptions", "ReferenceColumnLabel", "Reference") ) .FillWidth( 1.0f );
278 Объявляет — TSharedRef< FUICommandList > CommandList(new FUICommandList());
279 Объявляет — FMenuBarBuilder MenuBarBuilder( CommandList );
281 Вызывает MenuBarBuilder.AddPullDownMenu( NSLOCTEXT("ReferenceTreeView", "View", "View"), NSLOCTEXT("ReferenceTreeView", "View_Tooltip", "View settings for the reference tree."), FNewMenuDelegate::CreateRaw( this, &SReferenceTree::FillViewEntries ) )
282 Вызывает MenuBarBuilder.AddPullDownMenu( NSLOCTEXT("ReferenceTreeView", "Options", "Options"), NSLOCTEXT("ReferenceTreeView", "Options_Tooltip", "Options for the reference tree."), FNewMenuDelegate::CreateRaw( this, &SReferenceTree::FillOptionsEntries ) )
285 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ MenuBarBuilder.MakeWidget() ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ReferenceTreeView, SReferenceTreeView) // Point the tree to our array of root-level items. Whenever this changes, we'll call RequestTreeRefresh() .TreeItemsSource( &ReferenceTreeRoot ) // Called to child items for any given parent item .OnGetChildren( this, &SReferenceTree::OnGetChildrenForReferenceTree ) // Generates the actual widget for a list item .OnGenerateRow( this, &SReferenceTree::OnGenerateRowForReferenceTree ) // Generates the right click menu. .OnContextMenuOpening( this, &SReferenceTree::BuildMenuWidget ) // Header for the tree .HeaderRow(HeaderRowWidget) ] +SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SButton) .Text( NSLOCTEXT("UnrealEd", "OK", "OK") ) .OnClicked(this, &SReferenceTree::OnOK_Clicked) ] ]
325 Вызывает PopulateTree(InArgs._Object)
327 Вызывает FEditorDelegates::MapChange.AddRaw(this, &SReferenceTree::OnEditorMapChange)
```

<a id="sym-1123614"></a>

## SReferenceTree::~SReferenceTree

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 330 · function

```
SReferenceTree::~SReferenceTree()
```

AST · строки 330–335

```
332 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
334 Вызывает DestroyGraphAndTree()
```

<a id="sym-1123615"></a>

## SReferenceTree::PopulateTree

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 337 · function

```
void SReferenceTree::PopulateTree(UObject * InRootObject)
```

AST · строки 337–379

```
339 Если ( InRootObject == NULL )
341   Завершает вызов без значения
345 Вызывает DestroyGraphAndTree()
347 Объявляет — FArchiveGenerateReferenceGraph GenerateReferenceGraph( ReferenceGraph );
351 Вызывает ReferenceTreeRoot.Empty()
354 Вызывает ReferenceTreeRoot.Add(MakeShareable(new FReferenceTreeDataContainer( InRootObject )))
356 Объявляет — const FReferenceGraphNode* RootGraphNode = ReferenceGraph.FindRef( InRootObject );
358 Объявляет — bool bIsReferenced = false;
359 Если ( RootGraphNode )
362   Цикл — for( TSet<FReferenceGraphNode*>::TConstIterator It(RootGraphNode->Links); It; ++It )
364     Объявляет — FReferenceGraphNode* Link = *It;
365     Объявляет — UObject* Reference = Link->Object;
366     Если ( ( bShowScriptRefs || !Reference->HasAnyFlags( RF_ClassDefaultObject ) ) && ( Reference->IsA( UActorComponent::StaticClass() ) || ObjectTools::IsObjectBrowsable( Reference ) ) && !Reference->HasAnyFlags( RF_Transient ) )
368       Записывает в bIsReferenced значение true
371       Вызывает PopulateTreeRecursive( *Link, ReferenceTreeRoot[0] )
377 Вызывает SetAllExpansionStates(true)
378 Вызывает ReferenceTreeView->RequestTreeRefresh()
```

<a id="sym-1123616"></a>

## SReferenceTree::PopulateTreeRecursive

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 381 · function

```
bool SReferenceTree::PopulateTreeRecursive(FReferenceGraphNode & InNode,FReferenceTreeItemPtr InParentNode)
```

AST · строки 381–440

```
384 Записывает в InNode.bVisited значение true
386 Объявляет — bool bNodesWereAdded = false;
388 Объявляет — UObject* ObjectToDisplay = InNode.GetObjectToDisplay( bShowScriptRefs );
390 Если ( ObjectToDisplay )
393   Вызывает InParentNode->ChildrenReferences.Add(MakeShareable(new FReferenceTreeDataContainer( ObjectToDisplay )))
396   Записывает в bNodesWereAdded значение true
398   Объявляет — uint32 NumChildrenAdded = 0;
400   Объявляет — const uint32 MaxChildrenPerNodeToDisplay = 50;
403   Цикл — for( TSet<FReferenceGraphNode*>::TConstIterator It(InNode.Links); It; ++It )
405     Если ( NumChildrenAdded == MaxChildrenPerNodeToDisplay )
412       Выходит из ближайшего цикла или switch — break;
415     Объявляет — FReferenceGraphNode* Link = *It;
416     Объявляет — UObject* Object = Link->Object;
420     Объявляет — bool bObjectIsValid = !Object->HasAnyFlags( RF_Transient ) && ( Object->IsA( UActorComponent::StaticClass() ) || // Allow actor components to pass so that their actors can be displayed Object->IsA( UPolys::StaticClass() ) || // Allow polys to pass so BSP can be displayed ObjectTools::IsObjectBrowsable( Object ) );
425     Если ( Link->bVisited == false && bObjectIsValid )
427       Если ( PopulateTreeRecursive( *Link, InParentNode->ChildrenReferences[InParentNode->ChildrenReferences.Num() - 1] ) )
429         Операция — ++NumChildrenAdded
437 Записывает в InNode.bVisited значение false
439 Возвращает bNodesWereAdded
```

<a id="sym-1123617"></a>

## SReferenceTree::OnGetChildrenForReferenceTree

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 442 · function

```
void SReferenceTree::OnGetChildrenForReferenceTree(FReferenceTreeItemPtr InParent,TArray<FReferenceTreeItemPtr> & OutChildren)
```

Выполняет присваивание OutChildren из InParent->ChildrenReferences. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 442–446

```
445 Записывает в OutChildren значение InParent->ChildrenReferences
```

<a id="sym-1123618"></a>

## SReferenceTree::BuildMenuWidget

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 448 · function

```
TSharedPtr<SWidget> SReferenceTree::BuildMenuWidget()
```

AST · строки 448–480

```
451 Объявляет — TSharedPtr< FUICommandList > Commands;
453 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
454 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, Commands);
456 Если (ReferenceTreeView->GetSelectedItems().Num())
458   Объявляет — UObject* SelectedObject = ReferenceTreeView->GetSelectedItems()[0]->Object;
459   Объявляет — AActor* Actor = Cast<AActor>( SelectedObject );
460   Если ( Actor )
462     Объявляет — FUIAction SelectActorAction( FExecuteAction::CreateStatic( ReferenceTreeView::Helpers::SelectObjectInEditor, SelectedObject ) );
463     Вызывает MenuBuilder.AddMenuEntry(NSLOCTEXT("ReferenceTreeView", "SelectActor", "Select Actor"), NSLOCTEXT("ReferenceTreeView", "SelectActor_Tooltip", "Select the actor in the viewport."), FSlateIcon(), SelectActorAction)
465     Объявляет — FUIAction ViewPropertiesAction( FExecuteAction::CreateRaw( this, &SReferenceTree::OnMenuViewProperties, Actor ) );
466     Вызывает MenuBuilder.AddMenuEntry(NSLOCTEXT("ReferenceTreeView", "ViewProperties", "View Properties"), NSLOCTEXT("ReferenceTreeView", "ViewProperties_Tooltip", "View the actor's properties."), FSlateIcon(), ViewPropertiesAction)
468   Иначе
470     Объявляет — FUIAction OpenEditorAction( FExecuteAction::CreateRaw( this, &SReferenceTree::OnMenuShowEditor, SelectedObject ) );
471     Вызывает MenuBuilder.AddMenuEntry(NSLOCTEXT("ReferenceTreeView", "OpenEditor", "Open Editor"), NSLOCTEXT("ReferenceTreeView", "OpenEditor_ToolTip", "Opens the asset's editor."), FSlateIcon(), OpenEditorAction)
473     Объявляет — FUIAction ShowInContentBrowserAction( FExecuteAction::CreateStatic( ReferenceTreeView::Helpers::SelectObjectInEditor, SelectedObject ) );
474     Вызывает MenuBuilder.AddMenuEntry(NSLOCTEXT("ReferenceTreeView", "ShowInContentBrowser", "Show in Content Browser"), NSLOCTEXT("ReferenceTreeView", "ShowInContentBrowser_Tooltip", "Shows the asset in the Content Browser."), FSlateIcon(), ShowInContentBrowserAction)
479 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1123619"></a>

## SReferenceTree::FillViewEntries

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 482 · function

```
void SReferenceTree::FillViewEntries(FMenuBuilder & MenuBuilder)
```

AST · строки 482–490

```
484 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("ReferenceTreeView", "RebuildTree", "Rebuild Tree"), NSLOCTEXT("ReferenceTreeView", "RebuildTree_Tooltip", "Rebuilds the tree."), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SReferenceTree::PopulateTree, ReferenceTreeRoot.Num()? ReferenceTreeRoot[0]->Object : NULL) ) )
486 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("ReferenceTreeView", "CollapseAll", "Collapse All"), NSLOCTEXT("ReferenceTreeView", "CollapseAll_Tooltip", "Collapses all items in the tree."), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SReferenceTree::SetAllExpansionStates, false) ) )
488 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("ReferenceTreeView", "ExpandAll", "Expand All"), NSLOCTEXT("ReferenceTreeView", "ExpandAll_Tooltip", "Expands all items in the tree."), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SReferenceTree::SetAllExpansionStates, true) ) )
```

<a id="sym-1123620"></a>

## SReferenceTree::FillOptionsEntries

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 492 · function

```
void SReferenceTree::FillOptionsEntries(FMenuBuilder & MenuBuilder)
```

AST · строки 492–496

```
494 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("ReferenceTreeView", "ShowScriptObjects", "Show Script Objects"), NSLOCTEXT("ReferenceTreeView", "ShowScriptObjects_Tooltip", "Toggles displaying script objects in the tree."), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SReferenceTree::OnShowScriptReferences), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &SReferenceTree::OnShowScriptReferences_Checked)), NAME_None, EUserInterfaceActionType::Check )
```

<a id="sym-1123621"></a>

## SReferenceTree::SetAllExpansionStates

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 498 · function

```
void SReferenceTree::SetAllExpansionStates(bool bInExpansionState)
```

AST · строки 498–505

```
501 Цикл — for(int32 ChildIndex = 0; ChildIndex < ReferenceTreeRoot.Num(); ChildIndex++)
503   Вызывает SetAllExpansionStates_Helper( ReferenceTreeRoot[ChildIndex], bInExpansionState )
```

<a id="sym-1123622"></a>

## SReferenceTree::SetAllExpansionStates_Helper

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 507 · function

```
void SReferenceTree::SetAllExpansionStates_Helper(FReferenceTreeItemPtr InNode,bool bInExpansionState)
```

AST · строки 507–516

```
509 Вызывает ReferenceTreeView->SetItemExpansion(InNode, bInExpansionState)
512 Цикл — for(int32 ChildIndex = 0; ChildIndex < InNode->ChildrenReferences.Num(); ChildIndex++)
514   Вызывает SetAllExpansionStates_Helper( InNode->ChildrenReferences[ChildIndex], bInExpansionState )
```

<a id="sym-1123623"></a>

## SReferenceTree::OnEditorMapChange

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 518 · function

```
void SReferenceTree::OnEditorMapChange(uint32 InMapChangeFlags)
```

AST · строки 518–525

```
520 Если ( MapChangeEventFlags::WorldTornDown)
523   Вызывает DestroyGraphAndTree()
```

<a id="sym-1123624"></a>

## SReferenceTree::DestroyGraphAndTree

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 527 · function

```
void SReferenceTree::DestroyGraphAndTree()
```

AST · строки 527–541

```
530 Вызывает ReferenceTreeRoot.Empty()
533 Цикл — for( FReferenceGraph::TIterator It(ReferenceGraph); It; ++It )
535   Операция — delete It.Value()
536   Записывает в It.Value() значение NULL
540 Вызывает ReferenceGraph.Empty()
```

<a id="sym-1123625"></a>

## SReferenceTree::OnMenuViewProperties

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 543 · function

```
void SReferenceTree::OnMenuViewProperties(AActor * InActor)
```

AST · строки 543–552

```
546 Вызывает GUnrealEd->ShowActorProperties()
549 Объявляет — TArray<AActor*> Actors;
550 Вызывает Actors.Add(InActor)
551 Вызывает GUnrealEd->UpdateFloatingPropertyWindowsFromActorList(Actors)
```

<a id="sym-1123626"></a>

## SReferenceTree::OnMenuShowEditor

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 554 · function

```
void SReferenceTree::OnMenuShowEditor(UObject * InObject)
```

AST · строки 554–558

```
557 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InObject)
```

<a id="sym-1123627"></a>

## SReferenceTree::OnShowScriptReferences

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 560 · function

```
void SReferenceTree::OnShowScriptReferences()
```

AST · строки 560–568

```
562 Записывает в bShowScriptRefs значение !bShowScriptRefs
564 Если (ReferenceTreeRoot.Num())
566   Вызывает PopulateTree(ReferenceTreeRoot[0]->Object)
```

<a id="sym-1123628"></a>

## SReferenceTree::OnOK_Clicked

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 570 · function

```
FReply SReferenceTree::OnOK_Clicked(void)
```

AST · строки 570–575

```
572 Вызывает MyWindow.Pin()->RequestDestroyWindow()
574 Возвращает FReply::Handled()
```

<a id="sym-1123629"></a>

## SReferenceTree::OnGenerateRowForReferenceTree

Source/Editor/UnrealEd/Private/Dialogs/DlgReferenceTree.cpp, строка 577 · function

```
TSharedRef<ITableRow> SReferenceTree::OnGenerateRowForReferenceTree(FReferenceTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 577–583

```
579 Возвращает SNew( SReferenceTreeRow, OwnerTable ) .Item( Item ) .ToolTipText( Item.ToSharedRef(), &FReferenceTreeDataContainer::GetToolTipText )
```

<a id="sym-1123630"></a>

## SBuildProgressWidget::SBuildProgressWidget

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 13 · function

```
SBuildProgressWidget::SBuildProgressWidget()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1123631"></a>

## SBuildProgressWidget::~SBuildProgressWidget

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 17 · function

```
SBuildProgressWidget::~SBuildProgressWidget()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1123632"></a>

## SBuildProgressWidget::Construct

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 21 · function

```
void SBuildProgressWidget::Construct(const FArguments & InArgs)
```

AST · строки 21–95

```
23 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .Padding(0.0f) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .VAlign(VAlign_Top) .AutoHeight() .Padding(10.0f, 10.0f, 10.0f, 2.0f ) [ SNew(STextBlock) .Text(NSLOCTEXT("BuildProgress", "BuildStatusLabel", "Build Status")) .Font(FAppStyle::Get().GetFontStyle("HeadingExtraSmall")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.White")) ] + SVerticalBox::Slot() .VAlign(VAlign_Top) .Padding(10.0f, 2.0f) [ SNew( SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( STextBlock ) .Text( this, &SBuildProgressWidget::OnGetBuildTimeText ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0, 10.0f, 7.0f) [ SNew( STextBlock ) .Text( this, &SBuildProgressWidget::OnGetProgressText ) ] ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() .Padding(10.0f, 1.0f) [ SNew( STextBlock ) .Text( NSLOCTEXT("BuildProgress", "BuildProgressLabel", "Build Progress") ) ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() .Padding( 10.0f, 7.0f, 10.0f, 7.0f ) [ SNew(SProgressBar) .Percent( this, &SBuildProgressWidget::OnGetProgressFraction ) ] +SVerticalBox::Slot() .Padding(15.0f, 10.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SButton) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text( NSLOCTEXT("BuildProgress", "StopBuildButtonLabel", "Stop Build") ) .OnClicked( this, &SBuildProgressWidget::OnStopBuild ) ] ] ]
91 Записывает в BuildStartTime значение -1
92 Записывает в bStoppingBuild значение false
93 Вызывает SetBuildStatusText( FText::GetEmpty() )
94 Вызывает SetBuildProgressPercent( 0, 100 )
```

<a id="sym-1123633"></a>

## SBuildProgressWidget::OnGetProgressText

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 97 · function

```
FText SBuildProgressWidget::OnGetProgressText() const
```

AST · строки 97–100

```
99 Возвращает ProgressStatusText
```

<a id="sym-1123634"></a>

## SBuildProgressWidget::UpdateProgressText

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 102 · function

```
void SBuildProgressWidget::UpdateProgressText()
```

AST · строки 102–115

```
104 Если ( ProgressNumerator > 0 && ProgressDenominator > 0 )
106   Объявляет — FFormatNamedArguments Args;
107   Вызывает Args.Add( TEXT("StatusText"), BuildStatusText )
108   Вызывает Args.Add( TEXT("ProgressCompletePercentage"), FText::AsPercent( (float)ProgressNumerator/ProgressDenominator) )
109   Записывает в ProgressStatusText значение FText::Format( NSLOCTEXT("BuildProgress", "ProgressStatusFormat", "{StatusText} ({ProgressCompletePercentage})"), Args )
111 Иначе
113   Записывает в ProgressStatusText значение BuildStatusText
```

<a id="sym-1123635"></a>

## SBuildProgressWidget::OnGetBuildTimeText

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 117 · function

```
FText SBuildProgressWidget::OnGetBuildTimeText() const
```

AST · строки 117–121

```
120 Возвращает BuildStatusTime
```

<a id="sym-1123636"></a>

## SBuildProgressWidget::OnGetProgressFraction

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 123 · function

```
TOptional<float> SBuildProgressWidget::OnGetProgressFraction() const
```

AST · строки 123–136

```
126 Если ( ProgressNumerator > 0 && ProgressDenominator > 0 )
128   Возвращает (float)ProgressNumerator/ProgressDenominator
130 Иначе
134   Возвращает TOptional<float>()
```

<a id="sym-1123637"></a>

## SBuildProgressWidget::SetBuildType

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 138 · function

```
void SBuildProgressWidget::SetBuildType(EBuildType InBuildType)
```

Выполняет присваивание BuildType из InBuildType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в BuildType значение InBuildType
```

<a id="sym-1123638"></a>

## SBuildProgressWidget::BuildElapsedTimeText

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 143 · function

```
FText SBuildProgressWidget::BuildElapsedTimeText() const
```

AST · строки 143–147

```
146 Возвращает FText::AsTimespan( FDateTime::Now() - BuildStartTime )
```

<a id="sym-1123639"></a>

## SBuildProgressWidget::UpdateTime

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 149 · function

```
void SBuildProgressWidget::UpdateTime()
```

AST · строки 149–152

```
151 Записывает в BuildStatusTime значение BuildElapsedTimeText()
```

<a id="sym-1123640"></a>

## SBuildProgressWidget::SetBuildStatusText

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 154 · function

```
void SBuildProgressWidget::SetBuildStatusText(const FText & StatusText)
```

AST · строки 154–164

```
156 Вызывает UpdateTime()
159 Если ( !bStoppingBuild )
161   Записывает в BuildStatusText значение StatusText
162   Вызывает UpdateProgressText()
```

<a id="sym-1123641"></a>

## SBuildProgressWidget::SetBuildProgressPercent

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 166 · function

```
void SBuildProgressWidget::SetBuildProgressPercent(int32 InProgressNumerator,int32 InProgressDenominator)
```

AST · строки 166–177

```
168 Вызывает UpdateTime()
171 Если ( !bStoppingBuild )
173   Записывает в ProgressNumerator значение InProgressNumerator
174   Записывает в ProgressDenominator значение InProgressDenominator
175   Вызывает UpdateProgressText()
```

<a id="sym-1123642"></a>

## SBuildProgressWidget::MarkBuildStartTime

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 179 · function

```
void SBuildProgressWidget::MarkBuildStartTime()
```

AST · строки 179–182

```
181 Записывает в BuildStartTime значение FDateTime::Now()
```

<a id="sym-1123643"></a>

## SBuildProgressWidget::OnStopBuild

Source/Editor/UnrealEd/Private/Dialogs/SBuildProgress.cpp, строка 184 · function

```
FReply SBuildProgressWidget::OnStopBuild()
```

AST · строки 184–193

```
186 Вызывает FUnrealEdMisc::Get().SetMapBuildCancelled( true )
188 Вызывает SetBuildStatusText( NSLOCTEXT("UnrealEd", "StoppingMapBuild", "Stopping Map Build...") )
190 Записывает в bStoppingBuild значение true
192 Возвращает FReply::Handled()
```

<a id="sym-1123644"></a>

## SPendingDeleteRow::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 53 · function

```
SPendingDeleteRow::SLATE_BEGIN_ARGS(SPendingDeleteRow)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1123645"></a>

## SPendingDeleteRow::SLATE_END_ARGS

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 54 · function

```
SPendingDeleteRow::SLATE_END_ARGS()
```

Границы Ctags · строки 54–61

```
58 Записывает в Item значение InItem
60 Вызывает SMultiColumnTableRow< TSharedPtr<FPendingDelete> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1123646"></a>

## SPendingDeleteRow::GenerateWidgetForColumn

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 63 · function

```
TSharedRef<SWidget> SPendingDeleteRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 63–105

```
65 Если ( ColumnName == DeleteAssetsView::ColumnID_Asset )
67   Возвращает SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding( 3, 0, 0, 0 ) [ SNew( STextBlock ) .Text(FText::FromString(Item->GetObject()->GetName())) ]
76 Иначе
76   Если ( ColumnName == DeleteAssetsView::ColumnID_AssetClass )
78     Возвращает SNew( STextBlock ) .Text(FText::FromString(Item->GetObject()->GetClass()->GetName()))
81   Иначе
81     Если ( ColumnName == DeleteAssetsView::ColumnID_DiskReferences )
83       Объявляет — FFormatNamedArguments Args;
84       Вызывает Args.Add( TEXT( "AssetCount" ), FText::AsNumber( Item->RemainingDiskReferences ) )
86       Объявляет — FText OnDiskCountText = Item->RemainingDiskReferences > 1 ? FText::Format( LOCTEXT( "OnDiskAssetReferences", "{AssetCount} References" ), Args ) : FText::Format( LOCTEXT( "OnDiskAssetReference", "{AssetCount} Reference" ), Args );
88       Возвращает SNew( STextBlock ) .Text( OnDiskCountText ) .Visibility( Item->RemainingDiskReferences > 0 ? EVisibility::Visible : EVisibility::Hidden )
92     Иначе
92       Если ( ColumnName == DeleteAssetsView::ColumnID_MemoryReferences )
94         Объявляет — FFormatNamedArguments Args;
95         Вызывает Args.Add( TEXT( "ReferenceCount" ), FText::AsNumber( Item->RemainingMemoryReferences ) )
97         Объявляет — FText InMemoryCountText = Item->RemainingMemoryReferences > 1 ? FText::Format( LOCTEXT( "InMemoryReferences", "{ReferenceCount} References" ), Args ) : FText::Format( LOCTEXT( "OnDiskReference", "{ReferenceCount} Reference" ), Args );
99         Возвращает SNew( STextBlock ) .Text( InMemoryCountText ) .Visibility( Item->RemainingMemoryReferences > 0 ? EVisibility::Visible : EVisibility::Hidden )
104 Возвращает SNullWidget::NullWidget
```

<a id="sym-1123647"></a>

## SPendingFolderDeleteRow::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 114 · function

```
SPendingFolderDeleteRow::SLATE_BEGIN_ARGS(SPendingFolderDeleteRow)
```

AST · строки 114–115

```
115 Пустое тело функции.
```

<a id="sym-1123648"></a>

## SPendingFolderDeleteRow::SLATE_END_ARGS

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 116 · function

```
SPendingFolderDeleteRow::SLATE_END_ARGS()
```

Границы Ctags · строки 116–122

```
120 Записывает в Item значение InItem
121 Вызывает SMultiColumnTableRow<TSharedPtr<FString>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1123649"></a>

## SPendingFolderDeleteRow::GenerateWidgetForColumn

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 124 · function

```
TSharedRef<SWidget> SPendingFolderDeleteRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 124–149

```
126 Если (!Item)
128   Возвращает SNullWidget::NullWidget
131 Если (InColumnName == DeleteAssetsView::ColumnID_Folder)
133   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(3, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromString(FPaths::GetBaseFilename(*Item))) ]
142 Иначе
142   Если (InColumnName == DeleteAssetsView::ColumnID_Path)
144     Возвращает SNew(STextBlock) .Text(FText::FromString(*Item))
148 Возвращает SNullWidget::NullWidget
```

<a id="sym-1123650"></a>

## SDeleteAssetsDialog::~SDeleteAssetsDialog

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 158 · function

```
SDeleteAssetsDialog::~SDeleteAssetsDialog()
```

AST · строки 158–161

```
160 Вызывает DeleteModel->OnStateChanged().RemoveAll( this )
```

<a id="sym-1123651"></a>

## SDeleteAssetsDialog::Construct

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 163 · function

```
void SDeleteAssetsDialog::Construct(const FArguments & InArgs,TSharedRef<FAssetDeleteModel> InDeleteModel)
```

AST · строки 163–203

```
166 Записывает в bIsActiveTimerRegistered значение true
167 Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SDeleteAssetsDialog::TickDeleteModel ) )
170 Записывает в DeleteModel значение InDeleteModel
173 Вызывает FoldersToDelete.Reset(InArgs._FoldersToDelete.Num())
174 Перебор — for (const FString& Folder : InArgs._FoldersToDelete)
176   Вызывает FoldersToDelete.Add(MakeShared<FString>(Folder))
180 Записывает в ParentWindow значение InArgs._ParentWindow
182 Записывает в OnDialogClosed значение InArgs._OnDialogClosed
184 Записывает в ReferencerCommands значение TSharedPtr< FUICommandList >(new FUICommandList)
186 Вызывает ReferencerCommands->MapAction(FGenericCommands::Get().Delete, FUIAction( FExecuteAction::CreateSP( this, &SDeleteAssetsDialog::ExecuteDeleteReferencers ), FCanExecuteAction::CreateSP( this, &SDeleteAssetsDialog::CanExecuteDeleteReferencers ) ) )
192 Операция — ChildSlot [ SAssignNew(RootContainer, SBorder) .BorderImage( FAppStyle::GetBrush( "AssetDeleteDialog.Background" ) ) .Padding(10.0f) ]
199 Вызывает DeleteModel->OnStateChanged().AddRaw(this, &SDeleteAssetsDialog::HandleDeleteModelStateChanged)
202 Вызывает HandleDeleteModelStateChanged(DeleteModel->GetState())
```

<a id="sym-1123652"></a>

## SDeleteAssetsDialog::BuildProgressDialog

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 205 · function

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildProgressDialog()
```

AST · строки 205–232

```
207 Возвращает SNew( SVerticalBox ) // Show Progress Text + SVerticalBox::Slot() .VAlign(VAlign_Center) .FillHeight( 1.0f ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .Padding( 5.0f, 0 ) [ SNew( STextBlock ) .Text( this, &SDeleteAssetsDialog::ScanningText ) ] // Show Progress + SVerticalBox::Slot() .AutoHeight() .Padding( 5.0f, 10.0f ) [ SNew( SProgressBar ) .Percent( this, &SDeleteAssetsDialog::ScanningProgressFraction ) ] ]
```

<a id="sym-1123653"></a>

## SDeleteAssetsDialog::BuildDeleteDialog

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 234 · function

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildDeleteDialog()
```

AST · строки 234–535

```
236 Объявляет — const auto* LoadingSavingSettings = GetDefault<UEditorLoadingSavingSettings>();
238 Объявляет — FFormatNamedArguments Args;
239 Вызывает Args.Add( TEXT( "OnDiskReferences" ), FText::AsNumber( DeleteModel->GetAssetReferences().Num() ) )
241 Объявляет — const bool bShowFolderList = !FoldersToDelete.IsEmpty();
242 Объявляет — const bool bShowAssetList = !DeleteModel->GetPendingDeletedAssets()->IsEmpty();
244 Возвращает SNew( SVerticalBox ) // The folders to be deleted + SVerticalBox::Slot() .FillHeight( bShowFolderList ? 0.4f : 0.f ) .Padding( 5.0f ) [ SNew( SBorder ) .Visibility(bShowFolderList ? EVisibility::Visible : EVisibility::Collapsed) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) .Padding( FMargin(0, 0, 0, 3) ) [ SNew( SVerticalBox ) // Attempting delete text + SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "DetailsView.CategoryTop" ) ) .BorderBackgroundColor( FLinearColor( .6f, .6f, .6f, 1.0f ) ) .Padding(3.0f) [ SNew( STextBlock ) .Text( LOCTEXT( "AttemptingFolderDelete", "Pending Deleted Folders" ) ) .Font( FAppStyle::GetFontStyle( "BoldFont" ) ) .ShadowOffset( FVector2D( 1.0f, 1.0f ) ) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew( FoldersToDeleteList, SListView< TSharedPtr<FString> > ) .ListItemsSource( &FoldersToDelete ) .OnGenerateRow( this, &SDeleteAssetsDialog::HandleGenerateFolderRow ) .HeaderRow( SNew( SHeaderRow ) + SHeaderRow::Column( DeleteAssetsView::ColumnID_Folder ) .DefaultLabel( LOCTEXT( "Column_FolderName", "Folder" ) ) .HAlignHeader( EHorizontalAlignment::HAlign_Left ) .FillWidth(0.25f) + SHeaderRow::Column( DeleteAssetsView::ColumnID_Path ) .DefaultLabel( LOCTEXT( "Column_FolderPath", "Path" ) ) .HAlignHeader( EHorizontalAlignment::HAlign_Left ) .FillWidth( 0.75f ) ) ] ] ] // The assets to be deleted + SVerticalBox::Slot() .FillHeight( bShowAssetList ? 0.6f : 0.f ) .Padding( 5.0f ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) .Padding( FMargin(0, 0, 0, 3) ) [ SNew( SVerticalBox ) .Visibility(bShowAssetList ? EVisibility::Visible : EVisibility::Collapsed) // Attempting delete text + SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "DetailsView.CategoryTop" ) ) .BorderBackgroundColor( FLinearColor( .6f, .6f, .6f, 1.0f ) ) .Padding(3.0f) [ SNew( STextBlock ) .Text( LOCTEXT( "AttemptingDelete", "Pending Deleted Assets" ) ) .Font( FAppStyle::GetFontStyle( "BoldFont" ) ) .ShadowOffset( FVector2D( 1.0f, 1.0f ) ) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew( ObjectsToDeleteList, SListView< TSharedPtr<FPendingDelete> > ) .ListItemsSource( DeleteModel->GetPendingDeletedAssets() ) .OnGenerateRow( this, &SDeleteAssetsDialog::HandleGenerateAssetRow ) .HeaderRow( SNew( SHeaderRow ) + SHeaderRow::Column( DeleteAssetsView::ColumnID_Asset ) .DefaultLabel( LOCTEXT( "Column_AssetName", "Asset" ) ) .HAlignHeader( EHorizontalAlignment::HAlign_Left ) .FillWidth(0.5f) + SHeaderRow::Column( DeleteAssetsView::ColumnID_AssetClass ) .DefaultLabel( LOCTEXT( "Column_AssetClass", "Class" ) ) .HAlignHeader( EHorizontalAlignment::HAlign_Left ) .FillWidth( 0.25f ) + SHeaderRow::Column( DeleteAssetsView::ColumnID_DiskReferences ) .DefaultLabel( LOCTEXT( "Column_DiskReferences", "Asset Referencers" ) ) .HAlignHeader( EHorizontalAlignment::HAlign_Left ) .FillWidth( 0.25f ) + SHeaderRow::Column( DeleteAssetsView::ColumnID_MemoryReferences ) .DefaultLabel( LOCTEXT( "Column_MemoryReferences", "Memory References" ) ) .HAlignHeader( EHorizontalAlignment::HAlign_Left ) .FillWidth( 0.25f ) ) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding( 5.0f ) [ SNew( SBorder ) .BorderBackgroundColor( FLinearColor::Red ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) .Visibility( this, &SDeleteAssetsDialog::GetReferencesVisiblity ) .Padding(5.0f) [ SNew( STextBlock ) .Text( LOCTEXT( "References", "Some of the assets being deleted are still referenced in memory." ) ) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding( 5.0f ) [ SNew( SBorder ) .BorderBackgroundColor( FLinearColor::Yellow ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) .Visibility( this, &SDeleteAssetsDialog::GetUndoVisiblity ) .Padding( 5.0f ) [ SNew( STextBlock ) .Text( LOCTEXT( "DeleteUndo", "There are references in the undo history, so the undo history will be cleared." ) ) ] ] + SVerticalBox::Slot() .FillHeight( 0.5f ) .Padding( 5.0f ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) .Padding( FMargin( 0, 0, 0, 3 ) ) .Visibility( this, &SDeleteAssetsDialog::GetAssetReferencesVisiblity) [ SNew( SVerticalBox ) // Pending Deletes + SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "DetailsView.CategoryTop" ) ) .BorderBackgroundColor( FLinearColor( .6f, .6f, .6f, 1.0f ) ) .Padding( 3.0f ) [ SNew( STextBlock ) .Text( LOCTEXT( "AssetsReferencingPendingDeletedAssets", "Assets Referencing the Pending Deleted Assets" ) ) .Font( FAppStyle::GetFontStyle( "BoldFont" ) ) .ShadowOffset( FVector2D( 1.0f, 1.0f ) ) ] ] // The Assets Still Using The To-Be-Deleted Assets + SVerticalBox::Slot() .FillHeight( 1.0f ) [ SDeleteAssetsDialog::MakeAssetViewForReferencerAssets() ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding( 5.0f ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) .Padding( 0.0f ) [ SNew( SVerticalBox ) // How do you want to handle this? + SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "DetailsView.CategoryTop" ) ) .BorderBackgroundColor( FLinearColor( .6f, .6f, .6f, 1.0f ) ) .Padding( 3.0f ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .FillWidth( 1.0f ) .HAlign( HAlign_Center ) [ SNew( STextBlock ) .Text( this, &SDeleteAssetsDialog::GetHandleText ) .Font( FAppStyle::GetFontStyle( "BoldFont" ) ) .ShadowOffset( FVector2D( 1.0f, 1.0f ) ) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(6,4) [ SAssignNew(DeleteSourceFilesCheckbox, SCheckBox) .Visibility(this, &SDeleteAssetsDialog::GetDeleteSourceFilesVisibility) .IsChecked(LoadingSavingSettings->bDeleteSourceFilesWithAssets ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) [ SNew(STextBlock) .Text(LOCTEXT("DeleteSourceFiles", "Also delete related source content files")) .ToolTip( SNew(SToolTip) .Text(this, &SDeleteAssetsDialog::GetDeleteSourceContentTooltip) ) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0,4) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .FillWidth( 1.0f ) .Padding( 6, 0 ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "NoBorder" ) ) .Visibility( this, &SDeleteAssetsDialog::GetReplaceReferencesVisibility ) [ ( DeleteModel->CanReplaceReferences() ? BuildReplaceReferencesWidget() : BuildCantUseReplaceReferencesWidget() ) ] ] + SHorizontalBox::Slot() .FillWidth( 1.0f ) .Padding( 6, 0 ) [ SAssignNew( ForceDeleteButton, SBorder ) .BorderImage( FAppStyle::GetBrush( "NoBorder" ) ) .Visibility( this, &SDeleteAssetsDialog::GetForceDeleteVisibility ) [ BuildForceDeleteWidget() ] ] + SHorizontalBox::Slot() .FillWidth( 1.0f ) .Padding( 6, 0 ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "NoBorder" ) ) .Visibility( this, &SDeleteAssetsDialog::GetDeleteVisibility ) [ SAssignNew(DeleteButton, SButton ) .HAlign( HAlign_Center ) .Text( LOCTEXT( "Delete", "Delete" ) ) .ToolTipText( LOCTEXT( "DeleteTooltipText", "Perform the delete" ) ) .ButtonStyle(FAppStyle::Get(), "FlatButton.Danger") .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .OnClicked(this, &SDeleteAssetsDialog::Delete) ] ] + SHorizontalBox::Slot() .FillWidth( 1.0f ) .Padding( 6, 0 ) [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "NoBorder" ) ) .VAlign( EVerticalAlignment::VAlign_Bottom ) [ SNew( SButton ) .HAlign( HAlign_Center ) .Text( LOCTEXT( "Cancel", "Cancel" ) ) .ToolTipText( LOCTEXT( "CancelDeleteTooltipText", "Cancel the delete" ) ) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .OnClicked( this, &SDeleteAssetsDialog::Cancel ) ] ] ] ] ]
```

<a id="sym-1123654"></a>

## SDeleteAssetsDialog::GetHandleText

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 537 · function

```
FText SDeleteAssetsDialog::GetHandleText() const
```

AST · строки 537–547

```
539 Если ( CanDelete() )
541   Возвращает LOCTEXT( "AreYouSure", "Are you sure you want to delete these items?" )
543 Иначе
545   Возвращает LOCTEXT( "HandleIt", "How do you want to handle this?" )
```

<a id="sym-1123655"></a>

## SDeleteAssetsDialog::GetDeleteSourceContentTooltip

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 549 · function

```
FText SDeleteAssetsDialog::GetDeleteSourceContentTooltip() const
```

AST · строки 549–592

```
551 Объявляет — FString AllFiles;
553 Объявляет — static const int32 MaxNumPathsToShow = 25;
554 Объявляет — const auto& AllFileCounts = DeleteModel->GetPendingDeletedSourceFileCounts();
555 Объявляет — int32 TotalCount = 0, NumPrinted = 0;
556 Перебор — for (const auto& PathAndAssetCount : AllFileCounts)
559   Если (PathAndAssetCount.Value == 0)
561     Операция — ++TotalCount
563     Если (TotalCount <= MaxNumPathsToShow)
565       Если (NumPrinted != 0)
567         Обновляет AllFiles операцией += с TEXT("\n")
570       Обновляет AllFiles операцией += с PathAndAssetCount.Key
571       Операция — ++NumPrinted
576 Объявляет — FText RootText;
578 Объявляет — FFormatOrderedArguments Args;
579 Вызывает Args.Add(FText::FromString(AllFiles))
581 Если (NumPrinted < TotalCount)
583   Вызывает Args.Add(FText::AsNumber(TotalCount - NumPrinted))
584   Записывает в RootText значение LOCTEXT("DeleteSourceFilesAndMore_Tooltip", "When checked, the following source content files will also be deleted along with the assets:\n\n{0}\n... and {1} more.")
586 Иначе
588   Записывает в RootText значение LOCTEXT("DeleteSourceFiles_Tooltip", "When checked, the following source content files will also be deleted along with the assets:\n\n{0}")
591 Возвращает FText::Format(RootText, Args)
```

<a id="sym-1123656"></a>

## SDeleteAssetsDialog::GetAssetReferencesVisiblity

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 594 · function

```
EVisibility SDeleteAssetsDialog::GetAssetReferencesVisiblity() const
```

AST · строки 594–597

```
596 Возвращает DeleteModel->GetAssetReferences().Num() == 0 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1123657"></a>

## SDeleteAssetsDialog::BuildCantUseReplaceReferencesWidget

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 599 · function

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildCantUseReplaceReferencesWidget()
```

AST · строки 599–604

```
601 Возвращает SNew( STextBlock ) .AutoWrapText( true ) .Text( LOCTEXT( "ReplaceReferencesNotAvailabeText", "Not all objects are compatible, so Replace References is unavailable." ) )
```

<a id="sym-1123658"></a>

## SDeleteAssetsDialog::BuildReplaceReferencesWidget

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 606 · function

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildReplaceReferencesWidget()
```

AST · строки 606–662

```
608 Возвращает SNew( SVerticalBox ) + SVerticalBox::Slot() .FillHeight( 1 ) .Padding( 0, 0, 0, 3 ) [ SNew( STextBlock ) .AutoWrapText( true ) //.Font( FAppStyle::GetFontStyle( "BoldFont" ) ) .Text( LOCTEXT( "ReplaceReferencesText", "Delete the assets and update referencers to point at an asset of your choosing." ) ) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew( ConsolidationPickerComboButton, SComboButton ) .HAlign( EHorizontalAlignment::HAlign_Fill ) .VAlign( EVerticalAlignment::VAlign_Center ) .ComboButtonStyle( FAppStyle::Get(), "ToolbarComboButton" ) .ForegroundColor( FLinearColor::White ) .ContentPadding(3.0f) .MenuPlacement( EMenuPlacement::MenuPlacement_BelowAnchor ) .OnGetMenuContent( this, &SDeleteAssetsDialog::MakeConsolidationAssetPicker ) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ CreateThumbnailWidget() ] + SHorizontalBox::Slot() .FillWidth( 1.0f ) .VAlign( VAlign_Center ) .Padding(5, 0) [ SNew( STextBlock ) .Text( this, &SDeleteAssetsDialog::GetConsolidateAssetName ) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SButton ) .HAlign( HAlign_Center ) .Text( LOCTEXT( "Replace References", "Replace References" ) ) .OnClicked( this, &SDeleteAssetsDialog::ReplaceReferences ) .ButtonStyle(FAppStyle::Get(), "FlatButton.Danger") .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") ]
```

<a id="sym-1123659"></a>

## SDeleteAssetsDialog::BuildForceDeleteWidget

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 664 · function

```
TSharedRef<SWidget> SDeleteAssetsDialog::BuildForceDeleteWidget()
```

AST · строки 664–689

```
666 Возвращает SNew( SVerticalBox ) + SVerticalBox::Slot() .FillHeight( 1.0f ) .Padding( 0, 0, 0, 3.0f ) [ SNew( STextBlock ) .AutoWrapText( true ) //.Font( FAppStyle::GetFontStyle( "BoldFont" ) ) .Text( LOCTEXT( "ForceDeleteText", "Delete the asset anyway, but referencers may not work correctly anymore.\n\nUse as a last resort." ) ) ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SButton ) .HAlign( HAlign_Center ) .Text( LOCTEXT( "ForceDelete", "Force Delete" ) ) .ToolTipText( LOCTEXT( "ForceDeleteTooltipText", "Force Delete will obliterate all references to this asset and is dangerous.\n\nUse as a last resort." ) ) .ButtonStyle(FAppStyle::Get(), "FlatButton.Danger") .TextStyle(FAppStyle::Get(), "FlatButton.DefaultTextStyle") .OnClicked(this, &SDeleteAssetsDialog::ForceDelete) ]
```

<a id="sym-1123660"></a>

## SDeleteAssetsDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 691 · function

```
FReply SDeleteAssetsDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 691–698

```
693 Если ( ReferencerCommands->ProcessCommandBindings(InKeyEvent) )
695   Возвращает FReply::Handled()
697 Возвращает FReply::Unhandled()
```

<a id="sym-1123661"></a>

## SDeleteAssetsDialog::OnCancelHotkeyPressed

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 700 · function

```
void SDeleteAssetsDialog::OnCancelHotkeyPressed()
```

Передаёт управление Cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 700–703

```
702 Вызывает Cancel()
```

<a id="sym-1123662"></a>

## SDeleteAssetsDialog::OnConfirmHotkeyPressed

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 705 · function

```
void SDeleteAssetsDialog::OnConfirmHotkeyPressed()
```

AST · строки 705–723

```
708 Если (DeleteModel->GetState() != FAssetDeleteModel::Finished)
710   Завершает вызов без значения
714 Если (CanForceDelete())
716   Вызывает ForceDelete()
719 Иначе
721   Вызывает Delete()
```

<a id="sym-1123663"></a>

## SDeleteAssetsDialog::GetWidgetToFocusOnActivate

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 725 · function

```
TSharedPtr<SWidget> SDeleteAssetsDialog::GetWidgetToFocusOnActivate()
```

AST · строки 725–728

```
727 Возвращает CanForceDelete() ? ForceDeleteButton : DeleteButton
```

<a id="sym-1123664"></a>

## SDeleteAssetsDialog::TickDeleteModel

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 730 · function

```
EActiveTimerReturnType SDeleteAssetsDialog::TickDeleteModel(double InCurrentTime,float InDeltaTime)
```

AST · строки 730–741

```
732 Вызывает DeleteModel->Tick( InDeltaTime )
734 Если ( DeleteModel->GetState() == FAssetDeleteModel::EState::Finished )
736   Записывает в bIsActiveTimerRegistered значение false
737   Возвращает EActiveTimerReturnType::Stop
740 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1123665"></a>

## SDeleteAssetsDialog::HandleDeleteModelStateChanged

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 743 · function

```
void SDeleteAssetsDialog::HandleDeleteModelStateChanged(FAssetDeleteModel::EState NewState)
```

AST · строки 743–758

```
745 Выбор ветви — switch ( NewState )
747   Ветка FAssetDeleteModel::StartScanning
748     Вызывает RootContainer->SetContent( BuildProgressDialog() )
749     Выходит из ближайшего цикла или switch — break;
750   Ветка FAssetDeleteModel::Finished
751     Вызывает RootContainer->SetContent( BuildDeleteDialog() )
752     Выходит из ближайшего цикла или switch — break;
753   Ветка FAssetDeleteModel::Scanning
754   Ветка FAssetDeleteModel::UpdateActions
755   Ветка FAssetDeleteModel::Waiting
756     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1123666"></a>

## SDeleteAssetsDialog::ScanningText

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 760 · function

```
FText SDeleteAssetsDialog::ScanningText() const
```

Возвращает результат DeleteModel->GetProgressText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает DeleteModel->GetProgressText()
```

<a id="sym-1123667"></a>

## SDeleteAssetsDialog::ScanningProgressFraction

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 765 · function

```
TOptional<float> SDeleteAssetsDialog::ScanningProgressFraction() const
```

Возвращает результат DeleteModel->GetProgress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–768

```
767 Возвращает DeleteModel->GetProgress()
```

<a id="sym-1123668"></a>

## SDeleteAssetsDialog::CreateThumbnailWidget

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 770 · function

```
TSharedRef<SWidget> SDeleteAssetsDialog::CreateThumbnailWidget()
```

AST · строки 770–780

```
772 Записывает в ConsolidationAssetThumbnail значение MakeShareable( new FAssetThumbnail( NULL, 40, 40, UThumbnailManager::Get().GetSharedThumbnailPool()) )
774 Возвращает SNew( SBox ) .WidthOverride( 40.0f ) .HeightOverride( 40.0f ) [ ConsolidationAssetThumbnail->MakeThumbnailWidget() ]
```

<a id="sym-1123669"></a>

## SDeleteAssetsDialog::GetReferencesVisiblity

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 782 · function

```
EVisibility SDeleteAssetsDialog::GetReferencesVisiblity() const
```

AST · строки 782–785

```
784 Возвращает DeleteModel->IsAnythingReferencedInMemoryByNonUndo() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1123670"></a>

## SDeleteAssetsDialog::GetUndoVisiblity

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 787 · function

```
EVisibility SDeleteAssetsDialog::GetUndoVisiblity() const
```

AST · строки 787–790

```
789 Возвращает DeleteModel->IsAnythingReferencedInMemoryByUndo() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1123671"></a>

## SDeleteAssetsDialog::HandleGenerateAssetRow

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 792 · function

```
TSharedRef<ITableRow> SDeleteAssetsDialog::HandleGenerateAssetRow(TSharedPtr<FPendingDelete> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 792–796

```
794 Возвращает SNew(SPendingDeleteRow, OwnerTable, InItem) .Visibility(InItem->IsInternal() ? EVisibility::Collapsed : EVisibility::Visible)
```

<a id="sym-1123672"></a>

## SDeleteAssetsDialog::HandleGenerateFolderRow

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 798 · function

```
TSharedRef<ITableRow> SDeleteAssetsDialog::HandleGenerateFolderRow(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

Возвращает результат SNew с аргументами SPendingFolderDeleteRow, InOwnerTable, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает SNew(SPendingFolderDeleteRow, InOwnerTable, InItem)
```

<a id="sym-1123673"></a>

## SDeleteAssetsDialog::DeleteRelevantSourceContent

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 803 · function

```
void SDeleteAssetsDialog::DeleteRelevantSourceContent()
```

AST · строки 803–818

```
805 Если (DeleteModel->HasAnySourceContentFilesToDelete())
807   Объявляет — auto* Settings = GetMutableDefault<UEditorLoadingSavingSettings>();
808   Если (DeleteSourceFilesCheckbox->GetCheckedState() == ECheckBoxState::Checked)
810     Записывает в Settings->bDeleteSourceFilesWithAssets значение true
811     Вызывает DeleteModel->DeleteSourceContentFiles()
813   Иначе
815     Записывает в Settings->bDeleteSourceFilesWithAssets значение false
```

<a id="sym-1123674"></a>

## SDeleteAssetsDialog::Delete

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 820 · function

```
FReply SDeleteAssetsDialog::Delete()
```

AST · строки 820–838

```
822 Вызывает OnDialogClosed.ExecuteIfBound(EResult::Delete)
824 Если (TSharedPtr<SWindow> OwningWindow = ParentWindow.Pin())
826   Вызывает OwningWindow->RequestDestroyWindow()
829 Если (DeleteModel->IsAnythingReferencedInMemoryByUndo())
831   Вызывает GEditor->Trans->Reset(LOCTEXT("DeleteSelectedItem", "Delete Selected Item"))
834 Вызывает DeleteRelevantSourceContent()
835 Вызывает DeleteModel->DoDelete()
837 Возвращает FReply::Handled()
```

<a id="sym-1123675"></a>

## SDeleteAssetsDialog::Cancel

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 840 · function

```
FReply SDeleteAssetsDialog::Cancel()
```

AST · строки 840–850

```
842 Вызывает OnDialogClosed.ExecuteIfBound(EResult::Cancel)
844 Если (TSharedPtr<SWindow> OwningWindow = ParentWindow.Pin())
846   Вызывает OwningWindow->RequestDestroyWindow()
849 Возвращает FReply::Handled()
```

<a id="sym-1123676"></a>

## SDeleteAssetsDialog::ForceDelete

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 852 · function

```
FReply SDeleteAssetsDialog::ForceDelete()
```

AST · строки 852–870

```
854 Вызывает OnDialogClosed.ExecuteIfBound(EResult::ForceDelete)
856 Если (TSharedPtr<SWindow> OwningWindow = ParentWindow.Pin())
858   Вызывает OwningWindow->RequestDestroyWindow()
861 Если ( DeleteModel->IsAnythingReferencedInMemoryByUndo() )
863   Вызывает GEditor->Trans->Reset( LOCTEXT("DeleteSelectedItem", "Delete Selected Item") )
866 Вызывает DeleteRelevantSourceContent()
867 Вызывает DeleteModel->DoForceDelete()
869 Возвращает FReply::Handled()
```

<a id="sym-1123677"></a>

## SDeleteAssetsDialog::GetConsolidateAssetName

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 872 · function

```
FText SDeleteAssetsDialog::GetConsolidateAssetName() const
```

AST · строки 872–882

```
874 Если ( !ConsolidationAsset.IsValid() )
876   Возвращает LOCTEXT( "None", "None" )
878 Иначе
880   Возвращает FText::FromName(ConsolidationAsset.AssetName)
```

<a id="sym-1123678"></a>

## SDeleteAssetsDialog::ReplaceReferences

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 884 · function

```
FReply SDeleteAssetsDialog::ReplaceReferences()
```

AST · строки 884–905

```
886 Если ( !ConsolidationAsset.IsValid() )
888   Возвращает FReply::Handled()
891 Объявляет — FText Message = FText::Format( LOCTEXT( "ReplaceMessage", "This will replace any reference to the pending deleted assets with {0}; and then delete them.\n\nAre you sure?" ), FText::FromName( ConsolidationAsset.AssetName ) );
892 Объявляет — FText Title = LOCTEXT( "ReplaceTitle", "Replace References?" );
894 Если ( EAppReturnType::Ok == FMessageDialog::Open( EAppMsgType::OkCancel, Message, Title ) )
896   Если (TSharedPtr<SWindow> OwningWindow = ParentWindow.Pin())
898     Вызывает OwningWindow->RequestDestroyWindow()
900   Вызывает DeleteRelevantSourceContent()
901   Вызывает DeleteModel->DoReplaceReferences( ConsolidationAsset )
904 Возвращает FReply::Handled()
```

<a id="sym-1123679"></a>

## SDeleteAssetsDialog::MakeAssetViewForReferencerAssets

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 907 · function

```
TSharedRef<SWidget> SDeleteAssetsDialog::MakeAssetViewForReferencerAssets()
```

AST · строки 907–930

```
909 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
911 Объявляет — FAssetPickerConfig AssetPickerConfig;
913 Записывает в AssetPickerConfig.bAllowDragging значение false
914 Записывает в AssetPickerConfig.bCanShowClasses значение false
915 Записывает в AssetPickerConfig.bAllowNullSelection значение false
916 Записывает в AssetPickerConfig.bShowBottomToolbar значение false
917 Записывает в AssetPickerConfig.bAutohideSearchBar значение true
919 Записывает в AssetPickerConfig.AssetShowWarningText значение TAttribute<FText>( this, &SDeleteAssetsDialog::GetReferencingAssetsEmptyText )
920 Записывает в AssetPickerConfig.AssetShowWarningTextJustification значение ETextJustify::Left
921 Записывает в AssetPickerConfig.AssetShowWarningTextSelectable значение true
923 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
924 Записывает в AssetPickerConfig.OnAssetsActivated значение FOnAssetsActivated::CreateSP(this, &SDeleteAssetsDialog::OnAssetsActivated)
925 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SDeleteAssetsDialog::OnShouldFilterAsset)
926 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP( this, &SDeleteAssetsDialog::OnGetAssetContextMenu )
927 Вызывает AssetPickerConfig.GetCurrentSelectionDelegates.Add( &GetSelectedReferencerAssets )
929 Возвращает ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig)
```

<a id="sym-1123680"></a>

## SDeleteAssetsDialog::MakeConsolidationAssetPicker

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 932 · function

```
TSharedRef<SWidget> SDeleteAssetsDialog::MakeConsolidationAssetPicker()
```

AST · строки 932–955

```
934 Объявляет — FAssetPickerConfig AssetPickerConfig;
936 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP( this, &SDeleteAssetsDialog::OnAssetSelectedFromConsolidationPicker )
937 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP( this, &SDeleteAssetsDialog::OnShouldConsolidationFilterAsset )
938 Записывает в AssetPickerConfig.bAllowNullSelection значение false
939 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
940 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
941 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
942 Записывает в AssetPickerConfig.bAllowDragging значение false
943 Записывает в AssetPickerConfig.bCanShowClasses значение false
944 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
945 Записывает в AssetPickerConfig.bAddFilterUI значение true
947 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>( TEXT( "ContentBrowser" ) );
949 Возвращает SNew( SBox ) .HeightOverride( 250.0f ) .WidthOverride( 300.0f ) [ ContentBrowserModule.Get().CreateAssetPicker( AssetPickerConfig ) ]
```

<a id="sym-1123681"></a>

## SDeleteAssetsDialog::GetReferencingAssetsEmptyText

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 957 · function

```
FText SDeleteAssetsDialog::GetReferencingAssetsEmptyText() const
```

AST · строки 957–994

```
959 Объявляет — FString DiskReferences = "There Are Some Non-Displayable References\n\n";
961 Объявляет — static FName NAME_ActorLabel(TEXT("ActorLabel"));
962 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
964 Перебор — for ( const FName& DiskReference : DeleteModel->GetAssetReferences() )
966   Объявляет — FString ReferenceToAppend;
968   Объявляет — FARFilter Filter;
969   Записывает в Filter.PackageNames значение { DiskReference }
971   Объявляет — TArray<FAssetData> Assets;
972   Если (AssetRegistry.GetAssets(Filter, Assets))
974     Перебор — for (const FAssetData& Asset : Assets)
976       Объявляет — FString ActorLabel;
977       Если (Asset.GetTagValue(NAME_ActorLabel, ActorLabel))
979         Записывает в ReferenceToAppend значение Asset.GetOptionalOuterPathName().ToString() + TEXT(".") + ActorLabel
980         Выходит из ближайшего цикла или switch — break;
985   Если (ReferenceToAppend.IsEmpty())
987     Записывает в ReferenceToAppend значение DiskReference.ToString()
990   Обновляет DiskReferences операцией += с ReferenceToAppend + TEXT("\n")
993 Возвращает FText::FromString( DiskReferences )
```

<a id="sym-1123682"></a>

## SDeleteAssetsDialog::OnAssetsActivated

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 997 · function

```
void SDeleteAssetsDialog::OnAssetsActivated(const TArray<FAssetData> & ActivatedAssets,EAssetTypeActivationMethod::Type ActivationMethod)
```

AST · строки 997–1045

```
1000 Если ( ActivationMethod == EAssetTypeActivationMethod::DoubleClicked || ActivationMethod == EAssetTypeActivationMethod::Opened )
1002   Если (TSharedPtr<SWindow> OwningWindow = ParentWindow.Pin())
1004     Вызывает OwningWindow->RequestDestroyWindow()
1007   Перебор — for(const FAssetData& ActivatedAsset : ActivatedAssets)
1009     Объявляет — FString MapFilePath;
1010     Если (FEditorFileUtils::IsMapPackageAsset(ActivatedAsset.GetObjectPathString(), MapFilePath))
1012       Если ( ActivatedAsset.IsAssetLoaded() )
1014         Вызывает DeleteModel->GoToNextReferenceInLevel()
1016       Иначе
1018         Если ( !GIsDemoMode )
1021           Объявляет — bool bPromptUserToSave = true;
1022           Объявляет — bool bSaveMapPackages = true;
1023           Объявляет — bool bSaveContentPackages = true;
1024           Если ( FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages) == false )
1027             Завершает вызов без значения
1031         Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::LEVEL, FPaths::GetPath(MapFilePath))
1032         Вызывает FEditorFileUtils::LoadMap(MapFilePath, false, true)
1037     Иначе
1039       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ActivatedAsset.GetAsset())
```

<a id="sym-1123683"></a>

## SDeleteAssetsDialog::GetReplaceReferencesVisibility

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1047 · function

```
EVisibility SDeleteAssetsDialog::GetReplaceReferencesVisibility() const
```

AST · строки 1047–1056

```
1050 Если ( DeleteModel->GetAssetReferences().Num() == 0 )
1052   Возвращает EVisibility::Collapsed
1055 Возвращает EVisibility::Visible
```

<a id="sym-1123684"></a>

## SDeleteAssetsDialog::GetForceDeleteVisibility

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1058 · function

```
EVisibility SDeleteAssetsDialog::GetForceDeleteVisibility() const
```

AST · строки 1058–1061

```
1060 Возвращает CanForceDelete() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1123685"></a>

## SDeleteAssetsDialog::GetDeleteVisibility

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1063 · function

```
EVisibility SDeleteAssetsDialog::GetDeleteVisibility() const
```

AST · строки 1063–1066

```
1065 Возвращает CanDelete() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1123686"></a>

## SDeleteAssetsDialog::GetDeleteSourceFilesVisibility

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1068 · function

```
EVisibility SDeleteAssetsDialog::GetDeleteSourceFilesVisibility() const
```

AST · строки 1068–1071

```
1070 Возвращает DeleteModel->HasAnySourceContentFilesToDelete() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1123687"></a>

## SDeleteAssetsDialog::CanReplaceReferences

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1073 · function

```
bool SDeleteAssetsDialog::CanReplaceReferences() const
```

Возвращает результат DeleteModel->CanReplaceReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1073–1076

```
1075 Возвращает DeleteModel->CanReplaceReferences()
```

<a id="sym-1123688"></a>

## SDeleteAssetsDialog::CanForceDelete

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1078 · function

```
bool SDeleteAssetsDialog::CanForceDelete() const
```

Возвращает результат DeleteModel->CanForceDelete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1078–1081

```
1080 Возвращает DeleteModel->CanForceDelete()
```

<a id="sym-1123689"></a>

## SDeleteAssetsDialog::CanDelete

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1083 · function

```
bool SDeleteAssetsDialog::CanDelete() const
```

Возвращает результат DeleteModel->CanDelete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1083–1086

```
1085 Возвращает DeleteModel->CanDelete()
```

<a id="sym-1123690"></a>

## SDeleteAssetsDialog::OnShouldConsolidationFilterAsset

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1088 · function

```
bool SDeleteAssetsDialog::OnShouldConsolidationFilterAsset(const FAssetData & InAssetData) const
```

Возвращает результат DeleteModel->CanReplaceReferencesWith с аргументами  InAssetData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1091

```
1090 Возвращает DeleteModel->CanReplaceReferencesWith( InAssetData )
```

<a id="sym-1123691"></a>

## SDeleteAssetsDialog::OnGetAssetContextMenu

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1093 · function

```
TSharedPtr<SWidget> SDeleteAssetsDialog::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 1093–1121

```
1109 Объявляет — FMenuBuilder MenuBuilder(true, ReferencerCommands);
1111 Вызывает MenuBuilder.BeginSection("AssetOptions", LOCTEXT("AssetOptionsText", "Asset Options"))
1113 Вызывает MenuBuilder.AddMenuEntry( FGenericCommands::Get().Delete, NAME_None, LOCTEXT( "AddPendingDelete", "Add to Pending Deletes" ), LOCTEXT( "AddPendingDeleteTooltip", "Adds the selected assets to the list of pending deleted assets." ) )
1118 Вызывает MenuBuilder.EndSection()
1120 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1123692"></a>

## SDeleteAssetsDialog::CanExecuteDeleteReferencers

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1123 · function

```
bool SDeleteAssetsDialog::CanExecuteDeleteReferencers() const
```

AST · строки 1123–1127

```
1125 Объявляет — TArray<FAssetData> SelectedAssets = GetSelectedReferencerAssets.Execute();
1126 Возвращает SelectedAssets.Num() > 0
```

<a id="sym-1123693"></a>

## SDeleteAssetsDialog::ExecuteDeleteReferencers

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1129 · function

```
void SDeleteAssetsDialog::ExecuteDeleteReferencers()
```

AST · строки 1129–1146

```
1131 Объявляет — TArray<FAssetData> SelectedAssets = GetSelectedReferencerAssets.Execute();
1133 Перебор — for ( const FAssetData& SelectedAsset : SelectedAssets )
1135   Объявляет — UObject* ObjectToDelete = SelectedAsset.GetAsset();
1136   Если (ObjectToDelete)
1138     Вызывает DeleteModel->AddObjectToDelete(ObjectToDelete)
1140   Если ( !bIsActiveTimerRegistered )
1142     Записывает в bIsActiveTimerRegistered значение true
1143     Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SDeleteAssetsDialog::TickDeleteModel ) )
```

<a id="sym-1123694"></a>

## SDeleteAssetsDialog::OnShouldFilterAsset

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1148 · function

```
bool SDeleteAssetsDialog::OnShouldFilterAsset(const FAssetData & InAssetData) const
```

AST · строки 1148–1163

```
1151 Если ( InAssetData.IsRedirector() && !InAssetData.IsUAsset() )
1153   Возвращает true
1157 Если ( DeleteModel->GetAssetReferences().Contains( InAssetData.PackageName ) )
1159   Возвращает false
1162 Возвращает true
```

<a id="sym-1123695"></a>

## SDeleteAssetsDialog::OnAssetSelectedFromConsolidationPicker

Source/Editor/UnrealEd/Private/Dialogs/SDeleteAssetsDialog.cpp, строка 1165 · function

```
void SDeleteAssetsDialog::OnAssetSelectedFromConsolidationPicker(const FAssetData & AssetData)
```

AST · строки 1165–1172

```
1167 Вызывает ConsolidationAssetThumbnail->SetAsset( AssetData )
1168 Вызывает ConsolidationAssetThumbnail->RefreshThumbnail()
1170 Записывает в ConsolidationAsset значение AssetData
1171 Вызывает ConsolidationPickerComboButton->SetIsOpen( false )
```

<a id="sym-1123696"></a>

## SOutputLogDialog::Open

Source/Editor/UnrealEd/Private/Dialogs/SOutputLogDialog.cpp, строка 19 · function

```
void SOutputLogDialog::Open(const FText & InTitle,const FText & InHeader,const FText & InLog,const FText & InFooter)
```

AST · строки 19–24

```
21 Объявляет — TArray<FText> Buttons;
22 Вызывает Buttons.Add(NSLOCTEXT("SOutputLogDialog", "Ok", "Ok"))
23 Вызывает Open(InTitle, InHeader, InLog, InFooter, Buttons)
```

<a id="sym-1123697"></a>

## SOutputLogDialog::Open

Source/Editor/UnrealEd/Private/Dialogs/SOutputLogDialog.cpp, строка 26 · function

```
int32 SOutputLogDialog::Open(const FText & InTitle,const FText & InHeader,const FText & InLog,const FText & InFooter,const TArray<FText> & InButtons)
```

AST · строки 26–47

```
28 Объявляет — TSharedRef<SWindow> ModalWindow = SNew(SWindow) .Title( InTitle ) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false) .SupportsMaximize(false);
35 Объявляет — TSharedRef<SOutputLogDialog> MessageBox = SNew(SOutputLogDialog) .ParentWindow(ModalWindow) .Header( InHeader ) .Log( InLog ) .Footer( InFooter ) .Buttons( InButtons );
42 Вызывает ModalWindow->SetContent( MessageBox )
44 Вызывает GEditor->EditorAddModalWindow(ModalWindow)
46 Возвращает MessageBox->Response
```

<a id="sym-1123698"></a>

## SOutputLogDialog::Construct

Source/Editor/UnrealEd/Private/Dialogs/SOutputLogDialog.cpp, строка 50 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SOutputLogDialog::Construct(const FArguments & InArgs)
```

AST · строки 50–163

```
52 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
53 Вызывает ParentWindow->SetWidgetToFocusOnActivate(SharedThis(this))
55 Объявляет — FSlateFontInfo MessageFont( FAppStyle::GetFontStyle("StandardDialog.LargeFont"));
56 Записывает в Header значение InArgs._Header.Get()
57 Записывает в Log значение InArgs._Log.Get()
58 Записывает в Footer значение InArgs._Footer.Get()
59 Записывает в Buttons значение InArgs._Buttons.Get()
61 Объявляет — const float DPIFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(ParentWindow->GetPositionInScreen().X, ParentWindow->GetPositionInScreen().Y);
62 Записывает в MaxWidth значение FSlateApplication::Get().GetPreferredWorkArea().GetSize().X * 0.8f / DPIFactor
64 Объявляет — TSharedPtr<SUniformGridPanel> ButtonBox;
66 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() .Padding(12.0f) [ SNew(STextBlock) .Text(Header) .Visibility(Header.IsEmptyOrWhitespace()? EVisibility::Hidden : EVisibility::Visible) .Font(MessageFont) .WrapTextAt(MaxWidth - 50.0f) ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) .MaxHeight(550) .Padding(12.0f, 0.0f, 12.0f, 12.0f) [ SNew(SMultiLineEditableTextBox) .Style(FAppStyle::Get(), "Log.TextBox") .ForegroundColor(FLinearColor::Gray) .Text(FText::TrimTrailing(Log)) .IsReadOnly(true) .AlwaysShowScrollbars(true) ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() .Padding(12.0f, 0.0f, 12.0f, Footer.IsEmptyOrWhitespace()? 0.0f : 12.0f) [ SNew(STextBlock) .Text(Footer) .Visibility(Footer.IsEmptyOrWhitespace()? EVisibility::Hidden : EVisibility::Visible) .Font(MessageFont) .WrapTextAt(MaxWidth - 50.0f) ] +SVerticalBox::Slot() .AutoHeight() .Padding(12.0f, 0.0f, 12.0f, 12.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SOutputLogDialog::HandleCopyMessageButtonClicked) .ToolTipText(NSLOCTEXT("SOutputLogDialog", "CopyMessageTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.f) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0.0f) [ SAssignNew( ButtonBox, SUniformGridPanel ) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) ] ] ] ]
152 Цикл — for(int32 Idx = 0; Idx < Buttons.Num(); Idx++)
154   Операция — ButtonBox->AddSlot(Idx, 0) [ SNew( SButton ) .Text( Buttons[Idx] ) .OnClicked( this, &SOutputLogDialog::HandleButtonClicked, Idx ) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .HAlign(HAlign_Center) ]
```

<a id="sym-1123699"></a>

## SOutputLogDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Dialogs/SOutputLogDialog.cpp, строка 166 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply SOutputLogDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 166–177

```
168 Если (InKeyEvent.GetKey() == EKeys::C && InKeyEvent.IsControlDown())
170   Вызывает CopyMessageToClipboard()
171   Возвращает FReply::Handled()
173 Иначе
175   Возвращает FReply::Unhandled()
```

<a id="sym-1123700"></a>

## SOutputLogDialog::SupportsKeyboardFocus

Source/Editor/UnrealEd/Private/Dialogs/SOutputLogDialog.cpp, строка 179 · function

```
bool SOutputLogDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–182

```
181 Возвращает true
```

<a id="sym-1123701"></a>

## SOutputLogDialog::ComputeDesiredSize

Source/Editor/UnrealEd/Private/Dialogs/SOutputLogDialog.cpp, строка 184 · function

```
FVector2D SOutputLogDialog::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 184–189

```
186 Объявляет — FVector2D OutputLogDesiredSize = SCompoundWidget::ComputeDesiredSize(LayoutScaleMultiplier);
187 Записывает в OutputLogDesiredSize.X значение FMath::Min(OutputLogDesiredSize.X, MaxWidth)
188 Возвращает OutputLogDesiredSize
```

<a id="sym-1123702"></a>

## SOutputLogDialog::CopyMessageToClipboard

Source/Editor/UnrealEd/Private/Dialogs/SOutputLogDialog.cpp, строка 191 · function

```
void SOutputLogDialog::CopyMessageToClipboard()
```

AST с фрагментами · строки 191–195

```
193 Объявляет — FString FullMessage = FString::Printf(TEXT("%s") LINE_TERMINATOR LINE_TERMINATOR TEXT("%s") LINE_TERMINATOR LINE_TERMINATOR TEXT("%s"), *Header.ToString(), *Log.ToString(), *Footer.ToString()).TrimStart();
194 Вызывает FPlatformApplicationMisc::ClipboardCopy( *FullMessage )
```

<a id="sym-1123703"></a>

## SOutputLogDialog::HandleButtonClicked

Source/Editor/UnrealEd/Private/Dialogs/SOutputLogDialog.cpp, строка 197 · function

```
FReply SOutputLogDialog::HandleButtonClicked(int32 InResponse)
```

AST · строки 197–202

```
199 Записывает в Response значение InResponse
200 Вызывает ParentWindow->RequestDestroyWindow()
201 Возвращает FReply::Handled()
```

<a id="sym-1123704"></a>

## SOutputLogDialog::HandleCopyMessageButtonClicked

Source/Editor/UnrealEd/Private/Dialogs/SOutputLogDialog.cpp, строка 204 · function

```
FReply SOutputLogDialog::HandleCopyMessageButtonClicked()
```

AST · строки 204–208

```
206 Вызывает CopyMessageToClipboard()
207 Возвращает FReply::Handled()
```

<a id="sym-1123705"></a>

## SPendingPrivateAssetRow::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 34 · function

```
SPendingPrivateAssetRow::SLATE_BEGIN_ARGS(SPendingPrivateAssetRow)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1123706"></a>

## SPendingPrivateAssetRow::SLATE_END_ARGS

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 35 · function

```
SPendingPrivateAssetRow::SLATE_END_ARGS()
```

Границы Ctags · строки 35–42

```
39 Записывает в Item значение InItem
41 Вызывает SMultiColumnTableRow<TSharedPtr<FPendingPrivateAsset>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-1123707"></a>

## SPendingPrivateAssetRow::GenerateWidgetForColumn

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 44 · function

```
TSharedRef<SWidget> SPendingPrivateAssetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 44–90

```
46 Если (ColumnName == PrivatizeAssetsView::ColumnID_Asset)
48   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(3, 0, 0, 0) [ SNew(STextBlock) .Text(FText::FromString(Item->GetObject()->GetName())) ]
57 Иначе
57   Если (ColumnName == PrivatizeAssetsView::ColumnID_AssetClass)
59     Возвращает SNew(STextBlock) .Text(FText::FromString(Item->GetObject()->GetClass()->GetName()))
62   Иначе
62     Если (ColumnName == PrivatizeAssetsView::ColumnID_DiskReferences)
64       Объявляет — int32 IllegalDiskReferenceCount = Item->IllegalDiskReferences.Num();
65       Объявляет — FFormatNamedArguments Args;
66       Вызывает Args.Add(TEXT("AssetCount"), FText::AsNumber(IllegalDiskReferenceCount))
68       Объявляет — FText OnDiskCountText = IllegalDiskReferenceCount > 1 ? FText::Format(LOCTEXT("InAssetReferences", "{AssetCount} References"), Args) : FText::Format(LOCTEXT("InAssetReference", "{AssetCount} Reference"), Args);
71       Возвращает SNew(STextBlock) .Text(OnDiskCountText) .Visibility(IllegalDiskReferenceCount > 0 ? EVisibility::Visible : EVisibility::Hidden)
75     Иначе
75       Если (ColumnName == PrivatizeAssetsView::ColumnID_MemoryReferences)
77         Объявляет — int32 IllegalMemoryReferenceCount = Item->IllegalMemoryReferences.ExternalReferences.Num();
78         Объявляет — FFormatNamedArguments Args;
79         Вызывает Args.Add(TEXT("ReferenceCount"), FText::AsNumber(IllegalMemoryReferenceCount))
81         Объявляет — FText InMemoryCountText = IllegalMemoryReferenceCount > 1 ? FText::Format(LOCTEXT("InMemoryReferences", "{ReferenceCount} References"), Args) : FText::Format(LOCTEXT("InMemoryReference", "{ReferenceCount} Reference"), Args);
84         Возвращает SNew(STextBlock) .Text(InMemoryCountText) .Visibility(IllegalMemoryReferenceCount > 0 ? EVisibility::Visible : EVisibility::Hidden)
89 Возвращает SNullWidget::NullWidget
```

<a id="sym-1123708"></a>

## SPrivateAssetsDialog::~SPrivateAssetsDialog

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 99 · function

```
SPrivateAssetsDialog::~SPrivateAssetsDialog()
```

AST · строки 99–102

```
101 Вызывает PrivatizeModel->OnStateChanged().RemoveAll(this)
```

<a id="sym-1123709"></a>

## SPrivateAssetsDialog::Construct

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 104 · function

```
void SPrivateAssetsDialog::Construct(const FArguments & InArgs,const TSharedRef<FAssetPrivatizeModel> InPrivatizeModel)
```

AST · строки 104–123

```
106 Записывает в bIsActiveTimerRegistered значение true
107 Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SPrivateAssetsDialog::TickPrivatizeModel))
109 Записывает в PrivatizeModel значение InPrivatizeModel
111 Записывает в ParentWindow значение InArgs._ParentWindow
113 Операция — ChildSlot [ SAssignNew(RootContainer, SBorder) .BorderImage(FAppStyle::GetBrush("AssetDeleteDialog.Background")) .Padding(10) ]
120 Вызывает PrivatizeModel->OnStateChanged().AddRaw(this, &SPrivateAssetsDialog::HandlePrivatizeModelStateChanged)
122 Вызывает HandlePrivatizeModelStateChanged(PrivatizeModel->GetState())
```

<a id="sym-1123710"></a>

## SPrivateAssetsDialog::OnKeyDown

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 125 · function

```
FReply SPrivateAssetsDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 125–134

```
128 Если (InKeyEvent.GetKey() == EKeys::Escape)
130   Вызывает ParentWindow.Get()->RequestDestroyWindow()
131   Возвращает FReply::Handled()
133 Возвращает FReply::Unhandled()
```

<a id="sym-1123711"></a>

## SPrivateAssetsDialog::BuildProgressDialog

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 136 · function

```
TSharedRef<SWidget> SPrivateAssetsDialog::BuildProgressDialog()
```

AST · строки 136–160

```
139 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .FillHeight(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f, 0) [ SNew(STextBlock) .Text(this, &SPrivateAssetsDialog::ScanningText) ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f, 10.0f) [ SNew(SProgressBar) .Percent(this, &SPrivateAssetsDialog::ScanningProgressFraction) ] ]
```

<a id="sym-1123712"></a>

## SPrivateAssetsDialog::BuildPrivatizeDialog

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 162 · function

```
TSharedRef<SWidget> SPrivateAssetsDialog::BuildPrivatizeDialog()
```

AST · строки 162–303

```
165 Объявляет — TSharedRef<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow) +SHeaderRow::Column(PrivatizeAssetsView::ColumnID_Asset) .DefaultLabel(LOCTEXT("Column_AssetName", "Asset")) .HAlignHeader(EHorizontalAlignment::HAlign_Left) .FillWidth(0.5f) +SHeaderRow::Column(PrivatizeAssetsView::ColumnID_AssetClass) .DefaultLabel(LOCTEXT("Column_AssetClass", "Class")) .HAlignHeader(HAlign_Left) .FillWidth(0.25f) +SHeaderRow::Column(PrivatizeAssetsView::ColumnID_DiskReferences) .DefaultLabel(LOCTEXT("Column_DiskReferences", "Asset Referencers")) .HAlignHeader(HAlign_Left) .FillWidth(0.25f) +SHeaderRow::Column(PrivatizeAssetsView::ColumnID_MemoryReferences) .DefaultLabel(LOCTEXT("Column_MemoryReferences", "Memory Referencers")) .HAlignHeader(HAlign_Left) .FillWidth(0.25f);
184 Возвращает SNew(SVerticalBox) // The to be made private assets and their reference counts +SVerticalBox::Slot() .FillHeight(0.5f) .Padding(5.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(0, 0, 0, 3)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .Padding(3.0f) [ SNew(STextBlock) .Text(LOCTEXT("AttemptingPrivatize", "The following assets will be made private:")) .Font(FAppStyle::GetFontStyle("BoldFont")) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ObjectsToPrivatizeList, SListView<TSharedPtr<FPendingPrivateAsset>>) .ListItemsSource(PrivatizeModel->GetPendingPrivateAssets()) .OnGenerateRow(this, &SPrivateAssetsDialog::HandleGenerateAssetRow) .HeaderRow(HeaderRowWidget) ] ] ] // An asset list of all on disk references that would become illegal if the pending assets are made private +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(5.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) .Visibility(this, &SPrivateAssetsDialog::GetAssetReferencesVisibility) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .Padding(3.0f) [ SNew(STextBlock) .Text(LOCTEXT("AssetsReferencingPendingPrivateAssets", "References to the above assets will be removed from the following:")) .Font(FAppStyle::GetFontStyle("BoldFont")) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ BuildAssetViewForReferencerAssets() ] ] ] // Details any extra warning information about the operation +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(8.0f, 5.0f)) [ SNew(SWarningOrErrorBox) .Visibility(this, &SPrivateAssetsDialog::GetWarningTextVisibility) .MessageStyle(EMessageStyle::Warning) .Message(this, &SPrivateAssetsDialog::GetWarningText) ] // Confirm or cancel buttons +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) .Padding(0) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0, 4) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0) .Padding(6, 0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SPrimaryButton) .Text(LOCTEXT("Privatize", "Make Private")) .ToolTipText(LOCTEXT("PrivatizeTooltipText", "Make private")) .OnClicked(this, &SPrivateAssetsDialog::ForcePrivatize) ] ] +SHorizontalBox::Slot() .FillWidth(1.0) .Padding(6, 0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .VAlign(VAlign_Bottom) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .ToolTipText(LOCTEXT("CancelPrivatizeTooltipText", "Cancel making selection private")) .OnClicked(this, &SPrivateAssetsDialog::Cancel) ] ] ] ] ]
```

<a id="sym-1123713"></a>

## SPrivateAssetsDialog::BuildAssetViewForReferencerAssets

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 305 · function

```
TSharedRef<SWidget> SPrivateAssetsDialog::BuildAssetViewForReferencerAssets()
```

AST · строки 305–321

```
307 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
309 Объявляет — FAssetPickerConfig AssetPickerConfig;
311 Записывает в AssetPickerConfig.bAllowDragging значение false
312 Записывает в AssetPickerConfig.bCanShowClasses значение false
313 Записывает в AssetPickerConfig.bAllowNullSelection значение false
314 Записывает в AssetPickerConfig.bShowBottomToolbar значение false
315 Записывает в AssetPickerConfig.bAutohideSearchBar значение true
317 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
318 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SPrivateAssetsDialog::OnShouldFilterAsset)
320 Возвращает ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig)
```

<a id="sym-1123714"></a>

## SPrivateAssetsDialog::TickPrivatizeModel

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 323 · function

```
EActiveTimerReturnType SPrivateAssetsDialog::TickPrivatizeModel(double InCurrentTime,float InDeltaTime)
```

AST · строки 323–334

```
325 Вызывает PrivatizeModel->Tick(InDeltaTime)
327 Если (PrivatizeModel->GetState() == FAssetPrivatizeModel::EState::Finished)
329   Записывает в bIsActiveTimerRegistered значение false
330   Возвращает EActiveTimerReturnType::Stop
333 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1123715"></a>

## SPrivateAssetsDialog::HandlePrivatizeModelStateChanged

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 336 · function

```
void SPrivateAssetsDialog::HandlePrivatizeModelStateChanged(FAssetPrivatizeModel::EState NewState)
```

AST · строки 336–355

```
338 Выбор ветви — switch (NewState)
340   Ветка FAssetPrivatizeModel::StartScanning
341     Вызывает RootContainer->SetContent(BuildProgressDialog())
342     Выходит из ближайшего цикла или switch — break;
343   Ветка FAssetPrivatizeModel::Finished
346     Если (PrivatizeModel->CanPrivatize())
348       Вызывает Privatize()
350     Вызывает RootContainer->SetContent(BuildPrivatizeDialog())
351     Выходит из ближайшего цикла или switch — break;
352   Ветка default
353     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1123716"></a>

## SPrivateAssetsDialog::OnShouldFilterAsset

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 357 · function

```
bool SPrivateAssetsDialog::OnShouldFilterAsset(const FAssetData & InAssetData) const
```

AST · строки 357–370

```
359 Если (InAssetData.IsRedirector() && !InAssetData.IsUAsset())
361   Возвращает true
364 Если (PrivatizeModel->GetIllegalAssetReferences().Contains(InAssetData.PackageName))
366   Возвращает false
369 Возвращает true
```

<a id="sym-1123717"></a>

## SPrivateAssetsDialog::Privatize

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 372 · function

```
FReply SPrivateAssetsDialog::Privatize()
```

AST · строки 372–379

```
374 Вызывает ParentWindow.Get()->RequestDestroyWindow()
376 Вызывает PrivatizeModel->DoPrivatize()
378 Возвращает FReply::Handled()
```

<a id="sym-1123718"></a>

## SPrivateAssetsDialog::ForcePrivatize

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 381 · function

```
FReply SPrivateAssetsDialog::ForcePrivatize()
```

AST · строки 381–395

```
383 Вызывает ParentWindow.Get()->RequestDestroyWindow()
387 Если (PrivatizeModel->IsAnythingReferencedInMemoryByUndo())
389   Вызывает GEditor->Trans->Reset(LOCTEXT("PrivatizeSelectedItem", "Privatize Selected Item"))
392 Вызывает PrivatizeModel->DoForcePrivatize()
394 Возвращает FReply::Handled()
```

<a id="sym-1123719"></a>

## SPrivateAssetsDialog::Cancel

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 397 · function

```
FReply SPrivateAssetsDialog::Cancel()
```

AST · строки 397–402

```
399 Вызывает ParentWindow.Get()->RequestDestroyWindow()
401 Возвращает FReply::Handled()
```

<a id="sym-1123720"></a>

## SPrivateAssetsDialog::GetWarningText

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 404 · function

```
FText SPrivateAssetsDialog::GetWarningText() const
```

AST · строки 404–425

```
406 Объявляет — bool bReferencesFoundInUndo = PrivatizeModel->IsAnythingReferencedInMemoryByUndo();
407 Объявляет — bool bReferencesFoundInNonUndo = PrivatizeModel->IsAnythingReferencedInMemoryByNonUndo();
409 Объявляет — FText MemoryWarning = LOCTEXT("PrivateAssetMemoryReferenceWarning", "- Some assets are still referenced in memory");
410 Объявляет — FText UndoWarning = LOCTEXT("PrivateAssetUndoWarning", "- Undo stack will be cleared as a result of this action");
412 Объявляет — FText WarningText;
414 Если (bReferencesFoundInNonUndo)
416   Записывает в WarningText значение MemoryWarning
419 Если (bReferencesFoundInUndo)
421   Записывает в WarningText значение FText::Join(FText::FromString("\n"), WarningText, UndoWarning)
424 Возвращает WarningText
```

<a id="sym-1123721"></a>

## SPrivateAssetsDialog::GetWarningTextVisibility

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 427 · function

```
EVisibility SPrivateAssetsDialog::GetWarningTextVisibility() const
```

AST · строки 427–431

```
429 Возвращает (PrivatizeModel->IsAnythingReferencedInMemoryByUndo() || PrivatizeModel->IsAnythingReferencedInMemoryByNonUndo()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1123722"></a>

## SPrivateAssetsDialog::GetAssetReferencesVisibility

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 433 · function

```
EVisibility SPrivateAssetsDialog::GetAssetReferencesVisibility() const
```

AST · строки 433–436

```
435 Возвращает PrivatizeModel->GetIllegalAssetReferences().Num() == 0 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1123723"></a>

## SPrivateAssetsDialog::ScanningText

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 438 · function

```
FText SPrivateAssetsDialog::ScanningText() const
```

Возвращает результат PrivatizeModel->GetProgressText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает PrivatizeModel->GetProgressText()
```

<a id="sym-1123724"></a>

## SPrivateAssetsDialog::ScanningProgressFraction

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 443 · function

```
TOptional<float> SPrivateAssetsDialog::ScanningProgressFraction() const
```

Возвращает результат PrivatizeModel->GetProgress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает PrivatizeModel->GetProgress()
```

<a id="sym-1123725"></a>

## SPrivateAssetsDialog::HandleGenerateAssetRow

Source/Editor/UnrealEd/Private/Dialogs/SPrivateAssetsDialog.cpp, строка 448 · function

```
TSharedRef<ITableRow> SPrivateAssetsDialog::HandleGenerateAssetRow(TSharedPtr<FPendingPrivateAsset> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SPendingPrivateAssetRow, OwnerTable, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает SNew(SPendingPrivateAssetRow, OwnerTable, InItem)
```

<a id="sym-1123726"></a>

## UEDiffUtils_Private::Resolve

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 51 · function

```
FProperty * UEDiffUtils_Private::Resolve(const UStruct * Class,FName PropertyName)
```

AST · строки 51–67

```
53 Если (Class == nullptr )
55   Возвращает nullptr
58 Перебор — for (FProperty* Prop : TFieldRange<FProperty>(Class))
60   Если ( Prop->GetFName() == PropertyName )
62     Возвращает Prop
66 Возвращает nullptr
```

<a id="sym-1123727"></a>

## UEDiffUtils_Private::GetPropertyNameSet

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 69 · function

```
FPropertySoftPathSet UEDiffUtils_Private::GetPropertyNameSet(const UStruct * ForStruct)
```

AST · строки 69–72

```
71 Возвращает FPropertySoftPathSet(DiffUtils::GetVisiblePropertiesInOrderDeclared(ForStruct))
```

<a id="sym-1123728"></a>

## UEDiffUtils_Private::RunDiffCommand

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 76 · prototype

```
void UEDiffUtils_Private::RunDiffCommand(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123731)

<a id="sym-1123729"></a>

## UEDiffUtils_Private::RunMergeCommand

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 77 · prototype

```
void UEDiffUtils_Private::RunMergeCommand(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1124.md#sym-1123734)

<a id="sym-1123730"></a>

## LoadAssetFromExternalPath

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 94 · function

```
UObject * LoadAssetFromExternalPath(FString Path)
```

AST · строки 94–132

```
96 Объявляет — FPackagePath PackagePath;
97 Если (!FPackagePath::TryFromPackageName(Path, PackagePath))
100   Объявляет — FString File = FPaths::GetBaseFilename(Path) + TEXT("-");
101   Перебор — for (const ANSICHAR Char : "#(){}[].")
103     Вызывает File.ReplaceCharInline(Char, '-')
105   Объявляет — const FString Extension = TEXT(".") + FPaths::GetExtension(Path);
106   Объявляет — const FString SourcePath = Path;
107   Вызывает FPlatformFileManager::Get().GetPlatformFile().CreateDirectory(*FPaths::DiffDir())
108   Записывает в Path значение FPaths::CreateTempFilename(*FPaths::DiffDir(), *File, *Extension)
109   Записывает в Path значение FPaths::ConvertRelativePathToFull(Path)
110   Если (!FPlatformFileManager::Get().GetPlatformFile().CopyFile(*Path, *SourcePath))
112     Вызывает UE_LOGF(LogEngine, Display, "Failed to Copy %ls", *SourcePath)
113     Возвращает nullptr
116   Записывает в PackagePath значение FPackagePath::FromLocalPath(Path)
118 Если (PackagePath.IsEmpty())
120   Вызывает UE_LOGF(LogEngine, Display, "Invalid Path: %ls", *Path)
121   Возвращает nullptr
123 Если (const UPackage* TempPackage = DiffUtils::LoadPackageForDiff(PackagePath, {}))
125   Если (UObject* Object = TempPackage->FindAssetInPackage())
127     Возвращает Object
130 Вызывает UE_LOGF(LogEngine, Display, "Failed to load: %ls", *Path)
131 Возвращает nullptr
```

<a id="sym-1123731"></a>

## UEDiffUtils_Private::RunDiffCommand

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 134 · function

```
void UEDiffUtils_Private::RunDiffCommand(const TArray<FString> & Args)
```

AST · строки 134–148

```
136 Если (Args.Num() != 2)
138   Вызывает UE_LOGF(LogEngine, Display, "%ls", *DiffSyntaxHelp)
139   Завершает вызов без значения
142 Объявляет — UObject* LHS = LoadAssetFromExternalPath(Args[0]);
143 Объявляет — UObject* RHS = LoadAssetFromExternalPath(Args[1]);
144 Если (LHS && RHS)
146   Вызывает IAssetTools::Get().DiffAssets(LHS, RHS, {}, {})
```

<a id="sym-1123732"></a>

## UE::CmdLink::__anonc326a13f0102

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 154 · function

```
UE::CmdLink::__anonc326a13f0102(const FString&, const TArray<FString>&)
```

Текст тела в диапазоне Ctags · строки 154–154

```
154 Тело не содержит отдельных строк операций.
```

<a id="sym-1123733"></a>

## UE::CmdLink::__anonc326a13f0202

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 155 · function

```
UE::CmdLink::__anonc326a13f0202(const FString&, const TArray<FString>&)
```

Текст тела в диапазоне Ctags · строки 155–155

```
155 Тело не содержит отдельных строк операций.
```

<a id="sym-1123734"></a>

## UEDiffUtils_Private::RunMergeCommand

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 158 · function

```
void UEDiffUtils_Private::RunMergeCommand(const TArray<FString> & Args)
```

AST · строки 158–269

```
160 Объявляет — UObject* Local = nullptr;
161 Объявляет — UObject* Base = nullptr;
162 Объявляет — UObject* Remote = nullptr;
163 Объявляет — FString OutDirectory;
164 Объявляет — bool bThreeWayMerge = false;
165 Объявляет — bool bInvalidSyntax = false;
166 Выбор ветви — switch (Args.Num())
168   Ветка 1
169     Записывает в Local значение LoadAssetFromExternalPath(Args[0])
170     Записывает в bThreeWayMerge значение false
171     Выходит из ближайшего цикла или switch — break;
172   Ветка 3
173     Если (Args[1] == TEXT("-o"))
175       Записывает в Local значение LoadAssetFromExternalPath(Args[0])
176       Записывает в OutDirectory значение Args[2]
177       Записывает в bThreeWayMerge значение false
179     Иначе
181       Записывает в Remote значение LoadAssetFromExternalPath(Args[0])
182       Записывает в Local значение LoadAssetFromExternalPath(Args[1])
183       Записывает в Base значение LoadAssetFromExternalPath(Args[2])
184       Записывает в bThreeWayMerge значение true
186     Выходит из ближайшего цикла или switch — break;
187   Ветка 5
188     Если (Args[3] == TEXT("-o"))
190       Записывает в Remote значение LoadAssetFromExternalPath(Args[0])
191       Записывает в Local значение LoadAssetFromExternalPath(Args[1])
192       Записывает в Base значение LoadAssetFromExternalPath(Args[2])
193       Записывает в OutDirectory значение Args[4]
194       Записывает в bThreeWayMerge значение true
195       Выходит из ближайшего цикла или switch — break;
199     Записывает в bInvalidSyntax значение true
200     Выходит из ближайшего цикла или switch — break;
201   Ветка default
203     Записывает в bInvalidSyntax значение true
204     Выходит из ближайшего цикла или switch — break;
207 Если (bInvalidSyntax)
210   Вызывает UE_LOGF(LogEngine, Display, "%ls", *MergeSyntaxHelp)
211   Завершает вызов без значения
214 Объявляет — const FOnAssetMergeResolved ResolutionCallback = FOnAssetMergeResolved::CreateLambda([Args, Local, OutDirectory](const FAssetMergeResults& Results) { if (!OutDirectory.IsEmpty() && Results.Result == EAssetMergeResult::Completed) { // save a copy of the asset to the output directory FSavePackageArgs SaveArgs; SaveArgs.TopLevelFlags = RF_Standalone; SaveArgs.Error = GLog; UPackage::SavePackage(Results.MergedPackage, Local, *OutDirectory, SaveArgs); ResetLoaders(Results.MergedPackage); } UE::CmdLink::GEndAsyncCommand(TEXT("merge"), Args); });
229 Если (bThreeWayMerge)
231   Объявляет — FAssetManualMergeArgs MergeArgs;
232   Записывает в MergeArgs.LocalAsset значение Local
233   Записывает в MergeArgs.BaseAsset значение Base
234   Записывает в MergeArgs.RemoteAsset значение Remote
235   Записывает в MergeArgs.ResolutionCallback значение ResolutionCallback
236   Записывает в MergeArgs.Flags значение MF_NONE
238   Если (MergeArgs.LocalAsset && MergeArgs.BaseAsset && MergeArgs.RemoteAsset)
240     Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(Local->GetClass());
241     Если (!AssetDefinition->CanMerge())
243       Вызывает UE_LOGF(LogEngine, Error, "%ls of class type %ls does not support merging", *Local->GetName(), *Local->GetClass()->GetName())
244       Завершает вызов без значения
246     Вызывает UE::CmdLink::GBeginAsyncCommand(TEXT("merge"), Args)
247     Вызывает AssetDefinition->Merge(MergeArgs)
250 Иначе
252   Объявляет — FAssetAutomaticMergeArgs MergeArgs;
253   Записывает в MergeArgs.LocalAsset значение Local
254   Записывает в MergeArgs.ResolutionCallback значение ResolutionCallback
255   Записывает в MergeArgs.Flags значение MF_NONE
257   Если (MergeArgs.LocalAsset)
259     Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(Local->GetClass());
260     Если (!AssetDefinition->CanMerge())
262       Вызывает UE_LOGF(LogEngine, Error, "%ls does not support merging", *Local->GetName())
263       Завершает вызов без значения
265     Вызывает UE::CmdLink::GBeginAsyncCommand(TEXT("merge"), Args)
266     Вызывает AssetDefinition->Merge(MergeArgs)
```

<a id="sym-1123735"></a>

## UEDiffUtils_Private::RunMergeCommand::__anonc326a13f0302

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 215 · function

```
UEDiffUtils_Private::RunMergeCommand::__anonc326a13f0302(const FAssetMergeResults& Results)
```

Лямбда AST · строки 215–227

```
214 Захват лямбды — [Args, Local, OutDirectory]
216 Если (!OutDirectory.IsEmpty() && Results.Result == EAssetMergeResult::Completed)
220   Объявляет — FSavePackageArgs SaveArgs;
221   Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
222   Записывает в SaveArgs.Error значение GLog
223   Вызывает UPackage::SavePackage(Results.MergedPackage, Local, *OutDirectory, SaveArgs)
224   Вызывает ResetLoaders(Results.MergedPackage)
226 Вызывает UE::CmdLink::GEndAsyncCommand(TEXT("merge"), Args)
```

<a id="sym-1123736"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 271 · function

```
FPropertySoftPath::FPropertySoftPath()
```

AST · строки 271–274

```
272 Инициализирует — : RootTypeHint(nullptr)
273 Пустое тело функции.
```

<a id="sym-1123737"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 276 · function

```
FPropertySoftPath::FPropertySoftPath(const FProperty * Property)
```

AST · строки 276–280

```
277 Инициализирует — : FPropertySoftPath()
279 Вызывает PropertyChain.Push(FChainElement(Property))
```

<a id="sym-1123738"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 282 · function

```
FPropertySoftPath::FPropertySoftPath(TArray<FName> InPropertyChain)
```

AST · строки 282–289

```
283 Инициализирует — : FPropertySoftPath()
285 Перебор — for (FName PropertyName : InPropertyChain)
287   Вызывает PropertyChain.Push(FChainElement(PropertyName))
```

<a id="sym-1123739"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 291 · function

```
FPropertySoftPath::FPropertySoftPath(FPropertyPath InPropertyPath)
```

AST · строки 291–315

```
292 Инициализирует — : FPropertySoftPath()
294 Цикл — for (int32 PropertyIndex = 0, end = InPropertyPath.GetNumProperties(); PropertyIndex != end; ++PropertyIndex)
296   Объявляет — const FPropertyInfo& Info = InPropertyPath.GetPropertyInfo(PropertyIndex);
297   Если (Info.ArrayIndex != INDEX_NONE)
299     Вызывает PropertyChain.Push(FName(*FString::FromInt(Info.ArrayIndex)))
301   Иначе
303     Вызывает PropertyChain.Push(FChainElement(Info.Property.Get()))
307 Если (InPropertyPath.GetNumProperties() > 0)
309   Объявляет — const FProperty* RootProperty = InPropertyPath.GetPropertyInfo(0).Property.Get();
310   Если (RootProperty)
312     Записывает в RootTypeHint значение RootProperty->GetOwnerStruct()
```

<a id="sym-1123740"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 317 · function

```
FPropertySoftPath::FPropertySoftPath(const FPropertySoftPath & MainPropertyPath,const FPropertySoftPath & SubPropertyPath)
```

AST · строки 317–322

```
318 Инициализирует — : PropertyChain(MainPropertyPath.PropertyChain) , RootTypeHint(MainPropertyPath.RootTypeHint)
321 Вызывает PropertyChain.Append(SubPropertyPath.PropertyChain)
```

<a id="sym-1123741"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 324 · function

```
FPropertySoftPath::FPropertySoftPath(const FPropertySoftPath & SubPropertyPath,const FProperty * LeafProperty)
```

AST · строки 324–329

```
325 Инициализирует — : PropertyChain(SubPropertyPath.PropertyChain) , RootTypeHint(SubPropertyPath.RootTypeHint)
328 Вызывает PropertyChain.Push(FChainElement(LeafProperty))
```

<a id="sym-1123742"></a>

## FPropertySoftPath::FPropertySoftPath

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 331 · function

```
FPropertySoftPath::FPropertySoftPath(const FPropertySoftPath & SubPropertyPath,int32 ContainerIndex)
```

AST · строки 331–336

```
332 Инициализирует — : PropertyChain(SubPropertyPath.PropertyChain) , RootTypeHint(SubPropertyPath.RootTypeHint)
335 Вызывает PropertyChain.Push(FName(*FString::FromInt(ContainerIndex)))
```

<a id="sym-1123743"></a>

## FPropertySoftPath::Resolve

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 338 · function

```
FResolvedProperty FPropertySoftPath::Resolve(const UObject * Object) const
```

AST · строки 338–342

```
340 Объявляет — FResolvedProperty ResolvedProperty = Resolve(Object->GetClass(), Object);
341 Возвращает ResolvedProperty
```

<a id="sym-1123744"></a>

## FPropertySoftPath::TryReadIndex

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 344 · function

```
int32 FPropertySoftPath::TryReadIndex(const TArray<FChainElement> & LocalPropertyChain,int32 & OutIndex)
```

AST · строки 344–356

```
346 Если (OutIndex + 1 < LocalPropertyChain.Num())
348   Объявляет — FString AsString = LocalPropertyChain[OutIndex + 1].DisplayString;
349   Если (AsString.IsNumeric())
351     Операция — ++OutIndex
352     Возвращает FCString::Atoi(*AsString)
355 Возвращает INDEX_NONE
```

<a id="sym-1123745"></a>

## FPropertySoftPath::Resolve

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 358 · function

```
FResolvedProperty FPropertySoftPath::Resolve(const UStruct * Struct,const void * StructData) const
```

AST · строки 358–449

```
360 Если (RootTypeHint && RootTypeHint != Struct)
362   Если (const UClass* AsClass = Cast<UClass>(Struct))
364     Объявляет — const UScriptStruct* SparseClassDataStruct = AsClass->GetSparseClassDataStruct();
365     Если (SparseClassDataStruct && SparseClassDataStruct->IsChildOf(RootTypeHint))
367       Если (const void* SparseClassData = const_cast<UClass*>(AsClass)->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull))
369         Возвращает Resolve(RootTypeHint, SparseClassData)
376 Объявляет — const void* CurrentBlock = StructData;
377 Объявляет — const UStruct* NextClass = Struct;
378 Объявляет — const void* NextBlock = CurrentBlock;
379 Объявляет — const FProperty* Property = nullptr;
381 Цикл — for (int32 i = 0; i < PropertyChain.Num(); ++i)
383   Записывает в CurrentBlock значение NextBlock
384   Объявляет — const FProperty* NextProperty = UEDiffUtils_Private::Resolve(NextClass, PropertyChain[i].PropertyName);
385   Если (!NextProperty)
387     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
389       Вызывает StructProperty->FindInnerPropertyInstance(PropertyChain[i].PropertyName, CurrentBlock, NextProperty, NextBlock)
392   Записывает в CurrentBlock значение NextBlock
395   Объявляет — const int32 PropertyIndex = TryReadIndex(PropertyChain, i);
396   Если (NextProperty && PropertyIndex != INDEX_NONE)
398     Записывает в Property значение NextProperty
399     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
401       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Property->ContainerPtrToValuePtr<UObject*>(CurrentBlock));
402       Если (ArrayHelper.IsValidIndex(PropertyIndex))
404         Записывает в NextProperty значение ArrayProperty->Inner
405         Записывает в NextBlock значение ArrayHelper.GetRawPtr(PropertyIndex)
408     Иначе
408       Если ( const FSetProperty* SetProperty = CastField<FSetProperty>(Property) )
410         Объявляет — FScriptSetHelper SetHelper(SetProperty, Property->ContainerPtrToValuePtr<UObject*>(CurrentBlock));
411         Записывает в NextProperty значение SetHelper.GetElementProperty()
412         Записывает в NextBlock значение SetHelper.FindNthElementPtr(PropertyIndex)
414       Иначе
414         Если ( const FMapProperty* MapProperty = CastField<FMapProperty>(Property) )
416           Объявляет — FScriptMapHelper MapHelper(MapProperty, Property->ContainerPtrToValuePtr<UObject*>(CurrentBlock));
417           Записывает в NextProperty значение MapHelper.GetValueProperty()
418           Записывает в NextBlock значение MapHelper.FindNthPairPtr(PropertyIndex)
422   Записывает в CurrentBlock значение NextBlock
423   Если (NextProperty)
425     Записывает в Property значение NextProperty
426     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
428       Объявляет — const UObject* NextObject = ObjectProperty->GetObjectPropertyValue(Property->ContainerPtrToValuePtr<UObject*>(CurrentBlock));
429       Записывает в NextBlock значение NextObject
430       Записывает в NextClass значение NextObject ? NextObject->GetClass() : nullptr
432     Иначе
432       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
434         Записывает в NextBlock значение StructProperty->ContainerPtrToValuePtr<void>(CurrentBlock)
435         Записывает в NextClass значение StructProperty->Struct
437       Иначе
439         Выходит из ближайшего цикла или switch — break;
442   Иначе
444     Выходит из ближайшего цикла или switch — break;
448 Возвращает FResolvedProperty(CurrentBlock, Property)
```

<a id="sym-1123746"></a>

## FPropertySoftPath::ResolvePath

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 451 · function

```
FPropertyPath FPropertySoftPath::ResolvePath(const UObject * Object) const
```

AST · строки 451–597

```
453 Объявляет — auto UpdateContainerAddress = [](const FProperty* Property, const void* Instance, const void*& OutContainerAddress, const UStruct*& OutContainerStruct) { if( ensure(Instance) ) { if(const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property)) { const UObject* const* InstanceObject = reinterpret_cast<const UObject* const*>(Instance); if( *InstanceObject) { OutContainerAddress = *InstanceObject; OutContainerStruct = (*InstanceObject)->GetClass(); } } else if(const FStructProperty* StructProperty = CastField<FStructProperty>(Property)) { OutContainerAddress = Instance; OutContainerStruct = StructProperty->Struct; } } };
474 Объявляет — const void* ContainerAddress = Object;
475 Объявляет — const UStruct* ContainerStruct = (Object ? Object->GetClass() : nullptr);
477 Объявляет — FPropertyPath Ret;
478 Цикл — for( int32 I = 0; I < PropertyChain.Num(); ++I )
480   Объявляет — FName PropertyIdentifier = PropertyChain[I].PropertyName;
481   Объявляет — FProperty* ResolvedProperty = UEDiffUtils_Private::Resolve(ContainerStruct, PropertyIdentifier);
484   Если (!ResolvedProperty && RootTypeHint && RootTypeHint != ContainerStruct)
486     Если (const UClass* AsClass = Cast<UClass>(ContainerStruct))
488       Объявляет — const UScriptStruct* SparseClassDataStruct = AsClass->GetSparseClassDataStruct();
489       Если (SparseClassDataStruct && SparseClassDataStruct->IsChildOf(RootTypeHint))
491         Записывает в ResolvedProperty значение UEDiffUtils_Private::Resolve(RootTypeHint, PropertyIdentifier)
493         Записывает в ContainerAddress значение const_cast<UClass*>(AsClass)->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull)
499   Если (!ResolvedProperty)
501     Возвращает FPropertyPath()
504   Объявляет — FPropertyInfo Info(ResolvedProperty, INDEX_NONE);
505   Вызывает Ret.AddProperty(Info)
507   Объявляет — int32 PropertyIndex = TryReadIndex(PropertyChain, I);
511   Если ( const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ResolvedProperty) )
513     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<const void*>( ContainerAddress ));
514     Если (ArrayHelper.IsValidIndex(PropertyIndex))
516       Вызывает UpdateContainerAddress( ArrayProperty->Inner, ArrayHelper.GetRawPtr(PropertyIndex), ContainerAddress, ContainerStruct )
518       Объявляет — FPropertyInfo ArrayInfo(ArrayProperty->Inner, PropertyIndex);
519       Вызывает Ret.AddProperty(ArrayInfo)
522   Иначе
522     Если ( const FSetProperty* SetProperty = CastField<FSetProperty>(ResolvedProperty) )
524       Объявляет — FScriptSetHelper SetHelper(SetProperty, SetProperty->ContainerPtrToValuePtr<const void*>( ContainerAddress ));
525       Если (SetHelper.IsValidIndex(PropertyIndex))
527         Объявляет — const int32 InternalIndex = SetHelper.FindInternalIndex(PropertyIndex);
528         Вызывает UpdateContainerAddress( SetProperty->ElementProp, SetHelper.GetElementPtr(InternalIndex), ContainerAddress, ContainerStruct )
530         Объявляет — FPropertyInfo SetInfo(SetProperty->ElementProp, PropertyIndex);
531         Вызывает Ret.AddProperty(SetInfo)
534     Иначе
534       Если ( const FMapProperty* MapProperty = CastField<FMapProperty>(ResolvedProperty) )
536         Объявляет — FScriptMapHelper MapHelper(MapProperty, MapProperty->ContainerPtrToValuePtr<const void*>( ContainerAddress ));
537         Если (MapHelper.IsValidIndex(PropertyIndex))
539           Объявляет — const int32 InternalIndex = MapHelper.FindInternalIndex(PropertyIndex);
541           Если (ensure((I + 1 < PropertyChain.Num())))
543             Если (PropertyChain[I+1].PropertyName == MapProperty->KeyProp->GetFName())
545               Операция — ++I
547               Вызывает UpdateContainerAddress( MapProperty->KeyProp, MapHelper.GetKeyPtr(InternalIndex), ContainerAddress, ContainerStruct )
549               Объявляет — FPropertyInfo MakKeyInfo(MapProperty->KeyProp, PropertyIndex);
550               Вызывает Ret.AddProperty(MakKeyInfo)
552             Иначе
552               Если (ensure( PropertyChain[I+1].PropertyName == MapProperty->ValueProp->GetFName() ))
554                 Операция — ++I
556                 Вызывает UpdateContainerAddress( MapProperty->ValueProp, MapHelper.GetValuePtr(InternalIndex), ContainerAddress, ContainerStruct )
558                 Объявляет — FPropertyInfo MapValueInfo(MapProperty->ValueProp, PropertyIndex);
559                 Вызывает Ret.AddProperty(MapValueInfo)
564       Иначе
564         Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ResolvedProperty))
566           Вызывает UpdateContainerAddress( ObjectProperty, ObjectProperty->ContainerPtrToValuePtr<const void*>( ContainerAddress, FMath::Max(PropertyIndex, 0) ), ContainerAddress, ContainerStruct )
569           Если (PropertyIndex != INDEX_NONE )
571             Объявляет — FPropertyInfo ObjectInfo(ResolvedProperty, PropertyIndex);
572             Вызывает Ret.AddProperty(ObjectInfo)
575         Иначе
575           Если ( const FStructProperty* StructProperty = CastField<FStructProperty>(ResolvedProperty) )
577             Вызывает UpdateContainerAddress( StructProperty, StructProperty->ContainerPtrToValuePtr<const void*>( ContainerAddress, FMath::Max(PropertyIndex, 0) ), ContainerAddress, ContainerStruct )
580             Если (PropertyIndex != INDEX_NONE )
582               Объявляет — FPropertyInfo StructInfo(ResolvedProperty, PropertyIndex);
583               Вызывает Ret.AddProperty(StructInfo)
586           Иначе
589             Если (PropertyIndex != INDEX_NONE )
591               Объявляет — FPropertyInfo StaticArrayInfo(ResolvedProperty, PropertyIndex);
592               Вызывает Ret.AddProperty(StaticArrayInfo)
596 Возвращает Ret
```

<a id="sym-1123747"></a>

## FPropertySoftPath::ResolvePath::__anonc326a13f0402

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 454 · function

```
FPropertySoftPath::ResolvePath::__anonc326a13f0402(const FProperty* Property, const void* Instance, const void*& OutContainerAddress, const UStruct*& OutContainerStruct)
```

Лямбда AST · строки 454–472

```
453 Захват лямбды — []
455 Если ( ensure(Instance) )
457   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
459     Объявляет — const UObject* const* InstanceObject = reinterpret_cast<const UObject* const*>(Instance);
460     Если ( *InstanceObject)
462       Записывает в OutContainerAddress значение *InstanceObject
463       Записывает в OutContainerStruct значение (*InstanceObject)->GetClass()
466   Иначе
466     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
468       Записывает в OutContainerAddress значение Instance
469       Записывает в OutContainerStruct значение StructProperty->Struct
```

<a id="sym-1123748"></a>

## FPropertySoftPath::ToDisplayName

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 599 · function

```
FString FPropertySoftPath::ToDisplayName(const int32 NumberOfElements) const
```

AST · строки 599–625

```
601 Объявляет — FString Ret;
602 Объявляет — const int32 Count = NumberOfElements != INDEX_NONE ? FMath::Clamp(NumberOfElements, 1, PropertyChain.Num()) : PropertyChain.Num();
605 Цикл — for (int32 i = PropertyChain.Num() - Count; i < PropertyChain.Num(); i++)
607   Объявляет — FString PropertyAsString = PropertyChain[i].DisplayString;
608   Если (Ret.IsEmpty())
610     Вызывает Ret.Append(PropertyAsString)
612   Иначе
612     Если (PropertyAsString.IsNumeric())
614       Вызывает Ret.AppendChar('[')
615       Вызывает Ret.Append(PropertyAsString)
616       Вызывает Ret.AppendChar(']')
618     Иначе
620       Вызывает Ret.AppendChar(' ')
621       Вызывает Ret.Append(PropertyAsString)
624 Возвращает Ret
```

<a id="sym-1123749"></a>

## FPropertySoftPath::GetRootProperty

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 627 · function

```
FPropertySoftPath FPropertySoftPath::GetRootProperty(int32 Depth) const
```

AST · строки 627–636

```
629 Объявляет — FPropertySoftPath RootPath;
630 Записывает в Depth значение FMath::Clamp(Depth, 1, PropertyChain.Num())
631 Цикл — for (int32 ElementIndex = 0; ElementIndex < Depth; ElementIndex++)
633   Вызывает RootPath.PropertyChain.Push(PropertyChain[ElementIndex])
635 Возвращает RootPath
```

<a id="sym-1123750"></a>

## FPropertySoftPath::TryReadIndex

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 638 · function

```
int32 FPropertySoftPath::TryReadIndex(int32 Index) const
```

Возвращает результат TryReadIndex с аргументами PropertyChain, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–641

```
640 Возвращает TryReadIndex(PropertyChain, Index)
```

<a id="sym-1123751"></a>

## DiffUtils::GetCDO

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 643 · function

```
const UObject * DiffUtils::GetCDO(const UBlueprint * ForBlueprint)
```

AST · строки 643–652

```
645 Если (!ForBlueprint || !ForBlueprint->GeneratedClass)
648   Возвращает NULL
651 Возвращает ForBlueprint->GeneratedClass->GetDefaultObject(false)
```

<a id="sym-1123752"></a>

## DiffUtils::CompareUnrelatedStructs

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 654 · function

```
void DiffUtils::CompareUnrelatedStructs(const UStruct * StructA,const void * A,const UStruct * StructB,const void * B,TArray<FSingleObjectDiffEntry> & OutDifferingProperties)
```

Передаёт управление CompareUnrelatedStructs с аргументами StructA, A, nullptr, StructB, B, nullptr, OutDifferingProperties. Сам вызов записан как отдельная инструкция.

AST · строки 654–658

```
657 Вызывает CompareUnrelatedStructs(StructA, A, nullptr, StructB, B, nullptr, OutDifferingProperties)
```

<a id="sym-1123753"></a>

## DiffUtils::CompareUnrelatedStructs

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 660 · function

```
void DiffUtils::CompareUnrelatedStructs(const UStruct * StructA,const void * A,const UObject * OwningOuterA,const UStruct * StructB,const void * B,const UObject * OwningOuterB,TArray<FSingleObjectDiffEntry> & OutDifferingProperties)
```

AST · строки 660–700

```
663 Объявляет — FPropertySoftPathSet PropertiesInA = UEDiffUtils_Private::GetPropertyNameSet(StructA);
664 Объявляет — FPropertySoftPathSet PropertiesInB = UEDiffUtils_Private::GetPropertyNameSet(StructB);
667 Объявляет — auto AddedToA = PropertiesInA.Difference(PropertiesInB).Array();
668 Перебор — for (const auto& Entry : AddedToA)
670   Вызывает OutDifferingProperties.Push(FSingleObjectDiffEntry(Entry, EPropertyDiffType::PropertyAddedToA))
674 Объявляет — auto AddedToB = PropertiesInB.Difference(PropertiesInA).Array();
675 Перебор — for (const auto& Entry : AddedToB)
677   Вызывает OutDifferingProperties.Push(FSingleObjectDiffEntry(Entry, EPropertyDiffType::PropertyAddedToB))
681 Если (A && B)
683   Объявляет — FPropertySoftPathSet Common = PropertiesInA.Intersect(PropertiesInB);
684   Перебор — for (const auto& PropertyName : Common)
686     Объявляет — FResolvedProperty AProp = PropertyName.Resolve(StructA, A);
687     Объявляет — FResolvedProperty BProp = PropertyName.Resolve(StructB, B);
689     Вызывает check(AProp != FResolvedProperty() && BProp != FResolvedProperty())
690     Объявляет — TArray<FPropertySoftPath> DifferingSubProperties;
691     Если (!DiffUtils::Identical(AProp, BProp, OwningOuterA, OwningOuterB, FDiffParameters(PropertyName), DifferingSubProperties))
693       Цикл — for (int DifferingIndex = 0; DifferingIndex < DifferingSubProperties.Num(); DifferingIndex++)
695         Вызывает OutDifferingProperties.Push(FSingleObjectDiffEntry(DifferingSubProperties[DifferingIndex], EPropertyDiffType::PropertyValueChanged))
```

<a id="sym-1123754"></a>

## DiffUtils::CompareUnrelatedObjects

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 702 · function

```
void DiffUtils::CompareUnrelatedObjects(const UObject * A,const UObject * B,TArray<FSingleObjectDiffEntry> & OutDifferingProperties)
```

AST · строки 702–708

```
704 Если (A && B)
706   Возвращает CompareUnrelatedStructs(A->GetClass(), A, A->GetPackage(), B->GetClass(), B, B->GetPackage(), OutDifferingProperties)
```

<a id="sym-1123755"></a>

## DiffUtils::CompareUnrelatedSCS

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 710 · function

```
void DiffUtils::CompareUnrelatedSCS(const UBlueprint * Old,const TArray<FSCSResolvedIdentifier> & OldHierarchy,const UBlueprint * New,const TArray<FSCSResolvedIdentifier> & NewHierarchy,FSCSDiffRoot & OutDifferingEntries)
```

AST · строки 710–812

```
712 Объявляет — const auto FindEntry = [](TArray< FSCSResolvedIdentifier > const& InArray, const FSCSIdentifier* Value) -> const FSCSResolvedIdentifier* { const FSCSResolvedIdentifier* BestMatch = nullptr; for (const auto& Node : InArray) { if (Node.Identifier.Name == Value->Name) { if (Node.Identifier.TreeLocation == Value->TreeLocation) { return &Node; } else if (BestMatch == nullptr) { BestMatch = &Node; } } } return BestMatch; };
733 Перебор — for (const auto& OldNode : OldHierarchy)
735   Объявляет — const FSCSResolvedIdentifier* NewEntry = FindEntry(NewHierarchy, &OldNode.Identifier);
737   Если (NewEntry != nullptr)
739     Объявляет — bool bShouldDiffProperties = true;
742     Объявляет — const bool bObjectTypesDiffer = OldNode.Object != nullptr && NewEntry->Object != nullptr && OldNode.Object->GetClass() != NewEntry->Object->GetClass();
743     Если (bObjectTypesDiffer)
745       Объявляет — FSCSDiffEntry Diff = { OldNode.Identifier, ETreeDiffType::NODE_TYPE_CHANGED, FSingleObjectDiffEntry() };
746       Вызывает OutDifferingEntries.Entries.Push(Diff)
749       Записывает в bShouldDiffProperties значение OldNode.Object->GetClass()->IsChildOf(NewEntry->Object->GetClass()) || NewEntry->Object->GetClass()->IsChildOf(OldNode.Object->GetClass())
753     Если (bShouldDiffProperties)
755       Объявляет — TArray<FSingleObjectDiffEntry> DifferingProperties;
756       Вызывает DiffUtils::CompareUnrelatedObjects(OldNode.Object, NewEntry->Object, DifferingProperties)
757       Перебор — for (const auto& Property : DifferingProperties)
760         Если (!bObjectTypesDiffer || Property.DiffType == EPropertyDiffType::PropertyValueChanged)
762           Объявляет — FSCSDiffEntry Diff = { OldNode.Identifier, ETreeDiffType::NODE_PROPERTY_CHANGED, Property };
763           Вызывает OutDifferingEntries.Entries.Push(Diff)
769     Если ( NewEntry->Identifier.TreeLocation != OldNode.Identifier.TreeLocation )
771       Объявляет — FSCSDiffEntry Diff = { OldNode.Identifier, ETreeDiffType::NODE_MOVED, FSingleObjectDiffEntry() };
772       Вызывает OutDifferingEntries.Entries.Push(Diff)
776     Объявляет — const bool bNewIsCorrupt = New->GeneratedClass && NewEntry->Object && !NewEntry->Object->IsIn(New->GeneratedClass);
777     Объявляет — const bool bOldIsCorrupt = Old->GeneratedClass && OldNode.Object && !OldNode.Object->IsIn(Old->GeneratedClass);
778     Если (bNewIsCorrupt != bOldIsCorrupt)
780       Если (bNewIsCorrupt)
782         Объявляет — FSCSDiffEntry Diff = { NewEntry->Identifier, ETreeDiffType::NODE_CORRUPTED, FSingleObjectDiffEntry() };
783         Вызывает OutDifferingEntries.Entries.Push(Diff)
785       Иначе
787         Объявляет — FSCSDiffEntry Diff = { OldNode.Identifier, ETreeDiffType::NODE_FIXED, FSingleObjectDiffEntry() };
788         Вызывает OutDifferingEntries.Entries.Push(Diff)
794   Иначе
797     Объявляет — FSCSDiffEntry Entry = { OldNode.Identifier, ETreeDiffType::NODE_REMOVED, FSingleObjectDiffEntry() };
798     Вызывает OutDifferingEntries.Entries.Push( Entry )
802 Перебор — for (const auto& NewNode : NewHierarchy)
804   Объявляет — const FSCSResolvedIdentifier* OldEntry = FindEntry(OldHierarchy, &NewNode.Identifier);
806   Если (OldEntry == nullptr)
808     Объявляет — FSCSDiffEntry Entry = { NewNode.Identifier, ETreeDiffType::NODE_ADDED, FSingleObjectDiffEntry() };
809     Вызывает OutDifferingEntries.Entries.Push( Entry )
```

<a id="sym-1123756"></a>

## DiffUtils::CompareUnrelatedSCS::__anonc326a13f0502

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 713 · function

```
const FSCSResolvedIdentifier * DiffUtils::CompareUnrelatedSCS::__anonc326a13f0502(TArray< FSCSResolvedIdentifier > const& InArray, const FSCSIdentifier* Value)
```

Лямбда AST · строки 713–731

```
712 Захват лямбды — []
714 Объявляет — const FSCSResolvedIdentifier* BestMatch = nullptr;
716 Перебор — for (const auto& Node : InArray)
718   Если (Node.Identifier.Name == Value->Name)
720     Если (Node.Identifier.TreeLocation == Value->TreeLocation)
722       Возвращает &Node
724     Иначе
724       Если (BestMatch == nullptr)
726         Записывает в BestMatch значение &Node
730 Возвращает BestMatch
```

<a id="sym-1123757"></a>

## IdenticalHelper

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 814 · function

```
void IdenticalHelper(const FProperty * AProperty,const FProperty * BProperty,const void * AValue,const void * BValue,const UObject * OwningOuterA,const UObject * OwningOuterB,DiffUtils::FDiffParameters DiffParameters,TArray<FPropertySoftPath> & DifferingSubProperties)
```

AST · строки 814–1057

```
818 Если (AProperty == nullptr || BProperty == nullptr || AProperty->ArrayDim != BProperty->ArrayDim || AProperty->GetClass() != BProperty->GetClass())
820   Вызывает DifferingSubProperties.Push(DiffParameters.RootPath)
821   Завершает вызов без значения
824 Если (AValue == nullptr || BValue == nullptr)
826   Если (AValue != BValue)
828     Вызывает DifferingSubProperties.Push(DiffParameters.RootPath)
830   Завершает вызов без значения
833 Если (DiffParameters.ShouldIgnorePropertyPredicate && DiffParameters.ShouldIgnorePropertyPredicate(*AProperty))
836   Завершает вызов без значения
841 Объявляет — const FPropertySoftPath RootPath = DiffParameters.RootPath;
843 Если (DiffParameters.bShouldDiffArrayElements && AProperty->ArrayDim != 1)
847   Цикл — for (int32 I = 0; I < AProperty->ArrayDim; ++I)
849     Объявляет — int32 Offset = AProperty->GetElementSize() * I;
851     Записывает в DiffParameters.RootPath значение FPropertySoftPath(RootPath, I)
852     Записывает в DiffParameters.bShouldDiffArrayElements значение false
854     Объявляет — const void* CurAValue = reinterpret_cast<const void*>(reinterpret_cast<const uint8*>(AValue) + Offset);
855     Объявляет — const void* CurBValue = reinterpret_cast<const void*>(reinterpret_cast<const uint8*>(BValue) + Offset);
857     Вызывает IdenticalHelper(AProperty, BProperty, CurAValue, CurBValue, OwningOuterA, OwningOuterB, DiffParameters, DifferingSubProperties)
860   Завершает вызов без значения
863 Объявляет — const FStructProperty* APropAsStruct = CastField<FStructProperty>(AProperty);
864 Объявляет — const FArrayProperty* APropAsArray = CastField<FArrayProperty>(AProperty);
865 Объявляет — const FSetProperty* APropAsSet = CastField<FSetProperty>(AProperty);
866 Объявляет — const FMapProperty* APropAsMap = CastField<FMapProperty>(AProperty);
867 Объявляет — const FObjectProperty* APropAsObject = CastField<FObjectProperty>(AProperty);
868 Если (APropAsStruct != nullptr)
870   Объявляет — const FStructProperty* BPropAsStruct = CastFieldChecked<FStructProperty>(const_cast<FProperty*>(BProperty));
871   Если (BPropAsStruct->Struct == APropAsStruct->Struct)
873     Если (APropAsStruct->Struct->StructFlags & STRUCT_IdenticalNative)
876       Если (!AProperty->Identical(AValue, BValue, PPF_DeepComparison))
878         Вызывает DifferingSubProperties.Push(RootPath)
881     Иначе
884       Цикл — for (TFieldIterator<FProperty> PropertyIt(APropAsStruct->Struct); PropertyIt; ++PropertyIt)
886         Объявляет — const FProperty* StructProp = *PropertyIt;
888         Записывает в DiffParameters.RootPath значение FPropertySoftPath(RootPath, StructProp)
890         Объявляет — const void* SubValueA = StructProp->ContainerPtrToValuePtr<void>(AValue, 0);
891         Объявляет — const void* SubValueB = StructProp->ContainerPtrToValuePtr<void>(BValue, 0);
892         Вызывает IdenticalHelper(StructProp, StructProp, SubValueA, SubValueB, OwningOuterA, OwningOuterB, DiffParameters, DifferingSubProperties)
897   Иначе
899     Вызывает DifferingSubProperties.Push(RootPath)
902 Иначе
902   Если (APropAsArray != nullptr)
904     Объявляет — const FArrayProperty* BPropAsArray = CastFieldChecked<const FArrayProperty>(BProperty);
905     Если (BPropAsArray->Inner->GetClass() == APropAsArray->Inner->GetClass())
907       Объявляет — FScriptArrayHelper ArrayHelperA(APropAsArray, AValue);
908       Объявляет — FScriptArrayHelper ArrayHelperB(BPropAsArray, BValue);
911       Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArrayHelperA.Num() && ArrayIndex < ArrayHelperB.Num(); ArrayIndex++)
913         Записывает в DiffParameters.RootPath значение FPropertySoftPath(RootPath, ArrayIndex)
915         Объявляет — const void* SubValueA = ArrayHelperA.GetRawPtr(ArrayIndex);
916         Объявляет — const void* SubValueB = ArrayHelperB.GetRawPtr(ArrayIndex);
917         Вызывает IdenticalHelper(APropAsArray->Inner, BPropAsArray->Inner, SubValueA, SubValueB, OwningOuterA, OwningOuterB, DiffParameters, DifferingSubProperties)
922       Если (ArrayHelperA.Num() != ArrayHelperB.Num())
924         Вызывает DifferingSubProperties.Push(RootPath)
927     Иначе
929       Вызывает DifferingSubProperties.Push(RootPath)
932   Иначе
932     Если (APropAsSet != nullptr)
934       Объявляет — const FSetProperty* BPropAsSet = CastFieldChecked<const FSetProperty>(BProperty);
935       Если (BPropAsSet->ElementProp->GetClass() == APropAsSet->ElementProp->GetClass())
937         Объявляет — FScriptSetHelper SetHelperA(APropAsSet, AValue);
938         Объявляет — FScriptSetHelper SetHelperB(BPropAsSet, BValue);
940         Если (SetHelperA.Num() != SetHelperB.Num())
944           Вызывает DifferingSubProperties.Push(RootPath)
948         Объявляет — FScriptSetHelper::FIterator IteratorA(SetHelperA);
949         Объявляет — FScriptSetHelper::FIterator IteratorB(SetHelperB);
950         Цикл — for (; IteratorA && IteratorB; ++IteratorA, ++IteratorB)
952           Записывает в DiffParameters.RootPath значение FPropertySoftPath(RootPath, IteratorA.GetLogicalIndex())
954           Объявляет — const void* SubValueA = SetHelperA.GetElementPtr(IteratorA);
955           Объявляет — const void* SubValueB = SetHelperB.GetElementPtr(IteratorB);
956           Вызывает IdenticalHelper(APropAsSet->ElementProp, BPropAsSet->ElementProp, SubValueA, SubValueB, OwningOuterA, OwningOuterB, DiffParameters, DifferingSubProperties)
960       Иначе
962         Вызывает DifferingSubProperties.Push(RootPath)
965     Иначе
965       Если (APropAsMap != nullptr)
967         Объявляет — const FMapProperty* BPropAsMap = CastFieldChecked<const FMapProperty>(BProperty);
968         Если (APropAsMap->KeyProp->GetClass() == BPropAsMap->KeyProp->GetClass() && APropAsMap->ValueProp->GetClass() == BPropAsMap->ValueProp->GetClass())
970           Объявляет — FScriptMapHelper MapHelperA(APropAsMap, AValue);
971           Объявляет — FScriptMapHelper MapHelperB(BPropAsMap, BValue);
972           Если (MapHelperA.Num() != MapHelperB.Num())
976             Вызывает DifferingSubProperties.Push(RootPath)
979           Объявляет — FScriptMapHelper::FIterator IteratorA(MapHelperA);
980           Объявляет — FScriptMapHelper::FIterator IteratorB(MapHelperB);
981           Цикл — for (; IteratorA && IteratorB; ++IteratorA, ++IteratorB)
983             Объявляет — const FPropertySoftPath EntryIndexPath = FPropertySoftPath(RootPath, IteratorA.GetLogicalIndex());
985             Записывает в DiffParameters.RootPath значение FPropertySoftPath(EntryIndexPath, BPropAsMap->KeyProp)
986             Вызывает IdenticalHelper(APropAsMap->KeyProp, BPropAsMap->KeyProp, MapHelperA.GetKeyPtr(IteratorA), MapHelperB.GetKeyPtr(IteratorB), OwningOuterA, OwningOuterB, DiffParameters, DifferingSubProperties)
989             Записывает в DiffParameters.RootPath значение FPropertySoftPath(EntryIndexPath, BPropAsMap->ValueProp)
990             Вызывает IdenticalHelper(APropAsMap->ValueProp, BPropAsMap->ValueProp, MapHelperA.GetValuePtr(IteratorA), MapHelperB.GetValuePtr(IteratorB), OwningOuterA, OwningOuterB, DiffParameters, DifferingSubProperties)
994         Иначе
996           Вызывает DifferingSubProperties.Push(RootPath)
999       Иначе
999         Если (APropAsObject != nullptr)
1002           Если (AProperty->Identical(AValue, BValue, PPF_DeepComparison))
1004             Завершает вызов без значения
1007           Объявляет — const FObjectProperty* BPropAsObject = CastFieldChecked<const FObjectProperty>(BProperty);
1009           Объявляет — const UObject* A = *((const UObject* const*)AValue);
1010           Объявляет — const UObject* B = *((const UObject* const*)BValue);
1013           Если (A && B && A->GetClass() == B->GetClass() && OwningOuterA && OwningOuterB && A->IsIn(OwningOuterA) && B->IsIn(OwningOuterB))
1015             Объявляет — const UClass* AClass = A->GetClass();
1019             Если (AClass->HasAnyClassFlags(CLASS_EditInlineNew) && !AClass->IsChildOf(UActorComponent::StaticClass()))
1021               Цикл — for (TFieldIterator<FProperty> PropertyIt(AClass); PropertyIt; ++PropertyIt)
1023                 Объявляет — const FProperty* ClassProp = *PropertyIt;
1024                 Записывает в DiffParameters.RootPath значение FPropertySoftPath(RootPath, ClassProp)
1026                 Объявляет — const void* SubValueA = ClassProp->ContainerPtrToValuePtr<void>(A, 0);
1027                 Объявляет — const void* SubValueB = ClassProp->ContainerPtrToValuePtr<void>(B, 0);
1028                 Вызывает IdenticalHelper(ClassProp, ClassProp, SubValueA, SubValueB, OwningOuterA, OwningOuterB, DiffParameters, DifferingSubProperties)
1032             Иначе
1034               Объявляет — const FString PathA = A->GetPathName(OwningOuterA);
1035               Объявляет — const FString PathB = B->GetPathName(OwningOuterB);
1036               Если (PathA != PathB)
1038                 Вызывает DifferingSubProperties.Push(RootPath)
1042           Иначе
1044             Вызывает DifferingSubProperties.Push(RootPath)
1047         Иначе
1050           Если (AProperty->Identical(AValue, BValue, PPF_DeepComparison))
1052             Завершает вызов без значения
1055           Вызывает DifferingSubProperties.Push(RootPath)
```

<a id="sym-1123758"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1059 · function

```
bool DiffUtils::Identical(const FResolvedProperty & AProp,const FResolvedProperty & BProp,const FPropertySoftPath & RootPath,TArray<FPropertySoftPath> & DifferingProperties)
```

AST · строки 1059–1080

```
1061 Если ( AProp.Property == nullptr && BProp.Property == nullptr )
1063   Возвращает true
1065 Иначе
1065   Если ( AProp.Property == nullptr || BProp.Property == nullptr )
1067     Возвращает false
1070 Объявляет — const void* AValue = AProp.Property->ContainerPtrToValuePtr<void>(AProp.Object);
1071 Объявляет — const void* BValue = BProp.Property->ContainerPtrToValuePtr<void>(BProp.Object);
1077 Вызывает IdenticalHelper(AProp.Property, BProp.Property, AValue, BValue, nullptr, nullptr, FDiffParameters(RootPath), DifferingProperties)
1079 Возвращает DifferingProperties.Num() == 0
```

<a id="sym-1123759"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1082 · function

```
bool DiffUtils::Identical(const FResolvedProperty & AProp,const FResolvedProperty & BProp,const UObject * OwningOuterA,const UObject * OwningOuterB)
```

AST · строки 1082–1087

```
1085 Объявляет — TArray<FPropertySoftPath> DifferingProperties;
1086 Возвращает Identical(AProp, BProp, OwningOuterA, OwningOuterB, FDiffParameters{}, DifferingProperties)
```

<a id="sym-1123760"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1089 · function

```
bool DiffUtils::Identical(const FResolvedProperty & AProp,const FResolvedProperty & BProp,const UObject * OwningOuterA,const UObject * OwningOuterB,const FPropertySoftPath & RootPath,TArray<FPropertySoftPath> & DifferingProperties)
```

AST · строки 1089–1093

```
1092 Возвращает Identical(AProp, BProp, OwningOuterA, OwningOuterB, FDiffParameters(RootPath), DifferingProperties)
```

<a id="sym-1123761"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1095 · function

```
bool DiffUtils::Identical(const FResolvedProperty & AProp,const FResolvedProperty & BProp,const UObject * OwningOuterA,const UObject * OwningOuterB,FDiffParameters DiffParameters,TArray<FPropertySoftPath> & DifferingProperties)
```

AST · строки 1095–1115

```
1098 Если ( AProp.Property == nullptr && BProp.Property == nullptr )
1100   Возвращает true
1102 Иначе
1102   Если ( AProp.Property == nullptr || BProp.Property == nullptr )
1104     Возвращает false
1107 Объявляет — const void* AValue = AProp.Property->ContainerPtrToValuePtr<void>(AProp.Object);
1108 Объявляет — const void* BValue = BProp.Property->ContainerPtrToValuePtr<void>(BProp.Object);
1112 Вызывает IdenticalHelper(AProp.Property, BProp.Property, AValue, BValue, OwningOuterA, OwningOuterB, DiffParameters, DifferingProperties)
1114 Возвращает DifferingProperties.Num() == 0
```

<a id="sym-1123762"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1117 · function

```
bool DiffUtils::Identical(const TSharedPtr<IPropertyHandle> & PropertyHandleA,const TSharedPtr<IPropertyHandle> & PropertyHandleB,const TArray<TWeakObjectPtr<UObject>> & OwningOutersA,const TArray<TWeakObjectPtr<UObject>> & OwningOutersB)
```

AST · строки 1117–1122

```
1120 Объявляет — TArray<FPropertySoftPath> DifferingProperties;
1121 Возвращает Identical(DifferingProperties, PropertyHandleA, PropertyHandleB, OwningOutersA, OwningOutersB)
```

<a id="sym-1123763"></a>

## DiffUtils::Identical

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1124 · function

```
bool DiffUtils::Identical(TArray<FPropertySoftPath> & OutDifferingProperties,const TSharedPtr<IPropertyHandle> & PropertyHandleA,const TSharedPtr<IPropertyHandle> & PropertyHandleB,const TArray<TWeakObjectPtr<UObject>> & OwningOutersA,const TArray<TWeakObjectPtr<UObject>> & OwningOutersB)
```

AST · строки 1124–1225

```
1132 Объявляет — TArray<void*> ValuesA;
1133 Объявляет — TArray<void*> ValuesB;
1134 Вызывает PropertyHandleA->AccessRawData(ValuesA)
1135 Вызывает PropertyHandleB->AccessRawData(ValuesB)
1138 Объявляет — TArray<UObject*> HandleOutersA;
1139 Объявляет — TArray<UObject*> HandleOutersB;
1140 Если (OwningOutersA.IsEmpty())
1142   Вызывает PropertyHandleA->GetOuterObjects(HandleOutersA)
1144 Если (OwningOutersB.IsEmpty())
1146   Вызывает PropertyHandleB->GetOuterObjects(HandleOutersB)
1149 Если (!ensure(ValuesA.Num() == OwningOutersA.Num()))
1152   Возвращает false
1154 Если (!ensure(ValuesB.Num() == OwningOutersB.Num()))
1157   Возвращает false
1160 Объявляет — auto IsIdenticalAtIndex = [&](int32 IndexA, int32 IndexB) { const void* ValueA = ValuesA[IndexA]; const void* ValueB = ValuesB[IndexB]; const UObject* OwningOuterA = OwningOutersA.IsEmpty() ? HandleOutersA[IndexA] : OwningOutersA[IndexA].Get(); const UObject* OwningOuterB = OwningOutersB.IsEmpty() ? HandleOutersB[IndexB] : OwningOutersB[IndexB].Get(); if (!OwningOuterA || !OwningOuterB) { // objects were Garbage Collected! return !OwningOuterA && !OwningOuterB; } // note that we're not directly calling FProperty::Identical because sub-object properties should be weakly compared based on // their paths instead of their pointers or data FDiffParameters DiffParameters; DiffParameters.bShouldDiffArrayElements = false; IdenticalHelper(PropertyHandleA->GetProperty(), PropertyHandleB->GetProperty(), ValueA, ValueB, OwningOuterA, OwningOuterB, DiffParameters, OutDifferingProperties); return OutDifferingProperties.IsEmpty(); };
1185 Если (ValuesA.Num() == ValuesB.Num())
1188   Цикл — for (int32 I = 0; I < ValuesA.Num(); ++I)
1190     Если (!IsIdenticalAtIndex(I,I))
1192       Возвращает false
1196 Иначе
1196   Если (ValuesA.Num() == 1)
1199     Цикл — for (int32 I = 0; I < ValuesB.Num(); ++I)
1201       Если (!IsIdenticalAtIndex(0,I))
1203         Возвращает false
1207   Иначе
1207     Если (ValuesB.Num() == 1)
1210       Цикл — for (int32 I = 0; I < ValuesA.Num(); ++I)
1212         Если (!IsIdenticalAtIndex(I,0))
1214           Возвращает false
1218     Иначе
1221       Возвращает ensure(false)
1224 Возвращает true
```

<a id="sym-1123764"></a>

## DiffUtils::Identical::__anonc326a13f0602

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1161 · function

```
DiffUtils::Identical::__anonc326a13f0602(int32 IndexA, int32 IndexB)
```

Лямбда AST · строки 1161–1183

```
1160 Захват лямбды — [&]
1162 Объявляет — const void* ValueA = ValuesA[IndexA];
1163 Объявляет — const void* ValueB = ValuesB[IndexB];
1165 Объявляет — const UObject* OwningOuterA = OwningOutersA.IsEmpty() ? HandleOutersA[IndexA] : OwningOutersA[IndexA].Get();
1166 Объявляет — const UObject* OwningOuterB = OwningOutersB.IsEmpty() ? HandleOutersB[IndexB] : OwningOutersB[IndexB].Get();
1168 Если (!OwningOuterA || !OwningOuterB)
1171   Возвращает !OwningOuterA && !OwningOuterB
1176 Объявляет — FDiffParameters DiffParameters;
1177 Записывает в DiffParameters.bShouldDiffArrayElements значение false
1179 Вызывает IdenticalHelper(PropertyHandleA->GetProperty(), PropertyHandleB->GetProperty(), ValueA, ValueB, OwningOuterA, OwningOuterB, DiffParameters, OutDifferingProperties)
1182 Возвращает OutDifferingProperties.IsEmpty()
```

<a id="sym-1123765"></a>

## DiffUtils::GetVisiblePropertiesInOrderDeclared

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1227 · function

```
TArray<FPropertySoftPath> DiffUtils::GetVisiblePropertiesInOrderDeclared(const UStruct * ForStruct,const FPropertySoftPath & Scope)
```

AST · строки 1227–1248

```
1229 Объявляет — TArray<FPropertySoftPath> Ret;
1230 Если (ForStruct)
1232   Объявляет — TSet<FString> HiddenCategories = FEditorCategoryUtils::GetHiddenCategories(ForStruct);
1233   Цикл — for (TFieldIterator<FProperty> PropertyIt(ForStruct); PropertyIt; ++PropertyIt)
1235     Объявляет — FName CategoryName = FObjectEditorUtils::GetCategoryFName(*PropertyIt);
1236     Если (!HiddenCategories.Contains(CategoryName.ToString()))
1238       Если (PropertyIt->PropertyFlags&CPF_Edit)
1241         Объявляет — FPropertySoftPath NewPath(Scope, *PropertyIt);
1242         Вызывает Ret.Push(NewPath)
1247 Возвращает Ret
```

<a id="sym-1123766"></a>

## DiffUtils::ResolveAll

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1250 · function

```
TArray<FPropertyPath> DiffUtils::ResolveAll(const UObject * Object,const TArray<FPropertySoftPath> & InSoftProperties)
```

AST · строки 1250–1258

```
1252 Объявляет — TArray< FPropertyPath > Ret;
1253 Перебор — for (const auto& Path : InSoftProperties)
1255   Вызывает Ret.Push(Path.ResolvePath(Object))
1257 Возвращает Ret
```

<a id="sym-1123767"></a>

## DiffUtils::ResolveAll

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1260 · function

```
TArray<FPropertyPath> DiffUtils::ResolveAll(const UObject * Object,const TArray<FSingleObjectDiffEntry> & InDifferences)
```

AST · строки 1260–1268

```
1262 Объявляет — TArray< FPropertyPath > Ret;
1263 Перебор — for (const auto& Difference : InDifferences)
1265   Вызывает Ret.Push(Difference.Identifier.ResolvePath(Object))
1267 Возвращает Ret
```

<a id="sym-1123768"></a>

## DiffUtils::LoadPackageForDiff

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1270 · function

```
UPackage * DiffUtils::LoadPackageForDiff(const FPackagePath & InTempPackagePath,const FPackagePath & InOriginalPackagePath)
```

AST · строки 1270–1288

```
1273 Если (!FPackageName::IsTempPackage(InTempPackagePath.GetPackageName()))
1275   Возвращает LoadPackage(nullptr, *InTempPackagePath.GetPackageName(), LOAD_None)
1279 Объявляет — FLinkerInstancingContext Context;
1280 Если (!InOriginalPackagePath.GetLocalFullPath().IsEmpty())
1282   Вызывает Context.AddTag(ULevel::DontLoadExternalObjectsTag)
1283   Вызывает Context.AddPackageMapping(InOriginalPackagePath.GetPackageFName(), InTempPackagePath.GetPackageFName())
1286 Возвращает LoadPackage(nullptr, *InTempPackagePath.GetPackageName(), LOAD_ForDiff | LOAD_DisableCompileOnLoad | LOAD_DisableEngineVersionChecks, nullptr, &Context)
```

<a id="sym-1123769"></a>

## DiffUtils::LoadPackageForDiff

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1290 · function

```
UPackage * DiffUtils::LoadPackageForDiff(TSharedPtr<ISourceControlRevision> Revision)
```

AST · строки 1290–1301

```
1292 Объявляет — FString TempFileName;
1293 Если (Revision->Get(TempFileName))
1296   Объявляет — const FPackagePath TempPackagePath = FPackagePath::FromLocalPath(TempFileName);
1297   Объявляет — const FPackagePath OriginalPackagePath = FPackagePath::FromLocalPath(Revision->GetFilename());
1298   Возвращает LoadPackageForDiff(TempPackagePath, OriginalPackagePath)
1300 Возвращает nullptr
```

<a id="sym-1123770"></a>

## FBlueprintDifferenceTreeEntry::NoDifferencesEntry

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1303 · function

```
TSharedPtr<FBlueprintDifferenceTreeEntry> FBlueprintDifferenceTreeEntry::NoDifferencesEntry()
```

AST · строки 1303–1321

```
1308 Объявляет — const auto GenerateWidget = []() -> TSharedRef<SWidget> { return SNew(STextBlock) .ColorAndOpacity(FLinearColor(.7f, .7f, .7f)) .TextStyle(FAppStyle::Get(), TEXT("BlueprintDif.ItalicText")) .Text(NSLOCTEXT("FBlueprintDifferenceTreeEntry", "NoDifferencesLabel", "No differences detected...")); };
1316 Возвращает TSharedPtr<FBlueprintDifferenceTreeEntry>(new FBlueprintDifferenceTreeEntry( FOnDiffEntryFocused() , FGenerateDiffEntryWidget::CreateStatic(GenerateWidget) , TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> >() ) )
```

<a id="sym-1123771"></a>

## FBlueprintDifferenceTreeEntry::NoDifferencesEntry::__anonc326a13f0702

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1309 · function

```
TSharedRef<SWidget> FBlueprintDifferenceTreeEntry::NoDifferencesEntry::__anonc326a13f0702()
```

Лямбда AST · строки 1309–1314

```
1308 Захват лямбды — []
1310 Возвращает SNew(STextBlock) .ColorAndOpacity(FLinearColor(.7f, .7f, .7f)) .TextStyle(FAppStyle::Get(), TEXT("BlueprintDif.ItalicText")) .Text(NSLOCTEXT("FBlueprintDifferenceTreeEntry", "NoDifferencesLabel", "No differences detected..."))
```

<a id="sym-1123772"></a>

## FBlueprintDifferenceTreeEntry::UnknownDifferencesEntry

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1323 · function

```
TSharedPtr<FBlueprintDifferenceTreeEntry> FBlueprintDifferenceTreeEntry::UnknownDifferencesEntry()
```

AST · строки 1323–1339

```
1326 Объявляет — const auto GenerateWidget = []() -> TSharedRef<SWidget> { return SNew(STextBlock) .ColorAndOpacity(FLinearColor(.7f, .7f, .7f)) .TextStyle(FAppStyle::Get(), TEXT("BlueprintDif.ItalicText")) .Text(NSLOCTEXT("FBlueprintDifferenceTreeEntry", "BlueprintTypeNotSupported", "Warning: Detecting differences in this Blueprint type specific data is not yet supported...")); };
1334 Возвращает TSharedPtr<FBlueprintDifferenceTreeEntry>(new FBlueprintDifferenceTreeEntry( FOnDiffEntryFocused() , FGenerateDiffEntryWidget::CreateStatic(GenerateWidget) , TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> >() ))
```

<a id="sym-1123773"></a>

## FBlueprintDifferenceTreeEntry::UnknownDifferencesEntry::__anonc326a13f0802

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1327 · function

```
TSharedRef<SWidget> FBlueprintDifferenceTreeEntry::UnknownDifferencesEntry::__anonc326a13f0802()
```

Лямбда AST · строки 1327–1332

```
1326 Захват лямбды — []
1328 Возвращает SNew(STextBlock) .ColorAndOpacity(FLinearColor(.7f, .7f, .7f)) .TextStyle(FAppStyle::Get(), TEXT("BlueprintDif.ItalicText")) .Text(NSLOCTEXT("FBlueprintDifferenceTreeEntry", "BlueprintTypeNotSupported", "Warning: Detecting differences in this Blueprint type specific data is not yet supported..."))
```

<a id="sym-1123774"></a>

## FBlueprintDifferenceTreeEntry::CreateCategoryEntry

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1341 · function

```
TSharedPtr<FBlueprintDifferenceTreeEntry> FBlueprintDifferenceTreeEntry::CreateCategoryEntry(const FText & LabelText,const FText & ToolTipText,FOnDiffEntryFocused FocusCallback,const TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & Children,bool bHasDifferences)
```

AST · строки 1341–1356

```
1343 Объявляет — const auto CreateDefaultsRootEntry = [](FText LabelText, FText ToolTipText, FLinearColor Color) -> TSharedRef<SWidget> { return SNew(STextBlock) .ToolTipText(ToolTipText) .ColorAndOpacity(Color) .Text(LabelText); };
1351 Возвращает TSharedPtr<FBlueprintDifferenceTreeEntry>(new FBlueprintDifferenceTreeEntry( FocusCallback , FGenerateDiffEntryWidget::CreateStatic(CreateDefaultsRootEntry, LabelText, ToolTipText, DiffViewUtils::LookupColor(bHasDifferences)) , Children ))
```

<a id="sym-1123775"></a>

## FBlueprintDifferenceTreeEntry::CreateCategoryEntry::__anonc326a13f0902

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1344 · function

```
TSharedRef<SWidget> FBlueprintDifferenceTreeEntry::CreateCategoryEntry::__anonc326a13f0902(FText LabelText, FText ToolTipText, FLinearColor Color)
```

Лямбда AST · строки 1344–1349

```
1343 Захват лямбды — []
1345 Возвращает SNew(STextBlock) .ToolTipText(ToolTipText) .ColorAndOpacity(Color) .Text(LabelText)
```

<a id="sym-1123776"></a>

## FBlueprintDifferenceTreeEntry::CreateCategoryEntryForMerge

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1358 · function

```
TSharedPtr<FBlueprintDifferenceTreeEntry> FBlueprintDifferenceTreeEntry::CreateCategoryEntryForMerge(const FText & LabelText,const FText & ToolTipText,FOnDiffEntryFocused FocusCallback,const TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & Children,bool bHasRemoteDifferences,bool bHasLocalDifferences,bool bHasConflicts)
```

AST · строки 1358–1381

```
1360 Объявляет — const auto CreateDefaultsRootEntry = [](FText LabelText, FText ToolTipText, bool bInHasRemoteDifferences, bool bInHasLocalDifferences, bool bInHasConflicts) -> TSharedRef<SWidget> { const FLinearColor BaseColor = DiffViewUtils::LookupColor(bInHasRemoteDifferences || bInHasLocalDifferences, bInHasConflicts); return SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .ToolTipText(ToolTipText) .ColorAndOpacity(BaseColor) .Text(LabelText) ] + DiffViewUtils::Box(true, DiffViewUtils::LookupColor(bInHasRemoteDifferences, bInHasConflicts)) + DiffViewUtils::Box(true, BaseColor) + DiffViewUtils::Box(true, DiffViewUtils::LookupColor(bInHasLocalDifferences, bInHasConflicts)); };
1376 Возвращает TSharedPtr<FBlueprintDifferenceTreeEntry>(new FBlueprintDifferenceTreeEntry( FocusCallback , FGenerateDiffEntryWidget::CreateStatic(CreateDefaultsRootEntry, LabelText, ToolTipText, bHasRemoteDifferences, bHasLocalDifferences, bHasConflicts) , Children ))
```

<a id="sym-1123777"></a>

## FBlueprintDifferenceTreeEntry::CreateCategoryEntryForMerge::__anonc326a13f0a02

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1361 · function

```
TSharedRef<SWidget> FBlueprintDifferenceTreeEntry::CreateCategoryEntryForMerge::__anonc326a13f0a02(FText LabelText, FText ToolTipText, bool bInHasRemoteDifferences, bool bInHasLocalDifferences, bool bInHasConflicts)
```

Лямбда AST · строки 1361–1374

```
1360 Захват лямбды — []
1362 Объявляет — const FLinearColor BaseColor = DiffViewUtils::LookupColor(bInHasRemoteDifferences || bInHasLocalDifferences, bInHasConflicts);
1363 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .ToolTipText(ToolTipText) .ColorAndOpacity(BaseColor) .Text(LabelText) ] + DiffViewUtils::Box(true, DiffViewUtils::LookupColor(bInHasRemoteDifferences, bInHasConflicts)) + DiffViewUtils::Box(true, BaseColor) + DiffViewUtils::Box(true, DiffViewUtils::LookupColor(bInHasLocalDifferences, bInHasConflicts))
```

<a id="sym-1123778"></a>

## DiffTreeView::CreateTreeView

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1383 · function

```
TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> DiffTreeView::CreateTreeView(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> * DifferencesList)
```

AST · строки 1383–1411

```
1385 Объявляет — const auto RowGenerator = [](TSharedPtr< FBlueprintDifferenceTreeEntry > Entry, const TSharedRef<STableViewBase>& Owner) -> TSharedRef< ITableRow > { return SNew(STableRow<TSharedPtr<FBlueprintDifferenceTreeEntry> >, Owner) [ Entry->GenerateWidget.Execute() ]; };
1393 Объявляет — const auto ChildrenAccessor = [](TSharedPtr<FBlueprintDifferenceTreeEntry> InTreeItem, TArray< TSharedPtr< FBlueprintDifferenceTreeEntry > >& OutChildren) { OutChildren = InTreeItem->Children; };
1398 Объявляет — const auto Selector = [](TSharedPtr<FBlueprintDifferenceTreeEntry> InTreeItem, ESelectInfo::Type Type) { if (InTreeItem.IsValid()) { InTreeItem->OnFocus.ExecuteIfBound(); } };
1406 Возвращает SNew(STreeView< TSharedPtr< FBlueprintDifferenceTreeEntry > >) .OnGenerateRow(STreeView< TSharedPtr< FBlueprintDifferenceTreeEntry > >::FOnGenerateRow::CreateStatic(RowGenerator)) .OnGetChildren(STreeView< TSharedPtr< FBlueprintDifferenceTreeEntry > >::FOnGetChildren::CreateStatic(ChildrenAccessor)) .OnSelectionChanged(STreeView< TSharedPtr< FBlueprintDifferenceTreeEntry > >::FOnSelectionChanged::CreateStatic(Selector)) .TreeItemsSource(DifferencesList)
```

<a id="sym-1123779"></a>

## DiffTreeView::CreateTreeView::__anonc326a13f0b02

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1386 · function

```
TSharedRef<ITableRow> DiffTreeView::CreateTreeView::__anonc326a13f0b02(TSharedPtr< FBlueprintDifferenceTreeEntry > Entry, const TSharedRef<STableViewBase>& Owner)
```

Лямбда AST · строки 1386–1391

```
1385 Захват лямбды — []
1387 Возвращает SNew(STableRow<TSharedPtr<FBlueprintDifferenceTreeEntry> >, Owner) [ Entry->GenerateWidget.Execute() ]
```

<a id="sym-1123780"></a>

## DiffTreeView::CreateTreeView::__anonc326a13f0c02

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1394 · function

```
DiffTreeView::CreateTreeView::__anonc326a13f0c02(TSharedPtr<FBlueprintDifferenceTreeEntry> InTreeItem, TArray< TSharedPtr< FBlueprintDifferenceTreeEntry > >& OutChildren)
```

Лямбда AST · строки 1394–1396

```
1393 Захват лямбды — []
1395 Записывает в OutChildren значение InTreeItem->Children
```

<a id="sym-1123781"></a>

## DiffTreeView::CreateTreeView::__anonc326a13f0d02

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1399 · function

```
DiffTreeView::CreateTreeView::__anonc326a13f0d02(TSharedPtr<FBlueprintDifferenceTreeEntry> InTreeItem, ESelectInfo::Type Type)
```

Лямбда AST · строки 1399–1404

```
1398 Захват лямбды — []
1400 Если (InTreeItem.IsValid())
1402   Вызывает InTreeItem->OnFocus.ExecuteIfBound()
```

<a id="sym-1123782"></a>

## DiffTreeView::CurrentDifference

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1413 · function

```
int32 DiffTreeView::CurrentDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences)
```

AST · строки 1413–1431

```
1415 Объявляет — auto SelectedItems = TreeView->GetSelectedItems();
1416 Если (SelectedItems.Num() == 0)
1418   Возвращает INDEX_NONE
1421 Цикл — for (int32 Iter = 0; Iter < SelectedItems.Num(); ++Iter)
1423   Объявляет — int32 Index = Differences.Find(SelectedItems[Iter]);
1424   Если (Index != INDEX_NONE)
1426     Возвращает Index
1430 Возвращает INDEX_NONE
```

<a id="sym-1123783"></a>

## DiffTreeView::HighlightNextDifference

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1433 · function

```
void DiffTreeView::HighlightNextDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & RootDifferences)
```

AST · строки 1433–1450

```
1435 Объявляет — int32 CurrentIndex = CurrentDifference(TreeView, Differences);
1437 Объявляет — auto Next = Differences[CurrentIndex + 1];
1439 Перебор — for (auto& Test : RootDifferences)
1441   Если (Test->Children.Contains(Next))
1443     Вызывает TreeView->SetItemExpansion(Test, true)
1444     Выходит из ближайшего цикла или switch — break;
1448 Вызывает TreeView->SetSelection(Next)
1449 Вызывает TreeView->RequestScrollIntoView(Next)
```

<a id="sym-1123784"></a>

## DiffTreeView::HighlightPrevDifference

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1452 · function

```
void DiffTreeView::HighlightPrevDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & RootDifferences)
```

AST · строки 1452–1469

```
1454 Объявляет — int32 CurrentIndex = CurrentDifference(TreeView, Differences);
1456 Объявляет — auto Prev = Differences[CurrentIndex - 1];
1458 Перебор — for (auto& Test : RootDifferences)
1460   Если (Test->Children.Contains(Prev))
1462     Вызывает TreeView->SetItemExpansion(Test, true)
1463     Выходит из ближайшего цикла или switch — break;
1467 Вызывает TreeView->SetSelection(Prev)
1468 Вызывает TreeView->RequestScrollIntoView(Prev)
```

<a id="sym-1123785"></a>

## DiffTreeView::HasNextDifference

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1471 · function

```
bool DiffTreeView::HasNextDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences)
```

AST · строки 1471–1475

```
1473 Объявляет — int32 CurrentIndex = CurrentDifference(TreeView, Differences);
1474 Возвращает Differences.IsValidIndex(CurrentIndex + 1)
```

<a id="sym-1123786"></a>

## DiffTreeView::HasPrevDifference

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1477 · function

```
bool DiffTreeView::HasPrevDifference(TSharedRef<STreeView<TSharedPtr<FBlueprintDifferenceTreeEntry>>> TreeView,const TArray<TSharedPtr<class FBlueprintDifferenceTreeEntry>> & Differences)
```

AST · строки 1477–1481

```
1479 Объявляет — int32 CurrentIndex = CurrentDifference(TreeView, Differences);
1480 Возвращает Differences.IsValidIndex(CurrentIndex - 1)
```

<a id="sym-1123787"></a>

## DiffViewUtils::LookupColor

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1483 · function

```
FLinearColor DiffViewUtils::LookupColor(bool bDiffers,bool bConflicts)
```

AST · строки 1483–1497

```
1485 Если ( bConflicts )
1487   Возвращает DiffViewUtils::Conflicting()
1489 Иначе
1489   Если ( bDiffers )
1491     Возвращает DiffViewUtils::Differs()
1493   Иначе
1495     Возвращает DiffViewUtils::Identical()
```

<a id="sym-1123788"></a>

## DiffViewUtils::Differs

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1499 · function

```
FLinearColor DiffViewUtils::Differs()
```

Возвращает результат FLinearColor с аргументами 0.85f,0.71f,0.25f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1499–1503

```
1502 Возвращает FLinearColor(0.85f,0.71f,0.25f)
```

<a id="sym-1123789"></a>

## DiffViewUtils::Identical

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1505 · function

```
FLinearColor DiffViewUtils::Identical()
```

AST · строки 1505–1509

```
1507 Объявляет — const static FLinearColor ForegroundColor = FAppStyle::GetColor("Graph.ForegroundColor");
1508 Возвращает ForegroundColor
```

<a id="sym-1123790"></a>

## DiffViewUtils::Missing

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1511 · function

```
FLinearColor DiffViewUtils::Missing()
```

Возвращает результат FLinearColor с аргументами 0.3f,0.3f,1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1511–1515

```
1514 Возвращает FLinearColor(0.3f,0.3f,1.f)
```

<a id="sym-1123791"></a>

## DiffViewUtils::Conflicting

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1517 · function

```
FLinearColor DiffViewUtils::Conflicting()
```

Возвращает результат FLinearColor с аргументами 1.0f,0.2f,0.3f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1517–1521

```
1520 Возвращает FLinearColor(1.0f,0.2f,0.3f)
```

<a id="sym-1123792"></a>

## DiffViewUtils::PropertyDiffMessage

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1523 · function

```
FText DiffViewUtils::PropertyDiffMessage(FSingleObjectDiffEntry Difference,FText ObjectName)
```

AST · строки 1523–1540

```
1525 Объявляет — FText Message;
1526 Объявляет — FString PropertyName = Difference.Identifier.ToDisplayName();
1527 Выбор ветви — switch (Difference.DiffType)
1529   Ветка EPropertyDiffType::PropertyAddedToA
1530     Записывает в Message значение FText::Format(NSLOCTEXT("DiffViewUtils", "PropertyValueChange_Removed", "{0} removed from {1}"), FText::FromString(PropertyName), ObjectName)
1531     Выходит из ближайшего цикла или switch — break;
1532   Ветка EPropertyDiffType::PropertyAddedToB
1533     Записывает в Message значение FText::Format(NSLOCTEXT("DiffViewUtils", "PropertyValueChange_Added", "{0} added to {1}"), FText::FromString(PropertyName), ObjectName)
1534     Выходит из ближайшего цикла или switch — break;
1535   Ветка EPropertyDiffType::PropertyValueChanged
1536     Записывает в Message значение FText::Format(NSLOCTEXT("DiffViewUtils", "PropertyValueChange", "{0} changed value in {1}"), FText::FromString(PropertyName), ObjectName)
1537     Выходит из ближайшего цикла или switch — break;
1539 Возвращает Message
```

<a id="sym-1123793"></a>

## DiffViewUtils::SCSDiffMessage

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1542 · function

```
FText DiffViewUtils::SCSDiffMessage(const FSCSDiffEntry & Difference,FText ObjectName)
```

AST · строки 1542–1571

```
1544 Объявляет — const FText NodeName = FText::FromName(Difference.TreeIdentifier.Name);
1545 Объявляет — FText Text;
1546 Выбор ветви — switch (Difference.DiffType)
1548   Ветка ETreeDiffType::NODE_ADDED
1549     Записывает в Text значение FText::Format(NSLOCTEXT("DiffViewUtils", "NodeAdded", "Added Node {0} to {1}"), NodeName, ObjectName)
1550     Выходит из ближайшего цикла или switch — break;
1551   Ветка ETreeDiffType::NODE_REMOVED
1552     Записывает в Text значение FText::Format(NSLOCTEXT("DiffViewUtils", "NodeRemoved", "Removed Node {0} from {1}"), NodeName, ObjectName)
1553     Выходит из ближайшего цикла или switch — break;
1554   Ветка ETreeDiffType::NODE_TYPE_CHANGED
1555     Записывает в Text значение FText::Format(NSLOCTEXT("DiffViewUtils", "NodeTypeChanged", "Node {0} changed type in {1}"), NodeName, ObjectName)
1556     Выходит из ближайшего цикла или switch — break;
1557   Ветка ETreeDiffType::NODE_PROPERTY_CHANGED
1558     Записывает в Text значение FText::Format(NSLOCTEXT("DiffViewUtils", "NodePropertyChanged", "{0} on {1}"), DiffViewUtils::PropertyDiffMessage(Difference.PropertyDiff, NodeName), ObjectName)
1559     Выходит из ближайшего цикла или switch — break;
1560   Ветка ETreeDiffType::NODE_MOVED
1561     Записывает в Text значение FText::Format(NSLOCTEXT("DiffViewUtils", "NodeMoved", "Moved Node {0} in {1}"), NodeName, ObjectName)
1562     Выходит из ближайшего цикла или switch — break;
1563   Ветка ETreeDiffType::NODE_CORRUPTED
1564     Записывает в Text значение FText::Format(NSLOCTEXT("DiffViewUtils", "NodeCorrupted", "Node {0} in {1} has corrupt outer - must be recreated"), NodeName, ObjectName)
1565     Выходит из ближайшего цикла или switch — break;
1566   Ветка ETreeDiffType::NODE_FIXED
1567     Записывает в Text значение FText::Format(NSLOCTEXT("DiffViewUtils", "NodeFixed", "Node {0} in {1} has been recreated to correct outer"), NodeName, ObjectName)
1568     Выходит из ближайшего цикла или switch — break;
1570 Возвращает Text
```

<a id="sym-1123794"></a>

## DiffViewUtils::GetPanelLabel

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1573 · function

```
FText DiffViewUtils::GetPanelLabel(const UObject * Asset,const FRevisionInfo & Revision,FText Label)
```

AST · строки 1573–1628

```
1575 Если ( !Asset )
1577   Возвращает NSLOCTEXT("DiffViewUtils", "NoBlueprint", "None" )
1580 Если ( !Revision.Revision.IsEmpty() )
1582   Объявляет — FText RevisionData;
1584   Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
1586     Записывает в RevisionData значение FText::Format(NSLOCTEXT("DiffViewUtils", "RevisionData", "Revision {0} - CL {1} - {2}") , FText::FromString(Revision.Revision) , FText::AsNumber(Revision.Changelist, &FNumberFormattingOptions::DefaultNoGrouping()) , FText::AsDateTime(Revision.Date))
1591   Иначе
1593     Записывает в RevisionData значение FText::Format(NSLOCTEXT("DiffViewUtils", "RevisionDataNoChangelist", "Revision {0} - {1}") , FText::FromString(Revision.Revision) , FText::AsDateTime(Revision.Date))
1598   Если (Label.IsEmpty())
1600     Возвращает FText::Format(NSLOCTEXT("DiffViewUtils", "RevisionLabelTwoLines", "{0}\n{1}") , FText::FromString(Asset->GetName()) , RevisionData)
1604   Иначе
1606     Возвращает FText::Format(NSLOCTEXT("DiffViewUtils", "RevisionLabel", "{0}\n{1}\n{2}") , Label , FText::FromString(Asset->GetName()) , RevisionData)
1612 Иначе
1614   Если (Label.IsEmpty())
1616     Возвращает FText::Format(NSLOCTEXT("DiffViewUtils", "RevisionLabelTwoLines", "{0}\n{1}") , FText::FromString(Asset->GetName()) , NSLOCTEXT("DiffViewUtils", "LocalRevisionLabel", "Local Revision"))
1620   Иначе
1622     Возвращает FText::Format(NSLOCTEXT("DiffViewUtils", "RevisionLabel", "{0}\n{1}\n{2}") , Label , FText::FromString(Asset->GetName()) , NSLOCTEXT("DiffViewUtils", "LocalRevisionLabel", "Local Revision"))
```

<a id="sym-1123795"></a>

## DiffViewUtils::Box

Source/Editor/UnrealEd/Private/DiffUtils.cpp, строка 1630 · function

```
SHorizontalBox::FSlot::FSlotArguments DiffViewUtils::Box(bool bIsPresent,FLinearColor Color)
```

AST · строки 1630–1642

```
1632 Возвращает MoveTemp(SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0.5f, 0.f) [ SNew(SImage) .ColorAndOpacity(Color) .Image(bIsPresent ? FAppStyle::GetBrush("BlueprintDif.HasGraph") : FAppStyle::GetBrush("BlueprintDif.MissingGraph")) ])
```

<a id="sym-1123796"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 15 · function

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(const FAssetData & InAssetData,TScriptInterface<IAssetFactoryInterface> AssetFactory)
```

AST · строки 15–20

```
17 Объявляет — TArray<FAssetData> AssetDataArray;
18 Вызывает AssetDataArray.Emplace(InAssetData)
19 Возвращает New(MoveTemp(AssetDataArray), TArray<FString>(), AssetFactory)
```

<a id="sym-1123797"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 22 · function

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FAssetData> InAssetData,TScriptInterface<IAssetFactoryInterface> AssetFactory)
```

AST · строки 22–25

```
24 Возвращает New(MoveTemp(InAssetData), TArray<FString>(), AssetFactory)
```

<a id="sym-1123798"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 27 · function

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(FString InAssetPath)
```

AST · строки 27–32

```
29 Объявляет — TArray<FString> AssetPathsArray;
30 Вызывает AssetPathsArray.Emplace(MoveTemp(InAssetPath))
31 Возвращает New(TArray<FAssetData>(), MoveTemp(AssetPathsArray), nullptr)
```

<a id="sym-1123799"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 34 · function

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FString> InAssetPaths)
```

AST · строки 34–37

```
36 Возвращает New(TArray<FAssetData>(), MoveTemp(InAssetPaths), nullptr)
```

<a id="sym-1123800"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 39 · function

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FAssetData> InAssetData,TArray<FString> InAssetPaths,TScriptInterface<IAssetFactoryInterface> AssetFactory)
```

AST · строки 39–47

```
41 Объявляет — TSharedRef<FAssetDragDropOp> Operation = MakeShared<FAssetDragDropOp>();
43 Вызывает Operation->Init(MoveTemp(InAssetData), MoveTemp(InAssetPaths), AssetFactory)
45 Вызывает Operation->Construct()
46 Возвращает Operation
```

<a id="sym-1123801"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 49 · function

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(const FAssetData & InAssetData,UActorFactory * ActorFactory)
```

AST · строки 49–52

```
51 Возвращает New(InAssetData, TScriptInterface<IAssetFactoryInterface>(ActorFactory))
```

<a id="sym-1123802"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 54 · function

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FAssetData> InAssetData,UActorFactory * ActorFactory)
```

AST · строки 54–57

```
56 Возвращает New(InAssetData, TScriptInterface<IAssetFactoryInterface>(ActorFactory))
```

<a id="sym-1123803"></a>

## FAssetDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 59 · function

```
TSharedRef<FAssetDragDropOp> FAssetDragDropOp::New(TArray<FAssetData> InAssetData,TArray<FString> InAssetPaths,UActorFactory * ActorFactory)
```

AST · строки 59–62

```
61 Возвращает New(InAssetData, InAssetPaths, TScriptInterface<IAssetFactoryInterface>(ActorFactory))
```

<a id="sym-1123804"></a>

## FAssetDragDropOp::GetActorFactory

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 64 · function

```
UActorFactory * FAssetDragDropOp::GetActorFactory() const
```

AST · строки 64–67

```
66 Возвращает Cast<UActorFactory>(AssetFactory.GetObject())
```

<a id="sym-1123805"></a>

## FAssetDragDropOp::GetAssetFactory

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 69 · function

```
TScriptInterface<IAssetFactoryInterface> FAssetDragDropOp::GetAssetFactory() const
```

Возвращает результат AssetFactory.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает AssetFactory.GetObject()
```

<a id="sym-1123806"></a>

## FAssetDragDropOp::~FAssetDragDropOp

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 74 · function

```
FAssetDragDropOp::~FAssetDragDropOp()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1123807"></a>

## FAssetDragDropOp::GetDefaultDecorator

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 78 · function

```
TSharedPtr<SWidget> FAssetDragDropOp::GetDefaultDecorator() const
```

AST · строки 78–300

```
80 Объявляет — const int32 TotalCount = GetTotalCount();
82 Объявляет — TSharedPtr<SWidget> ThumbnailWidget;
83 Если (CustomThumbnailWidget.IsSet())
85   Записывает в ThumbnailWidget значение CustomThumbnailWidget.Get()
87 Иначе
87   Если (AssetThumbnail.IsValid())
89     Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
91       Объявляет — FAssetThumbnailConfig AssetThumbnailConfig;
92       Записывает в AssetThumbnailConfig.ShowAssetColor значение true
93       Записывает в AssetThumbnailConfig.BorderPadding значение FMargin(1.f)
94       Записывает в AssetThumbnailConfig.AssetBorderImageOverride значение FAppStyle::GetBrush("ContentBrowser.ThumbnailDragDropBackground")
95       Записывает в ThumbnailWidget значение AssetThumbnail->MakeThumbnailWidget(AssetThumbnailConfig)
97     Иначе
99       Записывает в ThumbnailWidget значение AssetThumbnail->MakeThumbnailWidget()
102   Иначе
102     Если (HasFolders())
104       Записывает в ThumbnailWidget значение SNew(SImage) .Image(FAppStyle::GetBrush("ContentBrowser.ListViewFolderIcon")) .ColorAndOpacity(FLinearColor::Gray)
108     Иначе
110       Записывает в ThumbnailWidget значение SNew(SImage) .Image(FAppStyle::GetDefaultBrush())
115 Объявляет — const FSlateBrush* SubTypeBrush = FAppStyle::GetDefaultBrush();
116 Объявляет — FLinearColor SubTypeColor = FLinearColor::White;
117 Если (AssetThumbnail.IsValid() && HasFolders())
119   Записывает в SubTypeBrush значение FAppStyle::GetBrush("ContentBrowser.AssetTreeFolderClosed")
120   Записывает в SubTypeColor значение FLinearColor::Gray
122 Иначе
122   Если (AssetFactory.IsValid() && HasFiles())
125     Если (UActorFactory* ActorFactory = Cast<UActorFactory>(AssetFactory.GetObject()))
127       Объявляет — AActor* DefaultActor = ActorFactory->GetDefaultActor(AssetData[0]);
128       Записывает в SubTypeBrush значение FClassIconFinder::FindIconForActor(DefaultActor)
132 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
134   Объявляет — static const FMargin AssetNumberSlotMargin = FMargin(6, 0, 0, 6);
135   Объявляет — static constexpr int32 OverlayMinOrFixedSize = 16.f;
137   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ContentBrowser.DragDropBackground")) .Padding(0.f) [ SNew(SHorizontalBox) // Left slot is for the thumbnail +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(ThumbnailSize) .HeightOverride(ThumbnailSize) [ SNew(SOverlay) +SOverlay::Slot() [ ThumbnailWidget.ToSharedRef() ] +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .Padding(AssetNumberSlotMargin) [ SNew(SBox) .MinDesiredWidth(OverlayMinOrFixedSize) .HeightOverride(OverlayMinOrFixedSize) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ContentBrowser.DragDropAssetNumbersBorder")) .Visibility(TotalCount > 1 ? EVisibility::Visible : EVisibility::Collapsed) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("AssetThumbnail.StatusOverflowFont")) .Text(FText::Format(NSLOCTEXT("AssetDragDropOp", "AssetDragAndDropNumber", "+{0}"), FText::AsNumber(TotalCount))) ] ] ] ] ] // Right slot is for optional tooltip +SHorizontalBox::Slot() .Padding(8.f, 0.f, 0.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(80.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.0f, 0.f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &FAssetDragDropOp::GetIcon) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,8,0) .VAlign(VAlign_Center) [ SNew(STextBlock) .WrapTextAt(800.f) .Text(this, &FAssetDragDropOp::GetDecoratorText) ] ] ] ]
216 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ContentBrowser.AssetDragDropTooltipBackground")) .Content() [ SNew(SHorizontalBox) // Left slot is for the thumbnail +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(static_cast<float>(ThumbnailSize)) .HeightOverride(static_cast<float>(ThumbnailSize)) .Content() [ SNew(SOverlay) +SOverlay::Slot() [ ThumbnailWidget.ToSharedRef() ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) .Padding(FMargin(0, 4, 0, 0)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Visibility(TotalCount > 1 ? EVisibility::Visible : EVisibility::Collapsed) .Content() [ SNew(STextBlock) .Text(FText::AsNumber(TotalCount)) ] ] +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(FMargin(4, 4)) [ SNew(SImage) .Image(SubTypeBrush) .Visibility(SubTypeBrush != FAppStyle::GetDefaultBrush() ? EVisibility::Visible : EVisibility::Collapsed) .ColorAndOpacity(SubTypeColor) ] ] ] // Right slot is for optional tooltip +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(80.0f) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &FAssetDragDropOp::GetIcon) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0,0,3,0) .VAlign(VAlign_Center) [ SNew(STextBlock) .WrapTextAt(800.f) .Text(this, &FAssetDragDropOp::GetDecoratorText) ] ] ] ]
```

<a id="sym-1123808"></a>

## FAssetDragDropOp::GetDecoratorText

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 302 · function

```
FText FAssetDragDropOp::GetDecoratorText() const
```

AST · строки 302–317

```
304 Если (CurrentHoverText.IsEmpty())
306   Объявляет — const int32 TotalCount = GetTotalCount();
307   Если (TotalCount > 0)
309     Объявляет — const FText FirstItemText = GetFirstItemText();
310     Возвращает (TotalCount == 1) ? FirstItemText : FText::Format(NSLOCTEXT("ContentBrowser", "AssetDragDropOpDescriptionMulti", "'{0}' and {1} {1}|plural(one=other,other=others)"), FirstItemText, TotalCount - 1)
316 Возвращает CurrentHoverText
```

<a id="sym-1123809"></a>

## FAssetDragDropOp::Init

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 319 · function

```
void FAssetDragDropOp::Init(TArray<FAssetData> InAssetData,TArray<FString> InAssetPaths,TScriptInterface<IAssetFactoryInterface> InAssetFactory)
```

AST · строки 319–336

```
321 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
322 Записывает в ThumbnailSize значение 64
324 Записывает в AssetData значение MoveTemp(InAssetData)
325 Записывает в AssetPaths значение MoveTemp(InAssetPaths)
326 Записывает в AssetFactory значение InAssetFactory
330 Перебор — for (FAssetData& Data : AssetData)
332   Вызывает Data.GetAsset({ ULevel::LoadAllExternalObjectsTag })
335 Вызывает InitThumbnail()
```

<a id="sym-1123810"></a>

## FAssetDragDropOp::Init

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 338 · function

```
void FAssetDragDropOp::Init(TArray<FAssetData> InAssetData,TArray<FString> InAssetPaths,UActorFactory * InActorFactory)
```

AST · строки 338–341

```
340 Вызывает Init(InAssetData, InAssetPaths, TScriptInterface<IAssetFactoryInterface>(InActorFactory))
```

<a id="sym-1123811"></a>

## FAssetDragDropOp::InitThumbnail

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 343 · function

```
void FAssetDragDropOp::InitThumbnail()
```

AST · строки 343–356

```
345 Если (AssetData.Num() > 0 && ThumbnailSize > 0)
351   Записывает в AssetThumbnail значение MakeShared<FAssetThumbnail>(AssetData[0], ThumbnailSize, ThumbnailSize, UThumbnailManager::Get().GetSharedThumbnailPool())
354   Вызывает AssetThumbnail->GetViewportRenderTargetTexture()
```

<a id="sym-1123812"></a>

## FAssetDragDropOp::HasFiles

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 358 · function

```
bool FAssetDragDropOp::HasFiles() const
```

AST · строки 358–361

```
360 Возвращает AssetData.Num() > 0
```

<a id="sym-1123813"></a>

## FAssetDragDropOp::HasFolders

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 363 · function

```
bool FAssetDragDropOp::HasFolders() const
```

AST · строки 363–366

```
365 Возвращает AssetPaths.Num() > 0
```

<a id="sym-1123814"></a>

## FAssetDragDropOp::GetTotalCount

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 368 · function

```
int32 FAssetDragDropOp::GetTotalCount() const
```

AST · строки 368–371

```
370 Возвращает AssetData.Num() + AssetPaths.Num()
```

<a id="sym-1123815"></a>

## FAssetDragDropOp::GetFirstItemText

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 373 · function

```
FText FAssetDragDropOp::GetFirstItemText() const
```

AST · строки 373–386

```
375 Если (AssetData.Num() > 0)
377   Возвращает FText::FromName(AssetData[0].AssetName)
380 Если (AssetPaths.Num() > 0)
382   Возвращает FText::FromString(AssetPaths[0])
385 Возвращает FText::GetEmpty()
```

<a id="sym-1123816"></a>

## FAssetDragDropOp::SetCustomThumbnailWidget

Source/Editor/UnrealEd/Private/DragAndDrop/AssetDragDropOp.cpp, строка 388 · function

```
void FAssetDragDropOp::SetCustomThumbnailWidget(const TSharedRef<SWidget> & InNewThumbnailWidget)
```

Выполняет присваивание CustomThumbnailWidget из InNewThumbnailWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 388–391

```
390 Записывает в CustomThumbnailWidget значение InNewThumbnailWidget
```

<a id="sym-1123817"></a>

## FCollectionDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/CollectionDragDropOp.cpp, строка 25 · function

```
TSharedRef<FCollectionDragDropOp> FCollectionDragDropOp::New(TArray<FCollectionRef> InCollectionRefs,const EAssetTagItemViewMode InAssetTagViewMode)
```

AST с фрагментами · строки 25–45

```
27 Объявляет — TSharedRef<FCollectionDragDropOp> Operation = MakeShareable(new FCollectionDragDropOp);
29 Записывает в Operation->AssetTagViewMode значение InAssetTagViewMode
30 Записывает в Operation->MouseCursor значение EMouseCursor::GrabHandClosed
31 Записывает в Operation->CollectionRefs значение MoveTemp(InCollectionRefs)
33 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Fill out deprecated Collections with game project Collections for backwards compatibility. Algo::TransformIf( Operation->CollectionRefs, Operation->Collections, [](const FCollectionRef& Collection) { return Collection.Container == FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(); }, [](const FCollectionRef& Collection) { return FCollectionNameType(Collection.Name, Collection.Type); });
40 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Operation->Construct();
44 Возвращает Operation
```

<a id="sym-1123818"></a>

## FCollectionDragDropOp::New::__anon831891c80102

Source/Editor/UnrealEd/Private/DragAndDrop/CollectionDragDropOp.cpp, строка 38 · function

```
FCollectionDragDropOp::New::__anon831891c80102(const FCollectionRef& Collection)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Возвращает Collection.Container == FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer()
```

<a id="sym-1123819"></a>

## FCollectionDragDropOp::New::__anon831891c80202

Source/Editor/UnrealEd/Private/DragAndDrop/CollectionDragDropOp.cpp, строка 39 · function

```
FCollectionDragDropOp::New::__anon831891c80202(const FCollectionRef& Collection)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает FCollectionNameType(Collection.Name, Collection.Type)
```

<a id="sym-1123820"></a>

## FCollectionDragDropOp::New

Source/Editor/UnrealEd/Private/DragAndDrop/CollectionDragDropOp.cpp, строка 47 · function

```
TSharedRef<FCollectionDragDropOp> FCollectionDragDropOp::New(TArray<FCollectionNameType> InCollections,const EAssetTagItemViewMode InAssetTagViewMode)
```

AST с фрагментами · строки 47–67

```
49 Объявляет — TSharedRef<FCollectionDragDropOp> Operation = MakeShareable(new FCollectionDragDropOp);
51 Записывает в Operation->AssetTagViewMode значение InAssetTagViewMode
52 Записывает в Operation->MouseCursor значение EMouseCursor::GrabHandClosed
54 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Operation->Collections = MoveTemp(InCollections);
57 Вызывает Operation->CollectionRefs.Reserve(Operation->Collections.Num())
58 Вызывает Algo::Transform( Operation->Collections, Operation->CollectionRefs, [](const FCollectionNameType& Collection) { return FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection); })
62 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Operation->Construct();
66 Возвращает Operation
```

<a id="sym-1123821"></a>

## FCollectionDragDropOp::New::__anon831891c80302

Source/Editor/UnrealEd/Private/DragAndDrop/CollectionDragDropOp.cpp, строка 61 · function

```
FCollectionDragDropOp::New::__anon831891c80302(const FCollectionNameType& Collection)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Возвращает FCollectionRef(FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), Collection)
```

<a id="sym-1123822"></a>

## FCollectionDragDropOp::GetAssets

Source/Editor/UnrealEd/Private/DragAndDrop/CollectionDragDropOp.cpp, строка 69 · function

```
TArray<FAssetData> FCollectionDragDropOp::GetAssets() const
```

AST · строки 69–95

```
71 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
72 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
74 Объявляет — TArray<FSoftObjectPath> AssetPaths;
75 Перебор — for (const FCollectionRef& CollectionRef : CollectionRefs)
77   Если (CollectionRef.Container)
79     Вызывает CollectionRef.Container->GetAssetsInCollection(CollectionRef.Name, CollectionRef.Type, AssetPaths)
83 Объявляет — TArray<FAssetData> AssetDatas;
84 Вызывает AssetDatas.Reserve(AssetPaths.Num())
85 Перебор — for (const FSoftObjectPath& AssetPath : AssetPaths)
87   Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(AssetPath);
88   Если (AssetData.IsValid())
90     Вызывает AssetDatas.AddUnique(AssetData)
94 Возвращает AssetDatas
```

<a id="sym-1123823"></a>

## FCollectionDragDropOp::GetDefaultDecorator

Source/Editor/UnrealEd/Private/DragAndDrop/CollectionDragDropOp.cpp, строка 97 · function

```
TSharedPtr<SWidget> FCollectionDragDropOp::GetDefaultDecorator() const
```

AST · строки 97–108

```
99 Возвращает SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("ContentBrowser.AssetDragDropTooltipBackground")) //.BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SAssetTagItem) .ViewMode(AssetTagViewMode) .DisplayName(this, &FCollectionDragDropOp::GetDecoratorText) ]
```

<a id="sym-1123824"></a>

## FCollectionDragDropOp::GetDecoratorText

Source/Editor/UnrealEd/Private/DragAndDrop/CollectionDragDropOp.cpp, строка 110 · function

```
FText FCollectionDragDropOp::GetDecoratorText() const
```

AST · строки 110–120

```
112 Если (CurrentHoverText.IsEmpty() && CollectionRefs.Num() > 0)
114   Возвращает (CollectionRefs.Num() == 1) ? FText::FromName(CollectionRefs[0].Name) : FText::Format(NSLOCTEXT("ContentBrowser", "CollectionDragDropDescription", "{0} and {1} {1}|plural(one=other,other=others)"), FText::FromName(CollectionRefs[0].Name), CollectionRefs.Num() - 1)
119 Возвращает CurrentHoverText
```

<a id="sym-1123825"></a>

## UE::LevelEditor::Private::GetElementsIntersectingBox

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 35 · function

```
TArray<FTypedElementHandle> UE::LevelEditor::Private::GetElementsIntersectingBox(const AActor * Actor,const FBox & InBox,const FEditorViewportClient * InEditorViewport,const FLevelEditorViewportClient * InLevelViewport,const FWorldSelectionElementArgs & SelectionArgs)
```

AST · строки 35–53

```
41 Если (Actor && (!InEditorViewport || !Actor->IsA(AVolume::StaticClass()) || (InLevelViewport ? !InLevelViewport->IsVolumeVisibleInViewport(*Actor) : false)))
43   Если (FTypedElementHandle ActorHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
45     Если (TTypedElement<ITypedElementWorldInterface> WorldElement = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementWorldInterface>(ActorHandle))
47       Возвращает WorldElement.GetSelectionElementsInBox(InBox, SelectionArgs)
52 Возвращает {}
```

<a id="sym-1123826"></a>

## FDragTool_ActorBoxSelect::StartDrag

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 62 · function

```
void FDragTool_ActorBoxSelect::StartDrag(FEditorViewportClient * InViewportClient,const FVector & InStart,const FVector2D & InStartScreen)
```

AST · строки 62–96

```
64 Вызывает FDragTool::StartDrag(InViewportClient, InStart, InStartScreen)
66 Объявляет — FIntPoint MousePos;
67 Вызывает InViewportClient->Viewport->GetMousePos(MousePos)
69 Записывает в Start значение FVector(MousePos)
70 Записывает в End значение EndWk = Start
72 Вызывает FLevelEditorViewportClient::ClearHoverFromObjects()
75 Вызывает ModelsToCheck.Reset()
77 Если ( InViewportClient->EngineShowFlags.BSP)
79   Объявляет — UWorld* World = InViewportClient->GetWorld();
80   Вызывает check(World)
82   Вызывает ModelsToCheck.Add( World->PersistentLevel->Model )
84   Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
87     Если (StreamingLevel && StreamingLevel->GetShouldBeVisibleInEditor())
89       Если (ULevel* Level = StreamingLevel->GetLoadedLevel())
91         Вызывает ModelsToCheck.Add( Level->Model )
```

<a id="sym-1123827"></a>

## FDragTool_ActorBoxSelect::AddDelta

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 98 · function

```
void FDragTool_ActorBoxSelect::AddDelta(const FVector & InDelta)
```

AST · строки 98–175

```
100 Вызывает FDragTool::AddDelta( InDelta )
102 Объявляет — FIntPoint MousePos;
103 Вызывает EditorViewportClient->Viewport->GetMousePos(MousePos)
105 Записывает в End значение FVector(MousePos)
106 Записывает в EndWk значение End
108 Объявляет — const bool bUseHoverFeedback = GEditor != NULL && GetDefault<ULevelEditorViewportSettings>()->bEnableViewportHoverFeedback;
110 Если ( bUseHoverFeedback )
112   Объявляет — const bool bStrictDragSelection = GetDefault<ULevelEditorViewportSettings>()->bStrictBoxSelection;
114   Объявляет — UTypedElementSelectionSet* SelectionSet = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>()->GetSelectionSet();
116   Объявляет — UBrushEditingSubsystem* BrushSubsystem = GEditor->GetEditorSubsystem<UBrushEditingSubsystem>();
117   Объявляет — const bool bGeometryMode = BrushSubsystem ? BrushSubsystem->IsGeometryEditorModeActive() : false;
119   Объявляет — FWorldSelectionElementArgs SeletionArgs { SelectionSet, ETypedElementSelectionMethod::Primary, FTypedElementSelectionOptions(), &(EditorViewportClient->EngineShowFlags), bStrictDragSelection, bGeometryMode };
131   Объявляет — FBox SelBBox;
132   Вызывает CalculateBox( SelBBox )
136   Объявляет — bool bSelectionChanged = false;
137   Объявляет — UWorld* IteratorWorld = GWorld;
138   Цикл — for( FActorIterator It(IteratorWorld); It; ++It )
140     Объявляет — AActor& Actor = **It;
141     Объявляет — const bool bActorHitByBox = !UE::LevelEditor::Private::GetElementsIntersectingBox( &Actor, SelBBox, EditorViewportClient, LevelViewportClient, SeletionArgs ).IsEmpty();
144     Если ( bActorHitByBox )
147       Вызывает AddHoverEffect( Actor )
149     Иначе
152       Вызывает RemoveHoverEffect( Actor )
157   Цикл — for( int32 ModelIndex = 0; ModelIndex < ModelsToCheck.Num(); ++ModelIndex )
159     Объявляет — UModel& Model = *ModelsToCheck[ModelIndex];
160     Цикл — for (int32 NodeIndex = 0; NodeIndex < Model.Nodes.Num(); NodeIndex++)
162       Если ( IntersectsBox( Model, NodeIndex, SelBBox, bStrictDragSelection ) )
165         Вызывает AddHoverEffect( Model, Model.Nodes[NodeIndex].iSurf )
167       Иначе
170         Вызывает RemoveHoverEffect( Model, Model.Nodes[NodeIndex].iSurf )
```

<a id="sym-1123828"></a>

## FDragTool_ActorBoxSelect::EndDrag

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 179 · function

```
void FDragTool_ActorBoxSelect::EndDrag()
```

AST · строки 179–295

```
181 Объявляет — UBrushEditingSubsystem* BrushSubsystem = GEditor->GetEditorSubsystem<UBrushEditingSubsystem>();
182 Объявляет — const bool bGeometryMode = BrushSubsystem ? BrushSubsystem->IsGeometryEditorModeActive() : false;
184 Объявляет — FScopedTransaction Transaction( NSLOCTEXT("ActorFrustumSelect", "MarqueeSelectTransation", "Marquee Select" ) );
186 Объявляет — bool bShouldSelect = true;
187 Объявляет — FBox SelBBox;
188 Вызывает CalculateBox( SelBBox )
190 Если ( bControlDown )
193   Записывает в bShouldSelect значение false
195 Иначе
195   Если ( !bShiftDown )
198     Вызывает ModeTools->SelectNone()
202 Объявляет — const bool bEditorModeHandledBoxSelection = ModeTools->BoxSelect(SelBBox, bLeftMouseButtonDown);
205 Объявляет — const bool bComponentVisHandledSelection = !bEditorModeHandledBoxSelection && GUnrealEd->ComponentVisManager.HandleBoxSelect(SelBBox, EditorViewportClient, EditorViewportClient->Viewport);
208 Если ( !bEditorModeHandledBoxSelection && !bComponentVisHandledSelection )
210   Объявляет — const bool bStrictDragSelection = GetDefault<ULevelEditorViewportSettings>()->bStrictBoxSelection;
212   Объявляет — UTypedElementSelectionSet* SelectionSet = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>()->GetSelectionSet();
213   Объявляет — FTypedElementSelectionOptions ElementSelectionOption;
214   Если (!bControlDown && !bShiftDown)
217     Вызывает SelectionSet->ClearSelection(ElementSelectionOption)
220   Объявляет — FWorldSelectionElementArgs SeletionArgs { SelectionSet, ETypedElementSelectionMethod::Primary, ElementSelectionOption, &(EditorViewportClient->EngineShowFlags), bStrictDragSelection, bGeometryMode };
231   Объявляет — bool bSelectionChanged = false;
232   Объявляет — UWorld* IteratorWorld = GWorld;
233   Объявляет — const TArray<FName>& HiddenLayers = LevelViewportClient ? LevelViewportClient->ViewHiddenLayers : TArray<FName>();
234   Объявляет — TArray<FTypedElementHandle> Handles;
236   Цикл — for( FActorIterator It(IteratorWorld); It; ++It )
238     Объявляет — AActor* Actor = *It;
240     Объявляет — bool bActorIsVisible = true;
241     Перебор — for ( auto Layer : Actor->Layers )
244       Если ( HiddenLayers.Contains( Layer ) )
246         Записывает в bActorIsVisible значение false
247         Выходит из ближайшего цикла или switch — break;
252     Если ( bActorIsVisible )
254       Вызывает Handles.Append( UE::LevelEditor::Private::GetElementsIntersectingBox( Actor, SelBBox, EditorViewportClient, LevelViewportClient, SeletionArgs ) )
258   Если (bShouldSelect)
260     Вызывает SelectionSet->SelectElements( Handles, ElementSelectionOption )
262   Иначе
264     Вызывает SelectionSet->DeselectElements( Handles, ElementSelectionOption )
268   Цикл — for( int32 ModelIndex = 0; ModelIndex < ModelsToCheck.Num(); ++ModelIndex )
270     Объявляет — UModel& Model = *ModelsToCheck[ModelIndex];
272     Цикл — for (int32 NodeIndex = 0; NodeIndex < Model.Nodes.Num(); NodeIndex++)
274       Если ( IntersectsBox( Model, NodeIndex, SelBBox, bStrictDragSelection ) )
277         Вызывает GEditor->SelectBSPSurf( &Model, Model.Nodes[NodeIndex].iSurf, bShouldSelect, false )
278         Записывает в bSelectionChanged значение true
283   Если ( bSelectionChanged )
286     Вызывает GEditor->NoteSelectionChange()
291 Вызывает FLevelEditorViewportClient::ClearHoverFromObjects()
294 Вызывает FDragTool::EndDrag()
```

<a id="sym-1123829"></a>

## FDragTool_ActorBoxSelect::Render

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 297 · function

```
void FDragTool_ActorBoxSelect::Render(const FSceneView * View,FCanvas * Canvas)
```

AST · строки 297–302

```
299 Объявляет — FCanvasBoxItem BoxItem(FVector2D(Start.X, Start.Y) / Canvas->GetDPIScale(), FVector2D(End.X - Start.X, End.Y - Start.Y) / Canvas->GetDPIScale());
300 Вызывает BoxItem.SetColor(FLinearColor::White)
301 Вызывает Canvas->DrawItem(BoxItem)
```

<a id="sym-1123830"></a>

## FDragTool_ActorBoxSelect::CalculateBox

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 304 · function

```
void FDragTool_ActorBoxSelect::CalculateBox(FBox & OutBox)
```

AST · строки 304–349

```
306 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( EditorViewportClient->Viewport, EditorViewportClient->GetScene(), EditorViewportClient->EngineShowFlags) .SetRealtimeUpdate(EditorViewportClient->IsRealtime()));
312 Объявляет — FSceneView* View = EditorViewportClient->CalcSceneView(&ViewFamily);
314 Объявляет — FVector3f StartFloat{ Start };
315 Объявляет — FVector3f EndFloat{ End };
317 Объявляет — FVector4 StartScreenPos = View->PixelToScreen(StartFloat.X, StartFloat.Y, 0);
318 Объявляет — FVector4 EndScreenPos = View->PixelToScreen(EndFloat.X, EndFloat.Y, 0);
320 Объявляет — FVector TransformedStart = View->ScreenToWorld(View->PixelToScreen(StartFloat.X, StartFloat.Y, 0.5f));
321 Объявляет — FVector TransformedEnd = View->ScreenToWorld(View->PixelToScreen(EndFloat.X, EndFloat.Y, 0.5f));
324 Вызывает OutBox.Init()
325 Обновляет OutBox операцией += с TransformedStart
326 Обновляет OutBox операцией += с TransformedEnd
328 Выбор ветви — switch(EditorViewportClient->ViewportType)
330   Ветка LVT_OrthoXY
331   Ветка LVT_OrthoNegativeXY
332     Записывает в OutBox.Min.Z значение -WORLD_MAX
333     Записывает в OutBox.Max.Z значение WORLD_MAX
334     Выходит из ближайшего цикла или switch — break;
335   Ветка LVT_OrthoXZ
336   Ветка LVT_OrthoNegativeXZ
337     Записывает в OutBox.Min.Y значение -WORLD_MAX
338     Записывает в OutBox.Max.Y значение WORLD_MAX
339     Выходит из ближайшего цикла или switch — break;
340   Ветка LVT_OrthoYZ
341   Ветка LVT_OrthoNegativeYZ
342     Записывает в OutBox.Min.X значение -WORLD_MAX
343     Записывает в OutBox.Max.X значение WORLD_MAX
344     Выходит из ближайшего цикла или switch — break;
345   Ветка LVT_OrthoFreelook
346   Ветка LVT_Perspective
347     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1123831"></a>

## FDragTool_ActorBoxSelect::IntersectsBox

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 359 · function

```
bool FDragTool_ActorBoxSelect::IntersectsBox(const UModel & InModel,int32 NodeIndex,const FBox & InBox,bool bUseStrictSelection) const
```

AST · строки 359–376

```
361 Объявляет — FBox NodeBB;
362 Вызывает InModel.GetNodeBoundingBox( InModel.Nodes[NodeIndex], NodeBB )
364 Объявляет — bool bFullyContained = false;
365 Объявляет — bool bIntersects = false;
366 Если ( !bUseStrictSelection )
368   Записывает в bIntersects значение InBox.Intersect( NodeBB )
370 Иначе
372   Записывает в bIntersects значение InBox.IsInside( NodeBB.Max ) && InBox.IsInside( NodeBB.Min )
375 Возвращает bIntersects
```

<a id="sym-1123832"></a>

## FDragTool_ActorBoxSelect::AddHoverEffect

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 379 · function

```
void FDragTool_ActorBoxSelect::AddHoverEffect(AActor & InActor)
```

AST · строки 379–384

```
381 Объявляет — FViewportHoverTarget HoverTarget( &InActor );
382 Вызывает FLevelEditorViewportClient::AddHoverEffect( HoverTarget )
383 Вызывает FLevelEditorViewportClient::HoveredObjects.Add( HoverTarget )
```

<a id="sym-1123833"></a>

## FDragTool_ActorBoxSelect::RemoveHoverEffect

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 387 · function

```
void FDragTool_ActorBoxSelect::RemoveHoverEffect(AActor & InActor)
```

AST · строки 387–396

```
389 Объявляет — FViewportHoverTarget HoverTarget( &InActor );
390 Объявляет — FSetElementId Id = FLevelEditorViewportClient::HoveredObjects.FindId( HoverTarget );
391 Если ( Id.IsValidId() )
393   Вызывает FLevelEditorViewportClient::RemoveHoverEffect( HoverTarget )
394   Вызывает FLevelEditorViewportClient::HoveredObjects.Remove( Id )
```

<a id="sym-1123834"></a>

## FDragTool_ActorBoxSelect::AddHoverEffect

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 399 · function

```
void FDragTool_ActorBoxSelect::AddHoverEffect(UModel & InModel,int32 SurfIndex)
```

AST · строки 399–404

```
401 Объявляет — FViewportHoverTarget HoverTarget( &InModel, SurfIndex );
402 Вызывает FLevelEditorViewportClient::AddHoverEffect( HoverTarget )
403 Вызывает FLevelEditorViewportClient::HoveredObjects.Add( HoverTarget )
```

<a id="sym-1123835"></a>

## FDragTool_ActorBoxSelect::RemoveHoverEffect

Source/Editor/UnrealEd/Private/DragTool_BoxSelect.cpp, строка 407 · function

```
void FDragTool_ActorBoxSelect::RemoveHoverEffect(UModel & InModel,int32 SurfIndex)
```

AST · строки 407–416

```
409 Объявляет — FViewportHoverTarget HoverTarget( &InModel, SurfIndex );
410 Объявляет — FSetElementId Id = FLevelEditorViewportClient::HoveredObjects.FindId( HoverTarget );
411 Если ( Id.IsValidId() )
413   Вызывает FLevelEditorViewportClient::RemoveHoverEffect( HoverTarget )
414   Вызывает FLevelEditorViewportClient::HoveredObjects.Remove( Id )
```

<a id="sym-1123836"></a>

## UE::LevelEditor::Private::GetElementsIntersectingFrustum

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 38 · function

```
TArray<FTypedElementHandle> UE::LevelEditor::Private::GetElementsIntersectingFrustum(const AActor * Actor,const FConvexVolume & InFrustum,const FEditorViewportClient * EditorViewport,const FLevelEditorViewportClient * LevelViewport,const FWorldSelectionElementArgs & SelectionArgs)
```

AST · строки 38–56

```
44 Если (Actor && (!EditorViewport || !Actor->IsA(AVolume::StaticClass()) || (LevelViewport ? !LevelViewport->IsVolumeVisibleInViewport(*Actor) : false)))
46   Если (FTypedElementHandle ActorHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
48     Если (TTypedElement<ITypedElementWorldInterface> WorldElement = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementWorldInterface>(ActorHandle))
50       Возвращает WorldElement.GetSelectionElementsInConvexVolume(InFrustum, SelectionArgs)
55 Возвращает {}
```

<a id="sym-1123837"></a>

## FDragTool_ActorFrustumSelect::AddDelta

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 59 · function

```
void FDragTool_ActorFrustumSelect::AddDelta(const FVector & InDelta)
```

AST · строки 59–68

```
61 Объявляет — FIntPoint MousePos;
62 Вызывает EditorViewportClient->Viewport->GetMousePos(MousePos)
64 Записывает в EndWk значение FVector(MousePos)
65 Записывает в End значение EndWk
67 Объявляет — const bool bUseHoverFeedback = GEditor != NULL && GetDefault<ULevelEditorViewportSettings>()->bEnableViewportHoverFeedback;
```

<a id="sym-1123838"></a>

## FDragTool_ActorFrustumSelect::StartDrag

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 70 · function

```
void FDragTool_ActorFrustumSelect::StartDrag(FEditorViewportClient * InViewportClient,const FVector & InStart,const FVector2D & InStartScreen)
```

AST · строки 70–84

```
72 Вызывает FDragTool::StartDrag(InViewportClient, InStart, InStartScreen)
74 Объявляет — const bool bUseHoverFeedback = GEditor != NULL && GetDefault<ULevelEditorViewportSettings>()->bEnableViewportHoverFeedback;
77 Вызывает FLevelEditorViewportClient::ClearHoverFromObjects()
79 Объявляет — FIntPoint MousePos;
80 Вызывает InViewportClient->Viewport->GetMousePos(MousePos)
82 Записывает в Start значение FVector(InStartScreen.X, InStartScreen.Y, 0)
83 Записывает в End значение EndWk = Start
```

<a id="sym-1123839"></a>

## FDragTool_ActorFrustumSelect::EndDrag

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 86 · function

```
void FDragTool_ActorFrustumSelect::EndDrag()
```

AST · строки 86–259

```
88 Объявляет — UBrushEditingSubsystem* BrushSubsystem = GEditor->GetEditorSubsystem<UBrushEditingSubsystem>();
89 Объявляет — const bool bGeometryMode = BrushSubsystem ? BrushSubsystem->IsGeometryEditorModeActive() : false;
91 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues(EditorViewportClient->Viewport, EditorViewportClient->GetScene(), EditorViewportClient->EngineShowFlags ));
92 Объявляет — FSceneView* SceneView = EditorViewportClient->CalcSceneView(&ViewFamily);
95 Объявляет — FConvexVolume Frustum;
96 Вызывает CalculateFrustum( SceneView, Frustum, true )
98 Объявляет — FScopedTransaction Transaction( NSLOCTEXT("ActorFrustumSelect", "MarqueeSelectTransation", "Marquee Select" ) );
100 Объявляет — bool bShouldSelect = true;
102 Если ( !bShiftDown )
105   Вызывает ModeTools->SelectNone()
109 Объявляет — const bool bStrictDragSelection = GetDefault<ULevelEditorViewportSettings>()->bStrictBoxSelection;
112 Объявляет — const bool bEditorModeHandledSelection = ModeTools->FrustumSelect(Frustum, EditorViewportClient, bLeftMouseButtonDown);
115 Объявляет — const bool bComponentVisHandledSelection = !bEditorModeHandledSelection && GUnrealEd->ComponentVisManager.HandleFrustumSelect(Frustum, EditorViewportClient, EditorViewportClient->Viewport);
117 Если ( !bEditorModeHandledSelection && !bComponentVisHandledSelection)
119   Объявляет — UTypedElementSelectionSet* SelectionSet = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>()->GetSelectionSet();
120   Вызывает SelectionSet->Modify()
122   Объявляет — FWorldSelectionElementArgs SeletionArgs { SelectionSet, ETypedElementSelectionMethod::Primary, FTypedElementSelectionOptions(), &(EditorViewportClient->EngineShowFlags), bStrictDragSelection, bGeometryMode };
132   Объявляет — const int32 ViewportSizeX = EditorViewportClient->Viewport->GetSizeXY().X;
133   Объявляет — const int32 ViewportSizeY = EditorViewportClient->Viewport->GetSizeXY().Y;
135   Если ( Start.X > End.X )
137     Вызывает Swap( Start.X, End.X )
140   Если ( Start.Y > End.Y )
142     Вызывает Swap( Start.Y, End.Y )
145   Объявляет — TArray<FTypedElementHandle> ElementsToSelect;
146   Объявляет — const bool bTransparentBoxSelection = GetDefault<ULevelEditorViewportSettings>()->bTransparentBoxSelection;
147   Если (bTransparentBoxSelection)
150     Цикл — for(FActorIterator It(EditorViewportClient->GetWorld()); It; ++It)
152       Объявляет — AActor* Actor = *It;
153       Вызывает ElementsToSelect.Append(UE::LevelEditor::Private::GetElementsIntersectingFrustum(Actor, Frustum, EditorViewportClient, LevelViewportClient, SeletionArgs))
156   Иначе
160     Объявляет — const int32 MinX = UE::LWC::FloatToIntCastChecked<int32>(FMath::Max<double>(0.0, Start.X));
161     Объявляет — const int32 MinY = UE::LWC::FloatToIntCastChecked<int32>(FMath::Max<double>(0.0, Start.Y));
162     Объявляет — const int32 MaxX = FMath::Min(ViewportSizeX, FMath::TruncToInt32(End.X + 1.0));
163     Объявляет — const int32 MaxY = FMath::Min(ViewportSizeY, FMath::TruncToInt32(End.Y + 1.0));
165     Объявляет — const FIntPoint Min{ MinX, MinY };
166     Объявляет — const FIntPoint Max{ MaxX, MaxY };
167     Объявляет — const FIntRect BoxRect{ Min, Max };
171     Объявляет — FTypedElementListRef ElementList = UTypedElementRegistry::GetInstance()->CreateElementList();
172     Вызывает EditorViewportClient->Viewport->GetElementHandlesInRect(BoxRect, ElementList)
174     Если (bStrictDragSelection)
176       Вызывает ElementList->ForEachElement<ITypedElementWorldInterface>([bStrictDragSelection, &Frustum, &SelectionSet, &ElementsToSelect] (const TTypedElement<ITypedElementWorldInterface>& InElement) { if (InElement.IsElementInConvexVolume(Frustum, bStrictDragSelection)) { ElementsToSelect.Add(SelectionSet->GetSelectionElement(InElement, ETypedElementSelectionMethod::Primary)); } return true; })
187     Иначе
190       Вызывает ElementList->ForEachElementHandle([&SelectionSet, &ElementsToSelect](const FTypedElementHandle& InHandle) { ElementsToSelect.Add(SelectionSet->GetSelectionElement(InHandle, ETypedElementSelectionMethod::Primary)); return true; })
199     Объявляет — TSet<AActor*> BSPActors;
200     Объявляет — TSet<UModel*> HitModels;
201     Вызывает EditorViewportClient->Viewport->GetActorsAndModelsInHitProxy( BoxRect, BSPActors, HitModels )
202     Вызывает BSPActors.Empty(HitModels.Num())
206     Если (HitModels.Num() > 0)
209       Цикл — for (auto It = HitModels.CreateConstIterator(); It; ++It)
211         Объявляет — UModel& Model = **It;
213         Цикл — for (int32 NodeIndex = 0; NodeIndex < Model.Nodes.Num(); NodeIndex++)
215           Если (IntersectsFrustum(Model, NodeIndex, Frustum, bStrictDragSelection))
217             Объявляет — uint32 SurfaceIndex = Model.Nodes[NodeIndex].iSurf;
218             Объявляет — FBspSurf& Surf = Model.Surfs[SurfaceIndex];
219             Вызывает BSPActors.Add( Surf.Actor )
225     Если ( BSPActors.Num() > 0 )
227       Цикл — for( auto It = BSPActors.CreateConstIterator(); It; ++It )
229         Объявляет — AActor* Actor = *It;
230         Если (bStrictDragSelection)
232           Вызывает ElementsToSelect.Append(UE::LevelEditor::Private::GetElementsIntersectingFrustum(Actor, Frustum, EditorViewportClient, LevelViewportClient, SeletionArgs))
234         Иначе
236           Вызывает ElementsToSelect.Add(UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
242   Объявляет — FTypedElementSelectionOptions ElementSelectionOption;
244   Если (!bShiftDown)
247     Вызывает SelectionSet->SetSelection(MoveTemp(ElementsToSelect), ElementSelectionOption)
249   Иначе
251     Вызывает SelectionSet->SelectElements(MoveTemp(ElementsToSelect), ElementSelectionOption)
256 Вызывает FLevelEditorViewportClient::ClearHoverFromObjects()
258 Вызывает FDragTool::EndDrag()
```

<a id="sym-1123840"></a>

## FDragTool_ActorFrustumSelect::EndDrag::__anond66c6e460102

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 178 · function

```
FDragTool_ActorFrustumSelect::EndDrag::__anond66c6e460102(const TTypedElement<ITypedElementWorldInterface>& InElement)
```

Лямбда AST · строки 178–185

```
176 Захват лямбды — [bStrictDragSelection, &Frustum, &SelectionSet, &ElementsToSelect]
179 Если (InElement.IsElementInConvexVolume(Frustum, bStrictDragSelection))
181   Вызывает ElementsToSelect.Add(SelectionSet->GetSelectionElement(InElement, ETypedElementSelectionMethod::Primary))
184 Возвращает true
```

<a id="sym-1123841"></a>

## FDragTool_ActorFrustumSelect::EndDrag::__anond66c6e460202

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 191 · function

```
FDragTool_ActorFrustumSelect::EndDrag::__anond66c6e460202(const FTypedElementHandle& InHandle)
```

Лямбда AST · строки 191–194

```
190 Захват лямбды — [&SelectionSet, &ElementsToSelect]
192 Вызывает ElementsToSelect.Add(SelectionSet->GetSelectionElement(InHandle, ETypedElementSelectionMethod::Primary))
193 Возвращает true
```

<a id="sym-1123842"></a>

## FDragTool_ActorFrustumSelect::Render

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 261 · function

```
void FDragTool_ActorFrustumSelect::Render(const FSceneView * View,FCanvas * Canvas)
```

AST · строки 261–266

```
263 Объявляет — FCanvasBoxItem BoxItem( FVector2D(Start.X, Start.Y) / Canvas->GetDPIScale(), FVector2D(End.X-Start.X, End.Y-Start.Y) / Canvas->GetDPIScale());
264 Вызывает BoxItem.SetColor( FLinearColor::White )
265 Вызывает Canvas->DrawItem( BoxItem )
```

<a id="sym-1123843"></a>

## FDragTool_ActorFrustumSelect::IntersectsFrustum

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 268 · function

```
bool FDragTool_ActorFrustumSelect::IntersectsFrustum(const UModel & InModel,int32 NodeIndex,const FConvexVolume & InFrustum,bool bUseStrictSelection) const
```

AST · строки 268–280

```
270 Объявляет — FBox NodeBB;
272 Вызывает InModel.GetNodeBoundingBox( InModel.Nodes[NodeIndex], NodeBB )
274 Объявляет — bool bFullyContained = false;
277 Объявляет — bool bIntersects = InFrustum.IntersectBox( NodeBB.GetCenter(), NodeBB.GetExtent(), bFullyContained );
279 Возвращает bIntersects && (!bUseStrictSelection || (bUseStrictSelection && bFullyContained))
```

<a id="sym-1123844"></a>

## FDragTool_ActorFrustumSelect::CalculateFrustum

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 282 · function

```
void FDragTool_ActorFrustumSelect::CalculateFrustum(const FSceneView * InView,FConvexVolume & OutFrustum,bool bUseBoxFrustum) const
```

AST · строки 282–291

```
284 Если (!InView || !EditorViewportClient)
286   Завершает вызов без значения
289 Объявляет — UE::EditorDragTools::FViewportFrustum ViewportFrustum(*EditorViewportClient, *InView, Start, End, bUseBoxFrustum);
290 Вызывает ViewportFrustum.Calculate(OutFrustum)
```

<a id="sym-1123845"></a>

## FDragTool_ActorFrustumSelect::AddHoverEffect

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 293 · function

```
void FDragTool_ActorFrustumSelect::AddHoverEffect(AActor & InActor)
```

AST · строки 293–298

```
295 Объявляет — FViewportHoverTarget HoverTarget( &InActor );
296 Вызывает FLevelEditorViewportClient::AddHoverEffect( HoverTarget )
297 Вызывает FLevelEditorViewportClient::HoveredObjects.Add( HoverTarget )
```

<a id="sym-1123846"></a>

## FDragTool_ActorFrustumSelect::RemoveHoverEffect

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 300 · function

```
void FDragTool_ActorFrustumSelect::RemoveHoverEffect(AActor & InActor)
```

AST · строки 300–309

```
302 Объявляет — FViewportHoverTarget HoverTarget( &InActor );
303 Объявляет — FSetElementId Id = FLevelEditorViewportClient::HoveredObjects.FindId( HoverTarget );
304 Если ( Id.IsValidId() )
306   Вызывает FLevelEditorViewportClient::RemoveHoverEffect( HoverTarget )
307   Вызывает FLevelEditorViewportClient::HoveredObjects.Remove( Id )
```

<a id="sym-1123847"></a>

## FDragTool_ActorFrustumSelect::AddHoverEffect

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 311 · function

```
void FDragTool_ActorFrustumSelect::AddHoverEffect(UModel & InModel,int32 SurfIndex)
```

AST · строки 311–316

```
313 Объявляет — FViewportHoverTarget HoverTarget( &InModel, SurfIndex );
314 Вызывает FLevelEditorViewportClient::AddHoverEffect( HoverTarget )
315 Вызывает FLevelEditorViewportClient::HoveredObjects.Add( HoverTarget )
```

<a id="sym-1123848"></a>

## FDragTool_ActorFrustumSelect::RemoveHoverEffect

Source/Editor/UnrealEd/Private/DragTool_FrustumSelect.cpp, строка 318 · function

```
void FDragTool_ActorFrustumSelect::RemoveHoverEffect(UModel & InModel,int32 SurfIndex)
```

AST · строки 318–327

```
320 Объявляет — FViewportHoverTarget HoverTarget( &InModel, SurfIndex );
321 Объявляет — FSetElementId Id = FLevelEditorViewportClient::HoveredObjects.FindId( HoverTarget );
322 Если ( Id.IsValidId() )
324   Вызывает FLevelEditorViewportClient::RemoveHoverEffect( HoverTarget )
325   Вызывает FLevelEditorViewportClient::HoveredObjects.Remove( Id )
```

<a id="sym-1123849"></a>

## FDragTool_Measure::FDragTool_Measure

Source/Editor/UnrealEd/Private/DragTool_Measure.cpp, строка 21 · function

```
FDragTool_Measure::FDragTool_Measure(FEditorViewportClient * InViewportClient)
```

AST · строки 21–27

```
22 Инициализирует — : FDragTool(InViewportClient->GetModeTools()) , ViewportClient(InViewportClient)
25 Записывает в bUseSnapping значение true
26 Записывает в bConvertDelta значение false
```

<a id="sym-1123850"></a>

## FDragTool_Measure::GetSnappedPixelPos

Source/Editor/UnrealEd/Private/DragTool_Measure.cpp, строка 29 · function

```
FVector2D FDragTool_Measure::GetSnappedPixelPos(FVector2D PixelPos)
```

AST · строки 29–56

```
31 Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ViewportClient->Viewport, ViewportClient->GetScene(), ViewportClient->EngineShowFlags) .SetRealtimeUpdate(ViewportClient->IsRealtime()));
37 Объявляет — FSceneView* View = ViewportClient->CalcSceneView(&ViewFamily);
40 Объявляет — FVector2f PixelPosFloat{ PixelPos };
41 Объявляет — FVector WorldPos = View->ScreenToWorld(View->PixelToScreen(PixelPosFloat.X, PixelPosFloat.Y, 0.5f));
41 Операция — ;
44 Объявляет — const float GridSize = GEditor->GetGridSize();
45 Объявляет — const FVector GridBase( GridSize, GridSize, GridSize );
46 Вызывает FSnappingUtils::SnapPointToGrid( WorldPos, GridBase )
49 Вызывает View->WorldToPixel(WorldPos, PixelPos)
53 Обновляет PixelPos операцией /= с ViewportClient->GetDPIScale()
55 Возвращает PixelPos
```

<a id="sym-1123851"></a>

## FDragTool_Measure::StartDrag

Source/Editor/UnrealEd/Private/DragTool_Measure.cpp, строка 58 · function

```
void FDragTool_Measure::StartDrag(FEditorViewportClient * InViewportClient,const FVector & InStart,const FVector2D & InStartScreen)
```

AST · строки 58–63

```
60 Вызывает FDragTool::StartDrag(InViewportClient, InStart, InStartScreen)
61 Записывает в PixelStart значение GetSnappedPixelPos(InStartScreen)
62 Записывает в PixelEnd значение PixelStart
```

<a id="sym-1123852"></a>

## FDragTool_Measure::AddDelta

Source/Editor/UnrealEd/Private/DragTool_Measure.cpp, строка 65 · function

```
void FDragTool_Measure::AddDelta(const FVector & InDelta)
```

AST · строки 65–72

```
67 Вызывает FDragTool::AddDelta(InDelta)
69 Объявляет — FIntPoint MousePos;
70 Вызывает ViewportClient->Viewport->GetMousePos(MousePos)
71 Записывает в PixelEnd значение GetSnappedPixelPos(FVector2D(MousePos))
```

<a id="sym-1123853"></a>

## FDragTool_Measure::Render

Source/Editor/UnrealEd/Private/DragTool_Measure.cpp, строка 74 · function

```
void FDragTool_Measure::Render(const FSceneView * View,FCanvas * Canvas)
```

AST · строки 74–120

```
76 Объявляет — const float OrthoUnitsPerPixel = ViewportClient->GetOrthoUnitsPerPixel(ViewportClient->Viewport);
77 Объявляет — const float Length = FMath::RoundToFloat(FVector2f{ PixelEnd - PixelStart }.Size() * OrthoUnitsPerPixel * ViewportClient->GetDPIScale());
79 Если (View != nullptr && Canvas != nullptr && Length >= 1.f)
81   Объявляет — const FLinearColor ToolColor = GetDefault<UEditorStyleSettings>()->ViewportToolOverlayColor;
82   Объявляет — FCanvasLineItem LineItem( PixelStart, PixelEnd );
83   Вызывает LineItem.SetColor( ToolColor )
84   Вызывает Canvas->DrawItem( LineItem )
86   Объявляет — const FVector2D PixelMid = FVector2D(PixelStart + ((PixelEnd - PixelStart) / 2));
89   Объявляет — float Divisor = 1.0f;
90   Объявляет — int32 DecimalPlaces = 0;
91   Объявляет — const float OrderOfMagnitude = FMath::LogX(10.0f, OrthoUnitsPerPixel);
93   Выбор ветви — switch (GetDefault<ULevelEditorViewportSettings>()->MeasuringToolUnits)
95     Ветка MeasureUnits_Meters
96       Записывает в Divisor значение 100.0f
98       Записывает в DecimalPlaces значение FMath::Clamp(FMath::FloorToInt(1.5f - OrderOfMagnitude), 0, 1)
99       Выходит из ближайшего цикла или switch — break;
101     Ветка MeasureUnits_Kilometers
102       Записывает в Divisor значение 100000.0f
104       Записывает в DecimalPlaces значение FMath::Clamp(FMath::FloorToInt(4.5f - OrderOfMagnitude), 0, 2)
105       Выходит из ближайшего цикла или switch — break;
108   Объявляет — FNumberFormattingOptions Options;
109   Записывает в Options.UseGrouping значение false
110   Записывает в Options.MinimumFractionalDigits значение DecimalPlaces
111   Записывает в Options.MaximumFractionalDigits значение DecimalPlaces
113   Объявляет — const FText LengthStr = FText::AsNumber( Length / Divisor, &Options );
116   Объявляет — FCanvasTextItem TextItem( FVector2D( FMath::FloorToFloat(PixelMid.X), FMath::FloorToFloat(PixelMid.Y) ), LengthStr, GEngine->GetSmallFont(), ToolColor );
117   Записывает в TextItem.bCentreX значение true
118   Вызывает Canvas->DrawItem( TextItem )
```

<a id="sym-1123854"></a>

## FDragTool_ViewportChange::FDragTool_ViewportChange

Source/Editor/UnrealEd/Private/DragTool_ViewportChange.cpp, строка 16 · function

```
FDragTool_ViewportChange::FDragTool_ViewportChange(FLevelEditorViewportClient * InLevelViewportClient)
```

AST · строки 16–24

```
17 Инициализирует — : FDragTool(InLevelViewportClient->GetModeTools()) , LevelViewportClient(InLevelViewportClient) , ViewOption(LVT_Perspective) , ViewOptionOffset(FVector2D(0.f,0.f))
22 Записывает в bUseSnapping значение true
23 Записывает в bConvertDelta значение false
```

<a id="sym-1123855"></a>

## FDragTool_ViewportChange::StartDrag

Source/Editor/UnrealEd/Private/DragTool_ViewportChange.cpp, строка 26 · function

```
void FDragTool_ViewportChange::StartDrag(FEditorViewportClient * InViewportClient,const FVector & InStart,const FVector2D & InStartScreen)
```

AST · строки 26–35

```
28 Вызывает FDragTool::StartDrag(InViewportClient, InStart, InStartScreen)
30 Объявляет — FIntPoint MousePos;
31 Вызывает InViewportClient->Viewport->GetMousePos(MousePos)
33 Записывает в Start значение FVector(InStartScreen.X, InStartScreen.Y, 0) / LevelViewportClient->GetDPIScale()
34 Записывает в End значение EndWk = Start
```

<a id="sym-1123856"></a>

## FDragTool_ViewportChange::EndDrag

Source/Editor/UnrealEd/Private/DragTool_ViewportChange.cpp, строка 37 · function

```
void FDragTool_ViewportChange::EndDrag()
```

AST · строки 37–113

```
39 Записывает в ViewOptionOffset.X значение End.X - Start.X
40 Записывает в ViewOptionOffset.Y значение End.Y - Start.Y
42 Если (ViewOptionOffset.Y == 0)
44   Если (ViewOptionOffset.X == 0)
46     Записывает в ViewOption значение LVT_Perspective
48   Иначе
48     Если (ViewOptionOffset.X > 0)
50       Записывает в ViewOption значение LVT_OrthoRight
52     Иначе
54       Записывает в ViewOption значение LVT_OrthoLeft
57 Иначе
59   Объявляет — double OffsetRatio = ViewOptionOffset.X / ViewOptionOffset.Y;
60   Объявляет — double DragAngle = FMath::RadiansToDegrees(FMath::Atan(OffsetRatio));
62   Если (ViewOptionOffset.Y >= 0)
64     Если (DragAngle >= -15.f && DragAngle <= 15.f)
66       Записывает в ViewOption значение LVT_OrthoBottom
68     Иначе
68       Если (DragAngle > 75.f)
70         Записывает в ViewOption значение LVT_OrthoRight
72       Иначе
72         Если (DragAngle < -75.f)
74           Записывает в ViewOption значение LVT_OrthoLeft
77   Иначе
79     Если (DragAngle >= -15.f && DragAngle < 15.f)
81       Записывает в ViewOption значение LVT_OrthoTop
83     Иначе
83       Если (DragAngle >= 15.f && DragAngle < 75.f)
85         Записывает в ViewOption значение LVT_OrthoFront
87       Иначе
87         Если (DragAngle >= -75.f && DragAngle < -15.f)
89           Записывает в ViewOption значение LVT_OrthoBack
91         Иначе
91           Если (DragAngle >= 75.f)
93             Записывает в ViewOption значение LVT_OrthoLeft
95           Иначе
95             Если (DragAngle <= -75.f)
97               Записывает в ViewOption значение LVT_OrthoRight
102 Объявляет — double OffsetLength = FMath::RoundToFloat((End - Start).Size());
103 Если (OffsetLength >= 125.15f)
105   Вызывает LevelViewportClient->SetViewportType(ViewOption)
106   Завершает вызов без значения
109 Если (LevelViewportClient->ParentLevelEditor.IsValid())
111   Вызывает LevelViewportClient->ParentLevelEditor.Pin()->SummonLevelViewportViewOptionMenu(ViewOption)
```

<a id="sym-1123857"></a>

## FDragTool_ViewportChange::AddDelta

Source/Editor/UnrealEd/Private/DragTool_ViewportChange.cpp, строка 115 · function

```
void FDragTool_ViewportChange::AddDelta(const FVector & InDelta)
```

AST · строки 115–127

```
117 Вызывает FDragTool::AddDelta(InDelta)
119 Объявляет — FIntPoint MousePos;
120 Вызывает LevelViewportClient->Viewport->GetMousePos(MousePos)
122 Записывает в EndWk значение FVector(MousePos) / LevelViewportClient->GetDPIScale()
123 Записывает в End значение EndWk
125 Записывает в ViewOptionOffset.X значение End.X - Start.X
126 Записывает в ViewOptionOffset.Y значение End.Y - Start.Y
```

<a id="sym-1123858"></a>

## FDragTool_ViewportChange::Render

Source/Editor/UnrealEd/Private/DragTool_ViewportChange.cpp, строка 129 · function

```
void FDragTool_ViewportChange::Render(const FSceneView * View,FCanvas * Canvas)
```

AST · строки 129–133

```
131 Объявляет — FCanvasLineItem LineItem(Start, End);
132 Вызывает Canvas->DrawItem(LineItem)
```

<a id="sym-1123859"></a>

## FEdGraphNode_Comment_Utils::SyncPropertyToValue

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 27 · function

```
void FEdGraphNode_Comment_Utils::SyncPropertyToValue(UEdGraphNode_Comment * InNode,FProperty * InProperty,const T & InValue)
```

AST · строки 27–40

```
29 Если (InNode && InProperty)
31   Объявляет — T* CurrentValuePtr = InProperty->ContainerPtrToValuePtr<T>(InNode);
32   Если (*CurrentValuePtr != InValue)
34     Записывает в *CurrentValuePtr значение InValue
36     Объявляет — FPropertyChangedEvent PropertyChangedEvent(InProperty, EPropertyChangeType::Unspecified);
37     Вызывает InNode->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1123860"></a>

## UEdGraphNode_Comment::UEdGraphNode_Comment

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 46 · function

```
UEdGraphNode_Comment::UEdGraphNode_Comment(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–62

```
47 Инициализирует — : Super(ObjectInitializer)
49 Записывает в NodeWidth значение 400
50 Записывает в NodeHeight значение 100
51 Записывает в FontSize значение 18
52 Записывает в CommentColor значение FLinearColor::White
53 Записывает в bColorCommentBubble значение false
54 Записывает в MoveMode значение ECommentBoxMode::GroupMovement
56 Записывает в bCommentBubblePinned значение true
57 Записывает в bCommentBubbleVisible значение true
58 Записывает в bCommentBubbleVisible_InDetailsPanel значение true
59 Записывает в bCanResizeNode значение true
60 Записывает в bCanRenameNode значение true
61 Записывает в CommentDepth значение -1
```

<a id="sym-1123861"></a>

## UEdGraphNode_Comment::AddReferencedObjects

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 64 · function

```
void UEdGraphNode_Comment::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 64–73

```
66 Объявляет — UEdGraphNode_Comment* This = CastChecked<UEdGraphNode_Comment>(InThis);
67 Цикл — for (auto It = This->NodesUnderComment.CreateIterator(); It; ++It)
69   Вызывает Collector.AddReferencedObject(*It, This)
72 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1123862"></a>

## UEdGraphNode_Comment::PostEditChangeProperty

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 75 · function

```
void UEdGraphNode_Comment::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 75–84

```
77 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UEdGraphNode_Comment, bCommentBubbleVisible_InDetailsPanel))
79   Записывает в bCommentBubbleVisible значение bCommentBubbleVisible_InDetailsPanel
80   Записывает в bCommentBubblePinned значение bCommentBubbleVisible_InDetailsPanel
83 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1123863"></a>

## UEdGraphNode_Comment::PostPlacedNewNode

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 86 · function

```
void UEdGraphNode_Comment::PostPlacedNewNode()
```

AST · строки 86–98

```
88 Объявляет — const UClass* NodeClass = GetClass();
89 Объявляет — const UGraphEditorSettings* GraphEditorSettings = GetDefault<UGraphEditorSettings>();
93 Вызывает FEdGraphNode_Comment_Utils::SyncPropertyToValue(this, NodeClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UEdGraphNode_Comment, MoveMode)), GraphEditorSettings->DefaultCommentNodeMoveMode)
94 Вызывает FEdGraphNode_Comment_Utils::SyncPropertyToValue(this, NodeClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UEdGraphNode_Comment, CommentColor)), GraphEditorSettings->DefaultCommentNodeTitleColor)
95 Вызывает FEdGraphNode_Comment_Utils::SyncPropertyToValue(this, NodeClass->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UEdGraphNode_Comment, bCommentBubbleVisible_InDetailsPanel)), GraphEditorSettings->bShowCommentBubbleWhenZoomedOut)
97 Записывает в NodeComment значение NSLOCTEXT("K2Node", "CommentBlock_NewEmptyComment", "Comment").ToString()
```

<a id="sym-1123864"></a>

## UEdGraphNode_Comment::GetTooltipText

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 100 · function

```
FText UEdGraphNode_Comment::GetTooltipText() const
```

AST · строки 100–112

```
102 Если (CachedTooltip.IsOutOfDate(this))
104   Объявляет — FText DetailsTooltipText = FText::GetEmpty();
105   Если (!NodeDetails.IsEmpty())
107     Записывает в DetailsTooltipText значение FText::Format(FText::FromString("\n\nDetails:\n{0}"), NodeDetails)
109   Вызывает CachedTooltip.SetCachedText(FText::Format(NSLOCTEXT("K2Node", "CommentBlock_Tooltip", "Comment:\n{0}{1}"), FText::FromString(NodeComment), DetailsTooltipText), this)
111 Возвращает CachedTooltip
```

<a id="sym-1123865"></a>

## UEdGraphNode_Comment::GetDocumentationLink

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 114 · function

```
FString UEdGraphNode_Comment::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "Shared/GraphNodes/Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает TEXT("Shared/GraphNodes/Common")
```

<a id="sym-1123866"></a>

## UEdGraphNode_Comment::GetDocumentationExcerptName

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 119 · function

```
FString UEdGraphNode_Comment::GetDocumentationExcerptName() const
```

Возвращает результат TEXT с аргументами "UEdGraphNode_Comment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает TEXT("UEdGraphNode_Comment")
```

<a id="sym-1123867"></a>

## UEdGraphNode_Comment::GetIconAndTint

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 124 · function

```
FSlateIcon UEdGraphNode_Comment::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 124–130

```
126 Записывает в OutColor значение FLinearColor::White
128 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "Icons.Comment");
129 Возвращает Icon
```

<a id="sym-1123868"></a>

## UEdGraphNode_Comment::GetNodeTitle

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 132 · function

```
FText UEdGraphNode_Comment::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 132–144

```
134 Если (TitleType == ENodeTitleType::MenuTitle)
136   Возвращает NSLOCTEXT("K2Node", "NoComment_ListTitle", "Add Comment...")
138 Иначе
138   Если (TitleType == ENodeTitleType::ListView)
140     Возвращает NSLOCTEXT("K2Node", "CommentBlock_ListTitle", "Comment")
143 Возвращает FText::FromString(NodeComment)
```

<a id="sym-1123869"></a>

## UEdGraphNode_Comment::GetPinNameOverride

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 146 · function

```
FText UEdGraphNode_Comment::GetPinNameOverride(const UEdGraphPin & Pin) const
```

Возвращает результат GetNodeTitle с аргументами ENodeTitleType::ListView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает GetNodeTitle(ENodeTitleType::ListView)
```

<a id="sym-1123870"></a>

## UEdGraphNode_Comment::GetNodeCommentColor

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 151 · function

```
FLinearColor UEdGraphNode_Comment::GetNodeCommentColor() const
```

AST · строки 151–157

```
154 Возвращает (bColorCommentBubble) ? CommentColor : FLinearColor::White
```

<a id="sym-1123871"></a>

## UEdGraphNode_Comment::ResizeNode

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 159 · function

```
void UEdGraphNode_Comment::ResizeNode(const FVector2f & NewSize)
```

AST · строки 159–166

```
161 Если (bCanResizeNode)
163   Записывает в NodeHeight значение UE::LWC::FloatToIntCastChecked<int32>(NewSize.Y)
164   Записывает в NodeWidth значение UE::LWC::FloatToIntCastChecked<int32>(NewSize.X)
```

<a id="sym-1123872"></a>

## UEdGraphNode_Comment::AddNodeUnderComment

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 168 · function

```
void UEdGraphNode_Comment::AddNodeUnderComment(UObject * Object)
```

AST · строки 168–175

```
170 Если ( UEdGraphNode_Comment* ChildComment = Cast<UEdGraphNode_Comment>(Object))
172   Записывает в CommentDepth значение FMath::Min( CommentDepth, ChildComment->CommentDepth - 1 )
174 Вызывает NodesUnderComment.Add(ObjectPtrWrap(Object))
```

<a id="sym-1123873"></a>

## UEdGraphNode_Comment::ClearNodesUnderComment

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 177 · function

```
void UEdGraphNode_Comment::ClearNodesUnderComment()
```

Передаёт управление NodesUnderComment.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает NodesUnderComment.Empty()
```

<a id="sym-1123874"></a>

## UEdGraphNode_Comment::SetBounds

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 182 · function

```
void UEdGraphNode_Comment::SetBounds(const class FSlateRect & Rect)
```

AST · строки 182–190

```
184 Записывает в NodePosX значение UE::LWC::FloatToIntCastChecked<int32>(Rect.Left)
185 Записывает в NodePosY значение UE::LWC::FloatToIntCastChecked<int32>(Rect.Top)
187 Объявляет — FVector2D Size = Rect.GetSize();
188 Записывает в NodeWidth значение UE::LWC::FloatToIntCastChecked<int32>(Size.X)
189 Записывает в NodeHeight значение UE::LWC::FloatToIntCastChecked<int32>(Size.Y)
```

<a id="sym-1123875"></a>

## UEdGraphNode_Comment::GetNodesUnderComment

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 192 · function

```
const FCommentNodeSet & UEdGraphNode_Comment::GetNodesUnderComment() const
```

Возвращает результат ObjectPtrDecay с аргументами NodesUnderComment. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 192–195

```
194 Возвращает ObjectPtrDecay(NodesUnderComment)
```

<a id="sym-1123876"></a>

## UEdGraphNode_Comment::OnRenameNode

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 197 · function

```
void UEdGraphNode_Comment::OnRenameNode(const FString & NewName)
```

AST · строки 197–201

```
199 Записывает в NodeComment значение NewName
200 Вызывает CachedTooltip.MarkDirty()
```

<a id="sym-1123877"></a>

## UEdGraphNode_Comment::MakeNameValidator

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 203 · function

```
TSharedPtr<class INameValidatorInterface> UEdGraphNode_Comment::MakeNameValidator() const
```

AST · строки 203–207

```
206 Возвращает MakeShareable(new FDummyNameValidator(EValidatorResult::Ok))
```

<a id="sym-1123878"></a>

## UEdGraphNode_Comment::IsSelectedInEditor

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 209 · function

```
bool UEdGraphNode_Comment::IsSelectedInEditor() const
```

AST · строки 209–216

```
211 Если (SelectionState == ESelectionState::Inherited)
213   Возвращает Super::IsSelectedInEditor()
215 Возвращает SelectionState == ESelectionState::Selected
```

<a id="sym-1123879"></a>

## UEdGraphNode_Comment::SetSelectionState

Source/Editor/UnrealEd/Private/EdGraphNode_Comment.cpp, строка 218 · function

```
void UEdGraphNode_Comment::SetSelectionState(const ESelectionState InSelectionState)
```

Выполняет присваивание SelectionState из InSelectionState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в SelectionState значение InSelectionState
```

<a id="sym-1123880"></a>

## FEdGraphToken::Create

Source/Editor/UnrealEd/Private/EdGraphToken.cpp, строка 21 · function

```
void FEdGraphToken::Create(const UObject * InObject,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

Возвращает результат CreateInternal с аргументами InObject, Log, OutMessage, OutSourceNodes, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает CreateInternal(InObject, Log, OutMessage, OutSourceNodes, nullptr)
```

<a id="sym-1123881"></a>

## FEdGraphToken::Create

Source/Editor/UnrealEd/Private/EdGraphToken.cpp, строка 26 · function

```
void FEdGraphToken::Create(const UEdGraphPin * InPin,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

AST · строки 26–32

```
28 Если (InPin && InPin->GetOwningNode())
30   Возвращает CreateInternal(InPin->GetOwningNode(), Log, OutMessage, OutSourceNodes, InPin)
```

<a id="sym-1123882"></a>

## FEdGraphToken::Create

Source/Editor/UnrealEd/Private/EdGraphToken.cpp, строка 34 · function

```
void FEdGraphToken::Create(const TCHAR * String,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNode)
```

AST · строки 34–37

```
36 Вызывает OutMessage.AddToken( FTextToken::Create(FText::FromString(FString(String))) )
```

<a id="sym-1123883"></a>

## FEdGraphToken::Create

Source/Editor/UnrealEd/Private/EdGraphToken.cpp, строка 39 · function

```
void FEdGraphToken::Create(const FField * InField,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes)
```

AST · строки 39–42

```
41 Вызывает Create(*InField->GetPathName(), Log, OutMessage, OutSourceNodes)
```

<a id="sym-1123884"></a>

## FEdGraphToken::GetPin

Source/Editor/UnrealEd/Private/EdGraphToken.cpp, строка 44 · function

```
const UEdGraphPin * FEdGraphToken::GetPin() const
```

Возвращает результат PinBeingReferenced.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает PinBeingReferenced.Get()
```

<a id="sym-1123885"></a>

## FEdGraphToken::GetGraphObject

Source/Editor/UnrealEd/Private/EdGraphToken.cpp, строка 49 · function

```
const UObject * FEdGraphToken::GetGraphObject() const
```

Возвращает результат ObjectBeingReferenced.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ObjectBeingReferenced.Get()
```

<a id="sym-1123886"></a>

## FEdGraphToken::FEdGraphToken

Source/Editor/UnrealEd/Private/EdGraphToken.cpp, строка 54 · function

```
FEdGraphToken::FEdGraphToken(const UObject * InObject,const UEdGraphPin * InPin)
```

AST · строки 54–90

```
55 Инициализирует — : ObjectBeingReferenced(InObject) , PinBeingReferenced(InPin)
58 Если (InPin)
60   Записывает в CachedText значение InPin->GetDisplayName()
61   Если (CachedText.IsEmpty())
63     Записывает в CachedText значение NSLOCTEXT("MessageLog", "UnnamedPin", "<Unnamed>")
66 Иначе
66   Если (InObject)
68     Если (const UEdGraphNode* Node = Cast<UEdGraphNode>(InObject))
70       Записывает в CachedText значение Node->GetNodeTitle(ENodeTitleType::ListView)
72     Иначе
72       Если (const UClass* Class = Cast<UClass>(InObject))
75         Записывает в CachedText значение FBlueprintEditorUtils::GetFriendlyClassDisplayName(Class)
77       Иначе
77         Если (const UField* Field = Cast<UField>(InObject))
79           Записывает в CachedText значение Field->GetDisplayNameText()
81         Иначе
83           Записывает в CachedText значение FText::FromString(InObject->GetName())
86   Иначе
88     Записывает в CachedText значение NSLOCTEXT("MessageLog", "NoneObjectToken", "<None>")
```

<a id="sym-1123887"></a>

## FEdGraphToken::CreateInternal

Source/Editor/UnrealEd/Private/EdGraphToken.cpp, строка 92 · function

```
void FEdGraphToken::CreateInternal(const UObject * InObject,FCompilerResultsLog * Log,FTokenizedMessage & OutMessage,TArray<UEdGraphNode * > & OutSourceNodes,const UEdGraphPin * Pin)
```

AST · строки 92–126

```
94 Объявляет — UObject* SourceObject = Log->FindSourceObject(const_cast<UObject*>(InObject));
95 Вызывает OutMessage.AddToken( MakeShareable(new FEdGraphToken(SourceObject, Pin ? Log->FindSourcePin(Pin) : nullptr)))
96 Если (UEdGraphNode* SourceNode = Cast<UEdGraphNode>(SourceObject))
98   Вызывает OutSourceNodes.Add(SourceNode)
101   Если (const UEdGraph* OwningGraph = SourceNode->GetGraph())
103     Если (const UEdGraphSchema* Schema = OwningGraph->GetSchema())
105       Если (Schema->GetGraphType(OwningGraph) == GT_Macro)
107         Если (UObject* MacroSourceObject = Log->FindSourceMacroInstance(Cast<const UEdGraphNode>(InObject)))
109           Вызывает OutMessage.AddToken( FTextToken::Create( NSLOCTEXT("EdGraphToken", "FromMacroInstance", "generated from expanding")) )
110           Вызывает OutMessage.AddToken( MakeShareable(new FEdGraphToken(MacroSourceObject, nullptr)) )
111           Если (UEdGraphNode* MacroSourceNode = Cast<UEdGraphNode>(MacroSourceObject))
113             Вызывает OutSourceNodes.Add(MacroSourceNode)
121 Если (SourceObject)
124   Вызывает OutMessage.SetMessageLink(FUObjectToken::Create(SourceObject))
```

<a id="sym-1123888"></a>

## __anonaf44e0ec0111::PostProcessPastedNodePinLinks

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 51 · function

```
void __anonaf44e0ec0111::PostProcessPastedNodePinLinks(TSet<UEdGraphNode * > & InNodes)
```

AST · строки 51–102

```
53 Цикл — for (TSet<UEdGraphNode*>::TIterator It(InNodes); It; ++It)
55   Объявляет — UEdGraphNode* Node = *It;
56   Объявляет — UEdGraph* CurrentGraph = Node->GetGraph();
58   Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
60     Объявляет — UEdGraphPin* ThisPin = Node->Pins[PinIndex];
63     Если (ensure(ThisPin))
65       Цикл — for (int32 LinkIndex = 0; LinkIndex < ThisPin->LinkedTo.Num(); )
67         Объявляет — UEdGraphPin* OtherPin = ThisPin->LinkedTo[LinkIndex];
69         Если (OtherPin == nullptr)
72           Вызывает ThisPin->LinkedTo.RemoveAtSwap(LinkIndex)
74         Иначе
74           Если (!InNodes.Contains(OtherPin->GetOwningNode()))
77             Вызывает OtherPin->LinkedTo.RemoveSwap(ThisPin)
78             Вызывает ThisPin->LinkedTo.RemoveAtSwap(LinkIndex)
80           Иначе
80             Если (!OtherPin->LinkedTo.Contains(ThisPin))
83               Вызывает check(OtherPin->GetOwningNode()->GetGraph() == CurrentGraph)
84               Вызывает OtherPin->LinkedTo.Add(ThisPin)
85               Операция — ++LinkIndex
87             Иначе
90               Вызывает check(OtherPin->GetOwningNode()->GetGraph() == CurrentGraph)
91               Операция — ++LinkIndex
95     Иначе
98       Вызывает Node->Pins.RemoveAt(PinIndex--)
```

<a id="sym-1123889"></a>

## FGraphObjectTextFactory::FGraphObjectTextFactory

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 118 · function

```
FGraphObjectTextFactory::FGraphObjectTextFactory(const UEdGraph * InDestinationGraph)
```

AST · строки 118–122

```
119 Инициализирует — : FCustomizableTextObjectFactory(GWarn) , DestinationGraph(InDestinationGraph)
121 Пустое тело функции.
```

<a id="sym-1123890"></a>

## FGraphObjectTextFactory::CanCreateClass

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 125 · function

```
bool FGraphObjectTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 125–150

```
127 Если (const UEdGraphNode* DefaultNode = Cast<UEdGraphNode>(ObjectClass->GetDefaultObject()))
131   Записывает в bOmitSubObjs значение true
133   Если (DefaultNode->CanDuplicateNode())
135     Если (DestinationGraph != NULL)
137       Если (DefaultNode->CanCreateUnderSpecifiedSchema(DestinationGraph->GetSchema()))
139         Возвращает true
142     Иначе
144       Возвращает true
149 Возвращает false
```

<a id="sym-1123891"></a>

## FGraphObjectTextFactory::ProcessConstructedObject

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 152 · function

```
void FGraphObjectTextFactory::ProcessConstructedObject(UObject * CreatedObject)
```

AST · строки 152–176

```
154 Если (UEdGraphNode* Node = Cast<UEdGraphNode>(CreatedObject))
156   Объявляет — UEdGraphNode* CreatedNode = Node;
157   Если (!Node->CanPasteHere(DestinationGraph))
160     Записывает в CreatedNode значение DestinationGraph->GetSchema()->CreateSubstituteNode(CreatedNode, DestinationGraph, &InstanceGraph, ExtraNamesInUse)
161     Вызывает SubstituteNodes.Add(CreatedNode)
164   Если (Node != CreatedNode)
166     Вызывает NodesToDestroy.Add(Node)
169   Если (CreatedNode)
171     Вызывает SpawnedNodes.Add(CreatedNode)
173     Вызывает CreatedNode->GetGraph()->Nodes.Add(CreatedNode)
```

<a id="sym-1123892"></a>

## FGraphObjectTextFactory::PostProcessConstructedObjects

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 178 · function

```
void FGraphObjectTextFactory::PostProcessConstructedObjects()
```

AST · строки 178–221

```
180 Если (SubstituteNodes.Num() > 0)
182   Объявляет — FText NotificationText;
183   Если (SubstituteNodes.Contains(nullptr))
185     Если (SubstituteNodes.Num() > 1)
187       Записывает в NotificationText значение NSLOCTEXT("EdGraphUtilities", "SubstituteAndSkippedNodesWarning", "One or more copied nodes were substituted and/or could not be pasted into this graph!")
189     Иначе
191       Записывает в NotificationText значение NSLOCTEXT("EdGraphUtilities", "SkippedNodesWarning", "One or more copied nodes could not be pasted into this graph!")
194   Иначе
196     Записывает в NotificationText значение NSLOCTEXT("EdGraphUtilities", "SubstituteNodesWarning", "One or more copied nodes were substituted during paste!")
200   Объявляет — FNotificationInfo Info(NotificationText);
201   Записывает в Info.ExpireDuration значение 3.0f
202   Записывает в Info.bUseLargeFont значение false
203   Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
204   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
205   Если (Notification.IsValid())
207     Вызывает Notification->SetCompletionState(SNotificationItem::CS_None)
212 Вызывает PostProcessPastedNodePinLinks(NodesToDestroy)
214 Перебор — for (UEdGraphNode* Node : NodesToDestroy)
217   Вызывает Node->BreakAllNodeLinks()
218   Вызывает Node->Rename(NULL, GetTransientPackage())
219   Вызывает Node->MarkAsGarbage()
```

<a id="sym-1123893"></a>

## FEdGraphUtilities::PostProcessPastedNodes

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 232 · function

```
void FEdGraphUtilities::PostProcessPastedNodes(TSet<UEdGraphNode * > & SpawnedNodes)
```

AST · строки 232–248

```
235 Вызывает PostProcessPastedNodePinLinks(SpawnedNodes)
238 Цикл — for (TSet<UEdGraphNode*>::TIterator It(SpawnedNodes); It; ++It)
240   Объявляет — UEdGraphNode* Node = *It;
242   Вызывает Node->PostPasteNode()
243   Вызывает Node->ReconstructNode()
246   Вызывает Node->SetFlags(RF_Transactional)
```

<a id="sym-1123894"></a>

## FEdGraphUtilities::GetNetFromPin

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 250 · function

```
UEdGraphPin * FEdGraphUtilities::GetNetFromPin(UEdGraphPin * Pin)
```

AST · строки 250–260

```
252 Если ((Pin->Direction == EGPD_Input) && (Pin->LinkedTo.Num() > 0))
254   Возвращает Pin->LinkedTo[0]
256 Иначе
258   Возвращает Pin
```

<a id="sym-1123895"></a>

## FEdGraphUtilities::CloneGraph

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 264 · function

```
UEdGraph * FEdGraphUtilities::CloneGraph(UEdGraph * InSource,UObject * NewOuter,FCompilerResultsLog * MessageLog,bool bCloningForCompile)
```

AST · строки 264–363

```
266 Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EKismetCompilerStats_CloneGraph)
269 Объявляет — TMap<UObject*, UObject*> DuplicatedObjectList;
271 Объявляет — UObject* UseOuter = (NewOuter != nullptr) ? NewOuter : GetTransientPackage();
272 Объявляет — FObjectDuplicationParameters Parameters(InSource, UseOuter);
273 Записывает в Parameters.CreatedObjects значение &DuplicatedObjectList
275 Если (bCloningForCompile || (NewOuter == nullptr))
277   Обновляет Parameters.ApplyFlags операцией |= с RF_Transient
278   Обновляет Parameters.FlagMask операцией &= с ~RF_Transactional
281 Объявляет — UEdGraph* ClonedGraph = CastChecked<UEdGraph>(StaticDuplicateObjectEx(Parameters));
284 Объявляет — const bool bExcludeDisabledNodes = bCloningForCompile && InSource && !InSource->HasAnyFlags(RF_Transient);
287 Если (bExcludeDisabledNodes || MessageLog != nullptr)
289   Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EKismetCompilerStats_CloneGraph_PostProcess)
291   Цикл — for (TMap<UObject*, UObject*>::TIterator It(DuplicatedObjectList); It; ++It)
293     Объявляет — bool bIsExcludedNode = false;
295     Объявляет — UObject* const Source = It.Key();
296     Объявляет — UObject* const Dest = It.Value();
298     Объявляет — UEdGraphNode* SrcNode = Cast<UEdGraphNode>(Source);
299     Объявляет — UEdGraphNode* DstNode = Cast<UEdGraphNode>(Dest);
300     Если (SrcNode && DstNode)
303       Записывает в bIsExcludedNode значение bExcludeDisabledNodes && !SrcNode->IsNodeEnabled()
307       Вызывает ensure(SrcNode->Pins.Num() == DstNode->Pins.Num())
308       Цикл — for (int32 PinIdx = 0; PinIdx < SrcNode->Pins.Num() && PinIdx < DstNode->Pins.Num(); ++PinIdx)
310         Объявляет — UEdGraphPin* SrcPin = SrcNode->Pins[PinIdx];
311         Объявляет — UEdGraphPin* DstPin = DstNode->Pins[PinIdx];
312         Если (ensure(SrcPin && DstPin))
315           Если (bIsExcludedNode)
318             Если (DstPin->Direction == EGPD_Input && DstPin->LinkedTo.Num() > 0)
320               Объявляет — UEdGraphPin* PassThroughPin = DstNode->GetPassThroughPin(DstPin);
321               Если (PassThroughPin != nullptr && PassThroughPin->LinkedTo.Num() > 0)
323                 Перебор — for (UEdGraphPin* OutputPin : DstPin->LinkedTo)
325                   Перебор — for (UEdGraphPin* InputPin : PassThroughPin->LinkedTo)
327                     Вызывает InputPin->LinkedTo.Add(OutputPin)
328                     Вызывает OutputPin->LinkedTo.Add(InputPin)
334           Иначе
334             Если (MessageLog)
336               Вызывает MessageLog->NotifyIntermediatePinCreation(DstPin, SrcPin)
341       Если (bIsExcludedNode)
344         Вызывает DstNode->BreakAllNodeLinks()
347         Если (ClonedGraph)
349           Вызывает ClonedGraph->Nodes.Remove(DstNode)
355     Если (MessageLog && !bIsExcludedNode)
357       Вызывает MessageLog->NotifyIntermediateObjectCreation(Dest, Source)
362 Возвращает ClonedGraph
```

<a id="sym-1123896"></a>

## FEdGraphUtilities::CloneAndMergeGraphIn

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 366 · function

```
void FEdGraphUtilities::CloneAndMergeGraphIn(UEdGraph * MergeTarget,UEdGraph * SourceGraph,FCompilerResultsLog & MessageLog,bool bRequireSchemaMatch,bool bInIsCompiling,TArray<UEdGraphNode * > * OutClonedNodes)
```

AST · строки 366–384

```
369 Объявляет — UEdGraph* ClonedGraph = CloneGraph(SourceGraph, NULL, &MessageLog, true);
370 Вызывает MergeChildrenGraphsIn(ClonedGraph, ClonedGraph, bRequireSchemaMatch, false, &MessageLog)
373 Если (OutClonedNodes != NULL)
375   Вызывает OutClonedNodes->Append(ClonedGraph->Nodes)
379 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(MergeTarget);
380 Объявляет — const bool bIsLoading = Blueprint ? Blueprint->bIsRegeneratingOnLoad : false;
383 Вызывает ClonedGraph->MoveNodesToAnotherGraph(MergeTarget, IsAsyncLoading() || bIsLoading, bInIsCompiling)
```

<a id="sym-1123897"></a>

## FEdGraphUtilities::MergeChildrenGraphsIn

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 387 · function

```
void FEdGraphUtilities::MergeChildrenGraphsIn(UEdGraph * MergeTarget,UEdGraph * ParentGraph,bool bRequireSchemaMatch,bool bInIsCompiling,FCompilerResultsLog * MessageLog)
```

AST · строки 387–422

```
390 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(MergeTarget);
391 Объявляет — const bool bIsLoading = Blueprint ? Blueprint->bIsRegeneratingOnLoad : false;
394 Цикл — for (int32 Index = 0; Index < ParentGraph->SubGraphs.Num(); ++Index)
396   Объявляет — UEdGraph* ChildGraph = ParentGraph->SubGraphs[Index];
398   Объявляет — auto NodeOwner = Cast<const UEdGraphNode>(ChildGraph ? ChildGraph->GetOuter() : nullptr);
399   Объявляет — const bool bNonVirtualGraph = NodeOwner ? NodeOwner->ShouldMergeChildGraphs() : true;
402   Объявляет — auto ChildSchema = ChildGraph ? ChildGraph->GetSchema() : nullptr;
403   Объявляет — auto TargetSchema = MergeTarget ? MergeTarget->GetSchema() : nullptr;
404   Объявляет — const bool bSchemaMatches = ChildSchema && TargetSchema && ChildSchema->GetClass()->IsChildOf(TargetSchema->GetClass());
405   Объявляет — const bool bDoMerge = bNonVirtualGraph && (!bRequireSchemaMatch || bSchemaMatches);
406   Если (bDoMerge)
409     Если (bSchemaMatches)
411       Вызывает ChildGraph->MoveNodesToAnotherGraph(MergeTarget, IsAsyncLoading() || bIsLoading, bInIsCompiling)
413     Иначе
413       Если (bRequireSchemaMatch && NodeOwner && MessageLog)
416         Вызывает MessageLog->Error(*NSLOCTEXT("EdGraphUtilities", "CannotMergeChildGraph_Error", "Unable to merge child graph for node @@. The child graph's schema is incompatible with the outer graph.").ToString(), MessageLog->FindSourceObject(NodeOwner))
419     Вызывает MergeChildrenGraphsIn(MergeTarget, ChildGraph, bRequireSchemaMatch, bInIsCompiling, MessageLog)
```

<a id="sym-1123898"></a>

## FEdGraphUtilities::RenameGraphCloseToName

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 425 · function

```
void FEdGraphUtilities::RenameGraphCloseToName(UEdGraph * Graph,const FString & BaseName,int32 StartIndex)
```

AST · строки 425–442

```
427 Объявляет — FString NewName = BaseName;
429 Объявляет — int32 NameIndex = StartIndex;
430 Цикл — for (;;)
432   Если (Graph->Rename(*NewName, Graph->GetOuter(), REN_Test))
434     Объявляет — UBlueprint* BP = FBlueprintEditorUtils::FindBlueprintForGraphChecked(Graph);
435     Вызывает Graph->Rename(*NewName, Graph->GetOuter(), (BP->bIsRegeneratingOnLoad ? REN_AllowPackageLinkerMismatch : 0) | REN_DontCreateRedirectors)
436     Завершает вызов без значения
439   Записывает в NewName значение FString::Printf(TEXT("%s_%d"), *BaseName, NameIndex)
440   Операция — ++NameIndex
```

<a id="sym-1123899"></a>

## FEdGraphUtilities::RenameGraphToNameOrCloseToName

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 444 · function

```
void FEdGraphUtilities::RenameGraphToNameOrCloseToName(UEdGraph * Graph,const FString & DesiredName)
```

AST · строки 444–455

```
446 Если (Graph->Rename(*DesiredName, Graph->GetOuter(), REN_Test))
448   Объявляет — UBlueprint* BP = FBlueprintEditorUtils::FindBlueprintForGraphChecked(Graph);
449   Вызывает Graph->Rename(*DesiredName, Graph->GetOuter(), (BP->bIsRegeneratingOnLoad ? REN_AllowPackageLinkerMismatch : 0) | REN_DontCreateRedirectors)
451 Иначе
453   Вызывает RenameGraphCloseToName(Graph, DesiredName)
```

<a id="sym-1123900"></a>

## FEdGraphUtilities::ExportNodesToText

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 458 · function

```
void FEdGraphUtilities::ExportNodesToText(TSet<UObject * > NodesToExport,FString & ExportedText)
```

AST · строки 458–481

```
461 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
463 Объявляет — FStringOutputDevice Archive;
464 Объявляет — const FExportObjectInnerContext Context;
467 Объявляет — UObject* LastOuter = NULL;
468 Цикл — for (TSet<UObject*>::TConstIterator NodeIt(NodesToExport); NodeIt; ++NodeIt)
470   Объявляет — UObject* Node = *NodeIt;
473   Объявляет — UObject* ThisOuter = Node->GetOuter();
474   Вызывает check((LastOuter == ThisOuter) || (LastOuter == NULL))
475   Записывает в LastOuter значение ThisOuter
477   Вызывает UExporter::ExportToOutputDevice(&Context, Node, NULL, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified|PPF_Copy|PPF_Delimited, false, ThisOuter)
480 Записывает в ExportedText значение Archive
```

<a id="sym-1123901"></a>

## FEdGraphUtilities::ImportNodesFromText

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 484 · function

```
void FEdGraphUtilities::ImportNodesFromText(UEdGraph * DestinationGraph,const FString & TextToImport,TSet<UEdGraphNode * > & ImportedNodeSet)
```

AST · строки 484–497

```
487 Объявляет — FGraphObjectTextFactory Factory(DestinationGraph);
488 Вызывает Factory.ProcessBuffer(DestinationGraph, RF_Transactional, TextToImport)
491 Вызывает FEdGraphUtilities::PostProcessPastedNodes(Factory.SpawnedNodes)
494 Вызывает UEdGraphPin::ResolveAllPinReferences()
496 Вызывает ImportedNodeSet.Append(Factory.SpawnedNodes)
```

<a id="sym-1123902"></a>

## FEdGraphUtilities::CanImportNodesFromText

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 499 · function

```
bool FEdGraphUtilities::CanImportNodesFromText(const UEdGraph * DestinationGraph,const FString & TextToImport)
```

AST · строки 499–503

```
501 Объявляет — FGraphObjectTextFactory Factory(DestinationGraph);
502 Возвращает Factory.CanCreateObjectsFromText(TextToImport)
```

<a id="sym-1123903"></a>

## FEdGraphUtilities::CalculateApproximateNodeBoundaries

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 505 · function

```
FIntRect FEdGraphUtilities::CalculateApproximateNodeBoundaries(const TArray<UEdGraphNode * > & Nodes)
```

AST · строки 505–529

```
507 Объявляет — int32 MinNodeX = +(int32)(1<<30);
508 Объявляет — int32 MinNodeY = +(int32)(1<<30);
509 Объявляет — int32 MaxNodeX = -(int32)(1<<30);
510 Объявляет — int32 MaxNodeY = -(int32)(1<<30);
512 Цикл — for (auto NodeIt(Nodes.CreateConstIterator()); NodeIt; ++NodeIt)
514   Объявляет — UEdGraphNode* Node = *NodeIt;
515   Если (Node)
518     Записывает в MinNodeX значение FMath::Min<int32>(MinNodeX, Node->NodePosX)
519     Записывает в MinNodeY значение FMath::Min<int32>(MinNodeY, Node->NodePosY)
520     Записывает в MaxNodeX значение FMath::Max<int32>(MaxNodeX, Node->NodePosX + Node->NodeWidth)
521     Записывает в MaxNodeY значение FMath::Max<int32>(MaxNodeY, Node->NodePosY + Node->NodeHeight)
525 Объявляет — const int32 AverageNodeWidth = 200;
526 Объявляет — const int32 AverageNodeHeight = 128;
528 Возвращает FIntRect(MinNodeX, MinNodeY, MaxNodeX + AverageNodeWidth, MaxNodeY + AverageNodeHeight)
```

<a id="sym-1123904"></a>

## FEdGraphUtilities::CopyCommonState

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 531 · function

```
void FEdGraphUtilities::CopyCommonState(UEdGraphNode * OldNode,UEdGraphNode * NewNode)
```

AST · строки 531–539

```
534 Записывает в NewNode->NodePosX значение OldNode->NodePosX
535 Записывает в NewNode->NodePosY значение OldNode->NodePosY
536 Записывает в NewNode->NodeWidth значение OldNode->NodeWidth
537 Записывает в NewNode->NodeHeight значение OldNode->NodeHeight
538 Записывает в NewNode->NodeComment значение OldNode->NodeComment
```

<a id="sym-1123905"></a>

## FEdGraphUtilities::IsSetParam

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 541 · function

```
bool FEdGraphUtilities::IsSetParam(const UFunction * Function,const FName ParameterName)
```

AST · строки 541–575

```
543 Если (Function == nullptr)
545   Возвращает false
548 Объявляет — const FString& RawMetaData = Function->GetMetaData(FBlueprintMetadata::MD_SetParam);
549 Если (RawMetaData.IsEmpty())
551   Возвращает false
554 Объявляет — TArray<FString> SetParamPinGroups;
556 Вызывает RawMetaData.ParseIntoArray(SetParamPinGroups, TEXT(","), true)
559 Если (SetParamPinGroups.Num() > 0)
561   Объявляет — TArray<FString> GroupEntries;
562   Объявляет — const FString ParameterNameStr = ParameterName.ToString();
563   Перебор — for (const FString& Entry : SetParamPinGroups)
565     Вызывает GroupEntries.Reset()
566     Вызывает Entry.ParseIntoArray(GroupEntries, TEXT("|"), true)
567     Если (GroupEntries.Contains(ParameterNameStr))
569       Возвращает true
574 Возвращает false
```

<a id="sym-1123906"></a>

## FEdGraphUtilities::IsMapParam

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 577 · function

```
bool FEdGraphUtilities::IsMapParam(const UFunction * Function,const FName ParameterName)
```

AST · строки 577–609

```
579 Если (Function == nullptr)
581   Возвращает false
584 Объявляет — const FString& MapParamMetaData = Function->GetMetaData(FBlueprintMetadata::MD_MapParam);
585 Объявляет — const FString& MapValueParamMetaData = Function->GetMetaData(FBlueprintMetadata::MD_MapValueParam);
586 Объявляет — const FString& MapKeyParamMetaData = Function->GetMetaData(FBlueprintMetadata::MD_MapKeyParam);
587 Если (MapParamMetaData.IsEmpty() && MapValueParamMetaData.IsEmpty() && MapKeyParamMetaData.IsEmpty() )
589   Возвращает false
592 Объявляет — TArray<FString> GroupEntries;
593 Объявляет — const FString ParameterNameStr = ParameterName.ToString();
595 Объявляет — const auto PipeSeparatedStringContains = [&GroupEntries, &ParameterNameStr](const FString& List) { GroupEntries.Reset(); List.ParseIntoArray(GroupEntries, TEXT("|"), true); if (GroupEntries.Contains(ParameterNameStr)) { return true; } return false; };
606 Возвращает PipeSeparatedStringContains(MapParamMetaData) || PipeSeparatedStringContains(MapValueParamMetaData) || PipeSeparatedStringContains(MapKeyParamMetaData)
```

<a id="sym-1123907"></a>

## FEdGraphUtilities::IsMapParam::__anonaf44e0ec0202

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 596 · function

```
FEdGraphUtilities::IsMapParam::__anonaf44e0ec0202(const FString& List)
```

Лямбда AST · строки 596–604

```
595 Захват лямбды — [&GroupEntries, &ParameterNameStr]
597 Вызывает GroupEntries.Reset()
598 Вызывает List.ParseIntoArray(GroupEntries, TEXT("|"), true)
599 Если (GroupEntries.Contains(ParameterNameStr))
601   Возвращает true
603 Возвращает false
```

<a id="sym-1123908"></a>

## FEdGraphUtilities::IsArrayDependentParam

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 611 · function

```
bool FEdGraphUtilities::IsArrayDependentParam(const UFunction * Function,const FName ParameterName)
```

AST · строки 611–628

```
613 Если (Function == nullptr)
615   Возвращает false
618 Объявляет — const FString& DependentPinMetaData = Function->GetMetaData(FBlueprintMetadata::MD_ArrayDependentParam);
619 Если ( DependentPinMetaData.IsEmpty() )
621   Возвращает false
624 Объявляет — TArray<FString> TypeDependentPinNames;
625 Вызывает DependentPinMetaData.ParseIntoArray(TypeDependentPinNames, TEXT(","), true)
627 Возвращает TypeDependentPinNames.Contains(ParameterName.ToString())
```

<a id="sym-1123909"></a>

## FEdGraphUtilities::IsDynamicContainerParam

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 630 · function

```
bool FEdGraphUtilities::IsDynamicContainerParam(const UFunction * Function,const FName ParameterName)
```

AST · строки 630–633

```
632 Возвращает FEdGraphUtilities::IsArrayDependentParam(Function, ParameterName) || FEdGraphUtilities::IsMapParam(Function, ParameterName) || FEdGraphUtilities::IsSetParam(Function, ParameterName)
```

<a id="sym-1123910"></a>

## FEdGraphUtilities::FindArrayParamPin

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 635 · function

```
UEdGraphPin * FEdGraphUtilities::FindArrayParamPin(const UFunction * Function,const UEdGraphNode * Node)
```

Возвращает результат FEdGraphUtilities::FindPinFromMetaData с аргументами Function, Node, FBlueprintMetadata::MD_ArrayParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает FEdGraphUtilities::FindPinFromMetaData(Function, Node, FBlueprintMetadata::MD_ArrayParam)
```

<a id="sym-1123911"></a>

## FEdGraphUtilities::FindSetParamPin

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 640 · function

```
UEdGraphPin * FEdGraphUtilities::FindSetParamPin(const UFunction * Function,const UEdGraphNode * Node)
```

Возвращает результат FEdGraphUtilities::FindPinFromMetaData с аргументами Function, Node, FBlueprintMetadata::MD_SetParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–643

```
642 Возвращает FEdGraphUtilities::FindPinFromMetaData(Function, Node, FBlueprintMetadata::MD_SetParam)
```

<a id="sym-1123912"></a>

## FEdGraphUtilities::FindMapParamPin

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 645 · function

```
UEdGraphPin * FEdGraphUtilities::FindMapParamPin(const UFunction * Function,const UEdGraphNode * Node)
```

Возвращает результат FEdGraphUtilities::FindPinFromMetaData с аргументами Function, Node, FBlueprintMetadata::MD_MapParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает FEdGraphUtilities::FindPinFromMetaData(Function, Node, FBlueprintMetadata::MD_MapParam)
```

<a id="sym-1123913"></a>

## FEdGraphUtilities::FindPinFromMetaData

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 650 · function

```
UEdGraphPin * FEdGraphUtilities::FindPinFromMetaData(const UFunction * Function,const UEdGraphNode * Node,FName MetaData)
```

AST · строки 650–682

```
652 Если (!Function || !Node)
654   Возвращает nullptr
657 Если (!Function->HasMetaData(MetaData))
659   Возвращает nullptr
662 Объявляет — const FString& PinMetaData = Function->GetMetaData(MetaData);
663 Объявляет — TArray<FString> ParamPinGroups;
664 Вызывает PinMetaData.ParseIntoArray(ParamPinGroups, TEXT(","), true)
666 Перебор — for (const FString& Entry : ParamPinGroups)
669   Объявляет — TArray<FString> GroupEntries;
670   Вызывает Entry.ParseIntoArray(GroupEntries, TEXT("|"), true)
672   Перебор — for(const FString& PinName : GroupEntries)
674     Если (UEdGraphPin* Pin = Node->FindPin(PinName))
676       Возвращает Pin
681 Возвращает nullptr
```

<a id="sym-1123914"></a>

## FEdGraphUtilities::RegisterVisualNodeFactory

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 684 · function

```
void FEdGraphUtilities::RegisterVisualNodeFactory(TSharedPtr<FGraphPanelNodeFactory> NewFactory)
```

Передаёт управление VisualNodeFactories.Add с аргументами NewFactory. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает VisualNodeFactories.Add(NewFactory)
```

<a id="sym-1123915"></a>

## FEdGraphUtilities::UnregisterVisualNodeFactory

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 689 · function

```
void FEdGraphUtilities::UnregisterVisualNodeFactory(TSharedPtr<FGraphPanelNodeFactory> OldFactory)
```

Передаёт управление VisualNodeFactories.Remove с аргументами OldFactory. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает VisualNodeFactories.Remove(OldFactory)
```

<a id="sym-1123916"></a>

## FEdGraphUtilities::RegisterVisualPinFactory

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 694 · function

```
void FEdGraphUtilities::RegisterVisualPinFactory(TSharedPtr<FGraphPanelPinFactory> NewFactory)
```

Передаёт управление VisualPinFactories.Add с аргументами NewFactory. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает VisualPinFactories.Add(NewFactory)
```

<a id="sym-1123917"></a>

## FEdGraphUtilities::UnregisterVisualPinFactory

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 699 · function

```
void FEdGraphUtilities::UnregisterVisualPinFactory(TSharedPtr<FGraphPanelPinFactory> OldFactory)
```

Передаёт управление VisualPinFactories.Remove с аргументами OldFactory. Сам вызов записан как отдельная инструкция.

AST · строки 699–702

```
701 Вызывает VisualPinFactories.Remove(OldFactory)
```

<a id="sym-1123918"></a>

## FEdGraphUtilities::RegisterVisualPinConnectionFactory

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 704 · function

```
void FEdGraphUtilities::RegisterVisualPinConnectionFactory(TSharedPtr<FGraphPanelPinConnectionFactory> NewFactory)
```

Передаёт управление VisualPinConnectionFactories.Add с аргументами NewFactory. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает VisualPinConnectionFactories.Add(NewFactory)
```

<a id="sym-1123919"></a>

## FEdGraphUtilities::UnregisterVisualPinConnectionFactory

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 709 · function

```
void FEdGraphUtilities::UnregisterVisualPinConnectionFactory(TSharedPtr<FGraphPanelPinConnectionFactory> OldFactory)
```

Передаёт управление VisualPinConnectionFactories.Remove с аргументами OldFactory. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает VisualPinConnectionFactories.Remove(OldFactory)
```

<a id="sym-1123920"></a>

## FEdGraphUtilities::CopyPinDefaults

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 715 · function

```
void FEdGraphUtilities::CopyPinDefaults(const UEdGraphNode * NodeFrom,UEdGraphNode * NodeTo)
```

AST · строки 715–742

```
717 Вызывает check(NodeFrom && NodeTo)
719 Объявляет — UK2Node_EditablePinBase* WithUserDefinedPins = Cast<UK2Node_EditablePinBase>(NodeTo);
721 Перебор — for (UEdGraphPin* ToPin : NodeTo->Pins)
723   Если (UEdGraphPin * FromPin = NodeFrom->FindPin(ToPin->GetName()))
725     Записывает в ToPin->DefaultValue значение FromPin->DefaultValue
726     Записывает в ToPin->DefaultObject значение FromPin->DefaultObject
727     Записывает в ToPin->DefaultTextValue значение FromPin->DefaultTextValue
729     Если (WithUserDefinedPins)
732       Вызывает WithUserDefinedPins->PinDefaultValueChanged(FromPin)
734     Иначе
738       Записывает в ToPin->AutogeneratedDefaultValue значение FromPin->DefaultValue
```

<a id="sym-1123921"></a>

## FEdGraphUtilities::GetPinConnectionMap

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 744 · function

```
void FEdGraphUtilities::GetPinConnectionMap(const UEdGraphNode * Node,TMap<FString,TSet<UEdGraphPin * >> & OutPinConnections)
```

AST · строки 744–775

```
746 Вызывает check(Node)
748 Перебор — for (UEdGraphPin* Pin : Node->Pins)
750   Если (Pin != nullptr)
752     Объявляет — FString PinName = Pin->GetName();
755     Если (!OutPinConnections.Contains(PinName))
757       Вызывает OutPinConnections.Add(PinName, TSet<UEdGraphPin*>())
759     Иначе
762       Переходит к следующей итерации — continue;
765     Перебор — for (UEdGraphPin* ConnectedPin : Pin->LinkedTo)
767       Если (ConnectedPin != nullptr)
770         Вызывает OutPinConnections[PinName].Add(ConnectedPin)
```

<a id="sym-1123922"></a>

## FEdGraphUtilities::ReconnectPinMap

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 777 · function

```
void FEdGraphUtilities::ReconnectPinMap(UEdGraphNode * Node,const TMap<FString,TSet<UEdGraphPin * >> & PinConnections)
```

AST · строки 777–793

```
779 Вызывает check(Node)
781 Перебор — for (UEdGraphPin* const NewPin : Node->Pins)
783   Объявляет — const FString& NewPinName = NewPin->GetName();
784   Если (PinConnections.Contains(NewPinName))
787     Перебор — for (UEdGraphPin* OldPin : PinConnections[NewPinName])
789       Вызывает NewPin->MakeLinkTo(OldPin)
```

<a id="sym-1123923"></a>

## FEdGraphUtilities::FNodeVisitor::TraverseNodes

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 795 · function

```
void FEdGraphUtilities::FNodeVisitor::TraverseNodes(UEdGraphNode * Node)
```

Границы Ctags · строки 795–819

```
797 Вызывает VisitedNodes.Add(Node)
798 Вызывает TouchNode(Node)
801 Цикл — for (int32 i = 0; i < Node->Pins.Num(); ++i)
803   Объявляет — UEdGraphPin* MyPin = Node->Pins[i];
806   Цикл — for (int32 j = 0; j < MyPin->LinkedTo.Num(); ++j)
808     Объявляет — UEdGraphPin* OtherPin = MyPin->LinkedTo[j];
809     Если (OtherPin)
811       Объявляет — UEdGraphNode* OtherNode = OtherPin->GetOwningNodeUnchecked();
812       Если (OtherNode && !VisitedNodes.Contains(OtherNode))
814         Вызывает TraverseNodes(OtherNode)
```

<a id="sym-1123924"></a>

## FWeakGraphPinPtr::operator =

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 824 · function

```
void FWeakGraphPinPtr::operator =(const class UEdGraphPin * Pin)
```

AST · строки 824–836

```
826 Записывает в PinReference значение Pin
827 Если (Pin && !Pin->IsPendingKill())
829   Записывает в PinName значение Pin->PinName
830   Записывает в NodeObjectPtr значение Pin->GetOwningNode()
832 Иначе
834   Вызывает Reset()
```

<a id="sym-1123925"></a>

## FWeakGraphPinPtr::Get

Source/Editor/UnrealEd/Private/EdGraphUtilities.cpp, строка 838 · function

```
UEdGraphPin * FWeakGraphPinPtr::Get()
```

AST · строки 838–861

```
840 Если (UEdGraphNode* Node = NodeObjectPtr.Get())
843   Объявляет — UEdGraphPin* Pin = PinReference.Get();
844   Если (Pin == nullptr || Pin->GetOuter() != Node)
846     Перебор — for (UEdGraphPin* TestPin : Node->Pins)
848       Если (TestPin->PinName == PinName)
850         Записывает в Pin значение TestPin
851         Записывает в PinReference значение Pin
852         Выходит из ближайшего цикла или switch — break;
857   Возвращает Pin
860 Возвращает nullptr
```

<a id="sym-1123926"></a>

## FEdMode::FEdMode

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 22 · function

```
FEdMode::FEdMode()
```

AST · строки 22–26

```
23 Инициализирует — : CurrentTool(nullptr)
25 Записывает в bDrawKillZ значение true
```

<a id="sym-1123927"></a>

## FEdMode::~FEdMode

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 28 · function

```
FEdMode::~FEdMode()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1123928"></a>

## FEdMode::OnModeUnregistered

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 32 · function

```
void FEdMode::OnModeUnregistered(FEditorModeID ModeID)
```

AST · строки 32–39

```
34 Если ( ModeID == Info.ID )
37   Вызывает Owner->DestroyMode(ModeID)
```

<a id="sym-1123929"></a>

## FEdMode::MouseEnter

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 41 · function

```
bool FEdMode::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 41–49

```
43 Если ( GetCurrentTool() )
45   Возвращает GetCurrentTool()->MouseEnter( ViewportClient, Viewport, x, y )
48 Возвращает false
```

<a id="sym-1123930"></a>

## FEdMode::MouseLeave

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 51 · function

```
bool FEdMode::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 51–59

```
53 Если ( GetCurrentTool() )
55   Возвращает GetCurrentTool()->MouseLeave( ViewportClient, Viewport )
58 Возвращает false
```

<a id="sym-1123931"></a>

## FEdMode::MouseMove

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 61 · function

```
bool FEdMode::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 61–69

```
63 Если ( GetCurrentTool() )
65   Возвращает GetCurrentTool()->MouseMove( ViewportClient, Viewport, x, y )
68 Возвращает false
```

<a id="sym-1123932"></a>

## FEdMode::ReceivedFocus

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 71 · function

```
bool FEdMode::ReceivedFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 71–79

```
73 Если ( GetCurrentTool() )
75   Возвращает GetCurrentTool()->ReceivedFocus( ViewportClient, Viewport )
78 Возвращает false
```

<a id="sym-1123933"></a>

## FEdMode::LostFocus

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 81 · function

```
bool FEdMode::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 81–89

```
83 Если ( GetCurrentTool() )
85   Возвращает GetCurrentTool()->LostFocus( ViewportClient, Viewport )
88 Возвращает false
```

<a id="sym-1123934"></a>

## FEdMode::CapturedMouseMove

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 91 · function

```
bool FEdMode::CapturedMouseMove(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 InMouseX,int32 InMouseY)
```

AST · строки 91–99

```
93 Если ( GetCurrentTool() )
95   Возвращает GetCurrentTool()->CapturedMouseMove( InViewportClient, InViewport, InMouseX, InMouseY )
98 Возвращает false
```

<a id="sym-1123935"></a>

## FEdMode::InputKey

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 101 · function

```
bool FEdMode::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 101–110

```
104 Если ((GetCurrentTool() != nullptr) && GetCurrentTool()->InputKey(ViewportClient, Viewport, Key, Event))
106   Возвращает true
109 Возвращает false
```

<a id="sym-1123936"></a>

## FEdMode::InputAxis

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 112 · function

```
bool FEdMode::InputAxis(FEditorViewportClient * InViewportClient,FViewport * Viewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime)
```

AST · строки 112–121

```
114 Объявляет — FModeTool* Tool = GetCurrentTool();
115 Если (Tool)
117   Возвращает Tool->InputAxis(InViewportClient, Viewport, ControllerId, Key, Delta, DeltaTime)
120 Возвращает false
```

<a id="sym-1123937"></a>

## FEdMode::InputDelta

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 123 · function

```
bool FEdMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 123–136

```
125 Если (FLegacyEdModeWidgetHelper::InputDelta(InViewportClient, InViewport, InDrag, InRot, InScale))
127   Возвращает true
130 Если (GetCurrentTool())
132   Возвращает GetCurrentTool()->InputDelta(InViewportClient,InViewport,InDrag,InRot,InScale)
135 Возвращает false
```

<a id="sym-1123938"></a>

## FEdMode::UsesTransformWidget

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 138 · function

```
bool FEdMode::UsesTransformWidget() const
```

AST · строки 138–146

```
140 Если (GetCurrentTool())
142   Возвращает GetCurrentTool()->UseWidget()
145 Возвращает true
```

<a id="sym-1123939"></a>

## FEdMode::UsesTransformWidget

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 148 · function

```
bool FEdMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

Возвращает результат FLegacyEdModeWidgetHelper::UsesTransformWidget с аргументами CheckMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FLegacyEdModeWidgetHelper::UsesTransformWidget(CheckMode)
```

<a id="sym-1123940"></a>

## FEdMode::UsesPropertyWidgets

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 153 · function

```
bool FEdMode::UsesPropertyWidgets() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 153–156

```
155 Возвращает false
```

<a id="sym-1123941"></a>

## FEdMode::BoxSelect

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 158 · function

```
bool FEdMode::BoxSelect(FBox & InBox,bool InSelect)
```

AST · строки 158–166

```
160 Объявляет — bool bResult = false;
161 Если ( GetCurrentTool() )
163   Записывает в bResult значение GetCurrentTool()->BoxSelect( InBox, InSelect )
165 Возвращает bResult
```

<a id="sym-1123942"></a>

## FEdMode::FrustumSelect

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 168 · function

```
bool FEdMode::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect)
```

AST · строки 168–176

```
170 Объявляет — bool bResult = false;
171 Если ( GetCurrentTool() )
173   Записывает в bResult значение GetCurrentTool()->FrustumSelect( InFrustum, InViewportClient, InSelect )
175 Возвращает bResult
```

<a id="sym-1123943"></a>

## FEdMode::SelectNone

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 178 · function

```
void FEdMode::SelectNone()
```

AST · строки 178–184

```
180 Если ( GetCurrentTool() )
182   Вызывает GetCurrentTool()->SelectNone()
```

<a id="sym-1123944"></a>

## FEdMode::Tick

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 186 · function

```
void FEdMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 186–192

```
188 Если ( GetCurrentTool() )
190   Вызывает GetCurrentTool()->Tick(ViewportClient,DeltaTime)
```

<a id="sym-1123945"></a>

## FEdMode::HandleClick

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 194 · function

```
bool FEdMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 194–202

```
196 Если (FLegacyEdModeWidgetHelper::HandleClick(InViewportClient, HitProxy, Click))
198   Возвращает true
201 Возвращает false
```

<a id="sym-1123946"></a>

## FEdMode::Enter

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 204 · function

```
void FEdMode::Enter()
```

AST с фрагментами · строки 204–217

```
208 Цикл — for ( FSelectionIterator It( *Owner->GetSelectedActors() ) ; It ; ++It )
210   Объявляет — AActor* SelectedActor = CastChecked<AActor>( *It );
211   Вызывает SelectedActor->MarkComponentsRenderStateDirty()
214 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FEditorDelegates::EditorModeIDEnter.Broadcast(GetID());
216 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1123947"></a>

## FEdMode::Exit

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 219 · function

```
void FEdMode::Exit()
```

AST с фрагментами · строки 219–224

```
221 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FEditorDelegates::EditorModeIDExit.Broadcast(GetID());
223 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1123948"></a>

## FEdMode::GetVertexTexture

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 226 · function

```
UTexture2D * FEdMode::GetVertexTexture()
```

AST · строки 226–229

```
228 Возвращает GEngine->DefaultBSPVertexTexture
```

<a id="sym-1123949"></a>

## FEdMode::SetCurrentTool

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 231 · function

```
void FEdMode::SetCurrentTool(EModeTools InID)
```

AST · строки 231–237

```
233 Записывает в CurrentTool значение FindTool( InID )
234 Вызывает check( CurrentTool )
236 Вызывает CurrentToolChanged()
```

<a id="sym-1123950"></a>

## FEdMode::SetCurrentTool

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 239 · function

```
void FEdMode::SetCurrentTool(FModeTool * InModeTool)
```

AST · строки 239–245

```
241 Записывает в CurrentTool значение InModeTool
242 Вызывает check(CurrentTool)
244 Вызывает CurrentToolChanged()
```

<a id="sym-1123951"></a>

## FEdMode::FindTool

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 247 · function

```
FModeTool * FEdMode::FindTool(EModeTools InID)
```

AST · строки 247–259

```
249 Цикл — for( int32 x = 0 ; x < Tools.Num() ; ++x )
251   Если ( Tools[x]->GetID() == InID )
253     Возвращает Tools[x]
257 Вызывает UE_LOGF(LogEditorModes, Fatal, "FEdMode::FindTool failed to find tool %d", (int32)InID)
258 Возвращает NULL
```

<a id="sym-1123952"></a>

## FEdMode::Render

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 261 · function

```
void FEdMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 261–270

```
264 Если (FModeTool* Tool = GetCurrentTool())
266   Вызывает Tool->Render( View, Viewport, PDI )
269 Вызывает FLegacyEdModeWidgetHelper::Render(View, Viewport, PDI)
```

<a id="sym-1123953"></a>

## FEdMode::DrawHUD

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 272 · function

```
void FEdMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 272–286

```
275 Объявляет — FModeTool* Tool = GetCurrentTool();
276 Если ( Tool )
278   Вызывает Tool->DrawHUD( ViewportClient, Viewport, View, Canvas )
282 Если (ShowModeWidgets())
284   Вызывает FLegacyEdModeWidgetHelper::DrawHUD(ViewportClient, Viewport, View, Canvas)
```

<a id="sym-1123954"></a>

## FEdMode::UsesToolkits

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 288 · function

```
bool FEdMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 288–291

```
290 Возвращает false
```

<a id="sym-1123955"></a>

## FEdMode::GetWorld

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 293 · function

```
UWorld * FEdMode::GetWorld() const
```

Возвращает результат Owner->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает Owner->GetWorld()
```

<a id="sym-1123956"></a>

## FEdMode::GetModeManager

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 298 · function

```
FEditorModeTools * FEdMode::GetModeManager() const
```

AST · строки 298–301

```
300 Возвращает Owner
```

<a id="sym-1123957"></a>

## FEdMode::RequestDeletion

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 303 · function

```
void FEdMode::RequestDeletion()
```

AST · строки 303–306

```
305 Вызывает Owner->DeactivateMode(GetID())
```

<a id="sym-1123958"></a>

## FEdMode::StartTracking

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 308 · function

```
bool FEdMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 308–316

```
310 Объявляет — bool bResult = false;
311 Если ( GetCurrentTool() )
313   Записывает в bResult значение GetCurrentTool()->StartModify()
315 Возвращает bResult
```

<a id="sym-1123959"></a>

## FEdMode::EndTracking

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 318 · function

```
bool FEdMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 318–326

```
320 Объявляет — bool bResult = false;
321 Если ( GetCurrentTool() )
323   Записывает в bResult значение GetCurrentTool()->EndModify()
325 Возвращает bResult
```

<a id="sym-1123960"></a>

## FEdMode::IsSnapRotationEnabled

Source/Editor/UnrealEd/Private/EdMode.cpp, строка 328 · function

```
bool FEdMode::IsSnapRotationEnabled()
```

AST · строки 328–331

```
330 Возвращает GetDefault<ULevelEditorViewportSettings>()->RotGridEnabled
```

<a id="sym-1123961"></a>

## FReimportManager::Instance

Source/Editor/UnrealEd/Private/Editor.cpp, строка 203 · function

```
FReimportManager * FReimportManager::Instance()
```

AST · строки 203–207

```
205 Объявляет — static FReimportManager Inst;
206 Возвращает &Inst
```

<a id="sym-1123962"></a>

## FReimportManager::RegisterHandler

Source/Editor/UnrealEd/Private/Editor.cpp, строка 209 · function

```
void FReimportManager::RegisterHandler(FReimportHandler & InHandler)
```

AST · строки 209–213

```
211 Вызывает Handlers.AddUnique( &InHandler )
212 Записывает в bHandlersNeedSorting значение true
```

<a id="sym-1123963"></a>

## FReimportManager::UnregisterHandler

Source/Editor/UnrealEd/Private/Editor.cpp, строка 215 · function

```
void FReimportManager::UnregisterHandler(FReimportHandler & InHandler)
```

Передаёт управление Handlers.Remove с аргументами  &InHandler . Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает Handlers.Remove( &InHandler )
```

<a id="sym-1123964"></a>

## FReimportManager::CanReimport

Source/Editor/UnrealEd/Private/Editor.cpp, строка 220 · function

```
bool FReimportManager::CanReimport(UObject * Obj,TArray<FString> * ReimportSourceFilenames) const
```

AST · строки 220–246

```
222 Если ( Obj )
224   Объявляет — TArray<FString> SourceFilenames;
225   Цикл — for( int32 HandlerIndex = 0; HandlerIndex < Handlers.Num(); ++HandlerIndex )
227     Вызывает SourceFilenames.Empty()
228     Если ( Handlers[ HandlerIndex ]->CanReimport(Obj, SourceFilenames) )
230       Если (ReimportSourceFilenames != nullptr)
232         Записывает в (*ReimportSourceFilenames) значение SourceFilenames
235       Возвращает true
240 Если (ReimportSourceFilenames != nullptr)
242   Вызывает ReimportSourceFilenames->Empty()
245 Возвращает false
```

<a id="sym-1123965"></a>

## FReimportManager::UpdateReimportPaths

Source/Editor/UnrealEd/Private/Editor.cpp, строка 248 · function

```
void FReimportManager::UpdateReimportPaths(UObject * Obj,const TArray<FString> & InFilenames)
```

AST · строки 248–262

```
250 Если (Obj)
252   Вызывает SortHandlersIfNeeded()
254   Объявляет — TArray<FString> UnusedExistingFilenames;
255   Объявляет — auto* Handler = Handlers.FindByPredicate([&](FReimportHandler* InHandler){ return InHandler->CanReimport(Obj, UnusedExistingFilenames); });
256   Если (Handler)
258     Вызывает (*Handler)->SetReimportPaths(Obj, InFilenames)
259     Вызывает Obj->MarkPackageDirty()
```

<a id="sym-1123966"></a>

## FReimportManager::UpdateReimportPaths::__anonee10329c0102

Source/Editor/UnrealEd/Private/Editor.cpp, строка 255 · function

```
FReimportManager::UpdateReimportPaths::__anonee10329c0102(FReimportHandler* InHandler)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [&]
255 Возвращает InHandler->CanReimport(Obj, UnusedExistingFilenames)
```

<a id="sym-1123967"></a>

## FReimportManager::UpdateReimportPath

Source/Editor/UnrealEd/Private/Editor.cpp, строка 264 · function

```
void FReimportManager::UpdateReimportPath(UObject * Obj,const FString & Filename,int32 SourceFileIndex)
```

AST · строки 264–325

```
266 Если (Obj)
268   Вызывает SortHandlersIfNeeded()
270   Объявляет — TArray<FString> UnusedExistingFilenames;
271   Объявляет — auto* Handler = Handlers.FindByPredicate([&](FReimportHandler* InHandler) { return InHandler->CanReimport(Obj, UnusedExistingFilenames); });
272   Если (Handler)
274     Если (SourceFileIndex == INDEX_NONE)
276       Объявляет — TArray<FString> Filenames;
277       Вызывает Filenames.Add(Filename)
278       Вызывает (*Handler)->SetReimportPaths(Obj, Filenames)
280     Иначе
282       Вызывает (*Handler)->SetReimportPaths(Obj, Filename, SourceFileIndex)
284     Вызывает Obj->MarkPackageDirty()
286   Иначе
291     Если (SourceFileIndex == INDEX_NONE)
293       Объявляет — TArray<FString> FileNames;
294       Вызывает FileNames.Add(Filename)
296       Объявляет — TArray<FString> OutFileNames;
298       Цикл — for (int32 HandlerIndex = 0; HandlerIndex < Handlers.Num(); ++HandlerIndex)
300         Вызывает OutFileNames.Empty()
301         Вызывает Handlers[HandlerIndex]->SetReimportPaths(Obj, FileNames)
302         Если (Handlers[HandlerIndex]->CanReimport(Obj, OutFileNames))
304           Выходит из ближайшего цикла или switch — break;
308     Иначе
310       Объявляет — TArray<FString> FileNames;
311       Цикл — for (int32 HandlerIndex = 0; HandlerIndex < Handlers.Num(); ++HandlerIndex)
313         Вызывает FileNames.Empty()
314         Вызывает Handlers[HandlerIndex]->SetReimportPaths(Obj, Filename, SourceFileIndex)
315         Если (Handlers[HandlerIndex]->CanReimport(Obj, FileNames))
317           Выходит из ближайшего цикла или switch — break;
322     Вызывает Obj->MarkPackageDirty()
```

<a id="sym-1123968"></a>

## FReimportManager::UpdateReimportPath::__anonee10329c0202

Source/Editor/UnrealEd/Private/Editor.cpp, строка 271 · function

```
FReimportManager::UpdateReimportPath::__anonee10329c0202(FReimportHandler* InHandler)
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [&]
271 Возвращает InHandler->CanReimport(Obj, UnusedExistingFilenames)
```

<a id="sym-1123969"></a>

## FReimportManager::Reimport

Source/Editor/UnrealEd/Private/Editor.cpp, строка 328 · function

```
bool FReimportManager::Reimport(UObject * Obj,bool bAskForNewFileIfMissing,bool bShowNotification,FString PreferredReimportFile,FReimportHandler * SpecifiedReimportHandler,int32 SourceFileIndex,bool bForceNewFile,bool bAutomated,bool bInForceShowDialog)
```

AST · строки 328–341

```
330 Объявляет — UE::Interchange::FAssetImportResultRef ImportResult = ReimportAsync(Obj, bAskForNewFileIfMissing, bShowNotification, PreferredReimportFile, SpecifiedReimportHandler, SourceFileIndex, bForceNewFile, bAutomated, bInForceShowDialog);
331 Вызывает ImportResult->WaitUntilDone()
332 Объявляет — const TArray<UInterchangeResult*>& Results = ImportResult->GetResults()->GetResults();
333 Перебор — for (const UInterchangeResult* InterchangeResult : Results)
335   Если (InterchangeResult->IsA<UInterchangeResultError_ReimportFail>())
337     Возвращает false
340 Возвращает true
```

<a id="sym-1123970"></a>

## FReimportManager::ReimportAsync

Source/Editor/UnrealEd/Private/Editor.cpp, строка 343 · function

```
UE::Interchange::FAssetImportResultRef FReimportManager::ReimportAsync(UObject * Obj,bool bAskForNewFileIfMissing,bool bShowNotification,FString PreferredReimportFile,FReimportHandler * SpecifiedReimportHandler,int32 SourceFileIndex,bool bForceNewFile,bool bAutomated,bool bInForceShowDialog)
```

AST · строки 343–693

```
345 Объявляет — UE::Interchange::FAssetImportResultRef ImportResultSynchronous = MakeShared< UE::Interchange::FImportResult, ESPMode::ThreadSafe >();
347 Вызывает PreReimport.Broadcast( Obj )
349 Объявляет — bool bUseInterchangeFramework = UInterchangeManager::IsInterchangeImportEnabled();
349 Операция — ;
350 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
352 Объявляет — const int32 RealSourceFileIndex = SourceFileIndex == INDEX_NONE ? 0 : SourceFileIndex;
354 Объявляет — bool bSuccess = false;
355 Если ( Obj )
357   Вызывает SortHandlersIfNeeded()
359   Объявляет — bool bValidSourceFilename = false;
360   Объявляет — TArray<FString> SourceFilenames;
362   Объявляет — FReimportHandler *CanReimportHandler = SpecifiedReimportHandler;
363   Если (CanReimportHandler)
365     Вызывает CanReimportHandler->SetPreferredReimportPath(PreferredReimportFile)
367   Объявляет — auto TryToSetCanReimportHandler = [&]() { for (int32 HandlerIndex = 0; HandlerIndex < Handlers.Num(); ++HandlerIndex) { SourceFilenames.Empty(); Handlers[HandlerIndex]->SetPreferredReimportPath(PreferredReimportFile); if (Handlers[HandlerIndex]->CanReimport(Obj, SourceFilenames)) { CanReimportHandler = Handlers[HandlerIndex]; break; } } };
381   Если (CanReimportHandler == nullptr || !CanReimportHandler->CanReimport(Obj, SourceFilenames))
383     Вызывает TryToSetCanReimportHandler()
386   Объявляет — bool bHasSourceFile = false;
387   Если (CanReimportHandler == nullptr)
389     Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(Obj))
391       Объявляет — FAssetData AssetData(Obj);
392       Объявляет — FAssetSourceFilesArgs GetSourceFilesArgs;
393       Записывает в GetSourceFilesArgs.Assets значение TConstArrayView<FAssetData>(&AssetData, 1)
396       Записывает в GetSourceFilesArgs.FilePathFormat значение EPathUse::Display
398       Вызывает AssetDefinition->GetSourceFiles(GetSourceFilesArgs, [&bHasSourceFile](const FAssetSourceFilesResult& AssetImportInfo) { bHasSourceFile = true; return false; })
406     Если (!bHasSourceFile)
408       Если (SourceFilenames.IsValidIndex(RealSourceFileIndex))
410         Вызывает SourceFilenames[RealSourceFileIndex].Empty()
412       Иначе
415         Вызывает SourceFilenames.AddDefaulted(RealSourceFileIndex - (SourceFilenames.Num() - 1))
419       Цикл — for (int32 FileIndex = 0; FileIndex < SourceFilenames.Num(); ++FileIndex)
421         Вызывает GetNewReimportPath(Obj, SourceFilenames, FileIndex)
424       Вызывает UpdateReimportPath(Obj, SourceFilenames[RealSourceFileIndex], RealSourceFileIndex)
427       Записывает в bForceNewFile значение false
429       Вызывает TryToSetCanReimportHandler()
433   Если (CanReimportHandler != nullptr)
435     Объявляет — TArray<int32> MissingFileIndex;
438     Объявляет — bool bMissingFiles = false;
439     Если (!bForceNewFile && SourceFilenames.Num() > 0)
441       Цикл — for (int32 FileIndex = 0; FileIndex < SourceFilenames.Num(); ++FileIndex)
443         Если (SourceFilenames[FileIndex].IsEmpty() || IFileManager::Get().FileSize(*SourceFilenames[FileIndex]) == INDEX_NONE || (bForceNewFile && SourceFileIndex == FileIndex))
445           Если (SourceFileIndex == INDEX_NONE || SourceFileIndex == FileIndex)
447             Вызывает MissingFileIndex.AddUnique(FileIndex)
448             Записывает в bMissingFiles значение true
453     Иначе
455       Если (bForceNewFile)
457         Если (SourceFilenames.IsValidIndex(RealSourceFileIndex))
459           Вызывает SourceFilenames[RealSourceFileIndex].Empty()
461         Иначе
464           Вызывает SourceFilenames.AddDefaulted(RealSourceFileIndex - (SourceFilenames.Num() - 1))
468       Вызывает MissingFileIndex.AddUnique(RealSourceFileIndex)
469       Записывает в bMissingFiles значение true
472     Записывает в bValidSourceFilename значение true
473     Если ((bAskForNewFileIfMissing || !PreferredReimportFile.IsEmpty()) && bMissingFiles )
475       Если (!bAskForNewFileIfMissing && !PreferredReimportFile.IsEmpty())
477         Вызывает SourceFilenames.Empty()
478         Вызывает SourceFilenames.Add(PreferredReimportFile)
480       Иначе
482         Перебор — for (int32 FileIndex : MissingFileIndex)
484           Вызывает GetNewReimportPath(Obj, SourceFilenames, FileIndex)
487       Объявляет — bool bAllSourceFileEmpty = true;
488       Цикл — for (int32 SourceIndex = 0; SourceIndex < SourceFilenames.Num(); ++SourceIndex)
490         Если (!SourceFilenames[SourceIndex].IsEmpty())
492           Записывает в bAllSourceFileEmpty значение false
493           Выходит из ближайшего цикла или switch — break;
496       Если ( SourceFilenames.Num() == 0 || bAllSourceFileEmpty)
499         Записывает в bValidSourceFilename значение false
500         Записывает в bShowNotification значение false
501         Вызывает SourceFilenames.Empty()
503       Иначе
506         Цикл — for (int32 SourceIndex = 0; SourceIndex < SourceFilenames.Num(); ++SourceIndex)
508           Если (!SourceFilenames[SourceIndex].IsEmpty())
510             Вызывает CanReimportHandler->SetReimportPaths(Obj, SourceFilenames[SourceIndex], SourceIndex)
515     Иначе
515       Если (!PreferredReimportFile.IsEmpty() && !SourceFilenames.Contains(PreferredReimportFile))
518         Вызывает CanReimportHandler->SetReimportPaths(Obj, PreferredReimportFile, SourceFileIndex)
520         Если (SourceFilenames.IsValidIndex(RealSourceFileIndex))
522           Записывает в SourceFilenames[RealSourceFileIndex] значение PreferredReimportFile
526     Если ( bValidSourceFilename )
533       Объявляет — const FString ReimportFilename = SourceFilenames.IsValidIndex(RealSourceFileIndex) ? SourceFilenames[RealSourceFileIndex] : FString();
534       Объявляет — const FString ReimportFilenameExtension = FPaths::GetExtension(ReimportFilename).ToLower();
536       Если (InterchangeManager.ConvertImportData(Obj, ReimportFilenameExtension))
538         Цикл — for (int32 NewFileHandlerIndex = 0; NewFileHandlerIndex < Handlers.Num(); ++NewFileHandlerIndex)
540           Вызывает SourceFilenames.Empty()
541           Если (!PreferredReimportFile.IsEmpty())
543             Вызывает Handlers[NewFileHandlerIndex]->SetPreferredReimportPath(PreferredReimportFile)
545           Если (Handlers[NewFileHandlerIndex]->CanReimport(Obj, SourceFilenames))
547             Записывает в CanReimportHandler значение Handlers[NewFileHandlerIndex]
548             Выходит из ближайшего цикла или switch — break;
554       Если (bUseInterchangeFramework && CanReimportHandler->IsInterchangeFactory())
557         Вызывает SourceFilenames.Empty()
558         Если ( CanReimportHandler->CanReimport(Obj, SourceFilenames) )
560           Вызывает check( SourceFilenames.Num() > 0 )
562           Объявляет — int32 RealValidSourceFileIndex = SourceFilenames.IsValidIndex(RealSourceFileIndex) ? RealSourceFileIndex : 0;
563           Объявляет — UE::Interchange::FScopedSourceData ScopedSourceData(SourceFilenames[RealValidSourceFileIndex]);
564           Вызывает CanReimportHandler->SetReimportSourceIndex(Obj, SourceFileIndex)
565           Если (InterchangeManager.CanTranslateSourceData(ScopedSourceData.GetSourceData()))
567             Объявляет — FImportAssetParameters ImportAssetParameters;
568             Записывает в ImportAssetParameters.bIsAutomated значение bAutomated || GIsAutomationTesting || FApp::IsUnattended() || IsRunningCommandlet() || GIsRunningUnattendedScript
569             Записывает в ImportAssetParameters.ReimportAsset значение Obj
570             Записывает в ImportAssetParameters.ReimportSourceIndex значение SourceFileIndex
571             Записывает в ImportAssetParameters.bForceShowDialog значение bInForceShowDialog
572             Объявляет — UE::Interchange::FAssetImportResultRef ImportResult = InterchangeManager.ImportAssetAsync(FString(), ScopedSourceData.GetSourceData(), ImportAssetParameters);
574             Объявляет — TFunction<void(UE::Interchange::FImportResult&)> AppendAndBroadcastImportResultIfNeeded = [](UE::Interchange::FImportResult& Result) { UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager(); TStrongObjectPtr<UInterchangeResultsContainer> ResultsContainer(Result.GetResults()); InterchangeManager.OnBatchImportComplete.Broadcast(ResultsContainer); };
582             Вызывает ImportResult->OnDone(AppendAndBroadcastImportResultIfNeeded)
584             Возвращает ImportResult
592       Объявляет — const bool bOriginalAutomated = CanReimportHandler->IsAutomatedReimport();
593       Вызывает CanReimportHandler->SetAutomatedReimport(bAutomated)
594       Объявляет — const bool bOriginalForceShowDialog = CanReimportHandler->IsForceShowDialog();
595       Вызывает CanReimportHandler->SetForceShowDialog(bInForceShowDialog)
598       Объявляет — EReimportResult::Type Result = CanReimportHandler->Reimport( Obj, SourceFileIndex );
600       Вызывает CanReimportHandler->SetForceShowDialog(bOriginalForceShowDialog)
601       Вызывает CanReimportHandler->SetAutomatedReimport(bOriginalAutomated)
604       Если ( Result == EReimportResult::Succeeded && IsValid(Obj))
606         Вызывает Obj->PostEditChange()
607         Вызывает GEditor->BroadcastObjectReimported(Obj)
608         Если (FEngineAnalytics::IsAvailable())
610           Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
611           Вызывает Attributes.Add( FAnalyticsEventAttribute( TEXT( "ObjectType" ), Obj->GetClass()->GetName() ) )
612           Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.AssetReimported"), Attributes)
614         Записывает в bSuccess значение true
616       Иначе
616         Если ( Result == EReimportResult::Cancelled )
618           Записывает в bShowNotification значение false
623   Если ( bShowNotification )
626     Объявляет — FText NotificationText;
627     Если ( bSuccess )
629       Если ( bValidSourceFilename )
631         Объявляет — const FString FirstLeafFilename = FPaths::GetCleanFilename(SourceFilenames[0]);
633         Если ( SourceFilenames.Num() == 1 )
635           Объявляет — FFormatNamedArguments Args;
636           Вызывает Args.Add( TEXT("ObjectName"), FText::FromString( Obj->GetName() ) )
637           Вызывает Args.Add( TEXT("ObjectType"), FText::FromString( Obj->GetClass()->GetName() ) )
638           Вызывает Args.Add( TEXT("SourceFile"), FText::FromString( FirstLeafFilename ) )
639           Записывает в NotificationText значение FText::Format( LOCTEXT("ReimportSuccessfulFrom", "Successfully Reimported: {ObjectName} ({ObjectType}) from file ({SourceFile})"), Args )
641         Иначе
643           Объявляет — FFormatNamedArguments Args;
644           Вызывает Args.Add( TEXT("ObjectName"), FText::FromString( Obj->GetName() ) )
645           Вызывает Args.Add( TEXT("ObjectType"), FText::FromString( Obj->GetClass()->GetName() ) )
646           Вызывает Args.Add( TEXT("SourceFile"), FText::FromString( FirstLeafFilename ) )
647           Вызывает Args.Add( TEXT("Number"), SourceFilenames.Num() - 1 )
648           Записывает в NotificationText значение FText::Format( LOCTEXT("ReimportSuccessfulMultiple", "Successfuly Reimported: {ObjectName} ({ObjectType}) from file ({SourceFile}) and {Number} more"), Args )
651       Иначе
653         Объявляет — FFormatNamedArguments Args;
654         Вызывает Args.Add( TEXT("ObjectName"), FText::FromString( Obj->GetName() ) )
655         Вызывает Args.Add( TEXT("ObjectType"), FText::FromString( Obj->GetClass()->GetName() ) )
656         Записывает в NotificationText значение FText::Format( LOCTEXT("ReimportSuccessful", "Successfully Reimported: {ObjectName} ({ObjectType})"), Args )
659     Иначе
661       Объявляет — FFormatNamedArguments Args;
662       Вызывает Args.Add( TEXT("ObjectName"), FText::FromString( Obj->GetName() ) )
663       Вызывает Args.Add( TEXT("ObjectType"), FText::FromString( Obj->GetClass()->GetName() ) )
664       Записывает в NotificationText значение FText::Format( LOCTEXT("ReimportFailed", "Failed to Reimport: {ObjectName} ({ObjectType})"), Args )
667     Объявляет — FNotificationInfo Info(NotificationText);
668     Записывает в Info.ExpireDuration значение 3.0f
669     Записывает в Info.bUseLargeFont значение false
670     Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
671     Если ( Notification.IsValid() )
673       Вызывает Notification->SetCompletionState( bSuccess ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail )
678 Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects({Obj})
681 Вызывает PostReimport.Broadcast( Obj, bSuccess )
683 Вызывает GEditor->RedrawAllViewports()
685 Если (!bSuccess)
688   Вызывает ImportResultSynchronous->GetResults()->Add<UInterchangeResultError_ReimportFail>()
690 Вызывает ImportResultSynchronous->SetDone()
692 Возвращает ImportResultSynchronous
```

<a id="sym-1123971"></a>

## FReimportManager::ReimportAsync::__anonee10329c0302

Source/Editor/UnrealEd/Private/Editor.cpp, строка 368 · function

```
FReimportManager::ReimportAsync::__anonee10329c0302()
```

Лямбда AST · строки 368–379

```
367 Захват лямбды — [&]
369 Цикл — for (int32 HandlerIndex = 0; HandlerIndex < Handlers.Num(); ++HandlerIndex)
371   Вызывает SourceFilenames.Empty()
372   Вызывает Handlers[HandlerIndex]->SetPreferredReimportPath(PreferredReimportFile)
373   Если (Handlers[HandlerIndex]->CanReimport(Obj, SourceFilenames))
375     Записывает в CanReimportHandler значение Handlers[HandlerIndex]
376     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1123972"></a>

## FReimportManager::ReimportAsync::__anonee10329c0402

Source/Editor/UnrealEd/Private/Editor.cpp, строка 399 · function

```
FReimportManager::ReimportAsync::__anonee10329c0402(const FAssetSourceFilesResult& AssetImportInfo)
```

Лямбда AST · строки 399–403

```
398 Захват лямбды — [&bHasSourceFile]
400 Записывает в bHasSourceFile значение true
402 Возвращает false
```

<a id="sym-1123973"></a>

## FReimportManager::ReimportAsync::__anonee10329c0502

Source/Editor/UnrealEd/Private/Editor.cpp, строка 576 · function

```
FReimportManager::ReimportAsync::__anonee10329c0502(UE::Interchange::FImportResult& Result)
```

Лямбда AST · строки 576–580

```
575 Захват лямбды — []
577 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
578 Объявляет — TStrongObjectPtr<UInterchangeResultsContainer> ResultsContainer(Result.GetResults());
579 Вызывает InterchangeManager.OnBatchImportComplete.Broadcast(ResultsContainer)
```

<a id="sym-1123974"></a>

## FReimportManager::ValidateAllSourceFileAndReimport

Source/Editor/UnrealEd/Private/Editor.cpp, строка 695 · function

```
void FReimportManager::ValidateAllSourceFileAndReimport(TArray<UObject * > & ToImportObjects,bool bShowNotification,int32 SourceFileIndex,bool bForceNewFile,bool bAutomated)
```

AST · строки 695–852

```
698 Объявляет — TArray<UObject*> CopyOfSelectedAssets;
699 Объявляет — TMap<UObject*, TArray<int32>> MissingFileSelectedAssets;
700 Перебор — for (UObject *Asset : ToImportObjects)
702   Объявляет — TArray<FString> SourceFilenames;
703   Если (this->CanReimport(Asset, &SourceFilenames))
705     Если (SourceFilenames.Num() == 0)
707       Объявляет — TArray<int32>& SourceIndexArray = MissingFileSelectedAssets.FindOrAdd(Asset);
708       Если (SourceIndexArray.Num() == 0)
711         Вызывает SourceIndexArray.Add(INDEX_NONE)
714     Иначе
716       Объявляет — bool bMissingFile = false;
718       Цикл — for (int32 FileIndex = 0; FileIndex < SourceFilenames.Num(); ++FileIndex)
720         Объявляет — FString SourceFilename = SourceFilenames[FileIndex];
721         Если (SourceFilename.IsEmpty() || IFileManager::Get().FileSize(*SourceFilename) == INDEX_NONE || (bForceNewFile && (FileIndex == SourceFileIndex || SourceFileIndex == INDEX_NONE)))
723           Объявляет — TArray<int32>& SourceIndexArray = MissingFileSelectedAssets.FindOrAdd(Asset);
724           Вызывает SourceIndexArray.Add(FileIndex)
725           Записывает в bMissingFile значение true
729       Если (!bMissingFile)
731         Вызывает CopyOfSelectedAssets.Add(Asset)
735   Иначе
737     Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(Asset))
739       Объявляет — FAssetData AssetData(Asset);
740       Объявляет — FAssetSourceFilesArgs GetSourceFilesArgs;
741       Записывает в GetSourceFilesArgs.Assets значение TConstArrayView<FAssetData>(&AssetData, 1)
744       Записывает в GetSourceFilesArgs.FilePathFormat значение EPathUse::Display
746       Объявляет — bool bHasSourceFile = false;
747       Вызывает AssetDefinition->GetSourceFiles(GetSourceFilesArgs, [&bHasSourceFile](const FAssetSourceFilesResult& AssetImportInfo) { bHasSourceFile = true; return false; })
754       Если (!bHasSourceFile)
756         Объявляет — TArray<int32>& SourceIndexArray = MissingFileSelectedAssets.FindOrAdd(Asset);
757         Если (SourceIndexArray.Num() == 0)
760           Вызывает SourceIndexArray.Add(INDEX_NONE)
767 Если (MissingFileSelectedAssets.Num() > 0)
773   Объявляет — EAppReturnType::Type UserChoice = EAppReturnType::Type::Yes;
774   Если (!bForceNewFile && MissingFileSelectedAssets.Num() > 1)
777     Объявляет — FFormatNamedArguments Arguments;
778     Вызывает Arguments.Add(TEXT("MissingNumber"), FText::FromString(FString::FromInt(MissingFileSelectedAssets.Num())))
779     Объявляет — int MaxListFile = 100;
780     Объявляет — FString AssetToFileListString;
781     Перебор — for (auto Kvp : MissingFileSelectedAssets)
783       Объявляет — UObject *Asset = Kvp.Key;
784       Объявляет — const TArray<int32>& SourceIndexArray = Kvp.Value;
785       Обновляет AssetToFileListString операцией += с TEXT("\n")
786       Если (MaxListFile == 0)
788         Обновляет AssetToFileListString операцией += с TEXT("...")
789         Выходит из ближайшего цикла или switch — break;
791       Объявляет — TArray<FString> SourceFilenames;
792       Если (this->CanReimport(Asset, &SourceFilenames))
794         Операция — MaxListFile--
795         Перебор — for (int32 FileIndex : SourceIndexArray)
797           Если (SourceFilenames.IsValidIndex(FileIndex))
799             Обновляет AssetToFileListString операцией += с FString::Printf(TEXT("Asset %s -> Missing file %s"), *(Asset->GetName()), *(SourceFilenames[FileIndex]))
804     Вызывает Arguments.Add(TEXT("AssetToFileList"), FText::FromString(AssetToFileListString))
805     Объявляет — FText DialogText = FText::Format(LOCTEXT("ReimportMissingFileChoiceDialogMessage", "There is {MissingNumber} assets with missing source file path. Do you want to specify a new source file path for each asset?\n \"No\" will skip the reimport of all asset with a missing source file path.\n \"Cancel\" will cancel the whole reimport.\n{AssetToFileList}"), Arguments);
806     Объявляет — const FText Title = LOCTEXT("ReimportMissingFileChoiceDialogMessageTitle", "Reimport missing files");
808     Записывает в UserChoice значение FMessageDialog::Open(EAppMsgType::YesNoCancel, DialogText, Title)
812   Если (UserChoice == EAppReturnType::Type::Yes)
814     Объявляет — bool bCancelAll = true;
816     Перебор — for (auto Kvp : MissingFileSelectedAssets)
818       Объявляет — UObject *Asset = Kvp.Key;
819       Объявляет — const TArray<int32>& SourceIndexArray = Kvp.Value;
820       Перебор — for (int32 FileIndex : SourceIndexArray)
822         Объявляет — TArray<FString> SourceFilenames;
823         Вызывает GetNewReimportPath(Asset, SourceFilenames, FileIndex)
825         Объявляет — int32 RealSourceFileIndex = FileIndex == INDEX_NONE ? 0 : FileIndex;
826         Если (!SourceFilenames.IsValidIndex(RealSourceFileIndex) || SourceFilenames[RealSourceFileIndex].IsEmpty())
828           Переходит к следующей итерации — continue;
830         Записывает в bCancelAll значение false
831         Вызывает UpdateReimportPath(Asset, SourceFilenames[RealSourceFileIndex], RealSourceFileIndex)
833         Записывает в bForceNewFile значение false
836       Если (bCancelAll)
838         Завершает вызов без значения
841       Вызывает CopyOfSelectedAssets.Add(Asset)
844   Иначе
844     Если (UserChoice == EAppReturnType::Type::Cancel)
846       Завершает вызов без значения
851 Вызывает FReimportManager::Instance()->ReimportMultiple(CopyOfSelectedAssets, /*bAskForNewFileIfMissing=*/false, bShowNotification, TEXT(""), nullptr, SourceFileIndex, /*bForceNewFile=*/false, bAutomated)
```

<a id="sym-1123975"></a>

## FReimportManager::ValidateAllSourceFileAndReimport::__anonee10329c0602

Source/Editor/UnrealEd/Private/Editor.cpp, строка 748 · function

```
FReimportManager::ValidateAllSourceFileAndReimport::__anonee10329c0602(const FAssetSourceFilesResult& AssetImportInfo)
```

Лямбда AST · строки 748–752

```
747 Захват лямбды — [&bHasSourceFile]
749 Записывает в bHasSourceFile значение true
751 Возвращает false
```

<a id="sym-1123976"></a>

## FReimportManager::AddReferencedObjects

Source/Editor/UnrealEd/Private/Editor.cpp, строка 854 · function

```
void FReimportManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 854–864

```
856 Перебор — for(FReimportHandler* Handler : Handlers)
858   Объявляет — TObjectPtr<UObject>* Obj = Handler->GetFactoryObject();
859   Если (Obj && *Obj)
861     Вызывает Collector.AddReferencedObject(*Obj)
```

<a id="sym-1123977"></a>

## FReimportManager::SortHandlersIfNeeded

Source/Editor/UnrealEd/Private/Editor.cpp, строка 866 · function

```
void FReimportManager::SortHandlersIfNeeded()
```

AST · строки 866–874

```
868 Если (bHandlersNeedSorting)
871   Вызывает Handlers.Sort([](const FReimportHandler& A, const FReimportHandler& B) { return A.GetPriority() > B.GetPriority(); })
872   Записывает в bHandlersNeedSorting значение false
```

<a id="sym-1123978"></a>

## FReimportManager::SortHandlersIfNeeded::__anonee10329c0702

Source/Editor/UnrealEd/Private/Editor.cpp, строка 871 · function

```
FReimportManager::SortHandlersIfNeeded::__anonee10329c0702(const FReimportHandler& A, const FReimportHandler& B)
```

Лямбда AST · строки 871–871

```
871 Захват лямбды — []
871 Возвращает A.GetPriority() > B.GetPriority()
```

<a id="sym-1123979"></a>

## FReimportManager::OnInterchangePostReimported

Source/Editor/UnrealEd/Private/Editor.cpp, строка 876 · function

```
void FReimportManager::OnInterchangePostReimported(UObject * ReimportAsset) const
```

AST · строки 876–897

```
878 Если (!ReimportAsset)
880   Завершает вызов без значения
883 Если (FEngineAnalytics::IsAvailable())
885   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
886   Вызывает Attributes.Add(FAnalyticsEventAttribute(TEXT("ObjectType"), ReimportAsset->GetClass()->GetName()))
887   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.AssetReimported"), Attributes)
890 Вызывает PostReimport.Broadcast(ReimportAsset, true)
892 Если (GEditor)
894   Вызывает GEditor->BroadcastObjectReimported(ReimportAsset)
895   Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1123980"></a>

## FReimportManager::ReimportMultiple

Source/Editor/UnrealEd/Private/Editor.cpp, строка 899 · function

```
bool FReimportManager::ReimportMultiple(TArrayView<UObject * > Objects,bool bAskForNewFileIfMissing,bool bShowNotification,FString PreferredReimportFile,FReimportHandler * SpecifiedReimportHandler,int32 SourceFileIndex,bool bForceNewFile,bool bAutomated)
```

AST · строки 899–939

```
901 Объявляет — bool bBulkSuccess = true;
903 Объявляет — FScopedSlowTask BulkReimportTask((float)Objects.Num(), LOCTEXT("BulkReimport_Title", "Reimporting..."));
905 Перебор — for(UObject* CurrentObject : Objects)
907   Если (CurrentObject)
909     Объявляет — FText SingleTaskTest = FText::Format(LOCTEXT("BulkReimport_SingleItem", "Reimporting {0}"), FText::FromString(CurrentObject->GetName()));
910     Объявляет — FScopedSlowTask SingleObjectTask(1.0f, SingleTaskTest);
911     Вызывает SingleObjectTask.EnterProgressFrame(1.0f)
912     Объявляет — UE::Interchange::FAssetImportResultRef ImportResult = ReimportAsync(CurrentObject, bAskForNewFileIfMissing, bShowNotification, PreferredReimportFile, SpecifiedReimportHandler, SourceFileIndex, bForceNewFile, bAutomated);
913     Объявляет — const bool bAsync = ImportResult->GetStatus() == UE::Interchange::FImportResult::EStatus::InProgress;
914     Объявляет — bool bResultSuccess = true;
915     Если (!bAsync)
917       Объявляет — const TArray<UInterchangeResult*>& Results = ImportResult->GetResults()->GetResults();
918       Перебор — for (const UInterchangeResult* InterchangeResult : Results)
920         Если (InterchangeResult->IsA<UInterchangeResultError_ReimportFail>())
922           Записывает в bResultSuccess значение false
926     Записывает в bBulkSuccess значение bBulkSuccess && bResultSuccess
929   Вызывает BulkReimportTask.EnterProgressFrame(1.0f)
933 Цикл — for (int32 HandlerIndex = 0; HandlerIndex < Handlers.Num(); ++HandlerIndex)
935   Вызывает Handlers[HandlerIndex]->PostImportCleanUp()
938 Возвращает bBulkSuccess
```

<a id="sym-1123981"></a>

## FReimportManager::GetNewReimportPath

Source/Editor/UnrealEd/Private/Editor.cpp, строка 941 · function

```
void FReimportManager::GetNewReimportPath(UObject * Obj,TArray<FString> & InOutFilenames,int32 SourceFileIndex)
```

AST · строки 941–1138

```
943 Объявляет — int32 RealSourceFileIndex = SourceFileIndex == INDEX_NONE ? 0 : SourceFileIndex;
944 Объявляет — TArray<UObject*> ReturnObjects;
945 Объявляет — FString FileTypes;
946 Объявляет — FString AllExtensions;
947 Объявляет — TArray<UFactory*> Factories;
950 Объявляет — bool bAllowMultiSelect = SourceFileIndex == INDEX_NONE && InOutFilenames.Num() > 1;
951 Если (bAllowMultiSelect)
953   Вызывает InOutFilenames.Empty()
955 Иначе
957   Если (!InOutFilenames.IsValidIndex(RealSourceFileIndex))
959     Вызывает InOutFilenames.AddZeroed(RealSourceFileIndex - InOutFilenames.Num() + 1)
961   Вызывает InOutFilenames[RealSourceFileIndex].Empty()
965 Объявляет — TMultiMap<uint32, UFactory*> DummyFilterIndexToFactory;
967 Цикл — for (TObjectIterator<UClass> It; It; ++It)
969   Объявляет — UClass* CurrentClass = (*It);
971   Если (CurrentClass->IsChildOf(UFactory::StaticClass()) && !(CurrentClass->HasAnyClassFlags(CLASS_Abstract)))
973     Объявляет — UFactory* Factory = Cast<UFactory>(CurrentClass->GetDefaultObject());
974     Если (Factory->bEditorImport && Factory->DoesSupportClass(Obj->GetClass()))
976       Вызывает Factories.Add(Factory)
981 Если (Factories.Num() > 0)
984   Вызывает ObjectTools::GenerateFactoryFileExtensions(Factories, FileTypes, AllExtensions, DummyFilterIndexToFactory)
987 Если (UInterchangeManager::IsInterchangeImportEnabled())
990   Объявляет — TArray<FString> TranslatorFormats = UInterchangeManager::GetInterchangeManager().GetSupportedFormatsForObject(Obj, RealSourceFileIndex);
992   Если (TranslatorFormats.Num() == 0)
995     Если (const UClass* FactoryClass = UInterchangeManager::GetInterchangeManager().GetRegisteredFactoryClass(Obj->GetClass()))
997       Объявляет — UInterchangeFactoryBase* FactoryBase = FactoryClass->GetDefaultObject<UInterchangeFactoryBase>();
998       Объявляет — EInterchangeTranslatorAssetType TranslatorAssetType = EInterchangeTranslatorAssetType::None;
999       Выбор ветви — switch (FactoryBase->GetFactoryAssetType())
1001         Ветка EInterchangeFactoryAssetType::Animations
1002           Записывает в TranslatorAssetType значение EInterchangeTranslatorAssetType::Animations
1003           Выходит из ближайшего цикла или switch — break;
1004         Ветка EInterchangeFactoryAssetType::Materials
1005           Записывает в TranslatorAssetType значение EInterchangeTranslatorAssetType::Materials
1006           Выходит из ближайшего цикла или switch — break;
1007         Ветка EInterchangeFactoryAssetType::Meshes
1008         Ветка EInterchangeFactoryAssetType::Physics
1009           Записывает в TranslatorAssetType значение EInterchangeTranslatorAssetType::Meshes
1010           Выходит из ближайшего цикла или switch — break;
1011         Ветка EInterchangeFactoryAssetType::Textures
1012           Записывает в TranslatorAssetType значение EInterchangeTranslatorAssetType::Textures
1013           Выходит из ближайшего цикла или switch — break;
1014         Ветка EInterchangeFactoryAssetType::Grooms
1015           Записывает в TranslatorAssetType значение EInterchangeTranslatorAssetType::Grooms
1016           Выходит из ближайшего цикла или switch — break;
1017         Ветка EInterchangeFactoryAssetType::Sounds
1018           Записывает в TranslatorAssetType значение EInterchangeTranslatorAssetType::Sounds
1019           Выходит из ближайшего цикла или switch — break;
1020       Операция — ;
1021       Записывает в TranslatorFormats значение UInterchangeManager::GetInterchangeManager().GetSupportedAssetTypeFormats(TranslatorAssetType, EInterchangeTranslatorType::Assets, false /*bStrictMatchTranslatorType*/)
1025   Вызывает ObjectTools::AppendFormatsFileExtensions(TranslatorFormats, FileTypes, AllExtensions, DummyFilterIndexToFactory)
1028 Объявляет — FString DefaultFolder;
1029 Объявляет — FString DefaultFile;
1031 Объявляет — TArray<FString> ExistingPaths = Utils::ExtractSourceFilePaths(Obj);
1032 Если (ExistingPaths.Num() > 0)
1034   Записывает в DefaultFolder значение FPaths::GetPath(ExistingPaths[0])
1035   Записывает в DefaultFile значение FPaths::GetCleanFilename(ExistingPaths[0])
1038   Перебор — for (const FString& ExistingPath : ExistingPaths)
1040     Объявляет — const FString& Extension = FPaths::GetExtension(ExistingPath);
1041     Если (!AllExtensions.Contains(Extension))
1043       Вызывает AllExtensions.Append(TEXT(";*.") + Extension)
1044       Вызывает FileTypes.Append(FString::Printf(TEXT("|Asset file source type (*.%s)|*.%s"), *Extension, *Extension))
1049 Записывает в FileTypes значение FString::Printf(TEXT("All Files (%s)|%s|%s"), *AllExtensions, *AllExtensions, *FileTypes)
1052 Объявляет — TArray<FString> OpenFilenames;
1053 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1054 Объявляет — bool bOpened = false;
1055 Если ( DesktopPlatform )
1057   Объявляет — void* ParentWindowWindowHandle = NULL;
1059   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
1060   Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
1061   Если ( MainFrameParentWindow.IsValid() && MainFrameParentWindow->GetNativeWindow().IsValid() )
1063     Записывает в ParentWindowWindowHandle значение MainFrameParentWindow->GetNativeWindow()->GetOSWindowHandle()
1066   Объявляет — FString Title = FString::Printf(TEXT("%s: %s"), *NSLOCTEXT("ReimportManager", "ImportDialogTitle", "Import For").ToString(), *Obj->GetName());
1067   Если (SourceFileIndex != INDEX_NONE)
1069     Объявляет — FAssetData AssetData(Obj);
1070     Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(AssetData);
1072     Объявляет — FAssetSourceFilesArgs GetSourceFilesArgs;
1073     Записывает в GetSourceFilesArgs.Assets значение TConstArrayView<FAssetData>(&AssetData, 1)
1074     Записывает в GetSourceFilesArgs.FilePathFormat значение EPathUse::Display
1076     Объявляет — int32 SourceFileCount = 0;
1077     Объявляет — FString SourceDisplayLabel;
1078     Вызывает AssetDefinition->GetSourceFiles(GetSourceFilesArgs, [&SourceFileCount, &SourceDisplayLabel, SourceFileIndex](const FAssetSourceFilesResult& AssetImportInfo) { ++SourceFileCount; if (SourceFileIndex < SourceFileCount) { SourceDisplayLabel = AssetImportInfo.FilePath; return false; } return true; })
1090     Если (SourceFileIndex >= 0 && SourceFileIndex < SourceFileCount)
1092       Записывает в Title значение FString::Printf(TEXT("%s %s %s: %s"), *NSLOCTEXT("ReimportManager", "ImportDialogTitleLabelPart1", "Select").ToString(), *SourceDisplayLabel, *NSLOCTEXT("ReimportManager", "ImportDialogTitleLabelPart2", "Source File For").ToString(), *Obj->GetName())
1098     Иначе
1100       Объявляет — FString SourceFileIndexStr = FString::FromInt(SourceFileIndex);
1101       Записывает в Title значение FString::Printf(TEXT("%s %s %s: %s"), *NSLOCTEXT("ReimportManager", "ImportDialogTitlePart1", "Select Source File Index").ToString(), *SourceFileIndexStr, *NSLOCTEXT("ReimportManager", "ImportDialogTitlePart2", "for").ToString(), *Obj->GetName())
1109   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, Title, *DefaultFolder, *DefaultFile, FileTypes, bAllowMultiSelect ? EFileDialogFlags::Multiple : EFileDialogFlags::None, OpenFilenames )
1120 Если ( bOpened )
1122   Если (bAllowMultiSelect)
1124     Цикл — for (int32 FileIndex = 0; FileIndex < OpenFilenames.Num(); ++FileIndex)
1126       Вызывает InOutFilenames.Add(OpenFilenames[FileIndex])
1129   Иначе
1132     Если (OpenFilenames.Num() > 0)
1134       Записывает в InOutFilenames[RealSourceFileIndex] значение OpenFilenames[0]
```

<a id="sym-1123982"></a>

## FReimportManager::GetNewReimportPath::__anonee10329c0802

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1079 · function

```
FReimportManager::GetNewReimportPath::__anonee10329c0802(const FAssetSourceFilesResult& AssetImportInfo)
```

Лямбда AST · строки 1079–1088

```
1078 Захват лямбды — [&SourceFileCount, &SourceDisplayLabel, SourceFileIndex]
1080 Операция — ++SourceFileCount
1081 Если (SourceFileIndex < SourceFileCount)
1083   Записывает в SourceDisplayLabel значение AssetImportInfo.FilePath
1084   Возвращает false
1087 Возвращает true
```

<a id="sym-1123983"></a>

## FReimportManager::FReimportManager

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1140 · function

```
FReimportManager::FReimportManager()
```

AST · строки 1140–1169

```
1145 Вызывает UReimportTextureFactory::StaticClass()
1148 Вызывает UReimportFbxStaticMeshFactory::StaticClass()
1151 Вызывает UReimportFbxSkeletalMeshFactory::StaticClass()
1154 Вызывает UReimportFbxSceneFactory::StaticClass()
1157 Вызывает UPhysicalMaterialMaskFactory::StaticClass()
1159 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
1160 Записывает в InterchangePostReimportedDelegateHandle значение InterchangeManager.OnAssetPostReimport.AddRaw(this, &FReimportManager::OnInterchangePostReimported)
1162 Вызывает InterchangeManager.OnPreDestroyInterchangeManager.AddLambda([InterchangePostReimportedDelegateHandleClosure = InterchangePostReimportedDelegateHandle]() { if (InterchangePostReimportedDelegateHandleClosure.IsValid()) { UInterchangeManager::GetInterchangeManager().OnAssetPostReimport.Remove(InterchangePostReimportedDelegateHandleClosure); } })
```

<a id="sym-1123984"></a>

## FReimportManager::FReimportManager::__anonee10329c0902

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1163 · function

```
FReimportManager::FReimportManager::__anonee10329c0902()
```

Лямбда AST · строки 1163–1168

```
1162 Захват лямбды — [InterchangePostReimportedDelegateHandleClosure = InterchangePostReimportedDelegateHandle]
1164 Если (InterchangePostReimportedDelegateHandleClosure.IsValid())
1166   Вызывает UInterchangeManager::GetInterchangeManager().OnAssetPostReimport.Remove(InterchangePostReimportedDelegateHandleClosure)
```

<a id="sym-1123985"></a>

## FReimportManager::~FReimportManager

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1171 · function

```
FReimportManager::~FReimportManager()
```

Передаёт управление Handlers.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1171–1176

```
1173 Вызывает Handlers.Empty()
```

<a id="sym-1123986"></a>

## FReimportHandler::GetPriority

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1178 · function

```
int32 FReimportHandler::GetPriority() const
```

Возвращает результат UFactory::GetDefaultImportPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1178–1181

```
1180 Возвращает UFactory::GetDefaultImportPriority()
```

<a id="sym-1123987"></a>

## SetPlayInEditorWorld

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1194 · function

```
UWorld * SetPlayInEditorWorld(UWorld * PlayInEditorWorld)
```

AST · строки 1194–1215

```
1196 Вызывает check(!GIsPlayInEditorWorld)
1197 Объявляет — UWorld* SavedWorld = GWorld;
1198 Записывает в GIsPlayInEditorWorld значение true
1199 Записывает в GWorld значение PlayInEditorWorld
1202 Если (GEditor->EditorWorld != nullptr)
1205   Вызывает GEditor->EditorWorld->PurgeScene()
1208 Если (FWorldContext* WorldContext = GEngine->GetWorldContextFromWorld(PlayInEditorWorld))
1210   Вызывает UE::SetPlayInEditorID(WorldContext->PIEInstance)
1211   Вызывает UpdatePlayInEditorWorldDebugString(WorldContext)
1214 Возвращает SavedWorld
```

<a id="sym-1123988"></a>

## RestoreEditorWorld

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1223 · function

```
void RestoreEditorWorld(UWorld * EditorWorld)
```

AST · строки 1223–1230

```
1225 Вызывает check(GIsPlayInEditorWorld)
1226 Записывает в GIsPlayInEditorWorld значение false
1227 Записывает в GWorld значение EditorWorld
1228 Вызывает UE::SetPlayInEditorID(INDEX_NONE)
1229 Вызывает UpdatePlayInEditorWorldDebugString(nullptr)
```

<a id="sym-1123989"></a>

## IsUniqueObjectName

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1242 · function

```
bool IsUniqueObjectName(const FName & InName,UObject * Outer,FText * InReason)
```

AST · строки 1242–1255

```
1245 Если ( StaticFindObject( UObject::StaticClass(), Outer, *InName.ToString() ) != NULL )
1247   Если ( InReason != NULL )
1249     Записывает в *InReason значение NSLOCTEXT("UnrealEd", "NameAlreadyInUse", "Name is already in use by another object.")
1251   Возвращает false
1254 Возвращает true
```

<a id="sym-1123990"></a>

## IsGloballyUniqueObjectName

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1257 · function

```
bool IsGloballyUniqueObjectName(const FName & InName,FText * InReason)
```

AST · строки 1257–1270

```
1260 Если (StaticFindFirstObject(UObject::StaticClass(), *InName.ToString()) != NULL)
1262   Если (InReason != NULL)
1264     Записывает в *InReason значение NSLOCTEXT("UnrealEd", "NameAlreadyInUse", "Name is already in use by another object.")
1266   Возвращает false
1269 Возвращает true
```

<a id="sym-1123991"></a>

## IsUniqueObjectName

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1282 · function

```
bool IsUniqueObjectName(const FName & InName,UObject * Outer,FText & InReason)
```

Возвращает результат IsUniqueObjectName с аргументами InName,Outer,&InReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1282–1285

```
1284 Возвращает IsUniqueObjectName(InName,Outer,&InReason)
```

<a id="sym-1123992"></a>

## EditorUtilities::GetEditorWorldCounterpartActor

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1292 · function

```
AActor * EditorUtilities::GetEditorWorldCounterpartActor(AActor * Actor)
```

AST · строки 1292–1320

```
1294 Объявляет — const bool bIsSimActor = Actor->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
1295 Если ( bIsSimActor && GEditor && GEditor->PlayWorld != NULL )
1298   Объявляет — auto* SimWorldActor = Actor;
1299   Если ( GEditor->ObjectsThatExistInEditorWorld.Get( SimWorldActor ) )
1302     Объявляет — UWorld* EditorWorld = GEditor->EditorWorld;
1303     Цикл — for( auto LevelIt( EditorWorld->GetLevelIterator() ); LevelIt; ++LevelIt )
1305       Объявляет — auto* Level = *LevelIt;
1306       Если ( Level->GetFName() == SimWorldActor->GetLevel()->GetFName() )
1309         Объявляет — AActor* EditorWorldActor = FindObject<AActor>( Level, *SimWorldActor->GetFName().ToString(), EFindObjectFlags::None );
1310         Если ( EditorWorldActor )
1312           Возвращает EditorWorldActor
1319 Возвращает NULL
```

<a id="sym-1123993"></a>

## EditorUtilities::GetSimWorldCounterpartActor

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1322 · function

```
AActor * EditorUtilities::GetSimWorldCounterpartActor(AActor * Actor)
```

AST · строки 1322–1351

```
1324 Объявляет — const bool bIsSimActor = Actor->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
1325 Если ( !bIsSimActor && GEditor && GEditor->EditorWorld != NULL )
1328   Объявляет — auto* EditorWorldActor = Actor;
1331   Объявляет — UWorld* PlayWorld = GEditor->PlayWorld;
1332   Если (PlayWorld != nullptr)
1334     Цикл — for (auto LevelIt(PlayWorld->GetLevelIterator()); LevelIt; ++LevelIt)
1336       Объявляет — auto* Level = *LevelIt;
1337       Если (Level->GetFName() == EditorWorldActor->GetLevel()->GetFName())
1340         Объявляет — AActor* SimWorldActor = FindObject<AActor>(Level, *EditorWorldActor->GetFName().ToString(), EFindObjectFlags::None);
1341         Если (SimWorldActor && GEditor->ObjectsThatExistInEditorWorld.Get(SimWorldActor))
1343           Возвращает SimWorldActor
1350 Возвращает NULL
```

<a id="sym-1123994"></a>

## EditorUtilities::FindMatchingComponentInstance

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1358 · function

```
UActorComponent * EditorUtilities::FindMatchingComponentInstance(UActorComponent * SourceComponent,AActor * TargetActor,const TArray<UActorComponent *,AllocatorType> & TargetComponents,int32 & StartIndex)
```

AST · строки 1358–1521

```
1360 Объявляет — UActorComponent* TargetComponent = StartIndex < TargetComponents.Num() ? TargetComponents[ StartIndex ] : nullptr;
1363 Если ( (SourceComponent != nullptr) && ((TargetComponent == nullptr) || (SourceComponent->GetClass() != TargetComponent->GetClass()) || (SourceComponent->GetFName() != TargetComponent->GetFName()) ))
1368   Объявляет — const bool bSourceIsArchetype = SourceComponent->HasAnyFlags(RF_ArchetypeObject);
1370   Записывает в TargetComponent значение nullptr
1372   Объявляет — const int32 NumTargetComponents = TargetComponents.Num();
1373   Если (NumTargetComponents > 0)
1376     Объявляет — const int32 StartingIndex = (bSourceIsArchetype ? StartIndex : StartIndex + 1);
1377     Объявляет — int32 FindTargetComponentIndex = (StartingIndex >= NumTargetComponents) ? 0 : StartingIndex;
1378     Тело цикла — do
1380       Объявляет — UActorComponent* FindTargetComponent = TargetComponents[ FindTargetComponentIndex ];
1382       Если (FindTargetComponent->GetClass() == SourceComponent->GetClass())
1386         Если (bSourceIsArchetype)
1388           Объявляет — UActorComponent* CheckComponent = FindTargetComponent;
1389           Цикл с условием — while (CheckComponent)
1391             Если ( SourceComponent == CheckComponent->GetArchetype())
1393               Записывает в TargetComponent значение FindTargetComponent
1394               Записывает в StartIndex значение FindTargetComponentIndex
1395               Выходит из ближайшего цикла или switch — break;
1397             Записывает в CheckComponent значение Cast<UActorComponent>(CheckComponent->GetArchetype())
1399           Если (TargetComponent)
1401             Выходит из ближайшего цикла или switch — break;
1404         Иначе
1407           Если ( FindTargetComponent != NULL && SourceComponent->GetFName() == FindTargetComponent->GetFName() )
1409             Записывает в TargetComponent значение FindTargetComponent
1410             Записывает в StartIndex значение FindTargetComponentIndex
1411             Выходит из ближайшего цикла или switch — break;
1417       Если ( ++FindTargetComponentIndex >= NumTargetComponents )
1419         Записывает в FindTargetComponentIndex значение 0
1378     Условие продолжения — ( FindTargetComponentIndex != StartIndex )
1427   Если (TargetComponent == nullptr && TargetActor->HasAnyFlags(RF_ClassDefaultObject|RF_ArchetypeObject))
1429     Если (bSourceIsArchetype)
1431       Объявляет — UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(SourceComponent->GetOuter());
1434       Если (BPGC && TargetActor->GetClass()->IsChildOf(BPGC))
1436         Записывает в TargetComponent значение Cast<UActorComponent>(TargetActor->GetClass()->FindArchetype(SourceComponent->GetClass(), SourceComponent->GetFName()))
1439         Если (TargetComponent == SourceComponent)
1441           Записывает в TargetComponent значение nullptr
1445     Иначе
1447       Записывает в TargetComponent значение CastChecked<UActorComponent>(SourceComponent->GetArchetype(), ECastCheckedType::NullAllowed)
1450       Если (TargetComponent && (TargetComponent->GetOuter() != TargetActor->GetClass()))
1453         Если (TargetComponent->HasAnyFlags(RF_ClassDefaultObject))
1455           Записывает в TargetComponent значение nullptr
1457         Иначе
1459           Объявляет — UBlueprintGeneratedClass* BPGC = CastChecked<UBlueprintGeneratedClass>(TargetActor->GetClass());
1460           Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(BPGC->ClassGeneratedBy);
1461           Объявляет — UInheritableComponentHandler* InheritableComponentHandler = Blueprint->GetInheritableComponentHandler(true);
1462           Если (InheritableComponentHandler)
1464             Объявляет — FComponentKey Key;
1465             Объявляет — FName const SourceComponentName = SourceComponent->GetFName();
1467             Записывает в BPGC значение Cast<UBlueprintGeneratedClass>(BPGC->GetSuperClass())
1468             Цикл с условием — while (!Key.IsValid() && BPGC)
1470               Объявляет — USCS_Node* SCSNode = BPGC->SimpleConstructionScript->FindSCSNode(SourceComponentName);
1471               Если (!SCSNode)
1473                 Объявляет — UBlueprint* SuperBlueprint = CastChecked<UBlueprint>(BPGC->ClassGeneratedBy);
1474                 Перебор — for (UActorComponent* ComponentTemplate : BPGC->ComponentTemplates)
1476                   Если (ComponentTemplate->GetFName() == SourceComponentName)
1478                     Если (UEdGraph* UCSGraph = FBlueprintEditorUtils::FindUserConstructionScript(SuperBlueprint))
1480                       Объявляет — TArray<UK2Node_AddComponent*> ComponentNodes;
1481                       Вызывает UCSGraph->GetNodesOfClass<UK2Node_AddComponent>(ComponentNodes)
1483                       Перебор — for (UK2Node_AddComponent* UCSNode : ComponentNodes)
1485                         Если (ComponentTemplate == UCSNode->GetTemplateFromNode())
1487                           Записывает в Key значение FComponentKey(SuperBlueprint, FUCSComponentId(UCSNode))
1488                           Выходит из ближайшего цикла или switch — break;
1492                     Выходит из ближайшего цикла или switch — break;
1496               Иначе
1498                 Записывает в Key значение FComponentKey(SCSNode)
1499                 Выходит из ближайшего цикла или switch — break;
1501               Записывает в BPGC значение Cast<UBlueprintGeneratedClass>(BPGC->GetSuperClass())
1504             Если (ensure(Key.IsValid()))
1506               Вызывает check(InheritableComponentHandler->GetOverridenComponentTemplate(Key) == nullptr)
1507               Записывает в TargetComponent значение InheritableComponentHandler->CreateOverridenComponentTemplate(Key)
1509             Иначе
1511               Записывает в TargetComponent значение nullptr
1520 Возвращает TargetComponent
```

<a id="sym-1123995"></a>

## EditorUtilities::FindMatchingComponentInstance

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1524 · function

```
UActorComponent * EditorUtilities::FindMatchingComponentInstance(UActorComponent * SourceComponent,AActor * TargetActor)
```

AST · строки 1524–1537

```
1526 Объявляет — UActorComponent* MatchingComponent = NULL;
1527 Объявляет — int32 StartIndex = 0;
1529 Если (TargetActor)
1531   Объявляет — TInlineComponentArray<UActorComponent*> TargetComponents;
1532   Вызывает TargetActor->GetComponents(TargetComponents)
1533   Записывает в MatchingComponent значение FindMatchingComponentInstance(SourceComponent, TargetActor, TargetComponents, StartIndex)
1536 Возвращает MatchingComponent
```

<a id="sym-1123996"></a>

## EditorUtilities::CopySingleProperty

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1539 · function

```
void EditorUtilities::CopySingleProperty(const UObject * const InSourceObject,UObject * const InTargetObject,FProperty * const InProperty)
```

AST · строки 1539–1688

```
1545 Объявляет — TArray<FPropertyVisitorPath> PropertiesToRehash;
1546 Объявляет — auto VisitPred = [InTargetObject, &PropertiesToRehash](const FPropertyVisitorContext& Context) -> EPropertyVisitorControlFlow { const FPropertyVisitorPath& Path = Context.Path; const FPropertyVisitorData& Data = Context.Data; const FProperty* Property = Path.Top().Property; const void* SourcePtr = Data.PropertyData; void* TargetPtr = Path.GetPropertyDataPtr(InTargetObject); check(TargetPtr); EPropertyVisitorControlFlow Result = EPropertyVisitorControlFlow::StepInto; bool bCopyPropertyValue = Path.Num() == 1; // If the property is referencing an actor or actor component in the PIE world, then we can try and fix that reference up to the equivalent // from the editor world; otherwise we have to skip it if (const FObjectPropertyBase* const ObjectProperty = CastField<FObjectPropertyBase>(Property)) { bool bObjectValueChanged = false; UObject* const SourceObjectPropertyValue = ObjectProperty->GetObjectPropertyValue(SourcePtr); if (SourceObjectPropertyValue && SourceObjectPropertyValue->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor)) { // Don't copy any PIE object.

						// REFERENCE an existing actor in the editor world from a REFERENCE in the PIE world
						if (SourceObjectPropertyValue->IsA(AActor::StaticClass()))
						{
							// We can try and fix-up an actor reference from the PIE world to instead be the version from the persistent world
							AActor* const EditorWorldActor = GetEditorWorldCounterpartActor(Cast<AActor>(SourceObjectPropertyValue));
							if (EditorWorldActor)
							{
								ObjectProperty->SetObjectPropertyValue(TargetPtr, EditorWorldActor);
								bObjectValueChanged = true;
							}
						}
						// REFERENCE an existing actor component in the editor world from a REFERENCE in the PIE world
						else if (SourceObjectPropertyValue->IsA(UActorComponent::StaticClass()) && InTargetObject->IsA(AActor::StaticClass()))
						{
							AActor* const TargetActor = Cast<AActor>(InTargetObject);
							TInlineComponentArray<UActorComponent*> TargetComponents;
							TargetActor->GetComponents(TargetComponents);

							// We can try and fix-up an actor component reference from the PIE world to instead be the version from the persistent world
							int32 TargetComponentIndex = 0;
							UActorComponent* const EditorWorldComponent = FindMatchingComponentInstance(Cast<UActorComponent>(SourceObjectPropertyValue), TargetActor, TargetComponents, TargetComponentIndex);
							if (EditorWorldComponent)
							{
								ObjectProperty->SetObjectPropertyValue(TargetPtr, EditorWorldComponent);
								bObjectValueChanged = true;
							}
						}
					}

					// TSet and TMap needs to rehash if modified.
					// TObjectPtr should not be used for keys (use FObjectKey instead).
					// TSoftObjectPtr are valid keys and could be modified above.
					if (bObjectValueChanged)
					{
						bCopyPropertyValue = false;
						const TArray<FPropertyVisitorInfo>& Infos = Path.GetPath();
						for (int32 Index = Infos.Num() - 1; Index >= 0; --Index)
						{
							if (CastField<FSetProperty>(Infos[Index].Property)
								|| CastField<FMapProperty>(Infos[Index].Property))
							{
								PropertiesToRehash.AddUnique(FPropertyVisitorPath(MakeArrayView(Infos.GetData(), Index+1)));
							}
						}
					}

					Result = EPropertyVisitorControlFlow::StepOver;
				}
				
				if (bCopyPropertyValue)
				{
					// For all the other property types. Only copy if first level.
					Property->CopyCompleteValue(TargetPtr, SourcePtr);
				}

				// As an optimization skip over container's of int/double/... only step into property that can contains UObject. auto CanPropertyContainsObject = [](const FProperty* Property) { const bool bPropertyCannotContainsObject = CastField<FNumericProperty>(Property) || CastField<FBoolProperty>(Property) || CastField<FEnumProperty>(Property) || CastField<FNameProperty>(Property) || CastField<FStrProperty>(Property) || CastField<FTextProperty>(Property) || CastField<FDelegateProperty>(Property) || CastField<FMulticastDelegateProperty>(Property); return !bPropertyCannotContainsObject; }; if (const FSetProperty* const SetProperty = CastField<FSetProperty>(Property)) { if (!CanPropertyContainsObject(SetProperty->ElementProp)) { Result = EPropertyVisitorControlFlow::StepOver; } } else if (const FMapProperty* const MapProperty = CastField<FMapProperty>(Property)) { if (!CanPropertyContainsObject(MapProperty->KeyProp) && !CanPropertyContainsObject(MapProperty->ValueProp)) { Result = EPropertyVisitorControlFlow::StepOver; } } else if (const FArrayProperty* const ArrayProperty = CastField<FArrayProperty>(Property)) { if (!CanPropertyContainsObject(ArrayProperty->Inner)) { Result = EPropertyVisitorControlFlow::StepOver; } } return Result; };
1662 Объявляет — UStruct* PropertyOwner = InProperty->GetOwnerStruct();
1663 Вызывает check(PropertyOwner)
1664 Объявляет — FPropertyVisitorPath Path;
1665 Объявляет — void* SourceObjectPtr = const_cast<UObject*>(InSourceObject);
1666 Объявляет — FPropertyVisitorData Data(SourceObjectPtr, /*ParentStructData*/nullptr);
1667 Объявляет — FPropertyVisitorContext Context(Path, Data);
1668 Вызывает PropertyVisitorHelpers::VisitProperty(PropertyOwner, InProperty, Context, VisitPred)
1671 Цикл — for (int32 Index = PropertiesToRehash.Num() - 1; Index >= 0; --Index)
1673   Объявляет — const FPropertyVisitorPath& PathToRehash = PropertiesToRehash[Index];
1674   Объявляет — const FProperty* Property = PathToRehash.Top().Property;
1675   Объявляет — void* TargetPtr = PathToRehash.GetPropertyDataPtr(InTargetObject);
1676   Если (const FSetProperty* const SetProperty = CastField<FSetProperty>(Property))
1678     Объявляет — FScriptSetHelper SetHelper(SetProperty, TargetPtr);
1679     Вызывает SetHelper.Rehash()
1681   Иначе
1683     Объявляет — const FMapProperty* const MapProperty = CastFieldChecked<FMapProperty>(Property);
1684     Объявляет — FScriptMapHelper MapHelper(MapProperty, TargetPtr);
1685     Вызывает MapHelper.Rehash()
```

<a id="sym-1123997"></a>

## EditorUtilities::CopySingleProperty::__anonee10329c0a02

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1547 · function

```
EPropertyVisitorControlFlow EditorUtilities::CopySingleProperty::__anonee10329c0a02(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 1547–1660

```
1546 Захват лямбды — [InTargetObject, &PropertiesToRehash]
1548 Объявляет — const FPropertyVisitorPath& Path = Context.Path;
1549 Объявляет — const FPropertyVisitorData& Data = Context.Data;
1550 Объявляет — const FProperty* Property = Path.Top().Property;
1551 Объявляет — const void* SourcePtr = Data.PropertyData;
1552 Объявляет — void* TargetPtr = Path.GetPropertyDataPtr(InTargetObject);
1553 Вызывает check(TargetPtr)
1555 Объявляет — EPropertyVisitorControlFlow Result = EPropertyVisitorControlFlow::StepInto;
1556 Объявляет — bool bCopyPropertyValue = Path.Num() == 1;
1559 Если (const FObjectPropertyBase* const ObjectProperty = CastField<FObjectPropertyBase>(Property))
1561   Объявляет — bool bObjectValueChanged = false;
1563   Объявляет — UObject* const SourceObjectPropertyValue = ObjectProperty->GetObjectPropertyValue(SourcePtr);
1564   Если (SourceObjectPropertyValue && SourceObjectPropertyValue->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor))
1569     Если (SourceObjectPropertyValue->IsA(AActor::StaticClass()))
1572       Объявляет — AActor* const EditorWorldActor = GetEditorWorldCounterpartActor(Cast<AActor>(SourceObjectPropertyValue));
1573       Если (EditorWorldActor)
1575         Вызывает ObjectProperty->SetObjectPropertyValue(TargetPtr, EditorWorldActor)
1576         Записывает в bObjectValueChanged значение true
1580     Иначе
1580       Если (SourceObjectPropertyValue->IsA(UActorComponent::StaticClass()) && InTargetObject->IsA(AActor::StaticClass()))
1582         Объявляет — AActor* const TargetActor = Cast<AActor>(InTargetObject);
1583         Объявляет — TInlineComponentArray<UActorComponent*> TargetComponents;
1584         Вызывает TargetActor->GetComponents(TargetComponents)
1587         Объявляет — int32 TargetComponentIndex = 0;
1588         Объявляет — UActorComponent* const EditorWorldComponent = FindMatchingComponentInstance(Cast<UActorComponent>(SourceObjectPropertyValue), TargetActor, TargetComponents, TargetComponentIndex);
1589         Если (EditorWorldComponent)
1591           Вызывает ObjectProperty->SetObjectPropertyValue(TargetPtr, EditorWorldComponent)
1592           Записывает в bObjectValueChanged значение true
1600   Если (bObjectValueChanged)
1602     Записывает в bCopyPropertyValue значение false
1603     Объявляет — const TArray<FPropertyVisitorInfo>& Infos = Path.GetPath();
1604     Цикл — for (int32 Index = Infos.Num() - 1; Index >= 0; --Index)
1606       Если (CastField<FSetProperty>(Infos[Index].Property) || CastField<FMapProperty>(Infos[Index].Property))
1609         Вызывает PropertiesToRehash.AddUnique(FPropertyVisitorPath(MakeArrayView(Infos.GetData(), Index+1)))
1614   Записывает в Result значение EPropertyVisitorControlFlow::StepOver
1617 Если (bCopyPropertyValue)
1620   Вызывает Property->CopyCompleteValue(TargetPtr, SourcePtr)
1624 Объявляет — auto CanPropertyContainsObject = [](const FProperty* Property) { const bool bPropertyCannotContainsObject = CastField<FNumericProperty>(Property) || CastField<FBoolProperty>(Property) || CastField<FEnumProperty>(Property) || CastField<FNameProperty>(Property) || CastField<FStrProperty>(Property) || CastField<FTextProperty>(Property) || CastField<FDelegateProperty>(Property) || CastField<FMulticastDelegateProperty>(Property); return !bPropertyCannotContainsObject; };
1636 Если (const FSetProperty* const SetProperty = CastField<FSetProperty>(Property))
1638   Если (!CanPropertyContainsObject(SetProperty->ElementProp))
1640     Записывает в Result значение EPropertyVisitorControlFlow::StepOver
1643 Иначе
1643   Если (const FMapProperty* const MapProperty = CastField<FMapProperty>(Property))
1645     Если (!CanPropertyContainsObject(MapProperty->KeyProp) && !CanPropertyContainsObject(MapProperty->ValueProp))
1648       Записывает в Result значение EPropertyVisitorControlFlow::StepOver
1651   Иначе
1651     Если (const FArrayProperty* const ArrayProperty = CastField<FArrayProperty>(Property))
1653       Если (!CanPropertyContainsObject(ArrayProperty->Inner))
1655         Записывает в Result значение EPropertyVisitorControlFlow::StepOver
1659 Возвращает Result
```

<a id="sym-1123998"></a>

## EditorUtilities::CopySingleProperty::__anonee10329c0a02::__anonee10329c0b02

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1625 · function

```
EditorUtilities::CopySingleProperty::__anonee10329c0a02::__anonee10329c0b02(const FProperty* Property)
```

Лямбда AST · строки 1625–1635

```
1624 Захват лямбды — []
1626 Объявляет — const bool bPropertyCannotContainsObject = CastField<FNumericProperty>(Property) || CastField<FBoolProperty>(Property) || CastField<FEnumProperty>(Property) || CastField<FNameProperty>(Property) || CastField<FStrProperty>(Property) || CastField<FTextProperty>(Property) || CastField<FDelegateProperty>(Property) || CastField<FMulticastDelegateProperty>(Property);
1634 Возвращает !bPropertyCannotContainsObject
```

<a id="sym-1123999"></a>

## EditorUtilities::CopyActorProperties

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1690 · function

```
int32 EditorUtilities::CopyActorProperties(AActor * SourceActor,AActor * TargetActor,const FCopyOptions & Options)
```

AST · строки 1690–2062

```
1692 Вызывает check( SourceActor != nullptr && TargetActor != nullptr )
1694 Объявляет — const bool bIsPreviewing = ( Options.Flags & ECopyOptions::PreviewOnly ) != 0;
1696 Объявляет — int32 CopiedPropertyCount = 0;
1699 Объявляет — UClass* ActorClass = SourceActor->GetClass();
1700 Вызывает check( TargetActor->GetClass()->IsChildOf(ActorClass) )
1703 Объявляет — TArray<AActor*> ArchetypeInstances;
1704 Если ( Options.Flags & ECopyOptions::PropagateChangesToArchetypeInstances )
1706   Объявляет — TArray<UObject*> ObjectArchetypeInstances;
1707   Вызывает TargetActor->GetArchetypeInstances(ObjectArchetypeInstances)
1709   Перебор — for (UObject* ObjectArchetype : ObjectArchetypeInstances)
1711     Если (AActor* ActorArchetype = Cast<AActor>(ObjectArchetype))
1713       Вызывает ArchetypeInstances.Add(ActorArchetype)
1718 Объявляет — bool bTransformChanged = false;
1722 Объявляет — TSet<UObject*> ModifiedObjects;
1723 Цикл — for( FProperty* Property = ActorClass->PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext )
1725   Объявляет — const bool bIsTransient = !!( Property->PropertyFlags & CPF_Transient );
1726   Объявляет — const bool bIsComponentContainer = !!( Property->PropertyFlags & CPF_ContainsInstancedReference );
1727   Объявляет — const bool bIsComponentProp = !!( Property->PropertyFlags & ( CPF_InstancedReference | CPF_ContainsInstancedReference ) );
1728   Объявляет — const bool bIsBlueprintReadonly = !!(Options.Flags & ECopyOptions::FilterBlueprintReadOnly) && !!( Property->PropertyFlags & CPF_BlueprintReadOnly );
1729   Объявляет — const bool bIsIdentical = Property->Identical_InContainer( SourceActor, TargetActor );
1731   Если ( !bIsTransient && !bIsIdentical && !bIsComponentContainer && !bIsComponentProp && !bIsBlueprintReadonly)
1733     Объявляет — const bool bIsSafeToCopy = (!( Options.Flags & ECopyOptions::OnlyCopyEditOrInterpProperties ) || ( Property->HasAnyPropertyFlags( CPF_Edit | CPF_Interp ) )) && (!( Options.Flags & ECopyOptions::SkipInstanceOnlyProperties) || ( !Property->HasAllPropertyFlags(CPF_DisableEditOnTemplate) ) );
1735     Если ( bIsSafeToCopy )
1737       Если (!Options.CanCopyProperty(*Property, *SourceActor))
1739         Переходит к следующей итерации — continue;
1742       Если ( !bIsPreviewing )
1744         Если ( !ModifiedObjects.Contains(TargetActor) )
1747           Вызывает TargetActor->Modify()
1748           Вызывает ModifiedObjects.Add(TargetActor)
1751         Если ( Options.Flags & ECopyOptions::CallPostEditChangeProperty )
1753           Вызывает TargetActor->PreEditChange( Property )
1757         Объявляет — TArray<UObject*> ArchetypeInstancesToChange;
1758         Если ( Options.Flags & ECopyOptions::PropagateChangesToArchetypeInstances )
1760           Перебор — for( AActor* ArchetypeInstance : ArchetypeInstances )
1762             Если ( ArchetypeInstance != nullptr && Property->Identical_InContainer( ArchetypeInstance, TargetActor ) )
1764               Вызывает ArchetypeInstancesToChange.Add( ArchetypeInstance )
1769         Вызывает CopySingleProperty(SourceActor, TargetActor, Property)
1771         Если ( Options.Flags & ECopyOptions::CallPostEditChangeProperty )
1773           Объявляет — FPropertyChangedEvent PropertyChangedEvent( Property );
1774           Вызывает TargetActor->PostEditChangeProperty( PropertyChangedEvent )
1777         Если ( Options.Flags & ECopyOptions::PropagateChangesToArchetypeInstances )
1779           Цикл — for( int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstancesToChange.Num(); ++InstanceIndex )
1781             Объявляет — UObject* ArchetypeInstance = ArchetypeInstancesToChange[InstanceIndex];
1782             Если ( ArchetypeInstance != nullptr )
1784               Если ( !ModifiedObjects.Contains(ArchetypeInstance) )
1786                 Вызывает ArchetypeInstance->Modify()
1787                 Вызывает ModifiedObjects.Add(ArchetypeInstance)
1790               Вызывает CopySingleProperty( TargetActor, ArchetypeInstance, Property )
1796       Операция — ++CopiedPropertyCount
1803 Объявляет — TArray<TPair<UActorComponent*, UActorComponent*>> SourceTargetComponentPairs;
1805 Объявляет — auto BuildComponentPairs = [&SourceTargetComponentPairs, SourceActor](AActor* PrimaryActor, AActor* SecondaryActor) { TInlineComponentArray<UActorComponent*> SecondaryComponents(SecondaryActor); const bool bPrimaryIsSource = (PrimaryActor == SourceActor); int32 SecondaryComponentIndex = 0; for (UActorComponent* PrimaryComponent : PrimaryActor->GetComponents()) { if (PrimaryComponent->CreationMethod == EComponentCreationMethod::UserConstructionScript) { continue; } if (UActorComponent* SecondaryComponent = FindMatchingComponentInstance(PrimaryComponent, SecondaryActor, SecondaryComponents, SecondaryComponentIndex)) { if (bPrimaryIsSource) { SourceTargetComponentPairs.Emplace(PrimaryComponent, SecondaryComponent); } else { SourceTargetComponentPairs.Emplace(SecondaryComponent, PrimaryComponent); } } } };
1831 Объявляет — const bool bSourceActorIsCDO = SourceActor->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject);
1832 Объявляет — const bool bTargetActorIsCDO = TargetActor->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject);
1833 Объявляет — const bool bSourceActorIsBPCDO = bSourceActorIsCDO && ActorClass->HasAllClassFlags(CLASS_CompiledFromBlueprint);
1837 Если (bSourceActorIsCDO)
1839   Вызывает BuildComponentPairs(TargetActor, SourceActor)
1841 Иначе
1843   Вызывает BuildComponentPairs(SourceActor, TargetActor)
1846 Перебор — for (const TPair<UActorComponent*, UActorComponent*>& ComponentPair : SourceTargetComponentPairs)
1848   Объявляет — UActorComponent* SourceComponent = ComponentPair.Key;
1849   Объявляет — UActorComponent* TargetComponent = ComponentPair.Value;
1850   Если (!IsValid(TargetComponent))
1852     Записывает в TargetComponent значение FindMatchingComponentInstance(SourceComponent, TargetActor)
1855   Объявляет — UClass* ComponentClass = SourceComponent->GetClass();
1856   Вызывает check( ComponentClass == TargetComponent->GetClass() )
1859   Объявляет — TArray<UActorComponent*> ComponentArchetypeInstances;
1860   Если ( Options.Flags & ECopyOptions::PropagateChangesToArchetypeInstances )
1862     Перебор — for( AActor* ArchetypeInstance : ArchetypeInstances )
1864       Если ( ArchetypeInstance != nullptr )
1866         Объявляет — UActorComponent* ComponentArchetypeInstance = FindMatchingComponentInstance( TargetComponent, ArchetypeInstance );
1867         Если ( ComponentArchetypeInstance != nullptr )
1869           Вызывает ComponentArchetypeInstances.AddUnique( ComponentArchetypeInstance )
1875   Объявляет — TSet<const FProperty*> SourceUCSModifiedProperties;
1876   Вызывает SourceComponent->GetUCSModifiedProperties(SourceUCSModifiedProperties)
1878   Объявляет — TArray<UActorComponent*> ComponentInstancesToReregister;
1881   Цикл — for( FProperty* Property = ComponentClass->PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext )
1883     Объявляет — const bool bIsTransient = !!( Property->PropertyFlags & CPF_Transient );
1884     Объявляет — const bool bIsIdentical = Property->Identical_InContainer( SourceComponent, TargetComponent );
1885     Объявляет — const bool bIsComponent = !!( Property->PropertyFlags & ( CPF_InstancedReference | CPF_ContainsInstancedReference ) );
1886     Объявляет — const bool bIsTransform = Property->GetFName() == USceneComponent::GetRelativeScale3DPropertyName() || Property->GetFName() == USceneComponent::GetRelativeLocationPropertyName() || Property->GetFName() == USceneComponent::GetRelativeRotationPropertyName();
1891     Объявляет — auto SourceComponentIsRoot = [&]() { USceneComponent* RootComponent = SourceActor->GetRootComponent(); if (SourceComponent == RootComponent) { return true; } else if (RootComponent == nullptr && bSourceActorIsBPCDO) { // If we're dealing with a BP CDO as source, then look at the target for whether this is the root component return (TargetComponent == TargetActor->GetRootComponent()); } return false; };
1906     Если ( !bIsTransient && !bIsIdentical && !bIsComponent && !SourceUCSModifiedProperties.Contains(Property) && ( !bIsTransform || (!bSourceActorIsCDO && !bTargetActorIsCDO) || !SourceComponentIsRoot() ) )
1909       Объявляет — const bool bIsSafeToCopy = (!(Options.Flags & ECopyOptions::OnlyCopyEditOrInterpProperties) || (Property->HasAnyPropertyFlags(CPF_Edit | CPF_Interp))) && (!(Options.Flags & ECopyOptions::SkipInstanceOnlyProperties) || (!Property->HasAllPropertyFlags(CPF_DisableEditOnTemplate)));
1911       Если ( bIsSafeToCopy )
1913         Если (!Options.CanCopyProperty(*Property, *SourceActor))
1915           Переходит к следующей итерации — continue;
1918         Если ( !bIsPreviewing )
1920           Если ( !ModifiedObjects.Contains(TargetComponent) )
1922             Вызывает TargetComponent->UnregisterComponent()
1923             Вызывает TargetComponent->SetFlags(RF_Transactional)
1924             Вызывает TargetComponent->Modify()
1925             Вызывает ModifiedObjects.Add(TargetComponent)
1928           Если ( Options.Flags & ECopyOptions::CallPostEditChangeProperty )
1931             Вызывает TargetActor->PreEditChange( Property )
1935           Объявляет — TArray<UActorComponent*> ComponentArchetypeInstancesToChange;
1936           Если ( Options.Flags & ECopyOptions::PropagateChangesToArchetypeInstances )
1938             Перебор — for (UActorComponent* ComponentArchetypeInstance : ComponentArchetypeInstances)
1940               Если ( ComponentArchetypeInstance != nullptr && Property->Identical_InContainer( ComponentArchetypeInstance, TargetComponent ) )
1942                 Объявляет — bool bAdd = true;
1944                 Если (ComponentArchetypeInstance->GetArchetype() != TargetComponent)
1946                   Объявляет — UClass* TargetCompClass = TargetComponent->GetClass();
1947                   Объявляет — UActorComponent* CheckComponent = CastChecked<UActorComponent>(ComponentArchetypeInstance->GetArchetype());
1948                   Цикл с условием — while (CheckComponent != ComponentArchetypeInstance && CheckComponent->GetClass() == TargetCompClass)
1950                     Если (!Property->Identical_InContainer( CheckComponent, TargetComponent ))
1952                       Записывает в bAdd значение false
1953                       Выходит из ближайшего цикла или switch — break;
1955                     Записывает в CheckComponent значение CastChecked<UActorComponent>(CheckComponent->GetArchetype())
1959                 Если (bAdd)
1961                   Вызывает ComponentArchetypeInstancesToChange.Add( ComponentArchetypeInstance )
1967           Вызывает CopySingleProperty(SourceComponent, TargetComponent, Property)
1970           Вызывает TargetComponent->PostReinitProperties()
1972           Если ( Options.Flags & ECopyOptions::CallPostEditChangeProperty )
1974             Объявляет — FPropertyChangedEvent PropertyChangedEvent( Property );
1975             Вызывает TargetActor->PostEditChangeProperty( PropertyChangedEvent )
1978             Если (!IsValid(TargetComponent))
1980               Записывает в TargetComponent значение FindMatchingComponentInstance(SourceComponent, TargetActor)
1984           Если ( Options.Flags & ECopyOptions::PropagateChangesToArchetypeInstances )
1986             Цикл — for( int32 InstanceIndex = 0; InstanceIndex < ComponentArchetypeInstancesToChange.Num(); ++InstanceIndex )
1988               Объявляет — UActorComponent* ComponentArchetypeInstance = ComponentArchetypeInstancesToChange[InstanceIndex];
1989               Если ( ComponentArchetypeInstance != nullptr )
1991                 Если ( !ModifiedObjects.Contains(ComponentArchetypeInstance) )
1995                   Если (!ComponentArchetypeInstance->IsCreatedByConstructionScript())
1997                     Вызывает ComponentArchetypeInstance->SetFlags(RF_Transactional)
1998                     Вызывает ComponentArchetypeInstance->Modify()
1999                     Вызывает ModifiedObjects.Add(ComponentArchetypeInstance)
2003                   Объявляет — AActor* Owner = ComponentArchetypeInstance->GetOwner();
2004                   Если ( Owner != nullptr && !ModifiedObjects.Contains(Owner))
2006                     Вызывает Owner->Modify()
2007                     Вызывает ModifiedObjects.Add(Owner)
2011                 Если (ComponentArchetypeInstance->IsRegistered())
2013                   Вызывает ComponentArchetypeInstance->UnregisterComponent()
2014                   Вызывает ComponentInstancesToReregister.Add(ComponentArchetypeInstance)
2017                 Вызывает CopySingleProperty( TargetComponent, ComponentArchetypeInstance, Property )
2023         Операция — ++CopiedPropertyCount
2025         Если ( bIsTransform )
2027           Записывает в bTransformChanged значение true
2033   Перебор — for (UActorComponent* ModifiedComponentInstance : ComponentInstancesToReregister)
2035     Вызывает ModifiedComponentInstance->RegisterComponent()
2039 Если (!bIsPreviewing && CopiedPropertyCount > 0 && TargetActor->GetClass()->HasAllClassFlags(CLASS_CompiledFromBlueprint))
2041   Если (bTargetActorIsCDO)
2043     Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(CastChecked<UBlueprint>(TargetActor->GetClass()->ClassGeneratedBy))
2045   Иначе
2047     Вызывает TargetActor->RerunConstructionScripts()
2052 Если ( !bIsPreviewing && bTransformChanged )
2054   Если ( Options.Flags & ECopyOptions::CallPostEditMove )
2056     Объявляет — const bool bFinishedMove = true;
2057     Вызывает TargetActor->PostEditMove( bFinishedMove )
2061 Возвращает CopiedPropertyCount
```

<a id="sym-1124000"></a>

## EditorUtilities::CopyActorProperties::__anonee10329c0c02

Source/Editor/UnrealEd/Private/Editor.cpp, строка 1806 · function

```
EditorUtilities::CopyActorProperties::__anonee10329c0c02(AActor* PrimaryActor, AActor* SecondaryActor)
```

Лямбда AST · строки 1806–1829

```
1805 Захват лямбды — [&SourceTargetComponentPairs, SourceActor]
1807 Объявляет — TInlineComponentArray<UActorComponent*> SecondaryComponents(SecondaryActor);
1809 Объявляет — const bool bPrimaryIsSource = (PrimaryActor == SourceActor);
1810 Объявляет — int32 SecondaryComponentIndex = 0;
1811 Перебор — for (UActorComponent* PrimaryComponent : PrimaryActor->GetComponents())
1813   Если (PrimaryComponent->CreationMethod == EComponentCreationMethod::UserConstructionScript)
1815     Переходит к следующей итерации — continue;
1817   Если (UActorComponent* SecondaryComponent = FindMatchingComponentInstance(PrimaryComponent, SecondaryActor, SecondaryComponents, SecondaryComponentIndex))
1819     Если (bPrimaryIsSource)
1821       Вызывает SourceTargetComponentPairs.Emplace(PrimaryComponent, SecondaryComponent)
1823     Иначе
1825       Вызывает SourceTargetComponentPairs.Emplace(SecondaryComponent, PrimaryComponent)
```

