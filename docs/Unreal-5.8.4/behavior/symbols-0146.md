# Записи 145001–146000

[По модулям](README.md) · [Предыдущий том](symbols-0145.md) · [Следующий том](symbols-0147.md)

<a id="sym-145001"></a>

## IConcertClientDataStore::CompareExchange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 196 · function

```
TFuture<TConcertDataStoreResult<T>> IConcertClientDataStore::CompareExchange(const FName & Key,const T & Expected,const T & Desired)
```

AST · строки 196–204

```
200 Возвращает InternalCompareExchange<T>(Key, TConcertDataStoreType<T>::AsStructType(Expected), TConcertDataStoreType<T>::AsStructType(Desired)).Next([](const FConcertDataStoreResult& Result) { return TConcertDataStoreResult<T>(Result); })
```

<a id="sym-145002"></a>

## IConcertClientDataStore::CompareExchange::__anon26a2f3950302

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 201 · function

```
IConcertClientDataStore::CompareExchange::__anon26a2f3950302(const FConcertDataStoreResult& Result)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — []
202 Возвращает TConcertDataStoreResult<T>(Result)
```

<a id="sym-145003"></a>

## IConcertClientDataStore::RegisterChangeNotificationHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 220 · function

```
void IConcertClientDataStore::RegisterChangeNotificationHandler(const FName & InKey,const TFunction<void (const FName &,TOptional<T>)> & Handler,EConcertDataStoreChangeNotificationOptions Options=EConcertDataStoreChangeNotificationOptions::NotifyOnInitialValue|EConcertDataStoreChangeNotificationOptions::NotifyOnTypeMismatch)
```

AST · строки 220–239

```
224 Объявляет — auto HandlerWrapper = [Handler, Options](const FName& Key, const FConcertDataStore_StoreValue* Value) { // If types match. if (Value && TConcertDataStoreType<T>::GetFName() == Value->TypeName) { Handler(Key, TOptional<T>(Value->DeserializeUnchecked<T>())); } else if (EnumHasAnyFlags(Options, EConcertDataStoreChangeNotificationOptions::NotifyOnTypeMismatch)) { // Type mismatch, call the function, but do not set the value. Handler(Key, TOptional<T>()); } };
238 Вызывает InternalRegisterChangeNotificationHandler(InKey, TConcertDataStoreType<T>::GetFName(), HandlerWrapper, Options)
```

<a id="sym-145004"></a>

## IConcertClientDataStore::RegisterChangeNotificationHandler::__anon26a2f3950402

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 225 · function

```
IConcertClientDataStore::RegisterChangeNotificationHandler::__anon26a2f3950402(const FName& Key, const FConcertDataStore_StoreValue* Value)
```

Лямбда AST · строки 225–236

```
224 Захват лямбды — [Handler, Options]
227 Если (Value && TConcertDataStoreType<T>::GetFName() == Value->TypeName)
229   Вызывает Handler(Key, TOptional<T>(Value->DeserializeUnchecked<T>()))
231 Иначе
231   Если (EnumHasAnyFlags(Options, EConcertDataStoreChangeNotificationOptions::NotifyOnTypeMismatch))
234     Вызывает Handler(Key, TOptional<T>())
```

<a id="sym-145005"></a>

## IConcertClientDataStore::UnregisterChangeNotificationHander

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 245 · function

```
void IConcertClientDataStore::UnregisterChangeNotificationHander(const FName & Key)
```

Передаёт управление InternalUnregisterChangeNotificationHandler с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает InternalUnregisterChangeNotificationHandler(Key)
```

<a id="sym-145006"></a>

## IConcertClientDataStore::InternalFetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 262 · prototype

```
TFuture<FConcertDataStoreResult> IConcertClientDataStore::InternalFetchOrAdd(const FName & Key,const UScriptStruct * Type,const FName & TypeName,const void * Payload)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145007"></a>

## IConcertClientDataStore::InternalFetchAs

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 271 · prototype

```
TFuture<FConcertDataStoreResult> IConcertClientDataStore::InternalFetchAs(const FName & Key,const UScriptStruct * Type,const FName & TypeName) const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145008"></a>

## IConcertClientDataStore::InternalCompareExchange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 282 · prototype

```
TFuture<FConcertDataStoreResult> IConcertClientDataStore::InternalCompareExchange(const FName & Key,const UScriptStruct * Type,const FName & TypeName,const void * Expected,const void * Desired)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145009"></a>

## IConcertClientDataStore::InternalRegisterChangeNotificationHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 292 · prototype

```
void IConcertClientDataStore::InternalRegisterChangeNotificationHandler(const FName & Key,const FName & TypeName,const FChangeNotificationHandler & Handler,EConcertDataStoreChangeNotificationOptions Options)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145010"></a>

## IConcertClientDataStore::InternalUnregisterChangeNotificationHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 298 · prototype

```
void IConcertClientDataStore::InternalUnregisterChangeNotificationHandler(const FName & Key)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145011"></a>

## IConcertClientDataStore::InternalFetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 302 · function

```
TFuture<FConcertDataStoreResult> IConcertClientDataStore::InternalFetchOrAdd(const FName & Key,const typename TConcertDataStoreType<T>::StructType & InitialValue)
```

AST · строки 302–307

```
305 Возвращает InternalFetchOrAdd(Key, TConcertDataStoreType<T>::StructType::StaticStruct(), TConcertDataStoreType<T>::GetFName(), static_cast<const void*>(&InitialValue))
```

<a id="sym-145012"></a>

## IConcertClientDataStore::InternalCompareExchange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientDataStore.h, строка 310 · function

```
TFuture<FConcertDataStoreResult> IConcertClientDataStore::InternalCompareExchange(const FName & Key,const typename TConcertDataStoreType<T>::StructType & Expected,const typename TConcertDataStoreType<T>::StructType & Desired)
```

AST · строки 310–315

```
313 Возвращает InternalCompareExchange(Key, TConcertDataStoreType<T>::StructType::StaticStruct(), TConcertDataStoreType<T>::GetFName(), static_cast<const void*>(&Expected), static_cast<const void*>(&Desired))
```

<a id="sym-145013"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConcertClientLocalPackageEvent,const FConcertPackageInfo &,const FString &)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientLocalPackageEvent,const FConcertPackageInfo &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-145014"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConcertClientLocalPackageDiscarded,UPackage *)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientLocalPackageDiscarded,UPackage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145015"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 21 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(EPackageFilterResult,FPackageFilterDelegate,const FConcertPackageInfo &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (EPackageFilterResult,FPackageFilterDelegate,const FConcertPackageInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-145016"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FPackageHotReloadHintDelegate,const FConcertPackageInfo &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPackageHotReloadHintDelegate,const FConcertPackageInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-145017"></a>

## IConcertClientPackageBridge::FScopedIgnoreLocalSave::FScopedIgnoreLocalSave

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 34 · function

```
IConcertClientPackageBridge::FScopedIgnoreLocalSave::FScopedIgnoreLocalSave(IConcertClientPackageBridge & InPackageBridge)
```

AST · строки 34–37

```
35 Инициализирует — : TGuardValue(InPackageBridge.GetIgnoreLocalSaveRef(), true)
36 Пустое тело функции.
```

<a id="sym-145018"></a>

## IConcertClientPackageBridge::FScopedIgnoreLocalDiscard::FScopedIgnoreLocalDiscard

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 43 · function

```
IConcertClientPackageBridge::FScopedIgnoreLocalDiscard::FScopedIgnoreLocalDiscard(IConcertClientPackageBridge & InPackageBridge)
```

AST · строки 43–46

```
44 Инициализирует — : TGuardValue(InPackageBridge.GetIgnoreLocalDiscardRef(), true)
45 Пустое тело функции.
```

<a id="sym-145019"></a>

## IConcertClientPackageBridge::~IConcertClientPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 49 · prototype

```
IConcertClientPackageBridge::~IConcertClientPackageBridge()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145020"></a>

## IConcertClientPackageBridge::OnLocalPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 54 · prototype

```
FOnConcertClientLocalPackageEvent & IConcertClientPackageBridge::OnLocalPackageEvent()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145021"></a>

## IConcertClientPackageBridge::OnLocalPackageDiscarded

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 59 · prototype

```
FOnConcertClientLocalPackageDiscarded & IConcertClientPackageBridge::OnLocalPackageDiscarded()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145022"></a>

## IConcertClientPackageBridge::RegisterPackageHotReloadHint

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 62 · prototype

```
void IConcertClientPackageBridge::RegisterPackageHotReloadHint(FName PackageReloadHintName,FPackageHotReloadHintDelegate FilterHandle)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145023"></a>

## IConcertClientPackageBridge::CanSkipHotReload

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 65 · prototype

```
bool IConcertClientPackageBridge::CanSkipHotReload(const FConcertPackageInfo & PackageInfo) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145024"></a>

## IConcertClientPackageBridge::UnregisterPackageHotReloadHint

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 68 · prototype

```
void IConcertClientPackageBridge::UnregisterPackageHotReloadHint(FName PackageReloadHintName)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145025"></a>

## IConcertClientPackageBridge::RegisterPackageFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 71 · prototype

```
void IConcertClientPackageBridge::RegisterPackageFilter(FName FilterName,FPackageFilterDelegate FilterHandle)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145026"></a>

## IConcertClientPackageBridge::IsPackageFiltered

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 74 · prototype

```
EPackageFilterResult IConcertClientPackageBridge::IsPackageFiltered(const FConcertPackageInfo & PackageInfo) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145027"></a>

## IConcertClientPackageBridge::UnregisterPackageFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 77 · prototype

```
void IConcertClientPackageBridge::UnregisterPackageFilter(FName FilterName)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145028"></a>

## IConcertClientPackageBridge::GetIgnoreLocalSaveRef

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 84 · prototype

```
bool & IConcertClientPackageBridge::GetIgnoreLocalSaveRef()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145029"></a>

## IConcertClientPackageBridge::GetIgnoreLocalDiscardRef

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPackageBridge.h, строка 90 · prototype

```
bool & IConcertClientPackageBridge::GetIgnoreLocalDiscardRef()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145030"></a>

## IConcertClientPresenceManager::~IConcertClientPresenceManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceManager.h, строка 14 · prototype

```
IConcertClientPresenceManager::~IConcertClientPresenceManager()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145031"></a>

## IConcertClientPresenceManager::SetPresenceModeFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceManager.h, строка 21 · prototype

```
void IConcertClientPresenceManager::SetPresenceModeFactory(TSharedRef<IConcertClientPresenceModeFactory> InFactory)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145032"></a>

## IConcertClientPresenceManager::SetPresenceEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceManager.h, строка 26 · prototype

```
void IConcertClientPresenceManager::SetPresenceEnabled(const bool bIsEnabled=true)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145033"></a>

## IConcertClientPresenceManager::SetPresenceVisibility

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceManager.h, строка 35 · prototype

```
void IConcertClientPresenceManager::SetPresenceVisibility(const FString & InDisplayName,bool bVisibility,bool bPropagateToAll=false)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145034"></a>

## IConcertClientPresenceManager::SetPresenceVisibility

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceManager.h, строка 43 · prototype

```
void IConcertClientPresenceManager::SetPresenceVisibility(const FGuid & EndpointId,bool bVisibility,bool bPropagateToAll=false)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145035"></a>

## IConcertClientPresenceManager::GetPresenceTransform

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceManager.h, строка 50 · prototype

```
FTransform IConcertClientPresenceManager::GetPresenceTransform(const FGuid & EndpointId) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145036"></a>

## IConcertClientPresenceManager::InitiateJumpToPresence

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceManager.h, строка 56 · prototype

```
void IConcertClientPresenceManager::InitiateJumpToPresence(const FGuid & InEndpointId,const FTransform & InTransformOffet=FTransform::Identity)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145037"></a>

## IConcertClientPresenceManager::GetPresenceWorldPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceManager.h, строка 69 · prototype

```
FString IConcertClientPresenceManager::GetPresenceWorldPath(const FGuid & EndpointId,EEditorPlayMode & OutEditorPlayMode) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145038"></a>

## IConcertClientBasePresenceMode::~IConcertClientBasePresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceMode.h, строка 26 · prototype

```
IConcertClientBasePresenceMode::~IConcertClientBasePresenceMode()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145039"></a>

## IConcertClientBasePresenceMode::SendEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceMode.h, строка 33 · prototype

```
void IConcertClientBasePresenceMode::SendEvents(IConcertClientSession & Session)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145040"></a>

## IConcertClientBasePresenceMode::GetTransform

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceMode.h, строка 39 · prototype

```
FTransform IConcertClientBasePresenceMode::GetTransform()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145041"></a>

## IConcertClientBasePresenceMode::GetVRDeviceType

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceMode.h, строка 46 · prototype

```
FName IConcertClientBasePresenceMode::GetVRDeviceType() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145042"></a>

## IConcertClientBasePresenceMode::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceMode.h, строка 52 · prototype

```
void IConcertClientBasePresenceMode::AddReferencedObjects(FReferenceCollector & Collector)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145043"></a>

## IConcertClientPresenceModeFactory::~IConcertClientPresenceModeFactory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceMode.h, строка 64 · prototype

```
IConcertClientPresenceModeFactory::~IConcertClientPresenceModeFactory()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145044"></a>

## IConcertClientPresenceModeFactory::ShouldResetPresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceMode.h, строка 71 · prototype

```
bool IConcertClientPresenceModeFactory::ShouldResetPresenceMode() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145045"></a>

## IConcertClientPresenceModeFactory::CreatePresenceMode

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceMode.h, строка 79 · prototype

```
TUniquePtr<IConcertClientBasePresenceMode> IConcertClientPresenceModeFactory::CreatePresenceMode()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145046"></a>

## IConcertClientPresenceModeFactory::AddReferencedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientPresenceMode.h, строка 85 · prototype

```
void IConcertClientPresenceModeFactory::AddReferencedObjects(FReferenceCollector & Collector)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145047"></a>

## IConcertClientSequencerManager::~IConcertClientSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 12 · prototype

```
IConcertClientSequencerManager::~IConcertClientSequencerManager()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145048"></a>

## IConcertClientSequencerManager::IsSequencerPlaybackSyncEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 17 · prototype

```
bool IConcertClientSequencerManager::IsSequencerPlaybackSyncEnabled() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145049"></a>

## IConcertClientSequencerManager::SetSequencerPlaybackSync

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 24 · prototype

```
void IConcertClientSequencerManager::SetSequencerPlaybackSync(bool bEnable)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145050"></a>

## IConcertClientSequencerManager::IsUnrelatedSequencerTimelineSyncEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 29 · prototype

```
bool IConcertClientSequencerManager::IsUnrelatedSequencerTimelineSyncEnabled() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145051"></a>

## IConcertClientSequencerManager::SetUnrelatedSequencerTimelineSync

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 36 · prototype

```
void IConcertClientSequencerManager::SetUnrelatedSequencerTimelineSync(bool bEnable)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145052"></a>

## IConcertClientSequencerManager::IsSequencerRemoteOpenEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 41 · prototype

```
bool IConcertClientSequencerManager::IsSequencerRemoteOpenEnabled() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145053"></a>

## IConcertClientSequencerManager::IsSequencerRemoteCloseEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 46 · prototype

```
bool IConcertClientSequencerManager::IsSequencerRemoteCloseEnabled() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145054"></a>

## IConcertClientSequencerManager::IsSequencerPacingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 51 · prototype

```
bool IConcertClientSequencerManager::IsSequencerPacingEnabled() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145055"></a>

## IConcertClientSequencerManager::SequencerPacingDuration

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 56 · prototype

```
float IConcertClientSequencerManager::SequencerPacingDuration() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145056"></a>

## IConcertClientSequencerManager::SetSequencerRemoteOpen

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 64 · prototype

```
void IConcertClientSequencerManager::SetSequencerRemoteOpen(bool bEnable)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145057"></a>

## IConcertClientSequencerManager::SetSequencerRemoteClose

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 72 · prototype

```
void IConcertClientSequencerManager::SetSequencerRemoteClose(bool bEnable)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145058"></a>

## IConcertClientSequencerManager::SuspendSequencerPacing

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 77 · prototype

```
void IConcertClientSequencerManager::SuspendSequencerPacing()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145059"></a>

## IConcertClientSequencerManager::ResumeSequencerPacing

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 82 · prototype

```
void IConcertClientSequencerManager::ResumeSequencerPacing()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145060"></a>

## IConcertClientSequencerManager::SetSequencerPacingEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 89 · prototype

```
void IConcertClientSequencerManager::SetSequencerPacingEnabled(bool bEnable)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145061"></a>

## IConcertClientSequencerManager::SetSequencerPacingDuration

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientSequencerManager.h, строка 96 · prototype

```
void IConcertClientSequencerManager::SetSequencerPacingDuration(float Duration)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145062"></a>

## FConcertClientLocalTransactionCommonData::FConcertClientLocalTransactionCommonData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 20 · function

```
FConcertClientLocalTransactionCommonData::FConcertClientLocalTransactionCommonData(const FText InTransactionTitle,const FGuid & InTransactionId,const FGuid & InOperationId,UObject * InPrimaryObject)
```

AST · строки 20–26

```
21 Инициализирует — : TransactionTitle(InTransactionTitle) , TransactionId(InTransactionId) , OperationId(InOperationId) , PrimaryObject(InPrimaryObject)
25 Пустое тело функции.
```

<a id="sym-145063"></a>

## FConcertConflictDescriptionBase::FConcertConflictDescriptionBase

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 66 · prototype

```
FConcertConflictDescriptionBase::FConcertConflictDescriptionBase()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145064"></a>

## FConcertConflictDescriptionBase::~FConcertConflictDescriptionBase

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 67 · prototype

```
FConcertConflictDescriptionBase::~FConcertConflictDescriptionBase()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145065"></a>

## FConcertConflictDescriptionBase::GetConflictDetails

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 69 · function

```
FText FConcertConflictDescriptionBase::GetConflictDetails() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FText()
```

<a id="sym-145066"></a>

## FConcertConflictDescriptionBase::GetConflictTitle

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 73 · function

```
FText FConcertConflictDescriptionBase::GetConflictTitle() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FText()
```

<a id="sym-145067"></a>

## FConcertTransactionFilterArgs::FConcertTransactionFilterArgs

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 85 · function

```
FConcertTransactionFilterArgs::FConcertTransactionFilterArgs(UObject * InObjectToFilter,UPackage * InPackage,const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 85–89

```
86 Инициализирует — : ObjectToFilter(InObjectToFilter) , Package(InPackage) , TransactionEvent(InTransactionEvent)
89 Пустое тело функции.
```

<a id="sym-145068"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 92 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnApplyTransaction,ETransactionNotification,const bool bIsSnapshot)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnApplyTransaction,ETransactionNotification,const bool bIsSnapshot). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-145069"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 94 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(ETransactionFilterResult,FTransactionFilterDelegate,UObject *,UPackage *)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (ETransactionFilterResult,FTransactionFilterDelegate,UObject *,UPackage *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-145070"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 95 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(ETransactionFilterResult,FOnFilterTransactionDelegate,const FConcertTransactionFilterArgs &)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (ETransactionFilterResult,FOnFilterTransactionDelegate,const FConcertTransactionFilterArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-145071"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 96 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConcertClientLocalTransactionSnapshot,const FConcertClientLocalTransactionCommonData &,const FConcertClientLocalTransactionSnapshotData &)
```

Явное объявление · строки 96–96

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientLocalTransactionSnapshot,const FConcertClientLocalTransactionCommonData &,const FConcertClientLocalTransactionSnapshotData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-145072"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 97 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConcertClientLocalTransactionFinalized,const FConcertClientLocalTransactionCommonData &,const FConcertClientLocalTransactionFinalizedData &)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientLocalTransactionFinalized,const FConcertClientLocalTransactionCommonData &,const FConcertClientLocalTransactionFinalizedData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-145073"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 98 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConcertConflictResolutionForPendingSend,const FConcertConflictDescriptionBase & ConflictDescription)
```

Явное объявление · строки 98–98

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertConflictResolutionForPendingSend,const FConcertConflictDescriptionBase & ConflictDescription). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145074"></a>

## IConcertClientTransactionBridge::NewInstance

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 111 · prototype

```
TUniquePtr<IConcertClientTransactionBridge> IConcertClientTransactionBridge::NewInstance()
```

[Разбор связанной реализации](symbols-0145.md#sym-144086)

Комментарий исходника

```
Create a new instance of the concrete implementation of this class.
```

<a id="sym-145075"></a>

## IConcertClientTransactionBridge::FScopedIgnoreLocalTransaction::FScopedIgnoreLocalTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 116 · function

```
IConcertClientTransactionBridge::FScopedIgnoreLocalTransaction::FScopedIgnoreLocalTransaction(IConcertClientTransactionBridge & InTransactionBridge)
```

AST · строки 116–119

```
117 Инициализирует — : TGuardValue(InTransactionBridge.GetIgnoreLocalTransactionsRef(), true)
118 Пустое тело функции.
```

<a id="sym-145076"></a>

## IConcertClientTransactionBridge::~IConcertClientTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 122 · prototype

```
IConcertClientTransactionBridge::~IConcertClientTransactionBridge()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145077"></a>

## IConcertClientTransactionBridge::SetIncludeEditorOnlyProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 128 · prototype

```
void IConcertClientTransactionBridge::SetIncludeEditorOnlyProperties(const bool InIncludeEditorOnlyProperties)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145078"></a>

## IConcertClientTransactionBridge::SetIncludeNonPropertyObjectData

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 134 · prototype

```
void IConcertClientTransactionBridge::SetIncludeNonPropertyObjectData(const bool InIncludeNonPropertyObjectData)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145079"></a>

## IConcertClientTransactionBridge::SetIncludeAnnotationObjectChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 141 · prototype

```
void IConcertClientTransactionBridge::SetIncludeAnnotationObjectChanges(const bool InIncludeAnnotationObjectChanges)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145080"></a>

## IConcertClientTransactionBridge::OnLocalTransactionSnapshot

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 147 · prototype

```
FOnConcertClientLocalTransactionSnapshot & IConcertClientTransactionBridge::OnLocalTransactionSnapshot()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145081"></a>

## IConcertClientTransactionBridge::OnLocalTransactionFinalized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 153 · prototype

```
FOnConcertClientLocalTransactionFinalized & IConcertClientTransactionBridge::OnLocalTransactionFinalized()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145082"></a>

## IConcertClientTransactionBridge::OnConflictResolutionForPendingSend

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 156 · prototype

```
FOnConcertConflictResolutionForPendingSend & IConcertClientTransactionBridge::OnConflictResolutionForPendingSend()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145083"></a>

## IConcertClientTransactionBridge::CanApplyRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 162 · prototype

```
bool IConcertClientTransactionBridge::CanApplyRemoteTransaction() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145084"></a>

## IConcertClientTransactionBridge::OnApplyTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 168 · prototype

```
FOnApplyTransaction & IConcertClientTransactionBridge::OnApplyTransaction()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145085"></a>

## IConcertClientTransactionBridge::ApplyRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 198 · prototype

```
void IConcertClientTransactionBridge::ApplyRemoteTransaction(const FConcertTransactionEventBase & InEvent,const FConcertSessionVersionInfo * InVersionInfo,const TArray<FName> & InPackagesToProcess,const FConcertLocalIdentifierTable * InLocalIdentifierTablePtr,const bool bIsSnapshot,FRemoteTransactionResult * ResultInfo=nullptr)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145086"></a>

## IConcertClientTransactionBridge::ApplyRemoteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 210 · prototype

```
void IConcertClientTransactionBridge::ApplyRemoteTransaction(const FConcertTransactionEventBase & InEvent,const FConcertSessionVersionInfo * InVersionInfo,const TArray<FName> & InPackagesToProcess,const FConcertLocalIdentifierTable * InLocalIdentifierTablePtr,const bool bIsSnapshot,const class FConcertSyncWorldRemapper & ConcertSyncWorldRemapper,FRemoteTransactionResult * ResultInfo=nullptr)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145087"></a>

## IConcertClientTransactionBridge::RegisterTransactionFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 214 · prototype

```
void IConcertClientTransactionBridge::RegisterTransactionFilter(FName FilterName,PRAGMA_DISABLE_DEPRECATION_WARNINGS FTransactionFilterDelegate FilterHandle PRAGMA_ENABLE_DEPRECATION_WARNINGS)
```

Комментарий исходника

```
Callback to register delegate for handling transaction events
```

<a id="sym-145088"></a>

## IConcertClientTransactionBridge::RegisterTransactionFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 221 · prototype

```
void IConcertClientTransactionBridge::RegisterTransactionFilter(FName FilterName,FOnFilterTransactionDelegate FilterDelegate)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145089"></a>

## IConcertClientTransactionBridge::UnregisterTransactionFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 224 · prototype

```
void IConcertClientTransactionBridge::UnregisterTransactionFilter(FName FilterName)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145090"></a>

## IConcertClientTransactionBridge::StartBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 231 · prototype

```
void IConcertClientTransactionBridge::StartBridge()
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145091"></a>

## IConcertClientTransactionBridge::StopBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 237 · prototype

```
void IConcertClientTransactionBridge::StopBridge()
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145092"></a>

## IConcertClientTransactionBridge::GetIgnoreLocalTransactionsRef

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 244 · prototype

```
bool & IConcertClientTransactionBridge::GetIgnoreLocalTransactionsRef()
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145093"></a>

## IConcertClientTransactionBridge::RegisterTransactionFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 248 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void IConcertClientTransactionBridge::RegisterTransactionFilter(FName FilterName,FTransactionFilterDelegate FilterHandle)
```

AST · строки 248–257

```
253 Вызывает RegisterTransactionFilter(FilterName, FOnFilterTransactionDelegate::CreateLambda([FilterHandle = MoveTemp(FilterHandle)](const FConcertTransactionFilterArgs& FilterArgs) { return FilterHandle.Execute(FilterArgs.ObjectToFilter, FilterArgs.Package); }))
```

<a id="sym-145094"></a>

## IConcertClientTransactionBridge::RegisterTransactionFilter::__anonda42f0e10102

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientTransactionBridge.h, строка 254 · function

```
IConcertClientTransactionBridge::RegisterTransactionFilter::__anonda42f0e10102(const FConcertTransactionFilterArgs& FilterArgs)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [FilterHandle = MoveTemp(FilterHandle)]
255 Возвращает FilterHandle.Execute(FilterArgs.ObjectToFilter, FilterArgs.Package)
```

<a id="sym-145095"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanFinalizeWorkspaceDelegate)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanFinalizeWorkspaceDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-145096"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 20 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanProcessPendingPackages)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanProcessPendingPackages). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-145097"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnWorkspaceSynchronized)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWorkspaceSynchronized). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-145098"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnFinalizeWorkspaceSyncCompleted)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFinalizeWorkspaceSyncCompleted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-145099"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnActivityAddedOrUpdated,const FConcertClientInfo &,const FConcertSyncActivity &,const FStructOnScope &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnActivityAddedOrUpdated,const FConcertClientInfo &,const FConcertSyncActivity &,const FStructOnScope &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-145100"></a>

## IConcertClientWorkspace::GetSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 32 · prototype

```
IConcertClientSession & IConcertClientWorkspace::GetSession() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145101"></a>

## IConcertClientWorkspace::GetWorkspaceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 37 · prototype

```
FGuid IConcertClientWorkspace::GetWorkspaceLockId() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145102"></a>

## IConcertClientWorkspace::GetResourceLockId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 42 · prototype

```
FGuid IConcertClientWorkspace::GetResourceLockId(const FName InResourceName) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145103"></a>

## IConcertClientWorkspace::AreResourcesLockedBy

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 51 · prototype

```
bool IConcertClientWorkspace::AreResourcesLockedBy(TArrayView<const FName> ResourceNames,const FGuid & ClientId)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145104"></a>

## IConcertClientWorkspace::LockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 58 · prototype

```
TFuture<FConcertResourceLockResponse> IConcertClientWorkspace::LockResources(TArray<FName> InResourceName)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145105"></a>

## IConcertClientWorkspace::UnlockResources

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 65 · prototype

```
TFuture<FConcertResourceLockResponse> IConcertClientWorkspace::UnlockResources(TArray<FName> InResourceName)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145106"></a>

## IConcertClientWorkspace::HasSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 71 · prototype

```
bool IConcertClientWorkspace::HasSessionChanges() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145107"></a>

## IConcertClientWorkspace::GatherSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 78 · prototype

```
TArray<FName> IConcertClientWorkspace::GatherSessionChanges(bool IgnorePersisted=true)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145108"></a>

## IConcertClientWorkspace::GetValidPackageSessionPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 85 · prototype

```
TOptional<FString> IConcertClientWorkspace::GetValidPackageSessionPath(FName PackageName) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145109"></a>

## IConcertClientWorkspace::PersistSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 88 · prototype

```
FPersistResult IConcertClientWorkspace::PersistSessionChanges(FPersistParameters InParam)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145110"></a>

## IConcertClientWorkspace::GetActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 97 · prototype

```
void IConcertClientWorkspace::GetActivities(const int64 FirstActivityIdToFetch,const int64 MaxNumActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,TArray<FConcertSessionActivity> & OutActivities) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145111"></a>

## IConcertClientWorkspace::GetLastActivityId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 102 · prototype

```
int64 IConcertClientWorkspace::GetLastActivityId() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145112"></a>

## IConcertClientWorkspace::OnActivityAddedOrUpdated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 107 · prototype

```
FOnActivityAddedOrUpdated & IConcertClientWorkspace::OnActivityAddedOrUpdated()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145113"></a>

## IConcertClientWorkspace::HasLiveTransactionSupport

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 115 · prototype

```
bool IConcertClientWorkspace::HasLiveTransactionSupport(class UPackage * InPackage) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145114"></a>

## IConcertClientWorkspace::ShouldIgnorePackageDirtyEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 122 · prototype

```
bool IConcertClientWorkspace::ShouldIgnorePackageDirtyEvent(class UPackage * InPackage) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145115"></a>

## IConcertClientWorkspace::FindTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 134 · prototype

```
bool IConcertClientWorkspace::FindTransactionEvent(const int64 TransactionEventId,FConcertSyncTransactionEvent & OutTransactionEvent,const bool bMetaDataOnly) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145116"></a>

## IConcertClientWorkspace::FindOrRequestTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 145 · prototype

```
TFuture<TOptional<FConcertSyncTransactionEvent>> IConcertClientWorkspace::FindOrRequestTransactionEvent(const int64 TransactionEventId,const bool bMetaDataOnly)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145117"></a>

## IConcertClientWorkspace::FindPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 153 · prototype

```
bool IConcertClientWorkspace::FindPackageEvent(const int64 PackageEventId,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145118"></a>

## IConcertClientWorkspace::FindReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 161 · prototype

```
bool IConcertClientWorkspace::FindReplicationEvent(const int64 ReplicationEventId,FConcertSyncReplicationEvent & OutReplicationEvent) const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145119"></a>

## IConcertClientWorkspace::OnWorkspaceSynchronized

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 167 · prototype

```
FOnWorkspaceSynchronized & IConcertClientWorkspace::OnWorkspaceSynchronized()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145120"></a>

## IConcertClientWorkspace::OnFinalizeWorkspaceSyncCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 172 · prototype

```
FOnFinalizeWorkspaceSyncCompleted & IConcertClientWorkspace::OnFinalizeWorkspaceSyncCompleted()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145121"></a>

## IConcertClientWorkspace::AddWorkspaceFinalizeDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 182 · prototype

```
void IConcertClientWorkspace::AddWorkspaceFinalizeDelegate(FName InDelegateName,FCanFinalizeWorkspaceDelegate InDelegate)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145122"></a>

## IConcertClientWorkspace::RemoveWorkspaceFinalizeDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 188 · prototype

```
void IConcertClientWorkspace::RemoveWorkspaceFinalizeDelegate(FName InDelegateName)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145123"></a>

## IConcertClientWorkspace::AddWorkspaceCanProcessPackagesDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 198 · prototype

```
void IConcertClientWorkspace::AddWorkspaceCanProcessPackagesDelegate(FName InDelegateName,FCanProcessPendingPackages Delegate)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145124"></a>

## IConcertClientWorkspace::RemoveWorkspaceCanProcessPackagesDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 204 · prototype

```
void IConcertClientWorkspace::RemoveWorkspaceCanProcessPackagesDelegate(FName InDelegateName)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145125"></a>

## IConcertClientWorkspace::IsReloadingPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 209 · prototype

```
bool IConcertClientWorkspace::IsReloadingPackage(FName PackageName) const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145126"></a>

## IConcertClientWorkspace::GetDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 214 · prototype

```
IConcertClientDataStore & IConcertClientWorkspace::GetDataStore()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145127"></a>

## IConcertClientWorkspace::IsAssetModifiedByOtherClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 224 · prototype

```
bool IConcertClientWorkspace::IsAssetModifiedByOtherClients(const FName & AssetName,int32 * OutOtherClientsWithModifNum=nullptr,TArray<FConcertClientInfo> * OutOtherClientsWithModifInfo=nullptr,int32 OtherClientsWithModifMaxFetchNum=0) const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145128"></a>

## IConcertClientWorkspace::SetIgnoreOnRestoreFlagForEmittedActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertClientWorkspace.h, строка 232 · prototype

```
void IConcertClientWorkspace::SetIgnoreOnRestoreFlagForEmittedActivities(bool bIgnore)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145129"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConcertClientWorkspaceStartupOrShutdown,const TSharedPtr<IConcertClientWorkspace> &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientWorkspaceStartupOrShutdown,const TSharedPtr<IConcertClientWorkspace> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145130"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConcertClientSyncSessionStartupOrShutdown,const IConcertSyncClient *)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientSyncSessionStartupOrShutdown,const IConcertSyncClient *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145131"></a>

## IConcertSyncClient::~IConcertSyncClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 46 · prototype

```
IConcertSyncClient::~IConcertSyncClient()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145132"></a>

## IConcertSyncClient::Startup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 49 · prototype

```
void IConcertSyncClient::Startup(const UConcertClientConfig * InClientConfig,const EConcertSyncSessionFlags InSessionFlags)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145133"></a>

## IConcertSyncClient::Shutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 52 · prototype

```
void IConcertSyncClient::Shutdown()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145134"></a>

## IConcertSyncClient::GetConcertClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 55 · prototype

```
IConcertClientRef IConcertSyncClient::GetConcertClient() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145135"></a>

## IConcertSyncClient::GetWorkspace

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 58 · prototype

```
TSharedPtr<IConcertClientWorkspace> IConcertSyncClient::GetWorkspace() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145136"></a>

## IConcertSyncClient::GetPresenceManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 66 · prototype

```
IConcertClientPresenceManager * IConcertSyncClient::GetPresenceManager() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145137"></a>

## IConcertSyncClient::GetSequencerManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 72 · prototype

```
IConcertClientSequencerManager * IConcertSyncClient::GetSequencerManager() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145138"></a>

## IConcertSyncClient::GetReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 78 · prototype

```
IConcertClientReplicationManager * IConcertSyncClient::GetReplicationManager() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145139"></a>

## IConcertSyncClient::OnWorkspaceStartup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 83 · prototype

```
FOnConcertClientWorkspaceStartupOrShutdown & IConcertSyncClient::OnWorkspaceStartup()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145140"></a>

## IConcertSyncClient::OnWorkspaceShutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 86 · prototype

```
FOnConcertClientWorkspaceStartupOrShutdown & IConcertSyncClient::OnWorkspaceShutdown()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145141"></a>

## IConcertSyncClient::OnSyncSessionStartup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 89 · prototype

```
FOnConcertClientSyncSessionStartupOrShutdown & IConcertSyncClient::OnSyncSessionStartup()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145142"></a>

## IConcertSyncClient::OnSyncSessionShutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 92 · prototype

```
FOnConcertClientSyncSessionStartupOrShutdown & IConcertSyncClient::OnSyncSessionShutdown()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145143"></a>

## IConcertSyncClient::PersistSpecificChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 97 · prototype

```
void IConcertSyncClient::PersistSpecificChanges(TArrayView<const FName> Packages)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145144"></a>

## IConcertSyncClient::PersistAllSessionChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 100 · prototype

```
void IConcertSyncClient::PersistAllSessionChanges()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145145"></a>

## IConcertSyncClient::GetSessionClientActions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 108 · prototype

```
void IConcertSyncClient::GetSessionClientActions(const FConcertSessionClientInfo & InClientInfo,TArray<FConcertActionDefinition> & OutActions) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145146"></a>

## IConcertSyncClient::SetFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 111 · prototype

```
void IConcertSyncClient::SetFileSharingService(TSharedPtr<IConcertFileSharingService> InFileSharingService)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145147"></a>

## IConcertSyncClient::GetTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 116 · prototype

```
IConcertClientTransactionBridge * IConcertSyncClient::GetTransactionBridge() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145148"></a>

## IConcertSyncClient::GetPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 119 · prototype

```
IConcertClientPackageBridge * IConcertSyncClient::GetPackageBridge() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145149"></a>

## IConcertSyncClient::GetReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClient.h, строка 122 · prototype

```
IConcertClientReplicationBridge * IConcertSyncClient::GetReplicationBridge() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145150"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnConcertClientCreated,TSharedRef<IConcertSyncClient>)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConcertClientCreated,TSharedRef<IConcertSyncClient>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145151"></a>

## IConcertSyncClientModule::Get

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 31 · function

```
IConcertSyncClientModule & IConcertSyncClientModule::Get()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static const FName ModuleName = "ConcertSyncClient";
34 Возвращает FModuleManager::LoadModuleChecked<IConcertSyncClientModule>(ModuleName)
```

<a id="sym-145152"></a>

## IConcertSyncClientModule::IsAvailable

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 42 · function

```
bool IConcertSyncClientModule::IsAvailable()
```

AST · строки 42–46

```
44 Объявляет — static const FName ModuleName = "ConcertSyncClient";
45 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-145153"></a>

## IConcertSyncClientModule::ParseClientSettings

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 53 · prototype

```
UConcertClientConfig * IConcertSyncClientModule::ParseClientSettings(const TCHAR * CommandLine)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145154"></a>

## IConcertSyncClientModule::CreateClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 60 · prototype

```
TSharedRef<IConcertSyncClient> IConcertSyncClientModule::CreateClient(const FString & InRole)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145155"></a>

## IConcertSyncClientModule::GetPackageBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 63 · prototype

```
IConcertClientPackageBridge & IConcertSyncClientModule::GetPackageBridge()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145156"></a>

## IConcertSyncClientModule::GetTransactionBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 66 · prototype

```
IConcertClientTransactionBridge & IConcertSyncClientModule::GetTransactionBridge()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145157"></a>

## IConcertSyncClientModule::GetReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 69 · prototype

```
IConcertClientReplicationBridge & IConcertSyncClientModule::GetReplicationBridge()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145158"></a>

## IConcertSyncClientModule::GetClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 72 · prototype

```
TArray<TSharedRef<IConcertSyncClient>> IConcertSyncClientModule::GetClients() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145159"></a>

## IConcertSyncClientModule::GetClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 75 · prototype

```
TSharedPtr<IConcertSyncClient> IConcertSyncClientModule::GetClient(const FString & InRole) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145160"></a>

## IConcertSyncClientModule::OnClientCreated

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/IConcertSyncClientModule.h, строка 78 · prototype

```
FOnConcertClientCreated & IConcertSyncClientModule::OnClientCreated()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145161"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationBridge.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FConcertClientReplicationBridgeObjectEvent,UObject &)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FConcertClientReplicationBridgeObjectEvent,UObject &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145162"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationBridge.h, строка 14 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FConcertClientReplicationBridgeObjectPathEvent,const FSoftObjectPath &)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FConcertClientReplicationBridgeObjectPathEvent,const FSoftObjectPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145163"></a>

## IConcertClientReplicationBridge::~IConcertClientReplicationBridge

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationBridge.h, строка 38 · prototype

```
IConcertClientReplicationBridge::~IConcertClientReplicationBridge()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145164"></a>

## IConcertClientReplicationBridge::PushTrackedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationBridge.h, строка 46 · prototype

```
void IConcertClientReplicationBridge::PushTrackedObjects(TArrayView<const FSoftObjectPath> TrackedObjects)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145165"></a>

## IConcertClientReplicationBridge::PopTrackedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationBridge.h, строка 52 · prototype

```
void IConcertClientReplicationBridge::PopTrackedObjects(TArrayView<const FSoftObjectPath> TrackedObjects)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145166"></a>

## IConcertClientReplicationBridge::IsObjectAvailable

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationBridge.h, строка 65 · prototype

```
bool IConcertClientReplicationBridge::IsObjectAvailable(const FSoftObjectPath & Path)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145167"></a>

## IConcertClientReplicationBridge::FindObjectIfAvailable

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationBridge.h, строка 76 · prototype

```
UObject * IConcertClientReplicationBridge::FindObjectIfAvailable(const FSoftObjectPath & Path)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145168"></a>

## IConcertClientReplicationBridge::OnObjectDiscovered

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationBridge.h, строка 79 · prototype

```
FConcertClientReplicationBridgeObjectEvent & IConcertClientReplicationBridge::OnObjectDiscovered()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145169"></a>

## IConcertClientReplicationBridge::OnObjectHidden

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationBridge.h, строка 81 · prototype

```
FConcertClientReplicationBridgeObjectPathEvent & IConcertClientReplicationBridge::OnObjectHidden()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145170"></a>

## UE::ConcertSyncClient::Replication::FJoinReplicatedSessionResult::FJoinReplicatedSessionResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 38 · function

```
UE::ConcertSyncClient::Replication::FJoinReplicatedSessionResult::FJoinReplicatedSessionResult(EJoinReplicationErrorCode ErrorCode,FString DetailedErrorMessage=TEXT (""))
```

AST · строки 38–41

```
39 Инициализирует — : ErrorCode(ErrorCode) , DetailedErrorMessage(MoveTemp(DetailedErrorMessage))
41 Пустое тело функции.
```

<a id="sym-145171"></a>

## IConcertClientReplicationManager::JoinReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 66 · prototype

```
TFuture<UE::ConcertSyncClient::Replication::FJoinReplicatedSessionResult> IConcertClientReplicationManager::JoinReplicationSession(UE::ConcertSyncClient::Replication::FJoinReplicatedSessionArgs Args)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145172"></a>

## IConcertClientReplicationManager::LeaveReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 68 · prototype

```
void IConcertClientReplicationManager::LeaveReplicationSession()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145173"></a>

## IConcertClientReplicationManager::CanJoin

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 74 · prototype

```
bool IConcertClientReplicationManager::CanJoin()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145174"></a>

## IConcertClientReplicationManager::IsConnectedToReplicationSession

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 76 · prototype

```
bool IConcertClientReplicationManager::IsConnectedToReplicationSession()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145175"></a>

## IConcertClientReplicationManager::ForEachRegisteredStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 85 · prototype

```
EStreamEnumerationResult IConcertClientReplicationManager::ForEachRegisteredStream(TFunctionRef<EBreakBehavior (const FConcertReplicationStream & Stream)> Callback) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145176"></a>

## IConcertClientReplicationManager::HasRegisteredStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 87 · prototype

```
UE_API bool IConcertClientReplicationManager::HasRegisteredStreams() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144587)

Комментарий исходника

```
@return Whether this manager has any registered streams (basically whether ForEachRegisteredStream returns EStreamEnumerationResult::Iterated).
```

<a id="sym-145177"></a>

## IConcertClientReplicationManager::GetRegisteredStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 89 · prototype

```
UE_API TArray<FConcertReplicationStream> IConcertClientReplicationManager::GetRegisteredStreams() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144589)

Комментарий исходника

```
@return The streams registered with the server.
```

<a id="sym-145178"></a>

## IConcertClientReplicationManager::RequestAuthorityChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 95 · prototype

```
TFuture<FConcertReplication_ChangeAuthority_Response> IConcertClientReplicationManager::RequestAuthorityChange(FConcertReplication_ChangeAuthority_Request Args)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145179"></a>

## IConcertClientReplicationManager::TakeAuthorityOver

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 97 · prototype

```
UE_API TFuture<FConcertReplication_ChangeAuthority_Response> IConcertClientReplicationManager::TakeAuthorityOver(TConstArrayView<FSoftObjectPath> Objects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144591)

Комментарий исходника

```
Util function that will request authority for all streams for the given objects.
```

<a id="sym-145180"></a>

## IConcertClientReplicationManager::ReleaseAuthorityOf

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 99 · prototype

```
UE_API TFuture<FConcertReplication_ChangeAuthority_Response> IConcertClientReplicationManager::ReleaseAuthorityOf(TConstArrayView<FSoftObjectPath> Objects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144595)

Комментарий исходника

```
Util function that will let go over all authority of the given objects.
```

<a id="sym-145181"></a>

## IConcertClientReplicationManager::ForEachClientOwnedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 106 · prototype

```
EAuthorityEnumerationResult IConcertClientReplicationManager::ForEachClientOwnedObject(TFunctionRef<EBreakBehavior (const FSoftObjectPath & Object,TSet<FGuid> && OwningStreams)> Callback) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145182"></a>

## IConcertClientReplicationManager::GetClientOwnedStreamsForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 108 · prototype

```
TSet<FGuid> IConcertClientReplicationManager::GetClientOwnedStreamsForObject(const FSoftObjectPath & ObjectPath) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145183"></a>

## IConcertClientReplicationManager::HasAuthorityOver

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 110 · prototype

```
bool IConcertClientReplicationManager::HasAuthorityOver(const FSoftObjectPath & ObjectPath) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145184"></a>

## IConcertClientReplicationManager::GetClientOwnedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 112 · prototype

```
UE_API TMap<FSoftObjectPath,TSet<FGuid>> IConcertClientReplicationManager::GetClientOwnedObjects() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144599)

Комментарий исходника

```
@return All owned objects and associated owning streams.
```

<a id="sym-145185"></a>

## IConcertClientReplicationManager::ForEachSyncControlledObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 116 · prototype

```
ESyncControlEnumerationResult IConcertClientReplicationManager::ForEachSyncControlledObject(TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID & Object)> Callback) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145186"></a>

## IConcertClientReplicationManager::NumSyncControlledObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 118 · prototype

```
uint32 IConcertClientReplicationManager::NumSyncControlledObjects() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145187"></a>

## IConcertClientReplicationManager::HasSyncControl

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 120 · prototype

```
bool IConcertClientReplicationManager::HasSyncControl(const FConcertObjectInStreamID & Object) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145188"></a>

## IConcertClientReplicationManager::GetSyncControlledObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 122 · prototype

```
UE_API TSet<FConcertObjectInStreamID> IConcertClientReplicationManager::GetSyncControlledObjects() const
```

[Разбор связанной реализации](symbols-0145.md#sym-144601)

Комментарий исходника

```
Util for converting all sync controlled objects into a TSet.
```

<a id="sym-145189"></a>

## IConcertClientReplicationManager::QueryClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 128 · prototype

```
TFuture<FConcertReplication_QueryReplicationInfo_Response> IConcertClientReplicationManager::QueryClientInfo(FConcertReplication_QueryReplicationInfo_Request Args)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145190"></a>

## IConcertClientReplicationManager::ChangeStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 134 · prototype

```
TFuture<FConcertReplication_ChangeStream_Response> IConcertClientReplicationManager::ChangeStream(FConcertReplication_ChangeStream_Request Args)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145191"></a>

## IConcertClientReplicationManager::ChangeMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 140 · prototype

```
TFuture<FConcertReplication_ChangeMuteState_Response> IConcertClientReplicationManager::ChangeMuteState(FConcertReplication_ChangeMuteState_Request Request)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145192"></a>

## IConcertClientReplicationManager::MuteObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 142 · prototype

```
UE_API TFuture<FConcertReplication_ChangeMuteState_Response> IConcertClientReplicationManager::MuteObjects(TConstArrayView<FSoftObjectPath> Objects,EConcertReplicationMuteOption Flags=EConcertReplicationMuteOption::ObjectAndSubobjects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144603)

Комментарий исходника

```
Util function that will mute all of Objects.
```

<a id="sym-145193"></a>

## IConcertClientReplicationManager::UnmuteObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 144 · prototype

```
UE_API TFuture<FConcertReplication_ChangeMuteState_Response> IConcertClientReplicationManager::UnmuteObjects(TSet<FSoftObjectPath> Objects,EConcertReplicationMuteOption Flags=EConcertReplicationMuteOption::ObjectAndSubobjects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144604)

Комментарий исходника

```
Util function that will unmute all of Objects.
```

<a id="sym-145194"></a>

## IConcertClientReplicationManager::QueryMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 146 · prototype

```
TFuture<FConcertReplication_QueryMuteState_Response> IConcertClientReplicationManager::QueryMuteState(FConcertReplication_QueryMuteState_Request Request={})
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145195"></a>

## IConcertClientReplicationManager::QueryMuteState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 147 · prototype

```
UE_API TFuture<FConcertReplication_QueryMuteState_Response> IConcertClientReplicationManager::QueryMuteState(TSet<FSoftObjectPath> Objects)
```

[Разбор связанной реализации](symbols-0145.md#sym-144605)

<a id="sym-145196"></a>

## IConcertClientReplicationManager::RestoreContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 150 · prototype

```
TFuture<FConcertReplication_RestoreContent_Response> IConcertClientReplicationManager::RestoreContent(FConcertReplication_RestoreContent_Request Request={})
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145197"></a>

## IConcertClientReplicationManager::PutClientState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 156 · prototype

```
TFuture<FConcertReplication_PutState_Response> IConcertClientReplicationManager::PutClientState(FConcertReplication_PutState_Request Request)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145198"></a>

## IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 158 · prototype

```
IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE(FOnPreStreamsChanged)
```

Явное объявление · строки 158–158

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreStreamsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-145199"></a>

## IConcertClientReplicationManager::OnPreStreamsChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 160 · prototype

```
FOnPreStreamsChanged & IConcertClientReplicationManager::OnPreStreamsChanged()
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145200"></a>

## IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 162 · prototype

```
IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE(FOnPostStreamsChanged)
```

Явное объявление · строки 162–162

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostStreamsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-145201"></a>

## IConcertClientReplicationManager::OnPostStreamsChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 164 · prototype

```
FOnPostStreamsChanged & IConcertClientReplicationManager::OnPostStreamsChanged()
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145202"></a>

## IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 166 · prototype

```
IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE(FOnPreAuthorityChanged)
```

Явное объявление · строки 166–166

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreAuthorityChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-145203"></a>

## IConcertClientReplicationManager::OnPreAuthorityChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 168 · prototype

```
FOnPreAuthorityChanged & IConcertClientReplicationManager::OnPreAuthorityChanged()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145204"></a>

## IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 170 · prototype

```
IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE(FOnPostAuthorityChanged)
```

Явное объявление · строки 170–170

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostAuthorityChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-145205"></a>

## IConcertClientReplicationManager::OnPostAuthorityChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 172 · prototype

```
FOnPostAuthorityChanged & IConcertClientReplicationManager::OnPostAuthorityChanged()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145206"></a>

## IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 174 · prototype

```
IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE(FSyncControlChanged)
```

Явное объявление · строки 174–174

```
Объявляет многоадресный делегат. Аргументы объявления — (FSyncControlChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-145207"></a>

## IConcertClientReplicationManager::OnPreSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 176 · prototype

```
FSyncControlChanged & IConcertClientReplicationManager::OnPreSyncControlChanged()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145208"></a>

## IConcertClientReplicationManager::OnPostSyncControlChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 178 · prototype

```
FSyncControlChanged & IConcertClientReplicationManager::OnPostSyncControlChanged()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145209"></a>

## IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 180 · prototype

```
IConcertClientReplicationManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRemoteEditApplied,const UE::ConcertSyncClient::Replication::FRemoteEditEvent &)
```

Явное объявление · строки 180–180

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRemoteEditApplied,const UE::ConcertSyncClient::Replication::FRemoteEditEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145210"></a>

## IConcertClientReplicationManager::OnPreRemoteEditApplied

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 185 · prototype

```
FOnRemoteEditApplied & IConcertClientReplicationManager::OnPreRemoteEditApplied()
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145211"></a>

## IConcertClientReplicationManager::OnPostRemoteEditApplied

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 190 · prototype

```
FOnRemoteEditApplied & IConcertClientReplicationManager::OnPostRemoteEditApplied()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-145212"></a>

## IConcertClientReplicationManager::~IConcertClientReplicationManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/IConcertClientReplicationManager.h, строка 192 · prototype

```
IConcertClientReplicationManager::~IConcertClientReplicationManager()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145213"></a>

## UE::ConcertSyncClient::Replication::IncrementalBacktrackActivityHistoryForActivityThatSetsContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Public/Replication/Misc/ClientPredictionUtils.h, строка 31 · prototype

```
TOptional<int64> UE::ConcertSyncClient::Replication::IncrementalBacktrackActivityHistoryForActivityThatSetsContent(const IConcertClientWorkspace & Workspace,const FConcertClientInfo & ClientInfo,TArray<FConcertBaseStreamInfo> & OutStreams,TArray<FConcertObjectInStreamID> & OutAuthority,int64 MaxToFetch=50,int64 MinActivityIdCutoff=1)
```

[Разбор связанной реализации](symbols-0145.md#sym-144850)

Комментарий исходника

```
Leverages IConcertClientWorkspace::GetActivities to get chunks from the back of the activity history and passes them to
BacktrackActivityHistoryForSettingActivities until an activity is found that sets the specified client's stream and authority content.

@param Workspace The workspace to retrieve the activity history chunks from 
@param ClientInfo Only activities produced by clients that are logically equivalent to this info are considered (@see AreLogicallySameClients)
@param OutStreams The streams the client had, if successful
@param OutAuthority The authority the client had, if successful
@param MaxToFetch Maximum number of activities to fetch with each IConcertClientWorkspace::GetActivities call
@param MinActivityIdCutoff This is the min activity id an activity must have to be considered. Activities before this are not considered.

@return The activity ID that contained the state. Unset if not found.
```

<a id="sym-145214"></a>

## ConcertLiveTransactionAuthorsTestUtils::NotMocked

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 21 · function

```
T ConcertLiveTransactionAuthorsTestUtils::NotMocked(T Ret)
```

AST · строки 21–21

```
21 Вызывает check(false)
21 Возвращает Ret
```

<a id="sym-145215"></a>

## ConcertLiveTransactionAuthorsTestUtils::NotMocked

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 22 · function

```
T ConcertLiveTransactionAuthorsTestUtils::NotMocked()
```

AST · строки 22–22

```
22 Вызывает check(false)
22 Возвращает T()
```

<a id="sym-145216"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::FConcertClientSessionMock

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 28 · function

```
ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::FConcertClientSessionMock(FConcertSyncEndpointIdAndData InLocalClientInfo)
```

AST · строки 28–32

```
29 Инициализирует — : Id(FGuid::NewGuid()) , Name("FConcertClientSessionMock") , LocalClientInfo(MoveTemp(InLocalClientInfo))
32 Пустое тело функции.
```

<a id="sym-145217"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 35 · function

```
const FGuid & ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetId() const
```

Границы Ctags · строки 35–35

```
35 Возвращает Id
```

<a id="sym-145218"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetName

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 36 · function

```
const FString & ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetName() const
```

Границы Ctags · строки 36–36

```
36 Возвращает NotMocked<const FString&>(Name)
```

<a id="sym-145219"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 37 · function

```
const FConcertSessionInfo & ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionInfo() const
```

Границы Ctags · строки 37–37

```
37 Возвращает NotMocked<const FConcertSessionInfo&>(SessionInfo)
```

<a id="sym-145220"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionWorkingDirectory

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 38 · function

```
FString ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionWorkingDirectory() const
```

AST · строки 38–38

```
38 Возвращает FPaths::ProjectIntermediateDir() / TEXT("ConcertClientLiveTransactionAuthorsTest") / Id.ToString()
```

<a id="sym-145221"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionClientEndpointIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 39 · function

```
TArray<FGuid> ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionClientEndpointIds() const
```

AST · строки 39–39

```
39 Возвращает NotMocked<TArray<FGuid>>()
```

<a id="sym-145222"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 40 · function

```
TArray<FConcertSessionClientInfo> ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionClients() const
```

AST · строки 40–40

```
40 Возвращает NotMocked<TArray<FConcertSessionClientInfo>>()
```

<a id="sym-145223"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::FindSessionClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 41 · function

```
bool ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::FindSessionClient(const FGuid & InGuid,FConcertSessionClientInfo & OutInfo) const
```

Возвращает результат GetClient с аргументами InGuid, OutInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает GetClient(InGuid, OutInfo)
```

<a id="sym-145224"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::Startup

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 42 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::Startup()
```

AST · строки 42–42

```
42 Возвращает NotMocked<void>()
```

<a id="sym-145225"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::Shutdown

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 43 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::Shutdown()
```

AST · строки 43–43

```
43 Возвращает NotMocked<void>()
```

<a id="sym-145226"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetScratchpad

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 44 · function

```
FConcertScratchpadRef ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetScratchpad() const
```

AST · строки 44–44

```
44 Возвращает NotMocked<FConcertScratchpadRef>()
```

<a id="sym-145227"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetClientScratchpad

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 45 · function

```
FConcertScratchpadPtr ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetClientScratchpad(const FGuid &) const
```

AST · строки 45–45

```
45 Возвращает NotMocked<FConcertScratchpadRef>()
```

<a id="sym-145228"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalRegisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 46 · function

```
FDelegateHandle ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalRegisterCustomEventHandler(const FName &,const TSharedRef<IConcertSessionCustomEventHandler> &)
```

AST · строки 46–46

```
46 Возвращает NotMocked<FDelegateHandle>()
```

<a id="sym-145229"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 47 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const FDelegateHandle EventHandle)
```

AST · строки 47–47

```
47 Возвращает NotMocked<void>()
```

<a id="sym-145230"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalUnregisterCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 48 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalUnregisterCustomEventHandler(const FName & EventMessageType,const void * EventHandler)
```

AST · строки 48–48

```
48 Возвращает NotMocked<void>()
```

<a id="sym-145231"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalClearCustomEventHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 49 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalClearCustomEventHandler(const FName & EventMessageType)
```

AST · строки 49–49

```
49 Возвращает NotMocked<void>()
```

<a id="sym-145232"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalSendCustomEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 50 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalSendCustomEvent(const UScriptStruct *,const void *,const TArray<FGuid> &,EConcertMessageFlags,TOptional<FConcertSequencedCustomEvent>={})
```

AST · строки 50–53

```
52 Возвращает NotMocked<void>()
```

<a id="sym-145233"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalRegisterCustomRequestHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 54 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalRegisterCustomRequestHandler(const FName &,const TSharedRef<IConcertSessionCustomRequestHandler> &)
```

AST · строки 54–54

```
54 Возвращает NotMocked<void>()
```

<a id="sym-145234"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalUnregisterCustomRequestHandler

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 55 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalUnregisterCustomRequestHandler(const FName &)
```

AST · строки 55–55

```
55 Возвращает NotMocked<void>()
```

<a id="sym-145235"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalSendCustomRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 56 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::InternalSendCustomRequest(const UScriptStruct *,const void *,const FGuid &,const TSharedRef<IConcertSessionCustomResponseHandler> &)
```

AST · строки 56–56

```
56 Вызывает NotMocked<void>()
```

<a id="sym-145236"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetConnectionStatus

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 60 · function

```
EConcertConnectionStatus ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetConnectionStatus() const
```

AST · строки 60–60

```
60 Возвращает NotMocked<EConcertConnectionStatus>(EConcertConnectionStatus::Connected)
```

<a id="sym-145237"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionClientEndpointId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 61 · function

```
FGuid ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionClientEndpointId() const
```

AST · строки 61–61

```
61 Возвращает LocalClientInfo.EndpointId
```

<a id="sym-145238"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionServerEndpointId

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 62 · function

```
FGuid ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSessionServerEndpointId() const
```

AST · строки 62–62

```
62 Возвращает NotMocked<FGuid>()
```

<a id="sym-145239"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetLocalClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 63 · function

```
const FConcertClientInfo & ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetLocalClientInfo() const
```

Границы Ctags · строки 63–63

```
63 Возвращает LocalClientInfo.EndpointData.ClientInfo
```

<a id="sym-145240"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::UpdateLocalClientInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 64 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::UpdateLocalClientInfo(const FConcertClientInfoUpdate &)
```

AST · строки 64–64

```
64 Возвращает NotMocked<void>()
```

<a id="sym-145241"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::Connect

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 65 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::Connect()
```

AST · строки 65–65

```
65 Возвращает NotMocked<void>()
```

<a id="sym-145242"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::Disconnect

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 66 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::Disconnect()
```

AST · строки 66–66

```
66 Возвращает NotMocked<void>()
```

<a id="sym-145243"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSendReceiveState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 68 · function

```
EConcertSendReceiveState ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSendReceiveState() const
```

AST · строки 68–71

```
70 Возвращает NotMocked<EConcertSendReceiveState>(EConcertSendReceiveState::Default)
```

<a id="sym-145244"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::SetSendReceiveState

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 73 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::SetSendReceiveState(EConcertSendReceiveState InSendReceiveState)
```

AST · строки 73–76

```
75 Возвращает NotMocked<void>()
```

<a id="sym-145245"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::OnTick

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 78 · function

```
FOnConcertClientSessionTick & ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::OnTick()
```

Границы Ctags · строки 78–78

```
78 Возвращает NotMocked<FOnConcertClientSessionTick&>(Tick)
```

<a id="sym-145246"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::OnConnectionChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 79 · function

```
FOnConcertClientSessionConnectionChanged & ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::OnConnectionChanged()
```

Границы Ctags · строки 79–79

```
79 Возвращает NotMocked<FOnConcertClientSessionConnectionChanged&>(ConnectionChanged)
```

<a id="sym-145247"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::OnSessionClientChanged

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 80 · function

```
FOnConcertClientSessionClientChanged & ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::OnSessionClientChanged()
```

Границы Ctags · строки 80–80

```
80 Возвращает NotMocked<FOnConcertClientSessionClientChanged&>(ClientChanged)
```

<a id="sym-145248"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::OnSessionRenamed

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 81 · function

```
FOnConcertSessionRenamed & ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::OnSessionRenamed()
```

Границы Ctags · строки 81–81

```
81 Возвращает NotMocked<FOnConcertSessionRenamed&>(SessionRenamed)
```

<a id="sym-145249"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::AddClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 84 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::AddClient(FConcertSessionClientInfo Client)
```

AST · строки 84–84

```
84 Вызывает OtherClientsInfo.Add(Client.ClientEndpointId, MoveTemp(Client))
```

<a id="sym-145250"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetClient

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 86 · function

```
bool ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetClient(const FGuid & InGuid,FConcertSessionClientInfo & OutInfo) const
```

AST · строки 86–94

```
88 Если (const FConcertSessionClientInfo* ClientInfo = OtherClientsInfo.Find(InGuid))
90   Записывает в OutInfo значение *ClientInfo
91   Возвращает true
93 Возвращает false
```

<a id="sym-145251"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSequencedEventManager

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 95 · function

```
FConcertSequencedCustomEventManager & ConcertLiveTransactionAuthorsTestUtils::FConcertClientSessionMock::GetSequencedEventManager()
```

Границы Ctags · строки 95–98

```
97 Возвращает NotMocked<FConcertSequencedCustomEventManager&>(CustomEventSequenceManager)
```

<a id="sym-145252"></a>

## ConcertLiveTransactionAuthorsTestUtils::AddTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 115 · function

```
void ConcertLiveTransactionAuthorsTestUtils::AddTransactionActivity(FConcertSyncClientLiveSession & InLiveSession,FConcertClientLiveTransactionAuthors & InLiveTransactionAuthors,const FName InPackageName,const FConcertSyncEndpointIdAndData & InSourceClient)
```

AST · строки 115–131

```
117 Вызывает InLiveSession.GetSessionDatabase().SetEndpoint(InSourceClient.EndpointId, InSourceClient.EndpointData)
119 Объявляет — FConcertSyncTransactionActivity TransactionActivity;
120 Записывает в TransactionActivity.EndpointId значение InSourceClient.EndpointId
121 Вызывает TransactionActivity.EventData.Transaction.ModifiedPackages.Add(InPackageName)
123 Объявляет — int64 ActivityId = 0;
124 Объявляет — int64 EventId = 0;
125 Если (InLiveSession.GetSessionDatabase().AddTransactionActivity(TransactionActivity, ActivityId, EventId))
128   Вызывает InLiveSession.GetSessionDatabase().GetTransactionActivity(ActivityId, TransactionActivity)
129   Вызывает InLiveTransactionAuthors.AddLiveTransactionActivity(TransactionActivity.EndpointId, TransactionActivity.EventData.Transaction.ModifiedPackages)
```

<a id="sym-145253"></a>

## ConcertLiveTransactionAuthorsTestUtils::FenceTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 133 · function

```
void ConcertLiveTransactionAuthorsTestUtils::FenceTransactions(FConcertSyncClientLiveSession & InLiveSession,FConcertClientLiveTransactionAuthors & InLiveTransactionAuthors,const FName InPackageName,const FConcertSyncEndpointIdAndData & InSourceClient,int64 * InTransactionIdOverride=nullptr)
```

AST · строки 133–157

```
135 Вызывает InLiveSession.GetSessionDatabase().SetEndpoint(InSourceClient.EndpointId, InSourceClient.EndpointData)
137 Объявляет — FConcertSyncActivity PackageActivityBasePart;
138 Объявляет — FConcertPackageInfo PackageInfo;
139 Объявляет — FConcertPackageDataStream PackageDataStream;
140 Записывает в PackageActivityBasePart.EndpointId значение InSourceClient.EndpointId
141 Записывает в PackageInfo.PackageName значение InPackageName
142 Записывает в PackageInfo.PackageUpdateType значение EConcertPackageUpdateType::Dummy
143 Если (InTransactionIdOverride)
145   Записывает в PackageInfo.TransactionEventIdAtSave значение *InTransactionIdOverride
147 Иначе
149   Вызывает InLiveSession.GetSessionDatabase().GetTransactionMaxEventId(PackageInfo.TransactionEventIdAtSave)
152 Объявляет — int64 ActivityId = 0;
153 Объявляет — int64 EventId = 0;
154 Вызывает InLiveSession.GetSessionDatabase().AddPackageActivity(PackageActivityBasePart, PackageInfo, PackageDataStream, ActivityId, EventId)
156 Вызывает InLiveTransactionAuthors.ResolveLiveTransactionAuthorsForPackage(PackageInfo.PackageName)
```

<a id="sym-145254"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertLiveTransactionAuthorsSingleClient::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 162 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConcertLiveTransactionAuthorsSingleClient,"VirtualProduction.Concert.LiveTransactionAuthors.SingleClient",ConcertClientLiveTransactionAuthorsTestFlags)bool ConcertLiveTransactionAuthorsTestUtils::FConcertLiveTransactionAuthorsSingleClient::RunTest(const FString & Parameters)
```

AST · строки 162–196

```
164 Объявляет — FConcertSyncEndpointIdAndData ThisClient;
165 Записывает в ThisClient.EndpointId значение FGuid::NewGuid()
166 Вызывает ThisClient.EndpointData.ClientInfo.Initialize()
168 Объявляет — TSharedRef<IConcertClientSession> Session = MakeShared<FConcertClientSessionMock>(ThisClient);
169 Объявляет — TSharedRef<FConcertSyncClientLiveSession> LiveSession = MakeShared<FConcertSyncClientLiveSession>(Session, EConcertSyncSessionFlags::None);
170 Объявляет — FConcertClientLiveTransactionAuthors LiveTransactionAuthors(LiveSession);
173 Объявляет — FName PackageName(TEXT("MyLevel"));
174 Вызывает TestTrueExpr(!LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
177 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, ThisClient)
178 Вызывает TestTrueExpr(!LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
181 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, FName(TEXT("OtherPackage")), ThisClient)
182 Вызывает TestTrueExpr(!LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
185 Вызывает FenceTransactions(*LiveSession, LiveTransactionAuthors, PackageName, ThisClient)
187 Объявляет — int32 OtherClientCount = 0;
188 Объявляет — TArray<FConcertClientInfo> OtherClients;
189 Вызывает TestTrueExpr(!LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName, &OtherClientCount, &OtherClients, 10))
190 Вызывает TestTrueExpr(OtherClientCount == 0)
191 Вызывает TestTrueExpr(OtherClients.Num() == 0)
193 Вызывает IFileManager::Get().DeleteDirectory(*Session->GetSessionWorkingDirectory(), false, true)
195 Возвращает true
```

<a id="sym-145255"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertLiveTransactionAuthorsManyClients::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 201 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConcertLiveTransactionAuthorsManyClients,"VirtualProduction.Concert.LiveTransactionAuthors.ManyClients",ConcertClientLiveTransactionAuthorsTestFlags)bool ConcertLiveTransactionAuthorsTestUtils::FConcertLiveTransactionAuthorsManyClients::RunTest(const FString & Parameters)
```

AST · строки 201–310

```
204 Объявляет — FConcertSyncEndpointIdAndData ThisClient;
205 Записывает в ThisClient.EndpointId значение FGuid::NewGuid()
206 Вызывает ThisClient.EndpointData.ClientInfo.Initialize()
209 Объявляет — FConcertSyncEndpointIdAndData OtherClient1;
210 Записывает в OtherClient1.EndpointId значение FGuid::NewGuid()
211 Вызывает OtherClient1.EndpointData.ClientInfo.Initialize()
212 Обновляет OtherClient1.EndpointData.ClientInfo.InstanceInfo.InstanceId.A операцией += с 1
214 Объявляет — FConcertSyncEndpointIdAndData OtherClient2;
215 Записывает в OtherClient2.EndpointId значение FGuid::NewGuid()
216 Вызывает OtherClient2.EndpointData.ClientInfo.Initialize()
217 Обновляет OtherClient2.EndpointData.ClientInfo.InstanceInfo.InstanceId.B операцией += с 1
220 Вызывает TestTrueExpr(ThisClient.EndpointData.ClientInfo.InstanceInfo.InstanceId != OtherClient1.EndpointData.ClientInfo.InstanceInfo.InstanceId)
221 Вызывает TestTrueExpr(ThisClient.EndpointData.ClientInfo.InstanceInfo.InstanceId != OtherClient2.EndpointData.ClientInfo.InstanceInfo.InstanceId)
222 Вызывает TestTrueExpr(OtherClient1.EndpointData.ClientInfo.InstanceInfo.InstanceId != OtherClient2.EndpointData.ClientInfo.InstanceInfo.InstanceId)
225 Объявляет — TSharedRef<FConcertClientSessionMock> Session = MakeShared<FConcertClientSessionMock>(ThisClient);
226 Объявляет — TSharedRef<FConcertSyncClientLiveSession> LiveSession = MakeShared<FConcertSyncClientLiveSession>(Session, EConcertSyncSessionFlags::None);
229 Вызывает Session->AddClient(FConcertSessionClientInfo{ OtherClient1.EndpointId, OtherClient1.EndpointData.ClientInfo })
230 Вызывает Session->AddClient(FConcertSessionClientInfo{ OtherClient2.EndpointId, OtherClient2.EndpointData.ClientInfo })
233 Объявляет — FConcertClientLiveTransactionAuthors LiveTransactionAuthors(LiveSession);
236 Объявляет — FName PackageName(TEXT("MyLevel"));
237 Объявляет — FName OtherPackageName(TEXT("OtherLevel"));
240 Вызывает TestTrueExpr(!LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
242 Объявляет — int32 OtherClientCount = 0;
243 Объявляет — TArray<FConcertClientInfo> OtherClients;
246 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, OtherClient1)
247 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
248 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName, &OtherClientCount, &OtherClients, 10))
249 Вызывает TestTrueExpr(OtherClientCount == 1)
250 Вызывает TestTrueExpr(OtherClients[0].InstanceInfo.InstanceId == OtherClient1.EndpointData.ClientInfo.InstanceInfo.InstanceId)
251 Вызывает OtherClients.Empty()
254 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, OtherClient2)
255 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
256 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName, &OtherClientCount, &OtherClients, 10))
257 Вызывает TestTrueExpr(OtherClientCount == 2)
258 Вызывает TestTrueExpr(OtherClients[0].InstanceInfo.InstanceId == OtherClient1.EndpointData.ClientInfo.InstanceInfo.InstanceId || OtherClients[0].InstanceInfo.InstanceId == OtherClient1.EndpointData.ClientInfo.InstanceInfo.InstanceId)
259 Вызывает TestTrueExpr(OtherClients[1].InstanceInfo.InstanceId == OtherClient2.EndpointData.ClientInfo.InstanceInfo.InstanceId || OtherClients[1].InstanceInfo.InstanceId == OtherClient2.EndpointData.ClientInfo.InstanceInfo.InstanceId)
260 Вызывает TestTrueExpr(OtherClients[0].InstanceInfo.InstanceId != OtherClients[1].InstanceInfo.InstanceId)
261 Вызывает OtherClients.Empty()
264 Вызывает LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName, &OtherClientCount, &OtherClients, 1)
265 Вызывает TestTrueExpr(OtherClients.Num() == 1)
266 Вызывает OtherClients.Empty()
269 Вызывает FenceTransactions(*LiveSession, LiveTransactionAuthors, PackageName, ThisClient)
270 Вызывает TestTrueExpr(!LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
273 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, OtherPackageName, ThisClient)
274 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, OtherPackageName, OtherClient2)
277 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, OtherClient1)
278 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, OtherClient1)
279 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, OtherClient1)
280 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName, &OtherClientCount))
281 Вызывает TestTrueExpr(OtherClientCount == 1)
283 Объявляет — int64 TransactionEventIdAtClient1Save = 0;
284 Вызывает LiveSession->GetSessionDatabase().GetTransactionMaxEventId(TransactionEventIdAtClient1Save)
287 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, OtherClient2)
288 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, OtherClient2)
289 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName, &OtherClientCount))
290 Вызывает TestTrueExpr(OtherClientCount == 2)
293 Вызывает FenceTransactions(*LiveSession, LiveTransactionAuthors, PackageName, ThisClient, &TransactionEventIdAtClient1Save)
294 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName, &OtherClientCount, &OtherClients, 1))
295 Вызывает TestTrueExpr(OtherClientCount == 1)
296 Вызывает TestTrueExpr(OtherClients[0].InstanceInfo.InstanceId == OtherClient2.EndpointData.ClientInfo.InstanceInfo.InstanceId)
299 Вызывает FenceTransactions(*LiveSession, LiveTransactionAuthors, PackageName, ThisClient)
300 Вызывает TestTrueExpr(!LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName, &OtherClientCount))
301 Вызывает TestTrueExpr(OtherClientCount == 0)
304 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(OtherPackageName, &OtherClientCount))
305 Вызывает TestTrueExpr(OtherClientCount == 1)
307 Вызывает IFileManager::Get().DeleteDirectory(*Session->GetSessionWorkingDirectory(), false, true)
309 Возвращает true
```

<a id="sym-145256"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertLiveTransactionAuthorsDisconnectedClient::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 315 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConcertLiveTransactionAuthorsDisconnectedClient,"VirtualProduction.Concert.LiveTransactionAuthors.DisconnectedClient",ConcertClientLiveTransactionAuthorsTestFlags)bool ConcertLiveTransactionAuthorsTestUtils::FConcertLiveTransactionAuthorsDisconnectedClient::RunTest(const FString & Parameters)
```

AST · строки 315–365

```
318 Объявляет — FConcertSyncEndpointIdAndData CurrentInstanceOfJoeSmith;
319 Записывает в CurrentInstanceOfJoeSmith.EndpointId значение FGuid::NewGuid()
320 Вызывает CurrentInstanceOfJoeSmith.EndpointData.ClientInfo.Initialize()
325 Объявляет — FConcertSyncEndpointIdAndData PreviousInstanceOfJoeSmith;
326 Записывает в PreviousInstanceOfJoeSmith.EndpointId значение FGuid::NewGuid()
327 Вызывает PreviousInstanceOfJoeSmith.EndpointData.ClientInfo.Initialize()
328 Обновляет PreviousInstanceOfJoeSmith.EndpointData.ClientInfo.InstanceInfo.InstanceId.A операцией += с 1
331 Объявляет — FConcertSyncEndpointIdAndData DisconnectedInstanceOfJaneDoe;
332 Записывает в DisconnectedInstanceOfJaneDoe.EndpointId значение FGuid::NewGuid()
333 Вызывает DisconnectedInstanceOfJaneDoe.EndpointData.ClientInfo.Initialize()
334 Обновляет DisconnectedInstanceOfJaneDoe.EndpointData.ClientInfo.InstanceInfo.InstanceId.B операцией += с 1
335 Записывает в DisconnectedInstanceOfJaneDoe.EndpointData.ClientInfo.DeviceName значение TEXT("ThisIsJaneDoeComputer")
336 Записывает в DisconnectedInstanceOfJaneDoe.EndpointData.ClientInfo.UserName значение TEXT("jane.doe")
337 Записывает в DisconnectedInstanceOfJaneDoe.EndpointData.ClientInfo.DisplayName значение TEXT("Jane Doe")
340 Объявляет — TSharedRef<FConcertClientSessionMock> Session = MakeShared<FConcertClientSessionMock>(CurrentInstanceOfJoeSmith);
341 Объявляет — TSharedRef<FConcertSyncClientLiveSession> LiveSession = MakeShared<FConcertSyncClientLiveSession>(Session, EConcertSyncSessionFlags::None);
342 Объявляет — FConcertClientLiveTransactionAuthors LiveTransactionAuthors(LiveSession);
345 Объявляет — FName PackageName(TEXT("MyLevel"));
350 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, PreviousInstanceOfJoeSmith)
351 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, PreviousInstanceOfJoeSmith)
356 Вызывает TestTrueExpr(!LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
359 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, DisconnectedInstanceOfJaneDoe)
360 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
362 Вызывает IFileManager::Get().DeleteDirectory(*Session->GetSessionWorkingDirectory(), false, true)
364 Возвращает true
```

<a id="sym-145257"></a>

## ConcertLiveTransactionAuthorsTestUtils::FConcertLiveTransactionAuthorsClientUsingTwoEditors::RunTest

Plugins/Developer/Concert/ConcertSync/ConcertSyncClient/Source/ConcertSyncClient/Test/ConcertClientLiveTransactionAuthorsTests.cpp, строка 370 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConcertLiveTransactionAuthorsClientUsingTwoEditors,"VirtualProduction.Concert.LiveTransactionAuthors.SamePersonUsingTwoEditorsConcurrently",ConcertClientLiveTransactionAuthorsTestFlags)bool ConcertLiveTransactionAuthorsTestUtils::FConcertLiveTransactionAuthorsClientUsingTwoEditors::RunTest(const FString & Parameters)
```

AST · строки 370–406

```
373 Объявляет — FConcertSyncEndpointIdAndData ThisJoeSmithInstance;
374 Записывает в ThisJoeSmithInstance.EndpointId значение FGuid::NewGuid()
375 Вызывает ThisJoeSmithInstance.EndpointData.ClientInfo.Initialize()
379 Объявляет — FConcertSyncEndpointIdAndData AnotherInstanceOfJoeSmith;
380 Записывает в AnotherInstanceOfJoeSmith.EndpointId значение FGuid::NewGuid()
381 Вызывает AnotherInstanceOfJoeSmith.EndpointData.ClientInfo.Initialize()
382 Обновляет AnotherInstanceOfJoeSmith.EndpointData.ClientInfo.InstanceInfo.InstanceId.A операцией += с 1
385 Объявляет — TSharedRef<FConcertClientSessionMock> Session = MakeShared<FConcertClientSessionMock>(ThisJoeSmithInstance);
386 Объявляет — TSharedRef<FConcertSyncClientLiveSession> LiveSession = MakeShared<FConcertSyncClientLiveSession>(Session, EConcertSyncSessionFlags::None);
387 Объявляет — FConcertClientLiveTransactionAuthors LiveTransactionAuthors(LiveSession);
390 Вызывает Session->AddClient(FConcertSessionClientInfo{ AnotherInstanceOfJoeSmith.EndpointId, AnotherInstanceOfJoeSmith.EndpointData.ClientInfo })
393 Объявляет — FName PackageName(TEXT("MyLevel"));
396 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, ThisJoeSmithInstance)
397 Вызывает TestTrueExpr(!LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
400 Вызывает AddTransactionActivity(*LiveSession, LiveTransactionAuthors, PackageName, AnotherInstanceOfJoeSmith)
401 Вызывает TestTrueExpr(LiveTransactionAuthors.IsPackageAuthoredByOtherClients(PackageName))
403 Вызывает IFileManager::Get().DeleteDirectory(*Session->GetSessionWorkingDirectory(), false, true)
405 Возвращает true
```

<a id="sym-145258"></a>

## FConcertCloudFileSharingService::FConcertCloudFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 15 · function

```
FConcertCloudFileSharingService::FConcertCloudFileSharingService(const FString & Role)
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-145259"></a>

## FConcertCloudFileSharingService::~FConcertCloudFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 19 · function

```
FConcertCloudFileSharingService::~FConcertCloudFileSharingService()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-145260"></a>

## FConcertCloudFileSharingService::Clone

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 23 · function

```
IConcertFileSharingService * FConcertCloudFileSharingService::Clone() const
```

AST · строки 23–26

```
25 Возвращает new FConcertCloudFileSharingService(*this)
```

<a id="sym-145261"></a>

## FConcertCloudFileSharingService::IsEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 28 · function

```
bool FConcertCloudFileSharingService::IsEnabled() const
```

AST · строки 28–31

```
30 Возвращает bEnabled && PathIsValid()
```

<a id="sym-145262"></a>

## FConcertCloudFileSharingService::SetEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 33 · function

```
void FConcertCloudFileSharingService::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в bEnabled значение bInEnabled
```

<a id="sym-145263"></a>

## FConcertCloudFileSharingService::PathIsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 38 · function

```
bool FConcertCloudFileSharingService::PathIsValid() const
```

AST · строки 38–42

```
40 Объявляет — FFileStatData StatData = IPlatformFile::GetPlatformPhysical().GetStatData(*SharedRootPathname);
41 Возвращает !StatData.bIsReadOnly && StatData.bIsValid && StatData.bIsDirectory
```

<a id="sym-145264"></a>

## FConcertCloudFileSharingService::SetPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 44 · function

```
void FConcertCloudFileSharingService::SetPath(const FString & InPath)
```

AST · строки 44–63

```
46 Объявляет — FString Path = FPaths::ConvertRelativePathToFull(InPath);
47 Объявляет — FFileStatData StatData = IPlatformFile::GetPlatformPhysical().GetStatData(*Path);
48 Если (!StatData.bIsReadOnly)
50   Если (!IFileManager::Get().DirectoryExists(*Path))
52     Вызывает IPlatformFile::GetPlatformPhysical().CreateDirectoryTree(*Path)
57 Записывает в SharedRootPathname значение Path
59 Если (!PathIsValid())
61   Вызывает UE_LOGF(LogConcert, Display, "ConcertCloudFileSharingService - Unable to set path to %ls. File sharing will be disabled.", *Path)
```

<a id="sym-145265"></a>

## FConcertCloudFileSharingService::GetPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 65 · function

```
FString FConcertCloudFileSharingService::GetPath() const
```

AST · строки 65–68

```
67 Возвращает SharedRootPathname
```

<a id="sym-145266"></a>

## FConcertCloudFileSharingService::Delete

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 70 · function

```
void FConcertCloudFileSharingService::Delete(const FString & InFileOrDirectory)
```

AST · строки 70–87

```
72 Объявляет — FString FileOrDirectory = FPaths::ConvertRelativePathToFull(InFileOrDirectory);
73 Если (!(FPaths::IsUnderDirectory(FileOrDirectory, SharedRootPathname) || FPaths::IsSamePath(FileOrDirectory, SharedRootPathname)))
75   Завершает вызов без значения
78 Объявляет — FFileStatData StatData = IPlatformFile::GetPlatformPhysical().GetStatData(*FileOrDirectory);
79 Если (StatData.bIsValid && StatData.bIsDirectory)
81   Вызывает IPlatformFile::GetPlatformPhysical().DeleteDirectoryRecursively(*FileOrDirectory)
83 Иначе
83   Если (StatData.bIsValid)
85     Вызывает IFileManager::Get().Delete(*FileOrDirectory)
```

<a id="sym-145267"></a>

## FConcertCloudFileSharingService::Publish

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 89 · function

```
bool FConcertCloudFileSharingService::Publish(const FString & Pathname,FString & OutFileId)
```

AST · строки 89–132

```
92 Если (!IsEnabled())
94   Вызывает UE_LOGF(LogConcert, Error, "ConcertCloudFileSharingService - Publishing %ls is not allowed because sharing.", *Pathname)
95   Возвращает false
98 Объявляет — FString PackageName;
99 Если (FPackageName::TryConvertFilenameToLongPackageName(Pathname, PackageName))
101   Объявляет — FString Path = FPackageName::GetLongPackagePath(PackageName);
102   Объявляет — FString OutPath = SharedRootPathname / Path;
103   Если (!IFileManager::Get().DirectoryExists(*OutPath))
105     Вызывает IPlatformFile::GetPlatformPhysical().CreateDirectoryTree(*OutPath)
108   Объявляет — const bool bIncludeDot = true;
109   Объявляет — FString Extension = FPaths::GetExtension( Pathname, true );
113   Объявляет — FString PathNoExt = SharedRootPathname / PackageName;
114   Объявляет — FString CandidatePath = PathNoExt + Extension;
115   Объявляет — int32 VersionIdx = 2;
116   Цикл с условием — while (IFileManager::Get().FileExists(*CandidatePath))
118     Записывает в CandidatePath значение PathNoExt + TEXT("_v") + FString::FromInt(VersionIdx) + Extension
119     Операция — VersionIdx++
122   Записывает в OutFileId значение CandidatePath
124 Иначе
126   Записывает в OutFileId значение SharedRootPathname / FGuid::NewGuid().ToString()
130 Вызывает UE_LOGF(LogConcert, Display, "ConcertCloudFileSharingService - Publishing %ls to %ls.", *Pathname, *OutFileId)
131 Возвращает IFileManager::Get().Copy(*OutFileId, *Pathname) == COPY_OK
```

<a id="sym-145268"></a>

## FConcertCloudFileSharingService::Publish

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 134 · function

```
bool FConcertCloudFileSharingService::Publish(FArchive & SrcAr,int64 Size,FString & OutFileId)
```

AST · строки 134–154

```
137 Если (!IsEnabled())
139   Вызывает UE_LOGF(LogConcert, Error, "ConcertCloudFileSharingService - Publishing archive is not allowed because sharing is not enabled.")
140   Возвращает false
144 Объявляет — FString SharedFilePathname = SharedRootPathname / FGuid::NewGuid().ToString();
145 Объявляет — TUniquePtr<FArchive> SharedFileWriter(IFileManager::Get().CreateFileWriter(*SharedFilePathname, FILEWRITE_AllowRead));
146 Если (SharedFileWriter)
148   Вызывает ConcertUtil::Copy(*SharedFileWriter, SrcAr, Size)
149   Записывает в OutFileId значение FPaths::ConvertRelativePathToFull(SharedFilePathname)
150   Вызывает UE_LOGF(LogConcert, Display, "ConcertCloudFileSharingService - Publishing Archive to %ls.", *OutFileId)
151   Возвращает true
153 Возвращает false
```

<a id="sym-145269"></a>

## FConcertCloudFileSharingService::CreateReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 156 · function

```
TSharedPtr<FArchive> FConcertCloudFileSharingService::CreateReader(const FString & InFileId)
```

AST · строки 156–166

```
158 Объявляет — FString FullInFileId = FPaths::ConvertRelativePathToFull(InFileId);
159 Если (FPaths::IsUnderDirectory(FullInFileId, SharedRootPathname) && IFileManager::Get().FileExists(*FullInFileId))
161   Вызывает UE_LOGF(LogConcert, Verbose, "ConcertCloudFileSharingService - Creating reader for %ls.", *FullInFileId)
162   Возвращает MakeShareable(IFileManager::Get().CreateFileReader(*FullInFileId))
165 Возвращает nullptr
```

<a id="sym-145270"></a>

## FConcertCloudFileSharingService::CreateWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertCloudFileSharingService.cpp, строка 168 · function

```
TSharedPtr<FArchive> FConcertCloudFileSharingService::CreateWriter(FString & OutFileId)
```

AST · строки 168–178

```
171 Если (PathIsValid())
173   Записывает в OutFileId значение SharedRootPathname / FGuid::NewGuid().ToString()
174   Возвращает MakeShareable(IFileManager::Get().CreateFileWriter(*OutFileId, FILEWRITE_AllowRead))
177 Возвращает nullptr
```

<a id="sym-145271"></a>

## FConcertDataStore::FetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertDataStore.cpp, строка 6 · function

```
FConcertDataStoreResult FConcertDataStore::FetchOrAdd(const FName & Key,const FName & TypeName,const FConcertSessionSerializedPayload & SerializedValue)
```

AST · строки 6–28

```
8 Вызывает SCOPED_CONCERT_TRACE(FConcertDataStore_FetchOrAdd)
9 Вызывает check(!Key.IsNone() && !TypeName.IsNone())
10 Вызывает check(SerializedValue.PayloadSize > 0)
12 Если (FConcertDataStoreValueRef* StoredValue = KeyValueMap.Find(Key))
14   Если (TypeName == (*StoredValue)->TypeName)
16     Возвращает FConcertDataStoreResult(EConcertDataStoreResultCode::Fetched, FConcertDataStoreValueConstPtr(*StoredValue))
18   Иначе
20     Возвращает FConcertDataStoreResult(EConcertDataStoreResultCode::TypeMismatch)
23 Иначе
25   Объявляет — uint32 Version = 1;
26   Возвращает InternalAdd(Key, TypeName, SerializedValue, Version)
```

<a id="sym-145272"></a>

## FConcertDataStore::Store

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertDataStore.cpp, строка 30 · function

```
FConcertDataStoreResult FConcertDataStore::Store(const FName & Key,const FName & TypeName,const FConcertSessionSerializedPayload & SerializedValue,const TOptional<uint32> & Version)
```

AST · строки 30–63

```
32 Вызывает SCOPED_CONCERT_TRACE(FConcertDataStore_Store)
33 Вызывает check(!Key.IsNone() && !TypeName.IsNone())
34 Вызывает check(SerializedValue.PayloadSize > 0)
36 Если (FConcertDataStoreValueRef* StoredValue = KeyValueMap.Find(Key))
38   Если (TypeName == (*StoredValue)->TypeName)
42     Если (UpdatePolicy == EUpdatePolicy::Overwrite || (*StoredValue).IsUnique())
44       Записывает в (*StoredValue)->Version значение (Version.IsSet() ? Version.GetValue() : (*StoredValue)->Version + 1)
45       Записывает в (*StoredValue)->SerializedValue значение SerializedValue
47     Иначе
49       Записывает в *StoredValue значение MakeShared<FConcertDataStore_StoreValue, ESPMode::ThreadSafe>(FConcertDataStore_StoreValue{TypeName, Version.IsSet() ? Version.GetValue() : (*StoredValue)->Version + 1, SerializedValue})
52     Возвращает FConcertDataStoreResult(EConcertDataStoreResultCode::Exchanged, FConcertDataStoreValueConstPtr(*StoredValue))
54   Иначе
56     Возвращает FConcertDataStoreResult(EConcertDataStoreResultCode::TypeMismatch)
59 Иначе
61   Возвращает InternalAdd(Key, TypeName, SerializedValue, Version.IsSet() ? Version.GetValue() : 1)
```

<a id="sym-145273"></a>

## FConcertDataStore::Fetch

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertDataStore.cpp, строка 65 · function

```
FConcertDataStoreResult FConcertDataStore::Fetch(const FName & Key,const FName & TypeName) const
```

AST · строки 65–83

```
67 Вызывает SCOPED_CONCERT_TRACE(FConcertDataStore_Fetch)
68 Вызывает check(!Key.IsNone() && !TypeName.IsNone())
70 Если (const FConcertDataStoreValueRef* StoredValue = KeyValueMap.Find(Key))
72   Если (TypeName == (*StoredValue)->TypeName)
74     Возвращает FConcertDataStoreResult(EConcertDataStoreResultCode::Fetched, FConcertDataStoreValueConstPtr(*StoredValue))
76   Иначе
78     Возвращает FConcertDataStoreResult(EConcertDataStoreResultCode::TypeMismatch)
82 Возвращает FConcertDataStoreResult(EConcertDataStoreResultCode::NotFound)
```

<a id="sym-145274"></a>

## FConcertDataStore::InternalAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertDataStore.cpp, строка 85 · function

```
FConcertDataStoreResult FConcertDataStore::InternalAdd(const FName & Key,const FName & TypeName,const FConcertSessionSerializedPayload & Value,uint32 Version)
```

AST · строки 85–89

```
87 Вызывает check(KeyValueMap.Find(Key) == nullptr)
88 Возвращает FConcertDataStoreResult(EConcertDataStoreResultCode::Added, FConcertDataStoreValueConstPtr(KeyValueMap.Add(Key, MakeShared<FConcertDataStore_StoreValue, ESPMode::ThreadSafe>(FConcertDataStore_StoreValue{TypeName, Version, Value}))))
```

<a id="sym-145275"></a>

## FConcertDataStore::GetVersion

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertDataStore.cpp, строка 91 · function

```
TOptional<uint32> FConcertDataStore::GetVersion(const FName & Key) const
```

AST · строки 91–100

```
93 Объявляет — TOptional<uint32> Version;
95 Если (const FConcertDataStoreValueRef* Value = KeyValueMap.Find(Key))
97   Вызывает Version.Emplace((*Value)->Version)
99 Возвращает Version
```

<a id="sym-145276"></a>

## FConcertDataStore::Visit

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertDataStore.cpp, строка 102 · function

```
void FConcertDataStore::Visit(const TFunctionRef<void (const FName &,const FConcertDataStore_StoreValue &)> & Visitor) const
```

AST · строки 102–108

```
104 Перебор — for (const auto& Element : KeyValueMap)
106   Вызывает Visitor(Element.Key, *Element.Value)
```

<a id="sym-145277"></a>

## ConcertFileCacheUtil::GetInternalFilename

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 10 · function

```
FString ConcertFileCacheUtil::GetInternalFilename(const FString & InFilename)
```

Возвращает результат FPaths::ConvertRelativePathToFull с аргументами InFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FPaths::ConvertRelativePathToFull(InFilename)
```

<a id="sym-145278"></a>

## ConcertFileCacheUtil::GetInternalTimestamp

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 15 · function

```
FDateTime ConcertFileCacheUtil::GetInternalTimestamp(const FString & InFilename)
```

AST · строки 15–18

```
17 Возвращает IFileManager::Get().GetTimeStamp(*InFilename)
```

<a id="sym-145279"></a>

## ConcertFileCacheUtil::IsCachedFileValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 20 · function

```
bool ConcertFileCacheUtil::IsCachedFileValid(const FString & InFilename,const FDateTime & InCachedTimestamp)
```

AST · строки 20–23

```
22 Возвращает GetInternalTimestamp(InFilename) == InCachedTimestamp
```

<a id="sym-145280"></a>

## FConcertFileCache::FConcertFileCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 27 · function

```
FConcertFileCache::FConcertFileCache(const int32 InMinimumNumberOfFilesToCache,const uint64 InMaximumNumberOfBytesToCache)
```

AST · строки 27–34

```
28 Инициализирует — : MinimumNumberOfFilesToCache(InMinimumNumberOfFilesToCache) , MaximumNumberOfBytesToCache(InMaximumNumberOfBytesToCache) , TotalCachedFileDataBytes(0) , InternalCache(1000)
33 Вызывает check(MinimumNumberOfFilesToCache >= 0)
```

<a id="sym-145281"></a>

## FConcertFileCache::~FConcertFileCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 36 · function

```
FConcertFileCache::~FConcertFileCache()
```

AST · строки 36–40

```
38 Вызывает InternalCache.Empty()
39 Вызывает checkf(TotalCachedFileDataBytes == 0, TEXT("File Cache leaked %lld bytes during tracking!"), TotalCachedFileDataBytes)
```

<a id="sym-145282"></a>

## FConcertFileCache::CacheFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 42 · function

```
bool FConcertFileCache::CacheFile(const FString & InFilename)
```

AST · строки 42–65

```
44 Объявляет — const FString InternalFilename = ConcertFileCacheUtil::GetInternalFilename(InFilename);
46 Объявляет — TArray<uint8> FileData;
47 Если (FFileHelper::LoadFileToArray(FileData, *InternalFilename))
49   Объявляет — TSharedPtr<FInternalCacheEntry> InternalCacheEntry = InternalCache.FindAndTouchRef(InternalFilename);
50   Если (InternalCacheEntry.IsValid())
52     Вызывает InternalCacheEntry->SetFile(MoveTemp(FileData), ConcertFileCacheUtil::GetInternalTimestamp(InternalFilename))
54   Иначе
56     Вызывает InternalCache.Add(InternalFilename, MakeShared<FInternalCacheEntry>(MoveTemp(FileData), ConcertFileCacheUtil::GetInternalTimestamp(InternalFilename), TotalCachedFileDataBytes))
59   Вызывает TrimCache()
60   Возвращает true
63 Вызывает InternalCache.Remove(InternalFilename)
64 Возвращает false
```

<a id="sym-145283"></a>

## FConcertFileCache::SaveAndCacheFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 67 · function

```
bool FConcertFileCache::SaveAndCacheFile(const FString & InFilename,TArray<uint8> && InFileData)
```

AST · строки 67–89

```
69 Объявляет — const FString InternalFilename = ConcertFileCacheUtil::GetInternalFilename(InFilename);
71 Если (FFileHelper::SaveArrayToFile(InFileData, *InternalFilename))
73   Объявляет — TSharedPtr<FInternalCacheEntry> InternalCacheEntry = InternalCache.FindAndTouchRef(InternalFilename);
74   Если (InternalCacheEntry.IsValid())
76     Вызывает InternalCacheEntry->SetFile(MoveTemp(InFileData), ConcertFileCacheUtil::GetInternalTimestamp(InternalFilename))
78   Иначе
80     Вызывает InternalCache.Add(InternalFilename, MakeShared<FInternalCacheEntry>(MoveTemp(InFileData), ConcertFileCacheUtil::GetInternalTimestamp(InternalFilename), TotalCachedFileDataBytes))
83   Вызывает TrimCache()
84   Возвращает true
87 Вызывает InternalCache.Remove(InternalFilename)
88 Возвращает false
```

<a id="sym-145284"></a>

## FConcertFileCache::UncacheFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 91 · function

```
void FConcertFileCache::UncacheFile(const FString & InFilename)
```

AST · строки 91–95

```
93 Объявляет — const FString InternalFilename = ConcertFileCacheUtil::GetInternalFilename(InFilename);
94 Вызывает InternalCache.Remove(InternalFilename)
```

<a id="sym-145285"></a>

## FConcertFileCache::FindOrCacheFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 97 · function

```
bool FConcertFileCache::FindOrCacheFile(const FString & InFilename,TArray<uint8> & OutFileData)
```

AST · строки 97–126

```
99 Объявляет — const FString InternalFilename = ConcertFileCacheUtil::GetInternalFilename(InFilename);
100 Вызывает OutFileData.Reset()
102 Объявляет — TSharedPtr<FInternalCacheEntry> InternalCacheEntry = InternalCache.FindAndTouchRef(InternalFilename);
103 Если (InternalCacheEntry.IsValid() && ConcertFileCacheUtil::IsCachedFileValid(InternalFilename, InternalCacheEntry->GetFileTimestamp()))
105   Записывает в OutFileData значение InternalCacheEntry->GetFileData()
106   Возвращает true
109 Если (FFileHelper::LoadFileToArray(OutFileData, *InternalFilename))
111   Если (InternalCacheEntry.IsValid())
113     Вызывает InternalCacheEntry->SetFile(CopyTemp(OutFileData), ConcertFileCacheUtil::GetInternalTimestamp(InternalFilename))
115   Иначе
117     Вызывает InternalCache.Add(InternalFilename, MakeShared<FInternalCacheEntry>(CopyTemp(OutFileData), ConcertFileCacheUtil::GetInternalTimestamp(InternalFilename), TotalCachedFileDataBytes))
120   Вызывает TrimCache()
121   Возвращает true
124 Вызывает InternalCache.Remove(InternalFilename)
125 Возвращает false
```

<a id="sym-145286"></a>

## FConcertFileCache::FindFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 128 · function

```
bool FConcertFileCache::FindFile(const FString & InFilename,TArray<uint8> & OutFileData) const
```

AST · строки 128–141

```
130 Объявляет — const FString InternalFilename = ConcertFileCacheUtil::GetInternalFilename(InFilename);
131 Вызывает OutFileData.Reset()
133 Объявляет — TSharedPtr<FInternalCacheEntry> InternalCacheEntry = InternalCache.FindRef(InternalFilename);
134 Если (InternalCacheEntry.IsValid() && ConcertFileCacheUtil::IsCachedFileValid(InternalFilename, InternalCacheEntry->GetFileTimestamp()))
136   Записывает в OutFileData значение InternalCacheEntry->GetFileData()
137   Возвращает true
140 Возвращает false
```

<a id="sym-145287"></a>

## FConcertFileCache::HasCachedFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 143 · function

```
bool FConcertFileCache::HasCachedFile(const FString & InFilename) const
```

AST · строки 143–148

```
145 Объявляет — const FString InternalFilename = ConcertFileCacheUtil::GetInternalFilename(InFilename);
146 Объявляет — TSharedPtr<FInternalCacheEntry> InternalCacheEntry = InternalCache.FindRef(InternalFilename);
147 Возвращает InternalCacheEntry.IsValid() && ConcertFileCacheUtil::IsCachedFileValid(InternalFilename, InternalCacheEntry->GetFileTimestamp())
```

<a id="sym-145288"></a>

## FConcertFileCache::TrimCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertFileCache.cpp, строка 150 · function

```
void FConcertFileCache::TrimCache()
```

AST · строки 150–159

```
152 Цикл с условием — while (TotalCachedFileDataBytes > MaximumNumberOfBytesToCache && InternalCache.Num() > MinimumNumberOfFilesToCache)
154   Если (!InternalCache.RemoveLeastRecent())
156     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-145289"></a>

## FConcertLocalFileSharingService::FConcertLocalFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 13 · function

```
FConcertLocalFileSharingService::FConcertLocalFileSharingService(const FString & Role)
```

AST · строки 13–25

```
14 Инициализирует — : SharedRootPathname(FPaths::EngineIntermediateDir() / Role / TEXT("TempFileShare")) // The EngineIntermediateDir is expected to be know of both the client and the server. , SystemMutexName(TEXT("ConcertFileSharingMutex_777221B1ZZ")) // Arbitrary name, but unique enough to avoid collision with other global mutexes from other apps. , ActiveServicesRepositoryPathname(SharedRootPathname / TEXT("ActiveProcesses.json"))
18 Объявляет — FSystemWideCriticalSection ScopedSysWideMutex(SystemMutexName);
20 Объявляет — TArray<uint32> ActivesPids;
21 Вызывает LoadActiveServices(ActivesPids)
22 Вызывает RemoveDeadProcessesAndFiles(ActivesPids)
23 Вызывает ActivesPids.Add(FPlatformProcess::GetCurrentProcessId())
24 Вызывает SaveActiveServices(ActivesPids)
```

<a id="sym-145290"></a>

## FConcertLocalFileSharingService::~FConcertLocalFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 27 · function

```
FConcertLocalFileSharingService::~FConcertLocalFileSharingService()
```

AST · строки 27–36

```
29 Объявляет — FSystemWideCriticalSection ScopedSysWideMutex(SystemMutexName);
31 Объявляет — TArray<uint32> ActivePids;
32 Вызывает LoadActiveServices(ActivePids)
33 Вызывает ActivePids.Remove(FPlatformProcess::GetCurrentProcessId())
34 Вызывает RemoveDeadProcessesAndFiles(ActivePids)
35 Вызывает SaveActiveServices(ActivePids)
```

<a id="sym-145291"></a>

## FConcertLocalFileSharingService::Clone

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 38 · function

```
IConcertFileSharingService * FConcertLocalFileSharingService::Clone() const
```

AST · строки 38–41

```
40 Возвращает new FConcertLocalFileSharingService(*this)
```

<a id="sym-145292"></a>

## FConcertLocalFileSharingService::IsEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 43 · function

```
bool FConcertLocalFileSharingService::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–47

```
46 Возвращает true
```

<a id="sym-145293"></a>

## FConcertLocalFileSharingService::SetEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 49 · function

```
void FConcertLocalFileSharingService::SetEnabled(bool bInEnabled)
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-145294"></a>

## FConcertLocalFileSharingService::SetPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 54 · function

```
void FConcertLocalFileSharingService::SetPath(const FString & Path)
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-145295"></a>

## FConcertLocalFileSharingService::GetPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 59 · function

```
FString FConcertLocalFileSharingService::GetPath() const
```

AST · строки 59–62

```
61 Возвращает SharedRootPathname
```

<a id="sym-145296"></a>

## FConcertLocalFileSharingService::Delete

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 64 · function

```
void FConcertLocalFileSharingService::Delete(const FString & OutFileId)
```

Передаёт управление UE_LOGF с аргументами LogConcert, Warning, "LocalFileSharingService - Delete is not supported with this file sharing service. Leaving %ls inplace.", *OutFileId. Сам вызов записан как отдельная инструкция.

AST · строки 64–68

```
67 Вызывает UE_LOGF(LogConcert, Warning, "LocalFileSharingService - Delete is not supported with this file sharing service. Leaving %ls inplace.", *OutFileId)
```

<a id="sym-145297"></a>

## FConcertLocalFileSharingService::RemoveDeadProcessesAndFiles

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 70 · function

```
void FConcertLocalFileSharingService::RemoveDeadProcessesAndFiles(TArray<uint32> & InOutPids)
```

AST · строки 70–95

```
73 Вызывает InOutPids.RemoveAll([](uint32 Pid) { return !FPlatformProcess::IsApplicationRunning(Pid); })
79 Если (InOutPids.Num() == 0)
81   Вызывает IFileManager::Get().IterateDirectory(*SharedRootPathname, [this](const TCHAR* Pathname, bool bIsDirectory) { // The delay is a security in case the file containing the active service PID failed to open or another process failed to updated it, so the list of PID provided above may be incomplete. // The shared files are expected to be consumed pretty much immediatedly. So adding a 1h expiration delay sounds reasonable. constexpr double FileExpirationDelaySeconds = 3600; if (bIsDirectory || ActiveServicesRepositoryPathname == Pathname || IFileManager::Get().GetFileAgeSeconds(Pathname) < FileExpirationDelaySeconds) { return true; // Continue -> shared files are stored flat, don't delete the json file containing the pid and keep files for at least 1h. } IFileManager::Get().Delete(Pathname, /*bRequireExit*/false, /*bEventIfReadOnly*/false, /*bQuiet*/true); return true; })
```

<a id="sym-145298"></a>

## FConcertLocalFileSharingService::RemoveDeadProcessesAndFiles::__anon46f820190102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 74 · function

```
FConcertLocalFileSharingService::RemoveDeadProcessesAndFiles::__anon46f820190102(uint32 Pid)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — []
75 Возвращает !FPlatformProcess::IsApplicationRunning(Pid)
```

<a id="sym-145299"></a>

## FConcertLocalFileSharingService::RemoveDeadProcessesAndFiles::__anon46f820190202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 82 · function

```
FConcertLocalFileSharingService::RemoveDeadProcessesAndFiles::__anon46f820190202(const TCHAR* Pathname, bool bIsDirectory)
```

Лямбда AST · строки 82–93

```
81 Захват лямбды — [this]
85 Объявляет — constexpr double FileExpirationDelaySeconds = 3600;
86 Если (bIsDirectory || ActiveServicesRepositoryPathname == Pathname || IFileManager::Get().GetFileAgeSeconds(Pathname) < FileExpirationDelaySeconds)
88   Возвращает true
91 Вызывает IFileManager::Get().Delete(Pathname, /*bRequireExit*/false, /*bEventIfReadOnly*/false, /*bQuiet*/true)
92 Возвращает true
```

<a id="sym-145300"></a>

## FConcertLocalFileSharingService::Publish

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 97 · function

```
bool FConcertLocalFileSharingService::Publish(const FString & Pathname,FString & OutFileId)
```

AST · строки 97–102

```
100 Записывает в OutFileId значение SharedRootPathname / FGuid::NewGuid().ToString()
101 Возвращает IFileManager::Get().Copy(*OutFileId, *Pathname) == COPY_OK
```

<a id="sym-145301"></a>

## FConcertLocalFileSharingService::Publish

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 104 · function

```
bool FConcertLocalFileSharingService::Publish(FArchive & SrcAr,int64 Size,FString & OutFileId)
```

AST · строки 104–116

```
107 Объявляет — FString SharedFilePathname = SharedRootPathname / FGuid::NewGuid().ToString();
108 Объявляет — TUniquePtr<FArchive> SharedFileWriter(IFileManager::Get().CreateFileWriter(*SharedFilePathname));
109 Если (SharedFileWriter)
111   Вызывает ConcertUtil::Copy(*SharedFileWriter, SrcAr, Size)
112   Записывает в OutFileId значение FPaths::ConvertRelativePathToFull(SharedFilePathname)
113   Возвращает true
115 Возвращает false
```

<a id="sym-145302"></a>

## FConcertLocalFileSharingService::CreateReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 118 · function

```
TSharedPtr<FArchive> FConcertLocalFileSharingService::CreateReader(const FString & InFileId)
```

AST · строки 118–133

```
120 Если (IFileManager::Get().FileExists(*InFileId))
123   Объявляет — auto Deleter = [InFileId](FArchive* Ar) { delete Ar; IFileManager::Get().Delete(*InFileId); };
129   Возвращает MakeShareable(IFileManager::Get().CreateFileReader(*InFileId), MoveTemp(Deleter))
132 Возвращает nullptr
```

<a id="sym-145303"></a>

## FConcertLocalFileSharingService::CreateReader::__anon46f820190302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 124 · function

```
FConcertLocalFileSharingService::CreateReader::__anon46f820190302(FArchive* Ar)
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — [InFileId]
125 Операция — delete Ar
126 Вызывает IFileManager::Get().Delete(*InFileId)
```

<a id="sym-145304"></a>

## FConcertLocalFileSharingService::CreateWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 135 · function

```
TSharedPtr<FArchive> FConcertLocalFileSharingService::CreateWriter(FString & OutFileId)
```

AST · строки 135–139

```
137 Записывает в OutFileId значение SharedRootPathname / FGuid::NewGuid().ToString()
138 Возвращает MakeShareable(IFileManager::Get().CreateFileWriter(*OutFileId, FILEWRITE_AllowRead))
```

<a id="sym-145305"></a>

## FConcertLocalFileSharingService::LoadActiveServices

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 141 · function

```
void FConcertLocalFileSharingService::LoadActiveServices(TArray<uint32> & OutPids)
```

AST · строки 141–164

```
143 Если (IFileManager::Get().FileExists(*ActiveServicesRepositoryPathname))
145   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*ActiveServicesRepositoryPathname));
146   Если (Ar)
148     Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Ar.Get());
150     Объявляет — TArray< TSharedPtr<FJsonValue> > Pids;
151     Если (FJsonSerializer::Deserialize(JsonReader, Pids))
153       Перебор — for (const TSharedPtr<FJsonValue>& PidVal : Pids)
155         Объявляет — uint32 Pid;
156         Если (PidVal->TryGetNumber(Pid))
158           Вызывает OutPids.Add(Pid)
```

<a id="sym-145306"></a>

## FConcertLocalFileSharingService::SaveActiveServices

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertLocalFileSharingService.cpp, строка 166 · function

```
void FConcertLocalFileSharingService::SaveActiveServices(const TArray<uint32> & InPids)
```

AST · строки 166–183

```
168 Если (IFileManager::Get().DirectoryExists(*SharedRootPathname) || IFileManager::Get().MakeDirectory(*SharedRootPathname, /*Tree*/true))
170   Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*ActiveServicesRepositoryPathname));
171   Если (Ar)
173     Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(Ar.Get());
175     Вызывает JsonWriter->WriteArrayStart()
176     Перебор — for (uint32 Pid : InPids)
178       Вызывает JsonWriter->WriteValue(static_cast<int64>(Pid))
180     Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-145307"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnLocalBeginSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertPackageEvents.cpp, строка 7 · function

```
FConcertBeginSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnLocalBeginSendPackage()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FConcertBeginSendPackageDelegate Instance;
10 Возвращает Instance
```

<a id="sym-145308"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnLocalFinishSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertPackageEvents.cpp, строка 13 · function

```
FConcertFinishSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnLocalFinishSendPackage()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FConcertFinishSendPackageDelegate Instance;
16 Возвращает Instance
```

<a id="sym-145309"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteBeginSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertPackageEvents.cpp, строка 19 · function

```
FConcertBeginSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteBeginSendPackage()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FConcertBeginSendPackageDelegate Instance;
22 Возвращает Instance
```

<a id="sym-145310"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteFinishSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertPackageEvents.cpp, строка 25 · function

```
FConcertFinishSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteFinishSendPackage()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static FConcertFinishSendPackageDelegate Instance;
28 Возвращает Instance
```

<a id="sym-145311"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnRejectRemoteSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertPackageEvents.cpp, строка 31 · function

```
FConcertRejectSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnRejectRemoteSendPackage()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FConcertRejectSendPackageDelegate Instance;
34 Возвращает Instance
```

<a id="sym-145312"></a>

## ConcertSyncUtil::GetSkipObjectPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 18 · function

```
const FSoftObjectPath & ConcertSyncUtil::GetSkipObjectPath()
```

Границы Ctags · строки 18–21

```
20 Возвращает SkipAssetsMarker
```

<a id="sym-145313"></a>

## ConcertSyncUtil::CanExportProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 23 · function

```
bool ConcertSyncUtil::CanExportProperty(const FProperty * Property,const bool InIncludeEditorOnlyData)
```

AST · строки 23–49

```
25 Объявляет — auto PropertyPathIsInList = [Property](const TArray<TFieldPath<FProperty>>& PropertyPaths) { return PropertyPaths.ContainsByPredicate([Property](const TFieldPath<FProperty>& PropertyFieldPath) { const FProperty* FilterProperty = PropertyFieldPath.Get(); return Property == FilterProperty; }); };
34 Объявляет — auto PropertyTypeIsInList = [Property](const TArray<FName>& PropertyTypes) { return PropertyTypes.ContainsByPredicate([Property](const FName PropertyType) { const FFieldClass* FilterPropertyClass = FFieldClass::GetNameToFieldClassMap().FindRef(PropertyType); return FilterPropertyClass && Property->GetClass()->IsChildOf(FilterPropertyClass); }); };
43 Объявляет — const UConcertSyncConfig* SyncConfig = GetDefault<UConcertSyncConfig>();
44 Возвращает (!Property->IsEditorOnlyProperty() || InIncludeEditorOnlyData) && (!Property->HasAnyPropertyFlags(CPF_NonTransactional)) && (!Property->HasAnyPropertyFlags(CPF_Transient) || PropertyPathIsInList(SyncConfig->AllowedTransientProperties)) && (!PropertyPathIsInList(SyncConfig->ExcludedProperties)) && (!PropertyTypeIsInList(SyncConfig->ExcludedPropertyTypes))
```

<a id="sym-145314"></a>

## ConcertSyncUtil::CanExportProperty::__anonda0d71430102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 26 · function

```
ConcertSyncUtil::CanExportProperty::__anonda0d71430102(const TArray<TFieldPath<FProperty>>& PropertyPaths)
```

Лямбда AST · строки 26–32

```
25 Захват лямбды — [Property]
27 Возвращает PropertyPaths.ContainsByPredicate([Property](const TFieldPath<FProperty>& PropertyFieldPath) { const FProperty* FilterProperty = PropertyFieldPath.Get(); return Property == FilterProperty; })
```

<a id="sym-145315"></a>

## ConcertSyncUtil::CanExportProperty::__anonda0d71430102::__anonda0d71430202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 28 · function

```
ConcertSyncUtil::CanExportProperty::__anonda0d71430102::__anonda0d71430202(const TFieldPath<FProperty>& PropertyFieldPath)
```

Лямбда AST · строки 28–31

```
27 Захват лямбды — [Property]
29 Объявляет — const FProperty* FilterProperty = PropertyFieldPath.Get();
30 Возвращает Property == FilterProperty
```

<a id="sym-145316"></a>

## ConcertSyncUtil::CanExportProperty::__anonda0d71430302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 35 · function

```
ConcertSyncUtil::CanExportProperty::__anonda0d71430302(const TArray<FName>& PropertyTypes)
```

Лямбда AST · строки 35–41

```
34 Захват лямбды — [Property]
36 Возвращает PropertyTypes.ContainsByPredicate([Property](const FName PropertyType) { const FFieldClass* FilterPropertyClass = FFieldClass::GetNameToFieldClassMap().FindRef(PropertyType); return FilterPropertyClass && Property->GetClass()->IsChildOf(FilterPropertyClass); })
```

<a id="sym-145317"></a>

## ConcertSyncUtil::CanExportProperty::__anonda0d71430302::__anonda0d71430402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 37 · function

```
ConcertSyncUtil::CanExportProperty::__anonda0d71430302::__anonda0d71430402(const FName PropertyType)
```

Лямбда AST · строки 37–40

```
36 Захват лямбды — [Property]
38 Объявляет — const FFieldClass* FilterPropertyClass = FFieldClass::GetNameToFieldClassMap().FindRef(PropertyType);
39 Возвращает FilterPropertyClass && Property->GetClass()->IsChildOf(FilterPropertyClass)
```

<a id="sym-145318"></a>

## ConcertSyncUtil::GatherDefaultSubobjectPaths

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 51 · function

```
void ConcertSyncUtil::GatherDefaultSubobjectPaths(const UObject * Obj,TSet<FSoftObjectPath> & OutSubobjects,const bool bOuterIsDSO=false)
```

AST · строки 51–61

```
53 Вызывает ForEachObjectWithOuter(Obj, [bOuterIsDSO, &OutSubobjects](UObject* InnerObj) { if (bOuterIsDSO || InnerObj->HasAnyFlags(RF_DefaultSubObject) || InnerObj->IsDefaultSubobject()) { OutSubobjects.Emplace(InnerObj); GatherDefaultSubobjectPaths(InnerObj, OutSubobjects, /*bOuterIsDSO*/true); } }, EGetObjectsFlags::None)
```

<a id="sym-145319"></a>

## ConcertSyncUtil::GatherDefaultSubobjectPaths::__anonda0d71430502

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 54 · function

```
ConcertSyncUtil::GatherDefaultSubobjectPaths::__anonda0d71430502(UObject* InnerObj)
```

Лямбда AST · строки 54–60

```
53 Захват лямбды — [bOuterIsDSO, &OutSubobjects]
55 Если (bOuterIsDSO || InnerObj->HasAnyFlags(RF_DefaultSubObject) || InnerObj->IsDefaultSubobject())
57   Вызывает OutSubobjects.Emplace(InnerObj)
58   Вызывает GatherDefaultSubobjectPaths(InnerObj, OutSubobjects, /*bOuterIsDSO*/true)
```

<a id="sym-145320"></a>

## ConcertSyncUtil::ShouldSkipPropertyDuringReset

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 63 · function

```
bool ConcertSyncUtil::ShouldSkipPropertyDuringReset(const FArchive & Ar,const FProperty * Property,const EPropertyFlags PropertySkipFlags,const FResetValueOptions & Options)
```

AST · строки 63–92

```
65 Если (Property->HasAnyPropertyFlags(PropertySkipFlags))
67   Возвращает true
74 Объявляет — const FProperty* RootProperty = Property;
75 Если (const FArchiveSerializedPropertyChain* PropertyChain = Ar.GetSerializedPropertyChain(); PropertyChain && PropertyChain->GetNumProperties() > 0)
78   Записывает в RootProperty значение PropertyChain->GetPropertyFromRoot(0)
80 Если (!CanExportProperty(RootProperty, Options.bIncludeEditorOnlyData))
82   Возвращает true
86 Если (Options.ShouldSkipProperty && Options.ShouldSkipProperty(Ar, Property))
88   Возвращает true
91 Возвращает false
```

<a id="sym-145321"></a>

## ConcertSyncUtil::ResetObjectPropertiesToArchetypeValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 94 · function

```
void ConcertSyncUtil::ResetObjectPropertiesToArchetypeValues(UObject * Object,const bool InIncludeEditorOnlyData)
```

AST · строки 94–108

```
96 Если (const UObject* ObjectArchetype = Object->GetArchetype())
98   Объявляет — FResetValueOptions Options;
99   Записывает в Options.bIncludeEditorOnlyData значение InIncludeEditorOnlyData
100   Записывает в Options.bIsDuplicate значение false
101   Вызывает Options.ObjectsToSkip.Add(Object)
102   Вызывает Options.ObjectsToSkip.Add(ObjectArchetype)
103   Вызывает GatherDefaultSubobjectPaths(Object, Options.ObjectsToSkip)
104   Вызывает GatherDefaultSubobjectPaths(ObjectArchetype, Options.ObjectsToSkip)
106   Вызывает ResetObjectPropertiesToTemplateValues(Object, ObjectArchetype, Options)
```

<a id="sym-145322"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 110 · function

```
void ConcertSyncUtil::ResetObjectPropertiesToTemplateValues(UObject * Object,const UObject * Template,const FResetValueOptions & Options)
```

AST · строки 110–278

```
112 Объявляет — static constexpr EPropertyFlags InstancedObjectPropertyFlags = CPF_InstancedReference | CPF_PersistentInstance;
114 Операция — class FTemplatePropertyWriter final : public FObjectWriter { public: FTemplatePropertyWriter(const UObject* Obj, TArray<uint8>& OutBytes, const FResetValueOptions& InOptions) : FObjectWriter(OutBytes) { Options = &InOptions; ArIgnoreClassRef = true; ArIgnoreArchetypeRef = true; ArNoDelta = true; ArIsSaveGame = Options->bSaveGameOnly; ArPortFlags |= (Options->bIsDuplicate ? PPF_Duplicate : PPF_None); ArPropertySkipFlags |= (Options->bIsDuplicate ? CPF_DuplicateTransient : CPF_None); ArPropertySkipFlags |= InstancedObjectPropertyFlags; // We can't handle resetting instanced objects SetFilterEditorOnly(!Options->bIncludeEditorOnlyData); Obj->SerializeScriptProperties(*this); } virtual bool ShouldSkipProperty(const FProperty* InProperty) const override { return FObjectWriter::ShouldSkipProperty(InProperty) || ShouldSkipPropertyDuringReset(*this, InProperty, ArPropertySkipFlags, *Options); } private: const FResetValueOptions* Options = nullptr; EPropertyFlags ArPropertySkipFlags = CPF_None; }
146 Операция — class FTemplatePropertyReader final : public FObjectReader { public: FTemplatePropertyReader(UObject* Obj, const TArray<uint8>& InBytes, const FResetValueOptions& InOptions) : FObjectReader(InBytes) { Options = &InOptions; ArIgnoreClassRef = true; ArIgnoreArchetypeRef = true; ArIsSaveGame = Options->bSaveGameOnly; ArPortFlags |= (Options->bIsDuplicate ? PPF_Duplicate : PPF_None); ArPropertySkipFlags |= (Options->bIsDuplicate ? CPF_DuplicateTransient : CPF_None); ArPropertySkipFlags |= InstancedObjectPropertyFlags; // We can't handle resetting instanced objects

			SetFilterEditorOnly(!Options->bIncludeEditorOnlyData);

#if USE_STABLE_LOCALIZATION_KEYS
			if (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
			{
				SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(Obj));
			}
#endif // USE_STABLE_LOCALIZATION_KEYS

			Obj->SerializeScriptProperties(*this);
		}

		virtual bool ShouldSkipProperty(const FProperty* InProperty) const override
		{
			return FObjectReader::ShouldSkipProperty(InProperty)
				|| ShouldSkipPropertyDuringReset(*this, InProperty, ArPropertySkipFlags, *Options);
		}

		virtual FArchive& operator<<(UObject*& Value) override
		{
			UObject* Tmp = nullptr;
			FObjectReader::operator<<(Tmp);

			if (Value != Tmp && CanOverwriteObject(Value, Tmp))
			{
				Value = Tmp;
			}

			return *this;
		}

		virtual FArchive& operator<<(FObjectPtr& Value) override
		{
			FObjectPtr Tmp = nullptr;
			FObjectReader::operator<<(Tmp);

			if (Value != Tmp && CanOverwriteObject(Value.Get(), Tmp.Get()))
			{
				Value = Tmp;
			}

			return *this;
		}

		virtual FArchive& operator<<(FLazyObjectPtr& Value) override
		{
			FLazyObjectPtr Tmp;
			FObjectReader::operator<<(Tmp);

			if (Value != Tmp && CanOverwriteObject(Value.Get(), Tmp.Get()))
			{
				Value = Tmp;
			}

			return *this;
		}

		virtual FArchive& operator<<(FSoftObjectPtr& Value) override
		{
			FSoftObjectPtr Tmp;
			FObjectReader::operator<<(Tmp);

			if (Value != Tmp && CanOverwriteObject(Value.ToSoftObjectPath(), Tmp.ToSoftObjectPath()))
			{
				Value = Tmp;
			}

			return *this;
		}

		virtual FArchive& operator<<(FSoftObjectPath& Value) override
		{
			FSoftObjectPath Tmp;
			FObjectReader::operator<<(Tmp);

			if (Value != Tmp && CanOverwriteObject(Value, Tmp))
			{
				Value = Tmp;
			}

			return *this;
		}

		virtual FArchive& operator<<(FWeakObjectPtr& Value) override
		{
			FWeakObjectPtr Tmp;
			FObjectReader::operator<<(Tmp);

			if (Value != Tmp && CanOverwriteObject(Value.Get(), Tmp.Get()))
			{
				Value = Tmp;
			}

			return *this;
		}

	private:
		bool CanOverwriteObject(const FSoftObjectPath& CurObj, const FSoftObjectPath& NewObj) const
		{
			// Archive serialization doesn't catch all CPF_InstancedReference or CPF_PersistentInstance properties via ShouldSkipProperty, // as it's not called in some cases, eg, a TArray<UObject*> will have the FArrayProperty marked as CPF_ContainsInstancedReference 
			// but won't also test the inner FObjectProperty before serializing its value; instead we query the head of the property // serialization stack and verify it isn't an instanced object property before allowing an object replacement to happen const FProperty* Prop = GetSerializedProperty(); return !(Prop && Prop->HasAnyPropertyFlags(InstancedObjectPropertyFlags)) && !Options->ObjectsToSkip.Contains(CurObj) && !Options->ObjectsToSkip.Contains(NewObj) && !(Options->ShouldSkipObjectReference && Options->ShouldSkipObjectReference(*this, CurObj, NewObj)); } const FResetValueOptions* Options = nullptr; EPropertyFlags ArPropertySkipFlags = CPF_None; }
275 Объявляет — TArray<uint8> TemplateData;
276 Объявляет — FTemplatePropertyWriter Writer(Template, TemplateData, Options);
277 Объявляет — FTemplatePropertyReader Reader(Object, TemplateData, Options);
```

<a id="sym-145323"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyWriter::FTemplatePropertyWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 117 · function

```
ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyWriter::FTemplatePropertyWriter(const UObject * Obj,TArray<uint8> & OutBytes,const FResetValueOptions & InOptions)
```

AST · строки 117–133

```
118 Инициализирует — : FObjectWriter(OutBytes)
120 Записывает в Options значение &InOptions
122 Записывает в ArIgnoreClassRef значение true
123 Записывает в ArIgnoreArchetypeRef значение true
124 Записывает в ArNoDelta значение true
125 Записывает в ArIsSaveGame значение Options->bSaveGameOnly
126 Обновляет ArPortFlags операцией |= с (Options->bIsDuplicate ? PPF_Duplicate : PPF_None)
127 Обновляет ArPropertySkipFlags операцией |= с (Options->bIsDuplicate ? CPF_DuplicateTransient : CPF_None)
128 Обновляет ArPropertySkipFlags операцией |= с InstancedObjectPropertyFlags
130 Вызывает SetFilterEditorOnly(!Options->bIncludeEditorOnlyData)
132 Вызывает Obj->SerializeScriptProperties(*this)
```

<a id="sym-145324"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyWriter::ShouldSkipProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 135 · function

```
bool ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyWriter::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 135–139

```
137 Возвращает FObjectWriter::ShouldSkipProperty(InProperty) || ShouldSkipPropertyDuringReset(*this, InProperty, ArPropertySkipFlags, *Options)
```

<a id="sym-145325"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::FTemplatePropertyReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 149 · function

```
ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::FTemplatePropertyReader(UObject * Obj,const TArray<uint8> & InBytes,const FResetValueOptions & InOptions)
```

AST · строки 149–171

```
150 Инициализирует — : FObjectReader(InBytes)
152 Записывает в Options значение &InOptions
154 Записывает в ArIgnoreClassRef значение true
155 Записывает в ArIgnoreArchetypeRef значение true
156 Записывает в ArIsSaveGame значение Options->bSaveGameOnly
157 Обновляет ArPortFlags операцией |= с (Options->bIsDuplicate ? PPF_Duplicate : PPF_None)
158 Обновляет ArPropertySkipFlags операцией |= с (Options->bIsDuplicate ? CPF_DuplicateTransient : CPF_None)
159 Обновляет ArPropertySkipFlags операцией |= с InstancedObjectPropertyFlags
161 Вызывает SetFilterEditorOnly(!Options->bIncludeEditorOnlyData)
163 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
164   Если (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
166     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(Obj))
170 Вызывает Obj->SerializeScriptProperties(*this)
```

<a id="sym-145326"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::ShouldSkipProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 173 · function

```
bool ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 173–177

```
175 Возвращает FObjectReader::ShouldSkipProperty(InProperty) || ShouldSkipPropertyDuringReset(*this, InProperty, ArPropertySkipFlags, *Options)
```

<a id="sym-145327"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 179 · function

```
FArchive & ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<(UObject * & Value)
```

Границы Ctags · строки 179–190

```
181 Объявляет — UObject* Tmp = nullptr;
182 Вызывает FObjectReader::operator<<(Tmp)
184 Если (Value != Tmp && CanOverwriteObject(Value, Tmp))
186   Записывает в Value значение Tmp
189 Возвращает *this
```

<a id="sym-145328"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 192 · function

```
FArchive & ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 192–203

```
194 Объявляет — FObjectPtr Tmp = nullptr;
195 Вызывает FObjectReader::operator<<(Tmp)
197 Если (Value != Tmp && CanOverwriteObject(Value.Get(), Tmp.Get()))
199   Записывает в Value значение Tmp
202 Возвращает *this
```

<a id="sym-145329"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 205 · function

```
FArchive & ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 205–216

```
207 Объявляет — FLazyObjectPtr Tmp;
208 Вызывает FObjectReader::operator<<(Tmp)
210 Если (Value != Tmp && CanOverwriteObject(Value.Get(), Tmp.Get()))
212   Записывает в Value значение Tmp
215 Возвращает *this
```

<a id="sym-145330"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 218 · function

```
FArchive & ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 218–229

```
220 Объявляет — FSoftObjectPtr Tmp;
221 Вызывает FObjectReader::operator<<(Tmp)
223 Если (Value != Tmp && CanOverwriteObject(Value.ToSoftObjectPath(), Tmp.ToSoftObjectPath()))
225   Записывает в Value значение Tmp
228 Возвращает *this
```

<a id="sym-145331"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 231 · function

```
FArchive & ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 231–242

```
233 Объявляет — FSoftObjectPath Tmp;
234 Вызывает FObjectReader::operator<<(Tmp)
236 Если (Value != Tmp && CanOverwriteObject(Value, Tmp))
238   Записывает в Value значение Tmp
241 Возвращает *this
```

<a id="sym-145332"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 244 · function

```
FArchive & ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 244–255

```
246 Объявляет — FWeakObjectPtr Tmp;
247 Вызывает FObjectReader::operator<<(Tmp)
249 Если (Value != Tmp && CanOverwriteObject(Value.Get(), Tmp.Get()))
251   Записывает в Value значение Tmp
254 Возвращает *this
```

<a id="sym-145333"></a>

## ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::CanOverwriteObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 258 · function

```
bool ConcertSyncUtil::ResetObjectPropertiesToTemplateValues::FTemplatePropertyReader::CanOverwriteObject(const FSoftObjectPath & CurObj,const FSoftObjectPath & NewObj) const
```

AST · строки 258–269

```
264 Объявляет — const FProperty* Prop = GetSerializedProperty();
265 Возвращает !(Prop && Prop->HasAnyPropertyFlags(InstancedObjectPropertyFlags)) && !Options->ObjectsToSkip.Contains(CurObj) && !Options->ObjectsToSkip.Contains(NewObj) && !(Options->ShouldSkipObjectReference && Options->ShouldSkipObjectReference(*this, CurObj, NewObj))
```

<a id="sym-145334"></a>

## FConcertSyncWorldRemapper::RemapObjectPathName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 282 · function

```
FString FConcertSyncWorldRemapper::RemapObjectPathName(const FString & InObjectPathName) const
```

AST · строки 282–292

```
284 Если (RemapDelegate.IsBound())
286   Объявляет — FString Result = InObjectPathName;
287   Вызывает RemapDelegate.Execute(Result)
288   Возвращает MoveTemp(Result)
291 Возвращает HasMapping() ? InObjectPathName.Replace(*SourceWorldPathName, *DestWorldPathName) : InObjectPathName
```

<a id="sym-145335"></a>

## FConcertSyncWorldRemapper::ObjectBelongsToWorld

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 294 · function

```
bool FConcertSyncWorldRemapper::ObjectBelongsToWorld(const FString & InObjectPathName) const
```

AST · строки 294–302

```
296 Если (ObjectPathBelongsToWorldDelegate.IsBound() && ObjectPathBelongsToWorldDelegate.Execute(FStringView(InObjectPathName)))
298   Возвращает true
301 Возвращает HasMapping() && (InObjectPathName.StartsWith(SourceWorldPathName) || InObjectPathName.StartsWith(DestWorldPathName))
```

<a id="sym-145336"></a>

## FConcertSyncWorldRemapper::HasMapping

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 304 · function

```
bool FConcertSyncWorldRemapper::HasMapping() const
```

AST · строки 304–307

```
306 Возвращает RemapDelegate.IsBound() || (SourceWorldPathName.Len() > 0 && DestWorldPathName.Len() > 0)
```

<a id="sym-145337"></a>

## FConcertSyncObjectWriter::FConcertSyncObjectWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 309 · function

```
FConcertSyncObjectWriter::FConcertSyncObjectWriter(FConcertLocalIdentifierTable * InLocalIdentifierTable,UObject * InObj,TArray<uint8> & OutBytes,const bool InIncludeEditorOnlyData,const bool InSkipAssets,const FConcertSyncRemapObjectPath & InRemapDelegate)
```

AST · строки 309–329

```
310 Инициализирует — : FConcertIdentifierWriter(InLocalIdentifierTable, OutBytes, /*bIsPersistent*/true) , bSkipAssets(InSkipAssets) , ShouldSkipPropertyFunc() , RemapObjectPathDelegate(InRemapDelegate)
315 Записывает в ArIgnoreClassRef значение false
316 Записывает в ArIgnoreArchetypeRef значение false
317 Записывает в ArNoDelta значение true
320 Вызывает SetIsTransacting(InIncludeEditorOnlyData)
321 Вызывает SetFilterEditorOnly(!InIncludeEditorOnlyData)
323 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
324   Если (GIsEditor && !(ArPortFlags & PPF_DuplicateForPIE))
326     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(InObj))
```

<a id="sym-145338"></a>

## FConcertSyncObjectWriter::FConcertSyncObjectWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 331 · function

```
FConcertSyncObjectWriter::FConcertSyncObjectWriter(FConcertLocalIdentifierTable * InLocalIdentifierTable,UObject * InObj,TArray<uint8> & OutBytes,const bool InIncludeEditorOnlyData,const bool InSkipAssets)
```

AST · строки 331–334

```
332 Инициализирует — : FConcertSyncObjectWriter(InLocalIdentifierTable, InObj, OutBytes, InIncludeEditorOnlyData, InSkipAssets, FConcertSyncRemapObjectPath())
333 Пустое тело функции.
```

<a id="sym-145339"></a>

## FConcertSyncObjectWriter::SerializeObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 336 · function

```
void FConcertSyncObjectWriter::SerializeObject(const UObject * InObject,const TArray<const FProperty * > * InPropertiesToWrite,bool bAllowOuters)
```

AST · строки 336–372

```
338 Записывает в PackageName значение InObject->GetPackage()->GetPathName()
340 Если (bSerializeNestedObjects && !bAllowOuters)
347   Вызывает CollectedObjects.Add(InObject->GetPackage()->GetPathName())
348   Вызывает CollectedObjects.Add(InObject->GetPathName())
349   Объявляет — UObject* Outer = InObject->GetOuter();
350   Цикл с условием — while ( Outer )
352     Вызывает CollectedObjects.Add(Outer->GetPathName())
353     Записывает в Outer значение Outer->GetOuter()
357 Если (InPropertiesToWrite)
359   Записывает в ShouldSkipPropertyFunc значение [InObject, InPropertiesToWrite](const FProperty* InProperty) -> bool { return !InPropertiesToWrite->Contains(InProperty); }
364   Вызывает const_cast<UObject*>(InObject)->Serialize(*this)
366   Записывает в ShouldSkipPropertyFunc значение FShouldSkipPropertyFunc()
368 Иначе
370   Вызывает const_cast<UObject*>(InObject)->Serialize(*this)
```

<a id="sym-145340"></a>

## FConcertSyncObjectWriter::SerializeObject::__anonda0d71430602

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 360 · function

```
bool FConcertSyncObjectWriter::SerializeObject::__anonda0d71430602(const FProperty* InProperty)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [InObject, InPropertiesToWrite]
361 Возвращает !InPropertiesToWrite->Contains(InProperty)
```

<a id="sym-145341"></a>

## FConcertSyncObjectWriter::SerializeProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 374 · function

```
void FConcertSyncObjectWriter::SerializeProperty(const FProperty * InProp,const UObject * InObject)
```

AST · строки 374–380

```
376 Цикл — for (int32 Idx = 0; Idx < InProp->ArrayDim; ++Idx)
378   Вызывает InProp->SerializeItem(FStructuredArchiveFromArchive(*this).GetSlot(), InProp->ContainerPtrToValuePtr<void>(const_cast<UObject*>(InObject), Idx))
```

<a id="sym-145342"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 382 · function

```
FArchive & FConcertSyncObjectWriter::operator <<(UObject * & Obj)
```

Границы Ctags · строки 382–432

```
384 Объявляет — bool bCanSerializeObject = false;
385 Объявляет — FSoftObjectPath ObjPath;
386 Если (Obj)
388   Если (bSkipAssets && Obj->IsAsset())
390     Записывает в ObjPath значение SkipAssetsMarker
392   Иначе
394     Объявляет — FString ObjectPathString = Obj->GetPathName();
397     Записывает в bCanSerializeObject значение !CollectedObjects.Contains(ObjectPathString)
399     Вызывает RemapObjectPathDelegate.ExecuteIfBound(ObjectPathString)
400     Вызывает ObjPath.SetPath(ObjectPathString)
403 Вызывает ObjPath.SerializePath(*this)
405 Объявляет — bool bDoSerializeObject = bCanSerializeObject && bSerializeNestedObjects && Obj && Obj->GetPackage() && PackageName == Obj->GetPackage()->GetPathName() && !Obj->IsA<UPackage>();
411 Если (bSerializeNestedObjects)
413   Операция — *this << bDoSerializeObject
416 Если (bDoSerializeObject)
420   Вызывает CollectedObjects.Add(ObjPath.ToString())
422   Вызывает check(Obj && Obj->GetClass())
424   Объявляет — FString ClassName = Obj->GetClass()->GetPathName();
425   Объявляет — int32 OutFlags = static_cast<int32>(Obj->GetFlags());
426   Операция — *this << ClassName
427   Операция — *this << OutFlags
429   Вызывает SerializeObject(Obj, nullptr, true)
431 Возвращает *this
```

<a id="sym-145343"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 434 · function

```
FArchive & FConcertSyncObjectWriter::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 434–442

```
436 Объявляет — UObject* Obj = LazyObjectPtr.Get();
437 Объявляет — FUniqueObjectGuid ObjectGuid = LazyObjectPtr.GetUniqueID();
439 Операция — *this << Obj
440 Операция — *this << ObjectGuid
441 Возвращает *this
```

<a id="sym-145344"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 444 · function

```
FArchive & FConcertSyncObjectWriter::operator <<(FObjectPtr & Obj)
```

Границы Ctags · строки 444–448

```
446 Объявляет — UObject* RawObjPtr = Obj.Get();
447 Возвращает *this << RawObjPtr
```

<a id="sym-145345"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 450 · function

```
FArchive & FConcertSyncObjectWriter::operator <<(FSoftObjectPtr & AssetPtr)
```

Границы Ctags · строки 450–455

```
452 Объявляет — FSoftObjectPath Obj = AssetPtr.ToSoftObjectPath();
453 Операция — *this << Obj
454 Возвращает *this
```

<a id="sym-145346"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 457 · function

```
FArchive & FConcertSyncObjectWriter::operator <<(FSoftObjectPath & AssetPtr)
```

Границы Ctags · строки 457–472

```
459 Объявляет — FSoftObjectPath ObjPath;
460 Если (bSkipAssets)
462   Записывает в ObjPath значение SkipAssetsMarker
464 Иначе
466   Объявляет — FString ObjectPathString = AssetPtr.ToString();
467   Вызывает RemapObjectPathDelegate.ExecuteIfBound(ObjectPathString)
468   Вызывает ObjPath.SetPath(ObjectPathString)
470 Вызывает ObjPath.SerializePath(*this)
471 Возвращает *this
```

<a id="sym-145347"></a>

## FConcertSyncObjectWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 474 · function

```
FArchive & FConcertSyncObjectWriter::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 474–479

```
476 Объявляет — UObject* Obj = Value.Get();
477 Операция — *this << Obj
478 Возвращает *this
```

<a id="sym-145348"></a>

## FConcertSyncObjectWriter::GetArchiveName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 481 · function

```
FString FConcertSyncObjectWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FConcertSyncObjectWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает TEXT("FConcertSyncObjectWriter")
```

<a id="sym-145349"></a>

## FConcertSyncObjectWriter::ShouldSkipProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 486 · function

```
bool FConcertSyncObjectWriter::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 486–490

```
488 Возвращает (ShouldSkipPropertyFunc && ShouldSkipPropertyFunc(InProperty)) || (!ConcertSyncUtil::CanExportProperty(InProperty, !IsFilterEditorOnly()))
```

<a id="sym-145350"></a>

## UE::Concert::Private::ConcertSyncArchiveUtil::InitReaderArchive

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 496 · function

```
void UE::Concert::Private::ConcertSyncArchiveUtil::InitReaderArchive(FArchive & Ar,const FConcertSessionVersionInfo * InVersionInfo)
```

AST · строки 496–523

```
498 Записывает в Ar.ArIgnoreClassRef значение false
499 Записывает в Ar.ArIgnoreArchetypeRef значение false
500 Записывает в Ar.ArNoDelta значение true
503 Если (InVersionInfo)
505   Объявляет — FPackageFileVersion UEVersion(InVersionInfo->FileVersion.FileVersion, (EUnrealEngineObjectUE5Version)InVersionInfo->FileVersion.FileVersionUE5);
507   Вызывает Ar.SetUEVer(UEVersion)
508   Вызывает Ar.SetLicenseeUEVer(InVersionInfo->FileVersion.FileVersionLicensee)
509   Вызывает Ar.SetEngineVer(FEngineVersionBase(InVersionInfo->EngineVersion.Major, InVersionInfo->EngineVersion.Minor, InVersionInfo->EngineVersion.Patch, InVersionInfo->EngineVersion.Changelist))
511   Объявляет — FCustomVersionContainer EngineCustomVersions;
512   Перебор — for (const FConcertCustomVersionInfo& CustomVersion : InVersionInfo->CustomVersions)
514     Вызывает EngineCustomVersions.SetVersion(CustomVersion.Key, CustomVersion.Version, CustomVersion.FriendlyName)
516   Вызывает Ar.SetCustomVersions(EngineCustomVersions)
521 Вызывает Ar.SetIsTransacting(WITH_EDITORONLY_DATA)
522 Вызывает Ar.SetFilterEditorOnly(!WITH_EDITORONLY_DATA)
```

<a id="sym-145351"></a>

## FConcertSyncObjectReader::FConcertSyncObjectReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 527 · function

```
FConcertSyncObjectReader::FConcertSyncObjectReader(const FConcertLocalIdentifierTable * InLocalIdentifierTable,FConcertSyncWorldRemapper InWorldRemapper,const FConcertSessionVersionInfo * InVersionInfo,UObject * InObj,const TArray<uint8> & InBytes,const FConcertSyncEncounteredMissingObject & InEncounteredMissingObjectDelegate)
```

AST · строки 527–540

```
528 Инициализирует — : FConcertIdentifierReader(InLocalIdentifierTable, InBytes, /*bIsPersistent*/true) , WorldRemapper(MoveTemp(InWorldRemapper)) , EncounteredMissingObjectDelegate(InEncounteredMissingObjectDelegate)
532 Вызывает UE::Concert::Private::ConcertSyncArchiveUtil::InitReaderArchive(*this, InVersionInfo)
534 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
535   Если (GIsEditor && !(ArPortFlags & PPF_DuplicateForPIE))
537     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(InObj))
```

<a id="sym-145352"></a>

## FConcertSyncObjectReader::FConcertSyncObjectReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 542 · function

```
FConcertSyncObjectReader::FConcertSyncObjectReader(const FConcertLocalIdentifierTable * InLocalIdentifierTable,FConcertSyncWorldRemapper InWorldRemapper,const FConcertSessionVersionInfo * InVersionInfo,UObject * InObj,const TArray<uint8> & InBytes)
```

AST · строки 542–545

```
543 Инициализирует — : FConcertSyncObjectReader(InLocalIdentifierTable, InWorldRemapper, InVersionInfo, InObj, InBytes, FConcertSyncEncounteredMissingObject())
544 Пустое тело функции.
```

<a id="sym-145353"></a>

## FConcertSyncObjectReader::SerializeObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 547 · function

```
void FConcertSyncObjectReader::SerializeObject(UObject * InObject)
```

AST · строки 547–554

```
549 Записывает в CurrentOuter значение InObject
550 Если (InObject)
552   Вызывает InObject->Serialize(*this)
```

<a id="sym-145354"></a>

## FConcertSyncObjectReader::SerializeProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 556 · function

```
void FConcertSyncObjectReader::SerializeProperty(const FProperty * InProp,UObject * InObject)
```

AST · строки 556–562

```
558 Цикл — for (int32 Idx = 0; Idx < InProp->ArrayDim; ++Idx)
560   Вызывает InProp->SerializeItem(FStructuredArchiveFromArchive(*this).GetSlot(), InProp->ContainerPtrToValuePtr<void>(InObject, Idx))
```

<a id="sym-145355"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 564 · function

```
FArchive & FConcertSyncObjectReader::operator <<(UObject * & Obj)
```

Границы Ctags · строки 564–633

```
566 Объявляет — FSoftObjectPath ObjPath;
567 Вызывает ObjPath.SerializePath(*this)
569 Объявляет — bool bDidSerializeObject = false;
570 Если (bSerializeNestedObjects)
572   Операция — *this << bDidSerializeObject
575 Если (ObjPath.IsNull())
577   Записывает в Obj значение nullptr
579 Иначе
579   Если (ObjPath != SkipAssetsMarker)
581     Объявляет — const FString ResolvedObjPath = WorldRemapper.RemapObjectPathName(ObjPath.ToString());
582     Вызывает OnObjectSerialized(FSoftObjectPath(ObjPath))
585     Записывает в Obj значение StaticFindObject(UObject::StaticClass(), nullptr, *ResolvedObjPath)
587     Если (!Obj)
591       Объявляет — const bool bAllowLoad = !WorldRemapper.ObjectBelongsToWorld(ResolvedObjPath);
592       Если (bAllowLoad)
596         Если (FPackageName::IsValidLongPackageName(ResolvedObjPath))
598           Записывает в Obj значение LoadPackage(nullptr, *ResolvedObjPath, LOAD_NoWarn)
600         Иначе
602           Записывает в Obj значение StaticLoadObject(UObject::StaticClass(), nullptr, *ResolvedObjPath)
606       Если (!Obj && EncounteredMissingObjectDelegate.IsBound())
608         Вызывает EncounteredMissingObjectDelegate.Execute(FStringView(ResolvedObjPath))
612     Если (bDidSerializeObject)
614       Объявляет — FString ClassName;
615       Объявляет — int32 CapturedObjectCreationFlags;
616       Операция — *this << ClassName
617       Операция — *this << CapturedObjectCreationFlags
618       Объявляет — EObjectFlags ObjectCreationFlags = static_cast<EObjectFlags>(CapturedObjectCreationFlags);
620       Если (!Obj)
622         Объявляет — UClass* InClass = FindObject<UClass>(nullptr, *ClassName);
623         Вызывает check(InClass)
624         Записывает в Obj значение NewObject<UObject>(CurrentOuter, InClass, NAME_None, ObjectCreationFlags)
627       Вызывает check(Obj)
628       Вызывает SerializeObject(Obj)
632 Возвращает *this
```

<a id="sym-145356"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 635 · function

```
FArchive & FConcertSyncObjectReader::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 635–650

```
637 Объявляет — UObject* Obj = nullptr;
638 Объявляет — FUniqueObjectGuid SavedObjectGuid;
639 Операция — *this << Obj
640 Операция — *this << SavedObjectGuid
644 Объявляет — FUniqueObjectGuid ObjectGuid = Obj != nullptr ? FUniqueObjectGuid(Obj) : FUniqueObjectGuid();
645 Записывает в LazyObjectPtr значение ObjectGuid.IsValid() ? ObjectGuid : SavedObjectGuid
647 Вызывает ensure(!ObjectGuid.IsValid() || ObjectGuid == SavedObjectGuid)
649 Возвращает *this
```

<a id="sym-145357"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 652 · function

```
FArchive & FConcertSyncObjectReader::operator <<(FObjectPtr & Obj)
```

Границы Ctags · строки 652–658

```
654 Объявляет — UObject* RawObj = Obj.Get();
655 Операция — *this << RawObj
656 Записывает в Obj значение RawObj
657 Возвращает *this
```

<a id="sym-145358"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 660 · function

```
FArchive & FConcertSyncObjectReader::operator <<(FSoftObjectPtr & AssetPtr)
```

Границы Ctags · строки 660–666

```
662 Объявляет — FSoftObjectPath Obj;
663 Операция — *this << Obj
664 Записывает в AssetPtr значение Obj
665 Возвращает *this
```

<a id="sym-145359"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 668 · function

```
FArchive & FConcertSyncObjectReader::operator <<(FSoftObjectPath & AssetPtr)
```

Границы Ctags · строки 668–682

```
670 Объявляет — FSoftObjectPath ObjPath;
671 Вызывает ObjPath.SerializePath(*this)
673 Если (ObjPath != SkipAssetsMarker)
675   Объявляет — const FString ResolvedObjPath = WorldRemapper.RemapObjectPathName(ObjPath.ToString());
676   Вызывает AssetPtr.SetPath(ResolvedObjPath)
678   Вызывает OnObjectSerialized(AssetPtr)
681 Возвращает *this
```

<a id="sym-145360"></a>

## FConcertSyncObjectReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 684 · function

```
FArchive & FConcertSyncObjectReader::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 684–690

```
686 Объявляет — UObject* Obj = nullptr;
687 Операция — *this << Obj
688 Записывает в Value значение Obj
689 Возвращает *this
```

<a id="sym-145361"></a>

## FConcertSyncObjectReader::GetArchiveName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 692 · function

```
FString FConcertSyncObjectReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FConcertSyncObjectReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает TEXT("FConcertSyncObjectReader")
```

<a id="sym-145362"></a>

## FConcertSyncObjectRewriter::FConcertSyncObjectRewriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 698 · function

```
FConcertSyncObjectRewriter::FConcertSyncObjectRewriter(const FConcertLocalIdentifierTable * InLocalIdentifierTable,FConcertLocalIdentifierTable * InRewriteIdentifierTable,const FConcertSessionVersionInfo * InVersionInfo,TArray<uint8> & InBytes)
```

AST · строки 698–702

```
699 Инициализирует — : FConcertIdentifierRewriter(InLocalIdentifierTable, InRewriteIdentifierTable, InBytes, /*bIsPersistent*/true)
701 Вызывает UE::Concert::Private::ConcertSyncArchiveUtil::InitReaderArchive(*this, InVersionInfo)
```

<a id="sym-145363"></a>

## FConcertSyncObjectRewriter::RewriteObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 704 · function

```
void FConcertSyncObjectRewriter::RewriteObject(const UClass * InClass)
```

AST · строки 704–710

```
708 Объявляет — UObject* TmpObject = NewObject<UObject>(GetTransientPackage(), InClass);
709 Вызывает TmpObject->Serialize(*this)
```

<a id="sym-145364"></a>

## FConcertSyncObjectRewriter::RewriteProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 712 · function

```
void FConcertSyncObjectRewriter::RewriteProperty(const FProperty * InProp)
```

AST · строки 712–724

```
715 Объявляет — void* TmpPropData = FMemory_Alloca_Aligned(InProp->GetSize(), InProp->GetMinAlignment());
716 Вызывает InProp->InitializeValue(TmpPropData)
718 Цикл — for (int32 Idx = 0; Idx < InProp->ArrayDim; ++Idx)
720   Вызывает InProp->SerializeItem(FStructuredArchiveFromArchive(*this).GetSlot(), (uint8*)TmpPropData + (InProp->GetElementSize() * Idx))
723 Вызывает InProp->DestroyValue(TmpPropData)
```

<a id="sym-145365"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 726 · function

```
FArchive & FConcertSyncObjectRewriter::operator <<(UObject * & Obj)
```

Границы Ctags · строки 726–747

```
728 Объявляет — FSoftObjectPath ObjPath;
729 Объявляет — const int64 OffsetBeforeObjectRead = Offset;
730 Вызывает ObjPath.SerializePath(*this)
731 Объявляет — const int64 OffsetAfterObjectRead = Offset;
733 Если (ObjPath.IsNull())
735   Записывает в Obj значение nullptr
737 Иначе
737   Если (ObjPath != SkipAssetsMarker)
739     Вызывает OnObjectSerialized(ObjPath)
740     Вызывает RewriteData(OffsetBeforeObjectRead, OffsetAfterObjectRead - OffsetBeforeObjectRead, ObjPath)
742     Объявляет — const FSoftObjectPath OutputObjPath = GetOutputObjectPath(ObjPath);
743     Записывает в Obj значение StaticFindObject(UObject::StaticClass(), nullptr, *OutputObjPath.ToString())
746 Возвращает *this
```

<a id="sym-145366"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 749 · function

```
FArchive & FConcertSyncObjectRewriter::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 749–764

```
751 Объявляет — UObject* Obj = nullptr;
752 Объявляет — FUniqueObjectGuid SavedObjectGuid;
753 Операция — *this << Obj
754 Операция — *this << SavedObjectGuid
758 Объявляет — FUniqueObjectGuid ObjectGuid = Obj != nullptr ? FUniqueObjectGuid(Obj) : FUniqueObjectGuid();
759 Записывает в LazyObjectPtr значение ObjectGuid.IsValid() ? ObjectGuid : SavedObjectGuid
761 Вызывает ensure(!ObjectGuid.IsValid() || ObjectGuid == SavedObjectGuid)
763 Возвращает *this
```

<a id="sym-145367"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 766 · function

```
FArchive & FConcertSyncObjectRewriter::operator <<(FObjectPtr & Obj)
```

Границы Ctags · строки 766–772

```
768 Объявляет — UObject* RawObj = Obj.Get();
769 Операция — *this << RawObj
770 Записывает в Obj значение RawObj
771 Возвращает *this
```

<a id="sym-145368"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 774 · function

```
FArchive & FConcertSyncObjectRewriter::operator <<(FSoftObjectPtr & AssetPtr)
```

Границы Ctags · строки 774–780

```
776 Объявляет — FSoftObjectPath Obj;
777 Операция — *this << Obj
778 Записывает в AssetPtr значение Obj
779 Возвращает *this
```

<a id="sym-145369"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 782 · function

```
FArchive & FConcertSyncObjectRewriter::operator <<(FSoftObjectPath & AssetPtr)
```

Границы Ctags · строки 782–797

```
784 Объявляет — FSoftObjectPath ObjPath;
785 Объявляет — const int64 OffsetBeforeObjectRead = Offset;
786 Вызывает ObjPath.SerializePath(*this)
787 Объявляет — const int64 OffsetAfterObjectRead = Offset;
789 Если (ObjPath != SkipAssetsMarker)
791   Вызывает OnObjectSerialized(ObjPath)
792   Вызывает RewriteData(OffsetBeforeObjectRead, OffsetAfterObjectRead - OffsetBeforeObjectRead, ObjPath)
793   Записывает в AssetPtr значение GetOutputObjectPath(ObjPath)
796 Возвращает *this
```

<a id="sym-145370"></a>

## FConcertSyncObjectRewriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 799 · function

```
FArchive & FConcertSyncObjectRewriter::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 799–805

```
801 Объявляет — UObject* Obj = nullptr;
802 Операция — *this << Obj
803 Записывает в Value значение Obj
804 Возвращает *this
```

<a id="sym-145371"></a>

## FConcertSyncObjectRewriter::GetArchiveName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncArchives.cpp, строка 807 · function

```
FString FConcertSyncObjectRewriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FConcertSyncObjectRewriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–810

```
809 Возвращает TEXT("FConcertSyncObjectRewriter")
```

<a id="sym-145372"></a>

## IMPLEMENT_MODULE

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncCoreModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FConcertSyncCoreModule,ConcertSyncCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-145373"></a>

## FCompressionMethodAndBias::FCompressionMethodAndBias

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 41 · prototype

```
FCompressionMethodAndBias::FCompressionMethodAndBias()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145374"></a>

## FCompressionMethodAndBias::FCompressionMethodAndBias

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 42 · function

```
FCompressionMethodAndBias::FCompressionMethodAndBias(EConcertCompressionMethod InMethod,EConcertCompressionBias InBias)
```

AST · строки 42–46

```
43 Инициализирует — : Method(InMethod) ,Bias(InBias)
45 Пустое тело функции.
```

<a id="sym-145375"></a>

## FCompressionMethodAndBias::ToInt32

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 54 · function

```
uint32 FCompressionMethodAndBias::ToInt32() const
```

AST · строки 54–58

```
56 Объявляет — const uint32 CompressionMethodAndBias = static_cast<int32>(Method) | static_cast<int32>(Bias);
57 Возвращает CompressionMethodAndBias
```

<a id="sym-145376"></a>

## FCompressionMethodAndBias::FromInt32

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 61 · function

```
void FCompressionMethodAndBias::FromInt32(int32 InCompressionAndBias)
```

AST · строки 61–66

```
63 Записывает в Method значение static_cast<EConcertCompressionMethod>(InCompressionAndBias & (static_cast<int32>(EConcertCompressionMethod::Zlib) | static_cast<int32>(EConcertCompressionMethod::Oodle)))
64 Записывает в Bias значение static_cast<EConcertCompressionBias>(InCompressionAndBias & (static_cast<int32>(EConcertCompressionBias::Speed) | static_cast<int32>(EConcertCompressionBias::Size)))
65 Вызывает check(IsValid())
```

<a id="sym-145377"></a>

## FCompressionMethodAndBias::ToUint32

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 69 · function

```
uint32 FCompressionMethodAndBias::ToUint32() const
```

AST · строки 69–73

```
71 Объявляет — const uint32 CompressionMethodAndBias = static_cast<uint32>(Method) | static_cast<uint32>(Bias);
72 Возвращает CompressionMethodAndBias
```

<a id="sym-145378"></a>

## FCompressionMethodAndBias::FromUint32

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 76 · function

```
void FCompressionMethodAndBias::FromUint32(uint32 InCompressionAndBias)
```

AST · строки 76–81

```
78 Записывает в Method значение static_cast<EConcertCompressionMethod>(InCompressionAndBias & (static_cast<uint32>(EConcertCompressionMethod::Zlib) | static_cast<uint32>(EConcertCompressionMethod::Oodle)))
79 Записывает в Bias значение static_cast<EConcertCompressionBias>(InCompressionAndBias & (static_cast<uint32>(EConcertCompressionBias::Speed) | static_cast<uint32>(EConcertCompressionBias::Size)))
80 Вызывает check(IsValid())
```

<a id="sym-145379"></a>

## FCompressionMethodAndBias::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 83 · function

```
bool FCompressionMethodAndBias::IsValid()
```

AST · строки 83–92

```
85 Объявляет — const bool bMethodValid = (Method == EConcertCompressionMethod::Uncompressed || Method == EConcertCompressionMethod::Oodle || Method == EConcertCompressionMethod::Zlib);
88 Объявляет — const bool bBiasValid = ( Bias == EConcertCompressionBias::None || Bias == EConcertCompressionBias::Speed || Bias == EConcertCompressionBias::Size);
91 Возвращает bMethodValid && bBiasValid
```

<a id="sym-145380"></a>

## FCompressionMethodAndBias::ToUint32_Shifted

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 95 · function

```
uint32 FCompressionMethodAndBias::ToUint32_Shifted() const
```

AST · строки 95–99

```
97 Объявляет — const uint32 CompressionMethodAndBias = static_cast<uint8>(Method) | static_cast<uint8>(Bias);
98 Возвращает CompressionMethodAndBias << 8
```

<a id="sym-145381"></a>

## FCompressionMethodAndBias::FromUint32_Shifted

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 102 · function

```
void FCompressionMethodAndBias::FromUint32_Shifted(uint32 InSerializedDataVersion)
```

AST · строки 102–109

```
104 Объявляет — const uint32 CompressionAndBias = (InSerializedDataVersion >> 8);
106 Записывает в Method значение static_cast<EConcertCompressionMethod>(CompressionAndBias & (static_cast<uint32>(EConcertCompressionMethod::Zlib) | static_cast<uint32>(EConcertCompressionMethod::Oodle)))
107 Записывает в Bias значение static_cast<EConcertCompressionBias>(CompressionAndBias & (static_cast<uint32>(EConcertCompressionBias::Speed) | static_cast<uint32>(EConcertCompressionBias::Size)))
108 Вызывает check(IsValid())
```

<a id="sym-145382"></a>

## FConcertPackageAsyncDataStream::FConcertPackageAsyncDataStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 114 · function

```
FConcertPackageAsyncDataStream::FConcertPackageAsyncDataStream(const FConcertPackageDataStream & InStream,const FName & InPackageName)
```

AST · строки 114–120

```
115 Инициализирует — : CachedPackageName(InPackageName), PackageData(InStream.DataBlob->GetData(),InStream.DataBlob->Num())
119 Записывает в PackageStream значение {nullptr, InStream.DataSize, &PackageData}
```

<a id="sym-145383"></a>

## FDeferredLargePackageIOImpl::GetMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 135 · function

```
FAsyncDataStreamMap & FDeferredLargePackageIOImpl::GetMap()
```

Границы Ctags · строки 135–138

```
137 Возвращает DeferredLargePackageIO
```

<a id="sym-145384"></a>

## FDeferredLargePackageIOImpl::GetMap

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 140 · function

```
const FAsyncDataStreamMap & FDeferredLargePackageIOImpl::GetMap() const
```

Границы Ctags · строки 140–143

```
142 Возвращает DeferredLargePackageIO
```

<a id="sym-145385"></a>

## FDeferredLargePackageIOImpl::Clear

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 145 · function

```
void FDeferredLargePackageIOImpl::Clear()
```

AST · строки 145–148

```
147 Записывает в DeferredLargePackageIO значение {}
```

<a id="sym-145386"></a>

## UE::ConcertSyncCore::SyncDatabase::GetOnPackageSavedDelegate

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 153 · function

```
FOnPackageSaved & UE::ConcertSyncCore::SyncDatabase::GetOnPackageSavedDelegate()
```

Границы Ctags · строки 153–157

```
155 Объявляет — static FOnPackageSaved SavedDelegate;
156 Возвращает SavedDelegate
```

<a id="sym-145387"></a>

## FMemorySyncDbWriter::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 164 · function

```
FArchive & FMemorySyncDbWriter::operator <<(FSoftObjectPath & AssetPtr)
```

Границы Ctags · строки 164–168

```
166 Вызывает AssetPtr.SerializePath(*this)
167 Возвращает *this
```

<a id="sym-145388"></a>

## FMemorySyncDbReader::operator <<

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 176 · function

```
FArchive & FMemorySyncDbReader::operator <<(FSoftObjectPath & AssetPtr)
```

Границы Ctags · строки 176–180

```
178 Вызывает AssetPtr.SerializePath(*this)
179 Возвращает *this
```

<a id="sym-145389"></a>

## TransactionDataUtil::GetDataPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 186 · function

```
FString TransactionDataUtil::GetDataPath(const FString & InSessionPath)
```

AST · строки 186–189

```
188 Возвращает InSessionPath / TEXT("Transactions")
```

<a id="sym-145390"></a>

## TransactionDataUtil::GetDataFilename

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 191 · function

```
FString TransactionDataUtil::GetDataFilename(const int64 InIndex)
```

AST · строки 191–194

```
193 Возвращает FString::Printf(TEXT("%s/%s.utrans"), *LexToString(InIndex / BucketSize), *LexToString(InIndex))
```

<a id="sym-145391"></a>

## TransactionDataUtil::WriteTransactionData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 196 · function

```
bool TransactionDataUtil::WriteTransactionData(const FStructOnScope & InTransaction,TArray<uint8> & OutSerializedTransactionData)
```

AST · строки 196–208

```
198 Вызывает SCOPED_CONCERT_TRACE(ConcertSyncSessionDatabase_WriteTransactionData)
199 Объявляет — FMemorySyncDbWriter Ar(OutSerializedTransactionData);
201 Объявляет — const UScriptStruct* TransactionType = CastChecked<const UScriptStruct>(InTransaction.GetStruct());
203 Объявляет — FString TransactionTypeStr = TransactionType->GetPathName();
204 Операция — Ar << TransactionTypeStr
205 Вызывает const_cast<UScriptStruct*>(TransactionType)->SerializeItem(Ar, (void*)InTransaction.GetStructMemory(), nullptr)
207 Возвращает !Ar.IsError()
```

<a id="sym-145392"></a>

## TransactionDataUtil::WriteTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 210 · function

```
bool TransactionDataUtil::WriteTransaction(const FStructOnScope & InTransaction,TArray<uint8> & OutSerializedTransactionData)
```

AST · строки 210–255

```
212 Вызывает SCOPED_CONCERT_TRACE(ConcertSyncSessionDatabase_WriteTransaction)
213 Вызывает check(InTransaction.IsValid())
215 Объявляет — FMemorySyncDbWriter Ar(OutSerializedTransactionData);
218 Объявляет — uint32 SerializedDataVersion = DataVersion;
219 Вызывает Ar.SerializeIntPacked(SerializedDataVersion)
222 Объявляет — TArray<uint8> UncompressedTransaction;
223 Если (!WriteTransactionData(InTransaction, UncompressedTransaction))
225   Возвращает false
229 Объявляет — uint32 UncompressedTransactionSize = UncompressedTransaction.Num();
230 Вызывает Ar.SerializeIntPacked(UncompressedTransactionSize)
231 Если (UncompressedTransactionSize > 0)
233   Объявляет — FCompressionMethodAndBias MethodAndBias(UE::Concert::Compression::GetCompressionMethod(UncompressedTransactionSize), UE::Concert::Compression::GetConcertCompressionBias(UE::Concert::Compression::GetCompressionFlags()));
236   Объявляет — uint32 StoredFormat = MethodAndBias.ToUint32();
237   Вызывает Ar.SerializeIntPacked(StoredFormat)
238   Если (UE::Concert::Compression::DataIsCompressed(MethodAndBias.Method))
240     Вызывает Ar.SerializeCompressed(UncompressedTransaction.GetData(), UncompressedTransactionSize, UE::Concert::Compression::GetCompressionAlgorithm(MethodAndBias.Method), UE::Concert::Compression::GetCoreCompressionFlags(MethodAndBias.Bias))
244   Иначе
246     Вызывает Ar.Serialize(UncompressedTransaction.GetData(), UncompressedTransactionSize)
251 Объявляет — FGuid SerializedFooter = DataEntryFooter;
252 Операция — Ar << SerializedFooter
254 Возвращает !Ar.IsError()
```

<a id="sym-145393"></a>

## TransactionDataUtil::ReadTransactionData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 257 · function

```
bool TransactionDataUtil::ReadTransactionData(const TArray<uint8> & InSerializedTransactionData,FStructOnScope & OutTransaction)
```

AST · строки 257–288

```
259 Вызывает SCOPED_CONCERT_TRACE(ConcertSyncSessionDatabase_ReadTransactionData)
260 Объявляет — FMemorySyncDbReader Ar(InSerializedTransactionData);
263 Объявляет — UScriptStruct* TransactionType = nullptr;
265 Объявляет — FString TransactionTypeStr;
266 Операция — Ar << TransactionTypeStr
267 Записывает в TransactionType значение LoadObject<UScriptStruct>(nullptr, *TransactionTypeStr)
268 Если (!TransactionType)
270   Возвращает false
273 Если (OutTransaction.IsValid())
276   Если (TransactionType != OutTransaction.GetStruct())
278     Возвращает false
281 Иначе
283   Вызывает OutTransaction.Initialize(TransactionType)
285 Вызывает TransactionType->SerializeItem(Ar, OutTransaction.GetStructMemory(), nullptr)
287 Возвращает !Ar.IsError()
```

<a id="sym-145394"></a>

## TransactionDataUtil::ReadTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 290 · function

```
bool TransactionDataUtil::ReadTransaction(const TArray<uint8> & InSerializedTransactionData,FStructOnScope & OutTransaction)
```

AST · строки 290–354

```
292 Вызывает SCOPED_CONCERT_TRACE(ConcertSyncSessionDatabase_ReadTransaction)
293 Объявляет — FMemorySyncDbReader Ar(InSerializedTransactionData);
296 Объявляет — bool bParsedFooter = false;
298 Объявляет — const int64 SerializedTransactionSize = Ar.TotalSize();
299 Если (SerializedTransactionSize >= sizeof(FGuid))
301   Объявляет — FGuid SerializedFooter;
302   Вызывает Ar.Seek(SerializedTransactionSize - sizeof(FGuid))
303   Операция — Ar << SerializedFooter
304   Вызывает Ar.Seek(0)
305   Записывает в bParsedFooter значение SerializedFooter == DataEntryFooter
308 Если (!bParsedFooter)
310   Возвращает false
314 Объявляет — uint32 SerializedDataVersion = 0;
315 Вызывает Ar.SerializeIntPacked(SerializedDataVersion)
318 Объявляет — uint32 UncompressedTransactionSize = 0;
319 Вызывает Ar.SerializeIntPacked(UncompressedTransactionSize)
320 Объявляет — TArray<uint8> UncompressedTransaction;
321 Вызывает UncompressedTransaction.AddZeroed(UncompressedTransactionSize)
323 Если (UncompressedTransactionSize > 0)
326   Объявляет — FCompressionMethodAndBias Format(EConcertCompressionMethod::Zlib, EConcertCompressionBias::None);
327   Если (SerializedDataVersion > 1)
329     Объявляет — uint32 SerializedDataFormat = 0;
330     Вызывает Ar.SerializeIntPacked(SerializedDataFormat)
332     Вызывает Format.FromUint32(SerializedDataFormat)
335   Если (UE::Concert::Compression::DataIsCompressed(Format.Method))
337     Вызывает Ar.SerializeCompressed(UncompressedTransaction.GetData(), UncompressedTransactionSize, UE::Concert::Compression::GetCompressionAlgorithm(Format.Method), UE::Concert::Compression::GetCoreCompressionFlags(Format.Bias))
341   Иначе
343     Вызывает Ar.Serialize(UncompressedTransaction.GetData(), UncompressedTransactionSize)
348 Если (!ReadTransactionData(UncompressedTransaction, OutTransaction))
350   Возвращает false
353 Возвращает !Ar.IsError()
```

<a id="sym-145395"></a>

## PackageDataUtil::ShouldCachePackageBlob

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 375 · function

```
bool PackageDataUtil::ShouldCachePackageBlob(uint64 PackageBlobSize)
```

Результат определяет оператор <= для левого операнда PackageBlobSize и правого операнда MaxPackageBlobSizeForCaching.

AST · строки 375–378

```
377 Возвращает PackageBlobSize <= MaxPackageBlobSizeForCaching
```

<a id="sym-145396"></a>

## PackageDataUtil::WritePackageBlobVersionInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 381 · function

```
void PackageDataUtil::WritePackageBlobVersionInfo(FArchive & Ar,FCompressionMethodAndBias InCompressionMethodAndBias)
```

AST · строки 381–388

```
383 Вызывает check(Ar.IsSaving() && Ar.Tell() == 0)
386 Объявляет — uint32 SerializedDataVersion = static_cast<uint32>(PackageDataUtil::DataVersion) | InCompressionMethodAndBias.ToUint32_Shifted();
387 Вызывает Ar.SerializeIntPacked(SerializedDataVersion)
```

<a id="sym-145397"></a>

## PackageDataUtil::ParsePackageDataFormat

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 392 · function

```
FCompressionMethodAndBias PackageDataUtil::ParsePackageDataFormat(FArchive & Ar)
```

AST · строки 392–409

```
394 Вызывает check(Ar.IsLoading() && Ar.Tell() == 0)
396 Объявляет — uint32 SerializedDataVersion = 0;
397 Вызывает Ar.SerializeIntPacked(SerializedDataVersion)
398 Объявляет — uint8 ExtractedDataVersion = static_cast<uint8>(SerializedDataVersion & 0xFF);
399 Если (ExtractedDataVersion == 1)
402   Возвращает FCompressionMethodAndBias(EConcertCompressionMethod::Zlib, EConcertCompressionBias::None)
406 Объявляет — FCompressionMethodAndBias MethodAndBias;
407 Вызывает MethodAndBias.FromUint32_Shifted(SerializedDataVersion & 0xFFFFFF00)
408 Возвращает MethodAndBias
```

<a id="sym-145398"></a>

## PackageDataUtil::GetDataPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 411 · function

```
FString PackageDataUtil::GetDataPath(const FString & InSessionPath)
```

AST · строки 411–414

```
413 Возвращает InSessionPath / TEXT("Packages")
```

<a id="sym-145399"></a>

## PackageDataUtil::GetDataFilename

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 416 · function

```
FString PackageDataUtil::GetDataFilename(const FString InPackageName,const int64 InRevision)
```

AST · строки 416–419

```
418 Возвращает FString::Printf(TEXT("%s_%s.upackage"), *InPackageName.ToLower(), *LexToString(InRevision))
```

<a id="sym-145400"></a>

## PackageDataUtil::GetDataFilename

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 421 · function

```
FString PackageDataUtil::GetDataFilename(const FName InPackageName,const int64 InRevision)
```

AST · строки 421–424

```
423 Возвращает GetDataFilename(InPackageName.ToString(), InRevision)
```

<a id="sym-145401"></a>

## PackageDataUtil::WritePackageHeader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 427 · function

```
void PackageDataUtil::WritePackageHeader(FArchive & Ar,EConcertCompressionMethod CompressionMethod,EConcertCompressionBias CompressionBias)
```

AST · строки 427–440

```
430 Объявляет — FCompressionMethodAndBias PackageDataFormat(CompressionMethod, CompressionBias);
431 Вызывает WritePackageBlobVersionInfo(Ar, PackageDataFormat)
434 Объявляет — int64 PackageDataOffsetPlaceholderPos = Ar.Tell();
435 Объявляет — int64 PackageDataOffsetPlaceholder = 0;
436 Операция — Ar << PackageDataOffsetPlaceholder
437 Объявляет — int64 PackageDataOffset = Ar.Tell();
438 Вызывает Ar.Seek(PackageDataOffsetPlaceholderPos)
439 Операция — Ar << PackageDataOffset
```

<a id="sym-145402"></a>

## PackageDataUtil::ReadPackageHeader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 443 · function

```
TTuple<FCompressionMethodAndBias,int64> PackageDataUtil::ReadPackageHeader(FArchive & Ar)
```

AST · строки 443–452

```
446 Объявляет — FCompressionMethodAndBias PackageDataFormat = ParsePackageDataFormat(Ar);
449 Объявляет — int64 PackageDataOffset = 0;
450 Операция — Ar << PackageDataOffset
451 Возвращает MakeTuple(PackageDataFormat, PackageDataOffset)
```

<a id="sym-145403"></a>

## PackageDataUtil::WritePackageFooter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 455 · function

```
void PackageDataUtil::WritePackageFooter(FArchive & Ar)
```

AST · строки 455–459

```
457 Объявляет — FGuid SerializedFooter = EntryFooter;
458 Операция — Ar << SerializedFooter
```

<a id="sym-145404"></a>

## PackageDataUtil::HasValidPackageFooter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 462 · function

```
bool PackageDataUtil::HasValidPackageFooter(FArchive & Ar)
```

AST · строки 462–475

```
465 Объявляет — const int64 SerializedPackageSize = Ar.TotalSize();
466 Если (SerializedPackageSize >= sizeof(FGuid))
468   Объявляет — FGuid SerializedFooter;
469   Вызывает Ar.Seek(SerializedPackageSize - sizeof(FGuid))
470   Операция — Ar << SerializedFooter
471   Вызывает Ar.Seek(0)
472   Возвращает SerializedFooter == EntryFooter
474 Возвращает false
```

<a id="sym-145405"></a>

## PackageDataUtil::EstimatePackageBlobMetaDataSize

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 477 · function

```
int64 PackageDataUtil::EstimatePackageBlobMetaDataSize()
```

AST · строки 477–481

```
480 Возвращает sizeof(uint32) + sizeof(int64) + sizeof(FGuid)
```

<a id="sym-145406"></a>

## PackageDataUtil::WillUseMemoryWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 483 · function

```
bool PackageDataUtil::WillUseMemoryWriter(int64 DataSize)
```

AST · строки 483–488

```
485 Объявляет — using namespace UE::Concert::Compression;
486 Возвращает DataSize > 0 && (DataIsCompressed(GetCompressionMethod(DataSize)) || ShouldCachePackageBlob(DataSize + PackageDataUtil::EstimatePackageBlobMetaDataSize()))
```

<a id="sym-145407"></a>

## PackageDataUtil::WritePackageCompressed

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 490 · function

```
void PackageDataUtil::WritePackageCompressed(FConcertPackageDataStream & PackageDataStream,FArchive & DstAr,FCompressionMethodAndBias DataFormat)
```

AST · строки 490–514

```
492 Вызывает check(PackageDataStream.DataSize > 0)
495 Объявляет — uint32 UncompressedPackageSize = PackageDataStream.DataSize;
496 Вызывает DstAr.SerializeIntPacked(UncompressedPackageSize)
497 Вызывает check(static_cast<uint64>(UncompressedPackageSize) <= TNumericLimits<TArray<uint8>::SizeType>::Max())
499 Если (PackageDataStream.DataBlob)
501   Вызывает DstAr.SerializeCompressed(const_cast<uint8*>(PackageDataStream.DataBlob->GetData()), UncompressedPackageSize, UE::Concert::Compression::GetCompressionAlgorithm(DataFormat.Method), UE::Concert::Compression::GetCoreCompressionFlags(DataFormat.Bias))
505 Иначе
507   Объявляет — TArray<uint8> UncompressedPackageData;
508   Вызывает UncompressedPackageData.AddUninitialized(UncompressedPackageSize)
509   Вызывает PackageDataStream.DataAr->Serialize(UncompressedPackageData.GetData(), UncompressedPackageSize)
510   Вызывает DstAr.SerializeCompressed(const_cast<uint8*>(UncompressedPackageData.GetData()), UncompressedPackageSize, UE::Concert::Compression::GetCompressionAlgorithm(DataFormat.Method), UE::Concert::Compression::GetCoreCompressionFlags(DataFormat.Bias))
```

<a id="sym-145408"></a>

## PackageDataUtil::WritePackageUncompressed

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 516 · function

```
void PackageDataUtil::WritePackageUncompressed(FConcertPackageDataStream & PackageDataStream,FArchive & DstAr)
```

AST · строки 516–529

```
519 Операция — DstAr << PackageDataStream.DataSize
521 Если (PackageDataStream.DataSize > 0)
524   Если (!ConcertUtil::Copy(DstAr, *PackageDataStream.DataAr, PackageDataStream.DataSize))
526     Вызывает UE_LOGF(LogConcert, Error, "Failed copy package data stream to destination.")
```

<a id="sym-145409"></a>

## PackageDataUtil::WritePackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 531 · function

```
WritePackageResult PackageDataUtil::WritePackage(FConcertPackageDataStream & PackageDataStream,FArchive * DstAr)
```

AST · строки 531–568

```
533 Вызывает SCOPED_CONCERT_TRACE(ConcertSyncSessionDatabase_WritePackage)
535 Объявляет — WritePackageResult OutResult;
536 Объявляет — FMemorySyncDbWriter MemWriter(OutResult.CacheData);
538 Объявляет — EConcertCompressionMethod CompressionMethod = UE::Concert::Compression::GetCompressionMethod(PackageDataStream.DataSize);
539 Объявляет — EConcertCompressionBias CompressionBias = UE::Concert::Compression::GetConcertCompressionBias(UE::Concert::Compression::GetCompressionFlags());
541 Если (WillUseMemoryWriter(PackageDataStream.DataSize))
543   Записывает в DstAr значение &MemWriter
546 Вызывает check(DstAr && DstAr->IsSaving() && DstAr->Tell() == 0)
549 Вызывает check(PackageDataStream.DataAr == nullptr || PackageDataStream.DataAr->IsLoading())
552 Вызывает check(PackageDataStream.DataAr != nullptr || (PackageDataStream.DataAr == nullptr && PackageDataStream.DataSize == 0 && PackageDataStream.DataBlob == nullptr))
554 Вызывает WritePackageHeader(*DstAr, CompressionMethod, CompressionBias)
555 Если (UE::Concert::Compression::DataIsCompressed(CompressionMethod))
557   Вызывает WritePackageCompressed(PackageDataStream, *DstAr, FCompressionMethodAndBias(CompressionMethod, CompressionBias))
558   Записывает в OutResult.bShouldCache значение ShouldCachePackageBlob(OutResult.CacheData.Num())
560 Иначе
562   Вызывает WritePackageUncompressed(PackageDataStream, *DstAr)
563   Записывает в OutResult.bShouldCache значение ShouldCachePackageBlob(PackageDataStream.DataSize)
565 Вызывает WritePackageFooter(*DstAr)
567 Возвращает OutResult
```

<a id="sym-145410"></a>

## PackageDataUtil::ExtractPackageData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 571 · function

```
bool PackageDataUtil::ExtractPackageData(FArchive & PackageBlobAr,const TFunctionRef<void (FConcertPackageDataStream &)> & PackageDataStreamFallbackFn)
```

AST · строки 571–624

```
574 Если (!HasValidPackageFooter(PackageBlobAr))
576   Возвращает false
580 Объявляет — TTuple<FCompressionMethodAndBias, int64> Header = ReadPackageHeader(PackageBlobAr);
581 Объявляет — FCompressionMethodAndBias PackageFormat = Header.Get<0>();
582 Объявляет — int64 PackageDataOffset = Header.Get<1>();
585 Вызывает PackageBlobAr.Seek(PackageDataOffset)
588 Если (UE::Concert::Compression::DataIsCompressed(PackageFormat.Method))
591   Объявляет — uint32 UncompressedPackageSize = 0;
592   Вызывает PackageBlobAr.SerializeIntPacked(UncompressedPackageSize)
593   Вызывает check(static_cast<uint64>(UncompressedPackageSize) <= TNumericLimits<TArray<uint8>::SizeType>::Max())
596   Объявляет — TArray<uint8> DecompressedData;
597   Если (UncompressedPackageSize > 0)
599     Вызывает DecompressedData.AddUninitialized(UncompressedPackageSize)
600     Вызывает PackageBlobAr.SerializeCompressed(DecompressedData.GetData(), UncompressedPackageSize, UE::Concert::Compression::GetCompressionAlgorithm(PackageFormat.Method), UE::Concert::Compression::GetCoreCompressionFlags(PackageFormat.Bias))
606   Объявляет — FMemorySyncDbReader DataAr(DecompressedData);
607   Объявляет — FConcertPackageDataStream PackageDataStream{ &DataAr, UncompressedPackageSize, &DecompressedData };
608   Вызывает PackageDataStreamFallbackFn(PackageDataStream)
610 Иначе
612   Вызывает check(UE::Concert::Compression::DataIsUncompressed(PackageFormat.Method))
615   Объявляет — int64 PackageDataSize = 0;
616   Операция — PackageBlobAr << PackageDataSize
619   Объявляет — FConcertPackageDataStream PackageDataStream{ &PackageBlobAr, PackageDataSize, nullptr };
620   Вызывает PackageDataStreamFallbackFn(PackageDataStream)
623 Возвращает !PackageBlobAr.IsError()
```

<a id="sym-145411"></a>

## PackageDataUtil::ExtractPackageData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 626 · function

```
bool PackageDataUtil::ExtractPackageData(const TArray<uint8> & InPackageBlob,const TFunctionRef<void (FConcertPackageDataStream &)> & PackageDataStreamFallbackFn)
```

AST · строки 626–631

```
628 Вызывает SCOPED_CONCERT_TRACE(ConcertSyncSessionDatabase_ExtreactPackageData)
629 Объявляет — FMemorySyncDbReader PackageBlobAr(InPackageBlob);
630 Возвращает ExtractPackageData(PackageBlobAr, PackageDataStreamFallbackFn)
```

<a id="sym-145412"></a>

## PackageDataUtil::ExtractPackageData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 633 · function

```
bool PackageDataUtil::ExtractPackageData(const FString & InPackageBlobPathname,const TFunctionRef<void (FConcertPackageDataStream &)> & PackageDataStreamFallbackFn)
```

AST · строки 633–637

```
635 Объявляет — TUniquePtr<FArchive> PackageBlobAr(IFileManager::Get().CreateFileReader(*InPackageBlobPathname));
636 Возвращает PackageBlobAr ? ExtractPackageData(*PackageBlobAr, PackageDataStreamFallbackFn) : false
```

<a id="sym-145413"></a>

## PackageDataUtil::SetSerializedPayloadFlags

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 640 · function

```
void PackageDataUtil::SetSerializedPayloadFlags(SerializedDataT & Data,int32 Flags)
```

AST · строки 640–647

```
642 Объявляет — FCompressionMethodAndBias Converted;
643 Вызывает Converted.FromInt32(Flags)
645 Записывает в Data.PayloadCompressionMethod значение Converted.Method
646 Записывает в Data.PayloadCompressionBias значение Converted.Bias
```

<a id="sym-145414"></a>

## PackageDataUtil::ConvertSerializedPayloadFlagsToInt32

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 650 · function

```
int32 PackageDataUtil::ConvertSerializedPayloadFlagsToInt32(const SerializedDataT & Data)
```

AST · строки 650–654

```
652 Объявляет — FCompressionMethodAndBias MethodAndBias(Data.PayloadCompressionMethod, Data.PayloadCompressionBias);
653 Возвращает MethodAndBias.ToInt32()
```

<a id="sym-145415"></a>

## FConcertSyncSessionDatabaseStatements::FConcertSyncSessionDatabaseStatements

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 675 · function

```
FConcertSyncSessionDatabaseStatements::FConcertSyncSessionDatabaseStatements(FSQLiteDatabase & InDatabase)
```

AST · строки 675–679

```
676 Инициализирует — : Database(InDatabase)
678 Вызывает check(Database.IsValid())
```

<a id="sym-145416"></a>

## FConcertSyncSessionDatabaseStatements::CreatePreparedStatements

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 681 · function

```
bool FConcertSyncSessionDatabaseStatements::CreatePreparedStatements()
```

AST · строки 681–773

```
683 Вызывает check(Database.IsValid())
685 Операция — #define PREPARE_STATEMENT(VAR) \ (VAR) = Database.PrepareStatement<decltype(VAR)>(ESQLitePreparedStatementFlags::Persistent); \ if (!(VAR).IsValid()) { return false; }
689 Вызывает PREPARE_STATEMENT(Statement_BeginTransaction)
690 Вызывает PREPARE_STATEMENT(Statement_CommitTransaction)
691 Вызывает PREPARE_STATEMENT(Statement_RollbackTransaction)
693 Вызывает PREPARE_STATEMENT(Statement_AddObjectPathName)
694 Вызывает PREPARE_STATEMENT(Statement_GetObjectPathName)
695 Вызывает PREPARE_STATEMENT(Statement_GetObjectNameId)
697 Вызывает PREPARE_STATEMENT(Statement_AddPackageName)
698 Вызывает PREPARE_STATEMENT(Statement_GetPackageName)
699 Вызывает PREPARE_STATEMENT(Statement_GetPackageNameId)
701 Вызывает PREPARE_STATEMENT(Statement_GetPersistEventId)
702 Вызывает PREPARE_STATEMENT(Statement_AddPersistEvent)
704 Вызывает PREPARE_STATEMENT(Statement_SetEndpointData)
705 Вызывает PREPARE_STATEMENT(Statement_GetEndpointDataForId)
706 Вызывает PREPARE_STATEMENT(Statement_GetAllEndpointData)
707 Вызывает PREPARE_STATEMENT(Statement_GetAllEndpointIds)
709 Вызывает PREPARE_STATEMENT(Statement_AddConnectionEvent)
710 Вызывает PREPARE_STATEMENT(Statement_SetConnectionEvent)
711 Вызывает PREPARE_STATEMENT(Statement_GetConnectionEventForId)
713 Вызывает PREPARE_STATEMENT(Statement_AddLockEvent)
714 Вызывает PREPARE_STATEMENT(Statement_SetLockEvent)
715 Вызывает PREPARE_STATEMENT(Statement_GetLockEventForId)
717 Вызывает PREPARE_STATEMENT(Statement_SetTransactionEvent)
718 Вызывает PREPARE_STATEMENT(Statement_GetTransactionEventForId)
719 Вызывает PREPARE_STATEMENT(Statement_GetTransactionMaxEventId)
721 Вызывает PREPARE_STATEMENT(Statement_SetPackageEvent)
722 Вызывает PREPARE_STATEMENT(Statement_GetPackageEventForId)
723 Вызывает PREPARE_STATEMENT(Statement_GetPackageNameIdAndRevisonForId)
724 Вызывает PREPARE_STATEMENT(Statement_GetUniquePackageNameIdsForPackageEvents)
725 Вызывает PREPARE_STATEMENT(Statement_GetPackageMaxEventId)
726 Вызывает PREPARE_STATEMENT(Statement_GetPackageDataForRevision)
727 Вызывает PREPARE_STATEMENT(Statement_GetPackageHeadEventId)
728 Вызывает PREPARE_STATEMENT(Statement_GetPackageHeadEventIdAndTransactionIdAtSave)
729 Вызывает PREPARE_STATEMENT(Statement_GetMaxPackageEventIdAndTransactionEventIdAtSavePerPackageNameId)
730 Вызывает PREPARE_STATEMENT(Statement_GetPackageHeadRevison)
731 Вызывает PREPARE_STATEMENT(Statement_GetPackageTransactionEventIdAtLastSave)
733 Вызывает PREPARE_STATEMENT(Statement_AddReplicationData)
734 Вызывает PREPARE_STATEMENT(Statement_SetReplicationData)
735 Вызывает PREPARE_STATEMENT(Statement_GetReplicationEventForId)
736 Вызывает PREPARE_STATEMENT(Statement_GetReplicationMaxEventIdByClientAndType)
738 Вызывает PREPARE_STATEMENT(Statement_AddActivityData)
739 Вызывает PREPARE_STATEMENT(Statement_SetActivityData)
740 Вызывает PREPARE_STATEMENT(Statement_GetActivityDataForId)
741 Вызывает PREPARE_STATEMENT(Statement_GetActivityDataForEvent)
742 Вызывает PREPARE_STATEMENT(Statement_GetActivityEventTypeForId)
743 Вызывает PREPARE_STATEMENT(Statement_GetAllActivityData)
744 Вызывает PREPARE_STATEMENT(Statement_GetAllActivityDataForEventType)
745 Вызывает PREPARE_STATEMENT(Statement_GetActivityDataInRange)
746 Вызывает PREPARE_STATEMENT(Statement_GetAllActivityIdAndEventTypes)
747 Вызывает PREPARE_STATEMENT(Statement_GetActivityIdAndEventTypesInRange)
748 Вызывает PREPARE_STATEMENT(Statement_GetActivityIdWithEventTypesAndFlagsInRange)
749 Вызывает PREPARE_STATEMENT(Statement_GetActivityMaxId)
751 Вызывает PREPARE_STATEMENT(Statement_IgnoreActivity)
752 Вызывает PREPARE_STATEMENT(Statement_PerceiveActivity)
753 Вызывает PREPARE_STATEMENT(Statement_IsActivityIgnored)
755 Вызывает PREPARE_STATEMENT(Statement_MapObjectNameIdToLockEventId)
756 Вызывает PREPARE_STATEMENT(Statement_UnmapObjectNameIdsForLockEventId)
757 Вызывает PREPARE_STATEMENT(Statement_GetLockEventIdsForObjectNameId)
758 Вызывает PREPARE_STATEMENT(Statement_GetObjectNameIdsForLockEventId)
760 Вызывает PREPARE_STATEMENT(Statement_MapPackageNameIdToTransactionEventId)
761 Вызывает PREPARE_STATEMENT(Statement_UnmapPackageNameIdsForTransactionEventId)
762 Вызывает PREPARE_STATEMENT(Statement_GetTransactionEventIdsInRangeForPackageNameId)
763 Вызывает PREPARE_STATEMENT(Statement_GetPackageNameIdsMaxTransactionId)
764 Вызывает PREPARE_STATEMENT(Statement_GetPackageNameIdsWithTransactions)
765 Вызывает PREPARE_STATEMENT(Statement_GetPackageNameIdsForTransactionEventId)
767 Вызывает PREPARE_STATEMENT(Statement_MapObjectNameIdToTransactionEventId)
768 Вызывает PREPARE_STATEMENT(Statement_UnmapObjectNameIdsForTransactionEventId)
770 Операция — #undef PREPARE_STATEMENT
772 Возвращает true
```

<a id="sym-145417"></a>

## FConcertSyncSessionDatabaseStatements::BeginTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 782 · function

```
bool FConcertSyncSessionDatabaseStatements::BeginTransaction()
```

Возвращает результат Statement_BeginTransaction.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–785

```
784 Возвращает Statement_BeginTransaction.Execute()
```

<a id="sym-145418"></a>

## FConcertSyncSessionDatabaseStatements::CommitTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 790 · function

```
bool FConcertSyncSessionDatabaseStatements::CommitTransaction()
```

Возвращает результат Statement_CommitTransaction.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 790–793

```
792 Возвращает Statement_CommitTransaction.Execute()
```

<a id="sym-145419"></a>

## FConcertSyncSessionDatabaseStatements::RollbackTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 798 · function

```
bool FConcertSyncSessionDatabaseStatements::RollbackTransaction()
```

Возвращает результат Statement_RollbackTransaction.Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает Statement_RollbackTransaction.Execute()
```

<a id="sym-145420"></a>

## FConcertSyncSessionDatabaseStatements::AddObjectPathName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 810 · function

```
bool FConcertSyncSessionDatabaseStatements::AddObjectPathName(const FName InObjectPathName,int64 & OutObjectNameId)
```

AST · строки 810–818

```
812 Если (Statement_AddObjectPathName.BindAndExecute(InObjectPathName))
814   Записывает в OutObjectNameId значение Database.GetLastInsertRowId()
815   Возвращает true
817 Возвращает false
```

<a id="sym-145421"></a>

## FConcertSyncSessionDatabaseStatements::GetObjectPathName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 823 · function

```
bool FConcertSyncSessionDatabaseStatements::GetObjectPathName(const int64 InObjectNameId,FName & OutObjectPathName)
```

Возвращает результат Statement_GetObjectPathName.BindAndExecuteSingle с аргументами InObjectNameId, OutObjectPathName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 823–826

```
825 Возвращает Statement_GetObjectPathName.BindAndExecuteSingle(InObjectNameId, OutObjectPathName)
```

<a id="sym-145422"></a>

## FConcertSyncSessionDatabaseStatements::GetObjectNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 831 · function

```
bool FConcertSyncSessionDatabaseStatements::GetObjectNameId(const FName InObjectPathName,int64 & OutObjectNameId)
```

Возвращает результат Statement_GetObjectNameId.BindAndExecuteSingle с аргументами InObjectPathName, OutObjectNameId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–834

```
833 Возвращает Statement_GetObjectNameId.BindAndExecuteSingle(InObjectPathName, OutObjectNameId)
```

<a id="sym-145423"></a>

## FConcertSyncSessionDatabaseStatements::AddPackageName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 843 · function

```
bool FConcertSyncSessionDatabaseStatements::AddPackageName(const FName InPackageName,int64 & OutPackageNameId)
```

AST · строки 843–851

```
845 Если (Statement_AddPackageName.BindAndExecute(InPackageName))
847   Записывает в OutPackageNameId значение Database.GetLastInsertRowId()
848   Возвращает true
850 Возвращает false
```

<a id="sym-145424"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 856 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageName(const int64 InPackageNameId,FName & OutPackageName)
```

Возвращает результат Statement_GetPackageName.BindAndExecuteSingle с аргументами InPackageNameId, OutPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–859

```
858 Возвращает Statement_GetPackageName.BindAndExecuteSingle(InPackageNameId, OutPackageName)
```

<a id="sym-145425"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 864 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageNameId(const FName InPackageName,int64 & OutPackageNameId)
```

Возвращает результат Statement_GetPackageNameId.BindAndExecuteSingle с аргументами InPackageName, OutPackageNameId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–867

```
866 Возвращает Statement_GetPackageNameId.BindAndExecuteSingle(InPackageName, OutPackageNameId)
```

<a id="sym-145426"></a>

## FConcertSyncSessionDatabaseStatements::GetPersistEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 876 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPersistEventId(int64 InPackageEventId,int64 & OutPersistEventId,int64 & OutTransactionEventIdAtPersist)
```

Возвращает результат Statement_GetPersistEventId.BindAndExecuteSingle с аргументами InPackageEventId, OutPersistEventId, OutTransactionEventIdAtPersist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–879

```
878 Возвращает Statement_GetPersistEventId.BindAndExecuteSingle(InPackageEventId, OutPersistEventId, OutTransactionEventIdAtPersist)
```

<a id="sym-145427"></a>

## FConcertSyncSessionDatabaseStatements::AddPersistEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 884 · function

```
bool FConcertSyncSessionDatabaseStatements::AddPersistEvent(int64 InPackageEventId,int64 InTransactionEventIdAtPersist,int64 & OutPersistEventId)
```

AST · строки 884–892

```
886 Если (Statement_AddPersistEvent.BindAndExecute(InPackageEventId, InTransactionEventIdAtPersist))
888   Записывает в OutPersistEventId значение Database.GetLastInsertRowId()
889   Возвращает true
891 Возвращает false
```

<a id="sym-145428"></a>

## FConcertSyncSessionDatabaseStatements::SetEndpointData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 901 · function

```
bool FConcertSyncSessionDatabaseStatements::SetEndpointData(const FGuid & InEndpointId,const FConcertClientInfo & InClientInfo)
```

AST · строки 901–908

```
903 Объявляет — FConcertSessionSerializedPayload ClientInfoPayload(EConcertPayloadSerializationMethod::Cbor);
904 Вызывает verify(ClientInfoPayload.SetTypedPayload(InClientInfo))
905 Возвращает Statement_SetEndpointData.BindAndExecute(InEndpointId, InClientInfo.UserName, PackageDataUtil::ConvertSerializedPayloadFlagsToInt32(ClientInfoPayload), ClientInfoPayload.PayloadSize, ClientInfoPayload.PayloadBytes.Bytes)
```

<a id="sym-145429"></a>

## FConcertSyncSessionDatabaseStatements::GetEndpointDataForId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 913 · function

```
bool FConcertSyncSessionDatabaseStatements::GetEndpointDataForId(const FGuid & InEndpointId,FConcertClientInfo & OutClientInfo)
```

AST · строки 913–925

```
915 Объявляет — FConcertSessionSerializedPayload ClientInfoPayload(EConcertPayloadSerializationMethod::Cbor);
916 Записывает в ClientInfoPayload.PayloadTypeName значение *FConcertClientInfo::StaticStruct()->GetPathName()
917 Объявляет — int32 ClientInfoFlags = 0;
918 Если (Statement_GetEndpointDataForId.BindAndExecuteSingle(InEndpointId, ClientInfoFlags, ClientInfoPayload.PayloadSize, ClientInfoPayload.PayloadBytes.Bytes))
920   Вызывает PackageDataUtil::SetSerializedPayloadFlags(ClientInfoPayload, ClientInfoFlags)
921   Вызывает verify(ClientInfoPayload.GetTypedPayload(OutClientInfo))
922   Возвращает true
924 Возвращает false
```

<a id="sym-145430"></a>

## FConcertSyncSessionDatabaseStatements::GetAllEndpointData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 930 · function

```
bool FConcertSyncSessionDatabaseStatements::GetAllEndpointData(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (const FGuid &,FConcertClientInfo &&)> InCallback)
```

AST · строки 930–947

```
932 Объявляет — FConcertSessionSerializedPayload ClientInfoPayload(EConcertPayloadSerializationMethod::Cbor);
933 Записывает в ClientInfoPayload.PayloadTypeName значение *FConcertClientInfo::StaticStruct()->GetPathName()
934 Возвращает Statement_GetAllEndpointData.Execute([&ClientInfoPayload, &InCallback](const FGetAllEndpointData& InStatement) { FGuid EndpointId; int32 ClientInfoFlags = 0; if (InStatement.GetColumnValues(EndpointId, ClientInfoFlags, ClientInfoPayload.PayloadSize, ClientInfoPayload.PayloadBytes.Bytes)) { FConcertClientInfo ClientInfo; PackageDataUtil::SetSerializedPayloadFlags( ClientInfoPayload, ClientInfoFlags ); verify(ClientInfoPayload.GetTypedPayload(ClientInfo)); return InCallback(EndpointId, MoveTemp(ClientInfo)); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145431"></a>

## FConcertSyncSessionDatabaseStatements::GetAllEndpointData::__anonde4134670102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 935 · function

```
FConcertSyncSessionDatabaseStatements::GetAllEndpointData::__anonde4134670102(const FGetAllEndpointData& InStatement)
```

Лямбда AST · строки 935–946

```
934 Захват лямбды — [&ClientInfoPayload, &InCallback]
936 Объявляет — FGuid EndpointId;
937 Объявляет — int32 ClientInfoFlags = 0;
938 Если (InStatement.GetColumnValues(EndpointId, ClientInfoFlags, ClientInfoPayload.PayloadSize, ClientInfoPayload.PayloadBytes.Bytes))
940   Объявляет — FConcertClientInfo ClientInfo;
941   Вызывает PackageDataUtil::SetSerializedPayloadFlags( ClientInfoPayload, ClientInfoFlags )
942   Вызывает verify(ClientInfoPayload.GetTypedPayload(ClientInfo))
943   Возвращает InCallback(EndpointId, MoveTemp(ClientInfo))
945 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145432"></a>

## FConcertSyncSessionDatabaseStatements::GetAllEndpointIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 952 · function

```
bool FConcertSyncSessionDatabaseStatements::GetAllEndpointIds(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (const FGuid &)> InCallback)
```

AST · строки 952–963

```
954 Возвращает Statement_GetAllEndpointIds.Execute([&InCallback](const FGetAllEndpointIds& InStatement) { FGuid EndpointId; if (InStatement.GetColumnValues(EndpointId)) { return InCallback(EndpointId); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145433"></a>

## FConcertSyncSessionDatabaseStatements::GetAllEndpointIds::__anonde4134670202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 955 · function

```
FConcertSyncSessionDatabaseStatements::GetAllEndpointIds::__anonde4134670202(const FGetAllEndpointIds& InStatement)
```

Лямбда AST · строки 955–962

```
954 Захват лямбды — [&InCallback]
956 Объявляет — FGuid EndpointId;
957 Если (InStatement.GetColumnValues(EndpointId))
959   Возвращает InCallback(EndpointId)
961 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145434"></a>

## FConcertSyncSessionDatabaseStatements::AddConnectionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 972 · function

```
bool FConcertSyncSessionDatabaseStatements::AddConnectionEvent(const EConcertSyncConnectionEventType InConnectionEventType,int64 & OutConnectionEventId)
```

AST · строки 972–980

```
974 Если (Statement_AddConnectionEvent.BindAndExecute(InConnectionEventType))
976   Записывает в OutConnectionEventId значение Database.GetLastInsertRowId()
977   Возвращает true
979 Возвращает false
```

<a id="sym-145435"></a>

## FConcertSyncSessionDatabaseStatements::SetConnectionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 985 · function

```
bool FConcertSyncSessionDatabaseStatements::SetConnectionEvent(const int64 InConnectionEventId,const EConcertSyncConnectionEventType InConnectionEventType)
```

Возвращает результат Statement_SetConnectionEvent.BindAndExecute с аргументами InConnectionEventId, InConnectionEventType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–988

```
987 Возвращает Statement_SetConnectionEvent.BindAndExecute(InConnectionEventId, InConnectionEventType)
```

<a id="sym-145436"></a>

## FConcertSyncSessionDatabaseStatements::GetConnectionEventForId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 993 · function

```
bool FConcertSyncSessionDatabaseStatements::GetConnectionEventForId(const int64 InConnectionEventId,EConcertSyncConnectionEventType & OutConnectionEventType)
```

Возвращает результат Statement_GetConnectionEventForId.BindAndExecuteSingle с аргументами InConnectionEventId, OutConnectionEventType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–996

```
995 Возвращает Statement_GetConnectionEventForId.BindAndExecuteSingle(InConnectionEventId, OutConnectionEventType)
```

<a id="sym-145437"></a>

## FConcertSyncSessionDatabaseStatements::AddLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1005 · function

```
bool FConcertSyncSessionDatabaseStatements::AddLockEvent(const EConcertSyncLockEventType InLockEventType,int64 & OutLockEventId)
```

AST · строки 1005–1013

```
1007 Если (Statement_AddLockEvent.BindAndExecute(InLockEventType))
1009   Записывает в OutLockEventId значение Database.GetLastInsertRowId()
1010   Возвращает true
1012 Возвращает false
```

<a id="sym-145438"></a>

## FConcertSyncSessionDatabaseStatements::SetLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1018 · function

```
bool FConcertSyncSessionDatabaseStatements::SetLockEvent(const int64 InLockEventId,const EConcertSyncLockEventType InLockEventType)
```

Возвращает результат Statement_SetLockEvent.BindAndExecute с аргументами InLockEventId, InLockEventType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает Statement_SetLockEvent.BindAndExecute(InLockEventId, InLockEventType)
```

<a id="sym-145439"></a>

## FConcertSyncSessionDatabaseStatements::GetLockEventForId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1026 · function

```
bool FConcertSyncSessionDatabaseStatements::GetLockEventForId(const int64 InLockEventId,EConcertSyncLockEventType & OutLockEventType)
```

Возвращает результат Statement_GetLockEventForId.BindAndExecuteSingle с аргументами InLockEventId, OutLockEventType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1026–1029

```
1028 Возвращает Statement_GetLockEventForId.BindAndExecuteSingle(InLockEventId, OutLockEventType)
```

<a id="sym-145440"></a>

## FConcertSyncSessionDatabaseStatements::SetTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1038 · function

```
bool FConcertSyncSessionDatabaseStatements::SetTransactionEvent(const int64 InTransactionEventId,const FString & InDataFilename)
```

Возвращает результат Statement_SetTransactionEvent.BindAndExecute с аргументами InTransactionEventId, InDataFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1038–1041

```
1040 Возвращает Statement_SetTransactionEvent.BindAndExecute(InTransactionEventId, InDataFilename)
```

<a id="sym-145441"></a>

## FConcertSyncSessionDatabaseStatements::GetTransactionEventForId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1046 · function

```
bool FConcertSyncSessionDatabaseStatements::GetTransactionEventForId(const int64 InTransactionEventId,FString & OutDataFilename)
```

Возвращает результат Statement_GetTransactionEventForId.BindAndExecuteSingle с аргументами InTransactionEventId, OutDataFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1049

```
1048 Возвращает Statement_GetTransactionEventForId.BindAndExecuteSingle(InTransactionEventId, OutDataFilename)
```

<a id="sym-145442"></a>

## FConcertSyncSessionDatabaseStatements::GetTransactionMaxEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1054 · function

```
bool FConcertSyncSessionDatabaseStatements::GetTransactionMaxEventId(int64 & OutTransactionEventId)
```

Возвращает результат Statement_GetTransactionMaxEventId.ExecuteSingle с аргументами OutTransactionEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает Statement_GetTransactionMaxEventId.ExecuteSingle(OutTransactionEventId)
```

<a id="sym-145443"></a>

## FConcertSyncSessionDatabaseStatements::SetPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1066 · function

```
bool FConcertSyncSessionDatabaseStatements::SetPackageEvent(const int64 InPackageEventId,const int64 InPackageNameId,const int64 InPackageRevision,const int64 InTransactionEventIdAtSave,const FConcertPackageInfo & InPackageInfo,const FString & InDataFilename)
```

AST · строки 1066–1073

```
1068 Объявляет — FConcertSessionSerializedPayload PackageInfoPayload(EConcertPayloadSerializationMethod::Cbor);
1069 Вызывает verify(PackageInfoPayload.SetTypedPayload(InPackageInfo))
1070 Возвращает Statement_SetPackageEvent.BindAndExecute(InPackageEventId, InPackageNameId, InPackageRevision, PackageDataUtil::ConvertSerializedPayloadFlagsToInt32(PackageInfoPayload), PackageInfoPayload.PayloadSize, PackageInfoPayload.PayloadBytes.Bytes, InTransactionEventIdAtSave, InDataFilename)
```

<a id="sym-145444"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageEventForId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1078 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageEventForId(const int64 InPackageEventId,int64 & OutPackageRevision,FConcertPackageInfo & OutPackageInfo,FString & OutDataFilename)
```

AST · строки 1078–1090

```
1080 Объявляет — FConcertSessionSerializedPayload PackageInfoPayload(EConcertPayloadSerializationMethod::Cbor);
1081 Записывает в PackageInfoPayload.PayloadTypeName значение *FConcertPackageInfo::StaticStruct()->GetPathName()
1082 Объявляет — int32 ClientFlags;
1083 Если (Statement_GetPackageEventForId.BindAndExecuteSingle(InPackageEventId, OutPackageRevision, ClientFlags, PackageInfoPayload.PayloadSize, PackageInfoPayload.PayloadBytes.Bytes, OutDataFilename))
1085   Вызывает PackageDataUtil::SetSerializedPayloadFlags(PackageInfoPayload, ClientFlags)
1086   Вызывает verify(PackageInfoPayload.GetTypedPayload(OutPackageInfo))
1087   Возвращает true
1089 Возвращает false
```

<a id="sym-145445"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageNameIdAndRevisonForId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1095 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageNameIdAndRevisonForId(const int64 InPackageEventId,int64 & OutPackageNameId,int64 & OutPackageRevision)
```

Возвращает результат Statement_GetPackageNameIdAndRevisonForId.BindAndExecuteSingle с аргументами InPackageEventId, OutPackageNameId, OutPackageRevision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1095–1098

```
1097 Возвращает Statement_GetPackageNameIdAndRevisonForId.BindAndExecuteSingle(InPackageEventId, OutPackageNameId, OutPackageRevision)
```

<a id="sym-145446"></a>

## FConcertSyncSessionDatabaseStatements::GetUniquePackageNameIdsForPackageEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1103 · function

```
bool FConcertSyncSessionDatabaseStatements::GetUniquePackageNameIdsForPackageEvents(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64)> InCallback)
```

AST · строки 1103–1114

```
1105 Возвращает Statement_GetUniquePackageNameIdsForPackageEvents.Execute([&InCallback](const FGetUniquePackageNameIdsForPackageEvents& InStatement) { int64 PackageNameId = 0; if (InStatement.GetColumnValues(PackageNameId)) { return InCallback(PackageNameId); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145447"></a>

## FConcertSyncSessionDatabaseStatements::GetUniquePackageNameIdsForPackageEvents::__anonde4134670302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1106 · function

```
FConcertSyncSessionDatabaseStatements::GetUniquePackageNameIdsForPackageEvents::__anonde4134670302(const FGetUniquePackageNameIdsForPackageEvents& InStatement)
```

Лямбда AST · строки 1106–1113

```
1105 Захват лямбды — [&InCallback]
1107 Объявляет — int64 PackageNameId = 0;
1108 Если (InStatement.GetColumnValues(PackageNameId))
1110   Возвращает InCallback(PackageNameId)
1112 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145448"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageMaxEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1119 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageMaxEventId(int64 & OutPackageEventId)
```

Возвращает результат Statement_GetPackageMaxEventId.ExecuteSingle с аргументами OutPackageEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1119–1122

```
1121 Возвращает Statement_GetPackageMaxEventId.ExecuteSingle(OutPackageEventId)
```

<a id="sym-145449"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageDataForRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1127 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageDataForRevision(const int64 InPackageId,const int64 InPackageRevision,FConcertPackageInfo & OutPackageInfo,FString & OutDataFilename)
```

AST · строки 1127–1139

```
1129 Объявляет — FConcertSessionSerializedPayload PackageInfoPayload(EConcertPayloadSerializationMethod::Cbor);
1130 Записывает в PackageInfoPayload.PayloadTypeName значение *FConcertPackageInfo::StaticStruct()->GetPathName()
1131 Объявляет — int32 ClientInfoFlags;
1132 Если (Statement_GetPackageDataForRevision.BindAndExecuteSingle(InPackageId, InPackageRevision, ClientInfoFlags, PackageInfoPayload.PayloadSize, PackageInfoPayload.PayloadBytes.Bytes, OutDataFilename))
1134   Вызывает PackageDataUtil::SetSerializedPayloadFlags(PackageInfoPayload, ClientInfoFlags)
1135   Вызывает verify(PackageInfoPayload.GetTypedPayload(OutPackageInfo))
1136   Возвращает true
1138 Возвращает false
```

<a id="sym-145450"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageHeadEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1144 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageHeadEventId(const int64 InPackageNameId,int64 & OutPackageEventId)
```

Возвращает результат Statement_GetPackageHeadEventId.BindAndExecuteSingle с аргументами InPackageNameId, OutPackageEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1144–1147

```
1146 Возвращает Statement_GetPackageHeadEventId.BindAndExecuteSingle(InPackageNameId, OutPackageEventId)
```

<a id="sym-145451"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageHeadEventIdAndTransactionIdAtSave

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1152 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageHeadEventIdAndTransactionIdAtSave(const int64 InPackageNameId,int64 & OutPackageEventId,int64 & OutTransactionEventIdAtSave)
```

Возвращает результат Statement_GetPackageHeadEventIdAndTransactionIdAtSave.BindAndExecuteSingle с аргументами InPackageNameId, OutPackageEventId, OutTransactionEventIdAtSave. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1152–1155

```
1154 Возвращает Statement_GetPackageHeadEventIdAndTransactionIdAtSave.BindAndExecuteSingle(InPackageNameId, OutPackageEventId, OutTransactionEventIdAtSave)
```

<a id="sym-145452"></a>

## FConcertSyncSessionDatabaseStatements::GetMaxPackageEventIdAndTransactionEventIdAtSavePerPackageNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1160 · function

```
bool FConcertSyncSessionDatabaseStatements::GetMaxPackageEventIdAndTransactionEventIdAtSavePerPackageNameId(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64,int64,int64)> InCallback)
```

AST · строки 1160–1171

```
1162 Возвращает Statement_GetMaxPackageEventIdAndTransactionEventIdAtSavePerPackageNameId.Execute([&InCallback](const FGetMaxPackageEventIdAndTransactionEventIdAtSavePerPackageNameId& InStatement) { int64 PackageNameId = 0, MaxPackageEventId = 0, TransactionEventIdAtSave = 0; if (InStatement.GetColumnValues(PackageNameId, MaxPackageEventId, TransactionEventIdAtSave)) { return InCallback(PackageNameId, MaxPackageEventId, TransactionEventIdAtSave); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145453"></a>

## FConcertSyncSessionDatabaseStatements::GetMaxPackageEventIdAndTransactionEventIdAtSavePerPackageNameId::__anonde4134670402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1163 · function

```
FConcertSyncSessionDatabaseStatements::GetMaxPackageEventIdAndTransactionEventIdAtSavePerPackageNameId::__anonde4134670402(const FGetMaxPackageEventIdAndTransactionEventIdAtSavePerPackageNameId& InStatement)
```

Лямбда AST · строки 1163–1170

```
1162 Захват лямбды — [&InCallback]
1164 Объявляет — int64 PackageNameId = 0, MaxPackageEventId = 0, TransactionEventIdAtSave = 0;
1165 Если (InStatement.GetColumnValues(PackageNameId, MaxPackageEventId, TransactionEventIdAtSave))
1167   Возвращает InCallback(PackageNameId, MaxPackageEventId, TransactionEventIdAtSave)
1169 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145454"></a>

## FConcertSyncSessionDatabaseStatements::GetUnmutedPackageHeadRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1177 · function

```
bool FConcertSyncSessionDatabaseStatements::GetUnmutedPackageHeadRevision(const int64 InPackageNameId,int64 & OutRevision)
```

Возвращает результат Statement_GetPackageHeadRevison.BindAndExecuteSingle с аргументами InPackageNameId, OutRevision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1180

```
1179 Возвращает Statement_GetPackageHeadRevison.BindAndExecuteSingle(InPackageNameId, OutRevision)
```

<a id="sym-145455"></a>

## FConcertSyncSessionDatabaseStatements::GetUnmutedPackageTransactionEventIdAtLastSave

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1187 · function

```
bool FConcertSyncSessionDatabaseStatements::GetUnmutedPackageTransactionEventIdAtLastSave(const int64 InPackageNameId,int64 & OutTransactionEventId)
```

Возвращает результат Statement_GetPackageTransactionEventIdAtLastSave.BindAndExecuteSingle с аргументами InPackageNameId, OutTransactionEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1187–1190

```
1189 Возвращает Statement_GetPackageTransactionEventIdAtLastSave.BindAndExecuteSingle(InPackageNameId, OutTransactionEventId)
```

<a id="sym-145456"></a>

## FConcertSyncSessionDatabaseStatements::AddReplicationData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1199 · function

```
bool FConcertSyncSessionDatabaseStatements::AddReplicationData(const FConcertSyncReplicationEvent & InEventData,int64 & OutActivityEventId)
```

AST · строки 1199–1222

```
1201 Объявляет — const FConcertSessionSerializedPayload& Payload = InEventData.Payload;
1202 Объявляет — const bool bIsCbor = Payload.SerializationMethod == EConcertPayloadSerializationMethod::Cbor;
1206 Если (!ensure(bIsCbor))
1208   Возвращает false
1211 Объявляет — const bool bSuccess = Statement_AddReplicationData.BindAndExecute( InEventData.ActivityType, PackageDataUtil::ConvertSerializedPayloadFlagsToInt32(Payload), Payload.PayloadSize, Payload.PayloadBytes.Bytes );
1217 Если (bSuccess)
1219   Записывает в OutActivityEventId значение Database.GetLastInsertRowId()
1221 Возвращает bSuccess
```

<a id="sym-145457"></a>

## FConcertSyncSessionDatabaseStatements::SetReplicationData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1227 · function

```
bool FConcertSyncSessionDatabaseStatements::SetReplicationData(const int64 InActivityEventId,const FConcertSyncReplicationEvent & InEventData)
```

AST · строки 1227–1246

```
1229 Объявляет — const FConcertSessionSerializedPayload& Payload = InEventData.Payload;
1230 Объявляет — const bool bIsCbor = Payload.SerializationMethod == EConcertPayloadSerializationMethod::Cbor;
1234 Если (!ensure(bIsCbor))
1236   Возвращает false
1239 Возвращает Statement_SetReplicationData.BindAndExecute( InActivityEventId, InEventData.ActivityType, PackageDataUtil::ConvertSerializedPayloadFlagsToInt32(Payload), Payload.PayloadSize, Payload.PayloadBytes.Bytes )
```

<a id="sym-145458"></a>

## FConcertSyncSessionDatabaseStatements::GetReplicationEventForId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1251 · function

```
bool FConcertSyncSessionDatabaseStatements::GetReplicationEventForId(const int64 InReplicationEventId,FConcertSyncReplicationEvent & OutReplicationEvent)
```

AST · строки 1251–1263

```
1253 Объявляет — FConcertSessionSerializedPayload& Payload = OutReplicationEvent.Payload;
1254 Объявляет — int32 SerializationFlags;
1255 Если (Statement_GetReplicationEventForId.BindAndExecuteSingle(InReplicationEventId, OutReplicationEvent.ActivityType, SerializationFlags, Payload.PayloadSize, Payload.PayloadBytes.Bytes))
1257   Вызывает PackageDataUtil::SetSerializedPayloadFlags(Payload, SerializationFlags)
1258   Записывает в Payload.PayloadTypeName значение *UE::ConcertSyncCore::GetReplicationActivityPayloadTypePathName(OutReplicationEvent.ActivityType)
1259   Записывает в Payload.SerializationMethod значение EConcertPayloadSerializationMethod::Cbor
1260   Возвращает true
1262 Возвращает false
```

<a id="sym-145459"></a>

## FConcertSyncSessionDatabaseStatements::GetReplicationMaxEventIdByClientAndType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1268 · function

```
bool FConcertSyncSessionDatabaseStatements::GetReplicationMaxEventIdByClientAndType(const FGuid & EndpointId,EConcertSyncReplicationActivityType ActivityType,int64 & OutReplicationEventId)
```

Возвращает результат Statement_GetReplicationMaxEventIdByClientAndType.BindAndExecuteSingle с аргументами EndpointId, ActivityType, OutReplicationEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1271

```
1270 Возвращает Statement_GetReplicationMaxEventIdByClientAndType.BindAndExecuteSingle(EndpointId, ActivityType, OutReplicationEventId)
```

<a id="sym-145460"></a>

## FConcertSyncSessionDatabaseStatements::AddActivityData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1280 · function

```
bool FConcertSyncSessionDatabaseStatements::AddActivityData(const EConcertSyncActivityFlags Flags,const FGuid & InEndpointId,const EConcertSyncActivityEventType InEventType,const int64 InEventId,const FConcertSessionSerializedPayload & InEventSummary,int64 & OutActivityId)
```

AST · строки 1280–1292

```
1282 Если (Statement_AddActivityData.BindAndExecute(Flags, InEndpointId, FDateTime::UtcNow(), InEventType, InEventId, InEventSummary.PayloadTypeName, PackageDataUtil::ConvertSerializedPayloadFlagsToInt32(InEventSummary), InEventSummary.PayloadSize, InEventSummary.PayloadBytes.Bytes))
1288   Записывает в OutActivityId значение Database.GetLastInsertRowId()
1289   Возвращает true
1291 Возвращает false
```

<a id="sym-145461"></a>

## FConcertSyncSessionDatabaseStatements::SetActivityData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1297 · function

```
bool FConcertSyncSessionDatabaseStatements::SetActivityData(const int64 InActivityId,const EConcertSyncActivityFlags Flags,const FGuid & InEndpointId,const FDateTime InEventTime,const EConcertSyncActivityEventType InEventType,const int64 InEventId,const FConcertSessionSerializedPayload & InEventSummary)
```

AST · строки 1297–1304

```
1299 Возвращает Statement_SetActivityData.BindAndExecute(InActivityId, Flags, InEndpointId, InEventTime, InEventType, InEventId, InEventSummary.PayloadTypeName, PackageDataUtil::ConvertSerializedPayloadFlagsToInt32(InEventSummary), InEventSummary.PayloadSize, InEventSummary.PayloadBytes.Bytes)
```

<a id="sym-145462"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityDataForId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1309 · function

```
bool FConcertSyncSessionDatabaseStatements::GetActivityDataForId(const int64 InActivityId,EConcertSyncActivityFlags & OutFlags,FGuid & OutEndpointId,FDateTime & OutEventTime,EConcertSyncActivityEventType & OutEventType,int64 & OutEventId,FConcertSessionSerializedPayload & OutEventSummary)
```

AST · строки 1309–1322

```
1311 Объявляет — int32 PayloadFlags;
1312 Если ( Statement_GetActivityDataForId.BindAndExecuteSingle(InActivityId, OutFlags, OutEndpointId, OutEventTime, OutEventType, OutEventId, OutEventSummary.PayloadTypeName, PayloadFlags, OutEventSummary.PayloadSize, OutEventSummary.PayloadBytes.Bytes) )
1318   Вызывает PackageDataUtil::SetSerializedPayloadFlags( OutEventSummary, PayloadFlags )
1319   Возвращает true
1321 Возвращает false
```

<a id="sym-145463"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityDataForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1327 · function

```
bool FConcertSyncSessionDatabaseStatements::GetActivityDataForEvent(const int64 InEventId,const EConcertSyncActivityEventType InEventType,int64 & OutActivityId,EConcertSyncActivityFlags & OutFlags,FGuid & OutEndpointId,FDateTime & OutEventTime,FConcertSessionSerializedPayload & OutEventSummary)
```

AST · строки 1327–1341

```
1329 Объявляет — int32 PayloadFlags;
1330 Если ( Statement_GetActivityDataForEvent.BindAndExecuteSingle(InEventId, InEventType, OutActivityId, OutFlags, OutEndpointId, OutEventTime, OutEventSummary.PayloadTypeName, PayloadFlags, OutEventSummary.PayloadSize, OutEventSummary.PayloadBytes.Bytes) )
1337   Вызывает PackageDataUtil::SetSerializedPayloadFlags( OutEventSummary, PayloadFlags )
1338   Возвращает true
1340 Возвращает false
```

<a id="sym-145464"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityEventTypeForId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1346 · function

```
bool FConcertSyncSessionDatabaseStatements::GetActivityEventTypeForId(const int64 InActivityId,EConcertSyncActivityEventType & OutEventType)
```

Возвращает результат Statement_GetActivityEventTypeForId.BindAndExecuteSingle с аргументами InActivityId, OutEventType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1346–1349

```
1348 Возвращает Statement_GetActivityEventTypeForId.BindAndExecuteSingle(InActivityId, OutEventType)
```

<a id="sym-145465"></a>

## FConcertSyncSessionDatabaseStatements::GetAllActivityData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1354 · function

```
bool FConcertSyncSessionDatabaseStatements::GetAllActivityData(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64,const EConcertSyncActivityFlags,const FGuid &,FDateTime,EConcertSyncActivityEventType,int64,FConcertSessionSerializedPayload &&)> InCallback)
```

AST · строки 1354–1377

```
1356 Возвращает Statement_GetAllActivityData.Execute([&InCallback](const FGetAllActivityData& InStatement) { int64 ActivityId = 0; EConcertSyncActivityFlags Flags = EConcertSyncActivityFlags::None; FGuid EndpointId; FDateTime EventTime; EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection; int64 EventId = 0; FConcertSessionSerializedPayload EventSummary(EConcertPayloadSerializationMethod::Cbor); int32 PayloadFlags; if (InStatement.GetColumnValues(ActivityId, Flags, EndpointId, EventTime, EventType, EventId, EventSummary.PayloadTypeName, PayloadFlags, EventSummary.PayloadSize, EventSummary.PayloadBytes.Bytes)) { PackageDataUtil::SetSerializedPayloadFlags(EventSummary, PayloadFlags); return InCallback(ActivityId, Flags, EndpointId, EventTime, EventType, EventId, MoveTemp(EventSummary)); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145466"></a>

## FConcertSyncSessionDatabaseStatements::GetAllActivityData::__anonde4134670502

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1357 · function

```
FConcertSyncSessionDatabaseStatements::GetAllActivityData::__anonde4134670502(const FGetAllActivityData& InStatement)
```

Лямбда AST · строки 1357–1376

```
1356 Захват лямбды — [&InCallback]
1358 Объявляет — int64 ActivityId = 0;
1359 Объявляет — EConcertSyncActivityFlags Flags = EConcertSyncActivityFlags::None;
1360 Объявляет — FGuid EndpointId;
1361 Объявляет — FDateTime EventTime;
1362 Объявляет — EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection;
1363 Объявляет — int64 EventId = 0;
1364 Объявляет — FConcertSessionSerializedPayload EventSummary(EConcertPayloadSerializationMethod::Cbor);
1365 Объявляет — int32 PayloadFlags;
1366 Если (InStatement.GetColumnValues(ActivityId, Flags, EndpointId, EventTime, EventType, EventId, EventSummary.PayloadTypeName, PayloadFlags, EventSummary.PayloadSize, EventSummary.PayloadBytes.Bytes))
1372   Вызывает PackageDataUtil::SetSerializedPayloadFlags(EventSummary, PayloadFlags)
1373   Возвращает InCallback(ActivityId, Flags, EndpointId, EventTime, EventType, EventId, MoveTemp(EventSummary))
1375 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145467"></a>

## FConcertSyncSessionDatabaseStatements::GetAllActivityDataForEventType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1382 · function

```
bool FConcertSyncSessionDatabaseStatements::GetAllActivityDataForEventType(const EConcertSyncActivityEventType InEventType,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64,const EConcertSyncActivityFlags,const FGuid &,FDateTime,int64,FConcertSessionSerializedPayload &&)> InCallback)
```

AST · строки 1382–1404

```
1384 Возвращает Statement_GetAllActivityDataForEventType.BindAndExecute(InEventType, [&InCallback](const FGetAllActivityDataForEventType& InStatement) { int64 ActivityId = 0; EConcertSyncActivityFlags Flags = EConcertSyncActivityFlags::None; FGuid EndpointId; FDateTime EventTime; int64 EventId = 0; int32 PayloadFlags; FConcertSessionSerializedPayload EventSummary(EConcertPayloadSerializationMethod::Cbor); if (InStatement.GetColumnValues(ActivityId, Flags, EndpointId, EventTime, EventId, EventSummary.PayloadTypeName, PayloadFlags, EventSummary.PayloadSize, EventSummary.PayloadBytes.Bytes)) { PackageDataUtil::SetSerializedPayloadFlags(EventSummary, PayloadFlags); return InCallback(ActivityId, Flags, EndpointId, EventTime, EventId, MoveTemp(EventSummary)); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145468"></a>

## FConcertSyncSessionDatabaseStatements::GetAllActivityDataForEventType::__anonde4134670602

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1385 · function

```
FConcertSyncSessionDatabaseStatements::GetAllActivityDataForEventType::__anonde4134670602(const FGetAllActivityDataForEventType& InStatement)
```

Лямбда AST · строки 1385–1403

```
1384 Захват лямбды — [&InCallback]
1386 Объявляет — int64 ActivityId = 0;
1387 Объявляет — EConcertSyncActivityFlags Flags = EConcertSyncActivityFlags::None;
1388 Объявляет — FGuid EndpointId;
1389 Объявляет — FDateTime EventTime;
1390 Объявляет — int64 EventId = 0;
1391 Объявляет — int32 PayloadFlags;
1392 Объявляет — FConcertSessionSerializedPayload EventSummary(EConcertPayloadSerializationMethod::Cbor);
1393 Если (InStatement.GetColumnValues(ActivityId, Flags, EndpointId, EventTime, EventId, EventSummary.PayloadTypeName, PayloadFlags, EventSummary.PayloadSize, EventSummary.PayloadBytes.Bytes))
1399   Вызывает PackageDataUtil::SetSerializedPayloadFlags(EventSummary, PayloadFlags)
1400   Возвращает InCallback(ActivityId, Flags, EndpointId, EventTime, EventId, MoveTemp(EventSummary))
1402 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145469"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityDataInRange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1409 · function

```
bool FConcertSyncSessionDatabaseStatements::GetActivityDataInRange(const int64 InFirstActivityId,const int64 InMaxNumActivities,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64,const EConcertSyncActivityFlags,const FGuid &,FDateTime,EConcertSyncActivityEventType,int64,FConcertSessionSerializedPayload &&)> InCallback)
```

AST · строки 1409–1432

```
1411 Возвращает Statement_GetActivityDataInRange.BindAndExecute(InFirstActivityId, InMaxNumActivities, [&InCallback](const FGetActivityDataInRange& InStatement) { int64 ActivityId = 0; EConcertSyncActivityFlags Flags = EConcertSyncActivityFlags::None; FGuid EndpointId; FDateTime EventTime; EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection; int64 EventId = 0; FConcertSessionSerializedPayload EventSummary(EConcertPayloadSerializationMethod::Cbor); int32 EventFlags; if (InStatement.GetColumnValues(ActivityId, Flags, EndpointId, EventTime, EventType, EventId, EventSummary.PayloadTypeName, EventFlags, EventSummary.PayloadSize, EventSummary.PayloadBytes.Bytes)) { PackageDataUtil::SetSerializedPayloadFlags(EventSummary, EventFlags); return InCallback(ActivityId, Flags, EndpointId, EventTime, EventType, EventId, MoveTemp(EventSummary)); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145470"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityDataInRange::__anonde4134670702

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1412 · function

```
FConcertSyncSessionDatabaseStatements::GetActivityDataInRange::__anonde4134670702(const FGetActivityDataInRange& InStatement)
```

Лямбда AST · строки 1412–1431

```
1411 Захват лямбды — [&InCallback]
1413 Объявляет — int64 ActivityId = 0;
1414 Объявляет — EConcertSyncActivityFlags Flags = EConcertSyncActivityFlags::None;
1415 Объявляет — FGuid EndpointId;
1416 Объявляет — FDateTime EventTime;
1417 Объявляет — EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection;
1418 Объявляет — int64 EventId = 0;
1419 Объявляет — FConcertSessionSerializedPayload EventSummary(EConcertPayloadSerializationMethod::Cbor);
1420 Объявляет — int32 EventFlags;
1421 Если (InStatement.GetColumnValues(ActivityId, Flags, EndpointId, EventTime, EventType, EventId, EventSummary.PayloadTypeName, EventFlags, EventSummary.PayloadSize, EventSummary.PayloadBytes.Bytes))
1427   Вызывает PackageDataUtil::SetSerializedPayloadFlags(EventSummary, EventFlags)
1428   Возвращает InCallback(ActivityId, Flags, EndpointId, EventTime, EventType, EventId, MoveTemp(EventSummary))
1430 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145471"></a>

## FConcertSyncSessionDatabaseStatements::GetAllActivityIdAndEventTypes

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1437 · function

```
bool FConcertSyncSessionDatabaseStatements::GetAllActivityIdAndEventTypes(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64,EConcertSyncActivityEventType)> InCallback)
```

AST · строки 1437–1449

```
1439 Возвращает Statement_GetAllActivityIdAndEventTypes.Execute([&InCallback](const FGetAllActivityIdAndEventTypes& InStatement) { int64 ActivityId = 0; EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection; if (InStatement.GetColumnValues(ActivityId, EventType)) { return InCallback(ActivityId, EventType); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145472"></a>

## FConcertSyncSessionDatabaseStatements::GetAllActivityIdAndEventTypes::__anonde4134670802

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1440 · function

```
FConcertSyncSessionDatabaseStatements::GetAllActivityIdAndEventTypes::__anonde4134670802(const FGetAllActivityIdAndEventTypes& InStatement)
```

Лямбда AST · строки 1440–1448

```
1439 Захват лямбды — [&InCallback]
1441 Объявляет — int64 ActivityId = 0;
1442 Объявляет — EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection;
1443 Если (InStatement.GetColumnValues(ActivityId, EventType))
1445   Возвращает InCallback(ActivityId, EventType)
1447 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145473"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityIdAndEventTypesInRange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1454 · function

```
bool FConcertSyncSessionDatabaseStatements::GetActivityIdAndEventTypesInRange(const int64 InFirstActivityId,const int64 InMaxNumActivities,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64,EConcertSyncActivityEventType)> InCallback)
```

AST · строки 1454–1466

```
1456 Возвращает Statement_GetActivityIdAndEventTypesInRange.BindAndExecute(InFirstActivityId, InMaxNumActivities, [&InCallback](const FGetActivityIdAndEventTypesInRange& InStatement) { int64 ActivityId = 0; EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection; if (InStatement.GetColumnValues(ActivityId, EventType)) { return InCallback(ActivityId, EventType); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145474"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityIdAndEventTypesInRange::__anonde4134670902

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1457 · function

```
FConcertSyncSessionDatabaseStatements::GetActivityIdAndEventTypesInRange::__anonde4134670902(const FGetActivityIdAndEventTypesInRange& InStatement)
```

Лямбда AST · строки 1457–1465

```
1456 Захват лямбды — [&InCallback]
1458 Объявляет — int64 ActivityId = 0;
1459 Объявляет — EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection;
1460 Если (InStatement.GetColumnValues(ActivityId, EventType))
1462   Возвращает InCallback(ActivityId, EventType)
1464 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145475"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityIdWithEventTypesAndFlagsInRange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1471 · function

```
bool FConcertSyncSessionDatabaseStatements::GetActivityIdWithEventTypesAndFlagsInRange(const int64 InFirstActivityId,const int64 InMaxNumActivities,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64,EConcertSyncActivityEventType,EConcertSyncActivityFlags)> InCallback)
```

AST · строки 1471–1484

```
1473 Возвращает Statement_GetActivityIdWithEventTypesAndFlagsInRange.BindAndExecute(InFirstActivityId, InMaxNumActivities, [&InCallback](const FGetActivityIdWithEventTypesAndFlagsInRange& InStatement) { int64 ActivityId = 0; EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection; EConcertSyncActivityFlags Flags = EConcertSyncActivityFlags::None; if (InStatement.GetColumnValues(ActivityId, EventType, Flags)) { return InCallback(ActivityId, EventType, Flags); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145476"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityIdWithEventTypesAndFlagsInRange::__anonde4134670a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1474 · function

```
FConcertSyncSessionDatabaseStatements::GetActivityIdWithEventTypesAndFlagsInRange::__anonde4134670a02(const FGetActivityIdWithEventTypesAndFlagsInRange& InStatement)
```

Лямбда AST · строки 1474–1483

```
1473 Захват лямбды — [&InCallback]
1475 Объявляет — int64 ActivityId = 0;
1476 Объявляет — EConcertSyncActivityEventType EventType = EConcertSyncActivityEventType::Connection;
1477 Объявляет — EConcertSyncActivityFlags Flags = EConcertSyncActivityFlags::None;
1478 Если (InStatement.GetColumnValues(ActivityId, EventType, Flags))
1480   Возвращает InCallback(ActivityId, EventType, Flags)
1482 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145477"></a>

## FConcertSyncSessionDatabaseStatements::GetActivityMaxId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1489 · function

```
bool FConcertSyncSessionDatabaseStatements::GetActivityMaxId(int64 & OutActivityId)
```

Возвращает результат Statement_GetActivityMaxId.ExecuteSingle с аргументами OutActivityId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1489–1492

```
1491 Возвращает Statement_GetActivityMaxId.ExecuteSingle(OutActivityId)
```

<a id="sym-145478"></a>

## FConcertSyncSessionDatabaseStatements::IgnoreActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1501 · function

```
bool FConcertSyncSessionDatabaseStatements::IgnoreActivity(const int64 InActivityId)
```

Возвращает результат Statement_IgnoreActivity.BindAndExecute с аргументами InActivityId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1501–1504

```
1503 Возвращает Statement_IgnoreActivity.BindAndExecute(InActivityId)
```

<a id="sym-145479"></a>

## FConcertSyncSessionDatabaseStatements::PerceiveActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1509 · function

```
bool FConcertSyncSessionDatabaseStatements::PerceiveActivity(const int64 InActivityId)
```

Возвращает результат Statement_PerceiveActivity.BindAndExecute с аргументами InActivityId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1509–1512

```
1511 Возвращает Statement_PerceiveActivity.BindAndExecute(InActivityId)
```

<a id="sym-145480"></a>

## FConcertSyncSessionDatabaseStatements::IsActivityIgnored

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1517 · function

```
bool FConcertSyncSessionDatabaseStatements::IsActivityIgnored(const int64 InActivityId)
```

AST · строки 1517–1521

```
1519 Объявляет — int64 OutActivityId = 0;
1520 Возвращает Statement_IsActivityIgnored.BindAndExecuteSingle(InActivityId, OutActivityId)
```

<a id="sym-145481"></a>

## FConcertSyncSessionDatabaseStatements::MapObjectNameIdToLockEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1530 · function

```
bool FConcertSyncSessionDatabaseStatements::MapObjectNameIdToLockEventId(const int64 InObjectNameId,const int64 InLockEventId)
```

Возвращает результат Statement_MapObjectNameIdToLockEventId.BindAndExecute с аргументами InObjectNameId, InLockEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1530–1533

```
1532 Возвращает Statement_MapObjectNameIdToLockEventId.BindAndExecute(InObjectNameId, InLockEventId)
```

<a id="sym-145482"></a>

## FConcertSyncSessionDatabaseStatements::UnmapObjectNameIdsForLockEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1538 · function

```
bool FConcertSyncSessionDatabaseStatements::UnmapObjectNameIdsForLockEventId(const int64 InLockEventId)
```

Возвращает результат Statement_UnmapObjectNameIdsForLockEventId.BindAndExecute с аргументами InLockEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1538–1541

```
1540 Возвращает Statement_UnmapObjectNameIdsForLockEventId.BindAndExecute(InLockEventId)
```

<a id="sym-145483"></a>

## FConcertSyncSessionDatabaseStatements::GetLockEventIdsForObjectNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1546 · function

```
bool FConcertSyncSessionDatabaseStatements::GetLockEventIdsForObjectNameId(const int64 InObjectNameId,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64)> InCallback)
```

AST · строки 1546–1557

```
1548 Возвращает Statement_GetLockEventIdsForObjectNameId.BindAndExecute(InObjectNameId, [&InCallback](const FGetLockEventIdsForObjectNameId& InStatement) { int64 LockEventId = 0; if (InStatement.GetColumnValues(LockEventId)) { return InCallback(LockEventId); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145484"></a>

## FConcertSyncSessionDatabaseStatements::GetLockEventIdsForObjectNameId::__anonde4134670b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1549 · function

```
FConcertSyncSessionDatabaseStatements::GetLockEventIdsForObjectNameId::__anonde4134670b02(const FGetLockEventIdsForObjectNameId& InStatement)
```

Лямбда AST · строки 1549–1556

```
1548 Захват лямбды — [&InCallback]
1550 Объявляет — int64 LockEventId = 0;
1551 Если (InStatement.GetColumnValues(LockEventId))
1553   Возвращает InCallback(LockEventId)
1555 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145485"></a>

## FConcertSyncSessionDatabaseStatements::GetObjectNameIdsForLockEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1562 · function

```
bool FConcertSyncSessionDatabaseStatements::GetObjectNameIdsForLockEventId(const int64 InLockEventId,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64)> InCallback)
```

AST · строки 1562–1573

```
1564 Возвращает Statement_GetObjectNameIdsForLockEventId.BindAndExecute(InLockEventId, [&InCallback](const FGetObjectNameIdsForLockEventId& InStatement) { int64 ObjectNameId = 0; if (InStatement.GetColumnValues(ObjectNameId)) { return InCallback(ObjectNameId); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145486"></a>

## FConcertSyncSessionDatabaseStatements::GetObjectNameIdsForLockEventId::__anonde4134670c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1565 · function

```
FConcertSyncSessionDatabaseStatements::GetObjectNameIdsForLockEventId::__anonde4134670c02(const FGetObjectNameIdsForLockEventId& InStatement)
```

Лямбда AST · строки 1565–1572

```
1564 Захват лямбды — [&InCallback]
1566 Объявляет — int64 ObjectNameId = 0;
1567 Если (InStatement.GetColumnValues(ObjectNameId))
1569   Возвращает InCallback(ObjectNameId)
1571 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145487"></a>

## FConcertSyncSessionDatabaseStatements::MapPackageNameIdToTransactionEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1582 · function

```
bool FConcertSyncSessionDatabaseStatements::MapPackageNameIdToTransactionEventId(const int64 InPackageNameId,const int64 InTransactionEventId)
```

Возвращает результат Statement_MapPackageNameIdToTransactionEventId.BindAndExecute с аргументами InPackageNameId, InTransactionEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1582–1585

```
1584 Возвращает Statement_MapPackageNameIdToTransactionEventId.BindAndExecute(InPackageNameId, InTransactionEventId)
```

<a id="sym-145488"></a>

## FConcertSyncSessionDatabaseStatements::UnmapPackageNameIdsForTransactionEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1590 · function

```
bool FConcertSyncSessionDatabaseStatements::UnmapPackageNameIdsForTransactionEventId(const int64 InTransactionEventId)
```

Возвращает результат Statement_UnmapPackageNameIdsForTransactionEventId.BindAndExecute с аргументами InTransactionEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1590–1593

```
1592 Возвращает Statement_UnmapPackageNameIdsForTransactionEventId.BindAndExecute(InTransactionEventId)
```

<a id="sym-145489"></a>

## FConcertSyncSessionDatabaseStatements::GetTransactionEventIdsInRangeForPackageNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1599 · function

```
bool FConcertSyncSessionDatabaseStatements::GetTransactionEventIdsInRangeForPackageNameId(const int64 InPackageNameId,const int64 InMinTransactionEventId,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64)> InCallback)
```

AST · строки 1599–1610

```
1601 Возвращает Statement_GetTransactionEventIdsInRangeForPackageNameId.BindAndExecute(InPackageNameId, InMinTransactionEventId, [&InCallback](const FGetTransactionEventIdsInRangeForPackageNameId& InStatement) { int64 TransactionEventId = 0; if (InStatement.GetColumnValues(TransactionEventId)) { return InCallback(TransactionEventId); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145490"></a>

## FConcertSyncSessionDatabaseStatements::GetTransactionEventIdsInRangeForPackageNameId::__anonde4134670d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1602 · function

```
FConcertSyncSessionDatabaseStatements::GetTransactionEventIdsInRangeForPackageNameId::__anonde4134670d02(const FGetTransactionEventIdsInRangeForPackageNameId& InStatement)
```

Лямбда AST · строки 1602–1609

```
1601 Захват лямбды — [&InCallback]
1603 Объявляет — int64 TransactionEventId = 0;
1604 Если (InStatement.GetColumnValues(TransactionEventId))
1606   Возвращает InCallback(TransactionEventId)
1608 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145491"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageNameIdsMaxTransactionId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1616 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageNameIdsMaxTransactionId(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64,int64)> InCallback)
```

AST · строки 1616–1627

```
1618 Возвращает Statement_GetPackageNameIdsMaxTransactionId.Execute([&InCallback](const FGetPackageNameIdsMaxTransactionId& InStatement) { int64 PackageNameId = 0, MaxTransactionEventId = 0; if (InStatement.GetColumnValues(PackageNameId, MaxTransactionEventId)) { return InCallback(PackageNameId, MaxTransactionEventId); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145492"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageNameIdsMaxTransactionId::__anonde4134670e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1619 · function

```
FConcertSyncSessionDatabaseStatements::GetPackageNameIdsMaxTransactionId::__anonde4134670e02(const FGetPackageNameIdsMaxTransactionId& InStatement)
```

Лямбда AST · строки 1619–1626

```
1618 Захват лямбды — [&InCallback]
1620 Объявляет — int64 PackageNameId = 0, MaxTransactionEventId = 0;
1621 Если (InStatement.GetColumnValues(PackageNameId, MaxTransactionEventId))
1623   Возвращает InCallback(PackageNameId, MaxTransactionEventId)
1625 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145493"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageNameIdsWithTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1632 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageNameIdsWithTransactions(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64)> InCallback)
```

AST · строки 1632–1643

```
1634 Возвращает Statement_GetPackageNameIdsWithTransactions.Execute([&InCallback](const FGetPackageNameIdsWithTransactions& InStatement) { int64 PackageNameId = 0; if (InStatement.GetColumnValues(PackageNameId)) { return InCallback(PackageNameId); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145494"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageNameIdsWithTransactions::__anonde4134670f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1635 · function

```
FConcertSyncSessionDatabaseStatements::GetPackageNameIdsWithTransactions::__anonde4134670f02(const FGetPackageNameIdsWithTransactions& InStatement)
```

Лямбда AST · строки 1635–1642

```
1634 Захват лямбды — [&InCallback]
1636 Объявляет — int64 PackageNameId = 0;
1637 Если (InStatement.GetColumnValues(PackageNameId))
1639   Возвращает InCallback(PackageNameId)
1641 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145495"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageNameIdsForTransactionEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1648 · function

```
bool FConcertSyncSessionDatabaseStatements::GetPackageNameIdsForTransactionEventId(const int64 InTransactionEventId,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (int64)> InCallback)
```

AST · строки 1648–1659

```
1650 Возвращает Statement_GetPackageNameIdsForTransactionEventId.BindAndExecute(InTransactionEventId, [&InCallback](const FGetPackageNameIdsForTransactionEventId& InStatement) { int64 PackageNameId = 0; if (InStatement.GetColumnValues(PackageNameId)) { return InCallback(PackageNameId); } return ESQLitePreparedStatementExecuteRowResult::Error; }) != INDEX_NONE
```

<a id="sym-145496"></a>

## FConcertSyncSessionDatabaseStatements::GetPackageNameIdsForTransactionEventId::__anonde4134671002

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1651 · function

```
FConcertSyncSessionDatabaseStatements::GetPackageNameIdsForTransactionEventId::__anonde4134671002(const FGetPackageNameIdsForTransactionEventId& InStatement)
```

Лямбда AST · строки 1651–1658

```
1650 Захват лямбды — [&InCallback]
1652 Объявляет — int64 PackageNameId = 0;
1653 Если (InStatement.GetColumnValues(PackageNameId))
1655   Возвращает InCallback(PackageNameId)
1657 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145497"></a>

## FConcertSyncSessionDatabaseStatements::MapObjectNameIdToTransactionEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1668 · function

```
bool FConcertSyncSessionDatabaseStatements::MapObjectNameIdToTransactionEventId(const int64 InPackageNameId,const int64 InTransactionEventId)
```

Возвращает результат Statement_MapObjectNameIdToTransactionEventId.BindAndExecute с аргументами InPackageNameId, InTransactionEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1668–1671

```
1670 Возвращает Statement_MapObjectNameIdToTransactionEventId.BindAndExecute(InPackageNameId, InTransactionEventId)
```

<a id="sym-145498"></a>

## FConcertSyncSessionDatabaseStatements::UnmapObjectNameIdsForTransactionEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1676 · function

```
bool FConcertSyncSessionDatabaseStatements::UnmapObjectNameIdsForTransactionEventId(const int64 InTransactionEventId)
```

Возвращает результат Statement_UnmapObjectNameIdsForTransactionEventId.BindAndExecute с аргументами InTransactionEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1676–1679

```
1678 Возвращает Statement_UnmapObjectNameIdsForTransactionEventId.BindAndExecute(InTransactionEventId)
```

<a id="sym-145499"></a>

## FConcertSyncSessionDatabaseScopedTransaction::FConcertSyncSessionDatabaseScopedTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1688 · function

```
FConcertSyncSessionDatabaseScopedTransaction::FConcertSyncSessionDatabaseScopedTransaction(FConcertSyncSessionDatabaseStatements & InStatements)
```

AST · строки 1688–1692

```
1689 Инициализирует — : Statements(InStatements) , bHasTransaction(Statements.BeginTransaction())
1691 Пустое тело функции.
```

<a id="sym-145500"></a>

## FConcertSyncSessionDatabaseScopedTransaction::~FConcertSyncSessionDatabaseScopedTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1694 · function

```
FConcertSyncSessionDatabaseScopedTransaction::~FConcertSyncSessionDatabaseScopedTransaction()
```

Передаёт управление Commit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1694–1697

```
1696 Вызывает Commit()
```

<a id="sym-145501"></a>

## FConcertSyncSessionDatabaseScopedTransaction::CommitOrRollback

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1699 · function

```
bool FConcertSyncSessionDatabaseScopedTransaction::CommitOrRollback(const bool bShouldCommit)
```

AST · строки 1699–1709

```
1701 Если (bShouldCommit)
1703   Вызывает Commit()
1704   Возвращает true
1707 Вызывает Rollback()
1708 Возвращает false
```

<a id="sym-145502"></a>

## FConcertSyncSessionDatabaseScopedTransaction::Commit

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1711 · function

```
void FConcertSyncSessionDatabaseScopedTransaction::Commit()
```

AST · строки 1711–1718

```
1713 Если (bHasTransaction)
1715   Вызывает verify(Statements.CommitTransaction())
1716   Записывает в bHasTransaction значение false
```

<a id="sym-145503"></a>

## FConcertSyncSessionDatabaseScopedTransaction::Rollback

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1720 · function

```
void FConcertSyncSessionDatabaseScopedTransaction::Rollback()
```

AST · строки 1720–1727

```
1722 Если (bHasTransaction)
1724   Вызывает verify(Statements.RollbackTransaction())
1725   Записывает в bHasTransaction значение false
```

<a id="sym-145504"></a>

## FConcertSyncSessionDatabase::FConcertSyncSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1735 · function

```
FConcertSyncSessionDatabase::FConcertSyncSessionDatabase()
```

AST · строки 1735–1739

```
1736 Инициализирует — : Database(MakeUnique<FSQLiteDatabase>()), DeferredLargePackageIOPtr(MakePimpl<FDeferredLargePackageIOImpl>())
1738 Пустое тело функции.
```

<a id="sym-145505"></a>

## FConcertSyncSessionDatabase::~FConcertSyncSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1741 · prototype

```
FConcertSyncSessionDatabase::~FConcertSyncSessionDatabase()
```

Явное объявление · строки 1741–1741

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145506"></a>

## FConcertSyncSessionDatabase::FConcertSyncSessionDatabase

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1743 · prototype

```
FConcertSyncSessionDatabase::FConcertSyncSessionDatabase(FConcertSyncSessionDatabase &&)
```

Явное объявление · строки 1743–1743

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-145507"></a>

## FConcertSyncSessionDatabase::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1744 · prototype

```
FConcertSyncSessionDatabase & FConcertSyncSessionDatabase::operator =(FConcertSyncSessionDatabase &&)
```

Явное объявление · строки 1744–1744

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-145508"></a>

## FConcertSyncSessionDatabase::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1746 · function

```
bool FConcertSyncSessionDatabase::IsValid() const
```

Возвращает результат Database->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1746–1749

```
1748 Возвращает Database->IsValid()
```

<a id="sym-145509"></a>

## FConcertSyncSessionDatabase::Open

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1751 · function

```
bool FConcertSyncSessionDatabase::Open(const FString & InSessionPath)
```

Возвращает результат Open с аргументами InSessionPath, ESQLiteDatabaseOpenMode::ReadWriteCreate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1751–1754

```
1753 Возвращает Open(InSessionPath, ESQLiteDatabaseOpenMode::ReadWriteCreate)
```

<a id="sym-145510"></a>

## FConcertSyncSessionDatabase::Open

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1756 · function

```
bool FConcertSyncSessionDatabase::Open(const FString & InSessionPath,const ESQLiteDatabaseOpenMode InOpenMode)
```

AST · строки 1756–1868

```
1758 Если (Database->IsValid())
1760   Возвращает false
1763 Если (!Database->Open(*(InSessionPath / TEXT("Session.db")), InOpenMode))
1765   Вызывает UE_LOGF(LogConcert, Error, "Failed to open session database for '%ls': %ls", *InSessionPath, *GetLastError())
1766   Возвращает false
1769 Записывает в SessionPath значение InSessionPath
1770 Записывает в TransactionFileCache значение MakeUnique<FConcertFileCache>(TransactionDataUtil::MinFilesToCache, TransactionDataUtil::MaxFileSizeBytesToCache)
1771 Записывает в PackageFileCache значение MakeUnique<FConcertFileCache>(PackageDataUtil::MinFilesToCache, PackageDataUtil::MaxFileSizeBytesToCache)
1775 Вызывает Database->Execute(TEXT("PRAGMA locking_mode=EXCLUSIVE;"))
1776 Вызывает Database->Execute(TEXT("PRAGMA journal_mode=WAL;"))
1777 Вызывает Database->Execute(TEXT("PRAGMA synchronous=NORMAL;"))
1779 Объявляет — int32 LoadedDatabaseVersion = 0;
1780 Вызывает Database->GetUserVersion(LoadedDatabaseVersion)
1781 Если (LoadedDatabaseVersion > (int32)FConcertSyncSessionDatabaseVersion::Current)
1783   Вызывает Close()
1784   Вызывает UE_LOGF(LogConcert, Error, "Failed to open session database for '%ls': Database is too new (version %d, expected <= %d)", *InSessionPath, LoadedDatabaseVersion, (int32)FConcertSyncSessionDatabaseVersion::Current)
1785   Возвращает false
1788 Объявляет — const int64 NumberColumns = Database->Execute(TEXT("SELECT name FROM sqlite_master WHERE type='table' AND name='activities';"), [](const auto&){ return ESQLitePreparedStatementExecuteRowResult::Stop; });
1789 Объявляет — const bool bActivitiesTableExisted = 1 == NumberColumns;
1792 Операция — #define CREATE_TABLE(NAME, STATEMENT) \ if (!Database->Execute(TEXT("CREATE TABLE IF NOT EXISTS ") TEXT(NAME) TEXT("(") TEXT(STATEMENT) TEXT(");"))) \ { \ Close(); \ return false; \ }
1798 Вызывает CREATE_TABLE("object_names", "object_name_id INTEGER PRIMARY KEY, object_path_name TEXT UNIQUE NOT NULL")
1799 Вызывает CREATE_TABLE("package_names", "package_name_id INTEGER PRIMARY KEY, package_name TEXT UNIQUE NOT NULL")
1800 Вызывает CREATE_TABLE("endpoints", "endpoint_id BLOB PRIMARY KEY, user_id TEXT NOT NULL, client_info_flags INTEGER NOT NULL, client_info_size_bytes INTEGER NOT NULL, client_info_data BLOB")
1801 Вызывает CREATE_TABLE("connection_events", "connection_event_id INTEGER PRIMARY KEY, connection_event_type INTEGER NOT NULL")
1802 Вызывает CREATE_TABLE("lock_events", "lock_event_id INTEGER PRIMARY KEY, lock_event_type INTEGER NOT NULL")
1803 Вызывает CREATE_TABLE("transaction_events", "transaction_event_id INTEGER PRIMARY KEY, data_filename TEXT NOT NULL")
1804 Вызывает CREATE_TABLE("package_events", "package_event_id INTEGER PRIMARY KEY, package_name_id INTEGER NOT NULL, package_revision INTEGER NOT NULL, package_info_flags INTEGER NOT NULL, package_info_size_bytes INTEGER NOT NULL, package_info_data BLOB, transaction_event_id_at_save INTEGER NOT NULL, data_filename TEXT NOT NULL, FOREIGN KEY(package_name_id) REFERENCES package_names(package_name_id)")
1805 Вызывает CREATE_TABLE("persist_events", "persist_event_id INTEGER PRIMARY KEY, package_event_id INTEGER NOT NULL, transaction_event_id_at_persist INTEGER NOT NULL, FOREIGN KEY(package_event_id) REFERENCES package_events(package_event_id)")
1806 Вызывает CREATE_TABLE("replication_events", "replication_event_id INTEGER PRIMARY KEY, activity_type INTEGER NOT NULL, event_data_flags INTEGER NOT NULL, event_data_size_bytes INTEGER NOT NULL, event_data BLOB")
1807 Вызывает CREATE_TABLE("activities", "activity_id INTEGER PRIMARY KEY, endpoint_id BLOB NOT NULL, event_time INTEGER NOT NULL, event_type INTEGER NOT NULL, event_id INTEGER NOT NULL, event_summary_type TEXT NOT NULL, event_summary_flags INTEGER NOT NULL, event_summary_size_bytes INTEGER NOT NULL, event_summary_data BLOB, activity_flags TINYINT UNSIGNED NOT NULL ,FOREIGN KEY(endpoint_id) REFERENCES endpoints(endpoint_id)")
1808 Вызывает CREATE_TABLE("ignored_activities", "activity_id INTEGER NOT NULL, FOREIGN KEY(activity_id) REFERENCES activities(activity_id)")
1809 Вызывает CREATE_TABLE("resource_locks", "object_name_id INTEGER NOT NULL, lock_event_id INTEGER NOT NULL, FOREIGN KEY(object_name_id) REFERENCES object_names(object_name_id), FOREIGN KEY(lock_event_id) REFERENCES lock_events(lock_event_id)")
1810 Вызывает CREATE_TABLE("package_transactions", "package_name_id INTEGER NOT NULL, transaction_event_id INTEGER NOT NULL, FOREIGN KEY(package_name_id) REFERENCES package_names(package_name_id), FOREIGN KEY(transaction_event_id) REFERENCES transaction_events(transaction_event_id)")
1811 Вызывает CREATE_TABLE("object_transactions", "object_name_id INTEGER NOT NULL, transaction_event_id INTEGER NOT NULL, FOREIGN KEY(object_name_id) REFERENCES object_names(object_name_id), FOREIGN KEY(transaction_event_id) REFERENCES transaction_events(transaction_event_id)")
1812 Операция — #undef CREATE_TABLE
1814 Если (LoadedDatabaseVersion < (int32)FConcertSyncSessionDatabaseVersion::AddActivityFlags && bActivitiesTableExisted)
1817   Если (!Database->Execute(TEXT("ALTER TABLE activities add activity_flags TINYINT UNSIGNED NOT NULL DEFAULT (0)")))
1819     Вызывает Close()
1820     Возвращает false
1825 Операция — #define CREATE_INDEX(NAME, TABLE, COLS) \ if (!Database->Execute(TEXT("CREATE INDEX IF NOT EXISTS ") TEXT(NAME) TEXT(" ON ") TEXT(TABLE) TEXT("(") TEXT(COLS) TEXT(");"))) \ { \ Close(); \ return false; \ }
1831 Операция — #define CREATE_UNIQUE_INDEX(NAME, TABLE, COLS) \ if (!Database->Execute(TEXT("CREATE UNIQUE INDEX IF NOT EXISTS ") TEXT(NAME) TEXT(" ON ") TEXT(TABLE) TEXT("(") TEXT(COLS) TEXT(");"))) \ { \ Close(); \ return false; \ }
1837 Вызывает CREATE_UNIQUE_INDEX("idx_object_path_names_in_object_names", "object_names", "object_path_name")
1838 Вызывает CREATE_UNIQUE_INDEX("idx_package_names_in_package_names", "package_names", "package_name")
1839 Вызывает CREATE_INDEX("idx_package_name_ids_in_package_events", "package_events", "package_name_id")
1840 Вызывает CREATE_INDEX("idx_package_event_ids_in_persist_events", "persist_events", "package_event_id")
1841 Вызывает CREATE_INDEX("idx_event_ids_in_activities", "activities", "event_id")
1842 Вызывает CREATE_UNIQUE_INDEX("idx_activity_ids_in_ignored_activities", "ignored_activities", "activity_id")
1843 Вызывает CREATE_INDEX("idx_object_name_ids_in_resource_locks", "resource_locks", "object_name_id")
1844 Вызывает CREATE_INDEX("idx_lock_event_ids_in_resource_locks", "resource_locks", "lock_event_id")
1845 Вызывает CREATE_INDEX("idx_package_name_ids_in_package_transactions", "package_transactions", "package_name_id")
1846 Вызывает CREATE_INDEX("idx_transaction_event_ids_in_package_transactions", "package_transactions", "transaction_event_id")
1847 Вызывает CREATE_INDEX("idx_object_name_ids_in_object_transactions", "object_transactions", "object_name_id")
1848 Вызывает CREATE_INDEX("idx_transaction_event_ids_in_object_transactions", "object_transactions", "transaction_event_id")
1849 Операция — #undef CREATE_INDEX
1850 Операция — #undef CREATE_UNIQUE_INDEX
1853 Если (!Database->SetUserVersion((int32)FConcertSyncSessionDatabaseVersion::Current))
1855   Вызывает Close()
1856   Возвращает false
1860 Записывает в Statements значение MakeUnique<FConcertSyncSessionDatabaseStatements>(*Database)
1861 Если (!Statements->CreatePreparedStatements())
1863   Вызывает Close()
1864   Возвращает false
1867 Возвращает true
```

<a id="sym-145511"></a>

## FConcertSyncSessionDatabase::Open::__anonde4134671102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1788 · function

```
FConcertSyncSessionDatabase::Open::__anonde4134671102(const auto&)
```

Лямбда AST · строки 1788–1788

```
1788 Захват лямбды — []
1788 Возвращает ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145512"></a>

## FConcertSyncSessionDatabase::Close

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1870 · function

```
bool FConcertSyncSessionDatabase::Close(const bool InDeleteDatabase)
```

AST · строки 1870–1900

```
1872 Если (!Database->IsValid())
1874   Возвращает false
1878 Вызывает Statements.Reset()
1880 Если (!Database->Close())
1882   Вызывает UE_LOGF(LogConcert, Error, "Failed to close session database for '%ls': %ls", *SessionPath, *GetLastError())
1883   Возвращает false
1886 Вызывает FlushAsynchronousTasks()
1887 Вызывает TransactionFileCache.Reset()
1888 Вызывает PackageFileCache.Reset()
1890 Если (InDeleteDatabase)
1892   Вызывает ConcertUtil::DeleteDirectoryTree(*TransactionDataUtil::GetDataPath(SessionPath), *SessionPath)
1893   Вызывает ConcertUtil::DeleteDirectoryTree(*PackageDataUtil::GetDataPath(SessionPath), *SessionPath)
1894   Вызывает IFileManager::Get().Delete(*(SessionPath / TEXT("Session.db")), false)
1897 Вызывает SessionPath.Reset()
1899 Возвращает true
```

<a id="sym-145513"></a>

## FConcertSyncSessionDatabase::GetFilename

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1902 · function

```
FString FConcertSyncSessionDatabase::GetFilename() const
```

Возвращает результат Database->GetFilename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1902–1905

```
1904 Возвращает Database->GetFilename()
```

<a id="sym-145514"></a>

## FConcertSyncSessionDatabase::GetLastError

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1907 · function

```
FString FConcertSyncSessionDatabase::GetLastError() const
```

Возвращает результат Database->GetLastError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1907–1910

```
1909 Возвращает Database->GetLastError()
```

<a id="sym-145515"></a>

## FConcertSyncSessionDatabase::AddConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1912 · function

```
bool FConcertSyncSessionDatabase::AddConnectionActivity(const FConcertSyncConnectionActivity & InConnectionActivity,int64 & OutActivityId,int64 & OutConnectionEventId)
```

AST · строки 1912–1920

```
1914 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
1915 Возвращает ScopedTransaction.CommitOrRollback( AddConnectionEvent(InConnectionActivity.EventData, OutConnectionEventId) && Statements->AddActivityData(InConnectionActivity.Flags, InConnectionActivity.EndpointId, EConcertSyncActivityEventType::Connection, OutConnectionEventId, InConnectionActivity.EventSummary, OutActivityId) && SetActivityIgnoredState(OutActivityId, InConnectionActivity.bIgnored) )
```

<a id="sym-145516"></a>

## FConcertSyncSessionDatabase::AddLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1922 · function

```
bool FConcertSyncSessionDatabase::AddLockActivity(const FConcertSyncLockActivity & InLockActivity,int64 & OutActivityId,int64 & OutLockEventId)
```

AST · строки 1922–1930

```
1924 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
1925 Возвращает ScopedTransaction.CommitOrRollback( AddLockEvent(InLockActivity.EventData, OutLockEventId) && Statements->AddActivityData(InLockActivity.Flags, InLockActivity.EndpointId, EConcertSyncActivityEventType::Lock, OutLockEventId, InLockActivity.EventSummary, OutActivityId) && SetActivityIgnoredState(OutActivityId, InLockActivity.bIgnored) )
```

<a id="sym-145517"></a>

## FConcertSyncSessionDatabase::AddTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1932 · function

```
bool FConcertSyncSessionDatabase::AddTransactionActivity(const FConcertSyncTransactionActivity & InTransactionActivity,int64 & OutActivityId,int64 & OutTransactionEventId)
```

AST · строки 1932–1940

```
1934 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
1935 Возвращает ScopedTransaction.CommitOrRollback( AddTransactionEvent(InTransactionActivity.EventData, OutTransactionEventId) && Statements->AddActivityData(InTransactionActivity.Flags, InTransactionActivity.EndpointId, EConcertSyncActivityEventType::Transaction, OutTransactionEventId, InTransactionActivity.EventSummary, OutActivityId) && SetActivityIgnoredState(OutActivityId, InTransactionActivity.bIgnored) )
```

<a id="sym-145518"></a>

## FConcertSyncSessionDatabase::AddPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1942 · function

```
bool FConcertSyncSessionDatabase::AddPackageActivity(const FConcertSyncActivity & InPackageActivityBasePart,const FConcertPackageInfo & PackageInfo,FConcertPackageDataStream & InPackageDataStream,int64 & OutActivityId,int64 & OutPackageEventId)
```

AST · строки 1942–1950

```
1944 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
1945 Возвращает ScopedTransaction.CommitOrRollback( AddPackageEvent(PackageInfo, InPackageDataStream, OutPackageEventId) && Statements->AddActivityData(InPackageActivityBasePart.Flags, InPackageActivityBasePart.EndpointId, EConcertSyncActivityEventType::Package, OutPackageEventId, InPackageActivityBasePart.EventSummary, OutActivityId) && SetActivityIgnoredState(OutActivityId, InPackageActivityBasePart.bIgnored) )
```

<a id="sym-145519"></a>

## FConcertSyncSessionDatabase::AddReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1952 · function

```
bool FConcertSyncSessionDatabase::AddReplicationActivity(const FConcertSyncReplicationActivity & InReplicationActivity,int64 & OutActivityId,int64 & OutReplicationEventId)
```

AST · строки 1952–1960

```
1954 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
1955 Возвращает ScopedTransaction.CommitOrRollback( AddReplicationEvent(InReplicationActivity.EventData, OutReplicationEventId) && Statements->AddActivityData(InReplicationActivity.Flags, InReplicationActivity.EndpointId, EConcertSyncActivityEventType::Replication, OutReplicationEventId, InReplicationActivity.EventSummary, OutActivityId) && SetActivityIgnoredState(OutActivityId, InReplicationActivity.bIgnored) )
```

<a id="sym-145520"></a>

## FConcertSyncSessionDatabase::SetActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1962 · function

```
bool FConcertSyncSessionDatabase::SetActivities(const TSet<int64> & ActivityIds,TFunctionRef<void (FConcertSyncActivity &)> UpdateCallback)
```

AST с фрагментами · строки 1962–1989

```
1964 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
1965 Объявляет — bool bErrorFree = true;
1966 Операция — ON_SCOPE_EXIT { if (bErrorFree) { ScopedTransaction.Commit(); } else { ScopedTransaction.Rollback(); } }
1978 Цикл — for (auto ActivityIdIt = ActivityIds.CreateConstIterator(); ActivityIdIt && bErrorFree; ++ActivityIdIt)
1980   Объявляет — FConcertSyncActivity Activity;
1981   Обновляет bErrorFree операцией &= с GetActivity(*ActivityIdIt, Activity)
1982   Если (bErrorFree)
1984     Вызывает UpdateCallback(Activity)
1985     Обновляет bErrorFree операцией &= с Statements->SetActivityData(Activity.ActivityId, Activity.Flags, Activity.EndpointId, Activity.EventTime, Activity.EventType, Activity.EventId, Activity.EventSummary)
1988 Возвращает bErrorFree
```

<a id="sym-145521"></a>

## FConcertSyncSessionDatabase::SetConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 1991 · function

```
bool FConcertSyncSessionDatabase::SetConnectionActivity(const FConcertSyncConnectionActivity & InConnectionActivity)
```

AST · строки 1991–1999

```
1993 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
1994 Возвращает ScopedTransaction.CommitOrRollback( SetConnectionEvent(InConnectionActivity.EventId, InConnectionActivity.EventData) && Statements->SetActivityData(InConnectionActivity.ActivityId, InConnectionActivity.Flags, InConnectionActivity.EndpointId, InConnectionActivity.EventTime, InConnectionActivity.EventType, InConnectionActivity.EventId, InConnectionActivity.EventSummary) && SetActivityIgnoredState(InConnectionActivity.ActivityId, InConnectionActivity.bIgnored) )
```

<a id="sym-145522"></a>

## FConcertSyncSessionDatabase::SetLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2001 · function

```
bool FConcertSyncSessionDatabase::SetLockActivity(const FConcertSyncLockActivity & InLockActivity)
```

AST · строки 2001–2009

```
2003 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
2004 Возвращает ScopedTransaction.CommitOrRollback( SetLockEvent(InLockActivity.EventId, InLockActivity.EventData) && Statements->SetActivityData(InLockActivity.ActivityId, InLockActivity.Flags, InLockActivity.EndpointId, InLockActivity.EventTime, InLockActivity.EventType, InLockActivity.EventId, InLockActivity.EventSummary) && SetActivityIgnoredState(InLockActivity.ActivityId, InLockActivity.bIgnored) )
```

<a id="sym-145523"></a>

## FConcertSyncSessionDatabase::SetTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2011 · function

```
bool FConcertSyncSessionDatabase::SetTransactionActivity(const FConcertSyncTransactionActivity & InTransactionActivity,const bool bMetaDataOnly)
```

AST · строки 2011–2019

```
2013 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
2014 Возвращает ScopedTransaction.CommitOrRollback( SetTransactionEvent(InTransactionActivity.EventId, InTransactionActivity.EventData, bMetaDataOnly) && Statements->SetActivityData(InTransactionActivity.ActivityId, InTransactionActivity.Flags, InTransactionActivity.EndpointId, InTransactionActivity.EventTime, InTransactionActivity.EventType, InTransactionActivity.EventId, InTransactionActivity.EventSummary) && SetActivityIgnoredState(InTransactionActivity.ActivityId, InTransactionActivity.bIgnored) )
```

<a id="sym-145524"></a>

## FConcertSyncSessionDatabase::SetPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2021 · function

```
bool FConcertSyncSessionDatabase::SetPackageActivity(const FConcertSyncActivity & InPackageActivityBasePart,FConcertSyncPackageEventData & InPackageActivityEventPart,const bool bMetaDataOnly)
```

AST · строки 2021–2029

```
2023 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
2024 Возвращает ScopedTransaction.CommitOrRollback( SetPackageEvent(InPackageActivityBasePart.EventId, InPackageActivityEventPart.MetaData.PackageRevision, InPackageActivityEventPart.MetaData.PackageInfo, bMetaDataOnly ? static_cast<FConcertPackageDataStream*>(nullptr) : &InPackageActivityEventPart.PackageDataStream) && Statements->SetActivityData(InPackageActivityBasePart.ActivityId, InPackageActivityBasePart.Flags, InPackageActivityBasePart.EndpointId, InPackageActivityBasePart.EventTime, InPackageActivityBasePart.EventType, InPackageActivityBasePart.EventId, InPackageActivityBasePart.EventSummary) && SetActivityIgnoredState(InPackageActivityBasePart.ActivityId, InPackageActivityBasePart.bIgnored) )
```

<a id="sym-145525"></a>

## FConcertSyncSessionDatabase::SetReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2031 · function

```
bool FConcertSyncSessionDatabase::SetReplicationActivity(const FConcertSyncReplicationActivity & InReplicationActivity)
```

AST · строки 2031–2039

```
2033 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
2034 Возвращает ScopedTransaction.CommitOrRollback( SetReplicationEvent(InReplicationActivity.EventId, InReplicationActivity.EventData) && Statements->SetActivityData(InReplicationActivity.ActivityId, InReplicationActivity.Flags, InReplicationActivity.EndpointId, InReplicationActivity.EventTime, InReplicationActivity.EventType, InReplicationActivity.EventId, InReplicationActivity.EventSummary) && SetActivityIgnoredState(InReplicationActivity.ActivityId, InReplicationActivity.bIgnored) )
```

<a id="sym-145526"></a>

## FConcertSyncSessionDatabase::GetActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2041 · function

```
bool FConcertSyncSessionDatabase::GetActivity(const int64 InActivityId,FConcertSyncActivity & OutActivity) const
```

AST · строки 2041–2046

```
2043 Записывает в OutActivity.ActivityId значение InActivityId
2044 Записывает в OutActivity.bIgnored значение Statements->IsActivityIgnored(InActivityId)
2045 Возвращает Statements->GetActivityDataForId(InActivityId, OutActivity.Flags, OutActivity.EndpointId, OutActivity.EventTime, OutActivity.EventType, OutActivity.EventId, OutActivity.EventSummary)
```

<a id="sym-145527"></a>

## FConcertSyncSessionDatabase::GetConnectionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2048 · function

```
bool FConcertSyncSessionDatabase::GetConnectionActivity(const int64 InActivityId,FConcertSyncConnectionActivity & OutConnectionActivity) const
```

AST · строки 2048–2052

```
2050 Возвращает GetActivity(InActivityId, OutConnectionActivity) && GetConnectionEvent(OutConnectionActivity.EventId, OutConnectionActivity.EventData)
```

<a id="sym-145528"></a>

## FConcertSyncSessionDatabase::GetLockActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2054 · function

```
bool FConcertSyncSessionDatabase::GetLockActivity(const int64 InActivityId,FConcertSyncLockActivity & OutLockActivity) const
```

AST · строки 2054–2058

```
2056 Возвращает GetActivity(InActivityId, OutLockActivity) && GetLockEvent(OutLockActivity.EventId, OutLockActivity.EventData)
```

<a id="sym-145529"></a>

## FConcertSyncSessionDatabase::GetTransactionActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2060 · function

```
bool FConcertSyncSessionDatabase::GetTransactionActivity(const int64 InActivityId,FConcertSyncTransactionActivity & OutTransactionActivity) const
```

AST · строки 2060–2064

```
2062 Возвращает GetActivity(InActivityId, OutTransactionActivity) && GetTransactionEvent(OutTransactionActivity.EventId, OutTransactionActivity.EventData)
```

<a id="sym-145530"></a>

## FConcertSyncSessionDatabase::GetPackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2066 · function

```
bool FConcertSyncSessionDatabase::GetPackageActivity(const int64 InActivityId,FConsumePackageActivityFunc PackageActivityFn) const
```

AST · строки 2066–2077

```
2068 Объявляет — FConcertSyncActivity PackageActivityBasePart;
2070 Объявляет — auto GetPackageActivityEventFn = [&PackageActivityFn, &PackageActivityBasePart](FConcertSyncPackageEventData& PackageActivityEventPart) mutable { PackageActivityFn(MoveTemp(PackageActivityBasePart), PackageActivityEventPart); };
2075 Возвращает GetActivity(InActivityId, PackageActivityBasePart) // Pull the base part of the package activity. && GetPackageEvent(PackageActivityBasePart.EventId, GetPackageActivityEventFn)
```

<a id="sym-145531"></a>

## FConcertSyncSessionDatabase::GetPackageActivity::__anonde4134671202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2071 · function

```
FConcertSyncSessionDatabase::GetPackageActivity::__anonde4134671202(FConcertSyncPackageEventData& PackageActivityEventPart)
```

Лямбда AST · строки 2071–2073

```
2070 Захват лямбды — [&PackageActivityFn, &PackageActivityBasePart]
2072 Вызывает PackageActivityFn(MoveTemp(PackageActivityBasePart), PackageActivityEventPart)
```

<a id="sym-145532"></a>

## FConcertSyncSessionDatabase::GetReplicationActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2079 · function

```
bool FConcertSyncSessionDatabase::GetReplicationActivity(const int64 InActivityId,FConcertSyncReplicationActivity & OutReplicationActivity) const
```

AST · строки 2079–2083

```
2081 Возвращает GetActivity(InActivityId, OutReplicationActivity) && GetReplicationEvent(OutReplicationActivity.EventId, OutReplicationActivity.EventData)
```

<a id="sym-145533"></a>

## FConcertSyncSessionDatabase::GetReplicationActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2085 · function

```
bool FConcertSyncSessionDatabase::GetReplicationActivityForEvent(const int64 InEventId,FConcertSyncReplicationActivity & OutReplicationActivity) const
```

AST · строки 2085–2089

```
2087 Возвращает GetActivityForEvent(InEventId, EConcertSyncActivityEventType::Replication, OutReplicationActivity) && GetReplicationEvent(OutReplicationActivity.EventId, OutReplicationActivity.EventData)
```

<a id="sym-145534"></a>

## FConcertSyncSessionDatabase::GetActivityEventType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2091 · function

```
bool FConcertSyncSessionDatabase::GetActivityEventType(const int64 InActivityId,EConcertSyncActivityEventType & OutEventType) const
```

Возвращает результат Statements->GetActivityEventTypeForId с аргументами InActivityId, OutEventType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2091–2094

```
2093 Возвращает Statements->GetActivityEventTypeForId(InActivityId, OutEventType)
```

<a id="sym-145535"></a>

## FConcertSyncSessionDatabase::GetActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2096 · function

```
bool FConcertSyncSessionDatabase::GetActivityForEvent(const int64 InEventId,const EConcertSyncActivityEventType InEventType,FConcertSyncActivity & OutActivity) const
```

AST · строки 2096–2106

```
2098 Записывает в OutActivity.EventId значение InEventId
2099 Записывает в OutActivity.EventType значение InEventType
2100 Если (Statements->GetActivityDataForEvent(InEventId, InEventType, OutActivity.ActivityId, OutActivity.Flags, OutActivity.EndpointId, OutActivity.EventTime, OutActivity.EventSummary))
2102   Записывает в OutActivity.bIgnored значение Statements->IsActivityIgnored(OutActivity.ActivityId)
2103   Возвращает true
2105 Возвращает false
```

<a id="sym-145536"></a>

## FConcertSyncSessionDatabase::GetConnectionActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2108 · function

```
bool FConcertSyncSessionDatabase::GetConnectionActivityForEvent(const int64 InConnectionEventId,FConcertSyncConnectionActivity & OutConnectionActivity) const
```

AST · строки 2108–2112

```
2110 Возвращает GetActivityForEvent(InConnectionEventId, EConcertSyncActivityEventType::Connection, OutConnectionActivity) && GetConnectionEvent(InConnectionEventId, OutConnectionActivity.EventData)
```

<a id="sym-145537"></a>

## FConcertSyncSessionDatabase::GetLockActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2114 · function

```
bool FConcertSyncSessionDatabase::GetLockActivityForEvent(const int64 InLockEventId,FConcertSyncLockActivity & OutLockActivity) const
```

AST · строки 2114–2118

```
2116 Возвращает GetActivityForEvent(InLockEventId, EConcertSyncActivityEventType::Lock, OutLockActivity) && GetLockEvent(InLockEventId, OutLockActivity.EventData)
```

<a id="sym-145538"></a>

## FConcertSyncSessionDatabase::GetTransactionActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2120 · function

```
bool FConcertSyncSessionDatabase::GetTransactionActivityForEvent(const int64 InTransactionEventId,FConcertSyncTransactionActivity & OutTransactionActivity) const
```

AST · строки 2120–2124

```
2122 Возвращает GetActivityForEvent(InTransactionEventId, EConcertSyncActivityEventType::Transaction, OutTransactionActivity) && GetTransactionEvent(InTransactionEventId, OutTransactionActivity.EventData)
```

<a id="sym-145539"></a>

## FConcertSyncSessionDatabase::GetPackageActivityForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2126 · function

```
bool FConcertSyncSessionDatabase::GetPackageActivityForEvent(const int64 InPackageEventId,FIteratePackageActivityFunc PackageActivityFn) const
```

AST · строки 2126–2137

```
2128 Объявляет — FConcertSyncActivity PackageActivityBasePart;
2130 Объявляет — auto GetPackageActivityEventFn = [&PackageActivityFn, &PackageActivityBasePart](FConcertSyncPackageEventData& PackageActivityEventPart) mutable { PackageActivityFn(MoveTemp(PackageActivityBasePart), PackageActivityEventPart); };
2135 Возвращает GetActivityForEvent(InPackageEventId, EConcertSyncActivityEventType::Package, PackageActivityBasePart) // Pull the base activity part (common to all activity) && GetPackageEvent(InPackageEventId, GetPackageActivityEventFn)
```

<a id="sym-145540"></a>

## FConcertSyncSessionDatabase::GetPackageActivityForEvent::__anonde4134671302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2131 · function

```
FConcertSyncSessionDatabase::GetPackageActivityForEvent::__anonde4134671302(FConcertSyncPackageEventData& PackageActivityEventPart)
```

Лямбда AST · строки 2131–2133

```
2130 Захват лямбды — [&PackageActivityFn, &PackageActivityBasePart]
2132 Вызывает PackageActivityFn(MoveTemp(PackageActivityBasePart), PackageActivityEventPart)
```

<a id="sym-145541"></a>

## FConcertSyncSessionDatabase::EnumerateActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2139 · function

```
bool FConcertSyncSessionDatabase::EnumerateActivities(FIterateActivityFunc InCallback) const
```

AST · строки 2139–2156

```
2141 Возвращает Statements->GetAllActivityData([this, &InCallback](const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const EConcertSyncActivityEventType InEventType, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary) { FConcertSyncActivity Activity; Activity.ActivityId = InActivityId; Activity.bIgnored = Statements->IsActivityIgnored(InActivityId); Activity.Flags = InFlags; Activity.EndpointId = InEndpointId; Activity.EventTime = InEventTime; Activity.EventType = InEventType; Activity.EventId = InEventId; Activity.EventSummary = MoveTemp(InEventSummary); return InCallback(MoveTemp(Activity)) == EBreakBehavior::Continue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
```

<a id="sym-145542"></a>

## FConcertSyncSessionDatabase::EnumerateActivities::__anonde4134671402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2142 · function

```
FConcertSyncSessionDatabase::EnumerateActivities::__anonde4134671402(const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const EConcertSyncActivityEventType InEventType, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary)
```

Лямбда AST · строки 2142–2155

```
2141 Захват лямбды — [this, &InCallback]
2143 Объявляет — FConcertSyncActivity Activity;
2144 Записывает в Activity.ActivityId значение InActivityId
2145 Записывает в Activity.bIgnored значение Statements->IsActivityIgnored(InActivityId)
2146 Записывает в Activity.Flags значение InFlags
2147 Записывает в Activity.EndpointId значение InEndpointId
2148 Записывает в Activity.EventTime значение InEventTime
2149 Записывает в Activity.EventType значение InEventType
2150 Записывает в Activity.EventId значение InEventId
2151 Записывает в Activity.EventSummary значение MoveTemp(InEventSummary)
2152 Возвращает InCallback(MoveTemp(Activity)) == EBreakBehavior::Continue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145543"></a>

## FConcertSyncSessionDatabase::EnumerateConnectionActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2158 · function

```
bool FConcertSyncSessionDatabase::EnumerateConnectionActivities(TFunctionRef<bool (FConcertSyncConnectionActivity &&)> InCallback) const
```

AST · строки 2158–2179

```
2160 Возвращает Statements->GetAllActivityDataForEventType(EConcertSyncActivityEventType::Connection, [this, &InCallback](const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary) { FConcertSyncConnectionActivity ConnectionActivity; ConnectionActivity.ActivityId = InActivityId; ConnectionActivity.bIgnored = Statements->IsActivityIgnored(InActivityId); ConnectionActivity.Flags = InFlags; ConnectionActivity.EndpointId = InEndpointId; ConnectionActivity.EventTime = InEventTime; ConnectionActivity.EventType = EConcertSyncActivityEventType::Connection; ConnectionActivity.EventId = InEventId; ConnectionActivity.EventSummary = MoveTemp(InEventSummary); if (GetConnectionEvent(ConnectionActivity.EventId, ConnectionActivity.EventData)) { return InCallback(MoveTemp(ConnectionActivity)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; } return ESQLitePreparedStatementExecuteRowResult::Error; })
```

<a id="sym-145544"></a>

## FConcertSyncSessionDatabase::EnumerateConnectionActivities::__anonde4134671502

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2161 · function

```
FConcertSyncSessionDatabase::EnumerateConnectionActivities::__anonde4134671502(const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary)
```

Лямбда AST · строки 2161–2178

```
2160 Захват лямбды — [this, &InCallback]
2162 Объявляет — FConcertSyncConnectionActivity ConnectionActivity;
2163 Записывает в ConnectionActivity.ActivityId значение InActivityId
2164 Записывает в ConnectionActivity.bIgnored значение Statements->IsActivityIgnored(InActivityId)
2165 Записывает в ConnectionActivity.Flags значение InFlags
2166 Записывает в ConnectionActivity.EndpointId значение InEndpointId
2167 Записывает в ConnectionActivity.EventTime значение InEventTime
2168 Записывает в ConnectionActivity.EventType значение EConcertSyncActivityEventType::Connection
2169 Записывает в ConnectionActivity.EventId значение InEventId
2170 Записывает в ConnectionActivity.EventSummary значение MoveTemp(InEventSummary)
2171 Если (GetConnectionEvent(ConnectionActivity.EventId, ConnectionActivity.EventData))
2173   Возвращает InCallback(MoveTemp(ConnectionActivity)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
2177 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145545"></a>

## FConcertSyncSessionDatabase::EnumerateLockActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2181 · function

```
bool FConcertSyncSessionDatabase::EnumerateLockActivities(TFunctionRef<bool (FConcertSyncLockActivity &&)> InCallback) const
```

AST · строки 2181–2202

```
2183 Возвращает Statements->GetAllActivityDataForEventType(EConcertSyncActivityEventType::Lock, [this, &InCallback](const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary) { FConcertSyncLockActivity LockActivity; LockActivity.ActivityId = InActivityId; LockActivity.bIgnored = Statements->IsActivityIgnored(InActivityId); LockActivity.Flags = InFlags; LockActivity.EndpointId = InEndpointId; LockActivity.EventTime = InEventTime; LockActivity.EventType = EConcertSyncActivityEventType::Lock; LockActivity.EventId = InEventId; LockActivity.EventSummary = MoveTemp(InEventSummary); if (GetLockEvent(LockActivity.EventId, LockActivity.EventData)) { return InCallback(MoveTemp(LockActivity)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; } return ESQLitePreparedStatementExecuteRowResult::Error; })
```

<a id="sym-145546"></a>

## FConcertSyncSessionDatabase::EnumerateLockActivities::__anonde4134671602

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2184 · function

```
FConcertSyncSessionDatabase::EnumerateLockActivities::__anonde4134671602(const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary)
```

Лямбда AST · строки 2184–2201

```
2183 Захват лямбды — [this, &InCallback]
2185 Объявляет — FConcertSyncLockActivity LockActivity;
2186 Записывает в LockActivity.ActivityId значение InActivityId
2187 Записывает в LockActivity.bIgnored значение Statements->IsActivityIgnored(InActivityId)
2188 Записывает в LockActivity.Flags значение InFlags
2189 Записывает в LockActivity.EndpointId значение InEndpointId
2190 Записывает в LockActivity.EventTime значение InEventTime
2191 Записывает в LockActivity.EventType значение EConcertSyncActivityEventType::Lock
2192 Записывает в LockActivity.EventId значение InEventId
2193 Записывает в LockActivity.EventSummary значение MoveTemp(InEventSummary)
2194 Если (GetLockEvent(LockActivity.EventId, LockActivity.EventData))
2196   Возвращает InCallback(MoveTemp(LockActivity)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
2200 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145547"></a>

## FConcertSyncSessionDatabase::EnumerateTransactionActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2204 · function

```
bool FConcertSyncSessionDatabase::EnumerateTransactionActivities(TFunctionRef<bool (FConcertSyncTransactionActivity &&)> InCallback) const
```

AST · строки 2204–2225

```
2206 Возвращает Statements->GetAllActivityDataForEventType(EConcertSyncActivityEventType::Transaction, [this, &InCallback](const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary) { FConcertSyncTransactionActivity TransactionActivity; TransactionActivity.ActivityId = InActivityId; TransactionActivity.bIgnored = Statements->IsActivityIgnored(InActivityId); TransactionActivity.Flags = InFlags; TransactionActivity.EndpointId = InEndpointId; TransactionActivity.EventTime = InEventTime; TransactionActivity.EventType = EConcertSyncActivityEventType::Transaction; TransactionActivity.EventId = InEventId; TransactionActivity.EventSummary = MoveTemp(InEventSummary); if (GetTransactionEvent(TransactionActivity.EventId, TransactionActivity.EventData)) { return InCallback(MoveTemp(TransactionActivity)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; } return ESQLitePreparedStatementExecuteRowResult::Error; })
```

<a id="sym-145548"></a>

## FConcertSyncSessionDatabase::EnumerateTransactionActivities::__anonde4134671702

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2207 · function

```
FConcertSyncSessionDatabase::EnumerateTransactionActivities::__anonde4134671702(const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary)
```

Лямбда AST · строки 2207–2224

```
2206 Захват лямбды — [this, &InCallback]
2208 Объявляет — FConcertSyncTransactionActivity TransactionActivity;
2209 Записывает в TransactionActivity.ActivityId значение InActivityId
2210 Записывает в TransactionActivity.bIgnored значение Statements->IsActivityIgnored(InActivityId)
2211 Записывает в TransactionActivity.Flags значение InFlags
2212 Записывает в TransactionActivity.EndpointId значение InEndpointId
2213 Записывает в TransactionActivity.EventTime значение InEventTime
2214 Записывает в TransactionActivity.EventType значение EConcertSyncActivityEventType::Transaction
2215 Записывает в TransactionActivity.EventId значение InEventId
2216 Записывает в TransactionActivity.EventSummary значение MoveTemp(InEventSummary)
2217 Если (GetTransactionEvent(TransactionActivity.EventId, TransactionActivity.EventData))
2219   Возвращает InCallback(MoveTemp(TransactionActivity)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
2223 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145549"></a>

## FConcertSyncSessionDatabase::EnumeratePackageActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2227 · function

```
bool FConcertSyncSessionDatabase::EnumeratePackageActivities(FIteratePackageActivityFunc InCallback) const
```

AST · строки 2227–2250

```
2229 Возвращает Statements->GetAllActivityDataForEventType(EConcertSyncActivityEventType::Package, [this, &InCallback](const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary) { FConcertSyncActivity PackageActivity; PackageActivity.ActivityId = InActivityId; PackageActivity.bIgnored = Statements->IsActivityIgnored(InActivityId); PackageActivity.Flags = InFlags; PackageActivity.EndpointId = InEndpointId; PackageActivity.EventTime = InEventTime; PackageActivity.EventType = EConcertSyncActivityEventType::Package; PackageActivity.EventId = InEventId; PackageActivity.EventSummary = MoveTemp(InEventSummary); ESQLitePreparedStatementExecuteRowResult Result = ESQLitePreparedStatementExecuteRowResult::Error; GetPackageEvent(PackageActivity.EventId, [&InCallback, &Result, BasePart = MoveTemp(PackageActivity)](FConcertSyncPackageEventData& PackageEventPart) mutable { Result = InCallback(MoveTemp(BasePart), PackageEventPart) == EBreakBehavior::Continue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; }); return Result; })
```

<a id="sym-145550"></a>

## FConcertSyncSessionDatabase::EnumeratePackageActivities::__anonde4134671802

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2230 · function

```
FConcertSyncSessionDatabase::EnumeratePackageActivities::__anonde4134671802(const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary)
```

Лямбда AST · строки 2230–2249

```
2229 Захват лямбды — [this, &InCallback]
2231 Объявляет — FConcertSyncActivity PackageActivity;
2232 Записывает в PackageActivity.ActivityId значение InActivityId
2233 Записывает в PackageActivity.bIgnored значение Statements->IsActivityIgnored(InActivityId)
2234 Записывает в PackageActivity.Flags значение InFlags
2235 Записывает в PackageActivity.EndpointId значение InEndpointId
2236 Записывает в PackageActivity.EventTime значение InEventTime
2237 Записывает в PackageActivity.EventType значение EConcertSyncActivityEventType::Package
2238 Записывает в PackageActivity.EventId значение InEventId
2239 Записывает в PackageActivity.EventSummary значение MoveTemp(InEventSummary)
2241 Объявляет — ESQLitePreparedStatementExecuteRowResult Result = ESQLitePreparedStatementExecuteRowResult::Error;
2242 Вызывает GetPackageEvent(PackageActivity.EventId, [&InCallback, &Result, BasePart = MoveTemp(PackageActivity)](FConcertSyncPackageEventData& PackageEventPart) mutable { Result = InCallback(MoveTemp(BasePart), PackageEventPart) == EBreakBehavior::Continue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
2248 Возвращает Result
```

<a id="sym-145551"></a>

## FConcertSyncSessionDatabase::EnumeratePackageActivities::__anonde4134671802::__anonde4134671902

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2243 · function

```
FConcertSyncSessionDatabase::EnumeratePackageActivities::__anonde4134671802::__anonde4134671902(FConcertSyncPackageEventData& PackageEventPart)
```

Лямбда AST · строки 2243–2247

```
2242 Захват лямбды — [&InCallback, &Result, BasePart = MoveTemp(PackageActivity)]
2244 Записывает в Result значение InCallback(MoveTemp(BasePart), PackageEventPart) == EBreakBehavior::Continue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145552"></a>

## FConcertSyncSessionDatabase::EnumerateReplicationActivities

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2252 · function

```
bool FConcertSyncSessionDatabase::EnumerateReplicationActivities(TFunctionRef<bool (FConcertSyncReplicationActivity &&)> InCallback) const
```

AST · строки 2252–2273

```
2254 Возвращает Statements->GetAllActivityDataForEventType(EConcertSyncActivityEventType::Replication, [this, &InCallback](const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary) { FConcertSyncReplicationActivity ReplicationActivity; ReplicationActivity.ActivityId = InActivityId; ReplicationActivity.bIgnored = Statements->IsActivityIgnored(InActivityId); ReplicationActivity.Flags = InFlags; ReplicationActivity.EndpointId = InEndpointId; ReplicationActivity.EventTime = InEventTime; ReplicationActivity.EventType = EConcertSyncActivityEventType::Transaction; ReplicationActivity.EventId = InEventId; ReplicationActivity.EventSummary = MoveTemp(InEventSummary); if (GetReplicationEvent(ReplicationActivity.EventId, ReplicationActivity.EventData)) { return InCallback(MoveTemp(ReplicationActivity)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; } return ESQLitePreparedStatementExecuteRowResult::Error; })
```

<a id="sym-145553"></a>

## FConcertSyncSessionDatabase::EnumerateReplicationActivities::__anonde4134671a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2255 · function

```
FConcertSyncSessionDatabase::EnumerateReplicationActivities::__anonde4134671a02(const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary)
```

Лямбда AST · строки 2255–2272

```
2254 Захват лямбды — [this, &InCallback]
2256 Объявляет — FConcertSyncReplicationActivity ReplicationActivity;
2257 Записывает в ReplicationActivity.ActivityId значение InActivityId
2258 Записывает в ReplicationActivity.bIgnored значение Statements->IsActivityIgnored(InActivityId)
2259 Записывает в ReplicationActivity.Flags значение InFlags
2260 Записывает в ReplicationActivity.EndpointId значение InEndpointId
2261 Записывает в ReplicationActivity.EventTime значение InEventTime
2262 Записывает в ReplicationActivity.EventType значение EConcertSyncActivityEventType::Transaction
2263 Записывает в ReplicationActivity.EventId значение InEventId
2264 Записывает в ReplicationActivity.EventSummary значение MoveTemp(InEventSummary)
2265 Если (GetReplicationEvent(ReplicationActivity.EventId, ReplicationActivity.EventData))
2267   Возвращает InCallback(MoveTemp(ReplicationActivity)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
2271 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145554"></a>

## FConcertSyncSessionDatabase::EnumerateActivitiesForEventType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2275 · function

```
bool FConcertSyncSessionDatabase::EnumerateActivitiesForEventType(const EConcertSyncActivityEventType InEventType,FIterateActivityFunc InCallback) const
```

AST · строки 2275–2292

```
2277 Возвращает Statements->GetAllActivityDataForEventType(InEventType, [this, InEventType, &InCallback](const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary) { FConcertSyncActivity Activity; Activity.ActivityId = InActivityId; Activity.bIgnored = Statements->IsActivityIgnored(InActivityId); Activity.Flags = InFlags; Activity.EndpointId = InEndpointId; Activity.EventTime = InEventTime; Activity.EventType = InEventType; Activity.EventId = InEventId; Activity.EventSummary = MoveTemp(InEventSummary); return InCallback(MoveTemp(Activity)) == EBreakBehavior::Continue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
```

<a id="sym-145555"></a>

## FConcertSyncSessionDatabase::EnumerateActivitiesForEventType::__anonde4134671b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2278 · function

```
FConcertSyncSessionDatabase::EnumerateActivitiesForEventType::__anonde4134671b02(const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary)
```

Лямбда AST · строки 2278–2291

```
2277 Захват лямбды — [this, InEventType, &InCallback]
2279 Объявляет — FConcertSyncActivity Activity;
2280 Записывает в Activity.ActivityId значение InActivityId
2281 Записывает в Activity.bIgnored значение Statements->IsActivityIgnored(InActivityId)
2282 Записывает в Activity.Flags значение InFlags
2283 Записывает в Activity.EndpointId значение InEndpointId
2284 Записывает в Activity.EventTime значение InEventTime
2285 Записывает в Activity.EventType значение InEventType
2286 Записывает в Activity.EventId значение InEventId
2287 Записывает в Activity.EventSummary значение MoveTemp(InEventSummary)
2288 Возвращает InCallback(MoveTemp(Activity)) == EBreakBehavior::Continue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145556"></a>

## FConcertSyncSessionDatabase::EnumerateActivitiesInRange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2294 · function

```
bool FConcertSyncSessionDatabase::EnumerateActivitiesInRange(const int64 InFirstActivityId,const int64 InMaxNumActivities,FIterateActivityFunc InCallback) const
```

AST · строки 2294–2311

```
2296 Возвращает Statements->GetActivityDataInRange(InFirstActivityId, InMaxNumActivities, [this, &InCallback](const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const EConcertSyncActivityEventType InEventType, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary) { FConcertSyncActivity Activity; Activity.ActivityId = InActivityId; Activity.bIgnored = Statements->IsActivityIgnored(InActivityId); Activity.Flags = InFlags; Activity.EndpointId = InEndpointId; Activity.EventTime = InEventTime; Activity.EventType = InEventType; Activity.EventId = InEventId; Activity.EventSummary = MoveTemp(InEventSummary); return InCallback(MoveTemp(Activity)) == EBreakBehavior::Continue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
```

<a id="sym-145557"></a>

## FConcertSyncSessionDatabase::EnumerateActivitiesInRange::__anonde4134671c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2297 · function

```
FConcertSyncSessionDatabase::EnumerateActivitiesInRange::__anonde4134671c02(const int64 InActivityId, const EConcertSyncActivityFlags InFlags, const FGuid& InEndpointId, const FDateTime InEventTime, const EConcertSyncActivityEventType InEventType, const int64 InEventId, FConcertSessionSerializedPayload&& InEventSummary)
```

Лямбда AST · строки 2297–2310

```
2296 Захват лямбды — [this, &InCallback]
2298 Объявляет — FConcertSyncActivity Activity;
2299 Записывает в Activity.ActivityId значение InActivityId
2300 Записывает в Activity.bIgnored значение Statements->IsActivityIgnored(InActivityId)
2301 Записывает в Activity.Flags значение InFlags
2302 Записывает в Activity.EndpointId значение InEndpointId
2303 Записывает в Activity.EventTime значение InEventTime
2304 Записывает в Activity.EventType значение InEventType
2305 Записывает в Activity.EventId значение InEventId
2306 Записывает в Activity.EventSummary значение MoveTemp(InEventSummary)
2307 Возвращает InCallback(MoveTemp(Activity)) == EBreakBehavior::Continue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145558"></a>

## FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypes

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2313 · function

```
bool FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypes(TFunctionRef<bool (int64,EConcertSyncActivityEventType)> InCallback) const
```

AST · строки 2313–2321

```
2315 Возвращает Statements->GetAllActivityIdAndEventTypes([&InCallback](const int64 InActivityId, const EConcertSyncActivityEventType InEventType) { return InCallback(InActivityId, InEventType) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
```

<a id="sym-145559"></a>

## FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypes::__anonde4134671d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2316 · function

```
FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypes::__anonde4134671d02(const int64 InActivityId, const EConcertSyncActivityEventType InEventType)
```

Лямбда AST · строки 2316–2320

```
2315 Захват лямбды — [&InCallback]
2317 Возвращает InCallback(InActivityId, InEventType) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145560"></a>

## FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypesInRange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2323 · function

```
bool FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypesInRange(const int64 InFirstActivityId,const int64 InMaxNumActivities,TFunctionRef<bool (int64,EConcertSyncActivityEventType)> InCallback) const
```

AST · строки 2323–2331

```
2325 Возвращает Statements->GetActivityIdAndEventTypesInRange(InFirstActivityId, InMaxNumActivities, [&InCallback](const int64 InActivityId, const EConcertSyncActivityEventType InEventType) { return InCallback(InActivityId, InEventType) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
```

<a id="sym-145561"></a>

## FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypesInRange::__anonde4134671e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2326 · function

```
FConcertSyncSessionDatabase::EnumerateActivityIdsAndEventTypesInRange::__anonde4134671e02(const int64 InActivityId, const EConcertSyncActivityEventType InEventType)
```

Лямбда AST · строки 2326–2330

```
2325 Захват лямбды — [&InCallback]
2327 Возвращает InCallback(InActivityId, InEventType) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145562"></a>

## FConcertSyncSessionDatabase::EnumerateActivityIdsWithEventTypesAndFlagsInRange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2333 · function

```
bool FConcertSyncSessionDatabase::EnumerateActivityIdsWithEventTypesAndFlagsInRange(const int64 InFirstActivityId,const int64 InMaxNumActivities,TFunctionRef<bool (int64,EConcertSyncActivityEventType,EConcertSyncActivityFlags)> InCallback) const
```

AST · строки 2333–2341

```
2335 Возвращает Statements->GetActivityIdWithEventTypesAndFlagsInRange(InFirstActivityId, InMaxNumActivities, [&InCallback](const int64 InActivityId, const EConcertSyncActivityEventType InEventType, EConcertSyncActivityFlags InFlags) { return InCallback(InActivityId, InEventType, InFlags) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
```

<a id="sym-145563"></a>

## FConcertSyncSessionDatabase::EnumerateActivityIdsWithEventTypesAndFlagsInRange::__anonde4134671f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2336 · function

```
FConcertSyncSessionDatabase::EnumerateActivityIdsWithEventTypesAndFlagsInRange::__anonde4134671f02(const int64 InActivityId, const EConcertSyncActivityEventType InEventType, EConcertSyncActivityFlags InFlags)
```

Лямбда AST · строки 2336–2340

```
2335 Захват лямбды — [&InCallback]
2337 Возвращает InCallback(InActivityId, InEventType, InFlags) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145564"></a>

## FConcertSyncSessionDatabase::GetActivityMaxId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2343 · function

```
bool FConcertSyncSessionDatabase::GetActivityMaxId(int64 & OutActivityId) const
```

Возвращает результат Statements->GetActivityMaxId с аргументами OutActivityId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2343–2346

```
2345 Возвращает Statements->GetActivityMaxId(OutActivityId)
```

<a id="sym-145565"></a>

## FConcertSyncSessionDatabase::SetEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2348 · function

```
bool FConcertSyncSessionDatabase::SetEndpoint(const FGuid & InEndpointId,const FConcertSyncEndpointData & InEndpointData)
```

Возвращает результат Statements->SetEndpointData с аргументами InEndpointId, InEndpointData.ClientInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2348–2351

```
2350 Возвращает Statements->SetEndpointData(InEndpointId, InEndpointData.ClientInfo)
```

<a id="sym-145566"></a>

## FConcertSyncSessionDatabase::GetEndpoint

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2353 · function

```
bool FConcertSyncSessionDatabase::GetEndpoint(const FGuid & InEndpointId,FConcertSyncEndpointData & OutEndpointData) const
```

Возвращает результат Statements->GetEndpointDataForId с аргументами InEndpointId, OutEndpointData.ClientInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2353–2356

```
2355 Возвращает Statements->GetEndpointDataForId(InEndpointId, OutEndpointData.ClientInfo)
```

<a id="sym-145567"></a>

## FConcertSyncSessionDatabase::EnumerateEndpoints

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2358 · function

```
bool FConcertSyncSessionDatabase::EnumerateEndpoints(TFunctionRef<bool (FConcertSyncEndpointIdAndData &&)> InCallback) const
```

AST · строки 2358–2369

```
2360 Возвращает Statements->GetAllEndpointData([&InCallback](const FGuid& InEndpointId, FConcertClientInfo&& InClientInfo) { FConcertSyncEndpointIdAndData EndpointData; EndpointData.EndpointId = InEndpointId; EndpointData.EndpointData.ClientInfo = MoveTemp(InClientInfo); return InCallback(MoveTemp(EndpointData)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
```

<a id="sym-145568"></a>

## FConcertSyncSessionDatabase::EnumerateEndpoints::__anonde4134672002

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2361 · function

```
FConcertSyncSessionDatabase::EnumerateEndpoints::__anonde4134672002(const FGuid& InEndpointId, FConcertClientInfo&& InClientInfo)
```

Лямбда AST · строки 2361–2368

```
2360 Захват лямбды — [&InCallback]
2362 Объявляет — FConcertSyncEndpointIdAndData EndpointData;
2363 Записывает в EndpointData.EndpointId значение InEndpointId
2364 Записывает в EndpointData.EndpointData.ClientInfo значение MoveTemp(InClientInfo)
2365 Возвращает InCallback(MoveTemp(EndpointData)) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145569"></a>

## FConcertSyncSessionDatabase::EnumerateEndpointIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2371 · function

```
bool FConcertSyncSessionDatabase::EnumerateEndpointIds(TFunctionRef<bool (FGuid)> InCallback) const
```

AST · строки 2371–2379

```
2373 Возвращает Statements->GetAllEndpointIds([&InCallback](const FGuid& InEndpointId) { return InCallback(InEndpointId) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
```

<a id="sym-145570"></a>

## FConcertSyncSessionDatabase::EnumerateEndpointIds::__anonde4134672102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2374 · function

```
FConcertSyncSessionDatabase::EnumerateEndpointIds::__anonde4134672102(const FGuid& InEndpointId)
```

Лямбда AST · строки 2374–2378

```
2373 Захват лямбды — [&InCallback]
2375 Возвращает InCallback(InEndpointId) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145571"></a>

## FConcertSyncSessionDatabase::SetActivityIgnoredState

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2381 · function

```
bool FConcertSyncSessionDatabase::SetActivityIgnoredState(const int64 InActivityId,const bool InIsIgnored)
```

AST · строки 2381–2386

```
2383 Возвращает InIsIgnored ? Statements->IgnoreActivity(InActivityId) : Statements->PerceiveActivity(InActivityId)
```

<a id="sym-145572"></a>

## FConcertSyncSessionDatabase::AddConnectionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2388 · function

```
bool FConcertSyncSessionDatabase::AddConnectionEvent(const FConcertSyncConnectionEvent & InConnectionEvent,int64 & OutConnectionEventId)
```

Возвращает результат Statements->AddConnectionEvent с аргументами InConnectionEvent.ConnectionEventType, OutConnectionEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2388–2391

```
2390 Возвращает Statements->AddConnectionEvent(InConnectionEvent.ConnectionEventType, OutConnectionEventId)
```

<a id="sym-145573"></a>

## FConcertSyncSessionDatabase::SetConnectionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2393 · function

```
bool FConcertSyncSessionDatabase::SetConnectionEvent(const int64 InConnectionEventId,const FConcertSyncConnectionEvent & InConnectionEvent)
```

Возвращает результат Statements->SetConnectionEvent с аргументами InConnectionEventId, InConnectionEvent.ConnectionEventType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2393–2396

```
2395 Возвращает Statements->SetConnectionEvent(InConnectionEventId, InConnectionEvent.ConnectionEventType)
```

<a id="sym-145574"></a>

## FConcertSyncSessionDatabase::GetConnectionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2398 · function

```
bool FConcertSyncSessionDatabase::GetConnectionEvent(const int64 InConnectionEventId,FConcertSyncConnectionEvent & OutConnectionEvent) const
```

Возвращает результат Statements->GetConnectionEventForId с аргументами InConnectionEventId, OutConnectionEvent.ConnectionEventType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2398–2401

```
2400 Возвращает Statements->GetConnectionEventForId(InConnectionEventId, OutConnectionEvent.ConnectionEventType)
```

<a id="sym-145575"></a>

## FConcertSyncSessionDatabase::AddLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2403 · function

```
bool FConcertSyncSessionDatabase::AddLockEvent(const FConcertSyncLockEvent & InLockEvent,int64 & OutLockEventId)
```

AST · строки 2403–2410

```
2405 Если (Statements->AddLockEvent(InLockEvent.LockEventType, OutLockEventId))
2407   Возвращает MapResourceNamesForLock(OutLockEventId, InLockEvent.ResourceNames)
2409 Возвращает false
```

<a id="sym-145576"></a>

## FConcertSyncSessionDatabase::SetLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2412 · function

```
bool FConcertSyncSessionDatabase::SetLockEvent(const int64 InLockEventId,const FConcertSyncLockEvent & InLockEvent)
```

AST · строки 2412–2419

```
2414 Если (Statements->SetLockEvent(InLockEventId, InLockEvent.LockEventType))
2416   Возвращает MapResourceNamesForLock(InLockEventId, InLockEvent.ResourceNames)
2418 Возвращает false
```

<a id="sym-145577"></a>

## FConcertSyncSessionDatabase::GetLockEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2421 · function

```
bool FConcertSyncSessionDatabase::GetLockEvent(const int64 InLockEventId,FConcertSyncLockEvent & OutLockEvent) const
```

AST · строки 2421–2434

```
2423 Если (Statements->GetLockEventForId(InLockEventId, OutLockEvent.LockEventType))
2425   Вызывает OutLockEvent.ResourceNames.Reset()
2426   Возвращает Statements->GetObjectNameIdsForLockEventId(InLockEventId, [this, &OutLockEvent](const int64 InObjectNameId) { return GetObjectPathName(InObjectNameId, OutLockEvent.ResourceNames.AddDefaulted_GetRef()) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Error; })
2433 Возвращает false
```

<a id="sym-145578"></a>

## FConcertSyncSessionDatabase::GetLockEvent::__anonde4134672202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2427 · function

```
FConcertSyncSessionDatabase::GetLockEvent::__anonde4134672202(const int64 InObjectNameId)
```

Лямбда AST · строки 2427–2431

```
2426 Захват лямбды — [this, &OutLockEvent]
2428 Возвращает GetObjectPathName(InObjectNameId, OutLockEvent.ResourceNames.AddDefaulted_GetRef()) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145579"></a>

## FConcertSyncSessionDatabase::AddTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2436 · function

```
bool FConcertSyncSessionDatabase::AddTransactionEvent(const FConcertSyncTransactionEvent & InTransactionEvent,int64 & OutTransactionEventId)
```

AST · строки 2436–2446

```
2439 Если (!GetTransactionMaxEventId(OutTransactionEventId) || OutTransactionEventId == MAX_int64)
2441   Возвращает false
2443 Операция — ++OutTransactionEventId
2445 Возвращает SetTransactionEvent(OutTransactionEventId, InTransactionEvent)
```

<a id="sym-145580"></a>

## FConcertSyncSessionDatabase::UpdateTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2448 · function

```
bool FConcertSyncSessionDatabase::UpdateTransactionEvent(const int64 InTransactionEventId,const FConcertSyncTransactionEvent & InTransactionEvent)
```

AST · строки 2448–2460

```
2450 Объявляет — int64 MaxTransactionEventId;
2451 Если (GetTransactionMaxEventId(MaxTransactionEventId) && InTransactionEventId <= MaxTransactionEventId)
2453   Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
2454   Возвращает ScopedTransaction.CommitOrRollback( SetTransactionEvent(InTransactionEventId, InTransactionEvent) )
2459 Возвращает false
```

<a id="sym-145581"></a>

## FConcertSyncSessionDatabase::SetTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2462 · function

```
bool FConcertSyncSessionDatabase::SetTransactionEvent(const int64 InTransactionEventId,const FConcertSyncTransactionEvent & InTransactionEvent,const bool bMetaDataOnly)
```

AST · строки 2462–2485

```
2465 Объявляет — const FString TransactionDataFilename = TransactionDataUtil::GetDataFilename(InTransactionEventId);
2466 Объявляет — const FString TransactionDataPathname = TransactionDataUtil::GetDataPath(SessionPath) / TransactionDataFilename;
2468 Объявляет — FStructOnScope Transaction(FConcertTransactionFinalizedEvent::StaticStruct(), (uint8*)&InTransactionEvent.Transaction);
2469 Если (!bMetaDataOnly)
2471   Если (!SaveTransaction(TransactionDataPathname, Transaction))
2473     Возвращает false
2478 Если (Statements->SetTransactionEvent(InTransactionEventId, TransactionDataFilename))
2480   Возвращает MapPackageNamesForTransaction(InTransactionEventId, InTransactionEvent.Transaction) && MapObjectNamesForTransaction(InTransactionEventId, InTransactionEvent.Transaction)
2484 Возвращает false
```

<a id="sym-145582"></a>

## FConcertSyncSessionDatabase::GetTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2487 · function

```
bool FConcertSyncSessionDatabase::GetTransactionEvent(const int64 InTransactionEventId,FConcertSyncTransactionEvent & OutTransactionEvent,const bool InMetaDataOnly) const
```

AST · строки 2487–2508

```
2489 Объявляет — FString DataFilename;
2490 Если (Statements->GetTransactionEventForId(InTransactionEventId, DataFilename))
2492   Если (InMetaDataOnly)
2494     Записывает в OutTransactionEvent.Transaction значение FConcertTransactionFinalizedEvent()
2495     Возвращает true
2498   Объявляет — const FString TransactionDataPathname = TransactionDataUtil::GetDataPath(SessionPath) / DataFilename;
2500   Объявляет — FStructOnScope Transaction(FConcertTransactionFinalizedEvent::StaticStruct(), (uint8*)&OutTransactionEvent.Transaction);
2501   Если (LoadTransaction(TransactionDataPathname, Transaction))
2503     Возвращает true
2507 Возвращает false
```

<a id="sym-145583"></a>

## FConcertSyncSessionDatabase::GetReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2510 · function

```
bool FConcertSyncSessionDatabase::GetReplicationEvent(const int64 InReplicationEventId,FConcertSyncReplicationEvent & OutReplicationEvent) const
```

Возвращает результат Statements->GetReplicationEventForId с аргументами InReplicationEventId, OutReplicationEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2510–2513

```
2512 Возвращает Statements->GetReplicationEventForId(InReplicationEventId, OutReplicationEvent)
```

<a id="sym-145584"></a>

## FConcertSyncSessionDatabase::GetTransactionMaxEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2515 · function

```
bool FConcertSyncSessionDatabase::GetTransactionMaxEventId(int64 & OutTransactionEventId) const
```

Возвращает результат Statements->GetTransactionMaxEventId с аргументами OutTransactionEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2515–2518

```
2517 Возвращает Statements->GetTransactionMaxEventId(OutTransactionEventId)
```

<a id="sym-145585"></a>

## FConcertSyncSessionDatabase::IsLiveTransactionEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2520 · function

```
bool FConcertSyncSessionDatabase::IsLiveTransactionEvent(const int64 InTransactionEventId,bool & OutIsLive) const
```

AST · строки 2520–2537

```
2522 Записывает в OutIsLive значение false
2523 Возвращает Statements->GetPackageNameIdsForTransactionEventId(InTransactionEventId, [this, InTransactionEventId, &OutIsLive](const int64 InPackageNameId) { int64 HeadTransactionEventIdAtLastSave = 0; if (!Statements->GetUnmutedPackageTransactionEventIdAtLastSave(InPackageNameId, HeadTransactionEventIdAtLastSave)) { return ESQLitePreparedStatementExecuteRowResult::Error; } if (InTransactionEventId > HeadTransactionEventIdAtLastSave) { OutIsLive = true; return ESQLitePreparedStatementExecuteRowResult::Stop; } return ESQLitePreparedStatementExecuteRowResult::Continue; })
```

<a id="sym-145586"></a>

## FConcertSyncSessionDatabase::IsLiveTransactionEvent::__anonde4134672302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2524 · function

```
FConcertSyncSessionDatabase::IsLiveTransactionEvent::__anonde4134672302(const int64 InPackageNameId)
```

Лямбда AST · строки 2524–2536

```
2523 Захват лямбды — [this, InTransactionEventId, &OutIsLive]
2525 Объявляет — int64 HeadTransactionEventIdAtLastSave = 0;
2526 Если (!Statements->GetUnmutedPackageTransactionEventIdAtLastSave(InPackageNameId, HeadTransactionEventIdAtLastSave))
2528   Возвращает ESQLitePreparedStatementExecuteRowResult::Error
2530 Если (InTransactionEventId > HeadTransactionEventIdAtLastSave)
2532   Записывает в OutIsLive значение true
2533   Возвращает ESQLitePreparedStatementExecuteRowResult::Stop
2535 Возвращает ESQLitePreparedStatementExecuteRowResult::Continue
```

<a id="sym-145587"></a>

## FConcertSyncSessionDatabase::GetLiveTransactionEventIds

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2539 · function

```
bool FConcertSyncSessionDatabase::GetLiveTransactionEventIds(TArray<int64> & OutTransactionEventIds) const
```

AST · строки 2539–2565

```
2541 Вызывает OutTransactionEventIds.Reset()
2543 Объявляет — bool bResult = false;
2545 Объявляет — TSet<int64> TransactionEventIdsSet;
2546 Записывает в bResult значение Statements->GetPackageNameIdsWithTransactions([this, &TransactionEventIdsSet](const int64 InPackageNameId) { const bool bInnerResult = EnumerateLiveTransactionEventIdsForPackage(InPackageNameId, [&TransactionEventIdsSet](const int64 InTransactionEventId) { TransactionEventIdsSet.Add(InTransactionEventId); return true; }); return bInnerResult ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Error; })
2558 Если (bResult)
2560   Записывает в OutTransactionEventIds значение TransactionEventIdsSet.Array()
2561   Вызывает OutTransactionEventIds.Sort()
2564 Возвращает bResult
```

<a id="sym-145588"></a>

## FConcertSyncSessionDatabase::GetLiveTransactionEventIds::__anonde4134672402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2547 · function

```
FConcertSyncSessionDatabase::GetLiveTransactionEventIds::__anonde4134672402(const int64 InPackageNameId)
```

Лямбда AST · строки 2547–2556

```
2546 Захват лямбды — [this, &TransactionEventIdsSet]
2548 Объявляет — const bool bInnerResult = EnumerateLiveTransactionEventIdsForPackage(InPackageNameId, [&TransactionEventIdsSet](const int64 InTransactionEventId) { TransactionEventIdsSet.Add(InTransactionEventId); return true; });
2553 Возвращает bInnerResult ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145589"></a>

## FConcertSyncSessionDatabase::GetLiveTransactionEventIds::__anonde4134672402::__anonde4134672502

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2549 · function

```
FConcertSyncSessionDatabase::GetLiveTransactionEventIds::__anonde4134672402::__anonde4134672502(const int64 InTransactionEventId)
```

Лямбда AST · строки 2549–2552

```
2548 Захват лямбды — [&TransactionEventIdsSet]
2550 Вызывает TransactionEventIdsSet.Add(InTransactionEventId)
2551 Возвращает true
```

<a id="sym-145590"></a>

## FConcertSyncSessionDatabase::GetLiveTransactionEventIdsForPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2567 · function

```
bool FConcertSyncSessionDatabase::GetLiveTransactionEventIdsForPackage(const FName InPackageName,TArray<int64> & OutTransactionEventIds) const
```

AST · строки 2567–2575

```
2569 Вызывает OutTransactionEventIds.Reset()
2570 Возвращает EnumerateLiveTransactionEventIdsForPackage(InPackageName, [&OutTransactionEventIds](const int64 InTransactionEventId) { OutTransactionEventIds.Add(InTransactionEventId); return true; })
```

<a id="sym-145591"></a>

## FConcertSyncSessionDatabase::GetLiveTransactionEventIdsForPackage::__anonde4134672602

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2571 · function

```
FConcertSyncSessionDatabase::GetLiveTransactionEventIdsForPackage::__anonde4134672602(const int64 InTransactionEventId)
```

Лямбда AST · строки 2571–2574

```
2570 Захват лямбды — [&OutTransactionEventIds]
2572 Вызывает OutTransactionEventIds.Add(InTransactionEventId)
2573 Возвращает true
```

<a id="sym-145592"></a>

## FConcertSyncSessionDatabase::PackageHasLiveTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2577 · function

```
bool FConcertSyncSessionDatabase::PackageHasLiveTransactions(const FName InPackageName,bool & OutHasLiveTransaction) const
```

AST · строки 2577–2585

```
2579 Записывает в OutHasLiveTransaction значение false
2580 Возвращает EnumerateLiveTransactionEventIdsForPackage(InPackageName, [&OutHasLiveTransaction](const int64) { OutHasLiveTransaction = true; return false; })
```

<a id="sym-145593"></a>

## FConcertSyncSessionDatabase::PackageHasLiveTransactions::__anonde4134672702

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2581 · function

```
FConcertSyncSessionDatabase::PackageHasLiveTransactions::__anonde4134672702(const int64)
```

Лямбда AST · строки 2581–2584

```
2580 Захват лямбды — [&OutHasLiveTransaction]
2582 Записывает в OutHasLiveTransaction значение true
2583 Возвращает false
```

<a id="sym-145594"></a>

## FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2587 · function

```
bool FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage(const FName InPackageName,TFunctionRef<bool (int64)> InCallback) const
```

AST · строки 2587–2596

```
2589 Объявляет — int64 PackageNameId = 0;
2590 Если (!GetPackageNameId(InPackageName, PackageNameId))
2593   Возвращает true
2595 Возвращает EnumerateLiveTransactionEventIdsForPackage(PackageNameId, InCallback)
```

<a id="sym-145595"></a>

## FConcertSyncSessionDatabase::EnumeratePackageNamesWithLiveTransactions

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2598 · function

```
bool FConcertSyncSessionDatabase::EnumeratePackageNamesWithLiveTransactions(TFunctionRef<bool (FName)> InCallback) const
```

AST · строки 2598–2619

```
2600 Возвращает Statements->GetPackageNameIdsMaxTransactionId([this, &InCallback](const int64 InPackageNameId, const int64 InMaxTransactionEventId) { // Get the transaction id at last save, if the max transaction id for a package name id is greater than its transaction id at last save, it has live transactions int64 HeadTransactionEventIdAtLastSave = 0; Statements->GetUnmutedPackageTransactionEventIdAtLastSave(InPackageNameId, HeadTransactionEventIdAtLastSave); if (InMaxTransactionEventId > HeadTransactionEventIdAtLastSave) { FName PackageName; if (GetPackageName(InPackageNameId, PackageName)) { return InCallback(PackageName) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; } return ESQLitePreparedStatementExecuteRowResult::Error; } return ESQLitePreparedStatementExecuteRowResult::Continue; })
```

<a id="sym-145596"></a>

## FConcertSyncSessionDatabase::EnumeratePackageNamesWithLiveTransactions::__anonde4134672802

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2601 · function

```
FConcertSyncSessionDatabase::EnumeratePackageNamesWithLiveTransactions::__anonde4134672802(const int64 InPackageNameId, const int64 InMaxTransactionEventId)
```

Лямбда AST · строки 2601–2618

```
2600 Захват лямбды — [this, &InCallback]
2603 Объявляет — int64 HeadTransactionEventIdAtLastSave = 0;
2604 Вызывает Statements->GetUnmutedPackageTransactionEventIdAtLastSave(InPackageNameId, HeadTransactionEventIdAtLastSave)
2606 Если (InMaxTransactionEventId > HeadTransactionEventIdAtLastSave)
2608   Объявляет — FName PackageName;
2609   Если (GetPackageName(InPackageNameId, PackageName))
2611     Возвращает InCallback(PackageName) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
2615   Возвращает ESQLitePreparedStatementExecuteRowResult::Error
2617 Возвращает ESQLitePreparedStatementExecuteRowResult::Continue
```

<a id="sym-145597"></a>

## FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2621 · function

```
bool FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage(const int64 InPackageNameId,TFunctionRef<bool (int64)> InCallback) const
```

AST · строки 2621–2635

```
2623 Объявляет — int64 HeadTransactionEventIdAtLastSave = 0;
2624 Если (!Statements->GetUnmutedPackageTransactionEventIdAtLastSave(InPackageNameId, HeadTransactionEventIdAtLastSave) || HeadTransactionEventIdAtLastSave == MAX_int64)
2626   Возвращает false
2629 Возвращает Statements->GetTransactionEventIdsInRangeForPackageNameId(InPackageNameId, HeadTransactionEventIdAtLastSave + 1, [&InCallback](const int64 InTransactionEventId) { return InCallback(InTransactionEventId) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; })
```

<a id="sym-145598"></a>

## FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage::__anonde4134672902

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2630 · function

```
FConcertSyncSessionDatabase::EnumerateLiveTransactionEventIdsForPackage::__anonde4134672902(const int64 InTransactionEventId)
```

Лямбда AST · строки 2630–2634

```
2629 Захват лямбды — [&InCallback]
2631 Возвращает InCallback(InTransactionEventId) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-145599"></a>

## FConcertSyncSessionDatabase::AddDummyPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2637 · function

```
bool FConcertSyncSessionDatabase::AddDummyPackageEvent(const FName InPackageName,int64 & OutPackageEventId)
```

AST · строки 2637–2678

```
2639 Объявляет — auto AddDummyPackageEventImpl = [this, InPackageName, &OutPackageEventId]() { // Find the head package event info { int64 PackageNameId = 0; if (GetPackageNameId(InPackageName, PackageNameId) && Statements->GetPackageHeadEventId(PackageNameId, OutPackageEventId) && OutPackageEventId > 0) { // If the head package event is a dummy event with no activity associated with it, we'll re-use the head package event, otherwise we'll add a new one FString FoundDataFilename; FConcertPackageInfo PackageInfo; int64 PackageRevision; if (Statements->GetPackageEventForId(OutPackageEventId, PackageRevision, PackageInfo, FoundDataFilename)) { if (PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Dummy) { // Does this package have associated activity? If so, we need to keep it as-is FConcertSyncActivity FoundActivity; if (!GetActivityForEvent(OutPackageEventId, EConcertSyncActivityEventType::Package, FoundActivity)) { // Update this package event return Statements->GetTransactionMaxEventId(PackageInfo.TransactionEventIdAtSave) && Statements->SetPackageEvent(OutPackageEventId, PackageNameId, PackageRevision, PackageInfo.TransactionEventIdAtSave, PackageInfo, FoundDataFilename); } } } } } // Add a new package event FConcertPackageInfo DummyPackageInfo; FConcertPackageDataStream DummyPackageDataStream; DummyPackageInfo.PackageName = InPackageName; DummyPackageInfo.PackageUpdateType = EConcertPackageUpdateType::Dummy; return Statements->GetTransactionMaxEventId(DummyPackageInfo.TransactionEventIdAtSave) && AddPackageEvent(DummyPackageInfo, DummyPackageDataStream, OutPackageEventId); };
2676 Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
2677 Возвращает ScopedTransaction.CommitOrRollback(AddDummyPackageEventImpl())
```

<a id="sym-145600"></a>

## FConcertSyncSessionDatabase::AddDummyPackageEvent::__anonde4134672a02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2640 · function

```
FConcertSyncSessionDatabase::AddDummyPackageEvent::__anonde4134672a02()
```

Лямбда AST · строки 2640–2674

```
2639 Захват лямбды — [this, InPackageName, &OutPackageEventId]
2643 Объявляет — int64 PackageNameId = 0;
2644 Если (GetPackageNameId(InPackageName, PackageNameId) && Statements->GetPackageHeadEventId(PackageNameId, OutPackageEventId) && OutPackageEventId > 0)
2647   Объявляет — FString FoundDataFilename;
2648   Объявляет — FConcertPackageInfo PackageInfo;
2649   Объявляет — int64 PackageRevision;
2650   Если (Statements->GetPackageEventForId(OutPackageEventId, PackageRevision, PackageInfo, FoundDataFilename))
2652     Если (PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Dummy)
2655       Объявляет — FConcertSyncActivity FoundActivity;
2656       Если (!GetActivityForEvent(OutPackageEventId, EConcertSyncActivityEventType::Package, FoundActivity))
2659         Возвращает Statements->GetTransactionMaxEventId(PackageInfo.TransactionEventIdAtSave) && Statements->SetPackageEvent(OutPackageEventId, PackageNameId, PackageRevision, PackageInfo.TransactionEventIdAtSave, PackageInfo, FoundDataFilename)
2668 Объявляет — FConcertPackageInfo DummyPackageInfo;
2669 Объявляет — FConcertPackageDataStream DummyPackageDataStream;
2670 Записывает в DummyPackageInfo.PackageName значение InPackageName
2671 Записывает в DummyPackageInfo.PackageUpdateType значение EConcertPackageUpdateType::Dummy
2672 Возвращает Statements->GetTransactionMaxEventId(DummyPackageInfo.TransactionEventIdAtSave) && AddPackageEvent(DummyPackageInfo, DummyPackageDataStream, OutPackageEventId)
```

<a id="sym-145601"></a>

## FConcertSyncSessionDatabase::AddPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2680 · function

```
bool FConcertSyncSessionDatabase::AddPackageEvent(const FConcertPackageInfo & InPackageInfo,FConcertPackageDataStream & InPackageDataStream,int64 & OutPackageEventId)
```

AST · строки 2680–2698

```
2683 Если (!GetPackageMaxEventId(OutPackageEventId) || OutPackageEventId == MAX_int64)
2685   Возвращает false
2687 Операция — ++OutPackageEventId
2690 Объявляет — int64 PackageRevision = 0;
2691 Если (!GetPackageHeadRevision(InPackageInfo.PackageName, PackageRevision) || PackageRevision == MAX_int64)
2693   Возвращает false
2695 Операция — ++PackageRevision
2697 Возвращает SetPackageEvent(OutPackageEventId, PackageRevision, InPackageInfo, &InPackageDataStream)
```

<a id="sym-145602"></a>

## FConcertSyncSessionDatabase::UpdatePackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2700 · function

```
bool FConcertSyncSessionDatabase::UpdatePackageEvent(const int64 InPackageEventId,FConcertSyncPackageEventData & PackageEventSrc)
```

AST · строки 2700–2712

```
2702 Объявляет — int64 MaxPackageEventId;
2703 Если (GetPackageMaxEventId(MaxPackageEventId) && InPackageEventId <= MaxPackageEventId)
2705   Объявляет — FConcertSyncSessionDatabaseScopedTransaction ScopedTransaction(*Statements);
2706   Возвращает ScopedTransaction.CommitOrRollback( SetPackageEvent(InPackageEventId, PackageEventSrc.MetaData.PackageRevision, PackageEventSrc.MetaData.PackageInfo, &PackageEventSrc.PackageDataStream) )
2711 Возвращает false
```

<a id="sym-145603"></a>

## FConcertSyncSessionDatabase::SetPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2714 · function

```
bool FConcertSyncSessionDatabase::SetPackageEvent(const int64 InPackageEventId,int64 InPackageRevision,const FConcertPackageInfo & InPackageInfo,FConcertPackageDataStream * InPackageDataStream)
```

AST · строки 2714–2746

```
2716 Если (!ensureAlwaysMsgf(InPackageRevision > 0, TEXT("Invalid package revision! Must be greater than zero.")))
2718   Возвращает false
2720 Если (!ensureAlwaysMsgf(!InPackageInfo.PackageName.IsNone(), TEXT("Invalid package name! Must be set.")))
2722   Возвращает false
2726 Объявляет — int64 PackageNameId = 0;
2727 Если (!EnsurePackageNameId(InPackageInfo.PackageName, PackageNameId))
2729   Возвращает false
2733 Объявляет — const FString PackageDataFilename = PackageDataUtil::GetDataFilename(InPackageInfo.PackageName, InPackageRevision);
2735 Если (InPackageDataStream)
2737   Объявляет — const FString DstPackagBlobPathname = PackageDataUtil::GetDataPath(SessionPath) / PackageDataFilename;
2738   Если (!SavePackage(DstPackagBlobPathname, InPackageInfo, *InPackageDataStream))
2740     Возвращает false
2745 Возвращает Statements->SetPackageEvent(InPackageEventId, PackageNameId, InPackageRevision, InPackageInfo.TransactionEventIdAtSave, InPackageInfo, PackageDataFilename)
```

<a id="sym-145604"></a>

## FConcertSyncSessionDatabase::AddReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2748 · function

```
bool FConcertSyncSessionDatabase::AddReplicationEvent(const FConcertSyncReplicationEvent & InReplicationEvent,int64 & OutReplicationEventId)
```

Возвращает результат Statements->AddReplicationData с аргументами InReplicationEvent, OutReplicationEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2748–2751

```
2750 Возвращает Statements->AddReplicationData(InReplicationEvent, OutReplicationEventId)
```

<a id="sym-145605"></a>

## FConcertSyncSessionDatabase::SetReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2753 · function

```
bool FConcertSyncSessionDatabase::SetReplicationEvent(const int64 InReplicationEventId,const FConcertSyncReplicationEvent & InReplicationEvent)
```

Возвращает результат Statements->SetReplicationData с аргументами InReplicationEventId, InReplicationEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2753–2756

```
2755 Возвращает Statements->SetReplicationData(InReplicationEventId, InReplicationEvent)
```

<a id="sym-145606"></a>

## FConcertSyncSessionDatabase::GetPackageEventMetaData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2758 · function

```
bool FConcertSyncSessionDatabase::GetPackageEventMetaData(const int64 InPackageEventId,int64 & OuptPackageRevision,FConcertPackageInfo & OutPackageInfo) const
```

AST · строки 2758–2762

```
2760 Объявляет — FString UnusedDataFilename;
2761 Возвращает Statements->GetPackageEventForId(InPackageEventId, OuptPackageRevision, OutPackageInfo, UnusedDataFilename)
```

<a id="sym-145607"></a>

## FConcertSyncSessionDatabase::GetPackageHeadEventFromName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2764 · function

```
bool FConcertSyncSessionDatabase::GetPackageHeadEventFromName(const FName InPackageName,int64 & OutPackageEventId)
```

AST · строки 2764–2773

```
2766 Объявляет — int64 PackageNameId = 0;
2767 Если (!GetPackageNameId(InPackageName, PackageNameId))
2769   Возвращает false
2772 Возвращает Statements->GetPackageHeadEventId(PackageNameId, OutPackageEventId)
```

<a id="sym-145608"></a>

## FConcertSyncSessionDatabase::GetPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2775 · function

```
bool FConcertSyncSessionDatabase::GetPackageEvent(const int64 InPackageEventId,const TFunctionRef<void (FConcertSyncPackageEventData &)> & PackageEventFn) const
```

AST · строки 2775–2790

```
2777 Объявляет — FString DataFilename;
2778 Объявляет — FConcertSyncPackageEventData PackageEventSrc;
2779 Если (Statements->GetPackageEventForId(InPackageEventId, PackageEventSrc.MetaData.PackageRevision, PackageEventSrc.MetaData.PackageInfo, DataFilename))
2781   Объявляет — const FString PackageDataPathname = PackageDataUtil::GetDataPath(SessionPath) / DataFilename;
2782   Возвращает LoadPackage(PackageDataPathname, [&PackageEventSrc, &PackageEventFn](FConcertPackageDataStream& InPackageDataStream) { PackageEventSrc.PackageDataStream = InPackageDataStream; PackageEventFn(PackageEventSrc); })
2789 Возвращает false
```

<a id="sym-145609"></a>

## FConcertSyncSessionDatabase::GetPackageEvent::__anonde4134672b02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2783 · function

```
FConcertSyncSessionDatabase::GetPackageEvent::__anonde4134672b02(FConcertPackageDataStream& InPackageDataStream)
```

Лямбда AST · строки 2783–2786

```
2782 Захват лямбды — [&PackageEventSrc, &PackageEventFn]
2784 Записывает в PackageEventSrc.PackageDataStream значение InPackageDataStream
2785 Вызывает PackageEventFn(PackageEventSrc)
```

<a id="sym-145610"></a>

## FConcertSyncSessionDatabase::EnumeratePackageNamesWithHeadRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2792 · function

```
bool FConcertSyncSessionDatabase::EnumeratePackageNamesWithHeadRevision(TFunctionRef<bool (FName)> InCallback,bool IgnorePersisted) const
```

AST · строки 2792–2830

```
2795 Если (IgnorePersisted)
2797   Возвращает Statements->GetMaxPackageEventIdAndTransactionEventIdAtSavePerPackageNameId([this, &InCallback](int64 InPackageNameId, int64 InMaxPackageEventId, int64 TransactionEventIdAtSave) { // We enumerate the packages if there isn't an entry in persist events with this MaxPackageEventId or 
			// if the TransactionEventIdAtPersist and TransactionEventIdAtSave doesn't match (in case a dummy event got squashed) int64 PersistEventId = 0, TransactionEventIdAtPersist = 0; if (!Statements->GetPersistEventId(InMaxPackageEventId, PersistEventId, TransactionEventIdAtPersist) || TransactionEventIdAtPersist != TransactionEventIdAtSave) { FName PackageName; if (GetPackageName(InPackageNameId, PackageName)) { return InCallback(PackageName) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; } return ESQLitePreparedStatementExecuteRowResult::Error; } return ESQLitePreparedStatementExecuteRowResult::Continue; })
2819 Возвращает Statements->GetUniquePackageNameIdsForPackageEvents([this, &InCallback](int64 InPackageNameId) { FName PackageName; if (GetPackageName(InPackageNameId, PackageName)) { return InCallback(PackageName) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; } return ESQLitePreparedStatementExecuteRowResult::Error; })
```

<a id="sym-145611"></a>

## FConcertSyncSessionDatabase::EnumeratePackageNamesWithHeadRevision::__anonde4134672c02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2798 · function

```
FConcertSyncSessionDatabase::EnumeratePackageNamesWithHeadRevision::__anonde4134672c02(int64 InPackageNameId, int64 InMaxPackageEventId, int64 TransactionEventIdAtSave)
```

Лямбда AST · строки 2798–2815

```
2797 Захват лямбды — [this, &InCallback]
2801 Объявляет — int64 PersistEventId = 0, TransactionEventIdAtPersist = 0;
2802 Если (!Statements->GetPersistEventId(InMaxPackageEventId, PersistEventId, TransactionEventIdAtPersist) || TransactionEventIdAtPersist != TransactionEventIdAtSave)
2805   Объявляет — FName PackageName;
2806   Если (GetPackageName(InPackageNameId, PackageName))
2808     Возвращает InCallback(PackageName) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
2812   Возвращает ESQLitePreparedStatementExecuteRowResult::Error
2814 Возвращает ESQLitePreparedStatementExecuteRowResult::Continue
```

<a id="sym-145612"></a>

## FConcertSyncSessionDatabase::EnumeratePackageNamesWithHeadRevision::__anonde4134672d02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2820 · function

```
FConcertSyncSessionDatabase::EnumeratePackageNamesWithHeadRevision::__anonde4134672d02(int64 InPackageNameId)
```

Лямбда AST · строки 2820–2829

```
2819 Захват лямбды — [this, &InCallback]
2821 Объявляет — FName PackageName;
2822 Если (GetPackageName(InPackageNameId, PackageName))
2824   Возвращает InCallback(PackageName) ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
2828 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145613"></a>

## FConcertSyncSessionDatabase::EnumerateHeadRevisionPackageData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2832 · function

```
bool FConcertSyncSessionDatabase::EnumerateHeadRevisionPackageData(TFunctionRef<bool (const FConcertPackageInfo &,FConcertPackageDataStream &)> InCallback) const
```

AST · строки 2832–2853

```
2834 Возвращает Statements->GetUniquePackageNameIdsForPackageEvents([this, &InCallback](int64 InPackageNameId) { int64 PackageHeadRevision = 0; if (Statements->GetUnmutedPackageHeadRevision(InPackageNameId, PackageHeadRevision)) { FString DataFilename; FConcertPackageInfo PackageInfo; if (Statements->GetPackageDataForRevision(InPackageNameId, PackageHeadRevision, PackageInfo, DataFilename)) { bool bContinue = true; const FString PackageBlobPathname = PackageDataUtil::GetDataPath(SessionPath) / DataFilename; if (LoadPackage(PackageBlobPathname, [&bContinue, &InCallback, &PackageInfo](FConcertPackageDataStream& InPackageDataStream){ bContinue = InCallback(PackageInfo, InPackageDataStream); })) { return bContinue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop; } } } return ESQLitePreparedStatementExecuteRowResult::Error; })
```

<a id="sym-145614"></a>

## FConcertSyncSessionDatabase::EnumerateHeadRevisionPackageData::__anonde4134672e02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2835 · function

```
FConcertSyncSessionDatabase::EnumerateHeadRevisionPackageData::__anonde4134672e02(int64 InPackageNameId)
```

Лямбда AST · строки 2835–2852

```
2834 Захват лямбды — [this, &InCallback]
2836 Объявляет — int64 PackageHeadRevision = 0;
2837 Если (Statements->GetUnmutedPackageHeadRevision(InPackageNameId, PackageHeadRevision))
2839   Объявляет — FString DataFilename;
2840   Объявляет — FConcertPackageInfo PackageInfo;
2841   Если (Statements->GetPackageDataForRevision(InPackageNameId, PackageHeadRevision, PackageInfo, DataFilename))
2843     Объявляет — bool bContinue = true;
2844     Объявляет — const FString PackageBlobPathname = PackageDataUtil::GetDataPath(SessionPath) / DataFilename;
2845     Если (LoadPackage(PackageBlobPathname, [&bContinue, &InCallback, &PackageInfo](FConcertPackageDataStream& InPackageDataStream){ bContinue = InCallback(PackageInfo, InPackageDataStream); }))
2847       Возвращает bContinue ? ESQLitePreparedStatementExecuteRowResult::Continue : ESQLitePreparedStatementExecuteRowResult::Stop
2851 Возвращает ESQLitePreparedStatementExecuteRowResult::Error
```

<a id="sym-145615"></a>

## FConcertSyncSessionDatabase::EnumerateHeadRevisionPackageData::__anonde4134672e02::__anonde4134672f02

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2845 · function

```
FConcertSyncSessionDatabase::EnumerateHeadRevisionPackageData::__anonde4134672e02::__anonde4134672f02(FConcertPackageDataStream& InPackageDataStream)
```

Лямбда AST · строки 2845–2845

```
2845 Захват лямбды — [&bContinue, &InCallback, &PackageInfo]
2845 Записывает в bContinue значение InCallback(PackageInfo, InPackageDataStream)
```

<a id="sym-145616"></a>

## FConcertSyncSessionDatabase::GetPackageMaxEventId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2855 · function

```
bool FConcertSyncSessionDatabase::GetPackageMaxEventId(int64 & OutPackageEventId) const
```

Возвращает результат Statements->GetPackageMaxEventId с аргументами OutPackageEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2855–2858

```
2857 Возвращает Statements->GetPackageMaxEventId(OutPackageEventId)
```

<a id="sym-145617"></a>

## FConcertSyncSessionDatabase::AddPersistEventForHeadRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2860 · function

```
bool FConcertSyncSessionDatabase::AddPersistEventForHeadRevision(FName InPackageName,int64 & OutPersistEventId)
```

AST · строки 2860–2870

```
2862 Объявляет — int64 PackageNameId = 0, HeadPackageEventId = 0, TransactionEventIdAtSave = 0;
2863 Если (GetPackageNameId(InPackageName, PackageNameId) && Statements->GetPackageHeadEventIdAndTransactionIdAtSave(PackageNameId, HeadPackageEventId, TransactionEventIdAtSave) && HeadPackageEventId > 0)
2867   Вызывает Statements->AddPersistEvent(HeadPackageEventId, TransactionEventIdAtSave, OutPersistEventId)
2869 Возвращает false
```

<a id="sym-145618"></a>

## FConcertSyncSessionDatabase::GetPackageInfoForRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2872 · function

```
bool FConcertSyncSessionDatabase::GetPackageInfoForRevision(const FName InPackageName,FConcertPackageInfo & OutPackageInfo,const int64 * InPackageRevision) const
```

AST · строки 2872–2888

```
2874 Объявляет — const TOptional<int64> PackageRevision = GetSpecifiedOrHeadPackageRevision(InPackageName, InPackageRevision);
2875 Если (!PackageRevision)
2877   Возвращает false
2880 Объявляет — int64 PackageNameId = 0;
2881 Если (!GetPackageNameId(InPackageName, PackageNameId))
2883   Возвращает false
2886 Объявляет — FString DataFilename;
2887 Возвращает Statements->GetPackageDataForRevision(PackageNameId, *PackageRevision, OutPackageInfo, DataFilename)
```

<a id="sym-145619"></a>

## FConcertSyncSessionDatabase::GetPackageDataForRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2890 · function

```
bool FConcertSyncSessionDatabase::GetPackageDataForRevision(const FName InPackageName,const TFunctionRef<void (const FConcertPackageInfo &,FConcertPackageDataStream &)> & InPackageDataCallback,const int64 * InPackageRevision) const
```

AST · строки 2890–2900

```
2892 Возвращает HandleRequestPackageRequest(InPackageName, InPackageRevision, [this, InPackageDataCallback](FConcertPackageInfo PackageInfo, FString DataFilename) { const FString PackageDataPathname = PackageDataUtil::GetDataPath(SessionPath) / DataFilename; return LoadPackage(PackageDataPathname, [&PackageInfo, InPackageDataCallback](FConcertPackageDataStream& InPackageDataStream) { InPackageDataCallback(PackageInfo, InPackageDataStream); }); })
```

<a id="sym-145620"></a>

## FConcertSyncSessionDatabase::GetPackageDataForRevision::__anonde4134673002

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2893 · function

```
FConcertSyncSessionDatabase::GetPackageDataForRevision::__anonde4134673002(FConcertPackageInfo PackageInfo, FString DataFilename)
```

Лямбда AST · строки 2893–2899

```
2892 Захват лямбды — [this, InPackageDataCallback]
2894 Объявляет — const FString PackageDataPathname = PackageDataUtil::GetDataPath(SessionPath) / DataFilename;
2895 Возвращает LoadPackage(PackageDataPathname, [&PackageInfo, InPackageDataCallback](FConcertPackageDataStream& InPackageDataStream) { InPackageDataCallback(PackageInfo, InPackageDataStream); })
```

<a id="sym-145621"></a>

## FConcertSyncSessionDatabase::GetPackageDataForRevision::__anonde4134673002::__anonde4134673102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2896 · function

```
FConcertSyncSessionDatabase::GetPackageDataForRevision::__anonde4134673002::__anonde4134673102(FConcertPackageDataStream& InPackageDataStream)
```

Лямбда AST · строки 2896–2898

```
2895 Захват лямбды — [&PackageInfo, InPackageDataCallback]
2897 Вызывает InPackageDataCallback(PackageInfo, InPackageDataStream)
```

<a id="sym-145622"></a>

## FConcertSyncSessionDatabase::GetPackageSizeForRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2902 · function

```
TOptional<int64> FConcertSyncSessionDatabase::GetPackageSizeForRevision(const FName InPackageName,const int64 * InPackageRevision) const
```

AST · строки 2902–2916

```
2904 Объявляет — TOptional<int64> Result;
2905 Вызывает HandleRequestPackageRequest(InPackageName, InPackageRevision, [this, &Result](FConcertPackageInfo PackageInfo, FString DataFilename) { const FString PackageDataPathname = PackageDataUtil::GetDataPath(SessionPath) / DataFilename; const int64 FileSize = IFileManager::Get().FileSize(*PackageDataPathname); if (FileSize >= 0) { Result = FileSize; } return true; })
2915 Возвращает Result
```

<a id="sym-145623"></a>

## FConcertSyncSessionDatabase::GetPackageSizeForRevision::__anonde4134673202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2906 · function

```
FConcertSyncSessionDatabase::GetPackageSizeForRevision::__anonde4134673202(FConcertPackageInfo PackageInfo, FString DataFilename)
```

Лямбда AST · строки 2906–2914

```
2905 Захват лямбды — [this, &Result]
2907 Объявляет — const FString PackageDataPathname = PackageDataUtil::GetDataPath(SessionPath) / DataFilename;
2908 Объявляет — const int64 FileSize = IFileManager::Get().FileSize(*PackageDataPathname);
2909 Если (FileSize >= 0)
2911   Записывает в Result значение FileSize
2913 Возвращает true
```

<a id="sym-145624"></a>

## FConcertSyncSessionDatabase::GetPackageHeadRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2918 · function

```
bool FConcertSyncSessionDatabase::GetPackageHeadRevision(const FName InPackageName,int64 & OutRevision) const
```

AST · строки 2918–2929

```
2920 Объявляет — int64 PackageNameId = 0;
2921 Если (!GetPackageNameId(InPackageName, PackageNameId))
2924   Записывает в OutRevision значение 0
2925   Возвращает true
2928 Возвращает Statements->GetUnmutedPackageHeadRevision(PackageNameId, OutRevision)
```

<a id="sym-145625"></a>

## FConcertSyncSessionDatabase::IsHeadRevisionPackageEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2931 · function

```
bool FConcertSyncSessionDatabase::IsHeadRevisionPackageEvent(const int64 InPackageEventId,bool & OutIsHeadRevision) const
```

AST · строки 2931–2942

```
2933 Объявляет — int64 PackageNameId = 0;
2934 Объявляет — int64 PackageRevision = 0;
2935 Объявляет — int64 PackageHeadRevision = 0;
2936 Если (Statements->GetPackageNameIdAndRevisonForId(InPackageEventId, PackageNameId, PackageRevision) && Statements->GetUnmutedPackageHeadRevision(PackageNameId, PackageHeadRevision))
2938   Записывает в OutIsHeadRevision значение PackageRevision == PackageHeadRevision
2939   Возвращает true
2941 Возвращает false
```

<a id="sym-145626"></a>

## FConcertSyncSessionDatabase::GetReplicationMaxEventIdByClientAndType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2944 · function

```
bool FConcertSyncSessionDatabase::GetReplicationMaxEventIdByClientAndType(const FGuid & EndpointId,EConcertSyncReplicationActivityType ActivityType,int64 & OutReplicationEventId) const
```

Возвращает результат Statements->GetReplicationMaxEventIdByClientAndType с аргументами EndpointId, ActivityType, OutReplicationEventId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2944–2947

```
2946 Возвращает Statements->GetReplicationMaxEventIdByClientAndType(EndpointId, ActivityType, OutReplicationEventId)
```

<a id="sym-145627"></a>

## FConcertSyncSessionDatabase::GetObjectPathName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2949 · function

```
bool FConcertSyncSessionDatabase::GetObjectPathName(const int64 InObjectNameId,FName & OutObjectPathName) const
```

Возвращает результат Statements->GetObjectPathName с аргументами InObjectNameId, OutObjectPathName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2949–2952

```
2951 Возвращает Statements->GetObjectPathName(InObjectNameId, OutObjectPathName)
```

<a id="sym-145628"></a>

## FConcertSyncSessionDatabase::GetObjectNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2954 · function

```
bool FConcertSyncSessionDatabase::GetObjectNameId(const FName InObjectPathName,int64 & OutObjectNameId) const
```

Возвращает результат Statements->GetObjectNameId с аргументами InObjectPathName, OutObjectNameId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2954–2957

```
2956 Возвращает Statements->GetObjectNameId(InObjectPathName, OutObjectNameId)
```

<a id="sym-145629"></a>

## FConcertSyncSessionDatabase::EnsureObjectNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2959 · function

```
bool FConcertSyncSessionDatabase::EnsureObjectNameId(const FName InObjectPathName,int64 & OutObjectNameId)
```

AST · строки 2959–2963

```
2961 Возвращает GetObjectNameId(InObjectPathName, OutObjectNameId) || Statements->AddObjectPathName(InObjectPathName, OutObjectNameId)
```

<a id="sym-145630"></a>

## FConcertSyncSessionDatabase::GetPackageName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2965 · function

```
bool FConcertSyncSessionDatabase::GetPackageName(const int64 InPackageNameId,FName & OutPackageName) const
```

Возвращает результат Statements->GetPackageName с аргументами InPackageNameId, OutPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2965–2968

```
2967 Возвращает Statements->GetPackageName(InPackageNameId, OutPackageName)
```

<a id="sym-145631"></a>

## FConcertSyncSessionDatabase::GetPackageNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2970 · function

```
bool FConcertSyncSessionDatabase::GetPackageNameId(const FName InPackageName,int64 & OutPackageNameId) const
```

Возвращает результат Statements->GetPackageNameId с аргументами InPackageName, OutPackageNameId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2970–2973

```
2972 Возвращает Statements->GetPackageNameId(InPackageName, OutPackageNameId)
```

<a id="sym-145632"></a>

## FConcertSyncSessionDatabase::EnsurePackageNameId

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2975 · function

```
bool FConcertSyncSessionDatabase::EnsurePackageNameId(const FName InPackageName,int64 & OutPackageNameId)
```

AST · строки 2975–2979

```
2977 Возвращает GetPackageNameId(InPackageName, OutPackageNameId) || Statements->AddPackageName(InPackageName, OutPackageNameId)
```

<a id="sym-145633"></a>

## FConcertSyncSessionDatabase::MapResourceNamesForLock

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2981 · function

```
bool FConcertSyncSessionDatabase::MapResourceNamesForLock(const int64 InLockEventId,const TArray<FName> & InResourceNames)
```

AST · строки 2981–2990

```
2983 Объявляет — bool bResult = Statements->UnmapObjectNameIdsForLockEventId(InLockEventId);
2984 Перебор — for (const FName& ResourceName : InResourceNames)
2986   Объявляет — int64 ObjectNameId = 0;
2987   Обновляет bResult операцией &= с EnsureObjectNameId(ResourceName, ObjectNameId) && Statements->MapObjectNameIdToLockEventId(ObjectNameId, InLockEventId)
2989 Возвращает bResult
```

<a id="sym-145634"></a>

## FConcertSyncSessionDatabase::MapPackageNamesForTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 2992 · function

```
bool FConcertSyncSessionDatabase::MapPackageNamesForTransaction(const int64 InTransactionEventId,const FConcertTransactionFinalizedEvent & InTransactionEvent)
```

AST · строки 2992–3001

```
2994 Объявляет — bool bResult = Statements->UnmapPackageNameIdsForTransactionEventId(InTransactionEventId);
2995 Перебор — for (const FName& PackageName : InTransactionEvent.ModifiedPackages)
2997   Объявляет — int64 PackageNameId = 0;
2998   Обновляет bResult операцией &= с EnsurePackageNameId(PackageName, PackageNameId) && Statements->MapPackageNameIdToTransactionEventId(PackageNameId, InTransactionEventId)
3000 Возвращает bResult
```

<a id="sym-145635"></a>

## FConcertSyncSessionDatabase::MapObjectNamesForTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3003 · function

```
bool FConcertSyncSessionDatabase::MapObjectNamesForTransaction(const int64 InTransactionEventId,const FConcertTransactionFinalizedEvent & InTransactionEvent)
```

AST · строки 3003–3015

```
3005 Объявляет — bool bResult = Statements->UnmapObjectNameIdsForTransactionEventId(InTransactionEventId);
3006 Перебор — for (const FConcertExportedObject& Object : InTransactionEvent.ExportedObjects)
3009   Объявляет — const FName ObjectPathName = *FString::Printf(TEXT("%s.%s"), *Object.ObjectId.ObjectOuterPathName.ToString(), *Object.ObjectId.ObjectName.ToString());
3011   Объявляет — int64 ObjectNameId = 0;
3012   Обновляет bResult операцией &= с EnsureObjectNameId(ObjectPathName, ObjectNameId) && Statements->MapObjectNameIdToTransactionEventId(ObjectNameId, InTransactionEventId)
3014 Возвращает bResult
```

<a id="sym-145636"></a>

## FConcertSyncSessionDatabase::SaveTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3017 · function

```
bool FConcertSyncSessionDatabase::SaveTransaction(const FString & InTransactionFilename,const FStructOnScope & InTransaction) const
```

AST · строки 3017–3021

```
3019 Объявляет — TArray<uint8> SerializedTransactionData;
3020 Возвращает TransactionDataUtil::WriteTransaction(InTransaction, SerializedTransactionData) && TransactionFileCache->SaveAndCacheFile(InTransactionFilename, MoveTemp(SerializedTransactionData))
```

<a id="sym-145637"></a>

## FConcertSyncSessionDatabase::LoadTransaction

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3023 · function

```
bool FConcertSyncSessionDatabase::LoadTransaction(const FString & InTransactionFilename,FStructOnScope & OutTransaction) const
```

AST · строки 3023–3034

```
3025 Объявляет — TArray<uint8> SerializedTransactionData;
3026 Если (TransactionFileCache->FindOrCacheFile(InTransactionFilename, SerializedTransactionData) && TransactionDataUtil::ReadTransaction(SerializedTransactionData, OutTransaction))
3028   Если (ensureAlwaysMsgf(OutTransaction.GetStruct()->IsChildOf(FConcertTransactionEventBase::StaticStruct()), TEXT("LoadTransaction can only be used with types deriving from FConcertTransactionEventBase")))
3030     Возвращает true
3033 Возвращает false
```

<a id="sym-145638"></a>

## HandleWritePackageResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3036 · function

```
bool HandleWritePackageResult(const FName & PackageName,const FString & InDstPackageBlobPathname,TUniquePtr<FConcertFileCache> & Cache,PackageDataUtil::WritePackageResult Result)
```

AST · строки 3036–3065

```
3038 Объявляет — auto SaveResult = [](const FString& InDstPackageBlobPathname, TUniquePtr<FConcertFileCache>& Cache, PackageDataUtil::WritePackageResult Result) { if (Result.CacheData.Num()>0) { if (Result.bShouldCache) { return Cache->SaveAndCacheFile(InDstPackageBlobPathname, MoveTemp(Result.CacheData)); } TUniquePtr<FArchive> DstAr(IFileManager::Get().CreateFileWriter(*InDstPackageBlobPathname)); if (DstAr) { DstAr->Serialize(Result.CacheData.GetData(), Result.CacheData.Num()); return !DstAr->IsError(); } UE_LOGF(LogConcert, Warning, "Failed to handle package write result of file '%ls'.", *InDstPackageBlobPathname); return false; } return true; };
3058 Объявляет — const bool bSaveResult = SaveResult(InDstPackageBlobPathname, Cache, Result);
3059 Если (bSaveResult)
3061   Вызывает UE::ConcertSyncCore::SyncDatabase::GetOnPackageSavedDelegate().Broadcast(PackageName)
3064 Возвращает bSaveResult
```

<a id="sym-145639"></a>

## HandleWritePackageResult::__anonde4134673302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3039 · function

```
HandleWritePackageResult::__anonde4134673302(const FString& InDstPackageBlobPathname, TUniquePtr<FConcertFileCache>& Cache, PackageDataUtil::WritePackageResult Result)
```

Лямбда AST · строки 3039–3056

```
3038 Захват лямбды — []
3040 Если (Result.CacheData.Num()>0)
3042   Если (Result.bShouldCache)
3044     Возвращает Cache->SaveAndCacheFile(InDstPackageBlobPathname, MoveTemp(Result.CacheData))
3046   Объявляет — TUniquePtr<FArchive> DstAr(IFileManager::Get().CreateFileWriter(*InDstPackageBlobPathname));
3047   Если (DstAr)
3049     Вызывает DstAr->Serialize(Result.CacheData.GetData(), Result.CacheData.Num())
3050     Возвращает !DstAr->IsError()
3052   Вызывает UE_LOGF(LogConcert, Warning, "Failed to handle package write result of file '%ls'.", *InDstPackageBlobPathname)
3053   Возвращает false
3055 Возвращает true
```

<a id="sym-145640"></a>

## FConcertSyncSessionDatabase::SavePackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3067 · function

```
bool FConcertSyncSessionDatabase::SavePackage(const FString & InDstPackageBlobPathname,const FConcertPackageInfo & InPackageInfo,FConcertPackageDataStream & InPackageDataStream)
```

AST · строки 3067–3105

```
3069 Вызывает SCOPED_CONCERT_TRACE(FConcertSyncSessionDatabase_SavePackage)
3079 Объявляет — FName PackageName = InPackageInfo.PackageUpdateType == EConcertPackageUpdateType::Renamed ? InPackageInfo.NewPackageName : InPackageInfo.PackageName;
3080 Если (InPackageDataStream.DataBlob && InPackageDataStream.DataBlob->Num() > 0)
3082   Вызывает ScheduleAsyncWrite(PackageName, InDstPackageBlobPathname, InPackageDataStream)
3083   Возвращает true
3085 Иначе
3087   Если (PackageDataUtil::WillUseMemoryWriter(InPackageDataStream.DataSize))
3089     Объявляет — FArchive NullArchive;
3090     Объявляет — PackageDataUtil::WritePackageResult Result = PackageDataUtil::WritePackage(InPackageDataStream, &NullArchive);
3091     Возвращает HandleWritePackageResult(PackageName, *InDstPackageBlobPathname, PackageFileCache, MoveTemp(Result))
3093   Иначе
3095     Объявляет — TUniquePtr<FArchive> DstAr(IFileManager::Get().CreateFileWriter(*InDstPackageBlobPathname));
3096     Если (DstAr)
3098       Вызывает PackageDataUtil::WritePackage(InPackageDataStream, DstAr.Get())
3099       Возвращает !DstAr->IsError()
3104 Возвращает false
```

<a id="sym-145641"></a>

## FConcertSyncSessionDatabase::LoadPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3107 · function

```
bool FConcertSyncSessionDatabase::LoadPackage(const FString & InPackageBlobFilename,const TFunctionRef<void (FConcertPackageDataStream &)> & PackageDataStreamFn) const
```

AST · строки 3107–3135

```
3110 Если (FConcertPackageAsyncDataStreamPtr const* Found = DeferredLargePackageIOPtr->GetMap().Find(InPackageBlobFilename))
3112   Объявляет — FConcertPackageAsyncDataStreamPtr Owned = *Found;
3113   Объявляет — FConcertPackageDataStream Stream = Owned->PackageStream;
3114   Объявляет — FMemorySyncDbReader PackageBlobAr(Owned->PackageData);
3115   Записывает в Stream.DataAr значение &PackageBlobAr
3116   Вызывает PackageDataStreamFn(Stream)
3117   Возвращает true
3120 Объявляет — int64 PackageBlobSize = IFileManager::Get().FileSize(*InPackageBlobFilename);
3121 Если (PackageBlobSize < 0)
3123   Вызывает UE_LOGF(LogConcert, Warning, "Failed to read the size of database file '%ls'.", *InPackageBlobFilename)
3124   Возвращает false
3128 Если (PackageDataUtil::ShouldCachePackageBlob(static_cast<uint64>(PackageBlobSize)))
3130   Объявляет — TArray<uint8> PackageBlob;
3131   Возвращает PackageFileCache->FindOrCacheFile(InPackageBlobFilename, PackageBlob) && PackageDataUtil::ExtractPackageData(PackageBlob, PackageDataStreamFn)
3134 Возвращает PackageDataUtil::ExtractPackageData(InPackageBlobFilename, PackageDataStreamFn)
```

<a id="sym-145642"></a>

## FConcertSyncSessionDatabase::FlushAsynchronousTasks

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3137 · function

```
void FConcertSyncSessionDatabase::FlushAsynchronousTasks()
```

AST · строки 3137–3145

```
3139 Цикл с условием — while (!DeferredLargePackageIOPtr->GetMap().IsEmpty())
3141   Вызывает UpdateAsynchronousTasks()
3142   Объявляет — const float SleepTimeInSeconds = 0.010f;
3143   Вызывает FPlatformProcess::Sleep(SleepTimeInSeconds)
```

<a id="sym-145643"></a>

## FConcertSyncSessionDatabase::HasWritePackageTasksCompleted

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3147 · function

```
bool FConcertSyncSessionDatabase::HasWritePackageTasksCompleted() const
```

AST · строки 3147–3150

```
3149 Возвращает DeferredLargePackageIOPtr->GetMap().IsEmpty()
```

<a id="sym-145644"></a>

## FConcertSyncSessionDatabase::UpdateAsynchronousTasks

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3152 · function

```
void FConcertSyncSessionDatabase::UpdateAsynchronousTasks()
```

AST · строки 3152–3169

```
3154 Цикл — for (auto It = DeferredLargePackageIOPtr->GetMap().CreateIterator(); It; ++It)
3156   Если (It->Value->AsyncTask.IsCompleted())
3158     Если (It->Value->AsyncTask.GetResult())
3160       Вызывает HandleWritePackageResult(It->Value->CachedPackageName, It->Key, PackageFileCache, MoveTemp(It->Value->Result))
3162     Иначе
3164       Вызывает UE_LOGF(LogConcert, Error, "Async task failed to write package %ls", *It->Value->CachedPackageName.ToString())
3166     Вызывает It.RemoveCurrent()
```

<a id="sym-145645"></a>

## FConcertSyncSessionDatabase::HandleRequestPackageRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3171 · function

```
bool FConcertSyncSessionDatabase::HandleRequestPackageRequest(const FName InPackageName,const int64 * InPackageRevision,FProcessPackageRequest HandleFunc) const
```

AST · строки 3171–3186

```
3173 Объявляет — int64 PackageNameId = 0;
3174 Объявляет — FConcertPackageInfo PackageInfo;
3175 Объявляет — FString DataFilename;
3177 Объявляет — const TOptional<int64> PackageRevision = GetSpecifiedOrHeadPackageRevision(InPackageName, InPackageRevision);
3178 Если (PackageRevision && GetPackageNameId(InPackageName, PackageNameId) && Statements->GetPackageDataForRevision(PackageNameId, *PackageRevision, PackageInfo, DataFilename))
3182   Возвращает HandleFunc(PackageInfo, DataFilename)
3185 Возвращает false
```

<a id="sym-145646"></a>

## FConcertSyncSessionDatabase::GetSpecifiedOrHeadPackageRevision

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3188 · function

```
TOptional<int64> FConcertSyncSessionDatabase::GetSpecifiedOrHeadPackageRevision(FName InPackageName,const int64 * InPackageRevision) const
```

AST · строки 3188–3205

```
3190 Объявляет — int64 PackageRevision = 0;
3191 Если (InPackageRevision)
3193   Записывает в PackageRevision значение *InPackageRevision
3195 Иначе
3195   Если (!GetPackageHeadRevision(InPackageName, PackageRevision))
3197     Возвращает {}
3200 Если (PackageRevision == 0)
3202   Возвращает {}
3204 Возвращает PackageRevision
```

<a id="sym-145647"></a>

## FConcertSyncSessionDatabase::ScheduleAsyncWrite

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3207 · function

```
void FConcertSyncSessionDatabase::ScheduleAsyncWrite(const FName & InPackageName,const FString & InDstPackageBlobPathname,FConcertPackageDataStream & InPackageDataStream)
```

AST · строки 3207–3231

```
3209 Вызывает check(InPackageDataStream.DataBlob && InPackageDataStream.DataBlob->Num() > 0)
3211 Объявляет — FConcertPackageAsyncDataStreamPtr SharedStream = MakeShared<FConcertPackageAsyncDataStream,ESPMode::ThreadSafe>(InPackageDataStream, InPackageName);
3212 Если (FConcertPackageAsyncDataStreamPtr* Item = DeferredLargePackageIOPtr->GetMap().Find(InDstPackageBlobPathname))
3214   Если ((*Item)->AsyncTask.GetResult())
3216     Вызывает HandleWritePackageResult((*Item)->CachedPackageName, InDstPackageBlobPathname, PackageFileCache, MoveTemp((*Item)->Result))
3219 Записывает в DeferredLargePackageIOPtr->GetMap().FindOrAdd(InDstPackageBlobPathname) значение SharedStream
3220 Записывает в SharedStream->AsyncTask значение UE::Tasks::Launch(TEXT("ConcertWritePackageAsync"), [InDstPackageBlobPathname,SharedStream]() { TUniquePtr<FArchive> DstAr(IFileManager::Get().CreateFileWriter(*InDstPackageBlobPathname)); ensureMsgf(DstAr, TEXT("ConcertSyncSessionDatabase: Unable to open a file for writing. Ensure you have enough disk space and long paths are enabled.")); FConcertPackageDataStream& InPackageDataStream = SharedStream->PackageStream; FMemorySyncDbReader PackageBlobAr(SharedStream->PackageData); InPackageDataStream.DataAr = &PackageBlobAr; SharedStream->Result = PackageDataUtil::WritePackage(InPackageDataStream, DstAr.Get()); return DstAr && !DstAr->IsError(); })
```

<a id="sym-145648"></a>

## FConcertSyncSessionDatabase::ScheduleAsyncWrite::__anonde4134673402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3221 · function

```
FConcertSyncSessionDatabase::ScheduleAsyncWrite::__anonde4134673402()
```

Лямбда AST · строки 3221–3230

```
3220 Захват лямбды — [InDstPackageBlobPathname,SharedStream]
3222 Объявляет — TUniquePtr<FArchive> DstAr(IFileManager::Get().CreateFileWriter(*InDstPackageBlobPathname));
3223 Вызывает ensureMsgf(DstAr, TEXT("ConcertSyncSessionDatabase: Unable to open a file for writing. Ensure you have enough disk space and long paths are enabled."))
3225 Объявляет — FConcertPackageDataStream& InPackageDataStream = SharedStream->PackageStream;
3226 Объявляет — FMemorySyncDbReader PackageBlobAr(SharedStream->PackageData);
3227 Записывает в InPackageDataStream.DataAr значение &PackageBlobAr
3228 Записывает в SharedStream->Result значение PackageDataUtil::WritePackage(InPackageDataStream, DstAr.Get())
3229 Возвращает DstAr && !DstAr->IsError()
```

<a id="sym-145649"></a>

## ConcertSyncSessionDatabaseFilterUtil::TransactionEventPassesFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3233 · function

```
bool ConcertSyncSessionDatabaseFilterUtil::TransactionEventPassesFilter(const int64 InTransactionEventId,const FConcertSessionFilter & InSessionFilter,const FConcertSyncSessionDatabase & InDatabase)
```

AST · строки 3233–3245

```
3235 Вызывает check(InDatabase.IsValid())
3237 Если (!InSessionFilter.bOnlyLiveData)
3239   Возвращает true
3242 Объявляет — bool bIsLive = false;
3243 Вызывает InDatabase.IsLiveTransactionEvent(InTransactionEventId, bIsLive)
3244 Возвращает bIsLive
```

<a id="sym-145650"></a>

## ConcertSyncSessionDatabaseFilterUtil::PackageEventPassesFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/ConcertSyncSessionDatabase.cpp, строка 3247 · function

```
bool ConcertSyncSessionDatabaseFilterUtil::PackageEventPassesFilter(const int64 InPackageEventId,const FConcertSessionFilter & InSessionFilter,const FConcertSyncSessionDatabase & InDatabase)
```

AST · строки 3247–3259

```
3249 Вызывает check(InDatabase.IsValid())
3251 Если (!InSessionFilter.bOnlyLiveData)
3253   Возвращает true
3256 Объявляет — bool bIsHeadRevision = false;
3257 Вызывает InDatabase.IsHeadRevisionPackageEvent(InPackageEventId, bIsHeadRevision)
3258 Возвращает bIsHeadRevision
```

<a id="sym-145651"></a>

## UE::ConcertSyncCore::LexToString

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityDependencyEdge.cpp, строка 6 · function

```
FString UE::ConcertSyncCore::LexToString(EActivityDependencyReason Reason)
```

Границы Ctags · строки 6–22

```
8 Выбор ветви — switch (Reason)
10   Ветка EActivityDependencyReason::PackageCreation
10     Возвращает TEXT("PackageCreation")
11   Ветка EActivityDependencyReason::PackageRemoval
11     Возвращает TEXT("PackageRemoval")
12   Ветка EActivityDependencyReason::PackageRename
12     Возвращает TEXT("PackageRename")
13   Ветка EActivityDependencyReason::PackageEdited
13     Возвращает TEXT("PackageEdited")
14   Ветка EActivityDependencyReason::EditAfterPreviousPackageEdit
14     Возвращает TEXT("EditPossiblyDependsOnPackage")
15   Ветка EActivityDependencyReason::SubobjectCreation
15     Возвращает TEXT("SubobjectCreation")
16   Ветка EActivityDependencyReason::SubobjectRemoval
16     Возвращает TEXT("SubobjectRemoval")
17   Ветка default
18     Вызывает checkNoEntry()
19   Операция — static_assert(static_cast<int32>(EActivityDependencyReason::Count) == 7, "Update this location when you change EActivityDependencyReason");
20   Возвращает TEXT("Invalid")
```

<a id="sym-145652"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::AddActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityDependencyGraph.cpp, строка 13 · function

```
UE::ConcertSyncCore::FActivityNodeID UE::ConcertSyncCore::FActivityDependencyGraph::AddActivity(int64 ActivityIndex,EActivityNodeFlags NodeFlags)
```

Границы Ctags · строки 13–24

```
15 Объявляет — const TOptional<FActivityNodeID> PreexistingID = FindNodeByActivity(ActivityIndex);
16 Если (ensureMsgf(!PreexistingID.IsSet(), TEXT("Activity is already registered!")))
18   Объявляет — FActivityNodeID NodeID(Nodes.Num());
19   Вызывает Nodes.Emplace(ActivityIndex, NodeID, NodeFlags)
20   Возвращает NodeID
23 Возвращает *PreexistingID
```

<a id="sym-145653"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::AddDependency

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityDependencyGraph.cpp, строка 26 · function

```
bool UE::ConcertSyncCore::FActivityDependencyGraph::AddDependency(FActivityNodeID From,FActivityDependencyEdge To)
```

Границы Ctags · строки 26–46

```
28 Если (!ensure(Nodes.IsValidIndex(From.ID) && Nodes.IsValidIndex(To.GetDependedOnNodeID().ID)))
30   Возвращает false
33 Объявляет — FActivityNode& FromNode = GetNodeByIdInternal(From);
34 Объявляет — FActivityNode& ToNode = GetNodeByIdInternal(To.GetDependedOnNodeID());
36 Объявляет — const bool bIsValidDependency = FromNode.GetActivityId() > ToNode.GetActivityId();
37 Если (bIsValidDependency)
39   Вызывает FromNode.Dependencies.AddUnique(To)
40   Вызывает ToNode.AffectedChildren.AddUnique(From)
41   Возвращает true
44 Вызывает UE_CLOGF(!bIsValidDependency, LogConcert, Error, "Activities can only depend on preceding activities!")
45 Возвращает false
```

<a id="sym-145654"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::FindNodeByActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityDependencyGraph.cpp, строка 48 · function

```
TOptional<UE::ConcertSyncCore::FActivityNodeID> UE::ConcertSyncCore::FActivityDependencyGraph::FindNodeByActivity(int64 ActivityID) const
```

Границы Ctags · строки 48–59

```
50 Цикл — for (int32 i = 0; i < Nodes.Num(); ++i)
52   Если (Nodes[i].ActivityId == ActivityID)
54     Возвращает FActivityNodeID(i)
58 Возвращает {}
```

<a id="sym-145655"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::GetNodeById

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityDependencyGraph.cpp, строка 61 · function

```
const UE::ConcertSyncCore::FActivityNode & UE::ConcertSyncCore::FActivityDependencyGraph::GetNodeById(FActivityNodeID ID) const
```

Границы Ctags · строки 61–66

```
63 Объявляет — const size_t Index = static_cast<size_t>(ID);
64 Вызывает check(Nodes.IsValidIndex(Index))
65 Возвращает Nodes[Index]
```

<a id="sym-145656"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::GetNodeByIdInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityDependencyGraph.cpp, строка 68 · function

```
UE::ConcertSyncCore::FActivityNode & UE::ConcertSyncCore::FActivityDependencyGraph::GetNodeByIdInternal(FActivityNodeID ID)
```

Границы Ctags · строки 68–73

```
70 Объявляет — const size_t Index = static_cast<size_t>(ID);
71 Вызывает check(Nodes.IsValidIndex(Index))
72 Возвращает Nodes[Index]
```

<a id="sym-145657"></a>

## UE::ConcertSyncCore::FActivityDependencyGraph::ForEachNode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityDependencyGraph.cpp, строка 75 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraph::ForEachNode(TFunctionRef<void (const FActivityNode &)> ConsumerFunc) const
```

Передаёт управление Algo::ForEach с аргументами Nodes, ConsumerFunc. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 75–78

```
77 Вызывает Algo::ForEach(Nodes, ConsumerFunc)
```

<a id="sym-145658"></a>

## UE::ConcertSyncCore::FActivityNode::DependsOnNode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityNode.cpp, строка 8 · function

```
bool UE::ConcertSyncCore::FActivityNode::DependsOnNode(FActivityNodeID NodeId,TOptional<EActivityDependencyReason> WithReason,TOptional<EDependencyStrength> WithStrength) const
```

Границы Ctags · строки 8–16

```
10 Возвращает Dependencies.ContainsByPredicate([NodeId, WithReason, WithStrength](const FActivityDependencyEdge& Edge) { return Edge.GetDependedOnNodeID() == NodeId && (!WithReason.IsSet() || *WithReason == Edge.GetDependencyReason()) && (!WithStrength.IsSet() || *WithStrength == Edge.GetDependencyStrength()); })
```

<a id="sym-145659"></a>

## UE::ConcertSyncCore::FActivityNode::DependsOnNode::__anond7dd39630102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityNode.cpp, строка 11 · function

```
UE::ConcertSyncCore::FActivityNode::DependsOnNode::__anond7dd39630102(const FActivityDependencyEdge& Edge)
```

Лямбда AST · строки 11–15

```
10 Захват лямбды — [NodeId, WithReason, WithStrength]
12 Возвращает Edge.GetDependedOnNodeID() == NodeId && (!WithReason.IsSet() || *WithReason == Edge.GetDependencyReason()) && (!WithStrength.IsSet() || *WithStrength == Edge.GetDependencyStrength())
```

<a id="sym-145660"></a>

## UE::ConcertSyncCore::FActivityNode::DependsOnActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityNode.cpp, строка 18 · function

```
bool UE::ConcertSyncCore::FActivityNode::DependsOnActivity(int64 InActivityId,const FActivityDependencyGraph & Graph,TOptional<EActivityDependencyReason> WithReason,TOptional<EDependencyStrength> WithStrength) const
```

Границы Ctags · строки 18–27

```
20 Объявляет — const TOptional<FActivityNodeID> ActivityNodeId = Graph.FindNodeByActivity(InActivityId);
21 Возвращает ActivityNodeId && Dependencies.ContainsByPredicate([ActivityNodeId, WithReason, WithStrength](const FActivityDependencyEdge& Edge) { return Edge.GetDependedOnNodeID() == *ActivityNodeId && (!WithReason.IsSet() || *WithReason == Edge.GetDependencyReason()) && (!WithStrength.IsSet() || *WithStrength == Edge.GetDependencyStrength()); })
```

<a id="sym-145661"></a>

## UE::ConcertSyncCore::FActivityNode::DependsOnActivity::__anond7dd39630202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityNode.cpp, строка 22 · function

```
UE::ConcertSyncCore::FActivityNode::DependsOnActivity::__anond7dd39630202(const FActivityDependencyEdge& Edge)
```

Лямбда AST · строки 22–26

```
21 Захват лямбды — [ActivityNodeId, WithReason, WithStrength]
23 Возвращает Edge.GetDependedOnNodeID() == *ActivityNodeId && (!WithReason.IsSet() || *WithReason == Edge.GetDependencyReason()) && (!WithStrength.IsSet() || *WithStrength == Edge.GetDependencyStrength())
```

<a id="sym-145662"></a>

## UE::ConcertSyncCore::FActivityNode::AffectsActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/ActivityNode.cpp, строка 29 · function

```
bool UE::ConcertSyncCore::FActivityNode::AffectsActivity(int64 InActivityId,const FActivityDependencyGraph & Graph) const
```

Границы Ctags · строки 29–33

```
31 Объявляет — const TOptional<FActivityNodeID> ActivityNodeId = Graph.FindNodeByActivity(InActivityId);
32 Возвращает ActivityNodeId && AffectedChildren.Contains(*ActivityNodeId)
```

<a id="sym-145663"></a>

## UE::ConcertSyncCore::Graphviz::MakeNodeTitle

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 13 · function

```
void UE::ConcertSyncCore::Graphviz::MakeNodeTitle(FGraphStringBuilder & WriteTo,FActivityNodeID ToStringify,const FActivityDependencyGraph & Graph,const FConcertSyncSessionDatabase & SessionDatabase,ENodeTitleFlags NodeTitleFlags)
```

Границы Ctags · строки 13–52

```
15 Объявляет — const FActivityNode& Node = Graph.GetNodeById(ToStringify);
16 Объявляет — FConcertSyncActivity Activity;
17 Вызывает SessionDatabase.GetActivity(Node.GetActivityId(), Activity)
19 Если ((NodeTitleFlags & ENodeTitleFlags::Summary) != ENodeTitleFlags::None)
21   Объявляет — FConcertSyncTransactionEvent TransactionEvent;
22   Выбор ветви — switch (Activity.EventType)
24     Ветка EConcertSyncActivityEventType::Transaction
25       Если (SessionDatabase.GetTransactionEvent(Activity.EventId, TransactionEvent))
27         Операция — WriteTo << FConcertSyncTransactionActivitySummary::CreateSummaryForEvent(TransactionEvent).ToDisplayText(FText::GetEmpty()).ToString()
29       Выходит из ближайшего цикла или switch — break;
30     Ветка EConcertSyncActivityEventType::Package
31       Вызывает SessionDatabase.GetPackageEvent(Activity.EventId, [&WriteTo](FConcertSyncPackageEventData& Event) { WriteTo << FConcertSyncPackageActivitySummary::CreateSummaryForEvent(Event.MetaData.PackageInfo).ToDisplayText(FText::GetEmpty()).ToString(); })
35       Выходит из ближайшего цикла или switch — break;
38     Ветка EConcertSyncActivityEventType::None
39     Ветка EConcertSyncActivityEventType::Connection
40     Ветка EConcertSyncActivityEventType::Lock
41     Ветка default
42       Вызывает checkNoEntry()
43       Выходит из ближайшего цикла или switch — break;
47 Если ((NodeTitleFlags & ENodeTitleFlags::ActivityID) != ENodeTitleFlags::None)
49   Операция — WriteTo << FString::Printf(TEXT(" (%lld)"), Activity.ActivityId)
51 Завершает вызов без значения
```

<a id="sym-145664"></a>

## UE::ConcertSyncCore::Graphviz::MakeNodeTitle::__anond89a68880102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 32 · function

```
UE::ConcertSyncCore::Graphviz::MakeNodeTitle::__anond89a68880102(FConcertSyncPackageEventData& Event)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&WriteTo]
33 Операция — WriteTo << FConcertSyncPackageActivitySummary::CreateSummaryForEvent(Event.MetaData.PackageInfo).ToDisplayText(FText::GetEmpty()).ToString()
```

<a id="sym-145665"></a>

## UE::ConcertSyncCore::Graphviz::GetNodeStyle

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 54 · function

```
void UE::ConcertSyncCore::Graphviz::GetNodeStyle(FGraphStringBuilder & WriteTo,FActivityNodeID ToStringify,const FActivityDependencyGraph & Graph,const FConcertSyncSessionDatabase & SessionDatabase)
```

Границы Ctags · строки 54–95

```
57 Объявляет — const TMap<EConcertSyncActivityEventType, FString> Shapes { { EConcertSyncActivityEventType::None, TEXT("plaintext") }, { EConcertSyncActivityEventType::Connection, TEXT("plaintext") }, { EConcertSyncActivityEventType::Lock, TEXT("plaintext") }, { EConcertSyncActivityEventType::Transaction, TEXT("ellipse") }, { EConcertSyncActivityEventType::Package, TEXT("folder") } };
64 Объявляет — const TMap<EConcertPackageUpdateType, FColor> PackageColours { { EConcertPackageUpdateType::Dummy, FColor::White }, { EConcertPackageUpdateType::Added, FColor(FColor::Green.R * 0.6, FColor::Green.G * 0.6, FColor::Green.B * 0.6) }, { EConcertPackageUpdateType::Saved, FColor::Green }, { EConcertPackageUpdateType::Renamed, FColor(FColor::Orange.R * 0.8, FColor::Orange.G * 0.8, FColor::Orange.B * 0.8) }, { EConcertPackageUpdateType::Deleted, FColor(FColor::Red.R * 0.8, FColor::Red.G * 0.8, FColor::Red.B * 0.8) } };
72 Объявляет — const FActivityNode& Node = Graph.GetNodeById(ToStringify);
73 Объявляет — FConcertSyncActivity Activity;
74 Если (!SessionDatabase.GetActivity(Node.GetActivityId(), Activity))
76   Завершает вызов без значения
79 Объявляет — const FString Shape = Shapes[Activity.EventType];
80 Объявляет — FString ColorHex;
82 Если (Activity.EventType == EConcertSyncActivityEventType::Package)
84   Вызывает SessionDatabase.GetPackageEvent(Activity.EventId, [&ColorHex, &PackageColours](FConcertSyncPackageEventData& PackageEventData) { ColorHex = PackageColours[PackageEventData.MetaData.PackageInfo.PackageUpdateType].ToHex(); })
89 Иначе
91   Записывает в ColorHex значение FColor(255 * 0.5f, 255 * 0.5f, 255 * 0.5f).ToHex()
94 Операция — WriteTo << "[shape=\"" << *Shape << "\" style=\"filled\" fillcolor=\"#" << *ColorHex << "\"]"
```

<a id="sym-145666"></a>

## UE::ConcertSyncCore::Graphviz::GetNodeStyle::__anond89a68880202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 85 · function

```
UE::ConcertSyncCore::Graphviz::GetNodeStyle::__anond89a68880202(FConcertSyncPackageEventData& PackageEventData)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [&ColorHex, &PackageColours]
86 Записывает в ColorHex значение PackageColours[PackageEventData.MetaData.PackageInfo.PackageUpdateType].ToHex()
```

<a id="sym-145667"></a>

## UE::ConcertSyncCore::Graphviz::GetEdgeStyle

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 97 · function

```
void UE::ConcertSyncCore::Graphviz::GetEdgeStyle(FGraphStringBuilder & WriteTo,const FActivityDependencyEdge & ToStringify)
```

Границы Ctags · строки 97–107

```
99 Объявляет — const TMap<EDependencyStrength, FString> ArrowTypes { { EDependencyStrength::HardDependency, TEXT("open") }, { EDependencyStrength::PossibleDependency, TEXT("halfopen") } };
104 Объявляет — const FString ArrowHead = ArrowTypes[ToStringify.GetDependencyStrength()];
105 Объявляет — const FString ReasonAsString = LexToString(ToStringify.GetDependencyReason());
106 Операция — WriteTo << "[arrowhead=\"" << *ArrowHead << "\" label = \"" << *ReasonAsString << "\"]"
```

<a id="sym-145668"></a>

## UE::ConcertSyncCore::Graphviz::ExportToGraphviz

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 109 · function

```
FString UE::ConcertSyncCore::Graphviz::ExportToGraphviz(const FActivityDependencyGraph & Graph,const FConcertSyncSessionDatabase & SessionDatabase,ENodeTitleFlags NodeTitleFlags)
```

Границы Ctags · строки 109–127

```
111 Вызывает UE_CLOGF(NodeTitleFlags == ENodeTitleFlags::None, LogConcertDebug, Warning, "No node title flags specified")
113 Объявляет — auto MakeNodeTitle = [&Graph, &SessionDatabase](FGraphStringBuilder& WriteTo, FActivityNodeID ToStringify) { Graphviz::MakeNodeTitle(WriteTo, ToStringify, Graph, SessionDatabase); };
117 Объявляет — auto GetNodeStyle = [&Graph, &SessionDatabase](FGraphStringBuilder& WriteTo, FActivityNodeID ToStringify) { Graphviz::GetNodeStyle(WriteTo, ToStringify, Graph, SessionDatabase); };
121 Объявляет — auto GetEdgeStyle = [](FGraphStringBuilder& WriteTo, FActivityNodeID EdgeStart, const FActivityDependencyEdge& ToStringify) { Graphviz::GetEdgeStyle(WriteTo, ToStringify); };
126 Возвращает ExportToGraphviz(Graph, MakeNodeTitle, GetNodeStyle, GetEdgeStyle)
```

<a id="sym-145669"></a>

## UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 114 · function

```
UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880302(FGraphStringBuilder& WriteTo, FActivityNodeID ToStringify)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [&Graph, &SessionDatabase]
115 Вызывает Graphviz::MakeNodeTitle(WriteTo, ToStringify, Graph, SessionDatabase)
```

<a id="sym-145670"></a>

## UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 118 · function

```
UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880402(FGraphStringBuilder& WriteTo, FActivityNodeID ToStringify)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [&Graph, &SessionDatabase]
119 Вызывает Graphviz::GetNodeStyle(WriteTo, ToStringify, Graph, SessionDatabase)
```

<a id="sym-145671"></a>

## UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880502

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 122 · function

```
UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880502(FGraphStringBuilder& WriteTo, FActivityNodeID EdgeStart, const FActivityDependencyEdge& ToStringify)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — []
123 Вызывает Graphviz::GetEdgeStyle(WriteTo, ToStringify)
```

<a id="sym-145672"></a>

## UE::ConcertSyncCore::Graphviz::ExportToGraphviz

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 129 · function

```
FString UE::ConcertSyncCore::Graphviz::ExportToGraphviz(const FActivityDependencyGraph & Graph,FMakeNodeTitle MakeNodeTitleFunc,FGetNodeStyle GetNodeStyleFunc,FGetEdgeStyle GetEdgeStyleFunc)
```

Границы Ctags · строки 129–170

```
131 Объявляет — FGraphStringBuilder Result;
132 Операция — Result << "digraph ActivityDependencyGraph {\n"
134 Объявляет — TMap<FActivityNodeID, FString> NodeTitles;
135 Объявляет — auto GetTitle = [&NodeTitles, MakeNodeTitleFunc](FActivityNodeID NodeID) { FString* Title = NodeTitles.Find(NodeID); if (!Title) { FGraphStringBuilder TitleBuilder; TitleBuilder << "\""; MakeNodeTitleFunc(TitleBuilder, NodeID); TitleBuilder << "\""; Title = &NodeTitles.Add(NodeID, TitleBuilder.ToString()); }; return *Title; };
148 Вызывает Graph.ForEachNode([&Result, GetTitle, GetNodeStyleFunc, GetEdgeStyleFunc](const FActivityNode& Node) { const FActivityNodeID NodeID = Node.GetNodeIndex(); const FString CurrentNodeTitle = *GetTitle(NodeID); Result << "\t" << *CurrentNodeTitle << " "; GetNodeStyleFunc(Result, NodeID); Result << "\n"; for (const FActivityDependencyEdge& OutgoingDependency : Node.GetDependencies()) { Result << "\t" << CurrentNodeTitle << " -> " << *GetTitle(OutgoingDependency.GetDependedOnNodeID()) << " "; GetEdgeStyleFunc(Result, NodeID, OutgoingDependency); Result << "\n"; } // Make blocks easier to discern for human reader Result << "\n"; })
168 Операция — Result << TEXT("\n}")
169 Возвращает Result.ToString()
```

<a id="sym-145673"></a>

## UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880602

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 136 · function

```
UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880602(FActivityNodeID NodeID)
```

Лямбда AST · строки 136–147

```
135 Захват лямбды — [&NodeTitles, MakeNodeTitleFunc]
137 Объявляет — FString* Title = NodeTitles.Find(NodeID);
138 Если (!Title)
140   Объявляет — FGraphStringBuilder TitleBuilder;
141   Операция — TitleBuilder << "\""
142   Вызывает MakeNodeTitleFunc(TitleBuilder, NodeID)
143   Операция — TitleBuilder << "\""
144   Записывает в Title значение &NodeTitles.Add(NodeID, TitleBuilder.ToString())
145 Операция — ;
146 Возвращает *Title
```

<a id="sym-145674"></a>

## UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880702

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DebugDependencyGraph.cpp, строка 149 · function

```
UE::ConcertSyncCore::Graphviz::ExportToGraphviz::__anond89a68880702(const FActivityNode& Node)
```

Лямбда AST · строки 149–166

```
148 Захват лямбды — [&Result, GetTitle, GetNodeStyleFunc, GetEdgeStyleFunc]
150 Объявляет — const FActivityNodeID NodeID = Node.GetNodeIndex();
151 Объявляет — const FString CurrentNodeTitle = *GetTitle(NodeID);
153 Операция — Result << "\t" << *CurrentNodeTitle << " "
154 Вызывает GetNodeStyleFunc(Result, NodeID)
155 Операция — Result << "\n"
157 Перебор — for (const FActivityDependencyEdge& OutgoingDependency : Node.GetDependencies())
159   Операция — Result << "\t" << CurrentNodeTitle << " -> " << *GetTitle(OutgoingDependency.GetDependedOnNodeID()) << " "
160   Вызывает GetEdgeStyleFunc(Result, NodeID, OutgoingDependency)
161   Операция — Result << "\n"
165 Операция — Result << "\n"
```

<a id="sym-145675"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::BuildGraph

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 44 · prototype

```
FActivityDependencyGraph UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::BuildGraph(const FConcertSyncSessionDatabase & SessionDatabase)
```

[Разбор связанной реализации](symbols-0146.md#sym-145692)

<a id="sym-145676"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::FActivityDependencyGraphBuildAlgorithm

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 53 · prototype

```
UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::FActivityDependencyGraphBuildAlgorithm(const FConcertSyncSessionDatabase & SessionDatabase)
```

[Разбор связанной реализации](symbols-0146.md#sym-145694)

<a id="sym-145677"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::IsRelevantForDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 55 · prototype

```
bool UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::IsRelevantForDependencies(const FConcertSyncActivity & Activity)
```

[Разбор связанной реализации](symbols-0146.md#sym-145695)

<a id="sym-145678"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 57 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies(const FConcertSyncActivity & Activity)
```

[Разбор связанной реализации](symbols-0146.md#sym-145709)

<a id="sym-145679"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 58 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies(const FConcertSyncActivity & Activity,const FConcertSyncTransactionEvent & EventData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145696)

<a id="sym-145680"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 59 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies(const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145698)

<a id="sym-145681"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverAddedPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 61 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverAddedPackageDependencies(const FActivityNodeID NodeID,const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145699)

<a id="sym-145682"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverSavedPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 62 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverSavedPackageDependencies(const FActivityNodeID NodeID,const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145700)

<a id="sym-145683"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverRenamedPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 63 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverRenamedPackageDependencies(const FActivityNodeID NodeID,const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145701)

<a id="sym-145684"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverDeletedPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 64 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverDeletedPackageDependencies(const FActivityNodeID NodeID,const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145702)

<a id="sym-145685"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageEditedDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 66 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageEditedDependencies(const FActivityNodeID DependingNodeID,FName ModifiedPackage)
```

[Разбор связанной реализации](symbols-0146.md#sym-145703)

<a id="sym-145686"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::AddDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 78 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::AddDependencies(const FActivityNodeID NodeID,const FTrackedPackageActivityArray & Dependencies)
```

[Разбор связанной реализации](symbols-0146.md#sym-145704)

<a id="sym-145687"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 80 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages(const FConcertSyncActivity & Activity)
```

[Разбор связанной реализации](symbols-0146.md#sym-145710)

<a id="sym-145688"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 81 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages(const FConcertSyncActivity & Activity,const FConcertSyncTransactionEvent & EventData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145706)

<a id="sym-145689"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 82 · prototype

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages(const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145707)

<a id="sym-145690"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::MakePathFromExportedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 84 · prototype

```
FSoftObjectPath UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::MakePathFromExportedObject(const FConcertExportedObject & ExportedObject) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145708)

<a id="sym-145691"></a>

## UE::ConcertSyncCore::BuildDependencyGraphFrom

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 88 · function

```
UE::ConcertSyncCore::FActivityDependencyGraph UE::ConcertSyncCore::BuildDependencyGraphFrom(const FConcertSyncSessionDatabase & SessionDatabase)
```

Возвращает результат FActivityDependencyGraphBuildAlgorithm::BuildGraph с аргументами SessionDatabase. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88–91

```
90 Возвращает FActivityDependencyGraphBuildAlgorithm::BuildGraph(SessionDatabase)
```

<a id="sym-145692"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::BuildGraph

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 103 · function

```
FActivityDependencyGraph UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::BuildGraph(const FConcertSyncSessionDatabase & SessionDatabase)
```

AST · строки 103–118

```
105 Объявляет — FActivityDependencyGraphBuildAlgorithm Builder(SessionDatabase);
106 Вызывает SessionDatabase.EnumerateActivities([&Builder](FConcertSyncActivity&& Activity) { if (Builder.IsRelevantForDependencies(Activity)) { Builder.DiscoverPackageDependencies(Activity); Builder.TrackAffectedPackages(Activity); } return EBreakBehavior::Continue; })
117 Возвращает Builder.Graph
```

<a id="sym-145693"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::BuildGraph::__anoneb8f1d280102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 107 · function

```
UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::BuildGraph::__anoneb8f1d280102(FConcertSyncActivity&& Activity)
```

Лямбда AST · строки 107–115

```
106 Захват лямбды — [&Builder]
108 Если (Builder.IsRelevantForDependencies(Activity))
110   Вызывает Builder.DiscoverPackageDependencies(Activity)
111   Вызывает Builder.TrackAffectedPackages(Activity)
114 Возвращает EBreakBehavior::Continue
```

<a id="sym-145694"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::FActivityDependencyGraphBuildAlgorithm

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 120 · function

```
UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::FActivityDependencyGraphBuildAlgorithm(const FConcertSyncSessionDatabase & SessionDatabase)
```

AST · строки 120–122

```
121 Инициализирует — : SessionDatabase(SessionDatabase)
122 Пустое тело функции.
```

<a id="sym-145695"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::IsRelevantForDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 124 · function

```
bool UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::IsRelevantForDependencies(const FConcertSyncActivity & Activity)
```

AST · строки 124–128

```
126 Возвращает Activity.EventType == EConcertSyncActivityEventType::Package || Activity.EventType == EConcertSyncActivityEventType::Transaction
```

<a id="sym-145696"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 130 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies(const FConcertSyncActivity & Activity,const FConcertSyncTransactionEvent & EventData)
```

AST · строки 130–204

```
132 Объявляет — const FActivityID CurrentActivityID = Activity.ActivityId;
133 Объявляет — const FActivityNodeID CurrentNodeID = Graph.AddActivity(CurrentActivityID);
135 Объявляет — TSet<FActivityID> CreatedDependencies;
136 Перебор — for (const FConcertExportedObject& ExportedObject : EventData.Transaction.ExportedObjects)
138   Объявляет — const TPair<FActivityID, FPackageTracker::ESubobjectState>* LastActivity = PackageTracker.CreatedOrRemovedSubobjects.Find(MakePathFromExportedObject(ExportedObject));
139   Если (LastActivity)
141     Объявляет — const TOptional<FActivityNodeID> NodeID = Graph.FindNodeByActivity(LastActivity->Key);
142     Вызывает checkf(NodeID, TEXT("If the activity is in CreatedOrRemovedSubobjects, then we should have created a node for it in the graph!"))
144     Объявляет — const EActivityDependencyReason Reason = LastActivity->Value == FPackageTracker::ESubobjectState::Created ? EActivityDependencyReason::SubobjectCreation : EActivityDependencyReason::SubobjectRemoval;
147     Вызывает Graph.AddDependency(CurrentNodeID, FActivityDependencyEdge(*NodeID, Reason, EDependencyStrength::HardDependency))
149     Вызывает CreatedDependencies.Add(LastActivity->Key)
153 Объявляет — auto AddDependency = [this, CurrentActivityID, CurrentNodeID](const FActivityID DependedOnActivityID, EActivityDependencyReason Reason, EDependencyStrength DependencyStrength) { const TOptional<FActivityNodeID> ActivityNodeID = Graph.FindNodeByActivity(DependedOnActivityID); if (ensureMsgf(ActivityNodeID, TEXT("Investigate algorithm. There should be a node for activity %lld because it supposed to have been processed before activity %lld. We assume that earlier activities have smaller IDs than later activities."), DependedOnActivityID, CurrentActivityID)) { Graph.AddDependency(CurrentNodeID, FActivityDependencyEdge(*ActivityNodeID, Reason, DependencyStrength)); } };
162 Перебор — for (const FName ModifiedPackage : EventData.Transaction.ModifiedPackages)
164   Объявляет — const FActivityID* LastModifyingActivity = PackageTracker.ModifiedPackages.Find(ModifiedPackage);
165   Объявляет — const FActivityID* LastAddedActivity = PackageTracker.AddedPackages.Find(ModifiedPackage);
166   Объявляет — const FActivityID* LastRenamingActivity = PackageTracker.RenamedToPackages.Find(ModifiedPackage);
171   Объявляет — const bool bCanConsiderLastModifyingActivity = LastModifyingActivity && (!LastAddedActivity || *LastAddedActivity < *LastModifyingActivity) && (!LastRenamingActivity || *LastRenamingActivity < *LastModifyingActivity);
174   Если (bCanConsiderLastModifyingActivity)
177     Если (!CreatedDependencies.Contains(*LastModifyingActivity))
179       Вызывает AddDependency(*LastModifyingActivity, EActivityDependencyReason::EditAfterPreviousPackageEdit, EDependencyStrength::PossibleDependency)
183   Иначе
183     Если (LastAddedActivity)
185       Вызывает AddDependency(*LastAddedActivity, EActivityDependencyReason::PackageCreation, EDependencyStrength::HardDependency)
188     Иначе
188       Если (LastRenamingActivity)
190         Вызывает AddDependency(*LastRenamingActivity, EActivityDependencyReason::PackageRename, EDependencyStrength::HardDependency)
```

<a id="sym-145697"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies::__anoneb8f1d280202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 154 · function

```
UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies::__anoneb8f1d280202(const FActivityID DependedOnActivityID, EActivityDependencyReason Reason, EDependencyStrength DependencyStrength)
```

Лямбда AST · строки 154–160

```
153 Захват лямбды — [this, CurrentActivityID, CurrentNodeID]
155 Объявляет — const TOptional<FActivityNodeID> ActivityNodeID = Graph.FindNodeByActivity(DependedOnActivityID);
156 Если (ensureMsgf(ActivityNodeID, TEXT("Investigate algorithm. There should be a node for activity %lld because it supposed to have been processed before activity %lld. We assume that earlier activities have smaller IDs than later activities."), DependedOnActivityID, CurrentActivityID))
158   Вызывает Graph.AddDependency(CurrentNodeID, FActivityDependencyEdge(*ActivityNodeID, Reason, DependencyStrength))
```

<a id="sym-145698"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 206 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies(const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

AST · строки 206–235

```
208 Объявляет — const FActivityNodeID NodeID = Graph.AddActivity( Activity.ActivityId, EventData.PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Renamed ? EActivityNodeFlags::RenameActivity : EActivityNodeFlags::None );
214 Выбор ветви — switch (EventData.PackageInfo.PackageUpdateType)
216   Ветка EConcertPackageUpdateType::Added
217     Вызывает DiscoverAddedPackageDependencies(NodeID, Activity, EventData)
218     Выходит из ближайшего цикла или switch — break;
219   Ветка EConcertPackageUpdateType::Saved
220     Вызывает DiscoverSavedPackageDependencies(NodeID, Activity, EventData)
221     Выходит из ближайшего цикла или switch — break;
222   Ветка EConcertPackageUpdateType::Renamed
223     Вызывает DiscoverRenamedPackageDependencies(NodeID, Activity, EventData)
224     Выходит из ближайшего цикла или switch — break;
225   Ветка EConcertPackageUpdateType::Deleted
226     Вызывает DiscoverDeletedPackageDependencies(NodeID, Activity, EventData)
227     Выходит из ближайшего цикла или switch — break;
229   Ветка EConcertPackageUpdateType::Dummy
231     Выходит из ближайшего цикла или switch — break;
232   Ветка default
233     Вызывает checkNoEntry()
```

<a id="sym-145699"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverAddedPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 237 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverAddedPackageDependencies(const FActivityNodeID NodeID,const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

AST · строки 237–249

```
239 Объявляет — const FName& Package = EventData.PackageInfo.PackageName;
240 Объявляет — const FActivityID* LastPackageRemoval = PackageTracker.RemovedPackages.Find(Package);
241 Объявляет — const FActivityID* LastPackageRename = PackageTracker.RenamedToPackages.Find(Package);
243 Вызывает AddDependencies( NodeID, { { LastPackageRemoval, EActivityDependencyReason::PackageRemoval, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity }, { LastPackageRename, EActivityDependencyReason::PackageRename, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity } })
```

<a id="sym-145700"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverSavedPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 251 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverSavedPackageDependencies(const FActivityNodeID NodeID,const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

AST · строки 251–265

```
253 Объявляет — const FName& Package = EventData.PackageInfo.PackageName;
254 Объявляет — const FActivityID* LastPackageAddition = PackageTracker.AddedPackages.Find(Package);
255 Объявляет — const FActivityID* LastPackageRename = PackageTracker.RenamedToPackages.Find(Package);
257 Объявляет — const FTrackedPackageActivityArray Dependencies { { LastPackageAddition, EActivityDependencyReason::PackageCreation, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity }, { LastPackageRename, EActivityDependencyReason::PackageRename, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity } };
261 Вызывает AddDependencies(NodeID, Dependencies)
264 Вызывает DiscoverPackageEditedDependencies(NodeID, Package)
```

<a id="sym-145701"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverRenamedPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 267 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverRenamedPackageDependencies(const FActivityNodeID NodeID,const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

AST · строки 267–354

```
269 Объявляет — const FName& NewPackageName = EventData.PackageInfo.NewPackageName;
270 Объявляет — const FName& OldPackageName = EventData.PackageInfo.PackageName;
273 Объявляет — const FActivityID* NewPackageAdded = PackageTracker.AddedPackages.Find(NewPackageName);
274 Объявляет — const FActivityID* NewPackageRenamed = PackageTracker.RenamedToPackages.Find(NewPackageName);
275 Объявляет — const FActivityID* LastActivityRenamingNewPackageName = PackageTracker.RenamedFromPackages.Find(NewPackageName);
276 Объявляет — const FActivityID* SavedNewPackage = PackageTracker.SavedPackages.Find(NewPackageName);
277 Объявляет — const FActivityID* DeleteNewPackage = PackageTracker.RemovedPackages.Find(NewPackageName);
280 Объявляет — const bool bIsNewPackageActivityValid = NewPackageAdded && (!DeleteNewPackage || *DeleteNewPackage < *NewPackageAdded) && (!LastActivityRenamingNewPackageName || *LastActivityRenamingNewPackageName < *NewPackageAdded);
283 Объявляет — const bool bIsNewPackageRenamedValid = NewPackageRenamed && (!NewPackageAdded || *NewPackageAdded < *NewPackageRenamed) && (!LastActivityRenamingNewPackageName || *LastActivityRenamingNewPackageName < *NewPackageRenamed);
287 Объявляет — FTrackedPackageActivityArray NewPackageDependencies;
291 Если (!bIsNewPackageActivityValid && !bIsNewPackageRenamedValid)
294   Записывает в NewPackageDependencies значение {{ SavedNewPackage, EActivityDependencyReason::PackageCreation, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::Always }}
299   Если (SavedNewPackage)
301     Объявляет — const TOptional<FActivityNodeID> SaveNodeId = Graph.FindNodeByActivity(*SavedNewPackage);
302     Вызывает checkf(SaveNodeId.IsSet(), TEXT("SaveNodeId (%lld) preceeds the rename (%lld) so we should already have created a node for it in the graph!"), *SavedNewPackage, Activity.ActivityId)
303     Вызывает DiscoverPackageEditedDependencies(*SaveNodeId, OldPackageName)
306 Иначе
308   Если (bIsNewPackageActivityValid)
310     Вызывает NewPackageDependencies.Add({ NewPackageAdded, EActivityDependencyReason::PackageCreation, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity })
312   Если (bIsNewPackageRenamedValid)
314     Вызывает NewPackageDependencies.Add({ NewPackageRenamed, EActivityDependencyReason::PackageRename, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity })
319 Объявляет — const FActivityID* OldPackageAdded = PackageTracker.AddedPackages.Find(OldPackageName);
320 Объявляет — const FActivityID* OldPackageRenamed = PackageTracker.RenamedToPackages.Find(OldPackageName);
321 Объявляет — const FActivityID* LastActivityRenamingOldPackageName = PackageTracker.RenamedFromPackages.Find(OldPackageName);
322 Объявляет — const FActivityID* SavedOldPackage = PackageTracker.SavedPackages.Find(OldPackageName);
323 Объявляет — const FActivityID* DeleteOldPackage = PackageTracker.RemovedPackages.Find(OldPackageName);
326 Объявляет — const bool bIsOldPackageActivityValid = OldPackageAdded && (!DeleteOldPackage || *DeleteOldPackage < *OldPackageAdded) && (!LastActivityRenamingOldPackageName || *LastActivityRenamingOldPackageName < *OldPackageAdded);
329 Объявляет — const bool bIsOldPackageRenamedValid = OldPackageRenamed && (!OldPackageAdded || *OldPackageAdded < *OldPackageRenamed) && (!LastActivityRenamingOldPackageName || *LastActivityRenamingOldPackageName < *OldPackageRenamed);
333 Объявляет — FTrackedPackageActivityArray OldPackageDependencies;
335 Если (!bIsOldPackageActivityValid && !bIsOldPackageRenamedValid)
338   Записывает в OldPackageDependencies значение {{ SavedOldPackage, EActivityDependencyReason::PackageCreation, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::Always }}
340 Иначе
342   Если (bIsOldPackageActivityValid)
344     Вызывает OldPackageDependencies.Add({ OldPackageAdded, EActivityDependencyReason::PackageCreation, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity })
346   Если (bIsOldPackageRenamedValid)
348     Вызывает OldPackageDependencies.Add({ OldPackageRenamed, EActivityDependencyReason::PackageRename, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity })
352 Вызывает AddDependencies(NodeID, NewPackageDependencies)
353 Вызывает AddDependencies(NodeID, OldPackageDependencies)
```

<a id="sym-145702"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverDeletedPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 356 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverDeletedPackageDependencies(const FActivityNodeID NodeID,const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

AST · строки 356–368

```
358 Объявляет — const FName& Package = EventData.PackageInfo.PackageName;
359 Объявляет — const FActivityID* LastPackageAddition = PackageTracker.AddedPackages.Find(Package);
360 Объявляет — const FActivityID* LastPackageRename = PackageTracker.RenamedToPackages.Find(Package);
362 Вызывает AddDependencies( NodeID, { { LastPackageAddition, EActivityDependencyReason::PackageCreation, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity}, { LastPackageRename, EActivityDependencyReason::PackageRename, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::OnlyLatestActivity } })
```

<a id="sym-145703"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageEditedDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 370 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageEditedDependencies(const FActivityNodeID DependingNodeID,FName ModifiedPackage)
```

AST · строки 370–381

```
372 Объявляет — TArray<FActivityID> TransactionsAffectingPackage;
373 Вызывает PackageTracker.TransactionsAffectingPackageSinceLastPackageActivity.RemoveAndCopyValue(ModifiedPackage, TransactionsAffectingPackage)
374 Перебор — for (const FActivityID& TransactionActivityID : TransactionsAffectingPackage)
376   Вызывает AddDependencies( DependingNodeID, {{ &TransactionActivityID, EActivityDependencyReason::PackageEdited, EDependencyStrength::HardDependency, EPackageAddDependencyCondition::Always }} )
```

<a id="sym-145704"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::AddDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 383 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::AddDependencies(const FActivityNodeID NodeID,const FTrackedPackageActivityArray & Dependencies)
```

AST · строки 383–426

```
385 Объявляет — auto AddDependency = [this, NodeID](const FPackageActivityItem& Dependency) { const FActivityID* ActivityID = Dependency.Get<0>(); const TOptional<FActivityNodeID> TargetNodeID = Graph.FindNodeByActivity(*ActivityID); if (!ensureMsgf(TargetNodeID, TEXT("Investigate algorithm. There should be a node for activity %lld because it supposed to have been processed before activity %lld. We assume that earlier activities have smaller IDs than later activities."), *ActivityID, NodeID.ID)) { return; } const EActivityDependencyReason Reason = Dependency.Get<1>(); Graph.AddDependency(NodeID, FActivityDependencyEdge(*TargetNodeID, Reason, Dependency.Get<2>())); };
398 Объявляет — const FPackageActivityItem* LatestDependency = nullptr;
399 Перебор — for (const FPackageActivityItem& Dependency : Dependencies)
401   Объявляет — const FActivityID* DependencyActivityID = Dependency.Get<0>();
402   Если (!DependencyActivityID)
404     Переходит к следующей итерации — continue;
407   Если (Dependency.Get<3>() == EPackageAddDependencyCondition::Always)
409     Вызывает AddDependency(Dependency)
411   Иначе
413     Вызывает check(Dependency.Get<3>() == EPackageAddDependencyCondition::OnlyLatestActivity)
414     Объявляет — const bool bCurrentActivityIsNewer = !LatestDependency || *LatestDependency->Get<0>() < *DependencyActivityID;
415     Если (bCurrentActivityIsNewer)
417       Записывает в LatestDependency значение &Dependency
422 Если (LatestDependency)
424   Вызывает AddDependency(*LatestDependency)
```

<a id="sym-145705"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::AddDependencies::__anoneb8f1d280302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 386 · function

```
UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::AddDependencies::__anoneb8f1d280302(const FPackageActivityItem& Dependency)
```

Лямбда AST · строки 386–396

```
385 Захват лямбды — [this, NodeID]
387 Объявляет — const FActivityID* ActivityID = Dependency.Get<0>();
388 Объявляет — const TOptional<FActivityNodeID> TargetNodeID = Graph.FindNodeByActivity(*ActivityID);
389 Если (!ensureMsgf(TargetNodeID, TEXT("Investigate algorithm. There should be a node for activity %lld because it supposed to have been processed before activity %lld. We assume that earlier activities have smaller IDs than later activities."), *ActivityID, NodeID.ID))
391   Завершает вызов без значения
394 Объявляет — const EActivityDependencyReason Reason = Dependency.Get<1>();
395 Вызывает Graph.AddDependency(NodeID, FActivityDependencyEdge(*TargetNodeID, Reason, Dependency.Get<2>()))
```

<a id="sym-145706"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 428 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages(const FConcertSyncActivity & Activity,const FConcertSyncTransactionEvent & EventData)
```

AST · строки 428–450

```
430 Перебор — for (FName ModifiedPackage : EventData.Transaction.ModifiedPackages)
432   Вызывает PackageTracker.ModifiedPackages.Add(ModifiedPackage, Activity.ActivityId)
434   Вызывает PackageTracker.TransactionsAffectingPackageSinceLastPackageActivity .FindOrAdd(ModifiedPackage) .Add(Activity.ActivityId)
439 Перебор — for (const FConcertExportedObject& ExportedObject : EventData.Transaction.ExportedObjects)
441   Если (ExportedObject.ObjectData.bAllowCreate && ensure(!ExportedObject.ObjectData.bIsPendingKill))
443     Вызывает PackageTracker.CreatedOrRemovedSubobjects.Add(MakePathFromExportedObject(ExportedObject), { Activity.ActivityId, FPackageTracker::ESubobjectState::Created })
445   Иначе
445     Если (ExportedObject.ObjectData.bIsPendingKill && ensure(!ExportedObject.ObjectData.bAllowCreate))
447       Вызывает PackageTracker.CreatedOrRemovedSubobjects.Add(MakePathFromExportedObject(ExportedObject), { Activity.ActivityId, FPackageTracker::ESubobjectState::Removed })
```

<a id="sym-145707"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 452 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages(const FConcertSyncActivity & Activity,const FConcertSyncPackageEventMetaData & EventData)
```

AST · строки 452–484

```
454 Объявляет — const FName PackageName = EventData.PackageInfo.PackageName;
455 Объявляет — const FActivityID ActivityID = Activity.ActivityId;
456 Выбор ветви — switch (EventData.PackageInfo.PackageUpdateType)
458   Ветка EConcertPackageUpdateType::Added
459     Вызывает PackageTracker.AddedPackages.Add(PackageName, ActivityID)
460     Выходит из ближайшего цикла или switch — break;
462   Ветка EConcertPackageUpdateType::Saved
463     Вызывает PackageTracker.SavedPackages.Add(PackageName, ActivityID)
464     Вызывает PackageTracker.TransactionsAffectingPackageSinceLastPackageActivity.Remove(PackageName)
465     Выходит из ближайшего цикла или switch — break;
467   Ветка EConcertPackageUpdateType::Renamed
468     Вызывает PackageTracker.RenamedToPackages.Add(EventData.PackageInfo.NewPackageName, ActivityID)
469     Вызывает PackageTracker.RenamedFromPackages.Add(EventData.PackageInfo.PackageName, ActivityID)
470     Выходит из ближайшего цикла или switch — break;
472   Ветка EConcertPackageUpdateType::Deleted
473     Вызывает PackageTracker.RemovedPackages.Add(PackageName, ActivityID)
474     Вызывает PackageTracker.TransactionsAffectingPackageSinceLastPackageActivity.Remove(PackageName)
475     Выходит из ближайшего цикла или switch — break;
477   Ветка EConcertPackageUpdateType::Dummy
479     Выходит из ближайшего цикла или switch — break;
481   Ветка default
482     Вызывает checkNoEntry()
```

<a id="sym-145708"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::MakePathFromExportedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 486 · function

```
FSoftObjectPath UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::MakePathFromExportedObject(const FConcertExportedObject & ExportedObject) const
```

AST · строки 486–489

```
488 Возвращает FSoftObjectPath(FString::Printf(TEXT("%s.%s"), *ExportedObject.ObjectId.ObjectOuterPathName.ToString(), *ExportedObject.ObjectId.ObjectName.ToString()))
```

<a id="sym-145709"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 523 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::DiscoverPackageDependencies(const FConcertSyncActivity & Activity)
```

Текст тела в диапазоне Ctags · строки 523–526

```
525 Строка реализации — FORWARD_ACTIVITY(Activity, DiscoverPackageDependencies)
```

<a id="sym-145710"></a>

## UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/DependencyGraphBuilder.cpp, строка 528 · function

```
void UE::ConcertSyncCore::FActivityDependencyGraphBuildAlgorithm::TrackAffectedPackages(const FConcertSyncActivity & Activity)
```

Текст тела в диапазоне Ctags · строки 528–531

```
530 Строка реализации — FORWARD_ACTIVITY(Activity, TrackAffectedPackages)
```

<a id="sym-145711"></a>

## UE::ConcertSyncCore::AnalyseActivityDependencies_BottomUp

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/HistoryBottomUpAnalysis.cpp, строка 13 · function

```
FHistoryAnalysisResult UE::ConcertSyncCore::AnalyseActivityDependencies_BottomUp(const TSet<FActivityID> & ActivitiesToEdit,const FActivityDependencyGraph & DependencyGraph,bool bAddEditedAsHardDependencies)
```

AST · строки 13–111

```
15 Объявляет — FHistoryAnalysisResult Result;
17 Объявляет — TSet<FActivityNodeID> PossibleDoubleEnqueuingProtection;
18 Объявляет — TQueue<FActivityNodeID> PossibleDependencyActivitiesToAnalyse;
19 Объявляет — FActivityNodeID CurrentActivityID;
21 Объявляет — TSet<FActivityNodeID> HardDoubleEnqueuingProtection;
22 Объявляет — TQueue<FActivityNodeID> HardDependencyActivitiesToAnalyse;
23 Перебор — for (const FActivityID ActivityToDelete : ActivitiesToEdit)
25   Объявляет — const TOptional<FActivityNodeID> NodeID = DependencyGraph.FindNodeByActivity(ActivityToDelete);
26   Если (ensureMsgf(NodeID, TEXT("Graph does not correspond to ActivitiesToDelete")))
28     Вызывает HardDoubleEnqueuingProtection.Add(*NodeID)
29     Вызывает HardDependencyActivitiesToAnalyse.Enqueue(*NodeID)
48 Цикл с условием — while (HardDependencyActivitiesToAnalyse.Dequeue(CurrentActivityID))
50   Объявляет — const FActivityNode& ActivityNode = DependencyGraph.GetNodeById(CurrentActivityID);
52   Объявляет — const FActivityID ActivityID = ActivityNode.GetActivityId();
53   Если (bAddEditedAsHardDependencies || !ActivitiesToEdit.Contains(ActivityID))
55     Вызывает Result.HardDependencies.Add(ActivityID)
58   Перебор — for (const FActivityDependencyEdge& Dependency : ActivityNode.GetDependencies())
60     Объявляет — const FActivityNodeID& DependedOnNodeId = Dependency.GetDependedOnNodeID();
61     Если (Dependency.GetDependencyStrength() == EDependencyStrength::HardDependency)
63       Если (!HardDoubleEnqueuingProtection.Contains(DependedOnNodeId))
65         Вызывает HardDoubleEnqueuingProtection.Add(DependedOnNodeId)
66         Вызывает HardDependencyActivitiesToAnalyse.Enqueue(DependedOnNodeId)
69     Иначе
71       Вызывает check(Dependency.GetDependencyStrength() == EDependencyStrength::PossibleDependency)
73       Если (!PossibleDoubleEnqueuingProtection.Contains(DependedOnNodeId))
75         Вызывает PossibleDoubleEnqueuingProtection.Add(DependedOnNodeId)
76         Вызывает PossibleDependencyActivitiesToAnalyse.Enqueue(DependedOnNodeId)
83 Цикл с условием — while (PossibleDependencyActivitiesToAnalyse.Dequeue(CurrentActivityID))
86   Если (HardDoubleEnqueuingProtection.Contains(CurrentActivityID))
88     Переходит к следующей итерации — continue;
91   Объявляет — const FActivityNode& ActivityNode = DependencyGraph.GetNodeById(CurrentActivityID);
92   Вызывает Result.PossibleDependencies.Add(ActivityNode.GetActivityId())
94   Перебор — for (const FActivityDependencyEdge& Dependency : ActivityNode.GetDependencies())
96     Объявляет — const FActivityNodeID& DependedOnNodeId = Dependency.GetDependedOnNodeID();
97     Если (Dependency.GetDependencyStrength() == EDependencyStrength::PossibleDependency && !HardDoubleEnqueuingProtection.Contains(DependedOnNodeId) && !PossibleDoubleEnqueuingProtection.Contains(DependedOnNodeId))
101       Если (!PossibleDoubleEnqueuingProtection.Contains(DependedOnNodeId))
103         Вызывает PossibleDoubleEnqueuingProtection.Add(DependedOnNodeId)
104         Вызывает PossibleDependencyActivitiesToAnalyse.Enqueue(DependedOnNodeId)
110 Возвращает Result
```

<a id="sym-145712"></a>

## UE::ConcertSyncCore::CombineRequirements

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/HistoryEdition.cpp, строка 11 · function

```
TSet<FActivityID> UE::ConcertSyncCore::CombineRequirements(const FHistoryAnalysisResult & ToDelete)
```

AST · строки 11–23

```
13 Объявляет — TSet<FActivityID> Result;
14 Перебор — for (const FActivityID ActivityID : ToDelete.HardDependencies)
16   Вызывает Result.Add(ActivityID)
18 Перебор — for (const FActivityID ActivityID : ToDelete.PossibleDependencies)
20   Вызывает Result.Add(ActivityID)
22 Возвращает Result
```

<a id="sym-145713"></a>

## UE::ConcertSyncCore::AnalyseActivityDependencies_TopDown

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/HistoryTopDownAnalysis.cpp, строка 16 · function

```
FHistoryAnalysisResult UE::ConcertSyncCore::AnalyseActivityDependencies_TopDown(const TSet<FActivityID> & ActivitiesToDelete,const FConcertSyncSessionDatabase & Database,bool bAddActivitiesToDelete)
```

AST · строки 16–20

```
18 Объявляет — const FActivityDependencyGraph Graph = BuildDependencyGraphFrom(Database);
19 Возвращает AnalyseActivityDependencies_TopDown(ActivitiesToDelete, Graph, bAddActivitiesToDelete)
```

<a id="sym-145714"></a>

## UE::ConcertSyncCore::AddSavePackageActivityAssociatedWithRenamePackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/HistoryTopDownAnalysis.cpp, строка 26 · prototype

```
void UE::ConcertSyncCore::AddSavePackageActivityAssociatedWithRenamePackageActivity(const FActivityDependencyGraph & DependencyGraph,const FActivityNode & PossibleRenameActivityNode,TSet<FActivityNodeID> & DoubleEnqueuingProtection,TQueue<FActivityNodeID> & ActivitiesToAnalyse)
```

[Разбор связанной реализации](symbols-0146.md#sym-145716)

Комментарий исходника

```
If PossibleRenameActivityNode is a rename activity, then this function adds the activity that created the renamed-to package.
This implies that PossibleRenameActivityNode is EConcertSyncActivityEventType::Package and has EConcertPackageUpdateType::Renamed.
```

<a id="sym-145715"></a>

## UE::ConcertSyncCore::AnalyseActivityDependencies_TopDown

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/HistoryTopDownAnalysis.cpp, строка 28 · function

```
FHistoryAnalysisResult UE::ConcertSyncCore::AnalyseActivityDependencies_TopDown(const TSet<FActivityID> & ActivitiesToEdit,const FActivityDependencyGraph & DependencyGraph,bool bAddEditedAsHardDependencies)
```

AST · строки 28–127

```
30 Объявляет — FHistoryAnalysisResult Result;
32 Объявляет — TSet<FActivityNodeID> PossibleDoubleEnqueuingProtection;
33 Объявляет — TQueue<FActivityNodeID> PossibleDependencyActivitiesToAnalyse;
34 Объявляет — FActivityNodeID CurrentActivityID;
36 Объявляет — TSet<FActivityNodeID> HardDoubleEnqueuingProtection;
37 Объявляет — TQueue<FActivityNodeID> HardDependencyActivitiesToAnalyse;
38 Перебор — for (const FActivityID ActivityToDelete : ActivitiesToEdit)
40   Объявляет — const TOptional<FActivityNodeID> NodeID = DependencyGraph.FindNodeByActivity(ActivityToDelete);
41   Если (ensureMsgf(NodeID, TEXT("Graph does not correspond to ActivitiesToDelete")))
43     Вызывает HardDoubleEnqueuingProtection.Add(*NodeID)
44     Вызывает HardDependencyActivitiesToAnalyse.Enqueue(*NodeID)
45     Вызывает AddSavePackageActivityAssociatedWithRenamePackageActivity(DependencyGraph, DependencyGraph.GetNodeById(*NodeID), PossibleDoubleEnqueuingProtection, PossibleDependencyActivitiesToAnalyse)
64 Цикл с условием — while (HardDependencyActivitiesToAnalyse.Dequeue(CurrentActivityID))
66   Объявляет — const FActivityNode& ActivityNode = DependencyGraph.GetNodeById(CurrentActivityID);
68   Объявляет — const FActivityID ActivityID = ActivityNode.GetActivityId();
69   Если (bAddEditedAsHardDependencies || !ActivitiesToEdit.Contains(ActivityID))
71     Вызывает Result.HardDependencies.Add(ActivityID)
74   Перебор — for (const FActivityNodeID& ChildID : ActivityNode.GetAffectedChildren())
76     Объявляет — const FActivityNode& ChildNode = DependencyGraph.GetNodeById(ChildID);
79     Если (ChildNode.DependsOnActivity(ActivityID, DependencyGraph, {}, EDependencyStrength::HardDependency))
81       Если (!HardDoubleEnqueuingProtection.Contains(ChildID))
83         Вызывает HardDoubleEnqueuingProtection.Add(ChildID)
84         Вызывает HardDependencyActivitiesToAnalyse.Enqueue(ChildID)
85         Вызывает AddSavePackageActivityAssociatedWithRenamePackageActivity(DependencyGraph, ChildNode, PossibleDoubleEnqueuingProtection, PossibleDependencyActivitiesToAnalyse)
88     Иначе
88       Если (ChildNode.DependsOnActivity(ActivityID, DependencyGraph, {}, EDependencyStrength::PossibleDependency))
90         Если (!HardDoubleEnqueuingProtection.Contains(ChildID) && !PossibleDoubleEnqueuingProtection.Contains(ChildID))
92           Вызывает PossibleDoubleEnqueuingProtection.Add(ChildID)
93           Вызывает PossibleDependencyActivitiesToAnalyse.Enqueue(ChildID)
94           Вызывает AddSavePackageActivityAssociatedWithRenamePackageActivity(DependencyGraph, ChildNode, PossibleDoubleEnqueuingProtection, PossibleDependencyActivitiesToAnalyse)
101 Цикл с условием — while (PossibleDependencyActivitiesToAnalyse.Dequeue(CurrentActivityID))
104   Если (HardDoubleEnqueuingProtection.Contains(CurrentActivityID))
106     Переходит к следующей итерации — continue;
109   Объявляет — const FActivityNode& ActivityNode = DependencyGraph.GetNodeById(CurrentActivityID);
110   Объявляет — const FActivityID ActivityID = ActivityNode.GetActivityId();
111   Вызывает Result.PossibleDependencies.Add(ActivityNode.GetActivityId())
112   Перебор — for (const FActivityNodeID& ChildID : ActivityNode.GetAffectedChildren())
114     Объявляет — const FActivityNode& ChildNode = DependencyGraph.GetNodeById(ChildID);
115     Если (ChildNode.DependsOnActivity(ActivityID, DependencyGraph, {}, EDependencyStrength::PossibleDependency) && !HardDoubleEnqueuingProtection.Contains(ChildID) && !PossibleDoubleEnqueuingProtection.Contains(ChildID))
119       Вызывает PossibleDoubleEnqueuingProtection.Add(ChildID)
120       Вызывает PossibleDependencyActivitiesToAnalyse.Enqueue(ChildID)
121       Вызывает AddSavePackageActivityAssociatedWithRenamePackageActivity(DependencyGraph, ChildNode, PossibleDoubleEnqueuingProtection, PossibleDependencyActivitiesToAnalyse)
126 Возвращает Result
```

<a id="sym-145716"></a>

## UE::ConcertSyncCore::AddSavePackageActivityAssociatedWithRenamePackageActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/HistoryTopDownAnalysis.cpp, строка 129 · function

```
void UE::ConcertSyncCore::AddSavePackageActivityAssociatedWithRenamePackageActivity(const FActivityDependencyGraph & DependencyGraph,const FActivityNode & PossibleRenameActivityNode,TSet<FActivityNodeID> & DoubleEnqueuingProtection,TQueue<FActivityNodeID> & ActivitiesToAnalyse)
```

AST · строки 129–151

```
131 Если ((PossibleRenameActivityNode.GetNodeFlags() & EActivityNodeFlags::RenameActivity) == EActivityNodeFlags::None)
133   Завершает вызов без значения
139 Объявляет — const FActivityDependencyEdge* PackageCreationDependency = Algo::FindByPredicate(PossibleRenameActivityNode.GetDependencies(), [](const FActivityDependencyEdge& Dependency) { const bool bIsAssociatedCreationActivity = Dependency.GetDependencyReason() == EActivityDependencyReason::PackageCreation && Dependency.GetDependencyStrength() == EDependencyStrength::HardDependency; return bIsAssociatedCreationActivity; });
145 Если (ensureMsgf(PackageCreationDependency, TEXT("Rename activities should have a hard dependency to the activity that creatd the renamed-to package")) && !DoubleEnqueuingProtection.Contains(PackageCreationDependency->GetDependedOnNodeID()))
148   Вызывает DoubleEnqueuingProtection.Add(PackageCreationDependency->GetDependedOnNodeID())
149   Вызывает ActivitiesToAnalyse.Enqueue(PackageCreationDependency->GetDependedOnNodeID())
```

<a id="sym-145717"></a>

## UE::ConcertSyncCore::AddSavePackageActivityAssociatedWithRenamePackageActivity::__anond736f3510102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/HistoryEdition/HistoryTopDownAnalysis.cpp, строка 141 · function

```
UE::ConcertSyncCore::AddSavePackageActivityAssociatedWithRenamePackageActivity::__anond736f3510102(const FActivityDependencyEdge& Dependency)
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — []
142 Объявляет — const bool bIsAssociatedCreationActivity = Dependency.GetDependencyReason() == EActivityDependencyReason::PackageCreation && Dependency.GetDependencyStrength() == EDependencyStrength::HardDependency;
143 Возвращает bIsAssociatedCreationActivity
```

<a id="sym-145718"></a>

## UE::ConcertSyncCore::Private::IndexOfChildInUniquePtrArray

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 12 · function

```
int32 UE::ConcertSyncCore::Private::IndexOfChildInUniquePtrArray(const TArray<TUniquePtr<T>> & Children,T * Child)
```

AST · строки 12–18

```
14 Возвращает Children.IndexOfByPredicate([Child](const TUniquePtr<T>& TreeNode) { return TreeNode.Get() == Child; })
```

<a id="sym-145719"></a>

## UE::ConcertSyncCore::Private::IndexOfChildInUniquePtrArray::__anon6618fa810102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 15 · function

```
UE::ConcertSyncCore::Private::IndexOfChildInUniquePtrArray::__anon6618fa810102(const TUniquePtr<T>& TreeNode)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — [Child]
16 Возвращает TreeNode.Get() == Child
```

<a id="sym-145720"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::FObjectPathHierarchy

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 21 · function

```
UE::ConcertSyncCore::FObjectPathHierarchy::FObjectPathHierarchy(FObjectPathHierarchy && Other)
```

AST · строки 21–24

```
22 Инициализирует — : AssetNodes(MoveTemp(Other.AssetNodes)) , CachedNodes(MoveTemp(Other.CachedNodes))
24 Пустое тело функции.
```

<a id="sym-145721"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 26 · function

```
FObjectPathHierarchy & UE::ConcertSyncCore::FObjectPathHierarchy::operator =(FObjectPathHierarchy && Other)
```

Границы Ctags · строки 26–36

```
28 Если (this == &Other)
30   Возвращает *this
33 Записывает в AssetNodes значение MoveTemp(Other.AssetNodes)
34 Записывает в CachedNodes значение MoveTemp(Other.CachedNodes)
35 Возвращает *this
```

<a id="sym-145722"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::TraverseTopToBottom

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 38 · function

```
void UE::ConcertSyncCore::FObjectPathHierarchy::TraverseTopToBottom(TFunctionRef<ETreeTraversalBehavior (const FChildRelation & Relation)> Callback,const FSoftObjectPath & Start) const
```

AST · строки 38–57

```
40 Объявляет — const bool bHasStart = !Start.IsNull();
41 Если (!bHasStart)
43   Перебор — for (const TUniquePtr<FTreeNode>& Asset : AssetNodes)
45     Если (!Asset->Children.IsEmpty() && TraverseTopToBottomInternal(Asset->Data, Asset->Children, Callback) == ETreeTraversalBehavior::Break)
48       Выходит из ближайшего цикла или switch — break;
52 Иначе
52   Если (FTreeNode*const*const TreeNode = CachedNodes.Find(Start))
54     Объявляет — const FTreeNode& Node = **TreeNode;
55     Вызывает TraverseTopToBottomInternal(Node.Data, Node.Children, Callback)
```

<a id="sym-145723"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::TraverseBottomToTop

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 59 · function

```
void UE::ConcertSyncCore::FObjectPathHierarchy::TraverseBottomToTop(TFunctionRef<EBreakBehavior (const FChildRelation & Relation)> Callback,const FSoftObjectPath & Start) const
```

AST · строки 59–78

```
61 Объявляет — const bool bHasStart = !Start.IsNull();
62 Если (!bHasStart)
64   Перебор — for (const TUniquePtr<FTreeNode>& Asset : AssetNodes)
66     Если (!Asset->Children.IsEmpty() && TraverseBottomToTopInternal(Asset->Data, Asset->Children, Callback) == EBreakBehavior::Break)
69       Выходит из ближайшего цикла или switch — break;
73 Иначе
73   Если (FTreeNode*const*const TreeNode = CachedNodes.Find(Start))
75     Объявляет — const FTreeNode& Node = **TreeNode;
76     Вызывает TraverseBottomToTopInternal(Node.Data, Node.Children, Callback)
```

<a id="sym-145724"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::IsInHierarchy

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 80 · function

```
TOptional<EHierarchyObjectType> UE::ConcertSyncCore::FObjectPathHierarchy::IsInHierarchy(const FSoftObjectPath & Object) const
```

AST · строки 80–86

```
82 Объявляет — FTreeNode*const*const TreeNode = CachedNodes.Find(Object);
83 Возвращает TreeNode ? (*TreeNode)->Data.Type : TOptional<EHierarchyObjectType>{}
```

<a id="sym-145725"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::HasChildren

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 88 · function

```
bool UE::ConcertSyncCore::FObjectPathHierarchy::HasChildren(const FSoftObjectPath & Object) const
```

AST · строки 88–92

```
90 Объявляет — FTreeNode*const*const TreeNode = CachedNodes.Find(Object);
91 Возвращает TreeNode && !(*TreeNode)->Children.IsEmpty()
```

<a id="sym-145726"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::IsAssetInHierarchy

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 94 · function

```
bool UE::ConcertSyncCore::FObjectPathHierarchy::IsAssetInHierarchy(const FSoftObjectPath & Object) const
```

AST · строки 94–100

```
96 Возвращает AssetNodes.ContainsByPredicate([&Object](const TUniquePtr<FTreeNode>& Node) { return Node->Data.Object == Object; })
```

<a id="sym-145727"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::IsAssetInHierarchy::__anon6618fa810202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 97 · function

```
UE::ConcertSyncCore::FObjectPathHierarchy::IsAssetInHierarchy::__anon6618fa810202(const TUniquePtr<FTreeNode>& Node)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [&Object]
98 Возвращает Node->Data.Object == Object
```

<a id="sym-145728"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::AddObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 102 · function

```
void UE::ConcertSyncCore::FObjectPathHierarchy::AddObject(const FSoftObjectPath & ObjectPath)
```

AST · строки 102–143

```
104 Если (FTreeNode** TreeNode = CachedNodes.Find(ObjectPath))
106   Записывает в (*TreeNode)->Data.Type значение EHierarchyObjectType::Explicit
107   Завершает вызов без значения
110 Объявляет — TUniquePtr<FTreeNode> NodeToInsert = MakeUnique<FTreeNode>(FObjectHierarchyInfo{ ObjectPath, EHierarchyObjectType::Explicit });
112 Цикл — for (FSoftObjectPath CurrentPath = ObjectPath; !CurrentPath.IsNull();)
114   Вызывает CachedNodes.Add(CurrentPath, NodeToInsert.Get())
117   Объявляет — TOptional<FSoftObjectPath> OptionalParentPath = GetOuterPath(CurrentPath);
118   Если (!OptionalParentPath)
120     Вызывает AssetNodes.Emplace(MoveTemp(NodeToInsert))
121     Завершает вызов без значения
124   Объявляет — const FSoftObjectPath& ParentPath = *OptionalParentPath;
125   Объявляет — FTreeNode** ParentNode = CachedNodes.Find(ParentPath);
126   Если (ParentNode)
129     Записывает в NodeToInsert->Parent значение *ParentNode
130     Вызывает (*ParentNode)->Children.Emplace(MoveTemp(NodeToInsert))
131     Выходит из ближайшего цикла или switch — break;
135   Объявляет — TUniquePtr<FTreeNode> Parent = MakeUnique<FTreeNode>(FObjectHierarchyInfo{ ParentPath, EHierarchyObjectType::Implicit });
136   Записывает в NodeToInsert->Parent значение Parent.Get()
137   Вызывает Parent->Children.Emplace(MoveTemp(NodeToInsert))
140   Записывает в NodeToInsert значение MoveTemp(Parent)
141   Записывает в CurrentPath значение ParentPath
```

<a id="sym-145729"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::RemoveObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 145 · function

```
void UE::ConcertSyncCore::FObjectPathHierarchy::RemoveObject(const FSoftObjectPath & Object)
```

AST · строки 145–203

```
147 Объявляет — FTreeNode** PossibleTreeNode = CachedNodes.Find(Object);
148 Если (!PossibleTreeNode)
150   Завершает вызов без значения
154 Объявляет — FTreeNode& NodeToRemove = **PossibleTreeNode;
155 Если (NodeToRemove.Data.Type == EHierarchyObjectType::Implicit)
157   Вызывает ensureMsgf(!NodeToRemove.Children.IsEmpty(), TEXT("Broke invariant: there is supposed to be an explicitly added child."))
158   Завершает вызов без значения
162 Если (!NodeToRemove.Children.IsEmpty())
164   Записывает в NodeToRemove.Data.Type значение EHierarchyObjectType::Implicit
165   Завершает вызов без значения
169 Объявляет — bool bShouldStop = false;
170 Цикл — for (FTreeNode* CurrentNode = &NodeToRemove; CurrentNode && !bShouldStop;)
173   Если (CurrentNode->IsAssetNode())
176     Вызывает CachedNodes.Remove(CurrentNode->Data.Object)
178     Объявляет — const int32 AssetIndex = Private::IndexOfChildInUniquePtrArray(AssetNodes, CurrentNode);
179     Вызывает check(AssetNodes.IsValidIndex(AssetIndex))
180     Вызывает AssetNodes.RemoveAtSwap(AssetIndex)
181     Завершает вызов без значения
184   Объявляет — FTreeNode* Parent = CurrentNode->Parent;
185   Вызывает checkf(Parent, TEXT("CurrentNode %s is not an asset so it should have a parent"), *CurrentNode->Data.Object.ToString())
187   Объявляет — FTreeNode* NodePendingDestruction = CurrentNode;
188   Вызывает CachedNodes.Remove(NodePendingDestruction->Data.Object)
190   Объявляет — const int32 ChildIndex = Private::IndexOfChildInUniquePtrArray(Parent->Children, NodePendingDestruction);
191   Если (ensure(Parent->Children.IsValidIndex(ChildIndex)))
193     Вызывает Parent->Children.RemoveAtSwap(ChildIndex)
197   Записывает в CurrentNode значение Parent
201   Записывает в bShouldStop значение CurrentNode->Data.Type == EHierarchyObjectType::Explicit || CurrentNode->Children.Num() >= 1
```

<a id="sym-145730"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::TraverseTopToBottomInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 205 · function

```
ETreeTraversalBehavior UE::ConcertSyncCore::FObjectPathHierarchy::TraverseTopToBottomInternal(const FObjectHierarchyInfo & OwnerData,const TArray<TUniquePtr<FTreeNode>> & Nodes,TFunctionRef<ETreeTraversalBehavior (const FChildRelation & Relation)> Callback)
```

AST · строки 205–230

```
211 Перебор — for (const TUniquePtr<FTreeNode>& Node : Nodes)
213   Объявляет — const FObjectHierarchyInfo& ChildData = Node->Data;
214   Объявляет — const FChildRelation Relation { OwnerData, ChildData };
215   Выбор ветви — switch (Callback(Relation))
217     Ветка ETreeTraversalBehavior::Continue
218       Если (TraverseTopToBottomInternal(ChildData, Node->Children, Callback) == ETreeTraversalBehavior::Break)
220         Возвращает ETreeTraversalBehavior::Break
222       Переходит к следующей итерации — continue;
223     Ветка ETreeTraversalBehavior::SkipSubtree
223       Переходит к следующей итерации — continue;
224     Ветка ETreeTraversalBehavior::Break
224       Операция — [[fallthrough]];
225     Ветка default
225       Возвращает ETreeTraversalBehavior::Break
229 Возвращает ETreeTraversalBehavior::Continue
```

<a id="sym-145731"></a>

## UE::ConcertSyncCore::FObjectPathHierarchy::TraverseBottomToTopInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectPathHierarchy.cpp, строка 232 · function

```
EBreakBehavior UE::ConcertSyncCore::FObjectPathHierarchy::TraverseBottomToTopInternal(const FObjectHierarchyInfo & OwnerData,const TArray<TUniquePtr<FTreeNode>> & Nodes,TFunctionRef<EBreakBehavior (const FChildRelation & Relation)> Callback)
```

AST · строки 232–254

```
238 Перебор — for (const TUniquePtr<FTreeNode>& Node : Nodes)
240   Если (TraverseBottomToTopInternal(Node->Data, Node->Children, Callback) == EBreakBehavior::Break)
242     Возвращает EBreakBehavior::Break
245   Объявляет — const FObjectHierarchyInfo& ChildData = Node->Data;
246   Объявляет — const FChildRelation Relation { OwnerData, ChildData };
247   Если (Callback(Relation) == EBreakBehavior::Break)
249     Возвращает EBreakBehavior::Break
253 Возвращает EBreakBehavior::Continue
```

<a id="sym-145732"></a>

## UE::ConcertSyncCore::IsActor

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectUtils.cpp, строка 10 · function

```
bool UE::ConcertSyncCore::IsActor(const FSoftObjectPath & SoftObjectPath)
```

AST · строки 10–28

```
14 Объявляет — const FUtf8String& SubPathString = SoftObjectPath.GetSubPathUtf8String();
16 Объявляет — constexpr int32 PersistentLevelStringLength = 16;
17 Объявляет — const bool bIsWorldObject = SubPathString.Contains("PersistentLevel.", ESearchCase::CaseSensitive);
18 Если (!bIsWorldObject)
21   Возвращает {}
25 Объявляет — const int32 StartSearch = PersistentLevelStringLength + 1;
26 Объявляет — const int32 IndexOfDotAfterActorName = SubPathString.Find(".", ESearchCase::CaseSensitive, ESearchDir::FromStart, StartSearch);
27 Возвращает IndexOfDotAfterActorName == INDEX_NONE
```

<a id="sym-145733"></a>

## UE::ConcertSyncCore::GetActorOf

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectUtils.cpp, строка 30 · function

```
TOptional<FSoftObjectPath> UE::ConcertSyncCore::GetActorOf(const FSoftObjectPath & SoftObjectPath)
```

AST · строки 30–57

```
34 Объявляет — const FUtf8String& SubPathString = SoftObjectPath.GetSubPathUtf8String();
36 Объявляет — constexpr int32 PersistentLevelStringLength = 16;
37 Объявляет — const bool bIsWorldObject = SubPathString.Contains("PersistentLevel.", ESearchCase::CaseSensitive);
38 Если (!bIsWorldObject)
41   Возвращает {}
45 Объявляет — const int32 StartSearch = PersistentLevelStringLength + 1;
46 Объявляет — const int32 IndexOfDotAfterActorName = SubPathString.Find(".", ESearchCase::CaseSensitive, ESearchDir::FromStart, StartSearch);
47 Если (IndexOfDotAfterActorName == INDEX_NONE)
50   Возвращает {}
53 Объявляет — const int32 NumToChopOffRight = SubPathString.Len() - IndexOfDotAfterActorName;
54 Объявляет — const FUtf8String NewSubstring = SubPathString.LeftChop(NumToChopOffRight);
55 Объявляет — const FSoftObjectPath PathToOwningActor(SoftObjectPath.GetAssetPath(), NewSubstring);
56 Возвращает PathToOwningActor
```

<a id="sym-145734"></a>

## UE::ConcertSyncCore::ExtractObjectNameFromPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectUtils.cpp, строка 59 · function

```
FUtf8String UE::ConcertSyncCore::ExtractObjectNameFromPath(const FSoftObjectPath & Object)
```

AST · строки 59–69

```
62 Объявляет — const FUtf8String& Subpath = Object.GetSubPathUtf8String();
63 Объявляет — const int32 LastDotIndex = Subpath.Find(".", ESearchCase::CaseSensitive, ESearchDir::FromEnd);
64 Если (LastDotIndex == INDEX_NONE)
66   Возвращает {}
68 Возвращает Subpath.RightChop(LastDotIndex + 1)
```

<a id="sym-145735"></a>

## UE::ConcertSyncCore::ReplaceActorInPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Misc/ObjectUtils.cpp, строка 71 · function

```
TOptional<FSoftObjectPath> UE::ConcertSyncCore::ReplaceActorInPath(const FSoftObjectPath & OldPath,const FSoftObjectPath & NewActor)
```

AST · строки 71–101

```
73 Если (!IsActor(NewActor))
75   Возвращает {}
80 Объявляет — const FUtf8String& OldSubPathString = OldPath.GetSubPathUtf8String();
81 Если (!OldSubPathString.Contains("PersistentLevel.", ESearchCase::CaseSensitive))
83   Возвращает {}
85 Объявляет — const FUtf8String& NewSubPathString = NewActor.GetSubPathUtf8String();
87 Объявляет — constexpr int32 PersistentLevelStringLength = 16;
88 Объявляет — constexpr int32 FirstActorCharIndex = PersistentLevelStringLength + 1;
89 Объявляет — const int32 IndexOfDotAfterActorName_OldSubPath = OldSubPathString.Find(".", ESearchCase::CaseSensitive, ESearchDir::FromStart, FirstActorCharIndex);
91 Объявляет — const bool bOldIsOnlyActor = !OldSubPathString.IsValidIndex(IndexOfDotAfterActorName_OldSubPath);
92 Если (bOldIsOnlyActor)
94   Возвращает NewActor
97 Объявляет — const FUtf8String ReplacedSubPathString = NewSubPathString + "." + OldSubPathString.RightChop(IndexOfDotAfterActorName_OldSubPath + 1);
100 Возвращает FSoftObjectPath(NewActor.GetAssetPath(), ReplacedSubPathString)
```

<a id="sym-145736"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::Private::ForEachClientWithPotentialConflict

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 14 · function

```
void UE::ConcertSyncCore::Replication::AuthorityConflictUtils::Private::ForEachClientWithPotentialConflict(const FSoftObjectPath & Object,TFunctionRef<EBreakBehavior (const FGuid & ClientId,const FGuid & StreamId,const FConcertPropertySelection & ConflictingProperty)> Callback,TArrayView<const FGuid> IgnoredClients,const IReplicationGroundTruth & GroundTruth)
```

AST · строки 14–51

```
21 Вызывает GroundTruth.ForEachClient([&Object, &Callback, &IgnoredClients, &GroundTruth](const FGuid& ClientEndpointId) { if (IgnoredClients.Contains(ClientEndpointId)) { return EBreakBehavior::Continue; } EBreakBehavior Result = EBreakBehavior::Continue; GroundTruth.ForEachStream(ClientEndpointId, [&Object, &Callback, &ClientEndpointId, &GroundTruth, &Result](const FGuid& StreamId, const FConcertObjectReplicationMap& ReplicationMap) mutable { // If client has not claimed authority over this object in this stream, skip if (!GroundTruth.HasAuthority(ClientEndpointId, StreamId, Object)) { return EBreakBehavior::Continue; } // This client is using the request object: report the potential conflict ... const FConcertObjectReplicationMap& ObjectReplicationMap = ReplicationMap; const FConcertReplicatedObjectInfo* ReplicationObjectInfo = ObjectReplicationMap.ReplicatedObjects.Find(Object); if (ReplicationObjectInfo && Callback(ClientEndpointId, StreamId, ReplicationObjectInfo->PropertySelection) == EBreakBehavior::Break) { // ... conflict ends iteration Result = EBreakBehavior::Break; return EBreakBehavior::Break; } // ... conflict resolved return EBreakBehavior::Continue; }); return Result; })
```

<a id="sym-145737"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::Private::ForEachClientWithPotentialConflict::__anon079945af0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 22 · function

```
UE::ConcertSyncCore::Replication::AuthorityConflictUtils::Private::ForEachClientWithPotentialConflict::__anon079945af0102(const FGuid& ClientEndpointId)
```

Лямбда AST · строки 22–50

```
21 Захват лямбды — [&Object, &Callback, &IgnoredClients, &GroundTruth]
23 Если (IgnoredClients.Contains(ClientEndpointId))
25   Возвращает EBreakBehavior::Continue
28 Объявляет — EBreakBehavior Result = EBreakBehavior::Continue;
29 Вызывает GroundTruth.ForEachStream(ClientEndpointId, [&Object, &Callback, &ClientEndpointId, &GroundTruth, &Result](const FGuid& StreamId, const FConcertObjectReplicationMap& ReplicationMap) mutable { // If client has not claimed authority over this object in this stream, skip if (!GroundTruth.HasAuthority(ClientEndpointId, StreamId, Object)) { return EBreakBehavior::Continue; } // This client is using the request object: report the potential conflict ... const FConcertObjectReplicationMap& ObjectReplicationMap = ReplicationMap; const FConcertReplicatedObjectInfo* ReplicationObjectInfo = ObjectReplicationMap.ReplicatedObjects.Find(Object); if (ReplicationObjectInfo && Callback(ClientEndpointId, StreamId, ReplicationObjectInfo->PropertySelection) == EBreakBehavior::Break) { // ... conflict ends iteration Result = EBreakBehavior::Break; return EBreakBehavior::Break; } // ... conflict resolved return EBreakBehavior::Continue; })
49 Возвращает Result
```

<a id="sym-145738"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::Private::ForEachClientWithPotentialConflict::__anon079945af0102::__anon079945af0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 30 · function

```
UE::ConcertSyncCore::Replication::AuthorityConflictUtils::Private::ForEachClientWithPotentialConflict::__anon079945af0102::__anon079945af0202(const FGuid& StreamId, const FConcertObjectReplicationMap& ReplicationMap)
```

Лямбда AST · строки 30–48

```
29 Захват лямбды — [&Object, &Callback, &ClientEndpointId, &GroundTruth, &Result]
32 Если (!GroundTruth.HasAuthority(ClientEndpointId, StreamId, Object))
34   Возвращает EBreakBehavior::Continue
38 Объявляет — const FConcertObjectReplicationMap& ObjectReplicationMap = ReplicationMap;
39 Объявляет — const FConcertReplicatedObjectInfo* ReplicationObjectInfo = ObjectReplicationMap.ReplicatedObjects.Find(Object);
40 Если (ReplicationObjectInfo && Callback(ClientEndpointId, StreamId, ReplicationObjectInfo->PropertySelection) == EBreakBehavior::Break)
43   Записывает в Result значение EBreakBehavior::Break
44   Возвращает EBreakBehavior::Break
47 Возвращает EBreakBehavior::Continue
```

<a id="sym-145739"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::EnumerateAuthorityConflicts

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 54 · function

```
EAuthorityConflict UE::ConcertSyncCore::Replication::AuthorityConflictUtils::EnumerateAuthorityConflicts(const FGuid & ClientId,const FSoftObjectPath & Object,const TSet<FConcertPropertyChain> & OverwriteProperties,const IReplicationGroundTruth & GroundTruth,FProcessAuthorityConflict ProcessConflict)
```

AST · строки 54–86

```
62 Объявляет — const FGuid IgnoredClients[] = { ClientId };
64 Объявляет — bool bFreeOfConflicts = true;
65 Вызывает Private::ForEachClientWithPotentialConflict( Object, [&ProcessConflict, &OverwriteProperties, &bFreeOfConflicts](const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertySelection& WrittenProperties) mutable { EBreakBehavior BreakBehavior = EBreakBehavior::Continue; const bool bHasOverlap = FConcertPropertySelection::EnumeratePropertyOverlaps(WrittenProperties.ReplicatedProperties, OverwriteProperties, [&ProcessConflict, &ClientId, &StreamId, &BreakBehavior](const FConcertPropertyChain& Overlap) { BreakBehavior = ProcessConflict(ClientId, StreamId, Overlap); return BreakBehavior; }); // At this point we know that WritingClientId is sending WrittenProperties - if the properties overlap, the authority request is not possible const bool bHasNoConflict = !bHasOverlap; bFreeOfConflicts &= bHasNoConflict; return BreakBehavior; }, IgnoredClients, GroundTruth )
85 Возвращает bFreeOfConflicts ? EAuthorityConflict::Allowed : EAuthorityConflict::Conflict
```

<a id="sym-145740"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::EnumerateAuthorityConflicts::__anon079945af0302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 68 · function

```
UE::ConcertSyncCore::Replication::AuthorityConflictUtils::EnumerateAuthorityConflicts::__anon079945af0302(const FGuid& ClientId, const FGuid& StreamId, const FConcertPropertySelection& WrittenProperties)
```

Лямбда AST · строки 68–81

```
67 Захват лямбды — [&ProcessConflict, &OverwriteProperties, &bFreeOfConflicts]
69 Объявляет — EBreakBehavior BreakBehavior = EBreakBehavior::Continue;
70 Объявляет — const bool bHasOverlap = FConcertPropertySelection::EnumeratePropertyOverlaps(WrittenProperties.ReplicatedProperties, OverwriteProperties, [&ProcessConflict, &ClientId, &StreamId, &BreakBehavior](const FConcertPropertyChain& Overlap) { BreakBehavior = ProcessConflict(ClientId, StreamId, Overlap); return BreakBehavior; });
78 Объявляет — const bool bHasNoConflict = !bHasOverlap;
79 Обновляет bFreeOfConflicts операцией &= с bHasNoConflict
80 Возвращает BreakBehavior
```

<a id="sym-145741"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::EnumerateAuthorityConflicts::__anon079945af0302::__anon079945af0402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 72 · function

```
UE::ConcertSyncCore::Replication::AuthorityConflictUtils::EnumerateAuthorityConflicts::__anon079945af0302::__anon079945af0402(const FConcertPropertyChain& Overlap)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — [&ProcessConflict, &ClientId, &StreamId, &BreakBehavior]
73 Записывает в BreakBehavior значение ProcessConflict(ClientId, StreamId, Overlap)
74 Возвращает BreakBehavior
```

<a id="sym-145742"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromAuthorityRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 88 · function

```
void UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromAuthorityRequest(FConcertReplication_ChangeAuthority_Request & Request,const FGuid & SendingClient,const IReplicationGroundTruth & GroundTruth)
```

AST · строки 88–122

```
91 Вызывает GroundTruth.ForEachStream(SendingClient, [&SendingClient, &Request, &GroundTruth](const FGuid& StreamId, const FConcertObjectReplicationMap& ReplicationMap) { for (auto ChangeIt = Request.TakeAuthority.CreateIterator(); ChangeIt; ++ChangeIt) { TPair<FSoftObjectPath, FConcertStreamArray>& Change = *ChangeIt; const FConcertReplicatedObjectInfo* ObjectInfo = ReplicationMap.ReplicatedObjects.Find(Change.Key); if (!ObjectInfo) { ChangeIt.RemoveCurrent(); continue; } const FSoftObjectPath& ObjectPath = Change.Key; const TSet<FConcertPropertyChain>& Properties = ObjectInfo->PropertySelection.ReplicatedProperties; const EAuthorityConflict Conflict = EnumerateAuthorityConflicts(SendingClient, ObjectPath, Properties, GroundTruth); const bool bHasConflict = Conflict == EAuthorityConflict::Conflict; FConcertStreamArray& StreamArray = Change.Value; if (bHasConflict && StreamArray.StreamIds.Num() > 1) { StreamArray.StreamIds.Remove(StreamId); } else if (bHasConflict) { ChangeIt.RemoveCurrent(); } } return Request.TakeAuthority.IsEmpty() ? EBreakBehavior::Break : EBreakBehavior::Continue; })
```

<a id="sym-145743"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromAuthorityRequest::__anon079945af0502

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 92 · function

```
UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromAuthorityRequest::__anon079945af0502(const FGuid& StreamId, const FConcertObjectReplicationMap& ReplicationMap)
```

Лямбда AST · строки 92–121

```
91 Захват лямбды — [&SendingClient, &Request, &GroundTruth]
93 Цикл — for (auto ChangeIt = Request.TakeAuthority.CreateIterator(); ChangeIt; ++ChangeIt)
95   Объявляет — TPair<FSoftObjectPath, FConcertStreamArray>& Change = *ChangeIt;
97   Объявляет — const FConcertReplicatedObjectInfo* ObjectInfo = ReplicationMap.ReplicatedObjects.Find(Change.Key);
98   Если (!ObjectInfo)
100     Вызывает ChangeIt.RemoveCurrent()
101     Переходит к следующей итерации — continue;
104   Объявляет — const FSoftObjectPath& ObjectPath = Change.Key;
105   Объявляет — const TSet<FConcertPropertyChain>& Properties = ObjectInfo->PropertySelection.ReplicatedProperties;
106   Объявляет — const EAuthorityConflict Conflict = EnumerateAuthorityConflicts(SendingClient, ObjectPath, Properties, GroundTruth);
108   Объявляет — const bool bHasConflict = Conflict == EAuthorityConflict::Conflict;
109   Объявляет — FConcertStreamArray& StreamArray = Change.Value;
110   Если (bHasConflict && StreamArray.StreamIds.Num() > 1)
112     Вызывает StreamArray.StreamIds.Remove(StreamId)
114   Иначе
114     Если (bHasConflict)
116       Вызывает ChangeIt.RemoveCurrent()
120 Возвращает Request.TakeAuthority.IsEmpty() ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-145744"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromStreamRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 124 · function

```
void UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromStreamRequest(FConcertReplication_ChangeStream_Request & Request,const FGuid & SendingClient,const IReplicationGroundTruth & GroundTruth)
```

AST · строки 124–151

```
127 Вызывает GroundTruth.ForEachStream(SendingClient, [&SendingClient, &Request, &GroundTruth](const FGuid& StreamId, const FConcertObjectReplicationMap& ReplicationMap) { for (auto ChangeIt = Request.ObjectsToPut.CreateIterator(); ChangeIt; ++ChangeIt) { const TPair<FConcertObjectInStreamID, FConcertReplication_ChangeStream_PutObject>& Change = *ChangeIt; const FConcertReplication_ChangeStream_PutObject& PutObject = Change.Value; // Just changing the class? if (PutObject.Properties.ReplicatedProperties.IsEmpty()) { continue; } const FSoftObjectPath& ObjectPath = Change.Key.Object; const EAuthorityConflict Conflict = EnumerateAuthorityConflicts(SendingClient, ObjectPath, PutObject.Properties.ReplicatedProperties, GroundTruth); if (Conflict == EAuthorityConflict::Conflict) { ChangeIt.RemoveCurrent(); } } const bool bIsRequestEmpty = Request.ObjectsToPut.IsEmpty(); return bIsRequestEmpty ? EBreakBehavior::Break : EBreakBehavior::Continue; })
```

<a id="sym-145745"></a>

## UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromStreamRequest::__anon079945af0602

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/AuthorityConflictSharedUtils.cpp, строка 128 · function

```
UE::ConcertSyncCore::Replication::AuthorityConflictUtils::CleanseConflictsFromStreamRequest::__anon079945af0602(const FGuid& StreamId, const FConcertObjectReplicationMap& ReplicationMap)
```

Лямбда AST · строки 128–150

```
127 Захват лямбды — [&SendingClient, &Request, &GroundTruth]
129 Цикл — for (auto ChangeIt = Request.ObjectsToPut.CreateIterator(); ChangeIt; ++ChangeIt)
131   Объявляет — const TPair<FConcertObjectInStreamID, FConcertReplication_ChangeStream_PutObject>& Change = *ChangeIt;
132   Объявляет — const FConcertReplication_ChangeStream_PutObject& PutObject = Change.Value;
135   Если (PutObject.Properties.ReplicatedProperties.IsEmpty())
137     Переходит к следующей итерации — continue;
140   Объявляет — const FSoftObjectPath& ObjectPath = Change.Key.Object;
141   Объявляет — const EAuthorityConflict Conflict = EnumerateAuthorityConflicts(SendingClient, ObjectPath, PutObject.Properties.ReplicatedProperties, GroundTruth);
142   Если (Conflict == EAuthorityConflict::Conflict)
144     Вызывает ChangeIt.RemoveCurrent()
148 Объявляет — const bool bIsRequestEmpty = Request.ObjectsToPut.IsEmpty();
149 Возвращает bIsRequestEmpty ? EBreakBehavior::Break : EBreakBehavior::Continue
```

<a id="sym-145746"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachRemovedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 13 · function

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachRemovedObject(const FConcertReplication_ChangeStream_Request & Request,const TArray<FConcertReplicationStream> & ExistingStreams,TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID &)> Callback)
```

AST · строки 13–44

```
19 Перебор — for (const FConcertReplicationStream& ExistingStream : ExistingStreams)
21   Объявляет — const FGuid& StreamId = ExistingStream.BaseDescription.Identifier;
22   Если (Request.StreamsToRemove.Contains(StreamId))
24     Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& RemovePair : ExistingStream.BaseDescription.ReplicationMap.ReplicatedObjects)
26       Объявляет — const FConcertObjectInStreamID RemovedObjectId { StreamId, RemovePair.Key };
27       Если (Callback(RemovedObjectId) == EBreakBehavior::Break)
29         Завершает вызов без значения
37 Перебор — for (const FConcertObjectInStreamID& ObjectToRemove : Request.ObjectsToRemove)
39   Если (Callback(ObjectToRemove) == EBreakBehavior::Break)
41     Завершает вызов без значения
```

<a id="sym-145747"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachAddedObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 46 · function

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachAddedObject(const FConcertReplication_ChangeStream_Request & Request,const TArray<FConcertReplicationStream> & ExistingStreams,TFunctionRef<EBreakBehavior (const FConcertObjectInStreamID &)> Callback)
```

AST · строки 46–74

```
52 Перебор — for (const TPair<FConcertObjectInStreamID, FConcertReplication_ChangeStream_PutObject>& PutObject : Request.ObjectsToPut)
54   Объявляет — const bool bIsNewObject = Algo::NoneOf(ExistingStreams, [&PutObject](const FConcertReplicationStream& Stream) { return Stream.BaseDescription.ReplicationMap.HasProperties(PutObject.Key.Object); });
58   Если (bIsNewObject && Callback(PutObject.Key) == EBreakBehavior::Break)
60     Завершает вызов без значения
64 Перебор — for (const FConcertReplicationStream& AddedStream : Request.StreamsToAdd)
66   Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& ObjectInfo : AddedStream.BaseDescription.ReplicationMap.ReplicatedObjects)
68     Если (Callback({ AddedStream.BaseDescription.Identifier, ObjectInfo.Key }) == EBreakBehavior::Break)
70       Завершает вызов без значения
```

<a id="sym-145748"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachAddedObject::__anon9ed172a60102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 55 · function

```
UE::ConcertSyncCore::Replication::ChangeStreamUtils::ForEachAddedObject::__anon9ed172a60102(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [&PutObject]
56 Возвращает Stream.BaseDescription.ReplicationMap.HasProperties(PutObject.Key.Object)
```

<a id="sym-145749"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ApplyValidatedRequest

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 76 · function

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::ApplyValidatedRequest(const FConcertReplication_ChangeStream_Request & Request,TArray<FConcertReplicationStream> & StreamsToModify)
```

AST · строки 76–140

```
78 Цикл — for (auto StreamIt = StreamsToModify.CreateIterator(); StreamIt; ++StreamIt)
80   Объявляет — FConcertBaseStreamInfo& BaseDescription = StreamIt->BaseDescription;
81   Объявляет — TMap<FSoftObjectPath, FConcertReplicatedObjectInfo>& ReplicationMap = BaseDescription.ReplicationMap.ReplicatedObjects;
82   Объявляет — FConcertStreamFrequencySettings& FrequencySettings = BaseDescription.FrequencySettings;
83   Объявляет — const FGuid& StreamId = BaseDescription.Identifier;
85   Перебор — for (const FConcertObjectInStreamID& ObjectToRemove : Request.ObjectsToRemove)
87     Если (ObjectToRemove.StreamId == StreamId)
89       Вызывает ReplicationMap.Remove(ObjectToRemove.Object)
90       Вызывает FrequencySettings.ObjectOverrides.Remove(ObjectToRemove.Object)
94   Если (const FConcertReplication_ChangeStream_Frequency* FrequencyChange = Request.FrequencyChanges.Find(StreamId))
96     Вызывает ApplyValidatedFrequencyChanges(*FrequencyChange, FrequencySettings)
99   Если (Request.StreamsToRemove.Contains(StreamId) // By contract, ObjectsToRemove will remove the stream if the stream ends up being empty || ReplicationMap.IsEmpty())
103     Вызывает StreamIt.RemoveCurrent()
106   Перебор — for (const TPair<FConcertObjectInStreamID, FConcertReplication_ChangeStream_PutObject>& PutObjectPair : Request.ObjectsToPut)
108     Если (PutObjectPair.Key.StreamId != StreamId)
110       Переходит к следующей итерации — continue;
113     Объявляет — const FSoftClassPath& PathToSet = PutObjectPair.Value.ClassPath;
114     Объявляет — const FConcertPropertySelection& SelectionToSet = PutObjectPair.Value.Properties;
115     Объявляет — FConcertReplicatedObjectInfo& ObjectInfo = ReplicationMap.FindOrAdd(PutObjectPair.Key.Object);
118     Если (!ObjectInfo.ClassPath.IsValid() || PathToSet.IsValid())
120       Записывает в ObjectInfo.ClassPath значение PutObjectPair.Value.ClassPath
123     Вызывает checkf(ObjectInfo.ClassPath.IsValid(), TEXT("Request did not validate ClassPath!"))
126     Если (ObjectInfo.PropertySelection.ReplicatedProperties.IsEmpty() || !SelectionToSet.ReplicatedProperties.IsEmpty())
128       Записывает в ObjectInfo.PropertySelection значение SelectionToSet
131     Вызывает checkf(!ObjectInfo.PropertySelection.ReplicatedProperties.IsEmpty(), TEXT("Request did not validate Properties!"))
135 Перебор — for (const FConcertReplicationStream& StreamDescription : Request.StreamsToAdd)
137   Вызывает ensureAlwaysMsgf(!StreamDescription.BaseDescription.ReplicationMap.IsEmpty(), TEXT("This should have been validated"))
138   Вызывает StreamsToModify.Add(StreamDescription)
```

<a id="sym-145750"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ApplyValidatedFrequencyChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 142 · function

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::ApplyValidatedFrequencyChanges(const FConcertReplication_ChangeStream_Frequency & Request,FConcertStreamFrequencySettings & SettingsToModify)
```

AST · строки 142–170

```
147 Если (EnumHasAnyFlags(Request.Flags, EConcertReplicationChangeFrequencyFlags::SetDefaults) && ensure(Request.NewDefaults.IsValid()))
150   Записывает в SettingsToModify.Defaults значение Request.NewDefaults
153 Если (!Request.OverridesToPut.IsEmpty())
155   Записывает в SettingsToModify.ObjectOverrides значение Request.OverridesToPut
158 Перебор — for (const FSoftObjectPath& ToRemove : Request.OverridesToRemove)
160   Вызывает SettingsToModify.ObjectOverrides.Remove(ToRemove)
163 Перебор — for (const TPair<FSoftObjectPath, FConcertObjectReplicationSettings>& ToAdd : Request.OverridesToAdd)
165   Если (ensure(ToAdd.Value.IsValid()))
167     Вызывает SettingsToModify.ObjectOverrides.Add(ToAdd.Key, ToAdd.Value)
```

<a id="sym-145751"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::MarkAsMissingStream

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 175 · function

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::MarkAsMissingStream(const FGuid & StreamId,const TMap<FSoftObjectPath,FConcertObjectReplicationSettings> & Added,FConcertReplication_ChangeStream_FrequencyResponse & Errors)
```

AST · строки 175–181

```
177 Перебор — for (const TPair<FSoftObjectPath, FConcertObjectReplicationSettings>& Pair : Added)
179   Вызывает Errors.OverrideFailures.Add({ StreamId, Pair.Key }, EConcertChangeObjectFrequencyErrorCode::NotRegistered)
```

<a id="sym-145752"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::HasOrIsAddingProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 183 · function

```
bool UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::HasOrIsAddingProperties(const FConcertReplication_ChangeStream_Request & Request,const FConcertBaseStreamInfo & Stream,const FSoftObjectPath & ObjectPath)
```

AST · строки 183–190

```
185 Объявляет — const FConcertObjectReplicationMap& ReplicationMap = Stream.ReplicationMap;
186 Возвращает ReplicationMap.HasProperties(ObjectPath) // It might be that ObjectsToPut is invalid. // We do not need to check that here because the underlying FConcertReplication_ChangeStream_Request will be checked separately and would fail then anyways. || Request.ObjectsToPut.Contains({ Stream.Identifier, ObjectPath })
```

<a id="sym-145753"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::ValidateAddedFrequencies

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 192 · function

```
bool UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::ValidateAddedFrequencies(const FConcertReplication_ChangeStream_Request & FullRequest,const TMap<FSoftObjectPath,FConcertObjectReplicationSettings> & Added,const FConcertBaseStreamInfo & Stream,FConcertReplication_ChangeStream_FrequencyResponse * OptionalErrors=nullptr)
```

AST · строки 192–213

```
198 Объявляет — bool bAnyError = false;
199 Перебор — for (const TPair<FSoftObjectPath, FConcertObjectReplicationSettings>& Pair : Added)
201   Если (!HasOrIsAddingProperties(FullRequest, Stream, Pair.Key))
203     Записывает в bAnyError значение true
204     Вызывает ADD_ERROR(OptionalErrors, OptionalErrors->OverrideFailures.Add({ Stream.Identifier, Pair.Key }, EConcertChangeObjectFrequencyErrorCode::NotRegistered))
206   Иначе
206     Если (!Pair.Value.IsValid())
208       Вызывает ADD_ERROR(OptionalErrors, OptionalErrors->OverrideFailures.Add({ Stream.Identifier, Pair.Key }, EConcertChangeObjectFrequencyErrorCode::InvalidReplicationRate))
212 Возвращает bAnyError
```

<a id="sym-145754"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ValidateFrequencyChanges

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 216 · function

```
bool UE::ConcertSyncCore::Replication::ChangeStreamUtils::ValidateFrequencyChanges(const FConcertReplication_ChangeStream_Request & Request,const TConstArrayView<FConcertReplicationStream> & Streams,FConcertReplication_ChangeStream_FrequencyResponse * OptionalErrors)
```

AST с фрагментами · строки 216–261

```
222 Объявляет — using namespace Private;
223 Объявляет — bool bAnyErrors = false;
225 Перебор — for (const TPair<FGuid, FConcertReplication_ChangeStream_Frequency>& SubRequestPair : Request.FrequencyChanges)
227   Объявляет — const FGuid& TargetStreamId = SubRequestPair.Key;
228   Объявляет — const FConcertReplication_ChangeStream_Frequency& SubRequest = SubRequestPair.Value;
230   Объявляет — const bool bIsModifyingDefaults = EnumHasAnyFlags(SubRequest.Flags, EConcertReplicationChangeFrequencyFlags::SetDefaults);
231   Объявляет — const FConcertReplicationStream* StreamDescription = Streams.FindByPredicate([&TargetStreamId](const FConcertReplicationStream& Description) { return Description.BaseDescription.Identifier == TargetStreamId; });
237   Если (!StreamDescription)
241     Записывает в bAnyErrors значение true
242     Вызывает ADD_ERROR(OptionalErrors && bIsModifyingDefaults, OptionalErrors->DefaultFailures.Add(TargetStreamId, EConcertChangeStreamFrequencyErrorCode::UnknownStream))
243     Вызывает ADD_ERROR(OptionalErrors, MarkAsMissingStream(TargetStreamId, SubRequest.OverridesToPut, *OptionalErrors))
244     Вызывает ADD_ERROR(OptionalErrors, MarkAsMissingStream(TargetStreamId, SubRequest.OverridesToAdd, *OptionalErrors))
249   Если (bIsModifyingDefaults && !SubRequest.NewDefaults.IsValid())
251     Записывает в bAnyErrors значение true
252     Вызывает ADD_ERROR(OptionalErrors && bIsModifyingDefaults, OptionalErrors->DefaultFailures.Add(TargetStreamId, EConcertChangeStreamFrequencyErrorCode::InvalidReplicationRate))
256   Обновляет bAnyErrors операцией |= с ValidateAddedFrequencies(Request, SubRequest.OverridesToPut, StreamDescription->BaseDescription, OptionalErrors)
257   Обновляет bAnyErrors операцией |= с ValidateAddedFrequencies(Request, SubRequest.OverridesToAdd, StreamDescription->BaseDescription, OptionalErrors)
260 Возвращает bAnyErrors
```

<a id="sym-145755"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::ValidateFrequencyChanges::__anon9ed172a60202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 232 · function

```
UE::ConcertSyncCore::Replication::ChangeStreamUtils::ValidateFrequencyChanges::__anon9ed172a60202(const FConcertReplicationStream& Description)
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [&TargetStreamId]
233 Возвращает Description.BaseDescription.Identifier == TargetStreamId
```

<a id="sym-145756"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::IterateInvalidEntries

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 264 · function

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::IterateInvalidEntries(const FConcertObjectReplicationMap & ReplicationMap,TFunctionRef<EBreakBehavior (const FSoftObjectPath &,const FConcertReplicatedObjectInfo &)> Callback)
```

AST · строки 264–276

```
269 Перебор — for (const TPair<const FSoftObjectPath&, const FConcertReplicatedObjectInfo&> Pair : ReplicationMap.ReplicatedObjects)
271   Если (!Pair.Value.IsValidForSendingToServer() && Callback(Pair.Key, Pair.Value) == EBreakBehavior::Break)
273     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-145757"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::BuildPutObjectList

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 280 · function

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::BuildPutObjectList(const FGuid & StreamId,const FConcertObjectReplicationMap & Base,const FConcertObjectReplicationMap & Desired,FConcertReplication_ChangeStream_Request & Request)
```

AST · строки 280–305

```
282 Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& BasePair : Base.ReplicatedObjects)
284   Объявляет — const FSoftObjectPath& ObjectPath = BasePair.Key;
285   Объявляет — const FConcertObjectInStreamID ObjectId { StreamId, ObjectPath };
286   Объявляет — const FConcertReplicatedObjectInfo* DesiredObjectInfo = Desired.ReplicatedObjects.Find(ObjectPath);
287   Если (DesiredObjectInfo)
289     Объявляет — const FConcertReplicatedObjectInfo& BaseObjectInfo = BasePair.Value;
290     Объявляет — const TOptional<FConcertReplication_ChangeStream_PutObject> PutObject = FConcertReplication_ChangeStream_PutObject::MakeFromChange(BaseObjectInfo, *DesiredObjectInfo);
292     Объявляет — const bool bDesiredHasChangedFromBase = BaseObjectInfo != *DesiredObjectInfo;
294     Объявляет — const bool bBaseAndDesiredStateAreValid = ensureMsgf(PutObject, TEXT("Function assumption violated; you did not pass in valid base or desired state."));
295     Если (bDesiredHasChangedFromBase && bBaseAndDesiredStateAreValid)
297       Вызывает Request.ObjectsToPut.Add(ObjectId, *PutObject)
300   Иначе
302     Вызывает Request.ObjectsToRemove.Add(ObjectId)
```

<a id="sym-145758"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::BuildRemoveObjectList

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 307 · function

```
void UE::ConcertSyncCore::Replication::ChangeStreamUtils::Private::BuildRemoveObjectList(const FGuid & StreamId,const FConcertObjectReplicationMap & Base,const FConcertObjectReplicationMap & Desired,FConcertReplication_ChangeStream_Request & Request)
```

AST · строки 307–327

```
309 Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& DesiredPair : Desired.ReplicatedObjects)
311   Объявляет — const FSoftObjectPath& ObjectPath = DesiredPair.Key;
312   Если (Base.ReplicatedObjects.Contains(ObjectPath))
315     Переходит к следующей итерации — continue;
319   Объявляет — const FConcertReplicatedObjectInfo& ObjectInfo = DesiredPair.Value;
320   Объявляет — const TOptional<FConcertReplication_ChangeStream_PutObject> PutObject = FConcertReplication_ChangeStream_PutObject::MakeFromInfo(ObjectInfo);
321   Объявляет — const bool bDesiredStateHasEnoughDataToForPut = ensureMsgf(PutObject, TEXT("Function assumption violated; you did not pass in valid base or desired state."));
322   Если (bDesiredStateHasEnoughDataToForPut)
324     Вызывает Request.ObjectsToPut.Add({ StreamId, ObjectPath}, *PutObject)
```

<a id="sym-145759"></a>

## UE::ConcertSyncCore::Replication::ChangeStreamUtils::BuildRequestFromDiff

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ChangeStreamSharedUtils.cpp, строка 330 · function

```
FConcertReplication_ChangeStream_Request UE::ConcertSyncCore::Replication::ChangeStreamUtils::BuildRequestFromDiff(const FGuid & StreamId,const FConcertObjectReplicationMap & Base,const FConcertObjectReplicationMap & Desired)
```

AST · строки 330–340

```
336 Объявляет — FConcertReplication_ChangeStream_Request Request;
337 Вызывает Private::BuildPutObjectList(StreamId, Base, Desired, Request)
338 Вызывает Private::BuildRemoveObjectList(StreamId, Base, Desired, Request)
339 Возвращает Request
```

<a id="sym-145760"></a>

## FConcertPropertyChain::CreateFromPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 13 · function

```
TOptional<FConcertPropertyChain> FConcertPropertyChain::CreateFromPath(const UStruct & Class,const TArray<FName> & NamePath)
```

AST · строки 13–28

```
15 Объявляет — TOptional<FConcertPropertyChain> Result;
17 Вызывает UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(Class, [&NamePath, &Result](FConcertPropertyChain&& Chain) mutable { // ... and performance could be improved by not expanding down the search tree by introducing ETreeBreakBehavior::SkipSubtree if (Chain == NamePath) { Result.Emplace(MoveTemp(Chain)); return EBreakBehavior::Break; } return EBreakBehavior::Continue; })
27 Возвращает Result
```

<a id="sym-145761"></a>

## FConcertPropertyChain::CreateFromPath::__anon12a5516e0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 18 · function

```
FConcertPropertyChain::CreateFromPath::__anon12a5516e0102(FConcertPropertyChain&& Chain)
```

Лямбда AST · строки 18–26

```
17 Захват лямбды — [&NamePath, &Result]
20 Если (Chain == NamePath)
22   Вызывает Result.Emplace(MoveTemp(Chain))
23   Возвращает EBreakBehavior::Break
25 Возвращает EBreakBehavior::Continue
```

<a id="sym-145762"></a>

## FConcertPropertyChain::FConcertPropertyChain

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 30 · function

```
FConcertPropertyChain::FConcertPropertyChain(const FArchiveSerializedPropertyChain * OptionalChain,const FProperty & LeafProperty)
```

AST · строки 30–69

```
32 Объявляет — using namespace UE::ConcertSyncCore::PropertyChain;
34 Если (!ensureMsgf(!IsInnerContainerProperty(LeafProperty), TEXT("Concert property chains never contain inner properties so you cannot construct one to point at it!")))
36   Завершает вызов без значения
39 Если (OptionalChain)
41   Вызывает PathToProperty.Reserve(OptionalChain->GetNumProperties() + 1)
42   Цикл — for (int32 i = 0; i < OptionalChain->GetNumProperties(); ++i)
44     Объявляет — const FProperty* CurrentProperty = OptionalChain->GetPropertyFromRoot(i);
46     Объявляет — const FProperty* ParentProperty = CurrentProperty->GetOwner<FProperty>();
47     Объявляет — const bool bIsKeyOfMap = ParentProperty && ParentProperty->IsA(FMapProperty::StaticClass()) && CastField<FMapProperty>(ParentProperty)->KeyProp == CurrentProperty;
48     Если (!ensureMsgf(!bIsKeyOfMap, TEXT("Key child properties never appear in a path because all of them are assumed to be replicated. See documentation of PathToProperty!")))
51       Завершает вызов без значения
55     Если (!IsInnerContainerProperty(*CurrentProperty))
57       Вызывает PathToProperty.Add(OptionalChain->GetPropertyFromRoot(i)->GetFName())
61 Иначе
61   Если (!ensureMsgf(LeafProperty.GetOwner<FProperty>() == nullptr, TEXT("Not a leaf property!")))
64     Завершает вызов без значения
67 Вызывает PathToProperty.Add(LeafProperty.GetFName())
68 Вызывает UE_CLOGF(!IsReplicatableProperty(LeafProperty), LogConcert, Warning, "Instantiated property chain with non replicatable property: %ls", *ToString())
```

<a id="sym-145763"></a>

## FConcertPropertyChain::IsChildOf

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 71 · function

```
bool FConcertPropertyChain::IsChildOf(const FConcertPropertyChain & ParentToCheck) const
```

AST · строки 71–87

```
73 Если (PathToProperty.Num() < ParentToCheck.PathToProperty.Num())
75   Возвращает false
78 Цикл — for (int32 i = 0; i < ParentToCheck.PathToProperty.Num(); ++i)
80   Если (PathToProperty[i] != ParentToCheck.PathToProperty[i])
82     Возвращает false
86 Возвращает true
```

<a id="sym-145764"></a>

## FConcertPropertyChain::IsDirectChildOf

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 89 · function

```
bool FConcertPropertyChain::IsDirectChildOf(const FConcertPropertyChain & ParentToCheck) const
```

AST · строки 89–102

```
91 Если (ParentToCheck.PathToProperty.Num() != PathToProperty.Num() - 1)
93   Возвращает false
96 Объявляет — bool bArePathsEqual = true;
97 Цикл — for (int32 i = 0; bArePathsEqual && i < ParentToCheck.PathToProperty.Num(); ++i)
99   Обновляет bArePathsEqual операцией &= с ParentToCheck.PathToProperty[i] == PathToProperty[i]
101 Возвращает bArePathsEqual
```

<a id="sym-145765"></a>

## FConcertPropertyChain::MatchesExactly

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 104 · function

```
bool FConcertPropertyChain::MatchesExactly(const FArchiveSerializedPropertyChain * OptionalChain,const FProperty & LeafProperty) const
```

AST · строки 104–166

```
106 Объявляет — using namespace UE::ConcertSyncCore::PropertyChain;
107 Если (PathToProperty.IsEmpty())
109   Возвращает false
112 Объявляет — const int32 OptionalChainLength = OptionalChain ? OptionalChain->GetNumProperties() : 0;
113 Объявляет — const bool bLeafPropertiesMatch = LeafProperty.GetFName() == PathToProperty[PathToProperty.Num() - 1];
115 Если (!bLeafPropertiesMatch)
117   Возвращает false
121 Если (OptionalChainLength == 0 && PathToProperty.Num() == 1)
123   Возвращает true
127 Если (!OptionalChain)
129   Возвращает false
143 Объявляет — bool bArePathsEqual = true;
145 Объявляет — int32 Index_PathToProperty = 0;
146 Объявляет — int32 Index_OptionalChain = 0;
148 Цикл — for (; bArePathsEqual && PathToProperty.IsValidIndex(Index_PathToProperty) && Index_OptionalChain < OptionalChain->GetNumProperties(); ++Index_OptionalChain)
150   Объявляет — const FProperty* OptionalChainProperty = OptionalChain->GetPropertyFromRoot(Index_OptionalChain);
151   Объявляет — const bool bIsInternalContainerProperty = IsInnerContainerProperty(*OptionalChainProperty);
152   Обновляет bArePathsEqual операцией &= с bIsInternalContainerProperty || OptionalChainProperty->GetFName() == PathToProperty[Index_PathToProperty]
155   Если (!bIsInternalContainerProperty)
157     Операция — ++Index_PathToProperty
162 Объявляет — const bool bVisitedEveryProperty = Index_OptionalChain == OptionalChain->GetNumProperties() // -1 to exclude leaf property (we checked it way at the beginning): OptionalChain does not contain the leaf property. && (Index_PathToProperty == PathToProperty.Num() - 1);
165 Возвращает bArePathsEqual && bVisitedEveryProperty
```

<a id="sym-145766"></a>

## FConcertPropertyChain::ResolveProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 168 · function

```
FProperty * FConcertPropertyChain::ResolveProperty(const UStruct & Class,bool bLogOnFail) const
```

Возвращает результат UE::ConcertSyncCore::PropertyChain::ResolveProperty с аргументами Class, *this, bLogOnFail. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–173

```
172 Возвращает UE::ConcertSyncCore::PropertyChain::ResolveProperty(Class, *this, bLogOnFail)
```

<a id="sym-145767"></a>

## FConcertPropertyChain::GetParent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 175 · function

```
FConcertPropertyChain FConcertPropertyChain::GetParent() const
```

AST · строки 175–185

```
177 Если (PathToProperty.Num() <= 1)
179   Возвращает {}
182 Объявляет — FConcertPropertyChain Result = *this;
183 Вызывает Result.PathToProperty.RemoveAt(Result.PathToProperty.Num() - 1)
184 Возвращает Result
```

<a id="sym-145768"></a>

## FConcertPropertyChain::GetRootParent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 187 · function

```
FConcertPropertyChain FConcertPropertyChain::GetRootParent() const
```

AST · строки 187–197

```
189 Если (PathToProperty.Num() <= 1)
191   Возвращает {}
194 Объявляет — FConcertPropertyChain Result = *this;
195 Записывает в Result.PathToProperty значение { PathToProperty[0] }
196 Возвращает Result
```

<a id="sym-145769"></a>

## FConcertPropertyChain::ToString

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 199 · function

```
FString FConcertPropertyChain::ToString(EToStringMethod Method) const
```

AST · строки 199–213

```
201 Выбор ветви — switch (Method)
203   Ветка EToStringMethod::Path
204     Возвращает FString::JoinBy(PathToProperty, TEXT("."), [](const FName& Name){ return Name.ToString(); })
205   Ветка EToStringMethod::LeafProperty
206     Возвращает PathToProperty.IsEmpty() ? FName(NAME_None).ToString() : PathToProperty[PathToProperty.Num() - 1].ToString()
209   Ветка default
210     Вызывает checkNoEntry()
211     Возвращает FName(NAME_None).ToString()
```

<a id="sym-145770"></a>

## FConcertPropertyChain::ToString::__anon12a5516e0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 204 · function

```
FConcertPropertyChain::ToString::__anon12a5516e0202(const FName& Name)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает Name.ToString()
```

<a id="sym-145771"></a>

## FConcertPropertySelection::DiscoverAndAddImplicitParentProperties

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 215 · function

```
void FConcertPropertySelection::DiscoverAndAddImplicitParentProperties()
```

AST · строки 215–226

```
218 Перебор — for (FConcertPropertyChain Current : TSet(ReplicatedProperties))
220   Цикл с условием — while (!Current.IsEmpty())
222     Вызывает ReplicatedProperties.Add(Current)
223     Записывает в Current значение Current.GetParent()
```

<a id="sym-145772"></a>

## FConcertPropertySelection::EnumeratePropertyOverlaps

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 228 · function

```
bool FConcertPropertySelection::EnumeratePropertyOverlaps(const TSet<FConcertPropertyChain> & First,const TSet<FConcertPropertyChain> & Second,TFunctionRef<EBreakBehavior (const FConcertPropertyChain &)> Callback)
```

AST · строки 228–244

```
234 Объявляет — const TSet<FConcertPropertyChain> Intersection = First.Intersect(Second);
235 Перебор — for (const FConcertPropertyChain& ThisChain : Intersection)
237   Если (Callback(ThisChain) == EBreakBehavior::Break)
239     Возвращает true
243 Возвращает !Intersection.IsEmpty()
```

<a id="sym-145773"></a>

## UE::ConcertSyncCore::ComputeHashForPropertyChainContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ConcertPropertySelection.cpp, строка 246 · function

```
uint32 UE::ConcertSyncCore::ComputeHashForPropertyChainContent(const TArray<FName> & PropertyChain)
```

Возвращает результат GetTypeHash с аргументами PropertyChain. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 246–249

```
248 Возвращает GetTypeHash(PropertyChain)
```

<a id="sym-145774"></a>

## GetTypeHash

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ObjectIds.cpp, строка 7 · function

```
uint32 GetTypeHash(const FConcertObjectInStreamID & StreamObject)
```

AST · строки 7–10

```
9 Возвращает HashCombineFast(GetTypeHash(StreamObject.Object), GetTypeHash(StreamObject.StreamId))
```

<a id="sym-145775"></a>

## GetTypeHash

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Data/ObjectIds.cpp, строка 12 · function

```
uint32 GetTypeHash(const FConcertReplicatedObjectId & StreamObject)
```

AST · строки 12–15

```
14 Возвращает HashCombineFast(GetTypeHash(StreamObject.SenderEndpointId), GetTypeHash(static_cast<FConcertObjectInStreamID>(StreamObject)))
```

<a id="sym-145776"></a>

## UE::ConcertSyncCore::FullObjectFormat::ApplySharedArchiveConfig

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Formats/FullObjectFormat.cpp, строка 15 · function

```
void UE::ConcertSyncCore::FullObjectFormat::ApplySharedArchiveConfig(FArchive & Archive,bool bIsLoading)
```

AST · строки 15–27

```
17 Записывает в Archive.ArIgnoreArchetypeRef значение true
18 Записывает в Archive.ArIgnoreClassRef значение true
19 Записывает в Archive.ArNoDelta значение true
20 Вызывает Archive.SetUseUnversionedPropertySerialization(false)
24 Вызывает Archive.SetIsSaving(!bIsLoading)
25 Вызывает Archive.SetIsLoading(bIsLoading)
26 Вызывает Archive.SetIsPersistent(false)
```

<a id="sym-145777"></a>

## UE::ConcertSyncCore::FullObjectFormat::FFullObjectFormatWriter::FFullObjectFormatWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Formats/FullObjectFormat.cpp, строка 34 · function

```
UE::ConcertSyncCore::FullObjectFormat::FFullObjectFormatWriter::FFullObjectFormatWriter(TArray<uint8> & Data,const FFullObjectFormat::FAllowPropertyFunc & IsPropertyAllowedFunc)
```

AST · строки 34–40

```
35 Инициализирует — : FObjectWriter(Data) , IsPropertyAllowedFunc(IsPropertyAllowedFunc)
38 Объявляет — constexpr bool bIsLoading = false;
39 Вызывает ApplySharedArchiveConfig(*this, bIsLoading)
```

<a id="sym-145778"></a>

## UE::ConcertSyncCore::FullObjectFormat::FFullObjectFormatWriter::ShouldSkipProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Formats/FullObjectFormat.cpp, строка 42 · function

```
bool UE::ConcertSyncCore::FullObjectFormat::FFullObjectFormatWriter::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 42–47

```
44 Объявляет — const bool bIsAllowed = IsPropertyAllowedFunc(GetSerializedPropertyChain(), *InProperty);
45 Объявляет — const bool bSkip = !bIsAllowed;
46 Возвращает bSkip
```

<a id="sym-145779"></a>

## UE::ConcertSyncCore::FullObjectFormat::FFulObjectFormatReader::FFulObjectFormatReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Formats/FullObjectFormat.cpp, строка 55 · function

```
UE::ConcertSyncCore::FullObjectFormat::FFulObjectFormatReader::FFulObjectFormatReader(TArray<uint8> & Data,const IObjectReplicationFormat::FOnPropertyVisitedFunc & OnPrePropertySerialized UE_LIFETIMEBOUND)
```

AST · строки 55–63

```
58 Инициализирует — : FObjectReader(Data) , OnPrePropertySerialized(OnPrePropertySerialized)
61 Объявляет — constexpr bool bIsLoading = true;
62 Вызывает ApplySharedArchiveConfig(*this, bIsLoading)
```

<a id="sym-145780"></a>

## UE::ConcertSyncCore::FullObjectFormat::FFulObjectFormatReader::PushSerializedProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Formats/FullObjectFormat.cpp, строка 65 · function

```
void UE::ConcertSyncCore::FullObjectFormat::FFulObjectFormatReader::PushSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST · строки 65–80

```
67 Вызывает FObjectReader::PushSerializedProperty(InProperty, bIsEditorOnlyProperty)
69 Если (const FArchiveSerializedPropertyChain* PropertyChain = GetSerializedPropertyChain())
71   Вызывает OnPrePropertySerialized(*PropertyChain, *InProperty)
73 Иначе
77   Объявляет — FArchiveSerializedPropertyChain Dummy;
78   Вызывает OnPrePropertySerialized(Dummy, *InProperty)
```

<a id="sym-145781"></a>

## UE::ConcertSyncCore::FFullObjectFormat::CreateReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Formats/FullObjectFormat.cpp, строка 84 · function

```
TOptional<FConcertSessionSerializedPayload> UE::ConcertSyncCore::FFullObjectFormat::CreateReplicationEvent(UObject & Object,FAllowPropertyFunc IsPropertyAllowedFunc)
```

AST · строки 84–96

```
86 Объявляет — FFullObjectReplicationData Data;
87 Объявляет — FullObjectFormat::FFullObjectFormatWriter Writer(Data.SerializedObjectData.Bytes, IsPropertyAllowedFunc);
88 Объявляет — constexpr bool bInLoadIfFindFails = false;
90 Объявляет — FObjectAndNameAsStringProxyArchive ObjectAndNameProxy(Writer, bInLoadIfFindFails);
91 Вызывает Object.Serialize(ObjectAndNameProxy)
93 Объявляет — FConcertSessionSerializedPayload Payload;
94 Вызывает Payload.SetTypedPayload(Data)
95 Возвращает Payload
```

<a id="sym-145782"></a>

## UE::ConcertSyncCore::FFullObjectFormat::CombineReplicationEvents

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Formats/FullObjectFormat.cpp, строка 98 · function

```
void UE::ConcertSyncCore::FFullObjectFormat::CombineReplicationEvents(FConcertSessionSerializedPayload & Base,const FConcertSessionSerializedPayload & Newer)
```

Выполняет присваивание Base из Newer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–103

```
102 Записывает в Base значение Newer
```

<a id="sym-145783"></a>

## UE::ConcertSyncCore::FFullObjectFormat::ApplyReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Formats/FullObjectFormat.cpp, строка 105 · function

```
void UE::ConcertSyncCore::FFullObjectFormat::ApplyReplicationEvent(UObject & Object,const FConcertSessionSerializedPayload & Payload,const FOnPropertyVisitedFunc & OnPrePropertySerialized)
```

AST · строки 105–115

```
108 Объявляет — FFullObjectReplicationData FullObjectFormat;
109 Вызывает Payload.GetTypedPayload(FullObjectFormat)
111 Объявляет — FullObjectFormat::FFulObjectFormatReader WriterArchive(FullObjectFormat.SerializedObjectData.Bytes, OnPrePropertySerialized);
112 Объявляет — constexpr bool bInLoadIfFindFails = false;
113 Объявляет — FObjectAndNameAsStringProxyArchive ObjectAndNameProxy(WriterArchive, bInLoadIfFindFails);
114 Вызывает Object.Serialize(ObjectAndNameProxy)
```

<a id="sym-145784"></a>

## FConcertReplication_ChangeStream_PutObject::MakeFromInfo

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ChangeStream.cpp, строка 7 · function

```
TOptional<FConcertReplication_ChangeStream_PutObject> FConcertReplication_ChangeStream_PutObject::MakeFromInfo(const FConcertReplicatedObjectInfo & New)
```

AST · строки 7–14

```
9 Если (!New.IsValidForSendingToServer())
11   Возвращает {}
13 Возвращает FConcertReplication_ChangeStream_PutObject{ New.PropertySelection, New.ClassPath }
```

<a id="sym-145785"></a>

## FConcertReplication_ChangeStream_PutObject::MakeFromChange

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ChangeStream.cpp, строка 16 · function

```
TOptional<FConcertReplication_ChangeStream_PutObject> FConcertReplication_ChangeStream_PutObject::MakeFromChange(const FConcertReplicatedObjectInfo & Base,const FConcertReplicatedObjectInfo & Desired)
```

AST · строки 16–25

```
18 Если (Base.IsValidForSendingToServer() && Desired.IsValidForSendingToServer())
20   Объявляет — const FConcertPropertySelection PropertySelection = Base.PropertySelection != Desired.PropertySelection ? Desired.PropertySelection : FConcertPropertySelection{};
21   Объявляет — const FSoftClassPath ClassPath = Base.ClassPath != Desired.ClassPath ? Desired.ClassPath : FSoftClassPath{};
22   Возвращает FConcertReplication_ChangeStream_PutObject{ PropertySelection, ClassPath }
24 Возвращает {}
```

<a id="sym-145786"></a>

## FConcertReplication_ChangeStream_PutObject::MakeObjectInfoIfValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ChangeStream.cpp, строка 27 · function

```
TOptional<FConcertReplicatedObjectInfo> FConcertReplication_ChangeStream_PutObject::MakeObjectInfoIfValid() const
```

AST · строки 27–34

```
29 Если (Properties.ReplicatedProperties.IsEmpty() || ClassPath.IsNull())
31   Возвращает {}
33 Возвращает FConcertReplicatedObjectInfo{ ClassPath, Properties }
```

<a id="sym-145787"></a>

## UE::ConcertSyncCore::Replication::LexJoinErrorCode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/Handshake.cpp, строка 9 · function

```
FString UE::ConcertSyncCore::Replication::LexJoinErrorCode(EJoinReplicationErrorCode ErrorCode)
```

AST · строки 9–27

```
11 Операция — static_assert(static_cast<int32>(EJoinReplicationErrorCode::Max) == 8, "Update JoinErrorCodeToText when you change entries");
13 Выбор ветви — switch (ErrorCode)
15   Ветка EJoinReplicationErrorCode::Success
15     Возвращает TEXT("Success")
16   Ветка EJoinReplicationErrorCode::NetworkError
16     Возвращает TEXT("NetworkError")
17   Ветка EJoinReplicationErrorCode::Cancelled
17     Возвращает TEXT("Cancelled")
18   Ветка EJoinReplicationErrorCode::AlreadyInProgress
18     Возвращает TEXT("AlreadyInProgress")
19   Ветка EJoinReplicationErrorCode::NotInAnyConcertSession
19     Возвращает TEXT("NotInAnyConcertSession")
20   Ветка EJoinReplicationErrorCode::InvalidClass
20     Возвращает TEXT("InvalidClass")
21   Ветка EJoinReplicationErrorCode::AlreadyInSession
21     Возвращает TEXT("AlreadyInSession")
22   Ветка EJoinReplicationErrorCode::DuplicateStreamId
22     Возвращает TEXT("DuplicateStreamId")
23   Ветка EJoinReplicationErrorCode::FailedToUnpackStream
23     Возвращает TEXT("FailedToUnpackStream")
24   Ветка default
25     Возвращает FString()
```

<a id="sym-145788"></a>

## UE::ConcertSyncCore::ReplicationActivity::Private::GetPayload

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ReplicationActivity.cpp, строка 16 · prototype

```
Event. UE::ConcertSyncCore::ReplicationActivity::Private::GetPayload(Payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-145789"></a>

## UE::ConcertSyncCore::ReplicationActivity::Private::IsReplicationPayloadEqual

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ReplicationActivity.cpp, строка 19 · function

```
bool UE::ConcertSyncCore::ReplicationActivity::Private::IsReplicationPayloadEqual(const FConcertSyncReplicationEvent & Left,const FConcertSyncReplicationEvent & Right)
```

AST · строки 19–26

```
21 Объявляет — TPayload LeftContent;
22 Объявляет — TPayload RightContent;
23 Объявляет — const bool bLeftSucceeded = Left.GetPayload(LeftContent);
24 Объявляет — const bool bRightSucceeded = Right.GetPayload(RightContent);
25 Возвращает bLeftSucceeded && bRightSucceeded && LeftContent == RightContent
```

<a id="sym-145790"></a>

## UE::ConcertSyncCore::ReplicationActivity::Private::FillSummary

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ReplicationActivity.cpp, строка 29 · function

```
requires std::is_constructible_v<TSummary,const TPayload &> void UE::ConcertSyncCore::ReplicationActivity::Private::FillSummary(const FConcertSyncReplicationEvent & InEvent,FConcertSyncReplicationActivitySummary & Summary)
```

AST · строки 29–36

```
31 Объявляет — TPayload EventPayload;
32 Вызывает InEvent.GetPayload(EventPayload)
34 Объявляет — const TSummary SummaryPayload(EventPayload);
35 Вызывает Summary.Payload.SetTypedPayload(SummaryPayload)
```

<a id="sym-145791"></a>

## UE::ConcertSyncCore::ReplicationActivity::Private::GetDisplayText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ReplicationActivity.cpp, строка 38 · function

```
FText UE::ConcertSyncCore::ReplicationActivity::Private::GetDisplayText(const FConcertSyncReplicationSummary_Mute & SummaryData)
```

AST · строки 38–58

```
40 Объявляет — const bool bHasMuted = !SummaryData.Request.ObjectsToMute.IsEmpty();
41 Объявляет — const bool bHasUnmuted = !SummaryData.Request.ObjectsToUnmute.IsEmpty();
42 Если (bHasMuted && bHasUnmuted)
44   Возвращает LOCTEXT("Title.Mute.PauseAndResume", "Pause & Resume")
47 Если (bHasMuted)
49   Возвращает LOCTEXT("Title.Mute.Pause", "Pause replication")
52 Если (bHasUnmuted)
54   Возвращает LOCTEXT("Title.Mute.Resume", "Resume replication")
57 Возвращает LOCTEXT("Title.Mute.Empty", "Pause / Resume (empty)")
```

<a id="sym-145792"></a>

## UE::ConcertSyncCore::ReplicationActivity::Private::GetSummaryData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ReplicationActivity.cpp, строка 61 · prototype

```
Summary. UE::ConcertSyncCore::ReplicationActivity::Private::GetSummaryData(Payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-145793"></a>

## UE::ConcertSyncCore::ReplicationActivity::Private::GetSummaryText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ReplicationActivity.cpp, строка 64 · function

```
FText UE::ConcertSyncCore::ReplicationActivity::Private::GetSummaryText(const FConcertSyncReplicationActivitySummary & Summary,FText NoSummaryText)
```

AST · строки 64–70

```
66 Объявляет — TSummary SummaryData;
67 Возвращает Summary.GetSummaryData(SummaryData) ? GetDisplayText(SummaryData) // Take advantage of overloading : NoSummaryText
```

<a id="sym-145794"></a>

## operator ==

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ReplicationActivity.cpp, строка 73 · function

```
bool operator ==(const FConcertSyncReplicationEvent & Left,const FConcertSyncReplicationEvent & Right)
```

AST · строки 73–89

```
75 Если (Left.ActivityType != Right.ActivityType)
77   Возвращает false
80 Объявляет — using namespace UE::ConcertSyncCore::ReplicationActivity::Private;
81 Операция — static_assert(static_cast<int32>(EConcertSyncReplicationActivityType::Count) == 3, "If you added an EConcertSyncReplicationActivityType entry, update this switch");
82 Выбор ветви — switch (Left.ActivityType)
84   Ветка EConcertSyncReplicationActivityType::None
84     Возвращает true
85   Ветка EConcertSyncReplicationActivityType::LeaveReplication
85     Возвращает IsReplicationPayloadEqual<FConcertSyncReplicationPayload_LeaveReplication>(Left, Right)
86   Ветка EConcertSyncReplicationActivityType::Mute
86     Возвращает IsReplicationPayloadEqual<FConcertSyncReplicationPayload_Mute>(Left, Right)
87   Ветка default
87     Вызывает checkNoEntry()
87     Возвращает false
```

<a id="sym-145795"></a>

## FConcertSyncReplicationActivitySummary::CreateSummaryForEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ReplicationActivity.cpp, строка 91 · function

```
FConcertSyncReplicationActivitySummary FConcertSyncReplicationActivitySummary::CreateSummaryForEvent(const FConcertSyncReplicationEvent & InEvent)
```

AST · строки 91–111

```
93 Объявляет — FConcertSyncReplicationActivitySummary Summary;
94 Записывает в Summary.ActivityType значение InEvent.ActivityType
96 Объявляет — using namespace UE::ConcertSyncCore::ReplicationActivity::Private;
97 Операция — static_assert(static_cast<uint8>(EConcertSyncReplicationActivityType::Count) == 3, "If you changed the enum entries, update this switch");
98 Выбор ветви — switch (Summary.ActivityType)
100   Ветка EConcertSyncReplicationActivityType::LeaveReplication
101     Вызывает FillSummary<FConcertSyncReplicationPayload_LeaveReplication, FConcertSyncReplicationSummary_LeaveReplication>(InEvent, Summary)
102     Выходит из ближайшего цикла или switch — break;
103   Ветка EConcertSyncReplicationActivityType::Mute
104     Вызывает FillSummary<FConcertSyncReplicationPayload_Mute, FConcertSyncReplicationSummary_Mute>(InEvent, Summary)
105     Выходит из ближайшего цикла или switch — break;
106   Ветка EConcertSyncReplicationActivityType::None
106     Операция — [[fallthrough]];
107   Ветка default
107     Вызывает checkNoEntry()
107     Выходит из ближайшего цикла или switch — break;
110 Возвращает Summary
```

<a id="sym-145796"></a>

## FConcertSyncReplicationActivitySummary::ToDisplayTitle

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Messages/ReplicationActivity.cpp, строка 113 · function

```
FText FConcertSyncReplicationActivitySummary::ToDisplayTitle() const
```

AST · строки 113–128

```
115 Объявляет — using namespace UE::ConcertSyncCore::ReplicationActivity::Private;
116 Операция — static_assert(static_cast<uint8>(EConcertSyncReplicationActivityType::Count) == 3, "If you changed the enum entries, update this switch");
117 Выбор ветви — switch (ActivityType)
119   Ветка EConcertSyncReplicationActivityType::LeaveReplication
119     Возвращает LOCTEXT("Title.LeftReplication", "Left Replication")
120   Ветка EConcertSyncReplicationActivityType::Mute
121     Возвращает GetSummaryText<FConcertSyncReplicationSummary_Mute>( *this, LOCTEXT("Title.Mute.FailedToGetData", "Pause / Resume") )
125   Ветка EConcertSyncReplicationActivityType::None
125     Операция — [[fallthrough]];
126   Ветка default
126     Вызывает checkNoEntry()
126     Возвращает FText::GetEmpty()
```

<a id="sym-145797"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::Clear

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 12 · function

```
void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::Clear()
```

AST · строки 12–16

```
14 Вызывает ObjectMetaData.Reset()
15 Вызывает FObjectPathHierarchy::Clear()
```

<a id="sym-145798"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::IsObjectReferencedDirectly

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 18 · function

```
bool UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::IsObjectReferencedDirectly(const FSoftObjectPath & ObjectPath,TConstArrayView<FGuid> IgnoredClients) const
```

AST · строки 18–26

```
20 Объявляет — const FObjectMetaData* MetaData = ObjectMetaData.Find(ObjectPath);
21 Возвращает MetaData && Algo::AnyOf(MetaData->ReferencingStreams, [&IgnoredClients](const FStreamReferencer& Referencer) { const bool bIsIgnored = IgnoredClients.Contains(Referencer.ClientId); return !bIsIgnored; })
```

<a id="sym-145799"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::IsObjectReferencedDirectly::__anon81a5212e0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 22 · function

```
UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::IsObjectReferencedDirectly::__anon81a5212e0102(const FStreamReferencer& Referencer)
```

Лямбда AST · строки 22–25

```
21 Захват лямбды — [&IgnoredClients]
23 Объявляет — const bool bIsIgnored = IgnoredClients.Contains(Referencer.ClientId);
24 Возвращает !bIsIgnored
```

<a id="sym-145800"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnJoin

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 28 · function

```
void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnJoin(const FGuid & ClientId,const FConcertReplication_Join_Request & Request)
```

AST · строки 28–38

```
30 Перебор — for (const FConcertReplicationStream& Stream : Request.Streams)
32   Объявляет — const FGuid& StreamId = Stream.BaseDescription.Identifier;
33   Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& ObjectInfo : Stream.BaseDescription.ReplicationMap.ReplicatedObjects)
35     Вызывает AddObjectInternal({ { StreamId, ObjectInfo.Key }, ClientId })
```

<a id="sym-145801"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnPostClientLeft

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 40 · function

```
void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnPostClientLeft(const FGuid & ClientId,TConstArrayView<FConcertReplicationStream> Streams)
```

AST · строки 40–50

```
42 Перебор — for (const FConcertReplicationStream& Stream : Streams)
44   Объявляет — const FGuid& StreamId = Stream.BaseDescription.Identifier;
45   Перебор — for (const TPair<FSoftObjectPath, FConcertReplicatedObjectInfo>& ObjectInfo : Stream.BaseDescription.ReplicationMap.ReplicatedObjects)
47     Вызывает RemoveObjectInternal({ { StreamId, ObjectInfo.Key }, ClientId })
```

<a id="sym-145802"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnChangeStreams

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 52 · function

```
void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::OnChangeStreams(const FGuid & ClientId,TConstArrayView<FConcertObjectInStreamID> AddedObjects,TConstArrayView<FConcertObjectInStreamID> RemovedObjects)
```

AST · строки 52–63

```
54 Перебор — for (const FConcertObjectInStreamID& RemovedObject : RemovedObjects)
56   Вызывает RemoveObjectInternal({ { RemovedObject }, ClientId })
59 Перебор — for (const FConcertObjectInStreamID& AddeddObject : AddedObjects)
61   Вызывает AddObjectInternal({ { AddeddObject }, ClientId })
```

<a id="sym-145803"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::AddObjectInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 65 · function

```
void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::AddObjectInternal(const FConcertReplicatedObjectId & ObjectInfo)
```

AST · строки 65–71

```
67 Вызывает AddObject(ObjectInfo.Object)
69 Вызывает ObjectMetaData.FindOrAdd(ObjectInfo.Object) .ReferencingStreams.AddUnique({ ObjectInfo.SenderEndpointId, ObjectInfo.StreamId })
```

<a id="sym-145804"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveObjectInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 73 · function

```
void UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveObjectInternal(const FConcertReplicatedObjectId & Object)
```

AST · строки 73–79

```
75 Если (RemoveMetaData(Object))
77   Вызывает RemoveObject(Object.Object)
```

<a id="sym-145805"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveMetaData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 81 · function

```
bool UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveMetaData(const FConcertReplicatedObjectId & Object)
```

AST · строки 81–106

```
83 Объявляет — FObjectMetaData* MetaData = ObjectMetaData.Find(Object.Object);
85 Если (!ensure(MetaData))
87   Возвращает false
90 Объявляет — const int32 Index = MetaData->ReferencingStreams.IndexOfByPredicate([&Object](const FStreamReferencer& Referencer) { return Referencer.ClientId == Object.SenderEndpointId && Referencer.StreamId == Object.StreamId; });
94 Объявляет — const bool bIsValidIndex = MetaData->ReferencingStreams.IsValidIndex(Index);
95 Если (bIsValidIndex && MetaData->ReferencingStreams.Num() == 1)
97   Вызывает ObjectMetaData.Remove(Object.Object)
98   Возвращает true
101 Если (bIsValidIndex)
103   Вызывает MetaData->ReferencingStreams.RemoveAtSwap(Index)
105 Возвращает false
```

<a id="sym-145806"></a>

## UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveMetaData::__anon81a5212e0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/ReplicatedObjectHierarchyCache.cpp, строка 91 · function

```
UE::ConcertSyncCore::FReplicatedObjectHierarchyCache::RemoveMetaData::__anon81a5212e0202(const FStreamReferencer& Referencer)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&Object]
92 Возвращает Referencer.ClientId == Object.SenderEndpointId && Referencer.StreamId == Object.StreamId
```

<a id="sym-145807"></a>

## UE::ConcertSyncCore::Replication::Private::HandleLeaveReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 17 · function

```
bool UE::ConcertSyncCore::Replication::Private::HandleLeaveReplicationEvent(const FConcertSyncReplicationEvent & ReplicationEvent,TArray<FConcertBaseStreamInfo> & OutPredictedStream,TArray<FConcertObjectInStreamID> & OutPredictedAuthority)
```

AST · строки 17–32

```
23 Объявляет — FConcertSyncReplicationPayload_LeaveReplication LeaveReplication;
24 Если (!ReplicationEvent.GetPayload(LeaveReplication))
26   Возвращает false
29 Вызывает Algo::Transform(LeaveReplication.Streams, OutPredictedStream, [](const FConcertReplicationStream& Stream){ return Stream.BaseDescription; })
30 Записывает в OutPredictedAuthority значение MoveTemp(LeaveReplication.OwnedObjects)
31 Возвращает true
```

<a id="sym-145808"></a>

## UE::ConcertSyncCore::Replication::Private::HandleLeaveReplicationEvent::__anon566cfb110102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 29 · function

```
UE::ConcertSyncCore::Replication::Private::HandleLeaveReplicationEvent::__anon566cfb110102(const FConcertReplicationStream& Stream)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает Stream.BaseDescription
```

<a id="sym-145809"></a>

## UE::ConcertSyncCore::Replication::Private::AnalyzeActivity

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 34 · function

```
bool UE::ConcertSyncCore::Replication::Private::AnalyzeActivity(const FConcertSyncActivity & Activity,TFunctionRef<bool (const FGuid & EndpointId)> IsTargetEndpointFunc,FExtractReplicationEventFunc ExtractReplicationEventFunc,TArray<FConcertBaseStreamInfo> & OutPredictedStream,TArray<FConcertObjectInStreamID> & OutPredictedAuthority)
```

AST · строки 34–57

```
42 Если (Activity.EventType != EConcertSyncActivityEventType::Replication || !IsTargetEndpointFunc(Activity.EndpointId) || Activity.bIgnored)
46   Возвращает false
49 Объявляет — bool bSuccess = false;
50 Объявляет — const uint64 EventId = Activity.EventId;
51 Вызывает ExtractReplicationEventFunc(EventId, [&OutPredictedStream, &OutPredictedAuthority, &bSuccess](const FConcertSyncReplicationEvent& Event) { bSuccess = Event.ActivityType == EConcertSyncReplicationActivityType::LeaveReplication && HandleLeaveReplicationEvent(Event, OutPredictedStream, OutPredictedAuthority); })
56 Возвращает bSuccess
```

<a id="sym-145810"></a>

## UE::ConcertSyncCore::Replication::Private::AnalyzeActivity::__anon566cfb110202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 52 · function

```
UE::ConcertSyncCore::Replication::Private::AnalyzeActivity::__anon566cfb110202(const FConcertSyncReplicationEvent& Event)
```

Лямбда AST · строки 52–55

```
51 Захват лямбды — [&OutPredictedStream, &OutPredictedAuthority, &bSuccess]
53 Записывает в bSuccess значение Event.ActivityType == EConcertSyncReplicationActivityType::LeaveReplication && HandleLeaveReplicationEvent(Event, OutPredictedStream, OutPredictedAuthority)
```

<a id="sym-145811"></a>

## UE::ConcertSyncCore::Replication::Private::BacktrackActivityHistoryGeneric

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 61 · function

```
requires std::is_invocable_r_v<const FConcertSyncActivity &,TExtractLambda,int32> TOptional<int64> UE::ConcertSyncCore::Replication::Private::BacktrackActivityHistoryGeneric(TConstArrayView<TActivityType> Activities,TFunctionRef<bool (const FGuid & EndpointId)> IsTargetEndpointFunc,FExtractReplicationEventFunc GetReplicationEventFunc,TArray<FConcertBaseStreamInfo> & OutStreams,TArray<FConcertObjectInStreamID> & OutAuthority,TExtractLambda && ExtractLambda)
```

AST · строки 61–80

```
71 Цикл — for (int32 i = Activities.Num() - 1; i >= 0; --i)
73   Объявляет — const FConcertSyncActivity& Activity = ExtractLambda(i);
74   Если (AnalyzeActivity(Activity, IsTargetEndpointFunc, GetReplicationEventFunc, OutStreams, OutAuthority))
76     Возвращает Activity.ActivityId
79 Возвращает {}
```

<a id="sym-145812"></a>

## UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 83 · function

```
TOptional<int64> UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent(TConstArrayView<FConcertSyncActivity> Activities,TFunctionRef<bool (const FGuid & EndpointId)> IsTargetEndpointFunc,FExtractReplicationEventFunc GetReplicationEventFunc,TArray<FConcertBaseStreamInfo> & OutStreams,TArray<FConcertObjectInStreamID> & OutAuthority)
```

AST · строки 83–94

```
91 Возвращает Private::BacktrackActivityHistoryGeneric(Activities, IsTargetEndpointFunc, GetReplicationEventFunc, OutStreams, OutAuthority, [&Activities](int32 i){ return Activities[i]; } )
```

<a id="sym-145813"></a>

## UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent::__anon566cfb110302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 92 · function

```
UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent::__anon566cfb110302(int32 i)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [&Activities]
92 Возвращает Activities[i]
```

<a id="sym-145814"></a>

## UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 96 · function

```
TOptional<int64> UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent(TConstArrayView<FConcertSessionActivity> Activities,TFunctionRef<bool (const FGuid & EndpointId)> IsTargetEndpointFunc,FExtractReplicationEventFunc GetReplicationEventFunc,TArray<FConcertBaseStreamInfo> & OutStreams,TArray<FConcertObjectInStreamID> & OutAuthority)
```

AST · строки 96–107

```
104 Возвращает Private::BacktrackActivityHistoryGeneric(Activities, IsTargetEndpointFunc, GetReplicationEventFunc, OutStreams, OutAuthority, [&Activities](int32 i){ return Activities[i].Activity; } )
```

<a id="sym-145815"></a>

## UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent::__anon566cfb110402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 105 · function

```
UE::ConcertSyncCore::Replication::BacktrackActivityHistoryForActivityThatSetsContent::__anon566cfb110402(int32 i)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [&Activities]
105 Возвращает Activities[i].Activity
```

<a id="sym-145816"></a>

## UE::ConcertSyncCore::Replication::AreLogicallySameClients

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Misc/StreamAndAuthorityPredictionUtils.cpp, строка 109 · function

```
bool UE::ConcertSyncCore::Replication::AreLogicallySameClients(const FConcertClientInfo & First,const FConcertClientInfo & Second)
```

AST · строки 109–112

```
111 Возвращает First.DisplayName == Second.DisplayName && First.DeviceName == Second.DeviceName
```

<a id="sym-145817"></a>

## UE::ConcertSyncCore::Replication::MuteUtils::Private::ProcessObjectsToMute

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/MuteUtils.cpp, строка 11 · function

```
void UE::ConcertSyncCore::Replication::MuteUtils::Private::ProcessObjectsToMute(FConcertReplication_ChangeMuteState_Request & InOutBase,const FConcertReplication_ChangeMuteState_Request & InRequestToMerge,const IMuteStateGroundTruth & InGroundTruth)
```

AST · строки 11–46

```
17 Перебор — for (const TPair<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& MuteRequest : InRequestToMerge.ObjectsToMute)
19   Объявляет — const FSoftObjectPath& ObjectPath = MuteRequest.Key;
20   Если (!InGroundTruth.IsObjectKnown(ObjectPath))
22     Переходит к следующей итерации — continue;
25   Объявляет — const FConcertReplication_ObjectMuteSetting& MuteSetting = MuteRequest.Value;
26   Объявляет — const EMuteState MuteState = InGroundTruth.GetMuteState(ObjectPath);
28   Если (const FConcertReplication_ObjectMuteSetting* BaseSetting = InOutBase.ObjectsToMute.Find(ObjectPath) ; MuteState == EMuteState::ExplicitlyMuted && BaseSetting && *BaseSetting == MuteSetting)
31     Переходит к следующей итерации — continue;
35   Вызывает InOutBase.ObjectsToUnmute.Remove(ObjectPath)
38   Объявляет — const TOptional<FConcertReplication_ObjectMuteSetting> CurrentState = InGroundTruth.GetExplicitSetting(ObjectPath);
39   Объявляет — const bool bIsImplicit = !CurrentState;
40   Объявляет — const bool bChangesExplicitState = CurrentState && *CurrentState != MuteSetting;
41   Если (bIsImplicit || bChangesExplicitState)
43     Вызывает InOutBase.ObjectsToMute.Add(ObjectPath, MuteSetting)
```

<a id="sym-145818"></a>

## UE::ConcertSyncCore::Replication::MuteUtils::Private::ProcessObjectsToUnmute

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/MuteUtils.cpp, строка 48 · function

```
void UE::ConcertSyncCore::Replication::MuteUtils::Private::ProcessObjectsToUnmute(FConcertReplication_ChangeMuteState_Request & InOutBase,const FConcertReplication_ChangeMuteState_Request & InRequestToMerge,const IMuteStateGroundTruth & InGroundTruth)
```

AST · строки 48–89

```
54 Перебор — for (const TPair<FSoftObjectPath, FConcertReplication_ObjectMuteSetting>& MuteRequest : InRequestToMerge.ObjectsToUnmute)
56   Объявляет — const FSoftObjectPath& ObjectPath = MuteRequest.Key;
57   Если (!InGroundTruth.IsObjectKnown(ObjectPath))
59     Переходит к следующей итерации — continue;
62   Объявляет — const FConcertReplication_ObjectMuteSetting& MuteSetting = MuteRequest.Value;
63   Объявляет — const EMuteState MuteState = InGroundTruth.GetMuteState(ObjectPath);
65   Если (const FConcertReplication_ObjectMuteSetting* BaseSetting = InOutBase.ObjectsToUnmute.Find(ObjectPath) ; MuteState == EMuteState::ExplicitlyUnmuted && BaseSetting && *BaseSetting == MuteSetting)
68     Переходит к следующей итерации — continue;
72   Вызывает InOutBase.ObjectsToMute.Remove(ObjectPath)
75   Если (MuteState == EMuteState::None)
77     Переходит к следующей итерации — continue;
81   Объявляет — const TOptional<FConcertReplication_ObjectMuteSetting> CurrentState = InGroundTruth.GetExplicitSetting(ObjectPath);
82   Объявляет — const bool bIsImplicit = !CurrentState;
83   Объявляет — const bool bChangesExplicitState = CurrentState && *CurrentState != MuteSetting;
84   Если (bIsImplicit || bChangesExplicitState)
86     Вызывает InOutBase.ObjectsToUnmute.Add(ObjectPath, MuteSetting)
```

<a id="sym-145819"></a>

## UE::ConcertSyncCore::Replication::MuteUtils::CombineMuteRequests

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/MuteUtils.cpp, строка 92 · function

```
void UE::ConcertSyncCore::Replication::MuteUtils::CombineMuteRequests(FConcertReplication_ChangeMuteState_Request & InOutBase,const FConcertReplication_ChangeMuteState_Request & InRequestToMerge,const IMuteStateGroundTruth & InGroundTruth)
```

AST · строки 92–100

```
98 Вызывает Private::ProcessObjectsToMute(InOutBase, InRequestToMerge, InGroundTruth)
99 Вызывает Private::ProcessObjectsToUnmute(InOutBase, InRequestToMerge, InGroundTruth)
```

<a id="sym-145820"></a>

## UE::ConcertSyncCore::FReplicationActionDispatcher::FReplicationActionDispatcher

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/Actions/ReplicationActionDispatcher.cpp, строка 10 · function

```
UE::ConcertSyncCore::FReplicationActionDispatcher::FReplicationActionDispatcher(const TArray<FConcertReplicationActionEntry> & InActions,bool bDebugActions)
```

AST · строки 10–14

```
11 Инициализирует — : Actions(InActions) , bDebugActions(bDebugActions) , ActionsToTrigger(false, InActions.Num())
14 Пустое тело функции.
```

<a id="sym-145821"></a>

## UE::ConcertSyncCore::FReplicationActionDispatcher::OnReplicateProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/Actions/ReplicationActionDispatcher.cpp, строка 16 · function

```
void UE::ConcertSyncCore::FReplicationActionDispatcher::OnReplicateProperty(const FProperty & InProperty)
```

AST · строки 16–43

```
18 Цикл — for (int32 Index = 0; Index < Actions.Num(); ++Index)
20   Объявляет — const FConcertReplicationActionEntry& Entry = Actions[Index];
21   Объявляет — const FConcertReplicationAction* Action = Actions[Index].Action.GetPtr<FConcertReplicationAction>();
22   Если (!Action || ActionsToTrigger[Index])
24     Переходит к следующей итерации — continue;
27   Объявляет — const TArray<TFieldPath<FProperty>>& Properties = Entry.Properties;
28   Объявляет — const int32 PropertyIndex = Properties.IndexOfByPredicate([&InProperty](const TFieldPath<FProperty>& FieldPath) { const FProperty* ResolvedProperty = FieldPath.Get(); return ResolvedProperty == &InProperty; });
33   Объявляет — const bool bContainsProperty = Properties.IsValidIndex(PropertyIndex);
34   Если (bContainsProperty)
36     Записывает в ActionsToTrigger[Index] значение true
37     Вызывает UE_CLOGF(bDebugActions, LogConcert, Log, "Property %ls executes action %ls", *Properties[PropertyIndex].ToString(), *Entry.Action.GetScriptStruct()->GetName() )
```

<a id="sym-145822"></a>

## UE::ConcertSyncCore::FReplicationActionDispatcher::OnReplicateProperty::__anon0f1a24770102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/Actions/ReplicationActionDispatcher.cpp, строка 29 · function

```
UE::ConcertSyncCore::FReplicationActionDispatcher::OnReplicateProperty::__anon0f1a24770102(const TFieldPath<FProperty>& FieldPath)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [&InProperty]
30 Объявляет — const FProperty* ResolvedProperty = FieldPath.Get();
31 Возвращает ResolvedProperty == &InProperty
```

<a id="sym-145823"></a>

## UE::ConcertSyncCore::FReplicationActionDispatcher::ExecuteActions

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/Actions/ReplicationActionDispatcher.cpp, строка 45 · function

```
void UE::ConcertSyncCore::FReplicationActionDispatcher::ExecuteActions(const FReplicationActionArgs & InArgs)
```

AST · строки 45–57

```
47 Вызывает check(Actions.Num() == ActionsToTrigger.Num())
49 Цикл — for (int32 Index = 0; Index < Actions.Num(); ++Index)
51   Объявляет — const FConcertReplicationAction* Action = Actions[Index].Action.GetPtr<FConcertReplicationAction>();
52   Если (ActionsToTrigger[Index] && Action)
54     Вызывает Action->Apply(InArgs)
```

<a id="sym-145824"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::FObjectReplicationCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationCache.cpp, строка 11 · function

```
UE::ConcertSyncCore::FObjectReplicationCache::FObjectReplicationCache(IObjectReplicationFormat & ReplicationFormat)
```

AST · строки 11–13

```
12 Инициализирует — : ReplicationFormat(ReplicationFormat)
13 Пустое тело функции.
```

<a id="sym-145825"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::StoreUntilConsumed

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationCache.cpp, строка 15 · function

```
FCacheStoreStats UE::ConcertSyncCore::FObjectReplicationCache::StoreUntilConsumed(const FGuid & SendingEndpointId,const FGuid & OriginStreamId,const FSequenceId SequenceId,const FConcertReplication_ObjectReplicationEvent & ObjectReplicationEvent)
```

AST · строки 15–93

```
17 Объявляет — FCacheStoreStats Stats;
19 Объявляет — const FConcertReplicatedObjectId ObjectId{ { OriginStreamId, ObjectReplicationEvent.ReplicatedObject }, SendingEndpointId };
20 Объявляет — FObjectCache* ObjectCacheBeforeAddition = Cache.Find(ObjectId);
21 Если (ObjectCacheBeforeAddition)
23   Записывает в Stats.NumCacheUpdates значение CombineCachedDataWithNewData(ObjectId, SequenceId, ObjectReplicationEvent, *ObjectCacheBeforeAddition)
26 Объявляет — FObjectCache* ObjectCacheAfterAddition = ObjectCacheBeforeAddition ? ObjectCacheBeforeAddition : nullptr;
27 Объявляет — TSharedPtr<FConcertReplication_ObjectReplicationEvent> LazilyCopiedEventPtr;
28 Перебор — for (const TSharedRef<IReplicationCacheUser>& CacheUser : CacheUsers)
30   Если (ObjectCacheBeforeAddition // They've already had OnDataCached called if they're contained && ObjectCacheBeforeAddition->DataInUse.Contains(CacheUser))
34     Переходит к следующей итерации — continue;
37   Если (CacheUser->WantsToAcceptObject(ObjectId))
39     Операция — ++Stats.NumInsertions
42     Если (!LazilyCopiedEventPtr.IsValid())
44       Записывает в LazilyCopiedEventPtr значение MakeShared<FConcertReplication_ObjectReplicationEvent>(ObjectReplicationEvent)
48     Объявляет — TWeakPtr<IReplicationCacheUser> WeakUserPtr = CacheUser;
49     Объявляет — TWeakPtr<FObjectReplicationCache> WeakThisPtr = AsWeak();
50     Объявляет — TSharedRef<FConcertReplication_ObjectReplicationEvent> GuardPtr = MakeShareable(LazilyCopiedEventPtr.Get(), [OriginStreamId, LazilyCopiedEventPtr, WeakUserPtr, WeakThisPtr](auto*) { // Replication cache user can survive the destruction of the cache because it is created externally const TSharedPtr<FObjectReplicationCache> This = WeakThisPtr.Pin(); if (!This) { return; } // ObjectCache may not be found because cache user was unregistered and then destroyed: UnregisterDataCacheUser removes cache users. const FConcertObjectInStreamID ObjectId{ OriginStreamId, LazilyCopiedEventPtr->ReplicatedObject }; FObjectCache* ObjectCache = This->Cache.Find(ObjectId); if (!ObjectCache) { return; } ObjectCache->DataInUse.Remove(WeakUserPtr); if (ObjectCache->DataInUse.IsEmpty()) { This->Cache.Remove(ObjectId); } // LazyCopiedEventPtr will decrement counter and possibly be destroyed now });
76     Объявляет — const TWeakPtr<FConcertReplication_ObjectReplicationEvent> WeakGuardPtr = GuardPtr;
77     Вызывает CacheUser->OnDataCached(ObjectId, SequenceId, MoveTemp(GuardPtr))
79     Если (!LIKELY(WeakGuardPtr.IsValid()))
81       Переходит к следующей итерации — continue;
84     Если (!ObjectCacheAfterAddition)
86       Записывает в ObjectCacheAfterAddition значение &Cache.Add(ObjectId)
88     Вызывает ObjectCacheAfterAddition->DataInUse.Add(WeakUserPtr, WeakGuardPtr)
92 Возвращает Stats
```

<a id="sym-145826"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::StoreUntilConsumed::__anona1929d1d0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationCache.cpp, строка 51 · function

```
UE::ConcertSyncCore::FObjectReplicationCache::StoreUntilConsumed::__anona1929d1d0102(auto*)
```

Лямбда AST · строки 51–74

```
50 Захват лямбды — [OriginStreamId, LazilyCopiedEventPtr, WeakUserPtr, WeakThisPtr]
53 Объявляет — const TSharedPtr<FObjectReplicationCache> This = WeakThisPtr.Pin();
54 Если (!This)
56   Завершает вызов без значения
60 Объявляет — const FConcertObjectInStreamID ObjectId{ OriginStreamId, LazilyCopiedEventPtr->ReplicatedObject };
61 Объявляет — FObjectCache* ObjectCache = This->Cache.Find(ObjectId);
62 Если (!ObjectCache)
64   Завершает вызов без значения
67 Вызывает ObjectCache->DataInUse.Remove(WeakUserPtr)
68 Если (ObjectCache->DataInUse.IsEmpty())
70   Вызывает This->Cache.Remove(ObjectId)
```

<a id="sym-145827"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::RegisterDataCacheUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationCache.cpp, строка 95 · function

```
void UE::ConcertSyncCore::FObjectReplicationCache::RegisterDataCacheUser(TSharedRef<IReplicationCacheUser> User)
```

AST · строки 95–101

```
97 Если (!CacheUsers.Contains(User))
99   Вызывает CacheUsers.Emplace(MoveTemp(User))
```

<a id="sym-145828"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::UnregisterDataCacheUser

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationCache.cpp, строка 103 · function

```
void UE::ConcertSyncCore::FObjectReplicationCache::UnregisterDataCacheUser(const TSharedRef<IReplicationCacheUser> & User)
```

AST · строки 103–116

```
105 Вызывает CacheUsers.RemoveSingle(User)
107 Цикл — for (auto It = Cache.CreateIterator(); It; ++It)
109   Объявляет — FObjectCache& ObjectCache = It->Value;
110   Вызывает ObjectCache.DataInUse.Remove(User)
111   Если (ObjectCache.DataInUse.IsEmpty())
113     Вызывает It.RemoveCurrent()
```

<a id="sym-145829"></a>

## UE::ConcertSyncCore::FObjectReplicationCache::CombineCachedDataWithNewData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationCache.cpp, строка 118 · function

```
uint32 UE::ConcertSyncCore::FObjectReplicationCache::CombineCachedDataWithNewData(const FConcertReplicatedObjectId & ObjectId,FSequenceId NewSequenceId,const FConcertReplication_ObjectReplicationEvent & NewData,const FObjectCache & ObjectCacheBeforeAddition) const
```

AST · строки 118–155

```
125 Объявляет — uint32 NumUpdates = 0;
128 Объявляет — TSet<FConcertReplication_ObjectReplicationEvent*> CombineOnceDetection;
129 Перебор — for (const TPair<TWeakPtr<IReplicationCacheUser>, TWeakPtr<FConcertReplication_ObjectReplicationEvent>>& InUseDataPair : ObjectCacheBeforeAddition.DataInUse)
131   Объявляет — const TWeakPtr<IReplicationCacheUser> CacheUser = InUseDataPair.Key;
132   Объявляет — const TWeakPtr<FConcertReplication_ObjectReplicationEvent>& EventData = InUseDataPair.Value;
135   Объявляет — const TSharedPtr<IReplicationCacheUser> CacheUserPin = CacheUser.Pin();
136   Объявляет — const TSharedPtr<FConcertReplication_ObjectReplicationEvent> EventDataPin = EventData.Pin();
137   Если (!EventDataPin || !CacheUserPin)
139     Переходит к следующей итерации — continue;
143   Если (!CombineOnceDetection.Contains(EventDataPin.Get()))
145     Вызывает CombineOnceDetection.Add(EventDataPin.Get())
146     Вызывает ReplicationFormat.CombineReplicationEvents(EventDataPin->SerializedPayload, NewData.SerializedPayload)
149   Вызывает CacheUserPin->OnCachedDataUpdated(ObjectId, NewSequenceId)
151   Операция — ++NumUpdates
154 Возвращает NumUpdates
```

<a id="sym-145830"></a>

## UE::ConcertSyncCore::FObjectReplicationProcessor::FObjectReplicationProcessor

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationProcessor.cpp, строка 10 · function

```
UE::ConcertSyncCore::FObjectReplicationProcessor::FObjectReplicationProcessor(IReplicationDataSource & DataSource)
```

AST · строки 10–14

```
13 Инициализирует — : DataSource(DataSource)
14 Пустое тело функции.
```

<a id="sym-145831"></a>

## UE::ConcertSyncCore::FObjectReplicationProcessor::ProcessObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationProcessor.cpp, строка 16 · function

```
void UE::ConcertSyncCore::FObjectReplicationProcessor::ProcessObjects(const FProcessObjectsParams & Params)
```

AST · строки 16–23

```
19 Вызывает DataSource.ConsumePendingObjects([this](const FPendingObjectReplicationInfo& ObjectInfo, IReplicationDataItem& Item) { ProcessObject(FObjectProcessArgs(ObjectInfo, Item)); })
```

<a id="sym-145832"></a>

## UE::ConcertSyncCore::FObjectReplicationProcessor::ProcessObjects::__anon25125e890102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationProcessor.cpp, строка 20 · function

```
UE::ConcertSyncCore::FObjectReplicationProcessor::ProcessObjects::__anon25125e890102(const FPendingObjectReplicationInfo& ObjectInfo, IReplicationDataItem& Item)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [this]
21 Вызывает ProcessObject(FObjectProcessArgs(ObjectInfo, Item))
```

<a id="sym-145833"></a>

## UE::ConcertSyncCore::Private::TraceDroppedObjectEventIf

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationReceiver.cpp, строка 17 · function

```
void UE::ConcertSyncCore::Private::TraceDroppedObjectEventIf(bool bSendTrace,const FConcertReplication_ObjectReplicationEvent & ObjectEvent)
```

AST · строки 17–25

```
19 Ветка препроцессора — #if UE_CONCERT_TRACE_ENABLED
20   Если (bSendTrace)
22     Вызывает CONCERT_TRACE_REPLICATION_OBJECT_SINK(Dropped, ObjectEvent.ReplicatedObject, ObjectEvent.ReplicationSequenceId)
```

<a id="sym-145834"></a>

## UE::ConcertSyncCore::FObjectReplicationReceiver::FObjectReplicationReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationReceiver.cpp, строка 30 · function

```
UE::ConcertSyncCore::FObjectReplicationReceiver::FObjectReplicationReceiver(IConcertSession & Session,FObjectReplicationCache & ReplicationCache)
```

AST · строки 30–35

```
31 Инициализирует — : Session(Session) , ReplicationCache(ReplicationCache)
34 Вызывает Session.RegisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(this, &FObjectReplicationReceiver::HandleBatchReplicationEvent)
```

<a id="sym-145835"></a>

## UE::ConcertSyncCore::FObjectReplicationReceiver::~FObjectReplicationReceiver

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationReceiver.cpp, строка 37 · function

```
UE::ConcertSyncCore::FObjectReplicationReceiver::~FObjectReplicationReceiver()
```

AST · строки 37–40

```
39 Вызывает Session.UnregisterCustomEventHandler<FConcertReplication_BatchReplicationEvent>(this)
```

<a id="sym-145836"></a>

## UE::ConcertSyncCore::FObjectReplicationReceiver::HandleBatchReplicationEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationReceiver.cpp, строка 42 · function

```
void UE::ConcertSyncCore::FObjectReplicationReceiver::HandleBatchReplicationEvent(const FConcertSessionContext & SessionContext,const FConcertReplication_BatchReplicationEvent & Event)
```

AST · строки 42–89

```
45 Объявляет — uint32 NumObjects = 0;
46 Объявляет — uint32 NumRejectedObjectChanges = 0;
47 Объявляет — uint32 NumCacheInsertions = 0;
48 Объявляет — uint32 NumCacheUpdates = 0;
49 Объявляет — uint32 NumOfAcceptedObjectChanges = 0;
51 Перебор — for (const FConcertReplication_StreamReplicationEvent& StreamEvent : Event.Streams)
53   Объявляет — const int32 ObjectsInStream = StreamEvent.ReplicatedObjects.Num();
54   Обновляет NumObjects операцией += с ObjectsInStream
56   Перебор — for (const FConcertReplication_ObjectReplicationEvent& ObjectEvent : StreamEvent.ReplicatedObjects)
58     Вызывает CONCERT_TRACE_REPLICATION_OBJECT_TRANSMISSION_RECEIVE(ObjectEvent.ReplicatedObject, ObjectEvent.ReplicationSequenceId)
59     Если (ShouldAcceptObject(SessionContext, StreamEvent, ObjectEvent))
61       Вызывает CONCERT_TRACE_REPLICATION_OBJECT_SCOPE(EnqueueReceivedObject, ObjectEvent.ReplicatedObject, ObjectEvent.ReplicationSequenceId)
62       Объявляет — const FCacheStoreStats CacheStoreStats = ReplicationCache.StoreUntilConsumed(SessionContext.SourceEndpointId, StreamEvent.StreamId, ObjectEvent.ReplicationSequenceId, ObjectEvent);
63       Обновляет NumCacheInsertions операцией += с CacheStoreStats.NumInsertions
64       Обновляет NumCacheUpdates операцией += с CacheStoreStats.NumCacheUpdates
65       Обновляет NumOfAcceptedObjectChanges операцией += с CacheStoreStats.NumInsertions == 0 ? 0 : 1
67       Вызывает Private::TraceDroppedObjectEventIf(CacheStoreStats.NoChangesMade(), ObjectEvent)
69     Иначе
71       Вызывает CONCERT_TRACE_REPLICATION_OBJECT_SINK(Rejected, ObjectEvent.ReplicatedObject, ObjectEvent.ReplicationSequenceId)
72       Операция — ++NumRejectedObjectChanges
77 Если (CVarLogReceivedObjects.GetValueOnGameThread())
79   Вызывает UE_LOGF(LogConcert, Log, "Received %u streams with %u object changes from endpoint %ls. Cached %u object changes with a total of new %u cache insertions and %u cache updates.", Event.Streams.Num(), NumObjects, *SessionContext.SourceEndpointId.ToString(), NumOfAcceptedObjectChanges, NumCacheInsertions, NumCacheUpdates )
87   Вызывает UE_CLOGF(NumRejectedObjectChanges > 0, LogConcert, Warning, "Rejected %d object changes.", NumRejectedObjectChanges)
```

<a id="sym-145837"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::FObjectReplicationSender

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationSender.cpp, строка 18 · function

```
UE::ConcertSyncCore::FObjectReplicationSender::FObjectReplicationSender(const FGuid & TargetEndpointId,IConcertSession & Session,IReplicationDataSource & DataSource)
```

AST · строки 18–26

```
23 Инициализирует — : FObjectReplicationProcessor(DataSource) , TargetEndpointId(TargetEndpointId) , Session(Session)
26 Пустое тело функции.
```

<a id="sym-145838"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::ProcessObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationSender.cpp, строка 28 · function

```
void UE::ConcertSyncCore::FObjectReplicationSender::ProcessObjects(const FProcessObjectsParams & Params)
```

AST · строки 28–52

```
30 Вызывает FObjectReplicationProcessor::ProcessObjects(Params)
32 Если (!EventToSend.Streams.IsEmpty())
34   Объявляет — const int32 NumObjects = Algo::TransformAccumulate(EventToSend.Streams, [](const FConcertReplication_StreamReplicationEvent& Event){ return Event.ReplicatedObjects.Num(); }, 0);
35   Вызывает UE_CLOGF(CVarLogSentObjects.GetValueOnGameThread(), LogConcert, Log, "Sending %d streams with %d objects to %ls", EventToSend.Streams.Num(), NumObjects, *TargetEndpointId.ToString() )
41   Вызывает TraceStartSendingMarkedObjects()
42   Вызывает Session.SendCustomEvent(EventToSend, TargetEndpointId, // Replication is always unreliable - if it fails to deliver we'll send updated data soon again // TODO: In regular intervals send CRC values to detect that a change is missing EConcertMessageFlags::None )
47   Вызывает EventToSend.Streams.Empty( // It's not unreasonable to expect the next pass to have a similar number of objects so keep it around to avoid re-allocating all the time EventToSend.Streams.Num() )
```

<a id="sym-145839"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::ProcessObjects::__anonde1d84ca0102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationSender.cpp, строка 34 · function

```
UE::ConcertSyncCore::FObjectReplicationSender::ProcessObjects::__anonde1d84ca0102(const FConcertReplication_StreamReplicationEvent& Event)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Возвращает Event.ReplicatedObjects.Num()
```

<a id="sym-145840"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::ProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationSender.cpp, строка 54 · function

```
void UE::ConcertSyncCore::FObjectReplicationSender::ProcessObject(const FObjectProcessArgs & Args)
```

AST · строки 54–75

```
57 Вызывает MarkObjectForTrace(Args.ObjectInfo.ObjectId, Args.ObjectInfo.SequenceId)
58 Вызывает CONCERT_TRACE_REPLICATION_OBJECT_SCOPE(CollectObjectDataForSend, Args.ObjectInfo.ObjectId.Object, Args.ObjectInfo.SequenceId)
60 Объявляет — const FSoftObjectPath& ReplicatedObject = Args.ObjectInfo.ObjectId.Object;
61 Объявляет — auto CaptureData = [this, &Args, &ReplicatedObject]<typename TPayloadRefType>(TPayloadRefType&& Payload) { const int32 PreexistingIndex = EventToSend.Streams.IndexOfByPredicate([&Args](const FConcertReplication_StreamReplicationEvent& StreamData){ return StreamData.StreamId == Args.ObjectInfo.ObjectId.StreamId; }); FConcertReplication_StreamReplicationEvent& StreamData = EventToSend.Streams.IsValidIndex(PreexistingIndex) ? EventToSend.Streams[PreexistingIndex] : EventToSend.Streams[EventToSend.Streams.Emplace(Args.ObjectInfo.ObjectId.StreamId)]; StreamData.ReplicatedObjects.Add({ ReplicatedObject, static_cast<int32>(Args.ObjectInfo.SequenceId), // This is silly... Blueprints do not support uint32 so we need to pretend it's an int32. // Take advantage of move semantics if it is possible - this depends on how our data source internally obtains its payloads Forward<TPayloadRefType>(Payload) }); };
74 Вызывает Args.Item.ExtractReplicationDataForObject(CaptureData, CaptureData)
```

<a id="sym-145841"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::ProcessObject::__anonde1d84ca0202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationSender.cpp, строка 63 · function

```
UE::ConcertSyncCore::FObjectReplicationSender::ProcessObject::__anonde1d84ca0202(const FConcertReplication_StreamReplicationEvent& StreamData)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [&Args]
63 Возвращает StreamData.StreamId == Args.ObjectInfo.ObjectId.StreamId
```

<a id="sym-145842"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::MarkObjectForTrace

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationSender.cpp, строка 77 · function

```
void UE::ConcertSyncCore::FObjectReplicationSender::MarkObjectForTrace(const FConcertReplicatedObjectId & Object,FSequenceId Id)
```

AST · строки 77–85

```
79 Ветка препроцессора — #if UE_CONCERT_TRACE_ENABLED
80   Если (ConcertTrace::IsTracingReplication())
82     Вызывает ObjectsToTraceThisFrame.Add(Object, Id)
```

<a id="sym-145843"></a>

## UE::ConcertSyncCore::FObjectReplicationSender::TraceStartSendingMarkedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ObjectReplicationSender.cpp, строка 87 · function

```
void UE::ConcertSyncCore::FObjectReplicationSender::TraceStartSendingMarkedObjects()
```

AST · строки 87–99

```
89 Ветка препроцессора — #if UE_CONCERT_TRACE_ENABLED
90   Если (ConcertTrace::IsTracingReplication())
92     Перебор — for (const TPair<FConcertReplicatedObjectId, FSequenceId>& SendingNow : ObjectsToTraceThisFrame)
94       Вызывает CONCERT_TRACE_REPLICATION_OBJECT_TRANSMISSION_START(TargetEndpointId, SendingNow.Key.Object, SendingNow.Value)
96     Вызывает ObjectsToTraceThisFrame.Reset()
```

<a id="sym-145844"></a>

## UE::ConcertSyncCore::FFrequencyTracker::TrackAndCheckObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/Proxy/FrequencyTracker.cpp, строка 9 · function

```
ECanProcessObject UE::ConcertSyncCore::FFrequencyTracker::TrackAndCheckObject(const FConcertObjectInStreamID & ObjectPath,const FConcertObjectReplicationSettings & ReplicationSettings,const FPlatformSecondsTimestamp NowAsPlatformSeconds)
```

AST · строки 9–18

```
16 Объявляет — const FPlatformSecondsTimestamp& LastTimeProcessed = ObjectsToLastProcessed.FindOrAdd(ObjectPath);
17 Возвращает ReplicationSettings.CanProcessObject(LastTimeProcessed, NowAsPlatformSeconds)
```

<a id="sym-145845"></a>

## UE::ConcertSyncCore::FFrequencyTracker::OnProcessObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/Proxy/FrequencyTracker.cpp, строка 20 · function

```
void UE::ConcertSyncCore::FFrequencyTracker::OnProcessObject(const FConcertObjectInStreamID & Object,const FPlatformSecondsTimestamp NowAsPlatformSeconds)
```

AST · строки 20–23

```
22 Записывает в ObjectsToLastProcessed.FindOrAdd(Object) значение NowAsPlatformSeconds
```

<a id="sym-145846"></a>

## UE::ConcertSyncCore::FFrequencyTracker::CleanseOutdatedObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/Proxy/FrequencyTracker.cpp, строка 25 · function

```
void UE::ConcertSyncCore::FFrequencyTracker::CleanseOutdatedObjects(const FPlatformSecondsTimestamp CutoffTime)
```

AST · строки 25–34

```
27 Цикл — for (auto It = ObjectsToLastProcessed.CreateIterator(); It; ++It)
29   Если (It->Value <= CutoffTime)
31     Вызывает It.RemoveCurrent()
```

<a id="sym-145847"></a>

## UE::ConcertSyncCore::FFrequencyTracker_CleanByTick::Tick

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/Proxy/FrequencyTracker.cpp, строка 36 · function

```
void UE::ConcertSyncCore::FFrequencyTracker_CleanByTick::Tick(float DeltaTime,const FPlatformSecondsTimestamp NowAsPlatformSeconds)
```

AST · строки 36–44

```
38 Обновляет SecondsSinceLastCleanse операцией += с DeltaTime
39 Если (SecondsSinceLastCleanse >= CleanUpIntervalSeconds)
41   Записывает в SecondsSinceLastCleanse значение 0.f
42   Вызывает CleanseOutdatedObjects(NowAsPlatformSeconds - CleanUpIntervalSeconds)
```

<a id="sym-145848"></a>

## UE::ConcertSyncCore::DataQueuer::FDataQueuerItem::FDataQueuerItem

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ReplicationDataQueuer.cpp, строка 21 · function

```
UE::ConcertSyncCore::DataQueuer::FDataQueuerItem::FDataQueuerItem(const TSharedPtr<const FConcertReplication_ObjectReplicationEvent> & DataToApply,const TFunctionRef<void ()> & RemoveItemFunc)
```

AST · строки 21–27

```
25 Инициализирует — : DataToApply(DataToApply) , RemoveItemFunc(RemoveItemFunc)
27 Пустое тело функции.
```

<a id="sym-145849"></a>

## UE::ConcertSyncCore::DataQueuer::FDataQueuerItem::ExtractReplicationDataForObject

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ReplicationDataQueuer.cpp, строка 29 · function

```
void UE::ConcertSyncCore::DataQueuer::FDataQueuerItem::ExtractReplicationDataForObject(TFunctionRef<void (const FConcertSessionSerializedPayload & Payload)> ProcessCopyable,TFunctionRef<void (FConcertSessionSerializedPayload && Payload)> ProcessMoveable)
```

AST · строки 29–43

```
34 Если (!ensure(!bAlreadyExtracted))
36   Завершает вызов без значения
38 Записывает в bAlreadyExtracted значение true
40 Вызывает RemoveItemFunc()
42 Вызывает ProcessCopyable(DataToApply->SerializedPayload)
```

<a id="sym-145850"></a>

## UE::ConcertSyncCore::FReplicationDataQueuer::ConsumePendingObjects

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ReplicationDataQueuer.cpp, строка 46 · function

```
void UE::ConcertSyncCore::FReplicationDataQueuer::ConsumePendingObjects(TFunctionRef<void (const FPendingObjectReplicationInfo & Info,IReplicationDataItem & Item)> InProcess)
```

AST · строки 46–57

```
50 Цикл — for (auto It = PendingEvents.CreateIterator(); It; ++It)
52   Объявляет — const FPendingObjectReplicationInfo Info{ It->Key, It->Value.SequenceId };
53   Объявляет — const auto RemoveItem = [&It]{ It.RemoveCurrent(); };
54   Объявляет — DataQueuer::FDataQueuerItem Item(It->Value.DataToApply, RemoveItem);
55   Вызывает InProcess(Info, Item)
```

<a id="sym-145851"></a>

## UE::ConcertSyncCore::FReplicationDataQueuer::ConsumePendingObjects::__anon220e02830102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ReplicationDataQueuer.cpp, строка 53 · function

```
UE::ConcertSyncCore::FReplicationDataQueuer::ConsumePendingObjects::__anon220e02830102
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [&It]
53 Вызывает It.RemoveCurrent()
```

<a id="sym-145852"></a>

## UE::ConcertSyncCore::FReplicationDataQueuer::OnDataCached

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ReplicationDataQueuer.cpp, строка 59 · function

```
void UE::ConcertSyncCore::FReplicationDataQueuer::OnDataCached(const FConcertReplicatedObjectId & Object,FSequenceId SequenceId,TSharedRef<const FConcertReplication_ObjectReplicationEvent> Data)
```

Передаёт управление PendingEvents.Add с аргументами Object, FPendingObjectData{ Data, SequenceId }. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает PendingEvents.Add(Object, FPendingObjectData{ Data, SequenceId })
```

<a id="sym-145853"></a>

## UE::ConcertSyncCore::FReplicationDataQueuer::OnCachedDataUpdated

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ReplicationDataQueuer.cpp, строка 64 · function

```
void UE::ConcertSyncCore::FReplicationDataQueuer::OnCachedDataUpdated(const FConcertReplicatedObjectId & Object,FSequenceId SequenceId)
```

AST · строки 64–75

```
66 Объявляет — FPendingObjectData* ObjectData = PendingEvents.Find(Object);
67 Если (ensureMsgf(ObjectData, TEXT("OnCachedDataUpdated called for %s even though we have no cached data. Investigate in correct API call!"), *Object.ToString()))
71   Вызывает CONCERT_TRACE_REPLICATION_OBJECT_SINK(Merged, Object.Object, ObjectData->SequenceId)
73   Записывает в ObjectData->SequenceId значение SequenceId
```

<a id="sym-145854"></a>

## UE::ConcertSyncCore::FReplicationDataQueuer::BindToCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/Processing/ReplicationDataQueuer.cpp, строка 77 · function

```
void UE::ConcertSyncCore::FReplicationDataQueuer::BindToCache(FObjectReplicationCache & InReplicationCache)
```

AST · строки 77–81

```
79 Записывает в ReplicationCache значение &InReplicationCache
80 Вызывает ReplicationCache->RegisterDataCacheUser(AsShared())
```

<a id="sym-145855"></a>

## UE::ConcertSyncCore::PropertyChain::Private::VisitPropertyRecursive

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 14 · prototype

```
EBreakBehavior UE::ConcertSyncCore::PropertyChain::Private::VisitPropertyRecursive(FArchiveSerializedPropertyChain & Chain,FProperty & Property,TFunctionRef<EBreakBehavior (const FArchiveSerializedPropertyChain &,FProperty &)> ProcessProperty)
```

[Разбор связанной реализации](symbols-0146.md#sym-145857)

<a id="sym-145856"></a>

## UE::ConcertSyncCore::PropertyChain::Private::VisitStructPropertyRecursive

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 16 · function

```
EBreakBehavior UE::ConcertSyncCore::PropertyChain::Private::VisitStructPropertyRecursive(FArchiveSerializedPropertyChain & Chain,FStructProperty & StructProperty,TFunctionRef<EBreakBehavior (const FArchiveSerializedPropertyChain &,FProperty &)> ProcessProperty)
```

AST с фрагментами · строки 16–38

```
23 Объявляет — FProperty& PropertyToPush = IsInnerContainerProperty(StructProperty) ? *StructProperty.GetOwner<FProperty>() : StructProperty;
26 Вызывает Chain.PushProperty(&PropertyToPush, PropertyToPush.IsEditorOnlyProperty())
27 Операция — ON_SCOPE_EXIT { Chain.PopProperty(&PropertyToPush, PropertyToPush.IsEditorOnlyProperty()); }
29 Цикл — for (TFieldIterator<FProperty> FieldIt(StructProperty.Struct); FieldIt; ++FieldIt)
31   Если (VisitPropertyRecursive(Chain, **FieldIt, ProcessProperty) == EBreakBehavior::Break)
33     Возвращает EBreakBehavior::Break
37 Возвращает EBreakBehavior::Continue
```

<a id="sym-145857"></a>

## UE::ConcertSyncCore::PropertyChain::Private::VisitPropertyRecursive

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 40 · function

```
EBreakBehavior UE::ConcertSyncCore::PropertyChain::Private::VisitPropertyRecursive(FArchiveSerializedPropertyChain & Chain,FProperty & Property,TFunctionRef<EBreakBehavior (const FArchiveSerializedPropertyChain &,FProperty &)> ProcessProperty)
```

AST · строки 40–112

```
46 Если (!IsReplicatableProperty(Property))
48   Возвращает EBreakBehavior::Continue
51 Если (ProcessProperty(Chain, Property) == EBreakBehavior::Break)
53   Возвращает EBreakBehavior::Break
56 Если (FStructProperty* StructProperty = CastField<FStructProperty>(&Property))
77   Возвращает VisitStructPropertyRecursive(Chain, *StructProperty, ProcessProperty)
80 Объявляет — auto HandleContainer = [&Chain, &ProcessProperty](FProperty& Inner) { // Inner properties are never listed in the path. So we only need to continue if there are more struct sub-properties. FStructProperty* InnerStructProperty = CastField<FStructProperty>(&Inner); if (!InnerStructProperty) { return EBreakBehavior::Continue; } return InnerStructProperty && IsReplicatableProperty(Inner) ? VisitStructPropertyRecursive(Chain, *InnerStructProperty, ProcessProperty) : EBreakBehavior::Continue; };
94 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(&Property))
96   Возвращает HandleContainer(*ArrayProperty->Inner)
99 Если (const FSetProperty* SetProperty = CastField<FSetProperty>(&Property))
101   Возвращает HandleContainer(*SetProperty->ElementProp)
104 Если (const FMapProperty* MapProperty = CastField<FMapProperty>(&Property))
106   Возвращает IsReplicatableProperty(*MapProperty->KeyProp) ? HandleContainer(*MapProperty->ValueProp) : EBreakBehavior::Continue
111 Возвращает EBreakBehavior::Continue
```

<a id="sym-145858"></a>

## UE::ConcertSyncCore::PropertyChain::Private::VisitPropertyRecursive::__anonde0741a50102

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 81 · function

```
UE::ConcertSyncCore::PropertyChain::Private::VisitPropertyRecursive::__anonde0741a50102(FProperty& Inner)
```

Лямбда AST · строки 81–92

```
80 Захват лямбды — [&Chain, &ProcessProperty]
83 Объявляет — FStructProperty* InnerStructProperty = CastField<FStructProperty>(&Inner);
84 Если (!InnerStructProperty)
86   Возвращает EBreakBehavior::Continue
89 Возвращает InnerStructProperty && IsReplicatableProperty(Inner) ? VisitStructPropertyRecursive(Chain, *InnerStructProperty, ProcessProperty) : EBreakBehavior::Continue
```

<a id="sym-145859"></a>

## UE::ConcertSyncCore::PropertyChain::ResolveProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 115 · function

```
FProperty * UE::ConcertSyncCore::PropertyChain::ResolveProperty(const UStruct & Class,const FConcertPropertyChain & ChainToResolve,bool bLogOnFail)
```

AST · строки 115–133

```
117 Вызывает SCOPED_CONCERT_TRACE(ResolveProperty)
119 Объявляет — FProperty* Result = nullptr;
120 Вызывает ForEachReplicatableProperty( Class, [&ChainToResolve, &Result](const FArchiveSerializedPropertyChain& Chain, FProperty& LeafProperty) mutable { if (ChainToResolve.MatchesExactly(&Chain, LeafProperty)) { Result = &LeafProperty; return EBreakBehavior::Break; } return EBreakBehavior::Continue; })
131 Вызывает UE_CLOGF(bLogOnFail && Result == nullptr, LogConcert, Warning, "Property chain \"%ls\" resolved to no property!", *ChainToResolve.ToString())
132 Возвращает Result
```

<a id="sym-145860"></a>

## UE::ConcertSyncCore::PropertyChain::ResolveProperty::__anonde0741a50202

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 123 · function

```
UE::ConcertSyncCore::PropertyChain::ResolveProperty::__anonde0741a50202(const FArchiveSerializedPropertyChain& Chain, FProperty& LeafProperty)
```

Лямбда AST · строки 123–130

```
122 Захват лямбды — [&ChainToResolve, &Result]
124 Если (ChainToResolve.MatchesExactly(&Chain, LeafProperty))
126   Записывает в Result значение &LeafProperty
127   Возвращает EBreakBehavior::Break
129 Возвращает EBreakBehavior::Continue
```

<a id="sym-145861"></a>

## UE::ConcertSyncCore::PropertyChain::ForEachReplicatableProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 135 · function

```
void UE::ConcertSyncCore::PropertyChain::ForEachReplicatableProperty(const UStruct & Class,TFunctionRef<EBreakBehavior (const FArchiveSerializedPropertyChain & Chain,FProperty & LeafProperty)> ProcessProperty)
```

AST · строки 135–147

```
139 Объявляет — FArchiveSerializedPropertyChain Chain;
140 Цикл — for (TFieldIterator<FProperty> FieldIt(&Class); FieldIt; ++FieldIt)
142   Если (Private::VisitPropertyRecursive(Chain, **FieldIt, ProcessProperty) == EBreakBehavior::Break)
144     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-145862"></a>

## UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 149 · function

```
void UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty(const UStruct & Class,TFunctionRef<EBreakBehavior (FConcertPropertyChain && PropertyChain)> ProcessProperty)
```

AST · строки 149–157

```
153 Вызывает ForEachReplicatableProperty(Class, [&ProcessProperty](const FArchiveSerializedPropertyChain& Chain, FProperty& LeafProperty) { return ProcessProperty(FConcertPropertyChain(&Chain, LeafProperty)); })
```

<a id="sym-145863"></a>

## UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty::__anonde0741a50302

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 154 · function

```
UE::ConcertSyncCore::PropertyChain::ForEachReplicatableConcertProperty::__anonde0741a50302(const FArchiveSerializedPropertyChain& Chain, FProperty& LeafProperty)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [&ProcessProperty]
155 Возвращает ProcessProperty(FConcertPropertyChain(&Chain, LeafProperty))
```

<a id="sym-145864"></a>

## UE::ConcertSyncCore::PropertyChain::BulkConstructConcertChainsFromPaths

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 159 · function

```
void UE::ConcertSyncCore::PropertyChain::BulkConstructConcertChainsFromPaths(const UStruct & Class,uint32 NumPaths,TFunctionRef<bool (const FArchiveSerializedPropertyChain & Chain,FProperty & LeafProperty)> MatchesPath)
```

AST · строки 159–177

```
161 Если (NumPaths == 0)
163   Завершает вызов без значения
166 Вызывает ForEachReplicatableProperty(Class, [&NumPaths, &MatchesPath](const FArchiveSerializedPropertyChain& Chain, FProperty& LeafProperty) mutable { if (MatchesPath(Chain, LeafProperty)) { --NumPaths; return NumPaths == 0 ? EBreakBehavior::Break : EBreakBehavior::Continue; } return EBreakBehavior::Continue; })
```

<a id="sym-145865"></a>

## UE::ConcertSyncCore::PropertyChain::BulkConstructConcertChainsFromPaths::__anonde0741a50402

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 167 · function

```
UE::ConcertSyncCore::PropertyChain::BulkConstructConcertChainsFromPaths::__anonde0741a50402(const FArchiveSerializedPropertyChain& Chain, FProperty& LeafProperty)
```

Лямбда AST · строки 167–176

```
166 Захват лямбды — [&NumPaths, &MatchesPath]
168 Если (MatchesPath(Chain, LeafProperty))
170   Операция — --NumPaths
171   Возвращает NumPaths == 0 ? EBreakBehavior::Break : EBreakBehavior::Continue
175 Возвращает EBreakBehavior::Continue
```

<a id="sym-145866"></a>

## UE::ConcertSyncCore::PropertyChain::DoPathAndChainsMatch

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 179 · function

```
bool UE::ConcertSyncCore::PropertyChain::DoPathAndChainsMatch(const TArray<FName> & Path,const FArchiveSerializedPropertyChain & Chain,const FProperty & LeafProperty)
```

AST · строки 179–195

```
181 Если (Chain.GetNumProperties() + 1 != Path.Num())
183   Возвращает false
186 Цикл — for (int32 i = 0; i < Path.Num() - 1; ++i)
188   Если (Path[i] != Chain.GetPropertyFromRoot(0)->GetFName())
190     Возвращает false
194 Возвращает Path[Path.Num() - 1] == LeafProperty.GetFName()
```

<a id="sym-145867"></a>

## UE::ConcertSyncCore::PropertyChain::IsReplicatableProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 197 · function

```
bool UE::ConcertSyncCore::PropertyChain::IsReplicatableProperty(const FProperty & LeafProperty)
```

AST · строки 197–209

```
199 Объявляет — const bool bHasValidFlags = !LeafProperty.HasAnyPropertyFlags( // Replicating delegates makes no sense CPF_BlueprintAssignable // It does not make sense to serialize the reference of an instanced subobject. Instead the subobject should be added to the list of replicated properties. | CPF_InstancedReference /* for object ptrs */ | CPF_ContainsInstancedReference /* for containers of object ptrs */ );
205 Объявляет — const bool bIsAllowedObjectProperty = CastField<FObjectPropertyBase>(&LeafProperty) == nullptr // Soft object properties are allowed because they are serialized as a string. || CastField<FSoftObjectProperty>(&LeafProperty) != nullptr;
208 Возвращает bHasValidFlags && bIsAllowedObjectProperty
```

<a id="sym-145868"></a>

## UE::ConcertSyncCore::PropertyChain::IsInnerContainerProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 211 · function

```
bool UE::ConcertSyncCore::PropertyChain::IsInnerContainerProperty(const FProperty & Property)
```

AST · строки 211–217

```
213 Объявляет — const FProperty* ParentProperty = Property.GetOwner<FProperty>();
214 Объявляет — const bool bIsInnerContainerProperty = ParentProperty && (ParentProperty->IsA(FArrayProperty::StaticClass()) || ParentProperty->IsA(FSetProperty::StaticClass()) || ParentProperty->IsA(FMapProperty::StaticClass()));
216 Возвращает bIsInnerContainerProperty
```

<a id="sym-145869"></a>

## UE::ConcertSyncCore::PropertyChain::IsPropertyEligibleForMarkingAsInternal

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 219 · function

```
bool UE::ConcertSyncCore::PropertyChain::IsPropertyEligibleForMarkingAsInternal(const FProperty & Property)
```

AST · строки 219–223

```
221 Возвращает IsInnerContainerProperty(Property) && (IsPrimitiveProperty(Property) || IsNativeStructProperty(Property))
```

<a id="sym-145870"></a>

## UE::ConcertSyncCore::PropertyChain::IsPrimitiveProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 225 · function

```
bool UE::ConcertSyncCore::PropertyChain::IsPrimitiveProperty(const FProperty & Property)
```

AST · строки 225–230

```
227 Возвращает Property.IsA(FNumericProperty::StaticClass()) || Property.IsA(FBoolProperty::StaticClass()) || Property.IsA(FEnumProperty::StaticClass())
```

<a id="sym-145871"></a>

## UE::ConcertSyncCore::PropertyChain::IsNativeStructProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyChainUtils.cpp, строка 232 · function

```
bool UE::ConcertSyncCore::PropertyChain::IsNativeStructProperty(const FProperty & Property)
```

AST · строки 232–236

```
234 Возвращает Property.IsA(FStructProperty::StaticClass()) && CastField<FStructProperty>(&Property)->Struct->GetCppStructOps()->HasSerializer()
```

<a id="sym-145872"></a>

## UE::ConcertSyncCore::PropertyChain::FPropertyResolutionCache::ResolveAndCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/PropertyResolutionCache.cpp, строка 11 · function

```
FProperty * UE::ConcertSyncCore::PropertyChain::FPropertyResolutionCache::ResolveAndCache(const UStruct & Struct,const FConcertPropertyChain & Chain)
```

AST · строки 11–33

```
13 Объявляет — FClassCache& ClassCache = CachedProperties.FindOrAdd(&Struct);
14 Если (FProperty** const CachedProperty = ClassCache.Cache.Find(Chain))
16   Возвращает *CachedProperty
19 Объявляет — FProperty* ResolvedProperty = Chain.ResolveProperty(Struct);
20 Объявляет — UClass* OwningClass = ResolvedProperty ? ResolvedProperty->GetOwnerClass() : nullptr;
21 Объявляет — UStruct* OwningStruct = ResolvedProperty ? ResolvedProperty->GetOwnerStruct() : nullptr;
22 Объявляет — UScriptStruct* OwningScriptStruct = Cast<UScriptStruct>(OwningStruct);
24 Объявляет — const bool bIsNativeClass = OwningClass && OwningClass->HasAnyClassFlags(CLASS_Native);
25 Объявляет — const bool bIsNativeStruct = (OwningScriptStruct && OwningScriptStruct->StructFlags & STRUCT_Native) // Example: FVector and PRESUMABLY other classes in UObject/NoExportTypes.h || (OwningStruct && !OwningScriptStruct);
28 Если (bIsNativeClass || bIsNativeStruct)
30   Вызывает ClassCache.Cache.Add(Chain, ResolvedProperty)
32 Возвращает ResolvedProperty
```

<a id="sym-145873"></a>

## UE::ConcertSyncCore::FReplicationPropertyFilter::FReplicationPropertyFilter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ReplicationPropertyFilter.cpp, строка 11 · function

```
UE::ConcertSyncCore::FReplicationPropertyFilter::FReplicationPropertyFilter(const FConcertPropertySelection & PropertySelection)
```

AST · строки 11–18

```
12 Инициализирует — : PropertySelection(PropertySelection)
14 Перебор — for (const FConcertPropertyChain& Chain : PropertySelection.ReplicatedProperties)
16   Вызывает LeafToChain.FindOrAdd(Chain.GetLeafProperty()).Add(&Chain)
```

<a id="sym-145874"></a>

## UE::ConcertSyncCore::FReplicationPropertyFilter::ShouldSerializeProperty

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Private/Replication/ReplicationPropertyFilter.cpp, строка 20 · function

```
bool UE::ConcertSyncCore::FReplicationPropertyFilter::ShouldSerializeProperty(const FArchiveSerializedPropertyChain * Chain,const FProperty & Property) const
```

AST · строки 20–60

```
29 Если (PropertyChain::IsInnerContainerProperty(Property))
31   Если (ensureMsgf(Chain && Chain->GetNumProperties() >= 1, TEXT("Assumption broken that Property is in a container (array, set, map). Check IsPropertyEligibleForMarkingAsInternal implementation!")))
33     Возвращает false
37   Возвращает true
40 Объявляет — const TArray<const FConcertPropertyChain*>* ChainsEndingWithPropertyName = LeafToChain.Find(Property.GetFName());
41 Если (!ChainsEndingWithPropertyName)
48   Возвращает false
51 Перебор — for (const FConcertPropertyChain* ConcertChain : *ChainsEndingWithPropertyName)
53   Если (ConcertChain->MatchesExactly(Chain, Property))
55     Возвращает true
59 Возвращает false
```

<a id="sym-145875"></a>

## FConcertCloudFileSharingService::FConcertCloudFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 20 · prototype

```
UE_API FConcertCloudFileSharingService::FConcertCloudFileSharingService(const FString & Role)
```

[Разбор связанной реализации](symbols-0146.md#sym-145258)

Комментарий исходника

```
Construct the cloud file sharing service.
```

<a id="sym-145876"></a>

## FConcertCloudFileSharingService::~FConcertCloudFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 23 · prototype

```
UE_API FConcertCloudFileSharingService::~FConcertCloudFileSharingService()
```

[Разбор связанной реализации](symbols-0146.md#sym-145259)

Комментарий исходника

```
Destructor
```

<a id="sym-145877"></a>

## FConcertCloudFileSharingService::Clone

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 26 · prototype

```
UE_API IConcertFileSharingService * FConcertCloudFileSharingService::Clone() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145260)

Комментарий исходника

```
Make a clone of this sharing service to be used. Ownership is transferred to the caller. Callers can choose to wrap this into a unique or shared pointer.
```

<a id="sym-145878"></a>

## FConcertCloudFileSharingService::IsEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 29 · prototype

```
UE_API bool FConcertCloudFileSharingService::IsEnabled() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145261)

Комментарий исходника

```
Is the file sharing service on / off.
```

<a id="sym-145879"></a>

## FConcertCloudFileSharingService::SetEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 32 · prototype

```
UE_API void FConcertCloudFileSharingService::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0146.md#sym-145262)

Комментарий исходника

```
Turn on/off the file sharing service.
```

<a id="sym-145880"></a>

## FConcertCloudFileSharingService::SetPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 35 · prototype

```
UE_API void FConcertCloudFileSharingService::SetPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0146.md#sym-145264)

Комментарий исходника

```
Sets the desired path to use for the service.
```

<a id="sym-145881"></a>

## FConcertCloudFileSharingService::GetPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 38 · prototype

```
UE_API FString FConcertCloudFileSharingService::GetPath() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145265)

Комментарий исходника

```
Get the assigned sharing path.
```

<a id="sym-145882"></a>

## FConcertCloudFileSharingService::Delete

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 41 · prototype

```
UE_API void FConcertCloudFileSharingService::Delete(const FString & InFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145266)

Комментарий исходника

```
Delete the given InFileId if it exists. Directories are supported and if a directory is supplied then DeleteDirectoryRecursively is called.
```

<a id="sym-145883"></a>

## FConcertCloudFileSharingService::Publish

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 44 · prototype

```
UE_API bool FConcertCloudFileSharingService::Publish(const FString & Pathname,FString & OutFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145267)

Комментарий исходника

```
Copies the specified file in the service storage and return a unique ID required to consume it back.
```

<a id="sym-145884"></a>

## FConcertCloudFileSharingService::Publish

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 47 · prototype

```
UE_API bool FConcertCloudFileSharingService::Publish(FArchive & SrcAr,int64 Size,FString & OutFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145268)

Комментарий исходника

```
Copies the content of the archive in the service storage and return a unique ID required to consume it back.
```

<a id="sym-145885"></a>

## FConcertCloudFileSharingService::CreateReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 50 · prototype

```
UE_API TSharedPtr<FArchive> FConcertCloudFileSharingService::CreateReader(const FString & InFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145269)

Комментарий исходника

```
Consumes a file corresponding to the unique file ID, if available.
```

<a id="sym-145886"></a>

## FConcertCloudFileSharingService::CreateWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 53 · prototype

```
UE_API TSharedPtr<FArchive> FConcertCloudFileSharingService::CreateWriter(FString & OutFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145270)

Комментарий исходника

```
Opens a file for writing. The file id is provided as a return argument.
```

<a id="sym-145887"></a>

## FConcertCloudFileSharingService::PathIsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertCloudFileSharingService.h, строка 57 · prototype

```
bool FConcertCloudFileSharingService::PathIsValid() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145263)

Комментарий исходника

```
Checks to see if the desired sharing path is valid and writable.
```

<a id="sym-145888"></a>

## FConcertDataStore::FConcertDataStore

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStore.h, строка 66 · function

```
FConcertDataStore::FConcertDataStore(EUpdatePolicy InUpdatePolicy=EUpdatePolicy::Replace)
```

AST · строки 66–69

```
67 Инициализирует — : UpdatePolicy(InUpdatePolicy)
68 Пустое тело функции.
```

<a id="sym-145889"></a>

## FConcertDataStore::FetchOrAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStore.h, строка 84 · prototype

```
UE_API FConcertDataStoreResult FConcertDataStore::FetchOrAdd(const FName & Key,const FName & TypeName,const FConcertSessionSerializedPayload & SerializedValue)
```

[Разбор связанной реализации](symbols-0146.md#sym-145271)

Комментарий исходника

```
Searches the store for the specified key, if not found, adds a new key/value pair, otherwise,
if the stored value type matches the initial value type, fetches the stored value. The store
always sets the value version to 1 when the value is added.

@param Key The value name to fetch or add.
@param TypeName The value type name as returned by TConcertDataStoreType::GetFName().
@param SerializedValue The value to store if the key doesn't already exist.
@return The operation result. The possible result codes are:
    - EConcertDataStoreResultCode::Added if the key/value was added. The result holds a pointer on the newly added value.
    - EConcertDataStoreResultCode::Fetched if the key was already taken and type matched. The result holds a pointer on the fetched value.
    - EConcertDataStoreResultCode::TypeMismatch if the key was already taken but the types did not match. The result holds a null pointer.
```

<a id="sym-145890"></a>

## FConcertDataStore::Store

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStore.h, строка 100 · prototype

```
UE_API FConcertDataStoreResult FConcertDataStore::Store(const FName & Key,const FName & TypeName,const FConcertSessionSerializedPayload & SerializedValue,const TOptional<uint32> & Version=TOptional<uint32> ())
```

[Разбор связанной реализации](symbols-0146.md#sym-145272)

Комментарий исходника

```
Looks up the specified key, if it doesn't exist yet, adds new key/value pair, else, if the stored value type matches
the specified value type, updates the value.

@param Key The value name to store.
@param TypeName The value type name as returned by TConcertDataStoreType::GetFName().
@param SerializedValue The value to store.
@param Version If set, store the value with the specified version, otherwise, the server will set the version to 1 if the value is inserted or increment it by one if updated.
@return The operation result. The possible result codes are:
    - EConcertDataStoreResultCode::Added if the key/value was added. The result holds a pointer on the newly added value.
    - EConcertDataStoreResultCode::Exchanged if the existing key value was updated. The result holds a pointer on the latest stored value.
    - EConcertDataStoreResultCode::TypeMismatch if the key was already taken but the value types did not match. The result holds a null pointer.
@see[The example in the class documentation.](@ref FConcertDataStore)
```

<a id="sym-145891"></a>

## FConcertDataStore::Fetch

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStore.h, строка 114 · prototype

```
UE_API FConcertDataStoreResult FConcertDataStore::Fetch(const FName & Key,const FName & TypeName) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145273)

Комментарий исходника

```
Looks up the specified key, if found and types match, fetches the corresponding value. If the key is not found
or the requested type doesn't match the stored type, the operation fails.

@param Key The value name to lookup.
@param TypeName The value type name as returned by TConcertDataStoreType::GetFName().
@return The operation result. The possible result codes are:
    - EConcertDataStoreResultCode::Fetched if the key value was retrieved. The result holds a pointer on the fetched value.
    - EConcertDataStoreResultCode::NotFound if the key could not be found. The result holds a null pointer.
    - EConcertDataStoreResultCode::TypeMismatch if the key was found, but the requested type did not match the stored type. The result holds a null pointer.
@see[The example in the class documentation.](@ref FConcertDataStore)
```

<a id="sym-145892"></a>

## FConcertDataStore::Visit

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStore.h, строка 120 · prototype

```
UE_API void FConcertDataStore::Visit(const TFunctionRef<void (const FName &,const FConcertDataStore_StoreValue &)> & Visitor) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145276)

Комментарий исходника

```
Visits all the key/value currently stored.
@param Visitor The function invoked for each key/value pair.
```

<a id="sym-145893"></a>

## FConcertDataStore::GetVersion

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStore.h, строка 123 · prototype

```
UE_API TOptional<uint32> FConcertDataStore::GetVersion(const FName & Key) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145275)

Комментарий исходника

```
Returns the version of the specified key if found.
```

<a id="sym-145894"></a>

## FConcertDataStore::GetSize

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStore.h, строка 126 · function

```
int32 FConcertDataStore::GetSize() const
```

Возвращает результат KeyValueMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает KeyValueMap.Num()
```

<a id="sym-145895"></a>

## FConcertDataStore::InternalAdd

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStore.h, строка 129 · prototype

```
UE_API FConcertDataStoreResult FConcertDataStore::InternalAdd(const FName & Key,const FName & TypeName,const FConcertSessionSerializedPayload & Value,uint32 Version)
```

[Разбор связанной реализации](symbols-0146.md#sym-145274)

<a id="sym-145896"></a>

## FConcertDataStore_Integer::operator uint8

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 41 · function

```
FConcertDataStore_Integer::operator uint8() const
```

Границы Ctags · строки 41–41

```
41 Возвращает static_cast<uint8>(Value)
```

<a id="sym-145897"></a>

## FConcertDataStore_Integer::operator int8

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 44 · function

```
FConcertDataStore_Integer::operator int8() const
```

Границы Ctags · строки 44–44

```
44 Возвращает static_cast<int8>(Value)
```

<a id="sym-145898"></a>

## FConcertDataStore_Integer::operator uint16

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 47 · function

```
FConcertDataStore_Integer::operator uint16() const
```

Границы Ctags · строки 47–47

```
47 Возвращает static_cast<uint16>(Value)
```

<a id="sym-145899"></a>

## FConcertDataStore_Integer::operator int16

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 50 · function

```
FConcertDataStore_Integer::operator int16() const
```

Границы Ctags · строки 50–50

```
50 Возвращает static_cast<int16>(Value)
```

<a id="sym-145900"></a>

## FConcertDataStore_Integer::operator uint32

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 53 · function

```
FConcertDataStore_Integer::operator uint32() const
```

Границы Ctags · строки 53–53

```
53 Возвращает static_cast<uint32>(Value)
```

<a id="sym-145901"></a>

## FConcertDataStore_Integer::operator int32

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 56 · function

```
FConcertDataStore_Integer::operator int32() const
```

Границы Ctags · строки 56–56

```
56 Возвращает static_cast<int32>(Value)
```

<a id="sym-145902"></a>

## FConcertDataStore_Integer::operator uint64

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 59 · function

```
FConcertDataStore_Integer::operator uint64() const
```

Границы Ctags · строки 59–59

```
59 Возвращает Value
```

<a id="sym-145903"></a>

## FConcertDataStore_Integer::operator int64

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 62 · function

```
FConcertDataStore_Integer::operator int64() const
```

Границы Ctags · строки 62–62

```
62 Возвращает static_cast<int64>(Value)
```

<a id="sym-145904"></a>

## FConcertDataStore_Integer::operator bool

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 65 · function

```
FConcertDataStore_Integer::operator bool() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

Границы Ctags · строки 65–65

```
65 Возвращает Value != 0
```

<a id="sym-145905"></a>

## FConcertDataStore_Double::operator double

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 81 · function

```
FConcertDataStore_Double::operator double() const
```

Границы Ctags · строки 81–81

```
81 Возвращает Value
```

<a id="sym-145906"></a>

## FConcertDataStore_Double::operator float

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 84 · function

```
FConcertDataStore_Double::operator float() const
```

Границы Ctags · строки 84–84

```
84 Возвращает static_cast<float>(Value)
```

<a id="sym-145907"></a>

## FConcertDataStore_String::operator FString

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 100 · function

```
FConcertDataStore_String::operator FString() const
```

Границы Ctags · строки 100–100

```
100 Возвращает Value
```

<a id="sym-145908"></a>

## FConcertDataStore_String::operator FName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 103 · function

```
FConcertDataStore_String::operator FName() const
```

Возвращает результат FName с аргументами *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–103

```
103 Возвращает FName(*Value)
```

<a id="sym-145909"></a>

## FConcertDataStore_Text::operator FText

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 119 · function

```
FConcertDataStore_Text::operator FText() const
```

Границы Ctags · строки 119–119

```
119 Возвращает Value
```

<a id="sym-145910"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 135 · function

```
const StructType & TConcertDataStoreType::AsStructType(const StructType & Value)
```

Границы Ctags · строки 135–135

```
135 Возвращает Value
```

<a id="sym-145911"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 138 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 138–138

```
138 Возвращает StructType::StaticStruct()->GetFName()
```

<a id="sym-145912"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 145 · function

```
StructType TConcertDataStoreType::AsStructType(uint8 Value)
```

AST · строки 145–145

```
145 Возвращает StructType{Value}
```

<a id="sym-145913"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 146 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 146–146

```
146 Возвращает FName(TEXT("FConcertDataStore_Integer_uint8"))
```

<a id="sym-145914"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 153 · function

```
StructType TConcertDataStoreType::AsStructType(int8 Value)
```

AST · строки 153–153

```
153 Возвращает StructType{static_cast<uint64>(Value)}
```

<a id="sym-145915"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 154 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 154–154

```
154 Возвращает FName(TEXT("FConcertDataStore_Integer_int8"))
```

<a id="sym-145916"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 161 · function

```
StructType TConcertDataStoreType::AsStructType(uint16 Value)
```

AST · строки 161–161

```
161 Возвращает StructType{Value}
```

<a id="sym-145917"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 162 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 162–162

```
162 Возвращает FName(TEXT("FConcertDataStore_Integer_uint16"))
```

<a id="sym-145918"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 169 · function

```
StructType TConcertDataStoreType::AsStructType(int16 Value)
```

AST · строки 169–169

```
169 Возвращает StructType{static_cast<uint64>(Value)}
```

<a id="sym-145919"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 170 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 170–170

```
170 Возвращает FName(TEXT("FConcertDataStore_Integer_int16"))
```

<a id="sym-145920"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 177 · function

```
StructType TConcertDataStoreType::AsStructType(uint32 Value)
```

AST · строки 177–177

```
177 Возвращает StructType{Value}
```

<a id="sym-145921"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 178 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 178–178

```
178 Возвращает FName(TEXT("FConcertDataStore_Integer_uint32"))
```

<a id="sym-145922"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 185 · function

```
StructType TConcertDataStoreType::AsStructType(int32 Value)
```

AST · строки 185–185

```
185 Возвращает StructType{static_cast<uint64>(Value)}
```

<a id="sym-145923"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 186 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 186–186

```
186 Возвращает FName(TEXT("FConcertDataStore_Integer_int32"))
```

<a id="sym-145924"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 193 · function

```
StructType TConcertDataStoreType::AsStructType(uint64 Value)
```

AST · строки 193–193

```
193 Возвращает StructType{Value}
```

<a id="sym-145925"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 194 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 194–194

```
194 Возвращает FName(TEXT("FConcertDataStore_Integer_uint64"))
```

<a id="sym-145926"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 201 · function

```
StructType TConcertDataStoreType::AsStructType(int64 Value)
```

AST · строки 201–201

```
201 Возвращает StructType{static_cast<uint64>(Value)}
```

<a id="sym-145927"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 202 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 202–202

```
202 Возвращает FName(TEXT("FConcertDataStore_Integer_int64"))
```

<a id="sym-145928"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 209 · function

```
StructType TConcertDataStoreType::AsStructType(float Value)
```

AST · строки 209–209

```
209 Возвращает StructType{Value}
```

<a id="sym-145929"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 210 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 210–210

```
210 Возвращает FName(TEXT("FConcertDataStore_Double_float"))
```

<a id="sym-145930"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 217 · function

```
StructType TConcertDataStoreType::AsStructType(double Value)
```

AST · строки 217–217

```
217 Возвращает StructType{Value}
```

<a id="sym-145931"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 218 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 218–218

```
218 Возвращает FName(TEXT("FConcertDataStore_Double_double"))
```

<a id="sym-145932"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 225 · function

```
StructType TConcertDataStoreType::AsStructType(bool Value)
```

AST · строки 225–225

```
225 Возвращает StructType{Value != 0}
```

<a id="sym-145933"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 226 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 226–226

```
226 Возвращает FName(TEXT("FConcertDataStore_Integer_bool"))
```

<a id="sym-145934"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 233 · function

```
StructType TConcertDataStoreType::AsStructType(const FName & Value)
```

AST · строки 233–233

```
233 Возвращает StructType{Value.ToString()}
```

<a id="sym-145935"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 234 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 234–234

```
234 Возвращает FName(TEXT("FConcertDataStore_String_FName"))
```

<a id="sym-145936"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 241 · function

```
StructType TConcertDataStoreType::AsStructType(const FString & Value)
```

AST · строки 241–241

```
241 Возвращает StructType{Value}
```

<a id="sym-145937"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 242 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 242–242

```
242 Возвращает StructType::StaticStruct()->GetFName()
```

<a id="sym-145938"></a>

## TConcertDataStoreType::AsStructType

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 249 · function

```
StructType TConcertDataStoreType::AsStructType(const FText & Value)
```

AST · строки 249–249

```
249 Возвращает StructType{Value}
```

<a id="sym-145939"></a>

## TConcertDataStoreType::GetFName

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 250 · function

```
FName TConcertDataStoreType::GetFName()
```

AST · строки 250–250

```
250 Возвращает StructType::StaticStruct()->GetFName()
```

<a id="sym-145940"></a>

## FConcertDataStore_StoreValue::DeserializeUnchecked

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 282 · function

```
T FConcertDataStore_StoreValue::DeserializeUnchecked() const
```

AST · строки 282–291

```
284 Объявляет — FStructOnScope Payload;
285 Вызывает SerializedValue.GetPayload(Payload)
290 Возвращает static_cast<T>(*reinterpret_cast<const typename TConcertDataStoreType<T>::StructType*>(Payload.GetStructMemory()))
```

<a id="sym-145941"></a>

## FConcertDataStoreResult::FConcertDataStoreResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 451 · function

```
FConcertDataStoreResult::FConcertDataStoreResult()
```

AST · строки 451–451

```
451 Инициализирует — : Code(EConcertDataStoreResultCode::UnexpectedError)
451 Пустое тело функции.
```

<a id="sym-145942"></a>

## FConcertDataStoreResult::FConcertDataStoreResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 454 · function

```
FConcertDataStoreResult::FConcertDataStoreResult(EConcertDataStoreResultCode InErrorCode)
```

AST · строки 454–454

```
454 Инициализирует — : Code(InErrorCode)
454 Пустое тело функции.
```

<a id="sym-145943"></a>

## FConcertDataStoreResult::FConcertDataStoreResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 457 · function

```
FConcertDataStoreResult::FConcertDataStoreResult(EConcertDataStoreResultCode InCode,FConcertDataStoreValueConstPtr InValue)
```

AST · строки 457–457

```
457 Инициализирует — : Code(InCode), Value(MoveTemp(InValue))
457 Пустое тело функции.
```

<a id="sym-145944"></a>

## TConcertDataStoreResult::TConcertDataStoreResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 482 · function

```
TConcertDataStoreResult::TConcertDataStoreResult()
```

AST · строки 482–482

```
482 Пустое тело функции.
```

<a id="sym-145945"></a>

## TConcertDataStoreResult::TConcertDataStoreResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 485 · function

```
TConcertDataStoreResult::TConcertDataStoreResult(const FConcertDataStoreResult & InResult)
```

AST · строки 485–485

```
485 Инициализирует — : Result(InResult)
485 Пустое тело функции.
```

<a id="sym-145946"></a>

## TConcertDataStoreResult::TConcertDataStoreResult

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 488 · function

```
TConcertDataStoreResult::TConcertDataStoreResult(FConcertDataStoreResult && InResult)
```

AST · строки 488–488

```
488 Инициализирует — : Result(Forward<FConcertDataStoreResult>(InResult))
488 Пустое тело функции.
```

<a id="sym-145947"></a>

## TConcertDataStoreResult::operator bool

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 491 · function

```
TConcertDataStoreResult::operator bool() const
```

Возвращает результат Result.Value.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 491–491

```
491 Возвращает Result.Value.IsValid()
```

<a id="sym-145948"></a>

## TConcertDataStoreResult::GetCode

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 494 · function

```
EConcertDataStoreResultCode TConcertDataStoreResult::GetCode() const
```

AST · строки 494–494

```
494 Возвращает Result.Code
```

<a id="sym-145949"></a>

## TConcertDataStoreResult::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 501 · function

```
bool TConcertDataStoreResult::IsValid() const
```

Возвращает результат Result.Value.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает Result.Value.IsValid()
```

<a id="sym-145950"></a>

## TConcertDataStoreResult::GetValue

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertDataStoreMessages.h, строка 507 · function

```
T TConcertDataStoreResult::GetValue() const
```

AST · строки 507–507

```
507 Возвращает Result.Value->DeserializeUnchecked<T>()
```

<a id="sym-145951"></a>

## FConcertFileCache::FConcertFileCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 18 · prototype

```
UE_API FConcertFileCache::FConcertFileCache(const int32 InMinimumNumberOfFilesToCache,const uint64 InMaximumNumberOfBytesToCache)
```

[Разбор связанной реализации](symbols-0146.md#sym-145280)

<a id="sym-145952"></a>

## FConcertFileCache::~FConcertFileCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 19 · prototype

```
UE_API FConcertFileCache::~FConcertFileCache()
```

[Разбор связанной реализации](symbols-0146.md#sym-145281)

<a id="sym-145953"></a>

## FConcertFileCache::FConcertFileCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 24 · prototype

```
FConcertFileCache::FConcertFileCache(const FConcertFileCache &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-145954"></a>

## FConcertFileCache::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 25 · prototype

```
FConcertFileCache & FConcertFileCache::operator =(const FConcertFileCache &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-145955"></a>

## FConcertFileCache::CacheFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 32 · prototype

```
UE_API bool FConcertFileCache::CacheFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0146.md#sym-145282)

Комментарий исходника

```
Cache the given file (if valid).
@note This function ignores the current cached file state, so will re-cache the file even if it has already been cached.
@return True if the file was cached, false otherwise.
```

<a id="sym-145956"></a>

## FConcertFileCache::SaveAndCacheFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 38 · prototype

```
UE_API bool FConcertFileCache::SaveAndCacheFile(const FString & InFilename,TArray<uint8> && InFileData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145283)

Комментарий исходника

```
Save the given file and add it to the cache.
@return True if the file was cached, false otherwise.
```

<a id="sym-145957"></a>

## FConcertFileCache::UncacheFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 43 · prototype

```
UE_API void FConcertFileCache::UncacheFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0146.md#sym-145284)

Комментарий исходника

```
Uncache the given file.
```

<a id="sym-145958"></a>

## FConcertFileCache::FindOrCacheFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 49 · prototype

```
UE_API bool FConcertFileCache::FindOrCacheFile(const FString & InFilename,TArray<uint8> & OutFileData)
```

[Разбор связанной реализации](symbols-0146.md#sym-145285)

Комментарий исходника

```
Find or cache the given file, and get its data.
@return True if the file was found or cached, false otherwise.
```

<a id="sym-145959"></a>

## FConcertFileCache::FindFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 55 · prototype

```
UE_API bool FConcertFileCache::FindFile(const FString & InFilename,TArray<uint8> & OutFileData) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145286)

Комментарий исходника

```
Find the given file, and get its data.
@return True if the file was found, false otherwise.
```

<a id="sym-145960"></a>

## FConcertFileCache::HasCachedFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 61 · prototype

```
UE_API bool FConcertFileCache::HasCachedFile(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-0146.md#sym-145287)

Комментарий исходника

```
Is the given file cached?
@return True if the file is cached, false otherwise.
```

<a id="sym-145961"></a>

## FConcertFileCache::TrimCache

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 67 · prototype

```
UE_API void FConcertFileCache::TrimCache()
```

[Разбор связанной реализации](symbols-0146.md#sym-145288)

Комментарий исходника

```
Trim the cache to attempt to keep it within the requested upper memory threshold.
```

<a id="sym-145962"></a>

## FConcertFileCache::FInternalCacheEntry::FInternalCacheEntry

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 73 · function

```
FConcertFileCache::FInternalCacheEntry::FInternalCacheEntry(TArray<uint8> && InFileData,const FDateTime & InFileTimestamp,uint64 & InTotalCachedFileDataBytesRef)
```

AST · строки 73–79

```
74 Инициализирует — : FileData(MoveTemp(InFileData)) , FileTimestamp(InFileTimestamp) , TotalCachedFileDataBytesRef(InTotalCachedFileDataBytesRef)
78 Обновляет TotalCachedFileDataBytesRef операцией += с FileData.Num()
```

<a id="sym-145963"></a>

## FConcertFileCache::FInternalCacheEntry::~FInternalCacheEntry

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 81 · function

```
FConcertFileCache::FInternalCacheEntry::~FInternalCacheEntry()
```

AST · строки 81–84

```
83 Обновляет TotalCachedFileDataBytesRef операцией -= с FileData.Num()
```

<a id="sym-145964"></a>

## FConcertFileCache::FInternalCacheEntry::FInternalCacheEntry

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 86 · prototype

```
FConcertFileCache::FInternalCacheEntry::FInternalCacheEntry(const FInternalCacheEntry &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-145965"></a>

## FConcertFileCache::FInternalCacheEntry::operator =

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 87 · prototype

```
FInternalCacheEntry & FConcertFileCache::FInternalCacheEntry::operator =(const FInternalCacheEntry &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-145966"></a>

## FConcertFileCache::FInternalCacheEntry::GetFileData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 89 · function

```
const TArray<uint8> & FConcertFileCache::FInternalCacheEntry::GetFileData() const
```

Границы Ctags · строки 89–92

```
91 Возвращает FileData
```

<a id="sym-145967"></a>

## FConcertFileCache::FInternalCacheEntry::GetFileTimestamp

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 94 · function

```
const FDateTime & FConcertFileCache::FInternalCacheEntry::GetFileTimestamp() const
```

Границы Ctags · строки 94–97

```
96 Возвращает FileTimestamp
```

<a id="sym-145968"></a>

## FConcertFileCache::FInternalCacheEntry::SetFile

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertFileCache.h, строка 99 · function

```
void FConcertFileCache::FInternalCacheEntry::SetFile(TArray<uint8> && InFileData,const FDateTime & InFileTimestamp)
```

AST · строки 99–107

```
101 Обновляет TotalCachedFileDataBytesRef операцией -= с FileData.Num()
103 Записывает в FileData значение MoveTemp(InFileData)
104 Записывает в FileTimestamp значение InFileTimestamp
106 Обновляет TotalCachedFileDataBytesRef операцией += с FileData.Num()
```

<a id="sym-145969"></a>

## FConcertLocalFileSharingService::FConcertLocalFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 26 · prototype

```
UE_API FConcertLocalFileSharingService::FConcertLocalFileSharingService(const FString & Role)
```

[Разбор связанной реализации](symbols-0146.md#sym-145289)

Комментарий исходника

```
Construct the local file sharing service.
@param Role Appended to the shared directory (like DisasterRecovery) as a hint for the temp folder purpose. Client and server must use the same value.
@note The service uses the Engine intermediate directory to share the files. The files are automatically deleted after consumption. In case of crash
      the temporary shared files are deleted on next reboot if no other client/server on the machine are not running.
```

<a id="sym-145970"></a>

## FConcertLocalFileSharingService::~FConcertLocalFileSharingService

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 27 · prototype

```
UE_API FConcertLocalFileSharingService::~FConcertLocalFileSharingService()
```

[Разбор связанной реализации](symbols-0146.md#sym-145290)

<a id="sym-145971"></a>

## FConcertLocalFileSharingService::Clone

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 30 · prototype

```
UE_API IConcertFileSharingService * FConcertLocalFileSharingService::Clone() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145291)

Комментарий исходника

```
Make a clone of this sharing service to be used. Ownership is transferred to the caller. Callers can choose to wrap this into a unique or shared pointer.
```

<a id="sym-145972"></a>

## FConcertLocalFileSharingService::IsEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 33 · prototype

```
UE_API bool FConcertLocalFileSharingService::IsEnabled() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145292)

Комментарий исходника

```
Indicates if this file sharing service is enabled. Local file sharing is always enabled and it is not possible to disable at runtime.
```

<a id="sym-145973"></a>

## FConcertLocalFileSharingService::SetEnabled

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 36 · prototype

```
UE_API void FConcertLocalFileSharingService::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0146.md#sym-145293)

Комментарий исходника

```
This is a no-op and disabling the local file sharing service is not supported.
```

<a id="sym-145974"></a>

## FConcertLocalFileSharingService::SetPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 39 · prototype

```
UE_API void FConcertLocalFileSharingService::SetPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0146.md#sym-145294)

Комментарий исходника

```
Sets the desired path to use for the service.  Implementors have the right to ignore the path specified.  This class does.
```

<a id="sym-145975"></a>

## FConcertLocalFileSharingService::GetPath

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 42 · prototype

```
UE_API FString FConcertLocalFileSharingService::GetPath() const
```

[Разбор связанной реализации](symbols-0146.md#sym-145295)

Комментарий исходника

```
Get the assigned sharing path.
```

<a id="sym-145976"></a>

## FConcertLocalFileSharingService::Delete

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 45 · prototype

```
UE_API void FConcertLocalFileSharingService::Delete(const FString & InFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145296)

Комментарий исходника

```
Delete is not supported for local file sharing and only provided to satisfy interfac requirement.
```

<a id="sym-145977"></a>

## FConcertLocalFileSharingService::Publish

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 48 · prototype

```
UE_API bool FConcertLocalFileSharingService::Publish(const FString & Pathname,FString & OutFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145300)

Комментарий исходника

```
Copies the specified file in the service storage and return a unique ID required to consume it back. The stored file expires in 1 hour.
```

<a id="sym-145978"></a>

## FConcertLocalFileSharingService::Publish

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 51 · prototype

```
UE_API bool FConcertLocalFileSharingService::Publish(FArchive & SrcAr,int64 Size,FString & OutFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145301)

Комментарий исходника

```
Copies the content of the archive in the service storage and return a unique ID required to consume it back. The stored file expires in 1 hour.
```

<a id="sym-145979"></a>

## FConcertLocalFileSharingService::CreateReader

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 54 · prototype

```
UE_API TSharedPtr<FArchive> FConcertLocalFileSharingService::CreateReader(const FString & InFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145302)

Комментарий исходника

```
Consumes a file corresponding to the unique file ID, if available. The file is deleted from the service storage when the shared pointer goes out of scope.
```

<a id="sym-145980"></a>

## FConcertLocalFileSharingService::CreateWriter

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 57 · prototype

```
UE_API TSharedPtr<FArchive> FConcertLocalFileSharingService::CreateWriter(FString & OutFileId)
```

[Разбор связанной реализации](symbols-0146.md#sym-145304)

Комментарий исходника

```
Opens a file for writing. The file id is provided as a return argument.
```

<a id="sym-145981"></a>

## FConcertLocalFileSharingService::LoadActiveServices

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 60 · prototype

```
UE_API void FConcertLocalFileSharingService::LoadActiveServices(TArray<uint32> & OutPids)
```

[Разбор связанной реализации](symbols-0146.md#sym-145305)

Комментарий исходника

```
Load the list of concurrent file sharing service running across all processes.
```

<a id="sym-145982"></a>

## FConcertLocalFileSharingService::SaveActiveServices

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 63 · prototype

```
UE_API void FConcertLocalFileSharingService::SaveActiveServices(const TArray<uint32> & InPids)
```

[Разбор связанной реализации](symbols-0146.md#sym-145306)

Комментарий исходника

```
Saved the list of concurrent file sharing service running across all processes.
```

<a id="sym-145983"></a>

## FConcertLocalFileSharingService::RemoveDeadProcessesAndFiles

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertLocalFileSharingService.h, строка 66 · prototype

```
UE_API void FConcertLocalFileSharingService::RemoveDeadProcessesAndFiles(TArray<uint32> & InOutPids)
```

[Разбор связанной реализации](symbols-0146.md#sym-145297)

Комментарий исходника

```
Track active services instances across all processes and clean up any left over files that expired if no services are running anymore.
```

<a id="sym-145984"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPackageEvents.h, строка 50 · prototype

```
UE::ConcertSyncCore::ConcertPackageEvents::DECLARE_MULTICAST_DELEGATE_OneParam(FConcertBeginSendPackageDelegate,const FConcertBeginSendPackageParams &)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FConcertBeginSendPackageDelegate,const FConcertBeginSendPackageParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145985"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPackageEvents.h, строка 51 · prototype

```
UE::ConcertSyncCore::ConcertPackageEvents::DECLARE_MULTICAST_DELEGATE_OneParam(FConcertFinishSendPackageDelegate,const FConcertFinishSendPackageParams &)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FConcertFinishSendPackageDelegate,const FConcertFinishSendPackageParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145986"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPackageEvents.h, строка 52 · prototype

```
UE::ConcertSyncCore::ConcertPackageEvents::DECLARE_MULTICAST_DELEGATE_OneParam(FConcertRejectSendPackageDelegate,const FConcertRejectSendPackageParams &)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FConcertRejectSendPackageDelegate,const FConcertRejectSendPackageParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-145987"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnLocalBeginSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPackageEvents.h, строка 58 · prototype

```
FConcertBeginSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnLocalBeginSendPackage()
```

[Разбор связанной реализации](symbols-0146.md#sym-145307)

Комментарий исходника

```
Called when we begin sending a package to a remote endpoint. RemoteEndpointId is to be interpreted as the receiver.
```

<a id="sym-145988"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnLocalFinishSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPackageEvents.h, строка 60 · prototype

```
FConcertFinishSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnLocalFinishSendPackage()
```

[Разбор связанной реализации](symbols-0146.md#sym-145308)

Комментарий исходника

```
Called when we finish sending a package to a remote endpoint. They've sent us an ACK. RemoteEndpointId is to be interpreted as the receiver.
```

<a id="sym-145989"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteBeginSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPackageEvents.h, строка 63 · prototype

```
FConcertBeginSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteBeginSendPackage()
```

[Разбор связанной реализации](symbols-0146.md#sym-145309)

Комментарий исходника

```
Called when we begin receiving a package from a remote endpoint. They've let us know in advance via an event. RemoteEndpointId is to be interpreted as the sender.
```

<a id="sym-145990"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteFinishSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPackageEvents.h, строка 65 · prototype

```
FConcertFinishSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnRemoteFinishSendPackage()
```

[Разбор связанной реализации](symbols-0146.md#sym-145310)

Комментарий исходника

```
Called when we finished receiving a package from a remote endpoint. We've processed the data locally. RemoteEndpointId is to be interpreted as the sender.
```

<a id="sym-145991"></a>

## UE::ConcertSyncCore::ConcertPackageEvents::OnRejectRemoteSendPackage

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPackageEvents.h, строка 67 · prototype

```
FConcertRejectSendPackageDelegate & UE::ConcertSyncCore::ConcertPackageEvents::OnRejectRemoteSendPackage()
```

[Разбор связанной реализации](symbols-0146.md#sym-145311)

Комментарий исходника

```
Called when we finished receiving a package from a remote endpoint but decided to reject the data. Called only on the server. RemoteEndpointId is to be interpreted as the sender.
```

<a id="sym-145992"></a>

## FConcertClientPresenceDataUpdateEvent::FConcertClientPresenceDataUpdateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPresenceEvents.h, строка 49 · function

```
FConcertClientPresenceDataUpdateEvent::FConcertClientPresenceDataUpdateEvent()
```

AST · строки 49–55

```
50 Инициализирует — : WorldPath() , Position(FVector::ZeroVector) , Orientation(FQuat::Identity) , PresenceType(EPresenceModeType::Desktop)
54 Пустое тело функции.
```

<a id="sym-145993"></a>

## FConcertClientDesktopPresenceUpdateEvent::FConcertClientDesktopPresenceUpdateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPresenceEvents.h, строка 77 · function

```
FConcertClientDesktopPresenceUpdateEvent::FConcertClientDesktopPresenceUpdateEvent()
```

AST · строки 77–82

```
78 Инициализирует — : TraceStart(FVector::ZeroVector) , TraceEnd(FVector::ZeroVector) , bMovingCamera(false)
81 Пустое тело функции.
```

<a id="sym-145994"></a>

## FConcertLaserData::FConcertLaserData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPresenceEvents.h, строка 99 · function

```
FConcertLaserData::FConcertLaserData()
```

AST · строки 99–102

```
100 Инициализирует — : LaserStart(FVector::ZeroVector) , LaserEnd(FVector::ZeroVector)
102 Пустое тело функции.
```

<a id="sym-145995"></a>

## FConcertLaserData::FConcertLaserData

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPresenceEvents.h, строка 104 · function

```
FConcertLaserData::FConcertLaserData(FVector Start,FVector End)
```

AST · строки 104–107

```
105 Инициализирует — : LaserStart(MoveTemp(Start)) , LaserEnd(MoveTemp(End))
107 Пустое тело функции.
```

<a id="sym-145996"></a>

## FConcertLaserData::IsValid

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPresenceEvents.h, строка 109 · function

```
bool FConcertLaserData::IsValid() const
```

AST · строки 109–112

```
111 Возвращает LaserStart != FVector::ZeroVector || LaserEnd != FVector::ZeroVector
```

<a id="sym-145997"></a>

## FConcertClientVRPresenceUpdateEvent::FConcertClientVRPresenceUpdateEvent

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertPresenceEvents.h, строка 126 · function

```
FConcertClientVRPresenceUpdateEvent::FConcertClientVRPresenceUpdateEvent()
```

AST · строки 126–131

```
127 Инициализирует — : LeftMotionControllerPosition(FVector::ZeroVector) , LeftMotionControllerOrientation(FQuat::Identity) , RightMotionControllerPosition(FVector::ZeroVector) , RightMotionControllerOrientation(FQuat::Identity)
131 Пустое тело функции.
```

<a id="sym-145998"></a>

## FConcertSequencerState::FConcertSequencerState

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSequencerMessages.h, строка 62 · function

```
FConcertSequencerState::FConcertSequencerState()
```

AST · строки 62–65

```
63 Инициализирует — : PlayerStatus(EConcertMovieScenePlayerStatus::Stopped) , PlaybackSpeed(1.0f)
65 Пустое тело функции.
```

<a id="sym-145999"></a>

## FConcertSequencerPreloadClientStatusMap::UpdateFrom

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSequencerMessages.h, строка 206 · function

```
void FConcertSequencerPreloadClientStatusMap::UpdateFrom(const FGuid & Client,const FConcertSequencerPreloadAssetStatusMap & Updates)
```

AST · строки 206–213

```
208 Объявляет — FConcertSequencerPreloadAssetStatusMap& List = ClientEndpoints.FindOrAdd(Client);
209 Перебор — for (const TPair<FTopLevelAssetPath, EConcertSequencerPreloadStatus>& Update : Updates.Sequences)
211   Записывает в List.Sequences.FindOrAdd(Update.Key) значение Update.Value
```

<a id="sym-146000"></a>

## FConcertSequencerPreloadClientStatusMap::Remove

Plugins/Developer/Concert/ConcertSync/ConcertSyncCore/Source/ConcertSyncCore/Public/ConcertSequencerMessages.h, строка 216 · function

```
void FConcertSequencerPreloadClientStatusMap::Remove(const FTopLevelAssetPath & Sequence)
```

AST · строки 216–222

```
218 Перебор — for (TPair<FGuid, FConcertSequencerPreloadAssetStatusMap>& Client : ClientEndpoints)
220   Вызывает Client.Value.Sequences.Remove(Sequence)
```

